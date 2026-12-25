# stripped_dark_oak_log — deep analysis

Block-by-block parity programme. Stripped variant of the dark oak
family; family spec, degenerate map pair and MegaOnly growth live in
`dark_oak_log.md` and are **not** re-derived here. This file confirms
only what is stripped-specific: map colour, recipes, strip
interaction, and current-code traps. Sources: minecraft-data Java
26.1 local dump (blocks/items/recipes, read directly for this file),
Minecraft Wiki via `dark_oak_log.md` §1, our code at HEAD `3343b38`
plus the in-flight working tree (descriptor landed in wave 11,
birch/jungle/acacia/cherry rows being added; registry 269 states /
101 tiles in that tree, dark oak family not in it). Headline:
**map colour 26 COLOR_BROWN on all three axes — confirmed, and
uniquely it is 26 for the whole family**, so stripped dark oak is
the one stripped log where every clone rule (inner-everywhere,
axis rule, planks-copy) gives the same answer and only the number
can be wrong. It does not exist yet; it should land as 3 of the
family's 12 states in the dark_oak_log wave, not as its own wave.

## 1. Minecraft spec (stripped-specific, confirmed)

### 1.1 Row

`minecraft:stripped_dark_oak_log`, block id 66, states 186–188,
default 187, `axis ∈ {x,y,z}` default y, item id 154
(dump-verified). Hardness **2.0**, blast **2.0**, `mineable/axe`, no
correct-tool requirement (drops itself by hand), filterLight 15,
emission 0, opaque full cube, stack 64. Break ticks as oak/spruce
(hand 60, wooden axe 30, stone 15, iron 10, diamond 8). Stripped
grain on side faces, stripped end-grain caps perpendicular to axis.
Placement axis from clicked face; breaking any axis drops the one
item. Silk/Fortune no effect. Sound generic wood (no species sound
type — cherry/bamboo are the exceptions), note bass, friction 0.6,
push NORMAL, opaque conductor, suffocates, spawn surface.
Flammability ignite 5 / burn 5, fuel 300 ticks, smelts to charcoal,
`logs_that_burn`, JE no direct lava ignition. ⚠ Wiki-generic log
rules; dump carries none of these fields. Tags `dark_oak_logs`,
`logs`, `logs_that_burn`, `mineable/axe` [tag list verify against
Mojang tag data — dump carries no tags].

### 1.2 Map colour — confirmed 26 on ALL axes (and all forms)

**`stripped_dark_oak_log` axis=x, y and z are all map colour 26
COLOR_BROWN.** Unlike spruce (stripped 34 vs lying bark 26) or birch
(stripped 2 vs lying bark 14), dark oak has no axis rule to remove:
unstripped log top, unstripped bark, stripped log, wood and
stripped wood are **all 26** (`dark_oak_log.md` §1.2: Wiki Log
infobox single entry; map-colour table lists every dark oak variant
under 26 with no "(side)" qualifier; Stripped Log infobox likewise
single 26; coincides with dark_oak_planks 26 already in our props).

Consequences, different from every sibling stripped analysis:

- Descriptor row is degenerate: `map_inner: 26, map_bark: 26`.
  `log_map_color` (stripped → inner, lying unstripped → bark)
  returns 26 on all 12 family states regardless of branch — the
  form rule is unobservable for this species. Test must assert
  **26 on all 12**, not a pair difference.
- Clone traps are numeric only: oak arm → 13 stripped (wrong),
  spruce arm → 34 stripped / 26 lying (stripped wrong, lying right
  by coincidence — the dangerous half-pass), birch arm → 2,
  planks-copy → 26 (right answer, wrong reasoning; do not let it
  justify a one-colour descriptor simplification that would break
  spruce/birch/jungle/acacia/cherry).
- Provenance: Wiki two ways, dump has no map colours. High
  confidence; Mojang data-generator pull would settle definitively.

### 1.3 Strip interaction (how this block comes to exist)

- Axe-use on placed `dark_oak_log` (any axis) → stripped, **same
  axis**, 1 axe durability, irreversible, no item drop. Use beats
  placement; sneaking does not prevent stripping.
- Axe-use on `dark_oak_wood` → `stripped_dark_oak_wood`, **not**
  this block. Axe-use on stripped dark oak log itself: nothing
  (placement proceeds normally).
