# Block analysis: `iron_bars` (`minecraft:iron_bars` → `zc:iron_bars`)

Status: **studied 2026-12-26, analysis only**. No code, BLOCK-LIST, IDs, or
commits were changed by this report.

Sources, in the program's priority order:

1. Structured dump: `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json`
   and `items.json`, cross-checked against `1.21.11`.
2. Minecraft Wiki: "Iron Bars" and "Bars" for recipe, placement semantics,
   generation, sound, map colour, instrument, and consumers not in the dump.
3. Current ZaCraftntion code: `zc-registry`, `zc-meshing`, `zc-physics`,
   `zc-sim`, `zc-behavior`, and `zc-items`; prior analyses
   `glass_pane.md` and `oak_fence.md`; Faithful source tiles under
   `~/workspace/faithful-ref/f{32,64}/`.

Headline: `iron_bars` is absent entirely, and it is not a decorative thin
cube. It is the hard, self-dropping member of the pane/bars connection
family: **32 states** (`east/north/south/west` connection booleans ×
`waterlogged`), hardness/blast **5.0/6.0**, any-pickaxe harvest gate, and a
multipart centre-post-plus-arms shape whose collision, outline, projectile,
and raycast geometry is a union of up to five 2 px-thick boxes. Its static
row and recipe are easy—`zc:iron_ingot` already exists, so 6 ingots → 16 bars
resolves today—but none of the identity systems exist: multi-box shapes,
immediate neighbour-derived connection recompute, a sturdy-face/connectable
predicate, family-keyed internal-face culling, or waterlogging. Landing one
inert `NonFull` box would reproduce the stretched/inset-prop defect class
already rejected for lever/candle-like blocks and would teach the wrong shape
to physics and meshing. `--` should be held until connection recompute,
union geometry, multipart cutout meshing, mining/drop, and recipe land
together and pass a visual window/cage verdict.

---

## 1. Minecraft specification

### 1.1 Identity, states, and family

| Property | Value | Source |
|---|---|---|
| Registry name | `minecraft:iron_bars` | blocks.json |
| 26.1 identity | block 341; states 7958–7989 (**32**) | blocks.json |
| 1.21.11 identity | block 340; states 7757–7788 (**32**, same layout) | blocks.json |
| State properties | `east`, `north`, `south`, `west`, `waterlogged`, all bool | blocks.json, Wiki |
| Dump default state | 7989 (26.1), 7788 (1.21.11); exact bit interpretation `[verify]` | blocks.json |
| Item form | `minecraft:iron_bars`, stack 64 | items.json |
| Support / gravity | none; floats and never needs support below | Wiki/general block behaviour |
| Random tick | no | — |
| Renewable | yes, from iron ingots | Wiki |

The connection machinery is shared with glass panes and copper bars. In the
26.1 block list, bars comprise iron plus eight copper oxidation/waxing
variants = **9 blocks × 32 = 288 states**. The pane side is clear plus sixteen
stained panes = **17 × 32 = 544 states**. Iron bars should therefore be a row
in a descriptor-driven pane/bars family, not bespoke code: members differ in
hardness, blast, tool gate, drop rule, render layer, sound, map colour,
instrument, and (for copper) oxidation, while connection derivation and box
geometry are common.

### 1.2 Static properties

| Property | Value | Source / note |
|---|---|---|
| Hardness | **5.0** | blocks.json, Wiki |
| Blast resistance | **6.0** | blocks.json, Wiki |
| Emission | **0** | blocks.json `emitLight` |
| Light filtered / opacity | **0**; only normal distance falloff applies | blocks.json `filterLight` |
| Transparent | yes | blocks.json |
| Render type | cutout; Faithful tile alpha is binary | Wiki/model behaviour + tile inspection |
| Flammable | no; lava does not ignite it | Wiki |
| Friction | 0.6 default | general block data |
| Push reaction | normal piston push and sticky pull; counts toward 12 | general block behaviour |
| Waterlogged piston move | contained water is stripped by movement | pane/bars family rule |
| Map colour | **0 `NONE`** (invisible on maps) | Wiki |
| Note-block instrument | default harp | Wiki |
| Sound group | dedicated `iron` sound type | Wiki |
| Redstone | non-conductor; does not relay power | partial-block behaviour |
| Mob spawning | not a valid spawn surface on the thin post/arms | partial-block behaviour |
| Comparator output | none | — |
| Enderman pickup | no | general block behaviour |

