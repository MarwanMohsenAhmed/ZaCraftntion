# jungle_sapling — deep analysis and exact-parity plan

Status: studied, not implemented. Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 `blocks.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Sapling" / "Jungle
Tree" / "Tree" (knowledge, accessed via prior waves 2026-12-25; values
not in the dump are flagged), `docs/blocks/analysis/oak_leaves.md`
(random-tick, decay, loot), and current ZaCraftntion code cited inline.
Uncertainties are marked **[verify]** rather than invented.

## 0. Verdict in one paragraph

Jungle sapling does not exist in ZaCraftntion at all — no block, no
item, no tile — and neither do its prerequisites: jungle log/leaves,
a cross-model (X-plane) meshing shape, plant support/pop-off rules, or
any sapling growth engine (even oak sapling is only a loot item,
`zc:oak_sapling` material in `crates/zc-items/src/lib.rs:153`, with no
block to plant). The block itself is tiny (2 states, instant break, no
collision); the real work is the shared sapling system it shares with
every species — stage growth on random tick, light/support rules,
bone meal, and a tree-structure placer — plus jungle's two tree forms:
small jungle tree from one sapling and the 2×2 mega jungle tree, the
only mega tree besides dark oak/spruce/pale oak. Cocoa and vines are
worldgen decorations of jungle trees, **not** sapling-growth output
(cocoa **[verify]** below); do not attach them to growth.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:jungle_sapling`, block + item, stack 64 | data (id 28) |
| Hardness | 0.0 (instant break, any tool/hand) | data |
| Blast resistance | 0.0 | data (`resistance`) |
| Luminous / light filter | emission 0, `filterLight` 0 (fully transparent to light) | data |
| Collision | none (`boundingBox: empty`); entities walk through | data |
| Shape / model | cross model: two diagonal quads (X from above), cutout alpha; targeting box is a centred column approx. 0.375 wide × 0.75 high **[verify exact box]** | Wiki model knowledge |
| Waterloggable | no; flowing water breaks it and drops the item | Wiki |
| Flammable | ignite/burn odds 30/60 class (plants) **[verify per-block]**; catches from lava | Wiki fire table class |
| Map color | 7 PLANT **[verify]** | Wiki sapling class |
| Push reaction | DESTROY (piston breaks it, drops item) | Wiki piston interactivity |
| Compost | 30% chance +1 level | Wiki |
| Drops | itself ×1 always (any tool, explosion, water, piston, support loss) | data `drops: [52]` + Wiki |
| Renewable | yes — jungle leaves drop it at **2.5% (1/40)**, half the oak rate; Fortune denominators 40/36/32/24 **[verify]** | Wiki leaves table |
| Tags | `saplings`, `mineable/axe`? (instant anyway), `replaceable_by_trees` class **[verify]** | Wiki data values |

The 2.5% leaf drop is the species trap: a generic "sapling 5%" loot
arm copied from oak (`zc-items` oak leaves loot) would double jungle
sapling income. Loot rate must be per-species data.

### 1.2 Block states — 2

`stage` int 0–1 (data: state ids 35–36, default 35 = stage 0). Stage
is invisible (same model/texture both stages); it is purely growth
progress. No waterlogged, no facing.

### 1.3 Placement and support

- Plantable only on: dirt, grass block, podzol, coarse dirt, rooted
  dirt, moss block, mud **[verify mud/moss list against 26.1
  `saplings` support tag / `BlockTags.DIRT` + exceptions]**. Not on
  farmland (crops only), not on sand/gravel/stone/leaves/logs.
- Support is checked continuously: if the block below stops being
  valid support (broken, piston-moved, converted), the sapling pops
  off and drops itself. Same plant-support family as flowers/torch
  support rules — one shared predicate, not per-species code.
- Placement replaces replaceable blocks (air, tall grass class) via
  normal placement; the sapling cell itself is not replaceable by
  other blocks except tree growth overwriting its own saplings.
- Light is **not** required to plant or survive (a sapling in a dark
  cave sits forever); light gates only growth (1.4).

### 1.4 Growth — random tick, stage, light

- On random tick (`randomTickSpeed` 3/section/tick): if light level
  **above** the sapling ≥ 9, with probability **1/7** it advances:
  stage 0 → stage 1; stage 1 → attempt tree growth. If the growth
  attempt fails (insufficient space/obstruction), it stays stage 1
  and retries on later random ticks **[verify 1/7 and ≥9 vs >8
  phrasing — same threshold]**.
