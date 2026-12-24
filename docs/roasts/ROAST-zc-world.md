# Roast + Fix Audit: `zc-world`

**Auditor:** Neon (independent review)
**Target crate:** `crates/zc-world` (`zc-world v0.1.0`)
**Baseline toolchain & sandbox:** `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, Linux `6.12.105+` `x86_64`, `Intel(R) Xeon(R) Platinum 8481C` (2 vCPU) — **not** the target Ryzen 5 3400G / Vega 11 machine.
**Standalone build harness:** Reconstructed minimal `zc-registry` test double strictly from `docs/guides/zc-registry.md` (not modified, not included in deliverable).

---

## 1. Executive Summary

`zc-world` has a solid core architecture (flat YZX sections, lazy block/nibble collapse, deterministic `BTreeSet` dirty tracking, owned 18³ snapshots), but the finished library shipped with **1 Critical, 10 Major, and 6 Minor** defects:

- **Broken logical equality** on `ChunkSection` and `ChunkColumn` (`#[derive(PartialEq, Eq)]` compared dead uniform fields and distinguished collapsed vs. allocated uniform light layers).
- **101 `clippy::pedantic -D warnings` failures** across lib, tests, and bench, plus missing crate-level `#![forbid(unsafe_code)]`.
- **Signed `i32` overflow panics** in `BlockPos::section_pos`, `BlockPos::local_coords`, `World::build_section_snapshot`, and `World::mark_dirty_for_edit` at extreme coordinates.
- **23.3 KiB stack-array staging** in `World::build_section_snapshot` (`Box::new([0; 5832])`) and 2 KiB in `set_nibble_layer`, hazardous on `wasm32` stacks.
- **Severe hot-path waste**: SipHash-1-3 + inline 1,536-byte `ChunkColumn` buckets in `HashMap`, 5,832 per-cell branches in snapshot building, 8,192-multiply scalar zero loops in `world_hash`, cache-thrashing stride in `recompute_heightmaps`, and a wasted 10th `HashMap` lookup in `build_section_snapshot` contradicting the guide.
- **Broken usage example in `docs/guides/zc-world.md`**: editing `(4, 0, 4)` sits on `ly = 0` (bottom border of section 4), so `consume_dirty()` returns **two** sections (`(0, 3, 0)` and `(0, 4, 0)`), not one. Zero doc-tests meant this shipped untested.

All **1 Critical**, **9 of 10 Major**, and **4 of 6 Minor** findings were fixed without breaking any existing public API signature.

---

## 2. Harsh Findings (Evidence-Backed)

### Critical

#### [C-1] `ChunkSection` and `ChunkColumn` `PartialEq`/`Eq` are broken for logically identical worlds
- **Evidence:** `crates/zc-world/src/section.rs:21-29`, `crates/zc-world/src/column.rs:24`
- **Defect:** `ChunkSection` derived `PartialEq, Eq` directly over `{ blocks, non_air_count, sky_light, sky_light_uniform, block_light, block_light_uniform }`. Two sections with identical blocks and identical light values at every single `(x, y, z)` compare **unequal** in two ways:
  1. A collapsed uniform layer (`None, uniform = 0`) compares `!=` to an allocated all-zero layer (`Some([0; 2048]), uniform = 0`) created by setting and clearing a single light cell.
  2. Two allocated layers with identical `[u8; 2048]` bytes compare `!=` if their dead `*_uniform` fields differ (e.g., one started from `fill_sky_light(0)` and the other from `fill_sky_light(15)`).
  This directly violates logical-state equivalence (`world_hash()` treats them as identical, `==` says they differ) and poisons `ChunkColumn`'s derived `PartialEq, Eq`.
- **Fix:** Implemented logical `PartialEq` + `Eq` on `ChunkSection` comparing `non_air_count`, block arrays, and logical nibble-layer equality (ignoring dead `*_uniform` when both are `Some`, and comparing against the packed uniform byte when one is `None` and the other `Some`).

---

### Major

