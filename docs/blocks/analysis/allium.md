# Allium — deep analysis

Block: `minecraft:allium` (Java, small flower since 1.7.2).
ZaCraftntion: **already registered** in the wave-22 flower
family — 1 state / 1 item / 1 tile allocated; every consumer
(dye, stew, bees, generation, bone-meal spread) is absent.
Allocation needed, counts only: **0 new states / 0 new items /
0 new tiles** for the block itself (`potted_allium` is a
separate BLOCK-LIST entry, not counted here; `magenta_dye`
is a consumer item, counted in the plan). Faithful tile
verified present in both local packs (`allium.png`, f32
32×32, f64 64×64, palette PNG, **no `.png.mcmeta` in either
pack** — single frame, not an animated strip, no cropping
needed).

## 1. Minecraft spec (Java, Wiki semantics)

- **Identity**: a purple-headed small flower whose value is
  entirely consumer-side: magenta dye source, the Fire
  Resistance suspicious-stew flower, and a full bee flower.
  Placed, it is an ordinary one-block flower decoration.
  Renewable (generation + bone-meal spread + trader).
- **1 state**: no block properties (no facing, age, or
  `waterlogged`); tags `#flowers` + `#small_flowers` (block
  and item) `[verify]` against dump. Cross model,
  transparent, no collision, emission 0, stack 64.
