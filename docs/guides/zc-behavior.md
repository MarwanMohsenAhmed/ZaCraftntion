# Library Guide: `zc-behavior`

## 1. Purpose and Non-Goals

`zc-behavior` owns deterministic, single-step block-behavior rules for ZaCraftntion (R6a substage):
- **Fluid flow**: water and lava level propagation, falling columns, source-removal decay/drying, infinite-water source creation, and water/lava solidification (`OBSIDIAN` / `COBBLESTONE` / `STONE`).
- **Falling blocks**: gravity steps for `zc:sand` and `zc:gravel`, pass-through overwriting (air, fluid, torch), solid/slab/lantern support, and neighbor wakeups.
- **Neighbor-change scheduling helper**: `BehaviorEngine::neighbor_changed` produces deterministic `ScheduleRequest`s for an edited cell and its 6 cardinal neighbors.

`zc-behavior` deliberately does **not** own:
- World storage, chunk loading, heightmaps, or dirty-section storage (`zc-world`).
- The scheduled-update priority queue, fixed-tick loop, or player simulation (`zc-sim`).
- Lighting propagation or relighting after block edits (`zc-lighting` — called by the composition root for every `BehaviorEdit`).
- Meshing, rendering, or GPU buffers (`zc-meshing`, `zc-render`).
- Redstone, TNT, pistons, item drops, waterlogging, or random-tick plant growth (deferred to R6b+ / `zc-entities`).

## 2. Dependencies

- Internal crate dependencies:
  - `zc-registry` — reads `BlockStateId`, `BlockDef`, `RenderLayer`, `Registry`, and `builtin::{AIR, STONE, COBBLESTONE, OBSIDIAN, SAND, GRAVEL, FLUID_SOURCE_LEVEL, FluidKind, fluid_kind, fluid_level, fluid_state, is_fluid_source}`.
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
  - `PRIORITY_FALLING = -10` runs **before** `PRIORITY_FLUID = 0` on the same `due_tick`.
- **Tick delays (20 TPS):**
  - Falling blocks (`zc:sand`, `zc:gravel`): `FALLING_TICK_DELAY = 2` ticks (0.10 s).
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
  - Replaceable targets for fluids: `AIR`, same-kind fluid of lower level, or the opposite fluid. Fluids never replace solid blocks, torches, slabs, lanterns, leaves, or glass.
  - Ocean/lake stability: a source surrounded by sources produces zero edits and zero schedule requests.
- **Falling-block rules:**
  - `zc:sand` and `zc:gravel` fall 1 cell per 2-tick step when `pos + Down` is in-bounds, loaded, and not a support (`AIR`, any fluid, or `TORCH`). Overwritten fluid/torch cells produce no drops in R6a.
  - Support = any block with `def.has_collision && def.render_layer != RenderLayer::Fluid` (full cubes, `OAK_SLAB_BOTTOM`, `OAK_SLAB_TOP`, `LANTERN`), plus unknown `BlockStateId`s conservatively.
  - Falling checks `registry.contains_id(falling_state)` before mutating `pos` so a custom registry missing `SAND`/`GRAVEL` never clears the source cell in place.
  - Falling schedules `below`, eligible 6-neighbors of vacated `pos`, and fluid 6-neighbors of `below`.
  - Landing produces zero edits and schedules fluid 6-neighbors of `pos` (without re-waking stacked landed sand/gravel).
- **World borders & unloaded chunks:** Never writes into unloaded chunks or outside `MIN_Y..=MAX_Y`. Flow and falling stop cleanly at loaded borders without panicking.
- **Determinism:** No `HashMap`/`HashSet`, no wall clock, no floating-point math. Identical world + call sequence produces identical `BehaviorOutcome`s and `World::world_hash()`.
- **Bounded output per call:**
  - `outcome.edits.len() <= MAX_EDITS_PER_UPDATE` (`5`).
  - `outcome.schedule.len() <= MAX_SCHEDULES_PER_UPDATE` (`19`), deduplicated by `pos`.
  - `neighbor_changed(...).len() <= MAX_SCHEDULES_PER_NEIGHBOR_CHANGE` (`7`).

## 4. Public API Reference

### Constants

