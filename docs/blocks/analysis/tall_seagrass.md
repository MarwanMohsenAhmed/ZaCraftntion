# Tall Seagrass — deep analysis

Block: `minecraft:tall_seagrass`. ZaCraftntion: **absent
entirely** — no state, tile, or behaviour arm names it
(`grep -ri 'tall_seagrass|seagrass|kelp' crates/` finds only
the unrelated opaque cube `zc:dried_kelp_block`; the sibling
`seagrass` is likewise absent, analysed separately in
`seagrass.md`). Allocation needed, counts only, no ids
claimed: **2 states / 0 items / 2 tiles**. The zero is the
headline: tall seagrass has **no item form at all** — not in
Creative, not via `/give` — so there is no placement path to
build; it enters the world only by bonemealing `seagrass`,
by underwater bonemeal scatter, by generation, or by
`/setblock`. Faithful tiles verified present in both local
clones as **animated strips**: `tall_seagrass_top.png` and
`tall_seagrass_bottom.png` are each 32×608 in f32 and
64×1216 in f64, i.e. **19 frames** of 32×32 / 64×64, each
with a `.mcmeta` of `{"animation": {"frametime": 2}}` in
both packs. A static atlas must crop the **first frame**
(top 32 rows f32 / top 64 rows f64) of each; feeding either
whole strip to the tile loader would be rejected or
squashed. Note the frame count differs from short seagrass
(18 frames, also frametime 2) — do not share one crop/loop
constant across the pair. True parity eventually wants the
19-frame sway animation on both halves, phase-locked
`[verify]`, which no current tile supports.

## 1. Minecraft spec (Java; Wiki semantics)

- **Identity**: a non-solid, **two-block-tall** underwater
  plant, the grown form of `seagrass`. Like its sibling it
  exists **only inside water**, and both of its cells *are*
  water for flow, swimming, breath, and bucket purposes
  (see waterlogging). Renewable via bonemeal/generation.
- **2 states**: `half=lower|upper`, and nothing else — no
  `waterlogged` (the water is **inherent**, unconditional,
  in both cells), no `age`, no facing. Inventing dry states
  or a `waterlogged` pair would be a clone error. The two
  halves are one logical plant: breaking or invalidating
  either half removes both.
- **No item**: no item form, no stack size, no crafting
  recipe produces or consumes it, it cannot be composted,
  fed to turtles, or placed by a player. Pick-block
  behaviour `[verify]` (expected to yield `seagrass` or
  nothing — never a tall-seagrass item). This is the sharpest
  contrast with `tall_grass`/`large_fern`, whose items place
  both halves atomically.
- **Static row** (both halves): hardness **0**, blast
  resistance **0**, emission 0, transparent (`filterLight`
  0 `[verify]`), **non-flammable** and does not catch fire
  from lava, replaceable `[verify]` per half, piston push
  reaction Destroy `[verify]`. Breaking time is the instant
  0.05 s floor with every tool, on either half.
- **Shape**: crossed-quad plant model per half (bottom tile
  on `half=lower`, top tile on `half=upper`), **no
  collision** — players/mobs/items pass and swim through
  both cells. Outline/targeting extents are `[verify]`
  against the Mojang model before landing; the Wiki notes
  tall seagrass's hitbox is unusually size-appropriate, so
  do not assume the generic bush box or the oversized
  two-block land-plant box. It does not conduct redstone,
  support anything, or block light `[verify]`.
- **Harvest — shears-only, double drop**: shears are the
  named tool, but speed is instant regardless; the gate is
  purely the loot. **Shears → drops 2 `seagrass` items**
  (the short sibling's item — there is no tall item to
  drop). Hand, sword, pickaxe, anything else → drops
  nothing. The 2 items are the whole plant's yield, never
  2 per half / 4 total: which half's loot condition fires
  (directly breaking `upper` vs `lower`, partner-cleanup
  removal never dropping) is `[verify]` against the loot
  table before landing. Silk Touch is not an alternative
  route `[verify]`. Explosion/fire/support-loss/water-loss
  destruction likewise yields nothing `[verify]`.
