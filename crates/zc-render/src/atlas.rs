//! Procedural in-code texture atlas for all 40 `zc-meshing` builtin tiles.
//!
//! No external image files or downloaded assets are used. Each tile is drawn
//! deterministically at `16×16` pixels and packed into an `8×8` grid with an
//! 8-pixel extruded border (`32×32` cells -> `256×256` RGBA8 at mip 0) and 4
//! CPU-generated mip levels (`256×256`, `128×128`, `64×64`, `32×32`) so every
//! mip level retains integer cell boundaries and at least a 1-pixel extruded
//! pad ring (zero inter-tile bleeding under trilinear minification).
//!
//! Cutout tiles (`OAK_LEAVES`, `REDSTONE_WIRE`, `REDSTONE_TORCH`, `LEVER`)
//! undergo neighbor RGB dilation into `alpha == 0`
//! holes (eliminating dark halos under linear filtering) and alpha-coverage
//! preservation across mip levels so distant foliage does not thin out.

use zc_meshing::{tiles, BUILTIN_TILE_COUNT};

/// Logical pixel resolution of each square tile at mip level 0.
pub const TILE_SIZE: u32 = 16;

/// Extruded border padding in pixels on each side of a tile at mip level 0.
///
/// `8` pixels ensures power-of-two `32×32` cells and at least a `1`-pixel
/// extruded pad ring through all [`ATLAS_MIP_LEVELS`] mip levels (`8 -> 4 -> 2 -> 1`).
pub const TILE_PAD: u32 = 8;

/// Padded cell size in the atlas texture at mip level 0 (`TILE_SIZE + 2 * TILE_PAD`).
pub const CELL_SIZE: u32 = TILE_SIZE + 2 * TILE_PAD;

/// Number of tile columns in the atlas grid.
pub const ATLAS_COLS: u32 = 32;

/// Number of tile rows in the atlas grid (`8 * 8 = 64 >= 40`).
pub const ATLAS_ROWS: u32 = 32;

/// Total atlas texture width in pixels at mip level 0.
pub const ATLAS_WIDTH: u32 = ATLAS_COLS * CELL_SIZE;

/// Total atlas texture height in pixels at mip level 0.
pub const ATLAS_HEIGHT: u32 = ATLAS_ROWS * CELL_SIZE;

/// Number of CPU-generated mip levels in [`ProceduralAtlas`].
///
/// Level 0: `256×256` (`16×16` inner + `8`-px pad).
/// Level 1: `128×128` (`8×8` inner + `4`-px pad).
/// Level 2: `64×64` (`4×4` inner + `2`-px pad).
/// Level 3: `32×32` (`2×2` inner + `1`-px pad).
pub const ATLAS_MIP_LEVELS: u32 = 4;

/// One mip level of the procedural RGBA8 texture atlas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtlasMipLevel {
    /// Mip level index (`0..ATLAS_MIP_LEVELS`).
    pub level: u32,
    /// Width of this mip level in pixels (`ATLAS_WIDTH >> level`).
    pub width: u32,
    /// Height of this mip level in pixels (`ATLAS_HEIGHT >> level`).
    pub height: u32,
    /// Tightly packed RGBA8 pixel data (`width * height * 4` bytes).
    pub pixels: Vec<u8>,
}

/// CPU-side RGBA8 procedural texture atlas with precomputed mip chain ready for GPU upload.
#[derive(Clone, Debug)]
pub struct ProceduralAtlas {
    /// Width in pixels at mip level 0 (`ATLAS_WIDTH`).
    pub width: u32,
    /// Height in pixels at mip level 0 (`ATLAS_HEIGHT`).
    pub height: u32,
    /// Number of tiles populated (`BUILTIN_TILE_COUNT`).
    pub tile_count: usize,
    /// Tightly packed RGBA8 pixel data for mip level 0 (`width * height * 4` bytes).
    pub pixels: Vec<u8>,
    /// Complete mip chain (`0..ATLAS_MIP_LEVELS`), where index `0` mirrors `pixels`.
    mip_levels: Vec<AtlasMipLevel>,
    /// Bitmask of tile IDs (`0..32`) that opt out of vertex biome-tint multiplication.
    untinted_tile_mask: [u64; 16],
    /// Tile resolution at mip 0 (16 procedural/original, 32/64 for HD packs).
    tile_size: u32,
}

