//! Immediate sponge water-absorption BFS (`docs/blocks/analysis/sponge.md`).

use std::collections::{HashSet, VecDeque};

use zc_registry::builtin::{self, FluidKind};
use zc_registry::Registry;
use zc_world::{BlockPos, Direction, World};

use crate::{
    commit_edit, is_loaded_in_bounds, BehaviorEngine, BehaviorOutcome, SPONGE_MAX_EXPAND_DEPTH,
    SPONGE_MAX_REMOVED,
};

/// Java `Direction` iteration order (`DOWN, UP, NORTH, SOUTH, WEST, EAST`).
///
/// Because the 65-block cap binds before the taxicab-7 radius in open water,
/// visit order is observable and follows Java's `Direction` order.
const SPONGE_DIRECTIONS: [Direction; 6] = [
    Direction::Down,
    Direction::Up,
    Direction::North,
    Direction::South,
    Direction::West,
    Direction::East,
];

/// Runs same-tick sponge water absorption rooted at `origin`.
///
/// Traverses only through adjacent water-bearing cells (water source/flowing
/// and waterlogged blocks via [`builtin::drained_state`]), expanding cells with
/// `depth <= SPONGE_MAX_EXPAND_DEPTH` (6) — reaching taxicab distance 7 — and
/// stopping once [`SPONGE_MAX_REMOVED`] (65) cells have been drained.
///
/// Converts `SPONGE -> WET_SPONGE` if and only if at least one cell was drained,
/// and schedules eligible neighbors around every drained cell so boundary water
/// can refill on its normal 5-tick schedule.
pub(crate) fn absorb_sponge(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    origin: BlockPos,
    outcome: &mut BehaviorOutcome,
) -> bool {
    if !is_loaded_in_bounds(world, origin) || world.get_block(origin) != builtin::SPONGE {
        return false;
    }

    let mut queue: VecDeque<(BlockPos, u8)> = VecDeque::new();
    let mut visited: HashSet<BlockPos> = HashSet::new();
    let mut drained_positions: Vec<BlockPos> = Vec::new();

    queue.push_back((origin, 0));
    visited.insert(origin);

    while let Some((cur, depth)) = queue.pop_front() {
        if drained_positions.len() >= SPONGE_MAX_REMOVED {
            break;
        }
        if depth > SPONGE_MAX_EXPAND_DEPTH {
            continue;
        }

        for dir in SPONGE_DIRECTIONS {
            if drained_positions.len() >= SPONGE_MAX_REMOVED {
                break;
            }
            let Some(next) = cur.checked_offset(dir) else {
                continue;
            };
            if !is_loaded_in_bounds(world, next) || !visited.insert(next) {
                continue;
            }

            let state = world.get_block(next);
            let replacement = if matches!(builtin::fluid_kind(state), Some(FluidKind::Water)) {
                Some(builtin::AIR)
            } else {
                builtin::drained_state(state)
            };

            if let Some(new_state) = replacement {
                if commit_edit(world, registry, next, new_state, outcome) {
                    drained_positions.push(next);
                    if depth < SPONGE_MAX_EXPAND_DEPTH {
                        queue.push_back((next, depth + 1));
                    }
                }
            }
        }
    }

    if drained_positions.is_empty() {
        return false;
    }

    let _ = commit_edit(world, registry, origin, builtin::WET_SPONGE, outcome);
    for pos in &drained_positions {
        engine.schedule_eligible_neighbors(registry, world, *pos, outcome);
    }
    true
}
