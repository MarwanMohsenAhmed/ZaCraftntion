//! Output mesh containers (`SectionMesh`, `LayerMesh`) and meshing statistics (`MeshStats`).

use std::mem::size_of;

use zc_registry::RenderLayer;
use zc_world::SectionPos;

use crate::vertex::Vertex;

const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

#[inline]
fn fnv_mix(hash: &mut u64, bytes: &[u8]) {
    for &b in bytes {
        *hash ^= u64::from(b);
        *hash = hash.wrapping_mul(FNV_PRIME);
    }
}

/// Interleaved vertex and index buffers for a single [`RenderLayer`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayerMesh {
    /// Vertex buffer (`4` vertices per emitted quad).
    pub vertices: Vec<Vertex>,
    /// Index buffer (`6` `u32` indices per emitted quad, CCW outward winding).
    pub indices: Vec<u32>,
}

impl LayerMesh {
    /// Creates an empty [`LayerMesh`] with pre-allocated capacity for `quads` quads.
    #[must_use]
    pub fn with_quad_capacity(quads: usize) -> Self {
        Self {
            vertices: Vec::with_capacity(quads * 4),
            indices: Vec::with_capacity(quads * 6),
        }
    }

    /// Clears vertices and indices while preserving allocated heap capacity.
    pub fn clear(&mut self) {
        self.vertices.clear();
        self.indices.clear();
    }

    /// Shrinks underlying buffers to fit their current length.
    pub fn shrink_to_fit(&mut self) {
        self.vertices.shrink_to_fit();
        self.indices.shrink_to_fit();
    }

    /// Returns `true` if this layer has zero emitted geometry.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    /// Returns the number of quads in this layer (`indices.len() / 6`).
    #[must_use]
    pub fn quad_count(&self) -> usize {
        self.indices.len() / 6
    }

    /// Returns the active vertex payload size in bytes.
    #[must_use]
    pub fn vertex_bytes(&self) -> usize {
        self.vertices.len() * size_of::<Vertex>()
    }

    /// Returns the active index payload size in bytes.
    #[must_use]
    pub fn index_bytes(&self) -> usize {
        self.indices.len() * size_of::<u32>()
    }

    /// Computes a deterministic 64-bit FNV-1a hash over all vertex and index bytes.
    #[must_use]
    pub fn hash_bytes(&self) -> u64 {
        let mut h = FNV_OFFSET_BASIS;
        self.mix_into_hash(&mut h);
        h
    }

    pub(crate) fn mix_into_hash(&self, h: &mut u64) {
        fnv_mix(h, &(self.vertices.len() as u64).to_le_bytes());
        for v in &self.vertices {
            fnv_mix(h, &v.to_le_bytes());
        }
        fnv_mix(h, &(self.indices.len() as u64).to_le_bytes());
        for &idx in &self.indices {
            fnv_mix(h, &idx.to_le_bytes());
        }
    }
}

/// Geometry counts for one render layer.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct LayerStats {
    /// Emitted quads.
    pub quads: u32,
    /// Emitted vertices (`quads * 4`).
    pub vertices: u32,
    /// Emitted indices (`quads * 6`).
    pub indices: u32,
}

impl LayerStats {
    pub(crate) fn from_layer(layer: &LayerMesh) -> Self {
        // A 16x16x16 section emits at most 4,096 * 6 = 24,576 quads (98,304 verts, 147,456 indices),
        // well below u32::MAX. Saturate defensively on caller-constructed oversized buffers.
        Self {
            quads: u32::try_from(layer.quad_count()).unwrap_or(u32::MAX),
            vertices: u32::try_from(layer.vertices.len()).unwrap_or(u32::MAX),
            indices: u32::try_from(layer.indices.len()).unwrap_or(u32::MAX),
        }
    }
}

/// Summary geometry and culling statistics for a meshed section.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MeshStats {
    /// Opaque layer counts.
    pub opaque: LayerStats,
    /// Cutout layer counts.
    pub cutout: LayerStats,
    /// Translucent layer counts.
    pub translucent: LayerStats,
    /// Fluid layer counts.
    pub fluid: LayerStats,
    /// Total quads emitted across all four layers.
    pub total_quads: u32,
    /// Total vertices emitted across all four layers.
    pub total_vertices: u32,
    /// Total indices emitted across all four layers.
    pub total_indices: u32,
    /// Candidate block faces skipped by culling rules.
    pub faces_culled: u32,
    /// Number of non-air blocks encountered in the 16×16×16 interior.
    pub non_air_blocks: u16,
    /// `true` iff `total_quads == 0` (either all-air or fully occluded).
    pub is_empty: bool,
}

