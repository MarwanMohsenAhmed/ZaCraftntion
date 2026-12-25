# stripped_acacia_log — deep analysis

Block-by-block parity programme. This is the stripped variant of the
acacia log family; the family spec, map pair derivation, growth
shape, tests and owner questions live in `acacia_log.md` and are
**not** re-derived here. This file confirms only what is
stripped-specific: map colour, recipes, and the strip interaction.
Sources: minecraft-data Java 26.1 local dump (blocks/items/recipes,
verified by direct read for this file), Minecraft Wiki via
`acacia_log.md` §1, our code at HEAD `3343b38` (registry 221
states, tiles 85/256; wood-species descriptor landed in wave 11,
`45020ef`, with spruce as first new species).
Headline: **map colour is 15 COLOR_ORANGE on all three axes** —
confirmed, the inner colour everywhere, no axis function — and the
block is otherwise mechanically acacia_log with orange stripped
grain. It does not exist yet because no acacia log family exists
yet; under the landed descriptor it is 3 of the family's 12 states
plus one table row, not its own wave and not a clone.

## 1. Minecraft spec (stripped-specific, confirmed)

### 1.1 Row

`minecraft:stripped_acacia_log`, block id 64, states 180–182,
`axis ∈ {x,y,z}` default y, item id 152 (dump-verified).
Hardness **2.0**, blast **2.0**, `mineable/axe`, no correct-tool
requirement (drops itself by hand, dump `drops: [152]`),
filterLight 15, emission 0, opaque full cube, stack 64. Break
ticks as acacia_log (hand 60, wooden axe 30, diamond axe 8).
Stripped orange grain on the four side faces, stripped end-grain
caps on the axis-perpendicular faces. Placement axis from clicked
face; breaking any axis drops the one item. Silk/Fortune no effect.

### 1.2 Map colour — the confirmation asked for

- **15 COLOR_ORANGE on x, y and z.** Stripped forms show the
  species inner colour on all axes (acacia inner/top = 15, bark =
  11 STONE; `acacia_log.md` §1.2, Wiki Log/Stripped Log tables via
  `acacia_planks.md` verification). A lying stripped acacia log is
  15 where a lying unstripped one is grey 11 — stripping visibly
  changes the map, unlike spruce (34 vs 26, subtler) and exactly
  like birch (2 vs 14).
- The landed descriptor already encodes this correctly:
  `log_map_color` returns `map_inner` whenever `form % 2 == 1`
  (stripped forms) regardless of axis, `map_bark` only for lying
  unstripped. An acacia row with `map_inner: 15, map_bark: 11`
  yields stripped = 15/15/15 with zero new code. Clone traps if
  hand-written instead: oak stripped arm → 13 all axes; spruce
  row copy → 34; acacia_planks row copy → 15 all axes (right
  number here by coincidence, wrong for lying unstripped log/wood
  which must be 11 — the pair must be asserted together,
  `acacia_log.md` §4.4).
- Sound: generic wood (acacia has no species sound type, unlike
  cherry/bamboo); stripped and unstripped share
  `SoundGroup::Wood`, which is the descriptor row's `sound` field.
  Note-block bass, friction 0.6, push NORMAL, opaque redstone
  conductor, suffocates, mob-spawn surface. ⚠ Wiki-generic.
- Flammability ignite 5 / burn 5, fuel 300 ticks, smelts to
  charcoal, `logs_that_burn` member, JE no-direct-lava-ignition
  quirk. ⚠ Wiki-generic log rules, dump carries none of these.

### 1.3 Strip interaction (how this block comes to exist)

- Axe-use on a placed `acacia_log` (any axis) → stripped, **same
  axis**, 1 axe durability, irreversible, no item drop. Use beats
  placement; sneaking does not prevent stripping.
- Axe-use on `acacia_wood` → `stripped_acacia_wood`, **not** this
  block. Axe-use on stripped acacia log itself: nothing (placement
  proceeds normally).
- No crafting recipe creates it and it never generates in trees.
  ⚠ Savanna village buildings may place stripped variants as
  beams (`acacia_log.md` §1.4, structure palette [verify] at
  village scoping) — the only natural source, not this row.
- Our side this is already generic: viewer strip calls
  `builtin::stripped_form(hit.block_state)` (wave 11), which maps
  form 0→1 / 2→3 same axis through `WOOD_SPECIES` and returns
  `None` on stripped forms and sentinel cells. Acacia strips the
  moment its row exists; no viewer change. (Strip living in the
  viewer rather than zc-sim use-on-block remains shared debt.)

