# Roast & Fix Audit: `zc-lighting`

**Reviewer:** Neon (independent audit)  
**Target crate:** `crates/zc-lighting` (`src/lib.rs`, `src/engine.rs`, `src/transfer.rs`, `src/stats.rs`, `tests/lighting_tests.rs`, `examples/bench_lighting.rs`, `docs/guides/zc-lighting.md`)  
**Dependencies:** `zc-registry`, `zc-world` (unmodified; standalone verification built against clearly labelled minimal test doubles reconstructed from `docs/guides/zc-registry.md` and `docs/guides/zc-world.md`)  
**Sandbox provenance:** Linux `6.12.105+` `x86_64`, `Intel(R) Xeon(R) Platinum 8481C` (2 vCPU), `rustc 1.100.1 (20ddd0171 2026-11-25)` (**not** the target Ryzen 5 3400G / Vega hardware)

---

## Executive Summary

`zc-lighting`'s core transfer math (`transfer.rs`) and monotone fixed-point design are solid — the incremental-equals-full invariant held across all original fixtures, and the open-sky uniform fast path preserves unallocated sky-15 sections as intended. However, the audit uncovered **two Critical correctness/safety defects**, **five Major performance, lint, and test-coverage failures**, and **three Minor issues**:

1. **`relight_chunks` broke `zc-meshing`'s dirty-section contract** by bypassing `World::fill_section_*_light` and manually marking only the 4 face-adjacent neighbor chunks dirty — **missing all 4 diagonal corner neighbor chunks** whose 18×18×18 `SectionSnapshot`s sample corner light, while unconditionally over-dirtying unchanged uniform sections.
2. **`relight_chunks` violated its "Never panics" guarantee** via four unchecked `i32` neighbor additions (`+ dx`, `+ dz`, `BlockPos::offset`) that panic in debug builds (and silently wrap across the world in release builds) at extreme `i32` coordinates.
3. **The incremental BFS hot path burned 21–28 `World` HashMap lookups and 1–8 `BTreeSet` dirty insertions per visited cell**, enqueued ~678 useless level-1 perimeter cells per torch (~20% of the octahedron), and triggered full ~3,000-cell block-light removal+relight storms when placing `WATER` or `OAK_LEAVES` (`opacity 0 -> 1`) even though block light is invariant under `opacity 0 <-> 1`.
4. **`relight_chunks` performed ~716,800 redundant `World::get_chunk` HashMap lookups** inside the innermost 4,096-cell emitter scan loop and per-cell `World::set_sky_light` calls in `fill_open_sky_columns`.
5. **The crate failed `cargo clippy --all-targets -- -D clippy::pedantic -D warnings` with 55 errors** (30 in `src/engine.rs` + 25 in `tests/lighting_tests.rs`), and its test suite had **zero dirty-section assertions**, **zero extreme-coordinate tests**, **zero custom-block tests**, and **zero doc-tests**.

All Critical, Major, and cheap safe Minor issues have been **fixed and verified**.

---

## Findings

### Critical

#### [C-1] `relight_chunks` bypasses `World::fill_section_*_light`, misses diagonal corner chunk dirtying, and over-dirties unchanged sections
- **Location:** `crates/zc-lighting/src/engine.rs:117-156` (before fix)
- **Evidence:**
  - Lines 127 & 140 called `sec.fill_block_light(0)` and `sec.fill_sky_light(target_sky)` directly through `world.get_chunk_mut(cpos)`, bypassing `World::fill_section_block_light` and `World::fill_section_sky_light`.
  - Lines 148-155 compensated by calling `world.mark_chunk_dirty(cpos)` and looping only over `HORIZONTAL_DIRS` (`South`, `North`, `East`, `West`).
  - Per `docs/guides/zc-world.md:41-42`, `zc-meshing`'s 18×18×18 `SectionSnapshot` includes face, edge, **and corner** neighbors (3×3×3 neighborhood). A light change at `(15, y, 15)` in chunk `(0, 0)` is sampled by diagonal chunk `(1, 1)` at snapshot local `(-1, ly, -1)`. Chunk `(1, 1)` was **never** marked dirty by `relight_chunk((0, 0))`.
  - Conversely, calling `relight_chunk` on an already-lit or all-open-sky chunk unconditionally marked up to 80 sections dirty even when zero light values changed.
