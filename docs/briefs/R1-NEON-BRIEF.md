# ZaCraftntion Rust — R1 Brief: `zc-lighting`

You are Neon, implementing one library of a clean Rust voxel engine for
Marwan (computer engineer). Read this whole brief plus the attached guides
before writing code.

## How this project works

The engine is built **library by library**. R0 (`zc-registry` + `zc-world`)
is finished, tested, and documented. You are receiving **only the guides**
for those crates (`docs/guides/zc-registry.md`, `docs/guides/zc-world.md`)
plus `docs/ARCHITECTURE.md` — deliberately not their source code. The guides
are the contract. Build `zc-lighting` against the documented API exactly.

Because you do not have the real dependency crates, your sandbox workspace
will contain minimal **test doubles** named `zc-registry` and `zc-world`
implementing only the documented API subset you use, with the same crate
names, types, signatures, constants, and builtin property values as the
guides state. Layout your sandbox exactly like the real repo
(`crates/zc-lighting`, `crates/zc-registry`, `crates/zc-world`) so path
dependencies are identical; on integration, the doubles are discarded and
`zc-lighting` is dropped next to the real crates and re-verified. Therefore:

- Use **only** API documented in the guides. If you need something the
  guides do not document, do not invent it silently: note it in the report
  under "Guide gaps" and use the smallest documented alternative.
- Test doubles must be clearly labelled as doubles in code and report.
  They are scaffolding, not deliverables, and must not contain lighting
  logic.
- Any place where a guide is ambiguous or self-contradictory goes in the
  report's "Guide defects" section with the interpretation you chose.
  This stage intentionally tests the guide system; finding defects is a
  success, hiding them is a failure.

This chat covers **only R1**: `zc-lighting`. No terrain, meshing, rendering,
physics, or game code. Do not publish or push anything.

## Product context (locked)

Minecraft-style voxel world + Replay Studio in clean Rust; `wgpu` renderer
later; native first, WebAssembly later; core crates portable (no window,
GPU, DOM, filesystem, threads, or OS APIs in `zc-lighting`); weak hardware
first (Ryzen 5 3400G, integrated Vega on shared RAM, 16 GB); deterministic
simulation is a hard requirement; English code/comments/docs; original
assets only.

Lighting fidelity is the reason this engine exists: the TypeScript
predecessor's flat, wrong light is what forced the rewrite. Correct
Minecraft-style sky/block light values in the world data are the product;
the renderer later only displays them.

## Step 1 — Design note (short, before code)

Write `docs/LIGHTING-DESIGN-R1.md` (1–2 pages): your propagation/removal
algorithm, queue design, how sky seeding works, boundary behaviour at
unloaded chunks, complexity and allocation behaviour, and any disagreement
with the model below with concrete reasons. Then implement. Do not stop
after Step 1.

## The light model (locked unless Step 1 proves a fatal flaw)

Two independent channels, levels `0..=15`: sky light and block light,
stored in `zc-world` nibble arrays via the documented accessors.

Transfer rule, moving from cell A to adjacent cell B (6-neighbourhood):

- If A's block occludes the exit face toward B, or B's block occludes the
  entry face, no light passes. (`BlockDef::occludes_face`, face masks from
  the registry guide. This is what makes a bottom slab block downward
  light while passing horizontal light.)
- Otherwise the level entering B is `level(A) - max(1, opacity(B))`,
  floored at 0. Examples: air/glass/slab opacity 0 → cost 1; leaves/water
  opacity 1 → cost 1; stone opacity 15 → cost 15 (effectively opaque).
- Sky exception: sky light at level 15 moving **straight down** into a
  cell with opacity 0 stays 15. This is the open-sky column. It does not
  apply horizontally, upward, or into opacity ≥ 1 (leaves/water shafts
  attenuate 14, 13, 12, …).
- A cell's block light is at least its block's `emission`, even if its
  opacity is 15 (lava: opacity 15, emission 15, lights its neighbours).
  A cell's sky light has no emission term.
