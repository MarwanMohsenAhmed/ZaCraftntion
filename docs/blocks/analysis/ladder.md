# Ladder — deep analysis

Status: studied 2026-12-26. `ladder` is absent from ZaCraftntion: no
states, no item, no recipe, and — the real work — no climbable movement
mode anywhere in `zc-sim`/`zc-physics`/`zc-entities` (grep for climb
finds only zombie 1-block jump-climb). This document is analysis only:
it allocates no IDs, changes no code or BLOCK-LIST, and does not claim
the block is done (`--`). Landing needs **8 states, 1 item, 1 tile**
plus a movement subsystem shared with vines/scaffolding/cave vines.

Target edition: **Java Edition**. Bedrock differences (jump-to-climb
faster, waterlogged ladder unclimbable) are out of scope; Java
waterlogged ladders climb normally.

Sources used:

- Minecraft Wiki, "Ladder" (climbing constants cross-checked against
  secondary write-ups of the same numbers)
- Local PrismarineJS `minecraft-data` dumps (1.21.11 and 26.1
  `blocks.json`)
- Current ZaCraftntion code (`zc-registry`, `zc-sim` movement/
  interaction, `zc-behavior`, `zc-meshing`, `zc-physics`, `zc-items`)

## Verdict

The ladder is two deliverables wearing one name. The block row is
trivial (8 states, one Faithful tile, stick recipe). The identity is a
**climbable movement mode**: a third medium beside air/fluid in the
player integrator, with its own vertical-velocity rules, fall-distance
reset, sneak-hold, and horizontal slowdown, plus mob climbing and the
open-trapdoor-above special case. Landing the row without the movement
mode would be an inert wall decoration — exactly the fake parity the
programme forbids — so the movement work is the wave, and it should be
built as the generic `#climbable` seam (ladder, vine, scaffolding,
weeping/twisting/cave vines, trapdoor cap) from day one.

Support machinery is shared with `wall_torch` (see its analysis):
side-face placement, sturdy-face predicate, support pop with drop.
Whichever lands first builds the predicate; the second reuses it.

## 1. Minecraft specification

### 1.1 Identity and static properties

| Property | Java Edition ladder |
|---|---|
| Block states | `facing` ∈ {north, south, west, east} × `waterlogged` ∈ {false, true} = 8, default facing north, dry |
| Dump identity | 1.21.11 block 220, states 5518–5525; 26.1 block 221, states 5719–5726 |
| Item form | Own item, stacks to 64, drops itself |
| Hardness / blast resistance | 0.4 / 0.4 |
| Tool | Axe fastest; hand harvests (no correct-tool gate) |
| Light emission / filtering | 0 / 0, transparent |
| Collision / outline shape | 3/16-thick slab against the support face, full 16×16 width/height |
| Map colour | 0 NONE `[verify]` |
| Sound | `ladder` sound type (own set) |
| Flammable | Yes, wooden class `[verify exact ignite/burn odds]` |
| Fuel | 300 ticks (smelts 1.5 items) |
| Push reaction | Destroy (piston pops it, drops item) |
| Waterloggable | Yes; climbs normally while waterlogged (Java) |
| Note-block instrument | Default harp |
| Recipe | 7 sticks in H pattern → 3 ladders |

Facing semantics: `facing` is the direction the ladder faces, i.e.
away from its support; support cell = `pos − facing`. Clicking the
north face of a block places a ladder in the cell north of it with
`facing=north`. Same convention as wall torch; pin the sign with a
test because every consumer (shape, meshing, pop, trapdoor cap) reads
it.

### 1.2 Placement and support

- Side faces only. Clicking top/bottom faces refuses (no floor/ceiling
  ladder in Java).
- The support face must be sturdy: a full solid face. The exact
  exception table (glass, leaves, ice, slabs, stairs, fences,
  trapdoors, other ladders) is the shared sturdy-face predicate from
  the wall-torch analysis — `[verify]` against decompiled
  `canSurvive`/face-sturdy data before coding; a FullCube-only first
  cut must be labelled an approximation, since players do mount
  ladders on glass and slabs in vanilla `[verify]`.
- Support loss pops the ladder and drops the item, on every removal
  path (mine, explosion, piston, setblock/fill). Timing is the shared
  immediate-neighbour-update decision (delay-1 scheduled pop is
  observable: a floating climbable ladder for one tick).
