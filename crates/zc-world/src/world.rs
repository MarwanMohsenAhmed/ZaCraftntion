//! Single-owner voxel world store, dirty section tracking, snapshot builder, and deterministic hash.

use std::collections::{BTreeSet, HashMap};
use std::hash::{BuildHasherDefault, Hasher};
use std::mem::size_of;

use zc_registry::{BlockStateId, Registry};

use crate::section::{alloc_boxed_array, get_nibble};
use crate::{
    BlockEntity, BlockEntityStore, BlockPos, ChunkColumn, ChunkPos, ChunkSection, SectionPos,
    SectionSnapshot, WorldError, ABOVE_WORLD_SKY_LIGHT, BELOW_WORLD_SKY_LIGHT, MAX_LIGHT, MAX_Y,
    MIN_Y, NIBBLE_ARRAY_LEN, SECTION_COUNT, SECTION_COUNT_I32, SECTION_SIZE, SECTION_VOLUME,
    SNAPSHOT_SIZE, SNAPSHOT_VOLUME, UNLOADED_BLOCK_LIGHT, UNLOADED_SKY_LIGHT,
};

const FNV1A_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV1A_PRIME: u64 = 0x0100_0000_01b3;

/// `FNV1A_PRIME.wrapping_pow(8192)` — exact algebraic skip for 8,192 zero bytes (empty section blocks).
const FNV1A_PRIME_POW_8192: u64 = pow_u64(FNV1A_PRIME, 8_192);
/// `FNV1A_PRIME.wrapping_pow(2048)` — exact algebraic skip for 2,048 zero bytes (uniform-0 light).
const FNV1A_PRIME_POW_2048: u64 = pow_u64(FNV1A_PRIME, 2_048);

/// Each snapshot axis splits into 3 contiguous bands: `(section_offset, dst_start, src_start, len)`.
const SNAPSHOT_BANDS: [(i32, usize, usize, usize); 3] = [
    (-1, 0, SECTION_SIZE - 1, 1),
    (0, 1, 0, SECTION_SIZE),
    (1, SECTION_SIZE + 1, 0, 1),
];

const _: () = {
    assert!(SECTION_VOLUME * 2 == 8_192);
    assert!(NIBBLE_ARRAY_LEN == 2_048);
};

const fn pow_u64(mut base: u64, mut exp: u32) -> u64 {
    let mut acc = 1u64;
    while exp > 0 {
        if (exp & 1) != 0 {
            acc = acc.wrapping_mul(base);
        }
        base = base.wrapping_mul(base);
        exp >>= 1;
    }
    acc
}

/// Fast zero-dependency non-cryptographic hasher tuned for [`ChunkPos`] keys.
#[derive(Default)]
struct ChunkPosHasher {
    state: u64,
}

impl Hasher for ChunkPosHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.state
    }

    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.state = (self.state ^ u64::from(b)).wrapping_mul(0x517c_c1b7_2722_0a95);
        }
    }

    #[inline]
    fn write_i32(&mut self, i: i32) {
        self.state = self
            .state
            .rotate_left(5)
            .bitxor_mul(u64::from(i.cast_unsigned()));
    }
}

trait HashMix {
    fn bitxor_mul(self, rhs: u64) -> u64;
}

impl HashMix for u64 {
    #[inline]
    fn bitxor_mul(self, rhs: u64) -> u64 {
        (self ^ rhs).wrapping_mul(0x517c_c1b7_2722_0a95)
    }
}

type ChunkMap = HashMap<ChunkPos, Box<ChunkColumn>, BuildHasherDefault<ChunkPosHasher>>;

/// Single-owner chunk store managing loaded [`ChunkColumn`]s and deterministic dirty section sets.
///
/// # Determinism
/// `chunks` is backed by a `HashMap` for O(1) expected lookups. Every order-sensitive operation
/// ([`World::sorted_chunk_positions`], [`World::dirty_sections`], [`World::consume_dirty`], and
/// [`World::world_hash`]) imposes a canonical sorted order so hash bucket layout never leaks into
/// simulation or replay state.
#[derive(Clone, Debug)]
pub struct World {
    chunks: ChunkMap,
    dirty_sections: BTreeSet<SectionPos>,
    block_entities: BlockEntityStore,
}

impl World {
    /// Creates an empty [`World`] with no loaded chunks.
    #[must_use]
    pub fn new() -> Self {
        Self {
            chunks: HashMap::default(),
            dirty_sections: BTreeSet::new(),
            block_entities: BlockEntityStore::new(),
        }
    }