- Final level of every cell is the maximum over all paths/sources under
  these rules. The algorithm must converge to that fixed point regardless
  of queue order; queue order itself must still be deterministic
  (fixed direction order) so stats and intermediate states are reproducible.

Sky sources: a virtual layer at `y = MAX_Y + 1` with sky level 15 above the
relit region, transferring down under the rules above (so a top slab's
occluded top face correctly keeps its cell dark in an isolated shaft, a
glass roof passes 15, a leaves layer attenuates). Loaded neighbour chunks
outside the relit region contribute their existing border values as fixed
boundary sources. Unloaded neighbour chunks contribute nothing except the
virtual sky layer above the region itself; document the resulting seam
behaviour and what the caller must do when a neighbour chunk loads
(relight the border). Block sources: every cell whose block has
`emission > 0`, plus fixed boundary values from loaded neighbours.

Fast path required: open-sky columns/sections above the light-blocking
heightmap must not be BFS-visited cell by cell if a uniform fill via the
documented section API achieves the same result. Report cells visited so
the optimisation is measurable, not claimed.

## Public API (propose exact signatures in Step 1, then keep them)

`zc-lighting` depends only on `zc-registry` and `zc-world`. Zero external
dependencies. No `unsafe`. Expected surface:

- `LightEngine` — owns reusable queues/scratch buffers so repeated updates
  do not allocate per call after warm-up. Construction is cheap; it holds
  no world reference.
- `relight_chunks(&mut self, world: &mut World, registry: &Registry,
  chunks: &[ChunkPos]) -> LightStats` — full recompute of both channels
  for the given loaded chunks (unloaded positions in the slice are skipped
  and counted in stats, not an error). Deterministic for any input order
  of the same chunk set.
- `on_block_changed(&mut self, world: &mut World, registry: &Registry,
  pos: BlockPos, old: BlockStateId, new: BlockStateId) -> LightStats` —
  incremental update **after** the caller has already applied
  `world.set_block`. Handles emitter placed/removed, opaque block placed
  in a lit area (removal + re-add from surviving sources), roof placed or
  removed over a column (sky column changes), and edits on chunk/section
  borders propagating into loaded neighbours. Must not touch unloaded
  chunks.
- `LightStats` — cells changed per channel, cells visited, peak queue
  length, skipped unloaded chunks; `Debug`, `Default`, documented fields.
- Convenience entry points only if they are thin wrappers over the above
  (e.g. single-chunk relight). No second algorithm.

Errors: prefer infallible APIs with stats over `Result` where the guides'
world accessors already define defaults; justify any `Result` you add.
No panics on out-of-height positions or unloaded chunks in
`on_block_changed` (no-op + stats).

## Fixtures (exact expected values, all must be tests)

Build fixtures through the documented world/registry API on your doubles.
Coordinates are yours to choose; expected levels are not.

1. **Open sky:** stone ground, air above. Air column sky = 15 all the way
   down to the cell above ground; inside stone sky = 0, block = 0.
2. **Torch falloff:** torch (emission 14) in open air: torch cell block =
   14, Manhattan distance `d` (unobstructed) = `14 - d` until 0.
3. **Glass vs stone:** glowstone (15) with a glass cell on one side and a
   stone cell on the other, isolated so no around-path exists: glass cell
   block = 14, cell beyond glass = 13; stone cell = 0, cell beyond stone
   = 0. Then open an around-path and show the beyond-stone cell lights
   only via that path at the exact path-attenuated value.
4. **Leaves shaft:** stone-walled vertical shaft capped by oak leaves:
   sky above leaves 15, leaves cell 14, air below 13, then 12, 11, …
5. **Water shaft:** same shaft filled with water below open sky: first
   water cell sky 14, then 13, 12, …
6. **Slab roof:** stone-walled shaft capped by `oak_slab_bottom`: sky
   above 15, slab cell 15, cell below slab 0. Capped by `oak_slab_top`:
   slab cell 0 (top face occluded), below 0. Horizontal light passes
   through a bottom slab sideways at cost 1 (separate small fixture).
