# leaf_litter — deep analysis

## Headline

Absent entirely: no states, item, tile, placement, or behaviour in tree
(only the unmarked BLOCK-LIST line). Third member of the *segmented
ground-cover* family (with `pink_petals` and `wildflowers`, both
analysed, neither implemented): a flat, non-solid, replaceable patch
whose identity is `segment_amount` 1–4 accumulated **in one cell** by
repeated placement, rendered as 1–4 quadrant clusters rotated by
`facing`, and **tinted by the biome's dry-foliage colour**. Allocation:
**16 states / 1 item / 1 tile**. An inert single-state row would fake
parity; merge-on-place accumulation is the block.

## Minecraft spec (dump-verified)

Identical in 26.1 (block 1115, states 27846–27861, item 261) and
1.21.11 (block 1113, states 27644–27659, item 260), cross-checked
against the Wiki (Spring to Life, Java 1.21.5):

| Property | Value |
|---|---|
| States | `facing` (north/south/west/east) × `segment_amount` 1–4 = 16 |
| Default state | facing=north, segment_amount=1 |
| Hardness / blast | 0.0 / 0.0 — instant-break by hand, any tool |
| Tool | hoe-fastest (`mineable/hoe`) `[verify]`, **no harvest gate** |
| Collision | empty (`boundingBox: empty`) — walk through |
| Opacity | `filterLight 0`, transparent, emission 0 |
| Replaceable | yes — building into the cell replaces it (drops) |
| Map colour | 7 PLANT `[verify]` (family value; Bedrock differs) |
| Flammability | flammable (60/100 flower-class `[verify]`), does **not** catch from lava |
| Stack | 64, self-drop |
| Drop count | **equals segment_amount** (3 segments → 3 items) |
| Fuel | **100 ticks** (5 s, smelts ½ item) — unlike pink_petals (not fuel) |
| Compost | 30% |
| Sound | dedicated `leaf_litter` group; `inside_step_sound_blocks` (crunchy step) |
| Tint | biome **dry-foliage** colour (brown shades; grey in pale garden) — new tint channel, not foliage/grass |

### Placement / accumulation (the identity)

