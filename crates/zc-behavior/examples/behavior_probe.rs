//! Hands-on probe for `zc-behavior`: water flow levels, water+lava
//! solidification, falling sand, redstone wire power decay into a lamp,
//! TNT priming/explosion, and a piston push — driven through a tiny
//! tick queue like the viewer's composition root does.
//!
//! Run: `cargo run -p zc-behavior --example behavior_probe`

#![forbid(unsafe_code)]

use zc_behavior::BehaviorEngine;
use zc_registry::{builtin, BlockStateId, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn world_with_floor(reg: &Registry) -> World {
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    for x in 0..16 {
        for z in 0..16 {
            let _ = world.set_block(BlockPos::new(x, 0, z), builtin::STONE, reg);
        }
    }
    world
}

/// Minimal deterministic tick loop: seed with `neighbor_changed` wakes,
/// then fire due updates and enqueue their follow-up schedule requests.
fn run(
    world: &mut World,
    reg: &Registry,
    engine: &mut BehaviorEngine,
    seeds: &[BlockPos],
    ticks: u64,
) -> usize {
    let mut queue: Vec<(u64, i8, BlockPos)> = Vec::new();
    let push = |queue: &mut Vec<(u64, i8, BlockPos)>, due: u64, prio: i8, pos: BlockPos| {
        if !queue.contains(&(due, prio, pos)) {
            queue.push((due, prio, pos));
        }
    };
    for &seed in seeds {
        for req in engine.neighbor_changed(reg, world, seed) {
            push(&mut queue, req.delay_ticks, req.priority, req.pos);
        }
    }
    let mut total_edits = 0;
    for tick in 1..=ticks {
        let mut due: Vec<(i8, BlockPos)> = queue
            .iter()
            .filter(|&&(d, _, _)| d <= tick)
            .map(|&(_, p, pos)| (p, pos))
            .collect();
        queue.retain(|&(d, _, _)| d > tick);
        due.sort();
        for (_, pos) in due {
            let outcome = engine.scheduled_update(world, reg, pos, tick);
            total_edits += outcome.edits.len();
            for req in outcome.schedule {
                push(&mut queue, tick + req.delay_ticks, req.priority, req.pos);
            }
        }
    }
    total_edits
}

#[allow(clippy::too_many_lines)] // one linear demo script
fn main() {
    let reg = Registry::builtin();
    let mut engine = BehaviorEngine::new();
    println!("== zc-behavior probe ==");

    // 1. Water source spreads with decaying levels.
    let mut world = world_with_floor(&reg);
    let src = BlockPos::new(8, 1, 8);
    let _ = world.set_block(src, builtin::WATER, &reg);
    run(&mut world, &reg, &mut engine, &[src], 60);
    let row: Vec<String> = (1..=15)
        .map(|x| {
            let id = world.get_block(BlockPos::new(x, 1, 8));
            match builtin::fluid_level(id) {
                Some(level) => level.to_string(),
                None => ".".to_string(),
            }
        })
        .collect();
    println!(
        "water levels west->east from source at x=8: {}",
        row.join(" ")
    );
    println!("(8 = source, decaying 7..1 each step, 5 ticks per step)");

    // 2. Water flowing into a lava source makes obsidian.
    let mut world = world_with_floor(&reg);
    let water = BlockPos::new(7, 1, 8);
    let lava = BlockPos::new(8, 1, 8);
    let _ = world.set_block(water, builtin::WATER, &reg);
    let _ = world.set_block(lava, builtin::LAVA, &reg);
    run(&mut world, &reg, &mut engine, &[water, lava], 30);
    println!(
        "water source next to lava source: lava cell became obsidian={}",
        world.get_block(lava) == builtin::OBSIDIAN
    );

    // 3. Sand falls one cell per 2 ticks until supported.
    let mut world = world_with_floor(&reg);
    let sand = BlockPos::new(8, 6, 8);
    let _ = world.set_block(sand, builtin::SAND, &reg);
    run(&mut world, &reg, &mut engine, &[sand], 30);
    let rest_y = (1..=6)
        .find(|&y| world.get_block(BlockPos::new(8, y, 8)) == builtin::SAND)
        .unwrap_or(-1);
    println!("sand dropped from y=6: rests at y={rest_y} (floor top is y=1)");

    // 4. Lever -> wire line -> lamp: power decays 15, 14, 13...
    let mut world = world_with_floor(&reg);
    let lever = BlockPos::new(2, 1, 8);
    let _ = world.set_block(lever, builtin::LEVER_ON, &reg);
    for x in 3..=10 {
        let _ = world.set_block(BlockPos::new(x, 1, 8), builtin::REDSTONE_WIRE_0, &reg);
    }
    let lamp = BlockPos::new(11, 1, 8);
    let _ = world.set_block(lamp, builtin::REDSTONE_LAMP, &reg);
    run(&mut world, &reg, &mut engine, &[lever], 30);
    let powers: Vec<String> = (3..=10)
        .map(|x| {
            builtin::redstone_wire_power(world.get_block(BlockPos::new(x, 1, 8)))
                .unwrap_or(0)
                .to_string()
        })
        .collect();
    println!(
        "lever on -> wire power x=3..10: {} | lamp lit={}",
        powers.join(" "),
        world.get_block(lamp) == builtin::REDSTONE_LAMP_LIT
    );

    // 5. TNT primes from a lever, explodes after the 80-tick fuse.
    let mut world = world_with_floor(&reg);
    for x in 5..=11 {
        for y in 1..=3 {
            for z in 5..=11 {
                let _ = world.set_block(BlockPos::new(x, y, z), builtin::STONE, &reg);
            }
        }
    }
    let tnt = BlockPos::new(8, 2, 8);
    let _ = world.set_block(tnt, builtin::TNT, &reg);
    let lever = BlockPos::new(8, 4, 8);
    let _ = world.set_block(lever, builtin::LEVER_ON, &reg);
    let edits = run(&mut world, &reg, &mut engine, &[lever], 120);
    let remaining = (5..=11)
        .flat_map(|x| (1..=3).flat_map(move |y| (5..=11).map(move |z| (x, y, z))))
        .filter(|&(x, y, z)| world.get_block(BlockPos::new(x, y, z)) == builtin::STONE)
        .count();
    println!(
        "TNT in 7x3x7 stone block: {edits} edits, stone left {remaining}/147 \
         (radius-4 blast, hardness<50 destroyed, floor survives below)"
    );

    // 6. Piston pushes a 3-stone line east.
    let mut world = world_with_floor(&reg);
    let piston = BlockPos::new(4, 1, 8);
    let east = builtin::piston_state(false, false, 4).unwrap_or(BlockStateId::AIR);
    let _ = world.set_block(piston, east, &reg);
    for x in 5..=7 {
        let _ = world.set_block(BlockPos::new(x, 1, 8), builtin::STONE, &reg);
    }
    let lever = BlockPos::new(3, 1, 8);
    let _ = world.set_block(lever, builtin::LEVER_ON, &reg);
    run(&mut world, &reg, &mut engine, &[lever], 30);
    let line: Vec<&str> = (4..=9)
        .map(|x| {
            let id = world.get_block(BlockPos::new(x, 1, 8));
            if builtin::is_piston_head(id) {
                "head"
            } else if builtin::is_piston_base(id) {
                "base"
            } else if id == builtin::STONE {
                "stone"
            } else {
                "."
            }
        })
        .collect();
    println!("piston + 3 stone, lever on: x=4..9 = {}", line.join(" "));
}
