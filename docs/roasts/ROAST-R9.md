# R9 Hostile Review Report: `crates/zc-save` (`ZCSAVE01` v1)

**Reviewer:** Neon  
**Target:** `crates/zc-save` (verified against real `crates/zc-registry` and `crates/zc-world`; `crates/zc-render/examples/viewer.rs` inspected read-only)  
**Toolchain:** `rustc 1.100.1` / `cargo 1.100.1`, Rust edition `2021`, `#![forbid(unsafe_code)]`, zero external dependencies

---

## 1. Executive Summary

`crates/zc-save` had a solid baseline (panic-free binary cursor, canonical LEB128 varints, `checked_mul` pre-allocation checks, 10k-iteration mutation fuzzer), but hostile review uncovered **1 Critical** resource-exhaustion vulnerability, **6 Major** integrity/canonicality/validation defects, **4 Minor** spec/inspection/allocation gaps, **14 guide-as-spec ambiguities**, and **8 read-only viewer F5/F9 atomicity & restore gaps**.

- **Fixed in this pass:** 1 Critical, 6 Major, 3 Minor (with 11 new regression tests — 28 total tests passing).
- **Deferred (with rationale):** 3 items (1 Minor format trade-off + 2 external/caller-owned architectural boundaries) + 8 read-only `viewer.rs` findings.
- **V1 wire byte changes:** 2 pre-release format decisions (no released saves exist yet):
  1. **FD-1:** Section CRC32 now covers `tag (4 B LE) || length (8 B LE) || payload` (previously `payload` only).
  2. **FD-2:** Negative zero (`-0.0`) floats are canonicalized to `+0.0` on encode (and normalized to `+0.0` on decode).

---

## 2. Findings by Severity (Fixed vs Deferred)

### Critical

| ID | Area | Finding | Status | Resolution & Regression Test |
|----|------|---------|--------|------------------------------|
| **C-1** | Resource exhaustion (decompression bomb) | `MAX_CHUNKS = 65_536` with no cap on total non-empty sections allowed a **22.5 MiB** valid save (`65,536` chunks × `16` single-run stone sections × `21 B/section`) to expand into **~8.5 GiB of RAM** (`387×` amplification) and `4.29B` `set_block` calls, OOM-killing desktop/WASM targets while staying well under `MAX_FILE_BYTES` (256 MiB). | **Fixed** | Added `MAX_NON_EMPTY_SECTIONS = 32_768` (`<= 256 MiB` decoded block storage, matching `MAX_FILE_BYTES`) enforced on both `save_world` and `load_world` with `SaveError::TooManyNonEmptySections`. Tested in `r9_small_file_huge_world_decompression_bomb_rejected` (`~705 KiB` bomb rejected at section 32,769). |

### Major

