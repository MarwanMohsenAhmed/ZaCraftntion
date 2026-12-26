# resin_clump — deep analysis and exact-parity plan

Status: studied; block absent entirely from ZaCraftntion.
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11
`blocks.json` / `items.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Resin
Clump" / "Creaking Heart" / "Block of Resin" (accessed
2026-12-26), Faithful sparse clones
`~/workspace/faithful-ref/f32|f64`, sibling analyses
`resin_block.md`, `creaking_heart.md`, `glow_lichen.md`,
`sculk_vein.md`, and the current ZaCraftntion code cited
inline.

## 0. Verdict in one paragraph

`resin_clump` is absent: no states, no item, no tile, no
loot, no recipes (`resin_clump` occurs in no crate; only the
unmarked BLOCK-LIST row and references from sibling analyses
exist). It is the resin member of the **multiface
attachment** family shared with `glow_lichen` and
`sculk_vein`: **128 states** = six face booleans
(`down/east/north/south/up/west`) × `waterlogged`,
dump-verified identical in 26.1 (block 368, item 413, states
8518–8645) and 1.21.11 (block 367, item 412, states
8317–8444). Static row: hardness/blast **0/0** (instant
break, any tool or bare hand, 0.05 s), emission 0,
`filterLight = 1` (sculk vein's value, not glow lichen's 0 —
a clone trap), empty collision, transparent, map colour
**37 TERRACOTTA_ORANGE**, harp instrument (default — the
sibling resin *block* is bass drum in Java; do not clone
it), dedicated `resin` sound type, stack 64, waterloggable.
One Faithful tile (`resin_clump.png`, verified single-frame
32×32 in f32 and 64×64 in f64, alpha cutout, no `.mcmeta`,
not animated) exists in both clones but is copied into
neither bundled pack. Its identity is three systems, none of
which exist here: (1) face-plane geometry + merge-on-place +
per-face support pruning (the shared multiface wave);
(2) per-face loot — mining a multi-face cell removes all
faces at once and pays one clump item **per face present**;
and (3) it is the **raw resource of the whole resin chain**:
grown by a creaking heart on pale oak faces when its
creaking is attacked at night, dropped 1–3 by a mined heart,
found in woodland mansion chests, compressed 9 → 1 resin
block (reversible), and smelted 1 → 1 resin brick item
(0.1 XP) feeding the bricks family and orange armour trim.
The downstream blocks already landed (resin block/bricks/
chiseled, inert creaking heart) are all dead ends until this
item exists. A cube, cross plant, or stretched inset box
would fake parity. Allocation to land: **128 states, 1 tile,
1 block item** (plus the `resin_brick` item for the smelting
chain), preferably in the shared multiface wave rather than
as a resin-only special case. No ids claimed here; the
parent serialises allocation.

One source trap, resolved up front: the dump's `drops: [0]`
for this block is not a real drop (item 0 is not the clump);
the Wiki loot behaviour is one clump item per face present,
any tool, no Silk Touch requirement. Do not clone glow
lichen's shears-only gate or sculk vein's Silk-only gate onto
it — resin clump is the multiface member that always pays,
and pays per face. Conversely, do not clone its always-pay
loot back onto the siblings.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:resin_clump`, block + item, stack 64 | data (block 368 / item 413 in 26.1; 367 / 412 in 1.21.11) |
| Block states | 128 = 6 face booleans × `waterlogged` | data, both versions |
| Default state | all faces `false`, `waterlogged=false` | Wiki state table |
| Hardness / blast | **0 / 0** — instant break, any tool or hand, 0.05 s | data + Wiki |
| Tool | any tool; no `harvestTools`, material `default` (no mineable tag) | data + Wiki |
| Drops | itself, **one item per face present** (1–6); mining removes all faces in the cell at once | Wiki + loot behaviour [verify exact loot table] |
| Emission | 0, not luminous | data + Wiki |
| Light filtering | `filterLight = 1`, transparent, non-solid, no collision | data (`boundingBox: empty`) + Wiki |
| Map colour | **37 TERRACOTTA_ORANGE** (same as resin block/bricks) | Wiki |
| Sound | dedicated `resin` sound type (break/place pitch 0.8, step 0.15/1.0); block tag `combination_step_sound_blocks` | Wiki |
| Flammable | no — but **catches fire from lava in Java Edition only** (BE: no) | Wiki |
| Waterloggable | yes (since 24w46a; also placeable on any full face since then) | Wiki history |
| Note-block instrument | **harp (default)** — not the resin block's JE bass drum | Wiki |
| Piston | destroy reaction `[verify]` (multiface-family default) | inferred, flag |
| Renewable | yes, via creaking-heart exudation | Wiki |
| Added | Java 1.21.4 (24w44a), with the whole resin family | Wiki |

