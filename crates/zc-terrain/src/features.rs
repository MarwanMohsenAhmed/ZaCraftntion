//! Pure world-space cave, lava-basin, ore vein, oak tree, and spawn-search helpers.
//!
//! Every feature decision is a pure function of `(seed, config, world coords)`
//! so border-crossing veins and tree canopies are byte-identical regardless of
//! whether a chunk is generated alone or inside a region in any order.

use crate::config::{Biome, TerrainStats};
use crate::noise::{
    fbm_2d, fbm_3d, grad_noise_3d, hash2, hash3, hash_to_unit_f64, lerp, mix64, smoothstep,
    FbmParams,
};
use crate::TerrainGenerator;
use zc_registry::{builtin, BlockStateId};
use zc_world::{ChunkColumn, COLUMN_AREA, MAX_Y, MIN_Y, SECTION_SIZE};

/// Lowest Y coordinate that caves may carve (leaves bedrock layer untouched).
pub(crate) const CAVE_MIN_Y: i32 = -55;
/// Deep lava fill ceiling inside open carved caves (`-55..=-53`, max 3 blocks deep).
pub(crate) const LAVA_MAX_Y: i32 = -53;

const SALT_CAVE_A: u64 = 0x4341_5645_415f_0001;
const SALT_CAVE_B: u64 = 0x4341_5645_425f_0002;
const SALT_CAVERN: u64 = 0x4341_5645_524e_0005;
const SALT_LAVA_BASIN: u64 = 0x4c41_5641_4253_0006;
const SALT_TREE_CELL: u64 = 0x5452_4545_4345_0003;
const SALT_TREE_SHAPE: u64 = 0x5452_4545_5348_0004;

/// Independent mixing salts for decorrelated sub-draws from a cell hash.
const MIX_POS: u64 = 0x243f_6a88_85a3_08d3;
const MIX_SIZE: u64 = 0x1319_8a2e_0370_7344;
const MIX_WALK: u64 = 0x9e37_79b9_7f4a_7c15;

/// Size of each 3D ore-vein lattice cell in blocks.
const ORE_CELL_SIZE: i64 = 8;

/// Size of each 2D tree jittered-grid cell in blocks.
const TREE_CELL_SIZE: i64 = 5;
/// Maximum jitter inside a `5x5` tree cell (`0..=2`), guaranteeing `>= 3` block trunk spacing.
const TREE_JITTER_RANGE: u64 = 3;

/// Neighbor offsets (8 at distance 1 + 8 cardinal/diagonal at distance 2) used for
/// coastal ocean-cave guards and beach detection.
pub(crate) const COAST_OFFSETS: [(i64, i64); 16] = [
    (0, -1),
    (0, 1),
    (-1, 0),
    (1, 0),
    (-1, -1),
    (1, -1),
    (-1, 1),
    (1, 1),
    (0, -2),
    (0, 2),
    (-2, 0),
    (2, 0),
    (-2, -2),
    (2, -2),
    (-2, 2),
    (2, 2),
];

/// Sampled 3D cave fields at a world-aligned 4-block lattice corner.
#[derive(Copy, Clone, Default)]
pub(crate) struct CaveFields {
    pub(crate) a: f64,
    pub(crate) b: f64,
    pub(crate) cavern: f64,
}

/// Evaluates the 3D cave noise fields at an exact world-space corner `(wx, wy, wz)`.
#[inline]
pub(crate) fn eval_cave_fields_corner(seed: u64, wx: i64, wy: i32, wz: i64) -> CaveFields {
    let fx = wx as f64;
    let fy = f64::from(wy) * 1.15;
    let fz = wz as f64;
    let a = fbm_3d(
        seed,
        SALT_CAVE_A,
        fx,
        fy,
        fz,
        FbmParams::standard(1.0 / 38.0, 2),
    );
    let b = fbm_3d(
        seed,
        SALT_CAVE_B,
        fx,
        fy,
        fz,
        FbmParams::standard(1.0 / 38.0, 2),
    );
    // Single-octave low-frequency cavern field for smooth vaulted chambers without micro-pinholes.
    let cavern = if wy <= 16 {
        grad_noise_3d(
            seed,
            SALT_CAVERN,
            fx * (1.0 / 46.0),
            f64::from(wy) * (1.65 / 46.0),
            fz * (1.0 / 46.0),
        )
    } else {
        -1.0
    };
    CaveFields { a, b, cavern }
}

