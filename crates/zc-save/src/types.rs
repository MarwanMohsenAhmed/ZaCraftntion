//! Public constants, plain save data structures, and typed error definitions for `zc-save`.

use std::fmt;
use zc_registry::BlockStateId;
use zc_world::{ChunkPos, World, SECTION_VOLUME};

/// 8-byte file magic header: ASCII `"ZCSAVE01"`.
pub const MAGIC: [u8; 8] = *b"ZCSAVE01";

/// Minimum supported save format version (v1 migrates cleanly to v2 on load).
pub const MIN_FORMAT_VERSION: u32 = 1;

/// Current pinned save format version (v2 adds block entities).
pub const FORMAT_VERSION: u32 = 2;

/// Number of player hotbar slots.
pub const HOTBAR_SLOTS: usize = 9;

/// Section tag for world and player metadata.
pub const SECTION_TAG_METADATA: u32 = 1;

/// Section tag for chunk block data.
pub const SECTION_TAG_CHUNKS: u32 = 2;

/// Section tag for command block entries.
pub const SECTION_TAG_COMMAND_BLOCKS: u32 = 3;

/// Section tag for entity plain-data entries.
pub const SECTION_TAG_ENTITIES: u32 = 4;

/// Section tag for block-entity payloads (save format v2, optional for v1 migration).
pub const SECTION_TAG_BLOCK_ENTITIES: u32 = 5;

/// Section tag for extended mob entity payloads (save format v2, optional).
pub const SECTION_TAG_ENTITY_EXTRAS: u32 = 6;

/// Maximum accepted total save file size in bytes (256 MiB).
pub const MAX_FILE_BYTES: usize = 256 * 1024 * 1024;

/// Maximum accepted single section payload size in bytes (256 MiB).
pub const MAX_SECTION_BYTES: u64 = 256 * 1024 * 1024;

/// Maximum total number of tagged sections (known + unknown) per file.
pub const MAX_SECTIONS: usize = 64;

/// Maximum number of chunks per save file.
pub const MAX_CHUNKS: usize = 65_536;

/// Maximum total number of non-empty 16x16x16 chunk sections across a save file.
///
/// Bounds decoded block storage to at most `32_768 * 8 KiB = 256 MiB`, preventing
/// small RLE-compressed save files from expanding into multi-gigabyte worlds.
pub const MAX_NON_EMPTY_SECTIONS: usize = 32_768;

/// Maximum number of palette entries in a single 16x16x16 section.
pub const MAX_PALETTE_SIZE: usize = SECTION_VOLUME;

/// Maximum number of RLE runs in a single 16x16x16 section.
pub const MAX_RLE_RUNS: usize = SECTION_VOLUME;

/// Maximum UTF-8 byte length of a block registry key or entity kind key.
pub const MAX_KEY_LEN: usize = 256;

/// Maximum number of command block entries per save file.
pub const MAX_COMMAND_BLOCKS: usize = 65_536;

/// Maximum UTF-8 byte length of a single command block string.
pub const MAX_COMMAND_LEN: usize = 4096;

/// Maximum number of entity entries per save file.
pub const MAX_ENTITIES: usize = 65_536;

/// Maximum number of block entities per save file.
pub const MAX_BLOCK_ENTITIES: usize = 65_536;

/// Plain-data player state stored inside [`SaveMetadata`].
///
/// `hotbar` is serialized on disk as 9 registry key strings, never raw session `u16` IDs.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayerSave {
    /// `feet`.
    pub feet: [f64; 3],
    /// `velocity`.
    pub velocity: [f64; 3],
    /// `yaw`.
    pub yaw: f64,
    /// `pitch`.
    pub pitch: f64,
    /// `fly`.
    pub fly: bool,
    /// `selected_slot`.
    pub selected_slot: u8,
    /// `hotbar`.
    pub hotbar: [BlockStateId; HOTBAR_SLOTS],
    /// `health`.
    pub health: f32,
}

/// Plain-data world and player metadata stored in the `METADATA` section.
#[derive(Clone, Debug, PartialEq)]
pub struct SaveMetadata {
    /// `seed`.
    pub seed: u64,
    /// `day_ticks`.
    pub day_ticks: u64,
    /// `game_tick`.
    pub game_tick: u64,
    /// `player`.
    pub player: PlayerSave,
}

/// Plain-data command block entry stored in the `COMMAND_BLOCKS` section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandBlockSave {
    /// `pos`.
    pub pos: [i32; 3],
    /// `command`.
    pub command: String,
}

