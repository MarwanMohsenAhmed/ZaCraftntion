//! Integration tests for `zc-world`.

use std::mem::size_of;

use zc_registry::{builtin, BlockStateId, Registry};
use zc_world::{
    column_index, section_index, snapshot_index, BlockPos, ChunkColumn, ChunkPos, ChunkSection,
    Direction, SectionPos, World, WorldError, ABOVE_WORLD_SKY_LIGHT, BELOW_WORLD_SKY_LIGHT,
    EMPTY_HEIGHTMAP_VALUE, MAX_Y, MIN_Y, NIBBLE_ARRAY_LEN, SECTION_SIZE, SECTION_VOLUME,
    UNLOADED_BLOCK_LIGHT, UNLOADED_SKY_LIGHT,
};

fn load_3x3_chunks(world: &mut World, center: ChunkPos) {
    for dz in -1..=1 {
        for dx in -1..=1 {
            world.insert_chunk(
                ChunkPos::new(center.x + dx, center.z + dz),
                ChunkColumn::new(),
            );
        }
    }
}

#[test]
fn negative_coordinate_conversions_and_boundaries() {
    let cases = [
        // (block_x, expected_chunk_x, expected_local_x)
        (-17, -2, 15usize),
        (-16, -1, 0),
        (-15, -1, 1),
        (-1, -1, 15),
        (0, 0, 0),
        (15, 0, 15),
        (16, 1, 0),
        (17, 1, 1),
    ];

    for (x, cx, lx) in cases {
        let p = BlockPos::new(x, 0, x);
        assert_eq!(p.chunk_pos(), ChunkPos::new(cx, cx), "x={x}");
        let sp = p.section_pos();
        assert_eq!(sp, SectionPos::new(cx, 4, cx), "x={x}");
        let (rlx, rly, rlz) = p.local_coords();
        assert_eq!((rlx, rly, rlz), (lx, 0, lx), "x={x}");
        assert_eq!(BlockPos::from_section_local(sp, rlx, rly, rlz), p);
    }

    let y_cases = [
        (-65, -1, 15usize, false),
        (-64, 0, 0, true),
        (-49, 0, 15, true),
        (-48, 1, 0, true),
        (-17, 2, 15, true),
        (-16, 3, 0, true),
        (-1, 3, 15, true),
        (0, 4, 0, true),
        (15, 4, 15, true),
        (16, 5, 0, true),
        (191, 15, 15, true),
        (192, 16, 0, false),
    ];

    for (y, sy, ly, in_bounds) in y_cases {
        let p = BlockPos::new(-1, y, 16);
        assert_eq!(p.is_in_bounds(), in_bounds, "y={y}");
        let sp = p.section_pos();
        assert_eq!(sp.y, sy, "y={y}");
        assert_eq!(sp.is_in_bounds(), in_bounds, "y={y}");
        let (lx, rly, lz) = p.local_coords();
        assert_eq!(rly, ly, "y={y}");
        assert_eq!(BlockPos::from_section_local(sp, lx, rly, lz), p);
    }
}

#[test]
fn direction_invariants() {
    for (i, dir) in Direction::ALL.iter().copied().enumerate() {
        assert_eq!(dir.index(), i);
        assert_eq!(dir.opposite().opposite(), dir);
        let p = BlockPos::new(10, 20, 30);
        let step = p.offset(dir);
        assert_eq!(step.offset(dir.opposite()), p);
        let n = dir.normal();
        let o = dir.offset();
        assert_eq!((n[0], n[1], n[2]), o);
        assert_eq!(dir.face_mask().count_ones(), 1);
    }
}

#[test]
fn set_get_roundtrip_across_chunk_and_section_borders() {
    let reg = Registry::builtin();
    let mut world = World::new();
    load_3x3_chunks(&mut world, ChunkPos::new(0, 0));

    let samples = [
        (BlockPos::new(-16, MIN_Y, -16), builtin::BEDROCK),
        (BlockPos::new(-1, -1, -1), builtin::STONE),
        (BlockPos::new(0, 0, 0), builtin::GRASS_BLOCK),
        (BlockPos::new(15, 15, 15), builtin::OAK_PLANKS),
        (BlockPos::new(16, 16, 16), builtin::DIAMOND_ORE),
        (BlockPos::new(-1, MAX_Y, 16), builtin::GLOWSTONE),
    ];

    for (pos, id) in samples {
        let prev = world.set_block(pos, id, &reg).unwrap();
        assert_eq!(prev, BlockStateId::AIR);
    }
    for (pos, id) in samples {
        assert_eq!(world.get_block(pos), id, "mismatch at {pos}");
    }
}

#[test]
fn unloaded_and_out_of_bounds_errors_leave_state_unchanged() {
    let reg = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());

    // Reads from unloaded chunk or out-of-height return AIR and never panic.
    assert_eq!(
        world.get_block(BlockPos::new(500, 10, -500)),
        BlockStateId::AIR
    );
    assert_eq!(
        world.get_block(BlockPos::new(0, MIN_Y - 1, 0)),
        BlockStateId::AIR
    );
    assert_eq!(
        world.get_block(BlockPos::new(0, MAX_Y + 1, 0)),
        BlockStateId::AIR
    );

    let hash_before = world.world_hash();

    // Unloaded chunk error
    assert_eq!(
        world.set_block(BlockPos::new(16, 0, 0), builtin::STONE, &reg),
        Err(WorldError::ChunkUnloaded(ChunkPos::new(1, 0)))
    );

    // Out of height bounds errors
    assert_eq!(
        world.set_block(BlockPos::new(0, MIN_Y - 1, 0), builtin::STONE, &reg),
        Err(WorldError::OutOfHeightBounds { y: MIN_Y - 1 })
    );
    assert_eq!(
        world.set_block(BlockPos::new(0, MAX_Y + 1, 0), builtin::STONE, &reg),
        Err(WorldError::OutOfHeightBounds { y: MAX_Y + 1 })
    );

    // Unknown block state error
    let unknown = BlockStateId::new(9999);
    assert_eq!(
        world.set_block(BlockPos::new(0, 0, 0), unknown, &reg),
        Err(WorldError::UnknownBlockState(unknown))
    );

    // Light out-of-range error
    assert_eq!(
        world.set_sky_light(BlockPos::new(0, 0, 0), 16),
        Err(WorldError::LightLevelOutOfRange { level: 16 })
    );
    assert_eq!(
        world.set_block_light(BlockPos::new(0, 0, 0), 255),
        Err(WorldError::LightLevelOutOfRange { level: 255 })
    );

    assert_eq!(world.dirty_section_count(), 0);
    assert_eq!(world.world_hash(), hash_before);
}