impl ProceduralAtlas {
    /// Generates the complete 40-tile procedural atlas and its 4-level mip chain
    /// deterministically on the CPU.
    #[must_use]
    pub fn generate() -> Self {
        let tiles: Vec<[[u8; 4]; 256]> = (0..BUILTIN_TILE_COUNT)
            .map(|idx| {
                let id = u16::try_from(idx).unwrap_or(0);
                generate_tile(id)
            })
            .collect();
        Self::from_tiles(&tiles)
    }

    /// Loads a folder resource pack (with per-tile procedural fallback) and
    /// builds the complete mipmapped atlas.
    pub fn from_resource_pack(
        dir: &std::path::Path,
    ) -> Result<
        (Self, crate::resource_pack::ResourcePackSummary),
        crate::resource_pack::ResourcePackError,
    > {
        crate::resource_pack::load_resource_pack(dir)
    }

    /// Builds a complete 40-tile mipmapped atlas from 40 `16×16` RGBA8 tile buffers
    /// with default shader tinting enabled on all tiles.
    #[must_use]
    pub(crate) fn from_tiles(tiles: &[[[u8; 4]; 256]]) -> Self {
        Self::from_tiles_with_tint_mask(tiles, [0; 16])
    }

    /// Builds a complete 40-tile mipmapped atlas from 40 `16×16` RGBA8 tile buffers
    /// and a per-tile `untinted_tile_mask` (`bit i == 1` disables vertex tinting for tile `i`).
    #[must_use]
    pub(crate) fn from_tiles_with_tint_mask(
        tiles: &[[[u8; 4]; 256]],
        untinted_tile_mask: [u64; 16],
    ) -> Self {
        let owned: Vec<Vec<[u8; 4]>> = tiles.iter().map(|t| t.to_vec()).collect();
        Self::from_tiles_sized(&owned, TILE_SIZE, untinted_tile_mask)
    }

    /// Builds a mipmapped atlas from tile buffers at `tile_size` resolution
    /// (16, 32 or 64). Pad is `tile_size / 2`; mip chain runs down to a
    /// 2-pixel tile. Atlas is `8 * (tile_size + 2 * pad)` square.
    pub(crate) fn from_tiles_sized(
        tiles: &[Vec<[u8; 4]>],
        tile_size: u32,
        untinted_tile_mask: [u64; 16],
    ) -> Self {
        let tile_size = tile_size.clamp(16, 64);
        let pad0 = tile_size / 2;
        let cell0 = tile_size + 2 * pad0;
        let mip_count = tile_size.trailing_zeros();
        let mut mip_levels: Vec<AtlasMipLevel> = (0..mip_count)
            .map(|level| {
                let width = (ATLAS_COLS * cell0) >> level;
                let height = (ATLAS_ROWS * cell0) >> level;
                AtlasMipLevel {
                    level,
                    width,
                    height,
                    pixels: vec![0u8; (width * height * 4) as usize],
                }
            })
            .collect();

        for (tile_idx, src_tile) in tiles.iter().enumerate().take(BUILTIN_TILE_COUNT) {
            let Ok(tile_id) = u16::try_from(tile_idx) else {
                break;
            };
            let tile_u32 = u32::from(tile_id);
            let mut base_tile = src_tile.clone();

            // Every tile whose procedural pattern has alpha==0 holes needs
            // dilation + coverage preservation, or it gets black halos and
            // thins out under mip minification.
            let is_cutout = matches!(
                tile_id,
                tiles::OAK_LEAVES | tiles::REDSTONE_WIRE | tiles::REDSTONE_TORCH | tiles::LEVER
            );
            if is_cutout {
                dilate_transparent_rgb(&mut base_tile, tile_size as usize);
            }

            let target_coverage = if is_cutout {
                Some(cutout_coverage(&base_tile))
            } else {
                None
            };

            let atlas_w = mip_levels[0].width;
            blit_tile_with_padding(
                &mut mip_levels[0].pixels,
                atlas_w,
                tile_u32,
                tile_size,
                pad0,
                &base_tile,
            );

            let mut prev_dim = tile_size as usize;
            let mut prev_pixels = base_tile;

            for mip in mip_levels.iter_mut().skip(1) {
                let next_dim = prev_dim / 2;
                let next_pixels = downsample_tile_2x2(&prev_pixels, prev_dim, target_coverage);
                let tile_dim = tile_size >> mip.level;
                let pad = (pad0 >> mip.level).max(1);
                blit_tile_with_padding(
                    &mut mip.pixels,
                    mip.width,
                    tile_u32,
                    tile_dim,
                    pad,
                    &next_pixels,
                );
                prev_dim = next_dim;
                prev_pixels = next_pixels;
            }
        }

        let pixels = mip_levels[0].pixels.clone();
        Self {
            width: mip_levels[0].width,
            height: mip_levels[0].height,
            tile_count: BUILTIN_TILE_COUNT,
            pixels,
            mip_levels,
            untinted_tile_mask,
            tile_size,
        }
    }

