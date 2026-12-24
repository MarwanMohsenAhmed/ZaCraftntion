# Roast & Fix Report: `zc-registry`

**Audit target:** `crates/zc-registry` (`src/lib.rs`, `src/builtin.rs`, `Cargo.toml`) and `docs/guides/zc-registry.md`
**Toolchain:** `rustc 1.100.1`, `cargo 1.100.1`, `clippy 0.1.100`, `rustfmt 1.11.0-stable` (Linux `x86_64`)
**Target hardware context:** Ryzen 5 3400G (32 KB L1d/core), integrated Vega, 16 GB shared RAM

---

## 1. Findings Summary

| ID | Severity | Location (pre-fix) | Summary | Status |
|---|---|---|---|---|
| F-01 | **Critical** | `src/lib.rs:290` vs `docs/guides/zc-registry.md:324` | `zc:air` had `RenderLayer::Cutout` in code while the R3 guide explicitly claimed `RenderLayer::Opaque`. | **Fixed** (`src/lib.rs`) |
| F-02 | **Critical** | `src/lib.rs:343-347`, `src/lib.rs:449` | Off-by-one capacity cap (`65_535` instead of `65_536`) made `BlockStateId(u16::MAX)` unreachable, and two unchecked `as u16` casts failed `clippy::pedantic` (`cast_possible_truncation`). | **Fixed** (`src/lib.rs`, guide) |
| F-03 | **Major** | `src/lib.rs:311-316` | Key validation only checked `is_empty()`, accepting whitespace, newlines, uppercase, missing colons, and multi-colon garbage that will break `zc-save` palettes and Minecraft translation. | **Fixed** (`src/lib.rs`, guide) |
| F-04 | **Major** | `src/lib.rs:293`, `src/lib.rs:165-167` | `zc:air` had `hardness: 0.0`, making `air.is_breakable() == true`. | **Fixed** (`src/lib.rs`, guide) |
| F-05 | **Major** | `src/lib.rs:10` | Crate doc claimed `#[forbid(unsafe_code)]` (wrong attribute syntax) and `src/lib.rs` did not actually enforce `#![forbid(unsafe_code)]` itself. | **Fixed** (`src/lib.rs`, guide) |
| F-06 | **Major** | `src/lib.rs:453-677` | Severe test-coverage holes: only 5 unit tests and 0 doc-tests; `CapacityExceeded`, `contains_id`, `Display`/`Error`, `±inf` hardness, high-bit masks, `is_full_cube`, `occludes_face(NONE)`, and struct sizes were untested. | **Fixed** (`src/lib.rs`, guide) |
| F-07 | **Major** | `src/builtin.rs:113,124` | `zc:water` and `zc:lava` have `hardness: 100.0`, so `is_breakable()` returns `true` for fluids. | **Deferred** (documented explicitly in guide; preserves R0 assumption) |
| F-08 | **Major** | `src/lib.rs:135-154`, `src/lib.rs:191-227` | `&'static str` keys block runtime/modded block registration and unknown-block Minecraft import placeholders without leaking memory. | **Deferred** (next-stage design in §5) |
| F-09 | **Major** | `src/lib.rs:100-154` | Missing collision/outline AABBs, per-face texture/tint descriptors, and behavioral flags forces `zc-physics`, `zc-meshing`, `zc-behavior`, and `zc-entities` to hardcode parallel tables by `BlockStateId`. | **Deferred** (next-stage design in §5) |
| F-10 | **Major** | `src/lib.rs:135-154`, `src/lib.rs:389` | AoS `BlockDef` packs 16 B cold `&'static str` + 5 B padding into every 32 B entry; at 2,000+ states, `defs` (64 KB) overflows Ryzen 5 3400G's 32 KB L1d cache. | **Deferred** (next-stage design in §5) |
| F-11 | **Minor** | `src/builtin.rs:200-207`, `src/lib.rs:368-371` | `Registry::builtin()` grew `Vec`/`HashMap` repeatedly from capacity 1/0, and `build()` called redundant `self.defs.shrink_to_fit()` right before `into_boxed_slice()`. | **Fixed** (`src/lib.rs`, `src/builtin.rs`) |
| F-12 | **Minor** | `src/lib.rs:335-336` | Fragile `(def.hardness - (-1.0)).abs() == 0.0` float-compare workaround and uncanonicalized `-0.0` hardness stored with sign bit set. | **Fixed** (`src/lib.rs`, guide) |
| F-13 | **Minor** | `src/lib.rs:445` | `Registry::iter()` returned `impl ExactSizeIterator` without `DoubleEndedIterator` or `FusedIterator`. | **Fixed** (`src/lib.rs`, guide) |
| F-14 | **Minor** | `src/builtin.rs:6,73` | No compile-time assertion keeping `BUILTIN_COUNT` synced with `BUILTIN_DEFS.len() + 1`. | **Fixed** (`src/builtin.rs`) |
| F-15 | **Minor** | `docs/guides/zc-registry.md:162,261` | Guide miscounted `BlockDef` as "six 1-byte fields" (actual: seven + 5 B padding) and leaked `mut self` into the public `build` signature. | **Fixed** (`docs/guides/zc-registry.md`) |
| F-16 | **Minor** | `src/lib.rs:134,191` | `BlockDef` and `RegistryError` derive `PartialEq` over `f32`, breaking reflexivity on `InvalidHardness { value: NaN }` and preventing `Eq`/`Hash`. | **Deferred** (breaking if `f32` changed) |
| F-17 | **Minor** | `src/lib.rs:87,100,118,192` | Public enums lack `#[non_exhaustive]`, making every future variant a semver-breaking change for downstream exhaustive `match`es. | **Deferred** (evaluate with next-stage API) |
| F-18 | **Minor** | `src/builtin.rs:82-92`, `src/lib.rs:130` | `ToolTag::Shears` is defined and documented for leaves/wool, yet zero builtin blocks use it (`oak_leaves` uses `Hoe` only; single `ToolTag` cannot express multi-tool harvesting). | **Deferred** (next-stage design in §5) |

