# stripped_dark_oak_wood — deep analysis

Block-by-block parity programme. This is form 3 (stripped wood,
stripped grain on all faces) of the dark oak log family; the family
spec and degenerate map-colour proof live in `dark_oak_log.md`, the
stripped-log delta in `stripped_dark_oak_log.md`, the wood-form map
rule in `dark_oak_wood.md` / `oak_wood.md`, none re-derived here.
This file verifies only what is stripped-wood-specific — map colour
26, production/consumption recipes, appearance — against the landed
implementation. Sources: minecraft-data Java 26.1 local dump
(blocks/items/recipes, verified by direct read for this file),
Minecraft Wiki (Wood / Stripped Log infobox map-colour lists and
the map-colour table, via the sibling analyses and re-checked for
this file), our code at HEAD `e3f167a` (registry 314 states, tiles
121/256, wave-16 item-row fix `e81a7a9` landed). Headline: **the row
is correct and complete at family criteria, and map 26 is verified
and structurally drift-proof** — states 278–280, descriptor
`map_inner = map_bark = map_wood = 26`, props arm a flat
`p.map_color = 26`, descriptor key-override agreeing, so no
axis/form branch in any encoding can produce anything else.
Stripped-side tile 104 renders on all six faces, item present with
fuel 300 (the wave-12 missing-item bug that `dark_oak_wood.md`
headlined is fixed), both production paths (axe-strip
dark_oak_wood, 4 stripped logs → 3) present as data. Remaining
gaps are inherited systems, none stripped-wood-specific: dark
forest survival source (MegaOnly 2×2), recipe-priority
reachability, campfire/smoker/furnace consumers, creative-strip
gate, and zero block-specific tests.

## 1. Minecraft spec (stripped-wood-specific, confirmed)

### 1.1 Row (dump-verified)

`minecraft:stripped_dark_oak_wood`, block id 85, states 243–245,
`axis ∈ {x,y,z}` default y (state 244). Hardness **2.0**, blast
**2.0**, `mineable/axe`, no harvest-tool requirement (drops itself
by hand; drop item 165 = itself), filterLight 15, emission 0,
opaque full cube, stack 64. Break ticks as dark_oak_log (hand 60,
wooden axe 30, diamond axe 8). Defining trait vs stripped dark oak
*log*: **stripped grain (`stripped_dark_oak_log` texture) on all
six faces** — no end-grain caps anywhere. Axis is still real state
(placement orientation from clicked face) but affects neither
appearance nor map colour. Any axis drops the one item.
Silk/Fortune no effect. Tags: `dark_oak_logs`, `logs`,
`logs_that_burn`, `mineable/axe` (Wiki tag table via
`dark_oak_log.md`). Sound generic wood (dark oak has no species
sound type — cherry/bamboo are the exceptions), note-block bass,
friction 0.6, push NORMAL, opaque redstone conductor, suffocates,
mob-spawn surface. Flammability ignite 5 / burn 5, fuel 300 ticks,
smelts to charcoal, JE no-direct-lava-ignition quirk. ⚠
Wiki-generic log rules; the dump carries none of these fields.

### 1.2 Map colour — verified 26 constant, all axes, all forms

**26 COLOR_BROWN on axis=x, y, and z alike — and on every other
dark oak form too.** Dark oak is the degenerate species
(`dark_oak_log.md` §1.2, verified there three ways, re-checked
here): the Wiki map-colour table lists "Dark Oak (Planks, Log,
Stripped Log, Wood, Stripped Wood, …)" under 26 with **no "(side)"
qualifier** — contrast "Spruce Log (side)" under 26 with its top
under 34; the Log infobox gives dark oak a single 26 where every
other species gets a top/bark pair; the Wood and Stripped Log
infobox single-value lists likewise put dark oak at 26 in species
order (…acacia 15/21, **dark oak 26**, mangrove 28…). For this
block three derivations coincide: stripped forms show the inner
colour everywhere (dark inner = 26), the wood-form constant is 26
(`map_wood: 26`, `dark_oak_wood.md` §1.2), and even the bark
colour is 26 — so stripped dark oak wood is 26 by *every* rule,
including the wrong ones. It is the least clone-sensitive cell in
the whole log programme: inner-copy, bark-copy, axis-rule,
planks-copy (dark_oak_planks is also 26) all give the right
answer; only a wrong *number* can fail (oak arm 13, spruce arm
34). The wave-12 `map_wood` discovery (wood constant underivable
from inner/bark — acacia 21, cherry 43, pale 11) is a no-op here
because all three constants coincide. A value-only test therefore
cannot distinguish correct form logic from a formula clone for
this species; the pin that matters is 26 on all 12 family states
plus a divergent sibling (acacia/cherry/pale) proving the form
rule itself. ⚠ Wiki-sourced — dump has no map colours; three
independent Wiki listings agree and no source conflicts. A Mojang
data-generator pull settles every species at once; dark oak 26 is
the least surprising value in that table.

