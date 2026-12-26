# dandelion — deep analysis and exact-parity plan

Block: `minecraft:dandelion` → ZaCraftntion `zc:dandelion`,
state **626**, tile **164**. Re-analysed at HEAD `6dd5608`
(studied 511/1168); supersedes the wave-22 analysis, whose
three live data errors (map colour, flammability,
replaceable) and two missing recipes have since landed.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local
dumps (block/item rows read directly), Minecraft Wiki
`Dandelion` (map colour, flammability, compost, stew effect,
support list, generation). Conflict order:
official > structured dump > Wiki. The dump has no map
colours, flammability, compost chances, or effect data, so
those are Wiki-sourced.

## 0. Verdict in one paragraph

The static row is now correct and both craftable consumers
(yellow dye, golden dandelion) exist. What remains is one
live behaviour bug, one support-set lag, and the missing
identity systems. **(1) Support-loss pop drops nothing:**
`step_ground_plant` removes the flower and only dead bush
drops anything (a stick); Minecraft drops the dandelion
itself on support loss, piston push, and wash-away.
**(2) Support predicate lags the registry:** placement and
survival use `sapling_can_survive_on` (dirt family + muddy
roots + mud), but rooted dirt (874), farmland (650–657),
mycelium (679), and moss block (817) have since landed and
are all valid Minecraft supports that ours refuses.
**(3) Identity consumers absent:** suspicious stew (no food,
effects, per-stack data, bowl remainder), compost 65% (no
composter, no item-side compost field), bees/rabbits (no
`is_flower` on props, no mobs), flower pot, and terrain
generation (zero vegetation — survival-unobtainable except
via bone meal, which also doesn't exist). Yellow dye exists
but dyes nothing yet. `--` held: pop loot + support set are
XS/S and should land first; stew/compost/bees/generation are
recorded system deferrals (owner Q1 on whether generation
gates `--`).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified identical in 26.1 and 1.21.11: block id 157,
single state (26.1 state 2321, 1.21.11 state 2121, no
properties), item id 229, hardness **0.0**, resistance
**0.0**, filterLight **0**, emitLight 0, transparent true,
boundingBox `empty` (no collision), stack 64, drops `[229]`
(itself, unconditionally).

Wiki infobox: renewable yes, broken instantly by hand or any
item (0.05 s, 1 tick) dropping itself, blast 0, not luminous,
transparent, **flammable JE Yes (60)** / BE Yes (30) — do not
import the Bedrock number — catches fire from lava,
**map colour 7 PLANT** (small flowers are green on maps, not
flower-coloured; the dye colour 18 is a different table),
sound type `grass`, note-block instrument default harp.
Model: cross (two diagonal quads), pre-coloured texture,
**no biome tint** (unlike short grass — the yellow is in the
texture; Faithful tile verified single-frame 32×32 f32 /
64×64 f64, `.mcmeta` is `strict_cutout` mipmap only, not
animated). Outline shape is a plant box smaller than the
full cell [verify exact extents against `FlowerBlock` shape
before pinning]. Tags include `flowers`, `small_flowers`,
`bee_attractive`, `replaceable_by_trees`,
`enchantment_power_transmitter` (does not block
enchanting-table bookshelf power); **not** in
`minecraft:replaceable` — you cannot place a block through a
dandelion, you break it first (contrast short grass/fern/
dead bush, which are replaceable). Push reaction Destroy.
Fuel 0. No XP.

### 1.2 Placement and support

Plantable on: grass block, dirt, coarse dirt, rooted dirt,
farmland, podzol, mycelium, moss block, mud, muddy mangrove
roots (the dirt-family support set), or in a flower pot
(`potted_dandelion`, separate BLOCK-LIST entry). Placement
on anything else is refused. If support is removed or
converted to a non-support block, the dandelion breaks and
**drops itself**. Piston push destroys it with the same
self-drop (push Destroy). Fluid flowing into its cell washes
it away with self-drop. Replacement-overwrite is not a path
(not replaceable, §1.1), so there is no lootless-overwrite
case — unlike short grass.

### 1.3 Loot

Always exactly **1 dandelion item**: hand, any tool, shears
(no shears alternative — that is short grass), explosion
(subject to explosion drop decay), support-loss pop, piston,
wash-away. Fortune/Silk Touch change nothing. Simplest loot
table in the flower family; a species-specific loot arm
would be a clone-trap smell — schema self-drop is correct.

### 1.4 Yellow dye — landed, consumers absent

Recipe: **1 dandelion → 1 yellow_dye**, shapeless,
inventory-grid legal (no table). Sibling sources:
golden_dandelion → 1, sunflower → 2, wildflowers → 1.
Yellow dye then dyes wool, beds, glass/panes, terracotta,
concrete powder, candles, banners, shulker boxes, leather
armour, and mixes with other dyes — every consumer is its
own system. Anti-clone negative: dye colour is **not** the
block's map colour (18 ≠ 7); wave 22 conflated these tables
and the fix must stay pinned.

### 1.5 Suspicious stew — Saturation

Recipe: **bowl + brown_mushroom + red_mushroom + dandelion
→ 1 suspicious_stew** (shapeless; fits the 2×2 grid). The
flower determines the hidden effect: dandelion (and blue
orchid) → **Saturation, 0.35 s in JE** (7 ticks; BE 0.3 s —
do not import), restoring an additional **7 hunger and 14
saturation** on top of the stew's base **6 hunger / 7.2
saturation**. Stew is stack 1, eating returns the **bowl**
as remainder, effect is per-stack data invisible in
name/tooltip. Alternative: feed a dandelion to a brown
mooshroom, milk with a bowl. Prerequisites absent here: no
food/eating, no status effects, no per-stack metadata, no
item remainder, no bowl item, no mooshroom. Do not fake it
as a plain material conversion — a stew without the effect
channel is a parity lie and would need a second migration.

### 1.6 Composting

**65%** chance to raise composter level by 1 (Wiki); a stack
averages 5.94 bone meal. Small-flower tier — distinct from
leaves 30% / flowering azalea 50% in the leaves descriptor
and short grass 30%. No composter block and `ItemDef` has no
compost field, so the number has nowhere to live; when the
field lands it is item-side data (the item is composted, not
the placed block), and leaves-descriptor `compost` values
should migrate to the same authority. Golden dandelion
cannot be composted at all — the shared props arm must not
leak this value across (see golden_dandelion analysis).

### 1.7 Bees, rabbits, golden dandelion, pot

- **Flower identity:** bees pollinate it, the item leads and
  breeds bees, and it counts as the flower for the **5%
  bee-nest roll** when an oak/birch/cherry sapling grows
  within 2 blocks. `is_flower` exists today only on the
  leaves descriptor (cherry/flowering azalea); props have no
  flower field, so this identity is unrepresented. Golden
  dandelion is the negative: bees neither attracted nor
  pollinate it.
- **Rabbits:** item lures and breeds rabbits. No rabbits.
- **Golden dandelion:** shaped recipe **8 gold nuggets
  surrounding 1 dandelion → 1 golden_dandelion** (3×3, table
  required) — landed as count recipe, shape unmodelled
  (shared crafting-grid limitation).
- **Flower pot:** `potted_dandelion` absent; pot family
  deferred with the other potted plants.

### 1.8 Generation and bone meal

Generates on dirt/grass in vegetation features next to
poppies across most Overworld biomes; twice as common in
jungles, bamboo/sparse jungles, savannas and savanna
plateaus; potted form in woodland mansions. Bone meal on a
grass block can scatter dandelions in a 15×5×15 area (7×5×7
in flower forest; excluded in swamp/pale garden contexts per
Wiki biome table). Exact feature parameters are Mojang
configured-feature data — do not guess densities. Terrain
here generates zero vegetation, so the survival source is
absent; the block is creative/`/give`-fed today.

## 2. Current ZaCraftntion state

- **Registry:** state 626, `sapling_def("zc:dandelion")` —
  Cross shape, Cutout, opacity 0, no collision, hardness 0,
  `ToolTag::None`. Correct.
- **Props arm** (`builtin.rs`, shared with golden_dandelion
  and 13 other small flowers): blast 0, **map_color 7 PLANT**
  (fixed; comment pins "not dye colour"), Grass sound,
  **ignite 60 / burn 100** (fixed), push Destroy,
  spawn_surface false, **replaceable false** (fixed, comment
  pins the grass contrast), drop unset → schema base-key
  self-drop (correct loot by default path).
- **Item:** `block_item("zc:dandelion", DANDELION)`, stack
  64, fuel 0. `ItemDef` is key/stack/kind/fuel only — no
  compost, food, effect, or remainder channel.
- **Recipes:** `zc:yellow_dye` material item + 1 dandelion →
  1 dye `needs_table: false` (correct); golden dandelion
  8 nuggets + 1 dandelion `needs_table: true` (correct
  counts). Dye dyes nothing; no stew recipe/item.
- **Meshing/render:** tile 164, Faithful 32x/64x bundled
  under `assets/packs/faithful-{32,64}x/tiles/`, cross
  quads, no tint channel (correct — pre-coloured).
- **Placement:** sim `interaction.rs` refuses ground-plant
  placement without support (landed since wave 22), but the
  predicate is `sapling_can_survive_on`: states
  2|3|124|170|171|173|310|311|312|313 only. Rooted dirt
  (874), farmland (650–657), mycelium (679), moss (817) are
  refused though Minecraft accepts them — and note saplings
  share the predicate, so widening it must check sapling
  support rules separately (farmland supports flowers, not
  saplings; the two sets are not identical).
- **Behaviour:** `is_ground_plant(626)` true;
  `step_ground_plant` pops it when support fails, but the
  pop drops **nothing** except dead bush's stick — Minecraft
  drops the flower (§1.2). Same hole for piston-destroy and
  wash-away paths if they route through the same edit.
- **Consumers absent:** dyeing, stew/food/effects, composter,
  bees/rabbits/mooshroom, flower pot, bone meal, vegetation
  generation. Zero tests name dandelion.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|-----|----------|----------|
| 1 | Support-loss pop drops nothing, should drop itself (family: flowers/mushrooms self, grass seed roll) | live behaviour bug | S |
| 2 | Support predicate missing rooted dirt/farmland/mycelium/moss; flower vs sapling sets conflated | live behaviour bug | XS–S |
| 3 | Yellow dye dyes nothing (wool first consumer) | identity consumer | S + systems |
| 4 | Compost 65% unrepresented; no item compost field, no composter | system | M |
| 5 | Suspicious stew: no food/effects/per-stack data/remainder/bowl | system | L |
| 6 | `is_flower` not on props; bees/bee-nest roll/rabbits absent | system | L |
| 7 | No generation or bone-meal scatter; survival-unobtainable | worldgen | M |
| 8 | Potted dandelion absent (pot family) | family | M |
| 9 | Outline extents sapling-derived [verify FlowerBlock shape] | cosmetic | XS |
| 10 | No tests pin any dandelion value | coverage | XS |

## 4. Plan, dependency-ordered

1. **Pop loot (family):** `step_ground_plant` pop drops the
   plant's own item for flowers/mushrooms (loot-roll intent
   channel for the grass seed case, per short_grass plan);
   route piston-destroy/wash-away through the same drop.