    /// Inserts or replaces the [`ChunkColumn`] at `pos`, returning any previously loaded column.
    ///
    /// Does not automatically mark sections dirty; callers loading pre-populated chunks should
    /// call [`World::mark_chunk_dirty`] if immediate remeshing is desired.
    pub fn insert_chunk(&mut self, pos: ChunkPos, column: ChunkColumn) -> Option<ChunkColumn> {
        self.chunks.insert(pos, Box::new(column)).map(|prev| *prev)
    }

    /// Removes and returns the [`ChunkColumn`] at `pos`, also clearing any pending dirty flags
    /// belonging to that chunk.
    pub fn remove_chunk(&mut self, pos: ChunkPos) -> Option<ChunkColumn> {
        let removed = self.chunks.remove(&pos).map(|col| *col);
        if removed.is_some() {
            for sy in 0..SECTION_COUNT_I32 {
                self.dirty_sections.remove(&pos.section_pos(sy));
            }
            self.block_entities.remove_chunk(pos);
        }
        removed
    }

    /// Returns a reference to the loaded [`ChunkColumn`] at `pos`, if present.
    #[must_use]
    pub fn get_chunk(&self, pos: ChunkPos) -> Option<&ChunkColumn> {
        self.chunks.get(&pos).map(Box::as_ref)
    }

    /// Returns a mutable reference to the loaded [`ChunkColumn`] at `pos`, if present.
    #[must_use]
    pub fn get_chunk_mut(&mut self, pos: ChunkPos) -> Option<&mut ChunkColumn> {
        self.chunks.get_mut(&pos).map(Box::as_mut)
    }

    /// Returns `true` if a chunk column is loaded at `pos`.
    #[must_use]
    pub fn contains_chunk(&self, pos: ChunkPos) -> bool {
        self.chunks.contains_key(&pos)
    }

    /// Returns a reference to the block entity at `pos`, if present.
    #[must_use]
    pub fn block_entity(&self, pos: BlockPos) -> Option<&BlockEntity> {
        self.block_entities.get(pos)
    }

    /// Returns a mutable reference to the block entity at `pos`, if present.
    #[must_use]
    pub fn block_entity_mut(&mut self, pos: BlockPos) -> Option<&mut BlockEntity> {
        self.block_entities.get_mut(pos)
    }

    /// Inserts or replaces the block entity at `pos`, returning any previous entry.
    pub fn set_block_entity(&mut self, pos: BlockPos, entity: BlockEntity) -> Option<BlockEntity> {
        self.block_entities.insert(pos, entity)
    }

    /// Removes and returns the block entity at `pos`, if present.
    pub fn remove_block_entity(&mut self, pos: BlockPos) -> Option<BlockEntity> {
        self.block_entities.remove(pos)
    }

    /// Iterates over all stored block entities in canonical sorted `BlockPos` order.
    pub fn block_entities(&self) -> impl Iterator<Item = (BlockPos, &BlockEntity)> {
        self.block_entities.iter()
    }

    /// Returns all stored block-entity positions in canonical sorted order.
    #[must_use]
    pub fn block_entity_positions(&self) -> Vec<BlockPos> {
        self.block_entities.positions()
    }

