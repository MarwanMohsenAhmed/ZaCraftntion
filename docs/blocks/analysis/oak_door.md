# oak_door (door family) — deep analysis and exact-parity plan

Status: studied; absent entirely (no states, item, tiles, or behavior in
`crates/`; only the BLOCK-LIST entry). Java Edition is the target.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`, read directly; identical door
shape in both), Minecraft Wiki "Door" (read 2026-12-26), and the
current ZaCraftntion code cited inline. No state/tile/item ids are
claimed — allocation is the parent's serialised job; this file states
counts only (**64 states**, **1 item**, **2 tiles** for oak; the full
26.1 family is 21 doors × 64 = 1,344 states, §1.1).

## 0. Verdict in one paragraph

An oak door is not a thin cube: it is the programme's first **vertical
two-cell block** whose two halves must stay state-identical except
`half`, plus a **use-on-block toggle**, plus an **immediate redstone
consumer**. Three structural facts dominate. (1) Placement and removal
are atomic two-edit operations — `zc-sim::try_place` today validates
one cell and returns one `BlockEdit`, and every removal path (mine,
creative break, explosion, piston, setblock/fill, support loss) must
clean up the partner half exactly once and pay exactly one drop; this
is the same edit-application seam the bed/chest/dispenser analyses
demand, with the door as its simplest vertical case. (2) Geometry is
state-derived: a 3/16-thick panel whose AABB rotates 90° around the
hinge edge when `open` flips, and that one box must be shared verbatim
by meshing, collision, and raycast targeting — today `zc-meshing` and
`zc-physics` each hand-maintain a `NonFull` extents table with a
centred 8/16 fallback, so a door landed naively renders one shape,
collides as another, and targets as a third. (3) Redstone response is
**immediate neighbour-update**, not scheduled: `neighbor_changed` in
`zc-behavior` is schedule-only, so a delay-1 door is observably wrong
(button pulse timing, double-door sync, piston-door contraptions).
Recommended landing: descriptor + 64 states + shared panel geometry +
atomic two-cell place/break, then use-toggle (with sneak bypass), then
the immediate-update redstone arm shared with note block/sponge. Do
not land an inert closed door cube first — it would teach placement,
inventory, and save code the wrong shape.

## 1. Minecraft spec

### 1.1 Identity, family, states

26.1 has **21 doors**: 12 wooden (oak, spruce, birch, jungle, acacia,
cherry, dark oak, pale oak, mangrove, bamboo, crimson, warped), iron,
and 8 copper (4 oxidation × waxed/unwaxed). Poplar appears in Faithful
and 26.3 snapshots but is not in the 26.1 dump — do not allocate it
until its data is pulled. Every door has the same five properties
(dump-verified for oak, block 220 in 26.1, states 5655–5718):

| Property | Values | Meaning |
|---|---|---|
| `facing` | north/south/west/east | direction the door's "inside" faces = direction the player faced while placing; closed panel sits on the **opposite** side of the cell (facing east ⇒ panel in the west 3/16) |
| `half` | lower/upper | which cell of the pair this state occupies |
| `hinge` | left/right | hinge side, seen facing the same way as `facing` |
| `open` | false/true | panel rotated 90° around the hinge edge |
| `powered` | false/true | redstone signal currently received (either half) |

4 × 2 × 2 × 2 × 2 = **64 states per door**. The two halves of a placed
door always agree on `facing`/`hinge`/`open`/`powered` and differ only
in `half`. Default state is facing=north, half=lower, hinge=left,
open=false, powered=false. There is no `waterlogged` property in Java:
doors cannot be waterlogged and displace water, forming an air pocket
underwater (Bedrock differs; ignore).

### 1.2 Static properties (oak)

| Property | Value | Source |
|---|---|---|
| Hardness / blast resistance | 3.0 / 3.0 | dump |
| Tool | axe-effective (`mineable/axe`); hand harvests and drops the door — no harvest gate | dump + Wiki |
| Transparent / light | transparent, `filterLight` 0, emission 0 — full light passes both halves, open or closed | dump |
| Shape | panel 3/16 (0.1875) thick, full width, full height per half; rest of the cell is walk-through | Wiki |
| Map colour | 13 WOOD [verify against Mojang data before coding] | family pattern |
| Sound | wood sound type for break/place/step; dedicated door open/close events, audible to 16 blocks | Wiki |
| Flammable | yes [verify ignite/burn odds; planks are 5/20] | Wiki |
| Piston | push reaction **Destroy**: pushed ⇒ breaks and drops; pulled ⇒ nothing happens; a block pushed into its space also breaks it | Wiki |
| Fuel | 200 ticks (smelts exactly 1 item) — overworld wooden doors only; crimson/warped/iron/copper are not fuel | Wiki |
| Item | stack 64, one item per door type | dump |
| Block entity | none | — |
| Spawn surface | false, but mobs **can spawn in a door-occupied cell** (the cell is not a full block) | Wiki |
| Comparator / instrument | no comparator signal; note-block instrument [verify — wood material suggests bass] | — |

Mining arithmetic with our formula: hand = ceil(3.0×30/1) = 90 ticks;
wooden axe (speed 2) = 45; iron axe (6) = 15; diamond axe (8) = 12
[verify ceil behaviour against the items engine's existing pins].

### 1.3 Obtaining

- Crafting: **6 oak planks** in a 2-wide × 3-tall shaped pattern →
  **3 oak doors**, crafting table required. Species-exact: mixed
  planks do not craft. Our recipe model (ingredient counts +
  `needs_table`) expresses this as oak_planks ×6 → oak_door ×3,
  `needs_table: true`; the shaped-pattern exactness is unrepresentable
  until the crafting grid exists, same recorded deviation as other
  shaped recipes. One recipe per species — do **not** wire the
  `PLANKS` any-of group here.
- Generation: plains villages, strongholds, right-side-up shipwrecks
  (oak). No structures exist yet; record only.
- Loot: breaking either half drops **exactly one** door item and
  removes the other half silently. Creative break drops nothing, still
  removes both. Explosion: one drop total [verify drop-decay applies
  once, on the lower half]. A lone upper half (setblock) drops
  nothing; a lone lower half drops the door.

### 1.4 Placement (the hard part)

- The item places **two cells**: lower at the targeted cell, upper one
  above. Both cells must be replaceable (air/fluid/etc.) and the cell
  **below the lower half must have a full solid top face** (full cube,
  top slab, upside-down stairs, slime, downward piston… — the
  sturdy-face predicate, shared with wall torch/rails/beds). Farmland
  does **not** support a door. If either cell is blocked or support is
  missing, nothing is placed and nothing is consumed.
- `facing` = the horizontal direction the player faces; the closed
  panel occupies the cell side closest to the player (equivalently the
  side opposite `facing`). Placing into the player's own space puts
  the panel behind the player. Lower half may not intersect an entity;
  upper half may [verify exact entity-intersection rule].
- `hinge` is chosen at placement, in this order:
  1. **Double door:** if an adjacent door (any material since 1.21 —
     oak beside spruce pairs) has its handle side touching the new
     door's cell, the new hinge goes opposite, handles meet in the
     middle, hinges on the outside.
  2. Else the hinge goes on the side with more adjacent solid faces
     (counted over both halves' side neighbours [verify exact count]).
  3. Tie (Java): hinge on the side closest to the player's aim point
     within the cell — this needs the raycast hit position, which
     `RaycastHit.hit_point` already carries.
- Initial `open`/`powered`: placed into an already-powered position
  the door starts powered and open [verify against decompiled
  `getStateForPlacement` before coding].

### 1.5 Opening, closing, redstone

- **By hand:** wooden (and copper) doors toggle `open` on use,
  clicking either half; both halves flip together; open/close sound
  plays. Sneaking while using places against the door instead of
  toggling (sneak-bypass). Iron doors ignore hand use entirely —
  descriptor flag `hand_openable`, not a special case in sim.
- **By redstone:** immediate on neighbour update. Signal is read at
  **either half** (powering the top half works). Semantics are
  edge-latching, not level-following:
  - signal rises ⇒ `powered=true`, `open=true`;
  - signal falls ⇒ `powered=false`, `open=false`;
  - while powered, hand-toggling still works and does **not** change
    `powered`; the door then stays as the hand left it until the
    signal next **changes** (a lever left on does not re-close a
    hand-opened door, and is not a lock).
  - Both halves always carry the same `powered`/`open` after any
    update; updating one half rewrites the partner.
- The panel teleports between closed and open AABBs — it does not
  sweep and does not push entities; entities standing on the lower
  half fall off when it toggles (except on the hinge strip), and a
  player inside the cell can jump onto the lower panel, then onto the
  top of the door. Boats/minecarts/items are blocked or released by
  the panel like any collision box.
- Villagers (and vindicators, piglins) open wooden doors; zombies
  break wooden doors on Hard difficulty. No mob AI for either exists;
  record as consumers, descriptor carries `hand_openable` so AI can
  query it later. Wind-charge toggling likewise deferred.

### 1.6 Support loss, fluids, fire

- Removing/moving/destroying the support block, or removing either
  half by any path, removes the whole door and drops one item
  (survival). This cleanup is immediate, not next-tick: a floating
  upper half for one tick is observable and wrong.
- Water and lava flow **around** doors; neither washes a door away.
  Placing a door into water/lava displaces it in both cells (Java air
  pocket). A door in lava does not burn (no air around it) [verify
  fire-engine interaction when fire lands].
- Fire spreads to wooden doors per flammability odds; burning away
  either half removes both with **no drop** [verify].

## 2. ZaCraftntion today — gap table

| Area | Minecraft | ZaCraftntion now | Gap |
|---|---|---|---|
| States/item/tiles | 64 states, stack-64 item, `oak_door_top`/`_bottom` Faithful tiles (present in both f32/f64 clones) | absent; registry/tiles have no door rows (counts move daily — parent allocates) | allocate via descriptor, §3.1 |
| Shape | 3/16 panel, AABB derived from facing/hinge/open | `BlockShape::NonFull` exists but extents are hand tables in `zc-meshing::non_full_extents` and `zc-physics::non_full_shape`, both falling back to a centred 8/16 cube | one shared panel-extents function; kill the drift class |
| Placement | atomic two cells + sturdy support + hinge solver + aim tiebreak | `try_place` one cell, one `BlockEdit`, no support predicate, no sneak, facing only from look axis (piston arm) | two-edit placement outcome; sturdy-face predicate; hinge solver |
| Use toggle | right-click either half flips both; sneak bypasses | lever toggle is a hard-coded arm in `try_place` before hotbar validation; no general use-on-block, no sneak read in interaction | generalise use-on-block seam (lever/door/bed/container share it) |
| Redstone | immediate neighbour update, either half, edge-latched `powered` | `neighbor_changed` returns schedule requests only; `is_redstone_reactive` has no door; power query helpers exist (`is_strongly/weakly_powered_solid`, wire power) | immediate-update seam + door arm; reuse power queries |
| Removal | partner cleanup + exactly one drop on every path | break paths set one cell to air; loot is per-cell schema drop | centralised edit application with partner cleanup + drop intent |
| Piston | Destroy on push, immune to pull | `PushReaction::Destroy` exists and piston maps it to Poppable — but pop drops and partner cleanup for a two-cell block are untested | pin with tests; drop exactly once |
| Recipe/fuel | 6 planks → 3 doors, table; fuel 200 | recipe model can express counts; `fuel_block` helper exists | data rows only |
| Sound | wood type + open/close events to 16 blocks | `SoundGroup::Wood` exists; no audio engine/events | record event names; no-op until audio |
| Creative inventory | one entry per door | items-not-states filter exists with hard-coded variant hiding | hide 63 of 64 states per door |
| Save/replay | states persist as-is | palette-by-key save v1; door keys must encode all five properties or save v2 key+props | key naming decision, §3.1 |

## 3. Implementation plan (dependency order)

### 3.1 Registry descriptor (zc-registry)

- `DOOR_TYPES` descriptor table, one row per door: name, hand-openable
  flag, fuel ticks (200 wooden-overworld, 0 otherwise), map colour,
  sound group, flammability, tool tag (axe wooden / pickaxe iron /
  [verify copper]), harvest gate (iron only [verify]), tile pair.
  Oak lands first; the other 20 are data rows, not code — but do not
  allocate 1,344 states until the family wave is approved; oak's 64
  prove the machinery.
- State key encoding must survive save v1 palette-by-key: either
  explicit keys per state (`zc:oak_door/facing=north,half=lower,...`
  style, generated) or wait for save v2 key+props. This is the same
  decision note block (1,350 states) and beds (256) are waiting on —
  decide once, in the parent, before allocating. `&'static str` keys
  mean generated statics or a macro; hand-writing 64 rows is how arms
  get silently deleted (wave-23 lesson).
