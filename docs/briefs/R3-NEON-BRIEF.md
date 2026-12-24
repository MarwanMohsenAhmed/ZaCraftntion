# ZaCraftntion Rust — R3 Brief: `zc-meshing`

You are Neon, implementing one library of a clean Rust voxel engine for
Marwan (computer engineer). Read this whole brief plus the attached guides
before writing code.

## How this project works

The engine is built **library by library**. R0 `zc-registry` + `zc-world`,
R1 `zc-lighting`, and R2 `zc-terrain` are finished, tested, and documented.
You are receiving **only their guides** plus `docs/ARCHITECTURE.md` —
deliberately not their source. This guides-only method has integrated with
zero API changes three stages in a row; keep it that way.

Your sandbox will contain minimal **test doubles** named `zc-registry`,
`zc-world`, `zc-lighting`, `zc-terrain` implementing only the documented
API subset you use, same names/types/signatures/constants/builtin values
as the guides, laid out like the real repo so path dependencies match.
Doubles are labelled scaffolding, discarded on integration, contain no
meshing logic. Use only documented API; undocumented needs go in the
report under "Guide gaps", ambiguities under "Guide defects" with your
chosen interpretation. Never invent API silently.

`zc-meshing` depends on `zc-registry` and `zc-world` only (it reads
`SectionSnapshot`s). `zc-terrain` + `zc-lighting` may be
**dev-dependencies** for the integration fixture/benchmark. This chat
covers **only R3**: no renderer, no `wgpu`, no window, no textures/assets,
no physics/game code. Do not publish or push anything.

## Product context (locked)

Minecraft-style voxel world + Replay Studio in clean Rust; `wgpu` renderer
is the next stage (R4) and will consume your vertex format exactly as
documented in your guide, so the format is a contract, not an internal
detail. Native first, WebAssembly later; core crates portable (no GPU,
window, DOM, filesystem, threads, OS APIs); weak hardware first (Ryzen 5
3400G, integrated Vega on shared RAM, 16 GB) — vertex count and bytes per
vertex are performance on this machine, measure and report them;
deterministic output (same snapshot → identical vertex/index bytes);
English code/comments/docs; original assets only (no texture work here).

Visual fidelity context: the predecessor died of flat, wrong-looking
light. Per-vertex ambient occlusion and smooth sky/block light are not
polish in this engine; they are the product. A mesher that emits correct
counts but flat lighting fails this stage.

## Step 1 — Design note (short, before code)

Write `docs/MESHING-DESIGN-R3.md` (1–2 pages): vertex format and byte
layout with rationale, face-culling rule table per render layer/shape,
AO and smooth-light formulas, quad diagonal flip rule, water/slab/torch/
lantern geometry, determinism/order guarantees, allocation behaviour
(reusable output buffers), and any disagreement with this brief with
concrete reasons. Then implement. Do not stop after Step 1.

## Input and output contract

Input: `&SectionSnapshot` (18×18×18 padded blocks + sky/block light, from
the world guide) plus `&Registry`. The mesher never reads `World`
directly; snapshots are what make it parallelisable later.

Output: `SectionMesh` with separate geometry per render layer
(`Opaque`, `Cutout`, `Translucent`, `Fluid` — mirror the registry
`RenderLayer` naming from the guide) plus `MeshStats`. Expected surface:

- `Mesher` — reusable scratch/output buffers; `mesh_section(&mut self,
  snapshot: &SectionSnapshot, registry: &Registry) -> &SectionMesh`
  (or justified equivalent). Repeated calls reuse allocations after
  warm-up; state capacities behaviour in the guide.
- `Vertex` — `#[repr(C)]`, `Copy`, documented field order/offsets/stride,
  target ≤ 32 bytes. Must carry at least: position (section-local
  `0..=16` space, renderer adds section origin), face direction/normal,
  texture tile id + UV corner (tile-space UVs; atlas layout is R4's
  problem, but per-face tile selection — grass top vs side vs bottom —
  is yours: define the tile-id assignment table for the 25 builtin
  blocks in the guide, original naming, no Mojang assets), ambient
  occlusion level, sky light, block light. A tint/colour-multiplier
  channel for grass/leaves/water is allowed if justified and documented;
  biome tinting itself is later.
- Indices `u32`, two triangles per quad, consistent counter-clockwise
  winding viewed from outside the face (state the convention; R4 will
  enable backface culling based on it).
- `MeshStats` — quads/vertices/indices per layer and total, faces culled,
  empty-section flag; `Debug`/`Default`, documented fields.
- Deterministic iteration order (document it: e.g. YZX cell order, fixed
  direction order) so identical snapshots produce byte-identical output;
  provide or use a simple hash in tests to prove it.

No greedy meshing in R3: culled naive quads only. Greedy merging breaks
per-vertex AO/light and per-block tile variation; it is a later measured
optimisation if vertex counts demand it. Say so in the guide.

