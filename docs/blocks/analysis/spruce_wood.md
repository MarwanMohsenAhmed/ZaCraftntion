# spruce_wood — deep analysis

Block-by-block parity programme. This is the wood (bark-all-faces)
form of the spruce log family; the family spec, descriptor design,
and owner questions live in `spruce_log.md`, the stripped-log delta
in `stripped_spruce_log.md`, and neither is re-derived here. This
file verifies only what is wood-specific — map colour, the 4→3
recipe, appearance/strip behaviour — against the landed wave-11
implementation. Sources: minecraft-data Java 26.1 local dump
(blocks/items/recipes, verified by direct read for this file),
Minecraft Wiki via `spruce_log.md` §1, our code at HEAD `894c1c3`
(registry 269 states, tiles 101/256). Headline: **the row is
already correct and complete** — states 215–217 exist as descriptor
form 2, map colours 34/26 are right in both the descriptor and the
props arm, bark renders on all six faces, axe-strip reaches
stripped spruce wood, and 1 wood → 4 spruce planks already crafts.
The one real gap is the recipe that *creates* it: **4 spruce logs
2×2 → 3 spruce wood does not exist** — for spruce or any species —
so in survival the block is obtainable only from creative inventory
(and even its ingredient, spruce_log, has no survival source yet).
That recipe is a one-row data addition whose only difficulty is the
known one-key-craft priority collision with log→planks.

## 1. Minecraft spec (wood-specific, confirmed)

### 1.1 Row

`minecraft:spruce_wood`, block id 72, states 204–206,
`axis ∈ {x,y,z}` default y (dump-verified by direct read:
hardness **2.0**, resistance/blast **2.0**, `mineable/axe`,
filterLight 15, emission 0, opaque, stack 64, drop item 172 =
spruce_wood). No correct-tool requirement: drops itself by hand
(hand 60 ticks, wooden axe 30, diamond axe 8, as spruce_log).
Silk/Fortune no effect. The defining trait vs spruce_log:
**bark texture on all six faces** — no end-grain caps on the
axis-perpendicular faces. Axis is still real state: it drives
placement orientation, map colour (§1.2), and which stripped state
axe-stripping produces, even though all faces look identical
(modulo bark-grain UV rotation, §3 gap 6). Placement axis from
clicked face (top/bottom→y, north/south→z, east/west→x); breaking
any axis drops the one spruce_wood item. Tags: `spruce_logs`,
`logs`, `logs_that_burn`, `mineable/axe` (Wiki tag table via
`spruce_log.md` §1.3). Sound generic wood (spruce has no species
sound type), note-block bass, friction 0.6, push NORMAL, opaque
redstone conductor, suffocates, mob-spawn surface. Flammability
ignite 5 / burn 5, fuel 300 ticks, smelts to charcoal, JE
no-direct-lava-ignition quirk. ⚠ Wiki-generic log rules; the dump
carries none of these fields.

### 1.2 Map colour — verified 34 / 26, axis function kept

