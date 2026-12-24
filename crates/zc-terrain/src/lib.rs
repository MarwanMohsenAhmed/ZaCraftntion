//! Deterministic pure-function procedural terrain generator for the `ZaCraftntion` engine.
//!
//! Every generation decision is a pure function of `(seed, config, world coords)`.
//! Generating any chunk alone produces byte-identical blocks and heightmaps to
//! generating it inside any region in any order.
//!
//! `zc-terrain` writes blocks and heightmaps only; it does **not** compute light.
//! Callers invoke `zc_lighting::LightEngine::relight_chunks` after inserting
//! generated chunks into `World`.

// Noise math intentionally converts world coordinates to `f64`; precision
// loss beyond 2^52 blocks is outside any playable coordinate range, and
// single-character names mirror the standard noise formulas.
#![allow(clippy::cast_precision_loss)]
#![allow(clippy::many_single_char_names)]

mod config;
mod features;
mod noise;

pub use config::{Biome, TerrainConfig, TerrainStats};

use features::{
    has_tree_overhang_at, is_cave_carved, ocean_cave_ceiling, place_ores_in_column,
    place_trees_in_column, LAVA_MAX_Y,
};
use noise::{fbm_2d, grad_noise_3d, hash2, hash3, hash_to_unit_f64, smoothstep, FbmParams};
use zc_registry::{builtin, BlockStateId, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World, COLUMN_AREA, MAX_Y, MIN_Y, SECTION_SIZE};

const SALT_WARP_X: u64 = 0x5741_5250_585f_0001;
const SALT_WARP_Z: u64 = 0x5741_5250_5a5f_0002;
const SALT_CONTINENT: u64 = 0x434f_4e54_494e_0003;
const SALT_HILLS: u64 = 0x4849_4c4c_535f_0004;
const SALT_RIDGE: u64 = 0x5249_4447_455f_0005;
const SALT_DETAIL: u64 = 0x4445_5441_494c_0006;
const SALT_TEMP: u64 = 0x5445_4d50_5f5f_0007;
const SALT_MOIST: u64 = 0x4d4f_4953_545f_0008;
const SALT_PATCH: u64 = 0x5041_5443_485f_0009;
const SALT_BEDROCK: u64 = 0x4245_4452_4f43_000a;
const SALT_SOIL_DEPTH: u64 = 0x534f_494c_4450_000b;
const SALT_UG_GRAVEL: u64 = 0x5547_4752_4156_000c;

/// Minimum allowed generated surface height (leaves room above bedrock).
const MIN_SURFACE_Y: i32 = MIN_Y + 12; // -52
/// Maximum allowed generated surface height (leaves headroom for trees below `MAX_Y`).
const MAX_SURFACE_Y: i32 = MAX_Y - 16; // 175

/// Pure, reusable procedural terrain generator parameterized by seed and config.
///
/// Holds no `World` reference and performs no interior mutation, so the same
/// instance can generate chunks in any order.
#[derive(Clone, Debug)]
pub struct TerrainGenerator {
    seed: u64,
    config: TerrainConfig,
}

impl TerrainGenerator {
    /// Constructs a new `TerrainGenerator` with `config` sanitized to valid bounds.
    pub fn new(seed: u64, config: TerrainConfig) -> Self {
        Self {
            seed,
            config: config.sanitized(),
        }
    }

    /// Returns the world generation seed.
    pub const fn seed(&self) -> u64 {
        self.seed
    }

    /// Returns the active (sanitized) terrain configuration.
    pub const fn config(&self) -> TerrainConfig {
        self.config
    }

    /// Pure surface height query at world `(x, z)` before trees and cave mouths.
    pub fn height_at(&self, x: i32, z: i32) -> i32 {
        self.height_at_i64(i64::from(x), i64::from(z))
    }

