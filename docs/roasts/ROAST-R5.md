# R5 Adversarial Roast & Fix Report (`zc-physics` + `zc-sim`)

- **Reviewer / Fixer:** Neon
- **Scope:** Paired adversarial audit and lock-in fix pass on `crates/zc-physics` and `crates/zc-sim` (compiled and tested against each other for real, with labelled `zc-registry` and `zc-world` test doubles derived strictly from their guides and `viewer.rs` as read-only composition-root context).
- **Verdict:** **PASS (Locked for post-R5 behavior work).** All **0 Critical**, **8 Major**, and **3 cheap/safe Minor** findings have been fixed with dedicated regression tests. **4 Minor** findings are deferred with written rationale. **Zero breaking API changes.** Pinned movement constants and the semi-implicit Euler jump integration method are untouched.

---

## Summary by Severity

| Severity | Found | Fixed | Deferred | Breaking API Changes |
| --- | ---: | ---: | ---: | ---: |
| **Critical** | 0 | 0 | 0 | 0 |
| **Major** | 8 | 8 | 0 | 0 |
| **Minor** | 7 | 3 | 4 | 0 |
| **Total** | **15** | **11** | **4** | **0** |

---

## Findings Fixed

### Major Findings (8 / 8 Fixed)

#### F1 (Major) — Phantom `on_ground = true` when walking off a ledge
- **Location:** `crates/zc-physics/src/collision.rs:396` (`move_and_collide`)
- **Evidence & Failing Scenario:** `move_and_collide` runs the Y sweep first (`landed_y`) and then sweeps X and Z. Previously, `on_ground` was computed as `landed_y || probe_ground(world, registry, normal_aabb)`. When a player stood on a ledge (`dy < 0` or resting) and walked horizontally completely off the supporting block in the same tick, `landed_y` stayed `true` from the pre-horizontal position even though `normal_aabb` was now suspended over air. In `zc-sim`, this caused 1 phantom grounded tick after leaving a ledge and silently extended the effective coyote window to `COYOTE_TICKS + 1` (4 ticks instead of the pinned 3).
- **Fix:** Whenever horizontal displacement occurred (`normal_x != 0.0 || normal_z != 0.0`), `on_ground` is now determined by re-probing `normal_aabb` at its post-horizontal position instead of inheriting the stale pre-horizontal `landed_y`.
- **Regression Tests:**
  - `zc-physics/tests/physics_tests.rs`: `regression_walk_off_ledge_clears_on_ground`
  - `zc-sim/tests/sim_tests.rs`: `regression_coyote_exact_window_without_phantom_grounded_tick`

#### F2 (Major) — Unbounded loop / DoS hang on extreme `+Y`/`-Y` sweeps and vertical raycasts above `MAX_Y`
- **Location:** `crates/zc-physics/src/collision.rs:219-291` (`sweep_axis`), `crates/zc-physics/src/raycast.rs:206-244` (`raycast`)
- **Evidence & Failing Scenario:** Voxel cells above `MAX_Y` (191) are uniform open sky, yet both `sweep_axis` on `Axis::Y` and pure-vertical downward `raycast` stepped one integer Y layer at a time. A finite extreme upward/downward displacement (e.g., `dy = 1e9` or falling from `y = 1e9`) or a downward raycast from `y = 1e9` iterated up to `~2.14e9` times, hanging the simulation thread.
- **Fix:**
  - In `sweep_axis` (`Axis::Y`), upward sweeps cap the checked Y layer at `start_a.max(MAX_Y + 1)` (after validating the starting chunk is loaded), and downward sweeps starting above `MAX_Y + 1` check the chunk at `MAX_Y + 1` and fast-forward directly to `MAX_Y`.
  - In `raycast`, pure-vertical downward rays (`dir.x == 0.0 && dir.z == 0.0 && dir.y < 0.0`) starting above `MAX_Y + 1` fast-forward directly to `MAX_Y` (checking chunk load state once) instead of stepping through empty sky.
- **Regression Test:** `zc-physics/tests/physics_tests.rs`: `regression_extreme_y_above_max_y_does_not_hang`

