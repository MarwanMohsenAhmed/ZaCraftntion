//! Benchmark and visual sanity check for `zc-terrain`.
//!
//! Generates 5x5 and 9x9 chunk regions (fresh `World` each), prints elapsed
//! timing, `ms/chunk`, `TerrainStats`, world memory estimate, the 5x5 fixed-seed
//! `world_hash()` (plus a self-contained terrain block hash), and 64x64 ASCII
//! heightmap and biome maps (1 char = 4x4 columns = 256x256 blocks).

#![allow(clippy::cast_precision_loss)] // test/bench statistics math only
use std::time::Instant;
use zc_registry::Registry;
use zc_terrain::{Biome, TerrainConfig, TerrainGenerator};
use zc_world::{ChunkPos, World, SECTION_COUNT, SECTION_SIZE};

const FIXED_SEED: u64 = 0x5A43_5232_2026_0001;

fn make_chunk_grid(half_extent: i32) -> Vec<ChunkPos> {
    let mut chunks = Vec::new();
    for cz in -half_extent..=half_extent {
        for cx in -half_extent..=half_extent {
            chunks.push(ChunkPos::new(cx, cz));
        }
    }
    chunks
}

/// Self-contained FNV-1a 64-bit hash over sorted chunks' block state IDs only.
///
/// Independent of `zc-world`'s internal `world_hash()` byte layout so terrain
/// block output can be compared verbatim even when swapping test doubles for
/// the real `zc-world` crate.
fn terrain_blocks_hash(world: &World) -> u64 {
    const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x0100_0000_01b3;
    let mut h = FNV_OFFSET;
    let mut feed = |bytes: &[u8]| {
        for &b in bytes {
            h ^= u64::from(b);
            h = h.wrapping_mul(FNV_PRIME);
        }
    };

    for cpos in world.sorted_chunk_positions() {
        feed(&cpos.x.to_le_bytes());
        feed(&cpos.z.to_le_bytes());
        let col = world.get_chunk(cpos).expect("sorted chunk exists");
        for sy in 0..SECTION_COUNT {
            let sec = col.section(sy).expect("in-bounds section");
            for y in 0..SECTION_SIZE {
                for z in 0..SECTION_SIZE {
                    for x in 0..SECTION_SIZE {
                        let id = sec.get_block(x, y, z).get();
                        feed(&id.to_le_bytes());
                    }
                }
            }
        }
    }
    h
}

fn height_to_ascii(h: i32, sea: i32) -> char {
    if h < sea - 8 {
        '~'
    } else if h < sea {
        '-'
    } else if h < sea + 4 {
        '.'
    } else if h < sea + 10 {
        ':'
    } else if h < sea + 16 {
        '+'
    } else if h < sea + 24 {
        '#'
    } else if h < sea + 34 {
        '^'
    } else {
        'M'
    }
}