#[test]
fn section_collapses_when_last_block_is_removed() {
    let reg = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());

    let p1 = BlockPos::new(2, 0, 3);
    let p2 = BlockPos::new(4, 5, 6);

    assert!(!world
        .get_chunk(ChunkPos::new(0, 0))
        .unwrap()
        .section(4)
        .unwrap()
        .has_block_storage());

    world.set_block(p1, builtin::STONE, &reg).unwrap();
    world.set_block(p2, builtin::DIRT, &reg).unwrap();
    {
        let sec = world
            .get_chunk(ChunkPos::new(0, 0))
            .unwrap()
            .section(4)
            .unwrap();
        assert!(sec.has_block_storage());
        assert_eq!(sec.non_air_count(), 2);
    }

    // Overwriting a non-air block with another non-air block keeps count at 2.
    world.set_block(p1, builtin::SAND, &reg).unwrap();
    assert_eq!(
        world
            .get_chunk(ChunkPos::new(0, 0))
            .unwrap()
            .section(4)
            .unwrap()
            .non_air_count(),
        2
    );

    world.set_block(p1, BlockStateId::AIR, &reg).unwrap();
    assert_eq!(
        world
            .get_chunk(ChunkPos::new(0, 0))
            .unwrap()
            .section(4)
            .unwrap()
            .non_air_count(),
        1
    );

    // Removing the last block collapses storage back to None.
    world.set_block(p2, BlockStateId::AIR, &reg).unwrap();
    let sec = world
        .get_chunk(ChunkPos::new(0, 0))
        .unwrap()
        .section(4)
        .unwrap();
    assert!(sec.is_empty());
    assert_eq!(sec.non_air_count(), 0);
    assert!(!sec.has_block_storage());
}

#[test]
fn heightmaps_rise_fall_and_match_recompute() {
    let reg = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());

    let col_motion = |w: &World| {
        w.get_chunk(ChunkPos::new(0, 0))
            .unwrap()
            .motion_blocking_height(3, 5)
    };
    let col_light = |w: &World| {
        w.get_chunk(ChunkPos::new(0, 0))
            .unwrap()
            .light_blocking_height(3, 5)
    };

    assert_eq!(col_motion(&world), EMPTY_HEIGHTMAP_VALUE);
    assert_eq!(col_light(&world), EMPTY_HEIGHTMAP_VALUE);

    // Place stone at y = -10 (both motion-blocking and light-blocking).
    world
        .set_block(BlockPos::new(3, -10, 5), builtin::STONE, &reg)
        .unwrap();
    assert_eq!(col_motion(&world), -10);
    assert_eq!(col_light(&world), -10);

    // Place glass at y = 20 (motion-blocking, NOT light-blocking).
    world
        .set_block(BlockPos::new(3, 20, 5), builtin::GLASS, &reg)
        .unwrap();
    assert_eq!(col_motion(&world), 20);
    assert_eq!(col_light(&world), -10);

    // Place torch at y = 50 (neither motion-blocking nor light-blocking).
    world
        .set_block(BlockPos::new(3, 50, 5), builtin::TORCH, &reg)
        .unwrap();
    assert_eq!(col_motion(&world), 20);
    assert_eq!(col_light(&world), -10);

    // Place water at y = 40 (both motion-blocking and light-blocking since opacity = 1).
    world
        .set_block(BlockPos::new(3, 40, 5), builtin::WATER, &reg)
        .unwrap();
    assert_eq!(col_motion(&world), 40);
    assert_eq!(col_light(&world), 40);

    // Remove water -> motion falls to glass (20), light falls to stone (-10).
    world
        .set_block(BlockPos::new(3, 40, 5), BlockStateId::AIR, &reg)
        .unwrap();
    assert_eq!(col_motion(&world), 20);
    assert_eq!(col_light(&world), -10);

    // Remove glass -> motion falls to stone (-10), light stays -10.
    world
        .set_block(BlockPos::new(3, 20, 5), BlockStateId::AIR, &reg)
        .unwrap();
    assert_eq!(col_motion(&world), -10);
    assert_eq!(col_light(&world), -10);

    // Remove stone -> both fall back to EMPTY_HEIGHTMAP_VALUE (-65).
    world
        .set_block(BlockPos::new(3, -10, 5), BlockStateId::AIR, &reg)
        .unwrap();
    assert_eq!(col_motion(&world), EMPTY_HEIGHTMAP_VALUE);
    assert_eq!(col_light(&world), EMPTY_HEIGHTMAP_VALUE);

    // Verify incremental heightmaps match full recompute_heightmaps.
    world
        .set_block(BlockPos::new(3, 0, 5), builtin::OAK_SLAB_BOTTOM, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(3, 64, 5), builtin::GLASS, &reg)
        .unwrap();
    let expected_motion = *world
        .get_chunk(ChunkPos::new(0, 0))
        .unwrap()
        .motion_blocking_map();
    let expected_light = *world
        .get_chunk(ChunkPos::new(0, 0))
        .unwrap()
        .light_blocking_map();

    world
        .get_chunk_mut(ChunkPos::new(0, 0))
        .unwrap()
        .recompute_heightmaps(&reg);
    assert_eq!(
        *world
            .get_chunk(ChunkPos::new(0, 0))
            .unwrap()
            .motion_blocking_map(),
        expected_motion
    );
    assert_eq!(
        *world
            .get_chunk(ChunkPos::new(0, 0))
            .unwrap()
            .light_blocking_map(),
        expected_light
    );
}

