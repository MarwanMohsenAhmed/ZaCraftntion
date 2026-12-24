# Independent Roast & Fix Audit: `zc-meshing`

**Reviewer:** Neon  
**Target crate:** `crates/zc-meshing` (ZaCraftntion Rust R3)  
**Test environment:** Sandbox VM (`Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, Linux `6.12.105+`, `rustc 1.100.1`, `--release`; **not** the owner's Ryzen 5 3400G / integrated Vega hardware). Built standalone against labelled minimal test doubles of `zc-registry`, `zc-world`, `zc-lighting`, and `zc-terrain` derived from `docs/guides/*.md` (dependency crates were not modified and are excluded from the deliverable zip).

---

## Executive Verdict

`zc-meshing` had a clean core architecture (28-byte `#[repr(C)]` vertex contract, compile-time layout assertions, deterministic YZX traversal, exact CCW winding across all 6 faces, zero `unsafe`, zero external deps), **but shipped with three Critical correctness bugs, five Major issues (including 41 `clippy::pedantic` failures and an unoptimized hot loop), and significant test holes**:

- **C1 (Critical):** Flat `SlabBottom` floors and `SlabTop` ceilings rendered **pitch-black (`ao = 0`)** on every interior vertex and broke smooth lighting because coplanar slabs self-occluded under the outer-plane occlusion mask.
- **C2 (Critical):** `MeshStats::default()` set `is_empty: false`, causing `SectionMesh::default().is_empty()`, `SectionMesh::with_capacities(...).is_empty()`, `Mesher::new().last_mesh().is_empty()`, and `SectionMesh::clear(); mesh.is_empty()` to all return **`false`** on empty meshes.
- **C3 (Critical):** Recessed fluid `Up` faces (`y = 14/16`) directly beneath an occluding solid ceiling sampled AO and light *inside the solid ceiling block* (`ao = 0, sky = 0, block = 0`), turning lit underwater tunnels and roofed lava pools pitch black.
- **Performance (M3):** Unrolling 3×3 face-plane AO/light caching, adding a sliding X-scanline neighbor cache, a 1-entry MRU block-def cache, and a buried-block fast path cut meshing time from **37.165 ms → 27.676 ms** per 5×5 region (**165.18 µs → 123.00 µs** per non-empty section, **−25.5% / 1.34× speedup**) with zero `unsafe` and identical quad counts.
- **Greedy meshing:** Measured directly on 5×5 terrain (and isolated to the interior 3×3 to remove unloaded-border-wall bias): **exact-preserving greedy saves only 22.1% on interior terrain** (36.7% on 5×5 with flat unloaded border walls), while **tile-only greedy saves 63.1% interior / 69.0% full** — proving AO and smooth-light variation block ~41% of potential merges and confirming greedy meshing should **not** be enabled under the current 28-byte tile-atlas contract.

All **3 Critical**, **5 Major**, and cheap/safe **Minor** issues have been fixed and verified. All **14 original exact-count fixtures** remain 100% unchanged and passing, plus **7 new tests** (6 integration regression/edge tests + 1 crate doc-test = **21 tests total**).

---

## Findings & Resolution Table

| ID | Severity | Location (pre-fix) | Summary | Status |
|---|---|---|---|---|
| **C1** | **Critical** | `src/mesher.rs:265-273, 360-368, 574-583` | Flat `SlabBottom` floors & `SlabTop` ceilings self-occlude AO to `0` and break smooth light | **Fixed** |
| **C2** | **Critical** | `src/mesh.rs:112-134, 156-174, 203-206` | `MeshStats::default().is_empty == false`; `SectionMesh::is_empty()` returns `false` on empty/cleared meshes; `clear()` leaks stale `pos` | **Fixed** |
| **C3** | **Critical** | `src/mesher.rs:288-296, 568-594` | Fluid `Up` face under occluding ceiling samples inside solid ceiling (`ao=0, sky=0, block=0`) | **Fixed** |
| **M1** | **Major** | `src/{mesh,mesher,tiles,vertex}.rs`, `tests/meshing_tests.rs` | `cargo clippy --all-targets -- -D warnings -W clippy::pedantic` fails with **41 errors** (26 missing `#[must_use]`, 15 truncating casts) | **Fixed** |
| **M2** | **Major** | `src/mesher.rs:305-318` | Custom non-opaque (`Translucent`/`Cutout`) slabs cull adjacent `Opaque` slab side faces | **Fixed** |
| **M3** | **Major** | `src/mesher.rs:482-615` | 16 redundant block+registry lookups per emitted quad; 6 redundant neighbor lookups per buried solid block | **Fixed** |
| **M4** | **Major** | `src/mesher.rs:432-474` | `Mesher` cannot write into a caller-owned `SectionMesh` (forces `.clone()` for worker-thread streaming) | **Fixed** (additive `mesh_section_into`) |
| **M5** | **Major** | `docs/guides/zc-meshing.md:276-299` | Guide benchmark numbers, API signatures, and recessed-face rules out of sync with code & post-roast terrain | **Fixed** |
| **m1** | **Minor** | `src/mesher.rs:618-619` | Unnecessary `u16::from(aos[i])` widening (`aos[i] <= 3`, sum `<= 6`) | **Fixed** |
| **m2** | **Minor** | `src/vertex.rs:100, 151` | `Vertex::PartialEq` compares `_pad`, whereas `to_le_bytes()` / `hash_bytes()` zero `_pad` | **Deferred** (documented) |
| **m3** | **Minor** | `src/mesher.rs:618-619` | Quad diagonal flip ignores smooth-light anisotropy when AO sums tie (`a0 + a2 == a1 + a3`) | **Deferred** (preserves R3 contract) |
| **m4** | **Minor** | `src/mesher.rs:303` | Dead `RenderLayer::Fluid => false` arm inside `BlockShape::FullCube` match | **Noted** (harmless exhaustive arm) |
| **m5** | **Minor** | `src/lib.rs`, `tests/meshing_tests.rs` | 0 doc-tests; missing tests for slab floors, `clear()`, roofed fluids, custom slabs, unknown IDs, lava, `smooth_light_u8` edge cases | **Fixed** (+6 tests, +1 doc-test) |
| **m6** | **Minor** | `src/mesher.rs:520` | Bedrock floor (`y = -64`) emits 256 unseen `Down` quads/chunk (6,400 quads in 5×5, 20,736 in 9×9) | **Deferred** (needs world-boundary policy) |

---

## Detailed Findings

### Critical

#### C1 — Flat `SlabBottom` floors & `SlabTop` ceilings render pitch-black (`ao = 0`) and break smooth lighting
- **Evidence:** `crates/zc-meshing/src/mesher.rs:265-273`, `360-368`, `574-583`.
- **Root cause:** For a recessed slab face (`SlabBottom` `Up` at `y = 0.5`, or `SlabTop` `Down` at `y = 0.5`), `sample_vertex_ao_and_light` sampled neighbors in the slab's own `y` plane (`base = [lx, ly, lz]`) using `is_ao_occluder(registry, neighbor, face_dir)`, which checked `def.occludes_face(face_dir.opposite().face_mask())`. For `SlabBottom` (`face_occlusion = NEG_Y`) facing `Up`, `Up.opposite().face_mask()` is `NEG_Y` — so **every coplanar `SlabBottom` neighbor evaluated as an occluder (`true`)**.
- **Impact:** On a flat 3×3 `OAK_SLAB_BOTTOM` floor under open sky, every vertex of the center slab got `s1_occ = s2_occ = c_occ = true` → **`ao = 0`** (darkest possible corner shadow), and all 3 neighbor slabs were excluded from smooth-light averaging (`count = 1`, flat lighting). Identical bug mirrored on flat `OAK_SLAB_TOP` ceilings. Missed because `fixture_07` only tested single slabs beside stone, never two slabs side by side.
- **Fix:** Recessed horizontal faces test in-plane neighbors against `dir.face_mask()` (the open half being faced *into*: `POS_Y` for `SlabBottom` `Up`, which is occluded by `FullCube` and `SlabTop` but **not** coplanar `SlabBottom`; symmetrically `NEG_Y` for `SlabTop` `Down`). Covered by `regression_c1_flat_slab_floor_and_ceiling_ao_and_smooth_light`.

#### C2 — `MeshStats::default()` and `SectionMesh::clear()` violate `is_empty` invariant
- **Evidence:** `crates/zc-meshing/src/mesh.rs:112-134`, `156-174`, `203-206`.
- **Root cause:** `MeshStats` derived `Default`, setting `is_empty: false` even though `total_quads == 0`, contradicting its own doc comment (`/// true iff total_quads == 0`). `SectionMesh::is_empty()` delegated to `self.stats.is_empty` instead of checking the 4 layer buffers. `SectionMesh::clear()` also failed to reset `self.pos`.
- **Impact:** `SectionMesh::default().is_empty()`, `SectionMesh::with_capacities(...).is_empty()`, `Mesher::new().last_mesh().is_empty()`, and `mesh.clear(); mesh.is_empty()` all returned **`false`** on empty meshes, tricking `zc-render` into uploading empty GPU buffers.
- **Fix:** Implemented `Default` manually for `MeshStats` with `is_empty: true`; implemented `SectionMesh::is_empty()` directly from the 4 `LayerMesh::is_empty()` checks; reset `self.pos = SectionPos::default()` in `SectionMesh::clear()`. Covered by `regression_c2_empty_mesh_stats_default_clear_and_is_empty`.

#### C3 — Fluid `Up` face under an occluding solid ceiling renders pitch-black
- **Evidence:** `crates/zc-meshing/src/mesher.rs:288-296`, `568-594`.
- **Root cause:** A fluid's `Up` face is recessed at `y = 14/16 = 0.875` whenever the block above is not the same fluid, so `should_emit_face` emits it even under a solid stone ceiling (`n_occ == true`). However, AO and smooth lighting sampled `base = [lx, ly + 1, lz]` (inside the solid stone ceiling!), where `sky_light = 0`, `block_light = 0`, and neighbors are stone (`ao = 0`, `count = 0` fallback → `(0, 0, 0)`).
- **Impact:** Any roofed water tunnel or underground cave lava pool directly beneath a stone overhang rendered pitch-black on its top surface even when illuminated by a torch or its own light.
- **Fix:** When a `Fluid` `Up` face is emitted under an occluding cell (`n_occ == true`), sample from `[lx, ly, lz]` with `base_occ = false` and `occ_mask = dir.face_mask()`. Open-air fluid `Up` faces (`!n_occ`) continue sampling `[lx, ly + 1, lz]` so open ocean water retains `sky = 15` (`255`) rather than water-attenuated `14`. Covered by `regression_c3_fluid_up_face_under_occluding_ceiling_not_pitch_black`.

---

### Major

#### M1 — 41 `clippy::pedantic` errors under `-D warnings`
- **Evidence:** `src/mesh.rs` (15 errors), `src/mesher.rs` (6 errors), `src/tiles.rs` (2 errors), `src/vertex.rs` (9 errors), `tests/meshing_tests.rs` (9 errors).
- **Root cause:** 26 pure public functions/methods lacked `#[must_use]`, and 15 `usize`/`u32` narrowing `as` casts triggered `clippy::cast_possible_truncation`.
- **Fix:** Added `#[must_use]` to all pure public functions/methods, replaced runtime casts with `u32::try_from` / `u8::try_from` in production code (and guarded `smooth_light_u8`), and verified `cargo clippy -p zc-meshing --no-deps --all-targets -- -D warnings -W clippy::pedantic` exits 0.

#### M2 — Non-opaque custom slabs cull opaque slab side faces
- **Evidence:** `crates/zc-meshing/src/mesher.rs:305-318`.
- **Root cause:** `SlabBottom`/`SlabTop` side-face culling checked only `nd.shape != BlockShape::SlabBottom` / `SlabTop`, ignoring `nd.render_layer`. A custom `Translucent` or `Cutout` slab placed beside `zc:oak_slab_bottom` culled the opaque oak slab's side face, leaving an X-ray hole.
- **Fix:** Opaque slabs only cull side faces against matching-shape neighbors whose `render_layer == RenderLayer::Opaque`; non-opaque slabs also cull against identical `neighbor_id == block_id`. Covered by `regression_m2_custom_non_opaque_slab_does_not_cull_opaque_slab`.

#### M3 — Hot-loop redundant lookups (16 block+registry lookups/quad, 6 neighbor lookups/buried block)
- **Evidence:** `crates/zc-meshing/src/mesher.rs:482-615`.
- **Root cause:** Each emitted quad called `sample_vertex_ao_and_light` 4 times, re-fetching `base` 4 times (already fetched as `neighbor_id`) and each shared edge neighbor twice (16 block+registry lookups instead of 8). Buried identical solid blocks (dominant case in terrain) also performed 6 `registry.get(neighbor_id)` lookups per cell.
- **Fix:** Added (1) unrolled 3×3 `PlaneSample` per emitted face (skipping corner light reads when blocked by both edges), (2) sliding X-scanline `west_id`/`block_id`/`east_id` reuse (eliminating 2 `snapshot.get_block` calls per block), (3) 1-entry MRU `cached_id`/`cached_def` for runs of identical blocks, (4) buried-block 6-neighbor fast path (`faces_culled += 6`), and (5) `vertices.reserve(4)` per quad. Result: **−25.5% meshing time** (`165.18 → 123.00 µs/non-empty section`).

#### M4 — Streaming / worker-thread API gap (`Mesher` only returns `&SectionMesh`)
- **Evidence:** `crates/zc-meshing/src/mesher.rs:432-474`; `docs/ARCHITECTURE.md:65-67`.
- **Root cause:** `Mesher::mesh_section(&mut self, ...)` borrows `self.output`, forcing worker threads that send owned `SectionMesh` buffers to `zc-render` to `.clone()` (4 fresh heap allocations per section).
- **Fix:** Added additive `Mesher::mesh_section_into(&mut self, snapshot: &SectionSnapshot, registry: &Registry, out: &mut SectionMesh)` so callers can recycle a pool of owned `SectionMesh` buffers with zero per-section allocations. Covered by `regression_m4_mesh_section_into_matches_mesh_section_and_reuses_buffers`.

#### M5 — Guide vs. code & terrain totals drift
- **Evidence:** `docs/guides/zc-meshing.md:75, 226-235, 276-299`.
- **Fix:** Updated `docs/guides/zc-meshing.md` with recessed-slab/fluid-ceiling rules, `#[must_use]` and `mesh_section_into` API signatures, all 21 tests, and freshly measured benchmark numbers with explicit sandbox/test-double provenance.

---

## Vertex Format Efficiency Analysis (28 B Contract)

Current `Vertex` (`#[repr(C)]`, 28 bytes/vertex, 112 B vertex + 24 B index = **136 B/quad**):
- `position: [f32; 3]` (12 B) — section-local `[0.0, 16.0]`, exact `1/16`-block increments (`0..=256`).
- `uv: [f32; 2]` (8 B) — tile-local `[0.0, 1.0]`, exact `1/16` increments (`0..=16`).
- `tile_id: u16` (2 B), `face_dir: u8` (1 B, 3 bits used), `flags: u8` (1 B, 5 bits used), `ao: u8` (1 B, 2 bits used), `sky_light: u8` (1 B), `block_light: u8` (1 B), `_pad: u8` (1 B wasted).

| Layout | Bytes/Vert | Bytes/Quad (V+I) | 9×9 Terrain (521k quads) | Lossless? | R4 Impact |
|---|---:|---:|---:|---|---|
| **Current R3/R4 (`Vertex`)** | **28 B** | **136 B** | **67.55 MiB** (55.63 V + 11.92 I) | Yes | Zero breaking change; trivial WGSL |
| **16-byte packed (Option A)** | **16 B** | **88 B (−35%)** | **43.71 MiB** (31.79 V + 11.92 I) | **Yes** (`u16` 1/256 pos, `u8` unorm UV) | Breaking; 3 shader unpack ops |
| **12-byte packed (Option B)** | **12 B** | **72 B (−47%)** | **35.76 MiB** (23.84 V + 11.92 I) | **Yes** (3×`u32`: 9b×3 pos, 5b×2 UV, 16b tile, 8b×2 light) | Breaking; bit-unpack in VS |
| **8-byte ultra-packed** | **8 B** | **56 B (−59%)** | **27.81 MiB** | **No** (drops 8-bit smooth light to 4-bit) | Breaking; degrades smooth lighting |

**Decision:** **Preserve the 28-byte `Vertex` contract.** It is not a correctness bug, fits easily in the owner's 16 GB shared RAM at radius 3–4 (~35–68 MiB total), and changing it would break `zc-render` (R4). If radius 8+ (17×17 chunks, ~240 MiB at 28 B) later pressures Vega iGPU memory bandwidth, **Option A (16 B)** or **Option B (12 B)** is completely lossless for all 1/16th-block geometry and 8-bit smooth lighting.

---

## Quad-Count Analysis & Measured Greedy Meshing Estimate

Measured on the 5×5 fixed-seed (`0x5a43523220260001`) standalone test-double terrain (400 sections: 225 non-empty, 175 empty):

### Quad Distribution by Section Y Band
| Section Y | World Y | Non-Empty | Quads | Dominant Content |
|---:|---|---:|---:|---|
| `sy = 0` | `-64..=-49` | 25/25 | 24,268 | Bedrock floor (6,400 unseen `Down` quads) + deep lava/caverns + outer walls |
| `sy = 1..2` | `-48..=-17` | 50/50 | 42,549 | Deep vaulted caverns + ores + outer unloaded walls |
| `sy = 3..6` | `-16..=47` | 100/100 | 69,130 | Spaghetti caves + stone/ores + outer unloaded walls |
| `sy = 7` | `48..=63` | 25/25 | 17,072 | Ocean floor, water columns, shallow caves, coastal sand |
| `sy = 8..9` | `64..=95` | 25/50 | 7,728 | Rolling surface hills, grass/sand, oak trunks & leaf canopies |
| `sy = 10..15` | `96..=191` | 0/150 | 0 | Open sky (empty sections, 0 quads) |

### Measured 2D Greedy-Meshing Savings
To avoid biasing the estimate with the 20 perimeter chunks' flat 16×16 unloaded-air border walls (`ao=3, sky=255, blk=0`), both the **full 5×5 region** and the **interior 3×3 chunks** (true loaded terrain) were measured:

| Regime | Full 5×5 Quads | Full 5×5 Savings | Interior 3×3 Quads | Interior 3×3 Savings | Visual / Contract Fidelity |
|---|---:|---:|---:|---:|---|
| **Naive culled (current)** | **160,747** | — | **47,726** | — | 100% exact |
| **Strict exact-preserving greedy** (merge only uniform-AO, uniform-light, same tile/flags) | 101,700 | **−36.7%** | 37,175 | **−22.1%** | Exact AO/light, **still breaks atlas UVs** |
| **Same-4-corner greedy** (merge identical non-uniform corner tuples) | 89,233 | **−44.5%** | — | — | **Breaks** linear light/AO gradient interpolation |
| **Tile + flags only** (ignores AO & light) | 49,831 | **−69.0%** | 17,599 | **−63.1%** | **Destroys** AO and smooth lighting |

Breakdown by layer (5×5 full):
- **Opaque:** `155,090` → `99,700` exact-flat (**−35.7%**) / `49,356` tile-only (**−68.2%**)
- **Cutout (leaves):** `517` → `319` exact-flat (**−38.3%**) / `101` tile-only (**−80.5%**)
- **Fluid (water/lava):** `5,140` → `1,681` exact-flat (**−67.3%**) / `374` tile-only (**−92.7%**)

### What Greedy Meshing Would Break (Why It Was NOT Implemented)
1. **Texture atlas UVs & mipmapping:** Current `Vertex::uv` is `[0, 1]` tile-local. A merged `W×H` quad requires `uv ∈ [0, W] × [0, H]` and `fract(uv)` in the fragment shader, which causes mipmap/anisotropic seam bleeding in a 2D atlas unless `zc-render` switches to a `Texture2DArray`.
2. **AO & smooth-light variation:** On real interior terrain, AO and smooth-light differences prevent ~41% of the theoretical merge (`−22.1%` exact vs. `−63.1%` tile-only). Merging across different AO/light values destroys smooth lighting; even merging two quads with identical non-constant corner gradients stretches the gradient across 2 blocks instead of repeating per block.
3. **Per-block diagonal flips:** A merged quad has only one diagonal across `W×H` blocks.
4. **Sub-block geometry:** Slabs with cropped side UVs, `14/16` vs. `16/16` fluid sides, torches, and lanterns cannot be merged with full cubes.
5. **Exact-count fixtures:** Every multi-block fixture (`fixture_02`, `03`, `04`, `05`, `06`, `11`, `12`) asserts exact per-block quad counts.

**Recommendation:** Keep naive culled quads for R3/R4. If a future stage adopts `Texture2DArray` in `zc-render`, **Fluid-only** exact-flat greedy merging (saves **67%** of fluid quads on flat oceans with uniform sky=15, ao=3) is the highest-ROI first target, followed by vertex packing to 16 B (saves 35% of total geometry bytes *without* touching AO, light, or atlas UVs).

---

## Deferred Feature Sketches (Not Implemented)

- **Cross-plane plants (grass, flowers, saplings):** Add `BlockShape::Cross` in `zc-registry`; emit 2 double-sided diagonal quads `(0.15, 0, 0.15)–(0.85, 1, 0.85)` and `(0.15, 0, 0.85)–(0.85, 1, 0.15)` in `RenderLayer::Cutout` with `ao = 3` and cell light.
- **Per-column biome tinting:** Extend `SectionSnapshot` with a `[u8; 256]` biome ID map; keep `TintChannel` in `Vertex::flags` and either pass a biome palette LUT to `zc-render` or bake RGB into a future packed vertex format.
- **Animated / flowing fluids:** Store 4-bit fluid level (`0..=7`) in block states; interpolate 4 corner heights per water block and scroll `uv.v` in `zc-render`'s fluid shader using uniform `time`.
- **Void-floor culling (`y == MIN_Y`):** Optional `MeshConfig { cull_world_bottom: bool }` to skip the 256 unseen `Down` quads/chunk at `y = -64` (~6,400 quads saved in 5×5, ~20,736 in 9×9).

---

## Public API Changes

- **Zero breaking changes.** The 28-byte `Vertex` binary layout, `tiles::*` IDs, `TintChannel`, `FLAG_EMISSIVE`, `LIGHT_SCALE`, `SectionMesh::mesh_hash()` stream, and all existing method signatures are preserved verbatim.
- **Additive:**
  - `Mesher::mesh_section_into(&mut self, snapshot: &SectionSnapshot, registry: &Registry, out: &mut SectionMesh)` (M4).
  - `#[must_use]` annotations on pure public functions/methods (M1).

---

## Verification & Before/After Numbers

### Quality Gates (All Passing)
- `cargo fmt -p zc-meshing -- --check` — **PASS** (0 diffs)
- `cargo clippy -p zc-meshing --no-deps --all-targets -- -D warnings -W clippy::pedantic` — **PASS** (0 warnings; **41 errors before → 0 after**)
- `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`, zero external dependencies — **PASS**
- `cargo test -p zc-meshing` — **PASS**:
  - **Before:** 14 integration tests + 0 unit tests + 0 doc-tests = **14 passing**
  - **After:** 20 integration tests + 0 unit tests + 1 doc-test = **21 passing** (all 14 original exact-count fixtures unchanged)

### Benchmark Comparison (`bench_meshing`, `--release`, 5×5 chunks, seed `0x5a43523220260001`)
> **Provenance:** Measured on sandbox VM (`Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, Linux `6.12.105+`, `rustc 1.100.1`; **not** the owner's Ryzen 5 3400G / Vega machine) against labelled minimal test doubles of `zc-registry`, `zc-world`, `zc-lighting`, and `zc-terrain`. Real post-roast `zc-terrain` (hash `0xd16282174e7ec524`, ~1.2 ms/chunk) is not included in this standalone package, so terrain totals and region mesh hash reflect the test-double terrain and will be recomputed in the full workspace.

| Metric | Before Fix | After Fix | Delta |
|---|---:|---:|---|
| Sections (total / non-empty / empty) | 400 / 225 / 175 | 400 / 225 / 175 | Identical |
| Quads (Opaque / Cutout / Translucent / Fluid) | 155,090 / 517 / 0 / 5,140 | 155,090 / 517 / 0 / 5,140 | Identical |
| Total quads / vertices / indices | 160,747 / 642,988 / 964,482 | 160,747 / 642,988 / 964,482 | Identical |
| 5×5 GPU memory (vertex + index) | 17.170 + 3.679 = 20.849 MiB | 17.170 + 3.679 = 20.849 MiB | Identical (28 B preserved) |
| 9×9 extrapolated GPU memory | 55.630 + 11.921 = 67.550 MiB | 55.630 + 11.921 = 67.550 MiB | Identical |
| **Time per 5×5 region (10× avg)** | **37.165 ms** | **27.676 ms** | **−25.5% (1.34× faster)** |
| **Time per section (all 400)** | **92.91 µs** | **69.19 µs** | **−25.5%** |
| **Time per non-empty section (225)** | **165.18 µs** | **123.00 µs** | **−25.5%** |
| Region mesh hash (FNV-1a 64) | `0xeb7438ef81f19b05` | `0xc3bb73ad0709616b` | Changed due to **C3** (roofed fluid lighting fix) |
