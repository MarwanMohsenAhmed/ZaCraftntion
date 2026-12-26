//! Block break, use-on-block, and placement with raycast, slab merge/half
//! selection, sneak-bypass, overlap check, and repeat cooldown.

use crate::input::InputFrame;
use crate::player::PlayerState;
use crate::rng::SimRng;
use crate::{
    ActionOutcome, ActionRefusal, BlockEdit, HeldUseItem, UseAction, UseCost,
    ACTION_COOLDOWN_TICKS, INTERACT_REACH,
};
use zc_physics::{is_targetable, raycast, would_block_overlap_aabb, RaycastHit};
use zc_registry::builtin::{self, SlabType};
use zc_registry::{BlockStateId, Registry};
use zc_world::{BlockPos, Direction, World};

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
    pub use_action: Option<(UseAction, UseCost)>,
}

struct PlaceAttempt {
    result: Option<ActionOutcome>,
    extra_edits: Vec<BlockEdit>,
    use_action: Option<(UseAction, UseCost)>,
}

impl PlaceAttempt {
    fn from_outcome(result: ActionOutcome) -> Self {
        Self {
            result: Some(result),
            extra_edits: Vec::new(),
            use_action: None,
        }
    }

    fn from_use(
        result: Option<ActionOutcome>,
        extra_edits: Vec<BlockEdit>,
        action: UseAction,
        cost: UseCost,
    ) -> Self {
        Self {
            result,
            extra_edits,
            use_action: Some((action, cost)),
        }
    }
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

fn sapling_supported(world: &World, pos: BlockPos) -> bool {
    pos.checked_offset(Direction::Down)
        .is_some_and(|below| builtin::sapling_can_survive_on(world.get_block(below)))
}

fn is_air_above(world: &World, pos: BlockPos) -> bool {
    pos.checked_offset(Direction::Up).is_some_and(|a| {
        a.is_in_bounds() && world.contains_chunk(a.chunk_pos()) && world.get_block(a).is_air()
    })
}

fn grow_bonemeal_tree(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    sapling_state: BlockStateId,
    rng: &mut SimRng,
) -> Vec<BlockEdit> {
    const BLOB: &[(i32, i32)] = &[(-2, 2), (-1, 2), (0, 1), (1, 1)];
    const CONE: &[(i32, i32)] = &[(-4, 2), (-3, 2), (-2, 1), (-1, 1), (0, 1), (1, 0)];
    const UMBRELLA: &[(i32, i32)] = &[(-1, 3), (0, 2), (1, 1)];
    const WIDE: &[(i32, i32)] = &[(-2, 3), (-1, 2), (0, 2), (1, 1)];

    let (log, leaves_species, trunk_min, trunk_span, layers) = match sapling_state.get() {
        191 => (builtin::OAK_LOG, 0usize, 4i32, 3u32, BLOB),
        192 => (builtin::SPRUCE_LOG, 1, 7, 4, CONE),
        193 => (builtin::BIRCH_LOG, 2, 5, 3, BLOB),
        194 => (builtin::JUNGLE_LOG, 3, 4, 3, BLOB),
        195 => (builtin::ACACIA_LOG, 4, 5, 2, UMBRELLA),
        200 => (builtin::CHERRY_LOG, 5, 5, 3, WIDE),
        _ => return Vec::new(),
    };

    let trunk = trunk_min + i32::try_from(rng.next_bounded(trunk_span)).unwrap_or(0);
    for dy in 1..=trunk + 1 {
        let cell = BlockPos::new(pos.x, pos.y + dy, pos.z);
        if !cell.is_in_bounds() || !world.contains_chunk(cell.chunk_pos()) {
            return Vec::new();
        }
        let s = world.get_block(cell);
        let replaceable = s.is_air()
            || builtin::is_leaves(s)
            || registry.get(s).is_some_and(|d| d.props.replaceable);
        if !replaceable {
            return Vec::new();
        }
    }

    let mut edits = Vec::new();
    let leaf_id =
        builtin::leaves_state(leaves_species, 1, false, false).unwrap_or(builtin::OAK_LEAVES);

    for dy in 0..trunk {
        let cell = BlockPos::new(pos.x, pos.y + dy, pos.z);
        if let Ok(old_state) = world.set_block(cell, log, registry) {
            if old_state != log {
                edits.push(BlockEdit {
                    pos: cell,
                    old_state,
                    new_state: log,
                });
            }
        }
    }

    let top = pos.y + trunk - 1;
    for &(dy, radius) in layers {
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                if dx == 0 && dz == 0 && dy <= 0 {
                    continue;
                }
                if dx.abs() == radius && dz.abs() == radius && (dy >= 0 || rng.next_bounded(2) == 0)
                {
                    continue;
                }
                let cell = BlockPos::new(pos.x + dx, top + dy, pos.z + dz);
                if !cell.is_in_bounds() || !world.contains_chunk(cell.chunk_pos()) {
                    continue;
                }
                let cur = world.get_block(cell);
                if cur.is_air() || registry.get(cur).is_some_and(|d| d.props.replaceable) {
                    if let Ok(old_state) = world.set_block(cell, leaf_id, registry) {
                        if old_state != leaf_id {
                            edits.push(BlockEdit {
                                pos: cell,
                                old_state,
                                new_state: leaf_id,
                            });
                        }
                    }
                }
            }
        }
    }
    edits
}

