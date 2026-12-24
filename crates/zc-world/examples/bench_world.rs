//! Release-mode microbenchmark for `zc-world` using `std::time::Instant` (no external crates).
//!
//! Run with:
//! `cargo run --release -p zc-world --example bench_world`

use std::hint::black_box;
use std::time::{Duration, Instant};

use zc_registry::{builtin, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, SectionPos, World, MIN_Y, SECTION_COUNT};

fn bench_set_blocks(world: &mut World, reg: &Registry) -> (u32, Duration) {
    let mut ops: u32 = 0;
    let start = Instant::now();
    for cz in -2..=2_i32 {
        for cx in -2..=2_i32 {
            let base_x = cx * 16;
            let base_z = cz * 16;
            for lz in 0..16_i32 {
                for lx in 0..16_i32 {
                    let wx = base_x + lx;
                    let wz = base_z + lz;
                    let hill = ((wx.wrapping_mul(3) + wz.wrapping_mul(5)).rem_euclid(17)) - 8;
                    let surface_y = 64 + hill;
                    for y in MIN_Y..=surface_y {
                        let id = if y == MIN_Y {
                            builtin::BEDROCK
                        } else if y < surface_y - 3 {
                            builtin::STONE
                        } else if y < surface_y {
                            builtin::DIRT
                        } else {
                            builtin::GRASS_BLOCK
                        };
                        let _ = world.set_block(BlockPos::new(wx, y, wz), id, reg).unwrap();
                        ops += 1;
                    }
                }
            }
        }
    }
    let elapsed = start.elapsed();
    let _ = world.consume_dirty();
    (ops, elapsed)
}

fn bench_get_blocks(world: &World) -> (u32, Duration) {
    let mut ops: u32 = 0;
    let mut checksum: u64 = 0;
    let start = Instant::now();
    for cz in -2..=2_i32 {
        for cx in -2..=2_i32 {
            let base_x = cx * 16;
            let base_z = cz * 16;
            for y in MIN_Y..=80_i32 {
                for lz in 0..16_i32 {
                    for lx in 0..16_i32 {
                        let id = world.get_block(BlockPos::new(base_x + lx, y, base_z + lz));
                        checksum = checksum.wrapping_add(u64::from(id.get()));
                        ops += 1;
                    }
                }
            }
        }
    }
    let elapsed = start.elapsed();
    black_box(checksum);
    (ops, elapsed)
}

fn bench_snapshots(world: &World) -> (u32, Duration) {
    let mut non_empty_sections = Vec::new();
    for cp in world.sorted_chunk_positions() {
        let col = world.get_chunk(cp).unwrap();
        for sy in 0..SECTION_COUNT {
            if !col.section(sy).unwrap().is_empty() {
                non_empty_sections.push(SectionPos::new(cp.x, i32::try_from(sy).unwrap(), cp.z));
            }
        }
    }

    let mut acc: u64 = 0;
    let start = Instant::now();
    for &sp in &non_empty_sections {
        let snap = world.build_section_snapshot(sp).unwrap();
        acc = acc.wrapping_add(u64::from(snap.get_block(0, 0, 0).get()));
    }
    let elapsed = start.elapsed();
    black_box(acc);
    (u32::try_from(non_empty_sections.len()).unwrap(), elapsed)
}

fn print_row(label: &str, ops: u32, elapsed: Duration) {
    let ms = elapsed.as_secs_f64() * 1_000.0;
    let ns_per_op = (elapsed.as_secs_f64() * 1_000_000_000.0) / f64::from(ops);
    println!("{label:<15}: {ops:>10} ops | {ms:>9.3} ms | {ns_per_op:>10.2} ns/op");
}

fn main() {
    let reg = Registry::builtin();
    let mut world = World::new();

    for cz in -2..=2_i32 {
        for cx in -2..=2_i32 {
            world.insert_chunk(ChunkPos::new(cx, cz), ChunkColumn::new());
        }
    }

    let (set_ops, set_elapsed) = bench_set_blocks(&mut world, &reg);
    let (get_ops, get_elapsed) = bench_get_blocks(&world);
    let (snap_ops, snap_elapsed) = bench_snapshots(&world);

    let t_hash = Instant::now();
    let hash = black_box(world.world_hash());
    let hash_elapsed = t_hash.elapsed();

    let mem_bytes = world.memory_bytes();
    #[allow(clippy::cast_precision_loss)]
    let mem_mib = (mem_bytes as f64) / (1024.0 * 1024.0);

    println!(
        "zc-world benchmark (5x5 chunks = {} chunks, {} non-empty sections)",
        world.loaded_chunk_count(),
        snap_ops
    );
    println!("estimated world memory: {mem_bytes} bytes ({mem_mib:.2} MiB)");
    print_row("bulk set_block", set_ops, set_elapsed);
    print_row("bulk get_block", get_ops, get_elapsed);
    print_row("build snapshot", snap_ops, snap_elapsed);
    print_row("world_hash", 1, hash_elapsed);
    println!("world_hash value: 0x{hash:016x}");
}