/// Trilinearly interpolates 8 corner `CaveFields` using exact binary fractions `tx, ty, tz in {0, 0.25, 0.5, 0.75}`.
#[inline]
#[allow(clippy::too_many_arguments)]
pub(crate) fn trilerp_cave_fields(
    c000: CaveFields,
    c100: CaveFields,
    c010: CaveFields,
    c110: CaveFields,
    c001: CaveFields,
    c101: CaveFields,
    c011: CaveFields,
    c111: CaveFields,
    tx: f64,
    ty: f64,
    tz: f64,
) -> CaveFields {
    let tri = |v000, v100, v010, v110, v001, v101, v011, v111| {
        let x00 = lerp(v000, v100, tx);
        let x10 = lerp(v010, v110, tx);
        let x01 = lerp(v001, v101, tx);
        let x11 = lerp(v011, v111, tx);
        let xy0 = lerp(x00, x10, ty);
        let xy1 = lerp(x01, x11, ty);
        lerp(xy0, xy1, tz)
    };
    CaveFields {
        a: tri(
            c000.a, c100.a, c010.a, c110.a, c001.a, c101.a, c011.a, c111.a,
        ),
        b: tri(
            c000.b, c100.b, c010.b, c110.b, c001.b, c101.b, c011.b, c111.b,
        ),
        cavern: tri(
            c000.cavern,
            c100.cavern,
            c010.cavern,
            c110.cavern,
            c001.cavern,
            c101.cavern,
            c011.cavern,
            c111.cavern,
        ),
    }
}

/// Evaluates whether a cell with pre-interpolated `fields` is carved by the dual-mode cave model.
#[inline]
pub(crate) fn is_cave_carved_from_fields(
    threshold: f64,
    sea: i32,
    wy: i32,
    surface_y: i32,
    ocean_guard_y: i32,
    fields: CaveFields,
) -> bool {
    if threshold <= 0.0 || wy < CAVE_MIN_Y || wy > surface_y || wy > ocean_guard_y {
        return false;
    }

    let depth = surface_y - wy;

    // 1. Deep vaulted cheese caverns in [-54..=10] (smooth envelope peaking in [-46..-18]).
    if depth >= 10 && wy <= 10 {
        let low_env = smoothstep(-56.0, -47.0, f64::from(wy));
        let high_env = 1.0 - smoothstep(-16.0, 10.0, f64::from(wy));
        let env = low_env * high_env;
        if env > 0.05 {
            let rel = (threshold / 0.0085).clamp(0.0, 4.0);
            let cavern_cutoff = (0.52 - 0.10 * rel.min(2.5)).max(0.24) / env.max(0.25);
            if fields.cavern > cavern_cutoff {
                return true;
            }
        }
    }

    // 2. Winding spaghetti tunnels via dual-field zero-set intersection `a^2 + b^2 < thresh`.
    let mut effective_threshold = threshold;
    if depth < 10 {
        let t = f64::from(depth.max(0)) / 10.0;
        effective_threshold *= 0.20 + 0.80 * t * t;
    } else if wy > sea + 4 {
        effective_threshold *= 0.50;
    } else if wy <= -12 {
        effective_threshold *= 1.08;
    }

    (fields.a * fields.a + fields.b * fields.b) < effective_threshold
}