2. **Support sets split:** flower-support predicate =
   dirt family + rooted dirt + farmland (any moisture) +
   mycelium + moss + mud + muddy roots; keep sapling set
   separate and verify each against Wiki before widening
   either. Rename away from `sapling_can_survive_on` for the
   plant callers.
3. **Dye consumer:** wool dyeing first (16 wool colours
   already exist to receive it); other dye targets with
   their systems.
4. **Item compost field + composter:** `compost_chance` on
   `ItemDef` (dandelion 65, golden dandelion excluded),
   migrate leaves values to item rows, composter block with
   level states + bone meal output.
5. **Food/effect stack data, then stew:** per-stack metadata
   decision (effect id + duration), eating, bowl remainder;
   only then bowl item + stew recipe, Saturation 7 ticks.
   Mooshroom route with the mob.
6. **Flower identity + bees:** `is_flower` on props (or a
   flower descriptor for the 15 species, golden excluded),
   bee pollination/breeding, 5% nest roll in sapling growth,
   rabbit lure.
7. **Generation + bone meal:** vegetation scatter from Mojang
   feature data (dandelion+poppy pairing, jungle/savanna
   2×), bone-meal scatter areas; flower pot family when pots
   land.

## 5. Test pins

- Map colour == 7 and ≠ dye colour 18 (anti-conflation pin);
  ignite/burn == 60/100; replaceable == false (placement
  into dandelion cell refused, overwrites nothing).
