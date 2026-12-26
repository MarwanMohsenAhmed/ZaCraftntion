//! Wave 3 block-entity runtime logic: smelting (furnace, blast furnace, smoker),
//! hopper transfer/locking, dispenser/dropper/crafter actuation, double-chest
//! pairing, shulker item retention, and the canonical active-BE ticker.

use zc_registry::{builtin, BlockStateId, Registry};
use zc_world::{
    BeItemStack, BlockEntity, BlockPos, ContainerKind, Direction, FurnaceBeKind, World,
};

use crate::redstone;
use crate::workstations;

/// Result of triggering a dispenser, dropper, or crafter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DispenseResult {
    /// No non-empty slot or no valid recipe matched.
    Empty,
    /// Item was pushed directly into a container in front.
    Transferred(BeItemStack),
    /// Dispenser placed a block/fluid in front (e.g. water/lava bucket, TNT).
    PlacedBlock(BlockPos, BlockStateId),
    /// Dispenser scooped a fluid source into an empty bucket (returned bucket key).
    ScoopedFluid(BlockPos, String),
    /// Dispenser launched a projectile item (e.g. arrow, snowball, egg).
    LaunchedProjectile(String),
    /// Item was ejected into the world as a dropped item stack.
    DroppedItem(BeItemStack),
    /// Auto-crafter produced a crafted item stack.
    Crafted(BeItemStack),
}

/// Returns `(output_item_key, xp_per_item)` if `input_key` can be smelted in `kind`.
#[must_use]
pub fn smelt_recipe(kind: FurnaceBeKind, input_key: &str) -> Option<(&'static str, f32)> {
    // Ores & metals: Furnace + BlastFurnace.
    let ore_match = match input_key {
        "zc:raw_iron" | "zc:iron_ore" | "zc:deepslate_iron_ore" => Some(("zc:iron_ingot", 0.7)),
        "zc:raw_gold" | "zc:gold_ore" | "zc:deepslate_gold_ore" | "zc:nether_gold_ore" => {
            Some(("zc:gold_ingot", 1.0))
        }
        "zc:raw_copper" | "zc:copper_ore" | "zc:deepslate_copper_ore" => {
            Some(("zc:copper_ingot", 0.7))
        }
        "zc:ancient_debris" => Some(("zc:netherite_scrap", 2.0)),
        "zc:coal_ore" | "zc:deepslate_coal_ore" => Some(("zc:coal", 0.1)),
        "zc:diamond_ore" | "zc:deepslate_diamond_ore" => Some(("zc:diamond", 1.0)),
        "zc:emerald_ore" | "zc:deepslate_emerald_ore" => Some(("zc:emerald", 1.0)),
        "zc:redstone_ore" | "zc:deepslate_redstone_ore" => Some(("zc:redstone", 0.7)),
        "zc:lapis_ore" | "zc:deepslate_lapis_ore" => Some(("zc:lapis_lazuli", 0.2)),
        "zc:nether_quartz_ore" => Some(("zc:quartz", 0.2)),
        _ => None,
    };
    if let Some(res) = ore_match {
        if matches!(kind, FurnaceBeKind::Furnace | FurnaceBeKind::BlastFurnace) {
            return Some(res);
        }
        return None;
    }

    // Foods: Furnace + Smoker.
    let food_match = match input_key {
        "zc:beef" | "zc:raw_beef" => Some(("zc:cooked_beef", 0.35)),
        "zc:porkchop" | "zc:raw_porkchop" => Some(("zc:cooked_porkchop", 0.35)),
        "zc:chicken" | "zc:raw_chicken" => Some(("zc:cooked_chicken", 0.35)),
        "zc:mutton" | "zc:raw_mutton" => Some(("zc:cooked_mutton", 0.35)),
        "zc:rabbit" | "zc:raw_rabbit" => Some(("zc:cooked_rabbit", 0.35)),
        "zc:cod" | "zc:raw_cod" => Some(("zc:cooked_cod", 0.35)),
        "zc:salmon" | "zc:raw_salmon" => Some(("zc:cooked_salmon", 0.35)),
        "zc:potato" => Some(("zc:baked_potato", 0.35)),
        "zc:kelp" => Some(("zc:dried_kelp", 0.1)),
        _ => None,
    };
    if let Some(res) = food_match {
        if matches!(kind, FurnaceBeKind::Furnace | FurnaceBeKind::Smoker) {
            return Some(res);
        }
        return None;
    }

    // General blocks: regular Furnace only.
    if kind != FurnaceBeKind::Furnace {
        return None;
    }
    match input_key {
        "zc:cobblestone" => Some(("zc:stone", 0.1)),
        "zc:stone" => Some(("zc:smooth_stone", 0.1)),
        "zc:sand" | "zc:red_sand" => Some(("zc:glass", 0.1)),
        "zc:clay_ball" => Some(("zc:brick", 0.3)),
        "zc:netherrack" => Some(("zc:nether_brick", 0.1)),
        "zc:wet_sponge" => Some(("zc:sponge", 0.15)),
        "zc:cactus" => Some(("zc:green_dye", 1.0)),
        "zc:oak_log" | "zc:spruce_log" | "zc:birch_log" | "zc:jungle_log" | "zc:acacia_log"
        | "zc:dark_oak_log" | "zc:mangrove_log" | "zc:cherry_log" => Some(("zc:charcoal", 0.15)),
        _ => None,
    }
}