    /// Returns all CPU-generated mip levels (`0..ATLAS_MIP_LEVELS`).
    #[must_use]
    pub fn mip_levels(&self) -> &[AtlasMipLevel] {
        &self.mip_levels
    }

    /// Number of mip levels in the atlas (`ATLAS_MIP_LEVELS`).
    #[must_use]
    pub fn mip_level_count(&self) -> u32 {
        u32::try_from(self.mip_levels.len()).unwrap_or(1)
    }

    /// Tile resolution at mip 0 (16, 32 or 64).
    #[must_use]
    pub const fn tile_size(&self) -> u32 {
        self.tile_size
    }

    /// Extruded pad in pixels at mip 0 (`tile_size / 2`).
    #[must_use]
    pub const fn tile_pad(&self) -> u32 {
        self.tile_size / 2
    }

    /// Bitmask of tiles (`bit i == 1`) that skip vertex biome-tint multiplication.
    ///
    /// Returns `0` for [`ProceduralAtlas::generate()`].
    #[must_use]
    pub const fn untinted_tile_mask(&self) -> [u64; 16] {
        self.untinted_tile_mask
    }

    /// Returns `true` if shader vertex biome tinting is enabled for `tile_id`.
    #[must_use]
    pub const fn is_tile_tinted(&self, tile_id: u16) -> bool {
        if tile_id >= 256 {
            true
        } else {
            (self.untinted_tile_mask[(tile_id as usize) / 64] & (1u64 << (tile_id % 64))) == 0
        }
    }

    /// Reads an RGBA pixel `(tx, ty)` inside tile `tile_id` at mip level 0 (`0..16`, `v=0` top).
    #[must_use]
    pub fn tile_pixel(&self, tile_id: u16, tx: u32, ty: u32) -> [u8; 4] {
        self.tile_mip_pixel(0, tile_id, tx, ty)
    }

    /// Reads an RGBA pixel `(tx, ty)` inside tile `tile_id` at `level` (`0..ATLAS_MIP_LEVELS`).
    #[must_use]
    pub fn tile_mip_pixel(&self, level: u32, tile_id: u16, tx: u32, ty: u32) -> [u8; 4] {
        debug_assert!((level as usize) < self.mip_levels.len());
        debug_assert!((tile_id as usize) < self.tile_count);
        let tile_dim = self.tile_size >> level;
        let pad = ((self.tile_size / 2) >> level).max(1);
        let cell_dim = tile_dim + 2 * pad;
        debug_assert!(tx < tile_dim && ty < tile_dim);

        let mip = &self.mip_levels[level as usize];
        let col = u32::from(tile_id) % ATLAS_COLS;
        let row = u32::from(tile_id) / ATLAS_COLS;
        let ax = col * cell_dim + pad + tx;
        let ay = row * cell_dim + pad + ty;
        let idx = ((ay * mip.width + ax) * 4) as usize;
        [
            mip.pixels[idx],
            mip.pixels[idx + 1],
            mip.pixels[idx + 2],
            mip.pixels[idx + 3],
        ]
    }
}