Contrast traps inside the family: `resin_block` is also
0/0 instant-break but is an opaque cube, `filterLight` 15,
JE bass drum, and does **not** catch fire from lava;
`resin_bricks`/chiseled are 1.5/6.0 pickaxe-gated. The clump
shares only map colour 37 and the `resin` sound family with
them. Any family-uniform props arm is wrong for at least two
of the three. Against the multiface siblings: glow lichen
0.2/0.2, emission 7, `filterLight` 0, shears-only per-face
loot, compostable; sculk vein 0.2/0.2, emission 0,
`filterLight` 1, Silk-only single-item loot. Resin clump is
0/0, emission 0, `filterLight` 1, always-pay per-face loot,
no compost use `[verify]`, no bone-meal spread (explicit
negative — that is glow lichen's loop, not resin's).

### 1.2 Face states, model, and support

Each boolean says resin coats that inner face of the cell —
`down=true` is a quad on the cell floor (growing on top of
the block below), `up=true` a quad on the ceiling, and so on
for the four walls. Up to six faces merge into one block
state, e.g. coating three sides of a corner. The model is
one flat cutout quad per true face, slightly offset from the
support surface; exact offset, outline boxes, and per-face
UV orientation/mirroring are `[verify]` against the Mojang
model JSON / decompiled `MultifaceBlock` (the back side was
fixed to mirror correctly in 24w45a — per-face orientation
is observable, do not guess). No collision, no full-cube
occlusion; targeting/outline is the union of the present
face planes `[verify exact boxes]`, so a ray through the
empty middle of a one-face cell must not hit an invisible
centred cube.

Support is per face: each true face needs a sturdy
neighbouring face in that direction (placeable on any full
face of a neighbouring block since 24w46a; exact sturdy-face
exceptions `[verify]`, shared with glow lichen/sculk vein).
Removing a support prunes only the faces that lost support;
the block survives while at least one face remains and is
removed when the last face goes. This pruning is
neighbour-update driven and immediate in Minecraft; a
delay-1 scheduled pop leaves floating quads for a tick —
the shared immediate neighbour-update seam, not a resin-local
timer. Support-loss drop behaviour (lootless pop vs per-face
payout) is `[verify]`; piston-push behaviour of the support
log is a real farm mechanism (pistons push pale oak logs so
clumps fall off into water streams/hoppers), so pruning must
fire on piston moves too, not only on manual breaks.

The all-false states (dry and waterlogged) are part of
Minecraft's 128 and are not a normal placement result;
whether to allocate both for exact parity or 126 with a
labelled deviation is the same append-only decision recorded
for glow lichen/sculk vein. Recommendation: allocate all
128 if the multiface descriptor is shared, so save/Anvil
translation and command state parity stay exact.

### 1.3 Placement, merging, and fluids

- Placement uses the clicked support face to choose the
  boolean. Placing into a cell that already contains resin
  clump merges the new face into that cell, consuming one
  item per added face; attempting to add an already-present
  face must not consume or duplicate `[verify exact
  refusal/consumption]`.
- Floors, walls, and ceilings all work, including multiple
  sides of one support arrangement. Player placement is not
  restricted to pale oak — any sturdy face accepts it
  (decorative use on stone, under bee nests, etc.); only
  heart-driven growth is pale-oak-restricted (§1.4). Do not
  wire the pale-family predicate into player placement.
