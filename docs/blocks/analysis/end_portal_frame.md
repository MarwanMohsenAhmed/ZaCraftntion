# end_portal_frame — deep analysis and exact-parity plan

Status: studied; **absent entirely** from ZaCraftntion (no states, item,
tiles, behaviour, or generation). Java Edition is the target unless
stated. No ids are claimed here; allocation is the parent's to serialise.

Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json` /
`items.json` (local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"End Portal Frame" and "End portal" (accessed 2026-12-26), Faithful
sparse clones `~/workspace/faithful-ref/f32|f64`, and the current
ZaCraftntion code cited inline.

## 0. Verdict in one paragraph

The frame is not a decorative cube and must not land as one: it is an
indestructible, piston-immovable, 13/16-tall ring segment whose whole
identity is a 12-block pattern match — `eye` × `facing` (8 states),
eye insertion via use-on-block, and activation that fills the inner
3×3 with `end_portal` blocks and teleports entities to a dimension
that does not exist here yet. The static row is trivial (hardness −1,
blast 3,600,000, emission 1, map 27, glass sound, push Block, no
drop); everything that makes it *the* frame — stronghold generation,
eye of ender item + insertion, the pattern solver (including Java's
rotated/standing-portal quirk), comparator output 15/0, the portal
block itself, and End-dimension travel — is absent. Landing the row
alone would fake parity in exactly the way the dispenser/chest
analyses warned against. Allocation when it lands: **8 states, 1 block
item, 3 Faithful tiles** (top / eye-top / side, all present in both
packs), plus the sibling `end_portal` block (1 state) and the
`ender_eye` item as prerequisites, not optionals.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:end_portal_frame`, block + item, stack 64 | data (block 392 / item 435 in 26.1; 391/434 in 1.21.11) |
| Block states | **8**: `eye` bool × `facing` enum {north, south, west, east} | data (states 9469–9476 in 26.1; 9268–9275 in 1.21.11; identical both versions) |
| Default state | eye=false, facing=north [verify property order in dump default 9473] | data `defaultState` |
| Hardness | **−1** (unbreakable in Survival/Adventure, like bedrock) | data + Wiki |
| Blast resistance | **3,600,000** (explosion-proof) | data (`resistance`) |
| Diggable / tool | no; no harvest tool, no drop ever | data (`diggable: false`, `drops: []`) |
| Luminous | **emission 1** (Java only; Bedrock 0 — clone trap) | data `emitLight: 1` + Wiki |
| Light filtering | `filterLight = 0`, "partial, does not block light" despite opaque-looking sides | data + Wiki |
| Shape | full footprint, **13/16 tall** (0.8125), sits on cell floor | Wiki |
| Map colour | **27 COLOR_GREEN** | Wiki |
| Note-block instrument | Bass Drum | Wiki (no `instrument` field here yet — shared gap) |
| Sound type | `glass` (break/place/hit), plus dedicated `block.end_portal_frame.fill` on eye insertion | Wiki |
| Push reaction | **BLOCK**: pistons can neither push nor pull it | Wiki |
| Flammable | no | Wiki |
| Redstone | opaque conductor [verify]; **comparator output 15 with eye, 0 without** | Wiki |
| Renewable | no; survival-unobtainable, Creative/commands only | Wiki |
| Friction | default 0.6 | no special value |

Two data traps worth pinning before any code: (a) `filterLight = 0`
with a mostly-opaque model — the frame does not darken the cell below
it the way a full cube would, because it is 13/16 tall and light
passes over/through per the partial-transparency rule; modelling it
as `opacity: 15` would be silently wrong for the lava pool lighting
under a stronghold portal. (b) Emission 1 is Java-only; a Bedrock
source would land it dark.

### 1.2 Facing and placement

- Placed frame's front face points **toward the placer** (opposite of
  furnace/piston convention, same inversion as carved pumpkin): stand
  inside the ring looking out to build a working portal.
- Facing is nearly invisible visually (only 2 distinguishable
  rotations in the texture) but is load-bearing for activation.
- No support requirement: frames float (stronghold ring hangs over
  lava). Support-pop logic from plants/carpet must **not** be copied
  here — pinned negative.

### 1.3 Eye insertion

- Using an eye of ender on an empty frame inserts it permanently:
  `eye` false→true, item consumed (not in Creative), fill sound,
  comparator output becomes 15. Eyes cannot be removed by any means.