### 1.4 Recipes — dump-verified for this file

Item ids resolved against 26.1 `items.json`; every recipe whose
ingredients or result touch item 152:

| Recipe | Shape | Result |
|---|---|---|
| 1 stripped acacia log → acacia planks | shapeless ⚠ | 4 `acacia_planks` |
| 4 stripped acacia log → stripped acacia wood | 2×2 `[[152,152],[152,152]]` | 3 `stripped_acacia_wood` (item 163) |
| 6 stripped acacia log + 2 iron chain → acacia hanging sign | chains top corners (item 400), logs 2 rows of 3 | 6 `acacia_hanging_sign` (item 1005) |
| 6 stripped acacia log → acacia shelf | two rows of 3, empty middle row | 6 `acacia_shelf` (item 306) |

- ⚠ Planks: dump lists only `acacia_log` (item 138) → 4 planks;
  stripped/wood variants are Wiki-sourced (known dump limitation,
  `acacia_log.md` §1.3). All four family variants feed the species
  `ACACIA_LOGS` any-of group — its own group, never oak `LOGS`
  (acacia logs crafting oak planks is the standing trap).
- **Standing sign does NOT use stripped logs**: `acacia_sign` =
  6 acacia planks + 1 stick → 3 (dump-verified, items 40/947).
  Only the **hanging** sign and the **shelf** consume stripped
  logs, both species-exact: stripped acacia makes acacia hanging
  signs/shelves, never another species', and unstripped acacia
  logs must be rejected (negative tests §4). This variant
  identity — not key-prefix matching — is what the descriptor
  row provides.
- Dump also shows campfire / soul campfire / smoker shapes with
  item 152 in the `#logs` slots: that is tag flattening in the
  dump (one representative variant per tag slot), **not**
  stripped-acacia-specific recipes. Any `#logs` member works in
  game; do not wire these as stripped-only.
- Tags: `acacia_logs`, `logs`, `logs_that_burn`, `mineable/axe`
  (⚠ Wiki tag table). `#logs` consumers: campfire (3), smoker
  (4), leaf-decay anchor for any species' leaves — our anchor is
  already `builtin::is_log(state)` (`zc-behavior/src/leaves.rs`,
  wave 11), so stripped acacia anchors oak leaves on landing,
  fixing the old oak-only behaviour for this species for free.

## 2. ZaCraftntion today

- **Nothing acacia-log exists** (checked HEAD `3343b38`): no
  registry row, item, tile, recipe or strip target for any acacia
  variant; `WOOD_SPECIES` holds oak / pale_oak (partial) / spruce
  only. Around it: `acacia_planks` (state 176, map 15, fuel 300,
  creative-only), `acacia_sapling` (190/195, stalls at stage 1 —
  oak-only growth, forking placer absent, `acacia_log.md` §2).
  No acacia_leaves.
- **Descriptor machinery is landed and generic** (wave 11):
  `log_family` / `log_family_state` / `is_log` / `stripped_form` /
  `log_map_color` in zc-registry; meshing `LOG_TILES` parallel
  table; sim clicked-face axis via `log_family`; viewer strip via
  `stripped_form`; leaves anchor via `is_log`. Spruce proved the
  path: 12 states + row + tiles + items + `SPRUCE_LOGS` recipe,
  zero species match arms. Acacia is the same shape of change.
- **Sapling-arm ordering trap still live to test against**: props
  arm `key.contains("_sapling")` with drop chain
  `key.starts_with("zc:acacia") => "zc:acacia_sapling"`
  (`builtin.rs:1376`). `zc:stripped_acacia_log` does not contain
  `_sapling` and does not start with `zc:acacia`, so it cannot be
  captured today — but the regression test (stripped acacia drop
  is itself, never the sapling) belongs in the family wave
  (`acacia_log.md` §4.4), and no new `starts_with("zc:acacia")`
  log arm may be added: it would swallow planks/sapling. Props
  for the family must resolve through the descriptor row, as
  spruce's do.
