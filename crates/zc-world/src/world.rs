//! Single-owner voxel world store, dirty section tracking, snapshot builder, and deterministic hash.

use std::collections::{BTreeSet, HashMap};
use std::mem::size_of;

use zc_registry::{BlockStateId, Registry};

use crate::section::get_nibble;
use crate::{
    section_index, BlockPos, ChunkColumn, ChunkPos, SectionPos, SectionSnapshot, WorldError,
    ABOVE_WORLD_SKY_LIGHT, BELOW_WORLD_SKY_LIGHT, MAX_Y, MIN_Y, NIBBLE_ARRAY_LEN, SECTION_COUNT,
    SECTION_SIZE, SECTION_VOLUME, SNAPSHOT_SIZE, SNAPSHOT_VOLUME, UNLOADED_BLOCK_LIGHT,
    UNLOADED_SKY_LIGHT,
};

const FNV1A_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV1A_PRIME: u64 = 0x0100_0000_01b3;

/// Single-owner chunk store managing loaded [`ChunkColumn`]s and deterministic dirty section sets.
///
/// # Determinism
/// `chunks` is backed by `HashMap<ChunkPos, ChunkColumn>` for O(1) expected lookups. Every
/// order-sensitive operation ([`World::sorted_chunk_positions`], [`World::dirty_sections`],
/// [`World::consume_dirty`], and [`World::world_hash`]) imposes a canonical sorted order so
/// `HashMap` randomization never leaks into simulation or replay state.
#[derive(Clone, Debug)]
pub struct World {
    chunks: HashMap<ChunkPos, ChunkColumn>,
    dirty_sections: BTreeSet<SectionPos>,
}

impl World {
    /// Creates an empty [`World`] with no loaded chunks.
    #[must_use]
    pub fn new() -> Self {
        Self {
            chunks: HashMap::new(),
            dirty_sections: BTreeSet::new(),
        }
    }

    /// Inserts or replaces the [`ChunkColumn`] at `pos`, returning any previously loaded column.
    ///
    /// Does not automatically mark sections dirty; callers loading pre-populated chunks should
    /// call [`World::mark_chunk_dirty`] if immediate remeshing is desired.
    pub fn insert_chunk(&mut self, pos: ChunkPos, column: ChunkColumn) -> Option<ChunkColumn> {
        self.chunks.insert(pos, column)
    }

    /// Removes and returns the [`ChunkColumn`] at `pos`, also clearing any pending dirty flags
    /// belonging to that chunk.
    pub fn remove_chunk(&mut self, pos: ChunkPos) -> Option<ChunkColumn> {
        let removed = self.chunks.remove(&pos);
        if removed.is_some() {
            for sy in 0..SECTION_COUNT as i32 {
                self.dirty_sections.remove(&pos.section_pos(sy));
            }
        }
        removed
    }

    /// Returns a reference to the loaded [`ChunkColumn`] at `pos`, if present.
    #[must_use]
    pub fn get_chunk(&self, pos: ChunkPos) -> Option<&ChunkColumn> {
        self.chunks.get(&pos)
    }

    /// Returns a mutable reference to the loaded [`ChunkColumn`] at `pos`, if present.
    #[must_use]
    pub fn get_chunk_mut(&mut self, pos: ChunkPos) -> Option<&mut ChunkColumn> {
        self.chunks.get_mut(&pos)
    }

    /// Returns `true` if a chunk column is loaded at `pos`.
    #[must_use]
    pub fn contains_chunk(&self, pos: ChunkPos) -> bool {
        self.chunks.contains_key(&pos)
    }

    /// Returns the number of currently loaded chunk columns.
    #[must_use]
    pub fn loaded_chunk_count(&self) -> usize {
        self.chunks.len()
    }

    /// Returns all loaded [`ChunkPos`] values sorted deterministically by `(x, z)`.
    #[must_use]
    pub fn sorted_chunk_positions(&self) -> Vec<ChunkPos> {
        let mut positions: Vec<ChunkPos> = self.chunks.keys().copied().collect();
        positions.sort_unstable();
        positions
    }

