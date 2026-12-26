# Chain — deep analysis

Scope note: in current Java (dump 26.1, and already in 1.21.11) the
old `minecraft:chain` is renamed **`minecraft:iron_chain`**, and it is
one of **9 chain blocks**: iron + copper × (4 oxidation stages ×
waxed/unwaxed). BLOCK-LIST carries all nine as separate entries
(`iron_chain`, `copper_chain`, `exposed_/weathered_/oxidized_`, and the
four `waxed_*`); this file is the family analysis, iron-first. Do not
allocate a `zc:chain` key — the Minecraft name is `iron_chain` since
1.21.9, and a legacy alias would be a second identity for one block.

## 1. Minecraft spec (Java, dump-verified 26.1 + 1.21.11)

- All nine blocks share one static row (26.1 ids 350–358; 1.21.11 ids
  349–357, identical values): hardness **5.0**, blast **6.0**,
  `mineable/pickaxe`, transparent, emission **0**, filterLight **0**,
  stack 64, self-drop. Harvest gate is **any pickaxe** — all seven
  pickaxes in `harvestTools`, wooden and golden included; broken by
  hand or another tool it drops nothing. Same gate class as iron
  bars, not iron block's stone-tier gate — do not clone the metal
  storage-block row.
- States per block: `axis` (x/y/z) × `waterlogged` (bool) = **6
  states**, default `axis=y, waterlogged=false`. Family total:
  9 blocks × 6 = **54 states**, 9 items, **5 tiles** (iron + 4 copper
  stages; waxed shares the stage tile — wax is invisible, exactly
  like the copper cube family).
- Placement: **clicked face decides the axis**, log-style — top/bottom
  face → `axis=y`, east/west face → `axis=x`, north/south face →
  `axis=z`. No support requirement at all: a chain floats in mid-air,
  support loss never breaks it, and it can be placed against any
  surface including another chain (that is how vertical runs extend).
  Pin the float negative; do not copy torch/plant pop behaviour.
- Waterlogging: placing into a water source, or bucketing water onto
  it, sets `waterlogged=true` and the cell holds water (flows out,
  swimmable, bucket-retrievable). This is a real Java state, unlike
  end rod's Bedrock-only trap.
- Shape/collision (dump `blockCollisionShapes`, identical both
  versions): one centred box per axis, full cell length along the
  axis, cross-section **13/32..19/32** (width 6/32 = 3/16, faces
  3/32 from centre — the only vanilla collision box off the pixel
  grid). Axis y: `[13/32,0,13/32]..[19/32,1,19/32]`; x and z are the
  rotations. Collision is real and walkable: a horizontal chain one
  block above ground can be walked over, two above it blocks passage;
  a vertical chain blocks head-on travel but can be skirted (player
  width 0.6 fits beside the 3/16 column inside one cell).
- Model: two crossed planes along the axis (like a rotated cross
  plant), cutout alpha, links interlocking visually with the chain
  segment above/below. Same-axis neighbours read as one continuous
  chain; perpendicular neighbours do **not** connect — there is no
  connection state, the axis alone is the whole geometry. The tile
  is a vertical link strip; horizontal axes rotate the model, they
  do not use a second texture.
- Pistons push and pull chains in any orientation without breaking
  (normal push reaction). Chains do not stick to each other when
  pushed (no slime/honey adhesion identity).
- Redstone: non-conductive (transparent), emits nothing. Comparator
  reading a container *through* a chain is **Bedrock-only** — clone
  trap, do not implement in Java parity.
- Suspended blocks: bells, hanging signs and lanterns (normal, soul,
  copper) hang from the bottom of a vertical chain; the lantern's
  own chain stub connects seamlessly. This is placement/support
  semantics of those blocks, not chain state — but chain is their
  sturdy-face provider, so the sturdy-face predicate must answer
  true for a chain's bottom face [verify exact sturdy-face set].
- Recipes (dump `recipes.json` verified):
  - Iron chain: iron nugget / iron ingot / iron nugget, vertical
    column, shaped → **1**. Needs a crafting table (3 tall).
  - Copper chain: copper nugget / copper ingot / copper nugget → 1.
  - Waxed variants: stage chain + honeycomb, shapeless → waxed.
    Only the unwaxed, unoxidized copper chain is craftable directly;
    exposed/weathered/oxidized are reached by oxidation (or waxing a
    stage reached by oxidation). No uncrafting, no nugget refund.
  - Consumer: hanging signs take **iron chain only** (2 chains + 6
    matching stripped log/stem/bamboo → 6 signs). Copper chains were
    briefly accepted in a 1.21.9 snapshot and reverted — do not wire
    copper into the sign recipe.