/// Plain-data entity snapshot stored in the `ENTITIES` section for caller respawn.
#[derive(Clone, Debug, PartialEq)]
pub struct EntitySave {
    /// `kind_key`.
    pub kind_key: String,
    /// `feet`.
    pub feet: [f64; 3],
    /// `yaw`.
    pub yaw: f64,
    /// `health`.
    pub health: f32,
}

/// Extended per-mob save payload stored in `SECTION_TAG_ENTITY_EXTRAS` (save v2).
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Debug, PartialEq)]
pub struct EntityExtraSave {
    /// Namespaced mob key (e.g. `"zc:wolf"`, `"zc:villager"`).
    pub kind_key: String,
    /// World feet position.
    pub feet: [f64; 3],
    /// Facing yaw in radians.
    pub yaw: f64,
    /// Current health points.
    pub health: f32,
    /// Baby growth ticks (`< 0` = baby, `0` = adult).
    pub baby_ticks: i32,
    /// Optional custom name tag.
    pub custom_name: Option<String>,
    /// True if mob never naturally despawns.
    pub persistent: bool,
    /// True if tamed.
    pub tamed: bool,
    /// True if sitting.
    pub sitting: bool,
    /// True if saddled.
    pub saddled: bool,
    /// Villager profession index (`0..=12`).
    pub villager_profession: u8,
    /// Villager gossip reputation (`-100..=100`).
    pub villager_gossip: i32,
    /// Optional leash anchor world position.
    pub leashed_pos: Option<[f64; 3]>,
}

/// Complete result of loading a `ZCSAVE01` v2 save file via [`crate::load_world_v2`].
#[derive(Clone, Debug)]
pub struct LoadedSaveV2 {
    /// Loaded base save fields.
    pub base: LoadedSave,
    /// Extended mob records from `SECTION_TAG_ENTITY_EXTRAS` (empty if absent).
    pub entity_extras: Vec<EntityExtraSave>,
}

/// Complete result of loading a `ZCSAVE01` v1 save file via [`crate::load_world`].
#[derive(Clone, Debug)]
pub struct LoadedSave {
    /// `world`.
    pub world: World,
    /// `meta`.
    pub meta: SaveMetadata,
    /// `commands`.
    pub commands: Vec<CommandBlockSave>,
    /// `entities`.
    pub entities: Vec<EntitySave>,
}

/// Lightweight summary returned by [`crate::inspect_header`] without constructing a [`World`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveInfo {
    /// `format_version`.
    pub format_version: u32,
    /// `seed`.
    pub seed: u64,
    /// `day_ticks`.
    pub day_ticks: u64,
    /// `game_tick`.
    pub game_tick: u64,
    /// `chunk_count`.
    pub chunk_count: u32,
    /// `command_count`.
    pub command_count: u32,
    /// `entity_count`.
    pub entity_count: u32,
    /// `unknown_section_count`.
    pub unknown_section_count: usize,
}

