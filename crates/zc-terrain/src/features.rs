//! Pure world-space cave, ore vein, oak tree, and spawn-search helpers.
//!
//! Every feature decision is a pure function of `(seed, config, world coords)`
//! so border-crossing veins and tree canopies are byte-identical regardless of
//! whether a chunk is generated alone or inside a region in any order.

use crate::config::{Biome, TerrainStats};
use crate::noise::{fbm_3d, hash2, hash3, hash_to_unit_f64, mix64, FbmParams};
use crate::TerrainGenerator;
use zc_registry::{builtin, BlockStateId};
use zc_world::{ChunkColumn, COLUMN_AREA, MAX_Y, MIN_Y, SECTION_SIZE};

/// Lowest Y coordinate that caves may carve (leaves bedrock layer untouched).
pub(crate) const CAVE_MIN_Y: i32 = -55;
/// Deep lava fill ceiling inside carved caves (strictly below `y = -45`).
pub(crate) const LAVA_MAX_Y: i32 = -48;

const SALT_CAVE_A: u64 = 0x4341_5645_415f_0001;
const SALT_CAVE_B: u64 = 0x4341_5645_425f_0002;
const SALT_TREE_CELL: u64 = 0x5452_4545_4345_0003;
const SALT_TREE_SHAPE: u64 = 0x5452_4545_5348_0004;

/// Size of each 3D ore-vein lattice cell in blocks.
const ORE_CELL_SIZE: i64 = 8;

/// Size of each 2D tree jittered-grid cell in blocks.
const TREE_CELL_SIZE: i64 = 5;
/// Maximum jitter inside a `5x5` tree cell (`0..=2`), guaranteeing `>= 3` block trunk spacing.
const TREE_JITTER_RANGE: i64 = 3;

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
        min_y: -32,
        max_y: 120,
        peak_y: 40,
        base_prob: 0.42,
        min_size: 6,
        max_size: 12,
    },
    OreSpec {
        block: builtin::IRON_ORE,
        salt: 0x4f52_455f_4952_4f4e,
        min_y: -56,
        max_y: 64,
        peak_y: 8,
        base_prob: 0.30,
        min_size: 4,
        max_size: 8,
    },
    OreSpec {
        block: builtin::GOLD_ORE,
        salt: 0x4f52_455f_474f_4c44,
        min_y: -58,
        max_y: 24,
        peak_y: -24,
        base_prob: 0.14,
        min_size: 3,
        max_size: 6,
    },
    OreSpec {
        block: builtin::DIAMOND_ORE,
        salt: 0x4f52_455f_4449_414d,
        min_y: -58,
        max_y: -1,
        peak_y: -48,
        base_prob: 0.085,
        min_size: 2,
        max_size: 5,
    },
];

/// Evaluates whether world cell `(wx, wy, wz)` is carved by the pure 3D cave model.
#[inline]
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

    // Taper threshold near the surface so only strong tunnels break through as rare cave mouths.
    let depth = surface_y - wy;
    let effective_threshold = if depth < 8 {
        let t = f64::from(depth.max(0)) / 8.0;
        threshold * (0.28 + 0.72 * t * t)
    } else {
        threshold
    };

    let fx = wx as f64;
    let fy = f64::from(wy) * 1.25; // Slight vertical squeeze for walkable tunnel heights.
    let fz = wz as f64;

    let a = fbm_3d(
        gen.seed(),
        SALT_CAVE_A,
        fx,
        fy,
        fz,
        FbmParams::standard(1.0 / 34.0, 2),
    );
    let a2 = a * a;
    // Exact short-circuit: since b^2 >= 0, a^2 >= threshold guarantees a^2 + b^2 >= threshold.
    if a2 >= effective_threshold {
        return false;
    }
    let b = fbm_3d(
        gen.seed(),
        SALT_CAVE_B,
        fx,
        fy,
        fz,
        FbmParams::standard(1.0 / 34.0, 2),
    );

    (a2 + b * b) < effective_threshold
}

/// Computes the maximum Y coordinate allowed to be carved in column `(wx, wz)`
/// without ever opening an ocean/lake floor into an air pocket under water.
pub(crate) fn ocean_cave_ceiling(gen: &TerrainGenerator, wx: i64, wz: i64, surface_y: i32) -> i32 {
    let sea = gen.config().sea_level;
    if surface_y < sea {
        // Keep at least a 5-block solid cap under ocean/lake floors.
        return surface_y - 5;
    }
    // Check nearby cardinal points at distance 2 to stop sideways cave breaches into oceans.
    let h_n = gen.height_at_i64(wx, wz.wrapping_sub(2));
    let h_s = gen.height_at_i64(wx, wz.wrapping_add(2));
    let h_w = gen.height_at_i64(wx.wrapping_sub(2), wz);
    let h_e = gen.height_at_i64(wx.wrapping_add(2), wz);
    let min_nb = h_n.min(h_s).min(h_w).min(h_e);
    if min_nb < sea {
        (min_nb - 5).min(sea - 6)
    } else {
        surface_y
    }
}

