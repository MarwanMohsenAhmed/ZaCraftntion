//! Sandbox micro-benchmark for `zc-behavior` (fluid step, falling step, redstone wire-line
//! settle, TNT radius-4 explosion, 12-block piston push, and repeat command-block trigger tick).
//!
//! Run with: `cargo run --release -p zc-behavior --example bench_behavior`
//! Note: measurements are sandbox-VM numbers, NOT target owner-hardware numbers.

#![allow(clippy::cast_precision_loss, clippy::too_many_lines)] // bench harness
use std::collections::VecDeque;
use std::hint::black_box;
use std::time::Instant;

use zc_behavior::BehaviorEngine;
use zc_registry::{builtin, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, Direction, World};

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
        for req in engine.neighbor_changed(&registry, &red_world, lever_pos) {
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

    // 5. One TNT radius-4 explosion in solid stone (257 cells destroyed, reset each iter).
    let tnt_ops: u64 = 10_000;
    let mut tnt_world = World::new();
    tnt_world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    let tnt_pos = BlockPos::new(8, 8, 8);
    let mut sphere_cells = Vec::with_capacity(257);
    for dy in -4..=4 {
        for dz in -4..=4 {
            for dx in -4..=4 {
                if dx * dx + dy * dy + dz * dz <= 16 {
                    let p = BlockPos::new(tnt_pos.x + dx, tnt_pos.y + dy, tnt_pos.z + dz);
                    sphere_cells.push(p);
                    tnt_world.set_block(p, builtin::STONE, &registry).unwrap();
                }
            }
        }
    }
    tnt_world
        .set_block(tnt_pos, builtin::TNT_PRIMED, &registry)
        .unwrap();

    let mut tnt_edits: usize = 0;
    let start_tnt = Instant::now();
    for iter in 0..tnt_ops {
        let outcome = engine.scheduled_update(&mut tnt_world, &registry, tnt_pos, iter);
        tnt_edits = tnt_edits.wrapping_add(outcome.edits.len());
        black_box(&outcome);
        for &p in &sphere_cells {
            let _ = tnt_world.set_block(p, builtin::STONE, &registry);
        }
        let _ = tnt_world.set_block(tnt_pos, builtin::TNT_PRIMED, &registry);
    }
    let elapsed_tnt = start_tnt.elapsed();

    // 6. One 12-block piston push (14 edits, reset each iter).
    let piston_ops: u64 = 200_000;
    let mut piston_world = World::new();
    piston_world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    piston_world.insert_chunk(ChunkPos::new(1, 0), ChunkColumn::new());
    let east = u8::try_from(Direction::East.index()).unwrap();
    let piston_ret = builtin::piston_state(false, false, east).unwrap();
    let piston_pos = BlockPos::new(0, 1, 8);
    piston_world
        .set_block(BlockPos::new(0, 1, 7), builtin::LEVER_ON, &registry)
        .unwrap();
    piston_world
        .set_block(piston_pos, piston_ret, &registry)
        .unwrap();
    for dx in 1..=12 {
        let blk = if dx % 2 == 0 {
            builtin::COBBLESTONE
        } else {
            builtin::STONE
        };
        piston_world
            .set_block(BlockPos::new(dx, 1, 8), blk, &registry)
            .unwrap();
    }

    let mut piston_edits: usize = 0;
    let start_piston = Instant::now();
    for iter in 0..piston_ops {
        let outcome = engine.scheduled_update(&mut piston_world, &registry, piston_pos, iter);
        piston_edits = piston_edits.wrapping_add(outcome.edits.len());
        black_box(&outcome);
        let _ = piston_world.set_block(piston_pos, piston_ret, &registry);
        for dx in 1..=12 {
            let blk = if dx % 2 == 0 {
                builtin::COBBLESTONE
            } else {
                builtin::STONE
            };
            let _ = piston_world.set_block(BlockPos::new(dx, 1, 8), blk, &registry);
        }
        let _ = piston_world.set_block(BlockPos::new(13, 1, 8), builtin::AIR, &registry);
    }
    let elapsed_piston = start_piston.elapsed();

    // 7. One repeat command-block trigger tick (steady-state powered: 0 edits, 1 trigger, 1 self-reschedule).
    let mut cmd_world = World::new();
    cmd_world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    let cmd_pos = BlockPos::new(8, 1, 8);
    let repeat_powered = builtin::command_block_state(2, true, east).unwrap();
    cmd_world
        .set_block(BlockPos::new(8, 1, 7), builtin::LEVER_ON, &registry)
        .unwrap();
    cmd_world
        .set_block(cmd_pos, repeat_powered, &registry)
        .unwrap();

    let mut cmd_triggers: usize = 0;
    let start_cmd = Instant::now();
    for iter in 0..ops {
        let outcome = engine.scheduled_update(&mut cmd_world, &registry, cmd_pos, iter);
        cmd_triggers = cmd_triggers.wrapping_add(outcome.triggers.len());
        black_box(&outcome);
    }
    let elapsed_cmd = start_cmd.elapsed();

    println!(
        "zc-behavior sandbox benchmark ({ops} fluid/falling/repeat-cmd, {wire_ops} redstone, {tnt_ops} TNT, {piston_ops} piston; mutating benches include per-iter world reset)"
    );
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
    println!(
        "  tnt_explosion (r=4 solid stone, 257 cells + reset): total={:.3} ms | {:.2} ns/op | edits={}",
        elapsed_tnt.as_secs_f64() * 1000.0,
        elapsed_tnt.as_nanos() as f64 / tnt_ops as f64,
        tnt_edits
    );
    println!(
        "  piston_12_push (12 distinct + head + base + reset)  : total={:.3} ms | {:.2} ns/op | edits={}",
        elapsed_piston.as_secs_f64() * 1000.0,
        elapsed_piston.as_nanos() as f64 / piston_ops as f64,
        piston_edits
    );
    println!(
        "  repeat_command_block_tick (powered trigger + resched): total={:.3} ms | {:.2} ns/op | triggers={}",
        elapsed_cmd.as_secs_f64() * 1000.0,
        elapsed_cmd.as_nanos() as f64 / ops as f64,
        cmd_triggers
    );
}
