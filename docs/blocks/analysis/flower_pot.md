# flower_pot — deep analysis

## 1. Minecraft spec (Java)

Dump-verified: 26.1 block id 411, single state 10629; 1.21.11
block id 410, single state 10428. The empty pot is **one state,
no properties** — but it is the hub of a 39-block family: every
potted plant is its own separate block (`potted_*`, 38 in 26.1,
37 in 1.21.11; the delta is `potted_golden_dandelion`), each also
a single stateless state. There is no block entity and no
"contents" field anywhere: contents *are* block identity. That is
the whole design, and it is why this analysis covers the family —
landing the empty pot alone gives a decoration that can never be
filled, which is not the block.

- **Row values (empty and all 38 potted, identical):** hardness
  0, blast resistance 0, instant break with any tool or bare
  hand (0.05 s nominal), no effective tool, no harvest gate,
  stack 64, transparent, `filterLight 0`, emission 0, not
  flammable, does not catch fire from lava, map colour **0
  NONE** (invisible on maps — do not clone terracotta/brick map
  colours), note-block instrument harp (default), sound type
  **stone** (not terracotta/clay), push reaction **Destroy**
  (piston breaks it into drops, never moves/pulls it), not
  waterloggable in Java (Bedrock differs — Java is our target),
  no redstone output, no comparator readout.
- **Geometry:** outline/collision box 6/16 wide × 6/16 (3/8)
  tall × 6/16 deep, centred (`[5/16, 0, 5/16]..[11/16, 6/16,
  11/16]`) [verify exact extents against Mojang model at
  landing]. It **has collision** — you can step onto it (step
  assist covers 6/16), but cannot walk from its top onto a full
  block without jumping. The plant part of a potted variant has
  **no collision and does not extend the outline**: targeting a
  potted poppy means targeting the 6/16 pot box, even though
  the flower visually rises ~10/16 above it. The pot model is
  multi-box (tapered body + rim + soil top) with cropped UVs
  from the single `flower_pot` tile; potted variants add a
  scaled-down cross (most plants), a miniature cube (cactus), a
  thin stalk (bamboo), or a bush model (azaleas, with their own
  `potted_azalea_bush_side/top/plant` tiles; crimson/warped
  roots use `crimson_roots_pot` / `warped_roots_pot` tiles).
  Faithful tiles verified present in both f32 and f64 clones:
  `flower_pot.png`, the 6 azalea-pot tiles, both roots-pot
  tiles. Most potted crosses reuse the plant's existing tile.
- **Placement (Java): no support requirement.** A pot can be
  placed on any block **or floating over air**; removing the
  block below does not pop it. This is the opposite of the
  candle/torch support class — do not clone a sturdy-face gate
  onto it. (Bedrock requires a full top face; pinned as a
  Java/Bedrock divergence, we follow Java.)
- **Interaction — the identity:**
  - Use a pottable plant item on an **empty** pot → block
    becomes that plant's `potted_*` variant; plant consumed in
    Survival, not in Creative.
  - Use a **filled** pot with an empty hand (or a non-pottable
    item) → plant returns to inventory (drops as item if
    inventory full [verify]), pot becomes empty again.
  - Use a filled pot while holding **another pottable plant →
    nothing happens.** No swap; the player must empty first.
    Pinned negative.
  - Sneak-use bypasses the interaction (place against the pot
    instead), per the general use-on-block rule.
- **Pottable set (38 in 26.1):** torchflower; 9 saplings/
  propagule (oak, spruce, birch, jungle, acacia, cherry, dark
  oak, pale oak, mangrove propagule); fern; dandelion, golden
  dandelion, poppy, blue orchid, allium, azure bluet, 4 tulips,
  oxeye daisy, cornflower, lily of the valley, wither rose;
  red + brown mushroom; dead bush; cactus; bamboo; crimson +
  warped fungus; crimson + warped roots; azalea + flowering
  azalea; open + closed eyeblossom. **Not pottable (pinned):**
  tall flowers (sunflower, lilac, rose bush, peony, pitcher
  plant), short/tall grass, sugar cane, crops, kelp, sweet
  berry bush, vines, chorus, nether wart, sea pickle, lily pad,
  glow lichen. "Any one-block flower" is a good rule of thumb
  but the list is explicit in code, not derived — ours must be
  an explicit table too, or grass/crops will slip in.