- Expected time: two successful 1/7 rolls at ~68 s mean random-tick
  interval per block ≈ 2 × 7 × 68 s ≈ 16 min average in full light,
  exponential distribution (can be seconds, can be an hour). Any
  "grow after N ticks" timer is non-parity.
- Bone meal: each use has **45%** chance to advance one stage / grow
  (stage 1 + success = tree attempt; failed space check still
  consumes the bone meal **[verify]**). Bone meal item does not exist
  in ZaCraftntion yet — shared prerequisite, not jungle-specific.
- Growth checks clearance: small tree needs its trunk column +
  canopy volume replaceable (air/leaves/saplings/flowers class,
  `replaceable_by_trees`); obstruction by solid blocks aborts with
  no partial tree. Exact clearance volume per tree form **[verify
  against configured-feature data]**.

### 1.5 Tree forms — small and 2×2 mega

- **Single sapling → small jungle tree**: 1×1 jungle-log trunk,
  height **4–7** **[verify range]**, small layered canopy of jungle
  leaves (non-persistent, distance maintained), occasional branch
  logs **[verify]**. No cocoa, no vines from sapling growth.
- **2×2 saplings → mega jungle tree**: four jungle saplings in a 2×2
  square; when any one grows (random tick or bone meal), the 2×2 is
  detected first and all four are consumed, producing a 2×2 trunk,
  height **10–31** **[verify range]**, large multi-layer canopy with
  branch logs, and **vines hanging from canopy/trunk sides**
  **[verify: grown mega jungle vine generation vs worldgen-only]**.
  A lone sapling adjacent to an incomplete 2×2 grows small instead.
  The other three saplings' stages do not need to be 1 **[verify]**.
- Grown leaves are `persistent=false` with correct distance values
  (or distance recomputed by the existing leaves maintenance —
  `crates/zc-behavior/src/leaves.rs` already propagates 1 step/tick,
  but is oak-only today).
- Trunk logs are axis=y jungle log; branch logs axis x/z — needs the
  jungle log family (12 states like oak) before growth can place
  anything. Jungle leaves need the 28-state model generalised from
  oak (species descriptor, not a second hand-clone).
- **Cocoa**: pods generate on jungle/mega-jungle trunks during
  **world generation** in jungle biomes; sapling-grown trees do not
  bear cocoa **[verify — high confidence, flagging because it is the
  classic wrong assumption]**. Cocoa is its own block (age 0–2 ×
  facing, grows on jungle log sides only) in its own BLOCK-LIST slot;
  nothing cocoa-shaped belongs in this block's implementation.
- **Vines**: worldgen jungle trees are draped in vines; whether
  sapling-grown mega jungle also generates vines is **[verify]**.
  Vine block (faces bitmask states, climbable, spread) is its own
  later block; growth should call a vine-decoration hook only if
  verified, never hardcode vine placement into the sapling.

### 1.6 Interactions and edge cases

- Instant break by hand; drops itself; no tool requirement, no
  silk/fortune effect.
- Flowing water/lava contact: breaks, drops item (lava burns it).
- Piston push/pull: destroyed, drops item; sticky piston does not
  stick to it.
- Explosion: destroyed, drop chance follows explosion decay rules
  (shared TODO, blast 0).
- Fire: burns away (flammable plant); no drop when burned.
- Enderman cannot pick it up **[verify]**; villagers/farmers do not
  plant jungle saplings (oak/birch/etc. only in plains villages —
  species list **[verify]**), irrelevant until villagers farm.
- Placed in a flower pot: potted jungle sapling is a separate block
  (own BLOCK-LIST slot, later); pot interaction is shared.
- Bee nests: jungle trees do not generate bee nests (oak/birch only)
  — negative rule, no code.
- 2×2 detection must not trigger across chunk borders incorrectly:
  growth reads neighbours through the world, unloaded neighbour =
  not a sapling (small tree or abort) **[design decision, §4]**.

## 2. ZaCraftntion today

- **Absent entirely**: `grep jungle crates/` finds only
  `jungle_planks` (landed wave 5). No jungle log, leaves, sapling
  block/item/tile. Registry is at 179 states, atlas 62/64 tiles —
  allocation must come from the parent ledger, and atlas growth is
  already due before family waves.
