# Block analysis: `copper_bars` (`minecraft:copper_bars` → `zc:copper_bars`)

Status: **studied 2026-12-26, analysis only**. No code, BLOCK-LIST, IDs, or
commits were changed by this report.

Sources, in the program's priority order:

1. Structured dump: `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json`
   and `items.json`, cross-checked against `1.21.11`.
2. Minecraft Wiki: "Copper Bars" and "Bars" for recipe, map colour,
   instrument, sound, oxidation/waxing, and placement semantics.
3. Current ZaCraftntion code: `zc-registry`, `zc-meshing`, `zc-physics`,
   `zc-sim`, `zc-behavior`, `zc-items`; prior analyses `iron_bars.md`
   (shared connection machinery), `copper_grate.md` and `copper_block.md`
   (oxidation family); Faithful source tiles under
   `~/workspace/faithful-ref/f{32,64}/`.

Headline: `copper_bars` is absent entirely, and it is the intersection of
two families, not a recolour of either: the pane/bars connection family
(**32 states**: `east/north/south/west` × `waterlogged`, multipart
post-plus-arms union geometry, immediate neighbour-derived recompute) and
the copper weathering family (**8 blocks** = 4 oxidation stages ×
waxed/unwaxed, so **256 states / 8 items** for copper bars alone; 288
states with iron bars). Two clone traps are already loaded in the tree:
the generic `_ if key.contains("copper")` props arm would paint it
stone-tier-gated with map colour 15, but Minecraft copper bars are
**any-pickaxe** (wooden/golden harvest) with map colour **0 `NONE`** —
both wrong, in opposite directions from the copper cubes. Hardness is
**5.0**, not the copper-cube 3.0. None of the identity systems exist yet:
multi-box union shapes, immediate connection recompute, sturdy-face
predicate, family-keyed culling, waterlogging, oxidation engine,
wax/scrape use actions, or even the `zc:copper_ingot` item its recipe
needs. Landing an inert `NonFull` box would fake two systems at once.
`--` held until connection geometry + recompute + oxidation transitions
preserving connection/waterlogged bits land together.

---

## 1. Minecraft specification

### 1.1 Identity, states, and family

| Property | Value | Source |
|---|---|---|
| Registry name | `minecraft:copper_bars` | blocks.json |
| 26.1 identity | block 342; states 7990–8021 (**32**) | blocks.json |
| 1.21.11 identity | block 341; states 7789–7820 (**32**, same layout) | blocks.json |
| State properties | `east`, `north`, `south`, `west`, `waterlogged`, all bool | blocks.json, Wiki |
| Dump default state | 8021 (26.1), 7820 (1.21.11); exact bit order `[verify]` | blocks.json |
| Item form | `minecraft:copper_bars`, stack 64 | items.json |
| Family | 4 stages × waxed/unwaxed = **8 blocks × 32 = 256 states**; + iron bars = 9 blocks / 288 states | blocks.json |
| Support / gravity | none; floats, no support needed | Wiki |
| Random tick | yes, via copper oxidation (unwaxed only) | Wiki |
| Renewable | yes, from copper ingots | Wiki |

Oxidation stage and wax are separate block identities, not state
properties; only connections and waterlogging are state bits. The
descriptor therefore needs two axes at once:
`(form = bars, stage 0..3, waxed bool)` from the copper descriptor,
crossed with `(connections 4 bits, waterlogged bool)` from the
pane/bars descriptor. Every oxidation/wax/scrape transition must
preserve the connection and waterlogged bits exactly — a transition
that resets arms is a visible defect in any built cage/window.

### 1.2 Static properties