/// Returns burn duration in ticks for fuel items, or `None` if not a valid fuel.
#[must_use]
pub fn fuel_burn_ticks(item_key: &str) -> Option<u16> {
    match item_key {
        "zc:lava_bucket" => Some(20_000),
        "zc:coal_block" => Some(16_000),
        "zc:dried_kelp_block" => Some(4_000),
        "zc:blaze_rod" => Some(2_400),
        "zc:coal" | "zc:charcoal" => Some(1_600),
        "zc:oak_log" | "zc:spruce_log" | "zc:birch_log" | "zc:jungle_log" | "zc:acacia_log"
        | "zc:dark_oak_log" | "zc:oak_planks" | "zc:spruce_planks" | "zc:birch_planks"
        | "zc:crafting_table" | "zc:chest" | "zc:barrel" => Some(300),
        "zc:oak_slab" | "zc:spruce_slab" | "zc:birch_slab" => Some(150),
        "zc:stick" | "zc:oak_sapling" | "zc:bamboo" => Some(100),
        _ => None,
    }
}

fn dir_from_idx(idx: u8) -> Direction {
    match idx {
        0 => Direction::Up,
        1 => Direction::Down,
        2 => Direction::North,
        3 => Direction::South,
        4 => Direction::West,
        _ => Direction::East,
    }
}

/// Advances a furnace/blast furnace/smoker block entity by 1 tick.
/// Returns `true` if its lit block state changed.
pub fn tick_furnace(world: &mut World, registry: &Registry, pos: BlockPos) -> bool {
    let mut state_changed = false;
    let mut new_lit_state: Option<(builtin::FurnaceKind, bool)> = None;

    if let Some(BlockEntity::Furnace {
        kind,
        input,
        fuel,
        output,
        burn_time,
        burn_duration,
        cook_time,
        cook_total,
        stored_xp,
    }) = world.block_entity_mut(pos)
    {
        let was_lit = *burn_time > 0;
        if *burn_time > 0 {
            *burn_time -= 1;
        }

        let recipe = input
            .as_ref()
            .and_then(|inp| smelt_recipe(*kind, &inp.item_key));
        let can_output = recipe.is_some_and(|(out_key, _)| match output.as_ref() {
            None => true,
            Some(existing) => existing.item_key == out_key && existing.count < existing.max_stack(),
        });

        // Ignite new fuel if burn_time == 0 and we have a valid smeltable input.
        if *burn_time == 0 && can_output {
            if let Some(fuel_stack) = fuel.as_mut() {
                if let Some(ticks) = fuel_burn_ticks(&fuel_stack.item_key) {
                    let is_lava = fuel_stack.item_key == "zc:lava_bucket";
                    *burn_time = ticks;
                    *burn_duration = ticks;
                    if is_lava {
                        "zc:bucket".clone_into(&mut fuel_stack.item_key);
                        fuel_stack.count = 1;
                    } else if fuel_stack.count <= 1 {
                        *fuel = None;
                    } else {
                        fuel_stack.count -= 1;
                    }
                }
            }
        }

        if *burn_time > 0 && can_output {
            *cook_total = kind.cook_ticks();
            *cook_time += 1;
            if *cook_time >= *cook_total {
                *cook_time = 0;
                if let Some((out_key, xp)) = recipe {
                    if let Some(inp) = input.as_mut() {
                        if inp.count <= 1 {
                            *input = None;
                        } else {
                            inp.count -= 1;
                        }
                    }
                    match output.as_mut() {
                        Some(existing) => existing.count += 1,
                        None => *output = Some(BeItemStack::new(out_key, 1)),
                    }
                    *stored_xp += xp;
                }
            }
        } else if !can_output {
            *cook_time = 0;
        } else if *cook_time > 0 {
            *cook_time = cook_time.saturating_sub(2);
        }

        let is_lit = *burn_time > 0;
        if is_lit != was_lit {
            let fk = match *kind {
                FurnaceBeKind::Furnace => builtin::FurnaceKind::Furnace,
                FurnaceBeKind::BlastFurnace => builtin::FurnaceKind::BlastFurnace,
                FurnaceBeKind::Smoker => builtin::FurnaceKind::Smoker,
            };
            new_lit_state = Some((fk, is_lit));
        }
    }

    if let Some((fk, lit)) = new_lit_state {
        let target = builtin::furnace_state(fk, lit);
        if world.get_block(pos) != target && world.set_block(pos, target, registry).is_ok() {
            state_changed = true;
        }
    }
    state_changed
}

