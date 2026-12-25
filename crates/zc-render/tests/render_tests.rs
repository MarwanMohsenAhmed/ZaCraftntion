//! CPU-side unit, contract, and regression tests for `zc-render` (no GPU required).

#![forbid(unsafe_code)]
#![allow(clippy::cast_precision_loss)]

use glam::Vec3;
use zc_meshing::{
    pack_flags, tiles, LayerMesh, SectionMesh, TintChannel, Vertex, BUILTIN_TILE_COUNT,
};
use zc_render::{
    encode_ppm_p6, hash_seed_text, padded_bytes_per_row, parse_seed, sky_color_for_day_factor,
    try_encode_ppm_p6, vertex_buffer_layout, Camera, CameraInput, ProceduralAtlas, RendererConfig,
    SectionAabb, SectionBookkeeping, SeedController, ViewerArgs, VisiblePlan, ATLAS_COLS,
    ATLAS_HEIGHT, ATLAS_MIP_LEVELS, ATLAS_WIDTH, CELL_SIZE, DEFAULT_HEIGHT, DEFAULT_RADIUS,
    DEFAULT_SEED, DEFAULT_WIDTH, MAX_FLY_SPEED, MAX_PITCH_RAD, MAX_SEED_INPUT_CHARS, MIN_FLY_SPEED,
    SHADER_SOURCE, TILE_PAD, TILE_SIZE, VERTEX_ATTRIBUTES,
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
        let base = u32::try_from(q * 4).expect("small quad count fits in u32");
        for _ in 0..4 {
            layer.vertices.push(sample_vertex(0.0, 0.0, 0.0));
        }
        layer
            .indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    layer
}

