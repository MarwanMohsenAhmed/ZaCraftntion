//! CPU-side section mesh bookkeeping (GPU-free, testable without a device).
//!
//! Tracks loaded non-empty sections, per-layer geometry totals, frustum culling,
//! and front-to-back / back-to-front draw ordering without touching `wgpu`.

use std::collections::HashMap;

use glam::Vec3;
use zc_meshing::{LayerStats, SectionMesh, Vertex};
use zc_world::SectionPos;

use crate::camera::{Frustum, SectionAabb};

/// Per-section CPU metadata kept in sync with GPU buffers.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct SectionMeta {
    /// Section grid coordinate.
    pub pos: SectionPos,
    /// World-space bounding box (`16×16×16`).
    pub aabb: SectionAabb,
    /// Opaque layer counts.
    pub opaque: LayerStats,
    /// Cutout layer counts.
    pub cutout: LayerStats,
    /// Translucent layer counts.
    pub translucent: LayerStats,
    /// Fluid layer counts.
    pub fluid: LayerStats,
    /// Total vertex buffer bytes across all layers.
    pub vertex_bytes: usize,
    /// Total index buffer bytes across all layers.
    pub index_bytes: usize,
}

impl SectionMeta {
    /// Builds metadata from a non-empty `SectionMesh`.
    #[must_use]
    pub fn from_mesh(mesh: &SectionMesh) -> Self {
        let layer_stats = |verts: usize, indices: usize| LayerStats {
            quads: u32::try_from(indices / 6).unwrap_or(u32::MAX),
            vertices: u32::try_from(verts).unwrap_or(u32::MAX),
            indices: u32::try_from(indices).unwrap_or(u32::MAX),
        };
        Self {
            pos: mesh.pos,
            aabb: SectionAabb::from_section_pos(mesh.pos),
            opaque: layer_stats(mesh.opaque.vertices.len(), mesh.opaque.indices.len()),
            cutout: layer_stats(mesh.cutout.vertices.len(), mesh.cutout.indices.len()),
            translucent: layer_stats(
                mesh.translucent.vertices.len(),
                mesh.translucent.indices.len(),
            ),
            fluid: layer_stats(mesh.fluid.vertices.len(), mesh.fluid.indices.len()),
            vertex_bytes: mesh.total_vertex_bytes(),
            index_bytes: mesh.total_index_bytes(),
        }
    }

    /// Number of non-empty layer draw calls this section represents (`0..=4`).
    #[must_use]
    pub const fn draw_call_count(&self) -> u32 {
        (self.opaque.indices > 0) as u32
            + (self.cutout.indices > 0) as u32
            + (self.translucent.indices > 0) as u32
            + (self.fluid.indices > 0) as u32
    }

    /// Total triangle count across all 4 layers.
    #[must_use]
    pub const fn triangle_count(&self) -> u32 {
        (self.opaque.indices + self.cutout.indices + self.translucent.indices + self.fluid.indices)
            / 3
    }
}

/// Aggregate geometry totals across all uploaded sections.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct WorldGeometryStats {
    /// Number of non-empty sections currently uploaded.
    pub sections: usize,
    /// Total quads in the opaque layer.
    pub opaque_quads: u64,
    /// Total quads in the cutout layer.
    pub cutout_quads: u64,
    /// Total quads in the translucent layer.
    pub translucent_quads: u64,
    /// Total quads in the fluid layer.
    pub fluid_quads: u64,
    /// Total vertices across all layers.
    pub total_vertices: u64,
    /// Total indices across all layers.
    pub total_indices: u64,
    /// Total vertex bytes (`total_vertices * 28`).
    pub vertex_bytes: usize,
    /// Total index bytes (`total_indices * 4`).
    pub index_bytes: usize,
}

impl WorldGeometryStats {
    /// Total geometry bytes (vertex + index).
    #[must_use]
    pub const fn total_bytes(&self) -> usize {
        self.vertex_bytes + self.index_bytes
    }

    /// Total geometry size in MiB.
    #[must_use]
    pub fn total_mib(&self) -> f64 {
        self.total_bytes() as f64 / (1024.0 * 1024.0)
    }
}

/// Result of CPU frustum culling and distance sorting for one frame.
#[derive(Clone, Debug, Default)]
pub struct VisiblePlan {
    /// Visible sections sorted front-to-back (used for opaque + cutout).
    pub front_to_back: Vec<(SectionPos, f32)>,
    /// Visible sections with translucent/fluid geometry sorted back-to-front.
    pub back_to_front_alpha: Vec<(SectionPos, f32)>,
    /// Sections culled by the view frustum.
    pub culled_sections: usize,
    /// Draw calls that would have been issued by culled sections.
    pub culled_draw_calls: u32,
}

impl VisiblePlan {
    /// Clears vectors while preserving allocated capacity across frames.
    pub fn clear(&mut self) {
        self.front_to_back.clear();
        self.back_to_front_alpha.clear();
        self.culled_sections = 0;
        self.culled_draw_calls = 0;
    }
}