/// Drains and returns accumulated XP from a furnace at `pos`.
pub fn take_furnace_xp(world: &mut World, pos: BlockPos) -> f32 {
    if let Some(BlockEntity::Furnace { stored_xp, .. }) = world.block_entity_mut(pos) {
        let xp = *stored_xp;
        *stored_xp = 0.0;
        xp
    } else {
        0.0
    }
}

/// Advances a hopper at `pos` by 1 tick: respects redstone locking and 8-tick
/// cooldown, pulling from above and pushing in its facing direction.
pub fn tick_hopper(world: &mut World, registry: &Registry, pos: BlockPos) -> bool {
    let Some(facing_idx) = builtin::hopper_facing(world.get_block(pos)) else {
        return false;
    };
    // Decrement cooldown even when locked.
    let ready = if let Some(BlockEntity::Container {
        kind: ContainerKind::Hopper,
        cooldown_ticks,
        ..
    }) = world.block_entity_mut(pos)
    {
        if *cooldown_ticks > 0 {
            *cooldown_ticks -= 1;
            false
        } else {
            true
        }
    } else {
        return false;
    };

    if !ready || redstone::is_position_powered(world, registry, pos) {
        return false;
    }

    let mut moved = false;

    // 1. Push 1 item into target container in facing direction.
    let push_dir = dir_from_idx(facing_idx);
    if let Some(target_pos) = pos.checked_offset(push_dir) {
        if let Some(item) = take_one_from_hopper(world, pos) {
            if insert_into_target(world, target_pos, push_dir, item.clone()) {
                moved = true;
            } else if let Some(be) = world.block_entity_mut(pos) {
                // Roll back if target was full.
                let _ = be.container_insert(item);
            }
        }
    }

    // 2. Pull 1 item from container directly above (PosY).
    if let Some(above_pos) = pos.checked_offset(Direction::Up) {
        if let Some(item) = take_one_from_source_above(world, above_pos) {
            let leftover = world
                .block_entity_mut(pos)
                .and_then(|be| be.container_insert(item.clone()));
            if leftover.is_none() {
                moved = true;
            } else {
                // Roll back into source above if hopper was full.
                let _ = insert_into_target(world, above_pos, Direction::Down, item);
            }
        }
    }

    if moved {
        if let Some(BlockEntity::Container {
            kind: ContainerKind::Hopper,
            cooldown_ticks,
            ..
        }) = world.block_entity_mut(pos)
        {
            *cooldown_ticks = 8;
        }
    }
    moved
}

fn take_one_from_hopper(world: &mut World, pos: BlockPos) -> Option<BeItemStack> {
    world.block_entity_mut(pos)?.container_take_one()
}

fn take_one_from_source_above(world: &mut World, above: BlockPos) -> Option<BeItemStack> {
    match world.block_entity_mut(above)? {
        BlockEntity::Container { .. } => world.block_entity_mut(above)?.container_take_one(),
        BlockEntity::Furnace { output, .. } => {
            let st = output.as_mut()?;
            let mut one = st.clone();
            one.count = 1;
            if st.count <= 1 {
                *output = None;
            } else {
                st.count -= 1;
            }
            Some(one)
        }
        _ => None,
    }
}

