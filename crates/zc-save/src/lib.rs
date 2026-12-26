//! Strict versioned binary world save format (`ZCSAVE01` v1) for `ZaCraftntion`.
//!
//! # Example
//!
//! ```rust
//! use zc_registry::{builtin, BlockStateId, Registry};
//! use zc_save::{
//!     inspect_header, load_world, save_world, CommandBlockSave, EntitySave, PlayerSave,
//!     SaveMetadata,
//! };
//! use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};
//!
//! let registry = Registry::builtin();
//! let mut world = World::new();
//! world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
//! world
//!     .set_block(BlockPos::new(2, 0, 3), builtin::STONE, &registry)
//!     .unwrap();
//!
//! let meta = SaveMetadata {
//!     seed: 42,
//!     day_ticks: 1000,
//!     game_tick: 5000,
//!     player: PlayerSave {
//!         feet: [2.5, 1.0, 3.5],
//!         velocity: [0.0, 0.0, 0.0],
//!         yaw: 0.0,
//!         pitch: 0.0,
//!         fly: false,
//!         selected_slot: 0,
//!         hotbar: [
//!             builtin::STONE,
//!             builtin::DIRT,
//!             BlockStateId::AIR,
//!             BlockStateId::AIR,
//!             BlockStateId::AIR,
//!             BlockStateId::AIR,
//!             BlockStateId::AIR,
//!             BlockStateId::AIR,
//!             BlockStateId::AIR,
//!         ],
//!         health: 20.0,
//!     },
//! };
//! let commands = vec![CommandBlockSave {
//!     pos: [2, 0, 3],
//!     command: "/time set day".to_owned(),
//! }];
//! let entities = vec![EntitySave {
//!     kind_key: "zc:pig".to_owned(),
//!     feet: [4.5, 1.0, 4.5],
//!     yaw: 1.5,
//!     health: 10.0,
//! }];
//!
//! let bytes = save_world(&world, &registry, &meta, &commands, &entities).unwrap();
//! let info = inspect_header(&bytes).unwrap();
//! assert_eq!(info.seed, 42);
//! assert_eq!(info.chunk_count, 1);
//!
//! let loaded = load_world(&bytes, &registry).unwrap();
//! assert_eq!(loaded.world.world_hash(), world.world_hash());
//! assert_eq!(loaded.meta, meta);
//! assert_eq!(loaded.commands, commands);
//! assert_eq!(loaded.entities, entities);
//! ```

#![forbid(unsafe_code)]

mod be_codec;
mod codec;
mod crc32;
mod entity_codec;
mod io;
mod types;
mod varint;

pub use codec::{inspect_header, load_world, load_world_v2, save_world, save_world_v2};
pub use crc32::crc32_ieee;
pub use types::{
    CommandBlockSave, EntityExtraSave, EntitySave, LoadedSave, LoadedSaveV2, PlayerSave, SaveError,
    SaveInfo, SaveMetadata, FORMAT_VERSION, HOTBAR_SLOTS, MAGIC, MAX_BLOCK_ENTITIES, MAX_CHUNKS,
    MAX_COMMAND_BLOCKS, MAX_COMMAND_LEN, MAX_ENTITIES, MAX_FILE_BYTES, MAX_KEY_LEN,
    MAX_NON_EMPTY_SECTIONS, MAX_PALETTE_SIZE, MAX_RLE_RUNS, MAX_SECTIONS, MAX_SECTION_BYTES,
    MIN_FORMAT_VERSION, SECTION_TAG_BLOCK_ENTITIES, SECTION_TAG_CHUNKS, SECTION_TAG_COMMAND_BLOCKS,
    SECTION_TAG_ENTITIES, SECTION_TAG_ENTITY_EXTRAS, SECTION_TAG_METADATA,
};
