# R8 Roast Report: `zc-entities` Hostile Review

- **Reviewer:** Neon
- **Target:** `crates/zc-entities` (R8a) + `docs/guides/zc-entities.md`
- **Read-only Context:** `crates/zc-render/examples/viewer.rs`, `docs/guides/{zc-physics,zc-world,zc-commands}.md`, `docs/ARCHITECTURE.md`
- **Toolchain / Environment:** `rustc 1.100.1 (20ddd0171 2026-11-25)`, `clippy 0.1.100`, `rustfmt 1.11.0-stable`, Edition `2021` (no `let`-chains), `#![forbid(unsafe_code)]`, zero external dependencies, Linux `6.12.105+ x86_64` sandbox VM (`Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU) against labelled `zc-registry`/`zc-world`/`zc-physics` test doubles.

---

## 1. Findings Summary

| ID | Severity | Area | Summary | Status |
|---|---|---|---|---|
| **F01** | **Critical** | Physics / Fall Damage | Shallow 1-block water pools and high-speed drops through water sheets deal lethal fall damage because only pre-move `medium` was checked. | **Fixed** (+ regression test) |
| **F02** | **Critical** | Physics / DoS & Tunneling | Unbounded `+=` knockback stacking and unsanitized extreme velocities via `get_mut()` cause horizontal sweep CPU hangs and world-boundary launches. | **Fixed** (+ regression test) |
| **F03** | **Major** | Natural Spawning | `spawn_natural_impl` hangs on `count = usize::MAX` in unloaded worlds, clamps extreme radii to `i32::MAX`, and stacks mobs at identical `(x, y, z)` on `radius = 0.0`. | **Fixed** (+ regression test) |
| **F04** | **Major** | AI / Hazard Avoidance | `is_drop_ahead` off-by-one rejects safe 3.0-block drops and ignores slab heights/non-finite inputs; `Wander`/`Flee` walk straight into lava and grind against unloaded chunk walls. | **Fixed** (+ 2 regression tests) |
| **F05** | **Major** | AI / Flee & RNG Churn | `Wander`/`Flee` grind indefinitely against walls; boxed-in `Flee` ping-pongs 180°; lava/void damage re-rolls `trigger_flee` RNG every single tick. | **Fixed** (+ regression test) |
| **F06** | **Major** | AI & Physics / Jump & Swim Loops | Chasing `Zombie` jump-spams infinitely against 2+ block walls and low ceilings; swimming mobs enter shoreline-boost bobbing loops against 2+ block pool walls. | **Fixed** (+ regression test) |
| **F07** | **Major** | Determinism & Store Integrity | Non-finite `DamageSource` origins leak `NaN` into `EntityEvent` streams; dead/`NaN`-health entities via `get_mut()` persist in `snapshots()`; `fall_distance`/`yaw`/`feet` unsanitized. | **Fixed** (+ regression test) |
| **F08** | **Major** | Store Integrity / Events | Event overflow at `MAX_EVENTS_PER_TICK` (`2048`) silently drops `Died` events with zero observability for drops/XP consumers. | **Fixed** (+ regression test) |
| **F09** | **Minor** | Consumer Contract (`@e` & Melee) | Missing canonical `EntityKind::key`/`from_key`, `EntitySnapshot::aabb`, and zero-allocation `EntityStore::nearest_snapshot` (distance + type filter + ascending-ID tie-break). | **Fixed** (+ regression test) |
| **F10** | **Minor** | Docs & Guide Drift | Duplicate doc comment on `Entity::hurt_flash_ticks` (`src/types.rs:158-159`) and guide drift in `docs/guides/zc-entities.md`. | **Fixed** |
| **F11** | **Minor** | API Surface | `EntityStore::get_mut()` exposes `pub id: EntityId` mutably, allowing callers to violate the sorted-ID binary-search invariant. | **Deferred** (breaking API change; documented) |
| **F12** | **Minor** | Consumer Contract (Drops/XP) | `DamageSource::Attack` / `EntityEvent::Died` lack killer/player attribution (`last_player_attacker`), and `EntityKind::ItemDrop` lacks item-stack/pickup/despawn payload. | **Deferred** (R8b breaking enum/payload scope) |
| **F13** | **Minor** | Consumer Contract (`@e[name=...]`) | `Entity`/`EntitySnapshot` have no custom nametag field, and `snapshots()` is O(N) linear scan (no spatial index). | **Deferred** (preserves `Copy` & `<= 56` B layout; N <= 1024) |
| **F14** | **Minor** | R8b Scope / Complexity | No entity-vs-entity soft separation, no A* pathfinding or LOS occlusion; fatal `damage()` uses `Vec::remove` (O(N) per call, O(N²) if killing all N sequentially outside `tick()`). | **Deferred** (documented R8a non-goals; `tick()` prunes in O(N)) |
| **F15** | **Info** | Read-Only Viewer Context | `viewer.rs` hardcodes `snap.feet.y + 0.9` in `attack_entity()`, duplicates `EntityKind` dimensions in `entity_boxes()`, and `/summon` omits `is_aabb_free`. | **Deferred** (read-only context per brief) |

---

## 2. Detailed Findings & Fixes

### Critical

#### F01 — Shallow Water & High-Speed Water Landing Fall-Damage Bypass
- **Where:** `src/physics.rs:185-198`, `src/store.rs:441`.
- **Issue:** `step_entity_physics` only checked pre-move `medium.is_in_fluid()`. A mob falling from 12+ blocks into a 1-block-deep water pool (or into a 2-block pool near `TERMINAL_VELOCITY = 54.0` b/s = `2.7` blocks/tick) begins the tick in `Medium::Air` and lands on the submerged floor in the same tick (`moved.on_ground == true`), incurring full lethal fall damage. Falling through a 1-block suspended water sheet in a single tick similarly failed to reset `fall_distance`.
- **Fix:** Check fluid overlap pre-move, post-move (`query_aabb_medium(world, registry, moved.aabb)`), and across any downward vertical sweep (`min.y = moved.aabb.min.y`, `max.y = old_aabb.max.y`). Any fluid contact resets `entity.fall_distance = 0.0` and suppresses fall damage.
- **Regression test:** `regression_f01_shallow_1_block_and_suspended_water_prevent_fall_damage`.

#### F02 — Unbounded Knockback Velocity Stacking & Extreme-Velocity Horizontal Sweep DoS
- **Where:** `src/store.rs:577-580`, `src/physics.rs:144-166`.
- **Issue:** `apply_damage_to_entity` added `+= kx * KNOCKBACK_HORIZONTAL` (`6.0`) with no cap, and `step_entity_physics` only replaced non-finite velocities with `0.0` without clamping finite extremes. Rapid multi-hits in a single tick (or extreme velocity set via `get_mut()`) produced huge horizontal displacements; because `zc_physics::move_and_collide` sweeps every integer X/Z cell along `delta`, extreme horizontal velocities could hang the tick loop for millions of cell checks and launch mobs across chunk borders.
- **Fix:** Clamp velocity components to `[-TERMINAL_VELOCITY, TERMINAL_VELOCITY]` (`±54.0` blocks/s, max `2.7` blocks/tick per axis) in both `apply_damage_to_entity` and `step_entity_physics`.
- **Regression test:** `regression_f02_knockback_stacking_and_extreme_velocity_clamped_no_tunneling`.

### Major

#### F03 — Natural Spawning Hang on Huge `count`, Extreme `radius` Overflow, and Mob Stacking
- **Where:** `src/store.rs:326-365`.
- **Issue:** (1) `max_attempts = count.saturating_mul(8)` was not bounded by remaining capacity (`capacity_limit - len()`), so `count = usize::MAX` on an unloaded world spun effectively forever. (2) Extreme finite radii (`1e300`, `f64::MAX`) overflowed `cand_x`/`cand_z` past `i32` bounds, silently clamping in `Vec3::block_pos()`. (3) No overlap check against existing entities allowed `radius = 0.0` or dense spawns to stack multiple mobs on identical coordinates.
- **Fix:** Bound `effective_count = count.min(remaining_cap)` while preserving `cap_reached` semantics; reject non-finite or out-of-`i32`-bounds candidates; reject candidates whose AABB intersects any living entity in `self.entities`.
- **Regression test:** `regression_f03_natural_spawn_huge_count_extreme_radius_and_anti_stacking`.

#### F04 — Drop-Avoidance Off-by-One + Lava & Unloaded-Chunk Blindness
- **Where:** `src/ai.rs:68-112`, `src/ai.rs:266-351`.
- **Issue:** (1) Standing on floor `y = 20` places `feet.y = 21.0` (`feet_block.y = 21`), so probing `depth = 1..=3` only checked `y = 20, 19, 18` (up to 2-block drops) and falsely rejected safe 3.0-block drops (`y = 17`, top `18.0`), while ignoring slab top heights and non-finite/negative-width inputs. (2) `Wander`/`Flee` only checked `block_collision_aabb`, walking straight into 1-block lava basins (`has_collision == false`) and grinding against unloaded chunk borders (treated as solid unit cubes by `zc-physics`).
- **Fix:** Guard non-finite/`width < 0.0` in `is_drop_ahead` and probe `depth = 1..=DROP_AVOID_DEPTH + 1` checking actual `feet.y - aabb.max.y <= 3.0 + 1e-6`. Add internal `is_hazard_ahead` checking drops, unloaded chunks, and lava (when not already in lava) for `Wander` and `Flee`.
- **Regression tests:** `regression_f04a_drop_avoidance_exact_3_block_threshold`, `regression_f04b_lava_and_unloaded_chunk_avoidance`.

#### F05 — Wall Face-Grinding, Boxed-In Flee 180° Ping-Pong, and Lava/Void Flee RNG Churn
- **Where:** `src/ai.rs:266-351`, `src/store.rs:584-586`.
- **Issue:** (1) `step_wander` and `step_flee` ignored `entity.blocked_horizontally`, grinding into walls for 40–100 ticks. (2) `step_flee` unconditionally reversed `+PI` on hazards, ping-ponging 180° on narrow bridges/corners. (3) `apply_damage_to_entity` invoked `trigger_flee(entity, None, rng)` on every lava and void tick, burning RNG and spinning passive mobs 20 times/second in lava.
- **Fix:** Halt `Wander` to `Idle` on `blocked_horizontally`; have `Flee` probe deterministic escape headings (`+PI`, `+PI/2`, `-PI/2`) and halt to `Idle` if boxed in; skip `trigger_flee` on `DamageSource::Void` and keep an existing `AiState::Flee` heading during continuous `DamageSource::Lava` ticks.
- **Regression test:** `regression_f05_flee_avoids_walls_boxed_corner_and_lava_does_not_churn_rng`.

#### F06 — Zombie Jump Spam Against Tall Walls/Ceilings & Swim Ledge Bobbing Loop
- **Where:** `src/ai.rs:192`, `src/physics.rs:92-101`.
- **Issue:** (1) `wants_jump = entity.on_ground && entity.blocked_horizontally` jumped continuously against 2+ block walls and under low 2-block ceilings. (2) Shoreline exit boost (`vy = vy.max(JUMP_VELOCITY * 0.75)`) fired even with zero steering or against 2+ block pool walls, creating an infinite water-exit/fall-back bobbing loop.
- **Fix:** Gate Zombie jumps on `can_jump_climb_ahead` (verifying headroom and clear 1-block landing space via `is_aabb_free`) and gate shoreline boost on active horizontal steering plus clear 1-block bank landing space. Also regression-tested `zc-physics` step-assist ceiling clearance on `Zombie`.
- **Regression test:** `regression_f06_zombie_no_jump_spam_swim_no_ledge_loop_and_no_ceiling_step_assist`.

#### F07 — Non-Finite `DamageSource` Origins & Mutated Dead/`NaN` Entity Cleanup
- **Where:** `src/types.rs`, `src/store.rs:178-226,410-483`, `src/physics.rs:144-152`, `src/ai.rs:59-63,117-125`.
- **Issue:** Non-finite knockback origins leaked `NaN` into `EntityEvent::Damaged`/`Died`; entities mutated to `health <= 0.0` or `NaN` via `get_mut()` were never pruned by `tick()` and persisted in `snapshots()`; `fall_distance`, `yaw`, `feet`, and `zombie_feet` in `is_player_in_zombie_range` lacked finite guards.
- **Fix:** Added `DamageSource::sanitized()` in `damage()`, filtered `player_pos` at `tick()` entry, pruned `!health.is_finite() || health <= 0.0` at `tick_single_entity` entry, guarded non-finite `feet`/`zombie_feet`/`wrap_yaw`, and sanitized `fall_distance`/`yaw` in `step_entity_physics`.
- **Regression test:** `regression_f07_non_finite_damage_origin_and_mutated_dead_nan_entity_cleanup`.

#### F08 — Event Overflow Observability (`dropped_events_last_tick`)
- **Where:** `src/store.rs:230-274,550-554`.
- **Issue:** Events exceeding `MAX_EVENTS_PER_TICK` (`2048`) were silently dropped with no counter, leaving drops/XP consumers blind to dropped `Died` events.
- **Fix:** Track dropped pending/tick events and expose `EntityStore::dropped_events_last_tick(&self) -> usize` while preserving strict FIFO truncation at `2048`.
- **Regression test:** `regression_f08_event_overflow_tracks_dropped_count_and_preserves_fifo_order`.

### Minor (Fixed)

#### F09 — Additive `@e` Selector & Hitbox Helpers
- **Fix:** Added zero-allocation `EntityKind::key`, `EntityKind::from_key`, `EntitySnapshot::aabb`, and `EntityStore::nearest_snapshot(origin, max_distance, kind_filter)` with deterministic ascending-`EntityId` tie-breaking.
- **Regression test:** `regression_f09_selector_keys_snapshot_aabb_and_nearest_snapshot`.

#### F10 — Doc Comment & Guide Drift Cleanup
- **Fix:** Removed duplicate doc comment on `Entity::hurt_flash_ticks` (`src/types.rs`) and synchronized `docs/guides/zc-entities.md` with all fixed invariants, new helpers, 29 tests, updated benchmark, and R8b consumer contracts.

---

## 3. Pinned Numbers & Invariants Verification

All pinned constants and layout bounds remain intact:
- `ZOMBIE_CHASE_RANGE = 16.0`, `ZOMBIE_HEIGHT_BAND = 4.0`, `ZOMBIE_CHASE_SPEED = 2.8`
- `ZOMBIE_ATTACK_RANGE = 1.6`, `ZOMBIE_ATTACK_DAMAGE = 3.0`, `ZOMBIE_ATTACK_COOLDOWN_TICKS = 20`
- `FALL_SAFE_BLOCKS = 3.0`, `FALL_SPEED_THRESHOLD = 12.0`, `compute_fall_damage = floor(blocks - 3)`
- `Pig` walk `2.2`, `Zombie`/`Villager` walk `2.0`, `FLEE_SPEED_MULTIPLIER = 1.6`, `FLEE_DURATION_TICKS = 40`
- `MAX_ENTITIES = 1024`, `MAX_EVENTS_PER_TICK = 2048`
- `size_of::<EntityId>() == 8`, `size_of::<EntityKind>() == 1`, `size_of::<EntitySnapshot>() <= 56`, `size_of::<Entity>() <= 160`
- Per-tick allocations in `EntityStore::tick`: **0** (when reusing `events` buffer); `snapshots()` and `nearest_snapshot()`: **0**; no quadratic scans in `tick()`.

---

## 4. Consumer Contract Gaps (R8b & Selectors)

1. **Drops & XP (`R8b` / `zc-sim`):**
   - `DamageSource::Attack` and `EntityEvent::Died` do not yet encode killer/player attribution (`killed_by_player` / `last_player_attacker` window for knockback-off-cliff kills).
   - `EntityKind::ItemDrop` is a unit variant with no item-stack, pickup delay, merge radius, or despawn lifecycle yet.
   - Mass-kill consumers must check `store.dropped_events_last_tick()` if > `2048` events can occur in one tick.
2. **`@e` Selector Resolution (`zc-commands`):**
   - `type=` filtering is now directly supported by `EntityKind::key()` / `EntityKind::from_key()`.
   - `distance=`, `sort=nearest|furthest|arbitrary`, and `limit=` are supported cleanly via `EntityStore::snapshots()` and `EntityStore::nearest_snapshot()`.
   - `name=` (`SelectorArg::Name`) remains deferred until R8b decides how to attach optional custom nametags without breaking `Copy` / `<= 56` B `EntitySnapshot`.
3. **Read-Only `viewer.rs` Notes (not edited):**
   - `viewer.rs:634` hardcodes `snap.feet.y + 0.9` for melee aim (aims at the top of a `0.9`-tall Pig); adopt `snap.aabb()`.
   - `viewer.rs:663-668` duplicates `EntityKind` dimensions; adopt `snap.kind.width()` / `snap.kind.height()`.
   - `viewer.rs:743-755` hand-matches `/summon` strings and skips `is_aabb_free`; adopt `EntityKind::from_key()` and check `is_aabb_free` before summoning.

---

## 5. Exact Verification Results

All checks run inside the temporary workspace harness (`crates/zc-entities` symlinked against labelled `zc-registry`/`zc-world`/`zc-physics` test doubles, `rustc 1.100.1`, Edition `2021`, `#![forbid(unsafe_code)]`, zero external deps):

1. **Formatting:**
   - `cargo fmt -p zc-entities -- --check` → **PASS** (exit code `0`, 0 diffs)
2. **Linting (Clippy Pedantic):**
   - `cargo clippy -p zc-entities --all-targets -- -D warnings -W clippy::pedantic` → **PASS** (exit code `0`, 0 warnings, 0 errors)
3. **Full Test Suite:**
   - `cargo test -p zc-entities` → **PASS** (**29 passed, 0 failed, 0 ignored**)
     - Unit tests (`src/lib.rs` / `src/store.rs`): **1 passed** (`0.00s`)
     - Integration tests (`tests/entities_tests.rs`): **27 passed** (`0.24s`, 17 original + 10 regression tests)
     - Doc-tests (`src/lib.rs`): **1 passed** (`0.09s`)
4. **Release Benchmark (`examples/bench_entities.rs`, sandbox VM `Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, Linux `6.12.105+ x86_64`):**
   - `cargo run --release -p zc-entities --example bench_entities`
   - Workload: 100 mixed mobs (`40` Pig, `35` Zombie, `25` Villager), 50 warmup ticks + `2,000` measured ticks
   - `living_at_end`: `100`
   - `total_time_ms`: **`194.175 ms`**
   - `us_per_tick`: **`97.09 µs/tick`**
   - `ns_per_entity_tick`: **`970.88 ns/entity-tick`**
   - `total_events`: `3,275`
   - `final_hash`: `0xfcd484f1f2b9cb8d`
