# Roast + Fix Audit: `zc-render` (`ZaCraftntion` Rust)

**Auditor:** Neon (independent final library audit)  
**Target:** `crates/zc-render` (`wgpu = "=31.0.1"`, `glam = "=0.34.4"`, `bytemuck = "=1.25.2"`, `pollster = "=1.0.3"`; dev: `winit = "=0.30.13"`, `naga = "=31.0.1"`)  
**Verdict:** Pre-fix `zc-render` rendered a first picture at 60 FPS on the owner's Ryzen 5 3400G (integrated Vega, radius 3), **but** it shipped with three real visual/correctness bugs (no mipmaps + 1px pad + black leaf-hole bleeding; a 2.4×–3.8× sRGB-vs-linear tint mismatch between `GRASS_TOP` and `GRASS_SIDE`; a fragile screenshot readback that panics or corrupts non-8-bit surfaces), a per-frame `HashMap` heap allocation violating `ARCHITECTURE.md`, 43 `clippy::pedantic` errors under `-D warnings`, and buried seed controls the owner never discovered. All CPU-verifiable Critical, Major, and safe Minor issues are fixed and locked behind regression tests (**8 → 17 tests**). **Zero rendered frames or FPS are claimed from this GPU-less sandbox**; visual verification belongs to the owner's Vega run.

---

## 1. Findings & Resolution Summary

