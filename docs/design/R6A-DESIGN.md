# R6a Design Note: `zc-behavior` (Fluid Flow + Falling Blocks)

## 1. Scope & Crate Boundary

`zc-behavior` implements deterministic block-behavior rules for ZaCraftntion's R6a substage:
- **Fluid flow**: water and lava level propagation, falling columns, drying/decay, infinite water, and water/lava solidification.
- **Falling blocks**: gravity steps for `zc:sand` and `zc:gravel`, pass-through replacement (air, fluids, torches), and solid/slab/lantern support.

Out of scope for R6a (deferred to R6b+): redstone power, TNT ignition/explosions, pistons, item drops when sand crushes torches, waterlogging, and random-tick plant growth.

### Why `zc-behavior` Does Not Depend on `zc-sim`

Although `docs/ARCHITECTURE.md` originally placed `zc-behavior` below `zc-sim`, R6a decouples them cleanly:
- `zc-sim` owns the `ScheduledQueue` and fixed-tick player loop.
- `zc-behavior` depends **only** on `zc-registry` and `zc-world`. It borrows `&mut World` and `&Registry` per call and returns a bounded `BehaviorOutcome { edits, schedule }`.
- The composition root (`zc-game` / viewer) drains due entries from `Sim::take_due_updates`, calls `BehaviorEngine::scheduled_update`, re-enqueues returned `ScheduleRequest`s into `Sim::schedule_update`, and feeds committed `BehaviorEdit`s to `zc-lighting` and `World::consume_dirty()` to `zc-meshing`.

This keeps `zc-behavior` free of player/physics/RNG coupling, makes unit testing self-contained, and lets future subsystems (commands, redstone, replay) invoke behavior rules directly.

## 2. Core Data Types & Priority Contract

```rust
pub struct BehaviorEdit {
    pub pos: BlockPos,
    pub old_state: BlockStateId,
    pub new_state: BlockStateId,
}

pub struct ScheduleRequest {
    pub pos: BlockPos,
    pub delay_ticks: u64,
    pub priority: i8,
}

pub struct BehaviorOutcome {
    pub edits: Vec<BehaviorEdit>,
    pub schedule: Vec<ScheduleRequest>,
}
```

### Priority Numbers (Matching `zc-sim`'s Min-Heap Contract)

Per `docs/guides/zc-sim.md`, `ScheduledQueue` uses `BinaryHeap<Reverse<ScheduledUpdate>>` ordered by `(due_tick, priority, sequence, pos)`. Lower `i8` priority values execute **first** on the same `due_tick`:

| Constant | Value | Meaning |
|---|---|---|
| `PRIORITY_FALLING` | `-10` | Falling sand/gravel executes before fluid updates on the same tick |
| `PRIORITY_FLUID` | `0` | Water and lava updates |

Leaving a 10-step gap around `0` reserves room for future R6b priorities (e.g., redstone repeaters/pistons) without renumbering R6a.

### Tick Delays

| Block Category | Delay (ticks @ 20 TPS) | Real Time |
|---|---|---|
| Falling (`zc:sand`, `zc:gravel`) | `2` | 0.10 s |
| Water (source + levels 7..=1) | `5` | 0.25 s |
| Lava (source + levels 3..=1) | `15` | 0.75 s |
| All other blocks | `None` | — |

## 3. Neighbor Order & Determinism

- **6-neighbor order (`NEIGHBOR_ORDER`)**: `[Up, Down, South, North, East, West]`, identical to `zc_world::Direction::ALL`.
- **Horizontal spread order (`HORIZONTAL_DIRECTIONS`)**: `[South, North, East, West]`, the horizontal subsequence of `Direction::ALL`.
- **No `HashMap`/`HashSet`**, **no floating-point math**, **no wall clock**.
- **Deduplication**: `BehaviorOutcome::schedule` deduplicates by `pos` using a linear scan (bounded by `MAX_SCHEDULES_PER_UPDATE = 19`), preserving first-seen deterministic order and retaining the minimum `(delay_ticks, priority)` if the same cell is requested twice.

