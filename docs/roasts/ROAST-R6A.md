# R6a Roast Report: `zc-behavior` (Fluids + Falling Blocks)

- **Reviewer / Fixer:** Neon (adversarial roast-and-fix gate after R6a, before R6b redstone/TNT/pistons)
- **Scope audited:** Real `crates/zc-behavior` (`src/lib.rs`, `src/fluid.rs`, `src/falling.rs`, `tests/behavior_tests.rs`, `examples/bench_behavior.rs`), `docs/guides/zc-behavior.md`, and read-only composition-root context `crates/zc-render/examples/viewer.rs`. Verified against separable labelled test doubles for `zc-registry` and `zc-world` matching their guides (discarded from deliverable zip).
- **Contract checked:** `docs/guides/zc-behavior.md` and `docs/briefs/R6A-NEON-BRIEF.md`. Pinned delays (`5` water, `15` lava, `2` falling), decay (`1` water, `2` lava compressed to `3..=1`), levels (`8` source, `7`/`3` falling), and public API preserved without breaking changes.

---

## 1. Findings by Severity

### Critical (0)
None. Core fluid level propagation, falling-block stepping, water/lava solidification, unloaded-border containment, `i32` overflow safety (`checked_offset`), determinism (zero `HashMap`/`HashSet`/floats/clocks), `#![forbid(unsafe_code)]`, and outcome bounds (`<= 5` edits, `<= 19` deduplicated schedules, `<= 7` neighbor-change schedules) held up under adversarial testing.

### Major (2)

1. **[F1 — Major] Falling-block data loss on custom registries missing `SAND`/`GRAVEL`**
   - **Location:** `crates/zc-behavior/src/falling.rs:29-30`
   - **Evidence:** `step_falling` called `commit_edit(world, registry, pos, builtin::AIR, &mut outcome)` **before** `commit_edit(world, registry, below, falling_state, &mut outcome)`. Because `AIR` (`0`) is pre-registered in every `Registry`, if a custom `Registry` does not contain `falling_state` (`SAND` or `GRAVEL`), the first write succeeded and permanently cleared `pos` to `AIR` while the destination write failed with `Err(WorldError::UnknownBlockState)`.
   - **Status:** **Fixed.** Guarded `if !registry.contains_id(falling_state) { return outcome; }` before any world mutation in `step_falling`.
   - **Regression test:** `regression_falling_block_not_deleted_on_custom_registry_missing_state`.

2. **[F2 — Major] Guide-vs-code public API signature drift (`schedule_request_for` not `const fn`)**
   - **Location:** `crates/zc-behavior/src/lib.rs:268` vs `docs/guides/zc-behavior.md:151`
   - **Evidence:** `docs/guides/zc-behavior.md` §4 documented `pub const fn schedule_request_for(&self, pos: BlockPos, state: BlockStateId) -> Option<ScheduleRequest>`, while `src/lib.rs:268` declared a non-`const` `pub fn` using `?`. Callers compiling against the guide in `const` context would fail to compile.
   - **Status:** **Fixed.** Converted `BehaviorEngine::schedule_request_for` to `pub const fn` using edition-2021 `let ... else` (100% backwards-compatible).
   - **Regression test:** `regression_schedule_request_for_is_const_fn`.

### Minor (3 Fixed, 4 Deferred)

3. **[F3 — Minor] Strict `clippy::pedantic -D warnings` failures**
   - **Location:** `crates/zc-behavior/src/lib.rs` (12 items), `crates/zc-behavior/tests/behavior_tests.rs:154, 216`
   - **Evidence:** `cargo clippy -p zc-behavior --all-targets --no-deps -- -D clippy::pedantic -D warnings` failed with 12 `clippy::must_use_candidate` errors on pure/query public functions and methods in `src/lib.rs`, plus 4 `clippy::cast_possible_truncation` / `clippy::cast_sign_loss` errors on `(8 - dist) as u8` and `(7 - d) as u8` in `tests/behavior_tests.rs`.
   - **Status:** **Fixed.** Added `#[must_use]` to all 12 pure/query items in `src/lib.rs` and replaced unchecked casts with `u8::try_from(...).unwrap()` in `tests/behavior_tests.rs`.

4. **[F4 — Minor] Out-of-range level inconsistency in `next_horizontal_level`**
   - **Location:** `crates/zc-behavior/src/lib.rs:219-228`
   - **Evidence:** `next_horizontal_level(FluidKind::Water, level)` used `level.saturating_sub(WATER_DECAY)`, returning `8` for `level = 9` and `254` for `level = 255` (invalid fluid levels), whereas `FluidKind::Lava` returned `0` for all out-of-range values.
   - **Status:** **Fixed.** Restricted `FluidKind::Water` to `1..=builtin::FLUID_SOURCE_LEVEL => level - WATER_DECAY, _ => 0`, preserving all valid levels `0..=8` and returning `0` for invalid levels consistently with lava.
   - **Regression test:** `regression_next_horizontal_level_out_of_range_returns_zero`.

