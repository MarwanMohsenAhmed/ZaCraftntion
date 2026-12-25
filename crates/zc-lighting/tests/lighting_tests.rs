//! Integration test suite for `zc-lighting` covering all 12 R1 fixtures plus edge cases.

use zc_lighting::{LightEngine, LightStats};
use zc_registry::{
    builtin, face_mask, BlockDef, BlockShape, BlockStateId, Registry, RenderLayer, ToolTag,
};
use zc_world::{
    BlockPos, ChunkColumn, ChunkPos, SectionPos, World, MAX_Y, MIN_Y, SECTION_COUNT, SECTION_SIZE,
};

fn new_world_with_chunks(chunks: &[ChunkPos]) -> World {
    let mut world = World::new();
    for &cpos in chunks {
        world.insert_chunk(cpos, ChunkColumn::new());
    }
    world
}

fn edit_and_update(
    world: &mut World,
    registry: &Registry,
    engine: &mut LightEngine,
    pos: BlockPos,
    new_id: BlockStateId,
) {
    let old_id = world.set_block(pos, new_id, registry).expect("valid edit");
    engine.on_block_changed(world, registry, pos, old_id, new_id);
}

fn assert_worlds_light_equal(a: &World, b: &World, chunks: &[ChunkPos], context: &str) {
    for &cpos in chunks {
        let base_x = cpos.min_block_x();
        let base_z = cpos.min_block_z();
        for sy in 0..i32::try_from(SECTION_COUNT).unwrap() {
            let min_y = MIN_Y + sy * i32::try_from(SECTION_SIZE).unwrap();
            for ly in 0..i32::try_from(SECTION_SIZE).unwrap() {
                let y = min_y + ly;
                for lz in 0..i32::try_from(SECTION_SIZE).unwrap() {
                    for lx in 0..i32::try_from(SECTION_SIZE).unwrap() {
                        let pos = BlockPos::new(base_x + lx, y, base_z + lz);
                        let sky_a = a.get_sky_light(pos);
                        let sky_b = b.get_sky_light(pos);
                        assert_eq!(
                            sky_a, sky_b,
                            "{context}: sky mismatch at {pos} (incremental={sky_a}, full={sky_b})"
                        );
                        let blk_a = a.get_block_light(pos);
                        let blk_b = b.get_block_light(pos);
                        assert_eq!(
                            blk_a, blk_b,
                            "{context}: block mismatch at {pos} (incremental={blk_a}, full={blk_b})"
                        );
                    }
                }
            }
        }
    }
}

/// Fixture 1: Open sky over flat stone ground, plus open-sky fast-path verification.
#[test]
fn fixture_01_open_sky_and_fast_path() {
    let reg = Registry::builtin();
    let cpos = ChunkPos::new(0, 0);
    let mut world = new_world_with_chunks(&[cpos]);
    let mut engine = LightEngine::new();

    // Stone floor at y = 0 across the whole chunk.
    for z in 0..16 {
        for x in 0..16 {
            world
                .set_block(BlockPos::new(x, 0, z), builtin::STONE, &reg)
                .unwrap();
        }
    }

    let stats = engine.relight_chunk(&mut world, &reg, cpos);

    // Every air cell above y = 0 must be sky = 15; stone at y = 0 must be sky = 0, block = 0.
    for z in 0..16 {
        for x in 0..16 {
            assert_eq!(world.get_sky_light(BlockPos::new(x, 0, z)), 0);
            assert_eq!(world.get_block_light(BlockPos::new(x, 0, z)), 0);
            for y in 1..=MAX_Y {
                assert_eq!(world.get_sky_light(BlockPos::new(x, y, z)), 15);
                assert_eq!(world.get_block_light(BlockPos::new(x, y, z)), 0);
            }
            for y in MIN_Y..0 {
                assert_eq!(world.get_sky_light(BlockPos::new(x, y, z)), 0);
            }
        }
    }

    // Fast path check: sections 5..16 (y = 16..=191) are strictly above stone (y = 0)
    // and must remain unallocated uniform 15 with zero BFS visits!
    let col = world.get_chunk(cpos).unwrap();
    for sy in 5..SECTION_COUNT {
        let sec = col.section(sy).unwrap();
        assert!(
            !sec.has_sky_light_storage(),
            "section {sy} should stay uniform"
        );
        assert_eq!(sec.sky_light_uniform(), 15);
    }
    assert_eq!(
        stats.cells_visited, 0,
        "flat stone floor under open sky needs 0 BFS visits"
    );
}

/// Fixture 2: Torch falloff in open air (Manhattan distance d => max(0, 14 - d)).
#[test]
fn fixture_02_torch_falloff() {
    let reg = Registry::builtin();
    let chunks: Vec<ChunkPos> = (-1..=1)
        .flat_map(|cz| (-1..=1).map(move |cx| ChunkPos::new(cx, cz)))
        .collect();
    let mut world = new_world_with_chunks(&chunks);
    let mut engine = LightEngine::new();

    let center = BlockPos::new(8, 32, 8);
    world.set_block(center, builtin::TORCH, &reg).unwrap();
    engine.relight_chunks(&mut world, &reg, &chunks);

    for dy in -15..=15 {
        for dz in -15..=15 {
            for dx in -15..=15 {
                let p = BlockPos::new(center.x + dx, center.y + dy, center.z + dz);
                let dist = dx.abs() + dy.abs() + dz.abs();
                let expected = u8::try_from(14i32.saturating_sub(dist).max(0)).unwrap();
                assert_eq!(
                    world.get_block_light(p),
                    expected,
                    "torch falloff mismatch at {p} (dist={dist})"
                );
            }
        }
    }
}

