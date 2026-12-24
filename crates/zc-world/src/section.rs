//! 16×16×16 chunk section storage with lazy block and nibble-packed light arrays.

use std::mem::size_of;

use zc_registry::BlockStateId;

use crate::{section_index, WorldError, MAX_LIGHT, NIBBLE_ARRAY_LEN, SECTION_SIZE, SECTION_VOLUME};

/// A 16×16×16 voxel section storing blocks, sky light, and block light.
///
/// # Memory behaviour
/// - `blocks` is lazily allocated on the first non-air write and automatically collapsed back to
///   `None` when `non_air_count` returns to `0`.
/// - `sky_light` and `block_light` are stored as 4-bit nibbles (`[u8; 2048]`) paired with a
///   uniform default value (`0..=15`). When a layer is uniform (freshly created or filled via
///   [`ChunkSection::fill_sky_light`] / [`ChunkSection::fill_block_light`]), no heap array is
///   allocated.
/// - Nibble packing: for `idx = section_index(x, y, z)`, even `idx` uses the low nibble
///   (`byte & 0x0F`) and odd `idx` uses the high nibble (`(byte >> 4) & 0x0F`) of
///   `bytes[idx >> 1]`.
///
/// # Logical equality
/// `PartialEq` compares logical block and light contents across all 4,096 cells, independent of
/// whether a uniform light layer is collapsed (`None`) or heap-allocated (`Some`).
#[derive(Clone, Debug)]
pub struct ChunkSection {
    blocks: Option<Box<[u16; SECTION_VOLUME]>>,
    non_air_count: u16,
    sky_light: Option<Box<[u8; NIBBLE_ARRAY_LEN]>>,
    sky_light_uniform: u8,
    block_light: Option<Box<[u8; NIBBLE_ARRAY_LEN]>>,
    block_light_uniform: u8,
}

impl PartialEq for ChunkSection {
    fn eq(&self, other: &Self) -> bool {
        if self.non_air_count != other.non_air_count {
            return false;
        }
        if self.non_air_count != 0 && self.blocks != other.blocks {
            return false;
        }
        nibble_layer_eq(
            self.sky_light.as_deref(),
            self.sky_light_uniform,
            other.sky_light.as_deref(),
            other.sky_light_uniform,
        ) && nibble_layer_eq(
            self.block_light.as_deref(),
            self.block_light_uniform,
            other.block_light.as_deref(),
            other.block_light_uniform,
        )
    }
}

impl Eq for ChunkSection {}