### 1.3 Production — two paths, both dump-verified

| Path | Detail |
|---|---|
| Axe-strip | axe-use on placed dark_oak_wood (any axis) → stripped dark oak wood, **same axis**, 1 durability, irreversible, no drop; use beats placement, sneak does not prevent |
| Craft | 4 stripped_dark_oak_log (item 154) 2×2 `[[154,154],[154,154]]` → **3** stripped_dark_oak_wood (165), inventory-grid legal |

- Craft ingredient is exact species + exact form: 2 stripped +
  2 unstripped, or mixed species, craft nothing. Lossy one-way
  (4 stripped logs → 3 → 12 planks vs 16 direct); building
  block, not compression. Stripped dark oak wood is not an
  ingredient in its own recipe, and axe on it is a no-op — it is
  the end of the strip chain (dark_oak_wood → stripped wood).
- No natural generation in trees: dark oak trees (2×2 trunk,
  MegaOnly) generate dark_oak_log, never wood or stripped forms;
  sapling growth likewise outputs log only. ⚠ [verify] at
  structure scoping whether any structure palette (woodland
  mansion documented palette is logs/planks/stripped beams;
  `dark_oak_log.md` §1.6) places stripped dark oak wood — no
  meaningful natural source is documented. Crafted,
  stripped-into, or creative only.

### 1.4 Consumption

| Recipe | Shape | Result |
|---|---|---|
| 1 stripped dark oak wood → dark oak planks | shapeless ⚠ | 4 `dark_oak_planks` |
| Campfire | 3× `#logs` + sticks/coal | dump lists this item as a variant row (165 in shape) |
| Soul campfire | 3× `#logs` + sticks/soul sand | same |
| Smoker | 4× `#logs` + furnace | same |
| Charcoal | smelt 1 | 1 charcoal ⚠ Wiki |

- ⚠ Planks: dump lists only dark_oak_log (141) → 4 planks;
  stripped/wood variants Wiki-sourced (known dump
  tag-flattening). All four forms feed the species group, never
  oak's `LOGS`.
- Campfire/soul-campfire/smoker rows verified by direct dump
  read: recipes keyed 1376/1377/1356 name item 165 in-shape —
  these are `#logs` tag variants, not stripped-wood-exact; any
  log form substitutes.
- **Negative identity**: hanging sign and shelf consume stripped
  dark oak *log*, not stripped wood — dump-verified shapes:
  6× stripped log (154) + 2 iron_chain (400) → 6
  dark_oak_hanging_sign (1007); 6× stripped log (154) in two
  rows of 3 → 6 dark_oak_shelf (311). Wiring this block into
  either recipe would be a form-exactness bug; standing sign is
  planks+stick. No species-exact consumer names stripped dark
  oak wood.

## 2. ZaCraftntion today (HEAD `e3f167a`)

Dark oak family landed wave 12 part 2 as descriptor data (states
269–280); item rows appended in wave-16 fix `e81a7a9`. Verified
in tree:

- **States correct**: descriptor form 3, dark_oak row states
  `[[270,269,271],[273,272,274],[276,275,277],[279,278,280]]`
  (axis x/y/z), so **278 = axis=y, 279 = axis=x, 280 = axis=z**;
  keys `zc:stripped_dark_oak_wood`, `…/axis_x`, `…/axis_z`, all
  `opaque_cube(…, 2.0, ToolTag::Axe)`. `STRIPPED_DARK_OAK_WOOD`
  const = 278. `in_logs_tag: true`, `planks_yield: 4`,
  `sound: Wood`.
- **Map colour 26 correct three times over, drift-unobservable**:
  descriptor `map_inner: 26, map_bark: 26, map_wood: 26`;
  `log_map_color` form 3 → falls to `map_inner` = 26 all axes;
  `log_map_color_for_key` override writes 26 into `BlockProps`;
  and the hand props arm (`zc:dark_oak_log` |
  `zc:stripped_dark_oak` | `zc:dark_oak_wood` prefix) is a flat
  `p.map_color = 26` with the degenerate-pair comment — every
  branch of every encoding yields 26, so the duplicated-logic
  drift risk that is live for acacia/cherry/pale/mangrove wood
  cannot manifest for dark oak. The arm prefix set is also
  correctly scoped: it catches log/stripped/wood forms without
  swallowing dark_oak_planks (blast/flammability differ) or
  dark_oak_sapling. Correct outcome; arm/override duplication
  is shared debt (gap 5), harmless here.
