//! Exact-count integration fixtures for `zc-meshing` (R3).
//!
//! All snapshots are built through documented `zc-world`, `zc-registry`, `zc-lighting`,
//! and `zc-terrain` APIs.

#![allow(clippy::cast_precision_loss)] // exact small-integer geometry in fixtures
#![allow(clippy::float_cmp)] // fixture positions are exact binary fractions by construction
#![allow(clippy::cast_possible_truncation)] // small section/direction indices in test fixtures
use zc_lighting::LightEngine;
use zc_meshing::{
    light_to_u8, smooth_light_u8, tiles, Mesher, TintChannel, Vertex, LANTERN_EXTENTS,
    TORCH_EXTENTS,
};
use zc_registry::{builtin, Registry, RenderLayer};
use zc_terrain::{TerrainConfig, TerrainGenerator};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, Direction, SectionPos, World, MIN_Y};

/// Fixed R2 terrain seed from `docs/guides/zc-terrain.md`.
const R2_SEED: u64 = 0x5A43_5232_2026_0001;

/// Helper: creates a single-chunk world at `(0, 0)` with uniform sky 15 and block 0.
fn uniform_sky_world(chunk: ChunkPos) -> World {
    let mut world = World::new();
    let mut col = ChunkColumn::new();
    for sy in 0..16 {
        col.section_mut(sy).unwrap().fill_sky_light(15).unwrap();
        col.section_mut(sy).unwrap().fill_block_light(0).unwrap();
    }
    world.insert_chunk(chunk, col);
    world
}

