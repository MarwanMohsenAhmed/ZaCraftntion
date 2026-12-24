//! World, chunk, and section coordinate types, cardinal directions, and canonical indexing.

use std::fmt;

use zc_registry::face_mask;

use crate::{MAX_Y, MIN_Y, SECTION_COUNT_I32, SECTION_SIZE, SECTION_SIZE_I32, SNAPSHOT_SIZE};

/// Six cardinal directions in a Y-up, right-handed coordinate system.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    /// Positive Y (`+Y`).
    Up,
    /// Negative Y (`-Y`).
    Down,
    /// Positive Z (`+Z`).
    South,
    /// Negative Z (`-Z`).
    North,
    /// Positive X (`+X`).
    East,
    /// Negative X (`-X`).
    West,
}

impl Direction {
    /// All six directions in canonical bit-index order (`Up, Down, South, North, East, West`).
    pub const ALL: [Self; 6] = [
        Self::Up,
        Self::Down,
        Self::South,
        Self::North,
        Self::East,
        Self::West,
    ];

    /// Unit integer offset `(dx, dy, dz)` for this direction.
    #[must_use]
    pub const fn offset(self) -> (i32, i32, i32) {
        match self {
            Self::Up => (0, 1, 0),
            Self::Down => (0, -1, 0),
            Self::South => (0, 0, 1),
            Self::North => (0, 0, -1),
            Self::East => (1, 0, 0),
            Self::West => (-1, 0, 0),
        }
    }

    /// Unit normal `[nx, ny, nz]` for this direction.
    #[must_use]
    pub const fn normal(self) -> [i32; 3] {
        let (x, y, z) = self.offset();
        [x, y, z]
    }

    /// Returns the opposite cardinal direction.
    #[must_use]
    pub const fn opposite(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::South => Self::North,
            Self::North => Self::South,
            Self::East => Self::West,
            Self::West => Self::East,
        }
    }

    /// Returns the matching single-bit face mask from [`zc_registry::face_mask`].
    #[must_use]
    pub const fn face_mask(self) -> u8 {
        match self {
            Self::Up => face_mask::POS_Y,
            Self::Down => face_mask::NEG_Y,
            Self::South => face_mask::POS_Z,
            Self::North => face_mask::NEG_Z,
            Self::East => face_mask::POS_X,
            Self::West => face_mask::NEG_X,
        }
    }

    /// Returns the canonical index `0..6` matching [`Direction::ALL`].
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Up => 0,
            Self::Down => 1,
            Self::South => 2,
            Self::North => 3,
            Self::East => 4,
            Self::West => 5,
        }
    }
}

/// Integer world-space block coordinate `(x, y, z)`.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlockPos {
    /// World X coordinate.
    pub x: i32,
    /// World Y coordinate (valid world range: `MIN_Y..=MAX_Y`, i.e. `-64..=191`).
    pub y: i32,
    /// World Z coordinate.
    pub z: i32,
}

impl BlockPos {
    /// Creates a new [`BlockPos`].
    #[must_use]
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    /// Returns `true` if `self.y` lies within `[MIN_Y, MAX_Y]` (`-64..=191`).
    #[must_use]
    pub const fn is_in_bounds(self) -> bool {
        self.y >= MIN_Y && self.y <= MAX_Y
    }

    /// Returns the adjacent block position one step in `dir`.
    #[must_use]
    pub const fn offset(self, dir: Direction) -> Self {
        let (dx, dy, dz) = dir.offset();
        Self {
            x: self.x + dx,
            y: self.y + dy,
            z: self.z + dz,
        }
    }

    /// Returns the adjacent block position one step in `dir`, or `None` on `i32` overflow.
    #[must_use]
    pub const fn checked_offset(self, dir: Direction) -> Option<Self> {
        let (dx, dy, dz) = dir.offset();
        let Some(x) = self.x.checked_add(dx) else {
            return None;
        };
        let Some(y) = self.y.checked_add(dy) else {
            return None;
        };
        let Some(z) = self.z.checked_add(dz) else {
            return None;
        };
        Some(Self { x, y, z })
    }