    /// Reads the [`BlockStateId`] at `pos`.
    ///
    /// Returns [`BlockStateId::AIR`] if `pos.y` is outside `[MIN_Y, MAX_Y]` or the chunk is
    /// unloaded. Never panics.
    #[must_use]
    pub fn get_block(&self, pos: BlockPos) -> BlockStateId {
        if !pos.is_in_bounds() {
            return BlockStateId::AIR;
        }
        let chunk_pos = pos.chunk_pos();
        let Some(col) = self.chunks.get(&chunk_pos) else {
            return BlockStateId::AIR;
        };
        let (lx, _ly, lz) = pos.local_coords();
        col.get_block(lx, pos.y, lz)
    }

    /// Writes `id` at `pos`, updating section storage, non-air counts, heightmaps, and the dirty
    /// section set. Returns the previous [`BlockStateId`].
    ///
    /// When `id` differs from the previous block, marks the containing section dirty plus every
    /// loaded, in-bounds neighbor section whose 18×18×18 [`SectionSnapshot`] covers `pos` (face,
    /// edge, and corner neighbors when `pos` lies on section/chunk borders).
    ///
    /// # Errors
    /// Returns [`WorldError::OutOfHeightBounds`], [`WorldError::UnknownBlockState`], or
    /// [`WorldError::ChunkUnloaded`]. On error, world state and dirty flags are unchanged.
    pub fn set_block(
        &mut self,
        pos: BlockPos,
        id: BlockStateId,
        registry: &Registry,
    ) -> Result<BlockStateId, WorldError> {
        if !pos.is_in_bounds() {
            return Err(WorldError::OutOfHeightBounds { y: pos.y });
        }
        if !registry.contains_id(id) {
            return Err(WorldError::UnknownBlockState(id));
        }
        let chunk_pos = pos.chunk_pos();
        let (lx, ly, lz) = pos.local_coords();
        let Some(col) = self.chunks.get_mut(&chunk_pos) else {
            return Err(WorldError::ChunkUnloaded(chunk_pos));
        };
        let prev = col.set_block(lx, pos.y, lz, id, registry)?;
        if prev != id {
            self.mark_dirty_for_edit(pos.section_pos(), lx, ly, lz);
        }
        Ok(prev)
    }

    /// Reads the sky-light level (`0..=15`) at `pos`. Never panics.
    ///
    /// Defaults:
    /// - `pos.y > MAX_Y`: [`ABOVE_WORLD_SKY_LIGHT`] (`15`)
    /// - `pos.y < MIN_Y`: [`BELOW_WORLD_SKY_LIGHT`] (`0`)
    /// - Unloaded chunk: [`UNLOADED_SKY_LIGHT`] (`15`)
    #[must_use]
    pub fn get_sky_light(&self, pos: BlockPos) -> u8 {
        if pos.y > MAX_Y {
            return ABOVE_WORLD_SKY_LIGHT;
        }
        if pos.y < MIN_Y {
            return BELOW_WORLD_SKY_LIGHT;
        }
        let chunk_pos = pos.chunk_pos();
        let Some(col) = self.chunks.get(&chunk_pos) else {
            return UNLOADED_SKY_LIGHT;
        };
        let (lx, _ly, lz) = pos.local_coords();
        col.get_sky_light(lx, pos.y, lz)
    }

    /// Sets the sky-light level (`0..=15`) at `pos`, returning the previous level.
    ///
    /// Marks affected sections dirty if the stored value changes.
    ///
    /// # Errors
    /// Returns [`WorldError::OutOfHeightBounds`], [`WorldError::LightLevelOutOfRange`], or
    /// [`WorldError::ChunkUnloaded`].
    pub fn set_sky_light(&mut self, pos: BlockPos, level: u8) -> Result<u8, WorldError> {
        if !pos.is_in_bounds() {
            return Err(WorldError::OutOfHeightBounds { y: pos.y });
        }
        let chunk_pos = pos.chunk_pos();
        let (lx, ly, lz) = pos.local_coords();
        let Some(col) = self.chunks.get_mut(&chunk_pos) else {
            return Err(WorldError::ChunkUnloaded(chunk_pos));
        };
        let prev = col.set_sky_light(lx, pos.y, lz, level)?;
        if prev != level {
            self.mark_dirty_for_edit(pos.section_pos(), lx, ly, lz);
        }
        Ok(prev)
    }