/// Places all ore veins whose neighbourhood cells intersect chunk `(chunk_min_x, chunk_min_z)`.
///
/// Only replaces subterranean `builtin::STONE` (`y < surface_y`), so ores never
/// float in caves, air, or water and never alter surface biome blocks.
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

    let chunk_max_x = chunk_min_x + (SECTION_SIZE as i64) - 1;
    let chunk_max_z = chunk_min_z + (SECTION_SIZE as i64) - 1;

    let min_cx = (chunk_min_x - 3).div_euclid(ORE_CELL_SIZE);
    let max_cx = (chunk_max_x + 3).div_euclid(ORE_CELL_SIZE);
    let min_cz = (chunk_min_z - 3).div_euclid(ORE_CELL_SIZE);
    let max_cz = (chunk_max_z + 3).div_euclid(ORE_CELL_SIZE);

    let seed = gen.seed();

    for spec in &ORE_SPECS {
        let top_y = spec.max_y.min(max_surface_y - 1);
        if top_y < spec.min_y {
            continue;
        }
        let min_cy = i64::from(spec.min_y).div_euclid(ORE_CELL_SIZE);
        let max_cy = i64::from(top_y).div_euclid(ORE_CELL_SIZE);

        for cy in min_cy..=max_cy {
            for cz in min_cz..=max_cz {
                for cx in min_cx..=max_cx {
                    let h = hash3(seed, spec.salt, cx, cy, cz);
                    let vy = (cy * ORE_CELL_SIZE + ((h >> 8) & 7) as i64) as i32;
                    if vy < spec.min_y || vy > spec.max_y {
                        continue;
                    }

                    // Triangular depth-band weight peaking at `spec.peak_y`.
                    let weight = depth_band_weight(vy, spec.min_y, spec.max_y, spec.peak_y);
                    let prob = (spec.base_prob * weight * scale).min(0.95);
                    if hash_to_unit_f64(h) >= prob {
                        continue;
                    }

                    let vx = cx * ORE_CELL_SIZE + ((h >> 16) & 7) as i64;
                    let vz = cz * ORE_CELL_SIZE + ((h >> 24) & 7) as i64;
                    let span = spec.max_size - spec.min_size + 1;
                    let vein_len = spec.min_size + (((h >> 32) as u32) % span);

                    // Deterministic compact random walk bounded within ±3 of (vx, vy, vz).
                    let mut bx = vx;
                    let mut by = vy;
                    let mut bz = vz;
                    let mut step_h = mix64(h ^ 0x9e37_79b9_7f4a_7c15);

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
                        let dir = (step_h & 7) as u8;
                        let (dx, dy, dz) = match dir {
                            0 => (1, 0, 0),
                            1 => (-1, 0, 0),
                            2 => (0, 1, 0),
                            3 => (0, -1, 0),
                            4 => (0, 0, 1),
                            5 => (0, 0, -1),
                            6 => (1, 0, 1),
                            _ => (-1, 0, -1),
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
    0.25 + 0.75 * frac.clamp(0.0, 1.0)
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
pub(crate) fn tree_in_cell(gen: &TerrainGenerator, gx: i64, gz: i64) -> Option<TreeCandidate> {
    let scale = gen.config().tree_density_scale;
    if scale <= 0.0 {
        return None;
    }

    let h = hash2(gen.seed(), SALT_TREE_CELL, gx, gz);
    let jx = ((h >> 8) as i64).rem_euclid(TREE_JITTER_RANGE);
    let jz = ((h >> 16) as i64).rem_euclid(TREE_JITTER_RANGE);
    let tx = gx * TREE_CELL_SIZE + jx;
    let tz = gz * TREE_CELL_SIZE + jz;

    let biome = gen.biome_at_i64(tx, tz);
    let base_prob = match biome {
        Biome::Forest => 0.45,
        Biome::Plains => 0.045,
        Biome::Desert | Biome::Ocean | Biome::RockyHills => return None,
    };

    let prob = (base_prob * scale).min(0.95);
    if hash_to_unit_f64(h) >= prob {
        return None;
    }

    let sy = gen.height_at_i64(tx, tz);
    if sy <= gen.config().sea_level + 1 {
        return None;
    }

    let trunk_height = 4 + (((h >> 24) % 3) as i32); // 4, 5, or 6 blocks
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
pub(crate) fn has_tree_overhang_at(gen: &TerrainGenerator, wx: i64, wz: i64) -> bool {
    let min_gx = (wx - 2).div_euclid(TREE_CELL_SIZE);
    let max_gx = (wx + 2).div_euclid(TREE_CELL_SIZE);
    let min_gz = (wz - 2).div_euclid(TREE_CELL_SIZE);
    let max_gz = (wz + 2).div_euclid(TREE_CELL_SIZE);
    for gz in min_gz..=max_gz {
        for gx in min_gx..=max_gx {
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
#[allow(clippy::too_many_lines)] // one cohesive tree-placement pass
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

    let chunk_max_x = chunk_min_x + (SECTION_SIZE as i64) - 1;
    let chunk_max_z = chunk_min_z + (SECTION_SIZE as i64) - 1;

    // Max oak canopy radius is 2 blocks, so evaluate all grid cells within ±2 blocks.
    let min_gx = (chunk_min_x - 2).div_euclid(TREE_CELL_SIZE);
    let max_gx = (chunk_max_x + 2).div_euclid(TREE_CELL_SIZE);
    let min_gz = (chunk_min_z - 2).div_euclid(TREE_CELL_SIZE);
    let max_gz = (chunk_max_z + 2).div_euclid(TREE_CELL_SIZE);

    for gz in min_gz..=max_gz {
        for gx in min_gx..=max_gx {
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
                            let bit = ((dx + 2) * 5 + (dz + 2) + i64::from(dy + 2) * 17) as u32;
                            let trim_hash = mix64(tree.shape_hash ^ u64::from(bit));
                            let trim_threshold = if dy == -1 { 3 } else { 2 }; // out of 4
                            if (trim_hash & 3) < trim_threshold {
                                continue;
                            }
                        } else if dy == 0 && dx.abs() == 1 && dz.abs() == 1 {
                            let bit = ((dx + 1) * 3 + (dz + 1)) as u32;
                            let trim_hash = mix64(tree.shape_hash ^ u64::from(bit + 31));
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
