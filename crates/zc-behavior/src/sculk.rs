//! Wave 6 sculk vibration bus and sculk family: `sculk_sensor`, `calibrated_sculk_sensor`,
//! `sculk_catalyst`, and `sculk_shrieker`.

use zc_registry::{builtin, BlockStateId, Registry};
use zc_world::{BlockPos, World};

use crate::{
    commit_edit, is_loaded_in_bounds, redstone, world_growth, BehaviorOutcome, ScheduleRequest,
    PRIORITY_REDSTONE,
};

/// Listening radius for a normal `sculk_sensor` (8 blocks).
pub const SCULK_SENSOR_RADIUS: i32 = 8;
/// Listening radius for a `calibrated_sculk_sensor` (16 blocks).
pub const CALIBRATED_SCULK_SENSOR_RADIUS: i32 = 16;
/// Active duration for a normal sculk sensor (30 ticks).
pub const SCULK_ACTIVE_TICKS: u64 = 30;
/// Active duration for a calibrated sculk sensor (10 ticks).
pub const CALIBRATED_ACTIVE_TICKS: u64 = 10;
/// Cooldown duration after active phase (10 ticks).
pub const SCULK_COOLDOWN_TICKS: u64 = 10;

/// Minecraft game-event vibration kinds with their canonical `1..=15` frequencies.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum VibrationKind {
    /// Footstep (`1`).
    Step,
    /// Swimming or projectile land (`2`).
    Swim,
    /// Item interaction finished (`3`).
    ItemInteractFinish,
    /// Elytra glide (`4`).
    ElytraGlide,
    /// Entity dismount (`5`).
    EntityDismount,
    /// Shearing or entity mount (`6`).
    Shear,
    /// Entity damaged (`7`).
    EntityDamage,
    /// Drinking or eating (`8`).
    Eat,
    /// Block open/close (`10`).
    BlockActivate,
    /// Block state change (`11`).
    BlockChange,
    /// Block destroyed (`12`).
    BlockDestroy,
    /// Block or fluid placed (`13`).
    BlockPlace,
    /// Entity death (`15`, triggers sculk catalysts).
    EntityDie,
    /// Explosion (`15`).
    Explode,
}

impl VibrationKind {
    /// Returns the canonical Minecraft redstone frequency (`1..=15`) for this vibration.
    #[must_use]
    pub const fn frequency(self) -> u8 {
        match self {
            Self::Step => 1,
            Self::Swim => 2,
            Self::ItemInteractFinish => 3,
            Self::ElytraGlide => 4,
            Self::EntityDismount => 5,
            Self::Shear => 6,
            Self::EntityDamage => 7,
            Self::Eat => 8,
            Self::BlockActivate => 10,
            Self::BlockChange => 11,
            Self::BlockDestroy => 12,
            Self::BlockPlace => 13,
            Self::EntityDie | Self::Explode => 15,
        }
    }
}

/// A single vibration emitted into the world.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct VibrationEvent {
    /// Origin cell of the vibration.
    pub origin: BlockPos,
    /// Vibration category.
    pub kind: VibrationKind,
    /// Whether this vibration originated from a player (needed for shrieker warnings).
    pub from_player: bool,
    /// XP charge carried on `EntityDie` for sculk catalysts (default `5`).
    pub xp_charge: usize,
}

/// Summary returned after dispatching a [`VibrationEvent`] across loaded sculk blocks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VibrationReport {
    /// World edits and scheduled cooldown requests committed.
    pub outcome: BehaviorOutcome,
    /// Activated sensor positions with their emitted comparator/redstone signal (`1..=15`).
    pub activated_sensors: Vec<(BlockPos, u8)>,
    /// Activated shrieker positions.
    pub triggered_shriekers: Vec<BlockPos>,
    /// Activated catalyst positions.
    pub triggered_catalysts: Vec<BlockPos>,
    /// `true` if a `can_summon` shrieker pushed the player's warning level to `>= 4`
    /// (honest stub: Warden entity is not yet in `zc-entities`).
    pub warden_summon_requested: bool,
}

/// Returns `true` if `state` is any wool block or wool carpet (occludes sculk vibrations).
#[must_use]
pub fn is_wool_occluder(registry: &Registry, state: BlockStateId) -> bool {
    if builtin::is_carpet(state) {
        return true;
    }
    registry
        .get(state)
        .is_some_and(|d| d.key.ends_with("_wool") || d.key == "zc:wool")
}

/// Traces a discrete 3D line between `from` and `to` and returns `true` if any intermediate
/// cell contains wool or wool carpet that blocks vibration propagation.
#[must_use]
pub fn wool_occludes(world: &World, registry: &Registry, from: BlockPos, to: BlockPos) -> bool {
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    let dz = to.z - from.z;
    let steps = dx.abs().max(dy.abs()).max(dz.abs());
    if steps <= 1 {
        return false;
    }
    for i in 1..steps {
        let x = from.x + (dx * i + steps / 2) / steps;
        let y = from.y + (dy * i + steps / 2) / steps;
        let z = from.z + (dz * i + steps / 2) / steps;
        let p = BlockPos::new(x, y, z);
        if p != from
            && p != to
            && is_loaded_in_bounds(world, p)
            && is_wool_occluder(registry, world.get_block(p))
        {
            return true;
        }
    }
    false
}

