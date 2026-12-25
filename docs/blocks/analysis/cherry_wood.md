# cherry_wood — deep analysis

Block-by-block parity programme. Family spec lives in
`cherry_log.md`; this file confirms only what is wood-specific:
bark-on-all-faces, the `map_wood` 43 constant, `CHERRY_WOOD`
sound, and the crafting/item chain. Sources: minecraft-data Java
26.1 local dump (via `cherry_log.md` §1, dump-verified), Minecraft
Wiki `Wood` infobox + `Map item format` colour table (via
`oak_wood.md` §1.2, checked 2026-12-25), our code at HEAD
`b82881d` (registry 302 states, tiles 112/256).

Headline: the block row is exact and both requested verifications
pass — **map colour is constant 43 TERRACOTTA_GRAY on all axes**
(the bark colour, not inner 36, not pink), and **sound is
`SoundGroup::CherryWood`** in both the descriptor and the props
arm. But the family item chain is broken: **no `zc:cherry_wood`
item row exists** (nor cherry_log / stripped forms — the same
silent omission hit birch, jungle, acacia, dark oak and mangrove),
so mining cherry_wood drops nothing and both its recipes are
unexecutable despite being present as data. That, not the row, is
the gap.

## 1. Minecraft spec (wood-specific, confirmed)

### 1.1 Row

`minecraft:cherry_wood`, block id 76, states 216–218,
`axis ∈ {x,y,z}` default y (`cherry_log.md` §1.1, dump-verified).
Hardness **2.0**, blast **2.0**, `mineable/axe`, no correct-tool
requirement (drops itself by hand, any axis), filterLight 15,
emission 0, opaque full cube, stack 64. Break ticks as cherry_log
(hand 60, wooden axe 30, diamond axe 8). Silk/Fortune no effect.
Tags `cherry_logs`, `logs`, `logs_that_burn`, `mineable/axe`.
Flammability ignite 5 / burn 5 (log class, not planks 5/20), JE
no-direct-lava-ignition, fuel 300 ticks, smelts to charcoal,
note-block bass — all Wiki-generic log rules, no cherry exception
known (`cherry_log.md` §1.3).

Defining trait: **bark texture on all six faces**, including the
axis-perpendicular caps where cherry_log shows end grain. Axis
still rotates bark grain and is preserved by stripping
(cherry_wood → stripped_cherry_wood, same axis, 1 durability,
irreversible, use beats placement), but never changes which
texture a face gets. Placement axis from clicked face
(top/bottom→y, north/south→z, east/west→x), one item, breaking
any axis drops the same item. Generation: cherry trees generate
cherry_log (trunk + branches), never cherry_wood; wood is crafted
4 logs 2×2 → 3, then optionally stripped.

### 1.2 Map colour — `map_wood` 43 = bark, verified

**Cherry wood is 43 TERRACOTTA_GRAY on all three axes.** Wood
form takes a per-species constant (`oak_wood.md` §1.2, two Wiki
reads: `Wood` infobox one colour per species; colour-table wood
entries unqualified where log entries are "(vertical)"). Cherry's
constant is **43**, which equals its bark colour — one of only
two species (with pale oak 11) where wood = bark instead of
inner, and the reason no inner/bark formula generalizes (acacia
21 is neither).

This supersedes `cherry_log.md` §1.2's earlier reading ("wood
inherits the log's axis function", wood axis=y → 36): that was
the pre-`map_wood` hypothesis, and its ⚠ conflict note (colour
table lists unqualified "Wood" under 36 vs Wood infobox 43) is
resolved by `oak_wood.md`'s cross-species table in favour of the
constant. Correct per-form cherry colours:

| Form | axis=y | axis=x/z |
|---|---|---|
| cherry_log | 36 TERRACOTTA_WHITE | 43 TERRACOTTA_GRAY |
| stripped_cherry_log | 36 | 36 |
| **cherry_wood** | **43** | **43** |
| stripped_cherry_wood | 36 | 36 |

Clone/guess traps: inner-copy gives 36 (wrong on every axis —
this is the one form where cherry is never 36), pink guesses
20 COLOR_PINK (leaves/sapling only) and 42 TERRACOTTA_PINK
(nothing cherry) are both wrong, oak arm 13/34 and spruce 34/26
are wrong. The pair-plus-constant (36, 43, 43) must come from
species data.