```rust
pub const WATER_TICK_DELAY: u64 = 5;
pub const LAVA_TICK_DELAY: u64 = 15;
pub const FALLING_TICK_DELAY: u64 = 2;
pub const WATER_DECAY: u8 = 1;
pub const LAVA_DECAY: u8 = 2;
pub const WATER_FALLING_LEVEL: u8 = 7;
pub const LAVA_FALLING_LEVEL: u8 = 3;
pub const PRIORITY_FALLING: i8 = -10;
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
pub const MAX_SCHEDULES_PER_NEIGHBOR_CHANGE: usize = 7;
```

### Free Functions

```rust
#[must_use] pub const fn is_falling_block(state: BlockStateId) -> bool;
#[must_use] pub const fn update_delay(state: BlockStateId) -> Option<u64>;
#[must_use] pub const fn update_priority(state: BlockStateId) -> Option<i8>;
#[must_use] pub const fn falling_level(kind: FluidKind) -> u8;
#[must_use] pub const fn next_horizontal_level(kind: FluidKind, level: u8) -> u8;
```
- **Complexity:** O(1), `const fn`, zero allocations, never panics. Out-of-range levels passed to `next_horizontal_level` return `0`.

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
- **Complexity:** `scheduled_update` and `neighbor_changed` are O(1) bounded (fixed small constant neighbor reads/writes, at most 5 edits and 19 deduplicated schedule requests). Never panics on any world content or coordinates.

### Viewer / Composition Root Wiring Example

```rust
// Conceptual composition-root loop (zc-game / viewer) bridging zc-sim, zc-behavior,
// zc-lighting, and zc-meshing. Matches viewer.rs's per-tick budget cap (8,192 updates)
// so large fluid cascades cannot stall a single tick.
fn step_simulation_tick(
    sim: &mut zc_sim::Sim,
    behavior: &mut zc_behavior::BehaviorEngine,
    world: &mut zc_world::World,
    registry: &zc_registry::Registry,
    input: &zc_sim::InputFrame,
    due_buf: &mut Vec<zc_sim::ScheduledUpdate>,
) {
    // 1. Run player physics + break/place edits for this tick.
    let report = sim.step(world, registry, input);
    for edit in &report.edits {
        // Relight player edits (either here or batched after all ticks in the frame).
        for req in behavior.neighbor_changed(world, edit.pos) {
            let _ = sim.schedule_update(req.pos, req.delay_ticks, req.priority);
        }
    }

    // 2. Drain due scheduled updates from zc-sim up to a per-tick budget.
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
                // Defer excess due updates to the next tick.
                let _ = sim.schedule_update(item.pos, 1, item.priority);
                continue;
            }
            budget -= 1;
            let outcome = behavior.scheduled_update(world, registry, item.pos, current_tick);
            for req in &outcome.schedule {
                let _ = sim.schedule_update(req.pos, req.delay_ticks, req.priority);
            }
            for edit in &outcome.edits {
                // Relight committed behavior edits via zc-lighting:
                // lighting.on_block_changed(world, registry, edit.pos, edit.old_state, edit.new_state);
                let _ = (edit.pos, edit.old_state, edit.new_state);
            }
        }
    }

    // 3. After all ticks in the frame, consume dirty sections for zc-meshing / zc-render.
    let _dirty_sections = world.consume_dirty();
}
```

## 5. Data Layout and Memory

Measured and test-pinned sizes on `x86_64` Linux (`rustc 1.100.1`):
- `BehaviorEdit`: **16 bytes** (`BlockPos` 12 B + 2 × `BlockStateId` 4 B).
- `ScheduleRequest`: **24 bytes** (`u64` 8 B + `BlockPos` 12 B + `i8` 1 B + 3 B padding).
- `BehaviorConfig`: **32 bytes** (`3 × u64` + `bool` + 7 B padding).
- `BehaviorEngine`: **32 bytes** (wraps `BehaviorConfig`).
- **Hot-path allocation behaviour:** No-op updates (inert blocks, stable ocean/lava lake sources, unloaded chunks, out-of-bounds Y) return `BehaviorOutcome::default()` with **zero heap allocations**. Active updates allocate small bounded `Vec`s (`<= 5` edits, `<= 19` schedule requests).

## 6. Errors and Edge Cases

