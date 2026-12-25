# Wave 12 report — acacia_log, cherry_log, dark_oak_log, pale_oak_log, mangrove_log (part 1)

Date: 2026-12-25 night run. Studied 65/1168 (70 after wave 14
marking), `--` still 0. Registry 221 -> 269 states, tiles 85 -> 101.

## Verdict first

The descriptor paid off immediately: birch, jungle, acacia and
cherry families landed as pure data rows (12 states + 4 tiles +
4 items + recipe group each) via a species-adder script, zero new
match arms. Dark oak, pale completion and mangrove follow in
part 2. One live bug caught by stripped_dark_oak analysis and
fixed generically: axis-variant keys dropped a nonexistent item
key, so lying logs dropped nothing - default drop is now the
base key before `/`.

## Per species

- **birch** (221-232): map inner 2 / white bark 14, stripped 2
  all axes via descriptor rule.
- **jungle** (233-244): map 10/34. Cocoa supports on all four
  jungle forms (stripped analysis correction) - predicate is
  species identity, recorded for cocoa wave.
- **acacia** (245-256): map 15/11, stripped 15 all axes.
- **cherry** (257-268): map 36/43 (not pink), `CherryWood` sound
  finally wired. Branching tree + pink leaves deferred.
- All: 2.0/2.0 axe, flammability 5/5, fuel 300, species-exact
  planks recipes, Faithful tiles, strip/anchor/axis generic.
- `BUILTIN_DEFS` const -> static (large array clippy threshold).

Deferred per species: leaves (28 states each), tree placers,
biomes, 4->3 wood recipes, hanging signs/shelves, charcoal.

## Verification

fmt + clippy `-D warnings` clean, full workspace tests pass.

## Part 2 — dark oak, mangrove, pale completion, map_wood fix

Registry 269 -> 302 states, tiles 101 -> 112. All nine overworld
species now have complete 12-state families.

- **dark_oak** (269-280): degenerate map 26 every form/axis.
- **mangrove** (281-292): map 28/34, stripped 28. Roots cluster
  deferred (not #logs, no planks - negative rules recorded).
- **pale_oak completion** (293-301): log/stripped/stripped-wood
  fill descriptor sentinel cells; pale wood finally strippable,
  craftable, anchoring. Map 14/11, stripped 14. Tiles 109-111.
- **Descriptor amendments** (bamboo analysis): `in_logs_tag` +
  `planks_yield` fields; `is_log` respects tag membership so
  bamboo pillar will not anchor leaves.
- **map_wood correction** (oak_wood analysis): wood form map is
  a per-species constant, underivable from inner/bark - oak 13,
  spruce 34, birch 2, jungle 10, acacia 21, cherry 43, pale 11,
  dark 26, mangrove 28 [verify]. Descriptor `map_wood` field +
  per-form `log_map_color` + key-based props override as single
  authority. Previous lying-wood colours were wrong for 7 species.
- **4 log -> 3 wood + 4 stripped -> 3 stripped wood** recipes,
  all nine species, exact form (mixed refuses). Placed after
  planks recipes: one-key craft picks planks first until grid/
  chooser exists - documented owner decision, not faked.
- Creative inventory variant hiding is semantic now (log axis
  variants + sapling stage1 via descriptor), not an id list.
