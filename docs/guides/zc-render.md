# Library Guide: `zc-render`

## 1. Purpose and Non-Goals

`zc-render` is the `wgpu`-based voxel renderer for ZaCraftntion (R4a: first picture). It owns:
- `wgpu` instance/surface/adapter/device setup, depth buffer (`Depth32Float`), and resize/surface-loss recovery (`Renderer`, `RendererConfig`, `AdapterSummary`, `RenderError`).
- Exact 28-byte vertex layout matching `zc-meshing`'s `Vertex` contract (`VERTEX_ATTRIBUTES`, `vertex_buffer_layout`).
- Procedural in-code 28-tile texture atlas (`ProceduralAtlas`, `16×16` tiles with `1`-px extruded borders packed into an `8×4` grid of `18×18` cells = `144×72` RGBA8).
- Three render pipelines executed in a single render pass: `Opaque` (depth write on), `Cutout` (alpha-test `discard`, depth write on), and `Translucent` + `Fluid` (depth write off, alpha blend, back-to-front sorted).
- WGSL shader (`SHADER_SOURCE`) with directional face shading, AO curve, day/night sky light + warm block light, emissive boost, tint channels, and sky-matched distance fog.
- Right-handed Y-up fly camera (`Camera`, `CameraInput`), Gribb-Hartmann 6-plane frustum culling (`Frustum`, `SectionAabb`), and CPU-side section bookkeeping (`SectionBookkeeping`, `VisiblePlan`, `WorldGeometryStats`, `FrameStats`).
- On-demand binary P6 PPM screenshot readback (`Renderer::save_screenshot_ppm`, `encode_ppm_p6`, `padded_bytes_per_row`).
- Hand-parsed CLI arguments (`ViewerArgs`, `CliError`) for `examples/viewer.rs`.

`zc-render` deliberately does **not** own:
- World truth, chunk storage, or dirty tracking (`zc-world`).
- Terrain generation (`zc-terrain`) or light propagation (`zc-lighting`) — those are dev-dependencies of `examples/viewer.rs` only, never runtime dependencies of `zc-render`.
- Physics, collision, block breaking/placing, HUD text rendering, entities, audio, or Replay Studio (`zc-physics`, `zc-sim`, `zc-game`, `zc-replay`).
- Shadow maps, animated water UVs, biome tint palettes, or post-processing bloom/tone-mapping (deferred to later stages).

## 2. Dependencies

### Internal Runtime Crate Dependencies
- `zc-meshing` — `Vertex`, `LayerMesh`, `LayerStats`, `SectionMesh`, `tiles::*`, `BUILTIN_TILE_COUNT`.
- `zc-world` — `SectionPos`, `SECTION_SIZE`.
- `zc-registry` — workspace contract alignment.

### External Runtime Dependencies (Pinned Exact Versions)
| Crate | Version | Licence | Role & Maintenance Notes |
|---|---|---|---|
| `wgpu` | `=31.0.1` | MIT OR Apache-2.0 | Portable GPU API (D3D12, Vulkan, Metal, WebGPU) and WGSL shaders. Actively maintained by `gfx-rs`. |
| `glam` | `=0.34.4` | MIT OR Apache-2.0 | `Vec3`, `Vec4`, `Mat4` math for camera and frustum culling (locked by `ARCHITECTURE.md`). |
| `bytemuck` | `=1.25.2` (`derive`) | Zlib OR Apache-2.0 OR MIT | Zero-copy `&[u8]` uniform and `u32` index slice casting under `#![forbid(unsafe_code)]`. |
| `pollster` | `=1.0.3` | MIT OR Apache-2.0 | Minimal single-thread `block_on` for adapter/device creation and screenshot map readback. |