fn srgb_u8_to_linear(v: u8) -> f32 {
    let c = f32::from(v) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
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

    let text = ViewerArgs::parse(["--seed", "alpine-lake"]).unwrap();
    assert_eq!(text.seed, hash_seed_text("alpine-lake"));

    let empty = ViewerArgs::parse(["--seed", ""]).unwrap_err();
    assert!(empty.to_string().contains("Usage:"));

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

// 9. Regression C1: CPU mip chain dimensions, determinism, and zero cross-tile border bleeding.
#[test]
fn test_09_atlas_mip_chain_padding_and_zero_bleed() {
    let atlas = ProceduralAtlas::generate();
    let atlas2 = ProceduralAtlas::generate();
    assert_eq!(atlas.mip_level_count(), ATLAS_MIP_LEVELS);
    assert_eq!(atlas.mip_levels().len(), ATLAS_MIP_LEVELS as usize);
    assert_eq!(atlas.mip_levels(), atlas2.mip_levels());
    assert_eq!(TILE_PAD, 8);
    assert_eq!(CELL_SIZE, 32);
    assert_eq!(ATLAS_WIDTH, 256);
    assert_eq!(ATLAS_HEIGHT, 256);

    for level in 0..ATLAS_MIP_LEVELS {
        let mip = &atlas.mip_levels()[level as usize];
        assert_eq!(mip.level, level);
        assert_eq!(mip.width, ATLAS_WIDTH >> level);
        assert_eq!(mip.height, ATLAS_HEIGHT >> level);
        assert_eq!(mip.pixels.len(), (mip.width * mip.height * 4) as usize);

        let tile_dim = TILE_SIZE >> level;
        let pad = TILE_PAD >> level;
        let cell_dim = CELL_SIZE >> level;
        assert!(pad >= 1, "every mip level must keep at least 1px pad");

        // Verify extruded border ring of every tile matches its own clamped edge texels.
        for tile_idx in 0..BUILTIN_TILE_COUNT {
            let tile_id = u16::try_from(tile_idx).unwrap();
            let col = u32::from(tile_id) % ATLAS_COLS;
            let row = u32::from(tile_id) / ATLAS_COLS;
            let base_x = col * cell_dim;
            let base_y = row * cell_dim;

            let top_left_inner = atlas.tile_mip_pixel(level, tile_id, 0, 0);
            let bot_right_inner = atlas.tile_mip_pixel(level, tile_id, tile_dim - 1, tile_dim - 1);

            let tl_pad_idx = ((base_y * mip.width + base_x) * 4) as usize;
            assert_eq!(
                &mip.pixels[tl_pad_idx..tl_pad_idx + 4],
                &top_left_inner,
                "level {level} tile {tile_id} top-left pad mismatch"
            );

            let br_x = base_x + cell_dim - 1;
            let br_y = base_y + cell_dim - 1;
            let br_pad_idx = ((br_y * mip.width + br_x) * 4) as usize;
            assert_eq!(
                &mip.pixels[br_pad_idx..br_pad_idx + 4],
                &bot_right_inner,
                "level {level} tile {tile_id} bottom-right pad mismatch"
            );
        }
    }
}

// 10. Regression C1: Cutout RGB dilation (no black halos) & alpha-coverage preservation.
#[test]
fn test_10_atlas_leaves_dilation_and_alpha_coverage_preservation() {
    let atlas = ProceduralAtlas::generate();

    // Every alpha==0 hole in OAK_LEAVES must have dilated non-black RGB to prevent dark halos.
    let mut holes = 0usize;
    let mut pass_mip0 = 0usize;
    for y in 0..16 {
        for x in 0..16 {
            let px = atlas.tile_mip_pixel(0, tiles::OAK_LEAVES, x, y);
            if px[3] == 0 {
                holes += 1;
                assert!(
                    px[0] > 100 && px[1] > 100 && px[2] > 100,
                    "leaf hole at ({x},{y}) should have dilated leaf RGB, got {px:?}"
                );
            }
            if px[3] >= 128 {
                pass_mip0 += 1;
            }
        }
    }
    assert!(holes > 16);
    let cov0 = pass_mip0 as f32 / 256.0;

    // Cutout coverage at mip 1 (8x8), mip 2 (4x4), mip 3 (2x2) stays close to mip 0.
    for level in 1..ATLAS_MIP_LEVELS {
        let dim = TILE_SIZE >> level;
        let total = (dim * dim) as f32;
        let mut passing = 0usize;
        for y in 0..dim {
            for x in 0..dim {
                if atlas.tile_mip_pixel(level, tiles::OAK_LEAVES, x, y)[3] >= 128 {
                    passing += 1;
                }
            }
        }
        let cov = passing as f32 / total;
        let max_quant_err = (1.0 / total) + 0.08;
        assert!(
            (cov - cov0).abs() <= max_quant_err,
            "OAK_LEAVES mip {level} coverage {cov:.3} drifted too far from mip0 {cov0:.3}"
        );
    }

    // Translucent GLASS preserves mean alpha across all mip levels.
    let mean_alpha = |level: u32| -> f32 {
        let dim = TILE_SIZE >> level;
        let mut sum = 0u32;
        for y in 0..dim {
            for x in 0..dim {
                sum += u32::from(atlas.tile_mip_pixel(level, tiles::GLASS, x, y)[3]);
            }
        }
        sum as f32 / (dim * dim) as f32
    };
    let glass_a0 = mean_alpha(0);
    for level in 1..ATLAS_MIP_LEVELS {
        let a = mean_alpha(level);
        assert!(
            (a - glass_a0).abs() < 2.0,
            "GLASS mip {level} mean alpha {a:.2} drifted from mip0 {glass_a0:.2}"
        );
    }
}

// 11. Regression C2: Linear grass tint matches GRASS_SIDE overhang; shader clamps light.
#[test]
fn test_11_linear_tint_matches_grass_side_and_shader_clamps_light() {
    let atlas = ProceduralAtlas::generate();

    // Average linear luminance of GRASS_TOP (grayscale).
    let mut top_lin = 0.0f32;
    for y in 0..16 {
        for x in 0..16 {
            top_lin += srgb_u8_to_linear(atlas.tile_pixel(tiles::GRASS_TOP, x, y)[1]);
        }
    }
    top_lin /= 256.0;

    // Shader linear Grass tint (0.195, 0.571, 0.073).
    let tinted_top = [top_lin * 0.195, top_lin * 0.571, top_lin * 0.073];

    // Average linear RGB of GRASS_SIDE top 2 grass rows.
    let mut side_lin = [0.0f32; 3];
    for y in 0..2 {
        for x in 0..16 {
            let p = atlas.tile_pixel(tiles::GRASS_SIDE, x, y);
            side_lin[0] += srgb_u8_to_linear(p[0]);
            side_lin[1] += srgb_u8_to_linear(p[1]);
            side_lin[2] += srgb_u8_to_linear(p[2]);
        }
    }
    for ch in &mut side_lin {
        *ch /= 32.0;
    }

    for i in 0..3 {
        assert!(
            (tinted_top[i] - side_lin[i]).abs() < 0.03,
            "channel {i} mismatch: GRASS_TOP*tint={:.3} vs GRASS_SIDE={:.3}",
            tinted_top[i],
            side_lin[i]
        );
    }

    assert!(SHADER_SOURCE.contains("min(max(sky_rgb, blk_rgb) + ambient, vec3<f32>(1.0))"));
    assert!(SHADER_SOURCE.contains("let pad = frame.fog_params.w;"));
}

// 12. Regression M2: CLI text seed FNV-1a determinism, exact numeric seeds, and --flag=val syntax.
#[test]
fn test_12_cli_text_seeds_fnv1a_and_equals_syntax() {
    // Exact decimal and hex seeds keep exact meaning.
    assert_eq!(parse_seed("0").unwrap(), 0);
    assert_eq!(parse_seed("42").unwrap(), 42);
    assert_eq!(parse_seed("18446744073709551615").unwrap(), u64::MAX);
    assert_eq!(parse_seed("0x0").unwrap(), 0);
    assert_eq!(parse_seed("0X5A43523220260001").unwrap(), DEFAULT_SEED);

    // Text seeds hash deterministically with FNV-1a 64-bit.
    let h1 = parse_seed("alpine-lake").unwrap();
    let h2 = parse_seed("alpine-lake").unwrap();
    let h3 = parse_seed("desert-mesa").unwrap();
    assert_eq!(h1, h2);
    assert_eq!(h1, hash_seed_text("alpine-lake"));
    assert_ne!(h1, h3);

    // Empty seed rejected.
    assert!(parse_seed("").is_err());

    // Inline `--flag=value` syntax works for all options.
    let parsed = ViewerArgs::parse([
        "--seed=my-world",
        "--radius=4",
        "--width=1600",
        "--height=900",
    ])
    .unwrap();
    assert_eq!(parsed.seed, hash_seed_text("my-world"));
    assert_eq!(parsed.radius, 4);
    assert_eq!(parsed.width, 1600);
    assert_eq!(parsed.height, 900);

    // Out-of-range width/height rejected cleanly.
    assert!(ViewerArgs::parse(["--width=100"]).is_err());
    assert!(ViewerArgs::parse(["--height=9999"]).is_err());
    assert!(ViewerArgs::parse(["--seed"]).is_err());

    // USAGE documents both CLI text seeds and in-window seed keys.
    assert!(ViewerArgs::USAGE.contains("FNV-1a"));
    assert!(ViewerArgs::USAGE.contains("Shift+R"));
    assert!(ViewerArgs::USAGE.contains("Backspace"));
}

// 13. Regression M2: SeedController state machine (next, random, history, typed seed entry).
#[test]
fn test_13_seed_controller_history_random_and_typed_entry() {
    let mut ctrl = SeedController::new(100);
    assert_eq!(ctrl.current(), 100);
    assert_eq!(ctrl.history_len(), 0);
    assert_eq!(ctrl.previous_seed(), None);

    // R -> next seed (+1)
    assert_eq!(ctrl.next_seed(), 101);
    assert_eq!(ctrl.history_len(), 1);

    // Shift+R -> random seed (deterministic under fixed entropy, distinct from current)
    let r1 = ctrl.random_seed_from_entropy(0xDEAD_BEEF);
    assert_ne!(r1, 101);
    assert_eq!(ctrl.history_len(), 2);
    let r2 = ctrl.random_seed_from_entropy(0xDEAD_BEEF);
    assert_ne!(r2, r1);
    assert_eq!(ctrl.history_len(), 3);

    // Backspace/B -> unwinds history back to initial seed
    assert_eq!(ctrl.previous_seed(), Some(r1));
    assert_eq!(ctrl.previous_seed(), Some(101));
    assert_eq!(ctrl.previous_seed(), Some(100));
    assert_eq!(ctrl.previous_seed(), None);

    // Interactive typed seed entry (`G`)
    ctrl.begin_edit();
    assert!(ctrl.is_editing());
    assert!(!ctrl.push_edit_char('\n')); // control chars rejected
    for ch in "forest-1".chars() {
        assert!(ctrl.push_edit_char(ch));
    }
    assert!(ctrl.pop_edit_char());
    assert_eq!(ctrl.edit_buffer(), "forest-");
    assert!(ctrl.push_edit_char('2'));
    let (applied, raw) = ctrl.submit_edit().unwrap().unwrap();
    assert!(!ctrl.is_editing());
    assert_eq!(raw, "forest-2");
    assert_eq!(applied, hash_seed_text("forest-2"));
    assert_eq!(ctrl.current(), applied);
    assert_eq!(ctrl.history_len(), 1);

    // Cancel edit (`Esc`) does not change seed
    ctrl.begin_edit();
    assert!(ctrl.push_edit_char('9'));
    ctrl.cancel_edit();
    assert!(!ctrl.is_editing());
    assert_eq!(ctrl.current(), applied);

    // Empty submit cancels cleanly without error
    ctrl.begin_edit();
    assert_eq!(ctrl.submit_edit().unwrap(), None);
    assert!(!ctrl.is_editing());

    // Max length cap enforced
    ctrl.begin_edit();
    for _ in 0..MAX_SEED_INPUT_CHARS {
        assert!(ctrl.push_edit_char('a'));
    }
    assert!(!ctrl.push_edit_char('b'));
    ctrl.cancel_edit();
}

// 14. Regression M5: Camera NaN/Inf/degenerate resilience and speed clamping.
#[test]
fn test_14_camera_nan_inf_resilience_and_speed_clamping() {
    let mut cam = Camera::new(Vec3::NAN, f32::NAN, f32::INFINITY);
    assert!(cam.position.is_finite());
    assert!(cam.yaw.is_finite());
    assert!(cam.pitch.is_finite());

    let prev_yaw = cam.yaw;
    let prev_pitch = cam.pitch;
    cam.rotate(f32::NAN, f32::NEG_INFINITY);
    assert_eq!(cam.yaw, prev_yaw);
    assert_eq!(cam.pitch, prev_pitch);

    let prev_speed = cam.speed;
    cam.adjust_speed(f32::NAN);
    assert_eq!(cam.speed, prev_speed);
    cam.adjust_speed(1000.0);
    assert!((cam.speed - MAX_FLY_SPEED).abs() < 1e-5);
    cam.adjust_speed(-1000.0);
    assert!((cam.speed - MIN_FLY_SPEED).abs() < 1e-5);

    let prev_pos = cam.position;
    let input = CameraInput {
        forward: true,
        ..CameraInput::default()
    };
    cam.apply_input(&input, -1.0);
    cam.apply_input(&input, f32::NAN);
    assert_eq!(cam.position, prev_pos);

    cam.fov_y = f32::NAN;
    cam.near = -5.0;
    cam.far = 0.0;
    assert!(cam.projection_matrix(16.0 / 9.0).is_finite());
}

// 15. Regression C3: Screenshot bounds-checked encoder (RGBA path, short buffer, overflow).
#[test]
fn test_15_screenshot_try_encode_bounds_and_rgba_path() {
    let w = 2u32;
    let h = 1u32;
    let bpr = padded_bytes_per_row(w);
    let mut buf = vec![0u8; bpr as usize];
    buf[0..8].copy_from_slice(&[11, 22, 33, 255, 44, 55, 66, 255]);

    // Non-BGRA (RGBA) path preserves RGB order.
    let ppm = try_encode_ppm_p6(w, h, &buf, bpr, false).unwrap();
    let header = b"P6\n2 1\n255\n";
    assert_eq!(&ppm[header.len()..], &[11, 22, 33, 44, 55, 66]);

    // Stride smaller than width * 4 returns Err instead of panicking.
    assert!(try_encode_ppm_p6(w, h, &buf, 4, false).is_err());

    // Short buffer returns Err instead of panicking.
    assert!(try_encode_ppm_p6(w, 2, &buf, bpr, false).is_err());

    // Extreme width does not overflow padded_bytes_per_row.
    let _ = padded_bytes_per_row(u32::MAX);
}

// 16. Regression Minor: SectionBookkeeping clear/tie-breaking, RendererConfig & sky clamping.
#[test]
fn test_16_section_bookkeeping_clear_tie_breaking_and_config_bounds() {
    let mut bk = SectionBookkeeping::new();
    let left = SectionMesh {
        pos: SectionPos::new(-1, 4, -2),
        opaque: make_quad_layer(2),
        ..SectionMesh::default()
    };
    let right = SectionMesh {
        pos: SectionPos::new(1, 4, -2),
        opaque: make_quad_layer(2),
        ..SectionMesh::default()
    };
    bk.upsert(&right);
    bk.upsert(&left);

    let meta = bk.get(SectionPos::new(-1, 4, -2)).unwrap();
    assert_eq!(meta.draw_call_count(), 1);
    assert_eq!(meta.triangle_count(), 4);

    // Camera centered at x=8 -> sections x=-1 (center -8) and x=1 (center +24) are equidistant (16).
    let cam = Camera::new(Vec3::new(8.0, 8.0, 8.0), 0.0, 0.0);
    let frustum = cam.frustum(16.0 / 9.0);
    let mut plan = VisiblePlan::default();
    bk.build_visible_plan(&frustum, cam.position, &mut plan);
    assert_eq!(plan.front_to_back.len(), 2);
    // Tie-break puts SectionPos(-1, 4, -2) before SectionPos(1, 4, -2) deterministically.
    assert_eq!(plan.front_to_back[0].0, SectionPos::new(-1, 4, -2));
    assert_eq!(plan.front_to_back[1].0, SectionPos::new(1, 4, -2));

    bk.clear();
    assert!(bk.is_empty());
    assert_eq!(bk.stats().total_bytes(), 0);

    // RendererConfig::for_chunk_radius(0) clamps to radius 1.
    let cfg0 = RendererConfig::for_chunk_radius(0);
    let cfg1 = RendererConfig::for_chunk_radius(1);
    assert_eq!(cfg0, cfg1);
    assert!(cfg0.fog_end > cfg0.fog_start);

    // sky_color_for_day_factor clamps out-of-range and NaN inputs safely.
    assert_eq!(
        sky_color_for_day_factor(-5.0),
        sky_color_for_day_factor(0.0)
    );
    assert_eq!(sky_color_for_day_factor(5.0), sky_color_for_day_factor(1.0));
    assert_eq!(
        sky_color_for_day_factor(f32::NAN),
        sky_color_for_day_factor(1.0)
    );
}

// --- R4b Resource-Pack Loader Tests ---

struct TempPackDir {
    path: std::path::PathBuf,
}

impl TempPackDir {
    fn new(label: &str) -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let path = std::env::temp_dir().join(format!("zc_render_r4b_{label}_{pid}_{id}"));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("create temp pack dir");
        Self { path }
    }

    fn write_file(&self, rel: &str, bytes: &[u8]) {
        let full = self.path.join(rel);
        if let Some(parent) = full.parent() {
            std::fs::create_dir_all(parent).expect("create parent dirs");
        }
        std::fs::write(&full, bytes).expect("write test file");
    }

    fn write_rgba_png(&self, rel: &str, width: u32, height: u32, rgba: &[u8]) {
        let mut out = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut out, width, height);
            encoder.set_color(png::ColorType::Rgba);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().expect("write PNG header");
            writer.write_image_data(rgba).expect("write PNG data");
        }
        self.write_file(rel, &out);
    }
}

