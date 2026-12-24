# ZaCraftntion R4a Report: `zc-render` (First Picture)

## 1. What Was Built

- **Design note:** `docs/RENDER-DESIGN-R4.md` (Step 1, written prior to code).
- **Renderer library (`crates/zc-render`):**
  - `src/renderer.rs`: `wgpu` initialization (D3D12/Vulkan default backends, `PresentMode::Fifo`, no MSAA, `Depth32Float`), 3 render pipelines (`Opaque`, `Cutout`, `Translucent`+`Fluid`) in a single render pass, per-section static vertex/index buffers, single dynamic uniform buffer for section origins (no push-constant extension required), graceful `RenderError` handling, resize/surface-loss recovery, and on-demand offscreen PPM screenshot readback.
  - `src/atlas.rs`: Deterministic in-code procedural `16×16` texture atlas covering all 28 `zc_meshing::tiles::*` IDs packed in an `8×4` grid with 1-px extruded border padding (`144×72` `Rgba8UnormSrgb`).
  - `src/shader.wgsl`: WGSL vertex + 3 fragment entry points (`fs_opaque`, `fs_cutout`, `fs_translucent`) implementing face-direction shading, AO curve (`0.45 + 0.55 * ao/3`), day/night sky light + warm block light, emissive full-bright boost, grass/foliage/water tint channels, cutout alpha discard, and sky-matched distance fog.
  - `src/camera.rs`: Right-handed Y-up fly `Camera` (pitch clamped `±89°`, WASD/vertical/sprint/scroll speed) and Gribb-Hartmann 6-plane `Frustum` with conservative `SectionAabb` culling.
  - `src/sections.rs`: GPU-free `SectionBookkeeping` + `VisiblePlan` (upload/replace/remove/empty accounting, frustum culling, front-to-back opaque & back-to-front translucent/fluid sorting).
  - `src/screenshot.rs`: Binary P6 PPM encoder with `wgpu::COPY_BYTES_PER_ROW_ALIGNMENT` (256-byte) row-padding stripping and BGRA→RGB swizzle.
  - `src/cli.rs`: Hand-parsed CLI options (`--seed`, `--radius`, `--width`, `--height`, `--help`).
- **Runnable viewer (`crates/zc-render/examples/viewer.rs`):** Wires `zc-terrain` → `zc-lighting` → `zc-meshing` → `zc-render` with `winit`, fly camera, day/night toggle (`T`), seed regeneration (`R`), PPM screenshot (`P`), stats key (`F`), window-title FPS (~2×/s), and 5-second console stats.
- **Labelled minimal test doubles:** `crates/zc-registry`, `crates/zc-world`, `crates/zc-lighting`, `crates/zc-terrain`, `crates/zc-meshing` — clearly labelled as R4a scaffolding to be discarded on integration, matching the documented guides and the exact 28-byte `Vertex` contract.
- **Library guide:** `docs/guides/zc-render.md`.

---

## 2. External Dependencies (Pinned Versions & Licences)

All versions are pinned in `crates/zc-render/Cargo.toml` and locked in `Cargo.lock` (255 total resolved packages including platform transitive deps):

| Crate | Version | Licence | Scope | Justification |
|---|---|---|---|---|
| `wgpu` | `=31.0.1` | MIT OR Apache-2.0 | runtime dep | Cross-platform GPU API (D3D12/Vulkan/Metal/WebGPU) & WGSL shaders. |
| `glam` | `=0.34.4` | MIT OR Apache-2.0 | runtime dep | `Vec3`/`Vec4`/`Mat4` math for camera & frustum (per `ARCHITECTURE.md`). |
| `bytemuck` | `=1.25.2` (`derive`) | Zlib OR Apache-2.0 OR MIT | runtime dep | Safe `&[u8]` uniform & `u32` index slice casting under `#![forbid(unsafe_code)]`. |
| `pollster` | `=1.0.3` | MIT OR Apache-2.0 | runtime dep | Minimal single-thread `block_on` for adapter/device creation and screenshot map readback. |
| `winit` | `=0.30.13` | Apache-2.0 | dev-dep | Window + input loop for `examples/viewer.rs` (shares `raw-window-handle 0.6.2` with `wgpu 31.0.1`). |
| `naga` | `=31.0.1` (`wgsl-in`) | MIT OR Apache-2.0 | dev-dep | Offline WGSL parse + full validation in `cargo test` (zero extra crates; same version as `wgpu 31.0.1`). |

---

## 3. Key Decisions & Deviations from Brief

