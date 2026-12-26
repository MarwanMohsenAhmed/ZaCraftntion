# big_dripleaf — deep analysis

Status: absent entirely (no states, item, tiles, or
behaviour; `grep dripleaf crates/` is empty). It is not a
cube: it is a two-block plant system — a tilting platform
leaf (`big_dripleaf`, 32 states) on any number of
non-solid stem blocks (`big_dripleaf_stem`, 8 states) —
whose identity is the timed tilt-and-drop platform.
Landing an inert leaf cube would fake parity.
Allocation: 32 + 8 states / 1 item / 4 tiles (leaf top,
side, tip, stem; all Faithful tiles verified in f32+f64).

Target baseline: local structured dump, Minecraft 26.1
cross-checked against 1.21.11 (identical rows), Wiki for
behaviour.

## Minecraft spec (26.1, dump-verified; 1.21.11 identical)

- Leaf: 26.1 block 1117, states 27863–27894 (32):
  `facing` (north/south/west/east) × `tilt`
  (none/unstable/partial/full) × `waterlogged`.
  Default state 27864. Stem: block 1118, states
  27895–27902 (8): `facing` × `waterlogged`.
- Both: hardness 0.1, blast 0.1, `mineable/axe`
  axe-fastest with **no harvest gate** (hand/any tool
  drops), `emitLight` 0, `filterLight` 0 (neither blocks
  light despite the leaf's `transparent: false` dump flag
  — it is not an opaque cube), stack 64, self-drop ×1
  per block (each stem and the leaf drop one big
  dripleaf item; stem has no item form of its own).
- Shape: leaf is a thin plate near the top of its cell
  on a stem stub; stem is a thin centred column.
  Collision: leaf plate solid in tilt none/unstable/
  partial, **non-solid at full tilt**; stem never
  collides. Exact plate height/extents [verify Mojang
  model] — do not guess; the plate is below the cell
  top, which is what makes the crawl-under trick work.
- Map colour, sound type (dedicated big-dripleaf),
  instrument, flammability [verify]; compost chance
  **65%** (item-side). Piston push breaks it (Destroy
  reaction, drops). Not redstone-conducting in Java
  (Bedrock conducts — clone trap).
- Placement: only on clay, coarse dirt, dirt, farmland,
  grass block, moss block, mud, muddy mangrove roots,
  mycelium, podzol, rooted dirt; placeable underwater
  (waterlogged state); always one block tall when
  placed; facing toward placer [verify]. Support loss
  collapses the whole plant.
- **Tilt platform (identity):** an entity standing on
  the leaf starts the sequence — tilt none → unstable
  → partial (plate lowered, warning) → full
  (non-solid, burden falls through), then resets to
  none after ~100 ticks (5 s). Total stand time before
  falling ≈ 30 ticks (1.5 s); per-stage delays
  [verify decompiled — sources split 10+10+10 vs
  20+ few]. Leaving early resets the sequence.
- **Redstone lock:** powering the **leaf** prevents
  tilt and returns a tilting leaf to flat; powering
  the stem does nothing. A projectile hit forces full
  tilt immediately even when powered (no projectiles
  exist here yet).
- **Growth:** no self-growth. Bone meal on the leaf
  grows the plant 1 block taller (leaf converts to
  stem, new leaf above) if the cell above is air or
  water; each added stem is another drop, so bone meal
  is the renewable farm. Bone meal on small dripleaf
  (sibling, 16 states, shears-only harvest) matures it
  into a big dripleaf up to 5 tall given headroom.
- Breaking any part collapses the entire plant, each
  stem + leaf dropping one item. Generation: lush
  caves only (clay pools, moss); wandering trader
  [verify]. No crafting recipe.

## Current ZaCraftntion behaviour

- Nothing: no registry rows, no item, no tiles in
  either pack (Faithful source tiles exist:
  `big_dripleaf_top/side/tip`, `big_dripleaf_stem`).
- Supporting seams, partially present: scheduled-tick
  queue + `neighbor_changed` in `zc-behavior` (tilt
  timers fit), redstone powered query
  (`is_lamp_powered` class) for the lock, plant
  support/placement gates for saplings/crops in
  `zc-sim`, bone meal item exists but is inert (no
  use-on-block seam), waterlogged precedent in
  leaves/roots.
- Missing seams: behaviour cannot see entities, so
  "entity standing on leaf" has no producer; no
  multi-box/plate geometry (meshing+physics extents
  are single-box, duplicated tables); no projectile
  hit event; no lush-cave generation or clay-pool
  terrain; small dripleaf sibling absent.

## Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Rows/item/tiles | 32+8 states, 1 item, 4 tiles | absent | M |
| Tilt platform | timed none→full→reset, entity-triggered | no entity-standing seam | L (identity) |
| Plate geometry | thin plate, non-solid at full | single-box shapes only | L |
| Redstone lock | leaf powered = flat; stem inert | powered query exists, unwired | S |
| Bone-meal growth | +1 stem per use, renewable | bone meal inert, no use seam | M |
| Collapse loot | break any part, drop per stem+leaf | no multi-block plant collapse | M |
| Placement/support | soil list, underwater, facing | generic plant gate only | S |
| Source | lush caves, small dripleaf | neither exists | M |

## Plan (dependency order)

1. Rows: 32 leaf + 8 stem states (facing×tilt×
   waterlogged; facing×waterlogged), item, 4 Faithful
   tiles, props (0.1/0.1, axe no gate, filterLight 0,
   Destroy push, non-conductor pin), placement soil
   list + underwater waterlogging.
2. Plate/stem geometry in the multi-box model wave:
   model-verified extents shared by meshing, physics,
   raycast; full-tilt state non-solid in physics only.
3. Entity-standing seam: behaviour-visible "entity on
   top face" query (shared with pressure plates, hay,
   slime bounce), then tilt state machine on scheduled
   ticks with acceptance tests for stage timings,
   early-leave reset, and 100-tick recovery.
4. Redstone lock via existing powered query on the
   leaf cell only; projectile force-tilt when
   projectiles land.
5. Use-on-block seam: bone-meal growth (+1 stem,
   air/water headroom check), small dripleaf sibling
   maturing into big (≤5 tall).
6. Collapse: breaking/support-loss/piston anywhere
   removes whole column, one drop per stem+leaf
   (loot-roll channel).
7. Lush-cave generation with clay pools + moss +
   dripleaf clusters; compost 65% with composter.

## Owner questions

- Land rows + tilt before lush caves (creative-only
  platform), or hold for the cave biome wave?
- `--` criteria: recommended after tilt timings +
  redstone lock + bone-meal growth + collapse loot;
  generation/projectile as named consumers.
- Exact tilt stage delays and plate extents must come
  from decompiled/model data, not wiki prose — flag
  before implementing step 3.
