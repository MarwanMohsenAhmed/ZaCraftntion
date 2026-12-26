# rail — deep analysis and exact-parity plan

Block: `minecraft:rail` → proposed ZaCraftntion `zc:rail`.
**Absent entirely** — no states, item, tiles, or rail code in
`crates/` (searched; only substring false positives). This is
the plain rail: the only one of the four rails that **curves**,
and therefore the one that defines the family's connection
solver. Sibling analyses `powered_rail.md` and
`detector_rail.md` already pin the shared core (support,
ascending geometry, waterlogging, cart contract); this file
pins what is plain-rail-specific — the 10-shape state space,
curve/T-junction connection rules, the redstone switch
behaviour — and records the shared gaps once, by reference,
instead of restating them. No state/tile/item ids are claimed;
allocation is the parent's. Counts asked: **20 states, 1 item,
2 tiles**. Sources: PrismarineJS minecraft-data 26.1 + 1.21.11
local dumps (read directly), Minecraft Wiki `Rail`. Conflict
order: official > structured dump > Wiki. The dump has no map
colour, connection algorithm, or cart physics; those are
Wiki-sourced and flagged where a Mojang/decompiled pull should
confirm constants before coding.

## 0. Verdict in one paragraph

The static row is trivial (0.7/0.7, transparent, no collision,
metal sound, map colour 0 NONE, always drops itself, recipe
6 iron ingots + stick → 16 — and unlike powered rail, its
ingredients already exist: `zc:iron_ingot` and stick are in
`zc-items`, so the recipe can resolve the day the item lands).
Its identity is the **shape solver**: 10 shapes (2 straight,
4 ascending, 4 curves) derived from neighbouring rails of any
type, with history-dependent junction states, plus one piece
of redstone behaviour no sibling has — a curved rail at a
T-junction **flips its curve when powered**, making plain rail
a redstone switch. Everything else (support pop, sloped-plane
geometry, waterlogged axis, minecart consumer) is the shared
rail-family work already analysed for powered/detector.
Landing plain rail alone as a flat north–south decoration
would fake the one thing it exists for; land it inside the
rail-family wave, solver first, curves exact, cart as recorded
consumer. `--` should wait for the cart or be an explicit
owner family-criteria call (§6).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified (26.1 and 1.21.11 identical shape): block id
222/221, **20 states** (26.1 states 5727–5746; 1.21.11
5526–5545), item id 836/835, hardness **0.7**, blast
resistance **0.7**, filterLight **0**, emitLight 0, bounding
box `empty` (no collision), material `mineable/pickaxe`,
**harvestTools absent** — no tool required, drops itself.
Default state is the second state in both dumps
(`defaultState` = min+1), consistent with a default shape of
`north_south` under the dump's state ordering [verify exact
default when encoding; do not assume index arithmetic].

Wiki infobox: renewable, stack 64, transparent, waterloggable,
not flammable, does not catch fire from lava, **map colour
0 NONE** (invisible on maps — same trap as powered rail; do
not clone an iron/grey colour), note instrument default harp,
sound type **metal**. Breaking: pickaxe fastest but **always
drops itself regardless of tool** — hand 1.05 s (21 ticks),
wooden pickaxe 0.55 s (11), stone 0.3 s (6), iron 0.2 s (4),
diamond 0.15 s (3), golden 0.1 s (2). Setting
`requires_correct_tool` would be wrong; the pickaxe tag is
speed-only, exactly as powered rail.

Recipe: 6 iron ingots (two side columns) + 1 stick (centre)
→ **16 rails**, crafting table. Both ingredients exist in
tree today; survival obtainability of iron ingots still waits
on smelting (ingot item was pulled forward in wave 23), so
the recipe is creative/`/give`-fed until the furnace lands —
recorded, not blocking. Natural sources: mineshaft track and
minecart-chest loot; structures absent.

Other identity facts: piston push reaction normal (pushed/
pulled; breaks and drops when the move leaves it unsupported);
mobs do not spawn on it; it is **not** a redstone conductor
and **not** a power source — its only redstone interaction is
*receiving* power to flip a junction curve (§1.3). Comparator
reads nothing. Fortune/Silk change nothing. Walking over it
has no effect; only minecarts read it.

