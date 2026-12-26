//! Core section mesher: culling, sub-block geometry, per-vertex AO, and smooth lighting.

use zc_registry::{builtin, face_mask, BlockDef, BlockShape, BlockStateId, Registry, RenderLayer};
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

/// Fluid surface height of a source block (level 8) when the cell above is
/// not the same fluid kind (`14/16 = 0.875`). Flowing levels scale linearly:
/// `height = FLUID_SURFACE_HEIGHT * level / 8`.
pub const FLUID_SURFACE_HEIGHT: f32 = 14.0 / 16.0;

/// Surface height of a builtin fluid state by level; non-builtin fluids
/// (custom registry) render at source height.
#[must_use]
pub fn fluid_surface_height(id: BlockStateId) -> f32 {
    let level = zc_registry::builtin::fluid_level(id).unwrap_or(8);
    FLUID_SURFACE_HEIGHT * f32::from(level) / 8.0
}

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
#[must_use]
pub const fn non_full_extents(id: BlockStateId) -> BoxExtents {
    match id {
        builtin::TORCH | builtin::REDSTONE_TORCH | builtin::REDSTONE_TORCH_OFF => TORCH_EXTENTS,
        builtin::LANTERN => LANTERN_EXTENTS,
        builtin::LEVER_OFF | builtin::LEVER_ON => LEVER_EXTENTS,
        id if builtin::is_redstone_wire(id) => WIRE_EXTENTS,
        builtin::DIRT_PATH => FARMLAND_EXTENTS,
        id if builtin::farmland_moisture(id).is_some() => FARMLAND_EXTENTS,
        id if id.get() >= 776 && id.get() <= 791 => CARPET_EXTENTS,
        _ => FALLBACK_NON_FULL_EXTENTS,
    }
}

/// Carpet extents (full footprint, 1/16 tall).
pub const CARPET_EXTENTS: BoxExtents = BoxExtents {
    min: [0.0, 0.0, 0.0],
    max: [1.0, 1.0 / 16.0, 1.0],
};

/// Farmland extents (full footprint, 15/16 tall).
pub const FARMLAND_EXTENTS: BoxExtents = BoxExtents {
    min: [0.0, 0.0, 0.0],
    max: [1.0, 15.0 / 16.0, 1.0],
};

/// Redstone wire dust extents (full footprint, `1/16` tall on the floor).
pub const WIRE_EXTENTS: BoxExtents = BoxExtents {
    min: [0.0, 0.0, 0.0],
    max: [1.0, 1.0 / 16.0, 1.0],
};

/// Lever extents (centred base, `8/16` tall; no orientation in R6b).
pub const LEVER_EXTENTS: BoxExtents = BoxExtents {
    min: [6.0 / 16.0, 0.0, 6.0 / 16.0],
    max: [10.0 / 16.0, 8.0 / 16.0, 10.0 / 16.0],
};

/// Corner selector (`0` = box min, `1` = box max) plus indices into the 3×3 face plane.
#[derive(Copy, Clone)]
struct FaceCornerSpec {
    /// `[x_is_max, y_is_max, z_is_max]` (`0` selects `min`, `1` selects `max`).
    selector: [u8; 3],
    /// Edge and corner indices in the 3×3 face-plane sample grid.
    s1_idx: usize,
    s2_idx: usize,
    c_idx: usize,
    /// Base tile-local UV `[u, v]` for a full face (`v = 0` top, `v = 1` bottom).
    uv: [f32; 2],
}

/// Per-face basis vectors `(u_axis, v_axis)` defining the 3×3 sampling plane around `base`.
///
/// Grid indices for `(du, dv) in {-1, 0, +1}^2`:
/// ```text
///   0: (-1,-1)   1: ( 0,-1)   2: (+1,-1)
///   3: (-1, 0)   4: ( 0, 0)   5: (+1, 0)
///   6: (-1,+1)   7: ( 0,+1)   8: (+1,+1)
/// ```
struct FacePlaneBasis {
    u_axis: [i32; 3],
    v_axis: [i32; 3],
    corners: [FaceCornerSpec; 4],
}

