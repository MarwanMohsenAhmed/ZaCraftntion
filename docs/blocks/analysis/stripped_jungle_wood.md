# stripped_jungle_wood — deep analysis

Block-by-block parity programme. This is form 3 (stripped wood,
stripped grain on all faces) of the jungle log family; the family
spec lives in `jungle_log.md`, the stripped-log delta and cocoa
answer in `stripped_jungle_log.md`, the wood-form map rule in
`jungle_wood.md` / `oak_wood.md`, none re-derived here. This file
verifies only what is stripped-wood-specific — map colour, cocoa
support, production/consumption recipes, appearance — against the
landed implementation. Sources: minecraft-data Java 26.1 local dump
(blocks/items/recipes, verified by direct read for this file),
Minecraft Wiki via the sibling analyses, our code at HEAD `ea10d2b`
(registry 302 states, tiles 112/256, wave-16 item-row fix `e81a7a9`
landed). Headline: **the row is correct and complete at family
criteria** — states 242–244, map colour **10 DIRT on all axes**
(descriptor and props arm agree, no override rescue needed),
stripped-side tile on all six faces, item present with fuel 300
(the wave-12 missing-item bug that `jungle_wood.md` headlined is
fixed), both production paths (axe-strip jungle_wood, 4 stripped
logs → 3) present as data. Cocoa supports on this form exactly as
on the other three jungle forms, but no cocoa block exists yet.
Remaining gaps are inherited systems, none stripped-wood-specific:
cocoa, jungle survival source, recipe-priority reachability,
campfire/smoker/furnace consumers, creative-strip gate, and zero
block-specific tests.

## 1. Minecraft spec (stripped-wood-specific, confirmed)

### 1.1 Row (dump-verified)

`minecraft:stripped_jungle_wood`, block id 82, states 234–236,
`axis ∈ {x,y,z}` default y (state 235). Hardness **2.0**, blast
**2.0**, `mineable/axe`, no harvest-tool requirement (drops itself
by hand; drop item 162 = itself), filterLight 15, emission 0,
opaque full cube, stack 64. Break ticks as jungle_log (hand 60,
wooden axe 30, diamond axe 8). Defining trait vs stripped jungle
*log*: **stripped grain (`stripped_jungle_log` texture) on all six
faces** — no end-grain caps anywhere. Axis is still real state
(placement orientation from clicked face, cocoa identity §1.3) but
affects neither appearance nor map colour. Any axis drops the one
item. Silk/Fortune no effect. Tags: `jungle_logs`, `logs`,
`logs_that_burn`, `mineable/axe` (Wiki tag table via
`jungle_log.md`). Sound generic wood (jungle has no species sound
type — cherry/bamboo are the exceptions), note-block bass,
friction 0.6, push NORMAL, opaque redstone conductor, suffocates,
mob-spawn surface. Flammability ignite 5 / burn 5, fuel 300 ticks,
smelts to charcoal, JE no-direct-lava-ignition quirk. ⚠
Wiki-generic log rules; the dump carries none of these fields.

### 1.2 Map colour — verified 10 constant, all axes

**10 DIRT on axis=x, y, and z alike.** Two rules converge here:
stripped forms show the inner colour everywhere (jungle inner =
10, bark = 34), and the wood-form constant for jungle is also 10
(`map_wood: 10`, `jungle_wood.md` §1.2). So stripped jungle wood
is 10 by either derivation — the least clone-sensitive cell in
the family. The contrasts that must not regress: lying
*unstripped log* is 34 PODZOL (the only jungle state that is not
10); lying jungle_wood is 10, not 34 (pre-`map_wood` bug). Clone
traps: oak stripped arm gives 13 (right shape, wrong number);
spruce copy gives 34 (jungle's real bark number, coincidence
trap); log-axis-rule without stripped exception gives lying 34.
⚠ Wiki-sourced — dump has no map colours; value is inner-colour +
stripped-pattern inference, no conflicting source. A Mojang
data-generator pull settles every species at once; jungle 10 is
the least surprising value in that table.

### 1.3 Cocoa on stripped_jungle_wood — yes, species predicate

`stripped_jungle_log.md` §1.3 settled the family question and it
covers this form explicitly: Wiki (Cocoa page) — "A cocoa pod can
be placed on jungle logs, jungle wood, stripped jungle logs and
stripped jungle wood". Support set = all four jungle forms, any
axis (`#jungle_logs`); **stripped jungle wood is a full cocoa
support**. Consequences specific to this block:

- Descriptor predicate when cocoa lands: `log_family(id)`
  species == jungle, **form/axis irrelevant**. No
  stripped-wood-specific identity needed; jungle_planks,
  jungle_sapling, and every other species' stripped wood never
  support.
