//! Entity texture loading from resource packs (`[entities]` in `pack.toml`).
//!
//! Supports standard Minecraft-compatible power-of-two mob UV sheets (e.g.
//! `64×64`, `64×32`, `128×64`, `128×128`, up to [`MAX_ENTITY_TEX_SIZE`]) with
//! the same containment, symlink-rejection, and PNG decoder memory caps used
//! for block tile packs.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Cursor};
use std::path::{Path, PathBuf};

use crate::resource_pack::{
    convert_png_pixels_to_rgba8, map_contained_err, read_bounded_contained_file,
    validate_relative_tile_path, ResourcePackError, ResourcePackManifest, MANIFEST_FILENAME,
    MAX_MANIFEST_BYTES,
};

/// Minimum accepted entity texture width or height in pixels (`16`).
pub const MIN_ENTITY_TEX_SIZE: u32 = 16;

/// Maximum accepted entity texture width or height in pixels (`512`).
pub const MAX_ENTITY_TEX_SIZE: u32 = 512;

/// Maximum allowed compressed PNG file size per entity texture (`4 MiB`).
pub const MAX_ENTITY_TEX_FILE_BYTES: usize = 4 * 1024 * 1024;

/// Maximum memory budget granted to the PNG decoder per entity texture (`4 MiB`).
pub const MAX_ENTITY_PNG_DECODE_BYTES: usize = 4 * 1024 * 1024;

/// Decoded RGBA8 entity UV texture sheet for a single mob key (e.g. `"villager"`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntityTexture {
    /// Canonical mob key from `[entities]` (e.g. `"villager"`, `"zombie"`).
    pub mob_key: String,
    /// Texture width in pixels (power of two in `16..=512`).
    pub width: u32,
    /// Texture height in pixels (power of two in `16..=512`).
    pub height: u32,
    /// Row-major RGBA8 pixels (`width * height` entries).
    pub pixels: Vec<[u8; 4]>,
}

impl EntityTexture {
    /// Returns the RGBA8 pixel at `(x, y)` or `None` if out of bounds.
    #[must_use]
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let idx = (y as usize) * (self.width as usize) + (x as usize);
        self.pixels.get(idx).copied()
    }

    /// Nearest-neighbour UV sample with clamped `[0.0, 1.0]` coordinates.
    #[must_use]
    pub fn sample_uv(&self, u: f32, v: f32) -> [u8; 4] {
        let cu = if u.is_finite() {
            u.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let cv = if v.is_finite() {
            v.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let max_x = self.width.saturating_sub(1);
        let max_y = self.height.saturating_sub(1);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let px = ((cu * max_x as f32).round() as u32).min(max_x);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let py = ((cv * max_y as f32).round() as u32).min(max_y);
        self.pixel(px, py).unwrap_or([0, 0, 0, 0])
    }

    /// Computes the average normalized RGBA color (`[0.0..=1.0]`) of opaque/visible
    /// pixels inside the native UV rectangle `(x, y, w, h)` (scaled automatically
    /// if the texture is higher-resolution than a `64×64` reference grid).
    #[must_use]
    pub fn average_region_rgba(&self, x: u32, y: u32, w: u32, h: u32) -> Option<[f32; 4]> {
        if w == 0 || h == 0 || self.width == 0 || self.height == 0 {
            return None;
        }
        let x1 = x.saturating_add(w).min(self.width);
        let y1 = y.saturating_add(h).min(self.height);
        let mut r_sum = 0.0_f64;
        let mut g_sum = 0.0_f64;
        let mut b_sum = 0.0_f64;
        let mut a_sum = 0.0_f64;
        let mut count = 0_u64;
        for py in y..y1 {
            for px in x..x1 {
                if let Some([r, g, b, a]) = self.pixel(px, py) {
                    if a > 0 {
                        r_sum += f64::from(r) / 255.0;
                        g_sum += f64::from(g) / 255.0;
                        b_sum += f64::from(b) / 255.0;
                        a_sum += f64::from(a) / 255.0;
                        count += 1;
                    }
                }
            }
        }
        if count == 0 {
            return None;
        }
        let inv = 1.0 / (count as f64);
        #[allow(clippy::cast_possible_truncation)]
        Some([
            (r_sum * inv) as f32,
            (g_sum * inv) as f32,
            (b_sum * inv) as f32,
            (a_sum * inv) as f32,
        ])
    }
}

/// Collection of decoded entity UV textures loaded from a resource pack.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EntityTexturePack {
    textures: BTreeMap<String, EntityTexture>,
}

