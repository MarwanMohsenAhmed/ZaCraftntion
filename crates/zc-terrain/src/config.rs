//! Configuration, biome enum, and generation statistics for `zc-terrain`.

use std::fmt;

/// Surface biome classification at a world `(x, z)` column.
///
/// Designed within the original 25 terrain states (ids 0..=24) of the
/// 124-state `zc-registry` builtin palette.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Biome {
    /// Below sea level; water-filled over a sand/gravel floor, no trees.
    Ocean,
    /// Temperate grassland with sparse oak trees.
    Plains,
    /// Temperate woodland with dense oak trees.
    Forest,
    /// Arid sandy terrain with zero trees.
    Desert,
    /// Elevated rocky highlands exposing stone and gravel patches on steep/high areas.
    RockyHills,
}

impl Biome {
    /// Returns a compact single-character symbol suitable for ASCII biome maps.
    #[must_use]
    pub const fn ascii_char(self) -> char {
        match self {
            Self::Ocean => '~',
            Self::Plains => '.',
            Self::Forest => 'T',
            Self::Desert => 'D',
            Self::RockyHills => '^',
        }
    }
}

impl fmt::Display for Biome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Ocean => "Ocean",
            Self::Plains => "Plains",
            Self::Forest => "Forest",
            Self::Desert => "Desert",
            Self::RockyHills => "RockyHills",
        };
        f.write_str(name)
    }
}

/// Seed-independent tuning parameters for [`crate::TerrainGenerator`].
///
/// Out-of-range values (and non-finite floats) are clamped or replaced with
/// defaults when passed to [`crate::TerrainGenerator::new`].
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct TerrainConfig {
    /// Water surface elevation. Default: `63`, valid range `-32..=140`.
    pub sea_level: i32,
    /// Nominal land base height before hills/mountains. Default: `68`, valid range `-24..=150`.
    pub base_height: i32,
    /// Vertical relief amplitude for hills and mountains. Default: `30.0`, valid range `0.0..=64.0`.
    pub height_amplitude: f64,
    /// Cave carving intensity threshold (scales spaghetti tunnels and deep caverns).
    /// Default: `0.0085`, valid range `0.0..=0.25`. Setting `0.0` disables caves.
    pub cave_threshold: f64,
    /// Multiplier on biome tree spawn probabilities. Default: `1.0`, valid range `0.0..=4.0`.
    pub tree_density_scale: f64,
    /// Multiplier on ore vein spawn probabilities. Default: `1.0`, valid range `0.0..=4.0`.
    pub ore_abundance_scale: f64,
}

impl Default for TerrainConfig {
    fn default() -> Self {
        Self {
            sea_level: 63,
            base_height: 68,
            height_amplitude: 30.0,
            cave_threshold: 0.0085,
            tree_density_scale: 1.0,
            ore_abundance_scale: 1.0,
        }
    }
}

impl TerrainConfig {
    /// Minimum allowed `sea_level`.
    pub const MIN_SEA_LEVEL: i32 = -32;
    /// Maximum allowed `sea_level`.
    pub const MAX_SEA_LEVEL: i32 = 140;
    /// Minimum allowed `base_height`.
    pub const MIN_BASE_HEIGHT: i32 = -24;
    /// Maximum allowed `base_height`.
    pub const MAX_BASE_HEIGHT: i32 = 150;
    /// Minimum allowed `height_amplitude`.
    pub const MIN_HEIGHT_AMPLITUDE: f64 = 0.0;
    /// Maximum allowed `height_amplitude`.
    pub const MAX_HEIGHT_AMPLITUDE: f64 = 64.0;
    /// Minimum allowed `cave_threshold`.
    pub const MIN_CAVE_THRESHOLD: f64 = 0.0;
    /// Maximum allowed `cave_threshold`.
    pub const MAX_CAVE_THRESHOLD: f64 = 0.25;
    /// Minimum allowed `tree_density_scale`.
    pub const MIN_TREE_DENSITY_SCALE: f64 = 0.0;
    /// Maximum allowed `tree_density_scale`.
    pub const MAX_TREE_DENSITY_SCALE: f64 = 4.0;
    /// Minimum allowed `ore_abundance_scale`.
    pub const MIN_ORE_ABUNDANCE_SCALE: f64 = 0.0;
    /// Maximum allowed `ore_abundance_scale`.
    pub const MAX_ORE_ABUNDANCE_SCALE: f64 = 4.0;

