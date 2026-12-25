# spruce_sapling — deep analysis and exact-parity plan

Status: studied, not implemented. Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 `blocks.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Sapling" / "Spruce"
knowledge, `docs/blocks/analysis/oak_leaves.md` (decay/loot model) and
`podzol.md`, and the current ZaCraftntion code cited inline. No
`oak_sapling.md` exists yet, so shared sapling mechanics are specified
here in full and the oak analysis should reference this file rather than
re-derive them; species-specific facts (2x2 mega growth, podzol
conversion, pine/spruce shapes) are verified separately and flagged
where they rest on Wiki prose rather than dump data. Tree-shape numbers
come from configured-feature knowledge, not the dump (the dump has no
worldgen data) — treat exact height distributions as `[verify]` against
Mojang data-generator output before `--`.

## 0. Verdict in one paragraph

Spruce sapling does not exist in ZaCraftntion at all — no state, item,
tile, or behaviour (grep: zero `spruce_sapling`/`spruce_log`/
`spruce_leaves` in `crates/`; only `spruce_planks` landed in wave 4, and
`zc:oak_sapling` exists only as an unplaceable material item,
`zc-items/src/lib.rs:153`). The block itself is small (2 states,
instant-break, no collision, cross-quad model), but it is the first
block whose entire purpose is a **growth engine** we do not have: no
cross-plant shape in the mesher (NonFull renders as a box), no
support-pop rule for plants, no bone meal, and no tree generator outside
terrain's hardcoded oak (`zc-terrain/src/features.rs:488-695`). Worse,
its products don't exist either: growing it needs spruce log (12 axis/
stripped/wood states) and spruce leaves (28 states), which together
need 3 tiles against an atlas at 62/64 — so atlas growth is a hard
prerequisite, and the honest sequence is atlas → spruce log/leaves →
shared sapling engine (all 8 species from one descriptor) → spruce
shapes incl. 2x2 mega + podzol conversion. Landing the sapling row
alone would make a decorative cross that can never grow: do not ship
that as parity.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:spruce_sapling`, block + item, stack 64 | dump id 26 |
| Hardness / blast | 0.0 / 0.0 (instant break, any tool or hand, always drops itself) | dump |
| States | `stage` 0–1 (2 states; dump state ids 31–32, default 31 = stage 0) | dump |
| Collision | none (`boundingBox: empty`); entities walk through | dump |
| Light | emission 0, `filterLight = 0` (fully transparent to light) | dump |
| Model | cross: two diagonal quads (X from above), cutout alpha, no biome tint (texture pre-coloured; unlike leaves) | Wiki/model knowledge |
| Selection/targeting box | centred column approx. 0.4 wide × 0.8 tall `[verify exact]` — smaller than the visual cross | Wiki knowledge |
| Map color | 7 PLANT `[verify — not in dump]` | Wiki infobox pattern |
| Sound group | grass | Wiki |
| Flammable | ignite 30 / burn 60, catches from lava `[verify — plant-class values, not in dump]` | Wiki fire table pattern |
| Push reaction | DESTROY (piston breaks it, drops item) | Wiki piston table |
| Compost | 30% chance to raise composter level | Wiki |
| Fuel | 100 ticks (5 s) in furnace | Wiki fuel table |
| Tags | `saplings`, `mineable/axe`? — no: saplings are instant-break with anything; relevant tags are `saplings` and `flower_pots` adjacency via potted variant | Wiki `[verify]` |
| Renewable | yes (spruce leaves drop, §1.5) | Wiki |

Both stages render **identically** — `stage` is invisible progress, not
a visual size change. This matters for save/replay: stage must persist
in the state id (it does in Minecraft), not be recomputed.

### 1.2 Placement and support

- Placeable only on blocks in the `#minecraft:dirt` tag (dirt, grass
  block, podzol, coarse dirt, rooted dirt, mycelium, moss block, mud,
  muddy mangrove roots `[verify exact tag membership in 26.1]`) or
  farmland. Notably **podzol is valid support**, which is what makes
  mega-spruce podzol conversion (§1.4) self-sustaining.
- If support is removed/replaced (block broken, piston, fluid flow into
  the sapling cell), the sapling pops off and drops itself as an item.
  It is also destroyed (drops) by flowing water/lava entering its cell.
- Not waterloggable. Placing in a flower pot converts to the separate
  `potted_spruce_sapling` block (dump id 414, drops pot + sapling);
  potted saplings never grow. That is its own BLOCK-LIST entry, not
  part of this block's `--`, but the interaction (right-click pot with
  sapling) belongs to the pot wave.
- Snow layers / replaceable plants: sapling placement replaces
  replaceable blocks per normal rules; a snow layer above does not
  kill it.

### 1.3 Growth — shared sapling mechanics

