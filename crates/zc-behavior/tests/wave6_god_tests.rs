//! Wave 6 integration tests: sculk vibration bus, portals & dragon egg,
//! spawner/trial/vault state machines, command chains, structure/jigsaw/test
//! stubs, creaking heart, dried ghast & sniffer egg, moving piston, infested
//! stone, and heavy core waterlogging.

use zc_behavior::god_systems::{
    evaluate_command_block_chain, infested_stone_on_break, is_creaking_heart_aligned,
    jigsaw_attachment_pos, run_test_instance_stub, sniffer_egg_hatch_speed, step_moving_piston,
    structure_capture_region, structure_paste_region, tick_dried_ghast, tick_spawner,
    tick_trial_spawner, try_unlock_vault, update_creaking_heart, CommandBlockMeta,
    InfestedBreakResult, JigsawMeta, MovingPistonState, SpawnerState, TestBlockMode,
    TrialSpawnerPhase, TrialSpawnerState, VaultState,
};
use zc_behavior::portals::{
    end_gateway_destination, end_portal_destination, nether_portal_destination,
    teleport_dragon_egg, try_activate_end_portal, try_light_nether_portal, DimensionId,
};
use zc_behavior::sculk::{
    dispatch_vibration, wool_occludes, VibrationEvent, VibrationKind, SCULK_ACTIVE_TICKS,
    SCULK_COOLDOWN_TICKS,
};
use zc_behavior::{BehaviorEngine, BehaviorOutcome};
use zc_registry::{builtin, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, Direction, World};

fn flat_world() -> (World, Registry) {
    let reg = Registry::builtin();
    let mut world = World::new();
    for cx in -1..=1 {
        for cz in -1..=1 {
            world.insert_chunk(ChunkPos::new(cx, cz), ChunkColumn::new());
        }
    }
    for x in -12..=20 {
        for z in -12..=20 {
            world
                .set_block(BlockPos::new(x, 0, z), builtin::STONE, &reg)
                .unwrap();
        }
    }
    (world, reg)
}