### Dev-Dependencies (Tests & `examples/viewer.rs` Only)
- `winit = "=0.30.13"` (Apache-2.0) — windowing and input loop for `examples/viewer.rs` (`raw-window-handle` 0.6 unified with `wgpu 31.0.1`).
- `naga = "=31.0.1"` (`wgsl-in`, MIT OR Apache-2.0) — offline WGSL parsing and validation in `cargo test` (same crate version already pulled in by `wgpu 31.0.1`).
- `zc-lighting`, `zc-terrain` — used solely by `examples/viewer.rs`.

### Safety & Lints
- `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`.

## 3. Concepts and Invariants

### Coordinate System & Vertex Contract
- Right-handed, Y-up (`+X` East, `+Y` Up, `+Z` South), 1 unit = 1 block.
- Vertex buffer layout matches `zc_meshing::Vertex` (28 bytes, alignment 4):
  - `@location(0)` `position`: `Float32x3` at offset `0` (section-local `[0, 16]`)
  - `@location(1)` `uv`: `Float32x2` at offset `12` (tile-local `[0, 1]`, `v = 0` top)
  - `@location(2)` `packed_meta`: `Uint32` at offset `20` (`tile_id = m & 0xFFFF`, `face_dir = (m >> 16) & 0xFF`, `flags = (m >> 24) & 0xFF`)
  - `@location(3)` `lighting`: `Uint8x4` (`vec4<u32>` in WGSL) at offset `24` (`x = ao 0..=3`, `y = sky_light 0..=255`, `z = block_light 0..=255`, `w = 0`)
- Section world origin `(pos.x * 16, MIN_Y + pos.y * 16, pos.z * 16)` is added in `vs_main` via a single dynamic uniform buffer (`@group(2) @binding(0)`), requiring zero push-constant extensions.

### Pipeline & Pass Table
Single `RenderPass` per frame clearing colour to `sky_color_for_day_factor(day_factor)` and `Depth32Float` to `1.0`, MSAA disabled (`sample_count = 1`), `PresentMode::Fifo`:

| Pass | Layers | Entry Point | Depth Write | Depth Compare | Blend | Cull Mode | Sort Order |
|---:|---|---|---|---|---|---|---|
| 1 | `Opaque` | `fs_opaque` | On | `LessEqual` | `REPLACE` | `Ccw`, `Back` | Front-to-back |
| 2 | `Cutout` | `fs_cutout` | On (`discard` if `a < 0.5`) | `LessEqual` | `REPLACE` | `Ccw`, `Back` | Front-to-back |
| 3 | `Translucent`, `Fluid` | `fs_translucent` | Off | `LessEqual` | `ALPHA_BLENDING` | `Ccw`, `None` | Back-to-front |

### Procedural Atlas & UV Mapping
- 28 tiles (`0..=27`) matching `zc_meshing::tiles::*`, `16×16` pixels each, packed into `8×4` cells (`18×18` with 1-pixel extruded border padding -> `144×72` `Rgba8UnormSrgb`, `mip_level_count = 1`, `FilterMode::Nearest`, `ClampToEdge`).
- No mipmaps in R4a: crisp up-close voxel pixels and zero alpha-cutout thinning on leaves, with mild distance shimmering on high-frequency tiles while moving.

### WGSL Lighting & Fog Formula
- `face_shade`: `Up = 1.00`, `Down = 0.50`, `South/North = 0.80`, `East/West = 0.65`.
- `ao_curve = 0.45 + 0.55 * clamp(ao / 3.0, 0.0, 1.0)`.
- `c(x) = x * (0.25 + 0.75 * x)` applied to `sky_light / 255.0` and `block_light / 255.0`.
- `sky_rgb = c(sky) * mix(vec3(0.14, 0.19, 0.34), vec3(1.00, 0.99, 0.96), day_factor)`.
- `blk_rgb = c(block) * vec3(1.00, 0.74, 0.42)`.
- Non-emissive: `lit_rgb = (max(sky_rgb, blk_rgb) + vec3(0.03, 0.035, 0.05)) * (face_shade * ao_curve)`.
- Emissive (`(flags & 0x10) != 0`): `lit_rgb = vec3(0.95 + 0.05 * face_shade)`.
- Tints (`flags & 0x0F`): `1` Grass `(0.48, 0.78, 0.30)`, `2` Foliage `(0.36, 0.68, 0.24)`, `3` Water `(0.22, 0.54, 0.88)`.
- Distance fog: smoothstep `[fog_start, fog_end]` toward `sky_color`.