/// Fixture 3: Glass vs stone barrier beside glowstone (15), then opening an around-path.
#[test]
fn fixture_03_glass_vs_stone_and_around_path() {
    let reg = Registry::builtin();
    let cpos = ChunkPos::new(0, 0);
    let mut world = new_world_with_chunks(&[cpos]);
    let mut engine = LightEngine::new();

    // Build a solid stone slab/block enclosing y = 18..=22, x = 2..=12, z = 2..=12
    // so there is zero around-path between chambers.
    for y in 18..=22 {
        for z in 2..=12 {
            for x in 2..=12 {
                world
                    .set_block(BlockPos::new(x, y, z), builtin::STONE, &reg)
                    .unwrap();
            }
        }
    }

    // Carve an isolated linear tunnel along x at y = 20, z = 7:
    // x = 5: air (beyond stone)
    // x = 6: stone (barrier)
    // x = 7: glowstone (15)
    // x = 8: glass (opacity 0, face_occlusion NONE)
    // x = 9: air (beyond glass)
    let beyond_stone = BlockPos::new(5, 20, 7);
    let stone_barrier = BlockPos::new(6, 20, 7);
    let glow = BlockPos::new(7, 20, 7);
    let glass = BlockPos::new(8, 20, 7);
    let beyond_glass = BlockPos::new(9, 20, 7);

    world.set_block(beyond_stone, builtin::AIR, &reg).unwrap();
    world
        .set_block(stone_barrier, builtin::STONE, &reg)
        .unwrap();
    world.set_block(glow, builtin::GLOWSTONE, &reg).unwrap();
    world.set_block(glass, builtin::GLASS, &reg).unwrap();
    world.set_block(beyond_glass, builtin::AIR, &reg).unwrap();

    engine.relight_chunk(&mut world, &reg, cpos);

    assert_eq!(world.get_block_light(glow), 15);
    assert_eq!(world.get_block_light(glass), 14);
    assert_eq!(world.get_block_light(beyond_glass), 13);
    assert_eq!(world.get_block_light(stone_barrier), 0);
    assert_eq!(world.get_block_light(beyond_stone), 0);

    // Now carve a 4-step around-path through z = 8:
    // glow (7,20,7) -> (7,20,8) [14] -> (6,20,8) [13] -> (5,20,8) [12] -> beyond_stone (5,20,7) [11]
    edit_and_update(
        &mut world,
        &reg,
        &mut engine,
        BlockPos::new(7, 20, 8),
        builtin::AIR,
    );
    edit_and_update(
        &mut world,
        &reg,
        &mut engine,
        BlockPos::new(6, 20, 8),
        builtin::AIR,
    );
    edit_and_update(
        &mut world,
        &reg,
        &mut engine,
        BlockPos::new(5, 20, 8),
        builtin::AIR,
    );

    assert_eq!(world.get_block_light(stone_barrier), 0);
    assert_eq!(world.get_block_light(BlockPos::new(7, 20, 8)), 14);
    assert_eq!(world.get_block_light(BlockPos::new(6, 20, 8)), 13);
    assert_eq!(world.get_block_light(BlockPos::new(5, 20, 8)), 12);
    assert_eq!(world.get_block_light(beyond_stone), 11);
}

/// Helper: builds a 1x1 stone-walled vertical shaft at (sx, sz) spanning `y_bot..=y_top`,
/// with stone floor at `y_bot - 1` and open sky above `y_top`.
fn build_stone_shaft(world: &mut World, reg: &Registry, sx: i32, sz: i32, y_bot: i32, y_top: i32) {
    world
        .set_block(BlockPos::new(sx, y_bot - 1, sz), builtin::STONE, reg)
        .unwrap();
    for y in (y_bot - 1)..=y_top {
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            world
                .set_block(BlockPos::new(sx + dx, y, sz + dz), builtin::STONE, reg)
                .unwrap();
        }
    }
}

/// Fixture 4: Stone-walled vertical shaft capped by oak leaves.
#[test]
fn fixture_04_leaves_shaft() {
    let reg = Registry::builtin();
    let cpos = ChunkPos::new(0, 0);
    let mut world = new_world_with_chunks(&[cpos]);
    let mut engine = LightEngine::new();

    build_stone_shaft(&mut world, &reg, 8, 8, 10, 30);
    world
        .set_block(BlockPos::new(8, 30, 8), builtin::OAK_LEAVES, &reg)
        .unwrap();

    engine.relight_chunk(&mut world, &reg, cpos);

    assert_eq!(world.get_sky_light(BlockPos::new(8, 31, 8)), 15);
    assert_eq!(world.get_sky_light(BlockPos::new(8, 30, 8)), 14);
    for step in 1..=15 {
        let y = 30 - step;
        let expected = u8::try_from(14i32.saturating_sub(step).max(0)).unwrap();
        assert_eq!(
            world.get_sky_light(BlockPos::new(8, y, 8)),
            expected,
            "leaves shaft mismatch at y={y}"
        );
    }
}

/// Fixture 5: Stone-walled vertical shaft filled with water below open sky.
#[test]
fn fixture_05_water_shaft() {
    let reg = Registry::builtin();
    let cpos = ChunkPos::new(0, 0);
    let mut world = new_world_with_chunks(&[cpos]);
    let mut engine = LightEngine::new();

    build_stone_shaft(&mut world, &reg, 8, 8, 10, 30);
    for y in 10..=30 {
        world
            .set_block(BlockPos::new(8, y, 8), builtin::WATER, &reg)
            .unwrap();
    }

    engine.relight_chunk(&mut world, &reg, cpos);

    assert_eq!(world.get_sky_light(BlockPos::new(8, 31, 8)), 15);
    for step in 0..=15 {
        let y = 30 - step;
        let expected = u8::try_from(14i32.saturating_sub(step).max(0)).unwrap();
        assert_eq!(
            world.get_sky_light(BlockPos::new(8, y, 8)),
            expected,
            "water shaft mismatch at y={y}"
        );
    }
}