- No crafting recipe creates it (dump search: no recipe result is
  item 154), and no tree feature places it — 2x2 trunk/branches are
  unstripped. ⚠ Structure palette (woodland mansion beams/pillars
  use stripped variants, `dark_oak_log.md` §1.4) is the only natural
  source [verify exact variants at structure scoping]; not this
  row's problem.

### 1.4 Recipes — dump-verified consuming set

Read directly from 26.1 `recipes.json` (item 154 as ingredient):

| Recipe | Shape | Result |
|---|---|---|
| 4 stripped dark oak log → stripped dark oak wood | 2×2 `[[154,154],[154,154]]` | 3 `stripped_dark_oak_wood` |
| 6 stripped + 2 iron_chain → dark oak hanging sign | chains top corners, logs 2 rows of 3 | 6 `dark_oak_hanging_sign` |
| 6 stripped → dark oak shelf | top row + bottom row, middle empty | 6 `dark_oak_shelf` |
| 3 stripped (bottom row) + sticks + coal → campfire | `#logs` slot, dump-expanded variant | 1 `campfire` |
| 3 stripped + sticks + soul_sand → soul campfire | `#logs` slot | 1 `soul_campfire` |
| 4 stripped around furnace → smoker | `#logs` slot | 1 `smoker` |

Plus tag/semantic recipe the dump flattens:

- **1 stripped dark oak log → 4 dark_oak_planks**, shapeless,
  species-exact. Dump lists only `dark_oak_log` (item 141) → 4
  planks; stripped/wood variants are Wiki semantics (known dump
  limitation, same as spruce/birch). All four family forms feed the
  species `any_of` group; never oak/spruce planks.
- **Standing sign does NOT use stripped logs**: `dark_oak_sign` =
  6 dark_oak_planks + 1 stick → 3 (dump-verified). Only hanging
  sign and shelf consume this form, both species-exact: stripped
  oak/spruce log must be rejected (negative tests §4).
- Exactness split: planks accepts any single dark oak form
  (summed `any_of` correct); stripped wood requires **4 of this
  exact form** — 2 log + 2 stripped must refuse, 4 unstripped makes
  `dark_oak_wood` (dump: `[[141,141],[141,141]]` → 3), not stripped
  wood. Campfire/smoker accept it as a generic `#logs` slot.

## 2. ZaCraftntion today

- **Absent entirely**: no registry row, item, tile, recipe or strip
  target for any dark oak log form (grep `dark_oak_log` /
  `stripped_dark` in `crates/`: zero hits). Neighbours present:
  `dark_oak_planks` (state 178, map 26, fuel 300, `PLANKS` group,
  creative-sourced) and `dark_oak_sapling` (197/201, stalls stage 1;
  single-parking correct, 2x2 MegaOnly growth absent — family file).
- **Descriptor prerequisite is paid**: `WOOD_SPECIES` +
  `log_family` / `log_family_state` / `is_log` / `stripped_form` /
  `log_map_color` landed wave 11; viewer strip already gates on
  `stripped_form`, leaves anchor on `is_log`, sim axis placement and
  meshing `LOG_TILES` are generic. Dark oak is therefore one
  descriptor row `(26, 26)` + data, zero new behaviour code — the
  sequencing `dark_oak_log.md` B1 demanded. In-flight rows
  (birch 2/14, jungle 10/34, acacia 15/11, cherry 36/43) prove the
  pattern; dark oak queues after them in BLOCK-LIST order
  (log 76 → stripped 87 → wood 98 → stripped wood 106).
- **Props are still per-species prefix arms**, not descriptor-driven
  (`apply_minecraft_props`: spruce/birch/jungle/acacia/cherry arms
  each hand-write blast/map/sound/5-5). Dark oak needs its own arm
  or the genericisation; either way two traps are live:
  1. **Prefix trap**: `key.starts_with("zc:dark_oak")` would swallow
     `zc:dark_oak_planks` and `zc:dark_oak_sapling` (sapling arm
     sits later in the match). Safe shape, following siblings:
     `zc:dark_oak_log` | `zc:stripped_dark_oak` | `zc:dark_oak_wood`
     — note `stripped_dark_oak` also correctly covers
     `stripped_dark_oak_wood`.
  2. **Axis-variant drop trap (live in siblings)**: default
     `p.drop = Some(key)`, and the spruce/birch/jungle/acacia/cherry
     arms never remap it, so `zc:spruce_log/axis_x` drops the
     nonexistent item key `"zc:spruce_log/axis_x"` —
     `resolve_loot`'s `item_by_key` fails and a lying log drops
     nothing. Oak's arm remaps per form; dark oak's must too
     (stripped axis_x/z → `zc:stripped_dark_oak_log`), or fix
     generically by stripping the `/axis_*` suffix once for all
     species. Flagging here because stripped lying logs are exactly
     where it bites; verify siblings when fixing.