#[test]
fn dirty_sections_interior_face_edge_corner_and_bounds() {
    let reg = Registry::builtin();
    let mut world = World::new();
    load_3x3_chunks(&mut world, ChunkPos::new(0, 0));

    // 1. Interior block (lx=8, ly=8, lz=8) in section (0, 4, 0) -> 1 dirty section.
    world
        .set_block(BlockPos::new(8, 8, 8), builtin::STONE, &reg)
        .unwrap();
    assert_eq!(world.dirty_sections(), vec![SectionPos::new(0, 4, 0)]);
    assert_eq!(world.consume_dirty(), vec![SectionPos::new(0, 4, 0)]);
    assert_eq!(world.dirty_section_count(), 0);

    // 2. Face border (+X: lx=15, ly=8, lz=8) -> 2 dirty sections: (0,4,0) and (1,4,0).
    world
        .set_block(BlockPos::new(15, 8, 8), builtin::STONE, &reg)
        .unwrap();
    let mut expected = vec![SectionPos::new(0, 4, 0), SectionPos::new(1, 4, 0)];
    expected.sort();
    assert_eq!(world.consume_dirty(), expected);

    // 3. Edge border (-X, +Y: lx=0, ly=15, lz=8) -> 4 dirty sections.
    world
        .set_block(BlockPos::new(0, 15, 8), builtin::STONE, &reg)
        .unwrap();
    let mut expected_edge = vec![
        SectionPos::new(0, 4, 0),
        SectionPos::new(-1, 4, 0),
        SectionPos::new(0, 5, 0),
        SectionPos::new(-1, 5, 0),
    ];
    expected_edge.sort();
    assert_eq!(world.consume_dirty(), expected_edge);

    // 4. Corner border (lx=0, ly=0, lz=0 at world (0,0,0) -> section (0,4,0)) -> 8 dirty sections.
    world
        .set_block(BlockPos::new(0, 0, 0), builtin::STONE, &reg)
        .unwrap();
    let mut expected_corner = Vec::new();
    for dx in [-1, 0] {
        for dy in [-1, 0] {
            for dz in [-1, 0] {
                expected_corner.push(SectionPos::new(dx, 4 + dy, dz));
            }
        }
    }
    expected_corner.sort();
    let actual_corner = world.consume_dirty();
    assert_eq!(actual_corner.len(), 8);
    assert_eq!(actual_corner, expected_corner);

    // 5. World bottom corner (0, MIN_Y, 0) -> no section_y = -1 emitted (4 sections only).
    world
        .set_block(BlockPos::new(0, MIN_Y, 0), builtin::BEDROCK, &reg)
        .unwrap();
    let bottom_dirty = world.consume_dirty();
    assert_eq!(bottom_dirty.len(), 4);
    assert!(bottom_dirty.iter().all(|s| s.y == 0));

    // 6. World top corner (15, MAX_Y, 15) -> no section_y = 16 emitted (4 sections only).
    world
        .set_block(BlockPos::new(15, MAX_Y, 15), builtin::STONE, &reg)
        .unwrap();
    let top_dirty = world.consume_dirty();
    assert_eq!(top_dirty.len(), 4);
    assert!(top_dirty.iter().all(|s| s.y == 15));

    // 7. Unloaded neighbor chunk is not queued as dirty.
    let mut single_world = World::new();
    single_world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    single_world
        .set_block(BlockPos::new(15, 8, 8), builtin::STONE, &reg)
        .unwrap();
    assert_eq!(single_world.consume_dirty(), vec![SectionPos::new(0, 4, 0)]);
}

#[test]
fn nibble_light_packing_does_not_corrupt_neighbors_and_uniform_collapses() {
    let mut sec = ChunkSection::new();
    assert!(!sec.has_sky_light_storage());
    assert!(!sec.has_block_light_storage());

    // Fill uniform sky light 15 without allocating.
    sec.fill_sky_light(15).unwrap();
    assert!(!sec.has_sky_light_storage());
    assert_eq!(sec.get_sky_light(7, 8, 9), 15);

    // Writing the same uniform value does not allocate.
    assert_eq!(sec.set_sky_light(7, 8, 9, 15).unwrap(), 15);
    assert!(!sec.has_sky_light_storage());

    // Property-style loop: write distinct patterns to all 4,096 cells for both sky and block light.
    for y in 0..SECTION_SIZE {
        for z in 0..SECTION_SIZE {
            for x in 0..SECTION_SIZE {
                let sky = u8::try_from((x * 3 + y * 5 + z * 7) & 15).unwrap();
                let blk = u8::try_from((x * 11 + y * 13 + z * 17) & 15).unwrap();
                sec.set_sky_light(x, y, z, sky).unwrap();
                sec.set_block_light(x, y, z, blk).unwrap();
            }
        }
    }
    assert!(sec.has_sky_light_storage());
    assert!(sec.has_block_light_storage());

    for y in 0..SECTION_SIZE {
        for z in 0..SECTION_SIZE {
            for x in 0..SECTION_SIZE {
                let expected_sky = u8::try_from((x * 3 + y * 5 + z * 7) & 15).unwrap();
                let expected_blk = u8::try_from((x * 11 + y * 13 + z * 17) & 15).unwrap();
                assert_eq!(sec.get_sky_light(x, y, z), expected_sky);
                assert_eq!(sec.get_block_light(x, y, z), expected_blk);
            }
        }
    }

    // Re-filling collapses heap arrays back to None.
    sec.fill_sky_light(0).unwrap();
    sec.fill_block_light(0).unwrap();
    assert!(!sec.has_sky_light_storage());
    assert!(!sec.has_block_light_storage());
}

