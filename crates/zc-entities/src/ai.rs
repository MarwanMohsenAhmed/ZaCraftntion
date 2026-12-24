//! Deterministic steering AI for `Pig`, `Villager`, and `Zombie`.

use zc_physics::{block_collision_aabb, Vec3};
use zc_registry::Registry;
use zc_world::{BlockPos, World};

use crate::rng::EntityRng;
use crate::types::{AiState, Entity, EntityKind};
use crate::{
    DROP_AVOID_DEPTH, DROP_PROBE_AHEAD, FLEE_DURATION_TICKS, FLEE_SPEED_MULTIPLIER,
    LOOK_AROUND_MAX_TICKS, LOOK_AROUND_MIN_TICKS, WANDER_IDLE_MAX_TICKS, WANDER_IDLE_MIN_TICKS,
    WANDER_WALK_MAX_TICKS, WANDER_WALK_MIN_TICKS, ZOMBIE_CHASE_RANGE, ZOMBIE_CHASE_SPEED,
    ZOMBIE_HEIGHT_BAND,
};

/// Steering intent emitted by AI for the current physics tick.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) struct SteeringIntent {
    /// Desired horizontal velocity `(vx, vz)` in blocks/second.
    pub desired_vx: f64,
    pub desired_vz: f64,
    /// If `true`, cancel existing horizontal velocity immediately (drop-avoidance halt).
    pub hard_stop: bool,
    /// If `true`, jump when grounded in air (zombie 1-block climb).
    pub wants_jump: bool,
}

impl SteeringIntent {
    const IDLE: Self = Self {
        desired_vx: 0.0,
        desired_vz: 0.0,
        hard_stop: false,
        wants_jump: false,
    };

    const HARD_STOP: Self = Self {
        desired_vx: 0.0,
        desired_vz: 0.0,
        hard_stop: true,
        wants_jump: false,
    };
}

/// Converts yaw in radians (`0.0` = `-Z` North, `+yaw` = right toward `+X` East)
/// into a unit horizontal forward vector `(fx, fz)`.
#[must_use]
pub fn yaw_forward_xz(yaw: f64) -> (f64, f64) {
    (yaw.sin(), -yaw.cos())
}

/// Computes facing yaw in radians from a horizontal delta `(dx, dz)`.
#[must_use]
pub fn yaw_from_delta_xz(dx: f64, dz: f64) -> f64 {
    dx.atan2(-dz)
}

/// Normalizes an angle in radians into `[-PI, PI)`.
#[must_use]
pub(crate) fn wrap_yaw(yaw: f64) -> f64 {
    let pi = std::f64::consts::PI;
    let tau = std::f64::consts::TAU;
    (yaw + pi).rem_euclid(tau) - pi
}

/// Returns `true` if stepping ahead along `heading_yaw` from `feet` leads
/// over a drop deeper than `DROP_AVOID_DEPTH` (`3`) blocks.
#[must_use]
pub fn is_drop_ahead(
    world: &World,
    registry: &Registry,
    feet: Vec3,
    width: f64,
    heading_yaw: f64,
) -> bool {
    let (fx, fz) = yaw_forward_xz(heading_yaw);
    let half_w = width * 0.5;
    let probe_distances = [half_w + 0.15, half_w + DROP_PROBE_AHEAD];
    let feet_block = feet.block_pos();

    for dist in probe_distances {
        let px = feet.x + fx * dist;
        let pz = feet.z + fz * dist;
        let probe_col = Vec3::new(px, feet.y, pz).block_pos();

        if block_collision_aabb(
            world,
            registry,
            BlockPos::new(probe_col.x, feet_block.y, probe_col.z),
        )
        .is_some()
        {
            continue;
        }

        let mut has_support = false;
        let mut depth = 1_i32;
        while depth <= DROP_AVOID_DEPTH {
            if let Some(check_y) = feet_block.y.checked_sub(depth) {
                let pos = BlockPos::new(probe_col.x, check_y, probe_col.z);
                if block_collision_aabb(world, registry, pos).is_some() {
                    has_support = true;
                    break;
                }
            }
            depth += 1;
        }
        if !has_support {
            return true;
        }
    }
    false
}

