//! Folder-based resource-pack loader with per-tile procedural fallback.
//!
//! # Pack Layout
//! A resource pack is a directory containing a `pack.toml` manifest and one or
//! more PNG tile files referenced by relative paths:
//! ```toml
//! [pack]
//! format_version = 1
//! name = "My Voxel Pack"
//! license = "CC0-1.0"
//! author = "Artist Name"
//! source = "https://example.org/pack"
//!
//! [tiles]
//! stone = "tiles/stone.png"
//! dirt = "tiles/dirt.png"
//!
//! [tint]
//! # Optional: disable shader biome-tint multiplication for pre-tinted tiles.
//! grass_top = false
//! oak_leaves = false
//! water = false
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
//! # Security & Containment
//! User-supplied packs are untrusted input:
//! - Manifest and tile file reads are bounded ([`MAX_MANIFEST_BYTES`],
//!   [`MAX_TILE_FILE_BYTES`]) and PNG decoder memory is capped
//!   ([`MAX_PNG_DECODE_BYTES`]).
//! - Relative paths reject `..`, leading `/`, backslashes `\`, colons `:`
//!   (Windows drive letters and alternate data streams), NUL/control characters,
//!   symlinks along any component, non-regular files, and canonical targets
//!   outside the pack directory.
//! - For `wasm32` or archive/adapter loaders without `std::fs`, use
//!   [`load_resource_pack_from_memory`].
//!
//! Any builtin tile omitted from `[tiles]` falls back cleanly to the
//! corresponding procedural tile from [`ProceduralAtlas`].

use std::collections::BTreeMap;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Cursor, Read};
use std::path::{Component, Path, PathBuf};

use zc_meshing::{tiles, BUILTIN_TILE_COUNT};

use crate::atlas::{
    cutout_coverage, downsample_tile_2x2, generate_tile_pixels, ProceduralAtlas, TILE_SIZE,
};

/// Manifest filename expected at the root of a resource-pack directory.
pub const MANIFEST_FILENAME: &str = "pack.toml";

/// Highest `pack.toml` `format_version` supported by this loader.
pub const MANIFEST_FORMAT_VERSION: u32 = 1;

/// Maximum accepted square PNG dimension (`256×256` pixels).
pub const MAX_TILE_SIZE: u32 = 256;

/// Maximum allowed `pack.toml` size in bytes (`64 KiB`).
pub const MAX_MANIFEST_BYTES: usize = 64 * 1024;

/// Maximum allowed compressed PNG file size per tile in bytes (`2 MiB`).
pub const MAX_TILE_FILE_BYTES: usize = 2 * 1024 * 1024;

/// Maximum memory budget granted to the PNG decoder per tile (`2 MiB`).
pub const MAX_PNG_DECODE_BYTES: usize = 2 * 1024 * 1024;