#[test]
fn snapshot_padding_matches_neighbors_and_defaults() {
    let reg = Registry::builtin();
    let mut world = World::new();

    // Load (0, 0), (1, 0), and (-1, -1); leave (-1, 0) and (0, -1) unloaded.
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    world.insert_chunk(ChunkPos::new(1, 0), ChunkColumn::new());
    world.insert_chunk(ChunkPos::new(-1, -1), ChunkColumn::new());

    // Interior block in (0, 0, 0) section (0, 0, 0) -> world Y = -64..=-49
    world
        .set_block(BlockPos::new(2, MIN_Y + 3, 4), builtin::STONE, &reg)
        .unwrap();
    world
        .set_sky_light(BlockPos::new(2, MIN_Y + 3, 4), 9)
        .unwrap();
    world
        .set_block_light(BlockPos::new(2, MIN_Y + 3, 4), 12)
        .unwrap();

    // Face neighbor in (+1, 0) at world (16, MIN_Y, 0) -> snapshot (16, 0, 0)
    world
        .set_block(BlockPos::new(16, MIN_Y, 0), builtin::GOLD_ORE, &reg)
        .unwrap();
    world.set_sky_light(BlockPos::new(16, MIN_Y, 0), 6).unwrap();
    world
        .set_block_light(BlockPos::new(16, MIN_Y, 0), 14)
        .unwrap();

    // Diagonal corner neighbor in (-1, -1) at world (-1, MIN_Y + 16, -1) -> snapshot (-1, 16, -1)
    world
        .set_block(
            BlockPos::new(-1, MIN_Y + 16, -1),
            builtin::DIAMOND_ORE,
            &reg,
        )
        .unwrap();
    world
        .set_sky_light(BlockPos::new(-1, MIN_Y + 16, -1), 11)
        .unwrap();
    world
        .set_block_light(BlockPos::new(-1, MIN_Y + 16, -1), 7)
        .unwrap();

    // Build bottom section snapshot (0, 0, 0).
    let snap_bottom = world
        .build_section_snapshot(SectionPos::new(0, 0, 0))
        .unwrap();
    assert_eq!(snap_bottom.pos(), SectionPos::new(0, 0, 0));

    // Interior check
    assert_eq!(snap_bottom.get_block(2, 3, 4), builtin::STONE);
    assert_eq!(snap_bottom.get_sky_light(2, 3, 4), 9);
    assert_eq!(snap_bottom.get_block_light(2, 3, 4), 12);

    // Loaded +X neighbor check
    assert_eq!(snap_bottom.get_block(16, 0, 0), builtin::GOLD_ORE);
    assert_eq!(snap_bottom.get_sky_light(16, 0, 0), 6);
    assert_eq!(snap_bottom.get_block_light(16, 0, 0), 14);

    // Loaded diagonal corner neighbor (-1, 16, -1) check
    assert_eq!(snap_bottom.get_block(-1, 16, -1), builtin::DIAMOND_ORE);
    assert_eq!(snap_bottom.get_sky_light(-1, 16, -1), 11);
    assert_eq!(snap_bottom.get_block_light(-1, 16, -1), 7);

    // Unloaded -X neighbor chunk (-1, 0): AIR, UNLOADED_SKY_LIGHT (15), UNLOADED_BLOCK_LIGHT (0)
    assert_eq!(snap_bottom.get_block(-1, 5, 5), BlockStateId::AIR);
    assert_eq!(snap_bottom.get_sky_light(-1, 5, 5), UNLOADED_SKY_LIGHT);
    assert_eq!(snap_bottom.get_block_light(-1, 5, 5), UNLOADED_BLOCK_LIGHT);

    // Below MIN_Y (ly = -1 in section 0): AIR, BELOW_WORLD_SKY_LIGHT (0), block light 0
    assert_eq!(snap_bottom.get_block(5, -1, 5), BlockStateId::AIR);
    assert_eq!(snap_bottom.get_sky_light(5, -1, 5), BELOW_WORLD_SKY_LIGHT);
    assert_eq!(snap_bottom.get_block_light(5, -1, 5), 0);

    // Above MAX_Y (ly = 16 in section 15): AIR, ABOVE_WORLD_SKY_LIGHT (15), block light 0
    let snap_top = world
        .build_section_snapshot(SectionPos::new(0, 15, 0))
        .unwrap();
    assert_eq!(snap_top.get_block(5, 16, 5), BlockStateId::AIR);
    assert_eq!(snap_top.get_sky_light(5, 16, 5), ABOVE_WORLD_SKY_LIGHT);
    assert_eq!(snap_top.get_block_light(5, 16, 5), 0);

    // Checked out-of-range access returns None
    assert_eq!(snap_top.try_get_block(-2, 0, 0), None);
    assert_eq!(snap_top.try_get_sky_light(0, 17, 0), None);
    assert_eq!(snap_top.try_get_block_light(0, 0, 17), None);
}

#[test]
fn world_hash_is_insertion_order_independent_and_change_sensitive() {
    let reg = Registry::builtin();

    let mut w1 = World::new();
    let mut w2 = World::new();

    let order1 = [
        ChunkPos::new(-1, 0),
        ChunkPos::new(0, 0),
        ChunkPos::new(1, -1),
        ChunkPos::new(0, 1),
    ];
    let order2 = [
        ChunkPos::new(0, 1),
        ChunkPos::new(1, -1),
        ChunkPos::new(-1, 0),
        ChunkPos::new(0, 0),
    ];

    for cp in order1 {
        w1.insert_chunk(cp, ChunkColumn::new());
    }
    for cp in order2 {
        w2.insert_chunk(cp, ChunkColumn::new());
    }

    let edits = [
        (BlockPos::new(-10, 5, 3), builtin::STONE),
        (BlockPos::new(0, 0, 0), builtin::GRASS_BLOCK),
        (BlockPos::new(18, -20, -5), builtin::TORCH),
        (BlockPos::new(7, 100, 20), builtin::WATER),
    ];
    for &(pos, id) in &edits {
        w1.set_block(pos, id, &reg).unwrap();
    }
    for &(pos, id) in edits.iter().rev() {
        w2.set_block(pos, id, &reg).unwrap();
    }

    w1.set_sky_light(BlockPos::new(0, 1, 0), 12).unwrap();
    w2.set_sky_light(BlockPos::new(0, 1, 0), 12).unwrap();
    w1.set_block_light(BlockPos::new(18, -20, -5), 14).unwrap();
    w2.set_block_light(BlockPos::new(18, -20, -5), 14).unwrap();

    let base_hash = w1.world_hash();
    assert_eq!(base_hash, w2.world_hash());

    // Changing a block changes the hash.
    w2.set_block(BlockPos::new(0, 0, 0), builtin::DIRT, &reg)
        .unwrap();
    assert_ne!(w2.world_hash(), base_hash);
    w2.set_block(BlockPos::new(0, 0, 0), builtin::GRASS_BLOCK, &reg)
        .unwrap();
    assert_eq!(w2.world_hash(), base_hash);

    // Changing sky light changes the hash.
    w2.set_sky_light(BlockPos::new(0, 1, 0), 11).unwrap();
    assert_ne!(w2.world_hash(), base_hash);
    w2.set_sky_light(BlockPos::new(0, 1, 0), 12).unwrap();
    assert_eq!(w2.world_hash(), base_hash);

    // Changing block light changes the hash.
    w2.set_block_light(BlockPos::new(18, -20, -5), 13).unwrap();
    assert_ne!(w2.world_hash(), base_hash);
}