/// Fixture 6: Slab roof (bottom slab vs top slab) and horizontal light passing through bottom slab.
#[test]
fn fixture_06_slab_roof_and_horizontal_pass() {
    let reg = Registry::builtin();
    let cpos = ChunkPos::new(0, 0);
    let mut world = new_world_with_chunks(&[cpos]);
    let mut engine = LightEngine::new();

    // Shaft A at (4, 4): capped by oak_slab_bottom.
    build_stone_shaft(&mut world, &reg, 4, 4, 10, 20);
    world
        .set_block(BlockPos::new(4, 20, 4), builtin::OAK_SLAB_BOTTOM, &reg)
        .unwrap();

    // Shaft B at (10, 4): capped by oak_slab_top.
    build_stone_shaft(&mut world, &reg, 10, 4, 10, 20);
    world
        .set_block(BlockPos::new(10, 20, 4), builtin::OAK_SLAB_TOP, &reg)
        .unwrap();

    engine.relight_chunk(&mut world, &reg, cpos);

    // Bottom slab: sky above = 15, slab cell = 15, cell below = 0.
    assert_eq!(world.get_sky_light(BlockPos::new(4, 21, 4)), 15);
    assert_eq!(world.get_sky_light(BlockPos::new(4, 20, 4)), 15);
    assert_eq!(world.get_sky_light(BlockPos::new(4, 19, 4)), 0);

    // Top slab: sky above = 15, slab cell = 0 (POS_Y occluded), below = 0.
    assert_eq!(world.get_sky_light(BlockPos::new(10, 21, 4)), 15);
    assert_eq!(world.get_sky_light(BlockPos::new(10, 20, 4)), 0);
    assert_eq!(world.get_sky_light(BlockPos::new(10, 19, 4)), 0);

    // Separate small fixture: horizontal block light passing through oak_slab_bottom at cost 1.
    let mut world2 = new_world_with_chunks(&[cpos]);
    // Enclosed stone corridor along x = 5..=8 at y = 20, z = 8 so only the horizontal path exists.
    for y in 19..=21 {
        for z in 7..=9 {
            for x in 4..=9 {
                world2
                    .set_block(BlockPos::new(x, y, z), builtin::STONE, &reg)
                    .unwrap();
            }
        }
    }
    world2
        .set_block(BlockPos::new(5, 20, 8), builtin::TORCH, &reg)
        .unwrap();
    world2
        .set_block(BlockPos::new(6, 20, 8), builtin::OAK_SLAB_BOTTOM, &reg)
        .unwrap();
    world2
        .set_block(BlockPos::new(7, 20, 8), builtin::AIR, &reg)
        .unwrap();
    // Also carve cell directly below slab to verify downward block light is blocked.
    world2
        .set_block(BlockPos::new(6, 19, 8), builtin::AIR, &reg)
        .unwrap();
    world2
        .set_block(BlockPos::new(6, 18, 8), builtin::STONE, &reg)
        .unwrap();

    engine.relight_chunk(&mut world2, &reg, cpos);

    assert_eq!(world2.get_block_light(BlockPos::new(5, 20, 8)), 14);
    assert_eq!(world2.get_block_light(BlockPos::new(6, 20, 8)), 13);
    assert_eq!(world2.get_block_light(BlockPos::new(7, 20, 8)), 12);
    assert_eq!(
        world2.get_block_light(BlockPos::new(6, 19, 8)),
        0,
        "bottom slab must occlude downward block light"
    );
}

/// Fixture 7: Enclosed stone cave — zero sky interior, torch inside does not leak outside.
#[test]
fn fixture_07_enclosed_cave() {
    let reg = Registry::builtin();
    let cpos = ChunkPos::new(0, 0);
    let mut world = new_world_with_chunks(&[cpos]);
    let mut engine = LightEngine::new();

    // Stone box x=3..=11, y=20..=28, z=3..=11 (interior 4..=10, 21..=27, 4..=10).
    for y in 20..=28 {
        for z in 3..=11 {
            for x in 3..=11 {
                let on_shell = x == 3 || x == 11 || y == 20 || y == 28 || z == 3 || z == 11;
                if on_shell {
                    world
                        .set_block(BlockPos::new(x, y, z), builtin::STONE, &reg)
                        .unwrap();
                }
            }
        }
    }
    let torch = BlockPos::new(7, 24, 7);
    world.set_block(torch, builtin::TORCH, &reg).unwrap();

    engine.relight_chunk(&mut world, &reg, cpos);

    // Interior: sky = 0 everywhere, block light = 14 - Manhattan distance.
    for y in 21..=27 {
        for z in 4..=10 {
            for x in 4..=10 {
                let p = BlockPos::new(x, y, z);
                assert_eq!(world.get_sky_light(p), 0, "cave sky leak at {p}");
                let d = (x - torch.x).abs() + (y - torch.y).abs() + (z - torch.z).abs();
                let expected = u8::try_from(14i32.saturating_sub(d).max(0)).unwrap();
                assert_eq!(world.get_block_light(p), expected, "cave torch at {p}");
            }
        }
    }

    // Outside the box: zero block light leak.
    for y in 19..=29 {
        for z in 2..=12 {
            for x in 2..=12 {
                let outside =
                    !(3..=11).contains(&x) || !(20..=28).contains(&y) || !(3..=11).contains(&z);
                if outside {
                    assert_eq!(
                        world.get_block_light(BlockPos::new(x, y, z)),
                        0,
                        "torch leaked outside cave at ({x},{y},{z})"
                    );
                }
            }
        }
    }
}

/// Fixture 8: Removal beside a stronger source (lantern 15 + torch 14 overlapping).
#[test]
fn fixture_08_removal_beside_stronger_source() {
    let reg = Registry::builtin();
    let chunks: Vec<ChunkPos> = (-1..=1)
        .flat_map(|cz| (-1..=1).map(move |cx| ChunkPos::new(cx, cz)))
        .collect();
    let mut world = new_world_with_chunks(&chunks);
    let mut engine = LightEngine::new();

    let lantern = BlockPos::new(8, 32, 8);
    let torch = BlockPos::new(11, 32, 8);

    world.set_block(lantern, builtin::LANTERN, &reg).unwrap();
    world.set_block(torch, builtin::TORCH, &reg).unwrap();
    engine.relight_chunks(&mut world, &reg, &chunks);

    // Remove the torch incrementally.
    edit_and_update(&mut world, &reg, &mut engine, torch, builtin::AIR);

    // Every cell must match the lantern-only field exactly.
    for dy in -16..=16 {
        for dz in -16..=16 {
            for dx in -16..=16 {
                let p = BlockPos::new(lantern.x + dx, lantern.y + dy, lantern.z + dz);
                let dist = dx.abs() + dy.abs() + dz.abs();
                let expected = u8::try_from(15i32.saturating_sub(dist).max(0)).unwrap();
                assert_eq!(
                    world.get_block_light(p),
                    expected,
                    "stale torch ghost at {p}"
                );
            }
        }
    }

    // Remove the lantern too: all block light must return to 0.
    edit_and_update(&mut world, &reg, &mut engine, lantern, builtin::AIR);
    for dy in -16..=16 {
        for dz in -16..=16 {
            for dx in -16..=16 {
                let p = BlockPos::new(lantern.x + dx, lantern.y + dy, lantern.z + dz);
                assert_eq!(world.get_block_light(p), 0, "residual light at {p}");
            }
        }
    }
}