- This form is the *end* of the strip chain (jungle_wood →
  stripped jungle wood; axe on stripped wood is a no-op), so a
  pod placed here can never be strip-disturbed, and a pod placed
  on jungle_wood survives being stripped into this form.
  Cocoa farming and stripping compose in either order.
- Placement side-face only (pod in the horizontal neighbour
  cell, facing away); support removed / piston-pushed / flowing
  water → pod pops (age 2 → 3 beans, younger → 1 ⚠ [verify
  exact]). Growth age 0→1→2, bone-mealable. Worldgen pods only
  on natural jungle trees, which generate jungle_log trunks —
  natural cocoa is never found on stripped wood; this form is
  purely a player-farming surface.
- ⚠ [verify] against decompiled `CocoaBlock.canSurvive` /
  Mojang tag data in the cocoa wave: Wiki consistent, dump has
  no behaviour/tag fields. Cocoa block itself (dump id 396,
  hardness 0.2, blast 3.0, 12 states age × facing) is its own
  BLOCK-LIST row (line 111 area leaves/sapling cluster; cocoa
  row separate).

### 1.4 Production — two paths, both dump-verified

| Path | Detail |
|---|---|
| Axe-strip | axe-use on placed jungle_wood (any axis) → stripped jungle wood, **same axis**, 1 durability, irreversible, no drop; use beats placement, sneak does not prevent; pods survive (§1.3) |
| Craft | 4 stripped_jungle_log (item 151) 2×2 `[[151,151],[151,151]]` → **3** stripped_jungle_wood (162), inventory-grid legal |

- Craft ingredient is exact species + exact form: 2 stripped +
  2 unstripped, or mixed species, craft nothing. Lossy one-way
  (4 stripped logs → 3 → 12 planks vs 16 direct); building
  block, not compression. Stripped jungle wood is not an
  ingredient in its own recipe.
- No natural generation: trees generate log trunks, never wood
  or stripped forms. Crafted, stripped-into, or creative only.
  No structure is a meaningful source ⚠ [verify] jungle temple
  palette (`jungle_log.md` §1.6).

### 1.5 Consumption

| Recipe | Shape | Result |
|---|---|---|
| 1 stripped jungle wood → jungle planks | shapeless ⚠ | 4 `jungle_planks` |
| Campfire | 3× `#logs` + sticks/coal | dump lists this item as a variant row (162 in shape) |
| Soul campfire | 3× `#logs` + sticks/soul sand | same |
| Smoker | 4× `#logs` + furnace | same |
| Charcoal | smelt 1 | 1 charcoal ⚠ Wiki |

- ⚠ Planks: dump lists only jungle_log → 4 planks; stripped/
  wood variants Wiki-sourced (known dump tag-flattening). All
  four forms feed the species group, never oak's `LOGS`.
- Campfire/soul-campfire/smoker rows verified by direct dump
  read: recipes keyed 1376/1377/1356 name item 162 in-shape —
  these are `#logs` tag variants, not stripped-wood-exact;
  any log form substitutes.
- **Negative identity**: hanging sign and shelf consume stripped
  jungle *log*, not stripped wood (6 stripped log + 2 chain →
  6 hanging signs; 6 stripped log → 6 shelves,
  `stripped_jungle_log.md` §1.5). Wiring this block into either
  recipe would be a form-exactness bug; standing sign is
  planks+stick. No species-exact consumer names stripped
  jungle wood.

## 2. ZaCraftntion today (HEAD `ea10d2b`)

Jungle family landed wave 12 as descriptor data (states
233–244); item rows appended in wave-16 fix `e81a7a9`. Verified
in tree:

- **States correct**: descriptor form 3, jungle row states
  `[[234,233,235],[237,236,238],[240,239,241],[243,242,244]]`
  (axis x/y/z), so **242 = axis=y, 243 = axis=x, 244 = axis=z**;
  keys `zc:stripped_jungle_wood`, `…/axis_x`, `…/axis_z`, all
  `opaque_cube(…, 2.0, ToolTag::Axe)`. `STRIPPED_JUNGLE_WOOD`
  const = 242. `in_logs_tag: true`, `planks_yield: 4`,
  `sound: Wood`.
- **Map colour correct, doubly encoded and agreeing**:
  descriptor `map_inner: 10, map_bark: 34, map_wood: 10`;
  `log_map_color` form 3 → falls to `map_inner` = 10 all axes;
  `log_map_color_for_key` override writes 10 into `BlockProps`;
  and unlike jungle_wood, the hand props arm
  (`stripped_jungle` prefix: stripped-or-no-axis → 10) already
  computes 10 for all three keys — override is redundant here,
  not a rescue. Correct outcome; arm/override duplication is
  shared debt (gap 5).