    /// Returns a sanitized copy with all fields clamped to documented ranges.
    ///
    /// Non-finite float fields (`NaN`, `±inf`) are replaced with their defaults.
    #[must_use]
    pub fn sanitized(self) -> Self {
        let defaults = Self::default();
        let sanitize_f64 = |val: f64, min: f64, max: f64, fallback: f64| -> f64 {
            if val.is_finite() {
                val.clamp(min, max)
            } else {
                fallback
            }
        };
        Self {
            sea_level: self
                .sea_level
                .clamp(Self::MIN_SEA_LEVEL, Self::MAX_SEA_LEVEL),
            base_height: self
                .base_height
                .clamp(Self::MIN_BASE_HEIGHT, Self::MAX_BASE_HEIGHT),
            height_amplitude: sanitize_f64(
                self.height_amplitude,
                Self::MIN_HEIGHT_AMPLITUDE,
                Self::MAX_HEIGHT_AMPLITUDE,
                defaults.height_amplitude,
            ),
            cave_threshold: sanitize_f64(
                self.cave_threshold,
                Self::MIN_CAVE_THRESHOLD,
                Self::MAX_CAVE_THRESHOLD,
                defaults.cave_threshold,
            ),
            tree_density_scale: sanitize_f64(
                self.tree_density_scale,
                Self::MIN_TREE_DENSITY_SCALE,
                Self::MAX_TREE_DENSITY_SCALE,
                defaults.tree_density_scale,
            ),
            ore_abundance_scale: sanitize_f64(
                self.ore_abundance_scale,
                Self::MIN_ORE_ABUNDANCE_SCALE,
                Self::MAX_ORE_ABUNDANCE_SCALE,
                defaults.ore_abundance_scale,
            ),
        }
    }
}

/// Deterministic block and feature counters returned by terrain generation.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct TerrainStats {
    /// Number of chunk columns generated.
    pub chunks_generated: u64,
    /// Total non-air blocks present in the generated column(s).
    pub blocks_placed: u64,
    /// Surface and subsoil blocks (grass, dirt, sand, surface gravel).
    pub surface_blocks: u64,
    /// Stone body, underground gravel pockets, and bedrock blocks.
    pub stone_blocks: u64,
    /// Water blocks placed below sea level.
    pub water_blocks: u64,
    /// Deep lava blocks placed in open cave floor pools.
    pub lava_blocks: u64,
    /// Underground cells carved into air by the cave model.
    pub carved_cave_air: u64,
    /// Coal ore blocks placed.
    pub coal_ore_blocks: u64,
    /// Iron ore blocks placed.
    pub iron_ore_blocks: u64,
    /// Gold ore blocks placed.
    pub gold_ore_blocks: u64,
    /// Diamond ore blocks placed.
    pub diamond_ore_blocks: u64,
    /// Number of oak trees whose trunk origin `(x, z)` lies inside the generated chunk(s).
    pub trees_placed: u64,
    /// Total oak log and oak leaf blocks written inside the generated chunk(s).
    pub tree_blocks: u64,
}

impl TerrainStats {
    /// Accumulates `other` into `self` (commutative and associative).
    pub fn merge(&mut self, other: Self) {
        self.chunks_generated += other.chunks_generated;
        self.blocks_placed += other.blocks_placed;
        self.surface_blocks += other.surface_blocks;
        self.stone_blocks += other.stone_blocks;
        self.water_blocks += other.water_blocks;
        self.lava_blocks += other.lava_blocks;
        self.carved_cave_air += other.carved_cave_air;
        self.coal_ore_blocks += other.coal_ore_blocks;
        self.iron_ore_blocks += other.iron_ore_blocks;
        self.gold_ore_blocks += other.gold_ore_blocks;
        self.diamond_ore_blocks += other.diamond_ore_blocks;
        self.trees_placed += other.trees_placed;
        self.tree_blocks += other.tree_blocks;
    }
}
