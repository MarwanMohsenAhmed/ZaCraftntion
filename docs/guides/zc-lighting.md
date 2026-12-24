# Library Guide: `zc-lighting`

## 1. Purpose and Non-Goals

`zc-lighting` owns the deterministic Minecraft-style sky and block light propagation and removal algorithms for ZaCraftntion:
- Full multi-chunk relighting (`LightEngine::relight_chunks`, `LightEngine::relight_chunk`) with an O(1) uniform open-sky section fast path via `World::fill_section_sky_light` / `World::fill_section_block_light`.
- Incremental light updates after single-block edits (`LightEngine::on_block_changed`) across chunk and section borders, with channel-invariance skips and batched dirty-section flushing.
- Reusable scratch queues (`LightEngine`) and measurable operation counters (`LightStats`).

`zc-lighting` deliberately does **not** own:
- Light nibble arrays, heightmaps, or chunk storage (`zc-world` owns storage; `zc-lighting` reads and mutates it via documented accessors).
- Block definitions or light property tables (`zc-registry`).
- Coloured light, smooth lighting interpolation, vertex ambient occlusion, or GPU lightmaps (`zc-meshing`, `zc-render`).
- Terrain generation (`zc-terrain`) or simulation ticks (`zc-sim`).

## 2. Dependencies

- Internal crate dependencies:
  - `zc-registry` — `BlockStateId`, `Registry`, `BlockDef` (`opacity`, `emission`, `face_occlusion`, `occludes_face`), `face_mask`.
  - `zc-world` — `World`, `ChunkColumn`, `ChunkSection`, `BlockPos`, `ChunkPos`, `SectionPos`, `Direction`, heightmaps, and world constants.
- External crate dependencies: **none** (`std` only, including tests and benchmark example).
- Platform portability: no OS, filesystem, GPU, window, or thread dependencies; `wasm32`-ready.
- Safety: `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`.

## 3. Concepts and Invariants

- **Two independent channels (`0..=15`):** Sky light and block light are stored in `zc-world` nibble arrays and never interact directly.
- **Transfer rule (moving from cell `A` to adjacent cell `B` in direction `dir` across `Direction::ALL`):**
  - **Sky light:**
    - If `A` occludes exit face `dir.face_mask()` or `B` occludes entry face `dir.opposite().face_mask()`, transferred level is `0`.
    - Open-sky column exception: if `dir == Direction::Down && level(A) == 15 && opacity(B) == 0`, transferred level is `15`.
    - Otherwise: `level(A).saturating_sub(opacity(B).max(1))`.
  - **Block light:**
    - If `B` occludes entry face `dir.opposite().face_mask()`, transferred level is `0`.
    - Outgoing level from `A`: if `A` occludes exit face `dir.face_mask()`, `A`'s own `emission` still radiates from its outer surface (ensuring full-cube emitters such as glowstone and lit redstone lamps light adjacent cells regardless of `face_occlusion`); otherwise `max(level(A), emission(A))`.
    - Transferred level: `out_level.saturating_sub(opacity(B).max(1))`.
- **Sources:**
  - **Sky sources:** A virtual sky layer at `y = MAX_Y + 1` with sky level `15` transferring straight down under the sky rule (top slabs at `MAX_Y` block entry; leaves/water attenuate to 14; air/glass/bottom slabs pass 15), plus fixed border values from loaded neighbour chunks outside the relit region.
  - **Block sources:** Every cell whose block has `emission > 0` (even when `opacity == 15`, e.g. lava and glowstone), plus fixed border values from loaded neighbour chunks outside the relit region.