impl EntityTexturePack {
    /// Creates an empty entity texture pack.
    #[must_use]
    pub fn new() -> Self {
        Self {
            textures: BTreeMap::new(),
        }
    }

    /// Number of loaded entity textures.
    #[must_use]
    pub fn len(&self) -> usize {
        self.textures.len()
    }

    /// Returns `true` if no entity textures are loaded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.textures.is_empty()
    }

    /// Looks up a loaded entity texture by canonical mob key (e.g. `"villager"`).
    #[must_use]
    pub fn get(&self, mob_key: &str) -> Option<&EntityTexture> {
        let bare = mob_key.strip_prefix("zc:").unwrap_or(mob_key);
        self.textures.get(bare)
    }

    /// Iterates over loaded mob keys in deterministic alphabetical order.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.textures.keys().map(String::as_str)
    }

    /// Inserts or replaces an entity texture keyed by `texture.mob_key`.
    pub fn insert(&mut self, texture: EntityTexture) {
        self.textures.insert(texture.mob_key.clone(), texture);
    }
}

/// Pure, `std::fs`-free entity texture loader for `wasm32`, archives, or tests.
///
/// Parses `[entities]` from `manifest_toml`, invokes `read_entity_bytes(rel_path)`
/// for each entry, validates size/power-of-two bounds, and returns the decoded
/// [`EntityTexturePack`]. Packs without an `[entities]` section return an empty pack.
pub fn load_entity_textures_from_memory<F>(
    manifest_toml: &str,
    mut read_entity_bytes: F,
) -> Result<EntityTexturePack, ResourcePackError>
where
    F: FnMut(&str) -> Result<Vec<u8>, io::Error>,
{
    if manifest_toml.len() > MAX_MANIFEST_BYTES {
        return Err(ResourcePackError::FileTooLarge {
            path: PathBuf::from(MANIFEST_FILENAME),
            max_bytes: MAX_MANIFEST_BYTES,
        });
    }
    let manifest = ResourcePackManifest::parse(manifest_toml)?;
    load_entities_with_reader(&manifest, |rel_path| {
        let bytes = read_entity_bytes(rel_path).map_err(|source| ResourcePackError::Io {
            path: PathBuf::from(rel_path),
            source,
        })?;
        if bytes.len() > MAX_ENTITY_TEX_FILE_BYTES {
            return Err(ResourcePackError::FileTooLarge {
                path: PathBuf::from(rel_path),
                max_bytes: MAX_ENTITY_TEX_FILE_BYTES,
            });
        }
        Ok((PathBuf::from(rel_path), bytes))
    })
}

/// Loads all `[entities]` PNG textures from a folder resource pack at `dir`,
/// enforcing symlink/containment checks, file size limits, and PNG validation.
/// Packs without an `[entities]` section return an empty [`EntityTexturePack`].
pub fn load_entity_textures(dir: &Path) -> Result<EntityTexturePack, ResourcePackError> {
    let pack_root = fs::canonicalize(dir).map_err(|source| ResourcePackError::Io {
        path: dir.to_path_buf(),
        source,
    })?;
    let manifest_bytes =
        read_bounded_contained_file(&pack_root, Path::new(MANIFEST_FILENAME), MAX_MANIFEST_BYTES)
            .map_err(|err| map_contained_err(err, None, MANIFEST_FILENAME))?;
    let manifest_text = String::from_utf8(manifest_bytes).map_err(|e| ResourcePackError::Io {
        path: dir.join(MANIFEST_FILENAME),
        source: io::Error::new(io::ErrorKind::InvalidData, e),
    })?;
    let manifest = ResourcePackManifest::parse(&manifest_text)?;

    load_entities_with_reader(&manifest, |rel_path| {
        let full_path = dir.join(rel_path);
        let bytes =
            read_bounded_contained_file(&pack_root, Path::new(rel_path), MAX_ENTITY_TEX_FILE_BYTES)
                .map_err(|err| map_contained_err(err, Some(rel_path), rel_path))?;
        Ok((full_path, bytes))
    })
}

fn load_entities_with_reader<F>(
    manifest: &ResourcePackManifest,
    mut read_file: F,
) -> Result<EntityTexturePack, ResourcePackError>
where
    F: FnMut(&str) -> Result<(PathBuf, Vec<u8>), ResourcePackError>,
{
    let mut pack = EntityTexturePack::new();
    for (mob_key, rel_path) in &manifest.entities {
        validate_relative_tile_path(mob_key, rel_path)?;
        let (display_path, bytes) = match read_file(rel_path) {
            Ok(v) => v,
            Err(ResourcePackError::InvalidTilePath { path, .. }) => {
                return Err(ResourcePackError::InvalidTilePath {
                    tile: mob_key.clone(),
                    path,
                });
            }
            Err(other) => return Err(other),
        };
        let tex = decode_entity_png(mob_key, &display_path, &bytes)?;
        pack.insert(tex);
    }
    Ok(pack)
}

