# Block analysis: `glass_pane` (`minecraft:glass_pane` → `zc:glass_pane`)

Status: **studied, awaiting owner approval** (no code changed by this report).
Sources, in the program's priority order:

1. Structured dump: `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json`
   (+ `items.json`), cross-checked against `1.21.11`. Rows read in full:
   `glass_pane`, `glass`, `iron_bars`, `white_stained_glass_pane`.
2. Minecraft Wiki: "Glass Pane", "Glass", "Opacity", "Waterlogging",
   "Beacon" (semantics; constants not in the dump are flagged).
3. Our code: `crates/zc-registry/src/{lib,builtin}.rs`,
   `zc-meshing/src/{mesher,tiles}.rs`, `zc-physics/src/shapes.rs`,
   `zc-behavior/src/lib.rs` (`neighbor_changed`), `zc-items/src/lib.rs`,
   Faithful source tiles under `~/workspace/faithful-ref/f{32,64}/`,
   and the prior family analysis `docs/blocks/analysis/glass.md`
   (§1.6–1.7 already pinned pane culling/geometry; this file is the
   pane-specific plan and re-verifies against the current tree).

Headline: `glass_pane` is absent entirely, and it is not a thin cube —
it is the **connection-state family template**: 32 states
(`east/north/south/west` connection bools × `waterlogged`, dump-verified
identical in 26.1 and 1.21.11), a multipart post-plus-arms model whose
collision/outline is a union of up to five boxes, and a neighbour-derived
state that must recompute **immediately** on every neighbour change.
None of the three systems it needs exist yet: multi-box shape
representation (mesher/physics/raycast all assume one AABB per cell),
the immediate neighbour-update seam (`neighbor_changed` is schedule-only),
and family-keyed face culling (the mesher culls by state-id equality,
which fails when one block owns 32 ids). The static row is trivial and
the recipe resolves today (6 glass → 16 panes; `zc:glass` exists).
Landing an inert thin slab first would fake parity and teach the wrong
shape to every consumer; `--` is recommended held until connection
recompute + union collision + multipart meshing land together.

---

## 1. Minecraft spec

### 1.1 Identity, states, family

| Property | Value | Source |
|---|---|---|
| Registry name | `minecraft:glass_pane` | blocks.json |
| Block id (26.1 dump) | 359; states 8300–8331 (**32**) | blocks.json |
| Block id (1.21.11 dump) | 358; states 8099–8130 (32, same layout) | blocks.json |
| State properties | `east`, `north`, `south`, `west`, `waterlogged` — all bool | blocks.json `states` |
| Default state | 8331 (26.1) = all connections true, not waterlogged `[verify bit order]` | blocks.json `defaultState` |
| Item form | `minecraft:glass_pane`, stack 64 | items.json |
| Support / gravity | none; floats, never needs support below | Wiki |
| Random tick | no | — |
| Renewable | yes (smelt sand → glass → panes) | Wiki |

Family sharing the same connection machinery (`IronBarsBlock` logic in
Java): clear pane + 16× `*_stained_glass_pane` = 17 blocks × 32 =
**544 states**, plus `iron_bars` (32 states, 5.0/6.0, pickaxe gate,
drops itself) and copper bars variants. Clear pane is the proving case:
cutout render type, no dye/beacon-tint complications. Stained panes are
translucent and tint beacon beams; that is a render-layer + beam
difference, not a shape difference, so the family descriptor must carry
render layer per member from day one.

### 1.2 Numeric properties