### 1.2 States: shape × waterlogged, and the 10 shapes

Dump state properties, in order: `shape` enum of **10** —
`north_south`, `east_west`, `ascending_east`,
`ascending_west`, `ascending_north`, `ascending_south`,
`south_east`, `south_west`, `north_west`, `north_east` — and
`waterlogged` bool. 10 × 2 = 20. No `powered` axis: the
junction flip (§1.3) is encoded by *changing the shape state
itself*, not by a powered bit — a fact the solver design must
respect, because it means redstone input rewrites `shape`,
and neighbour re-derivation must not immediately undo the flip
while power is held.

Shape semantics (endpoint table the solver and cart both
need):

| Shape | Connects | Level |
|---|---|---|
| `north_south` | north + south | flat |
| `east_west` | east + west | flat |
| `ascending_east` | west (low) + east one up | slope |
| `ascending_west` | east (low) + west one up | slope |
| `ascending_north` | south (low) + north one up | slope |
| `ascending_south` | north (low) + south one up | slope |
| `south_east` | south + east | flat curve |
| `south_west` | south + west | flat curve |
| `north_west` | north + west | flat curve |
| `north_east` | north + east | flat curve |

Curves are always flat — a rail never turns and climbs in one
cell; ascending forms exist only on the straight axes. The
three sibling rails have only the first 6 shapes (never
curves), so every corner in any track is a plain rail, and the
solver must treat sibling rails as connectable neighbours that
themselves refuse to bend.

`waterlogged` is a real axis (placed into a water source =
waterlogged, contained source does not flow out, breaking
leaves the source). Allocate the full 20 now so ids never
move; wire mechanics with the waterlogging wave, same dormant
axis as leaves/roots/powered rail. A 10-state dry-only
allocation would be a permanent parity hole.

### 1.3 Connection rules: placement, junctions, the switch

`shape` is neighbour-derived with history, not player-chosen
facing and not a pure function of current neighbours. Wiki-
pinned rules (the acceptance floor; the exact algorithm is
decompiled `RailState`/`BaseRailBlock` territory [verify
before coding]):

- **Isolated placement (Java):** orients along the direction
  the player is facing (north–south or east–west straight).
  Bedrock always defaults north–south — do not port that.
  This needs player facing in the placement context, which
  `try_place` already has via look direction (piston/command
  precedent) but must quantise to the horizontal axis.
- **Beside an existing line:** a rail placed alongside a
  straight stretch (not at its end) takes the player's facing
  orientation rather than snapping onto the line; placed at
  the **end** of a line, it continues that line's direction.
- **Two neighbours:** straight or curve as needed to connect
  both, considering rails on the same level **and one up or
  one down** (the up/down cases produce ascending forms on
  straight axes, or flat curves whose far end steps down —
  carts can follow level/down corners; an up-corner buries
  the cart, a vanilla quirk to preserve, not fix).
- **T-junction (three neighbours):** the centre rail becomes
  a curve joining two of the three branches. Which two is
  determined by placement order/history. **Redstone switch:**
  powering the curved centre rail flips the curve to join the
  other pairing; unpowering flips it back. This is plain
  rail's only redstone behaviour and the reason junction
  shape cannot be purely neighbour-derived: while powered,
  the shape deliberately disagrees with the unpowered
  derivation, and a neighbour change must re-derive *with*
  the power input applied, not reset to the default pairing.
  Power inputs are the standard ones (adjacent component,
  strongly/weakly powered solid, pointing dust — dust
  direction inherits the wire-shape deviation recorded in
  `powered_rail.md` §2).
- **Four-way (four neighbours):** no crossroads connection
  exists. Placed into a 4-way with no curve it stays straight
  (carts pass through); the curved-intersection form always
  curves **south-to-east** (the south-east rule's placement
  face). A solver that "connects everything" fails here.
- **Ascending choice:** when several ascending options exist,
  preference order **west, east, south, north** (shared with
  siblings, pinned in `powered_rail.md` §1.2).
