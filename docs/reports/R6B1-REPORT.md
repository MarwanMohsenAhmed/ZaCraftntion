# R6b1 Stage Report: Redstone Core in `zc-behavior`

## 1. Power Model as Implemented

`crates/zc-behavior/src/redstone.rs` implements the pinned v1 redstone core model with zero external dependencies, `#![forbid(unsafe_code)]`, and Rust edition 2021 syntax only:

- **Sources (`15`)**: `LEVER_ON` emits strong power `15` in all 6 cardinal directions (`NEIGHBOR_ORDER`). Lit `REDSTONE_TORCH` emits strong power `15` in all directions **except** `Direction::Down` (`Up, South, North, East, West`). `LEVER_OFF` and `REDSTONE_TORCH_OFF` emit `0`.
- **Conductors**: `is_redstone_conductor` returns `true` for opaque, full-cube, collidable blocks (`is_full_cube() && has_collision && render_layer == RenderLayer::Opaque`), explicitly excluding both `REDSTONE_LAMP` and `REDSTONE_LAMP_LIT` (so lamps never conduct and never emit a 1-tick transient pulse before lighting).
- **Strong power**: A conductor adjacent to `LEVER_ON` (any direction) or lit `REDSTONE_TORCH` (any direction except above) is strongly powered. Adjacent wires receive `15`; adjacent lamps light; a torch above is inhibited. Strong power never chains across two solids.
- **Weak power**: A wire with `power > 0` weakly powers adjacent lamps (lighting them) and adjacent conductors (inhibiting a redstone torch directly above that conductor only). Weak power never feeds another wire or lamp through a solid and never chains.
- **Wire power formula (`compute_wire_power`)**:
  - Adjacent active source (respecting torch downward exclusion) or strongly powered solid -> `15`.
  - Adjacent wire with power `w` -> `w.saturating_sub(1)`.
  - All other neighbors -> `0`.
  - Result = `max` over the 6 loaded, in-bounds cardinal neighbors (yielding exact `15, 14, ..., 1, 0` decay at distances `1..=16`).
- **Redstone lamp**: Swaps `REDSTONE_LAMP <-> REDSTONE_LAMP_LIT` when any adjacent loaded, in-bounds cell is a source powering the lamp, a wire with `power > 0`, or a strongly powered solid.
- **Redstone torch inverter**: Turns `REDSTONE_TORCH_OFF` iff `pos + Down` is a powered wire (`power > 0`), a source powering the torch, a strongly powered solid, or a weakly powered solid; otherwise turns `REDSTONE_TORCH`.
- **Wire support pop**: On update, a wire whose `pos + Down` is not a full-cube solid (`is_full_cube() && has_collision && render_layer != Fluid`) or is out of vertical bounds pops to `AIR` (no drops) and wakes its neighborhood. Torch/lever support is not enforced in v1.
- **Timing & priority**: `REDSTONE_TICK_DELAY = 1` tick, `PRIORITY_REDSTONE = -5` (`PRIORITY_FALLING (-10) < PRIORITY_REDSTONE (-5) < PRIORITY_FLUID (0)`). Levers never change state in `zc-behavior`; on update they only wake their neighborhood.
- **Per-call bounds**:
  - `MAX_EDITS_PER_UPDATE = 5` (unchanged; redstone max = `1`).
  - `MAX_SCHEDULES_PER_UPDATE = 19` (unchanged; fluid max = `19`, redstone max = `18`).
  - `MAX_SCHEDULES_PER_NEIGHBOR_CHANGE = 25` (extended from `7`: `1` self + `6` cardinal + up to `18` distance-2 reactive redstone cells through adjacent solid conductors, deduplicated).
- **Convergence & oscillation**: Wire lines, T-junctions, rings, and 2D grids converge to unique fixed points. The minimal self-inhibiting torch feedback loop (`T -> S (strong) -> W (1 tick) -> B (weak) -> T (1 tick)`) toggles every **2 ticks** (2-tick half-period / 4-tick full ON→OFF→ON cycle) with `<= 1` edit per update and strictly bounded queue size (`<= 4`).
- **Borders & determinism**: Unloaded chunks and out-of-bounds `Y` are never written or scheduled. Fixed `NEIGHBOR_ORDER`, no `HashMap`/`HashSet`, no floats, no wall clock.

## 2. Exact Verification Results

