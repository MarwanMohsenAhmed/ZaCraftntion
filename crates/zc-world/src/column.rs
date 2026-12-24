//! 16×256×16 chunk column storing 16 vertical sections and two heightmaps.

use std::mem::size_of;

use zc_registry::{BlockDef, BlockStateId, Registry};

use crate::{
    column_index, ChunkSection, WorldError, ABOVE_WORLD_SKY_LIGHT, BELOW_WORLD_SKY_LIGHT,
    COLUMN_AREA, EMPTY_HEIGHTMAP_VALUE, MAX_Y, MIN_Y, SECTION_COUNT, SECTION_SIZE,
    SECTION_SIZE_I32, UNLOADED_BLOCK_LIGHT,
};

/// A vertical 16×256×16 chunk column spanning `Y = MIN_Y..=MAX_Y` (`-64..=191`).
///
/// # Heightmap semantics
/// Both `motion_blocking` and `light_blocking` store the **highest world Y coordinate**
/// (`-64..=191`) containing a matching block in each `(lx, lz)` column, or
/// [`EMPTY_HEIGHTMAP_VALUE`] (`-65`) if no matching block exists in that column.
///
/// - `motion_blocking`: highest Y where [`zc_registry::BlockDef::is_motion_blocking`] is `true`
///   (blocks with collision or fluids).
/// - `light_blocking`: highest Y where [`zc_registry::BlockDef::is_light_blocking`] is `true`
///   (`opacity > 0 || face_occlusion != 0`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChunkColumn {
    sections: [ChunkSection; SECTION_COUNT],
    motion_blocking: [i16; COLUMN_AREA],
    light_blocking: [i16; COLUMN_AREA],
}

impl ChunkColumn {
    /// Creates an empty chunk column (16 empty sections, all heightmap entries set to
    /// [`EMPTY_HEIGHTMAP_VALUE`] `-65`).
    #[must_use]
    pub fn new() -> Self {
        Self {
            sections: std::array::from_fn(|_| ChunkSection::new()),
            motion_blocking: [EMPTY_HEIGHTMAP_VALUE; COLUMN_AREA],
            light_blocking: [EMPTY_HEIGHTMAP_VALUE; COLUMN_AREA],
        }
    }

    /// Returns a reference to the section at `section_y` (`0..16`), or `None` if out of range.
    #[must_use]
    pub fn section(&self, section_y: usize) -> Option<&ChunkSection> {
        self.sections.get(section_y)
    }

    /// Returns a mutable reference to the section at `section_y` (`0..16`), or `None` if out of range.
    ///
    /// Callers mutating blocks directly via `section_mut` (for example during bulk terrain
    /// generation) should call [`ChunkColumn::recompute_heightmaps`] afterward.
    #[must_use]
    pub fn section_mut(&mut self, section_y: usize) -> Option<&mut ChunkSection> {
        self.sections.get_mut(section_y)
    }

    /// Returns a slice of all 16 vertical sections in ascending Y order (`0..16`).
    #[must_use]
    pub fn sections(&self) -> &[ChunkSection; SECTION_COUNT] {
        &self.sections
    }

    pub(crate) fn sections_mut(&mut self) -> &mut [ChunkSection; SECTION_COUNT] {
        &mut self.sections
    }

    /// Reads the [`BlockStateId`] at column-local `(lx, lz)` and world `y`.
    ///
    /// Returns [`BlockStateId::AIR`] if `y` is outside `[MIN_Y, MAX_Y]`.
    ///
    /// # Panics
    /// Panics if `lx >= 16` or `lz >= 16`.
    #[must_use]
    pub fn get_block(&self, lx: usize, y: i32, lz: usize) -> BlockStateId {
        assert!(
            lx < SECTION_SIZE && lz < SECTION_SIZE,
            "column local coordinates must be in 0..16"
        );
        if !(MIN_Y..=MAX_Y).contains(&y) {
            return BlockStateId::AIR;
        }
        let rel_y = (y - MIN_Y).cast_unsigned() as usize;
        self.sections[rel_y >> 4].get_block(lx, rel_y & 15, lz)
    }