- Copper oxidation: unwaxed copper chains age through the four stages
  under the same neighbour-aware random-tick engine as copper cubes
  (64/1125 gate, Manhattan-4 scan, fresher neighbour blocks, squared
  ratio, 0.75 unaffected factor — pinned in `copper_block.md` /
  `cut_copper.md`). Waxed chains are frozen and invisible to
  neighbours' scans. Axe scrape removes wax, then one oxidation
  stage; honeycomb use waxes in place. Axis and waterlogged survive
  every stage transition.
- Generation (iron only): bastion treasure rooms (always above the
  magma cube spawner; also 2–10 in generic bastion chests at 24.4%),
  some Nether ruined portals, mineshaft bridge supports (vertical
  pillar to the ceiling, lowest link replaced by oak/dark-oak fence),
  trial-chamber hanging platforms. Copper chains generate in trial
  chambers [verify which rooms/stages].
- Sound: dedicated `chain` type (`block.chain.*`, break/place volume
  0.5 pitch 0.8, step 0.15) — not generic metal. Map colour and
  note-block instrument [verify — not in dump; do not guess from the
  iron-block row]. Non-flammable, does not catch from lava, not a
  beacon base, not fuel.

## 2. ZaCraftntion today

- **Absent entirely**: no states, no items, no tiles in either
  bundled Faithful pack, no recipe. `grep chain crates/` finds only
  chain command blocks (states 100–111) — a naming collision to keep
  out of every future search and descriptor. BLOCK-LIST entries for
  all nine chains are unmarked.
- Faithful tiles verified present in both sparse clones:
  `iron_chain.png`, `copper_chain.png`, `exposed_copper_chain.png`,
  `weathered_copper_chain.png`, `oxidized_copper_chain.png` (32×32 /
  64×64, single frame, cutout alpha). 5 tiles serve all 54 states.
- Ingredient chain is half-built: `zc:iron_ingot` exists, but there
  is **no iron nugget item** (gold nuggets exist via nether gold
  ore; iron nugget was never added), no copper ingot, no copper
  nugget, no honeycomb. So even the iron recipe cannot resolve
  today; copper and waxed are two items further away. No furnace
  means ingots themselves are creative-fed.
- Infrastructure that already fits:
  - Clicked-face axis placement exists for logs in `try_place`
    (`crates/zc-sim/src/interaction.rs`, top/bottom→y, east/west→x,
    south/north→z) — chain axis is the identical mapping, one more
    arm, no new placement context.
  - Waterlogged state precedent exists (leaves 28-state families,
    mangrove roots dry/wet pair), but no general waterlogging
    convention: placing into water does not set it, bucketing does
    not exist, and the fluid engine does not read a waterlogged flag
    as a water source. Chain would be the first *placed-in-water*
    waterlogged block if landed naively.
  - NonFull extents exist in meshing (`non_full_extents`) and physics
    (`non_full_shape`) but as duplicated per-state tables with an
    8/16 fallback cube — three axis boxes × 9 blocks must be added
    in lockstep to both, or this lands on the shared extents/model
    work. The 13/32..19/32 box is exactly representable in f32.
  - Cross-plant meshing exists (saplings/flowers) but is vertical
    only; a horizontal chain needs the crossed planes rotated to
    lie along x/z, and the vertical chain's planes run the full
    cell height. No rotated-cross or UV-rotation path exists yet —
    an inset box with the link tile stretched over it is precisely
    the lever/lantern defect class Marwan flagged 2026-12-26.
  - Piston push/pull of a Normal-reaction block already works;
    nothing chain-specific needed there.
- Consumers absent: lantern exists only as the hanging form (state
  19, floats on ground) with no hanging-placement rule to consume a
  chain; no bell, no hanging sign, no soul/copper lantern. The
  sturdy-face predicate does not exist as data.
- Copper context: copper cube/cut/chiseled/grate rows landed static
  (wave 41) with **no oxidation engine, no waxed rows, no
  honeycomb/scrape seam** — copper chains must join that descriptor
  family when it is built, not grow a chain-only ageing arm. The
  substring `contains("copper")` props arm is a shadowing trap: it
  would paint chains blast 6.0/map 15/stone-tier gate, and the gate
  would be wrong (any pickaxe, hardness 5.0 not 3.0).

## 3. Gap table