## 4. Public API Reference

### Constants & Free Functions
```rust
pub const SHADER_SOURCE: &str;
pub const DEPTH_FORMAT: wgpu::TextureFormat; // Depth32Float
pub const VERTEX_ATTRIBUTES: [wgpu::VertexAttribute; 4];
pub const fn vertex_buffer_layout() -> wgpu::VertexBufferLayout<'static>;
pub fn sky_color_for_day_factor(day_factor: f32) -> [f32; 3];

pub const TILE_SIZE: u32 = 16;
pub const TILE_PAD: u32 = 1;
pub const CELL_SIZE: u32 = 18;
pub const ATLAS_COLS: u32 = 8;
pub const ATLAS_ROWS: u32 = 4;
pub const ATLAS_WIDTH: u32 = 144;
pub const ATLAS_HEIGHT: u32 = 72;

pub const MAX_PITCH_RAD: f32;
pub const MIN_FLY_SPEED: f32 = 2.0;
pub const MAX_FLY_SPEED: f32 = 80.0;
pub const DEFAULT_FLY_SPEED: f32 = 16.0;
pub const SPRINT_MULTIPLIER: f32 = 2.5;

pub const DEFAULT_SEED: u64 = 0x5A43_5232_2026_0001;
pub const DEFAULT_RADIUS: u32 = 3;
pub const DEFAULT_WIDTH: u32 = 1280;
pub const DEFAULT_HEIGHT: u32 = 720;

pub const fn padded_bytes_per_row(width: u32) -> u32;
pub fn encode_ppm_p6(width: u32, height: u32, padded_bytes: &[u8], bytes_per_row: u32, is_bgra: bool) -> Vec<u8>;
pub fn write_ppm_p6(path: &Path, width: u32, height: u32, padded_bytes: &[u8], bytes_per_row: u32, is_bgra: bool) -> io::Result<()>;
```

