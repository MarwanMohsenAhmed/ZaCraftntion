# Library Guide: `zc-behavior`

## 1. Purpose and Non-Goals

`zc-behavior` owns deterministic, single-step block-behavior rules for ZaCraftntion (R6a + R6b1 + R6b2):
- **Fluid flow**: water and lava level propagation, falling columns, source-removal decay/drying, infinite-water source creation, and water/lava solidification (`OBSIDIAN` / `COBBLESTONE` / `STONE`).
- **Falling blocks**: gravity steps for `zc:sand` and `zc:gravel`, pass-through overwriting (air, fluid, torch, non-colliding redstone), solid/slab/lantern support, and neighbor wakeups.
- **Redstone core (R6b1)**: lever and lit-torch power sources (level `15`), wire power decay (`15..=0`), strong power through opaque full-cube solids, powered wire lighting adjacent lamps directly without chaining, redstone torch inversion reading the block below, wire support pop to air, 1-tick updates at priority `-5`, deterministic convergence, and bounded oscillation.
- **TNT explosions (R6b2)**: priming on power (reusing R6b1 lamp power queries), exact 80-tick fuse at priority `0`, deterministic radius-4 sphere crater (`dx^2 + dy^2 + dz^2 <= 16`, ascending YZX scan), hardness rules (`[0, 50)` destroyed; bedrock/obsidian/fluids survive), deterministic chain priming (`10 + hash(pos) % 21` ticks, no RNG state), cancel on break, unloaded-border clipping, and bounded deduplicated wakeups.
- **Pistons (R6b2)**: normal and sticky pistons (`58..=81`) and heads (`82..=87`), powered like a lamp except power arriving through the piston's own head cell does not count, 2-tick delay at priority `-4`, atomic push up to 12 movable blocks, immovable/poppable rules, sticky pull on retract, and neighbor wakeups.
- **Neighbor-change scheduling helper**: `BehaviorEngine::neighbor_changed` produces deterministic, deduplicated `ScheduleRequest`s for an edited cell, its 6 cardinal neighbors, and reactive redstone/TNT/piston cells reachable through adjacent solid conductors.

`zc-behavior` deliberately does **not** own:
- World storage, chunk loading, heightmaps, or dirty-section storage (`zc-world`).
- The scheduled-update priority queue, fixed-tick loop, or player simulation (`zc-sim`).
- Lighting propagation or relighting after block edits (`zc-lighting` — called by the composition root for every `BehaviorEdit`).
- Meshing, rendering, or GPU buffers (`zc-meshing`, `zc-render`).
- Repeaters, buttons, pressure plates, observers, comparators, command blocks, entity knockback/damage, item drops, waterlogging, or random-tick plant growth (deferred to later stages).

## 2. Dependencies

- Internal crate dependencies:
  - `zc-registry` — reads `BlockStateId`, `BlockDef`, `RenderLayer`, `Registry`, and `builtin::{AIR, STONE, COBBLESTONE, OBSIDIAN, BEDROCK, SAND, GRAVEL, TORCH, FLUID_SOURCE_LEVEL, FluidKind, fluid_kind, fluid_level, fluid_state, is_fluid_source, REDSTONE_WIRE_0, REDSTONE_WIRE_15, REDSTONE_TORCH, REDSTONE_TORCH_OFF, LEVER_OFF, LEVER_ON, REDSTONE_LAMP, REDSTONE_LAMP_LIT, TNT, TNT_PRIMED, redstone_wire_power, redstone_wire_state, is_redstone_wire, piston_state, is_piston_base, piston_facing, piston_is_sticky, piston_is_extended, piston_head_state, is_piston_head}`.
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
  - `PRIORITY_FALLING (-10) < PRIORITY_TNT_PRIME (-6) < PRIORITY_REDSTONE (-5) < PRIORITY_PISTON (-4) < PRIORITY_FLUID (0) == PRIORITY_TNT_EXPLOSION (0)`.
