//! Folder-based resource-pack loader with per-tile procedural fallback.
//!
//! # Pack Layout
//! A resource pack is a directory containing a `pack.toml` manifest and one or
//! more PNG tile files referenced by relative paths:
//! ```toml
//! [pack]
//! name = "My Voxel Pack"
//! license = "CC0-1.0"
//! author = "Artist Name"
//! source = "https://example.org/pack"
//!
//! [tiles]
//! stone = "tiles/stone.png"
//! dirt = "tiles/dirt.png"
//! ```
//!
//! # Resize / Downscale Policy
//! - **`16×16` native PNGs** are loaded verbatim (exact 1:1 pixel fidelity).
//! - **Larger power-of-two square PNGs** (`32×32`, `64×64`, `128×128`,
//!   `256×256`, up to [`MAX_TILE_SIZE`]) are iteratively 2×2 box-downsampled
//!   in linear RGB space with alpha-weighted colour averaging (and cutout
//!   alpha-coverage preservation for `oak_leaves`). Box downsampling avoids the
//!   severe aliasing of nearest-neighbour decimation while supporting clean
//!   high-resolution CC0 packs such as Kenney's `128×128` Voxel Pack.
//! - **Rejected sizes:** non-square images, dimensions below `16×16` (e.g.
//!   `1×1` placeholders), non-power-of-two dimensions, and dimensions above
//!   [`MAX_TILE_SIZE`] (`256×256`) return
//!   [`ResourcePackError::UnsupportedTileSize`].
//!
//! Any builtin tile omitted from `[tiles]` falls back cleanly to the
//! corresponding procedural tile from [`ProceduralAtlas`].

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io::Cursor;
use std::path::{Component, Path, PathBuf};

use zc_meshing::{tiles, BUILTIN_TILE_COUNT};

use crate::atlas::{
    cutout_coverage, downsample_tile_2x2, generate_tile_pixels, ProceduralAtlas, TILE_SIZE,
};

/// Manifest filename expected at the root of a resource-pack directory.
pub const MANIFEST_FILENAME: &str = "pack.toml";

/// Maximum accepted square PNG dimension (`256×256` pixels).
pub const MAX_TILE_SIZE: u32 = 256;

/// Canonical manifest tile names indexed by `zc_meshing::tiles::*` ID (`0..=27`).
pub const TILE_NAMES: [&str; BUILTIN_TILE_COUNT] = [
    "missing",
    "stone",
    "dirt",
    "grass_top",
    "grass_side",
    "sand",
    "gravel",
    "bedrock",
    "cobblestone",
    "oak_log_end",
    "oak_log_side",
    "oak_leaves",
    "oak_planks",
    "glass",
    "water",
    "lava",
    "coal_ore",
    "iron_ore",
    "gold_ore",
    "diamond_ore",
    "torch_top",
    "torch_side",
    "torch_bottom",
    "lantern_cap",
    "lantern_side",
    "glowstone",
    "redstone_lamp_off",
    "redstone_lamp_on",
];

/// Resolves a manifest tile name (e.g. `"stone"`, `"oak_leaves"`) to its
/// `zc_meshing::tiles::*` ID (`0..28`).
#[must_use]
pub fn tile_id_by_name(name: &str) -> Option<u16> {
    TILE_NAMES
        .iter()
        .position(|&candidate| candidate == name)
        .and_then(|idx| u16::try_from(idx).ok())
}

/// Returns the canonical manifest name for a builtin tile ID (`0..28`).
#[must_use]
pub fn tile_name(tile_id: u16) -> Option<&'static str> {
    TILE_NAMES.get(usize::from(tile_id)).copied()
}

