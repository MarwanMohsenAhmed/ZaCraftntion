# ROAST-R6: Hostile Review of `crates/zc-behavior` (Redstone + TNT + Pistons)

**Reviewer:** Neon (hostile reviewer)  
**Target:** `crates/zc-behavior` (`src/{lib,redstone,tnt,piston,falling,fluid}.rs`), `docs/guides/zc-behavior.md`  
**Constraints:** Edition 2021 (no let-chains), `#![forbid(unsafe_code)]`, zero external dependencies, all pinned numbers preserved, all 27 existing fluid/falling tests unchanged and passing.

---

## 1. Executive Verdict

The R6b1/R6b2 core (`redstone.rs`, `tnt.rs`, `piston.rs`) is structurally clean, deterministic (`BTree`/fixed-order scans, no `HashMap`, no RNG), allocation-free on no-ops, and respects its pinned delays, priorities, and caps. However, hostile auditing across cross-system boundaries uncovered **0 Critical**, **4 Major**, and **3 Minor** findings (1 Minor fixed, 2 Minors deferred due to architectural boundaries outside `zc-behavior`).

All **4 Major** findings and **1 Minor** finding were reproduced with failing tests first, then fixed cleanly in `crates/zc-behavior` and `docs/guides/zc-behavior.md`. Zero pinned numbers were changed.

---

## 2. Severity-Rated Findings

### Critical (0)
None. No panics, integer overflows, OOB/unloaded writes, non-determinism, or cap breaches were found.

### Major (4 — All Fixed)

#### [Major] F-01: Piston popping a power source (`LEVER_ON` or lit `REDSTONE_TORCH`) fails to wake distance-2 conductor-bridged reactive blocks
- **Location:** `crates/zc-behavior/src/piston.rs` (`try_extend`)
- **Failure mode:** `try_extend` tracked only `popped_powered_wire` and called `schedule_torches_on_adjacent_conductors(term_pos)`. When a piston pushed a block (or its own head) onto `LEVER_ON` or lit `REDSTONE_TORCH`, any adjacent solid conductor `S` lost strong power, but reactive blocks (lamps, wires, torches, unprimed TNT, pistons) on other faces of `S` were never scheduled — leaving lamps stuck lit, wires stuck at 15, torches stuck off, or extended pistons stuck extended.
- **Reproduction:** `tests/roast_r6_regressions.rs::f01_piston_popping_lever_or_torch_wakes_conductor_bridged_devices` (failed on unmodified crate: lamp remained `REDSTONE_LAMP_LIT` / `BlockStateId(24)`).
- **Fix:** Track `popped_state: Option<BlockStateId>` at `term_pos` and invoke a shared `redstone::schedule_removed_redstone_wakeups` helper (waking 2-hop conductor-bridged reactive blocks for `LEVER_ON` in all 6 directions and `REDSTONE_TORCH` excluding `Down`, while keeping `schedule_torches_on_adjacent_conductors` for powered wire). Worst-case 12-block push schedules stay `<= 85 <= MAX_PISTON_SCHEDULES (96)`.

#### [Major] F-02: Extended piston retracting across an unloaded chunk border permanently orphans its piston head and bricks the piston
- **Location:** `crates/zc-behavior/src/piston.rs` (`retract`)
- **Failure mode:** When `head_pos = pos + facing` was in vertical bounds (`MIN_Y..=MAX_Y`) but in an unloaded chunk (`!world.contains_chunk(head_pos.chunk_pos())`), `retract` skipped removing the head yet still mutated `pos` from `extended_base` to `retracted_base`. Upon reloading the neighbor chunk, an orphaned `PISTON_HEAD` sat permanently in front of the retracted base, permanently blocking future extensions because `PISTON_HEAD` is `Immovable`.
- **Reproduction:** `tests/roast_r6_regressions.rs::f02_piston_retract_aborts_when_head_chunk_is_unloaded` (failed on unmodified crate: `retract` mutated the base to retracted while the head chunk was unloaded).
- **Fix:** Mirror `try_extend`'s atomic border policy: if `head_pos` is in-bounds and its chunk is unloaded, abort `retract` with zero edits (`BehaviorOutcome::default()`).

