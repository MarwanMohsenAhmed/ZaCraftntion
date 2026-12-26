# Scaffolding — deep analysis

Status: studied 2026-12-26. `scaffolding` is absent from ZaCraftntion:
no states, no item, no recipe, no tile. It is also not a block row
with a texture — it is three systems wearing one name: a
**support-distance solver** (`distance` 0–7, collapse cascade), a
**placement-redirection** rule found nowhere else in the game
(clicking a side extends the column upward; clicking the top extends
a bridge sideways), and a **climbable semi-solid platform** (stand on
top, pass through the sides, jump to climb, sneak to descend).
Landing needs **32 states, 1 item, 3 tiles** plus those three
systems; a registered cube would be the lever/candle fake class at
tower scale. This document is analysis only: it allocates no IDs,
changes no code or BLOCK-LIST, and does not claim `--`.

Target edition: **Java Edition**. Bedrock differences (cannot place in
lava, ignites next to lava/fire) are out of scope; Java scaffolding
is not ignited by lava and can be placed inside it, but burns from
fire.

Sources used:

- Local PrismarineJS `minecraft-data` dumps (26.1 and 1.21.11
  `blocks.json`/`items.json`/`recipes.json`/`blockCollisionShapes.json`)
- Minecraft Wiki, "Scaffolding" (placement, distance, climbing rules)
- Current ZaCraftntion code (`zc-registry`, `zc-sim` interaction/
  movement, `zc-behavior` falling, `zc-physics`, `zc-meshing`,
  `zc-items`), and the sibling `ladder.md` analysis (shared climbable
  seam)

## Verdict

The row itself is cheap and its feedstock already exists
(`zc:bamboo` and `zc:string` are both material items in `zc-items`,
so the recipe is landable the day the item exists). Everything that
makes scaffolding *scaffolding* is missing, and each piece is shared:
the climbable movement mode is the ladder wave's identity, the
distance/collapse recompute is the immediate neighbour-update seam
wearing a solver, and the frame model is the multi-box geometry wave.
The one piece that is scaffolding-only — placement redirection — is
also the piece players feel most: it is why a tower goes up from the
ground without jumping. Recommended order: climbable seam first
(ladder + scaffolding together), then distance solver + collapse,
then placement redirection, then the frame model. `--` held until
all four work end to end.

## 1. Minecraft specification

### 1.1 Identity and static properties

| Property | Java Edition scaffolding |
|---|---|
| Block states | `bottom` ∈ {false, true} × `distance` ∈ 0–7 × `waterlogged` ∈ {false, true} = **32**, default `bottom=false, distance=7`, dry |
| Dump identity | 26.1 block 837, states 20706–20737, item 717; 1.21.11 block 835, states 20504–20535, item 716 — layout identical |
| Item form | Own item, stacks to 64, drops itself |
| Hardness / blast resistance | 0.0 / 0.0 — instant break by hand, no tool gate, no durability loss (shears excepted, a known bug) |
| Light emission / filtering | 0 / 0, transparent |
| Map colour | `[verify]` (not in dump; do not guess from bamboo) |
| Sound | Dedicated `scaffolding` sound type |
| Flammable | Yes (burns from fire; **not** ignited by lava in Java) `[verify exact odds]` |
| Fuel | 50 ticks (smelts 0.25 items) |
| Push reaction | Normal — pistons move it (and moving it is a fast teardown) |
| Waterloggable | Yes |
| Recipe | 6 bamboo (two outer columns) + 1 string (top centre) → **6 scaffolding**, dump-verified shape |
| Generation | None natural; village/temporary structures only `[verify]` |

State semantics, the part that matters:

- `distance` is the horizontal distance from the nearest *supported*
  column: a scaffolding with a sturdy block below it (or scaffolding
  below that is itself supported) anchors at its column's distance;
  each horizontal step away adds 1. A bridge may extend **6 blocks**
  from its support; at `distance=7` the block has no support and
  becomes a falling-block entity.
- `bottom=true` means the block is *floating* — no scaffolding
  directly below — and renders with a solid bottom platform
  (`scaffolding_bottom` tile). `bottom=false` (scaffolding below)
  renders open legs. This is a derived rendering/support bit, not a
  player choice.
- Both bits are neighbour-derived and recomputed on every adjacent
  change; they are never set by placement directly.

### 1.2 Support, collapse, and falling

- Support rule: a scaffolding is stable iff following `distance`
  downhill reaches a column whose base sits on a sturdy top face,
  within 6 horizontal steps. Vertical columns are unlimited in
  height; only horizontal reach is capped.
- Removing the base of a column (or any support) cascades: every
  scaffolding that loses its support path recomputes to
  `distance=7` and falls — breaking the bottom block of a tower
  drops the whole tower as items, which is the intended teardown.
  Pieces held up by a second support stay.
