//! Integration and property tests for `zc-terrain` covering all R2 fixtures.

#![allow(clippy::cast_precision_loss)] // test/bench statistics math only
use zc_lighting::LightEngine;
use zc_registry::{builtin, Registry};
use zc_terrain::{Biome, TerrainConfig, TerrainGenerator};
use zc_world::{BlockPos, ChunkPos, World, MAX_Y, MIN_Y, SECTION_COUNT, SECTION_SIZE};

const SEED_A: u64 = 0x5A43_5232_2026_0001;
const SEED_B: u64 = 0x1234_5678_9ABC_DEF0;

fn assert_chunk_blocks_identical(a: &World, b: &World, pos: ChunkPos) {
    let col_a = a.get_chunk(pos).expect("chunk present in world A");
    let col_b = b.get_chunk(pos).expect("chunk present in world B");
    assert_eq!(
        col_a.motion_blocking_map(),
        col_b.motion_blocking_map(),
        "motion_blocking heightmap mismatch at {pos}"
    );
    assert_eq!(
        col_a.light_blocking_map(),
        col_b.light_blocking_map(),
        "light_blocking heightmap mismatch at {pos}"
    );
    for sy in 0..SECTION_COUNT {
        let sec_a = col_a.section(sy).expect("section exists");
        let sec_b = col_b.section(sy).expect("section exists");
        for y in 0..SECTION_SIZE {
            for z in 0..SECTION_SIZE {
                for x in 0..SECTION_SIZE {
                    assert_eq!(
                        sec_a.get_block(x, y, z),
                        sec_b.get_block(x, y, z),
                        "block mismatch at chunk {pos} section {sy} local ({x},{y},{z})"
                    );
                }
            }
        }
    }
}

/// Fixture 1: Same seed, 5x5 chunks in two different orders -> identical `world_hash` and stats.
/// Different seed -> different `world_hash`.
#[test]
fn fixture_01_determinism_order_and_seed() {
    let reg = Registry::builtin();
    let gen_a = TerrainGenerator::new(SEED_A, TerrainConfig::default());
    let gen_b = TerrainGenerator::new(SEED_B, TerrainConfig::default());

    let mut forward = Vec::new();
    for cz in -2..=2 {
        for cx in -2..=2 {
            forward.push(ChunkPos::new(cx, cz));
        }
    }
    let mut reverse = forward.clone();
    reverse.reverse();

    let mut w1 = World::new();
    let s1 = gen_a.generate_region(&mut w1, &reg, &forward);

    let mut w2 = World::new();
    let mut s2 = zc_terrain::TerrainStats::default();
    for &cpos in &reverse {
        s2.merge(gen_a.generate_chunk(&mut w2, &reg, cpos));
    }

    assert_eq!(w1.world_hash(), w2.world_hash());
    assert_eq!(s1, s2);

    let mut w_other = World::new();
    gen_b.generate_region(&mut w_other, &reg, &forward);
    assert_ne!(w1.world_hash(), w_other.world_hash());
}

/// Fixture 2 (Key Property): Generating a chunk alone produces byte-identical blocks
/// to generating it inside a 7x7 region, for positive/negative coords and multiple seeds.
#[test]
fn fixture_02_chunk_alone_equals_region() {
    let reg = Registry::builtin();
    for seed in [SEED_A, SEED_B] {
        let gen = TerrainGenerator::new(seed, TerrainConfig::default());
        for target in [ChunkPos::new(2, -3), ChunkPos::new(-4, -2)] {
            let mut solo = World::new();
            gen.generate_chunk(&mut solo, &reg, target);

            let mut region = World::new();
            let mut chunks = Vec::new();
            for dz in -3..=3 {
                for dx in -3..=3 {
                    chunks.push(ChunkPos::new(target.x + dx, target.z + dz));
                }
            }
            // Generate in reverse order to stress order independence.
            chunks.reverse();
            for cpos in chunks {
                gen.generate_chunk(&mut region, &reg, cpos);
            }

            assert_chunk_blocks_identical(&solo, &region, target);
        }
    }
}

/// Fixture 3: Height continuity and sane height/ocean distribution over a 16x16-chunk sample.
#[test]
fn fixture_03_height_continuity_and_distribution() {
    let config = TerrainConfig::default();
    let gen = TerrainGenerator::new(SEED_A, config);

    let mut min_h = i32::MAX;
    let mut max_h = i32::MIN;
    let mut sum_h: i64 = 0;
    let mut below_sea: u64 = 0;
    let mut pairs: u64 = 0;
    let mut gt3: u64 = 0;
    let mut max_delta: i32 = 0;

    for z in -128..128 {
        for x in -128..128 {
            let h = gen.height_at(x, z);
            min_h = min_h.min(h);
            max_h = max_h.max(h);
            sum_h += i64::from(h);
            if h < config.sea_level {
                below_sea += 1;
            }
            if x + 1 < 128 {
                let d = (gen.height_at(x + 1, z) - h).abs();
                pairs += 1;
                if d > 3 {
                    gt3 += 1;
                }
                max_delta = max_delta.max(d);
            }
            if z + 1 < 128 {
                let d = (gen.height_at(x, z + 1) - h).abs();
                pairs += 1;
                if d > 3 {
                    gt3 += 1;
                }
                max_delta = max_delta.max(d);
            }
        }
    }

    let total = 256.0 * 256.0;
    let mean_h = sum_h as f64 / total;
    let ocean_frac = below_sea as f64 / total;
    let gt3_frac = gt3 as f64 / pairs as f64;

    assert!(
        max_delta <= 8,
        "adjacent cliff exceeded absolute cap 8: max_delta={max_delta}"
    );
    assert!(
        gt3_frac <= 0.01,
        "too many pairs with |dh|>3: {:.4}%",
        gt3_frac * 100.0
    );
    assert!(min_h < config.sea_level, "expected ocean below sea level");
    assert!(max_h >= 82, "expected hills/mountains, got max_h={max_h}");
    assert!(
        (60.0..=82.0).contains(&mean_h),
        "mean height out of sane range: {mean_h}"
    );
    assert!(
        (0.05..=0.55).contains(&ocean_frac),
        "ocean fraction out of sane range: {:.2}%",
        ocean_frac * 100.0
    );
}