fn insert_into_target(
    world: &mut World,
    target: BlockPos,
    push_dir: Direction,
    item: BeItemStack,
) -> bool {
    let Some(be) = world.block_entity_mut(target) else {
        return false;
    };
    match be {
        BlockEntity::Container { .. } => be.container_insert(item).is_none(),
        BlockEntity::Furnace { input, fuel, .. } => {
            // Pushing downward inserts into input slot; pushing sideways inserts into fuel slot.
            let slot = if push_dir == Direction::Down {
                input
            } else {
                if fuel_burn_ticks(&item.item_key).is_none() {
                    return false;
                }
                fuel
            };
            match slot.as_mut() {
                None => {
                    *slot = Some(item);
                    true
                }
                Some(existing)
                    if existing.can_stack_with(&item)
                        && existing.count + item.count <= existing.max_stack() =>
                {
                    existing.count += item.count;
                    true
                }
                _ => false,
            }
        }
        _ => false,
    }
}

/// Triggers a dispenser at `pos` using `rng_u64` for deterministic slot selection.
pub fn trigger_dispenser(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    rng_u64: u64,
) -> DispenseResult {
    let Some(facing_idx) = builtin::dispenser_facing(world.get_block(pos)) else {
        return DispenseResult::Empty;
    };
    let dir = dir_from_idx(facing_idx);
    let Some(front) = pos.checked_offset(dir) else {
        return DispenseResult::Empty;
    };
    let Some((slot_idx, item)) = pick_random_non_empty_slot(world, pos, rng_u64) else {
        return DispenseResult::Empty;
    };

    match item.item_key.as_str() {
        "zc:water_bucket" => {
            if world.get_block(front) == BlockStateId::AIR
                && world.set_block(front, builtin::WATER, registry).is_ok()
            {
                replace_slot_with_bucket(world, pos, slot_idx, "zc:bucket");
                return DispenseResult::PlacedBlock(front, builtin::WATER);
            }
        }
        "zc:lava_bucket" => {
            if world.get_block(front) == BlockStateId::AIR
                && world.set_block(front, builtin::LAVA, registry).is_ok()
            {
                replace_slot_with_bucket(world, pos, slot_idx, "zc:bucket");
                return DispenseResult::PlacedBlock(front, builtin::LAVA);
            }
        }
        "zc:bucket" => {
            let fblk = world.get_block(front);
            if fblk == builtin::WATER && world.set_block(front, BlockStateId::AIR, registry).is_ok()
            {
                replace_slot_with_bucket(world, pos, slot_idx, "zc:water_bucket");
                return DispenseResult::ScoopedFluid(front, "zc:water_bucket".to_owned());
            }
            if fblk == builtin::LAVA && world.set_block(front, BlockStateId::AIR, registry).is_ok()
            {
                replace_slot_with_bucket(world, pos, slot_idx, "zc:lava_bucket");
                return DispenseResult::ScoopedFluid(front, "zc:lava_bucket".to_owned());
            }
        }
        "zc:tnt" => {
            if world.get_block(front) == BlockStateId::AIR
                && world.set_block(front, builtin::TNT, registry).is_ok()
            {
                decrement_slot(world, pos, slot_idx);
                return DispenseResult::PlacedBlock(front, builtin::TNT);
            }
        }
        "zc:arrow" | "zc:snowball" | "zc:egg" | "zc:fire_charge" => {
            decrement_slot(world, pos, slot_idx);
            return DispenseResult::LaunchedProjectile(item.item_key);
        }
        _ => {}
    }

    // Default fallback: drop 1 item in front.
    decrement_slot(world, pos, slot_idx);
    let mut dropped = item;
    dropped.count = 1;
    DispenseResult::DroppedItem(dropped)
}

/// Triggers a dropper at `pos`: pushes 1 random item into a front container if
/// present, otherwise drops it into the world.
pub fn trigger_dropper(world: &mut World, pos: BlockPos, rng_u64: u64) -> DispenseResult {
    let Some(facing_idx) = builtin::dropper_facing(world.get_block(pos)) else {
        return DispenseResult::Empty;
    };
    let dir = dir_from_idx(facing_idx);
    let Some((slot_idx, mut item)) = pick_random_non_empty_slot(world, pos, rng_u64) else {
        return DispenseResult::Empty;
    };
    item.count = 1;
    decrement_slot(world, pos, slot_idx);

    if let Some(front) = pos.checked_offset(dir) {
        if insert_into_target(world, front, dir, item.clone()) {
            return DispenseResult::Transferred(item);
        }
    }
    DispenseResult::DroppedItem(item)
}

