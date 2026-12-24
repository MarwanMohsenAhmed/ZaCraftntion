use std::fmt;
use zc_save::SaveError;
use zc_world::{BlockPos, WorldError};

/// Typed error for all `zc-replay` recording, encoding, decoding, seek, and math validation paths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplayError {
    // --- Framing & hostile-input limits ---
    /// `FileTooLarge` variant.
    FileTooLarge {
        /// `size`.
        size: usize,
        /// `max`.
        max: usize,
    },
    /// `UnexpectedEof` variant.
    UnexpectedEof {
        /// `needed`.
        needed: usize,
        /// `remaining`.
        remaining: usize,
    },
    /// `InvalidMagic` variant.
    InvalidMagic {
        /// `found`.
        found: [u8; 8],
    },
    /// `UnsupportedVersion` variant.
    UnsupportedVersion {
        /// `found`.
        found: u32,
        /// `expected`.
        expected: u32,
    },
    /// `TooManySections` variant.
    TooManySections {
        /// `max`.
        max: usize,
    },
    /// `SectionTooLarge` variant.
    SectionTooLarge {
        /// `tag`.
        tag: u32,
        /// `length`.
        length: u64,
        /// `max`.
        max: u64,
    },
    /// `SectionLengthOutOfBounds` variant.
    SectionLengthOutOfBounds {
        /// `tag`.
        tag: u32,
        /// `length`.
        length: u64,
        /// `remaining`.
        remaining: usize,
    },
    /// `CrcMismatch` variant.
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

    // --- Primitive / varint / key validation ---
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
    /// `NegativeValue` error.
    NegativeValue {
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
    /// `VarintOverflow` error.
    VarintOverflow,
    /// `NonCanonicalVarint` error.
    NonCanonicalVarint,

    // --- Recorder & stream invariants ---
    /// `InvalidCheckpointInterval` error.
    InvalidCheckpointInterval,
    /// `MissingTickZeroCheckpoint` error.
    MissingTickZeroCheckpoint,
    /// `EmptyCheckpointPayload` error.
    EmptyCheckpointPayload {
        /// `tick`.
        tick: u64,
    },
    /// `NonMonotonicCheckpointTick` error.
    NonMonotonicCheckpointTick {
        /// `previous`.
        previous: u64,
        /// `got`.
        got: u64,
    },
    /// `NonMonotonicFrameTick` error.
    NonMonotonicFrameTick {
        /// `previous`.
        previous: u64,
        /// `got`.
        got: u64,
    },
    /// `EntitiesNotSorted` error.
    EntitiesNotSorted {
        /// `previous_id`.
        previous_id: u64,
        /// `got_id`.
        got_id: u64,
    },
    /// `DurationMismatch` error.
    DurationMismatch {
        /// `header`.
        header: u64,
        /// `computed`.
        computed: u64,
    },
    /// `TickOutOfRange` error.
    TickOutOfRange {
        /// `tick`.
        tick: u64,
        /// `duration_ticks`.
        duration_ticks: u64,
    },

    // --- Collection caps & palettes ---
    /// `TooManyCheckpoints` error.
    TooManyCheckpoints {
        /// `count`.
        count: usize,
        /// `max`.
        max: usize,
    },
    /// `TooManyFrames` error.
    TooManyFrames {
        /// `count`.
        count: usize,
        /// `max`.
        max: usize,
    },
    /// `TooManyEntitiesInFrame` error.
    TooManyEntitiesInFrame {
        /// `count`.
        count: usize,
        /// `max`.
        max: usize,
    },
    /// `TooManyEditsInFrame` error.
    TooManyEditsInFrame {
        /// `count`.
        count: usize,
        /// `max`.
        max: usize,
    },
    /// `TooManyPaletteEntries` error.
    TooManyPaletteEntries {
        /// `field`.
        field: &'static str,
        /// `count`.
        count: usize,
        /// `max`.
        max: usize,
    },
    /// `DuplicatePaletteEntry` error.
    DuplicatePaletteEntry {
        /// `field`.
        field: &'static str,
        /// `key`.
        key: String,
    },
    /// `UnusedPaletteEntry` error.
    UnusedPaletteEntry {
        /// `field`.
        field: &'static str,
        /// `index`.
        index: usize,
    },
    /// `PaletteIndexOutOfBounds` error.
    PaletteIndexOutOfBounds {
        /// `field`.
        field: &'static str,
        /// `index`.
        index: u32,
        /// `palette_len`.
        palette_len: usize,
    },
    /// `UnknownBlockKey` error.
    UnknownBlockKey {
        /// `key`.
        key: String,
    },

    // --- Camera track & time remap ---
    /// `TooManyCameraKeyframes` error.
    TooManyCameraKeyframes {
        /// `count`.
        count: usize,
        /// `max`.
        max: usize,
    },
    /// `NonMonotonicCameraTick` error.
    NonMonotonicCameraTick {
        /// `previous`.
        previous: u64,
        /// `got`.
        got: u64,
    },
    /// `TooManyTimeRemapPoints` error.
    TooManyTimeRemapPoints {
        /// `count`.
        count: usize,
        /// `max`.
        max: usize,
    },
    /// `NonMonotonicTimeRemap` error.
    NonMonotonicTimeRemap {
        /// `index`.
        index: usize,
    },

    // --- Downstream errors ---
    /// `CheckpointSaveError` error.
    CheckpointSaveError {
        /// `tick`.
        tick: u64,
        /// `source`.
        source: SaveError,
    },
    /// `WorldEditError` error.
    WorldEditError {
        /// `tick`.
        tick: u64,
        /// `pos`.
        pos: BlockPos,
        /// `source`.
        source: WorldError,
    },
}

