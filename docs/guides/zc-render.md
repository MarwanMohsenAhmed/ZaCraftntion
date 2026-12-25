# Library Guide: `zc-render`

## 1. Purpose and Non-Goals

`zc-render` is the `wgpu`-based voxel renderer for ZaCraftntion (R4a: first picture + R4b: resource-pack loader). It owns:
- `wgpu` instance/surface/adapter/device setup, depth buffer (`Depth32Float`), and resize/suboptimal/surface-loss recovery (`Renderer`, `RendererConfig`, `AdapterSummary`, `RenderError`).
- Exact 28-byte vertex layout matching `zc-meshing`'s `Vertex` contract (`VERTEX_ATTRIBUTES`, `vertex_buffer_layout`).
- 40-tile mipmapped texture atlas (`ProceduralAtlas`, `AtlasMipLevel`, `16×16` tiles with `8`-px extruded borders packed into an `8×8` grid of `32×32` cells = `256×256` RGBA8, 4 CPU-generated mip levels with cutout RGB dilation and alpha-coverage preservation for `OAK_LEAVES`), populated either procedurally (default) or from a folder/in-memory resource pack (`load_resource_pack`, `load_resource_pack_from_memory`, `ProceduralAtlas::from_resource_pack`) with per-tile procedural fallback and optional per-tile shader tint opt-out.
- Three render pipelines executed in a single render pass: `Opaque` (depth write on), `Cutout` (alpha-test `discard`, depth write on), and `Translucent` + `Fluid` (depth write off, alpha blend, back-to-front sorted).
- WGSL shader (`SHADER_SOURCE`) with directional face shading, AO curve, day/night sky light + warm block light (clamped to `1.0`), emissive boost, linearized tint channels with per-tile opt-out bitmask (`atlas_params.x`), dynamic atlas padding, and sky-matched distance fog.
- Right-handed Y-up fly camera (`Camera`, `CameraInput`) with `NaN`/`Inf` resilience, Gribb-Hartmann 6-plane frustum culling (`Frustum`, `SectionAabb`), and CPU-side section bookkeeping (`SectionBookkeeping`, `VisiblePlan`, `WorldGeometryStats`, `FrameStats`).
- On-demand binary P6 PPM screenshot readback (`Renderer::save_screenshot_ppm`, `try_encode_ppm_p6`, `encode_ppm_p6`, `write_ppm_p6`, `padded_bytes_per_row`).
- Hand-parsed CLI arguments (`ViewerArgs`, `CliError`), deterministic text-to-`u64` seed hashing (`parse_seed`, `hash_seed_text`), and GPU-free in-window seed state machine (`SeedController`) for `examples/viewer.rs`.

`zc-render` deliberately does **not** own:
- World truth, chunk storage, or dirty tracking (`zc-world`).
- Terrain generation (`zc-terrain`) or light propagation (`zc-lighting`) — those are dev-dependencies of `examples/viewer.rs` only, never runtime dependencies of `zc-render`.
- Physics, collision, block breaking/placing, HUD text rendering, entities, audio, or Replay Studio (`zc-physics`, `zc-sim`, `zc-game`, `zc-replay`).
- Shadow maps, animated water/lava UVs, biome tint palettes, or post-processing bloom/tone-mapping (deferred to later stages).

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
| `png` | `=0.18.1` | MIT OR Apache-2.0 | Pure-Rust PNG decoder (`image-rs`) for R4b resource-pack tile loading; smallest justified dependency with no image-processing framework. |

### Dev-Dependencies (Tests & `examples/viewer.rs` Only)
- `winit = "=0.30.13"` (Apache-2.0) — windowing and input loop for `examples/viewer.rs` (`raw-window-handle` 0.6 unified with `wgpu 31.0.1`).
- `naga = "=31.0.1"` (`wgsl-in`, MIT OR Apache-2.0) — offline WGSL parsing and validation in `cargo test` (same crate version already pulled in by `wgpu 31.0.1`).
- `zc-lighting`, `zc-terrain` — used solely by `examples/viewer.rs`.

### Safety & Lints
- `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`, zero warnings under `cargo clippy --no-deps --all-targets -- -D warnings -W clippy::pedantic`.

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