- **Fix (Implemented):** Replaced direct `ChunkSection::fill_*_light` + manual `mark_chunk_dirty` with `World::fill_section_block_light` and `World::fill_section_sky_light`, paired with exact 27-bit face/edge/corner dirty tracking (`DirtyTracker`) for non-uniform writes in Phases 2–3. Verified by `regression_c1_relight_dirties_diagonal_corners_and_skips_noop`.

#### [C-2] Unchecked `i32` coordinate arithmetic panics in `relight_chunks`
- **Location:** `crates/zc-lighting/src/engine.rs:151, 314-315, 438, 481` (before fix)
- **Evidence:**
  - `docs/guides/zc-lighting.md:100` guaranteed `relight_chunks` never panics, and `zc-world` explicitly hardened its coordinates for `i32::MIN`/`i32::MAX` (`docs/guides/zc-world.md:28, 43, 337`).
  - Lines 151 & 438 computed `ChunkPos::new(cpos.x + dx, cpos.z + dz)` unchecked; lines 314-315 computed `wx + dx` / `wz + dz` unchecked; line 481 called unchecked `in_pos.offset(dir)`.
- **Fix (Implemented):** Replaced all unchecked neighbor coordinate steps with `checked_add`/`checked_sub` (`step_horizontal_local`) and `BlockPos::checked_offset`. Verified by `regression_c2_extreme_i32_coordinates_do_not_panic`.

---

### Major

#### [M-1] Incremental BFS pays 21–28 `World` HashMap lookups and 1–8 `BTreeSet` dirty inserts per visited cell, plus enqueues useless level-1 perimeter cells
- **Location:** `crates/zc-lighting/src/engine.rs:540-576, 619-664, 681-713` (before fix)
- **Evidence:**
  - Each popped cell in `drain_add_bfs` performed 21–28 `World` HashMap lookups and 1–8 `BTreeSet::insert` dirty calls per light write.
  - Baseline (`--release`): `incremental torch place` = `370.9 µs/op` (`visited=2783`), `incremental torch remove` = `317.7 µs/op` (`visited=3362`).
  - 76.5% of cells (`1 <= lx <= 14 && 1 <= lz <= 14`) have all 6 neighbors in the same `ChunkColumn`.
  - `drain_add_bfs` enqueued level-1 cells (`incoming == 1`), wasting ~678 BFS pops per torch (>20% of the octahedron) even though level-1 cells can never transfer non-zero light (`1 - max(1, opacity) == 0`).
  - Removal BFS called `world.get_block(next)` on every zeroed sky cell even though sky intrinsic sources only exist at `y == MAX_Y`.
- **Fix (Implemented):**
  1. Single-chunk direct borrow fast path (`world.get_chunk_mut(cpos)`) for interior cells and same-chunk edges of border cells in both `drain_add_bfs` and `drain_remove_bfs`.
  2. Reusable `DirtyTracker` with 1-entry MRU `(SectionPos, u32)` cache + branchless 27-bit exact face/edge/corner mask flushed once per affected section to `world.mark_section_dirty`.
  3. Skip enqueuing `incoming <= 1` in add BFS (mathematically exact for both channels).
  4. Skip `get_block` for sky intrinsic check when `y != MAX_Y`.
  - Verified by `regression_m1_incremental_dirty_sections_match_world_contract` and before/after benchmarks (2.58× faster torch place, 1.64× faster torch remove, 1.98× faster roof place).

#### [M-2] `on_block_changed` runs unnecessary full-channel updates (including ~3,000-cell block-light storms on `AIR -> WATER/LEAVES`)
- **Location:** `crates/zc-lighting/src/engine.rs:197-221, 526-533` (before fix)
- **Evidence:**
  - Placing/removing `TORCH`/`LANTERN` still ran sky BFS despite identical `(opacity, face_occlusion)`.
  - Placing `WATER` or `OAK_LEAVES` (`opacity: 0 -> 1`) inside a torch's radius triggered `opacity_increased = true` -> full block-light removal + re-propagation (~3,000 cells) even though `transfer_block` uses `opacity.max(1)` (`max(1, 0) == max(1, 1) == 1`).
  - Swapping optically identical blocks (`STONE <-> DIRT`) ran both channels.
- **Fix (Implemented):** Early-skip sky channel when `(old.opacity, old.face_occlusion) == (new.opacity, new.face_occlusion)`; early-skip block channel when `(old.opacity.max(1), old.face_occlusion, old.emission) == (new.opacity.max(1), new.face_occlusion, new.emission)`; use `new.opacity.max(1) > old.opacity.max(1)` for block `opacity_increased`. Verified by `regression_m2_channel_skip_on_optically_invariant_edits`.

