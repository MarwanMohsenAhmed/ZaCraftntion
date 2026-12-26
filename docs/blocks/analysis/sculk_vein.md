# sculk_vein — deep analysis and exact-parity plan

Status: studied; block absent entirely from ZaCraftntion.
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json` /
`items.json` (local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Sculk Vein" and sculk-growth material (accessed 2026-12-26), Faithful
sparse clones `~/workspace/faithful-ref/f32|f64`, and the current
ZaCraftntion code cited inline.

## 0. Verdict in one paragraph

`sculk_vein` is absent: no states, item, tile, placement rule, or
behaviour (`sculk_vein` occurs in no crate; only the unmarked
BLOCK-LIST row and references from sibling analyses exist). It is the
sculk member of the **multiface attachment** family shared with
`glow_lichen` and `resin_clump`: **128 states** = six face booleans
(`down/east/north/south/up/west`) × `waterlogged`, dump-verified
identical in 26.1 (block 1004, states 25171–25298) and 1.21.11
(block 1002, states 24969–25096). Static row: hardness/blast
0.2/0.2, hoe-fastest with no harvest gate, emission 0,
`filterLight = 1` (not glow lichen's 0 — a clone trap), empty
collision, map colour 29 `COLOR_BLACK`, harp instrument, dedicated
`sculk_vein` sound type, not flammable, stack 64. One Faithful tile
exists in both clones but is an **animated strip** (`sculk_vein.png`,
32×128 in f32 / 64×256 in f64, `frametime: 20`, interpolate), not yet
copied into either bundled pack. Its identity is not decoration
alone: it is the surface/coating form of sculk growth — generated in
the deep dark, placed/merged face-by-face on sturdy supports, immune
to wash-away, and used by sculk catalyst charges as both growth edge
and conduit toward convertible substrate. None of the multiface
geometry, merge placement, support pruning, Silk Touch loot context,
catalyst charge system, deep-dark generation, or animated-texture
path exists here. A cube, cross plant, or stretched inset box would
fake parity. Allocation to land: **128 states, 1 tile, 1 block item**,
preferably in the shared multiface wave rather than as a sculk-only
special case.

Two source traps, resolved up front. First, Mojang's broad 1.19
wording says sculk/sculk veins/catalysts drop experience without Silk
Touch, but the block-specific Wiki/loot behaviour for **vein** is:
Silk Touch drops the vein itself; otherwise it drops **nothing and
no XP**. Do not clone plain `sculk`'s 1-XP payout or the
sensor/catalyst/shrieker 5-XP payout onto vein. Second, although it
shares glow lichen's state shape, vein is not luminous and has
`filterLight = 1`; copying the lichen row would make it glow and
change its light behaviour.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:sculk_vein`, block + item, stack 64 | data (item 431 in 26.1, 430 in 1.21.11) |
| Block states | 128 = 6 face booleans × `waterlogged` | data, both versions |
| Default state | all faces `false`, `waterlogged=false` | Wiki state table |
| Hardness / blast | 0.2 / 0.2 | data + Wiki |
| Emission | 0, not luminous | data + Wiki |
| Light filtering | `filterLight = 1`, transparent | data; exact per-face occlusion `[verify]` |
| Collision | empty / non-solid | data `boundingBox: empty` + Wiki model |
| Tool | any tool breaks it; hoe fastest; no harvest-tier gate | data `mineable/hoe` + Wiki |
| Drops | Silk Touch: itself; otherwise nothing, **no XP** | Wiki; data `drops: []` |
| Map colour | 29 `COLOR_BLACK` | Wiki |
| Sound | dedicated `sculk_vein` type | Wiki sound table |
| Flammable | no; does not catch fire from lava | Wiki |
| Waterloggable | yes | data + Wiki |
| Note-block instrument | harp (default) | Wiki |
| Renewable | yes, through catalyst growth + Silk Touch harvest | Wiki |
| Recipe | none | Wiki / absence in recipe data `[verify]` |
| Climbable | no (unlike vine; pinned negative) | family behaviour `[verify]` |
| Compost | no known composter use `[verify]` | absence; do not clone glow lichen's 50% |

Breaking times at hardness 0.2: hand/default 0.3 s, wooden hoe
0.15 s, stone/copper hoe 0.1 s, iron/diamond/netherite/golden hoe
0.05 s (Wiki table). "Hoe required" iconography must not be read as
a harvest gate: the hoe only changes speed, and Silk Touch is the
condition for an item drop. Fortune does not create extra veins
`[verify loot table]`; unlike glow lichen, the drop is not one item
per face — a multi-face cell mined with Silk Touch pays the block
item once `[verify exact count against loot table]`, so face-popcount
loot must not be shared blindly across the multiface family.

### 1.2 Face states, model, and support