#[test]
#[allow(clippy::too_many_lines)]
fn sculk_vibration_bus_wool_occlusion_calibrated_filter_shrieker_and_catalyst() {
    let (mut world, reg) = flat_world();
    let mut engine = BehaviorEngine::new();

    // Frequency table spot-checks
    assert_eq!(VibrationKind::Step.frequency(), 1);
    assert_eq!(VibrationKind::BlockDestroy.frequency(), 12);
    assert_eq!(VibrationKind::BlockPlace.frequency(), 13);
    assert_eq!(VibrationKind::EntityDie.frequency(), 15);

    // Place a normal sensor at (4,1,4) and an occluded sensor at (10,1,4) behind wool at (7,1,4)
    let sensor_open = BlockPos::new(4, 1, 4);
    let sensor_blocked = BlockPos::new(10, 1, 4);
    let wool_pos = BlockPos::new(7, 1, 4);
    world
        .set_block(sensor_open, builtin::SCULK_SENSOR, &reg)
        .unwrap();
    world
        .set_block(sensor_blocked, builtin::SCULK_SENSOR, &reg)
        .unwrap();
    world
        .set_block(wool_pos, builtin::WHITE_WOOL, &reg)
        .unwrap();

    // Place calibrated sensor at (4,1,8) with adjacent redstone wire power = 13 (BlockPlace)
    let cal_sensor = BlockPos::new(4, 1, 8);
    world
        .set_block(cal_sensor, builtin::CALIBRATED_SCULK_SENSOR, &reg)
        .unwrap();
    let wire_pos = BlockPos::new(4, 1, 9);
    world
        .set_block(wire_pos, builtin::redstone_wire_state(14).unwrap(), &reg)
        .unwrap();

    let origin = BlockPos::new(5, 1, 4);
    assert!(wool_occludes(&world, &reg, origin, sensor_blocked));
    assert!(!wool_occludes(&world, &reg, origin, sensor_open));

    // Dispatch Step (freq 1): normal sensor activates, occluded stays inactive, calibrated (filter 13) ignores freq 1
    let mut warning_level = 0u8;
    let rep1 = dispatch_vibration(
        &mut world,
        &reg,
        VibrationEvent {
            origin,
            kind: VibrationKind::Step,
            from_player: true,
            xp_charge: 0,
        },
        &mut warning_level,
    );
    assert_eq!(rep1.activated_sensors, vec![(sensor_open, 13)]);
    assert_eq!(world.get_block(sensor_open), builtin::SCULK_SENSOR_ACTIVE);
    assert_eq!(world.get_block(sensor_blocked), builtin::SCULK_SENSOR);
    assert_eq!(
        world.get_block(cal_sensor),
        builtin::CALIBRATED_SCULK_SENSOR
    );
    assert!(rep1
        .outcome
        .schedule
        .iter()
        .any(|s| s.pos == sensor_open && s.delay_ticks == SCULK_ACTIVE_TICKS));

    // Scheduled transitions: Active -> Cooldown -> Inactive
    let step1 = engine.scheduled_update(&mut world, &reg, sensor_open, 100);
    assert_eq!(world.get_block(sensor_open), builtin::SCULK_SENSOR_COOLDOWN);
    assert!(step1
        .schedule
        .iter()
        .any(|s| s.pos == sensor_open && s.delay_ticks == SCULK_COOLDOWN_TICKS));
    let _step2 = engine.scheduled_update(&mut world, &reg, sensor_open, 110);
    assert_eq!(world.get_block(sensor_open), builtin::SCULK_SENSOR);

    // Now dispatch BlockPlace (freq 13): calibrated sensor activates!
    let rep2 = dispatch_vibration(
        &mut world,
        &reg,
        VibrationEvent {
            origin: BlockPos::new(4, 1, 6),
            kind: VibrationKind::BlockPlace,
            from_player: true,
            xp_charge: 0,
        },
        &mut warning_level,
    );
    assert!(rep2.activated_sensors.contains(&(cal_sensor, 13)));
    assert_eq!(
        world.get_block(cal_sensor),
        builtin::CALIBRATED_SCULK_SENSOR_ACTIVE
    );

    // Shrieker warning level 0 -> 1 -> 2 -> 3 -> 4 (warden_summon_requested)
    let shrieker_pos = BlockPos::new(0, 1, 0);
    let relay_sensor = BlockPos::new(2, 1, 0);
    world
        .set_block(shrieker_pos, builtin::SCULK_SHRIEKER_CAN_SUMMON, &reg)
        .unwrap();
    world
        .set_block(relay_sensor, builtin::SCULK_SENSOR, &reg)
        .unwrap();
    let mut wl = 0u8;
    for expected in 1..=4u8 {
        let rep = dispatch_vibration(
            &mut world,
            &reg,
            VibrationEvent {
                origin: BlockPos::new(1, 1, 0),
                kind: VibrationKind::Step,
                from_player: true,
                xp_charge: 0,
            },
            &mut wl,
        );
        assert_eq!(wl, expected);
        assert!(rep.triggered_shriekers.contains(&shrieker_pos));
        assert_eq!(rep.warden_summon_requested, expected >= 4);
        // Reset shrieker and relay sensor via scheduled updates
        let _ = engine.scheduled_update(&mut world, &reg, shrieker_pos, 200 + u64::from(expected));
        let _ = engine.scheduled_update(&mut world, &reg, relay_sensor, 200 + u64::from(expected));
        let _ = engine.scheduled_update(&mut world, &reg, relay_sensor, 210 + u64::from(expected));
        assert_eq!(
            world.get_block(shrieker_pos),
            builtin::SCULK_SHRIEKER_CAN_SUMMON
        );
    }

    // Sculk catalyst spreads sculk on EntityDie
    let cat_pos = BlockPos::new(-4, 1, -4);
    world
        .set_block(cat_pos, builtin::SCULK_CATALYST, &reg)
        .unwrap();
    let rep_die = dispatch_vibration(
        &mut world,
        &reg,
        VibrationEvent {
            origin: BlockPos::new(-3, 1, -4),
            kind: VibrationKind::EntityDie,
            from_player: false,
            xp_charge: 5,
        },
        &mut wl,
    );
    assert!(rep_die.triggered_catalysts.contains(&cat_pos));
    assert_ne!(rep_die.outcome.edits.len(), 0);
}

