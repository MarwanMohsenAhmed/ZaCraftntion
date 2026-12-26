# Oak fence gate — deep analysis (fence-gate family representative)

Status: studied 2026-12-26. `oak_fence_gate` is absent from ZaCraftntion:
no states, item, recipe, hand/redstone toggling, `in_wall` derivation, or
gate geometry anywhere in `crates/` (`grep fence crates/` is empty).
BLOCK-LIST line 388 is unmarked. This document is analysis only: it
allocates no IDs, changes no code or BLOCK-LIST, and does not claim the
block is done (`--`).

Landing oak alone needs **32 states, 1 item, 0 new tiles** (vanilla and
Faithful reuse the `oak_planks` texture on every model face; verified
present in both Faithful clones, and no `oak_fence_gate.png` exists in
either — only bamboo has a dedicated gate tile). The full family is
**12 gate blocks × 32 states = 384 states** in the 26.1 dump (oak,
spruce, birch, jungle, acacia, cherry, dark oak, pale oak, mangrove,
bamboo, crimson, warped). There is **no nether brick fence gate** —
that asymmetry with the 13-block fence family is vanilla, not an
omission. This must land as a descriptor-driven family sharing the
multi-box shape engine fences/stairs/walls/panes are waiting on, plus
two seams fences don't need: use-on-block toggling and immediate
redstone reaction.

Target edition: **Java Edition**.

Sources used:

- Minecraft Wiki, "Fence Gate": <https://minecraft.fandom.com/wiki/Fence_Gate>
- Local PrismarineJS `minecraft-data` dumps (1.21.11 and 26.1
  `blocks.json` / `items.json`), used as reference facts only
- `docs/blocks/analysis/oak_fence.md` (connection partner, shared shape
  engine) and `oak_planks.md` (family table, recipe, fuel)
- Current ZaCraftntion code (`zc-registry`, `zc-sim`, `zc-behavior`,
  `zc-meshing`, `zc-physics`, `zc-items`)

## Verdict

A fence gate is a door and a fence in one cell, and it needs three
systems that do not exist yet:

1. **State-dependent multi-box geometry with split outline/collision.**
   Closed: a barrier whose collision is **1.5 blocks tall** (unjumpable,
   entities stand half a block above the visual top) while the outline
   is 1 block. Open: **no collision at all** — walk straight through,
   model halves swung to the sides — but still targetable. `in_wall`
   lowers model and shapes by 3/16. Every shape consumer today assumes
   one `BoxExtents`/`Aabb` per cell inside `[0,1]^3`
   (`crates/zc-physics/src/shapes.rs`, `non_full_extents` in
   `crates/zc-meshing/src/mesher.rs:70`, duplicated tables), so a 1.5
   collision height and an open-state empty collision with a non-empty
   outline are both inexpressible. Landing it on `NonFull` would be the
   lever/candle fake class: a floating stretched cube that blocks
   passage when "open".
2. **Use-on-block toggling with player-relative facing.** Right-click
   opens/closes; opening by hand always swings **away from the player**
   (facing flips if the player stands on the facing side). `try_place`
   (`crates/zc-sim/src/interaction.rs:70`) hard-codes exactly one such
   interaction — the lever — with no sneak-bypass, no held-item
   distinction, and no player-position input. The gate is a proving
   customer for the general use-on-block seam (door, trapdoor, button,
   sign edit, candle, workstation GUIs all queue behind it).
3. **Immediate redstone reaction with a powered/open split.** Power
   opens the gate the same tick, depowering closes it the same tick,
   but `powered` and `open` are separate bits: a powered gate closed
   by hand **stays closed** until the signal turns off and on again
   (edge-triggered, not level-triggered). `neighbor_changed`
   (`crates/zc-behavior/src/lib.rs:677`) is schedule-only (delay-1),
   and `is_redstone_reactive` (`crates/zc-behavior/src/redstone.rs:12`)
   does not include gates, so even a delay-1 reaction has no hook.

