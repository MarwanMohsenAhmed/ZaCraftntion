//! CPU-side unit and contract tests for `zc-render` (no GPU required).

#![forbid(unsafe_code)]

use glam::Vec3;
use zc_meshing::{
    pack_flags, tiles, LayerMesh, SectionMesh, TintChannel, Vertex, BUILTIN_TILE_COUNT,
};
use zc_render::{
    encode_ppm_p6, padded_bytes_per_row, sky_color_for_day_factor, vertex_buffer_layout, Camera,
    CameraInput, ProceduralAtlas, SectionAabb, SectionBookkeeping, ViewerArgs, VisiblePlan,
    ATLAS_HEIGHT, ATLAS_WIDTH, DEFAULT_HEIGHT, DEFAULT_RADIUS, DEFAULT_SEED, DEFAULT_WIDTH,
    MAX_PITCH_RAD, SHADER_SOURCE, VERTEX_ATTRIBUTES,
};
use zc_world::SectionPos;

fn sample_vertex(x: f32, y: f32, z: f32) -> Vertex {
    Vertex {
        position: [x, y, z],
        uv: [0.0, 1.0],
        tile_id: tiles::STONE,
        face_dir: 0,
        flags: pack_flags(TintChannel::None, false),
        ao: 3,
        sky_light: 255,
        block_light: 0,
        _pad: 0,
    }
}

