# birch_sapling — deep analysis and exact-parity plan

Status: studied, not implemented. Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 `blocks.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Sapling", "Birch" and
"Tree" articles (accessed 2026-12-25), `docs/blocks/analysis/oak_leaves.md`
(format + leaves/decay context), and the current ZaCraftntion code cited
inline. Numbers not in the dump are Wiki-sourced and flagged where the
exact value could not be verified from a primary source.

## 0. Verdict in one paragraph

Birch sapling does not exist in ZaCraftntion at all — no block, no item,
no tile — and neither do the blocks it grows into (birch log, birch
leaves; only birch *planks* landed, in the wave-5 working tree). The
sapling row itself is trivial (2 `stage` states, hardness 0, no
collision, cross model), but it is the first block whose whole purpose
is a **runtime tree-feature placement**: every tree in the game today is
painted by `zc-terrain` at chunk generation, oak-only, into a
`ChunkColumn` under construction. Growing a birch needs that placer
extracted into a species-parameterised feature engine that can write
into a live `World` through behavior outcomes (edits + relight/remesh +
neighbour wakeups), plus three smaller shared systems the sapling is
also first to need: cross-quad (X-model) meshing, support-validated
placement with pop-on-support-loss, and a plant random-tick growth
branch. Two facts worth stating plainly because they are commonly
misremembered: **tall/super birch can never grow from a sapling** (0%
chance — worldgen-only, old growth birch forest/meadow), and the two
stages are visually identical, so `stage` is pure save/observer state.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:birch_sapling`, block + item, stack 64 | dump + Wiki |
| Hardness | 0.0 — instant break with any tool or fist | dump + Wiki |
| Blast resistance | 0.0 | dump (`resistance`) |
| Luminous | no (emission 0) | dump |
| Light filtering | `filterLight = 0`, transparent | dump |
| Collision | none (`boundingBox: empty`); entities walk through | dump + Wiki ("non-solid") |
| Targeting/outline shape | small centred box, not the full cube — exact extents unverified ⚠️ (verify against Mojang data; cross plants are commonly `2/16..14/16` × `0..12/16`, do not copy blindly) | Wiki model |
| Model | cross (two diagonal quads, `birch_sapling.png`, cutout alpha), no tint (pre-coloured; unlike oak leaves the texture is not greyscale) | Wiki + Faithful file |
| Waterloggable | no; flowing water breaks it and it drops as an item | Wiki (plant rules) |
| Push reaction | DESTROY (piston destroys it, drops item; not sticky-pulled) | Wiki plant rules ⚠️ (verify per-block; standard for saplings) |
| Replaceable | no — placing a block into its cell does not replace it; it must be broken first ⚠️ (verify; unlike tall grass) | Wiki |
| Flammable | flammable plant; exact ignite/burn odds unverified ⚠️ (do not guess 60/100 from grass) | Wiki |
| Map color | unverified ⚠️ (PLANT 7 is the guess to check, not a fact) | — |
| Sound group | grass-like plant sounds ⚠️ (exact group unverified) | Wiki |
| Compost | 30% chance to raise compost level by 1 (same class as leaves) | Wiki compostables |
| Fuel | sapling item burns 100 ticks (5 s) in a furnace | Wiki fuel table |
| Tags | `saplings`, `mineable/axe` is *not* required (hardness 0); exact tag list unverified ⚠️ | Wiki data values |
| Renewable | yes — 5% drop from birch leaves (1.5) | Wiki |

### 1.2 Block states — 2

`stage` ∈ {0, 1} (dump: state ids 33–34 in 26.1, default 33 = stage 0).
Both stages render identically with default resources. Stage is the
growth counter: a successful growth step moves 0 → 1, the next
successful step attempts tree placement (1.4). There is no age beyond
1, no waterlogged axis, no facing. `/setblock` can place either stage;
observer updates fire on the stage change even though nothing visual
changes.

### 1.3 Support and light (survival vs growth — two different rules)

