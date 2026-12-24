# ZaCraftntion R4a Design Note: `zc-render` (First Picture)

Status: Design note written prior to implementation (Step 1 of R4a).  
Target hardware: Windows PC, AMD Ryzen 5 3400G, integrated Radeon Vega (shared system RAM, 16 GB).  
Scope: R4a first picture only — `wgpu` renderer library (`crates/zc-render`) plus runnable fly-camera viewer (`examples/viewer.rs`). No physics, block interaction, HUD text, entities, or Replay Studio.

---

## 1. External Dependencies (Pinned Versions & Licences)

R4 is the first stage to introduce external crates. Every dependency is pinned to an exact version in `Cargo.toml` and locked in `Cargo.lock`:

| Crate | Pinned Version | Licence | Scope | Role |
|---|---|---|---|---|
| `wgpu` | `=31.0.1` | MIT OR Apache-2.0 | `zc-render` dep | Portable GPU API (D3D12 / Vulkan on Windows, Metal, WebGPU) and WGSL shaders. |
| `glam` | `=0.34.4` | MIT OR Apache-2.0 | `zc-render` dep | `Vec3`/`Vec4`/`Mat4` math for camera view/projection and frustum planes (per `ARCHITECTURE.md`). |
| `bytemuck` | `=1.25.2` (`derive`) | Zlib OR Apache-2.0 OR MIT | `zc-render` dep | Zero-copy `&[u8]` casting for uniform structs and `u32` index slices under `#![forbid(unsafe_code)]`. |
| `pollster` | `=1.0.3` | MIT OR Apache-2.0 | `zc-render` dep | Minimal single-thread executor to block on `wgpu` adapter/device creation and screenshot buffer map. |
| `winit` | `=0.30.13` | Apache-2.0 | `zc-render` dev-dep | Cross-platform window & input event loop for `examples/viewer.rs` (`raw-window-handle` 0.6 matches `wgpu` 31). |
| `naga` | matched to `wgpu` 31 | MIT OR Apache-2.0 | `zc-render` dev-dep | Offline WGSL parse + validation in `cargo test` without needing a GPU. |

Keeping `winit` out of `zc-render`'s runtime `[dependencies]` (accepting `wgpu::SurfaceTarget<'static>` in `Renderer::new`) keeps the library decoupled from windowing so `zc-game` owns the event loop cleanly.

---

## 2. GPU Resource Layout

### Per-Section Static Buffers + Single Dynamic Uniform Buffer
Each non-empty `SectionMesh` from `zc-meshing` uploads up to 4 static GPU layer pairs (`Opaque`, `Cutout`, `Translucent`, `Fluid`), each consisting of one `VERTEX` buffer and one `INDEX` (`Uint32`) buffer. Empty layers and empty sections allocate **zero** GPU buffers and issue **zero** draw calls.

**Why per-section static buffers instead of a single merged mega-buffer for R4a:**
- Direct 1:1 mapping with `SectionPos` makes section replacement (`upload_section`) and removal (`remove_section`) O(1) without free-list fragmentation or defragmentation logic.
- Frustum culling skips entire sections cleanly on the CPU.
- For radius 3 (7×7 = 49 chunks, ~441 non-empty sections, ~22 MiB total geometry) and radius 4 (9×9 = 81 chunks, ~729 non-empty sections, ~42 MiB total geometry), per-section buffers stay well within Vega shared-RAM budgets and avoid multi-draw-indirect feature requirements.
- A merged sub-allocated arena remains an easy internal upgrade inside `SectionStore` later without changing the public API.

### Vertex Contract (28 Bytes, `#![forbid(unsafe_code)]`)
`zc_meshing::Vertex` does not derive `bytemuck::Pod` because `zc-meshing` is zero-dependency. During section upload (infrequent, never per frame), `zc-render` packs vertices into a reusable `Vec<u8>` scratch buffer via `Vertex::to_le_bytes()`, while `indices: &[u32]` casts zero-copy via `bytemuck::cast_slice`. Compile-time and unit-test assertions verify stride `28` and exact attribute offsets:
- `@location(0)` `position`: `Float32x3` (offset `0`)
- `@location(1)` `uv`: `Float32x2` (offset `12`)
- `@location(2)` `packed_meta`: `Uint32` (offset `20`: `tile_id` bits `0..16`, `face_dir` bits `16..24`, `flags` bits `24..32`)
- `@location(3)` `lighting`: `Uint8x4` (offset `24`: `ao`, `sky_light`, `block_light`, `_pad`)