Each boolean says vein coats that inner face of the cell:
`down=true` is a quad on the cell floor (growing on top of the block
below), `up=true` a quad on the ceiling, and similarly for the four
walls. Up to six faces merge into one block state. The model is one
flat cutout quad per true face, slightly offset from its support
surface; exact offset, outline boxes, and per-face UV orientation
are `[verify]` against Mojang model JSON / decompiled
`MultifaceBlock`, not to be guessed from the stretched-box blocks.

There is no collision and no full-cube occlusion. Targeting/outline
is the union of the present face planes `[verify exact boxes]`, so a
ray through the empty middle of a one-face cell must not hit an
invisible centred cube. This is the same geometry problem recorded
for glow lichen/resin clump/vine, but vein adds the animated tile:
the texture pulses through four frames at frametime 20 with
interpolation in Faithful. Until animated textures exist, crop frame
1 like prismarine/sculk/sea lantern and label the pulse deferred;
do not stretch the 1:4 strip over a quad.

Support is per face: each true face needs a sturdy neighbouring face
in that direction (with the multiface family's exact exceptions
`[verify]`, including soul sand/mud/max-height snow placement history
from 22w15a). Removing a support prunes only the faces that lost
support; the block survives while at least one face remains and is
removed when the last face goes. This pruning is neighbour-update
driven and immediate in Minecraft. A delay-1 scheduled pop would
leave floating quads for a tick and is observably wrong — the shared
immediate neighbour-update seam, not a vein-local timer.

The all-false states (dry and waterlogged) are part of Minecraft's
128. They are not a normal placement result; whether to allocate
both for exact state parity or 126 with a labelled deviation is the
same append-only allocation decision already recorded for glow
lichen. Recommendation: allocate all 128 if the multiface descriptor
is shared, because save/Anvil translation and debug/command state
parity then stay exact.

### 1.3 Placement, merging, fluids, and pistons

- Placement uses the clicked support face to choose the boolean.
  Placing into a cell that already contains sculk vein merges the
  new face into that cell, consuming one item per added face;
  attempting to add an already-present face must not consume or
  duplicate `[verify exact refusal/consumption]`.
- It can coat floors, walls, and ceilings, including multiple sides
  of the same support arrangement, like glow lichen.
- Waterlogged placement into water sets `waterlogged=true` and the
  water remains in the cell. Vein can spread underwater during
  catalyst growth; it does not pop merely for being submerged.
- **Flowing water and lava do not destroy it.** It blocks/redirects
  flow rather than washing away, which also makes it a fluid-control
  surface. Lava does not ignite it (non-flammable), unlike glow
  lichen's fire identity.
- Piston reaction, replaceability by ordinary placement, explosion
  drop behaviour, and support-loss drop behaviour are `[verify]`
  against decompiled `SculkVeinBlock`/`MultifaceBlock`. Do not infer
  `PushReaction::Destroy` or lootless popping from plants without
  checking; catalyst growth also has its own removal/conversion
  rules that must not be conflated with piston behaviour.
- Enderman pickup, mob spawning on/through it, redstone conduction,
  and sculk-sensor vibration interactions are consumer details
  `[verify]`; the important negatives are no emission, no redstone
  signal of its own, and no climbable medium.

### 1.4 Catalyst growth identity

Vein does not spread by itself and has no random-tick growth. Its
renewable source is the sculk catalyst:

1. A living entity whose death would yield XP dies within Euclidean
   distance 8 blocks of a catalyst in Java. The catalyst consumes
   that XP instead of letting orbs drop and creates sculk charge
   (1 charge per XP point; exact cursor/decay constants belong to
   the catalyst analysis and must be verified decompiled).
2. Charge travels through sculk-family blocks, including veins, in
   search of substrate it can convert. Convertible blocks in the
   `sculk_replaceable` set become plain `sculk`; surfaces that cannot
   become a full sculk block can instead gain vein faces. New sculk
   tries to grow veins around its exposed neighbouring faces, so
   patches normally have a sculk core with vein edges on walls,
   ceilings, and non-convertible neighbours.
3. Vein is therefore both output and infrastructure: existing vein
   gives charge a path across surfaces and can lead to conversion of
   covered substrate; when substrate converts or a vein face's
   support becomes sculk, redundant vein faces are removed/regrown
   according to the sculk behaviour rules `[verify exact
   `attemptUseCharge` / `onDischarged` / regrow semantics]`.
4. Charge decay, distance-from-catalyst effects, and the small
   chances to construct sensors/shriekers are catalyst/spreader
   mechanics, not properties of an isolated vein block. They still
   block `--` for vein if `--` means exact Minecraft behaviour,
   because without them vein has no survival production loop.

