# stripped_acacia_wood — deep analysis

Block-by-block parity programme. This is the stripped,
grain-on-all-faces form of the acacia log family. The family spec
and survival-loop plan live in `acacia_log.md`, the stripped-log
delta in `stripped_acacia_log.md`, and the unstripped wood-form
map-colour correction in `acacia_wood.md`. This file verifies only
what is specific to `stripped_acacia_wood`: map colour, obtaining
routes, appearance, and the current implementation at HEAD
`e3f167a`.

Headline: **map colour 15 COLOR_ORANGE on all three axes is
verified for Java Edition, and the implemented block row is now
materially correct** — states, item, fuel, texture, placement,
stripping target, leaf anchoring, drop, planks recipe, and the
4 stripped logs → 3 stripped wood recipe row all exist. The
remaining problems are reachability and inherited systems:
one-key `craft_first` always chooses acacia planks before the
4→3 recipe, creative axe-stripping does nothing, and there is
still no survival acacia source because acacia leaves, sapling
growth, savanna generation, and the leaning/forking tree placer
do not exist yet.

## 1. Minecraft spec

### 1.1 Identity and row

`minecraft:stripped_acacia_wood` is a rotated pillar with
`axis ∈ {x, y, z}`, default `axis=y`. The orange stripped-acacia
grain texture appears on **all six faces**; unlike
`stripped_acacia_log`, the faces perpendicular to the axis do not
show ring/end-grain caps. Axis remains real state because it
controls placement orientation, grain direction, and the state
produced when stripping `acacia_wood`.

Structured-dump row, read directly from minecraft-data Java 26.1
for this analysis: block id **83**, states **237–239**, default
state **238**, item id **163**, hardness **2.0**, blast resistance
**2.0**, `mineable/axe`, filterLight **15**, emission **0**,
opaque full cube, stack **64**, drops item 163 (itself).

Family-standard properties from `acacia_log.md` §1:

- axe-fastest, but no correct-tool requirement; drops itself by
  hand on every axis, with no Fortune/Silk Touch change;
- sound group `wood`, note-block instrument bass, friction 0.6,
  push reaction NORMAL, opaque redstone conductor, suffocating,
  mob-spawn surface;
- tags include `acacia_logs`, `logs`, `logs_that_burn`, and
  `mineable/axe` [Wiki tag semantics; the structured dump carries
  no tags];
- flammability ignite **5** / burn **5**, furnace fuel **300
  ticks**, and smelting produces **1 charcoal**;
- Java logs do not catch fire directly from lava, unlike the
  Bedrock behaviour;
- leaf-decay anchor through `#logs`, regardless of species or
  axis.

Placement axis follows the clicked face: top/bottom → `y`,
north/south → `z`, east/west → `x`. One item represents all
three axes, and breaking any axis drops that same item. Mining
times follow the hardness-2.0 log family: hand 60 ticks, wooden
axe 30, stone axe 15, iron axe 10, diamond axe 8.

### 1.2 Map colour — verified 15 on all axes

**Java Edition `stripped_acacia_wood` axis=x, axis=y, and axis=z
are all map colour 15 COLOR_ORANGE.**

Two Wiki reads agree:

- The `Map item format` colour table lists acacia **stripped
  wood** under `15 COLOR_ORANGE` for Java Edition, without an
  axis qualifier. The same row qualifies only the unstripped log
  as “log (vertical)”.
- The acacia family table already established in
  `acacia_wood.md` gives inner/top **15**, bark **11 STONE**, and
  the exceptional unstripped-wood constant **21 COLOR_GRAY**.
  Stripping removes both the grey bark and that wood-form
  exception, returning to inner orange on every axis.

| State | Map colour |
|---|---:|
| `acacia_log axis=y` | 15 COLOR_ORANGE |
| `acacia_log axis=x/z` | 11 STONE |
| `stripped_acacia_log`, any axis | 15 COLOR_ORANGE |
| `acacia_wood`, any axis | 21 COLOR_GRAY |
| **`stripped_acacia_wood`, any axis** | **15 COLOR_ORANGE** |

The edition trap is explicit in the current Wiki table: Bedrock
stripped acacia wood is listed under **21 COLOR_GRAY** with
unstripped acacia wood, while Java stripped acacia wood is
**15**. ZaCraftntion targets Java semantics, so 21 would be a
Bedrock clone error here. Likewise, copying lying-log bark gives
11, and copying the unstripped wood constant gives 21; both are
wrong for this form.

Provenance remains Wiki-based because minecraft-data does not
carry map colours. A Mojang data-generator/registration pull
would be the definitive confirmation, but nothing in the current
Java evidence supports 11 or 21 for stripped acacia wood.

### 1.3 Obtaining

There are two survival production routes:

1. **Axe-strip placed `acacia_wood`** → `stripped_acacia_wood`,
   preserving axis, costing 1 axe durability, irreversible, with
   no item drop. Axe use on already-stripped wood is a no-op.
2. **Craft 4 `stripped_acacia_log` in a shaped 2×2 grid** →
   **3 `stripped_acacia_wood`**. This is dump-verified directly:
   `[[152, 152], [152, 152]]` → item 163 ×3. The ingredient is
   exact species and exact form: mixed log/stripped-log inputs,
   another species, or acacia wood itself do not satisfy it. The
   inventory grid is sufficient; no crafting table is required.
   Because the recipe is shaped, a 1×4 line must refuse in a real
   grid.

Acacia trees do not generate stripped acacia wood; tree growth
produces acacia logs. Savanna villages generate unstripped
`acacia_wood`, and any stripped-variant structure palette use is
a structure-scoping **[verify]**, not a row requirement.

### 1.4 Consuming recipes and tag consumers

- **1 stripped acacia wood → 4 acacia planks**, shapeless and
  species-exact. Any of the four acacia forms yields acacia
  planks, never oak planks. Structured recipe dumps flatten the
  `#acacia_logs` ingredient and list only `acacia_log` (item 138)
  → 4 planks (item 40); the any-form behaviour is Wiki/tag
  semantics.
- Generic `#logs` consumers accept it: campfire/soul campfire
  log slots and the smoker's four-log ingredient.
- Furnace fuel is 300 ticks; smelting yields charcoal.
- It is **not** a substitute for `stripped_acacia_log` in the
  species/form-exact acacia hanging-sign or acacia-shelf recipes.
  Those require stripped log, not stripped wood.

## 2. ZaCraftntion today

### 2.1 States, descriptor, and map colour

The acacia family occupies states **245–256**. Stripped wood is
descriptor form 3 with axis order `[255, 254, 256]`, i.e.

- **254** = `zc:stripped_acacia_wood`, axis=y;
- **255** = `zc:stripped_acacia_wood/axis_x`;
- **256** = `zc:stripped_acacia_wood/axis_z`.

All three are `opaque_cube(…, 2.0, ToolTag::Axe)`, and
`STRIPPED_ACACIA_WOOD = 254`.

The acacia descriptor row is:

```text
map_inner: 15
map_bark: 11
map_wood: 21
sound: Wood
in_logs_tag: true
planks_yield: 4
```

For form 3, `log_map_color` falls through to `map_inner`, and the
key-based props override does the same, yielding **15 for 254,
255, and 256**. The older acacia props prefix arm also returns 15
whenever the key contains `stripped`, so all three paths agree
for this block.

That agreement is correct here but should not be mistaken for a
healthy single source of truth. The stale prefix arm still
computes the old axis rule for unstripped `acacia_wood` (15/11)
underneath the descriptor override that produces the correct
constant 21. Deleting or reordering the override would silently
regress acacia wood, while stripped acacia wood would remain 15
and hide the break. Acacia is therefore the species where a
full 12-state map-table assertion matters most: it distinguishes
15 inner, 11 bark, 21 wood, and 15 stripped wood in one family.

Other final props are also correct: blast resistance 2.0, Wood
sound, ignite/burn 5/5, opaque full-cube collision/spawn/sight
defaults, and no correct-tool gate. The default drop key strips
the `/axis_*` suffix, so every axis drops
`zc:stripped_acacia_wood`. There is no schema field yet for the
Java no-direct-lava-ignition distinction, and no fire consumer
reads the flammability odds.

### 2.2 Item, loot, appearance, and generic machinery

The wave-16 item fix landed. `ITEMS` now contains
`fuel_block("zc:stripped_acacia_wood", STRIPPED_ACACIA_WOOD,
300)`: a stack-64 block item pointing at axis=y state 254 with
fuel 300. Therefore mining any axis resolves through
`resolve_loot` to one stripped-acacia-wood item instead of
dropping nothing. The guard test
`every_log_form_and_recipe_key_resolves_to_item` covers this
form's base key and every recipe result/ingredient/group key,
although it does not pin acacia-specific values or behaviour.

Appearance is correct at tile-selection level. The acacia
`LOG_TILES` row is `[93 end, 94 bark, 95 stripped end, 96 stripped
side]`; generic meshing treats form 3 as both stripped and wood,
suppresses end faces, and selects stripped-side tile **96 on all
six faces**. Faithful `stripped_acacia_log.png` is bundled in
both 32x and 64x packs. Minecraft likewise reuses stripped-log
side grain for stripped wood, so no dedicated tile is missing.
Lying-axis grain UV rotation remains absent, shared pillar debt.

Generic machinery also covers the block:

- sim placement rewrites axis from the clicked face while
  preserving species/form;
- `stripped_form` maps acacia wood 251/252/253 → stripped wood
  254/255/256 with axis preserved, and returns `None` for form 3;