- **Signs/shelf/campfire/smoker absent**: no sign/wall/hanging-sign,
  shelf, chain item, campfire or smoker in `crates/`. Hanging sign
  needs block-entity text + rotation/facing/waterlogged states;
  shelf is its own BLOCK-LIST entry (204). Ingredient identity is
  recorded in §1.4 so those waves don't wire an `any_of` group.
- **Textures**: Faithful `stripped_dark_oak_log.png` +
  `stripped_dark_oak_log_top.png` verified present unbundled in both
  f32 and f64 clones; no tint. Stripped wood reuses stripped side.
- Recipe model (count ingredients + summed `any_of`, `needs_table`,
  `craft_first` priority) expresses planks and 4→3 stripped wood
  (exact-key ×4, `needs_table: false`); planks-vs-wood priority
  collision inherited from spruce §2 (holding 4 stripped: planks
  fires first under recommended order).
- Sapling-arm ordering checked: the `starts_with("zc:dark_oak")`
  drop entry sits inside the `key.contains("_sapling")` arm, so
  `zc:stripped_dark_oak_log` can never be captured by it. The
  reverse (log arm swallowing sapling/planks) is trap 1 above.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Existence | 3 states + 1 item + 2 tiles | nothing (no dark oak family) | **High** for block; S data in family wave |
| 2 | Map colour | 26 all axes, all forms | no row; spruce clone half-passes (lying 26 ✓, stripped 34 ✗) | Low, sneakiest numeric trap |
| 3 | Strip production | axe on dark_oak_log, axis kept, 1 durability | generic `stripped_form` ready, no target states | Medium — falls out of descriptor row |
| 4 | Axis-variant drop | any axis drops the item | sibling arms leak `/axis_x` drop key → no drop | Medium — must remap or generic-fix |
| 5 | Recipes | →4 planks; 4→3 stripped wood; hanging sign/shelf ingredient | planks exist, no log input; wood recipe missing all species; no sign/shelf/chain | Medium; sign/shelf are system waves |
| 6 | Leaf anchor `#logs` | stripped anchors any leaves | `is_log` generic, ready once row lands | Low — data only |
| 7 | Survival source | dark forest 2x2 trees, mansion stripped ⚠ | sapling stalls, no leaves/biome/structures | High for loop; family/terrain waves |
| 8 | Sound/flammability/fuel | Wood, 5/5, 300, charcoal | fields exist; no fire/furnace consumer | Low, shared |

## 4. Parity plan (delta on `dark_oak_log.md` §4)

1. Land with the dark oak family wave as descriptor data: form-1
   row — 3 states (keys `zc:stripped_dark_oak_log`, `…/axis_x`,
   `…/axis_z`), 1 `fuel_block(…, 300)` item, 2 tiles (stripped
   side/end into faithful-32x + faithful-64x, pack.toml, License v4
   hygiene; stripped wood reuses side). Descriptor row
   `name: "dark_oak", map_inner: 26, map_bark: 26,
   sound: SoundGroup::Wood`. Props arm per §2 trap 1 with
   **drop remapped per form** (trap 2): blast 2, map 26
   unconditionally, Wood, 5/5. Allocation: part of family
   12 states / 4 items / 4 tiles; isolated would be 3/1/2.
   Claiming no ids — ledger assigns. BLOCK-LIST 87, mark with
   family.
2. Strip/placement/anchor/creative-filter: no dark oak code —
   `stripped_form`, sim axis, `is_log`, descriptor creative
   exclusion cover all four. Verify by test.
3. Recipes in family wave: stripped joins `DARK_OAK_LOGS` any-of →
   4 dark_oak_planks; exact `4× stripped_dark_oak_log → 3
   stripped_dark_oak_wood` (add missing oak/spruce equivalents in
   same change if still absent). Hanging-sign/shelf/campfire/smoker
   deferred to their system waves with §1.4 exactness recorded.