#### F3 (Major) — Inverted `Aabb` (`min > max`) bypassed collision and reported free
- **Location:** `crates/zc-physics/src/collision.rs:333,424,461`, `crates/zc-physics/src/medium.rs:87`
- **Evidence & Failing Scenario:** Because `Aabb`'s `min` and `max` fields are `pub`, callers can construct an inverted `Aabb` (`min.x > max.x`, etc.). In `sweep_axis`, the empty integer range `min_b..=max_b` skipped all voxel checks, allowing an inverted `Aabb` to teleport straight through solid walls, while `is_aabb_free` returned `true` and `query_aabb_medium` returned `Medium::Air`.
- **Fix:** Added an internal `is_valid_aabb(aabb)` check (`aabb.is_finite() && aabb.min <= aabb.max` component-wise) across `move_and_collide`, `is_aabb_free`, `would_block_overlap_aabb`, and `query_aabb_medium`: invalid AABBs produce zero displacement in `move_and_collide`, `false` in `is_aabb_free` and `would_block_overlap_aabb`, and `Medium::Air` in `query_aabb_medium`.
- **Regression Test:** `zc-physics/tests/physics_tests.rs`: `regression_inverted_aabb_rejected_safely`

#### F4 (Major) — Off-by-one in `jump_buffer_ticks` (only 2 buffered ticks instead of 3)
- **Location:** `crates/zc-sim/src/movement.rs:266` (`step_walk`)
- **Evidence & Failing Scenario:** When `jump_edge` fired midair, `jump_buffer_ticks` was set to `JUMP_BUFFER_TICKS` (3) and then unconditionally decremented at the bottom of the exact same tick to `2`. As a result, a jump pressed 3 ticks before landing expired on tick 2 and never fired, contradicting the pinned `JUMP_BUFFER_TICKS = 3` contract and behaving asymmetrically with `coyote_ticks`.
- **Fix:** Guarded the end-of-tick decrement with `if !jump_edge`, so a midair press grants the full 3-tick landing buffer (`t+1`, `t+2`, `t+3`).
- **Regression Test:** `zc-sim/tests/sim_tests.rs`: `regression_jump_buffer_full_three_tick_window`

#### F5 (Major) — Non-finite `PlayerState` caused debug panic in `Aabb::new` and permanently poisoned velocity
- **Location:** `crates/zc-sim/src/movement.rs:86`, `crates/zc-sim/src/interaction.rs:25,47`
- **Evidence & Failing Scenario:** `PlayerState` fields (`feet`, `velocity`) are public. A non-finite `feet` value caused `player.aabb()` to hit `debug_assert!` in `Aabb::new` (violating the "no panics on runtime inputs" guarantee). A non-finite `velocity` component permanently poisoned `approach_xz`, `approach_scalar`, and fluid speed clamping (e.g., `INF * 0.0 -> NaN`), locking the player in `NaN` forever.
- **Fix:** Sanitized non-finite `player.velocity` components to `0.0` at the start of movement stepping, and guarded `!player.feet.is_finite()` in both `step_movement` and `process_interaction` before constructing `player.aabb()`, returning safe no-op results without panicking.
- **Regression Test:** `zc-sim/tests/sim_tests.rs`: `regression_non_finite_player_state_no_panic_and_velocity_recovers`

#### F6 (Major) — Placing identical fluid into an occupied fluid cell emitted a phantom no-op `BlockEdit`
- **Location:** `crates/zc-sim/src/interaction.rs:66-86` (`try_place`)
- **Evidence & Failing Scenario:** `try_place` allowed placing into any replaceable block (`AIR`, `WATER`, `LAVA`). If the selected hotbar block was `WATER` and the target cell already contained `WATER`, `world.set_block` was a no-op, yet `zc-sim` still emitted `BlockEdit { pos, old_state: WATER, new_state: WATER }`, consumed the placement cooldown, and forced downstream relight/remesh work in `viewer.rs`.
- **Fix:** Checked `existing == place_id` before writing and returned `ActionRefusal::TargetOccupied` without emitting a `BlockEdit` or consuming cooldown.
- **Regression Test:** `zc-sim/tests/sim_tests.rs`: `regression_place_identical_fluid_refused_without_noop_edit`

#### F7 (Major) — `TickAccumulator::advance(f64::MAX)` permanently bricked the accumulator
- **Location:** `crates/zc-sim/src/accumulator.rs:47-56` (`advance`)
- **Evidence & Failing Scenario:** Passing `f64::MAX` (or any huge finite `frame_dt` where `accumulated / TICK_DT` overflows to `+inf`) caused `(self.accumulated / TICK_DT).floor()` to evaluate to `+inf`, failing the finite/cap branch or saturating without clearing `self.accumulated`. Subsequent normal frames then added to an already-overflowed accumulator and returned `0` ticks permanently.
- **Fix:** Computed `raw_ticks = (self.accumulated / TICK_DT).floor()`, and whenever `!self.accumulated.is_finite() || !raw_ticks.is_finite() || raw_ticks > cap_f64`, capped the returned tick count to `self.max_ticks_per_frame` and reset `self.accumulated = 0.0`.
- **Regression Test:** `zc-sim/tests/sim_tests.rs`: `regression_accumulator_f64_max_does_not_brick`