- Helpers: `door_props(id) -> Option<(type, facing, half, hinge, open,
  powered)>`, `door_state(...)`, `door_partner_offset(half)`,
  `door_with_open/powered(...)`. Props arm: blast 3.0, map 13, Wood,
  push Destroy, spawn_surface false, opacity 0, sight_opaque [verify],
  drop = door item on **lower only** (upper drop None) so per-cell
  loot can never double-pay.
- Guard test: every door state's partner state exists and differs only
  in `half`; opaque-cube blast guard must not false-fire (door is
  NonFull, fine).

### 3.2 Shared panel geometry (zc-registry or zc-physics, consumed by meshing)

- One function `door_panel_extents(facing, hinge, open) -> BoxExtents`
  (3/16 panel; closed against the side opposite `facing`; open rotated
  90° about the hinge vertical edge). Pin the rotation sign with a
  screenshot matrix (4 facing × 2 hinge × open/closed) against
  Minecraft before trusting the algebra — hinge-left/right sign errors
  are invisible in unit tests that only check volume.
- `zc-meshing` and `zc-physics` both call it; delete the duplicated
  fallback risk for doors specifically, and note the general
  extents-drift debt. Meshing: top half uses `oak_door_top`, bottom
  `oak_door_bottom`, on both broad faces; thin edge faces reuse the
  same tile cropped [verify vanilla edge UV]; cutout layer (window
  panes are transparent in the tile). UV orientation must not mirror
  the handle to the wrong side for hinge=right — texture flip vs
  geometry flip is a visual verdict for Marwan's run.