- leaves anchor through `is_log` plus `in_logs_tag: true`;
- creative inventory hides axis variants semantically through
  `log_family`, exposing the axis=y form once.

The strip interaction itself still lives in the viewer and only
inside the survival branch. Survival axe-stripping therefore
works with durability cost, but creative axe-stripping does
nothing, whereas Minecraft strips in Creative without durability
cost. This is shared composition debt, not an acacia row error.

### 2.3 Recipes: data correct, one route unreachable

Both relevant recipe rows exist and resolve:

- `ACACIA_LOGS ×1 → 4 zc:acacia_planks`, with stripped acacia
  wood in the species-exact group;
- `ingredients: [("zc:stripped_acacia_log", 4)] →
  3 zc:stripped_acacia_wood`, `needs_table: false`.

The count model enforces exact species/form and result count;
mixed 2 log + 2 stripped log cannot satisfy the exact ingredient.
What it cannot express is the shaped 2×2 arrangement, so a future
grid/chooser must still reject a 1×4 line unless shape data is
added.

Reachability is the live gap. `RECIPES` places every planks
recipe before every 4→3 wood recipe, and `craft_first` returns
the first match in the applicable pass. Both acacia planks and
stripped acacia wood are `needs_table: false`. Holding four
stripped acacia logs therefore crafts one log into four acacia
planks first; repeated one-key crafting never presents the
stripped-wood recipe. The recipe is present as data and would be
executable by a grid or chooser, but it is unreachable through
the current crafting UX. Faking `needs_table: true` would be
wrong: Minecraft allows the 2×2 recipe in the inventory grid,
and the table-first pass would also change priority at tables.

### 2.4 Survival source and shared consumers

The ingredient loop is still open. There are no acacia leaves,
acacia sapling growth stalls at stage 1 because only oak has a
tree placer, and terrain generation produces oak trees rather
than savanna/savanna-plateau/windswept-savanna acacia. The
species-defining leaning/forking trunk and umbrella canopy are
also absent; a straight oak-shaped placeholder would not be
acacia parity. Consequently, stripped acacia logs and acacia
wood have no normal survival source yet; stripped acacia wood is
obtainable only from creative-placed or otherwise externally
supplied family blocks. This is inherited family work, but it
determines whether the block is honestly survival-obtainable.

Shared consumers remain absent or data-only:

- no furnace, so fuel 300 is recorded on the item but charcoal
  smelting cannot run;
- no fire engine for ignite/burn 5/5 or Java lava-ignition rules;
- no campfire, soul campfire, or smoker to consume `#logs`;
- no note-block instrument field for bass, and no audio consumer
  for the Wood sound group;
- explosion loot does not yet implement Minecraft's 1/power drop
  decay;
- no acacia-specific tests pin map colour, tile choice, strip
  axis, drop, recipe exactness, or recipe priority. The generic
  key-resolution guard is valuable but does not replace those
  assertions.

## 3. Gap table

| # | Area | Minecraft | ZaCraftntion today | Severity |
|---|---|---|---|---|
| 1 | Map colour | **15 COLOR_ORANGE, all axes (JE)** | **Correct**: 254/255/256 all resolve to 15 | None; pin with test |
| 2 | States/item/drop | 3 axes, one stack-64 item, self-drop | Correct; item fuel 300 | None |
| 3 | Appearance | stripped orange grain ×6 | Tile 96 ×6; lying UV rotation absent | Low, shared |
| 4 | Axe-strip source | acacia wood → stripped wood, same axis; creative too | Survival generic strip works; creative does nothing | Low–Medium, shared |
| 5 | 4 stripped logs → 3 | shaped 2×2, inventory-legal, player chooses | Exact-count row exists but planks-first makes it one-key-unreachable; shape unmodelled | **High for crafting parity** |
| 6 | Planks recipe | 1 form → 4 acacia planks | Correct and reachable | None |
| 7 | Survival ingredient source | savanna acacia trees/saplings | No acacia leaves, growth, forking placer, or savanna source | High for loop, family work |
| 8 | Fire/fuel/charcoal/campfire/smoker/bass | consumers exist | Data partly present; engines/blocks absent | Low, shared systems |
| 9 | Props duplication | one map-colour authority | Descriptor override correct; stale arm formula wrong for acacia wood underneath | Low–Medium, drift risk |
| 10 | Tests | — | Generic key guard only; no stripped-acacia-wood assertions | Medium |

## 4. Parity plan

No new states, tiles, items, or recipe rows are needed for this
block. The remaining work is reachability, tests, and inherited
systems.

