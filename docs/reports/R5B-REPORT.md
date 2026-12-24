# R5b Stage Report: `zc-sim` (Fixed-Tick Player Simulation)

**Author:** Neon  
**Stage:** R5b (`zc-sim` only — guides-only handoff using labelled test doubles)  
**Toolchain:** `rustc 1.100.1`, `cargo 1.100.1`, `rustfmt 1.11.0-stable`, `clippy 0.1.100`, Rust edition `2021`  
**External dependencies:** `0` (`std` only)  
**Unsafe code:** Forbidden (`#![forbid(unsafe_code)]`)

---

## 1. Design Summary

`zc-sim` implements a fixed 20 TPS (`TICK_DT = 0.05` s) deterministic player simulation crate that borrows `&mut World` and `&Registry` per tick and never owns world storage, lighting, meshing, rendering, or OS input types. Full design rationale is documented in `docs/SIM-DESIGN-R5B.md` and the complete API contract + viewer wiring guide in `docs/guides/zc-sim.md`.

Key decisions:
- **Ownership:** Viewer / composition root owns `World`, `Registry`, `Sim`, and `TickAccumulator`. `Sim` reports committed `BlockEdit`s in `TickReport::edits`; the composition root triggers `zc-lighting` and consumes `World::consume_dirty()` for `zc-meshing`/`zc-render`.
- **Movement:** References `zc_physics::constants::*` and `integrate_vertical_step` exclusively (zero parallel physics constants). Jump apex matches `zc-physics`'s pinned `1.26` blocks in 6 ticks (`[1.25, 1.5)`). Coyote time and jump buffer are each `3` ticks (150 ms). Water ledge-exit assist boosts `vy` to `JUMP_VELOCITY * 0.75` when head is above water, jump is held, and the player is pressing against a shoreline wall.
- **Creative interaction:** 5.0-block raycast from eye position, instant break (`is_targetable && is_breakable`, refusing bedrock/air/fluids), placement into air/fluid cells checking world bounds, loaded chunks, and `!would_block_overlap_aabb`. Repeat cooldown is `5` ticks with immediate press-edge firing and explicit `ActionOutcome` / `ActionRefusal` reporting.
- **Behavior skeletons:** Bounded min-heap `ScheduledQueue` (`MAX_SCHEDULED_UPDATES = 65_536`, `(due_tick, priority, sequence)` order) and zero-dependency `SimRng` (`Xoshiro256StarStar` seeded via `SplitMix64`) with deterministic random-tick block sampling.

---

## 2. Tick-Order Diagram

```text
Sim::step(&mut self, world: &mut World, registry: &Registry, input: &InputFrame)
  │
  ├─ 1. Snapshot prev_feet = player.feet (for render interpolation)
  ├─ 2. Apply yaw / clamped pitch (±89.9°), hotbar_select, toggle_fly edge
  ├─ 3. Query mediums: query_aabb_medium (body) + query_point_medium (eye)
  ├─ 4. Update coyote_ticks (3) & jump_buffer_ticks (3) [Walk+dry only]
  ├─ 5. Integrate velocity & compute delta:
  │       ├── Fly:        no gravity, 2.5x horizontal / 1.75x vertical
  │       ├── Walk/Fluid: fluid_constants drag + scaled gravity + swim thrust + ledge exit
  │       └── Walk/Dry:   sprint rule, ground/air accel+friction, jump, integrate_vertical_step
  ├─ 6. Swept collision via zc_physics::move_and_collide; zero blocked axes
  ├─ 7. Creative break / place (reach 5.0, cooldown 5 ticks, break before place)
  │       └── commit via World::set_block -> record BlockEdit + ActionOutcome
  └─ 8. Update edge trackers & advance tick counter -> return TickReport

[Composition root / future zc-behavior after Sim::step]
  ├─ Feed report.edits -> zc-lighting
  ├─ Drain sim.take_due_updates(&mut buf) & sim.sample_random_ticks(...)
  ├─ Consume world.consume_dirty() -> zc-meshing / zc-render
  └─ Render camera at sim.interpolated_eye(acc.alpha())
```

---

## 3. Verification Results

All commands executed cleanly on `work/` (sandbox workspace with labelled test doubles):

| Command | Result |
|---|---|
| `cargo fmt --check` | **PASS** (exit 0, no diffs) |
| `cargo clippy --all-targets -- -D warnings -W clippy::pedantic` | **PASS** (exit 0, 0 warnings) |
| `cargo test` | **PASS** — `19` integration tests + `1` doc-test = **`20` passed, `0` failed, `0` ignored** |
| `cargo build --release` | **PASS** (exit 0) |