/// Evaluates whether world cell `(wx, wy, wz)` is carved by the pure 3D dual-mode cave model.
///
/// Uses the exact same world-aligned 4x4x4 trilinear lattice as chunk generation so
/// point queries (`find_spawn`, `tree_in_cell`) agree bit-for-bit with `generate_column`.
pub(crate) fn is_cave_carved(
    gen: &TerrainGenerator,
    wx: i64,
    wy: i32,
    wz: i64,
    surface_y: i32,
    ocean_guard_y: i32,
) -> bool {
    let threshold = gen.config().cave_threshold;
    if threshold <= 0.0 || wy < CAVE_MIN_Y || wy > surface_y || wy > ocean_guard_y {
        return false;
    }

    let x0 = wx.div_euclid(4) * 4;
    let y0 = wy.div_euclid(4) * 4;
    let z0 = wz.div_euclid(4) * 4;
    let tx = (wx.rem_euclid(4) as f64) * 0.25;
    let ty = f64::from(wy.rem_euclid(4)) * 0.25;
    let tz = (wz.rem_euclid(4) as f64) * 0.25;

    let seed = gen.seed();
    let c000 = eval_cave_fields_corner(seed, x0, y0, z0);
    let c100 = eval_cave_fields_corner(seed, x0 + 4, y0, z0);
    let c010 = eval_cave_fields_corner(seed, x0, y0 + 4, z0);
    let c110 = eval_cave_fields_corner(seed, x0 + 4, y0 + 4, z0);
    let c001 = eval_cave_fields_corner(seed, x0, y0, z0 + 4);
    let c101 = eval_cave_fields_corner(seed, x0 + 4, y0, z0 + 4);
    let c011 = eval_cave_fields_corner(seed, x0, y0 + 4, z0 + 4);
    let c111 = eval_cave_fields_corner(seed, x0 + 4, y0 + 4, z0 + 4);

    let fields = trilerp_cave_fields(c000, c100, c010, c110, c001, c101, c011, c111, tx, ty, tz);
    is_cave_carved_from_fields(
        threshold,
        gen.config().sea_level,
        wy,
        surface_y,
        ocean_guard_y,
        fields,
    )
}

/// Pure 2D magma-basin mask controlling where open deep caves (`y <= LAVA_MAX_Y`)
/// hold glowing floor lava pools versus dry deep stone floors.
#[inline]
pub(crate) fn is_lava_basin(seed: u64, wx: i64, wz: i64) -> bool {
    fbm_2d(
        seed,
        SALT_LAVA_BASIN,
        wx as f64,
        wz as f64,
        FbmParams::standard(1.0 / 64.0, 2),
    ) > -0.05
}

struct OreSpec {
    block: BlockStateId,
    salt: u64,
    min_y: i32,
    max_y: i32,
    peak_y: i32,
    base_prob: f64,
    min_size: u32,
    max_size: u32,
}

const ORE_SPECS: [OreSpec; 4] = [
    OreSpec {
        block: builtin::COAL_ORE,
        salt: 0x4f52_455f_434f_414c,
        min_y: -24,
        max_y: 120,
        peak_y: 44,
        base_prob: 0.36,
        min_size: 6,
        max_size: 11,
    },
    OreSpec {
        block: builtin::IRON_ORE,
        salt: 0x4f52_455f_4952_4f4e,
        min_y: -56,
        max_y: 64,
        peak_y: 12,
        base_prob: 0.25,
        min_size: 4,
        max_size: 7,
    },
    OreSpec {
        block: builtin::GOLD_ORE,
        salt: 0x4f52_455f_474f_4c44,
        min_y: -58,
        max_y: 20,
        peak_y: -28,
        base_prob: 0.11,
        min_size: 3,
        max_size: 5,
    },
    OreSpec {
        block: builtin::DIAMOND_ORE,
        salt: 0x4f52_455f_4449_414d,
        min_y: -58,
        max_y: -16,
        peak_y: -50,
        base_prob: 0.105,
        min_size: 2,
        max_size: 4,
    },
];

/// Computes the ocean cave ceiling from a precomputed minimum neighbor height `min_nb`.
#[inline]
pub(crate) fn ocean_cave_ceiling_from_min_nb(sea: i32, surface_y: i32, min_nb: i32) -> i32 {
    if surface_y < sea {
        // Keep at least a 5-block solid cap under ocean/lake floors.
        return surface_y - 5;
    }
    if min_nb < sea {
        (min_nb - 5).min(sea - 6)
    } else {
        surface_y
    }
}