#[test]
#[allow(clippy::too_many_lines)]
fn portals_nether_end_gateway_and_dragon_egg() {
    let (mut world, reg) = flat_world();
    let mut engine = BehaviorEngine::new();

    // 8:1 Nether portal destination math
    let to_nether = nether_portal_destination(DimensionId::Overworld, BlockPos::new(80, 64, -16));
    assert_eq!(to_nether.dimension, DimensionId::Nether);
    assert_eq!(to_nether.target_pos, BlockPos::new(10, 64, -2));
    let to_overworld = nether_portal_destination(DimensionId::Nether, BlockPos::new(10, 64, -2));
    assert_eq!(to_overworld.dimension, DimensionId::Overworld);
    assert_eq!(to_overworld.target_pos, BlockPos::new(80, 64, -16));

    // End portal & gateway destinations
    let to_end = end_portal_destination(DimensionId::Overworld);
    assert_eq!(to_end.dimension, DimensionId::End);
    let back_ow = end_portal_destination(DimensionId::End);
    assert_eq!(back_ow.dimension, DimensionId::Overworld);
    let gw_out = end_gateway_destination(BlockPos::new(10, 75, 0));
    assert_eq!(gw_out.target_pos.x, 1024);
    let gw_in = end_gateway_destination(BlockPos::new(1024, 75, 0));
    assert_eq!(gw_in.target_pos.x, 0);

    // Build a 2x3 X-axis Nether portal frame (corners omitted like vanilla!)
    for x in 2..=3 {
        world
            .set_block(BlockPos::new(x, 1, 2), builtin::OBSIDIAN, &reg)
            .unwrap();
        world
            .set_block(BlockPos::new(x, 5, 2), builtin::OBSIDIAN, &reg)
            .unwrap();
    }
    for y in 2..=4 {
        world
            .set_block(BlockPos::new(1, y, 2), builtin::OBSIDIAN, &reg)
            .unwrap();
        world
            .set_block(BlockPos::new(4, y, 2), builtin::OBSIDIAN, &reg)
            .unwrap();
    }
    let lit = try_light_nether_portal(&mut world, &reg, BlockPos::new(2, 2, 2));
    assert_eq!(lit.edits.len(), 6);
    for x in 2..=3 {
        for y in 2..=4 {
            assert_eq!(
                world.get_block(BlockPos::new(x, y, 2)),
                builtin::NETHER_PORTAL
            );
        }
    }

    // Break one obsidian frame block -> immediate neighbor update shatters portal
    world
        .set_block(BlockPos::new(1, 3, 2), builtin::AIR, &reg)
        .unwrap();
    let shatter = engine.immediate_neighbor_update(&mut world, &reg, BlockPos::new(2, 3, 2));
    assert_ne!(shatter.edits.len(), 0);
    assert_eq!(world.get_block(BlockPos::new(2, 3, 2)), builtin::AIR);

    // Build a 2x3 Z-axis Nether portal frame at x = 8, z in 2..=3, y in 2..=4
    for z in 2..=3 {
        world
            .set_block(BlockPos::new(8, 1, z), builtin::OBSIDIAN, &reg)
            .unwrap();
        world
            .set_block(BlockPos::new(8, 5, z), builtin::OBSIDIAN, &reg)
            .unwrap();
    }
    for y in 2..=4 {
        world
            .set_block(BlockPos::new(8, y, 1), builtin::OBSIDIAN, &reg)
            .unwrap();
        world
            .set_block(BlockPos::new(8, y, 4), builtin::OBSIDIAN, &reg)
            .unwrap();
    }
    let lit_z = try_light_nether_portal(&mut world, &reg, BlockPos::new(8, 2, 2));
    assert_eq!(lit_z.edits.len(), 6);
    assert_eq!(
        world.get_block(BlockPos::new(8, 2, 2)),
        builtin::NETHER_PORTAL_Z
    );

    // End portal 12-eye activation -> 3x3 END_PORTAL centered at (0, 2, 10)
    let cx = 0;
    let cy = 2;
    let cz = 10;
    let ring = [
        (cx - 1, cz - 2),
        (cx, cz - 2),
        (cx + 1, cz - 2),
        (cx - 1, cz + 2),
        (cx, cz + 2),
        (cx + 1, cz + 2),
        (cx - 2, cz - 1),
        (cx - 2, cz),
        (cx - 2, cz + 1),
        (cx + 2, cz - 1),
        (cx + 2, cz),
        (cx + 2, cz + 1),
    ];
    for &(fx, fz) in &ring {
        world
            .set_block(
                BlockPos::new(fx, cy, fz),
                builtin::END_PORTAL_FRAME_EYE,
                &reg,
            )
            .unwrap();
    }
    let ep = try_activate_end_portal(&mut world, &reg, BlockPos::new(cx - 1, cy, cz - 2));
    assert_eq!(ep.edits.len(), 9);
    for dx in -1..=1 {
        for dz in -1..=1 {
            assert_eq!(
                world.get_block(BlockPos::new(cx + dx, cy, cz + dz)),
                builtin::END_PORTAL
            );
        }
    }

    // Dragon egg teleport
    let egg_pos = BlockPos::new(5, 1, 12);
    world.set_block(egg_pos, builtin::DRAGON_EGG, &reg).unwrap();
    let mut seed = 12345u64;
    let mut next_u64 = |bound: u64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) % bound.max(1)
    };
    let dest = teleport_dragon_egg(&mut world, &reg, egg_pos, &mut next_u64).unwrap();
    assert_ne!(dest, egg_pos);
    assert_eq!(world.get_block(egg_pos), builtin::AIR);
    assert_eq!(world.get_block(dest), builtin::DRAGON_EGG);
}