/// Triggers an auto-crafter at `pos`: matches its 3×3 grid, consumes 1 item from
/// each occupied slot, and pushes the crafted result into a front container or drops it.
pub fn trigger_crafter(world: &mut World, pos: BlockPos) -> DispenseResult {
    let Some(facing_idx) = builtin::crafter_facing(world.get_block(pos)) else {
        return DispenseResult::Empty;
    };
    let dir = dir_from_idx(facing_idx);
    let keys: [Option<String>; 9] = {
        let Some(BlockEntity::Container {
            kind: ContainerKind::Crafter,
            slots,
            disabled_slots,
            ..
        }) = world.block_entity(pos)
        else {
            return DispenseResult::Empty;
        };
        let mut arr: [Option<String>; 9] = Default::default();
        for (i, slot) in slots.iter().enumerate().take(9) {
            if (*disabled_slots & (1 << i)) == 0 {
                arr[i] = slot.as_ref().map(|s| s.item_key.clone());
            }
        }
        arr
    };
    let refs: [Option<&str>; 9] = std::array::from_fn(|i| keys[i].as_deref());
    let Some((out_key, out_count)) = workstations::craft_3x3(&refs) else {
        return DispenseResult::Empty;
    };

    // Consume 1 from every occupied enabled slot.
    if let Some(BlockEntity::Container {
        slots,
        disabled_slots,
        ..
    }) = world.block_entity_mut(pos)
    {
        for (i, slot) in slots.iter_mut().enumerate().take(9) {
            if (*disabled_slots & (1 << i)) == 0 {
                if let Some(st) = slot.as_mut() {
                    if st.count <= 1 {
                        *slot = None;
                    } else {
                        st.count -= 1;
                    }
                }
            }
        }
    }

    let crafted = BeItemStack::new(out_key, out_count);
    if let Some(front) = pos.checked_offset(dir) {
        if insert_into_target(world, front, dir, crafted.clone()) {
            return DispenseResult::Transferred(crafted);
        }
    }
    DispenseResult::Crafted(crafted)
}

fn pick_random_non_empty_slot(
    world: &World,
    pos: BlockPos,
    rng_u64: u64,
) -> Option<(usize, BeItemStack)> {
    let BlockEntity::Container { slots, .. } = world.block_entity(pos)? else {
        return None;
    };
    let mut non_empty = Vec::new();
    for (i, s) in slots.iter().enumerate() {
        if let Some(st) = s {
            non_empty.push((i, st.clone()));
        }
    }
    if non_empty.is_empty() {
        return None;
    }
    let idx = (rng_u64 as usize) % non_empty.len();
    Some(non_empty.swap_remove(idx))
}

fn decrement_slot(world: &mut World, pos: BlockPos, slot_idx: usize) {
    if let Some(BlockEntity::Container { slots, .. }) = world.block_entity_mut(pos) {
        if let Some(slot) = slots.get_mut(slot_idx) {
            if let Some(st) = slot.as_mut() {
                if st.count <= 1 {
                    *slot = None;
                } else {
                    st.count -= 1;
                }
            }
        }
    }
}

fn replace_slot_with_bucket(world: &mut World, pos: BlockPos, slot_idx: usize, new_key: &str) {
    if let Some(BlockEntity::Container { slots, .. }) = world.block_entity_mut(pos) {
        if let Some(slot) = slots.get_mut(slot_idx) {
            *slot = Some(BeItemStack::new(new_key, 1));
        }
    }
}

/// Attempts to pair a newly placed chest/trapped chest at `pos` with an adjacent
/// unpaired chest of the exact same block type to form a double chest.
pub fn pair_double_chest(world: &mut World, pos: BlockPos) -> Option<BlockPos> {
    let blk = world.get_block(pos);
    if !builtin::is_chest_like(blk) {
        return None;
    }
    for dir in [
        Direction::North,
        Direction::South,
        Direction::West,
        Direction::East,
    ] {
        let Some(npos) = pos.checked_offset(dir) else {
            continue;
        };
        if world.get_block(npos) != blk {
            continue;
        }
        let unpaired = matches!(
            world.block_entity(npos),
            Some(BlockEntity::Container {
                double_partner: None,
                ..
            })
        );
        if unpaired {
            if let Some(BlockEntity::Container { double_partner, .. }) = world.block_entity_mut(pos)
            {
                *double_partner = Some(npos);
            }
            if let Some(BlockEntity::Container { double_partner, .. }) =
                world.block_entity_mut(npos)
            {
                *double_partner = Some(pos);
            }
            return Some(npos);
        }
    }
    None
}

