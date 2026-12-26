# Copper Chain — deep analysis

Scope note: `minecraft:copper_chain` is the unoxidized, unwaxed member
of the 8-block copper-chain family (4 oxidation stages × waxed/
unwaxed), itself part of the 9-block chain family analysed
iron-first in `iron_chain.md`. This file pins what is specific to the
copper member — oxidation identity, recipe feedstock, and the traps
of landing it on top of the static copper-cube rows — and restates
the shared chain spec so it can be implemented without cross-reading.
BLOCK-LIST carries all eight copper chains as separate entries;
`iron_chain` is marked studied, the eight copper entries are not.

## 1. Minecraft spec (Java, dump-verified 26.1 + 1.21.11)

- Static row (26.1 block id 351, states 8252–8257, default 8255;
  1.21.11 id 350, states 8051–8056 — identical values): hardness
  **5.0**, blast **6.0**, `mineable/pickaxe`, transparent, emission
  **0**, filterLight **0**, stack 64, self-drop (item 401 in 26.1).
  Harvest gate is **any pickaxe** — all seven pickaxes in
  `harvestTools` (wooden, copper, stone, golden, iron, diamond,
  netherite); hand or another tool drops nothing. This is the iron-
  bars gate class, **not** the copper-cube stone-tier gate and not
  hardness 3.0 — the single most likely clone error (see §2).
- States: `axis` (x/y/z) × `waterlogged` (bool) = **6 states**,
  default `axis=y, waterlogged=false`. Copper family total:
  8 blocks × 6 = **48 states**, 8 items, **4 tiles** (one per stage;
  waxed shares the stage tile — wax is invisible). With iron:
  54 states / 9 items / 5 tiles.
- Placement: **clicked face decides the axis**, log-style —
  top/bottom face → `axis=y`, east/west → `axis=x`, north/south →
  `axis=z`. No support requirement: floats in mid-air, support loss
  never breaks it, placeable against any surface including another
  chain (vertical runs extend by clicking the chain below/above).
  Pin the float negative; no torch/plant pop behaviour.
- Waterlogging is a real Java state: placing into a water source or
  bucketing water onto it sets `waterlogged=true`; the cell holds
  water (flows out, swimmable, bucket-retrievable).
- Shape/collision (dump `blockCollisionShapes`, verified 26.1):
  one centred box per axis, full cell length along the axis,
  cross-section **13/32..19/32** (0.40625..0.59375, width 3/16 — the
  only vanilla collision box off the pixel grid). Axis y:
  `[13/32,0,13/32]..[19/32,1,19/32]`; x/z are the rotations.
  Collision is real: a horizontal chain one block above ground is
  walkable, two above it blocks passage; a vertical chain blocks
  head-on travel but can be skirted (player width 0.6 fits beside
  the 3/16 column in one cell).
- Model: two crossed planes along the axis (rotated cross-plant),
  cutout alpha, links interlocking with the segment above/below.
  Same-axis neighbours read as one continuous chain; perpendicular
  neighbours do **not** connect — no connection state, axis is the
  whole geometry. One vertical link-strip tile; horizontal axes
  rotate the model, no second texture.
- Oxidation identity (the reason this block exists separately):
  unwaxed copper chain ages copper → exposed → weathered →
  oxidized under the same neighbour-aware random-tick engine as
  copper cubes (64/1125 gate, Manhattan-4 scan, fresher neighbour
  blocks ageing, squared ratio, 0.75 unaffected factor — pinned in
  `copper_block.md`). **Axis and waterlogged survive every stage
  transition.** Waxed chains are frozen and invisible to neighbours'
  scans. Axe scrape removes wax first, then one oxidation stage per
  use; honeycomb use waxes in place. Only this unoxidized unwaxed
  stage is craftable; exposed/weathered/oxidized are reached only
  by ageing (then optionally waxed).
- Recipes (dump `recipes.json` verified 26.1):
  - Copper chain: copper nugget / copper ingot / copper nugget,
    vertical shaped column → **1** (needs crafting table, 3 tall).
  - Waxed copper chain: copper chain + honeycomb, shapeless → 1.
  - Copper nugget: 1 copper ingot → 9 (shapeless); 9 nuggets →
    ingot. Net chain cost ≈ 1.22 ingots.
  - Consumer negative: hanging signs take **iron chain only**;
    copper chains were briefly accepted in a 1.21.9 snapshot and
    reverted — never wire copper chain into the sign recipe.
