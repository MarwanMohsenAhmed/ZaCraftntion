# ZaCraftntion R0 Stage Report (`zc-registry` + `zc-world`)

## 1. What Was Built

- **Step 1 — Architecture Review:** `docs/ARCHITECTURE-REVIEW-R0.md`
- **Cargo Workspace:** `Cargo.toml` (workspace resolver = `"2"`, edition `2021`, `unsafe_code = "forbid"`, `missing_docs = "warn"`, clippy pedantic enabled, zero external dependencies).
- **Crate 1 (`crates/zc-registry`):**
  - `BlockStateId` (`#[repr(transparent)]` over `u16`, `AIR = 0`), `RenderLayer`, `BlockShape`, `ToolTag`, `face_mask` (6-bit masks), `BlockDef`, `RegistryError`, `RegistryBuilder`, immutable `Registry`, and `Registry::builtin()` (25 states: air + 24 blocks with `builtin::*` constants).
- **Crate 2 (`crates/zc-world`):**
  - Coordinates and indexing: `Direction`, `BlockPos`, `ChunkPos`, `SectionPos`, `section_index` (YZX), `column_index` (ZX), `snapshot_index` (18×18×18 YZX), floor-division negative-coordinate conversions.
  - Storage: `ChunkSection` (lazy `Option<Box<[u16; 4096]>>` with automatic collapse on `non_air_count == 0`, nibble-packed `Option<Box<[u8; 2048]>>` sky/block light with uniform fill values), `ChunkColumn` (16 sections, incremental `motion_blocking` and `light_blocking` heightmaps + `recompute_heightmaps`).
  - World API: `World` (`HashMap<ChunkPos, ChunkColumn>`, `BTreeSet<SectionPos>` deterministic dirty queue, 1/2/4/8-section border/edge/corner dirty propagation, owned 18×18×18 `SectionSnapshot`, deterministic 64-bit FNV-1a `world_hash()`, `memory_bytes()` accounting, typed `WorldError`).
  - Benchmark example: `crates/zc-world/examples/bench_world.rs` (`std::time::Instant` only).
- **Library Guides:** `docs/guides/zc-registry.md` and `docs/guides/zc-world.md`, following all 9 required sections of `docs/guides/README.md`.

## 2. Architecture Decisions and Deviations from Brief

1. **`&Registry` passed into `World::set_block` and `ChunkColumn::set_block` / `recompute_heightmaps`:**
   - *Rationale:* Incremental `motion_blocking` and `light_blocking` heightmap updates require block properties (`is_motion_blocking()`, `is_light_blocking()`), and passing `&Registry` avoids lifetime infection (`World<'a>`) or `Arc<Registry>` overhead while also enabling `WorldError::UnknownBlockState` validation.
2. **Uniform fill value paired with `Option<Box<[u8; 2048]>>` in `ChunkSection`:**
   - *Rationale:* Preserves the exact `Option<Box<[u8; 2048]>>` nibble storage shape while allowing both uniform-0 subterranean sections and uniform-15 open-sky sections to occupy 0 heap bytes via `fill_sky_light(level)` / `fill_block_light(level)`.
3. **Dirty propagation includes diagonal (edge and corner) loaded neighbors:**
   - *Rationale:* `SectionSnapshot` is 18×18×18 (3×3×3 neighborhood for AO and smooth lighting in `zc-meshing`). Marking all loaded, in-bounds neighbor sections whose snapshot covers the edited block guarantees zero stale AO/lighting seams (1 interior, 2 face, 4 edge, up to 8 corner sections). Unloaded neighbor chunks are not queued.
4. **`insert_chunk` does not automatically mark sections dirty:**
   - *Rationale:* Keeps empty-chunk setup clean; callers loading pre-populated chunks explicitly call `World::mark_chunk_dirty(pos)` when ready to mesh.
5. **Namespaced keys use `"zc:*"` (`"zc:air"`, `"zc:stone"`, etc.):**
   - *Rationale:* Follows the brief's namespaced key convention while keeping identifiers clean and project-owned.
6. **Repository root files in sandbox:**
   - Only `R0-NEON-BRIEF.md`, `ARCHITECTURE.md`, and `README.md` (the guides README) were attached in this fresh sandbox. `ARCHITECTURE.md` was placed unchanged at `docs/ARCHITECTURE.md`, `README.md` unchanged at `docs/guides/README.md`, and a minimal root `README.md` and `.gitignore` were added. No `LICENSE` file was attached; none was fabricated.

## 3. Acceptance Gate Results

All four required commands passed with exit code `0` and zero warnings:

