# Kelp — deep analysis

Block: `minecraft:kelp` (the growing tip) with inseparable
partner `minecraft:kelp_plant` (the stalk). ZaCraftntion:
**absent entirely** — no state, item, tile, or behaviour arm
names either (`grep -ri kelp crates/` finds only the opaque
cube `zc:dried_kelp_block`, state 902, tiles 442–444).
Allocation needed, counts only, no ids claimed: **26 states
(`age` 0–25) + 1 stalk state / 1 item / 2 tiles**. The item
is shared: both blocks drop `minecraft:kelp`, and
`kelp_plant` has no item form of its own. Dump-verified
identical in 26.1 (blocks 742/743, states 15062–15088, item
258) and 1.21.11 (blocks 740/741, item 257): hardness 0,
blast 0, transparent, emission 0, `filterLight` **1**,
bounding box empty, drops the kelp item. Faithful tiles
verified in both local clones as **animated strips**:
`kelp.png` and `kelp_plant.png` are each 32×640 in f32 and
64×1280 in f64, i.e. **20 frames**, `.mcmeta`
`{"animation": {"frametime": 2}, "texture":
{"alpha_cutoff_bias": 0.1}}`. A static atlas must crop the
first frame of each; true parity wants the 20-frame sway,
which no current tile supports.

## 1. Minecraft spec (Java; Wiki semantics)

- **Identity**: a growing underwater column, two blocks
  pretending to be one plant. The top cell is `kelp`
  carrying `age`; every cell below it is `kelp_plant`
  (stateless). It is not a land plant that tolerates water:
  each cell *is* a water source for flow, swimming, breath,
  and bucket purposes (inherent water, no `waterlogged`
  bit — inventing one is a clone error, same as seagrass).
- **Static row** (both blocks): hardness **0**, blast **0**,
  instant break (0.05 s) with fist or any tool, emission 0,
  `filterLight` **1** (not seagrass's 0 `[verify]` — the
  dump says 1 for both kelp blocks), **non-flammable**,
  does not catch fire from lava, no collision, map colour
  **12 WATER** (not 7 PLANT), note instrument harp, sound
  `wet_grass` (shared with seagrass), stack 64, renewable.
  Piston push reaction Destroy `[verify]`. Not replaceable
  by placement the way short grass is `[verify]` — a block
  can be placed on top of the stalk.
- **Shape**: crossed-quad plant model, no collision;
  outline extents `[verify]` against the Mojang model
  before landing. Tip and stalk use different tiles
  (`kelp` leafier top, `kelp_plant` stem) — one tile for
  the whole column is visibly wrong.
- **Placement**: by hand only into a **water source or
  downward-flowing water** (never horizontally flowing),
  on top of a block with a **full top face**, **never on
  magma block**. Placing into downward-flowing water
  converts that cell to a source (the bubble-column
  elevator trick). Hand placement assigns a **random
  `age` 0–24** — the item does not carry age, and age 25
  is never assigned at planting. Commands can place it
  anywhere (dry kelp exists only that way / by draining).
