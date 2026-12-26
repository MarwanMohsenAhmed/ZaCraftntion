# pink_petals — deep analysis

## Headline

Absent entirely: no states, item, tiles, placement, or behaviour in tree
(`grep -ri petals crates/` is empty; only cherry analyses mention it).
It is **not a flower cube and not a Cross plant** — it is the first
member of the *segmented ground-cover* family (with `wildflowers` and
`leaf_litter`, both also unstudied/unimplemented): a flat, non-solid
patch whose identity is `flower_amount` 1–4 accumulated **in one cell**
by repeated placement, rendered as 1–4 quadrant clusters rotated by
`facing`. Allocation: **16 states / 1 item / 2 tiles**. An inert
single-state row would fake parity; the merge-on-place accumulation is
the block.

## Minecraft spec (dump-verified)

Identical in 26.1 (block 1113, states 27814–27829) and 1.21.11
(block 1111, states 27612–27627), cross-checked against the Wiki:

| Property | Value |
|---|---|
| States | `facing` (north/south/west/east) × `flower_amount` 1–4 = 16 |
| Default state | facing=north, flower_amount=1 |
| Hardness / blast | 0.0 / 0.0 — instant-break by hand, any tool |
| Tool | hoe-fastest (`mineable/hoe`), **no harvest gate** |
| Collision | empty (`boundingBox: empty`) — walk through |
| Opacity | `filterLight 0`, transparent, emission 0 |
| Map colour | 7 PLANT (Java; Bedrock 0 NONE is a clone trap) |
| Flammability | flammable (flower-class 60/100 `[verify]`), does **not** catch from lava |
| Stack | 64, self-drop |
| Drop count | **equals flower_amount** (3 petals in cell → 3 items) |
| Compost | 30% |
| Fuel | **not fuel** (unlike leaf_litter — sibling trap) |
| Sound | dedicated `pink_petals` group; `inside_step_sound_blocks` |
| Tags | `flowers` (bee pollination/breeding), `mineable/hoe` |

### Placement / accumulation (the identity)

- Places only on: grass block, podzol, mycelium, dirt, coarse dirt,
  rooted dirt, moss block, mud, muddy mangrove roots, farmland.
  (Not sand, not stone, not leaves.)
- `facing` = **opposite** of the placer's look direction, snapped to
  cardinal.
- Placing another petal item **into the same cell** increments
  `flower_amount` by 1 (max 4) instead of refusing; the existing
  `facing` is kept. At 4, further placement is refused/no-op.
- Support loss, water/lava flow over it, or piston push into the cell
  breaks it and drops `flower_amount` items.
- Sheep eating the grass below does **not** break the petals
  (support becomes dirt, still legal).

### Bone meal (renewable loop)

- Bone meal on petals: `flower_amount += 1`; at 4 it drops one copy
  of itself as an item (tall-flower behaviour).
- Bone meal on a grass block **in a cherry grove** can sprout pink
  petals among the usual flowers/grass (Java only).

### Consumers

- 1 petal → 1 **pink dye** (shapeless). Note: dye count is per item,
  so a 4-patch mined then crafted yields 4 dye.
- Bees pollinate it and can be bred with it (`flowers` tag).
- Composter 30%.
- **Not** a cherry-sapling growth output (pinned in
  `cherry_sapling.md`/`cherry_log.md`): patches are cherry-grove
  worldgen decoration only. Adding petals under grown trees would be
  a deliberate deviation, not parity.
- Stem colour is biome-tinted (foliage colour); petal pink is fixed.
  Two Faithful tiles exist for exactly this split: `pink_petals.png`
  + `pink_petals_stem.png`, verified present in both f32/f64 clones,
  single-frame, **not yet bundled** in either pack.

### Model

Flat ground patch, ~1/16 tall `[verify Mojang model]`, built from
four quadrant sub-models; `flower_amount` shows 1–4 quadrants and
`facing` rotates which quadrant fills first. Cutout alpha. This is a
multi-box/rotated-UV model, not a stretched box: the carpet host
(1/16 NonFull box, whole tile on top) would show the full 4-petal
texture at every amount and never rotate — the lever/candle
fake-parity class Marwan already rejected.

## Current ZaCraftntion behaviour

- Nothing: no registry row, item, tile, or recipe. Creative inventory
  has no entry; `/give pink_petals` cannot resolve.
- Nearest hosts, all wrong in different ways:
  - **Carpet** (776–791): correct 1/16 thin NonFull geometry in
    meshing+physics, but solid collision (petals have none), no
    amount/facing states, wool tile, support-pop/loot deferred.
  - **Ground plants / flowers** (621–642): Cross diagonal quads,
    `is_ground_plant` is a hard-coded id range 621..=642, placement
    gate reuses `sapling_supported`, pop is delay-1 and lootless
    except dead bush (`step_ground_plant`, zc-behavior).
  - **Bone meal item exists but is inert** — no use-on-block seam
    anywhere (`try_place` hard-codes the lever toggle; no
    sneak-bypass). Same wall as composter/cocoa/glow-lichen.