- **Appearance correct**: meshing `LOG_TILES` dark_oak row
  `[end 101, side 102, stripped_end 103, stripped_side 104]`;
  generic arm `stripped = form % 2 == 1`, `wood = form >= 2` ⇒
  `end_face` false ⇒ tiles[3] = stripped-side 104 on **all six
  faces**, all axes. Faithful `stripped_dark_oak_log.png`
  bundled both packs (verified `faithful-32x` and `faithful-64x`
  tiles; TILE_NAMES + pack.toml verified in
  `dark_oak_wood.md`); no dedicated stripped-wood texture in
  Minecraft either. Stripped-grain UV rotation on lying faces
  absent, shared pillar debt.
- **Item present (wave-16 fix)**: `fuel_block("zc:stripped_
  dark_oak_wood", STRIPPED_DARK_OAK_WOOD, 300)` appended at
  ITEMS end (`e81a7a9`, append-only ids). Mined drop resolves
  base key → item ×1 any axis; `/give` resolves; fuel 300
  attached. This closes the headline gap of `dark_oak_wood.md`
  for this form — that file's §2 item-absence statements are
  superseded. Guard test
  `every_log_form_and_recipe_key_resolves_to_item` now asserts
  every descriptor form + recipe key resolves.
- **Production present**: viewer axe-strip via generic
  `stripped_form` (form 2→3, axis kept: 275/276/277 →
  278/279/280; form 3 → `None`, no-op correct). Recipe
  4× `zc:stripped_dark_oak_log` → 3 `zc:stripped_dark_oak_wood`
  exact-key, `needs_table: false` — present as data, but
  placed after planks recipes, so one-key craft with ≥1
  stripped log held always picks planks first: **4→3 is
  one-key-unreachable** until grid/chooser (documented
  priority collision, owner decision open). Inherited bug:
  creative-mode axe-strip does nothing (viewer strip block is
  survival-gated; `stripped_oak_log.md` gap 1, all species).