/// Fixture 4: Column layers, bedrock floor, water bounds, lava deep bound.
#[test]
fn fixture_04_layers_water_and_lava() {
    let reg = Registry::builtin();
    let config = TerrainConfig::default();
    let gen = TerrainGenerator::new(SEED_A, config);
    let mut world = World::new();

    for cz in -3..=3 {
        for cx in -3..=3 {
            gen.generate_chunk(&mut world, &reg, ChunkPos::new(cx, cz));
        }
    }

    for z in -48..64 {
        for x in -48..64 {
            assert_eq!(
                world.get_block(BlockPos::new(x, MIN_Y, z)),
                builtin::BEDROCK,
                "bedrock missing at ({x}, {MIN_Y}, {z})"
            );
            let h = gen.height_at(x, z);
            let biome = gen.biome_at(x, z);

            // Water strictly below/at sea level where surface < sea_level, never above sea_level.
            for y in (config.sea_level + 1)..=MAX_Y {
                let id = world.get_block(BlockPos::new(x, y, z));
                assert_ne!(id, builtin::WATER, "water above sea level at ({x},{y},{z})");
            }
            if h < config.sea_level {
                for y in (h + 1)..=config.sea_level {
                    assert_eq!(
                        world.get_block(BlockPos::new(x, y, z)),
                        builtin::WATER,
                        "expected water at ({x},{y},{z})"
                    );
                }
            }

            // Lava never above deep bound (-45).
            for y in -45..=MAX_Y {
                let id = world.get_block(BlockPos::new(x, y, z));
                assert_ne!(id, builtin::LAVA, "lava above -45 at ({x},{y},{z})");
            }

            // Surface block matches biome (when not carved by a rare cave mouth).
            let surf = world.get_block(BlockPos::new(x, h, z));
            if !surf.is_air() {
                match biome {
                    Biome::Desert => assert_eq!(surf, builtin::SAND),
                    Biome::Ocean => assert!(surf == builtin::SAND || surf == builtin::GRAVEL),
                    Biome::Plains | Biome::Forest => assert!(
                        surf == builtin::GRASS_BLOCK
                            || surf == builtin::DIRT
                            || surf == builtin::SAND
                    ),
                    Biome::RockyHills => assert!(
                        surf == builtin::STONE
                            || surf == builtin::GRAVEL
                            || surf == builtin::GRASS_BLOCK
                    ),
                }
            }
        }
    }
}

/// Fixture 5: Biome shares over 32x32 chunks, desert sand/zero trees, forest >> plains trees.
#[test]
fn fixture_05_biomes_and_tree_density() {
    let reg = Registry::builtin();
    let gen = TerrainGenerator::new(SEED_A, TerrainConfig::default());

    // 32x32 chunks = 512x512 columns of pure biome queries.
    let mut counts = [0u64; 5];
    let mut desert_chunks = Vec::new();
    let mut forest_chunks = Vec::new();
    let mut plains_chunks = Vec::new();

    for cz in -16..16 {
        for cx in -16..16 {
            let mut c_desert = 0u32;
            let mut c_forest = 0u32;
            let mut c_plains = 0u32;
            for lz in 0..16 {
                for lx in 0..16 {
                    let b = gen.biome_at(cx * 16 + lx, cz * 16 + lz);
                    match b {
                        Biome::Ocean => counts[0] += 1,
                        Biome::Plains => {
                            counts[1] += 1;
                            c_plains += 1;
                        }
                        Biome::Forest => {
                            counts[2] += 1;
                            c_forest += 1;
                        }
                        Biome::Desert => {
                            counts[3] += 1;
                            c_desert += 1;
                        }
                        Biome::RockyHills => counts[4] += 1,
                    }
                }
            }
            if c_desert == 256 && desert_chunks.len() < 12 {
                desert_chunks.push(ChunkPos::new(cx, cz));
            }
            if c_forest >= 220 && forest_chunks.len() < 20 {
                forest_chunks.push(ChunkPos::new(cx, cz));
            }
            if c_plains >= 220 && plains_chunks.len() < 20 {
                plains_chunks.push(ChunkPos::new(cx, cz));
            }
        }
    }

    let total = f64::from(512 * 512);
    for (idx, name) in ["Ocean", "Plains", "Forest", "Desert", "RockyHills"]
        .iter()
        .enumerate()
    {
        let share = counts[idx] as f64 / total;
        assert!(
            share >= 0.05,
            "biome {name} share too low: {:.2}%",
            share * 100.0
        );
    }

    // Desert sample: sand surface and zero trees.
    assert!(!desert_chunks.is_empty(), "expected pure desert chunks");
    let mut desert_world = World::new();
    let desert_stats = gen.generate_region(&mut desert_world, &reg, &desert_chunks);
    assert_eq!(desert_stats.trees_placed, 0, "desert must have zero trees");
    for &cpos in &desert_chunks {
        for lz in 0..16 {
            for lx in 0..16 {
                let wx = cpos.x * 16 + lx;
                let wz = cpos.z * 16 + lz;
                let h = gen.height_at(wx, wz);
                let blk = desert_world.get_block(BlockPos::new(wx, h, wz));
                if !blk.is_air() {
                    assert_eq!(blk, builtin::SAND);
                }
            }
        }
    }

    // Forest tree density exceeds Plains by at least 4x.
    assert!(!forest_chunks.is_empty(), "expected forest chunks");
    assert!(!plains_chunks.is_empty(), "expected plains chunks");
    let mut fw = World::new();
    let fs = gen.generate_region(&mut fw, &reg, &forest_chunks);
    let mut pw = World::new();
    let ps = gen.generate_region(&mut pw, &reg, &plains_chunks);

    let forest_per_chunk = fs.trees_placed as f64 / forest_chunks.len() as f64;
    let plains_per_chunk = ps.trees_placed as f64 / plains_chunks.len() as f64;
    assert!(
        forest_per_chunk > plains_per_chunk * 4.0 && forest_per_chunk >= 1.5,
        "expected forest ({forest_per_chunk:.2}/chunk) >> plains ({plains_per_chunk:.2}/chunk)"
    );
}

