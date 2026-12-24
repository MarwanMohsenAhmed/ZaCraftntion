//! Benchmark for `zc-sim` (R5b) using the labelled test-double fixture.
//!
//! Run with: `cargo run --release --example bench_sim`

#![forbid(unsafe_code)]
#![allow(clippy::cast_precision_loss, clippy::manual_is_multiple_of)]

use std::hint::black_box;
use std::time::Instant;
use zc_physics::Vec3;
use zc_registry::{builtin, Registry};
use zc_sim::{InputFrame, Sim, DEFAULT_RANDOM_TICKS_PER_SECTION};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn build_terrain_fixture(reg: &Registry) -> World {
    let mut world = World::new();
    for cx in -2..=2 {
        for cz in -2..=2 {
            world.insert_chunk(ChunkPos::new(cx, cz), ChunkColumn::new());
        }
    }
    for x in -32..48 {
        for z in -32..48 {
            world
                .set_block(BlockPos::new(x, 0, z), builtin::BEDROCK, reg)
                .unwrap();
            world
                .set_block(BlockPos::new(x, 1, z), builtin::STONE, reg)
                .unwrap();
            world
                .set_block(BlockPos::new(x, 2, z), builtin::GRASS_BLOCK, reg)
                .unwrap();
        }
    }
    // Slab strip and wall for step-up and raycast targets.
    for x in 0..16 {
        world
            .set_block(BlockPos::new(x, 3, 2), builtin::OAK_SLAB_BOTTOM, reg)
            .unwrap();
        world
            .set_block(BlockPos::new(x, 4, -2), builtin::STONE, reg)
            .unwrap();
    }
    // Water pond.
    for x in 10..18 {
        for z in 10..18 {
            world
                .set_block(BlockPos::new(x, 2, z), builtin::WATER, reg)
                .unwrap();
            world
                .set_block(BlockPos::new(x, 3, z), builtin::WATER, reg)
                .unwrap();
        }
    }
    world
}

fn bench<F: FnMut()>(name: &str, ops: u64, mut f: F) {
    // Warmup.
    for _ in 0..(ops / 20).max(100) {
        f();
    }
    let start = Instant::now();
    for _ in 0..ops {
        f();
    }
    let elapsed = start.elapsed();
    let ns_per_op = elapsed.as_secs_f64() * 1.0e9 / (ops as f64);
    println!(
        "{name:<40} | {ops:>8} ops | {:>8.3} ms | {:>8.2} ns/op",
        elapsed.as_secs_f64() * 1.0e3,
        ns_per_op
    );
}

fn main() {
    let reg = Registry::builtin();
    let mut world = build_terrain_fixture(&reg);
    let chunks = world.sorted_chunk_positions();

    println!(
        "zc-sim bench (labelled test-double 5x5 terrain fixture, {} chunks)",
        chunks.len()
    );
    println!("{}", "-".repeat(78));

    // 1. Steady walk tick (no interaction).
    let mut sim_walk = Sim::new(Vec3::new(4.5, 3.0, 20.0), 1);
    sim_walk.step(&mut world, &reg, &InputFrame::default());
    let walk_in = InputFrame {
        forward: true,
        ..InputFrame::default()
    };
    let mut step_idx = 0u32;
    bench("sim.step (flat walk)", 100_000, || {
        if step_idx % 40 == 0 {
            sim_walk.player_mut().feet = Vec3::new(4.5, 3.0, 20.0);
        }
        step_idx = step_idx.wrapping_add(1);
        let r = sim_walk.step(&mut world, &reg, &walk_in);
        black_box(r.tick);
    });

    // 2. Movement + raycast break/place action tick (toggling target cell).
    let mut sim_act = Sim::new(Vec3::new(4.5, 3.0, 1.5), 2);
    sim_act.step(&mut world, &reg, &InputFrame::default());
    let mut toggle = false;
    bench("sim.step (walk + raycast break/place)", 100_000, || {
        toggle = !toggle;
        sim_act.player_mut().feet = Vec3::new(4.5, 3.0, 1.5);
        let input = InputFrame {
            forward: false,
            yaw: 0.0,
            pitch: -0.05,
            break_held: toggle,
            place_held: !toggle,
            hotbar_select: Some(2),
            ..InputFrame::default()
        };
        let r = sim_act.step(&mut world, &reg, &input);
        black_box(r.edits.len());
    });

    // 3. Swim tick in water pond.
    let mut sim_swim = Sim::new(Vec3::new(14.0, 2.5, 14.0), 3);
    let swim_in = InputFrame {
        forward: true,
        jump: true,
        ..InputFrame::default()
    };
    let mut swim_idx = 0u32;
    bench("sim.step (swim in water)", 100_000, || {
        if swim_idx % 20 == 0 {
            sim_swim.player_mut().feet = Vec3::new(14.0, 2.5, 14.0);
        }
        swim_idx = swim_idx.wrapping_add(1);
        let r = sim_swim.step(&mut world, &reg, &swim_in);
        black_box(r.medium);
    });

    // 4. Random tick sampling across 25 chunks (3 per section = 1,200 positions).
    let mut sim_rng = Sim::new(Vec3::ZERO, 4);
    let mut rand_buf = Vec::new();
    bench("sample_random_ticks (25 chunks x 3)", 10_000, || {
        sim_rng.sample_random_ticks(&chunks, DEFAULT_RANDOM_TICKS_PER_SECTION, &mut rand_buf);
        black_box(rand_buf.len());
    });

    // 5. Scheduled update queue: schedule 64 + drain 64.
    let mut sim_sched = Sim::new(Vec3::ZERO, 5);
    let mut due_buf = Vec::new();
    bench("scheduled_queue (64 push + drain)", 50_000, || {
        for i in 0..64i32 {
            let _ = sim_sched.schedule_update(
                BlockPos::new(i, 4, 0),
                0,
                i8::try_from(i % 4).unwrap_or(0),
            );
        }
        sim_sched.take_due_updates(&mut due_buf);
        black_box(due_buf.len());
    });
}