| Property | Value | Source |
|---|---|---|
| Hardness | **0.3** | blocks.json, Wiki |
| Blast resistance | **0.3** | blocks.json `resistance` |
| Emission | **0** | blocks.json `emitLight` |
| Light filtered (opacity) | **0** — light passes with only the normal 1/step falloff; stained panes neither dim nor colour light | blocks.json `filterLight`, Wiki |
| Transparent | yes | blocks.json |
| Flammable | no; lava does not ignite it | Wiki |
| Friction | 0.6 (default) | Wiki general |
| Push reaction | normal: piston push + sticky pull, counts toward 12; a pushed waterlogged pane **loses** its waterlogged state | Wiki |
| Map colour | **0 `NONE`** (invisible on maps) | Wiki `[verify]` |
| Note-block instrument | hat (sticks), as glass | Wiki `[verify]` |
| Sound group | `glass` | Wiki |
| Suffocation | no | Wiki general |
| Redstone | non-conductor; cannot be powered or relay power | Wiki |
| Mob spawning | cannot spawn on panes (not a valid spawn surface) | Wiki |
| Mob sight | treated as opaque for AI line-of-sight, as glass | Wiki |
| Beacon beam | clear pane passes it unchanged; stained panes tint it | Wiki |
| Comparator output | none | — |
| Enderman pickup | no | Wiki general |

### 1.3 Mining, drops, obtaining

- **No assigned tool**: same speed with anything, 0.45 s (9 ticks) by
  hand (hardness 0.3, default column). No tier gate, no speed bonus.
- **Drops itself only with Silk Touch; otherwise nothing** (dump
  `drops: []` encodes the non-silk case). Explosion destruction likewise
  yields nothing. This is the glass-family rule; tinted glass is the
  exception, panes are not.
- Crafting: **6 glass → 16 glass panes** (2 rows of 3; table recipe).
  Stained: 6 stained glass → 16 stained panes of the same colour.
  There is no reverse recipe (panes never craft back into glass) and no
  dyeing of panes directly — dye the glass first, then cut panes.
- Smelting chain behind it: sand/red sand → glass (0.1 XP) — furnace
  absent, so survival panes wait on smelting like glass itself.
- Generation: village/mansion/ancient-city windows are panes; not a
  terrain block. Structure generation is absent, recorded only.

### 1.4 Connection rules (the identity of the block)

- Each horizontal direction's bool is **derived from the neighbour**,
  recomputed at placement and on every neighbour change, immediately
  (same tick, no scheduled delay). The player never sets it directly;
  `/setblock` with explicit states is overridden by the next neighbour
  update.
- A pane connects toward: neighbouring panes and bars (the `#bars`
  family, any colour — a white pane arms into a red pane and into iron
  bars), and blocks presenting a sturdy full face in that direction.
  It does **not** connect toward air, fluids, leaves, or partial shapes
  without a sturdy face. Exact connectable set (fences, walls, fence
  gates, trapdoors, slabs in which half) is per-block Java data and is
  flagged `[verify against decompiled IronBarsBlock.attachTo]` — the
  Wiki summary is the acceptance floor, not the final table. Clone
  traps: Bedrock connection rules differ in edge cases; do not import
  them.
- Connections are horizontal only. A pane above/below never arms
  vertically; stacked panes are separate posts.
- Breaking the neighbour retracts the arm in the same tick the neighbour
  disappears; placing a connectable neighbour extends it the same tick.
  A one-tick lag is observable (arm floating into air / gap in a window
  wall) and is not parity.

### 1.5 Geometry, collision, rendering

- Multipart model: centre post **2×2 px** (`7/16..9/16` on both axes,
  full height) plus one arm per true connection — 2 px thick, from the
  post to the cell edge, full height. Unconnected pane = bare post.
  A straight run (east+west) is a 2 px slab across the cell; a corner
  is an L; a T and a cross are the 3- and 4-arm unions.
- **Collision = outline = the same union of boxes**, not a full cube
  and not a single AABB (an L-shaped pane's bounding box would block
  the empty quadrant). Entities collide with arms and post only;
  projectiles and raycasts hit the union. The 2 px thickness is why
  panes work as window walls mobs cannot path through yet players see
  and shoot past the frame interior.
- Render type: clear pane is **cutout** (alpha-test, depth write on),
  exactly like clear glass; stained panes are translucent. No connected
  textures in vanilla: continuity comes from the multipart model plus
  culling of shared internal faces between connected panes/bars.
- Textures: side faces reuse the glass tile; the top/bottom edges and
  arm end caps use `glass_pane_top` (verified present in both Faithful
  f32/f64 clones, plus all 16 `*_stained_glass_pane_top`). UVs on arm
  side faces are cropped to the arm's extent, not stretched.
