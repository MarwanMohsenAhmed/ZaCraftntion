//! `wgpu` renderer core: device/surface setup, mipmapped procedural atlas,
//! pipelines, per-section GPU buffers (with in-place reuse on edit), dynamic
//! section origins, and PPM readback.

use std::collections::HashMap;
use std::fmt;
use std::path::Path;
use std::sync::mpsc;

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;
use zc_meshing::{LayerMesh, SectionMesh, Vertex};
use zc_world::SectionPos;

use crate::atlas::{
    ProceduralAtlas, ATLAS_COLS, ATLAS_HEIGHT, ATLAS_ROWS, ATLAS_WIDTH, CELL_SIZE, TILE_PAD,
    TILE_SIZE,
};
use crate::camera::{Camera, Frustum};
use crate::screenshot::{padded_bytes_per_row, write_ppm_p6};
use crate::sections::{SectionBookkeeping, VisiblePlan, WorldGeometryStats};

/// Embedded WGSL shader source for all three render passes.
pub const SHADER_SOURCE: &str = include_str!("shader.wgsl");

/// Screen-space HUD drawn after the world: centre crosshair plus a 9-slot
/// hotbar whose icons sample the same atlas as the world passes.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct HudState {
    /// Selected hotbar slot, `0..9` (clamped when drawn).
    pub selected_slot: u8,
    /// Atlas tile id shown in each of the 9 hotbar slots.
    pub hotbar_tiles: [u16; 9],
}

/// Embedded WGSL for the HUD pass. Group 0 is the world atlas texture and
/// sampler; vertices with negative UV are solid colour (crosshair, slot
/// backgrounds, selection border).
pub const HUD_SHADER_SOURCE: &str = r"
@group(0) @binding(0) var atlas_tex: texture_2d<f32>;
@group(0) @binding(1) var atlas_sampler: sampler;

struct HudIn {
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
};

struct HudOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_hud(in: HudIn) -> HudOut {
    var out: HudOut;
    out.clip = vec4<f32>(in.pos, 0.0, 1.0);
    out.uv = in.uv;
    out.color = in.color;
    return out;
}

@fragment
fn fs_hud(in: HudOut) -> @location(0) vec4<f32> {
    if (in.uv.x < 0.0) {
        return in.color;
    }
    let tex = textureSampleLevel(atlas_tex, atlas_sampler, in.uv, 0.0);
    return vec4<f32>(tex.rgb * in.color.rgb, tex.a * in.color.a);
}
";

/// One HUD triangle vertex: NDC position, atlas UV (negative = solid
/// colour), and RGBA tint.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, Pod, Zeroable)]
pub struct HudVertex {
    /// Clip-space position, `-1..=1` on both axes.
    pub pos: [f32; 2],
    /// Atlas UV, or negative for solid-colour quads.
    pub uv: [f32; 2],
    /// RGBA tint multiplied with the atlas sample (or the solid colour).
    pub color: [f32; 4],
}

/// One axis-aligned coloured box for entity rendering (placeholder mob
/// bodies until real models/animation land). World-space corners.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct EntityBox {
    /// Minimum corner (world blocks).
    pub min: [f32; 3],
    /// Maximum corner (world blocks).
    pub max: [f32; 3],
    /// RGBA base colour; faces are shaded by direction.
    pub color: [f32; 4],
}

/// One entity-box vertex: world position + shaded colour.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, Pod, Zeroable)]
pub struct EntityVertex {
    /// World-space position.
    pub pos: [f32; 3],
    /// RGBA colour after face shading.
    pub color: [f32; 4],
}

/// Embedded WGSL for the entity-box pass. Group 0 is the frame uniform
/// (same layout as the voxel shader); colour is scaled by day factor.
pub const ENTITY_SHADER_SOURCE: &str = r"
struct FrameUniforms {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    sky_color: vec4<f32>,
    fog_params: vec4<f32>,
    atlas_params: vec4<u32>,
};
@group(0) @binding(0) var<uniform> frame: FrameUniforms;

struct EntIn {
    @location(0) pos: vec3<f32>,
    @location(1) color: vec4<f32>,
};
struct EntOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
};
@vertex
fn vs_entity(in: EntIn) -> EntOut {
    var out: EntOut;
    out.clip = frame.view_proj * vec4<f32>(in.pos, 1.0);
    let day = clamp(frame.camera_pos.w, 0.0, 1.0);
    let light = 0.25 + 0.75 * day;
    out.color = vec4<f32>(in.color.rgb * light, in.color.a);
    return out;
}
@fragment
fn fs_entity(in: EntOut) -> @location(0) vec4<f32> {
    return in.color;
}
";

/// Builds shaded box triangles (36 vertices per box) for entity bodies.
/// Pure CPU; callers reuse the output buffer per frame. Degenerate or
/// non-finite boxes are skipped.
pub fn build_entity_vertices(boxes: &[EntityBox], out: &mut Vec<EntityVertex>) {
    // (corner index triples per face, shade) with corners indexed by
    // (x: 0=min/1=max) + 2*(y) + 4*(z). Winding is outward CCW.
    const FACES: [([usize; 6], f32); 6] = [
        ([4, 5, 7, 4, 7, 6], 0.8),  // +Z south
        ([1, 0, 2, 1, 2, 3], 0.8),  // -Z north
        ([5, 1, 3, 5, 3, 7], 0.65), // +X east
        ([0, 4, 6, 0, 6, 2], 0.65), // -X west
        ([2, 6, 7, 2, 7, 3], 1.0),  // +Y top
        ([0, 1, 5, 0, 5, 4], 0.5),  // -Y bottom
    ];
    out.clear();
    for b in boxes {
        if !b.min.iter().chain(b.max.iter()).all(|v| v.is_finite()) {
            continue;
        }
        let corner = |i: usize| {
            [
                if i & 1 == 0 { b.min[0] } else { b.max[0] },
                if i & 2 == 0 { b.min[1] } else { b.max[1] },
                if i & 4 == 0 { b.min[2] } else { b.max[2] },
            ]
        };
        for (indices, shade) in FACES {
            let color = [
                b.color[0] * shade,
                b.color[1] * shade,
                b.color[2] * shade,
                b.color[3],
            ];
            for i in indices {
                out.push(EntityVertex {
                    pos: corner(i),
                    color,
                });
            }
        }
    }
}