fn dir_normal_f32(dir_idx: u8) -> [f32; 3] {
    let n = Direction::ALL[usize::from(dir_idx)].normal();
    [n[0] as f32, n[1] as f32, n[2] as f32]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn bounding_box(verts: &[Vertex]) -> ([f32; 3], [f32; 3]) {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for v in verts {
        for i in 0..3 {
            min[i] = min[i].min(v.position[i]);
            max[i] = max[i].max(v.position[i]);
        }
    }
    (min, max)
}

#[test]
fn fixture_01_single_stone_cube_winding_and_lighting() {
    let reg = Registry::builtin();
    let mut world = uniform_sky_world(ChunkPos::new(0, 0));
    // Section y=4 covers world y=0..=15; place stone at local (4, 4, 4).
    world
        .set_block(BlockPos::new(4, 4, 4), builtin::STONE, &reg)
        .unwrap();

    let snap = world
        .build_section_snapshot(SectionPos::new(0, 4, 0))
        .unwrap();
    let mut mesher = Mesher::new();
    let mesh = mesher.mesh_section(&snap, &reg);

    assert_eq!(mesh.stats.opaque.quads, 6);
    assert_eq!(mesh.stats.opaque.vertices, 24);
    assert_eq!(mesh.stats.opaque.indices, 36);
    assert_eq!(mesh.stats.total_quads, 6);
    assert_eq!(mesh.stats.cutout.quads, 0);
    assert_eq!(mesh.stats.translucent.quads, 0);
    assert_eq!(mesh.stats.fluid.quads, 0);
    assert!(!mesh.stats.is_empty);

    for v in &mesh.opaque.vertices {
        assert_eq!(v.ao, 3);
        assert_eq!(v.sky_light, light_to_u8(15));
        assert_eq!(v.block_light, 0);
        assert_eq!(v.tile_id, tiles::STONE);
        assert_eq!(v.tint_channel(), TintChannel::None);
        assert!(!v.is_emissive());
        assert_eq!(v._pad, 0);
    }

    let (min, max) = bounding_box(&mesh.opaque.vertices);
    assert_eq!(min, [4.0, 4.0, 4.0]);
    assert_eq!(max, [5.0, 5.0, 5.0]);

    // Verify outward CCW winding on every single triangle.
    for tri in mesh.opaque.indices.as_chunks::<3>().0 {
        let v0 = mesh.opaque.vertices[tri[0] as usize];
        let v1 = mesh.opaque.vertices[tri[1] as usize];
        let v2 = mesh.opaque.vertices[tri[2] as usize];
        assert_eq!(v0.face_dir, v1.face_dir);
        assert_eq!(v0.face_dir, v2.face_dir);
        let geom_n = cross(sub(v1.position, v0.position), sub(v2.position, v0.position));
        let expected_n = dir_normal_f32(v0.face_dir);
        assert!(
            dot(geom_n, expected_n) > 0.0,
            "triangle winding inverted for face_dir={}",
            v0.face_dir
        );
    }
}

#[test]
fn fixture_02_two_adjacent_stone_cubes() {
    let reg = Registry::builtin();
    let mut world = uniform_sky_world(ChunkPos::new(0, 0));
    world
        .set_block(BlockPos::new(4, 4, 4), builtin::STONE, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(5, 4, 4), builtin::STONE, &reg)
        .unwrap();

    let snap = world
        .build_section_snapshot(SectionPos::new(0, 4, 0))
        .unwrap();
    let mut mesher = Mesher::new();
    let mesh = mesher.mesh_section(&snap, &reg);

    assert_eq!(mesh.stats.opaque.quads, 10);
    assert_eq!(mesh.stats.total_quads, 10);
    assert_eq!(mesh.stats.faces_culled, 2);
}

#[test]
fn fixture_03_solid_air_padded_solid_stone_padded_and_empty() {
    let reg = Registry::builtin();
    let mut mesher = Mesher::new();

    // 1. Empty section
    let empty_world = uniform_sky_world(ChunkPos::new(0, 0));
    let empty_snap = empty_world
        .build_section_snapshot(SectionPos::new(0, 4, 0))
        .unwrap();
    let empty_mesh = mesher.mesh_section(&empty_snap, &reg);
    assert_eq!(empty_mesh.stats.total_quads, 0);
    assert_eq!(empty_mesh.stats.non_air_blocks, 0);
    assert_eq!(empty_mesh.stats.faces_culled, 0);
    assert!(empty_mesh.stats.is_empty);

    // 2. Solid section with air padding (unloaded horizontal neighbors + air sections above/below)
    let mut solid_world = uniform_sky_world(ChunkPos::new(0, 0));
    for ly in 0..16 {
        for lz in 0..16 {
            for lx in 0..16 {
                solid_world
                    .set_block(BlockPos::new(lx, ly, lz), builtin::STONE, &reg)
                    .unwrap();
            }
        }
    }
    let solid_air_snap = solid_world
        .build_section_snapshot(SectionPos::new(0, 4, 0))
        .unwrap();
    let solid_air_mesh = mesher.mesh_section(&solid_air_snap, &reg);
    assert_eq!(solid_air_mesh.stats.opaque.quads, 6 * 256);
    assert_eq!(solid_air_mesh.stats.total_quads, 1536);
    assert_eq!(solid_air_mesh.stats.non_air_blocks, 4096);
    assert!(!solid_air_mesh.stats.is_empty);

    // 3. Solid section with stone padding on all 6 sides (3x3 chunks, sections y=3,4,5 filled)
    let mut padded_world = World::new();
    for cz in -1..=1 {
        for cx in -1..=1 {
            let mut col = ChunkColumn::new();
            for sy in 3..=5 {
                let sec = col.section_mut(sy).unwrap();
                for y in 0..16 {
                    for z in 0..16 {
                        for x in 0..16 {
                            sec.set_block(x, y, z, builtin::STONE);
                        }
                    }
                }
            }
            padded_world.insert_chunk(ChunkPos::new(cx, cz), col);
        }
    }
    let solid_stone_snap = padded_world
        .build_section_snapshot(SectionPos::new(0, 4, 0))
        .unwrap();
    let solid_stone_mesh = mesher.mesh_section(&solid_stone_snap, &reg);
    assert_eq!(solid_stone_mesh.stats.total_quads, 0);
    assert_eq!(solid_stone_mesh.stats.non_air_blocks, 4096);
    assert_eq!(solid_stone_mesh.stats.faces_culled, 4096 * 6);
    assert!(solid_stone_mesh.stats.is_empty);
}

#[test]
fn fixture_04_glass_culling_and_stone_interaction() {
    let reg = Registry::builtin();
    let mut mesher = Mesher::new();

    // Single glass cube -> 6 Cutout quads (Java clear glass is alpha-tested)
    let mut w1 = uniform_sky_world(ChunkPos::new(0, 0));
    w1.set_block(BlockPos::new(4, 4, 4), builtin::GLASS, &reg)
        .unwrap();
    let m1 = mesher.mesh_section(
        &w1.build_section_snapshot(SectionPos::new(0, 4, 0)).unwrap(),
        &reg,
    );
    assert_eq!(m1.stats.cutout.quads, 6);
    assert_eq!(m1.stats.total_quads, 6);

    // Two adjacent glass cubes -> 10 Cutout quads
    w1.set_block(BlockPos::new(5, 4, 4), builtin::GLASS, &reg)
        .unwrap();
    let m2 = mesher.mesh_section(
        &w1.build_section_snapshot(SectionPos::new(0, 4, 0)).unwrap(),
        &reg,
    );
    assert_eq!(m2.stats.cutout.quads, 10);
    assert_eq!(m2.stats.total_quads, 10);

    // Stone beside glass: stone emits all 6 Opaque faces (including toward glass);
    // glass emits 5 Cutout faces (culled toward stone).
    let mut w3 = uniform_sky_world(ChunkPos::new(0, 0));
    w3.set_block(BlockPos::new(4, 4, 4), builtin::STONE, &reg)
        .unwrap();
    w3.set_block(BlockPos::new(5, 4, 4), builtin::GLASS, &reg)
        .unwrap();
    let m3 = mesher.mesh_section(
        &w3.build_section_snapshot(SectionPos::new(0, 4, 0)).unwrap(),
        &reg,
    );
    assert_eq!(m3.stats.opaque.quads, 6);
    assert_eq!(m3.stats.cutout.quads, 5);
    assert_eq!(m3.stats.total_quads, 11);
}

#[test]
fn fixture_05_leaves_culling_2x2x2_and_against_stone() {
    let reg = Registry::builtin();
    let mut mesher = Mesher::new();

    // 2x2x2 leaves cube: 6 outer faces * 4 blocks per face = 24 Cutout quads (12 internal faces culled).
    let mut w1 = uniform_sky_world(ChunkPos::new(0, 0));
    for dy in 0..2 {
        for dz in 0..2 {
            for dx in 0..2 {
                w1.set_block(
                    BlockPos::new(4 + dx, 4 + dy, 4 + dz),
                    builtin::OAK_LEAVES,
                    &reg,
                )
                .unwrap();
            }
        }
    }
    let m1 = mesher.mesh_section(
        &w1.build_section_snapshot(SectionPos::new(0, 4, 0)).unwrap(),
        &reg,
    );
    assert_eq!(m1.stats.cutout.quads, 24);
    assert_eq!(m1.stats.total_quads, 24);
    assert!(m1
        .cutout
        .vertices
        .iter()
        .all(|v| v.tint_channel() == TintChannel::Foliage));

    // Single leaves beside stone: stone emits 6 Opaque quads; leaves emits 5 Cutout quads.
    let mut w2 = uniform_sky_world(ChunkPos::new(0, 0));
    w2.set_block(BlockPos::new(4, 4, 4), builtin::STONE, &reg)
        .unwrap();
    w2.set_block(BlockPos::new(5, 4, 4), builtin::OAK_LEAVES, &reg)
        .unwrap();
    let m2 = mesher.mesh_section(
        &w2.build_section_snapshot(SectionPos::new(0, 4, 0)).unwrap(),
        &reg,
    );
    assert_eq!(m2.stats.opaque.quads, 6);
    assert_eq!(m2.stats.cutout.quads, 5);
}

#[test]
fn fixture_06_water_pool_column_and_glass_interactions() {
    let reg = Registry::builtin();
    let mut mesher = Mesher::new();

    // 1. 3x1x3 water pool on a 3x1x3 stone floor with air above.
    let mut w1 = uniform_sky_world(ChunkPos::new(0, 0));
    for dz in 0..3 {
        for dx in 0..3 {
            w1.set_block(BlockPos::new(4 + dx, 1, 4 + dz), builtin::STONE, &reg)
                .unwrap();
            w1.set_block(BlockPos::new(4 + dx, 2, 4 + dz), builtin::WATER, &reg)
                .unwrap();
        }
    }
    let m1 = mesher.mesh_section(
        &w1.build_section_snapshot(SectionPos::new(0, 4, 0)).unwrap(),
        &reg,
    );
    // 9 top faces + 12 perimeter side faces + 0 bottom faces = 21 Fluid quads.
    assert_eq!(m1.stats.fluid.quads, 21);
    let top_verts: Vec<&Vertex> = m1
        .fluid
        .vertices
        .iter()
        .filter(|v| v.face_dir == Direction::Up.index() as u8)
        .collect();
    assert_eq!(top_verts.len(), 9 * 4);
    for v in &top_verts {
        assert_eq!(v.position[1], 2.0 + 14.0 / 16.0);
        assert_eq!(v.tint_channel(), TintChannel::Water);
    }
    // No bottom faces on stone floor.
    assert!(m1
        .fluid
        .vertices
        .iter()
        .all(|v| v.face_dir != Direction::Down.index() as u8));

    // 2. Water column two high (y=2 and y=3) on stone floor (y=1).
    let mut w2 = uniform_sky_world(ChunkPos::new(0, 0));
    w2.set_block(BlockPos::new(4, 1, 4), builtin::STONE, &reg)
        .unwrap();
    w2.set_block(BlockPos::new(4, 2, 4), builtin::WATER, &reg)
        .unwrap();
    w2.set_block(BlockPos::new(4, 3, 4), builtin::WATER, &reg)
        .unwrap();
    let m2 = mesher.mesh_section(
        &w2.build_section_snapshot(SectionPos::new(0, 4, 0)).unwrap(),
        &reg,
    );
    // Lower cell: 4 full-height sides (y=2..3), 0 top, 0 bottom.
    // Upper cell: 4 lowered sides (y=3..3.875) + 1 top (y=3.875), 0 bottom.
    assert_eq!(m2.stats.fluid.quads, 9);
    let (min2, max2) = bounding_box(&m2.fluid.vertices);
    assert_eq!(min2[1], 2.0);
    assert_eq!(max2[1], 3.0 + 14.0 / 16.0);
    // Verify lower cell's sides reach full height y=3.0 (not 2.875).
    let lower_side_max_y = m2
        .fluid
        .vertices
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|q| q[0].position[1] < 2.5 && q[0].face_dir >= 2)
        .map(|q| q.iter().map(|v| v.position[1]).fold(0.0_f32, f32::max))
        .fold(0.0_f32, f32::max);
    assert_eq!(lower_side_max_y, 3.0);

    // 3. Water beside glass and beside air: water emits side face toward both glass and air.
    let mut w3 = uniform_sky_world(ChunkPos::new(0, 0));
    w3.set_block(BlockPos::new(4, 4, 4), builtin::WATER, &reg)
        .unwrap();
    w3.set_block(BlockPos::new(5, 4, 4), builtin::GLASS, &reg)
        .unwrap();
    let m3 = mesher.mesh_section(
        &w3.build_section_snapshot(SectionPos::new(0, 4, 0)).unwrap(),
        &reg,
    );
    assert_eq!(m3.stats.fluid.quads, 6); // 4 sides (incl. toward glass & air) + top + bottom
    assert_eq!(m3.stats.cutout.quads, 6); // glass emits all 6 (incl. toward water)
}