    /// Converts this block position to its containing [`ChunkPos`] using floor division.
    #[must_use]
    pub const fn chunk_pos(self) -> ChunkPos {
        ChunkPos {
            x: self.x.div_euclid(SECTION_SIZE_I32),
            z: self.z.div_euclid(SECTION_SIZE_I32),
        }
    }

    /// Converts this block position to its containing [`SectionPos`] using floor division.
    ///
    /// `SectionPos::y` is the zero-based section index relative to [`MIN_Y`]:
    /// in-bounds blocks (`-64..=191`) map to `section.y` in `0..16`.
    /// Never overflows for any `i32` coordinate.
    #[must_use]
    pub const fn section_pos(self) -> SectionPos {
        SectionPos {
            x: self.x.div_euclid(SECTION_SIZE_I32),
            y: self.y.div_euclid(SECTION_SIZE_I32) - (MIN_Y / SECTION_SIZE_I32),
            z: self.z.div_euclid(SECTION_SIZE_I32),
        }
    }

    /// Returns section-local coordinates `(lx, ly, lz)` each in `0..16` using Euclidean remainder.
    /// Never overflows for any `i32` coordinate.
    #[must_use]
    pub const fn local_coords(self) -> (usize, usize, usize) {
        // Because `MIN_Y = -64` is a multiple of 16, `(y - MIN_Y).rem_euclid(16) == y.rem_euclid(16)`.
        // Two's-complement bitmask `& 15` equals `rem_euclid(16)` for every `i32`.
        (
            (self.x.cast_unsigned() & 15) as usize,
            (self.y.cast_unsigned() & 15) as usize,
            (self.z.cast_unsigned() & 15) as usize,
        )
    }

    /// Reconstructs a world [`BlockPos`] from a [`SectionPos`] and section-local coordinates `0..16`.
    ///
    /// # Panics
    /// Panics if any local coordinate is `>= 16`.
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
    pub const fn from_section_local(section: SectionPos, lx: usize, ly: usize, lz: usize) -> Self {
        assert!(
            lx < SECTION_SIZE && ly < SECTION_SIZE && lz < SECTION_SIZE,
            "section-local coordinates must be in 0..16"
        );
        Self {
            // Saturating: extreme section coords have no exact block coords.
            x: section
                .x
                .saturating_mul(SECTION_SIZE_I32)
                .saturating_add(lx as i32),
            y: MIN_Y
                .saturating_add(section.y.saturating_mul(SECTION_SIZE_I32))
                .saturating_add(ly as i32),
            z: section
                .z
                .saturating_mul(SECTION_SIZE_I32)
                .saturating_add(lz as i32),
        }
    }
}

impl fmt::Display for BlockPos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

/// Integer chunk column coordinate `(x, z)` in chunk units (16 blocks per chunk).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChunkPos {
    /// Chunk X coordinate.
    pub x: i32,
    /// Chunk Z coordinate.
    pub z: i32,
}

impl ChunkPos {
    /// Creates a new [`ChunkPos`].
    #[must_use]
    pub const fn new(x: i32, z: i32) -> Self {
        Self { x, z }
    }

    /// Minimum world block X coordinate contained in this chunk (`x * 16`).
    ///
    /// Saturates at `i32::MIN`/`i32::MAX` for chunk coordinates whose
    /// block range is not representable in `i32` (|x| > 134,217,727);
    /// such chunks exist in the store but have no exact block coords.
    #[must_use]
    pub const fn min_block_x(self) -> i32 {
        self.x.saturating_mul(SECTION_SIZE_I32)
    }

    /// Minimum world block Z coordinate contained in this chunk (`z * 16`).
    ///
    /// Saturates like [`ChunkPos::min_block_x`].
    #[must_use]
    pub const fn min_block_z(self) -> i32 {
        self.z.saturating_mul(SECTION_SIZE_I32)
    }

