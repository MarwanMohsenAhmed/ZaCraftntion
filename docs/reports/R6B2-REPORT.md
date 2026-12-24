# R6b2 Completion Report: TNT Explosions and Pistons (`zc-behavior`)

## 1. Summary

Extended the real `crates/zc-behavior` crate with deterministic **TNT explosions** (`src/tnt.rs`) and **normal/sticky pistons** (`src/piston.rs`), reusing the R6b1 redstone power queries in `src/redstone.rs` with zero external dependencies, `#![forbid(unsafe_code)]`, and Rust edition 2021 syntax only. All 39 existing fluid, falling-block, redstone, and doc tests pass unchanged alongside 10 new R6b2 integration tests (49 total).

## 2. Rules Implemented

### TNT (pinned v1)
- **Priming:** Unprimed `TNT` (`id 56`) checks `is_tnt_powered` (directly delegating to `redstone::is_lamp_powered`: adjacent active source, wire `power > 0`, or strongly powered solid). When powered, it transitions to `TNT_PRIMED` (`id 57`) and schedules detonation after `TNT_FUSE_TICKS = 80` ticks (4 s) at `PRIORITY_TNT_EXPLOSION = 0`.
- **Priority separation:** Unprimed `TNT` runs at `PRIORITY_TNT_PRIME = -6` (1 before `PRIORITY_REDSTONE = -5`) so a lever/wire due on the same tick sees `TNT_PRIMED` and never schedules a premature duplicate update. `update_delay(TNT_PRIMED)` is `None`, so primed TNT ignores further power and neighbor changes. Breaking `TNT_PRIMED` before its due tick cancels the explosion (scheduled update finds `AIR`).
- **Explosion & scan order:** Removes center `TNT_PRIMED -> AIR`, then scans offsets `(dy, dz, dx)` in `-4..=4` in strictly ascending `(dy, dz, dx)` (YZX) order, skipping `(0, 0, 0)` and any cell with `dx^2 + dy^2 + dz^2 > 16` (`TNT_EXPLOSION_RADIUS = 4`, at most 257 lattice cells).
- **Hardness & survival:** Registered non-fluid blocks with `hardness` in `[0.0, 50.0)` become `AIR`. `BEDROCK` (`-1.0`), `OBSIDIAN` (`50.0`), unknown states, and fluids (`WATER`/`LAVA`) survive; fluids shield nothing in v1; `AIR` is skipped.
- **Deterministic chain priming:** Unprimed `TNT` inside radius becomes `TNT_PRIMED` with fuse `tnt_chain_fuse_ticks(pos) = 10 + (hash(pos) % 21)` (`10..=30` ticks), where `hash(pos)` is 64-bit FNV-1a over the 12 little-endian bytes of `(x, y, z)` followed by a `SplitMix64` finalizer (zero RNG state). Already-primed `TNT_PRIMED` in radius keeps its original fuse.
- **Wake-ups & clipping:** Every destroyed or chain-primed cell wakes its 6 cardinal neighbors (fluids, falling sand/gravel, redstone, unprimed TNT, pistons), plus distance-2 reactive redstone cells through adjacent surviving solid conductors when a destroyed cell was a power source or powered wire. Deduplicated in O(1) via a stack-allocated `[-6..=6]^3` (`2,197`-slot) grid. Clips cleanly at unloaded chunk borders and `MIN_Y..=MAX_Y`.

### Pistons (pinned v1)
- **Power & timing:** `is_piston_powered` reuses `redstone::is_neighbor_powering` across the 5 cardinal directions `dir != facing` (`0=Up, 1=Down, 2=South, 3=North, 4=East, 5=West`, matching `Direction::index()`). Power arriving through the piston's own head cell (`pos + facing`) is ignored. Delay `PISTON_TICK_DELAY = 2` ticks, priority `PRIORITY_PISTON = -4`. Piston bases and heads are excluded from `is_redstone_conductor`.
- **Extend (`!extended && powered`):** Atomically validates and shifts up to `PISTON_PUSH_LIMIT = 12` movable blocks (`hardness in [0.0, 50.0)` full cubes and props, including unprimed `TNT` and retracted piston bases) one cell along `facing`, places the matching piston head (`82..=87`) at `pos + facing`, and sets the base to extended. Fluids, wire, torches, and levers in the line are popped to `AIR` (no drops), do not count toward the 12, and terminate the push line. Immovables (`BEDROCK`, `OBSIDIAN`, hardness outside `[0.0, 50.0)`, extended piston bases, piston heads, `TNT_PRIMED`, unknown states), unloaded/OOB cells, or a 13th movable block fail silently with zero partial edits and retry on the next neighbor change.
- **Retract (`extended && !powered`):** Removes the piston head at `pos + facing` (if present) and sets the base to retracted. Sticky pistons pull the block at `pos + 2 * facing` into `pos + facing` iff loaded, in-bounds, and movable; otherwise retract without pulling. Normal pistons leave it.
- **Wake-ups:** Moved/pulled blocks and eligible 6-neighbors of every edited cell are scheduled (plus torches on adjacent conductors when popping a powered wire). A pushed retracted piston keeps its state.

