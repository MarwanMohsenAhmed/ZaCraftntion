# detector_rail — deep analysis and exact-parity plan

Status: studied; absent entirely from `crates/` and bundled assets in the
working tree inspected 2026-12-25 (only the BLOCK-LIST entry exists). Java
Edition is the target unless stated. Sources: PrismarineJS minecraft-data
26.1 `blocks.json` / `items.json` / `recipes.json` (plain-text values),
Minecraft Wiki "Detector Rail" and "Rail" (read 2026-12-25), and the current
ZaCraftntion code cited inline. No ZaCraftntion state/tile/item ids are
claimed — allocation is the parent's serialised job; this file states counts
only (**24 states, 1 item, 2 tiles**), plus pulled-forward ingredients if the
recipe lands in the same wave.

## 0. Verdict in one paragraph

The detector rail is not a redstone cube that happens to be flat; it is the
intersection of four systems that do not exist yet: (1) the **shared rail
family** (support predicate, straight-only connection solver, neighbour
reorientation, inclined geometry, waterlogging), (2) **minecart entities**
with track movement and bounding-box contact, (3) a **redstone emission
model** that distinguishes ordinary signal 15 in every direction from
*direct/strong* power only into the supporting block below, and (4) the
**comparator analog channel** that reads the first-placed container cart's
fullness, including through an opaque block. The static row is trivial
(0.7/0.7, transparent, no collision, metal sound, drops itself by hand), and
both Faithful textures already exist in the local 32x/64x reference packs,
but landing an inert 24-state row before rails and carts would fake parity:
nothing could place it correctly, slope it, trigger it, or read it. Build
the rail foundation and a minimal minecart first, then detector activation
is a small, well-defined layer on top. Do not award `--` for a creative-only
inert row.

## 1. Minecraft spec

### 1.1 Identity and static properties