#### [M-3] `relight_chunks` performs ~716k redundant HashMap lookups in emitter scan and per-cell `World::set_sky_light` in `fill_open_sky_columns`
- **Location:** `crates/zc-lighting/src/engine.rs:227-264, 374-414` (before fix)
- **Evidence:**
  - `seed_and_propagate_block_region` called `world.get_chunk(cpos).section(sy)` inside the innermost 4,096-cell loop (~716,800 lookups for 25 chunks).
  - `fill_open_sky_columns` called `world.set_sky_light` per cell (~120,000 HashMap + `BTreeSet` calls).
  - `relit_set` used SipHash (`RandomState`).
- **Fix (Implemented):** Hoisted `ChunkColumn`/`ChunkSection` borrows outside inner loops, wrote via `&mut ChunkColumn` + `DirtyTracker`, and switched `relit_set` to a zero-dependency integer mixer (`PosHasher`). Full 25-chunk relight dropped from `9.296 ms` to `3.036 ms` (**3.06× faster**).

#### [M-4] Fails `cargo clippy --all-targets -- -D clippy::pedantic -D warnings` (55 errors total)
- **Location:** `crates/zc-lighting/src/engine.rs` (30 errors), `crates/zc-lighting/tests/lighting_tests.rs` (25 errors)
- **Evidence:** Missing `#[must_use]` on `LightEngine::new()`, plus 54 pedantic cast lints (`cast_possible_truncation`, `cast_possible_wrap`, `cast_sign_loss`).
- **Fix (Implemented):** Added `#[must_use]` to `LightEngine::new()` and eliminated all lossy casts cleanly across lib, tests, and examples. `cargo clippy -p zc-lighting --all-targets --no-deps -- -D clippy::pedantic -D warnings` now passes with 0 warnings/errors.

#### [M-5] Test coverage holes: dirty-section contract, extreme coordinates, custom blocks, weak `fixture_11` bounds, and zero doc-tests
- **Location:** `crates/zc-lighting/tests/lighting_tests.rs`, `crates/zc-lighting/src/lib.rs`
- **Evidence:** Zero dirty-section assertions, zero `i32::MIN`/`i32::MAX` tests, zero custom-block (`opacity 2..=14`, horizontal `face_occlusion`) tests, `fixture_11` only edited `y in 0..=18` with end-only checks, and `0` doc-tests.
- **Fix (Implemented):** Added 6 targeted regression tests, expanded `fixture_11` to 5 seeds × 350 edits (1,750 edits) with mid-stream checkpoints every 70 edits (25 exhaustive verifications), added a 300-edit custom-block + `MIN_Y`/`MAX_Y`/negative-Y-seam adversarial test, and added a compiling crate-level doc-test in `src/lib.rs`.

---

### Minor

#### [m-1] `LightStats::peak_queue_len` doc comment contradicted code and guide
- **Location:** `crates/zc-lighting/src/stats.rs:26`
- **Evidence:** Doc said "Peak combined length reached by any internal BFS queue", while code and `zc-lighting.md:63` track per-queue peak length.
- **Fix (Implemented):** Aligned `stats.rs` doc comments with code and `World::fill_section_*_light`.

#### [m-2] Guide vs. code drift
- **Location:** `docs/guides/zc-lighting.md`
- **Fix (Implemented):** Updated `docs/guides/zc-lighting.md` to match the fixed code, `World::fill_section_*_light` usage, 3×3×3 dirtying, `LightEngine = 224 B`, 23 tests, and updated benchmark numbers.

#### [m-3] Scratch buffer retention & caller-order footgun (Deferred)
- **Location:** `crates/zc-lighting/src/engine.rs:28-35, 184-191`
- **Status:** **Deferred** — preserving public API and zero-alloc hot paths per brief. See Future Proposals below.

---

## Findings Status Table

| ID | Severity | Summary | Status |
|---|---|---|---|
| C-1 | Critical | `relight_chunks` bypassed `World::fill_section_*_light`, missed diagonal corner dirtying, over-dirtied no-ops | **Fixed** |
| C-2 | Critical | Unchecked `i32` neighbor arithmetic panicked at extreme coordinates | **Fixed** |
| M-1 | Major | Per-cell `World` HashMap + `BTreeSet` overhead & level-1 enqueues in incremental BFS | **Fixed** |
| M-2 | Major | Redundant channel work on invariant edits (incl. `AIR -> WATER/LEAVES` block-light storm) | **Fixed** |
| M-3 | Major | ~716k redundant HashMap lookups in `relight_chunks` emitter scan + per-cell sky fills | **Fixed** |
| M-4 | Major | 55 `clippy::pedantic -D warnings` errors across lib & tests | **Fixed** |
| M-5 | Major | Test holes (dirtying, extreme coords, custom blocks, `fixture_11` mid-stream/Y-bounds, doc-test) | **Fixed** |
| m-1 | Minor | `LightStats::peak_queue_len` doc wording mismatch | **Fixed** |
| m-2 | Minor | `docs/guides/zc-lighting.md` drift vs. code | **Fixed** |
| m-3 | Minor | Scratch buffer retention & `on_block_changed` caller-order footgun | **Deferred** (API preserved) |