fn decode_entity_png(
    mob_key: &str,
    path: &Path,
    bytes: &[u8],
) -> Result<EntityTexture, ResourcePackError> {
    decode_entity_png_inner(mob_key, path, bytes, true)
}

fn decode_entity_png_inner(
    mob_key: &str,
    path: &Path,
    bytes: &[u8],
    require_power_of_two: bool,
) -> Result<EntityTexture, ResourcePackError> {
    let limits = png::Limits {
        bytes: MAX_ENTITY_PNG_DECODE_BYTES,
    };
    let mut decoder = png::Decoder::new_with_limits(Cursor::new(bytes), limits);
    decoder.set_transformations(
        png::Transformations::EXPAND | png::Transformations::STRIP_16 | png::Transformations::ALPHA,
    );
    let mut reader = decoder
        .read_info()
        .map_err(|e| ResourcePackError::PngDecode {
            tile: mob_key.to_owned(),
            path: path.to_path_buf(),
            message: e.to_string(),
        })?;

    let info = reader.info();
    let width = info.width;
    let height = info.height;
    let valid_dim = |d: u32| {
        (MIN_ENTITY_TEX_SIZE..=MAX_ENTITY_TEX_SIZE).contains(&d)
            && (!require_power_of_two || d.is_power_of_two())
    };
    if !valid_dim(width) || !valid_dim(height) {
        return Err(ResourcePackError::UnsupportedTileSize {
            tile: mob_key.to_owned(),
            path: path.to_path_buf(),
            width,
            height,
        });
    }

    let Some(buf_size) = reader.output_buffer_size() else {
        return Err(ResourcePackError::PngDecode {
            tile: mob_key.to_owned(),
            path: path.to_path_buf(),
            message: "PNG output buffer size overflow".to_owned(),
        });
    };
    if buf_size > MAX_ENTITY_PNG_DECODE_BYTES {
        return Err(ResourcePackError::PngDecode {
            tile: mob_key.to_owned(),
            path: path.to_path_buf(),
            message: format!(
                "PNG decoded buffer ({buf_size} bytes) exceeds limit ({MAX_ENTITY_PNG_DECODE_BYTES} bytes)"
            ),
        });
    }

    let mut buf = vec![0u8; buf_size];
    let out_info = reader
        .next_frame(&mut buf)
        .map_err(|e| ResourcePackError::PngDecode {
            tile: mob_key.to_owned(),
            path: path.to_path_buf(),
            message: e.to_string(),
        })?;
    if out_info.width != width || out_info.height != height {
        return Err(ResourcePackError::PngDecode {
            tile: mob_key.to_owned(),
            path: path.to_path_buf(),
            message: format!(
                "PNG frame dimensions {}x{} do not match header {}x{}",
                out_info.width, out_info.height, width, height
            ),
        });
    }
    if out_info.bit_depth != png::BitDepth::Eight {
        return Err(ResourcePackError::PngDecode {
            tile: mob_key.to_owned(),
            path: path.to_path_buf(),
            message: format!("unexpected decoded PNG bit depth {:?}", out_info.bit_depth),
        });
    }

    let raw = &buf[..out_info.buffer_size()];
    let pixel_count = (width as usize) * (height as usize);
    let pixels = convert_png_pixels_to_rgba8(mob_key, path, out_info.color_type, raw, pixel_count)?;

    Ok(EntityTexture {
        mob_key: mob_key.to_owned(),
        width,
        height,
        pixels,
    })
}

