# pointed_dripstone — deep analysis

Status: absent entirely. No states, item, tiles, recipe,
or behaviour exist anywhere in the tree (grep: only the
sibling `dripstone_block` rows and the BLOCK-LIST entry).
This is not a cube: it is a 20-state tapered-column block
whose identity is four systems at once — slow growth
(renewable dripstone), cauldron dripping (renewable water
and lava), mud→clay conversion, and falling-stalactite /
stalagmite landing damage. Landing an inert NonFull box
would fake parity in exactly the class already flagged for
lever/torch/candle.

Target baseline: local structured dump, Minecraft 26.1
cross-checked against 1.21.11; both agree exactly. Wiki
semantics for growth/drips/damage. Java rules throughout;
Bedrock deltas pinned where they are clone traps.

## Minecraft spec (26.1, dump-verified; 1.21.11 identical)

- One block, **20 states**: `thickness` ×5
  (`tip_merge`, `tip`, `frustum`, `middle`, `base`) ×
  `vertical_direction` ×2 (`up` = stalagmite, `down` =
  stalactite) × `waterlogged` ×2. 26.1 block id 1105,
  states 27735–27754, default 27740; 1.21.11 block 1103,
  states 27533–27552.
- Hardness 1.5, blast resistance **3.0** (note: tougher
  than the sibling dripstone block's 1.0 — do not clone
  the sibling row), `filterLight` 0, `emitLight` 0,
  transparent, stack 64.
- Tool: `mineable/pickaxe` is speed-only. The dump has
  **no `harvestTools`** — it drops itself ×1 mined by
  hand or any tool, unlike `dripstone_block` which needs
  a pickaxe. A thrown trident breaks it instantly
  (projectile system absent here).
- Map colour 48 TERRACOTTA_BROWN [verify against
  generator data; sibling is 48]. Dedicated
  `pointed_dripstone` sound type, not generic stone.
  Note-block instrument bass drum [verify]. Non-flammable,
  not fuel, normal piston push reaction (pushing a
  stalactite breaks it loose rather than moving the
  column [verify exact piston interaction]).
- Geometry: centred tapered box, width by thickness —
  base widest, tip narrowest; exact per-thickness
  extents and heights [verify against Mojang block
  models, do not guess]. Collision matches outline.
  Ten Faithful tiles (up/down × five thicknesses),
  verified present in both f32 and f64 clones:
  `pointed_dripstone_{up,down}_{base,middle,frustum,tip,tip_merge}.png`.
  Waterlogged states reuse the same tiles.
- Placement/support: placed on a solid top face → `up`;
  under a solid bottom face → `down`. Thickness is
  derived from neighbours in the column (tip at the free
  end, base at the anchored end, frustum/middle between;
  `tip_merge` where a stalactite and stalagmite meet).
  Placing one between a stalagmite and stalactite without
  sneaking connects them into a column (stalagnate).
  Losing support: a stalagmite pops off as an item; a
  stalactite **falls as an entity** (below).
- Obtaining:
  1. **Generation:** dripstone caves clusters —
     stalactites, stalagmites, and full columns, including
     underwater (waterlogged states). Only source in
     Survival besides growth.
  2. **Growth:** renewable, see below.
  3. **Trade:** wandering trader sells 2 pointed
     dripstone for 1 emerald [verify JE terms].
  4. **Crafting consumer:** 4 pointed dripstone 2×2 →
     1 dripstone block (inventory-legal). No recipe
     produces pointed dripstone itself; the block never
     uncrafts back.
- Growth (identity 1): only a stalactite hanging
  directly under a **dripstone block with a water source
  above it** grows (JE: a waterlogged block above also
  counts since 26.1; flowing water does not). Each
  random tick on the tip: **64/5625 ≈ 1.138%** chance
  one growth step happens — mean ≈ 5 in-game days
  (100 min) per step. A step grows either the stalactite
  one block down (max length 8 [verify 7 vs 8 against
  decompiled; sources differ]) or, if a full-solid top
  face sits less than 11 blocks below the tip, a
  stalagmite one block up toward it. Neither grows if
  its tip is waterlogged / growth does not occur in
  water. Thickness states recompute as the column
  extends. The starter tip must be placed by hand — the
  substrate alone grows nothing.
