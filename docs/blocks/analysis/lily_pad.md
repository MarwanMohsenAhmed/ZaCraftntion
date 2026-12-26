# lily_pad — deep analysis and exact-parity plan

Block: `minecraft:lily_pad` → proposed `zc:lily_pad`. Analysed against
the current tree (registry 926 states at analysis time; concurrent work
not counted). Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local
dumps (read directly), Minecraft Wiki `Lily Pad` (placement, breaking,
composting, sounds, tint colours). Conflict order: official >
structured dump > Wiki. No ids are claimed here; allocation is the
parent's to serialise.

## 0. Verdict in one paragraph

Lily pad is absent entirely — no state, item, or tile (only the
unrelated `lily_of_the_valley` flower exists) — and it is a
**water-surface platform**, not a thin carpet clone: **1 state, no
properties**, hardness/blast **0/0**, instant-break with anything,
self-drop, stack 64, filterLight **0**, map colour **7 PLANT**, not
flammable, and a collision/outline box of full footprint ×
**1.5/16 tall** `[verify Mojang model]` that entities genuinely stand
on. Its identity is the placement/support contract: it lives in the
cell **above** water (or ice / frosted ice / a waterlogged block),
is placed by aiming at the water itself through a special item path
(`PlaceOnWaterBlockItem` in Java), pops with its drop when the support
stops qualifying or water flows onto it, breaks on boat collision, and
renders as a single cutout plane tinted by biome foliage colour
(fixed `#208030` in-world, `#71c35c` in inventory) rotated in
90° steps by a deterministic position hash. The row itself is cheap
(1 state / 1 item / 1 Faithful tile, verified in both packs); the work
is four seams the engine has not made: (1) aiming-at-fluid placement
(the raycast currently cannot target water at all, so the canonical
gesture is inexpressible), (2) a support predicate keyed on the fluid
*below* plus ice/waterlogged, with pop-on-loss (ground-plant pop
exists but is soil-keyed and delay-scheduled), (3) the 1.5/16 box in
**both** duplicated extents tables with `has_collision = true` (the
carpet row landed `has_collision = false`, so cloning it makes the pad
non-standable — the exact inverse of its purpose), and (4) position-
hash UV rotation, which the mesher cannot do (no per-position rotation
anywhere; glazed terracotta is blocked on the same axis). `--` held
until placement-on-water + support pop + standable box + tint land;
boat break, fishing loot, wandering-trader trade, compost 65%, and
swamp generation are named deferrals behind absent systems.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified, identical in 26.1 (block 374, item 424, state 8920) and
1.21.11 (block 373, item 423, state 8719): single state, **no block
properties** (no facing/waterlogged/age — rotation is render-only,
§1.3), hardness **0**, resistance **0**, stack **64**, diggable,
transparent, emitLight **0**, filterLight **0**, self-drop.

Wiki infobox: renewable yes, tool any, blast 0, hardness 0, not
luminous, transparent yes, **flammable no, does not catch fire from
lava**, map colour **7 PLANT**, note-block instrument default
(**harp** — record when the `instrument` field lands; do not derive
from sound group). Breaking time 0.05 s with anything (the hardness-0
floor). Sound type is its own `lily_pad` group in Java (place sounds
dedicated `block.lily_pad.place`; break/hit/step/fall borrow
big-dripleaf) — no equivalent `SoundGroup` variant exists here;
`Grass` is the honest interim, dedicated group deferred with audio.

Clone traps pinned:

- **Not flammable** (0/0) despite being a plant. Cloning the
  small-flower arm (ignite 60 / burn 100) or ground-plant arm makes it
  burn; Minecraft lily pads do not.
- **Not `#replaceable`.** Water flowing onto it breaks it with a drop
  (§1.4); that is a wash-away, not replaceability — a player cannot
  place a block *into* the pad's cell by targeting through it the way
  they can into short grass. `replaceable = false`.
