# Seagrass — deep analysis

Block: `minecraft:seagrass`. ZaCraftntion: **absent entirely** —
no state, item, tile, recipe, or behaviour arm names it
(`grep -ri 'seagrass|kelp|underwater' crates/` finds only the
unrelated opaque cube `zc:dried_kelp_block`; `tall_seagrass` is
likewise absent and is a separate BLOCK-LIST entry). Allocation
needed, counts only, no ids claimed: **1 state / 1 item /
1 tile** for seagrass alone; its bonemeal/generation partner
`tall_seagrass` is a further **2 states / 0 items / 2 tiles**
(see clone traps). Faithful tile verified present in both
local clones as an **animated strip**: `seagrass.png` is
32×576 in f32 and 64×1152 in f64, i.e. **18 frames** of
32×32 / 64×64, with a `.mcmeta` of `{"animation":
{"frametime": 2}}` in both packs. A static atlas must crop
the **first frame** (top 32 rows f32 / top 64 rows f64);
feeding the whole strip to the tile loader would be rejected
or squashed. True parity eventually wants the 18-frame,
frametime-2 sway animation, which no current tile supports.

## 1. Minecraft spec (Java; Wiki semantics)

- **Identity**: a non-solid, one-block underwater plant. It is
  not a land plant that tolerates water: it exists **only
  inside a water source**, and its cell *is* water for flow,
  swimming, breath, and bucket purposes (see waterlogging).
  Renewable; item stack 64; no crafting recipe produces or
  consumes it.
- **1 state, no properties**: no `waterlogged`, no `age`, no
  facing. The water is **inherent**, not a state bit — there
  is no dry seagrass state to allocate, and inventing a
  `waterlogged` pair would be a clone error. (Contrast
  `tall_seagrass`: `half=lower|upper`, 2 states, also
  inherent-water, and **no item form at all**, not even in
  Creative/commands.)
- **Static row**: hardness **0**, blast resistance **0**,
  emission 0, transparent (`filterLight` 0 `[verify]`),
  **non-flammable** and does not catch fire from lava,
  replaceable (placing a block inside it deletes it, like
  short grass), piston push reaction Destroy `[verify]`.
  Breaking time is the instant 0.05 s floor with every tool.
- **Shape**: crossed-quad plant model, **no collision** —
  players/mobs/items pass and swim through it. Outline/
  targeting extents are `[verify]` against the Mojang model
  before landing (the Wiki notes tall seagrass's hitbox is
  unusually size-appropriate, so do not assume the generic
  bush box for either form). It does not conduct redstone,
  support anything, or block light `[verify]`.
- **Harvest — shears-only drop**: shears are the named tool,
  but speed is instant regardless; the gate is purely the
  loot. **Shears → drops 1 seagrass item. Hand, sword,
  pickaxe, anything else → drops nothing.** Silk Touch is
  not an alternative route `[verify]`. Explosion/fire/
  support-loss destruction likewise yields nothing `[verify]`
  — the loot table's shears condition is the whole story.
  This is the inverse clone trap of heavy core: same
  instant-break feel as short grass, but short grass's
  seed/stick loot logic must not be copied.
- **Underwater support (two conditions, both required)**:
  (a) the cell itself holds a water source — remove the
  water (sponge, draining, flow change) and the plant pops
  immediately, dropping nothing, leaving air/water as the
  fluid rules dictate; whether flowing (non-source) water
  can host or receive it is `[verify]` (bonemeal placement
  explicitly requires the lower water non-flowing);
  (b) the block below is **opaque** — any opaque block, not
  a soil/dirt-tag list: sand, gravel, clay, stone, planks
  all qualify — **except magma block**, on which it cannot
  be placed. It also breaks when an opaque block is moved
  into its hitbox (piston). Exact sturdy-face vs opacity
  predicate is `[verify]`; do not clone the sapling soil
  list, which would reject most of the seabed.
- **Waterlogging**: inherent (above). Consequences that must
  all hold together: water flows out of/into the cell as
  from a source; a swimmer inside it is in water (no breath
  refill trick — it behaves as water, not as an air pocket);
  bucket pickup `[verify]` exact Java behaviour; and
  **lava cannot flow into it** — seagrass is completely
  resistant to lava inflow, which is what lets lava float
  on a water column above seagrass. A dry cross-plant row
  placed by replacing the water cell breaks every one of
  these.
- **Map colour**: **12 WATER** — not 7 PLANT. The short-grass
  clone gets this wrong.