impl Drop for TempPackDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

// 17. Manifest parsing: valid pack.toml, comments, optional fields, and typed error paths.
#[test]
fn test_17_resource_pack_manifest_parse_and_errors() {
    use zc_render::{
        tile_id_by_name, tile_name, ResourcePackError, ResourcePackManifest, TILE_NAMES,
    };

    assert_eq!(TILE_NAMES.len(), BUILTIN_TILE_COUNT);
    for idx in 0..BUILTIN_TILE_COUNT {
        let id = u16::try_from(idx).expect("small index");
        let name = tile_name(id).expect("every builtin tile has a name");
        assert_eq!(tile_id_by_name(name), Some(id));
    }

    let valid = r#"
        # Comment line
        [pack]
        name = "Test Pack" # inline comment
        license = "CC0-1.0"
        author = "Alice"
        source = "https://example.org/pack"

        [tiles]
        stone = "tiles/stone.png"
        oak_leaves = "tiles/leaves.png"
    "#;
    let parsed = ResourcePackManifest::parse(valid).expect("valid manifest parses");
    assert_eq!(parsed.name, "Test Pack");
    assert_eq!(parsed.license, "CC0-1.0");
    assert_eq!(parsed.author.as_deref(), Some("Alice"));
    assert_eq!(parsed.source.as_deref(), Some("https://example.org/pack"));
    assert_eq!(parsed.tiles.len(), 2);
    assert_eq!(
        parsed.tiles.get(&tiles::STONE).map(String::as_str),
        Some("tiles/stone.png")
    );

    // Missing required fields.
    assert!(matches!(
        ResourcePackManifest::parse("[pack]\nlicense = \"CC0-1.0\"\n"),
        Err(ResourcePackError::MissingManifestField("name"))
    ));
    assert!(matches!(
        ResourcePackManifest::parse("[pack]\nname = \"NoLic\"\n"),
        Err(ResourcePackError::MissingManifestField("license"))
    ));

    // Unknown tile name.
    assert!(matches!(
        ResourcePackManifest::parse(
            "[pack]\nname = \"A\"\nlicense = \"CC0\"\n[tiles]\nnot_a_tile = \"a.png\"\n"
        ),
        Err(ResourcePackError::UnknownTileName { .. })
    ));

    // Duplicate tile entry.
    assert!(matches!(
        ResourcePackManifest::parse(
            "[pack]\nname = \"A\"\nlicense = \"CC0\"\n[tiles]\nstone = \"a.png\"\nstone = \"b.png\"\n"
        ),
        Err(ResourcePackError::DuplicateTile { .. })
    ));

    // Path traversal / absolute path / backslash rejected.
    for bad_path in ["../outside.png", "/etc/passwd", "tiles\\\\stone.png", ""] {
        let src =
            format!("[pack]\nname = \"A\"\nlicense = \"CC0\"\n[tiles]\nstone = \"{bad_path}\"\n");
        let res = ResourcePackManifest::parse(&src);
        assert!(
            matches!(res, Err(ResourcePackError::InvalidTilePath { .. })),
            "expected InvalidTilePath for '{bad_path}', got {res:?}"
        );
    }
}

// 18. Per-tile procedural fallback & native 16x16 exact RGBA loading.
#[test]
fn test_18_resource_pack_fallback_and_native_16x16_exactness() {
    use zc_render::load_resource_pack;

    let dir = TempPackDir::new("fallback");
    dir.write_file(
        "pack.toml",
        b"[pack]\nname = \"Single Tile\"\nlicense = \"CC0-1.0\"\n[tiles]\nstone = \"tiles/stone.png\"\n",
    );

    let mut stone_rgba = Vec::with_capacity(16 * 16 * 4);
    for y in 0..16u8 {
        for x in 0..16u8 {
            stone_rgba.extend_from_slice(&[x * 16, y * 16, 42, 255]);
        }
    }
    dir.write_rgba_png("tiles/stone.png", 16, 16, &stone_rgba);

    let (atlas, summary) = load_resource_pack(&dir.path).expect("pack loads");
    assert_eq!(summary.name, "Single Tile");
    assert_eq!(summary.license, "CC0-1.0");
    assert_eq!(summary.replaced_count, 1);
    assert_eq!(summary.fallback_count, BUILTIN_TILE_COUNT - 1);
    assert!(summary.is_tile_replaced(tiles::STONE));
    assert!(!summary.is_tile_replaced(tiles::DIRT));

    // Replaced stone tile matches byte-for-byte.
    for y in 0..16u32 {
        for x in 0..16u32 {
            let expected = [
                u8::try_from(x * 16).unwrap(),
                u8::try_from(y * 16).unwrap(),
                42,
                255,
            ];
            assert_eq!(atlas.tile_pixel(tiles::STONE, x, y), expected);
        }
    }

    // All other 27 tiles match ProceduralAtlas::generate() bit-for-bit across all mips.
    let baseline = ProceduralAtlas::generate();
    for tile_idx in 0..BUILTIN_TILE_COUNT {
        let tile_id = u16::try_from(tile_idx).unwrap();
        if tile_id == tiles::STONE {
            continue;
        }
        for level in 0..ATLAS_MIP_LEVELS {
            let dim = TILE_SIZE >> level;
            for y in 0..dim {
                for x in 0..dim {
                    assert_eq!(
                        atlas.tile_mip_pixel(level, tile_id, x, y),
                        baseline.tile_mip_pixel(level, tile_id, x, y),
                        "fallback mismatch on tile {tile_id} mip {level} ({x},{y})"
                    );
                }
            }
        }
    }
}

