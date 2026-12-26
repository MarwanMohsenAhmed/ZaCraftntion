# bubble_column — deep analysis and exact-parity plan

Status: studied; absent entirely (no states, no item, no behaviour).
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json` /
`items.json` (local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Bubble Column" (accessed 2026-12-26), `soul_sand.md` / `magma_block.md`
/ `kelp.md` in this directory, and the current ZaCraftntion code cited
inline.

## 0. Verdict in one paragraph

`bubble_column` is not a placeable block at all — it is a **derived
fluid state**: the water-source cells above soul sand (upward,
`drag=false`) or a magma block (downward whirlpool, `drag=true`) are
rewritten into this block 20 ticks after the base is placed, and revert
to water 5 ticks after the base is removed, the whole column flipping
simultaneously. It has **2 states, no item form in Java, no drops, no
collision, no Faithful tile** (the visual is rising/sinking bubble
particles over the water surface), and its identity is entity transport
(~11 blocks/s up, ~4.9 blocks/s down in Java) plus air refill. Both
producers already exist here as static cubes (soul_sand state 675,
magma_block state 694) and neither does anything underwater. The hard
part is not the row — it is that our one-state-per-cell fluid model has
no "water cell with a vertical current" concept: a bubble cell must
still behave as a water source for flow, swimming, bucketing [verify],
light (`filterLight 1`) and meshing, while additionally dragging
entities and refilling air. That is the same inherent-fluid convention
`kelp.md`/`seagrass` demand, and it should be designed once for all of
them. Allocation: **2 states / 0 items / 0 tiles**. `--` held until
creation/destruction timing, source-only propagation, transport speeds
and air refill all work end-to-end.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:bubble_column`, block only — **no item in Java** (cannot be `/give`n; `/setblock` only) | Wiki + data (no `bubble_column` in `items.json`, both versions) |
| Block states | 2: `drag` bool, default `drag=true` (whirlpool) | data (26.1 block 796, states 15294–15295; 1.21.11 block 794, states 15092–15093 — identical shape) |
| Hardness | 0 | data + Wiki |
| Blast resistance | **100** (Wiki) — dump `resistance: 0.0` is wrong, same dump defect class as other fluid rows; it matches water's 100 | Wiki; dump flagged |
| Luminous | no (emission 0) | data + Wiki |
| Light filtering | `filterLight = 1`, transparent — identical to water | data |
| Tool | none; not targetable/minable in practice (empty bounding box) | data (`boundingBox: empty`) + Wiki |
| Drops | none, ever | data (`drops: []`) |
| Collision / outline | none (empty shape); entities pass through | data + Wiki |
| Map colour | 12 WATER | Wiki |
| Note-block instrument | Harp (default) | Wiki |
| Flammable / lava ignition | no / no | Wiki |
| Push reaction | destroyed when moved by a piston (not pushed, not pulled) [verify exact reaction enum: Destroy] | Wiki |
| Tag | `replaceable` | Wiki |
| Renewable | yes (derived from renewable water + base block) | Wiki |
| Sound | dedicated ambient/inside/pop events per direction (`block.bubble_column.*`), no break/place/step | Wiki |

Clone traps pinned:

- **No item row may be invented.** The dump's `stackSize: 64` is
  boilerplate on a block with no item (same artefact as
  `nether_portal`/`end_portal`). Bedrock's ungiveable item is not Java.
- **Blast 100, not 0.** Copying the dump row verbatim makes TNT delete
  columns; Minecraft treats the cell like water.
- **It is water.** A bubble cell is a water source for flow purposes:
  it does not dam a stream, entities swim in it, light filters by 1.
  Any implementation that makes it a non-fluid invisible block breaks
  the elevator shaft's hydraulics.
- **`drag=true` is the default state** (whirlpool/magma), `drag=false`
  is the soul-sand upward column — the naming is inverted relative to
  intuition ("drag" = drags you down). Wiring soul sand to `drag=true`
  is the obvious sign error; pin it in tests.
- Soul **soil** does not create a column (only soul sand); magma is
  the only downward producer. No other block creates one.

### 1.2 Creation, propagation, destruction (the identity)

- Soul sand directly under a **water source** creates an upward column;
  a magma block under a water source creates a whirlpool. The column
  occupies **every contiguous water source cell** above the base, up
  to the surface or the first obstruction.
- **Propagation is source-only**: flowing water (any level < source)
  and waterlogged blocks stop the column; it never converts them.
  Downward-flowing water cannot host a column at all (the kelp trick —
  kelp converts down-flow to source — is the standard workaround, and
  kelp is absent here).
- **Timing is scheduled, not instant**: the column appears **20 game
  ticks** after the base block is placed (or after water sources
  complete above an existing base [verify]) and disappears **5 game
  ticks** after the base is destroyed/removed. Creation and
  destruction flip **all cells of the column simultaneously**, not
  cell-by-cell up the shaft.
- Breaking the source chain mid-column (placing a solid block,
  removing a source) collapses/recomputes the column above the break
  [verify exact recompute timing — same 5-tick destruction schedule?].
