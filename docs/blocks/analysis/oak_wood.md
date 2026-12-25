# oak_wood — deep analysis

Block-by-block parity programme. Family spec lives in `oak_log.md`;
this file confirms only what is wood-specific: bark-on-all-faces
rendering, map colour, and the 4-logs→3-wood recipe. Sources:
minecraft-data Java 26.1 local dump (blocks/items/recipes, verified
by direct read), Minecraft Wiki `Wood` infobox + `Map item format`
colour table (checked 2026-12-25), our code at HEAD `894c1c3`
(registry 269 states, tiles 101/256).

Headline: the row exists and is nearly exact — states 130/131/132,
bark tile on all six faces, strip/placement/anchor/planks/fuel all
generic since the descriptor landed. Two real gaps, one of them a
correction to the brief: **(1) map colour is constant 13 WOOD on
all axes, not lying 34 / y 13** — our props arm and
`log_map_color` both implement the wrong axis rule, and the same
bug is replicated in every species' wood form; **(2) the
4×oak_log → 3 oak_wood recipe is missing** (all species), which
makes oak_wood survival-unobtainable today despite the full row,
and adding it naively collides with one-key `craft_first` planks
priority.

## 1. Minecraft spec (wood-specific, confirmed)

### 1.1 Row

`minecraft:oak_wood`, block id 71, states 201–203,
`axis ∈ {x,y,z}` default y, item id 171 (dump-verified).
Hardness **2.0**, blast **2.0**, `mineable/axe`, no correct-tool
requirement (drops itself by hand, any axis), filterLight 15,
emission 0, opaque full cube, stack 64. Break ticks as oak_log
(hand 60, wooden axe 30, diamond axe 8). Silk/Fortune no effect.
Tags `oak_logs`, `logs`, `logs_that_burn`, `mineable/axe`
(Wiki data-values table). Sound wood, note-block bass,
flammability ignite 5 / burn 5, JE no-direct-lava-ignition, fuel
300 ticks, smelts to charcoal — all identical to oak_log
(`oak_log.md` §1.5–1.7, Wiki-generic).

The defining trait: **bark texture on all six faces**, including
the axis-perpendicular caps where oak_log shows end grain. Axis
still exists and still matters — it rotates bark grain direction
and is preserved by stripping — but it never changes which
texture a face gets. Placement axis from clicked face
(top/bottom→y, north/south→z, east/west→x), one item, breaking
any axis drops the same item.

### 1.2 Map colour — constant 13, the correction

**Oak wood is 13 WOOD on all three axes.** It does not inherit
the log's axis function. Evidence, two independent Wiki reads:

- `Wood` infobox lists **one** map colour per species (oak 13,
  spruce 34, birch 2, jungle 10, acacia 21, dark oak 26,
  mangrove 28, cherry 43, pale oak 11, crimson 54, warped 57) —
  where `Log` infobox lists pairs (oak 13/34, spruce 34/26, …).
- `Map item format` colour table, row 13 WOOD, lists
  "Oak (Planks, **Log (vertical)**, Stripped Log, **Wood**,
  Stripped Wood, …)" — the log entry is axis-qualified, the wood
  entry is not.