#[test]
fn memory_accounting_matches_allocated_sections() {
    let mut sec = ChunkSection::new();
    assert_eq!(sec.heap_bytes(), 0);
    assert_eq!(sec.memory_bytes(), size_of::<ChunkSection>());

    sec.set_block(0, 0, 0, builtin::STONE);
    assert_eq!(sec.heap_bytes(), SECTION_VOLUME * size_of::<u16>());

    sec.set_sky_light(0, 0, 0, 15).unwrap();
    assert_eq!(
        sec.heap_bytes(),
        SECTION_VOLUME * size_of::<u16>() + NIBBLE_ARRAY_LEN
    );

    sec.set_block_light(0, 0, 0, 10).unwrap();
    assert_eq!(
        sec.heap_bytes(),
        SECTION_VOLUME * size_of::<u16>() + 2 * NIBBLE_ARRAY_LEN
    );

    // Collapsing block storage reduces heap_bytes by exactly 8192.
    sec.set_block(0, 0, 0, BlockStateId::AIR);
    assert_eq!(sec.heap_bytes(), 2 * NIBBLE_ARRAY_LEN);

    let reg = Registry::builtin();
    let mut world = World::new();
    let empty_bytes = world.memory_bytes();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    let one_empty_chunk_bytes = world.memory_bytes();
    assert!(one_empty_chunk_bytes > empty_bytes);

    world
        .set_block(BlockPos::new(1, 1, 1), builtin::STONE, &reg)
        .unwrap();
    let after_one_block = world.memory_bytes();
    assert!(after_one_block >= one_empty_chunk_bytes + SECTION_VOLUME * size_of::<u16>());
}

#[test]
fn property_full_section_pattern_and_index_bijection() {
    let mut seen_sec = vec![false; SECTION_VOLUME];
    for y in 0..SECTION_SIZE {
        for z in 0..SECTION_SIZE {
            for x in 0..SECTION_SIZE {
                let idx = section_index(x, y, z);
                assert!(!seen_sec[idx], "duplicate section_index at ({x},{y},{z})");
                seen_sec[idx] = true;
            }
        }
    }
    assert!(seen_sec.into_iter().all(|v| v));

    let mut seen_col = vec![false; 256];
    for z in 0..SECTION_SIZE {
        for x in 0..SECTION_SIZE {
            let idx = column_index(x, z);
            assert!(!seen_col[idx]);
            seen_col[idx] = true;
        }
    }
    assert!(seen_col.into_iter().all(|v| v));

    let mut seen_snap = vec![false; 18 * 18 * 18];
    for ly in -1..=16_i32 {
        for lz in -1..=16_i32 {
            for lx in -1..=16_i32 {
                let idx = snapshot_index(lx, ly, lz);
                assert!(!seen_snap[idx]);
                seen_snap[idx] = true;
            }
        }
    }
    assert!(seen_snap.into_iter().all(|v| v));

    // Fill a whole section with a deterministic non-air pattern and verify every cell.
    let reg = Registry::builtin();
    let mut sec = ChunkSection::new();
    let count = u16::try_from(reg.len()).unwrap();
    for y in 0..SECTION_SIZE {
        for z in 0..SECTION_SIZE {
            for x in 0..SECTION_SIZE {
                let raw = 1 + (u16::try_from(x * 7 + y * 13 + z * 19).unwrap() % (count - 1));
                sec.set_block(x, y, z, BlockStateId::new(raw));
            }
        }
    }
    assert_eq!(sec.non_air_count(), u16::try_from(SECTION_VOLUME).unwrap());

    for y in 0..SECTION_SIZE {
        for z in 0..SECTION_SIZE {
            for x in 0..SECTION_SIZE {
                let raw = 1 + (u16::try_from(x * 7 + y * 13 + z * 19).unwrap() % (count - 1));
                assert_eq!(sec.get_block(x, y, z), BlockStateId::new(raw));
            }
        }
    }
}
#[test]
fn chunk_section_and_column_partial_eq_are_logical() {
    let mut a = ChunkSection::new();
    let mut b = ChunkSection::new();
    assert_eq!(a, b);

    // Allocate sky light in `b`, then return the cell to 0 -> still logically equal to collapsed `a`.
    b.set_sky_light(3, 4, 5, 11).unwrap();
    assert_ne!(a, b);
    b.set_sky_light(3, 4, 5, 0).unwrap();
    assert!(b.has_sky_light_storage());
    assert!(!a.has_sky_light_storage());
    assert_eq!(a, b);
    assert_eq!(b, a);

    // Uniform-15 collapsed vs allocated all-15.
    a.fill_sky_light(15).unwrap();
    for y in 0..SECTION_SIZE {
        for z in 0..SECTION_SIZE {
            for x in 0..SECTION_SIZE {
                b.set_sky_light(x, y, z, 15).unwrap();
            }
        }
    }
    assert!(!a.has_sky_light_storage());
    assert!(b.has_sky_light_storage());
    assert_eq!(a, b);
    assert_eq!(b, a);

    // Two allocated sections with identical block-light arrays but different dead uniform fields.
    let mut c = ChunkSection::new();
    let mut d = ChunkSection::new();
    c.fill_block_light(0).unwrap();
    c.set_block_light(0, 0, 0, 9).unwrap();

    d.fill_block_light(15).unwrap();
    for y in 0..SECTION_SIZE {
        for z in 0..SECTION_SIZE {
            for x in 0..SECTION_SIZE {
                let val = if (x, y, z) == (0, 0, 0) { 9 } else { 0 };
                d.set_block_light(x, y, z, val).unwrap();
            }
        }
    }
    assert_eq!(c.block_light_uniform(), 0);
    assert_eq!(d.block_light_uniform(), 15);
    assert_eq!(c, d);

    // Transitive ChunkColumn equality.
    let mut col1 = ChunkColumn::new();
    let mut col2 = ChunkColumn::new();
    col2.set_sky_light(1, 0, 1, 7).unwrap();
    col2.set_sky_light(1, 0, 1, 0).unwrap();
    assert_eq!(col1, col2);
    col1.set_sky_light(1, 0, 1, 1).unwrap();
    assert_ne!(col1, col2);
}