Two identity consumers are easy to lose if this is treated as a generic
window block:

- The **ender dragon cannot destroy iron bars**; two End spikes use them to
  protect end crystals. This needs an explicit dragon-immune tag/set, never a
  blast-resistance threshold (blast 6.0 is ordinary).
- Iron bars **speed up zombie-villager curing**. No curing system exists yet;
  record the consumer rather than faking a local effect.

### 1.3 Mining, drops, crafting, and generation

- **Any pickaxe harvests it**, including wooden and golden. The dump's
  `harvestTools` resolves to wooden, copper, stone, golden, iron, diamond,
  and netherite pickaxes in both checked versions. In ZaCraftntion terms this
  is `ToolTag::Pickaxe`, `ToolTier::Wood`, `requires_correct_tool = true`
  (gold harvests at wood tier; copper tools are still absent as items).
- Mined without a pickaxe, it drops nothing. With a pickaxe it drops itself;
  no Silk Touch is required. This is the crucial contrast with glass panes,
  which are silk-only.
- Crafting: **6 iron ingots → 16 iron bars**, two horizontal rows of three,
  crafting table required. There is no reverse recipe and bars cannot be
  smelted back into ingots or nuggets.
- Generation includes strongholds, woodland mansions, several village types,
  igloo basements, Overworld ruined portals, trail ruins, and the protected
  End-crystal spikes. Structure generation is absent, so this is a recorded
  source, not a near-term implementation path.

### 1.4 Connection rules — the identity of the block

- Each horizontal connection boolean is **derived from the neighbour**, at
  placement and immediately on every relevant neighbour change. The player
  does not choose an orientation; an explicitly set state is normalised by
  the next neighbour update.
- Bars connect to other bars and glass panes across the family (iron bars arm
  into copper bars and clear/stained panes), and toward neighbours presenting
  a sturdy face in that direction. They do not arm toward air, fluids, leaves,
  or partial shapes without the required sturdy face.
- The exact connectable set—walls, fences, gates, trapdoors, slabs/stairs in
  particular halves/orientations, and exception blocks—is per-block Java data.
  It must be pinned against decompiled `IronBarsBlock` attachment logic or an
  equivalent authoritative data pull before coding. Wiki prose is the
  acceptance floor, not the final predicate table. Bedrock connection edge
  cases must not be imported.
- Connections are horizontal only. Bars above or below do not create vertical
  arms; stacked bars are separate posts.
- Placing or removing a connectable neighbour extends or retracts the arm in
  the **same tick**. A delay-1 scheduled recompute leaves a floating arm or a
  window gap for a tick and is a labelled deviation, not parity.
- Piston movement, explosion edits, `/setblock`/`fill`, fluid/support edits,
  and save/load normalisation must all funnel through the same recompute path;
  otherwise moved bars retain stale arms.

### 1.5 Geometry, collision, sight, and rendering

- Multipart model: centre post **2×2 px** (`7/16..9/16` on x and z, full
  height) plus one full-height, 2 px-thick arm for each true connection, from
  post to cell edge. No connections = slim column; east+west or north+south =
  straight run; adjacent arms = L; three arms = T; four arms = cross.
- **Collision = outline = projectile/raycast shape = the same union of
  boxes.** It is neither a full cube nor the union's single bounding AABB: an
  L-shaped cell must leave its empty quadrant passable to rays/projectiles and
  must not block entities there. Conversely, the arms have no gaps for entity
  movement: a straight run is a real barrier despite being visually open.
