# Cornflower — deep analysis

Block: `minecraft:cornflower`. ZaCraftntion: **already
registered** in the wave-22 flower family — 1 state / 1 item /
1 tile allocated; every consumer beyond the placed flower
(blue dye, stew, generation, bone-meal spread, bees, pot) is
absent. Allocation needed, counts only: **0 new states / 0
new items / 0 new tiles** for the block itself
(`potted_cornflower` is a separate BLOCK-LIST entry, not
counted here; `blue_dye` would be +1 item / 0 states /
0 tiles when the dye wave lands). Faithful tile verified
present in both local packs (`cornflower.png`, f32 32×32
colormap, f64 64×64 colormap, `.png.mcmeta` in both packs
is `mipmap_strategy: strict_cutout` only — single frame, not
an animated strip, no cropping needed) and already bundled
in both pack tile sets.

Dump-verified identical in 26.1 (block 169, state 2333,
drop item 242) and 1.21.11 (block 168, state 2132):
hardness 0, resistance 0, stack 64, transparent,
`emitLight` 0, `filterLight` 0, `boundingBox: empty`,
no block-state properties.

## 1. Minecraft spec (newer Java, Wiki semantics)

- **Identity**: a small blue flower whose defining trait is
  its dye: it is the renewable **blue dye** flower (the
  other blue-dye source is lapis lazuli, a mined mineral).
  Placed, it is an ordinary one-block flower decoration.
  Clone trap: it gives **blue** dye, not light blue —
  light blue dye comes from blue orchid directly, or
  blue dye + white dye mixing; "blue flower → light blue
  dye" by petal shade is wrong for cornflower and right
  for blue orchid.
- **1 state**: no block properties (no facing, age, or
  `waterlogged`); tags `#flowers` + `#small_flowers` (block
  and item). Cross model, transparent, no collision,
  emission 0, stack 64.
- **Static row**: hardness **0**, blast resistance **0**,
  any tool / by hand, breaks effectively instantly,
  flammable (ignite/burn odds `[verify]` against dump —
  do not clone Bedrock values), does not catch fire from
  lava `[verify]`.
- **Drops**: itself, always, with any item or by hand.
  Shears and Silk Touch are irrelevant — there is no
  shears-only or silk-only drop branch to clone, and
  Fortune changes nothing. Also drops itself when washed
  away by water, broken by a piston extending/pushing into
  its cell, or popped by support loss; broken by lava it
  drops nothing. Explosion drop decay `[verify]`.
- **Support** (plantable on): grass block, dirt, coarse
  dirt, rooted dirt, farmland, podzol, mycelium, moss
  block, pale moss block, mud, muddy mangrove roots — the
  standard small-flower dirt-tag set, farmland included.
  Not `#replaceable` (placing a block into its cell does
  not silently overwrite it; grass/short-grass behaviour
  is the wrong clone).
- **Map colour**: **7 PLANT** — not blue; the petal colour
  is the clone trap. **Note-block instrument**: default
  (harp). **Sound**: generic `grass` sound type (break/
  place pitch 0.8, hit 0.25/0.5, step 0.15, fall 0.5/0.75
  `[verify]` pitches against dump); no dedicated sounds.
- **Natural generation**: plains-type flower features —
  plains, sunflower plains, meadow `[verify]` exact biome
  set against the biome feature lists (flower forest
  `[verify]` — do not assume from the name). Patch
  density/count and placed-feature parameters `[verify]`;
  no chest loot, no crafting source for the flower itself.
  Wandering-trader flower trade (1 emerald, stock)
  `[verify]` before cloning any trader table row.
- **Bone-meal duplication**: using bone meal on a **grass
  block in a plains-type biome** runs the biome flower
  feature and can spawn cornflowers around it — this is
  the renewable blue-dye farm. Clone trap: this is **not**
  the tall-flower mechanic (bone meal directly on a
  sunflower/lilac/rose bush/peony duplicates that flower);
  bone meal on the cornflower itself does nothing
  `[verify]`, and bone-mealing grass in a biome whose
  flower table lacks cornflower never yields it. Per-use
  spawn counts/radius and flower weighting `[verify]`.