#[test]
fn fixture_07_slabs_extents_uvs_and_culling() {
    let reg = Registry::builtin();
    let mut mesher = Mesher::new();

    // 1. Bottom slab on stone floor: slab emits 5 quads (top + 4 half sides);
    //    stone emits 5 quads (its top face is occluded by bottom slab's NEG_Y occlusion).
    let mut w1 = uniform_sky_world(ChunkPos::new(0, 0));
    w1.set_block(BlockPos::new(4, 1, 4), builtin::STONE, &reg)
        .unwrap();
    w1.set_block(BlockPos::new(4, 2, 4), builtin::OAK_SLAB_BOTTOM, &reg)
        .unwrap();
    let m1 = mesher.mesh_section(
        &w1.build_section_snapshot(SectionPos::new(0, 4, 0)).unwrap(),
        &reg,
    );
    assert_eq!(m1.stats.opaque.quads, 5 + 5);
    let slab_verts: Vec<&Vertex> = m1
        .opaque
        .vertices
        .iter()
        .filter(|v| v.tile_id == tiles::OAK_PLANKS)
        .collect();
    assert_eq!(slab_verts.len(), 5 * 4);
    for v in &slab_verts {
        assert!(v.position[1] >= 2.0 && v.position[1] <= 2.5);
        if v.face_dir >= 2 {
            assert!(v.uv[1] >= 0.5 && v.uv[1] <= 1.0);
        }
    }

    // 2. Top slab under stone ceiling: mirrored -> 5 slab quads + 5 stone quads = 10.
    let mut w2 = uniform_sky_world(ChunkPos::new(0, 0));
    w2.set_block(BlockPos::new(4, 3, 4), builtin::STONE, &reg)
        .unwrap();
    w2.set_block(BlockPos::new(4, 2, 4), builtin::OAK_SLAB_TOP, &reg)
        .unwrap();
    let m2 = mesher.mesh_section(
        &w2.build_section_snapshot(SectionPos::new(0, 4, 0)).unwrap(),
        &reg,
    );
    assert_eq!(m2.stats.opaque.quads, 5 + 5);
    let top_slab_verts: Vec<&Vertex> = m2
        .opaque
        .vertices
        .iter()
        .filter(|v| v.tile_id == tiles::OAK_PLANKS)
        .collect();
    assert_eq!(top_slab_verts.len(), 5 * 4);
    for v in &top_slab_verts {
        assert!(v.position[1] >= 2.5 && v.position[1] <= 3.0);
        if v.face_dir >= 2 {
            assert!(v.uv[1] >= 0.0 && v.uv[1] <= 0.5);
        }
    }

    // 3. Stacked SlabTop (y=2, solid 2.5..3.0) + SlabBottom (y=3, solid 3.0..3.5):
    //    flush seam at y=3.0 -> both internal horizontal faces culled -> 5 + 5 = 10 quads.
    let mut w3 = uniform_sky_world(ChunkPos::new(0, 0));
    w3.set_block(BlockPos::new(4, 2, 4), builtin::OAK_SLAB_TOP, &reg)
        .unwrap();
    w3.set_block(BlockPos::new(4, 3, 4), builtin::OAK_SLAB_BOTTOM, &reg)
        .unwrap();
    let m3 = mesher.mesh_section(
        &w3.build_section_snapshot(SectionPos::new(0, 4, 0)).unwrap(),
        &reg,
    );
    assert_eq!(m3.stats.opaque.quads, 10);

    // 4. Bottom slab beside stone at same level: slab side toward stone culled (5 quads),
    //    stone face toward slab NOT culled (6 quads) -> 11 total.
    let mut w4 = uniform_sky_world(ChunkPos::new(0, 0));
    w4.set_block(BlockPos::new(4, 2, 4), builtin::OAK_SLAB_BOTTOM, &reg)
        .unwrap();
    w4.set_block(BlockPos::new(5, 2, 4), builtin::STONE, &reg)
        .unwrap();
    let m4 = mesher.mesh_section(
        &w4.build_section_snapshot(SectionPos::new(0, 4, 0)).unwrap(),
        &reg,
    );
    assert_eq!(m4.stats.opaque.quads, 5 + 6);
}

#[test]
fn fixture_08_torch_and_lantern_extents_and_wall_culling() {
    let reg = Registry::builtin();
    let mut mesher = Mesher::new();

    // Torch in air -> 6 quads with exact TORCH_EXTENTS.
    let mut w1 = uniform_sky_world(ChunkPos::new(0, 0));
    w1.set_block(BlockPos::new(4, 4, 4), builtin::TORCH, &reg)
        .unwrap();
    let m1 = mesher.mesh_section(
        &w1.build_section_snapshot(SectionPos::new(0, 4, 0)).unwrap(),
        &reg,
    );
    assert_eq!(m1.stats.cutout.quads, 6);
    let (min_t, max_t) = bounding_box(&m1.cutout.vertices);
    assert_eq!(
        min_t,
        [
            4.0 + TORCH_EXTENTS.min[0],
            4.0 + TORCH_EXTENTS.min[1],
            4.0 + TORCH_EXTENTS.min[2]
        ]
    );
    assert_eq!(
        max_t,
        [
            4.0 + TORCH_EXTENTS.max[0],
            4.0 + TORCH_EXTENTS.max[1],
            4.0 + TORCH_EXTENTS.max[2]
        ]
    );
    assert!(m1.cutout.vertices.iter().all(|v| v.is_emissive()));

    // Torch on stone floor beside a stone wall:
    // Down face is flush (culled by stone floor); all 4 inset sides + top still emit -> 5 torch quads.
    w1.set_block(BlockPos::new(4, 3, 4), builtin::STONE, &reg)
        .unwrap();
    w1.set_block(BlockPos::new(5, 4, 4), builtin::STONE, &reg)
        .unwrap();
    let m1b = mesher.mesh_section(
        &w1.build_section_snapshot(SectionPos::new(0, 4, 0)).unwrap(),
        &reg,
    );
    let torch_quads = m1b
        .cutout
        .vertices
        .iter()
        .filter(|v| {
            matches!(
                v.tile_id,
                tiles::TORCH_TOP | tiles::TORCH_SIDE | tiles::TORCH_BOTTOM
            )
        })
        .count()
        / 4;
    assert_eq!(torch_quads, 5);

    // Lantern in air -> 6 quads with exact LANTERN_EXTENTS; under stone ceiling -> 5 quads.
    let mut w2 = uniform_sky_world(ChunkPos::new(0, 0));
    w2.set_block(BlockPos::new(4, 4, 4), builtin::LANTERN, &reg)
        .unwrap();
    let m2 = mesher.mesh_section(
        &w2.build_section_snapshot(SectionPos::new(0, 4, 0)).unwrap(),
        &reg,
    );
    assert_eq!(m2.stats.cutout.quads, 6);
    let (min_l, max_l) = bounding_box(&m2.cutout.vertices);
    assert_eq!(
        min_l,
        [
            4.0 + LANTERN_EXTENTS.min[0],
            4.0 + LANTERN_EXTENTS.min[1],
            4.0 + LANTERN_EXTENTS.min[2]
        ]
    );
    assert_eq!(
        max_l,
        [
            4.0 + LANTERN_EXTENTS.max[0],
            4.0 + LANTERN_EXTENTS.max[1],
            4.0 + LANTERN_EXTENTS.max[2]
        ]
    );

    w2.set_block(BlockPos::new(4, 5, 4), builtin::STONE, &reg)
        .unwrap();
    let m2b = mesher.mesh_section(
        &w2.build_section_snapshot(SectionPos::new(0, 4, 0)).unwrap(),
        &reg,
    );
    let lantern_quads = m2b
        .cutout
        .vertices
        .iter()
        .filter(|v| matches!(v.tile_id, tiles::LANTERN_CAP | tiles::LANTERN_SIDE))
        .count()
        / 4;
    assert_eq!(lantern_quads, 5);
}

