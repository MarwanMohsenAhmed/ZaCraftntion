//! Fly camera, view/projection matrices, and conservative AABB frustum culling.

use glam::{Mat4, Vec3, Vec4};
use zc_world::{SectionPos, SECTION_SIZE};

/// Maximum absolute pitch in radians (~89 degrees) to avoid gimbal lock.
pub const MAX_PITCH_RAD: f32 = 89.0_f32.to_radians();

/// Minimum fly speed in blocks per second.
pub const MIN_FLY_SPEED: f32 = 2.0;

/// Maximum fly speed in blocks per second.
pub const MAX_FLY_SPEED: f32 = 80.0;

/// Default fly speed in blocks per second.
pub const DEFAULT_FLY_SPEED: f32 = 16.0;

/// Sprint speed multiplier when holding Shift.
pub const SPRINT_MULTIPLIER: f32 = 2.5;

/// Right-handed Y-up fly camera.
#[derive(Clone, Debug)]
pub struct Camera {
    /// World-space camera position in blocks.
    pub position: Vec3,
    /// Yaw in radians (`0.0` looks toward `-Z`, `+PI/2` looks toward `+X`).
    pub yaw: f32,
    /// Pitch in radians, clamped to `[-MAX_PITCH_RAD, MAX_PITCH_RAD]`.
    pub pitch: f32,
    /// Vertical field of view in radians.
    pub fov_y: f32,
    /// Near clip plane in blocks.
    pub near: f32,
    /// Far clip plane in blocks.
    pub far: f32,
    /// Base fly movement speed in blocks per second.
    pub speed: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self::new(Vec3::new(0.0, 80.0, 0.0), 0.0, -0.30)
    }
}

impl Camera {
    /// Creates a new camera with clamped finite pitch and sensible voxel defaults.
    #[must_use]
    pub fn new(position: Vec3, yaw: f32, pitch: f32) -> Self {
        let safe_yaw = if yaw.is_finite() {
            yaw.rem_euclid(std::f32::consts::TAU)
        } else {
            0.0
        };
        let safe_pitch = if pitch.is_finite() {
            pitch.clamp(-MAX_PITCH_RAD, MAX_PITCH_RAD)
        } else {
            0.0
        };
        Self {
            position: if position.is_finite() {
                position
            } else {
                Vec3::ZERO
            },
            yaw: safe_yaw,
            pitch: safe_pitch,
            fov_y: 70.0_f32.to_radians(),
            near: 0.1,
            far: 512.0,
            speed: DEFAULT_FLY_SPEED,
        }
    }

    /// Unit forward look vector in world space.
    #[must_use]
    pub fn forward(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        Vec3::new(sy * cp, sp, -cy * cp).normalize()
    }

    /// Unit horizontal forward vector projected onto the XZ plane (for WASD).
    #[must_use]
    pub fn forward_xz(&self) -> Vec3 {
        let (sy, cy) = self.yaw.sin_cos();
        Vec3::new(sy, 0.0, -cy).normalize()
    }

    /// Unit right vector on the XZ plane.
    #[must_use]
    pub fn right(&self) -> Vec3 {
        self.forward_xz().cross(Vec3::Y).normalize()
    }

    /// Applies mouse look deltas in radians, clamping pitch to `[-89°, +89°]`.
    /// Non-finite deltas are safely ignored.
    pub fn rotate(&mut self, delta_yaw: f32, delta_pitch: f32) {
        if delta_yaw.is_finite() {
            self.yaw = (self.yaw + delta_yaw).rem_euclid(std::f32::consts::TAU);
        }
        if delta_pitch.is_finite() {
            self.pitch = (self.pitch + delta_pitch).clamp(-MAX_PITCH_RAD, MAX_PITCH_RAD);
        }
    }