- **Random tick:** if light level at the sapling is **≥ 9** and a
  1-in-7 roll succeeds, advance: stage 0 → stage 1; stage 1 → attempt
  tree growth. Failed growth (insufficient space) leaves it at stage 1
  and it retries on later random ticks. Expected time to grow at full
  light is on the order of minutes (two successful 1/7 rolls at
  randomTickSpeed 3 sampling) `[exact expectation depends on section
  sampling; do not hardcode a timer — reproduce the roll]`.
- **Bone meal:** each application has a **45%** chance to advance one
  step (stage 0→1, or stage 1→growth attempt). Bone meal works
  regardless of light level `[verify]`, and on a 2x2 arrangement
  applying it to any one of the four attempts mega growth (§1.4).
  Particles + sound on use; consumed even on the 55% failure.
- **Space check:** the tree feature only overwrites replaceable cells
  (air, leaves, logs, saplings, vines, plants `[verify set]`); solid
  obstructions abort growth (sapling stays, stage 1). Growth does not
  require sky access beyond the random-tick light gate — a sapling
  under a glass roof at light ≥ 9 grows if the volume fits.
- **2x2 detection:** before single growth, the engine checks whether
  this sapling is part of a 2x2 square of same-species saplings (all
  four cells, any stage). For spruce (also jungle, dark oak, pale oak
  `[verify pale]`) a complete square grows the mega variant and
  consumes all four; an incomplete square grows a normal single tree
  from the triggering sapling and leaves neighbours untouched. Oak/
  birch/acacia/cherry have no mega form and ignore the square.
- Grown leaves are `persistent=false` with distance derived from the
  new trunk (decay rules per `oak_leaves.md`); grown logs are axis=y
  (mega trunk 2x2 axis=y, branches axis x/z where they extend
  horizontally `[verify branch axis assignment]`).

### 1.4 Spruce-specific growth

Single sapling grows one of two shapes at random `[ratios verify]`:

- **Spruce tree:** conical layered canopy, trunk roughly 6–10 blocks,
  leaf layers shrinking toward the top with the classic alternating
  5x5/3x3-ish footprint and corner trimming.
- **Pine tree:** taller bare trunk (roughly 7–11) with canopy only in
  the top few layers; visually distinct silhouette.

2x2 square grows one of two mega shapes:

- **Mega spruce:** 2x2 trunk, height roughly 15–25 `[verify range]`,
  layered canopy with horizontal branch logs, and **podzol
  conversion**: dirt/grass/coarse-dirt blocks in a disc around the
  trunk base (radius a few blocks, probability falling with distance
  `[exact radius/probability curve verify against configured feature]`)
  convert to podzol. This is the only renewable podzol source besides
  silk-touch mining, and the reason podzol (wave 4) and this block are
  coupled.
- **Mega pine:** similar 2x2 trunk/canopy, **no podzol conversion**
  `[verify the spruce/pine mega split and which one converts]`.

Exact layer radii, corner-cut probabilities, branch placement, and
height distributions are configured-feature data. Approximating shapes
from memory and marking `--` would repeat the granite-pocket mistake
(Wiki prose ≠ Java parameters): either pull Mojang worldgen data or
label shapes approximate and withhold `--`.

### 1.5 Obtaining

- **Spruce leaves decay/break loot:** sapling 5% base (1/20), Fortune
  I 1/16, II 1/12, III 1/10 — same table shape as oak
  (`oak_leaves.md`), minus apple/stick entries `[verify spruce leaves
  loot: no apple; sticks yes 2%]`. Shears/silk give the leaf block
  instead.
- Natural generation: spruce trees in taiga / old-growth taiga /
  snowy taiga / windswept hills variants `[verify biome list]`; the
  sapling item itself also appears in some chest loot and wandering
  trader trades (1 emerald) `[verify]`.
- No crafting recipe. Compost/fuel/pot uses per §1.1–1.2.

## 2. ZaCraftntion today

- **Absent entirely:** no `zc:spruce_sapling` state/item/tile, no
  `spruce_log` family, no `spruce_leaves`. Registry is at 179 states,
  atlas 62/64 tiles — the products alone (log end/side + leaves = 3
  tiles) overflow the atlas before the sapling's own tile.
- **Oak sapling is a dead item:** `zc:oak_sapling` material
  (`zc-items/src/lib.rs:153`) drops from oak leaves loot but cannot be
  placed (no block) and cannot grow. Any sapling engine must fix oak
  too, or spruce would be the only growable species — descriptor-first
  is not optional.
- **No cross-plant rendering:** mesher `BlockShape::NonFull` emits a
  box (`non_full_extents`, `zc-meshing/src/mesher.rs:62-83`); there is
  no diagonal-quad path, no double-sided cutout plant material. Torch/
  lantern/lever/wire are the only NonFull precedents and all are boxes.
