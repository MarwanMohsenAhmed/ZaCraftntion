# Red Tulip — deep analysis

Block: `minecraft:red_tulip`. ZaCraftntion: **already
registered** in the wave-22 flower family — 1 state / 1 item /
1 tile allocated; the static row is now correct, but every
consumer (dye recipe, stew, generation, bone-meal scatter,
bees, compost, pot) is absent, so in survival it is
creative/`/give`-fed only. Allocation needed, counts only:
**0 new states / 0 new items / 0 new tiles** for the block
itself (`potted_red_tulip`, BLOCK-LIST line 448, is a separate
entry, not counted here). Faithful tile verified present in
both local packs (`red_tulip.png`, f32 32×32, f64 64×64,
palette PNG, **no `.png.mcmeta` in either pack** — single
frame, not an animated strip, no cropping needed).

## 1. Minecraft spec (Java, Wiki semantics)

- **Identity**: a small flower; one of **four separate tulip
  blocks** (red / orange / white / pink), each its own block,
  item, loot table and texture — colour is **not** a block
  property, there is no `color=` state to add, and no recipe
  recolours one tulip into another. Renewable.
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
  flower, **not** 28 COLOR_RED; the petal/dye colour is the
  clone trap (wave 22 originally made exactly this error).
  **Note-block instrument**: default (harp). **Sound**:
  generic `grass` sound type.
- **Generation**: flower forest (all four tulips, placed by
  position-dependent **flower gradients** — species is a
  function of position/noise zone, not a per-patch random
  pick) and **plains** (red tulip only of the four
  `[verify]` orange/white/pink have no plains feature;
  sunflower plains and any further gradient biomes
  `[verify]` against configured-feature data — do not
  transcribe prose densities). This plains presence is red
  tulip's one generation divergence from its siblings.
  Exact patch counts/weights are Mojang configured-feature
  data, none asserted here.
- **Bone meal**: the renewable-farming path is bone meal on
  a **grass block** in a plains/flower-forest context —
  flowers may scatter over a **15×5×15** JE area (7×5×7 in
  flower forest `[verify]`), subject to the same gradient
  zones as generation, so red tulips appear only where the
  gradient selects them. **Bone meal directly on a placed
  red tulip does nothing in Java** — small flowers do not
  duplicate; only tall (two-block) flowers drop a copy, and
  the scatter-around-a-flower behaviour is Bedrock-only.
  "Bonemeal duplication" for this block therefore means the
  grass-scatter farm, never a use-on-flower copy `[verify]`
  against target version before encoding either half.
- **Red dye**: 1 red tulip → **1 red dye**, shapeless,
  inventory-grid legal (no table). Same output as poppy —
  but the siblings diverge: orange tulip → orange dye,
  white tulip → light gray dye, pink tulip → pink dye
  `[verify]` each against recipe dump; dye output is
  per-species data, never derived from the shared row.
- **Suspicious stew**: bowl + brown mushroom + red mushroom
  + red tulip → stew granting **Weakness for 7 s** (140
  ticks) `[verify]` duration, on top of the stew's base
  hunger/saturation; stack 1, eating returns the bowl,
  effect is per-stack data invisible in the tooltip. **All
  four tulips give the same Weakness stew** — the one
  consumer where the siblings truly are identical, and the
  opposite pattern from dye. Also obtainable by feeding a
  tulip to a brown mooshroom and milking with a bowl.
  Effect must not be derived from dye colour (poppy is also
  red-dye but gives Night Vision).
- **Composter**: **65%** chance to raise level by 1, the
  small-flower tier (not the 30% leaves/short-grass tier).
- **Bees**: `bee_attractive` — bees pollinate it, the item
  leads and breeds bees and grows baby bees, and it counts
  as the flower for the **5% bee-nest roll** when an
  oak/birch/cherry sapling grows within 2 blocks (2–3
  bees). No rabbit lure/breeding role (that is dandelion /
  carrot — do not clone it across the flower family).
- **Other sources**: wandering trader sells tulips
  `[verify]` price/stock/offer chance per colour against
  the current trade table; an enderman holding one drops
  it. No crafting recipe produces a tulip; no smelting,
  brewing or fuel use.
- **Flower pot**: placeable in a pot as the separate
  `potted_red_tulip` block (own BLOCK-LIST line; breaking
  the pot returns pot + tulip).
- **Clone traps vs the other tulip colours**: shared —
  static row, support, self-drop, map 7, grass sound,
  compost 65%, bee identity, Weakness stew. Divergent —
  dye output (above), generation (red in plains, siblings
  flower-forest only `[verify]`), trader offer identity,
  tile/item/state identity. Merging the four into one block
  with a colour property, or copying red's dye/generation
  rows onto the siblings, are both parity lies; the correct
  model is four registrations sharing one props arm plus
  per-species consumer rows — which is what we already have
  structurally.

## 2. Current ZaCraftntion behaviour

- **Registry**: state 633, `sapling_def("zc:red_tulip")` in
  `crates/zc-registry/src/builtin.rs`, siblings at 634
  (orange) / 635 (white) / 636 (pink) as separate
  registrations — structurally correct, no colour property.
  Cross shape, Cutout, opacity 0, no collision, hardness 0,
  `ToolTag::None`. Correct for a small flower.
- **Props arm** (shared small-flower arm, merged with
  dandelion/golden_dandelion/torchflower/poppy/etc. and all
  four tulips): blast 0, map_color 7 PLANT (correct — not
  red), Grass sound, ignite 60 / burn 100, push `Destroy`,
  `spawn_surface` false, `replaceable` false. Drop unset →
  schema self-drop. This arm is already the right row; red
  tulip needs **no** species-specific props divergence.
