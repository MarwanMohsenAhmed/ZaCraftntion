# stripped_pale_oak_wood — deep analysis

Block-by-block parity programme. This is the stripped,
grain-on-all-faces form of the pale oak log family. The family
spec lives in `pale_oak_log.md`, the stripped-log delta in
`stripped_pale_oak_log.md`, and the unstripped wood-form delta in
`pale_oak_wood.md`. This file verifies only what is specific to
`stripped_pale_oak_wood`: map colour, the creaking-heart identity
predicate, obtaining routes, appearance, and the current
implementation at HEAD `e3f167a` (registry 314 states).

Headline: **map colour 14 QUARTZ on all three axes is verified,
and the implemented row is materially correct** — states
299–301, item, fuel, texture, placement, stripping target, leaf
anchoring, drop, planks recipe, and the 4 stripped logs → 3
stripped wood recipe row all exist. Pale is the species where
the form rules are easiest to get wrong by formula: unstripped
`pale_oak_wood` is map **11** constant, stripped wood is **14**,
so deriving form 3 from `map_wood` (the wave-12 correction)
would be exactly wrong here; the code does not — form 3 falls
through to `map_inner`. The block's distinctive consumer, the
creaking heart, does not exist yet: stripped pale oak wood
**counts** for heart activation (any of the four pale forms,
same axis, both sides) but does **not** substitute in the heart
crafting recipe (plain log only). That asymmetry is the main
thing this analysis pins down for the heart wave. Remaining
gaps are inherited: one-key recipe priority, creative stripping,
no pale-garden survival source, shared fire/furnace consumers,
and zero block-specific tests.

## 1. Minecraft spec

### 1.1 Identity and row

`minecraft:stripped_pale_oak_wood` is a rotated pillar with
`axis ∈ {x, y, z}`, default `axis=y`. The pale stripped grain
texture appears on **all six faces**; unlike
`stripped_pale_oak_log`, the faces perpendicular to the axis do
not show ring/end-grain caps. Axis remains real state because
it controls placement orientation, grain direction, and
creaking-heart alignment (§1.4).

Dump-verified row (minecraft-data Java 26.1, read directly):
block **86**, states **246–248**, item **166**, hardness **2.0**,
blast resistance **2.0**, filterLight **15**, emission 0, not
transparent, material `mineable/axe`, drops itself.

Family-standard properties from `pale_oak_log.md` §1:

- axe-fastest, but no correct-tool requirement; drops itself by
  hand on every axis, with no Fortune/Silk Touch change;
- opaque full cube, full collision and selection shape,
  stack 64;
- sound group `wood`, note-block instrument bass, friction 0.6,
  push reaction NORMAL, opaque redstone conductor, suffocating,
  mob-spawn surface;
- tags `pale_oak_logs`, `logs`, `logs_that_burn`, `mineable/axe`
  (block and item) [tag list Wiki-sourced; the structured dump
  carries no tags];
- flammability ignite **5** / burn **5**, furnace fuel **300
  ticks**, smelting produces **1 charcoal**;
- leaf-decay anchor through `#logs`, regardless of species or
  axis.

Placement axis follows the clicked face: top/bottom → `y`,
north/south → `z`, east/west → `x`. One item represents all
three axes, and breaking any axis drops that same item. Mining
times follow the hardness-2.0 log family: hand 60 ticks, wooden
axe 30, stone axe 15, iron axe 10, diamond axe 8.

### 1.2 Map colour — verified 14 on all axes

**`stripped_pale_oak_wood` axis=x, axis=y, and axis=z are all
map colour 14 QUARTZ.**

Verification, three Wiki lists read 2026-12-25:

- **Log infobox pair list** (species order oak, spruce, birch,
  jungle, acacia, dark oak, mangrove, cherry, pale oak, poplar):
  pale oak pair is **14 QUARTZ / 11 STONE** — inner 14, bark 11.
- **Stripped Log list** (inner colour only, same order): 13, 34,
  2, 10, 15, 26, 28, 36, **14**, 22 — stripped pale oak log is
  14, and stripped forms show the inner colour on every axis.
- **Wood list** (one constant per species): 13, 34, 2, 10, 21,
  26, 28, 43, **11**, 34 — unstripped `pale_oak_wood` is 11
  STONE on all axes, i.e. pale wood takes the *bark* colour,
  not the inner colour. This is the trap: the wood constant
  must not leak into the stripped form.

