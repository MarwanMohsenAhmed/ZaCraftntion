//! Integration tests for `zc-entities` (R8a).

use std::mem::size_of;

use zc_entities::{
    compute_fall_damage, is_drop_ahead, AiState, DamageSource, Entity, EntityError, EntityEvent,
    EntityId, EntityKind, EntitySnapshot, EntityStore, SpawnError, FLEE_DURATION_TICKS,
    FLEE_SPEED_MULTIPLIER, HURT_FLASH_TICKS, LAVA_DAMAGE_PER_TICK, MAX_EVENTS_PER_TICK,
    VOID_DAMAGE_PER_TICK, ZOMBIE_ATTACK_COOLDOWN_TICKS, ZOMBIE_ATTACK_DAMAGE,
};
use zc_physics::Vec3;
use zc_registry::{builtin, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World, MIN_Y};

fn make_flat_world(reg: &Registry, chunk_radius: i32, floor_y: i32) -> World {
    let mut world = World::new();
    for cx in -chunk_radius..=chunk_radius {
        for cz in -chunk_radius..=chunk_radius {
            let mut col = ChunkColumn::new();
            for lx in 0..16 {
                for lz in 0..16 {
                    col.set_block(lx, floor_y, lz, builtin::GRASS_BLOCK, reg)
                        .unwrap();
                }
            }
            world.insert_chunk(ChunkPos::new(cx, cz), col);
        }
    }
    world
}

#[test]
fn gravity_fall_and_land_on_ground() {
    let reg = Registry::builtin();
    let world = make_flat_world(&reg, 1, 0);
    let mut store = EntityStore::new(1);
    let id = store
        .spawn(EntityKind::Pig, Vec3::new(4.5, 4.0, 4.5))
        .unwrap();

    let mut events = Vec::new();
    let mut saw_landed = false;
    for _ in 0..30 {
        store.tick(&world, &reg, None, &mut events);
        for ev in &events {
            if let EntityEvent::Landed {
                id: ev_id,
                fall_blocks,
            } = *ev
            {
                assert_eq!(ev_id, id);
                assert!((fall_blocks - 3.0).abs() < 1.0e-6);
                saw_landed = true;
            }
        }
    }

    assert!(saw_landed);
    let pig = store.get(id).unwrap();
    assert!(pig.on_ground);
    assert!((pig.feet.y - 1.0).abs() < 1.0e-9);
    // 3.0-block fall is safe (no fall damage).
    assert!((pig.health - pig.max_health).abs() < f32::EPSILON);
}

#[test]
fn step_up_slab_via_assist() {
    let reg = Registry::builtin();
    let mut world = make_flat_world(&reg, 1, 0);
    // Place a bottom-slab deck at x = 6..=10, y = 1 (0.5-block step, within STEP_HEIGHT = 0.6).
    for x in 6..=10 {
        for z in 2..=8 {
            world
                .set_block(BlockPos::new(x, 1, z), builtin::OAK_SLAB_BOTTOM, &reg)
                .unwrap();
        }
    }

    let mut store = EntityStore::new(7);
    let id = store
        .spawn(EntityKind::Zombie, Vec3::new(4.5, 1.0, 5.5))
        .unwrap();
    let player = Vec3::new(9.5, 1.5, 5.5);
    let mut events = Vec::new();

    for _ in 0..40 {
        store.tick(&world, &reg, Some(player), &mut events);
    }

    let z = store.get(id).unwrap();
    assert!(
        z.feet.x > 6.0 && (z.feet.y - 1.5).abs() < 1.0e-6,
        "zombie should step onto slab: feet={:?}",
        z.feet
    );
}