    /// Pure biome classification at world `(x, z)`.
    pub fn biome_at(&self, x: i32, z: i32) -> Biome {
        self.biome_at_i64(i64::from(x), i64::from(z))
    }

    /// Deterministically searches outward from origin `(0, 0)` for a safe spawn position.
    ///
    /// Returns the air `BlockPos` directly above a solid, dry, gentle-slope land
    /// surface (above sea level, not carved by a cave mouth, and not occupied by a
    /// tree trunk).
    pub fn find_spawn(&self) -> BlockPos {
        // Pass 1: prefer Plains/Forest with gentle slope (<= 2) on a 4-block spiral out to radius 512.
        if let Some(pos) = self.search_spawn_spiral(512, 4, true) {
            return pos;
        }
        // Pass 2: accept any land biome with gentle slope (<= 3) out to radius 1024.
        if let Some(pos) = self.search_spawn_spiral(1024, 4, false) {
            return pos;
        }
        // Fallback: guaranteed above sea level and in bounds.
        let sy = self.height_at(0, 0).max(self.config.sea_level);
        BlockPos::new(0, (sy + 1).min(MAX_Y - 1), 0)
    }

    fn search_spawn_spiral(
        &self,
        max_radius: i32,
        step: i32,
        prefer_temperate: bool,
    ) -> Option<BlockPos> {
        let max_slope = if prefer_temperate { 2 } else { 3 };
        let sea = self.config.sea_level;

        let check = |x: i32, z: i32| -> Option<BlockPos> {
            let wx = i64::from(x);
            let wz = i64::from(z);
            let sy = self.height_at_i64(wx, wz);
            if sy <= sea + 1 || sy >= MAX_Y - 3 {
                return None;
            }
            let biome = self.biome_at_i64(wx, wz);
            if prefer_temperate && !matches!(biome, Biome::Plains | Biome::Forest) {
                return None;
            }
            if biome == Biome::Ocean {
                return None;
            }
            let slope = (self.height_at_i64(wx + 1, wz) - sy)
                .abs()
                .max((self.height_at_i64(wx - 1, wz) - sy).abs())
                .max((self.height_at_i64(wx, wz + 1) - sy).abs())
                .max((self.height_at_i64(wx, wz - 1) - sy).abs());
            if slope > max_slope {
                return None;
            }
            let ocean_guard = ocean_cave_ceiling(self, wx, wz, sy);
            if is_cave_carved(self, wx, sy, wz, sy, ocean_guard)
                || is_cave_carved(self, wx, sy - 1, wz, sy, ocean_guard)
            {
                return None;
            }
            if has_tree_overhang_at(self, wx, wz) {
                return None;
            }
            Some(BlockPos::new(x, sy + 1, z))
        };

        if let Some(pos) = check(0, 0) {
            return Some(pos);
        }

        let mut r = step;
        while r <= max_radius {
            let mut x = -r;
            while x <= r {
                if let Some(pos) = check(x, -r) {
                    return Some(pos);
                }
                if let Some(pos) = check(x, r) {
                    return Some(pos);
                }
                x += step;
            }
            let mut z = -r + step;
            while z <= r - step {
                if let Some(pos) = check(-r, z) {
                    return Some(pos);
                }
                if let Some(pos) = check(r, z) {
                    return Some(pos);
                }
                z += step;
            }
            r += step;
        }
        None
    }