| State | Map colour |
|---|---:|
| `pale_oak_log axis=y` | 14 QUARTZ |
| `pale_oak_log axis=x/z` | 11 STONE |
| `stripped_pale_oak_log`, any axis | 14 QUARTZ |
| `pale_oak_wood`, any axis | 11 STONE |
| **`stripped_pale_oak_wood`, any axis** | **14 QUARTZ** |
| `pale_oak_planks` | 14 QUARTZ |

So stripping pale wood visibly changes the map colour
11 → 14, the reverse direction from birch (14 lying log → 2
stripped). Provenance remains Wiki-based because minecraft-data
does not carry map colours; a Mojang data-generator/registration
pull would be the definitive confirmation. Nothing in the
current evidence supports 11 for this block. Note
`pale_oak_log.md` §1.2's older claim "wood y=14 / x/z=11" is
superseded by the wave-12 `map_wood` discovery (wood constant
11); the stripped-wood 14 conclusion is unaffected.

### 1.3 Obtaining

Two survival production routes:

1. **Axe-strip placed `pale_oak_wood`** →
   `stripped_pale_oak_wood`, preserving axis, costing 1 axe
   durability, irreversible, no item drop. Axe use on
   already-stripped wood is a no-op. Works in Creative too,
   without durability cost.
2. **Craft 4 `stripped_pale_oak_log` in a shaped 2×2 grid** →
   **3 `stripped_pale_oak_wood`**. Dump-verified directly:
   `inShape [[155,155],[155,155]] → {166, count 3}`. Exact
   species and exact form: mixed log/stripped-log inputs,
   another species, or pale wood itself do not satisfy it.
   Inventory grid suffices; no crafting table. Shaped, so a
   1×4 line must refuse in a real grid.

Stripped pale oak wood never generates naturally — pale oaks
generate plain logs (and occasionally an enclosed creaking
heart, §1.4); stripped/wood variants are crafted/stripped
only. Any structure-palette use is a structure-scoping
**[verify]**, not a row requirement.

### 1.4 Creaking heart — counts for activation, not for crafting

This is the one consumer where pale family identity is
load-bearing, and the two rules point in opposite directions
for this block:

**Activation: stripped pale oak wood counts.** A placed
creaking heart is uprooted by default; it becomes dormant
(day) / awake (night, 12600–23400 ticks, Overworld) when it
sits **in a line between two pale oak log-family blocks with
the same axis as the heart** — each neighbour at ±axis may
independently be `pale_oak_log`, `stripped_pale_oak_log`,
`pale_oak_wood`, or **`stripped_pale_oak_wood`**. The four side
faces need nothing; enclosure is *not* required for a placed
heart. Removing either aligned neighbour reverts it to
uprooted if no creaking is currently projected. Mixed forms
are fine: stripped wood on one side and plain log on the other
activates, provided both axes match the heart's axis. Axis
mismatch on either side refuses, even with the right species
and form.

**Crafting: stripped pale oak wood does not count.** The
creaking-heart recipe is a vertical column
`pale_oak_log / resin_block / pale_oak_log → 1 creaking_heart`,
dump-verified directly (`inShape [[140],[414],[140]] → 331`).
The ingredient is the **plain log only** — stripped log, wood,
and stripped wood do not substitute, even though all four
activate. Do not wire a `PALE_OAK_LOGS` any-of group into this
recipe; that is the exact silent-wrongness this section exists
to prevent.

**Generation: not this block.** Natural hearts replace a trunk
log completely covered by other pale oak logs, never exposed
to air, in the top trunk (chance figures conflict across Wiki
pages — 20% attempt vs 10% of trees, `[verify]` against Mojang
worldgen data, recorded in `pale_oak_log.md` §1.4).
Sapling-grown pale oaks never contain hearts. Stripped wood
plays no part in generation.

**Resin: unresolved variant question.** Hitting a heart-linked
creaking at night makes the heart grow 2–3 resin clumps on
nearby pale oak logs (5 s cooldown). Whether clumps accept all
four family variants or plain log only is **[verify]** — same
predicate family as activation, possibly a different answer.
Do not assume stripped wood accepts resin because it activates
hearts.