#[test]
fn extreme_i32_coordinates_do_not_overflow() {
    // BlockPos::section_pos and local_coords must never overflow even at i32::MAX / i32::MIN.
    let max_pos = BlockPos::new(i32::MAX, i32::MAX, i32::MAX);
    assert_eq!(max_pos.local_coords(), (15, 15, 15));
    assert_eq!(max_pos.section_pos().y, i32::MAX.div_euclid(16) + 4);

    let min_pos = BlockPos::new(i32::MIN, i32::MIN, i32::MIN);
    assert_eq!(min_pos.local_coords(), (0, 0, 0));
    assert_eq!(min_pos.section_pos().y, i32::MIN.div_euclid(16) + 4);

    // checked_offset detects overflow in every direction.
    assert_eq!(max_pos.checked_offset(Direction::East), None);
    assert_eq!(max_pos.checked_offset(Direction::Up), None);
    assert_eq!(max_pos.checked_offset(Direction::South), None);
    assert_eq!(min_pos.checked_offset(Direction::West), None);
    assert_eq!(min_pos.checked_offset(Direction::Down), None);
    assert_eq!(min_pos.checked_offset(Direction::North), None);
    assert!(BlockPos::new(0, MAX_Y, 0)
        .checked_offset(Direction::Up)
        .is_some());

    // Chunks at extreme ChunkPos bounds must not panic on border edits or snapshots.
    let reg = Registry::builtin();
    let mut world = World::new();
    let extreme_cp = ChunkPos::new(i32::MAX, i32::MIN);
    world.insert_chunk(extreme_cp, ChunkColumn::new());
    // Manually edit via section_mut + snapshot/fill at extreme chunk pos (block coords would overflow i32*16).
    world
        .fill_section_sky_light(extreme_cp.section_pos(4), 12)
        .unwrap();
    let snap = world
        .build_section_snapshot(extreme_cp.section_pos(4))
        .unwrap();
    assert_eq!(snap.get_sky_light(0, 0, 0), 12);
    assert_eq!(snap.get_sky_light(16, 0, 0), UNLOADED_SKY_LIGHT);
    assert_eq!(snap.get_sky_light(0, 0, -1), UNLOADED_SKY_LIGHT);
    let _ = reg;
}

#[test]
fn light_setter_error_precedence_and_noop_dirty() {
    let reg = Registry::builtin();
    let mut world = World::new();
    load_3x3_chunks(&mut world, ChunkPos::new(0, 0));

    // Invalid light level on an unloaded chunk returns LightLevelOutOfRange (before ChunkUnloaded).
    assert_eq!(
        world.set_sky_light(BlockPos::new(1000, 0, 1000), 16),
        Err(WorldError::LightLevelOutOfRange { level: 16 })
    );
    assert_eq!(
        world.set_block_light(BlockPos::new(1000, 0, 1000), 20),
        Err(WorldError::LightLevelOutOfRange { level: 20 })
    );
    // Out-of-height takes precedence over invalid light level and unloaded chunk.
    assert_eq!(
        world.set_sky_light(BlockPos::new(1000, MAX_Y + 1, 1000), 99),
        Err(WorldError::OutOfHeightBounds { y: MAX_Y + 1 })
    );
    assert_eq!(world.dirty_section_count(), 0);

    // No-op writes (same value) must not dirty any section.
    assert_eq!(
        world
            .set_block(BlockPos::new(0, 0, 0), BlockStateId::AIR, &reg)
            .unwrap(),
        BlockStateId::AIR
    );
    assert_eq!(world.set_sky_light(BlockPos::new(0, 0, 0), 0).unwrap(), 0);
    assert_eq!(world.set_block_light(BlockPos::new(0, 0, 0), 0).unwrap(), 0);
    assert_eq!(world.dirty_section_count(), 0);

    // Corner light edit at (0, 0, 0) dirties all 8 surrounding sections.
    assert_eq!(world.set_sky_light(BlockPos::new(0, 0, 0), 10).unwrap(), 0);
    assert_eq!(world.consume_dirty().len(), 8);

    assert_eq!(
        world
            .set_block_light(BlockPos::new(15, 15, 15), 14)
            .unwrap(),
        0
    );
    assert_eq!(world.consume_dirty().len(), 8);
}

#[test]
fn fill_section_light_dirty_propagation_and_noop() {
    let mut world = World::new();
    load_3x3_chunks(&mut world, ChunkPos::new(0, 0));

    // Error paths leave state and dirty set unchanged.
    assert_eq!(
        world.fill_section_sky_light(SectionPos::new(0, -1, 0), 15),
        Err(WorldError::SectionYOutOfBounds { section_y: -1 })
    );
    assert_eq!(
        world.fill_section_sky_light(SectionPos::new(0, 16, 0), 15),
        Err(WorldError::SectionYOutOfBounds { section_y: 16 })
    );
    assert_eq!(
        world.fill_section_sky_light(SectionPos::new(99, 4, 99), 16),
        Err(WorldError::LightLevelOutOfRange { level: 16 })
    );
    assert_eq!(
        world.fill_section_block_light(SectionPos::new(99, 4, 99), 8),
        Err(WorldError::ChunkUnloaded(ChunkPos::new(99, 99)))
    );
    assert_eq!(world.dirty_section_count(), 0);

    // No-op fill (already uniform 0) marks 0 sections dirty.
    world
        .fill_section_sky_light(SectionPos::new(0, 4, 0), 0)
        .unwrap();
    world
        .fill_section_block_light(SectionPos::new(0, 4, 0), 0)
        .unwrap();
    assert_eq!(world.dirty_section_count(), 0);

    // Changing uniform sky light to 15 in interior section (0, 4, 0) dirties all 27 3x3x3 sections.
    world
        .fill_section_sky_light(SectionPos::new(0, 4, 0), 15)
        .unwrap();
    assert_eq!(world.consume_dirty().len(), 27);
    assert!(!world
        .get_chunk(ChunkPos::new(0, 0))
        .unwrap()
        .section(4)
        .unwrap()
        .has_sky_light_storage());

    // Bottom section (0, 0, 0) has no y = -1 neighbors -> 18 dirty sections.
    world
        .fill_section_block_light(SectionPos::new(0, 0, 0), 9)
        .unwrap();
    let dirty_bottom = world.consume_dirty();
    assert_eq!(dirty_bottom.len(), 18);
    assert!(dirty_bottom.iter().all(|s| s.y == 0 || s.y == 1));
}

