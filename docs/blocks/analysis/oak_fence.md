# Oak fence — deep analysis (fence family representative)

Status: studied 2026-12-26. `oak_fence` is absent from ZaCraftntion: no
states, item, recipe, connection solver, or fence geometry anywhere in the
tree. This document is analysis only: it allocates no IDs, changes no code
or BLOCK-LIST, and does not claim the block is done (`--`).

Landing oak alone needs **32 states, 1 item, 0 new tiles** (the existing
Faithful `oak_planks` tile is reused on every face, exactly as vanilla
reuses the planks texture). The full family is **13 fence blocks × 32
states = 416 states** in the 26.1 dump (12 wooden + nether brick), so this
must land as a descriptor-driven family sharing one connection/geometry
engine — the same multi-box + neighbour-derived-state machinery stairs,
walls, panes, iron bars and rails are waiting on. Fence gates are a
separate 13-block family with their own analysis; they appear here only
as connection partners.

Target edition: **Java Edition**.

Sources used:

- Minecraft Wiki, "Fence": <https://minecraft.fandom.com/wiki/Fence>
- Local PrismarineJS `minecraft-data` dumps (1.21.11 and 26.1
  `blocks.json`), used as reference facts only
- Current ZaCraftntion code (`zc-registry`, `zc-sim`, `zc-behavior`,
  `zc-meshing`, `zc-physics`, `zc-items`, `zc-lighting`, `zc-ui`)

## Verdict

Oak fence looks like a thin wooden post and is actually three missing
systems wearing one name:

1. **Connection-derived state.** Four booleans (`north/east/south/west`)
   are recomputed from the horizontal neighbours on placement and on
   **every** neighbour change, immediately, same tick. `neighbor_changed`
   in `zc-behavior` is schedule-only today, so a delay-1 recompute would
   show a visibly disconnected fence for a tick and diverge replay
   hashes — the same immediate-update seam stairs, sponge, dispenser,
   note block and beds need.
2. **Multi-box geometry with split outline/collision.** The model is a
   centre post plus two horizontal rails per connected side (up to 9
   boxes). The targeting outline is 1 block tall; the **collision box
   is 1.5 blocks tall** — that extra half block is the entire point of
   the block (nothing jumps a fence). Every shape consumer in the tree
   assumes one `BoxExtents`/`Aabb` per cell, and meshing/physics keep
   duplicated `NonFull` extents tables that already drifted once
   (farmland). Fences must not add a third copy.
3. **A connection predicate with family rules.** Wooden fences connect
   to wooden fences of *any* species, to fence gates, and to sturdy
   solid faces — but **not** to nether brick fences, and nether brick
   fences connect back only to their own kind and gates. There is no
   sturdy-face predicate anywhere in the tree yet (shared hole with
   wall torch, ladder, pressure plate, door support).

What already works and must be reused: oak planks (state 10, tile 12 in
both Faithful packs), the planks props row (blast 3, map 13, wood sound,
ignite 5 / burn 20), axe tool tag with no harvest gate, the recipe
engine (4 planks + 2 sticks → 3 is representable today; sticks and
planks both exist), fuel table, and the descriptor-family pattern from
`WOOD_SPECIES` / `LEAVES_SPECIES`. Player jump is ~1.26 blocks and
step-assist is 0.6 in `zc-physics`, so a correct 1.5 collision height is
genuinely unjumpable with no other changes.

## 1. Minecraft specification

### 1.1 Identity and static properties (oak)

