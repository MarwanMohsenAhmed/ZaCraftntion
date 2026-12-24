//! Procedural in-code texture atlas for all 28 `zc-meshing` builtin tiles.
//!
//! No external image files or downloaded assets are used. Each tile is drawn
//! deterministically at `16×16` pixels and packed into an `8×4` grid with a
//! 1-pixel extruded border (`18×18` cells -> `144×72` RGBA8) to prevent
//! inter-tile UV bleeding at grazing angles under nearest-neighbour sampling.

use zc_meshing::{tiles, BUILTIN_TILE_COUNT};

/// Logical pixel resolution of each square tile.
pub const TILE_SIZE: u32 = 16;

/// Extruded border padding in pixels on each side of a tile.
pub const TILE_PAD: u32 = 1;

/// Padded cell size in the atlas texture (`TILE_SIZE + 2 * TILE_PAD`).
pub const CELL_SIZE: u32 = TILE_SIZE + 2 * TILE_PAD;

/// Number of tile columns in the atlas grid.
pub const ATLAS_COLS: u32 = 8;

/// Number of tile rows in the atlas grid (`8 * 4 = 32 >= 28`).
pub const ATLAS_ROWS: u32 = 4;

/// Total atlas texture width in pixels.
pub const ATLAS_WIDTH: u32 = ATLAS_COLS * CELL_SIZE;

/// Total atlas texture height in pixels.
pub const ATLAS_HEIGHT: u32 = ATLAS_ROWS * CELL_SIZE;

/// CPU-side RGBA8 procedural texture atlas ready for GPU upload.
#[derive(Clone, Debug)]
pub struct ProceduralAtlas {
    /// Width in pixels (`ATLAS_WIDTH`).
    pub width: u32,
    /// Height in pixels (`ATLAS_HEIGHT`).
    pub height: u32,
    /// Number of tiles populated (`BUILTIN_TILE_COUNT`).
    pub tile_count: usize,
    /// Tightly packed RGBA8 pixel data (`width * height * 4` bytes).
    pub pixels: Vec<u8>,
}

impl ProceduralAtlas {
    /// Generates the complete 28-tile procedural atlas deterministically.
    pub fn generate() -> Self {
        let mut pixels = vec![0u8; (ATLAS_WIDTH * ATLAS_HEIGHT * 4) as usize];

        for tile_id in 0..BUILTIN_TILE_COUNT {
            let tile = generate_tile(tile_id as u16);
            blit_tile_with_padding(&mut pixels, tile_id as u32, &tile);
        }

        Self {
            width: ATLAS_WIDTH,
            height: ATLAS_HEIGHT,
            tile_count: BUILTIN_TILE_COUNT,
            pixels,
        }
    }

    /// Reads an RGBA pixel `(tx, ty)` inside tile `tile_id` (`0..16`, `v=0` top).
    pub fn tile_pixel(&self, tile_id: u16, tx: u32, ty: u32) -> [u8; 4] {
        debug_assert!((tile_id as usize) < self.tile_count);
        debug_assert!(tx < TILE_SIZE && ty < TILE_SIZE);
        let col = u32::from(tile_id) % ATLAS_COLS;
        let row = u32::from(tile_id) / ATLAS_COLS;
        let ax = col * CELL_SIZE + TILE_PAD + tx;
        let ay = row * CELL_SIZE + TILE_PAD + ty;
        let idx = ((ay * self.width + ax) * 4) as usize;
        [
            self.pixels[idx],
            self.pixels[idx + 1],
            self.pixels[idx + 2],
            self.pixels[idx + 3],
        ]
    }
}

fn blit_tile_with_padding(atlas: &mut [u8], tile_id: u32, tile: &[[u8; 4]; 256]) {
    let col = tile_id % ATLAS_COLS;
    let row = tile_id / ATLAS_COLS;
    let base_x = col * CELL_SIZE;
    let base_y = row * CELL_SIZE;

    for cy in 0..CELL_SIZE {
        let ty = cy.saturating_sub(TILE_PAD).min(TILE_SIZE - 1);
        for cx in 0..CELL_SIZE {
            let tx = cx.saturating_sub(TILE_PAD).min(TILE_SIZE - 1);
            let px = tile[(ty * TILE_SIZE + tx) as usize];
            let ax = base_x + cx;
            let ay = base_y + cy;
            let idx = ((ay * ATLAS_WIDTH + ax) * 4) as usize;
            atlas[idx..idx + 4].copy_from_slice(&px);
        }
    }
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
    [
        (i16::from(base[0]) + delta).clamp(0, 255) as u8,
        (i16::from(base[1]) + delta).clamp(0, 255) as u8,
        (i16::from(base[2]) + delta).clamp(0, 255) as u8,
        alpha,
    ]
}

#[allow(clippy::too_many_lines)] // one match arm per tile pattern, kept together
fn generate_tile(tile_id: u16) -> [[u8; 4]; 256] {
    let mut out = [[255u8, 0, 255, 255]; 256];

    for y in 0..16u32 {
        for x in 0..16u32 {
            let h = phash(u32::from(tile_id) + 17, x, y);
            let n = (i16::from(h % 25)) - 12;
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
                    let dx = (x as i32 * 2 - 15).abs();
                    let dy = (y as i32 * 2 - 15).abs();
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
    let speckle = (i16::from(h % 21)) - 10;
    let crack = if (x + y * 2).is_multiple_of(9) && h < 55 {
        -16
    } else {
        0
    };
    shade([132, 134, 138], band + speckle + crack, 255)
}

fn dirt_pixel(x: u32, y: u32, h: u8) -> [u8; 4] {
    let n = (i16::from(h % 27)) - 13;
    let pebble = if phash(55, x, y) > 235 { 18 } else { 0 };
    shade([134, 96, 66], n + pebble, 255)
}

fn ore_pixel(x: u32, y: u32, h: u8, ore_rgb: [u8; 3], seed: u32) -> [u8; 4] {
    let vein = phash(seed, x / 2, y / 2);
    let inner = (2..=13).contains(&x) && (2..=13).contains(&y);
    if inner && vein > 205 {
        let delta = (i16::from(h % 19)) - 9;
        shade(ore_rgb, delta, 255)
    } else {
        stone_pixel(x, y, h)
    }
}