### 1.3 Sound — `CHERRY_WOOD`, verified as data

Cherry log/wood/planks family uses the dedicated `CHERRY_WOOD`
sound type (added 1.20), distinct from generic wood
(`cherry_log.md` §1.3, Wiki-generic; dump carries no sound
field). Cherry_wood specifically is in that family set — there
is no separate wood-form sound. Family members outside the set:
cherry_sapling has its own `CHERRY_SAPLING` sound (and COLOR_PINK
map colour); cherry_leaves are foliage-class. So the sound fix
scope is: log family + planks → CherryWood, sapling → its own
variant later, leaves untouched.

### 1.4 Recipes

| Recipe | Shape | Result |
|---|---|---|
| 4 cherry_log → cherry_wood | shaped 2×2 | **3** cherry_wood |
| 4 stripped_cherry_log → stripped_cherry_wood | shaped 2×2 | 3 stripped_cherry_wood |
| 1 cherry_wood → cherry_planks | shapeless ⚠ | 4 cherry_planks |

Ingredient exactness as oak (`oak_wood.md` §1.3): four
`cherry_log` only for cherry_wood; stripped/mixed/other-species
refuse (2+2 is neither recipe); 2×2 inventory-grid legal, shaped
(1×4 line refuses in MC). ⚠ Planks-from-wood is Wiki-sourced;
dump lists only `cherry_log → 4 planks` (known tag-flattening).
`#logs` consumers (campfire, smoker, leaf-decay anchor) accept
cherry_wood like any family form — for cherry this includes
anchoring its own canopy.

## 2. ZaCraftntion today

- **Row exists, exact**: `CHERRY_WOOD` 263 (y), 264 (x), 265 (z),
  keys `zc:cherry_wood`, `zc:cherry_wood/axis_x|axis_z`
  (`builtin.rs:117-119`, defs `opaque_cube(…, 2.0, Axe)`).
  Descriptor cherry form 2 = `[264, 263, 265]`, `in_logs_tag:
  true`, `planks_yield: 4`. Creative inventory hides axis
  variants semantically (descriptor axis ≠ 1). No new
  states/tiles needed for this block.
- **Map colour ✓ 43/43/43, via override**: descriptor
  `map_inner: 36, map_bark: 43, map_wood: 43`
  (`builtin.rs:270-280`); `log_map_color` form-2 arm returns
  `map_wood` constant. The per-species props arm alone would
  still give wood axis=y → 36 (`builtin.rs:1588-1601`, axis rule),
  but the descriptor override `log_map_color_for_key` runs after
  the match (`builtin.rs:1909-1911`) and parses
  `zc:cherry_wood[/axis_*]` → form 2 → 43, so registry props are
  correct on all axes. The arm is now dead weight for colour
  (drift risk only, shared with all species); descriptor is the
  single authority, as `oak_wood.md` §4.1 recommended.
- **Sound ✓ as data, ✗ as audio**: descriptor
  `sound: SoundGroup::CherryWood` and props arm
  `p.sound = SoundGroup::CherryWood` agree for the whole log
  family including wood. No audio engine consumes `SoundGroup`
  yet (shared deferral), so this is correctness of data, not
  audible parity. Family remainder: cherry_planks still rides
  the generic planks arm (`SoundGroup::Wood`,
  `builtin.rs:1745-1749` — only bamboo is special-cased) and
  cherry_sapling is generic Grass/map 7; both flagged in
  `cherry_log.md` §1.3, neither is this row.
- **Bark all faces ✓ (tile choice)**: meshing generic log arm,
  `wood = form >= 2` forces `end_face = false`, so all six
  faces × three axes resolve to `LOG_TILES[cherry][1]` =
  `CHERRY_LOG_SIDE` tile 98 (Faithful `cherry_log.png` bundled
  both packs). Stripped wood likewise all stripped-side (100).
  **UV rotation ✗**: fixed unit-corner UVs, bark grain runs the
  wrong way on axis-parallel faces of lying wood (shared pillar
  debt, `oak_wood.md` B3).
