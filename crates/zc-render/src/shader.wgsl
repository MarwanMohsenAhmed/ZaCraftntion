// ZaCraftntion R4a/R4b Voxel Shader (WGSL)
//
// Bindings:
//   @group(0) @binding(0): FrameUniforms (view_proj, camera_pos, sky_color, fog, day_factor, atlas_params)
//   @group(1) @binding(0): texture_2d<f32> (256x256 procedural/resource-pack 8x8 atlas, 32x32 padded cells, 4 mips)
//   @group(1) @binding(1): sampler (mag=nearest, min=linear, mipmap=linear, clamp-to-edge)
//   @group(2) @binding(0): SectionUniform (dynamic offset per visible section)

struct FrameUniforms {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,   // xyz = camera world position, w = day_factor (0..=1)
    sky_color: vec4<f32>,    // rgb = current sky/fog colour, w = fog_start
    fog_params: vec4<f32>,   // x = fog_end, y = atlas_cols, z = atlas_rows, w = tile_pad
    atlas_params: vec4<u32>, // untinted mask words 0-3 (tiles 0-127)
    atlas_params2: vec4<u32>, // untinted mask words 4-7 (tiles 128-255)
};

struct SectionUniform {
    origin: vec4<f32>,       // xyz = section world min corner, w = unused
};

@group(0) @binding(0) var<uniform> frame: FrameUniforms;
@group(1) @binding(0) var atlas_tex: texture_2d<f32>;
@group(1) @binding(1) var atlas_sampler: sampler;
@group(2) @binding(0) var<uniform> section: SectionUniform;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) packed_meta: u32,
    @location(3) lighting: vec4<u32>,
};

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) tile_id: u32,
    @location(2) @interpolate(flat) face_dir: u32,
    @location(3) @interpolate(flat) flags: u32,
    @location(4) ao: f32,
    @location(5) sky_light: f32,
    @location(6) block_light: f32,
    @location(7) cam_dist: f32,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    let world_pos = in.position + section.origin.xyz;
    out.clip_pos = frame.view_proj * vec4<f32>(world_pos, 1.0);
    out.uv = in.uv;
    out.tile_id = in.packed_meta & 0xFFFFu;
    out.face_dir = (in.packed_meta >> 16u) & 0xFFu;
    out.flags = (in.packed_meta >> 24u) & 0xFFu;
    out.ao = f32(in.lighting.x);
    out.sky_light = f32(in.lighting.y) / 255.0;
    out.block_light = f32(in.lighting.z) / 255.0;
    out.cam_dist = length(world_pos - frame.camera_pos.xyz);
    return out;
}

fn face_shade(dir: u32) -> f32 {
    switch dir {
        case 0u: { return 1.00; } // Up (+Y)
        case 1u: { return 0.50; } // Down (-Y)
        case 2u, 3u: { return 0.80; } // South (+Z) / North (-Z)
        default: { return 0.65; } // East (+X) / West (-X)
    }
}

// Linear-space biome tint multipliers (converted from sRGB targets so
// Rgba8UnormSrgb sampled texels stay matched with un-tinted tiles like GRASS_SIDE).
fn tint_color(channel: u32) -> vec3<f32> {
    switch channel {
        case 1u: { return vec3<f32>(0.283, 0.509, 0.100); } // Grass plains #91BD59
        case 2u: { return vec3<f32>(0.184, 0.407, 0.028); } // Foliage plains #77AB2F
        case 3u: { return vec3<f32>(0.050, 0.181, 0.776); } // Water plains #3F76E4
        case 4u: { return vec3<f32>(0.122, 0.318, 0.122); } // Spruce fixed #619961
        case 5u: { return vec3<f32>(0.216, 0.393, 0.091); } // Birch fixed #80A755
        default: { return vec3<f32>(1.0, 1.0, 1.0); }       // None
    }
}

