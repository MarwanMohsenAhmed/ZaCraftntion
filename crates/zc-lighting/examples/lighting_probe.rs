//! Hands-on probe for `zc-lighting`: builds a stone roof on open ground
//! with a glowstone under it, then prints side-view ASCII maps of sky
//! light and block light (hex digits 0-f, `#` = solid block).
//! Finally removes the glowstone incrementally and compares the work
//! against a full relight.
//!
//! Run: `cargo run -p zc-lighting --example lighting_probe`

#![forbid(unsafe_code)]

use zc_lighting::LightEngine;
use zc_registry::{builtin, BlockStateId, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn print_slice(world: &World, title: &str, block_channel: bool) {
    println!("-- {title} (side view, z=0, x=-12..12, hex 0-f, # = solid) --");
    for y in (63..=72).rev() {
        let mut row = format!("y={y:>3} ");
        for x in -12..=12 {
            let pos = BlockPos::new(x, y, 0);
            if world.get_block(pos) == BlockStateId::AIR {
                let level = if block_channel {
                    world.get_block_light(pos)
                } else {
                    world.get_sky_light(pos)
                };
                row.push(char::from_digit(u32::from(level), 16).unwrap_or('?'));
            } else {
                row.push('#');
            }
        }
        println!("{row}");
    }
    println!();
}

fn main() {
    let registry = Registry::builtin();
    let mut world = World::new();
    let mut chunks = Vec::new();
    for cx in -1..=1 {
        for cz in -1..=1 {
            let pos = ChunkPos::new(cx, cz);
            world.insert_chunk(pos, ChunkColumn::new());
            chunks.push(pos);
        }
    }
    // Open ground at y=63, stone roof at y=70 over x,z in -5..=5,
    // glowstone on the ground under the roof center.
    for x in -16..=16 {
        for z in -16..=16 {
            let _ = world.set_block(BlockPos::new(x, 63, z), builtin::STONE, &registry);
        }
    }
    for x in -5..=5 {
        for z in -5..=5 {
            let _ = world.set_block(BlockPos::new(x, 70, z), builtin::STONE, &registry);
        }
    }
    let glow = BlockPos::new(0, 64, 0);
    let _ = world.set_block(glow, builtin::GLOWSTONE, &registry);

    let mut engine = LightEngine::new();
    let stats = engine.relight_chunks(&mut world, &registry, &chunks);
    println!("== zc-lighting probe ==");
    println!(
        "full relight of 9 chunks: sky cells changed {}, block cells changed {}, \
         cells visited {}, peak queue {}",
        stats.sky_cells_changed,
        stats.block_cells_changed,
        stats.cells_visited,
        stats.peak_queue_len
    );
    println!();

    print_slice(
        &world,
        "SKY light: 15 in the open, gradient under the roof",
        false,
    );
    print_slice(&world, "BLOCK light: glowstone radiates, -1 per step", true);

    println!("-- spot checks --");
    for pos in [
        BlockPos::new(10, 64, 0),
        BlockPos::new(5, 64, 0),
        BlockPos::new(0, 69, 0),
        BlockPos::new(1, 64, 0),
        BlockPos::new(4, 64, 0),
        BlockPos::new(0, 64, 8),
    ] {
        println!(
            "({:>3},{},{}) sky={:<3} block={}",
            pos.x,
            pos.y,
            pos.z,
            world.get_sky_light(pos),
            world.get_block_light(pos)
        );
    }
    println!();

    println!("-- incremental update: remove the glowstone --");
    let _ = world.set_block(glow, BlockStateId::AIR, &registry);
    let inc = engine.on_block_changed(
        &mut world,
        &registry,
        glow,
        builtin::GLOWSTONE,
        BlockStateId::AIR,
    );
    println!(
        "on_block_changed: block cells changed {}, cells visited {} \
         (vs {} visited for the full 9-chunk relight)",
        inc.block_cells_changed, inc.cells_visited, stats.cells_visited
    );
    println!(
        "block light next to where it was: {} (dark again, no ghost light)",
        world.get_block_light(BlockPos::new(1, 64, 0))
    );
    print_slice(&world, "BLOCK light after removal", true);
}