#### [M-1] Crate fails `clippy::pedantic -D warnings` with 101 errors and lacks `#![forbid(unsafe_code)]`
- **Evidence:** `crates/zc-world/src/lib.rs:1-66` (no `#![forbid(unsafe_code)]`), plus 90 errors in `src/{lib,coords,section,column,world}.rs`, 8 in `tests/world_tests.rs`, and 3 in `examples/bench_world.rs` (`cast_possible_truncation`, `cast_possible_wrap`, `cast_sign_loss`, `similar_names`).
- **Defect:** Unlike `zc-registry` (which enforces `#![forbid(unsafe_code)]` directly in `src/lib.rs`), `zc-world` relied purely on `[lints] workspace = true`. Standalone builds or workspace lint drift silently lose the `unsafe` ban, and pedantic clippy was clearly never run with `-D warnings`.
- **Fix:** Added `#![forbid(unsafe_code)]` to `src/lib.rs`, introduced typed `SECTION_SIZE_I32`/`SECTION_COUNT_I32` constants with compile-time assertions, fixed all casts and `similar_names` cleanly. Zero warnings under `cargo clippy -p zc-world --all-targets -- -W clippy::pedantic -W missing_docs -D warnings`.

#### [M-2] Signed `i32` overflow panics at extreme coordinates
- **Evidence:** `crates/zc-world/src/coords.rs:165, 175`, `crates/zc-world/src/world.rs:297, 477, 482`
- **Defect:**
  - `BlockPos::section_pos()` and `BlockPos::local_coords()` computed `(self.y - MIN_Y)` (`self.y + 64`), overflowing and panicking in debug mode (or wrapping silently in release) whenever `y > i32::MAX - 64`.
  - `World::build_section_snapshot` (`pos.x + dx`, `pos.z + dz`) and `World::mark_dirty_for_edit` (`center.x + dx`, `center.z + dz`) overflow when a chunk sits at `i32::MIN` or `i32::MAX`.
- **Fix:** Because `MIN_Y = -64` is a multiple of 16, `section_pos()` now uses `self.y.div_euclid(16) - (MIN_Y / 16)` and `local_coords()` uses `(coord.cast_unsigned() & 15) as usize` — overflow-free for the entire `i32` domain. `build_section_snapshot` and `mark_dirty_for_edit` now use `checked_add` and treat overflowing neighbors as unloaded.

#### [M-3] 23.3 KiB stack array staging in `build_section_snapshot` and 2 KiB in `set_nibble_layer`
- **Evidence:** `crates/zc-world/src/world.rs:302-304` (`Box::new([0u16; 5832])`, `Box::new([0u8; 5832])` × 2), `crates/zc-world/src/section.rs:338` (`Box::new([packed; 2048])`)
- **Defect:** `Box::new([val; N])` stages `[val; N]` on the stack before copying to the heap (especially in debug builds and on `wasm32` where default stack space is tight). `section.rs:125` already used `vec![...].into_boxed_slice().try_into()` to avoid this, making the inconsistency glaring.
- **Fix:** Added `alloc_boxed_array<T: Copy, const N: usize>(val: T)` backed by `vec![val; N].into_boxed_slice().try_into()` and used it across `section.rs` and `world.rs`.

#### [M-4] `build_section_snapshot` burns ~12.1 µs/section with 5,832 per-cell branches and 10 (not 9) `HashMap` lookups
- **Evidence:** `crates/zc-world/src/world.rs:289-354`, `docs/guides/zc-world.md:302`
- **Defect:**
  - Checked `self.chunks.contains_key(&center_chunk)` at line 289, then looked up `center_chunk` a second time inside the 3×3 loop at line 298 — **10 lookups**, contradicting the guide's claim of 9.
  - Branched on `y_out_of_bounds`, `split_padded_axis`, `neighbors[...]`, `Option<&ChunkColumn>`, `section_index` runtime asserts, `blocks_raw()`, `sky_light_raw()`, and `block_light_raw()` **5,832 times** per snapshot instead of bulk-copying contiguous X-runs.
- **Fix:** Resolved `center_col` once (9 lookups total) and decomposed the 18³ volume into 3×3×3 contiguous sub-boxes (`SNAPSHOT_BANDS`) using `copy_from_slice` for blocks and byte-pair nibble unpacking / `.fill()` for light. **Result: 12,065 ns/op → 1,596 ns/op (7.56× faster).**

