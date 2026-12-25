# stripped_spruce_log — deep analysis

Block-by-block parity programme. This is the stripped variant of the
spruce log family; the family spec, descriptor design (§4.1), tests
(§4.4) and owner questions live in `spruce_log.md` and are **not**
re-derived here. This file confirms only what is stripped-specific:
map colour, sound, recipes (incl. signs), and the strip interaction.
Sources: minecraft-data Java 26.1 local dump (blocks/items/recipes,
verified by direct read), Minecraft Wiki via `spruce_log.md` §1,
our code at HEAD `12f4494` (registry 209 states, tiles 81/256).
Headline: mechanically identical to spruce_log except appearance,
map colour, and two recipe roles — and it does not exist yet,
because no spruce log family exists yet. It should land as 3 of the
family's 12 states in the spruce_log wave, not as its own wave.

## 1. Minecraft spec (stripped-specific, confirmed)

### 1.1 Row

`minecraft:stripped_spruce_log`, block id 61, states 171–173,
`axis ∈ {x,y,z}` default y (dump-verified). Hardness **2.0**, blast
**2.0**, `mineable/axe`, no correct-tool requirement (drops itself
by hand), filterLight 15, emission 0, opaque full cube, stack 64.
Break ticks as spruce_log (hand 60, wooden axe 30, diamond axe 8).
Stripped grain on the four side faces, stripped end-grain caps on
the axis-perpendicular faces. Placement axis from clicked face;
breaking any axis drops the one item. Silk/Fortune no effect.

### 1.2 Map colour and sound — the two confirmations asked for

- **Map colour 34 PODZOL on all three axes.** Stripped forms show
  the inner colour everywhere (spruce inner = 34, bark = 26;
  `spruce_log.md` §1.2, Wiki Log infobox + Stripped Log list +
  map-colour table). No axis function: a lying stripped spruce log
  is 34, where a lying unstripped one is 26. Clone traps: oak
  stripped gives 13 on all axes (wrong number, right shape); copying
  the spruce_log axis rule without the stripped exception gives
  26 lying (wrong). Descriptor form: `map_top` whenever variant is
  stripped, regardless of axis — already the §4.1 step-2 formula.