/// Dispatches `event` to all sculk sensors, calibrated sculk sensors, shriekers, and catalysts
/// within range. `warning_level` is incremented (capped at 4) when a player triggers a
/// `can_summon` shrieker.
pub fn dispatch_vibration(
    world: &mut World,
    registry: &Registry,
    event: VibrationEvent,
    warning_level: &mut u8,
) -> VibrationReport {
    let mut report = VibrationReport::default();
    let freq = event.kind.frequency();

    // 1. Scan up to 16 blocks for sensors, shriekers, and catalysts.
    let mut sensors = Vec::new();
    let mut shriekers = Vec::new();
    let mut catalysts = Vec::new();

    for dy in -CALIBRATED_SCULK_SENSOR_RADIUS..=CALIBRATED_SCULK_SENSOR_RADIUS {
        for dz in -CALIBRATED_SCULK_SENSOR_RADIUS..=CALIBRATED_SCULK_SENSOR_RADIUS {
            for dx in -CALIBRATED_SCULK_SENSOR_RADIUS..=CALIBRATED_SCULK_SENSOR_RADIUS {
                let dist_sq = dx * dx + dy * dy + dz * dz;
                if dist_sq > CALIBRATED_SCULK_SENSOR_RADIUS * CALIBRATED_SCULK_SENSOR_RADIUS {
                    continue;
                }
                let p = BlockPos::new(
                    event.origin.x + dx,
                    event.origin.y + dy,
                    event.origin.z + dz,
                );
                if !is_loaded_in_bounds(world, p) {
                    continue;
                }
                let st = world.get_block(p);
                if let Some((calibrated, phase)) = builtin::sculk_sensor_props(st) {
                    let max_r = if calibrated {
                        CALIBRATED_SCULK_SENSOR_RADIUS
                    } else {
                        SCULK_SENSOR_RADIUS
                    };
                    if phase == 0 && dist_sq <= max_r * max_r {
                        sensors.push((p, calibrated, dist_sq));
                    }
                } else if builtin::sculk_shrieker_props(st).is_some()
                    && dist_sq <= SCULK_SENSOR_RADIUS * SCULK_SENSOR_RADIUS
                {
                    shriekers.push((p, st));
                } else if st == builtin::SCULK_CATALYST
                    && event.kind == VibrationKind::EntityDie
                    && dist_sq <= SCULK_SENSOR_RADIUS * SCULK_SENSOR_RADIUS
                {
                    catalysts.push(p);
                }
            }
        }
    }

    // 2. Activate matching non-occluded sensors.
    for (p, calibrated, dist_sq) in sensors {
        if wool_occludes(world, registry, event.origin, p) {
            continue;
        }
        if calibrated {
            // Calibrated sensor filters by incoming redstone power (0 = accept all).
            let filter = redstone::compute_wire_power(world, registry, p);
            if filter != 0 && filter != freq {
                continue;
            }
        }
        let active_state = builtin::sculk_sensor_state(calibrated, 1);
        if commit_edit(world, registry, p, active_state, &mut report.outcome) {
            let max_r = if calibrated { 16.0 } else { 8.0 };
            let dist = f64::from(dist_sq).sqrt();
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let power = (15.0 - (dist / max_r) * 14.0).round().clamp(1.0, 15.0) as u8;
            report.activated_sensors.push((p, power));
            report.outcome.push_schedule(ScheduleRequest {
                pos: p,
                delay_ticks: if calibrated {
                    CALIBRATED_ACTIVE_TICKS
                } else {
                    SCULK_ACTIVE_TICKS
                },
                priority: PRIORITY_REDSTONE,
            });
        }
    }

    // 3. Trigger shriekers if a player caused the vibration or an adjacent sensor activated.
    if event.from_player && !report.activated_sensors.is_empty() {
        for (sp, st) in shriekers {
            if let Some((can_summon, false)) = builtin::sculk_shrieker_props(st) {
                let next = builtin::sculk_shrieker_state(can_summon, true);
                if commit_edit(world, registry, sp, next, &mut report.outcome) {
                    report.triggered_shriekers.push(sp);
                    if can_summon {
                        *warning_level = (*warning_level).saturating_add(1).min(4);
                        if *warning_level >= 4 {
                            report.warden_summon_requested = true;
                        }
                    }
                    report.outcome.push_schedule(ScheduleRequest {
                        pos: sp,
                        delay_ticks: 90,
                        priority: PRIORITY_REDSTONE,
                    });
                }
            }
        }
    }

    // 4. Trigger sculk catalysts on entity death.
    for cp in catalysts {
        let charge = event.xp_charge.max(1);
        let spread = world_growth::spread_sculk(world, registry, cp, charge);
        report.outcome.edits.extend(spread.edits);
        report.triggered_catalysts.push(cp);
    }

    report
}

/// Scheduled tick advancement for `sculk_sensor`, `calibrated_sculk_sensor`, and `sculk_shrieker`.
pub(crate) fn step_sculk_scheduled(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: BlockStateId,
    outcome: &mut BehaviorOutcome,
) -> bool {
    if let Some((calibrated, phase)) = builtin::sculk_sensor_props(state) {
        if phase == 1 {
            let cooldown = builtin::sculk_sensor_state(calibrated, 2);
            if commit_edit(world, registry, pos, cooldown, outcome) {
                outcome.push_schedule(ScheduleRequest {
                    pos,
                    delay_ticks: SCULK_COOLDOWN_TICKS,
                    priority: PRIORITY_REDSTONE,
                });
            }
            return true;
        }
        if phase == 2 {
            let inactive = builtin::sculk_sensor_state(calibrated, 0);
            let _ = commit_edit(world, registry, pos, inactive, outcome);
            return true;
        }
    }
    if let Some((can_summon, true)) = builtin::sculk_shrieker_props(state) {
        let idle = builtin::sculk_shrieker_state(can_summon, false);
        let _ = commit_edit(world, registry, pos, idle, outcome);
        return true;
    }
    false
}
