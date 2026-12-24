# R6b2 Design Note: TNT Explosions and Pistons in `zc-behavior`

## 1. Scope and Constraints

This stage extends the real `crates/zc-behavior` crate with two deterministic block behaviors built on the R6a/R6b1 engine:
1. **TNT priming and explosions** (`builtin::TNT` = 56, `builtin::TNT_PRIMED` = 57).
2. **Normal and sticky pistons** (`builtin::PISTON_BASE_FIRST` = 58..=81, `builtin::PISTON_HEAD_FIRST` = 82..=87).

Out of scope (deferred to later stages): repeaters, buttons, pressure plates, observers, comparators, command blocks, entity knockback/damage, item drops, and quasi-connectivity.

Invariants preserved from R6a/R6b1:
- Rust edition 2021, `#![forbid(unsafe_code)]`, zero external dependencies (`zc-registry` and `zc-world` only).
- Existing fluid/falling/redstone public constants (`MAX_EDITS_PER_UPDATE = 5`, `MAX_SCHEDULES_PER_UPDATE = 19`, `MAX_SCHEDULES_PER_NEIGHBOR_CHANGE = 25`) and struct sizes (`BehaviorEdit = 16 B`, `ScheduleRequest = 24 B`, `BehaviorConfig = 32 B`, `BehaviorEngine = 32 B`) remain unchanged.
- Zero duplication of the redstone power model: TNT and pistons reuse `redstone.rs` power queries directly.

---

## 2. Module Layout and Power-Model Reuse

New internal modules under `crates/zc-behavior/src/`:
- `src/tnt.rs`: TNT power query, priming step, deterministic sphere explosion, chain-priming fuse hash, and O(1)-deduplicated neighbor wakeups.
- `src/piston.rs`: piston facing/power query, block movability classification, atomic extend (up to 12 blocks), retract + sticky pull, and neighbor wakeups.

Shared redstone power query (`src/redstone.rs`):
- Extracted `pub(crate) fn is_neighbor_powering(world, registry, n_pos, dir_from_neighbor_to_target) -> bool` checking:
  1. `source_powers_direction(n_state, dir_from_neighbor_to_target)` (`LEVER_ON` in all 6 directions, lit `REDSTONE_TORCH` in all directions except `Down`),
  2. `builtin::redstone_wire_power(n_state) > 0`, or
  3. `is_strongly_powered_solid(world, registry, n_pos)`.
