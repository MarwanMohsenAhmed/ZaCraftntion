# ZaCraftntion Rust — R2 Brief: `zc-terrain`

You are Neon, implementing one library of a clean Rust voxel engine for
Marwan (computer engineer). Read this whole brief plus the attached guides
before writing code.

## How this project works

The engine is built **library by library**. R0 (`zc-registry` + `zc-world`)
and R1 (`zc-lighting`) are finished, tested, and documented. You are
receiving **only their guides** (`docs/guides/zc-registry.md`,
`docs/guides/zc-world.md`, `docs/guides/zc-lighting.md`) plus
`docs/ARCHITECTURE.md` — deliberately not their source code. The guides are
the contract; this method already worked for R1 (zero API changes on
integration).

Your sandbox workspace will contain minimal **test doubles** named
`zc-registry`, `zc-world`, and `zc-lighting` implementing only the
documented API subset you use, same crate names/types/signatures/constants
and builtin property values as the guides state, laid out exactly like the
real repo (`crates/zc-terrain`, `crates/zc-registry`, `crates/zc-world`,
`crates/zc-lighting`) so path dependencies are identical. On integration
the doubles are discarded and `zc-terrain` is re-verified against the real
crates. Therefore:

- Use **only** API documented in the guides. Anything undocumented goes in
  the report under "Guide gaps"; ambiguities under "Guide defects" with
  the interpretation you chose. Do not invent API silently.
- Test doubles are labelled scaffolding, not deliverables, and contain no
  terrain logic.
- `zc-terrain` depends on `zc-registry` and `zc-world` only.
  `zc-lighting` may be a **dev-dependency** for one integration test
  (generated cave darkness / surface sky), not a normal dependency:
  generation writes blocks, the caller relights.

This chat covers **only R2**: `zc-terrain`. No meshing, rendering, physics,
structures/villages, or game code. Do not publish or push anything.

## Product context (locked)

Minecraft-style voxel world + Replay Studio in clean Rust; `wgpu` renderer
later; native first, WebAssembly later; core crates portable (no window,
GPU, DOM, filesystem, threads, or OS APIs in `zc-terrain`); weak hardware
first (Ryzen 5 3400G, integrated Vega on shared RAM, 16 GB); deterministic
simulation/generation is a hard requirement; English code/comments/docs;
original assets only. World height `y = -64..=191`, sea level near 62–63,
surface terrain roughly `y = 58..=110` with occasional higher hills.

Available blocks are only the 25 builtin states in the registry guide
(stone, dirt, grass_block, sand, gravel, bedrock, cobblestone, oak_log,
oak_planks, oak_leaves, glass, water, lava, four ores, torch, lantern,
glowstone, slabs, lamps). There is no snow, ice, clay, cactus, tall grass,
or flower block. Design biomes within that palette and list missing blocks
you wanted under Guide gaps; do not invent registry entries.

## The core principle: pure world-space functions

Every generation decision must be a pure function of
`(seed, world coordinates)` — never of chunk generation order, never of a
per-chunk RNG stream consumed in sequence. Concretely:

- Height, biome, cave carving, and ore placement are functions of world
  `(x, y, z)` (hash/noise based), so chunk borders are seamless by
  construction.
- Features that span borders (trees, ore veins) are placed by evaluating
  deterministic feature origins in the neighbourhood around the chunk
  being generated and writing the parts that fall inside it. Generating a
  chunk alone must produce **byte-identical blocks** to generating it as
  part of a large region, in any order. This is the stage's key property
  test, equivalent to R1's incremental-equals-full gate.
- No `HashMap` iteration, wall clock, or thread scheduling may affect
  output. Float math: avoid transcendentals; prefer integer hashing and
  fixed-point or basic `f64` arithmetic, and state your cross-platform
  determinism reasoning in the design note. Same seed must give the same
  world hash on the owner's Windows machine and in your sandbox; the
  report must print the fixture hash so integration can compare.

## Step 1 — Design note (short, before code)

Write `docs/TERRAIN-DESIGN-R2.md` (1–2 pages): noise design (hash,
interpolation, octaves, frequencies, amplitudes), height/biome model,
cave and ore models, tree placement, border-feature handling, performance
approach (column-wise fill into a `ChunkColumn`, then insert — not
per-block `World::set_block` through the hash map), and any disagreement
with this brief with concrete reasons. Then implement. Do not stop after
Step 1.

## What to generate

- **Heightfield:** multi-octave value/gradient noise you implement
  yourself (zero external dependencies), domain-warped or
  continent/hills layered if you can justify it. Continents/oceans at
  large scale, hills at medium scale, detail at small scale. Adjacent
  columns must not cliff by more than a few blocks except in designated
  rocky terrain; state the bound your model gives and test it.
