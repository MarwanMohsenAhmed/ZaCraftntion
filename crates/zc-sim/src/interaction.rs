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
use zc_registry::builtin::{
    self, ComparatorMode, DoorHalf, DoorHinge, DoorProps, FenceGateProps, HorizontalFacing,
    SlabType, TrapdoorHalf, TrapdoorProps,
};
use zc_registry::{BlockStateId, Registry};
use zc_world::{
    BeItemStack, BlockEntity, BlockPos, ContainerKind, Direction, FurnaceBeKind, World,
};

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
    pub interacted_pos: Option<BlockPos>,
    pub dropped_items: Vec<BeItemStack>,
}

struct PlaceAttempt {
    result: Option<ActionOutcome>,
    extra_edits: Vec<BlockEdit>,
    use_action: Option<(UseAction, UseCost)>,
    interacted_pos: Option<BlockPos>,
    dropped_items: Vec<BeItemStack>,
}

impl PlaceAttempt {
    fn from_outcome(result: ActionOutcome) -> Self {
        Self {
            result: Some(result),
            extra_edits: Vec::new(),
            use_action: None,
            interacted_pos: None,
            dropped_items: Vec::new(),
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
            interacted_pos: None,
            dropped_items: Vec::new(),
        }
    }

    fn from_use_pos(
        result: Option<ActionOutcome>,
        extra_edits: Vec<BlockEdit>,
        action: UseAction,
        cost: UseCost,
        pos: BlockPos,
    ) -> Self {
        Self {
            result,
            extra_edits,
            use_action: Some((action, cost)),
            interacted_pos: Some(pos),
            dropped_items: Vec::new(),
        }
    }
}