/// Plain const face table indexed by `Direction::index()` (`Up, Down, South, North, East, West`).
///
/// Corners `0..4` are ordered strictly counter-clockwise (CCW) when viewed from outside
/// the face in our right-handed Y-up coordinate system (`+X` East, `+Y` Up, `+Z` South).
const FACE_PLANES: [FacePlaneBasis; 6] = [
    // 0: Up (+Y): u = +X, v = +Z
    FacePlaneBasis {
        u_axis: [1, 0, 0],
        v_axis: [0, 0, 1],
        corners: [
            FaceCornerSpec {
                selector: [0, 1, 1],
                s1_idx: 3,
                s2_idx: 7,
                c_idx: 6,
                uv: [0.0, 1.0],
            },
            FaceCornerSpec {
                selector: [1, 1, 1],
                s1_idx: 5,
                s2_idx: 7,
                c_idx: 8,
                uv: [1.0, 1.0],
            },
            FaceCornerSpec {
                selector: [1, 1, 0],
                s1_idx: 5,
                s2_idx: 1,
                c_idx: 2,
                uv: [1.0, 0.0],
            },
            FaceCornerSpec {
                selector: [0, 1, 0],
                s1_idx: 3,
                s2_idx: 1,
                c_idx: 0,
                uv: [0.0, 0.0],
            },
        ],
    },
    // 1: Down (-Y): u = +X, v = +Z
    FacePlaneBasis {
        u_axis: [1, 0, 0],
        v_axis: [0, 0, 1],
        corners: [
            FaceCornerSpec {
                selector: [0, 0, 0],
                s1_idx: 3,
                s2_idx: 1,
                c_idx: 0,
                uv: [0.0, 1.0],
            },
            FaceCornerSpec {
                selector: [1, 0, 0],
                s1_idx: 5,
                s2_idx: 1,
                c_idx: 2,
                uv: [1.0, 1.0],
            },
            FaceCornerSpec {
                selector: [1, 0, 1],
                s1_idx: 5,
                s2_idx: 7,
                c_idx: 8,
                uv: [1.0, 0.0],
            },
            FaceCornerSpec {
                selector: [0, 0, 1],
                s1_idx: 3,
                s2_idx: 7,
                c_idx: 6,
                uv: [0.0, 0.0],
            },
        ],
    },
    // 2: South (+Z): u = +X, v = +Y
    FacePlaneBasis {
        u_axis: [1, 0, 0],
        v_axis: [0, 1, 0],
        corners: [
            FaceCornerSpec {
                selector: [0, 0, 1],
                s1_idx: 3,
                s2_idx: 1,
                c_idx: 0,
                uv: [0.0, 1.0],
            },
            FaceCornerSpec {
                selector: [1, 0, 1],
                s1_idx: 5,
                s2_idx: 1,
                c_idx: 2,
                uv: [1.0, 1.0],
            },
            FaceCornerSpec {
                selector: [1, 1, 1],
                s1_idx: 5,
                s2_idx: 7,
                c_idx: 8,
                uv: [1.0, 0.0],
            },
            FaceCornerSpec {
                selector: [0, 1, 1],
                s1_idx: 3,
                s2_idx: 7,
                c_idx: 6,
                uv: [0.0, 0.0],
            },
        ],
    },
    // 3: North (-Z): u = +X, v = +Y
    FacePlaneBasis {
        u_axis: [1, 0, 0],
        v_axis: [0, 1, 0],
        corners: [
            FaceCornerSpec {
                selector: [1, 0, 0],
                s1_idx: 5,
                s2_idx: 1,
                c_idx: 2,
                uv: [0.0, 1.0],
            },
            FaceCornerSpec {
                selector: [0, 0, 0],
                s1_idx: 3,
                s2_idx: 1,
                c_idx: 0,
                uv: [1.0, 1.0],
            },
            FaceCornerSpec {
                selector: [0, 1, 0],
                s1_idx: 3,
                s2_idx: 7,
                c_idx: 6,
                uv: [1.0, 0.0],
            },
            FaceCornerSpec {
                selector: [1, 1, 0],
                s1_idx: 5,
                s2_idx: 7,
                c_idx: 8,
                uv: [0.0, 0.0],
            },
        ],
    },
    // 4: East (+X): u = +Z, v = +Y
    FacePlaneBasis {
        u_axis: [0, 0, 1],
        v_axis: [0, 1, 0],
        corners: [
            FaceCornerSpec {
                selector: [1, 0, 1],
                s1_idx: 5,
                s2_idx: 1,
                c_idx: 2,
                uv: [0.0, 1.0],
            },
            FaceCornerSpec {
                selector: [1, 0, 0],
                s1_idx: 3,
                s2_idx: 1,
                c_idx: 0,
                uv: [1.0, 1.0],
            },
            FaceCornerSpec {
                selector: [1, 1, 0],
                s1_idx: 3,
                s2_idx: 7,
                c_idx: 6,
                uv: [1.0, 0.0],
            },
            FaceCornerSpec {
                selector: [1, 1, 1],
                s1_idx: 5,
                s2_idx: 7,
                c_idx: 8,
                uv: [0.0, 0.0],
            },
        ],
    },
    // 5: West (-X): u = +Z, v = +Y
    FacePlaneBasis {
        u_axis: [0, 0, 1],
        v_axis: [0, 1, 0],
        corners: [
            FaceCornerSpec {
                selector: [0, 0, 0],
                s1_idx: 3,
                s2_idx: 1,
                c_idx: 0,
                uv: [0.0, 1.0],
            },
            FaceCornerSpec {
                selector: [0, 0, 1],
                s1_idx: 5,
                s2_idx: 1,
                c_idx: 2,
                uv: [1.0, 1.0],
            },
            FaceCornerSpec {
                selector: [0, 1, 1],
                s1_idx: 5,
                s2_idx: 7,
                c_idx: 8,
                uv: [1.0, 0.0],
            },
            FaceCornerSpec {
                selector: [0, 1, 0],
                s1_idx: 3,
                s2_idx: 7,
                c_idx: 6,
                uv: [0.0, 0.0],
            },
        ],
    },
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

/// Returns `true` if `cell_id` occludes the given `occ_mask` bit.
#[inline]
fn is_ao_occluder_mask(registry: &Registry, cell_id: BlockStateId, occ_mask: u8) -> bool {
    if cell_id.is_air() {
        return false;
    }
    registry
        .get(cell_id)
        .is_some_and(|def| def.occludes_face(occ_mask))
}

/// Determines whether a face in `dir` should be emitted (returns `false` when culled).
#[inline]
fn should_emit_face(
    block_id: BlockStateId,
    def: &BlockDef,
    extents: BoxExtents,
    neighbor_id: BlockStateId,
    neighbor_def: Option<&BlockDef>,
    n_occ: bool,
    dir: Direction,
) -> bool {
    if def.render_layer == RenderLayer::Fluid {
        if neighbor_id == block_id {
            return false;
        }
        // Same fluid kind at a different level: the taller cell shows its
        // step face against the shorter one; the shorter cell culls against
        // the taller. Top faces show unless the same kind continues above.
        let own_kind = zc_registry::builtin::fluid_kind(block_id);
        if own_kind.is_some() && own_kind == zc_registry::builtin::fluid_kind(neighbor_id) {
            let own_level = zc_registry::builtin::fluid_level(block_id).unwrap_or(8);
            let neighbor_level = zc_registry::builtin::fluid_level(neighbor_id).unwrap_or(8);
            return match dir {
                Direction::Up | Direction::Down => false,
                _ => own_level > neighbor_level,
            };
        }
        return match dir {
            Direction::Up => true,
            _ => !n_occ,
        };
    }

    match def.shape {
        BlockShape::Empty | BlockShape::Cross => false,
        BlockShape::FullCube => match def.render_layer {
            RenderLayer::Opaque => !n_occ,
            RenderLayer::Cutout | RenderLayer::Translucent => !n_occ && neighbor_id != block_id,
            RenderLayer::Fluid => false,
        },
        BlockShape::SlabBottom => match dir {
            Direction::Up => true,
            Direction::Down => !n_occ,
            Direction::South | Direction::North | Direction::East | Direction::West => {
                if n_occ {
                    return false;
                }
                match neighbor_def {
                    Some(nd) if nd.shape == BlockShape::SlabBottom => {
                        nd.render_layer != RenderLayer::Opaque
                            && (def.render_layer == RenderLayer::Opaque || neighbor_id != block_id)
                    }
                    _ => true,
                }
            }
        },
        BlockShape::SlabTop => match dir {
            Direction::Down => true,
            Direction::Up => !n_occ,
            Direction::South | Direction::North | Direction::East | Direction::West => {
                if n_occ {
                    return false;
                }
                match neighbor_def {
                    Some(nd) if nd.shape == BlockShape::SlabTop => {
                        nd.render_layer != RenderLayer::Opaque
                            && (def.render_layer == RenderLayer::Opaque || neighbor_id != block_id)
                    }
                    _ => true,
                }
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

/// Cached 3×3 sample in a face's AO/smooth-light plane (sampled once per emitted face).
struct PlaneSample {
    occ: [bool; 9],
    sky: [u8; 9],
    blk: [u8; 9],
}

impl PlaneSample {
    /// Unrolled 3×3 plane sampler: fetches center + 4 edges + 4 corners (skipping corner
    /// light reads whenever blocked by both adjacent edges).
    #[inline]
    fn sample(
        snapshot: &SectionSnapshot,
        registry: &Registry,
        base: [i32; 3],
        basis: &FacePlaneBasis,
        occ_mask: u8,
        base_occ: bool,
    ) -> Self {
        let mut occ = [false; 9];
        let mut sky = [0u8; 9];
        let mut blk = [0u8; 9];

        let [bx, by, bz] = base;
        let [ux, uy, uz] = basis.u_axis;
        let [vx, vy, vz] = basis.v_axis;

        occ[4] = base_occ;
        sky[4] = snapshot.get_sky_light(bx, by, bz);
        blk[4] = snapshot.get_block_light(bx, by, bz);

        let sample_one = |x: i32, y: i32, z: i32| -> (bool, u8, u8) {
            let is_occ = is_ao_occluder_mask(registry, snapshot.get_block(x, y, z), occ_mask);
            if is_occ {
                (true, 0, 0)
            } else {
                (
                    false,
                    snapshot.get_sky_light(x, y, z),
                    snapshot.get_block_light(x, y, z),
                )
            }
        };

        (occ[1], sky[1], blk[1]) = sample_one(bx - vx, by - vy, bz - vz);
        (occ[3], sky[3], blk[3]) = sample_one(bx - ux, by - uy, bz - uz);
        (occ[5], sky[5], blk[5]) = sample_one(bx + ux, by + uy, bz + uz);
        (occ[7], sky[7], blk[7]) = sample_one(bx + vx, by + vy, bz + vz);

        if !(occ[3] && occ[1]) {
            (occ[0], sky[0], blk[0]) = sample_one(bx - ux - vx, by - uy - vy, bz - uz - vz);
        }
        if !(occ[5] && occ[1]) {
            (occ[2], sky[2], blk[2]) = sample_one(bx + ux - vx, by + uy - vy, bz + uz - vz);
        }
        if !(occ[3] && occ[7]) {
            (occ[6], sky[6], blk[6]) = sample_one(bx - ux + vx, by - uy + vy, bz - uz + vz);
        }
        if !(occ[5] && occ[7]) {
            (occ[8], sky[8], blk[8]) = sample_one(bx + ux + vx, by + uy + vy, bz + uz + vz);
        }

        Self { occ, sky, blk }
    }

    /// Evaluates `(ao, sky_light_u8, block_light_u8)` for one corner from the cached 3×3 plane.
    #[inline]
    fn corner_ao_and_light(&self, spec: &FaceCornerSpec) -> (u8, u8, u8) {
        let s1 = spec.s1_idx;
        let s2 = spec.s2_idx;
        let c = spec.c_idx;

        let s1_occ = self.occ[s1];
        let s2_occ = self.occ[s2];
        let c_occ = self.occ[c];

        let ao: u8 = if s1_occ && s2_occ {
            0
        } else {
            3 - (u8::from(s1_occ) + u8::from(s2_occ) + u8::from(c_occ))
        };

        let mut sky_sum: u16 = 0;
        let mut blk_sum: u16 = 0;
        let mut count: u8 = 0;

        if !self.occ[4] {
            sky_sum += u16::from(self.sky[4]);
            blk_sum += u16::from(self.blk[4]);
            count += 1;
        }
        if !s1_occ {
            sky_sum += u16::from(self.sky[s1]);
            blk_sum += u16::from(self.blk[s1]);
            count += 1;
        }
        if !s2_occ {
            sky_sum += u16::from(self.sky[s2]);
            blk_sum += u16::from(self.blk[s2]);
            count += 1;
        }
        if (!s1_occ || !s2_occ) && !c_occ {
            sky_sum += u16::from(self.sky[c]);
            blk_sum += u16::from(self.blk[c]);
            count += 1;
        }

        if count == 0 {
            sky_sum = u16::from(self.sky[4]);
            blk_sum = u16::from(self.blk[4]);
            count = 1;
        }

        (
            ao,
            smooth_light_u8(sky_sum, count),
            smooth_light_u8(blk_sum, count),
        )
    }
}

/// Computes cropped UVs for a Wave 4 multi-box model face from block-local `[0, 1]^3` coordinates.
#[inline]
fn crop_uv_for_box(local_pos: [f32; 3], dir: Direction) -> [f32; 2] {
    match dir {
        Direction::Up | Direction::Down => [local_pos[0], local_pos[2]],
        Direction::South => [local_pos[0], 1.0 - local_pos[1]],
        Direction::North => [1.0 - local_pos[0], 1.0 - local_pos[1]],
        Direction::East => [1.0 - local_pos[2], 1.0 - local_pos[1]],
        Direction::West => [local_pos[2], 1.0 - local_pos[1]],
    }
}

/// Computes cropped side UVs for slabs and fluids while keeping top/bottom UVs full `[0, 1]`.
#[inline]
fn adjust_uv(base_uv: [f32; 2], extents: BoxExtents, dir: Direction) -> [f32; 2] {
    match dir {
        Direction::Up | Direction::Down => base_uv,
        Direction::South | Direction::North | Direction::East | Direction::West => {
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
    #[must_use]
    pub fn new() -> Self {
        Self {
            output: SectionMesh::default(),
        }
    }

    /// Creates a new [`Mesher`] with pre-allocated per-layer quad capacities
    /// in order `[Opaque, Cutout, Translucent, Fluid]`.
    #[must_use]
    pub fn with_capacity(quads_per_layer: [usize; 4]) -> Self {
        Self {
            output: SectionMesh::with_capacities(quads_per_layer),
        }
    }

    /// Returns the most recently generated [`SectionMesh`].
    #[must_use]
    pub fn last_mesh(&self) -> &SectionMesh {
        &self.output
    }

    /// Shrinks internal buffer capacities to match the last generated mesh.
    pub fn shrink_to_fit(&mut self) {
        self.output.shrink_to_fit();
    }

    /// Meshes one 16×16×16 [`SectionSnapshot`] into `self`'s reusable internal buffer.
    ///
    /// Iteration order is strictly deterministic: YZX (`ly in 0..16`, `lz in 0..16`,
    /// `lx in 0..16`), then [`Direction::ALL`], then fixed CCW corner order `0..4`.
    pub fn mesh_section(
        &mut self,
        snapshot: &SectionSnapshot,
        registry: &Registry,
    ) -> &SectionMesh {
        mesh_section_impl(snapshot, registry, &mut self.output);
        &self.output
    }

    /// Meshes one 16×16×16 [`SectionSnapshot`] directly into a caller-owned [`SectionMesh`],
    /// clearing and reusing its existing heap allocations.
    ///
    /// Designed for worker-thread chunk streaming and remesh-on-edit pools that transfer
    /// owned [`SectionMesh`] buffers to `zc-render` without cloning.
    pub fn mesh_section_into(
        &mut self,
        snapshot: &SectionSnapshot,
        registry: &Registry,
        out: &mut SectionMesh,
    ) {
        mesh_section_impl(snapshot, registry, out);
    }
}

fn wire_connects(id: BlockStateId) -> bool {
    builtin::is_redstone_wire(id)
        || id == builtin::LEVER_ON
        || id == builtin::LEVER_OFF
        || id == builtin::REDSTONE_TORCH
        || id == builtin::REDSTONE_TORCH_OFF
        || id == builtin::REDSTONE_LAMP
        || id == builtin::REDSTONE_LAMP_LIT
        || id == builtin::TNT
        || id == builtin::REDSTONE_BLOCK
        || builtin::is_piston_base(id)
        || builtin::is_command_block(id)
}

/// Center dot plus one arm per connected side (Minecraft dust shape).
fn wire_boxes(snapshot: &SectionSnapshot, lx: i32, ly: i32, lz: i32) -> Vec<BoxExtents> {
    let c = 6.0 / 16.0;
    let d = 10.0 / 16.0;
    let h = 1.0 / 16.0;
    let mut boxes = vec![BoxExtents {
        min: [c, 0.0, c],
        max: [d, h, d],
    }];
    let sides = [
        (
            1,
            0,
            BoxExtents {
                min: [d, 0.0, c],
                max: [1.0, h, d],
            },
        ),
        (
            -1,
            0,
            BoxExtents {
                min: [0.0, 0.0, c],
                max: [c, h, d],
            },
        ),
        (
            0,
            1,
            BoxExtents {
                min: [c, 0.0, d],
                max: [d, h, 1.0],
            },
        ),
        (
            0,
            -1,
            BoxExtents {
                min: [c, 0.0, 0.0],
                max: [d, h, c],
            },
        ),
    ];
    for (dx, dz, arm) in sides {
        let connected = wire_connects(snapshot.get_block(lx + dx, ly, lz + dz))
            || builtin::is_redstone_wire(snapshot.get_block(lx + dx, ly + 1, lz + dz))
            || builtin::is_redstone_wire(snapshot.get_block(lx + dx, ly - 1, lz + dz));
        if connected {
            boxes.push(arm);
        }
    }
    // Straight-through rule: a lone wire with exactly one connection
    // also draws the opposite arm in Minecraft; isolated dot stays dot.
    if boxes.len() == 2 {
        let arm = boxes[1];
        let opposite = BoxExtents {
            min: [1.0 - arm.max[0], 0.0, 1.0 - arm.max[2]],
            max: [1.0 - arm.min[0], h, 1.0 - arm.min[2]],
        };
        boxes.push(opposite);
    }
    boxes
}

#[allow(clippy::too_many_lines)] // one cohesive section-meshing pass
fn mesh_section_impl(snapshot: &SectionSnapshot, registry: &Registry, out: &mut SectionMesh) {
    out.clear();
    out.pos = snapshot.pos();

    let mut faces_culled: u32 = 0;
    let mut non_air_blocks: u16 = 0;

    // 1-entry MRU cache for consecutive identical blocks along X in YZX order.
    let mut cached_id = BlockStateId::AIR;
    let mut cached_def: Option<&BlockDef> = None;

    for ly in 0..16_i32 {
        let origin_y = ly as f32;
        for lz in 0..16_i32 {
            let origin_z = lz as f32;
            // Sliding X scanline: reuse west/cur/east across consecutive lx cells.
            let mut west_id = snapshot.get_block(-1, ly, lz);
            let mut block_id = snapshot.get_block(0, ly, lz);

            for lx in 0..16_i32 {
                let east_id = snapshot.get_block(lx + 1, ly, lz);

                if block_id.is_air() {
                    west_id = block_id;
                    block_id = east_id;
                    continue;
                }

                let def = if block_id == cached_id {
                    cached_def
                } else {
                    cached_id = block_id;
                    cached_def = registry.get(block_id);
                    cached_def
                };
                let Some(def) = def else {
                    west_id = block_id;
                    block_id = east_id;
                    continue;
                };

                let is_fluid = def.render_layer == RenderLayer::Fluid;
                if def.shape == BlockShape::Empty && !is_fluid {
                    west_id = block_id;
                    block_id = east_id;
                    continue;
                }
                non_air_blocks += 1;

                let up_id = snapshot.get_block(lx, ly + 1, lz);
                let extents = if is_fluid {
                    let same_kind_above = zc_registry::builtin::fluid_kind(block_id).is_some()
                        && zc_registry::builtin::fluid_kind(block_id)
                            == zc_registry::builtin::fluid_kind(up_id);
                    let top_y = if same_kind_above || up_id == block_id {
                        1.0
                    } else {
                        fluid_surface_height(block_id)
                    };
                    BoxExtents {
                        min: [0.0, 0.0, 0.0],
                        max: [1.0, top_y, 1.0],
                    }
                } else {
                    match def.shape {
                        BlockShape::FullCube | BlockShape::Cross => FULL_CUBE_EXTENTS,
                        BlockShape::SlabBottom => SLAB_BOTTOM_EXTENTS,
                        BlockShape::SlabTop => SLAB_TOP_EXTENTS,
                        BlockShape::NonFull => non_full_extents(block_id),
                        BlockShape::Empty => {
                            west_id = block_id;
                            block_id = east_id;
                            continue;
                        }
                    }
                };

                let is_non_full_prop = !is_fluid && def.shape == BlockShape::NonFull;
                let emissive = def.emission > 0
                    || builtin::redstone_wire_power(block_id).is_some_and(|power| power > 0);
                let layer = def.render_layer;
                let self_culls_same = is_fluid
                    || (def.shape == BlockShape::FullCube
                        && (layer != RenderLayer::Opaque || def.face_occlusion == face_mask::ALL));

                let down_id = snapshot.get_block(lx, ly - 1, lz);
                let south_id = snapshot.get_block(lx, ly, lz + 1);
                let north_id = snapshot.get_block(lx, ly, lz - 1);

                // Fast path for completely buried identical blocks (dominant case in terrain).
                if self_culls_same
                    && up_id == block_id
                    && down_id == block_id
                    && south_id == block_id
                    && north_id == block_id
                    && east_id == block_id
                    && west_id == block_id
                {
                    faces_culled += 6;
                    west_id = block_id;
                    block_id = east_id;
                    continue;
                }

                let neighbors = [up_id, down_id, south_id, north_id, east_id, west_id];

                let origin_x = lx as f32;

                if def.shape == BlockShape::Cross {
                    // Two diagonal quads (both windings: cutout pipeline
                    // culling must never hide the plant from behind).
                    let tile_id = tile_for_face(block_id, Direction::South);
                    let flags = pack_flags(tint_for_face(block_id, Direction::South), false);
                    let sky = light_to_u8(snapshot.get_sky_light(lx, ly, lz));
                    let blk = light_to_u8(snapshot.get_block_light(lx, ly, lz));
                    let layer_mesh = out.layer_mut(layer);
                    let quads: [[[f32; 3]; 4]; 2] = [
                        [
                            [origin_x, origin_y, origin_z],
                            [origin_x + 1.0, origin_y, origin_z + 1.0],
                            [origin_x + 1.0, origin_y + 1.0, origin_z + 1.0],
                            [origin_x, origin_y + 1.0, origin_z],
                        ],
                        [
                            [origin_x + 1.0, origin_y, origin_z],
                            [origin_x, origin_y, origin_z + 1.0],
                            [origin_x, origin_y + 1.0, origin_z + 1.0],
                            [origin_x + 1.0, origin_y + 1.0, origin_z],
                        ],
                    ];
                    for quad in quads {
                        for flip in [false, true] {
                            let base = u32::try_from(layer_mesh.vertices.len()).unwrap_or(u32::MAX);
                            let uvs = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
                            for (i, pos) in quad.iter().enumerate() {
                                layer_mesh.vertices.push(Vertex {
                                    position: *pos,
                                    uv: uvs[i],
                                    tile_id,
                                    face_dir: 2,
                                    flags,
                                    ao: 3,
                                    sky_light: sky,
                                    block_light: blk,
                                    _pad: 0,
                                });
                            }
                            if flip {
                                layer_mesh.indices.extend_from_slice(&[
                                    base,
                                    base + 2,
                                    base + 1,
                                    base,
                                    base + 3,
                                    base + 2,
                                ]);
                            } else {
                                layer_mesh.indices.extend_from_slice(&[
                                    base,
                                    base + 1,
                                    base + 2,
                                    base,
                                    base + 2,
                                    base + 3,
                                ]);
                            }
                        }
                    }
                }

                let boxes: Vec<(BoxExtents, bool)> = if builtin::is_redstone_wire(block_id) {
                    wire_boxes(snapshot, lx, ly, lz)
                        .into_iter()
                        .map(|b| (b, false))
                        .collect()
                } else if let Some(mboxes) =
                    zc_registry::shapes::wave4_model_boxes(block_id, neighbors, registry)
                {
                    mboxes
                        .into_iter()
                        .map(|mb| {
                            (
                                BoxExtents {
                                    min: mb.min,
                                    max: mb.max,
                                },
                                mb.uv_crop,
                            )
                        })
                        .collect()
                } else {
                    vec![(extents, false)]
                };
                for (extents, uv_crop) in boxes {
                    for (face_idx, dir) in Direction::ALL
                        .into_iter()
                        .enumerate()
                        .filter(|_| def.shape != BlockShape::Cross)
                    {
                        let neighbor_id = neighbors[face_idx];

                        if neighbor_id == block_id && self_culls_same {
                            faces_culled += 1;
                            continue;
                        }

                        let (neighbor_def, n_occ) = if neighbor_id.is_air() {
                            (None, false)
                        } else {
                            let nd = registry.get(neighbor_id);
                            let entry_mask = dir.opposite().face_mask();
                            let occ = nd.is_some_and(|d| d.occludes_face(entry_mask));
                            (nd, occ)
                        };

                        if !should_emit_face(
                            block_id,
                            def,
                            extents,
                            neighbor_id,
                            neighbor_def,
                            n_occ,
                            dir,
                        ) {
                            faces_culled += 1;
                            continue;
                        }

                        let (dx, dy, dz) = dir.offset();
                        let nx = lx + dx;
                        let ny = ly + dy;
                        let nz = lz + dz;

                        let tile_id = tile_for_face(block_id, dir);
                        let flags = pack_flags(tint_for_face(block_id, dir), emissive);
                        let face_dir_u8 = u8::try_from(face_idx).unwrap_or(0);
                        let basis = &FACE_PLANES[face_idx];

                        let is_recessed_slab = (def.shape == BlockShape::SlabBottom
                            && dir == Direction::Up)
                            || (def.shape == BlockShape::SlabTop && dir == Direction::Down);
                        let is_recessed_fluid_top = is_fluid && dir == Direction::Up && n_occ;
                        let is_inset_prop_face = is_non_full_prop && !is_face_flush(extents, dir);

                        let plane = if is_inset_prop_face {
                            None
                        } else if is_recessed_slab || is_recessed_fluid_top {
                            Some(PlaneSample::sample(
                                snapshot,
                                registry,
                                [lx, ly, lz],
                                basis,
                                dir.face_mask(),
                                false,
                            ))
                        } else {
                            Some(PlaneSample::sample(
                                snapshot,
                                registry,
                                [nx, ny, nz],
                                basis,
                                dir.opposite().face_mask(),
                                n_occ,
                            ))
                        };

                        let inset_sky = if is_inset_prop_face {
                            light_to_u8(snapshot.get_sky_light(lx, ly, lz))
                        } else {
                            0
                        };
                        let inset_blk = if is_inset_prop_face {
                            light_to_u8(snapshot.get_block_light(lx, ly, lz))
                        } else {
                            0
                        };

                        let layer_mesh = out.layer_mut(layer);
                        let base_vertex =
                            u32::try_from(layer_mesh.vertices.len()).unwrap_or(u32::MAX);
                        layer_mesh.vertices.reserve(4);
                        let mut aos = [3u8; 4];

                        for (ci, spec) in basis.corners.iter().enumerate() {
                            let px = origin_x
                                + if spec.selector[0] == 0 {
                                    extents.min[0]
                                } else {
                                    extents.max[0]
                                };
                            let py = origin_y
                                + if spec.selector[1] == 0 {
                                    extents.min[1]
                                } else {
                                    extents.max[1]
                                };
                            let pz = origin_z
                                + if spec.selector[2] == 0 {
                                    extents.min[2]
                                } else {
                                    extents.max[2]
                                };

                            let (ao, sky_light, block_light) = match &plane {
                                Some(p) => p.corner_ao_and_light(spec),
                                None => (3u8, inset_sky, inset_blk),
                            };
                            aos[ci] = ao;

                            let uv = if builtin::is_redstone_wire(block_id)
                                && matches!(dir, Direction::Up | Direction::Down)
                            {
                                [px - origin_x, pz - origin_z]
                            } else if uv_crop {
                                crop_uv_for_box([px - origin_x, py - origin_y, pz - origin_z], dir)
                            } else if is_non_full_prop {
                                spec.uv
                            } else {
                                adjust_uv(spec.uv, extents, dir)
                            };

                            layer_mesh.vertices.push(Vertex {
                                position: [px, py, pz],
                                uv,
                                tile_id,
                                face_dir: face_dir_u8,
                                flags,
                                ao,
                                sky_light,
                                block_light,
                                _pad: 0,
                            });
                        }

                        if aos[0] + aos[2] < aos[1] + aos[3] {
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
                west_id = block_id;
                block_id = east_id;
            }
        }
    }

    let opaque = LayerStats::from_layer(&out.opaque);
    let cutout = LayerStats::from_layer(&out.cutout);
    let translucent = LayerStats::from_layer(&out.translucent);
    let fluid = LayerStats::from_layer(&out.fluid);

    let total_quads = opaque.quads + cutout.quads + translucent.quads + fluid.quads;
    let total_vertices = opaque.vertices + cutout.vertices + translucent.vertices + fluid.vertices;
    let total_indices = opaque.indices + cutout.indices + translucent.indices + fluid.indices;

    out.stats = MeshStats {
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
}
