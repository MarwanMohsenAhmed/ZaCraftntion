//! Analog redstone (`0..=15`) power evaluation and component step rules.

use zc_registry::builtin::{self, ComparatorMode, HorizontalFacing, PlateKind, RailKind};
use zc_registry::{BlockStateId, Registry, RenderLayer};
use zc_world::{BlockEntity, BlockPos, ContainerKind, Direction, World};

use crate::doors::dir_from_horizontal;
use crate::piston::direction_from_facing;
use crate::{
    commit_edit, is_lever, is_loaded_in_bounds, is_redstone_lamp, is_redstone_torch, is_tnt,
    is_tnt_primed, BehaviorEngine, BehaviorOutcome, ScheduleRequest, NEIGHBOR_ORDER,
    PRIORITY_REDSTONE,
};

/// Maximum tripwire span between two opposing tripwire hooks (Minecraft Java: 40).
pub const TRIPWIRE_MAX_LENGTH: i32 = 40;

/// Returns `true` if `state` is a block that reacts to redstone power updates.
pub(crate) const fn is_redstone_reactive(state: BlockStateId) -> bool {
    builtin::is_redstone_wire(state)
        || is_redstone_torch(state)
        || is_redstone_lamp(state)
        || builtin::is_note_block(state)
        || builtin::is_repeater(state)
        || builtin::is_comparator(state)
        || builtin::is_door(state)
        || builtin::is_trapdoor(state)
        || builtin::is_fence_gate(state)
        || builtin::is_rail(state)
        || is_tnt(state)
        || builtin::is_piston_base(state)
        || builtin::is_command_block(state)
}

/// Returns the **strong** redstone power (`0..=15`) emitted by `source_state`
/// in `dir_from_source_to_target`.
///
/// Strong power energizes an adjacent solid conductor so it relays power onward:
/// - **Lever**: `15` into its attached block only.
/// - **Redstone torch (lit)**: `15` into `Direction::Up` only.
/// - **Button (powered)**: `15` into its attached block only.
/// - **Pressure plate**: `power` (`1..=15`) into `Direction::Down` only.
/// - **Repeater (powered)**: `15` into its front output (`facing`) only.
/// - **Comparator (`power > 0`)**: `power` into its front output (`facing`) only.
/// - **Observer (powered)**: `15` into its back output (`facing.opposite()`) only.
/// - **Tripwire hook (`attached && powered`)**: `15` into its attached wall (`facing.opposite()`) only.
/// - **Detector rail (powered)**: `15` into `Direction::Down` only.
/// - **Redstone block**: `0` (weak power only, never strongly powers solids).
#[must_use]
pub const fn strong_power_in_dir(
    source_state: BlockStateId,
    dir_from_source_to_target: Direction,
) -> u8 {
    if let Some((attached_dir, powered)) = builtin::lever_props(source_state) {
        if powered {
            if let Some(att) = direction_from_facing(attached_dir) {
                if matches!(
                    (att, dir_from_source_to_target),
                    (Direction::Up, Direction::Up)
                        | (Direction::Down, Direction::Down)
                        | (Direction::South, Direction::South)
                        | (Direction::North, Direction::North)
                        | (Direction::East, Direction::East)
                        | (Direction::West, Direction::West)
                ) {
                    return 15;
                }
            }
        }
        return 0;
    }
    if source_state.get() == builtin::REDSTONE_TORCH.get() {
        return if matches!(dir_from_source_to_target, Direction::Up) {
            15
        } else {
            0
        };
    }
    if let Some((_, attached_dir, powered)) = builtin::button_props(source_state) {
        if powered {
            if let Some(att) = direction_from_facing(attached_dir) {
                if att.index() == dir_from_source_to_target.index() {
                    return 15;
                }
            }
        }
        return 0;
    }
    if let Some((_, _, power)) = builtin::pressure_plate_props(source_state) {
        return if power > 0 && matches!(dir_from_source_to_target, Direction::Down) {
            power
        } else {
            0
        };
    }
    if let Some((facing, _, _, powered)) = builtin::repeater_props(source_state) {
        return if powered
            && dir_from_horizontal(facing).index() == dir_from_source_to_target.index()
        {
            15
        } else {
            0
        };
    }
    if let Some((facing, _, power)) = builtin::comparator_props(source_state) {
        return if power > 0
            && dir_from_horizontal(facing).index() == dir_from_source_to_target.index()
        {
            power
        } else {
            0
        };
    }
    if let Some((dir_idx, powered)) = builtin::observer_props(source_state) {
        if powered {
            if let Some(face_dir) = direction_from_facing(dir_idx) {
                if face_dir.opposite().index() == dir_from_source_to_target.index() {
                    return 15;
                }
            }
        }
        return 0;
    }
    if let Some((facing, attached, powered)) = builtin::tripwire_hook_props(source_state) {
        return if attached
            && powered
            && dir_from_horizontal(facing.opposite()).index() == dir_from_source_to_target.index()
        {
            15
        } else {
            0
        };
    }
    if let Some((RailKind::Detector, _, powered)) = builtin::rail_props(source_state) {
        return if powered && matches!(dir_from_source_to_target, Direction::Down) {
            15
        } else {
            0
        };
    }
    0
}

