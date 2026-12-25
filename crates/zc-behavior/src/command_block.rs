use zc_registry::{builtin, BlockStateId, Registry};
use zc_world::{BlockPos, World};

use crate::redstone::{is_lamp_powered, schedule_direct_reactive_neighbors};
use crate::{
    commit_edit, BehaviorEngine, BehaviorOutcome, ScheduleRequest, COMMAND_BLOCK_KIND_CHAIN,
    COMMAND_BLOCK_KIND_IMPULSE, COMMAND_BLOCK_KIND_REPEAT, COMMAND_BLOCK_TICK_DELAY,
    PRIORITY_COMMAND_BLOCK,
};

/// Returns `true` if a command block at `pos` is currently powered by any loaded,
/// in-bounds cardinal neighbor (active source, wire with `power > 0`, or strongly
/// powered solid conductor).
///
/// Reuses [`crate::is_lamp_powered`] directly.
#[must_use]
pub fn is_command_block_powered(world: &World, registry: &Registry, pos: BlockPos) -> bool {
    is_lamp_powered(world, registry, pos)
}

/// Executes one scheduled update for a command block (`ids 88..=123`) at `pos`.
///
/// Semantics:
/// - **Impulse (`kind = 0`):** rising edge only. `is_powered && !was_powered`
///   sets the powered bit, wakes direct reactive neighbors, and emits `pos` in
///   `outcome.triggers`. `!is_powered && was_powered` clears the powered bit
///   and wakes direct reactive neighbors without triggering. Steady state emits
///   zero edits, zero triggers, and zero schedules.
/// - **Chain (`kind = 1`):** never triggers from redstone power in behavior;
///   only mirrors its powered bit (with reactive neighbor wakeups on change).
///   The composition root walks chain blocks along `facing` when the block
///   behind (`pos - facing`) triggers.
/// - **Repeat (`kind = 2`):** while powered, emits `pos` in `outcome.triggers`,
///   ensures the powered bit is set (editing and waking direct reactive
///   neighbors on rising edge), and self-reschedules with delay `1` at priority
///   `-3`. When depowered, clears the powered bit if set without triggering or
///   rescheduling.
pub(crate) fn step_command_block(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: BlockStateId,
) -> BehaviorOutcome {
    let Some(kind) = builtin::command_block_kind(state) else {
        return BehaviorOutcome::default();
    };
    let Some(facing) = builtin::command_block_facing(state) else {
        return BehaviorOutcome::default();
    };
    let was_powered = builtin::command_block_powered(state);
    let is_powered = is_command_block_powered(world, registry, pos);
    let Some(desired_state) = builtin::command_block_state(kind, is_powered, facing) else {
        return BehaviorOutcome::default();
    };
    if desired_state != state && !registry.contains_id(desired_state) {
        return BehaviorOutcome::default();
    }

    let mut outcome = BehaviorOutcome::default();
    match kind {
        COMMAND_BLOCK_KIND_IMPULSE => {
            if is_powered && !was_powered {
                if commit_edit(world, registry, pos, desired_state, &mut outcome) {
                    outcome.triggers.push(pos);
                    schedule_direct_reactive_neighbors(
                        engine,
                        registry,
                        world,
                        pos,
                        true,
                        &mut outcome,
                    );
                }
            } else if !is_powered
                && was_powered
                && commit_edit(world, registry, pos, desired_state, &mut outcome)
            {
                schedule_direct_reactive_neighbors(
                    engine,
                    registry,
                    world,
                    pos,
                    true,
                    &mut outcome,
                );
            }
        }
        COMMAND_BLOCK_KIND_CHAIN => {
            if desired_state != state
                && commit_edit(world, registry, pos, desired_state, &mut outcome)
            {
                schedule_direct_reactive_neighbors(
                    engine,
                    registry,
                    world,
                    pos,
                    true,
                    &mut outcome,
                );
            }
        }
        COMMAND_BLOCK_KIND_REPEAT => {
            if is_powered {
                if desired_state != state
                    && commit_edit(world, registry, pos, desired_state, &mut outcome)
                {
                    schedule_direct_reactive_neighbors(
                        engine,
                        registry,
                        world,
                        pos,
                        true,
                        &mut outcome,
                    );
                }
                outcome.triggers.push(pos);
                outcome.push_schedule(ScheduleRequest {
                    pos,
                    delay_ticks: COMMAND_BLOCK_TICK_DELAY,
                    priority: PRIORITY_COMMAND_BLOCK,
                });
            } else if was_powered && commit_edit(world, registry, pos, desired_state, &mut outcome)
            {
                schedule_direct_reactive_neighbors(
                    engine,
                    registry,
                    world,
                    pos,
                    true,
                    &mut outcome,
                );
            }
        }
        _ => {}
    }

    outcome
}