- **No plant support rule:** placement (`zc-sim` interaction) checks
  replaceability of the target cell only; nothing validates the block
  below, and behavior has no support-pop step (wire pops via
  `redstone.rs:83-88` is the closest precedent; falling blocks are the
  other). A sapling placed today (if it existed) would float.
- **Random-tick dispatch exists** (`zc-behavior/src/lib.rs:528-560`,
  schema-gated `random_tick`, caller-seeded RNG, sky-darkening) and
  already drives grass and leaves — sapling growth slots into it, but
  note the light gate needs **effective brightness at the sapling**
  (grass uses brightness *above*; sapling checks its own cell
  `[verify]`), and behavior currently returns edits only: a tree is
  potentially hundreds of edits plus neighbour wakeups, which stresses
  `BehaviorOutcome` edit bounds designed for fluids/redstone. Tree
  placement may need its own outcome channel or a bounded-edit
  exemption with a stated cap (mega spruce worst case must be counted).
- **Tree generation exists only as terrain oak:**
  `zc-terrain/src/features.rs:488-695` places oak trunks/canopies
  during chunk generation with jittered-grid placement. It is not a
  reusable "grow tree at pos" feature: no space check, no species
  parameter, writes directly into section storage. Sapling growth
  needs a behavior-side feature placer sharing shape code with terrain
  (one shape definition, two callers) — do not fork a second oak.
- **Podzol exists** (state 171, snowy 173, wave 4) so conversion has a
  target; coarse dirt (170) exists as a conversion input. Dirt/grass
  exist. Farmland, mycelium, rooted dirt, moss, mud do not — support
  set will be partial until their waves; the support predicate must be
  data (tag-like list), not a hardcoded match that silently omits them.
- **No bone meal, composter, or flower pot** anywhere in `crates/`.
  Bone meal is part of this block's usable parity (45% advance);
  compost/pot are their own blocks but consume this item.
- **Faithful texture present upstream:** `spruce_sapling.png` verified
  in both `~/workspace/faithful-ref/f32` (32×32) and `f64` (64×64),
  palette PNG with alpha; not bundled in either pack. Cross model
  needs the alpha-cutout path leaves already use, plus transparent-RGB
  dilation consideration for minification fringe (glass analysis note).

## 3. Gap table

| # | Gap | Severity | Shared with |
|---|---|---|---|
| 1 | Block/item/tile absent (2 states, 1 tile, 1 item) | trivial alone | — |
| 2 | Products absent: spruce log family (12 states, 2 tiles), spruce leaves (28 states, 1 tile) | blocker | spruce_log/leaves waves |
| 3 | Atlas 62/64: sapling+log+leaves = 4 tiles > 2 free; growth + tint-mask widening first | blocker | all future waves |
| 4 | No cross-quad plant shape in mesher/physics targeting | major | all saplings, flowers, grass plants |
| 5 | No support validation on placement, no support-pop on neighbour change/fluid entry | major | all plants, torch-class props partially |
| 6 | No growth engine: stage advance, 1/7 random-tick roll, light ≥ 9 gate, space check, 2x2 detection | major | all 8 sapling species |
| 7 | No tree feature placer reusable by behavior (terrain oak is generation-only) | major | terrain + sapling, all species shapes |
| 8 | Spruce shapes (spruce/pine, mega spruce/pine) exact parameters unverified (no worldgen data locally) | major for `--` | granite-pocket precedent |
| 9 | Podzol conversion disc radius/probability unverified | medium | podzol renewability |
| 10 | No bone meal item/interaction (45% advance, 2x2 trigger) | medium | crops, grass, coral, etc. |
| 11 | BehaviorOutcome edit bounds vs tree-sized edit sets | medium | behavior architecture |
| 12 | Leaves loot for spruce (5% sapling) needs spruce leaves + species loot table | medium | leaves descriptor |
| 13 | No taiga biome / spruce worldgen (survival source), no trader/chest loot | medium | terrain biomes |
| 14 | Compost 30%, fuel 100, potted variant — consumers absent | minor | composter/furnace/pot waves |
| 15 | Map color / flammability / selection box exact values unverified | minor | data pull |

## 4. Parity plan (dependency order)

Allocation needs, **no ids claimed** (parent serialises the ledger):
this block = **2 states + 1 tile + 1 item**. Prerequisites not counted
here: atlas growth, spruce log family (12 states/2 tiles/4 items),
spruce leaves (28 states/1 tile/1 item).

1. **Atlas growth** (`zc-render`/`zc-meshing`): grid past 8x8 and
   widen/replace the u64 untinted mask. Already the wave-6 blocker;
   sapling wave cannot land before it.