/// Typed error returned when parsing or loading a folder resource pack fails.
#[derive(Debug)]
pub enum ResourcePackError {
    /// Filesystem read error (missing pack directory, manifest, or tile file).
    Io {
        /// Path that failed to open or read.
        path: PathBuf,
        /// Underlying OS I/O error.
        source: std::io::Error,
    },
    /// Manifest syntax error on a specific 1-based line.
    ManifestSyntax {
        /// 1-based line number in `pack.toml`.
        line: usize,
        /// Human-readable reason.
        message: String,
    },
    /// Required field missing from the `[pack]` header section.
    MissingManifestField(&'static str),
    /// Unrecognized tile name inside `[tiles]`.
    UnknownTileName {
        /// 1-based line number in `pack.toml`.
        line: usize,
        /// Unknown tile key.
        name: String,
    },
    /// Duplicate tile mapping inside `[tiles]`.
    DuplicateTile {
        /// 1-based line number in `pack.toml`.
        line: usize,
        /// Repeated tile key.
        name: String,
    },
    /// Unsafe or invalid relative tile path (e.g. absolute path or `..`).
    InvalidTilePath {
        /// Tile name whose path was rejected.
        tile: String,
        /// Raw path string from the manifest.
        path: String,
    },
    /// PNG decoding failed (corrupt header, truncated data, invalid chunks).
    PngDecode {
        /// Tile name being decoded.
        tile: String,
        /// Resolved PNG file path.
        path: PathBuf,
        /// Decoder error detail.
        message: String,
    },
    /// PNG dimensions violate the square power-of-two `16..=256` policy.
    UnsupportedTileSize {
        /// Tile name being validated.
        tile: String,
        /// Resolved PNG file path.
        path: PathBuf,
        /// Decoded image width in pixels.
        width: u32,
        /// Decoded image height in pixels.
        height: u32,
    },
}

impl fmt::Display for ResourcePackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(f, "failed to read '{}': {source}", path.display())
            }
            Self::ManifestSyntax { line, message } => {
                write!(f, "{MANIFEST_FILENAME}:{line}: {message}")
            }
            Self::MissingManifestField(field) => {
                write!(
                    f,
                    "{MANIFEST_FILENAME}: missing required [pack] field '{field}'"
                )
            }
            Self::UnknownTileName { line, name } => {
                write!(f, "{MANIFEST_FILENAME}:{line}: unknown tile name '{name}'")
            }
            Self::DuplicateTile { line, name } => {
                write!(
                    f,
                    "{MANIFEST_FILENAME}:{line}: duplicate mapping for tile '{name}'"
                )
            }
            Self::InvalidTilePath { tile, path } => {
                write!(
                    f,
                    "invalid relative path '{path}' for tile '{tile}' (must stay inside pack directory)"
                )
            }
            Self::PngDecode {
                tile,
                path,
                message,
            } => {
                write!(
                    f,
                    "failed to decode PNG for tile '{tile}' ('{}'): {message}",
                    path.display()
                )
            }
            Self::UnsupportedTileSize {
                tile,
                path,
                width,
                height,
            } => {
                write!(
                    f,
                    "unsupported PNG size {width}x{height} for tile '{tile}' ('{}'): \
                     expected square power-of-two between {TILE_SIZE}x{TILE_SIZE} and {MAX_TILE_SIZE}x{MAX_TILE_SIZE}",
                    path.display()
                )
            }
        }
    }
}

impl std::error::Error for ResourcePackError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Parsed `pack.toml` manifest metadata and tile file mapping.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourcePackManifest {
    /// Human-readable pack display name.
    pub name: String,
    /// SPDX or clear licence identifier (e.g. `"CC0-1.0"`, `"CC-BY-4.0"`).
    pub license: String,
    /// Optional author / attribution string.
    pub author: Option<String>,
    /// Optional primary source URL.
    pub source: Option<String>,
    /// Deterministic mapping of builtin tile ID (`0..28`) to relative PNG path.
    pub tiles: BTreeMap<u16, String>,
}