1. **`Shift` vs Down keybinding:** `Left Shift` is dedicated to **sprint** (`2.5×`), while `Q`, `C`, and `Left Control` move **down** (`Space`/`E` move **up**) to prevent any key conflict.
2. **`winit` in `dev-dependencies`:** `zc-render` takes `wgpu::SurfaceTarget<'static>` so `zc-game` owns the event loop cleanly without pulling `winit` into the renderer library itself.
3. **On-demand offscreen texture for `P` screenshot:** Rather than requiring `TextureUsages::COPY_SRC` on the swapchain surface (which some drivers/backends omit), `save_screenshot_ppm` allocates a temporary offscreen texture in the surface format, renders the scene, copies to a 256-byte-aligned staging buffer, unpads/swizzles, and writes `screenshot.ppm` — zero per-frame overhead when idle.
4. **Dynamic uniform buffer for section origins:** Avoids `Features::PUSH_CONSTANTS` / `IMMEDIATES` for maximum backend/WebGPU portability while issuing one `queue.write_buffer` per frame from a reused CPU staging buffer.

---

## 4. Test Inventory (CPU-Side, Verified)

8 tests in `crates/zc-render/tests/render_tests.rs` — **all 8 passed**:
1. `test_01_vertex_layout_matches_meshing_contract` — 28-byte stride, offsets `0/12/20/24`, formats, LE packing.
2. `test_02_camera_movement_pitch_clamp_and_matrices` — basis vectors, `±89°` pitch clamp, sprint move, finite matrices.
3. `test_03_frustum_culling_front_back_and_edges` — front/containing visible, behind/side culled, near-plane straddling kept.
4. `test_04_procedural_atlas_dimensions_and_tile_patterns` — `144×72`, 28 tiles, leaf alpha holes, glass transparency, bright glowstone, green-over-dirt grass side.
5. `test_05_wgsl_shader_parses_and_validates_with_naga` — binding/attribute tokens + full `naga 31.0.1` parse & validation.
6. `test_06_cli_arg_parsing_and_clamping` — defaults, hex/dec seed, `1..=6` radius clamp, `--help`, error + usage.
7. `test_07_section_bookkeeping_and_visible_plan` — empty skip, upload/replace/remove accounting, culling & front-to-back / back-to-front sorting.
8. `test_08_ppm_p6_encoder_padding_and_bgra_swizzle` — 256-byte row-padding strip, BGRA→RGB swizzle, P6 header, sky interpolation.

---

## 5. Verification Status (Honest Sandbox Accounting)

**Sandbox environment:** Linux `6.12.105+` (`x86_64`, `Intel Xeon Platinum 8481C`, 2 vCPU, headless — **no GPU / display**), `rustc 1.100.1`, `cargo 1.100.1`.

### What WAS run and passed:
- `cargo fmt --all -- --check` — **PASSED** (0 diffs)
- `cargo clippy --workspace --all-targets -- -D warnings` — **PASSED** (0 warnings, `unsafe_code = "forbid"`)
- `cargo test --workspace` — **PASSED** (8/8 tests including full Naga WGSL validation)
- `cargo build --release -p zc-render --example viewer` — **PASSED** (clean release binary built)

### What was NOT run in the sandbox:
- **No GPU frames were rendered**, no window was opened, no real adapter/driver (D3D12/Vulkan on Ryzen 5 3400G / Vega) was queried, no FPS was measured, and no `screenshot.ppm` was captured from a live GPU. Visual verification, real FPS, and adapter confirmation await the owner's run on Windows.

---

## 6. Geometry Budget & Vega Tuning Estimate (From `zc-meshing` Guide Numbers)

Derived directly from the measured `zc-meshing` 5×5 (25-chunk) benchmark (`99,189` quads, `225` non-empty sections, `10.595 MiB` VB + `2.270 MiB` IB = `12.865 MiB`):

| Radius | Grid (Chunks) | Est. Non-Empty Sections | Est. Quads | Est. Vertex + Index MiB | Est. Pre-Cull Draws | Est. Post-Cull Draws (~35–45% in 70° FOV) |
|---:|---|---:|---:|---:|---:|---:|
| `2` | 5×5 (25) | ~225 | ~99k | ~12.9 MiB | ~260–310 | ~95–140 |
| `3` (default) | 7×7 (49) | ~441 | ~194k | ~25.2 MiB | ~510–610 | ~185–275 |
| `4` | 9×9 (81) | ~729 | ~321k | ~41.7 MiB | ~840–1,000 | ~300–450 |

- **Per-frame CPU work:** `O(N)` frustum AABB test (`N` = loaded non-empty sections) + `O(V log V)` unstable sort on `V` visible sections + one contiguous `queue.write_buffer` of `V × 256` bytes (~70 KiB for `V = 275`). Zero per-frame heap allocations after warm-up.
- **Vega defaults:** MSAA off (`sample_count = 1`), `PresentMode::Fifo` (vsync), default `--radius 3` (~25 MiB geometry). If FPS is below target on integrated Vega, run with `--radius 2`.

