# powered_rail — deep analysis and exact-parity plan

Block: `minecraft:powered_rail` → proposed ZaCraftntion
`zc:powered_rail`. **Absent entirely** — no states, item, tiles,
or rail code of any kind in `crates/` (searched: only substring
false positives). Analysed against HEAD `a41826a` with concurrent
uncommitted parent work in the tree not counted as landed; no
state/tile ids are claimed here, allocation is the parent's.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps
(read directly), Minecraft Wiki `Powered Rail` (infobox,
breaking, placement, activation, behaviour, sounds). Conflict
order: official > structured dump > Wiki. The dump has no map
colours, connection algorithm, or cart physics, so those are
Wiki-sourced and flagged where a Mojang/decompiled pull should
confirm constants before coding.

## 0. Verdict in one paragraph

The static row is trivial (0.7/0.7, transparent, always drops
itself, metal sound, map colour 0 NONE), but powered rail is
the first block whose identity is mostly *systems*: a
neighbour-derived `shape` (6 straight/ascending forms, never
curves), a redstone input that **chains through connected
powered rails up to 8 away** (17 lit from one source), flat/
sloped plane geometry the mesher cannot emit today (boxes and
cross-quads only), support-pop placement rules, and a minecart
consumer that does not exist (`EntityKind` is pig/zombie/
villager/item/falling-block). Two ingredient-level blockers
sit in front of even a creative-first landing: there is **no
`zc:gold_ingot` item** (raw gold and nuggets exist, smelting
does not), so the dump-verified recipe (6 gold + stick +
redstone → 6) cannot resolve; and the shared rail core
(shape connection, ascending geometry, support) is needed by
all four rails, so landing powered rail alone as a cube-clone
or a wire-clone would bake in the wrong architecture. Plan:
one rail-family wave (descriptor + geometry + connection +
power chain) with detector/activator/plain as sibling rows,
gold ingot pulled forward as a material item, minecart
physics as its own engine wave. `--` should wait for the cart
consumer or be an explicit owner family-criteria call (§6).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified (26.1 and 1.21.11 identical shape): block id
126, **24 states** (26.1 states 2187–2210; 1.21.11
1987–2010), item id 834/833, hardness **0.7**, blast
resistance **0.7**, filterLight **0** (fully transparent to
light), emitLight 0, bounding box `empty` (no collision),
material `mineable/pickaxe`, **harvestTools absent** — the
dump's encoding for "no tool required". Drops itself.

Wiki infobox: renewable, stack 64, transparent, waterloggable,
not flammable, does not catch fire from lava, **map colour
0 NONE** (invisible on maps — do not clone a gold/yellow
colour from the texture), note instrument default harp,
sound type **metal** (`block.metal.*`, pitch 1.2 break/place).
Breaking: pickaxe is fastest but **always drops itself
regardless of tool** — hand 1.05 s (21 ticks), wooden pickaxe
0.55 s (11), stone 0.3 s (6), iron 0.2 s (4), diamond 0.15 s
(3), golden 0.1 s (2). This is the opposite clone trap from
sandstone/lapis: setting `requires_correct_tool` here would
be wrong; the pickaxe tag is speed-only.

Other identity facts: piston push reaction normal (can be
pushed/pulled; breaks and drops when the move leaves it
unsupported); mobs do not spawn on it and most land mobs
cannot path onto it (spiders, cave spiders, wardens excepted
— pathfinding absent here, recorded only); it is **not** a
redstone conductor and **not** a power source — an active
powered rail powers no adjacent dust, lamp, or device; its
only redstone output is the rail-to-rail chain in §1.3.
Comparator reads nothing from it. Fortune/Silk change
nothing. Natural source: mineshaft minecart-chest loot
(1–4, ~27%) and mineshaft track itself — structures absent,
so crafting is the only route, itself blocked on gold
ingots (§3).

### 1.2 States: powered × shape × waterlogged

Dump state properties, in order: `powered` bool, `shape`
enum of **6** — `north_south`, `east_west`, `ascending_east`,
`ascending_west`, `ascending_north`, `ascending_south` — and
`waterlogged` bool. 2 × 6 × 2 = 24. The plain `rail` sibling
has 10 shapes (the same 6 plus 4 curves) and no `powered`;
detector and activator rails share powered rail's exact
24-state layout. **Powered rails are always straight** — a
curve shape must be unrepresentable, not merely unused, or
the connection code will eventually emit one at a junction.