- **Potted plants are inert:** no growth (potted sapling never
  grows, bone meal does nothing), no spread, potted cactus
  deals no damage and destroys no items, potted wither rose
  applies no wither, potted mushrooms don't spread. Two live
  exceptions: **potted warped fungus repels hoglins** (same as
  planted), and potted eyeblossom keeps its open/closed
  identity as separate blocks (day/night swap behaviour
  [verify whether the potted form swaps]).
- **Drops:** empty pot → itself. Filled pot → **pot item +
  plant item as two separate drops** (dump `drops: [1227,
  <plant item>]` for every potted variant). Same on piston
  push and on water flowing into its space (washed away, both
  drop). Lava flowing in destroys it with **no drops**.
  Explosion: blast 0, normal decay [verify].
- **Recipe:** 3 brick **items** (not bricks block) in a V
  (middle-left, middle-right, bottom-centre) → 1 flower pot.
  Brick = smelted clay ball; clay block drops 4 clay balls, so
  one clay block ≈ one pot + 1 spare brick.
- **Generation/loot:** witch huts (potted red mushroom), igloo
  basement (potted cactus), woodland mansions (several potted
  flowers/saplings), trial chambers (empty / dead bush),
  trail-ruins suspicious gravel loot 2.2%, village mason chest
  [verify]. All structure-dependent; none exists yet.
- Not to confuse with **decorated pot** (4 bricks/sherds, full
  block, item storage, no plants) — separate block, separate
  analysis; do not merge the families.

## 2. ZaCraftntion today

- **Absent entirely:** no `flower_pot` or `potted_*` state,
  item, tile, or recipe anywhere in `crates/` (grep-clean).
  BLOCK-LIST carries all 39 as unstudied entries.
- **The row is easy; everything around it is missing:**
  - Shape: `BlockShape::NonFull` + `has_collision = true`
    exists, but extents live in **two duplicated tables** —
    `non_full_extents` in `zc-meshing/src/mesher.rs:70` and
    `non_full_shape` in `zc-physics/src/shapes.rs:10` — both
    keyed by hard-coded state id, both with a centred 8/16-cube
    fallback. A pot landed without entries in *both* renders
    and collides as a floating 8/16 cube (the lever/candle
    fake class Marwan already flagged). 39 family states in
    two match tables is exactly how the tables drift; this
    family is a strong argument for the shared multi-box shape
    source, since the pot body + rim + plant cross is genuinely
    multi-box with cropped UVs, which single-box extents cannot
    express at all (a single 6/16 box with the full tile
    stretched over it will look wrong — rim and soil are
    sub-regions of the tile).
  - Interaction: there is **no use-on-block seam**.
    `try_place` (`zc-sim/src/interaction.rs:70`) hard-codes
    exactly one interaction (lever toggle, lines 80–94) before
    falling through to placement, and has no sneak-bypass, no
    held-item dispatch, no consume/return-to-inventory path.
    Fill/empty is inexpressible today; an inert empty pot would
    fake parity.
  - Loot: `resolve_loot` (`zc-items/src/lib.rs:954`) is a
    key-matched table returning `Vec<(ItemId, u8)>` — a
    two-item arm (pot + plant) is expressible (bookshelf/wheat
    arms already return multi-item), but 38 hand-written arms
    is the wrong shape; the descriptor table (below) should
    drive one generic arm. Piston-destroy and wash-away drops
    ride the existing push-reaction/wash paths **if** those
    paths call loot resolution for Destroy blocks [verify —
    piston analysis noted adhesion/push gaps; wash-away drops
    are a standing deferred item].
  - Recipe feedstock: `zc:brick` item exists
    (`zc-items/src/lib.rs:414`) and clay → 4 clay balls loot
    exists (line 981), but **brick has no survival source**:
    smelting clay ball → brick needs the furnace, which does
    not exist. The V recipe itself is counts-only-expressible
    (3 bricks → 1 pot) under the current recipe approximation.
    Until the furnace lands the pot is creative-only in
    practice, same class as tinted glass's shard gate.
  - Plant items: most pottable plants already exist as blocks/
    items (saplings, flowers, mushrooms, fern, dead bush,
    cactus, bamboo, fungi). Missing feedstock identities:
    azalea bush / flowering azalea bush (only their *leaves*
    exist), crimson/warped roots, open/closed eyeblossom,
    golden dandelion [verify item], torchflower [verify item].
    Those potted variants cannot be filled until their plant
    lands, even if the potted state is allocated.