---

## 2. Detailed Findings

### Critical

#### F-01: Direct code-vs-guide lie on `zc:air` render layer (`src/lib.rs:290` vs `docs/guides/zc-registry.md:324`)
`RegistryBuilder::new()` set `air.render_layer = RenderLayer::Cutout` (`src/lib.rs:290`), while the R3 integration clarification in `docs/guides/zc-registry.md:324` explicitly told every downstream crate: `` `zc:air` is `Opaque` by convention (never meshed) ``. Downstream crates are briefed from the guide, not the source; any mesher or filter inspecting `render_layer == RenderLayer::Cutout` before `is_air()` would silently pull air into the cutout pass. Neither test nor doc checked `air.render_layer`.
**Fix:** Changed `air.render_layer` in `src/lib.rs` to `RenderLayer::Opaque` to match the published R3 contract, and pinned it in `air_is_pre_registered_at_zero`.

#### F-02: Off-by-one capacity limit and pedantic-failing `as u16` casts (`src/lib.rs:343-347`, `src/lib.rs:449`)
`BlockStateId` wraps `u16` (`65_536` values: `0..=65_535`), yet `src/lib.rs:343` rejected registration at `self.defs.len() >= usize::from(u16::MAX)` (`65_535`), making `BlockStateId(65_535)` unreachable with no documented sentinel reason. Worse, `self.defs.len() as u16` (`src/lib.rs:347`) and `idx as u16` (`src/lib.rs:449`) failed `cargo clippy --all-targets -- -D warnings` under `clippy::pedantic` (`clippy::cast_possible_truncation`).
**Fix:** Replaced the check and cast in `register()` with `u16::try_from(self.defs.len()).map_err(|_| RegistryError::CapacityExceeded)?`, unlocking all `65_536` `u16` IDs (`0..=65_535`) with zero casts. Replaced `idx as u16` in `iter()` with `u16::try_from(idx).unwrap_or(u16::MAX)` (infallible under the `len <= 65_536` invariant). Updated `CapacityExceeded` display text to `65536` and added `capacity_allows_all_65536_u16_ids_then_rejects`.

### Major

#### F-03: Missing key format validation (`src/lib.rs:311-316`)
The guide claims keys follow `"<namespace>:<name>"` (`docs/guides/zc-registry.md:30`), and `zc-save`/`zc-replay` will serialize `BlockDef::key` into palette headers (`docs/guides/zc-registry.md:289`). Yet `register()` only checked `def.key.is_empty()`. It accepted `"   "`, `"stone"`, `":stone"`, `"zc:"`, `"zc:a:b"`, `"ZC:Stone"`, and `"zc:stone\n"`. Malformed keys corrupt line/text palettes, break case-sensitive lookups, and complicate Minecraft namespace translation.
**Fix:** Added `is_valid_key` enforcing `<namespace>:<name>` (exactly one `:`, non-empty lowercase ASCII `[a-z0-9_.-]` namespace, non-empty `[a-z0-9_./-]` name) and added `RegistryError::InvalidKey(&'static str)` (see §3 migration notes).