    /// Generates a single chunk column offline, inserts it into `world` (replacing
    /// any existing column at `pos`), recomputes heightmaps, and marks the chunk
    /// dirty for meshing.
    ///
    /// Does **not** compute lighting. Callers should run
    /// `LightEngine::relight_chunks` afterwards (including loaded neighbours when
    /// cross-chunk light seams matter).
    #[allow(clippy::too_many_lines)] // one cohesive column-generation pass
    pub fn generate_chunk(
        &self,
        world: &mut World,
        registry: &Registry,
        pos: ChunkPos,
    ) -> TerrainStats {
        let mut column = ChunkColumn::new();
        let mut stats = TerrainStats {
            chunks_generated: 1,
            ..TerrainStats::default()
        };

        let chunk_min_x = i64::from(pos.x) * (SECTION_SIZE as i64);
        let chunk_min_z = i64::from(pos.z) * (SECTION_SIZE as i64);

        let sea = self.config.sea_level;
        let mut surface_heights = [MIN_Y; COLUMN_AREA];
        let mut max_surface_y = MIN_Y;

        for lz in 0..SECTION_SIZE {
            let wz = chunk_min_z + (lz as i64);
            for lx in 0..SECTION_SIZE {
                let wx = chunk_min_x + (lx as i64);
                let (surface_y, biome) = self.height_and_biome_i64(wx, wz);
                surface_heights[(lz << 4) | lx] = surface_y;
                if surface_y > max_surface_y {
                    max_surface_y = surface_y;
                }

                let top_fill_y = surface_y.max(sea);
                let ocean_guard_y = ocean_cave_ceiling(self, wx, wz, surface_y);
                let soil_depth = match biome {
                    Biome::Desert => 3 + ((hash2(self.seed, SALT_SOIL_DEPTH, wx, wz) & 1) as i32),
                    Biome::Ocean => 3,
                    Biome::RockyHills => 2,
                    Biome::Plains | Biome::Forest => {
                        2 + ((hash2(self.seed, SALT_SOIL_DEPTH, wx, wz) % 3) as i32)
                    }
                };
                let surface_block = self.surface_block_at_i64(wx, wz, surface_y, biome);
                let subsoil_block = match surface_block {
                    builtin::GRASS_BLOCK => builtin::DIRT,
                    builtin::SAND => builtin::SAND,
                    builtin::GRAVEL => builtin::GRAVEL,
                    _ => builtin::STONE,
                };

                for y in MIN_Y..=top_fill_y {
                    let sy = ((y - MIN_Y) as usize) >> 4;
                    let ly = ((y - MIN_Y) as usize) & 15;

                    let block = if y == MIN_Y
                        || (y <= MIN_Y + 4 && is_bedrock_rough(self.seed, wx, y, wz))
                    {
                        stats.stone_blocks += 1;
                        builtin::BEDROCK
                    } else if y > surface_y {
                        stats.water_blocks += 1;
                        builtin::WATER
                    } else if is_cave_carved(self, wx, y, wz, surface_y, ocean_guard_y) {
                        if y <= LAVA_MAX_Y {
                            stats.lava_blocks += 1;
                            builtin::LAVA
                        } else {
                            stats.carved_cave_air += 1;
                            continue;
                        }
                    } else if y == surface_y {
                        if surface_block == builtin::STONE {
                            stats.stone_blocks += 1;
                        } else {
                            stats.surface_blocks += 1;
                        }
                        surface_block
                    } else if y > surface_y - soil_depth {
                        if subsoil_block == builtin::STONE {
                            stats.stone_blocks += 1;
                        } else {
                            stats.surface_blocks += 1;
                        }
                        subsoil_block
                    } else if (-40..=40).contains(&y)
                        && grad_noise_3d(
                            self.seed,
                            SALT_UG_GRAVEL,
                            (wx as f64) * (1.0 / 18.0),
                            f64::from(y) * (1.0 / 18.0),
                            (wz as f64) * (1.0 / 18.0),
                        ) > 0.62
                    {
                        stats.stone_blocks += 1;
                        builtin::GRAVEL
                    } else {
                        stats.stone_blocks += 1;
                        builtin::STONE
                    };

                    if let Some(sec) = column.section_mut(sy) {
                        sec.set_block(lx, ly, lz, block);
                    }
                }
            }
        }

        // Pure neighbourhood ore veins (replace subterranean STONE only; after caves so none float).
        place_ores_in_column(
            self,
            &mut column,
            chunk_min_x,
            chunk_min_z,
            &surface_heights,
            max_surface_y,
            &mut stats,
        );

        // Pure neighbourhood oak trees (canopies crossing borders are byte-identical).
        place_trees_in_column(self, &mut column, chunk_min_x, chunk_min_z, &mut stats);

        stats.blocks_placed = stats.surface_blocks
            + stats.stone_blocks
            + stats.water_blocks
            + stats.lava_blocks
            + stats.coal_ore_blocks
            + stats.iron_ore_blocks
            + stats.gold_ore_blocks
            + stats.diamond_ore_blocks
            + stats.tree_blocks;

        column.recompute_heightmaps(registry);
        world.insert_chunk(pos, column);
        world.mark_chunk_dirty(pos);
        stats
    }