- **Allocation shape:** 39 states (1 empty + 38 potted), 1 item
  (`zc:flower_pot`; potted variants have **no items** — pinned,
  do not create 38 block-items), tiles: 1 pot tile + 6 azalea
  tiles + 2 roots-pot tiles new; plant crosses reuse existing
  tiles where the plant exists. Append-only: allocate the full
  39 in one descriptor wave or the family scatters across the
  registry and the interaction table becomes a archaeology
  project. No waterlogged variants (Java: not waterloggable) —
  this family is exempt from the waterlogging convention
  decision, which makes it cheaper than candle/amethyst.

## 3. Gap table

| # | Gap | Severity |
|---|---|---|
| 1 | Use-on-block seam: fill (consume), empty (return item), filled+plant = no-op, sneak-bypass | Blocker — identity |
| 2 | Multi-box model (pot body/rim/soil + plant cross/cube/stalk/bush, cropped UVs) shared by mesher/physics/raycast; duplicated extents tables drift | Blocker — identity (visual) |
| 3 | 39-state descriptor family + explicit pottable table (item ↔ potted state ↔ plant item) | High |
| 4 | Two-item loot (pot + plant) incl. piston-destroy and wash-away paths; lava no-drop | High |
| 5 | Brick survival source (furnace smelting clay ball) — recipe landable, feedstock gated | High for survival loop |
| 6 | Missing plant identities: azalea bushes, crimson/warped roots, eyeblossoms | Medium (6 of 38 variants unfillable) |
| 7 | Hoglin repellent (potted warped fungus), eyeblossom swap [verify] | Deferred with mobs |
| 8 | Structure generation (witch hut/igloo/mansion/trial chamber), trail-ruins loot | Deferred with structures |

## 4. Implementation plan (dependency-ordered)

1. **Use-on-block seam** (shared with candle/door/composter):
   dispatch on targeted block + held item before placement,
   sneak bypasses, outcome carries consume/return-item intents
   applied by the composition root. Lever toggle migrates onto
   it as the first customer; flower pot is the second and the
   first that consumes/returns items — good proving case.
2. **Shared multi-box shape model** (with stairs/candle):
   state → static box list + per-box tile/UV crop, one source
   for meshing, collision, and raycast outline; agreement test.
   Pot = body + rim boxes (collision/outline = single 6/16
   box), potted = pot boxes + plant cross/cube/stalk/bush
   (visual only, no collision/outline growth).
3. **Registry descriptor**: one table row per variant
   (`potted_key`, plant item key, model kind, tile), generating
   39 states with hardness/blast 0, opacity 0, map 0, stone
   sound, push Destroy, `has_collision`, spawn_surface false,
   sight_opaque false. Item only for the empty pot. Guard test:
   every descriptor plant item resolves; potted count == 38.
4. **Interaction arms** on the seam: empty + pottable item →
   potted state + consume (Survival); filled + empty/non-
   pottable hand → empty state + return plant item (drop if
   inventory full); filled + pottable item → refuse/no-op.
   Pin all three plus sneak-bypass in tests.
5. **Loot**: generic descriptor-driven arm returning
   `[(flower_pot, 1), (plant, 1)]`; verify piston-Destroy and
   wash paths route through loot; lava destroys silently.
6. **Recipe**: 3 `zc:brick` → 1 pot (counts-only until grid
   UI); label creative-only until furnace smelting lands the
   clay-ball → brick chain.
7. **Tiles**: copy `flower_pot`, azalea-pot ×6, roots-pot ×2
   from Faithful f32/f64; plant crosses reference existing
   tiles. 9 new tiles total.
8. **Tests**: fill/empty/no-op/sneak, consume vs Creative,
   two-item drop, piston break drops both, placement floating
   over air succeeds and survives support removal (Java
   negative — guard against a future support gate), step-onto
   collision height, map colour 0, no potted items exist.

## 5. Deferred, recorded

Structure generation and trail-ruins/village loot; hoglin
repellent consumer; eyeblossom day/night swap in pot [verify];
decorated pot (separate family); Bedrock support/waterlog
rules (explicitly not followed); villager/mason trades [verify
any pot trade].

## 6. Owner questions

1. Land the full 39-state family in one wave once the
   use-on-block seam exists, or empty pot + interaction first
   with variants following? (Recommended: one descriptor wave;
   the table is the work, the states are free.)
2. Does flower pot jump the queue as the use-on-block seam's
   proving case (consume/return), ahead of candle/composter?
3. `--` criteria: recommended only after fill/empty/no-op +
   multi-box model + two-item loot + recipe; furnace-gated
   brick source and structure generation as named deferrals,
   or held until bricks are survival-obtainable (stricter)?
