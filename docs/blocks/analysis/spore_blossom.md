# Spore blossom — deep analysis

Block: `minecraft:spore_blossom`. ZaCraftntion: **absent entirely** —
no state, item, tile, recipe, placement rule, behaviour arm, particle
emitter, or generation feature names it (`grep -rin spore_blossom
crates/` is empty; `docs/blocks/BLOCK-LIST.md` lists it unmarked).
Allocation needed, counts only, no ids claimed: **1 state / 1 item /
2 tiles**. Faithful tiles verified present in both local clones:
`spore_blossom.png` and `spore_blossom_base.png` in f32 and f64.
This is not a cube row: its identity is a ceiling-attached, oversized
flower model continuously raining two kinds of green particles, plus
bee-flower membership. Landing an inert hanging box would fake parity.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **One state, no properties**: dump 26.1 block 1109, state 27810;
  1.21.11 block 1107, state 27608. Identical rows in both versions.
  No facing, age, waterlogged, or powered property; orientation is
  fixed hanging downward.
- **Static row**: hardness **0**, blast resistance **0**, stack 64,
  emission 0, `filterLight` **0**, transparent in the structured
  dump, empty collision bounding box, drops itself. It breaks
  instantly by hand or with any item; shears are not required and
  only waste durability. Current Java no longer tags it
  `mineable/axe` or `sword_efficient` (removed in 1.21.5), and even
  before that the tags were unobservable because hardness is zero.
  Do not clone a flower row that makes shears or an axe meaningful.
- **Map / sound / instrument**: map colour **7 PLANT**, dedicated
  `spore_blossom` sound type (break/place volume 1.0 pitch 0.8;
  hit 0.25/0.5; fall 0.5/0.75; step 0.15/1.0), note-block
  instrument default **harp**. It is flammable with ignite odds
  **60** and burn odds **100**, but does **not** catch fire from
  lava. The lava-negative needs its own data bit in the fire model;
  `ignite_odds = 60, burn_odds = 100` alone would incorrectly make
  it lava-ignitable in engines that derive that from flammability.
- **Ceiling-only placement/support**: it can be placed only on the
  **underside of a block**, and leaves are explicitly excluded as
  support. The exact support predicate is broader than “full cube”
  in the Wiki wording (“any block except leaves”), so the sturdy-
  face/support-face rule must be pinned from generator/decompiled
  data `[verify]` rather than guessed as opaque-full-cube-only.
  Removing or invalidating the support does not leave it floating:
  neighbour update breaks/pops it and pays the item. Placement on a
  floor, wall, underside of leaves, or unsupported air must refuse
  without consuming the item in Survival.
- **Model geometry**: a large flat hanging flower, not a centred
  inset cube and not a ground-flower cross. The Java model has
  **5 elements / 10 faces over the 2 tiles**, four of them rotated,
  with model bounds about **32 × 0.2 × 32 model units** — i.e. the
  visible petals overhang roughly one block beyond the host cell
  horizontally while occupying only a thin layer near the ceiling.
  Exact element coordinates/UV crops/rotations are Mojang-model data
  `[verify]`; do not stretch either Faithful tile over a box. The
  base tile is the small central attachment at the ceiling and the
  main tile carries the petal planes. Collision is empty (entities
  pass through); outline/raycast shape is a dedicated thin shape
  `[verify exact extents]`, not the visual 2×2 overhang and not a
  full cell. It must not occlude neighbouring faces or block light.
- **Particles — the identity**: two continuous green particle
  streams, purely visual (no damage, status, redstone, or sculk
  vibration):
  1. **Falling spores** spawn at the blossom and fall straight
     down, disappearing after falling **up to 70 blocks**.
  2. **Ambient spores** spawn in a **21 × 12 × 21** volume extending
     downward from the blossom, drift/float while slowly falling,
     and spread farther from the centre as they descend.
  Exact spawn probabilities/rates, initial velocities, lifetimes,
  sizes, colour/alpha curves, collision with floors, client random-
  display-tick sampling, and distance culling are implementation
  constants `[verify decompiled]` — the Wiki pins the envelopes,
  not the rates. A constant-rate emitter in the simulation tick
  would be the wrong architecture: Minecraft particle emission is
  client/display-side and must not affect replay/world hashes.
- **Bee flower**: bees pollinate spore blossoms as flowers; after
  pollination the bee returns home and raises hive/nest honey level
  by 1. The item can breed, grow, and lead bees like other flowers.
  Oak, birch, and cherry saplings grown **within 2 blocks** of a
  spore blossom have a **5%** chance to grow with a bee nest
  containing **2–3 bees**. The exact distance metric/positions
  scanned and whether the blossom must remain present at growth
  completion are `[verify]`; do not approximate with a radius-2
  sphere without pinning it.
