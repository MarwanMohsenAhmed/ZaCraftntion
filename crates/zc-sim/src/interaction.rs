//! Creative instant block break and place with raycast, overlap check, and repeat cooldown.

use crate::input::InputFrame;
use crate::player::PlayerState;
use crate::{ActionOutcome, ActionRefusal, BlockEdit, ACTION_COOLDOWN_TICKS, INTERACT_REACH};
use zc_physics::{is_targetable, raycast, would_block_overlap_aabb};
use zc_registry::{builtin, BlockStateId, Registry};
use zc_world::World;

#[derive(Copy, Clone, Debug, Default)]
pub(crate) struct InteractionTrackers {
    pub break_cooldown: u8,
    pub place_cooldown: u8,
    pub prev_break_held: bool,
    pub prev_place_held: bool,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct InteractionOutcome {
    pub edits: Vec<BlockEdit>,
    pub break_result: Option<ActionOutcome>,
    pub place_result: Option<ActionOutcome>,
}

fn try_break(world: &mut World, registry: &Registry, player: &PlayerState) -> ActionOutcome {
    if !player.feet.is_finite() {
        return ActionOutcome::Refused(ActionRefusal::NoTarget);
    }
    let eye = player.eye_position();
    let dir = player.look_direction();
    let Some(hit) = raycast(world, registry, eye, dir, INTERACT_REACH) else {
        return ActionOutcome::Refused(ActionRefusal::NoTarget);
    };
    let Some(def) = registry.get(hit.block_state) else {
        return ActionOutcome::Refused(ActionRefusal::NoTarget);
    };
    // Creative instant-break includes bedrock (Minecraft); survival
    // mining gate is break_ticks in the viewer/items path.
    if !is_targetable(def) {
        return ActionOutcome::Refused(ActionRefusal::Unbreakable);
    }
    match world.set_block(hit.block_pos, BlockStateId::AIR, registry) {
        Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
            pos: hit.block_pos,
            old_state,
            new_state: BlockStateId::AIR,
        }),
        Err(_) => ActionOutcome::Refused(ActionRefusal::OutOfBoundsOrUnloaded),
    }
}

/// Dominant-axis facing index (0=Up..5=West, `Direction::index` order)
/// for placing directional blocks such as pistons: the block faces the
/// way the player looks.
fn facing_from_look(dir: zc_physics::Vec3) -> u8 {
    let (ax, ay, az) = (dir.x.abs(), dir.y.abs(), dir.z.abs());
    match (ay >= ax && ay >= az, ax >= az) {
        (true, _) => u8::from(dir.y < 0.0),
        (false, true) => 4 + u8::from(dir.x < 0.0),
        (false, false) => 2 + u8::from(dir.z < 0.0),
    }
}

fn sapling_supported(world: &World, pos: zc_world::BlockPos) -> bool {
    pos.checked_offset(zc_world::Direction::Down)
        .is_some_and(|below| builtin::sapling_can_survive_on(world.get_block(below)))
}