- A falling scaffolding is a falling-block entity like sand, with
  one difference that matters: on landing it **re-places as a
  scaffolding block** wherever it can be supported (this is how a
  7th bridge piece dropped from height starts a new column on the
  ground), and drops as an item only when it cannot place.
  `[verify exact landing-place predicate]`
- Explosion/piston paths: piston push moves it (Normal reaction);
  a pushed piece that ends unsupported then falls by the same rule.

### 1.3 Placement redirection (unique in the game)

Holding scaffolding and using it on existing scaffolding does **not**
place against the clicked face:

- **Side face clicked** → the new piece is added on **top of the
  highest scaffolding in that column**. This is how towers rise from
  the ground.
- **Top face clicked** → the new piece extends **sideways** from the
  clicked piece, in the direction the player faces, walking along
  existing scaffolding to the first free cell (bridge extension).
- **Targeting inside** a scaffolding cell (aiming through the frame)
  also adds on top of the column.
- **Sneaking** disables redirection: placement is ordinary
  face-adjacent, and the piece may then fall if unsupported.
- The outline/targeting shape is conditional too: while holding
  scaffolding the hitbox is a full cube; otherwise the player can
  interact with blocks *through* the frame. Targeting therefore
  depends on the held item — a seam no other block needs.
- Placement into water waterlogs; the support solver treats a
  waterlogged piece identically.

### 1.4 Climbing and collision (semi-solid platform)

Scaffolding is in the `#minecraft:climbable` tag, but its movement
rules differ from ladder (see `ladder.md` §1.3) in the ways that
define it:

- **Top platform:** the top face is standable — a player on top of a
  tower stands and walks normally. The dump collision shape is the
  frame (four 2/16 corner legs + top frame at 14/16–16/16), but
  entity collision is conditional: solid from above, pass-through
  from the sides and below. Outline ≠ collision ≠ targeting, three
  different shapes for one block.
- **Climb up:** inside the column, holding jump ascends (through the
  platform of the piece above — no trapdoor-cap special case needed,
  the platform is simply not solid from below).
- **Descend:** holding sneak inside descends through platforms;
  sneak is descent here, the opposite of ladder's sneak-hold. This
  conflict must be resolved per-block in the climbable seam, not by
  one global sneak rule.
- **Fall behaviour:** falling onto scaffolding while sneaking resets
  fall distance (no damage); landing on the top platform standing
  takes normal fall rules `[verify]`. Horizontal movement inside is
  slowed, ladder-like.
- Mobs use it as climbable too; pathfinding routes are a recorded
  deferral, same as ladder.

### 1.5 Consumers and negatives

Consumers: `#climbable` movement, falling-block landing, fuel
(50 ticks), villager/temporary-structure generation `[verify]`.
Explicit negatives: not a sturdy support for other blocks' face
checks (a ladder/torch cannot mount on the frame) `[verify]`, does
not conduct redstone, not a spawn surface, no comparator output, no
block entity.

## 2. ZaCraftntion today

- Absent entirely: grep for `scaffold` in `crates/` is empty; only
  the BLOCK-LIST line exists, unmarked. Faithful tiles
  `scaffolding_top/side/bottom.png` verified present in both the
  f32 and f64 sparse clones, single-frame, not bundled.
- Feedstock ready: `zc:bamboo` (`zc-items` material row) and
  `zc:string` both exist, so item + recipe + fuel are pure row work.
  Note `zc:bamboo` is the stalk item; there is no bamboo *plant*
  block yet (separate analysis), so survival supply of bamboo is
  itself unbuilt — scaffolding would be creative-fed until then.
- No climbable movement mode: `zc-sim/src/movement.rs` has fluid and
  walk branches only (ladder analysis §2); sneak currently selects
  sneak speed / swim-down, so scaffolding's sneak-descend has no
  host and would fight ladder's sneak-hold if bolted on globally.
- Placement (`zc-sim/src/interaction.rs::try_place`, line 70) places
  one cell face-adjacent with per-family arms; there is no
  redirection (target cell ≠ clicked-face neighbour), no column-top
  search, no facing-direction bridge walk, and no sneak-bypass
  distinction for placement. The raycast hit point exists, so the
  clicked face is available when the seam lands.
- Support recompute: `neighbor_changed` is schedule-only (delay-1),
  so a distance cascade would visibly lag and diverge replay hashes;
  there is no sturdy-top-face predicate, and no derived-state solver
  precedent except leaves distance (the closest analogue: distance
  1–7 recomputed through neighbours — scaffolding's solver is the
  same shape with a support anchor and a fall at the cap).
- Falling blocks exist (`zc-behavior/src/falling.rs`, gravity props,
  falling entity, landing places the block), but landing currently
  always places or drops by the sand/gravel rule; scaffolding needs
  "place if supportable here, else item", and its fall trigger is
  solver-derived (`distance=7`), not the gravity prop — setting
  `p.gravity = true` on the row would make every piece fall
  immediately, the obvious clone trap.
