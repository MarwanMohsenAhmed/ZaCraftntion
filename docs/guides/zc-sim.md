# Library Guide: `zc-sim`

## 1. Purpose and Non-Goals

`zc-sim` owns the fixed 20 TPS deterministic player simulation and update-queue skeletons for ZaCraftntion:
- Fixed-timestep frame accumulator (`TickAccumulator`, `TICK_DT = 0.05`, `MAX_TICKS_PER_FRAME = 5`) and linear render-interpolation helpers (`Sim::interpolated_feet`, `Sim::interpolated_eye`).
- Pure, deterministic per-tick input intent contract (`InputFrame`) and Y-up right-handed orientation helpers (`look_direction`, `horizontal_basis`, `clamp_pitch`).
- Authoritative `PlayerState` (feet-centre position, velocity, yaw/pitch, `on_ground`, `MoveMode`, 9-slot creative hotbar with `DEFAULT_HOTBAR`).
- Movement integration for dry walk/sprint/sneak, coyote-time/buffered jumping, creative flight, and water/lava swimming (with shoreline ledge-exit assist), referencing `zc-physics` constants directly.
- Creative instant block break and place with 5.0-block raycast, player-overlap refusal, repeat cooldown, refusal reporting (`ActionOutcome`/`ActionRefusal`), and deterministic `BlockEdit` lists.
- Bounded deterministic scheduled update queue (`ScheduledQueue`) and seeded PRNG (`SimRng`) with random-tick block position sampling for future behavior stages.

`zc-sim` deliberately does **not** own:
- World storage, chunk loading, heightmaps, or dirty-section storage (`zc-world`).
- Lighting propagation or relighting after edits (`zc-lighting` — called by the composition root using `TickReport::edits`).
- Meshing, rendering, HUD, crosshair, or inventory UI (`zc-meshing`, `zc-render`, `zc-game`).
- Windowing, OS input events, mouse sensitivity, or wall-clock timing (`zc-game`).
- Fluid flow, redstone, falling blocks, or block behavior handlers (`zc-behavior`).
- Entities, mobs, health/hunger/lava damage, items/drops, or crafting (`zc-entities`).
- Replay recording/playback, CLI scripting, commands, saving, or networking (`zc-replay`, `zc-cli`, `zc-commands`, `zc-save`).

## 2. Dependencies

- Internal crate dependencies:
  - `zc-registry` — reads `BlockStateId`, `BlockDef`, `RenderLayer`, `Registry`, and `builtin::*` (for `DEFAULT_HOTBAR`).
  - `zc-world` — reads/mutates `World` (`get_block`, `set_block`, `contains_chunk`) and uses `BlockPos`, `ChunkPos`, `SECTION_COUNT`.
  - `zc-physics` — reads all movement/fluid/player constants (`constants::*`, `fluid_constants`, `integrate_vertical_step`), `Vec3`, `Aabb`, `AxisContacts`, `Medium`, `move_and_collide`, `query_aabb_medium`, `query_point_medium`, `raycast`, `is_targetable`, `would_block_overlap_aabb`.
- External crate dependencies: **none** (`std` only, including tests and benchmark example).
- Platform portability: no GPU, window, filesystem, thread, or OS dependencies; `wasm32`-ready.
- Safety: `#![forbid(unsafe_code)]` is enforced directly in `src/lib.rs`.

## 3. Concepts and Invariants

- **Ownership contract:** The viewer / composition root owns `World`, `Registry`, `Sim`, and `TickAccumulator`. `Sim::step` borrows `&mut World` and `&Registry` for the duration of one tick. `Sim` never calls lighting or meshing; instead it returns `TickReport::edits` (committed `BlockEdit`s), while `World::set_block` marks affected sections dirty.
- **Fixed 20 TPS:** `TICK_DT` is re-exported from `zc_physics::constants::DEFAULT_TICK_DT` (`0.05` s). `TickAccumulator::advance(frame_dt)` caps ticks per frame at `MAX_TICKS_PER_FRAME` (`5`) and drops excess backlog past the cap so a frame hitch cannot spiral.
- **Orientation convention:** Y-up right-handed coordinates matching `zc-world`/`zc-physics`:
  - `yaw = 0.0` faces `-Z` (North); `+yaw` turns right toward `+X` (East).
  - `pitch = 0.0` is horizontal; `+pitch` looks up (`+Y`), clamped to `[-MAX_PITCH, MAX_PITCH]` (`±89.9°`).
  - `forward_xz = (sin(yaw), 0, -cos(yaw))`, `right_xz = (cos(yaw), 0, sin(yaw))`.