Plantable/support blocks (Wiki "Birch", sapling support list): dirt,
grass block, coarse dirt, podzol, mycelium, rooted dirt, moss block,
pale moss block, farmland, mud, muddy mangrove roots. Explicitly not:
dirt path, sand, stone, leaves, logs. (Farmland is on the Wiki birch
list; some secondary guides claim otherwise — trust the Wiki list,
verify against the `dirt`-family tag + farmland exception in Mojang
data before coding the predicate ⚠️.)

- **Survival:** if the block below stops being a valid support, the
  sapling pops off and drops itself as an item (same family of rule as
  torch/wire support, but the support set is a soil tag, not "solid
  full cube"). Piston-pushing the soil, breaking it, or it turning to
  dirt path all pop the sapling.
- **Growth light:** the block *above* the sapling needs light level
  ≥ 9 (effective brightness, so night sky does not count) for a random
  tick to advance the stage. Bone meal bypasses the light check.
- A "sapling uproots in darkness (light ≤ 7)" rule appears in some
  tree references; it is **not** asserted for JE here ⚠️ — JE survival
  is support-based; verify before implementing any darkness pop.

### 1.4 Growth

- **Random tick:** when random-ticked (JE `randomTickSpeed = 3` per
  section per tick, so a given sapling is picked on average once per
  4096/(3·20) ≈ 68 s) and the light rule passes, **1/7 chance** to
  advance one stage. Two successes are needed (0 → 1 → tree attempt),
  so mean time to tree in continuous light ≈ 14 picks ≈ 16 min;
  outdoors, night pauses progress. Failed space check at the tree
  attempt leaves the sapling at stage 1 (it does not reset to 0) and
  later random ticks retry.
- **Bone meal:** each use has a **45% chance** to advance one stage
  (mean ≈ 4.4 bone meal per tree from stage 0), ignoring light.
  Whether bone meal is consumed on a failed space check at stage 1 is
  unverified ⚠️ (secondary sources conflict; check JE behaviour
  before wiring the item-use path).
- **Tree produced:** normal birch only, trunk **5–7 logs** tall,
  straight, no branches, blob canopy (radius-2 lower layers, radius-1
  top, corner trimming — same foliage-placer family as oak; exact
  configured-feature parameters, corner probabilities and height
  distribution need the Mojang worldgen data pull ⚠️, the dump has no
  feature data). Leaves are birch leaves at correct `distance`,
  `persistent=false`; soil under the trunk becomes dirt if it was
  grass (tree feature rule, already mirrored for oak in terrain).
- **Tall/super birch: 0% from saplings.** Super birches (trunks up to
  ~13) generate only naturally in old growth birch forest and rarely
  meadow; "only normal birches can be grown from saplings" (Wiki).
  There is no biome-dependent sapling variant and no 2×2 birch
  (2×2 birch saplings grow nothing; birch is 1×1 only).
- **Space requirement:** 3×3 column unobstructed for at least 6 blocks
  above the sapling (7 including its own cell), plus 5×5 clearance
  for the top 3 layers of the final height; no horizontal clearance
  needed at the base (a sapling in a 1-deep hole can grow). The tree
  variant/height is chosen before the space check, so a tall roll in
  a cramped box fails that attempt rather than shrinking. Logs/leaves
  of the same species in the way are ignored by the obstruction check
  for birch (Wiki tree-farming note) — exact replaceable-set for
  feature placement (air, leaves, plants, water?) needs the feature
  data ⚠️.
- **Bee nest:** a birch (like oak) grown within 2 blocks of a flower
  has a 5% chance to generate with a bee nest (1–3 bees). Depends on
  flower/bee systems that do not exist yet; record, defer.
- Growth works in any dimension given soil + light + space (no biome
  gate); chunk must be loaded/random-ticking.

### 1.5 Obtaining, breaking, drops

- Birch leaves (broken without shears/Silk Touch, or decayed): **5%
  (1/20)** birch sapling, Fortune improves it on the same denominators
  as oak leaves (20/16/12/10); sticks 2% also roll; **no apple**
  (oak-only). Shears/Silk Touch give the leaf block instead.
- The sapling block itself: instant break, always drops itself ×1,
  any tool/fist, no Fortune effect. Explosion/water/piston/support-pop
  also drop the item (subject to explosion drop-decay context).
- Potted birch sapling is a separate block (`potted_birch_sapling`,
  later in BLOCK-LIST) — flower pot interaction, never grows.
- Compost 30% (1.1); fuel 100 ticks; no crafting recipe consumes it
  except as compost/fuel; wandering trader sells saplings (trade
  system, deferred).

### 1.6 Rendering

Cross model: two diagonal quads through the cell centre, cutout,
double-sided, full-brightness sampled at the sapling position (plant
lighting), no tint, no AO darkening of the kind cubes get. Stage does
not change the model. Faithful `birch_sapling.png` exists upstream at
32×32 and 64×64 (`~/workspace/faithful-ref/f32|f64/.../block/`), not
yet bundled. Inventory icon is the flat texture.

## 2. ZaCraftntion today

| Aspect | State in code |
|---|---|
| Registry | No birch sapling state. Registry is at 179 states in the wave-5 working tree (`BUILTIN_COUNT`, `crates/zc-registry/src/builtin.rs:11`); birch exists only as `BIRCH_PLANKS` (174). No birch log, no birch leaves — the growth *output* blocks are as absent as the sapling. |
| Items | No `zc:birch_sapling` item. Precedent is half-built: `zc:oak_sapling` exists as a `Material` (`crates/zc-items/src/lib.rs:153`) dropped by oak-leaf loot (`resolve_loot`, 5% branch), but material items are not placeable (viewer hotbar sync maps non-block items to air), so even oak saplings cannot be planted. No bone meal, no composter, no flower pot anywhere in `crates/`. |
| Meshing | No cross-quad geometry. `BlockShape` is `Empty/FullCube/SlabBottom/SlabTop/NonFull` (`zc-registry/src/lib.rs:132`) and `NonFull` renders as an axis-aligned box from `non_full_extents` (`zc-meshing/src/mesher.rs:68`, fallback 8/16 cube). A sapling row today would render as a small box with the sapling texture on its faces — visibly wrong. Atlas is at 62/64 tiles in the working tree, so the 1 tile it needs fits, barely; atlas growth is already owed. |
| Physics/targeting | `collision_shape` returns `None` for `has_collision=false` ✓; but `is_targetable` accepts any non-`Empty`, non-fluid shape and `targeting_shape` falls back to the centred 8/16 box for unknown `NonFull` (`zc-physics/src/shapes.rs:85-110`) — usable interim, wrong extents. |
| Placement/support | `zc-sim` `try_place` (`interaction.rs:62`) validates only that the target cell is replaceable (schema-driven since wave 3); there is no below-support validation for any block, and no pop-on-support-loss for plants. The only support-pop precedent is redstone wire (`is_wire_support`, solid-full-cube-below, `zc-behavior/src/redstone.rs:67`) — wrong predicate for soil, right shape of mechanism. |
| Random tick | Dispatch exists and is wired: `BehaviorEngine::random_tick` (`zc-behavior/src/lib.rs:528`) gates on `props.random_tick`, passes `sky_darkening` and a caller-seeded `next_bounded`, and currently branches only to oak leaves decay and grass. A sapling branch is a small addition; the 1/7 roll and light-above check fit the existing signature. |
| Tree generation | Oak-only, generation-time only: `tree_in_cell`/`place_trees_in_column` (`zc-terrain/src/features.rs:488,561`) place trunk+canopy into a `ChunkColumn` being built, pure function of seed/cell, trunk height 4–6, radius-2/1 canopy with hash corner-trimming, grass-under-trunk → dirt. Nothing can place a tree into a live `World` at runtime, return the edit list for relight/remesh, respect obstruction/replaceable rules against player builds, or parameterise species (log/leaves ids, height range, canopy shape are hardcoded oak). |
| Leaves anchor | Oak leaves distance maintenance checks `oak_log_family` specifically (`zc-behavior/src/leaves.rs`); birch leaves (when they exist) need the generic `#logs`/`prevents_nearby_leaf_decay` predicate or birch canopies will decay off birch trunks — the pale_oak_wood analysis flags the same oak-hardcoding. |
| Schema | `BlockProps` has blast/push/flammability/random_tick/replaceable/map_color/sound/drop/spawn_surface/sight_opaque — enough for the static row (push Destroy, random_tick true, drop self, spawn_surface false). No fields for support set, compost chance, or growth; compost/fuel belong item-side (`fuel_ticks` exists on `ItemDef`; no compost field). No `SoundGroup` verification for plants. |
| Biomes/worldgen | No birch forest, old growth birch forest, meadow, or flower systems; terrain biomes are Ocean/Plains/Forest/Desert/RockyHills and trees are oak. Natural birch/super-birch generation and bee nests have no home yet. |

## 3. Gap table

Severity: H = visible wrong behaviour / block unusable, M = wrong in
specific systems, L = metadata/future systems.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Block + item exist | 2 stage states, placeable item | absent entirely (planks only) | **H** |
| 2 | Growth into tree | stage 0→1→birch, 1/7 per lit random tick | no sapling branch in random tick; no runtime tree placer | **H** |
| 3 | Growth output blocks | birch log (axis) + birch leaves (28 states) | neither exists | **H** (blocks `--`) |
| 4 | Cross model | two diagonal cutout quads | mesher has boxes only; would render 8/16 cube | **H** |
| 5 | Support placement + pop | soil-tag support; pops as item when support lost | no placement validation, no plant pop | **H** |
| 6 | Light gate | light ≥9 above sapling for random-tick growth; bone meal bypasses | dispatch passes sky_darkening; no sapling check; no bone meal item/use path | M |
| 7 | Space/obstruction check | 3×3×6 + 5×5 top layers, variant rolled first, fail = stay stage 1 | no feature-placement validity concept | M |
| 8 | Tall birch | 0% from sapling, worldgen-only | n/a — must not be implemented as a sapling chance | — (trap) |
| 9 | Drops | itself ×1 instant; leaves 5% sapling (+sticks, no apple) | oak-leaf loot exists; birch leaves/loot absent | M |
| 10 | Compost 30% / fuel 100t | item-side data | fuel field exists; no compost field/system | L |
| 11 | Piston/water | DESTROY push, water breaks → item | push field exists; fluid-vs-plant break rule unverified in fluid engine | M |
| 12 | Bee nest 5% near flowers | growth-time decoration | no flowers/bees/nest | L (deferred) |
| 13 | Potted variant | separate block, never grows | no flower pot | L (own wave) |
| 14 | Map color / sound / flammability odds / outline extents | exact values exist in Mojang data | unverified ⚠️ — must not be guessed into the row | L |
| 15 | Hardness/blast/collision/filterLight | 0 / 0 / none / 0 | schema can express exactly ✓ | — |

## 4. Parity plan

Dependency order. The sapling row is step 1; everything that makes it
*do* anything is shared machinery, most of it bought once for all nine
sapling species.

### Step 1 — rows, item, tile (data only)

Append 2 states (`zc:birch_sapling` stage 0, `zc:birch_sapling/stage1`
or the encoded-key convention leaves use — claim no ids here, parent
ledger assigns), `BlockShape::NonFull`, `has_collision=false`,
opacity 0, hardness 0, cutout, props: blast 0, push Destroy,
random_tick true, replaceable false, spawn_surface false, drop
`zc:birch_sapling`. Item row as `Block(stage0)` with `fuel_ticks=100`
(converting the oak sapling material precedent to a block item is the
same edit). One tile from Faithful `birch_sapling.png` both packs
(62/64 atlas — fits; do not let this wave be the one that silently
overflows). Creative inventory lists stage 0 only (state-variant
filter precedent from leaves/log axis).

### Step 2 — cross-quad meshing (shared plant geometry)

New mesher path for cross-model blocks: two diagonal quads
(corner-to-corner, full cell height), cutout layer, double-sided
(winding or two quads per diagonal), plant lighting (sample light at
the cell, no face AO), no tint. Key it off a shape/schema flag
(e.g. `BlockShape::Cross`) rather than a sapling id list — flowers,
grass, crops, mushrooms all reuse it. Physics: collision stays
`None`; targeting extents set from verified Mojang shape ⚠️.
Tests: exactly 4 triangles/2 quads per sapling, no faces culled by
neighbours, light value follows cell light, tile correct both packs.

### Step 3 — support predicate, placement validation, pop (shared plant rule)

One soil-support predicate in `zc-behavior`/`zc-registry` data
(support set from §1.3, verified against tag data ⚠️; farmland
included per Wiki). Consumers: `zc-sim` placement refuses sapling
placement without valid support below (and, generally, any future
support-requiring block via schema flag); `neighbor_changed` schedules
a support check for plant cells above a changed block; failed check
removes the sapling and emits a drop outcome for the composition root
(item-drop entity exists). Wire's solid-cube predicate stays separate
— do not merge the two support notions. Fluid flow into the cell
breaks it the same way (verify fluid engine treats it as
non-replaceable-but-breakable, not as an obstacle or silent overwrite).

### Step 4 — birch log + birch leaves (prerequisite blocks)

Growth needs somewhere to land: birch log family (axis states,
stripped, wood — species-generalised log machinery, not a second oak
clone; see pale_oak_wood analysis) and birch leaves (28 states,
fixed tint colour — birch is a fixed-colour leaf exception, not
biome-tinted, per oak_leaves §1.6; exact fixed colour ⚠️ verify).
Leaves distance anchor must become the generic logs predicate.
Birch-leaf loot: sapling 5% / sticks 2% / no apple, Fortune
denominators as oak.

### Step 5 — runtime tree feature engine + sapling growth branch

Extract the tree placer from `zc-terrain` into a species-parameterised
feature function usable both at generation (into `ChunkColumn`) and at
runtime (into live `World`, returning `BehaviorOutcome`-style edits +
schedule requests so relight/remesh/neighbour-wake reuse existing
paths). Species descriptor: log/leaves state ids, trunk height range
(birch 5–7), canopy placer parameters, obstruction/replaceable set,
soil conversion. Determinism: runtime growth rolls come from the
caller's seeded RNG (`next_bounded` already threaded through random
tick), never a fresh entropy source, so replays stay exact.
Sapling random-tick branch: light-above ≥9 (effective brightness with
`sky_darkening`, same helper family as grass), `next_bounded(7)==0`
advances; stage 1 success attempts placement — space check per §1.4
(3×3×6, 5×5 top layers, height rolled before check), failure leaves
stage 1 untouched. Bone meal: item + use-on-block path (shared
tool/item-use seam) with 45% advance roll, light bypass, consumption
rule verified ⚠️. Bee-nest decoration explicitly deferred until
flowers exist; record the 5%-within-2-of-flower rule in the descriptor
so it is not forgotten.