**Predicate design.** The heart wave needs
`is_pale_oak_log_family(state) -> Option<axis>`: species ==
pale_oak, any form 0–3, returning the axis for the alignment
check. A key-prefix implementation fails both ways:
`starts_with("zc:pale_oak")` also matches planks/sapling/leaves
(wrong positives — planks beside a heart must not activate),
and misses `zc:stripped_pale_oak_*` (wrong negatives — this
block). The landed descriptor already carries the structured
data: `log_family(id) -> (species, form, axis)` with pale_oak
at species index 1, so the predicate is
`log_family(id).is_some_and(|(s, _, a)| s == PALE_OAK && a == heart_axis)`
with no form filter. No pale-specific registry API is needed,
but a named species constant/helper in the heart wave beats a
bare index literal.

### 1.5 Consuming recipes and tag consumers

- **1 stripped pale oak wood → 4 pale oak planks**, shapeless,
  species-exact. Any of the four pale forms yields pale oak
  planks, never oak planks. Dump flattens the `#pale_oak_logs`
  ingredient to plain log (140 → 43×4); any-form behaviour is
  Wiki/tag semantics.
- Generic `#logs` consumers accept it: campfire/soul campfire
  log slots and the smoker's four-log ingredient (dump shows
  item 166 itself as the flattened representative).
- Furnace fuel 300 ticks; smelting yields charcoal.
- **Not** a substitute for `stripped_pale_oak_log` in the
  species/form-exact pale oak hanging-sign recipe
  (6 stripped log + 2 iron chain → 6, dump-verified
  `[[400,None,400],[155,155,155],[155,155,155]] → 1008×6`) or
  pale oak shelf recipe (6 stripped log, rows of 3 → 6,
  dump-verified → 315×6). Standing sign is planks + stick.
- **Not** a creaking-heart crafting ingredient (§1.4), despite
  being an activation neighbour. This pair of negatives —
  sign/shelf and heart recipe — is where an any-of group would
  silently over-accept.

## 2. ZaCraftntion today

### 2.1 States, descriptor, and map colour

The pale family completed in wave 12 part 2: log 293–295,
stripped log 296–298, wood 183–185 (legacy, shipped first),
stripped wood **299–301**. Stripped wood is descriptor form 3
with axis order `[300, 299, 301]`, i.e.

- **299** = `zc:stripped_pale_oak_wood`, axis=y;
- **300** = `zc:stripped_pale_oak_wood/axis_x`;
- **301** = `zc:stripped_pale_oak_wood/axis_z`.

All three are `opaque_cube(…, 2.0, ToolTag::Axe)`, and
`STRIPPED_PALE_OAK_WOOD = 299`.

The pale descriptor row is:

```text
map_inner: 14
map_bark: 11
map_wood: 11
sound: Wood
in_logs_tag: true
planks_yield: 4
```

For form 3, both `log_map_color` and the key-based props
override `log_map_color_for_key` fall through to `map_inner`,
yielding **14 for 299, 300, and 301** — correct, and crucially
*not* derived from `map_wood: 11`. The hand props arm
(`stripped_pale_oak` prefix) also returns 14 whenever the key
contains `stripped`, so all three paths agree for this block.
That agreement is correct but partially coincidental: the same
arm returns 14 for axis=y `pale_oak_wood`, where the true
colour is 11, and only the descriptor override rescues it.
The arm is stale formula under a correct override — deleting
or reordering the override silently regresses pale wood (and
acacia/cherry/mangrove wood), though stripped pale wood itself
would stay 14. The useful anti-clone pins are the contrasts:
pale wood 183/184/185 → 11 versus stripped wood 299/300/301 →
14, and lying log 294/295 → 11 versus lying stripped wood
300/301 → 14.

Other final props are correct: blast resistance 2.0, Wood
sound, ignite/burn 5/5, opaque full-cube
collision/spawn/sight defaults, no correct-tool gate. The
default drop key strips the `/axis_*` suffix, so every axis
drops `zc:stripped_pale_oak_wood`.

### 2.2 Item, loot, appearance, and generic machinery

`ITEMS` contains
`fuel_block("zc:stripped_pale_oak_wood", STRIPPED_PALE_OAK_WOOD, 300)`:
stack-64 block item pointing at axis=y state 299, fuel 300.
Pale items were hand-added with the family completion, so this
block was not part of the wave-12 24-missing-items bug; the
guard test `every_log_form_and_recipe_key_resolves_to_item`
covers its base key and every recipe key regardless. Mining
any axis resolves through `resolve_loot` to one stripped pale
oak wood item.