#[test]
fn wall_slide_preserves_tangential_motion() {
    let reg = Registry::builtin();
    let mut world = make_flat_world(&reg, 1, 0);
    // 3-high wall along x = 6 so zombie cannot step or jump over.
    for y in 1..=3 {
        for z in 0..=15 {
            world
                .set_block(BlockPos::new(6, y, z), builtin::STONE, &reg)
                .unwrap();
        }
    }

    let mut store = EntityStore::new(11);
    let id = store
        .spawn(EntityKind::Zombie, Vec3::new(5.2, 1.0, 4.5))
        .unwrap();
    // Player is across the wall and further in +Z, inducing diagonal steering into the wall.
    let player = Vec3::new(8.5, 1.0, 12.5);
    let mut events = Vec::new();
    for _ in 0..30 {
        store.tick(&world, &reg, Some(player), &mut events);
    }

    let z = store.get(id).unwrap();
    // Blocked on +X at 6.0 - half_width (0.3) = 5.7, while sliding along +Z.
    assert!(z.feet.x <= 5.7 + 1.0e-6, "feet.x={}", z.feet.x);
    assert!(
        z.feet.z > 6.5,
        "expected tangential slide along +Z, got z={}",
        z.feet.z
    );
}

#[test]
fn swim_buoyancy_in_water_rises_without_drowning() {
    let reg = Registry::builtin();
    let mut world = make_flat_world(&reg, 1, 0);
    // 4-deep water pool from y = 1..=4.
    for y in 1..=4 {
        for x in 2..=8 {
            for z in 2..=8 {
                world
                    .set_block(BlockPos::new(x, y, z), builtin::WATER, &reg)
                    .unwrap();
            }
        }
    }

    let mut store = EntityStore::new(19);
    let id = store
        .spawn(EntityKind::Pig, Vec3::new(5.5, 1.2, 5.5))
        .unwrap();
    let mut events = Vec::new();
    for _ in 0..80 {
        store.tick(&world, &reg, None, &mut events);
    }

    let pig = store.get(id).unwrap();
    assert!(
        pig.feet.y > 3.5,
        "pig should float upward via water buoyancy, got y={}",
        pig.feet.y
    );
    // No drowning in v1.
    assert!((pig.health - pig.max_health).abs() < f32::EPSILON);
}

#[test]
fn entity_in_unloaded_chunk_is_frozen() {
    let reg = Registry::builtin();
    let world = make_flat_world(&reg, 0, 0); // Only chunk (0, 0) loaded.
    let mut store = EntityStore::new(23);
    // Spawn in unloaded chunk (5, 5), floating in midair.
    let start = Vec3::new(88.5, 40.0, 88.5);
    let id = store.spawn(EntityKind::Pig, start).unwrap();
    let initial = *store.get(id).unwrap();

    let mut events = Vec::new();
    for _ in 0..50 {
        store.tick(&world, &reg, None, &mut events);
    }

    let after = *store.get(id).unwrap();
    assert_eq!(after.feet, initial.feet);
    assert_eq!(after.velocity, initial.velocity);
    assert_eq!(after.age_ticks, 0);
    assert_eq!(after.ai_state, initial.ai_state);
}

#[test]
fn wander_determinism_600_ticks_identical_hash_and_bounded_area() {
    let reg = Registry::builtin();
    let world = make_flat_world(&reg, 3, 0);

    let run = || {
        let mut store = EntityStore::new(0xDEAD_BEEF_1234_5678);
        let p1 = store
            .spawn(EntityKind::Pig, Vec3::new(0.5, 1.0, 0.5))
            .unwrap();
        let _v1 = store
            .spawn(EntityKind::Villager, Vec3::new(3.5, 1.0, -2.5))
            .unwrap();
        let _z1 = store
            .spawn(EntityKind::Zombie, Vec3::new(-4.5, 1.0, 4.5))
            .unwrap();
        let mut events = Vec::new();
        for _ in 0..600 {
            store.tick(&world, &reg, None, &mut events);
        }
        let pig_feet = store.get(p1).unwrap().feet;
        (
            store.snapshot_hash(),
            pig_feet,
            store.snapshots().collect::<Vec<_>>(),
        )
    };

    let (hash_a, pig_a, snaps_a) = run();
    let (hash_b, pig_b, snaps_b) = run();
    assert_eq!(hash_a, hash_b);
    assert_eq!(snaps_a, snaps_b);
    // Pig stays within loaded flat arena (radius <= 45 blocks over 30 s at 2.2 b/s).
    assert!(pig_a.x.abs() < 45.0 && pig_a.z.abs() < 45.0);
    assert_eq!(pig_a, pig_b);
}