// 19. Bad PNG & unsupported tile size errors.
#[test]
fn test_19_resource_pack_bad_png_and_wrong_size_errors() {
    use zc_render::{load_resource_pack, ResourcePackError};

    // Corrupt PNG bytes.
    let bad_png_dir = TempPackDir::new("bad_png");
    bad_png_dir.write_file(
        "pack.toml",
        b"[pack]\nname = \"BadPng\"\nlicense = \"CC0-1.0\"\n[tiles]\nstone = \"corrupt.png\"\n",
    );
    bad_png_dir.write_file("corrupt.png", b"not a valid png header at all");
    let err = load_resource_pack(&bad_png_dir.path).unwrap_err();
    assert!(
        matches!(err, ResourcePackError::PngDecode { .. }),
        "expected PngDecode, got {err:?}"
    );

    // Unsupported sizes: 1x1 (too small), 16x32 (non-square), 24x24 (non-PoT), 512x512 (too large).
    for (w, h) in [(1u32, 1u32), (16, 32), (24, 24), (512, 512)] {
        let sz_dir = TempPackDir::new(&format!("size_{w}x{h}"));
        sz_dir.write_file(
            "pack.toml",
            b"[pack]\nname = \"BadSize\"\nlicense = \"CC0-1.0\"\n[tiles]\nstone = \"tile.png\"\n",
        );
        let rgba = vec![128u8; (w * h * 4) as usize];
        sz_dir.write_rgba_png("tile.png", w, h, &rgba);
        let res = load_resource_pack(&sz_dir.path);
        assert!(
            matches!(
                res,
                Err(ResourcePackError::UnsupportedTileSize {
                    width,
                    height,
                    ..
                }) if width == w && height == h
            ),
            "expected UnsupportedTileSize({w}x{h}), got {res:?}"
        );
    }
}

// 20. Power-of-two downsampling & alpha preservation for leaves (cutout + dilation + mips) and glass.
#[test]
fn test_20_resource_pack_downsampling_and_alpha_preservation_leaves_glass() {
    use zc_render::load_resource_pack;

    let dir = TempPackDir::new("alpha_downsample");
    dir.write_file(
        "pack.toml",
        b"[pack]\nname = \"AlphaTest\"\nlicense = \"CC0-1.0\"\n[tiles]\noak_leaves = \"leaves32.png\"\nglass = \"glass32.png\"\n",
    );

    // 32x32 leaves: 4x4 block checkerboard of opaque green (40, 180, 60, 255) and transparent black (0, 0, 0, 0).
    let mut leaves32 = vec![0u8; 32 * 32 * 4];
    for y in 0..32usize {
        for x in 0..32usize {
            let idx = (y * 32 + x) * 4;
            let hole = ((x / 4) + (y / 4)).is_multiple_of(2) && (x % 4) < 2 && (y % 4) < 2;
            if hole {
                leaves32[idx..idx + 4].copy_from_slice(&[0, 0, 0, 0]);
            } else {
                leaves32[idx..idx + 4].copy_from_slice(&[40, 180, 60, 255]);
            }
        }
    }
    dir.write_rgba_png("leaves32.png", 32, 32, &leaves32);

    // 32x32 glass: opaque cyan frame (2px wide at 32x32 -> 1px at 16x16), translucent interior (alpha=48).
    let mut glass32 = vec![0u8; 32 * 32 * 4];
    for y in 0..32usize {
        for x in 0..32usize {
            let idx = (y * 32 + x) * 4;
            let border = x < 2 || y < 2 || x >= 30 || y >= 30;
            if border {
                glass32[idx..idx + 4].copy_from_slice(&[200, 230, 245, 240]);
            } else {
                glass32[idx..idx + 4].copy_from_slice(&[200, 230, 245, 48]);
            }
        }
    }
    dir.write_rgba_png("glass32.png", 32, 32, &glass32);

    let (atlas, _) = load_resource_pack(&dir.path).expect("32x32 alpha pack loads");

    // Leaves: must retain cutout holes (alpha == 0) AND opaque pixels, AND dilate RGB into holes (no black halo).
    let mut leaf_holes = 0usize;
    let mut leaf_opaque = 0usize;
    for y in 0..16 {
        for x in 0..16 {
            let px = atlas.tile_pixel(tiles::OAK_LEAVES, x, y);
            if px[3] == 0 {
                leaf_holes += 1;
                assert!(
                    px[1] > 100,
                    "transparent leaf hole at ({x},{y}) should have dilated green RGB, got {px:?}"
                );
            } else if px[3] >= 128 {
                leaf_opaque += 1;
            }
        }
    }
    assert!(leaf_holes > 0, "downsampled leaves must keep cutout holes");
    assert!(
        leaf_opaque > 100,
        "downsampled leaves must keep solid pixels"
    );

    // Cutout coverage stays reasonable across all 4 mip levels.
    let base_cov = leaf_opaque as f32 / 256.0;
    for level in 1..ATLAS_MIP_LEVELS {
        let dim = TILE_SIZE >> level;
        let mut passing = 0usize;
        for y in 0..dim {
            for x in 0..dim {
                if atlas.tile_mip_pixel(level, tiles::OAK_LEAVES, x, y)[3] >= 128 {
                    passing += 1;
                }
            }
        }
        let cov = passing as f32 / (dim * dim) as f32;
        assert!(
            (cov - base_cov).abs() <= 0.25,
            "mip {level} leaf coverage drifted too far: {cov} vs base {base_cov}"
        );
    }

    // Glass: border high alpha, interior low alpha (~48).
    assert!(atlas.tile_pixel(tiles::GLASS, 0, 0)[3] >= 220);
    assert!(atlas.tile_pixel(tiles::GLASS, 8, 8)[3] <= 64);
}

// 21. Mip chain & extruded border padding remain bleed-free with loaded resource-pack tiles.
#[test]
fn test_21_resource_pack_mip_chain_padding_and_zero_bleed() {
    use zc_render::load_resource_pack;

    let dir = TempPackDir::new("mips");
    dir.write_file(
        "pack.toml",
        b"[pack]\nname = \"MipCheck\"\nlicense = \"CC0-1.0\"\n[tiles]\nstone = \"stone.png\"\ndirt = \"dirt.png\"\n",
    );
    // Solid bright red stone and solid bright blue dirt right next to each other.
    let red = [240u8, 20, 20, 255].repeat(16 * 16);
    let blue = [20u8, 20, 240, 255].repeat(16 * 16);
    dir.write_rgba_png("stone.png", 16, 16, &red);
    dir.write_rgba_png("dirt.png", 16, 16, &blue);

    let (atlas, _) = load_resource_pack(&dir.path).expect("mip pack loads");
    assert_eq!(atlas.mip_level_count(), ATLAS_MIP_LEVELS);

    for mip in atlas.mip_levels() {
        assert_eq!(mip.width, ATLAS_WIDTH >> mip.level);
        assert_eq!(mip.height, ATLAS_HEIGHT >> mip.level);
        let tile_dim = TILE_SIZE >> mip.level;
        let pad = TILE_PAD >> mip.level;
        let cell_dim = CELL_SIZE >> mip.level;

        for (tile_id, expected_rgb) in [
            (tiles::STONE, [240u8, 20, 20]),
            (tiles::DIRT, [20, 20, 240]),
        ] {
            let col = u32::from(tile_id) % ATLAS_COLS;
            let row = u32::from(tile_id) / ATLAS_COLS;
            let base_x = col * cell_dim;
            let base_y = row * cell_dim;
            // Every pixel in the padded cell (including extruded borders) must match without neighbor bleed.
            for cy in 0..cell_dim {
                for cx in 0..cell_dim {
                    let idx = (((base_y + cy) * mip.width + (base_x + cx)) * 4) as usize;
                    let px = &mip.pixels[idx..idx + 4];
                    assert_eq!(
                        &px[..3],
                        &expected_rgb,
                        "bleed detected in tile {tile_id} mip {} pad {pad} tile_dim {tile_dim} at ({cx},{cy})",
                        mip.level
                    );
                }
            }
        }
    }
}

