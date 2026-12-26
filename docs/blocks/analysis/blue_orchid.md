# Blue Orchid — deep analysis

Block: `minecraft:blue_orchid`. ZaCraftntion: **already
registered** in the wave-22 flower family — 1 state / 1 item /
1 tile allocated; every consumer beyond the placed flower
(dye, stew, generation, bone-meal spread, bees, pot) is
absent. Allocation needed, counts only: **0 new states / 0
new items / 0 new tiles** for the block itself
(`potted_blue_orchid` is a separate BLOCK-LIST entry, not
counted here; `light_blue_dye` would be +1 item / 0 states /
0 tiles when the dye wave lands). Faithful tile verified
present in both local packs (`blue_orchid.png`, f32 32×32
RGBA, f64 64×64 colormap, **no `.png.mcmeta` in either
pack** — single frame, not an animated strip, no cropping
needed).

## 1. Minecraft spec (newer Java, Wiki semantics)

- **Identity**: a small blue flower whose defining trait is
  *where it comes from*, not how it behaves placed: it is
  the swamp flower. Placed, it is an ordinary one-block
  flower decoration; renewable only through swamp
  bone-meal flower generation.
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
  **Generation being swamp-only does not restrict
  placement**: it can be planted on dirt anywhere. Not
  `#replaceable` (placing a block into its cell does not
  silently overwrite it; grass/short-grass behaviour is
  the wrong clone).
- **Map colour**: **7 PLANT** — not light blue; the petal
  colour is the clone trap. **Note-block instrument**:
  default (harp). **Sound**: generic `grass` sound type
  (break/place pitch 0.8, hit 0.25/0.5, step 0.15, fall
  0.5/0.75 `[verify]` pitches against dump); no dedicated
  sounds.
- **Natural generation — swamp only**: generates as part
  of the swamp flower feature and nowhere else in the
  Overworld (whether mangrove swamp is included
  `[verify]` against the biome feature list — do not
  assume). Patch density/count and the exact placed
  feature parameters `[verify]`; no chest loot, no
  crafting source for the flower itself. Wandering-trader
  flower trade (1 emerald, stock) `[verify]` before
  cloning any trader table row.
- **Bone-meal duplication (swamp)**: using bone meal on a
  **grass block in a swamp** runs the biome flower feature
  and can spawn blue orchids around it — this is the
  renewable farm. Clone trap: this is **not** the
  tall-flower mechanic (bone meal directly on a sunflower/
  lilac/rose bush/peony duplicates that flower); bone meal
  on the blue orchid itself does nothing `[verify]`, and
  bone-mealing grass outside a swamp never yields it.
  Per-use spawn counts/radius and the swamp flower
  weighting vs other swamp flowers `[verify]`.
- **Light blue dye**: 1 blue orchid → 1 light blue dye,
  shapeless / inventory-legal `[verify]` in dump. It is
  one of several light-blue-dye sources (lapis + white
  dye, cornflower + white dye `[verify]` set) — the dye
  item must not be modelled as blue-orchid-exclusive.
- **Suspicious stew**: usable as the flower ingredient,
  **Saturation 0.35 s** JE (identical effect to dandelion
  / golden dandelion stew); also feedable to a brown
  mooshroom, which is then milked with a bowl to obtain
  that stew. Exact stew ingredient set `[verify]` (bowl +
  red + brown mushroom + flower; sources differ, do not
  invent). Effect duration is near-instant — saturation
  amount, not a long buff; do not clone the
  regeneration/night-vision stew durations onto it.
- **Bees**: a normal bee flower — bees are attracted to
  it, pollinate it (pollen → hive/nest honey level), and
  it can be used to lead/breed bees `[verify]` breeding
  item set; it also counts as the flower for the 5%
  bee-nest roll when an oak/birch/cherry sapling grows
  within 2 blocks (2–3 bees). Contrast golden dandelion,
  where bees ignore the flower but the nest roll still
  counts it — blue orchid is the ordinary both-halves-yes
  case.
- **Composter**: compostable, 65% chance `[verify]`
  (small-flower tier; contrast golden dandelion, which
  cannot be composted at all).
- **Flower pot**: placeable in a pot as the separate
  `potted_blue_orchid` block (own BLOCK-LIST line).
- **Clone traps summary**: map 7 PLANT not light blue;
  swamp-only generation ≠ swamp-only placement; bone-meal
  spread is grass-in-swamp feature, not tall-flower
  duplication; stew effect is saturation 0.35 s, same as
  dandelion; dye output is 1, not 2 (tall flowers give 2);
  not `#replaceable`; no `waterlogged` state despite the
  swamp habitat.

