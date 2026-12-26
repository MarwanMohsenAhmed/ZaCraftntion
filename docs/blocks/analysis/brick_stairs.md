# Brick stairs — deep analysis

Status: studied 2026-12-26. `brick_stairs` is absent from ZaCraftntion:
no states, no item, no recipe, and no stair geometry of any material in
the tree. Analysis only — allocates no IDs, changes no code or
BLOCK-LIST, claims no `--`.

Landing it needs **80 states, 1 item, 0 new tiles**: every face reuses
the existing Faithful `bricks` tile (tile 183, verified bundled in both
32x and 64x packs). It is one row of the 58-material stairs family
(58 × 80 = 4,640 states in the 26.1 dump), so it must land through the
descriptor + shared geometry machinery designed in
`docs/blocks/analysis/oak_stairs.md`, never as a hand-written copy.
This document records only what is brick-specific plus the shared
contract; the full corner algorithm, geometry tables and dependency
plan live in the oak analysis and are not duplicated here.

Target edition: **Java Edition**.

Sources: local PrismarineJS `minecraft-data` 26.1 dump (`blocks.json`,
`items.json`, read directly), Minecraft Wiki "Brick Stairs" / "Stairs"
infobox facts (map colour, sound, instrument — absent from the dump),
`docs/blocks/analysis/bricks.md`, `oak_stairs.md`,
`cobblestone_stairs.md`, current code (`zc-registry`, `zc-items`,
`zc-meshing`, `zc-sim`, `zc-behavior`, `zc-physics`).

## Verdict

Brick stairs are the pickaxe-gated, stonecutter-eligible counterpart to
oak stairs, and every brick-specific value differs from the wooden
template in a way a clone would get wrong:

1. **Harvest gate.** Any pickaxe (wooden through netherite, incl.
   copper/golden) harvests; bare hand or wrong tool takes 200 ticks
   and drops **nothing**. Oak stairs drop by hand in 60 ticks. Copying
   the oak row (axe, no gate) is the primary clone trap.
2. **Static row is the bricks row, not a wood row:** hardness 2.0,
   blast **6.0** (oak 3.0), map colour **28 COLOR_RED** (oak 13),
   sound Stone, instrument **bass drum** (oak: bass), non-flammable,
   not fuel. The base `zc:bricks` props arm already carries exactly
   these values (`builtin.rs`: blast 6.0, map 28, Stone, Wood tier,
   `requires_correct_tool = true`), so the descriptor row can inherit
   from the base block — but inheritance must be explicit per-field,
   because other materials diverge (e.g. quartz stairs vs quartz
   block hardness).
3. **Two obtaining routes, both from the block, not the item:**
   crafting 6 × `bricks` → 4 brick stairs (table, stair pattern),
   and stonecutter 1 × `bricks` → 1 brick stairs. The ingredient is
   the **bricks block** in both; the singular `brick` item is only an
   ingredient of the base block (4 brick → 1 bricks). A recipe keyed
   on `zc:brick` would be a silent 4× price cut. Note the name
   asymmetry itself: block/item `brick_stairs` (singular) vs base
   `bricks` (plural) — key strings must not be derived by suffixing
   the base name (`bricks_stairs` does not exist in Minecraft).

Everything else — multi-box geometry, neighbour-derived `shape`,
placement facing/half, waterlogging, shape light occlusion — is the
shared stairs contract (§2) and is blocked on the same three missing
systems as oak: multi-box shapes, the immediate neighbour-update seam,
and placement context (horizontal facing + hit-height half).

## 1. Minecraft specification (brick-specific)

| Property | Java Edition brick stairs |
|---|---|
| Block states | `facing` ×4 · `half` ×2 · `shape` ×5 · `waterlogged` ×2 = **80** |
| Defaults | `facing=north, half=bottom, shape=straight, waterlogged=false` |
| Dump identity | 26.1 block 370, states 8678–8757, default state 8689; item 420 |
| Item form | `brick_stairs`, stack 64 |
| Hardness / blast | 2.0 / 6.0 (identical to `bricks`) |
| Tool | Pickaxe fastest **and required** — any tier; hand 200 ticks, no drop |
| Light emission / filtering | 0 / 0 in dump (shape occlusion, §2; base `bricks` is filterLight 15 — do not copy) |
| Map colour | 28 COLOR_RED |
| Sound | Stone |
| Flammable / fuel | No / no (oak: 5/20, fuel 300 — clone trap) |
| Note-block instrument | Bass drum (stone-class; oak: bass) |
| Waterloggable | Yes |
| Push reaction | Normal |
| Redstone | Not a conductor; flat top of `half=top` supports dust/repeaters/torches/levers/plates/rails |
| Tags | `stairs`, `mineable/pickaxe` (not `wooden_stairs`) |
| Drops | Itself, pickaxe only; Silk/Fortune irrelevant |
| Crafting | 6 `bricks` → 4, crafting table, stair pattern either mirror |
| Stonecutter | 1 `bricks` → 1 (the cheaper route; oak is a recorded negative) |