- Collision and targeting use the identical extents; raycast must hit
  the panel, not the cell (clicking through the open part of the cell
  targets the block behind).

### 3.3 Two-cell placement and removal (zc-sim + edit application)

- Placement outcome becomes a list of edits (the `InteractionOutcome`
  already carries `Vec<BlockEdit>`; `try_place`'s single-edit return
  is the constraint). Validate: both cells replaceable, sturdy top
  face below lower, no entity intersection with lower panel, hinge
  solver (§1.4) using neighbour doors/solid faces and
  `hit_point` for the tiebreak, initial powered/open from signal.
  Consume one item only on success.
- Removal centralised: any edit that removes/overwrites one half
  removes the partner in the same application step and emits at most
  one drop (lower-half loot, survival only; creative/explosion rules
  per §1.3). Paths to pin with tests: mine lower, mine upper, creative
  break, support mined, support piston-moved, piston push into door,
  sticky pull attempt (no-op), explosion covering one/both halves,
  setblock/fill overwriting one half, fluid flow into cell (must
  **not** remove), door placed at world top (upper out of bounds ⇒
  refuse).
- This seam is shared with beds (horizontal pair), tall plants, and
  container spill — build it once here, simplest vertical case first.

### 3.4 Use toggle + sneak bypass (zc-sim)