| ID | Severity | Area | Pre-Fix Evidence (`file:line`) | Issue | Status |
|---|---|---|---|---|---|
| **C1** | **Critical** | Visual / Atlas | `atlas.rs:14-29, 80-97`, `renderer.rs:347, 380-382`, `shader.wgsl:85-89` | `mip_level_count = 1` + `Nearest` causes distant shimmer; `18×18` cells (`1px` pad) cannot mipmap cleanly (`9`, `4.5`); `OAK_LEAVES` `[0,0,0,0]` holes bleed black under linear filtering | **Fixed** (4-mip CPU chain, `8px` pad → `256×128`, sRGB-correct box filter, leaf RGB dilation + alpha-coverage preservation) |
| **C2** | **Critical** | Visual / Shader | `shader.wgsl:69-76, 120`, `atlas.rs:145, 152` | sRGB-space tint constants applied in linear shader space → `GRASS_TOP` 2.4×–3.8× brighter/greener than `GRASS_SIDE` overhang; `max(sky,blk) + ambient` exceeds `1.0` (`1.03`) | **Fixed** (linearized tints matching `GRASS_SIDE`, clamped combined light to `1.0`, Naga-validated) |
| **C3** | **Critical** | Robustness / Readback | `renderer.rs:267-273, 667-745`, `screenshot.rs:7-47` | `save_screenshot_ppm` assumed 4-byte RGBA8/BGRA8 without format validation (corrupts/panics on HDR `Rgb10a2Unorm`/`Rgba16Float`), ignored `device.poll()` error, and `encode_ppm_p6` panicked on short/unpadded buffers | **Fixed** (prefers 8-bit sRGB/linear surface formats, validates format & `device.poll()`, added non-panicking `try_encode_ppm_p6` + saturating `padded_bytes_per_row`) |
| **M1** | **Major** | Performance | `renderer.rs:757-758, 801, 864, 877, 890` | Per-frame `HashMap::with_capacity` heap allocation in `encode_scene_pass` (violates `ARCHITECTURE.md:74`), up to 6 `HashMap` lookups/section/frame, and duplicate `camera.view_projection(aspect)` | **Fixed** (reused `Renderer::section_slots`, direct slot indexing, single `vp` + `Frustum::from_view_proj(vp)`) |
| **M2** | **Major** | Seed UX | `cli.rs:67-73, 94-96`, `viewer.rs:128-164, 302-306, 373-376` | Owner did not discover `--seed` / `R`: seed buried at end of long title (delayed 0.5s), no random seed, no previous seed, no CLI text seed, no in-window typed seed entry | **Fixed** (front-of-title seed updated immediately, console banner, CLI FNV-1a 64-bit text seeds + `--flag=val`, `R`/`Shift+R`/`Backspace|B`/`G` via tested `SeedController`) |
| **M3** | **Major** | Code Quality | `src/{atlas,camera,renderer,screenshot,sections}.rs` | **43 `clippy::pedantic` errors** in lib under `-D warnings` (`must_use`, truncation, sign loss, wrap) | **Fixed** (0 warnings across `--all-targets`) |
| **M4** | **Major** | Surface / Streaming API | `renderer.rs:562-596, 626-627, 918-947` | `CurrentSurfaceTexture::Suboptimal` never reconfigured swapchain; `upload_section` always allocated fresh GPU buffers on replace (hurts `zc-game` remesh-on-edit); missing `config()` / `contains_section()` | **Fixed** (reconfigures on `Suboptimal`, reuses GPU buffers via `COPY_DST` + `write_buffer` when capacity fits `<= 2×`, added `config()` & `contains_section()`) |
| **M5** | **Major** | Camera / Input | `camera.rs:48-88, 139-155`, `viewer.rs:245-286` | `Camera` permanently poisoned by `NaN`/`Inf` deltas or degenerate `near`/`far`/`fov_y`; `viewer.rs` leaked held keys/mouse drag on `WindowEvent::Focused(false)` and ignored HiDPI `scale_factor` on drag look | **Fixed** (finite/clamped guards in `Camera`, focus-loss input reset, `ModifiersChanged` tracking, DPI-normalized drag look) |
| **m1** | **Minor** | Visual / Sorting | `renderer.rs:163-167, 895-916` | Translucent/fluid sorting is section-level only (no per-quad sort within a section); `GLASS` shares double-sided `cull_mode: None` with `WATER`; opaque emissive `LAVA` renders in `RenderLayer::Fluid` with `depth_write: false` | **Deferred** (LAVA layer assignment belongs to `zc-meshing`/`zc-registry`; per-quad alpha sort is R4b+ scope) |
| **m2** | **Minor** | Visual / Gamma | `renderer.rs:265-272` | Fallback to non-sRGB surface format would output linear shader values directly (too dark) | **Mitigated** (prefers 8-bit sRGB formats first; full gamma-encode pass deferred) |
| **m3** | **Minor** | UX / Screenshot | `viewer.rs:272-280` | `P` always overwrites `screenshot.ppm` in CWD | **Deferred** (kept to preserve documented behavior; timestamped option left to `zc-game`) |
| **m4** | **Minor** | Culling | `camera.rs:193-204` | 6-plane p-vertex AABB frustum test has minor corner false positives outside frustum corners | **Accepted** (conservative, standard, zero visual artifacts) |
| **m5** | **Minor** | Tests | `tests/render_tests.rs` | Only 8 tests; no tests for mipmaps, alpha coverage, sRGB/linear tint match, seed UX/history/typing, `NaN`/`Inf` camera, or short-buffer screenshot rejection | **Fixed** (expanded to 16 integration tests + 1 doc-test = 17) |
| **m6** | **Minor** | Docs | `docs/guides/zc-render.md` | Guide out of date vs new atlas dimensions, mipmaps, linear tints, seed controls, and API | **Fixed** (updated to match code verbatim) |

---

## 2. Detailed Findings & Fixes

### C1 — No Mipmaps, Non-Power-of-Two `18×18` Cell Padding, and Black Leaf-Hole Bleed
- **Evidence:** `atlas.rs:14-29` packed `16×16` tiles with `TILE_PAD = 1` into `18×18` cells (`144×72` total); `renderer.rs:347, 380-382` uploaded `mip_level_count: 1` with `FilterMode::Nearest`; `atlas.rs:297-315` left transparent `OAK_LEAVES` holes as `[0, 0, 0, 0]`.
- **Why it broke visuals:**
  1. `FilterMode::Nearest` with 1 mip aliases and shimmers heavily on high-frequency gravel, grass, leaves, and cobblestone beyond ~15–20 blocks.
  2. You cannot mipmap `18×18` cells: mip 1 is `9×9`, mip 2 is `4.5×4.5`, immediately bleeding adjacent tiles across gutters.
  3. Switching to linear minification/mipmapping without dilating `OAK_LEAVES` RGB turns `[0,0,0,0]` holes into black fringes around leaf cutouts, and naive box downsampling thins distant leaves until trees vanish (`alpha < 0.5`).