| Property | Java Edition oak fence |
|---|---|
| Block states | `north` ×2 · `east` ×2 · `south` ×2 · `west` ×2 · `waterlogged` ×2 = **32** |
| Defaults | all connections `false`, `waterlogged=false` (isolated post) |
| Dump identity | 26.1 block 284, states 6965–6996; 1.21.11 block 283, states 6764–6795 |
| Item form | `oak_fence`, stack 64 |
| Hardness / blast resistance | 2.0 / 3.0 (identical to oak planks) |
| Tool | Axe fastest; **no harvest gate** — hand breaks and drops |
| Light emission / filtering | 0 / 0 — transparent to light, gaps in the model |
| Map colour | 13 WOOD (per-species, same table as planks/stairs) |
| Sound | Wood (per-species: bamboo fence BambooWood, cherry CherryWood, crimson/warped their own) |
| Flammable | Yes, ignite 5 / burn 20 (overworld woods; crimson/warped/bamboo not flammable `[verify bamboo]`) |
| Fuel | 300 ticks (overworld wooden fences; crimson/warped/bamboo are **not** fuel) |
| Note-block instrument | Bass (wooden fences; nether brick fence is bass drum — per-material field, never derived from sound group) |
| Waterloggable | Yes — contained water source |
| Push reaction | Normal (pistons push/pull fences; connections recompute after the move) |
| Redstone | Not a conductor (not a full cube); components cannot sit on top of the post |
| Tags | `fences`, `wooden_fences`, `mineable/axe` (item: `fences`, `wooden_fences`) |
| Renewable | Yes (wood) |

Family note: the 12 wooden fences share the 32-state shape and differ
only in the static row (map, sound, flammability, fuel, base tile) plus
recipe planks species. **Nether brick fence is the odd one**: hardness
2.0, blast 6.0, pickaxe-fastest with any-pickaxe harvest gate, map 28
COLOR_RED, stone sound, non-flammable, not fuel, recipe 4 nether bricks
+ 2 nether brick items → **6**, and the connection asymmetry in §1.3.
The descriptor row is therefore: base tile key, hardness, blast, tool +
tier + gate, map colour, sound, ignite/burn, fuel, instrument, and a
`connects_to_wooden` / family-class flag — never a species-name string
check at connection time.

### 1.2 State semantics

- `north/east/south/west` — whether a rail pair extends toward that
  neighbour. Derived, never player-chosen; recomputed on placement and
  on every horizontal neighbour change. Vertical neighbours never
  affect connections (a fence stacked on a fence is just two posts).
- `waterlogged` — contained water source; set by placing into water or
  bucketing, cleared by empty bucket. No waterlogging mechanics exist
  in the tree yet (shared deferral with slabs/stairs/panes/roots).

### 1.3 Connection rules (the identity of the block)

A fence connects toward a horizontal neighbour when any of these holds:

1. The neighbour is a fence of the **same class**: wooden fences connect
   to wooden fences of any species (oak connects to spruce, crimson,
   bamboo, …); nether brick fence connects only to nether brick fence.
   Wooden ↔ nether brick never connect — the visible gap between them
   is small enough that mobs cannot pass but players can, a known
   vanilla quirk that falls out of the collision boxes, not a rule.
2. The neighbour is a **fence gate** whose facing axis is perpendicular
   to the connection direction (a gate in a north–south fence line
   faces east/west). Both classes connect to gates, including nether
   brick fence to wooden gates. A gate facing along the line does not
   connect `[verify exact facing test against decompiled CrossBlock]`.
3. The neighbour presents a **sturdy full side face** toward the fence
   (stone, planks, dirt, …), with the vanilla exception list: leaves
   and other non-sturdy blocks do not connect `[verify exception table
   — same sturdy-face predicate wall torch/ladder/plate need, with
   per-consumer exceptions]`.

Connections are symmetric for fence↔fence and fence↔gate (both sides
recompute), but fence→solid is one-way data: the solid block stores
nothing. Removing or piston-moving any neighbour must recompute the
fence in the same tick.

### 1.4 Exact geometry (post + rails, sixteenths)

- Centre post: `x 6–10, z 6–10, y 0–16`.
- Per connected side, two rails spanning from post to cell edge, e.g.
  north: `x 6–10, z 0–6`, at `y 6–9` and `y 12–15` `[verify rail
  heights against Mojang model JSON before coding]`.
