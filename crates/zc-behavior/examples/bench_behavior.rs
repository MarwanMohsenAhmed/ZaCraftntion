//! Sandbox micro-benchmark for `zc-behavior` (fluid step, falling step, and redstone wire-line settle).
//!
//! Run with: `cargo run --release -p zc-behavior --example bench_behavior`
//! Note: measurements are sandbox-VM numbers, NOT target Ryzen 5 3400G / Vega numbers.

#![allow(clippy::cast_precision_loss, clippy::too_many_lines)] // bench harness
use std::collections::VecDeque;
use std::hint::black_box;
use std::time::Instant;

use zc_behavior::BehaviorEngine;
use zc_registry::{builtin, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn main() {
    let registry = Registry::builtin();
    let mut engine = BehaviorEngine::new();
    let ops: u64 = 500_000;

    // 1. One fluid step (water source spreading horizontally into 4 air cells, reset each iter).
    let mut fluid_world = World::new();
    fluid_world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    let fpos = BlockPos::new(8, 1, 8);
    fluid_world
        .set_block(BlockPos::new(8, 0, 8), builtin::STONE, &registry)
        .unwrap();
    fluid_world
        .set_block(fpos, builtin::WATER, &registry)
        .unwrap();
    let neighbors = [
        BlockPos::new(8, 1, 9),
        BlockPos::new(8, 1, 7),
        BlockPos::new(9, 1, 8),
        BlockPos::new(7, 1, 8),
    ];

    let mut fluid_edits: usize = 0;
    let start_fluid = Instant::now();
    for i in 0..ops {
        let outcome = engine.scheduled_update(&mut fluid_world, &registry, fpos, i);
        fluid_edits = fluid_edits.wrapping_add(outcome.edits.len());
        black_box(&outcome);
        for &n in &neighbors {
            let _ = fluid_world.set_block(n, builtin::AIR, &registry);
        }
    }
    let elapsed_fluid = start_fluid.elapsed();

    // 2. One fluid step (stable ocean no-op hot path).
    let mut ocean_world = World::new();
    ocean_world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    for x in 6..=10 {
        for z in 6..=10 {
            ocean_world
                .set_block(BlockPos::new(x, 0, z), builtin::STONE, &registry)
                .unwrap();
            ocean_world
                .set_block(BlockPos::new(x, 1, z), builtin::WATER, &registry)
                .unwrap();
        }
    }
    let mut ocean_edits: usize = 0;
    let start_ocean = Instant::now();
    for i in 0..ops {
        let outcome = engine.scheduled_update(&mut ocean_world, &registry, fpos, i);
        ocean_edits = ocean_edits.wrapping_add(outcome.edits.len());
        black_box(&outcome);
    }
    let elapsed_ocean = start_ocean.elapsed();

    // 3. One falling step (sand moving down 1 cell into air, reset each iter).
    let mut fall_world = World::new();
    fall_world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    let spos = BlockPos::new(8, 10, 8);
    let below = BlockPos::new(8, 9, 8);
    fall_world
        .set_block(spos, builtin::SAND, &registry)
        .unwrap();

    let mut fall_edits: usize = 0;
    let start_fall = Instant::now();
    for i in 0..ops {
        let outcome = engine.scheduled_update(&mut fall_world, &registry, spos, i);
        fall_edits = fall_edits.wrapping_add(outcome.edits.len());
        black_box(&outcome);
        let _ = fall_world.set_block(below, builtin::AIR, &registry);
        let _ = fall_world.set_block(spos, builtin::SAND, &registry);
    }
    let elapsed_fall = start_fall.elapsed();

    // 4. One 16-cell redstone wire-line settle (lever ON -> 15..=0 decay + end lamp, reset each iter).
    let wire_ops: u64 = 50_000;
    let mut red_world = World::new();
    red_world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    red_world.insert_chunk(ChunkPos::new(1, 0), ChunkColumn::new());
    for x in 0..=18 {
        red_world
            .set_block(BlockPos::new(x, 0, 8), builtin::STONE, &registry)
            .unwrap();
        red_world
            .set_block(BlockPos::new(x, 0, 9), builtin::STONE, &registry)
            .unwrap();
    }
    let lever_pos = BlockPos::new(0, 1, 8);
    let lamp_pos = BlockPos::new(15, 1, 9);
    red_world
        .set_block(lever_pos, builtin::LEVER_ON, &registry)
        .unwrap();
    for x in 1..=16 {
        red_world
            .set_block(BlockPos::new(x, 1, 8), builtin::REDSTONE_WIRE_0, &registry)
            .unwrap();
    }
    red_world
        .set_block(lamp_pos, builtin::REDSTONE_LAMP, &registry)
        .unwrap();

    let mut red_edits: usize = 0;
    let mut queue: VecDeque<(u64, BlockPos)> = VecDeque::with_capacity(64);
    let start_red = Instant::now();
    for iter in 0..wire_ops {
        queue.clear();
        for req in engine.neighbor_changed(&red_world, lever_pos) {
            queue.push_back((req.delay_ticks, req.pos));
        }
        while let Some((due_tick, pos)) = queue.pop_front() {
            let outcome = engine.scheduled_update(&mut red_world, &registry, pos, due_tick);
            red_edits = red_edits.wrapping_add(outcome.edits.len());
            for req in &outcome.schedule {
                queue.push_back((due_tick + req.delay_ticks, req.pos));
            }
        }
        black_box(iter);
        for x in 1..=16 {
            let _ =
                red_world.set_block(BlockPos::new(x, 1, 8), builtin::REDSTONE_WIRE_0, &registry);
        }
        let _ = red_world.set_block(lamp_pos, builtin::REDSTONE_LAMP, &registry);
    }
    let elapsed_red = start_red.elapsed();

    println!("zc-behavior sandbox benchmark ({ops} ops for fluid/falling, {wire_ops} settles for redstone; includes per-iter world reset)");
    println!(
        "  fluid_step (4-way spread + reset): total={:.3} ms | {:.2} ns/op | edits={}",
        elapsed_fluid.as_secs_f64() * 1000.0,
        elapsed_fluid.as_nanos() as f64 / ops as f64,
        fluid_edits
    );
    println!(
        "  fluid_step (stable ocean no-op)  : total={:.3} ms | {:.2} ns/op | edits={}",
        elapsed_ocean.as_secs_f64() * 1000.0,
        elapsed_ocean.as_nanos() as f64 / ops as f64,
        ocean_edits
    );
    println!(
        "  falling_step (1-cell fall + reset): total={:.3} ms | {:.2} ns/op | edits={}",
        elapsed_fall.as_secs_f64() * 1000.0,
        elapsed_fall.as_nanos() as f64 / ops as f64,
        fall_edits
    );
    println!(
        "  redstone_wire_line_settle (16-cell + lamp + reset): total={:.3} ms | {:.2} ns/settle | edits={}",
        elapsed_red.as_secs_f64() * 1000.0,
        elapsed_red.as_nanos() as f64 / wire_ops as f64,
        red_edits
    );
}
