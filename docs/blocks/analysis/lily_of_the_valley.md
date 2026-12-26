# Lily of the Valley — deep analysis

Block: `minecraft:lily_of_the_valley`. ZaCraftntion: **already
registered** in the wave-22 flower family — 1 state / 1 item /
1 tile allocated; the static row is correct, but every
consumer (white-dye recipe, suspicious stew, generation,
bone-meal scatter, bees, compost, pot) is absent, so in
survival it is creative/`/give`-fed only. Allocation needed,
counts only: **0 new states / 0 new items / 0 new tiles** for
the block itself (`potted_lily_of_the_valley`, BLOCK-LIST
line 454, is a separate entry, not counted here; the white
dye item its recipe needs does not exist yet — see §2).
Faithful tile verified present in both local packs and both
bundled packs (`lily_of_the_valley.png`, f32 32×32, f64
64×64, palette PNG; the `.png.mcmeta` in both clones is
`mipmap_strategy: strict_cutout` only — **not** an animated
strip, no cropping needed).

Dump-verified identical in 26.1 (block 171, state 2335) and
1.21.11 (block 170, state 2134): hardness 0, resistance 0,
stack 64, transparent, emitLight 0, filterLight 0,
boundingBox empty, no block properties, drops itself.

## 1. Minecraft spec (Java, Wiki semantics)

- **Identity**: a small flower, its own block/item/loot
  table/texture — colour is **not** a block property, there
  is no `color=` state, and no recipe recolours another
  flower into it. Renewable. It is the **white-dye flower**
  and the **poison-stew flower**; those two consumers are
  its identity beyond the shared small-flower row.
- **1 state**: no block properties (no facing, age, or
  `waterlogged`); tags `#flowers` + `#small_flowers` +
  `#bee_attractive` (block and item), and via the family
  `enderman_holdable` / `sword_efficient` /
  `replaceable_by_trees` `[verify]` against tag dump. Cross
  model, transparent, no collision, emission 0, stack 64,
  pre-coloured texture, **no biome tint**. Not
  `#replaceable` (placing a block into its cell does not
  silently overwrite it; short-grass behaviour is the wrong
  clone); `replaceable_by_trees` only lets tree features
  overwrite it during generation.
