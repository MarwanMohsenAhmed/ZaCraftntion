//! Vertex binary layout and lighting/flag encoding contracts for `zc-render` (R4).

use std::mem::{align_of, offset_of, size_of};

/// Scale factor mapping discrete `0..=15` light levels to `0..=255` (`15 * 17 == 255`).
pub const LIGHT_SCALE: u8 = 17;

/// Maximum encoded smooth light value (`15 * 17 = 255`).
pub const MAX_LIGHT_U8: u8 = 255;

/// Bitmask for the tint channel stored in the low 4 bits of [`Vertex::flags`].
pub const TINT_MASK: u8 = 0x0F;

/// Bit flag in [`Vertex::flags`] indicating an emissive block (`def.emission > 0`)
/// as an optional bloom hint for `zc-render`.
pub const FLAG_EMISSIVE: u8 = 1 << 4;

/// Tint channel identifier packed into the low 4 bits of [`Vertex::flags`].
///
/// Biome-specific tint palettes are owned by later stages; R3 only tags which
/// faces are tint-eligible so `zc-render` can apply default or biome colours.
#[repr(u8)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum TintChannel {
    /// No colour tint multiplier (white `[1, 1, 1]`).
    #[default]
    None = 0,
    /// Grass top tint channel (`zc:grass_block` `+Y` face).
    Grass = 1,
    /// Foliage tint channel (`zc:oak_leaves`).
    Foliage = 2,
    /// Water tint channel (`zc:water`).
    Water = 3,
    /// Fixed spruce leaves tint #619961.
    SpruceLeaves = 4,
    /// Fixed birch leaves tint #80A755.
    BirchLeaves = 5,
}

impl TintChannel {
    /// Converts the tint channel into its 4-bit `u8` representation.
    #[must_use]
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    /// Decodes a [`TintChannel`] from the low 4 bits of [`Vertex::flags`].
    #[must_use]
    pub const fn from_flags(flags: u8) -> Self {
        match flags & TINT_MASK {
            1 => Self::Grass,
            2 => Self::Foliage,
            3 => Self::Water,
            4 => Self::SpruceLeaves,
            5 => Self::BirchLeaves,
            _ => Self::None,
        }
    }
}

/// Packs a [`TintChannel`] and emissive hint into [`Vertex::flags`].
#[must_use]
pub const fn pack_flags(tint: TintChannel, emissive: bool) -> u8 {
    let mut f = tint.as_u8() & TINT_MASK;
    if emissive {
        f |= FLAG_EMISSIVE;
    }
    f
}

/// Converts a discrete `0..=15` light level to its exact `0..=255` vertex encoding.
#[must_use]
pub const fn light_to_u8(level: u8) -> u8 {
    if level >= 15 {
        MAX_LIGHT_U8
    } else {
        level * LIGHT_SCALE
    }
}

/// Computes integer round-half-up smooth light (`0..=255`) from a sum of `count` (`1..=4`)
/// discrete `0..=15` light samples.
#[must_use]
pub const fn smooth_light_u8(sum: u16, count: u8) -> u8 {
    if count == 0 {
        return 0;
    }
    let scaled = (sum as u32) * (LIGHT_SCALE as u32);
    let c = count as u32;
    let rounded = (scaled + c / 2) / c;
    if rounded > 255 {
        255
    } else {
        #[allow(clippy::cast_possible_truncation)] // guarded by `rounded > 255` above
        {
            rounded as u8
        }
    }
}