- **Blue dye**: 1 cornflower → 1 blue dye, shapeless /
  inventory-legal `[verify]` in dump. The dye item has
  exactly two primary sources (cornflower, lapis lazuli
  1 → 1 blue dye `[verify]`) — it must not be modelled as
  cornflower-exclusive, and cornflower must not be wired
  to light blue dye.
- **Suspicious stew**: usable as the flower ingredient,
  **Jump Boost 8 s** JE; also feedable to a brown
  mooshroom, which is then milked with a bowl to obtain
  that stew. Exact stew ingredient set `[verify]` (bowl +
  red + brown mushroom + flower; sources differ, do not
  invent). Do not clone the saturation stews (dandelion /
  blue orchid, 0.35 s) or the negative-effect stews
  (azure bluet blindness, tulip weakness) onto it.
- **Bees**: a normal bee flower — bees are attracted to
  it, pollinate it (pollen → hive/nest honey level), and
  it can be used to lead/breed bees `[verify]` breeding
  item set; it also counts as the flower for the 5%
  bee-nest roll when an oak/birch/cherry sapling grows
  within 2 blocks (2–3 bees). Contrast golden dandelion,
  where bees ignore the flower but the nest roll still
  counts it — cornflower is the ordinary both-halves-yes
  case.
- **Composter**: compostable, 65% chance `[verify]`
  (small-flower tier; contrast golden dandelion, which
  cannot be composted at all).
- **Flower pot**: placeable in a pot as the separate
  `potted_cornflower` block (own BLOCK-LIST line).
- **Clone traps summary**: blue dye, not light blue (blue
  orchid is the light-blue flower); map 7 PLANT not blue;
  bone-meal spread is grass-in-biome feature, not
  tall-flower duplication; stew effect is Jump Boost 8 s;
  dye output is 1, not 2 (tall flowers give 2); not
  `#replaceable`; no `waterlogged` state.

## 2. Current ZaCraftntion behaviour

- **Registry**: state 638, `sapling_def("zc:cornflower")`
  in `crates/zc-registry/src/builtin.rs` — Cross shape,
  Cutout, opacity 0, no collision, hardness 0,
  `ToolTag::None`. Correct for a small flower.
- **Props arm** (shared small-flower arm, merged with
  dandelion/golden dandelion/torchflower/poppy/blue
  orchid/allium/azure bluet/tulips/oxeye daisy/wither
  rose/lily of the valley): blast 0, map_color 7 PLANT
  (correct — not blue), Grass sound, ignite 60 / burn 100,
  push `Destroy`, `spawn_surface` false, `replaceable`
  false. Drop unset → schema self-drop. This arm is
  already the right row; cornflower needs **no**
  species-specific props divergence.
- **Item**: `block_item("zc:cornflower", …)` in
  `crates/zc-items`. No `zc:blue_dye` item exists (only
  `yellow_dye` from dandelion and `red_dye` from poppy
  are landed, each with its 1-flower → 1-dye recipe), so
  no dye recipe. `zc:lapis_lazuli` item exists (ore loot
  4–9) but has no blue-dye recipe either — both blue-dye
  sources are unwired.
- **Meshing/render**: tile 176, name in
  `crates/zc-render/src/resource_pack.rs`, Faithful 32/64
  tiles present and bundled (above), cross quads, no tint
  (correct — pre-coloured).
- **Support machinery**: `is_ground_plant(638)` true
  (range 621–642), so placement in `zc-sim` interaction
  gates on `sapling_can_survive_on` below and
  `step_ground_plant` in `zc-behavior` pops it on support
  loss. Gaps shared with the whole flower family: support
  set is only the landed dirt-family subset (dirt, grass
  incl. snowy, coarse dirt, podzol incl. snowy, muddy
  mangrove roots, mud — rooted dirt / farmland / mycelium
  / moss / pale moss blocks exist in the registry but are
  not in the survive set), and the support-loss pop drops
  **nothing** (only dead bush drops a stick) where
  Minecraft drops the flower itself.