#[test]
#[allow(clippy::too_many_lines)]
fn spawner_trial_spawner_vault_command_chain_structure_jigsaw_test_and_misc_god_blocks() {
    let (mut world, reg) = flat_world();

    // 1. Spawner timer & nearby cap
    let sp_pos = BlockPos::new(0, 1, 4);
    world.set_block(sp_pos, builtin::SPAWNER, &reg).unwrap();
    let mut sp = SpawnerState {
        delay_ticks: 1,
        ..Default::default()
    };
    let mut rng = |b: u64| 1 % b.max(1);
    assert_eq!(
        tick_spawner(&world, sp_pos, &mut sp, 300.0, 0, &mut rng).len(),
        0
    ); // > 16 blocks
    assert_eq!(
        tick_spawner(&world, sp_pos, &mut sp, 25.0, 0, &mut rng).len(),
        0
    ); // delay 1 -> 0
    let spawned = tick_spawner(&world, sp_pos, &mut sp, 25.0, 0, &mut rng);
    assert_eq!(spawned.len(), 4); // delay == 0 -> spawns 4
    sp.delay_ticks = 0;
    assert_eq!(
        tick_spawner(&world, sp_pos, &mut sp, 25.0, 6, &mut rng).len(),
        0
    ); // at max_nearby cap

    // 2. Trial spawner full cycle + ominous key
    let ts_pos = BlockPos::new(2, 1, 2);
    world
        .set_block(ts_pos, builtin::TRIAL_SPAWNER, &reg)
        .unwrap();
    let mut ts = TrialSpawnerState {
        ominous: true,
        ..Default::default()
    };
    let mut out = BehaviorOutcome::default();
    let r1 = tick_trial_spawner(&mut world, &reg, ts_pos, &mut ts, true, 0, &mut out);
    assert_eq!(ts.phase, TrialSpawnerPhase::Active);
    assert_eq!(r1, None);
    assert_eq!(
        world.get_block(ts_pos),
        builtin::TRIAL_SPAWNER_OMINOUS_ACTIVE
    );

    // Defeat all mobs -> Ejecting
    let rem = ts.mobs_remaining;
    let r2 = tick_trial_spawner(&mut world, &reg, ts_pos, &mut ts, true, rem, &mut out);
    assert_eq!(ts.phase, TrialSpawnerPhase::Ejecting);
    assert_eq!(r2, None);

    // Next tick transitions Ejecting -> Cooldown and ejects ominous key
    let r3 = tick_trial_spawner(&mut world, &reg, ts_pos, &mut ts, true, 0, &mut out);
    assert_eq!(ts.phase, TrialSpawnerPhase::Cooldown);
    assert_eq!(r3, Some("zc:ominous_trial_key"));
    ts.cooldown_ticks = 1;
    let _ = tick_trial_spawner(&mut world, &reg, ts_pos, &mut ts, false, 0, &mut out);
    assert_eq!(ts.phase, TrialSpawnerPhase::Inactive);
    assert_eq!(world.get_block(ts_pos), builtin::TRIAL_SPAWNER);

    // 3. Vault single-claim per player + ominous heavy_core
    let v_pos = BlockPos::new(4, 1, 2);
    world
        .set_block(v_pos, builtin::VAULT_OMINOUS_ACTIVE, &reg)
        .unwrap();
    let mut vs = VaultState {
        ominous: true,
        ..Default::default()
    };
    let mut vout = BehaviorOutcome::default();
    assert_eq!(
        try_unlock_vault(&mut world, &reg, v_pos, &mut vs, "alice", false, &mut vout),
        None
    );
    assert_eq!(
        try_unlock_vault(&mut world, &reg, v_pos, &mut vs, "alice", true, &mut vout),
        Some("zc:heavy_core")
    );
    assert_eq!(
        try_unlock_vault(&mut world, &reg, v_pos, &mut vs, "alice", true, &mut vout),
        None
    );
    assert_eq!(
        try_unlock_vault(&mut world, &reg, v_pos, &mut vs, "bob", true, &mut vout),
        Some("zc:heavy_core")
    );

    // 4. Command block conditional + always_active chain evaluator
    let cb0 = BlockPos::new(0, 2, 0);
    let cb1 = BlockPos::new(1, 2, 0);
    let cb2 = BlockPos::new(2, 2, 0);
    let east = u8::try_from(Direction::East.index()).unwrap();
    let cb_impulse = builtin::command_block_state(0, true, east).unwrap();
    let cb_chain = builtin::command_block_state(1, false, east).unwrap();
    world.set_block(cb0, cb_impulse, &reg).unwrap();
    world.set_block(cb1, cb_chain, &reg).unwrap();
    world.set_block(cb2, cb_chain, &reg).unwrap();

    let meta_cond = |p: BlockPos| {
        if p == cb1 {
            CommandBlockMeta {
                conditional: true,
                always_active: true,
            }
        } else {
            CommandBlockMeta {
                conditional: false,
                always_active: true,
            }
        }
    };
    let ran_ok = evaluate_command_block_chain(&world, &reg, cb0, true, meta_cond, |_| true);
    assert_eq!(ran_ok, vec![cb1, cb2]);
    let ran_fail = evaluate_command_block_chain(&world, &reg, cb0, false, meta_cond, |_| true);
    assert_eq!(ran_fail, vec![cb2]); // cb1 skipped because conditional & prev_succeeded == false

    // 5. Structure capture & paste preserving STRUCTURE_VOID
    let s_min = BlockPos::new(6, 1, 6);
    world.set_block(s_min, builtin::GOLD_BLOCK, &reg).unwrap();
    world
        .set_block(BlockPos::new(7, 1, 6), builtin::STRUCTURE_VOID, &reg)
        .unwrap();
    let cells = structure_capture_region(&world, s_min, (2, 1, 1));
    let dest_origin = BlockPos::new(6, 1, 8);
    world
        .set_block(BlockPos::new(7, 1, 8), builtin::DIAMOND_BLOCK, &reg)
        .unwrap();
    let pasted = structure_paste_region(&mut world, &reg, dest_origin, &cells);
    assert_eq!(pasted.edits.len(), 1);
    assert_eq!(world.get_block(dest_origin), builtin::GOLD_BLOCK);
    assert_eq!(
        world.get_block(BlockPos::new(7, 1, 8)),
        builtin::DIAMOND_BLOCK
    );

    // 6. Jigsaw attachment & Test instance block stub
    let j_pos = BlockPos::new(0, 3, 0);
    world.set_block(j_pos, builtin::JIGSAW, &reg).unwrap();
    let j_meta = JigsawMeta {
        target_pool: "zc:village/houses".to_string(),
        name: "zc:door".to_string(),
        target: "zc:street".to_string(),
        final_state: builtin::OAK_PLANKS,
    };
    assert_eq!(j_meta.final_state, builtin::OAK_PLANKS);
    assert_eq!(
        jigsaw_attachment_pos(&world, j_pos, Direction::North),
        Some(BlockPos::new(0, 3, -1))
    );
    let ti_pos = BlockPos::new(0, 4, 0);
    world
        .set_block(ti_pos, builtin::TEST_INSTANCE_BLOCK, &reg)
        .unwrap();
    assert_ne!(TestBlockMode::Accept, TestBlockMode::Fail);
    let t_pass = run_test_instance_stub(
        &world,
        ti_pos,
        "air_check",
        BlockPos::new(0, 5, 0),
        builtin::AIR,
    );
    assert!(t_pass.passed);
    let t_fail = run_test_instance_stub(
        &world,
        ti_pos,
        "stone_check",
        BlockPos::new(0, 5, 0),
        builtin::STONE,
    );
    assert!(!t_fail.passed);

    // 7. Creaking heart alignment & day/night
    let ch_pos = BlockPos::new(-6, 2, 0);
    world
        .set_block(ch_pos, builtin::CREAKING_HEART, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(-6, 1, 0), builtin::PALE_OAK_LOG, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(-6, 3, 0), builtin::PALE_OAK_LOG, &reg)
        .unwrap();
    assert!(is_creaking_heart_aligned(&world, ch_pos));
    let mut ch_out = BehaviorOutcome::default();
    assert!(update_creaking_heart(
        &mut world,
        &reg,
        ch_pos,
        true,
        &mut ch_out
    ));
    assert_eq!(world.get_block(ch_pos), builtin::CREAKING_HEART_AWAKE);
    assert!(!update_creaking_heart(
        &mut world,
        &reg,
        ch_pos,
        false,
        &mut ch_out
    ));
    assert_eq!(world.get_block(ch_pos), builtin::CREAKING_HEART_DORMANT);

    // 8. Dried ghast hydration -> happy_ghast & dry dehydration
    let dg_pos = BlockPos::new(-6, 1, 4);
    world
        .set_block(dg_pos, builtin::DRIED_GHAST_WL_0, &reg)
        .unwrap();
    let mut dg_out = BehaviorOutcome::default();
    assert_eq!(
        tick_dried_ghast(&mut world, &reg, dg_pos, &mut dg_out),
        None
    );
    assert_eq!(world.get_block(dg_pos), builtin::DRIED_GHAST_WL_1);
    assert_eq!(
        tick_dried_ghast(&mut world, &reg, dg_pos, &mut dg_out),
        None
    );
    assert_eq!(world.get_block(dg_pos), builtin::DRIED_GHAST_WL_2);
    assert_eq!(
        tick_dried_ghast(&mut world, &reg, dg_pos, &mut dg_out),
        None
    );
    assert_eq!(world.get_block(dg_pos), builtin::DRIED_GHAST_WL_3);
    assert_eq!(
        tick_dried_ghast(&mut world, &reg, dg_pos, &mut dg_out),
        Some("zc:happy_ghast")
    );
    assert_eq!(world.get_block(dg_pos), builtin::AIR);

    // Dry dehydration
    world
        .set_block(dg_pos, builtin::DRIED_GHAST_HYDRATION_2, &reg)
        .unwrap();
    assert_eq!(
        tick_dried_ghast(&mut world, &reg, dg_pos, &mut dg_out),
        None
    );
    assert_eq!(world.get_block(dg_pos), builtin::DRIED_GHAST_HYDRATION_1);

    // 9. Sniffer egg hatch speed on moss vs stone
    let se_pos = BlockPos::new(-6, 1, 6);
    assert_eq!(sniffer_egg_hatch_speed(&world, se_pos), 1);
    world
        .set_block(BlockPos::new(-6, 0, 6), builtin::MOSS_BLOCK, &reg)
        .unwrap();
    assert_eq!(sniffer_egg_hatch_speed(&world, se_pos), 2);

    // 10. Moving piston interpolation & settle
    let mp_pos = BlockPos::new(-6, 2, 8);
    let mut mp = MovingPistonState {
        moved_state: builtin::GOLD_BLOCK,
        facing: Direction::East,
        extending: true,
        progress: 0.0,
    };
    let mut mp_out = BehaviorOutcome::default();
    assert!(!step_moving_piston(
        &mut world,
        &reg,
        mp_pos,
        &mut mp,
        0.5,
        &mut mp_out
    ));
    assert_eq!(world.get_block(mp_pos), builtin::MOVING_PISTON_EXTENDING);
    assert!(step_moving_piston(
        &mut world,
        &reg,
        mp_pos,
        &mut mp,
        0.5,
        &mut mp_out
    ));
    assert_eq!(world.get_block(mp_pos), builtin::GOLD_BLOCK);

    // 11. Infested stone silk-touch vs silverfish stub
    assert_eq!(
        infested_stone_on_break(true),
        InfestedBreakResult::DropStone
    );
    assert_eq!(
        infested_stone_on_break(false),
        InfestedBreakResult::SpawnSilverfish
    );

    // 12. Heavy core waterlogging
    assert_eq!(
        builtin::waterlog_state(builtin::HEAVY_CORE, true),
        Some(builtin::HEAVY_CORE_WATERLOGGED)
    );
    assert!(builtin::is_waterlogged(builtin::HEAVY_CORE_WATERLOGGED));
    assert_eq!(
        builtin::waterlog_state(builtin::HEAVY_CORE_WATERLOGGED, false),
        Some(builtin::HEAVY_CORE)
    );
}
