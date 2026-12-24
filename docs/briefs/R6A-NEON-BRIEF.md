# R6a Brief: `zc-behavior` — fluid flow + falling blocks

You are Neon. Build ONE new library, `zc-behavior`, guides-only handoff:
the package contains guides, not source. Use labelled test doubles for
`zc-registry` / `zc-world` / `zc-sim` matching the documented API, clearly
separable and discarded on integration. Argue the design in a short design
note first (in the deliverable), then implement.

## Context

ZaCraftntion is a Minecraft-style voxel game in Rust, built library by
library. R5 shipped physics + fixed-tick sim + playable viewer and passed
its paired roast. R6a1 (just landed) added flowing-fluid level states to
the registry: source water/lava are level 8, water flows at levels 7..=1,
lava at 3..=1, classified via `builtin::fluid_kind/fluid_level/fluid_state`.
Your stage makes those fluids actually flow and makes sand/gravel fall.
Redstone/TNT/pistons are a later substage with their own roast; do NOT
build them.

## Locked architecture

- New crate `crates/zc-behavior`, zero external dependencies, edition 2021
  syntax only (no let-chains), `#![forbid(unsafe_code)]`, English only,
  wasm-portable, no GPU/window/OS types.
- Dependencies: `zc-registry`, `zc-world` only. Do NOT depend on `zc-sim`:
  the sim owns the scheduled-update queue; behavior returns schedule
  requests and the composition root (viewer) enqueues them. Define your
  own small `BehaviorEdit { pos, old_state, new_state }` and
  `ScheduleRequest { pos, delay_ticks, priority }` types mirroring the sim
  guide's queue contract.
- Ownership: caller owns `World` + `Registry`; behavior borrows
  `&mut World` + `&Registry` per call, never relights/remeshes, reports
  every committed edit in deterministic order.
- Determinism: fixed neighbour order (document it), no wall clock, no
  hash-map outcome dependence, no `mul_add`. Same world + same call
  sequence = identical edits.
- Never write into unloaded chunks or out of Y bounds; flow stops at the
  loaded border. No panics on any world content.

## API shape (refine names, keep the contract)

- `BehaviorEngine` (config + scratch; stateless rules are fine).
- `update_delay(state) -> Option<u64>`: ticks until a block of this state
  should receive a scheduled update (water 5, lava 15, falling sand/gravel
  2, everything else None). Priorities: falling before fluid on the same
  tick; document the numbers.
- `scheduled_update(&mut self, world, registry, pos, tick) -> BehaviorOutcome`:
  inspect the block at `pos`; run one fluid-flow step or one falling step;
  no-op outcome for other blocks.
- `neighbor_changed(...)` or an equivalent helper the viewer calls after
  any edit: returns schedule requests for `pos` and its 6 neighbours whose
  `update_delay` is Some. (The viewer also schedules the edited cell.)
- `BehaviorOutcome { edits, schedule }`, bounded size per call; document
  the bound.

## Fluid rules (pinned)

Level scale: 8 source, 7..=1 flowing. Water decay 1/cell, lava decay 2.
Update delays: water 5 ticks, lava 15 ticks.

One scheduled fluid step at `pos`:
1. Recompute own level if flowing (never decay a source):
   - If the cell above is the same fluid kind, this is a falling column:
     desired level = 7 (water) / 3 (lava), unless already higher.
   - Else desired = max over horizontal same-kind neighbours of
     (neighbour level - decay); if no neighbour feeds it, desired = 0.
   - Infinite-water rule (water only): a flowing cell with 2+ horizontal
     source neighbours and a solid-or-source cell below becomes a source.
   - If desired <= 0 the cell becomes air; if desired != current level,
     set to desired. Report the edit. A cell that dried up does not spread.
2. Spread (only if still fluid after step 1):
   - If the cell below is replaceable, flow down only: below becomes
     level 7 (water) / 3 (lava) falling stream (or stays if already same
     kind at >= that level). No horizontal spread this step.
   - Else spread horizontally into replaceable neighbours at
     (own level - decay), only when that is >= 1 and greater than the
     target's current same-kind level.
3. Replaceable = air, same-kind fluid of lower level, or the other fluid
   (interaction below). Fluids never replace solid blocks, torches, or
   slabs in this stage.
4. Water/lava interaction when one flows into the other:
   - Water into lava source -> stone; water into flowing lava -> cobblestone.
   - Lava into any water -> stone.
   The resulting solid replaces the target cell; report the edit; schedule
   neighbours of the changed cell.
5. Schedule follow-ups: every cell you changed, plus the fluid cell itself
   if it can still spread/decay, gets a schedule request at its fluid
   delay. Deduplicate requests within one outcome deterministically.

Terrain oceans/lava lakes are source blocks; they must remain stable when
scheduled (a source surrounded by sources produces no edits).

## Falling-block rules (pinned)

- Sand and gravel fall. One scheduled step (delay 2 ticks): if the cell
  below is air, fluid, or torch, move the block down exactly one cell
  (edit pair: clear old, write new; if it replaces fluid/torch that cell
  is overwritten, no drops in this stage), then schedule itself again.
- Support = a block with collision that is not fluid (full cubes, slabs,
  lantern). Falling onto a bottom slab rests in the cell above it.
- If below is unloaded or out of bounds, do nothing (no schedule).
- A falling block that lands schedules its neighbours (fluids beside it
  may need to react) — via schedule requests in the outcome.

## Tests required (minimum)

- Water source on flat floor spreads to level 7, then 6... and stops at
  level 1 after 7 cells; exact level map asserted.
- Water poured off a ledge: falls as a column, spreads at the bottom,
  does not spread horizontally mid-air.
- Removing the source: flowing cells decay and dry up completely.
- Infinite water: two sources with one cell between over solid floor
  create a third source.
- Lava spreads slower (delay) and shorter (levels 3,2,1 then stop);
  assert exact reach.
- Water into lava source = stone; into flowing lava = cobblestone;
  lava into water = stone.
- Source ocean surface scheduled repeatedly: zero edits (stability).
- Flow stops at unloaded-chunk border without writing or panicking.
- Sand column: removing support drops the column one cell per step and it
  lands stacked; sand falls through water and rests on the floor;
  gravel on a bottom slab rests above it; sand over unloaded chunk stays.
- Determinism: scripted sequence of edits + scheduled updates run twice
  gives identical edit lists and world hash.
- Outcome bounds: edits/schedule per call never exceed documented caps.

## Deliverable

ONE downloadable zip `zacraftntion-r6a-behavior.zip` containing
`crates/zc-behavior`, `docs/guides/zc-behavior.md` (full guide per
`docs/guides/README.md` format, including viewer wiring example: drain sim
queue -> scheduled_update -> enqueue requests -> relight/remesh edits),
design note, and `R6A-REPORT.md` (rules as implemented, tick delays,
exact fmt/clippy/test/bench results, API summary, guide gaps found,
deferred items, zip size + SHA-256). Delete `target/`, publish nothing.
Bench: one fluid step and one falling step, sandbox-labelled.