/// Returns the **weak** redstone power (`0..=15`) emitted by `source_state`
/// in `dir_from_source_to_target`.
///
/// Weak power directly energizes adjacent components (wires, lamps, pistons, doors,
/// rails, repeaters, comparators) without turning adjacent solid blocks into relays.
#[must_use]
pub const fn weak_power_in_dir(
    source_state: BlockStateId,
    dir_from_source_to_target: Direction,
) -> u8 {
    if let Some((_, powered)) = builtin::lever_props(source_state) {
        return if powered { 15 } else { 0 };
    }
    if source_state.get() == builtin::REDSTONE_BLOCK.get() {
        return 15;
    }
    if source_state.get() == builtin::REDSTONE_TORCH.get() {
        return if matches!(dir_from_source_to_target, Direction::Down) {
            0
        } else {
            15
        };
    }
    if let Some((_, _, powered)) = builtin::button_props(source_state) {
        return if powered { 15 } else { 0 };
    }
    if let Some((_, _, power)) = builtin::pressure_plate_props(source_state) {
        return power;
    }
    if let Some((facing, _, _, powered)) = builtin::repeater_props(source_state) {
        return if powered
            && dir_from_horizontal(facing).index() == dir_from_source_to_target.index()
        {
            15
        } else {
            0
        };
    }
    if let Some((facing, _, power)) = builtin::comparator_props(source_state) {
        return if power > 0
            && dir_from_horizontal(facing).index() == dir_from_source_to_target.index()
        {
            power
        } else {
            0
        };
    }
    if let Some((dir_idx, powered)) = builtin::observer_props(source_state) {
        if powered {
            if let Some(face_dir) = direction_from_facing(dir_idx) {
                if face_dir.opposite().index() == dir_from_source_to_target.index() {
                    return 15;
                }
            }
        }
        return 0;
    }
    if let Some(power) = builtin::target_power(source_state) {
        return power;
    }
    if let Some((_, power)) = builtin::daylight_detector_props(source_state) {
        return power;
    }
    if let Some((_, attached, powered)) = builtin::tripwire_hook_props(source_state) {
        return if attached && powered { 15 } else { 0 };
    }
    if let Some((RailKind::Detector, _, powered)) = builtin::rail_props(source_state) {
        return if powered { 15 } else { 0 };
    }
    0
}