- **Biomes** from temperature/moisture (or equivalent) noise, at least:
  plains (grass, sparse trees), forest (grass, dense oak trees), desert
  (sand surface, no trees, gravel patches allowed), rocky hills
  (stone/gravel exposed at steep/high areas), ocean/lake (water fill to
  sea level, sand/gravel floor). Biome must be a pure function of `(x,z)`
  with smooth-ish borders; surface block transitions must not checkerboard
  per-column (blend or threshold with noise dithering you can explain).
- **Column layers:** bedrock floor at `y=-64` (roughness above it allowed,
  e.g. bedrock probability fading by `y=-60`, pure per-coordinate hash),
  stone body, 2–4 dirt under grass, sand under desert/beach, gravel
  patches underground and on rocky surface. Water fills air below sea
  level; no water above sea level except none. Lava only deep
  (cave floors / pockets below about `y=-45`), never on the surface.
- **Ores:** coal, iron, gold, diamond as small veins replacing stone only,
  depth-banded Minecraft-plausibly (coal shallow-to-deep, diamond only
  deep, e.g. below `y=0` with peak near bedrock). Veins crossing chunk
  borders must be seamless via the pure-function/neighbourhood rule.
  Report measured abundance per ore over a large sample (e.g. 16×16
  chunks) in the report; tests assert depth bands and abundance within
  stated bounds, not exact counts.
- **Caves:** 3D noise carving (thresholded fBm or worm-equivalent pure
  function) between about `y=-55` and a few blocks under the surface,
  with occasional surface entrances allowed but not a swiss-cheese
  surface. Caves must not carve bedrock, must not drain oceans (no
  carving that opens lake/ocean floors into air pockets under water —
  state your guard), and deep cave floors may hold lava pockets.
  Report carved-air fraction of underground volume over a sample.
- **Trees:** oak only: log trunk 4–6 high, leaves canopy roughly
  Minecraft oak shaped. Density by biome (forest ≫ plains > desert = 0,
  none in water). Deterministic spacing (jittered grid or local-maximum
  hash) so canopies do not merge into a solid leaf ceiling. Border
  canopies seamless per the core principle. Trees only on grass/dirt
  surface above sea level.
- **Spawn sanity helper:** a function that, given a seed, finds a
  reasonable spawn column near origin (above sea level, not in a cave
  mouth, gentle slope) by deterministic search — small, tested, and
  documented. The game stage will use it.

## Public API (propose exact signatures in Step 1, then keep them)

Expected surface:

- `TerrainConfig` — seed-independent knobs with `Default`: sea level,
  base height, height amplitude, cave density threshold, tree density
  scale, ore abundance scale. Documented ranges; invalid values clamped
  or rejected per your design note (state which).
- `TerrainGenerator::new(seed: u64, config: TerrainConfig)` — cheap,
  holds no world reference, reusable for any chunks in any order.
- `generate_chunk(&self, world: &mut World, registry: &Registry,
  pos: ChunkPos) -> TerrainStats` — builds the column offline, inserts
  it (replacing any existing column at that position; state this),
  recomputes heightmaps, marks the chunk dirty for meshing. Does **not**
  light; caller calls `LightEngine::relight_chunks` afterwards
  (document this contract, including relighting loaded neighbours when
  border light matters).
- `generate_region(&self, world, registry, chunks: &[ChunkPos]) ->
  TerrainStats` — thin loop over `generate_chunk`; result independent of
  slice order.
- Pure queries: `height_at(x, z) -> i32` (surface height before trees),
  `biome_at(x, z) -> Biome`, `find_spawn() -> BlockPos` (or justified
  equivalent). `Biome` is a documented enum.
- `TerrainStats` — chunks generated, blocks placed (total and/or by
  category: surface, stone, water, carved cave air, ore counts, trees),
  `Debug`/`Default`, documented fields.

No `unsafe`, zero external dependencies, no panics on any `ChunkPos`
(including extreme coordinates near `i32` limits — hash arithmetic must
wrap deliberately, not overflow-panic in debug).

## Fixtures and tests (all must pass)

1. **Determinism:** same seed, 5×5 chunks generated in two different
   orders → identical `world_hash()` and identical stats totals.
   Different seed → different hash.
2. **Chunk-alone equals region (key property):** generate chunk (2,-3)
   alone in one world and as part of a 7×7 region in another (same seed,
   at least two seeds) → every block in that chunk identical, including
   tree canopies and ore veins crossing its borders. Repeat for a chunk
   at negative coordinates.