#[test]
fn drop_avoidance_probe_and_elevated_platform_safety() {
    let reg = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());

    // Build a 6x6 elevated platform at y = 20 (x in 5..=10, z in 5..=10),
    // with a floor at y = 10 (10-block drop all around).
    for x in 0..16 {
        for z in 0..16 {
            world
                .set_block(BlockPos::new(x, 10, z), builtin::STONE, &reg)
                .unwrap();
        }
    }
    for x in 5..=10 {
        for z in 5..=10 {
            world
                .set_block(BlockPos::new(x, 20, z), builtin::GRASS_BLOCK, &reg)
                .unwrap();
        }
    }
    // Also build a 2-block step-down shelf on one side at (11, 18, 7) to verify <=3-block drops are safe.
    world
        .set_block(BlockPos::new(11, 18, 7), builtin::STONE, &reg)
        .unwrap();

    // Direct probe checks: facing +X (yaw = PI/2) near edge x = 10.5.
    assert!(is_drop_ahead(
        &world,
        &reg,
        Vec3::new(10.5, 21.0, 5.5),
        EntityKind::Pig.width(),
        std::f64::consts::FRAC_PI_2,
    ));
    // Facing +X toward the 2-block drop shelf at z = 7.5 is safe (depth 2 <= 3).
    assert!(!is_drop_ahead(
        &world,
        &reg,
        Vec3::new(10.5, 21.0, 7.5),
        EntityKind::Pig.width(),
        std::f64::consts::FRAC_PI_2,
    ));

    // Remove the 2-block shelf so all edges are 10-block drops, then simulate 600 ticks.
    world
        .set_block(BlockPos::new(11, 18, 7), builtin::AIR, &reg)
        .unwrap();
    let mut store = EntityStore::new(999);
    let pig_id = store
        .spawn(EntityKind::Pig, Vec3::new(7.5, 21.0, 7.5))
        .unwrap();
    let mut events = Vec::new();
    for _ in 0..600 {
        store.tick(&world, &reg, None, &mut events);
    }

    let pig = store.get(pig_id).unwrap();
    assert!(
        (pig.feet.y - 21.0).abs() < 1.0e-6,
        "pig walked off 10-block drop: feet={:?}",
        pig.feet
    );
}

#[test]
fn zombie_chases_jumps_1_block_attacks_with_exact_cooldown_and_loses_interest() {
    let reg = Registry::builtin();
    let mut world = make_flat_world(&reg, 2, 0);
    // Place a 1-block-tall wall at x = 6 (cannot be stepped by 0.6 step assist; requires jump).
    for z in 0..=15 {
        world
            .set_block(BlockPos::new(6, 1, z), builtin::STONE, &reg)
            .unwrap();
    }

    let mut store = EntityStore::new(42);
    let zid = store
        .spawn(EntityKind::Zombie, Vec3::new(2.5, 1.0, 7.5))
        .unwrap();
    let player = Vec3::new(9.5, 1.0, 7.5); // 7 blocks away (< 16)

    let mut events = Vec::new();
    let mut attack_ticks = Vec::new();
    for tick in 0..200_u64 {
        store.tick(&world, &reg, Some(player), &mut events);
        for ev in &events {
            if let EntityEvent::AttackPlayer {
                attacker,
                kind,
                damage,
            } = *ev
            {
                assert_eq!(attacker, zid);
                assert_eq!(kind, EntityKind::Zombie);
                assert!((damage - ZOMBIE_ATTACK_DAMAGE).abs() < f32::EPSILON);
                attack_ticks.push(tick);
            }
        }
    }

    assert!(
        attack_ticks.len() >= 3,
        "zombie should climb 1-block wall and attack repeatedly, got {attack_ticks:?}"
    );
    for pair in attack_ticks.windows(2) {
        assert_eq!(
            pair[1] - pair[0],
            u64::from(ZOMBIE_ATTACK_COOLDOWN_TICKS),
            "attack cooldown must be exact 20 ticks: {attack_ticks:?}"
        );
    }

    // Move player beyond 16 blocks -> zombie must lose interest and exit Chase.
    let far_player = Vec3::new(35.0, 1.0, 7.5);
    store.tick(&world, &reg, Some(far_player), &mut events);
    assert!(
        !matches!(store.get(zid).unwrap().ai_state, AiState::Chase),
        "zombie must lose interest beyond 16 blocks"
    );

    // Move player within horizontal range but outside vertical height band (> 4 blocks).
    let high_player = Vec3::new(9.5, 8.0, 7.5);
    store.tick(&world, &reg, Some(high_player), &mut events);
    assert!(
        !matches!(store.get(zid).unwrap().ai_state, AiState::Chase),
        "zombie must ignore player outside height band"
    );
}