- Cauldron dripping (identity 2): a stalactite whose
  support block has a **water or lava source** above it
  (any solid support, not only dripstone block; JE
  waterlogged block above counts for water, flowing
  fluid does not) drips into a cauldron up to 10 blocks
  below the tip with only air (and pass-through blocks
  like open trapdoors/ladders in JE) between. Fill is
  probabilistic per random tick [verify exact
  probabilities: water vs lava differ]; lava cauldron
  fill is the **only renewable lava**. Stalactites
  shorter than 11 also emit passive drip particles with
  no fluid above (water particles; lava particles in the
  Nether) — cosmetic only, never fills. A waterlogged
  tip produces no drips.
- Mud→clay (identity 3): mud above a block with a
  stalactite hanging underneath converts to clay,
  45/256 per random tick (mean ≈ 388 s; pinned in
  `clay.md` / `dripstone_block.md`). Not in the Nether
  [verify dimension rule].
- Damage (identity 4):
  - **Falling stalactite:** breaking the support or any
    column block drops everything below as falling
    entities. JE damage: after 2 blocks of fall,
    6 HP per block fallen (per falling block, minimum
    counted as 6 [verify exact formula]), capped at
    **40 HP**. Bedrock's 1-per-block is a bug — do not
    clone. Helmet reduces damage by ¼ at double
    durability cost [verify].
  - **Stalagmite landing:** fall damage amplified —
    `floor(2 × fall_distance − 1)` HP vs the usual
    `fall_distance − 3` [verify rounding]. Fall-immune
    mobs take none. Mobs can jump up a stalagmite up to
    4 blocks tall (pathfinding nicety, deferred).
- Negatives pinned: no XP on mine, Fortune/Silk Touch
  are no-ops on the self-drop, not a spawn surface
  [verify], does not conduct redstone (transparent),
  waterlogging does not stop mining/placement, a
  waterlogged tip neither grows nor drips.

## Current behaviour in ZaCraftntion

- Nothing: no registry states (registry is at 875 states,
  `BUILTIN_COUNT` in `crates/zc-registry/src/builtin.rs`),
  no item row, no tiles in either Faithful pack, no
  recipe. `/give pointed_dripstone` does not resolve.
- The sibling `dripstone_block` landed (state 818) as an
  inert cube; its 4→1 recipe cannot resolve because this
  block is absent, and its map colour is still the wrong
  26 (see `dripstone_block.md`).
- No cauldron block of any kind (grep: zero hits), so
  the drip identity has no target even if the column
  existed.
- Hosts that do exist: random-tick dispatch with
  caller-seeded RNG (`zc-behavior` `random_tick`, grass /
  leaves / sapling / farmland / wheat arms) — the growth
  and drip rolls have a home; falling-block entities
  exist for sand/gravel (`zc-behavior/src/falling.rs`,
  `FallingSpawn`) but are gravity-block-only, land by
  placing the block, and deal no entity damage; support
  pop exists for ground plants (delay-1 scheduled, not
  immediate).
- Geometry host is the weak point: `non_full_extents`
  (`crates/zc-meshing/src/mesher.rs`) is a single centred
  box per state with the texture stretched over the box
  face, duplicated in physics and already drifting. Ten
  thickness/direction extents could be tabled there, but
  the tapered look needs cropped UVs from the multi-box
  custom-model wave shared with candle/lever/stairs.
- Terrain has five surface biomes and no cave biomes —
  no dripstone caves, no generation, no wandering
  trader. Survival source would be none even if the row
  landed today.
- No `instrument` field, no dedicated sound group, no
  trident/projectiles, no helmet/armour.

## Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States | 20 (thickness×5 × dir×2 × waterlogged) | absent | identity |
| Static row | 1.5 / blast 3.0, pickaxe speed-only, hand drops | absent; sibling row is 1.0 blast + gate (clone trap) | data |
| Geometry | tapered box per thickness, cropped UVs | single stretched inset box host | visual identity |
| Tiles | 10 Faithful tiles, both packs | none copied | XS once allocated |
| Support/column | thickness derived, tip_merge join, sneak rule | no column logic; delay-1 plant pop only | identity |
| Growth | 64/5625 per random tick, water-over-substrate, max ~8 | random-tick host exists, no arm | identity system |
| Cauldron drips | water/lava fill ≤10 below tip; renewable lava | no cauldron, no drips | identity system |
| Mud→clay | 45/256 per random tick | mud exists, never converts | system |
| Falling damage | stalactite entity, 6/block after 2, cap 40 | falling entities place blocks, no damage | identity |
| Stalagmite landing | floor(2·fall − 1) | flat-ground formula only | identity |
| Recipe | 4 → dripstone block | unresolvable (ingredient absent) | XS after row |
| Generation/trade | dripstone caves; wandering trader | no cave biomes; creative-only | High |
| Particles | passive drips <11 tall | no particle engine | polish |

## Dependency-ordered plan

1. **Row + geometry allocation** (zc-registry +
   zc-meshing + zc-physics + zc-items): 20 states
   append-only, 1 item, 10 tiles copied to both packs;
   per-thickness extents in both duplicated tables in
   lockstep (exact extents verified from Mojang models
   first); blast 3.0, **no harvest gate**, map 48,
   random_tick true. Placement direction from clicked
   face (logs already use `hit.face`), thickness
   derivation + tip_merge join, support pop for
   stalagmites. Waterlogged allocation is the shared
   append-only convention decision — do not allocate
   dry-only states that paint the family into a corner.
2. **Recipe** (zc-items): 4 pointed dripstone →
   dripstone block, `needs_table: false`; pin the
   one-way negative.
3. **Growth arm** (zc-behavior): random-tick
   64/5625 roll on the tip, substrate + water-source
   check above, stalactite-vs-stalagmite step choice,
   length cap and 11-block stalagmite range, thickness
   recompute; seeded acceptance tests on mean pacing,
   not just single rolls.
4. **Falling + landing damage** (zc-behavior +
   zc-entities): stalactite column detach → falling
   entities with JE damage formula and 40 cap;
   stalagmite landing-surface query shared with
   slime/honey/hay (landing-surface seam), amplified
   formula. Behaviour↔entity damage channel is the
   shared blocker.
5. **Cauldron + drips** (registry + behavior): cauldron
   block + water/lava level states first (own analysis),
   then drip fill probabilities, 10-block scan,
   pass-through set, waterlogged-tip negative; mud→clay
   arm rides the same scan.
6. **Generation** (zc-terrain): dripstone-cave biome
   clusters (floors/ceilings/columns, underwater
   waterlogged) with the cave-biome architecture
   decision shared with lush/deep-dark; wandering-trader
   trade with the trading system.
7. **Polish**: drip particles with the particle engine,
   trident instant-break with projectiles, bass-drum
   instrument with the note-block field, dedicated
   sound group (no invented samples).

## Owner questions

- `--` criteria: recommended held until growth +
  falling/landing damage + recipe land (cauldron drips
  and generation can follow), or is the full renewable
  lava loop required?
- Does this jump the custom-model queue ahead of
  candle/stairs/door, given it also unlocks renewable
  lava, mud→clay, and the dripstone-block recipe?
- Waterlogged-state allocation convention (append-only,
  one-way) must be settled before step 1 — same open
  call as slab/stairs/pane families.
- Growth pacing verdict: exact Minecraft pacing is one
  step per ~5 in-game days; keep exact, or is a labelled
  faster deviation wanted for playability?

Uncertainties flagged, not invented: per-thickness model
extents, max stalactite length 7 vs 8, cauldron fill
probabilities (water vs lava), falling-damage exact
formula/minimum, stalagmite rounding, map colour and
instrument, piston interaction, trader terms — all
`[verify]` against decompiled/generator data before
implementation.