- Placing into flowing water waterlogs it; flowing water does not wash
  an attached ladder away (unlike torch). Lava: ladder displaces lava
  in its cell rather than burning in place `[verify flow-entry
  behaviour]`.
- Ladders do not need support from below; a column hangs from the wall
  alone, and each segment checks only its own support cell.

### 1.3 Climbing movement (the identity)

Membership is the `#minecraft:climbable` tag. The mode engages when
the entity's feet block (lower half) is climbable. Exact Java rules:

- **Downward clamp:** vertical velocity is clamped to at most
  −0.15 blocks/tick (3 blocks/s slide) while in the climbable cell.
- **Fall reset:** fall distance resets to zero every tick in the cell,
  so entering a ladder mid-fall cancels fall damage entirely — the
  classic drop-shaft brake. Landing on the ladder's narrow top surface
  from above still takes fall damage (that is standing on the 3/16
  box, not climbing).
- **Climb up:** horizontal collision with the wall (pushing into it)
  or holding jump sets upward velocity (0.2 b/t pre-gravity in code;
  net ≈0.1176 b/t ≈ **2.35 blocks/s** after gravity/drag). In a 1×1
  shaft any movement key produces the collision, so any key climbs.
  Moving perpendicular into the ladder starts a climb, then the player
  falls off if they keep moving horizontally past it.
- **Sneak hold:** holding sneak (player only, not scaffolding) stops
  descent — vertical velocity is floored at 0, hanging in place with
  hands free. Mining while hanging is slower (airborne mining penalty
  applies `[verify exact factor]`).
- **Horizontal slowdown:** horizontal velocity inside the cell is
  clamped to ±0.15 b/t per axis and friction is ice-like; walking
  through a ladder cell is slow, like vines.
- **No use slowdown:** eating, shield-blocking, bow-drawing do not
  slow climbing (unlike walking/swimming) — recorded for when those
  systems land.
- **Mobs climb too:** any mob pushing against a ladder climbs by the
  same rules; pathfinding treats ladders as climbable routes
  (villagers/zombies use them). Spiders have their own wall-climb and
  are a separate system.
- **Trapdoor cap:** an open trapdoor directly above a ladder, facing
  the same direction, is itself climbable — climb through it, close it
  as a lid. This is a hard-coded special case in the climbing code,
  not tag membership; it must be designed into the climbable query
  now, even though trapdoors land later.
- Exiting at the top: the player must get from the top ladder cell
  onto the ledge; vanilla has no auto-mantle — jump/step-assist
  behaviour at the lip is emergent from collision + the 3/16 box.
  A player on a slab in front of a ladder must jump to engage it.

### 1.4 Generation and consumers

- Generates in stronghold library rooms and intersection rooms
  (structures absent here; recorded).
- Consumers: `#climbable` movement (above), villager/zombie
  pathfinding, scaffolding adjacency rules later, `dampens_vibrations`
  no; bees/redstone none. Explicit negatives: not a beacon base, not
  a valid spawn surface, does not conduct redstone, does not support
  other blocks' sturdy-face checks `[verify]`.

## 2. ZaCraftntion today

- No ladder states/item/recipe/tile. Faithful `ladder.png` exists in
  both sparse clones (one tile, cutout).
- Movement (`zc-sim/src/movement.rs`) has exactly two media paths:
  fluid (drag/swim/clamp) and walk (ground/air acceleration, gravity,
  jump buffer/coyote). There is no climbable query, no fall-distance
  reset hook tied to a block tag, and sneak currently only selects
  sneak speed / swim-down. Player fall damage exists, so the reset
  rule has something to cancel.
- Placement (`zc-sim/src/interaction.rs::try_place`) has per-family
  arms (lever, command, piston, log axis, leaves persistent, sapling/
  plant/wheat support gates) but no clicked-face form selection and no
  sturdy-face predicate — the wall-torch hole. A ladder item added
  naively would place as a floating cube-form block on any face.
- Meshing/physics shapes: `BlockShape::NonFull` with per-id extents in
  both `zc-meshing::non_full_extents` and the duplicated
  `zc-physics::non_full_shape` (farmland drift incident showed these
  must be kept in lockstep; ladder needs 4 facing variants of the
  3/16 box in both, plus cutout render layer).
- Behavior: support-pop precedent exists for ground plants/wheat
  (scheduled, lootless — ladder pop must pay the item, so it needs the
  drops channel wired, same gap as torch).