// 22. Bundled Kenney Voxel Pack (CC0-1.0) loads cleanly, preserves leaves/glass alpha, and falls back for 11 tiles.
#[test]
fn test_22_bundled_kenney_cc0_pack_loads_cleanly() {
    use std::path::PathBuf;
    use zc_render::ProceduralAtlas;

    let pack_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("packs")
        .join("kenney-voxel-cc0");

    let (atlas, summary) =
        ProceduralAtlas::from_resource_pack(&pack_dir).expect("bundled Kenney CC0 pack must load");
    assert_eq!(summary.name, "Kenney Voxel Pack (CC0)");
    assert_eq!(summary.license, "CC0-1.0");
    assert_eq!(summary.replaced_count, 17);
    assert_eq!(summary.fallback_count, 23); // + tnt/piston/command-block procedural tiles
    assert_eq!(atlas.mip_level_count(), ATLAS_MIP_LEVELS);

    // Leaves must retain cutout holes and solid pixels after 128->16 downsampling.
    let mut leaf_transparent = 0usize;
    let mut leaf_opaque = 0usize;
    for y in 0..16 {
        for x in 0..16 {
            let a = atlas.tile_pixel(tiles::OAK_LEAVES, x, y)[3];
            if a == 0 {
                leaf_transparent += 1;
            } else if a >= 128 {
                leaf_opaque += 1;
            }
        }
    }
    assert!(
        leaf_transparent > 10,
        "Kenney leaves should have cutout holes"
    );
    assert!(leaf_opaque > 100, "Kenney leaves should have solid foliage");

    // Glass interior must be mostly transparent.
    let mut glass_low = 0usize;
    for y in 2..14 {
        for x in 2..14 {
            if atlas.tile_pixel(tiles::GLASS, x, y)[3] < 64 {
                glass_low += 1;
            }
        }
    }
    assert!(
        glass_low > 100,
        "Kenney glass interior should be transparent"
    );

    // Unmapped tiles (e.g. bedrock, cobblestone, glowstone, torch_side) must match procedural fallback.
    let procedural = ProceduralAtlas::generate();
    for fallback_id in [
        tiles::MISSING,
        tiles::BEDROCK,
        tiles::COBBLESTONE,
        tiles::TORCH_TOP,
        tiles::TORCH_SIDE,
        tiles::TORCH_BOTTOM,
        tiles::LANTERN_CAP,
        tiles::LANTERN_SIDE,
        tiles::GLOWSTONE,
        tiles::REDSTONE_LAMP_OFF,
        tiles::REDSTONE_LAMP_ON,
    ] {
        assert!(!summary.is_tile_replaced(fallback_id));
        for y in 0..16 {
            for x in 0..16 {
                assert_eq!(
                    atlas.tile_pixel(fallback_id, x, y),
                    procedural.tile_pixel(fallback_id, x, y)
                );
            }
        }
    }
}

// 23. CLI --resource-pack flag parsing, equals syntax, validation, and help text.
#[test]
fn test_23_cli_resource_pack_flag_parsing_and_help() {
    use std::path::PathBuf;

    let default_args = ViewerArgs::parse::<[&str; 0], &str>([]).unwrap();
    assert_eq!(default_args.resource_pack, None);

    let space_args = ViewerArgs::parse(["--resource-pack", "packs/kenney"]).unwrap();
    assert_eq!(
        space_args.resource_pack,
        Some(PathBuf::from("packs/kenney"))
    );

    let eq_args = ViewerArgs::parse(["--resource-pack=packs/kenney", "--radius=2"]).unwrap();
    assert_eq!(eq_args.resource_pack, Some(PathBuf::from("packs/kenney")));
    assert_eq!(eq_args.radius, 2);

    assert!(ViewerArgs::parse(["--resource-pack"]).is_err());
    assert!(ViewerArgs::parse(["--resource-pack="]).is_err());
    assert!(ViewerArgs::USAGE.contains("--resource-pack"));
}

// --- R4b Mini-Roast Regression Tests ---

// 24. Hostile pack.toml: duplicate [pack] keys, duplicate sections, unescaped quotes,
//     trailing header garbage, UTF-8 BOM, format_version validation, [tint] errors, size cap.
#[test]
fn test_24_roast_hostile_manifest_duplicates_quotes_bom_version_and_limits() {
    use zc_render::{
        load_resource_pack, load_resource_pack_from_memory, ResourcePackError,
        ResourcePackManifest, MANIFEST_FORMAT_VERSION, MAX_MANIFEST_BYTES,
    };

    // Duplicate keys in [pack] must fail instead of silently overwriting.
    for dup_manifest in [
        "[pack]\nname = \"A\"\nname = \"B\"\nlicense = \"CC0-1.0\"\n",
        "[pack]\nname = \"A\"\nlicense = \"CC0-1.0\"\nlicense = \"GPL-3.0\"\n",
        "[pack]\nname = \"A\"\nlicense = \"CC0-1.0\"\nauthor = \"X\"\nauthor = \"Y\"\n",
        "[pack]\nname = \"A\"\nlicense = \"CC0-1.0\"\nsource = \"https://a\"\nsource = \"https://b\"\n",
        "[pack]\nformat_version = 1\nformat_version = 1\nname = \"A\"\nlicense = \"CC0-1.0\"\n",
    ] {
        assert!(
            matches!(
                ResourcePackManifest::parse(dup_manifest),
                Err(ResourcePackError::ManifestSyntax { .. })
            ),
            "expected ManifestSyntax for duplicate [pack] key: {dup_manifest}"
        );
    }

    // Duplicate section headers must fail.
    for dup_sec in [
        "[pack]\nname = \"A\"\nlicense = \"CC0-1.0\"\n[pack]\n",
        "[pack]\nname = \"A\"\nlicense = \"CC0-1.0\"\n[tiles]\n[tiles]\n",
        "[pack]\nname = \"A\"\nlicense = \"CC0-1.0\"\n[tint]\n[tint]\n",
    ] {
        assert!(matches!(
            ResourcePackManifest::parse(dup_sec),
            Err(ResourcePackError::ManifestSyntax { .. })
        ));
    }

    // Malformed section header & unescaped inner quotes must fail.
    assert!(matches!(
        ResourcePackManifest::parse("[pack] trailing\nname = \"A\"\nlicense = \"CC0\"\n"),
        Err(ResourcePackError::ManifestSyntax { .. })
    ));
    assert!(matches!(
        ResourcePackManifest::parse("[pack]\nname = \"foo\" garbage \"\nlicense = \"CC0\"\n"),
        Err(ResourcePackError::ManifestSyntax { .. })
    ));

    // UTF-8 BOM at start of manifest parses cleanly (Windows Notepad compatibility).
    let bom_manifest =
        "\u{feff}[pack]\nformat_version = 1\nname = \"BomPack\"\nlicense = \"CC0-1.0\"\n";
    let parsed = ResourcePackManifest::parse(bom_manifest).expect("UTF-8 BOM manifest parses");
    assert_eq!(parsed.format_version, MANIFEST_FORMAT_VERSION);
    assert_eq!(parsed.name, "BomPack");

    // Unsupported format_version values (0 and > 1) return UnsupportedFormatVersion.
    for bad_ver in [0u32, MANIFEST_FORMAT_VERSION + 1] {
        let src =
            format!("[pack]\nformat_version = {bad_ver}\nname = \"V\"\nlicense = \"CC0-1.0\"\n");
        assert!(matches!(
            ResourcePackManifest::parse(&src),
            Err(ResourcePackError::UnsupportedFormatVersion { version, .. }) if version == bad_ver
        ));
    }
    assert!(matches!(
        ResourcePackManifest::parse(
            "[pack]\nformat_version = \"abc\"\nname = \"V\"\nlicense = \"CC0-1.0\"\n"
        ),
        Err(ResourcePackError::ManifestSyntax { .. })
    ));

    // [tint] validation: invalid bool, unknown tile, duplicate tile.
    assert!(matches!(
        ResourcePackManifest::parse(
            "[pack]\nname = \"T\"\nlicense = \"CC0\"\n[tint]\ngrass_top = maybe\n"
        ),
        Err(ResourcePackError::ManifestSyntax { .. })
    ));
    assert!(matches!(
        ResourcePackManifest::parse(
            "[pack]\nname = \"T\"\nlicense = \"CC0\"\n[tint]\nfake_tile = false\n"
        ),
        Err(ResourcePackError::UnknownTileName { .. })
    ));
    assert!(matches!(
        ResourcePackManifest::parse(
            "[pack]\nname = \"T\"\nlicense = \"CC0\"\n[tint]\ngrass_top = false\ngrass_top = true\n"
        ),
        Err(ResourcePackError::DuplicateTile { .. })
    ));

    // Oversized manifest rejected both in-memory and on-disk.
    let mut huge = String::from("[pack]\nname = \"Huge\"\nlicense = \"CC0-1.0\"\n");
    while huge.len() <= MAX_MANIFEST_BYTES {
        huge.push_str("# padding line to exceed manifest limit\n");
    }
    assert!(matches!(
        load_resource_pack_from_memory(&huge, |_| unreachable!()),
        Err(ResourcePackError::FileTooLarge { max_bytes, .. }) if max_bytes == MAX_MANIFEST_BYTES
    ));
    let dir = TempPackDir::new("huge_manifest");
    dir.write_file("pack.toml", huge.as_bytes());
    assert!(matches!(
        load_resource_pack(&dir.path),
        Err(ResourcePackError::FileTooLarge { max_bytes, .. }) if max_bytes == MAX_MANIFEST_BYTES
    ));
}