/// Loads Bedrock entity textures (`.png` or `.tga`) from an external user-supplied
/// Bedrock `resource_pack/` directory given `{mob_key -> relative_path_without_ext}`.
///
/// Missing or unreadable individual textures are skipped gracefully so the caller
/// falls back to procedural colors without failing the whole pack. Path traversal
/// and symlink escapes outside `pack_root` are strictly rejected.
#[must_use]
pub fn load_bedrock_entity_textures(
    pack_root: &Path,
    mob_texture_paths: &BTreeMap<String, String>,
) -> EntityTexturePack {
    let mut pack = EntityTexturePack::new();
    let Ok(canonical_root) = fs::canonicalize(pack_root) else {
        return pack;
    };
    for (mob_key, rel_no_ext) in mob_texture_paths {
        let png_rel = format!("{rel_no_ext}.png");
        if validate_relative_tile_path(mob_key, &png_rel).is_ok() {
            if let Ok(bytes) = read_bounded_contained_file(
                &canonical_root,
                Path::new(&png_rel),
                MAX_ENTITY_TEX_FILE_BYTES,
            ) {
                if let Ok(tex) =
                    decode_entity_png_inner(mob_key, Path::new(&png_rel), &bytes, false)
                {
                    pack.insert(tex);
                    continue;
                }
            }
        }
        let tga_rel = format!("{rel_no_ext}.tga");
        if validate_relative_tile_path(mob_key, &tga_rel).is_ok() {
            if let Ok(bytes) = read_bounded_contained_file(
                &canonical_root,
                Path::new(&tga_rel),
                MAX_ENTITY_TEX_FILE_BYTES,
            ) {
                if let Some(tex) = decode_entity_tga(mob_key, &bytes) {
                    pack.insert(tex);
                }
            }
        }
    }
    pack
}

/// Pure-Rust decoder for 24-bit and 32-bit uncompressed (type 2) or RLE (type 10)
/// Targa (`.tga`) entity textures used by a subset of Bedrock vanilla mobs.
fn decode_entity_tga(mob_key: &str, bytes: &[u8]) -> Option<EntityTexture> {
    if bytes.len() < 18 {
        return None;
    }
    let id_len = usize::from(bytes[0]);
    let color_map_type = bytes[1];
    let image_type = bytes[2];
    if color_map_type != 0 || (image_type != 2 && image_type != 10) {
        return None;
    }
    let width = u32::from(u16::from_le_bytes([bytes[12], bytes[13]]));
    let height = u32::from(u16::from_le_bytes([bytes[14], bytes[15]]));
    let bpp = bytes[16];
    let descriptor = bytes[17];
    if (bpp != 24 && bpp != 32)
        || !(MIN_ENTITY_TEX_SIZE..=MAX_ENTITY_TEX_SIZE).contains(&width)
        || !(MIN_ENTITY_TEX_SIZE..=MAX_ENTITY_TEX_SIZE).contains(&height)
    {
        return None;
    }
    let stride = usize::from(bpp / 8);
    let total_pixels = (width as usize).checked_mul(height as usize)?;
    if total_pixels.checked_mul(4)? > MAX_ENTITY_PNG_DECODE_BYTES {
        return None;
    }
    let mut pos = 18_usize.checked_add(id_len)?;
    if pos > bytes.len() {
        return None;
    }
    let mut raw_pixels = Vec::with_capacity(total_pixels);
    let read_px = |data: &[u8], offset: usize| -> Option<[u8; 4]> {
        let slice = data.get(offset..offset + stride)?;
        let a = if stride == 4 { slice[3] } else { 255 };
        Some([slice[2], slice[1], slice[0], a])
    };

    if image_type == 2 {
        for _ in 0..total_pixels {
            raw_pixels.push(read_px(bytes, pos)?);
            pos += stride;
        }
    } else {
        while raw_pixels.len() < total_pixels {
            let header = *bytes.get(pos)?;
            pos += 1;
            let run_len = usize::from(header & 0x7F) + 1;
            if raw_pixels.len() + run_len > total_pixels {
                return None;
            }
            if header & 0x80 != 0 {
                let px = read_px(bytes, pos)?;
                pos += stride;
                for _ in 0..run_len {
                    raw_pixels.push(px);
                }
            } else {
                for _ in 0..run_len {
                    raw_pixels.push(read_px(bytes, pos)?);
                    pos += stride;
                }
            }
        }
    }

    // Bit 5 of descriptor: 1 = top-to-bottom origin, 0 = bottom-to-top (flip vertically).
    let top_origin = (descriptor & 0x20) != 0;
    let pixels = if top_origin {
        raw_pixels
    } else {
        let w = width as usize;
        let h = height as usize;
        let mut flipped = vec![[0u8; 4]; total_pixels];
        for y in 0..h {
            let src_row = (h - 1 - y) * w;
            let dst_row = y * w;
            flipped[dst_row..dst_row + w].copy_from_slice(&raw_pixels[src_row..src_row + w]);
        }
        flipped
    };

    Some(EntityTexture {
        mob_key: mob_key.to_owned(),
        width,
        height,
        pixels,
    })
}