/// Canonical manifest tile names indexed by `zc_meshing::tiles::*` ID (`0..=39`).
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
    "obsidian",
    "redstone_wire",
    "redstone_torch",
    "lever",
    "tnt_side",
    "tnt_top",
    "piston_side",
    "piston_top",
    "piston_head",
    "command_block",
    "chain_command_block",
    "repeat_command_block",
    "grass_snow_side",
    "snow",
    "stripped_oak_log_end",
    "stripped_oak_log_side",
    "crafting_table_top",
    "crafting_table_side",
    "crafting_table_front",
    "granite",
    "polished_granite",
    "diorite",
    "polished_diorite",
    "andesite",
    "polished_andesite",
    "coarse_dirt",
    "podzol_top",
    "podzol_side",
    "spruce_planks",
    "birch_planks",
    "jungle_planks",
    "acacia_planks",
    "cherry_planks",
    "dark_oak_planks",
    "pale_oak_planks",
    "mangrove_planks",
    "bamboo_planks",
    "bamboo_mosaic",
    "pale_oak_log",
    "oak_sapling",
    "spruce_sapling",
    "birch_sapling",
    "jungle_sapling",
    "acacia_sapling",
    "cherry_sapling",
    "dark_oak_sapling",
    "pale_oak_sapling",
    "mangrove_propagule",
    "red_sand",
    "deepslate_gold_ore",
    "deepslate_iron_ore",
    "deepslate_coal_ore",
    "nether_gold_ore",
    "spruce_log_top",
    "spruce_log",
    "stripped_spruce_log_top",
    "stripped_spruce_log",
    "birch_log_top",
    "birch_log",
    "stripped_birch_log_top",
    "stripped_birch_log",
    "jungle_log_top",
    "jungle_log",
    "stripped_jungle_log_top",
    "stripped_jungle_log",
    "acacia_log_top",
    "acacia_log",
    "stripped_acacia_log_top",
    "stripped_acacia_log",
    "cherry_log_top",
    "cherry_log",
    "stripped_cherry_log_top",
    "stripped_cherry_log",
    "dark_oak_log_top",
    "dark_oak_log",
    "stripped_dark_oak_log_top",
    "stripped_dark_oak_log",
    "mangrove_log_top",
    "mangrove_log",
    "stripped_mangrove_log_top",
    "stripped_mangrove_log",
    "pale_oak_log_top",
    "stripped_pale_oak_log_top",
    "stripped_pale_oak_log",
    "bamboo_block_top",
    "bamboo_block",
    "stripped_bamboo_block_top",
    "stripped_bamboo_block",
    "mangrove_roots_top",
    "mangrove_roots_side",
    "muddy_mangrove_roots_top",
    "muddy_mangrove_roots_side",
    "mud",
    "spruce_leaves",
    "birch_leaves",
    "jungle_leaves",
    "acacia_leaves",
    "cherry_leaves",
    "dark_oak_leaves",
    "pale_oak_leaves",
    "mangrove_leaves",
    "azalea_leaves",
    "flowering_azalea_leaves",
    "sponge",
    "wet_sponge",
    "lapis_ore",
    "deepslate_lapis_ore",
    "lapis_block",
    "sandstone_top",
    "sandstone",
    "sandstone_bottom",
    "chiseled_sandstone",
    "cut_sandstone",
    "note_block",
    "white_wool",
    "orange_wool",
    "magenta_wool",
    "light_blue_wool",
    "yellow_wool",
    "lime_wool",
    "pink_wool",
    "gray_wool",
    "light_gray_wool",
    "cyan_wool",
    "purple_wool",
    "blue_wool",
    "brown_wool",
    "green_wool",
    "red_wool",
    "black_wool",
    "cobweb",
    "short_grass",
    "fern",
    "dead_bush",
    "bush",
    "short_dry_grass",
    "dandelion",
    "golden_dandelion",
    "torchflower",
    "poppy",
    "blue_orchid",
    "allium",
    "azure_bluet",
    "red_tulip",
    "orange_tulip",
    "white_tulip",
    "pink_tulip",
    "oxeye_daisy",
    "cornflower",
    "wither_rose",
    "lily_of_the_valley",
    "brown_mushroom",
    "red_mushroom",
    "gold_block",
    "iron_block",
    "bricks",
    "bookshelf",
    "mossy_cobblestone",
    "diamond_block",
    "deepslate_diamond_ore",
    "farmland",
    "farmland_moist",
    "wheat_stage0",
    "wheat_stage1",
    "wheat_stage2",
    "wheat_stage3",
    "wheat_stage4",
    "wheat_stage5",
    "wheat_stage6",
    "wheat_stage7",
    "redstone_ore",
    "deepslate_redstone_ore",
    "stone_bricks",
    "mossy_stone_bricks",
    "cracked_stone_bricks",
    "chiseled_stone_bricks",
    "clay",
    "terracotta",
    "netherrack",
    "soul_sand",
    "pumpkin_top",
    "pumpkin_side",
    "carved_pumpkin",
    "melon_top",
    "melon_side",
    "mycelium_top",
    "mycelium_side",
    "nether_bricks",
    "end_stone",
    "end_stone_bricks",
    "prismarine",
    "prismarine_bricks",
    "dark_prismarine",
    "hay_block_top",
    "hay_block_side",
    "bone_block_top",
    "bone_block_side",
    "purpur_block",
    "purpur_pillar_top",
    "purpur_pillar_side",
    "quartz_block_top",
    "quartz_block_side",
    "quartz_block_bottom",
    "chiseled_quartz_block_top",
    "chiseled_quartz_block",
    "quartz_pillar_top",
    "quartz_pillar_side",
    "magma",
    "nether_wart_block",
    "white_concrete",
    "orange_concrete",
    "magenta_concrete",
    "light_blue_concrete",
    "yellow_concrete",
    "lime_concrete",
    "pink_concrete",
    "gray_concrete",
    "light_gray_concrete",
    "cyan_concrete",
    "purple_concrete",
    "blue_concrete",
    "brown_concrete",
    "green_concrete",
    "red_concrete",
    "black_concrete",
    "white_concrete_powder",
    "orange_concrete_powder",
    "magenta_concrete_powder",
    "light_blue_concrete_powder",
    "yellow_concrete_powder",
    "lime_concrete_powder",
    "pink_concrete_powder",
    "gray_concrete_powder",
    "light_gray_concrete_powder",
    "cyan_concrete_powder",
    "purple_concrete_powder",
    "blue_concrete_powder",
    "brown_concrete_powder",
    "green_concrete_powder",
    "red_concrete_powder",
    "black_concrete_powder",
    "white_terracotta",
    "orange_terracotta",
    "magenta_terracotta",
    "light_blue_terracotta",
    "yellow_terracotta",
    "lime_terracotta",
    "pink_terracotta",
    "gray_terracotta",
    "light_gray_terracotta",
    "cyan_terracotta",
    "purple_terracotta",
    "blue_terracotta",
    "brown_terracotta",
    "green_terracotta",
    "red_terracotta",
    "black_terracotta",
    "white_glazed_terracotta",
    "orange_glazed_terracotta",
    "magenta_glazed_terracotta",
    "light_blue_glazed_terracotta",
    "yellow_glazed_terracotta",
    "lime_glazed_terracotta",
    "pink_glazed_terracotta",
    "gray_glazed_terracotta",
    "light_gray_glazed_terracotta",
    "cyan_glazed_terracotta",
    "purple_glazed_terracotta",
    "blue_glazed_terracotta",
    "brown_glazed_terracotta",
    "green_glazed_terracotta",
    "red_glazed_terracotta",
    "black_glazed_terracotta",
    "white_stained_glass",
    "orange_stained_glass",
    "magenta_stained_glass",
    "light_blue_stained_glass",
    "yellow_stained_glass",
    "lime_stained_glass",
    "pink_stained_glass",
    "gray_stained_glass",
    "light_gray_stained_glass",
    "cyan_stained_glass",
    "purple_stained_glass",
    "blue_stained_glass",
    "brown_stained_glass",
    "green_stained_glass",
    "red_stained_glass",
    "black_stained_glass",
    "coal_block",
    "redstone_block",
    "emerald_ore",
    "deepslate_emerald_ore",
    "emerald_block",
    "blackstone",
    "polished_blackstone",
    "polished_blackstone_bricks",
    "gilded_blackstone",
    "basalt_top",
    "basalt_side",
    "smooth_basalt",
    "copper_ore",
    "deepslate_copper_ore",
    "raw_copper_block",
    "deepslate_top",
    "deepslate",
    "cobbled_deepslate",
    "polished_deepslate",
    "deepslate_bricks",
    "deepslate_tiles",
    "tuff",
    "polished_tuff",
    "tuff_bricks",
    "calcite",
    "amethyst_block",
    "budding_amethyst",
    "moss_block",
    "dripstone_block",
    "packed_mud",
    "mud_bricks",
    "sculk",
    "packed_ice",
    "blue_ice",
    "powder_snow",
    "ice",
    "soul_soil",
    "warped_wart_block",
    "shroomlight",
    "crying_obsidian",
    "ancient_debris_top",
    "ancient_debris_side",
    "netherite_block",
    "lodestone_top",
    "lodestone_side",
    "sea_lantern",
    "tube_coral_block",
    "brain_coral_block",
    "bubble_coral_block",
    "fire_coral_block",
    "horn_coral_block",
    "dead_tube_coral_block",
    "dead_brain_coral_block",
    "dead_bubble_coral_block",
    "dead_fire_coral_block",
    "dead_horn_coral_block",
    "copper_block",
    "cut_copper",
    "chiseled_copper",
    "copper_grate",
    "exposed_copper",
    "exposed_cut_copper",
    "exposed_chiseled_copper",
    "exposed_copper_grate",
    "weathered_copper",
    "weathered_cut_copper",
    "weathered_chiseled_copper",
    "weathered_copper_grate",
    "oxidized_copper",
    "oxidized_cut_copper",
    "oxidized_chiseled_copper",
    "oxidized_copper_grate",
    "resin_block",
    "resin_bricks",
    "pale_moss_block",
    "creaking_heart_top",
    "creaking_heart",
    "slime_block",
    "honey_block_top",
    "honey_block_side",
    "honey_block_bottom",
    "target_top",
    "target_side",
    "cartography_table_top",
    "cartography_table_side1",
    "fletching_table_top",
    "fletching_table_side",
    "smithing_table_top",
    "smithing_table_side",
    "smithing_table_bottom",
    "loom_top",
    "loom_side",
    "barrel_top",
    "barrel_side",
    "barrel_bottom",
    "cactus_top",
    "cactus_side",
    "cactus_bottom",
    "rooted_dirt",
    "smooth_stone",
    "red_sandstone_top",
    "red_sandstone",
    "red_sandstone_bottom",
    "chiseled_red_sandstone",
    "cut_red_sandstone",
    "crimson_nylium",
    "crimson_nylium_side",
    "warped_nylium",
    "warped_nylium_side",
    "chiseled_nether_bricks",
    "cracked_nether_bricks",
    "red_nether_bricks",
    "crimson_planks",
    "warped_planks",
    "polished_basalt_top",
    "polished_basalt_side",
    "quartz_bricks",
    "chiseled_deepslate",
    "cracked_deepslate_bricks",
    "cracked_deepslate_tiles",
    "reinforced_deepslate_top",
    "reinforced_deepslate_side",
    "reinforced_deepslate_bottom",
    "raw_iron_block",
    "raw_gold_block",
    "dried_kelp_top",
    "dried_kelp_side",
    "dried_kelp_bottom",
    "honeycomb_block",
    "cracked_polished_blackstone_bricks",
    "chiseled_tuff_bricks_top",
    "chiseled_tuff_bricks",
    "chiseled_resin_bricks",
    "nether_quartz_ore",
    "brown_mushroom_block",
    "red_mushroom_block",
    "mushroom_stem",
    "chiseled_tuff_top",
    "chiseled_tuff",
    "ochre_froglight_top",
    "ochre_froglight_side",
    "verdant_froglight_top",
    "verdant_froglight_side",
    "pearlescent_froglight_top",
    "pearlescent_froglight_side",
    "candle",
    "white_candle",
    "orange_candle",
    "magenta_candle",
    "light_blue_candle",
    "yellow_candle",
    "lime_candle",
    "pink_candle",
    "gray_candle",
    "light_gray_candle",
    "cyan_candle",
    "purple_candle",
    "blue_candle",
    "brown_candle",
    "green_candle",
    "red_candle",
    "black_candle",
];

