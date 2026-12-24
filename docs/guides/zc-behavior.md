# Library Guide: `zc-behavior`

## 1. Purpose and Non-Goals

`zc-behavior` owns deterministic, single-step block-behavior rules for ZaCraftntion (R6a + R6b1 + R6b2 + R7b):
- **Fluid flow**: water and lava level propagation, falling columns, source-removal decay/drying, infinite-water source creation, and water/lava solidification (`OBSIDIAN` / `COBBLESTONE` / `STONE`).
- **Falling blocks**: gravity steps for `zc:sand` and `zc:gravel`, pass-through overwriting (air, fluid, torch, non-colliding redstone), solid/slab/lantern support, and neighbor wakeups.
- **Redstone core (R6b1)**: lever and lit-torch power sources (level `15`), wire power decay (`15..=0`), strong power through opaque full-cube solids, powered wire lighting adjacent lamps directly without chaining, redstone torch inversion reading the block below, wire support pop to air, 1-tick updates at priority `-5`, deterministic convergence, and bounded oscillation.
- **TNT explosions (R6b2)**: priming on power (reusing R6b1 lamp power queries), exact 80-tick fuse at priority `0`, deterministic radius-4 sphere crater (`dx^2 + dy^2 + dz^2 <= 16`, ascending YZX scan), hardness rules (`[0, 50)` destroyed; bedrock/obsidian/fluids/command blocks survive), deterministic chain priming (`10 + hash(pos) % 21` ticks, no RNG state), cancel on break, unloaded-border clipping, and bounded deduplicated wakeups.
- **Pistons (R6b2)**: normal and sticky pistons (`58..=81`) and heads (`82..=87`), powered like a lamp except power arriving through the piston's own head cell does not count, 2-tick delay at priority `-4`, atomic push up to 12 movable blocks, immovable/poppable rules, sticky pull on retract, and neighbor wakeups.
- **Command-block triggers (R7b)**: redstone-reactive trigger emission and powered-bit state tracking for impulse (`kind=0`), chain (`kind=1`), and repeat (`kind=2`) command blocks (`88..=123`), reusing `is_lamp_powered`, 1-tick delay at priority `-3`, non-conducting, piston-immovable, blast-immune, with `BehaviorOutcome::triggers: Vec<BlockPos>` capped at `MAX_TRIGGERS_PER_UPDATE = 1`.
- **Neighbor-change scheduling helper**: `BehaviorEngine::neighbor_changed` produces deterministic, deduplicated `ScheduleRequest`s for an edited cell, its 6 cardinal neighbors, and reactive redstone/TNT/piston/command-block cells reachable through adjacent solid conductors. Never triggers command blocks directly.

`zc-behavior` deliberately does **not** own:
- World storage, chunk loading, heightmaps, or dirty-section storage (`zc-world`).
- The scheduled-update priority queue, fixed-tick loop, or player simulation (`zc-sim`).
- Command parsing, command storage (block entities), command execution, or chain walking (`zc-commands`, `zc-game`). `zc-behavior` must **never** depend on `zc-commands`.
- Lighting propagation or relighting after block edits (`zc-lighting` — called by the composition root for every `BehaviorEdit`).
- Meshing, rendering, or GPU buffers (`zc-meshing`, `zc-render`).
- Repeaters, buttons, pressure plates, observers, comparators, conditional command-block evaluation, entity knockback/damage, item drops, waterlogging, or random-tick plant growth (deferred to later stages).

## 2. Dependencies

- Internal crate dependencies:
  - `zc-registry` — reads `BlockStateId`, `BlockDef`, `RenderLayer`, `Registry`, and `builtin::{AIR, STONE, COBBLESTONE, OBSIDIAN, BEDROCK, SAND, GRAVEL, TORCH, FLUID_SOURCE_LEVEL, FluidKind, fluid_kind, fluid_level, fluid_state, is_fluid_source, REDSTONE_WIRE_0, REDSTONE_WIRE_15, REDSTONE_TORCH, REDSTONE_TORCH_OFF, LEVER_OFF, LEVER_ON, REDSTONE_LAMP, REDSTONE_LAMP_LIT, TNT, TNT_PRIMED, redstone_wire_power, redstone_wire_state, is_redstone_wire, piston_state, is_piston_base, piston_facing, piston_is_sticky, piston_is_extended, piston_head_state, is_piston_head, command_block_state, is_command_block, command_block_kind, command_block_powered, command_block_facing}`.
  - `zc-world` — reads/mutates `World` (`get_block`, `set_block`, `contains_chunk`) and uses `BlockPos`, `Direction`.
  - **No `zc-sim` or `zc-commands` dependency**: `zc-behavior` returns `ScheduleRequest`s mirroring `zc-sim`'s queue contract and `triggers: Vec<BlockPos>` for command execution; the composition root (`zc-game` / viewer) bridges them.