#[allow(clippy::too_many_lines)] // placement rule table
fn try_place(world: &mut World, registry: &Registry, player: &PlayerState) -> ActionOutcome {
    if !player.feet.is_finite() {
        return ActionOutcome::Refused(ActionRefusal::NoTarget);
    }
    let eye = player.eye_position();
    let dir = player.look_direction();
    let Some(hit) = raycast(world, registry, eye, dir, INTERACT_REACH) else {
        return ActionOutcome::Refused(ActionRefusal::NoTarget);
    };

    // Right-clicking a lever toggles it instead of placing (R6b). This runs
    // before hotbar validation so an empty/invalid hand can still toggle.
    let toggled = match hit.block_state {
        builtin::LEVER_OFF => Some(builtin::LEVER_ON),
        builtin::LEVER_ON => Some(builtin::LEVER_OFF),
        _ => None,
    };
    if let Some(new_state) = toggled {
        return match world.set_block(hit.block_pos, new_state, registry) {
            Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
                pos: hit.block_pos,
                old_state,
                new_state,
            }),
            Err(_) => ActionOutcome::Refused(ActionRefusal::OutOfBoundsOrUnloaded),
        };
    }

    let mut place_id = player.selected_block();
    // Command blocks are placed facing the player's look direction,
    // powered bit cleared, kind preserved.
    if builtin::is_command_block(place_id) {
        let kind = builtin::command_block_kind(place_id).unwrap_or(builtin::COMMAND_KIND_IMPULSE);
        if let Some(oriented) =
            builtin::command_block_state(kind, false, facing_from_look(player.look_direction()))
        {
            place_id = oriented;
        }
    }
    // Pistons are placed facing the player's look direction (R6b2),
    // retracted, stickiness preserved.
    if builtin::is_piston_base(place_id) {
        let sticky = builtin::piston_is_sticky(place_id);
        if let Some(oriented) =
            builtin::piston_state(sticky, false, facing_from_look(player.look_direction()))
        {
            place_id = oriented;
        }
    }
    // Logs: axis comes from the clicked face (Minecraft), not look:
    // top/bottom -> y, east/west -> x, south/north -> z.
    if let Some((species, form, _)) = builtin::log_family(place_id) {
        let axis = match hit.face {
            zc_world::Direction::Up | zc_world::Direction::Down => 1,
            zc_world::Direction::East | zc_world::Direction::West => 0,
            zc_world::Direction::South | zc_world::Direction::North => 2,
        };
        if let Some(oriented) = builtin::log_family_state(species, form, axis) {
            place_id = oriented;
        }
    }
    // Player-placed leaves are persistent (never decay), distance 7
    // until neighbour maintenance recomputes it.
    if let Some((species, _, _, _)) = builtin::leaves_props(place_id) {
        if let Some(persistent) = builtin::leaves_state(species, 7, true, false) {
            place_id = persistent;
        }
    }
    if place_id.is_air() || !registry.contains_id(place_id) {
        return ActionOutcome::Refused(ActionRefusal::InvalidHotbarState);
    }

    let Some(place_pos) = hit.block_pos.checked_offset(hit.face) else {
        return ActionOutcome::Refused(ActionRefusal::OutOfBoundsOrUnloaded);
    };
    if !place_pos.is_in_bounds() || !world.contains_chunk(place_pos.chunk_pos()) {
        return ActionOutcome::Refused(ActionRefusal::OutOfBoundsOrUnloaded);
    }

    let existing = world.get_block(place_pos);
    if existing == place_id {
        return ActionOutcome::Refused(ActionRefusal::TargetOccupied);
    }
    // Schema-driven: air/fluids/wire are replaceable (Minecraft).
    let replaceable = registry
        .get(existing)
        .is_some_and(|def| def.props.replaceable);
    if !replaceable {
        return ActionOutcome::Refused(ActionRefusal::TargetOccupied);
    }

    if builtin::is_sapling(place_id) && !sapling_supported(world, place_pos) {
        return ActionOutcome::Refused(ActionRefusal::TargetOccupied);
    }
    // Ground plants need soil; wheat needs farmland (Minecraft
    // refuses unsupported placement instead of pop-after-place).
    if builtin::is_ground_plant(place_id) && !sapling_supported(world, place_pos) {
        let dry = matches!(place_id.get(), 623 | 625);
        let below = place_pos
            .checked_offset(zc_world::Direction::Down)
            .map_or(builtin::AIR, |b| world.get_block(b));
        if !(dry && matches!(below.get(), 4 | 204)) {
            return ActionOutcome::Refused(ActionRefusal::TargetOccupied);
        }
    }
    if builtin::wheat_age(place_id).is_some() {
        let below = place_pos
            .checked_offset(zc_world::Direction::Down)
            .map_or(builtin::AIR, |b| world.get_block(b));
        if builtin::farmland_moisture(below).is_none() {
            return ActionOutcome::Refused(ActionRefusal::TargetOccupied);
        }
    }
    if would_block_overlap_aabb(place_pos, place_id, registry, player.aabb()) {
        return ActionOutcome::Refused(ActionRefusal::OverlapsPlayer);
    }

    match world.set_block(place_pos, place_id, registry) {
        Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
            pos: place_pos,
            old_state,
            new_state: place_id,
        }),
        Err(_) => ActionOutcome::Refused(ActionRefusal::OutOfBoundsOrUnloaded),
    }
}

pub(crate) fn step_interaction(
    world: &mut World,
    registry: &Registry,
    player: &PlayerState,
    trackers: &mut InteractionTrackers,
    input: &InputFrame,
) -> InteractionOutcome {
    if input.break_held {
        trackers.break_cooldown = trackers.break_cooldown.saturating_sub(1);
    } else {
        trackers.break_cooldown = 0;
    }

    if input.place_held {
        trackers.place_cooldown = trackers.place_cooldown.saturating_sub(1);
    } else {
        trackers.place_cooldown = 0;
    }

    let break_edge = input.break_held && !trackers.prev_break_held;
    let place_edge = input.place_held && !trackers.prev_place_held;

    let want_break = break_edge || (input.break_held && trackers.break_cooldown == 0);
    let want_place = place_edge || (input.place_held && trackers.place_cooldown == 0);

    let mut outcome = InteractionOutcome::default();

    if want_break {
        let res = try_break(world, registry, player);
        if let ActionOutcome::Succeeded(edit) = res {
            outcome.edits.push(edit);
            trackers.break_cooldown = ACTION_COOLDOWN_TICKS;
        }
        outcome.break_result = Some(res);
    }

    if want_place {
        let res = try_place(world, registry, player);
        if let ActionOutcome::Succeeded(edit) = res {
            outcome.edits.push(edit);
            trackers.place_cooldown = ACTION_COOLDOWN_TICKS;
        }
        outcome.place_result = Some(res);
    }

    trackers.prev_break_held = input.break_held;
    trackers.prev_place_held = input.place_held;
    outcome
}