fn make_quad_layer(quads: usize) -> LayerMesh {
    let mut layer = LayerMesh::with_quad_capacity(quads);
    for q in 0..quads {
        let base = (q * 4) as u32;
        for _ in 0..4 {
            layer.vertices.push(sample_vertex(0.0, 0.0, 0.0));
        }
        layer
            .indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    layer
}

// 1. Vertex layout constants/offsets/stride match the meshing guide byte-for-byte.
#[test]
fn test_01_vertex_layout_matches_meshing_contract() {
    let layout = vertex_buffer_layout();
    assert_eq!(layout.array_stride, 28);
    assert_eq!(Vertex::STRIDE, 28);
    assert_eq!(std::mem::size_of::<Vertex>(), 28);
    assert_eq!(std::mem::align_of::<Vertex>(), 4);
    assert_eq!(VERTEX_ATTRIBUTES.len(), 4);

    assert_eq!(VERTEX_ATTRIBUTES[0].offset, 0);
    assert_eq!(VERTEX_ATTRIBUTES[0].shader_location, 0);
    assert_eq!(VERTEX_ATTRIBUTES[0].format, wgpu::VertexFormat::Float32x3);

    assert_eq!(VERTEX_ATTRIBUTES[1].offset, 12);
    assert_eq!(VERTEX_ATTRIBUTES[1].shader_location, 1);
    assert_eq!(VERTEX_ATTRIBUTES[1].format, wgpu::VertexFormat::Float32x2);

    assert_eq!(VERTEX_ATTRIBUTES[2].offset, 20);
    assert_eq!(VERTEX_ATTRIBUTES[2].shader_location, 2);
    assert_eq!(VERTEX_ATTRIBUTES[2].format, wgpu::VertexFormat::Uint32);

    assert_eq!(VERTEX_ATTRIBUTES[3].offset, 24);
    assert_eq!(VERTEX_ATTRIBUTES[3].shader_location, 3);
    assert_eq!(VERTEX_ATTRIBUTES[3].format, wgpu::VertexFormat::Uint8x4);

    // Verify little-endian byte packing of packed_meta and lighting channels.
    let v = Vertex {
        position: [1.0, 2.0, 3.0],
        uv: [0.25, 0.75],
        tile_id: 25,
        face_dir: 4,
        flags: pack_flags(TintChannel::Grass, true),
        ao: 2,
        sky_light: 204,
        block_light: 170,
        _pad: 0,
    };
    let bytes = v.to_le_bytes();
    let packed_meta = u32::from_le_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    assert_eq!(packed_meta & 0xFFFF, 25);
    assert_eq!((packed_meta >> 16) & 0xFF, 4);
    assert_eq!((packed_meta >> 24) & 0xFF, u32::from(v.flags));
    assert_eq!(bytes[24], 2);
    assert_eq!(bytes[25], 204);
    assert_eq!(bytes[26], 170);
    assert_eq!(bytes[27], 0);
}

// 2. Camera: forward vector, pitch clamp, movement basis, finite projection, sane frustum.
#[test]
fn test_02_camera_movement_pitch_clamp_and_matrices() {
    let mut cam = Camera::new(Vec3::new(0.0, 80.0, 0.0), 0.0, 0.0);
    assert!((cam.forward() - Vec3::NEG_Z).length() < 1e-5);
    assert!((cam.right() - Vec3::X).length() < 1e-5);

    // Pitch clamp holds under extreme deltas.
    cam.rotate(0.0, 10.0);
    assert!((cam.pitch - MAX_PITCH_RAD).abs() < 1e-6);
    cam.rotate(0.0, -20.0);
    assert!((cam.pitch + MAX_PITCH_RAD).abs() < 1e-6);

    // Reset pitch and test forward/right/up movement.
    cam.pitch = 0.0;
    let start = cam.position;
    let input = CameraInput {
        forward: true,
        up: true,
        sprint: true,
        ..CameraInput::default()
    };
    cam.apply_input(&input, 1.0);
    assert!(cam.position.z < start.z);
    assert!(cam.position.y > start.y);

    // Projection and view-projection matrices are finite even with degenerate aspect.
    for aspect in [16.0 / 9.0, 1.0, 0.0, f32::NAN] {
        let proj = cam.projection_matrix(aspect);
        assert!(proj.is_finite());
        let vp = cam.view_projection(aspect);
        assert!(vp.is_finite());
    }
}

// 3. Frustum culling: in-front drawn, behind culled, edge sections handled conservatively.
#[test]
fn test_03_frustum_culling_front_back_and_edges() {
    // Camera at (8, 8, 8) looking straight toward -Z.
    let cam = Camera::new(Vec3::new(8.0, 8.0, 8.0), 0.0, 0.0);
    let frustum = cam.frustum(16.0 / 9.0);

    // Section directly in front (z in [-32, -16]).
    let in_front = SectionAabb::from_section_pos(SectionPos::new(0, 4, -2));
    assert!(frustum.intersects_aabb(in_front));

    // Section containing the camera itself must never be culled.
    let containing = SectionAabb::from_section_pos(SectionPos::new(0, 4, 0));
    assert!(frustum.intersects_aabb(containing));

    // Section well behind the camera (z in [+32, +48]).
    let behind = SectionAabb::from_section_pos(SectionPos::new(0, 4, 2));
    assert!(!frustum.intersects_aabb(behind));

    // Section far off to the right (x in [+160, +176], z in [-16, 0]).
    let far_right = SectionAabb::from_section_pos(SectionPos::new(10, 4, -1));
    assert!(!frustum.intersects_aabb(far_right));

    // Section straddling the near plane just in front of the camera is kept conservatively.
    let straddling = SectionAabb {
        min: Vec3::new(0.0, 0.0, 7.0),
        max: Vec3::new(16.0, 16.0, 23.0),
    };
    assert!(frustum.intersects_aabb(straddling));
}

// 4. Procedural atlas: dimensions, tile coverage, dominant colours & alpha holes.
#[test]
fn test_04_procedural_atlas_dimensions_and_tile_patterns() {
    let atlas = ProceduralAtlas::generate();
    assert_eq!(atlas.width, ATLAS_WIDTH);
    assert_eq!(atlas.height, ATLAS_HEIGHT);
    assert_eq!(atlas.tile_count, BUILTIN_TILE_COUNT);
    assert_eq!(
        atlas.pixels.len(),
        (ATLAS_WIDTH * ATLAS_HEIGHT * 4) as usize
    );

    // Leaves must have alpha=0 cutout holes AND opaque leaf pixels.
    let mut leaf_transparent = 0usize;
    let mut leaf_opaque = 0usize;
    for y in 0..16 {
        for x in 0..16 {
            let a = atlas.tile_pixel(tiles::OAK_LEAVES, x, y)[3];
            if a == 0 {
                leaf_transparent += 1;
            } else if a == 255 {
                leaf_opaque += 1;
            }
        }
    }
    assert!(leaf_transparent > 16, "leaves should have cutout holes");
    assert!(leaf_opaque > 100, "leaves should have solid leaf clusters");

    // Glass interior must be mostly transparent (alpha < 64).
    let mut glass_low_alpha = 0usize;
    for y in 1..15 {
        for x in 1..15 {
            if atlas.tile_pixel(tiles::GLASS, x, y)[3] < 64 {
                glass_low_alpha += 1;
            }
        }
    }
    assert!(
        glass_low_alpha > 150,
        "glass interior should be mostly transparent"
    );

    // Glowstone must be bright warm yellow-cream.
    let mut glow_luma_sum = 0u64;
    for y in 0..16 {
        for x in 0..16 {
            let p = atlas.tile_pixel(tiles::GLOWSTONE, x, y);
            glow_luma_sum += u64::from(p[0]) + u64::from(p[1]) + u64::from(p[2]);
        }
    }
    assert!(
        glow_luma_sum / (256 * 3) > 180,
        "glowstone should be bright"
    );

    // Grass side: top rows (y = 0..2) must be predominantly green (g > r && g > b),
    // bottom rows (y = 10..16) must be warm brown dirt (r > b).
    for x in 0..16 {
        let top = atlas.tile_pixel(tiles::GRASS_SIDE, x, 0);
        assert!(
            top[1] > top[0] && top[1] > top[2],
            "grass side top row should be green"
        );
        let bot = atlas.tile_pixel(tiles::GRASS_SIDE, x, 14);
        assert!(bot[0] > bot[2], "grass side bottom row should be dirt");
    }
}

// 5. Shader source contains documented bindings/attributes and validates cleanly in Naga.
#[test]
fn test_05_wgsl_shader_parses_and_validates_with_naga() {
    for expected in [
        "@group(0) @binding(0)",
        "@group(1) @binding(0)",
        "@group(1) @binding(1)",
        "@group(2) @binding(0)",
        "@location(0) position: vec3<f32>",
        "@location(1) uv: vec2<f32>",
        "@location(2) packed_meta: u32",
        "@location(3) lighting: vec4<u32>",
        "fn vs_main",
        "fn fs_opaque",
        "fn fs_cutout",
        "fn fs_translucent",
    ] {
        assert!(
            SHADER_SOURCE.contains(expected),
            "shader missing documented contract token: {expected}"
        );
    }

    let module = naga::front::wgsl::parse_str(SHADER_SOURCE)
        .expect("shader.wgsl must parse cleanly with naga");
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    );
    validator
        .validate(&module)
        .expect("shader.wgsl must pass full naga validation");
}