- **Fix:**
  - Upgraded atlas layout to `TILE_PAD = 8`, `CELL_SIZE = 32`, `ATLAS_WIDTH = 256`, `ATLAS_HEIGHT = 128`, `ATLAS_MIP_LEVELS = 4` (`256×128`, `128×64`, `64×32`, `32×16`). Every mip level has an exact integer cell size (`32`, `16`, `8`, `4`) and `>= 1px` extruded border gutter (`8`, `4`, `2`, `1`), guaranteeing zero cross-tile bleed across all 4 mips.
  - Dilated transparent `OAK_LEAVES` holes with average opaque leaf RGB (keeping `alpha = 0`) before downsampling so linear filtering never blends black into leaf edges.
  - Implemented CPU sRGB↔linear alpha-weighted 2×2 box downsampling per tile (`16×16 → 8×8 → 4×4 → 2×2`), followed by binary-search alpha scaling (`alpha_scale ∈ [0.5, 4.0]`) on `OAK_LEAVES` to preserve base-level `alpha >= 128` cutout coverage across every mip level, then re-extruded borders at every mip.
  - Updated `shader.wgsl` to read `pad = frame.fog_params.w` dynamically (`cell = 16 + 2*pad`), and updated `renderer.rs` to upload all 4 mip levels with `mag_filter: Nearest` (crisp up-close voxel pixels), `min_filter: Linear`, `mipmap_filter: Linear`.
  - **Regression tests:** `test_09_atlas_mip_chain_padding_and_zero_bleed`, `test_10_atlas_leaves_dilation_and_alpha_coverage_preservation`.

### C2 — sRGB vs Linear Tint Mismatch & Unclamped Lighting Overflow
- **Evidence:** `atlas.rs:145, 152` baked `GRASS_SIDE` overhang in sRGB `[104, 168, 66]` (which the GPU decodes from `Rgba8UnormSrgb` to linear `(0.138, 0.391, 0.054)`), while `shader.wgsl:69-76` multiplied greyscale `GRASS_TOP` (`[216,216,216]` sRGB ≈ `0.687` linear) by sRGB-like `tint_color(1) = vec3(0.48, 0.78, 0.30)` directly in linear space → `(0.330, 0.536, 0.206)` linear (**2.4×–3.8× too bright/desaturated**). Additionally, `shader.wgsl:120` computed `max(sky_rgb, blk_rgb) + vec3(0.03, 0.035, 0.05)`, which reaches `1.03` at full sunlight before face shading.
- **Fix:**
  - Linearized `tint_color` constants in `shader.wgsl`:
    - `1` (Grass): `vec3(0.195, 0.571, 0.073)` — when multiplied by `GRASS_TOP`'s `0.687` linear greyscale, yields `(0.134, 0.392, 0.050)` linear, matching `GRASS_SIDE`'s `(0.138, 0.391, 0.054)` within `< 0.01` per channel.
    - `2` (Foliage): `vec3(0.107, 0.420, 0.047)` (linearized from `(0.36, 0.68, 0.24)`).
    - `3` (Water): `vec3(0.040, 0.254, 0.745)` (linearized from `(0.22, 0.54, 0.88)`).
  - Clamped `min(max(sky_rgb, blk_rgb) + vec3(0.03, 0.035, 0.05), vec3(1.0))` in `shade_lit`.
  - Validated updated `SHADER_SOURCE` through `naga 31.0.1` (`test_05` + `test_11_linear_tint_matches_grass_side_and_shader_clamps_light`).

### C3 — Fragile Screenshot Readback & Panicking PPM Encoder
- **Evidence:** `renderer.rs:267-273` could pick any sRGB surface format (including HDR `Rgb10a2Unorm` / `Rgba16Float` on Windows HDR displays), then `renderer.rs:667-745` hardcoded 4-byte RGBA8/BGRA8 readback and discarded `let _ = self.device.poll(...)`. `screenshot.rs:26-41` indexed `padded_bytes[row_start..row_start + row_bytes]` directly, panicking on short buffers or unaligned `bytes_per_row`.
- **Fix:**
  - `renderer.rs` now explicitly prefers 8-bit 4-channel sRGB formats (`Bgra8UnormSrgb`, `Rgba8UnormSrgb`) before falling back to 8-bit linear formats.
  - `save_screenshot_ppm` validates that `surface_config.format` is one of the 4 supported 8-bit RGBA/BGRA formats before copying, and propagates `device.poll(wgpu::PollType::wait_indefinitely())` errors via `RenderError::ScreenshotMap`.
  - Added `try_encode_ppm_p6` returning `io::Result<Vec<u8>>` with full bounds checks (used by `write_ppm_p6`), and made `padded_bytes_per_row` saturating against `u32` overflow.
  - **Regression test:** `test_15_screenshot_try_encode_bounds_and_rgba_path`.

