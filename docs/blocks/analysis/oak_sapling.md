# oak_sapling — deep analysis and exact-parity plan

Status: studied, not implemented. Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 `blocks.json` /
`blockCollisionShapes.json` (local `~/workspace/minecraft-data-ref/`),
Minecraft Wiki "Sapling" / "Oak" / "Tree" (from memory of the articles,
accessed in prior sessions — figures not in the dump are flagged
`[verify]`), `docs/blocks/analysis/oak_leaves.md` (loot source of this
item), and the current ZaCraftntion code cited inline. No ids are claimed;
allocation needs are stated for the parent ledger to serialise.

## 0. Verdict in one paragraph

The item already exists and already drops (leaves loot rolls it), but the
block does not: `zc:oak_sapling` is a `material(...)` in `zc-items`, so it
cannot be placed (`sync_hotbar` maps non-block items to air), has no
registry row, no tile, and no growth. The block itself is tiny — 2 states
(`stage` 0/1), hardness 0, no collision, opacity 0 — but it is the first
member of three shared systems ZaCraftntion does not have yet: **cross
(plant) geometry** in the mesher (today every non-fluid block is an
axis-aligned box), a **support predicate** (placement validity +
pop-off-when-support-removed, with a drop channel behavior outcomes do
not have), and **runtime tree generation** (terrain's oak placer is a
pure chunk-column function, not callable from `zc-behavior`). Random-tick
dispatch, light queries, items/loot, item drops, and the use-on-block
precedent (axe stripping) all exist, so growth itself is a contained
`zc-behavior` module once the tree-shape code is shared. Allocation:
**2 state ids, 1 tile id** (atlas is 62/64 — this takes slot 63, growth
is imminent), **0 new item ids** (convert the existing material row to a
block item in place, preserving its append-only item id).

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:oak_sapling`, block + item, stack 64 | data (block id 25, item in `items.json`) |
| Hardness | 0.0 (instant break, any tool/hand) | data + Wiki |
| Blast resistance | 0.0 | data (`resistance`) |
| Luminous / light filtering | emission 0, `filterLight = 0` (fully transparent to light) | data |
| Collision | **none** — collision shape is the empty shape; entities walk through | data `boundingBox: empty`, `blockCollisionShapes.json` shape 0 |
| Outline/targeting shape | centred box, narrower and shorter than a cube — commonly cited 12/16 wide × 12/16 tall `[verify: exact box not in dump]` | Wiki/model |
| Render model | **cross**: two diagonal quads (X from above), cutout alpha, same texture both stages, no tint (texture pre-coloured) | Wiki/model |
| Waterloggable | **no** — no `waterlogged` state; flowing water breaks it (drops item) | data states (only `stage`) |
| Replaceable | no — placing a block into its cell is refused; it must be broken (unlike tall grass) `[verify]` | Wiki |
| Push reaction | DESTROY (piston pops it, drops item; not sticky-pulled) | Wiki "Piston interactivity" |
| Flammable | catches fire; ignite/burn odds in the plant class, commonly 60/100 `[verify]` | Wiki Fire table |
| Map color | 7 PLANT `[verify]` | Wiki |
| Sound group | grass | Wiki |
| Note-block instrument | default (harp) | Wiki |
| Compost | 30% chance to raise compost level by 1 | Wiki |
| Fuel | not a fuel | Wiki |
| Renewable | yes (leaves decay/mining 5% base, Fortune table in oak_leaves.md §1.5) | Wiki |

### 1.2 Block states — 2

`stage` ∈ {0, 1} (data: state ids 29–30, default 29 = stage 0). Stage is
pure growth progress: no visual difference, no property difference. A
placed sapling is stage 0. Each successful growth advance flips 0→1, and
the next advance attempts to grow the tree (§1.4). Bone meal and random
ticks drive the same advance function.

### 1.3 Support: placement and survival

A sapling survives only on a valid support block directly below. The
support set is tag-driven in JE (`#minecraft:dirt`-family plus farmland);
the commonly documented members are: dirt, grass block, podzol, coarse
dirt, rooted dirt, mycelium, farmland (any moisture), moss block, mud,
and muddy mangrove roots `[verify: exact tag membership — the dump has
no tag data; grass/mycelium membership in the dirt tag vs explicit
listing differs by version]`. Sand, gravel, stone, planks, leaves, snow,
etc. are **not** valid, even though several are full cubes — this is a
whitelist, not a solidity test.

