//! Gravity blocks: lose support -> become a falling-block entity.
//!
//! Minecraft model: the block converts to a `FallingBlock` entity
//! (acceleration 0.04 b/tick^2, drag 0.98, terminal 39.2 b/s) and lands
//! as a block in a replaceable cell, or breaks into an item (no loot
//! roll) on a non-supporting occupant such as a torch or bottom slab.
//! Behavior owns only the conversion decision; `zc-entities` owns the
//! entity motion and the composition root applies landing outcomes.

use zc_registry::{builtin, BlockShape, BlockStateId, Registry};
use zc_world::{BlockPos, Direction, World};

use crate::redstone::{schedule_direct_reactive_neighbors, schedule_removed_redstone_wakeups};
use crate::{commit_edit, is_loaded_in_bounds, BehaviorEngine, BehaviorOutcome, FallingSpawn};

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

    if is_falling_support(world.get_block(below), registry) {
        // Supported: notify adjacent fluids so they can react, without
        // re-waking already-supported neighbor falling blocks.
        engine.schedule_fluid_neighbors(registry, world, pos, &mut outcome);
        return outcome;
    }

    // Ensure the spawn can succeed before clearing `pos` so a custom
    // registry missing `falling_state` can never delete the block.
    if !registry.contains_id(falling_state) {
        return outcome;
    }

    // Convert to entity: clear the cell, emit the spawn for the
    // composition root. The entity decides landing vs item-break.
    if commit_edit(world, registry, pos, builtin::AIR, &mut outcome) {
        outcome.falling_spawns.push(FallingSpawn {
            pos,
            state: falling_state,
        });
        // Wake neighbors of the vacated cell (stacked gravity blocks
        // above convert next, adjacent fluids/redstone react).
        engine.schedule_eligible_neighbors(registry, world, pos, &mut outcome);
        engine.schedule_fluid_neighbors(registry, world, pos, &mut outcome);
        schedule_direct_reactive_neighbors(engine, registry, world, pos, true, &mut outcome);
        schedule_removed_redstone_wakeups(
            engine,
            world,
            registry,
            pos,
            falling_state,
            None,
            &mut outcome,
        );
    }

    outcome
}

/// Returns `true` when `state` keeps a gravity block resting above it
/// without converting to an entity: a full top surface at the cell top
/// (full cube or top slab). Bottom slabs, lanterns, torches and fluids
/// do NOT support: the block converts, falls, and breaks into an item
/// on them (Minecraft). Unknown states conservatively support so
/// behavior never overwrites unrecognized data.
pub(crate) fn is_falling_support(state: BlockStateId, registry: &Registry) -> bool {
    if state.is_air() {
        return false;
    }
    match registry.get(state) {
        Some(def) => {
            def.has_collision && matches!(def.shape, BlockShape::FullCube | BlockShape::SlabTop)
        }
        None => true,
    }
}
