# nether_portal — deep analysis and exact-parity plan

Status: studied; **absent entirely** from ZaCraftntion (no states, item,
tile, behaviour, or generation; `grep -rni portal crates/` finds only
unrelated words). Java Edition is the target unless stated. No ids are
claimed here; allocation is the parent's to serialise.

Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json` /
`items.json` (local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Nether Portal" and "Nether Portal (block)" (accessed 2026-12-26),
Faithful sparse clones `~/workspace/faithful-ref/f32|f64`, and the
current ZaCraftntion code cited inline.

## 0. Verdict in one paragraph

This is not a block row, it is a dimension-travel system wearing a
block's clothes. The row itself is tiny — **2 states** (`axis` x/z),
hardness −1, blast 0, emission 11, no item in Java, no collision, one
animated Faithful tile — but its identity is everything around it: an
obsidian-frame pattern solver (interior 2–21 × 3–21), ignition by fire
placed last inside the frame, same-tick invalidation when any frame or
portal cell changes, entity contact detection with an 80-tick player
delay (instant for other entities), an 8:1 coordinate conversion, a
portal search (radius 128 Overworld / 16 Nether) with forced creation
of a 4×5 portal when none exists, and a whole second dimension with
its own terrain, height, lighting rules, and save section. None of
that exists here: one world, no fire block, no flint and steel, no
use-on-block seam, behaviour cannot see entities, neighbour updates
are schedule-only, and the save format has no dimension field.
Landing two inert purple states would fake parity in exactly the way
the dispenser/chest/end-portal-frame analyses warned against, and
worse, it would be a *visible* fake — a player can build the frame
today (obsidian exists, state 35) and would reasonably expect it to
light. Allocation when it lands: **2 states, 0 items, 1 Faithful tile**
(animated strip, see §1.3), as the last step of the dimension wave,
not before it.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:nether_portal`, **block only — no item form in Java** (cannot be `/give`n, cannot be pick-blocked) | data (absent from 26.1 `items.json`) + Wiki |
| Block states | **2**: `axis` ∈ {x, z} (the horizontal axis the portal plane runs along; never y — portals are always vertical) | data (block 295, states 7017–7018 in 26.1; block 294, 6816–6817 in 1.21.11; identical both versions) |
| Default state | axis=x | data `defaultState` = min state |
| Hardness | **−1** (unbreakable by tools, like bedrock/water; Creative break only) | data + Wiki |
| Blast resistance | **0** (any explosion destroys it — the opposite pole from obsidian's 1200; clone trap) | data + Wiki |
| Diggable / tool / drop | no / none / **no drop ever** | data (`diggable: false`, `drops: []`) |
| Luminous | **emission 11** (dimmer than a torch's 14) | data `emitLight: 11` + Wiki |
| Light filtering | `filterLight = 0`, transparent | data |
| Collision | **none** (`boundingBox: "empty"`); entities walk/fall through; no suffocation | data + Wiki |
| Shape / outline | thin vertical slab filling the cell in the axis direction [verify exact outline box against Mojang model; commonly 0–1 along axis, centred thin across] | Wiki model |
| Map colour | **0 NONE** (invisible on maps) | Wiki |
| Note-block instrument | Default (Harp) | Wiki (no `instrument` field here yet — shared gap) |
| Sound type | `glass` for break/place/hit, plus dedicated `block.portal.ambient` (random, vol 0.5, pitch 0.8–1.2, range 10), `block.portal.trigger` on entry, `block.portal.travel` after teleport | Wiki |
| Push reaction | **cannot be pushed or pulled by pistons** (BLOCK-class; a piston also cannot push another block *through* it) | Wiki |
| Flammable / catches from lava | no / no | Wiki |
| Replaceable | by fluids: placing a water or lava source in the cell replaces it (also via dispenser); that deactivates the whole portal | Wiki |
| Block tags | `portals`, `hoglin_repellents` (active portals repel hoglins) | Wiki |
| Renewable | yes (relightable; also an obsidian farm via forced creation) | Wiki |
| Friction | default 0.6 (irrelevant, no collision) | no special value |
| Particles | purple portal particles, same family as enderman/ender chest | Wiki |

Two data traps: (a) hardness −1 with blast 0 — copying obsidian
(50/1200) or bedrock (−1/3,600,000) both invert one axis; (b) the
dump's `stackSize: 64` is a dump artefact — Java has no item at all,
so no item row, no inventory entry, no `/give` resolution. A
`block_item(...)` row here would be invented content.

### 1.2 The frame and ignition (the actual block behaviour)

- Frame: vertical rectangle of **obsidian only** (crying obsidian,
  state 830 here, is *not* valid frame material — clone trap),
  outer 4×5 minimum to 23×23 maximum, i.e. interior **2–21 wide ×
  3–21 tall**. The four corners are not required; game-created
  portals always include them. Adjacent portals may share obsidian.
  Horizontal frames never activate.
- Ignition: **fire placed inside the frame, last**. Any fire source:
  flint and steel, fire charge, fireball/small-fireball impact,
  lightning, fire spreading to adjacent flammable material. A fire
  already burning in an incomplete frame does **not** activate the
  portal when the last obsidian is placed — activation is triggered
  by the fire-placement event scanning for a valid frame, not by
  frame completion. On ignition every interior cell becomes
  `nether_portal` with `axis` along the frame plane, one of them
  replacing the fire itself.
- Only Overworld and Nether frames can be lit; not the End. (A
  command-placed portal block in the End still teleports, to the
  Nether in Java — an edge case to pin, not design around.)
- Stability: portal blocks stably exist **only** inside a valid
  frame. On any neighbour update, a portal cell that no longer
  detects a complete frame is destroyed, and the destruction
  cascades — removing one frame obsidian, exploding one portal cell,
  or flooding one cell with water/lava deactivates the *entire*
  portal in the same update chain. Standalone command-placed portal
  blocks survive only until their first update.
- Ruined portals (structure generation) and forced creation (§1.3)
  are the other two sources; both need systems that do not exist
  here (structures, dimensions).

### 1.3 Travel semantics

- Player: stand inside portal blocks for **80 ticks** (4 s) in
  Survival, **1 tick** (effectively instant; gamerule-configurable
  `players_nether_portal_default_delay` /
  `players_nether_portal_creative_delay`) in Creative. Stepping out
  aborts (timer decays). While inside, inventory/GUI interaction is
  blocked and the screen shows the portal overlay/nausea-style warp.
- Other entities (mobs, item drops, falling blocks, boats/minecarts
  with passengers, ridden mounts): teleport **instantly** on contact.
  Exclusions (Java): wither and ender dragon never travel. Cooldown
  after arrival: **300 ticks** (15 s) for most entities, **10 ticks**
  for minecarts/boats; an entity ridden by a player travels instantly
  with no cooldown. The cooldown only counts down while *not*
  touching a portal.
- Coordinate conversion: Overworld (X, Y, Z) ↔ Nether
  (floor(X/8), Y, floor(Z/8)) and back (X×8, Y, Z×8); Y is not
  scaled. Floor is toward −∞ (Java `floor`), so negatives round away
  from zero — a truncation bug here mislinks every negative-coordinate
  portal by one Nether block (eight Overworld blocks).
- Destination search: nearest existing portal point-of-interest
  within radius **128** (Overworld) / **16** (Nether) horizontally,
  full height, chosen by Euclidean distance including Y. Exit
  position inside the destination portal is computed by proportional
  mapping of the entity's offset within the source portal rectangle
  (hitbox-subtracted); a destination portal at 90° rotates yaw and
  velocity 90° clockwise (Java quirk, round trip = 180°).
- Forced creation: if no portal is in range, the game searches
  within 16 blocks horizontally (any Y) for a 3×4 buildable base
  with 4 air above, then a 1×4 fallback, then forces a portal at the
  target with Y clamped to 70..(height−10) on a 2×3 obsidian
  platform, overwriting whatever is there. Created portal is always
  4×5 with corners, axis matching the source's long axis.
- Side effects: destination chunk is force-loaded (entity-ticking)
  for 15 s, refreshed per transit — the vanilla chunk-loader.
  Zombified piglins can spawn on the bottom frame in the Overworld
  on random tick (difficulty-scaled, full 300-tick cooldown). Hoglins
  are repelled by active portals.

### 1.4 Texture

Faithful tile `nether_portal.png` verified in both packs
(`f32` 32×1024, `f64` 64×2048) with `.mcmeta`
`{"animation": {}}` — a **32-frame animated strip**, default frame
time. Cropping to the first frame (the standing cubes2.py rule for
prismarine/magma/sculk) would freeze the vortex; this block's
identity is motion, so it is a named customer of the animated-texture
shader work, not of the crop rule. Rendering is translucent, not
cutout: the tile is a semi-transparent swirl, and the model is a thin
plane, not a cube — meshing it as a full cube (or as the stretched
inset-box fake class used for torch/lever) would look wrong from
every angle and block the view through the frame.

## 2. Current ZaCraftntion behaviour

- **Absent.** No states, no item, no tile in either bundled pack, no
  behaviour arm, no generation. Obsidian exists (state 35, formed by
  water meeting a lava source; 50/1200 row at
  `crates/zc-registry/src/builtin.rs:2165`), crying obsidian exists
  (830, emission 10) — so a player can already build a correct frame
  and nothing will ever light it.
- **No fire block, no flint and steel, no fire charge** — the entire
  ignition input side is missing (fire analysis already records the
  512-state fire family and scheduled engine as absent).
- **No dimensions.** One `World`, height −64..191, no dimension id on
  world/save/entities; `ZCSAVE01` has no dimension or player section.
  There is nowhere to teleport *to*.
- **Behaviour cannot see entities.** The entity-contact seam is the
  shared blocker already recorded for pressure plates, big dripleaf,
  sculk shrieker, campfire, magma; portal contact is its hardest
  customer because it must fire for item drops and falling blocks
  too, not just mobs/player.
- **Neighbour updates are schedule-only**
  (`crates/zc-behavior/src/lib.rs:677` `neighbor_changed` enqueues;
  delay-1 cleanup is observable-wrong). Portal invalidation is a
  same-tick cascade across up to 21×21 = 441 cells; with delay-1 it
  would visibly dissolve cell by cell and could leave a half-portal
  teleporting for a tick.
- **No use-on-block seam** (`try_place` in
  `crates/zc-sim/src/interaction.rs:70` is one cell, sneak-blind,
  lever hard-coded) — flint-and-steel ignition has no producer even
  if the item existed.
- **Shapes**: Empty/FullCube/SlabBottom/SlabTop/NonFull/Cross only;
  no thin-plane shape, no translucent plane meshing, no animated
  tiles (atlas is static; animated strips are cropped at import).
- What *is* ready: emission/opacity rows and lighting propagation
  (11/0 is a plain row), push-reaction field (`PushReaction`,
  `crates/zc-registry/src/lib.rs:187`), replaceable flag
  (`lib.rs:271`, consumed at `interaction.rs:154`), random-tick host
  with seeded RNG (for the piglin spawn arm), scheduled-tick queue
  (for the 80-tick player delay, if the contact producer existed),
  and deterministic sim/replay discipline to pin travel against.

## 3. Gap table

| # | Gap | Severity | Shared with |
|---|---|---|---|
| 1 | No Nether dimension (terrain, height 0..127 vs our −64..191, no sky light, lava seas, save section, per-dimension entities) | identity | end_portal, respawn anchor, lodestone compass |
| 2 | No fire block / flint and steel / fire charge / use-on-block seam → no ignition producer | identity | fire family, campfire, TNT prime |
| 3 | No frame pattern solver (interior 2–21×3–21, corners optional, obsidian-only, axis from plane) | identity | end portal frame pattern, multiblock generally |
| 4 | No entity-contact seam (player/mob/item/falling-block/vehicle) + per-entity portal timer & cooldown state | identity | pressure plates, dripleaf, shrieker |
| 5 | No immediate neighbour-update/edit-application seam → invalidation cascade cannot be same-tick | high | sponge, dispenser, beds, rails, observer |
| 6 | No portal search/creation (POI index, 128/16 radius, forced 4×5 + platform, exit-offset mapping, yaw rotation quirk) | high | structures, POI/villager jobs |
| 7 | No thin-plane translucent animated model (shape, meshing, 32-frame strip, overlay warp, particles, ambient sound) | medium | multi-box models, animated textures, particles, audio |
| 8 | No gamerules (portal delays), no chunk force-loading (no chunk streaming at all yet), no difficulty (piglin spawn rates) | medium | gamerule system, streaming |
| 9 | Static row itself (2 states, −1/0, emission 11, map 0, glass sound, push Block, replaceable-by-fluid, no item/drop) | trivial once 1–6 land | — |

## 4. Dependency-ordered plan

1. **Dimension seam first (owner decision, architecture).** World
   gains a dimension id; composition root owns Overworld + Nether
   worlds; save v2 carries dimension + player position/dimension;
   entities carry dimension. Nether terrain (height, ceiling,
   lava sea level, no sky light, ultrawarm lava delay 10, water
   evaporation) is its own wave — do not fake it with an Overworld
   clone. This is the single largest item and gates everything below.
2. **Fire + ignition inputs.** Fire block family and flint and steel
   via the use-on-block seam (sneak-bypass included); fire-placement
   event exposed to behaviour so the frame solver can hook it.
   Pin: fire last, incomplete-frame fire does not retro-activate.
3. **Frame solver in zc-behavior** (pure function over a world
   snapshot): given a fire cell, scan both vertical planes for an
   obsidian rectangle, interior 2–21×3–21, corners unchecked,
   crying obsidian rejected; on success emit edits filling the
   interior with the axis-correct portal state. Unit-pin min/max,
   shared-wall double portals, cornerless, and L-shaped rejection.
4. **Portal row + model.** 2 states, −1/0, emission 11, opacity 0,
   map 0, glass sound, push Block, replaceable-by-fluid only,
   no item, no drop, spawn_surface false. Thin-plane shape added to
   meshing+physics together (no collision, outline only), translucent
   pass, animated tile via the shader-time work — first frame crop
   only as a named interim, never silently.
5. **Immediate invalidation.** On the immediate-update seam: any
   neighbour change revalidates the frame; failure destroys the
   connected portal rectangle in the same tick. Pin explosion
   (blast 0), fluid replacement, frame removal, piston-adjacent
   update destroying a standalone command-placed cell.
6. **Entity contact + travel.** Entity-standing/contact seam
   generalised to AABB-overlap with portal cells; per-entity
   `portal_timer`/`portal_cooldown` (300 / 10 vehicles / player
   delay 80, Creative 1, gamerule-backed); exclusions wither/dragon;
   ridden-by-player instant/no-cooldown. Coordinate conversion with
   floor semantics pinned at negatives.
7. **Search + forced creation.** Portal POI index per dimension
   (maintained on ignition/invalidation, persisted in save v2);
   nearest-within-radius selection incl. Y; exit-offset proportional
   mapping + 90° yaw quirk; forced-creation search ladder
   (3×4+4air → 1×4 → clamped platform) overwriting blocks.
8. **Ambience and side effects.** Ambient/trigger/travel sounds
   (original/licensed only — Mojang samples must not be bundled,
   same rule as note block), purple particles, screen overlay,
   GUI-block while inside, zombified-piglin random-tick spawn
   (needs the mob + difficulty), hoglin repulsion (needs hoglin),
   chunk force-load ticket (needs streaming).
9. **Ruined portals** with structures; obsidian-farm renewability
   falls out of step 7 for free and should be pinned, not prevented.

## 5. Owner questions

- Dimension wave timing vs registration-first programme (Marwan,
  2026-12-26: «لا كمل بعدين» — systems later). This block is the
  flagship system; confirm it waits for the systems phase and does
  not get an inert row now. Recommendation: **hold entirely** — an
  inert purple plane inside a buildable frame is a visible fake.
- Nether height/terrain scope for v1 of the dimension (full
  0..127 with ceiling and lava seas, or a reduced slice first)?
- `--` criteria: recommend held until ignition + invalidation +
  travel + search/creation pins pass end-to-end (build 4×5, light,
  wait 80 ticks, arrive in a created portal, return, break frame,
  portal dies same-tick); ambience/piglin/chunk-loader as named
  deferrals after that.
- Animated-texture interim: frozen first frame acceptable for the
  dimension wave's first landing, or wait for shader-time animation?

## 6. Uncertainty

- Exact outline/selection box dimensions of the portal plane
  [verify against Mojang model data].
- Zombified-piglin spawn probability per random tick (Wiki flags
  "more information needed"; difficulty ratios 1:2:3 Easy:Normal:Hard
  are stated, base rate is not).
- Forced-creation "buildable" predicate details and Y-clamp bounds
  under our 191 ceiling (Minecraft clamps to height−10; our
  Overworld height differs, so the constant must be re-derived, not
  copied).
- Creative delay: Wiki structure page says 1 tick, block page says
  "no wait"; gamerule default [verify in 26.1 data] before pinning.