// Compile-time drift guard: every `zc_meshing::tiles::*` constant must stay
// locked to its exact index in `TILE_NAMES` and fit inside a 64-bit tint mask.
const _: () = {
    assert!(BUILTIN_TILE_COUNT == 479);
    assert!(BUILTIN_TILE_COUNT <= 1024);
    assert!(tiles::MISSING == 0);
    assert!(tiles::STONE == 1);
    assert!(tiles::DIRT == 2);
    assert!(tiles::GRASS_TOP == 3);
    assert!(tiles::GRASS_SIDE == 4);
    assert!(tiles::SAND == 5);
    assert!(tiles::GRAVEL == 6);
    assert!(tiles::BEDROCK == 7);
    assert!(tiles::COBBLESTONE == 8);
    assert!(tiles::OAK_LOG_END == 9);
    assert!(tiles::OAK_LOG_SIDE == 10);
    assert!(tiles::OAK_LEAVES == 11);
    assert!(tiles::OAK_PLANKS == 12);
    assert!(tiles::GLASS == 13);
    assert!(tiles::WATER == 14);
    assert!(tiles::LAVA == 15);
    assert!(tiles::COAL_ORE == 16);
    assert!(tiles::IRON_ORE == 17);
    assert!(tiles::GOLD_ORE == 18);
    assert!(tiles::DIAMOND_ORE == 19);
    assert!(tiles::TORCH_TOP == 20);
    assert!(tiles::TORCH_SIDE == 21);
    assert!(tiles::TORCH_BOTTOM == 22);
    assert!(tiles::LANTERN_CAP == 23);
    assert!(tiles::LANTERN_SIDE == 24);
    assert!(tiles::GLOWSTONE == 25);
    assert!(tiles::REDSTONE_LAMP_OFF == 26);
    assert!(tiles::REDSTONE_LAMP_ON == 27);
    assert!(tiles::OBSIDIAN == 28);
    assert!(tiles::REDSTONE_WIRE == 29);
    assert!(tiles::REDSTONE_TORCH == 30);
    assert!(tiles::LEVER == 31);
    assert!(tiles::TNT_SIDE == 32);
    assert!(tiles::TNT_TOP == 33);
    assert!(tiles::PISTON_SIDE == 34);
    assert!(tiles::PISTON_TOP == 35);
    assert!(tiles::PISTON_HEAD == 36);
    assert!(tiles::COMMAND_BLOCK == 37);
    assert!(tiles::CHAIN_COMMAND_BLOCK == 38);
    assert!(tiles::REPEAT_COMMAND_BLOCK == 39);
    assert!(tiles::GRASS_SNOW_SIDE == 40);
    assert!(tiles::SNOW == 41);
};