#[allow(clippy::too_many_lines)] // linear benchmark/report script
fn main() {
    let registry = Registry::builtin();
    let config = TerrainConfig::default();
    let gen = TerrainGenerator::new(FIXED_SEED, config);

    println!("=== zc-terrain Benchmark & Visual Sanity ===");
    println!("Fixed seed: 0x{FIXED_SEED:016x} ({FIXED_SEED})");
    println!("Config: {config:?}");
    println!("Spawn: {}", gen.find_spawn());
    println!();

    // 5x5 region
    let chunks_5x5 = make_chunk_grid(2);
    let mut world_5x5 = World::new();
    let t0 = Instant::now();
    let stats_5x5 = gen.generate_region(&mut world_5x5, &registry, &chunks_5x5);
    let elapsed_5x5 = t0.elapsed();
    let ms_5x5 = elapsed_5x5.as_secs_f64() * 1000.0;
    let hash_5x5 = world_5x5.world_hash();
    let blk_hash_5x5 = terrain_blocks_hash(&world_5x5);

    println!(
        "[5x5 = {} chunks] elapsed: {:.3} ms ({:.3} ms/chunk) | memory: {} bytes ({:.2} MiB)",
        chunks_5x5.len(),
        ms_5x5,
        ms_5x5 / (chunks_5x5.len() as f64),
        world_5x5.memory_bytes(),
        world_5x5.memory_bytes() as f64 / (1024.0 * 1024.0)
    );
    println!("  5x5 world_hash():        0x{hash_5x5:016x}");
    println!("  5x5 terrain_blocks_hash: 0x{blk_hash_5x5:016x}");
    println!("  stats: {stats_5x5:?}");
    println!();

    // 9x9 region
    let chunks_9x9 = make_chunk_grid(4);
    let mut world_9x9 = World::new();
    let t1 = Instant::now();
    let stats_9x9 = gen.generate_region(&mut world_9x9, &registry, &chunks_9x9);
    let elapsed_9x9 = t1.elapsed();
    let ms_9x9 = elapsed_9x9.as_secs_f64() * 1000.0;

    println!(
        "[9x9 = {} chunks] elapsed: {:.3} ms ({:.3} ms/chunk) | memory: {} bytes ({:.2} MiB)",
        chunks_9x9.len(),
        ms_9x9,
        ms_9x9 / (chunks_9x9.len() as f64),
        world_9x9.memory_bytes(),
        world_9x9.memory_bytes() as f64 / (1024.0 * 1024.0)
    );
    println!("  stats: {stats_9x9:?}");
    println!();

    // 16x16 sample stats (ores, caves, heights, biomes)
    let mut chunks_16x16 = Vec::with_capacity(256);
    for cz in -8..8 {
        for cx in -8..8 {
            chunks_16x16.push(ChunkPos::new(cx, cz));
        }
    }
    let mut world_16 = World::new();
    let t2 = Instant::now();
    let stats_16 = gen.generate_region(&mut world_16, &registry, &chunks_16x16);
    let ms_16 = t2.elapsed().as_secs_f64() * 1000.0;
    let underground_vol = stats_16.stone_blocks
        + stats_16.carved_cave_air
        + stats_16.lava_blocks
        + stats_16.coal_ore_blocks
        + stats_16.iron_ore_blocks
        + stats_16.gold_ore_blocks
        + stats_16.diamond_ore_blocks;
    let cave_frac = (stats_16.carved_cave_air as f64) / (underground_vol.max(1) as f64);

    let mut min_h = i32::MAX;
    let mut max_h = i32::MIN;
    let mut sum_h: i64 = 0;
    let mut below_sea: u64 = 0;
    let mut biome_counts = [0u64; 5];
    let mut adj_pairs: u64 = 0;
    let mut adj_gt3: u64 = 0;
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
            match gen.biome_at(x, z) {
                Biome::Ocean => biome_counts[0] += 1,
                Biome::Plains => biome_counts[1] += 1,
                Biome::Forest => biome_counts[2] += 1,
                Biome::Desert => biome_counts[3] += 1,
                Biome::RockyHills => biome_counts[4] += 1,
            }
            if x + 1 < 128 {
                let d = (gen.height_at(x + 1, z) - h).abs();
                adj_pairs += 1;
                if d > 3 {
                    adj_gt3 += 1;
                }
                max_delta = max_delta.max(d);
            }
            if z + 1 < 128 {
                let d = (gen.height_at(x, z + 1) - h).abs();
                adj_pairs += 1;
                if d > 3 {
                    adj_gt3 += 1;
                }
                max_delta = max_delta.max(d);
            }
        }
    }

    let total_cols = 256.0 * 256.0;
    println!(
        "[16x16 = 256 chunks] elapsed: {:.3} ms ({:.3} ms/chunk)",
        ms_16,
        ms_16 / 256.0
    );
    println!(
        "  Heights: min={min_h}, mean={:.2}, max={max_h}, below_sea={:.2}%",
        sum_h as f64 / total_cols,
        (below_sea as f64) * 100.0 / total_cols
    );
    println!(
        "  Continuity: max |dh|={max_delta}, pairs with |dh|>3: {adj_gt3}/{adj_pairs} ({:.4}%)",
        (adj_gt3 as f64) * 100.0 / (adj_pairs as f64)
    );
    println!(
        "  Biomes (16x16): Ocean={:.1}%, Plains={:.1}%, Forest={:.1}%, Desert={:.1}%, RockyHills={:.1}%",
        biome_counts[0] as f64 * 100.0 / total_cols,
        biome_counts[1] as f64 * 100.0 / total_cols,
        biome_counts[2] as f64 * 100.0 / total_cols,
        biome_counts[3] as f64 * 100.0 / total_cols,
        biome_counts[4] as f64 * 100.0 / total_cols,
    );
    println!(
        "  Caves: carved_air={}, lava={}, underground_vol={}, cave_air_frac={:.2}%",
        stats_16.carved_cave_air,
        stats_16.lava_blocks,
        underground_vol,
        cave_frac * 100.0
    );
    println!(
        "  Ores (16x16): coal={} ({:.2}/chunk), iron={} ({:.2}/chunk), gold={} ({:.2}/chunk), diamond={} ({:.2}/chunk)",
        stats_16.coal_ore_blocks,
        stats_16.coal_ore_blocks as f64 / 256.0,
        stats_16.iron_ore_blocks,
        stats_16.iron_ore_blocks as f64 / 256.0,
        stats_16.gold_ore_blocks,
        stats_16.gold_ore_blocks as f64 / 256.0,
        stats_16.diamond_ore_blocks,
        stats_16.diamond_ore_blocks as f64 / 256.0,
    );
    println!(
        "  Trees (16x16): {} trunks ({:.2}/chunk), {} tree blocks",
        stats_16.trees_placed,
        stats_16.trees_placed as f64 / 256.0,
        stats_16.tree_blocks
    );
    println!();

    // ASCII Heightmap (64x64 chars, 1 char = 4x4 columns => 256x256 blocks centered at origin)
    println!("=== ASCII Heightmap (64x64 chars, 1 char = 4x4 cols, x/z in -128..128) ===");
    println!("Legend: ~ deep ocean (<55), - shallow (<63), . low (63..66), : plains (67..72), + hills (73..78), # highland (79..86), ^ rocky (87..96), M peak (97+)");
    for rz in 0..64 {
        let wz = -128 + rz * 4;
        let mut line = String::with_capacity(64);
        for rx in 0..64 {
            let wx = -128 + rx * 4;
            line.push(height_to_ascii(gen.height_at(wx, wz), config.sea_level));
        }
        println!("{line}");
    }
    println!();

    // ASCII Biome Map (64x64 chars, 1 char = 4x4 columns)
    println!("=== ASCII Biome Map (64x64 chars, 1 char = 4x4 cols, x/z in -128..128) ===");
    println!("Legend: ~ Ocean, . Plains, T Forest, D Desert, ^ RockyHills");
    for rz in 0..64 {
        let wz = -128 + rz * 4;
        let mut line = String::with_capacity(64);
        for rx in 0..64 {
            let wx = -128 + rx * 4;
            line.push(gen.biome_at(wx, wz).ascii_char());
        }
        println!("{line}");
    }
}
