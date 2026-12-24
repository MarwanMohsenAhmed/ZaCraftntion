# Architecture Review — R0 (`zc-registry` + `zc-world`)

## 1. Verdict on the Crate Map and Starting Point

The 10-stage one-way crate DAG is sound, and starting with `zc-registry` + `zc-world` is the correct first cut. Every downstream subsystem (`zc-lighting`, `zc-terrain`, `zc-meshing`, `zc-physics`, `zc-sim`, `zc-replay`, `zc-save`) reads or mutates block state IDs, nibble light arrays, heightmaps, and dirty section sets. Locking coordinate math, memory layout, and determinism invariants before implementing propagation or meshing prevents cascading rewrites.

Keeping `zc-render` downstream of `zc-meshing` (consuming owned mesh output rather than borrowing world storage) enforces simulation/presentation separation and keeps core crates free of OS, window, GPU, and threading dependencies, preserving the `wasm32` target from day one.

## 2. Proposed Boundary Adjustments

No fatal flaw blocks R0 as specified. Three downstream boundary adjustments are recommended before those stages begin:

1. **`zc-save` and `zc-replay` must depend on `zc-registry` (not only `zc-world` / `zc-sim`).**
   - *Failure prevented:* `BlockStateId` values are sequential `u16` indices assigned at build time. Persisting raw `u16` IDs in saves or `.zcrep` files without serializing a `BlockStateId <-> key` palette table breaks every existing save and replay whenever a block is inserted or reordered in `Registry::builtin()`. Adding `zc-registry` to `zc-save` and `zc-replay` lets them write key-mapped palettes on disk while keeping `u16` flat arrays in RAM.
2. **`zc-world` mutators take `&Registry` as a parameter rather than owning `Registry`.**
   - *Failure prevented:* `ChunkColumn` maintains `motion_blocking` and `light_blocking` heightmaps on `set_block`, which requires looking up `BlockDef` properties. Storing `&'a Registry` inside `World` infects every downstream signature with a lifetime parameter; storing `Arc<Registry>` adds atomic refcounting and hides dependencies. Passing `&Registry` into `World::set_block` and `ChunkColumn::recompute_heightmaps` keeps `World` self-contained, single-owner, and zero-overhead while also enabling `WorldError::UnknownBlockState` validation.
3. **`zc-entities` will need read access to `zc-world` and `zc-registry`.**
   - *Failure prevented:* The table lists `zc-entities -> zc-physics, zc-sim`. Pathfinding, line-of-sight, and mob spawning require block/light queries directly against `World` and `Registry`. Either declare `zc-world` + `zc-registry` directly on `zc-entities` or expose them explicitly via `zc-physics` / `zc-sim`.

`docs/ARCHITECTURE.md` is left unchanged for R0 because none of these adjustments alter the R0 crate pair; they should be folded into `docs/ARCHITECTURE.md` when the corresponding later stages start.

## 3. R0 Design Risks and Mitigations

| Risk | Concrete Failure Mode | R0 Mitigation |
|---|---|---|
| **Border dirty propagation missing diagonals** | Smooth lighting and vertex AO in `zc-meshing` read a 3×3×3 neighborhood (`SectionSnapshot` padding `-1..=16`). Marking only 6 face-adjacent sections leaves stale AO on edge- and corner-adjacent sections. | `set_block`, `set_sky_light`, and `set_block_light` mark the containing section plus every loaded, in-bounds neighbor section whose 18×18×18 padded snapshot contains the edited coordinate (1 interior, 2 face, 4 edge, up to 8 corner sections). |
| **Sky light `None` allocation cliff on weak RAM** | If `Option<Box<[u8; 2048]>>` treats `None` strictly as `0`, every open-air section above terrain must allocate 2 KiB just to store uniform sky light `15` (~16–24 KiB wasted per chunk column). | Each `ChunkSection` stores a `uniform: u8` fill value alongside each `Option<Box<[u8; 2048]>>` nibble array. `fill_sky_light(15)` and `fill_block_light(0)` drop the heap buffer and store the uniform value inline. Fresh sections default to uniform `0` until `zc-lighting` runs. |
| **Unloaded chunk sky-light seams** | Returning `0` sky light for unloaded neighbor chunks causes black shadow walls along loaded chunk edges during meshing. | Unloaded horizontal neighbors and `y > MAX_Y` return sky light `15` (`UNLOADED_SKY_LIGHT`, `ABOVE_WORLD_SKY_LIGHT`); `y < MIN_Y` returns `0` (`BELOW_WORLD_SKY_LIGHT`); unloaded/out-of-bounds block light returns `0`. |
| **Negative coordinate truncation** | Rust `/` and `%` truncate toward zero (`-1 / 16 == 0`), mapping `-15..=15` into chunk `0` and corrupting negative coordinates. | All block-to-chunk/section/local conversions use `div_euclid(16)` and `rem_euclid(16)` (`(y - MIN_Y).div_euclid(16)` for section index `0..16`), explicitly tested at `-65, -64, -17, -16, -1, 0, 15, 16, 191, 192`. |
| **Non-deterministic `HashMap` iteration** | `std::collections::HashMap` randomizes hash seeds per process. Any algorithm or hash iterating chunks directly breaks replay determinism. | `World` exposes `sorted_chunk_positions()`, stores dirty sections in a `BTreeSet<SectionPos>` (inherently sorted by `(x, y, z)`), and `world_hash()` iterates chunks in sorted `(x, z)` order over logical block/light/heightmap state (independent of whether empty/uniform buffers are allocated or collapsed). |
| **Snapshot build cost** | Calling `World::get_block` 5,832 times per snapshot incurs 5,832 `HashMap` lookups per section. | `build_section_snapshot` resolves the 3×3 neighborhood of `Option<&ChunkColumn>` once (9 lookups total) and copies directly into an owned 18×18×18 YZX buffer. |

## 4. Deliberately Deferred Scope

**Locked spec deferrals (owned by later crates):**
- Sky/block light propagation and removal (`zc-lighting`).
- Terrain generation, noise, biomes (`zc-terrain`).
- Face culling, AO, vertex generation (`zc-meshing`) and `wgpu` rendering (`zc-render`).
- AABB collision, 20 TPS tick loop, fluids/redstone/entities (`zc-physics`, `zc-sim`, `zc-behavior`, `zc-entities`).
- Palette compression, chunk serialization, `.zcrep` format (`zc-save`, `zc-replay`).
- Full combinatorial blockstate property system (R0 uses explicit state entries such as `zc:oak_slab_bottom` / `zc:oak_slab_top` and `zc:redstone_lamp` / `zc:redstone_lamp_lit`).

**R0 proposals deferred until measured need:**
- Replacing `std::collections::HashMap` with a deterministic/faster integer hasher (`FxHashMap` or custom no-dep hasher): deferred to keep zero external dependencies and standard library simplicity until profiling in `zc-lighting` / `zc-terrain` shows `HashMap` lookup overhead matters.
- Separating `zc-meshing` output structs into a tiny `zc-mesh-types` crate if `zc-meshing` later acquires heavy dependencies.
- Multi-threaded world reads via read-only chunk handles: not needed while `SectionSnapshot` provides owned 18×18×18 copies for worker jobs.