fn blit_tile_with_padding(
    atlas: &mut [u8],
    atlas_width: u32,
    tile_id: u32,
    tile_dim: u32,
    pad: u32,
    tile: &[[u8; 4]],
) {
    let cell_dim = tile_dim + 2 * pad;
    let col = tile_id % ATLAS_COLS;
    let row = tile_id / ATLAS_COLS;
    let base_x = col * cell_dim;
    let base_y = row * cell_dim;

    for cy in 0..cell_dim {
        let ty = cy.saturating_sub(pad).min(tile_dim - 1);
        for cx in 0..cell_dim {
            let tx = cx.saturating_sub(pad).min(tile_dim - 1);
            let px = tile[(ty * tile_dim + tx) as usize];
            let ax = base_x + cx;
            let ay = base_y + cy;
            let idx = ((ay * atlas_width + ax) * 4) as usize;
            atlas[idx..idx + 4].copy_from_slice(&px);
        }
    }
}

/// Converts an sRGB 8-bit channel (`0..=255`) to linear `[0.0, 1.0]`.
fn srgb_u8_to_linear(v: u8) -> f32 {
    let c = f32::from(v) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Converts a linear `[0.0, 1.0]` channel to sRGB 8-bit (`0..=255`).
fn linear_to_srgb_u8(v: f32) -> u8 {
    let c = v.clamp(0.0, 1.0);
    let s = if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    let rounded = (s * 255.0 + 0.5).clamp(0.0, 255.0);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    {
        rounded as u8
    }
}

fn alpha_f32_to_u8(a: f32) -> u8 {
    let rounded = (a.clamp(0.0, 1.0) * 255.0 + 0.5).clamp(0.0, 255.0);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    {
        rounded as u8
    }
}

/// Fraction of pixels in `tile` that pass the `alpha >= 0.5` (`>= 128`) cutout test.
pub(crate) fn cutout_coverage(tile: &[[u8; 4]]) -> f32 {
    if tile.is_empty() {
        return 0.0;
    }
    let passing = tile.iter().filter(|px| px[3] >= 128).count();
    passing as f32 / tile.len() as f32
}

/// Fills `alpha == 0` pixels with the linear-space average RGB of neighboring
/// opaque pixels so linear/mipmap filtering never bleeds black into cutout edges.
fn dilate_transparent_rgb(tile: &mut [[u8; 4]], dim: usize) {
    let src = tile.to_vec();
    let mut fallback_sum = [0.0f32; 3];
    let mut fallback_count = 0usize;
    for px in &src {
        if px[3] > 0 {
            fallback_sum[0] += srgb_u8_to_linear(px[0]);
            fallback_sum[1] += srgb_u8_to_linear(px[1]);
            fallback_sum[2] += srgb_u8_to_linear(px[2]);
            fallback_count += 1;
        }
    }
    if fallback_count == 0 {
        return;
    }
    let fallback_rgb = [
        linear_to_srgb_u8(fallback_sum[0] / fallback_count as f32),
        linear_to_srgb_u8(fallback_sum[1] / fallback_count as f32),
        linear_to_srgb_u8(fallback_sum[2] / fallback_count as f32),
    ];

    for y in 0..dim {
        for x in 0..dim {
            let idx = y * dim + x;
            if src[idx][3] > 0 {
                continue;
            }
            let mut sum = [0.0f32; 3];
            let mut count = 0usize;
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let nx = x.cast_signed() + dx as isize;
                    let ny = y.cast_signed() + dy as isize;
                    if let (Ok(ux), Ok(uy)) = (usize::try_from(nx), usize::try_from(ny)) {
                        if ux < dim && uy < dim {
                            let n = src[uy * dim + ux];
                            if n[3] > 0 {
                                sum[0] += srgb_u8_to_linear(n[0]);
                                sum[1] += srgb_u8_to_linear(n[1]);
                                sum[2] += srgb_u8_to_linear(n[2]);
                                count += 1;
                            }
                        }
                    }
                }
            }
            if count > 0 {
                tile[idx] = [
                    linear_to_srgb_u8(sum[0] / count as f32),
                    linear_to_srgb_u8(sum[1] / count as f32),
                    linear_to_srgb_u8(sum[2] / count as f32),
                    0,
                ];
            } else {
                tile[idx] = [fallback_rgb[0], fallback_rgb[1], fallback_rgb[2], 0];
            }
        }
    }
}