3. **Height continuity:** over a 16×16-chunk sample, adjacent-column
   height difference exceeds your stated bound in at most a stated tiny
   fraction of pairs (rocky terrain), and never by an absurd cliff
   (state the absolute cap). Report min/mean/max surface height and the
   fraction of columns below sea level; assert they fall in sane ranges
   for the default config (some ocean, mostly land, hills present).
4. **Layers and water:** sampled columns: bedrock at `y=-64` everywhere;
   no air gaps inside the stone body except carved caves; grass/sand
   surface matches biome; water exactly fills below sea level where
   surface is under it and never appears above sea level; lava never
   above your deep bound.
5. **Biomes:** over a large sample (at least 32×32 chunks of biome
   queries, cheap pure function), every biome appears with a stated
   minimum share; desert columns have sand surface and zero trees in a
   generated desert chunk sample; forest tree count per chunk exceeds
   plains by a stated factor over samples.
6. **Ores:** over a 16×16-chunk generated sample: each ore count > 0,
   diamond only below its depth cap, coal more abundant than iron more
   than gold more than diamond (or your documented ordering), abundances
   within stated bounds; ores replace stone only (no ore floating in
   caves/air/water — sample-check neighbours or construction argument
   plus spot checks).
7. **Caves:** carved air exists underground in a sample region (fraction
   within stated bounds), no cave air at `y=-64`, surface-opening
   fraction small, no air pocket directly under ocean/lake water in
   sampled ocean columns. Integration test with `zc-lighting`
   dev-dependency: after relight, sampled deep cave cells have sky light
   0 and sampled surface cells have sky light 15.
8. **Trees:** generated forest sample contains complete trees (trunk
   column of logs with leaves canopy), no tree trunk in water/desert
   samples, canopy leaves do not replace stone/terrain blocks.
9. **Spawn:** `find_spawn` returns a column above sea level with solid
   surface and air above, deterministic for a seed, for several seeds.
10. **Extreme coordinates:** generating chunks at large positive/negative
    `ChunkPos` (e.g. ±1,000,000) does not panic and produces sane heights.

## Benchmark and visual sanity example

`crates/zc-terrain/examples/bench_terrain.rs`, `std::time::Instant` only:
generate 5×5 and 9×9 chunk regions (fresh world each), print elapsed,
ms/chunk, `TerrainStats`, world memory estimate, and the 5×5 fixture
`world_hash()` for a fixed seed (integration will compare this hash
against the real crates and the owner's machine). Also print an ASCII
heightmap and biome map (about 64×64 columns, one char per 4×4 columns or
similar) for the fixed seed so a human can see continents/hills/biomes
before any renderer exists. Paste both maps and numbers into the report
with sandbox provenance labelled as not the owner's 3400G/Vega.

## Guide (required deliverable)

`docs/guides/zc-terrain.md` following `docs/guides/README.md` section by
section: model and pure-function principle, noise/biome/cave/ore/tree
design with parameters, API reference with exact signatures, caller
contract (insert/replace semantics, relight afterwards, dirty marking),
determinism guarantees and float reasoning, performance, fixture map,
known limits (palette limits, no structures, no rivers unless you
implement them), and what `zc-meshing`/`zc-game` may rely on.

## Acceptance gate

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run --release -p zc-terrain --example bench_terrain
```

All green, zero warnings, `unsafe_code = "forbid"`, `missing_docs` clean.
Then delete `target/` and package `zacraftntion-r2-terrain.zip` (excluding
`target/` and `.git`) containing: `crates/zc-terrain`, the labelled test
doubles, `docs/TERRAIN-DESIGN-R2.md`, `docs/guides/zc-terrain.md`, and
`R2-REPORT.md` (what was built, design decisions/deviations with
rationale, exact test inventory and count, benchmark + ASCII maps +
fixture hash with provenance, measured ore/cave/biome statistics,
**Guide gaps** and **Guide defects** sections, known limits, next-stage
contract inputs for `zc-meshing`). Report zip byte size and SHA-256 in
chat. Deliver zip + report in chat; publish/push nothing.

## Working style

- Argue first (Step 1 file), then implement in the same chat.
- If a requirement is impossible or contradicts the guides, say so plainly
  in the report, implement the smallest correct alternative, label the
  deviation. Never fake a test, statistic, map, or count.
- Terrain quality is judged by the maps and statistics, not adjectives.
  If your heightmap looks like noise static or one giant blob, fix the
  frequencies before delivering; say what you changed.
- Boring, explicit Rust. Hash/noise helpers are plain functions with
  documented constants; no macro machinery.