### Step 6 — worldgen birch (separate, later)

Birch forest / old growth birch forest / meadow biomes, natural birch
and super-birch (trunk to ~13, worldgen-only) features, fallen birch,
leaf litter. Not required for the sapling block to earn `--` if the
owner accepts the precedent that `--` covers block + growth, with
natural generation tracked under biomes; flag as owner question.

### Tests (exact assertions)

Registry: 2 states round-trip, keys unique/save-safe, creative list
shows one entry. Placement: succeeds on every §1.3 support, refused
on stone/sand/leaves/dirt-path/air; breaking/piston-moving the soil
pops exactly one sapling item; water flow breaks and drops.
Growth: forced random ticks with seeded RNG — stage advances only on
the 1/7 roll, only with light-above ≥9 (assert 8 fails, 9 passes,
night sky-darkening blocks, torch light passes); stage 1 + clear
3×3×6 grows a birch with trunk height in 5..=7 over many seeds, never
taller (super-birch absence asserted), leaves `persistent=false` with
distance ≤6 (canopy does not self-decay), grass soil → dirt;
obstructed column (block at +6, wall in 5×5 top layer) fails and
sapling remains stage 1; 2×2 birch saplings grow nothing extra.
Bone meal: 45% branch via seeded rolls, bypasses darkness.
Meshing: cross quads count/tile/light. Loot: birch leaves sapling
denominators, no apple branch. Determinism: same seed + same random
ticks → identical world hash.

