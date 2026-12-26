# end_portal — deep analysis and exact-parity plan

Status: studied; **absent entirely** from ZaCraftntion (no state, item,
tile, behaviour, or generation; `grep -rn end_portal crates/` returns
nothing — only the BLOCK-LIST entry and the sibling frame analysis
mention it). Java Edition is the target unless stated. No ids are
claimed here; allocation is the parent's to serialise.

Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json` /
`items.json` (local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"End Portal (block)" and "End portal" (accessed 2026-12-26), Faithful
sparse clones `~/workspace/faithful-ref/f32|f64`, the sibling
`end_portal_frame.md` and `nether_portal.md` analyses, and the current
ZaCraftntion code cited inline.

## 0. Verdict in one paragraph

This is the cheapest row in the game wrapped around the most expensive
system: **1 state, no properties, no item, no conventional texture** —
hardness −1, blast 3,600,000, emission 15, filterLight 0, map 29
COLOR_BLACK, stone sound, push BLOCK, no drop — whose entire identity
is instant entity-contact teleportation between dimensions that do not
exist here yet, rendered by a layered starfield shader effect that no
Faithful tile can supply (there is deliberately **no
`end_portal.png`** in either Faithful clone; the effect is procedural
in vanilla too). It is created only by the frame-ring activation
(3×3 fill, see `end_portal_frame.md` §1.4) or the exit-portal podium
after the dragon dies, and it does not depend on either structure to
keep existing. Landing the row alone would be a glowing black slab
that teleports nothing — the visible-fake class the nether-portal
analysis warned against, except this one also needs a custom render
path just to *look* right. Allocation when it lands: **1 state,
0 items, 0 atlas tiles** (starfield is a shader/special-render
effect), as part of the dimension wave with the frame, not before it.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:end_portal`, **block only — no item form in Java** (cannot be `/give`n or pick-blocked; Bedrock item is an add-on/bug artefact) | data (absent from 26.1 `items.json`) + Wiki |
| Block states | **1**, no properties | data (block 391, state 9468 in 26.1; block 390, state 9267 in 1.21.11; identical both versions) |
| Hardness | **−1** (unbreakable in Survival/Adventure; Creative break works and does not cascade to neighbours) | data + Wiki |
| Blast resistance | **3,600,000** (explosion-proof; a TNT detonated *on* it destroys no blocks in its radius at all — the portal cell shields the blast [verify mechanism]) | data + Wiki |
| Diggable / tool / drop | no / none / **no drop ever** | data (`diggable: false`, `drops: []`) |
| Luminous | **emission 15** (brightest in game) | data `emitLight: 15` + Wiki |
| Light filtering | `filterLight = 0`, transparent — full light passes through a visually opaque surface | data + Wiki |
| Collision | **none** (`boundingBox: "empty"`); entities fall/walk through, no suffocation, **no fall-damage reduction** (Java) | data + Wiki |
| Outline / top surface | top face at **3/4 block height** [Wiki flags verify]; render is a horizontal starfield plane, not a cube | Wiki |
| Map colour | **29 COLOR_BLACK** | Wiki |
| Note-block instrument | Default (Harp) | Wiki (no `instrument` field here yet — shared gap) |
| Sound type | `stone` break/place/hit (Mojang-confirmed not-a-bug, unlike nether portal's glass); unique `block.end_portal.spawn` on activation, `block.portal.travel` after teleport | Wiki |
| Push reaction | **BLOCK**: pistons can neither push nor pull it | Wiki |
| Flammable / catches from lava | no / no | Wiki |
| Block tags | `dragon_immune`, `portals`, `wither_immune`, `invalid_spawn_inside` | Wiki |
| Renewable | yes (each activation regenerates the 3×3) | Wiki |
| Friction | default 0.6 (moot — no collision) | no special value |

Clone traps to pin before any code: (a) blast 3,600,000, **not** the
nether portal's 0 — the two portal blocks sit at opposite poles;
(b) emission 15, not the frame's 1 or nether portal's 11; (c) stone
sound, not glass; (d) **no item row** — the dump's `stackSize: 64` is
generic boilerplate, and adding a `zc:end_portal` item so `/give`
resolves would be *wrong* in Java (contrast bedrock/frame, where the
item exists); (e) map 29 black, not nether portal's 0 NONE.

### 1.2 Creation — never placed by hand

- **Stronghold activation:** filling the 12th frame eye replaces the
  inner 3×3 with end_portal blocks, destroying whatever was there
  (bedrock, frames, fluids — a surviving fluid source flows back
  through). Full pattern rules, including Java's 24 rotated/standing
  configurations, are in `end_portal_frame.md` §1.4. A generated
  all-eyes ring (10^-12) activates on generation.
- **Exit portal:** generated in the End podium when the ender dragon
  is defeated (and regenerated on re-defeat); same block, no distinct
  state — direction is decided by which dimension the block is in,
  not by the block.
- **Commands:** `/setblock` / `/fill` anywhere; a **single** portal
  block functions fully. Debug-world generation is a quirk: such
  blocks always send to the Overworld [verify — likely out of scope].
- **Independence:** breaking frames afterwards (Creative) leaves
  portal blocks standing and functional; destroying one portal block
  does not affect its neighbours. There is no support requirement and
  no neighbour-validation — pinned negatives, do not copy
  plant/carpet support-pop or nether-portal invalidation here.
- No crafting, loot, trade, or scatter generation. Survival source is
  exactly: stronghold ring (in) and dragon podium (out).

### 1.3 Teleport behaviour (identity)

- **Instant on contact**, no wind-up, no portal-cooldown overlay
  (contrast nether portal's 80-tick player delay): any entity whose
  bounding box touches the block is taken immediately. Entering does
  **not** reset falling velocity or fall distance — falling into the
  stronghold portal from height can kill on arrival in the End.
- **Direction by dimension:** block in Overworld/Nether/custom →
  the End; block in the End → Overworld spawn side. There is no
  coordinate conversion (contrast nether 8:1) and no portal search —
  destinations are fixed points, not paired structures.
- **Arrival in the End:** every entity appears on the obsidian
  platform, recreated if damaged/missing: 5×5 obsidian centred at
  (100, 48, 0), entity placed at (100, 49, 0) facing west [verify
  against current version]. The platform overwrite is part of the
  teleport, not worldgen.
- **Arrival in the Overworld:** players at their individual respawn
  point (bed/respawn anchor if unobstructed, else a small area around
  world spawn); all other entities exactly at world spawn (Java).
- **Credits gate:** a player who has not seen the credits and enters
  an End-side portal is unloaded, shown the credits, then teleported.
  Ridden entities/passengers travel in Java, with the credits
  exception for a mount ridden by a credits-unseen player.
- **Exceptions:** ender dragon never teleports; wither only in
  Bedrock (Java: no). Items and falling blocks (incl. primed TNT)
  pass through and arrive in the End — entity transfer is generic,
  not player-only.
- **Enderman carry:** endermen can hold the block and it renders in
  their hands (Java) — a renderer consumer, not a block behaviour.

### 1.4 Rendering — the starfield

- One of two starfield blocks (with `end_gateway`): no conventional
  block or entity texture; the renderer layers a duplicated starfield
  pattern whose parallax follows the view direction/cursor. The
  Faithful clones confirm the negative: `textures/block/` contains
  `end_portal_frame_*` and `nether_portal.png` but **no
  `end_portal.png`** in f32 or f64 — there is no tile to copy, and
  inventing a static star tile would be a labelled approximation, not
  parity.
- Geometry is a horizontal plane at 3/4 height [verify]; from below
  in Java the surface is visible (Bedrock hides it — clone trap if a
  Bedrock screenshot is the reference).
- Emission 15 with filterLight 0 means the lighting row is trivially
  expressible today; the visual is not.

## 2. Current ZaCraftntion behaviour

- **Absent.** No state in `BUILTIN_DEFS`
  (`crates/zc-registry/src/builtin.rs`, 926 defs + air at analysis
  time), no item row (correctly — see trap (d), but for the wrong
  reason: the block itself is missing), no behaviour module, no
  generation. The sibling `end_portal_frame` is likewise absent
  (studied, held), so even the creation path has no producer.
- **No dimensions.** One `World` (`crates/zc-world/src/world.rs`),
  no dimension field in save (`zc-save` v1: no BE/dimension/player
  section), no End terrain, no obsidian-platform arrival, no respawn
  point concept beyond terrain `find_spawn`
  (`crates/zc-terrain/src/lib.rs`). `/tp` exists as a command effect
  (`crates/zc-commands/src/exec.rs` `CommandEffect::Teleport`) but is
  same-world, coordinate-based, and player-targeted — none of the
  portal semantics (dimension switch, fixed destinations, generic
  entity transfer, velocity preservation) ride on it for free.
- **No entity-contact seam.** Behaviour cannot see entities; nothing
  scans entity AABBs against portal cells per tick. This is the same
  missing seam pressure plates, tripwire, big dripleaf, and the
  nether portal need — end_portal is its simplest customer (instant,
  no delay state, no per-entity cooldown) and a good proving case.
- **No special-render path.** Meshing is tile-atlas only
  (`crates/zc-meshing`, tiles 0–441/1024); there is no starfield
  shader, no per-block custom geometry beyond inset boxes and cross
  quads, and no view-dependent parallax. `BlockShape::Empty` exists
  (air/fluids) and would give correct collision, but an Empty shape
  with emission 15 and no tile renders as invisible glowing air —
  precisely the fake to avoid shipping unlabelled.
- **What does exist as precedent:** bedrock's static row (hardness
  −1, blast 3,600,000, `PushReaction::Block`, `drop: None`) is the
  exact props template minus emission/map/sound; `spawn_surface:
  false` is expressible (`BlockProps` in `crates/zc-registry/src/lib.rs`)
  for the `invalid_spawn_inside` tag's local meaning; piston
  push/pull already honours `PushReaction::Block`; explosion code
  reads blast resistance, so the TNT-on-portal shielding may fall out
  of the ray model or need its own pin [verify when implemented].

## 3. Gap table

| # | Gap | Severity | Blocked on |
|---|---|---|---|
| 1 | Block absent: 1 state / props row (emission 15, opacity 0, map 29, stone sound, push Block, drop None, spawn_surface false) | — | nothing; row is landable today but see verdict |
| 2 | Starfield render (layered parallax plane at 3/4 height) | visual identity | special-render/shader path in meshing+render; shared with end_gateway |
| 3 | Entity-contact teleport, instant, velocity preserved | identity | entity-contact seam (behaviour sees entities) |
| 4 | End dimension + obsidian platform arrival (100, 49, 0) | purpose | dimension system, save dimension section, End terrain |
| 5 | Overworld return: per-player respawn / world spawn split | identity | respawn-point state (beds/anchor), save player section |
| 6 | Creation: frame-ring 3×3 fill + exit podium | survival source | `end_portal_frame` wave, dragon fight, strongholds |
| 7 | Credits gate + ridden-entity rules + dragon/wither exceptions | parity detail | credits/game-state flag, entity flags |
| 8 | Generic entity transfer (items, falling blocks, mobs) | parity detail | entity store dimension migration |
| 9 | TNT-on-portal blast shielding | parity detail | explosion ray model verification |
| 10 | `instrument` harp (default) | data | shared note-block field (default = no-op once field exists) |
| 11 | Enderman-held rendering | visual detail | enderman entity + held-block render |

## 4. Dependency-ordered plan

1. **Dimension foundation (shared with nether_portal):** dimension id
   on world/save, per-dimension world instances, entity migration
   between stores preserving velocity/fall distance, respawn-point
   state. This is the wave; the block row is its last step, not its
   first.
2. **Entity-contact seam:** per-tick AABB-vs-cell scan in the
   composition root emitting contact intents behaviour can consume;
   end_portal as proving case (instant, stateless), then pressure
   plates/tripwire/nether delay ride the same seam.
3. **Row:** 1 state, `BlockShape::Empty` collision, props blast
   3,600,000 / map 29 / stone sound / push Block / drop None /
   spawn_surface false / flammability 0, emission 15, opacity 0,
   hardness −1, **no item row** (pin a test that `/give end_portal`
   does *not* resolve, matching Java). Pin every clone trap in §1.1.
4. **Starfield render:** special-render flag on the def, mesher emits
   the 3/4-height plane into a dedicated pass, WGSL layered-starfield
   with view parallax; share the pass with `end_gateway`. Interim
   static tile only if labelled approximation with owner sign-off.
5. **Teleport logic in `zc-behavior`/composition root:** direction by
   current dimension, End arrival recreates 5×5 obsidian platform at
   (100, 48, 0) and places entity at (100, 49, 0) facing west,
   Overworld arrival respawn/world-spawn split, dragon/wither
   exceptions, credits gate when game-state exists.
6. **Creation paths:** frame activation fill (with the frame wave),
   exit podium on dragon defeat (with the dragon), command placement
   via existing `/setblock` once the state exists.
7. **Pins:** contact teleports same tick; velocity/fall preserved;
   single block works; frame removal leaves portal functional;
   Creative break does not cascade; piston push/pull refused; TNT on
   portal destroys nothing; item/falling-block transfer; emission 15
   lights neighbours while light passes through.

## 5. Owner questions

- Land the inert row early (invisible glowing air, or labelled static
  star tile) for Creative building, or hold until dimension travel +
  starfield land together? (Recommendation: hold — same call as the
  frame and nether portal; the row is XS whenever the wave comes.)
- Starfield exactness: full layered-parallax shader at first landing,
  or labelled static approximation until the gateway wave forces the
  real pass?
- `--` criteria: recommended held until contact teleport + both
  arrival rules + starfield + at least one creation path land;
  credits gate and enderman-held render as named deferrals.
- Queue order vs nether portal: end_portal's teleport is simpler
  (fixed destinations, no search/pairing) but needs the End + dragon
  chain for survival meaning; nether needs fire/ignition but its
  dimension is progression-earlier. Which dimension wave goes first?

## 6. Uncertainties flagged, not invented

Top-surface height 3/4 (Wiki verify flag), obsidian platform exact
coordinates/facing, TNT-shielding mechanism, debug-world destination
quirk, and whether explosion rays treat the cell as full 3,600,000
resistance or special-case it are marked `[verify]` above against
Mojang data/decompiled behaviour before implementation.