/// Downsamples a square `dim×dim` tile by 2×2 in linear RGB space with
/// alpha-weighted colour averaging and optional cutout alpha-coverage preservation.
pub(crate) fn downsample_tile_2x2(
    src: &[[u8; 4]],
    dim: usize,
    target_cutout_coverage: Option<f32>,
) -> Vec<[u8; 4]> {
    let next = dim / 2;
    let mut rgb_out = Vec::with_capacity(next * next);
    let mut alpha_raw = Vec::with_capacity(next * next);

    for y in 0..next {
        for x in 0..next {
            let coords = [
                (2 * x, 2 * y),
                (2 * x + 1, 2 * y),
                (2 * x, 2 * y + 1),
                (2 * x + 1, 2 * y + 1),
            ];
            let mut a_sum = 0.0f32;
            let mut weighted_rgb = [0.0f32; 3];
            let mut unweighted_rgb = [0.0f32; 3];
            for (sx, sy) in coords {
                let px = src[sy * dim + sx];
                let a = f32::from(px[3]) / 255.0;
                let lr = srgb_u8_to_linear(px[0]);
                let lg = srgb_u8_to_linear(px[1]);
                let lb = srgb_u8_to_linear(px[2]);
                a_sum += a;
                weighted_rgb[0] += lr * a;
                weighted_rgb[1] += lg * a;
                weighted_rgb[2] += lb * a;
                unweighted_rgb[0] += lr;
                unweighted_rgb[1] += lg;
                unweighted_rgb[2] += lb;
            }
            let lin_rgb = if a_sum > 1e-6 {
                [
                    weighted_rgb[0] / a_sum,
                    weighted_rgb[1] / a_sum,
                    weighted_rgb[2] / a_sum,
                ]
            } else {
                [
                    unweighted_rgb[0] * 0.25,
                    unweighted_rgb[1] * 0.25,
                    unweighted_rgb[2] * 0.25,
                ]
            };
            rgb_out.push([
                linear_to_srgb_u8(lin_rgb[0]),
                linear_to_srgb_u8(lin_rgb[1]),
                linear_to_srgb_u8(lin_rgb[2]),
            ]);
            alpha_raw.push(a_sum * 0.25);
        }
    }

    let alpha_scale = if let Some(target_cov) = target_cutout_coverage {
        find_coverage_preserving_alpha_scale(&alpha_raw, target_cov)
    } else {
        1.0
    };

    rgb_out
        .into_iter()
        .zip(alpha_raw)
        .map(|(rgb, a)| [rgb[0], rgb[1], rgb[2], alpha_f32_to_u8(a * alpha_scale)])
        .collect()
}