#### F-04: `zc:air` reported `is_breakable() == true` (`src/lib.rs:293`)
`RegistryBuilder::new()` set `air.hardness = 0.0`, so `air.is_breakable()` returned `true`. Empty space is not a mineable block; any physics/gameplay interaction querying `def.is_breakable()` without a redundant `is_air()` guard would treat air as instant-mineable.
**Fix:** Set `air.hardness = -1.0` so `air.is_breakable()` returns `false`, matching bedrock's unbreakable convention. Documented in the guide and asserted in `air_is_pre_registered_at_zero`.

#### F-05: Missing crate-level `#![forbid(unsafe_code)]` and broken doc syntax (`src/lib.rs:10`)
`src/lib.rs:10` advertised `` `#[forbid(unsafe_code)]` `` (missing `!`) as a crate guarantee, but the crate itself had no `#![forbid(unsafe_code)]` attribute — relying solely on workspace root lints.
**Fix:** Added `#![forbid(unsafe_code)]` to `src/lib.rs` and fixed the doc comment.

#### F-06: Severe test-coverage holes (`src/lib.rs:453-677`)
The entire crate had only 5 unit tests and 0 doc-tests. Untested code paths included `CapacityExceeded`, `contains_id`, missing ID/key lookups, `RegistryBuilder::default`/`is_empty`, `BlockStateId` traits (`Display`, `Default`, `Ord`, `Hash`), `RegistryError` `Display`/`Error`, `±inf` and near-boundary negative hardness, high-bit `face_occlusion` (`0x80`, `0xFF`), `occludes_face(NONE)` and multi-bit masks, `is_full_cube`, `is_light_blocking` for non-air blocks, and the guide's claimed `size_of` layout.
**Fix:** Added 8 focused regression tests (total: 13 unit tests) plus 1 runnable crate-level doc-test.

#### F-07: Fluids report `is_breakable() == true` (`src/builtin.rs:113,124`)
`zc:water` and `zc:lava` carry `hardness: 100.0`, inherited from Minecraft's legacy blast-resistance hack, causing `is_breakable()` to return `true`.
**Status:** Deferred (values preserved to avoid breaking existing R0/R1 assumptions); explicitly flagged in the guide so `zc-physics`/`zc-game` filter `render_layer != RenderLayer::Fluid` before treating a block as mineable.

#### F-08: `&'static str` keys block runtime blocks and Minecraft import placeholders (`src/lib.rs:137,196,278,390`)
`BlockDef::key` and `RegistryError` require `&'static str`. When `zc-save` imports a Minecraft world with unknown or modded blocks (which `ARCHITECTURE.md:108-111` requires preserving as placeholders) or when data packs load at runtime, callers cannot register dynamic keys without leaking heap memory.
**Status:** Deferred to next stage (§5).

#### F-09: Missing geometry, rendering, and gameplay descriptors (`src/lib.rs:100-154`)
`BlockShape::NonFull` conflates `zc:torch` (no collision, thin stick) and `zc:lantern` (solid collision, hanging box). `BlockDef` has no collision/outline AABBs, no per-face texture/tile or biome-tint descriptors, and no replaceability/flammability/gravity/slipperiness/sound/hazard metadata. Downstream crates (`zc-meshing`, `zc-render`, `zc-physics`, `zc-behavior`, `zc-entities`) are forced into fragile parallel match tables keyed by `builtin::*` IDs.
**Status:** Deferred to next stage (§5).

#### F-10: AoS `BlockDef` layout hurts L1d cache density at scale (`src/lib.rs:135-154`, `src/lib.rs:389`)
`BlockDef` is 32 bytes: 16 bytes are the cold `&'static str` key (never touched in lighting/meshing/physics inner loops) and 5 bytes are alignment padding. Only 11 bytes are actual block properties (and only ~6 bytes are hot in lighting/meshing). At 25 states (800 B) this fits in L1d, but at 2,000+ states (a realistic palette with directional/waterlogged/redstone variants), `defs` balloons to 64 KB — 2× the 32 KB L1d cache on Ryzen 5 3400G.
**Status:** Deferred to next stage (§5).