- **Appearance correct**: meshing `LOG_TILES` jungle row
  `[end 89, side 90, stripped_end 91, stripped_side 92]`; generic
  arm `stripped = form % 2 == 1`, `wood = form >= 2` ⇒
  `end_face` false ⇒ tiles[3] = stripped-side 92 on **all six
  faces**, all axes. Faithful `stripped_jungle_log.png` bundled
  both packs (pack.toml + TILE_NAMES verified); no dedicated
  stripped-wood texture in Minecraft either. Stripped-grain UV
  rotation on lying faces absent, shared pillar debt.
- **Item present (wave-16 fix)**: `fuel_block("zc:stripped_
  jungle_wood", STRIPPED_JUNGLE_WOOD, 300)` appended at ITEMS
  end (`e81a7a9`, append-only ids). Mined drop resolves base key
  → item ×1 any axis; `/give` resolves; fuel 300 attached.
  This closes the headline gap of `jungle_wood.md` for this
  form — that file's §2 item-absence statements are superseded.
  Guard test `every_log_form_and_recipe_key_resolves_to_item`
  now asserts every descriptor form + recipe key resolves.
- **Production present**: viewer axe-strip via generic
  `stripped_form` (form 2→3, axis kept: 239/240/241 →
  242/243/244; form 3 → `None`, no-op correct). Recipe
  4× `zc:stripped_jungle_log` → 3 `zc:stripped_jungle_wood`
  exact-key, `needs_table: false` — present as data, but
  placed after planks recipes, so one-key craft with ≥1
  stripped log held always picks planks first: **4→3 is
  one-key-unreachable** until grid/chooser (documented
  priority collision, owner decision open). Inherited bug:
  creative-mode axe-strip does nothing (viewer strip block is
  survival-gated; `stripped_oak_log.md` gap 1, all species).