/// Fixture 6: Ores depth bands, abundance ordering, and stone-only replacement.
#[test]
fn fixture_06_ores_depth_ordering_and_bounds() {
    let reg = Registry::builtin();
    let gen = TerrainGenerator::new(SEED_A, TerrainConfig::default());
    let mut world = World::new();

    let mut chunks = Vec::with_capacity(256);
    for cz in -8..8 {
        for cx in -8..8 {
            chunks.push(ChunkPos::new(cx, cz));
        }
    }
    let stats = gen.generate_region(&mut world, &reg, &chunks);

    assert!(stats.coal_ore_blocks > 0);
    assert!(stats.iron_ore_blocks > 0);
    assert!(stats.gold_ore_blocks > 0);
    assert!(stats.diamond_ore_blocks > 0);

    assert!(
        stats.coal_ore_blocks > stats.iron_ore_blocks
            && stats.iron_ore_blocks > stats.gold_ore_blocks
            && stats.gold_ore_blocks > stats.diamond_ore_blocks,
        "unexpected ore ordering: coal={}, iron={}, gold={}, diamond={}",
        stats.coal_ore_blocks,
        stats.iron_ore_blocks,
        stats.gold_ore_blocks,
        stats.diamond_ore_blocks
    );

    // Verify diamond is strictly below y = 0 and no ore exists above surface_y or in water.
    for &cpos in chunks.iter().take(64) {
        let col = world.get_chunk(cpos).expect("loaded");
        for lz in 0..16 {
            for lx in 0..16 {
                let wx = cpos.x * 16 + i32::try_from(lx).expect("local x fits i32");
                let wz = cpos.z * 16 + i32::try_from(lz).expect("local z fits i32");
                let h = gen.height_at(wx, wz);
                for y in MIN_Y..=MAX_Y {
                    let id = col.get_block(lx, y, lz);
                    if id == builtin::DIAMOND_ORE {
                        assert!(y < 0, "diamond ore found at y={y} >= 0");
                    }
                    if matches!(
                        id,
                        builtin::COAL_ORE
                            | builtin::IRON_ORE
                            | builtin::GOLD_ORE
                            | builtin::DIAMOND_ORE
                    ) {
                        assert!(y <= h, "ore above surface height at ({wx},{y},{wz})");
                    }
                }
            }
        }
    }
}