- **Composting**: **65%** chance to raise a composter level by 1
  (after the guaranteed first layer). No recipe, no smelting, no
  fuel use pinned; it is **not renewable**.
- **Generation/source**: naturally only on **lush-cave ceilings**.
  Trial-chamber decoration can also contain placed blossoms, but
  there is no crafting/farming loop. Survival obtainability therefore
  waits on lush caves (or trial chambers); a creative-only row must
  be labelled as such.
- **Other interactions to pin, not guess**: piston push reaction
  (expected plant-like destroy, `[verify]`), water/lava flow
  wash-away and drop behaviour, explosion drop decay at blast 0,
  support replacement by fluids/pistons, ravager destruction
  (Bedrock history mentions it; Java `[verify]`), and whether bees
  treat the placed block and held item through the same flower tag.
  Negatives pinned: no light emission despite the glow-like
  ambience, no growth/spread, no bone-meal effect, no shears-only
  harvest, no leaves support, no lava ignition.

## 2. Current ZaCraftntion behaviour

- Nothing: no `zc:spore_blossom` state/item/tile/recipe/behaviour.
  The only mentions are other analyses (`composter.md` lists its
  65% tier; `cherry_leaves.md` lists it among bee flowers).
- **Placement cannot express it yet**: `try_place` in
  `crates/zc-sim/src/interaction.rs` knows the clicked face
  (`hit.face`, already used for log axis) and has special-case
  support refusals for saplings, ground plants, and wheat, but there
  is no ceiling-attachment rule, no leaves-exclusion predicate, and
  no general sturdy-face/support-face query. A naive row would be
  placeable on floors and walls like every other block.
- **Support pop host exists but points the wrong way**:
  `zc-behavior` schedules ground plants/saplings/leaves with delay
  1 and `step_ground_plant` pops them when the block **below** is
  invalid, with a drops channel. Spore blossom needs the mirrored
  check on the block **above**, plus the leaves exclusion; reusing
  `is_ground_plant` (ids 621–642) would also drag in soil logic and
  the wrong loot simplifications. Delay-1 cleanup vs Minecraft's
  neighbour-update timing must be stated: a one-tick floating
  blossom after support removal is observable.
- **Geometry cannot express it**: `BlockShape` offers only
  Empty/FullCube/SlabBottom/SlabTop/NonFull/Cross
  (`crates/zc-registry/src/lib.rs`), and `NonFull` meshing/physics
  extents are single boxes duplicated across
  `crates/zc-meshing/src/mesher.rs` and
  `crates/zc-physics/src/shapes.rs` (already drifting; farmland and
  carpet needed lockstep fixes). There is no multi-element model,
  no rotated planes, no cropped UVs, and no geometry overhanging
  the host cell — section meshing assumes a block's quads live in
  its own cell, so petal overhang also raises dirty-border/culling
  questions at section edges. `Cross` would render an upright
  ground flower; the fallback centred box would repeat exactly the
  lever/candle approximation the owner flagged.
- **No particle engine at all**: nothing in the tree spawns,
  simulates, or renders particles, client-side or otherwise. The
  two spore streams, composter sparkles, crying-obsidian drips,
  end-rod tip particles, and torch flames all wait on the same
  missing system. There is also no client-only ambient-tick hook
  separate from deterministic simulation/replay.
- **No bees or flower identity**: `EntityKind` is pig/zombie/
  villager only (`crates/zc-entities/src/types.rs`); there is no
  bee, hive/nest, pollination, breeding/leading, or honey level.
  Flower identity is scattered: `LeavesSpecies.is_flower` covers
  cherry/flowering-azalea leaves in `builtin.rs`, but `BlockProps`
  and `ItemDef` have no general `is_flower`/bee-food field, so
  landed flowers themselves are not bee-visible today.
- **No compost consumer/data**: composter is absent and `ItemDef`
  has no compost-chance field (see `composter.md`); the 65% tier
  has nowhere to live. Likewise `BlockProps` has no instrument
  field (harp unrecordable), no lava-ignition bit, and `SoundGroup`
  has no spore-blossom variant.
- **No source**: terrain has no lush-cave biome, cave vegetation,
  azalea trees, clay pools, or trial chambers, so even a perfect
  row is creative-only today. Moss block analysis records the same
  lush-cave absence from the floor side.
- What does exist and should be reused: hardness-0 one-tick mining,
  self-drop via `props.drop`, `PushReaction::Destroy` plant rows,
  ignite/burn fields, caller-seeded RNG, scheduled neighbour
  wakeups, cutout rendering, and both Faithful tiles in both packs.

## 3. Gap table