#### [M-5] `World` chunk map uses SipHash-1-3 and stores 1,536-byte `ChunkColumn` inline in hash buckets
- **Evidence:** `crates/zc-world/src/world.rs:28, 441-442`
- **Defect:**
  - `std::collections::HashMap` defaults to cryptographic SipHash-1-3 on an 8-byte `(i32, i32)` key, dominating `get_block` / `set_block`.
  - Storing `ChunkColumn` (1,536 bytes) by value in `HashMap` makes every empty bucket waste 1,544 bytes (~1.08 MiB wasted slack at 33×33 render distance), forces 1.5 KiB copies on rehash, and hurts cache density.
  - `World::set_block` also performed double `Registry` lookup (`contains_id` + `get`), redundant bounds/coordinate re-computation, and a redundant `self.chunks.contains_key` for `dx == 0 && dz == 0` in `mark_dirty_for_edit`.
- **Fix:** Switched `World::chunks` to `HashMap<ChunkPos, Box<ChunkColumn>, BuildHasherDefault<ChunkPosHasher>>` (zero-dep integer mixer), added pre-validated internal setters, and skipped `contains_key` for the center chunk in `mark_dirty_for_edit`. **Result: `get_block` 11.53 → 4.49 ns/op (2.57× faster), `set_block` 54.38 → 38.17 ns/op (1.42× faster), `size_of::<World>()` 72 → 56 bytes.**

#### [M-6] `world_hash()` feeds 8,192 / 2,048 zero bytes one-by-one for every empty section and uniform-0 light layer
- **Evidence:** `crates/zc-world/src/world.rs:395-428`
- **Defect:** On a 5×5 world (25 chunks), `world_hash()` took 6.63 ms — projecting to ~288 ms (17 frames at 60 FPS) at 33×33 chunks — because empty sections and uniform-0 light layers looped byte-by-byte through scalar FNV-1a multiplies.
- **Fix:** Because feeding $N$ zero bytes into FNV-1a is algebraically identical to multiplying by `FNV1A_PRIME^N mod 2^64`, precomputed `FNV1A_PRIME_POW_8192` and `FNV1A_PRIME_POW_2048` at compile time. Empty sections and uniform-0 light layers now hash in **1 multiply** with **bit-for-bit identical output** (`0x103607ca93a8f7a4`). **Result: 6.631 ms → 2.386 ms (2.78× faster).**

#### [M-7] `set_sky_light` / `set_block_light` error precedence contradicts `set_block`
- **Evidence:** `crates/zc-world/src/world.rs:127-137` vs. `crates/zc-world/src/world.rs:174-183, 213-222`
- **Defect:** `set_block` validates `UnknownBlockState` before the `HashMap` lookup (`ChunkUnloaded`), whereas `set_sky_light` and `set_block_light` performed `self.chunks.get_mut` before checking `level > MAX_LIGHT`, returning `ChunkUnloaded` instead of `LightLevelOutOfRange` for invalid light levels on unloaded chunks.
- **Fix:** Validated `level > MAX_LIGHT` immediately after `pos.is_in_bounds()` in both `set_sky_light` and `set_block_light`.

#### [M-8] Missing `World::fill_section_sky_light` / `fill_section_block_light` forced `zc-lighting` to bypass dirty tracking
- **Evidence:** `docs/guides/zc-world.md:371-375`, `crates/zc-world/src/world.rs`
- **Defect:** R1 (`zc-lighting`) already documented that bulk-filling uniform sky/block light required dropping down to `get_chunk_mut` + `ChunkSection::fill_*_light` and manually computing 3×3×3 neighbor dirty flags — an easy source of stale-mesh border bugs.
- **Fix:** Added `World::fill_section_sky_light(pos, level)` and `World::fill_section_block_light(pos, level)`, which release heap nibble arrays, skip dirtying on no-op fills, and automatically mark all loaded in-bounds sections in the 3×3×3 neighborhood dirty.