/// Returns `true` if `state` is a full-cube opaque solid conductor in the redstone model.
///
/// Redstone lamps, piston bases/heads, primed TNT, command blocks, observers,
/// and redstone blocks are non-conductors so devices do not relay as solid blocks.
/// Target blocks ARE solid conductors.
#[must_use]
pub fn is_redstone_conductor(state: BlockStateId, registry: &Registry) -> bool {
    if state.is_air()
        || is_redstone_lamp(state)
        || is_tnt_primed(state)
        || builtin::is_piston_base(state)
        || builtin::is_piston_head(state)
        || builtin::is_command_block(state)
        || builtin::is_observer(state)
        || state == builtin::REDSTONE_BLOCK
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

/// Returns the redstone power (`0..=15`) emitted by a trapped chest at `pos`
/// based on its `open_count`.
fn trapped_chest_power(world: &World, pos: BlockPos) -> u8 {
    if world.get_block(pos) != builtin::TRAPPED_CHEST {
        return 0;
    }
    match world.block_entity(pos) {
        Some(BlockEntity::Container {
            kind: ContainerKind::TrappedChest,
            open_count,
            ..
        }) => (*open_count).min(15) as u8,
        _ => 0,
    }
}

/// Returns the analog strong-power level (`0..=15`) of a solid conductor at `pos`.
#[must_use]
pub fn strong_power_of_solid(world: &World, registry: &Registry, pos: BlockPos) -> u8 {
    if !is_loaded_in_bounds(world, pos) {
        return 0;
    }
    if !is_redstone_conductor(world.get_block(pos), registry) {
        return 0;
    }
    let mut best: u8 = 0;
    for dir in NEIGHBOR_ORDER {
        if let Some(n_pos) = pos.checked_offset(dir) {
            if is_loaded_in_bounds(world, n_pos) {
                let n_state = world.get_block(n_pos);
                let mut p = strong_power_in_dir(n_state, dir.opposite());
                if matches!(dir.opposite(), Direction::Down) {
                    p = p.max(trapped_chest_power(world, n_pos));
                }
                if p > best {
                    best = p;
                    if best == 15 {
                        return 15;
                    }
                }
            }
        }
    }
    best
}

/// Returns the analog weak-power level (`0..=15`) of a solid conductor at `pos`
/// (from adjacent powered redstone wire).
#[must_use]
pub fn weak_power_of_solid(world: &World, registry: &Registry, pos: BlockPos) -> u8 {
    if !is_loaded_in_bounds(world, pos) {
        return 0;
    }
    if !is_redstone_conductor(world.get_block(pos), registry) {
        return 0;
    }
    let mut best: u8 = 0;
    for dir in NEIGHBOR_ORDER {
        if let Some(n_pos) = pos.checked_offset(dir) {
            if is_loaded_in_bounds(world, n_pos) {
                if let Some(power) = builtin::redstone_wire_power(world.get_block(n_pos)) {
                    if power > best {
                        best = power;
                    }
                }
            }
        }
    }
    best
}

/// Returns `true` if `pos` is a loaded, in-bounds redstone conductor strongly powered
/// (`strong_power_of_solid > 0`).
#[must_use]
pub fn is_strongly_powered_solid(world: &World, registry: &Registry, pos: BlockPos) -> bool {
    strong_power_of_solid(world, registry, pos) > 0
}

/// Returns `true` if `pos` is a loaded, in-bounds redstone conductor adjacent
/// to at least one powered redstone wire (`power > 0`).
#[must_use]
pub fn is_weakly_powered_solid(world: &World, registry: &Registry, pos: BlockPos) -> bool {
    weak_power_of_solid(world, registry, pos) > 0
}

/// Returns the analog redstone signal (`0..=15`) delivered by `n_pos` into an
/// adjacent target in `dir_from_neighbor_to_target`.
#[must_use]
pub fn signal_from_neighbor(
    world: &World,
    registry: &Registry,
    n_pos: BlockPos,
    dir_from_neighbor_to_target: Direction,
) -> u8 {
    if !is_loaded_in_bounds(world, n_pos) {
        return 0;
    }
    let n_state = world.get_block(n_pos);
    let mut best = strong_power_in_dir(n_state, dir_from_neighbor_to_target)
        .max(weak_power_in_dir(n_state, dir_from_neighbor_to_target))
        .max(trapped_chest_power(world, n_pos));
    if let Some(w) = builtin::redstone_wire_power(n_state) {
        best = best.max(w);
    }
    best = best.max(strong_power_of_solid(world, registry, n_pos));
    best
}

/// Shared single-neighbor power check used by lamps, TNT priming, pistons,
/// command blocks, doors, trapdoors, fence gates, and rails.
pub(crate) fn is_neighbor_powering(
    world: &World,
    registry: &Registry,
    n_pos: BlockPos,
    dir_from_neighbor_to_target: Direction,
) -> bool {
    signal_from_neighbor(world, registry, n_pos, dir_from_neighbor_to_target) > 0
}

/// Returns `true` if any cardinal neighbor of `pos` powers `pos`.
#[must_use]
pub fn is_position_powered(world: &World, registry: &Registry, pos: BlockPos) -> bool {
    if !is_loaded_in_bounds(world, pos) {
        return false;
    }
    for dir in NEIGHBOR_ORDER {
        let Some(n_pos) = pos.checked_offset(dir) else {
            continue;
        };
        if is_loaded_in_bounds(world, n_pos)
            && is_neighbor_powering(world, registry, n_pos, dir.opposite())
        {
            return true;
        }
    }
    false
}

/// Computes the target analog wire power (`0..=15`) for a wire cell at `pos`.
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
        let direct = strong_power_in_dir(n_state, dir.opposite())
            .max(weak_power_in_dir(n_state, dir.opposite()))
            .max(trapped_chest_power(world, n_pos));
        best = best.max(direct);
        best = best.max(strong_power_of_solid(world, registry, n_pos));
        if let Some(w) = builtin::redstone_wire_power(n_state) {
            best = best.max(w.saturating_sub(1));
        }
    }
    // Diagonal conduction: dust climbs/descends one-block steps.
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
#[must_use]
pub fn is_lamp_powered(world: &World, registry: &Registry, pos: BlockPos) -> bool {
    is_position_powered(world, registry, pos)
}

