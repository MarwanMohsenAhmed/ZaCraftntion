# oak_slab — deep analysis (slab family representative)

Status: partially landed (2 of 6 states). No new ids claimed here;
allocation counts only. Sources: minecraft-data dumps (26.1 +
1.21.11, local), Minecraft Wiki slab semantics, current tree.

## 1. Minecraft specification

- **Family size:** 62 slab blocks in both dumps (wood species,
  stone variants, copper, etc.), each with **6 states**:
  `type ∈ {top, bottom, double}` × `waterlogged ∈ {false, true}`.
  Family total 372 states. Dump-verified oak: 26.1 block 599,
  states 13330–13335, default bottom/dry; 1.21.11 block 597.
- **Static row (oak):** hardness 2.0, blast 3.0, axe-fastest, no
  harvest gate (hand drops), map colour 13 WOOD, wood sound,
  ignite 5 / burn 20, fuel 150, stack 64, filterLight 0.
  Stone-family slabs differ: pickaxe + harvest gate, blast 6.0,
  non-flammable, not fuel — descriptor fields, not special cases.
- **Placement:** clicked face + hit height choose top vs bottom
  (clicking the top half of a side face, or the underside of a
  block, gives top; floor/top-face gives bottom). Placing a slab
  into a cell already holding the same-material opposite half
  merges into `double` instead of refusing — including clicking
  the exposed half-face of an existing slab. Sneak does not
  prevent merging. Different materials never merge.
- **Double slab:** full-cube shape/occlusion, drops **2** slab
  items, mining time is the single-slab time (not doubled)
  `[verify]`, cannot be split back into halves.
- **Waterlogged:** slab cell can contain water (placed into water
  or water flows in), water renders/flows from the cell, bucket
  interactions apply. Double slabs can also be waterlogged.
- **Light:** single slabs do not block sky light downward through
  the empty half (bottom slab roof lets the cell below stay dark
  only via the solid half's occlusion of the downward path —
  directional, shape-aware); `filterLight 0`.
- **Spawning/support:** mobs cannot spawn on bottom slabs; top and
  double slabs are valid spawn surfaces. Bottom slab top face is
  a sturdy support for torches/plants `[verify exact set]`;
  falling blocks land on top/double, break on bottom-slab top
  surface per falling-block rules.
- **Recipe:** 3 oak planks (bottom row) → 6 oak slabs, crafting
  table required by shape (3-wide). Species-exact: spruce planks
  make spruce slabs, never oak. Stonecutter: 1 base block → 2
  slabs for stone family; wood slabs have no stonecutter route.
- **Redstone/conduction:** single slabs are non-conductive (wire
  on top of a bottom slab does not power through; slab does not
  relay strong power); double slab conducts like a full cube
  `[verify]`. Note-block instrument: bass (wood).
- **Loot:** single → 1 slab item; double → 2. Explosion drop
  decay applies per item.

## 2. Current ZaCraftntion state

- States 21 (`zc:oak_slab_bottom`) and 22 (`zc:oak_slab_top`)
  only; no double, no waterlogged variants for any material, and
  oak is the only slab material in the registry.
- Static row correct: 2.0/3.0, axe, map 13, wood sound, 5/20,
  fuel 150, item `zc:oak_slab` stack 64, planks tile reused
  (0 new tiles needed for oak; Faithful slab uses planks texture).
- Geometry correct for halves: meshing `SLAB_BOTTOM/TOP_EXTENTS`,
  physics collision + raycast half boxes, per-face occlusion
  masks (NEG_Y / POS_Y), slab-aware face culling including
  same-half neighbour suppression, lighting fixtures pin
  bottom/top roof behaviour.
- `spawn_surface` bottom=false / top=true already matches.
- Falling-block support treats top slab as support, bottom not.

## 3. Gaps

1. **No double state / merge placement (identity).** `try_place`
   has no slab arm: the item always places bottom (item maps to
   state 21), top is creative/command-only, clicking a slab's
   exposed half to merge is impossible, and placing into an
   occupied slab cell refuses. Needs placement context (clicked
   face + hit height — `hit_point` already exists in raycast)
   plus merge-into-occupied-cell as a placement outcome, which
   the current replaceable-check flow cannot express.
2. **Recipe species leak (bug).** Oak slab recipe consumes
   `any_of PLANKS ×3`, so spruce/birch/etc. planks craft oak
   slabs. Minecraft is species-exact. Fix is data-only once
   species slab items exist; until then restrict to oak planks.
3. **No waterlogging** — shared convention decision with stairs/
   panes/rails; allocating dry-only states now vs 6-state rows
   is an append-only one-way choice per material.
4. **Family absent:** 61 other materials (11 wood species,
   stone/brick/prismarine/copper families) — descriptor-driven
   wave: material row {hardness, blast, tool, gate, map, sound,
   flammable, fuel, tile} × shared slab machinery. Tiles mostly
   reuse base-block tiles (0 new for wood/stone; some stone
   slabs have dedicated top/side textures `[verify per material]`).
5. **Double-slab loot ×2** needs loot arm keyed on double state;
   single drop already correct via props.
6. **Conduction profile:** redstone conductor derivation must
   treat single slab non-conductive, double conductive — ties
   into the emission-profile work (lever/plate analyses).
7. Stonecutter route absent (shared), instrument field absent
   (shared), explosion decay absent (shared).

## 4. Plan (dependency order)

1. XS data fix: oak-only slab recipe ingredient.
2. Placement context in sim: clicked face + hit-height half
   selection; merge outcome (place into same-material opposite
   half → double, consume item, exactly one edit).
3. Append double state for oak (dry first if waterlogging
   convention deferred — owner call), full-cube shape/occlusion,
   loot ×2, spawn surface true, conduction true.
4. Descriptor table + family wave for remaining materials in
   batches (wood species first — planks/tiles/recipes exist).
5. Waterlogged variants when the shared convention lands.
6. Test matrix: half selection by face/height, merge both
   directions, cross-material refusal, double loot/mining time,
   light fixtures for double, spawn surface per type.

## 5. Owner questions

- Allocate 6-state rows (with waterlogged) now, or dry 3-state
  rows and append wet later (key/save encoding interaction)?
- Family wave all 62 at once vs wood-first batches?
- `--` criteria: recommended after merge placement + double +
  species recipes for oak; family `--` per material thereafter.