### M1 — Per-Frame `HashMap` Heap Allocation & Duplicate Matrix Math
- **Evidence:** `renderer.rs:757-758` allocated a fresh `HashMap::with_capacity(plan.front_to_back.len())` on every rendered frame inside `encode_scene_pass`, violating `ARCHITECTURE.md:74` ("no per-frame heap allocations on hot paths"), performed up to 6 `HashMap` lookups per visible section across Passes 1–3, and computed `camera.view_projection(aspect)` twice per frame (`renderer.rs:549, 636`).
- **Fix:**
  - Replaced the per-frame `HashMap` with a persistent `section_slots: HashMap<SectionPos, u32>` on `Renderer` cleared/reused in place. Passes 1 & 2 now index `slot_idx * stride` directly (0 `HashMap` lookups), and Pass 3 looks up only alpha-bearing sections.
  - Computed `vp = camera.view_projection(aspect)` once and derived `Frustum::from_view_proj(vp)` from it.

### M2 — Seed UX Discoverability Failure & Full Seed Control Overhaul
- **Evidence:** `cli.rs:67-73` accepted only raw decimal/hex `u64`; `viewer.rs:373-376` buried `seed=0x...` at the end of a long title updated only every 0.5s; there was no random seed, no previous seed, no text seed, and no in-window typed seed entry. The owner ran the viewer and asked whether seed control even existed.
- **Fix:**
  - **CLI text seeds (`cli.rs`):** Added `hash_seed_text(text: &str) -> u64` using deterministic **FNV-1a 64-bit** (`offset = 0xCBF2_9CE4_8422_2325`, `prime = 0x0000_0100_0000_01B3`) and `parse_seed(raw: &str) -> Result<u64, CliError>`. Numeric decimal (`42`) and hex (`0xDEADBEEF`, `0X...`, underscores allowed) keep their exact `u64` value; any non-empty non-numeric string (e.g. `"alpine-lake"`) hashes deterministically to `u64`; empty/whitespace strings return a clear error. Also added `--flag=value` CLI support.
  - **Discoverability (`cli.rs`, `viewer.rs`):**
    - Expanded `ViewerArgs::USAGE` with concrete seed examples (`--seed 42`, `--seed 0xDEADBEEF`, `--seed "alpine-lake"`) and full in-window seed controls.
    - Moved `Seed: 0x...` to the **front** of the window title and update the title immediately on startup and every world reload (not waiting 0.5s).
    - Printed a clear startup seed banner to console showing the active seed (hex + decimal), label if text/random, and every seed key.
  - **In-window controls + tested state machine (`SeedController` in `cli.rs`, wired in `viewer.rs`):**
    - `R`: Next seed (`seed.wrapping_add(1)`), pushing current seed to history.
    - `Shift+R`: System-time random seed (SplitMix64-mixed `SystemTime` nanos + monotonic counter), printed to console.
    - `Backspace` / `B`: Previous seed from history stack (up to 64 entries).
    - `G`: In-window typed seed entry mode — title updates live (`Enter seed: <input>_  [Enter=apply, Esc=cancel]`), WASD/camera shortcuts are suppressed while typing, `Enter` parses via `parse_seed` (showing inline status on empty input), and `Esc` cancels edit without quitting the viewer.
  - **Regression tests:** `test_12_cli_text_seeds_fnv1a_and_equals_syntax`, `test_13_seed_controller_history_random_and_typed_entry`.