- Places on **any block with a full solid top face** (grass, logs,
  stone, planks…) — much broader than pink_petals' 10-soil list;
  sibling clone trap. Not on partial tops (slab bottom, farmland
  15/16 `[verify]`, leaves' non-sturdy top).
- `facing` = toward the placing player (opposite of look direction,
  snapped cardinal) — same convention as petals.
- Placing another litter item **into the same cell** increments
  `segment_amount` by 1 (max 4), existing `facing` kept; at 4,
  placement refused/no-op.
- Support loss, water/lava flow over it, or piston push into the cell
  breaks it and drops `segment_amount` items. Push reaction Destroy.

### Source / consumers

- **Smelting any leaves block → 1 leaf litter** (0.1 XP) — the
  renewable production loop, and it makes every leaves species a
  feedstock. Blocked here on the absent furnace/smelting table.
- Worldgen: forest, dark forest, dappled forest, wooded badlands
  (+ variants), scattered around trees with random amount/facing.
  No dark-forest/wooded-badlands biome or decoration pass here.
- Fuel 100 ticks (item-side table), composter 30%.
- **No dye, no bee/`flowers` identity, no bone-meal growth**
  (negatives vs both siblings: petals/wildflowers bone-meal up and
  craft to dye; litter does neither `[verify bone meal]`).
- One Faithful tile `leaf_litter.png` verified in both f32 (32×32
  RGBA) and f64 clones, single-frame cutout, **not yet bundled**.
  Greyscale-ish source multiplied by dry-foliage tint — bundling it
  untinted would render pale grey leaves everywhere.

### Model

Flat ground patch ~1/16 tall `[verify Mojang model]`, four quadrant
sub-models; `segment_amount` shows 1–4 quadrants, `facing` rotates
which fills first. Cutout alpha, dry-foliage tint. Multi-box/rotated-UV
model, not a stretched box: the carpet host (1/16 NonFull, whole tile
on top, solid collision) would show the full 4-segment texture at
every amount, never rotate, and block movement — the lever/candle
fake-parity class Marwan already rejected.

## Current ZaCraftntion behaviour

- Nothing: no registry row, item, tile, recipe, or fuel entry.
  `/give leaf_litter` cannot resolve.
- Nearest hosts, all wrong differently (same as petals analysis):
  carpet 776–791 (thin box but solid, no amount/facing), ground
  plants/flowers 621–642 (Cross quads, hard-coded id range, delay-1
  lootless pop), bone meal inert, no use-on-block seam.
- `try_place` refuses occupied non-replaceable cells — **no
  merge-into-existing-cell placement** exists; litter/petals/
  wildflowers/glow-lichen/sculk-vein/vine/candle all need it.
- No sturdy-top-face predicate: support gates today are below-only
  soil lists (`sapling_supported` etc.), so "any full solid top"
  (incl. logs/stone, excl. farmland/slabs) is inexpressible.
- Tint channels are None/Grass/Foliage/Water/Spruce/Birch — no
  dry-foliage channel and no per-biome tint at all (plains colours
  everywhere), so the biome-brown identity cannot render yet.
- Loot schema pays one item key per state; count-by-amount needs the
  loot channel to see state; pop-loot is the shared loot-roll hole.
- No furnace/smelting (leaves→litter loop dead), no composter
  `compost_chance` field, fuel table exists item-side (100 would slot
  in beside saplings/wool), no forest-floor decoration pass.
- Meshing/physics extents duplicated; flat-patch shape must land in
  both tables or with the shared multi-box wave.

## Gap table

| # | Gap | Severity | Shared with |
|---|---|---|---|
| 1 | No merge-on-place accumulation (amount 1→4, facing kept, cap refusal) | identity | pink_petals, wildflowers, glow lichen, sculk vein, vine, candle |
| 2 | No quadrant model: amount×facing geometry + rotated UVs, empty collision, cutout | identity | multi-box wave (stairs/door/lever/candle) |
| 3 | No dry-foliage tint channel / per-biome tint | visual identity | per-biome tint work |
| 4 | No sturdy-full-top support predicate (any solid top, not soil list) | placement correctness | sturdy-face predicate (buds, torch, rails) |
| 5 | Drop count = amount; pop-loot on support/water/piston; replaceable-cell drop | loot correctness | loot-roll channel |
| 6 | Smelting leaves→litter absent (renewable loop); fuel 100 + compost 30% homeless | consumers | furnace, composter |
| 7 | No forest/dark-forest/wooded-badlands generation around trees | source | biomes, vegetation decoration |
| 8 | Dedicated sound + inside-step crunch absent | deferred | audio |

Clone traps pinned: support is any full solid top (not petals' soils);
fuel 100 (petals none); no dye/bees/bone-meal (both siblings have
them); drop is amount items not 1; facing toward placer; flammable
but lava-safe; tint is dry-foliage, not foliage — reusing the foliage
channel renders green litter.

## Plan (dependency-ordered)

1. **Family descriptor** for segmented ground cover (amount 1–4 ×
   facing, support rule, tile, tint channel, fuel/compost/dye data)
   so petals/wildflowers/litter land as rows, not forks. Litter:
   16 states / 1 item / 1 tile, item default = amount 1.
2. **Merge placement in `try_place`**: same-family cell + item →
   amount+1 (consume 1, keep facing, refuse at 4); fresh placement
   facing = toward placer, gated by full-solid-top predicate. Pin
   tests: 1→2→3→4→refuse, facing preserved, log/stone tops legal,
   slab/farmland tops refused.
3. **Quadrant geometry + dry-foliage tint** in the multi-box wave:
   per-amount quadrant boxes, cropped/rotated UVs, empty collision,
   plane targeting; interim flat box only as labelled deviation
   (owner call, same as petals).
4. **Loot by amount + pop-loot**: break/support-pop/water/piston/
   replace all pay `segment_amount` items.
5. **Consumers**: fuel 100 in item table now; compost 30% with the
   field; leaves→litter smelting when furnace lands (any leaves
   species, 0.1 XP).
6. **Source**: forest-family biomes + under-tree litter decoration
   (random amount/facing), per-biome dry-foliage colours.

`--` recommended held until merge placement + quadrant model +
amount loot + tint land, with smelting/generation as named deferrals
or held for full parity (owner criteria call).

## Owner questions

1. Land litter inside the segmented-cover family wave (petals +
   wildflowers + litter, 48 states) or solo?
2. Interim geometry/tint: hold the row until quadrant models +
   dry-foliage tint exist, or land states with labelled deviations?
3. Creative-fed landing now (no smelting/generation source) vs wait?