Appearance is correct at tile-selection level. The pale
`LOG_TILES` row is `[109 end, 66 bark, 110 stripped end, 111
stripped side]`; generic meshing treats form 3 as both
stripped and wood, suppresses end faces, and selects
stripped-side tile **111 on all six faces** — never end tile
110, never bark 66. Faithful `stripped_pale_oak_log.png` is
bundled in both 32x and 64x packs with `pack.toml` entries;
Minecraft likewise reuses stripped-log side grain for stripped
wood, so no dedicated tile is missing. Lying-axis grain UV
rotation remains absent, shared pillar debt.

Generic machinery also covers the block:

- sim placement rewrites axis from the clicked face while
  preserving species/form;
- `stripped_form` maps pale wood 183/184/185 → stripped wood
  299/300/301 with axis preserved, and returns `None` for
  form 3 (axe on stripped wood is a no-op);
- leaves anchor through `is_log` plus `in_logs_tag: true` —
  pale wood anchoring was a live bug before the descriptor;
  stripped wood anchors correctly now;
- creative inventory hides axis variants semantically through
  `log_family`, exposing the axis=y form once;
- the heart predicate data is ready: `log_family(299..=301)`
  yields `(pale_oak index, form 3, axis)` with no key parsing.

The strip interaction still lives in the viewer and only
inside the survival branch (`viewer.rs` strip block under
`if self.survival`). Survival axe-stripping works with
durability cost; creative axe-stripping does nothing, whereas
Minecraft strips in Creative without durability cost. Shared
composition debt, not a pale row error.

### 2.3 Recipes: data correct, one route unreachable

Both relevant recipe rows exist and resolve:

- `PALE_OAK_LOGS ×1 → 4 zc:pale_oak_planks`, with stripped
  pale oak wood in the species-exact group (all four forms,
  nothing else);
- `ingredients: [("zc:stripped_pale_oak_log", 4)] →
  3 zc:stripped_pale_oak_wood`, `needs_table: false`.

The count model enforces exact species/form and result count;
mixed 2 log + 2 stripped log cannot satisfy the exact
ingredient. It cannot express the shaped 2×2 arrangement, so
a future grid/chooser must still reject a 1×4 line unless
shape data is added.

Reachability is the live gap, inherited from every species:
`RECIPES` places planks recipes before 4→3 wood recipes, and
`craft_first` returns the first match. Holding four stripped
pale oak logs crafts one into four pale oak planks first;
repeated one-key crafting never presents the stripped-wood
recipe. The row is present as data and executable by a grid
or chooser, but unreachable through current crafting UX.
Faking `needs_table: true` would be wrong twice over
(inventory-legal in Minecraft; changes table priority).

No creaking-heart, hanging-sign, or shelf recipe exists yet —
correctly, since those blocks/systems do not exist; §1.4/§1.5
record the exactness so those waves do not wire any-of groups.
`PALE_OAK_LOGS` must never be reused as the heart ingredient.

### 2.4 Survival source, heart, and shared consumers

The ingredient loop is open. There is no pale garden biome,
no pale oak leaves, and the pale oak sapling is MegaOnly: a
lone sapling correctly stalls at stage 1, but the 2×2 mega
placer does not exist, so no pale tree can grow either.
Terrain generation is oak-only. Stripped pale oak wood is
therefore obtainable only from creative-placed or otherwise
externally supplied family blocks. Inherited family work, but
it determines whether the block is honestly
survival-obtainable.

The creaking heart system is entirely absent: no heart block,
creaking entity, resin clump/block, or activation predicate
consumer in `crates/` (`grep creaking|resin` empty). For most
stripped woods the missing consumers are generic (sign, shelf,
campfire); for this block the missing consumer is its
*distinctive* one. The predicate itself needs no new data —
descriptor form/axis/species is sufficient (§1.4) — but until
the heart wave lands, stripped pale oak wood's alignment role
is untestable in game, only pinnable as a predicate unit test.

Shared consumers remain absent or data-only:

- no furnace, so fuel 300 is recorded but charcoal smelting
  cannot run;
- no fire engine for ignite/burn 5/5 (JE logs also do not
  ignite directly from lava — fire-wave detail);
- no campfire, soul campfire, or smoker to consume `#logs`;
- no hanging sign/shelf/iron chain (form-exact negatives in
  §1.5 recorded);