| ID | Area | Finding | Status | Resolution & Regression Test |
|----|------|---------|--------|------------------------------|
| **M-1** | CRC32 coverage | `write_section` / `read_section_frame` computed CRC32 over `payload` only, leaving the 12-byte section header (`tag`, `length`) unprotected. A bit flip in an unknown section's `tag` passed CRC silently; a bit flip in a required section's `tag` (e.g. `4 -> 5`) was misdiagnosed as `MissingSection` instead of `CrcMismatch`. | **Fixed (FD-1)** | Extended section CRC32 to `tag (4 B LE) \|\| length (8 B LE) \|\| payload` via zero-alloc `crc32_ieee_parts`. Tested in `r9_crc_covers_section_tag_and_length_for_known_and_unknown_sections`. |
| **M-2** | RLE canonicality | `decode_section` accepted non-minimal adjacent RLE runs with identical `palette_idx` (e.g. `[(2048, 0), (2048, 0)]`), contradicting strict canonical encoding. | **Fixed** | Rejected adjacent runs with `prev_pidx == Some(pidx)` via `SaveError::NonMinimalRleRun { index }`. Tested in `r9_rle_and_palette_strict_canonicality_rejections`. |
| **M-3** | Palette canonicality | `decode_section` accepted duplicate palette keys (allowing `4096` copies of `"zc:stone"` and bypassing adjacent-run checks via alternating indices) and unused palette entries (allowing up to 1 MiB/section of dead keys). | **Fixed** | Rejected duplicate resolved `BlockStateId`s (`SaveError::DuplicatePaletteEntry`, linear scan `<= 32`, reusable `HashSet` `> 32`) and unused entries (`SaveError::UnusedPaletteEntry`, reusable `Vec<bool>`). Tested in `r9_rle_and_palette_strict_canonicality_rejections`. |
| **M-4** | Float determinism (`-0.0`) | `write_f32`/`write_f64` wrote raw `to_bits()` without canonicalizing `-0.0` (`0x8000...`) to `+0.0` (`0x0000...`). Two `PartialEq`-equal `SaveMetadata` / `EntitySave` structs produced different bytes, violating byte-for-byte determinism and diverging from `zc-registry`'s `-0.0 -> 0.0` rule. | **Fixed (FD-2)** | Canonicalized `-0.0 -> +0.0` on encode and normalized `-0.0 -> +0.0` on decode in `io.rs`. Tested in `r9_float_edge_cases_neg_zero_subnormals_health_and_yaw_extremes`. |
| **M-5** | Float validation (negative health) | `player.health` and `entity.health` accepted negative finite values (e.g. `-100.0`) on both save and load. | **Fixed** | Rejected `health < 0.0` on encode, decode, and `inspect_header` with `SaveError::NegativeHealth { field }`. `0.0` (dead) and positive finite values remain valid. Tested in `r9_float_edge_cases_neg_zero_subnormals_health_and_yaw_extremes`. |
| **M-6** | Key identity validation (`entity.kind_key`) | `entity.kind_key` accepted arbitrary non-empty UTF-8 (whitespace, NUL/control chars, uppercase, path traversal `"../pig"`), unlike `zc-registry` keys. | **Fixed** | Enforced `<namespace>:<name>` lowercase ASCII syntax (`[a-z0-9_.-]` / `[a-z0-9_./-]`) matching `zc-registry` on encode and decode via `SaveError::InvalidKey { field, key }`. Tested in `r9_key_identity_validation_and_api_misuse`. |

### Minor

| ID | Area | Finding | Status | Resolution & Regression Test |
|----|------|---------|--------|------------------------------|
| **m-1** | `inspect_header` validation gap | `inspect_header` read only the first 24 bytes of `METADATA` (accepting truncated 24-byte `METADATA` and trailing garbage inside `METADATA`) and accepted non-empty trailing garbage inside `CHUNKS`/`COMMAND_BLOCKS`/`ENTITIES` when `count == 0`. | **Fixed** | `inspect_header` now validates the complete `METADATA` payload structure (floats, health `>= 0`, bool, `selected_slot`, 9 key-syntax-checked hotbar strings, exact EOF) and rejects `count == 0 && remaining != 0` with `TrailingSectionData`. Tested in `r9_inspect_header_rejects_truncated_metadata_and_padded_empty_sections`. |
| **m-2** | Allocation churn on palette/hotbar keys | `decode_section` and `decode_metadata` allocated a transient `String` per key via `read_string` just to look up `registry.id_by_key(&key)` (up to 4,096 heap allocations per hostile section). | **Fixed** | Added zero-allocation `Reader::read_str<'a>` borrowing `&'a str` from the input slice; `String` is allocated only on error paths. Improved `load_world` benchmark from `3.976 ms/op` to `3.565 ms/op` despite added canonicality checks. |
| **m-3** | Defensive write ordering in `encode_chunks` | `encode_chunks` wrote `pos.x`/`pos.z` before `if let Some(col) = world.get_chunk(pos)`. | **Fixed** | Moved `pos.x`/`pos.z` writes inside `if let Some(col)` so header and sections stay coupled. |
| **m-4** | Top-level section count / trailing optional-section truncation | Because the 12-byte header has no top-level `section_count`, cleanly truncating a file at the exact frame boundary before an appended optional unknown section (tag `>= 5`) yields a valid 4-section file. | **Deferred** | Intentional trade-off of streamable section framing; v1 readers skip unknown sections anyway. Changing the 12-byte header is unnecessary for v1 and documented explicitly in `docs/guides/zc-save.md` §5.2. |

### Architectural / Caller-Owned Boundaries (Deferred with Rationale)