Survival chain note: the feedstock is only partly live. `zc:bricks`
(state 645) and its recipe (4 `zc:brick` → 1, inventory-legal) exist,
and clay now drops `zc:clay_ball`, but `zc:brick` itself has **no
producer** — smelting a clay ball needs the absent furnace. Brick
stairs would therefore be creative-fed until the furnace wave, exactly
like their base block; that is a named deferral, not a stairs defect.

Texture: single `bricks.png` on all faces (Faithful tile 183 already
bundled 32x+64x, single-frame). Brick courses make UV cropping
unusually visible: a quarter-step side must show the corresponding
half of the course pattern, and `uvlock`-equivalent orientation must
keep courses horizontal and continuous across tread/riser/side for
every facing — a squashed or rotated course reads instantly as wrong,
more so than planks. This is the best visual test case for the mesher
sub-box UV work.

## 2. Shared stairs contract (summary; oak analysis is authoritative)

- **Geometry:** half slab + quarter steps in the opposite half;
  `straight` = 2 quarters, `inner_*` = 3, `outer_*` = 1. Same boxes
  for collision, outline/targeting and rendering; per-sub-face
  culling; cropped UVs. `BlockShape` today (`Empty | FullCube |
  SlabBottom | SlabTop | NonFull | Cross`) cannot express this, and
  a `NonFull` centred-box fake is worse than absent.
- **`shape` is neighbour-derived**, recomputed immediately (same
  tick) on placement and every horizontal neighbour change, joining
  stairs of **any** material with equal `half` — a brick stair
  corners an oak stair and vice versa. Outer corners from a
  perpendicular stair on the back side, inner from the tread side,
  outer tested first, `canTakeShape` veto from a parallel same-facing
  neighbour. `neighbor_changed` is schedule-only today; delay-1
  recompute is an observable deviation (and a replay-hash one).
- **Placement:** `facing` = player horizontal yaw quadrant (pitch
  ignored); `half` from clicked face + hit-point fractional Y
  (top face or lower half of side → bottom; bottom face or upper
  half → top); no support requirement, floats freely; placing into
  water sets `waterlogged`.
- **Light:** shape-based occlusion (`useShapeForLightOcclusion`),
  dump `filterLight` 0. Interim scalar opacity 0 + per-state
  `face_occlusion` mask is an approximation that must be a documented
  decision with pin tests, per oak §4.7.
- **Movement:** 0.5 tread is climbable by existing step-assist 0.6;
  no fall-damage reduction; mobs path stairs as a slope.
- **Edit-path audit:** piston move, explosion, `/setblock`, `/fill`,
  structure placement and save load must all funnel through the same
  immediate recompute, or stored `shape` desyncs from neighbours.

## 3. Current ZaCraftntion behaviour

- **Absent entirely.** No `brick_stairs` key/state/item/recipe in any
  crate (grep clean); `/give brick_stairs` cannot resolve.
- **Base block ready:** `zc:bricks` state 645, tile 183 in both
  Faithful packs, item row, recipe 4 brick → 1 bricks
  (`needs_table: false`), props arm correct (blast 6.0, map 28,
  Stone, Wood-tier pickaxe gate). The descriptor row has a verified
  inheritance source.
- **No stairs machinery at all:** no multi-box shape representation
  (meshing/physics each keep a single-box extents table, already
  known to drift), no immediate derived-state seam, no horizontal-
  facing/hit-height placement arm, no waterlogging, no stonecutter,
  no `instrument` field in `BlockProps`, creative inventory has no
  family variant-hiding for 80 states/material.
- **Crafting** can express 6 bricks → 4 stairs today as count-only
  shapeless + `needs_table` (same documented pattern deviation as
  other shaped recipes); the stonecutter route cannot be expressed.