- Placement: the item places only if the target cell's below-block is a
  valid support (clicking the side of a block works if the cell below
  the placement cell is support; clicking a ceiling never works).
- Support removed/changed to invalid (block below broken, piston-moved,
  converted): on the neighbour update the sapling **pops off and drops
  itself as an item** — it does not fall as an entity and does not
  silently vanish. Same outcome when water flows into its cell, and when
  a piston pushes into it (DESTROY).
- It is not a support itself: nothing that needs a sturdy top face can
  rest on a sapling, and a sapling cannot be placed on a sapling.
- Underwater placement on dirt: `[verify]` — placement into a water cell
  over valid support vs immediate pop by the fluid rules differs in
  recollection; test against JE before locking behaviour. Growth itself
  has no water interaction.

### 1.4 Growth

Random tick (JE `SaplingBlock.randomTick`, `randomTickSpeed = 3`):

```
if rawBrightness(pos.above) >= 9 and random.nextInt(7) == 0:
    advance()
advance():
    if stage == 0: stage = 1
    else: tryGrowTree()   # on failure, stays stage 1
```

- Light is the **raw brightness of the cell above the sapling**,
  including sky-darkening at night (so open-sky saplings do not advance
  at midnight; block light ≥ 9 above works underground). Note this is
  the cell above the sapling, not the sapling cell itself.
- Probability: 1/7 per random tick that passes the light gate. A given
  block is random-ticked on average once per 4096/(3·20) ≈ 68 s, so one
  advance takes ≈ 7 random ticks ≈ 8 min expected, and planting→tree
  (two advances) ≈ **16 min expected** in full daylight, with wide
  variance (geometric distribution; ~10% of saplings take > 2× mean).
- Bone meal: use-on-block; each application has a **45%** success chance
  `[verify: isBonemealSuccess = random < 0.45]` to call the same
  `advance()`; failure consumes the bone meal anyway (JE). Bone meal
  ignores the light gate. Expected bone meal per tree ≈ 2 / 0.45 ≈ 4.4.
  Green particles on use (cosmetic).
- Tree choice (oak): **90% normal oak, 10% fancy oak** `[verify]`.
  - Normal oak: trunk height 4–6 logs; blob canopy radius 2 on the two
    layers below/at trunk top region, radius 1 above, plus a radius-1
    cross cap; canopy corners randomly trimmed. Leaves are
    `persistent=false` with distance derived from the trunk.
  - Fancy oak: much taller (roughly 11–14) `[verify: exact height
    distribution]`, with diagonal branches (logs placed along branch
    lines, axis following branch direction) and blob canopies at branch
    ends.
  - Exact foliage placement probabilities/trim rules are worldgen-feature
    data, **not in the minecraft-data dump**; parity here means matching
    the feature parameters from Mojang's data generator report or
    accepting statistical parity (owner decision, §6).
- Clearance/failure: growth checks the trunk column and canopy volume
  for replaceable cells (air, leaves, the sapling itself, other plants
  `[verify: exact validTreePos set]`); solid obstruction → growth fails,
  sapling remains stage 1 and retries on later advances. The support
  block under a grown tree converts to dirt (grass/farmland/etc. →
  dirt) `[verify: which supports convert]`.
- Bee nests: an oak (or birch) sapling grown with flowers within
  2 blocks has a 5% chance to generate a bee nest on the trunk
  `[verify: exact radius/condition]` — tree-growth system scope, no
  bees/nests exist yet.
- Growth replaces the sapling cell with the trunk base log; neighbouring
  blocks outside the tree volume are untouched; leaves never overwrite
  solid blocks (they fill replaceable cells only).