- **Push reaction Destroy** `[verify]` — plant-class; a piston pushing
  into/through it destroys it (with drop behaviour per piston rules),
  it is never pushed as a solid. Pin at implementation against the
  plant family; do not default to Normal.
- **No spawn surface**: mobs cannot spawn on lily pads, despite the
  box being standable. `spawn_surface = false` explicitly — the
  schema default (`has_collision && FullCube`) already yields false
  for `NonFull`, but pin it, because a future "standable ⇒ spawnable"
  refactor would silently break spawn-proofing, a real survival use.
- **Friction 0.6** (default); no slipperiness despite floating on
  water. Record only; friction is unconsumed engine-wide.
- **Compost 65%** chance to raise a composter level. No
  `compost_chance` field on items yet (leaves descriptor carries one
  block-side); record 65 for the composter wave.
- It is the **only solid block that does not prevent fishing treasure**
  from nearby water — a fishing-system note, no row field.

### 1.2 Shape, collision, light

- Outline/collision: full footprint × **1.5/16** tall
  (`[0,0,0]–[1, 1.5/16, 1]`) `[verify Mojang model]` — slightly
  thicker than carpet's 1/16, which is why a player standing on a pad
  floats visibly above the water surface (water renders at 14/16 of
  its cell; the pad cell sits above it, box base at the cell floor).
  Entities stand on it, jump from it, and can place blocks on top of
  it (the placed block hovers by the missing 14.5/16 — Wiki-noted,
  correct behaviour, not a bug to fix).
- The **visual model is a single horizontal plane** at ~0.75/16 with
  the cutout pad texture, not a textured box: sides/bottom are not
  drawn. Rendering it as a 1.5/16 box with the tile on all faces (the
  carpet treatment) stretches the pad texture down the sides and shows
  a green slab edge from water level — visibly wrong at eye level
  while swimming. Correct render needs either a top-face-only quad
  (multi-box/custom-model seam) or an accepted interim box with the
  deviation named. This is the lever/candle fake class; do not claim
  parity for the box.
- **filterLight 0 / opacity 0**: light passes through fully; a pad
  over glowstone-in-water keeps the light. `sight_opaque = false`.
  Non-conductive (opacity-derived conduction gives this free; pin
  anyway).
- **Tint**: the Faithful tile is greyscale (verified: opaque pixels
  are neutral grey, ~48% fully transparent in f32, ~51% in f64 —
  genuine cutout alpha, single frame, no `.mcmeta` animation). In
  world it is tinted by **biome foliage colour**, presented fixed at
  `#208030` for plains-like biomes; inventory/held/dropped item uses
  `#71c35c`. Our tint channels: `Foliage` (plains `#77AB2F`) is the
  closest existing channel but is **not** `#208030` — lily pads in
  Minecraft do not use the standard foliage colormap value; they use
  a fixed darker green in-world. Options: a dedicated fixed tint
  (like spruce/birch leaves channels) for the block and the lighter
  value for the item sprite, or accept Foliage-channel deviation
  named. Per-biome variation is already deferred engine-wide; the
  fixed-value mismatch is not — decide at implementation, do not
  silently ship `#77AB2F` pads. Item tint has no home at all yet
  (item sprites are block tiles); record `#71c35c`.

### 1.3 Position-hash rotation

The pad's notch direction is **deterministic from block position**,
unaffected by player facing, and replacing the pad at the same
position keeps the direction: Java rotates the model in 90° steps by
a hash of (x, z) `[verify exact hash constants against Mojang model/
code before implementing]`. There is no facing state — allocating
4 rotation states would be a parity bug (save format, `/setblock`
semantics, piston behaviour all differ). The mesher currently has no
per-position UV rotation (glazed terracotta, lying-log UVs blocked on
the same capability). Interim: unrotated everywhere is a visible
deviation (all notches aligned — obvious in a swamp), named, not
hidden. When UV rotation lands, lily pad + glazed terracotta + logs
share it; the hash must be Mojang's, not invented, or generated
swamps will differ pad-for-pad.

