# dandelion — deep analysis and exact-parity plan

Block: `minecraft:dandelion` → ZaCraftntion `zc:dandelion`,
state **626**, tile **164**. Analysed at HEAD `c76ee01` (registry
643 states, tiles 181/256; landed wave 22, `1766445`).
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps
(block/item/recipe rows read directly), Minecraft Wiki
`Dandelion` (map colour, flammability, compost, stew effect,
support list, generation). Conflict order:
official > structured dump > Wiki. The dump has no map colours,
flammability, compost chances, or effect data, so those are
Wiki-sourced.

## 0. Verdict in one paragraph

The static row is close but ships **two live data errors and one
probable third**, and every consumer that makes a dandelion a
dandelion is absent. **(1) Map colour is wrong:** ours stores
**18** (the yellow dye colour, cloned from the wave-22
dye-colour table), Minecraft's is **7 PLANT** — small flowers
are green on maps, not flower-coloured; the same suspicion
covers all 17 wave-22 flower/mushroom arms, which need a
per-species audit rather than another blanket value.
**(2) Flammability is missing:** the flower props arm sets no
ignite/burn odds (0/0, fireproof), Minecraft JE is flammable
(encourage 60; short-grass precedent 60/100).
**(3) `replaceable: true` is probably wrong** [verify]:
`minecraft:replaceable` covers short grass/fern/dead bush but
not small flowers — you cannot place a block through a
dandelion, you break it first; ours lets placement overwrite
it lootlessly. Around that: placement has **no support gate**
(sim gates saplings only), so it places floating and pops a
tick later **dropping nothing**, where Minecraft refuses the
placement and drops the flower itself when support is removed.
And the identity consumers are all missing systems: **yellow
dye** (no dye item, no dyeing), **suspicious stew** (no food,
effect, or item-remainder model), **compost 65%** (no composter,
no item-side compost field), bees/rabbits, golden-dandelion
recipe, flower pot, and terrain generation (no vegetation at
all). `--` after the XS data fixes + placement gate + pop loot
+ dye recipe at family criteria, with stew/compost/bees/
generation as recorded system deferrals — or held until
vegetation generation lands, since a flower nobody can find in
survival is creative-fed (owner Q1).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified: block id 157, single state (26.1 state 2321,
1.21.11 state 2121, no properties), item id 229, hardness
**0.0**, resistance **0.0**, filterLight **0**, emitLight 0,
transparent true, boundingBox `empty` (no collision),
stack 64, drops `[229]` (itself, unconditionally).

Wiki infobox: renewable yes, broken instantly by hand or any
item (0.05 s, 1 tick) dropping itself, blast 0, not luminous,
transparent, **flammable JE Yes (60)** / BE Yes (30) — do not
import the Bedrock number — catches fire from lava,
**map colour 7 PLANT**, sound type `grass`, note-block
instrument default harp. Model: cross (two diagonal quads),
pre-coloured texture, **no biome tint** (unlike short grass —
the yellow is in the texture). Outline shape is a plant box
smaller than the full cell [verify exact extents against
decompiled `FlowerBlock` shape before pinning]. Tags include
`flowers`, `small_flowers`, `bee_attractive`,
`replaceable_by_trees`, `enchantment_power_transmitter`
(does not block enchanting-table bookshelf power);
**not** in `minecraft:replaceable` [verify against tag dump —
see §0(3)]. Push reaction Destroy. Fuel 0. No XP.

### 1.2 Placement and support

Plantable on: grass block, dirt, coarse dirt, rooted dirt,
farmland, podzol, mycelium, moss block, mud, muddy mangrove
roots (the dirt-family support set), or in a flower pot
(`potted_dandelion`, BLOCK-LIST line 442). Placement on
anything else is refused. If support is removed or converted
to a non-support block, the dandelion breaks and **drops
itself**. Piston push destroys it with the same self-drop
(push Destroy). Fluid flowing into its cell washes it away
with self-drop. Replacement-overwrite is not a path (not
replaceable, §1.1), so there is no lootless-overwrite case to
preserve — unlike short grass.

### 1.3 Loot

Always exactly **1 dandelion item**: hand, any tool, shears
(no shears alternative — that is short grass), explosion
(subject to explosion drop decay), support-loss pop, piston,
wash-away. Fortune/Silk Touch change nothing. This is the
simplest loot table in the flower family; any species-specific
arm for it would be a clone-trap smell.

### 1.4 Yellow dye — the headline consumer

Dump-verified recipe: **1 dandelion → 1 yellow_dye**,
shapeless, single ingredient, inventory-grid legal (no table
needed). Sibling sources in the same dump rows:
golden_dandelion → 1, sunflower → 2, wildflowers → 1 (both
absent blocks here). Yellow dye then dyes wool, beds, glass/
panes, terracotta, concrete powder, candles, banners, shulker
boxes, leather armour, and mixes with other dyes — every one
of those consumers is its own system; the dye item itself is
inert material until at least wool dyeing exists. Note the
anti-clone negative: dye colour is **not** the block's map
colour (18 ≠ 7) — wave 22 conflated exactly these two tables.

