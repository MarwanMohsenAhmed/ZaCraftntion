//! Hands-on probe for `zc-terrain`: ASCII biome + height maps for a seed,
//! generation stats for a 5x5 chunk region, spawn point, and a
//! determinism check (same chunk generated twice, byte-identical).
//!
//! Run: `cargo run -p zc-terrain --example terrain_probe`
//!      `cargo run -p zc-terrain --example terrain_probe -- 42`
//!      `cargo run -p zc-terrain --example terrain_probe -- --release` (timing)

#![forbid(unsafe_code)]

use std::time::Instant;

use zc_registry::Registry;
use zc_terrain::{TerrainConfig, TerrainGenerator, TerrainStats};
use zc_world::ChunkPos;

fn main() {
    let seed = std::env::args()
        .nth(1)
        .and_then(|arg| arg.parse::<u64>().ok())
        .unwrap_or(0x5a43_5232_2026_0001);
    let registry = Registry::builtin();
    let generator = TerrainGenerator::new(seed, TerrainConfig::default());

    println!("== zc-terrain probe ==");
    println!("seed: {seed} ({seed:#x})   sea level: 63");
    let spawn = generator.find_spawn();
    println!("find_spawn: ({}, {}, {})", spawn.x, spawn.y, spawn.z);
    println!();

    println!("-- biome map (x,z in -128..128, sampled every 4 blocks) --");
    println!("   ~ ocean   . plains   T forest   D desert   ^ rocky hills");
    for z in (-128..128).step_by(4) {
        let mut row = String::new();
        for x in (-128..128).step_by(4) {
            row.push(generator.biome_at(x, z).ascii_char());
        }
        println!("{row}");
    }
    println!();

    println!("-- height map (same area, digit = (height-40)/8 clamped 0..9) --");
    for z in (-128..128).step_by(4) {
        let mut row = String::new();
        for x in (-128..128).step_by(4) {
            let digit = ((generator.height_at(x, z) - 40) / 8).clamp(0, 9);
            row.push(char::from_digit(digit.cast_unsigned(), 10).unwrap_or('?'));
        }
        println!("{row}");
    }
    println!();

    let start = Instant::now();
    let mut total = TerrainStats::default();
    for cx in -2..=2 {
        for cz in -2..=2 {
            let (_column, stats) = generator.generate_column(&registry, ChunkPos::new(cx, cz));
            total.merge(stats);
        }
    }
    let elapsed = start.elapsed();
    println!("-- 5x5 chunks generated in {elapsed:?} --");
    println!(
        "blocks placed {} | surface {} | stone {} | water {} | lava {}",
        total.blocks_placed,
        total.surface_blocks,
        total.stone_blocks,
        total.water_blocks,
        total.lava_blocks
    );
    println!(
        "cave air carved {} | ores coal {} iron {} gold {} diamond {}",
        total.carved_cave_air,
        total.coal_ore_blocks,
        total.iron_ore_blocks,
        total.gold_ore_blocks,
        total.diamond_ore_blocks
    );
    println!(
        "trees {} ({} tree blocks)",
        total.trees_placed, total.tree_blocks
    );
    println!();

    println!("-- determinism: chunk (2,-3) generated twice --");
    let (a, _) = generator.generate_column(&registry, ChunkPos::new(2, -3));
    let (b, _) = generator.generate_column(&registry, ChunkPos::new(2, -3));
    let mut identical = true;
    for lx in 0..16 {
        for lz in 0..16 {
            for y in zc_world::MIN_Y..=zc_world::MAX_Y {
                if a.get_block(lx, y, lz) != b.get_block(lx, y, lz) {
                    identical = false;
                }
            }
        }
    }
    println!("all 65,536 cells identical: {identical}");
    let other = TerrainGenerator::new(seed ^ 1, TerrainConfig::default());
    let height_sum = |gen: &TerrainGenerator| -> i64 {
        (-64..64)
            .step_by(8)
            .flat_map(|x| (-64..64).step_by(8).map(move |z| (x, z)))
            .map(|(x, z)| i64::from(gen.height_at(x, z)))
            .sum()
    };
    println!(
        "sampled height sum: seed {seed} -> {}, seed {} -> {} (different world)",
        height_sum(&generator),
        seed ^ 1,
        height_sum(&other)
    );
}
