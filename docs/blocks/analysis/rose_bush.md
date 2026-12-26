# Rose Bush — deep analysis

Block: `minecraft:rose_bush`. ZaCraftntion: **absent
entirely** — no state, item, tile, recipe, or behaviour arm
names it (`grep -ri rose_bush crates/` is empty; the only
rose in tree is the unrelated one-cell `zc:wither_rose`,
state 640). Allocation needed, counts only, no ids claimed:
**2 states / 1 item / 2 tiles**. It is the representative
of the tall-flower family (sunflower, lilac, rose bush,
peony — plus tall grass / large fern sharing the machinery
with different loot), and its identity is not the red
pixels: it is a **two-cell plant** whose halves are one
logical object, plus a **bone-meal duplication** loop that
makes one found bush an infinite red-dye supply. A single
Cross row cloned from poppy would fake both. Faithful
tiles verified present in both local clones, single-frame:
`rose_bush_bottom.png` and `rose_bush_top.png` in f32 and
f64; neither is bundled in the packs yet.

## 1. Minecraft spec (Java; dump + Wiki semantics)

- **Identity**: a tall flower occupying **two vertical
  cells**: `half=lower` (stem) under `half=upper` (bloom).
  The halves are linked — breaking, replacing, or
  invalidating either half removes the whole plant and
  yields **one** item total, never one per half.
- **2 states**: `half=lower|upper` and nothing else — no
  `waterlogged` (Java tall flowers are not waterloggable;
  flowing water destroys them instead), no age, no facing.
  Dump-verified identical in 26.1 (block 559, states
  12919–12920, default 12920) and 1.21.11 (block 557,
  states 12717–12718): hardness **0**, blast resistance
  **0**, `filterLight` **0**, emission 0, empty collision
  box, stack 64, self-drop. Note the dump's state order
  lists `upper` before `lower` and the default state is
  the second id — do not assume lower-first allocation
  matches Mojang numbering; our append-only ids are ours,
  but the item must place the **lower** half.
- **Static row** (both halves): instant-break (0.05 s
  floor) with any item or bare hand, no effective tool,
  no harvest gate, map colour **7 PLANT** (not red — the
  dye-colour clone trap the small-flower arm already
  documents), grass sound type, flammability ignite 60 /
  burn 100 `[verify]` against the flower family values,
  piston push reaction Destroy, not replaceable, not a
  redstone conductor, supports nothing. No light
  requirement for survival once placed `[verify]`.
- **Shape**: crossed-quad plant model per half, bottom
  tile on lower, top tile on upper, **no collision** —
  players, mobs, and items pass through both cells.
  Outline/targeting extents are `[verify]` against the
  Mojang model (double plants use an oversized box
  spanning both cells in some versions — do not assume
  the one-cell Cross targeting is exact). Not tinted:
  the Faithful tiles are pre-coloured red/green, unlike
  short grass/fern; a Foliage/Grass tint channel would
  double-colour it (the `zc:bush` tint bug class).