- **Re-orientation:** placing or removing a rail re-derives
  the shapes of connected neighbours (a straight can bend
  when a side rail appears; removing a branch can straighten
  a curve). But existing connections are *kept* where
  possible — shape is state with history, and a
  recompute-from-scratch pass over a whole track will
  silently rewrite player-built junctions Minecraft
  preserves. The solver must be incremental (placed/removed
  cell + its rail neighbours), never a global normaliser.
  Forbid the global pass in module docs.

Cart-facing consequences recorded for the cart engine (not
rail behaviour): a cart entering a T-junction curve from the
curve's back goes straight through; from either leg it
follows the curve; at ambiguous crossings the **south-east
rule** turns carts south/east; downhill wins at sloped
junctions; a block above the low end of a ramp blocks
descent but not ascent (ramp clearance). These belong to
cart physics reading shape endpoints — the endpoint table in
§1.2 is the contract.

### 1.4 Placement, support, geometry

Shared with siblings (full detail in `powered_rail.md` §1.5):
only on top of a full solid block (also hopper top,
upside-down slab/stairs tops, top trapdoor); never side/
bottom attached, though side-clicks can redirect onto the
top of the block under the destination cell; support loss
breaks it into its item; placed into water = waterlogged.

Model: flat textured plane floating **1/16** above the cell
floor, outline box **2/16** high over the footprint (Wiki
numbers; confirm against Mojang model assets before coding
[verify]). Two Faithful textures, both verified present in
the local f32/f64 reference trees: `rail` (straight, rotated
90° for east–west, sloped 45° for ascending with texture
stretched along the slope) and `rail_corner` (curve, rotated
to the four corner orientations). Cutout alpha, no tint,
light passes fully (filterLight 0), face occlusion none — it
must not cull the support block's top face. UV rotation by
shape is required; splitting into per-orientation tiles would
waste atlas (2 tiles + rotation is the correct ask).

### 1.5 Minecart behaviour (consumer spec, no cart exists)

Plain rail gives a cart no push and no brake: on flat track a
cart gradually slows from drag; slopes accelerate downhill /
decelerate uphill by gravity; curves redirect velocity along
the endpoint pair. Boost/brake/launch numbers live in
`powered_rail.md` §1.4; detector/activator contracts in their
analyses. No minecart entity, rail-riding physics, or
passenger system exists today (`EntityKind` is pig/zombie/
villager/item/falling-block), so until the cart engine wave,
plain rail is exact-but-inert track geometry. Do not fake
effects on item drops or players walking over it.

## 2. Current ZaCraftntion behaviour

- **Absent.** No rail states/item/tiles; `grep rail crates/`
  finds nothing relevant. Registry is at 682 states / 216
  tiles under concurrent parent work; this analysis claims no
  ids: the ask is **20 states, 1 item, 2 tiles**, no pulled-
  forward ingredients (iron ingot + stick already resolve).
- **Recipe readiness is better than siblings':** powered rail
  waited on `zc:gold_ingot` (since landed), detector on stone
  pressure plate (still absent), activator on iron ingot +
  redstone torch; plain rail's 6 iron + stick → 16 can land
  with the item. `needs_table: true` (3×3 shaped; count-model
  equivalent), result count 16 — check the recipe model
  handles count 16 (it should; verify in the wave).
- **Sim placement** (`zc-sim/src/interaction.rs`): precedents
  for look-derived orientation (piston/command), clicked-face
  axis (logs), support gate (sapling/ground plants/wheat).
  Rail placement needs: support gate (full top face below;
  redirect rule optional v1), player-facing quantisation for
  the isolated case, solver-chosen initial shape, and
  re-orientation edits to connected neighbours — the last is
  behaviour, triggered by neighbour change on place *and*
  remove, with sim only choosing the initial shape.
- **Behaviour** (`zc-behavior`): `neighbor_changed` schedules
  the cell, 6 neighbours, and second-hop reactive blocks;
  ground-plant support pop is the pop precedent. Rail needs a
  reactive arm (`is_redstone_reactive` / `update_delay` /
  `update_priority`) or junction flips and re-orientation
  never wake. The switch flip is a neighbour-update behaviour
  in Java (immediate); our redstone v1 is scheduled delay-1,
  giving a uniform +1 tick vs Minecraft — consistent with
  lamp/torch/powered-rail deviation; building the immediate
  seam is the shared sponge/dispenser decision, not rails'
  to smuggle in.