- **Outline (targeting) shape:** union of post + rails, height 16.
- **Collision shape:** same footprint union, height **24** (1.5 blocks).
  This is what makes fences unjumpable and keeps penned mobs in;
  spiders climb over regardless (climbing is a mob ability, and no
  spider exists yet).
- Light: filterLight 0; the post does not meaningfully occlude. Scalar
  opacity 0 is the correct first cut, unlike stairs.
- Texture: planks tile on all faces with sub-box UV crops (post faces
  show the middle 4/16 of the texture). No dedicated fence texture
  exists in vanilla or Faithful for oak — only bamboo has
  `bamboo_fence.png` (and particle variants), so the family needs at
  most 1 new tile (bamboo) and oak needs 0.

### 1.5 Behaviour

- **Barrier:** 1.5 collision height; players and most mobs cannot jump
  it without Jump Boost or a boost block. Carpet/slab on top lowers
  the effective jump. Entities can stand on top of the post.
- **Lead attachment:** mobs can be leashed to a fence (lead item +
  leashed-mob system absent; record the consumer, don't fake it).
- **Generation:** oak fences generate in mineshaft supports and
  stronghold library railings/chandeliers; dark oak in woodland
  mansions. No structures exist yet.
- **Crafting:** 4 matching planks + 2 sticks (plank-stick-plank ×2
  rows, table required) → 3 fences. Planks species must match; sticks
  are species-agnostic (already true in our recipe engine).
- **Breaking:** drops itself with any tool; axe fastest. Explosion,
  piston push/pull and fluid flow treat it as a normal non-full block;
  water does not wash it away (unlike torches/plants).
- **Support:** none needed — fences float, hang under blocks, and
  stack. No support-pop rule (contrast wall torch/ladder).

## 2. Current ZaCraftntion state

- **Absent entirely.** `grep fence crates/` returns nothing; BLOCK-LIST
  has `oak_fence` unmarked at line 303, the other 12 fences and 13
  gates scattered later in registry order.
- **Shape system cannot express it.** `BlockShape` is
  Empty/FullCube/SlabBottom/SlabTop/NonFull/Cross
  (`crates/zc-registry/src/lib.rs:132`). `NonFull` resolves to a single
  box via duplicated tables: `non_full_extents` in
  `crates/zc-meshing/src/mesher.rs:70` and `non_full_shape` in
  `crates/zc-physics/src/shapes.rs:11`, with a centred 8/16 fallback.
  A fence landed on that would render/collide as a floating cube —
  exactly the "small blocks look like full blocks" complaint already
  raised for candles/levers. Outline ≠ collision height has no
  representation at all today.
- **No neighbour-derived state.** `neighbor_changed`
  (`crates/zc-behavior/src/lib.rs:677`) only schedules future steps;
  nothing recomputes a block's own state from neighbours at edit time.
  `try_place` (`crates/zc-sim/src/interaction.rs:70`) places the raw
  selected state with per-family arms (logs, leaves, pistons) but no
  connection solver arm.
- **No sturdy-face predicate.** Nothing in registry/physics answers
  "does this block present a sturdy full face on side X" — the shared
  hole from wall-torch, ladder, pressure-plate and door analyses.
- **Reusable today:** oak planks state 10 / tile 12, planks props arm,
  recipe engine (ingredients + count + `needs_table`), fuel table,
  descriptor-family pattern, step-assist 0.6 + jump ~1.26 (so 1.5
  collision is unjumpable), append-only state allocation, creative
  inventory (needs variant hiding for 32 states/species).

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/item/recipe | 32 states, stack-64 item, 4 planks+2 sticks→3 | absent | blocker |
| Connection solver | immediate recompute, class rules, gate facing test, sturdy faces | no derived state, no sturdy predicate | blocker (identity) |
| Geometry | post+rails multi-box, cropped UVs | single-box NonFull + fallback cube | blocker (identity) |
| Collision height | 1.5 blocks, outline 1.0 | one box for both, max 1.0 | blocker (identity) |
| Waterlogged | contained source | no waterlogging anywhere | shared deferral |
| Lead attachment | leash mobs to fence | no lead/leash system | deferred consumer |
| Generation | mineshaft/stronghold/mansion | no structures | deferred |
| Family | 13 fences, nether-brick asymmetry | none | descriptor wave |
| Creative inventory | 1 entry/species | would flood 32/species | must hide variants |

## 4. Implementation plan (dependency order)

1. **Shared multi-box shape model** (`zc-registry` or a shapes module
   both meshing and physics consume): state → small static list of
   boxes, with separate outline and collision lists. This retires the
   duplicated `NonFull` tables and is the same foundation stairs,
   walls, panes, bars, doors and rails need. Do not land fences on a
   third extents table.
2. **Immediate neighbour-update seam** at edit application: after any
   edit, recompute derived states of the edited cell and horizontal
   neighbours in the same tick (fences, stairs shape, pane/bar
   connections; later sponge/dispenser/note/bed). Delay-1 scheduling is
   a labelled deviation, not parity.
3. **Sturdy-face predicate** in registry (per-face sturdy mask +
   exception data), shared with wall torch/ladder/plate/door support;
   fence connection uses it with its own exception list.
4. **Fence family descriptor** (13 rows as in §1.1) + state allocation:
   32 states/species, connection bits + waterlogged; decide waterlogged
   allocation now vs later (append-only one-way choice, shared with
   stairs/slabs). Item per species, recipe per species, fuel/flammable
   per row, creative-inventory variant hiding.
5. **Connection solver** as a pure function of the 4 neighbours
   (class rule + gate facing + sturdy face), called from placement and
   the immediate seam; piston move/explosion/setblock paths must all
   funnel through edit application so recompute cannot be skipped.
6. **Meshing:** post + rail boxes with sub-box UV crops of the planks
   tile; per-box face culling against neighbours (rail end faces hide
   against connected fences/solids). **Physics/raycast:** collision
   union at height 24, outline union at height 16, from the same box
   list as meshing (agreement test, farmland-drift lesson).
7. **Test matrix:** isolated post; straight/corner/T/cross lines;
   mixed-species line connects; wooden↔nether-brick gap; gate in line
   connects, gate along line doesn't; fence against stone connects,
   against leaves doesn't; neighbour removal/piston move recomputes
   same tick; player cannot jump 1.5, can stand on post; mob pen
   holds; hand-break drops; recipe count 3; save/load round-trip of
   connection bits; replay hash stable.

## 5. Owner questions

1. Land fences inside the shared multi-box/connection wave with stairs
   and walls (recommended), or oak fence alone first as the proving
   case? Fence is arguably the cheapest proving case: solver is
   simpler than stairs shape, geometry is boxes only, tile already
   exists.
2. Allocate `waterlogged` states for the family now (32/species) or
   dry-only 16/species with a named deferral? Append-only makes this
   one-way; stairs/slabs/panes share the decision.
3. `--` criteria: recommended only after solver + geometry + 1.5
   collision + test matrix land and Marwan's visual verdict on the
   post/rail model; lead attachment and generation recorded as
   deferred consumers, not blockers.

## 6. Uncertainties flagged, not invented

- Rail box heights (`y 6–9` / `12–15`) and post width (6–10) from
  model memory — verify against Mojang model JSON / data pull.
- Gate connection facing test and sturdy-face exception list (leaves,
  slabs, stairs as neighbours) — verify against decompiled
  `CrossBlock`/`FenceBlock` before coding.
- Bamboo fence flammability/fuel and cherry/crimson/warped sound rows —
  verify per-species when the descriptor table is written.
- Whether connection recompute also fires on vertical-neighbour edits
  in vanilla (observable only via gate/solid changes) — pin in tests.