// 25. Cross-platform path traversal (Windows drive letters, colons, control chars) and symlinks.
#[test]
fn test_25_roast_path_traversal_windows_prefixes_control_chars_and_symlinks() {
    use zc_render::{ResourcePackError, ResourcePackManifest};

    for bad_path in [
        "C:stone.png",
        "C:/Windows/win.ini",
        "D:/secret.png",
        "tiles/stone.png:ads",
        "/etc/passwd",
        "a/../outside.png",
        "../outside.png",
        "tiles/stone.png\0.png",
        "tiles/stone\t.png",
        ".",
        "./",
    ] {
        let src = format!(
            "[pack]\nname = \"Traversal\"\nlicense = \"CC0-1.0\"\n[tiles]\nstone = \"{bad_path}\"\n"
        );
        let res = ResourcePackManifest::parse(&src);
        assert!(
            matches!(res, Err(ResourcePackError::InvalidTilePath { .. })),
            "expected InvalidTilePath for '{bad_path}', got {res:?}"
        );
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        use zc_render::load_resource_pack;

        let outside = TempPackDir::new("symlink_outside");
        let rgba = [100u8, 150, 200, 255].repeat(16 * 16);
        outside.write_rgba_png("secret.png", 16, 16, &rgba);
        outside.write_file(
            "secret.toml",
            b"[pack]\nname = \"Outside\"\nlicense = \"CC0-1.0\"\n",
        );

        // 1. Symlink tile file pointing outside pack directory.
        let pack_file_sym = TempPackDir::new("symlink_tile_file");
        pack_file_sym.write_file(
            "pack.toml",
            b"[pack]\nname = \"SymFile\"\nlicense = \"CC0-1.0\"\n[tiles]\nstone = \"tiles/stone.png\"\n",
        );
        std::fs::create_dir_all(pack_file_sym.path.join("tiles")).expect("create tiles dir");
        symlink(
            outside.path.join("secret.png"),
            pack_file_sym.path.join("tiles/stone.png"),
        )
        .expect("create tile symlink");
        let err = load_resource_pack(&pack_file_sym.path).unwrap_err();
        assert!(
            matches!(err, ResourcePackError::InvalidTilePath { .. }),
            "expected InvalidTilePath for symlink tile escape, got {err:?}"
        );

        // 2. Symlink directory pointing outside pack directory.
        let pack_dir_sym = TempPackDir::new("symlink_tile_dir");
        pack_dir_sym.write_file(
            "pack.toml",
            b"[pack]\nname = \"SymDir\"\nlicense = \"CC0-1.0\"\n[tiles]\nstone = \"tiles/secret.png\"\n",
        );
        symlink(&outside.path, pack_dir_sym.path.join("tiles")).expect("create dir symlink");
        let err = load_resource_pack(&pack_dir_sym.path).unwrap_err();
        assert!(
            matches!(err, ResourcePackError::InvalidTilePath { .. }),
            "expected InvalidTilePath for symlink dir escape, got {err:?}"
        );

        // 3. Symlink pack.toml pointing outside pack directory.
        let pack_manifest_sym = TempPackDir::new("symlink_manifest");
        symlink(
            outside.path.join("secret.toml"),
            pack_manifest_sym.path.join("pack.toml"),
        )
        .expect("create manifest symlink");
        let err = load_resource_pack(&pack_manifest_sym.path).unwrap_err();
        assert!(
            matches!(err, ResourcePackError::Io { .. }),
            "expected Io error for symlink pack.toml, got {err:?}"
        );
    }
}

fn encode_16x16_png_variant(
    color: png::ColorType,
    depth: png::BitDepth,
    palette: Option<&[u8]>,
    trns: Option<&[u8]>,
    data: &[u8],
) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, 16, 16);
        enc.set_color(color);
        enc.set_depth(depth);
        if let Some(pal) = palette {
            enc.set_palette(pal);
        }
        if let Some(t) = trns {
            enc.set_trns(t);
        }
        let mut writer = enc.write_header().expect("write header");
        writer.write_image_data(data).expect("write data");
    }
    out
}

// Genuine 16x16 RGBA8 Adam7-interlaced PNG (IHDR interlace = 1), solid (77, 144, 211, 255).
const ADAM7_16X16_PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 16, 0, 0, 0, 16, 8, 6,
    0, 0, 1, 104, 244, 207, 247, 0, 0, 0, 30, 73, 68, 65, 84, 120, 218, 99, 240, 157, 112, 249, 63,
    8, 51, 16, 193, 160, 175, 192, 168, 130, 193, 171, 96, 212, 128, 17, 97, 0, 0, 192, 222, 175,
    31, 195, 249, 244, 90, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