`shape` is neighbour-derived, not player-chosen facing:
on placement and on neighbour change the rail re-orients to
line up with adjacent rails (any of the four rail types),
including rails one block up, which produces the ascending
forms. Wiki-pinned rules: no adjacent rail → `north_south`;
two adjacent rails on non-opposite sides, or three or more
adjacent rails → `east_west` bias; a rail later placed east/
west re-orients an existing north–south rail to east–west
even if already connected north/south; multiple ascending
options prefer **west, east, south, north** in that order.
Other configurations are reachable only by place/remove
sequences, i.e. shape is *state with history*, not a pure
function of current neighbours — a recompute-from-scratch
implementation will silently "fix" player-built junctions
that Minecraft preserves. The exact connection algorithm
(which neighbour configurations connect, when an existing
connection is kept vs broken, ascending support checks)
needs the decompiled `RailState`/`BaseRailBlock` logic or
Mojang data before coding; Wiki prose above is the floor,
not the algorithm [verify].

`waterlogged` is a real axis (placed into water source =
waterlogged, contained source does not flow out, breaking
leaves the source) — same dormant-axis situation as leaves/
roots: allocate the full 24 now so ids never move, wire
mechanics with the waterlogging wave. A 12-state dry-only
allocation would be a permanent parity hole.

### 1.3 Power: direct input plus an 8-rail chain

Activation inputs (Wiki): adjacent active power component
(torch, lever, redstone block, daylight detector, …);
adjacent **powered block, strongly or weakly**; powered
repeater/comparator facing it; powered redstone dust
**configured to point at it** — a directionless dust dot or
dust pointing elsewhere does *not* activate it. Then the
defining rule: an activated powered rail also activates
**connected** powered rails, **up to eight away from the
original source** — one source lights up to 17 rails (itself
± 8). Non-connected adjacent powered rails (parallel track,
perpendicular stub that the shape does not connect to) do
not chain, and plain/detector/activator rails break the
chain: spaced boosters each need their own source.

