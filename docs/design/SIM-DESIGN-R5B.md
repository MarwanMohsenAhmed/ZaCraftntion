# R5b Design Note: `zc-sim` (Fixed-Tick Player Simulation)

**Stage:** R5b (`zc-sim`)  
**Author:** Neon  
**Scope:** Fixed 20 TPS player simulation, deterministic per-tick input contract, movement integration (walk/fly/swim), creative block break/place with edit reports, hotbar, and scheduled/random update queue skeletons.

---

## 1. Ownership Split (`zc-sim` vs `zc-world` vs Viewer)

ZaCraftntion enforces single-owner data flow with one-way dependencies (`zc-registry` ← `zc-world` ← `zc-physics` ← `zc-sim` ← viewer/composition root):

- **Composition root / Viewer (`zc-game` or R5 playable viewer):** Owns `World` (for building `SectionSnapshot`s and dispatching relight/remesh), `Registry` (immutable block catalog), `Sim`, and `TickAccumulator`. Translates OS/window events (keyboard, mouse delta × sensitivity) into an `InputFrame` per tick. After each `Sim::step`, feeds reported `BlockEdit`s to `zc-lighting` and consumes `World::consume_dirty()` for `zc-meshing` / `zc-render`.
- **`Sim` (`zc-sim`):** Owns `PlayerState` (feet-centre position, velocity, yaw/pitch, `on_ground`, `MoveMode`, hotbar), previous-tick feet snapshot for render interpolation, `tick: u64`, `SimRng`, `ScheduledQueue`, and input edge/cooldown state. Borrows `&mut World` and `&Registry` only for the duration of `Sim::step`.
- **Hard boundary:** `Sim` never relights, never remeshes, never allocates rendering state, and never reads wall-clock time or OS input types.

---

## 2. Fixed 20 TPS & Render Interpolation

`TICK_DT` is re-exported directly from `zc_physics::constants::DEFAULT_TICK_DT` (`0.05` s, 20 TPS).

`TickAccumulator` bridges variable frame durations (`frame_dt`) to fixed whole ticks:
- Rejects non-finite or `<= 0.0` `frame_dt` without mutating state.
- Computes whole ticks `floor(accumulated / TICK_DT)`.
- Caps execution at `MAX_TICKS_PER_FRAME = 5` (250 ms of sim time). When the cap is exceeded, excess backlog is **dropped** (`accumulated = 0.0`) rather than carried forward, preventing spiral-of-death stalls on weak hardware (Ryzen 5 3400G + shared-RAM Vega iGPU).
- Exposes `alpha() = (accumulated / TICK_DT).clamp(0.0, 1.0)`.
- `Sim` snapshots `prev_feet` at the start of every tick and provides `interpolated_feet(alpha)` and `interpolated_eye(alpha)` so the viewer renders smoothly between 20 Hz simulation steps.

---

## 3. Input Model (`InputFrame`)

`InputFrame` is a pure, `Copy`, deterministic per-tick intent struct with zero OS/window/keyboard types:
- Movement intents: `forward`, `back`, `left`, `right`, `jump`, `sprint`, `sneak` (`bool`).
- Look orientation: absolute `yaw: f64`, `pitch: f64` in radians. The viewer owns mouse sensitivity and delta accumulation.
  - **Orientation convention** (pinned here because `zc-world` and `zc-physics` do not define yaw/pitch): Y-up right-handed; `yaw = 0` faces `-Z` (North); `+yaw` turns right toward `+X` (East); `pitch > 0` looks up (`+Y`), clamped to `±MAX_PITCH` (`89.9°`) to prevent gimbal lock.
  - `forward_xz = (sin(yaw), 0, -cos(yaw))`, `right_xz = (cos(yaw), 0, sin(yaw))`, `look_dir = (sin(yaw)*cos(pitch), sin(pitch), -cos(yaw)*cos(pitch))`.
- Actions: `break_held: bool`, `place_held: bool`, `hotbar_select: Option<u8>`, `toggle_fly: bool` (edge-triggered boolean intent per tick).
- Future replay/CLI layers (`zc-replay`, `zc-cli`) will record and feed `InputFrame` streams directly into `Sim::step`.

---

## 4. Tick Order Inside One 20 TPS Tick

Every call to `Sim::step(&mut self, world: &mut World, registry: &Registry, input: &InputFrame) -> TickReport` executes in this exact, deterministic sequence:

```text
1. Snapshot prev_feet (for render interpolation)
2. Apply view orientation (yaw, clamped pitch), hotbar_select, toggle_fly edge
3. Query fluid medium: query_aabb_medium (body) + query_point_medium (eye)
4. Update coyote_ticks & jump_buffer_ticks (Walk + dry only; cleared in Fly/fluid)
5. Integrate velocity & compute displacement delta:
     - Fly:       no gravity; horizontal/vertical target velocity via GROUND_ACCELERATION/FRICTION
     - Walk/Fluid: scaled gravity, fluid drag, swim thrust, water ledge-exit assist
     - Walk/Dry:  sprint rule, ground/air accel & friction, coyote/buffered jump, integrate_vertical_step
6. Swept collision via zc_physics::move_and_collide; update feet, on_ground, zero blocked velocity axes
7. Creative break / place (raycast reach 5.0, cooldown 5 ticks, break before place); record BlockEdits
8. Update edge trackers (prev_jump_held, prev_break_held, prev_place_held) & advance tick counter
```