/// Typed error returned by all `zc-save` encoding, decoding, and inspection entry points.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveError {
    /// `FileTooLarge` error.
    FileTooLarge {
        /// `size`.
        size: usize,
        /// `max`.
        max: usize,
    },
    /// `UnexpectedEof` error.
    UnexpectedEof {
        /// `needed`.
        needed: usize,
        /// `remaining`.
        remaining: usize,
    },
    /// `InvalidMagic` error.
    InvalidMagic {
        /// `found`.
        found: [u8; 8],
    },
    /// `UnsupportedVersion` error.
    UnsupportedVersion {
        /// `found`.
        found: u32,
        /// `expected`.
        expected: u32,
    },
    /// `TooManySections` error.
    TooManySections {
        /// `max`.
        max: usize,
    },
    /// `SectionTooLarge` error.
    SectionTooLarge {
        /// `tag`.
        tag: u32,
        /// `length`.
        length: u64,
        /// `max`.
        max: u64,
    },
    /// `SectionLengthOutOfBounds` error.
    SectionLengthOutOfBounds {
        /// `tag`.
        tag: u32,
        /// `length`.
        length: u64,
        /// `remaining`.
        remaining: usize,
    },
    /// `CrcMismatch` error.
    CrcMismatch {
        /// `tag`.
        tag: u32,
        /// `expected`.
        expected: u32,
        /// `actual`.
        actual: u32,
    },
    /// `DuplicateSection` error.
    DuplicateSection {
        /// `tag`.
        tag: u32,
    },
    /// `MissingSection` error.
    MissingSection {
        /// `tag`.
        tag: u32,
    },
    /// `TrailingData` error.
    TrailingData {
        /// `extra_bytes`.
        extra_bytes: usize,
    },
    /// `TrailingSectionData` error.
    TrailingSectionData {
        /// `tag`.
        tag: u32,
        /// `extra_bytes`.
        extra_bytes: usize,
    },
    /// `InvalidBool` error.
    InvalidBool {
        /// `field`.
        field: &'static str,
        /// `value`.
        value: u8,
    },
    /// `InvalidUtf8` error.
    InvalidUtf8 {
        /// `field`.
        field: &'static str,
    },
    /// `NonFiniteFloat` error.
    NonFiniteFloat {
        /// `field`.
        field: &'static str,
    },
    /// `NegativeHealth` error.
    NegativeHealth {
        /// `field`.
        field: &'static str,
    },
    /// `InvalidSelectedSlot` error.
    InvalidSelectedSlot {
        /// `slot`.
        slot: u8,
    },
    /// `StringTooLong` error.
    StringTooLong {
        /// `field`.
        field: &'static str,
        /// `len`.
        len: usize,
        /// `max`.
        max: usize,
    },
    /// `EmptyKey` error.
    EmptyKey {
        /// `field`.
        field: &'static str,
    },
    /// `InvalidKey` error.
    InvalidKey {
        /// `field`.
        field: &'static str,
        /// `key`.
        key: String,
    },
    /// `TooManyChunks` error.
    TooManyChunks {
        /// `count`.
        count: usize,
        /// `max`.
        max: usize,
    },
    /// `TooManyNonEmptySections` error.
    TooManyNonEmptySections {
        /// `count`.
        count: usize,
        /// `max`.
        max: usize,
    },
    /// `DuplicateChunk` error.
    DuplicateChunk {
        /// `pos`.
        pos: ChunkPos,
    },
    /// `EmptyPalette` error.
    EmptyPalette,
    /// `PaletteTooLarge` error.
    PaletteTooLarge {
        /// `len`.
        len: usize,
        /// `max`.
        max: usize,
    },
    /// `DuplicatePaletteEntry` error.
    DuplicatePaletteEntry {
        /// `key`.
        key: String,
    },
    /// `UnusedPaletteEntry` error.
    UnusedPaletteEntry {
        /// `index`.
        index: usize,
    },
    /// `UnknownBlockKey` error.
    UnknownBlockKey {
        /// `key`.
        key: String,
    },
    /// `UnknownBlockStateId` error.
    UnknownBlockStateId {
        /// `id`.
        id: BlockStateId,
    },
    /// `VarintOverflow` error.
    VarintOverflow,
    /// `NonCanonicalVarint` error.
    NonCanonicalVarint,
    /// `TooManyRleRuns` error.
    TooManyRleRuns {
        /// `count`.
        count: usize,
        /// `max`.
        max: usize,
    },
    /// `ZeroRleRunLength` error.
    ZeroRleRunLength,
    /// `NonMinimalRleRun` error.
    NonMinimalRleRun {
        /// `index`.
        index: u32,
    },
    /// `PaletteIndexOutOfBounds` error.
    PaletteIndexOutOfBounds {
        /// `index`.
        index: u32,
        /// `palette_len`.
        palette_len: usize,
    },
    /// `RleLengthMismatch` error.
    RleLengthMismatch {
        /// `expected`.
        expected: usize,
        /// `got`.
        got: usize,
    },
    /// `TooManyCommandBlocks` error.
    TooManyCommandBlocks {
        /// `count`.
        count: usize,
        /// `max`.
        max: usize,
    },
    /// `DuplicateCommandPos` error.
    DuplicateCommandPos {
        /// `pos`.
        pos: [i32; 3],
    },
    /// `TooManyEntities` error.
    TooManyEntities {
        /// `count`.
        count: usize,
        /// `max`.
        max: usize,
    },
}

