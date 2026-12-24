//! Release-mode benchmark for `zc-lighting` on a 5×5-chunk terrain-like fixture.

use std::time::Instant;
use zc_lighting::{LightEngine, LightStats};
use zc_registry::{builtin, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World, MIN_Y};

fn build_terrain_fixture(reg: &Registry) -> (World, Vec<ChunkPos>) {
    let mut world = World::new();
    let mut chunks = Vec::with_capacity(25);
    for cz in -2..=2 {
        for cx in -2..=2 {
            let cpos = ChunkPos::new(cx, cz);
            world.insert_chunk(cpos, ChunkColumn::new());
            chunks.push(cpos);
        }
    }

    // Terrain ground with deterministic height variation (y = 20..=36), bedrock at MIN_Y.
    for &cpos in &chunks {
        let bx = cpos.min_block_x();
        let bz = cpos.min_block_z();
        for lz in 0..16 {
            for lx in 0..16 {
                let wx = bx + lx;
                let wz = bz + lz;
                let hill = ((wx * 7 + wz * 13).rem_euclid(17)) / 2;
                let surface_y = 24 + hill;
                world
                    .set_block(BlockPos::new(wx, MIN_Y, wz), builtin::BEDROCK, reg)
                    .unwrap();
                for y in 0..surface_y {
                    world
                        .set_block(BlockPos::new(wx, y, wz), builtin::STONE, reg)
                        .unwrap();
                }
                world
                    .set_block(BlockPos::new(wx, surface_y, wz), builtin::GRASS_BLOCK, reg)
                    .unwrap();
            }
        }
    }

    // Carve an underground cave pocket at x = -8..=8, y = 8..=14, z = -8..=8.
    for y in 8..=14 {
        for z in -8..=8 {
            for x in -8..=8 {
                if x * x + z * z <= 64 {
                    world
                        .set_block(BlockPos::new(x, y, z), builtin::AIR, reg)
                        .unwrap();
                }
            }
        }
    }

    // Plant deterministic trees (oak_log trunk + 3x3x2 oak_leaves canopy) across chunks.
    for cz in -2i32..=2 {
        for cx in -2i32..=2 {
            let tx = cx * 16 + 7;
            let tz = cz * 16 + 7;
            let hill = ((tx * 7 + tz * 13).rem_euclid(17)) / 2;
            let base_y = 25 + hill;
            for dy in 0..5 {
                world
                    .set_block(BlockPos::new(tx, base_y + dy, tz), builtin::OAK_LOG, reg)
                    .unwrap();
            }
            for dy in 3..=5 {
                for dz in -2..=2 {
                    for dx in -2..=2 {
                        if dx == 0 && dz == 0 && dy < 5 {
                            continue;
                        }
                        world
                            .set_block(
                                BlockPos::new(tx + dx, base_y + dy, tz + dz),
                                builtin::OAK_LEAVES,
                                reg,
                            )
                            .unwrap();
                    }
                }
            }
        }
    }

    // Scattered torches on surface and inside cave pocket.
    let torch_coords = [
        (0, 9, 0),
        (4, 9, -3),
        (-4, 9, 4),
        (3, 29, 3),
        (-12, 28, 10),
        (18, 30, -14),
        (-20, 27, -18),
        (24, 29, 20),
    ];
    for (x, y, z) in torch_coords {
        world
            .set_block(BlockPos::new(x, y, z), builtin::TORCH, reg)
            .unwrap();
    }

    (world, chunks)
}

#[allow(clippy::cast_precision_loss)] // display-only timing math
fn print_row(name: &str, ops: u64, elapsed_ns: u128, stats: LightStats) {
    let ms = elapsed_ns as f64 / 1_000_000.0;
    let ns_per_op = elapsed_ns as f64 / ops as f64;
    println!(
        "{name:<28} | ops={ops:<4} | elapsed={ms:>8.3} ms | {ns_per_op:>10.1} ns/op | visited={:<7} | sky_chg={:<7} | blk_chg={:<6} | peak_q={}",
        stats.cells_visited,
        stats.sky_cells_changed,
        stats.block_cells_changed,
        stats.peak_queue_len
    );
}

