# jungle_wood — deep analysis

Block-by-block parity programme. This is the wood (bark-all-faces)
form of the jungle log family; the family spec lives in
`jungle_log.md`, the stripped-log delta and cocoa answer in
`stripped_jungle_log.md`, and neither is re-derived here. This file
verifies only what is wood-specific — map colour, cocoa support,
recipes, appearance/strip behaviour — against the landed wave-12
implementation. Sources: minecraft-data Java 26.1 local dump
(blocks/items/recipes, verified by direct read for this file),
Minecraft Wiki via `jungle_log.md` / `stripped_jungle_log.md` /
`oak_wood.md`, our code at HEAD `b82881d` (registry 302 states,
tiles 112/256). Headline: **the block row, map colour, and cocoa
identity are correct, but the item does not exist** — the wave-12
species-adder silently failed to insert the four item rows for
jungle (and birch/acacia/cherry/dark_oak/mangrove: 24 rows), so
jungle_wood drops nothing when mined, its 4→3 recipe can never
match, and `/give jungle_wood` cannot resolve. Map colour is
**10 DIRT constant on all axes** (`map_wood: 10`, descriptor
override wins over the stale props arm), and cocoa supports on
jungle_wood exactly as on the other three jungle forms — species
identity, form/axis irrelevant — but no cocoa block exists yet to
consume that predicate.

## 1. Minecraft spec (wood-specific, confirmed)

### 1.1 Row

`minecraft:jungle_wood`, block id 74, states 210–212,
`axis ∈ {x,y,z}` default y (dump-verified by direct read:
hardness **2.0**, resistance/blast **2.0**, `mineable/axe`,
filterLight 15, emission 0, opaque, stack 64, drop item 174 =
jungle_wood). No correct-tool requirement: drops itself by hand
(hand 60 ticks, wooden axe 30, diamond axe 8, as jungle_log).
Silk/Fortune no effect. Defining trait vs jungle_log: **bark
texture on all six faces** — no end-grain caps. Axis is still
real state: placement orientation (clicked face: top/bottom→y,
north/south→z, east/west→x), which stripped state axe-stripping
produces, and cocoa support identity (§1.3) — but *not* map
colour (§1.2). Breaking any axis drops the one jungle_wood item.
Tags: `jungle_logs`, `logs`, `logs_that_burn`, `mineable/axe`
(Wiki tag table via `jungle_log.md`). Sound generic wood (jungle
has no species sound type), note-block bass, friction 0.6, push
NORMAL, opaque redstone conductor, suffocates, mob-spawn
surface. Flammability ignite 5 / burn 5, fuel 300 ticks, smelts
to charcoal, JE no-direct-lava-ignition quirk. ⚠ Wiki-generic
log rules; the dump carries none of these fields.

### 1.2 Map colour — verified 10 constant, all axes