#### [M-9] `ChunkColumn::recompute_heightmaps` thrashes cache with strided cross-section iteration
- **Evidence:** `crates/zc-world/src/column.rs:262-300`
- **Defect:** Iterated `(lz, lx)` in the outer loops and `(sy, ly)` in the inner loops, jumping across 16 sections with a 512-byte stride (`y << 8`) per step despite YZX layout specifically existing so XZ slices are contiguous.
- **Fix:** Inverted to top-down section → `ly` → linear `col_idx` (0..256) scan over `blocks_raw()`, skipping `registry.get` for already-resolved columns and exiting early once all 512 entries are resolved.

#### [M-10] `zc-save` / `zc-replay` lack zero-copy bulk section read/load APIs (Deferred by scope)
- **Evidence:** `crates/zc-world/src/section.rs:263-275` (`blocks_raw`, `sky_light_raw`, `block_light_raw` are `pub(crate)`), `crates/zc-world/src/column.rs`
- **Defect:** Future persistence and Minecraft Anvil import must currently call `get_block`/`set_block`/`get_*_light`/`set_*_light` up to 196,608 times per chunk instead of streaming raw slices or validated section buffers.
- **Status:** **Deferred** (per brief: no new feature systems). Concrete design sketch provided in Section 5.

---

### Minor

#### [m-1] Broken usage example in `docs/guides/zc-world.md` and zero doc-tests
- **Evidence:** `docs/guides/zc-world.md:275-279`, `cargo test --doc` (`0 passed`)
- **Defect:** The guide's example wrote to `BlockPos::new(4, 0, 4)` and asserted `dirty == vec![SectionPos::new(0, 4, 0)]`. Because `y = 0` is `ly = 0` (bottom border of section 4), `consume_dirty()` actually returns `[SectionPos(0, 3, 0), SectionPos(0, 4, 0)]`.
- **Fix:** Added a verified crate-level doc-test in `src/lib.rs` and updated `docs/guides/zc-world.md` to match.

#### [m-2] 12-test suite had major coverage blind spots
- **Evidence:** `crates/zc-world/tests/world_tests.rs` (only 12 tests, 0 unit tests, 0 doc-tests)
- **Defect:** Zero tests for `PartialEq` equivalence, `i32::MAX`/`MIN` overflow, `remove_chunk`, `insert_chunk` replacement, `mark_section_dirty`/`mark_chunk_dirty`, light-setter dirty propagation or no-op suppression, uniform-light snapshot padding, `world_hash` logical equivalence, `ChunkColumn` direct error paths, `WorldError` `Display`/`Error`, `#[should_panic]` index guards, or documented `size_of` layout assertions.
- **Fix:** Expanded to **25 integration tests + 1 doc-test** covering every gap and every fixed bug.

#### [m-3] `bench_world.rs` truncated `memory_bytes()` to `u32`
- **Evidence:** `crates/zc-world/examples/bench_world.rs:118` (`f64::from(mem_bytes as u32)`)
- **Defect:** Silently wraps to 0 on worlds `>= 4 GiB`.
- **Fix:** Cast `mem_bytes as f64` directly.

#### [m-4] `ChunkColumn::set_block` / `set_*_light` fabricate dummy `y: 0` in `LocalCoordOutOfBounds`
- **Evidence:** `crates/zc-world/src/column.rs:99, 181, 222`
- **Defect:** `WorldError::LocalCoordOutOfBounds { x: lx, y: 0, z: lz }` prints `y = 0` even when the caller passed a world Y like `y = 50`.
- **Status:** **Deferred** — changing `WorldError::LocalCoordOutOfBounds` fields is a breaking public API change without commensurate benefit; callers should inspect `x` and `z`.

#### [m-5] `ChunkSection::set_block` panics on OOB local coords while `set_*_light` return `Result`
- **Evidence:** `crates/zc-world/src/section.rs:107` vs. `crates/zc-world/src/section.rs:156, 204`
- **Defect:** Asymmetric error handling on the same struct (`set_block` panics on `x >= 16`; `set_sky_light` returns `Err(LocalCoordOutOfBounds)`).
- **Status:** **Deferred** — changing `ChunkSection::set_block` return type to `Result` would break callers (`zc-terrain`, tests).

