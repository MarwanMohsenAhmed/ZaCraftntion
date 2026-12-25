use zc_registry::{builtin, BlockStateId, Registry};
use zc_world::{BlockPos, Direction, World};

use crate::redstone::{is_neighbor_powering, schedule_removed_redstone_wakeups};
use crate::{
    commit_edit, is_lever, is_loaded_in_bounds, is_redstone_torch, is_tnt_primed, BehaviorEngine,
    BehaviorOutcome, NEIGHBOR_ORDER, PISTON_PUSH_LIMIT,
};

/// Maps a `zc-registry` piston facing index (`0..=5`) to a [`Direction`].
///
/// Matches `Direction::index()` / [`NEIGHBOR_ORDER`]:
/// `0 = Up, 1 = Down, 2 = South, 3 = North, 4 = East, 5 = West`.
#[must_use]
pub const fn direction_from_facing(facing: u8) -> Option<Direction> {
    match facing {
        0 => Some(Direction::Up),
        1 => Some(Direction::Down),
        2 => Some(Direction::South),
        3 => Some(Direction::North),
        4 => Some(Direction::East),
        5 => Some(Direction::West),
        _ => None,
    }
}

/// Returns `true` if a piston base at `pos` facing `facing` is powered.
///
/// Uses the same power rules as [`crate::is_lamp_powered`] (adjacent active source,
/// wire with `power > 0`, or strongly powered solid conductor), except power
/// arriving through the piston's own head cell (`pos + facing`) is ignored.
#[must_use]
pub fn is_piston_powered(
    world: &World,
    registry: &Registry,
    pos: BlockPos,
    facing: Direction,
) -> bool {
    if !is_loaded_in_bounds(world, pos) {
        return false;
    }
    for dir in NEIGHBOR_ORDER {
        if dir == facing {
            continue;
        }
        let n_pos = match pos.checked_offset(dir) {
            Some(p) if is_loaded_in_bounds(world, p) => p,
            _ => continue,
        };
        if is_neighbor_powering(world, registry, n_pos, dir.opposite()) {
            return true;
        }
    }
    false
}

/// Classification of a block encountered in a piston's push line or sticky pull slot.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum PistonBlockClass {
    /// Air: terminates push line without popping.
    Empty,
    /// Fluids, wire, torches, and levers: popped to air (no drops) rather than pushed,
    /// and do not count toward [`PISTON_PUSH_LIMIT`].
    Poppable,
    /// Full cubes and props with hardness in `[0.0, 50.0)` (including retracted pistons
    /// and unprimed TNT): shifted by 1 cell on push, pulled by sticky piston on retract.
    Movable,
    /// Bedrock, obsidian, command blocks, extended piston base, piston head, primed TNT,
    /// hardness outside `[0.0, 50.0)`, or unknown block states: blocks push and cannot be pulled.
    Immovable,
}

fn classify_piston_block(state: BlockStateId, registry: &Registry) -> PistonBlockClass {
    if state.is_air() {
        return PistonBlockClass::Empty;
    }
    // Immovable special states first.
    if is_tnt_primed(state)
        || builtin::is_piston_head(state)
        || builtin::is_command_block(state)
        || (builtin::is_piston_base(state) && builtin::piston_is_extended(state))
    {
        return PistonBlockClass::Immovable;
    }
    // Poppable blocks (destroyed to air rather than pushed; do not count toward 12).
    if builtin::fluid_kind(state).is_some()
        || builtin::is_redstone_wire(state)
        || state.get() == builtin::TORCH.get()
        || is_redstone_torch(state)
        || is_lever(state)
    {
        return PistonBlockClass::Poppable;
    }
    match registry.get(state) {
        // Minecraft push reaction is data (leaves destroy, obsidian
        // blocks), never a hardness heuristic.
        Some(def) => match def.props.push {
            zc_registry::PushReaction::Destroy => PistonBlockClass::Poppable,
            zc_registry::PushReaction::Block => PistonBlockClass::Immovable,
            zc_registry::PushReaction::Normal | zc_registry::PushReaction::PushOnly => {
                PistonBlockClass::Movable
            }
        },
        None => PistonBlockClass::Immovable,
    }
}

