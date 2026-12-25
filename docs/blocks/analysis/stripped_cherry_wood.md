# stripped_cherry_wood — deep analysis

Block-by-block parity programme. This is form 3 (stripped wood,
stripped grain on all faces) of the cherry log family; the family
spec lives in `cherry_log.md`, the stripped-log delta in
`stripped_cherry_log.md`, the wood-form map rule in
`cherry_wood.md` / `oak_wood.md`, none re-derived here. This file
verifies only what is stripped-wood-specific — map colour, sound,
production/consumption recipes, appearance — against the landed
implementation. Sources: minecraft-data Java 26.1 local dump
(blocks/items/recipes, verified by direct read for this file),
Minecraft Wiki via the sibling analyses, our code at HEAD
`e3f167a` (registry 314 states, tiles 121/256, wave-16 item-row
fix `e81a7a9` landed).

Headline: **both requested verifications pass and the row is
correct and complete at family criteria** — states 266–268, map
colour **36 TERRACOTTA_WHITE on all axes** (the inner colour, not
the wood-form constant 43), sound **`SoundGroup::CherryWood`** in
descriptor and props arm alike, stripped-side tile on all six
faces, item present with fuel 300 (the wave-12 missing-item bug
that `cherry_wood.md` headlined is fixed for this form), both
production paths (axe-strip cherry_wood, 4 stripped logs → 3)
present as data. Remaining gaps are inherited systems, none
stripped-wood-specific: cherry survival source, recipe-priority
reachability, campfire/smoker/furnace consumers, creative-strip
gate, no audio consumer for the sound data, and zero
block-specific tests.

## 1. Minecraft spec (stripped-wood-specific, confirmed)

### 1.1 Row (dump-verified)

`minecraft:stripped_cherry_wood`, block id 84, states 240–242,
`axis ∈ {x,y,z}` default y (state 241). Hardness **2.0**, blast
**2.0**, `mineable/axe`, no harvest-tool requirement (drops itself
by hand; drop item 164 = itself), filterLight 15, emission 0,
opaque full cube, stack 64. Break ticks as cherry_log (hand 60,
wooden axe 30, diamond axe 8). Defining trait vs stripped cherry
*log*: **stripped grain (`stripped_cherry_log` texture) on all six
faces** — pale-pink grain everywhere, no end-grain caps, no
near-black bark. Axis is still real state (placement orientation
from clicked face) but affects neither appearance nor map colour.
Any axis drops the one item. Silk/Fortune no effect. Tags:
`cherry_logs`, `logs`, `logs_that_burn`, `mineable/axe` (Wiki tag
table via `cherry_log.md`). Note-block bass, friction 0.6, push
NORMAL, opaque redstone conductor, suffocates, mob-spawn surface.
Flammability ignite 5 / burn 5, fuel 300 ticks, smelts to
charcoal, JE no-direct-lava-ignition quirk. ⚠ Wiki-generic log
rules; the dump carries none of these fields.

### 1.2 Map colour — verified 36 constant, all axes

**36 TERRACOTTA_WHITE on axis=x, y, and z alike.** This is the
cell where cherry's two colour rules must not be conflated:

| Form | axis=y | axis=x/z | Rule |
|---|---|---|---|
| cherry_log | 36 | 43 | inner / bark |
| stripped_cherry_log | 36 | 36 | stripped = inner |
| cherry_wood | 43 | 43 | `map_wood` constant = bark |
| **stripped_cherry_wood** | **36** | **36** | stripped = inner |