What already works and must be reused: oak planks tile and props row
(hardness 2.0 / blast 3.0, map 13 WOOD, wood sound, ignite 5 / burn 20
are identical for gate and planks), axe-fastest with no harvest gate,
the recipe engine (4 sticks + 2 planks → 1 is representable today;
both ingredients exist), fuel table (300 ticks), `is_lamp_powered` as
the neighbour-signal query shape, the descriptor-family pattern from
`WOOD_SPECIES` / `LEAVES_SPECIES`, and jump ~1.26 + step-assist 0.6 in
`zc-physics` (a correct 1.5 collision is genuinely unjumpable).

## 1. Minecraft specification

### 1.1 Identity and static properties (oak)

| Property | Java Edition oak fence gate |
|---|---|
| Block states | `facing` ×4 (north/south/west/east) · `in_wall` ×2 · `open` ×2 · `powered` ×2 = **32** |
| Defaults | `facing=north`, `in_wall=false`, `open=false`, `powered=false` |
| Dump identity | 26.1 block 369, states 8646–8677, item 822; 1.21.11 block 368, states 8445–8476 — identical shape/hardness in both |
| Item form | `oak_fence_gate`, stack 64 |
| Hardness / blast resistance | 2.0 / 3.0 (identical to oak planks and oak fence) |
| Tool | Axe fastest; **no harvest gate** — hand breaks and drops itself |
| Light emission / filtering | 0 / 0 — light passes through the gaps |
| Map colour | 13 WOOD (per-species, same table as planks/fence) |
| Sound | Wood (per-species: bamboo BambooWood, cherry CherryWood, crimson/warped their own); open/close creak audible to 16 blocks |
| Flammable | Yes, ignite 5 / burn 20 (overworld woods; crimson/warped/bamboo not flammable `[verify bamboo]`) |
| Fuel | 300 ticks (overworld wooden gates; crimson/warped/bamboo are **not** fuel) |
| Note-block instrument | Bass (wooden gates; per-material field, never derived from sound group) |
| Waterloggable | **No** — no `waterlogged` property (contrast fence). Placing into water displaces it; closed gate blocks fluid flow `[verify open-gate fluid pass-through]` |
| Push reaction | Normal (pistons push/pull gates; a powered gate moved somewhere unpowered keeps its state until it receives a redstone update) |
| Redstone | Mechanism (consumer), not a conductor, no comparator output; components cannot sit on top |
| Tags | `fence_gates`, `mineable/axe` `[verify wooden-gate tag name]` |
| Renewable | Yes (wood) |

Family note: the 12 gates share the 32-state shape and differ only in
the static row (map, sound, flammability, fuel, base tile) plus recipe
planks species. Bamboo is the texture exception
(`bamboo_fence_gate.png` + particle variant in both Faithful packs);
every other species reuses its planks tile, so the family needs at
most 1 new tile. Descriptor row: base tile key, map colour, sound,
ignite/burn, fuel, instrument — hardness/blast/tool are uniform 2.0 /
3.0 / axe-no-gate across all 12 (dump-verified).

### 1.2 State semantics

- `facing` — horizontal direction the gate faces: toward the placing
  player at placement (regardless of neighbouring fences), and after a
  hand-open, the direction it swung toward. The gate plane is
  perpendicular to `facing`: a gate facing north/south sits in an
  east–west fence line. This is the bit fences test when deciding to
  connect (see `oak_fence.md` §1.3 rule 2).
- `open` — passage state. Closed = 1.5-high barrier; open = no
  collision, model halves swung aside. Toggled by hand, by redstone
  edges, and by wind charges (breeze/dispenser — no such entity/item
  yet, record as deferred consumer).
- `powered` — last redstone signal level seen. Kept separate from
  `open` precisely so hand-closing a powered gate sticks until the
  next signal edge (§1.4).