### 1.5 Suspicious stew — Saturation

Dump-verified recipe: **bowl + brown_mushroom + red_mushroom
+ dandelion → 1 suspicious_stew** (shapeless; four ingredients
fit the 2×2 inventory grid). The flower determines the hidden
effect: dandelion (and blue orchid) → **Saturation, 0.35 s in
JE** (7 ticks; BE 0.3 s — do not import), restoring an
additional **7 hunger and 14 saturation** on top of the stew's
base **6 hunger / 7.2 saturation**. Stew is **stack 1**
(dump item 1341), eating returns the **bowl** as remainder,
and the effect is per-stack data invisible in name/tooltip.
Alternative source: feed a dandelion to a brown mooshroom,
milk with a bowl. None of the prerequisites exist here: no
food/eating, no status effects, no per-stack metadata, no
item remainder, no bowl item, no mooshroom. The recipe must
not be faked as a plain material conversion — a stew item
without the effect channel is a parity lie, and wiring it
before per-stack data exists would need a second migration.

### 1.6 Composting

**65%** chance to raise composter level by 1 (Wiki); a stack
averages 5.94 bone meal. This is the small-flower tier —
distinct from leaves 30% / flowering azalea 50% already in
the leaves descriptor, and from short grass 30%. There is no
composter block and `ItemDef` has no compost field, so the
number currently has nowhere to live; when the field lands it
is item-side data (the item is composted, not the placed
block), and the leaves-descriptor `compost` values should
migrate to the same authority to avoid a second table.

### 1.7 Bees, rabbits, golden dandelion, pot

- **Flower identity:** bees pollinate it, the item leads and
  breeds bees, and it counts as the flower for the **5%
  bee-nest roll** when an oak/birch/cherry sapling grows
  within 2 blocks. `is_flower` data exists today only on the
  leaves descriptor (cherry/flowering azalea); props have no
  flower field, so this identity is unrepresented.
- **Rabbits:** item lures and breeds rabbits. No rabbits.
- **Golden dandelion:** dump-verified shaped recipe, **8 gold
  nuggets surrounding 1 dandelion → 1 golden_dandelion**
  (3×3, table required). Gold nugget item already exists
  (nether gold ore loot); the recipe does not. In the current
  count-based recipe model this is exactly representable
  (8 nuggets + 1 dandelion, `needs_table: true`).
- **Flower pot:** `potted_dandelion` is a separate block
  (BLOCK-LIST 442), absent; pot system deferred with the
  other potted plants.

### 1.8 Generation and bone meal

Generates on dirt/grass as part of vegetation features next
to poppies across most Overworld biomes; twice as common in
jungles, bamboo/sparse jungles, savannas and savanna
plateaus; potted form in woodland mansions. Bone meal on a
grass block can scatter dandelions in a 15×5×15 area (7×5×7
in flower forest; excluded in swamp/pale garden contexts per
Wiki biome table). Exact feature parameters are Mojang
configured-feature data — do not guess densities. Terrain
here generates zero vegetation, so survival source is absent
entirely; the block is creative/`/give`-fed today.

## 2. Current ZaCraftntion state

- **Registry:** state 626, `sapling_def("zc:dandelion")` —
  Cross shape, Cutout, opacity 0, no collision, hardness 0,
  `ToolTag::None`. All correct for a small flower.
- **Props arm** (`builtin.rs`, shared with golden_dandelion):
  blast 0, **map_color 18 (wrong, §1.1)**, Grass sound,
  push Destroy, spawn_surface false, **replaceable true
  (probable wrong, §0(3))**, **no ignite/burn odds (wrong,
  §0(2))**, drop unset → schema base-key self-drop (correct
  loot by default path).
- **Item:** `block_item("zc:dandelion", DANDELION)`, stack 64,
  fuel 0. Correct. `ItemDef` fields are key/stack/kind/fuel
  only — no compost, food, effect, or remainder channel.
- **Meshing/render:** tile 164, Faithful 32x/64x bundled,
  cross quads, no tint channel (correct — pre-coloured).
- **Behaviour:** `is_ground_plant(626)` true, so the scheduled
  support check runs; `step_ground_plant` pops it when
  `sapling_can_survive_on` fails below, but the pop drops
  **nothing** (only dead_bush drops a stick) — Minecraft
  drops the flower (§1.2). Support set is the landed
  dirt-family subset (dirt/grass/snowy/coarse/podzol/snowy
  podzol/muddy roots/mud); rooted dirt, farmland, mycelium,
  moss are absent blocks, correctly not yet in the set.
- **Placement:** sim `interaction.rs` gates support for
  saplings only (`is_sapling` check); ground plants place
  anywhere, then pop lootless a tick later. Same hole as
  short_grass analysis §0(2) — one fix covers the family.
- **Consumers:** no `yellow_dye`, `bowl`, or `suspicious_stew`
  item; no dye, stew, golden-dandelion, or compost recipe/
  data; no bees, rabbits, mooshroom, composter, flower pot,
  bone meal, or vegetation generation. Zero tests name
  dandelion.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|-----|----------|----------|
