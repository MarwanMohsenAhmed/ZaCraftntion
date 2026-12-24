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
    assert_eq!(ATLAS_HEIGHT, 128);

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
    assert_eq!(summary.fallback_count, 11);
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