/// Builds HUD triangles in NDC for a `width` x `height` surface.
/// Pure and allocation-light: callers reuse the output buffer per frame.
#[allow(clippy::too_many_lines)] // crosshair + hotbar layout in one place
pub fn build_hud_vertices(width: u32, height: u32, hud: &HudState, out: &mut Vec<HudVertex>) {
    out.clear();
    if width == 0 || height == 0 {
        return;
    }
    let width_f = width as f32;
    let height_f = height as f32;
    let mut quad = |x0: f32, y0: f32, x1: f32, y1: f32, uv: Option<[f32; 4]>, color: [f32; 4]| {
        let ndc = |x: f32, y: f32| [x / width_f * 2.0 - 1.0, 1.0 - y / height_f * 2.0];
        let (u0, v0, u1, v1) = match uv {
            Some([a, b, c, d]) => (a, b, c, d),
            None => (-1.0, -1.0, -1.0, -1.0),
        };
        let corners = [
            (ndc(x0, y0), [u0, v0]),
            (ndc(x1, y0), [u1, v0]),
            (ndc(x1, y1), [u1, v1]),
            (ndc(x0, y0), [u0, v0]),
            (ndc(x1, y1), [u1, v1]),
            (ndc(x0, y1), [u0, v1]),
        ];
        for (pos, uv) in corners {
            out.push(HudVertex { pos, uv, color });
        }
    };

    // Crosshair: two bars with a centre gap, white at 90% alpha.
    let centre_x = width_f / 2.0;
    let centre_y = height_f / 2.0;
    let arm = 10.0;
    let gap = 3.0;
    let thick = 2.0;
    let white = [1.0, 1.0, 1.0, 0.9];
    quad(
        centre_x - arm,
        centre_y - thick / 2.0,
        centre_x - gap,
        centre_y + thick / 2.0,
        None,
        white,
    );
    quad(
        centre_x + gap,
        centre_y - thick / 2.0,
        centre_x + arm,
        centre_y + thick / 2.0,
        None,
        white,
    );
    quad(
        centre_x - thick / 2.0,
        centre_y - arm,
        centre_x + thick / 2.0,
        centre_y - gap,
        None,
        white,
    );
    quad(
        centre_x - thick / 2.0,
        centre_y + gap,
        centre_x + thick / 2.0,
        centre_y + arm,
        None,
        white,
    );

    // Hotbar: 9 slots centred at the bottom.
    let slot = (height_f * 0.09).clamp(36.0, 64.0);
    let gap_px = 4.0;
    let total = slot * 9.0 + gap_px * 8.0;
    let start_x = (width_f - total) / 2.0;
    let bottom = height_f - 14.0;
    let top = bottom - slot;
    quad(
        start_x - 6.0,
        top - 6.0,
        start_x + total + 6.0,
        bottom + 6.0,
        None,
        [0.05, 0.07, 0.10, 0.55],
    );
    let selected = usize::from(hud.selected_slot.min(8));
    for (i, &tile_id) in hud.hotbar_tiles.iter().enumerate() {
        let x = start_x + i as f32 * (slot + gap_px);
        if i == selected {
            quad(
                x - 2.0,
                top - 2.0,
                x + slot + 2.0,
                bottom + 2.0,
                None,
                [1.0, 1.0, 1.0, 0.95],
            );
        }
        quad(x, top, x + slot, bottom, None, [0.10, 0.12, 0.16, 0.65]);
        let tile = u32::from(tile_id).min(ATLAS_COLS * ATLAS_ROWS - 1);
        let col = (tile % ATLAS_COLS) as f32;
        let row = (tile / ATLAS_COLS) as f32;
        let u0 = (col * CELL_SIZE as f32 + TILE_PAD as f32) / ATLAS_WIDTH as f32;
        let v0 = (row * CELL_SIZE as f32 + TILE_PAD as f32) / ATLAS_HEIGHT as f32;
        let u1 = u0 + TILE_SIZE as f32 / ATLAS_WIDTH as f32;
        let v1 = v0 + TILE_SIZE as f32 / ATLAS_HEIGHT as f32;
        let inset = 6.0;
        quad(
            x + inset,
            top + inset,
            x + slot - inset,
            bottom - inset,
            Some([u0, v0, u1, v1]),
            [1.0, 1.0, 1.0, 1.0],
        );
    }
}

/// Depth buffer texture format.
pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// Exact `wgpu` vertex attributes matching the 28-byte `zc_meshing::Vertex` contract.
pub const VERTEX_ATTRIBUTES: [wgpu::VertexAttribute; 4] = [
    // @location(0) position: vec3<f32> at offset 0
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Float32x3,
        offset: 0,
        shader_location: 0,
    },
    // @location(1) uv: vec2<f32> at offset 12
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Float32x2,
        offset: 12,
        shader_location: 1,
    },
    // @location(2) packed_meta: u32 (tile_id: u16, face_dir: u8, flags: u8) at offset 20
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Uint32,
        offset: 20,
        shader_location: 2,
    },
    // @location(3) lighting: vec4<u32> (ao, sky_light, block_light, _pad) at offset 24
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Uint8x4,
        offset: 24,
        shader_location: 3,
    },
];

/// Returns the `wgpu::VertexBufferLayout` matching `zc_meshing::Vertex` byte-for-byte.
#[must_use]
pub const fn vertex_buffer_layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: Vertex::STRIDE as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &VERTEX_ATTRIBUTES,
    }
}