- **No sapling system for any species**: oak sapling exists only as a
  loot material item (`zc-items/src/lib.rs:153`, leaves loot at
  :386–408). There is no plantable block, no stage state, no growth
  random-tick arm (`zc-behavior` random tick handles grass + oak
  leaves), no bone meal item, no plant support/pop-off predicate.
- **No cross-model shape**: `BlockShape` has Empty/FullCube/Slab/
  NonFull-box (`crates/zc-meshing/src/mesher.rs:62–68,433,715`);
  NonFull renders an inset box (torch/lantern class). A sapling
  rendered as a box would repeat the "painted cube" failure the
  owner rejected. Cross quads (two diagonal double-sided cutout
  planes, no AO darkening **[verify AO treatment]**) are a new
  meshing shape shared by saplings, flowers, tall grass, crops.
- **No tree placer**: terrain grows oak only, as a pure function of
  seed/cell (`crates/zc-terrain/src/features.rs:475–545`,
  trunk 4–6, Forest/Plains only, no jungle biome among
  Ocean/Plains/Forest/Desert/RockyHills). Sapling growth needs a
  runtime structure placer in behavior/composition root that writes
  many edits + relight/remesh + neighbour wakeups — a different
  mechanism from terrain's pure column generation, though the tree
  shape generator itself should be shared code with species
  parameters, seeded from world RNG for replay determinism.
- **Leaves maintenance is oak-only**: `zc-behavior/src/leaves.rs`
  keys on `builtin::is_oak_leaves` / `oak_log_family`. Jungle canopy
  decay needs the species-generalised version (descriptor table:
  log family + leaves family + sapling drop rate per species).
- Faithful `jungle_sapling.png` exists unbundled in both local refs
  (`~/workspace/faithful-ref/f32|f64/.../block/jungle_sapling.png`),
  pre-coloured, no tint. `cocoa_stage0–2.png` and `vine.png` also
  exist for their own future blocks.

## 3. Gap table

| # | Gap | Severity | Shared with |
|---|---|---|---|
| 1 | Block/item/tile absent (2 stage states) | trivial data | every new block |
| 2 | Jungle log family (12 states) + jungle leaves (28) absent — growth has nothing to place | blocker | jungle species wave |
| 3 | Cross-model meshing shape absent | blocker for look | all plants/crops |
| 4 | Plant support predicate + pop-off drop absent | major | flowers, crops, torch class |
| 5 | Sapling growth engine: stage random tick 1/7, light ≥9 above, bone meal 45% | major | all 9+ sapling species |
| 6 | Runtime tree placer (multi-edit, clearance check, deterministic RNG, relight/remesh wakeups) | major | all saplings, structures |
| 7 | 2×2 mega detection + mega jungle form (2×2 trunk, branches, vines?) | major, jungle-specific | dark oak/spruce/pale mega forms |
| 8 | Leaves/log maintenance oak-hardcoded; jungle sapling drop 2.5% not 5% | major | species descriptor refactor |
| 9 | No jungle biome/worldgen (natural source, cocoa/vine decoration) | major for survival source | terrain biome wave |
| 10 | Bone meal item, flower pot, compost, fire engine absent | minor/shared | farming wave |
| 11 | Atlas 62/64 tiles | minor now, wall soon | atlas growth (already scheduled) |

## 4. Parity plan (dependency order)

1. **Species descriptor first** (owner decision, §6): one const table
   per tree species — log family ids, leaves family ids, sapling
   states, leaf sapling-drop denominator, small/mega tree parameters.
   Jungle is species #2 after oak; cloning oak helpers a second time
   is how the map-colour traps in waves 5–6 happened. Generalise
   `leaves.rs` and loot to read the descriptor.
2. **Jungle log + leaves rows** (12 + 28 states, tiles, items, props,
   Faithful packs) — same machinery as oak family, descriptor-driven.
   Allocation from parent ledger; claim no ids here.
3. **Cross-model shape** in `zc-meshing` (+ physics: no collision,
   targeting column box in `zc-physics` shapes): two diagonal cutout
   quads, double-sided, tile per species. Prove on jungle sapling;
   flowers/crops reuse.
4. **Sapling block rows** (stage 0/1 keys, e.g.
   `zc:jungle_sapling` + `/stage1` until save-v2 props), item row
   (block item, stack 64), tile + pack entries, props: blast 0,
   flammable 30/60 **[verify]**, push Destroy, random_tick true,
   drop itself, spawn_surface false, sight_opaque false.