- **Absent consumers/systems** (`grep` over `crates/`):
  no flower vegetation feature in terrain generation
  (`zc-terrain` `Biome` enum is Ocean/Plains/Forest/
  Desert/RockyHills and features place trees, not flower
  patches), so natural generation is absent for every
  flower, not just this one — plains exists as a biome
  but carries no flower table; `zc:bone_meal` item exists
  but only as a bone-block crafting ingredient — no
  bone-meal use-on-block system, hence no duplication;
  no blue dye item or recipe; no suspicious stew /
  mooshroom / bowl / status effects; no bees/pollination/
  bee-nest sapling roll; no composter; no wandering
  trader/trading; no flower pot / `potted_cornflower`.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States/item/tile | 1 / stack 64 / cross | 638 / block item / tile 176 | landed |
| Hardness/blast/tool | 0 / 0 / any, instant | 0 / 0 / None | landed |
| Drops | self always; shears/silk/Fortune moot; lava none | self-drop default | pop-drop missing (family-wide) |
| Support | dirt-tag set incl. farmland/moss/mycelium | landed subset, placement-gated | subset + pop loot |
| Map/instrument/sound | 7 PLANT / harp / grass | 7 / no instrument field / Grass | shared fields |
| Generation | plains-type flower features `[verify]` set | plains biome, no flower features | feature absent |
| Bone meal | grass-in-biome spawns cornflowers; on flower itself nothing `[verify]` | bone-meal item only, no use system | system absent |
| Blue dye | 1 cornflower → 1 blue dye (not light blue) | no dye item/recipe; lapis route also unwired | +1 item when dye wave lands |
| Suspicious stew | Jump Boost 8 s; brown mooshroom route | no stew/mooshroom/effects | consumer systems absent |
| Bees/compost | bee flower + nest roll; compost 65% `[verify]` | no bees/composter | traps to pin when systems land |
| Pot/trader | potted form; trader row `[verify]` | none | separate block / system absent |

## 4. Plan (dependency-ordered, counts only)

1. **XS fixes on landed row** (0 new states/items/tiles):
   support-loss pop drops the flower (family-wide fix,
   dead-bush arm is the precedent); extend
   `sapling_can_survive_on` with rooted dirt / farmland /
   mycelium / moss / pale moss (blocks already
   registered); pin tests: map 7, replaceable false, push
   Destroy, self-drop by hand.
2. **Dye wave** (+1 item `blue_dye`, 0 states / 0 tiles
   for this block): 1 cornflower → 1 blue dye recipe
   mirroring yellow/red dye, plus the lapis lazuli →
   blue dye route in the same wave so the dye is not
   cornflower-exclusive; pin the negative that cornflower
   does **not** yield light blue dye.
3. **Flower vegetation features** (shared wave, the
   identity gap): per-biome flower tables + placed
   features in terrain generation — cornflower in the
   plains-type tables `[verify]` set — then bone-meal
   use-on-grass re-running the biome flower feature,
   which is what makes cornflower (and blue dye)
   renewable; pin that bone meal on the cornflower itself
   and grass in a non-cornflower biome yield none.
4. **Consumer systems as they land**, each with its trap
   pinned: suspicious stew + brown mooshroom (Jump Boost
   8 s); bee flower data **includes** it and sapling
   bee-nest roll includes it; composter table 65%
   `[verify]`; wandering-trader row `[verify]`; flower
   pot + `potted_cornflower` (separate block, own count).
5. **Shared fields**: note-block `instrument` (harp
   default), if/when that model lands.

## 5. Owner questions

- `--` criteria: recommended held until flower generation
  + bone-meal duplication work end-to-end (the renewable
  blue-dye identity); the placed-flower row alone is
  inert parity and must not be awarded `--` on that basis.
- Land the XS pop-drop/support fixes + blue dye with the
  next flower-family touch, or batch with the vegetation
  wave? Blue dye is cheap now (recipe mirrors yellow/red)
  but survival-dead until generation lands, since the
  flower itself has no survival source yet.