#[test]
fn remove_chunk_insert_replace_and_manual_dirty() {
    let reg = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    world.insert_chunk(ChunkPos::new(2, 0), ChunkColumn::new());

    world
        .set_block(BlockPos::new(5, 5, 5), builtin::STONE, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(37, 5, 5), builtin::DIRT, &reg)
        .unwrap();
    assert!(world.is_section_dirty(SectionPos::new(0, 4, 0)));
    assert!(world.is_section_dirty(SectionPos::new(2, 4, 0)));

    // Removing (0, 0) clears its dirty entries without touching (2, 0).
    let removed = world.remove_chunk(ChunkPos::new(0, 0));
    assert!(removed.is_some());
    assert!(!world.contains_chunk(ChunkPos::new(0, 0)));
    assert!(!world.is_section_dirty(SectionPos::new(0, 4, 0)));
    assert!(world.is_section_dirty(SectionPos::new(2, 4, 0)));
    assert_eq!(world.remove_chunk(ChunkPos::new(0, 0)), None);

    // Replacing (2, 0) returns the previous column.
    let prev = world.insert_chunk(ChunkPos::new(2, 0), ChunkColumn::new());
    assert!(prev.is_some());
    assert_eq!(prev.unwrap().get_block(5, 5, 5), builtin::DIRT);
    assert_eq!(world.get_block(BlockPos::new(37, 5, 5)), BlockStateId::AIR);

    // Manual dirty marking ignores unloaded chunks and out-of-bounds sections.
    let _ = world.consume_dirty();
    world.mark_section_dirty(SectionPos::new(99, 4, 0));
    world.mark_section_dirty(SectionPos::new(2, -1, 0));
    world.mark_section_dirty(SectionPos::new(2, 16, 0));
    world.mark_chunk_dirty(ChunkPos::new(99, 0));
    assert_eq!(world.dirty_section_count(), 0);

    world.mark_chunk_dirty(ChunkPos::new(2, 0));
    assert_eq!(world.dirty_section_count(), 16);
    assert_eq!(world.sorted_chunk_positions(), vec![ChunkPos::new(2, 0)]);
}

#[test]
fn snapshot_uniform_neighbor_light_errors_and_full_equivalence() {
    let reg = Registry::builtin();
    let mut world = World::new();
    load_3x3_chunks(&mut world, ChunkPos::new(0, 0));

    // Error paths.
    assert_eq!(
        world.build_section_snapshot(SectionPos::new(0, -1, 0)),
        Err(WorldError::SectionYOutOfBounds { section_y: -1 })
    );
    assert_eq!(
        world.build_section_snapshot(SectionPos::new(0, 16, 0)),
        Err(WorldError::SectionYOutOfBounds { section_y: 16 })
    );
    assert_eq!(
        world.build_section_snapshot(SectionPos::new(5, 4, 5)),
        Err(WorldError::ChunkUnloaded(ChunkPos::new(5, 5)))
    );

    // Populate uniform light in neighbors + mixed allocated light and blocks across borders.
    world
        .fill_section_sky_light(SectionPos::new(0, 5, 0), 15)
        .unwrap();
    world
        .fill_section_block_light(SectionPos::new(-1, 4, 0), 11)
        .unwrap();
    world
        .fill_section_sky_light(SectionPos::new(1, 3, -1), 7)
        .unwrap();
    world
        .set_block(BlockPos::new(0, 0, 0), builtin::STONE, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(16, 15, 16), builtin::GLOWSTONE, &reg)
        .unwrap();
    world.set_sky_light(BlockPos::new(7, 8, 9), 13).unwrap();
    world.set_block_light(BlockPos::new(-1, 2, 15), 6).unwrap();

    // Unload one corner chunk to also exercise unloaded padding alongside loaded uniform neighbors.
    world.remove_chunk(ChunkPos::new(1, 1));

    let sec_pos = SectionPos::new(0, 4, 0);
    let snap = world.build_section_snapshot(sec_pos).unwrap();
    let origin = sec_pos.min_block_pos();

    // Exhaustively verify all 5,832 cells match direct World reads.
    for ly in -1..=16_i32 {
        for lz in -1..=16_i32 {
            for lx in -1..=16_i32 {
                let wp = BlockPos::new(origin.x + lx, origin.y + ly, origin.z + lz);
                assert_eq!(
                    snap.get_block(lx, ly, lz),
                    world.get_block(wp),
                    "block mismatch at ({lx},{ly},{lz})"
                );
                assert_eq!(
                    snap.get_sky_light(lx, ly, lz),
                    world.get_sky_light(wp),
                    "sky mismatch at ({lx},{ly},{lz})"
                );
                assert_eq!(
                    snap.get_block_light(lx, ly, lz),
                    world.get_block_light(wp),
                    "blk mismatch at ({lx},{ly},{lz})"
                );
            }
        }
    }
}

#[test]
fn world_hash_logical_equivalence_and_dirty_independence() {
    let reg = Registry::builtin();
    let mut w_collapsed = World::new();
    let mut w_allocated = World::new();
    w_collapsed.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    w_allocated.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());

    // Allocate sky light = 0 in w_allocated via set+reset, and sky light = 15 in section 5.
    w_allocated
        .set_sky_light(BlockPos::new(1, 0, 1), 9)
        .unwrap();
    w_allocated
        .set_sky_light(BlockPos::new(1, 0, 1), 0)
        .unwrap();

    w_collapsed
        .fill_section_sky_light(SectionPos::new(0, 5, 0), 15)
        .unwrap();
    for y in 16..32 {
        for z in 0..16 {
            for x in 0..16 {
                w_allocated
                    .set_sky_light(BlockPos::new(x, y, z), 15)
                    .unwrap();
            }
        }
    }
    assert!(!w_collapsed
        .get_chunk(ChunkPos::new(0, 0))
        .unwrap()
        .section(5)
        .unwrap()
        .has_sky_light_storage());
    assert!(w_allocated
        .get_chunk(ChunkPos::new(0, 0))
        .unwrap()
        .section(5)
        .unwrap()
        .has_sky_light_storage());

    // Different dirty states must not affect world_hash.
    let _ = w_collapsed.consume_dirty();
    assert_eq!(w_collapsed.world_hash(), w_allocated.world_hash());

    // Place and remove a block in w_allocated -> collapses back and matches.
    w_allocated
        .set_block(BlockPos::new(3, 3, 3), builtin::STONE, &reg)
        .unwrap();
    assert_ne!(w_collapsed.world_hash(), w_allocated.world_hash());
    w_allocated
        .set_block(BlockPos::new(3, 3, 3), BlockStateId::AIR, &reg)
        .unwrap();
    assert_eq!(w_collapsed.world_hash(), w_allocated.world_hash());
}