- **Signs/shelves/chains do not exist**: no sign, wall-sign,
  hanging-sign, shelf, chain, campfire or smoker block/item in
  `crates/`. Hanging sign alone is 64 states (attached × rotation
  0–15 × waterlogged, dump 6099–6162) plus block-entity text;
  standing sign 32 states. The hanging-sign and shelf recipes
  therefore have neither result nor (for the sign) chain
  ingredient today — sign/shelf-system waves, not rows. Do not
  fake inert items.
- **Recipe model**: count-based ingredients + summed `any_of`,
  `needs_table`, `craft_first` priority. Stripped consequences:
  4→3 stripped wood is species+variant-exact single-key (model
  enforces it; 2 stripped + 2 unstripped must refuse — summed
  any-of would wrongly accept, so it must be an exact-key
  ingredient, not a group); hanging sign 6+2 and shelf 6 are
  count-expressible but 3×3 (`needs_table: true`) and blocked on
  the sign/shelf systems anyway; planks-vs-wood one-key priority
  collision inherited (`acacia_log.md` §6 Q2).
- **Textures**: Faithful source present unbundled both
  resolutions: `stripped_acacia_log.png` (side) +
  `stripped_acacia_log_top.png` (end) under
  `~/workspace/faithful-ref/{f32,f64}/…/block/` (verified by
  listing for this file); stripped wood reuses the side tile.
  Atlas 85/256 — capacity is not a constraint. No tint.
- Engines ready once the row exists: mining/loot (axe/self-drop),
  blast/piston/spawn/conduction/suffocation, save palette
  (key-based), lighting (opacity 15), creative inventory axis
  exclusion (descriptor-driven since wave 11).

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Existence | 3 states + 1 item + 2 tiles | nothing (no acacia family) | **High** for block; XS data in family wave |
| 2 | Map colour | **15 all axes** | no row; oak clone → 13, spruce copy → 34, planks copy → 15 here but 15 lying-unstripped (must be 11) | Low, pair assertion catches all |
| 3 | Strip production | axe on acacia_log, axis kept, 1 durability | generic `stripped_form` landed; no acacia row to strip to | Medium — closes with family row |
| 4 | Recipes | →4 planks; 4→3 stripped wood; hanging sign + shelf ingredient | planks exist, no log input; wood recipe missing all species; no sign/shelf/chain | Medium; sign/shelf parts are system waves |
| 5 | Leaf anchor `#logs` | stripped anchors any leaves | `is_log` generic since wave 11; acacia not in table yet | Low — closes with family row |
| 6 | Sound/flammability/fuel | Wood, 5/5, 300, charcoal | descriptor fields exist; no fire/furnace consumer | Low, shared |
| 7 | Natural source | savanna village beams ⚠ | no savanna/villages | Low for this variant; terrain programme |
| 8 | Survival loop | sapling → forking tree → logs → strip | sapling stalls stage 1, no leaves/forking placer | High for loop; family file §4.2, not this row |

## 4. Parity plan (delta on `acacia_log.md` §4)

1. Land with the acacia family wave as descriptor data: one
   `WoodSpecies` row (`name: "acacia"`, 12 explicit state ids,
   `map_inner: 15`, `map_bark: 11`, `sound: Wood`) — stripped log
   is form 1, keys `zc:stripped_acacia_log`, `…/axis_x`,
   `…/axis_z`; 1 `fuel_block(…, 300)` item; 2 tiles (stripped
   side/end) in both Faithful packs + `LOG_TILES` row. Props from
   descriptor: blast 2, map 15 all axes, Wood, 5/5, drop self.
   Allocation is part of family 12 states / 4 items / 4 tiles
   (registry 221 → 233, tiles 85 → 89/256 if allocated next —
   claiming no ids, ledger assigns). BLOCK-LIST line 85,
   interleaved; mark with family.
2. Strip/placement/anchor: no acacia code — `stripped_form`,
   sim axis rewrite and `is_log` anchor are generic since wave 11.
   Verify, don't reimplement.
3. Recipes in family wave: stripped joins `ACACIA_LOGS` any-of →
   4 acacia planks (own group); `4× stripped_acacia_log → 3
   stripped_acacia_wood` as exact-key ingredient (add oak/spruce
   equivalents in the same change if still missing).
   Hanging-sign (6+2 chain → 6) and shelf (6 → 6) recipes
   deferred to sign/shelf waves; record species-exactness +
   unstripped-rejection now so those waves don't wire any-of
   groups. Campfire/smoker `#logs` slots stay tag-generic.