| ID | Area | Detail | Rationale |
|----|------|--------|-----------|
| **D-1** | Semantic `entity.kind_key` catalog membership & hotbar item-kind checks | `zc-save` cannot reject a syntactically valid `"zc:stone"` in `entity.kind_key` or a non-item block state (e.g. `"zc:water_level_3"`) in `player.hotbar`. | `zc-save` deliberately depends only on `zc-registry` and `zc-world` (no `zc-entities` or item registry exists in `zc-save`'s dependency graph). Syntax validation is enforced in `zc-save`; semantic entity-kind resolution belongs to `zc-entities::EntityKind::from_key` at the caller boundary. |
| **D-2** | Palette first-occurrence order enforcement on decode | `decode_section` enforces unique, used palette entries and minimal RLE, but accepts any permutation of palette indices rather than requiring strict first-occurrence order on read. | Requiring first-occurrence order on read would reject valid third-party encoders that sort palettes alphabetically; uniqueness + no-unused + minimal-RLE already eliminates all canonicality/amplification abuse. Documented in `docs/guides/zc-save.md` §5.4. |

---

## 3. Format v1 Byte-Change Decisions

1. **FD-1 — Section CRC32 Coverage (`tag || length || payload`):**
   - **Old:** `crc32_ieee(payload)`
   - **New:** `crc32_ieee(tag.to_le_bytes() || length.to_le_bytes() || payload)`
   - **Justification:** Without covering `tag` and `length`, bit flips in unknown-section tags go completely undetected and required-section tag flips are misclassified as `MissingSection`. Zero extra wire bytes; ~20 ns overhead per section. Documented in `docs/guides/zc-save.md` §5.2 & §9.
2. **FD-2 — Negative Zero (`-0.0`) Canonicalization:**
   - **Old:** Raw `to_bits()` emitted `-0.0` as `0x8000_0000` / `0x8000_0000_0000_0000`.
   - **New:** Canonical writers convert `-0.0` to `+0.0` (`0x0000...`); readers accept `-0.0` and normalize to `+0.0`.
   - **Justification:** Guarantees byte-for-byte determinism across `PartialEq`-equal inputs and aligns with `zc-registry`'s `-0.0 -> 0.0` rule. Documented in `docs/guides/zc-save.md` §5.1 & §9.

---

## 4. Cell-Order Proof Against Real `zc-world`

Verified directly against `crates/zc-world/src/coords.rs`, `section.rs`, and `column.rs`:
- `zc_world::section_index(x, y, z)` (`coords.rs:327-333`): `(y << 8) | (z << 4) | x` for `x, y, z in 0..16`.
- `ChunkSection::get_block(x, y, z)` / `set_block(x, y, z, id)` (`section.rs:120-161`): indexes `blocks[section_index(x, y, z)]`.
- `zc_save::encode_section` (`codec.rs`): loops `y in 0..16` (outer), `z in 0..16` (middle), `x in 0..16` (inner), visiting `cell_idx = (y << 8) | (z << 4) | x`.
- `zc_save::decode_section` (`codec.rs`): unpacks `lx = idx & 15`, `lz = (idx >> 4) & 15`, `ly = idx >> 8`, satisfying `(ly << 8) | (lz << 4) | lx == idx`.
- `ChunkColumn::sections()` (`column.rs:60`): `section_y = 0..16` ascending, covering `MIN_Y = -64` (`-64..=-49`) through `MAX_Y = 191` (`176..=191`).
- Empirically locked by `r9_cell_order_asymmetric_yzx_proof_against_real_zc_world` placing distinct ores at mutually-permuted `(3, 1, 2)`, `(1, 2, 3)`, `(2, 3, 1)` and asserting exact wire palette first-occurrence order and decoded coordinates.

---

## 5. Guide-as-Spec Ambiguities Found & Resolved in `docs/guides/zc-save.md`

A second independent implementer reading the original `docs/guides/zc-save.md` would have hit **14 ambiguities**, all now resolved normatively in §3–§9:
1. `-0.0` float handling (canonicalize vs preserve) -> specified in §5.1 & §9.
2. `health` sign/range constraints -> specified finite `>= 0.0` (no upper cap) in §5.3 & §5.6.
3. Units for `feet`, `velocity`, `yaw`, `pitch` (radians vs degrees) -> specified in §5.3 & §5.6.
4. Whether finite subnormal floats are permitted -> specified permitted bit-for-bit in §5.1.
5. Whether readers reject or accept non-minimal adjacent RLE runs -> specified MUST reject (`NonMinimalRleRun`) in §5.4.
6. Whether readers reject duplicate or unused palette entries -> specified MUST reject both (`DuplicatePaletteEntry`, `UnusedPaletteEntry`) in §5.4.
7. Whether readers require first-occurrence palette order -> specified canonical writers use YZX first-occurrence; readers accept any permutation of unique, used entries (§5.4).
8. All-air non-empty section (`is_empty = 0`, `palette = ["zc:air"]`) -> moved into normative §5.4 (was buried in §6).
9. Whether readers accept unsorted chunks/commands and what order `LoadedSave::commands` returns -> specified in §5.4 & §5.5.
10. Unknown section tag `0`, duplicate unknown tags, and zero-length unknown payloads -> specified in §5.2.
11. Exact CRC32 byte coverage (`tag || length || payload`) and `< 16`-byte trailing error precedence (`TrailingData` vs `UnexpectedEof`) -> specified in §5.2.
12. `entity.kind_key` syntax rules vs catalog membership -> specified `<namespace>:<name>` syntax in §5.1 & §5.6.
13. `MAX_NON_EMPTY_SECTIONS` resource bound and `inspect_header` exact validation scope -> specified in §4, §5.4, §5.7, §6.
14. `world_hash()` light-reset honesty (lit worlds have a different `world_hash()` immediately after `load_world` because `world_hash()` includes sky/block light) -> specified in §3.

---

## 6. Read-Only Viewer Context (`crates/zc-render/examples/viewer.rs` F5/F9 Audit)

Inspected read-only (`save_to_disk` lines 714–773, `load_from_disk` lines 778–885); **not modified**:
1. **Non-durable save (`save_to_disk:756-759`):** `std::fs::write(&tmp, &bytes)` followed by `std::fs::rename(&tmp, &path)` does not call `File::sync_all()` before rename or sync the parent `saves/` directory; a crash/power loss can yield a zero-length save. Temp path is fixed (`world.zcsave.tmp`) and left behind if rename fails.
2. **Unbounded file read before cap check (`load_from_disk:780`):** `std::fs::read(&path)` reads the entire file into RAM before `zc_save::load_world` checks `MAX_FILE_BYTES`; should check `std::fs::metadata(&path)?.len() <= MAX_FILE_BYTES as u64` first.
3. **`meta.seed` not restored to `self.seeds` (`load_from_disk:817-884`):** Window title keeps showing the old seed, and a subsequent F5 overwrites the save's `seed` with the old `self.seeds.current()`.
4. **`meta.game_tick` discarded (`load_from_disk:823`):** `Sim::new(...)` resets `sim.tick()` to `0`, discarding `meta.game_tick`.
5. **Entity `yaw` and `health` discarded (`load_from_disk:862-875`):** `self.entities.spawn(kind, feet)` spawns every mob with default yaw and full health, ignoring saved `entry.yaw` and `entry.health`.
6. **Unknown entity keys silently dropped (`load_from_disk:863`):** No warning or dropped-count log when `EntityKind::from_key` returns `None`.
7. **`day_ticks` wrapped mod 24,000 and `player_health` clamped to `1.0..=20.0` (`load_from_disk:818,822`):** Loses multi-day tick totals and resurrects a `0.0` HP player to `1.0` HP.
8. **Stale UI/input state not cleared on F9 load:** `command_edit_target`, `command_input`, `break_held`, `place_held`, `play_keys`, and `pending_toggle_fly` carry over from the previous world into the loaded world.

---

## 7. Exact Verification Results

All commands run against the real `crates/zc-registry` and `crates/zc-world` crates (`rustc 1.100.1`):

- **`cargo fmt --check -p zc-save`**: PASS (exit code 0, zero diffs)
- **`cargo clippy -p zc-save --all-targets -- -D warnings -W clippy::pedantic`**: PASS (exit code 0, zero warnings)
- **`cargo test -p zc-save`**: PASS — **28 passed, 0 failed, 0 ignored**:
  - Unit tests (`src/lib.rs`): **3 passed** (`0.00s`)
  - Integration tests (`tests/save_tests.rs`): **24 passed** (`3.23s`)
  - Doc-tests (`src/lib.rs`): **1 passed** (`0.11s`)
- **`cargo run --release -p zc-save --example bench_save`**:
  - Fixture: `25` chunks, `225` non-empty sections, `16` commands, `64` entities
  - Encoded size: `320,093` bytes (`12,803.7` B/chunk, `1,422.6` B/non-empty section)
  - World hash: `0x161940044f574bfd`
  - `save_world` (200 iters): `1,974.291 ms` total | `9.871 ms/op`
  - `load_world` (200 iters): `712.993 ms` total | `3.565 ms/op`
  - `inspect_header` (200 iters): `131.251 ms` total | `0.656 ms/op` (`656.3 us/op`)
- **Archive integrity (`zacraftntion-r9-roast-fixed.zip`)**: `target/` deleted prior to packaging; exact zip byte size and SHA-256 computed on the final file and reported in chat.