- Arrows cannot be shot through bars themselves, but can pass through the
  narrow slit created beside a door/solid arrangement. Mobs can see and attack
  through those gaps; endermen seen through bars do not become angry. These
  behaviours fall out of correct union collision plus sight rules, not a
  special “window” flag.
- Opacity is 0, so a bars wall/roof does not darken the space behind it beyond
  ordinary light falloff. It should contribute no full-face occlusion and no
  opaque-cube ambient-occlusion darkening.
- Texture: one Faithful `iron_bars.png` tile exists in both source clones
  (32×32 and 64×64), with binary alpha only (464/1024 opaque texels at 32x;
  1856/4096 at 64x). There is no separate Faithful top tile. Multipart faces
  need cropped UVs from this tile; stretching it over a single inset box would
  distort the vertical rods and horizontal rails.
- Connected bars/panes must cull shared internal faces by **family identity**,
  not exact state id: neighbouring cells normally have different connection
  bits, so state-id equality would leave doubled internal frames inside every
  cage/window run.

### 1.6 Waterlogging

- Iron bars are waterloggable. Placed into water or bucketed, the same cell
  contains a water source that flows from non-solid faces and follows normal
  waterlogging/lava interaction rules; an empty bucket removes it.
- The wet half is 16 of the 32 states. Allocating only dry states now and wet
  states later is an append-only, one-way layout choice shared with panes,
  slabs, stairs, fences, walls, doors, and rails.

---

## 2. ZaCraftntion today

### 2.1 Absent, but the static row is cheap

No `zc:iron_bars` state, item, tile, recipe, or connection code exists.
`docs/blocks/BLOCK-LIST.md` still has `iron_bars` unmarked. At time of
writing the registry is at **880 states** and `BUILTIN_TILE_COUNT` is **422**
(atlas capacity 1024), so allocation cost is not the blocker.

Reusable pieces already present:

- `zc:iron_ingot` item exists, and the current `Recipe` shape can express
  result count 16, six iron ingots, and `needs_table = true`. Shaped-grid
  exactness is still absent, but the ingredient/count/table contract is
  representable without inventing a substitute recipe.
- `SoundGroup::Iron` already exists, matching the dedicated iron sound type
  better than generic `Metal`.
- `BlockProps` already carries blast, friction, push, flammability, map
  colour, sound, tool tier/gate, drop key, spawn surface, and sight opacity.
  The row can therefore record blast 6.0, map 0, iron sound, pickaxe/wood-tier
  gate, self-drop, and spawn-surface false explicitly.
- Faithful `iron_bars.png` is verified in both f32 and f64 source clones and
  is not yet copied into either bundled pack. Iron bars cost **1 new tile**.

Missing schema/data: no note-block `instrument` field (harp), no explicit
redstone-conductor field (conductivity is still derived elsewhere), no tag
system for `#bars`, dragon immunity, or curing proximity, and no sturdy-face
predicate.

### 2.2 Shape system cannot express the block

`BlockShape` is only `Empty/FullCube/SlabBottom/SlabTop/NonFull/Cross`
(`crates/zc-registry/src/lib.rs`). `NonFull` resolves to **one** AABB through
duplicated tables:

- `non_full_extents` in `crates/zc-meshing/src/mesher.rs`, with an 8/16 centred
  fallback cube;
- `non_full_shape` in `crates/zc-physics/src/shapes.rs`, with the same fallback
  for collision and targeting.

Iron bars need a state-derived list of up to five boxes shared by meshing,
entity collision, raycast/targeting, placement-overlap, projectile collision,
and ground/support queries. Adding bars-specific arms to both duplicated
tables would repeat the farmland drift lesson and still fail L/T/cross unions.
Stairs, fences, walls, panes, doors, trapdoors, rails, candles, and levers all
need the same multi-box representation; it should be built once.

