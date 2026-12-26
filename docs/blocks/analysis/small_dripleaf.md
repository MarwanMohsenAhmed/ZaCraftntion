# small_dripleaf — deep analysis

Status: absent entirely (no states, item, tiles, or
behaviour; `grep dripleaf crates/` is empty — the big
sibling is also absent, see `big_dripleaf.md`). It is
not a ground-plant cross: it is a **two-block-tall**
plant (`half` lower/upper) with a conditional support
rule (clay/moss dry, dirt-family only underwater),
shears-only harvest, and a one-way bone-meal
conversion into big dripleaf. Cloning a flower/sapling
row would get height, support, loot, and identity
wrong at once. Allocation: **16 states / 1 item /
4 tiles** (`small_dripleaf_top`, `small_dripleaf_side`,
`small_dripleaf_stem_bottom`, `small_dripleaf_stem_top`;
all verified single-frame in Faithful f32 32×32 and
f64 64×64, none bundled in either pack).

Target baseline: local structured dump, Minecraft 26.1
cross-checked against 1.21.11 (identical rows), Wiki
for behaviour. Conflict order: official > dump > Wiki.

## Minecraft spec (26.1, dump-verified; 1.21.11 identical)

- Block 1119 (26.1), states 27903–27918 (**16**):
  `facing` (north/south/west/east) × `half`
  (upper/lower) × `waterlogged`. Default state 27906
  (north/lower/dry). Item 269, stack 64. The two cells
  always share `facing`; `waterlogged` is per-cell
  (lower can be wet with dry upper at a shoreline).
- Hardness **0.0**, blast **0.0** — instant break with
  anything (0.05 s). Dump material `default`: no
  mineable tag, no harvest gate for *breaking*; shears
  are the loot gate only (below). `emitLight` 0,
  `filterLight` 0, transparent, map colour **7 PLANT**,
  note instrument harp (default), dedicated
  `small_dripleaf` sound type (big-dripleaf samples).
- Collision: **none** in either half (dump
  `blockCollisionShapes` shape 0 = empty for all 16
  states; `boundingBox: empty`). Outline is the plant
  model: thin stem in the lower cell, stem + flat leaf
  plate in the upper, rotated by `facing`. Exact
  outline extents [verify Mojang model] — do not
  guess; it is targetable despite no collision.
- Flammable **yes**, catches fire from lava **no**
  (Wiki). Ignite/burn odds [verify FireBlock table —
  plant class is commonly 60/100, do not assume].
  Piston push **breaks** it (Destroy reaction) with
  **no drop**. Not redstone-conducting [verify].
  Push/pop/fluid wash-away all drop nothing.
- **Placement (conditional support, identity):** two
  cells atomically — lower on the support, upper in
  the cell above, which must be replaceable (air or
  water). `facing` = opposite the placer's look
  direction (Wiki state table). Support rule splits:
  - **Dry-legal:** clay, moss block (pale moss is in
    the underwater list below, *not* dry-legal
    [verify — Wiki lists it only underwater]).
  - **Underwater-only:** dirt, coarse dirt, farmland,
    grass block, podzol, rooted dirt, mycelium,
    muddy mangrove roots, mud, pale moss block —
    legal only when the plant cell is in water
    (lower half waterlogged on placement).
  Refused outright on dry dirt/grass — the inverse of
  every sapling/flower we have. No light requirement;
  does not grow or spread on its own (no random tick).
- **Survival:** support loss (block under removed or
  moved) breaks both halves, no drop. Whether
  draining the water from a dirt-supported plant pops
  it follows from the same can-survive predicate
  [verify decompiled — pin before coding; the
  waterlogged bit alone may keep it alive].
  Breaking either half removes both; exactly one
  loot roll total, never one per half.
- **Loot (shears-only):** dump `drops: []` is the
  trap — mined with **shears** it drops 1 small
  dripleaf item; any other tool/hand, piston,
  support pop, explosion, or fluid wash drops
  **nothing**. Silk Touch does not substitute
  [verify]. This is the renewable-economics pin:
  the item cannot be farmed, only sheared from
  generation or bought.
- **Bone meal (one-way conversion, identity):** using
  bone meal on either half consumes the small
  dripleaf and grows a **big dripleaf 2–5 blocks
  tall** in its place (random height, capped by
  headroom [verify exact cap/refusal when blocked]),
  facing preserved [verify]. Irreversible — no route
  back from big to small. Bone meal does not
  duplicate the small plant, so it is not farmable.
- **Source:** lush-cave generation only (clay pools /
  moss, beside big dripleaf) plus wandering trader
  (6% offer, 2 for 1 emerald, 5 in stock — the only
  renewable source). No crafting recipe.
- **Consumers:** composter **30%** (item-side);
  tags `lush_plants_replaceable`,
  `azalea_log_replaceable` (generation replaces it —
  not player-replaceable). Potted variant does not
  exist (not in the 39-block pot family).

## Current ZaCraftntion behaviour

- Nothing: no registry rows, no `zc:small_dripleaf`
  item, no tiles in either Faithful pack, big
  dripleaf sibling absent (its 32+8 states are the
  bone-meal target — conversion has nowhere to go).
- Placement seam cannot express it: `try_place`
  (`crates/zc-sim/src/interaction.rs`) writes exactly
  one cell/one `BlockEdit`, places the hotbar state
  verbatim except command-block/piston/log/leaves
  orientation arms; no two-cell atomic placement, no
  headroom check, no facing-from-look-opposite arm
  for plants, sneak-blind.
