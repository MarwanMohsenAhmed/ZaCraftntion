//! Deterministic pure-function procedural terrain generator for the `ZaCraftntion` engine.
//!
//! Every generation decision is a pure function of `(seed, config, world coords)`.
//! Generating any chunk alone produces byte-identical blocks and heightmaps to
//! generating it inside any region in any order.
//!
//! `zc-terrain` writes blocks and heightmaps only; it does **not** compute light.
//! Callers invoke `zc_lighting::LightEngine::relight_chunks` after inserting
//! generated chunks into `World`.
//!
//! # Example
//!
//! ```
//! use zc_registry::Registry;
//! use zc_terrain::{TerrainConfig, TerrainGenerator};
//! use zc_world::{ChunkPos, World};
//!
//! let registry = Registry::builtin();
//! let gen = TerrainGenerator::new(0x5A43_5232_2026_0001, TerrainConfig::default());
//! let spawn = gen.find_spawn();
//! assert!(spawn.y > gen.config().sea_level);
//!
//! let mut world = World::new();
//! let chunks = [ChunkPos::new(0, 0), ChunkPos::new(1, 0)];
//! let stats = gen.generate_region(&mut world, &registry, &chunks);
//! assert_eq!(stats.chunks_generated, 2);
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]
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
    eval_cave_fields_corner, has_tree_overhang_at, is_cave_carved, is_cave_carved_from_fields,
    is_lava_basin, ocean_cave_ceiling, ocean_cave_ceiling_from_min_nb, place_ores_in_column,
    place_trees_in_column, trilerp_cave_fields, CaveFields, CAVE_MIN_Y, COAST_OFFSETS, LAVA_MAX_Y,
};
use noise::{fbm_2d, grad_noise_3d, hash2, hash3, hash_to_unit_f64, lerp, smoothstep, FbmParams};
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

/// Padded 2D height grid side (`16 + 2 * 2 = 20`) covering a chunk plus a 2-block halo.
const HALO: usize = 2;
const PADDED_SIZE: usize = SECTION_SIZE + 2 * HALO;
const PADDED_AREA: usize = PADDED_SIZE * PADDED_SIZE;

/// 4x4x4 lattice corners per horizontal chunk slice (`16 / 4 + 1 = 5`).
const GRID_SIDE: usize = 5;
const GRID_AREA: usize = GRID_SIDE * GRID_SIDE;

/// Pure, reusable procedural terrain generator parameterized by seed and config.
///
/// Holds no `World` reference and performs no interior mutation, so the same
/// instance can generate chunks in any order or across worker threads via
/// [`Self::generate_column`].
#[derive(Clone, Debug, PartialEq)]
pub struct TerrainGenerator {
    seed: u64,
    config: TerrainConfig,
}

impl TerrainGenerator {
    /// Constructs a new `TerrainGenerator` with `config` sanitized to valid bounds.
    #[must_use]
    pub fn new(seed: u64, config: TerrainConfig) -> Self {
        Self {
            seed,
            config: config.sanitized(),
        }
    }

    /// Returns the world generation seed.
    #[must_use]
    pub const fn seed(&self) -> u64 {
        self.seed
    }

    /// Returns the active (sanitized) terrain configuration.
    #[must_use]
    pub const fn config(&self) -> TerrainConfig {
        self.config
    }

    /// Pure surface height query at world `(x, z)` before trees and cave mouths.
    #[must_use]
    pub fn height_at(&self, x: i32, z: i32) -> i32 {
        self.height_at_i64(i64::from(x), i64::from(z))
    }

    /// Pure biome classification at world `(x, z)`.
    #[must_use]
    pub fn biome_at(&self, x: i32, z: i32) -> Biome {
        self.biome_at_i64(i64::from(x), i64::from(z))
    }