| Property | Value | Source / note |
|---|---|---|
| Hardness | **5.0** (copper cubes are 3.0 — do not clone) | blocks.json, Wiki |
| Blast resistance | **6.0** | blocks.json |
| Emission | **0** | blocks.json `emitLight` |
| Light filtered / opacity | **0**; only normal distance falloff | blocks.json `filterLight` |
| Transparent | yes | blocks.json |
| Render type | cutout; Faithful tile alpha is binary (464/1024 opaque texels at 32x, 1856/4096 at 64x) | tile inspection |
| Flammable | no; lava does not ignite it | Wiki |
| Friction | 0.6 default | general block data |
| Push reaction | normal push/sticky pull, counts toward 12; contained water stripped on move | family rule |
| Map colour | **0 `NONE`** (invisible on maps) — all 8 variants, unlike copper cubes' per-stage colours | Wiki |
| Note-block instrument | default harp (not a copper trumpet variant) | Wiki |
| Sound group | dedicated `copper` sound type | Wiki |
| Redstone | non-conductor; does not relay power | partial-block behaviour |
| Mob spawning | not a valid spawn surface on post/arms | partial-block behaviour |
| Comparator output | none | — |
| Enderman pickup | no | general block behaviour |

Recorded consumers, not to invent: whether copper bars share iron bars'
ender-dragon immunity and zombie-villager curing speedup is `[verify]`
against the `#bars` tag / decompiled data before either system lands —
do not assume the iron-specific behaviours transfer, and do not derive
them from blast resistance or material name.

### 1.3 Mining, drops, crafting

- **Any pickaxe harvests it**, including wooden and golden. The dump's
  `harvestTools` resolves to wooden, copper, stone, golden, iron,
  diamond, and netherite pickaxes in both checked versions. In
  ZaCraftntion terms: `ToolTag::Pickaxe`, `ToolTier::Wood`,
  `requires_correct_tool = true`. This is the sharpest contrast with
  the copper cubes (stone-tier gate) and the reason the substring
  copper props arm must never reach this block.
- Mined without a pickaxe, it drops nothing. With a pickaxe it drops
  itself, preserving stage/wax identity; no Silk Touch required
  (contrast glass panes, silk-only).
- Crafting: **6 copper ingots → 16 copper bars**, two horizontal rows
  of three, crafting table required — fresh stage only. Exposed/
  weathered/oxidized bars are obtained by ageing placed fresh bars,
  not by crafting; waxed forms by **matching unwaxed bars + honeycomb**
  (crafting grid or honeycomb used on the placed block). No reverse
  recipe, no smelting back to ingots.
- Natural generation: none recorded `[verify]`; treat as craft/age-only
  until a structure source is confirmed.

### 1.4 Connection rules (shared with iron bars / panes)

Identical machinery to `iron_bars.md` §1.4; not repeated in full:

- Connection bits are neighbour-derived at placement and recomputed
  **immediately** on every relevant neighbour change; the player picks
  no orientation.
- Bars connect across the family: copper bars arm into iron bars,
  other copper stages/wax states, and clear/stained panes, and toward
  neighbours presenting a sturdy face. Exact connectable table
  `[verify]` against decompiled attachment logic; no Bedrock rules.
- Horizontal only; stacked bars are separate posts.
- Piston moves, explosions, `/setblock`/`fill`, and save/load must
  funnel through the same recompute; oxidation transitions must not
  disturb the bits (see §1.5).

### 1.5 Oxidation, waxing, scraping, lightning

Shared copper weathering system (`copper_grate.md` §1.4), with
bars-specific preservation requirements:

- Unwaxed bars oxidize normal → exposed → weathered → oxidized on
  random tick, neighbour-aware (Manhattan-distance scan; nearby
  lower/higher-stage copper changes probability). Exact constants
  `[verify]` from decompiled/Mojang data; no flat invented chance.
  Marwan's 2026-12-26 decision stands: registration first, oxidation
  physics later — but the state layout chosen now must make the later
  transition a pure identity swap preserving connection/waterlogged
  bits.
- Waxed bars never oxidize. Honeycomb on placed unwaxed bars waxes in
  place; axe on waxed bars removes wax only; axe on
  exposed/weathered/oxidized unwaxed bars scrapes back exactly one
  stage; axe on fresh unwaxed bars does nothing special. All preserve
  connection/waterlogged bits; all are use-on-block actions sharing the
  held-item seam (durability, sneak-bypass, Creative behaviour).