impl ResourcePackManifest {
    /// Parses a `pack.toml` manifest string without external parser crates.
    pub fn parse(input: &str) -> Result<Self, ResourcePackError> {
        #[derive(Copy, Clone, PartialEq, Eq)]
        enum Section {
            None,
            Pack,
            Tiles,
        }

        let mut section = Section::None;
        let mut name: Option<String> = None;
        let mut license: Option<String> = None;
        let mut author: Option<String> = None;
        let mut source: Option<String> = None;
        let mut tiles_map = BTreeMap::new();

        for (idx, raw_line) in input.lines().enumerate() {
            let line_no = idx + 1;
            let trimmed = strip_inline_comment(raw_line).trim();
            if trimmed.is_empty() {
                continue;
            }

            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                let header = trimmed[1..trimmed.len() - 1].trim();
                section = match header {
                    "pack" => Section::Pack,
                    "tiles" => Section::Tiles,
                    other => {
                        return Err(ResourcePackError::ManifestSyntax {
                            line: line_no,
                            message: format!(
                                "unknown section '[{other}]' (expected [pack] or [tiles])"
                            ),
                        });
                    }
                };
                continue;
            }

            let Some((raw_key, raw_val)) = trimmed.split_once('=') else {
                return Err(ResourcePackError::ManifestSyntax {
                    line: line_no,
                    message: "expected 'key = \"value\"' entry".to_owned(),
                });
            };
            let key = raw_key.trim();
            if key.is_empty() {
                return Err(ResourcePackError::ManifestSyntax {
                    line: line_no,
                    message: "empty key before '='".to_owned(),
                });
            }
            let val = parse_manifest_value(raw_val.trim(), line_no)?;

            match section {
                Section::None => {
                    return Err(ResourcePackError::ManifestSyntax {
                        line: line_no,
                        message: "key-value entry outside [pack] or [tiles] section".to_owned(),
                    });
                }
                Section::Pack => match key {
                    "name" => name = Some(val),
                    "license" => license = Some(val),
                    "author" => author = Some(val),
                    "source" => source = Some(val),
                    other => {
                        return Err(ResourcePackError::ManifestSyntax {
                            line: line_no,
                            message: format!("unknown [pack] field '{other}'"),
                        });
                    }
                },
                Section::Tiles => {
                    let Some(tile_id) = tile_id_by_name(key) else {
                        return Err(ResourcePackError::UnknownTileName {
                            line: line_no,
                            name: key.to_owned(),
                        });
                    };
                    if tiles_map.contains_key(&tile_id) {
                        return Err(ResourcePackError::DuplicateTile {
                            line: line_no,
                            name: key.to_owned(),
                        });
                    }
                    validate_relative_tile_path(key, &val)?;
                    tiles_map.insert(tile_id, val);
                }
            }
        }

        let name = name
            .filter(|s| !s.trim().is_empty())
            .ok_or(ResourcePackError::MissingManifestField("name"))?;
        let license = license
            .filter(|s| !s.trim().is_empty())
            .ok_or(ResourcePackError::MissingManifestField("license"))?;

        Ok(Self {
            name,
            license,
            author: author.filter(|s| !s.trim().is_empty()),
            source: source.filter(|s| !s.trim().is_empty()),
            tiles: tiles_map,
        })
    }
}

/// Summary of a loaded resource pack for startup logging and inspection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourcePackSummary {
    /// Pack display name from `pack.toml`.
    pub name: String,
    /// Licence string from `pack.toml`.
    pub license: String,
    /// Optional author string from `pack.toml`.
    pub author: Option<String>,
    /// Optional primary source URL from `pack.toml`.
    pub source: Option<String>,
    /// Number of tiles replaced by PNGs from the pack.
    pub replaced_count: usize,
    /// Number of tiles using procedural fallback (`BUILTIN_TILE_COUNT - replaced_count`).
    pub fallback_count: usize,
    /// Per-tile boolean array (`true` = loaded from pack, `false` = procedural fallback).
    pub replaced_tiles: [bool; BUILTIN_TILE_COUNT],
}

impl ResourcePackSummary {
    /// Returns `true` if `tile_id` was loaded from the resource pack rather than fallback.
    #[must_use]
    pub fn is_tile_replaced(&self, tile_id: u16) -> bool {
        self.replaced_tiles
            .get(usize::from(tile_id))
            .copied()
            .unwrap_or(false)
    }
}