impl ChunkSection {
    /// Creates an empty (all-air) section with uniform sky light `0` and uniform block light `0`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            blocks: None,
            non_air_count: 0,
            sky_light: None,
            sky_light_uniform: 0,
            block_light: None,
            block_light_uniform: 0,
        }
    }

    /// Returns `true` if all 4,096 blocks in this section are [`BlockStateId::AIR`].
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.non_air_count == 0
    }

    /// Returns the number of non-air blocks in this section (`0..=4096`).
    #[must_use]
    pub const fn non_air_count(&self) -> u16 {
        self.non_air_count
    }

    /// Returns `true` if the block array is currently heap-allocated.
    #[must_use]
    pub const fn has_block_storage(&self) -> bool {
        self.blocks.is_some()
    }

    /// Returns `true` if the sky-light nibble array is currently heap-allocated.
    #[must_use]
    pub const fn has_sky_light_storage(&self) -> bool {
        self.sky_light.is_some()
    }

    /// Returns `true` if the block-light nibble array is currently heap-allocated.
    #[must_use]
    pub const fn has_block_light_storage(&self) -> bool {
        self.block_light.is_some()
    }

    /// Returns the uniform sky-light value used when [`Self::has_sky_light_storage`] is `false`.
    #[must_use]
    pub const fn sky_light_uniform(&self) -> u8 {
        self.sky_light_uniform
    }

    /// Returns the uniform block-light value used when [`Self::has_block_light_storage`] is `false`.
    #[must_use]
    pub const fn block_light_uniform(&self) -> u8 {
        self.block_light_uniform
    }

    /// Reads the [`BlockStateId`] at section-local `(x, y, z)`.
    ///
    /// # Panics
    /// Panics if any coordinate is `>= 16`.
    #[must_use]
    pub fn get_block(&self, x: usize, y: usize, z: usize) -> BlockStateId {
        let idx = section_index(x, y, z);
        match &self.blocks {
            Some(buf) => BlockStateId::new(buf[idx]),
            None => BlockStateId::AIR,
        }
    }

    /// Writes `id` at section-local `(x, y, z)`, returning the previous [`BlockStateId`].
    ///
    /// Allocates block storage lazily on the first non-air write and collapses storage back to
    /// `None` when the last non-air block is replaced by air.
    ///
    /// # Panics
    /// Panics if any coordinate is `>= 16`.
    pub fn set_block(&mut self, x: usize, y: usize, z: usize, id: BlockStateId) -> BlockStateId {
        let idx = section_index(x, y, z);
        if id.is_air() {
            let Some(buf) = self.blocks.as_mut() else {
                return BlockStateId::AIR;
            };
            let prev = BlockStateId::new(buf[idx]);
            if !prev.is_air() {
                buf[idx] = 0;
                self.non_air_count -= 1;
                if self.non_air_count == 0 {
                    self.blocks = None;
                }
            }
            return prev;
        }

        let buf = self
            .blocks
            .get_or_insert_with(|| alloc_boxed_array::<u16, SECTION_VOLUME>(0));
        let prev = BlockStateId::new(buf[idx]);
        if prev.is_air() {
            self.non_air_count += 1;
        }
        buf[idx] = id.get();
        prev
    }

    /// Reads the sky-light level (`0..=15`) at section-local `(x, y, z)`.
    ///
    /// # Panics
    /// Panics if any coordinate is `>= 16`.
    #[must_use]
    pub fn get_sky_light(&self, x: usize, y: usize, z: usize) -> u8 {
        let idx = section_index(x, y, z);
        match &self.sky_light {
            Some(buf) => get_nibble(buf, idx),
            None => self.sky_light_uniform,
        }
    }

    /// Sets the sky-light level (`0..=15`) at section-local `(x, y, z)`, returning the previous value.
    ///
    /// # Errors
    /// Returns [`WorldError::LocalCoordOutOfBounds`] if any coordinate is `>= 16`, or
    /// [`WorldError::LightLevelOutOfRange`] if `level > 15`.
    pub fn set_sky_light(
        &mut self,
        x: usize,
        y: usize,
        z: usize,
        level: u8,
    ) -> Result<u8, WorldError> {
        validate_local_and_light(x, y, z, level)?;
        Ok(set_nibble_layer(
            &mut self.sky_light,
            self.sky_light_uniform,
            section_index(x, y, z),
            level,
        ))
    }

    /// Fills the entire section with a uniform sky-light level (`0..=15`) and releases any
    /// heap-allocated sky-light nibble array.
    ///
    /// # Errors
    /// Returns [`WorldError::LightLevelOutOfRange`] if `level > 15`.
    pub fn fill_sky_light(&mut self, level: u8) -> Result<(), WorldError> {
        if level > MAX_LIGHT {
            return Err(WorldError::LightLevelOutOfRange { level });
        }
        self.sky_light = None;
        self.sky_light_uniform = level;
        Ok(())
    }

    /// Reads the block-light level (`0..=15`) at section-local `(x, y, z)`.
    ///
    /// # Panics
    /// Panics if any coordinate is `>= 16`.
    #[must_use]
    pub fn get_block_light(&self, x: usize, y: usize, z: usize) -> u8 {
        let idx = section_index(x, y, z);
        match &self.block_light {
            Some(buf) => get_nibble(buf, idx),
            None => self.block_light_uniform,
        }
    }

    /// Sets the block-light level (`0..=15`) at section-local `(x, y, z)`, returning the previous value.
    ///
    /// # Errors
    /// Returns [`WorldError::LocalCoordOutOfBounds`] if any coordinate is `>= 16`, or
    /// [`WorldError::LightLevelOutOfRange`] if `level > 15`.
    pub fn set_block_light(
        &mut self,
        x: usize,
        y: usize,
        z: usize,
        level: u8,
    ) -> Result<u8, WorldError> {
        validate_local_and_light(x, y, z, level)?;
        Ok(set_nibble_layer(
            &mut self.block_light,
            self.block_light_uniform,
            section_index(x, y, z),
            level,
        ))
    }

    /// Fills the entire section with a uniform block-light level (`0..=15`) and releases any
    /// heap-allocated block-light nibble array.
    ///
    /// # Errors
    /// Returns [`WorldError::LightLevelOutOfRange`] if `level > 15`.
    pub fn fill_block_light(&mut self, level: u8) -> Result<(), WorldError> {
        if level > MAX_LIGHT {
            return Err(WorldError::LightLevelOutOfRange { level });
        }
        self.block_light = None;
        self.block_light_uniform = level;
        Ok(())
    }

    /// Returns the heap bytes currently owned by this section (excluding `size_of::<Self>()`).
    #[must_use]
    pub const fn heap_bytes(&self) -> usize {
        let block_storage_bytes = if self.blocks.is_some() {
            SECTION_VOLUME * size_of::<u16>()
        } else {
            0
        };
        let sky_light_bytes = if self.sky_light.is_some() {
            NIBBLE_ARRAY_LEN
        } else {
            0
        };
        let block_light_bytes = if self.block_light.is_some() {
            NIBBLE_ARRAY_LEN
        } else {
            0
        };
        block_storage_bytes + sky_light_bytes + block_light_bytes
    }

    /// Returns the estimated total memory footprint of this section in bytes
    /// (`size_of::<ChunkSection>() + heap_bytes()`).
    #[must_use]
    pub const fn memory_bytes(&self) -> usize {
        size_of::<Self>() + self.heap_bytes()
    }

    /// Raw block slice accessor for internal hashing, heightmap recompute, and snapshot building.
    pub(crate) fn blocks_raw(&self) -> Option<&[u16; SECTION_VOLUME]> {
        self.blocks.as_deref()
    }

    /// Raw sky-light nibble slice accessor for internal hashing and snapshot construction.
    pub(crate) fn sky_light_raw(&self) -> Option<&[u8; NIBBLE_ARRAY_LEN]> {
        self.sky_light.as_deref()
    }

    /// Raw block-light nibble slice accessor for internal hashing and snapshot construction.
    pub(crate) fn block_light_raw(&self) -> Option<&[u8; NIBBLE_ARRAY_LEN]> {
        self.block_light.as_deref()
    }

    /// Returns `true` if every cell in this section's sky-light layer already equals `level`.
    pub(crate) fn is_sky_light_uniform_at(&self, level: u8) -> bool {
        nibble_layer_is_uniform(self.sky_light.as_deref(), self.sky_light_uniform, level)
    }

    /// Returns `true` if every cell in this section's block-light layer already equals `level`.
    pub(crate) fn is_block_light_uniform_at(&self, level: u8) -> bool {
        nibble_layer_is_uniform(self.block_light.as_deref(), self.block_light_uniform, level)
    }

    /// Internal unchecked sky-light write for pre-validated `(x, y, z, level)`.
    pub(crate) fn set_sky_light_unchecked(
        &mut self,
        x: usize,
        y: usize,
        z: usize,
        level: u8,
    ) -> u8 {
        set_nibble_layer(
            &mut self.sky_light,
            self.sky_light_uniform,
            section_index(x, y, z),
            level,
        )
    }

    /// Internal unchecked block-light write for pre-validated `(x, y, z, level)`.
    pub(crate) fn set_block_light_unchecked(
        &mut self,
        x: usize,
        y: usize,
        z: usize,
        level: u8,
    ) -> u8 {
        set_nibble_layer(
            &mut self.block_light,
            self.block_light_uniform,
            section_index(x, y, z),
            level,
        )
    }
}