### Minor

- **F-11 (`src/builtin.rs:200-207`, `src/lib.rs:368-371`) — Fixed:** `Registry::builtin()` started from `Vec` cap 1 and `HashMap` cap 0, reallocating multiple times for a known 25-state table; `RegistryBuilder::build()` also called redundant `self.defs.shrink_to_fit()` right before `into_boxed_slice()`. Added `pub(crate) RegistryBuilder::with_capacity(usize)` and removed the redundant shrink.
- **F-12 (`src/lib.rs:335-336`) — Fixed:** Replaced `(def.hardness - (-1.0)).abs() == 0.0` with exact bit comparison `def.hardness.to_bits() == (-1.0_f32).to_bits()` and canonicalized `-0.0` hardness to `+0.0`.
- **F-13 (`src/lib.rs:445`) — Fixed:** Widened `Registry::iter()` return bound to `impl ExactSizeIterator<Item = (BlockStateId, &BlockDef)> + DoubleEndedIterator + FusedIterator`.
- **F-14 (`src/builtin.rs:6,73`) — Fixed:** Added `const _: () = assert!(BUILTIN_DEFS.len() + 1 == BUILTIN_COUNT);`.
- **F-15 (`docs/guides/zc-registry.md:162,261`) — Fixed:** Corrected `BlockDef` layout count ("seven 1-byte fields + 5 B padding") and removed `mut` from the documented `build(self)` signature.
- **F-16 (`src/lib.rs:134,191`) — Deferred:** `PartialEq` over `f32` breaks reflexivity on `RegistryError::InvalidHardness { value: NaN }`.
- **F-17 (`src/lib.rs:87,100,118,192`) — Deferred:** Adding `#[non_exhaustive]` now would break existing downstream exhaustive matches; evaluate during the next-stage registry expansion.
- **F-18 (`src/builtin.rs:82-92`, `src/lib.rs:130`) — Deferred:** `ToolTag::Shears` is unused across all 25 builtins because `BlockDef` only holds one `ToolTag`.

### What Is Genuinely Fine
- `BlockStateId` (`#[repr(transparent)]` over `u16`, `AIR = 0`, `const fn` accessors), `face_mask` 6-bit layout, zero external dependencies, `by_key` staying private (so `HashMap` iteration order cannot leak non-determinism), and the build-once/read-many immutable `Registry` architecture are solid.

---

## 3. API Changes & Migration Notes

One justified breaking change and two behavioral fixes were made:

1. **`RegistryError::InvalidKey(&'static str)` added** (breaking for exhaustive `match` on `RegistryError`, and rejects malformed keys in `RegistryBuilder::register`):
   - **Migration:** Add a `RegistryError::InvalidKey(key) => ...` arm to any exhaustive `match` on `RegistryError`. Ensure custom test keys in downstream crates use valid `<namespace>:<name>` syntax (e.g. `"test:solid"` instead of `"solid"`).
2. **`zc:air` properties aligned**:
   - `render_layer`: `Cutout` -> `Opaque` (matches the already-published R3 guide in `docs/guides/zc-registry.md:324`).
   - `hardness`: `0.0` -> `-1.0` (`air.is_breakable()` is now `false`).
   - **Migration:** No changes needed for `zc-world`, `zc-lighting`, `zc-terrain`, `zc-meshing`, or `zc-render` unless a test explicitly asserted `air.render_layer == RenderLayer::Cutout` or `air.is_breakable() == true`.
3. **Capacity cap fixed (`65_535` -> `65_536`)** and **`Registry::iter()` widened** (`+ DoubleEndedIterator + FusedIterator`):
   - Strictly backwards-compatible unless a test explicitly asserted `65535` in `CapacityExceeded::to_string()`.

---

## 4. Verification & Test Counts

### Before (Baseline on Original Package)
- `cargo fmt --check`: PASS
- `cargo test`: **5 unit tests passed, 0 doc-tests**
- `cargo clippy --all-targets -- -D warnings` (with `unsafe_code = "forbid"`, `missing_docs = "warn"`, `clippy::pedantic = "warn"`): **FAILED (2 errors)** — `clippy::cast_possible_truncation` at `src/lib.rs:347` and `src/lib.rs:449`.