## 3. Exact Per-Call Caps

| Operation | Max Edits | Max Deduplicated Schedules | Notes |
|---|---|---|---|
| Fluid / falling / redstone update | `MAX_EDITS_PER_UPDATE = 5` | `MAX_SCHEDULES_PER_UPDATE = 19` | Unchanged from R6a/R6b1 |
| `neighbor_changed` | — | `MAX_SCHEDULES_PER_NEIGHBOR_CHANGE = 25` | Unchanged (`1 + 6 + 18`) |
| TNT explosion | `MAX_TNT_EXPLOSION_EDITS = 257` | `MAX_TNT_EXPLOSION_SCHEDULES = 512` | Exact sphere lattice count `257 <= 300` |
| Piston extend / retract | `MAX_PISTON_EDITS = 26` | `MAX_PISTON_SCHEDULES = 96` | Single-write shift emits `<= 14` edits (`<= 3` on sticky retract); collinear wakeups `<= 77` |

## 4. Verification Results (Sandbox VM)

Environment: `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, Linux `6.12.105+ x86_64`, `Intel(R) Xeon(R) Platinum 8481C` (2 vCPU), verified against labelled `zc-registry`/`zc-world` test doubles (discarded before packaging).

- **Formatting (`cargo fmt -p zc-behavior -- --check`):** PASS (0 diffs).
- **Clippy pedantic (`cargo clippy -p zc-behavior --all-targets --no-deps -- -D warnings -W clippy::pedantic`):** PASS (0 warnings, 0 errors).
- **Full test suite (`cargo test -p zc-behavior`):** **49 passed, 0 failed, 0 ignored**:
  - `src/lib.rs` unit tests: 0
  - `tests/behavior_tests.rs` (unchanged R6a): 27 passed
  - `tests/redstone_tests.rs` (unchanged R6b1): 11 passed
  - `tests/tnt_piston_tests.rs` (new R6b2): 10 passed
  - Doc-tests (`src/lib.rs`): 1 passed
- **Release benchmark (`cargo run --release -p zc-behavior --example bench_behavior`):**

| Benchmark | Ops | Total | Measured Latency | Total Edits |
|---|---:|---:|---:|---:|
| `fluid_step (4-way spread + reset)` | `500,000` | `97.949 ms` | `195.90 ns/op` | `2,000,000` |
| `fluid_step (stable ocean no-op)` | `500,000` | `31.939 ms` | `63.88 ns/op` | `0` |
| `falling_step (1-cell fall + reset)` | `500,000` | `189.122 ms` | `378.24 ns/op` | `1,000,000` |
| `redstone_wire_line_settle (16-cell + lamp + reset)` | `50,000` | `518.722 ms` | `10,374.45 ns/settle` | `800,000` |
| `tnt_explosion (r=4 solid stone, 257 cells + reset)` | `10,000` | `246.447 ms` | `24,644.65 ns/op` | `2,570,000` |
| `piston_12_push (12 distinct + head + base + reset)` | `200,000` | `386.445 ms` | `1,932.22 ns/op` | `2,800,000` |

## 5. Deferred Items

- Repeaters, buttons, pressure plates, observers, comparators, and command blocks.
- Entity damage, knockback, primed-TNT physics entities, and block item drops (`zc-entities`).
- Fluid blast attenuation/shielding, piston quasi-connectivity, slime/honey multi-block glue, and animated moving-block transition states.

## 6. Deliverable Package

Archive: `zacraftntion-r6b2-tnt-piston.zip` (no `target/`, no discardable test doubles). Contains:
- `crates/zc-behavior/` (real extended crate source, tests, benchmark example, `Cargo.toml`)
- `docs/guides/zc-behavior.md` (updated library guide)
- `docs/R6B2-DESIGN-NOTE.md` (design note)
- `R6B2-REPORT.md` (this report)