- **Sound: generic wood.** Spruce has no species sound type (unlike
  cherry's `CHERRY_WOOD`, `cherry_log.md`); stripped and unstripped
  share `SoundGroup::Wood`. Note-block instrument bass, friction
  0.6, push NORMAL, opaque redstone conductor, suffocates,
  mob-spawn surface. ⚠ Wiki-generic log rules, dump carries none
  of these fields.
- Flammability ignite 5 / burn 5, fuel 300 ticks, smelts to
  charcoal — same as unstripped, `logs_that_burn` member, JE
  no-direct-lava-ignition quirk. ⚠ Wiki-generic.

### 1.3 Strip interaction (how this block comes to exist)

- Axe-use on a placed `spruce_log` (any axis) → stripped, **same
  axis**, 1 axe durability, irreversible; no item drop. Use beats
  placement (right-click with axe in hand strips instead of placing
  against the log); sneaking does not prevent stripping.
- Axe-use on `spruce_wood` → `stripped_spruce_wood`, **not** this
  block. Axe-use on stripped spruce log itself: nothing (placement
  proceeds normally).
- No other production path: no crafting recipe creates it, and it
  does not generate in trees. ⚠ Structure generation (taiga village
  buildings use spruce logs/stripped variants as beams,
  `spruce_log.md` §1.4) is the only natural source — [verify] exact
  structure palette when villages are scoped; not this block's row.

### 1.4 Recipes — where stripped is load-bearing

Dump-verified (`recipes.json` 26.1, item ids resolved):

| Recipe | Shape | Result |
|---|---|---|
| 1 stripped spruce log → spruce planks | shapeless ⚠ | 4 `spruce_planks` |
| 4 stripped spruce log → stripped spruce wood | 2×2 `[[149,149],[149,149]]` | 3 `stripped_spruce_wood` |
| 6 stripped spruce log + 2 iron chain → spruce hanging sign | chains top corners, logs 2 rows of 3 | 6 `spruce_hanging_sign` |

- ⚠ Planks: dump lists only `spruce_log` (item 135) → 4 planks;
  the stripped/wood variants are Wiki-sourced (known dump
  limitation, `spruce_log.md` §1.3). All four family variants feed
  the species `any_of` group.
- **Standing sign does NOT use stripped logs**: `spruce_sign` =
  6 spruce planks + 1 stick → 3 (dump-verified). Only the
  **hanging** sign consumes stripped logs, and it is species-exact:
  stripped spruce logs make spruce hanging signs, never another
  species'. This is the recipe that makes stripped-vs-unstripped
  identity load-bearing (an unstripped log must be rejected —
  negative test in §4).
- Chain item is `iron_chain` in 26.1 naming (item 400).
- Tags: `spruce_logs`, `logs`, `logs_that_burn`, `mineable/axe`.
  `#logs` consumers: campfire (3), smoker (4), leaf-decay anchor
  for any species' leaves (variant/axis irrelevant).

## 2. ZaCraftntion today

- **Nothing spruce-log exists** (checked HEAD `12f4494`): no
  registry row, item, tile, recipe, or strip target for any spruce
  variant. Around it: `spruce_planks`, `spruce_sapling` (stalls at
  stage 1), podzol. Faithful source present unbundled both
  resolutions: `stripped_spruce_log.png` (side) +
  `stripped_spruce_log_top.png` (end) under
  `~/workspace/faithful-ref/{f32,f64}/…/block/`; also
  `spruce_sign.png` / `spruce_hanging_sign.png` for the sign wave.
- **Oak stripped precedent works**: `stripped_oak_log` family
  states, `fuel_block(…, 300)` item, in oak `LOGS` any-of group →
  4 oak planks. Props arm (`builtin.rs` oak-family arm) already
  encodes the stripped map exception shape:
  `(axis_x|axis_z) && !contains("stripped")` → bark colour else
  inner — but with oak numbers (34/13); a spruce clone of this arm
  yields stripped = 13, wrong (§1.2). Descriptor §4.1 step 2
  replaces it with data.
- **Strip interaction is oak-only and viewer-side**:
  `zc-render/examples/viewer.rs` gates on `oak_log_family`,
  family 0/2 → family+1 same axis, 1 durability via
  `inventory.damage_tool`. Spruce log (when it lands) would not
  strip at all under this gate; pale wood already doesn't.
  `stripped_form(id)` from the descriptor (§4.1 step 5) is the fix;
  moving strip into zc-sim use-on-block remains composition debt.
- **Signs do not exist in any form**: no sign/wall-sign/hanging-sign
  block, item, chain item, campfire, or smoker anywhere in
  `crates/` (grep: zero hits outside command-block "chain"). The
  hanging-sign recipe therefore has neither result nor chain
  ingredient today; sign blocks are also block-entity text +
  rotation 0–15 / facing / waterlogged / attached states
  (dump: spruce_sign 32 states, wall 8, hanging 64, wall hanging
  8) — a sign-system wave, not a row.
- **Recipe model**: count-based ingredients + summed `any_of`,
  `needs_table`, `craft_first` priority. Stripped-specific
  consequences: (a) 4→3 stripped wood is species+variant-exact
  single-key — model enforces it, shape approximated (2×2 class,
  `needs_table: false`); (b) hanging sign 6+2 is expressible as
  counts but needs table (3×3) — `needs_table: true` — and its
  result/ingredient items don't exist; (c) planks-vs-wood priority
  collision from `spruce_log.md` §2 applies unchanged (stripped
  log held ×4: planks recipe fires first under recommended order).
- **Leaf anchor**: `zc-behavior/src/leaves.rs` anchor =
  `oak_log_family(state).is_some()` — a stripped spruce log beside
  oak leaves would not anchor them (live pale bug, repeats per
  species until descriptor `is_log`).
- Sapling-arm ordering checked safe: the `starts_with("zc:spruce")`
  drop chain sits inside the `key.contains("_sapling")` props arm
  (`builtin.rs:1240`), so `zc:stripped_spruce_log` can never be
  captured by it. The reverse trap is real though: a future
  `starts_with("zc:spruce")` log arm would swallow
  `zc:spruce_planks`/`zc:spruce_sapling` — descriptor key table
  avoids prefix matching entirely.
- Engines ready once the row exists: mining/loot (axe/self-drop),
  blast/piston/spawn/conduction/suffocation, save palette
  (key-based), lighting (opacity 15).

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Existence | 3 states + 1 item + 2 tiles | nothing (no spruce family) | **High** for block; S data in family wave |
| 2 | Map colour | 34 all axes | no row; oak clone → 13, axis-rule clone → 26 lying | Low, the field clones get wrong |
| 3 | Strip production | axe on spruce_log, axis kept, 1 durability | viewer gate oak-only; spruce unstrippable | Medium — falls out of descriptor |
| 4 | Recipes | →4 planks; 4→3 stripped wood; hanging sign ingredient | planks exist, no log input; wood recipe missing all species; no sign/chain items | Medium; sign part is sign-system wave |
| 5 | Leaf anchor `#logs` | stripped anchors any leaves | oak-only anchor | Medium — silent wrongness |
| 6 | Sound/flammability/fuel | Wood, 5/5, 300, charcoal | fields exist; no fire/furnace consumer | Low, shared |
| 7 | Natural source | taiga village beams ⚠ | no taiga/villages | Low for this variant; terrain programme |

## 4. Parity plan (delta on `spruce_log.md` §4)

1. Land with the spruce family wave as descriptor data: variant 1
   row — 3 states (keys `zc:stripped_spruce_log`,
   `…/axis_x`, `…/axis_z`), 1 `fuel_block(…, 300)` item, 2 tiles
   (stripped side/end; stripped wood reuses side). Props from
   descriptor: blast 2, map 34 all axes, Wood, 5/5, drop self.
   Allocation: part of family 12 states / 4 items / 4 tiles;
   registry 209 → 221 if allocated now (claiming no ids — ledger
   assigns). BLOCK-LIST line 82, interleaved; mark with family.
2. Strip: `stripped_form` generic helper replaces viewer oak gate
   (family §4.1 step 5) — spruce log strips, spruce wood strips to
   stripped wood, stripped is a no-op. No spruce-specific code.
3. Recipes in family wave: stripped joins `SPRUCE_LOGS` any-of →
   4 spruce planks; `4× stripped_spruce_log → 3
   stripped_spruce_wood` (add oak equivalent same change).
   Hanging-sign recipe deferred to sign wave with chain item +
   sign block-entities; record species-exactness now so the sign
   wave doesn't wire an any-of group.
4. Tests (stripped-specific, exact): map 34 on x/y/z; strip
   axis=z log → stripped axis=z, durability −1; axe on stripped →
   no strip, placement proceeds; axe on spruce_wood → stripped
   wood (not this block); each variant → 4 spruce planks (not
   oak); 4 stripped → 3 stripped wood; 2 stripped + 2 unstripped
   → no wood; hanging-sign negative (when signs land): 6
   unstripped spruce logs + 2 chain → no hanging sign; oak leaves
   beside stripped spruce log distance 1, no decay; meshing
   axis=x East/West = stripped end tile, other faces stripped
   side; both packs resolve both tiles, not `missing`.
5. `--` scope: inherits family criteria (`spruce_log.md` §4.3) —
   states+item+tiles+axis placement+strip+planks/wood recipes+
   map 34+anchor. Hanging sign, villages, fire/furnace are
   recorded shared deferrals, not silent gaps.

## 5. Architecture blockers

- **B1 (inherited, decision): descriptor vs clone** —
  `spruce_log.md` §4.1/§6 Q1. Stripped adds one argument: its map
  rule (inner on all axes) is exactly the case prefix-arm clones
  get wrong in two different directions (§1.2), and hanging-sign
  species-exactness needs variant identity, not key strings.
- **B2 (sign system)**: hanging sign needs sign block-entities
  (text), rotation/facing/waterlogged states, chain item, and
  placement-against-ceiling/wall rules. XL-adjacent shared system;
  this block is only an ingredient row in it. Do not fake with an
  inert sign item.
- **B3 (shared, pre-existing)**: strip in viewer not zc-sim;
  recipe shape/chooser priority; fire/furnace consumers for
  5/5 + fuel 300; lying-log bark UV rotation (stripped grain
  included). All recorded in family file.
- Non-blockers checked: id space, atlas (81/256), save palette,
  sapling-arm capture (§2), engines species-agnostic.

## 6. Open questions for owner

1. Inherited: descriptor now (recommended) vs clone; allocate all
   12 family states together marking this entry with spruce_log
   (recommended) vs strict BLOCK-LIST order (log unstrippable for
   several waves)?
2. `--` for stripped spruce log before hanging signs exist
   (recommended: yes, sign is a separate system wave; ingredient
   identity recorded), or hold until sign wave?
3. Taiga village stripped-beam palette [verify] — settle during
   village scoping, or pull Mojang structure data earlier with
   other worldgen verification?

## Uncertainty flags

- Map 34 all axes: Wiki-sourced (Stripped Log list + spruce inner
  34), dump has no map colours. Cross-checked in family file; no
  conflict. Mojang data-generator pull would settle definitively.
- Planks from stripped variant: Wiki; dump lists spruce_log only
  (known limitation). Hanging-sign and stripped-wood recipes are
  dump-verified including counts (6+2→6, 4→3).
- Sound Wood / bass / 5/5 / fuel 300 / charcoal: Wiki-generic log
  rules. Spruce having no species sound type is Wiki-consistent
  (cherry/bamboo exceptions are documented as such).
- Village natural source and exact stripped usage: [verify] at
  structure scoping.

## Size estimate

**XS as data** inside the spruce family wave (3 states + 1 item +
2 tiles + 2 recipe rows, zero behaviour code under descriptor);
the cost is the family descriptor migration (M shared, family
file). Sign system separate.