// 26. PNG format variants (16-bit, RGB, Grayscale 8/4-bit, GrayscaleAlpha, Indexed+tRNS,
//     Adam7 interlaced), corrupted CRC, and oversized PNG file rejection.
#[test]
fn test_26_roast_png_format_variants_interlace_crc_and_size_limit() {
    use zc_render::{
        load_resource_pack, load_resource_pack_from_memory, ResourcePackError, MAX_TILE_FILE_BYTES,
    };

    let rgba16 = [0xFFu8, 0xFF, 0x80, 0x80, 0x00, 0x00, 0xFF, 0xFF].repeat(16 * 16);
    let rgb8 = [10u8, 20, 30].repeat(16 * 16);
    let gray8 = vec![123u8; 16 * 16];
    let gray4 = vec![0xFFu8; 16 * 8];
    let ga8 = [200u8, 77].repeat(16 * 16);
    let indexed = vec![1u8; 16 * 16];

    let png_rgb8 =
        encode_16x16_png_variant(png::ColorType::Rgb, png::BitDepth::Eight, None, None, &rgb8);

    let dir = TempPackDir::new("png_variants");
    dir.write_file(
        "pack.toml",
        b"[pack]\nname = \"Variants\"\nlicense = \"CC0-1.0\"\n[tiles]\n          stone = \"rgba16.png\"\n          dirt = \"rgb8.png\"\n          sand = \"gray8.png\"\n          gravel = \"gray4.png\"\n          glass = \"ga8.png\"\n          water = \"indexed.png\"\n          lava = \"adam7.png\"\n",
    );
    dir.write_file(
        "rgba16.png",
        &encode_16x16_png_variant(
            png::ColorType::Rgba,
            png::BitDepth::Sixteen,
            None,
            None,
            &rgba16,
        ),
    );
    dir.write_file("rgb8.png", &png_rgb8);
    dir.write_file(
        "gray8.png",
        &encode_16x16_png_variant(
            png::ColorType::Grayscale,
            png::BitDepth::Eight,
            None,
            None,
            &gray8,
        ),
    );
    dir.write_file(
        "gray4.png",
        &encode_16x16_png_variant(
            png::ColorType::Grayscale,
            png::BitDepth::Four,
            None,
            None,
            &gray4,
        ),
    );
    dir.write_file(
        "ga8.png",
        &encode_16x16_png_variant(
            png::ColorType::GrayscaleAlpha,
            png::BitDepth::Eight,
            None,
            None,
            &ga8,
        ),
    );
    dir.write_file(
        "indexed.png",
        &encode_16x16_png_variant(
            png::ColorType::Indexed,
            png::BitDepth::Eight,
            Some(&[12u8, 34, 56, 200, 100, 50]),
            Some(&[255u8, 90]),
            &indexed,
        ),
    );
    dir.write_file("adam7.png", ADAM7_16X16_PNG);

    let (atlas, summary) = load_resource_pack(&dir.path).expect("all PNG variants decode");
    assert_eq!(summary.replaced_count, 7);
    assert_eq!(atlas.tile_pixel(tiles::STONE, 0, 0), [255, 128, 0, 255]);
    assert_eq!(atlas.tile_pixel(tiles::DIRT, 0, 0), [10, 20, 30, 255]);
    assert_eq!(atlas.tile_pixel(tiles::SAND, 0, 0), [123, 123, 123, 255]);
    assert_eq!(atlas.tile_pixel(tiles::GRAVEL, 0, 0), [255, 255, 255, 255]);
    assert_eq!(atlas.tile_pixel(tiles::GLASS, 0, 0), [200, 200, 200, 77]);
    assert_eq!(atlas.tile_pixel(tiles::WATER, 0, 0), [200, 100, 50, 90]);
    assert_eq!(atlas.tile_pixel(tiles::LAVA, 0, 0), [77, 144, 211, 255]);
    assert_eq!(atlas.tile_pixel(tiles::LAVA, 15, 15), [77, 144, 211, 255]);

    // Corrupted CRC on valid PNG returns PngDecode error cleanly (no panic).
    let mut bad_crc = png_rgb8;
    let last_idat_byte = bad_crc.len() - 16;
    bad_crc[last_idat_byte] ^= 0xFF;
    let crc_res = load_resource_pack_from_memory(
        "[pack]\nname = \"Crc\"\nlicense = \"CC0-1.0\"\n[tiles]\nstone = \"s.png\"\n",
        |_| Ok(bad_crc.clone()),
    );
    assert!(
        matches!(crc_res, Err(ResourcePackError::PngDecode { .. })),
        "expected PngDecode on corrupt CRC, got {crc_res:?}"
    );

    // Oversized tile file (> MAX_TILE_FILE_BYTES) rejected cleanly.
    let huge_res = load_resource_pack_from_memory(
        "[pack]\nname = \"HugePng\"\nlicense = \"CC0-1.0\"\n[tiles]\nstone = \"s.png\"\n",
        |_| Ok(vec![0u8; MAX_TILE_FILE_BYTES + 1]),
    );
    assert!(
        matches!(
            huge_res,
            Err(ResourcePackError::FileTooLarge { max_bytes, .. }) if max_bytes == MAX_TILE_FILE_BYTES
        ),
        "expected FileTooLarge on oversized PNG, got {huge_res:?}"
    );
}

// 27. Exact linear-RGB and alpha-weighted 2x2 downsampling verification.
#[test]
fn test_27_roast_exact_linear_rgb_and_alpha_weighted_downsampling() {
    use zc_render::load_resource_pack;

    let dir = TempPackDir::new("exact_downsample");
    dir.write_file(
        "pack.toml",
        b"[pack]\nname = \"ExactMath\"\nlicense = \"CC0-1.0\"\n[tiles]\nstone = \"checker32.png\"\nglass = \"alpha32.png\"\n",
    );

    // 32x32 checkerboard: each 2x2 block has 2 black (0,0,0,255) and 2 white (255,255,255,255).
    // Linear average = 0.5 -> sRGB = round((1.055 * 0.5^(1/2.4) - 0.055) * 255) = 188 (NOT naive 128).
    let mut checker = vec![0u8; 32 * 32 * 4];
    for y in 0..32usize {
        for x in 0..32usize {
            let idx = (y * 32 + x) * 4;
            let white = (x + y).is_multiple_of(2);
            let px = if white {
                [255u8, 255, 255, 255]
            } else {
                [0u8, 0, 0, 255]
            };
            checker[idx..idx + 4].copy_from_slice(&px);
        }
    }
    dir.write_rgba_png("checker32.png", 32, 32, &checker);

    // 32x32 alpha test: each 2x2 block has 1 opaque green (0,255,0,255) + 3 transparent black (0,0,0,0).
    // Alpha-weighted RGB MUST stay (0, 255, 0) with alpha = round(255/4) = 64 (zero black bleed).
    let mut alpha_weighted = vec![0u8; 32 * 32 * 4];
    for y in 0..32usize {
        for x in 0..32usize {
            let idx = (y * 32 + x) * 4;
            let px = if x.is_multiple_of(2) && y.is_multiple_of(2) {
                [0u8, 255, 0, 255]
            } else {
                [0u8, 0, 0, 0]
            };
            alpha_weighted[idx..idx + 4].copy_from_slice(&px);
        }
    }
    dir.write_rgba_png("alpha32.png", 32, 32, &alpha_weighted);

    let (atlas, _) = load_resource_pack(&dir.path).expect("exact downsample pack loads");
    for y in 0..16 {
        for x in 0..16 {
            assert_eq!(
                atlas.tile_pixel(tiles::STONE, x, y),
                [188, 188, 188, 255],
                "linear-RGB 50% gray must encode to sRGB 188, not naive 128"
            );
            assert_eq!(
                atlas.tile_pixel(tiles::GLASS, x, y),
                [0, 255, 0, 64],
                "alpha-weighted averaging must preserve opaque RGB without transparent-black darkening"
            );
        }
    }
}

// 28. Per-tile tint opt-out ([tint]) & in-memory loader parity with disk loader.
#[test]
fn test_28_roast_per_tile_tint_opt_out_and_in_memory_loader_parity() {
    use std::path::PathBuf;
    use zc_render::{load_resource_pack, load_resource_pack_from_memory};

    // Procedural default keeps all tiles tinted (mask == 0).
    let proc_atlas = ProceduralAtlas::generate();
    assert_eq!(proc_atlas.untinted_tile_mask(), 0);
    assert!(proc_atlas.is_tile_tinted(tiles::GRASS_TOP));
    assert!(proc_atlas.is_tile_tinted(tiles::OAK_LEAVES));
    assert!(proc_atlas.is_tile_tinted(tiles::WATER));

    // Bundled Kenney pack opts out of vertex tinting for pre-tinted grass_top, oak_leaves, water.
    let pack_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("packs")
        .join("kenney-voxel-cc0");
    let (disk_atlas, disk_summary) =
        load_resource_pack(&pack_dir).expect("bundled Kenney pack loads from disk");
    let expected_mask =
        (1u64 << tiles::GRASS_TOP) | (1u64 << tiles::OAK_LEAVES) | (1u64 << tiles::WATER);
    assert_eq!(disk_atlas.untinted_tile_mask(), expected_mask);
    assert!(!disk_atlas.is_tile_tinted(tiles::GRASS_TOP));
    assert!(!disk_atlas.is_tile_tinted(tiles::OAK_LEAVES));
    assert!(!disk_atlas.is_tile_tinted(tiles::WATER));
    assert!(disk_atlas.is_tile_tinted(tiles::STONE));
    assert!(disk_atlas.is_tile_tinted(tiles::GRASS_SIDE));

    // In-memory loader (wasm32/adapter seam) must produce byte-identical atlas and summary.
    let manifest_toml =
        std::fs::read_to_string(pack_dir.join("pack.toml")).expect("read bundled pack.toml");
    let (mem_atlas, mem_summary) =
        load_resource_pack_from_memory(&manifest_toml, |rel| std::fs::read(pack_dir.join(rel)))
            .expect("bundled Kenney pack loads from memory");
    assert_eq!(mem_summary, disk_summary);
    assert_eq!(
        mem_atlas.untinted_tile_mask(),
        disk_atlas.untinted_tile_mask()
    );
    assert_eq!(mem_atlas.pixels, disk_atlas.pixels);
    assert_eq!(mem_atlas.mip_levels(), disk_atlas.mip_levels());
}