### Procedural Atlas, Mipmaps & UV Mapping
- 40 tiles (`0..=39`) matching `zc_meshing::tiles::*`, `16×16` pixels each, packed into `8×8` cells (`32×32` with `8`-pixel extruded border padding → `256×256` `Rgba8UnormSrgb`).
- **4 CPU-generated mip levels** (`ATLAS_MIP_LEVELS = 4`): `256×256` (pad 8), `128×128` (pad 4), `64×64` (pad 2), `32×32` (pad 1). Every mip maintains an integer cell size and at least `1px` extruded gutter for zero cross-tile bleed.
- **Sampler:** `mag_filter: Nearest` (crisp up-close voxel pixels), `min_filter: Linear`, `mipmap_filter: Linear`, `AddressMode::ClampToEdge`.
- **Leaf cutout quality:** Transparent holes in `OAK_LEAVES` are RGB-dilated from opaque leaf neighbors before downsampling (preventing black fringes under linear filtering), and each mip level applies binary-search alpha scaling (`[0.5, 4.0]`) to preserve base-level `alpha >= 128` cutout coverage.

### Resource-Pack Format, Security, Resize Policy & Bundled CC0 Pack (R4b)
- **Folder layout & manifest schema:** A resource pack is a directory containing `pack.toml` and relative PNG tile files (no external TOML/serde crate; parsed directly by `ResourcePackManifest::parse`). Leading UTF-8 BOM is accepted; duplicate sections, duplicate keys in `[pack]`/`[tiles]`/`[tint]`, and unescaped inner quotes are rejected.
  ```toml
  [pack]
  format_version = 1
  name = "Kenney Voxel Pack (CC0)"
  license = "CC0-1.0"
  author = "Kenney Vleugels (Kenney, https://kenney.nl)"
  source = "https://kenney.nl/assets/voxel-pack"

  [tiles]
  stone = "tiles/stone.png"
  oak_leaves = "tiles/leaves_transparent.png"

  [tint]
  # Optional per-tile shader tint opt-out for pre-tinted packs (default: true).
  grass_top = false
  oak_leaves = false
  water = false
  ```