---

## 4. Test Suite (`crates/zc-sim/tests/sim_tests.rs` + doc-test)

1. `spawn_fall_land_and_rest_stable` — pins gravity fall, exact landing at `y = 1.0`, and 60 bit-exact resting ticks.
2. `walk_acceleration_to_walk_speed_and_friction_stop` — pins convergence to `WALK_SPEED` (`4.317`) and exact friction stop (`0.0`).
3. `sprint_faster_than_walk_and_sneak_slower` — pins `SPRINT_SPEED > WALK_SPEED > SNEAK_SPEED`, and verifies sprint is blocked while sneaking or moving backward.
4. `jump_apex_in_pinned_range_and_lands_back` — pins exact 20 TPS apex (`1.26` blocks, inside `[1.25, 1.5)`) and exact return to `y = 1.0`.
5. `coyote_jump_succeeds_inside_window_and_fails_after` — pins coyote jump succeeding for `0..3` airborne ticks and failing on tick `3`.
6. `buffered_jump_fires_on_landing_and_expires_if_too_early` — pins automatic jump fire on landing within 3-tick buffer and expiration when pressed too high.
7. `wall_stop_while_walking` — pins flush wall contact at `z = 3.3` with zeroed velocity.
8. `slab_step_up_while_walking` — pins auto-step onto `OAK_SLAB_BOTTOM` (`y = 1.5`, `stepped_up == true`).
9. `fly_toggle_up_down_and_toggle_back_fall_and_ground_landing` — pins fly toggle, ascend, zero-gravity hover, descend, midair walk fallback, and same-tick ground detection when toggling back on floor.
10. `swim_water_sink_slowed_thrust_rises_and_lava_slower` — pins slowed water sink vs dry fall, upward swim thrust, and lava slower than water both horizontally and vertically.
11. `swim_water_ledge_exit_does_not_trap_player` — pins shoreline ledge exit from 2-deep water onto dry bank (`y = 3.0`).
12. `break_stone_bedrock_refused_and_break_through_water` — pins stone break through water, `BlockEdit` reporting, water preservation, and bedrock refusal (`ActionRefusal::Unbreakable`).
13. `place_against_face_overlap_refused_replace_water_out_of_reach_and_hotbar_select` — pins face placement, water replacement, player-overlap refusal (`OverlapsPlayer`), out-of-reach refusal (`NoTarget`), and hotbar slot selection.
14. `held_break_repeats_only_after_cooldown` — pins immediate break on tick `0` and repeat strictly on ticks `5, 10` (`ACTION_COOLDOWN_TICKS = 5`).
15. `accumulator_16ms_frames_and_huge_frame_cap_and_interpolation` — pins 100 × 16 ms frames summing to `32.0` ticks (`0`/`1` per frame), 5 s hitch capped at `5` with backlog dropped, non-finite/negative dt rejection, and `interpolated_feet`/`interpolated_eye`.
16. `scheduled_queue_order_drain_and_capacity_cap` — pins `(due_tick, priority, sequence)` drain order and `ScheduleError::QueueFull` cap enforcement.
17. `random_tick_sequence_reproducible_and_seed_sensitive` — pins reproducibility from identical seed, divergence across seeds, and chunk/Y-bound validity.
18. `full_determinism_200_tick_script_identical_bits_and_edits` — pins 200-tick compound input script repeated twice with identical `f64::to_bits()` player state, edit list, and random-tick output.
19. `orientation_helpers_and_documented_type_sizes` — pins `look_direction` cardinal axes and `size_of` layout for public types.
20. Crate doc-test (`crates/zc-sim/src/lib.rs`) — pins public entry-point wiring (`Sim`, `TickAccumulator`, `InputFrame`, `interpolated_feet`).

---

## 5. Benchmark (`crates/zc-sim/examples/bench_sim.rs`)

- **Fixture:** 5×5-chunk (25-chunk) terrain fixture using **labelled test doubles** (`test-doubles/zc-registry`, `test-doubles/zc-world`, `test-doubles/zc-physics`).
- **Machine context:** Sandbox VM — `Intel(R) Xeon(R) Platinum 8481C`, `2` vCPU, `Linux 6.12.105+`, `rustc 1.100.1` (`--release`). **Not** the owner's Ryzen 5 3400G / Vega hardware. No GPU, FPS, or movement-feel claims are made.

