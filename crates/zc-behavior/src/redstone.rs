use zc_registry::{builtin, BlockStateId, Registry, RenderLayer};
use zc_world::{BlockPos, Direction, World};

use crate::{
    commit_edit, is_lever, is_loaded_in_bounds, is_redstone_lamp, is_redstone_torch, is_tnt,
    is_tnt_primed, BehaviorEngine, BehaviorOutcome, MAX_REDSTONE_POWER, NEIGHBOR_ORDER,
};

/// Returns `true` if `state` is a block that reacts to redstone power updates
/// (wire, redstone torch, redstone lamp, unprimed TNT, piston base, or command block).
/// Levers are excluded because levers never change state inside `zc-behavior`.
pub(crate) const fn is_redstone_reactive(state: BlockStateId) -> bool {
    builtin::is_redstone_wire(state)
        || is_redstone_torch(state)
        || is_redstone_lamp(state)
        || builtin::is_note_block(state)
        || is_tnt(state)
        || builtin::is_piston_base(state)
        || builtin::is_command_block(state)
}

/// Returns `true` if `source_state` emits strong power (`15`) in
/// `dir_from_source_to_target`.
///
/// - `LEVER_ON` emits power 15 in all 6 cardinal directions.
/// - `REDSTONE_TORCH` (lit) emits power 15 in all directions except `Down`.
/// - All other states emit no power.
pub(crate) const fn source_powers_direction(
    source_state: BlockStateId,
    dir_from_source_to_target: Direction,
) -> bool {
    if source_state.get() == builtin::LEVER_ON.get()
        || source_state.get() == builtin::REDSTONE_BLOCK.get()
    {
        return true;
    }
    if source_state.get() == builtin::REDSTONE_TORCH.get() {
        return !matches!(dir_from_source_to_target, Direction::Down);
    }
    false
}

/// Returns `true` if `state` is a full-cube opaque solid conductor in the v1
/// redstone model.
///
/// Redstone lamps (`REDSTONE_LAMP` and `REDSTONE_LAMP_LIT`), piston bases,
/// piston heads, primed TNT, and command blocks are explicitly non-conductors
/// so devices never relay power to adjacent components as solid conductors.
#[must_use]
pub fn is_redstone_conductor(state: BlockStateId, registry: &Registry) -> bool {
    if state.is_air()
        || is_redstone_lamp(state)
        || is_tnt_primed(state)
        || builtin::is_piston_base(state)
        || builtin::is_piston_head(state)
        || builtin::is_command_block(state)
    {
        return false;
    }
    match registry.get(state) {
        Some(def) => {
            def.is_full_cube()
                && def.has_collision
                && matches!(def.render_layer, RenderLayer::Opaque)
        }
        None => false,
    }
}

/// Returns `true` if `pos` holds a solid full-cube block that can support
/// redstone wire directly above it.
fn is_wire_support(state: BlockStateId, registry: &Registry) -> bool {
    if state.is_air() {
        return false;
    }
    match registry.get(state) {
        Some(def) => {
            def.is_full_cube()
                && def.has_collision
                && !matches!(def.render_layer, RenderLayer::Fluid)
        }
        None => false,
    }
}

pub(crate) fn has_wire_support_below(world: &World, registry: &Registry, pos: BlockPos) -> bool {
    let below = match pos.checked_offset(Direction::Down) {
        Some(p) if is_loaded_in_bounds(world, p) => p,
        _ => return false,
    };
    is_wire_support(world.get_block(below), registry)
}

/// Returns `true` if `pos` is a loaded, in-bounds redstone conductor adjacent
/// to a power source (`LEVER_ON` in any direction, or lit `REDSTONE_TORCH` in
/// any direction except directly above `pos`).
#[must_use]
pub fn is_strongly_powered_solid(world: &World, registry: &Registry, pos: BlockPos) -> bool {
    if !is_loaded_in_bounds(world, pos) {
        return false;
    }
    if !is_redstone_conductor(world.get_block(pos), registry) {
        return false;
    }
    for dir in NEIGHBOR_ORDER {
        if let Some(n_pos) = pos.checked_offset(dir) {
            if is_loaded_in_bounds(world, n_pos) {
                let n_state = world.get_block(n_pos);
                if source_powers_direction(n_state, dir.opposite()) {
                    return true;
                }
            }
        }
    }
    false
}