/// Computes the linear-space sky/fog RGB colour for `day_factor` (`0.0` = night, `1.0` = day).
#[must_use]
pub fn sky_color_for_day_factor(day_factor: f32) -> [f32; 3] {
    let t = if day_factor.is_finite() {
        day_factor.clamp(0.0, 1.0)
    } else {
        1.0
    };
    let night = [0.04_f32, 0.06, 0.13];
    let day = [0.52_f32, 0.74, 0.96];
    [
        night[0] + (day[0] - night[0]) * t,
        night[1] + (day[1] - night[1]) * t,
        night[2] + (day[2] - night[2]) * t,
    ]
}

/// Configuration passed when constructing [`Renderer`].
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RendererConfig {
    /// Distance in blocks where fog begins.
    pub fog_start: f32,
    /// Distance in blocks where fog reaches 100% sky colour.
    pub fog_end: f32,
}

impl Default for RendererConfig {
    fn default() -> Self {
        Self::for_chunk_radius(3)
    }
}

impl RendererConfig {
    /// Derives sensible fog distances for a loaded chunk radius (`1..=6`).
    #[must_use]
    pub fn for_chunk_radius(radius: u32) -> Self {
        let max_dist = (radius.max(1) as f32) * 16.0;
        Self {
            fog_start: max_dist * 0.65,
            fog_end: max_dist * 1.15,
        }
    }
}

/// Human-readable adapter details reported at startup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdapterSummary {
    /// GPU/adapter name from driver.
    pub name: String,
    /// Active graphics backend (e.g. `Dx12`, `Vulkan`, `Metal`, `Gl`).
    pub backend: String,
    /// Device type (e.g. `IntegratedGpu`, `DiscreteGpu`, `Cpu`).
    pub device_type: String,
    /// Chosen swapchain texture format.
    pub surface_format: String,
}

/// Per-frame draw statistics returned by [`Renderer::render_frame`].
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct FrameStats {
    /// Draw calls submitted to the GPU this frame.
    pub draw_calls_issued: u32,
    /// Draw calls skipped via CPU frustum culling.
    pub draw_calls_culled: u32,
    /// Visible non-empty sections drawn this frame.
    pub sections_drawn: usize,
    /// Non-empty sections culled by the view frustum.
    pub sections_culled: usize,
    /// Total triangles submitted this frame.
    pub triangles: u64,
}

/// Structured error type for GPU initialization, rendering, and screenshot capture.
#[derive(Debug)]
pub enum RenderError {
    /// Surface creation failed.
    CreateSurface(String),
    /// No compatible GPU adapter was found.
    NoAdapter,
    /// Logical device/queue creation failed.
    RequestDevice(String),
    /// Surface reported no supported formats.
    UnsupportedSurface,
    /// Swapchain acquire/present or unsupported screenshot format error.
    Surface(String),
    /// Screenshot buffer map failed.
    ScreenshotMap(String),
    /// Screenshot file write failed.
    ScreenshotIo(std::io::Error),
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CreateSurface(msg) => write!(f, "failed to create wgpu surface: {msg}"),
            Self::NoAdapter => write!(
                f,
                "no compatible GPU adapter found (Direct3D 12 / Vulkan / Metal / GL). \
                 Ensure graphics drivers are installed and up to date."
            ),
            Self::RequestDevice(msg) => write!(f, "failed to open GPU device: {msg}"),
            Self::UnsupportedSurface => {
                write!(f, "window surface reported no compatible texture formats")
            }
            Self::Surface(msg) => write!(f, "surface error: {msg}"),
            Self::ScreenshotMap(msg) => {
                write!(f, "failed to map screenshot readback buffer: {msg}")
            }
            Self::ScreenshotIo(err) => write!(f, "failed to write screenshot file: {err}"),
        }
    }
}

impl std::error::Error for RenderError {}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct FrameUniforms {
    view_proj: [[f32; 4]; 4],
    camera_pos: [f32; 4],
    sky_color: [f32; 4],
    fog_params: [f32; 4],
    atlas_params: [[u32; 4]; 8],
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct SectionUniform {
    origin: [f32; 4],
}

struct GpuLayerBuffer {
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    vertex_capacity: usize,
    index_capacity: usize,
    index_count: u32,
}

struct GpuSectionBuffers {
    opaque: Option<GpuLayerBuffer>,
    cutout: Option<GpuLayerBuffer>,
    translucent: Option<GpuLayerBuffer>,
    fluid: Option<GpuLayerBuffer>,
}

/// Core `wgpu` voxel renderer.
pub struct Renderer {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface_config: wgpu::SurfaceConfiguration,
    depth_view: wgpu::TextureView,
    adapter_summary: AdapterSummary,
    config: RendererConfig,

    frame_uniform_buf: wgpu::Buffer,
    frame_bind_group: wgpu::BindGroup,
    atlas_bind_group: wgpu::BindGroup,
    untinted_tile_mask: [u64; 16],
    atlas_tile_pad: f32,

    section_bgl: wgpu::BindGroupLayout,
    section_uniform_buf: wgpu::Buffer,
    section_bind_group: wgpu::BindGroup,
    section_slot_stride: usize,
    section_slot_capacity: usize,
    section_staging: Vec<u8>,
    section_slots: HashMap<SectionPos, u32>,

    hud_pipeline: wgpu::RenderPipeline,
    hud_vertex_buf: wgpu::Buffer,
    hud_scratch: Vec<HudVertex>,
    entity_pipeline: wgpu::RenderPipeline,
    entity_vertex_buf: wgpu::Buffer,
    entity_scratch: Vec<EntityVertex>,
    opaque_pipeline: wgpu::RenderPipeline,
    cutout_pipeline: wgpu::RenderPipeline,
    translucent_pipeline: wgpu::RenderPipeline,

    bookkeeping: SectionBookkeeping,
    gpu_sections: HashMap<SectionPos, GpuSectionBuffers>,
    visible_plan: VisiblePlan,
    vertex_pack_scratch: Vec<u8>,
}

impl Renderer {
    /// Blocking wrapper around [`Renderer::new`] for native callers.
    ///
    /// Web callers must use [`Renderer::new`] and await it: blocking the
    /// browser main thread would deadlock adapter/device requests.
    pub fn new_blocking(
        target: impl Into<wgpu::SurfaceTarget<'static>>,
        width: u32,
        height: u32,
        config: RendererConfig,
    ) -> Result<Self, RenderError> {
        pollster::block_on(Self::new(target, width, height, config))
    }