    /// Deterministically searches outward from origin `(0, 0)` for a safe spawn position.
    ///
    /// Returns the air `BlockPos` directly above a solid, dry, gentle-slope land
    /// surface (above sea level, not carved by a cave mouth, and not occupied by a
    /// tree trunk). If no dry land exists within radius 2048 (e.g. a fully flooded
    /// custom config), falls back to `(0, max(height(0, 0), sea_level) + 1, 0)`.
    #[must_use]
    pub fn find_spawn(&self) -> BlockPos {
        // Pass 1: prefer Plains/Forest with gentle slope (<= 2) on a 4-block spiral out to radius 512.
        if let Some(pos) = self.search_spawn_spiral(512, 4, true, 2) {
            return pos;
        }
        // Pass 2: accept any land biome with gentle slope (<= 3) out to radius 1024.
        if let Some(pos) = self.search_spawn_spiral(1024, 4, false, 3) {
            return pos;
        }
        // Pass 3: accept any dry land biome with any slope out to radius 2048.
        if let Some(pos) = self.search_spawn_spiral(2048, 8, false, i32::MAX) {
            return pos;
        }
        // Fallback when no dry land exists within 2048 blocks (e.g. flooded custom config).
        let sy = self.height_at(0, 0).max(self.config.sea_level);
        BlockPos::new(0, (sy + 1).min(MAX_Y - 1), 0)
    }