## 5. Architecture blockers

### B1. No runtime feature placement — the real blocker

Trees exist only as generation-time painting into an under-construction
column (`zc-terrain`), oak-hardcoded. Sapling growth, bone-meal trees,
structure placement, and every future feature need the same engine
writing into a live world with obstruction rules, edit outcomes, and
seeded RNG. Build it once, species-parameterised, and have terrain
call it too — do not write a birch-only grower in `zc-behavior`, and
do not clone the oak placer per species (the descriptor fork already
flagged by spruce_planks/pale_oak_wood analyses).

### B2. Cross-model geometry absent

Mesher emits boxes/cubes only. Plants are a whole block class
(saplings, flowers, grass, crops); `BlockShape::Cross` + plant
lighting is shared infrastructure, and targeting extents must be
data, not the fallback box.

### B3. Support semantics are per-family, not one predicate

Wire wants solid-full-cube-below; saplings want a soil tag; torches
want sturdy faces; falling blocks want full-top support. Four
predicates already implied by landed analyses — schema should name
the support *kind* per block rather than growing boolean flags or
id-match lists in sim/behavior.

### B4. Species hardcoding (logs/leaves anchor, loot, recipes)

Oak is wired by name into leaves anchoring, loot rolls, and the
sapling item. Birch forces the generic versions: `#logs` anchor
predicate, per-species leaf loot table data, sapling items as block
items. Cheaper now (one species in code) than at species five.