### 2.3 No neighbour-derived state seam

`BehaviorEngine::neighbor_changed` in `crates/zc-behavior/src/lib.rs` returns
only deduplicated `ScheduleRequest`s. Nothing rewrites a neighbour's own state
during edit application. `try_place` in `crates/zc-sim/src/interaction.rs`
places the selected state with special arms for command blocks, pistons, logs,
leaves, saplings, plants, and wheat, but has no connection solver.

Bars therefore cannot be made correct by registry rows alone. Placement must
compute initial bits from neighbours, and every later edit must recompute the
edited cell plus horizontal neighbours immediately, including behaviour-
produced edits and piston moves. Replay hashes must observe the same final
states in the same tick.

### 2.4 Meshing and culling assumptions

The mesher's cutout/translucent internal-face logic keys same-block culling on
exact neighbour state id. That works for single-state glass but fails for a
32-state connection family: two connected iron-bars cells usually differ in
connection bits, and iron bars beside glass panes differ by block entirely.
Culling needs a family/tag identity for pane/bars members while still showing
faces against non-family neighbours and against sturdy solids correctly.

The current single-box meshing path also cannot emit post/arm quads with
cropped UVs, suppress arm end caps against connected neighbours, or keep the
rod pattern continuous across a straight run. A fallback inset cube with the
bars tile stretched over it would be visibly wrong in exactly the way Marwan
flagged for small/custom-model blocks.

### 2.5 Shared systems still absent

- Waterlogging convention and contained-fluid behaviour.
- Copper bars and their oxidation/waxing engine; glass pane family rows.
- Sturdy-face data shared with wall torch, ladder, pressure plate, door,
  fence, and wall support/connection rules.
- Creative-inventory variant hiding for 32 states (leaves precedent is a
  hardcoded UI list, not a general family mechanism).
- Structure generation, ender dragon/end crystals, zombie-villager curing,
  projectile entities, and mob sight/pathing consumers.
- Copper pickaxe item; the harvest row should still be tier-based so it works
  when that tool lands.

---

## 3. Gap table

| # | Gap | Severity | Notes |
|---|---|---|---|
| 1 | No states/item/tile/recipe | blocker (identity) | 32 states, 1 item, 1 tile; recipe ingredients already exist |
| 2 | No multi-box union shape | blocker | mesh/physics/raycast/projectile must share post+arms boxes |
| 3 | No immediate neighbour recompute seam | blocker | schedule-only `neighbor_changed`; stale arms are observable |
| 4 | Connectable/sturdy-face predicate undefined | blocker | exact table `[verify]` against decompiled attachment logic |
| 5 | Culling keyed on state id, not family | high | connected bars/panes would double-render internal faces |
| 6 | Waterlogged half (16 states) | medium | allocate now vs later is append-only one-way |
| 7 | Family descriptor absent | high | iron + 8 copper bars + 17 panes share machinery |
| 8 | Instrument/conductor/tag fields missing | medium | harp, non-conductor, `#bars`, dragon-immune, curing consumer |
| 9 | Creative inventory would flood 32 states | low | collapse to one iron-bars entry |
| 10 | Generation/dragon/curing/projectiles absent | deferred | recorded consumers, not reasons to fake the cube |

---

## 4. Implementation plan (dependency-ordered)

1. **Shared multi-box shape model** (owning: registry descriptor/shape module
   consumed by meshing and physics): state → fixed-capacity list of local
   boxes, with outline/collision/projectile lists where they differ. Retire or
   subsume the duplicated `NonFull` extents tables into this model. Bars use
   post + up to four arms; stairs/fences/walls/panes reuse the same type.
2. **Immediate neighbour-update seam** at edit application (owning: behaviour
   + sim root): after any edit, recompute derived states for the edited cell
   and affected neighbours in the same tick, including piston/explosion/
   command/behaviour edits and replay. Pane/bars connections and stair shape
   are proving consumers.