/// Fixture 9: Incremental roof place and remove over an isolated shaft and open column.
#[test]
fn fixture_09_roof_place_and_remove() {
    let reg = Registry::builtin();
    let cpos = ChunkPos::new(0, 0);
    let mut world = new_world_with_chunks(&[cpos]);
    let mut engine = LightEngine::new();

    build_stone_shaft(&mut world, &reg, 8, 8, 10, 30);
    engine.relight_chunk(&mut world, &reg, cpos);

    for y in 10..=31 {
        assert_eq!(world.get_sky_light(BlockPos::new(8, y, 8)), 15);
    }

    // Place stone roof at y = 30 via incremental update.
    let roof = BlockPos::new(8, 30, 8);
    edit_and_update(&mut world, &reg, &mut engine, roof, builtin::STONE);

    assert_eq!(world.get_sky_light(BlockPos::new(8, 31, 8)), 15);
    for y in 10..=30 {
        assert_eq!(
            world.get_sky_light(BlockPos::new(8, y, 8)),
            0,
            "isolated shaft below roof must be 0 at y={y}"
        );
    }

    // Remove stone roof via incremental update: column must return to 15.
    edit_and_update(&mut world, &reg, &mut engine, roof, builtin::AIR);
    for y in 10..=31 {
        assert_eq!(
            world.get_sky_light(BlockPos::new(8, y, 8)),
            15,
            "shaft must return to 15 at y={y}"
        );
    }
}

/// Fixture 10: Cross-chunk propagation (positive and negative chunk borders).
#[test]
fn fixture_10_cross_chunk_positive_and_negative() {
    let reg = Registry::builtin();
    let chunks = [
        ChunkPos::new(-1, -1),
        ChunkPos::new(0, -1),
        ChunkPos::new(-1, 0),
        ChunkPos::new(0, 0),
        ChunkPos::new(1, 0),
    ];
    let mut world = new_world_with_chunks(&chunks);
    let mut engine = LightEngine::new();

    // Torch at local x=15 of chunk (0,0) => world x=15.
    let torch_pos = BlockPos::new(15, 20, 8);
    world.set_block(torch_pos, builtin::TORCH, &reg).unwrap();

    // Sky roof spanning x=15..=16 (chunk (0,0) and (1,0)) at y=40, with stone walls around a 2x1 shaft.
    for y in 30..=40 {
        for &(x, z) in &[(14, 4), (17, 4), (15, 3), (16, 3), (15, 5), (16, 5)] {
            world
                .set_block(BlockPos::new(x, y, z), builtin::STONE, &reg)
                .unwrap();
        }
    }
    world
        .set_block(BlockPos::new(15, 29, 4), builtin::STONE, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(16, 29, 4), builtin::STONE, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(15, 40, 4), builtin::STONE, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(16, 40, 4), builtin::STONE, &reg)
        .unwrap();

    engine.relight_chunks(&mut world, &reg, &chunks);

    // Torch at x=15 lights x=16..=28 in chunk (1,0) at exact falloff values.
    for dx in 0..=15 {
        let expected = u8::try_from(14i32.saturating_sub(dx).max(0)).unwrap();
        assert_eq!(
            world.get_block_light(BlockPos::new(15 + dx, 20, 8)),
            expected
        );
    }

    // Both sides of the cross-chunk roofed shaft are dark.
    for y in 30..=40 {
        assert_eq!(world.get_sky_light(BlockPos::new(15, y, 4)), 0);
        assert_eq!(world.get_sky_light(BlockPos::new(16, y, 4)), 0);
    }

    // Incremental border edit: open x=15 roof cell -> x=15 column becomes 15, x=16 column gets 14 horizontally.
    edit_and_update(
        &mut world,
        &reg,
        &mut engine,
        BlockPos::new(15, 40, 4),
        builtin::AIR,
    );
    for y in 30..=39 {
        assert_eq!(world.get_sky_light(BlockPos::new(15, y, 4)), 15);
        assert_eq!(world.get_sky_light(BlockPos::new(16, y, 4)), 14);
    }

    // Negative-coordinate border: torch at (-1, 20, -1) in chunk (-1,-1) lights (0, 20, -1), (-1, 20, 0), (0, 20, 0).
    let neg_torch = BlockPos::new(-1, 20, -1);
    edit_and_update(&mut world, &reg, &mut engine, neg_torch, builtin::TORCH);
    assert_eq!(world.get_block_light(BlockPos::new(-1, 20, -1)), 14);
    assert_eq!(world.get_block_light(BlockPos::new(0, 20, -1)), 13);
    assert_eq!(world.get_block_light(BlockPos::new(-1, 20, 0)), 13);
    assert_eq!(world.get_block_light(BlockPos::new(0, 20, 0)), 12);

    // Remove negative border torch incrementally and verify full cleanup across all 4 chunks.
    edit_and_update(&mut world, &reg, &mut engine, neg_torch, builtin::AIR);
    assert_eq!(world.get_block_light(BlockPos::new(-1, 20, -1)), 0);
    assert_eq!(world.get_block_light(BlockPos::new(0, 20, -1)), 0);
    assert_eq!(world.get_block_light(BlockPos::new(-1, 20, 0)), 0);
    assert_eq!(world.get_block_light(BlockPos::new(0, 20, 0)), 0);
}

struct XorShift64(u64);

impl XorShift64 {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn range_i32(&mut self, lo: i32, hi_inclusive: i32) -> i32 {
        let span = u64::try_from(hi_inclusive - lo + 1).unwrap();
        lo + i32::try_from(self.next_u64() % span).unwrap()
    }
}

