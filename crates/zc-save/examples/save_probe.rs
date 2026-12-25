//! Hands-on probe for `zc-save`: build a small world with metadata,
//! command blocks and entities, save it, inspect the header, load it
//! back and verify hash equality, then show corruption/truncation
//! rejection.
//!
//! Run: `cargo run -p zc-save --example save_probe`

#![forbid(unsafe_code)]
#![allow(clippy::cast_precision_loss)] // byte-count display only

use zc_registry::{builtin, Registry};
use zc_save::{
    inspect_header, load_world, save_world, CommandBlockSave, EntitySave, PlayerSave, SaveMetadata,
};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

#[allow(clippy::too_many_lines)] // one linear demo script
fn main() {
    let reg = Registry::builtin();
    let mut world = World::new();
    for cx in 0..2 {
        for cz in 0..2 {
            world.insert_chunk(ChunkPos::new(cx, cz), ChunkColumn::new());
        }
    }
    // A little scene: grass floor, stone tower, glass, water, lever+wire.
    for x in 0..32 {
        for z in 0..32 {
            let _ = world.set_block(BlockPos::new(x, 63, z), builtin::GRASS_BLOCK, &reg);
        }
    }
    for y in 64..72 {
        let _ = world.set_block(BlockPos::new(8, y, 8), builtin::STONE, &reg);
    }
    let _ = world.set_block(BlockPos::new(9, 64, 8), builtin::GLASS, &reg);
    let _ = world.set_block(BlockPos::new(10, 64, 8), builtin::WATER, &reg);
    let _ = world.set_block(BlockPos::new(11, 64, 8), builtin::LEVER_ON, &reg);
    let _ = world.set_block(BlockPos::new(12, 64, 8), builtin::REDSTONE_WIRE_15, &reg);

    let meta = SaveMetadata {
        seed: 0x5a43_5232_2026_0001,
        day_ticks: 6_000,
        game_tick: 54_000,
        player: PlayerSave {
            feet: [8.5, 64.0, 12.5],
            velocity: [0.0, 0.0, 0.0],
            yaw: 0.0,
            pitch: 0.0,
            fly: false,
            selected_slot: 2,
            hotbar: [
                builtin::GRASS_BLOCK,
                builtin::DIRT,
                builtin::STONE,
                builtin::WATER,
                builtin::LEVER_OFF,
                builtin::REDSTONE_WIRE_0,
                builtin::COMMAND_BLOCK_FIRST,
                builtin::PISTON_BASE_FIRST,
                builtin::TNT,
            ],
            health: 20.0,
        },
    };
    let commands = vec![CommandBlockSave {
        pos: [8, 72, 8],
        command: "say hello from the tower".to_owned(),
    }];
    let entities = vec![
        EntitySave {
            kind_key: "zc:pig".to_owned(),
            feet: [10.5, 64.0, 10.5],
            yaw: 1.0,
            health: 10.0,
        },
        EntitySave {
            kind_key: "zc:zombie".to_owned(),
            feet: [20.5, 64.0, 20.5],
            yaw: -2.0,
            health: 17.0,
        },
    ];

    println!("== zc-save probe ==");
    let bytes = save_world(&world, &reg, &meta, &commands, &entities).expect("save");
    println!(
        "saved 4 chunks (32x32 floor + tower): {} bytes ({:.1} KiB, ~{:.1} KiB/chunk)",
        bytes.len(),
        bytes.len() as f64 / 1024.0,
        bytes.len() as f64 / 4096.0
    );
    println!(
        "magic: {:?}",
        std::str::from_utf8(&bytes[..8]).unwrap_or("?")
    );

    let info = inspect_header(&bytes).expect("inspect");
    println!(
        "header: seed={:#x} chunks={} day_ticks={} game_tick={}",
        info.seed, info.chunk_count, info.day_ticks, info.game_tick
    );

    let loaded = load_world(&bytes, &reg).expect("load");
    println!(
        "round-trip: world_hash equal={} meta equal={} commands={} entities={}",
        loaded.world.world_hash() == world.world_hash(),
        loaded.meta == meta,
        loaded.commands.len(),
        loaded.entities.len()
    );
    println!(
        "note: light is not stored; the viewer relights after load (hash matches here because neither world was lit)"
    );

    // Hostile inputs: truncation and a flipped payload byte.
    let truncated = &bytes[..bytes.len() / 2];
    println!(
        "truncated to half: {:?}",
        load_world(truncated, &reg).map(|_| ()).unwrap_err()
    );
    let mut corrupted = bytes.clone();
    let mid = corrupted.len() / 2;
    corrupted[mid] ^= 0xFF;
    println!(
        "one flipped byte at offset {mid}: {:?}",
        load_world(&corrupted, &reg).map(|_| ()).unwrap_err()
    );
    println!(
        "empty input: {:?}",
        load_world(&[], &reg).map(|_| ()).unwrap_err()
    );
}
