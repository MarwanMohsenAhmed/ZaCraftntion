//! Hand-rolled parse/complete/fill benchmarks for zc-commands.
use std::hint::black_box;
use std::time::Instant;

use zc_commands::{
    complete, execute, parse, CallerContext, LookAngles, PermissionLevel, Pos3, TargetId, WorldTime,
};
use zc_registry::Registry;
use zc_world::{ChunkColumn, ChunkPos, World};

struct BenchCaller;

impl CallerContext for BenchCaller {
    fn caller_name(&self) -> &'static str {
        "Bench"
    }

    fn caller_position(&self) -> Pos3 {
        Pos3::new(0.0, 64.0, 0.0)
    }

    fn caller_look(&self) -> LookAngles {
        LookAngles::new(0.0, 0.0)
    }

    fn permission_level(&self) -> PermissionLevel {
        PermissionLevel::GAMEMASTER
    }

    fn world_seed(&self) -> u64 {
        12345
    }

    fn world_time(&self) -> WorldTime {
        WorldTime {
            day_time: 6000,
            game_time: 24000,
        }
    }

    fn resolve_player(&self, name: &str) -> Option<TargetId> {
        (name == "Bench").then(|| TargetId::new("Bench"))
    }
}

fn bench_parse() {
    let sample_commands = [
        "/help fill",
        "/tp @e[type=!zc:player,distance=2..16,limit=4,sort=nearest,name=\"Guard\"] ~1 ~-2.5 ~3 90 -15",
        "/time set noon",
        "/seed",
        "/gamemode creative Bench",
        "/give @s zc:stone 64",
        "/setblock ^0 ^1 ^2 zc:glass destroy",
        "/fill 0 64 0 15 79 15 zc:stone hollow",
        "/say deterministic voxel command benchmark",
    ];
    let iters: u32 = 100_000;
    let t0 = Instant::now();
    let mut parsed_ok: u32 = 0;
    for i in 0..iters {
        let idx = (i as usize) % sample_commands.len();
        if parse(black_box(sample_commands[idx])).is_ok() {
            parsed_ok += 1;
        }
    }
    let elapsed = t0.elapsed();
    let ns = elapsed.as_secs_f64() * 1e9 / f64::from(iters);
    println!(
        "  parse (mixed 9 cmds):        {iters} ops | {:.3} ms | {ns:.2} ns/op (ok={parsed_ok})",
        elapsed.as_secs_f64() * 1e3
    );
}

fn bench_complete() {
    let blocks = [
        "zc:air",
        "zc:stone",
        "zc:dirt",
        "zc:grass_block",
        "zc:sand",
        "zc:gravel",
        "zc:bedrock",
        "zc:cobblestone",
        "zc:oak_log",
        "zc:oak_leaves",
        "zc:oak_planks",
        "zc:glass",
        "zc:water",
        "zc:lava",
        "zc:obsidian",
    ];
    let iters: u32 = 100_000;
    let t0 = Instant::now();
    let mut hits: usize = 0;
    for _ in 0..iters {
        hits += black_box(complete(black_box("/setblock 0 64 0 s"), &blocks)).len();
    }
    let elapsed = t0.elapsed();
    let ns = elapsed.as_secs_f64() * 1e9 / f64::from(iters);
    println!(
        "  complete (block prefix):     {iters} ops | {:.3} ms | {ns:.2} ns/op (hits={hits})",
        elapsed.as_secs_f64() * 1e3
    );
}

fn bench_fill(label: &str, cmd_a: &str, cmd_b: &str, iters: u32) {
    let registry = Registry::builtin();
    let mut world = World::new();
    for cx in 0..2 {
        for cz in 0..2 {
            world.insert_chunk(ChunkPos::new(cx, cz), ChunkColumn::new());
        }
    }
    let parsed_a = parse(cmd_a).unwrap();
    let parsed_b = parse(cmd_b).unwrap();
    let t0 = Instant::now();
    let mut edits: usize = 0;
    for i in 0..iters {
        let cmd = if i % 2 == 0 { &parsed_a } else { &parsed_b };
        let out = execute(black_box(cmd), &BenchCaller, &mut world, &registry).unwrap();
        edits += out.edits.len();
    }
    let elapsed = t0.elapsed();
    let us = elapsed.as_secs_f64() * 1e6 / f64::from(iters);
    println!(
        "  {label:<28} {iters} ops | {:.3} ms | {us:.2} us/op (edits={edits})",
        elapsed.as_secs_f64() * 1e3
    );
}

fn main() {
    println!("zc-commands benchmark (release, sandbox VM):");
    bench_parse();
    bench_complete();
    bench_fill(
        "fill 4,096 cells (16x16x16):",
        "/fill 0 64 0 15 79 15 stone replace",
        "/fill 0 64 0 15 79 15 air replace",
        1_000,
    );
    bench_fill(
        "fill 32,768 cells (max cap):",
        "/fill 0 64 0 31 95 31 stone replace",
        "/fill 0 64 0 31 95 31 air replace",
        200,
    );
}