- **Item**: `block_item("zc:red_tulip", builtin::RED_TULIP)`
  in `crates/zc-items`, stack 64. `zc:red_dye` and
  `zc:bone_meal` items exist, but the only red-dye recipe
  is 1 poppy → 1 — **no tulip → dye recipe**, and bone meal
  has no use-on-block seam at all (material + bone-block
  uncrafting only).
- **Meshing/render**: tile 171, name in
  `crates/zc-render/src/resource_pack.rs`, Faithful 32/64
  tiles present (above), cross quads, no tint (correct —
  pre-coloured). Sibling tiles 172–174 likewise allocated.
- **Support machinery**: `is_ground_plant(633)` true (range
  621–642), so placement in `zc-sim` interaction gates on
  `sapling_can_survive_on` below and `step_ground_plant` in
  `zc-behavior` pops it on support loss. Gaps shared with
  the whole flower family: support set is only the landed
  dirt-family subset plus mud/muddy mangrove roots (rooted
  dirt / farmland / mycelium / moss / pale moss join when
  those blocks/arms land — farmland exists as a block but
  is not in the survive set `[verify]`), and the
  support-loss pop drops **nothing** (only dead bush, 623,
  drops a stick) where Minecraft drops the tulip itself.
- **Absent consumers/systems** (`grep` over `crates/` for
  the tulip family: registry/meshing/render/items hits
  only): no vegetation generation (`zc-terrain` biomes are
  Ocean/Plains/Forest/Desert/RockyHills — no flower forest,
  no flower patches or gradients in plains either), no
  bone-meal use, no suspicious stew / bowl / status effects
  / mooshroom, no composter or item-side compost field, no
  bees/pollination/bee-nest sapling roll, no wandering
  trader, no enderman, no flower pot /
  `potted_red_tulip`. No test names red tulip.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States/item/tile | 1 of 4 separate tulip blocks / stack 64 / cross | 633 (siblings 634–636) / block item / tile 171 | landed |
| Hardness/blast/tool | 0 / 0 / any, instant | 0 / 0 / None | landed |
| Drops | self always; shears/silk/Fortune moot; lava none | self-drop default | pop-drop missing (family-wide) |
| Support | dirt-tag set incl. farmland/moss/mycelium | landed subset + mud, placement-gated | subset + pop loot |
| Map/instrument/sound | 7 PLANT / harp / grass | 7 / no instrument field / Grass | shared fields |
| Generation | flower-forest gradient (all 4) + plains (red only) | no vegetation, no flower forest biome | **identity gap** — survival-unobtainable |
| Bone meal | grass scatter 15×5×15 gradient-gated; on flower: nothing (JE) | item exists, no use seam | system absent; duplication trap to pin |
| Red dye | 1 tulip → 1, shapeless, off-table; siblings differ | dye item + poppy recipe only | XS recipe missing |
| Suspicious stew | Weakness 7 s, all 4 tulips; mooshroom route | no food/effects/bowl | system absent |
| Compost/bees | 65%; pollinate/breed/lead, 5% nest roll | no composter/bees, no flower field on props | traps to pin when systems land |
| Trader/pot | wandering-trader tulips; `potted_red_tulip` | none | consumer systems absent |

## 4. Plan (dependency-ordered, counts only)

1. **XS fixes on landed row** (0 new states/items/tiles):
   red-dye recipe (1 red tulip → 1 `zc:red_dye`,
   `needs_table: false`, mirroring poppy; sibling dye
   recipes are their own species rows, not this one);
   support-loss pop drops the flower (family-wide fix,
   dead-bush arm is the precedent); extend
   `sapling_can_survive_on` as rooted dirt/farmland/
   mycelium/moss arms land; pin tests: map 7 ≠ 28,
   replaceable false, push Destroy, self-drop by hand,
   four tulips are four states (no colour property).
2. **Vegetation generation** (shared wave, the long pole
   for survival obtainability): flower patches with
   gradient species selection in plains (red tulip zones)
   and a flower-forest biome (all four tulips), parameters
   from Mojang configured-feature data `[verify]`, never
   prose densities; bone-meal grass scatter reusing the
   same biome/gradient table at 15×5×15, with the explicit
   negative pinned — bone meal on the tulip itself does
   nothing in Java.
3. **Consumer systems as they land**, each with its trap
   pinned: item-side compost field (65, small-flower tier)
   + composter; `is_flower`/bee data on props (pollinate,
   lead/breed, 5% nest roll; no rabbit role); suspicious
   stew + per-stack effect data + bowl remainder +
   brown mooshroom (Weakness 7 s for **all four** tulips,
   unlike dye); wandering-trader trade table `[verify]`;
   flower pot + `potted_red_tulip` (separate block, own
   count).
4. **Shared fields**: note-block `instrument` (harp
   default), tag membership (`bee_attractive`,
   `enderman_holdable`, etc.) if/when a tag model lands.

## 5. Owner questions

- `--` criteria: recommended held until at least the
  red-dye recipe + pop-drop fix land and generation gives
  it a survival source (plains gradient is the cheapest
  first slice — no new biome needed); the placed-flower
  row alone is inert parity and must not be awarded `--`
  on that basis.
- Land the XS dye recipe + pop-drop fix with the next
  flower-family touch, or batch all four tulip dye recipes
  together (orange/light-gray/pink dye items may not exist
  yet — counts then change)?
- Plains-only generation first (red tulip obtainable,
  siblings still creative-fed), or wait for the full
  flower-forest biome wave so all four arrive together?