- **Consumption present as data**: `JUNGLE_LOGS` any-of group
  (all four forms, species-exact) → 4 jungle_planks. Campfire/
  smoker/furnace/charcoal consumers absent (no such blocks/
  engines); hanging-sign/shelf correctly do **not** name this
  block (they don't exist yet either).
- **Placement/anchor generic**: sim clicked-face axis via
  `log_family` (form preserved); leaves anchor via `is_log` +
  `in_logs_tag` (anchors any species' leaves, `#logs`-correct);
  creative inventory hides axis variants semantically, showing
  axis=y once.
- **Cocoa absent entirely**: no cocoa block/item/bean in
  `crates/` (grep clean). Species predicate ready in descriptor
  (`log_family` species index); nothing jungle-specific needed
  beyond naming the species when cocoa lands.
- **Survival source blocked upstream**: jungle_log has no
  survival source (no jungle biome/tree generator, no
  jungle_leaves, sapling stalls stage 1 — `jungle_log.md`
  B3/B4), so both production paths are creative/`/give`-fed
  until the loop closes.
- **No test names stripped_jungle_wood** (grep of
  `crates/*/tests/` clean): map 10-all-axes, stripped-side-all-
  faces, strip 241→244, drop-by-axis, recipe exactness are
  unasserted specifically; only the generic item-resolution
  guard covers this form.
- Shared consumers absent: fire engine (5/5 inert), furnace
  (charcoal; fuel field ready), campfire/smoker, note-block
  instrument field, explosion drop decay.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Cocoa support | pods on stripped jungle wood + all jungle forms, strip-safe | no cocoa block; species predicate ready | Medium — cocoa wave, identity settled |
| 2 | Survival ingredient source | jungle/mega trees → strip/craft | no biome/leaves, sapling stalls; creative-fed only | High for loop, separate waves |
| 3 | Recipe priority vs planks | grid arrangement | planks-first ⇒ 4→3 one-key-unreachable | Medium — owner call, inherited |
| 4 | Campfire/smoker/charcoal | `#logs` consumers, fuel 300 | blocks/engines absent; data ready | Low, shared deferrals |
| 5 | Map logic duplicated | one data source | descriptor + override + props arm all give 10 (agree here) | Low — drift risk only |
| 6 | Tests | — | generic item guard only; no form-specific pins | Low–Medium |
| 7 | Creative axe-strip | strips, no durability cost | survival-gated viewer block, all species | Low–Medium, inherited |
| 8 | Grain UV rotation / fire | grain along axis; 5/5 | absent/inert data | Low, shared |
| 9 | Row itself (states/item/tiles/map/strip/recipes/drop) | §1 | **landed correct, waves 12+16** | None — verified this file |

## 4. Parity plan (delta only)

1. **Form-specific pins** (XS tests, no code): map
   242/243/244 → 10/10/10 with lying-log 234/235 → 34 contrast
   (pair assertion); `tile_for_face` stripped-side 92 on all
   6 faces of 242–244; strip 241 → 244 axis kept, axe on 244
   no-op; loot each axis → stripped_jungle_wood item ×1;
   recipes 4 stripped logs → 3, 2 stripped + 2 unstripped →
   none, 1 stripped wood → 4 jungle_planks (never oak);
   oak leaves beside 242 distance 1. Hanging-sign/shelf
   negatives when those land: 6 stripped *wood* + 2 chain →
   no sign (stripped log required).
2. **Cocoa wave** (separate row): support predicate =
   `log_family` species == jungle, any form/axis — explicitly
   including stripped wood; negatives oak stripped wood,
   jungle planks/sapling refuse; pod on jungle_wood survives
   strip into this form; pod pops on support break. [verify]
   decompiled `canSurvive` first (§1.3).
3. Recipe priority: owner decision once for all species
   (planks-first + documented debt vs wood-first vs chooser/
   grid). No stripped-wood-specific change.
4. Optional cleanup: delete per-species props-arm map lines
   (descriptor override is authority) — shared, record don't
   block; this form is unaffected either way (arm agrees).
5. `--` scope: at family-criteria parity now (row/map/
   appearance/item/strip/recipes/drop/anchor). Cocoa, survival
   source, campfire/furnace, recipe reachability are recorded
   deferrals, none form-specific. BLOCK-LIST line 103; mark
   with family grouping per `jungle_log.md` owner questions.

## 5. Architecture blockers

- **B1 (cocoa system, inherited)**: pod block (12 states,
  facing attachment geometry, growth, bone meal,
  pop-on-support-loss, bean consumers) — small attachable-plant
  mechanism shared with vines-class blocks. This block supplies
  only the species predicate, already expressible.
- **B2 (survival loop, inherited)**: jungle_leaves (2.5%
  sapling loot) + small/mega tree placer + jungle biome
  (`jungle_log.md` B3/B4). Both production paths inherit the
  missing ingredient.
- **B3 (shared, pre-existing)**: recipe chooser/grid (4→3
  reachability), campfire/smoker/furnace/fire engines, strip
  in viewer not zc-sim + creative-strip gate, lying-grain UV
  rotation, props-arm vs descriptor duplication, explosion
  drop decay.
- Non-blockers checked: id space (302/65536), atlas (112/256),
  save palette (slash keys), item ids (appended, guard-tested),
  lighting/physics (opaque cube), creative hiding, sapling-arm
  capture (`stripped_jungle_wood` cannot match the `_sapling`
  drop chain).

## 6. Open questions for owner

1. `--` for stripped jungle wood now at family criteria, with
   cocoa / survival source / recipe priority as recorded
   deferrals (recommended), or hold for cocoa since support
   identity is this family's signature trait? (Same question
   as `jungle_wood.md` §6 Q2 — decide once for the family.)
2. Recipe priority (inherited, still open): planks-first with
   4→3 one-key-unreachable until chooser/grid (recommended),
   or wood-first?
3. Map 10: accept Wiki+pattern inference, or Mojang
   data-generator verification pass for all species at once?
4. Descriptor-driven props now (deletes arm map lines) or keep
   arms + override + pair assertions?

## Uncertainty flags

- Map 10 all axes: Wiki inner colour + stripped pattern;
  dump has no map colours. Doubly derived (inner = wood
  constant = 10), no conflicting source; Mojang pull settles.
- Cocoa on stripped jungle wood: Wiki Cocoa page names all
  four forms; [verify] decompiled `CocoaBlock.canSurvive` /
  `#jungle_logs` membership in cocoa wave. Supersedes
  `jungle_log.md` §1.4 exact-block guess (via
  `stripped_jungle_log.md` §1.3).
- Planks from stripped wood: Wiki; dump lists jungle_log only
  (tag flattening). Implemented via `JUNGLE_LOGS`.
- 4 stripped → 3 stripped wood: **dump-verified by direct
  read** (151×4 → 162×3). Campfire/soul/smoker naming item 162:
  dump-verified shapes, interpreted as `#logs` variants.
- Row/drop/item ids: dump-verified (block 82, states 234–236,
  item 162). Sound Wood / bass / 5/5 / fuel 300 / charcoal /
  JE lava quirk: Wiki-generic log rules, low risk.
- Cocoa age drop counts, jungle temple palette: carried
  [verify] from sibling analyses.

## Size estimate

**XS**: form-specific test pins only; zero new states/tiles/
items/code paths — the block shipped in wave 12 and its item in
the wave-16 fix. Cocoa is its own wave (S–M attachable plant);
survival source is the L terrain programme (`jungle_log.md`).