Wood inherits the log's axis function despite bark on every face
(`spruce_log.md` §1.2): **axis=y → 34 PODZOL** (inner/top colour),
**axis=x/z → 26 COLOR_BROWN** (bark colour). It is *not* 26 on all
axes (that would be the "all faces are bark, so all faces map as
bark" guess) and *not* 34 on all axes (that is the stripped rule).
Stripped spruce wood, by contrast, is 34 on all axes (stripped
forms show inner colour everywhere). Clone traps: oak wood arm
gives 13/34 (both wrong, 34 coincidentally spruce's top); copying
the stripped rule gives 34 lying (wrong); copying planks gives
34/34 (wrong lying). ⚠ Wiki-sourced — dump has no map colours;
cross-checked in the family file three ways, no conflict.

### 1.3 Recipes — the 4→3, dump-verified

| Recipe | Shape | Result |
|---|---|---|
| 4 spruce_log → spruce_wood | 2×2 `[[135,135],[135,135]]` | **3** spruce_wood |
| 4 stripped_spruce_log → stripped_spruce_wood | 2×2 `[[149,149],[149,149]]` | **3** stripped_spruce_wood |
| 1 spruce_wood → spruce_planks | shapeless ⚠ | 4 spruce_planks |

- Both 4→3 recipes verified by direct read of 26.1
  `recipes.json` for this file (item ids resolved: spruce_log
  135, spruce_wood 172, stripped log 149, stripped wood 160).
  Ingredient is **exact form + exact species**: 2 spruce logs +
  2 stripped spruce logs craft nothing; 2 spruce + 2 oak craft
  nothing; spruce_wood itself is not an ingredient (no
  wood→wood, no uncrafting back to logs — the conversion is
  one-way and lossy, 4 logs become 3 wood become 12 planks vs
  16 planks direct, so wood is a building block, not a storage
  compression).
- 2×2 means inventory-grid legal: no crafting table required.
- ⚠ Planks row: dump lists only spruce_log → 4 planks; wood/
  stripped variants feeding the same recipe are Wiki-sourced
  (known dump tag-flattening limitation, `spruce_log.md` §1.3).
- Other consumers: campfire (3× `#logs`) and smoker (4× `#logs`)
  accept spruce_wood as a generic log; no species-exact consumer
  names spruce_wood (hanging sign takes stripped *log*, not
  wood — `stripped_spruce_log.md` §1.4). Charcoal smelting is
  the furnace consumer.
- Axe-strip: axe-use on placed spruce_wood (any axis) →
  stripped_spruce_wood, **same axis**, 1 durability, irreversible,
  no drop; use beats placement, sneaking does not prevent it.
  This is the second production path for stripped wood besides
  the 4-stripped-log recipe.
- Natural generation: **none**. Wood/stripped-wood never generate
  in trees or (⚠ [verify] at structure scoping) structures;
  crafted, stripped-into, or creative only. Sapling growth
  outputs spruce_log, never wood.

## 2. ZaCraftntion today (HEAD `894c1c3`, post wave 11/12)

The descriptor recommended in `spruce_log.md` §4.1 **landed**
(wave 11), and spruce_wood rode it as pure data. Verified in tree:

- **States**: form 2 of the spruce descriptor row
  (`builtin.rs` `WOOD_SPECIES`, spruce states
  `[[210,209,211],[213,212,214],[216,215,217],[219,218,220]]`,
  axis order x/y/z), i.e. **215 = axis=y, 216 = axis=x,
  217 = axis=z**; keys `zc:spruce_wood`, `zc:spruce_wood/axis_x`,
  `zc:spruce_wood/axis_z`, all `opaque_cube(…, 2.0, ToolTag::Axe)`.
  `SPRUCE_WOOD` const = 215.
- **Map colour correct twice over**: descriptor row
  `map_inner: 34, map_bark: 26` with `log_map_color` (form 2:
  axis=y → inner 34, lying → bark 26; form 3 stripped → 34 all
  axes), and the props arm (`builtin.rs:1409`, spruce prefix arm:
  blast 2.0, map `stripped || !axis_ → 34 else 26`, Wood sound,
  ignite/burn 5/5) computes the same values into `BlockProps`.
  The two encodings agree today; they are duplicated logic (see
  gap 5), not a live bug.
- **Drop correct on all axes**: default drop = base key before
  `/` (`builtin.rs:1351`, the wave-12 axis-variant fix), so lying
  wood drops `zc:spruce_wood`, not a nonexistent
  `zc:spruce_wood/axis_x` item. Item exists:
  `fuel_block("zc:spruce_wood", SPRUCE_WOOD, 300)`, stack 64.
- **Appearance correct**: meshing `LOG_TILES` spruce row
  `[end 81, side 82, stripped_end 83, stripped_side 84]`;
  `tile_for_face` generic arm sets `wood = form >= 2`, which
  suppresses end faces, so spruce_wood renders bark tile 82 on
  all six faces and stripped wood renders stripped-side 84 on
  all six. Faithful `spruce_log.png` bundled in both packs
  (verified `faithful-32x` + `faithful-64x` tiles + pack.toml);
  no dedicated wood texture exists in Minecraft either — wood
  reuses the log bark texture, so nothing is missing.
- **Placement/strip/anchor generic**: sim clicked-face axis via
  `log_family`/`log_family_state` (form preserved, so placing
  spruce_wood against a side face yields axis=x/z wood); viewer
  axe-strip via `stripped_form` (form 2 → form 3 same axis,
  1 durability); leaves anchor via `is_log` (spruce_wood anchors
  any species' leaves, `#logs`-correct). Creative inventory
  hides axis variants 216/217 (UI exclusion list), showing the
  axis=y item once.
- **Consuming recipe present**: `SPRUCE_LOGS` any-of group
  (log/stripped/wood/stripped-wood) → 4 spruce_planks,
  species-exact, never oak. This is the ⚠ Wiki-sourced variant
  row, implemented as designed.
- **Creating recipe absent**: `RECIPES` in `zc-items` contains
  no `spruce_wood` result — and no wood result for **any**
  species (oak/birch/jungle/acacia/cherry identical gap; grep of
  all `result:` rows confirms planks/crafting-table/stone/stick/
  torch/slab/tools/bamboo-mosaic only). The recipe model can
  express it exactly: `ingredients: &[("zc:spruce_log", 4)]`
  enforces exact species+form (mixed/stripped inputs refuse by
  construction), `result_count: 3`, `needs_table: false` (2×2).
  Shape fidelity (reject a 1×4 arrangement) is approximated away
  by the count-based model, as accepted in `spruce_log.md` §2.
- **Priority collision is live and concrete**: `craft_first`
  scans table recipes first, then 2×2 recipes in `RECIPES`
  order; spruce planks (any-of ×1) sits near the top. A 4→3 wood
  row placed after planks is **unreachable via one-key craft**
  whenever ≥1 spruce log is held (planks always fires first,
  consuming 1 log per press). Placed before planks, holding
  exactly 4 logs and pressing craft-for-planks yields 3 wood —
  and marking wood `needs_table: true` as a hack would both
  require a table Minecraft doesn't and, via the table-first
  pass, make wood win at tables anyway. Minecraft disambiguates
  by grid arrangement; we have no grid/chooser yet.
- **Survival source doubly blocked**: even with the recipe,
  spruce_log has no survival source (no taiga worldgen, sapling
  stalls at stage 1, no spruce_leaves — `spruce_log.md` B3/B4).
  Today spruce_wood is creative-inventory / `/give` only, plus
  strip-into-stripped-wood once placed.
- **No test names spruce_wood**: grep of `crates/*/tests/`
  finds no spruce log-family assertions at all (map pair, bark-
  all-faces, strip form 2→3, drop-by-axis are covered only
  implicitly by generic descriptor behaviour, if at all). The
  §4.4 test list in `spruce_log.md` was not landed with wave 11.
- Shared consumers absent as everywhere: fire engine (5/5 data
  inert), furnace (fuel 300 + charcoal inert), campfire/smoker
  (`#logs` ingredient), note-block instrument field (no such
  schema field; friction 0.6 default already correct).

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | 4 logs 2×2 → 3 wood recipe | dump-verified, inventory-legal | absent, all species | **Medium** — the block's only survival production path; one data row |
| 2 | Recipe priority vs planks | grid arrangement disambiguates | one-key `craft_first`: planks-first ⇒ wood unreachable; wood-first ⇒ planks surprise | Medium — owner call, blocks *reachability*, not the data row |
| 3 | Survival ingredient source | taiga trees / sapling growth | no taiga, sapling stalls, no spruce_leaves | High for loop, separate waves (family B3/B4) |
| 4 | Tests | — | no spruce-family assertions in tree | Low–Medium — map 34/26 + bark-all-faces are exactly what clones break silently |
| 5 | Map logic duplicated | one data source | descriptor `log_map_color` + hand props prefix arm agree today | Low — drift risk per new species; descriptor-driven props still open (`stripped_pale_oak_log.md` Q2) |
| 6 | Bark-grain UV rotation, lying axis | grain runs along axis | absent, all pillars | Low–Medium, shared; wood exposes it on end faces too (bark caps) |
| 7 | Fire/fuel/charcoal/campfire/smoker | 5/5, 300, charcoal, `#logs` ingredient | data present, no engines/blocks | Low, shared deferrals |
| 8 | Row itself (states/item/tiles/map/strip/anchor/planks-out) | §1 | **landed correct, wave 11** | None — verified this file |

## 4. Parity plan (delta only)

1. **Add the 4→3 recipes for every landed species in one
   change** (spruce, oak, birch, jungle, acacia, cherry; pale/
   dark/mangrove when their families complete): per species
   `4× <species>_log → 3 <species>_wood` and
   `4× stripped_<species>_log → 3 stripped_<species>_wood`,
   exact-key ingredients, `needs_table: false`. Spruce-only
   would recreate the asymmetry `spruce_log.md` §4.2 warned
   about. No new ids, no engine change. Size **XS data**.
2. **Decide placement in `RECIPES` order with the owner**
   (gap 2): recommend planks-first (common path preserved,
   wood rows present + unit-tested, one-key reachability
   documented as blocked on recipe chooser/grid UI) — the
   standing recommendation since `spruce_log.md` §6 Q2, still
   unanswered. Do **not** use the `needs_table: true` hack.
3. **Land the missing assertions** (subset of `spruce_log.md`
   §4.4, wood-specific): map colours 215→34, 216→26, 217→26,
   stripped wood 218/219/220→34; `tile_for_face` bark tile on
   all 6 faces for 215/216/217, stripped-side on all 6 for
   218–220; drop of 216/217 = `zc:spruce_wood`; strip 217 →
   220 (axis=z kept), durability −1; recipes: 4 spruce logs →
   3 spruce_wood (direct recipe match), 3 logs → none,
   2 spruce + 2 stripped → none, 2 spruce + 2 oak → none,
   4 stripped → 3 stripped wood, 1 spruce_wood → 4
   spruce_planks (not oak); placement side-face → axis=x/z
   wood; oak leaves beside spruce_wood distance 1.
4. Descriptor-driven props (gap 5) and UV rotation (gap 6):
   shared cleanups, not this block's wave; record, don't block.
5. `--` scope: row + map + appearance + strip + anchor +
   planks-out already landed; with the 4→3 recipe (even if
   one-key-unreachable pending chooser) this block is at
   family-criteria parity. Survival ingredient source, fire,
   furnace, campfire/smoker are recorded shared deferrals.
   BLOCK-LIST line 93; mark with the family per owner Q in
   `spruce_log.md` §6 Q4 (family allocated together in wave
   11, so marking follows the same grouping).

## 5. Architecture blockers

- **B1 (shared, decision): recipe chooser / grid UI.** The only
  thing between the 4→3 data row and player reachability.
  Count-based model already enforces exact species+form and
  2×2 class; shape arrangement is the accepted approximation.
  Do not block the recipe rows on it.
- **B2 (survival loop, inherited):** spruce_leaves + growth
  placer + taiga (`spruce_log.md` B3/B4). Spruce_wood inherits
  the missing ingredient source; nothing wood-specific to build.
- **B3 (shared, pre-existing):** fire engine, furnace/charcoal,
  campfire/smoker blocks, strip living in viewer not zc-sim,
  lying-bark UV rotation, props prefix arms vs descriptor.
  Data (odds/fuel/map) already landed with the row.
- Non-blockers checked: id space (269/65536), atlas (101/256),
  save palette (slash keys), lighting/physics (opaque cube),
  item stack/fuel fields, creative-inventory exclusion.

## 6. Open questions for owner

1. Recipe priority (inherited, still open): planks-first with
   wood one-key-unreachable until chooser/grid (recommended),
   or wood-first? Applies to all species at once — decide once.
2. Add 4→3 for all six landed species in one change
   (recommended), or spruce only with this block's marking?
3. `--` for spruce_wood once the recipe row lands, with
   survival source + fire/furnace as recorded deferrals
   (recommended), or hold until the sapling loop closes?
4. Descriptor-driven props now (deletes per-species prefix
   arms incl. spruce's, gap 5) or keep arms + anti-clone tests?

## Uncertainty flags

- Map 34 (axis=y) / 26 (axis=x/z): Wiki-sourced, dump carries
  no map colours; family file cross-checked three ways. The
  wood-specific step — wood keeps the log axis function despite
  bark caps — is stated in `spruce_log.md` §1.2; a Mojang
  data-generator pull would settle it definitively. Our
  implementation already encodes 34/26, so if verification ever
  flipped it, the fix is descriptor data + props arm, two lines.
- Planks from wood variant: Wiki; dump lists spruce_log only
  (tag flattening). Already implemented via `SPRUCE_LOGS`.
- 4→3 both directions: **dump-verified by direct read** this
  file, including exact-form ingredients and result count 3.
- Sound Wood / bass / 5/5 / fuel 300 / charcoal / JE lava
  quirk: Wiki-generic log rules, low risk.
- Structure generation of spruce_wood: believed none;
  [verify] taiga-village palette at structure scoping (logs/
  stripped beams are the documented palette, wood is not).

## Size estimate

**XS**: two recipe rows per landed species (12 rows total) +
tests; zero new states/items/tiles/code paths. The row itself
already shipped in wave 11 — this block is a recipe and a test
file away from family-criteria parity.
