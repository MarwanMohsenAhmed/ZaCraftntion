//! Movement, geometry, and fluid constants owned by `zc-physics`.
//!
//! All values use blocks, seconds, and blocks/second. See `docs/design/PHYSICS-DESIGN-R5A.md`
//! for the kinematic derivations and gameplay consequences of each value.

use crate::medium::Medium;

/// Reference simulation timestep in seconds (`20 TPS`).
pub const DEFAULT_TICK_DT: f64 = 0.05;

/// Player AABB horizontal width in blocks (`X` and `Z`).
pub const PLAYER_WIDTH: f64 = 0.6;
/// Player AABB horizontal half-extent in blocks.
pub const PLAYER_HALF_WIDTH: f64 = 0.3;
/// Player AABB vertical height in blocks.
pub const PLAYER_HEIGHT: f64 = 1.8;
/// Player eye height above feet-centre in blocks.
pub const PLAYER_EYE_HEIGHT: f64 = 1.62;

/// Maximum automatic step-up height in blocks (clears `0.5` slabs, rejects `1.0` full blocks).
pub const STEP_HEIGHT: f64 = 0.6;

/// Downward gravitational acceleration in air (blocks/s^2).
pub const GRAVITY: f64 = 28.0;
/// Initial upward velocity on jump (blocks/s).
///
/// With `GRAVITY = 28.0`:
/// - Continuous & midpoint 20 TPS apex: `1.2600` blocks (`t_apex = 0.30` s = 6 ticks).
/// - Move-then-gravity Euler 20 TPS apex: `1.4700` blocks.
///
/// Both lie cleanly inside `[1.25, 1.5)`.
pub const JUMP_VELOCITY: f64 = 8.4;
/// Maximum downward fall speed in air (blocks/s, positive magnitude).
/// At 20 TPS (`dt = 0.05` s), this is `2.70` blocks/tick.
pub const TERMINAL_VELOCITY: f64 = 54.0;

/// Horizontal walking speed cap (blocks/s).
pub const WALK_SPEED: f64 = 4.317;
/// Horizontal sprinting speed cap (blocks/s, `1.3x` walk).
pub const SPRINT_SPEED: f64 = 5.612;
/// Horizontal sneaking speed cap (blocks/s, `0.3x` walk).
pub const SNEAK_SPEED: f64 = 1.295;

/// Horizontal acceleration on ground (blocks/s^2).
pub const GROUND_ACCELERATION: f64 = 40.0;
/// Horizontal friction damping rate on ground (s^-1).
pub const GROUND_FRICTION: f64 = 12.0;
/// Horizontal acceleration in air (blocks/s^2).
pub const AIR_ACCELERATION: f64 = 8.0;
/// Horizontal drag damping rate in air (s^-1).
pub const AIR_DRAG: f64 = 1.0;

/// Gravity multiplier when submerged in water (`effective g = 7.0` blocks/s^2).
pub const WATER_GRAVITY_SCALE: f64 = 0.25;
/// Velocity damping rate in water (s^-1).
pub const WATER_DRAG: f64 = 4.0;
/// Upward swim acceleration in water (blocks/s^2).
pub const WATER_SWIM_THRUST: f64 = 14.0;
/// Maximum horizontal swim speed in water (blocks/s).
pub const WATER_MAX_SPEED: f64 = 2.2;

/// Gravity multiplier when submerged in lava (`effective g = 5.6` blocks/s^2).
pub const LAVA_GRAVITY_SCALE: f64 = 0.20;
/// Velocity damping rate in lava (s^-1).
pub const LAVA_DRAG: f64 = 8.0;
/// Upward swim acceleration in lava (blocks/s^2).
pub const LAVA_SWIM_THRUST: f64 = 10.0;
/// Maximum horizontal wade speed in lava (blocks/s).
pub const LAVA_MAX_SPEED: f64 = 1.2;

/// Bundled physical parameters for a fluid medium.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct FluidConstants {
    /// Multiplier applied to `GRAVITY`.
    pub gravity_scale: f64,
    /// Viscous drag damping rate (s^-1).
    pub drag: f64,
    /// Upward swim acceleration (blocks/s^2).
    pub swim_thrust: f64,
    /// Horizontal speed cap in this fluid (blocks/s).
    pub max_speed: f64,
}

/// Fluid parameter bundle for water.
pub const WATER_FLUID: FluidConstants = FluidConstants {
    gravity_scale: WATER_GRAVITY_SCALE,
    drag: WATER_DRAG,
    swim_thrust: WATER_SWIM_THRUST,
    max_speed: WATER_MAX_SPEED,
};

/// Fluid parameter bundle for lava.
pub const LAVA_FLUID: FluidConstants = FluidConstants {
    gravity_scale: LAVA_GRAVITY_SCALE,
    drag: LAVA_DRAG,
    swim_thrust: LAVA_SWIM_THRUST,
    max_speed: LAVA_MAX_SPEED,
};

/// Returns the fluid constants for `medium`, or `None` for `Medium::Air`.
#[inline]
#[must_use]
pub const fn fluid_constants(medium: Medium) -> Option<FluidConstants> {
    match medium {
        Medium::Air => None,
        Medium::Water => Some(WATER_FLUID),
        Medium::Lava => Some(LAVA_FLUID),
    }
}

/// Integrates one vertical kinematic step under constant downward `gravity`,
/// clamped to `-terminal_velocity`, returning `(delta_y, next_vy)`.
///
/// Uses trapezoidal (midpoint) integration `delta_y = 0.5 * (vy + next_vy) * dt`,
/// which is exact for constant acceleration and keeps jump apex invariant across
/// small `dt` values. Returns `(0.0, vy)` if `dt <= 0.0` or any input is non-finite.
#[inline]
#[must_use]
pub fn integrate_vertical_step(
    vy: f64,
    gravity: f64,
    terminal_velocity: f64,
    dt: f64,
) -> (f64, f64) {
    if dt <= 0.0
        || !vy.is_finite()
        || !gravity.is_finite()
        || !terminal_velocity.is_finite()
        || !dt.is_finite()
    {
        return (0.0, vy);
    }
    let min_vy = -terminal_velocity.abs();
    let next_vy = (vy - gravity * dt).max(min_vy);
    let dy = f64::midpoint(vy, next_vy) * dt;
    (dy, next_vy)
}