- **Exact tick order inside `Sim::step`:**
  1. Snapshot `prev_feet = player.feet` (for render interpolation).
  2. Apply `input.yaw` / clamped `input.pitch`, `input.hotbar_select`, and `input.toggle_fly` (per-tick caller pulse; caller clears on subsequent ticks).
  3. Query body (`query_aabb_medium`) and eye (`query_point_medium`) fluid mediums (reported in `TickReport::medium` / `eye_medium` and used for this tick's physics).
  4. Update `coyote_ticks` (`COYOTE_TICKS = 3`) and `jump_buffer_ticks` (`JUMP_BUFFER_TICKS = 3`, full 3-tick window symmetric with coyote time) in dry `Walk` mode (cleared in `Fly` or fluid).
  5. Integrate horizontal and vertical velocity using `zc-physics` constants and `integrate_vertical_step`:
     - **Dry Walk sprint rule:** active iff `input.sprint && input.forward && !input.back && !input.sneak`.
     - **Dry Walk jump:** fires when `jump_buffer_ticks > 0 && coyote_ticks > 0`, yielding the pinned 20 TPS midpoint apex of `1.26` blocks in 6 ticks.
     - **Fly:** zero gravity; horizontal `WALK_SPEED * 2.5` (or `SPRINT_SPEED * 2.5`), vertical `WALK_SPEED * 1.75` from `jump`/`sneak`. Toggling `Walk → Fly` preserves position and horizontal velocity while clamping negative `vy` to `0.0`. Toggling `Fly → Walk` preserves position/velocity and detects ground contact in step 6.
     - **Swim (Water / Lava):** uses `fluid_constants(dominant_medium)`. Holding `jump` applies upward `swim_thrust`; when `body` is in fluid, `eye` is in `Air`, `jump` is held, and the player had a horizontal wall contact on the previous tick, upward velocity is boosted to `JUMP_VELOCITY * 0.75` so the player exits onto a 1-block shoreline ledge cleanly. Lava deals no damage in R5b.
  6. Resolve swept collision via `zc_physics::move_and_collide`; update `player.feet`, `player.on_ground`, and zero blocked velocity axes.
  7. Process creative break and place (reach `5.0`, cooldown `5` ticks, immediate on press edge, break before place); commit edits via `World::set_block` and record `BlockEdit`s.
  8. Update edge trackers and increment `self.tick`.
- **Determinism:** Given identical initial `World`, `Registry`, `PlayerState`, `seed`, and `InputFrame` sequence, `Sim` produces bit-for-bit identical `PlayerState`, `BlockEdit` lists, scheduled drains, and random-tick positions on the same platform. No wall clock, no `HashMap` iteration, no `f64::mul_add`.

## 4. Public API Reference

### Constants

```rust
pub const TICK_DT: f64 = zc_physics::constants::DEFAULT_TICK_DT; // 0.05
pub const TICKS_PER_SECOND: u32 = 20;
pub const MAX_TICKS_PER_FRAME: u32 = 5;
pub const COYOTE_TICKS: u8 = 3;
pub const JUMP_BUFFER_TICKS: u8 = 3;
pub const FLY_SPEED_MULTIPLIER: f64 = 2.5;
pub const INTERACT_REACH: f64 = 5.0;
pub const ACTION_COOLDOWN_TICKS: u8 = 5;
pub const HOTBAR_SIZE: usize = 9;
pub const DEFAULT_HOTBAR: [BlockStateId; HOTBAR_SIZE]; // grass, dirt, stone, WATER source, LEVER_OFF, REDSTONE_WIRE_0, COMMAND_BLOCK_FIRST, PISTON_BASE_FIRST, TNT (R6b redstone test palette; right-click toggles a lever instead of placing)
pub const MAX_PITCH: f64 = 1.569_050_997_542_902_3;
pub const MAX_SCHEDULED_UPDATES: usize = 65_536;
pub const DEFAULT_RANDOM_TICKS_PER_SECTION: u32 = 3;
pub const MAX_RANDOM_TICKS_PER_SECTION: u32 = 64;
```

### `TickAccumulator` (`accumulator`)

```rust
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct TickAccumulator { /* private */ }

impl TickAccumulator {
    pub const fn new() -> Self;
    pub const fn with_max_ticks(max_ticks: u32) -> Self;
    pub fn advance(&mut self, frame_dt: f64) -> u32;
    pub fn alpha(&self) -> f64;
    pub const fn accumulated_seconds(&self) -> f64;
    pub const fn max_ticks_per_frame(&self) -> u32;
    pub fn reset(&mut self);
}
impl Default for TickAccumulator { ... }
```
- **Complexity:** O(1), zero allocations. Never panics.

### `InputFrame` and Orientation Helpers (`input`)

```rust
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct InputFrame {
    pub forward: bool,
    pub back: bool,
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub sprint: bool,
    pub sneak: bool,
    pub yaw: f64,
    pub pitch: f64,
    pub break_held: bool,
    pub place_held: bool,
    pub hotbar_select: Option<u8>,
    pub toggle_fly: bool,
}

pub fn clamp_pitch(pitch: f64) -> f64;
pub fn look_direction(yaw: f64, pitch: f64) -> Vec3;
pub fn horizontal_basis(yaw: f64) -> (Vec3, Vec3);
```

### `MoveMode` and `PlayerState` (`player`)

```rust
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum MoveMode { #[default] Walk, Fly }

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct PlayerState {
    pub feet: Vec3,
    pub velocity: Vec3,
    pub yaw: f64,
    pub pitch: f64,
    pub on_ground: bool,
    pub mode: MoveMode,
    pub selected_slot: u8,
    pub hotbar: [BlockStateId; HOTBAR_SIZE],
}

impl PlayerState {
    pub const fn spawn(feet: Vec3) -> Self;
    pub fn aabb(&self) -> Aabb;
    pub fn eye_position(&self) -> Vec3;
    pub fn look_direction(&self) -> Vec3;
    pub const fn selected_block(&self) -> BlockStateId;
    pub fn select_slot(&mut self, slot: u8) -> bool;
    pub fn set_hotbar_slot(&mut self, slot: usize, state: BlockStateId) -> bool;
    pub fn set_look(&mut self, yaw: f64, pitch: f64);
}
```

### `BlockEdit`, `ActionRefusal`, `ActionOutcome`, `TickReport`, `Sim` (root)

```rust
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BlockEdit {
    pub pos: BlockPos,
    pub old_state: BlockStateId,
    pub new_state: BlockStateId,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum ActionRefusal {
    NoTarget,
    Unbreakable,
    OutOfBoundsOrUnloaded,
    TargetOccupied,
    OverlapsPlayer,
    InvalidHotbarState,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ActionOutcome {
    Succeeded(BlockEdit),
    Refused(ActionRefusal),
}

#[derive(Clone, Debug, PartialEq)]
pub struct TickReport {
    pub tick: u64,
    pub edits: Vec<BlockEdit>,
    pub break_result: Option<ActionOutcome>,
    pub place_result: Option<ActionOutcome>,
    pub contacts: AxisContacts,
    pub medium: Medium,
    pub eye_medium: Medium,
    pub jumped: bool,
    pub landed: bool,
    pub stepped_up: bool,
    pub hit_head: bool,
}

#[derive(Clone, Debug)]
pub struct Sim { /* private */ }

impl Sim {
    pub fn new(spawn_feet: Vec3, seed: u64) -> Self;
    pub fn step(&mut self, world: &mut World, registry: &Registry, input: &InputFrame) -> TickReport;
    pub const fn tick(&self) -> u64;
    pub const fn player(&self) -> &PlayerState;
    pub fn player_mut(&mut self) -> &mut PlayerState;
    pub const fn prev_feet(&self) -> Vec3;
    pub fn interpolated_feet(&self, alpha: f64) -> Vec3;
    pub fn interpolated_eye(&self, alpha: f64) -> Vec3;
    pub fn schedule_update(&mut self, pos: BlockPos, delay: u64, priority: i8) -> Result<ScheduledUpdate, ScheduleError>;
    pub fn take_due_updates(&mut self, out: &mut Vec<ScheduledUpdate>);
    pub const fn scheduled_queue(&self) -> &ScheduledQueue;
    pub fn scheduled_queue_mut(&mut self) -> &mut ScheduledQueue;
    pub fn sample_random_ticks(&mut self, chunks: &[ChunkPos], ticks_per_section: u32, out: &mut Vec<BlockPos>);
    pub fn next_random_ticks(&mut self, chunks: &[ChunkPos]) -> Vec<BlockPos>;
    pub const fn rng(&self) -> &SimRng;
    pub fn rng_mut(&mut self) -> &mut SimRng;
}
```

### `ScheduledQueue`, `ScheduledUpdate`, `ScheduleError` (`schedule`)

```rust
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ScheduleError {
    QueueFull { capacity: usize },
}
impl fmt::Display for ScheduleError { ... }
impl std::error::Error for ScheduleError {}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ScheduledUpdate {
    pub pos: BlockPos,
    pub due_tick: u64,
    pub priority: i8,
    pub sequence: u64,
}
impl Ord for ScheduledUpdate { ... }
impl PartialOrd for ScheduledUpdate { ... }

#[derive(Clone, Debug)]
pub struct ScheduledQueue { /* private */ }

impl ScheduledQueue {
    pub fn new() -> Self;
    pub fn with_capacity_limit(capacity_limit: usize) -> Self;
    pub fn schedule(&mut self, pos: BlockPos, current_tick: u64, delay: u64, priority: i8) -> Result<ScheduledUpdate, ScheduleError>;
    pub fn take_due(&mut self, current_tick: u64, out: &mut Vec<ScheduledUpdate>);
    pub fn peek(&self) -> Option<ScheduledUpdate>;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub const fn capacity_limit(&self) -> usize;
    pub fn clear(&mut self);
}
impl Default for ScheduledQueue { ... }
```
- **Ordering & Complexity:** `ScheduledUpdate::Ord` compares `(due_tick, priority, sequence, pos)` so `Ord` is strictly consistent with `PartialEq`/`Eq`. `schedule` is O(log N); `take_due` is O(K log N) for K due entries.

### `SimRng` (`rng`)

```rust
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SimRng { /* private */ }

impl SimRng {
    pub const fn new(seed: u64) -> Self;
    pub fn next_u64(&mut self) -> u64;
    pub fn next_u32(&mut self) -> u32;
    pub fn next_bounded(&mut self, bound: u32) -> u32;
    pub fn sample_random_ticks(&mut self, chunks: &[ChunkPos], ticks_per_section: u32, out: &mut Vec<BlockPos>);
}
```

### Viewer / Composition Root Wiring Example

```rust
use zc_physics::Vec3;
use zc_registry::Registry;
use zc_sim::{InputFrame, Sim, TickAccumulator};
use zc_world::World;

fn run_frame(
    frame_dt: f64,
    input_for_tick: &InputFrame,
    acc: &mut TickAccumulator,
    sim: &mut Sim,
    world: &mut World,
    registry: &Registry,
) {
    let ticks = acc.advance(frame_dt);
    let mut toggle_consumed = false;
    for _ in 0..ticks {
        let mut tick_input = *input_for_tick;
        if toggle_consumed {
            tick_input.toggle_fly = false;
            tick_input.hotbar_select = None;
        }
        toggle_consumed = true;

        let report = sim.step(world, registry, &tick_input);
        for edit in &report.edits {
            // Composition root updates zc-lighting for edit.pos here.
            let _ = (edit.pos, edit.old_state, edit.new_state);
        }
    }

    // Consume all dirty sections (from block edits + relighting) for zc-meshing / zc-render.
    let _dirty_sections = world.consume_dirty();

    // Smooth camera position between simulation ticks.
    let _camera_eye = sim.interpolated_eye(acc.alpha());
    let _camera_dir = sim.player().look_direction();
}
```

## 5. Data Layout and Memory

Measured and test-pinned sizes on `x86_64` Linux (`rustc 1.100.1`):
- `MoveMode`, `ActionRefusal`: **1 byte** each.
- `BlockEdit`, `TickAccumulator`: **16 bytes** each.
- `ActionOutcome`: **20 bytes**.
- `SimRng`, `ScheduledUpdate`, `InputFrame`: **32 bytes** each.
- `PlayerState`: **88 bytes** (feet `24 B` + velocity `24 B` + yaw `8 B` + pitch `8 B` + hotbar `18 B` + flags/padding `6 B`).
- `ScheduledQueue`: `BinaryHeap<Reverse<ScheduledUpdate>>` plus a `BTreeMap<(due_tick, priority, pos), ScheduledUpdate>` exact-duplicate index (scheduling an exact duplicate returns the existing entry; added 2026-12-25 so repeat command blocks cannot double-schedule), bounded by `MAX_SCHEDULED_UPDATES` (`65_536 × 32 B` = **2.0 MiB** worst-case heap cap, plus index overhead).
- **Hot-path allocation behaviour:** When no block edits occur during a tick, `TickReport::edits` is an empty `Vec::new()` (zero heap allocation). `Sim::take_due_updates` and `Sim::sample_random_ticks` reuse caller-owned `Vec` buffers with zero steady-state allocations.

## 6. Errors and Edge Cases

- **No panics on runtime inputs:** No public function panics on runtime inputs.
- **Non-finite inputs & state:** `TickAccumulator::advance` ignores `NaN`/`±inf`/`<= 0.0` and caps/resets cleanly if huge finite `frame_dt` (e.g. `f64::MAX`) overflows tick division; `PlayerState::set_look` ignores non-finite yaw/pitch; `Sim::step` sanitizes non-finite `player.velocity` components to `0.0` and guards non-finite `player.feet` without panicking; `Sim::interpolated_feet` falls back to `alpha = 1.0` on non-finite `alpha` and returns bit-exact `prev_feet` / `player.feet` at `0.0` / `1.0`.
- **Out-of-range hotbar slot:** `InputFrame::hotbar_select` values `>= HOTBAR_SIZE` are ignored without mutating `selected_slot`.
- **Unloaded chunks & world Y bounds:** Placement into unloaded chunks or outside `MIN_Y..=MAX_Y` returns `ActionRefusal::OutOfBoundsOrUnloaded`; collision and raycast obey `zc-physics`'s unloaded-chunk barrier rules.
- **Scheduled queue full:** Returns `Err(ScheduleError::QueueFull { capacity })` without growing past `capacity_limit`.
- **Huge frame hitches:** When whole ticks exceed `max_ticks_per_frame` (or tick division overflows), `TickAccumulator::advance` caps at `max_ticks_per_frame` and drops remaining backlog (`accumulated = 0.0`).
- **No-op fluid placement:** Attempting to place a fluid block into a cell already containing the identical `BlockStateId` returns `ActionRefusal::TargetOccupied` without emitting a no-op `BlockEdit`.

## 7. Testing

Integration test suite in `crates/zc-sim/tests/sim_tests.rs` (27 integration tests + 1 crate doc-test, all passing):
- `spawn_fall_land_and_rest_stable` — fall, land at exact `y = 1.0`, and 60 resting ticks bit-exact.
- `walk_acceleration_to_walk_speed_and_friction_stop` — accelerates to `WALK_SPEED` and brakes to exact `0.0`.
- `sprint_faster_than_walk_and_sneak_slower` — verifies `SPRINT_SPEED > WALK_SPEED > SNEAK_SPEED` and blocks sprint while sneaking or moving backward.
- `jump_apex_in_pinned_range_and_lands_back` — verifies apex `1.26` blocks inside `[1.25, 1.5)` and exact landing.
- `coyote_jump_succeeds_inside_window_and_fails_after` — succeeds for `0..COYOTE_TICKS` airborne ticks and fails on tick `COYOTE_TICKS`.
- `buffered_jump_fires_on_landing_and_expires_if_too_early` — buffered jump fires on landing within window and expires when pressed too early.
- `wall_stop_while_walking` — flush stop against stone wall at `z = 3.3` with zeroed velocity.
- `slab_step_up_while_walking` — auto-steps onto `OAK_SLAB_BOTTOM` (`y = 1.5`).
- `fly_toggle_up_down_and_toggle_back_fall_and_ground_landing` — fly toggle, ascend, hover without gravity, descend, toggle back in midair (falls) and on ground (lands immediately).
- `swim_water_sink_slowed_thrust_rises_and_lava_slower` — passive water sink slowed vs dry fall, swim thrust rises, lava slower horizontally and vertically than water.
- `swim_water_ledge_exit_does_not_trap_player` — player swimming against a 2-block shoreline bank exits cleanly onto dry top (`y = 3.0`).
- `break_stone_bedrock_refused_and_break_through_water` — breaks stone through water, reports `BlockEdit`, refuses bedrock with `ActionRefusal::Unbreakable`.
- `place_against_face_overlap_refused_replace_water_out_of_reach_and_hotbar_select` — places against face, replaces water, refuses player overlap (`OverlapsPlayer`), refuses out-of-reach (`NoTarget`), switches block via `hotbar_select`.
- `held_break_repeats_only_after_cooldown` — fires on ticks `0, 5, 10` (`ACTION_COOLDOWN_TICKS = 5`).
- `accumulator_16ms_frames_and_huge_frame_cap_and_interpolation` — 100 × `0.016` s frames sum to `32.0` ticks (`0`/`1` per frame), `5.0` s hitch capped at `5` with backlog dropped, linear interpolation verified.
- `scheduled_queue_order_drain_and_capacity_cap` — strict `(due_tick, priority, sequence)` ordering, partial/full drain, and `QueueFull` enforcement.
- `random_tick_sequence_reproducible_and_seed_sensitive` — identical seed reproduces identical positions; different seeds diverge; all positions stay within chunk and Y bounds.
- `full_determinism_200_tick_script_identical_bits_and_edits` — 200-tick compound script (walk, sprint, jump, slabs, fly, break, place, random ticks) repeated twice with identical `to_bits()` player state and edit list.
- `orientation_helpers_and_documented_type_sizes` — verifies `look_direction` cardinal axes and pins `size_of` for public types.
- `regression_coyote_exact_window_without_phantom_grounded_tick` — verifies `on_ground` drops on the exact tick the player clears a ledge.
- `regression_jump_buffer_full_three_tick_window` — verifies `JUMP_BUFFER_TICKS = 3` fires when landing 2 ticks after press and expires after 3 full ticks.
- `regression_non_finite_player_state_no_panic_and_velocity_recovers` — verifies non-finite `feet` never panics in debug builds and non-finite `velocity` sanitizes and recovers immediately.
- `regression_place_identical_fluid_refused_without_noop_edit` — verifies placing identical fluid into itself returns `TargetOccupied` with zero `BlockEdit`s.
- `regression_accumulator_f64_max_does_not_brick` — verifies `advance(f64::MAX)` caps cleanly and recovers on subsequent frames.
- `regression_scheduled_update_ord_eq_consistency_and_exact_interpolation_endpoints` — verifies `ScheduledUpdate` `Ord`/`Eq` consistency and bit-exact interpolation endpoints at large coordinates.

### Benchmark (`crates/zc-sim/examples/bench_sim.rs`)

Measured in `--release` on sandbox VM (`Intel Xeon Platinum 8481C`, 2 vCPU, Linux `6.12.105+`, `rustc 1.100.1`; **not** the target Ryzen 5 3400G / Vega machine), against the 5×5-chunk (25-chunk) labelled test-double terrain fixture:

| Operation | Ops | Total | Measured Latency |
|---|---|---|---|
| `sim.step (flat walk)` | `100,000` | `33.311 ms` | `333.11 ns/op` |
| `sim.step (walk + raycast break/place)` | `100,000` | `28.973 ms` | `289.73 ns/op` |
| `sim.step (swim in water)` | `100,000` | `38.929 ms` | `389.29 ns/op` |
| `sample_random_ticks (25 chunks x 3)` | `10,000` | `124.890 ms` | `12,489.04 ns/op` |
| `scheduled_queue (64 push + drain)` | `50,000` | `115.901 ms` | `2,318.02 ns/op` |

## 8. Known Limits and Extension Points

- **Cross-platform `sin`/`cos`:** `look_direction` and `horizontal_basis` call `f64::sin`/`cos` from `std` libm; cross-OS bit-exact replay in `zc-replay` may later replace or quantize trigonometry if 1-ULP libm differences appear.
- **Placement orientation is partial:** pistons and command blocks are reoriented to the player's dominant look axis on placement (piston stickiness/kind preserved, extended/powered cleared); all other blocks write the exact hotbar `BlockStateId` (slabs, torches, etc. have no face-dependent orientation yet). Right-clicking a lever toggles it instead of placing, including with an empty/invalid hotbar slot; there is no sneak-bypass to place against a lever yet.
- **No survival mining, health, or lava damage:** Creative instant break only; lava applies slower fluid movement only.
- **Behavior stage hook (`zc-behavior`):** Call `sim.take_due_updates(&mut due_buf)` and `sim.sample_random_ticks(&sorted_chunks, DEFAULT_RANDOM_TICKS_PER_SECTION, &mut rand_buf)` after `sim.step(...)` each tick to dispatch fluid flow, redstone, and falling blocks.
- **Replay / CLI hook (`zc-replay`, `zc-cli`):** Record and feed `InputFrame` streams directly into `Sim::step`.

## 9. Versioning

- **Breaking changes:** Changing `TICK_DT` (`0.05`), changing tick execution order or movement integration math (alters replay trajectories), changing `InputFrame` orientation conventions (`yaw = 0 → -Z`), changing `DEFAULT_HOTBAR` indices, changing `SimRng` algorithm/seeding, or modifying fields/variants of public structs/enums.
- **On-disk/wire formats:** None defined by `zc-sim`.