### 1.4 Placement and support — the identity contract

- **Support**: the cell below must be **water** (source or flowing?
  `[verify]` — placement targets the water surface; survival check
  reads the fluid below), **ice**, **frosted ice**, or a
  **waterlogged block** (including top-half slabs) in Java. The pad
  occupies the cell *above*; it is not waterlogged itself and holds
  no fluid.
- **Placement gesture is special**: the item is a
  `PlaceOnWaterBlockItem` — the player aims **at the water block**
  (any face of a supporting block redirects to its top, per Wiki:
  targeting sides/bottom of a support places on top; targeting a side
  face of a *neighbour* that would result in a pad above water does
  **not** work). This is not ordinary face-adjacent placement.
  Adventure-mode placement on water is a known Java bug — do not
  reproduce bugs; note only.
- **Support loss pops it with its drop**: remove/drain/freeze-change
  the water below, break the ice, un-waterlog the slab → pad breaks
  and drops itself. **Water flowing onto the pad** (into its cell
  from the side/above) likewise breaks it with drop. Placing a normal
  block against its **bottom** face breaks the pad (drop) and leaves
  the placed block — an interaction-order quirk worth a pin test when
  placement contexts exist.
- **Boat collision breaks it** (drop). No boats exist; record for the
  vehicle wave. Entities standing/walking do not break it; falling
  onto it is ordinary landing on a 1.5/16 platform (fall damage
  normal — no cushion; do not clone hay/bed).
- **Frogs** prefer/sit on lily pads; no frogs exist. Record for the
  mob wave.
- **Sources**: natural generation on swamp + mangrove-swamp water
  (and woodland-mansion wheat rooms, swamp abandoned camps), fishing
  treasure **1.7%** per catch, wandering trader **5 for 1 emerald**
  (6% offer chance). No swamp biome, fishing, or trader exists here;
  until then the pad is creative-only, which must be stated, not
  papered over with an invented recipe (there is none).

## 2. Current ZaCraftntion behaviour

Absent. `grep lily` finds only `lily_of_the_valley` (state 640, cross
flower). No state, item row, tile, or behaviour mentions `lily_pad`;
BLOCK-LIST line 393 unmarked. What exists that it would build on:

- **Registry** (`crates/zc-registry/src/builtin.rs`): `carpet_def`
  (1/16 `NonFull`, opacity 0, **`has_collision = false`** — itself a
  deviation from Minecraft carpet), `sapling_def`/`plant_def` (Cross,
  no collision), ground-plant/flower props arms (map 7, Grass sound,
  Destroy push, spawn false — but flammability 60/100, wrong here).
  `apply_minecraft_props` defaults: `sight_opaque = opacity == 15`,
  `spawn_surface = has_collision && FullCube`, drop = own key — all
  correct for the pad by default. Ice exists (state 826); frosted ice
  does not; waterlogged states do not exist anywhere.
- **Meshing** (`crates/zc-meshing/src/mesher.rs`): `non_full_extents`
  is a hand-keyed match (torch/lantern/lever/wire/farmland/carpet
  range 776–791, fallback centred 8/16 cube). A new `NonFull` pad
  without an arm renders as the fallback cube — the farmland-drift
  class. No top-face-only quad, no per-position UV rotation.
  `tint_for_face` (`tiles.rs`) has Grass/Foliage/Water/spruce/birch
  channels; no fixed `#208030` channel.
- **Physics** (`crates/zc-physics/src/shapes.rs`): `non_full_shape`
  duplicates the extents table by hand; `collision_shape` returns
  `None` when `has_collision == false` regardless of extents — so the
  pad needs `has_collision = true` **and** arms in both tables, or it
  renders thin and is fallen through (or collides as the 8/16
  fallback). Raycast targeting uses the same shape table — a 1.5/16
  target box is correct and targetable.