- A piston moving a bubble cell destroys that cell (it does not travel
  with the piston head).
- An **observer** detects column creation/destruction in the cell it
  faces — the state change is a real block update, not a render trick.
- Natural generation: whirlpools only, above underwater magma in ocean
  canyons/aquifers, ocean ruins and submerged ruined portals. Upward
  columns never generate naturally in the Overworld [verify: soul sand
  in ancient cities is not underwater]. No ocean-canyon/aquifer/ruin
  generation exists here, so survival columns are player-built only
  until terrain catches up.

### 1.3 Entity transport and air

- Entities (players, mobs, items, boats [verify boats/vehicles
  separately]) inside the column are accelerated vertically:
  **upward ≈ 11 blocks/s** terminal in Java, **downward ≈ 4.9
  blocks/s**. Upward speed builds with distance risen; a tall column
  launches entities several blocks out of the surface, and sitting on
  the surface above an upward column bounces ~1 block repeatedly. It
  is impossible to swim downward against an upward column.
- Exact per-tick acceleration/clamp constants live in decompiled
  `BubbleColumnBlock.entityInside` (separate branches for entities
  vs items, and a stronger push when the cell above is air — the
  launch) — **[verify decompiled constants before coding; do not
  invent numbers]**. The Wiki speeds above are the observable
  contract to pin-test against.
- A boat held over a whirlpool shakes and eventually sinks [verify
  timing]; boats are not simply dragged like mobs.
- **Air refill**: players and air-breathing mobs inside regain air at
  the same rate as leaving water entirely, even fully submerged
  mid-column. Conversely water-breathing mobs suffocate if trapped
  (they pathfind to avoid columns). The slower underwater mining
  speed **still applies** inside a column — air and mining use
  different "in water" predicates, pin both.
- Items ride columns (the basis of item elevators/sorters), so the
  drag must reach `ItemDrop` entities, not just living mobs.

### 1.4 Rendering and sound

- There is **no block texture**: no `bubble_column.png` exists in the
  Faithful f32/f64 clones (verified — only `bubble_coral*` matches).
  The cell renders as water; the identity visual is **bubble
  particles** rising (upward) or spiralling down (whirlpool), popping
  at the surface. Spending an atlas tile here would be wrong.
- Ambient + enter ("whoosh"/"zoom") + surface-pop sounds per
  direction; no audio system exists here yet, record as deferral.

## 2. Current ZaCraftntion state

- **Absent entirely**: `grep bubble crates/` matches only the coral
  blocks. No states, no item (correctly), no tiles (correctly), no
  behaviour. BLOCK-LIST line 815 unmarked.
- **Producers landed as inert cubes**: soul_sand state 675
  (`opaque_cube`, `builtin.rs:2854`) and magma_block state 694
  (`emissive_cube`, emission 3, `builtin.rs:2873`). Neither has any
  underwater behaviour; soul sand also lacks slow/sink and magma
  lacks hot-floor damage (their own analyses).
- **Fluid model is one-state-per-cell**: water is source state 12 plus
  flowing levels 25–31, classified by `builtin::fluid_kind` /
  `fluid_level` (`builtin.rs:1799+`). A new bubble state would return
  `fluid_kind = None` unless explicitly added, so today it would be
  treated as non-fluid air by `zc-physics` medium queries
  (`crates/zc-physics/src/medium.rs`, `classify_block_medium` keys on
  `RenderLayer::Fluid` + `fluid_kind`), by the fluid behaviour
  (`crates/zc-behavior/src/fluid.rs` — flow, infinite-water and
  contact rules all key on water/lava identity), and by meshing.
  Every one of those consumers must learn "bubble = water source +
  drag" or the column dams water and entities fall through it.
- **Scheduling substrate exists**: `zc-behavior` already runs
  scheduled updates with per-state delay/priority (`update_delay` /
  `update_priority`, `lib.rs:373+`; water delay 5, lava 30) and a
  deduplicating queue in `zc-sim`. The 20-tick creation / 5-tick
  destruction delays fit this machinery — but `neighbor_changed` is
  schedule-only, and the column flip is a **multi-cell atomic edit**
  (whole shaft at once), which `BehaviorOutcome` edits can express
  only if the outcome edit cap is checked against tall columns
  [verify cap vs a 100+ cell shaft].
- **No entity-contact/drag channel**: behaviour cannot see entities;
  player/mob/item vertical motion in water is computed in
  `zc-sim`/`zc-entities` physics from medium queries. There is no
  seam where "cell drags entity up/down" can be applied, and no
  air/drowning system at all (`grep drown|breath` empty), so the
  air-refill half has no consumer yet.
- **No particle system** (project-wide), so even a correct column
  would be invisible except for its motion — the lever/candle
  fake-class risk in reverse: real behaviour, no visual tell.

## 3. Gap table

