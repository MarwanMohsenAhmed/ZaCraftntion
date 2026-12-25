# mangrove_propagule — deep analysis and exact-parity plan

Status: studied, not implemented. Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 `blocks.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Mangrove Propagule" /
"Mangrove" / "Bone Meal" (fetched 2026-12-25), decompiled-class snippets
for `MangrovePropaguleBlock` found via search (secondary — flagged where
they are the only source), `docs/blocks/analysis/oak_sapling.md` (shared
sapling systems), and the current ZaCraftntion code cited inline. No ids
are claimed; allocation needs are stated for the parent ledger to
serialise.

## 0. Verdict in one paragraph

This is not "the mangrove sapling row" — it is **two blocks sharing one
item**: a *hanging* propagule that matures under mangrove leaves
(`age` 0→4, the only renewable source, drops nothing until age 4) and a
*standing* propagule that is planted like a sapling but is amphibious
(`stage` 0/1, `waterlogged`, grows underwater, no light gate on its
random tick — unlike every true sapling). The full state space is
5 age × 2 hanging × 2 stage × 2 waterlogged = **40 states**, of which
only ~14 are reachable in normal play. Nothing it needs exists yet: no
mangrove log/leaves/roots, no mud/clay/moss/farmland support blocks, no
cross-plant geometry, no support predicate, no waterlogging mechanics,
no bone meal, no runtime tree placer — and the mangrove tree itself is
the most complex tree feature in the game (aerial prop roots that seek
ground up to 5 blocks out and 11 down, mud→muddy-roots conversion,
branching trunk, vine/propagule decorators). Only `mangrove_planks`
exists, and only as a name in the `PLANKS` crafting group
(`zc-items/src/lib.rs:460`); even that block is wave-6 pending.
Allocation for this row: **40 state ids (or 14 compacted — owner call,
§6), 2 tile ids, 1 item id**, plus prerequisite families outside the
row (log 12 states, leaves 28, roots 2, muddy roots 3, mud 1).

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:mangrove_propagule`, block + item, stack 64, tags `saplings` + `flowers` | Wiki data values |
| Hardness / blast | 0.0 / 0.0 (instant break, any tool/hand) | data + Wiki |
| Luminous / light filtering | emission 0, `filterLight = 0` | data |
| Collision | **none** — empty collision shape, walk-through | data `boundingBox: empty` |
| Outline/targeting shape | narrow column x/z 7/16..9/16; hanging height by age: minY 13, 10, 7, 3, 0 (×1/16), top always 16/16; standing uses the age-4 shape (full height). Plus a per-position XZ model offset (vegetation offset) applied to shape and render | decompiled `SHAPE_PER_AGE` `[verify against Mojang data]` |
| Render model | cross planes (cutout), **two textures**: `mangrove_propagule` standing, `mangrove_propagule_hanging` hanging; hanging model element shortens/lengthens with age (UV crop), no tint (pre-coloured) | Wiki renders + Faithful files |
| Waterloggable | **yes** — the only sapling-class block that is; reports a water-source fluid state when `waterlogged=true` | data states + Wiki |
| Replaceable | no `[verify]` | sapling class behaviour |
| Push reaction | DESTROY (piston pops it; drop follows §1.5 loot rule) `[verify]` | sapling class |
| Flammable | **No** — does not catch fire, incl. from lava (unlike true saplings' plant-class odds) | Wiki infobox |
| Map color | 7 PLANT | Wiki |
| Sound group | grass | Wiki |
| Note-block instrument | default (harp) | Wiki |
| Compost | 30% to raise level by 1 | Wiki |
| Fuel | 100 ticks (smelts 0.5 items) — same as saplings | Wiki |
| Renewable | yes, but only via hanging maturation (§1.3); **mangrove leaves do not drop propagules** on decay/mining (no sapling-style leaf loot — leaves drop sticks only) `[verify leaf loot table]` | Wiki obtaining section |
| Bee interaction | in `flowers` tag: bees pollinate it, can be fed to bees / breed them | Wiki |

### 1.2 Block states — 40 (14 reachable)

`age` 0–4, `hanging` bool, `stage` 0–1, `waterlogged` bool (data: state
ids 45–84, default 50 = age 0, hanging false, stage 0, waterlogged
false). The axes are mode-specific:

- **Hanging** (`hanging=true`): `age` is maturation progress 0→4, visibly
  lengthening. `stage` is meaningless (always 0 in practice).
  `waterlogged` can occur if created/placed in water `[verify: bone-meal
  creation under submerged leaves]`.
- **Standing** (`hanging=false`): `stage` is the sapling growth stage
  0→1→tree, invisible. `age` is meaningless and item placement always
  sets **age=4** (decompiled `getStateForPlacement`), so standing
  age 0–3 exists only via commands/datapacks. `waterlogged=true` when
  placed into a water source — it then stays and grows underwater.
- Reachable set: hanging 5 ages × 2 waterlogged = 10, standing
  age 4 × 2 stage × 2 waterlogged = 4 → **14**. The other 26 are
  command-only but must round-trip through save/Anvil translation if we
  claim state parity (oak leaves precedent allocated the full 28).

### 1.3 Hanging mode: creation, maturation, support

- **Creation**: (a) worldgen — hanging propagules generate under leaf
  blocks of natural mangrove trees, at random ages `[verify age
  distribution]`; (b) bone meal on a mangrove leaves block with a
  replaceable cell underneath creates one at `age=0` directly below the
  clicked leaves. A player can **never place a hanging propagule** from
  the item — placement always yields standing age=4.
- **Maturation**: random tick while hanging and age < 4 increments age
  by 1 **deterministically — no probability roll** (decompiled
  `randomTick`: `setBlock(cycle(AGE))`). At randomTickSpeed 3 a block is
  picked on average every ~68 s, so age 0→4 takes ~4 picks ≈ **4–5 min
  expected**, variance from pick timing only. No light requirement.
  Age 4 is terminal: it does **not** fall off on its own in JE
  `[verify — some secondary sources claim spontaneous drop; JE code
  shows no such path]`.
- **Bone meal on hanging**: always succeeds (no 45% roll), age +1 per
  use; invalid target once age=4 (bone meal not consumed on a fully
  grown hanging propagule `[verify consumption rule]`).
- **Support**: hanging survives only with **mangrove leaves directly
  above** (`#supports_hanging_mangrove_propagule`, mangrove leaves
  only — decompiled `canSurvive`). Leaves broken/decayed/piston-moved →
  propagule pops on neighbour update; drop follows the age loot rule
  (§1.5): age 0–3 nothing, age 4 itself `[verify pop-drop vs silent]`.
  It never converts to standing by falling.
- A hanging propagule **cannot grow into a tree**, whatever is below it.

### 1.4 Standing mode: planting and growth

- **Support** (`#supports_mangrove_propagule` = `#supports_vegetation`
  + clay): dirt, grass block, coarse dirt, podzol, mycelium, rooted
  dirt, moss block, pale moss block, farmland, **mud, muddy mangrove
  roots, clay** (Wiki "Mangrove" list). Dirt path excluded. This is a
  superset of the true-sapling list (mud/clay/muddy-roots are
  propagule-only) — the support-group schema from oak_sapling.md §4
  step 2 needs a distinct group for this block, not reuse of "sapling".
- **Placement**: item places standing, age=4, stage=0; into a water
  source → `waterlogged=true` (amphibious planting, grows submerged).
  Placement refused without valid support below, same can-survive hook
  as saplings. Support removed → pop + self-drop. Water flowing into a
  dry standing propagule waterlogs it rather than breaking it
  (SimpleWaterloggedBlock update path) `[verify flowing vs source]`;
  lava presumably destroys it `[verify]`.
- **Random-tick growth**: standing + `nextInt(7) == 0` → advance
  (stage 0→1, then tree attempt). **No light gate** — the decompiled
  override drops SaplingBlock's brightness ≥ 9 check entirely, so a
  propagule advances in darkness and underwater. This contradicts
  several Wiki-derived summaries that copy the sapling light rule;
  flagging as `[verify against Mojang/JE test]` because it is exactly
  the kind of clone-trap this programme exists to catch. Expected
  planting→tree ≈ 14 picks ≈ **16 min**, same mean as oak but
  light-independent.
- **Bone meal on standing**: standard sapling rule — 45% success per
  use to advance, consumed either way, ignores light (moot here) and
  skips the space check until the actual tree attempt.
- **Tree attempt failure**: stays stage 1, retries on later advances,
  same as saplings. Grass block under a grown tree converts to dirt
  (Wiki). Bee nest: 1% on growth, **no flower-proximity requirement**
  (unlike oak/birch/cherry 5%-near-flowers).

### 1.5 Breaking and drops

Instant break with anything. Loot is state-conditional — the dump's
empty `drops: []` is the tell:

- `hanging=false` (any age/stage/waterlogged): drops itself ×1.
- `hanging=true, age=4`: drops itself ×1.
- `hanging=true, age=0–3`: drops **nothing**.

Fortune/Silk Touch/shears change nothing `[verify]`. Explosion, piston
destroy, and support-pop all route through the same loot rule
`[verify explosion decay interaction]`. Our current schema
(`props.drop: Option<&str>`, one drop for all states of a row) cannot
express this — loot must become state-aware for this block (see §5 B3);
a naive self-drop row would make immature hanging propagules farmable,
breaking the entire renewal loop.

### 1.6 The tree it grows (growth output spec)

Mangrove is a root-placer tree, not a trunk-on-ground tree:

- **Prop roots**: root system spreads from the trunk base up to **5
  blocks horizontally**, seeking solid ground up to **11 blocks below**
  the propagule in a 9×9 area; roots always reach ground even when
  planted in air/water (trunk base can be elevated on a root pyramid).
  Root cells are `mangrove_roots` (waterloggable full cube, filterLight
  1); roots passing through mud convert it to `muddy_mangrove_roots`
  (axis log-like block); roots in water are waterlogged. Mud does not
  count as solid ground for root landing. Growth requires at least one
  solid block in the 9×9×9 cube under/around the propagule outside its
  own column, and root-landing solids in the 9×9 below — farther ground
  = more shape attempts, more failures (Wiki). Exact root-placer
  parameters (attempt counts, column patterns, above-ground root
  placement rules) are configured-feature data, **not in the dump**
  `[verify — needs Mojang worldgen data pull]`.
- **Trunk/branches**: short main trunk with diagonal branches spreading
  up to 5 blocks out; branch logs axis follows direction. Overall tree
  up to ~27 tall, 17×17 canopy footprint, maximum blueprint ~13×13×18
  (Wiki "Mangrove" — treat extremes as `[verify]`). Worldgen also has
  a taller variant (`tall_mangrove`); whether the propagule grows only
  the standard feature is `[verify]`.
- **Canopy**: large blob foliage (described as five 5×5 pillars in a
  cross, tapering bottom, hollowed top — Wiki, `[verify]`), mangrove
  leaves non-persistent with distance states, **vines** hanging from
  canopy, **hanging propagules** decorated under some leaves (closing
  the renewal loop), occasional moss carpet in worldgen `[verify
  whether sapling-grown trees get vines/propagules/moss]`.
- **Clearance**: needs ≥6 empty spaces above the propagule; dirt (and
  in JE any log/wood/stripped variant) in the growth volume does not
  block growth and stays in place — a tree can grow "through" a dirt
  column leaving a single log at the propagule cell (Wiki). This
  replaceable-set is mangrove-specific and wider than oak's.
- **Biome source**: mangrove swamp (mud, shallow water, mangroves with
  hanging propagules) — no such biome exists in our terrain (5 biomes,
  oak only). Wandering trader sells 1 for 5 emeralds (6% offer) —
  trading scope.

### 1.7 Interactions summary

Flower pot (`potted_mangrove_propagule`, separate block in BLOCK-LIST);
composter 30%; fuel 100 ticks; bee flower tag (§1.1); observer detects
age/stage changes; not a redstone conductor; endermen cannot hold it
`[verify]`; item form is the standing texture.

## 2. ZaCraftntion today

| Aspect | State in code |
|---|---|
| Registry | **No propagule row, no item, no tile.** `BUILTIN_COUNT = 179` (`zc-registry/src/builtin.rs:11`). Grep `mangrove` across `crates/` hits only `"zc:mangrove_planks"` in the `PLANKS` group (`zc-items/src/lib.rs:460`) — and that block itself is not yet implemented (wave 6 pending). |
| Prerequisite blocks | **None exist**: mangrove log/wood/stripped family, mangrove leaves, mangrove roots, muddy mangrove roots, mud, clay, moss block, farmland, mycelium, rooted dirt — all absent. Existing valid supports today: dirt, grass (+snowy), coarse dirt, podzol (+snowy) only. |
| Shape system | `BlockShape` closed enum Empty/FullCube/SlabBottom/SlabTop/NonFull (`zc-registry/src/lib.rs:132`); NonFull = one axis-aligned box. No cross geometry (oak_sapling.md B1), and propagule additionally needs **age-dependent outline height** (5 boxes) + XZ position offset — targeting shape must become state+position-derived, which no current block requires. |
| Waterlogging | States-only precedent: oak leaves carry a `waterlogged` axis (28 states, `builtin.rs:132+`) but mechanics are deferred — decay goes to air, no fluid state is reported, placement never sets it. Propagule is the first block where waterlogging is *load-bearing gameplay* (underwater planting/growth), not metadata. Fluid engine treats water as its own block states (source + levels 7..1, `builtin.rs:216+`); a waterlogged plant cell has no representation in flow/lighting/physics today. |
| Random tick | Wired: `BehaviorEngine::random_tick` (`zc-behavior/src/lib.rs:528+`) gates on `props.random_tick`, dispatches leaves/grass, caller-seeded `next_bounded`. Hanging maturation (deterministic +1) and standing advance (1/7, no light) are two more arms — but note dispatch is by hardcoded state checks (`is_oak_leaves`, grass ids), not a species descriptor; this block adds two more hardcoded arms unless the descriptor refactor lands first. |
| Support predicate | Does not exist (oak_sapling.md §2): no schema field, no sim can-survive hook (`try_place` checks replaceable only, `zc-sim/src/interaction.rs:62+`), no pop-drop channel in `BehaviorOutcome`. Propagule needs **two opposite predicates** (leaves-above for hanging, soil-below for standing) selected by state — the support schema must be state-aware, not per-row. |
| Loot | `props.drop` is per-row; `zc-items::resolve_loot` special-cases gravel/leaves. Age-conditional drop (nothing vs itself) needs state-aware loot — new mechanism, though small. |
| Tree generation | Terrain-only oak placer (`zc-terrain/src/features.rs:488-696`), generation-time, chunk-column output. No runtime placer, no root placer, no branch placer, no decorators (vines/propagules/bee nest), no clearance semantics. Mangrove is the hardest tree feature; oak extraction (oak_sapling.md step 4) is a prerequisite, not a substitute. |
| Bone meal / use-on-block | No bone meal item, no use system; axe-strip viewer intercept is the only precedent. Propagule needs three bone-meal targets: leaves→create hanging, hanging→age+1 (always), standing→45% advance. |
| Tile/atlas | No tiles bundled. Faithful `mangrove_propagule.png` + `mangrove_propagule_hanging.png` verified present in both refs (f32 32×32, f64 64×64), pre-coloured, cutout, no tint. Atlas 62/64 tiles (`zc-meshing/src/tiles.rs:9`) — 2 tiles exactly fill it; atlas growth is a hard prerequisite in practice. |
| Terrain/biome | 5 biomes, oak trees only, no swamp/mangrove swamp, no mud generation. No survival source for the item until biome or trader exists; creative/give first. |

## 3. Gap table

Severity: H = visible wrong behaviour / loop broken, M = specific
systems, L = metadata/future.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Block existence | 40 states, two modes | nothing (not even item) | **H** |
| 2 | Hanging maturation | age 0→4 deterministic per random tick, under mangrove leaves only | no block, no leaves, no hanging support | **H** (the renewal loop) |
| 3 | Conditional loot | hanging age<4 drops nothing; else itself | per-row drop schema cannot express it | **H** (farm exploit if naive) |
| 4 | Standing growth | stage 0/1, 1/7 advance, **no light gate**, underwater OK | no growth engine, no waterlogging mechanics | **H** |
| 5 | Support sets | standing: vegetation+clay+mud+muddy roots; hanging: mangrove leaves above | no predicate/hook/pop-drop at all; most support blocks absent | **H** |
| 6 | Mangrove tree | prop roots seek ground ≤5 out / ≤11 down, mud→muddy roots, branches, vines, hanging propagules, 1% bee nest | oak-only terrain placer; no roots/log/leaves blocks | **H** (hardest tree) |
| 7 | Cross rendering ×2 textures, age-cropped hanging model, XZ offset | diagonal cutout quads, offset per position | box-only mesher, no offset concept | **H** (shared plant geometry + offset) |
| 8 | Outline shape | 2/16 column, height by age (13/10/7/3/0 minY), offset | NonFull single box; state-derived targeting absent | M |
| 9 | Bone meal ×3 targets | leaves→hanging age0; hanging +1 always; standing 45% | no bone meal, no use system | M |
| 10 | Waterlogged fluid behaviour | reports water source, flows, swimmable cell | leaves waterlogged axis is inert metadata | M |
| 11 | Collision/light | none / filter 0 | trivial once row exists | L |
| 12 | Fuel 100, compost 30%, map 7, grass sound, not flammable | metadata | fuel field exists item-side; compost absent; props fields exist | L |
| 13 | Potted variant, trader sale, bee flower | separate systems | absent | L (future) |
| 14 | Survival source | mangrove swamp worldgen / trader | no biome; creative-only until then | M (`--` scope question) |

## 4. Parity plan

Dependency order. Steps 1–3 are shared systems (mostly designed in
oak_sapling.md — referenced, not repeated); propagule-specific work is
steps 4–6. Allocation (parent ledger serialises): **40 state ids**
(full cartesian, encoded keys `zc:mangrove_propagule/a{age}.h{0/1}.s{0/1}.w{0/1}`
until save v2, leaves precedent) **or 14** if owner accepts
reachable-only with command-state loss (§6); **2 tile ids** (standing +
hanging); **1 item id** (`block_item`, fuel 100); 0 recipes.
Prerequisites outside the row: mangrove log family (12 states, 2 tiles),
mangrove leaves (28 states, 1 tile, fixed tint `[verify]`, **no
propagule leaf-loot**), mangrove roots (2 states waterlogged, 2 tiles
side/top), muddy mangrove roots (3 axis states, 2 tiles), mud (1 state,
1 tile) — each its own BLOCK-LIST row/wave.

### Step 1 — Shared sapling systems (from oak_sapling.md)

Cross geometry (`BlockShape::Cross`, cell-light convention, double-sided
pipelines already), support-group schema + sim can-survive hook +
pop-with-drop channel in `BehaviorOutcome`, runtime tree-shape
extraction (`zc-trees` crate recommended there), bone meal item +
use-on-block, atlas growth past 64. Propagule adds three requirements
on top of that design:

- **Support schema must be state-selected**: one block, two predicates
  (above-leaves vs below-soil) chosen by `hanging`. A per-row
  `support_group` field is insufficient; either the field names a
  predicate function or groups become (direction, set) pairs evaluated
  per state. Decide when the schema is built — retrofitting after
  torch/crops land is the expensive path.
- **XZ position offset** for render + outline (vegetation offset):
  deterministic hash of block pos, applied in mesher cross emission and
  physics targeting. All saplings/flowers share it; propagule's narrow
  2/16 column makes its absence most visible. `[verify offset range —
  MC vegetation offset is up to ±0.25 in x/z for offsetType XZ]`
- **State-aware loot**: `resolve_loot` gains the state (it already
  receives the def; pass state id) so hanging age<4 → no drop. Keep the
  rule in items/behavior data, not viewer special-casing.

### Step 2 — Waterlogging mechanics (shared, propagule is forcing case)

Minimum honest slice: placement into water source sets `waterlogged`
(sim placement context: target cell fluid), waterlogged cell reports
fluid to physics medium checks (swim/slow), fluid engine does not flow
*into* a waterlogged cell as if empty nor delete the plant, breaking
the plant leaves water behind (source) `[verify]`, neighbour fluid
updates schedule from waterlogged cells. Full SimpleWaterloggedBlock
parity (flow out of waterlogged slabs/stairs/roots) is the general
system; propagule + roots + leaves are its first consumers. Do not
ship standing propagule with inert waterlogged axis — underwater
planting is its headline behaviour, and an inert axis repeats the
leaves deviation in a place players will immediately test.

### Step 3 — Mangrove prerequisite rows

Log family via species descriptor (not oak clone — pale_oak_wood
analysis already flagged descriptor decision), leaves via descriptor
with distance maintenance anchored on any-log predicate, roots +
muddy roots + mud as data cubes (roots: opacity/filter 1, cutout
lattice texture, waterlogged axis, axe, self-drop; muddy roots: axis,
shovel). These are ordinary waves; they gate step 5's tree output.

### Step 4 — Propagule rows, tiles, item

40 (or 14) appended states with helpers
`mangrove_propagule_state(age, hanging, stage, waterlogged)` /
`is_mangrove_propagule(id)` / field accessors. Row props: opacity 0,
emission 0, Cutout, `BlockShape::Cross`, has_collision false, hardness
0, blast 0, push Destroy, random_tick true, replaceable false,
map_color 7, sound Grass, ignite/burn odds **0/0** (not flammable —
clone trap vs saplings), spawn_surface false, sight_opaque false.
Drop: state-aware (§1.5), not `props.drop`. Tiles: standing +
hanging Faithful copies into both packs + pack.toml (license hygiene
as usual); mesher cross path selects tile by `hanging`, crops hanging
quad height/UV by age minY table (13/10/7/3/0), applies XZ offset.
Targeting: outline box 7..9/16 x/z, y minY..16/16 by age (standing =
age-4 box), offset applied; no collision AABB. Item: `block_item`
placing standing age=4 stage=0 (waterlogged from placement context),
fuel_ticks 100. Creative inventory: one entry (standing default), hide
39 variants.

### Step 5 — Behaviour: hanging maturation, standing growth, bone meal

New `propagule.rs` in `zc-behavior` (or sapling module with species
descriptor — propagule's two modes argue for its own module consuming
shared advance/tree code):

- Random tick: hanging && age<4 → age+1 edit (deterministic, no RNG
  draw — replay note: must not consume from `next_bounded` stream or
  it desyncs other consumers' sequences vs MC-order expectations
  `[design decision: document RNG consumption per arm]`); standing &&
  `next_bounded(7)==0` → advance (stage 0→1, else tree attempt via
  step 6). **No brightness check** (pending §1.4 verification).
- Support pop: `update_delay = 1` neighbour scheduling like leaves;
  scheduled arm re-checks state-selected predicate (above = mangrove
  leaves if hanging; below ∈ support set if standing), pops to air
  (or water if waterlogged `[verify]`) + loot-drop outcome per age
  rule.
- Bone meal entry points: `bonemeal_propagule` (hanging: age+1 if <4,
  always success; standing: 45% advance), and leaves-side creation
  (bone meal on mangrove leaves with replaceable cell below → hanging
  age 0; waterlogged if that cell is water source `[verify]`). Wired
  through whatever use-on-block system step 1 lands.

### Step 6 — Mangrove tree feature (`zc-trees`)

Root placer + branch trunk + blob foliage + decorators, pure shape
function (origin, RNG, cell-reader) shared by terrain and growth:

- Root placement algorithm: column patterns spreading ≤5 out, ground
  search ≤11 down in 9×9, landing-solid rules (mud excluded),
  mud→muddy-roots conversion, water→waterlogged roots, air roots
  allowed (prop roots above ground/water), failure = no edits,
  propagule stays stage 1. **Exact parameters need Mojang
  configured-feature data** (`mangrove` feature: root placer, trunk
  placer, foliage placer, decorators) — Wiki geometry descriptions are
  not sufficient for parity and must not be guessed into code.
- Clearance: ≥6 above; dirt/log/wood in volume non-blocking and
  preserved; other solids follow feature rules `[verify]`.
- Decorators: vines on canopy, hanging propagules under leaves
  (probability `[verify]`), bee nest 1% (defer until bees exist,
  tracked). Leaves written non-persistent, distance-correct.
- Edit volume: roots+trunk+canopy can reach several hundred edits —
  explicit `MAX_TREE_GROWTH_EDITS` bound sized for mangrove, asserted;
  neighbour-wakeup dedup verified (oak_sapling.md B4, worse here).
- Terrain: mangrove swamp biome is a separate worldgen wave; sapling
  growth must not block on it, but `--` obtainability does (§6).

### Tests (exact assertions)

Registry: 40 states round-trip all four fields; keys unique; props
exact (blast 0, push Destroy, random_tick, flammability 0/0, opacity
0). Placement: item places standing age4/stage0/dry on
dirt/grass/coarse/podzol/mud/clay/muddy-roots; refused on
stone/sand/planks/dirt-path/air-below; into water source over mud →
waterlogged standing; never places hanging. Hanging: created age0
under mangrove leaves by bone meal; refused/ not created when cell
below occupied; random tick increments age exactly +1 per pick,
age4 terminal, no RNG consumption; bone meal +1 always, age4 invalid
target. Support: remove leaves above hanging age2 → pop, **no drop**;
age4 → pop + 1 item; break support under standing → pop + 1 item;
replace mangrove leaves with oak leaves above hanging → pop (species
exact). Loot: break standing → 1; hanging age0–3 → 0; age4 → 1;
piston push same table. Growth: standing in darkness (brightness 0
above) still advances on forced 1/7 roll — locks the no-light-gate
rule; underwater waterlogged propagule grows to tree; stage0→1→tree
sequence; obstructed (stone in root landing / <6 above) → no edits,
stays stage 1; dirt column above → tree grows around it, dirt intact.
Tree: roots land on solids ≤11 below, spread ≤5, mud cells on root
paths become muddy roots, submerged roots waterlogged, trunk/canopy
present, leaves non-persistent distance ≤6, hanging propagules
decorated under canopy (forced RNG), edit count ≤ cap, same seed →
identical tree hash, unloaded-chunk border → abort with no partial
tree. Meshing: standing emits cross quads with standing tile;
hanging age0 quad height = 3/16, age4 = 16/16, hanging tile; XZ
offset deterministic per pos and identical in targeting box. Physics:
no collision; raycast hits 2/16 column, misses at 6/16 offset.
Save/replay: all 40 states round-trip; maturation/growth replay-
identical.

## 5. Architecture blockers

### B1. Two-mode block vs per-row schema assumptions

Support, loot, random-tick behaviour, tile, and outline shape all
switch on the `hanging` state axis. Current schema is per-row
(`props.drop`, one shape, one tile mapping, hardcoded behavior arms).
Every one of those needs a state-aware seam, and each seam is shared
with future blocks (support: torch/crops; loot: age crops; tile-by-
state: crops/farmland moisture; shape-by-state: snow layers/crops).
Design the seams once, generically — propagule-specific `if hanging`
sprinkled through mesher/physics/items/sim is how the oak-hardcoding
debt happened.

### B2. Waterlogging as mechanics, not an axis

Leaves shipped a waterlogged axis with no mechanics (recorded
deviation). Propagule cannot: underwater planting/growth is its
defining trait, roots are waterloggable full cubes, and the tree grows
in water. Placement context (target fluid), fluid-state reporting,
flow interaction, break-leaves-water, swim medium — this is the
waterlogging convention decision from the architecture list, forced
now. Sequencing it after propagule rows would bake in a second inert
axis.

### B3. State-conditional loot

Age-gated drop is small code but a schema decision: loot resolution
must receive state, and pop/piston/explosion paths must all consult
it. Getting it wrong in the permissive direction (always drop) silently
destroys the maturation loop's purpose; wrong in the strict direction
(never drop hanging) breaks renewal. Exact-assertion tests per path
(§4) are the guard.

### B4. Mangrove tree feature data

The root placer is an algorithm with tuned parameters (attempt counts,
column patterns, ground-search rules) that Wiki prose does not pin
down. Without Mojang configured-feature data, any implementation is
statistical approximation — acceptable only as an explicit owner
decision (granite-pocket precedent), never presented as parity. Same
data pull would settle trunk/foliage/decorator probabilities and the
tall-variant question.

### B5. Atlas and prerequisite volume

2 tiles into a 62/64 atlas; prerequisite families add ~7 more tiles
and ~46 states before the tree can exist. Atlas growth and the
species-descriptor refactor are both hard prerequisites in practice,
and both are already flagged due — propagule is one more forcing
function, not a new problem.

### Non-blockers checked

Random-tick dispatch + seeded RNG (wired); item drops/pickup (exist);
piston Destroy classification (props-driven, drop channel is B1/B3);
hardness-0 mining path; log axis states pattern for muddy roots;
leaves distance-state pattern for mangrove leaves; Faithful tiles
exist both resolutions, pre-coloured, cutout; u16 state space
(179 + 40 + prerequisites ≈ 265, fine); fuel/compost data fields
(item-side fuel exists).

## 6. Open questions for owner

1. **40 states vs 14 reachable**: full cartesian (command/save/Anvil
   parity, oak-leaves precedent, recommended) or compact reachable-only
   (saves 26 ids, loses command-state round-trip)?
2. **No-light-gate verification**: decompiled code says standing
   propagule random tick ignores brightness; Wiki-derived text implies
   the sapling light rule. Confirm via JE test or Mojang data before
   locking — recommend trusting code and locking with the darkness
   test, flagged until verified.
3. **Tree fidelity**: pull Mojang worldgen feature data for exact root/
   trunk/foliage/decorator parameters (recommended before step 6), or
   statistical mangrove now with exactness tracked as debt?
4. **Sequencing**: propagule rows + hanging loop can ship before the
   tree (plantable, maturable, but standing growth does nothing) —
   acceptable interim, or hold the block until tree lands so it never
   ships half-alive? Recommendation: ship hanging/standing/block
   behaviour with tree attempt explicitly stubbed-failing only if
   steps 1–3 systems are landing anyway for saplings; otherwise wait.
5. **`--` scope**: does done require mangrove swamp worldgen
   (survival obtainability) and bee nest, or is creative-source +
   full mechanics enough, with biome tracked separately?
6. **Waterlogging slice size**: minimal propagule/roots/leaves
   mechanics now vs general SimpleWaterloggedBlock system (slabs/
   stairs/panes later) in one design.

## 7. Size estimate

Propagule-specific: rows/tiles/item S; two-mode behaviour module S–M
(maturation trivial, support/loot seams are the work); age-cropped
cross meshing + offset targeting S given cross geometry exists.
Shared prerequisites: cross geometry M, support system M (state-aware
variant), waterlogging mechanics M–L, bone meal/use S–M, atlas growth
M, species descriptor + mangrove log/leaves/roots/muddy/mud rows M
(mostly data once descriptor exists). The dominant cost is step 6:
mangrove tree feature L (root placer is a real algorithm; also the
largest edit-volume and clearance-rule surface of any tree). Realistic
path: propagule lands as part of a mangrove-family wave after sapling
systems + waterlogging, reaches plantable/maturable parity then, and
earns `--` only with the exact tree feature, hanging decoration
closing the loop, and owner calls on biome/bee-nest scope.