Wood map colour is a **per-species constant**, not the log axis
function (`oak_wood.md` discovery, wave 12 part 2): the Wiki
`Wood` infobox lists one colour per species where `Log` lists
inner/bark pairs. For jungle that constant is **10 DIRT on
axis=x, y, and z alike** — coincidentally equal to
`map_inner: 10`, so axis=y was never wrong, but lying jungle_wood
is 10, *not* the bark colour 34 that lying jungle_log shows.
Stripped jungle wood is likewise 10 on all axes (stripped forms
show inner colour everywhere), so for jungle the whole
wood/stripped-wood/stripped-log set is uniformly 10 and only
lying unstripped *log* (34 PODZOL) differs. Clone traps:
log-axis-rule copy gives lying 34 (wrong — this was our pre-fix
behaviour); oak arm gives 13; spruce copy gives 34 (wrong, and
plausibly so since 34 is jungle's real bark colour);
`spruce_wood.md` §1.2's "wood keeps the log axis function" claim
is superseded for every species by the `map_wood` field (spruce
wood is constant 34, not 34/26). ⚠ Wiki-sourced — dump has no
map colours; jungle 10 = inner is the least surprising value in
the table (acacia 21 / cherry 43 / pale 11 are the underivable
ones), but a Mojang data-generator pull remains the definitive
check.

### 1.3 Cocoa on jungle_wood — yes, species predicate

`stripped_jungle_log.md` §1.3 settled the family question and it
applies to this form unchanged: Wiki (Cocoa page) — "A cocoa pod
can be placed on jungle logs, jungle wood, stripped jungle logs
and stripped jungle wood". Support set = all four jungle forms,
any axis (`#jungle_logs`); **jungle_wood is a full cocoa
support**, not a second-class one. Consequences specific to
this block:

- Descriptor predicate when cocoa lands:
  `log_family(id)` species == jungle, **form/axis irrelevant**.
  No wood-specific identity needed; conversely jungle_planks,
  jungle_sapling, and every other species' wood never support.
- Axe-stripping jungle_wood → stripped_jungle_wood keeps every
  attached pod alive (form change within the support set), as
  does log → stripped log. Cocoa farming and stripping compose
  in either order.
- Placement is side-face only (pod in the horizontal neighbour
  cell, facing away from the wood); support removed /
  piston-pushed / flowing water → pod pops (age 2 → 3 beans,
  younger → 1 ⚠ [verify exact]). Growth age 0→1→2, bone-mealable.
  Worldgen pods only on natural jungle trees, never
  sapling-grown, and trees generate jungle_log trunks — natural
  cocoa is never found on jungle_wood, which is crafted-only
  (§1.4); wood-borne cocoa is purely a player-farming surface.
- ⚠ [verify] against decompiled `CocoaBlock.canSurvive` /
  Mojang tag data in the cocoa wave: Wiki is consistent, dump
  has no behaviour/tag fields. Cocoa block itself (dump: id
  396, hardness 0.2, blast 3.0, 12 states age 0–2 × facing,
  filterLight 0) is its own BLOCK-LIST row.

### 1.4 Recipes — 4→3 dump-verified

| Recipe | Shape | Result |
|---|---|---|
| 4 jungle_log → jungle_wood | 2×2 `[[137,137],[137,137]]` | **3** jungle_wood |
| 4 stripped_jungle_log → stripped_jungle_wood | 2×2 `[[151,151],[151,151]]` | **3** stripped_jungle_wood |
| 1 jungle_wood → jungle_planks | shapeless ⚠ | 4 jungle_planks |

- Both 4→3 recipes verified by direct read of 26.1
  `recipes.json` for this file (jungle_log item 137,
  jungle_wood 174, stripped log 151, stripped wood 162).
  Ingredient exact species + exact form: mixed stripped/log or
  mixed species craft nothing; jungle_wood is not an ingredient
  in its own recipe (one-way, lossy: 4 logs → 3 wood → 12
  planks vs 16 direct; building block, not compression).
  2×2 = inventory-grid legal, no table.
- ⚠ Planks row: dump lists only jungle_log → 4 planks;
  wood/stripped variants are Wiki-sourced (known dump
  tag-flattening, `jungle_log.md`).
- Other consumers: campfire (3× `#logs`), smoker (4× `#logs`),
  charcoal smelting. No species-exact consumer names
  jungle_wood (hanging sign takes stripped *log*).
- Axe-strip: axe-use on placed jungle_wood (any axis) →
  stripped_jungle_wood same axis, 1 durability, irreversible,
  no drop; use beats placement, sneak does not prevent.
  Second production path for stripped wood besides 4→3.
- Natural generation: **none** — trees generate log trunks
  (with vines/cocoa decoration), never wood. Crafted,
  stripped-into, or creative only.

## 2. ZaCraftntion today (HEAD `b82881d`, post wave 12)

Jungle family landed wave 12 as descriptor data (states
233–244). Verified in tree:

- **States correct**: descriptor form 2, jungle row states
  `[[234,233,235],[237,236,238],[240,239,241],[243,242,244]]`
  (axis x/y/z), so **239 = axis=y, 240 = axis=x, 241 = axis=z**;
  keys `zc:jungle_wood`, `zc:jungle_wood/axis_x`,
  `zc:jungle_wood/axis_z`, all `opaque_cube(…, 2.0,
  ToolTag::Axe)`. `JUNGLE_WOOD` const = 239.
- **Map colour correct, via override**: descriptor
  `map_inner: 10, map_bark: 34, map_wood: 10`;
  `log_map_color` form 2 → `map_wood` = 10 all axes, and
  `log_map_color_for_key` override at the end of
  `apply_minecraft_props` writes 10 into `BlockProps` for all
  three jungle_wood keys. The hand props arm (jungle prefix arm)
  still computes lying → 34 — dead wrong value, silently
  corrected by the override. Correct outcome, duplicated logic
  (gap 4); deleting the arm's map line or descriptor-driving
  props removes the trap for the next reader.
- **Appearance correct**: meshing `LOG_TILES` jungle row
  `[end 89, side 90, stripped_end 91, stripped_side 92]`;
  generic arm `wood = form >= 2` suppresses end faces, so
  jungle_wood renders bark tile 90 on all six faces, stripped
  wood stripped-side 92 on all six. Faithful `jungle_log.png`
  bundled (32x verified in tree; no dedicated wood texture in
  Minecraft either). Bark-grain UV rotation on lying faces
  absent, shared pillar debt.
- **Placement/strip/anchor generic**: sim clicked-face axis via
  `log_family` (form preserved); viewer axe-strip via
  `stripped_form` (239/240/241 → 242/243/244, axis kept);
  leaves anchor via `is_log` + `in_logs_tag: true`
  (jungle_wood anchors any species' leaves, `#logs`-correct);
  creative inventory hides axis variants semantically
  (log axis ≠ y), showing axis=y once. Inherited bug:
  creative-mode axe-strip does nothing (viewer strip block is
  survival-gated; `stripped_oak_log.md` gap 1, all species).
- **Recipes present as data**: `JUNGLE_LOGS` any-of group →
  4 jungle_planks (species-exact, never oak); 4× `zc:jungle_log`
  → 3 `zc:jungle_wood` and 4× stripped → 3 stripped wood,
  exact-key ingredients, `needs_table: false`, placed after
  planks recipes (one-key craft picks planks first — documented
  priority collision, `spruce_wood.md` gap 2, owner decision
  still open).
- **ITEM ROWS MISSING — the headline gap.** `zc-items` has no
  `zc:jungle_log`, `zc:stripped_jungle_log`, `zc:jungle_wood`,
  or `zc:stripped_jungle_wood` item (grep: only jungle_planks
  and jungle_sapling fuel rows exist). Root cause: the wave-12
  species-adder anchored item insertion on the single-line
  `fuel_block("zc:stripped_spruce_wood", …)` text, but
  `cargo fmt` had already wrapped that row multi-line, so the
  replace silently no-oped while the recipe-group/recipe
  inserts in the same function succeeded and satisfied the
  script's change assertion. Same failure for **birch, acacia,
  cherry, dark_oak, mangrove — 24 missing item rows**; oak,
  spruce, pale (hand-added) are fine. Consequences for
  jungle_wood specifically:
  - Mined drop resolves `props.drop = "zc:jungle_wood"` →
    `item_by_key` → `None` → **drops nothing**, any axis,
    any tool. (Axis-variant base-key drop fix is correct; the
    base item itself is absent.)
  - 4→3 recipe can never match (ingredient `zc:jungle_log`
    item absent, result item absent); planks any-of entry
    `zc:jungle_wood` is unobtainable. Recipe data is right,
    economy is dead.
  - `/give jungle_wood` (and log/stripped forms) cannot
    resolve; fuel 300 absent with the item.
  - Creative inventory still lists/places the block
    (registry-driven), masking the bug in creative testing —
    which is how it shipped. Survival mining is where it bites.
- **Cocoa absent entirely**: no cocoa block/item/bean in
  `crates/` (grep clean). Nothing to support yet; the species
  predicate (§1.3) is ready in the descriptor
  (`log_family` species index) whenever the cocoa wave lands.
  No jungle-specific code needed then beyond naming the species.
- **Survival source blocked upstream**: jungle_log itself has
  no survival source (no jungle biome/tree generator, no
  jungle_leaves, sapling stalls at stage 1 — `jungle_log.md`
  B3/B4), so even with items fixed, jungle_wood is
  creative/`/give` + strip-target only until the loop closes.
- **No test names jungle_wood** (grep of `crates/*/tests/`
  clean): map 10-all-axes, bark-all-faces, strip form 2→3,
  drop-by-axis, and item existence are all unasserted — the
  missing-item bug is exactly what a descriptor↔items
  cross-assert would have caught at wave 12.
- Shared consumers absent: fire engine (5/5 inert), furnace
  (charcoal; fuel field ready once item exists),
  campfire/smoker, note-block instrument field.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Item rows jungle family (×4; ×24 across 6 species) | jungle_wood item 174, fuel 300, drops itself | **absent** — mined wood drops nothing, recipe/give dead | **High** — silent economy break, creative-masked; XS fix |
| 2 | Cocoa support | pods on jungle_wood + all jungle forms, strip-safe | no cocoa block; species predicate ready in descriptor | Medium — cocoa wave, identity already settled |
| 3 | Survival ingredient source | jungle/mega trees | no biome/leaves, sapling stalls | High for loop, separate waves (family B3/B4) |
| 4 | Map logic duplicated | one data source | descriptor override correct (10); props arm computes lying 34, overwritten | Low — drift/confusion risk, delete arm map lines |
| 5 | Recipe priority vs planks | grid arrangement | planks-first ⇒ 4→3 one-key-unreachable (once items exist) | Medium — owner call, inherited |
| 6 | Tests | — | no jungle-family assertions | Low–Medium — gap 1 shipped for lack of one |
| 7 | Creative axe-strip | strips, no durability cost | survival-gated viewer block, all species | Low–Medium, inherited (`stripped_oak_log.md`) |
| 8 | Bark UV rotation / fire / furnace / campfire | grain along axis; 5/5; charcoal; `#logs` | absent/inert data | Low, shared deferrals |
| 9 | Row itself (states/tiles/map/strip/anchor/recipes-as-data) | §1 | **landed correct, wave 12** | None — verified this file |

## 4. Parity plan (delta only)

1. **Append the 24 missing item rows** (birch, jungle, acacia,
   cherry, dark_oak, mangrove × log/stripped/wood/stripped-wood,
   `fuel_block(…, 300)` each) **at the end of the `ITEMS`
   array** — item ids are append-only, inserting mid-array
   renumbers every later item (tools included) and breaks
   saved inventories. Jungle-only would leave five sibling
   families broken the same way. Size **XS data**. Fix the
   species-adder anchor (match the fmt-wrapped row or assert
   each insert) so species #10 cannot repeat this.
2. **Cross-assert test** (the one that would have caught gap
   1): for every `WOOD_SPECIES` row, every allocated form's
   base key resolves via `item_by_key`, and `resolve_loot` on
   each axis state returns that item ×1. Plus jungle-wood
   specifics: map 239/240/241 → 10/10/10, stripped wood
   242–244 → 10, lying log 234/235 → 34 (pair assertion, so
   the wood constant cannot regress into the axis rule);
   `tile_for_face` bark 90 on all 6 faces of 239–241;
   strip 241 → 244; recipes 4 jungle logs → 3 jungle_wood,
   2 log + 2 stripped → none, 1 jungle_wood → 4 jungle_planks
   (not oak); oak leaves beside jungle_wood distance 1.
3. **Cocoa wave** (separate BLOCK-LIST row): support predicate
   = `log_family` species == jungle, any form/axis — explicitly
   including jungle_wood; negative tests: oak_wood, jungle
   planks, jungle sapling refuse; strip wood→stripped-wood
   with pod attached keeps pod. [verify] decompiled
   `canSurvive` first (§1.3).
4. Delete per-species props-arm map lines (descriptor override
   is authority) or descriptor-drive props wholesale — shared
   cleanup, record don't block.
5. `--` scope: with item rows + tests, jungle_wood is at
   family-criteria parity (row/map/appearance/strip/anchor/
   recipes/drop). Cocoa, survival source, fire/furnace,
   recipe-priority reachability are recorded deferrals, none
   wood-specific. BLOCK-LIST line 95; mark with the family
   grouping per `jungle_log.md` owner questions.

## 5. Architecture blockers

- **B1 (none for the row; process):** gap 1 is a tooling
  failure, not architecture — silent no-op replace + change
  assertion satisfied by sibling inserts + creative-masked
  testing. The cross-assert (plan 2) is the structural fix;
  every future descriptor species inherits it.
- **B2 (cocoa, inherited):** cocoa needs side-attachment
  placement/support-pop behaviour (pod cell + facing + support
  recheck on neighbour change, piston, fluid) — a small
  attachable-plant mechanism shared with vines/tripwire-class
  blocks later. Jungle_wood's part is only the species
  predicate, already expressible.
- **B3 (survival loop, inherited):** jungle_leaves + tree
  placer (small + mega, vines/cocoa decoration) + jungle
  biome (`jungle_log.md` B3/B4). Jungle_wood inherits the
  missing ingredient source.
- **B4 (shared, pre-existing):** recipe chooser/grid (4→3
  reachability), fire/furnace/campfire engines, strip in
  viewer not zc-sim + creative-strip gate, lying-bark UV
  rotation, props arms vs descriptor duplication.
- Non-blockers checked: id space (302/65536 states, item ids
  append at end), atlas (112/256), save palette (slash keys),
  lighting/physics (opaque cube), creative-inventory hiding.

## 6. Open questions for owner

1. Append all 24 missing item rows in one fix (recommended)
   vs jungle-only with this block's marking? (Siblings are
   identically broken; one commit + cross-assert closes the
   class.)
2. `--` for jungle_wood once items + tests land, with cocoa /
   survival source / recipe priority as recorded deferrals
   (recommended), or hold for cocoa since support identity is
   this family's signature trait?
3. Recipe priority (inherited, still open): planks-first with
   4→3 one-key-unreachable until chooser/grid (recommended),
   or wood-first? Decide once, all species.
4. Descriptor-driven props now (deletes the lying-34 arm
   lines) or keep arms + override + pair assertions?

## Uncertainty flags

- Map_wood 10 constant: Wiki `Wood` infobox single-colour rule
  via `oak_wood.md`; dump has no map colours. Jungle value
  equals inner, so only lying-axis behaviour distinguishes
  constant-10 from axis-rule — our override already encodes
  10/10/10; Mojang data pull settles definitively.
- Cocoa on jungle_wood: Wiki Cocoa + Wood pages, consistent;
  [verify] decompiled `CocoaBlock.canSurvive` / `#jungle_logs`
  tag membership in cocoa wave. Pod drop counts age-dependent
  [verify exact].
- Planks from jungle_wood: Wiki; dump lists jungle_log only
  (tag flattening). Already implemented via `JUNGLE_LOGS`.
- 4→3 both directions: **dump-verified by direct read** this
  file, exact-form ingredients, result count 3.
- Sound Wood / bass / 5/5 / fuel 300 / charcoal / JE lava
  quirk: Wiki-generic log rules, low risk.
- Missing-item scope: verified by grep this file for all six
  species (birch/jungle/acacia/cherry/dark_oak/mangrove ×4);
  oak/spruce/pale item rows confirmed present. Root-cause
  (fmt-wrapped anchor) inferred from adder script behaviour +
  current tree shape — the absence itself is certain.

## Size estimate

**XS**: 24 appended item rows + cross-assert tests; zero new
states/tiles/code paths. Cocoa is its own wave (S–M attachable
plant). The block row shipped in wave 12 — this block is an
item table fix away from family-criteria parity, and the fix
unbreaks five sibling families in the same commit.