/// Computes the maximum Y coordinate allowed to be carved in column `(wx, wz)`
/// without ever opening an ocean/lake floor or coastal wall into water.
pub(crate) fn ocean_cave_ceiling(gen: &TerrainGenerator, wx: i64, wz: i64, surface_y: i32) -> i32 {
    let sea = gen.config().sea_level;
    if surface_y < sea {
        return surface_y - 5;
    }
    let mut min_nb = surface_y;
    for &(dx, dz) in &COAST_OFFSETS {
        let h = gen.height_at_i64(wx.wrapping_add(dx), wz.wrapping_add(dz));
        if h < min_nb {
            min_nb = h;
        }
    }
    ocean_cave_ceiling_from_min_nb(sea, surface_y, min_nb)
}

/// Places all ore veins whose neighbourhood cells intersect chunk `(chunk_min_x, chunk_min_z)`.
///
/// Only replaces subterranean `builtin::STONE` (`y < surface_y`), so ores never
/// float in caves, air, or water and never alter surface biome blocks.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::similar_names
)]
pub(crate) fn place_ores_in_column(
    gen: &TerrainGenerator,
    column: &mut ChunkColumn,
    chunk_min_x: i64,
    chunk_min_z: i64,
    surface_heights: &[i32; COLUMN_AREA],
    max_surface_y: i32,
    stats: &mut TerrainStats,
) {
    let scale = gen.config().ore_abundance_scale;
    if scale <= 0.0 {
        return;
    }

    let chunk_max_x = chunk_min_x + i64::try_from(SECTION_SIZE).unwrap_or(16) - 1;
    let chunk_max_z = chunk_min_z + i64::try_from(SECTION_SIZE).unwrap_or(16) - 1;

    let cell_x_lo = (chunk_min_x - 3).div_euclid(ORE_CELL_SIZE);
    let cell_x_hi = (chunk_max_x + 3).div_euclid(ORE_CELL_SIZE);
    let cell_z_lo = (chunk_min_z - 3).div_euclid(ORE_CELL_SIZE);
    let cell_z_hi = (chunk_max_z + 3).div_euclid(ORE_CELL_SIZE);

    let seed = gen.seed();

    for spec in &ORE_SPECS {
        let top_y = spec.max_y.min(max_surface_y - 1);
        if top_y < spec.min_y {
            continue;
        }
        // Include ±3 vertical padding so veins centered slightly above `top_y`
        // (up to `spec.max_y`) that walk downward into this chunk are never clipped at chunk borders.
        let cell_y_lo = i64::from(spec.min_y).div_euclid(ORE_CELL_SIZE);
        let cell_y_hi = i64::from((top_y + 3).min(spec.max_y)).div_euclid(ORE_CELL_SIZE);

        for cy in cell_y_lo..=cell_y_hi {
            for cz in cell_z_lo..=cell_z_hi {
                for cx in cell_x_lo..=cell_x_hi {
                    let h_prob = hash3(seed, spec.salt, cx, cy, cz);
                    let h_pos = mix64(h_prob ^ MIX_POS);
                    let vy = (cy * ORE_CELL_SIZE + (h_pos & 7).cast_signed()) as i32;
                    if vy < spec.min_y || vy > spec.max_y {
                        continue;
                    }

                    // Triangular depth-band weight peaking at `spec.peak_y`.
                    let weight = depth_band_weight(vy, spec.min_y, spec.max_y, spec.peak_y);
                    let prob = (spec.base_prob * weight * scale).min(0.95);
                    if hash_to_unit_f64(h_prob) >= prob {
                        continue;
                    }

                    let vx = cx * ORE_CELL_SIZE + ((h_pos >> 8) & 7).cast_signed();
                    let vz = cz * ORE_CELL_SIZE + ((h_pos >> 16) & 7).cast_signed();
                    let h_size = mix64(h_prob ^ MIX_SIZE);
                    let span = spec.max_size - spec.min_size + 1;
                    let vein_len = spec.min_size + ((h_size as u32) % span);

                    // Deterministic isotropic 6-way random walk bounded within ±3 of (vx, vy, vz).
                    let mut bx = vx;
                    let mut by = vy;
                    let mut bz = vz;
                    let mut step_h = mix64(h_size ^ MIX_WALK);

                    for _ in 0..vein_len {
                        if bx >= chunk_min_x
                            && bx <= chunk_max_x
                            && bz >= chunk_min_z
                            && bz <= chunk_max_z
                            && by >= spec.min_y
                            && by <= spec.max_y
                            && (MIN_Y..=MAX_Y).contains(&by)
                        {
                            let lx = (bx - chunk_min_x) as usize;
                            let lz = (bz - chunk_min_z) as usize;
                            if by < surface_heights[(lz << 4) | lx] {
                                let sy = ((by - MIN_Y) as usize) >> 4;
                                let ly = ((by - MIN_Y) as usize) & 15;
                                if let Some(sec) = column.section_mut(sy) {
                                    if sec.get_block(lx, ly, lz) == builtin::STONE {
                                        sec.set_block(lx, ly, lz, spec.block);
                                        stats.stone_blocks = stats.stone_blocks.saturating_sub(1);
                                        match spec.block {
                                            builtin::COAL_ORE => stats.coal_ore_blocks += 1,
                                            builtin::IRON_ORE => stats.iron_ore_blocks += 1,
                                            builtin::GOLD_ORE => stats.gold_ore_blocks += 1,
                                            builtin::DIAMOND_ORE => stats.diamond_ore_blocks += 1,
                                            _ => {}
                                        }
                                    }
                                }
                            }
                        }

                        step_h = mix64(step_h);
                        let (dx, dy, dz) = match step_h % 6 {
                            0 => (1, 0, 0),
                            1 => (-1, 0, 0),
                            2 => (0, 1, 0),
                            3 => (0, -1, 0),
                            4 => (0, 0, 1),
                            _ => (0, 0, -1),
                        };
                        bx = (bx + dx).clamp(vx - 3, vx + 3);
                        by = (by + dy).clamp(vy - 3, vy + 3);
                        bz = (bz + dz).clamp(vz - 3, vz + 3);
                    }
                }
            }
        }
    }
}