/// Returns `true` if `player_pos` is within `ZOMBIE_CHASE_RANGE` horizontally
/// and within `ZOMBIE_HEIGHT_BAND` vertically of `zombie_feet`.
#[must_use]
pub fn is_player_in_zombie_range(zombie_feet: Vec3, player_pos: Vec3) -> bool {
    if !player_pos.is_finite() {
        return false;
    }
    let dx = player_pos.x - zombie_feet.x;
    let dz = player_pos.z - zombie_feet.z;
    let dy = (player_pos.y - zombie_feet.y).abs();
    dx * dx + dz * dz <= ZOMBIE_CHASE_RANGE * ZOMBIE_CHASE_RANGE && dy <= ZOMBIE_HEIGHT_BAND
}

/// Transitions a `Pig` or `Villager` into the flee-burst state away from `origin`.
pub(crate) fn trigger_flee(entity: &mut Entity, origin: Option<Vec3>, rng: &mut EntityRng) {
    if !matches!(entity.kind, EntityKind::Pig | EntityKind::Villager) {
        return;
    }
    let heading_yaw = match origin {
        Some(src) if src.is_finite() => {
            let dx = entity.feet.x - src.x;
            let dz = entity.feet.z - src.z;
            if dx * dx + dz * dz > 1.0e-12 {
                yaw_from_delta_xz(dx, dz)
            } else {
                rng.next_yaw()
            }
        }
        _ => rng.next_yaw(),
    };
    entity.yaw = heading_yaw;
    entity.ai_state = AiState::Flee {
        remaining_ticks: FLEE_DURATION_TICKS,
        heading_yaw,
    };
}

/// Creates the initial deterministic `Idle` AI state for a newly spawned entity.
pub(crate) fn initial_ai_state(rng: &mut EntityRng) -> AiState {
    let remaining_ticks = rng.next_range_u16(WANDER_IDLE_MIN_TICKS, WANDER_IDLE_MAX_TICKS);
    let look_cooldown_ticks = rng.next_range_u16(LOOK_AROUND_MIN_TICKS, LOOK_AROUND_MAX_TICKS);
    AiState::Idle {
        remaining_ticks,
        look_cooldown_ticks,
    }
}

/// Advances one entity's AI state machine by one fixed 20 TPS tick.
pub(crate) fn step_ai(
    entity: &mut Entity,
    world: &World,
    registry: &Registry,
    player_pos: Option<Vec3>,
    rng: &mut EntityRng,
) -> SteeringIntent {
    match entity.kind {
        EntityKind::Zombie => step_zombie_ai(entity, world, registry, player_pos, rng),
        EntityKind::Pig | EntityKind::Villager => step_passive_ai(entity, world, registry, rng),
        EntityKind::ItemDrop => SteeringIntent::IDLE,
    }
}

fn step_zombie_ai(
    entity: &mut Entity,
    world: &World,
    registry: &Registry,
    player_pos: Option<Vec3>,
    rng: &mut EntityRng,
) -> SteeringIntent {
    if let Some(player) = player_pos {
        if is_player_in_zombie_range(entity.feet, player) {
            entity.ai_state = AiState::Chase;
            let dx = player.x - entity.feet.x;
            let dz = player.z - entity.feet.z;
            if dx * dx + dz * dz > 1.0e-12 {
                let yaw = yaw_from_delta_xz(dx, dz);
                entity.yaw = yaw;
                let (fx, fz) = yaw_forward_xz(yaw);
                let wants_jump = entity.on_ground && entity.blocked_horizontally;
                return SteeringIntent {
                    desired_vx: fx * ZOMBIE_CHASE_SPEED,
                    desired_vz: fz * ZOMBIE_CHASE_SPEED,
                    hard_stop: false,
                    wants_jump,
                };
            }
            return SteeringIntent::IDLE;
        }
    }

    if matches!(entity.ai_state, AiState::Chase) {
        entity.ai_state = initial_ai_state(rng);
    }
    step_passive_ai(entity, world, registry, rng)
}