- **Tick delays (20 TPS):**
  - Falling blocks (`zc:sand`, `zc:gravel`): `FALLING_TICK_DELAY = 2` ticks (0.10 s).
  - Redstone (`wire`, `torch`, `lever`, `lamp`) and unprimed `TNT`: `REDSTONE_TICK_DELAY = 1` tick (0.05 s).
  - Piston bases (`58..=81`): `PISTON_TICK_DELAY = 2` ticks (0.10 s).
  - Primed `TNT_PRIMED` explosion: `TNT_FUSE_TICKS = 80` ticks (4.0 s) on power prime, or `10..=30` ticks on chain prime. `update_delay(TNT_PRIMED)` returns `None` so neighbor changes never reset or double-schedule an active fuse.
  - Water (source + levels `7..=1`): `WATER_TICK_DELAY = 5` ticks (0.25 s).
  - Lava (source + levels `3..=1`): `LAVA_TICK_DELAY = 15` ticks (0.75 s).
  - Piston heads (`82..=87`) and all other blocks: `None`.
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
  - Support = any block with `def.has_collision && def.render_layer != RenderLayer::Fluid` (full cubes, `OAK_SLAB_BOTTOM`, `OAK_SLAB_TOP`, `LANTERN`, pistons), plus unknown `BlockStateId`s conservatively.
  - Falling checks `registry.contains_id(falling_state)` before mutating `pos` so a custom registry missing `SAND`/`GRAVEL` never clears the source cell in place.
  - Falling schedules `below`, eligible 6-neighbors of vacated `pos` (including any redstone wire resting above `pos`, which then pops), fluid and reactive redstone/TNT/piston 6-neighbors of `below` (without re-waking landed neighbor falling blocks), plus distance-2 conductor-bridged wakeups when `below` previously held `LEVER_ON`, lit `REDSTONE_TORCH`, or powered wire.
  - Landing produces zero edits and schedules fluid 6-neighbors of `pos` (without re-waking stacked landed sand/gravel).
- **Redstone v1 power model (pinned R6b1, reused by R6b2):**
  - **Sources:** `LEVER_ON` emits power `15` in all 6 cardinal directions. Lit `REDSTONE_TORCH` emits power `15` in all directions **except** `Down` (`Up, South, North, East, West`). `LEVER_OFF` and `REDSTONE_TORCH_OFF` emit `0`.
  - **Conductors:** `is_redstone_conductor(state, registry)` is `true` iff `state` is not `AIR`, not a redstone lamp, not `TNT_PRIMED`, not a piston base or piston head, and its `BlockDef` has `is_full_cube() && has_collision && render_layer == RenderLayer::Opaque`. Glass (`Translucent`), leaves (`Cutout`), slabs, torches, lanterns, fluids, redstone blocks, pistons, and unknown states are non-conductors.
  - **Strongly powered solid:** A loaded, in-bounds conductor `S` with at least one loaded, in-bounds cardinal neighbor `N = S + dir` that is a source powering `S` (`LEVER_ON`, or lit `REDSTONE_TORCH` with `dir != Up`). Strong power does not chain through solids.
  - **Weakly powered solid:** A loaded, in-bounds conductor `S` with at least one loaded, in-bounds cardinal neighbor holding wire with `power > 0`. Weak power never feeds another wire, lamp, TNT, or piston through `S`; it only inhibits a redstone torch directly above `S`.
  - **Wire power formula (`compute_wire_power`):**
    $$P_{\text{wire}}(p) = \max_{d \in \text{NEIGHBOR\_ORDER}} \begin{cases} 15 & \text{if } p+d \text{ is a source powering } p \text{ or a strongly powered solid} \\ \max(0, P_{\text{wire}}(p+d) - 1) & \text{if } p+d \text{ is a redstone wire} \\ 0 & \text{otherwise} \end{cases}$$
  - **Wire support:** On update, a wire with no solid full-cube block (`is_full_cube() && has_collision && render_layer != Fluid`) directly below it pops to `AIR` (no drops in v1) and wakes its neighborhood.
  - **Redstone lamp:** Swaps `REDSTONE_LAMP <-> REDSTONE_LAMP_LIT` when any loaded, in-bounds cardinal neighbor is a source powering the lamp, a wire with `power > 0`, or a strongly powered solid. Lamps are non-conductors and never chain power.
  - **Redstone torch inverter:** Turns `REDSTONE_TORCH_OFF` iff `pos + Down` is a powered wire (`power > 0`), a source powering `pos` (`LEVER_ON` or lit `REDSTONE_TORCH`), a strongly powered solid, or a weakly powered solid; otherwise turns `REDSTONE_TORCH` (lit).
  - **Lever:** Never changes state in `zc-behavior` (player right-click toggles levers in `zc-sim`). On `scheduled_update`, a lever emits 0 edits and wakes its direct and conductor-bridged reactive neighbors.