#### F8 (Major) — `ScheduledUpdate::cmp` violated Rust's `Ord`/`Eq` consistency invariant
- **Location:** `crates/zc-sim/src/schedule.rs:46-53` (`Ord for ScheduledUpdate`)
- **Evidence & Failing Scenario:** `ScheduledUpdate` derives `PartialEq` and `Eq` over all 4 fields `(due_tick, priority, sequence, pos)`, but its manual `Ord` implementation compared only `(due_tick, priority, sequence)` and omitted `pos`. Two `ScheduledUpdate` values with identical `(due_tick, priority, sequence)` and different `pos` compared `Ordering::Equal` under `Ord` while `a != b` under `Eq`, violating Rust's `Ord` contract (`a.cmp(&b) == Equal` iff `a == b`).
- **Fix:** Appended `.then_with(|| self.pos.cmp(&other.pos))` to `ScheduledUpdate::cmp`.
- **Regression Test:** `zc-sim/tests/sim_tests.rs`: `regression_scheduled_update_ord_eq_consistency_and_exact_interpolation_endpoints`

---

### Minor Findings Fixed (3 / 7 Fixed)

#### F9 (Minor) — DDA raycast loop could drop exact-`max_distance` diagonal hits from 1-ULP drift
- **Location:** `crates/zc-physics/src/raycast.rs:206`
- **Evidence & Failing Scenario:** Incremental `t_max += t_delta` accumulation along a diagonal ray can drift by 1 ULP past `max_distance` right at the boundary cell, causing `while t_current <= max_distance` to exit one step early before `ray_aabb_intersect` validates exact `t <= max_distance`.
- **Fix:** Extended the outer DDA loop guard to `t_current <= max_distance + 1.0e-12` while keeping exact `t <= max_distance` validation inside `ray_aabb_intersect`.
- **Regression Test:** `zc-physics/tests/physics_tests.rs`: `regression_raycast_exact_max_distance_diagonal`

#### F10 (Minor) — `Sim::interpolated_feet(1.0)` could drift by 1 ULP from `player.feet` at large coordinates
- **Location:** `crates/zc-sim/src/lib.rs:276-283`
- **Evidence & Failing Scenario:** Computing `prev + (curr - prev) * alpha` at `alpha = 1.0` can differ from `curr` by 1 ULP when `prev` and `curr` are large coordinates (e.g., `1e7 + 0.1`).
- **Fix:** Added exact endpoint fast-paths (`if a <= 0.0 { return self.prev_feet; }` and `if a >= 1.0 { return self.player.feet; }`) after clamping `alpha` to `[0.0, 1.0]`.
- **Regression Test:** `zc-sim/tests/sim_tests.rs`: `regression_scheduled_update_ord_eq_consistency_and_exact_interpolation_endpoints`

#### F11 (Minor) — Guide-vs-code drift & doc clarifications
- **Location:** `docs/guides/zc-physics.md`, `docs/guides/zc-sim.md`, `crates/zc-sim/src/input.rs:45`, `crates/zc-sim/src/accumulator.rs:39`, `crates/zc-sim/src/lib.rs:138-140`
- **Evidence:**
  - `InputFrame::toggle_fly` is a caller-cleared per-tick pulse (consecutive `true` ticks toggle Walk -> Fly -> Walk, verified by `sim_tests.rs` and `viewer.rs`), which needed explicit documentation so callers do not assume internal edge latching.
  - `TickAccumulator::advance` drops backlog (`accumulated = 0.0`) when whole ticks exceed `max_ticks_per_frame` or overflow; doc comments and guide now state this explicitly.
  - `TickReport::medium` and `TickReport::eye_medium` reflect the step-3 medium query (pre-interaction); documented explicitly.
  - Both guides updated with all R5-roast behavioral guarantees, updated test counts, and post-fix sandbox benchmark tables.

---

## Deferred Minor Findings (4)

| ID | Location | Finding | Reason for Deferral |
| --- | --- | --- | --- |
| **D1** | `crates/zc-physics/src/shapes.rs` | `BlockShape::NonFull` (e.g. `zc:lantern`) returns `None` from `collision_shape`. | Requires adding sub-voxel bounding-box metadata to `zc-registry::BlockDef`, which is outside R5 scope and already documented as a planned post-R5 extension. |
| **D2** | `crates/zc-sim/src/input.rs` | `f64::sin`/`f64::cos` in orientation helpers rely on platform `libm`, which can vary by 1 ULP across OSes. | Replacing stdlib trig changes exact trajectories; cross-platform deterministic trig belongs in `zc-replay` lock-in when cross-OS replay verification is introduced. |
| **D3** | `crates/zc-sim/src/interaction.rs` | Raycasting with origin inside a non-colliding targetable block (e.g. `TORCH`) hits that block at `t = 0.0` with `dominant_opposing_face(dir)`. | Preserves the pinned `zc-physics` raycast contract; deciding whether player eyes inside a torch should bypass it is a gameplay/UX refinement rather than a contract bug. |
| **D4** | `crates/zc-physics/src/shapes.rs` | `block_collision_aabb` performs two chunk-map lookups (`contains_chunk` + `get_block`). | Eliminating the second lookup requires adding a `try_get_block` API to `zc-world`, which is outside R5 scope. Current cost is ~307 ns/op in sandbox benchmarks. |