## Geometry and culling rules (locked unless Step 1 proves a fatal flaw)

- **Full opaque cubes** (opacity 15, face occlusion ALL): emit a face iff
  the neighbour cell does not occlude the shared face (neighbour is not a
  full opaque cube occluding its entry face). Two adjacent stone blocks
  share no internal faces.
- **Cutout (oak leaves):** emit a face iff the neighbour is not opaque
  and not leaves. Leaf-to-leaf internal faces are culled (fancy-graphics
  look without the vertex explosion); leaf-to-air/glass/water faces emit.
  State this choice in the guide.
- **Translucent (glass):** emit a face iff the neighbour is not glass and
  not opaque-occluding. Glass-to-glass internal faces culled; an opaque
  block's face against glass **is** emitted.
- **Fluid (water, lava):** no faces between same-fluid cells. Top face at
  height `14/16` when the cell above is not the same fluid, full height
  when it is; side faces span the actual fluid height of the cell;
  bottom face emitted against air/non-occluding below; side face against
  glass/air emitted, against opaque culled. Lava uses the same geometry
  (its emission is lighting's concern, already in the snapshot).
- **Slabs** (`oak_slab_bottom` / `oak_slab_top`): true half-cube geometry
  (correct extents on all six faces, side UVs cropped to the half —
  document UV choice). Culling: a slab face is culled only when the
  neighbour fully covers that face area (opaque cube, or the matching
  slab half against it); partial coverage still emits. A bottom slab on
  stone ground emits top + 4 half sides, no bottom.
- **Torch / lantern** (`NonFull` shape): small centred box geometry
  (torch roughly 2/16 wide, 10/16 tall from the floor; lantern a hanging
  box roughly 6/16 wide — state exact extents in the guide). All box
  faces emit unless the neighbour is opaque-occluding. Cross-plane
  plant geometry is a later registry/model stage; note the registry's
  missing model dimensions under Guide gaps.
- **Emissive full cubes** (glowstone, lit lamp, lava): geometry/culling
  as their layer/shape dictates; brightness comes from snapshot light
  values, not special-cased vertex colours. If you add an emissive flag
  channel for R4 bloom, justify it.
- Faces on the section border use snapshot padding for culling, AO, and
  light — a solid section surrounded by stone padding emits **zero**
  quads; a solid section with air padding emits exactly the outer shell.

## Ambient occlusion and smooth light (locked model)

- Per-vertex AO level `0..=3` by the standard voxel formula: for a face
  vertex, look at the two edge-neighbour cells and the corner cell in the
  plane of the face's outer neighbour; `ao = 0` if both edge cells
  occlude, else `3 - (side1 + side2 + corner)`. Occluder = block that
  occludes the face toward the meshed face (full opaque cubes; state
  whether leaves/slabs count and why — leaves counting as occluders
  usually looks wrong, slabs usually should count for their solid half).
- Quad diagonal flip: choose the triangulation diagonal by comparing
  opposite-corner AO sums (`a00 + a11` vs `a01 + a10`) so AO interpolates
  without a visible seam; document the tie rule.
- Smooth light: per-vertex sky and block light averaged from the outer
  cells touching that vertex (the face-neighbour cell plus the
  edge/corner cells in its plane), excluding occluding cells from the
  average; if all are occluding, fall back to the face-neighbour value.
  Rounding rule documented. Flat per-face light is not acceptable.
  The emitter's own cell light must not leak into its faces' vertices
  beyond what the outer cells hold.
- AO and light are separate channels; do not bake them into one colour.
  R4 combines them in the shader (day/night sky scaling needs sky light
  separate from block light).

## Fixtures and tests (exact counts/values, all must pass)

Build snapshots through documented world/registry/lighting/terrain APIs
on your doubles (or direct snapshot construction if the guide documents
it; otherwise via `World` + `build_section_snapshot`).

1. **Single stone cube** in air, uniform sky 15 / block 0: exactly
   6 quads, 24 vertices, 36 indices, all Opaque; every vertex AO = 3,
   sky = 15, block = 0; positions span exactly the unit cube; winding
   outward on all faces (assert via normal·cross > 0 per triangle).
2. **Two adjacent stone cubes:** exactly 10 quads; no internal faces.
3. **Solid section, air padding:** exactly `6 × 256 = 1536` quads.
   **Solid section, stone padding:** exactly 0 quads, empty flag set.
   **Empty section:** 0 quads, fast path, stats say so.
4. **Glass:** single glass cube 6 Translucent quads; two adjacent glass
   cubes 10 quads total (internal culled); stone beside glass: stone
   emits its face toward glass, glass does not emit toward stone —
   assert per-layer counts.
5. **Leaves:** 2×2×2 leaves block: exact quad count under the
   leaf-to-leaf culling rule (compute and state it); single leaves cube
   beside stone: no face toward stone.
6. **Water:** 3×1×3 water pool on stone floor with air above: top faces
   at `y = 14/16` relative height (assert vertex Y), side faces present
   on the pool boundary only, no bottom faces against stone, no internal
   faces; water column two high: upper cell top lowered, lower cell
   full-height sides, no horizontal face between them. Water beside
   glass and beside air side-face cases.
7. **Slabs:** bottom slab on stone: exactly 5 quads (top + 4 half sides)
   with correct extents; top slab under stone ceiling mirrored; two
   stacked bottom+top slabs in adjacent cells (full-cube equivalent
   column) culling counts stated and asserted; slab beside opaque cube
   at same level: side face culled or emitted per coverage rule, asserted.
8. **Torch/lantern:** exact quad counts and bounding extents; torch
   against a stone wall still emits all box faces except any your rule
   culls, asserted.
9. **AO corner:** stone floor with an L-shaped wall arrangement producing
   known AO values on specific floor-face vertices, including one
   `ao = 0` vertex (both edge occluders) and the diagonal-flip case:
   assert the four AO values and which diagonal was chosen.
10. **Smooth light gradient:** torch near a stone wall/floor (light values
    set via `zc-lighting` dev-dependency or hand-set snapshot light —
    state which): wall-face vertex block-light values strictly decrease
    with distance from the torch and match your documented averaging
    formula on at least four named vertices computed by hand in the test
    comments. Sky channel unaffected.
11. **Border correctness:** stone filling half a section up to the border
    with stone padding beyond: no faces on the border plane; same with
    air padding: border faces emitted with AO/light sampled from padding.
    Negative-coordinate section position case included.
12. **Determinism:** same snapshot meshed twice (and via a fresh `Mesher`)
    → byte-identical vertices/indices (hash compare); buffer reuse does
    not leak stale geometry when meshing a small section after a large
    one.
13. **Terrain integration (dev-dependencies):** generate + relight a 5×5
    chunk region with the fixed R2 seed, mesh every section: total
    quads/vertices/indices reported, every index < vertex count, all
    positions finite and within `0..=16`, no NaN, per-layer totals sum
    to the grand total, empty sections above terrain mesh to zero.
    Print the totals in the report; assert sanity bounds you state
    (e.g. average quads per non-empty surface section within a range).

## Benchmark example

`crates/zc-meshing/examples/bench_meshing.rs`, `std::time::Instant` only:
generate + relight the 5×5 fixed-seed region (dev-dependencies), mesh all
sections repeatedly, print ms per full region, µs per section, total
quads/vertices/indices per layer, vertex stride bytes and total vertex
buffer MiB for the region, and a mesh hash for determinism comparison.
Paste real output into the report with sandbox provenance labelled as not
the owner's 3400G/Vega. State what a 9×9-chunk view distance would cost in
vertex memory at your measured per-section average — R4 budgets from this.

## Guide (required deliverable)

`docs/guides/zc-meshing.md` following `docs/guides/README.md`: input/output
contract, **exact vertex byte layout** (field order, offsets, stride,
endianness assumption), tile-id assignment table for all 25 builtin
blocks and per-face selection rules, culling rule table, AO/smooth-light
formulas with rounding and flip rule, water/slab/torch/lantern geometry
extents, determinism and buffer-reuse guarantees, complexity/allocation,
fixture map with exact counts, known limits (no greedy meshing, no
cross-plant models, no biome tint, no animated water), and what
`zc-render` may rely on (winding, layer separation, section-local
positions, separate sky/block/AO channels).

## Acceptance gate

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run --release -p zc-meshing --example bench_meshing
```

All green, zero warnings, `unsafe_code = "forbid"`, `missing_docs` clean.
Then delete `target/` and package `zacraftntion-r3-meshing.zip` (excluding
`target/` and `.git`) containing: `crates/zc-meshing`, the labelled test
doubles, `docs/MESHING-DESIGN-R3.md`, `docs/guides/zc-meshing.md`, and
`R3-REPORT.md` (what was built, design decisions/deviations with
rationale, exact test inventory and count, benchmark + terrain totals +
mesh hash with provenance, vertex format summary, **Guide gaps** and
**Guide defects** sections, known limits, next-stage contract inputs for
`zc-render`). Report zip byte size and SHA-256 in chat. Deliver zip +
report in chat; publish/push nothing.

## Working style

- Argue first (Step 1 file), then implement in the same chat.
- Exact counts are the spec: if a fixture count surprises you, find out
  whether the rule or the code is wrong before adjusting the test, and
  say which it was in the report.
- If a requirement contradicts the guides, say so plainly, implement the
  smallest correct alternative, label the deviation. Never fake counts,
  benchmarks, or hashes.
- Boring, explicit Rust. Face tables as plain const data; no macro
  machinery beyond derives.