fn step_passive_ai(
    entity: &mut Entity,
    world: &World,
    registry: &Registry,
    rng: &mut EntityRng,
) -> SteeringIntent {
    match entity.ai_state {
        AiState::Idle {
            remaining_ticks,
            look_cooldown_ticks,
        } => step_idle(entity, remaining_ticks, look_cooldown_ticks, rng),
        AiState::Wander {
            remaining_ticks,
            heading_yaw,
        } => step_wander(entity, world, registry, remaining_ticks, heading_yaw, rng),
        AiState::Flee {
            remaining_ticks,
            heading_yaw,
        } => step_flee(entity, world, registry, remaining_ticks, heading_yaw, rng),
        AiState::Chase => {
            entity.ai_state = initial_ai_state(rng);
            SteeringIntent::IDLE
        }
    }
}

fn step_idle(
    entity: &mut Entity,
    remaining_ticks: u16,
    look_cooldown_ticks: u16,
    rng: &mut EntityRng,
) -> SteeringIntent {
    if remaining_ticks <= 1 {
        let walk_ticks = rng.next_range_u16(WANDER_WALK_MIN_TICKS, WANDER_WALK_MAX_TICKS);
        let heading_yaw = rng.next_yaw();
        entity.yaw = heading_yaw;
        entity.ai_state = AiState::Wander {
            remaining_ticks: walk_ticks,
            heading_yaw,
        };
    } else {
        let next_look = if look_cooldown_ticks <= 1 {
            let delta = (rng.next_f64() * 2.0 - 1.0) * (std::f64::consts::PI / 3.0);
            entity.yaw = wrap_yaw(entity.yaw + delta);
            rng.next_range_u16(LOOK_AROUND_MIN_TICKS, LOOK_AROUND_MAX_TICKS)
        } else {
            look_cooldown_ticks - 1
        };
        entity.ai_state = AiState::Idle {
            remaining_ticks: remaining_ticks - 1,
            look_cooldown_ticks: next_look,
        };
    }
    SteeringIntent::IDLE
}

fn step_wander(
    entity: &mut Entity,
    world: &World,
    registry: &Registry,
    remaining_ticks: u16,
    heading_yaw: f64,
    rng: &mut EntityRng,
) -> SteeringIntent {
    if entity.on_ground
        && is_drop_ahead(
            world,
            registry,
            entity.feet,
            entity.kind.width(),
            heading_yaw,
        )
    {
        entity.ai_state = initial_ai_state(rng);
        return SteeringIntent::HARD_STOP;
    }
    entity.yaw = heading_yaw;
    entity.ai_state = if remaining_ticks <= 1 {
        initial_ai_state(rng)
    } else {
        AiState::Wander {
            remaining_ticks: remaining_ticks - 1,
            heading_yaw,
        }
    };
    let (fx, fz) = yaw_forward_xz(heading_yaw);
    let speed = entity.kind.walk_speed();
    SteeringIntent {
        desired_vx: fx * speed,
        desired_vz: fz * speed,
        hard_stop: false,
        wants_jump: false,
    }
}

fn step_flee(
    entity: &mut Entity,
    world: &World,
    registry: &Registry,
    remaining_ticks: u16,
    heading_yaw: f64,
    rng: &mut EntityRng,
) -> SteeringIntent {
    if entity.on_ground
        && is_drop_ahead(
            world,
            registry,
            entity.feet,
            entity.kind.width(),
            heading_yaw,
        )
    {
        let reversed = wrap_yaw(heading_yaw + std::f64::consts::PI);
        entity.yaw = reversed;
        entity.ai_state = if remaining_ticks <= 1 {
            initial_ai_state(rng)
        } else {
            AiState::Flee {
                remaining_ticks: remaining_ticks - 1,
                heading_yaw: reversed,
            }
        };
        return SteeringIntent::HARD_STOP;
    }
    entity.yaw = heading_yaw;
    entity.ai_state = if remaining_ticks <= 1 {
        initial_ai_state(rng)
    } else {
        AiState::Flee {
            remaining_ticks: remaining_ticks - 1,
            heading_yaw,
        }
    };
    let (fx, fz) = yaw_forward_xz(heading_yaw);
    let speed = entity.kind.walk_speed() * FLEE_SPEED_MULTIPLIER;
    SteeringIntent {
        desired_vx: fx * speed,
        desired_vz: fz * speed,
        hard_stop: false,
        wants_jump: false,
    }
}