- **Static row**: hardness **0**, blast resistance **0**,
  any tool / by hand, breaks effectively instantly
  (0.05 s default breaking time), flammable JE 60
  (burn odds `[verify]` against dump — do not clone
  Bedrock's 30), does not catch fire from lava.
- **Drops**: itself, always, with any item or by hand.
  Shears and Silk Touch are irrelevant — there is no
  shears-only or silk-only drop branch to clone, and
  Fortune changes nothing. Also drops itself when washed
  away by water, broken by a piston extending/pushing into
  its cell, or popped by support loss; broken by lava it
  drops nothing. Explosion drop decay `[verify]`.
- **Support** (plantable on): grass block, dirt, coarse
  dirt, rooted dirt, farmland, podzol, mycelium, moss block,
  mud, muddy mangrove roots — the standard small-flower
  dirt-tag set, farmland included (pale moss block
  membership `[verify]` — lists differ by version). Not
  `#replaceable` (placing a block into its cell does not
  silently overwrite it; grass/short-grass behaviour is the
  wrong clone).
- **Map colour**: **7 PLANT** — not a magenta/purple dye
  colour; the purple head is the clone trap. **Note-block
  instrument**: default (harp). **Sound**: generic `grass`
  sound type (break/place pitch 0.8, hit 0.25/0.5, step
  0.15, fall 0.5/0.75).
- **Natural generation**: flower forest **and meadow**
  biomes only, on dirt/grass blocks, as part of the flower
  **gradients** (position-determined bands of one species
  shading into the next — allium sits in the gradient
  sequence, it is not uniformly scattered). Not plains,
  not generic forest. Potted alliums generate in woodland
  mansions, and 8 alliums sit in the mansion "allium room"
  chest `[verify]` loot counts against target version.
- **Bone meal — the edition trap**: Java has **no direct
  duplication** — bone-mealing an allium itself does
  nothing. Renewal is indirect: bone meal on a **grass
  block** in a flower forest or meadow sprouts flowers
  over a 15×5×15 area, and whether allium appears is
  decided by the flower gradient at that position, so it
  only multiplies inside/near an existing allium band.
  Direct flower duplication (bone meal on the flower →
  more alliums within 3 blocks, 7×7) is **Bedrock-only**,
  as is the tall-flower Java duplication clone — both are
  wrong models here.
- **Magenta dye**: 1 allium → **1 magenta dye**, shapeless,
  inventory-grid legal `[verify]` in dump. Not purple dye
  (the purple head misleads), and not 2 like lilac — the
  tall-flower yield is the clone trap.
- **Suspicious stew**: allium is the Fire Resistance
  flower — stew crafted from it (bowl + mushrooms +
  allium; exact mushroom combination rules `[verify]`,
  newer sources admit shelf mushrooms / any two of
  red/brown/shelf) grants **Fire Resistance for 3 s** on
  eating. Also feedable to a brown mooshroom, then milked
  with a bowl for the same stew. The 3 s duration is
  allium-specific data, not a stew-wide constant.
- **Bees (full flower, unlike golden dandelion)**: bees
  collect nectar from alliums (+1 honey level in hive/
  nest on return), allium item leads/breeds/grows bees,
  and it counts as the flower for the 5% bee-nest roll
  when an oak/birch/cherry sapling grows within 2 blocks
  (2–3 bees). All three halves apply.
- **Composting**: 65% chance to raise compost level by 1
  (stack average ≈5.94 bone meal) — unlike golden
  dandelion, which cannot be composted at all.
- **Trading / mob loot**: wandering trader ordinary trade,
  6% offer chance, **1 emerald** → 1, 12 in stock (not
  golden dandelion's 2 emeralds). Java endermen can pick
  up a placed allium (one-block flower holdable set) and
  drop it when killed holding it.
- **Flower pot**: placeable in a pot as the separate
  `potted_allium` block (own BLOCK-LIST line), which is
  also the mansion-generated form.

## 2. Current ZaCraftntion behaviour

- **Registry**: state 631, `sapling_def("zc:allium")` in
  `crates/zc-registry/src/builtin.rs` — Cross shape,
  Cutout, opacity 0, no collision, hardness 0,
  `ToolTag::None`. Correct for a small flower.
- **Props arm** (shared small-flower arm, merged with
  dandelion/golden dandelion/poppy/etc.): blast 0,
  map_color 7 PLANT (correct — not magenta), Grass sound,
  ignite 60 / burn 100, push `Destroy`, `spawn_surface`
  false, `replaceable` false. Drop unset → schema
  self-drop. This arm is already the right row; allium
  needs **no** species-specific props divergence.
- **Item**: `block_item("zc:allium", …)` in
  `crates/zc-items`. No recipes consume it: there is no
  `zc:magenta_dye` item at all (only yellow/red dye from
  dandelion/poppy are landed), no suspicious stew, bowl,
  or status-effect system.
- **Meshing/render**: tile 169, name in
  `crates/zc-render/src/resource_pack.rs`, Faithful 32/64
  tiles present (above), cross quads, no tint (correct —
  pre-coloured).
- **Support machinery**: `is_ground_plant(631)` true
  (range 621–642), so placement in `zc-sim` interaction
  gates on `sapling_can_survive_on` below and
  `step_ground_plant` in `zc-behavior` pops it on support
  loss. Gaps shared with the whole flower family: support
  set is only the landed dirt-family subset (rooted dirt /
  farmland / mycelium / moss join when those arms land —
  farmland and mycelium exist as blocks but are not in the
  survive set `[verify]`), and the support-loss pop drops
  **nothing** (only dead bush drops a stick) where
  Minecraft drops the flower itself.
- **Absent consumers/systems** (`grep` over `crates/`):
  no magenta dye item/recipe, no suspicious stew /
  mooshroom / bowl / Fire Resistance status effect, no
  bees/pollination/bee-nest sapling roll, no composter
  (so the 65% row is currently vacuous), no wandering
  trader/trading, no enderman block-carrying, no flower
  pot / `potted_allium`, and no flower generation at all
  in `zc-terrain` (no flower-forest/meadow biome, no
  gradient feature). `zc:bone_meal` exists as an item but
  has no use interaction — no grass-block flower spread.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States/item/tile | 1 / stack 64 / cross | 631 / block item / tile 169 | landed |
| Hardness/blast/tool | 0 / 0 / any, instant | 0 / 0 / None | landed |
| Drops | self always; shears/silk/Fortune moot; lava none | self-drop default | pop-drop missing (family-wide) |
| Support | dirt-tag set incl. farmland/moss/mycelium | landed subset, placement-gated | subset + pop loot |
| Map/instrument/sound | 7 PLANT / harp / grass | 7 / no instrument field / Grass | shared fields |
| Generation | flower forest + meadow, gradient bands; mansion potted + chest | no flower generation/biomes | worldgen system absent |
| Bone meal | Java: grass-block spread, gradient-gated, 15×5×15; no direct duplication | bone meal item, no use | interaction + gradient absent |
| Magenta dye | 1 allium → 1, shapeless | no magenta dye item | XS recipe + 1 item |
| Stew | Fire Resistance 3 s; brown mooshroom route | no stew/effects/mooshroom | consumer systems absent |
| Bees/compost | nectar + breed/lead + nest roll; compost 65% | no bees/composter | consumer systems absent |
| Trader/enderman/pot | 1 emerald, 6%, 12 stock; enderman pickup; potted form | none | consumer systems absent |

## 4. Plan (dependency-ordered, counts only)

1. **XS fixes on landed row** (0 new states/tiles;
   **1 new item** `zc:magenta_dye`): magenta-dye recipe
   (1 allium → 1, mirroring yellow/red dye, inventory
   legal); support-loss pop drops the flower (family-wide
   fix, dead-bush arm is the precedent); extend
   `sapling_can_survive_on` as rooted dirt/farmland/
   mycelium/moss arms land; pin tests: map 7,
   replaceable false, push Destroy, self-drop by hand.
2. **Flower generation + bone-meal spread** (shared wave,
   the renewal pole): flower-forest/meadow biomes with
   position-gradient flower selection (allium band in
   sequence, not uniform scatter), bone meal use on grass
   block sprouting gradient-chosen flowers over 15×5×15 —
   explicitly **no** direct-duplication branch on the
   flower itself (Bedrock/tall-flower trap). Counts: 0 new
   states/items/tiles for allium; biome/feature data only.
3. **Consumer systems as they land**, each with its trap
   pinned: suspicious stew + status effects (Fire
   Resistance **3 s** as allium's row) + brown mooshroom
   feed/milk route; bees (nectar, breed/lead, 5% nest
   roll — all three); composter table at **65%**;
   wandering-trader trade table (6% / 1 emerald / 12
   stock); enderman holdable-block set includes it;
   flower pot + `potted_allium` (separate block, own
   count); mansion loot if structures land.
4. **Shared fields**: note-block `instrument` (harp
   default), `#flowers`/`#small_flowers` tag data, if/when
   those models land.

## 5. Owner questions

- `--` criteria: recommended held until at least the
  magenta-dye recipe + one renewal path (gradient
  generation or bone-meal spread) work end-to-end; the
  placed-flower row alone is inert parity and must not be
  awarded `--` on that basis.
- Land the XS magenta-dye recipe + pop-drop fix with the
  next flower-family touch, or batch with the generation
  wave?
- Gradient fidelity: exact Java flower-gradient noise
  `[verify]`, or a ZaCraftntion-native band function with
  the same species sequence? Affects all gradient flowers,
  not just allium.