## 4. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | Multi-box shape shared by meshing/physics/raycast/overlap | **Blocker** (shared) | `zc-registry` + consumers |
| 2 | Immediate neighbour-derived `shape` recompute seam | **Blocker** (shared) | `zc-behavior` / root |
| 3 | 80 states + item + crafting recipe absent; family descriptor absent | High | `zc-registry`, `zc-items` |
| 4 | Placement facing/half context absent | High (shared) | `zc-sim` |
| 5 | Mesher sub-box faces, cropped course-continuous UVs, per-quarter culling | High (shared) | `zc-meshing` |
| 6 | Stonecutter route 1 bricks → 1 stair — whole station absent | Medium | new station + `zc-items` |
| 7 | `zc:brick` has no producer (furnace/smelting absent) — creative-fed chain | Medium (named deferral) | furnace wave |
| 8 | Waterlogged behaviour; shape light occlusion exactness | Medium (shared) | fluids / `zc-lighting` |
| 9 | Instrument field (bass drum) absent from `BlockProps` | Low (shared) | `zc-registry` |
| 10 | Creative-inventory variant hiding; sturdy-face rows; generation | Low (shared) | `zc-ui`, registry, `zc-terrain` |

## 5. Implementation plan (brick row within the stairs wave)

1. Land shared infrastructure per oak §4.1–4.6 (box-list shape,
   `STAIR_MATERIALS` descriptor, immediate recompute seam, placement
   arm, mesher, physics). Do not land brick stairs before it; an
   inert straight-only stair is a visible fake.
2. Descriptor row: name `brick_stairs` (singular — explicit string,
   never derived from `bricks`), base `zc:bricks`, tile 183 all
   faces, hardness 2.0, blast 6.0, pickaxe/Wood-tier/gate, map 28,
   Stone, ignite/burn 0/0, fuel 0, instrument bass drum. Pin tests
   assert every field against the base-block arm so a future base
   change cannot silently desync the stair (or vice versa).
3. Item row (stack 64, default north/bottom/straight/dry), loot
   self-drop gated by pickaxe (hand-break drops nothing — pin the
   200-tick/no-drop case against the oak 60-tick/drop case), recipe
   6 `zc:bricks` → 4 `needs_table`, creative inventory one entry.
4. Tests: shared §1.6 truth table run with mixed materials
   (brick↔oak cornering, half mismatch, veto), course-continuity
   visual check in block preview for all four facings × inner/outer,
   gate/loot pins, save/load round-trip of all 80 states.
5. Stonecutter row (1 bricks → 1) lands with the stonecutter system;
   record it in the descriptor now so the station wave is data-only.

## 6. Deferred, with reasons

- **Stonecutter route** — absent station; crafting route suffices to
  land the block, cheaper route recorded above.
- **Furnace-fed survival chain** — `zc:brick` producer waits on
  smelting; stairs inherit the base block's creative-fed status.
- **Waterlogged behaviour, exact shape light occlusion** — shared
  deferrals; state allocation (80 incl. waterlogged vs 40 dry) is
  the append-only one-way choice already flagged in oak §6.
- **`--`** — hold until geometry + corner algorithm + placement +
  immediate recompute land together; whether stonecutter/furnace/
  waterlogged may lag `--` is an owner call (recommend: stonecutter
  and furnace may lag as named deferrals, geometry may not).

## 7. Owner questions

1. Brick stairs in the first stairs family wave (oak + cobblestone +
   brick + stone brick — exercises axe/no-gate, pickaxe/gate,
   stonecutter both ways), or oak alone first? (Recommended: the
   four-material proving set; brick is the course-UV test case.)
2. Descriptor inheritance from base block per-field explicit, or
   full row duplication with equality pin tests? (Recommended:
   explicit row + pins; quartz-class divergences make silent
   inheritance unsafe.)
3. `--` criteria for stairs re stonecutter/furnace/waterlogged lag
   (shared with oak §6.4–6.5).

## 8. Uncertainties flagged, not invented

- Hit-height boundary comparison for `half` and clicking a stair's
  own tread/riser (shared, oak §7).
- Per-face sturdy/support table and mob spawn-surface status per
  half/shape (shared).
- Exact interim `face_occlusion` masks per shape (shared).
- Whether brick stairs appear in any generated structure in 26.1
  worth prioritising (villages use brick-family blocks in some
  variants) `[verify before generation wave]` — no generation claim
  made here.