7. **Cave:** fully enclosed stone box: interior sky = 0 everywhere; torch
   inside lights interior by rule 2 and leaks nothing outside the box.
8. **Removal beside a stronger source:** lantern (15) and torch (14)
   placed so their fields overlap; remove the torch via
   `on_block_changed`: every cell equals the lantern-only field exactly
   (no stale 14-ghost). Then remove the lantern too: all block light 0.
9. **Roof place/remove:** open column sky 15; place stone roof cell via
   incremental update: column below darkens to the exact side-path values
   of your fixture (isolated shaft → 0); remove it: column returns to 15.
10. **Cross-chunk:** torch at local x=15 of chunk (0,0) lights x=16.. in
    chunk (1,0) at exact falloff values; sky roof spanning the border
    darkens both sides; incremental edit at the border updates the
    neighbour chunk. Also negative-coordinate chunk (-1,-1) border case.
11. **Incremental ≡ full (the key property):** seeded deterministic PRNG
    (your own xorshift, fixed seed in code), 3×3 chunks, a few hundred
    random block edits (air/stone/glass/leaves/torch/glowstone/slabs)
    applied through `set_block` + `on_block_changed`; afterwards a full
    `relight_chunks` on a clone must produce identical sky and block
    light for every cell (compare exhaustively or via `world_hash` on
    doubles that implement it faithfully — exhaustive compare preferred).
    Run at least two seeds.
12. **Determinism:** same world built with chunks inserted in two
    different orders, relit with chunk lists in two different orders →
    identical light everywhere.

## Benchmark example

`crates/zc-lighting/examples/bench_lighting.rs`, `std::time::Instant`
only: build a 5×5-chunk terrain-like fixture (stone ground with height
variation, some trees = log+leaves, a cave pocket, scattered torches),
then time: full `relight_chunks` of all 25, incremental torch place,
incremental torch remove, incremental roof place over a column. Print
ops, elapsed, ns/op, and `LightStats` cells visited/changed for each.
Release mode; paste real output into the report with sandbox machine
provenance labelled as not the owner's 3400G/Vega.

## Guide (required deliverable)

`docs/guides/zc-lighting.md` following `docs/guides/README.md` section by
section: model and transfer rules, API reference with exact signatures,
boundary/unloaded behaviour, caller obligations (call order with
`set_block`, relight on chunk load), complexity/allocation, fixture map,
known limits (e.g. no coloured light, boundary seams), and what
`zc-terrain`/`zc-meshing` may rely on.

## Acceptance gate

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run --release -p zc-lighting --example bench_lighting
```

All green, zero warnings, `unsafe_code = "forbid"`, `missing_docs` clean.
Then delete `target/` and package `zacraftntion-r1-lighting.zip`
(excluding `target/` and `.git`) containing: `crates/zc-lighting`,
the labelled test doubles, `docs/LIGHTING-DESIGN-R1.md`,
`docs/guides/zc-lighting.md`, and `R1-REPORT.md` (what was built, design
decisions/deviations with rationale, exact test inventory and count,
benchmark output with provenance, **Guide gaps** and **Guide defects**
sections, known limits, next-stage contract inputs for `zc-terrain`).
Report zip byte size and SHA-256 in chat. Deliver zip + report in chat;
publish/push nothing.

## Working style

- Argue first (Step 1 file), then implement in the same chat.
- If a requirement is impossible or contradicts the guides, say so plainly
  in the report, implement the smallest correct alternative, label the
  deviation. Never fake a test, benchmark, or count.
- The removal algorithm is where lighting engines lie. Fixture 11 is the
  gate that catches it; make it genuinely adversarial (emitters removed
  inside enclosed spaces, roofs over shafts, border edits), not a
  victory lap.
- Boring, explicit Rust. Queue entries are plain data; no trait-object
  machinery, no macros beyond derives.