- `in_wall` — derived, never player-chosen: true when a **wall** block
  (cobblestone wall family, `#walls`) is adjacent along the gate's
  axis (either side), lowering model + outline + collision by 3/16 so
  the gate aligns with the wall's lower rail height. Recomputed on
  placement and neighbour change. Known vanilla quirk: in a row of
  3+ gates between walls, only the end gates get `in_wall`; the middle
  ones stay raised (gates don't count as walls for each other). Pin
  this in tests rather than "fixing" it.

### 1.3 Placement and connection behaviour

- Placed facing **toward the player**, whatever the surrounding fences
  are doing — standing on the wrong side gives a gate facing along the
  fence line, which fences then refuse to connect to. No support
  needed: gates float in mid-air, hang under blocks, stack.
- Wooden fences, nether brick fences, and walls connect to gates
  (fence side of the rule in `oak_fence.md` §1.3); glass panes and
  iron bars do **not**. The gate itself stores no connection bits —
  only `in_wall` is neighbour-derived.
- Recipe: 4 sticks + 2 matching planks (stick-plank-stick ×2 rows,
  table required) → 1 gate. Planks species must match; sticks are
  species-agnostic (already true in our recipe engine).

### 1.4 Interaction and redstone (the identity of the block)

- **By hand:** use toggles `open`. Opening always swings away from the
  player: if the player is on the side `facing` points to, `facing`
  flips to the opposite direction as it opens. Closing keeps `facing`.
  Sneaking bypasses the toggle and places the held block instead
  (general use-on-block rule). Opening/closing is instant and does not
  push entities standing in the swing space.
- **By redstone:** any adjacent power component (including above and
  below), powered block, repeater/comparator facing the gate, or dust
  pointing into it (or a directionless dust dot beside it) activates
  it. On the rising edge (`powered` false→true): `powered=true`,
  `open=true`. On the falling edge: `powered=false`, `open=false`.
  Both **immediate, same tick** — no delay. Because the reaction is
  edge-triggered on `powered`, hand-closing while powered leaves
  `open=false, powered=true` until the signal cycles.
- **Pistons** move gates normally; the moved gate does not re-evaluate
  power until a neighbour update reaches it (stale `powered`/`open`
  is observable vanilla behaviour, not a bug to pre-empt).
- **Mobs:** closed gate is a barrier most mobs cannot jump and hostile
  mobs cannot see through (unless already targeting); villagers and
  similar can open gates in pathfinding `[verify exact mob set when
  pathfinding lands]`. Spiders climb over regardless. No lead
  attachment (that is fence-only).

### 1.5 Exact geometry (sixteenths, facing north/south shown)

- Closed model: two end posts plus two horizontal rails spanning the
  cell, in the plane `z 6–10`, full width `x 0–16`, height `y 0–16`
  `[verify post widths and rail heights against Mojang model JSON
  before coding — same verification oak_fence.md §6 owes for rails]`.
- Open model: the two halves swung 90° to lie along the cell sides
  (planes at `x 0–2` / `x 14–16` extending in `z`), still `y 0–16`.
- `in_wall` variants: everything above shifted down 3 (`y −3–13`).
- **Outline (targeting):** closed = the `z 6–10` slab, height 16
  (13 in wall); open = the swung-aside halves. Targetable in both
  states — you click an open gate to close it.
- **Collision:** closed = same footprint, height **24** (1.5 blocks;
  21 in wall, i.e. top at 1.3125 — still unjumpable); open = **empty**.
  Outline ≠ collision in both states, and collision extends above the
  cell — neither is representable in today's `[0,1]^3` single-AABB
  shape tables.
- Texture: planks tile on all faces with sub-box UV crops. No
  dedicated oak gate texture in vanilla or Faithful.

## 2. Current ZaCraftntion state

- **Absent entirely.** `grep fence crates/` returns nothing; BLOCK-LIST
  has `oak_fence_gate` unmarked at line 388, the other 11 gates later
  in registry order. No item, recipe, or creative-inventory entry.
- **Shape system cannot express it.** `BlockShape` is
  Empty/FullCube/SlabBottom/SlabTop/NonFull/Cross
  (`crates/zc-registry/src/lib.rs:132`). `NonFull` resolves to one box
  via duplicated tables (`non_full_extents` in meshing,
  `non_full_shape` in `crates/zc-physics/src/shapes.rs:11`, centred
  8/16 fallback). `has_collision` is a per-state bool, so open/closed
  collision could be faked per state — but the closed 1.5 height, the
  `in_wall` −3/16 shift, the rotated open halves, and outline≠collision
  cannot. A gate landed on `NonFull` renders/collides as a floating
  cube and blocks the passage when open: exactly the "small blocks
  look like full blocks" complaint already raised for candles/levers.
- **No use-on-block seam.** `try_place`
  (`crates/zc-sim/src/interaction.rs:70`) special-cases the lever
  toggle inline, before hotbar validation, with no sneak-bypass and no
  player-side input. Gate toggling needs player position relative to
  `facing` (swing-away flip) — data the current arm never receives.
- **No immediate redstone reaction.** `neighbor_changed`
  (`crates/zc-behavior/src/lib.rs:677`) only schedules delay-1 steps;
  `is_redstone_reactive` (`redstone.rs:12`) covers wire/torch/lamp and
  friends, not gates. `is_lamp_powered` is the right signal query to
  reuse for the edge test, but a delay-1 gate visibly lags a lever
  flip by a tick and breaks the hand-close-while-powered pin if
  `powered`/`open` are collapsed into one bit.
- **No neighbour-derived state.** `in_wall` recompute has the same
  hole as fence connections: nothing recomputes a block's own state
  from neighbours at edit time. Walls themselves are also absent, so
  `in_wall` has no producer until the wall family lands — allocate the
  bit now (append-only), derive it when walls exist.
- **Reusable today:** oak planks tile/props, recipe engine
  (ingredients + count + `needs_table`), fuel table, descriptor-family
  pattern, `is_lamp_powered` signal query, piston push machinery
  (Normal reaction), jump/step numbers making 1.5 unjumpable,
  append-only state allocation, creative inventory (needs variant
  hiding for 32 states/species).

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/item/recipe | 32 states, stack-64 item, 4 sticks+2 planks→1 | absent | blocker |
| Geometry | posts+rails multi-box, open halves swung, cropped UVs | single-box NonFull + fallback cube | blocker (identity) |
| Collision | closed 1.5 high, open empty, in_wall −3/16 | one `[0,1]^3` box, outline=collision | blocker (identity) |
| Hand toggle | use opens away from player, sneak bypasses | lever-only hard-code, no sneak/player-side | blocker (identity) |
| Redstone | same-tick edge reaction, powered≠open | schedule-only delay-1, gate not reactive | blocker (identity) |
| `in_wall` | derived from adjacent walls, 3-gate quirk | no derived state, no walls | shared deferral |
| Fence/wall connection | fences+walls connect, panes/bars don't | no fences/walls/panes yet | shared deferral |
| Wind charge toggle | breeze/dispenser toggles gate | no wind charge | deferred consumer |
| Mob behaviour | sight blocked closed, villagers open | no pathfinding/sight model | deferred consumer |
| Family | 12 gates, bamboo tile exception | none | descriptor wave |
| Creative inventory | 1 entry/species | would flood 32/species | must hide variants |

## 4. Implementation plan (dependency order)

1. **Shared multi-box shape model** (`zc-registry` or a shapes module
   both meshing and physics consume): state → small static list of
   boxes, separate outline and collision lists, collision allowed
   above `y=1`. Same foundation as `oak_fence.md` step 1 — gates,
   fences, stairs, walls, panes, bars, doors, rails all wait on it.
   Do not land gates on a third extents table.
2. **Immediate neighbour-update seam** at edit application: after any
   edit, recompute derived bits (`in_wall`) and fire redstone edge
   reactions (gate `powered`/`open`) in the same tick. Shared with
   fence connections, stairs shape, sponge, dispenser, note block,
   beds. Delay-1 scheduling is a labelled deviation, not parity.
3. **Use-on-block seam** in `zc-sim`: right-click dispatch by target
   block kind with player position/facing and sneak state, falling
   through to placement when sneaking or when the target has no use
   action. Migrate the lever arm onto it; gate toggle is the second
   customer, door/trapdoor/button follow.
4. **Gate family descriptor** (12 rows as in §1.1) + state allocation:
   32 states/species (`facing`×`in_wall`×`open`×`powered`), item and
   recipe per species, fuel/flammable per row, creative-inventory
   variant hiding. No waterlogged decision needed — gates have no
   such property in vanilla, which makes this family cheaper than
   fences on that axis.
5. **Placement + toggle logic:** facing toward player at placement;
   hand-open swing-away flip; redstone edge rule
   (`powered` changes ⇒ `open = powered`, otherwise untouched);
   `in_wall` derivation once walls exist (bit allocated from day one,
   constant false until then, quirk pinned in tests).
6. **Meshing:** post/rail boxes per facing/open/in_wall with sub-box
   UV crops of the planks tile (bamboo gate tile for bamboo).
   **Physics/raycast:** collision height 24 closed / empty open,
   outline per §1.5, from the same box list as meshing (agreement
   test, farmland-drift lesson).
7. **Test matrix:** place facing player from 4 sides; gate in fence
   line connects, gate along line doesn't; hand-open swings away from
   both sides, close keeps facing; sneak-place against gate doesn't
   toggle; lever/wire/dust-dot/repeater power opens same tick,
   depower closes same tick; hand-close while powered stays closed
   until signal cycles; piston-moved powered gate keeps state until
   update; player cannot jump closed gate, walks through open gate,
   stands 1.5 high on closed gate; `in_wall` lowers beside wall,
   middle of 3-gate row stays raised; hand-break drops; recipe count
   1; save/load round-trip of all four bits; replay hash stable.

## 5. Owner questions

1. Land gates in the same wave as fences (shared shape engine, gates
   add toggle+redstone), or fences first as the proving case and gates
   immediately after? Gates are the cheapest proving case for the
   use-on-block seam if that seam is wanted early.
2. `--` criteria: recommended only after geometry + 1.5/empty
   collision + hand toggle + same-tick redstone edge + test matrix
   land and Marwan's visual verdict on the post/rail model;
   `in_wall` derivation, wind-charge toggle, and mob pathfinding
   recorded as deferred consumers, not blockers — or is `in_wall`
   required for `--` since the bit is allocated?
3. Immediate-seam scope: gate redstone reaction is observable at
   delay-1 (lever flip, gate opens a tick late). Accept delay-1 as a
   labelled interim deviation to land gates sooner, or hold gates
   until the immediate seam exists?

## 6. Uncertainties flagged, not invented

- Exact post widths / rail heights / open-half boxes — verify against
  Mojang model JSON before coding (shared with `oak_fence.md` §6).
- Closed collision footprint (`z 6–10` slab vs full cell) and
  `in_wall` collision top (21/16) — verify against decompiled
  `FenceGateBlock` shapes.
- Open-gate fluid behaviour (flow-through vs blocked) and closed-gate
  fluid blocking — pin when fluid/gate interaction is coded.
- Bamboo gate flammability/fuel and cherry/crimson/warped sound rows —
  verify per-species when the descriptor table is written.
- Exact mob set that opens gates / sight-blocking rule — pin when
  pathfinding and mob sight land.
- Wooden-gate tag name and whether gates are in any `wooden_*` tag —
  verify against the tag dump before wiring consumers.