#### [Major] F-03: Retracting piston removes/overwrites ANY piston head at `pos + facing` without checking matching facing
- **Location:** `crates/zc-behavior/src/piston.rs` (`retract`)
- **Failure mode:** `retract` checked `builtin::is_piston_head(world.get_block(head_pos))` without verifying the head's facing matched `facing_idx`. If an extended piston's own head was previously destroyed (e.g., by TNT or player break) and another perpendicular/opposing piston extended its head into `head_pos`, retracting the first piston deleted the foreign piston's head (and if sticky, overwrote it with a pulled block).
- **Reproduction:** `tests/roast_r6_regressions.rs::f03_piston_retract_does_not_destroy_foreign_piston_head` (failed on unmodified crate: East-facing sticky piston overwrote North-facing foreign head `BlockStateId(85)` with `STONE` / `BlockStateId(1)`).
- **Fix:** Require `world.get_block(head_pos) == expected_head` (`builtin::piston_head_state(facing_idx)`) before removing the head or performing a sticky pull.

#### [Major] F-04: Falling sand/gravel fails to wake destination redstone/TNT/piston neighbors and distance-2 conductor-bridged devices
- **Location:** `crates/zc-behavior/src/falling.rs` (`step_falling`)
- **Failure mode:** `step_falling` woke `schedule_eligible_neighbors(pos)` (vacated cell) but only `schedule_fluid_neighbors(below)` (destination cell). Because `SAND` and `GRAVEL` are opaque full-cube redstone conductors (`is_redstone_conductor == true`) and overwrite non-colliding `LEVER_ON`, `REDSTONE_TORCH`, and `REDSTONE_WIRE_*`:
  1. Sand falling between a `LEVER_ON`/lit torch and a lamp/wire/TNT/piston/torch completed a strongly powered conductor bridge without waking the adjacent device (lamp stayed off).
  2. Sand falling onto `LEVER_ON`, lit `REDSTONE_TORCH`, or powered wire destroyed the source/wire without waking either direct reactive neighbors or distance-2 conductor-bridged devices (lamps stayed lit; inhibited torches stayed off).
- **Reproduction:** `tests/roast_r6_regressions.rs::f04_falling_sand_wakes_destination_redstone_bridge_and_crushed_source` (failed on unmodified crate: lamp remained `REDSTONE_LAMP` / `BlockStateId(23)`).
- **Fix:** Call `redstone::schedule_direct_reactive_neighbors(engine, world, below, true, &mut outcome)` (waking reactive redstone/TNT/piston neighbors without waking landed neighbor falling blocks) and `redstone::schedule_removed_redstone_wakeups(engine, world, registry, below, below_state, Some(pos), &mut outcome)`. Exact worst-case schedule count across all $2^5$ neighbor subsets is `19 == MAX_SCHEDULES_PER_UPDATE` (verified by `worst_case_caps_hold_for_falling_and_piston_source_pop`), and all 27 existing fluid/falling tests pass unchanged.

### Minor (3 — 1 Fixed, 2 Deferred)

#### [Minor — Fixed] F-05: Guide and doc-comment drift
- **Locations:** `docs/guides/zc-behavior.md` (§1, §3, §7, §8), `crates/zc-behavior/src/lib.rs` (`MAX_PISTON_SCHEDULES` doc)
- **Details:**
  - §1 line 8 phrased lamp lighting as `"weak power lighting lamps without chaining"`, conflicting with §3 line 72 (weakly powered solids only inhibit torches above them; lamps are lit directly by adjacent powered wire). Clarified.
  - `MAX_PISTON_SCHEDULES` doc and §3 cited exact collinear max `77`; updated to `<= 85` (still `<= 96`) after F-01's popped-source 2-hop wakeup.
  - Updated §7 test count/descriptions and sandbox benchmark table, and documented deferred limits and command-block consumer hooks in §8.