    /// Generates all unique chunks in `chunks` in canonical sorted order.
    ///
    /// Output blocks and returned `TerrainStats` are strictly independent of
    /// slice order and deduplicate repeated `ChunkPos` entries.
    pub fn generate_region(
        &self,
        world: &mut World,
        registry: &Registry,
        chunks: &[ChunkPos],
    ) -> TerrainStats {
        let mut sorted: Vec<ChunkPos> = chunks.to_vec();
        sorted.sort_unstable();
        sorted.dedup();

        let mut total = TerrainStats::default();
        for pos in sorted {
            let s = self.generate_chunk(world, registry, pos);
            total.merge(s);
        }
        total
    }

    /// Internal `i64` coordinate height query (overflow-safe across full `ChunkPos` range).
    pub(crate) fn height_at_i64(&self, wx: i64, wz: i64) -> i32 {
        self.sample_column_fields(wx, wz).height
    }

    /// Internal `i64` coordinate biome query.
    pub(crate) fn biome_at_i64(&self, wx: i64, wz: i64) -> Biome {
        let f = self.sample_column_fields(wx, wz);
        self.classify_biome(&f)
    }

    fn height_and_biome_i64(&self, wx: i64, wz: i64) -> (i32, Biome) {
        let f = self.sample_column_fields(wx, wz);
        (f.height, self.classify_biome(&f))
    }

    fn sample_column_fields(&self, wx: i64, wz: i64) -> ColumnFields {
        let x = wx as f64;
        let z = wz as f64;

        // Subtle domain warp for natural coastlines and biome borders.
        let warp_x = fbm_2d(
            self.seed,
            SALT_WARP_X,
            x,
            z,
            FbmParams::standard(1.0 / 96.0, 2),
        ) * 12.0;
        let warp_z = fbm_2d(
            self.seed,
            SALT_WARP_Z,
            x,
            z,
            FbmParams::standard(1.0 / 96.0, 2),
        ) * 12.0;
        let qx = x + warp_x;
        let qz = z + warp_z;

        let cont = fbm_2d(
            self.seed,
            SALT_CONTINENT,
            qx,
            qz,
            FbmParams::standard(1.0 / 190.0, 3),
        );
        let hills = fbm_2d(
            self.seed,
            SALT_HILLS,
            qx,
            qz,
            FbmParams::standard(1.0 / 76.0, 3),
        );
        let ridge = fbm_2d(
            self.seed,
            SALT_RIDGE,
            qx,
            qz,
            FbmParams::standard(1.0 / 128.0, 3),
        );
        let detail = fbm_2d(
            self.seed,
            SALT_DETAIL,
            x,
            z,
            FbmParams::standard(1.0 / 24.0, 2),
        );

        let amp_scale = self.config.height_amplitude / 30.0;
        let sea = f64::from(self.config.sea_level);
        let base = f64::from(self.config.base_height);

        // Smooth transition from ocean basin (cont < -0.22) to land (mostly land ~70-75%).
        let land_factor = smoothstep(-0.42, -0.06, cont);
        let ocean_depth = (1.0 - land_factor) * (16.0 * amp_scale.max(0.25));
        let land_base = (sea - 1.0) + land_factor * ((base - (sea - 1.0)).max(2.0));

        // Mountain/rocky highland uplift where ridge > 0.14 on land.
        let mountain_mask = smoothstep(0.14, 0.50, ridge) * land_factor;

        let hill_term = hills * (10.5 * amp_scale) * (0.25 + 0.75 * land_factor);
        let mountain_term = mountain_mask * (32.0 * amp_scale);
        let detail_term = detail * (2.6 * amp_scale.min(1.5));

        let raw_h = land_base - ocean_depth + hill_term + mountain_term + detail_term;
        let height = (raw_h.floor() as i32).clamp(MIN_SURFACE_Y, MAX_SURFACE_Y);

        ColumnFields {
            qx,
            qz,
            ridge,
            height,
        }
    }