fn run_adversarial_incremental_equivalence(seed: u64, edit_count: usize) {
    let reg = Registry::builtin();
    let chunks: Vec<ChunkPos> = (-1..=1)
        .flat_map(|cz| (-1..=1).map(move |cx| ChunkPos::new(cx, cz)))
        .collect();
    let mut world = new_world_with_chunks(&chunks);
    let mut engine = LightEngine::new();

    // Base terrain + an enclosed stone chamber + a shaft spanning a chunk border.
    for &cpos in &chunks {
        let bx = cpos.min_block_x();
        let bz = cpos.min_block_z();
        for lz in 0..16 {
            for lx in 0..16 {
                let wx = bx + lx;
                let wz = bz + lz;
                for y in 0..=4 {
                    world
                        .set_block(BlockPos::new(wx, y, wz), builtin::STONE, &reg)
                        .unwrap();
                }
            }
        }
    }
    // Enclosed room spanning x = -2..=3, y = 5..=9, z = -2..=3 (crosses 4 chunks!).
    for y in 5..=9 {
        for z in -2..=3 {
            for x in -2..=3 {
                let shell = x == -2 || x == 3 || y == 5 || y == 9 || z == -2 || z == 3;
                if shell {
                    world
                        .set_block(BlockPos::new(x, y, z), builtin::STONE, &reg)
                        .unwrap();
                }
            }
        }
    }

    engine.relight_chunks(&mut world, &reg, &chunks);

    let palette = [
        builtin::AIR,
        builtin::AIR,
        builtin::STONE,
        builtin::GLASS,
        builtin::OAK_LEAVES,
        builtin::WATER,
        builtin::TORCH,
        builtin::LANTERN,
        builtin::GLOWSTONE,
        builtin::LAVA,
        builtin::OAK_SLAB_BOTTOM,
        builtin::OAK_SLAB_TOP,
    ];

    let mut rng = XorShift64(seed);
    for step in 0..edit_count {
        // Focus edits across borders, inside the enclosed box, and in open sky/roofs.
        let (x, y, z) = match step % 4 {
            0 => (
                rng.range_i32(-2, 3),
                rng.range_i32(5, 10),
                rng.range_i32(-2, 3),
            ),
            1 => (
                rng.range_i32(-1, 1),
                rng.range_i32(1, 16),
                rng.range_i32(-1, 1),
            ),
            2 => (
                rng.range_i32(14, 17),
                rng.range_i32(1, 14),
                rng.range_i32(-16, 31),
            ),
            _ => (
                rng.range_i32(-16, 31),
                rng.range_i32(0, 18),
                rng.range_i32(-16, 31),
            ),
        };
        let block = palette
            [usize::try_from(rng.next_u64() % u64::try_from(palette.len()).unwrap()).unwrap()];
        edit_and_update(&mut world, &reg, &mut engine, BlockPos::new(x, y, z), block);

        // Mid-stream checkpoints catch transient divergence that later edits could mask.
        if (step + 1) % 70 == 0 && step + 1 < edit_count {
            let mut mid_full = world.clone();
            let mut mid_engine = LightEngine::new();
            mid_engine.relight_chunks(&mut mid_full, &reg, &chunks);
            assert_worlds_light_equal(
                &world,
                &mid_full,
                &chunks,
                &format!("seed=0x{seed:016x} mid-stream after {} edits", step + 1),
            );
            assert_eq!(world.world_hash(), mid_full.world_hash());
        }
    }

    // Clone and run full relight_chunks from scratch.
    let mut full_world = world.clone();
    let mut full_engine = LightEngine::new();
    full_engine.relight_chunks(&mut full_world, &reg, &chunks);

    assert_worlds_light_equal(
        &world,
        &full_world,
        &chunks,
        &format!("seed=0x{seed:016x} after {edit_count} adversarial edits"),
    );
    assert_eq!(world.world_hash(), full_world.world_hash());
}

/// Fixture 11: Incremental ≡ full equivalence across 3 adversarial deterministic PRNG seeds.
#[test]
fn fixture_11_incremental_equals_full_adversarial() {
    run_adversarial_incremental_equivalence(0xCAFE_BABE_1234_5678, 350);
    run_adversarial_incremental_equivalence(0xDEAD_BEEF_9E37_79B9, 350);
    run_adversarial_incremental_equivalence(0x0123_4567_89AB_CDEF, 350);
    run_adversarial_incremental_equivalence(0xFACE_FEED_C0DE_0001, 350);
    run_adversarial_incremental_equivalence(0x9E37_79B9_7F4A_7C15, 350);
}

/// Fixture 12: Determinism across chunk insertion orders and `relight_chunks` slice orders.
#[test]
fn fixture_12_determinism() {
    let reg = Registry::builtin();
    let order_a = [
        ChunkPos::new(-1, -1),
        ChunkPos::new(0, -1),
        ChunkPos::new(-1, 0),
        ChunkPos::new(0, 0),
    ];
    let order_b = [
        ChunkPos::new(0, 0),
        ChunkPos::new(-1, 0),
        ChunkPos::new(0, -1),
        ChunkPos::new(-1, -1),
    ];

    let populate = |world: &mut World| {
        for z in -16..16 {
            for x in -16..16 {
                world
                    .set_block(BlockPos::new(x, 0, z), builtin::STONE, &reg)
                    .unwrap();
            }
        }
        world
            .set_block(BlockPos::new(-1, 1, -1), builtin::TORCH, &reg)
            .unwrap();
        world
            .set_block(BlockPos::new(0, 5, 0), builtin::OAK_LEAVES, &reg)
            .unwrap();
        world
            .set_block(BlockPos::new(-1, 5, 0), builtin::OAK_SLAB_BOTTOM, &reg)
            .unwrap();
        world
            .set_block(BlockPos::new(0, 1, -1), builtin::GLOWSTONE, &reg)
            .unwrap();
    };

    let mut world_a = new_world_with_chunks(&order_a);
    populate(&mut world_a);
    let mut world_b = new_world_with_chunks(&order_b);
    populate(&mut world_b);

    let mut eng_a = LightEngine::new();
    let mut eng_b = LightEngine::new();
    let stats_a = eng_a.relight_chunks(&mut world_a, &reg, &order_a);
    let stats_b = eng_b.relight_chunks(&mut world_b, &reg, &order_b);

    assert_worlds_light_equal(&world_a, &world_b, &order_a, "determinism");
    assert_eq!(world_a.world_hash(), world_b.world_hash());
    assert_eq!(stats_a, stats_b);
}

/// Edge cases: unloaded chunks skipped in `relight_chunks`, out-of-bounds/unloaded no-ops in
/// `on_block_changed`, and lava emission with opacity 15.
#[test]
fn edge_cases_unloaded_oob_and_lava() {
    let reg = Registry::builtin();
    let loaded = ChunkPos::new(0, 0);
    let unloaded = ChunkPos::new(5, 5);
    let mut world = new_world_with_chunks(&[loaded]);
    let mut engine = LightEngine::new();

    // Unloaded positions skipped and deduplicated.
    let stats = engine.relight_chunks(&mut world, &reg, &[unloaded, loaded, unloaded]);
    assert_eq!(stats.skipped_unloaded_chunks, 1);

    // Out-of-bounds and unloaded edits are clean no-ops.
    let oob_stats = engine.on_block_changed(
        &mut world,
        &reg,
        BlockPos::new(0, MAX_Y + 1, 0),
        builtin::AIR,
        builtin::STONE,
    );
    assert_eq!(oob_stats, LightStats::default());

    let unloaded_stats = engine.on_block_changed(
        &mut world,
        &reg,
        BlockPos::new(80, 10, 80),
        builtin::AIR,
        builtin::TORCH,
    );
    assert_eq!(unloaded_stats, LightStats::default());

    // Lava (opacity 15, emission 15) lights neighbors to 14 despite opacity 15.
    let lava_pos = BlockPos::new(8, 20, 8);
    edit_and_update(&mut world, &reg, &mut engine, lava_pos, builtin::LAVA);
    assert_eq!(world.get_block_light(lava_pos), 15);
    assert_eq!(world.get_block_light(BlockPos::new(9, 20, 8)), 14);
    assert_eq!(world.get_block_light(BlockPos::new(8, 21, 8)), 14);
}