- **Item row ✗ — the real gap**: `ITEMS` in `zc-items` has **no**
  `zc:cherry_wood` row — and no `zc:cherry_log`,
  `zc:stripped_cherry_log` or `zc:stripped_cherry_wood` either.
  Root cause: the wave-12 species-adder inserted item rows by
  anchoring on the single-line spruce stripped-wood fuel row,
  which `cargo fmt` had already wrapped multi-line, so the
  insertion silently no-opped while the recipe/group insertions
  succeeded. Same omission for **birch, jungle, acacia, dark oak
  and mangrove** (6 species × 4 forms = 24 rows); oak, spruce
  and pale (hand-added) are complete. Consequences, all live:
  - Mining cherry_wood any axis: drop key `zc:cherry_wood`
    (base-key default, wave-12 fix) resolves via `item_by_key`
    → `None`, `resolve_loot` returns empty. **Drops nothing**,
    hand or axe.
  - `4 cherry_log → 3 cherry_wood` recipe exists
    (`zc-items:720-725`, exact ingredient, count 3,
    `needs_table: false`) but ingredient and result items don't
    exist, so `craft_first` can never satisfy it. Same for
    stripped-wood recipe and the `CHERRY_LOGS` → 4
    cherry_planks any-of (all four keys unresolvable; cherry
    planks themselves exist, their log source doesn't).
  - Fuel 300 / charcoal chain has no item to attach to.
  - Creative placement, axis rewrite, axe-strip form 2→3 and
    leaf anchor all work — they are registry-side and never
    touch items. That is why the omission is invisible in
    creative testing.
- **Recipe shape/priority** (once items exist): count model
  expresses 4→3 exactly and refuses mixed forms, but not the
  2×2 shape (1×4 would craft; grid-engine debt). Wood recipes
  sit after planks recipes, so one-key `craft_first` picks
  planks first at ≥4 logs — wood one-key-unreachable, documented
  owner decision from wave 12 (`oak_wood.md` §6 Q1), not faked
  with `needs_table: true`.
- **Survival source ✗ doubly blocked**: even with item rows,
  cherry_log is survival-unobtainable — no cherry grove biome,
  no cherry_leaves/tree placer, sapling stalls at stage 1
  (`cherry_log.md` gaps). Ingredient chain is creative/`/give`
  only today; `/give` itself presumably fails on the missing
  item key [verify at fix time].
- **Tests**: none name cherry_wood (no cherry-family assertions
  in `crates/*/tests/`). Map 43/43/43, CherryWood sound, bark
  ×6, strip 265→268, drop, and recipe negatives are all
  unasserted — which is how 24 missing item rows shipped green.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Item rows (cherry ×4, +5 species ×4) | item per form, fuel 300 | absent; mining drops nothing, recipes unexecutable | **High** — silent, 24 rows |
| 2 | Map colour | 43 constant all axes | 43/43/43 ✓ descriptor override (props arm alone would give y 36) | None; arm drift risk Low |
| 3 | Sound | `CHERRY_WOOD` family | CherryWood ✓ descriptor+props; no audio consumer; planks/sapling generic | Low, shared + family remainder |
| 4 | Bark all faces | bark ×6, grain along axis | bark tile 98 ×6 ✓, UV grain rotation ✗ lying | Low–Medium, shared pillar debt |
| 5 | Recipe shape/priority | shaped 2×2, player chooses vs planks | count-only; planks-first one-key collision (documented) | Medium — chooser/grid system |
| 6 | Survival source | cherry grove trees | no biome/leaves/placer; sapling stalls | Medium, terrain programme |
| 7 | Fire 5/5, charcoal, campfire/smoker | consumers exist | data fields only (fuel has no item until #1) | Low, shared systems |

## 4. Parity plan

No allocation: 0 states / 0 tiles. One real fix, species-generic:

1. **Append the 24 missing item rows** (`zc-items`): for birch,
   jungle, acacia, cherry, dark_oak, mangrove ×
   log/stripped/wood/stripped-wood,
   `fuel_block("zc:<form>", builtin::<CONST>, 300)`.
   **Append at the end of `ITEMS`, after the tools** — `ItemId`
   is positional and append-only; inserting beside the spruce
   rows would shift every later item id (bedrock, ores, coal,
   tools) and corrupt saves/inventories. Fix the species-adder
   anchor (match the fmt-wrapped row or assert the insertion
   count) so the next species cannot silently repeat this.
2. **Guard test (the class, not the instance)**: every
   descriptor species × form state has `item_by_key(base key)`
   resolving to a block item pointing at the axis=y state, and
   every recipe ingredient/result/any-of key resolves. This
   one test would have caught all 24 rows and protects bamboo/
   crimson/warped later.
3. **Cherry pins**: map 43 on 263/264/265 via registry props
   *and* `log_map_color`; sibling anti-formula pins already
   specified in `oak_wood.md` §4.3 (acacia 21, pale 11, …);
   sound CherryWood on all 12 cherry states; `tile_for_face`
   bark tile 98 on 6 dirs × 3 axes, stripped-side 100 ×6 for
   stripped wood; strip axis=z 265→268; mining drop =
   `zc:cherry_wood` item any axis; recipe 4 cherry_log → 3
   cherry_wood consuming exactly 4; negatives 3 logs,
   2 log + 2 stripped, 4 stripped → stripped wood not
   cherry_wood, 4 oak_log → oak_wood never cherry; planks
   1 cherry_wood → 4 cherry_planks via CHERRY_LOGS.
4. **Family sound remainder** (same pass, XS): cherry_planks
   props → CherryWood (special-case beside bamboo in planks
   arm, or descriptor-driven props); cherry_sapling sound/map
   is its own row (`cherry_sapling.md`), do not fold silently.
5. **`--` scope**: item rows landed + guard/pin tests green.
   Recipe priority, UV rotation, audio consumer, grove/leaves
   generation, fire/furnace are recorded shared deferrals, not
   silent gaps. Map 43 and CherryWood data already meet `--`.

## 5. Architecture blockers

- **B1 (silent string-key coupling)**: block drop keys, recipe
  keys and item keys are three string namespaces joined only at
  runtime by `item_by_key`, with `None` degrading to empty loot
  / unsatisfiable recipe instead of an error. The species-adder
  exploited exactly this. Durable fix is the §4.2 guard test
  (cheap, total) or deriving item rows from the descriptor;
  recommend guard test now, derivation when bamboo lands.
- **B2 (recipe choice)**: count recipes + one-key `craft_first`
  cannot represent planks-vs-wood choice at ≥4 logs
  (`oak_wood.md` B2). Unchanged by this block; cherry_wood
  inherits the documented planks-first debt.
- **B3 (shared, pre-existing)**: lying-pillar UV rotation;
  strip in viewer not zc-sim (creative strip also inert,
  `stripped_oak_log.md`); no audio/fire/furnace consumers for
  CherryWood/5-5/fuel data.
- Non-blockers checked: descriptor expresses the row fully
  (map_wood/sound/in_logs_tag/planks_yield all present);
  sapling-arm capture — `zc:cherry_wood` does not contain
  `_sapling`, and the sapling drop arm's
  `starts_with("zc:cherry")` is gated on the sapling props arm,
  so wood drop is not captured (pin in §4.3 drop test anyway);
  save palette keys stable; lighting/physics opaque cube.

## 6. Open questions for owner

1. Item-row fix scope: all 24 rows + guard test in one change
   (recommended — same bug, one commit), or cherry only with
   siblings queued? Recommend all 24; partial fix leaves five
   families dropping nothing.
2. `--` for cherry_wood once items+tests land, before grove
   generation / recipe chooser / audio (recommended: yes,
   shared deferrals), or hold for survival source?
3. Cherry_planks CherryWood sound in the same pass
   (recommended) or with descriptor-driven props cleanup?

## Uncertainty flags

- Map constant 43: Wiki `Wood` infobox + colour-table
  reconciliation via `oak_wood.md` §1.2; dump carries no map
  colours. Mojang data-generator pull settles the full
  constant table (esp. acacia 21, cherry 43, pale 11) in one
  pass. `cherry_log.md` §1.2's axis-function reading is
  superseded — do not implement wood axis=y → 36 from it.
- Sound `CHERRY_WOOD` for wood form: Wiki family statement;
  no per-form exception known, dump has no sound field.
- Planks-from-wood: Wiki; dump lists cherry_log only (tag
  flattening). 4→3 wood/stripped-wood recipes dump-verified
  via `cherry_log.md` §1.
- Flammability 5/5, fuel 300, charcoal, bass: Wiki-generic log
  rules. `/give cherry_wood` failure mode [verify] at fix time.

## Size estimate

**XS**: 24 appended item rows + guard test + cherry pins
(+ optional planks sound one-liner). The row, map, sound,
tiles, recipes and descriptor are already landed; this is
closing a silent omission, not building a feature.
