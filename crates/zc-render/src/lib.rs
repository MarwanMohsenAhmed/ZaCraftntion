//! `zc-render` — `wgpu` voxel renderer for the `ZaCraftntion` engine (R4a first picture).
//!
//! Consumes [`zc_meshing::SectionMesh`] geometry and renders opaque, cutout,
//! translucent, and fluid passes with a procedural in-code 28-tile texture
//! atlas, WGSL day/night sky+block lighting, AO shading, distance fog, CPU
//! frustum culling, fly camera, and binary P6 PPM screenshot capture.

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
pub mod renderer;
pub mod screenshot;
pub mod sections;

pub use atlas::{
    ProceduralAtlas, ATLAS_COLS, ATLAS_HEIGHT, ATLAS_ROWS, ATLAS_WIDTH, CELL_SIZE, TILE_PAD,
    TILE_SIZE,
};
pub use camera::{
    Camera, CameraInput, Frustum, FrustumPlane, SectionAabb, DEFAULT_FLY_SPEED, MAX_FLY_SPEED,
    MAX_PITCH_RAD, MIN_FLY_SPEED, SPRINT_MULTIPLIER,
};
pub use cli::{CliError, ViewerArgs, DEFAULT_HEIGHT, DEFAULT_RADIUS, DEFAULT_SEED, DEFAULT_WIDTH};
pub use renderer::{
    sky_color_for_day_factor, vertex_buffer_layout, AdapterSummary, FrameStats, RenderError,
    Renderer, RendererConfig, DEPTH_FORMAT, SHADER_SOURCE, VERTEX_ATTRIBUTES,
};
pub use screenshot::{encode_ppm_p6, padded_bytes_per_row, write_ppm_p6};
pub use sections::{SectionBookkeeping, SectionMeta, VisiblePlan, WorldGeometryStats};