/// Resolves a manifest tile name (e.g. `"stone"`, `"oak_leaves"`) to its
/// `zc_meshing::tiles::*` ID (`0..40`).
#[must_use]
pub fn tile_id_by_name(name: &str) -> Option<u16> {
    TILE_NAMES
        .iter()
        .position(|&candidate| candidate == name)
        .and_then(|idx| u16::try_from(idx).ok())
}

/// Returns the canonical manifest name for a builtin tile ID (`0..40`).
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
        source: io::Error,
    },
    /// Manifest or tile file exceeds the configured byte limit.
    FileTooLarge {
        /// Path or logical tile path that exceeded the cap.
        path: PathBuf,
        /// Maximum permitted size in bytes.
        max_bytes: usize,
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
    /// Manifest `format_version` is unsupported (`0` or newer than [`MANIFEST_FORMAT_VERSION`]).
    UnsupportedFormatVersion {
        /// Requested `format_version` value from `pack.toml`.
        version: u32,
        /// Maximum version supported by this build.
        max_supported: u32,
    },
    /// Unrecognized tile name inside `[tiles]` or `[tint]`.
    UnknownTileName {
        /// 1-based line number in `pack.toml`.
        line: usize,
        /// Unknown tile key.
        name: String,
    },
    /// Duplicate tile mapping inside `[tiles]` or `[tint]`.
    DuplicateTile {
        /// 1-based line number in `pack.toml`.
        line: usize,
        /// Repeated tile key.
        name: String,
    },
    /// Unsafe or invalid relative tile path (e.g. `..`, absolute path, drive letter, symlink escape).
    InvalidTilePath {
        /// Tile name whose path was rejected.
        tile: String,
        /// Raw path string from the manifest.
        path: String,
    },
    /// PNG decoding failed (corrupt header, truncated data, invalid chunks, or memory limit hit).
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
            Self::FileTooLarge { path, max_bytes } => {
                write!(
                    f,
                    "file '{}' exceeds maximum allowed size of {max_bytes} bytes",
                    path.display()
                )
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
            Self::UnsupportedFormatVersion {
                version,
                max_supported,
            } => {
                write!(
                    f,
                    "{MANIFEST_FILENAME}: unsupported format_version {version} (supported: 1..={max_supported})"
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
                    "invalid relative path '{path}' for tile '{tile}' (must be a safe relative path inside pack directory)"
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

/// Parsed `pack.toml` manifest metadata, tile file mapping, and tint overrides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourcePackManifest {
    /// Manifest schema version (defaults to `1` when omitted).
    pub format_version: u32,
    /// Human-readable pack display name.
    pub name: String,
    /// SPDX or clear licence identifier (e.g. `"CC0-1.0"`, `"CC-BY-4.0"`).
    pub license: String,
    /// Optional author / attribution string.
    pub author: Option<String>,
    /// Optional primary source URL.
    pub source: Option<String>,
    /// Deterministic mapping of builtin tile ID (`0..40`) to relative PNG path.
    pub tiles: BTreeMap<u16, String>,
    /// Optional per-tile shader tint toggles (`false` disables vertex biome tint
    /// for pre-tinted third-party tiles such as grass, leaves, or water).
    pub tint_overrides: BTreeMap<u16, bool>,
    /// Tile resolution the atlas is built at: 16 (default), 32 or 64.
    /// Pack PNGs may be larger (box-downsampled) but not smaller.
    pub tile_size: u32,
    /// Optional mapping of canonical mob key (e.g. `"villager"`) to relative entity UV PNG path.
    pub entities: BTreeMap<String, String>,
}

impl ResourcePackManifest {
    /// Parses a `pack.toml` manifest string without external parser crates.
    #[allow(clippy::too_many_lines)] // flat state-machine dispatch for [pack], [tiles], [tint]
    pub fn parse(input: &str) -> Result<Self, ResourcePackError> {
        #[derive(Copy, Clone, PartialEq, Eq)]
        enum Section {
            None,
            Pack,
            Tiles,
            Tint,
            Entities,
        }

        let input = input.strip_prefix('\u{feff}').unwrap_or(input);
        let mut section = Section::None;
        let mut seen_pack = false;
        let mut seen_tiles = false;
        let mut seen_tint = false;
        let mut seen_entities = false;

        let mut format_version: Option<u32> = None;
        let mut name: Option<String> = None;
        let mut license: Option<String> = None;
        let mut author: Option<String> = None;
        let mut source: Option<String> = None;
        let mut tile_size: Option<u32> = None;
        let mut tiles_map = BTreeMap::new();
        let mut tint_overrides = BTreeMap::new();
        let mut entities_map = BTreeMap::new();

        for (idx, raw_line) in input.lines().enumerate() {
            let line_no = idx + 1;
            let trimmed = strip_inline_comment(raw_line).trim();
            if trimmed.is_empty() {
                continue;
            }

            if trimmed.starts_with('[') {
                let Some(inner) = trimmed.strip_prefix('[').and_then(|s| s.strip_suffix(']'))
                else {
                    return Err(ResourcePackError::ManifestSyntax {
                        line: line_no,
                        message: "malformed section header (expected [pack], [tiles], or [tint])"
                            .to_owned(),
                    });
                };
                let header = inner.trim();
                section = match header {
                    "pack" => {
                        if seen_pack {
                            return Err(ResourcePackError::ManifestSyntax {
                                line: line_no,
                                message: "duplicate section '[pack]'".to_owned(),
                            });
                        }
                        seen_pack = true;
                        Section::Pack
                    }
                    "tiles" => {
                        if seen_tiles {
                            return Err(ResourcePackError::ManifestSyntax {
                                line: line_no,
                                message: "duplicate section '[tiles]'".to_owned(),
                            });
                        }
                        seen_tiles = true;
                        Section::Tiles
                    }
                    "tint" => {
                        if seen_tint {
                            return Err(ResourcePackError::ManifestSyntax {
                                line: line_no,
                                message: "duplicate section '[tint]'".to_owned(),
                            });
                        }
                        seen_tint = true;
                        Section::Tint
                    }
                    "entities" => {
                        if seen_entities {
                            return Err(ResourcePackError::ManifestSyntax {
                                line: line_no,
                                message: "duplicate section '[entities]'".to_owned(),
                            });
                        }
                        seen_entities = true;
                        Section::Entities
                    }
                    other => {
                        return Err(ResourcePackError::ManifestSyntax {
                            line: line_no,
                            message: format!(
                                "unknown section '[{other}]' (expected [pack], [tiles], or [tint])"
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
            let raw_val_trimmed = raw_val.trim();

            match section {
                Section::None => {
                    return Err(ResourcePackError::ManifestSyntax {
                        line: line_no,
                        message: "key-value entry outside [pack], [tiles], or [tint] section"
                            .to_owned(),
                    });
                }
                Section::Pack => match key {
                    "format_version" => {
                        if format_version.is_some() {
                            return Err(ResourcePackError::ManifestSyntax {
                                line: line_no,
                                message: "duplicate [pack] field 'format_version'".to_owned(),
                            });
                        }
                        let parsed: u32 = raw_val_trimmed.parse().map_err(|_| {
                            ResourcePackError::ManifestSyntax {
                                line: line_no,
                                message: format!(
                                    "invalid format_version '{raw_val_trimmed}': expected positive integer"
                                ),
                            }
                        })?;
                        if parsed == 0 || parsed > MANIFEST_FORMAT_VERSION {
                            return Err(ResourcePackError::UnsupportedFormatVersion {
                                version: parsed,
                                max_supported: MANIFEST_FORMAT_VERSION,
                            });
                        }
                        format_version = Some(parsed);
                    }
                    "tile_size" => {
                        if tile_size.is_some() {
                            return Err(ResourcePackError::ManifestSyntax {
                                line: line_no,
                                message: "duplicate [pack] field 'tile_size'".to_owned(),
                            });
                        }
                        let parsed: u32 = raw_val_trimmed.parse().map_err(|_| {
                            ResourcePackError::ManifestSyntax {
                                line: line_no,
                                message: format!(
                                    "invalid tile_size '{raw_val_trimmed}': expected 16, 32 or 64"
                                ),
                            }
                        })?;
                        if !matches!(parsed, 16 | 32 | 64) {
                            return Err(ResourcePackError::ManifestSyntax {
                                line: line_no,
                                message: format!(
                                    "invalid tile_size {parsed}: expected 16, 32 or 64"
                                ),
                            });
                        }
                        tile_size = Some(parsed);
                    }
                    "name" => {
                        set_unique_pack_field(&mut name, "name", raw_val_trimmed, line_no)?;
                    }
                    "license" => {
                        set_unique_pack_field(&mut license, "license", raw_val_trimmed, line_no)?;
                    }
                    "author" => {
                        set_unique_pack_field(&mut author, "author", raw_val_trimmed, line_no)?;
                    }
                    "source" => {
                        set_unique_pack_field(&mut source, "source", raw_val_trimmed, line_no)?;
                    }
                    other => {
                        return Err(ResourcePackError::ManifestSyntax {
                            line: line_no,
                            message: format!("unknown [pack] field '{other}'"),
                        });
                    }
                },
                Section::Tiles => {
                    let val = parse_manifest_value(raw_val_trimmed, line_no)?;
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
                Section::Tint => {
                    let Some(tile_id) = tile_id_by_name(key) else {
                        return Err(ResourcePackError::UnknownTileName {
                            line: line_no,
                            name: key.to_owned(),
                        });
                    };
                    if tint_overrides.contains_key(&tile_id) {
                        return Err(ResourcePackError::DuplicateTile {
                            line: line_no,
                            name: key.to_owned(),
                        });
                    }
                    let enabled = match raw_val_trimmed {
                        "true" => true,
                        "false" => false,
                        other => {
                            return Err(ResourcePackError::ManifestSyntax {
                                line: line_no,
                                message: format!(
                                    "invalid [tint] value '{other}' for tile '{key}' (expected true or false)"
                                ),
                            });
                        }
                    };
                    tint_overrides.insert(tile_id, enabled);
                }
                Section::Entities => {
                    let val = parse_manifest_value(raw_val_trimmed, line_no)?;
                    let valid_key = !key.is_empty()
                        && key.len() <= 64
                        && key
                            .bytes()
                            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
                    if !valid_key {
                        return Err(ResourcePackError::ManifestSyntax {
                            line: line_no,
                            message: format!(
                                "invalid [entities] key '{key}': expected lowercase ASCII [a-z0-9_]+"
                            ),
                        });
                    }
                    if entities_map.contains_key(key) {
                        return Err(ResourcePackError::ManifestSyntax {
                            line: line_no,
                            message: format!("duplicate [entities] key '{key}'"),
                        });
                    }
                    validate_relative_tile_path(key, &val)?;
                    entities_map.insert(key.to_owned(), val);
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
            format_version: format_version.unwrap_or(MANIFEST_FORMAT_VERSION),
            name,
            license,
            author: author.filter(|s| !s.trim().is_empty()),
            source: source.filter(|s| !s.trim().is_empty()),
            tiles: tiles_map,
            tint_overrides,
            tile_size: tile_size.unwrap_or(TILE_SIZE),
            entities: entities_map,
        })
    }

    /// Computes the bitmask of tiles with shader tinting disabled (`bit i == 1`
    /// means tile `i` skips vertex biome-tint multiplication).
    #[must_use]
    pub fn untinted_tile_mask(&self) -> [u64; 16] {
        let mut mask = [0u64; 16];
        for (&tile_id, &enabled) in &self.tint_overrides {
            if !enabled && usize::from(tile_id) < BUILTIN_TILE_COUNT {
                mask[usize::from(tile_id) / 64] |= 1u64 << (tile_id % 64);
            }
        }
        mask
    }
}

fn set_unique_pack_field(
    slot: &mut Option<String>,
    field: &str,
    raw_val: &str,
    line_no: usize,
) -> Result<(), ResourcePackError> {
    if slot.is_some() {
        return Err(ResourcePackError::ManifestSyntax {
            line: line_no,
            message: format!("duplicate [pack] field '{field}'"),
        });
    }
    *slot = Some(parse_manifest_value(raw_val, line_no)?);
    Ok(())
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
    /// Tile resolution the atlas was built at (16, 32 or 64).
    pub tile_size: u32,
    /// Number of entity UV texture entries declared in `[entities]`.
    pub entity_count: usize,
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

/// Pure, `std::fs`-free resource-pack loader seam for `wasm32`, archives,
/// or future pack adapters (e.g. Minecraft-layout packs).
///
/// Parses `manifest_toml`, invokes `read_tile_bytes(relative_path)` for each
/// mapped tile, validates PNG byte limits and dimensions, applies box
/// downsampling and cutout coverage preservation, and falls back per-tile to
/// [`ProceduralAtlas`] for unmapped tiles.
pub fn load_resource_pack_from_memory<F>(
    manifest_toml: &str,
    mut read_tile_bytes: F,
) -> Result<(ProceduralAtlas, ResourcePackSummary), ResourcePackError>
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
    load_manifest_with_reader(manifest, |rel_path| {
        let bytes = read_tile_bytes(rel_path).map_err(|source| ResourcePackError::Io {
            path: PathBuf::from(rel_path),
            source,
        })?;
        if bytes.len() > MAX_TILE_FILE_BYTES {
            return Err(ResourcePackError::FileTooLarge {
                path: PathBuf::from(rel_path),
                max_bytes: MAX_TILE_FILE_BYTES,
            });
        }
        Ok((PathBuf::from(rel_path), bytes))
    })
}

/// Loads a folder resource pack from `dir`, enforcing symlink/containment
/// checks and size limits, decoding and validating every mapped PNG, and
/// falling back per-tile to the procedural atlas for unmapped tiles.
pub fn load_resource_pack(
    dir: &Path,
) -> Result<(ProceduralAtlas, ResourcePackSummary), ResourcePackError> {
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

    load_manifest_with_reader(manifest, |rel_path| {
        let full_path = dir.join(rel_path);
        let bytes =
            read_bounded_contained_file(&pack_root, Path::new(rel_path), MAX_TILE_FILE_BYTES)
                .map_err(|err| map_contained_err(err, Some(rel_path), rel_path))?;
        Ok((full_path, bytes))
    })
}

fn load_manifest_with_reader<F>(
    manifest: ResourcePackManifest,
    mut read_tile: F,
) -> Result<(ProceduralAtlas, ResourcePackSummary), ResourcePackError>
where
    F: FnMut(&str) -> Result<(PathBuf, Vec<u8>), ResourcePackError>,
{
    let tile_size = manifest.tile_size;
    let mut tile_pixels: Vec<Vec<[u8; 4]>> = (0..BUILTIN_TILE_COUNT)
        .map(|idx| {
            let id = u16::try_from(idx).unwrap_or(0);
            if manifest.tiles.contains_key(&id) {
                vec![[0u8; 4]; (tile_size * tile_size) as usize]
            } else {
                upscale_tile_nearest(&generate_tile_pixels(id), TILE_SIZE, tile_size)
            }
        })
        .collect();
    let mut replaced_tiles = [false; BUILTIN_TILE_COUNT];

    for (&tile_id, rel_path) in &manifest.tiles {
        let name = tile_name(tile_id).unwrap_or("unknown");
        // Re-validate in case a caller constructed `ResourcePackManifest` manually.
        validate_relative_tile_path(name, rel_path)?;
        let (display_path, bytes) = match read_tile(rel_path) {
            Ok(v) => v,
            Err(ResourcePackError::InvalidTilePath { path, .. }) => {
                return Err(ResourcePackError::InvalidTilePath {
                    tile: name.to_owned(),
                    path,
                });
            }
            Err(other) => return Err(other),
        };
        let is_cutout = matches!(
            tile_id,
            tiles::OAK_LEAVES | tiles::REDSTONE_WIRE | tiles::REDSTONE_TORCH | tiles::LEVER
        );
        let decoded = decode_and_fit_tile_png(name, &display_path, &bytes, is_cutout, tile_size)?;
        tile_pixels[usize::from(tile_id)] = decoded;
        replaced_tiles[usize::from(tile_id)] = true;
    }

    let untinted_mask = manifest.untinted_tile_mask();
    let atlas = ProceduralAtlas::from_tiles_sized(&tile_pixels, tile_size, untinted_mask);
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
        tile_size,
        entity_count: manifest.entities.len(),
    };

    Ok((atlas, summary))
}

pub(crate) enum ContainedReadError {
    Io { path: PathBuf, source: io::Error },
    TooLarge { path: PathBuf, max_bytes: usize },
    EscapesPack,
}

pub(crate) fn map_contained_err(
    err: ContainedReadError,
    tile_rel: Option<&str>,
    raw_rel: &str,
) -> ResourcePackError {
    match err {
        ContainedReadError::Io { path, source } => ResourcePackError::Io { path, source },
        ContainedReadError::TooLarge { path, max_bytes } => {
            ResourcePackError::FileTooLarge { path, max_bytes }
        }
        ContainedReadError::EscapesPack => {
            if let Some(rel) = tile_rel {
                ResourcePackError::InvalidTilePath {
                    tile: String::new(),
                    path: rel.to_owned(),
                }
            } else {
                ResourcePackError::Io {
                    path: PathBuf::from(raw_rel),
                    source: io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "manifest symlink or path escapes pack directory",
                    ),
                }
            }
        }
    }
}

/// Reads a regular file strictly inside `pack_root`, rejecting any symlink
/// along `rel_path`, any canonical target outside `pack_root`, any non-regular
/// file (directory/FIFO/device), and any content exceeding `max_bytes`.
pub(crate) fn read_bounded_contained_file(
    pack_root: &Path,
    rel_path: &Path,
    max_bytes: usize,
) -> Result<Vec<u8>, ContainedReadError> {
    let mut cur = pack_root.to_path_buf();
    for comp in rel_path.components() {
        match comp {
            Component::CurDir => {}
            Component::Normal(seg) => {
                cur.push(seg);
                let meta = fs::symlink_metadata(&cur).map_err(|source| ContainedReadError::Io {
                    path: cur.clone(),
                    source,
                })?;
                if meta.file_type().is_symlink() {
                    return Err(ContainedReadError::EscapesPack);
                }
            }
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(ContainedReadError::EscapesPack);
            }
        }
    }

    let canonical = fs::canonicalize(&cur).map_err(|source| ContainedReadError::Io {
        path: cur.clone(),
        source,
    })?;
    if !canonical.starts_with(pack_root) {
        return Err(ContainedReadError::EscapesPack);
    }

    let file = File::open(&canonical).map_err(|source| ContainedReadError::Io {
        path: cur.clone(),
        source,
    })?;
    let meta = file.metadata().map_err(|source| ContainedReadError::Io {
        path: cur.clone(),
        source,
    })?;
    if !meta.file_type().is_file() {
        return Err(ContainedReadError::Io {
            path: cur,
            source: io::Error::new(io::ErrorKind::InvalidInput, "expected a regular file"),
        });
    }

    let cap = max_bytes.saturating_add(1);
    let mut buf = Vec::new();
    file.take(cap as u64)
        .read_to_end(&mut buf)
        .map_err(|source| ContainedReadError::Io {
            path: cur.clone(),
            source,
        })?;
    if buf.len() > max_bytes {
        return Err(ContainedReadError::TooLarge {
            path: cur,
            max_bytes,
        });
    }
    Ok(buf)
}

/// Nearest-neighbour upscale of a square tile (procedural fallback into
/// 32/64 atlases keeps its chunky 16x look, matching pack behaviour).
fn upscale_tile_nearest(src: &[[u8; 4]], src_size: u32, dst_size: u32) -> Vec<[u8; 4]> {
    if src_size == dst_size {
        return src.to_vec();
    }
    let mut out = vec![[0u8; 4]; (dst_size * dst_size) as usize];
    for y in 0..dst_size {
        for x in 0..dst_size {
            let sx = x * src_size / dst_size;
            let sy = y * src_size / dst_size;
            out[(y * dst_size + x) as usize] = src[(sy * src_size + sx) as usize];
        }
    }
    out
}

/// Decodes a PNG into RGBA8 pixels, enforces the square power-of-two
/// `16..=256` size policy and memory caps, and box-downsamples larger tiles to `16×16`.
fn decode_and_fit_tile_png(
    tile: &str,
    path: &Path,
    bytes: &[u8],
    is_cutout: bool,
    target_size: u32,
) -> Result<Vec<[u8; 4]>, ResourcePackError> {
    let limits = png::Limits {
        bytes: MAX_PNG_DECODE_BYTES,
    };
    let mut decoder = png::Decoder::new_with_limits(Cursor::new(bytes), limits);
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
    if width != height
        || !(target_size..=MAX_TILE_SIZE).contains(&width)
        || !width.is_power_of_two()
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
    if buf_size > MAX_PNG_DECODE_BYTES {
        return Err(ResourcePackError::PngDecode {
            tile: tile.to_owned(),
            path: path.to_path_buf(),
            message: format!(
                "PNG decoded buffer ({buf_size} bytes) exceeds limit ({MAX_PNG_DECODE_BYTES} bytes)"
            ),
        });
    }
    let mut buf = vec![0u8; buf_size];
    let out_info = reader
        .next_frame(&mut buf)
        .map_err(|e| ResourcePackError::PngDecode {
            tile: tile.to_owned(),
            path: path.to_path_buf(),
            message: e.to_string(),
        })?;
    if out_info.width != width || out_info.height != height {
        return Err(ResourcePackError::PngDecode {
            tile: tile.to_owned(),
            path: path.to_path_buf(),
            message: format!(
                "PNG frame dimensions {}x{} do not match header {}x{}",
                out_info.width, out_info.height, width, height
            ),
        });
    }
    if out_info.bit_depth != png::BitDepth::Eight {
        return Err(ResourcePackError::PngDecode {
            tile: tile.to_owned(),
            path: path.to_path_buf(),
            message: format!("unexpected decoded PNG bit depth {:?}", out_info.bit_depth),
        });
    }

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
    while dim > target_size as usize {
        pixels = downsample_tile_2x2(&pixels, dim, target_coverage);
        dim /= 2;
    }

    let expected = (target_size * target_size) as usize;
    if pixels.len() != expected {
        return Err(ResourcePackError::PngDecode {
            tile: tile.to_owned(),
            path: path.to_path_buf(),
            message: format!(
                "unexpected downsampled pixel count {} (expected {expected})",
                pixels.len()
            ),
        });
    }
    Ok(pixels)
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
            } else if ch == '"' {
                return Err(ResourcePackError::ManifestSyntax {
                    line: line_no,
                    message: "unescaped '\"' inside quoted string".to_owned(),
                });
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

pub(crate) fn validate_relative_tile_path(
    tile: &str,
    raw_path: &str,
) -> Result<(), ResourcePackError> {
    let invalid = || ResourcePackError::InvalidTilePath {
        tile: tile.to_owned(),
        path: raw_path.to_owned(),
    };
    if raw_path.is_empty()
        || raw_path.starts_with('/')
        || raw_path.contains('\\')
        || raw_path.contains(':')
        || raw_path.chars().any(char::is_control)
    {
        return Err(invalid());
    }
    let path = Path::new(raw_path);
    if path.is_absolute() {
        return Err(invalid());
    }
    let mut has_normal = false;
    for comp in path.components() {
        match comp {
            Component::Normal(seg) => {
                if seg.is_empty() {
                    return Err(invalid());
                }
                has_normal = true;
            }
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(invalid());
            }
        }
    }
    if !has_normal {
        return Err(invalid());
    }
    Ok(())
}

pub(crate) fn convert_png_pixels_to_rgba8(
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