- **TNT rules (pinned R6b2 v1):**
  - **Priming:** Unprimed `TNT` adjacent to power (`is_tnt_powered`, reusing `is_lamp_powered`) becomes `TNT_PRIMED` and schedules its explosion after `TNT_FUSE_TICKS = 80` ticks (4 s) at `PRIORITY_TNT_EXPLOSION = 0`. Unprimed `TNT` runs at `PRIORITY_TNT_PRIME = -6` (before `PRIORITY_REDSTONE = -5`) so an adjacent lever/wire due on the same tick sees `TNT_PRIMED` and never schedules a duplicate early update.
  - **Primed invariance & cancel:** `update_delay(TNT_PRIMED)` is `None`; primed TNT ignores further power. Breaking `TNT_PRIMED` before its due tick cancels the explosion (scheduled update finds `AIR` and returns empty).
  - **Explosion scan order:** Center `pos` is removed (`TNT_PRIMED -> AIR`), then offsets `(dy, dz, dx)` in `-4..=4` are scanned in strictly ascending `(dy, dz, dx)` (YZX) order, skipping `(0, 0, 0)` and any cell with `dx^2 + dy^2 + dz^2 > 16` (`257` lattice cells max).
  - **Survival & destruction:** `AIR` is skipped; `TNT_PRIMED` keeps its fuse; fluids survive and shield nothing; registered blocks with `hardness` in `[0.0, 50.0)` become `AIR`; `BEDROCK` (`-1.0`), `OBSIDIAN` (`50.0`), and unknown states survive.
  - **Deterministic chain priming:** Unprimed `TNT` inside radius becomes `TNT_PRIMED` with fuse `tnt_chain_fuse_ticks(pos) = 10 + (hash(pos) % 21)` (`10..=30` ticks), where `hash(pos)` is 64-bit FNV-1a over the 12 little-endian bytes of `(x, y, z)` followed by a `SplitMix64` finalizer (no RNG state).
  - **Wake-ups & clipping:** Every destroyed or chain-primed cell wakes its 6 cardinal neighbors (deduplicated via a stack-allocated `[-6..=6]^3` O(1) index grid), plus distance-2 reactive redstone cells through surviving conductors if a destroyed cell was a power source or powered wire. Explosions clip cleanly at unloaded chunk borders and `MIN_Y..=MAX_Y`.
