# R6a Stage Report: `zc-behavior` (Fluid Flow + Falling Blocks)

## 1. Summary & Rules Implemented

Implemented `crates/zc-behavior` (zero external dependencies, Rust edition 2021, `#![forbid(unsafe_code)]`, English-only, wasm-portable, depends only on `zc-registry` and `zc-world`, no `zc-sim` dependency) plus design note (`R6A-DESIGN.md`) and library guide (`docs/guides/zc-behavior.md`).

### Fluid Rules
- **Level scale**: `8` = source (`FLUID_SOURCE_LEVEL`), water flowing `7..=1` (decay 1/cell, reach 7), lava flowing `3..=1` (reach 3; see Guide Gaps below).
- **Level recomputation (flowing only; sources never decay)**:
  - Same-kind fluid above -> falling column (`7` water / `3` lava, unless already higher).
  - Otherwise max horizontal same-kind neighbor `next_horizontal_level(kind, n_level)` (`0` if none).
  - **Infinite water** (water only, `config.infinite_water`): `>= 2` horizontal water-source neighbors + solid-or-water-source below -> becomes water source (`8`).
  - `desired == 0` -> becomes `AIR`, schedules eligible 6-neighbors, does not spread.
  - `desired < current_level` (decaying) -> writes `desired`, schedules self + eligible 6-neighbors, returns without back-spreading on the decay tick.
  - `desired > current_level` -> writes `desired`, schedules self, runs spread, then schedules eligible 6-neighbors (so newly solidified targets are not spuriously scheduled).
- **Spread**:
  - Downward first: if `pos + Down` is `AIR`, writes falling level (`7`/`3`), schedules `below`, suppresses horizontal spread. If `pos + Down` is same-kind flowing (`< 8`), upgrades to falling level if lower and suppresses horizontal spread. If `pos + Down` is the opposite fluid, runs solidification and schedules eligible 6-neighbors of `below`. If `pos + Down` is same-kind source (`8`), non-replaceable, or out of Y bounds, proceeds to horizontal spread.
  - Horizontal spread in fixed `HORIZONTAL_DIRECTIONS = [South, North, East, West]`: replaces `AIR`, lower-level same-kind fluid, or opposite fluid; never replaces solid blocks, torches, slabs, or lanterns.
- **Water/lava solidification**:
  - Water into lava source -> `STONE`; water into flowing lava -> `COBBLESTONE`.
  - Lava into any water (source or flowing) -> `STONE`.
  - Schedules eligible 6-neighbors of the replaced cell.
- **Stability & borders**: Ocean/lava lake sources surrounded by sources produce 0 edits and 0 schedules (zero heap allocations). Flow stops cleanly at unloaded chunk borders and Y bounds without writing or panicking.

### Falling-Block Rules
- **Blocks**: `zc:sand` and `zc:gravel`.
- **Support**: any block with `has_collision && render_layer != RenderLayer::Fluid` (full cubes, `OAK_SLAB_BOTTOM`, `OAK_SLAB_TOP`, `LANTERN`), plus unknown `BlockStateId`s conservatively.
- **Pass-through**: `AIR`, all fluid states, `TORCH` (overwritten; no drops in R6a).
- **Step**: if `below` is out of Y bounds or unloaded, returns empty outcome (stays put). If pass-through, moves down 1 cell (`AIR` at `pos`, block at `below`), schedules `below`, eligible 6-neighbors of `pos` (waking stacked columns and adjacent fluids), and fluid 6-neighbors of `below`. If supported (landed), returns 0 edits and schedules fluid 6-neighbors of `pos` (preventing stacked-sand re-scheduling ping-pong).