### 1.5 Breaking and drops

Hardness 0: instant break with anything, including in Survival mining
(0 ticks → our mining formula's hardness-0 case). Drops **itself ×1**
always (data `drops: [49]`), no tool requirement, Fortune/Silk
irrelevant. Explosion: blast 0, drops itself subject to explosion
drop-decay (1/power) like other blocks. Support-pop, water-break, and
piston-destroy all drop the item (§1.3). Burned: no drop (fire system
scope). Shears do nothing special.

### 1.6 Interactions summary

- Flower pot: can be potted (potted_oak_sapling) — pot system scope.
- Composter: 30% (§1.1). Villager trades (wandering trader sells
  saplings) — trading scope.
- Endermen cannot pick it up; it is not in the enderman-holdable set
  `[verify]`.
- Redstone: not a conductor, no output; observer detects stage change
  and growth (state changes).
- Entities: no collision; item drops/mobs pass through; it does not
  slow movement (not a cobweb-class block).

## 2. ZaCraftntion today

| Aspect | State in code |
|---|---|
| Registry | **No sapling row at all.** `BUILTIN_COUNT = 179` (`zc-registry/src/builtin.rs:11`); grep for `sapling` in `crates/` hits only the item row and comments. No state ids, no props. |
| Item | Exists as `material("zc:oak_sapling")` (`zc-items/src/lib.rs:153`) — stackable, droppable, but `ItemKind::Material`, so `sync_hotbar` (viewer.rs:84) mirrors it to **air**: unplaceable. Leaves loot already rolls it (5% sapling, `zc-items/src/lib.rs:386-408`, viewer resolves decay loot). |
| Shape system | `BlockShape` is a closed enum: Empty / FullCube / SlabBottom / SlabTop / NonFull (`zc-registry/src/lib.rs:132`). NonFull means one axis-aligned box (`non_full_extents`, `zc-meshing/src/mesher.rs:70`, mirrored in `zc-physics/src/shapes.rs` `non_full_shape`). **No cross/diagonal geometry anywhere.** Empty shape = mesher skips the cell entirely (`mesher.rs` `BlockShape::Empty => continue`), so naively reusing Empty renders nothing. |
| Meshing | Every emitted quad is a face of a `BoxExtents` box with face-plane AO/light sampling (`FaceCornerSpec`, `should_emit_face`, mesher.rs:363+). Vertex positions are f32 and both pipelines use `cull_mode: None` (`zc-render/src/renderer.rs:886,952`) — double-sided diagonal quads are renderable without pipeline changes; the work is mesher-side emission + lighting/AO convention for a non-face quad. |
| Tile/atlas | No sapling tile. `BUILTIN_TILE_COUNT = 62` of 64 atlas slots (`zc-meshing/src/tiles.rs:9`) — one tile fits, leaving 1 slot; atlas growth (grid + u64 tint mask) is already due. Faithful `oak_sapling.png` verified present in both local refs (f32 32×32, f64 64×64), pre-coloured green (opaque sample RGB 64,143,47; ~63% transparent) — **no tint**, cutout layer. Not yet in bundled packs. |
| Random tick | **Wired and working**: viewer samples `sim.next_random_ticks` (3/section, viewer.rs:882-889), `BehaviorEngine::random_tick` gates on `props.random_tick` and dispatches grass/leaves (`zc-behavior/src/lib.rs:528-560`), caller-seeded RNG (`next_bounded`) for replay determinism, `sky_darkening` passed in. Grass already implements the exact brightness-above pattern (`grass.rs` `brightness_above`: `max(block, sky - sky_darkening)`). Sapling growth is a third dispatch arm + module. |
| Support predicate | **Does not exist.** `BlockProps` (`zc-registry/src/lib.rs:225`) has no support/tag fields (blast, friction, push, flammability, random_tick, gravity, replaceable, map_color, sound, tool tier, drop, spawn_surface, sight_opaque). Sim placement (`zc-sim/src/interaction.rs` `try_place`) checks only replaceable-target + player overlap; there is no can-survive hook. Support blocks that exist today: dirt (2), grass_block (3) + snowy (124), coarse_dirt (170), podzol (171) + snowy (173). Farmland, mycelium, rooted_dirt, mud, moss_block, muddy mangrove roots: **absent** (later waves). |
| Pop-off precedent | Redstone wire pops to air when support is lost (`redstone.rs` `step_wire`: `has_wire_support_below` → `commit_edit(AIR)`), scheduled via `update_delay`/`neighbor_changed`. But wire pops **drop nothing** ("no drops in v1") — `BehaviorOutcome` (`lib.rs:231`) has edits/schedule/triggers/falling_spawns and **no loot/drop channel**. The viewer special-cases leaves-decay loot by inspecting edits (viewer.rs:896+). Sapling pop needs the same treatment or a real drop outcome. |
| Tree generation | Terrain-only: `tree_in_cell` + `place_trees_in_column` (`zc-terrain/src/features.rs:488-696`) — pure function of seed/config/grid cell, writes into a `ChunkColumn` during generation, trunk 4–6, canopy 4 layers (radius 2,2,1,1-cross) with hash-based corner trim, leaves written as legacy `OAK_LEAVES` (distance settles via leaves maintenance), grass-under-trunk → dirt, leaves replace air only, trunk overwrites air/leaves. It is **not callable at runtime**: wrong inputs (seed/grid, not a world position + RNG), wrong output (chunk column, not behavior edits), and `zc-behavior` depends only on registry+world (same as `zc-terrain`, so a shared tree-shape module is dependency-legal — see §4). No fancy oak anywhere. |
| Bone meal / use-on-block | No bone meal item, no composter, no generic use-on-block system. Precedent: viewer intercepts axe right-click to strip logs (viewer.rs:620+) — held-item check + raycast + edit + durability. Bone meal would follow that pattern or a real use system. |
| Piston / fluids | Piston classification already reads `props.push` (`piston.rs:73-100`: Destroy → Poppable), so a Destroy row pops correctly — but pop drops are the same missing channel as support-pop. Fluid flow into a non-replaceable cell: sapling row must not be `replaceable`; whether flow **breaks** it (MC) vs is blocked by it depends on fluid engine's occupant handling — `[check at implementation: fluid.rs replaceable/occupant rules]`. |
| Mining/loot | Generic engine ready: hardness 0 → instant, `props.drop = Some("zc:oak_sapling")` → self-drop via default loot arm. Creative inventory lists registry rows minus state variants (viewer/zc-ui filter) — stage-1 state must be hidden there like leaves/axis variants. |

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = wrong in
specific systems, L = metadata/future systems.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Block existence | 2 states, placeable | item only, unplaceable (hotbar mirrors to air) | **H** |
| 2 | Growth loop | random tick light ≥9 above, 1/7, stage 0→1→tree (~16 min mean) | no block, no growth; felled forests never regrow from drops | **H** |
| 3 | Cross rendering | two diagonal cutout quads | mesher emits boxes only; Empty shape renders nothing | **H** (shared plant geometry) |
| 4 | Support whitelist | dirt-family + farmland only | no predicate, no placement hook; any full cube would do | **H** |
| 5 | Support pop + drop | pops and drops item on support loss / water / piston | wire precedent pops silently; no drop channel in outcomes | **H** |
| 6 | Tree shapes | normal oak 90% (4–6) + fancy oak 10% (tall, branches), clearance-checked | terrain oak approximation only, generation-time only, no fancy, no clearance semantics | **H** (shared tree-gen) |
| 7 | Bone meal | 45% advance per use, ignores light | no item, no use system (axe-strip precedent only) | M |
| 8 | Collision/targeting | no collision; small outline box | no row; NonFull fallback box would collide if `has_collision` set, and targeting box = mesh box today | M |
| 9 | Light | filter 0, emission 0 | no row (trivial once added: opacity 0) | L |
| 10 | Drops | itself ×1 always, incl. pop/water/piston/explosion-decay | item exists; mining drop free via props; pop/water/piston drops blocked on #5 | M |
| 11 | Waterlogging | none; water breaks it | no row; fluid-occupant behaviour to verify | M |
| 12 | Compost 30%, map color 7, grass sound, flammability | metadata | no compost field/system; props fields exist for map/sound/flammability | L |
| 13 | Bee nest 5% near flowers | tree-growth side effect | no bees/nests/flowers | L (future) |
| 14 | Potted variant | flower pot interaction | no pots | L (future) |
| 15 | Leaves loot source | sapling drops from leaves 5% | **already implemented** ✓ (item just can't be planted) | — |
| 16 | Random-tick/light infra | 3/section, raw brightness | **already wired** ✓ (grass/leaves consume it) | — |

## 4. Parity plan

Dependency order. Steps 1–2 are the shared systems; sapling-specific
work is steps 3–5. Allocation (parent ledger serialises): **2 state
ids, 1 tile id, 0 item ids** (convert existing material row), 0 recipes.

### Step 1 — Cross/plant geometry (shared, mesher)

Add `BlockShape::Cross` to the closed enum (registry) and a mesher path
that emits the two diagonal quads for Cross cells instead of box faces:
quad corners at cell corners inset per MC model (full-cell diagonal,
y 0..1), UV = full tile, cutout layer, tint None for sapling (species
data later — some plants tint). Lighting: sample light at the sapling
cell (MC shades cross plants by cell brightness, no face shading/AO);
use the existing smooth-light encoding with the cell's sky/block light
and no AO darkening — document as the plant convention for grass/flowers
to reuse. Pipelines already double-sided (`cull_mode: None`), so no
render change. Physics: `collision_shape` → None (has_collision false);
`targeting_shape` → the outline box (12/16 × 12/16 `[verify]`) — note
`is_targetable` currently rejects `BlockShape::Empty`, so Cross must be
targetable explicitly, and raycast must hit the box (not the diagonal
quads; MC targets the outline box). Audit exhaustive `BlockShape`
matches (mesher, physics shapes, behavior spawn-surface default,
falling support, piston) for the new variant — compiler will find them.
This is bought once for every plant: saplings ×9+, flowers, grass,
ferns, crops (crop models are cross variants), torches-on-wall later.

### Step 2 — Support predicate + pop drops (shared)

- Schema: a support-group field on `BlockProps` is the scalable answer
  (e.g. `support_group: u16` bitflags or a small enum), but the minimal
  honest slice is a predicate in `zc-behavior`/`zc-registry`:
  `sapling_support(state) -> bool` matching dirt, grass_block (+snowy? —
  MC: snowy grass is still grass_block, support yes `[verify]`),
  coarse_dirt, podzol (+snowy), and future farmland/mycelium/rooted/
  mud/moss rows as they land. Recommend the schema field now: torch,
  wire, crops, snow layer, and every plant need support classes, and
  per-block match lists will drift exactly like species map colours did.
  Decide with owner (§6) — predicate-now vs field-now.
- Placement: sim `try_place` gains a can-survive check for support-
  requiring blocks (sapling first consumer): refuse placement when
  below-cell is not valid support. This is a placement-context hook
  other blocks need (torch on wall/floor, crops on farmland).
- Pop: sapling gets `update_delay = 1` (like leaves) so
  `neighbor_changed` schedules it when support changes;
  `scheduled_update` arm checks support and pops to air. **Drop
  channel**: add `loot_drops: Vec<(BlockPos, &'static str, u8)>` (or
  state-keyed equivalent) to `BehaviorOutcome`, composition root spawns
  item drops — generalising the viewer's leaves-decay special case
  instead of adding a second one. Wire pop, piston pop, and fluid-break
  should migrate to the same channel (wire/redstone drops are MC-true
  and currently missing).
- Fluid interaction: verify fluid engine breaks (not blocks on) a
  non-replaceable plant occupant; if it blocks, add plant-break to
  fluid step via the same drop channel.

### Step 3 — Registry rows + tile + item conversion

Two appended states, keys `zc:oak_sapling` (stage 0) and
`zc:oak_sapling/stage1` (encoded-key convention until save v2, same as
leaves), helpers `oak_sapling_state(stage)` / `is_oak_sapling(id)` /
`sapling_stage(id)` in builtin, species-parameterised later. Row:
opacity 0, emission 0, face_occlusion NONE, Cutout, `BlockShape::Cross`,
has_collision false, hardness 0.0, ToolTag::None. Props: blast 0,
push Destroy, random_tick true, replaceable false, map_color 7
`[verify]`, sound Grass, drop `Some("zc:oak_sapling")`,
spawn_surface false, sight_opaque false, flammability plant-class
`[verify odds]`. Tile: append `oak_sapling` tile (62→63/64), copy
Faithful f32/f64 `oak_sapling.png` into both packs + pack.toml entries
(license credit already in pack headers; only-needed-tiles rule ok),
`TILE_NAMES` + drift guard, mesher cross path uses it, no tint entry.
Item: change `material("zc:oak_sapling")` to
`block_item("zc:oak_sapling", builtin::OAK_SAPLING)` **in place** —
same item id, leaves loot and existing inventories keep working,
hotbar mirroring starts placing stage 0. Creative inventory: hide
stage-1 state (variant filter precedent).

### Step 4 — Growth + shared tree generation (`zc-behavior`)

New `sapling.rs`: random-tick arm in `BehaviorEngine::random_tick`
(after leaves/grass): if brightness above ≥ 9 (reuse grass's
`brightness_above` — extract to a shared helper) and
`next_bounded(7) == 0`, advance: stage 0→1 edit; stage 1→ grow attempt.
Support check also on random tick? MC relies on neighbour updates for
pop; random tick does not re-check support — match MC (pop is step 2's
scheduled path only).

Tree generation must be **one implementation** for terrain and saplings
or they will drift (terrain canopy already differs from MC trim rules).
Extract a pure tree-shape function — inputs: species, origin, RNG
stream (`next_bounded`), a cell-reader predicate (replaceable? support?)
— output: list of (offset, state) placements + success/failure. Home:
a new shared module both `zc-terrain` and `zc-behavior` can depend on
without cycles (both depend only on registry+world today; options:
`zc-terrain` exposes it and behavior depends on terrain — ugly;
new tiny `zc-trees` crate registry+world — clean; or duplicate —
rejected). Recommend `zc-trees` (owner call, §6). It must implement:
normal oak (height 4–6, blob canopy, corner trim probabilities),
fancy oak (10%, branches with axis-correct log states — log family
states exist), clearance check (fail = no edits, sapling stays),
leaves as non-persistent with correct distance states written directly
(or legacy d7 + maintenance settle — direct is deterministic and
observer-clean; terrain should switch too), support→dirt conversion,
grass-under-trunk rule unified. Edit volume: normal oak ≈ 30–60 edits,
fancy more — exceeds `MAX_EDITS_PER_UPDATE = 5` documentation cap;
growth happens on the random-tick path (not scheduled_update), so add
`MAX_TREE_GROWTH_EDITS` bound and assert it, same pattern as TNT/piston
caps. Neighbour wakeups after growth: composition root already calls
`neighbor_changed` per random-tick edit (viewer.rs) — 60 edits ×
neighbour scans is fine, but dedup schedules; leaves distance
maintenance will also fire — harmless if distances written correctly.

Determinism: growth RNG must come from the caller's seeded stream
(`next_bounded` closure already threaded into random_tick) so replays
reproduce tree shapes exactly. Terrain keeps its hash-based purity by
seeding the same shape function from its cell hash.

### Step 5 — Bone meal (item + use)

Add `zc:bone_meal` material item (new item id, append-only; source:
bone → 3 bone meal recipe needs bones — skeleton loot later; composter
later; creative/give first). Use-on-block: follow axe-strip precedent
in viewer short-term (held bone meal + raycast sapling → 45% advance
via behavior entry point `advance_sapling(world, registry, pos, rng)`,
consume one, particles later), but note this is the third use-on-block
consumer (strip, bone meal, hoe/shovel conversions pending) — a real
use system in sim is due; sapling plan should not block on it.
`advance_sapling` shared by random tick and bone meal so stage/tree
logic exists once.

### Tests (exact assertions)

Registry: 2 states round-trip stage accessors; keys unique; props exact
(blast 0, push Destroy, random_tick, drop self, opacity 0). Meshing:
sapling cell emits exactly 2 quads (4 triangles), cutout layer, tile =
sapling tile, no tint flag; adjacent solid does not cull cross quads;
light encoding = cell light. Physics: no collision AABB; raycast hits
outline box, misses outside it; walk-through (entity AABB overlap free).
Placement: on dirt/grass/coarse/podzol succeeds; on stone/sand/planks/
leaves/air-below refused; side-click with support below succeeds.
Support pop: break support → within 1 tick sapling gone + exactly one
sapling item drop outcome; replace support with stone → pop; piston
push into sapling → pop + drop; water flow into cell → break + drop.
Growth: forced RNG — light 8 above: 1000 random ticks, no advance;
light 9 + roll success: stage 0→1 exactly; second advance grows tree:
trunk logs 4–6 (normal) at origin column, canopy leaves non-persistent
with distance ≤6, support converted to dirt, sapling cell = log;
obstructed canopy (stone in volume) → no edits, sapling stays stage 1;
fancy branch forced by RNG → branch logs axis-correct; growth edit
count ≤ cap; same seed → identical tree (hash). Bone meal: forced
45% boundary rolls advance/no-advance, consumes item either way, works
at light 0. Loot: break sapling → 1 sapling item; leaves decay still
rolls sapling item id unchanged after material→block conversion.
Save/replay: stage-1 sapling round-trips; grown tree replay-identical.

## 5. Architecture blockers

### B1. Cross geometry vs box-only mesher — shared plant system

The mesher's whole face pipeline (extents → 6 faces → AO/light sampling
per face plane → culling rules) assumes axis-aligned boxes. Cross quads
are diagonal, double-sided, unshaded-by-face, and must not cull against
neighbours nor occlude them. Bolting sapling in as a thin NonFull box
(the fallback 8/16 cube) would be visibly wrong and would then be copied
by every plant. Correct move: `BlockShape::Cross` + dedicated emission
path with cell-light convention (step 1). Vertex format needs no change
(f32 positions, tint/light flags exist); pipelines already double-sided.
Risk is AO/light sampling code paths assuming face planes — cross path
must bypass, not adapt, that machinery. Every future plant (9 saplings,
flowers, grass, crops, mushrooms) consumes this; do it once, generically
(tile + tint as data).

### B2. Support predicate + placement validity + pop drops — shared

Three missing pieces that are one system: (a) schema/predicate for
"what can this stand on" (tag-like; BlockProps has no such field and
there is no tag system), (b) sim placement can-survive hook, (c)
behavior pop with item drop (BehaviorOutcome has no drop channel; wire
pop silently deletes, viewer special-cases leaf decay). Sapling is the
first block where all three are load-bearing; torch/crops/snow/carpet
follow. Designing (a) as per-block match lists repeats the species
map-colour drift the planks analyses flagged — recommend a support-group
field on BlockProps now, populated for existing rows (dirt-family,
farmland-class, sturdy-top, etc. as waves need them).

### B3. Runtime tree generation vs terrain-only placer — shared, extraction needed

`place_trees_in_column` is welded to generation: seed/hash inputs,
chunk-column output, biome/density logic, air-only leaf fill, legacy
leaf states. Sapling growth needs position+RNG inputs, world edits out,
clearance failure semantics, fancy oak, branch axes, distance-correct
leaves. Copying the canopy loops into behavior guarantees terrain trees
and grown trees diverge (they already diverge from MC trim rules).
Extract pure shape generation into a shared crate (`zc-trees`,
registry+world deps — no cycle with behavior/terrain) and have both
callers adapt inputs/outputs. Also decides: exact MC feature parameters
(need Mojang worldgen data pull) vs statistical parity — affects terrain
tree hash/tests either way, owner decision before extraction.

### B4. Edit-volume caps and neighbour wakeup storms

Behavior outcomes document small caps (5 edits/update); a tree is
30–100+ edits plus per-edit neighbour scheduling in the composition
root. Needs an explicit growth cap + test (TNT/piston precedent) and
schedule dedup verification so a fancy oak cannot blow the 65,536
queue or stall a tick on the owner's machine. Bounded and one-shot
(random tick), so risk is low if capped and asserted.

### B5. Atlas headroom — 62/64 tiles

Sapling tile takes 63/64. The next plant/family wave overflows the 8×8
atlas and the u64 tint mask. Atlas growth (16×16 grid, wider mask) is
already flagged due before family waves; sapling itself fits, but
landing it without scheduling growth leaves exactly one slot — sequence
growth immediately after, or before, this block (owner/parent call).

### Non-blockers checked

Random-tick dispatch + seeded RNG + sky-darkening (wired, grass/leaves
precedent); light queries (world sky/block light, grass brightness
helper); items/loot/item-drops (sapling item + leaves roll exist);
piston Destroy classification (props-driven); mining hardness-0 path;
log axis states for fancy branches; leaves distance states +
maintenance; save palette (encoded key for stage 1, leaves precedent);
u16 state space (179 + 2); Faithful tile exists both resolutions,
pre-coloured, cutout.

## 6. Open questions for owner

1. **Tree-shape fidelity**: pull Mojang worldgen feature data for exact
   normal/fancy oak parameters (height/trim/branch probabilities), or
   accept statistical parity from Wiki-level description? Affects
   terrain trees too (hash change). Recommendation: statistical now,
   exact when worldgen data is pulled for pockets/biomes.
2. **Support system shape**: schema support-group field on BlockProps
   now (recommended, torch/crops reuse), or sapling-only predicate
   function first?
3. **Tree code home**: new `zc-trees` crate (recommended) vs
   behavior-depends-on-terrain vs shape code in `zc-behavior` with
   terrain depending on behavior?
4. **Bone meal scope**: ship sapling growth without bone meal first
   (random tick only; bone meal item has no survival source until
   skeletons/composter), or include bone meal + use intercept now?
   Recommendation: growth first, bone meal with the use-system wave —
   but then testing growth in-game means waiting ~16 min or `/give`
   stage-1 + forced ticks; a debug grow command may be worth it.
5. **Atlas growth sequencing**: before sapling (63/64 after) or
   immediately after?
6. **Fancy oak in v1**: include 10% fancy (branch generation is the
   hard part of step 4) or normal-only first with fancy as follow-up?
   Recommendation: normal first if it unblocks the loop sooner, fancy
   explicitly tracked — but `--` requires fancy.

## 7. Size estimate

Sapling-specific: rows/tile/item conversion XS; growth module S
(advance + light/probability, given tree gen exists). Shared
prerequisites: cross geometry M (mesher path + physics targeting +
shape-enum audit; pays for all plants), support system M (schema field
+ placement hook + pop/drop channel + wire/piston migration), tree-gen
extraction + normal/fancy parity M–L (the real cost; also upgrades
terrain trees), bone meal S (item + viewer intercept) or M (real use
system), atlas growth M (due regardless). Sapling reaches
plantable/growable parity with steps 1–4; `--` additionally needs bone
meal, fancy oak exactness per owner call, and support-set completeness
as farmland/mycelium/mud rows land in their waves. The same machinery
then serves all 9+ sapling species as data rows (species tree shapes
differ — spruce/jungle/dark-oak 2×2, acacia leaning, cherry, mangrove
propagule is a different block entirely).
