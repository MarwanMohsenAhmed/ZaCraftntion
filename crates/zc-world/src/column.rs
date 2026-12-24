//! 16×256×16 chunk column storing 16 vertical sections and two heightmaps.

use std::mem::size_of;

use zc_registry::{BlockStateId, Registry};

use crate::{
    column_index, ChunkSection, WorldError, ABOVE_WORLD_SKY_LIGHT, BELOW_WORLD_SKY_LIGHT,
    COLUMN_AREA, EMPTY_HEIGHTMAP_VALUE, MAX_Y, MIN_Y, SECTION_COUNT, SECTION_SIZE,
    UNLOADED_BLOCK_LIGHT,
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
        let rel_y = (y - MIN_Y) as usize;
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

        let rel_y = (y - MIN_Y) as usize;
        let prev = self.sections[rel_y >> 4].set_block(lx, rel_y & 15, lz, id);

        if prev != id {
            let col_idx = column_index(lx, lz);
            let y_i16 = y as i16;

            // Update motion-blocking heightmap.
            if new_def.is_motion_blocking() {
                if y_i16 > self.motion_blocking[col_idx] {
                    self.motion_blocking[col_idx] = y_i16;
                }
            } else if self.motion_blocking[col_idx] == y_i16 {
                self.motion_blocking[col_idx] = self.scan_highest_matching(lx, lz, y - 1, |bid| {
                    registry
                        .get(bid)
                        .is_some_and(zc_registry::BlockDef::is_motion_blocking)
                });
            }

            // Update light-blocking heightmap.
            if new_def.is_light_blocking() {
                if y_i16 > self.light_blocking[col_idx] {
                    self.light_blocking[col_idx] = y_i16;
                }
            } else if self.light_blocking[col_idx] == y_i16 {
                self.light_blocking[col_idx] = self.scan_highest_matching(lx, lz, y - 1, |bid| {
                    registry
                        .get(bid)
                        .is_some_and(zc_registry::BlockDef::is_light_blocking)
                });
            }
        }

        Ok(prev)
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
        let rel_y = (y - MIN_Y) as usize;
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
        let rel_y = (y - MIN_Y) as usize;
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
        let rel_y = (y - MIN_Y) as usize;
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
        let rel_y = (y - MIN_Y) as usize;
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
    pub fn recompute_heightmaps(&mut self, registry: &Registry) {
        for lz in 0..SECTION_SIZE {
            for lx in 0..SECTION_SIZE {
                let col_idx = column_index(lx, lz);
                let mut motion_y = EMPTY_HEIGHTMAP_VALUE;
                let mut light_y = EMPTY_HEIGHTMAP_VALUE;

                'sections: for sy in (0..SECTION_COUNT).rev() {
                    let section = &self.sections[sy];
                    if section.is_empty() {
                        continue;
                    }
                    let base_y = MIN_Y + (sy as i32) * (SECTION_SIZE as i32);
                    for ly in (0..SECTION_SIZE).rev() {
                        let id = section.get_block(lx, ly, lz);
                        if id.is_air() {
                            continue;
                        }
                        if let Some(def) = registry.get(id) {
                            let y_i16 = (base_y + ly as i32) as i16;
                            if motion_y == EMPTY_HEIGHTMAP_VALUE && def.is_motion_blocking() {
                                motion_y = y_i16;
                            }
                            if light_y == EMPTY_HEIGHTMAP_VALUE && def.is_light_blocking() {
                                light_y = y_i16;
                            }
                            if motion_y != EMPTY_HEIGHTMAP_VALUE && light_y != EMPTY_HEIGHTMAP_VALUE
                            {
                                break 'sections;
                            }
                        }
                    }
                }

                self.motion_blocking[col_idx] = motion_y;
                self.light_blocking[col_idx] = light_y;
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
        let start_rel = (clamped_start - MIN_Y) as usize;
        let start_sy = start_rel >> 4;
        let start_ly = start_rel & 15;

        for sy in (0..=start_sy).rev() {
            let section = &self.sections[sy];
            if section.is_empty() {
                continue;
            }
            let max_ly = if sy == start_sy {
                start_ly
            } else {
                SECTION_SIZE - 1
            };
            let base_y = MIN_Y + (sy as i32) * (SECTION_SIZE as i32);
            for ly in (0..=max_ly).rev() {
                let id = section.get_block(lx, ly, lz);
                if !id.is_air() && predicate(id) {
                    return (base_y + ly as i32) as i16;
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