- Generalise the lever arm into use-on-block dispatch: if hit block is
  use-activatable and player not sneaking, run its action (door:
  flip `open` both halves, sound event intent) and consume the click;
  sneaking falls through to placement. Iron door: not activatable,
  click places against it. Hand toggle must not touch `powered`.
- Viewer survival path must route through the same seam (today axe
  strip is viewer-side and Creative-broken; do not repeat that split).

### 3.5 Redstone arm (zc-behavior, immediate-update seam)

- On neighbour update of either half: compute signal at lower OR
  upper (strong/weak/wire queries already in `redstone.rs`); if
  signal != `powered`, set `powered = open = signal` on both halves
  and emit sound intent. No scheduling, no delay. If the immediate
  seam is not ready, landing the door with a delay-1 schedule must be
  labelled a known deviation in the wave report, not parity.
- Door is not a conductor and emits no power; ensure
  `is_redstone_conductor` stays false for NonFull door states (it
  requires full cube — already safe, pin with a test).
- Double doors are two independent doors: powering one does not open
  the other (contraptions power both). Pin this negative.

### 3.6 Items, recipe, inventory (zc-items, zc-ui)

- Item row via `fuel_block(key, default_state, 200)`, stack 64.
- Recipe oak_planks ×6 → oak_door ×3, `needs_table: true`.
- Creative inventory shows the default state only; survival placement
  consumes from inventory through the two-cell path.