/// Returns `true` if `pos` is a loaded, in-bounds redstone conductor adjacent
/// to at least one powered redstone wire (`power > 0`).
#[must_use]
pub fn is_weakly_powered_solid(world: &World, registry: &Registry, pos: BlockPos) -> bool {
    if !is_loaded_in_bounds(world, pos) {
        return false;
    }
    if !is_redstone_conductor(world.get_block(pos), registry) {
        return false;
    }
    for dir in NEIGHBOR_ORDER {
        if let Some(n_pos) = pos.checked_offset(dir) {
            if is_loaded_in_bounds(world, n_pos) {
                if let Some(power) = builtin::redstone_wire_power(world.get_block(n_pos)) {
                    if power > 0 {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// Shared single-neighbor power check used by lamps, TNT priming, and pistons.
///
/// Returns `true` if loaded, in-bounds `n_pos` powers an adjacent target in
/// `dir_from_neighbor_to_target` via an active source, a powered wire (`> 0`),
/// or a strongly powered solid conductor.
pub(crate) fn is_neighbor_powering(
    world: &World,
    registry: &Registry,
    n_pos: BlockPos,
    dir_from_neighbor_to_target: Direction,
) -> bool {
    let n_state = world.get_block(n_pos);
    if source_powers_direction(n_state, dir_from_neighbor_to_target) {
        return true;
    }
    if let Some(w) = builtin::redstone_wire_power(n_state) {
        if w > 0 {
            return true;
        }
    }
    is_strongly_powered_solid(world, registry, n_pos)
}

/// Computes the target wire power (`0..=15`) for a wire cell at `pos`.
///
/// Exact v1 formula:
/// - Adjacent active source (respecting torch downward exclusion) or adjacent
///   strongly powered solid contributes `15`.
/// - Adjacent wire with power `w` contributes `w.saturating_sub(1)`.
/// - All other neighbors contribute `0`.
/// - Result is the maximum over the 6 loaded, in-bounds cardinal neighbors.
#[must_use]
pub fn compute_wire_power(world: &World, registry: &Registry, pos: BlockPos) -> u8 {
    if !is_loaded_in_bounds(world, pos) {
        return 0;
    }
    let mut best: u8 = 0;
    for dir in NEIGHBOR_ORDER {
        let n_pos = match pos.checked_offset(dir) {
            Some(p) if is_loaded_in_bounds(world, p) => p,
            _ => continue,
        };
        let n_state = world.get_block(n_pos);
        if source_powers_direction(n_state, dir.opposite()) {
            return MAX_REDSTONE_POWER;
        }
        if is_strongly_powered_solid(world, registry, n_pos) {
            return MAX_REDSTONE_POWER;
        }
        if let Some(w) = builtin::redstone_wire_power(n_state) {
            let candidate = w.saturating_sub(1);
            if candidate > best {
                best = candidate;
            }
        }
    }
    // Diagonal conduction: dust climbs/descends one-block steps.
    // Up-diagonal is cut by a conductor directly above this wire;
    // down-diagonal is cut by a conductor above the lower wire.
    let above_pos = pos.checked_offset(Direction::Up);
    let above_is_conductor = above_pos.is_some_and(|p| {
        is_loaded_in_bounds(world, p) && is_redstone_conductor(world.get_block(p), registry)
    });
    for dir in [
        Direction::South,
        Direction::North,
        Direction::East,
        Direction::West,
    ] {
        let Some(side) = pos.checked_offset(dir) else {
            continue;
        };
        if !above_is_conductor {
            if let Some(up_diag) = side.checked_offset(Direction::Up) {
                if is_loaded_in_bounds(world, up_diag) {
                    if let Some(w) = builtin::redstone_wire_power(world.get_block(up_diag)) {
                        best = best.max(w.saturating_sub(1));
                    }
                }
            }
        }
        let side_is_conductor = is_loaded_in_bounds(world, side)
            && is_redstone_conductor(world.get_block(side), registry);
        if !side_is_conductor {
            if let Some(down_diag) = side.checked_offset(Direction::Down) {
                if is_loaded_in_bounds(world, down_diag) {
                    if let Some(w) = builtin::redstone_wire_power(world.get_block(down_diag)) {
                        best = best.max(w.saturating_sub(1));
                    }
                }
            }
        }
    }
    best
}

/// Returns `true` if a redstone lamp at `pos` should be lit (`REDSTONE_LAMP_LIT`).
///
/// A lamp is powered when any loaded, in-bounds cardinal neighbor is an active
/// source powering `pos`, a wire with `power > 0`, or a strongly powered solid.
#[must_use]
pub fn is_lamp_powered(world: &World, registry: &Registry, pos: BlockPos) -> bool {
    if !is_loaded_in_bounds(world, pos) {
        return false;
    }
    for dir in NEIGHBOR_ORDER {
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

/// Returns `true` if a redstone torch at `pos` is inhibited (should turn off).
///
/// A torch is inhibited when the cell directly below it (`pos + Down`) is:
/// - a powered wire (`power > 0`),
/// - a source powering `pos` (`LEVER_ON` or lit `REDSTONE_TORCH`),
/// - a strongly powered solid conductor, or
/// - a weakly powered solid conductor (e.g. stone with a powered wire under or beside it).
#[must_use]
pub fn is_torch_inhibited(world: &World, registry: &Registry, pos: BlockPos) -> bool {
    if !is_loaded_in_bounds(world, pos) {
        return false;
    }
    let below = match pos.checked_offset(Direction::Down) {
        Some(p) if is_loaded_in_bounds(world, p) => p,
        _ => return false,
    };
    let below_state = world.get_block(below);
    if source_powers_direction(below_state, Direction::Up) {
        return true;
    }
    if let Some(w) = builtin::redstone_wire_power(below_state) {
        if w > 0 {
            return true;
        }
    }
    is_strongly_powered_solid(world, registry, below)
        || is_weakly_powered_solid(world, registry, below)
}

pub(crate) fn step_redstone(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: BlockStateId,
) -> BehaviorOutcome {
    if let Some(current_power) = builtin::redstone_wire_power(state) {
        return step_wire(engine, world, registry, pos, current_power);
    }
    if is_redstone_torch(state) {
        return step_torch(engine, world, registry, pos, state);
    }
    if is_redstone_lamp(state) {
        return step_lamp(world, registry, pos, state);
    }
    if is_lever(state) {
        return step_lever(engine, world, registry, pos);
    }
    BehaviorOutcome::default()
}

fn step_wire(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    current_power: u8,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();

    // Wire without a solid full-cube below pops to AIR (no drops in v1).
    if !has_wire_support_below(world, registry, pos) {
        if commit_edit(world, registry, pos, builtin::AIR, &mut outcome) {
            engine.schedule_eligible_neighbors(registry, world, pos, &mut outcome);
            schedule_torches_on_adjacent_conductors(engine, world, registry, pos, &mut outcome);
        }
        return outcome;
    }

    let desired = compute_wire_power(world, registry, pos);
    if desired == current_power {
        return outcome;
    }

    if let Some(new_state) = builtin::redstone_wire_state(desired) {
        if commit_edit(world, registry, pos, new_state, &mut outcome) {
            schedule_direct_reactive_neighbors(engine, registry, world, pos, true, &mut outcome);
            schedule_diagonal_wires(engine, registry, world, pos, &mut outcome);
            schedule_torches_on_adjacent_conductors(engine, world, registry, pos, &mut outcome);
        }
    }

    outcome
}

fn step_torch(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    current_state: BlockStateId,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    let desired_state = if is_torch_inhibited(world, registry, pos) {
        builtin::REDSTONE_TORCH_OFF
    } else {
        builtin::REDSTONE_TORCH
    };

    if desired_state == current_state {
        return outcome;
    }

    if commit_edit(world, registry, pos, desired_state, &mut outcome) {
        // Lit torch powers all directions EXCEPT Down.
        schedule_source_neighborhood(engine, world, registry, pos, false, &mut outcome);
    }

    outcome
}

fn step_lamp(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    current_state: BlockStateId,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    let desired_state = if is_lamp_powered(world, registry, pos) {
        builtin::REDSTONE_LAMP_LIT
    } else {
        builtin::REDSTONE_LAMP
    };

    if desired_state != current_state {
        let _ = commit_edit(world, registry, pos, desired_state, &mut outcome);
    }

    outcome
}

fn step_lever(
    engine: &BehaviorEngine,
    world: &World,
    registry: &Registry,
    pos: BlockPos,
) -> BehaviorOutcome {
    // Lever never changes state in behavior; it only wakes its neighborhood.
    let mut outcome = BehaviorOutcome::default();
    schedule_source_neighborhood(engine, world, registry, pos, true, &mut outcome);
    outcome
}

pub(crate) fn schedule_direct_reactive_neighbors(
    engine: &BehaviorEngine,
    registry: &Registry,
    world: &World,
    center: BlockPos,
    include_down: bool,
    outcome: &mut BehaviorOutcome,
) {
    for dir in NEIGHBOR_ORDER {
        if !include_down && matches!(dir, Direction::Down) {
            continue;
        }
        if let Some(n_pos) = center.checked_offset(dir) {
            if is_loaded_in_bounds(world, n_pos) {
                let n_state = world.get_block(n_pos);
                if is_redstone_reactive(n_state) {
                    if let Some(req) = engine.schedule_request_for(registry, n_pos, n_state) {
                        outcome.push_schedule(req);
                    }
                }
            }
        }
    }
}

/// Schedules redstone torches sitting directly on top (`S + Up`) of any solid
/// conductor `S` adjacent to `center` (for weak-power changes from wire).
pub(crate) fn schedule_torches_on_adjacent_conductors(
    engine: &BehaviorEngine,
    world: &World,
    registry: &Registry,
    center: BlockPos,
    outcome: &mut BehaviorOutcome,
) {
    for dir in NEIGHBOR_ORDER {
        let s_pos = match center.checked_offset(dir) {
            Some(p) if is_loaded_in_bounds(world, p) => p,
            _ => continue,
        };
        if !is_redstone_conductor(world.get_block(s_pos), registry) {
            continue;
        }
        if let Some(above) = s_pos.checked_offset(Direction::Up) {
            if above != center && is_loaded_in_bounds(world, above) {
                let above_state = world.get_block(above);
                if is_redstone_torch(above_state) {
                    if let Some(req) = engine.schedule_request_for(registry, above, above_state) {
                        outcome.push_schedule(req);
                    }
                }
            }
        }
    }
}

/// Schedules all reactive redstone blocks directly adjacent to a source at
/// `center`, plus all reactive redstone blocks adjacent to any solid conductor
/// directly adjacent to `center` (for strong-power changes).
fn schedule_source_neighborhood(
    engine: &BehaviorEngine,
    world: &World,
    registry: &Registry,
    center: BlockPos,
    include_down: bool,
    outcome: &mut BehaviorOutcome,
) {
    schedule_source_neighborhood_except(
        engine,
        world,
        registry,
        center,
        include_down,
        None,
        outcome,
    );
}

/// Schedules all reactive redstone blocks directly adjacent to a source at
/// `center`, plus all reactive redstone blocks adjacent to any solid conductor
/// directly adjacent to `center` (for strong-power changes), optionally skipping
/// `skip_pos` (e.g. a piston base that checks its own power separately).
pub(crate) fn schedule_source_neighborhood_except(
    engine: &BehaviorEngine,
    world: &World,
    registry: &Registry,
    center: BlockPos,
    include_down: bool,
    skip_pos: Option<BlockPos>,
    outcome: &mut BehaviorOutcome,
) {
    for dir in NEIGHBOR_ORDER {
        if !include_down && matches!(dir, Direction::Down) {
            continue;
        }
        let n_pos = match center.checked_offset(dir) {
            Some(p) if is_loaded_in_bounds(world, p) => p,
            _ => continue,
        };
        let n_state = world.get_block(n_pos);
        if is_redstone_reactive(n_state) {
            if Some(n_pos) != skip_pos {
                if let Some(req) = engine.schedule_request_for(registry, n_pos, n_state) {
                    outcome.push_schedule(req);
                }
            }
        } else if is_redstone_conductor(n_state, registry) {
            for dir2 in NEIGHBOR_ORDER {
                if let Some(outer_pos) = n_pos.checked_offset(dir2) {
                    if outer_pos != center
                        && Some(outer_pos) != skip_pos
                        && is_loaded_in_bounds(world, outer_pos)
                    {
                        let outer_state = world.get_block(outer_pos);
                        if is_redstone_reactive(outer_state) {
                            if let Some(req) =
                                engine.schedule_request_for(registry, outer_pos, outer_state)
                            {
                                outcome.push_schedule(req);
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Schedules distance-2 conductor-bridged wakeups after `removed_state` at
/// `removed_pos` is overwritten or destroyed (e.g. popped by a piston or
/// crushed by a falling block), optionally skipping `skip_pos`.
pub(crate) fn schedule_removed_redstone_wakeups(
    engine: &BehaviorEngine,
    world: &World,
    registry: &Registry,
    removed_pos: BlockPos,
    removed_state: BlockStateId,
    skip_pos: Option<BlockPos>,
    outcome: &mut BehaviorOutcome,
) {
    if removed_state.get() == builtin::LEVER_ON.get() {
        schedule_source_neighborhood_except(
            engine,
            world,
            registry,
            removed_pos,
            true,
            skip_pos,
            outcome,
        );
    } else if removed_state.get() == builtin::REDSTONE_TORCH.get() {
        schedule_source_neighborhood_except(
            engine,
            world,
            registry,
            removed_pos,
            false,
            skip_pos,
            outcome,
        );
    } else if builtin::redstone_wire_power(removed_state).unwrap_or(0) > 0 {
        schedule_torches_on_adjacent_conductors(engine, world, registry, removed_pos, outcome);
    }
}

/// Wakes wires one step up/down diagonally (dust step conduction).
pub(crate) fn schedule_diagonal_wires(
    engine: &BehaviorEngine,
    registry: &Registry,
    world: &World,
    center: BlockPos,
    outcome: &mut BehaviorOutcome,
) {
    for dir in [
        Direction::South,
        Direction::North,
        Direction::East,
        Direction::West,
    ] {
        let Some(side) = center.checked_offset(dir) else {
            continue;
        };
        for vert in [Direction::Up, Direction::Down] {
            if let Some(diag) = side.checked_offset(vert) {
                if is_loaded_in_bounds(world, diag) {
                    let st = world.get_block(diag);
                    if builtin::is_redstone_wire(st) {
                        if let Some(req) = engine.schedule_request_for(registry, diag, st) {
                            outcome.push_schedule(req);
                        }
                    }
                }
            }
        }
    }
}