#[test]
fn damage_knockback_hurt_flash_flee_burst_and_death_events() {
    let reg = Registry::builtin();
    let world = make_flat_world(&reg, 1, 0);
    let mut store = EntityStore::new(55);
    let pid = store
        .spawn(EntityKind::Pig, Vec3::new(5.5, 1.0, 5.5))
        .unwrap();

    let mut events = Vec::new();
    store.tick(&world, &reg, None, &mut events); // Settle on ground and drain Spawned.
    assert!(events
        .iter()
        .any(|e| matches!(e, EntityEvent::Spawned { id, .. } if *id == pid)));

    // Hit pig from -X side (x = 4.0) for 4.0 damage -> knockback toward +X, hurt flash, flee burst.
    let out = store
        .damage(
            pid,
            4.0,
            DamageSource::Attack {
                origin: Vec3::new(4.0, 1.0, 5.5),
            },
        )
        .unwrap();
    assert!(!out.died);
    assert!((out.remaining_health - 6.0).abs() < f32::EPSILON);

    let pig = store.get(pid).unwrap();
    assert_eq!(pig.hurt_flash_ticks, HURT_FLASH_TICKS);
    assert!(pig.velocity.x > 0.0, "knockback should push toward +X");
    assert!(pig.velocity.y > 0.0, "knockback should pop upward");
    assert!(matches!(
        pig.ai_state,
        AiState::Flee {
            remaining_ticks,
            ..
        } if remaining_ticks == FLEE_DURATION_TICKS
    ));

    // Step 15 ticks and verify flee speed is faster than normal walk speed.
    let start_x = pig.feet.x;
    for _ in 0..15 {
        store.tick(&world, &reg, None, &mut events);
    }
    let after_flee = store.get(pid).unwrap();
    let moved_x = after_flee.feet.x - start_x;
    assert!(
        moved_x > EntityKind::Pig.walk_speed() * 0.75,
        "flee burst should move briskly away (FLEE_SPEED_MULTIPLIER={FLEE_SPEED_MULTIPLIER}), moved_x={moved_x}"
    );

    // Fatal hit -> entity removed, Damaged + Died events emitted.
    let fatal = store
        .damage(
            pid,
            10.0,
            DamageSource::Attack {
                origin: Vec3::new(4.0, 1.0, 5.5),
            },
        )
        .unwrap();
    assert!(fatal.died);
    assert!(store.get(pid).is_none());
    store.drain_events(&mut events);
    assert!(events
        .iter()
        .any(|e| matches!(e, EntityEvent::Damaged { id, .. } if *id == pid)));
    assert!(events.iter().any(|e| matches!(
        e,
        EntityEvent::Died {
            id,
            kind: EntityKind::Pig,
            ..
        } if *id == pid
    )));

    // Invalid damage amounts and missing entity errors.
    assert_eq!(
        store.damage(pid, 1.0, DamageSource::Fall),
        Err(EntityError::NotFound(pid))
    );
    let vid = store
        .spawn(EntityKind::Villager, Vec3::new(2.5, 1.0, 2.5))
        .unwrap();
    assert_eq!(
        store.damage(vid, 0.0, DamageSource::Fall),
        Err(EntityError::InvalidDamageAmount)
    );
    assert_eq!(
        store.damage(vid, -2.0, DamageSource::Fall),
        Err(EntityError::InvalidDamageAmount)
    );
    assert_eq!(
        store.damage(vid, f32::NAN, DamageSource::Fall),
        Err(EntityError::InvalidDamageAmount)
    );
}