#[test]
fn fixture_09_ao_l_corner_and_diagonal_flip() {
    let reg = Registry::builtin();
    let mut world = uniform_sky_world(ChunkPos::new(0, 0));
    // Floor block at (4, 1, 4), L-shaped walls at (3, 2, 4) (-X) and (4, 2, 5) (+Z).
    world
        .set_block(BlockPos::new(4, 1, 4), builtin::STONE, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(3, 2, 4), builtin::STONE, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(4, 2, 5), builtin::STONE, &reg)
        .unwrap();

    let snap = world
        .build_section_snapshot(SectionPos::new(0, 4, 0))
        .unwrap();
    let mut mesher = Mesher::new();
    let mesh = mesher.mesh_section(&snap, &reg);

    // Find the Up face of the floor block at y = 2.0, x in [4, 5], z in [4, 5].
    let mut found = None;
    for (qi, quad_verts) in mesh.opaque.vertices.as_chunks::<4>().0.iter().enumerate() {
        if quad_verts[0].face_dir == Direction::Up.index() as u8
            && quad_verts[0].position == [4.0, 2.0, 5.0]
        {
            found = Some((qi, quad_verts));
            break;
        }
    }
    let (qi, qv) = found.expect("floor Up face present");

    // c0 = (-X, +Z) -> both side1 (-X) and side2 (+Z) occlude -> ao = 0.
    // c1 = (+X, +Z) -> side2 (+Z) occludes -> ao = 2.
    // c2 = (+X, -Z) -> all open -> ao = 3.
    // c3 = (-X, -Z) -> side1 (-X) occludes -> ao = 2.
    assert_eq!([qv[0].ao, qv[1].ao, qv[2].ao, qv[3].ao], [0, 2, 3, 2]);

    // a0 + a2 = 3 < a1 + a3 = 4 -> diagonal flip MUST select diagonal 1-3: [b+1, b+2, b+3, b+1, b+3, b+0].
    let b = (qi * 4) as u32;
    let quad_indices = &mesh.opaque.indices[qi * 6..qi * 6 + 6];
    assert_eq!(quad_indices, &[b + 1, b + 2, b + 3, b + 1, b + 3, b]);
}

#[test]
fn fixture_10_smooth_light_gradient_and_no_emitter_leak() {
    let reg = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());

    // Stone floor at y=0 (x=0..16, z=0..16) and stone wall at z=3 (x=2..12, y=1..5).
    for z in 0..16 {
        for x in 0..16 {
            world
                .set_block(BlockPos::new(x, 0, z), builtin::STONE, &reg)
                .unwrap();
        }
    }
    for y in 1..=4 {
        for x in 2..=11 {
            world
                .set_block(BlockPos::new(x, y, 3), builtin::STONE, &reg)
                .unwrap();
        }
    }
    // Torch at (4, 1, 4) right in front of the z=3 wall (emission 14).
    world
        .set_block(BlockPos::new(4, 1, 4), builtin::TORCH, &reg)
        .unwrap();

    // Relight via zc-lighting dev-dependency.
    let mut lighting = LightEngine::new();
    lighting.relight_chunk(&mut world, &reg, ChunkPos::new(0, 0));

    // Verify snapshot block light in front of wall (z = 4, y = 1 and y = 2):
    // Torch at (4, 1, 4) -> light 14; Manhattan falloff along +X:
    // (4,1,4)=14, (5,1,4)=13, (6,1,4)=12, (7,1,4)=11, (8,1,4)=10, (9,1,4)=9
    // (4,2,4)=13, (5,2,4)=12, (6,2,4)=11, (7,2,4)=10, (8,2,4)=9,  (9,2,4)=8
    let snap = world
        .build_section_snapshot(SectionPos::new(0, 4, 0))
        .unwrap();
    assert_eq!(snap.get_block_light(4, 1, 4), 14);
    assert_eq!(snap.get_block_light(5, 1, 4), 13);
    assert_eq!(snap.get_block_light(6, 1, 4), 12);
    assert_eq!(snap.get_block_light(7, 1, 4), 11);

    let mut mesher = Mesher::new();
    let mesh = mesher.mesh_section(&snap, &reg);

    // Helper to look up a vertex on the South (+Z, z=4.0) wall face at exact position.
    let find_wall_vert = |px: f32, py: f32| -> Vertex {
        *mesh
            .opaque
            .vertices
            .iter()
            .find(|v| v.face_dir == Direction::South.index() as u8 && v.position == [px, py, 4.0])
            .expect("wall South vertex present")
    };

    // Hand-computed smooth block-light values along the wall at y = 2.0 (4 open air cells each):
    // V1 (x=5, y=2, z=4): cells (4,1,4)=14, (5,1,4)=13, (4,2,4)=13, (5,2,4)=12 -> sum=52, count=4 -> avg=13.0 -> 221
    // V2 (x=6, y=2, z=4): cells (5,1,4)=13, (6,1,4)=12, (5,2,4)=12, (6,2,4)=11 -> sum=48, count=4 -> avg=12.0 -> 204
    // V3 (x=7, y=2, z=4): cells (6,1,4)=12, (7,1,4)=11, (6,2,4)=11, (7,2,4)=10 -> sum=44, count=4 -> avg=11.0 -> 187
    // V4 (x=8, y=2, z=4): cells (7,1,4)=11, (8,1,4)=10, (7,2,4)=10, (8,2,4)=9  -> sum=40, count=4 -> avg=10.0 -> 170
    // Also floor-edge vertex V5 (x=5, y=1, z=4): y=0 is stone floor (occluding), so only 2 cells:
    // (4,1,4)=14, (5,1,4)=13 -> sum=27, count=2 -> avg=13.5 -> round(27*17/2) = 230.
    let v1 = find_wall_vert(5.0, 2.0);
    let v2 = find_wall_vert(6.0, 2.0);
    let v3 = find_wall_vert(7.0, 2.0);
    let v4 = find_wall_vert(8.0, 2.0);
    let v5 = find_wall_vert(5.0, 1.0);

    assert_eq!(v1.block_light, smooth_light_u8(52, 4)); // 221
    assert_eq!(v2.block_light, smooth_light_u8(48, 4)); // 204
    assert_eq!(v3.block_light, smooth_light_u8(44, 4)); // 187
    assert_eq!(v4.block_light, smooth_light_u8(40, 4)); // 170
    assert_eq!(v5.block_light, smooth_light_u8(27, 2)); // 230

    // Strictly decreasing with distance from torch.
    assert!(v1.block_light > v2.block_light);
    assert!(v2.block_light > v3.block_light);
    assert!(v3.block_light > v4.block_light);

    // Sky light unaffected (open sky = 15 -> 255).
    for v in [v1, v2, v3, v4, v5] {
        assert_eq!(v.sky_light, light_to_u8(15));
    }

    // Emitter non-leakage check: isolated glowstone (emission 15) in air ->
    // face neighbor F is distance 1 (14), side1/side2 are distance 2 (13, 13), corner is distance 3 (12).
    // Smooth average of {14, 13, 13, 12} = 52 / 4 = 13.0 -> 221; glowstone's own 15 never leaks.
    let mut w_glow = World::new();
    w_glow.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    w_glow
        .set_block(BlockPos::new(8, 8, 8), builtin::GLOWSTONE, &reg)
        .unwrap();
    lighting.relight_chunk(&mut w_glow, &reg, ChunkPos::new(0, 0));
    let glow_snap = w_glow
        .build_section_snapshot(SectionPos::new(0, 4, 0))
        .unwrap();
    let glow_mesh = mesher.mesh_section(&glow_snap, &reg);
    assert_eq!(glow_mesh.stats.opaque.quads, 6);
    for v in &glow_mesh.opaque.vertices {
        assert_eq!(v.block_light, smooth_light_u8(14 + 13 + 13 + 12, 4));
        assert!(v.is_emissive());
    }
}