fn atlas_uv(tile_id: u32, local_uv: vec2<f32>) -> vec2<f32> {
    let cols = max(u32(frame.fog_params.y), 1u);
    let rows = max(u32(frame.fog_params.z), 1u);
    let pad = frame.fog_params.w;
    let tile = 2.0 * pad;
    let cell = tile + 2.0 * pad;
    let clamped_tile = min(tile_id, cols * rows - 1u);
    let col = f32(clamped_tile % cols);
    let row = f32(clamped_tile / cols);
    // Each cell is (tile + 2*pad)^2, tile = 2*pad (16/32/64 packs), extruded border around the inner tile.
    let clamped_uv = clamp(local_uv, vec2<f32>(0.0), vec2<f32>(1.0));
    let cell_px = vec2<f32>(pad, pad) + clamped_uv * tile;
    let atlas_px = vec2<f32>(col * cell, row * cell) + cell_px;
    let atlas_dim = vec2<f32>(f32(cols) * cell, f32(rows) * cell);
    return atlas_px / atlas_dim;
}

fn shade_fragment(in: VertexOutput, cutout: bool) -> vec4<f32> {
    let uv = atlas_uv(in.tile_id, in.uv);
    let tex = textureSample(atlas_tex, atlas_sampler, uv);
    if cutout && tex.a < 0.5 {
        discard;
    }

    var mask_word = frame.atlas_params.x;
    if (in.tile_id >= 32u) { mask_word = frame.atlas_params.y; }
    if (in.tile_id >= 64u) { mask_word = frame.atlas_params.z; }
    if (in.tile_id >= 96u) { mask_word = frame.atlas_params.w; }
    if (in.tile_id >= 128u) { mask_word = frame.atlas_params2.x; }
    if (in.tile_id >= 160u) { mask_word = frame.atlas_params2.y; }
    if (in.tile_id >= 192u) { mask_word = frame.atlas_params2.z; }
    if (in.tile_id >= 224u) { mask_word = frame.atlas_params2.w; }
    let untinted = in.tile_id < 256u && ((mask_word & (1u << (in.tile_id % 32u))) != 0u);
    let tint = select(tint_color(in.flags & 0x0Fu), vec3<f32>(1.0, 1.0, 1.0), untinted);
    let emissive = (in.flags & 0x10u) != 0u;
    let albedo = tex.rgb * tint;

    let f_shade = face_shade(in.face_dir);
    var lit_rgb: vec3<f32>;
    if emissive {
        // Full-bright emissive boost with subtle directional shading for 3D legibility.
        lit_rgb = vec3<f32>(0.95 + 0.05 * f_shade);
    } else {
        let ao_curve = 0.45 + 0.55 * clamp(in.ao / 3.0, 0.0, 1.0);
        let sky_curve = in.sky_light * (0.25 + 0.75 * in.sky_light);
        let blk_curve = in.block_light * (0.25 + 0.75 * in.block_light);

        let day_factor = clamp(frame.camera_pos.w, 0.0, 1.0);
        let day_sky = vec3<f32>(1.00, 0.99, 0.96);
        let night_sky = vec3<f32>(0.14, 0.19, 0.34);
        let sky_rgb = sky_curve * mix(night_sky, day_sky, day_factor);
        let blk_rgb = blk_curve * vec3<f32>(1.00, 0.74, 0.42);
        let ambient = vec3<f32>(0.03, 0.035, 0.05);

        let combined_light = min(max(sky_rgb, blk_rgb) + ambient, vec3<f32>(1.0));
        lit_rgb = combined_light * (f_shade * ao_curve);
    }

    let lit_color = albedo * lit_rgb;

    // Distance fog matched to sky_color.
    let fog_start = frame.sky_color.w;
    let fog_end = max(frame.fog_params.x, fog_start + 1.0);
    let fog_t = clamp((in.cam_dist - fog_start) / (fog_end - fog_start), 0.0, 1.0);
    let fog_smooth = fog_t * fog_t * (3.0 - 2.0 * fog_t);
    let final_rgb = mix(lit_color, frame.sky_color.rgb, fog_smooth);

    return vec4<f32>(final_rgb, tex.a);
}

@fragment
fn fs_opaque(in: VertexOutput) -> @location(0) vec4<f32> {
    let c = shade_fragment(in, false);
    return vec4<f32>(c.rgb, 1.0);
}

@fragment
fn fs_cutout(in: VertexOutput) -> @location(0) vec4<f32> {
    let c = shade_fragment(in, true);
    return vec4<f32>(c.rgb, 1.0);
}

@fragment
fn fs_translucent(in: VertexOutput) -> @location(0) vec4<f32> {
    return shade_fragment(in, false);
}