#[test]
fn fall_damage_formula_table_and_simulated_drops() {
    // Pure formula table.
    let cases = [
        (0.0, 15.0, 0.0_f32),
        (3.0, 15.0, 0.0_f32),
        (3.99, 15.0, 0.0_f32),
        (4.0, 11.9, 0.0_f32), // Below landing speed threshold (12.0 b/s).
        (4.0, 12.0, 1.0_f32),
        (5.0, 16.0, 2.0_f32),
        (10.0, 24.0, 7.0_f32),
        (23.0, 35.0, 20.0_f32),
    ];
    for (blocks, speed, expected) in cases {
        let got = compute_fall_damage(blocks, speed);
        assert!(
            (got - expected).abs() < f32::EPSILON,
            "fall={blocks}, speed={speed}: expected {expected}, got {got}"
        );
    }

    // Simulated 8-block fall -> floor(8 - 3) = 5.0 HP damage.
    let reg = Registry::builtin();
    let world = make_flat_world(&reg, 1, 0);
    let mut store = EntityStore::new(77);
    let zid = store
        .spawn(EntityKind::Zombie, Vec3::new(5.5, 9.0, 5.5))
        .unwrap();
    let mut events = Vec::new();
    let mut fall_dmg_seen = 0.0_f32;
    for _ in 0..40 {
        store.tick(&world, &reg, None, &mut events);
        for ev in &events {
            if let EntityEvent::Damaged {
                amount,
                source: DamageSource::Fall,
                ..
            } = *ev
            {
                fall_dmg_seen += amount;
            }
        }
    }
    assert!(
        (fall_dmg_seen - 5.0).abs() < f32::EPSILON,
        "expected 5.0 fall damage from 8-block drop, got {fall_dmg_seen}"
    );
    assert!((store.get(zid).unwrap().health - 15.0).abs() < f32::EPSILON);
}

#[test]
fn lava_damage_and_void_damage_kill_entities() {
    let reg = Registry::builtin();
    let mut world = make_flat_world(&reg, 1, 0);
    for x in 4..=6 {
        for z in 4..=6 {
            world
                .set_block(BlockPos::new(x, 1, z), builtin::LAVA, &reg)
                .unwrap();
        }
    }

    let mut store = EntityStore::new(88);
    // Pig (10 HP) in lava: 1.0 HP/tick -> dies on tick 10.
    let pig_id = store
        .spawn(EntityKind::Pig, Vec3::new(5.5, 1.1, 5.5))
        .unwrap();
    // Zombie (20 HP) below MIN_Y (-64): 4.0 HP/tick -> dies on tick 5.
    let void_id = store
        .spawn(
            EntityKind::Zombie,
            Vec3::new(2.5, f64::from(MIN_Y) - 2.0, 2.5),
        )
        .unwrap();

    let mut events = Vec::new();
    let mut pig_lava_ticks = 0_u32;
    let mut pig_died_lava = false;
    let mut zombie_died_void = false;

    for _ in 0..15 {
        store.tick(&world, &reg, None, &mut events);
        for ev in &events {
            match *ev {
                EntityEvent::Damaged {
                    id,
                    amount,
                    source: DamageSource::Lava,
                    ..
                } if id == pig_id => {
                    assert!((amount - LAVA_DAMAGE_PER_TICK).abs() < f32::EPSILON);
                    pig_lava_ticks += 1;
                }
                EntityEvent::Died {
                    id,
                    source: DamageSource::Lava,
                    ..
                } if id == pig_id => {
                    pig_died_lava = true;
                }
                EntityEvent::Damaged {
                    id,
                    amount,
                    source: DamageSource::Void,
                    ..
                } if id == void_id => {
                    assert!((amount - VOID_DAMAGE_PER_TICK).abs() < f32::EPSILON);
                }
                EntityEvent::Died {
                    id,
                    source: DamageSource::Void,
                    ..
                } if id == void_id => {
                    zombie_died_void = true;
                }
                _ => {}
            }
        }
    }

    assert_eq!(pig_lava_ticks, 10);
    assert!(pig_died_lava);
    assert!(zombie_died_void);
    assert!(store.is_empty());
}