- **Mesher** (`zc-meshing`): axis-aligned boxes plus the
  `Cross` diagonal-quad special case. Rails need custom quad
  emission like `Cross`: flat quad, sloped quad, corner quad,
  UV rotation by shape (east–west straight, four corners).
  A wire-height box fake renders slab sides, cannot slope,
  and cannot curve. Vertex format already carries tile +
  flags; no format change needed.
- **Physics** (`zc-physics/src/shapes.rs`): `NonFull` extents
  duplicated from meshing. Rail wants targeting extents =
  2/16 slab, collision = none — reuse the cobweb split
  (`has_collision: false` + `NonFull`) if it expresses that.
- **Redstone queries** (`zc-behavior/src/redstone.rs`):
  weakly-powered-solid input and dust-pointing are missing
  (recorded in `powered_rail.md` §2/§3); the junction switch
  inherits both deviations. Fix weakly-powered in the shared
  query during the rail wave (lamp shares the bug).
- **Entities**: no minecart. §1.3/§1.5 cart rules are
  contract-only.

## 3. Gap table

| # | Gap | Severity | Notes |
|---|-----|----------|-------|
| 1 | Block absent: 20 states / item / 2 tiles | — | Faithful `rail` + `rail_corner` verified in f32/f64 |
| 2 | No connection/shape solver (any rail type) | High | History-dependent; curves + T-junction + 4-way SE rule; decompiled pull needed |
| 3 | Junction redstone switch unbuilt | High | Power rewrites shape; re-derivation must respect held power |
| 4 | No flat/sloped/corner quad geometry + UV rotation | High | Cross-quad precedent; box fake breaks slope + curve |
| 5 | Player-facing isolated orientation missing in placement | Med | Java rule; Bedrock NS default is the clone trap |
| 6 | Support gate + pop + neighbour re-orient on remove | Med | Plant-pop precedent; incremental solver only |
| 7 | Weakly-powered-solid input missing in shared query | Med | Switch inherits; lamp shares the bug |
| 8 | Dust-pointing rule unrepresentable (wire has no shape) | Med | Inherited deviation; dot dust would wrongly flip |
| 9 | No minecart entity/physics/passengers | High | §1.3/§1.5 numbers recorded; track inert without it |
| 10 | Waterlogged axis dormant | Low | Allocate 20 now, mechanics with waterlogging wave |
| 11 | Mineshaft generation/loot absent | Low | Crafting source ready (iron + stick exist) |

Clone traps to pin in tests: 10 shapes incl. 4 curves (only
plain rail curves — siblings must never emit curve shapes);
no `powered` axis (flip = shape rewrite); map 0 NONE; drops
itself by hand yet pickaxe-fastest; isolated placement
follows player facing (Java), not north–south (Bedrock);
4-way never cross-connects, curved form always south-east;
ascending preference W>E>S>N; curves always flat; not a
conductor/source (adjacent dust/lamp stays dark, power only
flips the curve); metal sound + harp instrument; corner is a
second tile + rotation, not four tiles.

## 4. Plan (dependency order)

1. **Rail core descriptor** (`zc-registry`, shared with
   siblings per `powered_rail.md` §4.1): `RailKind` table —
   plain 20 states `shape10×waterlogged`, siblings 24 each
   `powered×shape6×waterlogged`; const decode/encode
   (`rail_props`/`rail_state`), `is_rail`, shape endpoint
   table (§1.2) incl. ±1 y for ascending. Defs: hardness
   0.7, opacity 0, cutout, `NonFull`, no collision, pickaxe
   tag speed-only, props blast 0.7 / map 0 / metal sound /
   push normal / spawn-surface false / self-drop. Allocate
   all four kinds in one wave — the solver must see siblings
   to connect correctly, and ids are append-only.
2. **Geometry** (`zc-meshing` + physics extents): custom
   quads — flat (1/16 plane), sloped ascending, corner;
   UV rotation for east–west + four corners; `rail` vs
   `rail_corner` tile by shape class. Targeting 2/16 slab,
   collision none, both extents copies. Confirm plane/
   outline heights from Mojang model data [verify].