- no note-block instrument field for bass, no audio consumer
  for the Wood sound group;
- explosion loot does not implement Minecraft's 1/power drop
  decay;
- no block-specific tests pin map colour, tile choice, strip
  axis, drop, recipe exactness, or the heart predicate. The
  generic key-resolution guard is valuable but does not
  replace those assertions.

## 3. Gap table

| # | Area | Minecraft | ZaCraftntion today | Severity |
|---|---|---|---|---|
| 1 | Map colour | **14 QUARTZ, all axes** | **Correct**: 299/300/301 all resolve to 14 via `map_inner`, not `map_wood` 11 | None; pin with test |
| 2 | States/item/drop | 3 axes, one stack-64 item, self-drop | Correct; item fuel 300 | None |
| 3 | Appearance | stripped grain ×6 | Tile 111 ×6; lying UV rotation absent | Low, shared |
| 4 | Axe-strip source | pale wood → stripped wood, same axis; creative too | Survival generic strip works; creative does nothing | Low–Medium, shared |
| 5 | 4 stripped logs → 3 | shaped 2×2, inventory-legal, player chooses | Exact-count row exists but planks-first makes it one-key-unreachable; shape unmodelled | **High for crafting parity** |
| 6 | Planks recipe | 1 form → 4 pale oak planks | Correct and reachable | None |
| 7 | Creaking-heart activation | any of 4 pale forms, same axis, both sides; stripped wood counts | No heart block/entity; predicate data ready in descriptor, no consumer, no test | **High for heart wave; distinctive consumer** |
| 8 | Creaking-heart recipe | plain log only; stripped wood refused | No recipe (correctly absent); `PALE_OAK_LOGS` any-of must not be wired in | None now; trap recorded |
| 9 | Resin clump target | nearby pale logs; variant set [verify] | No resin system | Low; verify before heart wave |
| 10 | Survival ingredient source | pale garden trees; 2×2 sapling growth (no heart) | No biome/leaves/placer; sapling stalls stage 1 | High for loop, family work |
| 11 | Sign/shelf negatives | stripped log only, never stripped wood | Systems absent; exactness recorded | Low, shared systems |
| 12 | Fire/fuel/charcoal/campfire/smoker/bass | consumers exist | Data partly present; engines/blocks absent | Low, shared systems |
| 13 | Tests | — | Generic key guard only; no stripped-pale-wood assertions | Medium |
| 14 | Props-arm drift | descriptor is authority | Stale pale arm computes wood-y 14 under override; stripped wood coincidentally right | Low; delete arm map lines |

## 4. Parity plan

No new states, tiles, items, or recipe rows are needed for
this block. Remaining work is reachability, tests, the heart
consumer, and inherited systems.

1. **Resolve recipe choice** (shared, all species): crafting
   grid/recipe chooser, or explicit owner priority decision
   for one-key crafting — planks-first with 4→3 documented
   unreachable, wood-first, or hold `--` until the chooser.
   Add shaped-recipe data with the grid so 2×2 passes and
   1×4 refuses.
2. **Add exact pale assertions.**
   - Registry props and `log_map_color`: 299/300/301 → **14**;
     contrasts 183/184/185 pale wood → 11, 294/295 lying log →
     11, 293 log-y → 14, 296/297/298 stripped log → 14. This
     table is the anti-formula pin: form 3 ≠ `map_wood`.
   - `tile_for_face`: tile 111 on all six faces for each of
     299/300/301; never 110 (stripped end) or 66 (bark).
   - Drop/loot: each axis → one `zc:stripped_pale_oak_wood`
     item; item points at 299, stack 64, fuel 300.
   - Strip: 183→299, 184→300, 185→301; axe on 299/300/301 is
     a no-op. Pin creative behaviour once strip leaves the
     survival-only viewer path.
   - Placement: clicked top/bottom → 299, east/west → 300,
     north/south → 301.
   - Recipes: 4 stripped pale oak logs → 3 stripped pale oak
     wood; negatives for 3 logs, 2 log + 2 stripped log,
     4 pale logs (pale wood instead), another species. One
     stripped pale oak wood → 4 pale oak planks, not oak
     planks. Pin §2.3 priority behaviour explicitly.
   - Oak leaves beside stripped pale oak wood compute
     distance 1 (anchor regression).
   - **Heart predicate** (can land before the heart block):
     helper over `log_family` accepts all 12 pale states with
     correct axis, refuses pale planks/sapling, other species'
     stripped wood, and axis mismatch; mixed-form pair
     (stripped wood + plain log, same axis) accepted as a
     neighbour set.
