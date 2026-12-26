#![allow(clippy::too_many_lines)]

//! Wave 5 behavior tests: crops, vertical plants, aquatic flora, eggs, vines, moss,
//! fire engine, campfires, waterlogging, ice/frosted ice melt, cauldrons, dripstone,
//! budding amethyst, sculk spread, copper bulb flip-flop, archaeology brush, and spawner/vault stubs.

use zc_behavior::{fire, plants, world_growth, BehaviorEngine};
use zc_registry::{builtin, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn flat_world() -> (Registry, World) {
    let reg = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    world.insert_chunk(ChunkPos::new(-1, 0), ChunkColumn::new());
    world.insert_chunk(ChunkPos::new(0, -1), ChunkColumn::new());
    for x in 0..16 {
        for z in 0..16 {
            world
                .set_block(BlockPos::new(x, 0, z), builtin::STONE, &reg)
                .unwrap();
        }
    }
    (reg, world)
}

#[test]
fn crops_grow_and_stems_produce_fruit_and_torchflower_pitcher_bloom() {
    let (reg, mut world) = flat_world();
    let mut engine = BehaviorEngine::new();
    let mut always_zero = |_b: u64| 0u64;

    // Carrots, potatoes, beetroots, nether wart, sweet berry bush
    world
        .set_block(BlockPos::new(2, 1, 2), builtin::FARMLAND, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(2, 2, 2), builtin::CARROTS, &reg)
        .unwrap();
    engine.random_tick(
        &mut world,
        &reg,
        BlockPos::new(2, 2, 2),
        0,
        &mut always_zero,
    );
    assert_eq!(
        builtin::crop_props(world.get_block(BlockPos::new(2, 2, 2))),
        Some((1476, 1, 7))
    );

    world
        .set_block(BlockPos::new(3, 1, 2), builtin::SOUL_SAND, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(3, 2, 2), builtin::NETHER_WART, &reg)
        .unwrap();
    engine.random_tick(
        &mut world,
        &reg,
        BlockPos::new(3, 2, 2),
        0,
        &mut always_zero,
    );
    assert_eq!(
        builtin::crop_props(world.get_block(BlockPos::new(3, 2, 2))),
        Some((1430, 1, 3))
    );

    // Torchflower crop age 1 -> torchflower
    world
        .set_block(BlockPos::new(4, 1, 2), builtin::FARMLAND, &reg)
        .unwrap();
    let tf1 = builtin::crop_state(1537, 1).unwrap();
    world.set_block(BlockPos::new(4, 2, 2), tf1, &reg).unwrap();
    engine.random_tick(
        &mut world,
        &reg,
        BlockPos::new(4, 2, 2),
        0,
        &mut always_zero,
    );
    assert_eq!(
        world.get_block(BlockPos::new(4, 2, 2)),
        builtin::TORCHFLOWER
    );

    // Pitcher crop age 3 -> pitcher_plant
    world
        .set_block(BlockPos::new(5, 1, 2), builtin::FARMLAND, &reg)
        .unwrap();
    let pc3 = builtin::crop_state(1538, 3).unwrap();
    world.set_block(BlockPos::new(5, 2, 2), pc3, &reg).unwrap();
    engine.random_tick(
        &mut world,
        &reg,
        BlockPos::new(5, 2, 2),
        0,
        &mut always_zero,
    );
    assert_eq!(
        world.get_block(BlockPos::new(5, 2, 2)),
        builtin::PITCHER_PLANT
    );

    // Melon stem age 7 -> places MELON on adjacent soil and attaches stem
    world
        .set_block(BlockPos::new(8, 1, 8), builtin::FARMLAND, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(8, 1, 9), builtin::DIRT, &reg)
        .unwrap();
    let ms7 = builtin::crop_state(1424, 7).unwrap();
    world.set_block(BlockPos::new(8, 2, 8), ms7, &reg).unwrap();
    engine.random_tick(
        &mut world,
        &reg,
        BlockPos::new(8, 2, 8),
        0,
        &mut always_zero,
    );
    assert_eq!(
        world.get_block(BlockPos::new(8, 2, 8)),
        builtin::ATTACHED_MELON_STEM
    );
    assert_eq!(world.get_block(BlockPos::new(8, 2, 9)), builtin::MELON);
}

#[test]
fn vertical_plants_vines_eggs_frogspawn_mushrooms_and_eyeblossom() {
    let (reg, mut world) = flat_world();
    let mut engine = BehaviorEngine::new();
    let mut always_zero = |_b: u64| 0u64;

    // Sugar cane grows up to 3 tall
    world
        .set_block(BlockPos::new(2, 1, 2), builtin::SAND, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(3, 1, 2), builtin::WATER, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(2, 2, 2), builtin::SUGAR_CANE, &reg)
        .unwrap();
    engine.random_tick(
        &mut world,
        &reg,
        BlockPos::new(2, 2, 2),
        0,
        &mut always_zero,
    );
    assert_eq!(world.get_block(BlockPos::new(2, 3, 2)), builtin::SUGAR_CANE);
    engine.random_tick(
        &mut world,
        &reg,
        BlockPos::new(2, 3, 2),
        0,
        &mut always_zero,
    );
    assert_eq!(world.get_block(BlockPos::new(2, 4, 2)), builtin::SUGAR_CANE);
    // Capped at height 3
    engine.random_tick(
        &mut world,
        &reg,
        BlockPos::new(2, 4, 2),
        0,
        &mut always_zero,
    );
    assert_eq!(world.get_block(BlockPos::new(2, 5, 2)), builtin::AIR);

    // Cactus grows to 3, blooms cactus_flower at 4, and breaks if solid placed beside it
    world
        .set_block(BlockPos::new(6, 1, 2), builtin::SAND, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(6, 2, 2), builtin::CACTUS, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(6, 3, 2), builtin::CACTUS, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(6, 4, 2), builtin::CACTUS, &reg)
        .unwrap();
    engine.random_tick(
        &mut world,
        &reg,
        BlockPos::new(6, 4, 2),
        0,
        &mut always_zero,
    );
    assert_eq!(
        world.get_block(BlockPos::new(6, 5, 2)),
        builtin::CACTUS_FLOWER
    );

    world
        .set_block(BlockPos::new(7, 2, 2), builtin::STONE, &reg)
        .unwrap();
    let out = engine.immediate_neighbor_update(&mut world, &reg, BlockPos::new(7, 2, 2));
    assert_eq!(world.get_block(BlockPos::new(6, 2, 2)), builtin::AIR);
    assert!(out.drops.iter().any(|(_, k)| *k == "zc:cactus"));

    // Kelp grows up in water
    world
        .set_block(BlockPos::new(10, 2, 2), builtin::KELP, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(10, 3, 2), builtin::WATER, &reg)
        .unwrap();
    engine.random_tick(
        &mut world,
        &reg,
        BlockPos::new(10, 2, 2),
        0,
        &mut always_zero,
    );
    assert_eq!(
        world.get_block(BlockPos::new(10, 2, 2)),
        builtin::KELP_PLANT
    );
    assert_eq!(world.get_block(BlockPos::new(10, 3, 2)), builtin::KELP);

    // Cave vines grow down with glow berries on roll 0
    world
        .set_block(BlockPos::new(12, 8, 2), builtin::CAVE_VINES, &reg)
        .unwrap();
    engine.random_tick(
        &mut world,
        &reg,
        BlockPos::new(12, 8, 2),
        0,
        &mut always_zero,
    );
    assert_eq!(
        world.get_block(BlockPos::new(12, 8, 2)),
        builtin::CAVE_VINES_PLANT
    );
    assert_eq!(
        world.get_block(BlockPos::new(12, 7, 2)),
        builtin::CAVE_VINES_LIT
    );

    // Turtle egg hatches 0 -> 1 -> 2 -> air on sand
    world
        .set_block(BlockPos::new(2, 1, 8), builtin::SAND, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(2, 2, 8), builtin::TURTLE_EGG, &reg)
        .unwrap();
    engine.random_tick(
        &mut world,
        &reg,
        BlockPos::new(2, 2, 8),
        0,
        &mut always_zero,
    );
    assert_eq!(
        builtin::turtle_egg_props(world.get_block(BlockPos::new(2, 2, 8))),
        Some((1, 1))
    );
    engine.random_tick(
        &mut world,
        &reg,
        BlockPos::new(2, 2, 8),
        0,
        &mut always_zero,
    );
    assert_eq!(
        builtin::turtle_egg_props(world.get_block(BlockPos::new(2, 2, 8))),
        Some((1, 2))
    );
    engine.random_tick(
        &mut world,
        &reg,
        BlockPos::new(2, 2, 8),
        0,
        &mut always_zero,
    );
    assert_eq!(world.get_block(BlockPos::new(2, 2, 8)), builtin::AIR);

    // Frogspawn hatches over water
    world
        .set_block(BlockPos::new(4, 1, 8), builtin::WATER, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(4, 2, 8), builtin::FROGSPAWN, &reg)
        .unwrap();
    engine.random_tick(
        &mut world,
        &reg,
        BlockPos::new(4, 2, 8),
        0,
        &mut always_zero,
    );
    assert_eq!(world.get_block(BlockPos::new(4, 2, 8)), builtin::AIR);

    // Eyeblossom open/close toggle
    world
        .set_block(BlockPos::new(6, 2, 8), builtin::CLOSED_EYEBLOSSOM, &reg)
        .unwrap();
    assert!(plants::sync_eyeblossom(
        &mut world,
        &reg,
        BlockPos::new(6, 2, 8),
        true
    ));
    assert_eq!(
        world.get_block(BlockPos::new(6, 2, 8)),
        builtin::OPEN_EYEBLOSSOM
    );
    assert!(plants::sync_eyeblossom(
        &mut world,
        &reg,
        BlockPos::new(6, 2, 8),
        false
    ));
    assert_eq!(
        world.get_block(BlockPos::new(6, 2, 8)),
        builtin::CLOSED_EYEBLOSSOM
    );
}

#[test]
fn fire_spread_burn_soul_fire_water_extinguish_and_campfire_cooking() {
    let (reg, mut world) = flat_world();
    let mut engine = BehaviorEngine::new();
    let mut always_zero = |_b: u64| 0u64;

    // Ignite on soul sand -> SOUL_FIRE (emission 10)
    world
        .set_block(BlockPos::new(2, 1, 2), builtin::SOUL_SAND, &reg)
        .unwrap();
    let out = fire::ignite_at(&mut world, &reg, BlockPos::new(2, 2, 2));
    assert_eq!(out.edits.len(), 1);
    assert_eq!(world.get_block(BlockPos::new(2, 2, 2)), builtin::SOUL_FIRE);
    assert_eq!(reg.get(builtin::SOUL_FIRE).unwrap().emission, 10);

    // Fire burns adjacent planks and spreads
    world
        .set_block(BlockPos::new(6, 1, 6), builtin::NETHERRACK, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(7, 2, 6), builtin::OAK_PLANKS, &reg)
        .unwrap();
    let _ = fire::ignite_at(&mut world, &reg, BlockPos::new(6, 2, 6));
    assert_eq!(world.get_block(BlockPos::new(6, 2, 6)), builtin::FIRE);
    engine.random_tick(
        &mut world,
        &reg,
        BlockPos::new(6, 2, 6),
        0,
        &mut always_zero,
    );
    // Fire on netherrack never burns out, and flammable planks burned/ignited
    assert!(builtin::fire_age(world.get_block(BlockPos::new(6, 2, 6))).is_some());
    assert_ne!(world.get_block(BlockPos::new(7, 2, 6)), builtin::OAK_PLANKS);

    // Placing water next to fire extinguishes it immediately
    world
        .set_block(BlockPos::new(6, 2, 5), builtin::WATER, &reg)
        .unwrap();
    let _ = engine.immediate_neighbor_update(&mut world, &reg, BlockPos::new(6, 2, 5));
    assert_eq!(world.get_block(BlockPos::new(6, 2, 6)), builtin::AIR);

    // Campfire cooking stub (up to 4 items, 600 ticks)
    let mut slots = Vec::new();
    for _ in 0..4 {
        assert!(fire::add_campfire_item(&mut slots, "zc:beef"));
    }
    assert!(!fire::add_campfire_item(&mut slots, "zc:beef")); // capped at 4
    assert_eq!(fire::tick_campfire_slots(&mut slots, false, 600).len(), 0); // unlit doesn't cook
    let done = fire::tick_campfire_slots(&mut slots, true, 600);
    assert_eq!(done.len(), 4);
    assert!(done.iter().all(|k| k == "zc:cooked_beef"));
}

#[test]
fn waterlogged_block_flows_water_and_hardens_concrete_powder() {
    let (reg, mut world) = flat_world();
    let mut engine = BehaviorEngine::new();

    let wet_slab = builtin::waterlog_state(builtin::OAK_SLAB_BOTTOM, true).unwrap();
    assert!(builtin::is_waterlogged(wet_slab));
    assert!(builtin::is_water_bearing(wet_slab));
    assert_eq!(
        builtin::drained_state(wet_slab),
        Some(builtin::OAK_SLAB_BOTTOM)
    );

    world
        .set_block(BlockPos::new(5, 1, 5), wet_slab, &reg)
        .unwrap();
    // Waterlogged slab acts as a water source and flows outward without destroying itself
    let out = engine.scheduled_update(&mut world, &reg, BlockPos::new(5, 1, 5), 5);
    assert_eq!(world.get_block(BlockPos::new(5, 1, 5)), wet_slab);
    assert_ne!(out.edits.len(), 0);
    assert_eq!(
        world.get_block(BlockPos::new(6, 1, 5)),
        builtin::WATER_LEVEL_7
    );

    // Concrete powder next to waterlogged fence hardens immediately
    let wet_fence = builtin::waterlog_state(builtin::OAK_FENCE, true).unwrap();
    world
        .set_block(BlockPos::new(10, 1, 10), wet_fence, &reg)
        .unwrap();
    world
        .set_block(
            BlockPos::new(11, 1, 10),
            builtin::WHITE_CONCRETE_POWDER,
            &reg,
        )
        .unwrap();
    let _ = engine.immediate_neighbor_update(&mut world, &reg, BlockPos::new(11, 1, 10));
    assert_eq!(
        world.get_block(BlockPos::new(11, 1, 10)),
        builtin::WHITE_CONCRETE
    );
}

#[test]
fn ice_amethyst_dripstone_sculk_moss_copper_bulb_brush_and_spawner_stubs() {
    let (reg, mut world) = flat_world();
    let mut engine = BehaviorEngine::new();
    let mut always_zero = |_b: u64| 0u64;

    // Frosted ice ages 0..=3 -> WATER
    world
        .set_block(BlockPos::new(2, 2, 2), builtin::FROSTED_ICE, &reg)
        .unwrap();
    for expected_age in 1..=3 {
        engine.random_tick(
            &mut world,
            &reg,
            BlockPos::new(2, 2, 2),
            0,
            &mut always_zero,
        );
        assert_eq!(
            builtin::frosted_ice_age(world.get_block(BlockPos::new(2, 2, 2))),
            Some(expected_age)
        );
    }
    engine.random_tick(
        &mut world,
        &reg,
        BlockPos::new(2, 2, 2),
        0,
        &mut always_zero,
    );
    assert_eq!(world.get_block(BlockPos::new(2, 2, 2)), builtin::WATER);

    // Ice melts near torch (emission 14 >= 12)
    world
        .set_block(BlockPos::new(4, 2, 2), builtin::ICE, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(5, 2, 2), builtin::TORCH, &reg)
        .unwrap();
    engine.random_tick(
        &mut world,
        &reg,
        BlockPos::new(4, 2, 2),
        0,
        &mut always_zero,
    );
    assert_eq!(world.get_block(BlockPos::new(4, 2, 2)), builtin::WATER);

    // Budding amethyst grows small -> medium -> large -> cluster
    world
        .set_block(BlockPos::new(7, 2, 2), builtin::BUDDING_AMETHYST, &reg)
        .unwrap();
    for expected in [
        builtin::SMALL_AMETHYST_BUD,
        builtin::MEDIUM_AMETHYST_BUD,
        builtin::LARGE_AMETHYST_BUD,
        builtin::AMETHYST_CLUSTER,
    ] {
        engine.random_tick(
            &mut world,
            &reg,
            BlockPos::new(7, 2, 2),
            0,
            &mut always_zero,
        );
        assert_eq!(world.get_block(BlockPos::new(7, 3, 2)), expected);
    }

    // Pointed dripstone under water fills cauldron below
    world
        .set_block(BlockPos::new(10, 6, 2), builtin::WATER, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(10, 5, 2), builtin::DRIPSTONE_BLOCK, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(10, 4, 2), builtin::POINTED_DRIPSTONE, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(10, 1, 2), builtin::CAULDRON, &reg)
        .unwrap();
    engine.random_tick(
        &mut world,
        &reg,
        BlockPos::new(10, 4, 2),
        0,
        &mut always_zero,
    );
    assert_eq!(
        builtin::cauldron_props(world.get_block(BlockPos::new(10, 1, 2))),
        Some((1, 1))
    );

    // Sculk spread converts stone -> sculk + places sculk_vein above
    let sculk_out = world_growth::spread_sculk(&mut world, &reg, BlockPos::new(4, 0, 10), 4);
    assert_ne!(sculk_out.edits.len(), 0);
    assert_eq!(world.get_block(BlockPos::new(2, 0, 8)), builtin::SCULK);

    // Copper bulb rising-edge flip-flop: pulse 1 -> lit=true; depower -> lit=true; pulse 2 -> lit=false
    let bulb_pos = BlockPos::new(12, 1, 10);
    let lever_pos = BlockPos::new(13, 1, 10);
    world
        .set_block(bulb_pos, builtin::COPPER_BULB, &reg)
        .unwrap();
    world.set_block(lever_pos, builtin::LEVER_ON, &reg).unwrap();
    let _ = engine.immediate_neighbor_update(&mut world, &reg, lever_pos);
    assert_eq!(
        builtin::copper_bulb_props(world.get_block(bulb_pos)),
        Some((1662, true, true))
    );
    assert_eq!(reg.get(world.get_block(bulb_pos)).unwrap().emission, 15);
    // Depower -> stays lit
    world
        .set_block(lever_pos, builtin::LEVER_OFF, &reg)
        .unwrap();
    let _ = engine.immediate_neighbor_update(&mut world, &reg, lever_pos);
    assert_eq!(
        builtin::copper_bulb_props(world.get_block(bulb_pos)),
        Some((1662, true, false))
    );
    // Pulse again -> toggles off
    world.set_block(lever_pos, builtin::LEVER_ON, &reg).unwrap();
    let _ = engine.immediate_neighbor_update(&mut world, &reg, lever_pos);
    assert_eq!(
        builtin::copper_bulb_props(world.get_block(bulb_pos)),
        Some((1662, false, true))
    );
    assert_eq!(reg.get(world.get_block(bulb_pos)).unwrap().emission, 0);

    // Suspicious sand brush 0 -> 1 -> 2 -> 3 -> SAND + deterministic loot
    let sus_pos = BlockPos::new(8, 1, 12);
    world
        .set_block(sus_pos, builtin::SUSPICIOUS_SAND, &reg)
        .unwrap();
    for expected in 1..=3 {
        let (st, loot) = world_growth::brush_suspicious(&mut world, &reg, sus_pos).unwrap();
        assert_eq!(builtin::suspicious_props(st), Some((1372, expected)));
        assert!(loot.is_none());
    }
    let (final_st, loot) = world_growth::brush_suspicious(&mut world, &reg, sus_pos).unwrap();
    assert_eq!(final_st, builtin::SAND);
    assert!(loot.is_some());

    // Moss bonemeal patch & azalea tree
    world
        .set_block(BlockPos::new(10, 0, 12), builtin::MOSS_BLOCK, &reg)
        .unwrap();
    let moss_out = plants::bonemeal_moss_patch(
        &mut world,
        &reg,
        BlockPos::new(10, 0, 12),
        false,
        &mut always_zero,
    );
    assert_ne!(moss_out.edits.len(), 0);

    // God-lite spawner / trial_spawner / vault stubs
    world
        .set_block(BlockPos::new(2, 1, 14), builtin::SPAWNER, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(3, 1, 14), builtin::TRIAL_SPAWNER, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(4, 1, 14), builtin::VAULT, &reg)
        .unwrap();
    assert_eq!(
        world_growth::tick_spawner_stub(&world, BlockPos::new(2, 1, 14), 100.0, 0),
        Some("zc:zombie")
    );
    assert_eq!(
        world_growth::tick_spawner_stub(&world, BlockPos::new(2, 1, 14), 400.0, 0),
        None
    );
    assert_eq!(
        world_growth::tick_spawner_stub(&world, BlockPos::new(3, 1, 14), 100.0, 0),
        Some("zc:breeze")
    );
    assert_eq!(
        world_growth::unlock_vault_stub(&world, BlockPos::new(4, 1, 14), true),
        Some("zc:heavy_core")
    );
}
