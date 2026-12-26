//! `zc-render` — `wgpu` voxel renderer for the `ZaCraftntion` engine (R4a + R4b).
//!
//! Consumes [`zc_meshing::SectionMesh`] geometry and renders opaque, cutout,
//! translucent, and fluid passes with a CPU-mipmapped 40-tile texture atlas
//! (procedural default or folder resource pack with per-tile procedural
//! fallback and alpha-coverage preservation for cutout tiles), WGSL day/night
//! sky+block lighting, AO shading, distance fog, CPU frustum culling, fly
//! camera, seed control, and binary P6 PPM screenshot capture.
//!
//! # Headless Example (No GPU Required)
//! ```
//! use glam::Vec3;
//! use zc_render::{parse_seed, Camera, ProceduralAtlas, SectionBookkeeping, ATLAS_MIP_LEVELS};
//!
//! let atlas = ProceduralAtlas::generate();
//! assert_eq!(atlas.mip_level_count(), ATLAS_MIP_LEVELS);
//!
//! let seed = parse_seed("alpine-valley").unwrap();
//! assert_eq!(seed, parse_seed("alpine-valley").unwrap());
//!
//! let cam = Camera::new(Vec3::new(0.0, 80.0, 0.0), 0.0, -0.3);
//! assert!(cam.view_projection(16.0 / 9.0).is_finite());
//! assert!(SectionBookkeeping::new().is_empty());
//! ```

#![forbid(unsafe_code)]
// Coordinates, section origins, and surface sizes are small integers
// exactly representable in f32 at this stage's world scale.
#![allow(clippy::cast_precision_loss)]
// Public fallible APIs document their error types in the guide;
// per-function # Errors sections are tracked as guide polish.
#![allow(clippy::missing_errors_doc)]
#![warn(missing_docs)]

pub mod atlas;
pub mod camera;
pub mod cli;
pub mod entity_textures;
pub mod renderer;
pub mod resource_pack;
pub mod screenshot;
pub mod sections;

pub use atlas::{
    AtlasMipLevel, ProceduralAtlas, ATLAS_COLS, ATLAS_HEIGHT, ATLAS_MIP_LEVELS, ATLAS_ROWS,
    ATLAS_WIDTH, CELL_SIZE, TILE_PAD, TILE_SIZE,
};
pub use camera::{
    Camera, CameraInput, Frustum, FrustumPlane, SectionAabb, DEFAULT_FLY_SPEED, MAX_FLY_SPEED,
    MAX_PITCH_RAD, MIN_FLY_SPEED, SPRINT_MULTIPLIER,
};
pub use cli::{
    hash_seed_text, parse_seed, CliError, SeedController, ViewerArgs, DEFAULT_HEIGHT,
    DEFAULT_RADIUS, DEFAULT_SEED, DEFAULT_WIDTH, MAX_RADIUS, MAX_SEED_INPUT_CHARS, MIN_RADIUS,
};
pub use entity_textures::{
    load_bedrock_entity_textures, load_entity_textures, load_entity_textures_from_memory,
    EntityTexture, EntityTexturePack, MAX_ENTITY_PNG_DECODE_BYTES, MAX_ENTITY_TEX_FILE_BYTES,
    MAX_ENTITY_TEX_SIZE, MIN_ENTITY_TEX_SIZE,
};
pub use renderer::{
    build_entity_vertices, build_hud_vertices, sky_color_for_day_factor, vertex_buffer_layout,
    AdapterSummary, EntityBox, EntityVertex, FrameStats, HudState, HudVertex, RenderError,
    Renderer, RendererConfig, DEPTH_FORMAT, ENTITY_SHADER_SOURCE, HUD_SHADER_SOURCE, SHADER_SOURCE,
    VERTEX_ATTRIBUTES,
};
pub use resource_pack::{
    load_resource_pack, load_resource_pack_from_memory, tile_id_by_name, tile_name,
    ResourcePackError, ResourcePackManifest, ResourcePackSummary, MANIFEST_FILENAME,
    MANIFEST_FORMAT_VERSION, MAX_MANIFEST_BYTES, MAX_PNG_DECODE_BYTES, MAX_TILE_FILE_BYTES,
    MAX_TILE_SIZE, TILE_NAMES,
};
pub use screenshot::{encode_ppm_p6, padded_bytes_per_row, try_encode_ppm_p6, write_ppm_p6};
pub use sections::{SectionBookkeeping, SectionMeta, VisiblePlan, WorldGeometryStats};
