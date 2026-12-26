#![allow(clippy::too_many_lines, clippy::float_cmp, clippy::assert_is_empty)]

//! Wave 3 block-entity behavior and workstation integration tests.

use zc_behavior::block_entities::{
    fuel_burn_ticks, pack_shulker_item, pair_double_chest, smelt_recipe, take_furnace_xp,
    tick_furnace, tick_hopper, trigger_crafter, trigger_dispenser, trigger_dropper,
    unpack_shulker_item, unpair_double_chest, DispenseResult,
};
use zc_behavior::workstations::{
    anvil_combine, anvil_damage_roll, apply_enchantment, beacon_set_effects, bed_try_sleep,
    cartography_operate, count_bookshelves, craft_3x3, enchant_offers, grindstone_use,
    harvest_beehive, jukebox_toggle_disc, lectern_set_book, lectern_set_page, loom_apply_pattern,
    recompute_beacon, recompute_conduit, respawn_anchor_charge, respawn_anchor_consume_charge,
    respawn_anchor_use, ring_bell, sign_edit_line, sign_wax, smithing_upgrade, stonecutter_craft,
    stonecutter_recipes, tick_beehive, tick_brewing_stand, use_composter, AnchorUseResult,
    BedSleepResult,
};
use zc_behavior::{comparator_rear_signal, compute_comparator_output, is_position_powered};
use zc_registry::builtin::{self, ComparatorMode, HorizontalFacing};
use zc_registry::Registry;
use zc_world::{
    BeItemStack, BlockEntity, BlockPos, ChunkColumn, ChunkPos, ContainerKind, FurnaceBeKind, World,
};

fn setup_world() -> (Registry, World) {
    let registry = Registry::builtin();
    let mut world = World::new();
    for cx in -1..=1 {
        for cz in -1..=1 {
            world.insert_chunk(ChunkPos::new(cx, cz), ChunkColumn::new());
        }
    }
    (registry, world)
}

#[test]
fn furnace_blast_furnace_and_smoker_smelting_fuel_xp_and_lit_emission() {
    let (registry, mut world) = setup_world();

    assert_eq!(
        smelt_recipe(FurnaceBeKind::Furnace, "zc:raw_iron"),
        Some(("zc:iron_ingot", 0.7))
    );
    assert_eq!(
        smelt_recipe(FurnaceBeKind::BlastFurnace, "zc:raw_iron"),
        Some(("zc:iron_ingot", 0.7))
    );
    assert_eq!(smelt_recipe(FurnaceBeKind::BlastFurnace, "zc:beef"), None);
    assert_eq!(
        smelt_recipe(FurnaceBeKind::Smoker, "zc:beef"),
        Some(("zc:cooked_beef", 0.35))
    );
    assert_eq!(smelt_recipe(FurnaceBeKind::Smoker, "zc:raw_iron"), None);
    assert_eq!(fuel_burn_ticks("zc:coal"), Some(1600));
    assert_eq!(fuel_burn_ticks("zc:lava_bucket"), Some(20000));

    // Blast furnace smelts raw_iron in 100 ticks and toggles lit state (emission 13).
    let pos = BlockPos::new(4, 10, 4);
    world
        .set_block(pos, builtin::BLAST_FURNACE, &registry)
        .unwrap();
    let mut bf = BlockEntity::new_furnace(FurnaceBeKind::BlastFurnace);
    if let BlockEntity::Furnace { input, fuel, .. } = &mut bf {
        *input = Some(BeItemStack::new("zc:raw_iron", 1));
        *fuel = Some(BeItemStack::new("zc:coal", 1));
    }
    world.set_block_entity(pos, bf);

    // Tick 1: ignites coal and switches to lit state (emission 13).
    assert!(tick_furnace(&mut world, &registry, pos));
    let lit_state = world.get_block(pos);
    assert_eq!(lit_state, builtin::BLAST_FURNACE_LIT);
    assert_eq!(registry.get(lit_state).unwrap().emission, 13);

    // Tick remaining 99 ticks to finish smelting.
    for _ in 0..99 {
        tick_furnace(&mut world, &registry, pos);
    }
    if let Some(BlockEntity::Furnace {
        input,
        output,
        stored_xp,
        ..
    }) = world.block_entity(pos)
    {
        assert!(input.is_none());
        assert_eq!(output.as_ref().unwrap().item_key, "zc:iron_ingot");
        assert_eq!(output.as_ref().unwrap().count, 1);
        assert!((*stored_xp - 0.7).abs() < 1e-4);
    } else {
        panic!("expected furnace BE");
    }
    let xp = take_furnace_xp(&mut world, pos);
    assert!((xp - 0.7).abs() < 1e-4);
    assert_eq!(take_furnace_xp(&mut world, pos), 0.0);
}

