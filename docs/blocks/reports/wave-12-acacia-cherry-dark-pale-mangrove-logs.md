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