- `cargo fmt --all -- --check` — **PASS** (0 diffs)
- `cargo clippy --workspace --all-targets -- -D warnings` — **PASS** (0 warnings, including `clippy::pedantic`, `missing_docs`, and `unsafe_code = "forbid"`)
- `cargo test --workspace` — **PASS** (**17 tests passed, 0 failed, 0 ignored**)
- `cargo run --release -p zc-world --example bench_world` — **PASS**

### Exact Test Inventory (17 tests)

**`zc-registry` (5 unit tests in `crates/zc-registry/src/lib.rs`):**
1. `tests::air_is_pre_registered_at_zero`
2. `tests::builtin_covers_property_space_and_matches_constants`
3. `tests::rejects_duplicate_key_and_preserves_state`
4. `tests::rejects_invalid_properties`
5. `tests::sequential_ids_and_lookup_agreement`

**`zc-world` (12 integration tests in `crates/zc-world/tests/world_tests.rs`):**
1. `direction_invariants`
2. `dirty_sections_interior_face_edge_corner_and_bounds`
3. `heightmaps_rise_fall_and_match_recompute`
4. `memory_accounting_matches_allocated_sections`
5. `negative_coordinate_conversions_and_boundaries`
6. `nibble_light_packing_does_not_corrupt_neighbors_and_uniform_collapses`
7. `property_full_section_pattern_and_index_bijection`
8. `section_collapses_when_last_block_is_removed`
9. `set_get_roundtrip_across_chunk_and_section_borders`
10. `snapshot_padding_matches_neighbors_and_defaults`
11. `unloaded_and_out_of_bounds_errors_leave_state_unchanged`
12. `world_hash_is_insertion_order_independent_and_change_sensitive`

## 4. Benchmark Output & Provenance

**Machine provenance:** Linux sandbox VM (`Linux 6.12.105+ x86_64`, `Intel(R) Xeon(R) Platinum 8481C`, 2 vCPUs, `rustc 1.100.1`, `--release`). This is **not** the owner's Ryzen 5 3400G / Vega Windows machine.

```text
zc-world benchmark (5x5 chunks = 25 chunks, 225 non-empty sections)
estimated world memory: 1886728 bytes (1.80 MiB)
bulk set_block :     825608 ops |    43.506 ms |      52.70 ns/op
bulk get_block :     928000 ops |    10.683 ms |      11.51 ns/op
build snapshot :        225 ops |     2.688 ms |   11944.94 ns/op
world_hash     :          1 ops |     6.444 ms | 6444479.00 ns/op
world_hash value: 0x103607ca93a8f7a4
```

## 5. Guide Completeness Statement

Both `docs/guides/zc-registry.md` and `docs/guides/zc-world.md` follow all 9 required sections of `docs/guides/README.md` and document every public type, constant, module, function, error variant, invariant, measured byte size, test fixture, and known limit with signatures matching the compiled code verbatim.

## 6. Known Limits & What Was Not Verified

- **Not verified on target hardware / `wasm32`:** Only compiled and run on `x86_64-unknown-linux-gnu` in this sandbox; `wasm32-unknown-unknown` target check was not run (no `wasm32` sysroot installed in sandbox), though zero OS/thread/FS/GPU APIs are used.
- **No external dependencies:** `HashMap` uses `std`'s default `RandomState` hasher; deterministic APIs sort explicitly.
- **No light propagation, terrain, meshing, or persistence:** Intentionally deferred to stages R1+.

## 7. Exact Next Stage (`zc-lighting`) Contract Inputs

When briefing a fresh chat for Stage 2 (`zc-lighting`), provide:
- `docs/guides/zc-registry.md`
- `docs/guides/zc-world.md`
- `docs/ARCHITECTURE.md`

Key R0 invariants `zc-lighting` can rely on directly:
1. `Registry::get(id)` is O(1) and exposes `opacity` (`0..=15`), `emission` (`0..=15`), `face_occlusion` (6-bit mask), and `occludes_face(dir.face_mask())`.
2. `ChunkColumn::light_blocking_height(lx, lz)` gives the highest light-blocking Y (`-64..=191`) or `-65` (`EMPTY_HEIGHTMAP_VALUE`), enabling O(1) sky-light initialization of open-sky sections via `ChunkSection::fill_sky_light(15)` without allocating 2 KiB nibble arrays.
3. `World::set_sky_light` and `World::set_block_light` validate `0..=15`, pack nibbles without corrupting adjacent cells, and automatically mark border-adjacent loaded sections dirty for `zc-meshing`.
4. `Direction::ALL`, `Direction::offset()`, `Direction::opposite()`, `Direction::face_mask()`, and `BlockPos::offset(dir)` provide canonical 6-neighbor traversal aligned with `BlockDef::face_occlusion`.
5. `World::world_hash()` includes sky light and block light nibble state, so `zc-lighting` can assert deterministic light propagation across chunk load orders.