### M3 — 43 `clippy::pedantic` Errors Under `-D warnings`
- **Evidence:** Baseline `cargo clippy -p zc-render --no-deps --all-targets -- -D warnings -W clippy::pedantic` failed with 43 errors in `zc-render` lib alone (missing `#[must_use]`, unchecked integer casts `as u32` / `as i32`).
- **Fix:** Added `#[must_use]` on pure getters/constructors, replaced unchecked integer casts with `u32::try_from` / `usize::try_from` / `u64::try_from` or safe `rem_euclid`/`clamp`, and documented two narrow crate-level allows (`cast_precision_loss` for small world coordinates, `missing_errors_doc` tracked in guide). **Result: 0 warnings across lib, tests, and `examples/viewer.rs`.**

### M4 — Swapchain `Suboptimal` Handling, GPU Buffer Reuse & `zc-game` Streaming API
- **Evidence:** `renderer.rs:626-627` treated `CurrentSurfaceTexture::Suboptimal` identically to `Success` without reconfiguring; `renderer.rs:918-947` called `device.create_buffer_init` on every `upload_section`, churning GPU allocations during `zc-game` block-edit remeshes; `Renderer` lacked `config()` and `contains_section(pos)`.
- **Fix:**
  - Reconfigure swapchain cleanly after presenting a `Suboptimal` frame (Windows D3D12/Vulkan resize/DPI transitions).
  - Created section vertex/index buffers with `COPY_DST` and tracked `vertex_capacity` / `index_capacity`. On section replace, `upload_section` reuses existing GPU buffers via `queue.write_buffer` whenever `needed <= capacity <= needed * 2`, reallocating only on growth or >2× shrink.
  - Added `Renderer::config(&self) -> RendererConfig` and `Renderer::contains_section(&self, pos: SectionPos) -> bool`.

### M5 — Camera `NaN`/`Inf` Resilience & Viewer Input Hygiene
- **Evidence:** `camera.rs:48-88` accepted `NaN`/`Inf` in `rotate` and `adjust_speed` (permanently poisoning `yaw`/`pitch`/`speed`) and did not guard degenerate `near`/`far`/`fov_y` in `projection_matrix`. `viewer.rs:245-286` never cleared `CameraInput` or `left_drag` on `WindowEvent::Focused(false)` (causing stuck-key runaway flight on Alt-Tab) and applied raw physical cursor deltas without normalizing by HiDPI `scale_factor`.
- **Fix:**
  - Guarded `Camera::new`, `rotate`, `adjust_speed`, and `projection_matrix` against non-finite and degenerate inputs.
  - Added `WindowEvent::Focused(false)` reset of `input`, `left_drag`, and `last_cursor`, tracked `ModifiersChanged` for `Shift+R`, and divided mouse look deltas by `scale_factor`.
  - **Regression test:** `test_14_camera_nan_inf_resilience_and_speed_clamping`.

---

## 3. Geometry Memory Budget on Shared RAM (Integrated Vega)

Using the real measured geometry numbers from `docs/roasts/ROAST-zc-meshing.md` (`136` bytes/quad = `112` B vertex + `24` B index):
- **Measured 5×5 chunks (radius 2, 25 chunks):** `160,747` quads (`155,090` opaque, `517` cutout, `0` translucent, `5,140` fluid) = **`20.849 MiB`** (`17.170 MiB` V + `3.679 MiB` I).
- **Measured interior 3×3 chunks (9 chunks, no unloaded border-cliff walls):** `47,726` quads = **`~0.688 MiB/chunk`**.

| Radius | Grid (Chunks) | Estimated Geometry (V + I) | Fixed GPU Overhead (1280×720) | Total Est. GPU Footprint |
|---:|---|---:|---:|---:|
| **2** | 5×5 (25) | **20.85 MiB** (measured) | ~14.2 MiB | **~35 MiB** |
| **3** *(default)* | 7×7 (49) | **~34–41 MiB** | ~14.2 MiB | **~48–55 MiB** |
| **4** | 9×9 (81) | **~67.55 MiB** (extrapolated in meshing roast) | ~14.2 MiB | **~82 MiB** |
| **6** *(max)* | 13×13 (169) | **~120–141 MiB** | ~14.2 MiB | **~134–155 MiB** |