#[test]
fn column_direct_errors_out_of_bounds_and_heightmap_edges() {
    let reg = Registry::builtin();
    let mut col = ChunkColumn::new();

    // Out-of-height read defaults.
    assert_eq!(col.get_block(0, MIN_Y - 1, 0), BlockStateId::AIR);
    assert_eq!(col.get_block(0, MAX_Y + 1, 0), BlockStateId::AIR);
    assert_eq!(col.get_sky_light(0, MIN_Y - 1, 0), BELOW_WORLD_SKY_LIGHT);
    assert_eq!(col.get_sky_light(0, MAX_Y + 1, 0), ABOVE_WORLD_SKY_LIGHT);
    assert_eq!(col.get_block_light(0, MIN_Y - 1, 0), UNLOADED_BLOCK_LIGHT);
    assert_eq!(col.get_block_light(0, MAX_Y + 1, 0), UNLOADED_BLOCK_LIGHT);

    // Column setter errors.
    assert_eq!(
        col.set_block(16, 0, 0, builtin::STONE, &reg),
        Err(WorldError::LocalCoordOutOfBounds { x: 16, y: 0, z: 0 })
    );
    assert_eq!(
        col.set_block(0, MIN_Y - 1, 0, builtin::STONE, &reg),
        Err(WorldError::OutOfHeightBounds { y: MIN_Y - 1 })
    );
    assert_eq!(
        col.set_block(0, 0, 0, BlockStateId::new(60000), &reg),
        Err(WorldError::UnknownBlockState(BlockStateId::new(60000)))
    );
    assert_eq!(
        col.set_sky_light(0, 0, 16, 5),
        Err(WorldError::LocalCoordOutOfBounds { x: 0, y: 0, z: 16 })
    );
    assert_eq!(
        col.set_block_light(0, MAX_Y + 1, 0, 5),
        Err(WorldError::OutOfHeightBounds { y: MAX_Y + 1 })
    );

    // Heightmap edge at MIN_Y and MAX_Y + slab light-blocking via face_occlusion.
    col.set_block(0, MIN_Y, 0, builtin::BEDROCK, &reg).unwrap();
    assert_eq!(col.motion_blocking_height(0, 0), -64);
    assert_eq!(col.light_blocking_height(0, 0), -64);

    col.set_block(0, MAX_Y, 0, builtin::OAK_SLAB_BOTTOM, &reg)
        .unwrap();
    assert_eq!(col.motion_blocking_height(0, 0), 191);
    assert_eq!(col.light_blocking_height(0, 0), 191);

    col.set_block(0, MAX_Y, 0, BlockStateId::AIR, &reg).unwrap();
    assert_eq!(col.motion_blocking_height(0, 0), -64);
    assert_eq!(col.light_blocking_height(0, 0), -64);

    // Direct section_mut edit followed by recompute_heightmaps.
    col.section_mut(10)
        .unwrap()
        .set_block(7, 3, 9, builtin::GLASS);
    col.section_mut(5)
        .unwrap()
        .set_block(7, 2, 9, builtin::OAK_LEAVES);
    col.recompute_heightmaps(&reg);
    assert_eq!(
        i32::from(col.motion_blocking_height(7, 9)),
        MIN_Y + 10 * 16 + 3
    );
    assert_eq!(
        i32::from(col.light_blocking_height(7, 9)),
        MIN_Y + 5 * 16 + 2
    );
    assert_eq!(col.non_empty_section_count(), 3);
}

#[test]
fn display_defaults_error_trait_and_documented_type_sizes() {
    let errors = [
        WorldError::OutOfHeightBounds { y: 200 },
        WorldError::SectionYOutOfBounds { section_y: 16 },
        WorldError::ChunkUnloaded(ChunkPos::new(-1, 2)),
        WorldError::UnknownBlockState(BlockStateId::new(99)),
        WorldError::LightLevelOutOfRange { level: 16 },
        WorldError::LocalCoordOutOfBounds { x: 16, y: 0, z: 0 },
    ];
    for err in &errors {
        assert_ne!(err.to_string(), "");
        let dyn_err: &dyn std::error::Error = err;
        assert!(dyn_err.source().is_none());
    }

    assert_eq!(BlockPos::default().to_string(), "(0, 0, 0)");
    assert_eq!(ChunkPos::default().to_string(), "Chunk(0, 0)");
    assert_eq!(SectionPos::default().to_string(), "Section(0, 0, 0)");
    assert!(ChunkSection::default().is_empty());
    assert_eq!(ChunkColumn::default().non_empty_section_count(), 0);
    assert_eq!(World::default().loaded_chunk_count(), 0);

    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    let snap = world
        .build_section_snapshot(SectionPos::new(0, 0, 0))
        .unwrap();
    assert_eq!(
        snap.memory_bytes(),
        size_of::<zc_world::SectionSnapshot>() + 5832 * 4
    );

    // Pin documented struct sizes on 64-bit targets.
    assert_eq!(size_of::<Direction>(), 1);
    assert_eq!(size_of::<ChunkPos>(), 8);
    assert_eq!(size_of::<BlockPos>(), 12);
    assert_eq!(size_of::<SectionPos>(), 12);
    if size_of::<usize>() == 8 {
        assert_eq!(size_of::<ChunkSection>(), 32);
        assert_eq!(size_of::<ChunkColumn>(), 1536);
        assert_eq!(size_of::<zc_world::SectionSnapshot>(), 40);
        assert_eq!(size_of::<World>(), 80);
    }
}

#[test]
#[should_panic(expected = "section_index")]
fn section_index_panics_out_of_bounds() {
    let _ = section_index(16, 0, 0);
}

#[test]
#[should_panic(expected = "column_index")]
fn column_index_panics_out_of_bounds() {
    let _ = column_index(0, 16);
}

#[test]
#[should_panic(expected = "snapshot_index")]
fn snapshot_index_panics_out_of_bounds() {
    let _ = snapshot_index(-2, 0, 0);
}

#[test]
#[should_panic(expected = "section-local")]
fn from_section_local_panics_out_of_bounds() {
    let _ = BlockPos::from_section_local(SectionPos::new(0, 0, 0), 0, 16, 0);
}