#[test]
fn store_cap_refusal_id_non_reuse_and_ascending_snapshot_order() {
    let mut store = EntityStore::with_capacity_limit(101, 3);

    // ItemDrop and non-finite positions are refused cleanly.
    assert_eq!(
        store.spawn(EntityKind::ItemDrop, Vec3::ZERO),
        Err(SpawnError::UnsupportedKind(EntityKind::ItemDrop))
    );
    assert_eq!(
        store.spawn(EntityKind::Pig, Vec3::new(f64::NAN, 1.0, 0.0)),
        Err(SpawnError::InvalidPosition)
    );

    let id1 = store
        .spawn(EntityKind::Pig, Vec3::new(1.0, 1.0, 1.0))
        .unwrap();
    let id2 = store
        .spawn(EntityKind::Zombie, Vec3::new(2.0, 1.0, 2.0))
        .unwrap();
    let id3 = store
        .spawn(EntityKind::Villager, Vec3::new(3.0, 1.0, 3.0))
        .unwrap();

    // 4th spawn refused at cap 3.
    assert_eq!(
        store.spawn(EntityKind::Pig, Vec3::new(4.0, 1.0, 4.0)),
        Err(SpawnError::StoreFull { capacity: 3 })
    );

    // Kill id2 -> id4 must be strictly greater than id3 (id2 never reused).
    store.damage(id2, 99.0, DamageSource::Void).unwrap();
    let id4 = store
        .spawn(EntityKind::Pig, Vec3::new(4.0, 1.0, 4.0))
        .unwrap();
    assert!(id4 > id3);
    assert_ne!(id4, id2);

    // Snapshots are strictly ascending by EntityId.
    let ids: Vec<EntityId> = store.snapshots().map(|s| s.id).collect();
    assert_eq!(ids, vec![id1, id3, id4]);
}

#[test]
fn natural_spawn_finds_surface_respects_cap_and_is_deterministic() {
    let reg = Registry::builtin();
    let mut world = make_flat_world(&reg, 1, 10);
    // Cover part of the chunk with water so some attempts fail and are counted.
    for x in 0..8 {
        for z in 0..16 {
            world
                .set_block(BlockPos::new(x, 11, z), builtin::WATER, &reg)
                .unwrap();
        }
    }

    let run = |cap| {
        let mut store = EntityStore::with_capacity_limit(2026, cap);
        let report = store.spawn_natural_around(Vec3::new(8.0, 11.0, 8.0), 12.0, 15, &world, &reg);
        let snaps: Vec<EntitySnapshot> = store.snapshots().collect();
        (report, snaps, store.snapshot_hash())
    };

    let (rep_a, snaps_a, hash_a) = run(1024);
    let (rep_b, snaps_b, hash_b) = run(1024);
    assert_eq!(rep_a, rep_b);
    assert_eq!(snaps_a, snaps_b);
    assert_eq!(hash_a, hash_b);
    assert_ne!(rep_a.spawned.len(), 0);
    assert!(
        rep_a.failures > 0,
        "water/edge probes should record failures"
    );

    // Every spawned entity must rest cleanly on the dry y = 11.0 surface.
    for snap in &snaps_a {
        assert!(
            (snap.feet.y - 11.0).abs() < 1.0e-6,
            "expected surface y=11.0, got {:?}",
            snap.feet
        );
    }

    // Cap enforcement.
    let (rep_capped, snaps_capped, _) = run(4);
    assert_eq!(snaps_capped.len(), 4);
    assert!(rep_capped.cap_reached);
}

#[test]
fn events_are_bounded_and_type_sizes_are_compact() {
    let mut store = EntityStore::with_capacity_limit(303, 1024);
    // Spawn 1024 entities (1024 Spawned events) + damage each twice (2048+ events > MAX_EVENTS_PER_TICK).
    let mut ids = Vec::new();
    for i in 0..1024 {
        let id = store
            .spawn(EntityKind::Zombie, Vec3::new(f64::from(i), 1.0, 0.0))
            .unwrap();
        ids.push(id);
    }
    for &id in &ids {
        store.damage(id, 1.0, DamageSource::Fall).unwrap();
    }
    let mut events = Vec::new();
    store.drain_events(&mut events);
    assert_eq!(events.len(), MAX_EVENTS_PER_TICK);

    // Pin compact struct sizes on 64-bit targets.
    assert_eq!(size_of::<EntityId>(), 8);
    assert_eq!(size_of::<EntityKind>(), 1);
    assert!(size_of::<EntitySnapshot>() <= 56);
    assert!(size_of::<Entity>() <= 160);
}

