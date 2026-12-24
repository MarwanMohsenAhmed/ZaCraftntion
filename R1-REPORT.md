# R1 Stage Report: `zc-lighting`

## 1. What Was Built

Implemented the R1 deliverable crate **`crates/zc-lighting`** (deterministic Minecraft-style sky and block light engine) strictly against the documented R0 guide contracts (`docs/guides/zc-registry.md`, `docs/guides/zc-world.md`), with zero external dependencies, `#![forbid(unsafe_code)]`, and `#![warn(missing_docs)]`.

Deliverables included in `zacraftntion-r1-lighting.zip`:
- `docs/LIGHTING-DESIGN-R1.md` — Step 1 design note (algorithm, transfer refinement, queues, fast path, boundary semantics, complexity).
- `crates/zc-lighting/` — Deliverable crate (`src/lib.rs`, `src/engine.rs`, `src/stats.rs`, `src/transfer.rs`, `tests/lighting_tests.rs`, `examples/bench_lighting.rs`).
- `docs/guides/zc-lighting.md` — Complete 9-section library guide following `docs/guides/README.md`.
- `R1-REPORT.md` — This stage report.
- **Test doubles (scaffolding ONLY, NOT deliverables):**
  - `crates/zc-registry/` — Clearly labelled minimal test double implementing only the API documented in `docs/guides/zc-registry.md`. Contains no lighting logic; discard on integration with real R0 `zc-registry`.
  - `crates/zc-world/` — Clearly labelled minimal test double implementing only the API documented in `docs/guides/zc-world.md`. Contains no lighting logic; discard on integration with real R0 `zc-world`.

## 2. Design Decisions & Deviations