fn depth_band_weight(y: i32, min_y: i32, max_y: i32, peak_y: i32) -> f64 {
    if y < min_y || y > max_y {
        return 0.0;
    }
    if y == peak_y {
        return 1.0;
    }
    let frac = if y < peak_y {
        f64::from(y - min_y) / f64::from((peak_y - min_y).max(1))
    } else {
        f64::from(max_y - y) / f64::from((max_y - peak_y).max(1))
    };
    0.05 + 0.95 * frac.clamp(0.0, 1.0)
}

/// Tree candidate metadata returned by pure evaluation of a `5x5` grid cell.
pub(crate) struct TreeCandidate {
    pub(crate) tx: i64,
    pub(crate) tz: i64,
    pub(crate) base_y: i32,
    pub(crate) trunk_height: i32,
    pub(crate) shape_hash: u64,
}

/// Evaluates whether tree grid cell `(gx, gz)` spawns an oak tree.
///
/// Pure function of `(seed, config, gx, gz)` — independent of loaded chunks.
#[allow(clippy::cast_possible_truncation)]
pub(crate) fn tree_in_cell(gen: &TerrainGenerator, gx: i64, gz: i64) -> Option<TreeCandidate> {
    let scale = gen.config().tree_density_scale;
    if scale <= 0.0 {
        return None;
    }

    let h_prob = hash2(gen.seed(), SALT_TREE_CELL, gx, gz);
    let h_geom = mix64(h_prob ^ MIX_POS);
    let jx = (h_geom % TREE_JITTER_RANGE).cast_signed();
    let jz = ((h_geom >> 16) % TREE_JITTER_RANGE).cast_signed();
    let tx = gx * TREE_CELL_SIZE + jx;
    let tz = gz * TREE_CELL_SIZE + jz;

    let (sy, biome) = gen.height_and_biome_i64(tx, tz);
    let base_prob = match biome {
        Biome::Forest => 0.45,
        Biome::Plains => 0.045,
        Biome::Desert | Biome::Ocean | Biome::RockyHills => return None,
    };

    let prob = (base_prob * scale).min(0.95);
    if hash_to_unit_f64(h_prob) >= prob {
        return None;
    }

    if sy <= gen.config().sea_level + 1 {
        return None;
    }

    let trunk_height = 4 + (((h_geom >> 32) % 3) as i32); // 4, 5, or 6 blocks
    if sy + trunk_height + 2 > MAX_Y {
        return None;
    }

    // Only spawn on grass/dirt surface, never on beach sand or a surface cave mouth.
    let surface_block = gen.surface_block_at_i64(tx, tz, sy, biome);
    if surface_block != builtin::GRASS_BLOCK && surface_block != builtin::DIRT {
        return None;
    }
    let ocean_guard = ocean_cave_ceiling(gen, tx, tz, sy);
    if is_cave_carved(gen, tx, sy, tz, sy, ocean_guard) {
        return None;
    }

    let shape_hash = hash2(gen.seed(), SALT_TREE_SHAPE, tx, tz);
    Some(TreeCandidate {
        tx,
        tz,
        base_y: sy,
        trunk_height,
        shape_hash,
    })
}