5. **Plant support** in `zc-behavior`: support predicate (dirt-tag
   set), neighbour-change pop-off emitting drop via composition root
   (same outcome pattern as falling-block `FallingBroke`), placement
   gate in `zc-sim` (refuse planting on invalid support; replaceable
   target rules unchanged).
6. **Growth engine** in `zc-behavior`: random-tick arm — light above
   ≥9 (effective brightness incl. sky darkening, reuse grass helper),
   1/7 roll from caller RNG, stage advance edit, stage-1 growth
   attempt: 2×2 detection first (four same-species saplings), else
   small form; clearance check; on success emit a bounded multi-edit
   outcome (trunk/canopy/branch/vine cells) for relight/remesh +
   neighbour wakeups (leaves distance, fluids, redstone). Failure =
   stay stage 1, no partial edits. Bone-meal hook: same attempt entry
   point with 45% roll, item lands with farming wave.
7. **Tree shape generator** shared with terrain: parameterised
   (trunk height range, canopy layers/radii, branch chance, vine
   decoration flag) in one module both `zc-terrain` worldgen and
   behavior growth call; deterministic from an explicit RNG stream
   (replay-safe: growth edits recorded like other behavior edits).
8. **Loot**: jungle leaves sapling denominator 40 (Fortune table
   **[verify]**) in descriptor; decay loot same table via existing
   viewer path.
9. **Tests**: exact assertions — stage advance only at light ≥9,
   1/7 roll boundary with scripted RNG, support pop-off drops item,
   water/piston destroy, 2×2 consumed all four + 2×2 trunk placed,
   single sapling never mega, obstructed growth = zero edits,
   grown leaves non-persistent and decay after trunk removal,
   jungle leaf sapling rate denominator 40 not 20.
10. **Worldgen later**: jungle biome + natural small/mega trees with
    cocoa/vine decoration is the terrain wave; sapling parity does
    not wait for it, but survival obtainability does (creative/loot
    only until jungle leaves exist in worldgen or via grown trees —
    chicken-and-egg: first sapling needs a jungle tree source).

Allocation needs (no ids claimed): sapling 2 states + 1 tile + 1
item; prerequisites jungle log 12 states + 2 tiles + 4 items,
jungle leaves 28 states + 1 tile + 1 item; cross-shape = 0 states.

## 5. Architecture blockers / redesign notes

- **Multi-edit behavior outcome**: current outcomes are sized for
  fluid/redstone steps; a mega jungle tree is hundreds of cells.
  Outcome needs a bounded-but-large edit vec with an explicit cap
  and deterministic order, and the viewer relight/remesh path must
  handle a canopy-sized dirty region in one tick without a frame
  hitch on the owner's Vega machine — measure, don't assume.
- **Growth across chunk borders**: canopy may cross into unloaded
  chunks. Minecraft grows anyway (chunks loaded around players);
  our rule must be explicit: abort if any target cell unloaded
  (recommended, no partial trees, no forced chunk loads) vs clip.
  Owner decision §6.
- **Descriptor vs clone** is the recurring fork (spruce §4.1, pale
  oak wood analysis): jungle sapling touches log/leaves/loot/growth
  descriptors at once, making it the natural forcing function.
  Recommendation: descriptor now, migrate oak, prove on jungle.
- **Random-tick dispatch** already exists with caller RNG; growth
  must use it (not wall-clock timers) for replay determinism.
- No save-format change needed: stage encoded in key like leaves
  props until save v2.

## 6. Owner questions

1. Descriptor table now (migrate oak + jungle) vs clone oak helpers
   for jungle and refactor at species #3? (Recommend descriptor.)
2. Growth into unloaded chunks: abort whole growth (recommended) or
   clip canopy at border?
3. Ship sapling+growth before jungle biome worldgen (creative-first,
   survival source later), or hold the species until jungle terrain
   lands? `--` criteria: does grown-tree parity without natural
   generation earn it?
4. Verify-before-implement list: cocoa on grown trees (expected no),
   vines on grown mega jungle, mega height range 10–31, small height
   4–7, support block list, flammability odds, Fortune denominators
   for 2.5% drop, targeting box dimensions. Pull Mojang configured-
   feature data or accept Wiki values flagged in code comments?
5. Bone meal in the same wave as growth (needs bone/bone-meal items
   + use-on-block interaction) or random-tick-only first?