impl Default for ChunkSection {
    fn default() -> Self {
        Self::new()
    }
}

/// Heap-allocates a fixed-size boxed array filled with `val` without staging `[T; N]` on the stack.
pub(crate) fn alloc_boxed_array<T: Copy, const N: usize>(val: T) -> Box<[T; N]> {
    vec![val; N]
        .into_boxed_slice()
        .try_into()
        .unwrap_or_else(|_| unreachable!("vec length matches N"))
}

fn nibble_layer_is_uniform(buf: Option<&[u8; NIBBLE_ARRAY_LEN]>, uniform: u8, target: u8) -> bool {
    match buf {
        None => uniform == target,
        Some(bytes) => {
            let packed = (target << 4) | target;
            bytes.iter().all(|&b| b == packed)
        }
    }
}

fn nibble_layer_eq(
    a_buf: Option<&[u8; NIBBLE_ARRAY_LEN]>,
    a_uniform: u8,
    b_buf: Option<&[u8; NIBBLE_ARRAY_LEN]>,
    b_uniform: u8,
) -> bool {
    match (a_buf, b_buf) {
        (None, None) => a_uniform == b_uniform,
        (Some(a), Some(b)) => a == b,
        (Some(bytes), None) => nibble_layer_is_uniform(Some(bytes), a_uniform, b_uniform),
        (None, Some(bytes)) => nibble_layer_is_uniform(Some(bytes), b_uniform, a_uniform),
    }
}

