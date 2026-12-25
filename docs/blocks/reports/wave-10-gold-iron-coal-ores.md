# Wave 10 report — gold_ore, deepslate_gold_ore, iron_ore, deepslate_iron_ore, coal_ore

Date: 2026-12-25 night run. Studied 55/1168 (60 after wave 12
marking), `--` still 0. Registry 205 -> 209 states, tiles 77 -> 81.
(Wave 11 blocks deepslate_coal/nether_gold landed in same commit
family - their rows are the deepslate/nether pattern below.)

## Verdict first

Plain ore rows were already exact; the deepslate variants and
nether gold landed as rows with every clone trap defused
explicitly. Generation and the smelting economy remain the real
gaps - raw ores are dead ends until the furnace wave.

## Per block

- **gold/iron/coal ore**: verified exact (3/3, tiers iron/stone/
  wood, raw drops, break ticks match Wiki table). Coal fuel was
  fixed to 1600 in wave 8. Deferred: XP 0-2 coal (no XP system),
  Fortune/Silk, generation batches vs invented bands, furnace.
- **deepslate_gold/iron/coal ore** (205-207): hardness 4.5, blast
  3 (not scaled), map 59 DEEPSLATE, new `SoundGroup::Deepslate`
  (+ `CherryWood` reserved from wave-12 analysis), same tiers/
  drops as plain (coal variant still any pickaxe, XP later).
  Creative-only until deepslate host layer exists (BLOCK-LIST
  1142) - explicitly NOT emitted by a Y<0 hack, which would
  invert deepslate coal rarity.
- **nether_gold_ore** (208): any pickaxe (wood tier - opposite of
  gold_ore), drops 2-6 `zc:gold_nugget` (new item, counted loot
  roll), map 35 [verify]. Deferred: Nether dimension, piglin
  anger, ingot 9<->1 recipes.
- Ore props arm rewritten explicit per-key: the old fallthrough
  (iron tier + diamond drop for any new ore) is gone.

## Verification

fmt + clippy `-D warnings` clean, full workspace tests pass.
Next: wave 11 spruce log family on the species descriptor
(analyses unanimous: descriptor, not clone #3), migrating oak +
pale and fixing the oak-only leaves anchor.