3. **Heart wave** (separate programme): heart block states
   (axis × uprooted/dormant/awake × natural), activation via
   the §1.4 predicate, recipe plain-log-only, creaking entity,
   resin with variant set verified first. Stripped pale oak
   wood needs no change in that wave — it is already a correct
   neighbour; the wave's tests must include it explicitly,
   including the recipe-refusal negative.
4. **Close the survival source in family waves**: pale oak
   leaves, 2×2 mega sapling placer (grown trees: no heart, no
   hanging moss), pale garden biome. Stripped wood follows
   from obtainable pale logs/wood; no separate generator.
5. **Shared cleanup**: move strip to sim use-on-block
   including Creative, lying-grain UV rotation, delete stale
   per-species props-arm map lines so the descriptor override
   is the only formula, wire furnace/fire/campfire/smoker/
   sign/shelf/note-block consumers. None faked as pale code.
6. **`--` scope**: reasonable once exact assertions land and
   the recipe is reachable or owner-accepted as documented
   debt. Whether `--` may precede the creaking-heart consumer
   is a sharper question here than for sibling stripped woods,
   because activation is this block's distinctive role; the
   predicate test in step 2 is the minimum that makes the
   deferral honest. Survival source and shared consumers as
   recorded deferrals only by explicit owner call.

## 5. Architecture blockers and owner questions

- **B1 — recipe choice/shape**: count recipes plus one-key
  `craft_first` cannot represent player choice or shaped 2×2.
  Principal blocker for the crafting route; block data complete.
- **B2 — creaking-heart system**: heart block-entity/state
  machine, creaking entity AI (freeze-when-looked-at), resin,
  night window, pale garden generation. Large, separate; this
  block only supplies the neighbour predicate, which the
  descriptor already supports.
- **B3 — pale survival loop**: leaves + 2×2 placer + biome.
  Family prerequisites; no stripped-wood-specific architecture.
- **B4 — shared composition/rendering**: viewer-side
  survival-only stripping, lying-pillar UV rotation, stale
  props-arm duplication under the descriptor override.
- **B5 — shared consumers**: furnace/charcoal, fire, campfire/
  smoker, hanging sign/shelf, note-block instrument/audio,
  explosion drop decay.
- **Q1**: Recipe priority now, or hold `--` for grid/chooser?
- **Q2**: May `--` precede the creaking-heart consumer (with
  predicate test landed), or does stripped pale oak wood wait
  for heart activation because that is its distinctive role?
- **Q3**: Accept Wiki provenance for map 14 all axes, or
  require Mojang registration-data confirmation before `--`?
  Implementation already encodes 14/14/14; confirmation would
  not change code unless it contradicted the Wiki lists.
- **Q4**: Resin clump target variants — verify against
  decompiled/Mojang data before the heart wave, or accept
  Wiki "pale oak logs" wording as plain-log-only until then?

## Uncertainty flags

- Map colour **14 on all axes**: Wiki Log pair list (14/11),
  Stripped Log list (pale 14), and Wood list (pale 11) read
  together; stripped forms take inner colour. Minecraft-data
  carries no map colours, so Mojang registration data remains
  the definitive provenance upgrade.
- Heart activation any-of-four-forms same-axis, recipe
  plain-log-only: Wiki Creaking Heart page (read 2026-12-25)
  plus dump-verified recipe shape. Generation chance 20% vs
  10% conflict unresolved, `[verify]` Mojang worldgen data;
  does not affect this block.
- Resin clump accepted variants **[verify]**; do not infer
  from activation set.
- Any-form → pale oak planks and `#logs` consumers: Wiki/tag
  semantics; dump flattens tag ingredients.
- Tag list, structure-palette use, sound/bass/flammability/
  fuel/charcoal: family-standard Wiki semantics, consistent
  across pale analyses; exact tag membership needs Mojang tag
  data if tags become executable rather than descriptive.

## Size estimate

**XS** for this block: exact assertions (including the heart
predicate test) plus the already-shared recipe-priority
decision. No allocation or data-row work remains. The larger
costs — crafting grid/chooser, creaking-heart system, pale
survival loop — are inherited programmes, not
stripped-pale-oak-wood work.