### Core Types
```rust
pub struct ProceduralAtlas { pub width: u32, pub height: u32, pub tile_count: usize, pub pixels: Vec<u8> }
impl ProceduralAtlas {
    pub fn generate() -> Self;
    pub fn tile_pixel(&self, tile_id: u16, tx: u32, ty: u32) -> [u8; 4];
}

pub struct Camera { pub position: Vec3, pub yaw: f32, pub pitch: f32, pub fov_y: f32, pub near: f32, pub far: f32, pub speed: f32 }
impl Camera {
    pub fn new(position: Vec3, yaw: f32, pitch: f32) -> Self;
    pub fn forward(&self) -> Vec3;
    pub fn forward_xz(&self) -> Vec3;
    pub fn right(&self) -> Vec3;
    pub fn rotate(&mut self, delta_yaw: f32, delta_pitch: f32);
    pub fn adjust_speed(&mut self, scroll_steps: f32);
    pub fn apply_input(&mut self, input: &CameraInput, dt: f32);
    pub fn view_matrix(&self) -> Mat4;
    pub fn projection_matrix(&self, aspect: f32) -> Mat4;
    pub fn view_projection(&self, aspect: f32) -> Mat4;
    pub fn frustum(&self, aspect: f32) -> Frustum;
}

pub struct CameraInput { pub forward: bool, pub backward: bool, pub left: bool, pub right: bool, pub up: bool, pub down: bool, pub sprint: bool }
pub struct SectionAabb { pub min: Vec3, pub max: Vec3 }
pub struct FrustumPlane { pub normal: Vec3, pub d: f32 }
pub struct Frustum { pub planes: [FrustumPlane; 6] }
impl Frustum {
    pub fn from_view_proj(vp: Mat4) -> Self;
    pub fn intersects_aabb(&self, aabb: SectionAabb) -> bool;
}

pub struct SectionMeta { /* pos, aabb, opaque/cutout/translucent/fluid LayerStats, vertex_bytes, index_bytes */ }
pub struct WorldGeometryStats { /* sections, layer quads, total_vertices/indices, vertex_bytes/index_bytes */ }
pub struct VisiblePlan { pub front_to_back: Vec<(SectionPos, f32)>, pub back_to_front_alpha: Vec<(SectionPos, f32)>, pub culled_sections: usize, pub culled_draw_calls: u32 }
pub struct SectionBookkeeping { /* private */ }
impl SectionBookkeeping {
    pub fn new() -> Self;
    pub fn upsert(&mut self, mesh: &SectionMesh) -> bool;
    pub fn remove(&mut self, pos: SectionPos) -> bool;
    pub fn clear(&mut self);
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn get(&self, pos: SectionPos) -> Option<&SectionMeta>;
    pub const fn stats(&self) -> WorldGeometryStats;
    pub fn build_visible_plan(&self, frustum: &Frustum, camera_pos: Vec3, plan: &mut VisiblePlan);
}

pub struct RendererConfig { pub fog_start: f32, pub fog_end: f32 }
pub struct AdapterSummary { pub name: String, pub backend: String, pub device_type: String, pub surface_format: String }
pub struct FrameStats { pub draw_calls_issued: u32, pub draw_calls_culled: u32, pub sections_drawn: usize, pub sections_culled: usize, pub triangles: u64 }
pub enum RenderError { CreateSurface(String), NoAdapter, RequestDevice(String), UnsupportedSurface, Surface(String), ScreenshotMap(String), ScreenshotIo(std::io::Error) }

pub struct Renderer { /* private */ }
impl Renderer {
    pub fn new_blocking(target: impl Into<wgpu::SurfaceTarget<'static>>, width: u32, height: u32, config: RendererConfig) -> Result<Self, RenderError>;
    pub fn adapter_summary(&self) -> &AdapterSummary;
    pub fn set_config(&mut self, config: RendererConfig);
    pub const fn size(&self) -> (u32, u32);
    pub fn resize(&mut self, width: u32, height: u32);
    pub fn upload_section(&mut self, mesh: &SectionMesh);
    pub fn remove_section(&mut self, pos: SectionPos);
    pub fn clear_sections(&mut self);
    pub const fn geometry_stats(&self) -> WorldGeometryStats;
    pub fn render_frame(&mut self, camera: &Camera, day_factor: f32) -> Result<FrameStats, RenderError>;
    pub fn save_screenshot_ppm(&mut self, path: &Path, camera: &Camera, day_factor: f32) -> Result<(), RenderError>;
}

pub struct ViewerArgs { pub seed: u64, pub radius: u32, pub width: u32, pub height: u32, pub show_help: bool }
pub struct CliError { pub message: String }
```

### Owner Run Command & Controls (`examples/viewer.rs`)
```powershell
cargo run --release -p zc-render --example viewer
```
Optional flags: `--seed <u64>`, `--radius <1..=6>` (default `3` = 7×7 chunks; try `--radius 2` if FPS is low), `--width <u32>`, `--height <u32>`.

- **Left-drag mouse:** Look around (pitch clamped to `±89°`)
- **`W / A / S / D`:** Fly horizontally
- **`Space / E`:** Fly up
- **`Q / C / Left Control`:** Fly down
- **`Left Shift`:** Sprint (`2.5×`)
- **Mouse wheel:** Adjust fly speed (`2..=80` blocks/s)
- **`T`:** Smoothly toggle Day / Night
- **`R`:** Regenerate world with `seed + 1` and rebuild GPU buffers
- **`P`:** Save `screenshot.ppm` (binary P6) in the current working directory and print its path
- **`F`:** Print immediate frame/draw stats to console
- **`Esc`:** Quit cleanly