- Waterlogged placement into water sets `waterlogged=true`
  and the water remains in the cell; it does not pop off
  underwater. A heart can also add a missing face to a
  neighbouring clump in a source-water cell, producing the
  waterlogged state `[verify]`.
- Flowing water/lava wash-away behaviour `[verify]` against
  the multiface family rule (glow lichen/sculk vein block
  flow rather than washing away); resin additionally catches
  fire from lava in Java, so lava interaction is burn, not
  wash `[verify ordering]`.
- Replaceability by ordinary block placement `[verify]` —
  do not assume the cross-plant replaceable default.
- Mining removes **all** faces in the cell at once (no
  per-face mining) and pays per face (§1.1). Explosion drop
  behaviour: blast 0 means any explosion destroys it;
  per-face payout with explosion decay `[verify loot table]`.
  Fortune does not multiply the clump block's own drop
  `[verify]` — Fortune's resin effect is on the heart's
  1–3 payout, a different loot table; do not conflate.

### 1.4 Obtaining: the creaking loop and other sources

- **Exudation (renewable source):** when a linked creaking
  is attacked at night (day-time **12600–23400** ticks,
  `gameplay/creaking_active` environment attribute, Overworld
  only by default) by a player, a tamed wolf, or a
  player-caused explosion, its creaking heart attempts to
  place **2 or 3 resin clumps** on faces of pale-oak-family
  blocks (pale oak log, stripped pale oak log, pale oak
  wood, stripped pale oak wood — all four forms) that are
  **connected to the heart** and within **2 blocks taxicab
  distance**, starting from the closest blocks; **5-second
  (100-tick) cooldown** between payouts. Attacking a named
  creaking during the day produces nothing (explicit
  negative). Placement walk details — face preference order,
  merging into an existing clump cell vs choosing a new
  cell, behaviour when no valid face exists, whether the
  cooldown is consumed on a failed attempt — are
  `[verify decompiled]` before the creaking wave; figures
  here are Wiki-level. Full heart lifecycle is in
  `creaking_heart.md`; this block is its payout.
- **Heart mining:** 1–3 clumps when a creaking heart is
  mined without Silk Touch or destroyed by explosion;
  Fortune raises the maximum by 1 per level, up to 6 at
  Fortune III. With Silk Touch the heart itself drops
  instead (no clumps).
- **Woodland mansion chests:** 2–4 clumps, 53.8% chance per
  chest in Java (17.2% Bedrock — do not import the BE
  number). No natural generation of placed clumps in pale
  gardens `[verify]` — garden trees generate hearts, not
  clumps; clumps appear only through exudation.
- No crafting recipe produces clumps except the reverse
  storage recipe (§1.5). Wandering-trader sale is reported
  by secondary sources `[verify Wiki trade table]` — do not
  record as fact until checked.

### 1.5 Uses: storage, smelting, and the brick chain

- **Compression:** 9 clumps filling a 3×3 grid → 1 block of
  resin (table recipe). **Reversible:** 1 resin block → 9
  clumps (inventory-legal). True storage block, both
  directions must land together (see `resin_block.md`).
- **Smelting:** 1 clump + any fuel → 1 `resin_brick` item,
  **0.1 XP** (reduced from 0.3 in BE preview; JE value 0.1).
  The brick item is the orange armour-trim material (clumps
  themselves were the trim material only in 24w44a–24w45a
  snapshots and can no longer be inserted in a smithing
  table — explicit negative, do not clone the snapshot
  behaviour).
- **Brick family:** 4 resin bricks in 2×2 → 1 resin bricks
  block; stonecutter cuts bricks block → stairs/slab/wall/
  chiseled. Bricks + chiseled already landed here; stairs
  (80 states) / slab (6) / wall (324) wait on multi-box
  geometry.
- **Creaking-heart recipe** consumes the resin *block*, not
  clumps directly: pale oak log / resin block / pale oak
  log → 1 heart (plain log only in the recipe; all four
  pale forms count for activation and exudation targets —
  three different predicates, do not merge them).