    /// Returns the number of stored block entities.
    #[must_use]
    pub fn block_entity_count(&self) -> usize {
        self.block_entities.len()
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
        let Some(new_def) = registry.get(id) else {
            return Err(WorldError::UnknownBlockState(id));
        };
        let chunk_pos = pos.chunk_pos();
        let Some(col) = self.chunks.get_mut(&chunk_pos) else {
            return Err(WorldError::ChunkUnloaded(chunk_pos));
        };
        let rel_y = (pos.y - MIN_Y).cast_unsigned() as usize;
        let sy = rel_y >> 4;
        let ly = rel_y & 15;
        let lx = (pos.x.cast_unsigned() & 15) as usize;
        let lz = (pos.z.cast_unsigned() & 15) as usize;

        let prev = col.set_block_prevalidated(lx, sy, ly, lz, pos.y, id, new_def, registry);
        if prev != id {
            if id == BlockStateId::AIR {
                self.block_entities.remove(pos);
            }
            let center = SectionPos::new(chunk_pos.x, section_idx_to_i32(sy), chunk_pos.z);
            self.mark_dirty_for_edit(center, lx, ly, lz);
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
        if level > MAX_LIGHT {
            return Err(WorldError::LightLevelOutOfRange { level });
        }
        let chunk_pos = pos.chunk_pos();
        let Some(col) = self.chunks.get_mut(&chunk_pos) else {
            return Err(WorldError::ChunkUnloaded(chunk_pos));
        };
        let rel_y = (pos.y - MIN_Y).cast_unsigned() as usize;
        let sy = rel_y >> 4;
        let ly = rel_y & 15;
        let lx = (pos.x.cast_unsigned() & 15) as usize;
        let lz = (pos.z.cast_unsigned() & 15) as usize;

        let prev = col.sections_mut()[sy].set_sky_light_unchecked(lx, ly, lz, level);
        if prev != level {
            let center = SectionPos::new(chunk_pos.x, section_idx_to_i32(sy), chunk_pos.z);
            self.mark_dirty_for_edit(center, lx, ly, lz);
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
        if level > MAX_LIGHT {
            return Err(WorldError::LightLevelOutOfRange { level });
        }
        let chunk_pos = pos.chunk_pos();
        let Some(col) = self.chunks.get_mut(&chunk_pos) else {
            return Err(WorldError::ChunkUnloaded(chunk_pos));
        };
        let rel_y = (pos.y - MIN_Y).cast_unsigned() as usize;
        let sy = rel_y >> 4;
        let ly = rel_y & 15;
        let lx = (pos.x.cast_unsigned() & 15) as usize;
        let lz = (pos.z.cast_unsigned() & 15) as usize;

        let prev = col.sections_mut()[sy].set_block_light_unchecked(lx, ly, lz, level);
        if prev != level {
            let center = SectionPos::new(chunk_pos.x, section_idx_to_i32(sy), chunk_pos.z);
            self.mark_dirty_for_edit(center, lx, ly, lz);
        }
        Ok(prev)
    }

    /// Fills an entire section with uniform sky light `level` (`0..=15`), releasing any heap
    /// nibble array and marking `pos` plus all loaded, in-bounds neighbor sections in its 3×3×3
    /// neighborhood dirty if any light value changed.
    ///
    /// # Errors
    /// Returns [`WorldError::SectionYOutOfBounds`], [`WorldError::LightLevelOutOfRange`], or
    /// [`WorldError::ChunkUnloaded`].
    pub fn fill_section_sky_light(&mut self, pos: SectionPos, level: u8) -> Result<(), WorldError> {
        if !pos.is_in_bounds() {
            return Err(WorldError::SectionYOutOfBounds { section_y: pos.y });
        }
        if level > MAX_LIGHT {
            return Err(WorldError::LightLevelOutOfRange { level });
        }
        let chunk_pos = pos.chunk_pos();
        let Some(col) = self.chunks.get_mut(&chunk_pos) else {
            return Err(WorldError::ChunkUnloaded(chunk_pos));
        };
        let sec = &mut col.sections_mut()[pos.y.cast_unsigned() as usize];
        let changed = !sec.is_sky_light_uniform_at(level);
        sec.fill_sky_light(level)?;
        if changed {
            self.mark_section_and_neighbors_dirty(pos);
        }
        Ok(())
    }

    /// Fills an entire section with uniform block light `level` (`0..=15`), releasing any heap
    /// nibble array and marking `pos` plus all loaded, in-bounds neighbor sections in its 3×3×3
    /// neighborhood dirty if any light value changed.
    ///
    /// # Errors
    /// Returns [`WorldError::SectionYOutOfBounds`], [`WorldError::LightLevelOutOfRange`], or
    /// [`WorldError::ChunkUnloaded`].
    pub fn fill_section_block_light(
        &mut self,
        pos: SectionPos,
        level: u8,
    ) -> Result<(), WorldError> {
        if !pos.is_in_bounds() {
            return Err(WorldError::SectionYOutOfBounds { section_y: pos.y });
        }
        if level > MAX_LIGHT {
            return Err(WorldError::LightLevelOutOfRange { level });
        }
        let chunk_pos = pos.chunk_pos();
        let Some(col) = self.chunks.get_mut(&chunk_pos) else {
            return Err(WorldError::ChunkUnloaded(chunk_pos));
        };
        let sec = &mut col.sections_mut()[pos.y.cast_unsigned() as usize];
        let changed = !sec.is_block_light_uniform_at(level);
        sec.fill_block_light(level)?;
        if changed {
            self.mark_section_and_neighbors_dirty(pos);
        }
        Ok(())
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
            for sy in 0..SECTION_COUNT_I32 {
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
    /// Resolves the 3×3 neighborhood of chunk columns once (9 `HashMap` lookups total) and copies
    /// block IDs, sky light, and block light into contiguous YZX buffers using sub-box row copies.
    ///
    /// # Errors
    /// Returns [`WorldError::SectionYOutOfBounds`] if `pos.y` is outside `0..16`, or
    /// [`WorldError::ChunkUnloaded`] if `pos.chunk_pos()` is not loaded.
    pub fn build_section_snapshot(&self, pos: SectionPos) -> Result<SectionSnapshot, WorldError> {
        if !pos.is_in_bounds() {
            return Err(WorldError::SectionYOutOfBounds { section_y: pos.y });
        }
        let center_chunk = pos.chunk_pos();
        let Some(center_col) = self.chunks.get(&center_chunk).map(Box::as_ref) else {
            return Err(WorldError::ChunkUnloaded(center_chunk));
        };

        // Resolve the 3x3 chunk neighborhood with 9 total lookups (center already resolved).
        let mut neighbors: [Option<&ChunkColumn>; 9] = [None; 9];
        neighbors[4] = Some(center_col);
        for off_z in -1..=1_i32 {
            let Some(nz) = pos.z.checked_add(off_z) else {
                continue;
            };
            let z_slot = (off_z + 1).cast_unsigned() as usize;
            for off_x in -1..=1_i32 {
                if off_x == 0 && off_z == 0 {
                    continue;
                }
                let Some(nx) = pos.x.checked_add(off_x) else {
                    continue;
                };
                let x_slot = (off_x + 1).cast_unsigned() as usize;
                neighbors[z_slot * 3 + x_slot] =
                    self.chunks.get(&ChunkPos::new(nx, nz)).map(Box::as_ref);
            }
        }

        let mut blocks = alloc_boxed_array::<u16, SNAPSHOT_VOLUME>(0);
        let mut sky_light = alloc_boxed_array::<u8, SNAPSHOT_VOLUME>(0);
        let mut block_light = alloc_boxed_array::<u8, SNAPSHOT_VOLUME>(0);

        for (y_off, dst_y, src_y, y_len) in SNAPSHOT_BANDS {
            let target_sy = pos.y + y_off;
            if !(0..SECTION_COUNT_I32).contains(&target_sy) {
                let sky_fill = if target_sy >= SECTION_COUNT_I32 {
                    ABOVE_WORLD_SKY_LIGHT
                } else {
                    BELOW_WORLD_SKY_LIGHT
                };
                if sky_fill != 0 {
                    for dy in 0..y_len {
                        let slice_start = (dst_y + dy) * SNAPSHOT_SIZE * SNAPSHOT_SIZE;
                        sky_light[slice_start..slice_start + SNAPSHOT_SIZE * SNAPSHOT_SIZE]
                            .fill(sky_fill);
                    }
                }
                continue;
            }
            let sy_idx = target_sy.cast_unsigned() as usize;

            for (z_band, (_z_off, dst_z, src_z, z_len)) in
                SNAPSHOT_BANDS.iter().copied().enumerate()
            {
                let row_chunk_base = z_band * 3;
                for (x_band, (_x_off, dst_x, src_x, x_len)) in
                    SNAPSHOT_BANDS.iter().copied().enumerate()
                {
                    let col_opt = neighbors[row_chunk_base + x_band];
                    if let Some(col) = col_opt {
                        let sec = &col.sections()[sy_idx];
                        copy_section_subbox(
                            sec,
                            &mut blocks,
                            &mut sky_light,
                            &mut block_light,
                            SubBox {
                                dst: [dst_x, dst_y, dst_z],
                                src: [src_x, src_y, src_z],
                                len: [x_len, y_len, z_len],
                            },
                        );
                    } else {
                        for dy in 0..y_len {
                            let y_base = (dst_y + dy) * SNAPSHOT_SIZE;
                            for dz in 0..z_len {
                                let row_start = (y_base + dst_z + dz) * SNAPSHOT_SIZE + dst_x;
                                sky_light[row_start..row_start + x_len].fill(UNLOADED_SKY_LIGHT);
                                if UNLOADED_BLOCK_LIGHT != 0 {
                                    block_light[row_start..row_start + x_len]
                                        .fill(UNLOADED_BLOCK_LIGHT);
                                }
                            }
                        }
                    }
                }
            }
        }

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
                    let mut acc = h;
                    for &b in raw_blocks {
                        acc ^= u64::from(b & 0x00FF);
                        acc = acc.wrapping_mul(FNV1A_PRIME);
                        acc ^= u64::from(b >> 8);
                        acc = acc.wrapping_mul(FNV1A_PRIME);
                    }
                    h = acc;
                } else {
                    // Exact algebraic equivalence to feeding 8,192 zero bytes into FNV-1a.
                    h = h.wrapping_mul(FNV1A_PRIME_POW_8192);
                }

                // Logical sky light: 2048 packed nibble bytes.
                if let Some(raw_sky) = sec.sky_light_raw() {
                    fnv1a_update(&mut h, raw_sky);
                } else {
                    fnv1a_update_uniform_nibbles(&mut h, sec.sky_light_uniform());
                }

                // Logical block light: 2048 packed nibble bytes.
                if let Some(raw_blk) = sec.block_light_raw() {
                    fnv1a_update(&mut h, raw_blk);
                } else {
                    fnv1a_update_uniform_nibbles(&mut h, sec.block_light_uniform());
                }
            }
        }

        self.block_entities.hash_into(&mut h);
        h
    }

    /// Returns an estimated total memory footprint of this [`World`] in bytes.
    ///
    /// Includes `size_of::<World>()`, `HashMap` entry table capacity for
    /// `(ChunkPos, Box<ChunkColumn>)`, heap-allocated [`ChunkColumn`] structs, heap bytes owned
    /// by all loaded sections, and an estimate for pending dirty-set entries.
    #[must_use]
    pub fn memory_bytes(&self) -> usize {
        let map_table_bytes =
            self.chunks.capacity() * (size_of::<ChunkPos>() + size_of::<Box<ChunkColumn>>() + 1);
        let column_box_bytes = self.chunks.len() * size_of::<ChunkColumn>();
        let section_heap_bytes: usize = self.chunks.values().map(|c| c.heap_bytes()).sum();
        let dirty_bytes = self.dirty_sections.len() * (size_of::<SectionPos>() + 16);
        size_of::<Self>() + map_table_bytes + column_box_bytes + section_heap_bytes + dirty_bytes
    }

    fn mark_dirty_for_edit(&mut self, center: SectionPos, lx: usize, ly: usize, lz: usize) {
        let x_offsets: [i32; 2] = if lx == 0 {
            [0, -1]
        } else if lx == SECTION_SIZE - 1 {
            [0, 1]
        } else {
            [0, 0]
        };
        let y_offsets: [i32; 2] = if ly == 0 {
            [0, -1]
        } else if ly == SECTION_SIZE - 1 {
            [0, 1]
        } else {
            [0, 0]
        };
        let z_offsets: [i32; 2] = if lz == 0 {
            [0, -1]
        } else if lz == SECTION_SIZE - 1 {
            [0, 1]
        } else {
            [0, 0]
        };

        let x_count = if x_offsets[1] == 0 { 1 } else { 2 };
        let y_count = if y_offsets[1] == 0 { 1 } else { 2 };
        let z_count = if z_offsets[1] == 0 { 1 } else { 2 };

        for &off_x in &x_offsets[..x_count] {
            let Some(tx) = center.x.checked_add(off_x) else {
                continue;
            };
            for &off_z in &z_offsets[..z_count] {
                let Some(tz) = center.z.checked_add(off_z) else {
                    continue;
                };
                if (off_x != 0 || off_z != 0) && !self.chunks.contains_key(&ChunkPos::new(tx, tz)) {
                    continue;
                }
                for &off_y in &y_offsets[..y_count] {
                    let target_sec = SectionPos::new(tx, center.y + off_y, tz);
                    if target_sec.is_in_bounds() {
                        self.dirty_sections.insert(target_sec);
                    }
                }
            }
        }
    }

    fn mark_section_and_neighbors_dirty(&mut self, center: SectionPos) {
        for off_x in -1..=1_i32 {
            let Some(tx) = center.x.checked_add(off_x) else {
                continue;
            };
            for off_z in -1..=1_i32 {
                let Some(tz) = center.z.checked_add(off_z) else {
                    continue;
                };
                if (off_x != 0 || off_z != 0) && !self.chunks.contains_key(&ChunkPos::new(tx, tz)) {
                    continue;
                }
                for off_y in -1..=1_i32 {
                    let target_sec = SectionPos::new(tx, center.y + off_y, tz);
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

#[derive(Copy, Clone)]
struct SubBox {
    dst: [usize; 3],
    src: [usize; 3],
    len: [usize; 3],
}

fn copy_section_subbox(
    sec: &ChunkSection,
    dst_blocks: &mut [u16; SNAPSHOT_VOLUME],
    dst_sky: &mut [u8; SNAPSHOT_VOLUME],
    dst_blk: &mut [u8; SNAPSHOT_VOLUME],
    region: SubBox,
) {
    let [x_len, y_len, z_len] = region.len;

    if let Some(raw_blocks) = sec.blocks_raw() {
        for dy in 0..y_len {
            let dst_y_base = (region.dst[1] + dy) * SNAPSHOT_SIZE;
            let src_y_base = (region.src[1] + dy) << 8;
            for dz in 0..z_len {
                let dst_row = (dst_y_base + region.dst[2] + dz) * SNAPSHOT_SIZE + region.dst[0];
                let src_row = src_y_base | ((region.src[2] + dz) << 4) | region.src[0];
                dst_blocks[dst_row..dst_row + x_len]
                    .copy_from_slice(&raw_blocks[src_row..src_row + x_len]);
            }
        }
    }

    copy_light_subbox(
        sec.sky_light_raw(),
        sec.sky_light_uniform(),
        dst_sky,
        region,
    );
    copy_light_subbox(
        sec.block_light_raw(),
        sec.block_light_uniform(),
        dst_blk,
        region,
    );
}

fn copy_light_subbox(
    raw: Option<&[u8; NIBBLE_ARRAY_LEN]>,
    uniform: u8,
    dst: &mut [u8; SNAPSHOT_VOLUME],
    region: SubBox,
) {
    let [x_len, y_len, z_len] = region.len;

    if let Some(nibbles) = raw {
        if x_len == SECTION_SIZE && region.src[0] == 0 {
            for dy in 0..y_len {
                let dst_y_base = (region.dst[1] + dy) * SNAPSHOT_SIZE;
                let src_y_base = (region.src[1] + dy) << 8;
                for dz in 0..z_len {
                    let dst_row = (dst_y_base + region.dst[2] + dz) * SNAPSHOT_SIZE + region.dst[0];
                    let src_byte_base = (src_y_base | ((region.src[2] + dz) << 4)) >> 1;
                    let out = &mut dst[dst_row..dst_row + SECTION_SIZE];
                    for pair in 0..(SECTION_SIZE / 2) {
                        let byte = nibbles[src_byte_base + pair];
                        out[pair * 2] = byte & 0x0F;
                        out[pair * 2 + 1] = (byte >> 4) & 0x0F;
                    }
                }
            }
        } else {
            for dy in 0..y_len {
                let dst_y_base = (region.dst[1] + dy) * SNAPSHOT_SIZE;
                let src_y_base = (region.src[1] + dy) << 8;
                for dz in 0..z_len {
                    let dst_row = (dst_y_base + region.dst[2] + dz) * SNAPSHOT_SIZE + region.dst[0];
                    let src_row = src_y_base | ((region.src[2] + dz) << 4) | region.src[0];
                    for dx in 0..x_len {
                        dst[dst_row + dx] = get_nibble(nibbles, src_row + dx);
                    }
                }
            }
        }
    } else if uniform != 0 {
        for dy in 0..y_len {
            let dst_y_base = (region.dst[1] + dy) * SNAPSHOT_SIZE;
            for dz in 0..z_len {
                let dst_row = (dst_y_base + region.dst[2] + dz) * SNAPSHOT_SIZE + region.dst[0];
                dst[dst_row..dst_row + x_len].fill(uniform);
            }
        }
    }
}

#[inline]
#[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
const fn section_idx_to_i32(sy: usize) -> i32 {
    debug_assert!(sy < SECTION_COUNT);
    sy as i32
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

#[inline]
fn fnv1a_update_uniform_nibbles(hash: &mut u64, uniform: u8) {
    if uniform == 0 {
        *hash = hash.wrapping_mul(FNV1A_PRIME_POW_2048);
        return;
    }
    let packed = u64::from((uniform << 4) | uniform);
    let mut h = *hash;
    for _ in 0..NIBBLE_ARRAY_LEN {
        h ^= packed;
        h = h.wrapping_mul(FNV1A_PRIME);
    }
    *hash = h;
}