fn try_break(
    world: &mut World,
    registry: &Registry,
    player: &PlayerState,
    dropped_items: &mut Vec<BeItemStack>,
) -> ActionOutcome {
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
    // Pack shulker box contents into a dropped item before clearing the block entity.
    if builtin::is_shulker_box(hit.block_state) {
        let key = registry
            .get(hit.block_state)
            .map_or("zc:shulker_box", |d| d.key);
        let packed = zc_behavior::pack_shulker_item(world, hit.block_pos, key);
        dropped_items.push(packed);
    }
    if builtin::is_chest_like(hit.block_state) {
        zc_behavior::unpair_double_chest(world, hit.block_pos);
    }
    match world.set_block(hit.block_pos, BlockStateId::AIR, registry) {
        Ok(old_state) => {
            if let Some(dp) = builtin::door_props(old_state) {
                if let Some(ppos) = partner_door_pos(hit.block_pos, dp.half) {
                    if ppos.is_in_bounds()
                        && world.contains_chunk(ppos.chunk_pos())
                        && builtin::door_props(world.get_block(ppos))
                            .is_some_and(|pp| pp.family == dp.family && pp.half != dp.half)
                    {
                        let _ = world.set_block(ppos, BlockStateId::AIR, registry);
                    }
                }
            }
            ActionOutcome::Succeeded(BlockEdit {
                pos: hit.block_pos,
                old_state,
                new_state: BlockStateId::AIR,
            })
        }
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

fn horizontal_facing_from_look(dir: zc_physics::Vec3) -> HorizontalFacing {
    if dir.x.abs() >= dir.z.abs() {
        if dir.x >= 0.0 {
            HorizontalFacing::East
        } else {
            HorizontalFacing::West
        }
    } else if dir.z >= 0.0 {
        HorizontalFacing::South
    } else {
        HorizontalFacing::North
    }
}

const fn dir_from_h(f: HorizontalFacing) -> Direction {
    match f {
        HorizontalFacing::North => Direction::North,
        HorizontalFacing::East => Direction::East,
        HorizontalFacing::South => Direction::South,
        HorizontalFacing::West => Direction::West,
    }
}

fn partner_door_pos(pos: BlockPos, half: DoorHalf) -> Option<BlockPos> {
    match half {
        DoorHalf::Lower => pos.checked_offset(Direction::Up),
        DoorHalf::Upper => pos.checked_offset(Direction::Down),
    }
}

fn sync_door_copper_transform(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: BlockStateId,
    transform: fn(BlockStateId) -> Option<BlockStateId>,
) -> Vec<BlockEdit> {
    let mut extra = Vec::new();
    if let Some(dp) = builtin::door_props(state) {
        if let Some(ppos) = partner_door_pos(pos, dp.half) {
            if ppos.is_in_bounds() && world.contains_chunk(ppos.chunk_pos()) {
                let pstate = world.get_block(ppos);
                if let Some(new_pstate) = transform(pstate) {
                    if let Ok(old_state) = world.set_block(ppos, new_pstate, registry) {
                        if old_state != new_pstate {
                            extra.push(BlockEdit {
                                pos: ppos,
                                old_state,
                                new_state: new_pstate,
                            });
                        }
                    }
                }
            }
        }
    }
    extra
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

fn default_block_entity_for(state: BlockStateId) -> Option<BlockEntity> {
    if state == builtin::CHEST {
        return Some(BlockEntity::new_container(ContainerKind::Chest));
    }
    if state == builtin::TRAPPED_CHEST {
        return Some(BlockEntity::new_container(ContainerKind::TrappedChest));
    }
    if state == builtin::BARREL {
        return Some(BlockEntity::new_container(ContainerKind::Barrel));
    }
    if builtin::is_shulker_box(state) {
        return Some(BlockEntity::new_container(ContainerKind::ShulkerBox));
    }
    if builtin::hopper_facing(state).is_some() {
        return Some(BlockEntity::new_container(ContainerKind::Hopper));
    }
    if builtin::dispenser_facing(state).is_some() {
        return Some(BlockEntity::new_container(ContainerKind::Dispenser));
    }
    if builtin::dropper_facing(state).is_some() {
        return Some(BlockEntity::new_container(ContainerKind::Dropper));
    }
    if builtin::crafter_facing(state).is_some() {
        return Some(BlockEntity::new_container(ContainerKind::Crafter));
    }
    if state == builtin::DECORATED_POT {
        return Some(BlockEntity::new_container(ContainerKind::DecoratedPot));
    }
    if let Some((kind, _)) = builtin::furnace_props(state) {
        let be_kind = match kind {
            builtin::FurnaceKind::Furnace => FurnaceBeKind::Furnace,
            builtin::FurnaceKind::BlastFurnace => FurnaceBeKind::BlastFurnace,
            builtin::FurnaceKind::Smoker => FurnaceBeKind::Smoker,
        };
        return Some(BlockEntity::new_furnace(be_kind));
    }
    if state == builtin::BREWING_STAND {
        return Some(BlockEntity::new_brewing_stand());
    }
    if builtin::is_sign_any(state) {
        return Some(BlockEntity::new_sign());
    }
    if builtin::is_banner_any(state) {
        return Some(BlockEntity::Banner {
            base_color: 0,
            patterns: Vec::new(),
        });
    }
    if state == builtin::LECTERN {
        return Some(BlockEntity::Lectern {
            book_title: None,
            pages: Vec::new(),
            current_page: 0,
        });
    }
    if state == builtin::JUKEBOX {
        return Some(BlockEntity::Jukebox {
            record_key: None,
            ticks_playing: 0,
        });
    }
    if state == builtin::BELL {
        return Some(BlockEntity::Bell {
            ringing_ticks: 0,
            ring_direction: 0,
        });
    }
    if builtin::beehive_props(state).is_some() {
        return Some(BlockEntity::Beehive {
            bee_count: 0,
            honey_level: 0,
            flower_ticks: 0,
        });
    }
    if state == builtin::BEACON {
        return Some(BlockEntity::Beacon {
            level: 0,
            primary_effect: None,
            secondary_effect: None,
        });
    }
    if state == builtin::CONDUIT {
        return Some(BlockEntity::Conduit {
            active: false,
            frame_blocks: 0,
            range: 0,
        });
    }
    if builtin::is_bed_any(state) {
        return Some(BlockEntity::Bed {
            color: 14,
            occupied: false,
        });
    }
    None
}

fn is_container_interactable(state: BlockStateId) -> bool {
    state == builtin::CHEST
        || state == builtin::TRAPPED_CHEST
        || state == builtin::BARREL
        || state == builtin::ENDER_CHEST
        || state == builtin::DECORATED_POT
        || builtin::is_shulker_box(state)
        || builtin::hopper_facing(state).is_some()
        || builtin::dispenser_facing(state).is_some()
        || builtin::dropper_facing(state).is_some()
        || builtin::crafter_facing(state).is_some()
}

fn is_workstation_interactable(state: BlockStateId) -> bool {
    state == builtin::CRAFTING_TABLE
        || state == builtin::ENCHANTING_TABLE
        || builtin::is_anvil(state)
        || state == builtin::GRINDSTONE
        || state == builtin::STONECUTTER
        || state == builtin::LOOM
        || state == builtin::CARTOGRAPHY_TABLE
        || state == builtin::SMITHING_TABLE
        || state == builtin::BREWING_STAND
        || state == builtin::BEACON
        || state == builtin::CONDUIT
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
            if let Some(stripped) = builtin::stripped_form(hit.block_state) {
                let res = match world.set_block(hit.block_pos, stripped, registry) {
                    Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
                        pos: hit.block_pos,
                        old_state,
                        new_state: stripped,
                    }),
                    Err(_) => return None,
                };
                return Some(PlaceAttempt::from_use(
                    Some(res),
                    Vec::new(),
                    UseAction::AxeStrip,
                    UseCost::Durability,
                ));
            }
            if let Some(unwaxed) = builtin::copper_unwax(hit.block_state) {
                let res = match world.set_block(hit.block_pos, unwaxed, registry) {
                    Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
                        pos: hit.block_pos,
                        old_state,
                        new_state: unwaxed,
                    }),
                    Err(_) => return None,
                };
                let extra = sync_door_copper_transform(
                    world,
                    registry,
                    hit.block_pos,
                    hit.block_state,
                    builtin::copper_unwax,
                );
                return Some(PlaceAttempt::from_use(
                    Some(res),
                    extra,
                    UseAction::AxeScrape,
                    UseCost::Durability,
                ));
            }
            let scraped = builtin::copper_prev_oxidized(hit.block_state)?;
            let res = match world.set_block(hit.block_pos, scraped, registry) {
                Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
                    pos: hit.block_pos,
                    old_state,
                    new_state: scraped,
                }),
                Err(_) => return None,
            };
            let extra = sync_door_copper_transform(
                world,
                registry,
                hit.block_pos,
                hit.block_state,
                builtin::copper_prev_oxidized,
            );
            Some(PlaceAttempt::from_use(
                Some(res),
                extra,
                UseAction::AxeScrape,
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
            if let Some((base_id, true)) = builtin::campfire_props(hit.block_state) {
                if let Some(unlit) = builtin::campfire_state(base_id, false) {
                    if let Ok(old_state) = world.set_block(hit.block_pos, unlit, registry) {
                        return Some(PlaceAttempt::from_use(
                            Some(ActionOutcome::Succeeded(BlockEdit {
                                pos: hit.block_pos,
                                old_state,
                                new_state: unlit,
                            })),
                            Vec::new(),
                            UseAction::Extinguish,
                            UseCost::Durability,
                        ));
                    }
                }
            }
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
            // 4. Wave 5 crops (carrots, potatoes, beetroots, cocoa, sweet berry bush, torchflower, pitcher, stems).
            if let Some((base_id, age, max_age)) = builtin::crop_props(hit.block_state) {
                // Nether wart cannot be bone-mealed.
                if base_id != 1430 {
                    let target_state = if age < max_age {
                        let step = if max_age <= 3 {
                            1
                        } else {
                            2 + (rng.next_bounded(3) as u8)
                        };
                        builtin::crop_state(base_id, (age + step).min(max_age))
                    } else if base_id == 1537 {
                        Some(builtin::TORCHFLOWER)
                    } else if base_id == 1538 {
                        Some(builtin::PITCHER_PLANT)
                    } else {
                        None
                    };
                    if let Some(new_state) = target_state {
                        if let Ok(old_state) = world.set_block(hit.block_pos, new_state, registry) {
                            return Some(PlaceAttempt::from_use(
                                Some(ActionOutcome::Succeeded(BlockEdit {
                                    pos: hit.block_pos,
                                    old_state,
                                    new_state,
                                })),
                                Vec::new(),
                                UseAction::BoneMeal,
                                UseCost::ConsumeOne,
                            ));
                        }
                    }
                }
            }
            // 5. Moss block / Pale moss block 5x5 spread.
            if matches!(
                hit.block_state,
                builtin::MOSS_BLOCK | builtin::PALE_MOSS_BLOCK
            ) && is_air_above(world, hit.block_pos)
            {
                let pale = hit.block_state == builtin::PALE_MOSS_BLOCK;
                let mut next = |bound: u64| u64::from(rng.next_bounded(bound as u32));
                let beh = zc_behavior::plants::bonemeal_moss_patch(
                    world,
                    registry,
                    hit.block_pos,
                    pale,
                    &mut next,
                );
                let mut edits: Vec<BlockEdit> = beh
                    .edits
                    .into_iter()
                    .map(|e| BlockEdit {
                        pos: e.pos,
                        old_state: e.old_state,
                        new_state: e.new_state,
                    })
                    .collect();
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
            // 6. Rooted dirt -> hanging roots below.
            if hit.block_state == builtin::ROOTED_DIRT {
                let beh = zc_behavior::plants::bonemeal_rooted_dirt(world, registry, hit.block_pos);
                let mut edits: Vec<BlockEdit> = beh
                    .edits
                    .into_iter()
                    .map(|e| BlockEdit {
                        pos: e.pos,
                        old_state: e.old_state,
                        new_state: e.new_state,
                    })
                    .collect();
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
            // 7. Azalea / Flowering azalea -> azalea tree.
            if matches!(hit.block_state, builtin::AZALEA | builtin::FLOWERING_AZALEA) {
                let mut next = |bound: u64| u64::from(rng.next_bounded(bound as u32));
                let beh = zc_behavior::plants::bonemeal_azalea_tree(
                    world,
                    registry,
                    hit.block_pos,
                    &mut next,
                );
                let mut edits: Vec<BlockEdit> = beh
                    .edits
                    .into_iter()
                    .map(|e| BlockEdit {
                        pos: e.pos,
                        old_state: e.old_state,
                        new_state: e.new_state,
                    })
                    .collect();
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
            // 8. Cave vines -> glow berries.
            if hit.block_state == builtin::CAVE_VINES
                || hit.block_state == builtin::CAVE_VINES_PLANT
            {
                let lit = if hit.block_state == builtin::CAVE_VINES {
                    builtin::CAVE_VINES_LIT
                } else {
                    builtin::CAVE_VINES_PLANT_LIT
                };
                if let Ok(old_state) = world.set_block(hit.block_pos, lit, registry) {
                    return Some(PlaceAttempt::from_use(
                        Some(ActionOutcome::Succeeded(BlockEdit {
                            pos: hit.block_pos,
                            old_state,
                            new_state: lit,
                        })),
                        Vec::new(),
                        UseAction::BoneMeal,
                        UseCost::ConsumeOne,
                    ));
                }
            }
            None
        }
        HeldUseItem::Shears => {
            if builtin::beehive_props(hit.block_state).is_some_and(|(_, honey)| honey >= 5) {
                let old_state = hit.block_state;
                if let Some(drop) =
                    zc_behavior::workstations::harvest_beehive(world, registry, hit.block_pos, true)
                {
                    let new_state = world.get_block(hit.block_pos);
                    let mut att = PlaceAttempt::from_use_pos(
                        Some(ActionOutcome::Succeeded(BlockEdit {
                            pos: hit.block_pos,
                            old_state,
                            new_state,
                        })),
                        Vec::new(),
                        UseAction::HarvestBeehive,
                        UseCost::Durability,
                        hit.block_pos,
                    );
                    att.dropped_items.push(drop);
                    return Some(att);
                }
            }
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
        HeldUseItem::Honeycomb => {
            if builtin::is_sign_any(hit.block_state) {
                if world.block_entity(hit.block_pos).is_none() {
                    world.set_block_entity(hit.block_pos, BlockEntity::new_sign());
                }
                if zc_behavior::workstations::sign_wax(world, hit.block_pos) {
                    return Some(PlaceAttempt::from_use_pos(
                        None,
                        Vec::new(),
                        UseAction::WaxSign,
                        UseCost::ConsumeOne,
                        hit.block_pos,
                    ));
                }
                return None;
            }
            let waxed = builtin::copper_wax(hit.block_state)?;
            let res = match world.set_block(hit.block_pos, waxed, registry) {
                Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
                    pos: hit.block_pos,
                    old_state,
                    new_state: waxed,
                }),
                Err(_) => return None,
            };
            let extra = sync_door_copper_transform(
                world,
                registry,
                hit.block_pos,
                hit.block_state,
                builtin::copper_wax,
            );
            Some(PlaceAttempt::from_use(
                Some(res),
                extra,
                UseAction::WaxCopper,
                UseCost::ConsumeOne,
            ))
        }
        HeldUseItem::FlintAndSteel => {
            if hit.block_state == builtin::TNT {
                if let Ok(old_state) = world.set_block(hit.block_pos, builtin::TNT_PRIMED, registry)
                {
                    return Some(PlaceAttempt::from_use(
                        Some(ActionOutcome::Succeeded(BlockEdit {
                            pos: hit.block_pos,
                            old_state,
                            new_state: builtin::TNT_PRIMED,
                        })),
                        Vec::new(),
                        UseAction::Ignite,
                        UseCost::Durability,
                    ));
                }
            }
            if let Some((base_id, false)) = builtin::campfire_props(hit.block_state) {
                if let Some(lit) = builtin::campfire_state(base_id, true) {
                    if let Ok(old_state) = world.set_block(hit.block_pos, lit, registry) {
                        return Some(PlaceAttempt::from_use(
                            Some(ActionOutcome::Succeeded(BlockEdit {
                                pos: hit.block_pos,
                                old_state,
                                new_state: lit,
                            })),
                            Vec::new(),
                            UseAction::Ignite,
                            UseCost::Durability,
                        ));
                    }
                }
            }
            if let Some((base_id, count, false)) = builtin::candle_props(hit.block_state) {
                if let Some(lit) = builtin::candle_state(base_id, count, true) {
                    if let Ok(old_state) = world.set_block(hit.block_pos, lit, registry) {
                        return Some(PlaceAttempt::from_use(
                            Some(ActionOutcome::Succeeded(BlockEdit {
                                pos: hit.block_pos,
                                old_state,
                                new_state: lit,
                            })),
                            Vec::new(),
                            UseAction::Ignite,
                            UseCost::Durability,
                        ));
                    }
                }
            }
            if let Some((base_id, false)) = builtin::candle_cake_props(hit.block_state) {
                if let Some(lit) = builtin::candle_cake_state(base_id, true) {
                    if let Ok(old_state) = world.set_block(hit.block_pos, lit, registry) {
                        return Some(PlaceAttempt::from_use(
                            Some(ActionOutcome::Succeeded(BlockEdit {
                                pos: hit.block_pos,
                                old_state,
                                new_state: lit,
                            })),
                            Vec::new(),
                            UseAction::Ignite,
                            UseCost::Durability,
                        ));
                    }
                }
            }
            let target = hit.block_pos.checked_offset(hit.face)?;
            if hit.block_state == builtin::OBSIDIAN {
                let portal_beh =
                    zc_behavior::portals::try_light_nether_portal(world, registry, target);
                let mut pedits: Vec<BlockEdit> = portal_beh
                    .edits
                    .into_iter()
                    .map(|e| BlockEdit {
                        pos: e.pos,
                        old_state: e.old_state,
                        new_state: e.new_state,
                    })
                    .collect();
                if !pedits.is_empty() {
                    let first = pedits.remove(0);
                    return Some(PlaceAttempt::from_use(
                        Some(ActionOutcome::Succeeded(first)),
                        pedits,
                        UseAction::LightPortal,
                        UseCost::Durability,
                    ));
                }
            }
            let beh = zc_behavior::fire::ignite_at(world, registry, target);
            let mut edits: Vec<BlockEdit> = beh
                .edits
                .into_iter()
                .map(|e| BlockEdit {
                    pos: e.pos,
                    old_state: e.old_state,
                    new_state: e.new_state,
                })
                .collect();
            if edits.is_empty() {
                return None;
            }
            let first = edits.remove(0);
            Some(PlaceAttempt::from_use(
                Some(ActionOutcome::Succeeded(first)),
                edits,
                UseAction::Ignite,
                UseCost::Durability,
            ))
        }
        HeldUseItem::WaterBucket => {
            if builtin::cauldron_props(hit.block_state).is_some() {
                let full = builtin::cauldron_state(1, 3);
                if let Ok(old_state) = world.set_block(hit.block_pos, full, registry) {
                    return Some(PlaceAttempt::from_use(
                        Some(ActionOutcome::Succeeded(BlockEdit {
                            pos: hit.block_pos,
                            old_state,
                            new_state: full,
                        })),
                        Vec::new(),
                        UseAction::CauldronUse,
                        UseCost::None,
                    ));
                }
            }
            if !builtin::is_waterlogged(hit.block_state) {
                if let Some(wet) = builtin::waterlog_state(hit.block_state, true) {
                    if let Ok(old_state) = world.set_block(hit.block_pos, wet, registry) {
                        return Some(PlaceAttempt::from_use(
                            Some(ActionOutcome::Succeeded(BlockEdit {
                                pos: hit.block_pos,
                                old_state,
                                new_state: wet,
                            })),
                            Vec::new(),
                            UseAction::Waterlog,
                            UseCost::None,
                        ));
                    }
                }
            }
            let target = hit.block_pos.checked_offset(hit.face)?;
            if target.is_in_bounds()
                && world.contains_chunk(target.chunk_pos())
                && world.get_block(target).is_air()
            {
                if let Ok(old_state) = world.set_block(target, builtin::WATER, registry) {
                    return Some(PlaceAttempt::from_use(
                        Some(ActionOutcome::Succeeded(BlockEdit {
                            pos: target,
                            old_state,
                            new_state: builtin::WATER,
                        })),
                        Vec::new(),
                        UseAction::Waterlog,
                        UseCost::None,
                    ));
                }
            }
            None
        }
        HeldUseItem::LavaBucket => {
            if builtin::cauldron_props(hit.block_state).is_some() {
                let full = builtin::cauldron_state(2, 3);
                if let Ok(old_state) = world.set_block(hit.block_pos, full, registry) {
                    return Some(PlaceAttempt::from_use(
                        Some(ActionOutcome::Succeeded(BlockEdit {
                            pos: hit.block_pos,
                            old_state,
                            new_state: full,
                        })),
                        Vec::new(),
                        UseAction::CauldronUse,
                        UseCost::None,
                    ));
                }
            }
            let target = hit.block_pos.checked_offset(hit.face)?;
            if target.is_in_bounds()
                && world.contains_chunk(target.chunk_pos())
                && world.get_block(target).is_air()
            {
                if let Ok(old_state) = world.set_block(target, builtin::LAVA, registry) {
                    return Some(PlaceAttempt::from_use(
                        Some(ActionOutcome::Succeeded(BlockEdit {
                            pos: target,
                            old_state,
                            new_state: builtin::LAVA,
                        })),
                        Vec::new(),
                        UseAction::Waterlog,
                        UseCost::None,
                    ));
                }
            }
            None
        }
        HeldUseItem::PowderSnowBucket => {
            if builtin::cauldron_props(hit.block_state).is_some() {
                let full = builtin::cauldron_state(3, 3);
                if let Ok(old_state) = world.set_block(hit.block_pos, full, registry) {
                    return Some(PlaceAttempt::from_use(
                        Some(ActionOutcome::Succeeded(BlockEdit {
                            pos: hit.block_pos,
                            old_state,
                            new_state: full,
                        })),
                        Vec::new(),
                        UseAction::CauldronUse,
                        UseCost::None,
                    ));
                }
            }
            let target = hit.block_pos.checked_offset(hit.face)?;
            if target.is_in_bounds()
                && world.contains_chunk(target.chunk_pos())
                && world.get_block(target).is_air()
            {
                if let Ok(old_state) = world.set_block(target, builtin::POWDER_SNOW, registry) {
                    return Some(PlaceAttempt::from_use(
                        Some(ActionOutcome::Succeeded(BlockEdit {
                            pos: target,
                            old_state,
                            new_state: builtin::POWDER_SNOW,
                        })),
                        Vec::new(),
                        UseAction::Waterlog,
                        UseCost::None,
                    ));
                }
            }
            None
        }
        HeldUseItem::Bucket => {
            if let Some((kind, level)) = builtin::cauldron_props(hit.block_state) {
                if kind != 0 && level >= 3 {
                    if let Ok(old_state) =
                        world.set_block(hit.block_pos, builtin::CAULDRON, registry)
                    {
                        return Some(PlaceAttempt::from_use(
                            Some(ActionOutcome::Succeeded(BlockEdit {
                                pos: hit.block_pos,
                                old_state,
                                new_state: builtin::CAULDRON,
                            })),
                            Vec::new(),
                            UseAction::CauldronUse,
                            UseCost::None,
                        ));
                    }
                }
            }
            if builtin::is_waterlogged(hit.block_state) {
                if let Some(dry) = builtin::waterlog_state(hit.block_state, false) {
                    if let Ok(old_state) = world.set_block(hit.block_pos, dry, registry) {
                        return Some(PlaceAttempt::from_use(
                            Some(ActionOutcome::Succeeded(BlockEdit {
                                pos: hit.block_pos,
                                old_state,
                                new_state: dry,
                            })),
                            Vec::new(),
                            UseAction::DrainWaterlog,
                            UseCost::None,
                        ));
                    }
                }
            }
            if matches!(
                hit.block_state,
                builtin::WATER | builtin::LAVA | builtin::POWDER_SNOW
            ) {
                if let Ok(old_state) = world.set_block(hit.block_pos, builtin::AIR, registry) {
                    return Some(PlaceAttempt::from_use(
                        Some(ActionOutcome::Succeeded(BlockEdit {
                            pos: hit.block_pos,
                            old_state,
                            new_state: builtin::AIR,
                        })),
                        Vec::new(),
                        UseAction::DrainWaterlog,
                        UseCost::None,
                    ));
                }
            }
            None
        }
        HeldUseItem::Brush => {
            if builtin::suspicious_props(hit.block_state).is_some() {
                let old_state = hit.block_state;
                if let Some((new_state, loot)) =
                    zc_behavior::world_growth::brush_suspicious(world, registry, hit.block_pos)
                {
                    let mut att = PlaceAttempt::from_use_pos(
                        Some(ActionOutcome::Succeeded(BlockEdit {
                            pos: hit.block_pos,
                            old_state,
                            new_state,
                        })),
                        Vec::new(),
                        UseAction::BrushArchaeology,
                        UseCost::Durability,
                        hit.block_pos,
                    );
                    if let Some(key) = loot {
                        att.dropped_items.push(BeItemStack::new(key, 1));
                    }
                    return Some(att);
                }
            }
            None
        }
        HeldUseItem::EyeOfEnder => {
            if hit.block_state == builtin::END_PORTAL_FRAME {
                if let Ok(old_state) =
                    world.set_block(hit.block_pos, builtin::END_PORTAL_FRAME_EYE, registry)
                {
                    let act = zc_behavior::portals::try_activate_end_portal(
                        world,
                        registry,
                        hit.block_pos,
                    );
                    let extra: Vec<BlockEdit> = act
                        .edits
                        .into_iter()
                        .map(|e| BlockEdit {
                            pos: e.pos,
                            old_state: e.old_state,
                            new_state: e.new_state,
                        })
                        .collect();
                    return Some(PlaceAttempt::from_use_pos(
                        Some(ActionOutcome::Succeeded(BlockEdit {
                            pos: hit.block_pos,
                            old_state,
                            new_state: builtin::END_PORTAL_FRAME_EYE,
                        })),
                        extra,
                        UseAction::InsertEndEye,
                        UseCost::ConsumeOne,
                        hit.block_pos,
                    ));
                }
            }
            None
        }
        HeldUseItem::TrialKey | HeldUseItem::OminousTrialKey => {
            if matches!(
                hit.block_state,
                builtin::VAULT
                    | builtin::VAULT_ACTIVE
                    | builtin::VAULT_UNLOCKING
                    | builtin::VAULT_EJECTING
                    | builtin::VAULT_OMINOUS_ACTIVE
            ) {
                let key_is_ominous = held_use_item == HeldUseItem::OminousTrialKey;
                let mut vs = zc_behavior::god_systems::VaultState {
                    ominous: key_is_ominous || hit.block_state == builtin::VAULT_OMINOUS_ACTIVE,
                    ..Default::default()
                };
                let mut beh = zc_behavior::BehaviorOutcome::default();
                if let Some(loot) = zc_behavior::god_systems::try_unlock_vault(
                    world,
                    registry,
                    hit.block_pos,
                    &mut vs,
                    "player",
                    key_is_ominous,
                    &mut beh,
                ) {
                    let mut edits: Vec<BlockEdit> = beh
                        .edits
                        .into_iter()
                        .map(|e| BlockEdit {
                            pos: e.pos,
                            old_state: e.old_state,
                            new_state: e.new_state,
                        })
                        .collect();
                    let first = if edits.is_empty() {
                        None
                    } else {
                        Some(ActionOutcome::Succeeded(edits.remove(0)))
                    };
                    let mut att = PlaceAttempt::from_use_pos(
                        first,
                        edits,
                        UseAction::UnlockVault,
                        UseCost::ConsumeOne,
                        hit.block_pos,
                    );
                    att.dropped_items.push(BeItemStack::new(loot, 1));
                    return Some(att);
                }
            }
            None
        }
    }
}

#[allow(clippy::too_many_lines)] // placement & use-on-block rule table
#[allow(clippy::too_many_arguments)]
fn try_place(
    world: &mut World,
    registry: &Registry,
    player: &PlayerState,
    held_use_item: HeldUseItem,
    rng: &mut SimRng,
    respawn_point: &mut Option<BlockPos>,
    pending_shulker_item: &mut Option<BeItemStack>,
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
        // Right-clicking interactive blocks (lever, repeater, comparator, daylight detector,
        // button, non-iron door/trapdoor, fence gate) runs before hotbar validation.
        if let Some((att_dir, powered)) = builtin::lever_props(hit.block_state) {
            let new_state = builtin::lever_state(att_dir, !powered);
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
        if let Some((facing, delay, locked, powered)) = builtin::repeater_props(hit.block_state) {
            let next_delay = if delay >= 4 { 1 } else { delay + 1 };
            let new_state = builtin::repeater_state(facing, next_delay, locked, powered);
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
                UseAction::CycleRepeater,
                UseCost::None,
            );
        }
        if let Some((facing, mode, power)) = builtin::comparator_props(hit.block_state) {
            let next_mode = match mode {
                ComparatorMode::Compare => ComparatorMode::Subtract,
                ComparatorMode::Subtract => ComparatorMode::Compare,
            };
            let new_state = builtin::comparator_state(facing, next_mode, power);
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
                UseAction::ToggleComparatorMode,
                UseCost::None,
            );
        }
        if let Some((inverted, power)) = builtin::daylight_detector_props(hit.block_state) {
            let new_state = builtin::daylight_detector_state(!inverted, power);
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
                UseAction::ToggleDaylightDetector,
                UseCost::None,
            );
        }
        if let Some((family, att_dir, powered)) = builtin::button_props(hit.block_state) {
            if !powered {
                if let Some(new_state) = builtin::button_state(family, att_dir, true) {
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
                        UseAction::PressButton,
                        UseCost::None,
                    );
                }
            }
        }
        // Held non-block item use-on-block runs before copper door/trapdoor hand-toggle
        // so honeycomb waxes and axe scrapes copper doors/trapdoors instead of toggling them.
        if let Some(attempt) = try_use_item(world, registry, held_use_item, &hit, rng) {
            return attempt;
        }
        if hit.block_state == builtin::DRAGON_EGG {
            let mut next_u64 = |bound: u64| {
                let b = u32::try_from(bound).unwrap_or(u32::MAX);
                u64::from(rng.next_bounded(b))
            };
            if let Some(dest) = zc_behavior::portals::teleport_dragon_egg(
                world,
                registry,
                hit.block_pos,
                &mut next_u64,
            ) {
                return PlaceAttempt::from_use_pos(
                    Some(ActionOutcome::Succeeded(BlockEdit {
                        pos: hit.block_pos,
                        old_state: builtin::DRAGON_EGG,
                        new_state: builtin::AIR,
                    })),
                    vec![BlockEdit {
                        pos: dest,
                        old_state: builtin::AIR,
                        new_state: builtin::DRAGON_EGG,
                    }],
                    UseAction::TeleportDragonEgg,
                    UseCost::None,
                    dest,
                );
            }
        }
        if let Some(mut dp) = builtin::door_props(hit.block_state) {
            if !builtin::door_is_iron(dp.family) {
                let new_open = !dp.open;
                dp.open = new_open;
                if let Some(new_state) = builtin::door_state(dp) {
                    let res = match world.set_block(hit.block_pos, new_state, registry) {
                        Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
                            pos: hit.block_pos,
                            old_state,
                            new_state,
                        }),
                        Err(_) => ActionOutcome::Refused(ActionRefusal::OutOfBoundsOrUnloaded),
                    };
                    let mut extra = Vec::new();
                    if let Some(ppos) = partner_door_pos(hit.block_pos, dp.half) {
                        if ppos.is_in_bounds() && world.contains_chunk(ppos.chunk_pos()) {
                            if let Some(mut pp) = builtin::door_props(world.get_block(ppos)) {
                                if pp.family == dp.family && pp.half != dp.half {
                                    pp.open = new_open;
                                    if let Some(np) = builtin::door_state(pp) {
                                        if let Ok(old_state) = world.set_block(ppos, np, registry) {
                                            if old_state != np {
                                                extra.push(BlockEdit {
                                                    pos: ppos,
                                                    old_state,
                                                    new_state: np,
                                                });
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    // Double-door sync on hand toggle.
                    let side_dir = match dp.hinge {
                        DoorHinge::Left => dir_from_h(dp.facing.clockwise()),
                        DoorHinge::Right => dir_from_h(dp.facing.counter_clockwise()),
                    };
                    if let Some(dbl_pos) = hit.block_pos.checked_offset(side_dir) {
                        if dbl_pos.is_in_bounds() && world.contains_chunk(dbl_pos.chunk_pos()) {
                            if let Some(mut dbl) = builtin::door_props(world.get_block(dbl_pos)) {
                                if dbl.half == dp.half
                                    && dbl.facing == dp.facing
                                    && dbl.hinge != dp.hinge
                                    && !builtin::door_is_iron(dbl.family)
                                {
                                    dbl.open = new_open;
                                    if let Some(ns) = builtin::door_state(dbl) {
                                        if let Ok(old_state) =
                                            world.set_block(dbl_pos, ns, registry)
                                        {
                                            if old_state != ns {
                                                extra.push(BlockEdit {
                                                    pos: dbl_pos,
                                                    old_state,
                                                    new_state: ns,
                                                });
                                            }
                                        }
                                    }
                                    if let Some(dbl_p) = partner_door_pos(dbl_pos, dbl.half) {
                                        if dbl_p.is_in_bounds()
                                            && world.contains_chunk(dbl_p.chunk_pos())
                                        {
                                            if let Some(mut dpp) =
                                                builtin::door_props(world.get_block(dbl_p))
                                            {
                                                if dpp.family == dbl.family && dpp.half != dbl.half
                                                {
                                                    dpp.open = new_open;
                                                    if let Some(nps) = builtin::door_state(dpp) {
                                                        if let Ok(old_state) =
                                                            world.set_block(dbl_p, nps, registry)
                                                        {
                                                            if old_state != nps {
                                                                extra.push(BlockEdit {
                                                                    pos: dbl_p,
                                                                    old_state,
                                                                    new_state: nps,
                                                                });
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    return PlaceAttempt::from_use(
                        Some(res),
                        extra,
                        UseAction::ToggleDoor,
                        UseCost::None,
                    );
                }
            }
        }
        if let Some(mut tp) = builtin::trapdoor_props(hit.block_state) {
            if !builtin::trapdoor_is_iron(tp.family) {
                tp.open = !tp.open;
                if let Some(new_state) = builtin::trapdoor_state(tp) {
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
                        UseAction::ToggleTrapdoor,
                        UseCost::None,
                    );
                }
            }
        }
        if let Some(mut gp) = builtin::fence_gate_props(hit.block_state) {
            gp.open = !gp.open;
            if let Some(new_state) = builtin::fence_gate_state(gp) {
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
                    UseAction::ToggleFenceGate,
                    UseCost::None,
                );
            }
        }
        if let Some(bites) = builtin::cake_bites(hit.block_state) {
            let new_state = if bites < 6 {
                builtin::cake_state(bites + 1)
            } else {
                BlockStateId::AIR
            };
            let res = match world.set_block(hit.block_pos, new_state, registry) {
                Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
                    pos: hit.block_pos,
                    old_state,
                    new_state,
                }),
                Err(_) => ActionOutcome::Refused(ActionRefusal::OutOfBoundsOrUnloaded),
            };
            return PlaceAttempt::from_outcome(res);
        }
        if builtin::composter_level(hit.block_state) == Some(8) {
            let old_state = hit.block_state;
            let dropped =
                zc_behavior::workstations::use_composter(world, registry, hit.block_pos, None, 0);
            let new_state = world.get_block(hit.block_pos);
            let res = if new_state == old_state {
                None
            } else {
                Some(ActionOutcome::Succeeded(BlockEdit {
                    pos: hit.block_pos,
                    old_state,
                    new_state,
                }))
            };
            let mut att = PlaceAttempt::from_use_pos(
                res,
                Vec::new(),
                UseAction::UseComposter,
                UseCost::None,
                hit.block_pos,
            );
            if let Some(d) = dropped {
                att.dropped_items.push(d);
            }
            return att;
        }
        if hit.block_state == builtin::BELL {
            if world.block_entity(hit.block_pos).is_none() {
                world.set_block_entity(
                    hit.block_pos,
                    BlockEntity::Bell {
                        ringing_ticks: 0,
                        ring_direction: 0,
                    },
                );
            }
            zc_behavior::workstations::ring_bell(world, hit.block_pos, 0);
            return PlaceAttempt::from_use_pos(
                None,
                Vec::new(),
                UseAction::RingBell,
                UseCost::None,
                hit.block_pos,
            );
        }
        if builtin::is_bed_any(hit.block_state) {
            *respawn_point = Some(hit.block_pos);
            return PlaceAttempt::from_use_pos(
                None,
                Vec::new(),
                UseAction::SetRespawnBed,
                UseCost::None,
                hit.block_pos,
            );
        }
        if let Some(charges) = builtin::respawn_anchor_charges(hit.block_state) {
            if charges > 0 {
                *respawn_point = Some(hit.block_pos);
                return PlaceAttempt::from_use_pos(
                    None,
                    Vec::new(),
                    UseAction::SetRespawnBed,
                    UseCost::None,
                    hit.block_pos,
                );
            }
        }
        if builtin::furnace_props(hit.block_state).is_some() {
            if world.block_entity(hit.block_pos).is_none() {
                if let Some(be) = default_block_entity_for(hit.block_state) {
                    world.set_block_entity(hit.block_pos, be);
                }
            }
            return PlaceAttempt::from_use_pos(
                None,
                Vec::new(),
                UseAction::OpenFurnace,
                UseCost::None,
                hit.block_pos,
            );
        }
        if is_container_interactable(hit.block_state) {
            if hit.block_state != builtin::ENDER_CHEST
                && world.block_entity(hit.block_pos).is_none()
            {
                if let Some(be) = default_block_entity_for(hit.block_state) {
                    world.set_block_entity(hit.block_pos, be);
                }
            }
            return PlaceAttempt::from_use_pos(
                None,
                Vec::new(),
                UseAction::OpenContainer,
                UseCost::None,
                hit.block_pos,
            );
        }
        if is_workstation_interactable(hit.block_state) {
            if world.block_entity(hit.block_pos).is_none() {
                if let Some(be) = default_block_entity_for(hit.block_state) {
                    world.set_block_entity(hit.block_pos, be);
                }
            }
            return PlaceAttempt::from_use_pos(
                None,
                Vec::new(),
                UseAction::OpenWorkstation,
                UseCost::None,
                hit.block_pos,
            );
        }
        if builtin::is_sign_any(hit.block_state) {
            if world.block_entity(hit.block_pos).is_none() {
                world.set_block_entity(hit.block_pos, BlockEntity::new_sign());
            }
            return PlaceAttempt::from_use_pos(
                None,
                Vec::new(),
                UseAction::EditSign,
                UseCost::None,
                hit.block_pos,
            );
        }
        if hit.block_state == builtin::JUKEBOX {
            if world.block_entity(hit.block_pos).is_none() {
                world.set_block_entity(
                    hit.block_pos,
                    BlockEntity::Jukebox {
                        record_key: None,
                        ticks_playing: 0,
                    },
                );
            }
            return PlaceAttempt::from_use_pos(
                None,
                Vec::new(),
                UseAction::ToggleJukebox,
                UseCost::None,
                hit.block_pos,
            );
        }
        if hit.block_state == builtin::LECTERN {
            if world.block_entity(hit.block_pos).is_none() {
                world.set_block_entity(
                    hit.block_pos,
                    BlockEntity::Lectern {
                        book_title: None,
                        pages: Vec::new(),
                        current_page: 0,
                    },
                );
            }
            return PlaceAttempt::from_use_pos(
                None,
                Vec::new(),
                UseAction::UseLectern,
                UseCost::None,
                hit.block_pos,
            );
        }
        if let Some((1601, age, _)) = builtin::crop_props(hit.block_state) {
            if age >= 2 {
                if let Some(reset) = builtin::crop_state(1601, 1) {
                    if let Ok(old_state) = world.set_block(hit.block_pos, reset, registry) {
                        let mut att = PlaceAttempt::from_use_pos(
                            Some(ActionOutcome::Succeeded(BlockEdit {
                                pos: hit.block_pos,
                                old_state,
                                new_state: reset,
                            })),
                            Vec::new(),
                            UseAction::HarvestBerries,
                            UseCost::None,
                            hit.block_pos,
                        );
                        att.dropped_items.push(BeItemStack::new(
                            "zc:sweet_berries",
                            if age == 3 { 3 } else { 2 },
                        ));
                        return att;
                    }
                }
            }
        }
        if hit.block_state == builtin::CAVE_VINES_LIT
            || hit.block_state == builtin::CAVE_VINES_PLANT_LIT
        {
            let unlit = if hit.block_state == builtin::CAVE_VINES_LIT {
                builtin::CAVE_VINES
            } else {
                builtin::CAVE_VINES_PLANT
            };
            if let Ok(old_state) = world.set_block(hit.block_pos, unlit, registry) {
                let mut att = PlaceAttempt::from_use_pos(
                    Some(ActionOutcome::Succeeded(BlockEdit {
                        pos: hit.block_pos,
                        old_state,
                        new_state: unlit,
                    })),
                    Vec::new(),
                    UseAction::HarvestBerries,
                    UseCost::None,
                    hit.block_pos,
                );
                att.dropped_items
                    .push(BeItemStack::new("zc:glow_berries", 1));
                return att;
            }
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
    let hfacing = horizontal_facing_from_look(player.look_direction());
    if builtin::is_repeater(place_id) {
        place_id = builtin::repeater_state(hfacing, 1, false, false);
    } else if builtin::is_comparator(place_id) {
        place_id = builtin::comparator_state(hfacing, ComparatorMode::Compare, 0);
    } else if builtin::is_observer(place_id) {
        place_id = builtin::observer_state(facing_from_look(player.look_direction()), false);
    } else if builtin::is_lever_any(place_id) {
        let att_dir = u8::try_from(hit.face.opposite().index()).unwrap_or(1);
        place_id = builtin::lever_state(att_dir, false);
    } else if let Some((family, _, _)) = builtin::button_props(place_id) {
        let att_dir = u8::try_from(hit.face.opposite().index()).unwrap_or(1);
        if let Some(oriented) = builtin::button_state(family, att_dir, false) {
            place_id = oriented;
        }
    } else if builtin::is_tripwire_hook(place_id) {
        let hook_facing =
            HorizontalFacing::from_dir_index(u8::try_from(hit.face.index()).unwrap_or(3))
                .unwrap_or(hfacing.opposite());
        place_id = builtin::tripwire_hook_state(hook_facing, false, false);
    } else if let Some(tp) = builtin::trapdoor_props(place_id) {
        let half = match hit.face {
            Direction::Up => TrapdoorHalf::Bottom,
            Direction::Down => TrapdoorHalf::Top,
            _ => {
                if hit.hit_point.y - f64::from(hit.block_pos.y) > 0.5 {
                    TrapdoorHalf::Top
                } else {
                    TrapdoorHalf::Bottom
                }
            }
        };
        if let Some(oriented) = builtin::trapdoor_state(TrapdoorProps {
            family: tp.family,
            facing: hfacing.opposite(),
            half,
            open: false,
            powered: false,
        }) {
            place_id = oriented;
        }
    } else if let Some(gp) = builtin::fence_gate_props(place_id) {
        if let Some(oriented) = builtin::fence_gate_state(FenceGateProps {
            family: gp.family,
            facing: hfacing,
            open: false,
            powered: false,
        }) {
            place_id = oriented;
        }
    } else if builtin::hopper_facing(place_id).is_some() {
        let dir_idx = match hit.face.opposite() {
            Direction::North => 3,
            Direction::South => 2,
            Direction::East => 4,
            Direction::West => 5,
            _ => 1,
        };
        place_id = builtin::hopper_state(dir_idx);
    } else if builtin::dispenser_facing(place_id).is_some() {
        place_id = builtin::dispenser_state(facing_from_look(player.look_direction()));
    } else if builtin::dropper_facing(place_id).is_some() {
        place_id = builtin::dropper_state(facing_from_look(player.look_direction()));
    } else if builtin::crafter_facing(place_id).is_some() {
        place_id = builtin::crafter_state(facing_from_look(player.look_direction()));
    } else if let Some((base, _, _)) = builtin::stairs_props(place_id) {
        let is_top = match hit.face {
            Direction::Up => false,
            Direction::Down => true,
            _ => hit.hit_point.y - f64::from(hit.block_pos.y) > 0.5,
        };
        if let Some(oriented) = builtin::stairs_state(base, hfacing, is_top) {
            place_id = oriented;
        }
    } else if let Some((base, _)) = builtin::lantern_props(place_id) {
        let hanging = matches!(hit.face, Direction::Down);
        if let Some(oriented) = builtin::lantern_state(base, hanging) {
            place_id = oriented;
        }
    } else if let Some((base, _)) = builtin::chain_props(place_id) {
        let axis = match hit.face {
            Direction::East | Direction::West => 0,
            Direction::Up | Direction::Down => 1,
            Direction::North | Direction::South => 2,
        };
        if let Some(oriented) = builtin::chain_state(base, axis) {
            place_id = oriented;
        }
    } else if builtin::ladder_facing(place_id).is_some() {
        let ladder_f =
            HorizontalFacing::from_dir_index(u8::try_from(hit.face.index()).unwrap_or(3))
                .unwrap_or(hfacing.opposite());
        place_id = builtin::ladder_state(ladder_f);
    } else if let Some((base, _)) = builtin::rod_props(place_id) {
        let dir_idx = u8::try_from(hit.face.index()).unwrap_or(0);
        if let Some(oriented) = builtin::rod_state(base, dir_idx) {
            place_id = oriented;
        }
    }
    if place_id.is_air() || !registry.contains_id(place_id) {
        return PlaceAttempt::from_outcome(ActionOutcome::Refused(
            ActionRefusal::InvalidHotbarState,
        ));
    }

    // Wave 4 in-place stacking: candles (1..=4), segmented cover (1..=4), snow layers (1..=8).
    if let (Some((held_base, _, _)), Some((hit_base, count, lit))) = (
        builtin::candle_props(place_id),
        builtin::candle_props(hit.block_state),
    ) {
        if held_base == hit_base && count < 4 {
            if let Some(stacked) = builtin::candle_state(hit_base, count + 1, lit) {
                let res = match world.set_block(hit.block_pos, stacked, registry) {
                    Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
                        pos: hit.block_pos,
                        old_state,
                        new_state: stacked,
                    }),
                    Err(_) => ActionOutcome::Refused(ActionRefusal::OutOfBoundsOrUnloaded),
                };
                return PlaceAttempt::from_outcome(res);
            }
        }
    }
    if let (Some((held_base, _)), Some((hit_base, count))) = (
        builtin::segmented_cover_props(place_id),
        builtin::segmented_cover_props(hit.block_state),
    ) {
        if held_base == hit_base && count < 4 {
            if let Some(stacked) = builtin::segmented_cover_state(hit_base, count + 1) {
                let res = match world.set_block(hit.block_pos, stacked, registry) {
                    Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
                        pos: hit.block_pos,
                        old_state,
                        new_state: stacked,
                    }),
                    Err(_) => ActionOutcome::Refused(ActionRefusal::OutOfBoundsOrUnloaded),
                };
                return PlaceAttempt::from_outcome(res);
            }
        }
    }
    if builtin::snow_layers(place_id).is_some() {
        if let Some(layers) = builtin::snow_layers(hit.block_state) {
            if layers < 8 {
                let stacked = builtin::snow_layer_state(layers + 1);
                if would_block_overlap_aabb(hit.block_pos, stacked, registry, player.aabb()) {
                    return PlaceAttempt::from_outcome(ActionOutcome::Refused(
                        ActionRefusal::OverlapsPlayer,
                    ));
                }
                let res = match world.set_block(hit.block_pos, stacked, registry) {
                    Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
                        pos: hit.block_pos,
                        old_state,
                        new_state: stacked,
                    }),
                    Err(_) => ActionOutcome::Refused(ActionRefusal::OutOfBoundsOrUnloaded),
                };
                return PlaceAttempt::from_outcome(res);
            }
        }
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

    // Two-cell vertical door placement with double-door hinge auto-mirroring.
    if let Some(dp) = builtin::door_props(place_id) {
        let Some(upper_pos) = place_pos.checked_offset(Direction::Up) else {
            return PlaceAttempt::from_outcome(ActionOutcome::Refused(
                ActionRefusal::OutOfBoundsOrUnloaded,
            ));
        };
        if !upper_pos.is_in_bounds() || !world.contains_chunk(upper_pos.chunk_pos()) {
            return PlaceAttempt::from_outcome(ActionOutcome::Refused(
                ActionRefusal::OutOfBoundsOrUnloaded,
            ));
        }
        let upper_existing = world.get_block(upper_pos);
        let upper_replaceable = registry
            .get(upper_existing)
            .is_some_and(|def| def.props.replaceable);
        if !upper_replaceable {
            return PlaceAttempt::from_outcome(ActionOutcome::Refused(
                ActionRefusal::TargetOccupied,
            ));
        }
        let mut hinge = DoorHinge::Left;
        let left_dir = dir_from_h(hfacing.counter_clockwise());
        if let Some(left_pos) = place_pos.checked_offset(left_dir) {
            if left_pos.is_in_bounds() && world.contains_chunk(left_pos.chunk_pos()) {
                if let Some(lp) = builtin::door_props(world.get_block(left_pos)) {
                    if lp.half == DoorHalf::Lower
                        && lp.facing == hfacing
                        && lp.hinge == DoorHinge::Left
                    {
                        hinge = DoorHinge::Right;
                    }
                }
            }
        }
        let lower_props = DoorProps {
            family: dp.family,
            half: DoorHalf::Lower,
            facing: hfacing,
            open: false,
            hinge,
            powered: false,
        };
        let upper_props = DoorProps {
            half: DoorHalf::Upper,
            ..lower_props
        };
        let Some(lower_id) = builtin::door_state(lower_props) else {
            return PlaceAttempt::from_outcome(ActionOutcome::Refused(
                ActionRefusal::InvalidHotbarState,
            ));
        };
        let Some(upper_id) = builtin::door_state(upper_props) else {
            return PlaceAttempt::from_outcome(ActionOutcome::Refused(
                ActionRefusal::InvalidHotbarState,
            ));
        };
        if would_block_overlap_aabb(place_pos, lower_id, registry, player.aabb())
            || would_block_overlap_aabb(upper_pos, upper_id, registry, player.aabb())
        {
            return PlaceAttempt::from_outcome(ActionOutcome::Refused(
                ActionRefusal::OverlapsPlayer,
            ));
        }
        let res = match world.set_block(place_pos, lower_id, registry) {
            Ok(old_state) => ActionOutcome::Succeeded(BlockEdit {
                pos: place_pos,
                old_state,
                new_state: lower_id,
            }),
            Err(_) => {
                return PlaceAttempt::from_outcome(ActionOutcome::Refused(
                    ActionRefusal::OutOfBoundsOrUnloaded,
                ));
            }
        };
        let mut extra = Vec::new();
        if let Ok(old_upper) = world.set_block(upper_pos, upper_id, registry) {
            extra.push(BlockEdit {
                pos: upper_pos,
                old_state: old_upper,
                new_state: upper_id,
            });
        }
        return PlaceAttempt {
            result: Some(res),
            extra_edits: extra,
            use_action: None,
            interacted_pos: None,
            dropped_items: Vec::new(),
        };
    }

    let res = match world.set_block(place_pos, place_id, registry) {
        Ok(old_state) => {
            if let Some(be) = default_block_entity_for(place_id) {
                world.set_block_entity(place_pos, be);
            }
            if builtin::is_chest_like(place_id) && !sneak {
                let _ = zc_behavior::pair_double_chest(world, place_pos);
            }
            if builtin::is_shulker_box(place_id) {
                if let Some(shulker_item) = pending_shulker_item.take() {
                    zc_behavior::unpack_shulker_item(world, place_pos, &shulker_item);
                }
            }
            ActionOutcome::Succeeded(BlockEdit {
                pos: place_pos,
                old_state,
                new_state: place_id,
            })
        }
        Err(_) => ActionOutcome::Refused(ActionRefusal::OutOfBoundsOrUnloaded),
    };
    PlaceAttempt::from_outcome(res)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn step_interaction(
    world: &mut World,
    registry: &Registry,
    player: &PlayerState,
    held_use_item: HeldUseItem,
    rng: &mut SimRng,
    trackers: &mut InteractionTrackers,
    respawn_point: &mut Option<BlockPos>,
    pending_shulker_item: &mut Option<BeItemStack>,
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
        let res = try_break(world, registry, player, &mut outcome.dropped_items);
        if let ActionOutcome::Succeeded(edit) = res {
            outcome.edits.push(edit);
            trackers.break_cooldown = ACTION_COOLDOWN_TICKS;
        }
        outcome.break_result = Some(res);
    }

    if want_place {
        let attempt = try_place(
            world,
            registry,
            player,
            held_use_item,
            rng,
            respawn_point,
            pending_shulker_item,
            input.sneak,
        );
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
        outcome.interacted_pos = attempt.interacted_pos;
        outcome.dropped_items.extend(attempt.dropped_items);
    }

    trackers.prev_break_held = input.break_held;
    trackers.prev_place_held = input.place_held;
    outcome
}