// 6. CLI argument parsing: defaults, seed/radius parsing, clamping, bad input rejection.
#[test]
fn test_06_cli_arg_parsing_and_clamping() {
    let def = ViewerArgs::parse(Vec::<&str>::new()).unwrap();
    assert_eq!(def.seed, DEFAULT_SEED);
    assert_eq!(def.radius, DEFAULT_RADIUS);
    assert_eq!(def.width, DEFAULT_WIDTH);
    assert_eq!(def.height, DEFAULT_HEIGHT);
    assert!(!def.show_help);

    let hex = ViewerArgs::parse(["--seed", "0x1234", "--radius", "99", "--width", "800"]).unwrap();
    assert_eq!(hex.seed, 0x1234);
    assert_eq!(hex.radius, 6); // clamped to 1..=6
    assert_eq!(hex.width, 800);

    let low = ViewerArgs::parse(["--radius", "0"]).unwrap();
    assert_eq!(low.radius, 1); // clamped to 1..=6

    let help = ViewerArgs::parse(["--help"]).unwrap();
    assert!(help.show_help);

    let bad = ViewerArgs::parse(["--seed", "not_a_number"]).unwrap_err();
    assert!(bad.to_string().contains("Usage:"));

    let unknown = ViewerArgs::parse(["--bogus"]).unwrap_err();
    assert!(unknown.to_string().contains("unknown argument"));
}