#[test]
fn hopper_pull_push_8_tick_cooldown_and_redstone_lock() {
    let (registry, mut world) = setup_world();

    let src = BlockPos::new(4, 12, 4);
    let hop = BlockPos::new(4, 11, 4);
    let dst = BlockPos::new(4, 10, 4);

    world.set_block(src, builtin::CHEST, &registry).unwrap();
    world.set_block(hop, builtin::HOPPER, &registry).unwrap(); // facing down (1)
    world.set_block(dst, builtin::BARREL, &registry).unwrap();

    let mut src_be = BlockEntity::new_container(ContainerKind::Chest);
    src_be.container_insert(BeItemStack::new("zc:cobblestone", 3));
    world.set_block_entity(src, src_be);
    world.set_block_entity(hop, BlockEntity::new_container(ContainerKind::Hopper));
    world.set_block_entity(dst, BlockEntity::new_container(ContainerKind::Barrel));

    // Tick 1: pulls 1 cobblestone from chest above, sets 8-tick cooldown.
    assert!(tick_hopper(&mut world, &registry, hop));
    // Ticks 2..=8: cooldown blocks transfer.
    for _ in 0..8 {
        assert!(!tick_hopper(&mut world, &registry, hop));
    }
    // Tick 9: cooldown reached 0, pushes into barrel below AND pulls next from above.
    assert!(tick_hopper(&mut world, &registry, hop));
    if let Some(BlockEntity::Container { slots, .. }) = world.block_entity(dst) {
        assert_eq!(slots[0].as_ref().unwrap().item_key, "zc:cobblestone");
        assert_eq!(slots[0].as_ref().unwrap().count, 1);
    } else {
        panic!("expected barrel");
    }

    // Place redstone block next to hopper -> locked, no transfer even after 10 ticks.
    world
        .set_block(BlockPos::new(5, 11, 4), builtin::REDSTONE_BLOCK, &registry)
        .unwrap();
    for _ in 0..10 {
        assert!(!tick_hopper(&mut world, &registry, hop));
    }
}

#[test]
fn dispenser_dropper_and_crafter_behaviors() {
    let (registry, mut world) = setup_world();

    // Dispenser facing East (4) with water_bucket places water and returns empty bucket.
    let dpos = BlockPos::new(2, 10, 2);
    let front = BlockPos::new(3, 10, 2);
    world
        .set_block(dpos, builtin::dispenser_state(5), &registry)
        .unwrap();
    let mut dbe = BlockEntity::new_container(ContainerKind::Dispenser);
    dbe.container_insert(BeItemStack::new("zc:water_bucket", 1));
    world.set_block_entity(dpos, dbe);

    let res = trigger_dispenser(&mut world, &registry, dpos, 0);
    assert_eq!(res, DispenseResult::PlacedBlock(front, builtin::WATER));
    assert_eq!(world.get_block(front), builtin::WATER);
    // Trigger again with the returned empty bucket -> scoops water back!
    let res2 = trigger_dispenser(&mut world, &registry, dpos, 0);
    assert_eq!(
        res2,
        DispenseResult::ScoopedFluid(front, "zc:water_bucket".to_string())
    );
    assert_eq!(world.get_block(front), builtin::AIR);

    // Dropper pushes into container ahead.
    let drop_pos = BlockPos::new(6, 10, 2);
    let target_pos = BlockPos::new(7, 10, 2);
    world
        .set_block(drop_pos, builtin::dropper_state(5), &registry)
        .unwrap();
    world
        .set_block(target_pos, builtin::CHEST, &registry)
        .unwrap();
    let mut drop_be = BlockEntity::new_container(ContainerKind::Dropper);
    drop_be.container_insert(BeItemStack::new("zc:apple", 2));
    world.set_block_entity(drop_pos, drop_be);
    world.set_block_entity(target_pos, BlockEntity::new_container(ContainerKind::Chest));

    let dr = trigger_dropper(&mut world, drop_pos, 0);
    assert!(matches!(dr, DispenseResult::Transferred(ref item) if item.item_key == "zc:apple"));

    // Crafter with 1 oak_log crafts 4 oak_planks.
    let cpos = BlockPos::new(10, 10, 2);
    world
        .set_block(cpos, builtin::crafter_state(5), &registry)
        .unwrap();
    let mut cbe = BlockEntity::new_container(ContainerKind::Crafter);
    cbe.container_insert(BeItemStack::new("zc:oak_log", 1));
    world.set_block_entity(cpos, cbe);
    let cr = trigger_crafter(&mut world, cpos);
    assert!(
        matches!(cr, DispenseResult::Crafted(ref item) if item.item_key == "zc:oak_planks" && item.count == 4)
    );
}