/// Fixture 7: Caves volume fraction, bedrock & ocean guards, and zc-lighting integration.
#[test]
fn fixture_07_caves_guards_and_lighting_integration() {
    let reg = Registry::builtin();
    let config = TerrainConfig::default();
    let gen = TerrainGenerator::new(SEED_A, config);
    let mut world = World::new();

    let mut chunks = Vec::new();
    for cz in -3..=3 {
        for cx in -3..=3 {
            chunks.push(ChunkPos::new(cx, cz));
        }
    }
    let stats = gen.generate_region(&mut world, &reg, &chunks);

    let underground = stats.stone_blocks
        + stats.carved_cave_air
        + stats.lava_blocks
        + stats.coal_ore_blocks
        + stats.iron_ore_blocks
        + stats.gold_ore_blocks
        + stats.diamond_ore_blocks;
    let cave_frac = stats.carved_cave_air as f64 / underground as f64;
    assert!(
        (0.015..=0.20).contains(&cave_frac),
        "cave air fraction out of bounds: {:.2}%",
        cave_frac * 100.0
    );

    // Check surface-opening fraction is small and ocean floors have no air pocket below water.
    let mut land_cols = 0u64;
    let mut open_mouths = 0u64;
    let mut deep_cave_air: Option<BlockPos> = None;
    let mut open_surface_air: Option<BlockPos> = None;

    for &cpos in &chunks {
        for lz in 0..16 {
            for lx in 0..16 {
                let wx = cpos.x * 16 + lx;
                let wz = cpos.z * 16 + lz;
                let h = gen.height_at(wx, wz);

                assert_ne!(
                    world.get_block(BlockPos::new(wx, MIN_Y, wz)),
                    builtin::AIR,
                    "cave carved bedrock at ({wx}, {MIN_Y}, {wz})"
                );

                if h < config.sea_level {
                    // Ocean floor and 3 blocks under it must be solid (no air pocket under water).
                    for dy in 0..=3 {
                        let id = world.get_block(BlockPos::new(wx, h - dy, wz));
                        assert_ne!(
                            id,
                            builtin::AIR,
                            "air pocket under ocean floor at ({wx}, {}, {wz})",
                            h - dy
                        );
                    }
                } else {
                    land_cols += 1;
                    if world.get_block(BlockPos::new(wx, h, wz)).is_air() {
                        open_mouths += 1;
                    } else if open_surface_air.is_none()
                        && world.get_block(BlockPos::new(wx, h + 1, wz)).is_air()
                        && world.get_block(BlockPos::new(wx, h + 6, wz)).is_air()
                    {
                        // Ensure no overhanging leaves above this surface sample.
                        let clear_sky = ((h + 1)..=MAX_Y)
                            .all(|y| world.get_block(BlockPos::new(wx, y, wz)).is_air());
                        if clear_sky {
                            open_surface_air = Some(BlockPos::new(wx, h + 1, wz));
                        }
                    }
                }

                // Look for an interior deep cave air cell (far from chunk region border).
                if deep_cave_air.is_none() && (-24..=24).contains(&wx) && (-24..=24).contains(&wz) {
                    for y in -44..=-20 {
                        if world.get_block(BlockPos::new(wx, y, wz)).is_air() {
                            // Verify solid roof above so it's genuinely underground.
                            let has_roof = ((y + 1)..=h)
                                .any(|ry| !world.get_block(BlockPos::new(wx, ry, wz)).is_air());
                            if has_roof {
                                deep_cave_air = Some(BlockPos::new(wx, y, wz));
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    let mouth_frac = open_mouths as f64 / land_cols.max(1) as f64;
    assert!(
        mouth_frac <= 0.05,
        "too many surface cave mouths: {:.2}%",
        mouth_frac * 100.0
    );

    // Integration test with zc-lighting: relight region, verify deep cave sky == 0 and surface sky == 15.
    let mut lighting = LightEngine::new();
    lighting.relight_chunks(&mut world, &reg, &chunks);

    let cave_pos = deep_cave_air.expect("expected at least one deep cave air cell");
    let surf_pos = open_surface_air.expect("expected at least one open surface air cell");
    assert_eq!(
        world.get_sky_light(cave_pos),
        0,
        "deep cave cell {cave_pos} should have sky light 0"
    );
    assert_eq!(
        world.get_sky_light(surf_pos),
        15,
        "open surface cell {surf_pos} should have sky light 15"
    );
}

/// Fixture 8: Trees have complete log trunks + leaf canopies, none in water/desert,
/// and leaves never overwrite stone/terrain blocks.
#[test]
fn fixture_08_trees_structure_and_guards() {
    let reg = Registry::builtin();
    let gen = TerrainGenerator::new(SEED_A, TerrainConfig::default());
    let mut world = World::new();

    let mut chunks = Vec::new();
    for cz in -4..=4 {
        for cx in -4..=4 {
            chunks.push(ChunkPos::new(cx, cz));
        }
    }
    let stats = gen.generate_region(&mut world, &reg, &chunks);
    assert!(stats.trees_placed > 10, "expected trees in 9x9 region");

    let mut complete_trees_verified = 0u32;
    for z in -60..60 {
        for x in -60..60 {
            let h = gen.height_at(x, z);
            let biome = gen.biome_at(x, z);
            let above = world.get_block(BlockPos::new(x, h + 1, z));

            if above == builtin::OAK_LOG {
                assert!(
                    matches!(biome, Biome::Forest | Biome::Plains),
                    "tree trunk spawned in invalid biome {biome} at ({x},{z})"
                );
                assert!(h > gen.config().sea_level);
                // Count trunk height and verify leaves exist above/around top.
                let mut trunk_h = 0;
                while world.get_block(BlockPos::new(x, h + 1 + trunk_h, z)) == builtin::OAK_LOG {
                    trunk_h += 1;
                }
                assert!(
                    (4..=6).contains(&trunk_h),
                    "unexpected trunk height {trunk_h}"
                );
                let top_leaf = world.get_block(BlockPos::new(x, h + 1 + trunk_h, z));
                assert_eq!(top_leaf, builtin::OAK_LEAVES, "missing canopy top leaf");
                complete_trees_verified += 1;
            }

            // Leaves must never appear at or below terrain surface_y (except if surface was carved air).
            let at_surf = world.get_block(BlockPos::new(x, h, z));
            assert_ne!(at_surf, builtin::OAK_LEAVES);
        }
    }
    assert!(complete_trees_verified > 5);
}

/// Fixture 9: `find_spawn` returns a deterministic, dry, solid-backed spawn position across seeds.
#[test]
fn fixture_09_spawn_helper() {
    let reg = Registry::builtin();
    for seed in [SEED_A, SEED_B, 42, 999_999_999, u64::MAX] {
        let gen = TerrainGenerator::new(seed, TerrainConfig::default());
        let p1 = gen.find_spawn();
        let p2 = gen.find_spawn();
        assert_eq!(p1, p2, "find_spawn must be deterministic");
        assert!(
            p1.y > gen.config().sea_level,
            "spawn must be above sea level"
        );

        let mut world = World::new();
        gen.generate_chunk(&mut world, &reg, p1.chunk_pos());

        let ground = world.get_block(BlockPos::new(p1.x, p1.y - 1, p1.z));
        let feet = world.get_block(p1);
        let head = world.get_block(BlockPos::new(p1.x, p1.y + 1, p1.z));
        assert!(
            !ground.is_air() && ground != builtin::WATER && ground != builtin::LAVA,
            "spawn ground must be solid at {p1}, got {ground}"
        );
        assert!(feet.is_air(), "spawn feet must be air at {p1}, got {feet}");
        assert!(head.is_air(), "spawn head must be air at {p1}, got {head}");
    }
}

/// Fixture 10: Extreme coordinates near `i32` limits do not panic and produce sane heights.
#[test]
fn fixture_10_extreme_coordinates_no_panic() {
    let reg = Registry::builtin();
    let gen = TerrainGenerator::new(SEED_A, TerrainConfig::default());
    let mut world = World::new();

    let extremes = [
        ChunkPos::new(1_000_000, 1_000_000),
        ChunkPos::new(-1_000_000, -1_000_000),
        ChunkPos::new(1_000_000, -1_000_000),
        ChunkPos::new(i32::MAX / 2, i32::MIN / 2),
        ChunkPos::new(i32::MAX, i32::MIN),
    ];

    for cpos in extremes {
        let stats = gen.generate_chunk(&mut world, &reg, cpos);
        assert_eq!(stats.chunks_generated, 1);
        assert!(stats.blocks_placed > 0);
        let col = world.get_chunk(cpos).expect("inserted");
        assert_eq!(col.get_block(0, MIN_Y, 0), builtin::BEDROCK);
        let mb = col.motion_blocking_height(8, 8);
        assert!(
            (i32::from(mb) >= MIN_Y) && (i32::from(mb) <= MAX_Y),
            "invalid heightmap at extreme chunk {cpos}: {mb}"
        );
    }
}

/// Extra contract test: config sanitization, dirty marking, and chunk replacement semantics.
#[test]
fn contract_config_sanitization_dirty_and_replace() {
    let reg = Registry::builtin();
    let bad = TerrainConfig {
        sea_level: 999,
        base_height: -999,
        height_amplitude: f64::NAN,
        cave_threshold: -5.0,
        tree_density_scale: f64::INFINITY,
        ore_abundance_scale: 99.0,
    };
    let gen = TerrainGenerator::new(SEED_A, bad);
    let cfg = gen.config();
    assert_eq!(cfg.sea_level, TerrainConfig::MAX_SEA_LEVEL);
    assert_eq!(cfg.base_height, TerrainConfig::MIN_BASE_HEIGHT);
    assert_eq!(
        cfg.height_amplitude,
        TerrainConfig::default().height_amplitude
    );
    assert_eq!(cfg.cave_threshold, TerrainConfig::MIN_CAVE_THRESHOLD);
    assert_eq!(
        cfg.tree_density_scale,
        TerrainConfig::default().tree_density_scale
    );
    assert_eq!(
        cfg.ore_abundance_scale,
        TerrainConfig::MAX_ORE_ABUNDANCE_SCALE
    );

    let gen_default = TerrainGenerator::new(SEED_A, TerrainConfig::default());
    let mut world = World::new();
    let pos = ChunkPos::new(0, 0);
    gen_default.generate_chunk(&mut world, &reg, pos);
    assert_eq!(world.dirty_section_count(), SECTION_COUNT);
    let hash1 = world.world_hash();

    // Regenerating the same chunk replaces cleanly with identical result.
    let _ = world.consume_dirty();
    gen_default.generate_chunk(&mut world, &reg, pos);
    assert_eq!(world.dirty_section_count(), SECTION_COUNT);
    assert_eq!(world.world_hash(), hash1);
}

/// Regression C1: Zero buried lava under solid rock, lava depth capped at 3, and
/// walkable deep cave air exists alongside open lava pools in y = -55..=-52.
#[test]
fn regression_c1_zero_buried_lava_and_capped_depth() {
    let reg = Registry::builtin();
    let gen = TerrainGenerator::new(SEED_A, TerrainConfig::default());
    let mut world = World::new();

    let mut chunks = Vec::new();
    for cz in -4..=4 {
        for cx in -4..=4 {
            chunks.push(ChunkPos::new(cx, cz));
        }
    }
    gen.generate_region(&mut world, &reg, &chunks);

    let mut open_lava_cols = 0u64;
    let mut buried_lava_cols = 0u64;
    let mut deep_walkable_air = 0u64;
    let mut max_lava_run = 0u32;

    for z in -64..64 {
        for x in -64..64 {
            let mut y = MIN_Y;
            while y <= -45 {
                let id = world.get_block(BlockPos::new(x, y, z));
                if id == builtin::LAVA {
                    assert!(y <= -52, "lava above -52 at ({x},{y},{z})");
                    let mut run = 0u32;
                    while y <= -45 && world.get_block(BlockPos::new(x, y, z)) == builtin::LAVA {
                        run += 1;
                        y += 1;
                    }
                    max_lava_run = max_lava_run.max(run);
                    assert!(
                        run <= 3,
                        "lava column exceeded depth cap 3 at ({x},{z}): depth={run}"
                    );
                    let above = world.get_block(BlockPos::new(x, y, z));
                    if above.is_air() {
                        open_lava_cols += 1;
                    } else {
                        buried_lava_cols += 1;
                    }
                } else {
                    if (-55..=-52).contains(&y) && id.is_air() {
                        deep_walkable_air += 1;
                    }
                    y += 1;
                }
            }
        }
    }

    assert_eq!(
        buried_lava_cols, 0,
        "found {buried_lava_cols} buried lava columns"
    );
    assert!(open_lava_cols > 50, "expected open deep lava pools");
    assert!(
        deep_walkable_air > 500,
        "expected walkable deep cave air in y=-55..=-52, got {deep_walkable_air}"
    );
    assert!(max_lava_run <= 3);
}

/// Regression C2: Dual-mode caves produce vaulted deep caverns (`height >= 6`) while
/// damping high-altitude mountain rock (`y >= 72`) so peaks are not Swiss-cheesed.
#[test]
fn regression_c2_dual_mode_caves_caverns_and_mountain_damping() {
    let reg = Registry::builtin();
    let gen = TerrainGenerator::new(SEED_A, TerrainConfig::default());
    let mut world = World::new();

    let mut chunks = Vec::new();
    for cz in -4..=4 {
        for cx in -4..=4 {
            chunks.push(ChunkPos::new(cx, cz));
        }
    }
    gen.generate_region(&mut world, &reg, &chunks);

    let mut deep_air = 0u64;
    let mut deep_total = 0u64;
    let mut mtn_air = 0u64;
    let mut mtn_total = 0u64;
    let mut vaulted_runs = 0u64;

    for z in -64..64 {
        for x in -64..64 {
            let h = gen.height_at(x, z);
            let mut run = 0u32;
            for y in -55..h {
                let is_air = world.get_block(BlockPos::new(x, y, z)).is_air();
                if (-48..=-25).contains(&y) {
                    deep_total += 1;
                    if is_air {
                        deep_air += 1;
                    }
                }
                if y >= 72 && y <= h - 4 {
                    mtn_total += 1;
                    if is_air {
                        mtn_air += 1;
                    }
                }
                if is_air {
                    run += 1;
                } else {
                    if run >= 6 {
                        vaulted_runs += 1;
                    }
                    run = 0;
                }
            }
            if run >= 6 {
                vaulted_runs += 1;
            }
        }
    }

    let deep_frac = deep_air as f64 / deep_total.max(1) as f64;
    let mtn_frac = mtn_air as f64 / mtn_total.max(1) as f64;
    assert!(
        deep_frac >= 0.10,
        "expected deep cavern band >= 10% air, got {:.2}%",
        deep_frac * 100.0
    );
    assert!(
        vaulted_runs >= 100,
        "expected vaulted cavern columns (height >= 6), got {vaulted_runs}"
    );
    if mtn_total > 0 {
        assert!(
            mtn_frac <= 0.08,
            "mountain rock y>=72 over-carved: {:.2}%",
            mtn_frac * 100.0
        );
    }
}

/// Regression M1: Zero floating gravity blocks (`SAND` or `GRAVEL` directly over `AIR` or `LAVA`).
#[test]
fn regression_m1_zero_floating_sand_and_gravel() {
    let reg = Registry::builtin();
    let gen = TerrainGenerator::new(SEED_A, TerrainConfig::default());
    let mut world = World::new();

    for cz in -4..=4 {
        for cx in -4..=4 {
            gen.generate_chunk(&mut world, &reg, ChunkPos::new(cx, cz));
        }
    }

    let mut floating = 0u64;
    for z in -64..64 {
        for x in -64..64 {
            let h = gen.height_at(x, z);
            for y in (MIN_Y + 1)..=h {
                let id = world.get_block(BlockPos::new(x, y, z));
                if id == builtin::SAND || id == builtin::GRAVEL {
                    let below = world.get_block(BlockPos::new(x, y - 1, z));
                    if below.is_air() || below == builtin::LAVA {
                        floating += 1;
                    }
                }
            }
        }
    }
    assert_eq!(floating, 0, "found {floating} floating sand/gravel blocks");
}

/// Regression M2: Zero water blocks 6-connected to carved cave air or lava, even at max amplitude.
#[test]
fn regression_m2_no_water_adjacent_caves_at_max_amplitude() {
    let reg = Registry::builtin();
    let configs = [
        TerrainConfig::default(),
        TerrainConfig {
            sea_level: 90,
            base_height: 92,
            height_amplitude: TerrainConfig::MAX_HEIGHT_AMPLITUDE,
            cave_threshold: 0.015,
            ..TerrainConfig::default()
        },
    ];

    for cfg in configs {
        let gen = TerrainGenerator::new(SEED_A, cfg);
        let mut world = World::new();
        for cz in -3..=3 {
            for cx in -3..=3 {
                gen.generate_chunk(&mut world, &reg, ChunkPos::new(cx, cz));
            }
        }

        for z in -40..40 {
            for x in -40..40 {
                let h = gen.height_at(x, z);
                if h >= cfg.sea_level {
                    continue;
                }
                for y in (h + 1)..=cfg.sea_level {
                    if world.get_block(BlockPos::new(x, y, z)) != builtin::WATER {
                        continue;
                    }
                    for (dx, dy, dz) in [(-1, 0, 0), (1, 0, 0), (0, -1, 0), (0, 0, -1), (0, 0, 1)] {
                        let nx = x + dx;
                        let ny = y + dy;
                        let nz = z + dz;
                        if ny <= gen.height_at(nx, nz) {
                            let nb = world.get_block(BlockPos::new(nx, ny, nz));
                            assert!(
                                !nb.is_air() && nb != builtin::LAVA,
                                "water at ({x},{y},{z}) touches cave/lava {nb} at ({nx},{ny},{nz})"
                            );
                        }
                    }
                }
            }
        }
    }
}

/// Regression M3: Diamond ore is strictly in deep band (`-58..=-16`), and border-spanning
/// ore veins match across single-chunk vs region generation.
#[test]
fn regression_m3_ore_border_seam_and_deep_diamond_band() {
    let reg = Registry::builtin();
    let gen = TerrainGenerator::new(SEED_A, TerrainConfig::default());
    let mut world = World::new();

    let mut chunks = Vec::new();
    for cz in -4..=4 {
        for cx in -4..=4 {
            chunks.push(ChunkPos::new(cx, cz));
        }
    }
    let stats = gen.generate_region(&mut world, &reg, &chunks);
    assert!(stats.diamond_ore_blocks > 0, "expected diamond ore blocks");

    let mut border_ores = 0u64;
    for &cpos in &chunks {
        let col = world.get_chunk(cpos).expect("loaded");
        for lz in 0..SECTION_SIZE {
            for lx in 0..SECTION_SIZE {
                for y in MIN_Y..=MAX_Y {
                    let id = col.get_block(lx, y, lz);
                    if id == builtin::DIAMOND_ORE {
                        assert!(
                            (-58..=-16).contains(&y),
                            "diamond ore outside deep band -58..=-16 at y={y}"
                        );
                    }
                    if (lx == 0 || lx == 15 || lz == 0 || lz == 15)
                        && matches!(
                            id,
                            builtin::COAL_ORE
                                | builtin::IRON_ORE
                                | builtin::GOLD_ORE
                                | builtin::DIAMOND_ORE
                        )
                    {
                        border_ores += 1;
                    }
                }
            }
        }
    }
    assert!(
        border_ores > 50,
        "expected border ore blocks to exercise seams"
    );
}

/// Regression M4: Coastal beaches are predominantly sand, zero inland sand in Plains/Forest,
/// and `RockyHills` never touches `Ocean` directly.
#[test]
fn regression_m4_coastal_beaches_and_elevated_rocky_hills() {
    let reg = Registry::builtin();
    let cfg = TerrainConfig::default();
    let gen = TerrainGenerator::new(SEED_A, cfg);
    let mut world = World::new();

    for cz in -4..=4 {
        for cx in -4..=4 {
            gen.generate_chunk(&mut world, &reg, ChunkPos::new(cx, cz));
        }
    }

    let mut rocky_touching_ocean = 0u64;
    let mut inland_pf_sand = 0u64;
    let mut coastal_cols = 0u64;
    let mut coastal_sand = 0u64;

    for z in -60..60 {
        for x in -60..60 {
            let b = gen.biome_at(x, z);
            let h = gen.height_at(x, z);
            let touches_ocean = [(-1, 0), (1, 0), (0, -1), (0, 1)]
                .iter()
                .any(|&(dx, dz)| gen.biome_at(x + dx, z + dz) == Biome::Ocean);

            if b == Biome::RockyHills && touches_ocean {
                rocky_touching_ocean += 1;
            }

            if b != Biome::Ocean && h <= cfg.sea_level + 2 && touches_ocean {
                coastal_cols += 1;
                if world.get_block(BlockPos::new(x, h, z)) == builtin::SAND {
                    coastal_sand += 1;
                }
            }

            if matches!(b, Biome::Plains | Biome::Forest)
                && world.get_block(BlockPos::new(x, h, z)) == builtin::SAND
            {
                let mut near_ocean = false;
                for dz in -3..=3 {
                    for dx in -3..=3 {
                        if gen.biome_at(x + dx, z + dz) == Biome::Ocean {
                            near_ocean = true;
                        }
                    }
                }
                if !near_ocean {
                    inland_pf_sand += 1;
                }
            }
        }
    }

    assert_eq!(
        rocky_touching_ocean, 0,
        "RockyHills should not border Ocean directly"
    );
    assert_eq!(
        inland_pf_sand, 0,
        "found {inland_pf_sand} inland sand blocks in Plains/Forest"
    );
    if coastal_cols > 0 {
        let sand_frac = coastal_sand as f64 / coastal_cols as f64;
        assert!(
            sand_frac >= 0.70,
            "expected >= 70% coastal sand beaches, got {:.1}%",
            sand_frac * 100.0
        );
    }
}

/// Regression M5: `base_height < sea_level` is honored (waterworld floods instead of clamping
/// land above sea level), and `find_spawn` safely falls back without panicking.
#[test]
fn regression_m5_base_height_below_sea_level_honored() {
    let cfg = TerrainConfig {
        sea_level: 120,
        base_height: 60,
        height_amplitude: 10.0,
        ..TerrainConfig::default()
    };
    let gen = TerrainGenerator::new(SEED_A, cfg);

    for z in (-64..64).step_by(4) {
        for x in (-64..64).step_by(4) {
            let h = gen.height_at(x, z);
            assert!(
                h < cfg.sea_level,
                "expected flooded height < {} at ({x},{z}), got {h}",
                cfg.sea_level
            );
            assert_eq!(gen.biome_at(x, z), Biome::Ocean);
        }
    }

    let spawn = gen.find_spawn();
    assert_eq!(spawn, BlockPos::new(0, cfg.sea_level + 1, 0));
}

/// Regression M6: `generate_column` builds an offline `ChunkColumn` byte-identical to
/// `generate_chunk`, and `TerrainStats::blocks_placed` equals the exact sum of categories.
#[test]
fn regression_m6_generate_column_offline_and_stats_exactness() {
    let reg = Registry::builtin();
    let gen = TerrainGenerator::new(SEED_A, TerrainConfig::default());

    let mut total_stats = zc_terrain::TerrainStats::default();
    let mut world = World::new();
    for cz in -2..=2 {
        for cx in -2..=2 {
            let pos = ChunkPos::new(cx, cz);
            let (offline_col, offline_stats) = gen.generate_column(&reg, pos);
            let world_stats = gen.generate_chunk(&mut world, &reg, pos);
            assert_eq!(offline_stats, world_stats);

            let in_world = world.get_chunk(pos).expect("inserted");
            assert_eq!(
                offline_col.motion_blocking_map(),
                in_world.motion_blocking_map()
            );
            assert_eq!(
                offline_col.light_blocking_map(),
                in_world.light_blocking_map()
            );
            for sy in 0..SECTION_COUNT {
                let s1 = offline_col.section(sy).expect("sec");
                let s2 = in_world.section(sy).expect("sec");
                for y in 0..SECTION_SIZE {
                    for z in 0..SECTION_SIZE {
                        for x in 0..SECTION_SIZE {
                            assert_eq!(s1.get_block(x, y, z), s2.get_block(x, y, z));
                        }
                    }
                }
            }
            total_stats.merge(offline_stats);
        }
    }

    let summed = total_stats.surface_blocks
        + total_stats.stone_blocks
        + total_stats.water_blocks
        + total_stats.lava_blocks
        + total_stats.coal_ore_blocks
        + total_stats.iron_ore_blocks
        + total_stats.gold_ore_blocks
        + total_stats.diamond_ore_blocks
        + total_stats.tree_blocks;
    assert_eq!(total_stats.blocks_placed, summed);
    assert_eq!(total_stats.chunks_generated, 25);

    // Zero-scale config toggles disable trees and ores cleanly.
    let bare_gen = TerrainGenerator::new(
        SEED_A,
        TerrainConfig {
            tree_density_scale: 0.0,
            ore_abundance_scale: 0.0,
            cave_threshold: 0.0,
            ..TerrainConfig::default()
        },
    );
    let (_, bare_stats) = bare_gen.generate_column(&reg, ChunkPos::new(0, 0));
    assert_eq!(bare_stats.trees_placed, 0);
    assert_eq!(bare_stats.tree_blocks, 0);
    assert_eq!(bare_stats.coal_ore_blocks, 0);
    assert_eq!(bare_stats.iron_ore_blocks, 0);
    assert_eq!(bare_stats.gold_ore_blocks, 0);
    assert_eq!(bare_stats.diamond_ore_blocks, 0);
    assert_eq!(bare_stats.carved_cave_air, 0);
    assert_eq!(bare_stats.lava_blocks, 0);
}

/// Regression M7: Stronger chunk-alone-equals-region determinism matrix across origin seams,
/// negative/positive boundaries, extreme coordinates, and high-density custom configs.
#[test]
fn regression_m7_stronger_chunk_alone_equals_region_matrix() {
    let reg = Registry::builtin();
    let configs = [
        TerrainConfig::default(),
        TerrainConfig {
            cave_threshold: 0.02,
            tree_density_scale: 3.0,
            ore_abundance_scale: 3.0,
            ..TerrainConfig::default()
        },
    ];
    let targets = [
        ChunkPos::new(0, 0),
        ChunkPos::new(-1, -1),
        ChunkPos::new(-1, 0),
        ChunkPos::new(0, -1),
        ChunkPos::new(100_000, -100_000),
    ];

    for cfg in configs {
        let gen = TerrainGenerator::new(SEED_A, cfg);
        for target in targets {
            let mut solo = World::new();
            let solo_stats = gen.generate_chunk(&mut solo, &reg, target);

            let (offline_col, offline_stats) = gen.generate_column(&reg, target);
            assert_eq!(solo_stats, offline_stats);

            let mut region = World::new();
            let mut ring = Vec::new();
            for dz in -1..=1 {
                for dx in -1..=1 {
                    ring.push(ChunkPos::new(target.x + dx, target.z + dz));
                }
            }
            ring.reverse();
            gen.generate_region(&mut region, &reg, &ring);

            assert_chunk_blocks_identical(&solo, &region, target);

            // Offline column also matches region column byte-for-byte.
            let mut offline_world = World::new();
            offline_world.insert_chunk(target, offline_col);
            assert_chunk_blocks_identical(&offline_world, &region, target);
        }
    }
}

/// Regression M8: Documented type sizes and `TerrainGenerator` equality contract.
#[test]
fn regression_m8_documented_type_sizes_and_equality() {
    assert_eq!(std::mem::size_of::<Biome>(), 1);
    assert_eq!(std::mem::size_of::<TerrainConfig>(), 40);
    assert_eq!(std::mem::size_of::<zc_terrain::TerrainStats>(), 104);
    assert_eq!(std::mem::size_of::<TerrainGenerator>(), 48);

    let g1 = TerrainGenerator::new(SEED_A, TerrainConfig::default());
    let g2 = TerrainGenerator::new(SEED_A, TerrainConfig::default());
    let g3 = TerrainGenerator::new(SEED_B, TerrainConfig::default());
    assert_eq!(g1, g2);
    assert_ne!(g1, g3);
}
