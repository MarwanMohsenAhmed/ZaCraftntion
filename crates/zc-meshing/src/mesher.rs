//! Core section mesher: culling, sub-block geometry, per-vertex AO, and smooth lighting.

use zc_registry::{builtin, BlockDef, BlockShape, BlockStateId, Registry, RenderLayer};
use zc_world::{Direction, SectionSnapshot};

use crate::mesh::{LayerStats, MeshStats, SectionMesh};
use crate::tiles::{tile_for_face, tint_for_face};
use crate::vertex::{light_to_u8, pack_flags, smooth_light_u8, Vertex};

/// Axis-aligned sub-block box extents in block-local `[0.0, 1.0]` coordinates.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BoxExtents {
    /// Minimum `[x, y, z]` corner.
    pub min: [f32; 3],
    /// Maximum `[x, y, z]` corner.
    pub max: [f32; 3],
}

/// Full unit cube extents `[0, 1]^3`.
pub const FULL_CUBE_EXTENTS: BoxExtents = BoxExtents {
    min: [0.0, 0.0, 0.0],
    max: [1.0, 1.0, 1.0],
};

/// Bottom slab extents `[0, 1] x [0, 0.5] x [0, 1]`.
pub const SLAB_BOTTOM_EXTENTS: BoxExtents = BoxExtents {
    min: [0.0, 0.0, 0.0],
    max: [1.0, 0.5, 1.0],
};

/// Top slab extents `[0, 1] x [0.5, 1] x [0, 1]`.
pub const SLAB_TOP_EXTENTS: BoxExtents = BoxExtents {
    min: [0.0, 0.5, 0.0],
    max: [1.0, 1.0, 1.0],
};

/// Fluid surface height when the cell above is not the same fluid (`14/16 = 0.875`).
pub const FLUID_SURFACE_HEIGHT: f32 = 14.0 / 16.0;

/// Torch box extents (`2/16` wide, `10/16` tall, resting flush on floor `y = 0`).
pub const TORCH_EXTENTS: BoxExtents = BoxExtents {
    min: [7.0 / 16.0, 0.0, 7.0 / 16.0],
    max: [9.0 / 16.0, 10.0 / 16.0, 9.0 / 16.0],
};

/// Lantern box extents (`6/16` wide, `8/16` tall, hanging flush from ceiling `y = 1`).
pub const LANTERN_EXTENTS: BoxExtents = BoxExtents {
    min: [5.0 / 16.0, 8.0 / 16.0, 5.0 / 16.0],
    max: [11.0 / 16.0, 1.0, 11.0 / 16.0],
};

/// Fallback centred box for custom [`BlockShape::NonFull`] blocks (`8/16` cube).
pub const FALLBACK_NON_FULL_EXTENTS: BoxExtents = BoxExtents {
    min: [4.0 / 16.0, 4.0 / 16.0, 4.0 / 16.0],
    max: [12.0 / 16.0, 12.0 / 16.0, 12.0 / 16.0],
};

/// Returns the documented [`BoxExtents`] for a [`BlockShape::NonFull`] non-fluid block.
pub const fn non_full_extents(id: BlockStateId) -> BoxExtents {
    match id {
        builtin::TORCH => TORCH_EXTENTS,
        builtin::LANTERN => LANTERN_EXTENTS,
        _ => FALLBACK_NON_FULL_EXTENTS,
    }
}

/// Corner selector (`0` = box min, `1` = box max) plus tangent AO offsets in the outer face plane.
#[derive(Copy, Clone)]
struct FaceCornerSpec {
    /// `[x_is_max, y_is_max, z_is_max]` (`0` selects `min`, `1` selects `max`).
    selector: [u8; 3],
    /// First tangent neighbour offset `(dx, dy, dz)` in the face plane.
    t1: [i32; 3],
    /// Second tangent neighbour offset `(dx, dy, dz)` in the face plane.
    t2: [i32; 3],
    /// Base tile-local UV `[u, v]` for a full face (`v = 0` top, `v = 1` bottom).
    uv: [f32; 2],
}

