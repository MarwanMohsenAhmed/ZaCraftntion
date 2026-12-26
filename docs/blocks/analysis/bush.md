# Bush — deep analysis

Block: `minecraft:bush` → ZaCraftntion `zc:bush`, already
registered (landed with the wave-21 ground-plant family):
**1 state / 1 item / 1 tile**, no new allocation needed.
Faithful tile verified present in both local clones
(`bush.png`, f32 32×32 RGBA, f64 64×64; no `.mcmeta` in
either pack — single frame, not an animated strip, no
cropping needed). Sources: Minecraft Wiki `Bush` (semantics
below); dump ids not re-verified this pass `[verify]`.

## 1. Minecraft spec (Java)

- **Identity**: non-solid decorative plant (1.21.5 "Spring to
  Life"), biome-tinted to match the **grass** colour of its
  location (plains `#91BD59`), not the foliage/leaves colour.
  Renewable. Not pottable. Bedrock snowlogging is not to clone.
- **1 state**: no properties — no `waterlogged` (JE: fluid
  flow breaks it), no age/stage, no facing. Do not clone
  sweet-berry-bush stages or azalea variants into it.
- **Static row**: hardness **0.0**, blast **0.0**, stack 64,
  emission 0, transparent (`filterLight` 0 `[verify]`),
  flammable, catches fire from lava, map colour **7 PLANT**,
  note-block instrument default (harp), sound type `grass`
  (break/place pitch 0.8, hit 0.25/0.5, step 0.15/1.0,
  fall 0.5/0.75).
- **Shape**: cross plant — two diagonal quads, cutout,
  no collision, replaceable (also `replaceable_by_trees` /
  `replaceable_by_mushrooms` `[verify]` tag contents),
  piston push reaction **destroy** (with loot), does not
  suffocate/conduct/support. Outline extents `[verify]`
  against the model before pinning; ours is sapling-derived.
- **Harvest/drops — the identity**: instant-break (0.05 s)
  with anything, but drops **itself only with shears or any
  Silk Touch item**; hand/any other tool drops **nothing**
  (no sticks, no seeds). Fortune irrelevant `[verify]`.
  Support-loss pop and fluid wash-away pay the same loot
  rule `[verify]` (no shears context → nothing).
- **Support/placement**: vegetation soil set — grass block,
  dirt, coarse dirt, podzol, rooted dirt, farmland, mud,
  muddy mangrove roots, moss block, pale moss block,
  mycelium `[verify exact tag]`; **not** sand/red sand/
  terracotta (that extension is dead_bush-only), not stone/
  gravel/any-solid-top. Unsupported placement refused;
  neighbour update with support gone pops it. No light
  requirement `[verify]`.
- **Interactions**: bone meal on a bush attempts to grow
  another bush on a neighbouring block (spread/duplication —
  renewable loop; exact attempt count/area `[verify]`, cf.
  short-grass scatter). Composter: **30%** per bush.
  No recipe, not fuel `[verify]`, no XP.
- **Generation**: small patches on river/frozen-river shores
  and in birch forest, old-growth birch forest, forest,
  plains, windswept hills/gravelly hills/forest; also in
  abandoned camps (birch/flower forest, forest) `[verify]`
  densities/placed-feature ids before terrain work.
- **Clone traps**:
  - vs `dead_bush`: untinted brown, map 13 WOOD, sand-family
    support, 0–2 sticks without shears, shears-only self-drop
    (Silk Touch does **not** self-drop it), fuel 100 ticks,
    not compostable, not bone-mealable, not renewable.
    Bush is the opposite on nearly every axis.
  - vs `short_grass`: same grass tint/map 7/sound/support
    family, but short grass pays 12.5% wheat seeds without
    shears and bone meal grows it into tall grass / scatters
    grass; bush pays nothing without shears/Silk and bone
    meal spreads more bush. Do not sweep bush into the
    seed-loot arm.
  - vs `firefly_bush`: emissive, different generation; bush
    emission is 0.

## 2. Current ZaCraftntion behaviour

- **Registered**: `sapling_def("zc:bush")` in
  `crates/zc-registry/src/builtin.rs` — `BlockShape::Cross`,
  cutout, opacity/emission 0, hardness 0, no collision,
  `ToolTag::None`. Shared five-plant props arm
  (short_grass/fern/dead_bush/bush/short_dry_grass): blast
  0, map **7** (correct; dead_bush 13, short_dry_grass 18
  split out), `SoundGroup::Grass`, ignite 60 / burn 100,
  push Destroy, `spawn_surface=false`, `replaceable=true`,
  `drop=None`.
- **Item/tile**: `block_item("zc:bush", …)` in zc-items
  (stack 64, correctly **not** fuel — dead_bush's 100-tick
  fuel arm does not sweep it); tile in zc-meshing `tiles.rs`
  + `resource_pack.rs` name list (Faithful 32/64).
- **Tint bug**: `tint_for_face` routes bush to
  `TintChannel::Foliage` (leaves colour, plains `#77AB2F`)
  while short_grass/fern correctly take `TintChannel::Grass`.
  Minecraft bush matches grass (`#91BD59` plains) — bush
  renders a visibly different green from its own ground.
  XS fix: move bush into the Grass arm.
- **Loot**: no `zc:bush` arm in `resolve_loot` and
  `props.drop=None`, so it drops nothing with every held
  item — correct for hand/tools, wrong for shears/Silk
  Touch, and **no shears item or enchantment context exists**
  in the tree (`grep shears crates/` hits only a cobweb
  comment), so the item is survival-unobtainable today.
- **Support**: covered by the ground-plant machinery —
  `is_ground_plant` range, placement gate in zc-sim
  `try_place` (dry sand extension correctly limited to
  dead_bush/short_dry_grass), support-pop in zc-behavior
  `step_ground_plant` (pop loot only for dead_bush stick;
  bush pop drops nothing — matches MC absent shears).
  Predicate `sapling_can_survive_on` = dirt, grass block
  (+snowy), coarse dirt, podzol (+snowy), muddy mangrove
  roots, mud — **missing farmland, moss block, pale moss
  block, mycelium, rooted dirt** `[verify which exist in
  registry]`; shared with saplings/short_grass, fix once
  for the family, not per-block.
- **Missing systems**: no terrain vegetation scatter (bush
  generates nowhere; no river-shore/forest patch feature),
  no bone-meal use interaction (item exists as material
  only), no composter (30% unrecorded anywhere), no
  `instrument` field (harp default is the safe interim).

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States/item/tile | 1 / stack 64 / cross tile | 1 / 1 / 1 Faithful | done |
| Hardness/blast/map/sound | 0 / 0 / 7 PLANT / grass | 0 / 0 / 7 / Grass | done |
| Shape/push/replaceable | cross, destroy, replaceable | Cross, Destroy, replaceable | done (extents `[verify]`) |
| Tint | biome **grass** colour | Foliage channel | **bug, XS** |
| Drops | self only shears/Silk, else nothing | nothing always; no shears/enchants | survival-unobtainable |
| Support | vegetation soil set incl. farmland/moss/mycelium | subset predicate, gate+pop exist | shared family gap |
| Bone meal | spreads to neighbour | no use interaction | system |
| Composter | 30% | no composter | system |
| Generation | river shores + forest/plains/windswept patches, camps | none | terrain feature |

## 4. Plan (dependency-ordered)

1. **XS tint fix**: bush → `TintChannel::Grass` alongside
   short_grass/fern; pin test (bush tint == short_grass
   tint, != leaves foliage).
2. **Support predicate completion** (family wave): add
   farmland/moss/pale-moss/mycelium/rooted-dirt states that
   exist `[verify]` to the vegetation support set; pin
   bush-on-sand refused (dead_bush contrast) and
   bush-on-farmland/moss accepted.
3. **Shears + loot context**: shears item (and later Silk
   Touch enchantment context in `resolve_loot`); bush arm:
   shears-or-silk → self, else nothing; pin the dead_bush
   asymmetry (silk self-drops bush, not dead_bush) and
   short_grass seed arm exclusion.
4. **Bone-meal spread + composter entry (30%)** when those
   systems land; record bush in both tables explicitly,
   dead_bush excluded from both.
5. **Generation**: vegetation patch feature for
   river-shore/forest/plains/windswept biomes `[verify]`
   densities; abandoned camps are structure scope.

## 5. Owner questions

- `--` criteria: recommended held until tint fix + support
  set + shears self-drop land (item obtainable in survival);
  generation/bone-meal/composter as recorded system
  deferrals, or held for generation since patches are this
  block's survival identity (same call as short_grass Q1).