    /// Sets the block at column-local `(lx, lz)` and world `y`, updating section storage and
    /// both heightmaps incrementally. Returns the previous [`BlockStateId`].
    ///
    /// # Errors
    /// Returns [`WorldError::LocalCoordOutOfBounds`] if `lx >= 16` or `lz >= 16`,
    /// [`WorldError::OutOfHeightBounds`] if `y` is outside `[MIN_Y, MAX_Y]`, or
    /// [`WorldError::UnknownBlockState`] if `id` is not registered in `registry`.
    pub fn set_block(
        &mut self,
        lx: usize,
        y: i32,
        lz: usize,
        id: BlockStateId,
        registry: &Registry,
    ) -> Result<BlockStateId, WorldError> {
        if lx >= SECTION_SIZE || lz >= SECTION_SIZE {
            return Err(WorldError::LocalCoordOutOfBounds { x: lx, y: 0, z: lz });
        }
        if !(MIN_Y..=MAX_Y).contains(&y) {
            return Err(WorldError::OutOfHeightBounds { y });
        }
        let Some(new_def) = registry.get(id) else {
            return Err(WorldError::UnknownBlockState(id));
        };

        let rel_y = (y - MIN_Y).cast_unsigned() as usize;
        Ok(self.set_block_prevalidated(lx, rel_y >> 4, rel_y & 15, lz, y, id, new_def, registry))
    }

