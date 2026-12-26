//! Voxel world storage, coordinates, heightmaps, dirty tracking, snapshots, and hashing.
//!
//! `zc-world` owns the canonical in-RAM voxel representation for `ZaCraftntion`:
//! - Coordinate types ([`BlockPos`], [`ChunkPos`], [`SectionPos`], [`Direction`]) with floor-division
//!   conversions that handle negative coordinates cleanly.
//! - [`ChunkSection`] (16×16×16) with lazy block storage (`Option<Box<[u16; 4096]>>`), automatic
//!   empty-section collapse, and nibble-packed sky/block light storage (`Option<Box<[u8; 2048]>>`
//!   with uniform fill values).
//! - [`ChunkColumn`] (16 sections, `Y = -64..=191`) with incremental `motion_blocking` and
//!   `light_blocking` heightmaps.
//! - [`World`] single-owner chunk store, deterministic dirty-section queue, owned 18×18×18
//!   [`SectionSnapshot`] builder, deterministic [`World::world_hash`], and memory accounting.
//!
//! # Example
//! ```
//! use zc_registry::{builtin, Registry};
//! use zc_world::{BlockPos, ChunkColumn, ChunkPos, SectionPos, World};
//!
//! let reg = Registry::builtin();
//! let mut world = World::new();
//! world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
//!
//! world.set_block(BlockPos::new(4, 0, 4), builtin::GLOWSTONE, &reg).unwrap();
//! world.set_block_light(BlockPos::new(4, 0, 4), 15).unwrap();
//!
//! // y = 0 sits on the bottom border of section 4, so section 3 is also dirtied.
//! assert_eq!(world.consume_dirty(), vec![SectionPos::new(0, 3, 0), SectionPos::new(0, 4, 0)]);
//! let snap = world.build_section_snapshot(SectionPos::new(0, 4, 0)).unwrap();
//! assert_eq!(snap.get_block(4, 0, 4), builtin::GLOWSTONE);
//! assert_eq!(snap.get_block_light(4, 0, 4), 15);
//! ```
//!
//! # Non-goals
//! `zc-world` stores light values but does **not** run light propagation (`zc-lighting`), terrain
//! generation (`zc-terrain`), meshing (`zc-meshing`), or persistence (`zc-save`).

#![forbid(unsafe_code)]

mod block_entity;
mod column;
mod coords;
mod error;
mod section;
mod snapshot;
mod world;

pub use block_entity::{
    container_slots_comparator, disc_comparator_id, BeItemStack, BlockEntity, BlockEntityStore,
    ContainerKind, FurnaceBeKind, MAX_STACK_SIZE,
};
pub use column::ChunkColumn;
pub use coords::{
    column_index, section_index, snapshot_index, BlockPos, ChunkPos, Direction, SectionPos,
};
pub use error::WorldError;
pub use section::ChunkSection;
pub use snapshot::SectionSnapshot;
pub use world::World;

/// Lowest valid world Y coordinate (inclusive).
pub const MIN_Y: i32 = -64;
/// Highest valid world Y coordinate (inclusive).
pub const MAX_Y: i32 = 191;
/// Total vertical height of a chunk column in blocks (`MAX_Y - MIN_Y + 1 = 256`).
pub const WORLD_HEIGHT: usize = 256;
/// Number of 16×16×16 vertical sections per chunk column.
pub const SECTION_COUNT: usize = 16;
/// Edge length of a cubic section in blocks (`16`).
pub const SECTION_SIZE: usize = 16;
/// Number of blocks in one section (`16 * 16 * 16 = 4096`).
pub const SECTION_VOLUME: usize = SECTION_SIZE * SECTION_SIZE * SECTION_SIZE;
/// Number of bytes in a section's 4-bit nibble light array (`4096 / 2 = 2048`).
pub const NIBBLE_ARRAY_LEN: usize = SECTION_VOLUME / 2;
/// Number of horizontal columns in a chunk (`16 * 16 = 256`).
pub const COLUMN_AREA: usize = SECTION_SIZE * SECTION_SIZE;
/// Edge length of a padded [`SectionSnapshot`] (`16 + 2 = 18`).
pub const SNAPSHOT_SIZE: usize = SECTION_SIZE + 2;
/// Number of cells in a [`SectionSnapshot`] (`18 * 18 * 18 = 5832`).
pub const SNAPSHOT_VOLUME: usize = SNAPSHOT_SIZE * SNAPSHOT_SIZE * SNAPSHOT_SIZE;
/// Maximum valid sky or block light level (`0..=15`).
pub const MAX_LIGHT: u8 = 15;
/// Default sky-light value returned for unloaded horizontal neighbor chunks (`15`).
pub const UNLOADED_SKY_LIGHT: u8 = 15;
/// Default block-light value returned for unloaded or out-of-height positions (`0`).
pub const UNLOADED_BLOCK_LIGHT: u8 = 0;
/// Sky-light value returned for positions above [`MAX_Y`] (`15`).
pub const ABOVE_WORLD_SKY_LIGHT: u8 = 15;
/// Sky-light value returned for positions below [`MIN_Y`] (`0`).
pub const BELOW_WORLD_SKY_LIGHT: u8 = 0;
/// Sentinel heightmap value (`MIN_Y - 1 = -65`) indicating no matching block exists in a column.
pub const EMPTY_HEIGHTMAP_VALUE: i16 = -65;

/// Internal `i32` mirror of [`SECTION_SIZE`] for lossless coordinate arithmetic.
pub(crate) const SECTION_SIZE_I32: i32 = 16;
/// Internal `i32` mirror of [`SECTION_COUNT`] for lossless section bounds checks.
pub(crate) const SECTION_COUNT_I32: i32 = 16;

const _: () = {
    assert!(SECTION_SIZE_I32.cast_unsigned() as usize == SECTION_SIZE);
    assert!(SECTION_COUNT_I32.cast_unsigned() as usize == SECTION_COUNT);
    assert!(MIN_Y % SECTION_SIZE_I32 == 0);
    assert!((MAX_Y - MIN_Y + 1).cast_unsigned() as usize == WORLD_HEIGHT);
    assert!(WORLD_HEIGHT == SECTION_COUNT * SECTION_SIZE);
    assert!(EMPTY_HEIGHTMAP_VALUE as i32 == MIN_Y - 1);
};
