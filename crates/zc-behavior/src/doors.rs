//! Doors, trapdoors, and fence gates redstone & two-cell integrity logic.

use zc_registry::builtin::{self, DoorHalf, DoorHinge, DoorProps, HorizontalFacing};
use zc_registry::{BlockStateId, Registry};
use zc_world::{BlockPos, Direction, World};

use crate::redstone::is_position_powered;
use crate::{commit_edit, is_loaded_in_bounds, BehaviorOutcome};

/// Converts a [`HorizontalFacing`] to a `zc_world::Direction`.
#[must_use]
pub const fn dir_from_horizontal(facing: HorizontalFacing) -> Direction {
    match facing {
        HorizontalFacing::North => Direction::North,
        HorizontalFacing::East => Direction::East,
        HorizontalFacing::South => Direction::South,
        HorizontalFacing::West => Direction::West,
    }
}

/// Returns the partner half position for a door cell (`Up` for `Lower`, `Down` for `Upper`).
#[must_use]
pub fn door_partner_pos(pos: BlockPos, half: DoorHalf) -> Option<BlockPos> {
    match half {
        DoorHalf::Lower => pos.checked_offset(Direction::Up),
        DoorHalf::Upper => pos.checked_offset(Direction::Down),
    }
}

/// Returns the adjacent double-door partner position (if any) that shares the same
/// `facing`, same `half`, and opposite `hinge`.
#[must_use]
pub fn find_double_door_partner(
    world: &World,
    pos: BlockPos,
    props: DoorProps,
) -> Option<(BlockPos, DoorProps)> {
    // Left hinge means the door swings on its left edge, so a paired door sits
    // to the right (`facing.clockwise()`), and vice versa.
    let side_dir = match props.hinge {
        DoorHinge::Left => dir_from_horizontal(props.facing.clockwise()),
        DoorHinge::Right => dir_from_horizontal(props.facing.counter_clockwise()),
    };
    let partner_pos = pos.checked_offset(side_dir)?;
    if !is_loaded_in_bounds(world, partner_pos) {
        return None;
    }
    let partner_props = builtin::door_props(world.get_block(partner_pos))?;
    if partner_props.half == props.half
        && partner_props.facing == props.facing
        && partner_props.hinge != props.hinge
    {
        Some((partner_pos, partner_props))
    } else {
        None
    }
}

/// Writes `open` and `powered` to both halves of the door at `lower_pos` / `upper_pos`.
fn write_door_pair(
    world: &mut World,
    registry: &Registry,
    lower_pos: BlockPos,
    mut lower: DoorProps,
    open: bool,
    powered: bool,
    outcome: &mut BehaviorOutcome,
) {
    lower.open = open;
    lower.powered = powered;
    if let Some(lower_id) = builtin::door_state(lower) {
        let _ = commit_edit(world, registry, lower_pos, lower_id, outcome);
    }
    if let Some(upper_pos) = lower_pos.checked_offset(Direction::Up) {
        if is_loaded_in_bounds(world, upper_pos) {
            if let Some(mut upper) = builtin::door_props(world.get_block(upper_pos)) {
                if upper.half == DoorHalf::Upper && upper.family == lower.family {
                    upper.open = open;
                    upper.powered = powered;
                    if let Some(upper_id) = builtin::door_state(upper) {
                        let _ = commit_edit(world, registry, upper_pos, upper_id, outcome);
                    }
                }
            }
        }
    }
}

/// Evaluates immediate integrity (two-cell pairing) and redstone power reaction
/// for a door cell at `pos`.
pub(crate) fn step_door_immediate(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: BlockStateId,
    outcome: &mut BehaviorOutcome,
) {
    let Some(props) = builtin::door_props(state) else {
        return;
    };
    let partner_pos = door_partner_pos(pos, props.half);
    let partner_ok = partner_pos
        .filter(|&p| is_loaded_in_bounds(world, p))
        .and_then(|p| builtin::door_props(world.get_block(p)))
        .is_some_and(|pp| pp.family == props.family && pp.half != props.half);

    // If partner half is gone, pop this half to air.
    if !partner_ok {
        let _ = commit_edit(world, registry, pos, builtin::AIR, outcome);
        return;
    }

    // Always normalize to the lower half so both halves update together atomically.
    let (lower_pos, lower_props, upper_pos) = match props.half {
        DoorHalf::Lower => (pos, props, partner_pos.unwrap()),
        DoorHalf::Upper => {
            let lp = partner_pos.unwrap();
            let Some(lprops) = builtin::door_props(world.get_block(lp)) else {
                return;
            };
            (lp, lprops, pos)
        }
    };

    let powered = is_position_powered(world, registry, lower_pos)
        || is_position_powered(world, registry, upper_pos);
    if powered == lower_props.powered {
        return;
    }

    write_door_pair(
        world,
        registry,
        lower_pos,
        lower_props,
        powered,
        powered,
        outcome,
    );

    // Double-door sync: if a paired door sits beside this one and isn't independently
    // holding a conflicting redstone signal, mirror its open state too.
    if let Some((dbl_pos, dbl_props)) = find_double_door_partner(world, lower_pos, lower_props) {
        if dbl_props.open != powered && !dbl_props.powered {
            write_door_pair(
                world,
                registry,
                dbl_pos,
                dbl_props,
                powered,
                dbl_props.powered,
                outcome,
            );
        }
    }
}

/// Evaluates immediate redstone power reaction for a trapdoor at `pos`.
pub(crate) fn step_trapdoor_immediate(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: BlockStateId,
    outcome: &mut BehaviorOutcome,
) {
    let Some(mut props) = builtin::trapdoor_props(state) else {
        return;
    };
    let powered = is_position_powered(world, registry, pos);
    if powered == props.powered {
        return;
    }
    props.powered = powered;
    props.open = powered;
    if let Some(new_state) = builtin::trapdoor_state(props) {
        let _ = commit_edit(world, registry, pos, new_state, outcome);
    }
}

/// Evaluates immediate redstone power reaction for a fence gate at `pos`.
pub(crate) fn step_fence_gate_immediate(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: BlockStateId,
    outcome: &mut BehaviorOutcome,
) {
    let Some(mut props) = builtin::fence_gate_props(state) else {
        return;
    };
    let powered = is_position_powered(world, registry, pos);
    if powered == props.powered {
        return;
    }
    props.powered = powered;
    props.open = powered;
    if let Some(new_state) = builtin::fence_gate_state(props) {
        let _ = commit_edit(world, registry, pos, new_state, outcome);
    }
}