- Placement refused on stone/air/sand; accepted on grass,
  dirt, mud, rooted dirt, farmland, mycelium, moss;
  sapling placement still refused on farmland (set split).
- Support removed → pops and drops exactly 1 dandelion item;
  piston push → destroyed + self-drop; wash-away → self-drop.
- Break by hand/any tool → 1 self; explosion → self (decay
  aside).
- Craft 1 dandelion → 1 yellow_dye **without** a table;
  golden recipe refuses without table, consumes exactly
  8 nuggets + 1 dandelion.
- Compost data == 65 once the field exists (not 30 — leaves/
  short-grass clone trap; golden dandelion absent from the
  table); stew effect == Saturation 7 ticks JE once food
  lands (not BE 0.3 s).
- No tint channel on tile 164; cross shape, opacity 0,
  hardness 0 instant break.

## 6. Owner questions

1. `--` after pop loot + support split at family criteria
   (recommended), or held until vegetation generation gives
   it a survival source?
2. Wool dyeing in the same wave as the next flower pass, or
   dye stays inert until a dedicated dye wave?

## 7. Uncertainties flagged, not asserted

- Exact `FlowerBlock` outline extents; bone-meal biome
  exclusion table; generation densities (Mojang feature
  data).
- Sapling-vs-flower support set differences beyond farmland
  — verify per-block before splitting the predicate.