One block, **24 states** = `powered` {false, true} × `shape` {`north_south`,
`east_west`, `ascending_east`, `ascending_west`, `ascending_north`,
`ascending_south`} × `waterlogged` {false, true}. Default state:
`powered=false`, `shape=north_south`, `waterlogged=false`. There are **no
curved shapes**: detector, powered, and activator rails are straight-only;
corners and junctions require plain rail. `ascending_<dir>` rises toward
`<dir>` (e.g. `ascending_west` climbs from its east edge to its west edge).

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:detector_rail`, block + item, stack 64 | dump + Wiki |
| Block tags | `rails`, `prevent_mob_spawning_inside` | Wiki |
| Item tags | `rails` | Wiki |
| Hardness / blast resistance | 0.7 / 0.7 | dump + Wiki |
| Tool | pickaxe fastest, but **drops itself when destroyed by any means**, including by hand | Wiki |
| Transparent / light | transparent, `filterLight` 0, emission 0 | dump |
| Collision | **empty** — entities never collide with the rail itself | dump (`boundingBox: empty`) |
| Waterloggable | yes | Wiki |
| Flammable / lava ignition | no / no | Wiki |
| Map colour | 0 NONE | Wiki |
| Note-block instrument | default (harp) | Wiki |
| Sound | `metal` sound type (break/place volume 1.0 pitch 1.2, hit 0.25/0.75, step 0.5/1.5, fall 0.5/1.25) | Wiki |
| Piston | pushable **and** pullable (normal reaction); breaks and drops if the move leaves it unsupported | Wiki |

Breaking times (seconds, unenchanted, no status effects): hand 1.05, wooden
pickaxe 0.55, stone 0.3, copper 0.25, iron 0.2, diamond 0.15, netherite
0.15, golden 0.1. These reproduce from hardness 0.7 with the standard mining
formula, so no mining-code change is needed — only the row. Because the drop
is unconditional, the correct ZaCraftntion encoding is
`ToolTag::Pickaxe` (speed only), `tool_tier = ToolTier::None`,
`requires_correct_tool = false`. Encoding it like stone (pickaxe required)
would be a visible parity bug: players routinely recover rails by hand.

### 1.2 Obtaining

- **Crafting** (dump-verified shaped 3×3, needs a crafting table):

  ```text
  iron_ingot        .                 iron_ingot
  iron_ingot        stone_pressure_plate  iron_ingot
  iron_ingot        redstone          iron_ingot
  -> 6 detector_rail
  ```

  Six iron ingots in the side columns, stone pressure plate centre, redstone
  dust below centre. The pattern is symmetric, so mirroring is moot, but the
  exact 3×3 shape still matters once a grid UI exists; today's count-only
  recipe model (§2.4) can only record 6/1/1 + `needs_table`.
- **Generated loot**: mineshaft minecart chest, 1–4 at 27.1%. The current
  Wiki additionally lists a sulfur-cave mineshaft variant, 1–4 at 23%.
  `[verify]` which target version/biome set that second entry belongs to
  before implementing structure loot; do not silently bake a possibly-newer
  variant into a 26.1-targeted table.
- **Breaking / support loss / piston move / explosion**: drops itself as an
  item (explosion subject to the usual explosion loot decay). A waterlogged
  detector that breaks leaves its contained water source behind (shared
  waterlogging rule, §1.6).

### 1.3 Placement, support, and connection shape

- A detector rail sits **on top of** a block whose top face has a rim around
  the edge: any full block (including transparent full blocks such as glass,
  ice, glowstone, sea lantern), hopper, top slab, upside-down (top) stairs,
  top trapdoor, and similar. It cannot attach to a side or bottom face;
  attempting a side attachment may instead place it on top of the block
  below the destination space (e.g. clicking the side of a fence puts the
  rail on the ground beside the fence). `[verify]` the exact
  placement-context translation against decompiled `BaseRailBlock` before
  coding — the Wiki prose describes the outcome, not the algorithm.
- It can be placed **into a water source** on such a support and becomes
  `waterlogged=true` (§1.6).
- If the support stops qualifying, the rail breaks and drops on the block
  update — it does not float, fall as an entity, or wait for a random tick.
  Trapdoor special case, exactly as documented: updated while on an opened
  top trapdoor, the rail breaks and drops; placing a minecart on a detector
  over a closed unpowered trapdoor opens the trapdoor and breaks the rail;
  over a powered closed trapdoor the trapdoor stays closed, the rail stays,
  and the powered detector then holds the trapdoor powered itself, so the
  external source can be removed. (Trapdoors do not exist here yet; this is
  a recorded contract for the trapdoor wave, and a test for the support
  predicate's state-dependence.)
- **Connection shape** is computed from neighbouring rails of *any* type
  (plain, powered, detector, activator), on the same level and one block
  higher (a rail one block lower connects by making *that* rail ascend, or
  by this rail being the upper end of its slope):
  - Two adjacent rails on non-opposite sides, or three or more adjacent
    rails → `east_west`. The detector never curves to meet a corner; at a
    T or cross it simply runs east–west and the plain rails around it do
    the turning.
  - No adjacent rails → straight. The Detector Rail page says
    `north_south`; the Rail page says Java orients an isolated new rail
    along the **player's facing** since 1.15. These conflict.
    `[verify]` against decompiled placement code; the likely resolution is
    that the shared `BaseRailBlock` placement seeds the axis from the
    placer's horizontal facing and the connection solver then overrides it
    when neighbours exist, with the detector page describing the
    no-neighbour default state rather than placement. Do not hard-code
    north–south until this is pinned — it is player-visible on every
    isolated placement.
  - Adding a rail to the east or west flips an existing north–south
    detector to `east_west`, even if it already connects north/south:
    **existing neighbours reorient when a new rail is placed**, so placement
    is a multi-block edit, not a single-cell write.
  - If a connectable rail is one block higher, the detector slopes up toward
    it (`ascending_<dir>`); with several upward options the preference order
    is **west, east, south, north**.
  - Other configurations are reachable by placing/removing nearby rails in
    a particular order; the shape is therefore history-dependent state, not
    a pure function of the current neighbourhood. This is the strongest
    argument for porting the shared rail-state algorithm (Minecraft's
    `RailState`-style solver) once, with test vectors, instead of deriving
    detector-only heuristics from Wiki prose. Plain rail needs the same
    solver plus curves and redstone-flipped junction preference; detector /
    powered / activator are the straight-only restriction of it.

### 1.4 Geometry, targeting, and textures

- Flat rails visually float **1/16** above the support; the flat outline is
  **2/16** high: local targeting box `[0,0,0] .. [1, 2/16, 1]`.
- Ascending rails render as an inclined textured plane climbing one block
  across the cell toward the named direction. The ascending outline/hitbox
  is currently **half a block** high (Wiki history: 10/16 → ~2.5/16 → full
  block → half block in 1.11). `[verify]` the exact ascending AABB
  (footprint and y-range) and the exact model plane endpoints (whether the
  high edge reaches y = 1 or 1 + 1/16 into the cell above) from Mojang model
  data / decompiled shapes before pinning numbers; "half block high" is the
  only figure the Wiki currently states.
- Collision is empty in every shape (§1.1): players and mobs walk through
  the cell and stand on the support; only the outline is targetable.
- Two textures, selected by `powered`: `detector_rail.png` and
  `detector_rail_on.png`. Both exist in the local Faithful 32x and 64x
  reference packs; neither is bundled yet. Shape changes **UV orientation**
  (east–west is the north–south texture rotated 90°) and ascending shapes
  tilt the plane; there are no per-shape textures. The inventory/held item
  shows the flat unpowered texture.

### 1.5 Minecart contact, timing, and redstone output

- The detector becomes `powered=true` when **any part of any minecart's
  bounding box** contacts it — not when a cart centre enters the cell, and
  not for players, mobs, item drops, or any non-minecart entity. A cart
  straddling two detectors powers both. `[verify]` the exact detection
  volume (cell box vs. inflated search box, and how ascending shapes extend
  it upward) against decompiled `DetectorRailBlock`; implementing
  centre-in-cell or exact-cell intersection will produce off-by-a-fraction
  activation differences at track edges, which is precisely where detector
  timing is used.
- After becoming powered it rechecks every **20 game ticks** (10 redstone
  ticks) and depowers at the first check with no contacting cart. Signal
  duration is therefore always a multiple of 20 game ticks: a cart that
  crosses in 3 ticks still yields a 20-tick pulse; a cart parked for 25
  ticks yields 40. It does **not** depower the tick the cart leaves.
  Note: the Wiki's generic "Redstone components" page describes a different
  phase model (activates 1 tick after entry, duration a multiple of 10 game
  ticks, minimum 20). That conflicts with the Detector Rail page.
  `[verify]` activation phase and recheck scheduling against decompiled code
  or an in-game timing test before coding; whichever model wins, pin it
  with tick-exact tests (§4) because station/counter circuits depend on it.
  Chunk unload/reload and lag can stretch the pulse in Minecraft; our
  deterministic sim should define the loaded-chunk behaviour exactly and
  document the unloaded case (§2.3, save/load).
- While powered, output is strength **15**:
  - adjacent redstone dust (any side, including above/below) is set to 15;
  - adjacent repeaters facing away from the detector activate;
  - adjacent comparators facing away receive the analog container signal
    (§1.6), which may be 0 even while `powered=true`;
  - the **supporting block below is strongly (directly) powered** if
    conductive, so it relays onward to mechanisms and dust on its other
    faces — the classic "detector over hopper disables the hopper" and
    "detector on a block powers the lamp under the block" behaviours;
  - adjacent mechanism components in all six directions (pistons, lamps,
    powered rails, hoppers, trapdoors, …) activate.
- The detector is a **source, not a conductor**: external power applied to
  an unpowered detector does nothing (it does not relay, latch, or flip
  `powered`), and a powered detector does not strongly power its side or
  top neighbours — only the support below receives direct power. Side/top
  solids receive ordinary (weak) signal: mechanisms touching them can
  activate per the normal weak-power rules, but they do not relay onward
  to dust or mechanisms like a strongly powered block. Any model that
  treats "powered detector" as a generic
  strongly-powering cube, or as a conductor, is wrong in ways players can
  see.
- On every `powered` flip, neighbours **and the support's neighbourhood**
  must be woken (the support's other faces change relay state), and
  comparators that can read the detector — including through one opaque
  block — must receive a comparator update. `[verify]` the documented
  quirk that flat detector rails emit block/comparator updates up to
  taxicab distance 2 while ascending ones may not; record the outcome in
  the comparator wave rather than guessing here.
- Track behaviour is plain-rail behaviour: a cart entering from either end
  continues with slight velocity loss; entering from the side turns it
  east or south according to orientation, or slopes it downward on an
  ascending detector. The detector itself neither accelerates (powered
  rail) nor brakes/activates (activator rail) carts. Exact cart physics
  belongs to the minecart wave; the detector only requires contact,
  identity/kind, container fullness, and placement order from it.

### 1.6 Comparator analog output

- A comparator facing away from the detector outputs a level proportional
  to container fullness **only** for a minecart with chest (27 slots) or
  minecart with hopper (5 slots) on the rail. Every other cart — including
  a plain cart carrying a passenger — reads **0**. An empty container cart
  also reads 0 while the detector's ordinary output is still 15; the two
  channels are independent and must not be derived from each other.
- Standard container formula (recorded here so the entity/comparator design
  exposes the right data; owned by the comparator wave): empty → 0, else
  `floor(1 + 14 × average slot fullness)`, capped at 15, where a slot's
  fullness is `count / max_stack_size` of its item and empty slots count 0.
- With multiple carts contacting the detector, the comparator reads only
  the cart **placed first** — not the fullest, not the most recent arrival.
  Placement order is therefore entity data that must survive save/load and
  replay; "first in the entity store's iteration order" is only acceptable
  if that order is defined to be placement order and preserved.
- The comparator output refreshes when the comparator receives a block
  update; clocking the comparator samples fullness faster than the
  detector's 20-tick presence recheck. Fullness changes inside a parked
  cart (hopper feeding it) must therefore be readable without the detector
  flipping `powered`.
- A comparator can read through **one solid opaque block** between it and
  the detector, as with container blocks: detector → opaque block →
  comparator facing away still reports fullness.

### 1.7 Fluids, pistons, mobs, and miscellany

- **Waterlogging**: placed into a water source → `waterlogged=true`;
  contained water behaves as a source for flow/lava interaction per the
  shared waterlogging rules; breaking the rail leaves the water; piston
  push/pull typically strips the waterlogged state (short-pulse sticky
  spit-out is the documented exception). Flowing water does not sweep a
  modern (≥1.17) rail away. `[verify]` flowing-lava interaction and the
  exact light attenuation/rendering of the contained water under the shared
  waterlogging convention — neither is detector-specific and neither should
  be invented in this wave.
- **Pistons**: normal push reaction; pushed/pulled onto a valid support it
  survives (shape re-solved against new neighbours `[verify]`), moved to
  an unsupported cell it breaks and drops. It counts toward the 12-block
  push limit like any normal block.
- **Mobs**: most mobs avoid pathing across rails but can be pushed onto
  them; spiders, cave spiders, and wardens walk across freely; jumping /
  flopping / teleporting mobs can end up on rails. `prevent_mob_spawning_inside`
  means the rail cell itself is not a valid spawn cell. Pathfinding cost is
  shared rail-family data, deferred until mob pathfinding exists.
- **Explosion/fire**: blast resistance 0.7 (easily destroyed, drops itself
  subject to explosion decay); non-flammable, does not catch fire from
  lava. A waterlogged rail shares the waterlogging explosion/fire
  protection of its contained source `[verify]` under the shared convention.
- No block entity, no GUI, no right-click action, no random tick, no
  gravity. All detector state is in the 24 block states; the only hidden
  state is the scheduled 20-tick recheck and the carts themselves.

## 2. Current ZaCraftntion state

### 2.1 Absent, but the static row is expressible today

No detector rail state, item, tile, recipe, behaviour, or helper exists;
grep finds it only in `docs/blocks/BLOCK-LIST.md`. The same is true of the
whole rail family, minecarts, repeater, comparator, hopper, trapdoor,
stairs, iron ingot, and stone pressure plate. What does exist is a registry
schema that can already express the static row exactly
(`crates/zc-registry/src/lib.rs`: `BlockDef` + `BlockProps`):

```text
shape            = BlockShape::NonFull   (until a Rail shape/dispatch exists, §2.2)
opacity          = 0
emission         = 0
face_occlusion   = 0
render_layer     = RenderLayer::Cutout
has_collision    = false
hardness         = 0.7
tool             = ToolTag::Pickaxe
props.blast_resistance      = 0.7
props.friction              = 0.6   (inert: no collision; support's friction rules)
props.push                  = PushReaction::Normal
props.ignite_odds/burn_odds = 0 / 0
props.random_tick           = false
props.gravity               = false
props.replaceable           = false
props.map_color             = 0
props.sound                 = SoundGroup::Metal   (already exists)
props.tool_tier             = ToolTier::None
props.requires_correct_tool = false
props.drop                  = Some("zc:detector_rail")
props.spawn_surface         = false
props.sight_opaque          = false
```

Recommended state encoding, following the log/leaves descriptor precedent:
one contiguous family block of 24 states allocated by the parent, keyed
`zc:detector_rail/<shape>[.powered][.waterlogged]` (exact suffix style to
match the family's chosen convention), with registry helpers in the
`detector_rail_props(state) -> Option<(RailShape, bool, bool)>` /
`detector_rail_state(shape, powered, waterlogged)` style, plus a shared
`is_rail(state)` / `rail_kind(state)` / `rail_shape(state)` across all four
rail types so connection, meshing, physics, and cart code never match on
detector states directly. Creative inventory shows **one** entry (flat,
unpowered, dry); the other 23 variants are hidden, as with logs/leaves.
Save keys must round-trip all 24 states from day one, including waterlogged
states that gameplay cannot yet produce — allocating only the 12 dry states
now and inserting wet states later would break append-only id stability.

### 2.2 Geometry and physics gaps

- **Meshing** (`crates/zc-meshing/src/mesher.rs`): `BlockShape::NonFull`
  emits one axis-aligned `BoxExtents` box via `non_full_extents`
  (torch/lantern/lever/wire arms, centred-cube fallback). A detector added
  naively renders as a centred half-cube. Even with a flat-slab extents arm
  it cannot express: east–west UV rotation, the ascending inclined plane,
  or powered-texture selection (`tile_for_face(id, dir)` in
  `crates/zc-meshing/src/tiles.rs` has no UV-rotation channel and the box
  path maps the same tile to every face). Needed: a shared **rail geometry
  path** in `zc-meshing` — custom quad(s) per shape (flat quad at the
  documented height; inclined quad for ascending; both windings or
  top/bottom faces so it is visible from below, following the `Cross`
  precedent), tile chosen by the `powered` bit, UVs rotated by shape, no
  AO darkening that Minecraft does not apply, and water surface emission
  for waterlogged states under the shared waterlogging convention. Whether
  this is a new `BlockShape::Rail` or descriptor dispatch inside `NonFull`
  is an architecture call for the rail wave; `BoxExtents` must not be
  stretched to fake a slope. Ascending quads may cross into the cell above
  (§1.4 `[verify]`), which interacts with section-border meshing and light
  sampling — decide with the model data in hand.
- **Physics/targeting** (`crates/zc-physics/src/shapes.rs`):
  `collision_shape` already returns `None` when `has_collision == false`,
  so collision parity is free. `targeting_shape` for `NonFull` returns
  `non_full_shape(id)`, whose fallback is a centred
  `[4/16]³ .. [12/16]³` cube — wrong for every rail shape. Needed: rail
  targeting arms — flat `[0,0,0]..[1,2/16,1]`, ascending the verified
  half-height box (§1.4). Keep collision and targeting explicitly separate;
  do not "fix" targeting by giving the rail collision.
- **Tiles**: add `detector_rail` + `detector_rail_on` to both Faithful
  packs (32x default, 64x selectable) with the usual `pack.toml` /
  credits handling, and register two tile slots in `zc-meshing`. Atlas
  headroom is the parent's serialised concern; this analysis claims no
  tile ids.

### 2.3 Placement, neighbour updates, and the entity-query seam

- **Placement** (`crates/zc-sim/src/interaction.rs::try_place`): today it
  places into the clicked-face adjacent cell only, with orientation arms
  for command blocks/pistons/logs/leaves and a support gate only for
  saplings. Rails need all of: support predicate on the cell below
  (§1.3 — rim-top blocks, **not** derivable from opacity/full-cube: glass
  supports, bottom slab does not, top slab does, hopper does), side-click
  destination translation, placer-facing seed axis (`[verify]` §1.3),
  connection solving against neighbours at y−1/y/y+1, **reorientation of
  existing neighbouring rails** (multi-edit placement), and placement into
  a water source producing `waterlogged=true` instead of erasing the water
  (water is currently just `replaceable`). `try_place` returning a single
  `BlockEdit` is too narrow; placement must return a small edit list (new
  rail + reoriented neighbours) that both the creative path in `zc-sim`
  and the survival path in the viewer consume identically — do not
  duplicate rail placement in the viewer. The support predicate itself
  wants registry data (a rigid-top-face / support-face field or family
  descriptor), not a detector match arm in `zc-sim`: stairs, trapdoors,
  hoppers, slabs, and future shape blocks all feed it, and behaviour
  (support loss) and pistons (post-move validation) must consult the same
  predicate.
- **Neighbour updates** (`crates/zc-behavior/src/lib.rs`):
  `BehaviorEngine::neighbor_changed` only returns schedule requests;
  `scheduled_update` receives `(world, registry, pos, tick)` and nothing
  else. Support loss and trapdoor-open breakage are **immediate**
  neighbour-update semantics in Minecraft. Scheduling the pop one tick
  later is a visible deviation (floating rail, cart/redstone interaction
  for a tick) and should not be smuggled in as parity. This is the same
  immediate-update seam already identified for dispenser `triggered`,
  sponge absorption, and concrete powder — build it once, shared.
  Connection re-solving on neighbour change belongs to the same seam.
  The 20-tick powered recheck, by contrast, is genuinely scheduled and
  fits the existing queue — but see the entity seam below.
- **Entity seam (the decisive gap)**: `EntityKind`
  (`crates/zc-entities/src/types.rs`) is Pig / Zombie / Villager /
  ItemDrop / FallingBlock. There is no minecart of any kind, no cart
  physics or rail following, no passenger/container cart, no placement
  order, no fullness. And `zc-behavior` depends only on `zc-registry` +
  `zc-world`, so even with carts it cannot query them. Do **not** fake
  activation from player/mob proximity. The composition root (viewer today,
  `zc-game` later) must own the join: after entities move each tick, it
  collects minecart contact snapshots — position/AABB, kind, container
  analog signal or fullness inputs, placement sequence — and hands plain
  data to the behaviour layer (or evaluates detector transitions itself
  from behaviour-provided pure functions). Deterministic tick order must be
  defined and replay-stable: entity movement → contact collection →
  detector transitions + neighbour wakeups → scheduled rechecks with fresh
  contact data. A powered detector whose recheck fires must receive
  *current* contact data, not the snapshot from when it powered.
  Save/load must also define the recheck: a powered detector saved with no
  cart present must not latch forever after load — either persist the
  pending recheck or schedule one (+20, or immediate scan) for every
  powered detector on load, and document which.

### 2.4 Redstone, items/recipe, and world generation gaps

- **Redstone** (`crates/zc-behavior/src/redstone.rs`):
  `source_powers_direction` knows only lever (all directions) and lit
  torch (all but down), and the model conflates "emits signal 15 toward a
  neighbour" with "strongly powers a neighbouring solid":
  `is_strongly_powered_solid` treats any adjacent source as strong power,
  and `compute_wire_power` / `is_neighbor_powering` build on that. A
  powered detector needs the split (§1.5): signal 15 in all six directions
  for dust/mechanism input, direct/strong power **only downward** into the
  support. Adding the detector to `source_powers_direction` as-is would
  strongly power every adjacent conductor — wrong. Needed: an emission
  profile per source (signal directions vs. direct-power directions),
  wakeup of the support's neighbourhood on flip
  (`schedule_source_neighborhood` currently assumes strong power into
  every adjacent conductor and must be generalised or given a
  detector-profile path), and exclusion of the detector itself from
  `is_redstone_conductor` (it already fails the full-cube/opaque test, so
  this is a test to pin, not code to write). Repeater and comparator
  blocks, directional transmission, and analog signal values do not exist
  at all; detector output to dust/lamp/TNT/piston/power-rail-input can land
  before them, but repeater/comparator behaviour is theirs to implement
  against the contract in §1.5–1.6.
- **Items/recipe** (`crates/zc-items`): `zc:redstone` exists; **iron ingot
  and stone pressure plate do not** (no ingot/smelting system, no pressure
  plates). The recipe cannot honestly land until both are pulled forward
  as items (iron ingot as a plain item ahead of furnace/smelting is
  acceptable if the owner agrees; stone pressure plate as an item ahead of
  its block behaviour is more questionable) or the recipe is explicitly
  deferred and the detector is creative/loot-only meanwhile. The existing
  recipe-key resolution guard should catch a dangling recipe if someone
  adds it early — verify it covers result *and* ingredient keys for this
  recipe. `Recipe` is count-based (`ingredients`, `any_of`,
  `needs_table`), so the shaped pattern is recorded here and in the recipe
  comment until a grid exists; result count 6, `needs_table = true`.
- **World generation**: no mineshafts, chest minecarts, or structure loot
  tables; the 27.1% (and sulfur-cave `[verify]`) loot entry is deferred
  with structures. Survival obtainability therefore rests entirely on the
  recipe decision above.
- **Audio/UI**: metal sound group data exists; no audio engine consumes it
  yet. Creative inventory needs the one-entry variant hiding (§2.1);
  `/give` follows from the item row.

## 3. Gap table

| Area | Minecraft | ZaCraftntion today | Gap |
|---|---|---|---|
| States/item/tiles | 24 states, 1 item, 2 textures | absent | allocate family + item + Faithful tiles (parent serialises ids) |
| Static row | 0.7/0.7, transparent, no collision, metal, hand-drop | schema can express it | row only; pin `requires_correct_tool=false` |
| Support | rim-top predicate (glass/top slab/hopper/trapdoor…), immediate break on loss | sapling soil gate only; neighbour updates schedule-only | registry support-face data + immediate-update seam |
| Connection | straight-only solver, neighbour reorientation, slope priority W>E>S>N, history-dependent | nothing | shared rail solver ported once for all 4 rail types |
| Placement | side-click translation, placer-axis seed `[verify]`, into water → waterlogged | adjacent-cell only, water erased | placement context + multi-edit outcome, shared creative/survival |
| Geometry | flat/inclined plane, UV rotation, powered texture | one axis-aligned box per NonFull | rail quad path in mesher; no BoxExtents slope fake |
| Targeting | flat 2/16, ascending half-height `[verify]` | centred-cube fallback | rail targeting arms; collision already `None` |
| Minecart | contact by AABB, track movement, kinds, container carts, placement order | no minecart kind at all | entity wave; root-owned contact snapshot seam |
| Timing | power on contact, recheck every 20 ticks, pulse multiple of 20 (`[verify]` phase conflict) | scheduled queue exists, no entity data reaches behaviour | contact-driven transition + scheduled recheck with fresh data |
| Output | signal 15 all directions, strong power only into support, not a conductor | source model conflates signal and strong power | emission-profile split + support-neighbourhood wakeup |
| Comparator | analog fullness, first-placed cart, through opaque block, update-driven sampling | no comparator, no analog values | contract recorded; comparator + container-cart wave |
| Recipe | 6 iron + stone pressure plate + redstone → 6, table | redstone only; no ingot/plate items | pull items forward or defer recipe explicitly |
| Loot/structures | mineshaft chest cart 1–4 @ 27.1% (+ sulfur variant `[verify]`) | no structures/loot | deferred with mineshafts |
| Waterlogging | source placement, contained flow, break leaves water, piston strips | state bit only would be inert | shared waterlogging convention, all rails at once |
| Piston | normal push/pull, unsupported move breaks+drops | push schema exists, no post-move support validation | validate in piston outcome via shared predicate |
| Mobs | pathing avoidance (spider/cave/warden exempt), no spawn inside | wander AI, no rail awareness | deferred with pathfinding; `spawn_surface=false` now |

## 4. Dependency-ordered plan

1. **Shared rail foundation** (registry + sim + meshing + physics; owner:
   rail wave, detector is a consumer). `RailKind`/`RailShape` descriptors
   and helpers (`is_rail`, `rail_kind`, `rail_shape`, per-kind state
   encode/decode); support-face data in the registry and one
   `rail_can_survive(world, pos)` predicate; connection solver ported as a
   shared algorithm with plain-rail curves included in the design even if
   plain rail lands in the same wave, straight-only restriction for
   detector/powered/activator; placement context (destination translation,
   placer axis `[verify]`, water source → waterlogged) returning multi-edit
   outcomes; immediate neighbour-update seam shared with
   dispenser/sponge/concrete-powder work, used for support pop and
   re-solve; rail quad geometry + UV rotation + powered tile selection;
   rail targeting boxes. Detector's 24 states, item, two Faithful tiles,
   creative one-entry, and save keys land here — but see the `--` rule in
   §5: foundation alone does not make the detector done.
2. **Minecart minimum** (entities + composition root). Plain minecart
   entity: AABB, placement on rails, rail-following movement for straight
   and ascending shapes (curves with plain rail), side-entry turn/slope
   behaviour, velocity loss on detector/plain rail, placement sequence
   number preserved through save/replay. Root-owned per-tick contact
   snapshot channel into behaviour (§2.3) with defined deterministic order.
   Container/passenger/TNT/furnace carts can follow; detector activation
   needs only plain-cart contact, comparator needs container carts.
3. **Detector activation + output** (behaviour/redstone). Contact-driven
   `powered` transitions; 20-tick scheduled recheck consuming fresh
   contact data; emission-profile split (signal all directions, direct
   power down only); flip wakeups for neighbours + support neighbourhood +
   comparator-update positions; powered texture already handled by step 1
   meshing; piston post-move support validation and drop; powered-on-load
   recheck rule. Pin the `[verify]` items first: detection volume,
   activation phase/recheck model, ascending outline/model extents,
   isolated-placement axis, slope re-solve after piston move.
4. **Survival loop** (items). Iron ingot item (ahead of smelting if owner
   agrees) + stone pressure plate (item, and ideally its block behaviour
   in its own wave) + recipe 6/1/1 → 6 with `needs_table`, guarded by
   recipe-key resolution tests. If the owner defers ingredients, record
   the detector as creative-only and do not add a dangling recipe.
5. **Comparator analog channel** (comparator wave + container carts).
   Chest/hopper carts with inventories and fullness; analog query through
   detector (and through one opaque block); first-placed-cart selection by
   placement sequence; comparator update emission from detector flips and
   container changes; formula and slot counts per §1.6. Repeater facing
   away from a powered detector is likewise verified here against §1.5.
6. **Deferred with their systems**: mineshaft generation + chest-cart loot
   (27.1%, sulfur variant `[verify]`), mob pathfinding avoidance, metal
   sound playback, note-block instrument, waterlogging fluid/lava/light
   details under the shared convention, trapdoor-support scenario tests
   when trapdoors land.

### Tests to pin (exact, not illustrative)

- Registry: all 24 states round-trip encode/decode and save keys; one
  creative entry; drop by hand and by wooden/golden pickaxe; breaking-time
  table §1.1; `is_redstone_conductor(detector) == false` in both powered
  states.
- Recipe: exact ingredient counts/result 6/table gate; every ingredient
  and result key resolves; insufficient iron/plate/redstone crafts nothing.
- Support matrix: full opaque, glass, ice, glowstone, hopper, top slab,
  top stairs, top trapdoor (closed/open/powered scenarios §1.3) support;
  bottom slab, fence, air, fluid, another rail do not; support removal
  pops immediately with drop; side-click placement translation cases.
- Connection matrix: isolated placement axis per placer facing
  (`[verify]` outcome); end-of-line continuation; perpendicular neighbour
  flips NS→EW including reorientation of the *existing* rail; T/cross →
  east–west, never curved; ascending toward higher rail with W>E>S>N
  priority under multiple options; removal-order configurations from the
  solver test vectors; mixed rail types connect to each other.
- Geometry/physics: flat quad height/UV orientation NS vs EW; ascending
  quad endpoints and texture direction for all four slopes; powered tile
  swap; targeting boxes flat/ascending; walking through the cell collides
  only with the support; waterlogged rendering state.
- Activation/timing: cart AABB edge contact (straddling two detectors
  powers both; centre-outside-but-box-inside powers; box just clear does
  not); player/mob/item-drop contact never powers; pulse lengths are exact
  multiples of 20 ticks for cross/park/leave-at-boundary cases per the
  verified phase model; recheck with cart still present keeps power and
  reschedules; second cart arriving before depower extends seamlessly.
- Output: adjacent dust = 15 on all six sides; support strongly powered
  (lamp/dust/mechanism on support's other faces activate; hopper below
  disabled); side/top adjacent solids do **not** relay as strongly powered;
  external power into unpowered detector does nothing; flip wakes support
  neighbourhood (no stale relay after depower).
- Piston/fluid/save: push/pull onto support survives with re-solved shape;
  push/pull to unsupported breaks and drops; waterlogged placement,
  break-leaves-water, piston strips waterlogging; powered detector
  save/load with and without cart present (no latch, no instant depower
  contrary to the documented rule); replay determinism of contact timing.
- Comparator (step 5): empty chest cart → analog 0 while dust output 15;
  fullness formula boundary values for 27- and 5-slot carts; plain/
  passenger cart → 0; first-placed selection with two overlapping carts
  (both orders); through-opaque-block reading; clocked comparator samples
  fullness change faster than 20 ticks.

## 5. Owner questions and `--` criteria

1. **Sequencing**: hold the detector row until the shared rail foundation
   (step 1), or land the 24 states creative/inert earlier for palette
   completeness? Recommendation: hold — an inert detector that cannot
   slope, connect, or trigger invites exactly the "looks done, isn't"
   verdict this programme exists to avoid. If landed early anyway, it
   stays `-` (studied), never `--`.
2. **Waterlogged states**: allocate all 24 now (recommended, append-only
   safety) even though waterlogging mechanics arrive with the shared
   convention? The alternative — 12 dry states now — permanently splits
   the family encoding.
3. **Immediate neighbour updates**: build the shared seam in the rail wave
   (recommended; dispenser/sponge/concrete powder need it too), or accept
   a documented one-tick-late support pop as a temporary deviation?
4. **Recipe ingredients**: pull iron ingot + stone pressure plate forward
   with the detector, or defer the recipe and ship creative/loot-only
   until their waves?
5. **`--` criteria**: proposed — shared rail placement/connection/geometry
   correct, plain minecart contact + 20-tick timing verified, output
   semantics (dust 15 / support strong / non-conductor) tested, Faithful
   32/64 tiles in, recipe live or explicitly owner-deferred. Comparator
   analog and mineshaft loot are recorded deferrals; whether they block
   `--` is the owner's call, but they must be named in the wave report
   either way, not silently dropped.