### Section Origin Offset Without Push Constants
Rather than requiring `Features::PUSH_CONSTANTS` / `IMMEDIATES` (which reduces portability across adapters/WebGPU), section origins `(pos.x * 16, MIN_Y + pos.y * 16, pos.z * 16)` are uploaded once per frame for visible sections into a single **dynamic uniform buffer** (`has_dynamic_offset: true`, aligned to `min_uniform_buffer_offset_alignment`, typically 256 bytes). Only one bind group is needed for all sections; each draw passes its byte offset. For 500 visible sections this is 128 KiB/frame written in one `queue.write_buffer` call from a reused CPU staging `Vec<u8>`.

---

## 3. Pipeline and Pass Structure

Single `RenderPass` per frame clearing colour to the current `sky_color` and depth (`Depth32Float`) to `1.0`, executing three pipelines in strict order:

| Order | Pass / Layers | Pipeline | Depth Test / Write | Blending | Face Culling | Draw Order |
|---:|---|---|---|---|---|---|
| 1 | `Opaque` | `opaque_pipeline` | `LessEqual` / **On** | Replace | `Ccw`, `CullMode::Back` | Front-to-back (distance²) |
| 2 | `Cutout` | `cutout_pipeline` | `LessEqual` / **On** | Replace (`discard` if `a < 0.5`) | `Ccw`, `CullMode::Back` | Front-to-back (distance²) |
| 3 | `Translucent`, `Fluid` | `translucent_pipeline` | `LessEqual` / **Off** | `ALPHA_BLENDING` | `Ccw`, `CullMode::None` | **Back-to-front** (distance²) |

- **MSAA:** Disabled (`sample_count = 1`) for the Ryzen 5 3400G integrated Vega to conserve memory bandwidth.
- **Present mode:** `PresentMode::Fifo` (vsync) to avoid tearing and GPU heat/fan spin-up.
- **Front-to-back opaque sorting:** Cheap (same distance² already computed for frustum/translucent sorting) and improves early-Z rejection on Vega.
- **`CullMode::None` on translucent/fluid:** Allows water surfaces to remain visible if the fly camera dips below sea level.

---

## 4. Procedural Texture Atlas

Generated deterministically in pure Rust at startup (no external files or assets):
- **Tile size:** `16×16` pixels per tile, covering all `BUILTIN_TILE_COUNT = 28` tile IDs (`0..=27`) from `zc-meshing`.
- **Atlas packing & bleed prevention:** Packed into an `8×4` grid (`32` cells) where every tile is padded with a **1-pixel extruded border** (`18×18` cell -> `144×72` `Rgba8UnormSrgb` texture, ~41.5 KiB). The shader maps tile-local `uv in [0, 1]` (`v = 0` top) onto the inner `16×16` region of each `18×18` cell with `FilterMode::Nearest` and `AddressMode::ClampToEdge`. Extruded borders completely eliminate inter-tile UV bleeding at grazing angles without distorting texel alignment.
- **Mipmaps (tradeoff):** Disabled (`mip_level_count: 1`) in R4a. Generating mipmaps on alpha-cutout leaves without alpha-coverage preservation causes distant foliage to thin out and disappear; keeping 1 mip level preserves crisp voxel art and keeps startup/memory minimal, at the cost of mild distance shimmering on high-frequency tiles (leaves, gravel) while moving.
- **Tint coordination:** `GRASS_TOP`, `OAK_LEAVES`, and `WATER` are drawn in high-value neutral grayscale/luminance so shader tint multiplication yields natural greens and blue; `GRASS_SIDE` (`TintChannel::None`) paints its green grass overhang directly over brown dirt.

---

## 5. Shader Lighting & Fog Model (WGSL)

Fragment colour is computed as:
1. **Base albedo:** `tex = textureSample(atlas_tex, atlas_sampler, atlas_uv) * tint_color(tint_channel)`.
2. **Cutout discard (cutout entry point only):** `if tex.a < 0.5 { discard; }`.
3. **Directional face shade:** `Up = 1.00`, `Down = 0.50`, `South/North = 0.80`, `East/West = 0.65`.
4. **Ambient occlusion curve:** `ao_factor = 0.45 + 0.55 * (ao / 3.0)` (interpolated across quad vertices; `0.45` in tight corners, `1.00` open).
5. **Sky & block light:**
   - `sky = sky_light / 255.0`, `block = block_light / 255.0`.
   - Perceptual curve `c(x) = x * (0.25 + 0.75 * x)` deepens caves and shadows without harsh crushing.
   - `sky_rgb = c(sky) * mix(NIGHT_SKY_LIGHT, DAY_SKY_LIGHT, day_factor)` where `DAY_SKY_LIGHT = (1.00, 0.99, 0.96)` and `NIGHT_SKY_LIGHT = (0.14, 0.19, 0.34)`.
   - `block_rgb = c(block) * vec3(1.00, 0.74, 0.42)` (warm torch/lava glow).
   - `light_rgb = max(sky_rgb, block_rgb) + vec3(0.03, 0.035, 0.05)` (faint cave floor so dark caves remain navigable).
   - If `FLAG_EMISSIVE` (`(flags & 0x10u) != 0u`), override shading/AO/light to `(0.95 + 0.05 * face_shade)` full-bright so torches, lanterns, lava, glowstone, and lit lamps visibly glow at night while keeping subtle 3D form.