### Non-blockers checked

Random-tick dispatch + seeded RNG + sky darkening (exists, wired),
item-drop entities for pops (exists), push-reaction/blast/drop schema
fields (exists), Faithful texture both resolutions (exists upstream),
state-id space (2 states), atlas (1 tile, 62/64 — fits but growth is
owed before family waves), save key encoding precedent (leaves).

## 6. Open questions for owner

1. **Sequence:** land birch sapling only with birch log+leaves+growth
   (recommended — a sapling that cannot grow is a decoration), or
   row+cross-model first as plant-geometry proof?
2. **`--` scope:** does birch sapling earn `--` with block+growth but
   no birch-forest worldgen/super-birch generation (recommended yes,
   generation tracked under biomes), or must natural generation land
   first?
3. **Bee nest:** defer the 5% flower-adjacent bee nest until
   flowers/bees exist (recommended), stated in the wave report?
4. **Bone meal scope:** implement bone meal item+use with this wave
   (growth testing without it is random-tick-slow), or defer to a
   farming wave and test growth via forced ticks only?

## 7. Size estimate

Sapling-specific: rows/item/tile XS, growth branch S. Shared
prerequisites: cross meshing S–M, support placement/pop S, birch
log+leaves M (rides species-generalised log/leaves machinery),
runtime tree feature engine M (the expensive, reusable piece),
bone meal S. Allocation needs (no ids claimed): **2 state ids,
1 tile id, 1 item id** for the sapling itself; birch log family and
birch leaves allocations belong to their own analyses. Full parity
minus bee nest/worldgen ≈ the feature engine plus a day; the same
engine then serves oak/spruce/jungle/acacia/dark-oak/cherry/pale-oak
saplings as descriptor rows.