- **Piston rules (pinned R6b2 v1):**
  - **Facing & power:** Facing `0..=5` maps via `direction_from_facing` (`0=Up, 1=Down, 2=South, 3=North, 4=East, 5=West`). `is_piston_powered` reuses the exact R6b1 neighbor power check across the 5 cardinal directions `dir != facing` — power arriving through the piston's own head cell (`pos + facing`) never counts. Delay `PISTON_TICK_DELAY = 2` ticks, priority `PRIORITY_PISTON = -4`.
  - **Extend (`!extended && powered`):** Scans up to `PISTON_PUSH_LIMIT = 12` movable blocks along `facing`. Movable = registered blocks with `hardness in [0.0, 50.0)` (full cubes, slabs, lantern, unprimed `TNT`, retracted piston bases). Immovable = `BEDROCK`, `OBSIDIAN`, hardness outside `[0.0, 50.0)`, extended piston bases, piston heads, `TNT_PRIMED`, unknown states. Poppable = fluids, wire, torches, levers (destroyed to `AIR` with no drops, do not count toward the 12, and terminate the push line). Any immovable, unloaded/OOB cell, or 13th movable block aborts silently with zero partial edits and retries on the next neighbor change. On success, blocks shift farthest-first (one write per cell), head is placed at `pos + facing`, and base becomes extended.
  - **Retract (`extended && !powered`):** If `pos + facing` is in vertical bounds but its chunk is unloaded, retracts abort atomically with zero edits (mirroring `try_extend`'s border policy so heads are never orphaned across chunk borders). Otherwise, if `pos + facing` holds the matching `piston_head_state(facing)`, it is removed and the base becomes retracted; foreign piston heads facing another direction are left untouched. Sticky pistons pull the block at `pos + 2 * facing` into `pos + facing` iff the matching head was present and `pos + 2 * facing` is loaded, in-bounds, and movable; otherwise they retract without pulling. Normal pistons leave it.
  - **Wake-ups:** Moved/pulled blocks and eligible 6-neighbors of all edited cells are scheduled, plus distance-2 conductor-bridged reactive wakeups when popping `LEVER_ON` or lit `REDSTONE_TORCH` (and torches on adjacent conductors when popping a powered wire). A pushed retracted piston keeps its state; extended pistons are immovable so no push-time head desync occurs in v1.
- **World borders & unloaded chunks:** Never writes or schedules into unloaded chunks or outside `MIN_Y..=MAX_Y`.
- **Determinism:** No `HashMap`/`HashSet`, no wall clock, no floating-point radius/hash math. Identical world + call sequence produces identical `BehaviorOutcome`s and `World::world_hash()`.
- **Bounded output per call:**
  - Fluid / falling / redstone updates: `edits.len() <= MAX_EDITS_PER_UPDATE` (`5`), `schedule.len() <= MAX_SCHEDULES_PER_UPDATE` (`19`).
  - `neighbor_changed`: `<= MAX_SCHEDULES_PER_NEIGHBOR_CHANGE` (`25`).
  - TNT explosion: `edits.len() <= MAX_TNT_EXPLOSION_EDITS` (`257 <= 300`), `schedule.len() <= MAX_TNT_EXPLOSION_SCHEDULES` (`512`).
  - Piston update: `edits.len() <= MAX_PISTON_EDITS` (`26`; single-write reverse shift commits `<= 14` on 12-push and `<= 3` on sticky retract), `schedule.len() <= MAX_PISTON_SCHEDULES` (`96`; exact collinear max `<= 85`, including popping a power source).

## 4. Public API Reference

### Constants

```rust
pub const WATER_TICK_DELAY: u64 = 5;
pub const LAVA_TICK_DELAY: u64 = 15;
pub const FALLING_TICK_DELAY: u64 = 2;
pub const REDSTONE_TICK_DELAY: u64 = 1;
pub const PISTON_TICK_DELAY: u64 = 2;
pub const TNT_FUSE_TICKS: u64 = 80;
pub const TNT_CHAIN_FUSE_MIN: u64 = 10;
pub const TNT_CHAIN_FUSE_MOD: u64 = 21;
pub const TNT_EXPLOSION_RADIUS: i32 = 4;
pub const PISTON_PUSH_LIMIT: usize = 12;
pub const MAX_REDSTONE_POWER: u8 = 15;
pub const WATER_DECAY: u8 = 1;
pub const LAVA_DECAY: u8 = 2;
pub const WATER_FALLING_LEVEL: u8 = 7;
pub const LAVA_FALLING_LEVEL: u8 = 3;
pub const PRIORITY_FALLING: i8 = -10;
pub const PRIORITY_TNT_PRIME: i8 = -6;
pub const PRIORITY_REDSTONE: i8 = -5;
pub const PRIORITY_PISTON: i8 = -4;
pub const PRIORITY_FLUID: i8 = 0;
pub const PRIORITY_TNT_EXPLOSION: i8 = 0;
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
pub const MAX_TNT_EXPLOSION_EDITS: usize = 257;
pub const MAX_TNT_EXPLOSION_SCHEDULES: usize = 512;
pub const MAX_PISTON_EDITS: usize = 26;
pub const MAX_PISTON_SCHEDULES: usize = 96;
```

### Free Functions

```rust
#[must_use] pub const fn is_falling_block(state: BlockStateId) -> bool;
#[must_use] pub const fn is_redstone_source(state: BlockStateId) -> bool;
#[must_use] pub const fn is_redstone_torch(state: BlockStateId) -> bool;
#[must_use] pub const fn is_lever(state: BlockStateId) -> bool;
#[must_use] pub const fn is_redstone_lamp(state: BlockStateId) -> bool;
#[must_use] pub const fn is_redstone_block(state: BlockStateId) -> bool;
#[must_use] pub const fn is_tnt(state: BlockStateId) -> bool;
#[must_use] pub const fn is_tnt_primed(state: BlockStateId) -> bool;
#[must_use] pub const fn is_piston_base(state: BlockStateId) -> bool;
#[must_use] pub const fn is_piston_head(state: BlockStateId) -> bool;
#[must_use] pub const fn direction_from_facing(facing: u8) -> Option<Direction>;
#[must_use] pub const fn tnt_chain_fuse_ticks(pos: BlockPos) -> u64;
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
#[must_use] pub fn is_tnt_powered(world: &World, registry: &Registry, pos: BlockPos) -> bool;
#[must_use] pub fn is_piston_powered(world: &World, registry: &Registry, pos: BlockPos, facing: Direction) -> bool;
```
- **Complexity:** All free functions are O(1), zero allocations, never panic.

### Core Types (`BehaviorEdit`, `ScheduleRequest`, `BehaviorOutcome`, `BehaviorConfig`, `BehaviorEngine`)

Unchanged from R6a/R6b1:
- `BehaviorEdit { pos: BlockPos, old_state: BlockStateId, new_state: BlockStateId }`
- `ScheduleRequest { pos: BlockPos, delay_ticks: u64, priority: i8 }`
- `BehaviorOutcome { edits: Vec<BehaviorEdit>, schedule: Vec<ScheduleRequest> }`
- `BehaviorConfig { water_tick_delay, lava_tick_delay, falling_tick_delay, infinite_water }`
- `BehaviorEngine::new`, `with_config`, `config`, `update_delay`, `schedule_request_for`, `scheduled_update`, `neighbor_changed`

## 5. Data Layout and Memory

Measured and test-pinned sizes on `x86_64` Linux (`rustc 1.100.1`):
- `BehaviorEdit`: **16 bytes**
- `ScheduleRequest`: **24 bytes**
- `BehaviorConfig`: **32 bytes** (unchanged)
- `BehaviorEngine`: **32 bytes** (unchanged)
- **Hot-path allocation behaviour:** No-op updates (inert blocks, settled wires/torches/lamps, unpowered TNT, already-matching pistons, blocked pistons, stable ocean/lava sources, unloaded/OOB) return `BehaviorOutcome::default()` with **zero heap allocations**. TNT explosion deduplication uses a stack-allocated `[u16; 2197]` grid (4,394 bytes, zero heap allocation).

## 6. Errors and Edge Cases

- **No panics on runtime inputs:** Every coordinate offset uses `BlockPos::checked_offset` / `checked_add`, `is_in_bounds()`, and `World::contains_chunk(...)`, including at `i32::MIN` / `i32::MAX` and `MIN_Y` / `MAX_Y`.
- **Unloaded chunks & world Y bounds:** Explosions clip at unloaded chunk borders and Y bounds; pistons abort silently (zero partial edits) if any cell in the push line or target destination is unloaded or out of bounds.
- **Unknown `BlockStateId` & custom registries:** Conservatively survive TNT blasts and act as immovable for pistons; piston extend/retract checks `registry.contains_id` for target piston states before mutating the world.
- **Queue saturation:** `zc-sim::ScheduledQueue` caps at `MAX_SCHEDULED_UPDATES` (`65_536`); callers bridging `BehaviorOutcome::schedule` should handle `Err(ScheduleError::QueueFull)` gracefully.

## 7. Testing

Total test suite: **54 tests** (`27` unchanged fluid/falling integration tests in `tests/behavior_tests.rs` + `11` unchanged redstone integration tests in `tests/redstone_tests.rs` + `10` unchanged TNT/piston integration tests in `tests/tnt_piston_tests.rs` + `5` R6 roast regression tests in `tests/roast_r6_regressions.rs` + `1` crate doc-test in `src/lib.rs`), all passing.

TNT & piston integration tests in `crates/zc-behavior/tests/tnt_piston_tests.rs`:
- `lever_powers_tnt_exact_80_tick_fuse_crater_radius_and_hardness_rules` — verifies priming on tick 1, explosion on exact tick 81 (80 ticks later), mid-fuse lever toggles ignored, exact radius-4 sphere destruction, obsidian/bedrock/water survival, and queue settling.
- `tnt_chain_priming_deterministic_short_fuse_and_outside_radius_untouched` — verifies chain TNT primes at blast tick with exact `tnt_chain_fuse_ticks(pos)` (`10..=30`), already-primed TNT keeps its original fuse, and TNT outside radius is untouched.
- `breaking_primed_tnt_cancels_explosion` — verifies breaking `TNT_PRIMED` mid-fuse cancels detonation with zero crater edits.
- `explosion_wakes_sand_above_and_fluid_beside_and_clips_at_unloaded_border` — verifies sand above crater wakes and falls, water beside crater flows in, and border detonation never writes or schedules into unloaded chunks.
- `piston_push_1_and_12_blocks_and_fail_on_13_or_immovable` — verifies 1-block push, 12-block push with poppable wire in 13th cell, silent zero-edit refusal on 13 movable blocks, and silent zero-edit refusal on obsidian, bedrock, primed TNT, extended piston, and piston head.
- `piston_pushes_sand_column_which_falls_and_pops_wire_in_line` — verifies pushed sand falls to the floor and wire in front of a piston pops to air without pushing blocks behind it.
- `piston_retract_normal_leaves_block_sticky_pulls_and_skips_obsidian` — verifies normal retract leaves block, sticky retract pulls movable block back, and sticky retract with obsidian in front retracts without pulling.
- `piston_strong_solid_power_depower_retract_and_head_cell_no_self_power` — verifies strong solid power/depower cycle, head-cell power ignored (no self-power), and pushed retracted piston preserves its sticky/facing/retracted state.
- `r6b2_timing_priority_caps_helpers_and_extreme_coords` — verifies delays, priority ordering (`-10 < -6 < -5 < -4 < 0`), non-conductor exclusions, worst-case 12-push (14 edits <= 26, schedules <= 96), worst-case solid-sphere blast (257 edits <= 300, schedules <= 512), and extreme coordinates.
- `tnt_and_piston_determinism_scripted_sequence_identical_edits_and_hash` — verifies identical edit streams and `world_hash()` across repeated scripted piston + TNT + chain + sand sequences.

R6 roast regression tests in `crates/zc-behavior/tests/roast_r6_regressions.rs`:
- `f01_piston_popping_lever_or_torch_wakes_conductor_bridged_devices` — verifies piston popping `LEVER_ON` or lit `REDSTONE_TORCH` wakes distance-2 lamps/wires behind adjacent solid conductors.
- `f02_piston_retract_aborts_when_head_chunk_is_unloaded` — verifies extended piston aborts retract with zero edits when its head sits in an unloaded chunk, and retracts cleanly once reloaded.
- `f03_piston_retract_does_not_destroy_foreign_piston_head` — verifies a retracting piston only removes/pulls through a piston head matching its own facing.
- `f04_falling_sand_wakes_destination_redstone_bridge_and_crushed_source` — verifies falling sand wakes lamps when completing a conductor bridge, unlights direct and conductor-bridged lamps when crushing `LEVER_ON`, and relights torches when crushing powered wire.
- `worst_case_caps_hold_for_falling_and_piston_source_pop` — verifies worst-case falling source-crush stays within `MAX_EDITS_PER_UPDATE` (`5`) and `MAX_SCHEDULES_PER_UPDATE` (`19`), and worst-case 12-push source-pop stays within `MAX_PISTON_EDITS` (`26`) and `MAX_PISTON_SCHEDULES` (`96`).

### Benchmark (`crates/zc-behavior/examples/bench_behavior.rs`)

Measured in `--release` on sandbox VM (`Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, Linux `6.12.105+ x86_64`, `rustc 1.100.1`), against labelled `zc-registry`/`zc-world` test doubles (mutating benches include per-iteration world reset):

| Operation | Ops | Total | Measured Latency |
|---|---|---|---|
| `fluid_step (4-way spread + reset)` | `500,000` | `105.645 ms` | `211.29 ns/op` |
| `fluid_step (stable ocean no-op)` | `500,000` | `41.885 ms` | `83.77 ns/op` |
| `falling_step (1-cell fall + reset)` | `500,000` | `234.839 ms` | `469.68 ns/op` |
| `redstone_wire_line_settle (16-cell + lamp + reset)` | `50,000` | `582.150 ms` | `11,643.00 ns/settle` |
| `tnt_explosion (r=4 solid stone, 257 cells + reset)` | `10,000` | `260.241 ms` | `26,024.09 ns/op` |
| `piston_12_push (12 distinct + head + base + reset)` | `200,000` | `364.694 ms` | `1,823.47 ns/op` |

## 8. Known Limits and Extension Points

- **Deferred redstone devices:** Repeaters, buttons, pressure plates, observers, comparators, and command blocks are deferred to later R6b+ / `zc-commands` stages.
- **No entity damage, knockback, or drops in v1:** TNT explosions and piston pops remove blocks with no item drops or entity impulses (`zc-entities` stage).
- **No fluid blast shielding in v1:** Fluids survive TNT blasts and do not attenuate blast radius.
- **No piston quasi-connectivity or slime/honey glue blocks in v1:** Pistons check direct cardinal power only (excluding their own head cell) and push a single collinear line up to 12 blocks.
- **No moving-block transition animation states:** Piston shifts are atomic per scheduled update.
- **Same-cell TNT break + replace + re-prime fuse aliasing (deferred):** `BehaviorEngine` is stateless (32 bytes) and `zc-sim::ScheduledQueue` has no `cancel_at(pos)` API. Breaking `TNT_PRIMED` cancels the explosion when the cell stays `AIR`/other, but placing and re-priming a new `TNT` at the exact same `BlockPos` before the original due tick expires will detonate on the earlier queued entry. Resolving this belongs in `zc-sim` (`cancel_at`) or a future block-entity fuse store.
- **Partial TNT blast or manual break on extended pistons (deferred):** Because `update_delay(PISTON_HEAD) == None` is pinned and TNT craters are strictly bounded to `dx^2 + dy^2 + dz^2 <= 16`, destroying an extended piston base inside radius 4 while its head sits at distance 5 can leave an orphaned `PISTON_HEAD`, and destroying a head while its powered base survives at distance 5 leaves a headless extended base until depowered (retract checks exact matching head facing so it never corrupts another piston). Paired base/head break cleanup belongs in `zc-sim`.
- **Future command-block consumer hooks (design surface only):** When command blocks are added in `zc-commands`/`zc-game`, they should consume `zc-behavior` without pulling command execution into `zc-behavior`:
  1. Reuse the standard cardinal power query (`is_lamp_powered` / a neutral `is_block_powered` alias: adjacent source, powered wire `> 0`, or strongly powered solid).
  2. Encode `powered` in flat `zc-registry` states (like lamps and pistons) for stateless rising-edge detection (`UNPOWERED -> POWERED`) in `BehaviorOutcome::edits`, or emit a bounded trigger event channel on `BehaviorOutcome` for Repeat blocks that fire every tick while powered without changing `BlockStateId`.
  3. Classify command blocks as `Immovable` in `classify_piston_block`, blast-immune (`hardness = -1.0`), and included in `is_redstone_reactive` / `update_delay` / `update_priority` so all existing wake-up paths (`neighbor_changed`, wire, torch, lever, TNT, piston, falling) notify them automatically.
  4. Route command-driven world mutations (`/setblock`, `/fill`) back through `BehaviorEngine::neighbor_changed` at the composition root (`zc-game`), matching `viewer.rs`.

## 9. Versioning

- **Breaking changes:** Changing tick delays (`WATER_TICK_DELAY`, `LAVA_TICK_DELAY`, `FALLING_TICK_DELAY`, `REDSTONE_TICK_DELAY`, `PISTON_TICK_DELAY`, `TNT_FUSE_TICKS`, `TNT_CHAIN_FUSE_MIN`, `TNT_CHAIN_FUSE_MOD`), priority ordering (`PRIORITY_FALLING < PRIORITY_TNT_PRIME < PRIORITY_REDSTONE < PRIORITY_PISTON < PRIORITY_FLUID`), `TNT_EXPLOSION_RADIUS`, `PISTON_PUSH_LIMIT`, `tnt_chain_fuse_ticks` hash formula, explosion scan order, or public struct fields/signatures.
- **On-disk/wire formats:** None defined by `zc-behavior`.