| 1 | Map colour 18, should be 7 PLANT; audit all 17 wave-22 arms (dye table ≠ map table) | live data bug | XS |
| 2 | Flammability 0/0, should be JE 60/100 [burn odds verify] | live data bug | XS |
| 3 | `replaceable: true`, small flowers are not replaceable [verify tag] | probable live bug | XS |
| 4 | No placement support gate for ground plants (family-wide) | behaviour | S |
| 5 | Support-loss pop drops nothing, should drop itself (family: flowers/mushrooms self, grass seed roll) | behaviour | S |
| 6 | No yellow_dye item or 1→1 recipe; no dye consumers (wool first) | identity consumer | S + systems |
| 7 | No golden-dandelion recipe (ingredients all exist) | recipe | XS |
| 8 | Compost 65% unrepresented; no item compost field, no composter | system | M |
| 9 | Suspicious stew: no food/effects/per-stack data/remainder/bowl | system | L |
| 10 | `is_flower` not on props; bees/bee-nest roll/rabbits absent | system | L |
| 11 | No generation or bone-meal scatter; survival-unobtainable | worldgen | M |
| 12 | Potted dandelion absent (pot family) | family | M |
| 13 | Outline extents sapling-derived [verify FlowerBlock shape] | cosmetic | XS |

## 4. Plan, dependency-ordered

1. **XS data pass (one commit, whole flower family):** map
   colour per species from the Wiki list (dandelion 7; do not
   blanket-apply 7 to mushrooms without checking each),
   ignite/burn 60/100 on flower arms, `replaceable: false`
   for small flowers after tag verification (grass/fern/dead
   bush keep true). Golden dandelion gets its own verified
   map value, not a shared-arm assumption.
2. **Placement gate + pop loot (family):** sim refuses
   ground-plant placement without support (reuse
   `sapling_can_survive_on`, rename to a plant-support
   predicate); `step_ground_plant` pop drops the plant's own
   item for flowers/mushrooms (loot-roll intent channel for
   the grass seed case, per short_grass plan — replacement
   overwrite stays lootless only where replaceable is true).
3. **Dye + golden recipes:** `zc:yellow_dye` material item,
   1 dandelion → 1 dye `needs_table: false` (inventory-legal;
   pin it, sandstone over-gate precedent), golden dandelion
   8 nuggets + 1 dandelion `needs_table: true`. Dye consumers
   land with their systems (wool dyeing first — 16 wool
   colours already exist to receive it).
4. **Item compost field + composter:** `compost_chance` on
   `ItemDef` (dandelion 65), migrate leaves values to item
   rows, composter block with level states + bone meal output.
5. **Food/effect stack data, then stew:** per-stack metadata
   decision (effect id + duration), eating, bowl remainder;
   only then bowl item + stew recipe with Saturation 7 ticks.
   Mooshroom route with the mob.
6. **Flower identity + bees:** `is_flower` on props (or a
   flower descriptor for the 17 species), bee pollination/
   breeding, 5% nest roll in sapling growth, rabbit lure.
7. **Generation + bone meal:** vegetation scatter from Mojang
   feature data (dandelion+poppy pairing, jungle/savanna 2×),
   bone-meal scatter areas; flower pot family when pots land.

## 5. Test pins

- Map colour == 7 and ≠ dye colour 18 (anti-conflation pin);
  every wave-22 species map asserted against its Wiki value.
- Ignite/burn odds == 60/100; replaceable == false (placement
  into dandelion cell refused/overwrites nothing).
- Placement on stone/air refused; on grass/dirt/mud accepted;
  support removed → pops and drops exactly 1 dandelion item.
- Break by hand/any tool → 1 self; explosion → self (decay
  aside); piston push → destroyed + self-drop.
- Craft 1 dandelion → 1 yellow_dye **without** a table;
  golden recipe refuses without table, consumes exactly
  8 nuggets + 1 dandelion.
- Compost data == 65 once the field exists (not 30 — the
  leaves/short-grass clone trap); stew effect == Saturation
  7 ticks JE once food lands (not BE 0.3 s).
- No tint channel on tile 164; cross shape, opacity 0,
  hardness 0 instant break.

## 6. Owner questions

1. `--` after XS data + gate/pop + dye/golden recipes at
   family criteria (recommended), or held until vegetation
   generation gives it a survival source?
2. Wool dyeing as first dye consumer in the same wave as the
   dye item, or dye item lands inert until a dye wave?
3. Accept Wiki map/flammability/compost values now, or queue
   a Mojang data pull for the whole flower family audit?

## 7. Uncertainties flagged, not asserted

- `replaceable` tag membership for small flowers — verify
  against the tag dump before flipping the flag.
- Burn odds paired with encourage 60 (assumed 100 by
  short-grass precedent).
- Golden dandelion map colour and compost chance (shared arm
  currently assumes dandelion values for both).
- Exact `FlowerBlock` outline extents; bone-meal biome
  exclusion table; generation densities (Mojang feature data).