/// Loads a folder resource pack from `dir`, decoding and validating every
/// mapped PNG and falling back per-tile to the procedural atlas for unmapped tiles.
pub fn load_resource_pack(
    dir: &Path,
) -> Result<(ProceduralAtlas, ResourcePackSummary), ResourcePackError> {
    let manifest_path = dir.join(MANIFEST_FILENAME);
    let manifest_text =
        fs::read_to_string(&manifest_path).map_err(|source| ResourcePackError::Io {
            path: manifest_path.clone(),
            source,
        })?;
    let manifest = ResourcePackManifest::parse(&manifest_text)?;

    let mut tile_pixels: Vec<[[u8; 4]; 256]> = (0..BUILTIN_TILE_COUNT)
        .map(|idx| {
            let id = u16::try_from(idx).unwrap_or(0);
            generate_tile_pixels(id)
        })
        .collect();
    let mut replaced_tiles = [false; BUILTIN_TILE_COUNT];

    for (&tile_id, rel_path) in &manifest.tiles {
        let name = tile_name(tile_id).unwrap_or("unknown");
        let full_path = dir.join(rel_path);
        let bytes = fs::read(&full_path).map_err(|source| ResourcePackError::Io {
            path: full_path.clone(),
            source,
        })?;
        let is_cutout = tile_id == tiles::OAK_LEAVES;
        let decoded = decode_and_fit_tile_png(name, &full_path, &bytes, is_cutout)?;
        tile_pixels[usize::from(tile_id)] = decoded;
        replaced_tiles[usize::from(tile_id)] = true;
    }

    let atlas = ProceduralAtlas::from_tiles(&tile_pixels);
    let replaced_count = manifest.tiles.len();
    let fallback_count = BUILTIN_TILE_COUNT.saturating_sub(replaced_count);

    let summary = ResourcePackSummary {
        name: manifest.name,
        license: manifest.license,
        author: manifest.author,
        source: manifest.source,
        replaced_count,
        fallback_count,
        replaced_tiles,
    };

    Ok((atlas, summary))
}

/// Decodes a PNG into RGBA8 pixels, enforces the square power-of-two
/// `16..=256` size policy, and box-downsamples larger tiles to `16×16`.
fn decode_and_fit_tile_png(
    tile: &str,
    path: &Path,
    bytes: &[u8],
    is_cutout: bool,
) -> Result<[[u8; 4]; 256], ResourcePackError> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(
        png::Transformations::EXPAND | png::Transformations::STRIP_16 | png::Transformations::ALPHA,
    );
    let mut reader = decoder
        .read_info()
        .map_err(|e| ResourcePackError::PngDecode {
            tile: tile.to_owned(),
            path: path.to_path_buf(),
            message: e.to_string(),
        })?;

    let info = reader.info();
    let width = info.width;
    let height = info.height;
    if width != height || !(TILE_SIZE..=MAX_TILE_SIZE).contains(&width) || !width.is_power_of_two()
    {
        return Err(ResourcePackError::UnsupportedTileSize {
            tile: tile.to_owned(),
            path: path.to_path_buf(),
            width,
            height,
        });
    }

    let Some(buf_size) = reader.output_buffer_size() else {
        return Err(ResourcePackError::PngDecode {
            tile: tile.to_owned(),
            path: path.to_path_buf(),
            message: "PNG output buffer size overflow".to_owned(),
        });
    };
    let mut buf = vec![0u8; buf_size];
    let out_info = reader
        .next_frame(&mut buf)
        .map_err(|e| ResourcePackError::PngDecode {
            tile: tile.to_owned(),
            path: path.to_path_buf(),
            message: e.to_string(),
        })?;
    let raw = &buf[..out_info.buffer_size()];
    let pixel_count = (width as usize) * (height as usize);

    let mut pixels =
        convert_png_pixels_to_rgba8(tile, path, out_info.color_type, raw, pixel_count)?;

    let target_coverage = if is_cutout {
        Some(cutout_coverage(&pixels))
    } else {
        None
    };

    let mut dim = width as usize;
    while dim > TILE_SIZE as usize {
        pixels = downsample_tile_2x2(&pixels, dim, target_coverage);
        dim /= 2;
    }

    let mut out = [[0u8; 4]; 256];
    out.copy_from_slice(&pixels);
    Ok(out)
}

fn strip_inline_comment(line: &str) -> &str {
    let mut in_quotes = false;
    let mut escaped = false;
    for (i, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_quotes => escaped = true,
            '"' => in_quotes = !in_quotes,
            '#' if !in_quotes => return &line[..i],
            _ => {}
        }
    }
    line
}