/// Boundary contract: unloaded horizontal neighbor must NOT leak sky light 15 into a cave border.
#[test]
fn unloaded_horizontal_neighbor_does_not_leak_sky_into_cave() {
    let reg = Registry::builtin();
    let loaded = ChunkPos::new(0, 0);
    let mut world = new_world_with_chunks(&[loaded]);
    let mut engine = LightEngine::new();

    // Build a roofed cave open on the x = 0 chunk edge (adjacent to unloaded chunk (-1, 0)).
    for z in 4..=10 {
        for x in 0..=6 {
            world
                .set_block(BlockPos::new(x, 20, z), builtin::STONE, &reg)
                .unwrap();
            world
                .set_block(BlockPos::new(x, 26, z), builtin::STONE, &reg)
                .unwrap();
        }
    }
    for y in 21..=25 {
        for z in 4..=10 {
            world
                .set_block(BlockPos::new(6, y, z), builtin::STONE, &reg)
                .unwrap();
        }
        for x in 0..=6 {
            world
                .set_block(BlockPos::new(x, y, 4), builtin::STONE, &reg)
                .unwrap();
            world
                .set_block(BlockPos::new(x, y, 10), builtin::STONE, &reg)
                .unwrap();
        }
    }

    engine.relight_chunk(&mut world, &reg, loaded);

    // Unloaded chunk (-1, 0) must NOT inject sky = 15 through the open x = 0 wall.
    for y in 21..=25 {
        for z in 5..=9 {
            for x in 0..=5 {
                assert_eq!(
                    world.get_sky_light(BlockPos::new(x, y, z)),
                    0,
                    "unloaded neighbor leaked sky light at ({x},{y},{z})"
                );
            }
        }
    }
}

/// Loaded neighbor outside `relight_chunks` acts as a fixed boundary source and is not modified.
#[test]
fn external_loaded_neighbor_acts_as_fixed_boundary_source() {
    let reg = Registry::builtin();
    let c0 = ChunkPos::new(0, 0);
    let c1 = ChunkPos::new(1, 0);
    let mut world = new_world_with_chunks(&[c0]);
    let mut engine = LightEngine::new();

    world
        .set_block(BlockPos::new(15, 20, 8), builtin::TORCH, &reg)
        .unwrap();
    engine.relight_chunk(&mut world, &reg, c0);
    assert_eq!(world.get_block_light(BlockPos::new(15, 20, 8)), 14);

    // Load neighbor chunk (1, 0) with a stone block at (16, 30, 8) and a torch at (16, 20, 4).
    world.insert_chunk(c1, ChunkColumn::new());
    world
        .set_block(BlockPos::new(16, 20, 4), builtin::TORCH, &reg)
        .unwrap();

    // Relight ONLY (1, 0): it must receive fixed border light from (0, 0)'s torch at (15, 20, 8),
    // while (0, 0) itself is not modified by relight_chunk(c1).
    engine.relight_chunk(&mut world, &reg, c1);
    assert_eq!(world.get_block_light(BlockPos::new(16, 20, 8)), 13);
    assert_eq!(world.get_block_light(BlockPos::new(17, 20, 8)), 12);
    assert_eq!(
        world.get_block_light(BlockPos::new(15, 20, 4)),
        10,
        "chunk (0,0) keeps its existing light (14 - 4 = 10) and is not mutated by relighting (1,0) alone"
    );
}

/// Incremental slab placement/swap in an open-sky shaft and edits at `y = MAX_Y`.
#[test]
fn incremental_slab_swap_and_max_y_virtual_sky() {
    let reg = Registry::builtin();
    let cpos = ChunkPos::new(0, 0);
    let mut world = new_world_with_chunks(&[cpos]);
    let mut engine = LightEngine::new();

    build_stone_shaft(&mut world, &reg, 8, 8, 10, 20);
    engine.relight_chunk(&mut world, &reg, cpos);

    // Place bottom slab incrementally: slab cell stays sky=15, shaft below must drop to 0!
    let cap = BlockPos::new(8, 20, 8);
    edit_and_update(&mut world, &reg, &mut engine, cap, builtin::OAK_SLAB_BOTTOM);
    assert_eq!(world.get_sky_light(cap), 15);
    assert_eq!(world.get_sky_light(BlockPos::new(8, 19, 8)), 0);

    // Swap bottom slab -> top slab incrementally: slab cell drops to 0, shaft stays 0.
    edit_and_update(&mut world, &reg, &mut engine, cap, builtin::OAK_SLAB_TOP);
    assert_eq!(world.get_sky_light(cap), 0);
    assert_eq!(world.get_sky_light(BlockPos::new(8, 19, 8)), 0);

    // Remove top slab incrementally: shaft returns to 15.
    edit_and_update(&mut world, &reg, &mut engine, cap, builtin::AIR);
    assert_eq!(world.get_sky_light(cap), 15);
    assert_eq!(world.get_sky_light(BlockPos::new(8, 19, 8)), 15);

    // Virtual sky at y = MAX_Y inside an isolated stone-walled shaft:
    // oak_leaves gets 14, oak_slab_top gets 0 (POS_Y occluded, no side entry), air returns to 15.
    build_stone_shaft(&mut world, &reg, 4, 4, MAX_Y - 2, MAX_Y);
    engine.relight_chunk(&mut world, &reg, cpos);
    let top = BlockPos::new(4, MAX_Y, 4);
    edit_and_update(&mut world, &reg, &mut engine, top, builtin::OAK_LEAVES);
    assert_eq!(world.get_sky_light(top), 14);
    edit_and_update(&mut world, &reg, &mut engine, top, builtin::OAK_SLAB_TOP);
    assert_eq!(world.get_sky_light(top), 0);
    edit_and_update(&mut world, &reg, &mut engine, top, builtin::AIR);
    assert_eq!(world.get_sky_light(top), 15);
}