- **Growth — the identity**:
  - Only the tip grows. On random tick, **14%** chance to
    grow one block, provided the cell above is water
    (source or flowing `[verify]` exact fluid predicate)
    and `age < 25`. Growing converts the old tip to
    `kelp_plant` and puts a new tip above with `age + 1`.
    At default random-tick speed a plant gains a block
    every ~9,752 game ticks on average.
  - **Age is a height budget, not maturity**: planted age
    0–24 + growth to 25 means natural height **2–26**
    blocks. No light or sky-access requirement at all —
    cloning wheat/sapling light gates is wrong.
  - **Bone meal**: +1 block per use (deterministic, not
    wheat's 2–5), same water-above requirement; at age 25
    or blocked above it does nothing `[verify]` consumed
    or not.
  - **Shears on the tip** set `age = 25`, permanently
    stopping growth (crop sound `block.growing_plant.crop`).
    Shears are a use action here, **not** a harvest gate:
    kelp drops itself to fist/any tool, inverse of
    seagrass's shears-only loot.
  - **Breaking any segment destroys everything above it**,
    each destroyed block dropping 1 kelp item. The new
    exposed tip (the `kelp_plant` below the break) becomes
    `kelp` with a **re-randomised age 0–24** and resumes
    growing — this is what lets cultivated kelp exceed 26
    blocks and reach the surface. Forgetting the
    re-randomisation (or leaving stalk stateless on top)
    breaks kelp farming, the block's main use.
- **Support / water loss**: removing the water from a kelp
  cell destroys the kelp (and everything above, each
  dropping an item `[verify]` drop-on-drain); in Java a
  bucket/dispenser **cannot** scoop the source a kelp
  occupies — break the kelp first. Loss of the full-top-
  face support below likewise pops the column `[verify]`
  exact predicate (sturdy face vs full cube; kelp on kelp
  is the stalk case, not support).
- **Harvest**: every segment drops **1 kelp item** to any
  tool/fist, including explosion/support-loss destruction
  `[verify]`. No XP. Items float up in water (generic item
  buoyancy, not kelp-specific).
- **Uses**: smelts to **dried kelp** (0.1 XP; dried kelp
  is food and crafts 9 → dried kelp block, whose block
  already landed here recipe-less; dried kelp block is
  fuel, 4001 ticks `[verify]`). Composter **30%**. No
  crafting recipe produces kelp. Wandering trader sells
  1 for 3 emeralds (6%).
- **Generation**: ocean biomes except warm/frozen/deep-
  frozen, near seagrass; 1⁄18 chance per chunk of a kelp
  vegetation patch `[verify]` densities/heights before a
  terrain wave claims parity. Never generates on magma.
- **Clone traps**:
  - **vs `kelp_plant`**: separate BLOCK-LIST entry, 1
    stateless state, no item, own tile; but it cannot be
    landed or studied honestly alone — growth, breaking,
    and re-ageing constantly convert tip ↔ stalk. Charge
    its state/tile to its entry, land them together.
  - **vs seagrass**: shears-only loot, no growth, opaque-
    below support, `filterLight` 0. Kelp: any-tool loot,
    column growth, full-top-face support, `filterLight` 1.
    Shared: inherent water, `wet_grass`, magma exclusion,
    map 12, compost 30%.
  - **vs sugar cane / bamboo**: dry column growers with
    age-as-counter on every segment and soil support.
    Kelp's age lives only on the tip, is randomised at
    planting and at every harvest break, and caps total
    height — copying a cane age arm gives wrong heights
    and immortal columns.
  - **vs `dried_kelp_block`**: opaque hoe cube already in
    tree; no template value beyond proving the smelt/
    craft chain's end exists.

## 2. Current ZaCraftntion behaviour

- **Absent**: no `zc:kelp`/`zc:kelp_plant` in registry,
  items, meshing tiles, render pack list, behaviour, or
  terrain; no `zc:dried_kelp` item either, so the landed
  dried kelp block is creative-only and its fuel value is
  unset `[verify]` in `zc-items`.
- **Nearest template**: cross-plant rows in
  `crates/zc-registry/src/builtin.rs` (`BlockShape::Cross`,
  cutout, hardness 0, no collision) — shape/instant-break
  right; the land-plant props (map 7, flammable 60/100,
  `SoundGroup::Grass`, soil support, seed loot) all wrong.
  No `WetGrass` sound variant exists.
- **No inherent-fluid concept**: a cell is exactly one
  state; `fluid_kind(state)` recognises only water/lava
  level states. A kelp cell today would displace its
  water, breaking flow, swimming/breath
  (`zc-physics/src/medium.rs` keys on `fluid_kind`),
  bucket rules, and lava-inflow resistance. This is the
  same shared long pole as seagrass — design once for
  seagrass/kelp/tall seagrass/sea pickle/bubble column.
- **Placement/support are land-shaped**: `zc-sim`
  interaction gates ground plants on
  `sapling_can_survive_on` (dirt family) and behaviour
  pops them lootlessly to air. Kelp needs water-in-cell +
  full-top-face-below (not magma), random age on place,
  and column pop with per-segment drops reverting cells
  to water — none expressible today.
- **Random tick exists, kelp arm doesn't**: seeded
  sampler (3/section/tick) and `random_tick` dispatch
  with grass/leaves/sapling/farmland/wheat arms; a kelp
  arm is a small addition once states exist, but it must
  do the two-cell tip→stalk conversion, and the
  break-re-ageing needs a neighbour/break hook behaviour
  doesn't currently expose for plants.
- **Use-on-block absent**: `zc:bone_meal` item exists as
  crafting ingredient only; no shears item at all
  (`ToolTag::Shears` exists, cobweb uses it). Bone-meal
  +1 and shear-crop are both inexpressible.
- **No furnace/smelting**: kelp → dried kelp, dried kelp
  food, 9 → block recipe, and block fuel all wait on
  systems; composter likewise absent (compost data field
  exists in registry, no consumer).
- **Terrain**: `Ocean` biome with water over sand/gravel
  exists, but no aquatic vegetation feature, no
  warm/frozen ocean distinction, no seagrass to generate
  near.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States | tip `age` 0–25 (26) + stalk (1) | 0 | absent; land as pair |
| Item/tile | 1 shared item, stack 64; 2 tiles, 20-frame anim, frametime 2 | none; static tiles only | absent; crop first frames interim |
| Hardness/blast | 0 / 0, instant, any tool | cross-plant template matches | row data trivial |
| Harvest | 1 item per segment, any tool; break cascades up with drops | no cascade, plant pop lootless | column break rule |
| Placement | water source/down-flow only, full top face, not magma, random age 0–24 | soil-tag gate, no water check, no random state | aquatic placement rule |
| Growth | 14% random tick, tip→stalk + new tip age+1, cap 25, no light gate | random-tick sampler exists, no kelp arm | behaviour arm + two-cell edit |
| Re-ageing | break re-randomises new tip age 0–24 | nothing | break/neighbour hook |
| Bone meal / shears | +1 block / crop tip to age 25 | bone meal inert, no shears item, no use seam | use-on-block system |
| Waterlogging | inherent source: flow/swim/bucket/lava-resistant | one state per cell | shared inherent-fluid system |
| Map/sound/filter | 12 WATER / `wet_grass` / filterLight 1 | no WetGrass group | shared field/variant |
| Uses | smelt → dried kelp (food, 9→block, fuel), compost 30% | dried block cube only, no furnace/composter | smelting + item chain |
| Generation | oceans excl. warm/frozen, near seagrass, 1⁄18 chunk patch | Ocean biome, no vegetation | terrain feature |

## 4. Plan (dependency-ordered)

1. **XS rows** (creative/placed-only, labelled): 26 + 1
   states / 1 item / 2 tiles cropped to first frame;
   `Cross` shape, hardness/blast 0, map 12,
   non-flammable, push Destroy `[verify]`,
   `filterLight` 1, drop `zc:kelp` on both; pin tests for
   row data and age-state count. Labelled partial: placed
   into water it displaces the water until step 2.
2. **Inherent-fluid convention** (shared wave, the long
   pole): state declares inherent water source so flow,
   swimming/breath, bucket refusal, meshing (plant quads
   + water), and lava-inflow resistance all see water.
   One design for seagrass/kelp/sea pickle/bubble column.
3. **Aquatic placement + support**: water source or
   downward flow in target cell (converting down-flow to
   source), full top face below, magma refused, random
   age 0–24 from seeded RNG; water/support loss pops the
   column segment-by-segment with drops, cells reverting
   per fluid rules.
4. **Growth + cascade behaviour**: random-tick arm (14%,
   water above, age < 25, tip→stalk + tip age+1 above);
   break/drain cascade destroying all above with per-
   segment drops and re-randomising the new tip's age.
   Pin tests: height distribution 2–26, cap at 25,
   cultivated column exceeds 26 after top break, no
   light gate.
5. **Use-on-block**: bone meal +1 (refused/consumed
   semantics `[verify]` at cap/blocked), shears item +
   crop-to-25 with crop sound; sneak-bypass shared with
   other use actions.
6. **Item chain**: `zc:dried_kelp` item, furnace smelt
   kelp → dried kelp (0.1 XP), 9 → dried kelp block
   recipe, block fuel value, dried kelp food; composter
   30% rides composter system.
7. **Generation**: kelp patches in Ocean (warm/frozen
   split when biomes exist), near seagrass, heights from
   random age; trader trade rides villager scope.
8. **Shared fields**: `WetGrass` sound group; animated
   tiles (20 frames, frametime 2) when atlas supports it.

## 5. Owner questions

- Land the labelled XS rows now (displacing water until
  the inherent-fluid wave), or hold kelp with seagrass
  until step 2 so it never exists in a wrong-fluid form?
- Kelp + kelp_plant + seagrass (+ tall seagrass) as one
  aquatic-plant wave on the inherent-fluid convention,
  accepting each keeps its own BLOCK-LIST entry?
- `--` criteria: recommended held until inherent water,
  placement/support rules, growth cap + break cascade +
  re-ageing, and bone-meal/shear actions all work;
  generation density, trader, tile animation, and the
  dried-kelp smelt chain arguably ride terrain/mob/
  render/furnace scope, not this block's `--` gate.