*Fixed overhead breakdown:* `Depth32Float` at 1280×720 (`3.52 MiB`), swapchain 2–3× RGBA8 (`7.03–10.55 MiB`), mipmapped `256×128` 4-mip atlas (`~170 KiB` vs `40.5 KiB` pre-fix — negligible), dynamic section uniform buffer (`128 KiB` for 512 slots). Even at radius 6, total GPU memory stays well under 200 MiB on a 2 GiB Vega UMA carve-out; the real bottleneck at radius 5–6 is CPU mesh generation + draw-call count (~300–600 visible sections), not VRAM.

---

## 4. Public API Changes & Justification

### Breaking Constant Changes (Justified by C1)
- `TILE_PAD`: `1` → `8`
- `CELL_SIZE`: `18` → `32`
- `ATLAS_WIDTH`: `144` → `256`
- `ATLAS_HEIGHT`: `72` → `128`
- **Justification:** `18×18` cells (`1px` pad) cannot be mipmapped without fractional cell boundaries (`4.5px` at mip 2) and cross-tile bleeding. `32×32` cells with `8px` extruded padding are the smallest power-of-two layout that preserves a `>= 1px` gutter through 4 mip levels (`32 → 16 → 8 → 4`). Callers using `ProceduralAtlas` constants/methods and `SHADER_SOURCE` adapt automatically; `VERTEX_ATTRIBUTES`, 28-byte vertex stride, and `zc_meshing::tiles::*` IDs are **100% unchanged**.

### Additive Exports (Non-Breaking)
- `atlas`: `ATLAS_MIP_LEVELS` (`4`), `AtlasMipLevel`, `ProceduralAtlas::mip_levels()`, `mip_level_count()`, `tile_mip_pixel()`.
- `cli`: `MIN_RADIUS`, `MAX_RADIUS`, `MAX_SEED_INPUT_CHARS`, `hash_seed_text()`, `parse_seed()`, `SeedController`.
- `screenshot`: `try_encode_ppm_p6()`.
- `renderer`: `Renderer::config()`, `Renderer::contains_section()`.
- **Pinned external dependencies:** Untouched (`wgpu = "=31.0.1"`, `glam = "=0.34.4"`, `bytemuck = "=1.25.2"`, `pollster = "=1.0.3"`, `winit = "=0.30.13"`, `naga = "=31.0.1"`).

---

## 5. Proposed Sketches (Deferred — Not Implemented in This Pass)

### 5.1 User-Supplied Resource Packs (Including Minecraft-Style Packs)
- **Legal boundary:** ZaCraftntion **ships zero Mojang assets** (no textures, palettes, or pack files). The procedural atlas remains the built-in default fallback. Users may load their own legally obtained resource packs (original community packs or standard Minecraft-style ZIP/directory packs) at runtime via `--resource-pack <path>`.
- **Sketch:**
  1. Introduce a `TextureSource` trait / `AtlasLoader` (in `zc-assets` or an optional `resource-pack` feature of `zc-render`) that reads `pack.mcmeta` + `assets/minecraft/textures/block/<name>.png` (or `zc-pack.toml`) via a table mapping each of the 28 `zc_meshing::tiles::*` IDs to candidate relative paths (e.g., `GRASS_TOP -> "grass_block_top.png"`, `OAK_LOG_SIDE -> "oak_log.png"`).
  2. Any missing tile falls back seamlessly to `ProceduralAtlas`'s generated tile.
  3. Resize/normalize non-16×16 packs (32×, 64×) to a uniform `tile_size`, then run the exact same CPU `TILE_PAD` border extrusion, cutout RGB dilation, and alpha-coverage-preserving mip chain already implemented in `atlas.rs`.

### 5.2 Greedy Meshing + UV-Tiling Joint Stage
- **Grounded in `ROAST-zc-meshing.md` numbers:**
  - Exact-preserving greedy (requiring identical tile + AO + sky + block light) saves only **22.1%** of quads on realistic interior 3×3 chunks (**36.7%** on full 5×5 with flat border cliffs), while breaking 2D atlas UVs (`u, v ∈ [0, 1]` cannot tile across a 2D atlas cell without bleeding into neighboring tiles).
  - Tile-only greedy saves 63.1% interior / 69.0% full, **but** destroys per-vertex AO and smooth lighting.
  - **Fluid-only exact-flat greedy saves 67.3%** of fluid quads with zero visual loss because open water surfaces share uniform flat light/AO.