So "lying 34 / y 13" (the brief's hypothesis, our code, and
`pale_oak_wood.md` §1.3's "wood inherits the log's function") is
wrong, and `oak_log.md` §1.7's "oak wood → 34 PODZOL all axes"
is also wrong in the opposite direction. `birch_log.md` §1.2 had
the right shape — "wood blocks take a constant map colour" — but
misattributed oak's constant as bark 34.

The constant is **not derivable** from the species' inner/bark
pair, which is why this needs a data field, not a formula:

| Species | Log inner/bark | Wood constant | Relation |
|---|---|---|---|
| oak | 13 / 34 | **13** | = inner |
| spruce | 34 / 26 | **34** | = inner |
| birch | 2 / 14 | **2** | = inner |
| jungle | 10 / 34 | **10** | = inner |
| acacia | 15 / 11 | **21 COLOR_GRAY** | neither |
| dark oak | 26 / 26 | **26** | both |
| mangrove | 28 / 34 | **28** | = inner |
| cherry | 36 / 43 | **43** | = bark |
| pale oak | 14 / 11 | **11** | = bark |
| crimson hyphae | 53 / 53 | **54** | neither (stem pair differs) |
| warped hyphae | 56 / 56 | **57** | neither |

(Wood column: Wiki `Wood` infobox. Acacia 21 and cherry/pale
=bark are the proof that neither "inner" nor "bark" generalizes;
historical per-block registration values.) Stripped wood is the
inner colour constant (oak 13 either way; stripped forms
generally show inner — `stripped_spruce_log.md` §1.2 pattern).

Correct per-form rule for the descriptor:

- form 0 log: axis=y → inner, axis=x/z → bark
- form 1 stripped log: inner, all axes
- form 2 wood: **map_wood constant, all axes** (new field)
- form 3 stripped wood: inner, all axes

### 1.3 Recipes — where wood is load-bearing

Dump-verified (`recipes.json` 26.1, item ids resolved):

| Recipe | Shape | Result |
|---|---|---|
| 4 oak_log → oak_wood | shaped 2×2 `[[134,134],[134,134]]` | **3** oak_wood (171) |
| 4 stripped_oak_log → stripped_oak_wood | shaped 2×2 | 3 stripped_oak_wood |
| 1 oak_wood → oak_planks | shapeless ⚠ | 4 oak_planks |

- Ingredient is **exact**: four `oak_log` items only. Stripped
  logs, oak_wood itself, or another species' logs do not count;
  2 log + 2 stripped must refuse (that mix is neither recipe).
  This is the opposite shape from the planks recipe, where all
  four family forms feed one `any_of` group.
- 2×2 means inventory-grid craftable — no crafting table needed,
  and a 3×3 grid accepts it in any corner. It is shaped, not a
  shapeless count of 4: a 1×4 line must refuse in Minecraft.
- ⚠ Planks-from-wood is Wiki-sourced; dump lists only
  `oak_log → 4 planks` (known tag-flattening limitation, same
  flag as every stripped/wood analysis).
- Axe-strip: oak_wood → stripped_oak_wood, same axis, 1
  durability, irreversible, use beats placement. Stripping is a
  consumer of wood, not a source.
- `#logs` consumers (campfire 3, smoker 4, leaf-decay anchor)
  accept oak_wood like any family form.
- Generation: oak trees generate oak_log, never oak_wood; wood
  is crafted (then optionally stripped). Structure palettes
  using oak_wood specifically: [verify] at structure scoping —
  Wiki `Wood` generation notes name acacia (savanna villages)
  and spruce (taiga villages), not oak. Not a row blocker.

## 2. ZaCraftntion today

- **Row exists, exact**: `OAK_WOOD` 130 (y), 131 (x), 132 (z),
  legacy underscore keys `zc:oak_wood`, `zc:oak_wood_axis_x/z`
  (`builtin.rs:66-70`, defs `opaque_cube(…, 2.0, Axe)`).
  Descriptor row oak form 2 = `[131, 130, 132]`. Item
  `fuel_block("zc:oak_wood", OAK_WOOD, 300)`; in oak `LOGS`
  any-of group → 4 oak planks. Creative inventory hides axis
  variants 131/132 (`zc-ui` exclusion list). No new ids/tiles
  needed for this block.
- **Bark all faces ✓ (tile choice)**: meshing generic log arm
  (`zc-meshing/src/tiles.rs`, `tile_for_face`) — `wood = form
  >= 2` forces `end_face = false`, so every direction/axis
  resolves to `LOG_TILES[oak][1]` = bark tile. Stripped wood
  likewise all stripped-side. **UV rotation ✗**: quad UVs are
  fixed unit corners, so on axis-parallel faces of a lying wood
  block the bark grain runs the wrong way (shared pillar debt,
  `oak_log.md` B4; tile is right, orientation is not).
- **Map colour ✗ — live bug, all species**: oak props arm
  (`builtin.rs` oak-family arm) gives axis_x/z unstripped → 34,
  else 13, i.e. lying oak_wood = 34 (MC: 13), standing = 13
  (correct by coincidence). `log_map_color` encodes the same
  wrong rule (`form % 2 == 1 || axis == 1 → inner, else bark`)
  and the descriptor has no `map_wood` field to express the
  constant. Per-species props arms replicate it, so current
  wood-form errors are: oak lying 34→13, spruce lying 26→34,
  birch lying 14→2, jungle lying 34→10, acacia y 15 / lying
  11→21/21, cherry y 36→43, pale y 14→11. Log and stripped
  forms are correct under the current rule; only form 2 is
  wrong. Test expectations in `spruce_log.md` §4.4 and
  `acacia_log.md` §4.4 ("wood y=inner, wood x/z=bark") encode
  the bug and must not be implemented as written.
- **Recipe ✗ — survival-unobtainable**: no `*_wood` result
  recipe exists for any species (`grep 'result: "zc:.*_wood"'`
  in `zc-items` = zero). Oak_wood is creative/`/give`-only;
  survival players can never craft it, hence never strip it
  either. The recipe model can express the count side exactly
  (`ingredients: &[("zc:oak_log", 4)]`, result_count 3,
  `needs_table: false` — single-key ingredient already refuses
  stripped/mixed), but not the 2×2 shape (1×4 line would craft;
  shape needs grid UI / shaped-recipe engine).
- **Priority collision** (why it wasn't just added): `RECIPES`
  order is `craft_first` priority; oak_planks (any_of LOGS ×1)
  is first. Wood recipe after planks → holding ≥4 logs, one-key
  craft always eats 1 log into planks, wood unreachable. Wood
  before planks → holding ≥4 logs, craft always makes wood,
  planks unreachable until logs drop below 4. Both recipes are
  `needs_table: false`, so the table pass in `craft_first`
  doesn't separate them (table in reach changes nothing).
  Faking `needs_table: true` for wood would make it reachable
  at a table but is wrong twice: MC crafts it in the 2×2
  inventory grid, and at a table it would then pre-empt planks.
  Prior analyses recommend planks-first + documented debt until
  a recipe chooser/grid exists — but that ships an unreachable
  recipe, so this is an owner decision (§6), not a default.
- **Generic machinery ✓**: placement axis from clicked face
  (`zc-sim` `log_family` rewrite, form preserved), viewer axe
  strip via `stripped_form` (form 2→3, same axis, 1 durability;
  strip still lives in the viewer example, not zc-sim —
  composition debt), leaf anchor via `is_log`, drop remap in
  props arm (lying underscore keys drop `zc:oak_wood`, not a
  nonexistent axis item), blast 2 / sound Wood / ignite-burn
  5/5 fields set. No fire/furnace consumer for 5/5, fuel 300,
  or charcoal; no campfire/smoker. Engines (mining, piston
  NORMAL, spawn surface, conduction, suffocation) treat it as
  the opaque cube it is.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Map colour | 13 constant, all axes | y 13 ✓, lying 34 ✗ (props + `log_map_color`) | Medium — silent wrongness, all 7 landed species' wood forms |
| 2 | Crafting source | 4 oak_log 2×2 → 3 oak_wood | no recipe; survival-unobtainable | **High** for this block |
| 3 | Recipe shape/priority | shaped 2×2, player chooses vs planks | count-only model; `craft_first` one-key collision | Medium — chooser/grid system |
| 4 | Bark all faces | bark texture ×6, grain along axis | bark tile ×6 ✓, UV grain rotation ✗ lying | Low–Medium, shared pillar debt |
| 5 | Strip / placement / anchor / planks / fuel | §1.1–1.3 | all generic ✓ (strip viewer-side) | Low, shared composition debt |
| 6 | Fire 5/5, charcoal, campfire/smoker | consumers exist | data fields only | Low, shared systems |
| 7 | Structure generation | [verify] palette | none | Low, terrain programme |

## 4. Parity plan

No allocation: 0 states / 0 items / 0 tiles. Two changes, both
species-generic (oak is the test case, not a special case):

1. **Descriptor `map_wood` field** (`zc-registry`): add
   `map_wood: u8` to `WoodSpecies` with §1.2 constants (oak 13,
   pale 11, spruce 34, birch 2, jungle 10, acacia 21, cherry
   43; dark 26 / mangrove 28 when they land). Rewrite
   `log_map_color` as the per-form match in §1.2. Then drive
   props from the descriptor — or, minimally, fix each
   per-species props arm so wood keys (`*_wood` unstripped)
   take the constant while log keys keep the axis rule and
   stripped keys keep inner. Descriptor-driven props is the
   durable fix (arms have now encoded this bug seven times);
   arm patching is acceptable only with the §4 tests pinning
   every species. Correct the wood rows in `spruce_log.md` /
   `acacia_log.md` test expectations and `oak_log.md` §1.7 /
   `pale_oak_wood.md` §1.3 when touching them — do not
   implement those numbers.
2. **Wood recipes, all landed species at once**: per species
   `4× zc:<sp>_log → 3 zc:<sp>_wood` and
   `4× zc:stripped_<sp>_log → 3 zc:stripped_<sp>_wood`,
   single-key ingredients, `needs_table: false`. Pale wood
   recipe waits for pale log (ingredient item doesn't exist);
   do not wire pale_wood into any group as a substitute.
   Placement in `RECIPES` order per owner decision (§6 Q1):
   planks-first (wood data-correct but one-key-unreachable,
   debt documented) vs wood-first (planks blocked at ≥4 logs)
   vs hold recipes until chooser/grid. Shape fidelity (reject
   1×4) recorded as grid-engine debt either way; do not fake
   `needs_table: true`.
3. **Tests (exact)**: map colour 13 on oak_wood x/y/z via both
   registry props and `log_map_color`; sibling pins spruce
   wood 34/34/34, birch 2/2/2, acacia 21/21/21, cherry
   43/43/43, pale 11/11/11 (the anti-formula set); log forms
   unchanged (oak log y 13 / lying 34, stripped all 13);
   `tile_for_face` bark on all 6 dirs × 3 axes for oak_wood,
   stripped-side ×6 for stripped_oak_wood; recipe 4 oak_log →
   3 oak_wood consuming exactly 4; negatives 3 logs, 2 log +
   2 stripped, 4 spruce_log (→ spruce_wood, never oak), 4
   stripped → stripped wood not oak_wood; priority behaviour
   pinned to whichever §6 Q1 decision (e.g. planks-first: 4
   logs + craft = 4 planks, documented); strip axis=z wood →
   stripped wood axis=z; lying wood drop = `zc:oak_wood` item.
4. **`--` scope**: map constant fixed + recipe present and
   reachable under the chosen priority rule (or owner accepts
   planks-first unreachability as recorded debt). UV rotation,
   fire/furnace/campfire, structure palette are shared
   deferrals, not silent gaps.

## 5. Architecture blockers

- **B1 (descriptor schema)**: `WoodSpecies` map pair
  (inner/bark) cannot express form-2 constants — acacia 21 is
  neither value, so no formula over the existing fields works.
  One `map_wood: u8` field + per-form match; XS, but it must
  land before dark_oak/mangrove rows copy the pair-only shape
  again. Bamboo/crimson/warped later reuse the field (54/57
  hyphae constants already diverge from stem pairs).
- **B2 (recipe choice)**: count-based recipes + one-key
  `craft_first` cannot represent player choice between two
  recipes consuming the same item at different counts (1→planks
  vs 4→wood). Real fix is crafting grid UI / recipe chooser;
  until then any ordering makes one recipe unreachable at ≥4
  logs. This block is the first place the collision is
  survival-blocking (wood has no other source).
- **B3 (shared, pre-existing)**: lying-pillar UV rotation;
  strip in viewer not zc-sim; fire/furnace consumers. None
  oak_wood-specific.
- Non-blockers checked: id/tile space (nothing to allocate),
  save palette (underscore legacy keys already saved),
  lighting/physics (opaque cube all axes), sapling-arm capture
  (`zc:oak_wood` contains no `_sapling`, safe).

## 6. Open questions for owner

1. Recipe priority: planks-first with wood one-key-unreachable
   (prior analyses' recommendation), wood-first, or hold wood
   recipes until grid/chooser? Recommend: land recipes
   planks-first **only if** chooser is near; otherwise wood-first
   is the only ordering where both remain reachable (planks at
   1–3 logs, wood at ≥4) — owner call, it changes survival UX.
2. Descriptor-driven props now (kills seven hand arms incl. this
   bug class) vs patch arms + pin tests? Recommend descriptor,
   same change as `map_wood`.
3. `--` for oak_wood before UV rotation / fire / furnace
   (recommended: yes, shared deferrals), or hold?

## Uncertainty flags

- Map constant 13: Wiki `Wood` infobox + colour-table
  unqualified listing, two reads agreeing; dump carries no map
  colours. Mojang data-generator pull would settle definitively,
  and would also confirm the full §1.2 constant table (esp.
  acacia 21, cherry 43, pale 11) in one pass.
- Planks-from-wood: Wiki; dump lists oak_log only (known
  flattening). 4→3 wood and stripped-wood recipes are
  dump-verified including shape and counts.
- Sound Wood / bass / 5/5 / fuel 300 / charcoal: Wiki-generic
  log-family rules, consistent across family analyses.
- Oak_wood in structure palettes: [verify] at structure
  scoping; tree generation never produces it (certain).

## Size estimate

**XS–S**: `map_wood` field + `log_map_color` rewrite + props
fix (S if descriptor-driven, XS if arm patches) + 14 recipe rows
(7 species × wood/stripped-wood, pale excluded) + tests. The
cost is the §6 Q1 priority decision, not the code.