#[test]
fn zombie_ignores_drop_avoidance_while_chasing() {
    let reg = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    // Lower floor at y = 0; elevated ledge at y = 10 (10-block drop) for x in 2..=6.
    for x in 0..16 {
        for z in 0..16 {
            world
                .set_block(BlockPos::new(x, 0, z), builtin::STONE, &reg)
                .unwrap();
        }
    }
    for x in 2..=6 {
        for z in 4..=8 {
            world
                .set_block(BlockPos::new(x, 10, z), builtin::GRASS_BLOCK, &reg)
                .unwrap();
        }
    }

    let mut store = EntityStore::new(505);
    let zid = store
        .spawn(EntityKind::Zombie, Vec3::new(5.5, 11.0, 6.5))
        .unwrap();
    // Player is across the drop at same height band (y = 11.0, x = 10.5).
    let player = Vec3::new(10.5, 11.0, 6.5);
    let mut events = Vec::new();
    for _ in 0..40 {
        store.tick(&world, &reg, Some(player), &mut events);
    }

    let z = store.get(zid).unwrap();
    assert!(
        z.feet.y < 10.0,
        "chasing zombie should ignore drop avoidance and step off ledge, got feet={:?}",
        z.feet
    );
}

#[test]
fn water_landing_resets_fall_distance_and_prevents_fall_damage() {
    let reg = Registry::builtin();
    let mut world = make_flat_world(&reg, 1, 0);
    // 2-deep water pool at y = 1..=2.
    for y in 1..=2 {
        for x in 4..=6 {
            for z in 4..=6 {
                world
                    .set_block(BlockPos::new(x, y, z), builtin::WATER, &reg)
                    .unwrap();
            }
        }
    }

    let mut store = EntityStore::new(606);
    // Drop pig from 12 blocks above water (would be lethal on dry ground).
    let pid = store
        .spawn(EntityKind::Pig, Vec3::new(5.5, 14.0, 5.5))
        .unwrap();
    let mut events = Vec::new();
    for _ in 0..50 {
        store.tick(&world, &reg, None, &mut events);
    }

    let pig = store.get(pid).unwrap();
    assert!(
        (pig.health - pig.max_health).abs() < f32::EPSILON,
        "water landing must prevent fall damage, health={}",
        pig.health
    );
}

#[test]
fn villager_flees_when_damaged_and_natural_kind_spawns_on_slabs() {
    let reg = Registry::builtin();
    let mut world = World::new();
    let mut col = ChunkColumn::new();
    for lx in 0..16 {
        for lz in 0..16 {
            col.set_block(lx, 5, lz, builtin::OAK_SLAB_BOTTOM, &reg)
                .unwrap();
        }
    }
    world.insert_chunk(ChunkPos::new(0, 0), col);

    let mut store = EntityStore::new(707);
    let rep = store.spawn_natural_kind_around(
        EntityKind::Villager,
        Vec3::new(8.0, 5.5, 8.0),
        6.0,
        3,
        &world,
        &reg,
    );
    assert_eq!(rep.spawned.len(), 3);
    for &id in &rep.spawned {
        let v = store.get(id).unwrap();
        assert_eq!(v.kind, EntityKind::Villager);
        assert!((v.feet.y - 5.5).abs() < 1.0e-6);
    }

    let vid = rep.spawned[0];
    store
        .damage(
            vid,
            2.0,
            DamageSource::Attack {
                origin: Vec3::new(0.0, 5.5, 0.0),
            },
        )
        .unwrap();
    assert!(matches!(
        store.get(vid).unwrap().ai_state,
        AiState::Flee { .. }
    ));
}
