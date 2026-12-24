//! Per-entity physics integration, fluid buoyancy, and fall-damage calculation
//! built strictly on `zc-physics`.

use zc_physics::constants::{
    AIR_ACCELERATION, AIR_DRAG, GRAVITY, GROUND_ACCELERATION, GROUND_FRICTION, JUMP_VELOCITY,
    TERMINAL_VELOCITY, WATER_FLUID,
};
use zc_physics::{
    fluid_constants, integrate_vertical_step, is_aabb_free, move_and_collide, query_aabb_medium,
    query_point_medium, Aabb, Medium, MediumOverlap, MoveResult, Vec3,
};
use zc_registry::Registry;
use zc_world::World;

use crate::ai::SteeringIntent;
use crate::types::Entity;
use crate::{FALL_SAFE_BLOCKS, FALL_SPEED_THRESHOLD, TICK_DT};

/// Computes fall damage in HP for a landing after falling `fall_blocks` in air
/// at downward impact speed `impact_speed` (positive blocks/second).
///
/// Formula (pinned v1):
/// - Returns `0.0` if `!fall_blocks.is_finite() || !impact_speed.is_finite()`.
/// - Returns `0.0` if `fall_blocks <= FALL_SAFE_BLOCKS` (`3.0`) or
///   `impact_speed < FALL_SPEED_THRESHOLD` (`12.0` blocks/s).
/// - Otherwise returns `floor(fall_blocks - FALL_SAFE_BLOCKS)` as `f32`.
#[must_use]
pub fn compute_fall_damage(fall_blocks: f64, impact_speed: f64) -> f32 {
    if !fall_blocks.is_finite() || !impact_speed.is_finite() {
        return 0.0;
    }
    if fall_blocks <= FALL_SAFE_BLOCKS || impact_speed < FALL_SPEED_THRESHOLD {
        return 0.0;
    }
    let raw = (fall_blocks - FALL_SAFE_BLOCKS).floor();
    if raw < 1.0 {
        return 0.0;
    }
    #[allow(clippy::cast_possible_truncation)]
    let dmg = raw as f32;
    dmg
}

/// Result of a single entity physics step.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) struct PhysicsStepOutcome {
    pub moved: MoveResult,
    pub landed_fall_blocks: Option<f64>,
    pub fall_damage: f32,
}

fn sanitize_velocity_axis(v: f64) -> f64 {
    if v.is_finite() {
        v.clamp(-TERMINAL_VELOCITY, TERMINAL_VELOCITY)
    } else {
        0.0
    }
}

fn approach_axis(current: f64, target: f64, max_delta: f64) -> f64 {
    let diff = target - current;
    if diff.abs() <= max_delta {
        target
    } else if diff > 0.0 {
        current + max_delta
    } else {
        current - max_delta
    }
}

fn integrate_fluid_step(
    entity: &mut Entity,
    world: &World,
    registry: &Registry,
    medium: MediumOverlap,
    steering: SteeringIntent,
) -> (f64, f64, f64, f64) {
    let fc = fluid_constants(medium.dominant()).unwrap_or(WATER_FLUID);
    let drag_factor = (1.0 - fc.drag * TICK_DT).max(0.0);

    let desired_len_sq =
        steering.desired_vx * steering.desired_vx + steering.desired_vz * steering.desired_vz;
    let (tvx, tvz) = if desired_len_sq > fc.max_speed * fc.max_speed {
        let scale = fc.max_speed / desired_len_sq.sqrt();
        (steering.desired_vx * scale, steering.desired_vz * scale)
    } else {
        (steering.desired_vx, steering.desired_vz)
    };

    let accel = AIR_ACCELERATION * TICK_DT;
    let vx = approach_axis(entity.velocity.x * drag_factor, tvx, accel);
    let vz = approach_axis(entity.velocity.z * drag_factor, tvz, accel);
    entity.velocity.x = vx;
    entity.velocity.z = vz;

    let net_ay = fc.swim_thrust - GRAVITY * fc.gravity_scale;
    let mut vy = (entity.velocity.y + net_ay * TICK_DT) * drag_factor;
    vy = vy.clamp(-fc.max_speed, fc.max_speed);

    // Shoreline exit boost: only boost when actively steering into a climbable 1-block bank
    // with head in air, preventing an infinite bobbing loop against 2+ block pool walls.
    if entity.blocked_horizontally && desired_len_sq > 1.0e-12 {
        let head_pos = Vec3::new(
            entity.feet.x,
            entity.feet.y + entity.kind.height() * 0.85,
            entity.feet.z,
        );
        if query_point_medium(world, registry, head_pos) == Medium::Air {
            let inv_len = 1.0 / desired_len_sq.sqrt();
            let dir_x = steering.desired_vx * inv_len;
            let dir_z = steering.desired_vz * inv_len;
            let step_ahead = entity.kind.width() * 0.5 + 0.3;
            let bank_top_aabb = Aabb::from_feet_center(
                Vec3::new(
                    entity.feet.x + dir_x * step_ahead,
                    entity.feet.y + 1.0,
                    entity.feet.z + dir_z * step_ahead,
                ),
                entity.kind.width(),
                entity.kind.height(),
            );
            if is_aabb_free(world, registry, bank_top_aabb) {
                vy = vy.max(JUMP_VELOCITY * 0.75);
            }
        }
    }

    (vx * TICK_DT, vy * TICK_DT, vz * TICK_DT, vy)
}