3. **Solver** (`zc-behavior`, new `rail.rs`): incremental
   connection on place/remove implementing decompiled rules
   (pull first; §1.3 Wiki rules are the acceptance floor):
   isolated facing, end-of-line continuation, two-neighbour
   straight/curve/ascending, T-junction pairing, 4-way SE,
   ascending preference, neighbour re-orientation, support
   predicate + pop-to-item. Sim placement: support gate +
   facing + initial shape only.
4. **Switch** (`zc-behavior/src/redstone.rs` + `rail.rs`):
   weakly-powered-solid in the shared query; rail reactive
   arm; step = if curved plain rail at a junction, shape :=
   pairing selected by current power input (flip on power,
   restore on unpower), re-derivation on neighbour change
   applies the same power-aware rule so held power is never
   undone by an unrelated neighbour edit. Record dust-dot
   deviation in code + report.
5. **Item/recipe** (`zc-items`): rail item (stack 64,
   self-drop already via schema), recipe 6 iron ingot +
   stick → 16, `needs_table: true`. Sibling items/recipes in
   the same pass if family wave (detector still blocked on
   stone pressure plate — record, do not fake).
6. **Minecart engine** (separate wave, `zc-entities` +
   physics): cart on rails, endpoint-table steering, curve/
   junction/SE-rule/downhill/ramp-clearance rules (§1.3),
   drag on plain rail, sibling boost/brake/detect/activate.
   Until then rail is exact-but-inert; say so in the report.
7. **Tests**: state decode round-trip all 20; siblings never
   emit curves; hand-break drops itself, pickaxe ticks
   11/6/4/3/2; isolated placement NS vs EW by facing;
   end-of-line continuation; two-neighbour curve (all four
   corners); ascending each direction + W>E>S>N preference;
   T-junction pairing + power flip + unpower restore + held
   power survives neighbour edit; 4-way straight and
   south-east curved forms; support pop drops item; neighbour
   removal straightens curve; adjacent lamp/dust not powered
   by rail; map colour 0; recipe → 16 resolves (guard test).

## 5. Architecture blockers

- **History-dependent shape**: not a pure neighbour function;
  save/replay store raw state ids so persistence is fine, but
  any "recompute all shapes" tool destroys player junctions —
  forbid it in module docs. The switch makes this sharper:
  shape encodes power state with no powered bit to audit.
- **Immediate vs scheduled update**: Java flips/re-orients on
  neighbour update; ours is scheduled delay-1 (+1 tick,
  consistent with existing redstone deviation). The immediate
  seam is shared with sponge/dispenser — owner decision, not
  a rail-local hack.
- **Wire connection shape**: dust-pointing switch input
  cannot be exact until redstone wire gains connection
  states. Rail inherits the deviation; wire is its own wave.
- **Solver ownership**: connection logic reads neighbours of
  all four rail kinds and edits neighbours — behaviour crate
  (registry+world) is the right home; sim must not grow a
  second solver for placement beyond initial shape, or the
  two will diverge.
- **Cart physics ownership**: steering constants belong to
  the cart engine reading shape endpoints, never to rail
  behaviour pushing entities — behaviour has no entity
  dependency and must not gain one for this.

## 6. Owner questions

1. Rail family wave (all four kinds' states/geometry/solver
   at once) vs plain rail alone? Recommend family: solver
   correctness needs siblings present; plain alone still
   needs the whole solver.
2. Allocate full 20 incl. waterlogged now (recommended,
   dormant axis like leaves) vs 10 dry-only?
3. Scheduled switch flip (+1 tick, consistent with
   lamp/torch) vs building the immediate-update seam now
   (shared with sponge/dispenser)?
4. `--` criteria: hold until minecart consumer exists
   (recommended — carrying carts is the block's identity), or
   family criteria (states/solver/switch/geometry exact,
   cart as recorded deferral)?
5. Accept Wiki rules (§1.3) as acceptance floor with
   decompiled verification of the connection algorithm +
   model heights before coding, or full Mojang pull first?