| # | Gap | Severity | Owning crate(s) |
|---|---|---|---|
| 1 | No inherent-fluid convention: bubble cell must be water source for flow/medium/mesh/light **plus** drag; `fluid_kind` returns None for any new state | identity | zc-registry + zc-behavior + zc-physics + zc-meshing |
| 2 | No creation/destruction solver: base detection (soul sand vs magma), source-only upward scan, 20t/5t schedule, simultaneous whole-column flip, mid-column break recompute | identity | zc-behavior |
| 3 | No entity drag channel: behaviour can't see entities; player/mob/item/boat vertical acceleration + launch + surface bounce unexpressible | identity | zc-sim + zc-entities (+ zc-physics medium) |
| 4 | No air/drowning system, so air refill (and water-breather suffocation) has no consumer; underwater-mining predicate split unrecorded in code | identity (deferred consumer) | zc-sim |
| 5 | No particles: column invisible; no bubble rise/spiral/pop, no enter/ambient sound (no audio) | visual identity | zc-render |
| 6 | Piston interaction: cell must be destroyed when moved, not pushed/pulled; push reaction unpinned in schema | correctness | zc-registry + zc-behavior (piston) |
| 7 | Observer/update semantics: column flip must emit neighbour updates (observer detection) without triggering fluid reflow storms | correctness | zc-behavior |
| 8 | No natural generation (underwater magma whirlpools); producers survival-obtainable only via Creative today (no Nether) | source | zc-terrain (later) |

## 4. Dependency-ordered plan

1. **Inherent-fluid convention first** (shared with kelp/seagrass/sea
   pickle): decide how a cell carries "water source + extra identity"
   — recommended: bubble states classify as `FluidKind::Water` at
   source level in `fluid_kind`/`fluid_level`, render as water, and
   expose drag via a registry predicate (`bubble_drag(state) ->
   Option<Up|Down>`). Pin tests: flow treats bubble as source,
   medium query reports Water, light filter 1, mesher emits water
   surface. Do not allocate states before this is decided —
   append-only ids make the convention permanent.
2. **Rows**: 2 states (`drag` down/up), hardness 0, blast **100**,
   emission 0, opacity/filter 1, map 12, replaceable, no collision,
   no item, no drop, push Destroy. Guard test: `/give bubble_column`
   must not resolve; soul sand maps to up, magma to down (sign pin).
3. **Column solver in zc-behavior**: on neighbour change of soul
   sand/magma or of water sources above them, schedule creation at
   +20t / destruction at +5t; the scheduled step rescans the
   contiguous source-water shaft and flips all cells in one outcome.
   Handle: base swapped soul sand↔magma (direction reversal),
   mid-column obstruction, flowing-water cap, waterlogged cap,
   column over column. Verify outcome edit cap vs tall shafts;
   raise or chunk deterministically if needed.
4. **Drag channel**: medium query (or a sibling query) reports drag
   direction for the entity's occupied cells; `zc-sim` player physics
   and `zc-entities` mob/item physics apply the decompiled
   acceleration/clamp constants [verify first]. Pin observable
   contract: ~11 b/s up, ~4.9 b/s down, launch out of surface,
   surface bounce, cannot swim down against upward column, items
   ride. Boat shake/sink as a named deferral if boats don't exist yet.
5. **Air refill** with the drowning system when it lands: inside
   column = air regains as if out of water; underwater mining penalty
   still applies (separate predicates, pin both). Until then record
   as named deferral, not silently dropped.
6. **Particles + sound** when those systems land: rising/spiralling
   bubbles, surface pop, ambient/enter events. Interim: none —
   do not fake with a textured cube.
7. **Generation** with ocean terrain: underwater magma clusters →
   natural whirlpools; observer detection falls out of step 3's
   block updates once observer exists.

`--` recommended held until steps 1–4 pass end-to-end (place soul
sand under source water → 20t later column → ride up at ~11 b/s →
remove base → 5t later plain water), with air refill and particles
as owner-approved named deferrals if `--` is wanted earlier.

## 5. Owner questions

- Land the 2 rows inert now (registration-first, per 2026-12-26
  «لا كمل بعدين») or hold until the inherent-fluid convention is
  decided, since allocation locks the convention in?
- Is bubble column the proving case for the inherent-fluid
  convention (simplest: no item, no geometry), ahead of kelp/seagrass?
- `--` criteria: is air refill part of identity, or a named deferral
  until drowning exists? Same for particles (invisible column).
- Exact decompiled drag constants to be verified before coding —
  accept Wiki observable speeds as the pin contract meanwhile?

## 6. Uncertainty

- [verify] Blast resistance 100 (Wiki) vs dump 0.0 — Wiki trusted,
  dump defect pattern matches other fluid rows.
- [verify] Push reaction enum value (Destroy assumed from "destroyed
  when moved by a piston").
- [verify] Recompute timing when the shaft is broken mid-column or
  water completes above a pre-placed base (20t/5t assumed symmetric).
- [verify] Decompiled `entityInside` acceleration/clamp constants,
  entity-vs-item branches, air-above launch boost, boat shake/sink
  timing.
- [verify] Bucket interaction with a bubble cell (assumed: buckets as
  water source, column recomputes).
- [verify] `BehaviorOutcome` edit cap vs very tall columns.
