# ZaCraftntion Rust — R0 Brief: Architecture Discussion + First Library

You are Neon, implementing one stage of a clean Rust voxel engine for
Marwan (computer engineer). Read this whole brief before writing code.

## How this project works (important)

This engine is deliberately **not** built as one large multi-phase project
in one pass. It is built **library by library**. Each library is designed,
implemented, tested, and documented before the next one starts. A large
library is split into stages, each with its own acceptance gate.

After each library, you must write a **complete guide** for it
(`docs/guides/<crate>.md`): architecture, every public type/function with
exact signatures, inputs, outputs, errors, invariants, memory layout,
limits. Later stages (possibly in fresh chats with no memory of this one)
will be briefed with these guides instead of the full source code. Write the
guides as contracts for a stranger, not as summaries for yourself.

This chat covers **only R0**: discuss the architecture briefly, then build
the first library unit, `zc-registry` + `zc-world`. Do not build lighting
algorithms, terrain, meshing, rendering, physics, UI, or any other crate.
If you think the order or boundaries are wrong, argue it in Step 1 with
reasons; then implement R0 as specified unless a flaw is fatal, in which
case state it plainly and implement the smallest correction.

## Product context

ZaCraftntion: a Minecraft-style playable voxel world + Replay Studio,
rewritten cleanly in Rust. A previous TypeScript version proved the features
but had weak world/lighting foundations; it is a behaviour reference only —
do not copy its code or structure by default.

Locked direction:

- Renderer later: `wgpu` + WGSL (Direct3D 12 / Vulkan / Metal / WebGPU).
  Not in R0.
- Native first for performance, WebAssembly build later. Core crates must
  stay portable: no window, GPU, DOM, filesystem, threads, or OS APIs in
  `zc-registry`/`zc-world`.
- Weak hardware first: Ryzen 5 3400G, integrated Vega using shared system
  RAM, 16 GB DDR4-2666. Compact data, no per-block objects, no allocation
  in hot paths.
- Deterministic simulation is a hard requirement (replay depends on it).
- Original assets only; no Mojang assets. Not relevant to R0 code, but the
  rule stands for the project.
- Code, comments, docs, and reports in English. No Arabic in code.

## Crate map (discuss in Step 1, then follow)

1. `zc-registry` + `zc-world` — definitions + world storage (**R0, this chat**)
2. `zc-lighting` — incremental sky/block light propagation
3. `zc-terrain` — seeded procedural generation
4. `zc-meshing` — CPU section meshing, AO, light attributes
5. `zc-render` — `wgpu` renderer
6. `zc-physics` + `zc-sim` — AABB collision, movement, 20 TPS tick
7. `zc-behavior` — fluids, redstone, falling blocks, TNT
8. `zc-entities` — mobs, AI, combat, drops, XP
9. `zc-replay` + `zc-save` — `.zcrep`, persistence
10. `zc-game` — window/input/UI/editor/Replay Studio composition root

Dependencies point one way down this list. The renderer never owns world
truth. `glam` will be the math library when vectors are needed; coordinates
and AABBs are our own types. No ECS framework until entities are designed.

## Step 1 — Architecture discussion (short, before code)

Write `docs/ARCHITECTURE-REVIEW-R0.md` (1–2 pages max):

- Your verdict on the crate map and on starting with registry+world.
- Any boundary you would move, with the concrete failure it prevents.
- Risks you see in the R0 design below (layout, API, determinism, memory),
  and how your implementation addresses each.
- What you deliberately defer, labelled as your proposal vs locked spec.

Keep it engineering-precise. No marketing language, no score out of 100.

## Step 2 — Implement R0

Create a Cargo workspace at the repository root:

```text
Cargo.toml            (workspace, resolver = "2", edition 2021)
crates/zc-registry/
crates/zc-world/
docs/ARCHITECTURE.md  (already exists in the repo; update only if Step 1
                       changes the map, with rationale)
docs/guides/zc-registry.md
docs/guides/zc-world.md
R0-REPORT.md
```

The repository already contains `README.md`, `docs/ARCHITECTURE.md`,
`docs/guides/README.md` (the guide format — follow it exactly), `.gitignore`,
and `LICENSE`. Keep them; extend, do not replace, unless Step 1 justifies it.