// 29. Bundled Kenney CC0 pack inventory & deterministic FNV-1a integrity guard.
#[test]
fn test_29_roast_bundled_kenney_pack_inventory_and_hash_guard() {
    use std::path::PathBuf;

    let pack_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("packs")
        .join("kenney-voxel-cc0");

    let fnv1a = |bytes: &[u8]| -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325_u64;
        for &b in bytes {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        h
    };

    // Guard verbatim CC0 LICENSE file. Normalize CRLF first: a Windows
    // checkout with autocrlf rewrites the 21 LF line endings to CRLF
    // (621 bytes), which is the same license text, not an edit.
    let lic_raw = std::fs::read(pack_dir.join("LICENSE")).expect("read LICENSE");
    let lic: Vec<u8> = lic_raw
        .windows(2)
        .enumerate()
        .filter_map(|(i, pair)| {
            if pair == b"\r\n" {
                None
            } else {
                Some(lic_raw[i])
            }
        })
        .chain(lic_raw.last().copied())
        .collect();
    assert_eq!(lic.len(), 600);
    assert_eq!(fnv1a(&lic), 0xb3f6_5f08_7875_b30e);

    // Guard exact 17-file inventory in tiles/ (no orphan/extra files, no silent edits).
    let expected_files = [
        "dirt.png",
        "dirt_grass.png",
        "glass.png",
        "grass_top.png",
        "gravel_stone.png",
        "lava.png",
        "leaves_transparent.png",
        "sand.png",
        "stone.png",
        "stone_coal.png",
        "stone_diamond.png",
        "stone_gold.png",
        "stone_iron.png",
        "trunk_side.png",
        "trunk_top.png",
        "water.png",
        "wood.png",
    ];
    let mut actual_files: Vec<String> = std::fs::read_dir(pack_dir.join("tiles"))
        .expect("read tiles dir")
        .map(|entry| {
            entry
                .expect("dir entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    actual_files.sort();
    assert_eq!(actual_files, expected_files);

    let mut combined_hash = 0xcbf2_9ce4_8422_2325_u64;
    let mut total_bytes = 0usize;
    for name in &actual_files {
        let data = std::fs::read(pack_dir.join("tiles").join(name)).expect("read tile png");
        total_bytes += data.len();
        for &b in name
            .as_bytes()
            .iter()
            .chain(std::iter::once(&0u8))
            .chain(&data)
        {
            combined_hash ^= u64::from(b);
            combined_hash = combined_hash.wrapping_mul(0x0100_0000_01b3);
        }
    }
    assert_eq!(total_bytes, 71_240);
    assert_eq!(combined_hash, 0xefc6_b456_d463_732f);
}

#[test]
fn test_30_hud_vertices_crosshair_hotbar_and_shader_validates() {
    use zc_render::{build_hud_vertices, HudState, HudVertex, HUD_SHADER_SOURCE};

    let hud = HudState {
        selected_slot: 4,
        hotbar_tiles: [4, 2, 1, 8, 12, 10, 13, 5, 21],
    };
    let mut verts: Vec<HudVertex> = Vec::new();
    build_hud_vertices(1280, 720, &hud, &mut verts);
    // 4 crosshair quads + hotbar background + selection border
    // + 9 * (slot background + tile icon), 6 vertices per quad.
    assert_eq!(verts.len(), (4 + 1 + 1 + 9 * 2) * 6);
    for v in &verts {
        assert!(v.pos[0] >= -1.0 && v.pos[0] <= 1.0, "x in NDC: {v:?}");
        assert!(v.pos[1] >= -1.0 && v.pos[1] <= 1.0, "y in NDC: {v:?}");
    }
    // Tile icons carry real atlas UVs; solid quads carry the negative sentinel.
    assert!(verts.iter().any(|v| v.uv[0] >= 0.0 && v.uv[1] >= 0.0));
    assert!(verts.iter().any(|v| v.uv[0] < 0.0));
    // Degenerate surface produces nothing instead of NaNs.
    build_hud_vertices(0, 720, &hud, &mut verts);
    assert!(verts.is_empty());

    let module = naga::front::wgsl::parse_str(HUD_SHADER_SOURCE)
        .expect("HUD shader must parse cleanly with naga");
    let mut validator = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    );
    validator
        .validate(&module)
        .expect("HUD shader must pass full naga validation");
}

// 23. Bundled ZaCraftntion Original pack (Flow-generated wave-1 basics,
// downscaled/cleaned to 16x16) loads cleanly and replaces every tile
// except `missing`, which stays procedural by design.
#[test]
fn test_23_bundled_original_pack_loads_cleanly() {
    use std::path::PathBuf;
    use zc_render::ProceduralAtlas;

    let pack_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join("packs")
        .join("zacraftntion-original");

    let (atlas, summary) = ProceduralAtlas::from_resource_pack(&pack_dir)
        .expect("bundled ZaCraftntion Original pack must load");
    assert_eq!(summary.name, "ZaCraftntion Original");
    assert_eq!(summary.replaced_count, 39);
    assert_eq!(summary.fallback_count, 1);
    assert_eq!(atlas.mip_level_count(), ATLAS_MIP_LEVELS);

    // Glass centre must be transparent (alpha cleanup), frame opaque.
    assert_eq!(atlas.tile_pixel(tiles::GLASS, 8, 8)[3], 0);
    assert!(atlas.tile_pixel(tiles::GLASS, 0, 0)[3] >= 128);
    // Torch sprite must have transparent corners (magenta chroma-key).
    assert_eq!(atlas.tile_pixel(tiles::TORCH_SIDE, 0, 0)[3], 0);
}

// 24. Bundled Faithful 32x/64x packs (Faithful License v4, credit in-pack)
// load at native tile resolution: atlas scales, mip chain deepens.
#[test]
fn test_24_bundled_faithful_packs_load_at_native_resolution() {
    use std::path::PathBuf;
    use zc_render::ProceduralAtlas;

    for (dir, tile_size, atlas_dim, mips) in [
        ("faithful-32x", 32u32, 512u32, 5u32),
        ("faithful-64x", 64u32, 1024u32, 6u32),
    ] {
        let pack_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("packs")
            .join(dir);
        let (atlas, summary) = ProceduralAtlas::from_resource_pack(&pack_dir)
            .unwrap_or_else(|e| panic!("bundled {dir} pack must load: {e}"));
        assert_eq!(summary.tile_size, tile_size, "{dir}");
        assert_eq!(summary.replaced_count, 39, "{dir}");
        assert_eq!(summary.fallback_count, 1, "{dir}");
        assert_eq!(atlas.tile_size(), tile_size, "{dir}");
        assert_eq!(atlas.width, atlas_dim, "{dir}");
        assert_eq!(atlas.height, atlas_dim, "{dir}");
        assert_eq!(atlas.mip_level_count(), mips, "{dir}");
        // Grass top is greyscale in Faithful (biome tint applies);
        // glass centre transparent, frame opaque.
        let c = tile_size / 2;
        assert_eq!(atlas.tile_pixel(tiles::GLASS, c, c)[3], 0, "{dir}");
        assert!(atlas.tile_pixel(tiles::GLASS, 0, 0)[3] >= 128, "{dir}");
    }
}