/// Regression C-1: `relight_chunks` uses `World::fill_section_*_light`, marking diagonal corner
/// neighbor chunks dirty on change and skipping dirtying on unchanged uniform sections.
#[test]
fn regression_c1_relight_dirties_diagonal_corners_and_skips_noop() {
    let reg = Registry::builtin();
    let chunks: Vec<ChunkPos> = (-1..=1)
        .flat_map(|cz| (-1..=1).map(move |cx| ChunkPos::new(cx, cz)))
        .collect();
    let mut world = new_world_with_chunks(&chunks);
    let mut engine = LightEngine::new();

    // Fresh chunks start uniform sky=0. Relighting (0, 0) fills all 16 sections to uniform sky=15,
    // which must dirty all 8 surrounding chunks including the 4 diagonal corners!
    let _ = world.consume_dirty();
    engine.relight_chunk(&mut world, &reg, ChunkPos::new(0, 0));
    let dirty = world.consume_dirty();

    for &(dx, dz) in &[(-1, -1), (1, -1), (-1, 1), (1, 1)] {
        assert!(
            dirty.contains(&SectionPos::new(dx, 5, dz)),
            "diagonal corner chunk ({dx}, {dz}) must be marked dirty after relighting (0, 0)"
        );
    }

    // Re-running relight_chunk on an unchanged uniform open-sky chunk must not re-dirty sections.
    engine.relight_chunk(&mut world, &reg, ChunkPos::new(0, 0));
    assert!(
        world.consume_dirty().is_empty(),
        "no-op uniform relight must not dirty any sections"
    );

    // Non-uniform corner emitter at (15, 16, 15) (lx=15, ly=0 of sec 5, lz=15) must dirty
    // diagonal corner neighbor SectionPos(1, 4, 1) and SectionPos(1, 5, 1).
    let corner = BlockPos::new(15, 16, 15);
    world.set_block(corner, builtin::TORCH, &reg).unwrap();
    let _ = world.consume_dirty();
    engine.relight_chunk(&mut world, &reg, ChunkPos::new(0, 0));
    let dirty = world.consume_dirty();
    assert!(dirty.contains(&SectionPos::new(1, 5, 1)));
    assert!(dirty.contains(&SectionPos::new(1, 4, 1)));
}

/// Regression C-2: `relight_chunks` and `on_block_changed` must never panic at extreme `i32`
/// chunk or block coordinates.
#[test]
fn regression_c2_extreme_i32_coordinates_do_not_panic() {
    let reg = Registry::builtin();
    let extreme_chunks = [
        ChunkPos::new(i32::MAX, 0),
        ChunkPos::new(i32::MIN, 0),
        ChunkPos::new(0, i32::MAX),
        ChunkPos::new(0, i32::MIN),
        ChunkPos::new(i32::MAX / 16 - 1, 0),
        ChunkPos::new(i32::MAX / 16, 0),
        ChunkPos::new(i32::MIN / 16, 0),
    ];
    let mut world = new_world_with_chunks(&extreme_chunks);
    let mut engine = LightEngine::new();

    // Place blocks right at x = i32::MAX and x = i32::MIN.
    let max_x_pos = BlockPos::new(i32::MAX, 10, 0);
    let min_x_pos = BlockPos::new(i32::MIN, 10, 0);
    world.set_block(max_x_pos, builtin::STONE, &reg).unwrap();
    world.set_block(min_x_pos, builtin::STONE, &reg).unwrap();
    world
        .set_block(BlockPos::new(i32::MAX, 11, 0), builtin::TORCH, &reg)
        .unwrap();

    // Must not panic during full relight or external-border seeding.
    engine.relight_chunks(&mut world, &reg, &extreme_chunks);
    engine.relight_chunk(&mut world, &reg, ChunkPos::new(i32::MAX / 16, 0));
    assert_eq!(world.get_block_light(BlockPos::new(i32::MAX, 11, 0)), 14);
    assert_eq!(
        world.get_block_light(BlockPos::new(i32::MAX - 1, 11, 0)),
        13
    );

    // Incremental edits at i32::MAX and i32::MIN must not panic.
    edit_and_update(
        &mut world,
        &reg,
        &mut engine,
        BlockPos::new(i32::MAX, 11, 0),
        builtin::AIR,
    );
    assert_eq!(world.get_block_light(BlockPos::new(i32::MAX, 11, 0)), 0);
    edit_and_update(&mut world, &reg, &mut engine, min_x_pos, builtin::TORCH);
    assert_eq!(world.get_block_light(min_x_pos), 14);
}

/// Regression M-1: Batched `DirtyTracker` in `on_block_changed` marks the exact 1/2/4/8
/// face, edge, and corner neighbor sections matching `World`'s dirty contract.
#[test]
fn regression_m1_incremental_dirty_sections_match_world_contract() {
    let reg = Registry::builtin();
    let chunks: Vec<ChunkPos> = (0..=1)
        .flat_map(|cz| (0..=1).map(move |cx| ChunkPos::new(cx, cz)))
        .collect();
    let mut world = new_world_with_chunks(&chunks);
    let mut engine = LightEngine::new();
    engine.relight_chunks(&mut world, &reg, &chunks);

    // Place a dim custom emitter (emission 1, only lights its own cell!) right on an 8-section
    // corner: (15, 16, 15) -> section (0, 5, 0), local (15, 0, 15).
    let mut builder = Registry::builder();
    let dim_id = builder
        .register(BlockDef {
            key: "zc:dim_bulb",
            opacity: 0,
            emission: 1,
            face_occlusion: face_mask::NONE,
            render_layer: RenderLayer::Cutout,
            shape: BlockShape::NonFull,
            has_collision: false,
            hardness: 0.0,
            tool: ToolTag::None,
            props: zc_registry::BlockProps::DEFAULT,
        })
        .unwrap();
    let custom_reg = builder.build();

    let corner = BlockPos::new(15, 16, 15);
    let old = world.set_block(corner, dim_id, &custom_reg).unwrap();
    let _ = world.consume_dirty(); // isolate lighting's dirty marks from set_block's
    engine.on_block_changed(&mut world, &custom_reg, corner, old, dim_id);
    let dirty = world.consume_dirty();

    let expected: Vec<SectionPos> = (0..=1)
        .flat_map(|x| (4..=5).flat_map(move |y| (0..=1).map(move |z| SectionPos::new(x, y, z))))
        .collect();
    assert_eq!(
        dirty, expected,
        "corner cell light write must dirty all 8 adjacent loaded sections"
    );
}