Exact charge costs for a vein face, spread order, same-position
spreader behaviour, substrate-access predicate, and replaceable tag
contents are `[verify decompiled]` before implementation. The
analysis intentionally does not invent constants from summary prose.

### 1.5 Generation and consumers

- Natural generation: deep dark biome, coating deepslate/stone and
  structure surfaces around sculk patches; ancient cities are the
  densest source. Exact feature placement/density belongs with
  deep-dark/ancient-city generation and Mojang worldgen data.
- No crafting recipe. Silk Touch is the collection route; catalyst
  farming is the renewable production route.
- Decorative/builder use is real but secondary: dark animated
  tendrils on any sturdy face, including ceilings and underwater,
  without light emission or collision.
- It is not a vibration sensor, does not summon wardens, does not
  emit redstone, and does not calm bees or feed a composter
  `[verify composter negative]`. Those absences distinguish it from
  sensor/shrieker/catalyst and from glow lichen.
- Note-block instrument is harp, but there is no `instrument` field
  in ZaCraftntion yet; record the value with the row/family data.

## 2. Current behaviour in ZaCraftntion

- Absent entirely: no `zc:sculk_vein` registry row, constants,
  item row, tile id, resource-pack entry, behaviour arm, terrain
  feature, or loot arm. The only landed sibling is plain `zc:sculk`
  state 821, tile 348, an opaque hoe cube with drop `None`; catalyst,
  sensor, calibrated sensor, and shrieker are absent as blocks
  (sensor/shrieker analyses exist, implementation does not).
- `BlockShape` (`crates/zc-registry/src/lib.rs`) has only
  Empty/FullCube/SlabBottom/SlabTop/NonFull/Cross. There is no
  multiface shape or face-mask descriptor. `NonFull` meshing
  (`crates/zc-meshing/src/mesher.rs::non_full_extents`) returns one
  AABB, defaulting to a centred 8/16 fallback cube; physics
  (`crates/zc-physics/src/shapes.rs`) duplicates that single-box
  table for collision/targeting. Either host would render/target
  vein as the rejected stretched inset-box class and could not
  represent 1–6 independent planes.
- Placement (`crates/zc-sim/src/interaction.rs::try_place`) always
  targets the adjacent cell, refuses occupied non-replaceable cells,
  and has special arms for lever/command/piston/log/leaves/saplings/
  plants/wheat. It has no merge-into-existing-cell path, no
  clicked-support-face state construction for multiface blocks, no
  sturdy-face predicate, and no sneak-bypass/use-on-block seam.
- Neighbour maintenance (`crates/zc-behavior/src/lib.rs::
  neighbor_changed`) only returns scheduled requests; there is no
  immediate edit-application seam for per-face pruning. A scheduled
  vein cleanup would be a labelled deviation, not parity.
- Loot (`crates/zc-items/src/lib.rs::resolve_loot`) receives block
  def + held item def + RNG, but no enchantment context. Its own
  comment defers Fortune/Silk Touch. Landing vein with schema
  `drop = Some(self)` would pay without Silk; landing with
  `drop = None` matches normal mining but makes Silk collection and
  the renewable loop impossible. There is also no XP channel, though
  vein correctly needs none.
- Fluids/waterlogging: only narrow precedents exist (leaves/roots
  waterlogged flags without full fluid semantics). There is no
  general waterlogged multiface placement, flow-blocking rule, or
  wash-away immunity table for this family.
- Terrain (`crates/zc-terrain`) has Ocean/Plains/Forest/Desert/
  RockyHills only: no deep dark, ancient city, catalyst, death-XP
  hook, charge cursor, or sculk spreader. Survival source is absent.
- Textures: Faithful f32/f64 clones contain the animated
  `sculk_vein.png` strip + `.mcmeta`; bundled packs contain only
  `sculk.png` from the family. No animated-texture shader path is
  recorded as landed, so frame-1 cropping is the interim route.
- Sound/instrument: `SoundGroup` has no `SculkVein` (or sculk-family)
  variant and `BlockProps` has no instrument field.

## 3. Gap table

| # | Area | Minecraft | ZaCraftntion | Severity / owner |
|---|---|---|---|---|
| 1 | Registry row | 128 states, 0.2/0.2, hoe, map 29, filterLight 1, emission 0 | absent | M; registry |
| 2 | Geometry | 1–6 cutout face planes, empty collision, plane-union targeting | single-box NonFull/Cross only | H; meshing+physics |
| 3 | Texture | animated Faithful strip, frametime 20 interpolate | tile absent; no animation path | M; render/packs |
| 4 | Placement | clicked-face construction + merge into existing cell | adjacent-cell only, occupied refused | H; sim |
| 5 | Support | sturdy-face predicate, immediate per-face pruning | no predicate; schedule-only neighbour updates | H; behavior/sim |
| 6 | Loot | Silk Touch self-drop once; otherwise nothing/no XP | no enchantment context in loot | H; items |
| 7 | Fluids | waterlogged, underwater spread, flow/lava wash immunity | no multiface fluid semantics | M; behavior/fluids |
| 8 | Catalyst loop | charge conduit + growth edge + substrate conversion | no catalyst/charge/death-XP system | H; behavior/entities |
| 9 | Generation | deep dark + ancient cities | no biome/structure | H; terrain/structures |
| 10 | Sound/instrument | dedicated sound, harp | no variant/field | L; registry/audio |
| 11 | Consumers/negatives | no light/redstone/climb/compost identity | easy to clone wrongly from lichen/sculk | M; data pins |