2. **Spruce log + leaves** via species descriptor (log-family and
   leaves machinery generalised from oak, per pale_oak_wood analysis
   warning against cloning oak helpers): axis/stripped/wood states,
   leaves distance/persistent/waterlogged, species loot table
   (sapling 5%, sticks, no apple).
3. **Cross-plant shape** (`zc-registry` shape variant or
   `zc-meshing` plant path + `zc-physics` targeting box): two diagonal
   cutout quads, double-sided, no collision, opacity 0, selection box
   per §1.1. One engine for all saplings/flowers/short grass.
4. **Plant support system** (`zc-sim` placement predicate +
   `zc-behavior` neighbour-change pop with item-drop outcome):
   support set as data (`#dirt`-equivalent list + farmland when it
   exists), pop on support loss and fluid entry, drop self exactly
   once. Wire-pop precedent in `redstone.rs` shows the pattern.
5. **Sapling descriptor + growth engine** (`zc-behavior` new module,
   species table: support set, mega-capable flag, shape fn): stage
   states, random-tick 1/7 roll at light ≥ 9, bone-meal 45% advance
   (item + use interaction in viewer/sim, consumed on failure),
   2x2 detection before single growth, space check against replaceable
   set, deterministic caller-seeded RNG (replay-safe). Decide
   `BehaviorOutcome` capacity for tree edits explicitly: count mega
   worst case, state the cap in code and tests.
6. **Tree feature placer** shared by terrain and behavior: shape
   functions per species/variant (spruce, pine, mega spruce, mega
   pine; oak migrated onto it), writing through a bounded edit sink,
   leaves persistent=false, neighbour wakeups for distance/decay.
   Shape parameters from Mojang data if pulled; otherwise labelled
   approximate and `--` withheld.
7. **Podzol conversion** in mega-spruce placer: convert
   dirt/grass/coarse in disc with verified radius/probability; test
   that saplings planted on converted podzol survive (support set
   includes podzol).
8. **Row + item + tile**: 2 states (stage encoded in key until save
   v2), props (blast 0, push Destroy, random_tick, drop self, map
   colour/flammability once verified), Faithful tile both packs with
   license credit, creative inventory lists stage-0 only.
9. **Tests**: stage advance only at light ≥ 9 with seeded roll;
   bone-meal 45% branch both ways; support pop drops exactly one;
   placement refused on stone, accepted on podzol/coarse; 2x2 grows
   mega and consumes four, 3-of-4 grows single; obstructed growth
   stays stage 1; mega conversion only touches eligible ground;
   grown leaves decay after trunk removal (distance integration);
   determinism: same seed → identical tree edit set.

## 5. Architecture blockers / redesign notes

- **Species descriptor, third time asked.** Planks, log family, and
  now saplings all hit the same fork. Sapling growth is where cloning
  hurts most: 8 species × (support, mega flag, 1–4 shapes, loot) as
  hand-written matches guarantees drift (oak sapling already orphaned
  as a dead item). One const descriptor table generating rows, props,
  loot, and shape dispatch; spruce is the proof species because it
  exercises mega + conversion, oak migrates onto it in the same wave.
- **BehaviorOutcome edit volume.** Fluids/redstone caps assume small
  edit sets; a mega spruce is hundreds of blocks. Either a dedicated
  tree-placement outcome or a documented larger cap with the mega
  worst case counted — silently truncating a tree is the failure mode
  to design against.
- **Terrain/behavior shape sharing.** Terrain writes sections
  directly; behavior edits go through relight/remesh/replay. The shape
  function must be pure (pos, species, RNG → edit list) with two thin
  appliers, or oak shapes will diverge between worldgen and growth.
- **Light gate semantics.** Random-tick dispatch passes sky-darkening;
  sapling needs effective brightness ≥ 9 at its cell including block
  light. Reuse grass's brightness helper, parameterised by cell —
  do not copy it.
- **No `--` without shape data.** Same rule as granite pockets:
  Wiki-prose tree shapes are approximate; exact parity needs Mojang
  configured-feature data. Owner decides data pull vs approximate.

## 6. Owner questions

1. Pull Mojang worldgen/configured-feature data now (exact spruce/pine/
   mega shapes, podzol disc, pocket parameters for granite wave too),
   or ship approximate shapes with `--` withheld?
2. Sapling engine wave scope: all 8 species descriptor + oak/spruce
   shapes first (recommended), or spruce-only vertical slice?
3. Bone meal in the same wave (needed for usable parity/testing) or
   deferred with crops?
4. Does `--` for spruce_sapling require taiga worldgen (natural
   source), or is leaves-loot renewability enough once spruce leaves
   exist? (Same precedent question as podzol/mycelium.)
5. Mega spruce vs mega pine: confirm podzol conversion belongs to
   mega spruce only, and whether the 50/50 variant split `[verify]`
   is acceptable to encode from Wiki or waits for data pull.