/// Unpairs any double-chest partner referencing `pos`.
pub fn unpair_double_chest(world: &mut World, pos: BlockPos) {
    let partner = match world.block_entity(pos) {
        Some(BlockEntity::Container { double_partner, .. }) => *double_partner,
        _ => None,
    };
    if let Some(ppos) = partner {
        if let Some(BlockEntity::Container { double_partner, .. }) = world.block_entity_mut(ppos) {
            if *double_partner == Some(pos) {
                *double_partner = None;
            }
        }
    }
}

/// Packs a shulker box block entity at `pos` into an item stack retaining all
/// 27 slots when the block is broken.
#[must_use]
pub fn pack_shulker_item(world: &World, pos: BlockPos, shulker_key: &str) -> BeItemStack {
    let mut stack = BeItemStack::new(shulker_key, 1);
    if let Some(BlockEntity::Container {
        kind: ContainerKind::ShulkerBox,
        slots,
        custom_name,
        ..
    }) = world.block_entity(pos)
    {
        stack.custom_name.clone_from(custom_name);
        if slots.iter().any(Option::is_some) {
            stack.shulker_contents = Some(slots.clone());
        }
    }
    stack
}

/// Restores a shulker box item stack's preserved contents into `world` at `pos`.
pub fn unpack_shulker_item(world: &mut World, pos: BlockPos, stack: &BeItemStack) {
    let mut be = BlockEntity::new_container(ContainerKind::ShulkerBox);
    if let BlockEntity::Container {
        slots, custom_name, ..
    } = &mut be
    {
        custom_name.clone_from(&stack.custom_name);
        if let Some(saved) = &stack.shulker_contents {
            for (dst, src) in slots.iter_mut().zip(saved.iter()) {
                dst.clone_from(src);
            }
        }
    }
    world.set_block_entity(pos, be);
}

/// Canonical active block-entity ticker invoked once per simulation tick.
/// Iterates over all block entities in deterministic `BTreeMap` `BlockPos` order.
/// Returns the positions whose block states were mutated during this tick.
pub fn tick_all_block_entities(
    world: &mut World,
    registry: &Registry,
    game_tick: u64,
) -> Vec<BlockPos> {
    let positions = world.block_entity_positions();
    let mut changed = Vec::new();
    for pos in positions {
        let Some(be_kind) = world.block_entity(pos).map(std::mem::discriminant) else {
            continue;
        };
        let _ = be_kind;
        match world.block_entity(pos) {
            Some(BlockEntity::Furnace { .. }) => {
                if tick_furnace(world, registry, pos) {
                    changed.push(pos);
                }
            }
            Some(BlockEntity::Container {
                kind: ContainerKind::Hopper,
                ..
            }) => {
                let _ = tick_hopper(world, registry, pos);
            }
            Some(BlockEntity::BrewingStand { .. }) => {
                workstations::tick_brewing_stand(world, pos);
            }
            Some(BlockEntity::Bell { .. }) => {
                if let Some(BlockEntity::Bell { ringing_ticks, .. }) = world.block_entity_mut(pos) {
                    if *ringing_ticks > 0 {
                        *ringing_ticks -= 1;
                    }
                }
            }
            Some(BlockEntity::Jukebox { .. }) => {
                if let Some(BlockEntity::Jukebox {
                    record_key,
                    ticks_playing,
                }) = world.block_entity_mut(pos)
                {
                    if record_key.is_some() {
                        *ticks_playing += 1;
                    }
                }
            }
            Some(BlockEntity::Beehive { .. }) => {
                if workstations::tick_beehive(world, registry, pos) {
                    changed.push(pos);
                }
            }
            Some(BlockEntity::Beacon { .. }) if game_tick.is_multiple_of(80) => {
                let _ = workstations::recompute_beacon(world, pos);
            }
            Some(BlockEntity::Conduit { .. }) if game_tick.is_multiple_of(40) => {
                let _ = workstations::recompute_conduit(world, pos);
            }
            _ => {}
        }
    }
    changed
}
