# Oak stairs — deep analysis (stairs family representative)

Status: studied 2026-12-26. `oak_stairs` is absent from ZaCraftntion: no
states, no item, no recipe, and no connection-shape geometry anywhere in
the tree. This document is analysis only: it allocates no IDs, changes no
code or BLOCK-LIST, and does not claim the block is done (`--`).

Landing oak alone needs **80 states, 1 item, 0 new tiles** (the existing
Faithful `oak_planks` tile is reused on every face). The full family is
**58 stair blocks × 80 states = 4,640 states** in the 26.1 dump, so this
must land as a descriptor-driven family with shared geometry machinery,
never as 58 hand-written copies — and the machinery (multi-box shapes,
neighbour-derived state) is the same machinery slabs, walls, fences,
panes, doors and rails are waiting on.

Target edition: **Java Edition**. Bedrock's `weirdo_direction` /
`upside_down_bit` metadata form is out of scope.

Sources used:

- Minecraft Wiki, "Stairs" and "Wooden Stairs":
  <https://minecraft.wiki/w/Stairs>, <https://minecraft.wiki/w/Wooden_Stairs>
- Local PrismarineJS `minecraft-data` dumps (1.21.11 and 26.1
  `blocks.json`), used as reference facts only
- Vanilla `StairBlock.getStairsShape` / `canTakeShape` algorithm
  (cross-checked against public decompiled listings; re-verify constants
  against a Mojang data pull before coding)
- Current ZaCraftntion code (`zc-registry`, `zc-sim`, `zc-behavior`,
  `zc-meshing`, `zc-physics`, `zc-items`, `zc-lighting`, `zc-ui`)

## Verdict

Oak stairs look like a trivial wooden block and are actually three
missing systems wearing one name:

1. **Multi-box geometry.** A stair is two or three axis-aligned boxes
   (a half slab plus one or two quarter steps). Every shape consumer in
   the tree today — mesher, collision, raycast targeting, placement
   overlap, entity ground queries — assumes **one** `BoxExtents`/`Aabb`
   per cell. There is no way to fake a stair with the existing
   `BlockShape` enum: `NonFull` with a fallback box would render and
   collide as a centred cube, which is worse than absent.
2. **Neighbour-derived state.** `shape` is not chosen by the player; it
   is recomputed from the four horizontal neighbours on placement and on
   **every** neighbour change, immediately (same tick, no delay), for
   stairs of *any* material. `neighbor_changed` in `zc-behavior` is
   schedule-only today, so a delay-1 scheduled recompute would be an
   observable parity deviation (corner visibly wrong for a tick, and
   wrong in replay hashes) — this is the same immediate-update seam
   sponge, dispenser, note block and beds need.
3. **Placement context.** Facing comes from the player's horizontal
   look direction and `half` from the clicked face **and the hit
   height within the clicked cell** (top half of a side face =
   upside-down). `try_place` has the raycast `hit_point` available but
   no arm consumes hit fraction or horizontal-only facing yet; pistons
   use dominant-axis 3D facing, which is wrong for stairs (looking
   steeply down must still face horizontally).

What already works and must be reused: oak planks (state 10, tile 12 in
both Faithful packs), the planks props arm (blast 3, map 13, wood sound,
ignite 5 / burn 20), axe tool tag with no harvest gate, fuel table,
step-assist 0.6 in `zc-physics` (a 0.5 tread is climbable with no jump,
which is the entire point of stairs), and the descriptor-family pattern
from `WOOD_SPECIES` / `LEAVES_SPECIES`.

## 1. Minecraft specification

### 1.1 Identity and static properties (oak)