#[test]
fn double_chest_trapped_chest_shulker_and_comparator_readouts() {
    let (registry, mut world) = setup_world();

    // Double chest pairing & unpairing
    let c1 = BlockPos::new(2, 10, 6);
    let c2 = BlockPos::new(3, 10, 6);
    world.set_block(c1, builtin::CHEST, &registry).unwrap();
    world.set_block(c2, builtin::CHEST, &registry).unwrap();
    world.set_block_entity(c1, BlockEntity::new_container(ContainerKind::Chest));
    world.set_block_entity(c2, BlockEntity::new_container(ContainerKind::Chest));
    assert_eq!(pair_double_chest(&mut world, c2), Some(c1));
    unpair_double_chest(&mut world, c1);
    if let Some(BlockEntity::Container { double_partner, .. }) = world.block_entity(c2) {
        assert!(double_partner.is_none());
    }

    // Trapped chest emits weak power based on open_count
    let tc = BlockPos::new(6, 10, 6);
    world
        .set_block(tc, builtin::TRAPPED_CHEST, &registry)
        .unwrap();
    let mut tbe = BlockEntity::new_container(ContainerKind::TrappedChest);
    if let BlockEntity::Container { open_count, .. } = &mut tbe {
        *open_count = 3;
    }
    world.set_block_entity(tc, tbe);
    assert!(is_position_powered(
        &world,
        &registry,
        BlockPos::new(7, 10, 6)
    ));

    // Shulker box pack & unpack preserves contents
    let sh1 = BlockPos::new(10, 10, 6);
    let sh2 = BlockPos::new(11, 10, 6);
    world
        .set_block(sh1, builtin::SHULKER_BOX, &registry)
        .unwrap();
    let mut sbe = BlockEntity::new_container(ContainerKind::ShulkerBox);
    sbe.container_insert(BeItemStack::new("zc:gold_ingot", 16));
    world.set_block_entity(sh1, sbe);
    let packed = pack_shulker_item(&world, sh1, "zc:shulker_box");
    world
        .set_block(sh2, builtin::SHULKER_BOX, &registry)
        .unwrap();
    unpack_shulker_item(&mut world, sh2, &packed);
    if let Some(BlockEntity::Container { slots, .. }) = world.block_entity(sh2) {
        assert_eq!(slots[0].as_ref().unwrap().item_key, "zc:gold_ingot");
        assert_eq!(slots[0].as_ref().unwrap().count, 16);
    } else {
        panic!("expected unpacked shulker box");
    }

    // Comparator reading composter level 5 directly
    let comp_blk = BlockPos::new(2, 10, 10);
    let cmp_pos = BlockPos::new(3, 10, 10);
    world
        .set_block(comp_blk, builtin::composter_state(5), &registry)
        .unwrap();
    world
        .set_block(
            cmp_pos,
            builtin::comparator_state(HorizontalFacing::East, ComparatorMode::Compare, 0),
            &registry,
        )
        .unwrap();
    assert_eq!(
        comparator_rear_signal(&world, &registry, cmp_pos, HorizontalFacing::East),
        5
    );
    assert_eq!(
        compute_comparator_output(
            &world,
            &registry,
            cmp_pos,
            HorizontalFacing::East,
            ComparatorMode::Compare
        ),
        5
    );
}

