# stripped_mangrove_wood — deep analysis

Block-by-block parity programme. This is form 3 (stripped wood,
stripped grain on all faces) of the mangrove log family; the family
spec lives in `mangrove_log.md`, the stripped-log delta in
`stripped_mangrove_log.md`, the wood-form map rule in
`mangrove_wood.md` / `oak_wood.md`, none re-derived here. This file
verifies only what is stripped-wood-specific — map colour,
production/consumption recipes, appearance, roots-cluster identity
negatives — against the landed implementation. Sources:
minecraft-data Java 26.1 local dump (blocks/items/recipes, verified
by direct read for this file), Minecraft Wiki via the sibling
analyses, our code at HEAD `e3f167a` (registry 314 states, tiles
121/256, wave-13 roots/muddy/mud landed `f848f7a`, wave-16
item-row fix `e81a7a9` landed). Headline: **the row is correct and
complete at family criteria** — states 290–292, map colour
**28 COLOR_RED on all axes** (descriptor, props arm, and key
override all agree; no rescue happening for this form),
stripped-side tile 108 on all six faces, item present with fuel
300, both production paths (axe-strip mangrove_wood, 4 stripped
logs → 3) present as data, consumption via `MANGROVE_LOGS` → 4
planks. Remaining gaps are inherited systems, none
stripped-wood-specific: mangrove survival source (swamp/leaves/
tree still absent — roots/muddy/mud landing in wave 13 does not
close the loop), recipe-priority reachability, campfire/smoker/
furnace consumers, creative-strip gate, and zero block-specific
tests.

## 1. Minecraft spec (stripped-wood-specific, confirmed)

### 1.1 Row (dump-verified)

`minecraft:stripped_mangrove_wood`, block id 87, states 249–251,
`axis ∈ {x,y,z}` default y. Hardness **2.0**, blast **2.0**,
`mineable/axe`, no harvest-tool requirement (drops itself by
hand; drop item 167 = itself), filterLight 15, emission 0, opaque
full cube, stack 64. Break ticks as mangrove_log (hand 60, wooden
axe 30, diamond axe 8). Defining trait vs stripped mangrove
*log*: **stripped grain (`stripped_mangrove_log` texture) on all
six faces** — no end-grain caps anywhere. Axis is still real
state (placement orientation from clicked face) but affects
neither appearance nor map colour. Any axis drops the one item.
Silk/Fortune no effect. Tags: `mangrove_logs`, `logs`,
`logs_that_burn`, `mineable/axe` (Wiki tag table via
`mangrove_log.md`). Sound generic wood (mangrove has no species
sound type — cherry/bamboo are the exceptions; the roots cluster
sounds are separate blocks, not this one), note-block bass,
friction 0.6, push NORMAL, opaque redstone conductor, suffocates,
mob-spawn surface. Flammability ignite 5 / burn 5, fuel 300
ticks, smelts to charcoal, JE no-direct-lava-ignition quirk. ⚠
Wiki-generic log rules; the dump carries none of these fields.

### 1.2 Map colour — verified 28 constant, all axes

**28 COLOR_RED on axis=x, y, and z alike.** Three derivations
converge, which is exactly why a value-only test proves little:

- Stripped forms show the inner colour everywhere (mangrove
  inner = 28, bark = 34; `stripped_mangrove_log.md` §1.2).
- The wood-form constant is also 28 (`map_wood: 28`, verified
  two Wiki ways in `mangrove_wood.md`: Wood infobox single-value
  list, and map-colour table row 28 listing "Mangrove (Planks,
  Log (vertical), Stripped Log, **Wood**, Stripped Wood…)" —
  log axis-qualified, wood and stripped wood not).
- Planks are 28 too, so planks-copy lands right by coincidence.

The full 12-state family table is therefore: log y=28, log
x/z=34 (the **only** two non-28 states in the family), stripped
log 28/28/28, wood 28/28/28, stripped wood 28/28/28. Stripping
mangrove_wood into this form is map-invisible (28 → 28); the
visible map change in this family is lying log 34 → 28. Clone
traps: spruce stripped arm gives 34 — dangerously plausible
because 34 is mangrove's real bark colour (same trap flagged in
`stripped_mangrove_log.md`); log-axis-rule without the stripped
exception gives lying 34; deriving stripped colour from
`map_wood` gives 28 here but is wrong for acacia/cherry/pale,
so pins must assert the cross-form table, not this value alone.
⚠ Wiki-sourced — dump has no map colours; no conflicting source.
A Mojang data-generator pull settles every species at once;
`mangrove_wood.md` already retired the [verify] on 28.

### 1.3 Production — two paths, both dump-verified