impl fmt::Display for ReplayError {
    #[allow(clippy::too_many_lines)]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FileTooLarge { size, max } => {
                write!(f, "replay file too large: {size} bytes (max {max})")
            }
            Self::UnexpectedEof { needed, remaining } => {
                write!(
                    f,
                    "unexpected EOF: needed {needed} bytes, {remaining} remaining"
                )
            }
            Self::InvalidMagic { found } => write!(f, "invalid replay magic: {found:02X?}"),
            Self::UnsupportedVersion { found, expected } => {
                write!(
                    f,
                    "unsupported replay version: {found} (expected {expected})"
                )
            }
            Self::TooManySections { max } => write!(f, "too many sections (max {max})"),
            Self::SectionTooLarge { tag, length, max } => {
                write!(f, "section {tag} too large: {length} bytes (max {max})")
            }
            Self::SectionLengthOutOfBounds {
                tag,
                length,
                remaining,
            } => {
                write!(
                    f,
                    "section {tag} length {length} exceeds remaining {remaining} bytes"
                )
            }
            Self::CrcMismatch {
                tag,
                expected,
                actual,
            } => {
                write!(
                    f,
                    "CRC32 mismatch in section {tag}: expected 0x{expected:08X}, got 0x{actual:08X}"
                )
            }
            Self::DuplicateSection { tag } => write!(f, "duplicate section tag {tag}"),
            Self::MissingSection { tag } => write!(f, "missing required section tag {tag}"),
            Self::TrailingData { extra_bytes } => {
                write!(f, "trailing data after final section: {extra_bytes} bytes")
            }
            Self::TrailingSectionData { tag, extra_bytes } => {
                write!(
                    f,
                    "trailing data inside section {tag}: {extra_bytes} unconsumed bytes"
                )
            }
            Self::InvalidBool { field, value } => {
                write!(f, "invalid boolean byte 0x{value:02X} for {field}")
            }
            Self::InvalidUtf8 { field } => write!(f, "invalid UTF-8 in {field}"),
            Self::NonFiniteFloat { field } => write!(f, "non-finite float in {field}"),
            Self::NegativeValue { field } => write!(f, "negative value not allowed in {field}"),
            Self::InvalidSelectedSlot { slot } => {
                write!(f, "invalid hotbar selected_slot {slot} (must be 0..=8)")
            }
            Self::StringTooLong { field, len, max } => {
                write!(f, "string too long for {field}: {len} bytes (max {max})")
            }
            Self::EmptyKey { field } => write!(f, "empty namespaced key in {field}"),
            Self::InvalidKey { field, key } => {
                write!(f, "invalid namespaced key '{key}' in {field}")
            }
            Self::VarintOverflow => write!(f, "varint overflow"),
            Self::NonCanonicalVarint => write!(f, "non-canonical varint encoding"),
            Self::InvalidCheckpointInterval => {
                write!(f, "checkpoint_interval must be at least 1 tick")
            }
            Self::MissingTickZeroCheckpoint => {
                write!(f, "checkpoint at tick 0 is required")
            }
            Self::EmptyCheckpointPayload { tick } => {
                write!(f, "checkpoint payload at tick {tick} is empty")
            }
            Self::NonMonotonicCheckpointTick { previous, got } => {
                write!(
                    f,
                    "non-monotonic checkpoint tick: previous {previous}, got {got}"
                )
            }
            Self::NonMonotonicFrameTick { previous, got } => {
                write!(
                    f,
                    "non-monotonic frame tick: previous {previous}, got {got}"
                )
            }
            Self::EntitiesNotSorted {
                previous_id,
                got_id,
            } => {
                write!(
                    f,
                    "entities must be strictly sorted by ascending id: previous {previous_id}, got {got_id}"
                )
            }
            Self::DurationMismatch { header, computed } => {
                write!(
                    f,
                    "header duration_ticks {header} does not match recorded maximum tick {computed}"
                )
            }
            Self::TickOutOfRange {
                tick,
                duration_ticks,
            } => {
                write!(
                    f,
                    "seek tick {tick} exceeds replay duration_ticks {duration_ticks}"
                )
            }
            Self::TooManyCheckpoints { count, max } => {
                write!(f, "too many checkpoints: {count} (max {max})")
            }
            Self::TooManyFrames { count, max } => {
                write!(f, "too many frames: {count} (max {max})")
            }
            Self::TooManyEntitiesInFrame { count, max } => {
                write!(f, "too many entities in frame: {count} (max {max})")
            }
            Self::TooManyEditsInFrame { count, max } => {
                write!(f, "too many block edits in frame: {count} (max {max})")
            }
            Self::TooManyPaletteEntries { field, count, max } => {
                write!(
                    f,
                    "too many palette entries in {field}: {count} (max {max})"
                )
            }
            Self::DuplicatePaletteEntry { field, key } => {
                write!(f, "duplicate palette entry '{key}' in {field}")
            }
            Self::UnusedPaletteEntry { field, index } => {
                write!(f, "unused palette entry at index {index} in {field}")
            }
            Self::PaletteIndexOutOfBounds {
                field,
                index,
                palette_len,
            } => {
                write!(
                    f,
                    "palette index {index} out of bounds for {field} (len {palette_len})"
                )
            }
            Self::UnknownBlockKey { key } => {
                write!(f, "unknown block registry key '{key}'")
            }
            Self::TooManyCameraKeyframes { count, max } => {
                write!(f, "too many camera keyframes: {count} (max {max})")
            }
            Self::NonMonotonicCameraTick { previous, got } => {
                write!(
                    f,
                    "non-monotonic camera keyframe tick: previous {previous}, got {got}"
                )
            }
            Self::TooManyTimeRemapPoints { count, max } => {
                write!(f, "too many time remap points: {count} (max {max})")
            }
            Self::NonMonotonicTimeRemap { index } => {
                write!(f, "non-monotonic time remap point at index {index}")
            }
            Self::CheckpointSaveError { tick, source } => {
                write!(f, "invalid checkpoint save at tick {tick}: {source}")
            }
            Self::WorldEditError { tick, pos, source } => {
                write!(
                    f,
                    "failed to apply block edit at tick {tick}, pos {pos}: {source}"
                )
            }
        }
    }
}

impl std::error::Error for ReplayError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::CheckpointSaveError { source, .. } => Some(source),
            Self::WorldEditError { source, .. } => Some(source),
            _ => None,
        }
    }
}