#[test]
fn fixture_11_border_padding_and_negative_coordinates() {
    let reg = Registry::builtin();
    let mut mesher = Mesher::new();

    // Negative section (-1, 4, -1) covering x=-16..-1, y=0..15, z=-16..-1.
    // Fill left half lx in 0..8 (world x=-16..-9), full y=0..16, z=-16..-1 with stone.
    let mut world = World::new();
    let mut col_center = ChunkColumn::new();
    for sy in 0..16 {
        col_center
            .section_mut(sy)
            .unwrap()
            .fill_sky_light(15)
            .unwrap();
    }
    let sec4 = col_center.section_mut(4).unwrap();
    for y in 0..16 {
        for z in 0..16 {
            for x in 0..8 {
                sec4.set_block(x, y, z, builtin::STONE);
            }
        }
    }
    world.insert_chunk(ChunkPos::new(-1, -1), col_center);

    // Case A: Neighbor (-2, -1) filled with stone -> zero West faces on lx = 0 border plane.
    let mut col_west_stone = ChunkColumn::new();
    let sec_ws = col_west_stone.section_mut(4).unwrap();
    for y in 0..16 {
        for z in 0..16 {
            for x in 0..16 {
                sec_ws.set_block(x, y, z, builtin::STONE);
            }
        }
    }
    world.insert_chunk(ChunkPos::new(-2, -1), col_west_stone);
    let snap_stone = world
        .build_section_snapshot(SectionPos::new(-1, 4, -1))
        .unwrap();
    let mesh_stone = mesher.mesh_section(&snap_stone, &reg);
    let west_border_quads_stone = mesh_stone
        .opaque
        .vertices
        .iter()
        .filter(|v| v.face_dir == Direction::West.index() as u8 && v.position[0] == 0.0)
        .count()
        / 4;
    assert_eq!(west_border_quads_stone, 0);

    // Case B: Neighbor (-2, -1) is air with custom sky=10, block=6 -> all 256 West faces emitted
    // and sample light from padding.
    let mut col_west_air = ChunkColumn::new();
    col_west_air
        .section_mut(4)
        .unwrap()
        .fill_sky_light(10)
        .unwrap();
    col_west_air
        .section_mut(4)
        .unwrap()
        .fill_block_light(6)
        .unwrap();
    // Place one stone block in padding at (-17, 5, -10) -> local (-1, 5, 6) to cast AO onto border.
    col_west_air
        .set_block(15, 5, 6, builtin::STONE, &reg)
        .unwrap();
    world.insert_chunk(ChunkPos::new(-2, -1), col_west_air);

    let snap_air = world
        .build_section_snapshot(SectionPos::new(-1, 4, -1))
        .unwrap();
    let mesh_air = mesher.mesh_section(&snap_air, &reg);
    let west_border_verts: Vec<&Vertex> = mesh_air
        .opaque
        .vertices
        .iter()
        .filter(|v| v.face_dir == Direction::West.index() as u8 && v.position[0] == 0.0)
        .collect();
    // 256 border blocks minus 1 occluded by the padding stone block at (15, 5, 6) = 255 quads.
    assert_eq!(west_border_verts.len(), 255 * 4);
    // Verify at least one vertex sampled AO < 3 from the padding stone block.
    assert!(west_border_verts.iter().any(|v| v.ao < 3));
    // Verify interior border vertices away from edges sampled padding sky=10, block=6.
    let sample_v = west_border_verts
        .iter()
        .find(|v| v.position == [0.0, 10.0, 10.0])
        .expect("interior border vertex");
    assert_eq!(sample_v.sky_light, light_to_u8(10));
    assert_eq!(sample_v.block_light, light_to_u8(6));
}

#[test]
fn fixture_12_determinism_and_buffer_reuse() {
    let reg = Registry::builtin();

    // Large section: solid air-padded (1536 quads).
    let mut w_large = uniform_sky_world(ChunkPos::new(0, 0));
    for y in 0..16 {
        for z in 0..16 {
            for x in 0..16 {
                w_large
                    .set_block(BlockPos::new(x, y, z), builtin::STONE, &reg)
                    .unwrap();
            }
        }
    }
    let snap_large = w_large
        .build_section_snapshot(SectionPos::new(0, 4, 0))
        .unwrap();

    // Small section: single stone cube (6 quads).
    let mut w_small = uniform_sky_world(ChunkPos::new(0, 0));
    w_small
        .set_block(BlockPos::new(4, 4, 4), builtin::STONE, &reg)
        .unwrap();
    let snap_small = w_small
        .build_section_snapshot(SectionPos::new(0, 4, 0))
        .unwrap();

    let mut reused = Mesher::new();
    let m_large_1 = reused.mesh_section(&snap_large, &reg).clone();
    let m_large_2 = reused.mesh_section(&snap_large, &reg).clone();
    assert_eq!(m_large_1, m_large_2);
    assert_eq!(m_large_1.mesh_hash(), m_large_2.mesh_hash());

    // Reuse same Mesher for tiny section -> must not leak stale vertices or indices.
    let m_small_reused = reused.mesh_section(&snap_small, &reg).clone();
    let mut fresh = Mesher::new();
    let m_small_fresh = fresh.mesh_section(&snap_small, &reg).clone();

    assert_eq!(m_small_reused.stats.total_quads, 6);
    assert_eq!(m_small_reused, m_small_fresh);
    assert_eq!(m_small_reused.mesh_hash(), m_small_fresh.mesh_hash());
}

#[test]
fn fixture_13_terrain_5x5_integration_and_sanity_bounds() {
    let reg = Registry::builtin();
    let gen = TerrainGenerator::new(R2_SEED, TerrainConfig::default());
    let mut world = World::new();
    let mut chunks = Vec::with_capacity(25);
    for cz in -2..=2 {
        for cx in -2..=2 {
            chunks.push(ChunkPos::new(cx, cz));
        }
    }
    gen.generate_region(&mut world, &reg, &chunks);

    let mut lighting = LightEngine::new();
    lighting.relight_chunks(&mut world, &reg, &chunks);

    let mut mesher = Mesher::new();
    let mut total_opaque: u64 = 0;
    let mut total_cutout: u64 = 0;
    let mut total_translucent: u64 = 0;
    let mut total_fluid: u64 = 0;
    let mut total_quads: u64 = 0;
    let mut non_empty_sections: u64 = 0;
    let mut empty_upper_sections: u64 = 0;

    for &cpos in &chunks {
        for sy in 0..16_i32 {
            let snap = world.build_section_snapshot(cpos.section_pos(sy)).unwrap();
            let mesh = mesher.mesh_section(&snap, &reg);

            // Validate layer totals and vertex/index invariants.
            let layer_sum = mesh.stats.opaque.quads
                + mesh.stats.cutout.quads
                + mesh.stats.translucent.quads
                + mesh.stats.fluid.quads;
            assert_eq!(layer_sum, mesh.stats.total_quads);
            assert_eq!(mesh.stats.total_vertices, mesh.stats.total_quads * 4);
            assert_eq!(mesh.stats.total_indices, mesh.stats.total_quads * 6);

            for layer in [
                RenderLayer::Opaque,
                RenderLayer::Cutout,
                RenderLayer::Translucent,
                RenderLayer::Fluid,
            ] {
                let lm = mesh.layer(layer);
                let vlen = lm.vertices.len() as u32;
                for &idx in &lm.indices {
                    assert!(idx < vlen, "index out of bounds: {idx} >= {vlen}");
                }
                for v in &lm.vertices {
                    for coord in v.position {
                        assert!(coord.is_finite(), "non-finite position");
                        assert!(
                            (0.0..=16.0).contains(&coord),
                            "position out of section bounds: {coord}"
                        );
                    }
                    assert!(v.ao <= 3);
                    assert!(v.face_dir < 6);
                    assert_eq!(v._pad, 0);
                }
            }

            if mesh.is_empty() {
                if MIN_Y + sy * 16 > 110 {
                    empty_upper_sections += 1;
                }
            } else {
                non_empty_sections += 1;
            }

            total_opaque += u64::from(mesh.stats.opaque.quads);
            total_cutout += u64::from(mesh.stats.cutout.quads);
            total_translucent += u64::from(mesh.stats.translucent.quads);
            total_fluid += u64::from(mesh.stats.fluid.quads);
            total_quads += u64::from(mesh.stats.total_quads);
        }
    }

    assert_eq!(
        total_opaque + total_cutout + total_translucent + total_fluid,
        total_quads
    );
    assert!(
        empty_upper_sections > 100,
        "upper sky sections must be empty"
    );
    assert!(non_empty_sections > 0);
    let avg_quads = total_quads as f64 / non_empty_sections as f64;
    // Sanity bounds: non-empty terrain sections average between 100 and 5000 quads.
    assert!(
        (100.0..=5000.0).contains(&avg_quads),
        "unexpected avg quads per non-empty section: {avg_quads}"
    );
}