| # | Gap | Minecraft | ZaCraftntion | Size |
|---|-----|-----------|--------------|------|
| 1 | Block absent | 1 state, 0/0, self-drop, stack 64 | nothing | XS |
| 2 | Ceiling placement | underside only, leaves excluded, refuse without consume | clicked face known, no attachment/support-face rule | S |
| 3 | Support-loss pop | neighbour update breaks + drops, never floats | delay-1 ground-plant pop checks below, not above | S |
| 4 | Model | 5 elements, rotated petal planes, ~2×2 overhang, 2 tiles cropped | single-box/Cross only, duplicated extents, cell-local meshing | M (shared multi-box) |
| 5 | Collision/outline/light | no collision, thin outline `[verify]`, `filterLight 0`, no face occlusion | NonFull box would collide/occlude unless special-cased | S |
| 6 | Particles | falling stream ≤70 blocks + ambient 21×12×21 drift, client-side | no particle engine or ambient client tick | M–L (shared) |
| 7 | Bee flower | pollination → honey +1; breed/grow/lead; sapling nest 5% within 2 | no bees/hives, no flower field | L (shared) |
| 8 | Compost 65% | composter tier | no composter, no item compost field | S data (shared) |
| 9 | Fire row | ignite 60 / burn 100, no lava ignition | fields exist, lava bit missing, no fire engine | XS data (shared) |
| 10 | Sound/map/instrument | dedicated sound, map 7, harp | map recordable; no sound variant/instrument field | XS (shared) |
| 11 | Generation | lush-cave ceilings, non-renewable | no lush caves/trial chambers | L (shared) |
| 12 | Piston/fluid/explosion edges | `[verify]` push/wash/drop rules | plant Destroy rows exist, unpinned for this block | XS pins |

## 4. Dependency-ordered plan

1. **XS row**: 1 state, 1 item, 2 Faithful tiles; hardness/blast
   0/0, no tool gate, opacity 0, emission 0, cutout, no collision,
   map 7, ignite 60 / burn 100, self-drop, spawn-surface false,
   sight-opaque false. Pin push reaction, sound group (new variant
   or labelled interim), and outline extents from model/generator
   data with `[verify]` resolved, not cloned from a ground flower.
   Guard test: hardness 0 must not trip the opaque-cube props guard
   and must mine in 1 tick by hand paying itself.
2. **Ceiling attachment**: placement refusal unless the clicked
   face is the underside of a valid support and the support is not
   leaves; define the support predicate once (sturdy downward face
   `[verify]` exact membership: slabs, stairs, glass, pistons,
   other blossoms, fluids) and share it with hanging lantern/sign
   work. Acceptance: floor/wall/leaves/air placements refuse and
   consume nothing; underside of stone/moss/dirt succeeds.
3. **Support-loss pop**: behaviour arm checking the cell above on
   neighbour wakeup; invalid support → air + self-drop through the
   existing drops channel. State the delay honestly: immediate
   neighbour-update seam if it lands first, otherwise delay-1 as a
   labelled deviation. Tests: support mined, support replaced by
   leaves/fluid, piston moves support, blossom at world ceiling.
4. **Multi-element model** (shared geometry wave): petal planes +
   base element with cropped UVs and rotation from one model
   definition consumed by meshing; outline/raycast shape separate
   from collision (none); overhang quads must dirty/remesh
   correctly across section borders and not be face-culled by
   neighbours. Owner visual verdict on Vega required — this is
   exactly the custom-model class he flagged; no stretched-box
   interim claiming parity.
5. **Particle engine** (shared, client-side): ambient display-tick
   emitter registry keyed by block, deterministic sim untouched;
   falling-spore and ambient-spore particle types with envelopes
   above and `[verify]` constants pinned from decompiled data;
   distance/quality culling and a hard particle budget for the
   weak machine. Acceptance: density/lifetime measured against
   Minecraft captures, zero effect on world hash/replay.
6. **Flower identity data**: general `is_flower`/bee-food marking
   for block + item (spore blossom included), compost chance 65
   on the item when the composter field lands, harp instrument
   when the instrument field lands, lava-ignition negative when
   the fire bit lands. Negative pins: shears not required, leaves
   never support, no emission, no bone-meal growth.
7. **Consumers**: bees/hive pollination + breed/lead, sapling
   bee-nest 5% rule for oak/birch/cherry within the pinned
   distance, lush-cave ceiling generation (with moss/azalea/cave
   vines/dripleaf/glow berries), trial-chamber decoration last.

## 5. Owner questions

- Land the row + ceiling placement/support pop before the
  multi-element model and particles (correct rules, interim
  labelled shape, no spore rain), or hold the whole block until
  geometry + particles can land together? Recommendation: land
  rules early only if the report labels shape/particles as missing
  identity, not parity.
- Particle budget on the Vega machine: Minecraft-density spore
  rain in a lush cave is many simultaneous long-lived particles;
  quality scaling/cap is an owner-visible setting decision.
- `--` criteria: recommended only after ceiling rules + model +
  both particle streams + a survival source; bee pollination,
  compost, and sapling-nest effects as recorded shared deferrals,
  not blockers — or held until bees land, owner's call.