#[inline]
const fn validate_local_and_light(
    x: usize,
    y: usize,
    z: usize,
    level: u8,
) -> Result<(), WorldError> {
    if x >= SECTION_SIZE || y >= SECTION_SIZE || z >= SECTION_SIZE {
        return Err(WorldError::LocalCoordOutOfBounds { x, y, z });
    }
    if level > MAX_LIGHT {
        return Err(WorldError::LightLevelOutOfRange { level });
    }
    Ok(())
}

#[inline]
pub(crate) const fn get_nibble(buf: &[u8; NIBBLE_ARRAY_LEN], idx: usize) -> u8 {
    let byte = buf[idx >> 1];
    if (idx & 1) == 0 {
        byte & 0x0F
    } else {
        (byte >> 4) & 0x0F
    }
}

#[inline]
fn set_nibble(buf: &mut [u8; NIBBLE_ARRAY_LEN], idx: usize, level: u8) -> u8 {
    let byte_idx = idx >> 1;
    let byte = buf[byte_idx];
    if (idx & 1) == 0 {
        let prev = byte & 0x0F;
        buf[byte_idx] = (byte & 0xF0) | (level & 0x0F);
        prev
    } else {
        let prev = (byte >> 4) & 0x0F;
        buf[byte_idx] = (byte & 0x0F) | ((level & 0x0F) << 4);
        prev
    }
}

fn set_nibble_layer(
    layer: &mut Option<Box<[u8; NIBBLE_ARRAY_LEN]>>,
    uniform: u8,
    idx: usize,
    level: u8,
) -> u8 {
    if let Some(buf) = layer.as_mut() {
        return set_nibble(buf, idx, level);
    }
    if level == uniform {
        return uniform;
    }
    let packed = (uniform << 4) | uniform;
    let mut boxed = alloc_boxed_array::<u8, NIBBLE_ARRAY_LEN>(packed);
    let prev = set_nibble(&mut boxed, idx, level);
    *layer = Some(boxed);
    prev
}