1. **Resolve recipe choice.** Land a crafting grid/recipe
   chooser, or get an explicit owner priority decision for
   one-key crafting: planks-first with 4→3 documented
   unreachable, wood-first (both reachable by count, but
   surprises planks crafters at ≥4 logs), or hold `--` until the
   chooser. Apply the decision uniformly to all species. Add
   shaped-recipe data when the grid lands so 2×2 passes and 1×4
   refuses.
2. **Add exact acacia assertions.**
   - Registry props and `log_map_color`: 254/255/256 → **15**;
     contrast the full family table — log 15/11/11, stripped log
     15/15/15, wood 21/21/21, stripped wood 15/15/15. This is
     the anti-formula pin and catches both the Bedrock-21 clone
     and stale-arm regressions.
   - `tile_for_face`: tile 96 on all six faces for each of
     254/255/256; no stripped-end tile 95 and no bark tile 94.
   - Drop/loot: each axis → one `zc:stripped_acacia_wood` item;
     item points at 254, stack 64, fuel 300.
   - Strip: 251→254, 252→255, 253→256; axe on 254/255/256 is a
     no-op. Pin creative behaviour separately once strip moves
     out of the survival-only viewer path.
   - Placement: clicked top/bottom → 254, east/west → 255,
     north/south → 256.
   - Recipes: 4 stripped acacia logs → 3 stripped acacia wood;
     negatives for 3 logs, 2 log + 2 stripped log, 4 acacia logs
     (acacia wood instead), and another species. One stripped
     acacia wood → 4 acacia planks and not oak planks. Pin the
     §4.1 priority behaviour explicitly.
   - Oak leaves beside stripped acacia wood compute distance 1.
3. **Remove map-colour duplication.** Descriptor-drive the log
   props arms or delete their map-colour lines so
   `log_map_color_for_key` is the only authority. Acacia/cherry/
   pale are the regression species; do not “fix” this by copying
   15 into more places.
4. **Close the survival source in family waves**: acacia leaves,
   leaning/forking sapling growth, and savanna terrain/biome
   generation. Stripped acacia wood needs no separate generator;
   it follows from obtainable acacia logs/wood. Verify savanna
   village palettes at structure scoping, including whether any
   stripped variant generates there.
5. **Shared cleanup when those systems land**: move strip to a
   sim use-on-block path including Creative, add lying-grain UV
   rotation, and wire furnace/fire/campfire/smoker/note-block
   consumers. None should be faked as acacia-specific code.
6. **`--` scope**: reasonable once exact assertions land and the
   recipe is either reachable or the owner explicitly accepts
   planks-first unreachability as recorded debt. Survival source
   and shared consumers can remain recorded deferrals only by
   explicit owner call; otherwise the block is row-correct but
   not yet survival-loop complete.

## 5. Architecture blockers and owner questions

- **B1 — recipe choice/shape**: count recipes plus one-key
  `craft_first` cannot represent player choice or shaped 2×2
  arrangement. This is now the principal blocker for the crafting
  route; the block data itself is complete.
- **B2 — acacia survival loop**: leaves + forking placer +
  savanna generation are family prerequisites. No stripped-wood-
  specific architecture is required.
- **B3 — shared composition/rendering**: viewer-side survival-only
  stripping and lying-pillar UV rotation.
- **B4 — shared consumers**: furnace/charcoal, fire, campfire/
  smoker, note-block instrument/audio, explosion drop decay.
- **Q1**: Recipe priority now, or hold `--` for grid/chooser?
- **Q2**: Accept Wiki provenance for Java map 15 all axes, or
  require a Mojang registration-data confirmation before `--`?
  The current implementation already encodes 15/15/15, so
  confirmation would not change code unless it contradicted the
  Wiki table. Bedrock 21 is explicitly not the target.
- **Q3**: May `--` precede the acacia survival source and shared
  consumers as recorded deferrals, consistent with sibling log
  forms?
- **Q4**: Delete stale per-species props-arm map lines in the
  next descriptor cleanup, or wait for full descriptor-driven
  props?

## Uncertainty flags

- Map colour **15 on all axes**: Java Wiki map-colour table lists
  acacia stripped wood under 15 COLOR_ORANGE unqualified by axis
  and explicitly separates Bedrock stripped wood under 21.
  Minecraft-data carries no map colours, so Mojang registration
  data remains the definitive provenance upgrade.
- Any-form → acacia planks and `#logs` consumers: Wiki/tag
  semantics; structured dumps flatten tag ingredients.
- Tag list, structure-palette use, sound/bass/flammability/fuel/
  charcoal: family-standard Wiki semantics, consistent across
  the acacia analyses; exact tag membership still needs Mojang
  tag data if tags become executable rather than descriptive.

## Size estimate

**XS** for this block: exact assertions plus the already-shared
recipe-priority decision. No allocation or data-row work remains.
The larger costs are the crafting grid/chooser and the acacia
survival loop, both inherited systems rather than
stripped-acacia-wood work.