    /// Adjusts base fly speed multiplicatively, clamped to `[MIN_FLY_SPEED, MAX_FLY_SPEED]`.
    /// Non-finite scroll steps are safely ignored.
    pub fn adjust_speed(&mut self, scroll_steps: f32) {
        if !scroll_steps.is_finite() {
            return;
        }
        let factor = 1.15_f32.powf(scroll_steps.clamp(-40.0, 40.0));
        self.speed = (self.speed * factor).clamp(MIN_FLY_SPEED, MAX_FLY_SPEED);
    }

    /// Moves the camera according to fly inputs over `dt` seconds.
    pub fn apply_input(&mut self, input: &CameraInput, dt: f32) {
        if dt <= 0.0 || !dt.is_finite() {
            return;
        }
        let mut dir = Vec3::ZERO;
        if input.forward {
            dir += self.forward_xz();
        }
        if input.backward {
            dir -= self.forward_xz();
        }
        if input.right {
            dir += self.right();
        }
        if input.left {
            dir -= self.right();
        }
        if input.up {
            dir += Vec3::Y;
        }
        if input.down {
            dir -= Vec3::Y;
        }
        if dir.length_squared() > 1e-6 {
            let mult = if input.sprint { SPRINT_MULTIPLIER } else { 1.0 };
            self.position += dir.normalize() * (self.speed * mult * dt);
        }
    }

    /// Right-handed view matrix.
    #[must_use]
    pub fn view_matrix(&self) -> Mat4 {
        let f = self.forward().normalize();
        let s = f.cross(Vec3::Y).normalize();
        let u = s.cross(f);
        Mat4::from_cols(
            Vec4::new(s.x, u.x, -f.x, 0.0),
            Vec4::new(s.y, u.y, -f.y, 0.0),
            Vec4::new(s.z, u.z, -f.z, 0.0),
            Vec4::new(
                -s.dot(self.position),
                -u.dot(self.position),
                f.dot(self.position),
                1.0,
            ),
        )
    }

    /// Right-handed perspective projection matrix for `wgpu` (`z` in `[0, 1]`).
    #[must_use]
    pub fn projection_matrix(&self, aspect: f32) -> Mat4 {
        let safe_aspect = if aspect.is_finite() && aspect > 1e-4 {
            aspect
        } else {
            16.0 / 9.0
        };
        let safe_fov = if self.fov_y.is_finite() {
            self.fov_y.clamp(0.1, std::f32::consts::PI - 0.1)
        } else {
            70.0_f32.to_radians()
        };
        let safe_near = if self.near.is_finite() && self.near > 1e-4 {
            self.near
        } else {
            0.1
        };
        let safe_far = if self.far.is_finite() && self.far > safe_near + 1.0 {
            self.far
        } else {
            safe_near + 512.0
        };
        let (sin_fov, cos_fov) = (0.5 * safe_fov).sin_cos();
        let h = cos_fov / sin_fov;
        let w = h / safe_aspect;
        let r = safe_far / (safe_near - safe_far);
        Mat4::from_cols(
            Vec4::new(w, 0.0, 0.0, 0.0),
            Vec4::new(0.0, h, 0.0, 0.0),
            Vec4::new(0.0, 0.0, r, -1.0),
            Vec4::new(0.0, 0.0, r * safe_near, 0.0),
        )
    }

    /// Combined `projection * view` matrix.
    #[must_use]
    pub fn view_projection(&self, aspect: f32) -> Mat4 {
        self.projection_matrix(aspect) * self.view_matrix()
    }

    /// Extracts the 6 normalized view-frustum planes for conservative AABB culling.
    #[must_use]
    pub fn frustum(&self, aspect: f32) -> Frustum {
        Frustum::from_view_proj(self.view_projection(aspect))
    }
}