#[allow(clippy::too_many_lines)] // use-on-block dispatch table
fn try_use_item(
    world: &mut World,
    registry: &Registry,
    held_use_item: HeldUseItem,
    hit: &RaycastHit,
    rng: &mut SimRng,
) -> Option<PlaceAttempt> {
    match held_use_item {
        HeldUseItem::None => None,
        HeldUseItem::Axe => {
            let stripped = builtin::stripped_form(hit.block_state)?;
            let res = match world.set_block(hit.block_pos, stripped, registry) {
                Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
                    pos: hit.block_pos,
                    old_state,
                    new_state: stripped,
                }),
                Err(_) => return None,
            };
            Some(PlaceAttempt::from_use(
                Some(res),
                Vec::new(),
                UseAction::AxeStrip,
                UseCost::Durability,
            ))
        }
        HeldUseItem::Hoe => {
            if matches!(hit.face, Direction::Down) {
                return None;
            }
            let target = match hit.block_state {
                builtin::DIRT
                | builtin::GRASS_BLOCK
                | builtin::GRASS_BLOCK_SNOWY
                | builtin::DIRT_PATH => {
                    if !is_air_above(world, hit.block_pos) {
                        return None;
                    }
                    BlockStateId::new(650) // farmland moisture 0
                }
                builtin::COARSE_DIRT | builtin::ROOTED_DIRT => builtin::DIRT,
                _ => return None,
            };
            let res = match world.set_block(hit.block_pos, target, registry) {
                Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
                    pos: hit.block_pos,
                    old_state,
                    new_state: target,
                }),
                Err(_) => return None,
            };
            Some(PlaceAttempt::from_use(
                Some(res),
                Vec::new(),
                UseAction::HoeTill,
                UseCost::Durability,
            ))
        }
        HeldUseItem::Shovel => {
            if matches!(hit.face, Direction::Down) || !is_air_above(world, hit.block_pos) {
                return None;
            }
            let flattenable = matches!(
                hit.block_state,
                builtin::DIRT
                    | builtin::GRASS_BLOCK
                    | builtin::GRASS_BLOCK_SNOWY
                    | builtin::COARSE_DIRT
                    | builtin::PODZOL
                    | builtin::PODZOL_SNOWY
                    | builtin::MYCELIUM
                    | builtin::ROOTED_DIRT
            );
            if !flattenable {
                return None;
            }
            let res = match world.set_block(hit.block_pos, builtin::DIRT_PATH, registry) {
                Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
                    pos: hit.block_pos,
                    old_state,
                    new_state: builtin::DIRT_PATH,
                }),
                Err(_) => return None,
            };
            Some(PlaceAttempt::from_use(
                Some(res),
                Vec::new(),
                UseAction::ShovelFlatten,
                UseCost::Durability,
            ))
        }
        HeldUseItem::BoneMeal => {
            // 1. Wheat crop (age 0..=6 -> advance 2..=5 clamped to 7).
            if let Some(age) = builtin::wheat_age(hit.block_state) {
                if age >= 7 {
                    return None;
                }
                let delta = 2 + (rng.next_bounded(4) as u8);
                let new_age = (age + delta).min(7);
                let new_state = BlockStateId::new(658 + u16::from(new_age));
                let res = match world.set_block(hit.block_pos, new_state, registry) {
                    Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
                        pos: hit.block_pos,
                        old_state,
                        new_state,
                    }),
                    Err(_) => return None,
                };
                return Some(PlaceAttempt::from_use(
                    Some(res),
                    Vec::new(),
                    UseAction::BoneMeal,
                    UseCost::ConsumeOne,
                ));
            }
            // 2. Sapling (45% chance to advance stage 0 -> 1 or grow stage 1 -> tree).
            if let Some(stage) = builtin::sapling_stage(hit.block_state) {
                if rng.next_bounded(100) < 45 {
                    if stage == 0 {
                        if let Some(stage1) = builtin::sapling_stage1(hit.block_state) {
                            if let Ok(old_state) = world.set_block(hit.block_pos, stage1, registry)
                            {
                                return Some(PlaceAttempt::from_use(
                                    Some(ActionOutcome::Succeeded(BlockEdit {
                                        pos: hit.block_pos,
                                        old_state,
                                        new_state: stage1,
                                    })),
                                    Vec::new(),
                                    UseAction::BoneMeal,
                                    UseCost::ConsumeOne,
                                ));
                            }
                        }
                    } else {
                        let mut edits = grow_bonemeal_tree(
                            world,
                            registry,
                            hit.block_pos,
                            hit.block_state,
                            rng,
                        );
                        if !edits.is_empty() {
                            let first = edits.remove(0);
                            return Some(PlaceAttempt::from_use(
                                Some(ActionOutcome::Succeeded(first)),
                                edits,
                                UseAction::BoneMeal,
                                UseCost::ConsumeOne,
                            ));
                        }
                    }
                }
                // Consumed on attempt even when the 45% roll misses.
                return Some(PlaceAttempt::from_use(
                    None,
                    Vec::new(),
                    UseAction::BoneMeal,
                    UseCost::ConsumeOne,
                ));
            }
            // 3. Grass block with air above: sprout short grass / occasional flowers.
            if matches!(
                hit.block_state,
                builtin::GRASS_BLOCK | builtin::GRASS_BLOCK_SNOWY
            ) && is_air_above(world, hit.block_pos)
            {
                let mut edits = Vec::new();
                for _ in 0..16 {
                    let dx = (rng.next_bounded(7) as i32) - 3;
                    let dz = (rng.next_bounded(7) as i32) - 3;
                    let dy = (rng.next_bounded(3) as i32) - 1;
                    let ground = BlockPos::new(
                        hit.block_pos.x + dx,
                        hit.block_pos.y + dy,
                        hit.block_pos.z + dz,
                    );
                    if !ground.is_in_bounds() || !world.contains_chunk(ground.chunk_pos()) {
                        continue;
                    }
                    let gstate = world.get_block(ground);
                    if !matches!(gstate, builtin::GRASS_BLOCK | builtin::GRASS_BLOCK_SNOWY) {
                        continue;
                    }
                    let Some(above) = ground.checked_offset(Direction::Up) else {
                        continue;
                    };
                    if !above.is_in_bounds()
                        || !world.contains_chunk(above.chunk_pos())
                        || !world.get_block(above).is_air()
                    {
                        continue;
                    }
                    let roll = rng.next_bounded(100);
                    let plant = if roll < 85 {
                        builtin::SHORT_GRASS
                    } else if roll < 93 {
                        builtin::DANDELION
                    } else {
                        builtin::POPPY
                    };
                    if let Ok(old_state) = world.set_block(above, plant, registry) {
                        if old_state != plant {
                            edits.push(BlockEdit {
                                pos: above,
                                old_state,
                                new_state: plant,
                            });
                        }
                    }
                }
                if edits.is_empty() {
                    if let Some(above) = hit.block_pos.checked_offset(Direction::Up) {
                        if let Ok(old_state) =
                            world.set_block(above, builtin::SHORT_GRASS, registry)
                        {
                            edits.push(BlockEdit {
                                pos: above,
                                old_state,
                                new_state: builtin::SHORT_GRASS,
                            });
                        }
                    }
                }
                let first = if edits.is_empty() {
                    None
                } else {
                    Some(ActionOutcome::Succeeded(edits.remove(0)))
                };
                return Some(PlaceAttempt::from_use(
                    first,
                    edits,
                    UseAction::BoneMeal,
                    UseCost::ConsumeOne,
                ));
            }
            None
        }
        HeldUseItem::Shears => {
            if hit.block_state != builtin::PUMPKIN {
                return None;
            }
            let res = match world.set_block(hit.block_pos, builtin::CARVED_PUMPKIN, registry) {
                Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
                    pos: hit.block_pos,
                    old_state,
                    new_state: builtin::CARVED_PUMPKIN,
                }),
                Err(_) => return None,
            };
            Some(PlaceAttempt::from_use(
                Some(res),
                Vec::new(),
                UseAction::ShearsCarve,
                UseCost::Durability,
            ))
        }
    }
}