fn parse_manifest_value(raw: &str, line_no: usize) -> Result<String, ResourcePackError> {
    if raw.is_empty() {
        return Err(ResourcePackError::ManifestSyntax {
            line: line_no,
            message: "empty value after '='".to_owned(),
        });
    }
    if let Some(inner) = raw.strip_prefix('"') {
        let Some(content) = inner.strip_suffix('"') else {
            return Err(ResourcePackError::ManifestSyntax {
                line: line_no,
                message: "unterminated quoted string".to_owned(),
            });
        };
        let mut out = String::with_capacity(content.len());
        let mut chars = content.chars();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                match chars.next() {
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some(other) => {
                        return Err(ResourcePackError::ManifestSyntax {
                            line: line_no,
                            message: format!("unsupported escape sequence '\\{other}'"),
                        });
                    }
                    None => {
                        return Err(ResourcePackError::ManifestSyntax {
                            line: line_no,
                            message: "trailing backslash in quoted string".to_owned(),
                        });
                    }
                }
            } else {
                out.push(ch);
            }
        }
        Ok(out)
    } else if raw.contains('"') {
        Err(ResourcePackError::ManifestSyntax {
            line: line_no,
            message: "unexpected quote inside unquoted value".to_owned(),
        })
    } else {
        Ok(raw.to_owned())
    }
}

fn validate_relative_tile_path(tile: &str, raw_path: &str) -> Result<(), ResourcePackError> {
    if raw_path.is_empty() || raw_path.contains('\\') {
        return Err(ResourcePackError::InvalidTilePath {
            tile: tile.to_owned(),
            path: raw_path.to_owned(),
        });
    }
    let path = Path::new(raw_path);
    if path.is_absolute() {
        return Err(ResourcePackError::InvalidTilePath {
            tile: tile.to_owned(),
            path: raw_path.to_owned(),
        });
    }
    let mut has_normal = false;
    for comp in path.components() {
        match comp {
            Component::Normal(_) => has_normal = true,
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(ResourcePackError::InvalidTilePath {
                    tile: tile.to_owned(),
                    path: raw_path.to_owned(),
                });
            }
        }
    }
    if !has_normal {
        return Err(ResourcePackError::InvalidTilePath {
            tile: tile.to_owned(),
            path: raw_path.to_owned(),
        });
    }
    Ok(())
}

fn convert_png_pixels_to_rgba8(
    tile: &str,
    path: &Path,
    color_type: png::ColorType,
    raw: &[u8],
    pixel_count: usize,
) -> Result<Vec<[u8; 4]>, ResourcePackError> {
    let err_len = |kind: &str| ResourcePackError::PngDecode {
        tile: tile.to_owned(),
        path: path.to_path_buf(),
        message: format!("unexpected {kind} byte length {}", raw.len()),
    };
    match color_type {
        png::ColorType::Rgba => {
            if raw.len() != pixel_count * 4 {
                return Err(err_len("RGBA"));
            }
            Ok(raw.as_chunks::<4>().0.to_vec())
        }
        png::ColorType::Rgb => {
            if raw.len() != pixel_count * 3 {
                return Err(err_len("RGB"));
            }
            Ok(raw
                .as_chunks::<3>()
                .0
                .iter()
                .map(|&[r, g, b]| [r, g, b, 255])
                .collect())
        }
        png::ColorType::GrayscaleAlpha => {
            if raw.len() != pixel_count * 2 {
                return Err(err_len("GrayscaleAlpha"));
            }
            Ok(raw
                .as_chunks::<2>()
                .0
                .iter()
                .map(|&[g, a]| [g, g, g, a])
                .collect())
        }
        png::ColorType::Grayscale => {
            if raw.len() != pixel_count {
                return Err(err_len("Grayscale"));
            }
            Ok(raw.iter().map(|&g| [g, g, g, 255]).collect())
        }
        png::ColorType::Indexed => Err(ResourcePackError::PngDecode {
            tile: tile.to_owned(),
            path: path.to_path_buf(),
            message: "unsupported unexpanded Indexed PNG color type".to_owned(),
        }),
    }
}