    /// Blocking native constructor with a caller-supplied atlas
    /// (procedural or resource-pack, see `resource_pack`).
    pub fn new_blocking_with_atlas(
        target: impl Into<wgpu::SurfaceTarget<'static>>,
        width: u32,
        height: u32,
        config: RendererConfig,
        atlas: &ProceduralAtlas,
    ) -> Result<Self, RenderError> {
        pollster::block_on(Self::new_with_atlas(target, width, height, config, atlas))
    }

    /// Initializes `wgpu` asynchronously with the procedural atlas;
    /// required on web, usable anywhere.
    pub async fn new(
        target: impl Into<wgpu::SurfaceTarget<'static>>,
        width: u32,
        height: u32,
        config: RendererConfig,
    ) -> Result<Self, RenderError> {
        let atlas = ProceduralAtlas::generate();
        Self::new_with_atlas(target, width, height, config, &atlas).await
    }

    /// Initializes `wgpu` asynchronously, uploads the supplied mipmapped
    /// `atlas` (procedural or resource-pack), and compiles the 3 pipelines.
    #[allow(clippy::too_many_lines)] // linear GPU setup sequence
    pub async fn new_with_atlas(
        target: impl Into<wgpu::SurfaceTarget<'static>>,
        width: u32,
        height: u32,
        config: RendererConfig,
        atlas: &ProceduralAtlas,
    ) -> Result<Self, RenderError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance
            .create_surface(target)
            .map_err(|e| RenderError::CreateSurface(e.to_string()))?;

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
                apply_limit_buckets: false,
            })
            .await
            .map_err(|_| RenderError::NoAdapter)?;

        let info = adapter.get_info();
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("zc-render-device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::downlevel_webgl2_defaults()
                    .using_resolution(adapter.limits()),
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                memory_hints: wgpu::MemoryHints::Performance,
                trace: wgpu::Trace::Off,
                ..Default::default()
            })
            .await
            .map_err(|e| RenderError::RequestDevice(e.to_string()))?;

        let caps = surface.get_capabilities(&adapter);
        let format = select_surface_format(&caps.formats).ok_or(RenderError::UnsupportedSurface)?;

        let present_mode = if caps.present_modes.contains(&wgpu::PresentMode::Fifo) {
            wgpu::PresentMode::Fifo
        } else {
            caps.present_modes
                .first()
                .copied()
                .unwrap_or(wgpu::PresentMode::Fifo)
        };
        let alpha_mode = caps
            .alpha_modes
            .first()
            .copied()
            .unwrap_or(wgpu::CompositeAlphaMode::Auto);

        let safe_w = width.max(1);
        let safe_h = height.max(1);
        let surface_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: safe_w,
            height: safe_h,
            present_mode,
            desired_maximum_frame_latency: 2,
            alpha_mode,
            view_formats: vec![],
            color_space: wgpu::SurfaceColorSpace::Srgb,
        };
        surface.configure(&device, &surface_config);

        let depth_view = create_depth_view(&device, safe_w, safe_h);

        // Group 0: FrameUniforms
        let frame_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("frame-bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(
                        std::mem::size_of::<FrameUniforms>() as u64
                    ),
                },
                count: None,
            }],
        });

        let frame_uniform_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("frame-uniform-buf"),
            contents: bytemuck::bytes_of(&FrameUniforms::zeroed()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let frame_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("frame-bind-group"),
            layout: &frame_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: frame_uniform_buf.as_entire_binding(),
            }],
        });

        // Group 1: Mipmapped atlas texture (procedural or resource-pack)
        // + crisp-near / trilinear-far sampler.
        let mip_count = atlas.mip_level_count();
        let atlas_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("procedural-atlas"),
            size: wgpu::Extent3d {
                width: atlas.width,
                height: atlas.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: mip_count,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        for mip in atlas.mip_levels() {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &atlas_tex,
                    mip_level: mip.level,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &mip.pixels,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(mip.width * 4),
                    rows_per_image: Some(mip.height),
                },
                wgpu::Extent3d {
                    width: mip.width,
                    height: mip.height,
                    depth_or_array_layers: 1,
                },
            );
        }
        let atlas_view = atlas_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let atlas_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("atlas-mipmapped-sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });

        let atlas_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("atlas-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let atlas_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("atlas-bind-group"),
            layout: &atlas_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&atlas_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&atlas_sampler),
                },
            ],
        });

        // Group 2: Dynamic SectionUniform buffer
        let align = device.limits().min_uniform_buffer_offset_alignment.max(256) as usize;
        let section_slot_stride = std::mem::size_of::<SectionUniform>().div_ceil(align) * align;
        let initial_slots = 512usize;

        let section_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("section-bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(
                        std::mem::size_of::<SectionUniform>() as u64
                    ),
                },
                count: None,
            }],
        });

        let (section_uniform_buf, section_bind_group) = create_section_uniform_resources(
            &device,
            &section_bgl,
            section_slot_stride,
            initial_slots,
        );

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("voxel-pipeline-layout"),
            bind_group_layouts: &[Some(&frame_bgl), Some(&atlas_bgl), Some(&section_bgl)],
            immediate_size: 0,
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("voxel-shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER_SOURCE.into()),
        });

        let opaque_pipeline = create_voxel_pipeline(
            &device,
            &pipeline_layout,
            &shader,
            format,
            "opaque-pipeline",
            "fs_opaque",
            true,
            wgpu::BlendState::REPLACE,
            Some(wgpu::Face::Back),
        );
        let cutout_pipeline = create_voxel_pipeline(
            &device,
            &pipeline_layout,
            &shader,
            format,
            "cutout-pipeline",
            "fs_cutout",
            true,
            wgpu::BlendState::REPLACE,
            Some(wgpu::Face::Back),
        );
        let translucent_pipeline = create_voxel_pipeline(
            &device,
            &pipeline_layout,
            &shader,
            format,
            "translucent-pipeline",
            "fs_translucent",
            false,
            wgpu::BlendState::ALPHA_BLENDING,
            None,
        );

        let hud_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("hud-pipeline-layout"),
            bind_group_layouts: &[Some(&atlas_bgl)],
            immediate_size: 0,
        });
        let hud_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("hud-shader"),
            source: wgpu::ShaderSource::Wgsl(HUD_SHADER_SOURCE.into()),
        });
        let hud_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("hud-pipeline"),
            layout: Some(&hud_layout),
            vertex: wgpu::VertexState {
                module: &hud_shader,
                entry_point: Some("vs_hud"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<HudVertex>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 0,
                            shader_location: 0,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 8,
                            shader_location: 1,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x4,
                            offset: 16,
                            shader_location: 2,
                        },
                    ],
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &hud_shader,
                entry_point: Some("fs_hud"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let hud_vertex_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("hud-vertex-buf"),
            size: (65_536 * std::mem::size_of::<HudVertex>()) as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let entity_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("entity-pipeline-layout"),
            bind_group_layouts: &[Some(&frame_bgl)],
            immediate_size: 0,
        });
        let entity_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("entity-shader"),
            source: wgpu::ShaderSource::Wgsl(ENTITY_SHADER_SOURCE.into()),
        });
        let entity_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("entity-pipeline"),
            layout: Some(&entity_layout),
            vertex: wgpu::VertexState {
                module: &entity_shader,
                entry_point: Some("vs_entity"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<EntityVertex>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x3,
                            offset: 0,
                            shader_location: 0,
                        },
                        wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x4,
                            offset: 12,
                            shader_location: 1,
                        },
                    ],
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &entity_shader,
                entry_point: Some("fs_entity"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let entity_vertex_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("entity-vertex-buf"),
            size: (8192 * std::mem::size_of::<EntityVertex>()) as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let adapter_summary = AdapterSummary {
            name: info.name,
            backend: format!("{:?}", info.backend),
            device_type: format!("{:?}", info.device_type),
            surface_format: format!("{format:?}"),
        };

        Ok(Self {
            surface,
            device,
            queue,
            surface_config,
            depth_view,
            adapter_summary,
            config,
            frame_uniform_buf,
            frame_bind_group,
            atlas_bind_group,
            untinted_tile_mask: atlas.untinted_tile_mask(),
            atlas_tile_pad: atlas.tile_pad() as f32,
            section_bgl,
            section_uniform_buf,
            section_bind_group,
            section_slot_stride,
            section_slot_capacity: initial_slots,
            section_staging: Vec::with_capacity(initial_slots * section_slot_stride),
            section_slots: HashMap::with_capacity(initial_slots),
            hud_pipeline,
            hud_vertex_buf,
            hud_scratch: Vec::with_capacity(256),
            entity_pipeline,
            entity_vertex_buf,
            entity_scratch: Vec::with_capacity(1024),
            opaque_pipeline,
            cutout_pipeline,
            translucent_pipeline,
            bookkeeping: SectionBookkeeping::new(),
            gpu_sections: HashMap::new(),
            visible_plan: VisiblePlan::default(),
            vertex_pack_scratch: Vec::new(),
        })
    }

    /// Returns human-readable GPU adapter/backend information.
    #[must_use]
    pub fn adapter_summary(&self) -> &AdapterSummary {
        &self.adapter_summary
    }

    /// Returns the current fog configuration.
    #[must_use]
    pub const fn config(&self) -> RendererConfig {
        self.config
    }

    /// Updates fog configuration (e.g. after changing loaded radius).
    pub fn set_config(&mut self, config: RendererConfig) {
        self.config = config;
    }

    /// Current surface dimensions `(width, height)` in pixels.
    #[must_use]
    pub const fn size(&self) -> (u32, u32) {
        (self.surface_config.width, self.surface_config.height)
    }

    /// Returns `true` if a non-empty GPU section buffer is currently uploaded at `pos`.
    #[must_use]
    pub fn contains_section(&self, pos: SectionPos) -> bool {
        self.bookkeeping.get(pos).is_some()
    }

    /// Reconfigures swapchain surface and depth buffer after a window resize.
    /// Zero-sized (minimized) sizes are safely ignored until restored.
    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        if width == self.surface_config.width && height == self.surface_config.height {
            return;
        }
        self.surface_config.width = width;
        self.surface_config.height = height;
        self.surface.configure(&self.device, &self.surface_config);
        self.depth_view = create_depth_view(&self.device, width, height);
    }

    /// Uploads or replaces a section's non-empty layers on the GPU.
    ///
    /// Empty sections remove any prior entry and allocate zero GPU buffers.
    /// When replacing an existing section, layer buffers whose capacity fits
    /// the updated mesh (without exceeding 2× the needed size) are updated
    /// in-place via `queue.write_buffer` to avoid GPU allocation churn.
    pub fn upload_section(&mut self, mesh: &SectionMesh) {
        let kept = self.bookkeeping.upsert(mesh);
        if !kept {
            self.gpu_sections.remove(&mesh.pos);
            return;
        }

        let prev = self.gpu_sections.remove(&mesh.pos);
        let (prev_op, prev_cu, prev_tr, prev_fl) = match prev {
            Some(p) => (p.opaque, p.cutout, p.translucent, p.fluid),
            None => (None, None, None, None),
        };

        let buffers = GpuSectionBuffers {
            opaque: upload_or_reuse_layer(
                &self.device,
                &self.queue,
                prev_op,
                &mesh.opaque,
                &mut self.vertex_pack_scratch,
                "sec-opaque",
            ),
            cutout: upload_or_reuse_layer(
                &self.device,
                &self.queue,
                prev_cu,
                &mesh.cutout,
                &mut self.vertex_pack_scratch,
                "sec-cutout",
            ),
            translucent: upload_or_reuse_layer(
                &self.device,
                &self.queue,
                prev_tr,
                &mesh.translucent,
                &mut self.vertex_pack_scratch,
                "sec-translucent",
            ),
            fluid: upload_or_reuse_layer(
                &self.device,
                &self.queue,
                prev_fl,
                &mesh.fluid,
                &mut self.vertex_pack_scratch,
                "sec-fluid",
            ),
        };
        self.gpu_sections.insert(mesh.pos, buffers);
    }

    /// Removes a section's GPU buffers if loaded.
    pub fn remove_section(&mut self, pos: SectionPos) {
        self.bookkeeping.remove(pos);
        self.gpu_sections.remove(&pos);
    }

    /// Drops all uploaded section buffers (e.g. before regenerating with a new seed).
    pub fn clear_sections(&mut self) {
        self.bookkeeping.clear();
        self.gpu_sections.clear();
    }

    /// Returns aggregate geometry stats across all uploaded sections.
    #[must_use]
    pub const fn geometry_stats(&self) -> WorldGeometryStats {
        self.bookkeeping.stats()
    }

    /// Renders one frame to the swapchain surface and returns draw statistics.
    pub fn render_frame(
        &mut self,
        camera: &Camera,
        day_factor: f32,
    ) -> Result<FrameStats, RenderError> {
        self.render_frame_with_hud(camera, day_factor, None)
    }

    /// Renders one frame plus an optional screen-space HUD (crosshair and
    /// hotbar) drawn after the world with depth testing disabled.
    pub fn render_frame_with_hud(
        &mut self,
        camera: &Camera,
        day_factor: f32,
        hud: Option<&HudState>,
    ) -> Result<FrameStats, RenderError> {
        self.render_frame_full(camera, day_factor, hud, &[])
    }

    /// Renders world + entity boxes + optional HUD.
    pub fn render_frame_full(
        &mut self,
        camera: &Camera,
        day_factor: f32,
        hud: Option<&HudState>,
        entities: &[EntityBox],
    ) -> Result<FrameStats, RenderError> {
        self.render_frame_ui(camera, day_factor, hud, entities, &[])
    }

    /// Renders world + entities + HUD + caller-built UI vertices
    /// (menus/inventory/text from `zc-ui`, converted by the host).
    pub fn render_frame_ui(
        &mut self,
        camera: &Camera,
        day_factor: f32,
        hud: Option<&HudState>,
        entities: &[EntityBox],
        ui_vertices: &[HudVertex],
    ) -> Result<FrameStats, RenderError> {
        if self.surface_config.width == 0 || self.surface_config.height == 0 {
            return Ok(FrameStats::default());
        }

        let (output, suboptimal) = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(tex) => (tex, false),
            wgpu::CurrentSurfaceTexture::Suboptimal(tex) => (tex, true),
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.surface_config);
                return Ok(FrameStats::default());
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => {
                return Ok(FrameStats::default());
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                return Err(RenderError::Surface(
                    "surface validation error while acquiring frame".to_owned(),
                ));
            }
        };

        let color_view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("frame-encoder"),
            });
        let stats = self.encode_scene_pass(
            &mut encoder,
            &color_view,
            camera,
            day_factor,
            hud,
            entities,
            ui_vertices,
        );
        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(output);
        if suboptimal {
            self.surface.configure(&self.device, &self.surface_config);
        }
        Ok(stats)
    }

    /// Renders the current view into an on-demand offscreen texture, copies it
    /// to a CPU-readable staging buffer, strips row padding, and writes binary
    /// P6 PPM to `path`.
    pub fn save_screenshot_ppm(
        &mut self,
        path: &Path,
        camera: &Camera,
        day_factor: f32,
    ) -> Result<(), RenderError> {
        let width = self.surface_config.width.max(1);
        let height = self.surface_config.height.max(1);
        let format = self.surface_config.format;
        let is_bgra = match format {
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb => true,
            wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Rgba8UnormSrgb => false,
            other => {
                return Err(RenderError::Surface(format!(
                    "screenshot readback requires an 8-bit RGBA/BGRA surface format, got {other:?}"
                )));
            }
        };

        let target_tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("screenshot-target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let target_view = target_tex.create_view(&wgpu::TextureViewDescriptor::default());

        let bytes_per_row = padded_bytes_per_row(width);
        let buf_size = u64::from(bytes_per_row) * u64::from(height);
        let readback_buf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("screenshot-readback"),
            size: buf_size,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("screenshot-encoder"),
            });
        let _ = self.encode_scene_pass(
            &mut encoder,
            &target_view,
            camera,
            day_factor,
            None,
            &[],
            &[],
        );
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &target_tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &readback_buf,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit(std::iter::once(encoder.finish()));

        let slice = readback_buf.slice(..);
        let (tx, rx) = mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |res| {
            let _ = tx.send(res);
        });
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|e| RenderError::ScreenshotMap(e.to_string()))?;
        rx.recv()
            .map_err(|e| RenderError::ScreenshotMap(e.to_string()))?
            .map_err(|e| RenderError::ScreenshotMap(e.to_string()))?;

        let data = slice
            .get_mapped_range()
            .map_err(|e| RenderError::ScreenshotMap(e.to_string()))?;
        let write_res = write_ppm_p6(path, width, height, &data, bytes_per_row, is_bgra);
        drop(data);
        readback_buf.unmap();

        write_res.map_err(RenderError::ScreenshotIo)
    }

    #[allow(clippy::too_many_lines, clippy::too_many_arguments)] // one render pass, pipeline phases
    fn encode_scene_pass(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        color_view: &wgpu::TextureView,
        camera: &Camera,
        day_factor: f32,
        hud: Option<&HudState>,
        entities: &[EntityBox],
        ui_vertices: &[HudVertex],
    ) -> FrameStats {
        let aspect = self.surface_config.width as f32 / self.surface_config.height as f32;
        let vp = camera.view_projection(aspect);
        let frustum = Frustum::from_view_proj(vp);
        let sky = sky_color_for_day_factor(day_factor);
        let clamped_day = if day_factor.is_finite() {
            day_factor.clamp(0.0, 1.0)
        } else {
            1.0
        };

        let frame_u = FrameUniforms {
            view_proj: vp.to_cols_array_2d(),
            camera_pos: [
                camera.position.x,
                camera.position.y,
                camera.position.z,
                clamped_day,
            ],
            sky_color: [sky[0], sky[1], sky[2], self.config.fog_start],
            fog_params: [
                self.config.fog_end,
                ATLAS_COLS as f32,
                ATLAS_ROWS as f32,
                self.atlas_tile_pad,
            ],
            atlas_params: {
                let mut words = [[0u32; 4]; 8];
                for (i, chunk) in words.iter_mut().enumerate() {
                    for (j, word) in chunk.iter_mut().enumerate() {
                        let mask = self.untinted_tile_mask[i * 2 + j / 2];
                        *word = if j % 2 == 0 {
                            mask as u32
                        } else {
                            (mask >> 32) as u32
                        };
                    }
                }
                words
            },
        };
        self.queue
            .write_buffer(&self.frame_uniform_buf, 0, bytemuck::bytes_of(&frame_u));

        self.bookkeeping
            .build_visible_plan(&frustum, camera.position, &mut self.visible_plan);

        let visible_count = self.visible_plan.front_to_back.len();
        if visible_count > self.section_slot_capacity {
            let new_cap = visible_count.next_power_of_two().max(512);
            let (buf, bg) = create_section_uniform_resources(
                &self.device,
                &self.section_bgl,
                self.section_slot_stride,
                new_cap,
            );
            self.section_uniform_buf = buf;
            self.section_bind_group = bg;
            self.section_slot_capacity = new_cap;
        }

        // Pack visible section origins into the reused staging buffer once per frame
        // (zero per-frame heap allocations after warm-up).
        let required_bytes = visible_count * self.section_slot_stride;
        self.section_staging.resize(required_bytes, 0);
        self.section_slots.clear();
        let has_alpha = !self.visible_plan.back_to_front_alpha.is_empty();
        for (slot_idx, &(pos, _)) in self.visible_plan.front_to_back.iter().enumerate() {
            let min_p = pos.min_block_pos();
            let u = SectionUniform {
                origin: [min_p.x as f32, min_p.y as f32, min_p.z as f32, 0.0],
            };
            let byte_offset = slot_idx * self.section_slot_stride;
            let bytes = bytemuck::bytes_of(&u);
            self.section_staging[byte_offset..byte_offset + bytes.len()].copy_from_slice(bytes);
            if has_alpha {
                if let Ok(off_u32) = u32::try_from(byte_offset) {
                    self.section_slots.insert(pos, off_u32);
                }
            }
        }
        if required_bytes > 0 {
            self.queue.write_buffer(
                &self.section_uniform_buf,
                0,
                &self.section_staging[..required_bytes],
            );
        }

        let mut stats = FrameStats {
            draw_calls_issued: 0,
            draw_calls_culled: self.visible_plan.culled_draw_calls,
            sections_drawn: visible_count,
            sections_culled: self.visible_plan.culled_sections,
            triangles: 0,
        };

        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("voxel-main-pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: color_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: f64::from(sky[0]),
                        g: f64::from(sky[1]),
                        b: f64::from(sky[2]),
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

        pass.set_bind_group(0, &self.frame_bind_group, &[]);
        pass.set_bind_group(1, &self.atlas_bind_group, &[]);

        // Pass 1: Opaque (front-to-back, depth write on, direct slot index)
        pass.set_pipeline(&self.opaque_pipeline);
        for (slot_idx, &(pos, _)) in self.visible_plan.front_to_back.iter().enumerate() {
            if let Some(sec) = self.gpu_sections.get(&pos) {
                if let Some(layer) = &sec.opaque {
                    if let Ok(dyn_off) = u32::try_from(slot_idx * self.section_slot_stride) {
                        pass.set_bind_group(2, &self.section_bind_group, &[dyn_off]);
                        draw_layer(&mut pass, layer, &mut stats);
                    }
                }
            }
        }

        // Pass 2: Cutout (front-to-back, alpha-test discard, depth write on, direct slot index)
        pass.set_pipeline(&self.cutout_pipeline);
        for (slot_idx, &(pos, _)) in self.visible_plan.front_to_back.iter().enumerate() {
            if let Some(sec) = self.gpu_sections.get(&pos) {
                if let Some(layer) = &sec.cutout {
                    if let Ok(dyn_off) = u32::try_from(slot_idx * self.section_slot_stride) {
                        pass.set_bind_group(2, &self.section_bind_group, &[dyn_off]);
                        draw_layer(&mut pass, layer, &mut stats);
                    }
                }
            }
        }

        // Pass 3: Translucent + Fluid (back-to-front, depth write off, alpha blend)
        pass.set_pipeline(&self.translucent_pipeline);
        for &(pos, _) in &self.visible_plan.back_to_front_alpha {
            if let (Some(sec), Some(&dyn_off)) =
                (self.gpu_sections.get(&pos), self.section_slots.get(&pos))
            {
                pass.set_bind_group(2, &self.section_bind_group, &[dyn_off]);
                if let Some(layer) = &sec.translucent {
                    draw_layer(&mut pass, layer, &mut stats);
                }
                if let Some(layer) = &sec.fluid {
                    draw_layer(&mut pass, layer, &mut stats);
                }
            }
        }

        // Pass 3.5: Entity boxes (depth-tested, depth write on).
        if !entities.is_empty() {
            build_entity_vertices(entities, &mut self.entity_scratch);
            let max_verts = 8192;
            if self.entity_scratch.len() > max_verts {
                self.entity_scratch.truncate(max_verts - max_verts % 36);
            }
            if !self.entity_scratch.is_empty() {
                let bytes = bytemuck::cast_slice(&self.entity_scratch);
                self.queue.write_buffer(&self.entity_vertex_buf, 0, bytes);
                pass.set_pipeline(&self.entity_pipeline);
                pass.set_bind_group(0, &self.frame_bind_group, &[]);
                pass.set_vertex_buffer(0, self.entity_vertex_buf.slice(..));
                let count = u32::try_from(self.entity_scratch.len()).unwrap_or(0);
                pass.draw(0..count, 0..1);
                stats.draw_calls_issued += 1;
                stats.triangles += u64::from(count / 3);
            }
        }

        // Pass 4: HUD (crosshair + hotbar) + UI overlay vertices,
        // depth always-pass, alpha blend.
        if hud.is_some() || !ui_vertices.is_empty() {
            self.hud_scratch.clear();
            if let Some(hud) = hud {
                build_hud_vertices(
                    self.surface_config.width,
                    self.surface_config.height,
                    hud,
                    &mut self.hud_scratch,
                );
            }
            let capacity = 65_536_usize;
            let room = capacity.saturating_sub(self.hud_scratch.len());
            self.hud_scratch
                .extend_from_slice(&ui_vertices[..ui_vertices.len().min(room)]);
            if !self.hud_scratch.is_empty() {
                let bytes = bytemuck::cast_slice(&self.hud_scratch);
                self.queue.write_buffer(&self.hud_vertex_buf, 0, bytes);
                pass.set_pipeline(&self.hud_pipeline);
                pass.set_bind_group(0, &self.atlas_bind_group, &[]);
                pass.set_vertex_buffer(0, self.hud_vertex_buf.slice(..));
                let count = u32::try_from(self.hud_scratch.len()).unwrap_or(0);
                pass.draw(0..count, 0..1);
                stats.draw_calls_issued += 1;
                stats.triangles += u64::from(count / 3);
            }
        }

        stats
    }
}