| Path | Detail |
|---|---|
| Axe-strip | axe-use on placed mangrove_wood (any axis) → stripped mangrove wood, **same axis**, 1 durability, irreversible, no drop; use beats placement, sneak does not prevent |
| Craft | 4 stripped_mangrove_log (item 156) 2×2 `[[156,156],[156,156]]` → **3** stripped_mangrove_wood (167), inventory-grid legal — dump-verified by direct read, recipe keyed 167 |

- Craft ingredient is exact species + exact form: 2 stripped +
  2 unstripped, or mixed species, craft nothing. Lossy one-way
  (4 stripped logs → 3 → 12 planks vs 16 direct); building
  block, not compression. Stripped mangrove wood is not an
  ingredient in its own recipe, and mangrove_roots /
  muddy_mangrove_roots are never substitutes (not `#logs`).
- No natural generation of this form: mangrove trees generate
  log trunks + roots, never wood or stripped forms.
  `mangrove_wood.md` noted trial-chamber entrance rooms generate
  *mangrove_wood* (form 2) — no source claims stripped wood
  there ⚠ [verify] at structure scoping; treat as crafted,
  stripped-into, or creative only until a palette says otherwise.

### 1.4 Consumption

| Recipe | Shape | Result |
|---|---|---|
| 1 stripped mangrove wood → mangrove planks | shapeless ⚠ | 4 `mangrove_planks` |
| Campfire | 3× `#logs` + sticks/coal | dump recipe 1376 lists item 167 as a variant row |
| Soul campfire | 3× `#logs` + sticks/soul sand | dump recipe 1377, same |
| Smoker | 4× `#logs` + furnace | dump recipe 1356, same |
| Charcoal | smelt 1 | 1 charcoal ⚠ Wiki |

- ⚠ Planks: dump lists only mangrove_log → 4 planks; stripped/
  wood variants Wiki-sourced (known dump tag-flattening). All
  four forms feed the species group, never oak's `LOGS`, and
  roots/muddy roots never feed it.
- Campfire/soul-campfire/smoker rows verified by direct dump
  read: recipes 1376/1377/1356 name item 167 in-shape — these
  are `#logs` tag variants, not stripped-wood-exact; any log
  form substitutes, roots do not.
- **Negative identity**: hanging sign and shelf consume stripped
  mangrove *log*, not stripped wood (6 stripped log + 2
  iron_chain → 6 mangrove hanging signs; 6 stripped log → 6
  mangrove shelves, `stripped_mangrove_log.md` §1.5). Wiring
  this block into either recipe would be a form-exactness bug;
  standing sign is planks+stick. No species-exact consumer names
  stripped mangrove wood. It is also not a propagule support
  beyond generic full-cube rules, not muddy-roots ingredient
  (that is mud + roots), and stripping it further is a no-op —
  axe on stripped wood does nothing.

## 2. ZaCraftntion today (HEAD `e3f167a`)

Mangrove family landed wave 12 part 2 as descriptor data (states
281–292); item rows appended in wave-16 fix `e81a7a9`; roots
cluster landed wave 13. Verified in tree:

- **States correct**: descriptor mangrove row states
  `[[282,281,283],[285,284,286],[288,287,289],[291,290,292]]`
  (axis x/y/z), so form 3 is **290 = axis=y, 291 = axis=x,
  292 = axis=z**; keys `zc:stripped_mangrove_wood`,
  `…/axis_x`, `…/axis_z`, all `opaque_cube(…, 2.0, ToolTag::Axe)`.
  `STRIPPED_MANGROVE_WOOD` const = 290. `map_inner: 28,
  map_bark: 34, map_wood: 28`, `in_logs_tag: true`,
  `planks_yield: 4`, `sound: Wood`.
- **Map colour correct, triply encoded and agreeing**:
  `log_map_color` form 3 → falls through to `map_inner` = 28
  all axes; `log_map_color_for_key` override parses
  `stripped_` + `_wood` → form 3 → 28 into `BlockProps`; and
  the hand props arm (`zc:mangrove_log | zc:stripped_mangrove |
  zc:mangrove_wood` prefix: stripped-or-no-axis → 28, else 34)
  already computes 28 for all three stripped-wood keys —
  override is redundant here, not a rescue. Contrast
  mangrove_wood, where the same arm computes lying = 34 and
  only the override saves it (`mangrove_wood.md` gap 1): the
  arm's formula is the pre-`map_wood` axis rule, correct for
  forms 0/1/3 of this species, wrong for form 2 lying.
  Deleting/reordering the override regresses form 2, not this
  form — but the duplication remains shared drift debt.