/// Plain const face table indexed by `Direction::index()` (`Up, Down, South, North, East, West`).
///
/// Corners `0..4` are ordered strictly counter-clockwise (CCW) when viewed from outside
/// the face in our right-handed Y-up coordinate system (`+X` East, `+Y` Up, `+Z` South).
const FACE_CORNERS: [[FaceCornerSpec; 4]; 6] = [
    // 0: Up (+Y)
    [
        FaceCornerSpec {
            selector: [0, 1, 1],
            t1: [-1, 0, 0],
            t2: [0, 0, 1],
            uv: [0.0, 1.0],
        },
        FaceCornerSpec {
            selector: [1, 1, 1],
            t1: [1, 0, 0],
            t2: [0, 0, 1],
            uv: [1.0, 1.0],
        },
        FaceCornerSpec {
            selector: [1, 1, 0],
            t1: [1, 0, 0],
            t2: [0, 0, -1],
            uv: [1.0, 0.0],
        },
        FaceCornerSpec {
            selector: [0, 1, 0],
            t1: [-1, 0, 0],
            t2: [0, 0, -1],
            uv: [0.0, 0.0],
        },
    ],
    // 1: Down (-Y)
    [
        FaceCornerSpec {
            selector: [0, 0, 0],
            t1: [-1, 0, 0],
            t2: [0, 0, -1],
            uv: [0.0, 1.0],
        },
        FaceCornerSpec {
            selector: [1, 0, 0],
            t1: [1, 0, 0],
            t2: [0, 0, -1],
            uv: [1.0, 1.0],
        },
        FaceCornerSpec {
            selector: [1, 0, 1],
            t1: [1, 0, 0],
            t2: [0, 0, 1],
            uv: [1.0, 0.0],
        },
        FaceCornerSpec {
            selector: [0, 0, 1],
            t1: [-1, 0, 0],
            t2: [0, 0, 1],
            uv: [0.0, 0.0],
        },
    ],
    // 2: South (+Z)
    [
        FaceCornerSpec {
            selector: [0, 0, 1],
            t1: [-1, 0, 0],
            t2: [0, -1, 0],
            uv: [0.0, 1.0],
        },
        FaceCornerSpec {
            selector: [1, 0, 1],
            t1: [1, 0, 0],
            t2: [0, -1, 0],
            uv: [1.0, 1.0],
        },
        FaceCornerSpec {
            selector: [1, 1, 1],
            t1: [1, 0, 0],
            t2: [0, 1, 0],
            uv: [1.0, 0.0],
        },
        FaceCornerSpec {
            selector: [0, 1, 1],
            t1: [-1, 0, 0],
            t2: [0, 1, 0],
            uv: [0.0, 0.0],
        },
    ],
    // 3: North (-Z)
    [
        FaceCornerSpec {
            selector: [1, 0, 0],
            t1: [1, 0, 0],
            t2: [0, -1, 0],
            uv: [0.0, 1.0],
        },
        FaceCornerSpec {
            selector: [0, 0, 0],
            t1: [-1, 0, 0],
            t2: [0, -1, 0],
            uv: [1.0, 1.0],
        },
        FaceCornerSpec {
            selector: [0, 1, 0],
            t1: [-1, 0, 0],
            t2: [0, 1, 0],
            uv: [1.0, 0.0],
        },
        FaceCornerSpec {
            selector: [1, 1, 0],
            t1: [1, 0, 0],
            t2: [0, 1, 0],
            uv: [0.0, 0.0],
        },
    ],
    // 4: East (+X)
    [
        FaceCornerSpec {
            selector: [1, 0, 1],
            t1: [0, 0, 1],
            t2: [0, -1, 0],
            uv: [0.0, 1.0],
        },
        FaceCornerSpec {
            selector: [1, 0, 0],
            t1: [0, 0, -1],
            t2: [0, -1, 0],
            uv: [1.0, 1.0],
        },
        FaceCornerSpec {
            selector: [1, 1, 0],
            t1: [0, 0, -1],
            t2: [0, 1, 0],
            uv: [1.0, 0.0],
        },
        FaceCornerSpec {
            selector: [1, 1, 1],
            t1: [0, 0, 1],
            t2: [0, 1, 0],
            uv: [0.0, 0.0],
        },
    ],
    // 5: West (-X)
    [
        FaceCornerSpec {
            selector: [0, 0, 0],
            t1: [0, 0, -1],
            t2: [0, -1, 0],
            uv: [0.0, 1.0],
        },
        FaceCornerSpec {
            selector: [0, 0, 1],
            t1: [0, 0, 1],
            t2: [0, -1, 0],
            uv: [1.0, 1.0],
        },
        FaceCornerSpec {
            selector: [0, 1, 1],
            t1: [0, 0, 1],
            t2: [0, 1, 0],
            uv: [1.0, 0.0],
        },
        FaceCornerSpec {
            selector: [0, 1, 0],
            t1: [0, 0, -1],
            t2: [0, 1, 0],
            uv: [0.0, 0.0],
        },
    ],
];