External dependencies: **none** for R0 (std only), including dev-dependencies
if you can avoid them. If you believe one is necessary, justify it in the
report with licence/maintenance notes. Benchmarks: a small example binary
using `std::time::Instant`, no criterion.

### `zc-registry` requirements

- `BlockStateId`: `#[repr(transparent)]` newtype over `u16`, `AIR = 0`,
  `const fn new`, `get()`. Copy/Eq/Hash/Ord.
- `RenderLayer` enum: `Opaque`, `Cutout`, `Translucent`, `Fluid` (adjust
  only with rationale).
- `BlockShape` or flags sufficient for later physics/meshing/lighting:
  full cube vs non-full, collision presence. Keep it minimal and honest;
  do not invent a full blockstate system.
- `BlockDef`: key (`&'static str`, e.g. `"minecraft:stone"` style namespaced
  keys are fine as identifiers), `opacity: u8` (0–15, light blocked),
  `emission: u8` (0–15), per-face light occlusion (mask `u8`, 6 bits),
  render layer, shape/collision flags, `hardness: f32`, tool tag (small
  enum or `&'static str` — justify).
- `Registry`: builder or register API that assigns sequential IDs starting
  at 1 (0 reserved for air, pre-registered), rejects duplicate keys and
  out-of-range opacity/emission with a typed error (no panics on bad input),
  lookup by ID (O(1)) and by key, iteration in ID order, `len`.
- `Registry::builtin()` (name flexible): a seed set of roughly 24 blocks
  covering the property space: air, stone, dirt, grass_block, sand, gravel,
  bedrock, cobblestone, oak_log, oak_leaves, oak_planks, glass, water, lava,
  coal_ore, iron_ore, gold_ore, diamond_ore, torch, lantern, glowstone,
  oak_slab (bottom), oak_slab_top or equivalent state pair, redstone_lamp,
  redstone_lamp_lit. Property values must be Minecraft-plausible (torch
  emission 14, glowstone 15, leaves opacity 1, water opacity 1–2 with fluid
  layer, glass opacity 0, slab occludes only its solid faces, etc.). State
  any value you are unsure of in the guide instead of guessing silently.
- The registry is immutable after build (build → freeze), so IDs are stable
  for a session and safe to store in world data and replays.

### `zc-world` requirements

Depends only on `zc-registry`.

- Coordinates: `BlockPos { x, y, z: i32 }`, `ChunkPos { x, z: i32 }`,
  `SectionPos { x, y, z: i32 }` (y = section index), `Direction` (6 faces)
  with offset/normal/opposite. Conversions block↔chunk/section must be
  correct for negative coordinates (floor division, not truncation) and
  tested at boundaries (-1, -16, -17, 15, 16).
- Constants: `MIN_Y = -64`, `MAX_Y = 191`, `WORLD_HEIGHT = 256`,
  `SECTION_COUNT = 16`, `SECTION_SIZE = 16`.
- `ChunkSection`: blocks as `Option<Box<[u16; 4096]>>` (None = all air),
  sky light and block light as nibble storage `Option<Box<[u8; 2048]>>`
  with a documented uniform/default semantics. Track non-air count so a
  section collapses back to empty when its last block is removed. Index
  layout (e.g. YZX) chosen once, documented, and used everywhere through
  one index function.
- `ChunkColumn`: 16 sections, heightmaps (at least motion-blocking and
  light-blocking, `[i16; 256]` each or justified equivalent), per-column
  dirty tracking if useful. Heightmap semantics documented precisely
  (stored value = highest relevant Y, or Y+1 — pick one, document, test).