- Lightning deoxidizes struck/nearby unwaxed copper per the shared
  rule; waxed immune. Exact radius/probability `[verify]`.

### 1.6 Geometry, collision, rendering

Identical to `iron_bars.md` §1.5: centre post 2×2 px full height plus
one 2 px-thick full-height arm per true connection;
collision = outline = projectile/raycast = union of up to five boxes,
never the union's bounding AABB. Opacity 0, no full-face occlusion, no
opaque AO darkening.

- Texture: one Faithful tile per stage (`copper_bars.png`,
  `exposed_copper_bars.png`, `weathered_copper_bars.png`,
  `oxidized_copper_bars.png`), verified in both f32 (32×32) and f64
  (64×64) source clones, binary alpha, not yet bundled. Waxed variants
  reuse the stage artwork `[verify pack naming]` — so the family costs
  **4 new tiles**, not 8. Multipart faces need cropped UVs; stretching
  over a single inset box distorts rods/rails.
- Internal-face culling must be family-keyed across all bars/panes
  (iron ↔ copper ↔ pane, any stage/wax), not state-id equality:
  connected neighbours normally differ in connection bits, and a
  half-oxidized cage run must not double-render internal frames where
  stages meet.

### 1.7 Waterlogging

Waterloggable, as iron bars: contained water source flows from
non-solid faces, bucket fill/empty, lava interaction as contained
water, piston move strips it. The wet half is 16 of 32 states per
variant — 128 of the family's 256. Allocating dry-only now is the
shared append-only one-way decision (panes/slabs/stairs/fences/doors/
rails); uniformity argues for full 32-state allocation per variant
when the family lands.

---

## 2. ZaCraftntion today

### 2.1 Absent, and the feedstock chain is absent too

No `zc:copper_bars` state, item, tile, or recipe exists for any of the
8 variants; `docs/blocks/BLOCK-LIST.md` has all eight unmarked. At
time of writing the registry is at **927 states** (`BUILTIN_COUNT`)
and `BUILTIN_TILE_COUNT` is **454** (atlas capacity 1024), so
allocation cost (256 states, 4 tiles) is not the blocker — systems
are.

Unlike iron bars (whose `zc:iron_ingot` already exists), copper bars
cannot be made survival-obtainable today:

- `zc:copper_ingot` item does not exist; raw copper dead-ends (no
  furnace/smelting).
- `zc:honeycomb` item does not exist, so neither the waxed crafting
  recipe nor honeycomb-on-block waxing can resolve.
- The current `Recipe` shape can express 6 ingots → 16 bars with
  `needs_table = true` once the ingot exists; shaped-grid exactness
  remains absent generally.

### 2.2 Clone traps already in the tree

- The generic `_ if key.contains("copper")` props arm in
  `crates/zc-registry/src/builtin.rs` sets blast 6.0, **map colour
  15**, `SoundGroup::Metal`, **`ToolTier::Stone`**,
  `requires_correct_tool = true`. For copper bars, blast and the gate
  flag are right; map colour (must be 0), tool tier (must be Wood),
  and sound (dedicated copper type; no `SoundGroup::Copper` exists)
  are wrong. Any naive `cubes2.py`-style row named `*copper_bars*`
  silently inherits all three errors. The arm must be replaced by the
  copper descriptor, or bars arms must precede it explicitly with pin
  tests — descriptor preferred, per `copper_grate.md`.
- `opaque_cube` (how copper cubes/grates landed) would additionally
  invert opacity (15 vs 0), face occlusion, render layer, spawn
  surface, and redstone conduction. Bars are not cubes at all; there
  is no existing definition helper that fits.
- Hardness 5.0 vs copper-cube 3.0: copying a sibling copper row
  under-states mining time by 40%.

### 2.3 Shape and neighbour seams cannot express the block

Same blockers as `iron_bars.md` §2.2–2.4, verified still current:

- `BlockShape` is only `Empty/FullCube/SlabBottom/SlabTop/NonFull/
  Cross` (`crates/zc-registry/src/lib.rs`); `NonFull` is one AABB via
  duplicated meshing/physics extents tables. No multi-box union.
- `BehaviorEngine::neighbor_changed` (`crates/zc-behavior/src/lib.rs`)
  returns only deduplicated `ScheduleRequest`s; nothing rewrites a
  neighbour's derived state during edit application. No connection
  solver, no sturdy-face predicate, no placement-time bit derivation
  in `try_place`.
- Mesher same-block culling keys on exact state id, not family
  identity; multipart cropped-UV emission does not exist.

### 2.4 Copper systems absent

- No oxidation engine: props set no `random_tick` for copper, and
  random-tick dispatch has no copper arm. (Deferred by Marwan's
  2026-12-26 «لا كمل بعدين» — registration first.)
- Waxed copper cubes/grates landed as rows, but there is no wax/scrape
  use action, no honeycomb item, no lightning/weather system.
- No copper descriptor: forms × stages × wax are hand rows plus the
  substring arm. Bars would add 8 more hand rows × 32 states unless
  the descriptor lands first — the strongest argument yet for building
  it, since bars multiply every descriptor field (tile, item, recipe,
  transition target) by the connection/waterlogged cross-product.
- Schema gaps shared with iron bars: no `instrument` field (harp), no
  explicit redstone-conductor field, no `#bars` tag, no
  `SoundGroup::Copper`, no sturdy-face data.
- Copper pickaxe item absent (harvest row is tier-based, so it works
  when the tool lands); Creative inventory has no general
  family-collapse mechanism (256 states must show as 8 entries).

---

## 3. Gap table

| # | Gap | Severity | Notes |
|---|---|---|---|
| 1 | No states/items/tiles/recipes (8 variants) | blocker (identity) | 256 states, 8 items, 4 tiles |
| 2 | No multi-box union shape | blocker | shared with iron bars/panes/stairs/fences |
| 3 | No immediate neighbour recompute seam | blocker | schedule-only `neighbor_changed` |
| 4 | Connectable/sturdy-face predicate undefined | blocker | exact table `[verify]` |
| 5 | Substring copper arm misclassifies bars | high | stone tier + map 15 + Metal; must be Wood + map 0 + copper sound |
| 6 | No copper descriptor | high | bars multiply hand-row cost by 32 |
| 7 | Oxidation/wax/scrape/lightning absent | high (deferred by owner) | transitions must preserve connection/waterlogged bits |
| 8 | `zc:copper_ingot` + `zc:honeycomb` absent | high | recipe and waxing unresolvable; smelting chain missing |
| 9 | Family-keyed culling absent | high | iron↔copper↔pane, mixed-stage runs |
| 10 | Waterlogged half (128 states) | medium | allocate now vs later is append-only one-way |
| 11 | Instrument/conductor/tag/`SoundGroup::Copper` missing | medium | harp, non-conductor, `#bars` |
| 12 | Creative inventory would flood 256 states | low | collapse to 8 entries |
| 13 | Dragon-immunity/curing transfer unknown | deferred | `[verify]`; do not assume iron behaviours |

---

## 4. Implementation plan (dependency-ordered)

1. **Shared multi-box shape model** (registry descriptor consumed by
   meshing + physics): state → fixed-capacity box list; retire the
   duplicated `NonFull` extents tables into it. Bars/panes post+arms;
   stairs/fences/walls/doors reuse. (Same step 1 as `iron_bars.md`.)
2. **Immediate neighbour-update seam** at edit application (behaviour
   + sim root): recompute derived states for edited cell + horizontal
   neighbours same tick, incl. piston/explosion/command/behaviour
   edits and replay.
3. **Connection predicate as data**: `#bars` + panes family membership,
   per-face sturdy-face query with explicit exceptions, pinned from
   decompiled/authoritative data.