- Support predicates are the wrong shape:
  `sapling_can_survive_on` (builtin.rs:1673) is a
  stale hard-coded id list (dirt family + muddy
  roots + mud; clay 672, moss 817, pale moss 863,
  farmland, mycelium all landed but absent from it),
  and `is_ground_plant` is a hard-coded id range
  621..=642 that silently excludes appended plants.
  Neither can express "clay/moss dry, dirt-family
  only if this cell is water" — the predicate needs
  the plant cell's fluid, not just the support id.
  Ground-plant pop (`step_ground_plant`) is
  schedule-delayed and lootless except dead bush.
- Shears do not exist as an item: `ToolTag::Shears`
  is declared (registry lib.rs:164) and cobweb
  already keys on it, but `zc-items` has only
  pick/axe/shovel/hoe × 5 tiers — no `zc:shears`,
  so the loot gate is unpayable. `resolve_loot`
  does receive `held`, so a shears arm is
  expressible once the item exists; interim must be
  drop=None, never self-drop (free item Minecraft
  charges shears for).
- Bone meal item exists (`zc:bone_meal`) but is
  inert: no use-on-block seam (`try_place` hard-codes
  only the lever toggle), so conversion, like every
  bone-meal behaviour, is inexpressible today.
- Waterlogging is flag-precedent only (leaves/roots
  hand-paired keys, no fluid-in-cell semantics), so
  a wet lower half would displace water instead of
  coexisting with it; placing *into* a water cell
  works only because fluids are `replaceable`.
- Geometry: meshing is single-box/Cross diagonal
  quads with duplicated meshing/physics extents
  tables; a stem+leaf-plate model rotated by facing
  with cropped UVs is the multi-box fake class
  (lever/candle). Cross quads would be visibly wrong
  (leaf is horizontal, not diagonal).
- No lush caves (terrain has no lush biome, clay
  pools, or cave vegetation), no wandering trader
  or trades, no composter. Creative-only dead end
  until generation/trader land.

## Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Rows/item/tiles | 16 states, 1 item, 4 tiles | absent | M |
| Two-cell placement | atomic lower+upper, headroom, facing opposite look | one cell verbatim | L (identity) |
| Conditional support | clay/moss dry; dirt-family underwater only | stale soil list, no fluid input | L (identity) |
| Shears loot | shears → 1 item; else nothing | no shears item; dump drops [] trap | M |
| Bone-meal conversion | → big dripleaf 2–5 tall, one-way | bone meal inert, big sibling absent | L (identity) |
| Partner removal | break/pop either half, both go, one roll | single-cell break, delayed lootless pop | M |
| Waterlogging | per-cell wet/dry, flows/swims as water | flag only, displaces water | M |
| Model | stem + horizontal leaf, facing-rotated | Cross/single-box only | M |
| Source | lush caves, wandering trader 2/emerald | neither exists | M |
| Consumers | compost 30% | no composter | S |

## Plan (dependency order)

1. Shared two-cell partner seam (with doors/beds/
   tall flowers/pitcher crop): atomic place with
   headroom + replaceable-upper check, break/pop
   either half removes both with one loot roll,
   same-facing validation. Immediate neighbour
   update so the upper never floats a tick.
2. Rows: 16 states (facing×half×waterlogged —
   allocate the wet half now, append-only), item,
   4 Faithful tiles, props (0/0, map 7, filterLight
   0, Destroy push, drop=None interim, flammability
   from verified FireBlock odds, harp/dedicated
   sound when fields exist). Guard test: appended
   plant not captured by `is_ground_plant` range or
   generic plant props arm.
3. Conditional support predicate as data (dry set
   vs underwater set, reading plant-cell fluid),
   wired into placement refusal + survival pop;
   pin the drain-water case from decompiled source
   before coding it. Reuse for big dripleaf's soil
   list where they overlap — note big is dry-legal
   on the full dirt list, small is not (clone trap).
4. Shears item (2 iron ingots, durability 238
   [verify]) + loot arm: shears → 1 item, else
   nothing, on either half; piston/pop/explosion/
   wash stay lootless. Pin tests for each path.
5. Multi-box model in the shared geometry wave:
   stem + leaf plate, facing rotation, cropped UVs,
   outline ≠ collision (empty collision both
   halves), shared meshing/physics/raycast extents.
6. Use-on-block seam: bone-meal conversion to big
   dripleaf (needs big sibling rows first; random
   height 2–5 capped by headroom, facing preserved,
   consumed even if height is minimal [verify
   blocked-headroom refusal]), sneak-bypass.
7. Waterlogging semantics with the shared
   fluid-in-cell convention (wet half flows/swims/
   buckets as water; shoreline mixed halves).
8. Lush-cave generation (clay pools, moss, dripleaf
   clusters) + wandering-trader offer; composter
   30% with the composter wave.

## Owner questions

- Land with big dripleaf as one dripleaf wave
  (conversion needs the sibling), or small first as
  a creative-only decoration?
- `--` criteria: recommended after two-cell
  placement + conditional support + shears loot +
  bone-meal conversion + model land; generation/
  trader/compost as named consumers.
- Verify before coding: pale moss dry-legal or
  underwater-only, drain-water pop, bone-meal
  headroom cap/refusal, flammability odds, Silk
  Touch interaction, outline extents.