- `try_place` (zc-sim interaction) refuses any occupied
  non-replaceable cell (`TargetOccupied`) — there is **no
  merge-into-existing-cell placement** for any block yet. Petals,
  glow lichen, sculk vein, resin clump, vine, and candles all need
  it; petals are the simplest proving case (one integer increment,
  no face mask).
- Loot: `resolve_loot`/schema drop is one item key per state; a
  count-by-amount drop needs the loot channel to see the state (or
  four drop-count arms). Pop-loot (support/water/piston) is the
  shared loot-roll channel hole.
- No pink dye item (only yellow/red dye exist), no composter
  `compost_chance` field, no bees, no `flowers` tag / `is_flower`
  field outside the leaves descriptor, no cherry grove biome or
  vegetation decoration pass, no per-biome tint (plains foliage
  everywhere) for the stem.
- Meshing/physics extents are duplicated tables
  (`non_full_extents` in zc-meshing, mirrored in zc-physics shapes);
  a new flat-patch shape must be added to both or, better, land with
  the shared multi-box model wave.

## Gap table

| # | Gap | Severity | Shared with |
|---|---|---|---|
| 1 | No merge-on-place accumulation (amount 1→4 in one cell, facing kept, cap refusal) | identity | glow lichen, sculk vein, vine, candle, leaf_litter, wildflowers |
| 2 | No quadrant model: amount×facing geometry + rotated UVs, empty collision, cutout | identity | multi-box wave (stairs/door/lever/candle) |
| 3 | No bone-meal use seam (increment; at 4 drop copy; grove grass sprouting) | renewable loop | composter, cocoa, crops, saplings |
| 4 | Drop count = amount; pop-loot on support/water/piston | loot correctness | loot-roll channel |
| 5 | Support list is its own 10-soil set (not sapling list, not mushroom opaque-below) | placement correctness | sturdy-face/support predicate |
| 6 | No pink dye item/recipe; compost 30% homeless; not-fuel negative | consumers | dye family, composter |
| 7 | No cherry grove worldgen; creative-only source; stem biome tint absent | source | biomes, per-biome tint |
| 8 | Bees/`flowers` identity, dedicated sound, inside-step sound | deferred consumers | bees, audio |

Clone traps pinned: map 7 not Bedrock 0; not fuel (leaf_litter is);
no harvest gate despite hoe tag; drop is amount items not 1; bone
meal at 4 drops a copy rather than doing nothing; petals never spawn
from grown cherry saplings; facing is opposite placer look.

## Plan (dependency-ordered)

1. **Family descriptor first**: parameterise segmented ground cover
   (`amount` 1–4 × `facing`, support set, tiles, dye/compost/fuel
   data) so `wildflowers` and `leaf_litter` land as rows, not forks.
   16 states / 1 item / 2 tiles for petals; item default state =
   amount 1.
2. **Merge placement in `try_place`**: clicking an existing same-
   family cell with the item increments amount (consume 1, keep
   facing, refuse at 4); fresh placement sets facing = opposite
   look, support-gated to the 10-soil list. Pin tests: 1→2→3→4→
   refuse, facing preserved, illegal supports refused (sand/stone).
3. **Quadrant geometry** in the multi-box wave: per-amount quadrant
   boxes with cropped/rotated UVs, stem tile foliage-tinted, petal
   tile untinted, empty collision, plane targeting. Interim honest
   option if geometry lags: carpet-height box is **not** acceptable
   silently — label it a deviation or hold the row (owner call).
4. **Loot by amount + pop-loot**: break/support-pop/water/piston all
   pay `flower_amount` items.
5. **Bone meal** via the use-on-block seam: increment, at-4 copy
   drop; grove-grass sprouting with biome work.
6. **Consumers**: pink dye item + 1→1 recipe, compost 30% when the
   field lands, `flowers` membership recorded as data for bees.
7. **Source**: cherry grove biome + petal decoration (random amount/
   facing), per-biome stem tint.

`--` recommended held until merge placement + quadrant model +
amount loot + bone meal work end-to-end, with dye/compost/grove/bees
as named deferrals or held for full parity (owner criteria call).

## Owner questions

1. Land petals as the segmented-cover family wave (petals +
   wildflowers + leaf_litter together, 48 states) or petals solo?
2. Interim geometry: hold the row until quadrant models exist, or
   land amount/facing states with a labelled flat-box deviation?
3. Creative-fed landing now (no grove source) vs wait for cherry
   grove worldgen?