pub(crate) fn step_piston(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: BlockStateId,
) -> BehaviorOutcome {
    let Some(facing_idx) = builtin::piston_facing(state) else {
        return BehaviorOutcome::default();
    };
    let Some(facing) = direction_from_facing(facing_idx) else {
        return BehaviorOutcome::default();
    };
    let sticky = builtin::piston_is_sticky(state);
    let extended = builtin::piston_is_extended(state);
    let powered = is_piston_powered(world, registry, pos, facing);

    if !extended && powered {
        return try_extend(engine, world, registry, pos, sticky, facing_idx, facing);
    }
    if extended && !powered {
        return retract(engine, world, registry, pos, sticky, facing_idx, facing);
    }
    BehaviorOutcome::default()
}

fn try_extend(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    sticky: bool,
    facing_idx: u8,
    facing: Direction,
) -> BehaviorOutcome {
    let Some(extended_base) = builtin::piston_state(sticky, true, facing_idx) else {
        return BehaviorOutcome::default();
    };
    let Some(head_state) = builtin::piston_head_state(facing_idx) else {
        return BehaviorOutcome::default();
    };
    if !registry.contains_id(extended_base) || !registry.contains_id(head_state) {
        return BehaviorOutcome::default();
    }

    let Some(head_pos) = pos.checked_offset(facing) else {
        return BehaviorOutcome::default();
    };
    if !is_loaded_in_bounds(world, head_pos) {
        return BehaviorOutcome::default();
    }

    // Scan up to PISTON_PUSH_LIMIT (12) movable blocks; abort with zero edits on any blocker.
    let mut pushed: [(BlockPos, BlockStateId); PISTON_PUSH_LIMIT] =
        [(pos, BlockStateId::AIR); PISTON_PUSH_LIMIT];
    let mut pushed_len: usize = 0;
    let mut cur = head_pos;
    let term_pos: BlockPos;
    let popped_state: Option<BlockStateId>;

    loop {
        if !is_loaded_in_bounds(world, cur) {
            return BehaviorOutcome::default();
        }
        let cur_state = world.get_block(cur);
        match classify_piston_block(cur_state, registry) {
            PistonBlockClass::Empty => {
                term_pos = cur;
                popped_state = None;
                break;
            }
            PistonBlockClass::Poppable => {
                term_pos = cur;
                popped_state = Some(cur_state);
                break;
            }
            PistonBlockClass::Immovable => {
                return BehaviorOutcome::default();
            }
            PistonBlockClass::Movable => {
                if pushed_len == PISTON_PUSH_LIMIT {
                    // 13th cell occupied by a movable block -> fail silently.
                    return BehaviorOutcome::default();
                }
                pushed[pushed_len] = (cur, cur_state);
                pushed_len += 1;
                let Some(next) = cur.checked_offset(facing) else {
                    return BehaviorOutcome::default();
                };
                cur = next;
            }
        }
    }

    let mut outcome = BehaviorOutcome::default();

    // Commit shifts farthest-first so every cell is written exactly once.
    let mut idx = pushed_len;
    while idx > 0 {
        idx -= 1;
        let (src_pos, block_state) = pushed[idx];
        let dst_pos = src_pos.offset(facing);
        let _ = commit_edit(world, registry, dst_pos, block_state, &mut outcome);
    }
    let _ = commit_edit(world, registry, head_pos, head_state, &mut outcome);
    let _ = commit_edit(world, registry, pos, extended_base, &mut outcome);

    // Wake every moved block itself (e.g., pushed sand falls, pushed TNT checks power,
    // pushed lamps/retracted pistons react) and the 6-neighbors of every edited cell.
    let edit_count = outcome.edits.len();
    for i in 0..edit_count {
        let edit_pos = outcome.edits[i].pos;
        if edit_pos != pos {
            let new_state = world.get_block(edit_pos);
            if let Some(req) = engine.schedule_request_for(registry, edit_pos, new_state) {
                outcome.push_schedule(req);
            }
        }
        schedule_neighbors_except(engine, registry, world, edit_pos, pos, &mut outcome);
    }

    if let Some(popped) = popped_state {
        schedule_removed_redstone_wakeups(
            engine,
            world,
            registry,
            term_pos,
            popped,
            Some(pos),
            &mut outcome,
        );
    }

    // If extending depowered the piston itself (e.g. pushed away its own power conductor
    // or popped the wire powering it), schedule the piston to retract on the next cycle.
    if !is_piston_powered(world, registry, pos, facing) {
        if let Some(req) = engine.schedule_request_for(registry, pos, extended_base) {
            outcome.push_schedule(req);
        }
    }

    outcome
}