/// Returns `true` if the face `dir` of `extents` sits flush on the `[0, 1]^3` cell boundary.
#[inline]
#[allow(clippy::float_cmp)] // extents are exact 0.0/1.0 constants by construction
fn is_face_flush(extents: BoxExtents, dir: Direction) -> bool {
    match dir {
        Direction::Up => extents.max[1] == 1.0,
        Direction::Down => extents.min[1] == 0.0,
        Direction::South => extents.max[2] == 1.0,
        Direction::North => extents.min[2] == 0.0,
        Direction::East => extents.max[0] == 1.0,
        Direction::West => extents.min[0] == 0.0,
    }
}

/// Returns `true` if `cell_id` occludes the face facing toward `face_dir`.
#[inline]
fn is_ao_occluder(registry: &Registry, cell_id: BlockStateId, face_dir: Direction) -> bool {
    if cell_id.is_air() {
        return false;
    }
    let Some(def) = registry.get(cell_id) else {
        return false;
    };
    def.occludes_face(face_dir.opposite().face_mask())
}

/// Determines whether a face in `dir` should be emitted (returns `false` when culled).
#[inline]
fn should_emit_face(
    block_id: BlockStateId,
    def: &BlockDef,
    extents: BoxExtents,
    neighbor_id: BlockStateId,
    neighbor_def: Option<&BlockDef>,
    dir: Direction,
) -> bool {
    let entry_mask = dir.opposite().face_mask();
    let n_occ = neighbor_def.is_some_and(|nd| nd.occludes_face(entry_mask));

    if def.render_layer == RenderLayer::Fluid {
        if neighbor_id == block_id {
            return false;
        }
        return match dir {
            Direction::Up => true,
            _ => !n_occ,
        };
    }

    match def.shape {
        BlockShape::Empty => false,
        BlockShape::FullCube => match def.render_layer {
            RenderLayer::Opaque => !n_occ,
            RenderLayer::Cutout | RenderLayer::Translucent => !n_occ && neighbor_id != block_id,
            RenderLayer::Fluid => false,
        },
        BlockShape::SlabBottom => match dir {
            Direction::Up => true,
            Direction::Down => !n_occ,
            Direction::South | Direction::North | Direction::East | Direction::West => {
                !n_occ && neighbor_def.is_none_or(|nd| nd.shape != BlockShape::SlabBottom)
            }
        },
        BlockShape::SlabTop => match dir {
            Direction::Down => true,
            Direction::Up => !n_occ,
            Direction::South | Direction::North | Direction::East | Direction::West => {
                !n_occ && neighbor_def.is_none_or(|nd| nd.shape != BlockShape::SlabTop)
            }
        },
        BlockShape::NonFull => {
            if is_face_flush(extents, dir) {
                !n_occ
            } else {
                true
            }
        }
    }
}