- **Note-block instrument**: default (harp).
- **Sound**: dedicated `wet_grass` sound type (break/place
  volume 0.8 pitch 0.8, hit 0.25/0.5, step 0.15/1.0, fall
  0.5/0.75), shared with kelp. The dry `grass` type
  (Bedrock's choice) is not to clone.
- **Generation**: short and tall forms together on the floor
  of rivers, frozen rivers, non-frozen oceans, swamps, and
  mangrove swamps (plus abandoned camps `[verify]`), only
  where the water column has sky access; generation can
  replace ice (JE) and planks as necessary `[verify]`.
  Per-biome tall fraction varies (named features run from
  short-only to mostly-tall) `[verify]` densities before
  any terrain wave claims parity. No light requirement for
  survival/growth once placed `[verify]`.
- **Bonemeal, two distinct routes**:
  1. On a regular seagrass: grows it into **tall seagrass**
     if the cell above can host the upper half (water);
     if there is insufficient space the bonemeal is **not
     consumed** (current JE; older versions wasted it).
  2. On any solid block underwater (JE; Bedrock restricts
     the substrate list — do not clone): scatters new
     seagrass (short/tall mix `[verify]` distribution and
     radius) on that block and surrounding blocks, provided
     **2 water blocks sit above the target and the lower
     one is non-flowing**. Seagrass carries the
     `underwater_bonemeals` block tag for this system.
- **Other sources/uses**: turtles drop 0–2 seagrass on death
  (Looting raises the cap); the item leads and breeds
  turtles and accelerates baby-turtle growth; composter
  accepts it at **30%** per item. No XP on mine.
- **Clone traps**:
  - **vs `tall_seagrass`**: separate block, 2 states
    (`half`), 2 tiles (`tall_seagrass_top`/`_bottom`, each
    a 19-frame strip in f32 `[verify]` f64 count), no item,
    shears drop **2** seagrass items, bonemeal target of
    this block. Landing seagrass without it leaves bonemeal
    route 1 and half of generation unimplementable — but
    its states/tiles must not be charged to this entry.
  - **vs kelp**: kelp is a *growing column* (`kelp` tip with
    `age` 0–25 over `kelp_plant` stalk), drops itself with
    **any** tool/hand, shears only crop the tip (age→25),
    bonemeal adds a block of height, random-tick growth,
    smelts to dried kelp. Seagrass never grows, spreads, or
    stacks on itself; the only shared traits are inherent
    water, wet-grass sound, magma exclusion, and compost
    30%. The existing `dried_kelp_block` cube is no template
    for either plant.
  - **vs short grass/fern**: dry, soil-tag support,
    flammable 60/100, map 7 PLANT, seed loot, pops to air.
    Seagrass is wet, opaque-support, non-flammable, map 12
    WATER, shears-only loot, pops leaving fluid semantics.

## 2. Current ZaCraftntion behaviour

- **Absent**: no `zc:seagrass` in `crates/zc-registry`,
  `zc-items`, `zc-meshing` tiles, `zc-render` pack list,
  behaviour, or terrain. No tall seagrass, kelp, sea pickle,
  coral, or turtle exists either; the only aquatic-adjacent
  rows are `sea_lantern` (emissive cube) and
  `dried_kelp_block` (opaque cube, hoe).
- **Nearest template**: `sapling_def`/`plant_def` in
  `crates/zc-registry/src/builtin.rs` — `BlockShape::Cross`,
  cutout, hardness 0, no collision — plus the short-grass
  props arm (blast 0, map 7, `SoundGroup::Grass`, flammable,
  `PushReaction::Destroy`, replaceable, no drop). Shape and
  instant-break are right; map colour, flammability, sound,
  and drop rule are all wrong for seagrass.
- **Support system is land-shaped**: `is_ground_plant` +
  `step_ground_plant` (`zc-behavior`) pop plants whose
  below-block fails `sapling_can_survive_on` (dirt family),
  and `zc-sim` interaction refuses placement on the same
  soil list. Seagrass on sand/gravel/stone seabed would pop
  instantly, and nothing checks for water in the plant's own
  cell. Popping writes `AIR`, which is also wrong where the
  cell should revert to water.
- **No inherent-fluid concept**: a cell is exactly one state;
  `fluid_kind(state)` recognises only the water/lava level
  states. There is no way today for a plant cell to also be
  a water source for `zc-behavior` fluid flow, swimming/
  breath in `zc-sim`/`zc-physics`, bucket interaction, or
  the lava-inflow resistance. Waterlogged leaves/mangrove
  roots exist as paired states but (per the heavy-core
  analysis) with no general placement/bucket/flow
  convention — and seagrass must not copy that pairing
  anyway, since its water is inherent and unconditional.
- **Shears**: `ToolTag::Shears` exists (cobweb uses it with
  `requires_correct_tool`), but there is **no shears item**
  in `zc-items` and no shears-conditioned loot arm; a
  seagrass row landed today could not be harvested as
  specified by any obtainable tool.
- **Bonemeal**: `zc:bone_meal` item exists (crafting
  ingredient only); no use-on-block interaction exists for
  it anywhere in `zc-sim`/`zc-behavior`.
- **Terrain**: `zc-terrain` has an `Ocean` biome (water over
  sand/gravel floor below sea level) but no aquatic
  vegetation feature, no river/swamp/mangrove biomes, and no
  sky-access column check for placement.
- **Sound**: no `WetGrass` variant in `SoundGroup`; `Grass`
  would be the interim (wrong) clone. Compost-chance data
  exists in the registry (sapling table) but no composter
  consumer `[verify]`.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States | 1, no properties, inherent water | 0 | absent; inherent-fluid concept missing |
| Item/tile | stack 64; 18-frame animated tile, frametime 2 | none; static tiles only | absent; crop first frame interim |
| Hardness/blast | 0 / 0, instant | cross-plant template matches | row data trivial |
| Harvest | shears-only drop, else nothing | no shears item, no shears loot | item + loot condition |
| Shape | cross quads, no collision, outline `[verify]` | `BlockShape::Cross` exists | extents `[verify]` |
| Support | water source in own cell + opaque below, not magma | soil-tag list, no water check, pops to air | new aquatic support rule |
| Waterlogging | inherent: flow/swim/bucket/lava-resistant | one state per cell, fluid = own states only | shared inherent-fluid system |
| Map/instrument/sound | 12 WATER / harp / `wet_grass` | no WetGrass group; Grass interim | shared field/variant |
| Flammability | non-flammable | short-grass arm is 60/100 | don't clone |
| Generation | rivers/oceans/swamps, sky-access column, short+tall mix | Ocean biome, no vegetation feature | terrain feature + tall partner |
| Bonemeal | → tall seagrass; underwater scatter (2 water above, lower source) | bone meal item, no use interaction | interaction system + tall partner |
| Uses | turtle loot/breeding, compost 30% | no turtles; compost data only | mob/composter scope |

## 4. Plan (dependency-ordered)

1. **XS row** (creative/placed-only, labelled): 1 state /
   1 item / 1 tile; `Cross` shape, hardness 0, blast 0,
   map 12, non-flammable, replaceable, push Destroy
   `[verify]`, tool Shears; Faithful tile cropped to first
   frame in both packs (18-frame animation deferred and
   recorded); pin tests for row data and no-drop default.
   Explicitly labelled partial: placed into water it would
   displace the water cell until step 2 lands.
2. **Inherent-fluid convention** (shared wave, the long
   pole): a state can declare an inherent water-source
   fluid so fluid flow, swimming/breath, bucket, meshing
   (plant quads + water surface), and lava-inflow resistance
   all see water in the cell. Seagrass/kelp/tall seagrass/
   sea pickle/bubble column are the consumers; design once.
3. **Aquatic support rule**: placement requires water
   source in target cell + opaque, non-magma below;
   neighbour updates pop the plant (no drop) when water or
   support is lost, reverting the cell per fluid rules —
   not the soil-tag `step_ground_plant` path.
4. **Shears item + shears-conditioned loot**: craftable
   shears, durability `[verify]` scope; seagrass drops 1
   only under shears, nothing otherwise (incl. explosion/
   pop `[verify]`).
5. **Tall seagrass partner** (its own entry): 2 states
   (`half`), 2 animated tiles cropped likewise, no item,
   shears → 2 seagrass; then bonemeal route 1
   (not consumed without space above).
6. **Bonemeal underwater scatter**: use-on-block interaction;
   solid target, 2 water above with lower non-flowing,
   short/tall distribution `[verify]`.
7. **Generation**: aquatic vegetation feature in Ocean
   (and river/swamp biomes when they exist), sky-access
   column check, short/tall fractions `[verify]`; turtle
   loot/breeding and composter 30% ride their own systems.
8. **Shared fields**: `WetGrass` sound group; tile
   animation (18 frames, frametime 2) when the atlas gains
   animated tiles.

## 5. Owner questions

- Land the labelled XS row now (displaces water until the
  inherent-fluid wave), or hold seagrass until step 2 so it
  never exists in a wrong-fluid form?
- Should seagrass + tall seagrass land as one wave (bonemeal
  route 1 and generation need the partner), accepting that
  tall seagrass's own BLOCK-LIST entry is studied separately?
- `--` criteria: recommended held until inherent water
  (flow/swim/lava-resistance), aquatic support/pop rules,
  shears-only loot, and bonemeal-to-tall all work;
  generation densities, turtle uses, and tile animation
  arguably ride terrain/mob/render scope, not this block's
  `--` gate.