- `is_lamp_powered(world, registry, pos)` iterates `NEIGHBOR_ORDER` and calls `is_neighbor_powering`.
- `is_tnt_powered(world, registry, pos)` delegates directly to `is_lamp_powered(world, registry, pos)`.
- `is_piston_powered(world, registry, pos, facing)` iterates `NEIGHBOR_ORDER`, skips `dir == facing` (the piston's own head cell), and calls `is_neighbor_powering`.
- `is_redstone_conductor(state, registry)` additionally excludes piston bases (`is_piston_base`), piston heads (`is_piston_head`), and `TNT_PRIMED` so pistons and primed TNT never relay strong/weak power as solid conductors.
- `is_redstone_reactive(state)` includes `builtin::TNT` and `builtin::is_piston_base(state)` so `neighbor_changed`, `schedule_direct_reactive_neighbors`, and `schedule_source_neighborhood` wake unprimed TNT and pistons both directly and through strongly powered solid conductors.

---

## 3. Scheduling Delays and Priorities

| Block Category | Delay (ticks) | Priority | Notes |
|---|---|---|---|
| Falling (`SAND`, `GRAVEL`) | `FALLING_TICK_DELAY = 2` | `PRIORITY_FALLING = -10` | Unchanged (R6a) |
| Unprimed `TNT` | `REDSTONE_TICK_DELAY = 1` | `PRIORITY_TNT_PRIME = -6` | Runs before redstone sources/wires on the same tick so a newly primed TNT is not double-scheduled by an adjacent lever/wire |
| Redstone (`WIRE`, `TORCH`, `LEVER`, `LAMP`) | `REDSTONE_TICK_DELAY = 1` | `PRIORITY_REDSTONE = -5` | Unchanged (R6b1) |
| Piston base (`58..=81`) | `PISTON_TICK_DELAY = 2` | `PRIORITY_PISTON = -4` | Runs after redstone, before fluids |
| Primed `TNT_PRIMED` (explosion) | `TNT_FUSE_TICKS = 80` (or chain `10..=30`) | `PRIORITY_TNT_EXPLOSION = 0` | Scheduled explicitly upon priming; `update_delay(TNT_PRIMED)` is `None` so neighbor changes never re-schedule or reset a live fuse |
| Fluids (`WATER`, `LAVA`) | `5` / `15` | `PRIORITY_FLUID = 0` | Unchanged (R6a) |
| Piston head (`82..=87`) | `None` | `None` | Passive; managed by its base |

### Why `PRIORITY_TNT_PRIME = -6`
When a lever is toggled ON next to unprimed TNT at tick `t`, `neighbor_changed` schedules both the lever (`delay = 1, priority = -5`) and the TNT (`delay = 1, priority = -6`). Running unprimed TNT at priority `-6` ensures it transitions `TNT -> TNT_PRIMED` before the lever runs on tick `t + 1`. When the lever then runs at priority `-5`, it sees `TNT_PRIMED` (`is_redstone_reactive == false`, `update_delay == None`) and never enqueues a stale tick `t + 2` update that would detonate the primed TNT prematurely.

---

## 4. TNT Design (Pinned v1)

### 4.1 Priming
- When `scheduled_update` runs on unprimed `TNT` at `pos`:
  - If `is_tnt_powered(world, registry, pos)` is `true`, commit `TNT -> TNT_PRIMED` at `pos` and schedule `pos` with `delay_ticks = TNT_FUSE_TICKS` (`80`), `priority = PRIORITY_TNT_EXPLOSION` (`0`).
  - Wake eligible 6-neighbors of `pos` (`TNT_PRIMED` itself has `update_delay == None` so it is never self-rescheduled).
  - If unpowered, return empty `BehaviorOutcome::default()` (zero heap allocations).
- Primed TNT ignores all further power changes and neighbor updates.
- Breaking `TNT_PRIMED` before its due tick leaves `AIR` (or another block) at `pos`; when the scheduled update fires, `scheduled_update` sees `AIR` and returns an empty outcome, canceling the explosion cleanly.

### 4.2 Explosion Scan Order and Rules
- When `scheduled_update` runs on `TNT_PRIMED` at `pos`:
  1. Remove the primed TNT at `pos` (`TNT_PRIMED -> AIR`).
  2. Scan all integer offsets `(dy, dz, dx)` with `dy in -4..=4`, `dz in -4..=4`, `dx in -4..=4` in strictly ascending `(dy, dz, dx)` order (YZX order matching `zc-world` memory layout), skipping `(0, 0, 0)` and any offset with `dx*dx + dy*dy + dz*dz > 16` (`TNT_EXPLOSION_RADIUS^2`).
  3. Compute `target` via `checked_add` on each coordinate; skip if overflow or `!is_loaded_in_bounds(world, target)` (clips cleanly at unloaded chunk borders and `MIN_Y..=MAX_Y`).
  4. Classify `target_state = world.get_block(target)`:
     - `AIR`: skip.
     - `TNT_PRIMED`: keep its existing fuse; skip (neither destroyed nor re-scheduled).
     - `TNT` (unprimed): chain-prime (`TNT -> TNT_PRIMED`) and schedule `target` with `delay_ticks = tnt_chain_fuse_ticks(target)` and `priority = PRIORITY_TNT_EXPLOSION` (`0`).
     - Fluids (`builtin::fluid_kind(s).is_some()` or `def.render_layer == RenderLayer::Fluid`): survive and shield nothing in v1; skip.
     - Other registered blocks: destroy (`-> AIR`) iff `def.hardness >= 0.0 && def.hardness < 50.0`. `BEDROCK` (`-1.0`), `OBSIDIAN` (`50.0`), and unknown `BlockStateId`s survive.

### 4.3 Deterministic Chain Fuse Hash
`pub const fn tnt_chain_fuse_ticks(pos: BlockPos) -> u64`:
- Computes 64-bit FNV-1a (`offset = 0xcbf29ce484222325`, `prime = 0x0100000001b3`) over the 12 little-endian bytes `[pos.x.to_le_bytes(), pos.y.to_le_bytes(), pos.z.to_le_bytes()]`, followed by a `SplitMix64` finalizer (`x ^= x >> 30; x *= 0xbf58476d1ce4e5b9; x ^= x >> 27; x *= 0x94d049bb133111eb; x ^= x >> 31`).
- Returns `10 + (hash % 21)` (`10..=30` ticks, inclusive). Pure `const fn`, zero RNG state, platform-independent.

### 4.4 Wake-ups and Exact Caps
- Pass 1 wakes 6 cardinal neighbors of every edited cell in `NEIGHBOR_ORDER` (fluids, falling blocks, redstone, unprimed TNT, pistons).
- Pass 2 wakes distance-2 reactive redstone cells through adjacent surviving solid conductors whenever a destroyed cell was a power source or powered wire.
- Deduplication uses a stack-allocated grid covering `[-6..=6]^3` (`2,197` entries, `u16` index into `outcome.schedule`, `0` = absent) for O(1) lookup and deterministic insertion order with zero hash-map usage.
- Caps:
  - `MAX_TNT_EXPLOSION_EDITS = 257` (exact lattice-point count of `dx^2 + dy^2 + dz^2 <= 16`; strictly `<= 300`).
  - `MAX_TNT_EXPLOSION_SCHEDULES = 512`.

---

## 5. Piston Design (Pinned v1)

### 5.1 Facing and Power
- Facing `0..=5` maps via `direction_from_facing(facing)` (`0=Up, 1=Down, 2=South, 3=North, 4=East, 5=West`, matching `Direction::index()`).
- `is_piston_powered(world, registry, pos, facing)` checks all 5 cardinal directions `dir != facing` using `redstone::is_neighbor_powering`. Power arriving through `pos + facing` (the head cell) never counts.

### 5.2 Block Classification
For any loaded, in-bounds `state`:
- **Empty**: `AIR`. Terminates the push line.
- **Poppable**: fluids (`fluid_kind.is_some()` or `RenderLayer::Fluid`), `REDSTONE_WIRE_0..=15`, `TORCH`, `REDSTONE_TORCH`, `REDSTONE_TORCH_OFF`, `LEVER_OFF`, `LEVER_ON`. Popped to air (no drops) when overwritten by a pushed block or piston head; does **not** count toward the 12-block push limit and terminates the push line.
- **Immovable**: `BEDROCK`, `OBSIDIAN`, any block with `hardness < 0.0 || hardness >= 50.0`, extended piston bases (`is_piston_base && piston_is_extended`), piston heads (`is_piston_head`), `TNT_PRIMED`, and unknown `BlockStateId`s. Blocks extension; cannot be pulled by sticky pistons.
- **Movable**: all other registered blocks with `hardness in [0.0, 50.0)` (full cubes, slabs, lantern, unprimed TNT, retracted piston bases).

### 5.3 Extend (`!extended && powered`)
1. Validate `head_pos = pos.checked_offset(facing)` is loaded and in-bounds, and that `extended_base` and `head_state` are registered in `registry`.
2. Walk forward from `head_pos` along `facing`, collecting up to `PISTON_PUSH_LIMIT` (`12`) consecutive `Movable` blocks:
   - Out-of-bounds, unloaded chunk, `Immovable`, or a 13th `Movable` block aborts silently with empty `BehaviorOutcome` (zero partial edits).
   - `Empty` or `Poppable` terminates the scan and succeeds.
3. Commit in reverse order (farthest pushed block first) so each modified cell is written once:
   - For `i` in `(0..pushed.len()).rev()`: write `pushed[i].state` to `pushed[i].pos + facing`.
   - Write `head_state` to `head_pos`.
   - Write `extended_base` to `pos`.
4. Wake all moved blocks themselves (e.g., pushed sand falls, pushed TNT checks power, pushed lamps/retracted pistons react) and eligible 6-neighbors of every edited cell; if the termination cell popped a powered wire, wake torches on adjacent solid conductors. Re-schedule `pos` only if `is_piston_powered` became `false`.

### 5.4 Retract (`extended && !powered`)
1. Validate `retracted_base` is registered in `registry`.
2. If `head_pos = pos.checked_offset(facing)` is loaded/in-bounds and holds a piston head:
   - If `sticky` and `pull_pos = head_pos.checked_offset(facing)` is loaded/in-bounds and `Movable`: write `pull_state` to `head_pos` and `AIR` to `pull_pos`.
   - Otherwise: write `AIR` to `head_pos` (retract without pulling).
3. Write `retracted_base` to `pos`.
4. Wake all edited cells (including a pulled block at `head_pos`) and their eligible 6-neighbors (skipping `pos` unless `is_piston_powered` became `true`).

### 5.5 Exact Piston Caps
- `MAX_PISTON_EDITS = 26` (brief theoretical bound `12 * 2 + head + base`; actual single-write reverse shift commits at most `14` edits for a 12-block push and at most `3` edits for a sticky retract).
- `MAX_PISTON_SCHEDULES = 96` (a 14-cell collinear push wakes at most `77 <= 96` distinct cells).