4. Tests (stripped-specific, exact): map 15 on x/y/z **and**
   lying unstripped log/wood = 11 (pair assertion); strip axis=z
   log → stripped axis=z, durability −1; axe on stripped → no
   strip, placement proceeds; axe on acacia_wood → stripped wood
   (not this block); drop of every stripped axis is
   `zc:stripped_acacia_log`, never `zc:acacia_sapling`
   (sapling-arm regression); each family variant → 4 acacia
   planks (not oak/spruce); 4 stripped → 3 stripped wood;
   2 stripped + 2 unstripped → no wood; 4 stripped oak/spruce →
   no acacia wood; hanging-sign/shelf negatives when those land:
   6 unstripped acacia logs (+2 chain) → no hanging sign,
   6 stripped spruce → no acacia shelf; oak leaves beside
   stripped acacia log distance 1, no decay; meshing axis=x
   East/West = stripped end tile, other faces stripped side;
   both packs resolve both tiles, not `missing`.
5. `--` scope: inherits family criteria (`acacia_log.md` §4.3) —
   states+item+tiles+axis placement+strip+planks/wood recipes+
   map 15+anchor. Hanging sign, shelf, villages, growth/savanna,
   fire/furnace are recorded shared deferrals, not silent gaps.

## 5. Architecture blockers

- **None stripped-specific.** The descriptor decision that gated
  the spruce/birch analyses is settled and landed (wave 11);
  acacia is data. Remaining blockers are shared systems:
- **B1 (sign/shelf system)**: hanging sign needs block-entity
  text, attached/rotation/waterlogged states (64), chain item,
  ceiling/wall placement rules; shelf is its own block family.
  This block is only an ingredient row in both. XL-adjacent
  shared work; do not fake with inert items.
- **B2 (survival loop)**: acacia_leaves + forking trunk placer +
  savanna (`acacia_log.md` B3/B4). Stripped variant itself needs
  none of it — axe production works on any placed log — but
  renewable supply does.
- **B3 (shared, pre-existing)**: strip in viewer not zc-sim;
  recipe shape/chooser priority (planks vs wood from ×4);
  fire/furnace consumers for 5/5 + fuel 300 + charcoal;
  lying-grain UV rotation (stripped grain included). All recorded
  in family file; none blocks the row.
- Non-blockers checked: id space (221/65536), atlas (85/256),
  save palette (explicit keys), sapling-arm capture (§2 —
  test-locked), engines species-agnostic.

## 6. Open questions for owner

1. Allocate all 12 acacia family states together in the
   acacia_log wave, marking this entry (line 85) with it
   (recommended, family §6 Q4), or strict BLOCK-LIST order —
   which would leave acacia_log unstrippable for several waves?
2. `--` for stripped acacia log before hanging signs/shelves
   exist (recommended: yes — separate system waves, ingredient
   identity + negatives recorded here), or hold until sign wave?
3. Recipe priority planks-first vs wood-first (family §6 Q2) —
   one answer for all species; stripped ×4 is where it bites.
4. Savanna village stripped-beam palette [verify] — settle at
   village scoping, or fold into a Mojang structure-data pull
   with other worldgen verification?

## Uncertainty flags

- Map **15 all axes**: Wiki-sourced (Stripped Log list + acacia
  inner 15 via `acacia_planks.md`); dump carries no map colours.
  No conflicting source found; the descriptor formula
  (stripped → inner) is already test-proven on oak/spruce.
  Mojang data-generator pull would settle definitively.
- Planks from stripped variant: Wiki; dump lists acacia_log only
  (known limitation). Stripped-wood, hanging-sign and shelf
  recipes are dump-verified including counts (4→3, 6+2→6, 6→6)
  by direct read for this file.
- Campfire/smoker dump shapes naming item 152 are tag flattening,
  not variant-specific recipes — flagged so nobody wires them
  stripped-only.
- Sound Wood / bass / 5/5 / fuel 300 / charcoal: Wiki-generic log
  rules. Acacia having no species sound type is Wiki-consistent
  (cherry/bamboo exceptions documented as such).
- Village natural source and exact stripped usage: [verify] at
  structure scoping.

## Size estimate

**XS as data** inside the acacia family wave (3 states + 1 item +
2 tiles + 2 recipe rows, zero behaviour code — descriptor,
strip, anchor, meshing and sim axis are already generic).
Sign/shelf systems and the growth/savanna loop are separate
waves priced in `acacia_log.md`.