- Pistons push/pull in any orientation without breaking (normal
  push reaction); chains do not stick to each other (no slime/honey
  adhesion identity). Redstone: non-conductive, emits nothing;
  comparator-through-chain is Bedrock-only, do not implement.
- Suspended blocks: bells, hanging signs and lanterns (normal,
  soul, copper) hang from the bottom of a vertical chain — chain is
  their sturdy-face provider [verify exact sturdy-face set].
- Generation: copper chains generate in trial chambers [verify
  which rooms/stages]; no other natural source. Iron-chain
  structures (bastion/mineshaft/ruined portal) do not contain
  copper chains.
- Sound: dedicated `chain` type (`block.chain.*`, break/place
  volume 0.5 pitch 0.8, step 0.15) — not generic metal, not copper.
  Map colour and note-block instrument [verify — not in dump; do
  not guess from the copper-cube row, whose stage map colours are
  themselves unverified per `copper_block.md`]. Non-flammable, does
  not catch from lava, not a beacon base, not fuel.

## 2. ZaCraftntion today

- **Absent entirely**: no states, no item, no tile in either bundled
  Faithful pack, no recipe. `grep chain crates/` finds only chain
  command blocks — a naming collision to keep out of descriptors.
- Faithful tile verified in both sparse clones:
  `copper_chain.png` (32×32 / 64×64, single frame, alpha extrema
  0..255 — true cutout). Stage tiles `exposed_/weathered_/
  oxidized_copper_chain.png` likewise present; 4 tiles serve all
  48 copper-chain states.
- **Substring trap, live today**: the props arm
  `_ if key.contains("copper")` (`crates/zc-registry/src/builtin.rs`)
  paints blast 6.0 / map 15 / Metal / **stone-tier gate**. Blast
  happens to be right; the gate is wrong (any pickaxe), map 15 is
  unverified for chains, and hardness must be set 5.0 at the def,
  not inherited from the 3.0 copper cubes. A naive `opaque_cube`
  row would additionally make it opaque, full-collision and a
  redstone conductor — every identity axis inverted. The chain
  family needs an explicit arm **before** the substring arm, or
  better, the explicit-member-set copper descriptor
  `copper_block.md` already calls for.
- Copper context: cube/cut/chiseled/grate rows for all 4 stages
  plus waxed variants landed static (waves 41+), with **no
  oxidation engine, no honeycomb/scrape use seam** — Marwan's
  2026-12-26 decision is registration first, systems later, so
  copper chains landing as static rows is consistent, but they must
  join the future oxidation descriptor, never grow a chain-only
  ageing arm.
- Feedstock absent: no `zc:copper_ingot`, no `zc:copper_nugget`,
  no `zc:honeycomb` item (only `honeycomb_block` exists). Raw
  copper block/ore exist but dead-end without smelting. So the
  recipe cannot resolve today; the block would be creative-only
  until smelting + nugget + honeycomb (bees) land.
- Infrastructure that already fits:
  - Clicked-face axis placement exists for logs in `try_place`
    (`crates/zc-sim/src/interaction.rs`: Up/Down→y, East/West→x,
    South/North→z) — chain axis is the identical mapping, one more
    arm via a `chain_family_state`-style lookup, no new placement
    context.
  - Waterlogged precedent exists (leaves families, mangrove roots)
    but no general convention: placing into water does not set it,
    no bucketing, fluid engine ignores the flag. Chain would be a
    clean proving case (no other state) when the convention lands.
  - `BlockShape::NonFull` exists, but extents live in duplicated
    meshing/physics tables with an 8/16 fallback cube — three axis
    boxes (13/32..19/32, exactly representable in f32) must be
    added to both in lockstep, or land on the shared extents/model
    work. Cross-plant meshing is vertical-only; horizontal chains
    need the crossed planes rotated to lie along x/z. A stretched
    inset box is precisely the lever/lantern defect class Marwan
    flagged 2026-12-26 — do not ship it as parity.
  - Piston push/pull of a Normal-reaction block already works.
- Consumers absent: lantern is hanging-form-only with no
  hanging-placement rule; no bell, hanging sign, soul/copper
  lantern; no sturdy-face predicate as data.

## 3. Gap table

