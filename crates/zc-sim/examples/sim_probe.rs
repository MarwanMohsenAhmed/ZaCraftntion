//! Hands-on probe for `zc-sim`: fixed 20 TPS player simulation on a flat
//! stone floor — fall/land, walk and sprint speeds, jump apex, creative
//! break/place, empty-hand lever toggle, and the frame accumulator.
//!
//! Run: `cargo run -p zc-sim --example sim_probe`

#![forbid(unsafe_code)]

use zc_physics::Vec3;
use zc_registry::{builtin, BlockStateId, Registry};
use zc_sim::{InputFrame, Sim, TickAccumulator};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn flat_world(reg: &Registry) -> World {
    let mut world = World::new();
    for cx in -1..=1 {
        for cz in -1..=1 {
            world.insert_chunk(ChunkPos::new(cx, cz), ChunkColumn::new());
        }
    }
    for x in -16..32 {
        for z in -16..32 {
            let _ = world.set_block(BlockPos::new(x, 0, z), builtin::STONE, reg);
        }
    }
    world
}

#[allow(clippy::too_many_lines)] // one linear demo script
fn main() {
    let reg = Registry::builtin();
    let mut world = flat_world(&reg);
    println!("== zc-sim probe (20 TPS, tick = 0.05s) ==");

    // Fall and land.
    let mut sim = Sim::new(Vec3::new(4.5, 5.0, 10.5), 1);
    let mut land_tick = 0;
    for t in 1..=60 {
        if sim.step(&mut world, &reg, &InputFrame::default()).landed {
            land_tick = t;
            break;
        }
    }
    println!(
        "spawn fall from y=5: landed tick {land_tick}, feet y={:.2}, on_ground={}",
        sim.player().feet.y,
        sim.player().on_ground
    );

    // Walk north 20 ticks (1 second), then sprint 20 ticks.
    let walk = InputFrame {
        forward: true,
        ..InputFrame::default()
    };
    let start_z = sim.player().feet.z;
    for _ in 0..20 {
        sim.step(&mut world, &reg, &walk);
    }
    println!(
        "walk 1s: moved {:.2} blocks, speed {:.2} b/s (target 4.317)",
        start_z - sim.player().feet.z,
        sim.player().velocity.z.abs()
    );
    let sprint = InputFrame {
        forward: true,
        sprint: true,
        ..InputFrame::default()
    };
    for _ in 0..20 {
        sim.step(&mut world, &reg, &sprint);
    }
    println!(
        "sprint: speed {:.2} b/s (target 5.612)",
        sim.player().velocity.z.abs()
    );
    for _ in 0..20 {
        sim.step(&mut world, &reg, &InputFrame::default());
    }
    println!(
        "friction stop: speed {:.3} b/s",
        sim.player().velocity.z.abs()
    );

    // Jump apex.
    let ground_y = sim.player().feet.y;
    let mut apex = ground_y;
    sim.step(
        &mut world,
        &reg,
        &InputFrame {
            jump: true,
            ..InputFrame::default()
        },
    );
    for _ in 0..30 {
        sim.step(&mut world, &reg, &InputFrame::default());
        apex = apex.max(sim.player().feet.y);
    }
    println!(
        "jump apex: {:.2} blocks above ground (clears 1 block, not 2), landed back at y={:.2}",
        apex - ground_y,
        sim.player().feet.y
    );

    // Break + place + empty-hand lever toggle.
    let _ = world.set_block(BlockPos::new(4, 2, 2), builtin::STONE, &reg);
    let _ = world.set_block(BlockPos::new(6, 2, 2), builtin::LEVER_OFF, &reg);
    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 5.5), 2);
    sim.step(&mut world, &reg, &InputFrame::default());
    let aim = InputFrame {
        pitch: -0.05,
        break_held: true,
        ..InputFrame::default()
    };
    let r = sim.step(&mut world, &reg, &aim);
    println!(
        "break stone ahead: edits={} block now air={}",
        r.edits.len(),
        world.get_block(BlockPos::new(4, 2, 2)).is_air()
    );
    sim.step(&mut world, &reg, &InputFrame::default());
    let place = InputFrame {
        pitch: -0.6,
        hotbar_select: Some(2),
        place_held: true,
        ..InputFrame::default()
    };
    let r = sim.step(&mut world, &reg, &place);
    println!(
        "place against floor: edits={} (stone from slot 2)",
        r.edits.len()
    );

    let mut sim = Sim::new(Vec3::new(6.5, 1.0, 5.5), 3);
    sim.step(&mut world, &reg, &InputFrame::default());
    sim.player_mut().hotbar[0] = BlockStateId::AIR;
    let toggle = InputFrame {
        pitch: -0.1,
        place_held: true,
        ..InputFrame::default()
    };
    sim.step(&mut world, &reg, &toggle);
    println!(
        "empty-hand right-click on lever: now on={} (fixed 2026-12-25)",
        world.get_block(BlockPos::new(6, 2, 2)) == builtin::LEVER_ON
    );

    // Accumulator: 60 fps frames -> 20 TPS ticks, capped after a hitch.
    let mut acc = TickAccumulator::new();
    let mut ticks = 0;
    for _ in 0..60 {
        ticks += acc.advance(1.0 / 60.0);
    }
    println!("accumulator: 60 frames at 60fps -> {ticks} sim ticks (expect 20)");
    println!(
        "accumulator: one 1s hitch frame -> {} ticks (cap 5, no spiral of death)",
        acc.advance(1.0)
    );
}
