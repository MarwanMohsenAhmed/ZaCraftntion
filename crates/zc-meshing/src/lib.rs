//! Deterministic voxel section mesher for the `ZaCraftntion` engine (R3).
//!
//! Converts an 18×18×18 padded [`zc_world::SectionSnapshot`] plus an immutable
//! [`zc_registry::Registry`] into per-[`zc_registry::RenderLayer`] culled quad geometry
//! with per-vertex ambient occlusion and smooth sky/block lighting.
//!
//! Portable (`std`-only, `wasm32`-ready), `#![forbid(unsafe_code)]`, zero GPU or OS APIs.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
// Section-local coordinates are small integers (0..=16) exactly
// representable in f32; the cast lint does not apply here.
#![allow(clippy::cast_precision_loss)]

pub mod mesh;
pub mod mesher;
pub mod tiles;
pub mod vertex;

pub use mesh::{LayerMesh, LayerStats, MeshStats, SectionMesh};
pub use mesher::{
    non_full_extents, BoxExtents, Mesher, FALLBACK_NON_FULL_EXTENTS, FLUID_SURFACE_HEIGHT,
    FULL_CUBE_EXTENTS, LANTERN_EXTENTS, SLAB_BOTTOM_EXTENTS, SLAB_TOP_EXTENTS, TORCH_EXTENTS,
};
pub use tiles::{tile_for_face, tint_for_face, BUILTIN_TILE_COUNT};
pub use vertex::{
    light_to_u8, pack_flags, smooth_light_u8, TintChannel, Vertex, FLAG_EMISSIVE, LIGHT_SCALE,
    MAX_LIGHT_U8, TINT_MASK,
};
