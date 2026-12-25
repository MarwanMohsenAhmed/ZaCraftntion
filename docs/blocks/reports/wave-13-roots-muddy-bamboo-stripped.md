# Wave 13 report — mangrove_roots, muddy_mangrove_roots, bamboo_block, stripped_spruce_log, stripped_birch_log

Date: 2026-12-25 night run. Studied 80/1168 (85 after wave 17
marking), `--` still 0. Registry 302 -> 314 states, tiles 112 -> 121.
Stripped spruce/birch landed inside their families (waves 11-12).

## Verdict first

Bamboo pillar, roots paradox and muddy pillar landed; mud pulled
forward so the roots recipe is testable. The wave-16 guard test
immediately caught a repeat of the silent item-insert failure -
fixed by appending at ITEMS end, guard green.

## Per block

- **bamboo_block + stripped** (302-307): descriptor row with
  `in_logs_tag: false, planks_yield: 2` - pillar mechanics
  (axis placement, strip, meshing) generic, but does NOT anchor
  leaves, yields 2 planks via `BAMBOO_BLOCKS`, 9 bamboo -> block,
  bamboo material item, map 18/7 stripped 18, BambooWood sound,
  fuel 300. No charcoal (furnace data later). Deferred: stalk
  plant source, scaffolding/sign/shelf consumers.
- **mangrove_roots** (308 dry / 309 waterlogged): cutout lattice,
  opacity 1, FULL cube collision, hardness/blast 0.7, axe, map
  34, flammability 5/20 dry 0/0 waterlogged, spawn surface true,
  fuel 300, own sound type. Not #logs: no planks/anchor/support
  (sapling support excludes it, negative by construction).
  Deferred: waterlogging mechanics (placement into source,
  contained flow, break-leaves-source), redstone conductor flag
  (cutout derivation would break conduction - schema flag next),
  root placer/swamp.
- **muddy_mangrove_roots** (310-312): dirt-family pillar 0.7
  shovel opaque map 34 all axes, axis end tiles, recipe
  mud + roots, sapling support on all axes. Not descriptor log.
- **mud** (313, pulled forward): 0.5 shovel cube, map 34,
  own sound. Deferred: packed mud/mud bricks, dripstone drying,
  swamp generation.

## Verification

fmt + clippy `-D warnings` clean, full workspace tests pass
including key-resolution guard.