## 5. Data Layout and Memory

- **Per-quad GPU geometry:** `4 × 28 = 112` vertex bytes + `6 × 4 = 24` index bytes = `136` bytes/quad.
- **Procedural atlas:** `144 × 72 × 4 = 41,472` bytes (~40.5 KiB).
- **Dynamic section uniform buffer:** `256` bytes/slot (aligned to `min_uniform_buffer_offset_alignment`), initially `512` slots (`128` KiB), doubling automatically if visible section count exceeds capacity.
- **Hot-path rules:** `VisiblePlan` and `section_staging` buffers are reused across frames. Per-frame CPU work is `O(N)` frustum culling + `O(V log V)` distance sorting over `V` visible sections.

## 6. Errors and Edge Cases

- **No GPU / driver error:** `Renderer::new_blocking` returns `Err(RenderError::NoAdapter | RequestDevice | CreateSurface | UnsupportedSurface)` with a human-readable diagnostic; `viewer.rs` prints it and exits non-zero without panicking.
- **Resize / minimize:** Zero-width or zero-height resize events are ignored safely; `SurfaceError::Lost | Outdated` triggers `surface.configure` automatically.
- **Empty sections:** `upload_section` drops any prior GPU buffers for `mesh.pos` and allocates nothing.

## 7. Testing

CPU-side test suite in `crates/zc-render/tests/render_tests.rs` (**8 tests, all passing** without a GPU):
1. `test_01_vertex_layout_matches_meshing_contract` — verifies 28-byte stride, offsets `0/12/20/24`, formats, and little-endian byte packing.
2. `test_02_camera_movement_pitch_clamp_and_matrices` — verifies forward/right basis, `±89°` pitch clamp, sprint movement, and finite matrices (including degenerate aspect).
3. `test_03_frustum_culling_front_back_and_edges` — verifies in-front drawn, containing kept, behind/side culled, near-plane straddling kept conservatively.
4. `test_04_procedural_atlas_dimensions_and_tile_patterns` — verifies `144×72` dimensions, 28 tiles, leaf alpha=0 cutout holes, mostly-transparent glass interior, bright glowstone, and green-over-dirt grass side.
5. `test_05_wgsl_shader_parses_and_validates_with_naga` — checks documented WGSL bindings/attributes and runs full `naga 31.0.1` parse + validation.
6. `test_06_cli_arg_parsing_and_clamping` — verifies defaults, hex/dec seed, radius clamping `1..=6`, `--help`, and error messages with usage text.
7. `test_07_section_bookkeeping_and_visible_plan` — verifies empty skip, upload/replace/remove byte accounting, frustum culling counts, and front-to-back vs back-to-front ordering.
8. `test_08_ppm_p6_encoder_padding_and_bgra_swizzle` — verifies 256-byte row-padding stripping, BGRA→RGB swizzle, P6 header, and sky colour interpolation.

## 8. Known Limits and Extension Points

- **Known limits (R4a):** No shadows, no mipmaps (mild distant shimmering on leaves/gravel), no animated water, no block interaction or collision, static world per seed until `R`, no HUD text overlay.
- **What `zc-game` may rely on:**
  - `Renderer` is decoupled from `winit` (accepts any `wgpu::SurfaceTarget<'static>`).
  - `upload_section` / `remove_section` / `clear_sections` support incremental dirty-section streaming from `World::consume_dirty()`.
  - `SectionBookkeeping`, `Camera`, `Frustum`, and `ProceduralAtlas` have zero GPU dependencies and remain unit-testable headless.

## 9. Versioning

- **Breaking changes:** Changing `VERTEX_ATTRIBUTES` / 28-byte stride, changing `Renderer` public signatures, changing `RenderError` variants, or changing `ProceduralAtlas` tile ID indexing relative to `zc_meshing::tiles::*`.
- **On-disk/wire formats:** Binary PPM (`P6`, 8-bit RGB) written by `save_screenshot_ppm`.
