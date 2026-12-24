# R7b Design Note: Command-Block Trigger Surface in `zc-behavior`

## 1. Boundary and Dependency Direction

`zc-behavior` remains strictly dependent on `zc-registry` and `zc-world` only. It has **no** dependency on `zc-commands` or `zc-sim`, preserving the one-way dependency DAG locked in the R6/R7 roasts:

- `zc-registry` owns the 36 flat command-block states (`ids 88..=123`, layout `88 + kind*12 + powered*6 + facing`, `kind`: `0 = impulse`, `1 = chain`, `2 = repeat`, `facing`: `0..=5`, `hardness = -1.0`).
- `zc-behavior` owns redstone power detection, powered-bit transitions, self-rescheduling for repeat blocks, non-conduction/immovability/blast-survival invariants, and deterministic trigger emission via `BehaviorOutcome::triggers: Vec<BlockPos>`.
- The composition root (`zc-game` / viewer, wired by Muse) owns command-block entity storage (command text, last output, conditional flag), drains `BehaviorOutcome::triggers`, invokes `zc-commands::execute` at `PermissionLevel::GAMEMASTER` (`self_target() -> None`), walks chain command blocks along `facing` with a cap and cycle guard, and feeds command-driven world edits back into `BehaviorEngine::neighbor_changed` and `zc-lighting`.

## 2. Trigger Surface and State Machines

`BehaviorOutcome` gains `pub triggers: Vec<BlockPos>` (default empty), and `BehaviorOutcome::is_empty()` checks `edits`, `schedule`, and `triggers`. `BehaviorEngine` remains stateless and `32` bytes (pinned by existing tests).

Power is queried by reusing `is_lamp_powered` directly via `is_command_block_powered` (adjacent active source, wire `power > 0`, or strongly powered solid conductor; weak power never triggers).

| Kind | State IDs | Powered && !bit | Powered && bit | !Powered && bit | !Powered && !bit |
|---|---|---|---|---|---|
| Impulse (`0`) | `88..=99` | Edit bit `1`, wake reactive neighbors, **trigger** | No-op | Edit bit `0`, wake reactive neighbors | No-op |
| Chain (`1`) | `100..=111` | Edit bit `1`, wake reactive neighbors | No-op | Edit bit `0`, wake reactive neighbors | No-op |
| Repeat (`2`) | `112..=123` | Edit bit `1`, wake reactive neighbors, **trigger**, self-reschedule (`1`, `-3`) | **Trigger**, self-reschedule (`1`, `-3`) | Edit bit `0`, wake reactive neighbors | No-op |

- **Impulse** fires strictly on the rising edge and settles to an empty queue.
- **Repeat** fires once per tick while powered with zero world edits and zero neighbor wakeups in steady state, and stops cleanly on depower.
- **Chain** never triggers from redstone power in `zc-behavior`; it mirrors its `powered` bit so block state stays honest while the composition root walks chains from a firing predecessor (`pos - facing`).

## 3. Priority Ordering and TNT Interaction

Command blocks schedule with `COMMAND_BLOCK_TICK_DELAY = 1` tick at `PRIORITY_COMMAND_BLOCK = -3`:

```text
PRIORITY_FALLING (-10)
  < PRIORITY_TNT_PRIME (-6)
  < PRIORITY_REDSTONE (-5)
  < PRIORITY_PISTON (-4)
  < PRIORITY_COMMAND_BLOCK (-3)
  < PRIORITY_FLUID (0) == PRIORITY_TNT_EXPLOSION (0)
```

Running at `-3` ensures redstone signal propagation (`-5`) and piston shifts (`-4`) settle before command blocks sample power on the same tick, while command blocks still execute before fluids (`0`) and primed TNT explosions (`0`) due on that same tick. Because command blocks have `hardness = -1.0` (and are explicitly guarded as `Immovable` in `classify_piston_block`), pistons cannot push or pull them and TNT explosions leave them intact.

## 4. Non-Conduction, Stability, and Queue Deduplication

- **Non-conductor:** `is_redstone_conductor` explicitly excludes `builtin::is_command_block(state)`, and `BehaviorEngine::neighbor_changed` skips command blocks as second-hop solid bridges. Therefore power never relays through a command block to adjacent wires, lamps, pistons, TNT, or other command blocks, and an impulse block feeding a wire/conductor loop back to itself cannot oscillate.
- **Wake-ups without loops:** Powered-bit transitions call `schedule_direct_reactive_neighbors(engine, world, pos, true, &mut outcome)` only when `commit_edit` actually changes the bit (at most 1 edit per edge; 0 edits in steady state). Adjacent reactive neighbors re-evaluate once and settle immediately.
- **Queue deduplication contract for repeat blocks:** Because `BehaviorEngine` is stateless (`32` bytes), `zc-behavior` deduplicates `ScheduleRequest`s within each individual call, but cannot observe prior calls on the same tick. When a lever runs at priority `-5` (scheduling an adjacent repeat block for `tick + 1`) on the same tick the repeat block runs at priority `-3` (self-rescheduling for `tick + 1`), or when a repeat block's command edits an adjacent cell and invokes `neighbor_changed`, the composition root / `ScheduledQueue` **must** deduplicate `(due_tick, pos)` (or skip already-processed `pos` within the same tick) so each active repeat block runs at most once per tick and queue length remains bounded at `O(active repeat blocks)`.

## 5. Caps and Memory Bounds

- `MAX_TRIGGERS_PER_UPDATE = 1`: every `scheduled_update` emits at most 1 trigger; `neighbor_changed` never triggers directly.
- Command-block `edits.len() <= 1 <= MAX_EDITS_PER_UPDATE (5)`.
- Command-block `schedule.len() <= 7 <= MAX_SCHEDULES_PER_UPDATE (19)` (at most 6 reactive neighbors on a powered-bit edge + 1 self-reschedule for repeat; 1 in steady-state repeat; 0 in steady-state impulse/chain).
- `neighbor_changed` remains bounded by `MAX_SCHEDULES_PER_NEIGHBOR_CHANGE = 25`.
- `BehaviorOutcome` is `72` bytes on `x86_64` with zero heap allocations on no-op updates.