## 2. Current ZaCraftntion behaviour

- **Registry**: state 630, `sapling_def("zc:blue_orchid")`
  in `crates/zc-registry/src/builtin.rs` — Cross shape,
  Cutout, opacity 0, no collision, hardness 0,
  `ToolTag::None`. Correct for a small flower.
- **Props arm** (shared small-flower arm, merged with
  dandelion/golden dandelion/torchflower/poppy/etc.): blast
  0, map_color 7 PLANT (correct — not light blue), Grass
  sound, ignite 60 / burn 100, push `Destroy`,
  `spawn_surface` false, `replaceable` false. Drop unset →
  schema self-drop. This arm is already the right row;
  blue orchid needs **no** species-specific props
  divergence.
- **Item**: `block_item("zc:blue_orchid", …)` in
  `crates/zc-items`. No `zc:light_blue_dye` item exists
  (only `yellow_dye` from dandelion and `red_dye` from
  poppy are landed), so no dye recipe.
- **Meshing/render**: tile 168, name in
  `crates/zc-render/src/resource_pack.rs`, Faithful 32/64
  tiles present (above), cross quads, no tint (correct —
  pre-coloured).
- **Support machinery**: `is_ground_plant(630)` true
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
  no swamp biome at all (`zc-terrain` `Biome` enum is
  Ocean/Plains/Forest/Desert/RockyHills) and no flower
  vegetation feature in terrain generation, so natural
  generation is absent for every flower, not just this
  one; `zc:bone_meal` item exists but only as a bone-block
  crafting ingredient — no bone-meal use-on-block system,
  hence no swamp duplication; no light-blue dye item or
  recipe; no suspicious stew / mooshroom / bowl / status
  effects; no bees/pollination/bee-nest sapling roll; no
  composter; no wandering trader/trading; no flower pot /
  `potted_blue_orchid`.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States/item/tile | 1 / stack 64 / cross | 630 / block item / tile 168 | landed |
| Hardness/blast/tool | 0 / 0 / any, instant | 0 / 0 / None | landed |
| Drops | self always; shears/silk/Fortune moot; lava none | self-drop default | pop-drop missing (family-wide) |
| Support | dirt-tag set incl. farmland/moss/mycelium | landed subset, placement-gated | subset + pop loot |
| Map/instrument/sound | 7 PLANT / harp / grass | 7 / no instrument field / Grass | shared fields |
| Generation | swamp only (mangrove `[verify]`) | no swamp biome, no flower features | biome + feature absent |
| Bone meal | grass-in-swamp spawns orchids; on flower itself nothing `[verify]` | bone-meal item only, no use system | system absent |
| Light blue dye | 1 orchid → 1 dye | no dye item/recipe | +1 item when dye wave lands |
| Suspicious stew | Saturation 0.35 s; brown mooshroom route | no stew/mooshroom/effects | consumer systems absent |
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
2. **Dye wave** (+1 item `light_blue_dye`, 0 states /
   0 tiles for this block): 1 blue orchid → 1 dye recipe
   mirroring yellow/red dye, plus the other light-blue
   sources when their inputs land; do not make the dye
   orchid-exclusive.
3. **Swamp biome + vegetation features** (shared wave,
   the identity gap): swamp (and mangrove swamp
   `[verify]`) biome classification, flower placed
   features with per-biome flower tables — blue orchid
   in the swamp table only — then bone-meal use-on-grass
   re-running the biome flower feature, which is what
   makes the orchid renewable; pin that bone meal on the
   orchid itself and grass outside swamp yield none.
4. **Consumer systems as they land**, each with its trap
   pinned: suspicious stew + brown mooshroom (Saturation
   0.35 s); bee flower data **includes** it and sapling
   bee-nest roll includes it; composter table 65%
   `[verify]`; wandering-trader row `[verify]`; flower
   pot + `potted_blue_orchid` (separate block, own count).
5. **Shared fields**: note-block `instrument` (harp
   default), if/when that model lands.

## 5. Owner questions

- `--` criteria: recommended held until swamp generation
  + bone-meal duplication work end-to-end (the identity
  mechanic); the placed-flower row alone is inert parity
  and must not be awarded `--` on that basis.
- Does the swamp biome wave come before or after the
  general flower-vegetation feature for plains/forest
  flowers? Blue orchid is blocked on both either way.
- Land the XS pop-drop/support fixes + light-blue dye
  with the next flower-family touch, or batch with the
  swamp wave?