/// Pure CPU bookkeeping for uploaded sections — decoupled from `wgpu` so every
/// upload/replace/remove/empty/culling invariant is unit-testable without a GPU.
#[derive(Clone, Debug, Default)]
pub struct SectionBookkeeping {
    sections: HashMap<SectionPos, SectionMeta>,
    totals: WorldGeometryStats,
}

impl SectionBookkeeping {
    /// Creates an empty bookkeeping table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Records an uploaded `SectionMesh`.
    ///
    /// If `mesh.is_empty()` is true, any previous entry at `mesh.pos` is removed
    /// and no empty section entry is retained (returns `false`). Returns `true`
    /// when a non-empty section is stored.
    pub fn upsert(&mut self, mesh: &SectionMesh) -> bool {
        if let Some(prev) = self.sections.remove(&mesh.pos) {
            self.sub_meta(&prev);
        }
        // Real SectionMesh::is_empty() checks layer buffers directly; checking
        // layers here also stays safe for hand-built test meshes.
        if mesh.opaque.is_empty()
            && mesh.cutout.is_empty()
            && mesh.translucent.is_empty()
            && mesh.fluid.is_empty()
        {
            return false;
        }
        let meta = SectionMeta::from_mesh(mesh);
        self.add_meta(&meta);
        self.sections.insert(mesh.pos, meta);
        true
    }

    /// Removes a section if present, updating totals.
    pub fn remove(&mut self, pos: SectionPos) -> bool {
        if let Some(prev) = self.sections.remove(&pos) {
            self.sub_meta(&prev);
            true
        } else {
            false
        }
    }

    /// Removes all sections and resets totals to zero.
    pub fn clear(&mut self) {
        self.sections.clear();
        self.totals = WorldGeometryStats::default();
    }

    /// Number of non-empty sections currently tracked.
    #[must_use]
    pub fn len(&self) -> usize {
        self.sections.len()
    }

    /// Returns `true` if no sections are tracked.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.sections.is_empty()
    }

    /// Looks up metadata for a specific section.
    #[must_use]
    pub fn get(&self, pos: SectionPos) -> Option<&SectionMeta> {
        self.sections.get(&pos)
    }

    /// Current aggregate geometry totals.
    #[must_use]
    pub const fn stats(&self) -> WorldGeometryStats {
        self.totals
    }

    /// Performs CPU frustum culling and distance sorting into `plan` (reusing
    /// `plan`'s allocations for zero per-frame heap churn after warm-up).
    pub fn build_visible_plan(&self, frustum: &Frustum, camera_pos: Vec3, plan: &mut VisiblePlan) {
        plan.clear();

        for meta in self.sections.values() {
            if !frustum.intersects_aabb(meta.aabb) {
                plan.culled_sections += 1;
                plan.culled_draw_calls += meta.draw_call_count();
                continue;
            }
            let dist_sq = meta.aabb.center().distance_squared(camera_pos);
            plan.front_to_back.push((meta.pos, dist_sq));
            if meta.translucent.indices > 0 || meta.fluid.indices > 0 {
                plan.back_to_front_alpha.push((meta.pos, dist_sq));
            }
        }

        // Front-to-back for opaque/cutout (tie-break by SectionPos for determinism).
        plan.front_to_back
            .sort_unstable_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));

        // Back-to-front for translucent/fluid (tie-break by SectionPos).
        plan.back_to_front_alpha
            .sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    }

    fn add_meta(&mut self, m: &SectionMeta) {
        self.totals.sections += 1;
        self.totals.opaque_quads += u64::from(m.opaque.quads);
        self.totals.cutout_quads += u64::from(m.cutout.quads);
        self.totals.translucent_quads += u64::from(m.translucent.quads);
        self.totals.fluid_quads += u64::from(m.fluid.quads);
        let verts = u64::from(
            m.opaque.vertices + m.cutout.vertices + m.translucent.vertices + m.fluid.vertices,
        );
        let idxs = u64::from(
            m.opaque.indices + m.cutout.indices + m.translucent.indices + m.fluid.indices,
        );
        self.totals.total_vertices += verts;
        self.totals.total_indices += idxs;
        self.totals.vertex_bytes += m.vertex_bytes;
        self.totals.index_bytes += m.index_bytes;
        debug_assert_eq!(
            u64::try_from(self.totals.vertex_bytes).ok(),
            self.totals
                .total_vertices
                .checked_mul(Vertex::STRIDE as u64)
        );
    }

    fn sub_meta(&mut self, m: &SectionMeta) {
        self.totals.sections -= 1;
        self.totals.opaque_quads -= u64::from(m.opaque.quads);
        self.totals.cutout_quads -= u64::from(m.cutout.quads);
        self.totals.translucent_quads -= u64::from(m.translucent.quads);
        self.totals.fluid_quads -= u64::from(m.fluid.quads);
        let verts = u64::from(
            m.opaque.vertices + m.cutout.vertices + m.translucent.vertices + m.fluid.vertices,
        );
        let idxs = u64::from(
            m.opaque.indices + m.cutout.indices + m.translucent.indices + m.fluid.indices,
        );
        self.totals.total_vertices -= verts;
        self.totals.total_indices -= idxs;
        self.totals.vertex_bytes -= m.vertex_bytes;
        self.totals.index_bytes -= m.index_bytes;
    }
}