| Area | Minecraft | Ours | Severity |
|---|---|---|---|
| Existence | 9 blocks, 54 states, 9 items, 5 tiles | absent entirely | identity |
| Axis placement | clicked face, log mapping | log arm exists, chain arm missing | identity |
| Model | crossed planes along axis, cutout, rotated | no rotated cross; stretched-box fake risk | visible |
| Collision | 13/32..19/32 centred box, walkable, skirt-able | 8/16 fallback cube if naively landed | physics |
| Waterlogged | real state, holds/flows water | flag precedent only, no fluid semantics | medium |
| Support | floats, never pops; suspends lantern/bell/sign | floats by default; consumers absent | medium |
| Recipe | nugget/ingot/nugget column → 1 | iron nugget item missing; copper chain items missing | survival hole |
| Oxidation/wax | neighbour-aware ageing, wax, scrape | no engine (shared copper gap) | identity (copper) |
| Harvest | any pickaxe incl. wood/gold, 5.0/6.0 | trivial row, gate trap vs copper arm | data |
| Generation | bastion/mineshaft/trial/ruined portal | no structures | survival hole |
| Sound/map/instrument | dedicated chain type; map/instrument [verify] | no Chain sound group; no instrument field | polish |

## 4. Plan (dependency-ordered)

1. **Descriptor first**: one chain family table (material iron/copper,
   stage, waxed) shared with the copper oxidation descriptor from
   `copper_block.md` — explicit member set, never substring matching,
   so ore/raw/command-block keys can never leak in. Iron is the
   non-ageing row of the same table.
2. **Rows**: 54 states (axis × waterlogged per block, default
   y/dry), 9 items, 5 Faithful tiles both packs, props 5.0/6.0,
   any-pickaxe gate (`ToolTier::Wood` + requires-correct-tool),
   opacity 0, spawn_surface false, push Normal, non-flammable.
   Pin tests naming hardness/gate/default state per material.
3. **Placement arm** in `try_place` reusing the log axis mapping;
   test matrix six clicked faces → three axes, including extending
   a run by clicking an existing chain. No support gate — test that
   removing the block above leaves the chain floating.
4. **Geometry**: three axis extents (13/32..19/32) in meshing +
   physics in lockstep with an agreement test (farmland lesson);
   crossed-plane model rotated per axis with cutout layer. Land on
   the shared multi-box/rotated-model infrastructure with
   torch/lantern/lever if timing allows; do not ship the stretched
   inset box as parity.
5. **Waterlogging**: decide the general convention (placed-in-water
   sets the flag, flag = water source for flow/swim/bucket) with
   the slab/stairs/door families before allocating behaviour; chain
   is a clean proving case because it has no other state. Until
   then the flag is data-only and must be labelled as such.
6. **Survival chain**: iron nugget item + ingot⇄9 nuggets recipes,
   then the column recipe (shaped crafting or labelled ingredient
   approximation — owner question shared with other shaped recipes).
   Copper ingot/nugget + honeycomb wait on smelting/bees; waxed
   recipes land with honeycomb.
7. **Oxidation/wax/scrape** with the copper engine wave: stage
   transitions preserve axis+waterlogged, waxed frozen and
   scan-invisible, axe scrape and honeycomb use on the use-on-block
   seam. Acceptance: lone copper chain oxidizes on the same pacing
   as a lone copper block; waxed neighbour does not count in scans.
8. **Consumers**: sturdy-face data + lantern hanging placement
   (chain bottom qualifies), bell and hanging sign when they land;
   hanging-sign recipe iron-chain-only. Generation with structures
   (bastion/mineshaft/trial), iron chains only except trial copper
   [verify].

## 5. Owner questions

- Land iron chain alone first (recipe reachable once iron nugget
  exists) and copper chains with the oxidation wave, or all nine
  rows at once as static creative blocks? Recommendation: iron
  first with geometry; copper rows join the copper descriptor so
  they are never static-forever by accident.
- Waterlogged allocation now (54 states, flag data-only until fluid
  semantics) vs dry-only 27 states and a later append? Append-only
  ids make dry-only a permanent split; recommendation: allocate
  waterlogged now, label behaviour deferred.
- `--` criteria: recommended after axis placement + crossed-plane
  model + exact collision + recipe for iron; copper additionally
  after oxidation/wax/scrape. Generation and hanging consumers as
  named deferrals, not blockers.
- Shaped column recipe vs ingredient-count approximation until the
  crafting grid exists (shared with hanging sign, grindstone slab,
  etc.).
