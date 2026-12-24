# R6b1 Brief: redstone core in `zc-behavior`

You are Neon. Extend the REAL `crates/zc-behavior` in the package with a
redstone core module. Registry/world/sim are guides-only labelled doubles
(discardable); viewer.rs is read-only composition-root context. Argue the
design briefly in the deliverable, then implement. TNT, pistons, repeater,
button, observer, and command block are LATER substages — do not build them.

## Groundwork already landed (in the guides)

Registry ids 36..=51 = `zc:redstone_wire_0..15` with
`builtin::redstone_wire_power(id) -> Option<u8>`,
`redstone_wire_state(power)`, `is_redstone_wire(id)`; 52 lit redstone
torch (emission 7), 53 unlit; 54 lever off, 55 lever on (no orientation);
23/24 redstone lamp off/lit. Sim right-click toggles a lever and reports a
normal edit; viewer schedules `neighbor_changed` for every edit and drains
the sim queue into `scheduled_update`. Your job: power propagation only.

## Pinned v1 power model (documented simplification of Minecraft)

- Sources: lever_on and lit redstone torch emit power 15.
- Wire power at a cell = max over inputs, where input from an adjacent
  source or strongly-powered solid is 15, from adjacent wire is that
  wire's power; resulting wire power = max(0, best_input - 1) when the
  best input comes from wire, and 15 when directly fed by source/strong
  solid. Equivalently: wire beside a lever is 15, then 14, 13 ... 1,
  then 0 at distance 16. State the exact formula you implement and test
  the full 15..0 decay line.
- Strongly powered solid: a full-cube solid adjacent to a source
  (lever_on / lit torch). Wire on top of or beside a strongly powered
  solid receives 15. A lit lamp is not a conductor.
- Weakly powered: wire with power > 0 weakly powers adjacent solids and
  lamps (lamp lights) but weak power never feeds another wire through a
  solid and never chains.
- Lamp: REDSTONE_LAMP <-> REDSTONE_LAMP_LIT swaps when any adjacent cell
  is wire with power > 0, a source, or a strongly powered solid.
- Redstone torch inverter: torch is lit unless the block BELOW it is
  powered (adjacent-below wire power > 0, source, or strongly powered
  solid below). Lit torch powers adjacent wire/lamp/solids strongly
  EXCEPT the cell below it. Torch state swaps are edits like any other.
- Wire support: wire with no solid full-cube below pops to air on update
  (no drops this stage). Torch/lever support is not enforced in v1.
- Timing: redstone updates delay 1 tick, priority -5 (after falling -10,
  before fluids 0). `update_delay`/`update_priority`/`neighbor_changed`
  must cover wire, torch, lever, lamp so placing/toggling/breaking any of
  them wakes the neighbourhood. Lever itself never changes state in
  behavior; it only wakes neighbours.
- Convergence: local recompute + schedule neighbours on change only.
  Rings, grids, and torch feedback loops must settle or oscillate
  deterministically at 1-tick delay without unbounded per-call work:
  document per-call edit/schedule bounds (extend the existing caps
  honestly) and prove a wire ring reaches a fixed point and a torch
  feeding its own support oscillates with period 2 ticks, bounded.
- Unloaded chunks / out of bounds: never write or schedule across.
- Determinism: fixed neighbour order, no hash maps/floats/clocks.

## Tests required (minimum)

- Lever -> straight wire line: exact powers 15,14,...,1,0 at cells 1..16;
  lamp at the end lights; toggling lever off depowers everything to 0
  and lamp unlights.
- Wire branch/T junction and ring reach stable fixed point (queue empties).
- Strong power: lever beside stone block, wire on top of the stone = 15;
  weak power: wire beside stone does NOT power wire on the other side.
- Torch inverter: torch on stone with lever-powered wire under the stone
  turns off; removing power relights it; torch powers wire beside it to
  15 but not the cell below.
- Torch feedback oscillator period/bounds as above.
- Wire pops when support broken; wire beside unloaded chunk stops.
- Lamp lit by source directly, by weak wire, by strong solid; unlights.
- Determinism: scripted build/toggle sequence twice = identical edits.
- Existing fluid/falling tests all still pass unchanged.

## Deliverable

ONE zip `zacraftntion-r6b1-redstone.zip`: `crates/zc-behavior` (real
source extended), updated `docs/guides/zc-behavior.md` (power model,
formula, bounds, wiring), design note, `R6B1-REPORT.md` (model as
implemented, exact fmt/clippy/test/bench, API additions, deferred items,
zip size + SHA-256). Edition 2021, forbid unsafe, zero external deps,
English. Delete target/, publish nothing. Bench one wire-line settle.