- Entities: zombie jump-climb is a 1-block step, not ladder climbing;
  no mob climbable handling, no pathfinding ladder routes.
- Items: stick exists; recipe system can express 7 sticks → 3
  (count-only ingredients; H shape is pattern data the grid-less
  crafting approximates, same class as other shaped recipes).
  `fuel_block` helper exists for the 300-tick fuel value.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/item/recipe/tile | 8 states, item, 7 sticks→3, fuel 300 | Absent | S (row work) |
| Climb movement | Clamp −0.15, climb 2.35 b/s, sneak hold, fall reset, horizontal clamp | No climbable medium at all | **Blocker (identity)** |
| Support/placement | Side-face sturdy support, pop with drop | No sturdy predicate, no face-form arm, pop lootless precedent | H (shared w/ wall torch) |
| Shape | 3/16 box ×4 facings, collision+targeting+mesh in lockstep | NonFull extents exist, no ladder arms; duplicated tables | M |
| Waterlogged | 2× states, climbs wet | No waterlogging convention yet | M (family decision) |
| Mob climbing | All mobs, pathfinding routes | Absent | M |
| Trapdoor cap | Open trapdoor above same-facing ladder climbable | No trapdoors; query must reserve the case | M (design now) |
| Sound/flammability/map | Own sound set, wooden flammable, map 0 | No Ladder sound group; odds unverified | S |

## 4. Implementation plan (dependency-ordered)

1. **Climbable query seam** (`zc-registry` + `zc-sim`): `is_climbable`
   state predicate (tag-as-data on props, not a name match), designed
   to also answer the trapdoor-cap case when trapdoors land. Owner:
   registry data, sim consumption.
2. **Movement mode** (`zc-sim/src/movement.rs`): third branch beside
   fluid/walk when feet block is climbable — downward clamp
   −0.15 b/t, climb-up on horizontal collision or jump (net
   2.35 b/s; implement via the 0.2 pre-gravity set so drag math
   matches), sneak floor at 0, horizontal clamp ±0.15, fall-distance
   reset. Deterministic, replay-safe; constants named and pinned by
   unit tests (slide speed, climb speed over 20 ticks, sneak hold,
   fall-cancel from height).
3. **Sturdy-face predicate + placement arm** (shared with wall
   torch): clicked side face → facing, support validation, refuse
   top/bottom. Exact exception table verified first.
4. **Registry row**: 8 states (facing × waterlogged; if waterlogging
   convention is not ready, land 4 dry states and record the wet half
   as a named deferral — do not fake it), 0.4/0.4, axe, cutout,
   NonFull, push Destroy, drop self, sound group decision (new
   `Ladder` group vs Wood placeholder labelled as such).
5. **Shapes in lockstep**: 3/16 extents ×4 in meshing and physics,
   one test asserting both tables agree for ladder ids (farmland
   lesson).
6. **Support pop with drop** (`zc-behavior`): neighbour-update arm,
   drops channel pays the item; timing per the shared
   immediate-update decision.
7. **Item/recipe/fuel** (`zc-items`): `fuel_block(..., 300)`,
   7 sticks → 3 recipe, creative inventory shows one entry (hide
   facing/waterlogged variants).
8. **Mob climbing** (`zc-entities`): same velocity rules when a mob's
   feet block is climbable and it pushes horizontally; pathfinding
   routes deferred with a recorded contract.
9. **Tile**: copy Faithful `ladder.png` to both packs, cutout layer,
   per-facing UV orientation (texture upright on all four facings).

## 5. Deferred, with contracts recorded

Trapdoor cap (until trapdoors; query seam reserved), vine/scaffolding/
cave-vine climbable members (same movement mode, own support rules),
stronghold generation, exact sturdy-face exception table and
flammability odds `[verify]`, hanging-mining speed factor, mob
pathfinding ladder routes, waterlogged half if the convention lands
later, ladder sound samples (licensing — no Mojang audio).

## 6. Owner questions

1. Land ladder together with wall torch (one sturdy-face/support-pop
   wave, two blocks) or ladder alone first? Recommendation: together.
2. Waterlogged states now (8) or dry-only (4) until the waterlogging
   convention wave? Recommendation: 8 if the convention is decided in
   the same wave, else 4 with the deferral written in the report.
3. `--` criteria: recommended held until climb movement + support pop
   + mob climbing land; row-only is explicitly not done.