| Property | Java Edition oak stairs |
|---|---|
| Block states | `facing` ×4 · `half` ×2 · `shape` ×5 · `waterlogged` ×2 = **80** |
| Defaults | `facing=north, half=bottom, shape=straight, waterlogged=false` |
| Dump identity | 26.1 block 200, states 3907–3986; 1.21.11 block 199, states 3706–3785 |
| Item form | `oak_stairs`, stack 64, same type only |
| Hardness / blast resistance | 2.0 / 3.0 (identical to oak planks) |
| Tool | Axe fastest; **no harvest gate** — hand breaks in 60 ticks and drops |
| Light emission / filtering | 0 / 0 in the dump, but see §1.5 — full faces occlude |
| Map colour | 13 WOOD (per-material; spruce 34, birch 2, jungle 10, acacia 15, dark oak 26, mangrove 28, cherry 36, pale oak 14, bamboo/mosaic 18, crimson 53, warped 56) |
| Sound | Wood (per-material: bamboo stairs BambooWood, nether-wood stairs their own types) |
| Flammable | Yes, ignite 5 / burn 20; catches fire from lava in JE per Wiki wooden-stairs table `[verify against fire analysis odds table]` |
| Fuel | 300 ticks (wooden stairs; crimson/warped/bamboo stairs are **not** fuel) |
| Note-block instrument | Bass (all wooden stairs; stone stairs are bass drum — per-material field, never derived from sound group) |
| Waterloggable | Yes — contained water source |
| Push reaction | Normal (pistons push/pull stairs; shape recomputes after the move) |
| Redstone | Not a conductor (not a full cube); dust/repeaters/torches/levers/plates/rails can sit on the flat top of an upside-down (`half=top`) stair |
| Tags | `stairs`, `wooden_stairs`, `mineable/axe` (item: `stairs`, `wooden_stairs`) |

Family note: the other 57 materials share the 80-state shape and differ
only in the static row (hardness/blast/tool/gate/map/sound/flammability/
fuel/instrument/base tile). Stone-family stairs are pickaxe-gated;
copper stairs oxidise/wax like their base blocks. The descriptor row is
therefore: base block key, tile(s), hardness, blast, tool + tier +
gate, map colour, sound, ignite/burn, fuel, instrument.

### 1.2 State semantics

- `facing` — direction the **full-height back** of the stair faces;
  equivalently the direction a player walks to climb. The low tread
  opens toward `facing.opposite()`. Placed facing = player's horizontal
  facing (see §1.4).
- `half` — `bottom` = normal stair (slab in lower half, step above);
  `top` = upside-down (slab in upper half, step hanging below it, still
  on the facing side). Exact vertical mirror.
- `shape` — `straight`, `inner_left`, `inner_right`, `outer_left`,
  `outer_right`. Derived, never player-chosen; left/right are seen
  looking **in** the facing direction (standing on the tread facing the
  back). Only same-`half` stairs join; right-side-up never joins
  upside-down.
- `waterlogged` — contained water source; set by placing into water or
  bucketing, cleared by empty bucket; flows out like other waterlogged
  blocks. No waterlogging mechanics exist in the tree yet (shared
  deferral with slabs/panes/roots).

### 1.3 Exact geometry (quarter-box model)

All coordinates in sixteenths. A stair is a half slab plus quarter
steps in the **other** half:

- Base slab: full footprint, `y 0–8` for `half=bottom`, `y 8–16` for
  `half=top`.
- Step quarters occupy the opposite half (`y 8–16` bottom / `y 0–8`
  top), each quarter being an 8×8 footprint cell. For `facing=north`
  (back on the north side, `z 0–8`):

  | shape | Step quarters (facing=north) |
  |---|---|
  | `straight` | NW + NE (the whole north half) |
  | `inner_left` | NW + NE + **SW** (three quarters, L) |
  | `inner_right` | NW + NE + **SE** |
  | `outer_left` | **NW only** |
  | `outer_right` | **NE only** |

  Other facings rotate this table; `half=top` mirrors it vertically.
  This quarter set is simultaneously the collision shape, the outline/
  targeting shape, and the rendered model in vanilla (models
  `oak_stairs`, `oak_stairs_inner`, `oak_stairs_outer` with blockstate
  rotations; `uvlock` on the rotated variants so the planks texture
  stays world-aligned).