    /// Reads the block-light level (`0..=15`) at `pos`. Never panics.
    ///
    /// Returns [`UNLOADED_BLOCK_LIGHT`] (`0`) for out-of-height coordinates or unloaded chunks.
    #[must_use]
    pub fn get_block_light(&self, pos: BlockPos) -> u8 {
        if !pos.is_in_bounds() {
            return UNLOADED_BLOCK_LIGHT;
        }
        let chunk_pos = pos.chunk_pos();
        let Some(col) = self.chunks.get(&chunk_pos) else {
            return UNLOADED_BLOCK_LIGHT;
        };
        let (lx, _ly, lz) = pos.local_coords();
        col.get_block_light(lx, pos.y, lz)
    }

    /// Sets the block-light level (`0..=15`) at `pos`, returning the previous level.
    ///
    /// Marks affected sections dirty if the stored value changes.
    ///
    /// # Errors
    /// Returns [`WorldError::OutOfHeightBounds`], [`WorldError::LightLevelOutOfRange`], or
    /// [`WorldError::ChunkUnloaded`].
    pub fn set_block_light(&mut self, pos: BlockPos, level: u8) -> Result<u8, WorldError> {
        if !pos.is_in_bounds() {
            return Err(WorldError::OutOfHeightBounds { y: pos.y });
        }
        let chunk_pos = pos.chunk_pos();
        let (lx, ly, lz) = pos.local_coords();
        let Some(col) = self.chunks.get_mut(&chunk_pos) else {
            return Err(WorldError::ChunkUnloaded(chunk_pos));
        };
        let prev = col.set_block_light(lx, pos.y, lz, level)?;
        if prev != level {
            self.mark_dirty_for_edit(pos.section_pos(), lx, ly, lz);
        }
        Ok(prev)
    }

    /// Manually marks a single in-bounds, loaded section dirty.
    ///
    /// Out-of-bounds or unloaded sections are ignored.
    pub fn mark_section_dirty(&mut self, pos: SectionPos) {
        if pos.is_in_bounds() && self.chunks.contains_key(&pos.chunk_pos()) {
            self.dirty_sections.insert(pos);
        }
    }

    /// Manually marks all 16 sections of a loaded chunk dirty.
    ///
    /// Unloaded chunks are ignored.
    pub fn mark_chunk_dirty(&mut self, pos: ChunkPos) {
        if self.chunks.contains_key(&pos) {
            for sy in 0..SECTION_COUNT as i32 {
                self.dirty_sections.insert(pos.section_pos(sy));
            }
        }
    }

    /// Returns `true` if `pos` is currently queued as dirty (non-consuming).
    #[must_use]
    pub fn is_section_dirty(&self, pos: SectionPos) -> bool {
        self.dirty_sections.contains(&pos)
    }

    /// Returns the number of currently dirty sections (non-consuming).
    #[must_use]
    pub fn dirty_section_count(&self) -> usize {
        self.dirty_sections.len()
    }

    /// Returns all currently dirty sections in deterministic ascending `(x, y, z)` order
    /// without clearing the dirty set.
    #[must_use]
    pub fn dirty_sections(&self) -> Vec<SectionPos> {
        self.dirty_sections.iter().copied().collect()
    }

    /// Drains and returns all currently dirty sections in deterministic ascending `(x, y, z)` order.
    #[must_use]
    pub fn consume_dirty(&mut self) -> Vec<SectionPos> {
        std::mem::take(&mut self.dirty_sections)
            .into_iter()
            .collect()
    }