- External crate dependencies: **none** (`std` only, including tests and benchmark example).
- Edition & portability: Rust edition `2021` (no `let`-chains), no GPU, window, filesystem, thread, wall-clock, or OS dependencies; `wasm32`-ready.
- Safety: `#![forbid(unsafe_code)]` is enforced directly in `src/lib.rs`.

## 3. Concepts and Invariants

- **Ownership contract:** Caller owns `World`, `Registry`, `Sim`, and `BehaviorEngine`. `BehaviorEngine::scheduled_update` borrows `&mut World` and `&Registry` per call, never relights, remeshes, or executes commands, and returns every committed `BehaviorEdit`, deduplicated `ScheduleRequest`, and command-block trigger in deterministic order.
- **Fixed neighbor order:**
  - `NEIGHBOR_ORDER = [Up, Down, South, North, East, West]` (identical to `zc_world::Direction::ALL`).
  - `HORIZONTAL_DIRECTIONS = [South, North, East, West]`.
- **Priority contract (matching `zc-sim` min-heap):**
  - `PRIORITY_FALLING (-10) < PRIORITY_TNT_PRIME (-6) < PRIORITY_REDSTONE (-5) < PRIORITY_PISTON (-4) < PRIORITY_COMMAND_BLOCK (-3) < PRIORITY_FLUID (0) == PRIORITY_TNT_EXPLOSION (0)`.
  - **Ordering vs TNT explosion (`0`):** Command blocks run at priority `-3`, strictly **after** redstone (`-5`) and pistons (`-4`) and strictly **before** fluids (`0`) and primed TNT explosions (`0`) on the same tick. A command block triggered on the same tick as a nearby TNT detonation therefore emits its trigger before the explosion clears surrounding blocks (and the command block itself survives the blast due to `hardness = -1.0`).
- **Tick delays (20 TPS):**
  - Falling blocks (`zc:sand`, `zc:gravel`): `FALLING_TICK_DELAY = 2` ticks (0.10 s).
  - Redstone (`wire`, `torch`, `lever`, `lamp`), unprimed `TNT`, and command blocks (`88..=123`): `REDSTONE_TICK_DELAY = 1` tick / `COMMAND_BLOCK_TICK_DELAY = 1` tick (0.05 s).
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
  - Replaceable targets for fluids: `AIR`, same-kind fluid of lower level, or the opposite fluid. Fluids never replace solid blocks, torches, slabs, lanterns, leaves, glass, redstone blocks, or command blocks.
  - Ocean/lake stability: a source surrounded by sources produces zero edits and zero schedule requests.
- **Falling-block rules:**
  - `zc:sand` and `zc:gravel` fall 1 cell per 2-tick step when `pos + Down` is in-bounds, loaded, and not a support (`AIR`, any fluid, `TORCH`, or non-colliding redstone). Overwritten cells produce no drops.
  - Support = any block with `def.has_collision && def.render_layer != RenderLayer::Fluid` (full cubes, `OAK_SLAB_BOTTOM`, `OAK_SLAB_TOP`, `LANTERN`, pistons, command blocks), plus unknown `BlockStateId`s conservatively.
  - Falling checks `registry.contains_id(falling_state)` before mutating `pos` so a custom registry missing `SAND`/`GRAVEL` never clears the source cell in place.
  - Falling schedules `below`, eligible 6-neighbors of vacated `pos` (including any redstone wire resting above `pos`, which then pops), fluid and reactive redstone/TNT/piston/command-block 6-neighbors of `below` (without re-waking landed neighbor falling blocks), plus distance-2 conductor-bridged wakeups when `below` previously held `LEVER_ON`, lit `REDSTONE_TORCH`, or powered wire.
  - Landing produces zero edits and schedules fluid 6-neighbors of `pos` (without re-waking stacked landed sand/gravel).