#[test]
fn workstations_enchanting_anvil_grindstone_stonecutter_loom_cartography_smithing_brewing() {
    let (registry, mut world) = setup_world();

    // Crafting table 3x3: furnace recipe (8 cobblestone ring)
    let mut grid = [None; 9];
    for i in [0, 1, 2, 3, 5, 6, 7, 8] {
        grid[i] = Some("zc:cobblestone");
    }
    assert_eq!(craft_3x3(&grid), Some(("zc:furnace".to_string(), 1)));

    // Enchanting table: bookshelves & offers
    let epos = BlockPos::new(5, 10, 5);
    world
        .set_block(epos, builtin::ENCHANTING_TABLE, &registry)
        .unwrap();
    for x in 3..=7 {
        world
            .set_block(BlockPos::new(x, 10, 3), builtin::BOOKSHELF, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(x, 11, 3), builtin::BOOKSHELF, &registry)
            .unwrap();
    }
    let shelves = count_bookshelves(&world, epos);
    assert_eq!(shelves, 10);
    let offers = enchant_offers(shelves, 12345);
    assert!(offers[2] >= offers[1] && offers[1] >= offers[0] && offers[2] > 0);
    let pick = BeItemStack::tool("zc:diamond_pickaxe", 1561, 0);
    let (enchanted, level_cost) = apply_enchantment(&pick, 2, shelves, 30, 12345).unwrap();
    assert_eq!(level_cost, 3);
    assert!(!enchanted.enchantments.is_empty());

    // Anvil: combine + rename + 12% damage roll
    let mut left = BeItemStack::tool("zc:iron_sword", 250, 100);
    let right = BeItemStack::tool("zc:iron_sword", 250, 150);
    let (combined, cost) = anvil_combine(&left, Some(&right), Some("Hero Blade")).unwrap();
    assert_eq!(combined.custom_name.as_deref(), Some("Hero Blade"));
    assert!(combined.damage < 100);
    assert!(cost >= 1);
    left.enchantments.push(("sharpness".to_string(), 2));

    let apos = BlockPos::new(1, 10, 1);
    world.set_block(apos, builtin::ANVIL, &registry).unwrap();
    let damaged = anvil_damage_roll(&mut world, &registry, apos, 0); // 0 % 100 < 12 -> damages
    assert_eq!(damaged, builtin::CHIPPED_ANVIL);

    // Grindstone: strips enchantments & returns XP
    let (dis, xp) = grindstone_use(Some(&left), None).unwrap();
    assert!(dis.enchantments.is_empty());
    assert!(xp > 0);

    // Stonecutter
    assert!(!stonecutter_recipes("zc:stone").is_empty());
    let sc = stonecutter_craft("zc:stone", 0).unwrap();
    assert!(sc.count >= 1);

    // Loom
    let mut banner = BlockEntity::Banner {
        base_color: 0,
        patterns: Vec::new(),
    };
    assert!(loom_apply_pattern(&mut banner, "stripe_bottom", 14));

    // Cartography
    let map = BeItemStack::new("zc:filled_map", 1);
    let locked = cartography_operate(&map, "zc:glass_pane").unwrap();
    assert_eq!(locked.custom_name.as_deref(), Some("Locked Map"));

    // Smithing: netherite upgrade
    let dsword = BeItemStack::tool("zc:diamond_sword", 1561, 10);
    let nsword = smithing_upgrade(
        "zc:netherite_upgrade_smithing_template",
        &dsword,
        "zc:netherite_ingot",
    )
    .unwrap();
    assert_eq!(nsword.item_key, "zc:netherite_sword");

    // Brewing stand: 400-tick cycle
    let bpos = BlockPos::new(9, 10, 9);
    world
        .set_block(bpos, builtin::BREWING_STAND, &registry)
        .unwrap();
    let mut bbe = BlockEntity::new_brewing_stand();
    if let BlockEntity::BrewingStand {
        bottles,
        ingredient,
        blaze_powder,
        ..
    } = &mut bbe
    {
        bottles[0] = Some(BeItemStack::new("zc:water_bottle", 1));
        *ingredient = Some(BeItemStack::new("zc:nether_wart", 1));
        *blaze_powder = Some(BeItemStack::new("zc:blaze_powder", 1));
    }
    world.set_block_entity(bpos, bbe);
    for _ in 0..401 {
        tick_brewing_stand(&mut world, bpos);
    }
    if let Some(BlockEntity::BrewingStand { bottles, fuel, .. }) = world.block_entity(bpos) {
        assert_eq!(bottles[0].as_ref().unwrap().item_key, "zc:awkward_potion");
        assert_eq!(*fuel, 19);
    } else {
        panic!("expected brewing stand");
    }
}

