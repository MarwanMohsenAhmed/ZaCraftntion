# Resin brick wall — deep analysis (wall family member)

Status: studied 2026-12-26. `resin_brick_wall` is absent from
ZaCraftntion: no states, item, recipe, connection solver, or wall
geometry anywhere in the tree — and no wall of any material exists yet,
so this block cannot land alone honestly. Analysis only: allocates no
IDs, changes no code or BLOCK-LIST, claims no `--`.

Landing it needs **324 states, 1 item, 0 new tiles** (the bundled
Faithful `resin_bricks` tile is reused on every face, exactly as
vanilla reuses the parent texture; verified present in both f32/f64
clones, no dedicated wall texture exists). The full family is
**26 wall blocks × 324 states = 8,424 states** in the 26.1 dump, so
walls must land as one descriptor-driven family sharing a single
connection/geometry engine with fences, panes, iron bars and stairs —
never as 26 hand-written rows, and never as an inert cube wearing the
resin bricks texture.

Target edition: **Java Edition**.

Sources: local PrismarineJS `minecraft-data` dumps (26.1 + 1.21.11
`blocks.json`, reference facts only), Minecraft Wiki "Wall", current
ZaCraftntion code, and the sibling analyses `oak_fence.md`,
`iron_bars.md`, `resin_block.md`.

## Minecraft specification (dump-verified)

| Property | Value |
|---|---|
| Identifier | `minecraft:resin_brick_wall`, block 379 / item drop 418 in 26.1 |
| States | **324** = `east/north/south/west` ∈ {none, low, tall} (3⁴=81) × `up` bool × `waterlogged` bool |
| Hardness / blast | 1.5 / 6.0 (identical to parent `resin_bricks`) |
| Tool | pickaxe, harvest gate: all 7 pickaxes in dump `harvestTools` (wood tier suffices) |
| Light | emit 0, `filterLight` 0 (does not block light like a cube) |
| Map colour | 37 TERRACOTTA_ORANGE (parent row already carries it) |
| Sound | stone group (parent row) |
| Stack / drop | 64, drops itself |
| Recipe | 6 resin bricks (two rows of three) → 6 walls; also stonecutter 1 resin bricks → 1 wall |
| Flammability | 0/0, not fuel |

Behaviour that defines the block:

1. **Connection-derived state.** Each horizontal side is recomputed
   from neighbours on placement and every neighbour change, same tick:
   `none` (no connection), `low` (connected, side arm 14/16 tall),
   `tall` (connected and the block above the arm presents a sturdy
   underside / the wall continues upward, arm full 16/16) `[verify
   exact tall predicate against Mojang model/code]`. `up=true` shows
   the centre post; it is forced on at corners, T-junctions, ends and
   when a block sits on top, and off for a straight run with nothing
   above.
2. **Connection predicate.** Connects to other walls (any material),
   fence gates, and sturdy solid faces; does not connect to leaves,
   glass, or non-sturdy faces `[verify pane/bars interaction]`.
3. **Geometry split.** Outline/model: centre post 8×16×8 px, side arms
   6 px wide. **Collision is 1.5 blocks tall** like a fence — nothing
   jumps a wall; that extra half block is the point of the block.
4. **Waterloggable.** Placing in a water source keeps the water;
   flowing water is refused as a host in Java.
5. No block entity, no redstone behaviour, no random tick. Mobs path
   around/over per the 1.5 collision; leads can tie to walls in
   vanilla (entity system absent here regardless).

## Current ZaCraftntion state

- Parent `resin_bricks` landed (state 862, tile bundled both packs)
  with correct 1.5/6.0, map 37, stone sound, wood-tier pickaxe gate —
  the props row a wall descriptor would inherit is already right.
- **Zero walls exist.** No connection-state machinery at all:
  `neighbor_changed` in `zc-behavior` is schedule-only (delay-1), so a
  recomputed wall would show disconnected for a tick and diverge
  replay hashes — the immediate-update seam fences/stairs/sponge/
  dispenser/note block/beds are all waiting on.
- **Single-box shapes only.** `BlockShape` offers
  Empty/FullCube/Slab/NonFull/Cross; meshing and physics keep
  duplicated `NonFull` extents tables that already drifted once
  (farmland). A wall needs up to 5 boxes (post + 4 arms) with
  outline ≠ collision height — a third extents copy must not be born.
- **No sturdy-face predicate** anywhere (shared hole with fence,
  wall torch, ladder, pressure plate, door support).
- **No waterlogging convention** decided yet; 324-vs-162-state
  allocation is the shared append-only decision (324 recommended:
  waterlogged walls in fountains/moats are core usage).
- Recipe engine can express 6 bricks → 6 walls today (shapeless
  count form); stonecutter engine absent, so that route waits.
- Clone traps pinned: copying the parent cube row gives
  `filterLight` 15 behaviour (light-blocking), full-cube collision
  (jumpable/steppable wrongly, mob pathing wrong), and no connection
  states — an inert cube here is fake parity. Copying a fence row
  (when it exists) would miss `low/tall` arms and the `up` post rule.

## Gap table

| # | Gap | Severity |
|---|---|---|
| 1 | No connection solver / immediate neighbour-update seam | blocker |
| 2 | No multi-box model geometry (post + arms, cropped UVs) | blocker |
| 3 | Outline 1.0 vs collision 1.5 split unrepresentable | blocker |
| 4 | No sturdy-face predicate (connection + tall rules) | blocker |
| 5 | Waterlogged allocation undecided (324 vs 162 states ×26 walls) | decision |
| 6 | Stonecutter route absent (crafting route landable) | minor |
| 7 | Lead-tying, mob pathing over 1.5 collision | deferred systems |

## Dependency-ordered plan

1. **Immediate neighbour-update seam** (shared): placement and
   neighbour change recompute derived states same-tick, replay-hash
   stable. Prerequisite for the whole connection family.
2. **Multi-box geometry** (shared): per-state box list consumed by
   both meshing (cropped UVs from the parent tile) and physics
   (collision boxes, 1.5 tall), one table, no drift. Retires the
   lever/torch/lantern inset-box fake class at the same time.
3. **Sturdy-face predicate** (shared) + wall connection rules:
   side none/low/tall, `up` post derivation, cross-material wall
   connection, gate connection.
4. **Wall family descriptor**: 26 materials × 324 states driven by a
   table (parent block, hardness/blast/map/sound inherited), resin
   brick wall as one row; item + 6→6 recipe per material.
5. **Pins before `--`**: straight run has `up=false`, corner/T/end
   `up=true`; arm goes `tall` under a solid block above; collision
   blocks a 1.26 jump; light passes (`filterLight` 0); waterlogged
   placement keeps source water; disconnect on neighbour removal is
   same-tick.
6. Stonecutter route and lead-tying when those systems land.

`--` held until connection + geometry + collision pins pass in-game
on Marwan's Vega run; registration of an inert cube row is explicitly
not recommended for this block.

## Owner questions

- Waterlogged allocation for the whole connection family: full
  324-state walls (8,424 family states) vs 162 dry-only now?
- Wall family wave timing relative to fences/stairs — one shared
  connection-geometry wave, or walls first as the proving case?
- `--` criteria for connection blocks: model+collision+connection
  pins sufficient, or held for stonecutter/leads too?