- Decorative placement (§1.3). Not fuel, not a beacon base,
  no compost use `[verify]`, no note-block special case
  beyond harp.

## 2. Current ZaCraftntion behaviour

- Nothing for the clump itself: no `zc:resin_clump` state,
  item, tile, loot arm, recipe, or behaviour (grep over
  `crates/` returns no `resin_clump`). BLOCK-LIST row is
  unmarked. The Faithful tile exists in both clones
  (single-frame cutout, alpha 0–255, no `.mcmeta`) but is in
  neither bundled pack and no tile id is allocated.
- Downstream rows landed and are dead ends without it:
  `resin_block` state 861 (`opaque_cube("zc:resin_block",
  0.0, ToolTag::None)`, props blast 0.0 / map 37 — the
  clone error recorded in `resin_block.md` has since been
  fixed), `resin_bricks` 862 and `chiseled_resin_bricks`
  (1.5 pickaxe, blast 6.0, map 37, any-pickaxe gate),
  `creaking_heart` 864 inert (1 of 18 states, self-drop
  always — wrong loot, see `creaking_heart.md`). Block items
  exist for all four; **no `zc:resin_clump` or
  `zc:resin_brick` item, and no resin recipes at all** (no
  9↔1 compression, no heart recipe, no bricks 2×2), so in
  Survival the entire family is unobtainable and
  uncraftable; Creative/`/give` only.
- Geometry: `BlockShape` (`crates/zc-registry/src/lib.rs:132`)
  has only Empty/FullCube/SlabBottom/SlabTop/NonFull/Cross.
  NonFull is one box with duplicated meshing/physics extents
  tables; Cross is diagonal quads. Neither renders up to six
  axis-aligned face planes, and raycast targeting has no
  per-face-plane outline. This is the multi-box model hole
  in its flat-quad form, shared with glow lichen, sculk
  vein, and vine.
- Placement: `try_place` (`crates/zc-sim/src/interaction.rs:70`)
  places into `hit.block_pos + hit.face`, refuses
  non-replaceable targets, and has no merge-into-existing-cell
  path, no clicked-face-derived attachment state (logs use
  `hit.face` for axis — the precedent exists), and no
  sturdy-face predicate anywhere in the tree. There is no
  use-on-block seam.
- Loot: `resolve_loot(def, held, rng)`
  (`crates/zc-items/src/lib.rs:954`) receives only the
  `BlockDef` + held item; a per-face count needs the face
  mask — either encoded in per-state keys (128 keys, parse
  popcount) or the loot signature grows a state parameter.
  The latter is cleaner; glow lichen (shears popcount) and
  candle/sea-pickle counts need it too. Note the family
  loot split: resin always-pay popcount, lichen shears-only
  popcount, vein Silk-only ×1 — one descriptor, three loot
  policies, never one shared arm.
- `neighbor_changed` in `zc-behavior` is schedule-only;
  per-face support pruning needs the immediate seam. Fluid
  code has no wash-away-immunity concept for attachments and
  no waterlogging convention yet (leaves/roots carry
  waterlogged variants as separate states — precedent, but
  no shared fluid-in-cell semantics). Fire engine absent, so
  the JE catches-fire-from-lava bit has no consumer and
  `BlockProps` has no `catches_from_lava` field; flammability
  fields exist but this block is non-flammable with lava
  ignition — a combination the current schema cannot state.
- No creaking entity, heart state machine, night-window time
  input, pale garden biome, woodland mansion, furnace/
  smelting, XP, Silk Touch/Fortune context, armour trim,
  dedicated `Resin` sound group, or `instrument` field. The
  exudation source, heart payout, mansion loot, and smelting
  chain all wait on those systems; the item + recipes do
  not.

## 3. Gap table