- Lighting/AO: opacity 0, no AO contribution, frame pixels lit like an
  ordinary face. A pane roof/wall keeps sky light 15 behind it.

### 1.6 Waterlogging

- The pane is waterloggable: placed into water (or bucketed) it contains
  a water source in the same cell, which flows out of non-solid faces,
  can be removed with a bucket, and interacts with lava per waterlogging
  rules (cannot become stone). Piston movement strips the water.
- This is one bit of the 32; allocating the dry 16 now and the wet 16
  later is an append-only one-way choice (see §5 owner question).

---

## 2. ZaCraftntion today

### 2.1 Absent, with the glass row as the template

No `glass_pane` state, item, tile, or recipe exists (registry at 696
states, atlas at 237/256 tiles at time of writing). What does exist and
is reusable:

- `zc:glass` (state 11): opacity 0, emission 0, `face_occlusion NONE`,
  `RenderLayer::Cutout`, hardness 0.3, tool None — the pane row differs
  only in shape and state count. The cutout classification the glass
  analysis demanded has landed, so clear pane inherits the right layer.
- Glass item row exists, so the 6 → 16 recipe resolves the moment the
  pane item lands; only smelting (furnace) blocks the survival source,
  shared with glass.
- Faithful `glass_pane_top.png` verified in both source clones; side
  faces reuse the existing glass tile. Clear pane therefore costs
  **1 new tile**; the stained family costs 16 top tiles + 16 side tiles
  later, which matters at 237/256 atlas occupancy.

### 2.2 The three missing systems

1. **Multi-box shape.** `BlockShape` is `Empty/FullCube/SlabBottom/
   SlabTop/NonFull/Cross`; `NonFull` resolves through single-AABB
   extents tables duplicated in `zc-meshing/src/mesher.rs`
   (`non_full_extents`, centred 8/16 fallback) and
   `zc-physics/src/shapes.rs` (`non_full_shape`, same fallback). A pane
   needs a state-derived union of up to 5 boxes shared by meshing,
   collision, raycast/targeting, placement-overlap, and entity ground
   queries. Adding a third hand-maintained table for panes repeats the
   farmland drift lesson; stairs/fence/wall/bars all need the same
   representation, so it should be built once, family-shaped.
2. **Immediate neighbour-derived recompute.** `neighbor_changed` in
   `zc-behavior` only returns `ScheduleRequest`s; there is no seam that
   rewrites a neighbour's state in the same edit application. Pane arms
   (like stair corners, sponge absorption, dispenser trigger, bed
   partner cleanup) need that seam; a delay-1 scheduled recompute is a
   labelled deviation, not parity.
3. **Family-keyed culling.** The mesher culls cutout/translucent
   internal faces by state-id equality (`neighbor_id != block_id`),
   correct for single-state glass. Two connected panes usually have
   *different* ids (different connection bits), so the shared internal
   faces would render — visible frame doubling inside every window
   wall. Culling must key on family identity (pane/bars tag), which the
   registry cannot currently express; there is no tag system, only
   descriptor tables and key prefixes.

### 2.3 Shared gaps inherited from glass

- No Silk Touch / enchantment context, so the drop rule can only land
  as "drops nothing" with the silk alternative recorded — correct for
  survival today, incomplete as parity.
- No waterlogging convention anywhere (slab/stairs/pane/propagule all
  waiting on the same decision).
- `spawn_surface` and sight-opacity are schema fields now; pane must
  set spawn-surface false and sight-opaque true explicitly, not inherit
  defaults.
- No instrument field on `BlockProps` (hat), shared with note block.
- Creative inventory would list up to 32 pane states unless variant
  hiding lands with the family (leaves/azalea precedent exists as a
  hardcoded list in `zc-ui`).

---

## 3. Gap table

