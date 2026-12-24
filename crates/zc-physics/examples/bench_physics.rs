//! Benchmark for `zc-physics` hot-path operations on a 5x5-chunk terrain-like fixture.
//!
//! Run with: `cargo run --release -p zc-physics --example bench_physics`

#![forbid(unsafe_code)]

use std::hint::black_box;
use std::time::Instant;
use zc_physics::{is_aabb_free, move_and_collide, query_aabb_medium, raycast, Aabb, Vec3};
use zc_registry::{builtin, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn build_terrain_fixture() -> (Registry, World) {
    let reg = Registry::builtin();
    let mut world = World::new();

    for cx in -2..=2 {
        for cz in -2..=2 {
            world.insert_chunk(ChunkPos::new(cx, cz), ChunkColumn::new());
        }
    }

    // Layered terrain: stone y=0..=3, dirt y=4, grass y=5, plus slab steps, walls, water pool.
    for x in -32..48 {
        for z in -32..48 {
            for y in 0..=3 {
                world
                    .set_block(BlockPos::new(x, y, z), builtin::STONE, &reg)
                    .unwrap();
            }
            world
                .set_block(BlockPos::new(x, 4, z), builtin::DIRT, &reg)
                .unwrap();
            world
                .set_block(BlockPos::new(x, 5, z), builtin::GRASS_BLOCK, &reg)
                .unwrap();
        }
    }

    // Slab staircase along x = 6, z = 0..=15.
    for z in 0..=15 {
        world
            .set_block(BlockPos::new(6, 6, z), builtin::OAK_SLAB_BOTTOM, &reg)
            .unwrap();
    }
    // Stone wall along x = 12, y = 6..=8, z = 0..=15.
    for y in 6..=8 {
        for z in 0..=15 {
            world
                .set_block(BlockPos::new(12, y, z), builtin::STONE, &reg)
                .unwrap();
        }
    }
    // Water pool at x = -8..=-2, y = 5, z = 0..=6.
    for x in -8..=-2 {
        for z in 0..=6 {
            world
                .set_block(BlockPos::new(x, 5, z), builtin::WATER, &reg)
                .unwrap();
        }
    }

    (reg, world)
}

#[allow(clippy::cast_precision_loss)]
fn bench<F: FnMut()>(name: &str, iters: u64, mut f: F) {
    // Warmup
    for _ in 0..10_000 {
        f();
    }
    let start = Instant::now();
    for _ in 0..iters {
        f();
    }
    let elapsed = start.elapsed();
    let ns_per_op = elapsed.as_secs_f64() * 1.0e9 / (iters as f64);
    println!(
        "{name:<32} | {iters:>10} ops | {:>8.3} ms | {:>8.2} ns/op",
        elapsed.as_secs_f64() * 1.0e3,
        ns_per_op
    );
}

fn main() {
    let (reg, world) = build_terrain_fixture();
    println!(
        "zc-physics bench (5x5 chunks = {} loaded chunks, test-double world)",
        world.loaded_chunk_count()
    );

    let flat_player = Aabb::from_player_feet(Vec3::new(2.5, 6.0, 8.5));
    bench("move_and_collide (flat walk)", 500_000, || {
        let res = move_and_collide(
            &world,
            &reg,
            black_box(flat_player),
            black_box(Vec3::new(0.215, -0.07, 0.05)),
        );
        black_box(res);
    });

    let slab_player = Aabb::from_player_feet(Vec3::new(5.6, 6.0, 8.5));
    bench("move_and_collide (slab step-up)", 500_000, || {
        let res = move_and_collide(
            &world,
            &reg,
            black_box(slab_player),
            black_box(Vec3::new(0.35, -0.07, 0.0)),
        );
        black_box(res);
    });

    let wall_player = Aabb::from_player_feet(Vec3::new(11.6, 6.0, 8.5));
    bench("move_and_collide (wall slide)", 500_000, || {
        let res = move_and_collide(
            &world,
            &reg,
            black_box(wall_player),
            black_box(Vec3::new(0.35, -0.07, 0.25)),
        );
        black_box(res);
    });

    bench("raycast (5-block hit)", 500_000, || {
        let hit = raycast(
            &world,
            &reg,
            black_box(Vec3::new(9.5, 7.62, 8.5)),
            black_box(Vec3::new(0.95, -0.25, 0.15)),
            5.0,
        );
        black_box(hit);
    });

    bench("raycast (5-block air miss)", 500_000, || {
        let hit = raycast(
            &world,
            &reg,
            black_box(Vec3::new(2.5, 10.0, 8.5)),
            black_box(Vec3::new(0.6, 0.7, 0.3)),
            5.0,
        );
        black_box(hit);
    });

    let water_player = Aabb::from_player_feet(Vec3::new(-5.5, 5.2, 3.5));
    bench("query_aabb_medium (water)", 500_000, || {
        let m = query_aabb_medium(&world, &reg, black_box(water_player));
        black_box(m);
    });

    bench("is_aabb_free (player)", 500_000, || {
        let free = is_aabb_free(&world, &reg, black_box(flat_player));
        black_box(free);
    });
}