### Tick Delays & Priorities
- `FALLING_TICK_DELAY = 2` ticks, `PRIORITY_FALLING = -10` (runs first on the same tick in `zc-sim`'s min-heap).
- `WATER_TICK_DELAY = 5` ticks, `PRIORITY_FLUID = 0`.
- `LAVA_TICK_DELAY = 15` ticks, `PRIORITY_FLUID = 0`.
- All other blocks: `None`.

## 2. Verification Results (Sandbox VM)

Environment: `Linux 6.12.105+ x86_64`, `Intel(R) Xeon(R) Platinum 8481C` (2 vCPU), `rustc 1.100.1 (20ddd0171 2026-11-25)`. Tested against labelled `zc-registry` and `zc-world` test doubles (discarded before packaging).

| Check | Command | Result |
|---|---|---|
| Format | `cargo fmt -p zc-behavior -- --check` | **PASS** (0 diffs) |
| Clippy | `cargo clippy -p zc-behavior --all-targets -- -D warnings` | **PASS** (0 warnings) |
| Unit / Integration / Doc Tests | `cargo test -p zc-behavior` | **PASS** — 17 integration tests + 1 doc-test passed, 0 failed (`0.01s` + `0.10s`) |

### Benchmark Results (Sandbox-Labelled, `--release`)

Command: `cargo run --release -p zc-behavior --example bench_behavior`  
Machine: Sandbox VM (`Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, Linux `6.12.105+ x86_64`, `rustc 1.100.1`; **not** the target Ryzen 5 3400G / Vega machine; mutating benches include per-iteration world reset):

| Operation | Ops | Total | Latency | Edits |
|---|---|---|---|---|
| `fluid_step (4-way spread + reset)` | `500,000` | `311.519 ms` | `623.04 ns/op` | `2,000,000` |
| `fluid_step (stable ocean no-op)` | `500,000` | `115.265 ms` | `230.53 ns/op` | `0` |
| `falling_step (1-cell fall + reset)` | `500,000` | `426.963 ms` | `853.93 ns/op` | `1,000,000` |

## 3. Public API Summary

- **Constants**: `WATER_TICK_DELAY` (`5`), `LAVA_TICK_DELAY` (`15`), `FALLING_TICK_DELAY` (`2`), `WATER_DECAY` (`1`), `LAVA_DECAY` (`2`), `WATER_FALLING_LEVEL` (`7`), `LAVA_FALLING_LEVEL` (`3`), `PRIORITY_FALLING` (`-10`), `PRIORITY_FLUID` (`0`), `NEIGHBOR_ORDER` (`Direction::ALL`), `HORIZONTAL_DIRECTIONS` (`[South, North, East, West]`), `MAX_EDITS_PER_UPDATE` (`5`), `MAX_SCHEDULES_PER_UPDATE` (`19`), `MAX_SCHEDULES_PER_NEIGHBOR_CHANGE` (`7`).
- **Types**: `BehaviorEdit`, `ScheduleRequest`, `BehaviorOutcome` (`is_empty`), `BehaviorConfig` (`new`, `Default`), `BehaviorEngine` (`new`, `with_config`, `config`, `update_delay`, `schedule_request_for`, `scheduled_update`, `neighbor_changed`).
- **Functions**: `is_falling_block`, `update_delay`, `update_priority`, `falling_level`, `next_horizontal_level`.

## 4. Guide Gaps Found

1. **Lava level scale vs. decay-2 wording (`docs/guides/zc-registry.md` + `R6A-NEON-BRIEF.md`)**: `zc-registry` defines lava source as level `8` and flowing lava states as `3, 2, 1` (`LAVA_LEVEL_3..=1`), while the guide and brief also say "lava decay 2" and require lava to spread through `3, 2, 1`. Literal `level - 2` on `8` yields `6` (unregistered, `fluid_state(Lava, 6) == None`) and `3 - 2 = 1` skips `LAVA_LEVEL_2`. Resolved cleanly via `next_horizontal_level(FluidKind::Lava, level)` mapping `8 -> 3 -> 2 -> 1 -> 0`.
2. **Missing `#[derive(...)]` line on `builtin::FluidKind` (`docs/guides/zc-registry.md`)**: Line 234 lists `pub enum FluidKind { Water, Lava }` without its derived traits. `zc-behavior` uses pattern matching (`same_fluid_kind`) so it compiles regardless of whether `PartialEq` is derived on `FluidKind`.
3. **Architecture table dependency mismatch (`docs/ARCHITECTURE.md`)**: Row 7 lists `zc-behavior` depending on `zc-sim, zc-world`, whereas the R6a brief locks `zc-behavior` to `zc-registry, zc-world` only (no `zc-sim` dependency).

## 5. Deferred Items

- Redstone power/circuitry, TNT ignition/explosions, pistons (R6b).
- Item drops when falling blocks crush torches (`zc-entities`).
- Shortest-path slope-seeking fluid flow (BFS toward nearby drop-offs).
- Waterlogging of non-full blocks and custom-registry fluid definitions.
- Random-tick behaviors (grass spread, leaf decay, crop growth).

## 6. Packaging Note

- `target/` and all temporary test doubles (`crates/zc-registry`, `crates/zc-world`, temporary workspace `Cargo.toml`) were deleted before packaging.
- Archive contains only: `crates/zc-behavior/`, `docs/guides/zc-behavior.md`, `R6A-DESIGN.md`, and `R6A-REPORT.md`.
- Final `zacraftntion-r6a-behavior.zip` byte size and SHA-256 checksum are reported in the delivery handoff message (a zip archive cannot embed its own SHA-256).
