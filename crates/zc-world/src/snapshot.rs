//! Owned 18×18×18 padded section snapshot for meshing and lighting workers.

use std::mem::size_of;

use zc_registry::BlockStateId;

use crate::{snapshot_index, SectionPos, SNAPSHOT_VOLUME};

/// An owned, self-contained 18×18×18 padded copy of a single 16×16×16 section and its 1-block
/// border neighborhood (`lx, ly, lz` in `-1..=16`).
///
/// Building a snapshot copies data out of [`crate::World`] so meshing or lighting tasks can run
/// without borrowing the world.
///
/// # Padding defaults
/// - Unloaded horizontal neighbor chunks: block = [`BlockStateId::AIR`], sky light =
///   [`crate::UNLOADED_SKY_LIGHT`] (`15`), block light = [`crate::UNLOADED_BLOCK_LIGHT`] (`0`).
/// - Above `MAX_Y` (`pos.y == 15` and `ly == 16`): block = [`BlockStateId::AIR`], sky light =
///   [`crate::ABOVE_WORLD_SKY_LIGHT`] (`15`), block light = `0`.
/// - Below `MIN_Y` (`pos.y == 0` and `ly == -1`): block = [`BlockStateId::AIR`], sky light =
///   [`crate::BELOW_WORLD_SKY_LIGHT`] (`0`), block light = `0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectionSnapshot {
    pos: SectionPos,
    blocks: Box<[u16; SNAPSHOT_VOLUME]>,
    sky_light: Box<[u8; SNAPSHOT_VOLUME]>,
    block_light: Box<[u8; SNAPSHOT_VOLUME]>,
}

impl SectionSnapshot {
    pub(crate) fn from_raw(
        pos: SectionPos,
        blocks: Box<[u16; SNAPSHOT_VOLUME]>,
        sky_light: Box<[u8; SNAPSHOT_VOLUME]>,
        block_light: Box<[u8; SNAPSHOT_VOLUME]>,
    ) -> Self {
        Self {
            pos,
            blocks,
            sky_light,
            block_light,
        }
    }

    /// Returns the [`SectionPos`] of the central 16×16×16 section.
    #[must_use]
    pub const fn pos(&self) -> SectionPos {
        self.pos
    }

    /// Reads the [`BlockStateId`] at snapshot-local `(lx, ly, lz)` in `-1..=16`.
    ///
    /// # Panics
    /// Panics if any coordinate is outside `-1..=16`.
    #[must_use]
    pub fn get_block(&self, lx: i32, ly: i32, lz: i32) -> BlockStateId {
        BlockStateId::new(self.blocks[snapshot_index(lx, ly, lz)])
    }

    /// Checked variant of [`Self::get_block`], returning `None` if any coordinate is outside `-1..=16`.
    #[must_use]
    pub fn try_get_block(&self, lx: i32, ly: i32, lz: i32) -> Option<BlockStateId> {
        if !in_snapshot_bounds(lx, ly, lz) {
            return None;
        }
        Some(BlockStateId::new(self.blocks[snapshot_index(lx, ly, lz)]))
    }

    /// Reads the sky-light level (`0..=15`) at snapshot-local `(lx, ly, lz)` in `-1..=16`.
    ///
    /// # Panics
    /// Panics if any coordinate is outside `-1..=16`.
    #[must_use]
    pub fn get_sky_light(&self, lx: i32, ly: i32, lz: i32) -> u8 {
        self.sky_light[snapshot_index(lx, ly, lz)]
    }

    /// Checked variant of [`Self::get_sky_light`], returning `None` if any coordinate is outside `-1..=16`.
    #[must_use]
    pub fn try_get_sky_light(&self, lx: i32, ly: i32, lz: i32) -> Option<u8> {
        if !in_snapshot_bounds(lx, ly, lz) {
            return None;
        }
        Some(self.sky_light[snapshot_index(lx, ly, lz)])
    }

    /// Reads the block-light level (`0..=15`) at snapshot-local `(lx, ly, lz)` in `-1..=16`.
    ///
    /// # Panics
    /// Panics if any coordinate is outside `-1..=16`.
    #[must_use]
    pub fn get_block_light(&self, lx: i32, ly: i32, lz: i32) -> u8 {
        self.block_light[snapshot_index(lx, ly, lz)]
    }

    /// Checked variant of [`Self::get_block_light`], returning `None` if any coordinate is outside `-1..=16`.
    #[must_use]
    pub fn try_get_block_light(&self, lx: i32, ly: i32, lz: i32) -> Option<u8> {
        if !in_snapshot_bounds(lx, ly, lz) {
            return None;
        }
        Some(self.block_light[snapshot_index(lx, ly, lz)])
    }

    /// Returns the estimated total memory footprint of this snapshot in bytes.
    #[must_use]
    pub const fn memory_bytes(&self) -> usize {
        size_of::<Self>()
            + SNAPSHOT_VOLUME * size_of::<u16>()
            + SNAPSHOT_VOLUME * size_of::<u8>()
            + SNAPSHOT_VOLUME * size_of::<u8>()
    }
}

#[inline]
const fn in_snapshot_bounds(lx: i32, ly: i32, lz: i32) -> bool {
    lx >= -1 && lx <= 16 && ly >= -1 && ly <= 16 && lz >= -1 && lz <= 16
}
