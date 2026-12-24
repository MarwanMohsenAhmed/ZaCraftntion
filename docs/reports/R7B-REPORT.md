# R7b Report: Command-Block Triggers in `zc-behavior`

## 1. Semantics As Implemented

- **`BehaviorOutcome::triggers: Vec<BlockPos>`:** Added to `BehaviorOutcome` (default empty); `BehaviorOutcome::is_empty()` checks `edits`, `schedule`, and `triggers`. `BehaviorEngine` remains stateless (`32` bytes). No dependency on `zc-commands` or `zc-sim`.
- **State layout (`zc-registry` `88..=123`):** Consumes `builtin::{command_block_state, is_command_block, command_block_kind, command_block_powered, command_block_facing}` (`kind`: `0 = impulse`, `1 = chain`, `2 = repeat`; `facing`: `0..=5`; `hardness = -1.0`).
- **Scheduling & priority:** `COMMAND_BLOCK_TICK_DELAY = 1` tick, `PRIORITY_COMMAND_BLOCK = -3` (`FALLING -10 < TNT_PRIME -6 < REDSTONE -5 < PISTON -4 < COMMAND_BLOCK -3 < FLUID 0 == TNT_EXPLOSION 0`). Included in `is_redstone_reactive`, `update_delay`, `update_priority`, `BehaviorEngine::update_delay`, and `BehaviorEngine::neighbor_changed`. `neighbor_changed` never triggers directly.
- **Power & non-conduction:** `is_command_block_powered` reuses `is_lamp_powered` (adjacent source, wire `> 0`, or strongly powered solid; weak power does not trigger). Excluded from `is_redstone_conductor` and from `neighbor_changed`'s second-hop solid-conductor bridge, so command blocks never conduct redstone.
- **Piston & TNT protection:** `classify_piston_block` explicitly guards `builtin::is_command_block(state)` as `Immovable` alongside `hardness = -1.0`; TNT blast destructibility skips `hardness < 0.0`, leaving command blocks intact.
- **Impulse (`kind = 0`):** Rising edge (`is_powered && !was_powered`) commits powered bit, wakes direct reactive neighbors, and emits `pos` in `triggers`. Falling edge (`!is_powered && was_powered`) clears powered bit and wakes direct reactive neighbors with no trigger. Steady state returns empty `BehaviorOutcome` (zero heap allocations); queue settles.
- **Repeat (`kind = 2`):** Powered emits `pos` in `triggers`, sets powered bit if unset (waking direct reactive neighbors on rising edge only), and self-reschedules `(pos, delay = 1, priority = -3)`. Steady-state powered ticks emit `0` edits, `1` trigger, `1` schedule. Depower clears powered bit if set with no trigger and no reschedule; queue empties.
- **Chain (`kind = 1`):** Never triggers from power in `zc-behavior`; mirrors its powered bit (with reactive neighbor wakeups on change) so state stays honest. Composition root walks chain blocks along `facing` with a cap and cycle guard when the block behind (`pos - facing`) triggers.
- **Borders & custom registries:** Clips cleanly at unloaded chunk borders and `MIN_Y..=MAX_Y`; missing chunk or out-of-bounds returns empty outcome; checks `registry.contains_id(desired_state)` before mutating or triggering.

## 2. Caps

| Metric | Cap Constant | Value | Worst-Case Command Block |
|---|---|---:|---:|
| Triggers per `scheduled_update` | `MAX_TRIGGERS_PER_UPDATE` | `1` | `1` (impulse rising edge / powered repeat); `0` for chain & all other blocks |
| Triggers per `neighbor_changed` | *(never triggers)* | `0` | `0` |
| Edits per `scheduled_update` | `MAX_EDITS_PER_UPDATE` | `5` | `1` (powered-bit flip; `0` steady state) |
| Schedules per `scheduled_update` | `MAX_SCHEDULES_PER_UPDATE` | `19` | `7` (6 reactive neighbors on bit flip + 1 repeat self-reschedule; `1` steady-state repeat) |
| Schedules per `neighbor_changed` | `MAX_SCHEDULES_PER_NEIGHBOR_CHANGE` | `25` | `25` (unchanged geometric bound) |

## 3. Verification Results

Verified in sandbox VM (`Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, Linux `6.12.105+ x86_64`, `rustc 1.100.1`, `cargo 1.100.1`) against labelled `zc-registry` (124 builtin states) and `zc-world` test doubles. Rust edition `2021` (zero `let`-chains), `#![forbid(unsafe_code)]`, zero external dependencies.

- **`cargo fmt -p zc-behavior -- --check`**: PASS (0 diffs).
- **`cargo clippy -p zc-behavior --all-targets -- -D warnings -W clippy::pedantic`**: PASS (0 warnings, 0 errors).
- **`cargo test -p zc-behavior`**: PASS (**64 passed, 0 failed, 0 ignored**):
  - `tests/behavior_tests.rs`: 27 passed (unchanged)
  - `tests/redstone_tests.rs`: 11 passed (unchanged)
  - `tests/tnt_piston_tests.rs`: 10 passed (unchanged)
  - `tests/roast_r6_regressions.rs`: 5 passed (unchanged)
  - `tests/command_block_tests.rs`: 10 passed (new R7b suite)
  - `src/lib.rs` doc-test: 1 passed
- **`cargo run --release -p zc-behavior --example bench_behavior`** (sandbox VM numbers only; mutating benches include per-iteration world reset):

| Operation | Ops | Total | Measured Latency |
|---|---:|---:|---:|
| `fluid_step (4-way spread + reset)` | `500,000` | `181.060 ms` | `362.12 ns/op` |
| `fluid_step (stable ocean no-op)` | `500,000` | `77.887 ms` | `155.77 ns/op` |
| `falling_step (1-cell fall + reset)` | `500,000` | `401.489 ms` | `802.98 ns/op` |
| `redstone_wire_line_settle (16-cell + lamp + reset)` | `50,000` | `1,188.289 ms` | `23,765.77 ns/settle` |
| `tnt_explosion (r=4 solid stone, 257 cells + reset)` | `10,000` | `569.805 ms` | `56,980.53 ns/op` |
| `piston_12_push (12 distinct + head + base + reset)` | `200,000` | `841.692 ms` | `4,208.46 ns/op` |
| `repeat_command_block_tick (powered trigger + resched)` | `500,000` | `129.576 ms` | `259.15 ns/op` |

## 4. Deferred Items (Composition Root / Later Stages)

- **Command execution & block-entity storage (`zc-game` / viewer, Muse):** Storing command strings, executing `BehaviorOutcome::triggers` through `zc-commands::execute` (`PermissionLevel::GAMEMASTER`, `self_target() -> None`), and routing command world edits back into `BehaviorEngine::neighbor_changed` and `zc-lighting`.
- **Chain walking & conditional mode:** Walking chain command blocks along `facing` from a firing predecessor with a per-tick chain length cap and cycle guard, plus conditional-mode success-count checks.
- **Per-tick `(due_tick, pos)` deduplication in queue/drain:** Required in `zc-sim` / composition root so simultaneous lever/neighbor schedules and repeat self-reschedules run each active repeat block at most once per tick.
- **"Always Active" mode & redstone comparators/observers:** Deferred to later stages.

## 5. Package Metadata

`target/` deleted prior to packaging; nothing published or pushed. Deliverable zip `zacraftntion-r7b-command-block.zip` exact byte size and SHA-256 are computed immediately after zipping and reported in chat.