- **No panics on runtime inputs:** Every coordinate offset uses `BlockPos::checked_offset`, `is_in_bounds()`, and `World::contains_chunk(...)`, including at `i32::MIN` / `i32::MAX` and `MIN_Y` / `MAX_Y`.
- **Unloaded chunks & world Y bounds:** Calling `scheduled_update` at an unloaded chunk or `y` outside `MIN_Y..=MAX_Y` returns an empty `BehaviorOutcome`. Fluid spread and falling blocks never write across unloaded chunk borders or below `MIN_Y`.
- **Unknown `BlockStateId` & custom registries:**
  - Treated as inert by `update_delay`/`scheduled_update` and non-replaceable by fluids.
  - Conservatively treated as **support (`true`)** by falling blocks (never overwritten) and **non-support (`false`)** by infinite-water checks (never fabricates water sources over unknown blocks).
  - If a custom `Registry` does not contain `SAND` or `GRAVEL`, `step_falling` exits without clearing `pos` so blocks are never lost.
- **Queue saturation:** `zc-sim::ScheduledQueue` caps at `MAX_SCHEDULED_UPDATES` (`65_536`). Callers bridging `BehaviorOutcome::schedule` into `Sim::schedule_update` should handle `Err(ScheduleError::QueueFull)` gracefully (e.g., drop or defer excess requests).

## 7. Testing

Integration test suite in `crates/zc-behavior/tests/behavior_tests.rs` (27 integration tests + 1 crate doc-test = 28 total, all passing):
- `water_flat_floor_exact_level_map_and_7_cell_reach` — verifies exact 7-cell Manhattan diamond levels `8, 7..=1, 0`.
- `water_poured_off_ledge_falls_as_column_and_spreads_at_bottom` — verifies level-7 falling column, zero mid-air horizontal spread, and bottom spread `6..=1`.
- `water_source_removed_decays_and_dries_completely` — verifies complete drying of both a falling column and bottom puddle when the source is removed.
- `infinite_water_two_sources_over_solid_and_over_source` — verifies infinite water over solid floor and over water source, and confirms lava does not form infinite sources.
- `lava_spreads_slower_and_shorter_levels_3_2_1_then_stop` — verifies 15-tick delay and exact 3-cell reach (`3, 2, 1`, then stop).
- `water_lava_interactions_stone_and_cobblestone` — verifies horizontal and downward water→lava source (`OBSIDIAN`), water→flowing lava (`COBBLESTONE`), source lava→water horizontally (`OBSIDIAN`), and downward lava→water (`STONE`).
- `source_ocean_and_lava_lake_stable_zero_edits` — verifies repeated scheduling of 5×5×2 water ocean and 5×5×2 lava lake produces zero edits and zero schedules.
- `flow_stops_at_unloaded_chunk_border_without_writing_or_panicking` — verifies unloaded border containment and out-of-bounds Y safety.
- `fluids_do_not_replace_solid_torch_slab_or_lantern` — verifies fluids never overwrite solid blocks, torches, slabs, or lanterns.
- `sand_column_drops_one_cell_per_step_and_lands_stacked` — verifies 1-cell-per-2-tick cascade and clean stacked landing without re-scheduling loops.
- `sand_falls_through_water_and_torch_and_rests_on_floor` — verifies sand overwrites water and torch and lands on stone.
- `gravel_on_bottom_slab_and_lantern_rests_above_and_bounds_safe` — verifies gravel rests above `OAK_SLAB_BOTTOM` and `LANTERN`, stays put at `MIN_Y` / unloaded chunk, and wakes adjacent fluids on landing.
- `priority_falling_executes_before_fluid_on_same_tick` — verifies `PRIORITY_FALLING < PRIORITY_FLUID` ordering.
- `neighbor_changed_returns_deterministic_bounded_requests` — verifies `NEIGHBOR_ORDER`, inert filtering, and bound `<= 7`.
- `determinism_scripted_sequence_identical_edits_and_world_hash` — verifies compound multi-tick script produces identical edit lists and `world_hash()` across runs.
- `outcome_bounds_never_exceeded_even_in_worst_case` — verifies exact worst-case `5` edits, `19` unique deduplicated schedules, and no duplicate positions.
- `type_sizes_and_api_helpers` — pins `size_of` and helper functions/custom `BehaviorConfig`.
- `water_channel_dries_completely_and_partial_decay_re_spreads` — verifies full 7-cell channel drying and partial decay re-spreading when a second source remains.
- `regression_falling_block_not_deleted_on_custom_registry_missing_state` — verifies `step_falling` does not clear `SAND` when a custom registry lacks `SAND`.
- `regression_schedule_request_for_is_const_fn` — verifies `BehaviorEngine::schedule_request_for` evaluates in a `const` context.
- `regression_next_horizontal_level_out_of_range_returns_zero` — verifies out-of-range water and lava levels return `0`.
- `exhaustive_water_lava_interaction_matrix_all_directions` — verifies all source/flowing water/lava interactions (`OBSIDIAN`, `COBBLESTONE`, `STONE`) across all 4 horizontal directions, downward, upward wakeup via `neighbor_changed`, and level-1 reach limit.
- `owner_correction_obsidian_cobblestone_stone_interactions` — verifies all 5 owner-specified water/lava solidification rules (`OBSIDIAN`, `COBBLESTONE`, `STONE`).
- `infinite_water_edge_cases_and_config_toggle` — verifies 2×2 diagonal pool, false-positive guards (air, flowing water, lava, torch, `MIN_Y`), and `infinite_water: false`.
- `fluid_flow_non_replaceable_blocks_chunk_seams_and_y_edges` — verifies leaves/glass/top-slab non-replaceability, positive/negative chunk seams, lava drying, and `MIN_Y`/`MAX_Y` edges.
- `falling_blocks_slab_top_support_removed_mid_fall_and_out_of_order_column` — verifies landing on `OAK_SLAB_TOP`, support removal mid-fall, and out-of-order stacked column scheduling.
- `adversarial_checkerboard_fluids_full_chunk_ocean_and_extreme_coords` — verifies 16×16 water/lava checkerboard termination and determinism, 16×16×2 ocean stability, and `i32::MIN`/`i32::MAX` overflow safety.
- Crate-level doc-test in `src/lib.rs` — exercises `update_delay` and `BehaviorEngine::scheduled_update`.