    /// Builds an owned 18×18×18 [`SectionSnapshot`] centered on `pos`.
    ///
    /// Resolves the 3×3 neighborhood of chunk columns once (9 `HashMap` lookups) and copies
    /// block IDs, sky light, and block light into contiguous YZX buffers.
    ///
    /// # Errors
    /// Returns [`WorldError::SectionYOutOfBounds`] if `pos.y` is outside `0..16`, or
    /// [`WorldError::ChunkUnloaded`] if `pos.chunk_pos()` is not loaded.
    pub fn build_section_snapshot(&self, pos: SectionPos) -> Result<SectionSnapshot, WorldError> {
        if !pos.is_in_bounds() {
            return Err(WorldError::SectionYOutOfBounds { section_y: pos.y });
        }
        let center_chunk = pos.chunk_pos();
        if !self.chunks.contains_key(&center_chunk) {
            return Err(WorldError::ChunkUnloaded(center_chunk));
        }

        // Resolve the 3x3 chunk neighborhood once: index = (dz + 1) * 3 + (dx + 1).
        let mut neighbors: [Option<&ChunkColumn>; 9] = [None; 9];
        for dz in -1..=1_i32 {
            for dx in -1..=1_i32 {
                let cp = ChunkPos::new(pos.x + dx, pos.z + dz);
                neighbors[((dz + 1) * 3 + (dx + 1)) as usize] = self.chunks.get(&cp);
            }
        }

        let mut blocks = Box::new([0u16; SNAPSHOT_VOLUME]);
        let mut sky_light = Box::new([0u8; SNAPSHOT_VOLUME]);
        let mut block_light = Box::new([0u8; SNAPSHOT_VOLUME]);

        let mut out_idx = 0usize;
        for ly in -1..=16_i32 {
            let (dy, src_ly) = split_padded_axis(ly);
            let target_sy = pos.y + dy;
            let y_out_of_bounds = !(0..SECTION_COUNT as i32).contains(&target_sy);

            for lz in -1..=16_i32 {
                let (dz, src_lz) = split_padded_axis(lz);
                let row_chunk_base = ((dz + 1) * 3) as usize;

                for lx in -1..=16_i32 {
                    if y_out_of_bounds {
                        // Above MAX_Y gets sky=15; below MIN_Y gets sky=0. Blocks/block_light stay 0.
                        if target_sy >= SECTION_COUNT as i32 {
                            sky_light[out_idx] = ABOVE_WORLD_SKY_LIGHT;
                        } else {
                            sky_light[out_idx] = BELOW_WORLD_SKY_LIGHT;
                        }
                        out_idx += 1;
                        continue;
                    }

                    let (dx, src_lx) = split_padded_axis(lx);
                    let col_opt = neighbors[row_chunk_base + (dx + 1) as usize];

                    if let Some(col) = col_opt {
                        let sec = &col.sections()[target_sy as usize];
                        let sidx = section_index(src_lx, src_ly, src_lz);
                        if let Some(raw_blocks) = sec.blocks_raw() {
                            blocks[out_idx] = raw_blocks[sidx];
                        }
                        sky_light[out_idx] = match sec.sky_light_raw() {
                            Some(raw_sky) => get_nibble(raw_sky, sidx),
                            None => sec.sky_light_uniform(),
                        };
                        block_light[out_idx] = match sec.block_light_raw() {
                            Some(raw_blk) => get_nibble(raw_blk, sidx),
                            None => sec.block_light_uniform(),
                        };
                    } else {
                        // Unloaded horizontal neighbor chunk.
                        sky_light[out_idx] = UNLOADED_SKY_LIGHT;
                        block_light[out_idx] = UNLOADED_BLOCK_LIGHT;
                    }

                    out_idx += 1;
                }
            }
        }
        debug_assert_eq!(out_idx, SNAPSHOT_SIZE * SNAPSHOT_SIZE * SNAPSHOT_SIZE);

        Ok(SectionSnapshot::from_raw(
            pos,
            blocks,
            sky_light,
            block_light,
        ))
    }