impl fmt::Display for SaveError {
    #[allow(clippy::too_many_lines)]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FileTooLarge { size, max } => {
                write!(f, "save file size {size} bytes exceeds maximum {max} bytes")
            }
            Self::UnexpectedEof { needed, remaining } => {
                write!(
                    f,
                    "unexpected end of input: needed {needed} bytes, {remaining} remaining"
                )
            }
            Self::InvalidMagic { found } => {
                write!(f, "invalid save magic bytes: {found:?}")
            }
            Self::UnsupportedVersion { found, expected } => {
                write!(
                    f,
                    "unsupported save format version {found} (expected {expected})"
                )
            }
            Self::TooManySections { max } => {
                write!(f, "section count exceeds maximum {max}")
            }
            Self::SectionTooLarge { tag, length, max } => {
                write!(
                    f,
                    "section tag {tag} payload length {length} exceeds maximum {max}"
                )
            }
            Self::SectionLengthOutOfBounds {
                tag,
                length,
                remaining,
            } => {
                write!(
                    f,
                    "section tag {tag} payload length {length} (+ 4-byte CRC) exceeds {remaining} remaining bytes"
                )
            }
            Self::CrcMismatch {
                tag,
                expected,
                actual,
            } => {
                write!(
                    f,
                    "CRC32 mismatch in section tag {tag}: expected 0x{expected:08x}, computed 0x{actual:08x}"
                )
            }
            Self::DuplicateSection { tag } => {
                write!(f, "duplicate required section tag {tag}")
            }
            Self::MissingSection { tag } => {
                write!(f, "missing required section tag {tag}")
            }
            Self::TrailingData { extra_bytes } => {
                write!(f, "trailing garbage after sections: {extra_bytes} bytes")
            }
            Self::TrailingSectionData { tag, extra_bytes } => {
                write!(
                    f,
                    "trailing unconsumed data in section tag {tag}: {extra_bytes} bytes"
                )
            }
            Self::InvalidBool { field, value } => {
                write!(f, "invalid boolean byte 0x{value:02x} in field '{field}'")
            }
            Self::InvalidUtf8 { field } => {
                write!(f, "invalid UTF-8 sequence in field '{field}'")
            }
            Self::NonFiniteFloat { field } => {
                write!(f, "non-finite floating-point value in field '{field}'")
            }
            Self::NegativeHealth { field } => {
                write!(f, "negative health value in field '{field}'")
            }
            Self::InvalidSelectedSlot { slot } => {
                write!(
                    f,
                    "selected hotbar slot {slot} out of range (expected 0..{HOTBAR_SLOTS})"
                )
            }
            Self::StringTooLong { field, len, max } => {
                write!(
                    f,
                    "string in field '{field}' has length {len} exceeding maximum {max}"
                )
            }
            Self::EmptyKey { field } => {
                write!(f, "empty key string in field '{field}'")
            }
            Self::InvalidKey { field, key } => {
                write!(
                    f,
                    "invalid namespaced key '{key}' in field '{field}' (expected <namespace>:<name>)"
                )
            }
            Self::TooManyChunks { count, max } => {
                write!(f, "chunk count {count} exceeds maximum {max}")
            }
            Self::TooManyNonEmptySections { count, max } => {
                write!(
                    f,
                    "non-empty chunk section count {count} exceeds maximum {max}"
                )
            }
            Self::DuplicateChunk { pos } => {
                write!(f, "duplicate chunk at position {pos}")
            }
            Self::EmptyPalette => write!(f, "non-empty chunk section has an empty palette"),
            Self::PaletteTooLarge { len, max } => {
                write!(f, "section palette length {len} exceeds maximum {max}")
            }
            Self::DuplicatePaletteEntry { key } => {
                write!(f, "duplicate block registry key '{key}' in section palette")
            }
            Self::UnusedPaletteEntry { index } => {
                write!(f, "unused section palette entry at index {index}")
            }
            Self::UnknownBlockKey { key } => {
                write!(f, "unknown block registry key '{key}'")
            }
            Self::UnknownBlockStateId { id } => {
                write!(f, "block state id {id} is not registered in the registry")
            }
            Self::VarintOverflow => write!(f, "unsigned LEB128 varint overflows u32"),
            Self::NonCanonicalVarint => {
                write!(f, "non-canonical overlong unsigned LEB128 varint")
            }
            Self::TooManyRleRuns { count, max } => {
                write!(f, "section RLE run count {count} exceeds maximum {max}")
            }
            Self::ZeroRleRunLength => write!(f, "RLE run length must be at least 1"),
            Self::NonMinimalRleRun { index } => {
                write!(
                    f,
                    "non-minimal adjacent RLE runs with identical palette index {index}"
                )
            }
            Self::PaletteIndexOutOfBounds { index, palette_len } => {
                write!(
                    f,
                    "RLE palette index {index} out of bounds for palette length {palette_len}"
                )
            }
            Self::RleLengthMismatch { expected, got } => {
                write!(
                    f,
                    "section RLE decoded cell count mismatch: expected {expected}, got {got}"
                )
            }
            Self::TooManyCommandBlocks { count, max } => {
                write!(f, "command block count {count} exceeds maximum {max}")
            }
            Self::DuplicateCommandPos { pos } => {
                write!(
                    f,
                    "duplicate command block at position ({}, {}, {})",
                    pos[0], pos[1], pos[2]
                )
            }
            Self::TooManyEntities { count, max } => {
                write!(f, "entity count {count} exceeds maximum {max}")
            }
        }
    }
}

impl std::error::Error for SaveError {}