Implementation reading of that rule: `powered(pos)` =
direct input at `pos`, or graph distance ≤ 8 along
shape-connections through powered rails to a rail with
direct input. Two consequences a naive port gets wrong:
(1) the whole 17-rail run flips in the **same update** in
Minecraft — a per-rail scheduled cascade (each rail wakes
its neighbour next tick, the pattern our wire/lamp steps
would suggest) makes power visibly crawl at 1 rail/tick and
brake/boost timing diverge; the chain must be recomputed
as one bounded component edit set. (2) Turn-off is the same
recompute with the source removed; there is no per-rail
memory to decay. Whether the distance counts the source
rail as 0 (8 beyond it, 17 total — Wiki) vs 8 including it
must be pinned by test against the Wiki number, and the
exact connection predicate at junctions/slopes (does the
chain turn a corner through a perpendicular powered rail
whose shape endpoint touches this rail's endpoint?)
is decompiled-pull territory [verify]. Ascending rails
chain to the rail one up/one down along their slope —
the graph is 3D, not a flat row scan.

Timing: in Java Edition the flip is a neighbour update,
effectively immediate within the tick the input changes,
not a 1-tick scheduled delay like a repeater. Our redstone
v1 is uniformly scheduled (delay 1, `REDSTONE_TICK_DELAY`),
so landing rail power on the existing step gives a uniform
+1 tick vs Minecraft — consistent with our lamp/torch
deviation, but the *chain* must still flip atomically in
that one step. Whether to build the immediate-update seam
here (also needed by sponge absorption and dispenser
`triggered`, per those analyses) or accept scheduled-atomic
is an owner/architecture call (§6); scheduled-atomic is the
cheap correct-shape option.

### 1.4 Minecart behaviour (consumer spec, no cart exists)

Wiki-pinned numbers for the future cart engine: an active
rail accelerates a moving cart along its current direction —
per tick on the rail, velocity += 0.06 × unit(velocity)
(horizontal), only if speed > 0.01 blocks/tick; top speed
8 blocks/s per axis. A stationary cart on an active rail
launches **away from an adjacent solid opaque block** the
rail faces (station launcher); with no such block it stays
put — power alone does not choose a direction. An inactive
rail is a **brake**: strong deceleration, usually stopping
a cart within ~1 block even downhill; a stationary cart on
an inactive sloped rail is held, and activating the slope
lets it roll down then boosts it. A cart entering from the
side is turned east or south by orientation (downhill on a
slope). Spacing folklore (booster every ~34 flat with rider,
every ~3 uphill) is emergent from cart drag, not rail data —
do not encode it anywhere.

None of this is implementable today: no minecart entity, no
rail-riding physics, no passenger system. The rail wave
should land state/power/geometry exact and leave cart
interaction as a recorded consumer contract with the numbers
above, exactly as sign/shelf ingredient exactness was
recorded for stripped logs.

### 1.5 Placement, support, geometry

Placement: only on top of a full solid block (also hopper
top, upside-down slab/stairs tops); never side/bottom
attached — clicking a side face can redirect onto the top
of the block under the destination cell. Support loss
(block below removed, piston move) breaks it into its item.
Initial `powered` is computed at placement (a rail placed
next to a lit torch, or extending a live chain within 8,
comes up active), and shape connects per §1.2 including
re-orienting the neighbours it connects to.

Model: a flat textured plane at the cell floor (texture
`powered_rail` off / `powered_rail_on` on — both verified
present in the local Faithful f32/f64 trees), rotated 90°
for east–west; ascending forms are the same plane sloped
45°, rising one block toward the high end, texture
stretched along the slope. Outline/targeting box is a low
slab over the footprint; collision none. Exact plane height
and outline extents (commonly cited 1/16 plane, 2/16 outline)
should be confirmed from Mojang model assets rather than
guessed [verify]. Cutout alpha (sleepers/gaps transparent),
no tint, light passes fully (filterLight 0), face occlusion
none — it must not cull the support block's top face.

## 2. Current ZaCraftntion behaviour

- **Absent.** No rail states/items/tiles; `grep rail crates/`
  finds nothing relevant. Registry/mesher counts are moving
  under concurrent parent work, so this analysis claims no
  ids: the ask is **24 states, 1 item, 2 tiles** (off/on),
  plus pulled-forward `zc:gold_ingot` material item.
- **Redstone v1** (`crates/zc-behavior/src/redstone.rs`):
  sources are lever-on (all directions) and lit torch (not
  down); `is_neighbor_powering` = adjacent source, wire
  power > 0, or strongly powered solid. Gaps vs §1.3:
  **weakly powered solid input missing** (torch-inhibit has
  it via `is_weakly_powered_solid`, lamp does not — rail
  needs it, and lamp arguably should gain it in the same
  pass); **dust direction does not exist** — our wire has
  power states but no connection shape, so any adjacent
  powered dust would activate a rail, including the dot
  case Minecraft rejects (inherited wire deviation, must be
  recorded on the rail, not silently normalised); no
  redstone block/repeater/comparator/daylight sources yet.
  Wake coverage: `neighbor_changed` schedules the cell, its
  6 neighbours, and second-hop reactive blocks through
  conductors — a lever beside rail #1 wakes rail #1, but
  rails #2–#17 are only reached if rail #1's step recomputes
  and edits the whole chain itself (§1.3), which the current
  `schedule_eligible_neighbors` (6-neighbour) cannot cascade
  atomically. `is_redstone_reactive` / `update_delay` /
  `update_priority` need a rail arm or nothing ever wakes.
- **Mesher** (`zc-meshing`): geometry is axis-aligned boxes
  (`non_full_extents`, wire = 1/16 slab) plus the `Cross`
  diagonal-quad special case for plants. A flat rail could
  be faked as a wire-height box, but that renders slab sides
  with stretched texture, cannot slope for ascending forms,
  and cannot rotate UVs for east–west without a tile split.
  The Cross precedent proves custom quad emission fits the
  pipeline (cutout layer, both windings); rails need the
  same treatment: one quad flat (both windings or
  double-sided material), one sloped quad ascending, UV
  rotation by shape. Vertex format already carries tile +
  flags; no format change needed.
- **Physics** (`zc-physics/src/shapes.rs`): `NonFull` extents
  are duplicated from meshing for targeting/collision.
  Rail wants targeting extents = low slab, collision = none
  — check whether `has_collision: false` + NonFull already
  expresses that split (cobweb landed that way) and reuse.
- **Sim placement** (`zc-sim/src/interaction.rs`): orientation
  precedents exist (piston/command facing, log axis from
  clicked face, leaves persistent, sapling support gate).
  Rail placement needs three new things there: support gate
  (full top face below, redirect rule optional v1),
  neighbour-derived shape for the placed rail **and**
  re-orientation edits to connected neighbours, and initial
  powered computation. Neighbour re-orientation on
  place/remove is behaviour, not just placement: removing a
  rail can straighten/turn its neighbours, so it belongs in
  the behaviour step triggered by neighbour change, with
  sim only choosing the initial shape.
- **Items** (`zc-items`): stick and redstone items exist;
  **`zc:gold_ingot` does not** (raw gold, gold nugget, gold
  ores only; no furnace/smelting to produce ingots). The
  recipe row cannot be added until the item exists — the
  key-resolution guard test would (correctly) fail it.
  Pull the material item forward; survival obtainability
  stays blocked on smelting, creative/`/give` fed, recorded.
- **Entities**: no minecart kind, no rail physics, no
  passenger/riding. §1.4 is contract-only.
- **Support pop precedent**: ground plants pop via scheduled
  step when soil vanishes (`step_ground_plant`); rail support
  pop is the same shape with a different support predicate
  (full-cube top face; hopper/top-slab/stairs exceptions when
  those blocks exist) and self-drop via the drops channel.

## 3. Gap table

| # | Gap | Severity | Notes |
|---|-----|----------|-------|
| 1 | Block absent: 24 states / item / 2 tiles | — | Faithful `powered_rail` + `powered_rail_on` verified in f32/f64 |
| 2 | No rail connection/shape algorithm (any rail type) | High | History-dependent state; decompiled pull needed; shared by 4 rails |
| 3 | No flat/sloped quad geometry in mesher | High | Cross-quad precedent; box fake breaks ascending + UV rotation |
| 4 | Power chain (≤8 connected, atomic flip) unbuilt | High | Per-rail cascade = observable crawl; recompute component in one step |
| 5 | Weakly-powered-solid input missing in shared query | Med | `is_neighbor_powering` lacks it; lamp shares the bug |
| 6 | Dust-pointing rule unrepresentable (wire has no shape) | Med | Inherited deviation; dot dust would wrongly activate |
| 7 | `zc:gold_ingot` item absent → recipe unresolvable | Med | Pull material forward; smelting still blocks survival |
| 8 | No minecart entity/physics/passengers | High | §1.4 numbers recorded; rail is inert decoration without it |
| 9 | Support gate + pop + neighbour re-orient on remove | Med | Plant-pop precedent; re-orient is behaviour-step work |
| 10 | Waterlogged axis dormant | Low | Allocate 24 now, mechanics with waterlogging wave |
| 11 | Wake coverage: chain rails beyond neighbour radius | Med | Solved by atomic component recompute, not more wake hops |
| 12 | Mineshaft generation/loot absent | Low | Crafting-only source, itself gold-blocked |

Clone traps to pin in tests: 6 shapes not 10 (no curves);
map 0 NONE; drops itself by hand (no harvest gate) yet
pickaxe-fastest; not a conductor, not a source (adjacent
dust/lamp stays dark); chain crosses only connected powered
rails (plain rail gap breaks it, parallel track does not
join); 17 max from one source, 18th rail dark; ascending
preference W>E>S>N; default north–south, east–west bias at
junctions; metal sound + harp instrument (not stone/bass);
off/on are two tiles, not a tint.

## 4. Plan (dependency order)

1. **Rail core descriptor** (`zc-registry`): shared
   `RailKind` table for the four rails (powered/detector/
   activator: 24 states `powered×shape6×waterlogged`; plain:
   20 states `shape10×waterlogged`), const decode/encode
   helpers (`rail_props(id) -> (kind, powered, shape,
   waterlogged)`, `rail_state(...)`), `is_rail` predicate,
   shape endpoint table (which two horizontal directions,
   and ±1 y for ascending, each shape connects). Defs:
   hardness 0.7, opacity 0, cutout, `NonFull`, no collision,
   pickaxe tag speed-only, props blast 0.7 / map 0 / metal
   sound / push normal / spawn-surface false / self-drop.
   Allocate all four kinds' states in one wave even if only
   powered gets behaviour first — ids append-only, and the
   connection algorithm must see sibling rails to be correct.
2. **Geometry** (`zc-meshing` + physics extents): custom
   quad emission like `Cross` — flat quad at floor height,
   sloped quad for ascending (low edge at cell floor, high
   edge one block up at the far face), UV rotation for
   east–west, off/on tile by `powered`. Targeting extents
   low slab, collision none, in both meshing and physics
   copies. Confirm plane/outline heights from Mojang model
   data [verify]; do not eyeball.
3. **Connection/shape** (`zc-behavior`, new `rail.rs`):
   placement shape + neighbour re-orientation on
   place/remove, implementing the decompiled connection
   rules (pull first; Wiki rules in §1.2 are the acceptance
   floor). Support predicate + pop-to-item in the same
   module. Sim placement: support gate + initial shape/
   powered only.
4. **Power** (`zc-behavior/src/redstone.rs` + `rail.rs`):
   add weakly-powered-solid to the shared neighbour query
   (fixing lamp too); rail reactive arm in
   `is_redstone_reactive`/`update_delay`/`update_priority`;
   step = recompute the connected powered-rail component:
   direct-input set via shared query, powered = graph
   distance ≤ 8 along shape connections (3D, slopes
   included), emit all flips as one outcome edit set.
   Bound the component walk (a 10k-rail line must not make
   one lever toggle O(world); cap walk at distance 9 from
   any changed rail — beyond that nothing can flip).
   Record dust-dot deviation in code + report.
5. **Items/recipes** (`zc-items`): `zc:gold_ingot` material
   pulled forward; powered rail item + recipe 6 gold +
   stick + redstone → 6, `needs_table: true` (3×3 shaped,
   count-model equivalent); sibling rail items/recipes in
   the same pass if family wave (detector needs stone
   pressure plate — absent, record; activator needs iron
   ingot — also absent, same pull-forward question; plain
   rail needs iron ingot + stick → 16).
6. **Minecart engine** (separate wave, `zc-entities` +
   physics): cart entity on rails, §1.4 boost/brake/launch
   numbers, slope gravity, side-entry turning, passenger
   riding. Until then powered rail is exact-but-inert;
   say so in the wave report, do not fake cart effects on
   item drops or players walking over it.
7. **Tests**: state decode round-trip all 24; no curve
   shape reachable; hand-break drops itself, pickaxe ticks
   11/6/4/3/2; placement default NS, EW re-orient, junction
   bias, ascending preference order; support pop drops item;
   direct input via lever/torch/strong solid/weak solid;
   chain 17 lit / 18th dark from middle source, plain-rail
   gap breaks chain, parallel track unlit, slope chain
   climbs; atomic flip (all 17 change in one step outcome);
   turn-off recompute; adjacent lamp/dust not powered by
   active rail; map colour 0; recipe resolves (guard test).

## 5. Architecture blockers

- **Immediate vs scheduled update**: Minecraft flips rails
  (and the whole chain) on neighbour update; our redstone
  is scheduled delay-1. Atomic-in-one-step preserves the
  observable *shape* of the behaviour with +1 tick latency,
  consistent with existing lamp/torch deviation. Building
  the immediate seam is a bigger decision shared with
  sponge/dispenser — do not smuggle it in via rails alone.
- **Wire connection shape**: dust-pointing input cannot be
  exact until redstone wire gains connection states
  (dot/line/corner). Rail inherits the deviation; fixing
  wire is its own wave (16 power states × connection
  shapes is a state-allocation decision).
- **History-dependent shape**: connection state is not a
  pure neighbour function; save/replay already store raw
  state ids so persistence is fine, but any future
  "recompute all shapes" tool would destroy player
  junctions — forbid it in the module docs.
- **Component recompute cost**: bounded walk (distance ≤ 9
  from change) keeps it O(1)-ish; an unbounded component
  scan on a megabase rail line is a self-inflicted DoS.
  Cap and test it.
- **Cart physics ownership**: boost/brake constants belong
  to the cart engine reading rail state, never to rail
  behaviour pushing entities — behaviour crate has no
  entity dependency and must not gain one for this.

## 6. Owner questions

1. Rail family wave (all four kinds' states/geometry/
   connection at once, behaviour powered-first) vs powered
   rail alone? Recommend family: connection correctness
   needs siblings present, and detector/activator are the
   same 24-state layout.
2. Allocate full 24 incl. waterlogged now (recommended,
   dormant axis like leaves) vs 12 dry-only?
3. Pull `zc:gold_ingot` (and `zc:iron_ingot` for siblings)
   forward as material items now, survival-dead until
   furnace, vs hold recipes until smelting lands?
4. Scheduled-atomic power flip (+1 tick, consistent with
   lamp/torch) vs building the immediate-update seam now
   (shared with sponge/dispenser)?
5. `--` criteria: hold until minecart consumer exists
   (recommended — boost/brake is the block's identity), or
   family criteria (states/power/geometry exact, cart as
   recorded deferral) like stripped-log siblings?
6. Accept Wiki constants (chain 8/17, boost 0.06, break
   ticks) now with decompiled verification of connection
   algorithm + model heights before coding, or full Mojang
   pull first?