- UVs: every face samples the oak planks texture cropped to the face's
  footprint (a quarter step's side shows the corresponding half of the
  texture, not a squashed whole). Texture continuity across the tread/
  riser/side is what makes stairs read as carved from one plank block.
- Face culling is per sub-face: e.g. a bottom straight stair against a
  full cube on its back side culls the whole back; against air it shows
  slab side + riser + tread + step top. Adjacent stairs cull only the
  overlapping quarter faces.

### 1.4 Placement

- `facing` = player's horizontal facing at placement (yaw quadrant),
  independent of clicked face and pitch. The tread ends up closest to
  the player.
- `half`: clicked **top** face or **bottom half** of a side face →
  `bottom`; clicked **bottom** face or **top half** of a side face →
  `top`. The side-face test uses the hit point's fractional Y in the
  clicked cell (`> 0.5` → top) `[verify exact boundary/comparison]`.
- `shape` is computed from neighbours immediately after placement
  (§1.6), and neighbours recompute theirs in the same edit.
- Placing into water sets `waterlogged=true`; placing against/into
  other fluids follows the generic replaceable rules.
- No support requirement: stairs float freely, attach to nothing, and
  never pop. Placement overlap uses the real quarter boxes (a player
  standing in the missing quarter does not block placement)
  `[verify: vanilla uses the full placement shape for entity collision
  check]`.

### 1.5 Light, support, spawning, misc consumers

- **Light:** `useShapeForLightOcclusion` — the full faces of a stair
  block light, the missing quarter lets it through. Dump `filterLight`
  is 0 because occlusion is shape-based, not scalar. In our terms:
  `opacity = 0` plus a per-state `face_occlusion` mask is only a coarse
  approximation (see §3): bottom straight occludes the down face fully
  and the back face fully; side faces are stair-shaped (partial);
  the tread face is half-covered. Exact behaviour needs shape-aware
  light transfer or a documented approximation.