#### [Minor — Deferred] F-06: Same-cell TNT break + replace + re-prime fuse aliasing
- **Details:** `BehaviorEngine` is stateless (`size_of == 32` bytes) and `zc-sim::ScheduledQueue` has no `cancel_at(pos)` API. Breaking `TNT_PRIMED` cancels detonation when the cell stays `AIR`/other, but placing and re-priming a new `TNT` at the exact same `BlockPos` before the original due tick expires will detonate on the leftover earlier queue entry.
- **Deferral rationale:** Fixing requires `zc-sim::ScheduledQueue::cancel_at(pos)` or per-cell fuse metadata in a future block-entity store (`zc-sim` / `zc-world` scope, outside `zc-behavior`). Documented in `docs/guides/zc-behavior.md` §8.

#### [Minor — Deferred] F-07: Partial TNT blast or manual break on extended pistons
- **Details:** Destroying an extended piston base inside TNT radius 4 while its head sits at distance 5 leaves an orphaned `PISTON_HEAD`; destroying a head while its powered base survives at distance 5 leaves a headless extended `PISTON_BASE` until depowered (F-03 prevents it from corrupting any other piston's head on retract).
- **Deferral rationale:** `update_delay(PISTON_HEAD) == None` and the exact radius-4 sphere crater (`dx^2 + dy^2 + dz^2 <= 16`) are pinned contracts. Paired base/head break cleanup belongs in `zc-sim`. Documented in `docs/guides/zc-behavior.md` §8.

---

## 3. Audit Checklist Summary (Verified Clean)

- **Power propagation & strong/weak rules:** Wire `15..=0` decay, `LEVER_ON` 6-dir strong power, lit `REDSTONE_TORCH` 5-dir strong power (excluding `Down`), non-conductor exclusions (lamps, primed TNT, piston bases/heads, glass, leaves, slabs), weak-power non-chaining, and `PRIORITY_TNT_PRIME (-6) < PRIORITY_REDSTONE (-5)` preventing unprimed-TNT conductor flicker all verified sound.
- **Torch inverter & wire support:** Torch downward-exclusion prevents self-inhibition; wire pops cleanly on missing full-cube support including `y = MIN_Y` and `PISTON_HEAD`.
- **TNT priming / fuse / explosion / chain:** Exact 80-tick fuse, `PRIORITY_TNT_EXPLOSION = 0`, ascending YZX radius-4 sphere (`257` cells max), hardness `[0.0, 50.0)`, fluid survival, deterministic FNV-1a + SplitMix64 chain fuse (`10..=30`), and stack-allocated `[u16; 2197]` O(1) deduplicator all verified sound.
- **Oscillation & convergence bounds:** Acyclic wire networks converge monotonically to shortest-path fixed point; torch/piston oscillators run deterministically with strictly bounded per-update edits and schedules.
- **Border clipping & extreme coords:** Every offset uses `checked_offset`/`checked_add`, `is_in_bounds()`, and `contains_chunk()`; no panics at `i32::MIN`, `i32::MAX`, `MIN_Y`, or `MAX_Y`.
- **Caps honesty:** Verified constructively and mathematically: fluid/falling/redstone `<= 5` edits & `<= 19` schedules; `neighbor_changed <= 25`; TNT `<= 257` edits & `<= 512` schedules (adversarial dominating-set construction peaks at `455`); piston `<= 14 <= 26` edits & `<= 85 <= 96` schedules.
- **Pinned numbers:** Zero pinned numbers changed.

---

## 4. Command-Block Consumer Design Surface (Review Only — Not Built)

When `zc-commands` and command blocks (Impulse / Chain / Repeat, unconditional & conditional, needs-redstone vs always-active) are built later, they should consume `zc-behavior` across a clean one-way boundary (never adding `zc-commands` as a dependency of `zc-behavior`):

1. **Power query hook:** Reuse the existing cardinal power query (`is_lamp_powered`, optionally exposed under a neutral alias `is_block_powered(world, registry, pos)` — adjacent active source, powered wire `> 0`, or strongly powered solid).
2. **Stateless rising-edge detection vs Repeat ticks:**
   - For **Impulse** command blocks, encoding a `powered` bit in flat `zc-registry` states (matching `REDSTONE_LAMP`/`REDSTONE_LAMP_LIT` and retracted/extended pistons) allows `zc-behavior` to detect rising edges (`UNPOWERED -> POWERED`) statelessly and surface them via `BehaviorOutcome::edits` with zero extra fields on `BehaviorEngine`.
   - For **Repeat** command blocks (which fire every tick while remaining powered without changing `BlockStateId`), `commit_edit` elides `old_state == new_state` writes; therefore `zc-behavior` will need either a small bounded trigger list on `BehaviorOutcome` (e.g., `triggers: Vec<BlockPos>`) or `zc-game` ticking active Repeat block entities directly.
3. **Immovability, blast immunity, and reactivity:** Command blocks carry block-entity payload (command string, mode, last success count). Because `piston.rs` uses `commit_edit` (which elides `old_state == new_state` writes on identical adjacent blocks), command blocks **must** be classified `Immovable` in `classify_piston_block`, blast-immune (`hardness = -1.0`), and included in `is_redstone_reactive`, `update_delay`, and `update_priority` so all existing wake-up paths (`neighbor_changed`, wire, torch, lever, TNT, piston, falling) notify them automatically.
4. **Command-driven world edits:** When `/setblock` or `/fill` mutates `World`, the composition root (`zc-game`) must feed each edited position through `BehaviorEngine::neighbor_changed` and enqueue the returned `ScheduleRequest`s, identical to `viewer.rs`. Chain execution walks `facing` in `zc-game`/`zc-commands` with an explicit per-tick chain-length cap.

---

## 5. Verification Results (Sandbox VM)

**Environment:** Linux `6.12.105+ x86_64`, `Intel(R) Xeon(R) Platinum 8481C`, `2` vCPU, `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`.  
**Harness note:** Because the review package shipped `crates/zc-behavior` plus dependency guides (`docs/guides/zc-{registry,world,sim}.md`) without workspace `Cargo.toml` or `zc-registry`/`zc-world` source crates, verification ran against temporary spec-faithful workspace shims built strictly from those guides (excluded from `zacraftntion-r6-roast-fixed.zip`; `crates/zc-behavior/Cargo.toml` is untouched).

### Format & Clippy Pedantic
- `cargo fmt -p zc-behavior -- --check`: **PASS** (exit 0, 0 diffs)
- `cargo clippy -p zc-behavior --all-targets -- -D warnings -W clippy::pedantic`: **PASS** (exit 0, 0 warnings)

### Full Test Suite (`cargo test -p zc-behavior`) — **54 passed, 0 failed**
- Unit tests (`src/lib.rs`): `0 passed; 0 failed`
- `tests/behavior_tests.rs` (unchanged fluid/falling suite): `27 passed; 0 failed`
- `tests/redstone_tests.rs` (unchanged redstone suite): `11 passed; 0 failed`
- `tests/tnt_piston_tests.rs` (unchanged TNT/piston suite): `10 passed; 0 failed`
- `tests/roast_r6_regressions.rs` (new R6 roast regressions): `5 passed; 0 failed`
- Doc-tests (`src/lib.rs`): `1 passed; 0 failed`

### Release Benchmark (`cargo run --release -p zc-behavior --example bench_behavior`)

| Operation | Ops | Total | Measured Latency | Edits |
|---|---:|---:|---:|---:|
| `fluid_step (4-way spread + reset)` | 500,000 | 105.645 ms | 211.29 ns/op | 2,000,000 |
| `fluid_step (stable ocean no-op)` | 500,000 | 41.885 ms | 83.77 ns/op | 0 |
| `falling_step (1-cell fall + reset)` | 500,000 | 234.839 ms | 469.68 ns/op | 1,000,000 |
| `redstone_wire_line_settle (16-cell + lamp + reset)` | 50,000 | 582.150 ms | 11,643.00 ns/settle | 800,000 |
| `tnt_explosion (r=4 solid stone, 257 cells + reset)` | 10,000 | 260.241 ms | 26,024.09 ns/op | 2,570,000 |
| `piston_12_push (12 distinct + head + base + reset)` | 200,000 | 364.694 ms | 1,823.47 ns/op | 2,800,000 |

### Archive Delivery
- Deliverable: `zacraftntion-r6-roast-fixed.zip` containing `crates/zc-behavior/`, `docs/guides/zc-behavior.md`, and `ROAST-R6.md` (`target/` deleted; temporary shims excluded). Exact archive byte size and SHA-256 are reported in the delivery message.