#### [m-6] `World::memory_bytes()` overestimated `HashMap` per-slot overhead and didn't reflect `Box<ChunkColumn>`
- **Evidence:** `crates/zc-world/src/world.rs:441-445`
- **Defect:** Assumed 8 bytes of control overhead per bucket (hashbrown uses 1 control byte per bucket).
- **Fix:** Updated formula to `capacity * (size_of::<ChunkPos>() + size_of::<Box<ChunkColumn>>() + 1) + len * size_of::<ChunkColumn>() + section_heap_bytes + dirty_bytes`.

---

## 3. Findings Summary Table

| ID | Severity | Area | Status | Summary |
|---|---|---|---|---|
| C-1 | Critical | Correctness | **Fixed** | Logical `PartialEq`/`Eq` on `ChunkSection` (and transitively `ChunkColumn`) |
| M-1 | Major | Quality/Safety | **Fixed** | `#![forbid(unsafe_code)]` in `lib.rs` + 101 `clippy::pedantic` errors resolved |
| M-2 | Major | Correctness | **Fixed** | Eliminated `i32` overflow panics in `coords.rs` and `world.rs` |
| M-3 | Major | Memory/Wasm | **Fixed** | Eliminated 23.3 KiB / 2 KiB stack array staging via `alloc_boxed_array` |
| M-4 | Major | Perf/Guide | **Fixed** | 9 (not 10) lookups + 3×3×3 sub-box snapshot copy (**7.56× faster**) |
| M-5 | Major | Perf/Memory | **Fixed** | Fast zero-dep `ChunkPosHasher`, `Box<ChunkColumn>`, prevalidated setters |
| M-6 | Major | Performance | **Fixed** | Algebraic `P^8192`/`P^2048` zero-skip in `world_hash` (**2.78× faster**, identical hash) |
| M-7 | Major | Correctness | **Fixed** | `set_sky_light`/`set_block_light` validate `level` before `ChunkUnloaded` |
| M-8 | Major | API (`zc-lighting`) | **Fixed** | Added `World::fill_section_sky_light` and `World::fill_section_block_light` |
| M-9 | Major | Performance | **Fixed** | Linear YZX top-down scan with early exit in `recompute_heightmaps` |
| M-10 | Major | API (`zc-save`) | **Deferred** | Bulk section serialization/deserialization API (sketched in §5) |
| m-1 | Minor | Docs/Tests | **Fixed** | Fixed broken guide example (`y = 0` dirties 2 sections) + added doc-test |
| m-2 | Minor | Tests | **Fixed** | Expanded suite from 12 to 25 integration tests + 1 doc-test |
| m-3 | Minor | Bench | **Fixed** | Fixed `u32` truncation in `bench_world.rs` memory print |
| m-4 | Minor | API/Error | **Deferred** | Dummy `y: 0` in `ChunkColumn` `LocalCoordOutOfBounds` (API-preserving) |
| m-5 | Minor | API Consistency | **Deferred** | `ChunkSection::set_block` panic vs `Result` asymmetry (API-preserving) |
| m-6 | Minor | Memory | **Fixed** | Accurate `World::memory_bytes()` accounting for `Box<ChunkColumn>` |

---

## 4. API Changes & Migration Notes

- **Breaking changes:** **None.** Every existing public type, constant, method signature, and error variant is preserved.
- **Additive methods:**
  - `World::fill_section_sky_light(&mut self, pos: SectionPos, level: u8) -> Result<(), WorldError>`
  - `World::fill_section_block_light(&mut self, pos: SectionPos, level: u8) -> Result<(), WorldError>`
- **Behavioural corrections:**
  - `ChunkSection::eq` / `ChunkColumn::eq` now compare logical state (matching `world_hash()`).
  - `World::set_sky_light` / `set_block_light` now return `Err(LightLevelOutOfRange)` before `Err(ChunkUnloaded)` when both conditions hold.
  - `World::world_hash()` output is **unchanged bit-for-bit** (`0x103607ca93a8f7a4` on `bench_world`).
- **Consumer migration notes:**
  - **`zc-lighting`:** Replace manual `get_chunk_mut` + `ChunkSection::fill_*_light` + manual neighbor dirtying with `World::fill_section_sky_light` / `fill_section_block_light`.
  - **`zc-terrain` / `zc-meshing` / `zc-render`:** Zero code changes required; `build_section_snapshot` and `recompute_heightmaps` are drop-in faster.