Verified in sandbox Linux VM (`Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, `Linux 6.12.105+ x86_64`, `rustc 1.100.1`, `cargo 1.100.1`, `rustfmt 1.11.0-stable`, `clippy 0.1.100`) against labelled, discardable `zc-registry` and `zc-world` test doubles built from their guides:

1. **Formatting**:
   - Command: `cargo fmt -p zc-behavior -- --check`
   - Result: **PASS** (exit code `0`, zero diffs).
2. **Clippy Pedantic**:
   - Command: `cargo clippy -p zc-behavior --all-targets -- -D warnings` (with workspace `[workspace.lints.clippy] pedantic = "warn"` and `unsafe_code = "forbid"`)
   - Result: **PASS** (exit code `0`, `0` warnings across lib, tests, and bench example).
3. **Full Test Suite**:
   - Command: `cargo test -p zc-behavior`
   - Result: **39 passed, 0 failed, 0 ignored**:
     - `src/lib.rs` unit tests: `0 passed`
     - `tests/behavior_tests.rs` (existing R6a fluid/falling suite, **100% unchanged**): `27 passed, 0 failed`
     - `tests/redstone_tests.rs` (new R6b1 redstone suite): `11 passed, 0 failed`
     - Doc-tests (`src/lib.rs`): `1 passed, 0 failed`
4. **Release Benchmark** (sandbox VM only; includes per-iteration world reset for mutating benchmarks):
   - Command: `cargo run --release -p zc-behavior --example bench_behavior`
   - `fluid_step (4-way spread + reset)`: `500,000` ops | `89.922 ms` | `179.84 ns/op` | `edits=2,000,000`
   - `fluid_step (stable ocean no-op)`: `500,000` ops | `29.777 ms` | `59.55 ns/op` | `edits=0`
   - `falling_step (1-cell fall + reset)`: `500,000` ops | `182.890 ms` | `365.78 ns/op` | `edits=1,000,000`
   - `redstone_wire_line_settle (16-cell + lamp + reset)`: `50,000` settles | `523.613 ms` | `10,472.26 ns/settle` | `edits=800,000`

### Not Verified in Sandbox
- Integration build against the full real workspace (`zc-registry`, `zc-world`, `zc-sim`, `zc-render` viewer binary) — verified here against guide-faithful labelled test doubles only.

## 3. API Additions (`zc-behavior`)

- **Constants**:
  - `REDSTONE_TICK_DELAY: u64 = 1`
  - `PRIORITY_REDSTONE: i8 = -5`
  - `MAX_REDSTONE_POWER: u8 = 15`
  - `MAX_SCHEDULES_PER_NEIGHBOR_CHANGE: usize = 25` (extended from `7`)
- **Const predicates**:
  - `is_redstone_source(state: BlockStateId) -> bool`
  - `is_redstone_torch(state: BlockStateId) -> bool`
  - `is_lever(state: BlockStateId) -> bool`
  - `is_redstone_lamp(state: BlockStateId) -> bool`
  - `is_redstone_block(state: BlockStateId) -> bool`
- **Read-only power query helpers**:
  - `is_redstone_conductor(state: BlockStateId, registry: &Registry) -> bool`
  - `is_strongly_powered_solid(world: &World, registry: &Registry, pos: BlockPos) -> bool`
  - `is_weakly_powered_solid(world: &World, registry: &Registry, pos: BlockPos) -> bool`
  - `compute_wire_power(world: &World, registry: &Registry, pos: BlockPos) -> u8`
  - `is_lamp_powered(world: &World, registry: &Registry, pos: BlockPos) -> bool`
  - `is_torch_inhibited(world: &World, registry: &Registry, pos: BlockPos) -> bool`
- **Extended existing functions (signatures unchanged)**:
  - `update_delay`, `update_priority`, `BehaviorEngine::update_delay`, `BehaviorEngine::schedule_request_for`, `BehaviorEngine::scheduled_update`, `BehaviorEngine::neighbor_changed`.
  - `BehaviorConfig` and `BehaviorEngine` layouts remain `32` bytes unchanged.

## 4. Deferred Items

- TNT, pistons, repeaters, buttons, pressure plates, observers, comparators, and command blocks (later R6b+ / `zc-commands` substages).
- Directional lever/torch attachment and torch/lever support pop.
- Diagonal step-up/step-down wire connections.
- Redstone torch burnout counter.
- Item drops on wire pop (`zc-entities`).

## 5. Deliverable Package

`zacraftntion-r6b1-redstone.zip` contains:
- `crates/zc-behavior/` (real extended crate source, tests, benchmark; no `target/`, no test doubles)
- `docs/guides/zc-behavior.md` (updated library guide)
- `docs/design/R6B1-REDSTONE-DESIGN.md` (design note)
- `R6B1-REPORT.md` (this report)

Final zip byte size and SHA-256 checksum are computed after packaging and reported alongside the download link.