Scheduled updates due at `sim.tick()` are drained explicitly via `Sim::take_due_updates` (zero per-tick allocation when no behavior stage is attached) so future `zc-behavior` runs immediately after `Sim::step` in the tick pipeline.

---

## 5. Movement Integration Order & Pinned Jump Apex

All physical constants come exclusively from `zc_physics::constants`; `zc-sim` defines zero parallel physics constants.

- **Dry Walk horizontal:**
  - **Sprint rule:** active iff `input.sprint && input.forward && !input.back && !input.sneak` (and not swimming).
  - Target speed: `SNEAK_SPEED` (`1.295`), `SPRINT_SPEED` (`5.612`), or `WALK_SPEED` (`4.317`). Diagonal input is normalized so diagonal speed never exceeds cardinal speed.
  - On ground with input: linear velocity approach toward `wish_vel` at `GROUND_ACCELERATION * TICK_DT` (`2.0` b/s per tick), converging cleanly to exact `WALK_SPEED` / `SPRINT_SPEED` / `SNEAK_SPEED`. With no input: friction decay via `GROUND_FRICTION` with snap-to-zero below `1e-4` b/s.
  - Note on Quake-style friction-before-accel: applying `v *= (1 - 12 * 0.05) = 0.4 * v` before adding `40 * 0.05 = 2.0` would cap steady-state speed at `2.0 / 0.6 = 3.333` b/s, falling short of `WALK_SPEED = 4.317`. Separating active-input approach from release-braking friction reaches exact `WALK_SPEED` while still using `GROUND_ACCELERATION` and `GROUND_FRICTION` directly.
  - In air: gentle drag `(1.0 - AIR_DRAG * TICK_DT)` plus steering at `AIR_ACCELERATION * TICK_DT` (`0.4` b/s per tick).
- **Dry Walk vertical & jump apex:**
  - When `jump_buffer_ticks > 0 && coyote_ticks > 0`, set `vy = JUMP_VELOCITY` (`8.4`), clear `on_ground`, `coyote_ticks`, `jump_buffer_ticks`.
  - Compute `(dy, vy_next) = integrate_vertical_step(vy, GRAVITY, TERMINAL_VELOCITY, TICK_DT)`.
  - Because `integrate_vertical_step` uses midpoint integration (`vy_next = (vy - g*dt).max(-v_term)`, `dy = 0.5 * (vy + vy_next) * dt`), a jump from rest produces exact displacements `0.385, 0.315, 0.245, 0.175, 0.105, 0.035` over 6 ticks, reaching an apex of **1.260 blocks** — matching `zc-physics.md`'s pinned 20 TPS apex (`1.26` blocks, strictly inside `[1.25, 1.5)`).
  - Resting on ground runs `integrate_vertical_step(0.0, ...)` (`dy = -0.035`), which `move_and_collide` snaps flush to the floor plane, keeping `feet.y` bit-exact over unlimited ticks while immediately detecting floor removal.
- **Coyote time & jump buffer:** `COYOTE_TICKS = 3` (150 ms) and `JUMP_BUFFER_TICKS = 3` (150 ms). Both are small enough to prevent unnatural air-jumps while forgiving 20 Hz tick quantization.
- **Fly mode:** `FLY_SPEED_MULTIPLIER = 2.5` applied to `WALK_SPEED` / `SPRINT_SPEED` horizontally; vertical speed `WALK_SPEED * 1.75` from `jump` (+) / `sneak` (-); zero gravity. Toggling `Walk → Fly` preserves position and horizontal velocity and clamps negative `vy` to `0.0` (halting a fall cleanly). Toggling `Fly → Walk` preserves position and velocity and immediately lets gravity/collision take over.
- **Swim mode (Water & Lava):**
  - Uses `fluid_constants(dominant_medium)` (`gravity_scale`, `drag`, `swim_thrust`, `max_speed`).
  - Both horizontal and vertical velocities undergo fluid drag `(1.0 - drag * dt).max(0.0)` and are bounded by `max_speed`. Holding `jump` applies `+swim_thrust * dt`; holding `sneak` applies `-0.5 * swim_thrust * dt`.
  - **Ledge-exit rule:** When `body_medium.is_in_fluid()`, `eye_medium == Medium::Air` (head above surface), `input.jump` is held, and the player had a horizontal wall contact on the previous tick, upward velocity is boosted to `JUMP_VELOCITY * 0.75` (`6.3` b/s, ~0.71-block arc above the waterline), allowing the player to clear a 1-block shoreline ledge cleanly instead of getting trapped against the bank.
  - **Lava damage:** No health/damage system exists in R5b; lava only applies slower fluid physics (`LAVA_FLUID`).