- **Support / sturdy faces:** solid faces behave as solid for attaching
  blocks. The flat top of `half=top` accepts dust, repeaters, torches,
  levers, pressure plates, rails. Which faces are sturdy for which
  consumer (torch on a bottom stair's tread? sign on the back?) needs
  the sturdy-face predicate table the wall-torch analysis already
  demands — stairs are a major row in that table `[verify per-face]`.
- **Mob spawning / pathing:** mobs path up/down stairs as a slope
  (step height 0.5 ≤ step-assist); spawn-surface status of bottom vs
  top stairs `[verify]` — do not copy the slab rule blindly.
- **Fall damage:** landing on stairs is ordinary ground (no reduction;
  that is beds/hay). Walking down stairs fast can still accrue fall
  distance in vanilla physics — emergent, not a stair property.
- **Explosion:** blast 3 like planks; drop decay 1/power as generic.
- **Generation:** villages, strongholds, temples, mansions etc. place
  stairs with explicit facing/half and shape derived on load; terrain
  currently generates none.

### 1.6 Corner-shape algorithm (exact)

Vanilla `StairBlock.getStairsShape(state, world, pos)`, recomputed on
placement and on every horizontal neighbour update (`updateShape`).
`isStairs` means **any** stair material; only equal `half` joins.

```
facing = state.facing
front  = neighbour at pos + facing          # back side
if isStairs(front) and front.half == state.half
   and axis(front.facing) != axis(facing)
   and canTakeShape(opposite(front.facing)):
       return OUTER_LEFT  if front.facing == counterClockwise(facing)
              OUTER_RIGHT otherwise
back   = neighbour at pos - facing          # tread side
if isStairs(back) and back.half == state.half
   and axis(back.facing) != axis(facing)
   and canTakeShape(back.facing):
       return INNER_LEFT  if back.facing == counterClockwise(facing)
              INNER_RIGHT otherwise
return STRAIGHT

canTakeShape(dir):
    n = neighbour at pos + dir
    return not isStairs(n) or n.facing != state.facing or n.half != state.half
```

Consequences that tests must pin:

- Outer (convex) corners form from a perpendicular stair on the **back**
  side; inner (concave) from one on the **tread** side. Front is
  tested first, so outer wins when both apply.
- The `canTakeShape` veto: a parallel same-facing same-half stair on
  the test side keeps this stair straight, so straight runs and
  parallel double runs do not sprout corners. This is the clause naive
  implementations omit.
- Material is irrelevant; a cobblestone stair corners an oak stair.
- Recompute is **immediate and mutual**: placing/removing/moving one
  stair can change up to four neighbours' shapes in the same tick, and
  piston moves, explosions, `/setblock` and structure placement all go
  through the same update path. A shape stored in the state can
  therefore disagree with neighbours only if an edit path bypasses
  neighbour updates — every edit path must be audited.

### 1.7 Obtaining

- Crafting: 6 oak planks in the stair pattern (either mirror) → 4 oak
  stairs, crafting table required (3×3). Same format every material.
- Stonecutter: **not** for wood. All non-wooden, non-bamboo, non-wool
  stairs cut 1 base block → 1 stair. Oak has no stonecutter route;
  record the negative so a generic stonecutter table does not sweep
  wooden stairs in.
- Drops: itself, any tool or hand. Silk/Fortune irrelevant.
- Fuel: 300. Compost: no. Smelting: no.

## 2. Current ZaCraftntion behaviour

- **Absent entirely.** No `oak_stairs` key, state, item or recipe;
  `/give oak_stairs` cannot resolve. BLOCK-LIST line 219 unmarked.
- **Shape system:** `BlockShape` is `Empty | FullCube | SlabBottom |
  SlabTop | NonFull | Cross` (`zc-registry/src/lib.rs`). Only oak slab
  exists as a partial block (2 states, bottom/top; no double slab, no
  clicked-half placement, no waterlogged). `NonFull` resolves through
  `non_full_extents` (meshing) and a **duplicated** `non_full_shape`
  (physics) — the farmland analysis already caught these two tables
  drifting; stairs must not add a third copy.
- **Mesher:** one `BoxExtents` per cell, six faces, full-face UVs
  (inset props excepted), face culling by neighbour `face_occlusion`
  mask + slab special cases. No sub-box emission, no cropped UVs, no
  per-quarter culling, no UV rotation. AO/light sampled on the face
  plane of the single box.
- **Physics:** `collision_shape` / `targeting_shape` return one
  `Option<Aabb>`; swept collision, raycast DDA, placement overlap
  (`would_block_overlap_aabb`), entity ground/spawn queries all consume
  that single box. Step-assist 0.6 already climbs a 0.5 tread.
- **Placement:** `try_place` orients command blocks/pistons by
  dominant-axis look (includes Up/Down) and logs by clicked face.
  Raycast returns `hit_point`, but no arm reads hit fraction; there is
  no horizontal-yaw facing helper and no sneak/clicked-block context.
- **Neighbour updates:** `BehaviorEngine::neighbor_changed` only
  returns schedule requests (delay ≥ 1). Nothing recomputes a derived
  state synchronously at edit-application time; leaves distance is the
  closest precedent and it is scheduled, not immediate.
- **Lighting:** scalar `opacity` + `face_occlusion` mask per state;
  transfer checks the mask per direction. No shape-aware occlusion.
- **Items/crafting:** `Recipe` is shapeless ingredients + `any_of`
  groups + `needs_table`; the 6-planks→4-stairs recipe is expressible
  today as count-only (pattern/mirror unenforced, same documented
  deviation as other shaped recipes). No stonecutter.
- **Creative inventory:** lists block items by state filter with
  hardcoded variant hiding for leaves; 80 stair states would flood it
  without a family-aware hide rule.

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | No multi-box shape representation shared by meshing/physics/raycast/overlap | **Blocker** | `zc-registry` (data) + consumers |
| 2 | No immediate neighbour-derived-state recompute seam at edit application | **Blocker** | `zc-behavior` / composition root |
| 3 | 80 oak states + item + recipe absent; family descriptor absent (58×80) | High | `zc-registry`, `zc-items` |
| 4 | Placement: horizontal facing + clicked-face/hit-height `half` absent | High | `zc-sim` |
| 5 | Mesher: sub-box faces, cropped UVs, per-quarter culling, AO on inset planes | High | `zc-meshing` |
| 6 | Physics/raycast/overlap single-AABB assumption (collision, targeting, entity queries) | High | `zc-physics`, `zc-entities` |
| 7 | Shape-aware light occlusion (scalar opacity + mask is approximate) | Medium | `zc-lighting` |
| 8 | Waterlogged state behaviour (contained source, bucket, flow-out) | Medium | fluids/`zc-behavior` (shared) |
| 9 | Sturdy-face/support rows for stairs; redstone-on-top-stair rule | Medium | registry predicate (shared with wall torch) |
| 10 | Creative-inventory variant hiding for 80 states/material | Medium | `zc-ui` |
| 11 | Instrument field (`bass`) absent from `BlockProps` | Low | `zc-registry` (shared with note block) |
| 12 | Piston-move/explosion/setblock shape recompute audit; replay hash coverage | Medium | edit-application layer |
| 13 | Generation (villages etc.), mob pathing cost on stairs | Low/deferred | `zc-terrain`, `zc-entities` |

## 4. Implementation plan (dependency-ordered)

1. **Shape data model (`zc-registry`).** Introduce a const box-list
   shape: e.g. `BlockShape::Boxes(&'static [BoxExtents])` or a
   `shape_boxes(state) -> &'static [BoxExtents]` table keyed by a
   shape-family id on `BlockDef`. Stairs need only 2–3 boxes; the same
   representation must serve slabs (1), walls/fences/panes (connection
   boxes), doors/trapdoors, beds. One authoritative table; meshing and
   physics both read it (kill the duplicated extents tables).
   Registry keys follow the existing slash convention, e.g.
   `zc:oak_stairs/facing=north,half=bottom,shape=straight,waterlogged=false`
   `[key format is parent/owner call; must round-trip for save v2]`.
2. **Family descriptor (`zc-registry`).** `STAIR_MATERIALS` rows like
   `WOOD_SPECIES`: name, base key, tile set, hardness, blast, tool,
   tier, gate, map colour, sound, ignite/burn, fuel, instrument.
   Helpers `stair_props(state) -> Option<(material, facing, half,
   shape, waterlogged)>` and `stair_state(...)` so no consumer parses
   keys or hardcodes ranges. Land oak first through the descriptor,
   then batch materials whose base blocks/tiles already exist.
3. **Immediate derived-state seam (`zc-behavior` + root).** At
   edit-application time, after any block change, recompute `shape`
   for the edited cell (if stairs) and its four horizontal neighbours
   using §1.6 exactly, applying changes as part of the same edit batch
   (lighting/meshing dirty once). Every edit path — player place/break,
   piston push/pull, explosion, falling block landing, `/setblock`,
   `/fill`, structure/gen placement, save load — must funnel through
   it. This seam is shared with sponge/dispenser/note/bed; do not build
   a stairs-only delay-1 hack.
4. **Placement arm (`zc-sim`).** Horizontal facing from yaw quadrant;
   `half` from clicked face + `hit_point` fractional Y; initial
   `shape` from §1.6 against current neighbours; `waterlogged` if
   replacing a water source. Overlap check against quarter boxes.
5. **Meshing (`zc-meshing`).** Emit each box's faces with UVs cropped
   to the face footprint within the material tile; cull a sub-face
   only where the neighbour's boxes (or full cube) cover that exact
   sub-rectangle; AO/light sampled per sub-face plane (tread and riser
   are inset planes, like the recessed-slab precedent). Internal faces
   between a stair's own boxes are never emitted. Verify planks
   texture continuity and `uvlock`-equivalent orientation per facing.
6. **Physics (`zc-physics`, `zc-entities`).** Collision/targeting/
   overlap iterate the box list; raycast DDA tests each box in the
   cell and reports the nearest hit face/point (placement `half`
   depends on it). Entity ground/spawn queries use the highest box
   under the entity footprint. Step-assist already handles 0.5.
7. **Lighting (`zc-lighting`).** Interim: `opacity 0` + per-state
   `face_occlusion` for fully covered faces (down for bottom, up for
   top, back face for straight/inner) with the approximation
   documented; exact shape occlusion only if/when the transfer engine
   gains per-face coverage fractions. Pin current behaviour with tests
   either way so the approximation is a decision, not an accident.
8. **Items/UI (`zc-items`, `zc-ui`).** Item row (stack 64, fuel 300,
   default state = north/bottom/straight/dry), recipe 6 planks → 4
   stairs `needs_table`, loot self-drop via props, creative inventory
   shows one entry per material. Record stonecutter negative for wood.
9. **Tests.** §1.6 truth table (outer/inner × left/right × veto ×
   half mismatch × material mismatch × front-beats-back), placement
   facing/half matrix incl. hit-height boundary, geometry box sets for
   all 40 dry states (mirror/rotation consistency), mesher face counts
   against air/full-cube/stair neighbours, collision climb + corner
   stand, raycast through the missing quarter, piston-move recompute,
   save/load round-trip of all 80 states.

## 5. Deferred, with reasons

- **Waterlogged behaviour** — state can land inert only if labelled;
  contained-source flow/bucket rules wait for the shared waterlogging
  convention (slabs/panes/roots/rails). Do not claim parity dry-only.
- **Exact shape light occlusion** — needs transfer-engine work;
  approximation in step 7 must be explicit.
- **Stonecutter** — absent system; oak is a recorded negative anyway.
- **Copper oxidation/waxing, generation, villager pathing costs** —
  family rows can exist before these consumers; each is its own wave.
- **`--` criteria** — recommend holding `--` until geometry + corner
  algorithm + placement + immediate recompute land together; an inert
  straight-only stair would be a visible fake. Whether waterlogged
  behaviour may lag `--` is an owner call.

## 6. Owner questions

1. Land the multi-box shape model + immediate-update seam as
   infrastructure first (unblocks walls/fences/panes/doors/beds), or
   stairs-only with the seam generalised later? (Recommended:
   infrastructure first; stairs are its proving case.)
2. Oak alone first, or oak + all wooden stairs + cobblestone/stone
   brick in one family wave once the descriptor exists?
3. Interim lighting approximation (mask-only) acceptable, or exact
   shape occlusion before stairs ship?
4. Waterlogged states allocated now (inert, labelled) or added when
   waterlogging lands — append-only IDs make this a one-way choice.
5. `--` held until waterlogged behaviour lands, or dry parity enough?

## 7. Uncertainties flagged, not invented

- Hit-height boundary comparison for `half` (`> 0.5` vs `>= 0.5`) and
  behaviour when clicking a stair's own tread/riser faces.
- Per-face sturdy/support table (torch/sign/dust on each stair face)
  and mob spawn-surface status per half/shape.
- Lava-ignition odds for wooden stairs vs planks (5/20 assumed from
  the planks row; Wiki table says catches from lava in JE).
- Exact face-occlusion masks per shape for the interim lighting model.
- Whether placement entity-overlap uses full quarter boxes or the
  whole cell in vanilla.