---

## Breaking Changes

**None.** Every public struct, enum, variant, field, constant, function signature, and return type in `zc-physics` and `zc-sim` is preserved verbatim.

---

## Verification Results

### Toolchain & Sandbox Machine Context
- **Rustc:** `rustc 1.100.1 (20ddd0171 2026-11-25)`
- **Cargo:** `cargo 1.100.1 (3acc79c0c 2026-11-05)`
- **Clippy:** `clippy 0.1.100 (20ddd01716 2026-11-25)`
- **Rustfmt:** `rustfmt 1.11.0-stable (20ddd01716 2026-11-25)`
- **Sandbox VM:** `Intel(R) Xeon(R) Platinum 8481C`, `2` vCPU, `x86_64`, `Linux 6.12.105+` *(sandbox environment only; not owner hardware; no GPU/FPS claims).*
- **Constraints Checked:** Rust edition 2021 syntax only (no let-chains), `#![forbid(unsafe_code)]`, zero external dependencies (only internal workspace crates `zc-registry`, `zc-world`, and `zc-physics`).

### Formatting, Linting & Test Suite
- `cargo fmt -p zc-physics -p zc-sim -- --check` -> **PASS** (exit 0, 0 diffs)
- `cargo clippy -p zc-physics -p zc-sim --all-targets -- -D warnings` (with `clippy::pedantic = "warn"`) -> **PASS** (0 warnings, 0 errors)
- `cargo test -p zc-physics -p zc-sim` -> **PASS — 51 passed, 0 failed, 0 ignored**:
  - `zc-physics`: `0` unit + `24` integration (`20` original + `4` new regression tests) + `1` doc-test = **25 passed**
  - `zc-sim`: `0` unit + `25` integration (`19` original + `6` new regression tests) + `1` doc-test = **26 passed**

### Release Benchmarks (Sandbox VM, Labelled 5x5-Chunk Test-Double World)

#### `zc-physics` (`500,000` iterations per benchmark)
| Benchmark | Total Time | Time / Op |
| --- | ---: | ---: |
| `move_and_collide (flat walk)` | `153.653 ms` | `307.31 ns/op` |
| `move_and_collide (slab step-up)` | `180.805 ms` | `361.61 ns/op` |
| `move_and_collide (wall slide)` | `291.566 ms` | `583.13 ns/op` |
| `raycast (5-block hit)` | `40.714 ms` | `81.43 ns/op` |
| `raycast (5-block air miss)` | `56.116 ms` | `112.23 ns/op` |
| `query_aabb_medium (water)` | `24.437 ms` | `48.87 ns/op` |
| `is_aabb_free (player)` | `24.822 ms` | `49.64 ns/op` |

#### `zc-sim`
| Benchmark | Iterations | Total Time | Time / Op |
| --- | ---: | ---: | ---: |
| `sim.step (flat walk)` | `100,000` | `33.311 ms` | `333.11 ns/op` |
| `sim.step (walk + raycast break/place)` | `100,000` | `28.973 ms` | `289.73 ns/op` |
| `sim.step (swim in water)` | `100,000` | `38.929 ms` | `389.29 ns/op` |
| `sample_random_ticks (25 chunks x 3)` | `10,000` | `124.890 ms` | `12489.04 ns/op` |
| `scheduled_queue (64 push + drain)` | `50,000` | `115.901 ms` | `2318.02 ns/op` |

---

## Deliverable Package

`zacraftntion-r5-roast-fixed.zip` contains:
- `crates/zc-physics/` (source, tests, benchmarks, `Cargo.toml`; no `target/`)
- `crates/zc-sim/` (source, tests, benchmarks, `Cargo.toml`; no `target/`)
- `docs/guides/zc-physics.md` (updated)
- `docs/guides/zc-sim.md` (updated)
- `ROAST-R5.md` (this report)

*(Test doubles, temporary root `Cargo.toml`/`Cargo.lock`, and `target/` are excluded. Exact zip byte size and SHA-256 are reported in the accompanying handoff message.)*