- `World` (name flexible, e.g. `ChunkStore`): `HashMap<ChunkPos, ChunkColumn>`
  or justified alternative. API must include:
  - insert/remove/get chunk column; loaded-chunk count and iteration that
    can be made deterministic (sorted positions helper).
  - `get_block(BlockPos) -> BlockStateId`: air for unloaded chunk or
    out-of-height Y. Never panics.
  - `set_block(BlockPos, BlockStateId) -> Result<BlockStateId, WorldError>`:
    returns previous block; typed error for unloaded chunk / out-of-height;
    updates section non-air count, heightmaps, and dirty set.
  - Dirty sections: editing marks the containing section dirty, plus the
    neighbouring section across any border the block touches (x/z chunk
    borders and y section borders, including diagonal-adjacent sections if
    your meshing/lighting contract needs them — decide, document, test).
    `consume_dirty() -> Vec<SectionPos>` (deterministic order) and a
    non-consuming check.
  - Light accessors: `get_sky_light` / `set_sky_light`,
    `get_block_light` / `set_block_light` at block positions, values 0–15,
    documented defaults for unloaded/out-of-height (sky default matters for
    meshing padding — choose and justify). Storage only; **no propagation
    algorithm in R0** (that is `zc-lighting`).
  - `SectionSnapshot`: owned 18×18×18 padded copy around a section
    (blocks + sky light + block light) for meshing/lighting workers,
    with accessor by local coords -1..=16. Padding values for unloaded
    neighbours documented. Building a snapshot must not borrow the world.
  - Deterministic `world_hash()`: same operations in any chunk insertion
    order → same hash; different block/light/heightmap state → different
    hash with overwhelming probability. Implement a small documented hash
    (e.g. FNV-1a over a canonical byte stream); no external crate.
  - Memory accounting: `memory_bytes()` estimate per world/column/section
    so later stages can budget against 16 GB shared RAM.
- Errors: one typed `WorldError` enum (and registry equivalent), `Display`,
  no `unwrap`/`expect` on user input paths. Internal invariants may assert,
  with messages.
- No `unsafe` unless justified in the report with the invariant it relies
  on; safe code is expected to be fast enough here.
- `#[must_use]` where ignoring a result is a bug; `Debug` on public types;
  doc comments on every public item (the guides expand on them).

### Tests (minimum, all must pass)

Registry: air is 0; sequential IDs; duplicate key rejected; opacity/emission
range rejected; lookup by key and ID agree; builtin set covers emission,
transparency, fluid, slab face occlusion cases.

World: negative coordinate conversions; set/get round-trip across chunk and
section borders; get from unloaded = air; set into unloaded/out-of-height =
typed error, state unchanged; section collapse after removing last block;
heightmap rises/falls correctly including removing the top block; dirty set
contains exactly the expected sections for interior, face-border, edge, and
corner edits; light set/get nibble packing does not corrupt neighbours;
snapshot padding matches neighbour chunk data and documented defaults;
world hash is insertion-order independent and changes on block and light
edits; memory estimate matches allocated sections.

Add property-style loops where cheap (e.g. fill a section with a pattern,
verify every cell). Test count and names go in the report.

### Benchmark example

`crates/zc-world/examples/bench_world.rs`: build a 5×5-chunk world with a
simple terrain-like fill, then time: bulk set_block, bulk get_block,
snapshot building for all non-empty sections, world_hash. Print operations,
elapsed, and ns/op. Run it in release mode and paste the real output into
`R0-REPORT.md` with the machine/environment noted as your sandbox (not the
owner's Vega machine — label provenance exactly).

### Guides (required deliverables)

`docs/guides/zc-registry.md` and `docs/guides/zc-world.md`, following
`docs/guides/README.md` section by section. Every public item documented
with exact signature, inputs, outputs, errors/panics, invariants, layout,
complexity where relevant, examples for main entry points, known limits,
and what the next crates (`zc-lighting` first) may rely on.

## Acceptance gate

Run and report exact output summaries for:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run --release -p zc-world --example bench_world
```

All green, zero warnings. Then delete the `target/` directory (your Task
workspace is finite; build caches must not accumulate), and package:

- `zacraftntion-r0-world.zip` — full repo tree excluding `target/` and `.git`
- `R0-REPORT.md` — also inside the zip: what was built, architecture
  decisions and deviations from this brief with rationale, exact test count,
  benchmark output with provenance, guide completeness statement, known
  limits, and the exact next stage (`zc-lighting`) contract inputs.
- Report the zip byte size and SHA-256 in chat.

Do not publish anything, do not push to GitHub, do not create accounts.
Deliver the zip and report in this chat.

## Working style

- Argue first (Step 1 file), then implement. Do not stop after Step 1.
- If a requirement is impossible or self-contradictory, say so plainly in
  the report, implement the smallest correct alternative, and label the
  deviation. Never fake a test, benchmark, or count.
- Prefer boring, explicit Rust over clever abstractions. This code is the
  foundation every later library stands on; clarity beats brevity.