1. **Full-cube emitter exit-face refinement (see Guide Gap #1):**
   - `zc-registry.md` leaves `face_occlusion` unspecified for `GLOWSTONE` and `REDSTONE_LAMP_LIT`. If real R0 sets `face_occlusion = face_mask::ALL` on full-cube emitters, a literal exit-face check on cell `A` would prevent glowstone from lighting adjacent glass (breaking Fixture 3).
   - **Decision:** In `transfer_block`, a block's own `emission` radiates out of its surface even when `def_a.occludes_face(dir.face_mask())` is true, while pass-through light from other sources is still blocked by `A`'s exit face occlusion and entry into `B` is always blocked by `B`'s entry face occlusion. This is identical to the brief's rule for all non-emitters and non-occluding emitters, remains strictly monotone, and works identically regardless of whether R0 gives glowstone `ALL` or `NONE`.
2. **Add-queue stores `BlockPos` only (no stale light levels):**
   - `remove_queue` stores `(BlockPos, u8)` because removal zeroes the cell on enqueue; `add_queue` stores only `BlockPos` and reads live light from `World` on pop. This eliminates stale-level ghosts when a boundary survivor is later zeroed by a deeper removal path.
3. **Open-sky fast path with exact cliff-face seeding:**
   - Sections strictly above a chunk's max `light_blocking_height` are filled via `ChunkSection::fill_sky_light(15)` in O(1) with zero heap allocation and zero BFS visits. Horizontal propagation from open-sky columns into taller adjacent columns is seeded directly across the `(h + 1)..=nh` band without BFS-visiting interior open-sky cells.
4. **Infallible API with `LightStats`:**
   - No `Result` added. Out-of-height and unloaded edits in `on_block_changed` are clean no-ops; unloaded chunks in `relight_chunks` are deduplicated, skipped, and counted in `skipped_unloaded_chunks`.

## 3. Acceptance Gate & Test Inventory

All four acceptance gate commands ran cleanly with zero warnings and zero errors:
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run --release -p zc-lighting --example bench_lighting
```

### Exact Test Inventory (`crates/zc-lighting/tests/lighting_tests.rs` — 16 passed, 0 failed)
1. `fixture_01_open_sky_and_fast_path` — open sky over stone floor + uniform sky-15 section fast-path (`cells_visited == 0`, no sky heap allocation in sections `5..16`).
2. `fixture_02_torch_falloff` — exact `14 - d` Manhattan falloff in open air.
3. `fixture_03_glass_vs_stone_and_around_path` — glowstone (15) beside glass (14 -> 13) and stone (0 -> 0), plus carved around-path lighting beyond-stone cell to 11.
4. `fixture_04_leaves_shaft` — stone-walled shaft capped by oak leaves (`15 -> 14 -> 13 -> ...`).
5. `fixture_05_water_shaft` — stone-walled shaft filled with water (`15 -> 14 -> 13 -> ...`).
6. `fixture_06_slab_roof_and_horizontal_pass` — bottom slab (15 inside, 0 below), top slab (0 inside, 0 below), horizontal block light through bottom slab at cost 1 while blocking downward.
7. `fixture_07_enclosed_cave` — zero sky inside stone box, torch lights interior without leaking outside.
8. `fixture_08_removal_beside_stronger_source` — overlapping lantern (15) + torch (14), incremental torch removal leaves exact lantern-only field, then lantern removal zeroes all block light.
9. `fixture_09_roof_place_and_remove` — incremental roof place darkens isolated shaft to 0, remove restores 15.
10. `fixture_10_cross_chunk_positive_and_negative` — chunk `(0,0)` ↔ `(1,0)` border torch & sky roof edits, plus `(-1,-1)` negative-coordinate border place/remove.
11. `fixture_11_incremental_equals_full_adversarial` — 3×3 chunks, 3 deterministic xorshift64 seeds × 350 adversarial edits (1,050 edits across borders, enclosed chambers, shafts, slabs, fluids, emitters), exhaustive cell-by-cell and `world_hash()` equality against fresh `relight_chunks`.
12. `fixture_12_determinism` — different chunk insertion orders and `relight_chunks` slice orders produce identical light, `world_hash()`, and `LightStats`.
13. `edge_cases_unloaded_oob_and_lava` — unloaded skip count, out-of-bounds/unloaded no-ops, lava (`opacity=15, emission=15`) lighting neighbours to 14.
14. `unloaded_horizontal_neighbor_does_not_leak_sky_into_cave` — verifies `UNLOADED_SKY_LIGHT = 15` does not leak into open cave borders.
15. `external_loaded_neighbor_acts_as_fixed_boundary_source` — verifies loaded chunks outside `relight_chunks` contribute fixed boundary light without being mutated.
16. `incremental_slab_swap_and_max_y_virtual_sky` — verifies incremental bottom-slab placement (own sky stays 15 while shaft below zeroes), bottom↔top slab swap, and virtual sky at `y = MAX_Y`.

## 4. Benchmark Output & Provenance

**Machine provenance:** Sandbox VM — `Intel(R) Xeon(R) Platinum 8481C`, 2 vCPUs, Linux `6.12.105+ x86_64`, `rustc 1.100.1` (`--release`). **This is NOT the target Ryzen 5 3400G / Vega machine.**

```text
Struct sizes: LightEngine=184 B, LightStats=40 B
Fixture: 5x5 chunks (25 chunks), initial world memory = 857672 bytes
relight_chunks (25 chunks)   | ops=1    | elapsed=  21.623 ms | 21623299.0 ns/op | visited=12080   | sky_chg=1044802 | blk_chg=8213   | peak_q=2137
Post-relight: world memory = 1033800 bytes, uniform open-sky sections = 225/400
incremental torch place      | ops=50   | elapsed=  56.604 ms |  1132088.8 ns/op | visited=2783    | sky_chg=0       | blk_chg=2776   | peak_q=499
incremental torch remove     | ops=50   | elapsed=  54.521 ms |  1090418.6 ns/op | visited=3362    | sky_chg=0       | blk_chg=3183   | peak_q=532
incremental roof place       | ops=50   | elapsed=   4.409 ms |    88170.2 ns/op | visited=199     | sky_chg=69      | blk_chg=0      | peak_q=130
```

Fast-path proof: out of `1,638,400` total cells across 25 chunks, `225/400` sections remained unallocated uniform open-sky 15 and only `12,080` BFS cells were visited during full relight.

## 5. Guide Gaps (Found in R0 Guides)

1. **`zc-registry.md` §4 (`builtin` module) omits exact `BlockDef` properties for 18 of 25 builtin blocks:** Only `water`, `lava`, `oak_leaves`, `oak_slab_bottom`, `oak_slab_top`, `lantern`, and `torch` have property notes. In particular, `GLASS` (`opacity`, `face_occlusion`), `GLOWSTONE` (`opacity`, `emission`, `face_occlusion`), and `REDSTONE_LAMP_LIT` (`opacity`, `emission`, `face_occlusion`) are not fully specified. **Mitigation:** `zc-lighting`'s block transfer rule handles full-cube emitters regardless of whether `face_occlusion` is `ALL` or `NONE`.
2. **`zc-world.md` §4 & §8 (`ChunkSection::fill_*_light` vs `World` dirty tracking):** §8 instructs `zc-lighting` to call `ChunkSection::fill_sky_light(15)` for open-sky sections and rely on `World::set_*_light` for dirty-section marking, but `World` has no `fill_section_sky_light` / `fill_section_block_light` method, and mutating a section via `World::get_chunk_mut` bypasses `World`'s dirty set. **Mitigation:** `relight_chunks` explicitly calls `world.mark_chunk_dirty(cpos)` (and marks adjacent loaded neighbour chunks outside the relit set dirty).
3. **`zc-world.md` §4 (`BlockPos::checked_offset` bounds semantics):** The guide gives the signature `checked_offset(self, dir: Direction) -> Option<Self>` without stating whether `None` is returned on `y` leaving `MIN_Y..=MAX_Y`, only on `i32` overflow, or both. **Mitigation:** `zc-lighting` checks both `pos.checked_offset(dir)` and `next.is_in_bounds()`, so it behaves identically under either R0 implementation.
4. **`zc-world.md` §4 (`Direction::ALL` order and cardinal axis mapping):** `zc-world.md` does not explicitly state the axis mapping (`South = +Z`, `North = -Z`, `East = +X`, `West = -X`) or the exact order of `Direction::ALL` / `Direction::index()`. **Interpretation:** Inferred from enum variant order `Up, Down, South, North, East, West` combined with `zc-registry.md` §3 (`+Y, -Y, +Z, -Z, +X, -X`).
5. **`zc-world.md` §4 (`set_sky_light` / `set_block_light` `Ok(u8)` return value):** The guide does not explicitly state that `Ok(u8)` returns the *previous* light level (inferred by analogy with `set_block -> Result<BlockStateId, WorldError>`).
6. **`zc-world.md` §9 (`world_hash()` byte stream layout):** Described as 64-bit FNV-1a little-endian canonical stream without exact field order. Not needed by `zc-lighting` (Fixture 11 uses exhaustive cell-by-cell comparison in addition to `world_hash()`).

## 6. Guide Defects (Ambiguities / Interaction Hazards)

1. **`zc-world.md` §3 (`UNLOADED_SKY_LIGHT = 15`) vs lighting boundary rule:** `World::get_sky_light` returns `15` for unloaded horizontal neighbour chunks (intended for `SectionSnapshot` / meshing padding). If `zc-lighting` calls `get_sky_light` on a neighbour without gating on `world.contains_chunk`, unloaded chunks leak sky light `15` into open cave borders. Not a bug in `zc-world`, but `zc-world.md` §8 ("Contract for `zc-lighting`") should explicitly warn `zc-lighting` callers to gate neighbour reads on `contains_chunk`. **Interpretation:** `zc-lighting` gates every neighbour read/write on `world.contains_chunk`.
2. **`zc-registry.md` §4 (`GLOWSTONE` / `REDSTONE_LAMP_LIT` vs `LAVA` `face_occlusion`):** `zc-registry.md` explicitly gives `zc:lava` `face_occlusion = NONE` while omitting `GLOWSTONE` and `REDSTONE_LAMP_LIT`. If R0 gave opaque full-cube emitters `face_occlusion = ALL`, the brief's literal exit-face occlusion rule would conflict with Fixture 3. **Interpretation:** Own `emission` always radiates from an emitting block's outer surface in `transfer_block` (documented in `docs/LIGHTING-DESIGN-R1.md` §2 and `docs/guides/zc-lighting.md` §3).

## 7. Known Limits & What Was Not Verified

- **Not verified against real R0 crates:** Verified only against the labelled test doubles; re-run `cargo test -p zc-lighting` and `bench_lighting` when dropped next to real R0 `zc-registry` and `zc-world`.
- **Not verified on `wasm32` target or target hardware:** No `wasm32` toolchain target was installed/invoked here, and benchmarks ran on the Xeon sandbox VM rather than Ryzen 5 3400G / Vega.
- **No automatic nibble-array re-collapse on incremental edits:** `on_block_changed` uses `World::set_*_light`, which does not re-scan a section to collapse back to uniform when light is removed.

## 8. Next-Stage Contract Inputs (`zc-terrain` & `zc-meshing`)

- **`zc-terrain`:** Populate generated `ChunkColumn`s (blocks + heightmaps via `set_block` or `recompute_heightmaps`), insert them into `World`, then call `LightEngine::relight_chunks(&mut world, &registry, &new_chunks)` (including loaded border neighbours when cross-chunk illumination into older chunks is desired).
- **`zc-meshing`:** Consume `world.consume_dirty()` after lighting completes; `SectionSnapshot` will contain consistent sky and block light nibbles across section and loaded-chunk borders.

## 9. Integration verification (Muse, real R0 crates)

The test doubles were discarded and `crates/zc-lighting` was dropped next to
the real `zc-registry`/`zc-world` in the ZaCraftntion repo. Guide-API
compatibility was exact: the crate compiled against the real crates with no
API changes. Integration fixes were lint-only under the real workspace
lints (pedantic): doc backticks, `# Panics` section, `i32::from` casts,
splitting the sky-seeding pass into `fill_open_sky_columns`, and test/bench
lint cleanups.

Verified locally (cargo/rustc 1.100.1, this VM): `cargo fmt --check` clean,
`cargo clippy --workspace --all-targets -- -D warnings` clean,
`cargo test --workspace` 33/33 (16 lighting + 5 registry + 12 world).
Release bench on this throttled VM: full 5x5 relight 58.7 ms
(visited 12,080, sky changed 1,044,802, 225/400 uniform open-sky sections),
torch place 3.14 ms/op, torch remove 2.72 ms/op, roof place 177 us/op.
Neon sandbox numbers were faster; neither machine is the owner's
Ryzen 5 3400G/Vega. Incremental torch edits visiting ~2,800 cells at
~1-3 ms are acceptable for gameplay edits but are the first optimisation
candidate (direct section access instead of per-cell `World` hashmap/dirty
calls) if profiling on target hardware demands it.

Guide gaps/defects from sections 5-6 were folded back into
`docs/guides/zc-registry.md` and `docs/guides/zc-world.md` as
"R1 integration clarifications" so the next guides-only stage starts from
the corrected contract.