---

## 6. Creative Break / Place & Hotbar

- **Reach:** `INTERACT_REACH = 5.0` blocks from `eye = feet + (0, PLAYER_EYE_HEIGHT, 0)` along `look_direction`.
- **Break:** Raycast hits a targetable block (`is_targetable(def)` passes through air/water/lava). Refused if `!def.is_breakable()` (`hardness < 0`, e.g. bedrock). On success, `world.set_block(pos, AIR, registry)` and emit `BlockEdit { pos, old_state, new_state: AIR }`.
- **Place:** Places `player.selected_block()` as-is into `hit.block_pos.checked_offset(hit.face)` iff:
  1. Target cell is within world Y bounds (`is_in_bounds`) and in a loaded chunk (`contains_chunk`).
  2. Existing block at target cell is air or `RenderLayer::Fluid`.
  3. `!would_block_overlap_aabb(place_pos, place_id, registry, player.aabb())`.
- **Repeat cooldown:** `ACTION_COOLDOWN_TICKS = 5` (250 ms). First action fires immediately on the press edge; releasing resets cooldown to `0` so deliberate taps are never eaten.
- **Refusal reporting:** Refused actions are reported explicitly via `Option<ActionOutcome>` (`Succeeded(BlockEdit)` or `Refused(ActionRefusal)`) on `TickReport`, while `TickReport::edits` contains only committed `BlockEdit`s in deterministic order (break before place). Explicit refusal enums aid debugging, UI feedback, and exact test assertions with zero allocation.
- **Default 9-slot creative hotbar:** `[GRASS_BLOCK, DIRT, STONE, COBBLESTONE, OAK_PLANKS, OAK_LOG, GLASS, SAND, TORCH]` — exact match to the brief's suggested palette, all present in `zc_registry::builtin`.

---

## 7. Scheduled & Random Update Queues (Behavior Skeleton)

- **`ScheduledQueue`:** Min-heap (`BinaryHeap<Reverse<...>>`) keyed by `(due_tick, priority, sequence)` where `sequence: u64` is a monotonic insertion counter. Guarantees strictly deterministic drain order. Bounded by `MAX_SCHEDULED_UPDATES = 65_536` (returns `Err(ScheduleError::QueueFull)` when full; never allocates unboundedly). No automatic deduplication in the skeleton so future behavior types can attach distinct priorities without silent drops.
- **`SimRng` & random ticks:** Self-contained `Xoshiro256StarStar` seeded via `SplitMix64` from `u64` (zero external deps, pure integer arithmetic, portable to `wasm32`). `Sim::sample_random_ticks(chunks, ticks_per_section, out)` emits `ticks_per_section.min(MAX_RANDOM_TICKS_PER_SECTION)` pseudo-random `BlockPos` values per section (`0..16`) for each chunk in caller order. Callers pass `world.sorted_chunk_positions()` for insertion-order-independent determinism.

---

## 8. Determinism Guarantees & Limits

- **Guaranteed:** Given identical initial `World`, `Registry`, `PlayerState`, `seed`, and `InputFrame` sequence, `Sim::step` produces bit-for-bit identical `PlayerState` (`f64::to_bits()`), `BlockEdit` lists, scheduled drains, and random-tick sequences on the same target. No wall clock, no `HashMap` iteration, no `f64::mul_add`.
- **Limits:** `yaw.sin()` / `yaw.cos()` / `pitch.sin()` / `pitch.cos()` use `std` libm transcendentals, which can differ by 1 ULP across libm implementations (e.g., glibc vs musl vs wasm32). Cross-platform bit-exact replay (R9 `zc-replay`) should either quantize look angles or substitute a deterministic polynomial `sin`/`cos` if cross-OS replay divergence is observed.

---

## 9. Brief Review & Concrete Notes

No disagreement with the locked decisions in `R5B-NEON-BRIEF.md`. Two concrete clarifications applied:
1. **Yaw/pitch convention** is absent from `zc-world` and `zc-physics` guides; `zc-sim` pins and documents the Y-up right-handed compass convention (`yaw = 0 → -Z`, `+yaw → +X`, `+pitch → +Y`) and exports `look_direction(yaw, pitch)` so the viewer cannot drift from sim raycasts.
2. **Ground horizontal model** separates active-input linear approach (`GROUND_ACCELERATION`) from no-input braking (`GROUND_FRICTION`) rather than applying full `GROUND_FRICTION` during acceleration, because `GROUND_FRICTION = 12.0` with `GROUND_ACCELERATION = 40.0` at `dt = 0.05` would otherwise cap steady-state walk speed at `3.333` b/s instead of `WALK_SPEED = 4.317` b/s.