- **Underwater support (all conditions, both cells)**:
  (a) **each cell holds a water source** — remove the water
  from either cell (sponge, draining, flow change) and the
  whole plant pops immediately, dropping nothing, each cell
  reverting per the fluid rules; whether flowing
  (non-source) water can host or receive either half is
  `[verify]` (bonemeal creation explicitly requires the
  water non-flowing — see below);
  (b) the block below the **lower** half is **opaque** —
  any opaque block, not a soil/dirt-tag list: sand, gravel,
  clay, stone, planks all qualify — **except magma block**,
  on which it cannot exist;
  (c) the **upper** half's support is the lower half itself
  (plus its own water); an orphaned upper half (lower
  broken/replaced) pops, and vice versa. It also breaks
  when an opaque block is moved into its hitbox (piston)
  `[verify]`. Exact sturdy-face vs opacity predicate is
  `[verify]`; do not clone the sapling soil list, which
  would reject most of the seabed.
- **Waterlogging**: inherent in both cells (above).
  Consequences that must all hold together, per cell: water
  flows out of/into the cell as from a source; a swimmer
  inside either half is in water (no air-pocket trick);
  bucket pickup `[verify]` exact Java behaviour; and **lava
  cannot flow into either cell** — seagrass is completely
  resistant to lava inflow, which is what lets lava float
  on a water column above it. A dry double-plant row placed
  by replacing the water cells breaks every one of these.
- **Map colour**: **12 WATER** — not 7 PLANT. The tall-grass
  clone gets this wrong.