- **Appearance correct**: meshing `LOG_TILES` mangrove row
  `[end 105, bark 106, stripped_end 107, stripped_side 108]`;
  generic arm `stripped = form % 2 == 1`, `wood = form >= 2` ⇒
  `end_face` false ⇒ tiles[3] = stripped-side 108 on **all six
  faces**, all axes. Faithful `stripped_mangrove_log.png`
  bundled both packs (pack.toml + TILE_NAMES verified); no
  dedicated stripped-wood texture in Minecraft either.
  Stripped-grain UV rotation on lying faces absent, shared
  pillar debt.
- **Item present (wave-16 fix)**: `fuel_block("zc:stripped_
  mangrove_wood", STRIPPED_MANGROVE_WOOD, 300)` in ITEMS.
  Mined drop resolves base key (wave-12 axis-variant drop fix)
  → item ×1 any axis; `/give` resolves; fuel 300 attached.
  Guard test `every_log_form_and_recipe_key_resolves_to_item`
  asserts every descriptor form + recipe key resolves — the
  class fix for the 24-row hole.
- **Production present**: viewer axe-strip via generic
  `stripped_form` (form 2→3, axis kept: 287/288/289 →
  290/291/292; form 3 → `None`, no-op correct). Recipe
  4× `zc:stripped_mangrove_log` → 3 `zc:stripped_mangrove_wood`
  exact-key, `needs_table: false` — present as data, but
  placed after planks recipes, so one-key craft with ≥1
  stripped log held always picks planks first: **4→3 is
  one-key-unreachable** until grid/chooser (documented
  priority collision, owner decision open). Inherited bug:
  creative-mode axe-strip does nothing (viewer strip block is
  survival-gated; `stripped_oak_log.md` gap 1, all species).