## 4. Fluid Rules & Resolution of the Lava Level Scale Gap

### Guide Gap Identified

`docs/guides/zc-registry.md` and the R6a brief state:
- Source level = `8` for both water and lava (`FLUID_SOURCE_LEVEL = 8`).
- Water flowing states exist at levels `7, 6, 5, 4, 3, 2, 1` (decay 1/cell, reach 7).
- Lava flowing states exist at levels `3, 2, 1` (`LAVA_LEVEL_3`, `LAVA_LEVEL_2`, `LAVA_LEVEL_1`), while also mentioning "lava decay 2" and requiring lava to spread through "levels 3, 2, 1 then stop".

Literal subtraction `level - 2` on `8` yields `6`, which has no `BlockStateId` in `zc-registry` (`fluid_state(FluidKind::Lava, 6) == None`), and `3 - 2 = 1` would skip `LAVA_LEVEL_2`.

### Resolution

`zc-registry`'s lava levels `3, 2, 1` encode the 3 compressed flowing steps of a decay-2 fluid (corresponding to `6, 4, 2` on an 8-step scale). Therefore, `next_horizontal_level(kind, level)` maps:
- **Water**: `level.saturating_sub(1)` (`8 → 7 → 6 → 5 → 4 → 3 → 2 → 1 → 0`, reach 7 cells).
- **Lava**: `8 → 3`, `3 → 2`, `2 → 1`, `1 | 0 → 0` (reach 3 cells, exact sequence `3, 2, 1`, then stop).

Falling-column level is `7` for water (`WATER_FALLING_LEVEL`) and `3` for lava (`LAVA_FALLING_LEVEL`).

### Step-by-Step Fluid Algorithm

On `scheduled_update(world, registry, pos, _tick)` when `pos` holds a fluid of `(kind, level)`:

1. **Level recomputation (flowing only; sources never decay):**
   - If `pos + Up` is in-bounds, loaded, and holds the **same** `FluidKind`: `desired = max(level, falling_level(kind))` (Wait: a flowing cell can never exceed `falling_level`, so `desired = falling_level(kind)`).
   - Else `desired = max` of `next_horizontal_level(kind, n_level)` over loaded in-bounds horizontal neighbors of the same `FluidKind` (`0` if none).
   - **Infinite water** (`kind == Water` and `config.infinite_water`): if `>= 2` horizontal neighbors are water sources (`level == 8`) AND `pos + Down` is in-bounds, loaded, and either a solid support (`has_collision && render_layer != Fluid`) or a water source, then `desired = 8`.
   - If `desired == 0`: write `AIR` at `pos`, record edit, schedule eligible 6-neighbors of `pos`, and **return** (dried cell does not spread).
   - If `desired != level`: write `fluid_state(kind, desired)`, record edit, schedule `pos` and its eligible 6-neighbors.
     - **No back-splash on decay**: if `desired < level`, return after scheduling (do not spread on the same tick it decayed). This prevents a draining cell from splashing water back into a just-removed source while still guaranteeing termination and allowing stabilized cells to spread on their next tick.

