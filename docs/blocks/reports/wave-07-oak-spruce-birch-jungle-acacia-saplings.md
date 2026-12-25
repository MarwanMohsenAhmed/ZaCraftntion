# Wave 7 report — oak, spruce, birch, jungle, acacia saplings

Date: 2026-12-25 night run. Studied 40/1168 (45 after wave 9
marking), `--` still 0. Registry 186 -> 196 states, tiles 67 -> 72.

## Verdict first

Three shared systems landed, not five rows: `BlockShape::Cross`
(diagonal cutout quads, no collision, 12/16 targeting box), plant
support (placement gate + scheduled pop with item drop through the
new `BehaviorOutcome.drops` channel - fluid wash-away reuses it),
and sapling growth (brightness >= 9 above, 1/7 random-tick roll,
stage 0 -> 1 -> tree). Oak grows a real tree today; the other four
species advance stage and wait for their log/leaves waves rather
than growing the wrong tree.

## Per block (all: stage 0/1 states, hardness/blast 0, Cross,
opacity 0, map 7, grass sound, flammability 30/60, random tick,
push Destroy, self-drop, fuel 100, Faithful tile, soil support
dirt/grass/coarse/podzol)

- **oak_sapling** (186/191): full loop - leaves drop it, plantable
  (material item converted to block item in place), grows oak
  (trunk 4-6, radius-2 canopy x2 with corner skips, radius-1,
  plus top; clearance abort stays stage 1). Exact test: stage1 +
  light 15 + forced roll -> log column + leaves, >20 edits.
- **spruce/birch/jungle/acacia saplings** (187-190/192-195): rows,
  items, tiles, support/pop, stage advance. Deferred: species
  trees (log family 12 + leaves 28 each), 2x2 mega spruce/jungle,
  jungle leaves 2.5% sapling rate, biomes.
- Support pop exact test: birch sapling on air -> air + drop
  `(pos, "zc:birch_sapling")` through outcome.drops; viewer spawns
  the item entity in both scheduled and random-tick paths.

Deferred systems: bone meal (no item/use system), fancy oak 10%,
bee nests, composting, farmland/mycelium/mud/moss support soils,
XZ plant offset, growth edit-cap measurement on Vega.

## Verification

fmt + clippy `-D warnings` clean, full workspace tests pass.
Next: wave 8 bedrock small fixes + cherry/dark/pale/propagule rows
share this sapling system (MegaOnly descriptor for dark/pale);
wave 9 red_sand + gravity wake scheduling fix, water/lava numeric
fixes.
