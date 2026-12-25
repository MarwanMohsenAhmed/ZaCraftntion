# Wave 11 report — deepslate_coal_ore, nether_gold_ore, spruce_log, birch_log, jungle_log

Date: 2026-12-25 night run. Studied 60/1168 (65 after wave 13
marking), `--` still 0. Registry 209 -> 221 states, tiles 81 -> 85.

## Verdict first

The species descriptor landed - the refactor five analyses
demanded instead of clone #3. Spruce log family is its first new
species: one table row + tiles + items, zero new match arms in
sim/viewer/leaves/meshing. Birch/jungle families queue as data.
Deepslate coal + nether gold rows landed in wave 10's commit.

## The descriptor

`WOOD_SPECIES` in zc-registry: per species `states[form][axis]`
(form log/stripped/wood/stripped-wood, axis x/y/z, 0 = sentinel
for unallocated forms), `map_inner`, `map_bark`, `sound`.
Const helpers `log_family`, `log_family_state`, `is_log`
(Minecraft `#logs`), `stripped_form`, `log_map_color` (stripped
and end grain inner, lying bark bark - stripped-birch proof).
Oak legacy ids (8, 125-135) and pale partial (183-185 wood only)
absorbed as rows; equivalence is test-suite green with oak/pale
behaviour unchanged.

Consumers migrated: meshing `LOG_TILES` parallel table (oak
special arms deleted), sim clicked-face axis generic, viewer axe
strip via `stripped_form` (spruce/pale-wood now strippable where
target exists), leaves anchor via `is_log` - pale_oak_wood beside
oak leaves anchors them now, live bug fixed.

## Spruce family (209-220)

12 states form-major, 2.0/2.0 axe, flammability 5/5, fuel 300 x4
items, map inner 34 / lying bark 26, Faithful tiles 81-84,
species-exact `SPRUCE_LOGS` -> 4 spruce_planks (never oak).
Deferred: spruce leaves/tree/taiga (sapling still stalls stage
1), 4->3 wood recipe + craft priority, charcoal, hanging signs.

## Verification

fmt + clippy `-D warnings` clean, full workspace tests pass.
Next waves are data rows: birch (2/14, stripped 2), jungle
(10/34), acacia (15/11), cherry (36/43, CherryWood sound),
dark oak (26/26), pale completion (14/11), mangrove (28/34) -
each 12 states + 4 tiles + 4 items + recipe group.