### Benchmark (`crates/zc-behavior/examples/bench_behavior.rs`)

Measured in `--release` on sandbox VM (`Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, Linux `6.12.105+ x86_64`, `rustc 1.100.1`), against labelled `zc-registry`/`zc-world` test doubles (`500,000` ops each; mutating benches include per-iteration world reset):

| Operation | Ops | Total | Measured Latency |
|---|---|---|---|
| `fluid_step (4-way spread + reset)` | `500,000` | `190.199 ms` | `380.40 ns/op` |
| `fluid_step (stable ocean no-op)` | `500,000` | `79.789 ms` | `159.58 ns/op` |
| `falling_step (1-cell fall + reset)` | `500,000` | `328.839 ms` | `657.68 ns/op` |

## 8. Known Limits and Extension Points

- **No redstone, TNT, or pistons:** Deferred to R6b. `BehaviorEngine::scheduled_update` dispatches by `BlockStateId`, making R6b handlers additive.
- **No slope-seeking shortest-path fluid flow:** Fluids spread symmetrically in `HORIZONTAL_DIRECTIONS` rather than running a 4-block drop-off BFS.
- **No item drops on torch crushing:** Falling sand/gravel overwrites torches cleanly; item drops hook in when `zc-entities` lands.
- **No waterlogging or custom-registry fluids:** Fluid classification uses `zc_registry::builtin::fluid_kind/fluid_level/fluid_state` exclusively.
- **No `zc-sim` coupling:** `ScheduleRequest` mirrors `zc-sim::ScheduledQueue::schedule` arguments verbatim; future `zc-commands` or `zc-replay` callers can share the same contract.

## 9. Versioning

- **Breaking changes:** Changing `WATER_TICK_DELAY`, `LAVA_TICK_DELAY`, `FALLING_TICK_DELAY`, `PRIORITY_FALLING`/`PRIORITY_FLUID` ordering, `NEIGHBOR_ORDER`, `HORIZONTAL_DIRECTIONS`, fluid level/interaction rules, falling support predicate, or public struct fields/signatures.
- **On-disk/wire formats:** None defined by `zc-behavior`.