### After (Fixed Package)
- **Test counts:** **5 -> 13 unit tests** (+8 regression tests), **0 -> 1 doc-test** (14 total tests passing).
- **Commands & real output** (verified with standalone workspace lints `unsafe_code = "forbid"`, `missing_docs = "warn"`, `clippy::pedantic = { level = "warn", priority = -1 }`):

```text
$ cargo fmt --check
(exit 0, no output)

$ cargo clippy --all-targets -- -D warnings
    Checking zc-registry v0.1.0 (.../crates/zc-registry)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.22s

$ cargo test
running 13 tests
test tests::air_is_pre_registered_at_zero ... ok
test tests::block_state_id_traits_and_error_display ... ok
test tests::builtin_covers_property_space_and_matches_constants ... ok
test tests::face_occlusion_validation_and_predicate_edge_cases ... ok
test tests::hardness_edge_cases_and_negative_zero_canonicalization ... ok
test tests::lookups_contains_id_builder_default_and_iter_bounds ... ok
test tests::predicates_across_block_categories ... ok
test tests::rejects_duplicate_key_and_preserves_state ... ok
test tests::rejects_invalid_properties ... ok
test tests::rejects_malformed_keys_and_accepts_valid_namespaced_keys ... ok
test tests::sequential_ids_and_lookup_agreement ... ok
test tests::type_sizes_match_documented_layout ... ok
test tests::capacity_allows_all_65536_u16_ids_then_rejects ... ok

test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests zc_registry

running 1 test
test crates/zc-registry/src/lib.rs - (line 13) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
```

---

## 5. Proposed Next-Stage Extensions (Design Sketch — Not Implemented Here)

To support `zc-physics`, `zc-behavior`, `zc-entities`, expanded `zc-meshing`/`zc-render`, and `zc-save` Minecraft import without bloating hot loops on the Ryzen 5 3400G:

1. **Hot/Cold SoA Split inside `Registry`:**
   - Keep `BlockStateId(u16)` unchanged.
   - Store a compact `Box<[HotBlockProps]>` (**8 bytes/state**: `opacity: u8`, `emission: u8`, `face_occlusion: u8`, `render_layer: RenderLayer`, `shape_id: ShapeId(u16)`, `flags: u16` covering `has_collision`, `is_replaceable`, `is_fluid`, `is_hazard`, `is_climbable`, `is_gravity`). At 2,000 states, `HotBlockProps` is **16 KB** — half of Ryzen 5 3400G's 32 KB L1d cache.
   - Store cold metadata (`Box<[ColdBlockMeta]>`: interned key range, hardness, blast resistance, tool bitflags `u8`, sound group, map color, per-face texture/tint handles) in a separate slice indexed by `BlockStateId`.
2. **Interned Key Arena (`String` + `Box<[(u32, u32)]>`):**
   - Replace `&'static str` with `Cow<'static, str>` on input and a contiguous string arena inside `Registry`, returning `&str` on lookup. Unlocks runtime data packs and unknown-block Minecraft import placeholders (`zc-save`) with zero `Box::leak`.
3. **Deduplicated Shape / AABB Table (`ShapeId(u16)`):**
   - Small table of `[Aabb; N]` slices (empty, full cube, bottom/top slab, stairs, torch outline, lantern box, fence) referenced by `ShapeId`, giving `zc-physics` and raycasting exact collision vs. selection boxes without per-block `match` tables.
4. **Data-Driven Render Descriptor (`FaceTiles` + `TintSource`):**
   - Compact per-block `[TileId; 6]` (indexed by the same 6-face axis order as `face_mask`) plus `TintSource` (`None`, `Grass`, `Foliage`, `Water`) so `zc-meshing` stops hardcoding textures by `builtin::*` constants.
5. **Block-Kind + Property-State Layer (`BlockKindId(u16)`):**
   - Group related flat `BlockStateId`s (`redstone_lamp` / `redstone_lamp_lit`, `oak_slab_bottom` / `oak_slab_top`, stairs, waterlogged) under a parent `BlockKindId` with a small state-transition table (`with_property(id, prop, val) -> Option<BlockStateId>`), cleanly serving `zc-behavior` and `zc-save`'s Minecraft `Name + Properties` translation.