fn select_surface_format(formats: &[wgpu::TextureFormat]) -> Option<wgpu::TextureFormat> {
    const PREFERRED: [wgpu::TextureFormat; 4] = [
        wgpu::TextureFormat::Bgra8UnormSrgb,
        wgpu::TextureFormat::Rgba8UnormSrgb,
        wgpu::TextureFormat::Bgra8Unorm,
        wgpu::TextureFormat::Rgba8Unorm,
    ];
    for candidate in PREFERRED {
        if formats.contains(&candidate) {
            return Some(candidate);
        }
    }
    formats
        .iter()
        .copied()
        .find(wgpu::TextureFormat::has_srgb_suffix)
        .or_else(|| formats.first().copied())
}

fn draw_layer<'a>(
    pass: &mut wgpu::RenderPass<'a>,
    layer: &'a GpuLayerBuffer,
    stats: &mut FrameStats,
) {
    pass.set_vertex_buffer(0, layer.vertex_buffer.slice(..));
    pass.set_index_buffer(layer.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
    pass.draw_indexed(0..layer.index_count, 0, 0..1);
    stats.draw_calls_issued += 1;
    stats.triangles += u64::from(layer.index_count / 3);
}

fn upload_or_reuse_layer(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    previous: Option<GpuLayerBuffer>,
    mesh: &LayerMesh,
    scratch: &mut Vec<u8>,
    label: &str,
) -> Option<GpuLayerBuffer> {
    if mesh.is_empty() {
        return None;
    }
    scratch.clear();
    scratch.reserve(mesh.vertices.len() * Vertex::STRIDE);
    for v in &mesh.vertices {
        scratch.extend_from_slice(&v.to_le_bytes());
    }
    let index_bytes: &[u8] = bytemuck::cast_slice(&mesh.indices);
    let index_count = u32::try_from(mesh.indices.len()).unwrap_or(u32::MAX);

    if let Some(mut prev) = previous {
        let v_fits = scratch.len() <= prev.vertex_capacity
            && prev.vertex_capacity <= scratch.len().saturating_mul(2);
        let i_fits = index_bytes.len() <= prev.index_capacity
            && prev.index_capacity <= index_bytes.len().saturating_mul(2);
        if v_fits && i_fits {
            queue.write_buffer(&prev.vertex_buffer, 0, scratch);
            queue.write_buffer(&prev.index_buffer, 0, index_bytes);
            prev.index_count = index_count;
            return Some(prev);
        }
    }

    let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(label),
        contents: scratch,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
    });
    let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some(label),
        contents: index_bytes,
        usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
    });
    Some(GpuLayerBuffer {
        vertex_buffer,
        index_buffer,
        vertex_capacity: scratch.len(),
        index_capacity: index_bytes.len(),
        index_count,
    })
}

