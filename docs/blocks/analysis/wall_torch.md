# Wall torch — deep analysis

Status: studied 2026-12-26. `wall_torch` is absent from ZaCraftntion; only
the standing `zc:torch` (state 18) exists. This document is analysis only:
it allocates no IDs, changes no code or BLOCK-LIST, and does not claim the
block is done (`--`). Landing needs **4 states, 0 new items, 0 new tiles**
(the ordinary torch item and texture are reused).

Target edition: **Java Edition**. Bedrock's single-block
`torch_facing_direction` metadata and underwater torch are out of scope.

Sources used:

- Minecraft Wiki, "Torch": <https://minecraft.wiki/w/Torch>
- Local PrismarineJS `minecraft-data` dumps (1.21.11 and 26.1 `blocks.json`)
- Current ZaCraftntion code (`zc-registry`, `zc-sim`, `zc-behavior`,
  `zc-meshing`, `zc-physics`, `zc-items`, `zc-ui`)

## Verdict

The wall torch is not a new item or a decorative variant; it is the second
half of the torch item's placement behaviour, and today that half is
missing in a way players hit constantly: clicking the side of a wall with a
torch places a **standing floor torch floating in the air cell beside the
wall**, because `try_place` has no torch arm at all. The same hole means a
torch can be placed on a ceiling underside or floating with no support,
and nothing ever pops it when its support is removed.

What already works and must be reused: light emission 14 through the
generic lighting engine, instant break, the torch item + recipe
(coal + stick → 4), wood sound group, push reaction Destroy, no
collision, and the Faithful torch texture family.

The work is therefore: four facing states, a placement-context arm in
`zc-sim` (clicked face → standing vs wall form + support validation), a
support-pop step in `zc-behavior`, tilted geometry in `zc-meshing` with a
matching targeting box in `zc-physics`, and hiding the four variants from
the creative inventory. The same machinery is the template for
`redstone_wall_torch` (8 states, facing × lit) and `soul_wall_torch`
(4 states) later; designing it torch-only would repeat the work twice.

## 1. Minecraft specification

### 1.1 Identity and static properties

| Property | Java Edition wall torch |
|---|---|
| Block states | `facing` ∈ {north, south, west, east}, default north |
| Dump identity | 1.21.11 block 194, states 3170–3173; 26.1 block 195, states 3371–3374 |
| Item form | **None** — placed by the ordinary `torch` item, drops `torch` |
| Hardness / blast resistance | 0 / 0, instant break with anything |
| Light emission | 14 (same as standing) |
| Light filtering | 0, transparent |
| Collision | None; entities pass through |
| Map colour | 0 NONE |
| Sound | `wood` sound type |
| Flammable / catches from lava | No / No |
| Note-block instrument | Default harp |
| Waterloggable | No (Java) |
| Stack | Item stacks to 64 |

`facing` is the direction the **top of the torch leans toward**, i.e. away
from the supporting wall: a torch clicked onto the south face of a block
has `facing=south` and its support is the cell to its north. This sign
convention is the easiest thing to invert; the support cell is always
`pos - facing`.

### 1.2 Placement

- Clicking the **top** face of a support places the standing `torch`;
  clicking a **side** face places `wall_torch` with `facing` equal to the
  clicked face's outward normal; clicking an **underside never places**.
- The support must present a **sturdy face** on the clicked side: in
  practice a full solid face (stone, planks, glass, leaves, …). Partial
  faces refuse: the side of a slab, a fence side, a pane, a chest side.
  (Standing torches additionally accept fence/wall posts and top slabs
  via the `wall_post_override` tag — that exception is top-face only and
  does not extend to wall attachment.)
- Placement into a replaceable cell (air, grass plant, fluid-free
  replaceables) works; it cannot be placed underwater or into flowing
  water/lava cells.
- Sneak-to-place against interactive blocks (chests etc.) is the generic
  use-vs-place rule, not torch-specific.

### 1.3 Survival / removal

A wall torch is removed and **drops one torch item** when:

- its attachment block is moved, removed, or destroyed (support no
  longer presents a sturdy face toward it);
- water flows into its cell;
- a piston pushes it or pushes a block into its cell.

Flowing **lava** into its cell destroys it **without** a drop. Explosions
remove it (blast 0); explosion drop decay is the shared explosion rule.
Mining it directly is instant and drops the torch item. There is no
separate wall-torch item to obtain, and pick-block returns `torch`.

### 1.4 Geometry and texture

Vanilla model (`template_torch_wall`): a 2×10×2 (in sixteenths) cuboid,
`from [-1, 3.5, 7]` to `[1, 13.5, 9]` in the base orientation, rotated
**−22.5°** about the axis through origin `[0, 3.5, 8]`, then yaw-rotated
in 90° steps per facing. The base of the shaft touches the wall partway
up the cell and the flame leans out into the room. One texture
(`torch.png`) with per-face UV windows; ambient occlusion off, shading
disabled (full-bright faces, like the standing torch). The outline /
targeting shape follows the tilted cuboid's bounding box — it is not the
standing torch's centred 2×10×2 column.