/// Samples `(ao, sky_light_u8, block_light_u8)` for one corner of a face.
///
/// When `include_base_always` is `true` (used for a slab's recessed `y = 0.5` face whose
/// sampling base is the slab's own open half), `base` is always included in the smooth
/// light average without testing `base` itself as an occluder.
#[inline]
fn sample_vertex_ao_and_light(
    snapshot: &SectionSnapshot,
    registry: &Registry,
    base: [i32; 3],
    t1: [i32; 3],
    t2: [i32; 3],
    face_dir: Direction,
    include_base_always: bool,
) -> (u8, u8, u8) {
    let bx = base[0];
    let by = base[1];
    let bz = base[2];

    let s1x = bx + t1[0];
    let s1y = by + t1[1];
    let s1z = bz + t1[2];

    let s2x = bx + t2[0];
    let s2y = by + t2[1];
    let s2z = bz + t2[2];

    let cx = bx + t1[0] + t2[0];
    let cy = by + t1[1] + t2[1];
    let cz = bz + t1[2] + t2[2];

    let s1_occ = is_ao_occluder(registry, snapshot.get_block(s1x, s1y, s1z), face_dir);
    let s2_occ = is_ao_occluder(registry, snapshot.get_block(s2x, s2y, s2z), face_dir);
    let c_occ = is_ao_occluder(registry, snapshot.get_block(cx, cy, cz), face_dir);

    let ao: u8 = if s1_occ && s2_occ {
        0
    } else {
        3 - (u8::from(s1_occ) + u8::from(s2_occ) + u8::from(c_occ))
    };

    let mut sky_sum: u16 = 0;
    let mut blk_sum: u16 = 0;
    let mut count: u8 = 0;

    let base_occ =
        !include_base_always && is_ao_occluder(registry, snapshot.get_block(bx, by, bz), face_dir);
    if !base_occ {
        sky_sum += u16::from(snapshot.get_sky_light(bx, by, bz));
        blk_sum += u16::from(snapshot.get_block_light(bx, by, bz));
        count += 1;
    }
    if !s1_occ {
        sky_sum += u16::from(snapshot.get_sky_light(s1x, s1y, s1z));
        blk_sum += u16::from(snapshot.get_block_light(s1x, s1y, s1z));
        count += 1;
    }
    if !s2_occ {
        sky_sum += u16::from(snapshot.get_sky_light(s2x, s2y, s2z));
        blk_sum += u16::from(snapshot.get_block_light(s2x, s2y, s2z));
        count += 1;
    }
    if (!s1_occ || !s2_occ) && !c_occ {
        sky_sum += u16::from(snapshot.get_sky_light(cx, cy, cz));
        blk_sum += u16::from(snapshot.get_block_light(cx, cy, cz));
        count += 1;
    }

    if count == 0 {
        sky_sum = u16::from(snapshot.get_sky_light(bx, by, bz));
        blk_sum = u16::from(snapshot.get_block_light(bx, by, bz));
        count = 1;
    }

    (
        ao,
        smooth_light_u8(sky_sum, count),
        smooth_light_u8(blk_sum, count),
    )
}

/// Computes cropped side UVs for slabs and fluids while keeping top/bottom UVs full `[0, 1]`.
#[inline]
fn adjust_uv(base_uv: [f32; 2], extents: BoxExtents, dir: Direction) -> [f32; 2] {
    match dir {
        Direction::Up | Direction::Down => base_uv,
        Direction::South | Direction::North | Direction::East | Direction::West => {
            // base_uv[1] == 0.0 is the top edge (max_y), 1.0 is the bottom edge (min_y).
            let v = if base_uv[1] == 0.0 {
                1.0 - extents.max[1]
            } else {
                1.0 - extents.min[1]
            };
            [base_uv[0], v]
        }
    }
}