- Using an eye on a filled frame does nothing (no consumption).
- Eye of ender itself: shapeless blaze powder + ender pearl; also the
  stronghold-finding throwable. Neither ingredient nor item exists
  here yet.

### 1.4 Activation — the pattern match (identity behaviour)

- 12 frames in a 5×5 ring (3 per side, corners empty) around a 3×3
  centre; every frame filled; in the normal case every frame faces
  inward. On the final insertion the centre 3×3 is **replaced** with
  `end_portal` blocks, destroying whatever was there — including
  bedrock or another frame.
- Java quirk, must decide explicitly whether to replicate: the
  matcher is the same structure-pattern machinery as golems, so the
  arrangement may be rotated — 24 valid configurations (8 flat,
  8 standing in XY, 8 standing in ZY). Rules: three frames on an edge
  share facing, opposite edges oppose, all four facings appear. The
  generated 3×3 can land outside the ring (north-west of the
  structural origin) in rotated builds. A naive "ring + inward"
  matcher passes every survival case and fails only Creative
  contraptions; that is a defensible interim **if labelled**, but it
  is not exact parity and the `--` call should know it.
- Activation is checked on eye insertion, not continuously: a
  pre-filled generated portal (10% per frame, §1.5) activates on
  generation only in the 1-in-10^12 all-filled case; breaking a frame
  afterwards (Creative) leaves portal blocks standing — they do not
  depend on the ring to exist.

### 1.5 Generation

- Only in the stronghold portal room: 12 frames facing inward over a
  lava pool, staircase with silverfish spawner leading up. Each frame
  independently has a **10% chance to generate with an eye**
  (P(0 eyes) ≈ 28.2%, P(1) ≈ 37.7%, P(12) = 10^-12).
- Java worlds have exactly 128 strongholds in 8 rings around origin;
  the frame count per world is therefore 1,536. Stronghold placement,
  room graph, and the eye-throw locator are one system; the frame
  cannot be survival-reached without it.
- No other generation: no Overworld scatter, no Nether/End source, no
  crafting, no loot, no trade. Creative inventory / `/give` /
  `/setblock` only.

### 1.6 The sibling block and the destination

- `end_portal` (block 391 in 26.1): 1 state, hardness −1, blast
  3,600,000, emission 15, filterLight 0, no collision from below
  (thin top-solid plane [verify exact shape]), no drop, no item in
  survival. Stepping in teleports immediately (no wind-up, unlike
  nether portal): player arrives on a generated 5×5 obsidian platform
  at (100, 49, 0) in the End facing west [verify coordinates against
  current version].
- Exit portal, end gateways, dragon fight, and respawn are consumers
  of the same dimension machinery, out of scope for the frame row but
  they are why the frame exists.

## 2. Current ZaCraftntion behaviour

- **Absent.** `grep -rn end_portal_frame crates/` returns nothing; the
  only hit in the tree is the BLOCK-LIST entry. No states in
  `BUILTIN_DEFS` (845 states at analysis time), no item row, no tiles
  in either Faithful pack directory, no behaviour module.
- No `ender_eye`, `ender_pearl`, or `blaze_powder` item; no
  use-on-block seam in `zc-sim` (`try_place` in
  `crates/zc-sim/src/interaction.rs` hard-codes lever toggle before
  hotbar validation and has no held-item-use dispatch — the same hole
  candle/shears/hoe analyses recorded).
- No dimensions at all: one world, no stronghold/structures
  (`zc-structures` unbuilt), no teleport-on-contact entity hook, no
  `end_portal` block.
- No comparator/analog channel: `is_redstone_conductor` in
  `crates/zc-behavior/src/redstone.rs` derives conduction from
  opacity/shape; there is no per-block comparator-output query for
  the eye 15/0 signal to plug into (shared with detector rail,
  dispenser fullness, shulker box).
- Shape machinery could express the box: `BlockShape::NonFull` +
  `non_full_extents` in `crates/zc-meshing/src/mesher.rs` already
  carries farmland 15/16 and carpet 1/16 full-footprint boxes, so
  13/16 is one more extents row — but meshing and physics extents
  tables are duplicated and drifting (farmland lesson), so the row
  must land in both with an agreement test. Note the eye variant's
  model raises the eye above the frame top [verify exact eye box];
  single-box 13/16 for both variants is an approximation to label.