- **Static row**: hardness **0**, blast resistance **0**,
  any tool / by hand, breaks effectively instantly (0.05 s),
  flammable JE 60 (burn odds `[verify]` against dump — do
  not clone Bedrock's 30), does not catch fire from lava
  `[verify]`.
- **Drops**: itself, always, with any item or by hand.
  Shears, Silk Touch and Fortune change nothing — there is
  no shears-only or silk-only branch to clone. Also drops
  itself when washed away by water, destroyed by a piston
  extending/pushing into its cell (push reaction Destroy),
  or popped by support loss; broken by lava it drops
  nothing `[verify]`. Explosion drop subject to the usual
  explosion decay `[verify]`.
- **Support** (plantable on): grass block, dirt, coarse
  dirt, rooted dirt, farmland, podzol, mycelium, moss block,
  pale moss block `[verify]`, mud, muddy mangrove roots —
  the standard small-flower dirt-tag set, farmland included.
  Not sand/gravel/stone/leaves/"any full-cube top": soil
  identity is the rule. Placement on anything else is
  refused, not placed-then-popped.
- **Map colour**: **7 PLANT** — green, shared by every small
  flower, **not** white; the white petals / white dye are
  the clone trap (wave 22 originally made exactly this
  error on the family). **Note-block instrument**: default
  (harp). **Sound**: generic `grass` sound type.
- **Generation**: flower forest (position-dependent
  **flower gradients** — species is a function of
  position/noise zone, not a per-patch random pick) **plus
  birch forest, old-growth birch forest and dark forest**
  patches `[verify]` against configured-feature data — this
  wider biome set is lily's generation divergence from the
  tulips (flower-forest only, red also plains): a
  birch/dark-forest vegetation wave makes lily obtainable
  even before flower-forest gradients exist, while a
  plains-first wave never does. Exact patch counts/weights
  are Mojang configured-feature data, none asserted here.
- **Bone meal**: the renewable-farming path is bone meal on
  a **grass block** in a biome whose flower feature includes
  lily — flowers scatter over a 7×5×7 JE area in flower
  forest `[verify]` (15×5×15 is the plains figure), subject
  to the same gradient zones as generation there. **Bone
  meal directly on a placed lily of the valley does nothing
  in Java** — small flowers do not duplicate; only tall
  (two-block) flowers drop a copy, and the
  scatter-around-a-flower behaviour is Bedrock-only.
  "Bonemeal duplication" for this block therefore means the
  grass-scatter farm, never a use-on-flower copy `[verify]`
  against target version before encoding either half.
- **White dye**: 1 lily of the valley → **1 white dye**,
  shapeless, inventory-grid legal (no table). The output is
  **white, not light gray** — light gray dye comes from
  white tulip / azure bluet / oxeye daisy, and deriving
  "white flower → light gray" from the tulip row is the
  trap; lily and bone meal are the two white-dye sources.
  Dye output is per-species data, never derived from the
  shared row or petal colour name alone.
- **Suspicious stew**: bowl + brown mushroom + red mushroom
  + lily of the valley → stew granting **Poison for 12 s**
  (240 ticks) `[verify]` duration, on top of the stew's
  base hunger/saturation; stack 1, eating returns the bowl,
  effect is per-stack data invisible in the tooltip. This
  is the **only poison stew** — tulips give Weakness,
  wither rose gives Wither; effect must not be cloned
  across the flower family. Also obtainable by feeding a
  lily to a brown mooshroom and milking with a bowl.
- **Composter**: **65%** chance to raise level by 1, the
  small-flower tier (not the 30% leaves/short-grass tier).
- **Bees**: `bee_attractive` — bees pollinate it, the item
  leads and breeds bees and grows baby bees, and it counts
  as the flower for the **5% bee-nest roll** when an
  oak/birch/cherry sapling grows within 2 blocks (2–3
  bees). No rabbit lure/breeding role (that is dandelion /
  carrot — do not clone it across the flower family).
- **Other sources**: wandering trader sells lily of the
  valley `[verify]` price/stock/offer chance against the
  current trade table; an enderman holding one drops it.
  No crafting recipe produces it; no smelting, brewing or
  fuel use.
- **Flower pot**: placeable in a pot as the separate
  `potted_lily_of_the_valley` block (own BLOCK-LIST line;
  breaking the pot returns pot + flower; dump drops confirm
  pot + lily).
- **Clone traps vs sibling small flowers**: shared —
  static row, support, self-drop, map 7, grass sound,
  compost 65%, bee identity. Divergent — dye output
  (**white**, above; the white-tulip/azure-bluet light-gray
  row must not be copied here), stew effect (**Poison
  12 s**, unique), generation biome set (birch/dark forest
  in addition to flower forest), trader offer identity,
  tile/item/state identity. The correct model is separate
  registrations sharing one props arm plus per-species
  consumer rows — which is what we already have
  structurally.

## 2. Current ZaCraftntion behaviour

- **Registry**: state 640, `sapling_def("zc:lily_of_the_valley")`
  in `crates/zc-registry/src/builtin.rs`, between wither
  rose (639) and brown mushroom (641) as a separate
  registration — structurally correct, no colour property.
  Cross shape, Cutout, opacity 0, no collision, hardness 0,
  `ToolTag::None`. Correct for a small flower.
- **Props arm** (shared small-flower arm, merged with
  dandelion/golden_dandelion/torchflower/poppy/tulips/etc.
  and wither rose): blast 0, map_color 7 PLANT (correct —
  not white), Grass sound, ignite 60 / burn 100, push
  `Destroy`, `spawn_surface` false, `replaceable` false.
  Drop unset → schema self-drop. This arm is already the
  right row; lily needs **no** species-specific props
  divergence.
- **Item**: `block_item("zc:lily_of_the_valley",
  builtin::LILY_OF_THE_VALLEY)` in `crates/zc-items`, stack
  64. Only `zc:yellow_dye` and `zc:red_dye` items exist —
  **no `zc:white_dye` item and no lily → dye recipe** (the
  only dye recipes are dandelion → yellow and poppy →
  red), so lily's dye recipe is blocked on a new material
  item; bone meal → white dye would share that item.
  `zc:bone_meal` exists but has no use-on-block seam at all
  (material + bone-block uncrafting only).
- **Meshing/render**: tile 178, name in
  `crates/zc-render/src/resource_pack.rs`, Faithful 32/64
  tiles present in both bundled packs (above), cross
  quads, no tint (correct — pre-coloured).
- **Support machinery**: `is_ground_plant(640)` true (range
  621–642), so placement in `zc-sim` interaction gates on
  `sapling_can_survive_on` below and `step_ground_plant` in
  `zc-behavior` pops it on support loss. Gaps shared with
  the whole flower family: support set is only the landed
  dirt-family subset plus mud/muddy mangrove roots (rooted
  dirt / farmland / mycelium / moss / pale moss are landed
  blocks but not in the survive set `[verify]`), and the
  support-loss pop drops **nothing** (only dead bush, 623,
  drops a stick) where Minecraft drops the flower itself.
- **Absent consumers/systems** (`grep` over `crates/` for
  `lily_of_the_valley`: registry/meshing/render/items hits
  only): no vegetation generation (`zc-terrain` biomes are
  Ocean/Plains/Forest/Desert/RockyHills — no flower forest,
  birch forest or dark forest, no flower patches or
  gradients anywhere), no bone-meal use, no suspicious
  stew / bowl / status effects / mooshroom, no composter
  or item-side compost field (the only `compost` field is
  on the leaves descriptor), no bees/pollination/bee-nest
  sapling roll (leaves-descriptor `is_flower` covers
  cherry/flowering azalea only), no wandering trader, no
  enderman, no flower pot / `potted_lily_of_the_valley`.
  No test names lily of the valley.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States/item/tile | 1 small-flower block / stack 64 / cross | 640 / block item / tile 178 | landed |
| Hardness/blast/tool | 0 / 0 / any, instant | 0 / 0 / None | landed |
| Drops | self always; shears/silk/Fortune moot; lava none | self-drop default | pop-drop missing (family-wide) |
| Support | dirt-tag set incl. farmland/moss/mycelium | landed subset + mud, placement-gated | subset + pop loot |
| Map/instrument/sound | 7 PLANT / harp / grass | 7 / no instrument field / Grass | shared fields |
| Generation | flower-forest gradient + birch/old-growth birch/dark forest | no vegetation, none of those biomes | **identity gap** — survival-unobtainable; plains-first wave won't fix it |
| Bone meal | grass scatter, biome/gradient-gated; on flower: nothing (JE) | item exists, no use seam | system absent; duplication trap to pin |
| White dye | 1 lily → 1, shapeless, off-table; **not light gray** | no white dye item, no recipe | XS item + recipe missing |
| Suspicious stew | Poison 12 s, unique; mooshroom route | no food/effects/bowl | system absent |
| Compost/bees | 65%; pollinate/breed/lead, 5% nest roll | no composter/bees, no flower field on props | traps to pin when systems land |
| Trader/pot | wandering-trader lily; `potted_lily_of_the_valley` | none | consumer systems absent |

## 4. Plan (dependency-ordered, counts only)

1. **XS fixes on landed row** (0 new states/tiles; +1 item
   only if the dye lands here): `zc:white_dye` material
   item + recipe (1 lily → 1, `needs_table: false`,
   mirroring poppy → red; bone meal → white dye then
   shares the item — its own recipe row, not this one; do
   **not** wire lily to light gray); support-loss pop
   drops the flower (family-wide fix, dead-bush arm is the
   precedent); extend `sapling_can_survive_on` with the
   landed rooted dirt/farmland/mycelium/moss/pale moss
   arms; pin tests: map 7 ≠ white, replaceable false, push
   Destroy, self-drop by hand.
2. **Use-on-block seam + bone meal** (shared): bone meal
   on grass scatters biome-appropriate flowers (lily only
   where its feature/gradient selects it); bone meal on
   the flower itself is a pinned no-op in Java.
3. **Vegetation generation** (shared): flower patches +
   flower-forest gradients, and birch/old-growth
   birch/dark-forest biomes with their flower features —
   the step that makes lily survival-obtainable; exact
   counts/weights from Mojang configured-feature data,
   not invented.
4. **Consumers as their systems land**: suspicious stew
   (Poison 12 s per-stack effect + bowl return + brown
   mooshroom route), composter 65% (item-side compost
   field), bees (`bee_attractive` identity on props/item,
   pollination, breed/lead, 5% nest roll), wandering
   trader offer, flower pot (`potted_lily_of_the_valley`
   as its own entry), enderman holdable, note-block
   instrument field (harp).

`--` recommended held until generation (or bone-meal
scatter in a lily biome) + white-dye recipe + pop-drop
land, with stew/compost/bees/trader/pot as named deferrals
— or stricter, held for the full consumer set; owner
question recorded on which `--` criteria apply to the
small-flower family, since the static row alone has been
correct since wave 22.