- **Placement** (`crates/zc-sim/src/interaction.rs`): `try_place`
  raycasts to a **targetable** block (`is_targetable` excludes fluids
  — water cannot be aimed at), places face-adjacent into a
  `replaceable` cell, with hand-coded support gates for saplings/
  ground plants/wheat. There is no clicked-fluid context, no
  place-on-water item path, no support-redirect (side/bottom → top).
  The canonical lily-pad gesture is inexpressible today; face-adjacent
  placement from a neighbouring block above water would half-work and
  must not be mistaken for parity (Minecraft refuses exactly that).
- **Behaviour** (`crates/zc-behavior/src/lib.rs`): `step_ground_plant`
  pops soil-keyed plants (states 621–642) when support vanishes, via
  scheduled neighbour updates (delay ≥ 1, not same-tick). No
  fluid-below support predicate, no wash-away (fluid module never
  breaks non-replaceable occupants with drops — recorded gap for
  torches/plants generally), no boat/entity-contact seam.
- **Terrain**: biomes are Ocean/Plains/Forest/Desert/RockyHills — no
  swamp/mangrove, no surface-water decoration pass for pads.
- **Items**: no compost-chance field, no fishing/trader systems;
  block-item rows are one line each (`block_item("zc:…", …)`).

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion today | Severity |
|---|---|---|---|
| State/item/tile | 1 state, self-drop, stack 64, Faithful tile | absent entirely | blocker (row) |
| Hardness/blast/tool | 0/0, any tool, 0.05 s | — (flower arm would give flammability 60/100: wrong) | row trap |
| Box | full footprint × 1.5/16, standable | fallback 8/16 cube; carpet clone = no collision | identity |
| Model | single cutout plane ~0.75/16, hash-rotated 90° steps | box-only meshing, no UV rotation | visual identity |
| Tint | fixed `#208030` world / `#71c35c` item, greyscale tile | Foliage channel `#77AB2F` only; no item tint | visual |
| Light | filterLight 0, opacity 0, non-conductive | defaults correct once row lands | pin test |
| Placement | aim at water/ice/waterlogged, redirect to top | fluids untargetable; face-adjacent only | identity blocker |
| Support | water/ice/frosted/waterlogged below; pop+drop on loss | soil-keyed pop only, scheduled delay | identity |
| Wash-away | water flowing onto pad breaks it + drop | no wash-away for any block | shared seam |
| Boat break / frog perch | yes / yes | no boats, no frogs | deferred systems |
| Sources | swamp gen, fishing 1.7%, trader 5/emerald | no swamp/fishing/trader; creative-only | deferred, state it |
| Compost | 65% | no field/system | deferred |
| Sound/instrument | own group (dripleaf borrow), harp | Grass interim; no instrument field | deferred |
| Spawn | never on pad | default false for NonFull; pin it | pin test |

## 4. Exact-parity plan (dependency order)

1. **Row + item + tile** (`zc-registry`, `zc-items`, `zc-meshing`
   tiles, both Faithful packs): append 1 state `zc:lily_pad`,
   `NonFull`, **`has_collision = true`**, opacity 0, emission 0,
   face occlusion NONE, `RenderLayer::Cutout`, hardness 0, tool None.
   Props arm explicit (never clone flower/ground-plant arms):
   blast 0, map 7, sound Grass (interim), ignite/burn **0/0**,
   push Destroy `[verify]`, spawn_surface false, replaceable false,
   drop self, friction 0.6. Copy `lily_pad.png` (single frame,
   verified f32 32×32 / f64 64×64, greyscale cutout) into both packs
   + `pack.toml` rows. Item row `block_item`. Pin tests: row values,
   non-flammable, non-conductive, spawn false.