Stripped forms show the inner colour everywhere, and form 3 is
stripped first, wood second: the `map_wood: 43` constant applies
to form 2 only. Deriving stripped-wood colour from `map_wood`
gives 43 — wrong on every axis, and exactly the regression a
value-only test on jungle (inner = wood = 10) or spruce (34 =
34) cannot catch; cherry and pale (inner 14, wood 11) are the
divergent species that pin the form rule. Clone traps: bark-copy
43, pink guesses 20 COLOR_PINK (leaves/sapling only) and 42
TERRACOTTA_PINK (nothing cherry), oak arm 13, log-axis-rule
without stripped exception gives lying 43. The pair-plus-constant
(36, 43, 43) with form-3 → inner must come from species data.
⚠ Wiki-sourced — dump has no map colours; value is inner-colour
+ stripped-pattern, consistent across the Wiki Stripped Log /
Wood / Planks infobox lists (36 is cherry's entry in each) and
`cherry_log.md` §1.2. A Mojang data-generator pull settles every
species at once.

### 1.3 Sound — `CHERRY_WOOD`, verified as data

The whole cherry log family (log, stripped log, wood, stripped
wood) uses the dedicated `CHERRY_WOOD` sound type (added 1.20),
distinct from generic wood; there is no separate stripped-wood
sound (`cherry_wood.md` §1.3, Wiki family statement; dump carries
no sound field). Family members outside the set: cherry_sapling
has its own `CHERRY_SAPLING` sound, cherry_leaves are
foliage-class, and cherry_planks belong to the set in Minecraft
(§2 notes ours still rides generic Wood — family remainder, not
this row). Axe-stripping itself plays the generic axe-strip
sound, not a cherry variant ⚠ [verify] if audio ever scopes
per-action sounds.

### 1.4 Production — two paths, both dump-verified

| Path | Detail |
|---|---|
| Axe-strip | axe-use on placed cherry_wood (any axis) → stripped cherry wood, **same axis**, 1 durability, irreversible, no drop; use beats placement, sneak does not prevent |
| Craft | 4 stripped_cherry_log (item 153) 2×2 `[[153,153],[153,153]]` → **3** stripped_cherry_wood (164), inventory-grid legal |

- Craft ingredient is exact species + exact form: 2 stripped +
  2 unstripped, or mixed species, craft nothing. Lossy one-way
  (4 stripped logs → 3 → 12 planks vs 16 direct); building
  block, not compression. Stripped cherry wood is not an
  ingredient in its own recipe.
- Axe on stripped cherry wood is a no-op (end of the strip
  chain; nothing further to peel).
- No natural generation: cherry trees generate cherry_log trunk
  + branches, never wood or stripped forms; no village/structure
  palette is a meaningful cherry source ⚠ [verify] trail-ruins /
  trial-chamber palettes at structure scoping (mangrove_wood
  generates in trial chambers; no cherry equivalent known).
  Crafted, stripped-into, or creative only.

### 1.5 Consumption

| Recipe | Shape | Result |
|---|---|---|
| 1 stripped cherry wood → cherry planks | shapeless ⚠ | 4 `cherry_planks` |
| Campfire | 3× `#logs` + sticks/coal | dump variant row naming item 164 |
| Soul campfire | 3× `#logs` + sticks/soul sand | same |
| Smoker | 4× `#logs` + furnace | same |
| Charcoal | smelt 1 | 1 charcoal ⚠ Wiki |

- ⚠ Planks: dump lists only cherry_log → 4 planks; stripped/
  wood variants Wiki-sourced (known dump tag-flattening). All
  four forms feed the species group, never oak's `LOGS`.
- Campfire/soul-campfire/smoker rows verified by direct dump
  read: recipes keyed 1376/1377/1356 name item 164 in-shape
  (alongside 153 variants) — these are `#logs` tag variants, not
  stripped-wood-exact; any log form substitutes.
- **Negative identity**: hanging sign and shelf consume stripped
  cherry *log*, not stripped wood — dump-verified this read:
  recipe 1006 (6 cherry_hanging_sign) and 309 (6 cherry_shelf)
  name item 153 in every slot, never 164. Wiring this block into
  either recipe would be a form-exactness bug; standing sign is
  planks+stick. No species-exact consumer names stripped
  cherry wood.

## 2. ZaCraftntion today (HEAD `e3f167a`)

Cherry family landed wave 12 as descriptor data (states
257–268); item rows appended in wave-16 fix `e81a7a9`. Verified
in tree:

- **States correct**: descriptor form 3, cherry row states
  `[[258,257,259],[261,260,262],[264,263,265],[267,266,268]]`
  (axis x/y/z), so **266 = axis=y, 267 = axis=x, 268 = axis=z**;
  keys `zc:stripped_cherry_wood`, `…/axis_x`, `…/axis_z`, all
  `opaque_cube(…, 2.0, ToolTag::Axe)` (`builtin.rs:1417-1419`).
  `STRIPPED_CHERRY_WOOD` const = 266. `in_logs_tag: true`,
  `planks_yield: 4`.
- **Map colour correct 36/36/36, triply encoded and agreeing**:
  descriptor `map_inner: 36, map_bark: 43, map_wood: 43`;
  `log_map_color` match sends form 2 → `map_wood` and form 3 →
  falls through to `map_inner` = 36 all axes — the divergent-
  species rule of §1.2 is implemented, not derived from the wood
  constant. `log_map_color_for_key` override parses
  `zc:stripped_cherry_wood[/axis_*]` → form 3 → 36 into
  `BlockProps`; and unlike cherry_wood (arm alone gives y=36,
  override rescues to 43), the hand props arm
  (`stripped_cherry` prefix: stripped-or-no-axis → 36) already
  computes 36 for all three keys — override is redundant here,
  not a rescue. Correct outcome; arm/override duplication is
  shared drift debt (gap 5).
- **Sound correct as data**: descriptor
  `sound: SoundGroup::CherryWood` and props arm
  `p.sound = SoundGroup::CherryWood` agree for the whole family
  including this form. No audio engine consumes `SoundGroup`
  yet (shared deferral), so this is data parity, not audible
  parity. Family remainder unchanged: cherry_planks still rides
  the generic planks arm (`SoundGroup::Wood`, only bamboo
  special-cased) and cherry_sapling is generic Grass — flagged
  in `cherry_wood.md` §2, neither is this row.
- **Appearance correct**: meshing `LOG_TILES` cherry row
  `[end 97, side 98, stripped_end 99, stripped_side 100]`;
  generic arm `stripped = form % 2 == 1`, `wood = form >= 2` ⇒
  `end_face` false ⇒ tiles[3] = stripped-side 100 on **all six
  faces**, all axes. Faithful `stripped_cherry_log.png` bundled
  both packs (pack.toml + TILE_NAMES verified); no dedicated
  stripped-wood texture in Minecraft either. Stripped-grain UV
  rotation on lying faces absent, shared pillar debt.
- **Item present (wave-16 fix)**: `fuel_block("zc:stripped_
  cherry_wood", STRIPPED_CHERRY_WOOD, 300)` in `ITEMS`
  (`zc-items/src/lib.rs:297-301`, appended `e81a7a9`,
  append-only ids). Mined drop: base-key default
  (`key.split('/').next()`, `builtin.rs:1525`) resolves any axis
  → item ×1; `/give` resolves; fuel 300 attached. This closes
  the headline gap of `cherry_wood.md` for this form — that
  file's §2 item-absence statements are superseded. Guard test
  `every_log_form_and_recipe_key_resolves_to_item` now asserts
  every descriptor form + recipe key resolves.
- **Production present**: viewer axe-strip via generic
  `stripped_form` (form 2→3, axis kept: 263/264/265 →
  266/267/268; form 3 → `None`, no-op correct). Recipe
  4× `zc:stripped_cherry_log` → 3 `zc:stripped_cherry_wood`
  exact-key, `needs_table: false` (`zc-items:792-797`) — present
  as data, but placed after planks recipes, so one-key craft
  with ≥1 stripped log held always picks planks first: **4→3 is
  one-key-unreachable** until grid/chooser (documented priority
  collision, owner decision open). Count model also cannot
  enforce the shaped 2×2 (1×4 would craft). Inherited bug:
  creative-mode axe-strip does nothing (strip block inside
  `if self.survival`, `viewer.rs:609`; `stripped_oak_log.md`
  gap 1, all species).
- **Consumption present as data**: `CHERRY_LOGS` any-of group
  (all four forms, species-exact) → 4 cherry_planks. Campfire/
  smoker/furnace/charcoal consumers absent (no such blocks/
  engines); hanging-sign/shelf correctly do **not** name this
  block (they don't exist yet either).
- **Placement/anchor generic**: sim clicked-face axis via
  `log_family` (form preserved); leaves anchor via `is_log` +
  `in_logs_tag` (anchors any species' leaves, `#logs`-correct);
  creative inventory hides axis variants semantically, showing
  axis=y once.
- **Survival source blocked upstream**: cherry_log has no
  survival source (no cherry grove biome, no cherry_leaves/tree
  placer, sapling stalls stage 1 — `cherry_log.md` gaps), so
  both production paths are creative/`/give`-fed until the loop
  closes.
- **No test names stripped_cherry_wood** (grep of
  `crates/*/tests/` clean for cherry wood forms): map 36-all-
  axes vs wood-43 contrast, CherryWood sound, stripped-side-all-
  faces, strip 265→268, drop-by-axis, recipe exactness are
  unasserted specifically; only the generic item-resolution
  guard covers this form.
- Shared consumers absent: fire engine (5/5 inert), furnace
  (charcoal; fuel field ready), campfire/smoker, note-block
  instrument field, explosion drop decay.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Survival ingredient source | cherry grove trees → strip/craft | no biome/leaves/placer, sapling stalls; creative-fed only | High for loop, separate waves |
| 2 | Recipe priority vs planks | grid arrangement, player chooses | planks-first ⇒ 4→3 one-key-unreachable; 2×2 shape unmodelled | Medium — owner call, inherited |
| 3 | Sound consumer | `CHERRY_WOOD` audible | CherryWood ✓ descriptor+props; no audio engine; planks generic | Low, shared + family remainder |
| 4 | Campfire/smoker/charcoal | `#logs` consumers, fuel 300 | blocks/engines absent; data ready | Low, shared deferrals |
| 5 | Map logic duplicated | one data source | descriptor + override + props arm all give 36 (agree here) | Low — drift risk only |
| 6 | Tests | — | generic item guard only; no form-specific pins | Low–Medium |
| 7 | Creative axe-strip | strips, no durability cost | survival-gated viewer block, all species | Low–Medium, inherited |
| 8 | Grain UV rotation / fire | grain along axis; 5/5 | absent/inert data | Low, shared |
| 9 | Row itself (states/item/tiles/map/sound/strip/recipes/drop) | §1 | **landed correct, waves 12+16** | None — verified this file |

## 4. Parity plan (delta only)

1. **Form-specific pins** (XS tests, no code): map
   266/267/268 → 36/36/36 with the divergent contrasts in the
   same assertion — cherry_wood 263/264/265 → 43 and lying log
   258/259 → 43 (pair/triple assertion; this is the pin that
   catches deriving form 3 from `map_wood`); sound CherryWood
   on all 12 cherry states; `tile_for_face` stripped-side 100
   on all 6 faces of 266–268; strip 265 → 268 axis kept, axe on
   268 no-op; loot each axis → stripped_cherry_wood item ×1;
   recipes 4 stripped logs → 3, 2 stripped + 2 unstripped →
   none, 4 cherry_log → cherry_wood never stripped, 1 stripped
   wood → 4 cherry_planks (never oak); oak leaves beside 266
   distance 1. Hanging-sign/shelf negatives when those land:
   6 stripped *wood* + 2 chain → no sign (stripped log
   required).
2. **Family sound remainder** (XS, same pass as pins or
   descriptor-driven props): cherry_planks props →
   CherryWood beside the bamboo special-case. Sapling sound/map
   is its own row (`cherry_sapling.md`), do not fold silently.
3. Recipe priority: owner decision once for all species
   (planks-first + documented debt vs wood-first vs chooser/
   grid). No stripped-wood-specific change.
4. Optional cleanup: delete per-species props-arm map lines
   (descriptor override is authority) — shared, record don't
   block; this form is unaffected either way (arm agrees).
5. `--` scope: at family-criteria parity now (row/map/sound/
   appearance/item/strip/recipes/drop/anchor). Survival
   source, campfire/furnace, recipe reachability, audio are
   recorded deferrals, none form-specific. BLOCK-LIST line 105;
   mark with family grouping per `cherry_log.md` owner
   questions.

## 5. Architecture blockers

- **B1 (survival loop, inherited)**: cherry_leaves (pink,
  fixed-colour untinted, petal particles deferred) + branching
  tree placer + cherry grove biome (`cherry_log.md`). Both
  production paths inherit the missing ingredient; nothing
  stripped-wood-specific.
- **B2 (shared, pre-existing)**: recipe chooser/grid (4→3
  reachability + 2×2 shape), campfire/smoker/furnace/fire/audio
  engines, strip in viewer not zc-sim + creative-strip gate,
  lying-grain UV rotation, props-arm vs descriptor duplication,
  explosion drop decay.
- Non-blockers checked: id space (314/65536), atlas (121/256),
  save palette (slash keys), item ids (appended, guard-tested),
  lighting/physics (opaque cube), creative hiding, sapling-arm
  capture (`stripped_cherry_wood` cannot match the `_sapling`
  drop chain; base-key drop default verified).

## 6. Open questions for owner

1. `--` for stripped cherry wood now at family criteria, with
   survival source / recipe priority / audio as recorded
   deferrals (recommended), or hold for the grove loop? (Same
   question as `cherry_wood.md` §6 Q2 — decide once for the
   family.)
2. Recipe priority (inherited, still open): planks-first with
   4→3 one-key-unreachable until chooser/grid (recommended),
   or wood-first?
3. Map 36: accept Wiki inner-colour + stripped-pattern
   inference, or Mojang data-generator verification pass for
   all species at once (esp. divergent cherry 36-vs-43, pale
   14-vs-11, acacia 21)?
4. Cherry_planks CherryWood sound in the pin pass
   (recommended) or with descriptor-driven props cleanup?

## Uncertainty flags

- Map 36 all axes: Wiki inner colour + stripped pattern,
  consistent across Stripped Log / Wood / Planks infobox lists;
  dump has no map colours. The form-3 → inner (not `map_wood`)
  rule is the load-bearing inference; Mojang pull settles it
  with the whole constant table.
- Sound `CHERRY_WOOD` for stripped-wood form: Wiki family
  statement, no per-form exception known; dump has no sound
  field. Axe-strip action sound generic ⚠ [verify] at audio
  scoping.
- Planks from stripped wood: Wiki; dump lists cherry_log only
  (tag flattening). Implemented via `CHERRY_LOGS`.
- 4 stripped → 3 stripped wood: **dump-verified by direct
  read** (153×4 → 164×3). Campfire/soul/smoker naming item 164
  and hanging-sign/shelf naming only 153: dump-verified shapes,
  interpreted as `#logs` variants vs form-exact respectively.
- Row/drop/item ids: dump-verified (block 84, states 240–242,
  item 164). Bass / 5/5 / fuel 300 / charcoal / JE lava quirk:
  Wiki-generic log rules, low risk.
- Structure-palette natural source: none known for cherry
  ⚠ [verify] at structure scoping.

## Size estimate

**XS**: form-specific test pins only (+ optional cherry_planks
sound one-liner); zero new states/tiles/items/code paths — the
block shipped in wave 12 and its item in the wave-16 fix.
Survival source is the L terrain programme (`cherry_log.md`);
audio/campfire/furnace are shared engine waves.