- Precedents that do exist: bedrock row (hardness −1, blast
  3,600,000, `PushReaction::Block`, `drop: None`, item exists so
  `/give` resolves) is the exact static template; piston facing from
  look and carved-pumpkin facing debt show both the placement arm
  pattern and its sign-convention trap (frame faces the placer,
  piston faces away).

## 3. Gap table

| # | Gap | Severity | Blocked on |
|---|---|---|---|
| 1 | Block absent: 8 states / item / 3 tiles / props row | — | nothing; row is landable today but see verdict |
| 2 | Eye insertion (use-on-block, consumption, fill sound, no-remove) | identity | use-on-block seam + `ender_eye` item |
| 3 | Activation pattern match + 3×3 replacement (destroys bedrock) | identity | `end_portal` block; multi-cell edit outcome |
| 4 | Java rotated/standing portal configurations (24) | parity quirk | pattern solver design decision |
| 5 | Stronghold generation (128/world, portal room, 10% eyes) | survival source | `zc-structures`, world-gen placement |
| 6 | End dimension + teleport + arrival platform | purpose | dimension system, entity contact hook |
| 7 | Comparator output 15/0 | redstone identity | analog/comparator channel |
| 8 | 13/16 shape in meshing+physics lockstep; eye model box | visual/physics | extents agreement test |
| 9 | filterLight 0 / emission 1 lighting row | data | nothing (pin at landing) |
| 10 | Placement facing toward placer | placement | horizontal-facing arm (shared carved pumpkin/jack) |
| 11 | Eye-of-ender locator throw + recipe chain (blaze/pearl) | progression | projectile entity, Nether mobs |
| 12 | `instrument` bass drum | data | shared note-block field |

## 4. Dependency-ordered plan

1. **XS row (only with the wave, not alone):** 8 states
   (`eye` × `facing`, default eye=false/facing=north), NonFull 13/16
   extents in meshing and physics with agreement test, props blast
   3,600,000 / map 27 / glass sound / push Block / drop None /
   spawn_surface false [verify], emission 1, opacity 0, hardness −1,
   3 Faithful tiles (top, eye-top, side; bottom reuses side
   [verify]), stack-64 item so Creative/`/give` resolve. Pin tests
   for every value above — this block is a clone-trap magnet
   (Bedrock emission, filterLight, facing sign).
2. **Placement arm:** horizontal facing toward placer in `try_place`,
   shared helper with carved pumpkin/jack o'lantern; test all four
   yaw quadrants.
3. **`ender_eye` item + use-on-block seam:** generic held-item-use
   dispatch (not another hard-coded arm beside the lever), insertion
   consumes outside Creative, filled frame refuses, sneak-bypass
   semantics decided with the seam.
4. **Activation solver in `zc-behavior`:** on insertion, pattern-match
   the ring; decide rotated-config scope explicitly (full 24 vs
   labelled flat-only interim); replace centre 3×3 unconditionally;
   multi-edit outcome through the shared edit-application path so
   lighting/meshing/replay see one atomic change.
5. **`end_portal` block + dimension travel:** portal block row,
   contact teleport, End dimension with arrival platform; exit
   portal/gateways as their own waves.
6. **Stronghold generation:** placement rings, portal room template,
   10% eye roll per frame from world seed, silverfish spawner
   dependency noted; eye-throw locator when projectiles land.
7. **Comparator channel:** per-block analog output query; frame
   returns 15/0 by eye; land with comparator block wave.

## 5. Owner questions

- Land the inert row early for Creative building, or hold the whole
  family until eye insertion + activation can land together?
  (Recommendation: hold — an unfillable frame is a fake, and the row
  is XS whenever the wave comes.)
- Rotated/standing Java portals: exact 24-configuration matcher, or
  flat-ring-only labelled approximation?
- `--` criteria: recommended held until insertion + activation +
  comparator + stronghold source land; dimension travel may be its
  own criterion or shared with `end_portal`.
- Does the End dimension jump the queue ahead of Nether, given the
  frame/stronghold chain is the survival progression spine?

## 6. Uncertainties flagged, not invented

Default-state property order in the dump, eye-variant model box
height, bottom-face tile, spawn_surface value, conductor status,
arrival platform coordinates, and `end_portal` exact collision shape
are marked `[verify]` above against Mojang model/decompiled data
before implementation.