| Area | Minecraft | Ours | Severity |
|---|---|---|---|
| Existence | 8 copper blocks, 48 states, 8 items, 4 tiles | absent entirely | identity |
| Harvest | any pickaxe incl. wood/gold/copper, 5.0/6.0 | substring arm gives stone-tier gate | data trap |
| Axis placement | clicked face, log mapping | log arm exists, chain arm missing | identity |
| Model | crossed planes along axis, cutout, rotated | no rotated cross; stretched-box fake risk | visible |
| Collision | 13/32..19/32 centred box, walkable, skirt-able | 8/16 fallback cube if naively landed | physics |
| Oxidation/wax | neighbour-aware ageing, wax, scrape | no engine (shared copper gap, deferred by owner) | identity |
| Waterlogged | real state, holds/flows water | flag precedent only, no fluid semantics | medium |
| Recipe | nugget/ingot/nugget column → 1 | copper ingot/nugget/honeycomb items missing | survival hole |
| Support | floats, never pops; suspends lantern/bell/sign | floats by default; consumers absent | medium |
| Generation | trial chambers [verify rooms/stages] | no structures | survival hole |
| Sound/map/instrument | dedicated chain type; map/instrument [verify] | no Chain sound group; no instrument field | polish |

## 4. Plan (dependency-ordered)

1. **Descriptor first**: one chain family table (material
   iron/copper, stage 0–3, waxed bool, key, tile) merged into the
   explicit-member-set copper oxidation descriptor — never
   substring matching, so ore/raw/command-block keys cannot leak
   in. Iron is the non-ageing row of the same table.
2. **Rows**: 48 copper states (axis × waterlogged, default y/dry),
   8 items, 4 Faithful tiles both packs, props 5.0/6.0,
   any-pickaxe gate (`ToolTier::Wood` + requires-correct-tool),
   opacity 0, Cutout, spawn_surface false, push Normal,
   non-flammable. Explicit props arm ahead of `contains("copper")`.
   Pin tests: hardness, gate (wooden pickaxe harvests, hand does
   not), default state, waxed shares stage tile.
3. **Placement arm** in `try_place` reusing the log axis mapping;
   test matrix six clicked faces → three axes, extending a run by
   clicking an existing chain, and the float negative (removing
   the block above leaves the chain in place).
4. **Geometry**: three axis extents (13/32..19/32) in meshing +
   physics in lockstep with an agreement test (farmland lesson);
   crossed-plane model rotated per axis, cutout layer. Land on the
   shared multi-box/rotated-model infrastructure with
   torch/lantern/lever if timing allows.
5. **Waterlogging**: allocate the flag now (append-only ids make
   dry-only a permanent split); behaviour with the general
   convention (placed-in-water sets flag, flag = water source).
   Label data-only until then.
6. **Survival chain**: copper ingot (smelting) + copper nugget
   item + ingot⇄9 nuggets, then the column recipe (shaped or
   labelled ingredient approximation — shared owner question).
   Honeycomb + waxed recipes wait on bees/use seam.
7. **Oxidation/wax/scrape** with the copper engine wave: stage
   transitions preserve axis+waterlogged, waxed frozen and
   scan-invisible, axe scrape and honeycomb on the use-on-block
   seam. Acceptance: lone copper chain ages on lone-copper-block
   pacing; waxed neighbour does not count in scans; scrape chain
   waxed-oxidized → oxidized → weathered → exposed → copper.
8. **Consumers/generation**: sturdy-face data + lantern hanging
   placement (chain bottom qualifies), bell/hanging sign when they
   land (sign recipe iron-chain-only), trial-chamber generation
   with structures.

## 5. Owner questions

- Land all eight copper chains as static rows now (registration
  first, per 2026-12-26 decision) alongside iron, or hold copper
  until the oxidation wave so they are never static-forever by
  accident? Recommendation: rows now inside the shared descriptor,
  ageing named as the deferred system.
- Waterlogged allocation now (48 states, flag data-only) vs
  dry-only 24 and a later append? Recommendation: allocate now.
- `--` criteria: recommended after axis placement + crossed-plane
  model + exact collision + recipe + oxidation/wax/scrape;
  generation and hanging consumers as named deferrals.
- Shaped column recipe vs ingredient-count approximation until the
  crafting grid exists (shared with iron chain, hanging sign).