fn main() {
    let reg = Registry::builtin();
    let (mut world, chunks) = build_terrain_fixture(&reg);
    let mut engine = LightEngine::new();

    println!(
        "Struct sizes: LightEngine={} B, LightStats={} B",
        std::mem::size_of::<LightEngine>(),
        std::mem::size_of::<LightStats>()
    );
    println!(
        "Fixture: 5x5 chunks ({} chunks), initial world memory = {} bytes",
        chunks.len(),
        world.memory_bytes()
    );

    // 1. Full relight_chunks of all 25 chunks.
    let t0 = Instant::now();
    let full_stats = engine.relight_chunks(&mut world, &reg, &chunks);
    let full_ns = t0.elapsed().as_nanos();
    print_row("relight_chunks (25 chunks)", 1, full_ns, full_stats);

    // Verify open-sky sections stayed unallocated.
    let mut uniform_sky_sections = 0usize;
    for &cpos in &chunks {
        let col = world.get_chunk(cpos).unwrap();
        for sy in 0..16 {
            let sec = col.section(sy).unwrap();
            if !sec.has_sky_light_storage() && sec.sky_light_uniform() == 15 {
                uniform_sky_sections += 1;
            }
        }
    }
    println!(
        "Post-relight: world memory = {} bytes, uniform open-sky sections = {}/{}",
        world.memory_bytes(),
        uniform_sky_sections,
        chunks.len() * 16
    );

    // Warm-up incremental edit so queues are pre-sized.
    let torch_pos = BlockPos::new(10, 35, 10);
    let old = world.set_block(torch_pos, builtin::TORCH, &reg).unwrap();
    let _ = engine.on_block_changed(&mut world, &reg, torch_pos, old, builtin::TORCH);
    let old = world.set_block(torch_pos, builtin::AIR, &reg).unwrap();
    let _ = engine.on_block_changed(&mut world, &reg, torch_pos, old, builtin::AIR);

    // 2 & 3. Incremental torch place & remove (averaged over 50 iterations).
    let iters = 50u64;
    let mut place_ns = 0u128;
    let mut remove_ns = 0u128;
    let mut last_place_stats = LightStats::default();
    let mut last_remove_stats = LightStats::default();
    for _ in 0..iters {
        let old = world.set_block(torch_pos, builtin::TORCH, &reg).unwrap();
        let t = Instant::now();
        last_place_stats =
            engine.on_block_changed(&mut world, &reg, torch_pos, old, builtin::TORCH);
        place_ns += t.elapsed().as_nanos();

        let old = world.set_block(torch_pos, builtin::AIR, &reg).unwrap();
        let t = Instant::now();
        last_remove_stats = engine.on_block_changed(&mut world, &reg, torch_pos, old, builtin::AIR);
        remove_ns += t.elapsed().as_nanos();
    }
    print_row("incremental torch place", iters, place_ns, last_place_stats);
    print_row(
        "incremental torch remove",
        iters,
        remove_ns,
        last_remove_stats,
    );

    // 4. Incremental roof place over an open-sky column (averaged over 50 iterations).
    let roof_pos = BlockPos::new(-5, 60, -5);
    let mut roof_place_ns = 0u128;
    let mut last_roof_stats = LightStats::default();
    for _ in 0..iters {
        let old = world.set_block(roof_pos, builtin::STONE, &reg).unwrap();
        let t = Instant::now();
        last_roof_stats = engine.on_block_changed(&mut world, &reg, roof_pos, old, builtin::STONE);
        roof_place_ns += t.elapsed().as_nanos();

        let old = world.set_block(roof_pos, builtin::AIR, &reg).unwrap();
        let _ = engine.on_block_changed(&mut world, &reg, roof_pos, old, builtin::AIR);
    }
    print_row(
        "incremental roof place",
        iters,
        roof_place_ns,
        last_roof_stats,
    );
}