## 4. Dependency-ordered plan

1. **Multiface family descriptor first** (with glow lichen + resin
   clump): face-mask ↔ state-id mapping, waterlogged bit, per-block
   static row (vein: 0.2/0.2, Hoe, map 29, opacity/filter 1,
   emission 0, non-flammable, drop policy Silk-self-once), item row,
   and pin tests for the negatives (no glow, no XP, no per-face
   loot, no climb). Decide 128 vs 126 and waterlogged allocation
   once for the family; recommendation 128.
2. **Face-plane geometry shared by meshing and raycast**: one quad
   per true face with verified offset/UVs, cutout layer, no
   collision, plane-union targeting/outline, correct culling against
   supports and neighbouring multiface cells. Remove the duplicated
   extents-table pattern for this family instead of adding a third
   copy. Crop Faithful frame 1 into both packs initially; add the
   tile to the pack manifest; animated pulse when shader time lands.
3. **Placement + support**: sturdy-face predicate, clicked-face
   construction, merge-into-existing-cell with one-item-per-added-
   face consumption, duplicate-face refusal, waterlogged placement,
   and immediate per-face pruning on support loss through the shared
   neighbour-update seam. Acceptance: build a six-face cell one face
   at a time, remove supports one at a time, and observe only the
   corresponding faces disappear in the same edit.
4. **Loot/enchantment context**: Silk Touch pays one vein item for
   the whole cell; non-Silk pays nothing and no XP; explosion,
   piston, fluid, and support-loss outcomes follow verified
   decompiled rules. Hoe speed without a harvest gate must be pinned
   so a family sweep does not add `requires_correct_tool`.
5. **Fluid rules**: flow blocking/wash immunity for water and lava,
   waterlogged state maintenance, underwater catalyst spread, and
   non-flammability under lava/fire exposure.
6. **Catalyst/spreader system**: death-XP capture within 8 blocks,
   charge cursors/decay, `sculk_replaceable` set, substrate
   conversion, vein regrow/removal, same-position spreader, sensor/
   shrieker construction chances — constants verified decompiled,
   deterministic RNG through the behaviour outcome channel. This is
   the renewable loop and the reason vein is more than decoration.
7. **Generation**: deep-dark biome surface coating and ancient-city
   placement from Mojang feature data; until then label vein
   creative/catalyst-only rather than scattering it in caves.
8. **Polish/consumers**: `SoundGroup::SculkVein`, harp instrument
   when the field lands, animated texture pulse, and any verified
   enderman/spawn/redstone negatives as data rows with consumers.

## 5. Owner questions

- Land sculk vein in the shared multiface wave with glow lichen +
  resin clump (recommended), or wait and land it with the catalyst
  wave so its production loop arrives at the same time?
- Allocate all 128 states including empty-face dry/wet states
  (recommended for exact parity), or 126 with a labelled deviation?
- Waterlogged states now, or dry-only 64 pending the project-wide
  waterlogging convention? Append-only ids make this permanent.
- `--` criteria: recommended held until face geometry + merge
  placement + immediate support pruning + Silk loot + fluid immunity
  + catalyst growth land; a decorative multiface row alone is not
  exact sculk vein. Deep-dark generation may be a named deferral if
  the owner accepts catalyst-farmed parity first.

## 6. Uncertainties flagged, not invented

Exact quad offset/outline boxes and UV rotation, sturdy-face
exceptions, duplicate-face consumption, piston/explosion/support-
loss/fluid outcomes, Silk drop count confirmation, composter and
enderman negatives, catalyst charge costs/spread order/decay/
substrate-access rules, `sculk_replaceable` contents, and generation
density are marked `[verify]` above against decompiled Mojang code,
model JSON, loot tables, tags, and worldgen data. Static identity,
state count, hardness/blast, tool, map colour, emission,
`filterLight`, waterlogging, stack size, and the animated Faithful
strip are dump/Wiki/clone-verified in both 26.1 and 1.21.11 where
applicable. The no-XP rule is block-specific and must not be
overridden by generic sculk-family prose.