- **Consumption present as data**: `MANGROVE_LOGS` any-of group
  (all four forms, species-exact; roots/muddy correctly
  excluded) → 4 mangrove_planks. Campfire/smoker/furnace/
  charcoal consumers absent (no such blocks/engines);
  hanging-sign/shelf correctly do **not** name this block
  (they don't exist yet either).
- **Placement/anchor generic**: sim clicked-face axis via
  `log_family` (form preserved); leaves anchor via `is_log` +
  `in_logs_tag` (anchors any species' leaves, `#logs`-correct;
  roots beside it do not anchor — negative holds by
  construction since roots are not descriptor rows); creative
  inventory hides axis variants semantically, showing axis=y
  once. Sapling/propagule drop chain cannot capture this key
  (gated on `_sapling`/`propagule` substring before the
  `zc:mangrove` prefix arm — pin it, per
  `stripped_mangrove_log.md` clone-trap note).
- **Survival source still blocked upstream**: wave 13 landed
  mangrove_roots/muddy roots/mud, but there is no mangrove
  swamp biome, no mangrove_leaves, no prop-root tree placer,
  and the propagule stalls at stage 1 — so mangrove_log itself
  has no survival source and both production paths here remain
  creative/`/give`-fed until the cluster loop closes. Roots
  landing does not feed this block (roots yield no planks, are
  not strippable, not a 4→3 ingredient).
- **No test names stripped_mangrove_wood** (grep of
  `crates/*/tests/` clean): map 28-all-axes, stripped-side-all-
  faces, strip 289→292, drop-by-axis, recipe exactness are
  unasserted specifically; only the generic item-resolution
  guard covers this form.
- Shared consumers absent: fire engine (5/5 inert), furnace
  (charcoal; fuel field ready), campfire/smoker, note-block
  instrument field, explosion drop decay.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Survival ingredient source | mangrove swamp trees → strip/craft | no biome/leaves/tree, propagule stalls; roots/mud landed but don't feed logs; creative-fed only | High for loop, separate waves |
| 2 | Recipe priority vs planks | grid arrangement | planks-first ⇒ 4→3 one-key-unreachable | Medium — owner call, inherited |
| 3 | Campfire/smoker/charcoal | `#logs` consumers, fuel 300 | blocks/engines absent; data ready | Low, shared deferrals |
| 4 | Map logic duplicated | one data source | descriptor + override + props arm all give 28 here (arm wrong for lying wood, masked) | Low — drift risk, form 2 exposed |
| 5 | Tests | — | generic item guard only; no form-specific pins | Low–Medium |
| 6 | Creative axe-strip | strips, no durability cost | survival-gated viewer block, all species | Low–Medium, inherited |
| 7 | Grain UV rotation / fire | grain along axis; 5/5 | absent/inert data | Low, shared |
| 8 | Row itself (states/item/tiles/map/strip/recipes/drop) | §1 | **landed correct, waves 12+16** | None — verified this file |

## 4. Parity plan (delta only)

1. **Form-specific pins** (XS tests, no code): full 12-state
   map table for the family (log 281→28, 282/283→34, all other
   nine states → 28) — pair assertion, since 28 alone cannot
   distinguish inner-derivation from `map_wood`-derivation
   (acacia/cherry/pale are the divergent witnesses);
   `tile_for_face` stripped-side 108 on all 6 faces of
   290–292; strip 289 → 292 axis kept, axe on 292 no-op; loot
   each axis → stripped_mangrove_wood item ×1 (explicitly not
   propagule — sapling-arm capture negative); recipes
   4 stripped logs → 3, 2 stripped + 2 unstripped → none,
   roots/muddy as ingredient → none, 1 stripped wood →
   4 mangrove_planks (never oak); oak leaves beside 290
   distance 1, leaves beside roots decay (anchor negative).
   Hanging-sign/shelf negatives when those land: 6 stripped
   *wood* + 2 chain → no sign (stripped log required).
2. Recipe priority: owner decision once for all species
   (planks-first + documented debt vs wood-first vs chooser/
   grid). No stripped-wood-specific change.
3. Optional cleanup: delete per-species props-arm map lines
   (descriptor override is authority) — shared, record don't
   block; this form is unaffected either way (arm agrees),
   lying mangrove_wood is the exposed cell.
4. `--` scope: at family-criteria parity now (row/map/
   appearance/item/strip/recipes/drop/anchor). Survival
   source, campfire/furnace, recipe reachability are recorded
   deferrals, none form-specific. BLOCK-LIST line 108; mark
   with family grouping per `mangrove_log.md` owner questions.

## 5. Architecture blockers

- **B1 (survival loop, inherited)**: mangrove_leaves +
  prop-root tree placer + mangrove swamp biome + propagule
  growth (`mangrove_log.md` / `mangrove_propagule.md`). Both
  production paths inherit the missing ingredient; wave-13
  roots/muddy/mud are cluster neighbours, not feeders.
- **B2 (shared, pre-existing)**: recipe chooser/grid (4→3
  reachability), campfire/smoker/furnace/fire engines, strip
  in viewer not zc-sim + creative-strip gate, lying-grain UV
  rotation, props-arm vs descriptor duplication, explosion
  drop decay, trial-chamber structures (form-2 source only).
- Non-blockers checked: id space (314/65536), atlas (121/256),
  save palette (slash keys), item ids (appended, guard-tested),
  lighting/physics (opaque cube), creative hiding, propagule-arm
  capture (substring gate precedes prefix arm), roots identity
  (not descriptor, not in `MANGROVE_LOGS`, no anchor).

## 6. Open questions for owner

1. `--` for stripped mangrove wood now at family criteria,
   with survival source / recipe priority as recorded
   deferrals (recommended — same call as `mangrove_wood.md`
   §6, decide once for the family), or hold for the swamp loop?
2. Recipe priority (inherited, still open): planks-first with
   4→3 one-key-unreachable until chooser/grid (recommended),
   or wood-first?
3. Props-arm map-line deletion now (descriptor-only authority)
   or keep arms + override + pair assertions? This form is
   safe either way; lying mangrove_wood/acacia/cherry/pale are
   the exposed cells.
4. Map 28: accept Wiki verification (`mangrove_wood.md`
   retired the [verify]) or Mojang data-generator pass for all
   species at once?

## Uncertainty flags

- Map 28 all axes: Wiki Wood infobox + map-colour table row 28
  (via `mangrove_wood.md`, read for that file) + stripped =
  inner pattern; dump has no map colours. Triply convergent
  (inner = `map_wood` = planks = 28), no conflicting source;
  Mojang pull settles formally. Note `stripped_mangrove_log.md`
  §1.2's "wood y=28 x/z=34" predates the `map_wood` correction
  and is superseded — wood is 28 on all axes.
- Planks from stripped wood: Wiki; dump lists mangrove_log
  only (tag flattening). Implemented via `MANGROVE_LOGS`.
- 4 stripped → 3 stripped wood: **dump-verified by direct
  read** (`[[156,156],[156,156]]` → 167×3). Campfire 1376 /
  soul campfire 1377 / smoker 1356 naming item 167:
  dump-verified shapes, interpreted as `#logs` variants.
- Row/drop/item ids: dump-verified (block 87, states 249–251,
  item 167, hardness/blast 2.0/2.0, filterLight 15, stack 64).
  Sound Wood / bass / 5/5 / fuel 300 / charcoal / JE lava
  quirk: Wiki-generic log rules, low risk.
- Trial-chamber palette: form-2 mangrove_wood generation is
  Wiki-direct via `mangrove_wood.md`; stripped wood there is
  unclaimed — [verify] at structure scoping, assumed absent.

## Size estimate

**XS**: form-specific test pins only; zero new states/tiles/
items/code paths — the block shipped in wave 12 part 2 and its
item in the wave-16 fix. Survival source is the L cluster
programme (swamp/leaves/tree/propagule growth).