    /// Computes a deterministic 64-bit FNV-1a hash of the entire logical world state.
    ///
    /// # Guarantees
    /// - Independent of chunk insertion order or `HashMap` bucket layout.
    /// - Independent of internal lazy-allocation state (a collapsed all-air section hashes
    ///   identically to an allocated all-air section; a uniform light layer hashes identically
    ///   to an allocated uniform nibble array).
    /// - Sensitive to chunk coordinates, heightmaps, block IDs, sky light, and block light.
    #[must_use]
    pub fn world_hash(&self) -> u64 {
        let mut h = FNV1A_OFFSET_BASIS;
        let positions = self.sorted_chunk_positions();

        fnv1a_update(&mut h, &(positions.len() as u64).to_le_bytes());

        let zero_block_chunk = [0u8; 256];
        for pos in positions {
            let col = &self.chunks[&pos];
            fnv1a_update(&mut h, &pos.x.to_le_bytes());
            fnv1a_update(&mut h, &pos.z.to_le_bytes());

            for &hm in col.motion_blocking_map() {
                fnv1a_update(&mut h, &hm.to_le_bytes());
            }
            for &hm in col.light_blocking_map() {
                fnv1a_update(&mut h, &hm.to_le_bytes());
            }

            for sec in col.sections() {
                // Logical block data: 4096 u16 little-endian bytes (8192 bytes).
                if let Some(raw_blocks) = sec.blocks_raw() {
                    for &b in raw_blocks {
                        fnv1a_update(&mut h, &b.to_le_bytes());
                    }
                } else {
                    // 32 * 256 = 8192 zero bytes.
                    for _ in 0..(SECTION_VOLUME * 2 / 256) {
                        fnv1a_update(&mut h, &zero_block_chunk);
                    }
                }

                // Logical sky light: 2048 packed nibble bytes.
                if let Some(raw_sky) = sec.sky_light_raw() {
                    fnv1a_update(&mut h, raw_sky);
                } else {
                    let u = sec.sky_light_uniform();
                    let packed = (u << 4) | u;
                    let buf = [packed; 64];
                    for _ in 0..(NIBBLE_ARRAY_LEN / 64) {
                        fnv1a_update(&mut h, &buf);
                    }
                }

                // Logical block light: 2048 packed nibble bytes.
                if let Some(raw_blk) = sec.block_light_raw() {
                    fnv1a_update(&mut h, raw_blk);
                } else {
                    let u = sec.block_light_uniform();
                    let packed = (u << 4) | u;
                    let buf = [packed; 64];
                    for _ in 0..(NIBBLE_ARRAY_LEN / 64) {
                        fnv1a_update(&mut h, &buf);
                    }
                }
            }
        }

        h
    }

    /// Returns an estimated total memory footprint of this [`World`] in bytes.
    ///
    /// Includes `size_of::<World>()`, `HashMap` entry table capacity for `(ChunkPos, ChunkColumn)`,
    /// heap bytes owned by all loaded sections, and an estimate for pending dirty-set entries.
    #[must_use]
    pub fn memory_bytes(&self) -> usize {
        let map_table_bytes =
            self.chunks.capacity() * (size_of::<ChunkPos>() + size_of::<ChunkColumn>() + 8);
        let section_heap_bytes: usize = self.chunks.values().map(ChunkColumn::heap_bytes).sum();
        let dirty_bytes = self.dirty_sections.len() * (size_of::<SectionPos>() + 16);
        size_of::<Self>() + map_table_bytes + section_heap_bytes + dirty_bytes
    }

    fn mark_dirty_for_edit(&mut self, center: SectionPos, lx: usize, ly: usize, lz: usize) {
        let dx_options: [i32; 2] = if lx == 0 {
            [0, -1]
        } else if lx == SECTION_SIZE - 1 {
            [0, 1]
        } else {
            [0, 0]
        };
        let dy_options: [i32; 2] = if ly == 0 {
            [0, -1]
        } else if ly == SECTION_SIZE - 1 {
            [0, 1]
        } else {
            [0, 0]
        };
        let dz_options: [i32; 2] = if lz == 0 {
            [0, -1]
        } else if lz == SECTION_SIZE - 1 {
            [0, 1]
        } else {
            [0, 0]
        };

        let dx_len = if dx_options[1] == 0 { 1 } else { 2 };
        let dy_len = if dy_options[1] == 0 { 1 } else { 2 };
        let dz_len = if dz_options[1] == 0 { 1 } else { 2 };

        for &dx in &dx_options[..dx_len] {
            for &dz in &dz_options[..dz_len] {
                let target_chunk = ChunkPos::new(center.x + dx, center.z + dz);
                if !self.chunks.contains_key(&target_chunk) {
                    continue;
                }
                for &dy in &dy_options[..dy_len] {
                    let target_sec = SectionPos::new(center.x + dx, center.y + dy, center.z + dz);
                    if target_sec.is_in_bounds() {
                        self.dirty_sections.insert(target_sec);
                    }
                }
            }
        }
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

#[inline]
const fn split_padded_axis(coord: i32) -> (i32, usize) {
    if coord < 0 {
        (-1, SECTION_SIZE - 1)
    } else if coord >= SECTION_SIZE as i32 {
        (1, 0)
    } else {
        (0, coord as usize)
    }
}

#[inline]
fn fnv1a_update(hash: &mut u64, bytes: &[u8]) {
    let mut h = *hash;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(FNV1A_PRIME);
    }
    *hash = h;
}