    /// Internal fast path for `World::set_block` after bounds and registry validation.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn set_block_prevalidated(
        &mut self,
        lx: usize,
        sy: usize,
        ly: usize,
        lz: usize,
        y: i32,
        id: BlockStateId,
        new_def: &BlockDef,
        registry: &Registry,
    ) -> BlockStateId {
        let prev = self.sections[sy].set_block(lx, ly, lz, id);

        if prev != id {
            let col_idx = column_index(lx, lz);
            let y_i16 = world_y_to_i16(y);

            // Update motion-blocking heightmap.
            if new_def.is_motion_blocking() {
                if y_i16 > self.motion_blocking[col_idx] {
                    self.motion_blocking[col_idx] = y_i16;
                }
            } else if self.motion_blocking[col_idx] == y_i16 {
                self.motion_blocking[col_idx] = self.scan_highest_matching(lx, lz, y - 1, |bid| {
                    registry.get(bid).is_some_and(BlockDef::is_motion_blocking)
                });
            }

            // Update light-blocking heightmap.
            if new_def.is_light_blocking() {
                if y_i16 > self.light_blocking[col_idx] {
                    self.light_blocking[col_idx] = y_i16;
                }
            } else if self.light_blocking[col_idx] == y_i16 {
                self.light_blocking[col_idx] = self.scan_highest_matching(lx, lz, y - 1, |bid| {
                    registry.get(bid).is_some_and(BlockDef::is_light_blocking)
                });
            }
        }

        prev
    }

    /// Reads sky light (`0..=15`) at column-local `(lx, lz)` and world `y`.
    ///
    /// Returns [`ABOVE_WORLD_SKY_LIGHT`] (`15`) for `y > MAX_Y` and [`BELOW_WORLD_SKY_LIGHT`] (`0`)
    /// for `y < MIN_Y`.
    ///
    /// # Panics
    /// Panics if `lx >= 16` or `lz >= 16`.
    #[must_use]
    pub fn get_sky_light(&self, lx: usize, y: i32, lz: usize) -> u8 {
        assert!(
            lx < SECTION_SIZE && lz < SECTION_SIZE,
            "column local coordinates must be in 0..16"
        );
        if y > MAX_Y {
            return ABOVE_WORLD_SKY_LIGHT;
        }
        if y < MIN_Y {
            return BELOW_WORLD_SKY_LIGHT;
        }
        let rel_y = (y - MIN_Y).cast_unsigned() as usize;
        self.sections[rel_y >> 4].get_sky_light(lx, rel_y & 15, lz)
    }

    /// Sets sky light (`0..=15`) at column-local `(lx, lz)` and world `y`, returning the previous level.
    ///
    /// # Errors
    /// Returns [`WorldError::LocalCoordOutOfBounds`], [`WorldError::OutOfHeightBounds`], or
    /// [`WorldError::LightLevelOutOfRange`].
    pub fn set_sky_light(
        &mut self,
        lx: usize,
        y: i32,
        lz: usize,
        level: u8,
    ) -> Result<u8, WorldError> {
        if lx >= SECTION_SIZE || lz >= SECTION_SIZE {
            return Err(WorldError::LocalCoordOutOfBounds { x: lx, y: 0, z: lz });
        }
        if !(MIN_Y..=MAX_Y).contains(&y) {
            return Err(WorldError::OutOfHeightBounds { y });
        }
        let rel_y = (y - MIN_Y).cast_unsigned() as usize;
        self.sections[rel_y >> 4].set_sky_light(lx, rel_y & 15, lz, level)
    }

    /// Reads block light (`0..=15`) at column-local `(lx, lz)` and world `y`.
    ///
    /// Returns [`UNLOADED_BLOCK_LIGHT`] (`0`) if `y` is outside `[MIN_Y, MAX_Y]`.
    ///
    /// # Panics
    /// Panics if `lx >= 16` or `lz >= 16`.
    #[must_use]
    pub fn get_block_light(&self, lx: usize, y: i32, lz: usize) -> u8 {
        assert!(
            lx < SECTION_SIZE && lz < SECTION_SIZE,
            "column local coordinates must be in 0..16"
        );
        if !(MIN_Y..=MAX_Y).contains(&y) {
            return UNLOADED_BLOCK_LIGHT;
        }
        let rel_y = (y - MIN_Y).cast_unsigned() as usize;
        self.sections[rel_y >> 4].get_block_light(lx, rel_y & 15, lz)
    }

    /// Sets block light (`0..=15`) at column-local `(lx, lz)` and world `y`, returning the previous level.
    ///
    /// # Errors
    /// Returns [`WorldError::LocalCoordOutOfBounds`], [`WorldError::OutOfHeightBounds`], or
    /// [`WorldError::LightLevelOutOfRange`].
    pub fn set_block_light(
        &mut self,
        lx: usize,
        y: i32,
        lz: usize,
        level: u8,
    ) -> Result<u8, WorldError> {
        if lx >= SECTION_SIZE || lz >= SECTION_SIZE {
            return Err(WorldError::LocalCoordOutOfBounds { x: lx, y: 0, z: lz });
        }
        if !(MIN_Y..=MAX_Y).contains(&y) {
            return Err(WorldError::OutOfHeightBounds { y });
        }
        let rel_y = (y - MIN_Y).cast_unsigned() as usize;
        self.sections[rel_y >> 4].set_block_light(lx, rel_y & 15, lz, level)
    }

    /// Returns the highest motion-blocking Y at `(lx, lz)`, or [`EMPTY_HEIGHTMAP_VALUE`] (`-65`).
    ///
    /// # Panics
    /// Panics if `lx >= 16` or `lz >= 16`.
    #[must_use]
    pub fn motion_blocking_height(&self, lx: usize, lz: usize) -> i16 {
        self.motion_blocking[column_index(lx, lz)]
    }

    /// Returns the highest light-blocking Y at `(lx, lz)`, or [`EMPTY_HEIGHTMAP_VALUE`] (`-65`).
    ///
    /// # Panics
    /// Panics if `lx >= 16` or `lz >= 16`.
    #[must_use]
    pub fn light_blocking_height(&self, lx: usize, lz: usize) -> i16 {
        self.light_blocking[column_index(lx, lz)]
    }

    /// Returns the raw 256-entry motion-blocking heightmap (indexed by [`column_index`]).
    #[must_use]
    pub const fn motion_blocking_map(&self) -> &[i16; COLUMN_AREA] {
        &self.motion_blocking
    }

    /// Returns the raw 256-entry light-blocking heightmap (indexed by [`column_index`]).
    #[must_use]
    pub const fn light_blocking_map(&self) -> &[i16; COLUMN_AREA] {
        &self.light_blocking
    }

    /// Recomputes both heightmaps from scratch across all 256 columns using `registry`.
    ///
    /// Scans sections top-down in native YZX memory order (skipping empty sections in O(1)) and
    /// stops as soon as every column has resolved both heights.
    pub fn recompute_heightmaps(&mut self, registry: &Registry) {
        self.motion_blocking.fill(EMPTY_HEIGHTMAP_VALUE);
        self.light_blocking.fill(EMPTY_HEIGHTMAP_VALUE);
        let mut unresolved = COLUMN_AREA * 2;

        for sy in (0..SECTION_COUNT).rev() {
            let Some(blocks) = self.sections[sy].blocks_raw() else {
                continue;
            };
            let base_y = section_base_y(sy);
            for ly in (0..SECTION_SIZE).rev() {
                let y_i16 = world_y_to_i16(base_y + local_coord_to_i32(ly));
                let layer_offset = ly << 8;
                for col_idx in 0..COLUMN_AREA {
                    let raw = blocks[layer_offset | col_idx];
                    if raw == 0 {
                        continue;
                    }
                    let need_motion = self.motion_blocking[col_idx] == EMPTY_HEIGHTMAP_VALUE;
                    let need_light = self.light_blocking[col_idx] == EMPTY_HEIGHTMAP_VALUE;
                    if !need_motion && !need_light {
                        continue;
                    }
                    if let Some(def) = registry.get(BlockStateId::new(raw)) {
                        if need_motion && def.is_motion_blocking() {
                            self.motion_blocking[col_idx] = y_i16;
                            unresolved -= 1;
                        }
                        if need_light && def.is_light_blocking() {
                            self.light_blocking[col_idx] = y_i16;
                            unresolved -= 1;
                        }
                        if unresolved == 0 {
                            return;
                        }
                    }
                }
            }
        }
    }

    /// Returns the number of sections in this column that contain at least one non-air block.
    #[must_use]
    pub fn non_empty_section_count(&self) -> usize {
        self.sections.iter().filter(|s| !s.is_empty()).count()
    }

    /// Returns heap bytes owned by this column's sections (excluding `size_of::<ChunkColumn>()`).
    #[must_use]
    pub fn heap_bytes(&self) -> usize {
        self.sections.iter().map(ChunkSection::heap_bytes).sum()
    }

    /// Returns the estimated total memory footprint of this column in bytes
    /// (`size_of::<ChunkColumn>() + heap_bytes()`).
    #[must_use]
    pub fn memory_bytes(&self) -> usize {
        size_of::<Self>() + self.heap_bytes()
    }

    fn scan_highest_matching<F>(&self, lx: usize, lz: usize, start_y: i32, predicate: F) -> i16
    where
        F: Fn(BlockStateId) -> bool,
    {
        if start_y < MIN_Y {
            return EMPTY_HEIGHTMAP_VALUE;
        }
        let clamped_start = start_y.min(MAX_Y);
        let rel_offset = (clamped_start - MIN_Y).cast_unsigned() as usize;
        let top_section = rel_offset >> 4;
        let top_local = rel_offset & 15;
        let col_offset = column_index(lx, lz);

        for sy in (0..=top_section).rev() {
            let Some(blocks) = self.sections[sy].blocks_raw() else {
                continue;
            };
            let max_ly = if sy == top_section {
                top_local
            } else {
                SECTION_SIZE - 1
            };
            let base_y = section_base_y(sy);
            for ly in (0..=max_ly).rev() {
                let raw = blocks[(ly << 8) | col_offset];
                if raw != 0 {
                    let id = BlockStateId::new(raw);
                    if predicate(id) {
                        return world_y_to_i16(base_y + local_coord_to_i32(ly));
                    }
                }
            }
        }
        EMPTY_HEIGHTMAP_VALUE
    }
}

impl Default for ChunkColumn {
    fn default() -> Self {
        Self::new()
    }
}

#[inline]
#[allow(clippy::cast_possible_truncation)]
const fn world_y_to_i16(y: i32) -> i16 {
    debug_assert!(y >= MIN_Y && y <= MAX_Y);
    y as i16
}

#[inline]
#[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
const fn local_coord_to_i32(local: usize) -> i32 {
    debug_assert!(local < SECTION_SIZE);
    local as i32
}

#[inline]
#[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
const fn section_base_y(sy: usize) -> i32 {
    debug_assert!(sy < SECTION_COUNT);
    MIN_Y + (sy as i32) * SECTION_SIZE_I32
}
