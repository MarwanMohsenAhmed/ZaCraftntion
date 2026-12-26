//! Deterministic 3D DDA voxel raycast with per-shape AABB hit testing.

use zc_registry::{BlockStateId, Registry};
use zc_world::{BlockPos, Direction, World, MAX_Y, MIN_Y};

use crate::math::{Aabb, Vec3};
use crate::shapes::for_each_block_targeting_aabb;

/// Result of a successful [`raycast`] hit against a targetable block.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RaycastHit {
    /// Integer coordinates of the hit block.
    pub block_pos: BlockPos,
    /// Outward face normal of the struck surface.
    pub face: Direction,
    /// Distance along the normalized ray from `origin` to `hit_point` (`>= 0.0`).
    pub distance: f64,
    /// World-space intersection point (`origin + normalized_dir * distance`).
    pub hit_point: Vec3,
    /// Block state ID of the struck block.
    pub block_state: BlockStateId,
}

/// Returns the face opposing the dominant component of `dir` (deterministic
/// tie-break: `Y` > `X` > `Z`). Used when the ray origin starts inside a
/// targetable block's bounding box.
#[inline]
fn dominant_opposing_face(dir: Vec3) -> Direction {
    let ax = dir.x.abs();
    let ay = dir.y.abs();
    let az = dir.z.abs();
    if ay >= ax && ay >= az {
        if dir.y >= 0.0 {
            Direction::Down
        } else {
            Direction::Up
        }
    } else if ax >= az {
        if dir.x >= 0.0 {
            Direction::West
        } else {
            Direction::East
        }
    } else if dir.z >= 0.0 {
        Direction::North
    } else {
        Direction::South
    }
}

/// Exact ray-vs-AABB slab intersection returning `(distance, hit_face)` if the
/// ray intersects `aabb` within `[0.0, max_distance]`.
fn ray_aabb_intersect(
    origin: Vec3,
    dir: Vec3,
    aabb: Aabb,
    max_distance: f64,
) -> Option<(f64, Direction)> {
    if aabb.contains_point(origin) {
        return Some((0.0, dominant_opposing_face(dir)));
    }

    let mut t_min = f64::NEG_INFINITY;
    let mut t_max = f64::INFINITY;
    let mut hit_face = dominant_opposing_face(dir);

    // X slab
    if dir.x == 0.0 {
        if origin.x < aabb.min.x || origin.x > aabb.max.x {
            return None;
        }
    } else {
        let inv = 1.0 / dir.x;
        let t1 = (aabb.min.x - origin.x) * inv;
        let t2 = (aabb.max.x - origin.x) * inv;
        let (t_near, t_far, face) = if t1 <= t2 {
            (t1, t2, Direction::West)
        } else {
            (t2, t1, Direction::East)
        };
        if t_near > t_min {
            t_min = t_near;
            hit_face = face;
        }
        t_max = t_max.min(t_far);
    }

    // Y slab
    if dir.y == 0.0 {
        if origin.y < aabb.min.y || origin.y > aabb.max.y {
            return None;
        }
    } else {
        let inv = 1.0 / dir.y;
        let t1 = (aabb.min.y - origin.y) * inv;
        let t2 = (aabb.max.y - origin.y) * inv;
        let (t_near, t_far, face) = if t1 <= t2 {
            (t1, t2, Direction::Down)
        } else {
            (t2, t1, Direction::Up)
        };
        if t_near > t_min {
            t_min = t_near;
            hit_face = face;
        }
        t_max = t_max.min(t_far);
    }

    // Z slab
    if dir.z == 0.0 {
        if origin.z < aabb.min.z || origin.z > aabb.max.z {
            return None;
        }
    } else {
        let inv = 1.0 / dir.z;
        let t1 = (aabb.min.z - origin.z) * inv;
        let t2 = (aabb.max.z - origin.z) * inv;
        let (t_near, t_far, face) = if t1 <= t2 {
            (t1, t2, Direction::North)
        } else {
            (t2, t1, Direction::South)
        };
        if t_near > t_min {
            t_min = t_near;
            hit_face = face;
        }
        t_max = t_max.min(t_far);
    }

    if t_min <= t_max + 1.0e-12 && t_max >= 0.0 {
        let t = t_min.max(0.0);
        if t <= max_distance {
            return Some((t, hit_face));
        }
    }
    None
}

