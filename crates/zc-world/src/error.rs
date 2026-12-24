//! Typed errors for `zc-world` operations.

use std::error::Error;
use std::fmt;

use zc_registry::BlockStateId;

use crate::{ChunkPos, MAX_LIGHT, MAX_Y, MIN_Y, SECTION_COUNT, SECTION_SIZE};

/// Errors returned by fallible `zc-world` operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorldError {
    /// A block Y coordinate was outside `[MIN_Y, MAX_Y]` (`-64..=191`).
    OutOfHeightBounds {
        /// The out-of-range world Y coordinate.
        y: i32,
    },
    /// A section Y index was outside `0..SECTION_COUNT` (`0..16`).
    SectionYOutOfBounds {
        /// The out-of-range section index.
        section_y: i32,
    },
    /// The target chunk column is not currently loaded in the [`crate::World`].
    ChunkUnloaded(ChunkPos),
    /// A [`BlockStateId`] is not present in the provided [`zc_registry::Registry`].
    UnknownBlockState(BlockStateId),
    /// A light level exceeded [`MAX_LIGHT`] (`15`).
    LightLevelOutOfRange {
        /// The invalid light level.
        level: u8,
    },
    /// A section-local or column-local coordinate was outside `0..SECTION_SIZE` (`0..16`).
    LocalCoordOutOfBounds {
        /// Local X coordinate.
        x: usize,
        /// Local Y coordinate.
        y: usize,
        /// Local Z coordinate.
        z: usize,
    },
}

impl fmt::Display for WorldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfHeightBounds { y } => {
                write!(f, "block Y {y} is outside world bounds [{MIN_Y}, {MAX_Y}]")
            }
            Self::SectionYOutOfBounds { section_y } => {
                write!(
                    f,
                    "section Y {section_y} is outside valid range 0..{SECTION_COUNT}"
                )
            }
            Self::ChunkUnloaded(pos) => {
                write!(f, "chunk ({}, {}) is not loaded", pos.x, pos.z)
            }
            Self::UnknownBlockState(id) => {
                write!(f, "block state {id} is not registered in the registry")
            }
            Self::LightLevelOutOfRange { level } => {
                write!(f, "light level {level} exceeds maximum {MAX_LIGHT}")
            }
            Self::LocalCoordOutOfBounds { x, y, z } => {
                write!(
                    f,
                    "local coordinate ({x}, {y}, {z}) is outside 0..{SECTION_SIZE}"
                )
            }
        }
    }
}

impl Error for WorldError {}