| # | Gap | Severity | Blocked on |
|---|---|---|---|
| 1 | Block absent: 128 face×waterlogged states, item, tile | H | allocation decision (128 states, append-only) |
| 2 | No `zc:resin_clump` item — heart loot, 9↔1 recipes, bricks chain all unresolvable; landed resin family is Creative-only | H (identity) | nothing — XS items work |
| 3 | No face-plane multi-quad geometry shared by meshing/raycast (physics: no collision) | H | multi-box model wave (glow lichen/sculk vein/vine) |
| 4 | No merge-on-place into existing cell; no clicked-face attachment state | H | placement-context work in `try_place` |
| 5 | No sturdy-face support predicate; no per-face pruning on support loss (incl. piston moves) | H | immediate neighbour-update seam |
| 6 | Per-face drop count (popcount, always-pay) unrepresentable in `resolve_loot` | M | loot signature grows state/mask parameter |
| 7 | No exudation source: creaking/heart behaviour, night window, pale-family connected walk, 100-tick cooldown absent | H (system) | creaking system (`creaking_heart.md`) |
| 8 | Heart drop wrong (self always vs 1–3 clumps / Silk self / Fortune cap) | M | gap 2 + enchantment context |
| 9 | Smelting chain absent: no furnace, no `resin_brick` item, no 0.1 XP, no trim material | M | furnace/smelting + XP |
| 10 | Waterlogged placement + fluid interaction; JE lava-ignition bit unrecordable | M | waterlogging convention; fire engine + `catches_from_lava` |
| 11 | Mansion chest loot (2–4, 53.8% JE) absent; no structures | L | terrain/structures + loot tables |
| 12 | Map 37 / harp / `resin` sound / combination-step tag unrecorded (no instrument/sound fields) | L | registry fields; audio engine |
| 13 | Dump `drops: [0]` trap — row must hard-code per-face self-drop, not clone dump or sibling loot gates | L | care at landing; pin test |

Explicit negatives to pin: no bone-meal spread, no natural
spread/random tick, not climbable, not fuel, not a beacon
base, clump is not a smithing trim material (brick is),
player placement not pale-oak-restricted, named-creaking
daytime hits pay nothing, resin block does not catch fire
from lava while the clump does (JE), harp here vs bass drum
on the block, Fortune affects heart payout not clump-block
payout `[verify]`.

## 4. Dependency-ordered plan

1. **XS item + recipes first** (items, no geometry needed):
   add `zc:resin_clump` material/block item (stack 64) even
   before the block states land; recipes 9 clumps → 1 resin
   block (`needs_table: true`), 1 resin block → 9 clumps
   (`needs_table: false`), pale oak log + resin block + pale
   oak log → creaking heart (`needs_table: true`;
   ingredient-count interim until shaped grid, plain log
   only). Fix heart loot arm to 1–3 clumps in the same pass
   (Silk self-drop waits on enchantment context, note it).
   This makes the already-landed resin family reachable in
   Survival crafting the day any clump source exists, and
   stops the heart paying itself.