- **Per-tile procedural fallback:** Any of the 40 canonical tile names (`TILE_NAMES`, ids `0..=39`: the original 28 plus `obsidian`, `redstone_wire`, `redstone_torch`, `lever`, `tnt_side`, `tnt_top`, `piston_side`, `piston_top`, `piston_head`, `command_block`, `chain_command_block`, `repeat_command_block`) omitted from `[tiles]` falls back seamlessly to `ProceduralAtlas::generate()`. A compile-time `const` assertion locks every `zc_meshing::tiles::*` ID to its exact index in `TILE_NAMES`.
- **Per-tile tint opt-out (`[tint]`):** Optional `<tile_name> = false` entries set bits in `ProceduralAtlas::untinted_tile_mask()` (uploaded as a 64-bit mask in `FrameUniforms::atlas_params.xy`). When bit `tile_id` is `1`, `shader.wgsl` skips vertex biome-tint multiplication for that tile so pre-tinted third-party packs (like Kenney's green `grass_top.png` and `leaves_transparent.png` and cyan `water.png`) do not double-tint. `ProceduralAtlas::generate()` always uses mask `0`.
- **Security & containment (untrusted packs):**
  - `load_resource_pack` canonicalizes the pack root, rejects symlinks on every path component of `pack.toml` and every tile path, verifies canonical targets stay inside the pack root, and requires regular files.
  - `validate_relative_tile_path` rejects `..`, leading `/`, backslashes `\`, colons `:` (Windows drive letters and ADS on all OSes), and NUL/control characters.
  - Bounded reads cap `pack.toml` at `MAX_MANIFEST_BYTES` (`64 KiB`), each tile file at `MAX_TILE_FILE_BYTES` (`2 MiB`), and the PNG decoder memory budget at `MAX_PNG_DECODE_BYTES` (`2 MiB`) via `png::Decoder::new_with_limits`.
  - `load_resource_pack_from_memory` provides a pure, `std::fs`-free seam for `wasm32`, zip archives, or future Minecraft-format pack adapters.
- **Resize / downscale policy:**
  - `16×16` native PNGs are loaded verbatim (exact 1:1 pixel fidelity).
  - Larger square power-of-two PNGs (`32×32`, `64×64`, `128×128`, `256×256` up to `MAX_TILE_SIZE = 256`) are iteratively 2×2 box-downsampled in linear RGB space with alpha-weighted colour averaging (and cutout alpha-coverage preservation for cutout tiles: `oak_leaves`, `redstone_wire`, `redstone_torch`, `lever`).
  - Supported PNG colour types: RGBA, RGB, Grayscale, GrayscaleAlpha, Indexed/Palette (with or without `tRNS`), 1/2/4/8/16-bit depths (`EXPAND | STRIP_16 | ALPHA`), and Adam7 interlaced PNGs.
  - Non-square PNGs, dimensions `< 16×16`, non-power-of-two sizes, and dimensions `> 256×256` are rejected with `ResourcePackError::UnsupportedTileSize`.
- **Bundled default pack:** `crates/zc-render/assets/packs/kenney-voxel-cc0/` bundles 17 unmodified `128×128` CC0-1.0 PNG tiles (`71,240` bytes of PNGs; `76,096`+ bytes including metadata) from **Kenney Voxel Pack** by Kenney Vleugels (`https://kenney.nl/assets/voxel-pack`, licence `https://creativecommons.org/publicdomain/zero/1.0/`) alongside verbatim `LICENSE`, `CREDITS.md`, and `pack.toml` (`format_version = 1`, `[tint]` opt-out for `grass_top`, `oak_leaves`, `water`; 23 unmapped tiles fall back procedurally). The viewer still defaults to the procedural atlas unless `--resource-pack <dir>` is passed.

### WGSL Lighting, Tints & Fog Formula
- `face_shade`: `Up = 1.00`, `Down = 0.50`, `South/North = 0.80`, `East/West = 0.65`.
- `ao_curve = 0.45 + 0.55 * clamp(ao / 3.0, 0.0, 1.0)`.
- `c(x) = x * (0.25 + 0.75 * x)` applied to `sky_light / 255.0` and `block_light / 255.0`.
- `sky_rgb = c(sky) * mix(vec3(0.14, 0.19, 0.34), vec3(1.00, 0.99, 0.96), day_factor)`.
- `blk_rgb = c(block) * vec3(1.00, 0.74, 0.42)`.
- Non-emissive: `lit_rgb = min(max(sky_rgb, blk_rgb) + vec3(0.03, 0.035, 0.05), vec3(1.0)) * (face_shade * ao_curve)`.
- Emissive (`(flags & 0x10) != 0`): `lit_rgb = vec3(0.95 + 0.05 * face_shade)`.
- Linearized tints (`flags & 0x0F`, skipped when bit `tile_id` is set in `atlas_params.x`): `1` Grass `(0.195, 0.571, 0.073)` (matches `GRASS_SIDE` overhang linear RGB), `2` Foliage `(0.107, 0.420, 0.047)`, `3` Water `(0.040, 0.254, 0.745)`.
- Distance fog: smoothstep `[fog_start, fog_end]` toward `sky_color` (`fog_params.w` carries `TILE_PAD`).

### Seed Hashing Contract
- Numeric decimal (`42`) and hex (`0xDEADBEEF`, `0X1234`) strings parse directly to their exact `u64` value.
- Any non-empty non-numeric string is hashed deterministically to `u64` via **FNV-1a 64-bit** (`offset = 0xCBF2_9CE4_8422_2325`, `prime = 0x0000_0100_0000_01B3`) over UTF-8 bytes (`hash_seed_text`).
- Empty strings return `Err(CliError)`.

## 4. Public API Reference

### Constants & Free Functions
```rust
pub const SHADER_SOURCE: &str;
pub const DEPTH_FORMAT: wgpu::TextureFormat; // Depth32Float
pub const VERTEX_ATTRIBUTES: [wgpu::VertexAttribute; 4];
pub const fn vertex_buffer_layout() -> wgpu::VertexBufferLayout<'static>;
pub fn sky_color_for_day_factor(day_factor: f32) -> [f32; 3];

pub const TILE_SIZE: u32 = 16;
pub const TILE_PAD: u32 = 8;
pub const CELL_SIZE: u32 = 32;
pub const ATLAS_COLS: u32 = 8;
pub const ATLAS_ROWS: u32 = 8;
pub const ATLAS_WIDTH: u32 = 256;
pub const ATLAS_HEIGHT: u32 = 256;
pub const ATLAS_MIP_LEVELS: u32 = 4;

pub const MAX_PITCH_RAD: f32;
pub const MIN_FLY_SPEED: f32 = 2.0;
pub const MAX_FLY_SPEED: f32 = 80.0;
pub const DEFAULT_FLY_SPEED: f32 = 16.0;
pub const SPRINT_MULTIPLIER: f32 = 2.5;

pub const DEFAULT_SEED: u64 = 0x5A43_5232_2026_0001;
pub const DEFAULT_RADIUS: u32 = 3;
pub const MIN_RADIUS: u32 = 1;
pub const MAX_RADIUS: u32 = 6;
pub const DEFAULT_WIDTH: u32 = 1280;
pub const DEFAULT_HEIGHT: u32 = 720;
pub const MAX_SEED_INPUT_CHARS: usize = 64;

pub fn hash_seed_text(text: &str) -> u64;
pub fn parse_seed(input: &str) -> Result<u64, CliError>;

pub const fn padded_bytes_per_row(width: u32) -> u32;
pub fn try_encode_ppm_p6(width: u32, height: u32, padded_bytes: &[u8], bytes_per_row: u32, is_bgra: bool) -> io::Result<Vec<u8>>;
pub fn encode_ppm_p6(width: u32, height: u32, padded_bytes: &[u8], bytes_per_row: u32, is_bgra: bool) -> Vec<u8>;
pub fn write_ppm_p6(path: &Path, width: u32, height: u32, padded_bytes: &[u8], bytes_per_row: u32, is_bgra: bool) -> io::Result<()>;
```

### Core Types
```rust
pub struct AtlasMipLevel { pub level: u32, pub width: u32, pub height: u32, pub pixels: Vec<u8> }
pub struct ProceduralAtlas { pub width: u32, pub height: u32, pub tile_count: usize, pub pixels: Vec<u8> /* + private mips & untinted_tile_mask */ }
impl ProceduralAtlas {
    pub fn generate() -> Self;
    pub fn from_resource_pack(dir: &Path) -> Result<(Self, ResourcePackSummary), ResourcePackError>;
    pub fn mip_levels(&self) -> &[AtlasMipLevel];
    pub fn mip_level_count(&self) -> u32;
    pub const fn untinted_tile_mask(&self) -> u64;
    pub const fn is_tile_tinted(&self, tile_id: u16) -> bool;
    pub fn tile_pixel(&self, tile_id: u16, tx: u32, ty: u32) -> [u8; 4];
    pub fn tile_mip_pixel(&self, level: u32, tile_id: u16, tx: u32, ty: u32) -> [u8; 4];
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
    pub fn new_blocking_with_atlas(target: impl Into<wgpu::SurfaceTarget<'static>>, width: u32, height: u32, config: RendererConfig, atlas: &ProceduralAtlas) -> Result<Self, RenderError>;
    pub async fn new(target: impl Into<wgpu::SurfaceTarget<'static>>, width: u32, height: u32, config: RendererConfig) -> Result<Self, RenderError>;
    pub async fn new_with_atlas(target: impl Into<wgpu::SurfaceTarget<'static>>, width: u32, height: u32, config: RendererConfig, atlas: &ProceduralAtlas) -> Result<Self, RenderError>;
    pub fn adapter_summary(&self) -> &AdapterSummary;
    pub const fn config(&self) -> RendererConfig;
    pub fn set_config(&mut self, config: RendererConfig);
    pub const fn size(&self) -> (u32, u32);
    pub fn resize(&mut self, width: u32, height: u32);
    pub fn upload_section(&mut self, mesh: &SectionMesh);
    pub fn remove_section(&mut self, pos: SectionPos);
    pub fn clear_sections(&mut self);
    pub fn contains_section(&self, pos: SectionPos) -> bool;
    pub const fn geometry_stats(&self) -> WorldGeometryStats;
    pub fn render_frame(&mut self, camera: &Camera, day_factor: f32) -> Result<FrameStats, RenderError>;
    pub fn render_frame_with_hud(&mut self, camera: &Camera, day_factor: f32, hud: Option<&HudState>) -> Result<FrameStats, RenderError>;
    pub fn render_frame_full(&mut self, camera: &Camera, day_factor: f32, hud: Option<&HudState>, entities: &[EntityBox]) -> Result<FrameStats, RenderError>;
    pub fn render_frame_ui(&mut self, camera: &Camera, day_factor: f32, hud: Option<&HudState>, entities: &[EntityBox], ui_vertices: &[HudVertex]) -> Result<FrameStats, RenderError>;
    // HudState { selected_slot, hotbar_tiles: [u16; 9] } draws crosshair + hotbar.
    // EntityBox { min, max, color } draws shaded mob placeholder boxes (cap 8,192 verts).
    // ui_vertices are caller-built zc-ui draw-list quads appended after the HUD
    // in the same pass (shared 65,536-vertex buffer, truncated at capacity).
    pub fn save_screenshot_ppm(&mut self, path: &Path, camera: &Camera, day_factor: f32) -> Result<(), RenderError>;
}

pub const MANIFEST_FILENAME: &str = "pack.toml";
pub const MANIFEST_FORMAT_VERSION: u32 = 1;
pub const MAX_TILE_SIZE: u32 = 256;
pub const MAX_MANIFEST_BYTES: usize = 64 * 1024;
pub const MAX_TILE_FILE_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_PNG_DECODE_BYTES: usize = 2 * 1024 * 1024;
pub const TILE_NAMES: [&str; 40];
pub fn tile_id_by_name(name: &str) -> Option<u16>;
pub fn tile_name(tile_id: u16) -> Option<&'static str>;
pub fn load_resource_pack(dir: &Path) -> Result<(ProceduralAtlas, ResourcePackSummary), ResourcePackError>;
pub fn load_resource_pack_from_memory<F>(manifest_toml: &str, read_tile_bytes: F) -> Result<(ProceduralAtlas, ResourcePackSummary), ResourcePackError> where F: FnMut(&str) -> Result<Vec<u8>, std::io::Error>;
pub struct ResourcePackManifest { pub format_version: u32, pub name: String, pub license: String, pub author: Option<String>, pub source: Option<String>, pub tiles: BTreeMap<u16, String>, pub tint_overrides: BTreeMap<u16, bool> }
impl ResourcePackManifest {
    pub fn parse(input: &str) -> Result<Self, ResourcePackError>;
    pub fn untinted_tile_mask(&self) -> u64;
}
pub struct ResourcePackSummary { pub name: String, pub license: String, pub author: Option<String>, pub source: Option<String>, pub replaced_count: usize, pub fallback_count: usize, pub replaced_tiles: [bool; 40] }
pub enum ResourcePackError { Io { .. }, FileTooLarge { .. }, ManifestSyntax { .. }, MissingManifestField(&'static str), UnsupportedFormatVersion { .. }, UnknownTileName { .. }, DuplicateTile { .. }, InvalidTilePath { .. }, PngDecode { .. }, UnsupportedTileSize { .. } }

pub struct ViewerArgs { pub seed: u64, pub radius: u32, pub width: u32, pub height: u32, pub resource_pack: Option<PathBuf>, pub show_help: bool } // Clone, Debug, PartialEq, Eq (not Copy due to PathBuf)
pub struct CliError { pub message: String }
pub struct SeedController { /* private */ }
impl SeedController {
    pub fn new(initial_seed: u64) -> Self;
    pub const fn current(&self) -> u64;
    pub fn history_len(&self) -> usize;
    pub const fn is_editing(&self) -> bool;
    pub fn edit_buffer(&self) -> &str;
    pub fn next_seed(&mut self) -> u64;
    pub fn random_seed(&mut self) -> u64;
    pub fn random_seed_from_entropy(&mut self, entropy: u64) -> u64;
    pub fn previous_seed(&mut self) -> Option<u64>;
    pub fn begin_edit(&mut self);
    pub fn push_edit_char(&mut self, ch: char) -> bool;
    pub fn pop_edit_char(&mut self) -> bool;
    pub fn cancel_edit(&mut self);
    pub fn submit_edit(&mut self) -> Result<Option<(u64, String)>, CliError>;
}
```

### Owner Run Commands & Seed Examples (`examples/viewer.rs`)
```powershell
# Default seed, radius 3 (7x7 chunks)
cargo run --release -p zc-render --example viewer

# Numeric decimal seed
cargo run --release -p zc-render --example viewer -- --seed 42

# Hex seed with custom radius
cargo run --release -p zc-render --example viewer -- --seed 0xDEADBEEF --radius 3

# Deterministic text seed (FNV-1a 64-bit hashed to u64)
cargo run --release -p zc-render --example viewer -- --seed "alpine-lake"

# Load bundled Kenney CC0 resource pack
cargo run --release -p zc-render --example viewer -- --resource-pack crates/zc-render/assets/packs/kenney-voxel-cc0

# Equals syntax and help
cargo run --release -p zc-render --example viewer -- --seed=forest-valley --radius=2
cargo run --release -p zc-render --example viewer -- --help
```
Optional flags: `--seed <value>` (decimal `u64`, `0x` hex, or text), `--radius <1..=6>` (default `3` = 7×7 chunks; try `--radius 2` if FPS is low), `--width <320..=7680>` (default `1280`), `--height <240..=4320>` (default `720`), `--resource-pack <dir>` (folder pack with `pack.toml`; default remains procedural), `-h`/`--help`. Startup logs print the active pack name, licence, and replaced vs procedural fallback tile counts; pack loading occurs before OS event-loop initialization so invalid pack paths fail immediately with a clear diagnostic.

### In-Window Controls
- **Left-drag mouse:** Look around (pitch clamped to `±89°`, HiDPI-normalized)
- **`W / A / S / D`:** Fly horizontally
- **`Space / E`:** Fly up
- **`Q / C / Left Control`:** Fly down
- **`Left Shift`:** Sprint (`2.5×`)
- **Mouse wheel:** Adjust fly speed (`2..=80` blocks/s)
- **`T`:** Smoothly toggle Day / Night
- **`R`:** Next seed (`seed + 1`), pushes current seed to history
- **`Shift + R`:** Random seed (system-time derived, printed to console)
- **`Backspace` / `B`:** Previous seed (pops seed history)
- **`G`:** Type a custom seed in-window (decimal, `0x` hex, or text; live prompt in window title; `Enter` applies, `Esc` cancels without quitting)
- **`P`:** Save `screenshot.ppm` (binary P6) in the current working directory and print its path
- **`F`:** Print immediate frame/draw stats to console
- **`Esc`:** Cancel seed entry if active, otherwise quit cleanly

## 5. Data Layout and Memory

- **Per-quad GPU geometry:** `4 × 28 = 112` vertex bytes + `6 × 4 = 24` index bytes = `136` bytes/quad.
- **Procedural / resource-pack atlas (4 mips):** `256×256×4` (`262,144` B) + `128×128×4` (`65,536` B) + `64×64×4` (`16,384` B) + `32×32×4` (`4,096` B) = `348,160` bytes (~340 KiB).
- **Frame uniforms (`FrameUniforms`):** `128` bytes (including `atlas_params: [u32; 4]` carrying `untinted_tile_mask` in `.x`).
- **Dynamic section uniform buffer:** `256` bytes/slot (aligned to `min_uniform_buffer_offset_alignment`), initially `512` slots (`128` KiB), doubling automatically if visible section count exceeds capacity.
- **Hot-path rules:** `VisiblePlan`, `section_staging`, and `section_slots` are reused across frames with zero per-frame `HashMap` or `Vec` reallocations in steady state. `upload_section` reuses existing GPU vertex/index buffers via `queue.write_buffer` when `needed <= capacity <= needed * 2`. Per-frame CPU work is `O(N)` frustum culling + `O(V log V)` distance sorting over `V` visible sections.

## 6. Errors and Edge Cases

- **No GPU / driver error:** `Renderer::new_blocking` returns `Err(RenderError::NoAdapter | RequestDevice | CreateSurface | UnsupportedSurface)` with a human-readable diagnostic; `viewer.rs` prints it and exits non-zero without panicking.
- **Hostile / malformed resource packs:** Symlinks, canonical escapes, Windows drive letters/colons, control characters, oversized manifests/PNGs, decompression bombs, corrupt CRCs, non-power-of-two/non-square dimensions, duplicate keys/sections, and unsupported `format_version` all return typed `ResourcePackError` values without panicking or reading outside the pack folder.
- **Resize / minimize / suboptimal:** Zero-width or zero-height resize events are ignored safely; `CurrentSurfaceTexture::Lost | Outdated` and `Suboptimal` trigger `surface.configure` automatically.
- **Screenshot format safety:** `save_screenshot_ppm` validates that the swapchain uses an 8-bit 4-channel RGBA/BGRA format and checks `device.poll()` before reading back; `try_encode_ppm_p6` validates buffer length and row stride without panicking.
- **Empty sections:** `upload_section` drops any prior GPU buffers for `mesh.pos` and allocates nothing.
- **Input / camera edge cases:** Non-finite (`NaN`/`Inf`) camera deltas or degenerate projection parameters are rejected/clamped safely; losing window focus clears held movement keys and mouse drag state.

## 7. Testing

CPU-side test suite in `crates/zc-render/tests/render_tests.rs` plus crate doc-test (**29 integration tests + 1 doc-test = 30 tests, all passing** without a GPU):
1. `test_01_vertex_layout_matches_meshing_contract` — verifies 28-byte stride, offsets `0/12/20/24`, formats, and little-endian byte packing.
2. `test_02_camera_movement_pitch_clamp_and_matrices` — verifies forward/right basis, `±89°` pitch clamp, sprint movement, and finite matrices (including degenerate aspect).
3. `test_03_frustum_culling_front_back_and_edges` — verifies in-front drawn, containing kept, behind/side culled, near-plane straddling kept conservatively.
4. `test_04_procedural_atlas_dimensions_and_tile_patterns` — verifies `256×256` dimensions, 40 tiles, leaf alpha=0 cutout holes, mostly-transparent glass interior, bright glowstone, and green-over-dirt grass side.
5. `test_05_wgsl_shader_parses_and_validates_with_naga` — checks documented WGSL bindings/attributes and runs full `naga 31.0.1` parse + validation.
6. `test_06_cli_arg_parsing_and_clamping` — verifies defaults, hex/dec seed, radius clamping `1..=6`, `--help`, and error messages with usage text.
7. `test_07_section_bookkeeping_and_visible_plan` — verifies empty skip, upload/replace/remove byte accounting, frustum culling counts, and front-to-back vs back-to-front ordering.
8. `test_08_ppm_p6_encoder_padding_and_bgra_swizzle` — verifies 256-byte row-padding stripping, BGRA→RGB swizzle, P6 header, and sky colour interpolation.
9. `test_09_atlas_mip_chain_padding_and_zero_bleed` — verifies all 4 mip dimensions, integer pads `8/4/2/1`, and extruded border equality (zero cross-tile bleed).
10. `test_10_atlas_leaves_dilation_and_alpha_coverage_preservation` — verifies opaque leaf RGB dilation into transparent holes and `alpha >= 128` coverage preservation across all 4 mips.
11. `test_11_linear_tint_matches_grass_side_and_shader_clamps_light` — verifies linearized `GRASS` tint matches `GRASS_SIDE` overhang linear RGB and shader clamps `max(sky,blk)+ambient` to `1.0`.
12. `test_12_cli_text_seeds_fnv1a_and_equals_syntax` — verifies FNV-1a 64-bit determinism, numeric decimal/hex exactness, empty rejection, and `--flag=value` parsing.
13. `test_13_seed_controller_history_random_and_typed_entry` — verifies `next_seed`, `random_seed_from_entropy`, `previous_seed` history stack, and in-window `begin_edit` / typing / `cancel_edit` / `submit_edit`.
14. `test_14_camera_nan_inf_resilience_and_speed_clamping` — verifies `NaN`/`Inf` resilience in `Camera::new`, `rotate`, `adjust_speed`, and `projection_matrix`.
15. `test_15_screenshot_try_encode_bounds_and_rgba_path` — verifies `try_encode_ppm_p6` error paths, RGBA pass-through, and saturating `padded_bytes_per_row`.
16. `test_16_section_bookkeeping_clear_tie_breaking_and_config_bounds` — verifies `clear`, deterministic distance tie-breaking, and `RendererConfig` fog defaults.
17. `test_17_resource_pack_manifest_parse_and_errors` — verifies `pack.toml` parsing, comments, optional fields, missing required fields, unknown/duplicate tiles, and path-traversal rejection.
18. `test_18_resource_pack_fallback_and_native_16x16_exactness` — verifies native `16×16` byte-exact loading and bit-identical procedural fallback for all 27 unmapped tiles across all mips.
19. `test_19_resource_pack_bad_png_and_wrong_size_errors` — verifies typed `PngDecode` error on corrupt PNGs and `UnsupportedTileSize` on `1×1`, `16×32`, `24×24`, and `512×512` tiles.
20. `test_20_resource_pack_downsampling_and_alpha_preservation_leaves_glass` — verifies `32×32 -> 16×16` linear-RGB box downsampling, leaf cutout alpha preservation, neighbor RGB dilation, mip coverage preservation, and glass translucency.
21. `test_21_resource_pack_mip_chain_padding_and_zero_bleed` — verifies all 4 mip levels (`8/4/2/1` pads) remain bleed-free with contrasting loaded tiles.
22. `test_22_bundled_kenney_cc0_pack_loads_cleanly` — verifies the bundled `kenney-voxel-cc0` pack (`17` replaced, `11` fallback, leaf cutout + glass transparency, fallback equality).
23. `test_23_cli_resource_pack_flag_parsing_and_help` — verifies `--resource-pack <dir>`, `--resource-pack=<dir>`, empty/missing value errors, and `--help` text.
24. `test_24_roast_hostile_manifest_duplicates_quotes_bom_version_and_limits` — verifies duplicate `[pack]` keys, duplicate sections, trailing header garbage, unescaped inner quotes, UTF-8 BOM support, `format_version` bounds, `[tint]` errors, and `MAX_MANIFEST_BYTES` enforcement.
25. `test_25_roast_path_traversal_windows_prefixes_control_chars_and_symlinks` — verifies cross-platform rejection of Windows drive letters/ADS colons/NUL/control chars and Unix symlink escapes (file, directory, manifest).
26. `test_26_roast_png_format_variants_interlace_crc_and_size_limit` — verifies 16-bit RGBA, 24-bit RGB, 8-bit & 4-bit Grayscale, GrayscaleAlpha, Indexed+`tRNS`, genuine Adam7 interlaced RGBA PNG, corrupt CRC rejection, and `MAX_TILE_FILE_BYTES` enforcement.
27. `test_27_roast_exact_linear_rgb_and_alpha_weighted_downsampling` — verifies exact linear-RGB 50% gray (`188`, not naive `128`) and alpha-weighted RGB preservation (`[0, 255, 0, 64]`, zero transparent-black darkening).
28. `test_28_roast_per_tile_tint_opt_out_and_in_memory_loader_parity` — verifies procedural mask `0`, Kenney `[tint]` opt-out bitmask for `grass_top`/`oak_leaves`/`water`, and byte-identical parity between `load_resource_pack_from_memory` and `load_resource_pack`.
29. `test_29_roast_bundled_kenney_pack_inventory_and_hash_guard` — verifies exact 17-file inventory under `tiles/` and deterministic FNV-1a integrity hashes for `LICENSE` and all 17 PNGs.

## 8. Known Limits and Extension Points

- **Known limits (R4a/R4b):** No shadows, no animated water/lava strips, Kenney `water.png` is opaque (`alpha = 255`) upstream and renders opaque without modifying the CC0 asset, no per-quad translucent sorting within a section (section-level back-to-front only), no block interaction or collision, no HUD text overlay (seed & stats live in window title + console).
- **What `zc-game` may rely on:**
  - `Renderer` is decoupled from `winit` (accepts any `wgpu::SurfaceTarget<'static>`).
  - `upload_section` / `remove_section` / `clear_sections` / `contains_section` support incremental dirty-section streaming from `World::consume_dirty()` with in-place GPU buffer reuse.
  - `SectionBookkeeping`, `Camera`, `Frustum`, `ProceduralAtlas`, `load_resource_pack_from_memory`, `SeedController`, and `parse_seed` have zero GPU or filesystem dependencies and remain unit-testable headless and on `wasm32`.

## 9. Versioning

- **Breaking changes:** Changing `VERTEX_ATTRIBUTES` / 28-byte stride, changing `Renderer` public signatures, changing `RenderError` or `ResourcePackError` variants, changing `ProceduralAtlas` tile ID indexing relative to `zc_meshing::tiles::*`, or changing `hash_seed_text` (FNV-1a 64-bit) seed mapping.
- **R4b / R4b-roast API notes:**
  - `ViewerArgs` dropped `Copy` in R4b when `pub resource_pack: Option<PathBuf>` was added (remains `Clone, Debug, PartialEq, Eq`).
  - R4b mini-roast added `ResourcePackError::FileTooLarge` and `ResourcePackError::UnsupportedFormatVersion`, plus `format_version: u32` and `tint_overrides: BTreeMap<u16, bool>` on `ResourcePackManifest` (for manifest schema evolution and pre-tinted pack opt-out).
- **On-disk/wire formats:** Binary PPM (`P6`, 8-bit RGB) written by `save_screenshot_ppm`; `pack.toml` (`format_version = 1`) read by `resource_pack`.