/// Regression M-2: Optically invariant channel edits skip redundant BFS work.
#[test]
fn regression_m2_channel_skip_on_optically_invariant_edits() {
    let reg = Registry::builtin();
    let cpos = ChunkPos::new(0, 0);
    let mut world = new_world_with_chunks(&[cpos]);
    let mut engine = LightEngine::new();

    // Stone floor at y = 0, enclosed dark box at x=2..=12, y=10..=16, z=2..=12.
    for y in 10..=16 {
        for z in 2..=12 {
            for x in 2..=12 {
                if x == 2 || x == 12 || y == 10 || y == 16 || z == 2 || z == 12 {
                    world
                        .set_block(BlockPos::new(x, y, z), builtin::STONE, &reg)
                        .unwrap();
                }
            }
        }
    }
    world
        .set_block(BlockPos::new(7, 12, 7), builtin::TORCH, &reg)
        .unwrap();
    engine.relight_chunk(&mut world, &reg, cpos);

    // 1. Swapping STONE -> DIRT (identical opacity/occlusion/emission) must do zero work.
    let wall = BlockPos::new(2, 12, 7);
    let old = world.set_block(wall, builtin::DIRT, &reg).unwrap();
    let stats = engine.on_block_changed(&mut world, &reg, wall, old, builtin::DIRT);
    assert_eq!(stats, LightStats::default());

    // 2. Placing WATER inside a torch-lit dark cave (opacity 0 -> 1) must NOT trigger a
    //    block-light removal/relight storm (block cost max(1, 0) == max(1, 1) == 1).
    let inside = BlockPos::new(8, 12, 7);
    let old = world.set_block(inside, builtin::WATER, &reg).unwrap();
    let stats = engine.on_block_changed(&mut world, &reg, inside, old, builtin::WATER);
    assert_eq!(stats.block_cells_changed, 0);
    assert_eq!(stats.sky_cells_changed, 0);
    assert_eq!(
        stats.cells_visited, 0,
        "placing water in a dark cave should visit 0 cells (block invariant, sky=0)"
    );
    assert_eq!(world.get_block_light(inside), 13);

    // 3. Placing a TORCH under open sky must skip the sky channel completely.
    let open = BlockPos::new(8, 30, 8);
    let old = world.set_block(open, builtin::TORCH, &reg).unwrap();
    let stats = engine.on_block_changed(&mut world, &reg, open, old, builtin::TORCH);
    assert_eq!(stats.sky_cells_changed, 0);
    assert_eq!(world.get_sky_light(open), 15);
    assert_eq!(world.get_block_light(open), 14);
}

/// Regression M-5: Custom blocks with partial opacity (2..=14), horizontal face occlusion,
/// emission=1, and partial-occlusion emitters match full relight cell-for-cell.
fn build_custom_test_registry() -> (Registry, [BlockStateId; 5]) {
    let mut b = Registry::builder();
    let mk = |key: &'static str, opacity: u8, emission: u8, face_occlusion: u8| BlockDef {
        key,
        opacity,
        emission,
        face_occlusion,
        render_layer: RenderLayer::Opaque,
        shape: BlockShape::FullCube,
        has_collision: true,
        hardness: 1.0,
        tool: ToolTag::None,
        props: zc_registry::BlockProps::DEFAULT,
    };
    let stone = b.register(mk("zc:stone", 15, 0, face_mask::ALL)).unwrap();
    let tinted = b
        .register(mk("zc:tinted_glass", 4, 0, face_mask::NONE))
        .unwrap();
    let east_wall = b
        .register(mk("zc:east_wall", 0, 0, face_mask::POS_X))
        .unwrap();
    let dim_emit = b
        .register(mk("zc:dim_emit", 0, 1, face_mask::NONE))
        .unwrap();
    let dir_lamp = b
        .register(mk(
            "zc:dir_lamp",
            3,
            12,
            face_mask::POS_X | face_mask::NEG_X,
        ))
        .unwrap();
    (b.build(), [stone, tinted, east_wall, dim_emit, dir_lamp])
}

#[test]
fn regression_m5_custom_blocks_and_extremes_adversarial() {
    let (reg, [stone, tinted, east_wall, dim_emit, dir_lamp]) = build_custom_test_registry();

    let chunks = [ChunkPos::new(-1, 0), ChunkPos::new(0, 0)];
    let mut world = new_world_with_chunks(&chunks);
    let mut engine = LightEngine::new();
    engine.relight_chunks(&mut world, &reg, &chunks);

    // Verify exact transfer through opacity=4 tinted glass and east_wall occlusion.
    let lamp_pos = BlockPos::new(0, 20, 8);
    edit_and_update(&mut world, &reg, &mut engine, lamp_pos, dir_lamp);
    edit_and_update(
        &mut world,
        &reg,
        &mut engine,
        BlockPos::new(1, 20, 8),
        tinted,
    );
    // dir_lamp radiates emission=12 from its +X surface despite POS_X occlusion; tinted has cost 4 -> 8.
    assert_eq!(world.get_block_light(BlockPos::new(1, 20, 8)), 8);

    // Place east_wall at (-1, 20, 8): its +X face occludes entry from (0, 20, 8) moving West!
    edit_and_update(
        &mut world,
        &reg,
        &mut engine,
        BlockPos::new(-1, 20, 8),
        east_wall,
    );
    // Light can still wrap around (0,20,8)->(0,21,8)[11]->(-1,21,8)[10]->(-1,20,8)[9], not directly 11.
    assert_eq!(world.get_block_light(BlockPos::new(-1, 20, 8)), 9);

    // Adversarial edits across MIN_Y (-64), negative-Y section seams (-49/-48, -17/-16), and MAX_Y (191).
    let palette = [
        BlockStateId::AIR,
        stone,
        tinted,
        east_wall,
        dim_emit,
        dir_lamp,
    ];
    let mut rng = XorShift64(0xA1B2_C3D4_E5F6_7788);
    let y_bands = [
        (MIN_Y, MIN_Y + 4),
        (-50, -46),
        (-18, -14),
        (MAX_Y - 4, MAX_Y),
    ];
    for step in 0..300 {
        let (ylo, yhi) = y_bands[step % y_bands.len()];
        let x = rng.range_i32(-3, 3);
        let y = rng.range_i32(ylo, yhi);
        let z = rng.range_i32(6, 10);
        let blk = palette
            [usize::try_from(rng.next_u64() % u64::try_from(palette.len()).unwrap()).unwrap()];
        edit_and_update(&mut world, &reg, &mut engine, BlockPos::new(x, y, z), blk);
    }

    let mut full_world = world.clone();
    let mut full_engine = LightEngine::new();
    full_engine.relight_chunks(&mut full_world, &reg, &chunks);
    assert_worlds_light_equal(
        &world,
        &full_world,
        &chunks,
        "custom blocks + MIN_Y/MAX_Y adversarial",
    );
    assert_eq!(world.world_hash(), full_world.world_hash());
}

/// Pins documented inline struct sizes so guide and code stay in sync.
#[test]
fn documented_type_sizes() {
    assert_eq!(std::mem::size_of::<LightStats>(), 40);
    assert_eq!(std::mem::size_of::<LightEngine>(), 224);
}