- **Note-block instrument**: default (harp).
- **Sound**: dedicated `wet_grass` sound type (break/place
  volume 0.8 pitch 0.8, hit 0.25/0.5, step 0.15/1.0, fall
  0.5/0.75 `[verify]` exact values match the sibling),
  shared with seagrass and kelp. The dry `grass` type
  (Bedrock's choice) is not to clone.
- **Generation**: short and tall forms together on the floor
  of rivers, frozen rivers, non-frozen oceans, swamps, and
  mangrove swamps (plus abandoned camps `[verify]`), only
  where the water column has sky access; the tall form
  additionally needs two water cells above the floor
  `[verify]` minimum depth. Per-biome tall fraction varies
  (named features run from short-only to mostly-tall)
  `[verify]` densities before any terrain wave claims
  parity. No light requirement for survival once placed
  `[verify]`.
- **Bonemeal — it is a product, not a target**:
  1. Bonemealing a regular `seagrass` grows it into tall
     seagrass if the cell above can host the upper half
     (water); if there is insufficient space the bonemeal
     is **not consumed** (current JE; older versions wasted
     it). The conversion must be atomic: lower stays,
     upper appears, or nothing changes.
  2. Bonemealing any solid block underwater (JE; Bedrock
     restricts the substrate list — do not clone) scatters
     new seagrass on that block and surrounding blocks,
     provided **2 water blocks sit above the target and the
     lower one is non-flowing**; some of the scatter lands
     directly as tall seagrass (short/tall distribution and
     radius `[verify]`).
  3. Bonemealing tall seagrass itself does nothing further
     `[verify]` — it does not grow a third block, spread,
     or stack. It carries the `underwater_bonemeals` block
     tag for this system `[verify]`.
- **Other interactions**: no XP on mine; turtles neither
  drop nor eat it directly (their item is short seagrass);
  no composter entry (no item). Fire/lava do not ignite it
  `[verify]` lava-contact beyond inflow resistance.
- **Clone traps**:
  - **vs `seagrass`**: separate block, 1 state, 1 tile
    (18-frame strip), **has** an item (stack 64), shears
    drop **1** seagrass, turtle loot/breeding item,
    composter 30%. Landing tall seagrass without it leaves
    the shears drop with nothing to drop and bonemeal route
    1 with nothing to convert — but its state/item/tile must
    not be charged to this entry.
  - **vs kelp**: kelp is a *growing column* (`kelp` tip with
    `age` 0–25 over `kelp_plant` stalk, 20-frame strips in
    both local packs), drops itself with **any** tool/hand,
    shears only crop the tip (age→25), bonemeal adds a block
    of height, random-tick growth, smelts to dried kelp,
    and its item places/grows the column. Tall seagrass is
    a fixed two-cell plant: never grows, spreads, or stacks
    on itself, has no item, and drops only under shears.
    The only shared traits are inherent water, wet-grass
    sound, magma exclusion, and (via the short item)
    compost 30%. The existing `dried_kelp_block` cube is no
    template for either plant.
  - **vs `tall_grass`/`large_fern`**: dry-land double plants
    — item form placing both halves, soil-tag support,
    flammable 60/100, map 7 PLANT, dry `grass` sound,
    shears drop the plant's own item, seed loot without
    shears `[verify]`, pops to air. Tall seagrass is wet,
    opaque-support, non-flammable, map 12 WATER, wet-grass
    sound, no item, shears-only loot of a *different*
    block's item, pops leaving fluid semantics. Only the
    `half=lower|upper` skeleton and partner-cleanup shape
    are shared. (`tall_dry_grass` is not even two blocks —
    see its analysis; the name is a trap in both
    directions.)

## 2. Current ZaCraftntion behaviour

- **Absent**: no `zc:tall_seagrass` in `crates/zc-registry`,
  no tiles in `zc-meshing`/`zc-render` pack list, no
  behaviour or terrain arm. No seagrass, kelp, sea pickle,
  coral, or turtle exists either; the only aquatic-adjacent
  rows are `sea_lantern` (emissive cube) and
  `dried_kelp_block` (opaque cube, hoe).
- **No double-plant machinery at all**: `grep -ri
  'tall_grass|large_fern|sunflower|lilac|rose_bush|peony'`
  over `crates/` is empty — no `half` property convention,
  no partner-cell cleanup on break/pop, no atomic two-cell
  conversion. Whatever lands first (this, tall grass, large
  fern, pitcher plant) designs that skeleton; this block
  additionally needs it underwater.
- **Nearest template**: `sapling_def`/`plant_def` in
  `crates/zc-registry/src/builtin.rs` — `BlockShape::Cross`,
  cutout, hardness 0, no collision — plus the short-grass
  props arm (blast 0, map 7, `SoundGroup::Grass`, flammable,
  `PushReaction::Destroy`, replaceable, no drop). Per-cell
  shape and instant-break are right; map colour,
  flammability, sound, drop rule, and the two-cell linkage
  are all wrong or missing for tall seagrass.
- **Support system is land-shaped**: `is_ground_plant` +
  `step_ground_plant` (`zc-behavior`) pop plants whose
  below-block fails `sapling_can_survive_on` (dirt family),
  and `zc-sim` interaction refuses placement on the same
  soil list. Tall seagrass on a sand/gravel/stone seabed
  would pop instantly, nothing checks for water in either
  plant cell, and there is no orphan-half cleanup. Popping
  writes `AIR`, which is also wrong where both cells should
  revert to water.
- **No inherent-fluid concept**: a cell is exactly one state;
  `fluid_kind(state)` recognises only the water/lava level
  states. There is no way today for either plant cell to
  also be a water source for `zc-behavior` fluid flow,
  swimming/breath in `zc-sim`/`zc-physics`, bucket
  interaction, or the lava-inflow resistance. Waterlogged
  leaves/mangrove roots exist as paired states but with no
  general placement/bucket/flow convention — and tall
  seagrass must not copy that pairing anyway, since its
  water is inherent and unconditional in both halves.
- **Shears**: `ToolTag::Shears` exists (cobweb uses it with
  `requires_correct_tool`), but there is **no shears item**
  in `zc-items` and no shears-conditioned loot arm; and the
  drop target `zc:seagrass` item does not exist yet either.
  A tall-seagrass row landed today could not be harvested
  as specified by any obtainable tool.
- **Bonemeal**: `zc:bone_meal` item exists (crafting
  ingredient only); no use-on-block interaction exists for
  it anywhere in `zc-sim`/`zc-behavior`, so neither the
  seagrass→tall conversion nor the underwater scatter can
  create this block.
- **Terrain**: `zc-terrain` has an `Ocean` biome (water over
  sand/gravel floor below sea level) but no aquatic
  vegetation feature, no river/swamp/mangrove biomes, and no
  sky-access column check for placement.
- **Sound**: no `WetGrass` variant in `SoundGroup`; `Grass`
  would be the interim (wrong) clone.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States | 2 (`half=lower\|upper`), inherent water both cells | 0; no `half` convention anywhere | absent; double-plant + inherent-fluid concepts missing |
| Item | **none** — bonemeal/generation/setblock only | n/a (correctly nothing) | no placement path to build; pick-block `[verify]` |
| Tiles | top+bottom, 19-frame animated strips, frametime 2 | none; static tiles only | absent; crop first frame of each interim |
| Hardness/blast | 0 / 0, instant, both halves | cross-plant template matches | row data trivial |
| Harvest | shears-only → 2 seagrass items, else nothing | no shears item, no seagrass item, no shears loot | items + loot condition + half rule `[verify]` |
| Shape | cross quads per half, no collision, outline `[verify]` | `BlockShape::Cross` exists | extents `[verify]`; two-cell linkage missing |
| Support | water source in both cells + opaque non-magma below lower; orphan half pops | soil-tag list, no water check, pops to air, no partner cleanup | new aquatic support + partner rule |
| Waterlogging | inherent: flow/swim/bucket/lava-resistant, both cells | one state per cell, fluid = own states only | shared inherent-fluid system |
| Map/instrument/sound | 12 WATER / harp / `wet_grass` | no WetGrass group; Grass interim | shared field/variant |
| Flammability | non-flammable | short-grass arm is 60/100 | don't clone |
| Generation | rivers/oceans/swamps, sky-access column, short+tall mix | Ocean biome, no vegetation feature | terrain feature + short partner |
| Bonemeal | product of seagrass conversion + underwater scatter; itself inert `[verify]` | bone meal item, no use interaction | interaction system + short partner |

## 4. Plan (dependency-ordered)

1. **XS rows** (setblock/creative-test only, labelled):
   2 states / 0 items / 2 tiles; `Cross` shape per half,
   hardness 0, blast 0, map 12, non-flammable, replaceable
   `[verify]`, push Destroy `[verify]`, tool Shears;
   Faithful top/bottom tiles cropped to first frame in both
   packs (19-frame animation deferred and recorded); pin
   tests for row data and no-drop default. Explicitly
   labelled partial: placed into water it would displace
   both water cells until step 2 lands, and the halves
   would not clean each other up until step 3.
2. **Inherent-fluid convention** (shared wave, the long
   pole): a state can declare an inherent water-source
   fluid so fluid flow, swimming/breath, bucket, meshing
   (plant quads + water surface), and lava-inflow resistance
   all see water in the cell. Seagrass/tall seagrass/kelp/
   sea pickle/bubble column are the consumers; design once,
   apply to both halves.
3. **Aquatic support + partner rule**: lower half requires
   water source in its cell + opaque, non-magma below;
   upper requires water source + lower half below;
   neighbour updates pop the whole plant (no drop) when
   water, support, or either half is lost, reverting both
   cells per fluid rules — not the soil-tag
   `step_ground_plant` path. This is also the generic
   double-plant cleanup skeleton tall grass/large fern will
   reuse dry.
4. **Seagrass partner + shears**: short seagrass row/item
   (its own entry), craftable shears (durability `[verify]`
   scope), shears-conditioned loot: tall seagrass drops
   exactly 2 seagrass under shears, nothing otherwise
   (incl. explosion/pop `[verify]`), half-condition
   `[verify]` pinned by test so the total can never be 4.
5. **Bonemeal creation**: use-on-block interaction;
   seagrass→tall conversion atomic and not consumed without
   water above; underwater scatter (solid target, 2 water
   above with lower non-flowing, short/tall distribution
   `[verify]`); bonemealing tall itself inert `[verify]`.
6. **Generation**: aquatic vegetation feature in Ocean
   (and river/swamp biomes when they exist), sky-access
   column check, short/tall fractions `[verify]`.
7. **Shared fields**: `WetGrass` sound group; tile
   animation (19 frames, frametime 2, halves phase-locked
   `[verify]`) when the atlas gains animated tiles — note
   the 19-vs-18 frame mismatch with short seagrass.

## 5. Owner questions

- Land tall seagrass in the same wave as seagrass (shears
  drop, bonemeal conversion, and generation all need the
  partner), accepting that each keeps its own BLOCK-LIST
  entry and studied mark?
- Land the labelled XS rows now (displaces water, halves
  unlinked until steps 2–3), or hold until the
  inherent-fluid wave so it never exists in a wrong-fluid
  form?
- `--` criteria: recommended held until inherent water in
  both cells (flow/swim/lava-resistance), aquatic
  support/partner-pop rules, shears→2-seagrass loot, and
  bonemeal creation all work; generation densities and tile
  animation arguably ride terrain/render scope, not this
  block's `--` gate.