---

## Public API Changes

- **Breaking changes:** **None.** All public types, fields, and method signatures (`LightEngine`, `LightStats`, `new`, `relight_chunks`, `relight_chunk`, `on_block_changed`) are 100% preserved.
- **Non-breaking attribute addition:** Added `#[must_use]` to `LightEngine::new()`.
- **Struct size change:** `LightEngine` inline size changed from `184 B` to `224 B` (+40 B for the reusable `DirtyTracker` scratch buffer); `LightStats` remains `40 B`.

---

## Verification Results (Before vs. After)

### Gates
- `cargo fmt -p zc-lighting -- --check`: **PASS**
- `cargo clippy -p zc-lighting --all-targets --no-deps -- -D clippy::pedantic -D warnings`: **Before: 55 errors** → **After: 0 errors, 0 warnings**
- `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`, zero new external dependencies: **PASS**

### Test Counts
| Suite | Before | After |
|---|---|---|
| Integration tests (`tests/lighting_tests.rs`) | 16 passed | **22 passed** (+6 regression tests) |
| Doc-tests (`src/lib.rs`) | 0 | **1 passed** |
| **Total** | **16** | **23** |
| Incremental-equals-full adversarial coverage | 3 seeds × 350 edits (1,050 edits, 3 end-only checks, `y in 0..=18`) | **5 seeds × 350 edits** (1,750 edits, 25 mid-stream + end checks) **+ 1 custom-block/MIN_Y/MAX_Y seed × 300 edits** = **6 seeds, 2,050 edits, 26 exhaustive cell-by-cell + `world_hash()` verifications** |

### Release Benchmark (`examples/bench_lighting.rs`, 5×5 chunks)
Measured in `--release` on sandbox VM (`Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, Linux `6.12.105+`, `rustc 1.100.1`; **not** the target Ryzen 5 3400G / Vega machine; standalone test doubles):

| Benchmark | Before | After | Speedup | Visited (Before → After) |
|---|---:|---:|---:|---:|
| `relight_chunks (25 chunks)` | `9.296 ms` | **`3.036 ms`** | **3.06×** | `12,080` → `10,540` |
| `incremental torch place` (50 ops avg) | `370.9 µs/op` | **`143.8 µs/op`** | **2.58×** | `2,783` → `2,278` |
| `incremental torch remove` (50 ops avg) | `317.7 µs/op` | **`194.1 µs/op`** | **1.64×** | `3,362` → `3,241` |
| `incremental roof place` (50 ops avg) | `19.9 µs/op` | **`10.0 µs/op`** | **1.98×** | `199` → `199` |

Post-relight open-sky unallocated sections: `225/400` (unchanged); world memory: `1,047,060 B` → `1,045,460 B` (fewer stale dirty-set entries).

---

## Future Proposals (Not Implemented — Out of Scope)

1. **Batched block-edit relighting (`on_blocks_changed(&mut self, world, registry, edits: &[(BlockPos, BlockStateId, BlockStateId)]) -> LightStats`)**: For TNT craters, fluid floods, falling sand columns, and piston moves in `zc-behavior`, running one combined removal BFS + one combined add BFS across a batch avoids redundant intermediate re-propagation between adjacent edited cells.
   ```rust
   // Sketch: enqueue all edits needing removal into remove_queue, drain once,
   // reseed all intrinsics + all edit neighborhoods into add_queue, drain once, flush dirty once.
   ```
2. **Optional `LightEngine::shrink_to_fit()`**: Lets `zc-game` reclaim peak scratch buffer capacity after initial world-load bulk relighting without affecting hot-path allocations.
3. **Chunk-load seam helper (`relight_chunk_and_seams`)**: When streaming chunks at the view-distance frontier, relights the newly loaded chunk and propagates its border emitters/overhangs into already-lit neighbors without full-relighting all 9 surrounding chunks.