/// Returns `true` if a redstone torch at `pos` is inhibited (should turn off).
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
    if strong_power_in_dir(below_state, Direction::Up) > 0
        || weak_power_in_dir(below_state, Direction::Up) > 0
    {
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

/// Reads the rear input signal (`0..=15`) entering a diode (repeater or comparator)
/// at `pos` whose output faces `facing` (so input arrives from `facing.opposite()`).
#[must_use]
pub fn diode_rear_signal(
    world: &World,
    registry: &Registry,
    pos: BlockPos,
    facing: HorizontalFacing,
) -> u8 {
    let rear_dir = dir_from_horizontal(facing.opposite());
    let Some(rear_pos) = pos.checked_offset(rear_dir) else {
        return 0;
    };
    if !is_loaded_in_bounds(world, rear_pos) {
        return 0;
    }
    let direct = signal_from_neighbor(world, registry, rear_pos, rear_dir.opposite());
    let weak_solid = weak_power_of_solid(world, registry, rear_pos);
    direct.max(weak_solid)
}

/// Returns `true` if a repeater at `pos` facing `facing` is locked by a powered
/// repeater or powered comparator pointing directly into its left or right side.
#[must_use]
pub fn is_repeater_locked(world: &World, pos: BlockPos, facing: HorizontalFacing) -> bool {
    for side_facing in [facing.clockwise(), facing.counter_clockwise()] {
        let side_dir = dir_from_horizontal(side_facing);
        let Some(side_pos) = pos.checked_offset(side_dir) else {
            continue;
        };
        if !is_loaded_in_bounds(world, side_pos) {
            continue;
        }
        let s = world.get_block(side_pos);
        let into_me = side_facing.opposite();
        if let Some((rf, _, _, powered)) = builtin::repeater_props(s) {
            if powered && rf == into_me {
                return true;
            }
        }
        if let Some((cf, _, power)) = builtin::comparator_props(s) {
            if power > 0 && cf == into_me {
                return true;
            }
        }
    }
    false
}

/// Reads the side input signal (`0..=15`) for a comparator at `pos` facing `facing`.
/// In Minecraft Java, comparator side inputs read redstone dust, repeaters, comparators,
/// and redstone blocks directly adjacent on left/right.
#[must_use]
pub fn comparator_side_signal(world: &World, pos: BlockPos, facing: HorizontalFacing) -> u8 {
    let mut best: u8 = 0;
    for side_facing in [facing.clockwise(), facing.counter_clockwise()] {
        let side_dir = dir_from_horizontal(side_facing);
        let Some(side_pos) = pos.checked_offset(side_dir) else {
            continue;
        };
        if !is_loaded_in_bounds(world, side_pos) {
            continue;
        }
        let s = world.get_block(side_pos);
        let into_me = side_facing.opposite();
        if let Some(w) = builtin::redstone_wire_power(s) {
            best = best.max(w);
        } else if let Some((rf, _, _, powered)) = builtin::repeater_props(s) {
            if powered && rf == into_me {
                best = best.max(15);
            }
        } else if let Some((cf, _, power)) = builtin::comparator_props(s) {
            if cf == into_me {
                best = best.max(power);
            }
        } else if s == builtin::REDSTONE_BLOCK {
            best = best.max(15);
        }
    }
    best
}

/// Reads the rear input signal (`0..=15`) for a comparator at `pos` facing `facing`,
/// including block-entity container/furnace/lectern/jukebox/brewing-stand fill levels,
/// composter/beehive/respawn-anchor block states, and reading through a single solid block.
#[must_use]
pub fn comparator_rear_signal(
    world: &World,
    registry: &Registry,
    pos: BlockPos,
    facing: HorizontalFacing,
) -> u8 {
    let mut best = diode_rear_signal(world, registry, pos, facing);
    let rear_dir = dir_from_horizontal(facing.opposite());
    let Some(rear_pos) = pos.checked_offset(rear_dir) else {
        return best;
    };
    if !is_loaded_in_bounds(world, rear_pos) {
        return best;
    }
    let rear_state = world.get_block(rear_pos);
    best = best.max(block_comparator_override(world, rear_pos, rear_state));
    // Comparators can read containers/BEs through a single solid opaque block.
    if is_redstone_conductor(rear_state, registry) && best < 15 {
        if let Some(behind_pos) = rear_pos.checked_offset(rear_dir) {
            if is_loaded_in_bounds(world, behind_pos) {
                let behind_state = world.get_block(behind_pos);
                best = best.max(block_comparator_override(world, behind_pos, behind_state));
            }
        }
    }
    best
}

fn block_comparator_override(world: &World, pos: BlockPos, state: BlockStateId) -> u8 {
    let mut sig = world
        .block_entity(pos)
        .map_or(0, BlockEntity::comparator_signal);
    if let Some(lvl) = builtin::composter_level(state) {
        sig = sig.max(lvl);
    }
    if let Some(charges) = builtin::respawn_anchor_charges(state) {
        let anchor_sig = match charges {
            0 => 0,
            1 => 3,
            2 => 7,
            3 => 11,
            _ => 15,
        };
        sig = sig.max(anchor_sig);
    }
    if let Some((_, honey)) = builtin::beehive_props(state) {
        sig = sig.max(honey);
    }
    sig
}

/// Computes the analog output (`0..=15`) of a comparator at `pos` facing `facing` in `mode`.
#[must_use]
pub fn compute_comparator_output(
    world: &World,
    registry: &Registry,
    pos: BlockPos,
    facing: HorizontalFacing,
    mode: ComparatorMode,
) -> u8 {
    let rear = comparator_rear_signal(world, registry, pos, facing);
    let side = comparator_side_signal(world, pos, facing);
    match mode {
        ComparatorMode::Compare => {
            if rear >= side {
                rear
            } else {
                0
            }
        }
        ComparatorMode::Subtract => rear.saturating_sub(side),
    }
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
    if let Some((facing, delay, locked, powered)) = builtin::repeater_props(state) {
        return step_repeater(engine, world, registry, pos, facing, delay, locked, powered);
    }
    if let Some((facing, mode, power)) = builtin::comparator_props(state) {
        return step_comparator(engine, world, registry, pos, facing, mode, power);
    }
    if let Some((dir_idx, powered)) = builtin::observer_props(state) {
        return step_observer(engine, world, registry, pos, dir_idx, powered);
    }
    if let Some((family, attached_dir, powered)) = builtin::button_props(state) {
        return step_button_release(engine, world, registry, pos, family, attached_dir, powered);
    }
    if let Some((family, _kind, power)) = builtin::pressure_plate_props(state) {
        return step_plate_release(engine, world, registry, pos, family, power);
    }
    if let Some(power) = builtin::target_power(state) {
        return step_target_release(engine, world, registry, pos, power);
    }
    if let Some((facing, attached, powered)) = builtin::tripwire_hook_props(state) {
        return step_tripwire_hook_release(engine, world, registry, pos, facing, attached, powered);
    }
    if let Some((attached, powered)) = builtin::tripwire_props(state) {
        return step_tripwire_release(engine, world, registry, pos, attached, powered);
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
        // Lit torch strongly powers Up and weakly powers all directions except Down.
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
    let mut outcome = BehaviorOutcome::default();
    schedule_source_neighborhood(engine, world, registry, pos, true, &mut outcome);
    outcome
}

#[allow(clippy::too_many_arguments)]
fn step_repeater(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    facing: HorizontalFacing,
    delay: u8,
    cur_locked: bool,
    cur_powered: bool,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    let locked = is_repeater_locked(world, pos, facing);
    let desired_powered = if locked {
        cur_powered
    } else {
        diode_rear_signal(world, registry, pos, facing) > 0
    };
    let new_state = builtin::repeater_state(facing, delay, locked, desired_powered);
    if commit_edit(world, registry, pos, new_state, &mut outcome) {
        schedule_source_neighborhood(engine, world, registry, pos, false, &mut outcome);
    } else if locked != cur_locked {
        let _ = commit_edit(world, registry, pos, new_state, &mut outcome);
    }
    outcome
}

fn step_comparator(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    facing: HorizontalFacing,
    mode: ComparatorMode,
    cur_power: u8,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    let desired = compute_comparator_output(world, registry, pos, facing, mode);
    if desired == cur_power {
        return outcome;
    }
    let new_state = builtin::comparator_state(facing, mode, desired);
    if commit_edit(world, registry, pos, new_state, &mut outcome) {
        schedule_source_neighborhood(engine, world, registry, pos, false, &mut outcome);
    }
    outcome
}

fn step_observer(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    dir_idx: u8,
    cur_powered: bool,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    let next_powered = !cur_powered;
    let new_state = builtin::observer_state(dir_idx, next_powered);
    if commit_edit(world, registry, pos, new_state, &mut outcome) {
        schedule_source_neighborhood(engine, world, registry, pos, true, &mut outcome);
        if next_powered {
            // 2-tick pulse width: schedule turn-off in 2 game ticks.
            outcome.push_schedule(ScheduleRequest {
                pos,
                delay_ticks: 2,
                priority: PRIORITY_REDSTONE,
            });
        }
    }
    outcome
}

fn step_button_release(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    family: usize,
    attached_dir: u8,
    powered: bool,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    if !powered {
        return outcome;
    }
    if let Some(off_state) = builtin::button_state(family, attached_dir, false) {
        if commit_edit(world, registry, pos, off_state, &mut outcome) {
            schedule_source_neighborhood(engine, world, registry, pos, true, &mut outcome);
        }
    }
    outcome
}

fn step_plate_release(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    family: usize,
    power: u8,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    if power == 0 {
        return outcome;
    }
    if let Some(off_state) = builtin::pressure_plate_state(family, 0) {
        if commit_edit(world, registry, pos, off_state, &mut outcome) {
            schedule_source_neighborhood(engine, world, registry, pos, true, &mut outcome);
        }
    }
    outcome
}

fn step_target_release(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    power: u8,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    if power == 0 {
        return outcome;
    }
    if commit_edit(world, registry, pos, builtin::TARGET, &mut outcome) {
        schedule_source_neighborhood(engine, world, registry, pos, true, &mut outcome);
    }
    outcome
}

fn step_tripwire_hook_release(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    facing: HorizontalFacing,
    attached: bool,
    powered: bool,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    if !powered {
        return outcome;
    }
    let off = builtin::tripwire_hook_state(facing, attached, false);
    if commit_edit(world, registry, pos, off, &mut outcome) {
        schedule_source_neighborhood(engine, world, registry, pos, true, &mut outcome);
    }
    outcome
}

fn step_tripwire_release(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    attached: bool,
    powered: bool,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    if !powered {
        return outcome;
    }
    let off = builtin::tripwire_state(attached, false);
    if commit_edit(world, registry, pos, off, &mut outcome) {
        recompute_tripwire_around(engine, world, registry, pos, &mut outcome);
    }
    outcome
}

/// Scans along a tripwire line starting from a hook at `hook_pos` up to `TRIPWIRE_MAX_LENGTH`
/// (`40`) blocks, pairing opposite-facing hooks and propagating `attached` & `powered`.
pub(crate) fn recompute_tripwire_from_hook(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    hook_pos: BlockPos,
    outcome: &mut BehaviorOutcome,
) {
    let Some((facing, _, _)) = builtin::tripwire_hook_props(world.get_block(hook_pos)) else {
        return;
    };
    let dir = dir_from_horizontal(facing);
    let mut wires: Vec<(BlockPos, bool)> = Vec::new();
    let mut end_hook: Option<(BlockPos, HorizontalFacing)> = None;

    let mut cur = hook_pos;
    for _ in 0..=TRIPWIRE_MAX_LENGTH {
        let Some(next) = cur.checked_offset(dir) else {
            break;
        };
        if !is_loaded_in_bounds(world, next) {
            break;
        }
        let s = world.get_block(next);
        if let Some((_att, pw)) = builtin::tripwire_props(s) {
            wires.push((next, pw));
            cur = next;
        } else if let Some((other_facing, _, _)) = builtin::tripwire_hook_props(s) {
            if other_facing == facing.opposite() {
                end_hook = Some((next, other_facing));
            }
            break;
        } else {
            break;
        }
    }

    let paired = end_hook.is_some() && !wires.is_empty();
    let any_triggered = paired && wires.iter().any(|&(_, pw)| pw);

    let new_start = builtin::tripwire_hook_state(facing, paired, any_triggered);
    if commit_edit(world, registry, hook_pos, new_start, outcome) {
        schedule_source_neighborhood(engine, world, registry, hook_pos, true, outcome);
        if any_triggered {
            outcome.push_schedule(ScheduleRequest {
                pos: hook_pos,
                delay_ticks: 10,
                priority: PRIORITY_REDSTONE,
            });
        }
    }

    for &(wpos, wpw) in &wires {
        let nw = builtin::tripwire_state(paired, wpw);
        let _ = commit_edit(world, registry, wpos, nw, outcome);
    }

    if let Some((end_pos, end_facing)) = end_hook {
        let new_end = builtin::tripwire_hook_state(end_facing, paired, any_triggered);
        if commit_edit(world, registry, end_pos, new_end, outcome) {
            schedule_source_neighborhood(engine, world, registry, end_pos, true, outcome);
            if any_triggered {
                outcome.push_schedule(ScheduleRequest {
                    pos: end_pos,
                    delay_ticks: 10,
                    priority: PRIORITY_REDSTONE,
                });
            }
        }
    }
}

/// Finds any tripwire hook connected along a horizontal axis through `pos` and recomputes its line.
pub(crate) fn recompute_tripwire_around(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    outcome: &mut BehaviorOutcome,
) {
    if builtin::is_tripwire_hook(world.get_block(pos)) {
        recompute_tripwire_from_hook(engine, world, registry, pos, outcome);
        return;
    }
    for dir in [
        Direction::North,
        Direction::South,
        Direction::East,
        Direction::West,
    ] {
        let mut cur = pos;
        for _ in 0..=TRIPWIRE_MAX_LENGTH {
            let Some(next) = cur.checked_offset(dir) else {
                break;
            };
            if !is_loaded_in_bounds(world, next) {
                break;
            }
            let s = world.get_block(next);
            if builtin::is_tripwire(s) {
                cur = next;
            } else if builtin::is_tripwire_hook(s) {
                recompute_tripwire_from_hook(engine, world, registry, next, outcome);
                break;
            } else {
                break;
            }
        }
    }
}

/// Computes target pressure-plate power for `kind` given entity counts.
#[must_use]
pub const fn compute_plate_power(kind: PlateKind, entity_count: usize, has_living: bool) -> u8 {
    match kind {
        PlateKind::Wood => {
            if entity_count > 0 {
                15
            } else {
                0
            }
        }
        PlateKind::Stone => {
            if has_living {
                15
            } else {
                0
            }
        }
        PlateKind::LightWeighted => {
            if entity_count > 15 {
                15
            } else {
                entity_count as u8
            }
        }
        PlateKind::HeavyWeighted => {
            if entity_count == 0 {
                0
            } else {
                let scaled = entity_count.div_ceil(10);
                if scaled > 15 {
                    15
                } else {
                    scaled as u8
                }
            }
        }
    }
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
        // Also wake diodes whose rear reads weak power from `s_pos`.
        for dir2 in [
            Direction::North,
            Direction::South,
            Direction::East,
            Direction::West,
        ] {
            if let Some(outer) = s_pos.checked_offset(dir2) {
                if outer != center && is_loaded_in_bounds(world, outer) {
                    let ost = world.get_block(outer);
                    if builtin::is_repeater(ost) || builtin::is_comparator(ost) {
                        if let Some(req) = engine.schedule_request_for(registry, outer, ost) {
                            outcome.push_schedule(req);
                        }
                    }
                }
            }
        }
    }
}

/// Schedules all reactive redstone blocks directly adjacent to a source at
/// `center`, plus all reactive redstone blocks adjacent to any solid conductor
/// directly adjacent to `center` (for strong-power changes).
pub(crate) fn schedule_source_neighborhood(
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
/// directly adjacent to `center`, optionally skipping `skip_pos`.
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
/// `removed_pos` is overwritten or destroyed.
pub(crate) fn schedule_removed_redstone_wakeups(
    engine: &BehaviorEngine,
    world: &World,
    registry: &Registry,
    removed_pos: BlockPos,
    removed_state: BlockStateId,
    skip_pos: Option<BlockPos>,
    outcome: &mut BehaviorOutcome,
) {
    if builtin::lever_props(removed_state).is_some_and(|(_, p)| p)
        || builtin::button_props(removed_state).is_some_and(|(_, _, p)| p)
        || builtin::pressure_plate_props(removed_state).is_some_and(|(_, _, p)| p > 0)
        || builtin::repeater_props(removed_state).is_some_and(|(_, _, _, p)| p)
        || builtin::comparator_props(removed_state).is_some_and(|(_, _, p)| p > 0)
        || builtin::observer_props(removed_state).is_some_and(|(_, p)| p)
    {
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
