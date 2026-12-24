# ZaCraftntion Rust — R4 Brief: `zc-render` (first picture)

You are Neon, implementing one library of a clean Rust voxel engine for
Marwan (computer engineer). Read this whole brief plus the attached guides
before writing code.

## How this project works

The engine is built **library by library**. R0 registry/world, R1
lighting, R2 terrain, R3 meshing are finished and documented. You receive
**only their guides** plus `docs/ARCHITECTURE.md`, not their source; this
method has integrated cleanly four stages running. Your sandbox contains
labelled **test doubles** for `zc-registry`, `zc-world`, `zc-lighting`,
`zc-terrain`, `zc-meshing` implementing only the documented API subset you
use, same names/types/signatures/constants/values as the guides — most
importantly the exact 28-byte `Vertex` layout, tile-id table, layer
structure, winding, and light/AO channels from the meshing guide.
Doubles are scaffolding, discarded on integration, contain no rendering
logic. Use only documented API for our crates; gaps/defects go in the
report, never invented silently.

External crates are allowed **for the first time** in this stage, because
a renderer needs a GPU API and a window: `wgpu`, `winit`, and small
support crates (`bytemuck`, `pollster`, `glam`) if justified. Pin exact
compatible versions that resolve together today, commit the resulting
`Cargo.lock` in your zip, and report every external dependency with
version, licence, and why it is there. No game-engine frameworks, no
`bevy`, no asset pipelines. If crates.io is unreachable in your sandbox,
say so plainly, still deliver complete code, and label compile
verification as not run — never fake it.

This chat covers **R4a only: the first picture.** A window opens on the
owner's Windows PC (Ryzen 5 3400G, integrated Vega, shared RAM) showing
generated, lit, meshed terrain he can fly over. His screenshot and FPS
are the acceptance verdict; neither you nor the integrator has a real GPU
to verify visuals. No physics, player controller, block breaking,
inventory, HUD text rendering, entities, or Replay Studio. Do not publish
or push anything.

## Step 1 — Design note (short, before code)

Write `docs/RENDER-DESIGN-R4.md` (1–2 pages): chosen crate versions and
why, GPU resource layout (per-section buffers vs merged), pipeline/pass
structure per layer, atlas generation, shader lighting model, camera/
input design, frustum culling, resize/adapter failure handling, and how
the owner runs it and captures proof. Argue any disagreement with this
brief concretely. Then implement; do not stop after Step 1.

## Deliverable shape

- `crates/zc-render` library: renderer core usable by the future
  `zc-game` (device/surface setup, atlas, pipelines, section buffer
  management, camera, frustum culling, frame stats). It depends on
  `zc-meshing` (vertex/mesh types) and `zc-registry`/`zc-world` types
  only as documented; terrain/lighting are **not** renderer dependencies.
- `crates/zc-render/examples/viewer.rs`: the runnable first-picture app.
  It wires terrain → lighting → meshing → render for a fixed default
  seed, so the owner runs one command:

  ```powershell
  cargo run --release -p zc-render --example viewer
  ```

  Terrain/lighting/meshing/world/registry are dev-dependencies of the
  example as needed. CLI args (hand-parsed, no clap): `--seed <u64>`,
  `--radius <chunks>` (default 3, i.e. 7×7 chunks; clamp 1..=6),
  `--width/--height` optional. Print controls and world stats to console
  at startup: seed, chunks, sections, quads/vertices per layer, geometry
  MiB, adapter name/backend once known.

## Rendering requirements (locked)

- **Backend:** `wgpu` default backends (Direct3D 12/Vulkan on Windows).
  Request adapter with a clear error message (not a panic/backtrace) if
  none is available. Surface format from the surface capabilities,
  `PresentMode::Fifo` (vsync), no MSAA by default (weak iGPU), depth
  buffer `Depth32Float` or justified equivalent, resize reconfigures
  surface + depth correctly.
- **Geometry:** upload each non-empty section's per-layer mesh as static
  vertex/index buffers (or a merged equivalent you justify) with a
  section-origin offset via uniform/push-constant-equivalent documented
  in the guide. Vertex buffer layout must match the meshing guide's
  28-byte layout byte for byte; assert stride/offsets in code/tests.
  `FrontFace::Ccw`, `CullMode::Back` for opaque/cutout.
- **Passes:** opaque (depth write on), cutout (alpha-test discard in
  shader, depth write on), then translucent + fluid (depth test on,
  depth write off, alpha blend, sections sorted back-to-front by
  distance each frame). Sky clear colour + distance fog matched to it.
- **Procedural atlas:** generate the texture atlas in code at startup —
  one 16×16 (or 32×32, justify) tile per meshing-guide tile id, original
  pixel patterns drawn programmatically (grass top/side, dirt, stone,
  sand, gravel, bedrock, cobblestone, log side/rings, planks, leaves with
  alpha holes, glass with frame + mostly transparent, water, lava, four
  ores in stone, torch, lantern, glowstone, slabs, lamps lit/unlit).
  No external image files, no Mojang assets, no downloaded textures.
  Nearest-neighbour filtering; mipmaps generated on CPU or via blit if
  cheap, otherwise state the shimmering tradeoff. Tile UV mapping must
  respect the meshing guide's tile-local UV convention (`v=0` top) with
  half-texel inset or padding against atlas bleeding — state your method.