#[test]
fn contract_builtin_tiles_and_vertex_binary_layout() {
    use zc_meshing::{tile_for_face, tint_for_face, BUILTIN_TILE_COUNT};

    let reg = Registry::builtin();
    assert_eq!(reg.len(), builtin::BUILTIN_COUNT);

    // Every non-air builtin block maps to a valid non-missing tile on all 6 faces.
    for (id, _) in reg.iter() {
        if id.is_air() {
            continue;
        }
        for dir in Direction::ALL {
            let tid = tile_for_face(id, dir);
            assert!(
                tid > 0 && usize::from(tid) < BUILTIN_TILE_COUNT,
                "invalid tile_id {tid} for {id} {dir:?}"
            );
        }
    }

    // Spot-check multi-face blocks (grass, oak_log, torch, lantern).
    assert_eq!(
        tile_for_face(builtin::GRASS_BLOCK, Direction::Up),
        tiles::GRASS_TOP
    );
    assert_eq!(
        tile_for_face(builtin::GRASS_BLOCK, Direction::Down),
        tiles::DIRT
    );
    assert_eq!(
        tile_for_face(builtin::GRASS_BLOCK, Direction::East),
        tiles::GRASS_SIDE
    );
    assert_eq!(
        tint_for_face(builtin::GRASS_BLOCK, Direction::Up),
        TintChannel::Grass
    );
    assert_eq!(
        tint_for_face(builtin::GRASS_BLOCK, Direction::East),
        TintChannel::None
    );

    assert_eq!(
        tile_for_face(builtin::OAK_LOG, Direction::Up),
        tiles::OAK_LOG_END
    );
    assert_eq!(
        tile_for_face(builtin::OAK_LOG, Direction::North),
        tiles::OAK_LOG_SIDE
    );

    // Unknown custom block falls back cleanly to tiles::MISSING.
    assert_eq!(
        tile_for_face(zc_registry::BlockStateId::new(60000), Direction::Up),
        tiles::MISSING
    );

    // Verify Vertex::to_le_bytes exact 28-byte layout.
    let v = Vertex {
        position: [1.5, 2.25, 3.75],
        uv: [0.0, 0.5],
        tile_id: tiles::GLOWSTONE,
        face_dir: Direction::South.index() as u8,
        flags: zc_meshing::pack_flags(TintChannel::None, true),
        ao: 2,
        sky_light: 255,
        block_light: 221,
        _pad: 0,
    };
    let bytes = v.to_le_bytes();
    assert_eq!(bytes.len(), Vertex::STRIDE);
    assert_eq!(u16::from_le_bytes([bytes[20], bytes[21]]), tiles::GLOWSTONE);
    assert_eq!(bytes[22], 2);
    assert_eq!(bytes[23], zc_meshing::FLAG_EMISSIVE);
    assert_eq!(bytes[24], 2);
    assert_eq!(bytes[25], 255);
    assert_eq!(bytes[26], 221);
    assert_eq!(bytes[27], 0);
}

#[test]
fn regression_c1_flat_slab_floor_and_ceiling_ao_and_smooth_light() {
    let reg = Registry::builtin();
    let mut mesher = Mesher::new();

    // 3x3 flat floor of OAK_SLAB_BOTTOM at y=2 under open sky (sky=15).
    // Previously, coplanar SlabBottom neighbors occluded NEG_Y and caused ao=0 on every vertex.
    let mut w_floor = uniform_sky_world(ChunkPos::new(0, 0));
    for dz in 0..3 {
        for dx in 0..3 {
            w_floor
                .set_block(
                    BlockPos::new(4 + dx, 2, 4 + dz),
                    builtin::OAK_SLAB_BOTTOM,
                    &reg,
                )
                .unwrap();
        }
    }
    // Add a smooth block-light gradient across the 3x3 slab floor: (5,2,5)=12, neighbors=8.
    let sec = w_floor
        .get_chunk_mut(ChunkPos::new(0, 0))
        .unwrap()
        .section_mut(4)
        .unwrap();
    for dz in 0..3_usize {
        for dx in 0..3_usize {
            sec.set_block_light(4 + dx, 2, 4 + dz, 8).unwrap();
        }
    }
    sec.set_block_light(5, 2, 5, 12).unwrap();

    let snap_floor = w_floor
        .build_section_snapshot(SectionPos::new(0, 4, 0))
        .unwrap();
    let mesh_floor = mesher.mesh_section(&snap_floor, &reg);

    // Find center slab (5, 2, 5) Up face at y = 2.5.
    let center_up = mesh_floor
        .opaque
        .vertices
        .as_chunks::<4>()
        .0
        .iter()
        .find(|q| q[0].face_dir == Direction::Up.index() as u8 && q[0].position == [5.0, 2.5, 6.0])
        .expect("center bottom slab Up face");

    // All 4 corners must have ao == 3 (no self-AO on flat slab floor) and smooth averaged block light
    // of {12, 8, 8, 8} -> sum=36, count=4 -> avg=9.0 -> 9 * 17 = 153 (not flat 12*17 = 204).
    for v in center_up {
        assert_eq!(v.ao, 3, "flat SlabBottom floor must not self-occlude AO");
        assert_eq!(v.sky_light, light_to_u8(15));
        assert_eq!(v.block_light, smooth_light_u8(12 + 8 + 8 + 8, 4));
    }

    // Placing a STONE wall (or SlabTop) beside the center slab at (4, 2, 5) MUST cast AO onto its -X edge.
    w_floor
        .set_block(BlockPos::new(4, 2, 5), builtin::OAK_SLAB_TOP, &reg)
        .unwrap();
    let snap_overhang = w_floor
        .build_section_snapshot(SectionPos::new(0, 4, 0))
        .unwrap();
    let mesh_overhang = mesher.mesh_section(&snap_overhang, &reg);
    let center_up_overhang = mesh_overhang
        .opaque
        .vertices
        .as_chunks::<4>()
        .0
        .iter()
        .find(|q| q[0].face_dir == Direction::Up.index() as u8 && q[0].position == [5.0, 2.5, 6.0])
        .expect("center bottom slab Up face with overhang");
    // -X corners (c0, c3) are adjacent to SlabTop -> ao = 2; +X corners (c1, c2) remain ao = 3.
    assert_eq!(
        [
            center_up_overhang[0].ao,
            center_up_overhang[1].ao,
            center_up_overhang[2].ao,
            center_up_overhang[3].ao,
        ],
        [2, 3, 3, 2]
    );

    // Mirrored check: 3x3 flat ceiling of OAK_SLAB_TOP at y=4 -> center Down face has ao == 3.
    let mut w_ceil = uniform_sky_world(ChunkPos::new(0, 0));
    for dz in 0..3 {
        for dx in 0..3 {
            w_ceil
                .set_block(
                    BlockPos::new(4 + dx, 4, 4 + dz),
                    builtin::OAK_SLAB_TOP,
                    &reg,
                )
                .unwrap();
        }
    }
    let snap_ceil = w_ceil
        .build_section_snapshot(SectionPos::new(0, 4, 0))
        .unwrap();
    let mesh_ceil = mesher.mesh_section(&snap_ceil, &reg);
    let center_down = mesh_ceil
        .opaque
        .vertices
        .as_chunks::<4>()
        .0
        .iter()
        .find(|q| {
            q[0].face_dir == Direction::Down.index() as u8 && q[0].position == [5.0, 4.5, 5.0]
        })
        .expect("center top slab Down face");
    for v in center_down {
        assert_eq!(v.ao, 3, "flat SlabTop ceiling must not self-occlude AO");
    }
}

