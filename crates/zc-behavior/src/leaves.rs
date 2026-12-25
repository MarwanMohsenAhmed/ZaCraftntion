//! Oak leaves distance maintenance and decay (Minecraft rules).
//!
//! `distance` 1..=7 is the taxicab distance to the nearest log
//! (log = 0), capped at 7. A neighbour change schedules a recompute
//! 1 tick later; a changed distance schedules the 6 neighbours, so the
//! wave propagates 1 step/tick (leafstone timing). Random tick decays
//! only `distance == 7 && !persistent` leaves; the composition root
//! resolves decay loot (sapling/stick/apple) from the edit, exactly
//! like mined loot. Player-placed leaves are persistent and never decay.

use zc_registry::{builtin, Registry};
use zc_world::{BlockPos, Direction, World};

use crate::{commit_edit, is_loaded_in_bounds, BehaviorEngine, BehaviorOutcome};

/// Recomputes distance from neighbours: log neighbour -> 1, leaves
/// neighbour d -> d+1, otherwise 7 (cap).
fn computed_distance(world: &World, pos: BlockPos) -> u8 {
    let mut best = 7u8;
    for dir in Direction::ALL {
        let Some(n) = pos.checked_offset(dir) else {
            continue;
        };
        if !is_loaded_in_bounds(world, n) {
            continue;
        }
        let state = world.get_block(n);
        if builtin::is_log(state) {
            return 1;
        }
        if let Some((_, d, _, _)) = builtin::leaves_props(state) {
            best = best.min(d.saturating_add(1).min(7));
        }
    }
    best
}

/// Scheduled step: refresh distance, propagate to neighbours on change.
pub(crate) fn step_leaves(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    let state = world.get_block(pos);
    let Some((species, distance, persistent, waterlogged)) = builtin::leaves_props(state) else {
        return outcome;
    };
    let new_distance = computed_distance(world, pos);
    if new_distance != distance {
        if let Some(new_state) =
            builtin::leaves_state(species, new_distance, persistent, waterlogged)
        {
            if commit_edit(world, registry, pos, new_state, &mut outcome) {
                engine.schedule_eligible_neighbors(registry, world, pos, &mut outcome);
            }
        }
    }
    outcome
}

/// Random tick: decay unsupported non-persistent leaves to air
/// (waterlogged leaves leave water behind in Minecraft; waterlogging
/// mechanics are not wired yet, so they decay to air for now and the
/// wave report records the deviation).
pub(crate) fn random_tick_leaves(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    outcome: &mut BehaviorOutcome,
) {
    let state = world.get_block(pos);
    if let Some((_, 7, false, _)) = builtin::leaves_props(state) {
        // Refresh first: a stale d7 beside a fresh log must not decay.
        if computed_distance(world, pos) == 7 {
            commit_edit(world, registry, pos, builtin::AIR, outcome);
        }
    }
}
