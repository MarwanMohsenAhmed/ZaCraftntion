use std::collections::{HashSet, VecDeque};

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

/// Classification of a block encountered in a piston's push/pull cluster.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum PistonBlockClass {
    Empty,
    Poppable,
    Movable,
    Immovable,
}

fn classify_piston_block(state: BlockStateId, registry: &Registry) -> PistonBlockClass {
    if state.is_air() {
        return PistonBlockClass::Empty;
    }
    if is_tnt_primed(state)
        || builtin::is_piston_head(state)
        || builtin::is_command_block(state)
        || (builtin::is_piston_base(state) && builtin::piston_is_extended(state))
    {
        return PistonBlockClass::Immovable;
    }
    if builtin::fluid_kind(state).is_some()
        || builtin::is_redstone_wire(state)
        || state.get() == builtin::TORCH.get()
        || is_redstone_torch(state)
        || is_lever(state)
    {
        return PistonBlockClass::Poppable;
    }
    match registry.get(state) {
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

/// Returns `true` if `state` is a sticky adhesion block (`SLIME_BLOCK` or `HONEY_BLOCK`).
#[inline]
const fn is_adhesion_block(state: BlockStateId) -> bool {
    state.get() == builtin::SLIME_BLOCK.get() || state.get() == builtin::HONEY_BLOCK.get()
}

/// Returns `true` if an adhesion block `src` (`SLIME_BLOCK` or `HONEY_BLOCK`) sticks
/// to adjacent block `neighbor`.
///
/// Minecraft Java rule: slime and honey stick to all movable blocks EXCEPT each other.
#[inline]
const fn adhesion_sticks_to(src: BlockStateId, neighbor: BlockStateId) -> bool {
    if src.get() == builtin::SLIME_BLOCK.get() && neighbor.get() == builtin::HONEY_BLOCK.get() {
        return false;
    }
    if src.get() == builtin::HONEY_BLOCK.get() && neighbor.get() == builtin::SLIME_BLOCK.get() {
        return false;
    }
    true
}

/// Resolved cluster of blocks to shift by one cell in `move_dir`, plus any
/// poppable blocks that will be overwritten.
struct PistonMovePlan {
    moved: Vec<(BlockPos, BlockStateId)>,
    popped: Vec<(BlockPos, BlockStateId)>,
}

/// Resolves a piston push or sticky-pull cluster starting at `start_pos` moving
/// in `move_dir`, respecting slime/honey adhesion and the 12-block limit.
///
/// `piston_base` (and optional `piston_head`) are excluded from adhesion drag and
/// cannot be overwritten (except `piston_head` during retract, which is vacated).
fn resolve_piston_cluster(
    world: &World,
    registry: &Registry,
    start_pos: BlockPos,
    move_dir: Direction,
    piston_base: BlockPos,
    vacating_head: Option<BlockPos>,
) -> Option<PistonMovePlan> {
    let mut moved: Vec<(BlockPos, BlockStateId)> = Vec::new();
    let mut moved_set: HashSet<BlockPos> = HashSet::new();
    let mut popped: Vec<(BlockPos, BlockStateId)> = Vec::new();
    let mut popped_set: HashSet<BlockPos> = HashSet::new();
    let mut queue: VecDeque<BlockPos> = VecDeque::new();

    if !is_loaded_in_bounds(world, start_pos) {
        return None;
    }
    let start_state = world.get_block(start_pos);
    match classify_piston_block(start_state, registry) {
        PistonBlockClass::Empty => {
            return Some(PistonMovePlan { moved, popped });
        }
        PistonBlockClass::Poppable => {
            popped.push((start_pos, start_state));
            return Some(PistonMovePlan { moved, popped });
        }
        PistonBlockClass::Immovable => return None,
        PistonBlockClass::Movable => {
            moved_set.insert(start_pos);
            moved.push((start_pos, start_state));
            queue.push_back(start_pos);
        }
    }

    while let Some(cur) = queue.pop_front() {
        let cur_state = world.get_block(cur);

        // 1. Advance along `move_dir`: the destination cell must be empty, poppable,
        //    the vacating piston head (on retract), already in `moved_set`, or a movable block.
        let dst = cur.checked_offset(move_dir)?;
        if !is_loaded_in_bounds(world, dst) || dst == piston_base {
            return None;
        }
        if Some(dst) != vacating_head && !moved_set.contains(&dst) {
            let dst_state = world.get_block(dst);
            match classify_piston_block(dst_state, registry) {
                PistonBlockClass::Empty => {}
                PistonBlockClass::Poppable => {
                    if popped_set.insert(dst) {
                        popped.push((dst, dst_state));
                    }
                }
                PistonBlockClass::Immovable => return None,
                PistonBlockClass::Movable => {
                    if moved.len() >= PISTON_PUSH_LIMIT {
                        return None;
                    }
                    moved_set.insert(dst);
                    moved.push((dst, dst_state));
                    queue.push_back(dst);
                }
            }
        }

        // 2. If `cur` is a slime or honey block, drag all 6 adjacent compatible movable blocks.
        if is_adhesion_block(cur_state) {
            for dir in NEIGHBOR_ORDER {
                let Some(adj) = cur.checked_offset(dir) else {
                    continue;
                };
                if adj == piston_base
                    || Some(adj) == vacating_head
                    || !is_loaded_in_bounds(world, adj)
                    || moved_set.contains(&adj)
                {
                    continue;
                }
                let adj_state = world.get_block(adj);
                if !adhesion_sticks_to(cur_state, adj_state) {
                    continue;
                }
                if matches!(
                    classify_piston_block(adj_state, registry),
                    PistonBlockClass::Movable
                ) {
                    if moved.len() >= PISTON_PUSH_LIMIT {
                        return None;
                    }
                    moved_set.insert(adj);
                    moved.push((adj, adj_state));
                    queue.push_back(adj);
                }
            }
        }
    }

    Some(PistonMovePlan { moved, popped })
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

    let Some(plan) = resolve_piston_cluster(world, registry, head_pos, facing, pos, None) else {
        return BehaviorOutcome::default();
    };

    let mut outcome = BehaviorOutcome::default();

    // Destinations of moved blocks.
    let dst_set: HashSet<BlockPos> = plan.moved.iter().map(|&(p, _)| p.offset(facing)).collect();

    // Clear source cells that are neither overwritten by another moved block nor by the piston head.
    for &(src_pos, _) in &plan.moved {
        if src_pos != head_pos && !dst_set.contains(&src_pos) {
            let _ = commit_edit(world, registry, src_pos, builtin::AIR, &mut outcome);
        }
    }

    // Write all moved blocks to their destination cells (reverse order matches collinear shift).
    for &(src_pos, block_state) in plan.moved.iter().rev() {
        let dst_pos = src_pos.offset(facing);
        let _ = commit_edit(world, registry, dst_pos, block_state, &mut outcome);
    }

    let _ = commit_edit(world, registry, head_pos, head_state, &mut outcome);
    let _ = commit_edit(world, registry, pos, extended_base, &mut outcome);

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

    for (pop_pos, popped) in plan.popped {
        schedule_removed_redstone_wakeups(
            engine,
            world,
            registry,
            pop_pos,
            popped,
            Some(pos),
            &mut outcome,
        );
    }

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
        if head_pos.is_in_bounds() && !world.contains_chunk(head_pos.chunk_pos()) {
            return BehaviorOutcome::default();
        }
    }

    let mut outcome = BehaviorOutcome::default();
    let mut pulled_into_head = false;
    let pull_dir = facing.opposite();

    if let Some(head_pos) = head_pos_opt {
        if is_loaded_in_bounds(world, head_pos) && world.get_block(head_pos) == expected_head {
            if sticky {
                if let Some(pull_pos) = head_pos.checked_offset(facing) {
                    if is_loaded_in_bounds(world, pull_pos) {
                        if let Some(plan) = resolve_piston_cluster(
                            world,
                            registry,
                            pull_pos,
                            pull_dir,
                            pos,
                            Some(head_pos),
                        ) {
                            if !plan.moved.is_empty() {
                                let dst_set: HashSet<BlockPos> = plan
                                    .moved
                                    .iter()
                                    .map(|&(p, _)| p.offset(pull_dir))
                                    .collect();
                                for &(src_pos, block_state) in &plan.moved {
                                    let dst_pos = src_pos.offset(pull_dir);
                                    let _ = commit_edit(
                                        world,
                                        registry,
                                        dst_pos,
                                        block_state,
                                        &mut outcome,
                                    );
                                }
                                for &(src_pos, _) in &plan.moved {
                                    if !dst_set.contains(&src_pos) {
                                        let _ = commit_edit(
                                            world,
                                            registry,
                                            src_pos,
                                            builtin::AIR,
                                            &mut outcome,
                                        );
                                    }
                                }
                                for (pop_pos, popped) in plan.popped {
                                    schedule_removed_redstone_wakeups(
                                        engine,
                                        world,
                                        registry,
                                        pop_pos,
                                        popped,
                                        Some(pos),
                                        &mut outcome,
                                    );
                                }
                                pulled_into_head = true;
                            }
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