    fn search_spawn_spiral(
        &self,
        max_radius: i32,
        step: i32,
        prefer_temperate: bool,
        max_slope: i32,
    ) -> Option<BlockPos> {
        let sea = self.config.sea_level;

        let check = |x: i32, z: i32| -> Option<BlockPos> {
            let wx = i64::from(x);
            let wz = i64::from(z);
            let (sy, biome) = self.height_and_biome_i64(wx, wz);
            if sy <= sea + 1 || sy >= MAX_Y - 3 {
                return None;
            }
            if prefer_temperate && !matches!(biome, Biome::Plains | Biome::Forest) {
                return None;
            }
            if biome == Biome::Ocean {
                return None;
            }
            if max_slope < i32::MAX {
                let slope = (self.height_at_i64(wx + 1, wz) - sy)
                    .abs()
                    .max((self.height_at_i64(wx - 1, wz) - sy).abs())
                    .max((self.height_at_i64(wx, wz + 1) - sy).abs())
                    .max((self.height_at_i64(wx, wz - 1) - sy).abs());
                if slope > max_slope {
                    return None;
                }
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

    /// Generates a single `ChunkColumn` offline with heightmaps computed, without
    /// requiring mutable access to a `World`.
    ///
    /// Designed for parallel chunk-streaming workers: call `generate_column` on
    /// background threads, then insert the returned `ChunkColumn` into `World`
    /// on the owner thread and mark it dirty (followed by `zc-lighting`).
    #[must_use]
    #[allow(
        clippy::too_many_lines,
        clippy::cast_sign_loss,
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap
    )]
    pub fn generate_column(
        &self,
        registry: &Registry,
        pos: ChunkPos,
    ) -> (ChunkColumn, TerrainStats) {
        let mut column = ChunkColumn::new();
        let mut stats = TerrainStats {
            chunks_generated: 1,
            ..TerrainStats::default()
        };

        let sec_i64 = i64::try_from(SECTION_SIZE).unwrap_or(16);
        let chunk_min_x = i64::from(pos.x) * sec_i64;
        let chunk_min_z = i64::from(pos.z) * sec_i64;
        let sea = self.config.sea_level;

        // 1. Precompute 20x20 padded height grid + 16x16 per-column metadata once per chunk.
        let mut padded_heights = [MIN_Y; PADDED_AREA];
        let mut biomes = [Biome::Plains; COLUMN_AREA];
        let mut surface_heights = [MIN_Y; COLUMN_AREA];
        let mut ocean_guards = [MIN_Y; COLUMN_AREA];
        let mut soil_depths = [2i32; COLUMN_AREA];
        let mut surface_blocks = [builtin::STONE; COLUMN_AREA];
        let mut subsoil_blocks = [builtin::STONE; COLUMN_AREA];
        let mut max_surface_y = MIN_Y;

        for pz in 0..PADDED_SIZE {
            let wz =
                chunk_min_z + i64::try_from(pz).unwrap_or(0) - i64::try_from(HALO).unwrap_or(2);
            for px in 0..PADDED_SIZE {
                let wx =
                    chunk_min_x + i64::try_from(px).unwrap_or(0) - i64::try_from(HALO).unwrap_or(2);
                let fields = self.sample_column_fields(wx, wz);
                padded_heights[pz * PADDED_SIZE + px] = fields.height;
                if (HALO..HALO + SECTION_SIZE).contains(&px)
                    && (HALO..HALO + SECTION_SIZE).contains(&pz)
                {
                    let lx = px - HALO;
                    let lz = pz - HALO;
                    let idx = (lz << 4) | lx;
                    surface_heights[idx] = fields.height;
                    biomes[idx] = self.classify_biome(&fields);
                    if fields.height > max_surface_y {
                        max_surface_y = fields.height;
                    }
                }
            }
        }

        let mut max_cave_y = MIN_Y;
        for lz in 0..SECTION_SIZE {
            let wz = chunk_min_z + i64::try_from(lz).unwrap_or(0);
            let pz = lz + HALO;
            for lx in 0..SECTION_SIZE {
                let wx = chunk_min_x + i64::try_from(lx).unwrap_or(0);
                let px = lx + HALO;
                let col_idx = (lz << 4) | lx;
                let surface_y = surface_heights[col_idx];
                let biome = biomes[col_idx];

                let mut min_nb = surface_y;
                for &(dx, dz) in &COAST_OFFSETS {
                    let nx = usize::try_from(i64::try_from(px).unwrap_or(0) + dx).unwrap_or(0);
                    let nz = usize::try_from(i64::try_from(pz).unwrap_or(0) + dz).unwrap_or(0);
                    let nh = padded_heights[nz * PADDED_SIZE + nx];
                    if nh < min_nb {
                        min_nb = nh;
                    }
                }
                let slope = (padded_heights[pz * PADDED_SIZE + (px + 1)] - surface_y)
                    .abs()
                    .max((padded_heights[pz * PADDED_SIZE + (px - 1)] - surface_y).abs())
                    .max((padded_heights[(pz + 1) * PADDED_SIZE + px] - surface_y).abs())
                    .max((padded_heights[(pz - 1) * PADDED_SIZE + px] - surface_y).abs());

                let og = ocean_cave_ceiling_from_min_nb(sea, surface_y, min_nb);
                ocean_guards[col_idx] = og;
                let col_cave_top = surface_y.min(og);
                if col_cave_top > max_cave_y {
                    max_cave_y = col_cave_top;
                }

                soil_depths[col_idx] = match biome {
                    Biome::Desert => 3 + ((hash2(self.seed, SALT_SOIL_DEPTH, wx, wz) & 1) as i32),
                    Biome::Ocean => 3,
                    Biome::RockyHills => 2,
                    Biome::Plains | Biome::Forest => {
                        2 + ((hash2(self.seed, SALT_SOIL_DEPTH, wx, wz) % 3) as i32)
                    }
                };
                let sb =
                    self.surface_block_with_context(wx, wz, surface_y, biome, slope, min_nb < sea);
                surface_blocks[col_idx] = sb;
                subsoil_blocks[col_idx] = match sb {
                    builtin::GRASS_BLOCK => builtin::DIRT,
                    builtin::SAND => builtin::SAND,
                    builtin::GRAVEL => builtin::GRAVEL,
                    _ => builtin::STONE,
                };
            }
        }

        // 2. Evaluate 3D caves + underground gravel on a world-aligned 4x4x4 sliding slab
        //    (bit-for-bit identical to point queries; ~30x fewer 3D noise calls; 8 KiB bitset).
        let mut carved_bits = [0u64; COLUMN_AREA * 4];
        let mut ug_gravel_bits = [0u64; COLUMN_AREA * 4];

        let cave_thresh = self.config.cave_threshold;
        let max_eval_y = max_cave_y.max(40).min(max_surface_y);

        if max_eval_y >= CAVE_MIN_Y {
            let min_slab_y = (CAVE_MIN_Y - MIN_Y).div_euclid(4) as usize;
            let max_slab_y = (max_eval_y - MIN_Y).div_euclid(4) as usize;

            let mut cave_lo = [CaveFields::default(); GRID_AREA];
            let mut cave_hi = [CaveFields::default(); GRID_AREA];
            let mut grav_lo = [0.0f64; GRID_AREA];
            let mut grav_hi = [0.0f64; GRID_AREA];

            let eval_slab = |slab_idx: usize,
                             cave_out: &mut [CaveFields; GRID_AREA],
                             grav_out: &mut [f64; GRID_AREA]| {
                let wy = MIN_Y + (slab_idx as i32) * 4;
                let need_cave = cave_thresh > 0.0 && wy <= max_cave_y + 4;
                let need_grav = (-44..=44).contains(&wy);
                for gz in 0..GRID_SIDE {
                    let wz = chunk_min_z + (gz as i64) * 4;
                    for gx in 0..GRID_SIDE {
                        let wx = chunk_min_x + (gx as i64) * 4;
                        let gi = gz * GRID_SIDE + gx;
                        if need_cave {
                            cave_out[gi] = eval_cave_fields_corner(self.seed, wx, wy, wz);
                        }
                        if need_grav {
                            grav_out[gi] = grad_noise_3d(
                                self.seed,
                                SALT_UG_GRAVEL,
                                (wx as f64) * (1.0 / 18.0),
                                f64::from(wy) * (1.0 / 18.0),
                                (wz as f64) * (1.0 / 18.0),
                            );
                        }
                    }
                }
            };

            eval_slab(min_slab_y, &mut cave_lo, &mut grav_lo);

            for slab in min_slab_y..=max_slab_y {
                eval_slab(slab + 1, &mut cave_hi, &mut grav_hi);
                let y_base = MIN_Y + (slab as i32) * 4;
                let do_cave = cave_thresh > 0.0 && y_base <= max_cave_y;
                let do_grav = y_base <= 40 && y_base + 3 >= -40;

                for sub_y in 0..4i32 {
                    let y = y_base + sub_y;
                    if y < CAVE_MIN_Y || y > max_surface_y {
                        continue;
                    }
                    let yi = (y - MIN_Y) as usize;
                    let word = yi >> 6;
                    let mask = 1u64 << (yi & 63);
                    let ty = f64::from(sub_y) * 0.25;
                    let grav_y_ok = do_grav && (-40..=40).contains(&y);

                    for gz in 0..4usize {
                        for sub_z in 0..4usize {
                            let lz = gz * 4 + sub_z;
                            let tz = (sub_z as f64) * 0.25;
                            for gx in 0..4usize {
                                let i00 = gz * GRID_SIDE + gx;
                                let i10 = i00 + 1;
                                let i01 = i00 + GRID_SIDE;
                                let i11 = i01 + 1;

                                for sub_x in 0..4usize {
                                    let lx = gx * 4 + sub_x;
                                    let col_idx = (lz << 4) | lx;
                                    let sy_col = surface_heights[col_idx];
                                    if y > sy_col {
                                        continue;
                                    }
                                    let tx = (sub_x as f64) * 0.25;

                                    if do_cave && y <= ocean_guards[col_idx] {
                                        let cf = trilerp_cave_fields(
                                            cave_lo[i00],
                                            cave_lo[i10],
                                            cave_hi[i00],
                                            cave_hi[i10],
                                            cave_lo[i01],
                                            cave_lo[i11],
                                            cave_hi[i01],
                                            cave_hi[i11],
                                            tx,
                                            ty,
                                            tz,
                                        );
                                        if is_cave_carved_from_fields(
                                            cave_thresh,
                                            sea,
                                            y,
                                            sy_col,
                                            ocean_guards[col_idx],
                                            cf,
                                        ) {
                                            carved_bits[col_idx * 4 + word] |= mask;
                                            continue;
                                        }
                                    }

                                    if grav_y_ok && y <= sy_col - soil_depths[col_idx] {
                                        let g00 = lerp(grav_lo[i00], grav_lo[i10], tx);
                                        let g10 = lerp(grav_hi[i00], grav_hi[i10], tx);
                                        let g01 = lerp(grav_lo[i01], grav_lo[i11], tx);
                                        let g11 = lerp(grav_hi[i01], grav_hi[i11], tx);
                                        let gxy0 = lerp(g00, g10, ty);
                                        let gxy1 = lerp(g01, g11, ty);
                                        if lerp(gxy0, gxy1, tz) > 0.62 {
                                            ug_gravel_bits[col_idx * 4 + word] |= mask;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                cave_lo = cave_hi;
                grav_lo = grav_hi;
            }
        }

        // 3. Per-column floating-sand support + open-air deep lava pool pass + block emission.
        let mut lava_bits = [0u8; COLUMN_AREA]; // bits 0..3 correspond to y = -55, -54, -53

        for lz in 0..SECTION_SIZE {
            let wz = chunk_min_z + i64::try_from(lz).unwrap_or(0);
            for lx in 0..SECTION_SIZE {
                let wx = chunk_min_x + i64::try_from(lx).unwrap_or(0);
                let col_idx = (lz << 4) | lx;
                let surface_y = surface_heights[col_idx];
                let surface_block = surface_blocks[col_idx];

                // Prevent floating surface SAND/GRAVEL directly above a carved cave cell.
                if (surface_block == builtin::SAND || surface_block == builtin::GRAVEL)
                    && surface_y > MIN_Y
                {
                    let s_yi = (surface_y - MIN_Y) as usize;
                    let s_carved =
                        (carved_bits[col_idx * 4 + (s_yi >> 6)] & (1u64 << (s_yi & 63))) != 0;
                    let b_yi = s_yi - 1;
                    let b_carved =
                        (carved_bits[col_idx * 4 + (b_yi >> 6)] & (1u64 << (b_yi & 63))) != 0;
                    if !s_carved && b_carved {
                        carved_bits[col_idx * 4 + (b_yi >> 6)] &= !(1u64 << (b_yi & 63));
                    }
                }

                // Principled open-air deep lava pools (`y in -55..=-53`):
                // only fill carved cells contiguously below open cave air at `y = -52`
                // inside a magma basin. Guarantees 0% buried lava and max depth 3.
                let air_above_y = LAVA_MAX_Y + 1;
                if air_above_y <= surface_y.min(ocean_guards[col_idx]) {
                    let air_yi = (air_above_y - MIN_Y) as usize;
                    let has_open_air =
                        (carved_bits[col_idx * 4 + (air_yi >> 6)] & (1u64 << (air_yi & 63))) != 0;
                    if has_open_air && is_lava_basin(self.seed, wx, wz) {
                        for y in (CAVE_MIN_Y..=LAVA_MAX_Y).rev() {
                            let yi = (y - MIN_Y) as usize;
                            let is_carved =
                                (carved_bits[col_idx * 4 + (yi >> 6)] & (1u64 << (yi & 63))) != 0;
                            if is_carved {
                                lava_bits[col_idx] |= 1u8 << ((y - CAVE_MIN_Y) as u32);
                            } else {
                                break;
                            }
                        }
                    }
                }
            }
        }

        // Emit blocks section-by-section in YZX order (borrowing each ChunkSection once).
        let max_fill_y = max_surface_y.max(sea);
        let max_sy = ((max_fill_y - MIN_Y) as usize) >> 4;
        for sy in 0..=max_sy {
            let Some(sec) = column.section_mut(sy) else {
                continue;
            };
            let sec_y0 = MIN_Y + (sy as i32) * 16;
            for ly in 0..SECTION_SIZE {
                let y = sec_y0 + (ly as i32);
                if y > max_fill_y {
                    break;
                }
                let yi = (y - MIN_Y) as usize;
                let word = yi >> 6;
                let mask = 1u64 << (yi & 63);
                let prev_word = yi.saturating_sub(1) >> 6;
                let prev_mask = 1u64 << (yi.saturating_sub(1) & 63);
                let is_bedrock_band = y <= MIN_Y + 4;
                let is_lava_band = (CAVE_MIN_Y..=LAVA_MAX_Y).contains(&y);
                let lava_bit = if is_lava_band {
                    1u8 << ((y - CAVE_MIN_Y) as u32)
                } else {
                    0
                };

                for lz in 0..SECTION_SIZE {
                    let wz = chunk_min_z + (lz as i64);
                    for lx in 0..SECTION_SIZE {
                        let col_idx = (lz << 4) | lx;
                        let surface_y = surface_heights[col_idx];
                        let top_fill_y = surface_y.max(sea);
                        if y > top_fill_y {
                            continue;
                        }
                        let wx = chunk_min_x + (lx as i64);

                        let block = if y == MIN_Y
                            || (is_bedrock_band && is_bedrock_rough(self.seed, wx, y, wz))
                        {
                            stats.stone_blocks += 1;
                            builtin::BEDROCK
                        } else if y > surface_y {
                            stats.water_blocks += 1;
                            builtin::WATER
                        } else if (carved_bits[col_idx * 4 + word] & mask) != 0 {
                            if is_lava_band && (lava_bits[col_idx] & lava_bit) != 0 {
                                stats.lava_blocks += 1;
                                builtin::LAVA
                            } else {
                                stats.carved_cave_air += 1;
                                continue;
                            }
                        } else if y == surface_y {
                            let sb = surface_blocks[col_idx];
                            if sb == builtin::STONE {
                                stats.stone_blocks += 1;
                            } else {
                                stats.surface_blocks += 1;
                            }
                            sb
                        } else if y > surface_y - soil_depths[col_idx] {
                            let sub = subsoil_blocks[col_idx];
                            let below_open =
                                yi > 0 && (carved_bits[col_idx * 4 + prev_word] & prev_mask) != 0;
                            let chosen =
                                if below_open && (sub == builtin::SAND || sub == builtin::GRAVEL) {
                                    builtin::STONE
                                } else {
                                    sub
                                };
                            if chosen == builtin::STONE {
                                stats.stone_blocks += 1;
                            } else {
                                stats.surface_blocks += 1;
                            }
                            chosen
                        } else if (ug_gravel_bits[col_idx * 4 + word] & mask) != 0
                            && !(yi > 0 && (carved_bits[col_idx * 4 + prev_word] & prev_mask) != 0)
                        {
                            stats.stone_blocks += 1;
                            builtin::GRAVEL
                        } else {
                            stats.stone_blocks += 1;
                            builtin::STONE
                        };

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
        (column, stats)
    }

    /// Generates a single chunk column offline, inserts it into `world` (replacing
    /// any existing column at `pos`), recomputes heightmaps, and marks the chunk
    /// dirty for meshing.
    ///
    /// Does **not** compute lighting. Callers should run
    /// `LightEngine::relight_chunks` afterwards (including loaded neighbours when
    /// cross-chunk light seams matter).
    pub fn generate_chunk(
        &self,
        world: &mut World,
        registry: &Registry,
        pos: ChunkPos,
    ) -> TerrainStats {
        let (column, stats) = self.generate_column(registry, pos);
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

    pub(crate) fn height_and_biome_i64(&self, wx: i64, wz: i64) -> (i32, Biome) {
        let f = self.sample_column_fields(wx, wz);
        (f.height, self.classify_biome(&f))
    }

    #[allow(clippy::cast_possible_truncation)] // clamped to MIN_SURFACE_Y..=MAX_SURFACE_Y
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
        let land_base = (sea - 1.0) + land_factor * (base - (sea - 1.0));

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
        let sea = self.config.sea_level;
        if f.height < sea {
            return Biome::Ocean;
        }
        // Require elevated terrain for ridge-triggered RockyHills so rocky peaks never
        // spawn flat at sea level directly against Ocean coastlines.
        if (f.ridge > 0.23 && f.height >= sea + 6) || f.height >= sea + 22 {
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

    /// Determines the surface block at `(wx, surface_y, wz)` for a given biome using
    /// point queries (used by `tree_in_cell` outside the chunk halo cache).
    pub(crate) fn surface_block_at_i64(
        &self,
        wx: i64,
        wz: i64,
        surface_y: i32,
        biome: Biome,
    ) -> BlockStateId {
        let sea = self.config.sea_level;
        let is_coastal = if matches!(biome, Biome::Plains | Biome::Forest) && surface_y <= sea + 2 {
            COAST_OFFSETS
                .iter()
                .any(|&(dx, dz)| self.height_at_i64(wx.wrapping_add(dx), wz.wrapping_add(dz)) < sea)
        } else {
            false
        };
        let slope = if biome == Biome::RockyHills {
            (self.height_at_i64(wx + 1, wz) - surface_y)
                .abs()
                .max((self.height_at_i64(wx - 1, wz) - surface_y).abs())
                .max((self.height_at_i64(wx, wz + 1) - surface_y).abs())
                .max((self.height_at_i64(wx, wz - 1) - surface_y).abs())
        } else {
            0
        };
        self.surface_block_with_context(wx, wz, surface_y, biome, slope, is_coastal)
    }

    fn surface_block_with_context(
        &self,
        wx: i64,
        wz: i64,
        surface_y: i32,
        biome: Biome,
        slope: i32,
        is_coastal: bool,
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
                if is_coastal && surface_y <= self.config.sea_level + 2 && patch > -0.25 {
                    builtin::SAND
                } else {
                    builtin::GRASS_BLOCK
                }
            }
            Biome::RockyHills => {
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