5. **[F5 — Minor] Guide-vs-code and viewer wiring documentation drift**
   - **Location:** `docs/guides/zc-behavior.md` (§4, §6, §7) vs `crates/zc-render/examples/viewer.rs:409-437`
   - **Evidence:** (a) §4 wiring example showed an uncapped single `take_due_updates` pass whereas `viewer.rs:409-437` drains in a loop capped at `8,192` updates/tick and defers leftovers with delay `1`; (b) §6 did not explicitly document the conservative unknown-`BlockStateId` asymmetry (`false` in `has_infinite_water_support_below` vs `true` in `is_falling_support`) or custom-registry falling guard; (c) §7 test counts and benchmark table reflected pre-roast counts.
   - **Status:** **Fixed.** Updated `docs/guides/zc-behavior.md` §4, §6, and §7.

---

## 2. Owner-Requested Contract Correction (Mid-Roast, Not a Roast Finding)

Mid-roast, the owner updated the water/lava solidification contract to form `builtin::OBSIDIAN` (`BlockStateId(35)`, key `"zc:obsidian"`, `BUILTIN_COUNT = 36` in `zc-registry`, added to the labelled `zc-registry` test double with all other IDs unchanged). This is a contract evolution requested by the owner, not a roast defect in the original R6a implementation:

1. Water (source or flowing) flowing into a lava **source** (horizontal or downward) -> `builtin::OBSIDIAN`.
2. Water (source or flowing) flowing into **flowing** lava (horizontal or downward) -> `builtin::COBBLESTONE` (unchanged).
3. Lava (source or flowing) flowing **down** onto water from above -> `builtin::STONE`.
4. **Flowing** lava entering water horizontally -> `builtin::COBBLESTONE`.
5. **Source** lava entering water horizontally -> `builtin::OBSIDIAN`.

- **Code updated:** `crates/zc-behavior/src/fluid.rs` (`interaction_result`, `try_flow_down`, `try_flow_into_target`).
- **Guide updated:** `docs/guides/zc-behavior.md` (§1, §2, §3, §7).
- **Tests updated/added:** `water_lava_interactions_stone_and_cobblestone`, `exhaustive_water_lava_interaction_matrix_all_directions`, and dedicated `owner_correction_obsidian_cobblestone_stone_interactions` covering all five cases.

---

## 3. Deferred Items (with Written Reasons)