- **Placement**: the item places **both halves
  atomically**: lower in the clicked/replaceable cell,
  upper in the cell above, which must also be
  replaceable (air, grass, fluids `[verify]` exact set)
  and in bounds. If the upper cell is blocked, placement
  is refused entirely — never a lone lower half. Support
  below the lower half must be one of: grass block, dirt,
  coarse dirt, rooted dirt, farmland, podzol, mycelium,
  moss block, mud, muddy mangrove roots. Explicit
  negatives: plain mangrove roots, sand, gravel, stone,
  and soul sand refuse. Cannot be placed in a flower pot
  (tall flowers excluded — pin the negative so a future
  pot wave doesn't accept it).
- **Support / partner cleanup**: if the soil below the
  lower half is removed or replaced, the whole plant
  pops and drops one item. If either half is broken,
  replaced, washed away, or piston-destroyed, the partner
  half is removed in the same update; only the directly
  broken half's loot fires (one item), partner cleanup
  never drops a second. Orphaned halves (upper with no
  lower, lower with no upper) must not persist. Exact
  timing is same-tick neighbour update in Java; a
  delay-1 cleanup leaves a visibly orphaned half for a
  tick and can be re-broken for a duplicate drop
  `[verify]` exploit window.
- **Fluids**: flowing water or lava into either cell
  destroys the whole plant, dropping one item (water) —
  it is not waterloggable and does not dam flow. Placing
  into a water cell `[verify]` (expected refused or
  replaces-and-pops; do not clone seagrass inherent-water
  semantics).
- **Bone meal — the identity loop**: applying bone meal
  to either half **drops a copy of the item**; the
  original stays standing, unchanged. It does not grow,
  spread, or change state. One bone meal = one extra
  bush, indefinitely. This is shared by all four tall
  flowers; tall grass / large fern instead convert from
  their short forms and do not duplicate `[verify]`
  family split before generalising.
- **Crafting**: 1 rose bush → **2 red dye** (shapeless,
  inventory-legal; poppy gives 1 — the doubling is the
  point). No recipe produces a rose bush.
- **Composting**: 65% chance to raise compost level by 1
  (same as small flowers).
- **Bees / flower identity**: counts as a flower for bee
  pollination (honey level +1 on return), breeding,
  growing, and leading bees; oak/birch/cherry saplings
  within 2 blocks have a 5% chance to grow with a bee
  nest. Block/item tags `flowers` + `tall_flowers`.
- **Generation**: naturally on dirt/grass in forest,
  flower forest, birch forest, old growth birch forest,
  and dark forest as vegetation features (both cells
  written together, upper cell must be clear). No other
  survival source; the first bush must be found, then
  bone meal sustains supply.

## 2. Current ZaCraftntion behaviour

- **Absent**: no `zc:rose_bush` key, state, item, tile,
  or recipe anywhere in `crates/`. The small-flower host
  exists and is close in data only: `sapling_def` Cross
  rows (states 626–642) with a shared props arm in
  `apply_minecraft_props` (blast 0, map 7, grass sound,
  ignite 60 / burn 100, push Destroy, not replaceable,
  self-drop by default key). `is_ground_plant` is a
  hard-coded id range `621..=642`, so appended tall
  halves fall outside every plant gate until the range
  or predicate is generalised — a silent no-op trap.
- **Placement is one-cell only**: `try_place`
  (`crates/zc-sim/src/interaction.rs`) computes one
  `place_pos`, checks one replaceable cell, one support
  gate (`sapling_supported` via `sapling_can_survive_on`),
  and emits one `BlockEdit`. There is no two-cell atomic
  placement, no upper-cell check, and no multi-edit
  outcome for placing. The support list itself is also
  wrong for flowers: `sapling_can_survive_on` admits only
  dirt family + muddy roots + mud (ids 2, 3, 124, 170,
  171, 173, 310–313) — farmland, mycelium, moss, and
  rooted dirt are missing, so even small flowers refuse
  legal soils today.
- **Support pop is delay-1 and lootless**:
  `step_ground_plant` (`crates/zc-behavior/src/lib.rs`)
  runs on the scheduled neighbour update (delay 1),
  checks only the cell below, and drops nothing except
  dead bush's stick. For a tall flower this fails three
  ways: the upper half's "below" is the lower half (not
  soil, so a naive arm pops it instantly), cleanup lags
  a tick, and the one-item yield is lost.
- **Meshing**: Cross rendering exists (two diagonal
  quads, both windings, cutout) and `tile_for_face` /
  `tint_for_face` are central, so per-half tiles are a
  table entry each — the cheapest part. Targeting uses
  the generic Cross thin box `[verify]` vs Mojang
  double-plant extents.
- **Bone meal is inert**: `zc:bone_meal` exists as a
  material item (and 9 → bone block recipe) but there is
  no use-on-block seam at all — `try_place` hard-codes
  the lever toggle, no held-item-on-block dispatch, no
  sneak-bypass. Duplication has no producer.
- **Red dye exists, recipe doesn't**: `zc:red_dye` item
  and the poppy → 1 recipe are in `zc-items`; the
  rose bush → 2 recipe is landable the day the item
  exists (counts-only shapeless is exact here).