#[test]
fn regression_c2_empty_mesh_stats_default_clear_and_is_empty() {
    use zc_meshing::{MeshStats, SectionMesh};

    // Fresh defaults must report is_empty == true.
    assert!(MeshStats::default().is_empty);
    assert!(SectionMesh::default().is_empty());
    assert!(SectionMesh::default().stats.is_empty);
    assert!(SectionMesh::with_capacities([64, 16, 8, 8]).is_empty());
    assert!(Mesher::new().last_mesh().is_empty());

    // After meshing a non-empty section, clear() must reset pos and restore is_empty == true.
    let reg = Registry::builtin();
    let mut world = uniform_sky_world(ChunkPos::new(0, 0));
    world
        .set_block(BlockPos::new(4, 4, 4), builtin::STONE, &reg)
        .unwrap();
    let snap = world
        .build_section_snapshot(SectionPos::new(0, 4, 0))
        .unwrap();
    let mut mesher = Mesher::new();
    let mut mesh = mesher.mesh_section(&snap, &reg).clone();
    assert!(!mesh.is_empty());
    assert_eq!(mesh.pos, SectionPos::new(0, 4, 0));

    mesh.clear();
    assert!(mesh.is_empty());
    assert!(mesh.stats.is_empty);
    assert_eq!(mesh.pos, SectionPos::default());
    assert_eq!(mesh.total_vertex_bytes(), 0);
    assert_eq!(mesh.total_index_bytes(), 0);
}

#[test]
fn regression_c3_fluid_up_face_under_occluding_ceiling_not_pitch_black() {
    let reg = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());

    // Build a 3x3 stone roof at y=3 over a water pool at y=2, with a torch at (6, 2, 5).
    for dz in 0..3 {
        for dx in 0..3 {
            world
                .set_block(BlockPos::new(4 + dx, 1, 4 + dz), builtin::STONE, &reg)
                .unwrap();
            world
                .set_block(BlockPos::new(4 + dx, 3, 4 + dz), builtin::STONE, &reg)
                .unwrap();
        }
    }
    world
        .set_block(BlockPos::new(5, 2, 5), builtin::WATER, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(6, 2, 5), builtin::TORCH, &reg)
        .unwrap();

    let mut lighting = LightEngine::new();
    lighting.relight_chunk(&mut world, &reg, ChunkPos::new(0, 0));

    let snap = world
        .build_section_snapshot(SectionPos::new(0, 4, 0))
        .unwrap();
    // Water cell (5, 2, 5) receives block light 13 from adjacent torch (14 - 1).
    assert_eq!(snap.get_block_light(5, 2, 5), 13);

    let mut mesher = Mesher::new();
    let mesh = mesher.mesh_section(&snap, &reg);
    let water_top = mesh
        .fluid
        .vertices
        .as_chunks::<4>()
        .0
        .iter()
        .find(|q| q[0].face_dir == Direction::Up.index() as u8)
        .expect("recessed water Up face under stone ceiling");

    // Previously sampled inside the stone roof at y=3 -> ao=0, sky=0, block=0 (pitch black).
    // Now samples from the water's own plane at y=2 -> ao=3 and non-zero smooth block light.
    for v in water_top {
        assert_eq!(v.ao, 3);
        assert!(
            v.block_light >= light_to_u8(12),
            "water under stone roof should not be pitch black, got block_light={}",
            v.block_light
        );
    }
}

#[test]
fn regression_m2_custom_non_opaque_slab_does_not_cull_opaque_slab() {
    use zc_registry::{face_mask, BlockDef, BlockShape, ToolTag};

    let mut builder = Registry::builder();
    let base_reg = Registry::builtin();
    for (id, def) in base_reg.iter() {
        if id.is_air() {
            continue;
        }
        builder.register(*def).unwrap();
    }
    let glass_slab = builder
        .register(BlockDef {
            key: "zc:glass_slab_bottom",
            opacity: 0,
            emission: 0,
            face_occlusion: face_mask::NONE,
            render_layer: RenderLayer::Translucent,
            shape: BlockShape::SlabBottom,
            has_collision: true,
            hardness: 0.3,
            tool: ToolTag::None,
            props: zc_registry::BlockProps::DEFAULT,
        })
        .unwrap();
    let reg = builder.build();

    let mut world = uniform_sky_world(ChunkPos::new(0, 0));
    world
        .set_block(BlockPos::new(4, 4, 4), builtin::OAK_SLAB_BOTTOM, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(5, 4, 4), glass_slab, &reg)
        .unwrap();

    let snap = world
        .build_section_snapshot(SectionPos::new(0, 4, 0))
        .unwrap();
    let mut mesher = Mesher::new();
    let mesh = mesher.mesh_section(&snap, &reg);

    // Opaque oak slab must emit all 6 faces (its East face toward translucent glass slab is NOT culled).
    // Translucent glass slab emits 5 faces (its West face toward opaque oak slab IS culled).
    assert_eq!(mesh.stats.opaque.quads, 6);
    assert_eq!(mesh.stats.translucent.quads, 5);

    // Two adjacent identical translucent slabs cull their shared side face: 5 + 5 = 10 translucent quads.
    // (Custom translucent fixture; builtin clear glass is cutout.)
    let mut w2 = uniform_sky_world(ChunkPos::new(0, 0));
    w2.set_block(BlockPos::new(4, 4, 4), glass_slab, &reg)
        .unwrap();
    w2.set_block(BlockPos::new(5, 4, 4), glass_slab, &reg)
        .unwrap();
    let m2 = mesher.mesh_section(
        &w2.build_section_snapshot(SectionPos::new(0, 4, 0)).unwrap(),
        &reg,
    );
    assert_eq!(m2.stats.translucent.quads, 10);
}