---

## 5. Proposed Extensions (Design Sketches — Not Implemented)

1. **Bulk Save / Import / Replay Hooks (`zc-save`, `zc-replay`):**
   - Expose read-only slice views on `ChunkSection`: `blocks_slice(&self) -> Option<&[u16; SECTION_VOLUME]>`, `sky_light_nibbles(&self) -> Option<&[u8; NIBBLE_ARRAY_LEN]>`, `block_light_nibbles(&self) -> Option<&[u8; NIBBLE_ARRAY_LEN]>`.
   - Add validated bulk constructors: `ChunkSection::from_raw_blocks(blocks: Box<[u16; SECTION_VOLUME]>, registry: &Registry) -> Result<Self, WorldError>` (validates all IDs, computes `non_air_count`, collapses if 0) and `set_sky_light_nibbles(&mut self, nibbles: Box<[u8; NIBBLE_ARRAY_LEN]>)` (collapses automatically if all bytes equal a single uniform nibble).
2. **Chunk Streaming & Neighbor Border Invalidation (`zc-game` / streaming):**
   - Add `World::mark_chunk_and_neighbors_dirty(&mut self, pos: ChunkPos)` to dirty a freshly loaded chunk plus the border sections of its 8 loaded horizontal neighbors (so meshes and light seams rebuild cleanly when chunks stream in or out).
   - Add `World::try_get_sky_light(&self, pos: BlockPos) -> Option<u8>` (returning `None` for unloaded chunks) so `zc-lighting` doesn't need a separate `contains_chunk` lookup before every neighbor read.
3. **Entity / Physics Spatial Queries (`zc-physics`, `zc-entities`):**
   - Add `World::for_each_block_in_aabb(min: BlockPos, max: BlockPos, f: impl FnMut(BlockPos, BlockStateId))` iterating chunk-by-chunk and section-by-section (resolving each `ChunkColumn` once per AABB instead of per block, skipping empty sections in O(1)).

---

## 6. Verification & Benchmark Provenance

**Sandbox:** `Linux ace 6.12.105+ x86_64`, `Intel(R) Xeon(R) Platinum 8481C` (2 vCPU), `rustc 1.100.1` (not the Ryzen 5 3400G target).

### Commands & Results
- `cargo fmt --check -p zc-world` — **PASS** (0 diffs)
- `cargo clippy -p zc-world --all-targets -- -W clippy::pedantic -W missing_docs -D warnings` — **PASS** (0 warnings, 0 errors; baseline had 101 errors)
- `cargo test -p zc-world` — **PASS** (**25 integration tests + 1 doc-test = 26 passed, 0 failed**; baseline had 12 integration + 0 doc-tests)
- `cargo run --release -p zc-world --example bench_world` — **PASS**

### Before vs. After Performance & Memory (5×5 chunks, 225 non-empty sections)

| Metric | Baseline (Pre-Fix) | Fixed (Post-Fix) | Speedup / Delta |
|---|---|---|---|
| `bulk set_block` (825,608 ops) | 44.898 ms (`54.38 ns/op`) | 31.514 ms (`38.17 ns/op`) | **1.42× faster** |
| `bulk get_block` (928,000 ops) | 10.702 ms (`11.53 ns/op`) | 4.169 ms (`4.49 ns/op`) | **2.57× faster** |
| `build snapshot` (225 ops) | 2.715 ms (`12,065.52 ns/op`) | 0.359 ms (`1,596.12 ns/op`) | **7.56× faster** |
| `world_hash` (1 op) | 6.631 ms | 2.386 ms | **2.78× faster** |
| `world_hash` value | `0x103607ca93a8f7a4` | `0x103607ca93a8f7a4` | **Bit-for-bit identical** |
| Estimated world memory (25 chunks) | 1,886,728 B (1.80 MiB) | 1,882,132 B (1.79 MiB) | -4,596 B (~1.05 MiB saved at 33×33) |
| `size_of::<World>()` (64-bit) | 72 B | 56 B | -16 B |