- Loot: schema drop on lower half only (§3.1); no items-engine arm
  needed. Fortune/Silk do not change door drops [verify].

### 3.7 Deferred, recorded not faked

Villager/zombie door AI, wind-charge toggle, door sounds (no audio
engine), structure generation, fire spread (odds recorded), copper
oxidation/waxing, iron/copper rows until family wave, comparator
(none — pin negative), note-block instrument [verify], mob spawning
in door cells (spawn logic must treat door cells as non-full),
boat/minecart interaction (falls out of collision box), Anvil import
mapping `minecraft:oak_door` + properties ↔ descriptor state.

## 4. Test matrix (minimum before `--` is even discussed)

1. Placement: 4 facings × hinge solver cases (double-door both sides,
   solid-face majority, aim tiebreak left/right), blocked upper cell,
   missing/ farmland support, top-of-world refusal, entity in lower
   cell, powered-position placement.
2. Toggle: hand open/close both halves, sneak-place against door,
   iron-door hand refusal (when iron lands), toggle while powered
   then signal fall/rise (edge-latch sequence).
3. Redstone: lever on lower, lever on upper, wire into support block,
   button pulse, double door independence, no-conduction pin.
4. Removal: every path in §3.3, exactly-one-drop assertions, creative
   zero-drop, explosion one/both halves.
5. Geometry: extents table for all 16 facing/hinge/open combos shared
   by meshing+physics (assert equality), raycast through cell void,
   walk-through open door, closed door blocks, jump onto lower panel.
6. Data pins: hardness/blast/map/fuel/recipe/loot values above;
   partner-state symmetry guard.

## 5. Owner questions

1. Land oak alone (64 states) to prove two-cell + use + redstone, or
   the 12 wooden doors together (768 states) once machinery exists?
   Iron/copper change rules (hand-openable, harvest gate, oxidation)
   and are better as a second wave.
2. State-key encoding vs save v2 timing (§3.1) — shared with beds and
   note block; needs one decision before any of them allocate.
3. Immediate neighbour-update seam now (door/note/sponge/dispenser all
   need it) or door first with a labelled delay-1 deviation?
4. `--` criteria for oak_door: recommended only after placement +
   toggle + redstone + removal matrix pass and Marwan's visual verdict
   on panel/handle orientation in both Faithful packs.
