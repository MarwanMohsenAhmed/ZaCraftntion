//! Wave 1 immediate neighbor-update behavior tests.

use zc_behavior::{BehaviorEngine, LAMP_OFF_TICK_DELAY, SPONGE_MAX_REMOVED};
use zc_registry::{builtin, BlockStateId, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn flat_world() -> (Registry, World) {
    let reg = Registry::builtin();
    let mut world = World::new();
    for cx in -1..=1 {
        for cz in -1..=1 {
            world.insert_chunk(ChunkPos::new(cx, cz), ChunkColumn::new());
        }
    }
    for x in -16..32 {
        for z in -16..32 {
            world
                .set_block(BlockPos::new(x, 0, z), builtin::STONE, &reg)
                .unwrap();
        }
    }
    (reg, world)
}

#[test]
fn redstone_lamp_instant_on_and_4_tick_off_with_repower_cancel() {
    let (reg, mut world) = flat_world();
    let mut engine = BehaviorEngine::new();
    let lever = BlockPos::new(4, 1, 4);
    let lamp = BlockPos::new(5, 1, 4);

    world.set_block(lamp, builtin::REDSTONE_LAMP, &reg).unwrap();
    world.set_block(lever, builtin::LEVER_ON, &reg).unwrap();

    // Instant-on in the same tick.
    let out_on = engine.immediate_neighbor_update(&mut world, &reg, lever);
    assert_eq!(world.get_block(lamp), builtin::REDSTONE_LAMP_LIT);
    assert!(out_on
        .edits
        .iter()
        .any(|e| e.pos == lamp && e.new_state == builtin::REDSTONE_LAMP_LIT));

    // Turn lever off -> lamp stays lit immediately, schedules 4-tick turn-off.
    world.set_block(lever, builtin::LEVER_OFF, &reg).unwrap();
    let out_off = engine.immediate_neighbor_update(&mut world, &reg, lever);
    assert_eq!(world.get_block(lamp), builtin::REDSTONE_LAMP_LIT);
    let lamp_req = out_off
        .schedule
        .iter()
        .find(|r| r.pos == lamp)
        .expect("lamp turn-off scheduled");
    assert_eq!(lamp_req.delay_ticks, LAMP_OFF_TICK_DELAY);

    // Re-powering before the 4-tick update fires keeps the lamp lit when due.
    world.set_block(lever, builtin::LEVER_ON, &reg).unwrap();
    let _ = engine.immediate_neighbor_update(&mut world, &reg, lever);
    let recheck = engine.scheduled_update(&mut world, &reg, lamp, 4);
    assert_eq!(recheck.edits.len(), 0);
    assert_eq!(world.get_block(lamp), builtin::REDSTONE_LAMP_LIT);

    // Turn off again and let the 4-tick scheduled update turn it off.
    world.set_block(lever, builtin::LEVER_OFF, &reg).unwrap();
    let _ = engine.immediate_neighbor_update(&mut world, &reg, lever);
    let turned_off = engine.scheduled_update(&mut world, &reg, lamp, 8);
    assert_eq!(world.get_block(lamp), builtin::REDSTONE_LAMP);
    assert_eq!(turned_off.edits.len(), 1);
}

#[test]
fn note_block_rising_edge_falling_edge_and_silenced_cover() {
    let (reg, mut world) = flat_world();
    let mut engine = BehaviorEngine::new();
    let lever = BlockPos::new(4, 1, 4);
    let nb = BlockPos::new(5, 1, 4);

    world.set_block(nb, builtin::NOTE_BLOCK, &reg).unwrap();
    world.set_block(lever, builtin::LEVER_ON, &reg).unwrap();

    // Rising edge with air above -> powered + note_triggers.
    let out1 = engine.immediate_neighbor_update(&mut world, &reg, lever);
    assert_eq!(world.get_block(nb), builtin::NOTE_BLOCK_POWERED);
    assert_eq!(out1.note_triggers, vec![nb]);

    // Still powered -> no re-trigger.
    let out2 = engine.immediate_neighbor_update(&mut world, &reg, lever);
    assert_eq!(out2.note_triggers.len(), 0);

    // Falling edge -> unpowered, silent.
    world.set_block(lever, builtin::LEVER_OFF, &reg).unwrap();
    let out3 = engine.immediate_neighbor_update(&mut world, &reg, lever);
    assert_eq!(world.get_block(nb), builtin::NOTE_BLOCK);
    assert_eq!(out3.note_triggers.len(), 0);

    // Solid block directly above silences note_triggers while still setting powered bit.
    world
        .set_block(BlockPos::new(5, 2, 4), builtin::STONE, &reg)
        .unwrap();
    world.set_block(lever, builtin::LEVER_ON, &reg).unwrap();
    let out4 = engine.immediate_neighbor_update(&mut world, &reg, lever);
    assert_eq!(world.get_block(nb), builtin::NOTE_BLOCK_POWERED);
    assert_eq!(out4.note_triggers.len(), 0);
}

#[test]
fn support_pops_plants_wheat_sapling_carpet_cascade_and_wire() {
    let (reg, mut world) = flat_world();
    let mut engine = BehaviorEngine::new();

    // 1. Short grass on dirt -> break dirt -> pops same tick.
    let dirt = BlockPos::new(2, 1, 2);
    let grass = BlockPos::new(2, 2, 2);
    world.set_block(dirt, builtin::DIRT, &reg).unwrap();
    world.set_block(grass, builtin::SHORT_GRASS, &reg).unwrap();
    world.set_block(dirt, builtin::AIR, &reg).unwrap();
    let _ = engine.immediate_neighbor_update(&mut world, &reg, dirt);
    assert_eq!(world.get_block(grass), builtin::AIR);

    // 2. Wheat on farmland -> break farmland -> pops with wheat_seeds drop.
    let farm = BlockPos::new(4, 1, 2);
    let wheat = BlockPos::new(4, 2, 2);
    world.set_block(farm, BlockStateId::new(650), &reg).unwrap();
    world
        .set_block(wheat, BlockStateId::new(658), &reg)
        .unwrap();
    world.set_block(farm, builtin::AIR, &reg).unwrap();
    let out_w = engine.immediate_neighbor_update(&mut world, &reg, farm);
    assert_eq!(world.get_block(wheat), builtin::AIR);
    assert!(out_w.drops.contains(&(wheat, "zc:wheat_seeds")));

    // 3. Two stacked carpets -> break support -> both pop same tick with self drops.
    let base = BlockPos::new(6, 1, 2);
    let c1 = BlockPos::new(6, 2, 2);
    let c2 = BlockPos::new(6, 3, 2);
    world.set_block(base, builtin::STONE, &reg).unwrap();
    world.set_block(c1, BlockStateId::new(776), &reg).unwrap(); // white carpet
    world.set_block(c2, BlockStateId::new(777), &reg).unwrap(); // orange carpet
    world.set_block(base, builtin::AIR, &reg).unwrap();
    let out_c = engine.immediate_neighbor_update(&mut world, &reg, base);
    assert_eq!(world.get_block(c1), builtin::AIR);
    assert_eq!(world.get_block(c2), builtin::AIR);
    assert!(out_c.drops.contains(&(c1, "zc:white_carpet")));
    assert!(out_c.drops.contains(&(c2, "zc:orange_carpet")));

    // 4. Redstone wire on stone -> break stone -> pops same tick with zc:redstone drop.
    let wbase = BlockPos::new(8, 1, 2);
    let wire = BlockPos::new(8, 2, 2);
    world.set_block(wbase, builtin::STONE, &reg).unwrap();
    world
        .set_block(wire, builtin::REDSTONE_WIRE_0, &reg)
        .unwrap();
    world.set_block(wbase, builtin::AIR, &reg).unwrap();
    let out_r = engine.immediate_neighbor_update(&mut world, &reg, wbase);
    assert_eq!(world.get_block(wire), builtin::AIR);
    assert!(out_r.drops.contains(&(wire, "zc:redstone")));
}

#[test]
fn concrete_powder_hardens_in_water_and_waterlogged_but_not_lava() {
    let (reg, mut world) = flat_world();
    let mut engine = BehaviorEngine::new();

    // All 16 colors harden next to water; water is not consumed.
    let water = BlockPos::new(4, 1, 4);
    let powder_pos = BlockPos::new(5, 1, 4);
    world.set_block(water, builtin::WATER, &reg).unwrap();
    for offset in 0..16u16 {
        let powder = BlockStateId::new(712 + offset);
        let concrete = BlockStateId::new(696 + offset);
        world.set_block(powder_pos, powder, &reg).unwrap();
        let _ = engine.immediate_neighbor_update(&mut world, &reg, powder_pos);
        assert_eq!(world.get_block(powder_pos), concrete);
        assert_eq!(world.get_block(water), builtin::WATER);
    }

    // Waterlogged mangrove roots also harden concrete powder.
    let wl = BlockPos::new(4, 1, 8);
    let p2 = BlockPos::new(5, 1, 8);
    world
        .set_block(wl, builtin::MANGROVE_ROOTS_WATERLOGGED, &reg)
        .unwrap();
    world.set_block(p2, BlockStateId::new(712), &reg).unwrap();
    let _ = engine.immediate_neighbor_update(&mut world, &reg, p2);
    assert_eq!(world.get_block(p2), BlockStateId::new(696));

    // Lava does NOT harden concrete powder.
    let lava = BlockPos::new(4, 1, 12);
    let p3 = BlockPos::new(5, 1, 12);
    world.set_block(lava, builtin::LAVA, &reg).unwrap();
    world.set_block(p3, BlockStateId::new(712), &reg).unwrap();
    let _ = engine.immediate_neighbor_update(&mut world, &reg, p3);
    assert_eq!(world.get_block(p3), BlockStateId::new(712));
}

#[test]
fn sponge_dry_stay_dry_9x9_cap_65_tunnel_depth_7_wall_waterlogged_and_lava() {
    let (reg, mut world) = flat_world();
    let mut engine = BehaviorEngine::new();

    // 1. Dry sponge with no water stays dry.
    let dry_pos = BlockPos::new(2, 1, 2);
    world.set_block(dry_pos, builtin::SPONGE, &reg).unwrap();
    let out_dry = engine.immediate_neighbor_update(&mut world, &reg, dry_pos);
    assert_eq!(world.get_block(dry_pos), builtin::SPONGE);
    assert_eq!(out_dry.edits.len(), 0);

    // 2. 9x9 one-deep pool (80 water cells around center) -> removes exactly 65, leaves 15.
    let center = BlockPos::new(10, 1, 10);
    for dx in -4..=4 {
        for dz in -4..=4 {
            world
                .set_block(
                    BlockPos::new(center.x + dx, 1, center.z + dz),
                    builtin::WATER,
                    &reg,
                )
                .unwrap();
        }
    }
    world.set_block(center, builtin::SPONGE, &reg).unwrap();
    let out_pool = engine.immediate_neighbor_update(&mut world, &reg, center);
    assert_eq!(world.get_block(center), builtin::WET_SPONGE);
    let removed_water = out_pool
        .edits
        .iter()
        .filter(|e| e.pos != center && e.new_state == builtin::AIR)
        .count();
    assert_eq!(removed_water, SPONGE_MAX_REMOVED);
    let mut remaining_water = 0usize;
    for dx in -4..=4 {
        for dz in -4..=4 {
            if world.get_block(BlockPos::new(center.x + dx, 1, center.z + dz)) == builtin::WATER {
                remaining_water += 1;
            }
        }
    }
    assert_eq!(remaining_water, 80 - SPONGE_MAX_REMOVED);
    assert_ne!(out_pool.schedule.len(), 0);

    // 3. 1D water tunnel of length 10 -> removes taxicab distance 1..=7, leaves 8..=10.
    let t0 = BlockPos::new(0, 5, 0);
    for d in 1..=10 {
        world
            .set_block(BlockPos::new(t0.x + d, 5, 0), builtin::WATER, &reg)
            .unwrap();
    }
    world.set_block(t0, builtin::SPONGE, &reg).unwrap();
    let _ = engine.immediate_neighbor_update(&mut world, &reg, t0);
    assert_eq!(world.get_block(t0), builtin::WET_SPONGE);
    for d in 1..=7 {
        assert_eq!(
            world.get_block(BlockPos::new(t0.x + d, 5, 0)),
            builtin::AIR,
            "distance {d} should be drained"
        );
    }
    for d in 8..=10 {
        assert_eq!(
            world.get_block(BlockPos::new(t0.x + d, 5, 0)),
            builtin::WATER,
            "distance {d} should remain"
        );
    }

    // 4. Waterlogged mangrove roots drained in-place, lava untouched & blocks behind it.
    let s2 = BlockPos::new(0, 10, 0);
    let wl = BlockPos::new(1, 10, 0);
    let lava = BlockPos::new(-1, 10, 0);
    let behind_lava = BlockPos::new(-2, 10, 0);
    world
        .set_block(wl, builtin::MANGROVE_ROOTS_WATERLOGGED, &reg)
        .unwrap();
    world.set_block(lava, builtin::LAVA, &reg).unwrap();
    world.set_block(behind_lava, builtin::WATER, &reg).unwrap();
    world.set_block(s2, builtin::SPONGE, &reg).unwrap();
    let _ = engine.immediate_neighbor_update(&mut world, &reg, s2);
    assert_eq!(world.get_block(s2), builtin::WET_SPONGE);
    assert_eq!(world.get_block(wl), builtin::MANGROVE_ROOTS);
    assert_eq!(world.get_block(lava), builtin::LAVA);
    assert_eq!(world.get_block(behind_lava), builtin::WATER);
}

#[test]
fn farmland_and_dirt_path_revert_to_dirt_when_covered() {
    let (reg, mut world) = flat_world();
    let mut engine = BehaviorEngine::new();

    let farm = BlockPos::new(4, 1, 4);
    let above_farm = BlockPos::new(4, 2, 4);
    world.set_block(farm, BlockStateId::new(650), &reg).unwrap();
    world.set_block(above_farm, builtin::STONE, &reg).unwrap();
    let _ = engine.immediate_neighbor_update(&mut world, &reg, above_farm);
    assert_eq!(world.get_block(farm), builtin::DIRT);

    let path = BlockPos::new(6, 1, 4);
    let above_path = BlockPos::new(6, 2, 4);
    world.set_block(path, builtin::DIRT_PATH, &reg).unwrap();
    world.set_block(above_path, builtin::STONE, &reg).unwrap();
    let _ = engine.immediate_neighbor_update(&mut world, &reg, above_path);
    assert_eq!(world.get_block(path), builtin::DIRT);
}