2. **Extents lockstep** (`zc-meshing::non_full_extents` +
   `zc-physics::non_full_shape`): add the pad arm
   `[0,0,0]–[1, 1.5/16, 1]` `[verify height]` to **both** tables in
   the same commit, with a cross-check test in the farmland/carpet
   style. Verify: stand on pad above water without sinking/swimming,
   jump off, raycast targets the thin box, block placed on top
   hovers (correct).
3. **Tint** (`zc-meshing` tiles/vertex): decide fixed `#208030`
   channel (preferred; spruce/birch precedent) vs named Foliage
   deviation. Item `#71c35c` recorded until item tint exists.
   Vega visual check over water (cutout over translucent sorting).
4. **Support predicate + pop** (`zc-behavior`): `lily_pad_can_survive`
   = below is water fluid (any level `[verify]`) or ice (826) or
   frosted ice (when it lands) or waterlogged (when waterlogging
   lands). Neighbour-update arm pops pad → air + drop item via the
   existing drops channel. Timing follows the shared immediate-update
   decision; delay-1 scheduled pop is the interim and must be named
   (draining water under a pad leaves it floating one tick).
   Pin tests: drain below → pop+drop; break ice below → pop; pad on
   stone never survives placement/generation.
5. **Place-on-water placement** (`zc-sim`): the real seam. Needs
   raycast to report fluid hits (or a fluid-aware placement query)
   when the held item is place-on-water class, redirect any face of a
   support to the cell above it, refuse the neighbour-side-face
   gesture, and refuse unsupported cells. Generalise as an item-class
   flag (frogspawn shares `PlaceOnWaterBlockItem`) rather than a
   lily-pad special case. Until this lands, **do not** enable
   face-adjacent placement as a substitute — creative `/setblock`
   only, stated plainly. Bottom-face placement quirk (placing under a
   pad breaks it) pinned here.
6. **Wash-away** (`zc-behavior` fluid): water flowing into the pad's
   cell breaks it + drop. Shared with torch/plant wash-away; land
   once, keyed by a `washed_away_by_fluid` prop or plant-class set —
   not a lily-pad one-off.
7. **Model plane + hash rotation** (custom-model/UV-rotation seam,
   shared with glazed terracotta/logs/candle): top-face-only quad at
   model height, 90° rotation from Mojang's position hash
   `[verify constants]`. Until then the 1.5/16 box is a named interim
   deviation.
8. **Deferred consumers**, each with its system: swamp/mangrove
   generation (biome wave), fishing treasure 1.7%, wandering-trader
   offer, composter 65% (needs `compost_chance`), boat collision
   break, frog perch AI, dedicated sound group + harp instrument,
   frosted-ice support (with frosted ice), waterlogged support (with
   waterlogging convention).

## 5. Architecture blockers / owner questions

- **Fluid-targeting placement context** (step 5) is the gating seam:
  raycast + `try_place` currently assume a solid hit block. Frogspawn
  needs the identical path — build once, item-class keyed. Queue
  position vs other placement contexts (clicked-face form selection
  for slabs/stairs/doors) is the owner's call.
- **UV rotation** (step 7) shared with glazed terracotta and lying
  logs; lily pad additionally needs *position-derived* rotation in
  the mesher (deterministic, no state). Mesher currently receives
  position — feasible, but it is a new input class; owner to confirm
  hash-rotation is in scope vs named deviation.
- **Fixed tint channel** vs Foliage deviation (step 3): one more
  channel is cheap (spruce/birch precedent) but channels are a finite
  uniform array — confirm before adding.
- **`--` criteria**: recommended held until steps 1–5 land (row,
  standable box, tint, support pop, place-on-water) with pin tests;
  wash-away (6) and plane/hash model (7) as named deferrals only if
  the owner accepts visual deviation at `--`. Creative-only sourcing
  until swamp/fishing/trader must be stated in the wave report either
  way.
- Verify list before implementing: exact box height (1.5/16), model
  plane height, position-hash constants, flowing-water support,
  push reaction Destroy, waterlogged-slab support details.