#[test]
fn regression_m4_mesh_section_into_matches_mesh_section_and_reuses_buffers() {
    use zc_meshing::SectionMesh;

    let reg = Registry::builtin();
    let mut w_large = uniform_sky_world(ChunkPos::new(0, 0));
    for y in 0..8 {
        for z in 0..8 {
            for x in 0..8 {
                w_large
                    .set_block(BlockPos::new(x, y, z), builtin::STONE, &reg)
                    .unwrap();
            }
        }
    }
    let snap_large = w_large
        .build_section_snapshot(SectionPos::new(0, 4, 0))
        .unwrap();

    let mut w_small = uniform_sky_world(ChunkPos::new(0, 0));
    w_small
        .set_block(BlockPos::new(2, 2, 2), builtin::STONE, &reg)
        .unwrap();
    let snap_small = w_small
        .build_section_snapshot(SectionPos::new(0, 4, 0))
        .unwrap();

    let mut mesher = Mesher::new();
    let mut owned = SectionMesh::with_capacities([512, 0, 0, 0]);
    let cap_before = owned.opaque.vertices.capacity();

    mesher.mesh_section_into(&snap_large, &reg, &mut owned);
    let expected_large = mesher.mesh_section(&snap_large, &reg).clone();
    assert_eq!(owned, expected_large);
    assert_eq!(owned.mesh_hash(), expected_large.mesh_hash());
    assert!(owned.opaque.vertices.capacity() >= cap_before);

    // Reuse owned buffer for tiny section -> zero stale data, capacity retained.
    let peak_cap = owned.opaque.vertices.capacity();
    mesher.mesh_section_into(&snap_small, &reg, &mut owned);
    let expected_small = mesher.mesh_section(&snap_small, &reg).clone();
    assert_eq!(owned, expected_small);
    assert_eq!(owned.mesh_hash(), expected_small.mesh_hash());
    assert_eq!(owned.opaque.vertices.capacity(), peak_cap);

    owned.shrink_to_fit();
    assert!(owned.opaque.vertices.capacity() < peak_cap);
}

#[test]
fn edge_cases_unknown_id_fallback_non_full_lava_and_light_helpers() {
    use zc_meshing::{non_full_extents, FALLBACK_NON_FULL_EXTENTS};
    use zc_registry::{face_mask, BlockDef, BlockShape, BlockStateId, ToolTag};

    // Light helper edge cases.
    assert_eq!(smooth_light_u8(0, 0), 0);
    assert_eq!(smooth_light_u8(1000, 1), 255);
    assert_eq!(light_to_u8(0), 0);
    assert_eq!(light_to_u8(15), 255);
    assert_eq!(light_to_u8(20), 255);
    assert_eq!(
        non_full_extents(BlockStateId::new(60000)),
        FALLBACK_NON_FULL_EXTENTS
    );

    // Custom registered NonFull block uses FALLBACK_NON_FULL_EXTENTS and tiles::MISSING.
    let mut builder = Registry::builder();
    let base_reg = Registry::builtin();
    for (id, def) in base_reg.iter() {
        if id.is_air() {
            continue;
        }
        builder.register(*def).unwrap();
    }
    let custom_prop = builder
        .register(BlockDef {
            key: "zc:custom_prop",
            opacity: 0,
            emission: 0,
            face_occlusion: face_mask::NONE,
            render_layer: RenderLayer::Cutout,
            shape: BlockShape::NonFull,
            has_collision: false,
            hardness: 0.5,
            tool: ToolTag::None,
            props: zc_registry::BlockProps::DEFAULT,
        })
        .unwrap();
    let reg = builder.build();

    let mut world = uniform_sky_world(ChunkPos::new(0, 0));
    world
        .set_block(BlockPos::new(4, 4, 4), custom_prop, &reg)
        .unwrap();
    // Place lava beside water: both emit their shared face, lava is emissive + TintChannel::None.
    world
        .set_block(BlockPos::new(8, 4, 8), builtin::LAVA, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(9, 4, 8), builtin::WATER, &reg)
        .unwrap();
    // Inject an unregistered BlockStateId directly into a ChunkSection; mesher must skip cleanly.
    world
        .get_chunk_mut(ChunkPos::new(0, 0))
        .unwrap()
        .section_mut(4)
        .unwrap()
        .set_block(1, 1, 1, BlockStateId::new(50_000));

    let snap = world
        .build_section_snapshot(SectionPos::new(0, 4, 0))
        .unwrap();
    let mut mesher = Mesher::new();
    let mesh = mesher.mesh_section(&snap, &reg);

    assert_eq!(mesh.stats.cutout.quads, 6);
    assert!(mesh
        .cutout
        .vertices
        .iter()
        .all(|v| v.tile_id == tiles::MISSING));
    let (min_p, max_p) = bounding_box(&mesh.cutout.vertices);
    assert_eq!(
        min_p,
        [
            4.0 + FALLBACK_NON_FULL_EXTENTS.min[0],
            4.0 + FALLBACK_NON_FULL_EXTENTS.min[1],
            4.0 + FALLBACK_NON_FULL_EXTENTS.min[2],
        ]
    );
    assert_eq!(
        max_p,
        [
            4.0 + FALLBACK_NON_FULL_EXTENTS.max[0],
            4.0 + FALLBACK_NON_FULL_EXTENTS.max[1],
            4.0 + FALLBACK_NON_FULL_EXTENTS.max[2],
        ]
    );

    // Lava (6 quads) + Water (6 quads) = 12 Fluid quads (different fluids do not cull each other).
    assert_eq!(mesh.stats.fluid.quads, 12);
    let lava_verts: Vec<&Vertex> = mesh
        .fluid
        .vertices
        .iter()
        .filter(|v| v.tile_id == tiles::LAVA)
        .collect();
    assert_eq!(lava_verts.len(), 6 * 4);
    assert!(lava_verts
        .iter()
        .all(|v| v.is_emissive() && v.tint_channel() == TintChannel::None));
    assert_ne!(mesh.fluid.hash_bytes(), 0);
}

#[test]
fn fixture_flowing_fluid_levels_scale_height_and_step_faces() {
    let reg = Registry::builtin();
    let mut mesher = Mesher::new();
    let mut world = uniform_sky_world(ChunkPos::new(0, 0));
    for x in 4..=6 {
        world
            .set_block(BlockPos::new(x, 1, 4), builtin::STONE, &reg)
            .unwrap();
    }
    world
        .set_block(BlockPos::new(4, 2, 4), builtin::WATER, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(5, 2, 4), builtin::WATER_LEVEL_4, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(6, 2, 4), builtin::WATER_LEVEL_1, &reg)
        .unwrap();
    let mesh = mesher.mesh_section(
        &world
            .build_section_snapshot(SectionPos::new(0, 4, 0))
            .unwrap(),
        &reg,
    );
    let ys: Vec<f32> = mesh.fluid.vertices.iter().map(|v| v.position[1]).collect();
    // Source top 2 + 14/16, level 4 top 2 + 14/16 * 4/8, level 1 top 2 + 14/16 / 8.
    assert!(ys.contains(&(2.0 + 14.0 / 16.0)), "source height in {ys:?}");
    assert!(ys.contains(&(2.0 + 7.0 / 16.0)), "level-4 height in {ys:?}");
    assert!(
        ys.contains(&(2.0 + 1.75 / 16.0)),
        "level-1 height in {ys:?}"
    );
    // Every flowing vertex keeps the water tile and tint.
    assert!(mesh
        .fluid
        .vertices
        .iter()
        .all(|v| v.tile_id == tiles::WATER && v.tint_channel() == TintChannel::Water));
    // Step faces: taller cells emit toward shorter neighbours (east faces at
    // x=5 and x=6 planes), shorter cells cull toward taller ones (no west
    // face at x=5 from the level-4 cell, none at x=6 from level-1).
    let east_planes: Vec<f32> = mesh
        .fluid
        .vertices
        .iter()
        .filter(|v| v.face_dir == Direction::East.index() as u8)
        .map(|v| v.position[0])
        .collect();
    assert!(east_planes.contains(&5.0) && east_planes.contains(&6.0) && east_planes.contains(&7.0));
    let west_planes: Vec<f32> = mesh
        .fluid
        .vertices
        .iter()
        .filter(|v| v.face_dir == Direction::West.index() as u8)
        .map(|v| v.position[0])
        .collect();
    assert_eq!(west_planes.iter().filter(|&&x| x == 4.0).count(), 4);
    assert!(!west_planes.contains(&5.0) && !west_planes.contains(&6.0));
}