/// Returns `true` if any tree trunk or canopy (within +-2 blocks) covers `(wx, wz)`.
#[allow(clippy::similar_names)]
pub(crate) fn has_tree_overhang_at(gen: &TerrainGenerator, wx: i64, wz: i64) -> bool {
    let grid_x_lo = (wx - 2).div_euclid(TREE_CELL_SIZE);
    let grid_x_hi = (wx + 2).div_euclid(TREE_CELL_SIZE);
    let grid_z_lo = (wz - 2).div_euclid(TREE_CELL_SIZE);
    let grid_z_hi = (wz + 2).div_euclid(TREE_CELL_SIZE);
    for gz in grid_z_lo..=grid_z_hi {
        for gx in grid_x_lo..=grid_x_hi {
            if let Some(tree) = tree_in_cell(gen, gx, gz) {
                if (tree.tx - wx).abs() <= 2 && (tree.tz - wz).abs() <= 2 {
                    return true;
                }
            }
        }
    }
    false
}

/// Places all oak trees whose canopy or trunk overlaps chunk `(chunk_min_x, chunk_min_z)`.
#[allow(
    clippy::too_many_lines,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::similar_names
)]
pub(crate) fn place_trees_in_column(
    gen: &TerrainGenerator,
    column: &mut ChunkColumn,
    chunk_min_x: i64,
    chunk_min_z: i64,
    stats: &mut TerrainStats,
) {
    if gen.config().tree_density_scale <= 0.0 {
        return;
    }

    let chunk_max_x = chunk_min_x + i64::try_from(SECTION_SIZE).unwrap_or(16) - 1;
    let chunk_max_z = chunk_min_z + i64::try_from(SECTION_SIZE).unwrap_or(16) - 1;

    // Max oak canopy radius is 2 blocks, so evaluate all grid cells within ±2 blocks.
    let grid_x_lo = (chunk_min_x - 2).div_euclid(TREE_CELL_SIZE);
    let grid_x_hi = (chunk_max_x + 2).div_euclid(TREE_CELL_SIZE);
    let grid_z_lo = (chunk_min_z - 2).div_euclid(TREE_CELL_SIZE);
    let grid_z_hi = (chunk_max_z + 2).div_euclid(TREE_CELL_SIZE);

    for gz in grid_z_lo..=grid_z_hi {
        for gx in grid_x_lo..=grid_x_hi {
            let Some(tree) = tree_in_cell(gen, gx, gz) else {
                continue;
            };

            let origin_in_chunk = tree.tx >= chunk_min_x
                && tree.tx <= chunk_max_x
                && tree.tz >= chunk_min_z
                && tree.tz <= chunk_max_z;
            if origin_in_chunk {
                stats.trees_placed += 1;
                // Turn grass directly under the trunk into dirt (Minecraft oak behaviour).
                let lx = (tree.tx - chunk_min_x) as usize;
                let lz = (tree.tz - chunk_min_z) as usize;
                if (MIN_Y..=MAX_Y).contains(&tree.base_y) {
                    let sy = ((tree.base_y - MIN_Y) as usize) >> 4;
                    let ly = ((tree.base_y - MIN_Y) as usize) & 15;
                    if let Some(sec) = column.section_mut(sy) {
                        if sec.get_block(lx, ly, lz) == builtin::GRASS_BLOCK {
                            sec.set_block(lx, ly, lz, builtin::DIRT);
                        }
                    }
                }
            }

            let top_y = tree.base_y + tree.trunk_height;

            // Canopy: 4 layers (Minecraft oak style).
            for dy in -2..=1 {
                let y = top_y + dy;
                if !(MIN_Y..=MAX_Y).contains(&y) {
                    continue;
                }
                let radius: i64 = if dy <= -1 { 2 } else { 1 };
                for dz in -radius..=radius {
                    let bz = tree.tz + dz;
                    if bz < chunk_min_z || bz > chunk_max_z {
                        continue;
                    }
                    for dx in -radius..=radius {
                        let bx = tree.tx + dx;
                        if bx < chunk_min_x || bx > chunk_max_x {
                            continue;
                        }

                        // Skip trunk column except top cap above trunk.
                        if dx == 0 && dz == 0 && dy <= 0 {
                            continue;
                        }

                        // Shape trimming on corners for natural oak silhouette.
                        if dy == 1 && dx.abs() + dz.abs() > 1 {
                            continue;
                        }
                        if radius == 2 && dx.abs() == 2 && dz.abs() == 2 {
                            let bit = ((dx + 2) * 5 + (dz + 2) + i64::from(dy + 2) * 17) as u64;
                            let trim_hash = mix64(tree.shape_hash ^ bit);
                            let trim_threshold = if dy == -1 { 3 } else { 2 }; // out of 4
                            if (trim_hash & 3) < trim_threshold {
                                continue;
                            }
                        } else if dy == 0 && dx.abs() == 1 && dz.abs() == 1 {
                            let bit = ((dx + 1) * 3 + (dz + 1)) as u64;
                            let trim_hash = mix64(tree.shape_hash ^ (bit + 31));
                            if (trim_hash & 1) == 0 {
                                continue;
                            }
                        }

                        let lx = (bx - chunk_min_x) as usize;
                        let lz = (bz - chunk_min_z) as usize;
                        let sy = ((y - MIN_Y) as usize) >> 4;
                        let ly = ((y - MIN_Y) as usize) & 15;
                        if let Some(sec) = column.section_mut(sy) {
                            // Leaves replace AIR only; never overwrite terrain or logs.
                            if sec.get_block(lx, ly, lz).is_air() {
                                sec.set_block(lx, ly, lz, builtin::OAK_LEAVES);
                                stats.tree_blocks += 1;
                            }
                        }
                    }
                }
            }

            // Trunk: OAK_LOG from base_y + 1 ..= top_y.
            if origin_in_chunk {
                let lx = (tree.tx - chunk_min_x) as usize;
                let lz = (tree.tz - chunk_min_z) as usize;
                for y in (tree.base_y + 1)..=top_y {
                    if !(MIN_Y..=MAX_Y).contains(&y) {
                        continue;
                    }
                    let sy = ((y - MIN_Y) as usize) >> 4;
                    let ly = ((y - MIN_Y) as usize) & 15;
                    if let Some(sec) = column.section_mut(sy) {
                        let cur = sec.get_block(lx, ly, lz);
                        if cur.is_air() {
                            sec.set_block(lx, ly, lz, builtin::OAK_LOG);
                            stats.tree_blocks += 1;
                        } else if cur == builtin::OAK_LEAVES {
                            sec.set_block(lx, ly, lz, builtin::OAK_LOG);
                        }
                    }
                }
            }
        }
    }
}