/// Reusable section mesher holding pre-allocated per-layer output buffers.
///
/// Repeated calls to [`Self::mesh_section`] clear and reuse internal `Vec` capacities,
/// performing zero heap allocations after warm-up.
#[derive(Clone, Debug, Default)]
pub struct Mesher {
    output: SectionMesh,
}

impl Mesher {
    /// Creates a new [`Mesher`] with empty output buffers.
    pub fn new() -> Self {
        Self {
            output: SectionMesh::default(),
        }
    }

    /// Creates a new [`Mesher`] with pre-allocated per-layer quad capacities
    /// in order `[Opaque, Cutout, Translucent, Fluid]`.
    pub fn with_capacity(quads_per_layer: [usize; 4]) -> Self {
        Self {
            output: SectionMesh::with_capacities(quads_per_layer),
        }
    }

    /// Returns the most recently generated [`SectionMesh`].
    pub fn last_mesh(&self) -> &SectionMesh {
        &self.output
    }

    /// Shrinks internal buffer capacities to match the last generated mesh.
    pub fn shrink_to_fit(&mut self) {
        self.output.shrink_to_fit();
    }

    /// Meshes one 16×16×16 [`SectionSnapshot`] into per-layer culled quads with per-vertex
    /// ambient occlusion and smooth sky/block lighting.
    ///
    /// Iteration order is strictly deterministic: YZX (`ly in 0..16`, `lz in 0..16`,
    /// `lx in 0..16`), then [`Direction::ALL`], then fixed CCW corner order `0..4`.
    #[allow(clippy::too_many_lines)] // one cohesive section-meshing pass
    pub fn mesh_section(
        &mut self,
        snapshot: &SectionSnapshot,
        registry: &Registry,
    ) -> &SectionMesh {
        self.output.clear();
        self.output.pos = snapshot.pos();

        let mut faces_culled: u32 = 0;
        let mut non_air_blocks: u16 = 0;

        for ly in 0..16_i32 {
            for lz in 0..16_i32 {
                for lx in 0..16_i32 {
                    let block_id = snapshot.get_block(lx, ly, lz);
                    if block_id.is_air() {
                        continue;
                    }
                    let Some(def) = registry.get(block_id) else {
                        continue;
                    };
                    if def.shape == BlockShape::Empty && def.render_layer != RenderLayer::Fluid {
                        continue;
                    }
                    non_air_blocks += 1;

                    let extents = if def.render_layer == RenderLayer::Fluid {
                        let above_same = snapshot.get_block(lx, ly + 1, lz) == block_id;
                        let top_y = if above_same {
                            1.0
                        } else {
                            FLUID_SURFACE_HEIGHT
                        };
                        BoxExtents {
                            min: [0.0, 0.0, 0.0],
                            max: [1.0, top_y, 1.0],
                        }
                    } else {
                        match def.shape {
                            BlockShape::FullCube => FULL_CUBE_EXTENTS,
                            BlockShape::SlabBottom => SLAB_BOTTOM_EXTENTS,
                            BlockShape::SlabTop => SLAB_TOP_EXTENTS,
                            BlockShape::NonFull => non_full_extents(block_id),
                            BlockShape::Empty => continue,
                        }
                    };

                    let is_non_full_prop =
                        def.render_layer != RenderLayer::Fluid && def.shape == BlockShape::NonFull;
                    let emissive = def.emission > 0;
                    let layer = def.render_layer;

                    for dir in Direction::ALL {
                        let (dx, dy, dz) = dir.offset();
                        let nx = lx + dx;
                        let ny = ly + dy;
                        let nz = lz + dz;
                        let neighbor_id = snapshot.get_block(nx, ny, nz);
                        let neighbor_def = registry.get(neighbor_id);

                        if !should_emit_face(block_id, def, extents, neighbor_id, neighbor_def, dir)
                        {
                            faces_culled += 1;
                            continue;
                        }

                        let tile_id = tile_for_face(block_id, dir);
                        let flags = pack_flags(tint_for_face(block_id, dir), emissive);
                        let face_idx = dir.index();
                        let corners = &FACE_CORNERS[face_idx];

                        let is_recessed_slab = (def.shape == BlockShape::SlabBottom
                            && dir == Direction::Up)
                            || (def.shape == BlockShape::SlabTop && dir == Direction::Down);
                        let is_inset_prop_face = is_non_full_prop && !is_face_flush(extents, dir);

                        let layer_mesh = self.output.layer_mut(layer);
                        let base_vertex = layer_mesh.vertices.len() as u32;
                        let mut aos = [3u8; 4];

                        for (ci, spec) in corners.iter().enumerate() {
                            let px = lx as f32
                                + if spec.selector[0] == 0 {
                                    extents.min[0]
                                } else {
                                    extents.max[0]
                                };
                            let py = ly as f32
                                + if spec.selector[1] == 0 {
                                    extents.min[1]
                                } else {
                                    extents.max[1]
                                };
                            let pz = lz as f32
                                + if spec.selector[2] == 0 {
                                    extents.min[2]
                                } else {
                                    extents.max[2]
                                };

                            let (ao, sky_light, block_light) = if is_inset_prop_face {
                                (
                                    3u8,
                                    light_to_u8(snapshot.get_sky_light(lx, ly, lz)),
                                    light_to_u8(snapshot.get_block_light(lx, ly, lz)),
                                )
                            } else if is_recessed_slab {
                                sample_vertex_ao_and_light(
                                    snapshot,
                                    registry,
                                    [lx, ly, lz],
                                    spec.t1,
                                    spec.t2,
                                    dir,
                                    true,
                                )
                            } else {
                                sample_vertex_ao_and_light(
                                    snapshot,
                                    registry,
                                    [nx, ny, nz],
                                    spec.t1,
                                    spec.t2,
                                    dir,
                                    false,
                                )
                            };

                            aos[ci] = ao;
                            let uv = if is_non_full_prop {
                                spec.uv
                            } else {
                                adjust_uv(spec.uv, extents, dir)
                            };

                            layer_mesh.vertices.push(Vertex {
                                position: [px, py, pz],
                                uv,
                                tile_id,
                                face_dir: face_idx as u8,
                                flags,
                                ao,
                                sky_light,
                                block_light,
                                _pad: 0,
                            });
                        }

                        // Quad diagonal flip rule: compare opposite-corner AO sums.
                        // Flip to diagonal 1-3 iff a0 + a2 < a1 + a3; ties keep default 0-2.
                        if u16::from(aos[0]) + u16::from(aos[2])
                            < u16::from(aos[1]) + u16::from(aos[3])
                        {
                            layer_mesh.indices.extend_from_slice(&[
                                base_vertex + 1,
                                base_vertex + 2,
                                base_vertex + 3,
                                base_vertex + 1,
                                base_vertex + 3,
                                base_vertex,
                            ]);
                        } else {
                            layer_mesh.indices.extend_from_slice(&[
                                base_vertex,
                                base_vertex + 1,
                                base_vertex + 2,
                                base_vertex,
                                base_vertex + 2,
                                base_vertex + 3,
                            ]);
                        }
                    }
                }
            }
        }

        let opaque = LayerStats::from_layer(&self.output.opaque);
        let cutout = LayerStats::from_layer(&self.output.cutout);
        let translucent = LayerStats::from_layer(&self.output.translucent);
        let fluid = LayerStats::from_layer(&self.output.fluid);

        let total_quads = opaque.quads + cutout.quads + translucent.quads + fluid.quads;
        let total_vertices =
            opaque.vertices + cutout.vertices + translucent.vertices + fluid.vertices;
        let total_indices = opaque.indices + cutout.indices + translucent.indices + fluid.indices;

        self.output.stats = MeshStats {
            opaque,
            cutout,
            translucent,
            fluid,
            total_quads,
            total_vertices,
            total_indices,
            faces_culled,
            non_air_blocks,
            is_empty: total_quads == 0,
        };

        &self.output
    }
}