fn create_depth_view(device: &wgpu::Device, width: u32, height: u32) -> wgpu::TextureView {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("depth-buffer"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: DEPTH_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    tex.create_view(&wgpu::TextureViewDescriptor::default())
}

fn create_section_uniform_resources(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    slot_stride: usize,
    slot_capacity: usize,
) -> (wgpu::Buffer, wgpu::BindGroup) {
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("section-dynamic-uniform-buf"),
        size: (slot_stride * slot_capacity) as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("section-dynamic-bind-group"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &buffer,
                offset: 0,
                size: wgpu::BufferSize::new(std::mem::size_of::<SectionUniform>() as u64),
            }),
        }],
    });
    (buffer, bind_group)
}

#[allow(clippy::too_many_arguments)]
fn create_voxel_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
    color_format: wgpu::TextureFormat,
    label: &str,
    fs_entry: &str,
    depth_write_enabled: bool,
    blend: wgpu::BlendState,
    cull_mode: Option<wgpu::Face>,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            buffers: &[Some(vertex_buffer_layout())],
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(fs_entry),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: color_format,
                blend: Some(blend),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode,
            unclipped_depth: false,
            polygon_mode: wgpu::PolygonMode::Fill,
            conservative: false,
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(depth_write_enabled),
            depth_compare: Some(wgpu::CompareFunction::LessEqual),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState {
            count: 1,
            mask: !0,
            alpha_to_coverage_enabled: false,
        },
        multiview_mask: None,
        cache: None,
    })
}