fn retract(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    sticky: bool,
    facing_idx: u8,
    facing: Direction,
) -> BehaviorOutcome {
    let Some(retracted_base) = builtin::piston_state(sticky, false, facing_idx) else {
        return BehaviorOutcome::default();
    };
    let Some(expected_head) = builtin::piston_head_state(facing_idx) else {
        return BehaviorOutcome::default();
    };
    if !registry.contains_id(retracted_base) {
        return BehaviorOutcome::default();
    }

    let head_pos_opt = pos.checked_offset(facing);
    if let Some(head_pos) = head_pos_opt {
        // Mirror `try_extend`'s atomic border policy: never retract the base
        // while its head cell sits in an unloaded chunk, or the head would be
        // permanently orphaned across the chunk border.
        if head_pos.is_in_bounds() && !world.contains_chunk(head_pos.chunk_pos()) {
            return BehaviorOutcome::default();
        }
    }

    let mut outcome = BehaviorOutcome::default();
    let mut pulled_into_head = false;

    if let Some(head_pos) = head_pos_opt {
        if is_loaded_in_bounds(world, head_pos) && world.get_block(head_pos) == expected_head {
            if sticky {
                if let Some(pull_pos) = head_pos.checked_offset(facing) {
                    if is_loaded_in_bounds(world, pull_pos) {
                        let pull_state = world.get_block(pull_pos);
                        if matches!(
                            classify_piston_block(pull_state, registry),
                            PistonBlockClass::Movable
                        ) {
                            let _ =
                                commit_edit(world, registry, head_pos, pull_state, &mut outcome);
                            let _ =
                                commit_edit(world, registry, pull_pos, builtin::AIR, &mut outcome);
                            pulled_into_head = true;
                        }
                    }
                }
            }
            if !pulled_into_head {
                let _ = commit_edit(world, registry, head_pos, builtin::AIR, &mut outcome);
            }
        }
    }

    let _ = commit_edit(world, registry, pos, retracted_base, &mut outcome);

    let edit_count = outcome.edits.len();
    for i in 0..edit_count {
        let edit_pos = outcome.edits[i].pos;
        if edit_pos != pos {
            let new_state = world.get_block(edit_pos);
            if let Some(req) = engine.schedule_request_for(registry, edit_pos, new_state) {
                outcome.push_schedule(req);
            }
        }
        schedule_neighbors_except(engine, registry, world, edit_pos, pos, &mut outcome);
    }

    // If retracting re-powered the piston (e.g. sticky piston pulled a powered setup),
    // schedule the base to react.
    if is_piston_powered(world, registry, pos, facing) {
        if let Some(req) = engine.schedule_request_for(registry, pos, retracted_base) {
            outcome.push_schedule(req);
        }
    }

    outcome
}

fn schedule_neighbors_except(
    engine: &BehaviorEngine,
    registry: &Registry,
    world: &World,
    center: BlockPos,
    skip_pos: BlockPos,
    outcome: &mut BehaviorOutcome,
) {
    for dir in NEIGHBOR_ORDER {
        let Some(n_pos) = center.checked_offset(dir) else {
            continue;
        };
        if n_pos == skip_pos || !is_loaded_in_bounds(world, n_pos) {
            continue;
        }
        if let Some(req) = engine.schedule_request_for(registry, n_pos, world.get_block(n_pos)) {
            outcome.push_schedule(req);
        }
    }
}