4. **Copper descriptor** (`zc-registry`): `(form, stage, waxed)` table
   carrying state-id ranges, item keys, tiles, map colours, transition
   targets; replace the substring copper props arm. Bars rows record
   hardness 5.0, blast 6.0, `ToolTag::Pickaxe`, `ToolTier::Wood`, gate
   true, self-drop per variant, map 0, copper sound, opacity 0,
   cutout, no face occlusion, spawn-surface false. Pin tests assert
   bars do **not** inherit stone tier / map 15.
5. **Family allocation**: 8 variants × 32 states (if §5 chooses full
   waterlogged allocation), layout chosen so oxidation/wax/scrape is
   an identity swap preserving the 5 state bits; 8 stack-64 items;
   4 Faithful stage tiles bundled in both packs, waxed reusing stage
   tiles. Creative inventory collapses to 8 entries.
6. **Meshing**: multipart post/arm quads, cropped UVs, arm end-cap
   suppression, family-keyed internal-face culling across
   iron/copper/panes and mixed stages. Pin quad counts for
   post/straight/L/T/cross; mixed-stage run shows no doubled frames.
7. **Physics/raycast/projectiles**: union-box collision/targeting from
   the same boxes as meshing, agreement test; straight run blocks
   entities, L empty quadrant passes rays, stacked bars form no
   vertical arm.
8. **Placement/edit integration**: initial bits from neighbours, no
   orientation input; neighbour place/break/piston/explosion/setblock
   recomputes same tick; waterlogged placement when wet states land.
9. **Obtaining chain**: `zc:copper_ingot` (furnace wave) → recipe
   6 ingots → 16 fresh bars, table required; `zc:honeycomb` → waxed
   crafting recipes per stage. No reverse/smelt recipe.
10. **Weathering engine + use actions** (owner-deferred, recorded):
    neighbour-aware random-tick oxidation, honeycomb wax, axe
    scrape/unwax, lightning deoxidize — all preserving connection/
    waterlogged bits, through the shared use-on-block seam.
11. **Deferred consumers**: dragon immunity / curing if `[verify]`
    confirms transfer, structure generation if any source exists,
    projectile/mob-sight consumers of the union shape.

`--` recommended only after steps 1–9 land with pin tests and
Marwan's visual verdict on a mixed iron/copper/pane cage run (rod
continuity, corner/T/cross joins, stage-meet culling); step 10 can be
a named deferral only if Marwan accepts bars that never age — an
inert row before that is registration, not parity.

---

## 5. Owner questions

1. **Waterlogged allocation**: full 32 states × 8 variants now (wet
   half inert until waterlogging) or 16 dry now, wet appended later?
   Recommended: full allocation, uniform with iron bars/panes.
2. **Family wave scope**: copper bars with iron bars + clear pane as
   the proving rows, or iron/pane first and copper bars once the
   copper descriptor + ingot chain exist? Recommended: shared systems
   once; copper bars join when descriptor lands, since hand-rowing
   256 states invites the substring-arm errors.
3. **Descriptor timing**: build the copper `(form, stage, waxed)`
   descriptor before any bars allocation, or explicit bars arms first?
   Recommended: descriptor first; bars are the multiplier that makes
   hand rows untenable.
4. **`--` criteria**: hold until connection geometry + recompute +
   recipe chain + visual verdict (oxidation as named deferral), or
   also require ageing/wax/scrape? Registration-first decision
   (2026-12-26) suggests the former, but it is Marwan's call.

## 6. Uncertainties flagged, not invented

- Exact connectable-neighbour table and sturdy-face exceptions
  `[verify]` against decompiled attachment logic.
- Dump default-state bit order `[verify]` before encoding layout.
- Dragon-immunity and zombie-villager-curing transfer from iron bars
  `[verify]`; natural generation source `[verify]`.
- Waxed tile reuse in Faithful packs `[verify pack naming]`; exact
  arm end/top/bottom UV crops `[verify]` against Mojang model data.
- Oxidation constants and lightning radius/probability `[verify]`
  from decompiled data when the weathering engine is built.