2. **Multiface family wave** with glow lichen + sculk vein
   as one descriptor: per-state face mask → flat cutout
   quads at the verified offset with per-face UV mirroring,
   no collision, raycast outline = face planes, one tile
   each (resin tile already in clones, single frame — no
   crop needed, unlike vein's animated strip). Allocate 128
   states append-only (face mask × waterlogged), creative
   inventory one entry. Props: 0.0/0.0, ToolTag::None, no
   gate, emission 0, opacity from `filterLight` 1, map 37,
   `spawn_surface = false`, `replaceable` per verified rule,
   `sight_opaque = false`, push Destroy `[verify]`, sound
   generic until `SoundGroup::Resin` lands.
3. **Placement + support:** clicked-face → face bit; merge
   into existing clump cell consuming one item per added
   face; duplicate-face refusal without consumption;
   sturdy-face predicate (shared with torch/ladder/sign/
   lichen/vein); immediate per-face pruning on neighbour
   change including piston moves, pop when mask empties.
   Pin tests: corner 3-face merge, ceiling placement,
   support removal prunes one face only, last-face pop,
   piston-pushed log sheds clumps, player placement on
   stone succeeds (not pale-restricted).
4. **Harvest:** loot signature grows state/mask; resin arm
   pays popcount items with any held item including hand;
   explosion decay and support-loss payout per verified loot
   table. Pin the family split in one test module: resin
   always-pay popcount vs lichen shears popcount vs vein
   Silk ×1.
5. **Fluids + fire bits:** waterlogged placement into water;
   wash-away/flow behaviour per verified multiface rule;
   record `catches_from_lava = true` (JE) with
   flammability 0/0 when the field lands, consumer waits on
   fire engine.
6. **Creaking exudation** (with `creaking_heart.md` steps
   3–5): heart state machine + night window, linked
   creaking, hit event → placement walk (connected pale
   family, taxicab ≤2, closest first, 2–3 faces, merge into
   existing clump cells, 100-tick cooldown in BE-lite),
   particle trail. This is the renewable source; until it
   lands the block is decoration + crafting intermediate
   with no survival supply.
7. **Smelting chain:** furnace + `zc:resin_brick` item,
   clump → brick (0.1 XP), bricks 2×2 recipe, trim material
   registration when smithing lands.
8. **Generation/loot:** woodland mansion chest table (2–4,
   53.8% JE) when structures land; verify wandering-trader
   sale before recording it. No pale-garden placed-clump
   generation `[verify]`.
9. **Sound/instrument:** `SoundGroup::Resin` variant (data
   only, shared with block/bricks/heart family), harp in the
   shared `instrument` table, combination-step tag when tags
   exist; samples original/licensed only when audio lands.

## 5. Architecture blockers

None for step 1 — item, recipes, and heart loot arm are
data/items work on existing mechanisms (hardness-0 mining
already means 1-tick break). Shared systems tracked
elsewhere: multi-face connection geometry + waterlogging
allocation (glow lichen/sculk vein/vine), immediate
neighbour-update seam (sponge/bed/fence/chorus), loot
state-parameter (lichen/candle/pickle), sturdy-face
predicate (torch/ladder/sign), creaking mob + BE-lite +
behaviour↔entity visibility + day-time input
(`creaking_heart.md`), furnace/smelting + XP, fire engine +
`catches_from_lava` field, structures/loot tables, audio +
`instrument` field, shaped-recipe grid (heart column
exactness). Resin clump adds two data to those systems —
the exudation placement walk and the always-pay popcount
loot policy — and otherwise consumes them. It is the
cheapest multiface member to prove the family wave with
(instant break, no tool gate, no emission, static tile),
but its supply chain is the most system-blocked of the
three.

## 6. Owner questions

- Land resin clump + glow lichen + sculk vein as one
  multi-face family wave (recommended — one geometry/
  placement/support system, three loot policies), or resin
  first as the proving case since its downstream family
  already landed?
- Item + recipes + heart-loot fix now (step 1, XS, makes
  landed resin blocks craftable once any source exists), or
  hold everything until the multiface wave so no
  unobtainable item ships?
- Allocate all 128 states including the two invisible
  empty-face states, or 126 with a labelled deviation?
  Waterlogged variants now (128) or dry-only first (64)
  pending the shared waterlogging convention?
- `--` criteria: recommended held until face geometry +
  merge placement + support pruning + per-face loot +
  exudation source land; a decorative multiface row with no
  survival supply is not parity. Cube-family completeness
  (block/bricks already landed) must not pull this block's
  `--` forward.

## 7. Uncertainties flagged, not invented

Exact quad offset/outline boxes and per-face UV mirroring,
sturdy-face exception list, duplicate-face consumption,
support-loss and explosion payout, piston reaction,
replaceability, fluid wash-away vs flow-blocking and lava
burn ordering, Fortune interaction with the clump block's
own drop, compost exclusion, exudation walk ordering/merge
preference/failed-attempt cooldown, pale-garden placed-clump
generation, and wandering-trader sale are all marked
`[verify]` above against decompiled Mojang data / model
JSON / loot tables. The dump's `drops: [0]` is recorded as a
known-wrong value, not propagated. Everything else is
dump-verified in both 26.1 and 1.21.11 or Wiki-stated.