/// Interleaved 28-byte vertex consumed by `zc-render` (R4).
///
/// Layout is `#[repr(C)]`, 4-byte aligned, with zero implicit compiler padding:
/// - `0..12`  `position: [f32; 3]` (`Float32x3`) — section-local `[0.0, 16.0]`.
/// - `12..20` `uv: [f32; 2]` (`Float32x2`) — tile-local `[0.0, 1.0]`, `v = 0` top.
/// - `20..22` `tile_id: u16` — atlas tile index (`0..40` builtin).
/// - `22..23` `face_dir: u8` — `0..=5` matching `zc_world::Direction::index()`.
/// - `23..24` `flags: u8` — low 4 bits [`TintChannel`], bit 4 [`FLAG_EMISSIVE`].
/// - `24..25` `ao: u8` — ambient occlusion `0..=3` (`3` = unoccluded).
/// - `25..26` `sky_light: u8` — smooth sky light `0..=255` (`level * 17`).
/// - `26..27` `block_light: u8` — smooth block light `0..=255` (`level * 17`).
/// - `27..28` `_pad: u8` — explicit zero padding.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Vertex {
    /// Section-local position in `[0.0, 16.0]` on each axis.
    pub position: [f32; 3],
    /// Tile-local UV coordinates in `[0.0, 1.0]` (`v = 0` at top of face).
    pub uv: [f32; 2],
    /// Texture tile identifier (resolved to atlas coordinates by `zc-render`).
    pub tile_id: u16,
    /// Face normal direction index `0..=5` (`Up, Down, South, North, East, West`).
    pub face_dir: u8,
    /// Packed tint channel (bits `0..4`) and emissive flag (bit `4`).
    pub flags: u8,
    /// Per-vertex ambient occlusion level `0..=3` (`3` brightest, `0` darkest).
    pub ao: u8,
    /// Per-vertex smooth sky light `0..=255` (`15 * 17 = 255` for full sky).
    pub sky_light: u8,
    /// Per-vertex smooth block light `0..=255` (`15 * 17 = 255` for max block light).
    pub block_light: u8,
    /// Explicit zero padding byte for 4-byte alignment.
    #[allow(clippy::pub_underscore_fields)] // padding is part of the documented byte layout
    pub _pad: u8,
}

impl Vertex {
    /// Exact byte stride of [`Vertex`] (`28` bytes).
    pub const STRIDE: usize = 28;

    /// Returns the decoded [`TintChannel`] from [`Self::flags`].
    #[must_use]
    pub const fn tint_channel(self) -> TintChannel {
        TintChannel::from_flags(self.flags)
    }

    /// Returns `true` if the emissive hint bit is set in [`Self::flags`].
    #[must_use]
    pub const fn is_emissive(self) -> bool {
        (self.flags & FLAG_EMISSIVE) != 0
    }

    /// Serializes this vertex into its canonical 28-byte little-endian representation.
    #[must_use]
    pub fn to_le_bytes(self) -> [u8; Self::STRIDE] {
        let mut out = [0u8; Self::STRIDE];
        out[0..4].copy_from_slice(&self.position[0].to_le_bytes());
        out[4..8].copy_from_slice(&self.position[1].to_le_bytes());
        out[8..12].copy_from_slice(&self.position[2].to_le_bytes());
        out[12..16].copy_from_slice(&self.uv[0].to_le_bytes());
        out[16..20].copy_from_slice(&self.uv[1].to_le_bytes());
        out[20..22].copy_from_slice(&self.tile_id.to_le_bytes());
        out[22] = self.face_dir;
        out[23] = self.flags;
        out[24] = self.ao;
        out[25] = self.sky_light;
        out[26] = self.block_light;
        out[27] = 0; // _pad is documented always-zero padding
        out
    }
}

// Compile-time layout assertions enforcing the R4 binary contract.
const _: () = assert!(size_of::<Vertex>() == Vertex::STRIDE);
const _: () = assert!(align_of::<Vertex>() == 4);
const _: () = assert!(offset_of!(Vertex, position) == 0);
const _: () = assert!(offset_of!(Vertex, uv) == 12);
const _: () = assert!(offset_of!(Vertex, tile_id) == 20);
const _: () = assert!(offset_of!(Vertex, face_dir) == 22);
const _: () = assert!(offset_of!(Vertex, flags) == 23);
const _: () = assert!(offset_of!(Vertex, ao) == 24);
const _: () = assert!(offset_of!(Vertex, sky_light) == 25);
const _: () = assert!(offset_of!(Vertex, block_light) == 26);
const _: () = assert!(offset_of!(Vertex, _pad) == 27);