| # | Gap | Severity | Notes |
|---|---|---|---|
| 1 | No states/item/tile/recipe | blocker (identity) | 32 states, 1 item, 1 tile, recipe resolves today |
| 2 | No multi-box union shape (mesh/physics/raycast) | blocker | shared with stairs/fence/wall/bars; single-AABB fallback would block empty quadrants |
| 3 | No immediate neighbour recompute seam | blocker | schedule-only `neighbor_changed`; arm lag is observable |
| 4 | Culling keyed on state id, not family | high | connected panes would double-render internal frames |
| 5 | Connectable-neighbour predicate undefined | high | sturdy-face data absent; exact set `[verify]` vs decompiled |
| 6 | Waterlogged half (16 of 32 states) | medium | allocate now vs later is append-only one-way |
| 7 | Silk-only drop unrepresentable | medium | land as no-drop + recorded alternative |
| 8 | Stained family (16×32) + beacon tint | medium | translucent sorting + beam system absent; descriptor must carry layer |
| 9 | Spawn-surface / sight-opacity / instrument fields | low | set explicitly; instrument field missing schema-wide |
| 10 | Creative-inventory variant hiding | low | 32 states must collapse to 1 entry |

---

## 4. Plan (dependency-ordered)

1. **Shared multi-box shape model** (owning: `zc-registry` descriptor +
   one extents function consumed by `zc-meshing` and `zc-physics`):
   state → small fixed-capacity box list. Panes, stairs, fences, walls,
   bars all consume it; retire the duplicated NonFull tables into it.
2. **Immediate neighbour-update seam** at edit application (owning:
   `zc-behavior` + sim root): after any edit, neighbours with derived
   state recompute in the same tick, including replay. Pane connection
   bits are the proving consumer alongside stair shape.
3. **Family descriptor** for `#bars`: clear pane first, stained panes
   and iron/copper bars as rows carrying hardness/blast/tool/drop/
   render-layer/map/instrument; connection predicate as data
   (sturdy-face query + family membership), exact table pinned from
   decompiled data before coding, Wiki rules as acceptance floor.
4. **Registry allocation**: 32 states for clear pane (dry+wet decided
   in §5), opacity 0, cutout, no face occlusion, spawn-surface false,
   sight-opaque, drop none (silk recorded). Item stack 64, recipe
   6 glass → 16 panes, table-required.
5. **Meshing**: multipart post/arm quads, cropped UVs, `glass_pane_top`
   on horizontal edges and arm caps, family-keyed internal-face
   culling. Pin tests: post-only, straight, corner, T, cross quad
   counts; two connected panes share no internal faces; pane against
   stone shows no face inside the stone.
6. **Physics/raycast**: union-box collision and targeting from the same
   box list as meshing, with an agreement test (farmland lesson).
   Pin: entity cannot pass a straight pane wall; can pass beside a
   post-only pane; ray through the empty quadrant of an L misses.
7. **Placement**: initial connection bits computed from neighbours at
   placement (no facing input — panes have no orientation choice);
   placement into water sets waterlogged if the wet half is allocated.
8. **UI**: creative inventory shows one pane entry.
9. **Deferred, recorded**: stained panes + beacon tint (translucent
   sorting), iron/copper bars rows (same wave if descriptor is ready —
   bars are the gate/drop contrast case), Silk Touch drop, structure
   generation, mob pathing treats pane as barrier (entity AI seam).

`--` recommended only after steps 1–7 land with the pin tests and
Marwan's visual verdict on a window wall (frame continuity is exactly
the kind of thing tests pass and eyes reject).

---

## 5. Owner questions

1. **Waterlogged allocation**: allocate all 32 states now (wet half
   inert until waterlogging lands) or 16 dry now and append wet later?
   Append-only ids make this one-way; allocating 32 keeps the family
   layout uniform with stained panes and bars.
2. **Family wave vs clear alone**: land clear pane as the template and
   stained/bars in the same wave (descriptor proof), or clear alone
   first? Atlas headroom (237/256) argues clear-first; stained needs
   32 tiles and translucent sorting.
3. **Infrastructure scope**: build the multi-box shape model
   family-wide now (stairs/fence/wall reuse) or pane-only first?
   Recommended family-wide; it is the same work three times otherwise.
4. **`--` criteria**: hold until connection recompute + union collision
   + visual verdict, as recommended, or accept creative-only parity?