#[test]
fn composter_beehive_lectern_jukebox_bell_signs_beds_anchor_beacon_conduit() {
    let (registry, mut world) = setup_world();

    // Composter
    let cpos = BlockPos::new(1, 10, 1);
    world
        .set_block(cpos, builtin::COMPOSTER, &registry)
        .unwrap();
    for _ in 0..7 {
        use_composter(&mut world, &registry, cpos, Some("zc:cake"), 0);
    }
    assert_eq!(builtin::composter_level(world.get_block(cpos)), Some(8));
    let drop = use_composter(&mut world, &registry, cpos, None, 0).unwrap();
    assert_eq!(drop.item_key, "zc:bone_meal");
    assert_eq!(builtin::composter_level(world.get_block(cpos)), Some(0));

    // Beehive: 600 ticks per honey level -> 3000 ticks to level 5, then shears harvest
    let hpos = BlockPos::new(2, 10, 1);
    world.set_block(hpos, builtin::BEEHIVE, &registry).unwrap();
    world.set_block_entity(
        hpos,
        BlockEntity::Beehive {
            bee_count: 2,
            honey_level: 0,
            flower_ticks: 0,
        },
    );
    for _ in 0..3000 {
        tick_beehive(&mut world, &registry, hpos);
    }
    assert_eq!(
        builtin::beehive_props(world.get_block(hpos)),
        Some((false, 5))
    );
    let comb = harvest_beehive(&mut world, &registry, hpos, true).unwrap();
    assert_eq!(comb.item_key, "zc:honeycomb");
    assert_eq!(comb.count, 3);
    assert_eq!(
        builtin::beehive_props(world.get_block(hpos)),
        Some((false, 0))
    );

    // Lectern, Jukebox, Bell
    let lpos = BlockPos::new(3, 10, 1);
    world.set_block(lpos, builtin::LECTERN, &registry).unwrap();
    world.set_block_entity(
        lpos,
        BlockEntity::Lectern {
            book_title: None,
            pages: Vec::new(),
            current_page: 0,
        },
    );
    assert!(lectern_set_book(
        &mut world,
        lpos,
        "Manual",
        vec!["P1".into(), "P2".into(), "P3".into()]
    ));
    assert!(lectern_set_page(&mut world, lpos, 2));
    assert_eq!(world.block_entity(lpos).unwrap().comparator_signal(), 15);

    let jpos = BlockPos::new(4, 10, 1);
    world.set_block(jpos, builtin::JUKEBOX, &registry).unwrap();
    world.set_block_entity(
        jpos,
        BlockEntity::Jukebox {
            record_key: None,
            ticks_playing: 0,
        },
    );
    assert_eq!(
        jukebox_toggle_disc(&mut world, jpos, Some("zc:music_disc_cat")),
        None
    );
    assert_eq!(world.block_entity(jpos).unwrap().comparator_signal(), 2);
    assert_eq!(
        jukebox_toggle_disc(&mut world, jpos, None).as_deref(),
        Some("zc:music_disc_cat")
    );

    let bpos = BlockPos::new(5, 10, 1);
    world.set_block(bpos, builtin::BELL, &registry).unwrap();
    world.set_block_entity(
        bpos,
        BlockEntity::Bell {
            ringing_ticks: 0,
            ring_direction: 0,
        },
    );
    assert!(ring_bell(&mut world, bpos, 2));

    // Sign edit + wax lock
    let spos = BlockPos::new(6, 10, 1);
    world.set_block(spos, builtin::OAK_SIGN, &registry).unwrap();
    world.set_block_entity(spos, BlockEntity::new_sign());
    assert!(sign_edit_line(&mut world, spos, false, 0, "Hello"));
    assert!(sign_wax(&mut world, spos));
    assert!(!sign_edit_line(&mut world, spos, false, 0, "Blocked"));

    // Bed sleep/respawn
    let bed_pos = BlockPos::new(7, 10, 1);
    world
        .set_block(bed_pos, builtin::RED_BED, &registry)
        .unwrap();
    assert_eq!(
        bed_try_sleep(&world, bed_pos, 15_000, true),
        Some(BedSleepResult::SleptAndSetRespawn(bed_pos))
    );

    // Respawn anchor charges 0..=4 + emission + consume
    let rpos = BlockPos::new(8, 10, 1);
    world
        .set_block(rpos, builtin::RESPAWN_ANCHOR, &registry)
        .unwrap();
    for expected in 1..=4u8 {
        assert_eq!(
            respawn_anchor_charge(&mut world, &registry, rpos),
            Some(expected)
        );
    }
    assert_eq!(respawn_anchor_charge(&mut world, &registry, rpos), None);
    assert_eq!(registry.get(world.get_block(rpos)).unwrap().emission, 15);
    assert_eq!(
        respawn_anchor_use(&mut world, &registry, rpos, true),
        AnchorUseResult::SetRespawn(rpos, 4)
    );
    assert!(respawn_anchor_consume_charge(&mut world, &registry, rpos));
    assert_eq!(
        builtin::respawn_anchor_charges(world.get_block(rpos)),
        Some(3)
    );

    // Beacon 1-tier pyramid (3x3 iron blocks below)
    let bkpos = BlockPos::new(0, 12, 0);
    world.set_block(bkpos, builtin::BEACON, &registry).unwrap();
    world.set_block_entity(
        bkpos,
        BlockEntity::Beacon {
            level: 0,
            primary_effect: None,
            secondary_effect: None,
        },
    );
    for dx in -1..=1 {
        for dz in -1..=1 {
            world
                .set_block(BlockPos::new(dx, 11, dz), builtin::IRON_BLOCK, &registry)
                .unwrap();
        }
    }
    assert_eq!(recompute_beacon(&mut world, bkpos), 1);
    assert!(beacon_set_effects(&mut world, bkpos, Some("speed"), None));

    // Conduit frame (16 prismarine ring + water around conduit)
    let cdpos = BlockPos::new(0, 20, 0);
    world.set_block(cdpos, builtin::CONDUIT, &registry).unwrap();
    world.set_block_entity(
        cdpos,
        BlockEntity::Conduit {
            active: false,
            frame_blocks: 0,
            range: 0,
        },
    );
    for dx in -1..=1 {
        for dy in -1..=1 {
            for dz in -1..=1 {
                if dx != 0 || dy != 0 || dz != 0 {
                    world
                        .set_block(
                            BlockPos::new(cdpos.x + dx, cdpos.y + dy, cdpos.z + dz),
                            builtin::WATER,
                            &registry,
                        )
                        .unwrap();
                }
            }
        }
    }
    // 5x5 horizontal ring in XZ plane at y = cdpos.y (16 blocks)
    for d in -2..=2 {
        world
            .set_block(
                BlockPos::new(cdpos.x + d, cdpos.y, cdpos.z - 2),
                builtin::PRISMARINE,
                &registry,
            )
            .unwrap();
        world
            .set_block(
                BlockPos::new(cdpos.x + d, cdpos.y, cdpos.z + 2),
                builtin::PRISMARINE,
                &registry,
            )
            .unwrap();
    }
    for d in -1..=1 {
        world
            .set_block(
                BlockPos::new(cdpos.x - 2, cdpos.y, cdpos.z + d),
                builtin::PRISMARINE,
                &registry,
            )
            .unwrap();
        world
            .set_block(
                BlockPos::new(cdpos.x + 2, cdpos.y, cdpos.z + d),
                builtin::PRISMARINE,
                &registry,
            )
            .unwrap();
    }
    let (active, count, range) = recompute_conduit(&mut world, cdpos);
    assert!(active);
    assert_eq!(count, 16);
    assert_eq!(range, 32);
}