    /// Builds a [`SectionPos`] in this chunk column at section index `section_y`.
    #[must_use]
    pub const fn section_pos(self, section_y: i32) -> SectionPos {
        SectionPos {
            x: self.x,
            y: section_y,
            z: self.z,
        }
    }
}

impl fmt::Display for ChunkPos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Chunk({}, {})", self.x, self.z)
    }
}

/// Integer 16×16×16 section coordinate `(x, y, z)` where `y` is the section index (`0..16` in bounds).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SectionPos {
    /// Chunk X coordinate.
    pub x: i32,
    /// Section index (`0` covers `Y = -64..=-49`, `15` covers `Y = 176..=191`).
    pub y: i32,
    /// Chunk Z coordinate.
    pub z: i32,
}

impl SectionPos {
    /// Creates a new [`SectionPos`].
    #[must_use]
    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    /// Returns the containing [`ChunkPos`].
    #[must_use]
    pub const fn chunk_pos(self) -> ChunkPos {
        ChunkPos {
            x: self.x,
            z: self.z,
        }
    }

    /// Returns `true` if `self.y` is within `0..SECTION_COUNT` (`0..16`).
    #[must_use]
    pub const fn is_in_bounds(self) -> bool {
        self.y >= 0 && self.y < SECTION_COUNT_I32
    }

    /// Returns the minimum world [`BlockPos`] (`lx = 0, ly = 0, lz = 0`) of this section.
    #[must_use]
    pub const fn min_block_pos(self) -> BlockPos {
        BlockPos {
            x: self.x.saturating_mul(SECTION_SIZE_I32),
            y: MIN_Y.saturating_add(self.y.saturating_mul(SECTION_SIZE_I32)),
            z: self.z.saturating_mul(SECTION_SIZE_I32),
        }
    }
}

impl fmt::Display for SectionPos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Section({}, {}, {})", self.x, self.y, self.z)
    }
}

/// Canonical flat index inside a 16×16×16 section using **YZX** layout: `(y << 8) | (z << 4) | x`.
///
/// Horizontal XZ slices at fixed Y are contiguous in memory, optimizing heightmap scans and
/// layer sweeps.
///
/// # Panics
/// Panics if any coordinate is `>= 16`.
#[must_use]
pub const fn section_index(x: usize, y: usize, z: usize) -> usize {
    assert!(
        x < SECTION_SIZE && y < SECTION_SIZE && z < SECTION_SIZE,
        "section_index coordinates must be in 0..16"
    );
    (y << 8) | (z << 4) | x
}

/// Canonical flat index inside a 16×16 column heightmap using **ZX** layout: `(z << 4) | x`.
///
/// # Panics
/// Panics if `x >= 16` or `z >= 16`.
#[must_use]
pub const fn column_index(x: usize, z: usize) -> usize {
    assert!(
        x < SECTION_SIZE && z < SECTION_SIZE,
        "column_index coordinates must be in 0..16"
    );
    (z << 4) | x
}

/// Canonical flat index inside an 18×18×18 [`crate::SectionSnapshot`] using **YZX** layout.
///
/// Accepts local coordinates `lx, ly, lz` in `-1..=16`, mapping `-1` to `0` and `16` to `17`.
///
/// # Panics
/// Panics if any coordinate is outside `-1..=16`.
#[must_use]
pub const fn snapshot_index(lx: i32, ly: i32, lz: i32) -> usize {
    assert!(
        lx >= -1 && lx <= 16 && ly >= -1 && ly <= 16 && lz >= -1 && lz <= 16,
        "snapshot_index coordinates must be in -1..=16"
    );
    let sx = (lx + 1).cast_unsigned() as usize;
    let sy = (ly + 1).cast_unsigned() as usize;
    let sz = (lz + 1).cast_unsigned() as usize;
    (sy * SNAPSHOT_SIZE + sz) * SNAPSHOT_SIZE + sx
}