- **Redstone v1 power model (pinned R6b1, reused by R6b2 and R7b):**
  - **Sources:** `LEVER_ON` emits power `15` in all 6 cardinal directions. Lit `REDSTONE_TORCH` emits power `15` in all directions **except** `Down` (`Up, South, North, East, West`). `LEVER_OFF` and `REDSTONE_TORCH_OFF` emit `0`.
  - **Conductors:** `is_redstone_conductor(state, registry)` is `true` iff `state` is not `AIR`, not a redstone lamp, not `TNT_PRIMED`, not a piston base or piston head, not a command block (`88..=123`), and its `BlockDef` has `is_full_cube() && has_collision && render_layer == RenderLayer::Opaque`. Glass (`Translucent`), leaves (`Cutout`), slabs, torches, lanterns, fluids, redstone blocks, pistons, command blocks, and unknown states are non-conductors.
  - **Strongly powered solid:** A loaded, in-bounds conductor `S` with at least one loaded, in-bounds cardinal neighbor `N = S + dir` that is a source powering `S` (`LEVER_ON`, or lit `REDSTONE_TORCH` with `dir != Up`). Strong power does not chain through solids.
  - **Weakly powered solid:** A loaded, in-bounds conductor `S` with at least one loaded, in-bounds cardinal neighbor holding wire with `power > 0`. Weak power never feeds another wire, lamp, TNT, piston, or command block through `S`; it only inhibits a redstone torch directly above `S`.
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
  - **Survival & destruction:** `AIR` is skipped; `TNT_PRIMED` keeps its fuse; fluids survive and shield nothing; registered blocks with `hardness` in `[0.0, 50.0)` become `AIR`; `BEDROCK` (`-1.0`), command blocks (`-1.0`), `OBSIDIAN` (`50.0`), and unknown states survive.
  - **Deterministic chain priming:** Unprimed `TNT` inside radius becomes `TNT_PRIMED` with fuse `tnt_chain_fuse_ticks(pos) = 10 + (hash(pos) % 21)` (`10..=30` ticks), where `hash(pos)` is 64-bit FNV-1a over the 12 little-endian bytes of `(x, y, z)` followed by a `SplitMix64` finalizer (no RNG state).
  - **Wake-ups & clipping:** Every destroyed or chain-primed cell wakes its 6 cardinal neighbors (deduplicated via a stack-allocated `[-6..=6]^3` O(1) index grid), plus distance-2 reactive redstone/command-block cells through surviving conductors if a destroyed cell was a power source or powered wire. Explosions clip cleanly at unloaded chunk borders and `MIN_Y..=MAX_Y`.
- **Piston rules (pinned R6b2 v1):**
  - **Facing & power:** Facing `0..=5` maps via `direction_from_facing` (`0=Up, 1=Down, 2=South, 3=North, 4=East, 5=West`). `is_piston_powered` reuses the exact R6b1 neighbor power check across the 5 cardinal directions `dir != facing` — power arriving through the piston's own head cell (`pos + facing`) never counts. Delay `PISTON_TICK_DELAY = 2` ticks, priority `PRIORITY_PISTON = -4`.
  - **Extend (`!extended && powered`):** Scans up to `PISTON_PUSH_LIMIT = 12` movable blocks along `facing`. Movable = registered blocks with `hardness in [0.0, 50.0)` (full cubes, slabs, lantern, unprimed `TNT`, retracted piston bases). Immovable = `BEDROCK`, `OBSIDIAN`, command blocks (`88..=123`), hardness outside `[0.0, 50.0)`, extended piston bases, piston heads, `TNT_PRIMED`, unknown states. Poppable = fluids, wire, torches, levers (destroyed to `AIR` with no drops, do not count toward the 12, and terminate the push line). Any immovable, unloaded/OOB cell, or 13th movable block aborts silently with zero partial edits and retries on the next neighbor change. On success, blocks shift farthest-first (one write per cell), head is placed at `pos + facing`, and base becomes extended.
  - **Retract (`extended && !powered`):** If `pos + facing` is in vertical bounds but its chunk is unloaded, retracts abort atomically with zero edits. Otherwise, if `pos + facing` holds the matching `piston_head_state(facing)`, it is removed and the base becomes retracted; foreign piston heads facing another direction are left untouched. Sticky pistons pull the block at `pos + 2 * facing` into `pos + facing` iff the matching head was present and `pos + 2 * facing` is loaded, in-bounds, and movable; otherwise they retract without pulling. Normal pistons leave it.
  - **Wake-ups:** Moved/pulled blocks and eligible 6-neighbors of all edited cells are scheduled, plus distance-2 conductor-bridged reactive wakeups when popping `LEVER_ON` or lit `REDSTONE_TORCH` (and torches on adjacent conductors when popping a powered wire).
