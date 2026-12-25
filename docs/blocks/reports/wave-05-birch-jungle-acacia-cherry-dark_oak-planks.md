# Wave 5 report — birch, jungle, acacia, cherry, dark_oak planks

Date: 2026-12-25 night run. Studied 30/1168 (+ wave 7 saplings in
progress), `--` still 0. Registry 174 -> 179 states, tiles 57 -> 62/64.

## Verdict first

Five planks species landed as data on the generic `_planks` arm, and
the architectural debt every analysis flagged is paid: generic
recipes no longer name oak. A `PLANKS` tag group with summed
mixed-species consumption means 2 oak + 2 birch crafts a crafting
table, spruce alone crafts sticks, and every species is a first-class
ingredient. Bamboo mosaic is correctly NOT in the group.

## Per block (all: 2.0 hardness, blast 3, axe, self-drop, flammability
5/20, fuel 300, Faithful 32/64 tile, item)

- **birch_planks**: map colour 2 SAND (not 12 WATER — clone trap).
- **jungle_planks**: map colour 10 DIRT.
- **acacia_planks**: map colour 15 COLOR_ORANGE.
- **cherry_planks**: map colour 36 TERRACOTTA_WHITE (not pink;
  20 is cherry leaves).
- **dark_oak_planks**: map colour 26 COLOR_BROWN.

Deferred for all five: log/leaves/sapling source chains and biomes
(creative-only until their waves; saplings are wave 7 study), family
shapes (416 states/species, connection engine), fire/furnace
consumers for flammability/fuel data, species slab variants.

## Crafting change

`Recipe.any_of` is now a summed tag-group ingredient: total across
member keys must cover the count, drained in group order
(deterministic). Crafting table (4), sticks (2), oak slab (3) and
wooden tools (3/3/1/2 planks) all consume `PLANKS`. Exact test:
2 oak + 2 birch -> crafting table, both stacks emptied; spruce x2 ->
4 sticks.

## Verification

fmt + clippy `-D warnings` clean, full workspace tests pass.
Atlas 62/64: wave 6 (pale oak wood/planks, mangrove, bamboo, mosaic)
needs 5 tiles and overflows — atlas growth (16x16 grid + tint-mask
widening past u64) lands first in wave 6. Owner verdict pending.