    fn classify_biome(&self, f: &ColumnFields) -> Biome {
        if f.height < self.config.sea_level {
            return Biome::Ocean;
        }
        if f.ridge > 0.23 || f.height >= self.config.sea_level + 22 {
            return Biome::RockyHills;
        }

        let temp = fbm_2d(
            self.seed,
            SALT_TEMP,
            f.qx,
            f.qz,
            FbmParams::standard(1.0 / 170.0, 2),
        );
        let moist = fbm_2d(
            self.seed,
            SALT_MOIST,
            f.qx,
            f.qz,
            FbmParams::standard(1.0 / 170.0, 2),
        );

        if temp > 0.10 && moist < 0.12 {
            Biome::Desert
        } else if moist >= 0.0 {
            Biome::Forest
        } else {
            Biome::Plains
        }
    }

    /// Determines the surface block at `(wx, surface_y, wz)` for a given biome.
    pub(crate) fn surface_block_at_i64(
        &self,
        wx: i64,
        wz: i64,
        surface_y: i32,
        biome: Biome,
    ) -> BlockStateId {
        let patch = fbm_2d(
            self.seed,
            SALT_PATCH,
            wx as f64,
            wz as f64,
            FbmParams::standard(1.0 / 22.0, 2),
        );
        match biome {
            Biome::Desert => builtin::SAND,
            Biome::Ocean => {
                if patch > 0.18 {
                    builtin::GRAVEL
                } else {
                    builtin::SAND
                }
            }
            Biome::Plains | Biome::Forest => {
                if surface_y <= self.config.sea_level + 1 && patch > 0.12 {
                    builtin::SAND
                } else {
                    builtin::GRASS_BLOCK
                }
            }
            Biome::RockyHills => {
                let slope = (self.height_at_i64(wx + 1, wz) - surface_y)
                    .abs()
                    .max((self.height_at_i64(wx - 1, wz) - surface_y).abs())
                    .max((self.height_at_i64(wx, wz + 1) - surface_y).abs())
                    .max((self.height_at_i64(wx, wz - 1) - surface_y).abs());
                if slope >= 2 || surface_y >= self.config.sea_level + 24 {
                    if patch > 0.25 {
                        builtin::GRAVEL
                    } else {
                        builtin::STONE
                    }
                } else if patch > 0.10 {
                    builtin::GRAVEL
                } else {
                    builtin::GRASS_BLOCK
                }
            }
        }
    }
}

struct ColumnFields {
    qx: f64,
    qz: f64,
    ridge: f64,
    height: i32,
}

/// Bedrock roughness for `y in -63..=-60` (fading probability `0.8 -> 0.2`).
#[inline]
fn is_bedrock_rough(seed: u64, wx: i64, y: i32, wz: i64) -> bool {
    let prob = match y {
        -63 => 0.80,
        -62 => 0.60,
        -61 => 0.40,
        -60 => 0.20,
        _ => return false,
    };
    hash_to_unit_f64(hash3(seed, SALT_BEDROCK, wx, i64::from(y), wz)) < prob
}
