# Wave 9 report — water, lava, suspicious_sand, red_sand, suspicious_gravel

Date: 2026-12-25 night run. Studied 50/1168 (55 after wave 11
marking), `--` still 0. Registry 204 -> 205 states, tiles 76 -> 77.

## Verdict first

The numeric traps landed; the two suspicious blocks are honestly
deferred as a family (block-entity loot + brush + structures is
their real wave, shipping inert rows now would fake parity).
Gravity wake scheduling is finally schema-driven.

## Per block

- **red_sand** (204): 0.5/0.5 shovel, gravity, map 15 COLOR_ORANGE
  (not sand's 2), Faithful tile, self-drop incl. falling-break.
  The blocker was wake scheduling: `update_delay`/
  `schedule_request_for`/`neighbor_changed` now take the registry
  and wake any `props.gravity` block - red sand, suspicious
  blocks, concrete powder and anvil all inherit. Exact test:
  RED_SAND delay == SAND delay. Deferred: badlands generation,
  smelt-to-clear-glass (furnace), TNT recipe (gunpowder), red
  sandstone/concrete-powder negative recipes recorded.
- **lava**: tick delay 15 -> 30 (Minecraft overworld; 10 ultrawarm
  needs dimensions), Survival player now takes 4 HP/10 ticks with
  feet or eye in lava (was zero - analysis headline). Deferred:
  fire ticks/ignition, slope seeking, falling-state heights,
  bucket/cauldron, mob damage retune 4/10 ticks + burning.
- **water**: no code change this wave - core verified exact
  (delay 5, opacity 1, tint, infinite source, contact rules).
  Deferred with plan: slope-seeking spread, falling state,
  current push, drowning, bucket, wash-away via outcome.drops,
  waterlogging semantics.
- **suspicious_sand / suspicious_gravel**: DEFERRED as family.
  Rows would be trivial (dusted 0-3, 0.25, drops nothing, push
  Destroy) but identity is block-entity loot + brush interaction
  + structure generation, none of which exist; falling must
  always break itemless (current falling would leak the item).
  Land with block-entity-lite + brush wave.

## Verification

fmt + clippy `-D warnings` clean, full workspace tests pass
(schedule_request_for const test rewritten for registry schema).
Next: wave 10 ore rows (deepslate variants + SoundGroup::Deepslate,
map 59) and wave 11 spruce log family via species descriptor -
analyses demand descriptor over clone #3.