- **Joint stage sketch (`zc-meshing` + `zc-render`):**
  1. Replace the single 2D atlas texture with a **`Texture2DArray`** (`16×16 × 28` layers, `mip_level_count: 5`, `AddressMode::Repeat`, `mag: Nearest`, `min/mip: Linear`) — eliminates `TILE_PAD` altogether, gives hardware-native UV wrapping (`fract(uv)` is free in the sampler), and keeps alpha-coverage-preserving CPU mipmaps per layer.
  2. Emit `uv` in block units (`[0, width] × [0, height]`) from `zc-meshing`, and sample `textureSample(atlas_array, atlas_sampler, in.uv, i32(tile_id))` in WGSL.
  3. Enable fluid-only exact-flat greedy first (67.3% fluid reduction, zero lighting regression), then benchmark exact-preserving opaque greedy on Vega before committing to its added mesher complexity.

### 5.3 Shadows, Sky/Clouds & Water Animation
- **Shadows:** 2-cascade Cascaded Shadow Map (`Depth16Unorm`, `1024×1024 × 2` array = `4 MiB` VRAM, 0 color attachments) rendered in a pre-pass with a minimal depth-only vertex shader reusing the exact same `SectionGpuBuffers` and frustum-culled section list; 4-tap PCF in `fs_opaque`/`fs_cutout` gated by `day_factor > 0.1`.
- **Sky & Clouds:** Full-screen triangle sky pass (`depth_compare: Equal` at `z = 1.0`, no vertex buffer) drawing horizon gradient + sun/moon discs from `day_factor`; clouds as a single instanced/tiled horizontal plane at `y = 192` scrolling with `frame.time_sec`.
- **Water Animation:** Add `time_sec: f32` to `FrameUniforms`; for `WATER` (`tile_id == WATER`) offset UVs smoothly (`uv.x += time_sec * 0.15` once on `Texture2DArray`, or crossfade between 2–4 procedural water frames on the 2D atlas).

---

## 6. Verification, Test Counts & Provenance

### Sandbox Machine Provenance
- **CPU:** `Intel(R) Xeon(R) Platinum 8481C` (2 vCPUs)
- **OS:** Linux `6.12.105+`
- **GPU:** None (headless sandbox)
- **Toolchain:** `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1`, `clippy 0.1.100`, `rustfmt 1.11.0-stable`
- **Test Doubles:** Labelled minimal stubs for `zc-registry`, `zc-world`, `zc-meshing`, `zc-lighting`, and `zc-terrain` derived from `docs/guides/*.md` were used solely to compile and test `zc-render` standalone and are **excluded** from `zc-render-roast-fixed.zip`.

### Test Counts (Before vs After)
- **Before:** 8 integration tests, 0 doc-tests = **8 total** (and 43 `clippy::pedantic` failures).
- **After:** 16 integration tests + 1 crate doc-test = **17 total** (0 failures, 0 warnings).

### Verification Commands (All Passed Post-Fix)
1. `cargo fmt -p zc-render -- --check` — **PASS** (0 diffs).
2. `cargo clippy -p zc-render --no-deps --all-targets -- -D warnings -W clippy::pedantic` — **PASS** (0 warnings; `#![forbid(unsafe_code)]` and `#![warn(missing_docs)]` active).
3. `cargo test -p zc-render` — **PASS** (`16 passed; 0 failed` in `tests/render_tests.rs`, `1 passed; 0 failed` doc-test).
4. `cargo build --release -p zc-render --example viewer` — **PASS** (compiled cleanly in release profile).
5. `./target/release/examples/viewer --help` — **PASS** (printed updated usage with `--seed` decimal/hex/text docs, seed examples, and `R` / `Shift+R` / `Backspace|B` / `G` controls).

### What Was NOT Verified (Requires Owner's Ryzen 5 3400G / Vega GPU)
- **No rendered frames, no visual inspection, and no FPS measurement** were performed in this sandbox.
- Live `wgpu` adapter/surface creation, `PresentMode::Fifo` pacing, D3D12/Vulkan swapchain `Suboptimal` recovery, visual appearance of the 4-mip atlas / leaf alpha-coverage / linearized grass tint, interactive `winit` `G` text entry, and `P` screenshot readback on real hardware must be verified by the owner on the Ryzen 5 3400G integrated Vega run.