---

## 7. Owner Run Instructions, Controls & Troubleshooting

```powershell
cargo run --release -p zc-render --example viewer
```

Optional flags:
- `--seed <u64>` (decimal or `0x...` hex; default `0x5A43523220260001`)
- `--radius <1..=6>` (default `3` = 7×7 chunks; use `--radius 2` if FPS is low)
- `--width <u32> --height <u32>` (default `1280×720`)

**Controls:**
- **Left-drag mouse:** Look around | **W/A/S/D:** Fly | **Space/E:** Up | **Q/C/Ctrl:** Down | **Shift:** Sprint (`2.5×`) | **Scroll:** Speed
- **`T`:** Toggle Day / Night | **`R`:** Regenerate (`seed + 1`) | **`P`:** Save `screenshot.ppm` | **`F`:** Print stats | **`Esc`:** Quit

**Troubleshooting on Windows:**
- If `NoAdapter` is printed, update AMD Adrenalin drivers for the Ryzen 5 3400G / Vega iGPU.
- To force Vulkan vs D3D12 if testing driver behaviour, set `$env:WGPU_BACKEND="vulkan"` or `$env:WGPU_BACKEND="dx12"` before running.
- `screenshot.ppm` is binary P6 PPM; open with IrfanView, GIMP, Paint.NET, or convert with Python/ImageMagick.

---

## 8. Guide Gaps / Defects Found

- **`zc-meshing.md` — `Vertex` GPU byte-casting:** `Vertex` intentionally does not implement `bytemuck::Pod` (zero-dependency rule), which is fine because `Vertex::to_le_bytes()` is documented and works cleanly under `#![forbid(unsafe_code)]`. Worth keeping `to_le_bytes()` permanent in `zc-meshing` so `zc-render` never needs `unsafe`.
- **`zc-meshing.md` — `LayerMesh` layer-count discrepancy:** `zc-registry` R3 clarification notes `zc:torch` and `zc:lantern` are `RenderLayer::Cutout`, while `zc-meshing.md`'s culling table still lists `zc:torch`, `zc:lantern` under `Opaque`. Our renderer renders both `Opaque` and `Cutout` with the same lighting/emissive shader so torches/lanterns render accurately regardless of which layer the real mesher puts them in.

---

## 9. Known Limits & Next-Stage Inputs

- **Known limits:** No shadows, no mipmaps (mild distance shimmer on leaves/gravel), no animated water, no collision/block edits, static world until `R`, no HUD text.
- **Next-stage inputs (`zc-game` / R4b):** `Renderer` is already window-agnostic (`SurfaceTarget<'static>`) and supports incremental `upload_section` / `remove_section` for streaming `World::consume_dirty()`. Adding a merged vertex/index arena, mipmap generation with alpha-coverage preservation for leaves, and a crosshair/HUD pass can layer cleanly on top of this core.

## 10. Integration verification (Muse, real R0-R3 crates)

Test doubles discarded; `crates/zc-render` integrated against the real
registry/world/lighting/terrain/meshing crates. It compiled against the
real APIs with no signature changes. One real bug found and fixed:
`SectionBookkeeping::upsert` trusted `SectionMesh::is_empty()`, which in
the real mesher reads the `stats.is_empty` flag; a hand-built empty mesh
without the flag was accepted as non-empty. Upsert now checks the four
layer contents directly. Remaining fixes were lint-only under real
workspace pedantic lints (documented allows for cast precision on small
coordinates, excessive-bools key state, too-many-lines linear setup /
event dispatch, missing-errors-doc tracked as guide polish).

Verified locally (cargo/rustc 1.100.1, this VM, headless): `cargo fmt
--check` clean, `cargo clippy --workspace --all-targets -- -D warnings`
clean, `cargo test --workspace` 66/66 (8 render incl. Naga WGSL
validation, 14 meshing, 11 terrain, 16 lighting, 5 registry, 12 world),
`cargo build --release -p zc-render --example viewer` succeeded
(3m19s on this throttled VM, 12 MiB binary), `viewer --help` runs.
**No GPU frame has been rendered anywhere yet** — first picture, adapter
name, and FPS come from the owner's Ryzen 5 3400G / integrated Vega run.

Corrected geometry budget from real R3 numbers (section 6 used the
sandbox double's totals): measured 5x5 = 148,304 quads, 229 non-empty
sections, 19.24 MiB geometry. Scaling by chunk count: radius 3 (7x7,
default) roughly 290k quads / 38 MiB; radius 4 (9x9) roughly 480k quads
/ 62 MiB. If FPS is low on the Vega, `--radius 2` is the measured
19 MiB configuration. Per the owner's instruction, work stops after R4
for a library-by-library audit before any R5.