- **Command-block trigger rules (pinned R7b v1):**
  - **States & power:** Uses `zc-registry` states `88..=123` (`88 + kind * 12 + powered * 6 + facing`; `kind`: `0 = impulse`, `1 = chain`, `2 = repeat`; `facing`: `0..=5`; `hardness = -1.0`). Power query `is_command_block_powered` reuses `is_lamp_powered` directly (adjacent active source, wire `> 0`, or strongly powered solid). Command blocks never conduct redstone, cannot be pushed or pulled by pistons, and survive TNT blasts.
  - **Delay & priority:** `COMMAND_BLOCK_TICK_DELAY = 1` tick, `PRIORITY_COMMAND_BLOCK = -3`. Scheduled automatically by `neighbor_changed` and all reactive redstone/TNT/piston/falling wake-up paths. `neighbor_changed` never triggers command blocks directly.
  - **Impulse (`kind = 0`):** Rising edge only. `is_powered && !was_powered` flips the powered bit (edit), wakes direct reactive neighbors, and emits `pos` in `outcome.triggers`. `!is_powered && was_powered` clears the powered bit (edit) and wakes direct reactive neighbors without triggering. Steady state emits zero edits, zero triggers, and zero schedules, so the queue empties.
  - **Repeat (`kind = 2`):** While powered, emits `pos` in `outcome.triggers`, sets the powered bit if unset (with reactive neighbor wakeups on rising edge), and self-reschedules `(pos, delay = 1, priority = -3)`. Steady-state powered ticks emit `0` edits, `1` trigger, and `1` schedule (self only, no neighbor wakeups). When depowered, clears the powered bit if set (with reactive neighbor wakeups), emits `0` triggers, and does not reschedule.
  - **Chain (`kind = 1`):** Behavior **never** triggers chain blocks from redstone power; it only mirrors the `powered` bit (edit + direct reactive neighbor wakeups on change) so block state stays honest. **Composition-root chain contract (`zc-game` / viewer):** whenever `outcome.triggers` yields a firing block at `pos`, the composition root executes the command stored for `pos`, then walks `cur = cur.offset(facing)` while the next loaded block is a chain command block (`kind == 1`) pointing forward (or aligned with the chain), executing each chain block's command in order under a per-tick chain length cap and cycle guard (visited set) so cyclic chain rings cannot infinite-loop.
  - **Composition-root queue deduplication contract for repeat blocks:** `BehaviorEngine` is stateless (32 bytes, test-pinned). Within a single `scheduled_update` or `neighbor_changed` call, `ScheduleRequest`s are deduplicated by `pos`. Across multiple calls on the same tick (e.g., an adjacent lever running at priority `-5` scheduling a repeat block for `tick + 1` while the repeat block at priority `-3` also self-reschedules for `tick + 1`, or a repeat block's `/setblock` command triggering `neighbor_changed`), the composition root / `ScheduledQueue` must deduplicate `(due_tick, pos)` (or skip duplicate `pos` within the same tick drain) so each powered repeat block runs at most once per tick and queue size stays bounded at `O(active repeat blocks)`.
- **World borders & unloaded chunks:** Never writes, schedules, or triggers across unloaded chunks or outside `MIN_Y..=MAX_Y`.
- **Determinism:** No `HashMap`/`HashSet`, no wall clock, no floating-point radius/hash math. Identical world + call sequence produces identical `BehaviorOutcome`s (edits, schedules, triggers) and `World::world_hash()`.
- **Bounded output per call:**
  - Fluid / falling / redstone / command-block updates: `edits.len() <= MAX_EDITS_PER_UPDATE` (`5`; command blocks commit `<= 1`), `schedule.len() <= MAX_SCHEDULES_PER_UPDATE` (`19`; command blocks schedule `<= 7`), `triggers.len() <= MAX_TRIGGERS_PER_UPDATE` (`1`).
  - `neighbor_changed`: `<= MAX_SCHEDULES_PER_NEIGHBOR_CHANGE` (`25`), `0` triggers.
  - TNT explosion: `edits.len() <= MAX_TNT_EXPLOSION_EDITS` (`257 <= 300`), `schedule.len() <= MAX_TNT_EXPLOSION_SCHEDULES` (`512`), `0` triggers.
  - Piston update: `edits.len() <= MAX_PISTON_EDITS` (`26`; single-write reverse shift commits `<= 14` on 12-push and `<= 3` on sticky retract), `schedule.len() <= MAX_PISTON_SCHEDULES` (`96`; exact collinear max `<= 85`), `0` triggers.

## 4. Public API Reference

### Constants

```rust
pub const WATER_TICK_DELAY: u64 = 5;
pub const LAVA_TICK_DELAY: u64 = 15;
pub const FALLING_TICK_DELAY: u64 = 2;
pub const REDSTONE_TICK_DELAY: u64 = 1;
pub const PISTON_TICK_DELAY: u64 = 2;
pub const COMMAND_BLOCK_TICK_DELAY: u64 = 1;
pub const TNT_FUSE_TICKS: u64 = 80;
pub const TNT_CHAIN_FUSE_MIN: u64 = 10;
pub const TNT_CHAIN_FUSE_MOD: u64 = 21;
pub const TNT_EXPLOSION_RADIUS: i32 = 4;
pub const PISTON_PUSH_LIMIT: usize = 12;
pub const COMMAND_BLOCK_KIND_IMPULSE: u8 = 0;
pub const COMMAND_BLOCK_KIND_CHAIN: u8 = 1;
pub const COMMAND_BLOCK_KIND_REPEAT: u8 = 2;
pub const MAX_REDSTONE_POWER: u8 = 15;
pub const WATER_DECAY: u8 = 1;
pub const LAVA_DECAY: u8 = 2;
pub const WATER_FALLING_LEVEL: u8 = 7;
pub const LAVA_FALLING_LEVEL: u8 = 3;
pub const PRIORITY_FALLING: i8 = -10;
pub const PRIORITY_TNT_PRIME: i8 = -6;
pub const PRIORITY_REDSTONE: i8 = -5;
pub const PRIORITY_PISTON: i8 = -4;
pub const PRIORITY_COMMAND_BLOCK: i8 = -3;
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
pub const MAX_TRIGGERS_PER_UPDATE: usize = 1;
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
#[must_use] pub const fn is_command_block(state: BlockStateId) -> bool;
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
#[must_use] pub fn is_command_block_powered(world: &World, registry: &Registry, pos: BlockPos) -> bool;
```
- **Complexity:** All free functions are O(1), zero allocations, never panic.

### Core Types (`BehaviorEdit`, `ScheduleRequest`, `BehaviorOutcome`, `BehaviorConfig`, `BehaviorEngine`)

- `BehaviorEdit { pos: BlockPos, old_state: BlockStateId, new_state: BlockStateId }`
- `ScheduleRequest { pos: BlockPos, delay_ticks: u64, priority: i8 }`
- `BehaviorOutcome { edits: Vec<BehaviorEdit>, schedule: Vec<ScheduleRequest>, triggers: Vec<BlockPos> }`
  - `BehaviorOutcome::is_empty(&self)` returns `true` iff `edits`, `schedule`, and `triggers` are all empty.
- `BehaviorConfig { water_tick_delay, lava_tick_delay, falling_tick_delay, infinite_water }`
- `BehaviorEngine::new`, `with_config`, `config`, `update_delay`, `schedule_request_for`, `scheduled_update`, `neighbor_changed`

## 5. Data Layout and Memory

Measured and test-pinned sizes on `x86_64` Linux (`rustc 1.100.1`):
- `BehaviorEdit`: **16 bytes**
- `ScheduleRequest`: **24 bytes**
- `BehaviorConfig`: **32 bytes** (unchanged)
- `BehaviorEngine`: **32 bytes** (unchanged)
- `BehaviorOutcome`: **72 bytes** (three `Vec` headers: `edits`, `schedule`, `triggers`)
- **Hot-path allocation behaviour:** No-op updates (inert blocks, settled wires/torches/lamps, steady-state impulse/chain command blocks, unpowered repeat command blocks, unpowered TNT, already-matching pistons, blocked pistons, stable ocean/lava sources, unloaded/OOB) return `BehaviorOutcome::default()` with **zero heap allocations**. Steady-state powered repeat command blocks allocate only `triggers` (1 `BlockPos`) and `schedule` (1 `ScheduleRequest`), with `edits` unallocated. TNT explosion deduplication uses a stack-allocated `[u16; 2197]` grid (4,394 bytes, zero heap allocation).

## 6. Errors and Edge Cases

- **No panics on runtime inputs:** Every coordinate offset uses `BlockPos::checked_offset` / `checked_add`, `is_in_bounds()`, and `World::contains_chunk(...)`, including at `i32::MIN` / `i32::MAX` and `MIN_Y` / `MAX_Y`.
- **Unloaded chunks & world Y bounds:** Explosions and command-block neighbor wakeups clip at unloaded chunk borders and Y bounds; pistons abort silently (zero partial edits) if any cell in the push line or target destination is unloaded or out of bounds.
- **Unknown `BlockStateId` & custom registries:** Conservatively survive TNT blasts and act as immovable for pistons; command blocks check `registry.contains_id(desired_state)` before mutating or triggering so custom registries missing command-block states return empty outcomes without looping.
- **Queue saturation:** `zc-sim::ScheduledQueue` caps at `MAX_SCHEDULED_UPDATES` (`65_536`); callers bridging `BehaviorOutcome::schedule` should handle `Err(ScheduleError::QueueFull)` gracefully.

## 7. Testing

Total test suite: **64 tests** (`27` unchanged fluid/falling integration tests in `tests/behavior_tests.rs` + `11` unchanged redstone integration tests in `tests/redstone_tests.rs` + `10` unchanged TNT/piston integration tests in `tests/tnt_piston_tests.rs` + `5` unchanged R6 roast regression tests in `tests/roast_r6_regressions.rs` + `10` new R7b command-block integration tests in `tests/command_block_tests.rs` + `1` crate doc-test in `src/lib.rs`), all passing.

Command-block integration tests in `crates/zc-behavior/tests/command_block_tests.rs`:
- `impulse_rising_edge_once_held_no_retrigger_depower_clears_and_retrigger` — verifies impulse fires once on rising edge, ignores held power, clears powered bit on depower without triggering, settles queue to empty, and triggers again on a second rising edge.
- `repeat_triggers_exact_count_over_n_ticks_and_stops_on_depower` — verifies exact 20 triggers over 20 powered ticks via manual queue drain, queue bounded at 1 entry, only 1 world edit (initial rising edge), and clean stop + bit clear + empty queue on depower.
- `chain_mirrors_powered_bit_and_never_triggers_from_power` — verifies chain block mirrors `powered` bit on power ON/OFF while emitting 0 triggers and settling queue.
- `lever_wire_impulse_strong_solid_power_and_non_conductor_no_oscillation` — verifies all 36 command-block states are non-conductors, lever -> wire -> impulse triggers, and wire beyond command block stays at power 0 (for both wire and direct lever inputs).
- `strong_solid_powers_impulse_weak_does_not_and_wire_loop_no_oscillation` — verifies strong power through solid stone triggers impulse, weak power (wire -> stone) does not, and an impulse + wire + solid conductor loop settles with zero oscillation.
- `piston_cannot_push_or_pull_and_tnt_leaves_command_block_intact` — verifies normal/sticky pistons refuse to push all 3 command-block kinds, sticky retract refuses to pull, and adjacent TNT detonation leaves impulse/chain/repeat blocks intact while destroying stone.
- `two_repeat_blocks_facing_each_other_settle_to_one_trigger_per_tick_each` — verifies two facing powered repeat blocks settle to exact 1 trigger/tick each (25 each over 25 ticks), bounded queue (`2`), and clean stop on depower.
- `border_clip_unloaded_chunks_y_bounds_and_custom_registry_safety` — verifies chunk border clipping without writing/scheduling into unloaded chunks, missing-chunk/OOB empty outcomes, extreme `i32::MIN`/`i32::MAX` safety, and custom registry safety.
- `timing_priority_ordering_caps_type_sizes_and_determinism` — verifies delay `1`, priority `-3`, strict priority ordering (`-10 < -6 < -5 < -4 < -3 < 0`), `size_of::<BehaviorOutcome>() == 72`, `is_empty()` with triggers, worst-case caps (`triggers <= 1`, `edits <= 5`, `schedule <= 19`, `neighbor_changed <= 25`), and command block (`-3`) running before TNT explosion (`0`) on the same tick.
- `command_block_determinism_identical_edits_triggers_and_world_hash` — verifies identical edit streams, trigger streams, and `world_hash()` across repeated scripted runs.

### Benchmark (`crates/zc-behavior/examples/bench_behavior.rs`)

Measured in `--release` on sandbox VM (`Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, Linux `6.12.105+ x86_64`, `rustc 1.100.1`), against labelled `zc-registry`/`zc-world` test doubles (mutating benches include per-iteration world reset):

| Operation | Ops | Total | Measured Latency |
|---|---|---|---|
| `fluid_step (4-way spread + reset)` | `500,000` | `181.060 ms` | `362.12 ns/op` |
| `fluid_step (stable ocean no-op)` | `500,000` | `77.887 ms` | `155.77 ns/op` |
| `falling_step (1-cell fall + reset)` | `500,000` | `401.489 ms` | `802.98 ns/op` |
| `redstone_wire_line_settle (16-cell + lamp + reset)` | `50,000` | `1,188.289 ms` | `23,765.77 ns/settle` |
| `tnt_explosion (r=4 solid stone, 257 cells + reset)` | `10,000` | `569.805 ms` | `56,980.53 ns/op` |
| `piston_12_push (12 distinct + head + base + reset)` | `200,000` | `841.692 ms` | `4,208.46 ns/op` |
| `repeat_command_block_tick (powered trigger + resched)` | `500,000` | `129.576 ms` | `259.15 ns/op` |

## 8. Known Limits and Extension Points

- **Deferred redstone devices:** Repeaters, buttons, pressure plates, observers, and comparators are deferred to later stages.
- **Command-block execution, storage, and chain walking (Muse / `zc-game` integration):** `zc-behavior` intentionally owns only the redstone/power trigger surface (`BehaviorOutcome::triggers`) and never depends on `zc-commands`. Command string storage, block entities, `CallerContext` (`PermissionLevel::GAMEMASTER`, `self_target() -> None`), chain traversal along `facing` with cap and cycle guard, conditional chain checks, "Always Active" mode, and routing `/setblock`/`/fill` edits back into `BehaviorEngine::neighbor_changed` belong in the composition root (`zc-game` / viewer).
- **Per-tick `(due_tick, pos)` deduplication in queue/drain:** Because `BehaviorEngine` is stateless (32 bytes), the composition root / `ScheduledQueue` must deduplicate `(due_tick, pos)` across multiple `schedule_update` calls on the same tick so powered repeat command blocks cannot be double-scheduled by simultaneous lever/neighbor updates and self-reschedules.
- **No entity damage, knockback, or drops in v1:** TNT explosions and piston pops remove blocks with no item drops or entity impulses (`zc-entities` stage).
- **No fluid blast shielding in v1:** Fluids survive TNT blasts and do not attenuate blast radius.
- **No piston quasi-connectivity or slime/honey glue blocks in v1:** Pistons check direct cardinal power only (excluding their own head cell) and push a single collinear line up to 12 blocks.
- **No moving-block transition animation states:** Piston shifts are atomic per scheduled update.
- **Same-cell TNT break + replace + re-prime fuse aliasing (deferred):** Belongs in `zc-sim` (`cancel_at`) or a future block-entity fuse store.
- **Partial TNT blast or manual break on extended pistons (deferred):** Paired base/head break cleanup belongs in `zc-sim`.

## 9. Versioning

- **Breaking changes:** Changing tick delays (`WATER_TICK_DELAY`, `LAVA_TICK_DELAY`, `FALLING_TICK_DELAY`, `REDSTONE_TICK_DELAY`, `PISTON_TICK_DELAY`, `COMMAND_BLOCK_TICK_DELAY`, `TNT_FUSE_TICKS`, `TNT_CHAIN_FUSE_MIN`, `TNT_CHAIN_FUSE_MOD`), priority ordering (`PRIORITY_FALLING < PRIORITY_TNT_PRIME < PRIORITY_REDSTONE < PRIORITY_PISTON < PRIORITY_COMMAND_BLOCK < PRIORITY_FLUID`), `TNT_EXPLOSION_RADIUS`, `PISTON_PUSH_LIMIT`, `tnt_chain_fuse_ticks` hash formula, explosion scan order, or public struct fields/signatures (note: R7b adds `triggers: Vec<BlockPos>` to `BehaviorOutcome`).
- **On-disk/wire formats:** None defined by `zc-behavior`.
