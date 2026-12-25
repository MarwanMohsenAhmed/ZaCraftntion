//! Hands-on probe for `zc-world`: chunk storage, coordinates, dirty
//! tracking, heightmaps, snapshots, collapse, hashing, and errors.
//!
//! Run: `cargo run -p zc-world --example world_probe`

#![forbid(unsafe_code)]

use zc_registry::{builtin, BlockStateId, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn key(registry: &Registry, id: BlockStateId) -> &str {
    registry.get(id).map_or("<unknown>", |def| def.key)
}

fn build_demo(registry: &Registry) -> World {
    let mut world = World::new();
    for cx in -1..=1 {
        for cz in -1..=1 {
            world.insert_chunk(ChunkPos::new(cx, cz), ChunkColumn::new());
        }
    }
    // 5x5 stone floor at y=64, oak pillar in the middle, glowstone on top.
    for x in -2..=2 {
        for z in -2..=2 {
            let _ = world.set_block(BlockPos::new(x, 64, z), builtin::STONE, registry);
        }
    }
    for y in 65..=67 {
        let _ = world.set_block(BlockPos::new(0, y, 0), builtin::OAK_LOG, registry);
    }
    let _ = world.set_block(BlockPos::new(0, 68, 0), builtin::GLOWSTONE, registry);
    world
}

#[allow(clippy::too_many_lines)] // one linear demo script
fn main() {
    let registry = Registry::builtin();
    println!("== zc-world probe ==");
    println!(
        "vertical range: y = {}..={} ({} sections of 16^3 per chunk column)",
        zc_world::MIN_Y,
        zc_world::MAX_Y,
        zc_world::SECTION_COUNT
    );
    println!();

    println!("-- coordinates (floor division, negatives included) --");
    for pos in [
        BlockPos::new(0, 64, 0),
        BlockPos::new(15, 64, 15),
        BlockPos::new(16, 64, 0),
        BlockPos::new(-1, 64, -1),
        BlockPos::new(-16, -64, -17),
    ] {
        println!(
            "block ({:>3},{:>4},{:>3}) -> chunk ({},{}) section ({},{},{}) local {:?}",
            pos.x,
            pos.y,
            pos.z,
            pos.chunk_pos().x,
            pos.chunk_pos().z,
            pos.section_pos().x,
            pos.section_pos().y,
            pos.section_pos().z,
            pos.local_coords()
        );
    }
    println!();

    let mut empty = World::new();
    for cx in -1..=1 {
        for cz in -1..=1 {
            empty.insert_chunk(ChunkPos::new(cx, cz), ChunkColumn::new());
        }
    }
    println!("-- memory: lazy sections --");
    println!(
        "9 empty chunks loaded: {} bytes (sections collapse to nothing)",
        empty.memory_bytes()
    );

    let mut world = build_demo(&registry);
    println!(
        "after floor+pillar+glowstone (29 blocks): {} bytes, {} chunks",
        world.memory_bytes(),
        world.loaded_chunk_count()
    );
    println!();

    println!("-- read back by world position --");
    for pos in [
        BlockPos::new(0, 64, 0),
        BlockPos::new(0, 66, 0),
        BlockPos::new(0, 68, 0),
        BlockPos::new(0, 69, 0),
        BlockPos::new(-2, 64, 2),
        BlockPos::new(500, 64, 500),
    ] {
        println!(
            "({:>3},{},{:>3}) = {}",
            pos.x,
            pos.y,
            pos.z,
            key(&registry, world.get_block(pos))
        );
    }
    if let Some(column) = world.get_chunk(ChunkPos::new(0, 0)) {
        println!(
            "heightmap at local (0,0): motion_blocking={} light_blocking={} \
             (top of the pillar)",
            column.motion_blocking_height(0, 0),
            column.light_blocking_height(0, 0)
        );
    }
    println!();

    println!("-- dirty sections (what meshing must rebuild after an edit) --");
    let _ = world.consume_dirty();
    let _ = world.set_block(BlockPos::new(8, 72, 8), builtin::DIRT, &registry);
    println!(
        "edit in section middle (8,72,8): {} dirty section(s)",
        world.dirty_sections().len()
    );
    let _ = world.consume_dirty();
    let _ = world.set_block(BlockPos::new(0, 72, 8), builtin::DIRT, &registry);
    println!(
        "edit on chunk border   (0,72,8): {} dirty section(s)",
        world.dirty_sections().len()
    );
    let _ = world.consume_dirty();
    let _ = world.set_block(BlockPos::new(0, 72, 0), builtin::DIRT, &registry);
    println!(
        "edit on chunk corner   (0,72,0): {} dirty section(s)",
        world.dirty_sections().len()
    );
    let _ = world.consume_dirty();
    println!();

    println!("-- snapshot (18^3 with 1-block padding, what meshing eats) --");
    let section = BlockPos::new(0, 64, 0).section_pos();
    match world.build_section_snapshot(section) {
        Ok(snapshot) => {
            println!(
                "center (0,64,0) local (0,0,0) = {}, padding (-1,0,-1) = {} \
                 (neighbor chunk border included)",
                key(&registry, snapshot.get_block(0, 0, 0)),
                key(&registry, snapshot.get_block(-1, 0, -1))
            );
        }
        Err(err) => println!("snapshot failed: {err:?}"),
    }
    println!();

    println!("-- errors are typed, world stays unchanged --");
    println!(
        "set in unloaded chunk (500,64,500): {:?}",
        world.set_block(BlockPos::new(500, 64, 500), builtin::STONE, &registry)
    );
    println!(
        "set above world       (0,500,0):   {:?}",
        world.set_block(BlockPos::new(0, 500, 0), builtin::STONE, &registry)
    );
    println!(
        "set unknown state id 999:          {:?}",
        world.set_block(BlockPos::new(0, 70, 0), BlockStateId::new(999), &registry)
    );
    println!(
        "sky light in unloaded chunk: {} (intentional: snapshot padding is sunlit; \
         lighting code must gate on contains_chunk)",
        world.get_sky_light(BlockPos::new(500, 64, 500))
    );
    println!();

    println!("-- collapse + deterministic hash --");
    let before = world.memory_bytes();
    for x in -2..=2 {
        for z in -2..=2 {
            let _ = world.set_block(BlockPos::new(x, 64, z), BlockStateId::AIR, &registry);
        }
    }
    for y in 65..=68 {
        let _ = world.set_block(BlockPos::new(0, y, 0), BlockStateId::AIR, &registry);
    }
    for pos in [
        BlockPos::new(8, 72, 8),
        BlockPos::new(0, 72, 8),
        BlockPos::new(0, 72, 0),
    ] {
        let _ = world.set_block(pos, BlockStateId::AIR, &registry);
    }
    println!(
        "removed the build: memory {} -> {} bytes (empty sections freed)",
        before,
        world.memory_bytes()
    );
    let a = build_demo(&registry).world_hash();
    let b = build_demo(&registry).world_hash();
    println!(
        "same build twice: hash {a:#018x} == {b:#018x} -> {}",
        a == b
    );
}