- **Consumers absent**: no bees/hives, no composter or
  `compost_chance` field, no flower-pot block, no
  flower identity field (only the leaves descriptor's
  `is_flower`), no vegetation generation (terrain has
  zero flowers; forest/flower-forest biomes absent), no
  fire engine to consume ignite/burn, no fluid wash-away
  loot channel (fluids replace cells; plant pop loot is
  the shared hole).

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/item/tiles | 2 half states, 1 item, 2 tiles | absent entirely | blocker (row) |
| Two-cell placement | atomic lower+upper, upper must be replaceable | one-cell `try_place`, one edit | **identity** |
| Partner cleanup | same-tick, one drop total | delay-1 pop, lootless, below-only check | **identity** |
| Bone meal | drops a copy, original stays | bone meal inert, no use seam | **identity** |
| Support list | 10 soils incl. farmland/mycelium/moss/rooted dirt | sapling list, 4 legal soils missing | major |
| Dye recipe | 1 bush → 2 red dye | dye item exists, recipe absent | minor (landable) |
| Generation | 5 forest biomes, paired cells | no vegetation/biomes | major (source) |
| Bees/compost/pot | flower identity, 65%, pot excluded | no bees/composter/pot/field | deferred consumers |
| Data row | 0/0, map 7, 60/100, Destroy, untinted Cross | small-flower arm is a correct template | minor |

## 4. Plan (dependency order)

1. **Family descriptor first**: one tall-plant descriptor
   (species key, lower/upper tiles, drop item/count,
   bone-meal mode duplicate-vs-none, dye yield) covering
   sunflower/lilac/rose bush/peony now and tall
   grass/large fern loot differences later — do not land
   rose bush as a one-off pair of Cross rows. Generalise
   `is_ground_plant` from the hard-coded 621..=642 range
   to descriptor membership before appending states.
2. **Rows + tiles + item**: 2 Cross states (keys
   `zc:rose_bush/lower`, `zc:rose_bush/upper` so the
   default drop-key split resolves to `zc:rose_bush`),
   props arm cloned from small flowers (map 7, 60/100,
   Destroy, not replaceable, untinted), both Faithful
   tiles in 32x+64x, item placing the lower half, dye
   recipe 1 → 2. Pin tests: map colour, no tint channel,
   upper half never in Creative inventory as its own
   entry `[verify]` inventory hiding precedent.
3. **Two-cell placement in `zc-sim`**: extend `try_place`
   (or a tall-plant arm) to validate support soil +
   lower replaceable + upper replaceable/in-bounds and
   emit both edits atomically; refusal leaves world and
   inventory untouched. Fix the shared flower support
   list (add farmland/mycelium/moss/rooted dirt) in the
   same pass, pinned for small flowers too.
4. **Partner cleanup**: neighbour-update arm keyed by
   descriptor — lower checks soil + upper partner, upper
   checks lower partner; invalidation removes both,
   drops exactly one item. Needs the immediate
   neighbour-update seam for same-tick parity; delay-1
   interim must be labelled and the duplicate-drop window
   closed (partner removal suppresses its own loot).
   Piston Destroy and fluid wash-away route through the
   same one-drop channel.
5. **Use-on-block seam + bone meal**: held-item dispatch
   with sneak-bypass; bone meal on either half spawns
   one item drop at the plant, consumes one bone meal
   (Creative: no consume `[verify]`), original untouched.
   This seam is shared with hoe/shears/brush work —
   rose bush is a cheap proving case.
6. **Generation + consumers**: flower-forest/forest
   vegetation writing paired halves; bee flower identity
   field, composter 65%, pot exclusion negative — each
   with its own system, recorded not faked.

`--` recommended held until two-cell placement + partner
cleanup with one-drop + bone-meal duplication land
end-to-end; generation/bees/compost as named deferrals
or held for full parity per owner criteria.

## 5. Owner questions

- Land the four tall flowers as one family wave (8
  states / 4 items / 8 tiles, shared machinery) or rose
  bush solo first? Family recommended — machinery is the
  cost, rows are free.
- Delay-1 partner cleanup as labelled interim, or hold
  the family until the immediate neighbour-update seam
  lands? (Same question as doors/beds/sponge.)
- Is bone-meal duplication required for `--`, or is
  placement+cleanup enough with duplication deferred?
  It is the renewable identity, so holding is
  recommended, but it rides the use-on-block seam queue.