- **Consumption present as data**: `DARK_OAK_LOGS` any-of group
  (all four forms, species-exact) → 4 dark_oak_planks.
  Campfire/smoker/furnace/charcoal consumers absent (no such
  blocks/engines); hanging-sign/shelf correctly do **not** name
  this block (they don't exist yet either).
- **Placement/anchor generic**: sim clicked-face axis via
  `log_family` (form preserved); leaves anchor via `is_log` +
  `in_logs_tag` (anchors any species' leaves, `#logs`-correct);
  creative inventory hides axis variants semantically, showing
  axis=y once.
- **Survival source blocked upstream**: dark_oak_log has no
  survival source (no dark forest biome, no dark_oak_leaves,
  sapling MegaOnly stalls at stage 1 with no 2×2 placer —
  `dark_oak_log.md` gaps), so both production paths are
  creative/`/give`-fed until the loop closes.
- **No test names stripped_dark_oak_wood** (grep of
  `crates/*/tests/` clean): map 26-all-axes, stripped-side-all-
  faces, strip 277→280, drop-by-axis, recipe exactness are
  unasserted specifically; only the generic item-resolution
  guard covers this form.
- Shared consumers absent: fire engine (5/5 inert), furnace
  (charcoal; fuel field ready), campfire/smoker, note-block
  instrument field, explosion drop decay.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Survival ingredient source | dark forest 2×2 trees, MegaOnly growth | no biome/leaves/placer; sapling stalls stage 1; creative-fed only | High for loop, separate waves |
| 2 | Recipe priority vs planks | grid arrangement | planks-first ⇒ 4→3 one-key-unreachable | Medium — owner call, inherited |
| 3 | Campfire/smoker/charcoal | `#logs` consumers, fuel 300 | blocks/engines absent; data ready | Low, shared deferrals |
| 4 | Map colour | 26 all axes/forms | 26 via descriptor + flat props arm + key override | None — verified, drift-unobservable |
| 5 | Map logic duplicated | one data source | three encodings, all 26 (agree here) | Low — drift risk only, unobservable for dark oak |
| 6 | Tests | — | generic item guard only; no form-specific pins | Low–Medium |
| 7 | Creative axe-strip | strips, no durability cost | survival-gated viewer block, all species | Low–Medium, inherited |
| 8 | Grain UV rotation / fire | grain along axis; 5/5 | absent/inert data | Low, shared |
| 9 | Row itself (states/item/tiles/map/strip/recipes/drop) | §1 | **landed correct, waves 12+16** | None — verified this file |

## 4. Parity plan (delta only)

1. **Form-specific pins** (XS tests, no code): map 26 on all 12
   family states 269–280 (degenerate-pair regression; pair with
   a divergent species so the form rule itself is proven, since
   dark oak cannot distinguish formula clones); `tile_for_face`
   stripped-side 104 on all 6 faces of 278–280; strip 277 → 280
   axis kept, axe on 280 no-op; loot each axis →
   stripped_dark_oak_wood item ×1; recipes 4 stripped logs → 3,
   2 stripped + 2 unstripped → none, 1 stripped wood → 4
   dark_oak_planks (never oak); oak leaves beside 278 distance
   1. Hanging-sign/shelf negatives when those land: 6 stripped
   *wood* + 2 chain → no sign (stripped log required).
2. Recipe priority: owner decision once for all species
   (planks-first + documented debt vs wood-first vs chooser/
   grid). No stripped-wood-specific change.
3. Optional cleanup: delete per-species props-arm map lines
   (descriptor override is authority) — shared, record don't
   block; this form is unaffected either way (arm is flat 26).
4. `--` scope: at family-criteria parity now (row/map/
   appearance/item/strip/recipes/drop/anchor). Survival source,
   campfire/furnace, recipe reachability are recorded
   deferrals, none form-specific. BLOCK-LIST line 106; mark
   with family grouping per `dark_oak_log.md` owner questions.

## 5. Architecture blockers

- **B1 (survival loop, inherited)**: dark_oak_leaves (28 states,
  apple 0.5% [verify] per `dark_oak_log.md`) + MegaOnly 2×2
  grower/placer + dark forest biome. Both production paths
  inherit the missing ingredient; nothing stripped-wood-specific
  to build.
- **B2 (shared, pre-existing)**: recipe chooser/grid (4→3
  reachability), campfire/smoker/furnace/fire engines, strip
  in viewer not zc-sim + creative-strip gate, lying-grain UV
  rotation, props-arm vs descriptor duplication (unobservable
  for dark oak, live for siblings), explosion drop decay.
- Non-blockers checked: id space (314/65536), atlas (121/256),
  save palette (slash keys), item ids (appended, guard-tested),
  lighting/physics (opaque cube), creative hiding, sapling-arm
  capture (`stripped_dark_oak_wood` cannot match the
  `zc:dark_oak` sapling drop chain — different prefix).

## 6. Open questions for owner

1. `--` for stripped dark oak wood now at family criteria, with
   survival source / recipe priority as recorded deferrals
   (recommended), or hold until the MegaOnly loop closes?
   (Same question as `dark_oak_wood.md` §6 Q3 — decide once for
   the family.)
2. Recipe priority (inherited, still open): planks-first with
   4→3 one-key-unreachable until chooser/grid (recommended),
   or wood-first?
3. Map 26: accept Wiki three-listing agreement for `--`
   (implementation cannot drift), or Mojang data-generator
   verification pass for all species at once?
4. Descriptor-driven props now (deletes arm map lines) or keep
   arms + override + pair assertions?

## Uncertainty flags

- Map 26 all axes/forms: Wiki-sourced (dump has no map colours),
  cross-checked three ways (Log infobox single entry, Wood /
  Stripped Log infobox lists, map-colour table with no "(side)"
  qualifier), no conflict found. Triple coincidence
  (inner = bark = wood constant = planks = 26) means a value
  test cannot prove the form rule — pin a divergent sibling
  alongside. Mojang pull settles definitively.
- Planks from stripped wood: Wiki; dump lists dark_oak_log only
  (tag flattening). Implemented via `DARK_OAK_LOGS`.
- 4 stripped → 3 stripped wood: **dump-verified by direct
  read** (154×4 → 165×3). Campfire/soul/smoker naming item 165:
  dump-verified shapes, interpreted as `#logs` variants.
  Hanging-sign/shelf taking stripped log 154, not wood:
  dump-verified shapes.
- Row/drop/item ids: dump-verified (block 85, states 243–245,
  item 165). Sound Wood / bass / 5/5 / fuel 300 / charcoal /
  JE lava quirk: Wiki-generic log rules, low risk.
- Structure generation of stripped dark oak wood: believed
  none; [verify] woodland-mansion palette at structure scoping.

## Size estimate

**XS**: form-specific test pins only; zero new states/tiles/
items/code paths — the block shipped in wave 12 part 2 and its
item in the wave-16 fix. Survival source is the L terrain +
MegaOnly programme (`dark_oak_log.md`).