fn integrate_dry_step(entity: &mut Entity, steering: SteeringIntent) -> (f64, f64, f64, f64) {
    let moving = steering.desired_vx != 0.0 || steering.desired_vz != 0.0;
    let rate = if entity.on_ground {
        if moving {
            GROUND_ACCELERATION
        } else {
            GROUND_FRICTION
        }
    } else {
        AIR_ACCELERATION
    };
    let mut vx = approach_axis(entity.velocity.x, steering.desired_vx, rate * TICK_DT);
    let mut vz = approach_axis(entity.velocity.z, steering.desired_vz, rate * TICK_DT);
    if !entity.on_ground {
        let air_drag = (1.0 - AIR_DRAG * TICK_DT).max(0.0);
        vx *= air_drag;
        vz *= air_drag;
    }
    entity.velocity.x = vx;
    entity.velocity.z = vz;

    let mut vy = entity.velocity.y;
    if steering.wants_jump && entity.on_ground {
        vy = JUMP_VELOCITY;
    }

    let (step_dy, next_vy) = integrate_vertical_step(vy, GRAVITY, TERMINAL_VELOCITY, TICK_DT);
    (vx * TICK_DT, step_dy, vz * TICK_DT, next_vy)
}

/// Integrates one fixed 20 TPS physics step for `entity` through `zc_physics::move_and_collide`.
pub(crate) fn step_entity_physics(
    entity: &mut Entity,
    world: &World,
    registry: &Registry,
    medium: MediumOverlap,
    steering: SteeringIntent,
) -> PhysicsStepOutcome {
    entity.velocity.x = sanitize_velocity_axis(entity.velocity.x);
    entity.velocity.y = sanitize_velocity_axis(entity.velocity.y);
    entity.velocity.z = sanitize_velocity_axis(entity.velocity.z);
    if !entity.fall_distance.is_finite() || entity.fall_distance < 0.0 {
        entity.fall_distance = 0.0;
    }
    if !entity.yaw.is_finite() {
        entity.yaw = 0.0;
    }

    let was_on_ground = entity.on_ground;
    if steering.hard_stop {
        entity.velocity.x = 0.0;
        entity.velocity.z = 0.0;
    }

    let (dx, dy, dz, post_vy) = if medium.is_in_fluid() {
        integrate_fluid_step(entity, world, registry, medium, steering)
    } else {
        integrate_dry_step(entity, steering)
    };

    let old_aabb = entity.aabb();
    let moved = move_and_collide(world, registry, old_aabb, Vec3::new(dx, dy, dz));
    entity.feet = moved.feet_center;
    entity.on_ground = moved.on_ground;
    entity.blocked_horizontally = moved.contacts.any_horizontal() && !moved.stepped_up;

    if moved.contacts.pos_x || moved.contacts.neg_x {
        entity.velocity.x = 0.0;
    }
    if moved.contacts.pos_z || moved.contacts.neg_z {
        entity.velocity.z = 0.0;
    }
    entity.velocity.y = if moved.contacts.neg_y || moved.contacts.pos_y {
        0.0
    } else {
        post_vy
    };

    // Check fluid contact before, after, and across any downward vertical sweep so
    // shallow 1-block water pools and high-speed passes through water always break falls.
    let touched_fluid = if medium.is_in_fluid() {
        true
    } else {
        let post_medium = query_aabb_medium(world, registry, moved.aabb);
        if post_medium.is_in_fluid() {
            true
        } else if moved.actual_delta.y < 0.0 {
            let swept = Aabb::new(
                Vec3::new(moved.aabb.min.x, moved.aabb.min.y, moved.aabb.min.z),
                Vec3::new(moved.aabb.max.x, old_aabb.max.y, moved.aabb.max.z),
            );
            query_aabb_medium(world, registry, swept).is_in_fluid()
        } else {
            false
        }
    };

    let mut landed_fall_blocks = None;
    let mut fall_damage = 0.0;
    if touched_fluid {
        entity.fall_distance = 0.0;
    } else {
        if moved.actual_delta.y < 0.0 {
            entity.fall_distance += -moved.actual_delta.y;
        }
        if moved.on_ground {
            if !was_on_ground && entity.fall_distance > 0.0 {
                landed_fall_blocks = Some(entity.fall_distance);
                fall_damage = compute_fall_damage(entity.fall_distance, -post_vy);
            }
            entity.fall_distance = 0.0;
        }
    }

    PhysicsStepOutcome {
        moved,
        landed_fall_blocks,
        fall_damage,
    }
}
