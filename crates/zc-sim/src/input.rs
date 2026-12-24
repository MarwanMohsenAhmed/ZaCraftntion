//! Deterministic per-tick input intent contract and view-direction helpers.

use zc_physics::Vec3;

/// Maximum absolute camera pitch in radians (`89.9` degrees), avoiding gimbal lock at `±PI/2`.
pub const MAX_PITCH: f64 = 1.569_050_997_542_902_3;

/// Deterministic per-tick player intent.
///
/// Contains no OS, window, keyboard, or mouse types. The viewer owns mouse
/// sensitivity and translates device events into one `InputFrame` per simulation tick.
///
/// # Orientation Convention
///
/// Y-up, right-handed world coordinates (`+X` East, `-Z` North, `+Y` Up):
/// - `yaw = 0.0` looks along `-Z` (North); increasing `yaw` turns right toward `+X` (East).
/// - `pitch = 0.0` looks at the horizon; positive `pitch` looks up (`+Y`), clamped to `±MAX_PITCH`.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[allow(clippy::struct_excessive_bools)]
pub struct InputFrame {
    /// Move forward along horizontal view direction.
    pub forward: bool,
    /// Move backward opposite horizontal view direction.
    pub back: bool,
    /// Strafe left.
    pub left: bool,
    /// Strafe right.
    pub right: bool,
    /// Jump (dry walk), swim upward (fluid), or ascend (fly).
    pub jump: bool,
    /// Sprint intent (active only when moving forward and not sneaking/swimming).
    pub sprint: bool,
    /// Sneak (dry walk), dive downward (fluid), or descend (fly).
    pub sneak: bool,
    /// Absolute horizontal look angle in radians (`0.0` = `-Z` North, `+PI/2` = `+X` East).
    pub yaw: f64,
    /// Absolute vertical look angle in radians (clamped to `[-MAX_PITCH, MAX_PITCH]`).
    pub pitch: f64,
    /// Creative break held during this tick (fires immediately on press edge, repeats on cooldown).
    pub break_held: bool,
    /// Creative place held during this tick (fires immediately on press edge, repeats on cooldown).
    pub place_held: bool,
    /// Optional hotbar slot selection (`0..HOTBAR_SIZE`); out-of-range values are ignored.
    pub hotbar_select: Option<u8>,
    /// Per-tick pulse to toggle between [`crate::MoveMode::Walk`] and [`crate::MoveMode::Fly`] (caller clears on subsequent ticks).
    pub toggle_fly: bool,
}

/// Clamps `pitch` into `[-MAX_PITCH, MAX_PITCH]`, falling back to `0.0` if non-finite.
#[must_use]
pub fn clamp_pitch(pitch: f64) -> f64 {
    if !pitch.is_finite() {
        return 0.0;
    }
    pitch.clamp(-MAX_PITCH, MAX_PITCH)
}

/// Computes the unit 3D view direction vector for `(yaw, pitch)` in radians.
///
/// Non-finite inputs fall back to `0.0` for the affected angle.
#[must_use]
pub fn look_direction(yaw: f64, pitch: f64) -> Vec3 {
    let y = if yaw.is_finite() { yaw } else { 0.0 };
    let p = clamp_pitch(pitch);
    let cos_p = p.cos();
    Vec3::new(y.sin() * cos_p, p.sin(), -y.cos() * cos_p)
}

/// Computes unit horizontal `(forward_xz, right_xz)` basis vectors for `yaw` in radians.
#[must_use]
pub fn horizontal_basis(yaw: f64) -> (Vec3, Vec3) {
    let y = if yaw.is_finite() { yaw } else { 0.0 };
    let (sin_y, cos_y) = y.sin_cos();
    let forward = Vec3::new(sin_y, 0.0, -cos_y);
    let right = Vec3::new(cos_y, 0.0, sin_y);
    (forward, right)
}
