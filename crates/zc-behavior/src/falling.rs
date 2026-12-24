use zc_registry::{builtin, BlockStateId, Registry, RenderLayer};
use zc_world::{BlockPos, Direction, World};

use crate::redstone::{schedule_direct_reactive_neighbors, schedule_removed_redstone_wakeups};
use crate::{commit_edit, is_loaded_in_bounds, BehaviorEngine, BehaviorOutcome};

pub(crate) fn step_falling(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    falling_state: BlockStateId,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();

    let below = match pos.checked_offset(Direction::Down) {
        Some(p) if is_loaded_in_bounds(world, p) => p,
        _ => return outcome,
    };

    let below_state = world.get_block(below);
    if is_falling_support(below_state, registry) {
        // Landed: notify adjacent fluids so they can react, without re-waking
        // already-supported neighbor falling blocks.
        engine.schedule_fluid_neighbors(world, pos, &mut outcome);
        return outcome;
    }

    // Ensure the target write can succeed before clearing `pos` so a custom
    // registry missing `falling_state` can never delete the block in place.
    if !registry.contains_id(falling_state) {
        return outcome;
    }

    // Move down exactly one cell (overwriting air, fluid, or torch; no drops in R6a).
    let cleared = commit_edit(world, registry, pos, builtin::AIR, &mut outcome);
    let placed = commit_edit(world, registry, below, falling_state, &mut outcome);

    if cleared || placed {
        if let Some(req) = engine.schedule_request_for(below, falling_state) {
            outcome.push_schedule(req);
        }
        // Wake neighbors of vacated cell (e.g., sand/gravel stacked above and adjacent fluids).
        engine.schedule_eligible_neighbors(world, pos, &mut outcome);
        // Wake fluids and reactive redstone/TNT/piston neighbors of the destination cell
        // (sand/gravel is a solid conductor and can crush non-colliding sources/wires).
        engine.schedule_fluid_neighbors(world, below, &mut outcome);
        schedule_direct_reactive_neighbors(engine, world, below, true, &mut outcome);
        schedule_removed_redstone_wakeups(
            engine,
            world,
            registry,
            below,
            below_state,
            Some(pos),
            &mut outcome,
        );
    }

    outcome
}

/// Returns `true` when `state` supports a falling block above it.
///
/// Support = any block with collision that is not a fluid (full cubes, slabs,
/// lantern). Unknown block states conservatively act as support so behavior
/// never overwrites unrecognized data.
pub(crate) fn is_falling_support(state: BlockStateId, registry: &Registry) -> bool {
    if state.is_air() {
        return false;
    }
    match registry.get(state) {
        Some(def) => def.has_collision && !matches!(def.render_layer, RenderLayer::Fluid),
        None => true,
    }
}