- **Shader lighting (WGSL):** combine texture × face-direction shade
  table × AO curve (document the curve, e.g. `0.45 + 0.55 * ao/3`) ×
  light colour where sky contribution scales with a `day_factor`
  uniform and block light is warm-tinted; emissive flag boosts to full
  bright; tint channel applied for grass/leaves/water if the meshing
  guide defines it. Fog by distance to the sky colour. The result must
  read as Minecraft-like daylight with visible cave/shade darkening and
  warm torch/lava glow at night — flat full-bright rendering fails.
- **Camera/input:** spawn above `find_spawn` looking at terrain. Mouse
  drag to look (pointer-lock on click if winit makes it clean, drag is
  acceptable and safer), WASD move, Space/E up, Shift/Q down, scroll
  adjusts speed, Shift-or-Ctrl sprint if not conflicting (document final
  bindings). Pitch clamped. `Esc` quits. `T` toggles day/night (animate
  `day_factor` + sky/fog colour), `R` regenerates with seed+1 and
  rebuilds GPU buffers, `P` saves a screenshot (see below), `F` toggles
  a stats print. Movement is fly/noclip only; no collision this stage.
- **Screenshot:** `P` writes `screenshot.ppm` (binary P6, no image crate
  needed) via render-target copy + map readback, handling row padding
  correctly; print the path. The owner will send this/screenshot back as
  visual proof. If readback proves too invasive for R4a, say so in the
  design note and instead ensure the window title shows live FPS so a
  phone photo still proves it — but try for the PPM first.
- **Stats:** FPS + frame ms in the window title updated ~2×/s, console
  line every 5 s: fps, draw calls issued/culled, sections drawn,
  triangles. Frustum culling per section AABB on CPU; culled sections
  issue no draw calls.
- **Failure behaviour:** adapter/device/surface errors produce a clear
  human message and non-zero exit, never a panic with a backtrace for
  expected failures. Surface lost/outdated on resize is recovered.
  Validation errors must not spam per frame in release.

## Tests (what can be tested without a GPU)

1. Vertex layout constants/offsets/stride match the meshing guide exactly.
2. Camera: view matrix moves/rotates as expected (forward vector, pitch
   clamp, movement basis), projection finite, frustum planes sane.
3. Frustum culling: section AABBs in front drawn, behind culled, at
   edges handled conservatively.
4. Atlas: dimensions, tile count covers every meshing tile id, specific
   tiles have expected dominant colours/alpha (leaves have transparent
   pixels, glass mostly transparent, glowstone bright, grass side has
   green top rows over dirt).
5. Shader source contains the documented bindings/attributes and, if a
   WGSL validator is available through your dependencies without extra
   heavy crates, parses cleanly; otherwise state it is compile-checked
   only at runtime on the owner's machine.
6. CLI arg parsing: defaults, seed/radius parsing, clamping, bad input
   rejected with usage message.
7. Section buffer bookkeeping (CPU side): uploading/replacing/removing a
   section mesh updates counts; empty sections create no buffers/draws.
   Design this so it is testable without a device (mock-free: separate
   CPU bookkeeping from GPU objects).

GPU integration itself is verified by: clean compile + clippy, the
owner's run (screenshot + FPS + adapter name), and your honest report of
what was not run in the sandbox. Do not claim a frame was rendered unless
one actually was, with evidence.

## Benchmark / budget note

No synthetic FPS claims. Report: geometry totals for radius 3 and 4
(7×7 / 9×9) from the real meshing numbers in the guides, estimated draw
calls before/after frustum culling for a typical view, vertex/index MiB,
and the per-frame CPU work design (sorting, culling) with complexity.
State the settings chosen for the Vega (no MSAA, Fifo, radius default)
and what the owner should try if FPS is low (`--radius 2`).

## Guide (required deliverable)

`docs/guides/zc-render.md` following `docs/guides/README.md`: architecture
and dependency versions/licences, GPU resource model, pipeline/pass
table, atlas layout and tile generation, shader lighting formula, camera
and controls, screenshot path, stats, failure behaviour, API reference
for the library surface, known limits (no shadows, no animated water, no
block interaction, static world per seed until `R`), and what `zc-game`
may rely on. Include the exact owner run command and controls list.

## Acceptance gate

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p zc-render --example viewer
```

All green, zero warnings, `unsafe_code = "forbid"` in our code (external
crates' internals are theirs). If the sandbox cannot fetch crates or
compile `wgpu`, report exactly where it stopped with the error, deliver
the code anyway, and label verification honestly. Then delete `target/`
and package `zacraftntion-r4-render.zip` (excluding `target/` and `.git`,
including `Cargo.lock`) containing: `crates/zc-render`, labelled test
doubles, `docs/RENDER-DESIGN-R4.md`, `docs/guides/zc-render.md`, and
`R4-REPORT.md` (what was built, versions/licences, decisions/deviations,
test inventory, what was and was not run, owner run instructions +
controls + troubleshooting, **Guide gaps/defects**, known limits,
next-stage inputs). Report zip size and SHA-256 in chat. Deliver zip +
report in chat; publish/push nothing.

## Working style

- Argue first (Step 1 file), then implement in the same chat.
- The owner has waited four invisible stages for this picture. Prefer a
  smaller renderer that definitely opens and flies over a grand one that
  might not compile on his machine. Boring, explicit Rust; every
  `unwrap` on a GPU call replaced by a handled error or justified.
- Never fake a screenshot, FPS number, or adapter name.
