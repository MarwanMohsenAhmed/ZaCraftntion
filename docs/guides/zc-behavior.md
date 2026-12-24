# Library Guide: `zc-behavior`

## 1. Purpose and Non-Goals

`zc-behavior` owns deterministic, single-step block-behavior rules for ZaCraftntion (R6a + R6b1):
- **Fluid flow**: water and lava level propagation, falling columns, source-removal decay/drying, infinite-water source creation, and water/lava solidification (`OBSIDIAN` / `COBBLESTONE` / `STONE`).
- **Falling blocks**: gravity steps for `zc:sand` and `zc:gravel`, pass-through overwriting (air, fluid, torch, non-colliding redstone), solid/slab/lantern support, and neighbor wakeups.
- **Redstone core (R6b1)**: lever and lit-torch power sources (level `15`), wire power decay (`15..=0`), strong power through opaque full-cube solids, weak power lighting lamps without chaining, redstone torch inversion reading the block below, wire support pop to air, 1-tick updates at priority `-5`, deterministic convergence, and bounded oscillation.
- **Neighbor-change scheduling helper**: `BehaviorEngine::neighbor_changed` produces deterministic, deduplicated `ScheduleRequest`s for an edited cell, its 6 cardinal neighbors, and reactive redstone cells reachable through adjacent solid conductors.

`zc-behavior` deliberately does **not** own:
- World storage, chunk loading, heightmaps, or dirty-section storage (`zc-world`).
- The scheduled-update priority queue, fixed-tick loop, or player simulation (`zc-sim`).
- Lighting propagation or relighting after block edits (`zc-lighting` — called by the composition root for every `BehaviorEdit`).
- Meshing, rendering, or GPU buffers (`zc-meshing`, `zc-render`).
- TNT, pistons, repeaters, buttons, observers, command blocks, item drops, waterlogging, or random-tick plant growth (deferred to later R6b+ / `zc-entities` / `zc-commands` stages).

## 2. Dependencies

- Internal crate dependencies:
  - `zc-registry` — reads `BlockStateId`, `BlockDef`, `RenderLayer`, `Registry`, and `builtin::{AIR, STONE, COBBLESTONE, OBSIDIAN, SAND, GRAVEL, FLUID_SOURCE_LEVEL, FluidKind, fluid_kind, fluid_level, fluid_state, is_fluid_source, REDSTONE_WIRE_0, REDSTONE_WIRE_15, REDSTONE_TORCH, REDSTONE_TORCH_OFF, LEVER_OFF, LEVER_ON, REDSTONE_LAMP, REDSTONE_LAMP_LIT, redstone_wire_power, redstone_wire_state, is_redstone_wire}`.
  - `zc-world` — reads/mutates `World` (`get_block`, `set_block`, `contains_chunk`) and uses `BlockPos`, `Direction`.
  - **No `zc-sim` dependency**: `zc-behavior` returns `ScheduleRequest`s mirroring `zc-sim`'s queue contract; the composition root (`zc-game` / viewer) bridges them.
- External crate dependencies: **none** (`std` only, including tests and benchmark example).
- Platform portability: no GPU, window, filesystem, thread, wall-clock, or OS dependencies; `wasm32`-ready.
- Safety: `#![forbid(unsafe_code)]` is enforced directly in `src/lib.rs`.

## 3. Concepts and Invariants

- **Ownership contract:** Caller owns `World`, `Registry`, `Sim`, and `BehaviorEngine`. `BehaviorEngine::scheduled_update` borrows `&mut World` and `&Registry` per call, never relights or remeshes, and returns every committed `BehaviorEdit` and deduplicated `ScheduleRequest` in deterministic order.
- **Fixed neighbor order:**
  - `NEIGHBOR_ORDER = [Up, Down, South, North, East, West]` (identical to `zc_world::Direction::ALL`).
  - `HORIZONTAL_DIRECTIONS = [South, North, East, West]`.