- Shapes: `BlockShape::NonFull` single-box extents duplicated in
  meshing and physics; the frame (4 legs + top platform, bottom
  variant) is multi-box geometry, and conditional collision
  (solid-from-above only) plus held-item-dependent targeting are
  both inexpressible in the current shape tables.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/item/recipe/fuel/tiles | 32 states, item, 6 bamboo + string → 6, fuel 50, 3 tiles | Absent; feedstock items exist | S (row work) |
| Climb/platform movement | Jump ascend, sneak descend, stand on top, pass through sides, fall reset | No climbable medium; sneak meaning conflicts with ladder | **Blocker (identity)** |
| Placement redirection | Side→column top, top→bridge walk, sneak = ordinary, held-item hitbox | Face-adjacent only, no redirection, static targeting | **Blocker (identity)** |
| Distance solver + collapse | Derived 0–7, 6-block reach, cascade to falling at 7, same-tick | Schedule-only neighbour updates, no sturdy predicate, leaves-distance is nearest precedent | H (shared seam) |
| Falling landing | Re-places if supportable, else item | Sand/gravel landing rule only | M |
| Frame geometry | Multi-box legs + platform, `bottom` variant, cropped UVs | Single-box NonFull, duplicated tables | M (shared multi-box wave) |
| Conditional collision/targeting | Solid from above only; full-cube hitbox only while holding scaffolding | One shape serves mesh/physics/targeting | H |
| Waterlogged | Wet half of 32 states | No waterlogging convention yet | M (family decision) |
| Bamboo supply | Bamboo plant farming | Stalk item exists, plant absent | M (creative-fed interim) |

## 4. Implementation plan (dependency-ordered)

1. **Climbable seam with per-block sneak semantics** (`zc-registry`
   props + `zc-sim` movement), built once for ladder + scaffolding:
   ladder sneak = hold, scaffolding sneak = descend, scaffolding
   jump = ascend through platform. Constants pinned by tests
   (ascend/descend rates `[verify exact b/t]`, fall reset).
2. **Conditional collision** (`zc-physics`): scaffolding collides
   only as a top platform for entities above it; pass-through
   otherwise. Needs the outline/collision/targeting split recorded
   in several analyses — scaffolding is its hardest customer
   because targeting also depends on the held item.
3. **Distance solver** (`zc-behavior`): on neighbour change,
   recompute `distance`/`bottom` from anchors (sturdy top face
   below = column anchor; horizontal step +1; cap 7 = fall),
   cascading same-tick via the immediate-update seam. Model on the
   leaves-distance recompute; pin tests: 6-bridge stable, 7th
   falls, base-break tower collapse, second-support rescue.
4. **Falling landing rule**: falling scaffolding places itself if
   the landing cell gives it `distance ≤ 6`, else drops the item.
   Reuses the falling entity; trigger is solver output, never the
   gravity prop.
5. **Placement redirection** (`zc-sim` interaction): held
   scaffolding + target scaffolding + not sneaking → side face
   resolves to column top, top face resolves to bridge-walk cell in
   facing direction; sneak falls through to ordinary placement.
   Held-item full-cube targeting for scaffolding cells.
6. **Registry row**: 32 states (or 16 dry if the waterlogging
   convention is not ready — record the wet half as a named
   deferral, do not fake it), 0.0/0.0, instant break, transparent,
   cutout frame, push Normal, drop self, sound-group decision (new
   `Scaffolding` group vs BambooWood placeholder labelled as such),
   map colour verified before landing.
7. **Frame model + tiles**: copy the 3 Faithful tiles to both
   packs; multi-box legs/platform with `bottom` variant in the
   shared geometry wave — interim single-box must be labelled the
   fake it is, not shipped as parity.
8. **Item/recipe/fuel** (`zc-items`): recipe 6 bamboo + 1 string →
   6 (count-only ingredients suffice), fuel 50, creative inventory
   shows one entry (hide distance/bottom/waterlogged variants).

## 5. Deferred, with contracts recorded

Bamboo plant supply chain (creative-fed until it lands), mob
pathfinding routes, exact climb/descend constants and fall-damage
edge `[verify]`, map colour and flammability odds `[verify]`,
landing-place predicate exact form `[verify]`, structure
generation, waterlogged half if the convention lands later,
scaffolding sound samples (licensing — no Mojang audio).

## 6. Owner questions

1. Land scaffolding in the same wave as ladder (one climbable seam,
   two sneak semantics designed together), or ladder first?
   Recommendation: together — the sneak conflict is cheapest to
   resolve before either ships.
2. Waterlogged states now (32) or dry-only (16) until the
   waterlogging convention wave? Recommendation: 32 allocated,
   wet half inert, per the append-only rule.
3. `--` criteria: recommended held until climb/platform +
   placement redirection + distance collapse + falling re-place
   all pass pin tests and Marwan's visual verdict; row-only or
   climb-only is explicitly not done.