- **Fixed-point & determinism guarantee:** Both transfer rules are monotone on the finite lattice `0..=15`, so propagation converges to a unique maximum-over-paths fixed point. `LightEngine` canonicalizes chunk lists (`sort_unstable` + `dedup`) and expands neighbours in fixed `Direction::ALL` order, guaranteeing identical light values and `LightStats` regardless of input chunk order or `World` chunk insertion order.
- **Open-sky fast path:** In `relight_chunks`, Phase 1 resets block light to uniform `0` via `World::fill_section_block_light` and fills any section strictly above a chunk's maximum `light_blocking_height` via `World::fill_section_sky_light(spos, 15)` in O(1) with zero heap allocation, zero BFS visits, automatic 3×3×3 dirty marking (including diagonal corner chunks), and no-op suppression when a section is already uniformly at the target level.
- **Channel invariance skips:** In `on_block_changed`, the sky channel is skipped in O(1) when `(old.opacity, old.face_occlusion) == (new.opacity, new.face_occlusion)` (e.g. placing/removing torches or lanterns), and the block channel is skipped in O(1) when `(old.opacity.max(1), old.face_occlusion, old.emission) == (new.opacity.max(1), new.face_occlusion, new.emission)` (e.g. placing/removing water or leaves, or swapping opaque non-emitters).
- **Caller obligations:**
  - **Call order for edits:** Always apply `world.set_block(pos, new, registry)` **before** calling `engine.on_block_changed(world, registry, pos, old, new)`. Because `set_block` does not alter light arrays, `on_block_changed` relies on `world.get_*_light(pos)` still holding the pre-edit light level.
  - **Chunk loading:** Unloaded horizontal neighbours contribute `0` light (never `UNLOADED_SKY_LIGHT`). When a new chunk loads next to already-lit chunks, call `relight_chunks` on the newly loaded chunk (and include its loaded neighbours if emitters or overhangs inside the new chunk should illuminate across the seam).
  - **Dirty sections:** Both `relight_chunks` and `on_block_changed` mark every modified section plus all loaded face, edge, and diagonal corner neighbour sections whose 18×18×18 `SectionSnapshot` observes changed light (matching `zc-world`'s dirty contract), while skipping no-op uniform sections.

## 4. Public API Reference

### `LightStats`

```rust
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct LightStats {
    pub sky_cells_changed: u64,
    pub block_cells_changed: u64,
    pub cells_visited: u64,
    pub peak_queue_len: usize,
    pub skipped_unloaded_chunks: usize,
}
```
- `sky_cells_changed` / `block_cells_changed`: count of light-level writes that changed stored values (uniform section fills via `World::fill_section_*_light` count as `4096` if the section previously differed or had heap storage, `0` if already uniform at the target value).
- `cells_visited`: total BFS queue pops expanded across both channels (uniform open-sky sections contribute `0`; level-1 perimeter cells are not enqueued into the add BFS because they cannot transfer non-zero light).
- `peak_queue_len`: peak length reached by any single internal BFS queue during the call.
- `skipped_unloaded_chunks`: unique unloaded `ChunkPos` entries skipped by `relight_chunks`.

### `LightEngine`

```rust
#[derive(Clone, Debug, Default)]
pub struct LightEngine { /* private */ }

impl LightEngine {
    #[must_use]
    pub fn new() -> Self;

    pub fn relight_chunks(
        &mut self,
        world: &mut World,
        registry: &Registry,
        chunks: &[ChunkPos],
    ) -> LightStats;

    pub fn relight_chunk(
        &mut self,
        world: &mut World,
        registry: &Registry,
        chunk: ChunkPos,
    ) -> LightStats;

    pub fn on_block_changed(
        &mut self,
        world: &mut World,
        registry: &Registry,
        pos: BlockPos,
        old: BlockStateId,
        new: BlockStateId,
    ) -> LightStats;
}
```
- `new()`: O(1), zero allocations, holds no `World` reference.
- `relight_chunks`: infallibly recomputes sky and block light for all loaded chunks in `chunks`. Never panics (including at extreme `i32::MIN`/`i32::MAX` chunk/block coordinates). Skips unloaded chunks. Modifies only chunks in `chunks`; loaded neighbours outside `chunks` act as read-only fixed boundary sources.
- `relight_chunk`: thin wrapper calling `self.relight_chunks(world, registry, &[chunk])`.
- `on_block_changed`: infallibly updates sky and block light across all loaded chunks after `world.set_block`. No-op (zeroed `LightStats`) if `old == new`, `!pos.is_in_bounds()`, `!world.contains_chunk(pos.chunk_pos())`, or neither channel's optical properties changed. Never panics and never touches unloaded chunks.

### Usage Example

```rust
use zc_lighting::LightEngine;
use zc_registry::{builtin, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

let registry = Registry::builtin();
let mut world = World::new();
let cpos = ChunkPos::new(0, 0);
world.insert_chunk(cpos, ChunkColumn::new());

let mut lighting = LightEngine::new();
lighting.relight_chunk(&mut world, &registry, cpos);

let pos = BlockPos::new(8, 20, 8);
let old = world.set_block(pos, builtin::TORCH, &registry).unwrap();
let stats = lighting.on_block_changed(&mut world, &registry, pos, old, builtin::TORCH);
assert_eq!(world.get_block_light(pos), 14);
assert!(stats.block_cells_changed > 0);
```

## 5. Data Layout and Memory

Measured and test-enforced struct sizes on `x86_64` Linux (`rustc 1.100.1`):
- `LightStats`: **40 bytes** inline (`Copy`, 0 heap).
- `LightEngine`: **224 bytes** inline + reusable heap buffers:
  - `add_queue: VecDeque<BlockPos>` (12 bytes/entry)
  - `remove_queue: VecDeque<(BlockPos, u8)>` (16 bytes/entry)
  - `reseed_buf: Vec<(BlockPos, u8)>` (16 bytes/entry)
  - `relit_chunks: Vec<ChunkPos>` (8 bytes/entry), `relit_set: HashSet<ChunkPos, BuildHasherDefault<PosHasher>>`, `chunk_max_lb: Vec<i16>`
  - `dirty: DirtyTracker` (1-entry MRU `(SectionPos, u32)` cache + `HashMap<SectionPos, u32, BuildHasherDefault<PosHasher>>` for batched 27-bit exact face/edge/corner dirty flushing)
- **Allocation behaviour:** After warm-up, repeated `on_block_changed` and same-scale `relight_chunks` calls perform zero heap allocations inside `LightEngine` (only `zc-world` lazy nibble arrays allocate when a uniform section first becomes non-uniform).
- **Hot-path rule:** Keep one `LightEngine` instance per world/thread rather than constructing a fresh `LightEngine::new()` per edit.

## 6. Errors and Edge Cases

- All public APIs are infallible; no `Result` is returned and no invalid input causes a panic.
- **Unloaded chunks:** `relight_chunks` skips unloaded entries and counts unique skipped chunks in `skipped_unloaded_chunks`. `on_block_changed` returns default stats if `pos`'s chunk is unloaded, and never propagates into unloaded neighbour chunks.
- **Out-of-height positions (`y < MIN_Y` or `y > MAX_Y`):** `on_block_changed` is a clean no-op.
- **Extreme `i32` coordinates:** All neighbour chunk and block coordinate steps use checked arithmetic (`checked_add`, `checked_sub`, `BlockPos::checked_offset`) so `i32::MIN`/`i32::MAX` chunk or block boundaries never overflow or wrap.
- **Unknown `BlockStateId`:** If `Registry::get` returns `None`, `zc-lighting` falls back safely to air-like properties (`opacity = 0, emission = 0, face_occlusion = 0`).
- **Boundary seams:** Because unloaded chunks contribute `0` light, a border next to an unloaded chunk will temporarily lack cross-chunk illumination until the neighbour loads and the border is relit.

## 7. Testing

Test suite in `crates/zc-lighting/tests/lighting_tests.rs` (**22 integration tests + 1 crate doc-test = 23 tests, all passing**):
- `fixture_01_open_sky_and_fast_path` — flat stone floor, sky 15 down to ground, 0 inside stone, uniform sky-15 sections stay unallocated with `cells_visited == 0`.
- `fixture_02_torch_falloff` — unobstructed torch (14) exact Manhattan `14 - d` falloff.
- `fixture_03_glass_vs_stone_and_around_path` — glowstone (15) beside glass (14 -> 13) and stone (0 -> 0), plus carved around-path lighting beyond-stone cell to exact attenuated value (11).
- `fixture_04_leaves_shaft` — stone-walled shaft capped by oak leaves: 15 -> 14 -> 13 -> 12...
- `fixture_05_water_shaft` — stone-walled shaft filled with water: 15 -> 14 -> 13 -> 12...
- `fixture_06_slab_roof_and_horizontal_pass` — bottom slab (15 inside, 0 below), top slab (0 inside, 0 below), horizontal block light through bottom slab at cost 1 while blocking downward.
- `fixture_07_enclosed_cave` — stone box interior sky 0, torch lights interior without leaking outside.
- `fixture_08_removal_beside_stronger_source` — overlapping lantern (15) + torch (14); removing torch leaves exact lantern-only field with no 14-ghost; removing lantern zeroes all block light.
- `fixture_09_roof_place_and_remove` — incremental roof place darkens isolated shaft to 0; remove restores 15.
- `fixture_10_cross_chunk_positive_and_negative` — chunk `(0,0)` -> `(1,0)` torch + sky roof border edits, plus `(-1,-1)` negative-coordinate border place/remove.
- `fixture_11_incremental_equals_full_adversarial` — 3×3 chunks, 5 deterministic xorshift64 seeds × 350 adversarial edits (1,750 edits across borders, enclosed chambers, shafts, slabs, fluids, emitters) with mid-stream checkpoints every 70 edits (25 exhaustive cell-by-cell and `world_hash()` verifications).
- `fixture_12_determinism` — different chunk insertion orders and different `relight_chunks` slice orders produce identical light, `world_hash()`, and `LightStats`.
- `edge_cases_unloaded_oob_and_lava` — unloaded skip count, out-of-bounds/unloaded no-ops, lava (`opacity = 15, emission = 15`) lighting neighbours to 14.
- `unloaded_horizontal_neighbor_does_not_leak_sky_into_cave` — verifies `UNLOADED_SKY_LIGHT = 15` never leaks into an open cave border adjacent to an unloaded chunk.
- `external_loaded_neighbor_acts_as_fixed_boundary_source` — verifies loaded chunks outside `relight_chunks` act as read-only boundary sources.
- `incremental_slab_swap_and_max_y_virtual_sky` — verifies incremental bottom-slab placement (own sky stays 15 while shaft below zeroes), bottom↔top slab swap, and virtual sky edits at `y = MAX_Y`.
- `regression_c1_relight_dirties_diagonal_corners_and_skips_noop` — verifies `relight_chunk` marks all 4 diagonal corner neighbor chunks dirty on uniform and non-uniform changes and skips dirtying on unchanged uniform relights.
- `regression_c2_extreme_i32_coordinates_do_not_panic` — verifies `relight_chunks` and `on_block_changed` never panic at `i32::MIN`/`i32::MAX` chunk and block coordinates.
- `regression_m1_incremental_dirty_sections_match_world_contract` — verifies batched `DirtyTracker` marks all 8 corner-adjacent loaded sections for a corner cell light write.
- `regression_m2_channel_skip_on_optically_invariant_edits` — verifies `STONE -> DIRT` no-ops, `WATER` in a dark torch-lit cave skips block-light removal/relight, and `TORCH` under open sky skips sky-light BFS.
- `regression_m5_custom_blocks_and_extremes_adversarial` — verifies custom partial-opacity (`opacity = 4`), horizontal face occlusion (`POS_X`), `emission = 1`, and partial-occlusion emitters across `MIN_Y` (`-64`), negative-Y section seams, and `MAX_Y` (`191`) (300 adversarial edits matching full relight cell-for-cell).
- `documented_type_sizes` — pins `size_of::<LightStats>() == 40` and `size_of::<LightEngine>() == 224`.
- Crate-level doc-test in `src/lib.rs` — exercises `relight_chunk` and `on_block_changed` end-to-end.

### Benchmark (`crates/zc-lighting/examples/bench_lighting.rs`)

Measured in `--release` on sandbox VM (`Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, Linux `6.12.105+`, `rustc 1.100.1`; **not** the target Ryzen 5 3400G / Vega machine; standalone build against labelled minimal test doubles of `zc-registry` and `zc-world`):
- Workload: 5×5 chunks (25 chunks, 400 sections total, terrain height variation + trees + underground cave pocket + 8 torches). Post-relight world memory: `1,045,460` bytes; `225/400` sections remained unallocated uniform open-sky 15.
- `relight_chunks (25 chunks)`: `1 op` | `3.036 ms` | `3,035,651.0 ns/op` (`~0.12 ms/chunk`) | `visited=10540`, `sky_chg=1044802`, `blk_chg=8213`, `peak_q=2137`
- `incremental torch place`: `50 ops` | `7.191 ms` | `143,829.0 ns/op` (`~143.8 µs/op`) | `visited=2278`, `sky_chg=0`, `blk_chg=2776`, `peak_q=440`
- `incremental torch remove`: `50 ops` | `9.705 ms` | `194,108.8 ns/op` (`~194.1 µs/op`) | `visited=3241`, `sky_chg=0`, `blk_chg=3183`, `peak_q=532`
- `incremental roof place`: `50 ops` | `0.502 ms` | `10,031.0 ns/op` (`~10.0 µs/op`) | `visited=199`, `sky_chg=69`, `blk_chg=0`, `peak_q=130`

## 8. Known Limits and Extension Points

- **No coloured light:** Single 4-bit sky + 4-bit block channels matching Minecraft and `zc-world` nibble layout.
- **Boundary seams at unloaded chunks:** Unloaded chunks do not contribute light; callers must relight newly loaded borders.
- **Single-threaded synchronous API:** `LightEngine` mutates `&mut World` directly (no threading or async). For very large batch relights at scale, chunk-local pre-seeding or batched relight budgets can be layered on top by the scheduler.
- **No automatic light-array re-collapse on incremental edits:** Consistent with `zc-world`, incremental `on_block_changed` does not re-scan a 2,048-byte section to collapse back to uniform when a torch is removed. Full `relight_chunks` re-collapses uniform sections via `World::fill_section_*_light`.
- **Contracts for downstream stages:**
  - **`zc-terrain`:** Populate chunks via `ChunkColumn`/`World`, insert them into `World`, then call `LightEngine::relight_chunks` on the newly generated chunk batch (including loaded border neighbours when seamless cross-chunk lighting is needed).
  - **`zc-meshing`:** Consume `World::consume_dirty()` after lighting completes and build `SectionSnapshot`s; sky and block light nibbles are already consistent across section and loaded-chunk borders (including diagonal corners).

## 9. Versioning

- **Breaking changes:** Changing `LightEngine` / `LightStats` public signatures or fields, changing sky/block transfer rules or face-occlusion semantics, changing the `set_block`-before-`on_block_changed` call order, or breaking determinism across chunk insertion/slice orders.
- **On-disk/wire formats:** None defined by `zc-lighting`.