#[allow(clippy::too_many_lines)] // placement & use-on-block rule table
fn try_place(
    world: &mut World,
    registry: &Registry,
    player: &PlayerState,
    held_use_item: HeldUseItem,
    rng: &mut SimRng,
    sneak: bool,
) -> PlaceAttempt {
    if !player.feet.is_finite() {
        return PlaceAttempt::from_outcome(ActionOutcome::Refused(ActionRefusal::NoTarget));
    }
    let eye = player.eye_position();
    let dir = player.look_direction();
    let Some(hit) = raycast(world, registry, eye, dir, INTERACT_REACH) else {
        return PlaceAttempt::from_outcome(ActionOutcome::Refused(ActionRefusal::NoTarget));
    };

    // Sneak-bypass: holding sneak while holding a placeable block skips
    // block-use (lever toggle) and item use-on-block so the block is placed instead.
    let sneak_bypass = sneak && !player.selected_block().is_air();

    if !sneak_bypass {
        // Right-clicking a lever toggles it instead of placing (R6b). This runs
        // before hotbar validation so an empty/invalid hand can still toggle.
        let toggled = match hit.block_state {
            builtin::LEVER_OFF => Some(builtin::LEVER_ON),
            builtin::LEVER_ON => Some(builtin::LEVER_OFF),
            _ => None,
        };
        if let Some(new_state) = toggled {
            let res = match world.set_block(hit.block_pos, new_state, registry) {
                Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
                    pos: hit.block_pos,
                    old_state,
                    new_state,
                }),
                Err(_) => ActionOutcome::Refused(ActionRefusal::OutOfBoundsOrUnloaded),
            };
            return PlaceAttempt::from_use(
                Some(res),
                Vec::new(),
                UseAction::ToggleLever,
                UseCost::None,
            );
        }

        // Held non-block item use-on-block (axe strip, hoe till, shovel flatten,
        // bone meal, shears).
        if let Some(attempt) = try_use_item(world, registry, held_use_item, &hit, rng) {
            return attempt;
        }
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
            Direction::Up | Direction::Down => 1,
            Direction::East | Direction::West => 0,
            Direction::South | Direction::North => 2,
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
        return PlaceAttempt::from_outcome(ActionOutcome::Refused(
            ActionRefusal::InvalidHotbarState,
        ));
    }

    // Slab double-merge Case 1: clicking the inner face of an existing same-family
    // half-slab merges it into a double slab in-place (sneak does not prevent merge).
    if let Some((held_family, _)) = builtin::slab_family(place_id) {
        if let Some((hit_family, hit_type)) = builtin::slab_family(hit.block_state) {
            let inner_face = (hit_type == SlabType::Bottom && matches!(hit.face, Direction::Up))
                || (hit_type == SlabType::Top && matches!(hit.face, Direction::Down));
            if hit_family == held_family && inner_face {
                if let Some(double_id) = builtin::slab_state(held_family, SlabType::Double) {
                    if would_block_overlap_aabb(hit.block_pos, double_id, registry, player.aabb()) {
                        return PlaceAttempt::from_outcome(ActionOutcome::Refused(
                            ActionRefusal::OverlapsPlayer,
                        ));
                    }
                    let res = match world.set_block(hit.block_pos, double_id, registry) {
                        Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
                            pos: hit.block_pos,
                            old_state,
                            new_state: double_id,
                        }),
                        Err(_) => ActionOutcome::Refused(ActionRefusal::OutOfBoundsOrUnloaded),
                    };
                    return PlaceAttempt::from_outcome(res);
                }
            }
        }
    }

    let Some(place_pos) = hit.block_pos.checked_offset(hit.face) else {
        return PlaceAttempt::from_outcome(ActionOutcome::Refused(
            ActionRefusal::OutOfBoundsOrUnloaded,
        ));
    };
    if !place_pos.is_in_bounds() || !world.contains_chunk(place_pos.chunk_pos()) {
        return PlaceAttempt::from_outcome(ActionOutcome::Refused(
            ActionRefusal::OutOfBoundsOrUnloaded,
        ));
    }

    let existing = world.get_block(place_pos);

    // Slab double-merge Case 2 & clicked-half selection.
    if let Some((held_family, _)) = builtin::slab_family(place_id) {
        if let Some((existing_family, existing_type)) = builtin::slab_family(existing) {
            if existing_family == held_family && existing_type != SlabType::Double {
                if let Some(double_id) = builtin::slab_state(held_family, SlabType::Double) {
                    if would_block_overlap_aabb(place_pos, double_id, registry, player.aabb()) {
                        return PlaceAttempt::from_outcome(ActionOutcome::Refused(
                            ActionRefusal::OverlapsPlayer,
                        ));
                    }
                    let res = match world.set_block(place_pos, double_id, registry) {
                        Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
                            pos: place_pos,
                            old_state,
                            new_state: double_id,
                        }),
                        Err(_) => ActionOutcome::Refused(ActionRefusal::OutOfBoundsOrUnloaded),
                    };
                    return PlaceAttempt::from_outcome(res);
                }
            }
        }
        // Clicked-half placement: Up -> bottom, Down -> top, side -> upper half = top.
        let half = match hit.face {
            Direction::Up => SlabType::Bottom,
            Direction::Down => SlabType::Top,
            Direction::North | Direction::South | Direction::East | Direction::West => {
                let local_y = hit.hit_point.y - f64::from(hit.block_pos.y);
                if local_y > 0.5 {
                    SlabType::Top
                } else {
                    SlabType::Bottom
                }
            }
        };
        if let Some(oriented_slab) = builtin::slab_state(held_family, half) {
            place_id = oriented_slab;
        }
    }

    if existing == place_id {
        return PlaceAttempt::from_outcome(ActionOutcome::Refused(ActionRefusal::TargetOccupied));
    }
    // Schema-driven: air/fluids/wire are replaceable (Minecraft).
    let replaceable = registry
        .get(existing)
        .is_some_and(|def| def.props.replaceable);
    if !replaceable {
        return PlaceAttempt::from_outcome(ActionOutcome::Refused(ActionRefusal::TargetOccupied));
    }

    if builtin::is_sapling(place_id) && !sapling_supported(world, place_pos) {
        return PlaceAttempt::from_outcome(ActionOutcome::Refused(ActionRefusal::TargetOccupied));
    }
    // Ground plants need soil; wheat needs farmland; carpets need any non-air block below.
    if builtin::is_ground_plant(place_id) && !sapling_supported(world, place_pos) {
        let dry = matches!(place_id.get(), 623 | 625);
        let below = place_pos
            .checked_offset(Direction::Down)
            .map_or(builtin::AIR, |b| world.get_block(b));
        if !(dry && matches!(below.get(), 4 | 204)) {
            return PlaceAttempt::from_outcome(ActionOutcome::Refused(
                ActionRefusal::TargetOccupied,
            ));
        }
    }
    if builtin::wheat_age(place_id).is_some() {
        let below = place_pos
            .checked_offset(Direction::Down)
            .map_or(builtin::AIR, |b| world.get_block(b));
        if builtin::farmland_moisture(below).is_none() {
            return PlaceAttempt::from_outcome(ActionOutcome::Refused(
                ActionRefusal::TargetOccupied,
            ));
        }
    }
    if builtin::is_carpet(place_id) {
        let below = place_pos
            .checked_offset(Direction::Down)
            .map_or(builtin::AIR, |b| world.get_block(b));
        if below.is_air() {
            return PlaceAttempt::from_outcome(ActionOutcome::Refused(
                ActionRefusal::TargetOccupied,
            ));
        }
    }
    if would_block_overlap_aabb(place_pos, place_id, registry, player.aabb()) {
        return PlaceAttempt::from_outcome(ActionOutcome::Refused(ActionRefusal::OverlapsPlayer));
    }

    let res = match world.set_block(place_pos, place_id, registry) {
        Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
            pos: place_pos,
            old_state,
            new_state: place_id,
        }),
        Err(_) => ActionOutcome::Refused(ActionRefusal::OutOfBoundsOrUnloaded),
    };
    PlaceAttempt::from_outcome(res)
}

pub(crate) fn step_interaction(
    world: &mut World,
    registry: &Registry,
    player: &PlayerState,
    held_use_item: HeldUseItem,
    rng: &mut SimRng,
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
        let attempt = try_place(world, registry, player, held_use_item, rng, input.sneak);
        let mut succeeded = attempt.use_action.is_some();
        if let Some(ActionOutcome::Succeeded(edit)) = attempt.result {
            outcome.edits.push(edit);
            succeeded = true;
        }
        outcome.edits.extend(attempt.extra_edits);
        if succeeded {
            trackers.place_cooldown = ACTION_COOLDOWN_TICKS;
        }
        outcome.place_result = attempt.result;
        outcome.use_action = attempt.use_action;
    }

    trackers.prev_break_held = input.break_held;
    trackers.prev_place_held = input.place_held;
    outcome
}