/// Held fly-camera movement state.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // held-key state, one bool per key by design
pub struct CameraInput {
    /// Move forward (`W`).
    pub forward: bool,
    /// Move backward (`S`).
    pub backward: bool,
    /// Strafe left (`A`).
    pub left: bool,
    /// Strafe right (`D`).
    pub right: bool,
    /// Ascend (`Space` / `E`).
    pub up: bool,
    /// Descend (`Q` / `C` / `Left Control`).
    pub down: bool,
    /// Sprint multiplier (`Shift`).
    pub sprint: bool,
}

/// Axis-aligned bounding box for a 16×16×16 world section.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct SectionAabb {
    /// Minimum world corner `(x, y, z)`.
    pub min: Vec3,
    /// Maximum world corner `(x + 16, y + 16, z + 16)`.
    pub max: Vec3,
}

impl SectionAabb {
    /// Builds the world-space AABB for `pos`.
    #[must_use]
    pub fn from_section_pos(pos: SectionPos) -> Self {
        let origin = pos.min_block_pos();
        let min = Vec3::new(origin.x as f32, origin.y as f32, origin.z as f32);
        let max = min + Vec3::splat(SECTION_SIZE as f32);
        Self { min, max }
    }

    /// World-space center of the section.
    #[must_use]
    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }
}

/// Single half-space plane `dot(normal, p) + d >= 0` for inside points.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct FrustumPlane {
    /// Unit inward plane normal pointing into the frustum.
    pub normal: Vec3,
    /// Plane offset `d`.
    pub d: f32,
}

impl FrustumPlane {
    fn from_vec4(v: Vec4) -> Self {
        let n = Vec3::new(v.x, v.y, v.z);
        let len = n.length();
        if len > 1e-8 {
            Self {
                normal: n / len,
                d: v.w / len,
            }
        } else {
            Self {
                normal: Vec3::ZERO,
                d: 0.0,
            }
        }
    }

    /// Signed distance from point `p` to this plane (positive = inside).
    #[must_use]
    pub fn signed_distance(&self, p: Vec3) -> f32 {
        self.normal.dot(p) + self.d
    }
}

/// Six-plane view frustum extracted from a `wgpu` clip-space `proj * view` matrix.
#[derive(Copy, Clone, Debug)]
pub struct Frustum {
    /// `[left, right, bottom, top, near, far]` inward-facing planes.
    pub planes: [FrustumPlane; 6],
}

impl Frustum {
    /// Extracts planes via Gribb-Hartmann for `wgpu` NDC (`x,y in [-1,1]`, `z in [0,1]`).
    #[must_use]
    pub fn from_view_proj(vp: Mat4) -> Self {
        let r0 = vp.row(0);
        let r1 = vp.row(1);
        let r2 = vp.row(2);
        let r3 = vp.row(3);

        Self {
            planes: [
                FrustumPlane::from_vec4(r3 + r0), // Left
                FrustumPlane::from_vec4(r3 - r0), // Right
                FrustumPlane::from_vec4(r3 + r1), // Bottom
                FrustumPlane::from_vec4(r3 - r1), // Top
                FrustumPlane::from_vec4(r2),      // Near (z >= 0 in wgpu NDC)
                FrustumPlane::from_vec4(r3 - r2), // Far  (z <= w)
            ],
        }
    }

    /// Conservative AABB-vs-frustum test using the positive vertex (p-vertex).
    ///
    /// Returns `true` if any part of `aabb` is inside or intersects the frustum.
    #[must_use]
    pub fn intersects_aabb(&self, aabb: SectionAabb) -> bool {
        for plane in &self.planes {
            let p_vertex = Vec3::new(
                if plane.normal.x >= 0.0 {
                    aabb.max.x
                } else {
                    aabb.min.x
                },
                if plane.normal.y >= 0.0 {
                    aabb.max.y
                } else {
                    aabb.min.y
                },
                if plane.normal.z >= 0.0 {
                    aabb.max.z
                } else {
                    aabb.min.z
                },
            );
            if plane.signed_distance(p_vertex) < 0.0 {
                return false;
            }
        }
        true
    }
}