/// Casts a ray from `origin` along `direction` (normalized internally) up to
/// `max_distance` blocks using deterministic 3D DDA traversal with exact
/// per-shape AABB hit testing.
///
/// - **Targetable blocks:** any block where `shape != BlockShape::Empty` and
///   `render_layer != RenderLayer::Fluid` (solid cubes, slabs, torches,
///   lanterns). Air, water, and lava are traversed without stopping.
/// - **Slabs:** `SlabBottom` (`y in [0, 0.5]`) and `SlabTop` (`y in [0.5, 1]`)
///   are hit-tested against their exact half-height AABBs; rays passing through
///   the empty half continue to blocks behind.
/// - **Origin inside a targetable block:** returns `distance = 0.0`,
///   `hit_point = origin`, and the face opposing the dominant ray component
///   (tie-break `Y` > `X` > `Z`).
/// - **Exact edge/corner ties:** DDA advances strictly one axis per step with
///   fixed tie-break priority `X` < `Y` < `Z`.
/// - **Unloaded chunks and `y < MIN_Y`:** terminate the ray immediately and
///   return `None` (opaque barrier; rays cannot target blocks across unloaded
///   space).
/// - **Invalid inputs:** non-finite `origin`/`direction`/`max_distance`,
///   zero-length `direction`, or `max_distance < 0.0` return `None`.
#[must_use]
pub fn raycast(
    world: &World,
    registry: &Registry,
    origin: Vec3,
    direction: Vec3,
    max_distance: f64,
) -> Option<RaycastHit> {
    if !origin.is_finite() || !max_distance.is_finite() || max_distance < 0.0 {
        return None;
    }
    let dir = direction.normalized()?;

    let mut cell = origin.block_pos();

    let (step_x, mut t_max_x, t_delta_x) = if dir.x > 0.0 {
        let next = f64::from(cell.x) + 1.0;
        (1i32, (next - origin.x) / dir.x, 1.0 / dir.x)
    } else if dir.x < 0.0 {
        let next = f64::from(cell.x);
        (-1i32, (next - origin.x) / dir.x, -1.0 / dir.x)
    } else {
        (0i32, f64::INFINITY, f64::INFINITY)
    };

    let (step_y, mut t_max_y, t_delta_y) = if dir.y > 0.0 {
        let next = f64::from(cell.y) + 1.0;
        (1i32, (next - origin.y) / dir.y, 1.0 / dir.y)
    } else if dir.y < 0.0 {
        let next = f64::from(cell.y);
        (-1i32, (next - origin.y) / dir.y, -1.0 / dir.y)
    } else {
        (0i32, f64::INFINITY, f64::INFINITY)
    };

    let (step_z, mut t_max_z, t_delta_z) = if dir.z > 0.0 {
        let next = f64::from(cell.z) + 1.0;
        (1i32, (next - origin.z) / dir.z, 1.0 / dir.z)
    } else if dir.z < 0.0 {
        let next = f64::from(cell.z);
        (-1i32, (next - origin.z) / dir.z, -1.0 / dir.z)
    } else {
        (0i32, f64::INFINITY, f64::INFINITY)
    };

    let mut t_current = 0.0;

    while t_current <= max_distance + 1.0e-12 {
        if !world.contains_chunk(cell.chunk_pos()) || cell.y < MIN_Y {
            return None;
        }
        if cell.y > MAX_Y {
            if dir.y >= 0.0 {
                return None;
            }
            if step_x == 0 && step_z == 0 && cell.y > MAX_Y + 1 {
                // Pure vertical downward ray in a loaded chunk above MAX_Y:
                // jump directly to the top of MAX_Y without stepping through empty sky.
                let target_y = f64::from(MAX_Y) + 1.0;
                t_current = (target_y - origin.y) / dir.y;
                if t_current > max_distance + 1.0e-12 {
                    return None;
                }
                cell.y = MAX_Y;
                t_max_y = (f64::from(MAX_Y) - origin.y) / dir.y;
                continue;
            }
        } else {
            let id = world.get_block(cell);
            let mut best_hit: Option<(f64, Direction)> = None;
            for_each_block_targeting_aabb(world, registry, cell, |world_box| {
                if let Some((t, face)) = ray_aabb_intersect(origin, dir, world_box, max_distance) {
                    if best_hit.is_none_or(|(best_t, _)| t < best_t) {
                        best_hit = Some((t, face));
                    }
                }
            });
            if let Some((t, face)) = best_hit {
                return Some(RaycastHit {
                    block_pos: cell,
                    face,
                    distance: t,
                    hit_point: origin + dir * t,
                    block_state: id,
                });
            }
        }

        // Advance strictly one axis with deterministic X < Y < Z tie-break.
        if t_max_x <= t_max_y && t_max_x <= t_max_z {
            t_current = t_max_x;
            t_max_x += t_delta_x;
            cell.x = cell.x.checked_add(step_x)?;
        } else if t_max_y <= t_max_z {
            t_current = t_max_y;
            t_max_y += t_delta_y;
            cell.y = cell.y.checked_add(step_y)?;
        } else {
            t_current = t_max_z;
            t_max_z += t_delta_z;
            cell.z = cell.z.checked_add(step_z)?;
        }
    }

    None
}