2. **Spread (only if still fluid and not decaying):**
   - Inspect `below = pos + Down` (must be in-bounds and loaded):
     - **Air**: write `falling_level(kind)` at `below`, record edit, schedule `below`, return (no horizontal spread).
     - **Same-kind flowing fluid** (`below_level < 8`): if `below_level < falling_level(kind)`, upgrade `below` to `falling_level(kind)`, record edit, schedule `below`; either way **return** (falling column does not spread horizontally mid-air).
     - **Other fluid**: run water/lava interaction at `below`, write solid (`STONE` or `COBBLESTONE`), record edit, schedule eligible 6-neighbors of `below` (which includes `pos`, so `pos` will re-run and spread over the new stone on its next tick), return.
     - **Same-kind source** (`below_level == 8`) or **solid / non-replaceable** (stone, slab, torch, lantern, etc.) or **out of Y bounds**: proceed to horizontal spread.
   - **Horizontal spread** (`spread = next_horizontal_level(kind, current_level)`):
     - If `spread == 0`, done.
     - For `dir` in `[South, North, East, West]`:
       - If `target` is out of Y bounds or in an unloaded chunk, skip (flow stops cleanly at loaded borders).
       - If `target` is `AIR` or same-kind fluid with `target_level < spread`: write `fluid_state(kind, spread)`, record edit, schedule `target`.
       - If `target` is the other fluid: write interaction solid (`STONE` for water→lava source or lava→any water; `COBBLESTONE` for water→flowing lava), record edit, schedule eligible 6-neighbors of `target`.
       - Otherwise (solid, torch, slab, lantern): skip.

### Stability & Termination Guarantees

- **Ocean / lava lake stability**: a source surrounded by sources has `desired` skipped (never decays), `below` is either same-kind source or solid, and all 4 horizontal neighbors are level 8 (`not < spread`), producing **0 edits and 0 schedules** (zero heap allocations).
- **Drying termination**: in any finite disconnected fluid region with no sources, the highest non-empty Y layer has no fluid above it, so its global maximum level strictly decreases on each scheduled wave until that layer empties to air; by induction top-down, the entire column and puddle dry completely.

## 5. Falling-Block Rules

On `scheduled_update` when `pos` holds `zc:sand` or `zc:gravel`:
1. Check `below = pos + Down`. If `checked_offset` overflows, `!below.is_in_bounds()`, or `!world.contains_chunk(below.chunk_pos())`, return an empty outcome (no edits, no schedules).
2. Check support: `is_falling_support(state, registry)` is `true` iff `!state.is_air()` and `registry.get(state)` has `has_collision && render_layer != RenderLayer::Fluid` (unknown states conservatively return `true`).
   - Pass-through (`false`): `AIR`, all water/lava states, `TORCH`.
   - Support (`true`): full cubes, `OAK_SLAB_BOTTOM`, `OAK_SLAB_TOP`, `LANTERN`.
3. **If pass-through (falls 1 cell)**:
   - Write `AIR` at `pos` (edit 1) and `falling_state` at `below` (edit 2).
   - Schedule `below` (delay 2, `PRIORITY_FALLING`).
   - Schedule eligible neighbors of `pos` (wakes stacked sand/gravel above and adjacent fluids) and eligible neighbors of `below` (wakes fluids adjacent to an overwritten fluid cell).
4. **If supported (lands)**:
   - Zero edits.
   - Schedule eligible 6-neighbors of `pos` (so adjacent fluids react).

## 6. Per-Call Outcome Bounds

- **`MAX_EDITS_PER_UPDATE = 5`**:
  - Falling step: at most `2` edits (clear `pos`, write `below`).
  - Fluid step: at most `1` edit at `pos` (level increase / infinite water) + at most `4` horizontal spread/interaction edits = `5`.
- **`MAX_SCHEDULES_PER_UPDATE = 19`**:
  - `neighbor_changed`: at most `7` (`pos` + 6 neighbors).
  - Falling step: `below` (1) + up to 5 other neighbors of `pos` + up to 5 other neighbors of `below` = at most `11`.
  - Fluid step worst case: `pos` increases level in step 1 (scheduling `pos` + `pos±Y` + 4 horizontal neighbors) AND all 4 horizontal neighbors are the opposite fluid turning into solid (so those 4 cells themselves are NOT scheduled, while their 6-neighbors are):
    - `pos` (1) + `pos±Y` (2) + 4×(`pos+d±Y`) (8) + 4 outer tips `pos+2d` (4) + 4 horizontal diagonals (4) = **`19`** unique cells.

Both bounds are enforced by tests and documented in `docs/guides/zc-behavior.md`.