Particles: flame + smoke particles at the tip (client animate-tick).
Snow/ice melting radii (2 / 3 taxicab) come from light level, shared
with the standing torch.

### 1.5 Recipe and economy

No wall-specific recipe. Coal **or charcoal** + stick → 4 torches,
inventory-legal (2×2). The item is also a crafting ingredient (lantern,
jack o'lantern) and generates in mineshafts, villages, strongholds,
mansions, ancient cities — structure generation is out of scope here.

## 2. Current ZaCraftntion behaviour

### 2.1 What exists

- `zc:torch` state 18: opacity 0, emission 14, cutout, `NonFull`, no
  collision, hardness 0 (`builtin.rs` def + props arm: wood sound, push
  Destroy, `spawn_surface = false`). Map colour defaults to 0, which
  happens to be correct.
- Item `zc:torch` → state 18, recipe coal + stick → 4, `needs_table:
  false` (`zc-items`). Charcoal does not exist yet, so the charcoal
  variant of the recipe is unrepresentable today.
- Meshing: `TORCH_EXTENTS` centred column 7/16..9/16 × 0..10/16, three
  tiles `torch_top/side/bottom` split from the Faithful texture.
  Physics targeting mirrors the same box in `non_full_shape`.
- Piston classification already pops `TORCH` (and redstone torches) as
  `Poppable` — but **without drops**, which is wrong for torches even
  today (see §3).
- Lighting consumes emission generically; a wall state with emission 14
  lights correctly with zero lighting changes.

### 2.2 What is missing or wrong

1. **No wall states.** Clicking a wall side places the standing torch in
   the adjacent air cell, floating, model upright. This is the headline
   bug: the most common torch placement in a mine corridor is wrong.
2. **No placement support gate at all.** `try_place` special-cases
   command blocks, pistons, logs, leaves, and saplings — not torches.
   A torch places on an underside, on a fence side, or floating against
   any clicked face whose neighbour cell is replaceable.
3. **No support pop.** `neighbor_changed` schedules only leaves,
   saplings, ground plants, fluids, redstone, pistons, command blocks,
   and gravity blocks. Breaking the block under/beside a torch leaves it
   floating forever, lit.
4. **Fluids are blocked, not washing.** Torch `replaceable` is false, so
   water cannot flow into its cell; Minecraft washes it away with a
   drop, lava destroys it without one.
5. **Piston pop drops nothing.** The `Poppable` class comment says "no
   drops" for fluids/wire/torches/levers alike; Minecraft drops the
   torch (and lever/wire items) when a piston destroys them.
6. **Geometry is axis-aligned boxes only.** `non_full_extents` returns
   one `BoxExtents`; the mesher has no rotated-cuboid path. A naive wall
   state would render as the fallback centred 8/16 cube or a cloned
   standing column — both visibly wrong, and physics targeting would
   disagree unless updated in lockstep (the extents are duplicated in
   `zc-meshing` and `zc-physics` by design).
7. **Creative inventory** lists registry states with semantic hiding
   (log axes, leaves variants, roots). Four wall states would appear as
   four extra "torch" entries unless hidden the same way; the item
   entry must stay the standing form.
8. **No particles** (shared deferral), no snow/ice melt consumer yet.

## 3. Gap table

| # | Behaviour | Minecraft | ZaCraftntion today | Size |
|---|---|---|---|---|
| 1 | Side-face placement | `wall_torch[facing=clicked normal]` | Standing torch floating | M |
| 2 | Underside placement | Refused | Places | XS (same arm) |
| 3 | Support requirement | Sturdy face on clicked side | None | S |
| 4 | Support removed/moved | Pops + drops torch | Floats forever | S |
| 5 | Water flows in | Washed away + drop | Flow blocked | S |
| 6 | Lava flows in | Destroyed, no drop | Flow blocked | XS (with 5) |
| 7 | Piston destroys | Drops torch | Pops, no drop | XS |
| 8 | Model | Tilted −22.5°, base on wall | No state; box-only mesher | M |
| 9 | Targeting box | Tilted cuboid AABB per facing | Standing column only | S |
| 10 | Light 14 / instant break / item / recipe | — | Already exact | — |
| 11 | Charcoal recipe variant | Coal or charcoal | Coal only (no charcoal item) | defer |
| 12 | Flame/smoke particles, snow/ice melt | Present | Absent (shared systems) | defer |

## 4. Implementation plan (dependency order)

1. **`zc-registry`** — append 4 states `zc:wall_torch/{north,south,west,
   east}` (key style follows leaves/log variant keys), emission 14,
   cutout, `NonFull`, no collision, hardness 0; props arm shared with
   `zc:torch` (wood, Destroy, no spawn surface, `drop = Some("zc:torch")`
   so every loot path returns the item). Helpers:
   `wall_torch_state(facing)`, `wall_torch_facing(id)`, and a family
   predicate covering standing + wall (the seam redstone/soul variants
   will extend). No new item row; guard test must not demand one.
2. **Sturdy-face predicate** (`zc-registry` or `zc-sim`): given a state
   and a direction, does it present a full sturdy face? First cut from
   existing schema: `FullCube` shape with face occlusion on that side
   (covers stone/glass/leaves), top slab's top face and fence/wall post
   tops for the standing form only. Exact per-block exceptions
   (e.g. which partial blocks accept side attachment) are `[verify]`
   against Mojang data — do not invent a table; record the approximation.
3. **`zc-sim` placement arm** — when the held item resolves to the torch
   state: clicked `Up` → standing form if the clicked block's top is
   sturdy; clicked horizontal → wall form with `facing = hit.face` if
   that side is sturdy; clicked `Down` → refuse. This is placement
   context the sim already has (`hit.face`); no viewer intercept. The
   same arm shape later serves redstone/soul torches and levers/buttons.
4. **`zc-behavior` support pop** — schedule wall/standing torches on
   neighbour change (delay 1, plant precedent) *or* immediate-update
   seam if it lands first (sponge/dispenser/note-block analyses all want
   it; scheduled pop is a documented one-tick deviation, same as ground
   plants today). Step: support cell `pos - facing` (wall) or below
   (standing) must still be sturdy toward the torch, else pop to air +
   `drops.push((pos, "zc:torch"))`.
5. **Fluid wash-away** — fluid step may enter a torch cell: water
   replaces it and emits the drop, lava replaces it silently. Needs the
   drops channel on the fluid outcome (shared with plant wash-away).
6. **Piston drop** — `Poppable` classification gains per-state drop keys
   (torch → `zc:torch`, lever/wire likewise) instead of blanket no-drop.
7. **`zc-meshing` tilted cuboid** — smallest general step: allow a
   `NonFull` state to emit one rotated box (origin/axis/angle) with the
   existing torch tiles and UV windows, AO/shade off. This is the same
   primitive rails' inclined quads and lying-log UV rotation want;
   build it once, data-driven per state, not a wall-torch special case
   in the mesher match. Fallback if deferred: an offset axis-aligned
   column against the wall — visibly wrong lean, must be labelled
   approximation, not parity.
8. **`zc-physics` targeting** — per-facing AABB of the tilted cuboid,
   kept in lockstep with meshing extents (existing duplication pattern;
   a shared constants test would stop drift).
9. **`zc-ui`** — hide the 4 wall variants from creative inventory
   semantically (family predicate), keep one torch entry.
10. **Tests** — placement matrix (top/side/underside × sturdy/partial/
    absent support), facing sign pin (click south face → `facing=south`,
    support to the north), support-break pop + drop, water wash + drop,
    lava no-drop, piston drop, emission 14 on all 5 states, loot always
    `zc:torch`, creative inventory shows one torch.

## 5. Architecture notes

- **Placement context is the real seam.** Logs already proved
  clicked-face orientation in `try_place`; torches add *form selection*
  (standing vs wall) and *support validation* to the same place. Levers,
  buttons, signs, ladders, and rails all need exactly this; the arm
  should read as a small placement-rule table, not a torch if-chain.
- **Immediate vs scheduled pop** is the shared open decision
  (sponge/dispenser/bed/detector analyses). Torch pop via the scheduled
  path matches ground plants and is shippable; if the immediate seam
  lands, torches should move to it with the others.
- **Rotated-box meshing** is the only genuinely new rendering primitive.
  Everything else is data + arms. Atlas cost is zero (existing tiles).
- Save/replay need nothing: states are ordinary append-only IDs, and the
  item mapping already round-trips through `zc:torch`.

## 6. Owner questions

1. Land wall torch together with the standing-torch support gate/pop
   (recommended — same arm, fixes floating floor torches too) or wall
   states only?
2. Tilted geometry now (rotated-box primitive, reusable for rails) or
   offset-column approximation first with the lean as a recorded
   deviation?
3. Scheduled one-tick pop (plant precedent) vs waiting for the
   immediate-update seam?
4. `--` criteria: placement + pop + wash + piston drop + tilted model
   (recommended), with particles/charcoal/structure generation as named
   deferrals?

## 7. Uncertainties

- Exact sturdy-face exception table (which partial blocks accept side
  attachment; fence/wall/slab edge cases) — `[verify]` against Mojang
  block data before claiming parity; the FullCube first cut will differ
  somewhere.
- Whether support pop is same-tick in Java for every removal path
  (mined vs piston-moved vs explosion) — `[verify]`; scheduled delay-1
  is the current engine's approximation either way.
- Explosion drop behaviour follows the shared explosion-decay rule,
  itself not yet at parity; not torch-specific.