| Operation | Ops | Total | Measured Latency |
|---|---|---|---|
| `sim.step (flat walk)` | `100,000` | `48.328 ms` | `483.28 ns/op` |
| `sim.step (walk + raycast break/place)` | `100,000` | `54.551 ms` | `545.51 ns/op` |
| `sim.step (swim in water)` | `100,000` | `90.059 ms` | `900.59 ns/op` |
| `sample_random_ticks (25 chunks x 3)` | `10,000` | `127.273 ms` | `12,727.27 ns/op` |
| `scheduled_queue (64 push + drain)` | `50,000` | `126.271 ms` | `2,525.41 ns/op` |

---

## 6. Public API Summary

- **Core simulation:** `Sim`, `TickReport`, `BlockEdit`, `ActionOutcome`, `ActionRefusal`
- **Player & mode:** `PlayerState`, `MoveMode` (`Walk`, `Fly`), `HOTBAR_SIZE`, `DEFAULT_HOTBAR`
- **Input & orientation:** `InputFrame`, `look_direction`, `horizontal_basis`, `clamp_pitch`, `MAX_PITCH`
- **Fixed timestep:** `TickAccumulator`, `TICK_DT`, `TICKS_PER_SECOND`, `MAX_TICKS_PER_FRAME`
- **Tuning constants:** `COYOTE_TICKS`, `JUMP_BUFFER_TICKS`, `FLY_SPEED_MULTIPLIER`, `INTERACT_REACH`, `ACTION_COOLDOWN_TICKS`
- **Behavior skeletons:** `ScheduledQueue`, `ScheduledUpdate`, `ScheduleError`, `MAX_SCHEDULED_UPDATES`, `SimRng`, `DEFAULT_RANDOM_TICKS_PER_SECTION`, `MAX_RANDOM_TICKS_PER_SECTION`

---

## 7. Guide Gaps Found in Dependency Guides

1. **`docs/guides/zc-physics.md` (`integrate_vertical_step`):** Section 4 gives the signature `integrate_vertical_step(vy, gravity, terminal_velocity, dt) -> (f64, f64)` without explicitly documenting tuple element order `(dy, vy_next)` or the exact midpoint formula (inferred from Section 4's usage example and Section 7's pinned `1.26` blocks in 6 ticks).
2. **`docs/guides/zc-physics.md` (`MediumOverlap::dominant`):** Section 7 mentions "water+lava overlap precedence" without stating in Section 4 whether `Lava` or `Water` takes precedence when both flags are true (test double implements `Lava` precedence).
3. **`docs/guides/zc-physics.md` (`raycast` origin-inside-solid face):** Section 7 notes `t = 0.0` origin-inside-solid policy without specifying which `Direction` face is returned at `t = 0.0`.
4. **`docs/guides/zc-world.md` & `zc-physics.md` (yaw/pitch convention):** Neither guide defines a shared yaw/pitch convention. `zc-sim` pins Y-up right-handed compass convention (`yaw = 0 → -Z`, `+yaw → +X`, `+pitch → +Y`) and exports `look_direction` so the viewer stays synchronized.
5. **`docs/guides/zc-registry.md` (per-block hardness table):** Section 4 documents exact hardness for air (`-1.0`), bedrock (`-1.0`), water/lava (`100.0`), torch (`0.0`), and lantern (`3.5`), but does not tabulate exact numeric hardness for the remaining breakable solids (unneeded for R5b creative instant break; will matter for survival mining).

---

## 8. Deferred Items & Integration Notes

- **Test doubles:** `test-doubles/` (`zc-registry`, `zc-world`, `zc-physics`) and the sandbox root `Cargo.toml` are labelled scaffolding and **must be discarded on integration** into the real workspace. `crates/zc-sim/Cargo.toml` uses `{ workspace = true }` and has zero references to `test-doubles/`.
- **Deferred out of R5b scope:** Rendering, HUD/crosshair/hotbar UI (`zc-render`/viewer), mouse sensitivity & window events (`zc-game`), block placement orientation (slabs/stairs/torches), survival mining/health/lava damage (`zc-entities`), fluid flow/redstone/falling blocks (`zc-behavior`), replay/CLI/commands/saving/networking.
- **Not verified:** Movement feel, visual smoothness, and performance on the owner's Ryzen 5 3400G + Vega iGPU hardware (awaiting Muse viewer integration and owner test).