1. **[D1 — Minor, Deferred] Transient lower-level back-spread during multi-tick drying of long channels (`src/fluid.rs`)**
   - **Observation:** Removing a water source at the head of a 7-cell horizontal channel dries completely to `AIR` and empties the queue, but during intermediate ticks local asynchronous decay can briefly write a lower-level water cell (e.g., `WATER_LEVEL_4` / `WATER_LEVEL_2`) back into the vacated source cell before drying it to `AIR`.
   - **Reason deferred:** Inherent to purely local, fixed-delay cellular-automaton fluid decay (same behavior class as Minecraft Java's local fluid tick); a cell cannot locally distinguish a neighbor that is about to decay on the same tick from one still fed by a distant source without adding non-local BFS, extra block states, or retuning pinned delays. Covered by `water_channel_dries_completely_and_partial_decay_re_spreads`.

2. **[D2 — Minor, Deferred] Per-call `Vec` allocations on active updates (`src/lib.rs:117-121, 317`)**
   - **Observation:** Active `scheduled_update` calls allocate two small `Vec`s (`edits`, `schedule`) and `neighbor_changed` allocates a `Vec`.
   - **Reason deferred:** Replacing `Vec<T>` with fixed-capacity inline storage would break the public API (`BehaviorOutcome` fields and `neighbor_changed` return type), which is forbidden unless required by a Critical finding. No-op hot paths (stable oceans/lakes, inert blocks, unloaded/out-of-bounds calls) already allocate zero bytes.

3. **[D3 — Minor, Deferred] Redundant 1-step self-schedule on fluid upgrade & double fluid wakeup on falling move+land (`src/fluid.rs:37-39`, `src/falling.rs:24, 39`)**
   - **Observation:** Upgrading a flowing fluid cell enqueues itself for a follow-up check (usually a 1-step no-op), and a falling block wakes adjacent fluids both on its final move step and again on its landing step 2 ticks later.
   - **Reason deferred:** Both are strictly bounded 1-step no-ops that never loop, and keeping them honors the pinned R6a contract ("every cell you changed... gets a schedule request" and "a falling block that lands schedules its neighbours") while preventing missed wakeups if adjacent fluids mutate between ticks.

4. **[D4 — Minor, Deferred, Out-of-Scope Context] `viewer.rs:416` drops `due_updates` capacity per loop iteration**
   - **Observation:** `let due = std::mem::take(&mut self.due_updates);` in `crates/zc-render/examples/viewer.rs:416` drops the `Vec`'s heap allocation every tick instead of reusing capacity.
   - **Reason deferred:** `viewer.rs` is read-only composition-root context outside `crates/zc-behavior` and is not modified in this deliverable. Flagged for the next viewer/integration pass.

---

## 4. Breaking Changes

**None to public Rust API signatures/types.** All roast fixes preserve the public API, pinned tick delays, decay rates, fluid levels, neighbor/spread orders, priorities, struct layouts/sizes, and `BehaviorOutcome` bounds. Behavioral note: per the owner-requested mid-roast contract correction in §2, `zc-behavior` now depends on `zc_registry::builtin::OBSIDIAN` (ID `35`, `BUILTIN_COUNT = 36`) for water/lava solidification. Making `BehaviorEngine::schedule_request_for` a `const fn` and adding `#[must_use]` attributes are strictly backwards-compatible.

---

## 5. Attack-List Verification Summary

Additional adversarial tests added to `crates/zc-behavior/tests/behavior_tests.rs` (10 new tests, bringing the suite from 17 to 27 integration tests + 1 doc-test = 28 total):
- `regression_falling_block_not_deleted_on_custom_registry_missing_state` (F1)
- `regression_schedule_request_for_is_const_fn` (F2)
- `regression_next_horizontal_level_out_of_range_returns_zero` (F4)
- `water_channel_dries_completely_and_partial_decay_re_spreads` (decay cascades & partial-decay re-spread)
- `exhaustive_water_lava_interaction_matrix_all_directions` (every water/lava source/flowing combo horizontally across all 4 directions, downward, upward `neighbor_changed` wakeup, and level-1 horizontal reach boundary)
- `owner_correction_obsidian_cobblestone_stone_interactions` (all 5 owner-requested `OBSIDIAN`/`COBBLESTONE`/`STONE` solidification cases)
- `infinite_water_edge_cases_and_config_toggle` (2×2 diagonal pool, false-positive guards over air/flowing water/lava/torch/`MIN_Y`, `infinite_water: false`)
- `fluid_flow_non_replaceable_blocks_chunk_seams_and_y_edges` (leaves/glass/top-slab/torch non-replaceability, positive and negative chunk-border seams, lava drying, `MIN_Y`/`MAX_Y` edges)
- `falling_blocks_slab_top_support_removed_mid_fall_and_out_of_order_column` (`OAK_SLAB_TOP` landing, support removal mid-fall, out-of-order stacked column scheduling)
- `adversarial_checkerboard_fluids_full_chunk_ocean_and_extreme_coords` (16×16 alternating water/lava checkerboard determinism & termination within caps, 16×16×2 ocean stability, `i32::MIN`/`i32::MAX` overflow safety)

---

## 6. Exact Verification Results

Environment: sandbox VM (`Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, `Linux 6.12.105+ x86_64`, `rustc 1.100.1 (20ddd0171 2026-11-25)`), tested against separable labelled `zc-registry`/`zc-world` test doubles.

- **Format check:**
  - `cargo fmt --check --manifest-path crates/zc-behavior/Cargo.toml` -> **PASS** (exit 0)
- **Clippy pedantic:**
  - `cargo clippy -p zc-behavior --all-targets --no-deps -- -D clippy::pedantic -D warnings` -> **PASS** (0 warnings, 0 errors, exit 0)
- **Full tests:**
  - `cargo test -p zc-behavior` -> **PASS** (`0` unit tests + `27` integration tests + `1` doc-test = **28 passed, 0 failed, 0 ignored**)
- **Benchmark (`--release`, sandbox VM, labelled test doubles):**
  - `cargo run --release -p zc-behavior --example bench_behavior`:
    - `fluid_step (4-way spread + reset)`: `500,000` ops | `190.199 ms` | `380.40 ns/op` | `edits=2,000,000`
    - `fluid_step (stable ocean no-op)`: `500,000` ops | `79.789 ms` | `159.58 ns/op` | `edits=0`
    - `falling_step (1-cell fall + reset)`: `500,000` ops | `328.839 ms` | `657.68 ns/op` | `edits=1,000,000`

---

## 7. Deliverable Package

- **Archive:** `zacraftntion-r6a-roast-fixed.zip`
- **Contents:** `crates/zc-behavior/`, `docs/guides/zc-behavior.md`, `ROAST-R6A.md` (`target/` deleted; labelled test doubles excluded; nothing published or pushed).
- **Size & SHA-256:** Recorded in final chat handoff after archive creation.