/// Binary-searches an alpha multiplier in `[0.5, 4.0]` so the fraction of
/// texels passing `alpha >= 0.5` matches `target_coverage` as closely as possible.
fn find_coverage_preserving_alpha_scale(alphas: &[f32], target_coverage: f32) -> f32 {
    if alphas.is_empty() {
        return 1.0;
    }
    let eval = |scale: f32| -> f32 {
        let passing = alphas
            .iter()
            .filter(|&&a| alpha_f32_to_u8(a * scale) >= 128)
            .count();
        passing as f32 / alphas.len() as f32
    };

    let mut lo = 0.5f32;
    let mut hi = 4.0f32;
    let mut best_scale = 1.0f32;
    let mut best_err = (eval(1.0) - target_coverage).abs();

    for _ in 0..20 {
        let mid = f32::midpoint(lo, hi);
        let cov = eval(mid);
        let err = (cov - target_coverage).abs();
        if err < best_err || ((err - best_err).abs() < 1e-6 && cov >= target_coverage) {
            best_err = err;
            best_scale = mid;
        }
        if cov < target_coverage {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    best_scale
}

/// Small deterministic pixel hash in `0..=255`.
fn phash(seed: u32, x: u32, y: u32) -> u8 {
    let mut h =
        seed.wrapping_mul(0x9E37_79B1) ^ x.wrapping_mul(0x85EB_CA77) ^ y.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFF) as u8
}

fn shade(base: [u8; 3], delta: i16, alpha: u8) -> [u8; 4] {
    let clamp_u8 = |ch: u8| -> u8 {
        u8::try_from((i16::from(ch) + delta).clamp(0, 255)).expect("clamped to 0..=255")
    };
    [
        clamp_u8(base[0]),
        clamp_u8(base[1]),
        clamp_u8(base[2]),
        alpha,
    ]
}

#[allow(clippy::too_many_lines)] // one match arm per tile pattern, kept together
pub(crate) fn generate_tile_pixels(tile_id: u16) -> [[u8; 4]; 256] {
    generate_tile(tile_id)
}

#[allow(clippy::too_many_lines)]
fn generate_tile(tile_id: u16) -> [[u8; 4]; 256] {
    let mut out = [[255u8, 0, 255, 255]; 256];

    for y in 0..16u32 {
        for x in 0..16u32 {
            let h = phash(u32::from(tile_id) + 17, x, y);
            let n = i16::from(h % 25) - 12;
            let px = match tile_id {
                tiles::MISSING => {
                    if ((x / 4) + (y / 4)).is_multiple_of(2) {
                        [220, 40, 220, 255]
                    } else {
                        [24, 24, 28, 255]
                    }
                }
                tiles::STONE => stone_pixel(x, y, h),
                tiles::DIRT => dirt_pixel(x, y, h),
                tiles::GRASS_TOP => {
                    // High-value grayscale base multiplied by shader grass tint.
                    let blade = if h > 190 {
                        18
                    } else if h < 60 {
                        -18
                    } else {
                        n / 2
                    };
                    shade([216, 216, 216], blade, 255)
                }
                tiles::GRASS_SIDE => {
                    // Un-tinted tile: green grass overhang over dirt.
                    let overhang = 3 + u32::from(phash(901, x, 0) % 3);
                    if y < overhang {
                        let g_delta = if y == overhang - 1 { -16 } else { n };
                        shade([104, 168, 66], g_delta, 255)
                    } else if y == overhang && h > 140 {
                        shade([86, 142, 54], n / 2, 255)
                    } else {
                        dirt_pixel(x, y, h)
                    }
                }
                tiles::SAND => {
                    let ripple = if (y + x / 4).is_multiple_of(4) { 6 } else { -4 };
                    shade([224, 206, 152], n / 2 + ripple, 255)
                }
                tiles::GRAVEL => {
                    let pebble = match h % 4 {
                        0 => [156, 152, 148],
                        1 => [118, 114, 112],
                        2 => [136, 132, 130],
                        _ => [96, 94, 96],
                    };
                    shade(pebble, n / 2, 255)
                }
                tiles::BEDROCK => {
                    let v: u8 = match h % 4 {
                        0 => 32,
                        1 => 56,
                        2 => 82,
                        _ => 44,
                    };
                    [v, v, v.saturating_add(4), 255]
                }
                tiles::COBBLESTONE => {
                    let seam = y.is_multiple_of(4) || (x + (y / 4) * 3).is_multiple_of(5);
                    if seam {
                        shade([78, 78, 82], n / 2, 255)
                    } else {
                        shade([132, 132, 136], n, 255)
                    }
                }
                tiles::OAK_LOG_END => {
                    let dx = (x.cast_signed() * 2 - 15).abs();
                    let dy = (y.cast_signed() * 2 - 15).abs();
                    let dist = dx.max(dy);
                    if dist >= 13 {
                        shade([94, 68, 42], n / 2, 255)
                    } else if dist % 4 == 1 {
                        shade([148, 114, 72], n / 2, 255)
                    } else {
                        shade([186, 150, 102], n / 2, 255)
                    }
                }
                tiles::OAK_LOG_SIDE => {
                    let ridge = if x.is_multiple_of(3) { -14 } else { 8 };
                    let crack = if h < 28 { -20 } else { 0 };
                    shade([108, 78, 48], ridge + crack + n / 2, 255)
                }
                tiles::OAK_LEAVES => {
                    // Grayscale leaf clusters with alpha=0 holes for cutout pass.
                    let cluster = phash(411, x / 2, y / 2);
                    let hole = h < 66 && cluster < 150;
                    if hole {
                        [0, 0, 0, 0]
                    } else {
                        let lum = if h > 180 { 222 } else { 174 };
                        shade([lum, lum, lum], n, 255)
                    }
                }
                tiles::OAK_PLANKS => {
                    let plank_seam = y.is_multiple_of(4) || (x == ((y / 4) * 5 + 3) % 16);
                    if plank_seam {
                        shade([124, 92, 54], n / 3, 255)
                    } else {
                        let grain = if (x + y * 3).is_multiple_of(5) { 8 } else { -4 };
                        shade([178, 140, 88], grain + n / 2, 255)
                    }
                }
                tiles::GLASS => {
                    let border = x == 0 || y == 0 || x == 15 || y == 15;
                    let glint = (x + y == 6 && (2..=4).contains(&x))
                        || (x + y == 22 && (11..=13).contains(&x));
                    if border {
                        [196, 224, 236, 220]
                    } else if glint {
                        [235, 248, 255, 165]
                    } else {
                        [205, 232, 245, 34]
                    }
                }
                tiles::WATER => {
                    // High-value neutral translucent water (tinted blue by shader).
                    let wave = if (x + y * 2).is_multiple_of(6) {
                        22
                    } else {
                        -8
                    };
                    shade([214, 222, 230], wave + n / 2, 185)
                }
                tiles::LAVA => {
                    let cell = phash(777, x / 2, y / 2);
                    if cell > 175 {
                        shade([255, 224, 96], n / 2, 255)
                    } else if cell > 70 {
                        shade([236, 114, 24], n, 255)
                    } else {
                        shade([148, 42, 14], n / 2, 255)
                    }
                }
                tiles::COAL_ORE => ore_pixel(x, y, h, [34, 34, 38], 101),
                tiles::IRON_ORE => ore_pixel(x, y, h, [212, 174, 146], 202),
                tiles::GOLD_ORE => ore_pixel(x, y, h, [246, 208, 56], 303),
                tiles::DIAMOND_ORE => ore_pixel(x, y, h, [72, 228, 236], 404),
                tiles::TORCH_TOP => {
                    if (5..=10).contains(&x) && (5..=10).contains(&y) {
                        [255, 244, 150, 255]
                    } else {
                        [248, 168, 48, 255]
                    }
                }
                tiles::TORCH_SIDE => {
                    if y < 5 {
                        if y < 2 {
                            [255, 246, 164, 255]
                        } else {
                            [250, 166, 46, 255]
                        }
                    } else {
                        shade([142, 102, 58], n / 2, 255)
                    }
                }
                tiles::TORCH_BOTTOM => shade([120, 84, 46], n / 2, 255),
                tiles::LANTERN_CAP => shade([58, 62, 70], n / 2, 255),
                tiles::LANTERN_SIDE => {
                    let frame = x <= 1 || x >= 14 || y <= 1 || y >= 14;
                    if frame {
                        shade([56, 60, 68], n / 2, 255)
                    } else if (5..=10).contains(&x) && (4..=11).contains(&y) {
                        [255, 236, 156, 255]
                    } else {
                        [244, 174, 62, 255]
                    }
                }
                tiles::GLOWSTONE => {
                    let crack = (x + y * 3).is_multiple_of(7) && h < 120;
                    if crack {
                        shade([186, 134, 62], n / 2, 255)
                    } else {
                        shade([248, 226, 144], n / 2, 255)
                    }
                }
                tiles::REDSTONE_LAMP_OFF => {
                    let frame = x == 0 || y == 0 || x == 15 || y == 15 || x == y || x + y == 15;
                    if frame {
                        shade([82, 54, 34], n / 3, 255)
                    } else {
                        shade([114, 78, 48], n / 2, 255)
                    }
                }
                tiles::REDSTONE_LAMP_ON => {
                    let frame = x == 0 || y == 0 || x == 15 || y == 15;
                    if frame {
                        shade([148, 104, 58], n / 3, 255)
                    } else {
                        shade([255, 228, 154], n / 2, 255)
                    }
                }
                tiles::OBSIDIAN => {
                    // Dark violet-black glassy rock with faint purple veins.
                    let vein = (x * 3 + y * 5).is_multiple_of(11) && h < 140;
                    if vein {
                        shade([74, 48, 110], n / 2, 255)
                    } else {
                        shade([26, 18, 42], n / 2, 255)
                    }
                }
                tiles::REDSTONE_WIRE => {
                    // Dark red dust cross; powered wire renders emissive.
                    let cross = (7..=8).contains(&x) || (7..=8).contains(&y);
                    if cross {
                        shade([168, 24, 24], n / 2, 255)
                    } else {
                        [0, 0, 0, 0]
                    }
                }
                tiles::REDSTONE_TORCH => {
                    if (5..=10).contains(&x) && (5..=10).contains(&y) {
                        [255, 92, 72, 255]
                    } else if (7..=8).contains(&x) {
                        shade([120, 84, 46], n / 2, 255)
                    } else {
                        [0, 0, 0, 0]
                    }
                }
                tiles::LEVER => {
                    if (7..=8).contains(&x) && y < 11 {
                        shade([150, 108, 62], n / 2, 255)
                    } else if y >= 11 {
                        shade([110, 112, 118], n / 2, 255)
                    } else {
                        [0, 0, 0, 0]
                    }
                }
                tiles::TNT_SIDE => {
                    if (6..=9).contains(&y) {
                        shade([232, 222, 200], n / 2, 255)
                    } else if x % 4 == 3 {
                        shade([120, 22, 18], n / 2, 255)
                    } else {
                        shade([196, 44, 32], n / 2, 255)
                    }
                }
                tiles::TNT_TOP => {
                    let ring = x <= 2 || x >= 13 || y <= 2 || y >= 13;
                    if ring {
                        shade([196, 44, 32], n / 2, 255)
                    } else {
                        shade([214, 196, 160], n / 2, 255)
                    }
                }
                tiles::PISTON_SIDE => {
                    if y < 4 {
                        shade([168, 140, 96], n / 2, 255)
                    } else {
                        shade([128, 130, 136], n / 2, 255)
                    }
                }
                tiles::PISTON_TOP => shade([176, 148, 102], n / 2, 255),
                tiles::COMMAND_BLOCK => {
                    if (4..12).contains(&x) && (4..12).contains(&y) {
                        shade([240, 200, 120], n / 2, 255)
                    } else {
                        shade([214, 116, 32], n / 2, 255)
                    }
                }
                tiles::CHAIN_COMMAND_BLOCK => {
                    if (4..12).contains(&x) && (4..12).contains(&y) {
                        shade([170, 230, 170], n / 2, 255)
                    } else {
                        shade([52, 140, 72], n / 2, 255)
                    }
                }
                tiles::REPEAT_COMMAND_BLOCK => {
                    if (4..12).contains(&x) && (4..12).contains(&y) {
                        shade([210, 180, 240], n / 2, 255)
                    } else {
                        shade([116, 72, 170], n / 2, 255)
                    }
                }
                tiles::PISTON_HEAD => shade([188, 158, 110], n / 2, 255),
                _ => [255, 0, 255, 255],
            };
            out[(y * 16 + x) as usize] = px;
        }
    }

    out
}

fn stone_pixel(x: u32, y: u32, h: u8) -> [u8; 4] {
    let band = if y.is_multiple_of(4) && h < 120 {
        -12
    } else {
        0
    };
    let speckle = i16::from(h % 21) - 10;
    let crack = if (x + y * 2).is_multiple_of(9) && h < 55 {
        -16
    } else {
        0
    };
    shade([132, 134, 138], band + speckle + crack, 255)
}

fn dirt_pixel(x: u32, y: u32, h: u8) -> [u8; 4] {
    let n = i16::from(h % 27) - 13;
    let pebble = if phash(55, x, y) > 235 { 18 } else { 0 };
    shade([134, 96, 66], n + pebble, 255)
}

fn ore_pixel(x: u32, y: u32, h: u8, ore_rgb: [u8; 3], seed: u32) -> [u8; 4] {
    let vein = phash(seed, x / 2, y / 2);
    let inner = (2..=13).contains(&x) && (2..=13).contains(&y);
    if inner && vein > 205 {
        let delta = i16::from(h % 19) - 9;
        shade(ore_rgb, delta, 255)
    } else {
        stone_pixel(x, y, h)
    }
}