6. **Distance fog:** Smoothstep linear blend from `fog_start` to `fog_end` (scaled to loaded radius) toward `sky_color`, which animates smoothly between daylight blue `(0.52, 0.74, 0.96)` and night navy `(0.04, 0.06, 0.13)` when toggling `T`.

---

## 6. Camera, Input & Frustum Culling

- **Spawn:** Placed 12 blocks above `TerrainGenerator::find_spawn()` looking slightly downward (`pitch = -0.30 rad`) across the terrain so the very first frame shows hills, trees, and horizon immediately.
- **Controls (fly/noclip, no collision):**
  - **Look:** Left-mouse drag (safe and reliable on Windows without pointer-lock focus edge cases); pitch clamped to `[-89°, +89°]`.
  - **Move:** `W/A/S/D` horizontal fly, `Space`/`E` up, `Q`/`C` down, `Left Shift` sprint (`2.5×` speed), mouse wheel adjusts base speed (`2.0..=80.0` blocks/s). *(Note: Using `Q`/`C` for down avoids conflicting with `Shift` for sprint; `Left Control` also descends as a secondary down binding.)*
  - **World/Visuals:** `T` smoothly toggles day/night (`day_factor` transitions over ~1.2 s), `R` regenerates world with `seed + 1` and rebuilds GPU buffers, `P` captures `screenshot.ppm`, `F` prints immediate stats to console, `Esc` exits cleanly.
- **Frustum culling:** Six frustum planes extracted from `proj * view` via Gribb-Hartmann (normalized). Each section's world-space `[min, max]` AABB (`16×16×16`) is tested against all 6 planes using the positive-vertex (p-vertex) test — conservative (never culls a partially visible section), O(1) per section, zero allocations.

---

## 7. Screenshot Readback, Stats & Failure Handling

- **Screenshot (`P`):** Allocates an on-demand offscreen texture matching `surface_config.format` with `RENDER_ATTACHMENT | COPY_SRC`, renders the current scene into it, copies to a `COPY_DST | MAP_READ` staging buffer padded to `COPY_BYTES_PER_ROW_ALIGNMENT` (256 bytes), blocks on `map_async` + `device.poll`, strips row padding (swizzling BGRA→RGB if the surface format is BGRA), and writes binary P6 `screenshot.ppm` in the working directory, printing its path. Zero overhead when not capturing.
- **Stats:** Window title updates every 0.5 s with `ZaCraftntion R4 | <fps> FPS (<ms> ms) | ...`; console logs every 5 s (and on `F`) with FPS, draw calls issued/culled, visible sections, and triangles.
- **Failure handling:** Adapter/device/surface creation returns `Result<_, RenderError>` with clear human-readable diagnostics and exits with non-zero status in `viewer.rs` (no panics/backtraces on expected GPU failures). `SurfaceError::Lost | Outdated` triggers `surface.configure`; `Timeout` skips the frame gracefully; minimized zero-size windows pause rendering until restored.

---

## 8. Owner Run & Proof Capture

```powershell
cargo run --release -p zc-render --example viewer
```

Optional flags: `--seed <u64>`, `--radius <1..=6>` (default `3`, 7×7 chunks), `--width <u32>`, `--height <u32>`.  
Press `P` to save `screenshot.ppm` (and optionally `T` for night + `P` again), and check the console/title bar for adapter name, backend, and live FPS. If FPS is low on integrated Vega, run with `--radius 2`.

---

## 9. Disagreements / Clarifications with the Brief

1. **`Shift` vs Down binding:** The brief suggests `Shift/Q down` and `Shift-or-Ctrl sprint if not conflicting`. To avoid any conflict, `Shift` is bound exclusively to **sprint** (2.5× speed), while `Q`, `C`, and `Left Control` move **down** (`Space`/`E` move **up**).
2. **`winit` in `dev-dependencies`:** Placing `winit` in `zc-render`'s `[dev-dependencies]` rather than runtime `[dependencies]` keeps the renderer library windowing-agnostic (`SurfaceTarget<'static>`) for `zc-game` while keeping `examples/viewer.rs` self-contained and pinning `winit` in `Cargo.lock`.