// 7. Section buffer bookkeeping (CPU side): upload, replace, remove, empty skip, culling/sorting.
#[test]
fn test_07_section_bookkeeping_and_visible_plan() {
    let mut bk = SectionBookkeeping::new();

    // Empty section creates no entry and zero bytes/draws.
    let empty = SectionMesh {
        pos: SectionPos::new(0, 4, 0),
        ..SectionMesh::default()
    };
    assert!(!bk.upsert(&empty));
    assert!(bk.is_empty());
    assert_eq!(bk.stats().total_bytes(), 0);

    // Upload a non-empty section with opaque + fluid quads.
    let s1 = SectionMesh {
        pos: SectionPos::new(0, 4, -2),
        opaque: make_quad_layer(10),
        fluid: make_quad_layer(4),
        ..SectionMesh::default()
    };
    assert!(bk.upsert(&s1));
    assert_eq!(bk.len(), 1);
    assert_eq!(bk.stats().opaque_quads, 10);
    assert_eq!(bk.stats().fluid_quads, 4);
    assert_eq!(bk.stats().total_vertices, 56);
    assert_eq!(bk.stats().vertex_bytes, 56 * 28);
    assert_eq!(bk.stats().index_bytes, 84 * 4);

    // Replace same section with smaller mesh: counts update cleanly without leaking old totals.
    let s1_smaller = SectionMesh {
        pos: SectionPos::new(0, 4, -2),
        opaque: make_quad_layer(3),
        fluid: make_quad_layer(2),
        ..SectionMesh::default()
    };
    assert!(bk.upsert(&s1_smaller));
    assert_eq!(bk.len(), 1);
    assert_eq!(bk.stats().opaque_quads, 3);
    assert_eq!(bk.stats().fluid_quads, 2);

    // Add a farther section in front and one behind camera.
    let s_far = SectionMesh {
        pos: SectionPos::new(0, 4, -4),
        opaque: make_quad_layer(2),
        translucent: make_quad_layer(1),
        ..SectionMesh::default()
    };
    let s_behind = SectionMesh {
        pos: SectionPos::new(0, 4, 3),
        opaque: make_quad_layer(5),
        ..SectionMesh::default()
    };
    bk.upsert(&s_far);
    bk.upsert(&s_behind);

    let cam = Camera::new(Vec3::new(8.0, 8.0, 8.0), 0.0, 0.0);
    let frustum = cam.frustum(16.0 / 9.0);
    let mut plan = VisiblePlan::default();
    bk.build_visible_plan(&frustum, cam.position, &mut plan);

    // Behind section is culled; two front sections are drawn.
    assert_eq!(plan.culled_sections, 1);
    assert_eq!(plan.culled_draw_calls, 1);
    assert_eq!(plan.front_to_back.len(), 2);
    // Front-to-back puts z=-2 before z=-4.
    assert_eq!(plan.front_to_back[0].0, SectionPos::new(0, 4, -2));
    assert_eq!(plan.front_to_back[1].0, SectionPos::new(0, 4, -4));
    // Back-to-front alpha puts z=-4 before z=-2.
    assert_eq!(plan.back_to_front_alpha.len(), 2);
    assert_eq!(plan.back_to_front_alpha[0].0, SectionPos::new(0, 4, -4));
    assert_eq!(plan.back_to_front_alpha[1].0, SectionPos::new(0, 4, -2));

    // Replacing a section with an empty mesh removes it cleanly.
    assert!(!bk.upsert(&SectionMesh {
        pos: SectionPos::new(0, 4, -2),
        ..SectionMesh::default()
    }));
    assert_eq!(bk.len(), 2);
    assert!(bk.remove(SectionPos::new(0, 4, -4)));
    assert!(bk.remove(SectionPos::new(0, 4, 3)));
    assert!(bk.is_empty());
    assert_eq!(bk.stats().total_bytes(), 0);
}

// 8. Screenshot PPM P6 encoder handles row padding and BGRA->RGB swizzle.
#[test]
fn test_08_ppm_p6_encoder_padding_and_bgra_swizzle() {
    let w = 3u32;
    let h = 2u32;
    let bpr = padded_bytes_per_row(w);
    assert_eq!(bpr, 256); // aligned to COPY_BYTES_PER_ROW_ALIGNMENT

    let mut buf = vec![0xAAu8; (bpr * h) as usize];
    // Row 0, pixel 0 in BGRA: B=10, G=20, R=30, A=255 -> RGB (30, 20, 10)
    buf[0..4].copy_from_slice(&[10, 20, 30, 255]);
    // Row 1, pixel 2 in BGRA: B=1, G=2, R=3, A=255 -> RGB (3, 2, 1)
    let r1p2 = (bpr as usize) + 8;
    buf[r1p2..r1p2 + 4].copy_from_slice(&[1, 2, 3, 255]);

    let ppm = encode_ppm_p6(w, h, &buf, bpr, true);
    let header = b"P6\n3 2\n255\n";
    assert!(ppm.starts_with(header));
    assert_eq!(ppm.len(), header.len() + (w * h * 3) as usize);
    let body = &ppm[header.len()..];
    assert_eq!(&body[0..3], &[30, 20, 10]);
    assert_eq!(&body[15..18], &[3, 2, 1]);

    // Sanity check day/night sky colour interpolation.
    let night = sky_color_for_day_factor(0.0);
    let day = sky_color_for_day_factor(1.0);
    assert!(day[2] > night[2] && day[0] > night[0]);
}