impl Default for MeshStats {
    fn default() -> Self {
        Self {
            opaque: LayerStats::default(),
            cutout: LayerStats::default(),
            translucent: LayerStats::default(),
            fluid: LayerStats::default(),
            total_quads: 0,
            total_vertices: 0,
            total_indices: 0,
            faces_culled: 0,
            non_air_blocks: 0,
            is_empty: true,
        }
    }
}

/// Complete per-layer mesh output for a single 16×16×16 section.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SectionMesh {
    /// Section coordinate copied from the input [`zc_world::SectionSnapshot`].
    pub pos: SectionPos,
    /// Opaque geometry buffer.
    pub opaque: LayerMesh,
    /// Cutout geometry buffer (e.g. leaves).
    pub cutout: LayerMesh,
    /// Translucent geometry buffer (e.g. glass).
    pub translucent: LayerMesh,
    /// Fluid geometry buffer (e.g. water, lava).
    pub fluid: LayerMesh,
    /// Geometry and culling statistics.
    pub stats: MeshStats,
}

impl SectionMesh {
    /// Creates an empty [`SectionMesh`] with pre-allocated per-layer quad capacities
    /// in order `[Opaque, Cutout, Translucent, Fluid]`.
    #[must_use]
    pub fn with_capacities(quads_per_layer: [usize; 4]) -> Self {
        Self {
            pos: SectionPos::default(),
            opaque: LayerMesh::with_quad_capacity(quads_per_layer[0]),
            cutout: LayerMesh::with_quad_capacity(quads_per_layer[1]),
            translucent: LayerMesh::with_quad_capacity(quads_per_layer[2]),
            fluid: LayerMesh::with_quad_capacity(quads_per_layer[3]),
            stats: MeshStats::default(),
        }
    }

    /// Clears all layer buffers (preserving capacity), resets `pos`, and resets statistics.
    pub fn clear(&mut self) {
        self.pos = SectionPos::default();
        self.opaque.clear();
        self.cutout.clear();
        self.translucent.clear();
        self.fluid.clear();
        self.stats = MeshStats::default();
    }

    /// Shrinks all layer buffers to fit their active contents.
    pub fn shrink_to_fit(&mut self) {
        self.opaque.shrink_to_fit();
        self.cutout.shrink_to_fit();
        self.translucent.shrink_to_fit();
        self.fluid.shrink_to_fit();
    }

    /// Returns an immutable reference to the requested [`RenderLayer`] buffer.
    #[must_use]
    pub fn layer(&self, layer: RenderLayer) -> &LayerMesh {
        match layer {
            RenderLayer::Opaque => &self.opaque,
            RenderLayer::Cutout => &self.cutout,
            RenderLayer::Translucent => &self.translucent,
            RenderLayer::Fluid => &self.fluid,
        }
    }

    pub(crate) fn layer_mut(&mut self, layer: RenderLayer) -> &mut LayerMesh {
        match layer {
            RenderLayer::Opaque => &mut self.opaque,
            RenderLayer::Cutout => &mut self.cutout,
            RenderLayer::Translucent => &mut self.translucent,
            RenderLayer::Fluid => &mut self.fluid,
        }
    }

    /// Returns `true` if all four render layers are empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.opaque.is_empty()
            && self.cutout.is_empty()
            && self.translucent.is_empty()
            && self.fluid.is_empty()
    }

    /// Total active vertex payload size in bytes across all layers.
    #[must_use]
    pub fn total_vertex_bytes(&self) -> usize {
        self.opaque.vertex_bytes()
            + self.cutout.vertex_bytes()
            + self.translucent.vertex_bytes()
            + self.fluid.vertex_bytes()
    }

    /// Total active index payload size in bytes across all layers.
    #[must_use]
    pub fn total_index_bytes(&self) -> usize {
        self.opaque.index_bytes()
            + self.cutout.index_bytes()
            + self.translucent.index_bytes()
            + self.fluid.index_bytes()
    }

    /// Computes a deterministic 64-bit FNV-1a hash over section position and all layer bytes.
    #[must_use]
    pub fn mesh_hash(&self) -> u64 {
        let mut h = FNV_OFFSET_BASIS;
        fnv_mix(&mut h, &self.pos.x.to_le_bytes());
        fnv_mix(&mut h, &self.pos.y.to_le_bytes());
        fnv_mix(&mut h, &self.pos.z.to_le_bytes());
        self.opaque.mix_into_hash(&mut h);
        self.cutout.mix_into_hash(&mut h);
        self.translucent.mix_into_hash(&mut h);
        self.fluid.mix_into_hash(&mut h);
        h
    }
}