3. **Connection predicate as data**: family membership (`#bars` plus panes)
   and per-face sturdy-face query with explicit exceptions. Pin the exact
   connectable table from decompiled/authoritative data before coding; do not
   approximate with “any opaque neighbour” (leaves and partial blocks would
   arm incorrectly) or Bedrock rules.
4. **Family descriptor + allocation**: rows for iron bars first, with copper
   bars and panes designed into the same descriptor. Allocate 32 iron-bars
   states if the waterlogged decision in §5 chooses full allocation; opacity
   0, emission 0, cutout, no face occlusion, hardness 5.0, blast 6.0,
   `ToolTag::Pickaxe`, `ToolTier::Wood`, gate true, self-drop, map 0,
   `SoundGroup::Iron`, spawn-surface false, sight rules explicit. Item stack
   64; recipe 6 iron ingots → 16 bars, table required; no reverse/smelt recipe.
5. **Meshing**: multipart post/arm quads from the shared box list, cropped UVs
   from the single Faithful tile, arm end-cap suppression, and family-keyed
   internal-face culling across bars/panes. Pin quad/face counts for post,
   straight, corner, T, and cross; two connected bars share no internal faces;
   bars against stone show no face inside the stone; iron bars beside glass
   pane form one continuous run without doubled frames.
6. **Physics/raycast/projectiles**: union-box collision and targeting from the
   same boxes as meshing, with an agreement test. Pin: entity cannot pass a
   straight bars wall; entity/ray can pass beside a post-only cell; ray through
   the empty quadrant of an L misses; ray/projectile through an arm hits;
   stacked bars do not create a vertical arm.
7. **Placement and edit integration**: initial bits computed from neighbours,
   no player orientation input; neighbour place/break/piston/explosion/setblock
   recomputes same tick; waterlogged placement only if wet states and
   waterlogging semantics are allocated. Creative inventory shows one entry.
8. **Deferred, recorded**: copper-bars oxidation/waxing, stained-pane
   translucency/beacon tint, structure generation, dragon immunity consumer,
   zombie-villager curing speedup, enderman sight consumer, and projectile
   entities. Tag/data hooks for dragon immunity and curing should be explicit
   when those systems land, never derived from blast or material name.

`--` recommended only after steps 1–7 land with pin tests and Marwan's visual
verdict on a cage/window run: rod continuity, corner/T/cross joins, and
internal-face culling are exactly the details tests can pass while eyes reject.

---

## 5. Owner questions

1. **Waterlogged allocation**: allocate all 32 states now (wet half inert until
   waterlogging lands) or 16 dry states now and append wet later? Append-only
   IDs make this one-way; full allocation keeps iron/copper bars and panes
   uniform.
2. **Family wave scope**: land iron bars alone as the proving row, iron +
   clear glass pane together (gate/drop contrast), or the full bars/panes
   descriptor with copper/stained rows deferred? Recommended: shared systems
   once, iron + clear pane as the first two rows.
3. **Infrastructure scope**: build multi-box geometry family-wide now for
   stairs/fences/walls/panes/bars, or bars-only first? Recommended family-wide;
   bars-only repeats the same work under several names.
4. **`--` criteria**: hold until connection recompute + union collision +
   multipart meshing + visual verdict, as recommended, or accept a creative-only
   inert row earlier? An inert row should not be called parity.

## 6. Uncertainties flagged, not invented

- Exact connectable-neighbour table and sturdy-face exceptions `[verify]`
  against decompiled `IronBarsBlock` attachment logic.
- Dump default-state bit order `[verify]` before encoding state layout.
- Whether every arm end/top/bottom UV crop matches Mojang's multipart model
  exactly `[verify]` against model JSON/data pull; post/arm dimensions above
  are the pane-family geometry already pinned in `glass_pane.md`.
- Sight-opacity encoding for bars versus glass panes `[verify]` when mob
  sight/pathing lands; do not copy glass's sight-opaque row blindly.