4. Tests (stripped-specific, exact): **map 26 on x/y/z stripped
   and on all 12 family states** (degenerate-pair regression);
   strip axis=z log → stripped axis=z, durability −1; axe on
   stripped → no-op, placement proceeds; axe on dark_oak_wood →
   stripped wood (not this block); mining hand 60 / wooden axe 30 /
   diamond 8, drops 1 item **from axis=x and axis=z too**
   (drop-trap regression, run for spruce sibling as well); each
   form → 4 dark_oak_planks (not oak/spruce); 4 stripped → 3
   stripped wood, 2 log + 2 stripped refused, 4 unstripped → wood
   not stripped wood; hanging-sign/shelf negatives when those land:
   6 stripped oak log + 2 chain → no dark oak hanging sign; oak
   leaves beside stripped dark oak log distance 1, no decay;
   meshing axis=x East/West = stripped end tile, other faces
   stripped side; both packs resolve both tiles, not `missing`;
   props-arm negative: dark_oak_planks/sapling props unchanged by
   the new arm (prefix-trap regression).
5. `--` scope: inherits family criteria (`dark_oak_log.md` §4.2) —
   states+item+tiles+axis placement+strip+planks/wood recipes+
   map 26+anchor+axis drops. Hanging sign, shelf, MegaOnly growth,
   dark forest, mansion, fire/furnace are recorded shared
   deferrals, not silent gaps.

## 5. Architecture blockers

- **B1 (none stripped-specific)**: descriptor landed; this block is
  data. Remaining choice is props genericisation (descriptor-driven
  blast/map/sound/drop) vs one more hand arm — the axis-drop trap
  (§2) argues generic, and dark oak's degenerate pair makes it the
  cheapest species to prove the generic path on, but also the one
  least able to catch a wrong branch. Recommend generic fix +
  sibling regression tests, not a dark-oak-only patch.
- **B2 (sign/shelf systems)**: hanging sign block-entities +
  rotation/facing/waterlogged + chain item; shelf block + states.
  Separate waves; this block is only an ingredient row. Do not fake
  with inert items.
- **B3 (survival loop, inherited)**: dark_oak_leaves + MegaOnly
  grower + 2x2 placer + dark forest (`dark_oak_log.md` B2/B3).
  Stripped form additionally has no natural source until mansion
  palette lands; axe-strip is the intended path regardless.
- **B4 (shared, pre-existing)**: strip in viewer not zc-sim;
  recipe shape/chooser priority; fire/furnace consumers for
  5/5 + fuel 300; lying-log UV rotation (stripped grain included,
  branch logs expose it).
- Non-blockers checked: id space, atlas (101/256 in-flight),
  save palette (explicit keys), sapling-arm capture, engines
  species-agnostic once row exists.

## 6. Open questions for owner

1. Allocate all 12 family states together marking stripped (87) /
   wood (98) / stripped wood (106) with dark_oak_log (76)
   (recommended, spruce precedent), or strict BLOCK-LIST order
   (log unstrippable for several waves)?
2. Props: genericise `apply_minecraft_props` log handling from the
   descriptor now (fixing sibling axis-drop leak in the same
   change), or one more hand arm for dark oak with drop remap?
3. `--` for stripped dark oak log before hanging sign/shelf exist
   (recommended: yes, ingredient identity recorded in §1.4), or
   hold until sign wave? Same answer as stripped spruce §6 Q2
   should apply.
4. Accept Wiki provenance for uniform map 26 (two independent Wiki
   listings, no conflict), or require Mojang registration-data
   confirmation before `--`?

## Uncertainty flags

- Map 26 uniform: Wiki-sourced two ways (Log infobox single entry;
  colour table all variants under 26, no "(side)"); dump has no map
  colours. High confidence, flagged per convention.
- Planks from stripped form: Wiki; dump lists dark_oak_log only
  (known flattening). Stripped-wood, hanging-sign, shelf, campfire,
  soul-campfire, smoker recipes dump-verified incl. counts/shapes.
- Sound Wood / bass / 5/5 / fuel 300 / charcoal / push / conductor:
  Wiki-generic log rules; dark oak having no species sound type is
  Wiki-consistent (cherry/bamboo exceptions documented as such).
- Tag membership list and mansion stripped-variant palette:
  [verify] against Mojang tag/structure data at those waves.
- In-flight working-tree numbers (269 states / 101 tiles, sibling
  rows) are a snapshot of uncommitted parent work, not HEAD;
  allocation absolutes are the ledger's.

## Size estimate

**XS as data** inside the dark oak family wave (3 states + 1 item +
2 tiles + 2 recipe rows, zero behaviour code under descriptor);
family wave itself S. Optional props genericisation M-shared if
owner picks §6 Q2 generic. Sign/shelf/MegaOnly/dark-forest separate.