- **Priority contract (matching `zc-sim` min-heap):**
  - `PRIORITY_FALLING = -10` runs **before** `PRIORITY_REDSTONE = -5`, which runs **before** `PRIORITY_FLUID = 0` on the same `due_tick`.
- **Tick delays (20 TPS):**
  - Falling blocks (`zc:sand`, `zc:gravel`): `FALLING_TICK_DELAY = 2` ticks (0.10 s).
  - Redstone (`zc:redstone_wire_0..15`, `zc:redstone_torch`, `zc:redstone_torch_off`, `zc:lever_off`, `zc:lever_on`, `zc:redstone_lamp`, `zc:redstone_lamp_lit`): `REDSTONE_TICK_DELAY = 1` tick (0.05 s).
  - Water (source + levels `7..=1`): `WATER_TICK_DELAY = 5` ticks (0.25 s).
  - Lava (source + levels `3..=1`): `LAVA_TICK_DELAY = 15` ticks (0.75 s).
  - All other blocks: `None`.
- **Fluid level rules:**
  - Source level = `8` (`FLUID_SOURCE_LEVEL`). Sources never decay.
  - Falling column level = `7` (water) / `3` (lava).
  - Horizontal reach: water `8 -> 7 -> 6 -> 5 -> 4 -> 3 -> 2 -> 1 -> 0` (7 cells); lava `8 -> 3 -> 2 -> 1 -> 0` (3 cells, matching `zc-registry`'s 3 compressed flowing lava states). Out-of-range levels passed to `next_horizontal_level` return `0` for both fluids.
  - Infinite water (water only, configurable via `BehaviorConfig::infinite_water`): a flowing water cell with `>= 2` horizontal water-source neighbors and a solid-or-water-source cell below becomes a water source (`8`).
  - Decaying cells (`desired < current_level`) update their level, schedule themselves and eligible 6-neighbors, and return without back-spreading on the same tick. Cells that dry to `0` become `AIR`, schedule eligible 6-neighbors, and do not spread.
  - Downward-only rule: when `pos + Down` is `AIR`, same-kind flowing fluid (`level < 8`), or opposite fluid, fluid flows down only and suppresses horizontal spread on that step. Resting on a same-kind source (`level == 8`) or a non-replaceable block allows horizontal spread.
  - Water/lava solidification:
    - Water (source or flowing) into lava source (horizontal or downward) -> `OBSIDIAN`.
    - Water (source or flowing) into flowing lava (horizontal or downward) -> `COBBLESTONE`.
    - Lava (source or flowing) flowing down onto any water from above -> `STONE`.
    - Flowing lava entering any water horizontally -> `COBBLESTONE`.
    - Source lava entering any water horizontally -> `OBSIDIAN`.
    Solidification replaces the target cell and schedules eligible 6-neighbors of the replaced cell.
  - Replaceable targets for fluids: `AIR`, same-kind fluid of lower level, or the opposite fluid. Fluids never replace solid blocks, torches, slabs, lanterns, leaves, glass, or redstone blocks.
  - Ocean/lake stability: a source surrounded by sources produces zero edits and zero schedule requests.
- **Falling-block rules:**
  - `zc:sand` and `zc:gravel` fall 1 cell per 2-tick step when `pos + Down` is in-bounds, loaded, and not a support (`AIR`, any fluid, `TORCH`, or non-colliding redstone). Overwritten cells produce no drops in R6.
  - Support = any block with `def.has_collision && def.render_layer != RenderLayer::Fluid` (full cubes, `OAK_SLAB_BOTTOM`, `OAK_SLAB_TOP`, `LANTERN`), plus unknown `BlockStateId`s conservatively.
  - Falling checks `registry.contains_id(falling_state)` before mutating `pos` so a custom registry missing `SAND`/`GRAVEL` never clears the source cell in place.
  - Falling schedules `below`, eligible 6-neighbors of vacated `pos` (including any redstone wire resting above `pos`, which then pops), and fluid 6-neighbors of `below`.
  - Landing produces zero edits and schedules fluid 6-neighbors of `pos` (without re-waking stacked landed sand/gravel).
- **Redstone v1 power model (pinned R6b1):**
  - **Sources:** `LEVER_ON` emits power `15` in all 6 cardinal directions. Lit `REDSTONE_TORCH` emits power `15` in all directions **except** `Down` (`Up, South, North, East, West`). `LEVER_OFF` and `REDSTONE_TORCH_OFF` emit `0`.
  - **Conductors:** `is_redstone_conductor(state, registry)` is `true` iff `state` is not `AIR`, not a redstone lamp (`REDSTONE_LAMP` / `REDSTONE_LAMP_LIT`), and its `BlockDef` has `is_full_cube() && has_collision && render_layer == RenderLayer::Opaque`. Glass (`Translucent`), leaves (`Cutout`), slabs, torches, lanterns, fluids, redstone blocks, and unknown states are non-conductors.
  - **Strongly powered solid:** A loaded, in-bounds conductor `S` with at least one loaded, in-bounds cardinal neighbor `N = S + dir` that is a source powering `S` (`LEVER_ON`, or lit `REDSTONE_TORCH` with `dir != Up`). Strong power does not chain through solids.
  - **Weakly powered solid:** A loaded, in-bounds conductor `S` with at least one loaded, in-bounds cardinal neighbor holding wire with `power > 0`. Weak power never feeds another wire or lamp through `S`; it only inhibits a redstone torch directly above `S`.
  - **Wire power formula (`compute_wire_power`):**
    $$P_{\text{wire}}(p) = \max_{d \in \text{NEIGHBOR\_ORDER}} \begin{cases} 15 & \text{if } p+d \text{ is a source powering } p \text{ or a strongly powered solid} \\ \max(0, P_{\text{wire}}(p+d) - 1) & \text{if } p+d \text{ is a redstone wire} \\ 0 & \text{otherwise} \end{cases}$$
    Equivalently: a wire directly beside a lever or strongly powered solid has power `15`, then `14, 13, ..., 1`, and `0` at distance 16.
  - **Wire support:** On update, a wire with no solid full-cube block (`is_full_cube() && has_collision && render_layer != Fluid`) directly below it pops to `AIR` (no drops in v1) and wakes its neighborhood. Torch and lever support are not enforced in v1.
  - **Redstone lamp:** Swaps `REDSTONE_LAMP <-> REDSTONE_LAMP_LIT` when any loaded, in-bounds cardinal neighbor is a source powering the lamp, a wire with `power > 0`, or a strongly powered solid. Lamps are non-conductors and never chain power.
  - **Redstone torch inverter:** Turns `REDSTONE_TORCH_OFF` iff `pos + Down` is a powered wire (`power > 0`), a source powering `pos` (`LEVER_ON` or lit `REDSTONE_TORCH`), a strongly powered solid, or a weakly powered solid; otherwise turns `REDSTONE_TORCH` (lit).
  - **Lever:** Never changes state in `zc-behavior` (player right-click toggles levers in `zc-sim`). On `scheduled_update`, a lever emits 0 edits and wakes its direct and conductor-bridged reactive redstone neighbors.
  - **Convergence and bounded oscillation:** Local recompute schedules neighbors only on state change (and levers never self-schedule). Pure wire graphs (lines, T-junctions, rings, 2D grids) converge strictly to a unique fixed point because wire-to-wire edges strictly decrease power by 1 (`w -> w - 1`). A torch feeding its own support (`T -> S (strong) -> W (1 tick) -> B (weak) -> T (1 tick)`) oscillates deterministically with a 2-tick half-period (4-tick full ON/OFF cycle) and strictly bounded queue size.
- **World borders & unloaded chunks:** Never writes or schedules into unloaded chunks or outside `MIN_Y..=MAX_Y`. Flow, falling, and redstone stop cleanly at loaded borders without panicking.
- **Determinism:** No `HashMap`/`HashSet`, no wall clock, no floating-point math. Identical world + call sequence produces identical `BehaviorOutcome`s and `World::world_hash()`.
- **Bounded output per call:**
  - `outcome.edits.len() <= MAX_EDITS_PER_UPDATE` (`5`; redstone updates emit `<= 1` edit).
  - `outcome.schedule.len() <= MAX_SCHEDULES_PER_UPDATE` (`19`; fluid worst case is `19`, redstone worst case is `18`), deduplicated by `pos`.
  - `neighbor_changed(...).len() <= MAX_SCHEDULES_PER_NEIGHBOR_CHANGE` (`25`: `1` self + `6` cardinal + up to `18` distance-2 reactive redstone cells through adjacent solid conductors), deduplicated by `pos`.

## 4. Public API Reference

### Constants

```rust
pub const WATER_TICK_DELAY: u64 = 5;
pub const LAVA_TICK_DELAY: u64 = 15;
pub const FALLING_TICK_DELAY: u64 = 2;
pub const REDSTONE_TICK_DELAY: u64 = 1;
pub const MAX_REDSTONE_POWER: u8 = 15;
pub const WATER_DECAY: u8 = 1;
pub const LAVA_DECAY: u8 = 2;
pub const WATER_FALLING_LEVEL: u8 = 7;
pub const LAVA_FALLING_LEVEL: u8 = 3;
pub const PRIORITY_FALLING: i8 = -10;
pub const PRIORITY_REDSTONE: i8 = -5;
pub const PRIORITY_FLUID: i8 = 0;
pub const NEIGHBOR_ORDER: [Direction; 6] = Direction::ALL;
pub const HORIZONTAL_DIRECTIONS: [Direction; 4] = [
    Direction::South,
    Direction::North,
    Direction::East,
    Direction::West,
];
pub const MAX_EDITS_PER_UPDATE: usize = 5;
pub const MAX_SCHEDULES_PER_UPDATE: usize = 19;
pub const MAX_SCHEDULES_PER_NEIGHBOR_CHANGE: usize = 25;
```

### Free Functions

```rust
#[must_use] pub const fn is_falling_block(state: BlockStateId) -> bool;
#[must_use] pub const fn is_redstone_source(state: BlockStateId) -> bool;
#[must_use] pub const fn is_redstone_torch(state: BlockStateId) -> bool;
#[must_use] pub const fn is_lever(state: BlockStateId) -> bool;
#[must_use] pub const fn is_redstone_lamp(state: BlockStateId) -> bool;
#[must_use] pub const fn is_redstone_block(state: BlockStateId) -> bool;
#[must_use] pub const fn update_delay(state: BlockStateId) -> Option<u64>;
#[must_use] pub const fn update_priority(state: BlockStateId) -> Option<i8>;
#[must_use] pub const fn falling_level(kind: FluidKind) -> u8;
#[must_use] pub const fn next_horizontal_level(kind: FluidKind, level: u8) -> u8;

#[must_use] pub fn is_redstone_conductor(state: BlockStateId, registry: &Registry) -> bool;
#[must_use] pub fn is_strongly_powered_solid(world: &World, registry: &Registry, pos: BlockPos) -> bool;
#[must_use] pub fn is_weakly_powered_solid(world: &World, registry: &Registry, pos: BlockPos) -> bool;
#[must_use] pub fn compute_wire_power(world: &World, registry: &Registry, pos: BlockPos) -> u8;
#[must_use] pub fn is_lamp_powered(world: &World, registry: &Registry, pos: BlockPos) -> bool;
#[must_use] pub fn is_torch_inhibited(world: &World, registry: &Registry, pos: BlockPos) -> bool;
```
- **Complexity:** All free functions are O(1), zero allocations, never panic. Out-of-range levels passed to `next_horizontal_level` return `0`.

### `BehaviorEdit`, `ScheduleRequest`, `BehaviorOutcome`

```rust
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BehaviorEdit {
    pub pos: BlockPos,
    pub old_state: BlockStateId,
    pub new_state: BlockStateId,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ScheduleRequest {
    pub pos: BlockPos,
    pub delay_ticks: u64,
    pub priority: i8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BehaviorOutcome {
    pub edits: Vec<BehaviorEdit>,
    pub schedule: Vec<ScheduleRequest>,
}

impl BehaviorOutcome {
    #[must_use] pub fn is_empty(&self) -> bool;
}
```

### `BehaviorConfig` and `BehaviorEngine`

```rust
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BehaviorConfig {
    pub water_tick_delay: u64,
    pub lava_tick_delay: u64,
    pub falling_tick_delay: u64,
    pub infinite_water: bool,
}

impl BehaviorConfig {
    #[must_use] pub const fn new() -> Self;
}
impl Default for BehaviorConfig { ... }

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BehaviorEngine { /* private */ }

impl BehaviorEngine {
    #[must_use] pub const fn new() -> Self;
    #[must_use] pub const fn with_config(config: BehaviorConfig) -> Self;
    #[must_use] pub const fn config(&self) -> &BehaviorConfig;
    #[must_use] pub const fn update_delay(&self, state: BlockStateId) -> Option<u64>;
    #[must_use] pub const fn schedule_request_for(&self, pos: BlockPos, state: BlockStateId) -> Option<ScheduleRequest>;
    pub fn scheduled_update(
        &mut self,
        world: &mut World,
        registry: &Registry,
        pos: BlockPos,
        _tick: u64,
    ) -> BehaviorOutcome;
    #[must_use] pub fn neighbor_changed(&self, world: &World, pos: BlockPos) -> Vec<ScheduleRequest>;
}
```
- **Complexity:** `scheduled_update` and `neighbor_changed` are O(1) bounded (fixed small constant neighbor reads/writes, at most `5` edits, `19` deduplicated schedule requests per update, and `25` deduplicated schedule requests per `neighbor_changed`). Never panics on any world content or coordinates.

### Viewer / Composition Root Wiring Example

`viewer.rs` already bridges `zc-sim` and `zc-behavior` without requiring any changes for R6b1: right-clicking a lever in `zc-sim` emits a normal `BlockEdit` (`LEVER_OFF <-> LEVER_ON`), the viewer calls `behavior.neighbor_changed(world, edit.pos)` for every edit, and drains `sim.take_due_updates` into `behavior.scheduled_update` (capped at 8,192 updates per tick so oscillators or large cascades cannot stall a frame):

```rust
fn step_simulation_tick(
    sim: &mut zc_sim::Sim,
    behavior: &mut zc_behavior::BehaviorEngine,
    world: &mut zc_world::World,
    registry: &zc_registry::Registry,
    input: &zc_sim::InputFrame,
    due_buf: &mut Vec<zc_sim::ScheduledUpdate>,
) {
    let report = sim.step(world, registry, input);
    for edit in &report.edits {
        for req in behavior.neighbor_changed(world, edit.pos) {
            let _ = sim.schedule_update(req.pos, req.delay_ticks, req.priority);
        }
    }

    let current_tick = sim.tick();
    let mut budget = 8_192_usize;
    loop {
        due_buf.clear();
        sim.take_due_updates(due_buf);
        if due_buf.is_empty() || budget == 0 {
            break;
        }
        for i in 0..due_buf.len() {
            let item = due_buf[i];
            if budget == 0 {
                let _ = sim.schedule_update(item.pos, 1, item.priority);
                continue;
            }
            budget -= 1;
            let outcome = behavior.scheduled_update(world, registry, item.pos, current_tick);
            for req in &outcome.schedule {
                let _ = sim.schedule_update(req.pos, req.delay_ticks, req.priority);
            }
            for edit in &outcome.edits {
                // Relight committed behavior edits via zc-lighting (including
                // REDSTONE_LAMP <-> REDSTONE_LAMP_LIT and REDSTONE_TORCH <-> OFF).
                let _ = (edit.pos, edit.old_state, edit.new_state);
            }
        }
    }

    let _dirty_sections = world.consume_dirty();
}
```

## 5. Data Layout and Memory

Measured and test-pinned sizes on `x86_64` Linux (`rustc 1.100.1`):
- `BehaviorEdit`: **16 bytes** (`BlockPos` 12 B + 2 × `BlockStateId` 4 B).
- `ScheduleRequest`: **24 bytes** (`u64` 8 B + `BlockPos` 12 B + `i8` 1 B + 3 B padding).
- `BehaviorConfig`: **32 bytes** (`3 × u64` + `bool` + 7 B padding; unchanged in R6b1).
- `BehaviorEngine`: **32 bytes** (wraps `BehaviorConfig`).
- **Hot-path allocation behaviour:** No-op updates (inert blocks, already-settled wires/torches/lamps, stable ocean/lava lake sources, unloaded chunks, out-of-bounds Y) return `BehaviorOutcome::default()` with **zero heap allocations**. Active updates allocate small bounded `Vec`s (`<= 5` edits, `<= 19` schedule requests).

## 6. Errors and Edge Cases

- **No panics on runtime inputs:** Every coordinate offset uses `BlockPos::checked_offset`, `is_in_bounds()`, and `World::contains_chunk(...)`, including at `i32::MIN` / `i32::MAX` and `MIN_Y` / `MAX_Y`.
- **Unloaded chunks & world Y bounds:** Calling `scheduled_update` at an unloaded chunk or `y` outside `MIN_Y..=MAX_Y` returns an empty `BehaviorOutcome`. Fluid spread, falling blocks, and redstone never write or schedule across unloaded chunk borders or outside `MIN_Y..=MAX_Y`. Wire at `MIN_Y` has no solid block below it and pops cleanly to `AIR`.
- **Unknown `BlockStateId` & custom registries:**
  - Treated as inert by `update_delay`/`scheduled_update`, non-replaceable by fluids, and non-conductive / non-supporting by redstone.
  - Conservatively treated as **support (`true`)** by falling blocks and **non-support (`false`)** by infinite-water checks.
- **Queue saturation:** `zc-sim::ScheduledQueue` caps at `MAX_SCHEDULED_UPDATES` (`65_536`). Callers bridging `BehaviorOutcome::schedule` into `Sim::schedule_update` should handle `Err(ScheduleError::QueueFull)` gracefully.

## 7. Testing

Total test suite: **39 tests** (`27` unchanged fluid/falling integration tests in `tests/behavior_tests.rs` + `11` redstone integration tests in `tests/redstone_tests.rs` + `1` crate doc-test in `src/lib.rs`), all passing.

Redstone integration tests in `crates/zc-behavior/tests/redstone_tests.rs`:
- `lever_straight_wire_line_exact_15_to_0_decay_and_lamp_toggle` — verifies exact `15..=0` decay across cells `1..=16`, lamp at cell 15 lights while lamp at cell 16 stays off, and toggling lever off depowers everything to 0 and unlights the lamp.
- `wire_t_junction_and_ring_reach_fixed_point_on_power_and_depower` — verifies T-junction powers and closed 4×4 wire ring reach stable fixed points (queue empties) on both power-on and power-off.
- `wire_grid_5x5_converges_on_power_and_depower` — verifies a dense 5×5 wire grid settles to exact Manhattan-decay powers and depowers cleanly to 0.
- `strong_power_through_solid_and_weak_power_no_chaining` — verifies lever -> stone -> wire (power 15), breaking lever wakes wire through stone via `neighbor_changed`, weak wire -> stone never powers far wire or lamp, and lit/unlit lamps are non-conductors.
- `torch_inverter_under_stone_and_directional_power_rules` — verifies torch on stone with lever-powered wire under the stone turns off and relights when power is removed, and verifies a lit torch powers adjacent wire to 15 but never powers the cell directly below it.
- `torch_feedback_oscillator_deterministic_2_tick_half_period_and_bounded` — verifies minimal self-inhibiting loop `T -> S -> W -> B -> T` toggles every 2 ticks (4-tick full cycle) over 40 ticks with bounded edits (`<= 1`) and bounded queue length (`<= 4`).
- `wire_pops_when_support_broken_and_stops_at_unloaded_chunk_border` — verifies breaking support pops wire to `AIR` and depowers downstream wire, non-full slab pops wire, unloaded chunk borders are never crossed, and out-of-bounds/extreme coordinates never panic.
- `lamp_lit_by_source_weak_wire_and_strong_solid_then_unlights` — verifies lamp lights from direct source, weak wire, and strongly powered solid, and unlights cleanly when each input is removed.
- `timing_priority_and_worst_case_schedule_bounds` — verifies 1-tick delay and `-5` priority for all redstone states, `-10 < -5 < 0` queue ordering, lever immutability, exact worst-case `18 <= 19` redstone schedules, and exact worst-case `25` deduplicated `neighbor_changed` schedules.
- `non_conductors_torch_above_lamp_min_y_pop_and_sand_support_drop` — verifies glass/leaves/slab non-conduction, lit torch above vs. below lamp, wire pop at `MIN_Y`, and wire popping when supporting sand falls away.
- `redstone_determinism_scripted_sequence_identical_edits_and_hash` — verifies identical edit streams and `world_hash()` across repeated scripted build/toggle/break sequences.

### Benchmark (`crates/zc-behavior/examples/bench_behavior.rs`)

Measured in `--release` on sandbox VM (`Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, Linux `6.12.105+ x86_64`, `rustc 1.100.1`), against labelled `zc-registry`/`zc-world` test doubles (mutating benches include per-iteration world reset):

| Operation | Ops | Total | Measured Latency |
|---|---|---|---|
| `fluid_step (4-way spread + reset)` | `500,000` | `89.922 ms` | `179.84 ns/op` |
| `fluid_step (stable ocean no-op)` | `500,000` | `29.777 ms` | `59.55 ns/op` |
| `falling_step (1-cell fall + reset)` | `500,000` | `182.890 ms` | `365.78 ns/op` |
| `redstone_wire_line_settle (16-cell + lamp + reset)` | `50,000` | `523.613 ms` | `10,472.26 ns/settle` |

## 8. Known Limits and Extension Points

- **Deferred redstone devices:** TNT, pistons, repeaters, buttons, pressure plates, observers, comparators, and command blocks are deferred to R6b2+ / `zc-commands`.
- **No block orientation in v1:** Levers have no wall/floor facing (`LEVER_ON` powers all 6 directions); redstone torches always inspect `pos + Down` as their support/inhibition block.
- **No torch/lever support pop in v1:** Only wire support is enforced; torch and lever support pop wait for directional attachment states.
- **No wire step-up/step-down diagonals:** v1 wire connects across the 6 cardinal neighbors only.
- **No torch burnout:** Self-inhibiting torch oscillators run deterministically at their natural cadence, bounded by the composition root's per-tick update budget (`8,192` in `viewer.rs`).
- **No slope-seeking shortest-path fluid flow or item drops:** Unchanged from R6a.

## 9. Versioning

- **Breaking changes:** Changing tick delays (`WATER_TICK_DELAY`, `LAVA_TICK_DELAY`, `FALLING_TICK_DELAY`, `REDSTONE_TICK_DELAY`), priority ordering (`PRIORITY_FALLING < PRIORITY_REDSTONE < PRIORITY_FLUID`), `NEIGHBOR_ORDER`, `HORIZONTAL_DIRECTIONS`, fluid/falling/redstone rules, or public struct fields/signatures.
- **On-disk/wire formats:** None defined by `zc-behavior`.
