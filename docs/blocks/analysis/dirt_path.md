# dirt_path — deep analysis and exact-parity plan

Block: `minecraft:dirt_path` → proposed ZaCraftntion `zc:dirt_path`.
Analysed at HEAD `eb7ebdc` (registry **927 states** = air + 926
`BUILTIN_DEFS`, tiles **454** `BUILTIN_TILE_COUNT`, studied
963/1168 by `grep -c " -$"`). Sources: PrismarineJS minecraft-data
26.1 + 1.21.11 local dumps (block/item rows read directly),
Minecraft Wiki `Dirt Path` page (behaviour, map colour, sound —
the dump carries none of those). Conflict order: official >
structured dump > Wiki. **The block does not exist in the tree**:
no state, no item row, no tiles bundled, no shovel-flatten action;
every dirt-family analysis so far (dirt, coarse_dirt, podzol)
records it as a missing conversion target. This file is the
landing spec for the block plus the two conversions that give it
identity (shovel in, hoe out) and the cover-reversion rule.

## 0. Verdict in one paragraph

Dirt path is the cheapest missing dirt-family block and the
proving case for the **use-on-block seam**: one stateless row,
15/16-high exactly like farmland (whose meshing + physics extents
already exist and can be shared), two Faithful tiles verified in
both packs, and three behaviours — shovel-flatten creation from
six source blocks, hoe-till to farmland, instant reversion to
dirt under a solid cover. None of the three is expressible
today: there is no use-on-block system in `zc-sim` (the only
tool-use in the tree is viewer-side axe stripping in
`crates/zc-render/examples/viewer.rs`, Survival-only, with the
known Creative bug), and neighbour updates are schedule-only
(`BehaviorEngine::neighbor_changed` returns `ScheduleRequest`s,
never same-tick edits), so cover-reversion would land a tick
late. An inert 15/16 row alone would be a creative-only
decoration that can never be made in Survival — the exact fake
class the programme refuses — so the row should land **with** the
flatten/till conversions in one tool-use wave, not before it.
`--` held until flatten + till + cover-reversion + spawn
suppression are pinned; village generation is a recorded system
deferral (owner Q2).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified, identical in 26.1 and 1.21.11 apart from ids:
block id **666** (26.1) / 664 (1.21.11), **1 state** (no
properties; 26.1 state 14815, 1.21.11 state 14613), hardness
**0.65**, resistance **0.65**, filterLight **0**, emitLight 0,
material `mineable/shovel`, stack 64, drops item id 28 = **dirt**
in both dumps. Item row exists (26.1 item 524 / 1.21.11 item
523, stack 64) but is **not survival-obtainable**: Creative
inventory, commands, or pick-block only. In Java, mining drops
**1 dirt always — Silk Touch included** (Bedrock Silk Touch
self-drop is a negative: do not implement). No harvest gate:
any tool or bare hand drops the dirt; shovel is merely fastest.
Mining time by hand = 0.65 × 1.5 = 0.975 s class (harvestable
formula `ceil(h×30/speed)` in our engine).

Wiki infobox: Java transparent **Yes** (partial block; light
passes per shape-aware directional opacity — same caveat as
farmland, exact per-direction table [verify against Mojang
light engine before encoding]; dump filterLight 0 agrees it is
not a light blocker), **map colour 10 DIRT**, note-block
instrument default harp, sound type **`grass`** (not gravel —
clone trap: dirt/farmland are gravel, dirt path and grass block
are grass; break/place `block.grass.*` pitch 0.8), flammable
No, catches fire from lava: block **yes** / item no [verify —
farmland carries the same row; the field does not exist in our
schema yet]. Shape: full footprint, **15/16 high** — identical
box to farmland. Consequences of the inset top: torches,
buttons, and other full-block-requiring attachments cannot be
placed on top of it; wall-mounted blocks cannot attach to its
sides [verify side-attachment against ladder/torch rules when
those land]; redstone wire on top sits at 15/16 [verify wire
support rule — wire needs a sturdy top face; dirt path top is
sturdy in Java despite the inset, wire is placeable on paths in
practice, pin in the wire analysis]. **Hostile mobs cannot
spawn on it** (Wiki usage section) — spawn suppression is part
of its identity, not a side effect: `isValidSpawn` false, same
class as farmland. Push reaction Normal (pistons move it; it
does not revert when pushed — reversion is cover-triggered
only) [verify piston-head-down conversion: farmland converts
when a piston head extends into/above it; whether dirt path
shares the `turnsToDirt`-style hook for piston heads is
unverified — pin before encoding]. Not replaceable, not
gravity, no random tick, no block entity, not waterloggable
(placing it in water replaces the fluid; water flowing over it
does not revert it [verify flowing-water interaction — paths
under shallow village water exist in generation]).

Textures: `dirt_path_top.png` (top), `dirt_path_side.png`
(sides), **dirt texture on the bottom** (no
`dirt_path_bottom.png` exists — reuse the dirt tile, same as
grass block bottom). No tint: the top is pre-coloured
desert/savanna-grass brown in the texture itself.

### 1.2 Creation (shovel flattening) — the identity behaviour

- Shovel use on the **top or side** face (never bottom) of
  **dirt, grass block, coarse dirt, mycelium, podzol, or rooted
  dirt** → dirt path, **1 durability**, `item.shovel.flatten`
  sound (vol 1.0, pitch 1.0 Java). Any shovel tier, instant.
  This is the `#turns_into_dirt_path` tag; the six members are
  exhaustive — farmland, mud, moss, sand etc. refuse (negatives
  pinned). Snowy grass block: flattenable as grass block when
  the above cell is air (snow layer above refuses via the air
  rule, not via the source list) [verify].
- The cell **above must be air** — any block above (snow layer,
  torch, plant, slab) refuses the flatten, mirroring hoe
  tilling. This resolves the open question left in
  `podzol.md`: yes, flattening checks the above cell.
- Sneak-bypass: sneaking while right-clicking places the held
  block instead of flattening (standard use-on-block rule;
  applies to hoe and axe too) [verify against Java interaction
  order when the seam is built].
- Creative: flattening works in Creative and costs no
  durability (contrast our viewer-side axe strip, which does
  nothing in Creative — that bug must not be cloned into the
  seam).
- Rooted dirt flattens directly to path (no hanging-roots
  by-product — that is the hoe conversion, a different arm).

### 1.3 Conversions out

- **Hoe use on dirt path → farmland `moisture=0`**, 1
  durability, `item.hoe.till`. This makes dirt path the
  intermediate that lets podzol/mycelium (untilable directly)
  reach farmland: shovel → path → hoe → farmland. The hoe
  allowlist is therefore dirt / grass block / dirt path →
  farmland, coarse dirt / rooted dirt → dirt (two-pass),
  podzol / mycelium refuse.
- **Cover reversion**: dirt path converts to **dirt instantly**
  (same tick, neighbour update) when a block with solid
  material is placed on top of it. "Solid" is the sturdy-face /
  solid-material predicate, not merely non-air: a torch, plant,
  snow layer, or bottom slab [verify slab classes: bottom slab
  top face is at 8/16 — does it count as solid cover? Java
  checks the above block's material solidity / `isSolidRender`
  class predicate; pin exact predicate against Mojang
  `DirtPathBlock.updateShape` before encoding] — village
  generation can still produce paths under blocks because
  generation does not run the update. Falling blocks landing on
  it, piston-pushed blocks arriving above it, and `/setblock`
  above it all trigger the same neighbour update in Java.
- Breaking: drops 1 dirt (see 1.1). Explosion: drops dirt with
  the usual decay [verify — no special loot table]. Enderman
  cannot pick it up (not in `enderman_holdable`; dirt is —
  negative pinned). Grass/mycelium spread does not convert it
  (spread targets dirt only). Bone meal does nothing. Sniffer
  does not dig it [verify tag membership — `#sniffer_diggable_block`
  contains dirt-family members; dirt path membership unverified].

### 1.4 Generation

Village pathways replace grass blocks with dirt path in all
village types except desert (smooth sandstone). No other
natural generation. Our terrain has no villages/structures, so
generation is a system deferral, recorded not faked (owner Q2).

## 2. Current ZaCraftntion state

- **Absent entirely.** No `zc:dirt_path` in
  `crates/zc-registry/src/builtin.rs` (grep clean), no item row
  in `crates/zc-items`, no tiles in either Faithful pack
  directory (453 tile files per pack vs `BUILTIN_TILE_COUNT`
  454 — count includes the procedural fallback accounting; dirt
  path tiles are not among them). BLOCK-LIST line 685 unmarked.
- **The 15/16 infrastructure already exists** thanks to
  farmland: `FARMLAND_EXTENTS` in `crates/zc-meshing/src/mesher.rs`
  (`non_full_extents`) and the matching arm in
  `crates/zc-physics/src/shapes.rs` (`non_full_shape`, fixed in
  wave 25 after the audit found physics missing the box). Dirt
  path is the second customer of the identical box — the
  duplicated meshing/physics extents tables are the known drift
  hazard; adding a third copy of the literal would repeat it.
- **All six flatten sources exist**: dirt (state 2), grass
  block (3, snowy 124), coarse dirt, podzol (+snowy), mycelium,
  rooted dirt — all shovel-tagged opaque cubes. Farmland
  (650–657) exists as the hoe target. Shovel items exist in all
  five tiers (`zc-items`, speeds 2/4/6/8/12, durabilities
  59/131/250/1561/32); hoe items likewise. The conversion graph
  is fully stocked; only the middle block and the action seam
  are missing.
- **No use-on-block seam.** `crates/zc-sim/src/interaction.rs`
  `try_place` hard-codes exactly one use: lever toggle before
  hotbar validation. Axe stripping lives in the viewer example
  (Survival-only, Creative bug). There is no sneak-bypass, no
  clicked-face use dispatch, no durability charge path for use
  actions, no use sound hook. Flatten + till + strip are three
  customers waiting on one seam.
- **Neighbour updates are schedule-only.**
  `BehaviorEngine::neighbor_changed` returns deduplicated
  `ScheduleRequest`s; nothing applies a same-tick edit in
  response to a placement. Cover-reversion via the schedule
  queue would be observable-wrong (path visibly survives one
  tick under a placed block, and a fast break of the cover
  would leave a path Java would have reverted). This is the
  shared immediate-update seam (sponge, dispenser, note block,
  bed partner, concrete powder, rail support all queue on it).
- **Spawn surface derivation is shape-based**:
  `apply_minecraft_props` sets
  `spawn_surface = has_collision && shape == FullCube`, so a
  `NonFull` dirt path gets `spawn_surface = false`
  automatically — correct for hostile-spawn suppression, but
  only by accident of the derivation; it must be pinned by an
  explicit arm + test so a future derivation change cannot
  silently make paths spawnable (farmland relies on the same
  accident today).
- **Redstone conductor derivation** keys on the Opaque render
  layer (`is_redstone_conductor` in `zc-behavior/src/redstone.rs`).
  Farmland landed `opacity 15 + face_occlusion ALL + Opaque`
  despite dump filterLight 0, and dirt path would clone that:
  conductor = true. In Java, dirt path/farmland are **not**
  redstone conductors (partial blocks do not conduct) — the
  farmland row already carries this defect; cloning it doubles
  the debt. The row split needed is the tinted-glass lesson:
  opacity/occlusion/layer/conductor are separate axes and the
  schema derives two of them. [Verify farmland conductor status
  in-tree before the wave; if wrong there, fix both rows in the
  same commit with pin tests.]
- **Light**: `opacity 15` (farmland clone) blocks sky/block
  light like a full cube, but Java dirt path is transparent
  (filterLight 0, shape-aware directional). Same defect class
  as farmland; a path at the bottom of a 1-wide shaft currently
  would darken it fully. Encoding true directional opacity
  needs the light engine to read shape — recorded, not solved
  by this block alone.
- **Sound**: `SoundGroup::Grass` exists (grass block arm).
  `item.shovel.flatten` has no producer (no audio engine);
  record the sound id in the seam design so it is not lost.
- **Faithful tiles verified**: `dirt_path_top.png` +
  `dirt_path_side.png` present in both sparse clones
  (`~/workspace/faithful-ref/f32` 32×32, `f64` 64×64),
  single-frame, no `.mcmeta` animation. Bottom reuses the
  existing dirt tile. Allocation: **1 state / 1 item / 2 tiles**.

## 3. Gap table

| # | Behaviour | Minecraft | ZaCraftntion today | Size |
|---|-----------|-----------|--------------------|------|
| 1 | Block row (0.65/0.65, shovel, map 10, grass sound, drop dirt) | yes | absent | S |
| 2 | 15/16 meshing + physics box | yes | extents exist (farmland), no arm for path | S |
| 3 | Faithful top/side tiles, dirt bottom | yes | in clones, not bundled | S |
| 4 | Item row (creative/give/pick-block, stack 64) | yes | absent | S |
| 5 | Shovel flatten ×6 sources, top/side face, air-above, 1 durability | yes | no use-on-block seam | M (shared seam) |
| 6 | Hoe till path → farmland m0 | yes | no seam; farmland exists | S once seam lands |
| 7 | Cover reversion to dirt, same tick | yes | schedule-only neighbour updates | M (shared immediate seam) |
| 8 | Hostile spawn suppression | yes | accidental via shape derivation, unpinned | S (arm + test) |
| 9 | Silk Touch still drops dirt (Java) | yes | no Silk Touch at all; default drop arm must say dirt explicitly, never self | S |
| 10 | Non-conductor (partial block) | yes | conductor derives from Opaque layer; farmland clone would conduct | S–M (schema axis) |
| 11 | Directional light transparency (filterLight 0) | yes | opacity-15 clone blocks light fully | M (light engine reads shape) |
| 12 | Attachment refusals (torch/button on top, wall items on sides) | yes | no sturdy-face predicate | M (shared) |
| 13 | Sneak-bypass + Creative flatten free | yes | no seam; viewer strip has opposite Creative bug | S once seam lands |
| 14 | Flatten/till sounds | yes | no audio engine | deferred (record ids) |
| 15 | Village pathway generation | yes | no structures | deferred (owner Q2) |
| 16 | Catches fire from lava (block) | yes [verify] | no schema field | deferred (fire wave) |

## 4. Dependency-ordered plan

1. **Use-on-block seam in `zc-sim`** (owning crate: sim, with
   registry predicates): right-click dispatch order = sneak
   bypass → block use (lever toggle migrates here) → held-item
   use-on-block (axe strip migrates from viewer, Creative fixed)
   → place. The seam receives clicked face, held item, game
   mode; returns edit + durability charge + sound id. Flatten
   and till are table arms in this seam, encoded once:
   shovel × {dirt, grass, coarse, mycelium, podzol, rooted} →
   path; hoe × {dirt, grass, path} → farmland m0; hoe ×
   {coarse, rooted} → dirt (+hanging roots item when it
   exists). Air-above and face rules live in the table, not per
   arm. This seam is the same one bone meal, shears, flint and
   steel, honeycomb wax/scrape queue on — dirt path is its
   cheapest proving customer, which is why this block should
   not land inert ahead of it.
2. **Row + geometry + tiles** (registry/meshing/physics/items):
   append 1 state (next free id at landing time — do not
   pre-claim), `NonFull`, hardness 0.65, shovel, blast 0.65,
   map 10, `SoundGroup::Grass`, `drop = Some("zc:dirt")`
   explicit arm (the default variant-drop derivation would
   otherwise drop `zc:dirt_path` — the single most likely
   landing bug), `spawn_surface = false` explicit. Share the
   farmland 15/16 extents via one named constant consumed by
   both meshing and physics arms (kill the literal duplication
   while touching it). Bundle the 2 Faithful tiles into both
   packs, top/side/dirt-bottom face mapping. Item row
   `block_item("zc:dirt_path", …)` for creative/give; ensure
   Creative inventory lists it once (farmland's eight-variant
   flood is the anti-pattern).
3. **Immediate neighbour-update seam** (behavior + composition
   root): placement/edit application runs same-tick reactive
   edits before the schedule queue. Dirt path arm: if the cell
   above is solid-material [predicate pinned per §1.3], revert
   to dirt. Farmland cover-conversion rides the same arm —
   land both together, they are the same Java hook shape.
4. **Conductor axis split** (registry schema + redstone):
   explicit `redstone_conductor` prop (or derive from
   shape == FullCube && opacity == 15) so path + farmland stop
   conducting; pin tests for both. Do not clone the farmland
   row before this is decided — clone traps §5.
5. **Pin tests**: flatten each of six sources (top + side face
   succeed, bottom refuses, covered refuses, durability −1,
   Creative free, sneak places instead); hoe path → farmland
   m0; podzol → path → farmland chain; cover place → dirt same
   tick, torch/snow above → path survives; mine by hand/shovel
   → dirt; spawn_surface false; conductor false; 15/16 collision
   (entity stands 1/16 low, raycast hits the rim).
6. **Deferred, recorded**: directional light opacity (light
   engine shape read — farmland shares), sturdy-face attachment
   refusals, flatten/till audio ids, lava-ignition field,
   village generation, sniffer/enderman tag negatives (encode
   when those systems land).

## 5. Clone traps (pinned negatives)

- **Farmland row clone**: hardness 0.6 ≠ 0.65, gravel sound ≠
  grass sound, random_tick must be **false** (path never
  hydrates/decays), moisture states do not exist, drop arm must
  be explicit dirt (farmland's arm is `starts_with` — a path key
  must not fall into it; `zc:dirt_path` does not match
  `zc:farmland`, but a future `starts_with("zc:dirt")` arm
  would swallow it — order arms exact-first).
- **Dirt row clone**: full cube ≠ 15/16, map 10 coincidentally
  equal, gravel ≠ grass, spawn_surface true ≠ false, drop self
  ≠ drop dirt, enderman-holdable ≠ not.
- **Grass block clone**: random_tick/spread must not come along;
  no snowy variant; no tint on top tile; drop dirt is the one
  shared trait.
- **Bedrock/BE Silk self-drop**: Java never drops the path
  item. Any loot arm keyed on Silk Touch must still yield dirt.
- **Viewer axe-strip clone**: Survival-only use is a bug, not a
  precedent; flatten/till work in Creative, durability-free.
- **Schedule-queue reversion**: delay-1 cover reversion is
  observable-wrong; do not ship it as an interim.

## 6. Architecture blockers

- **Use-on-block seam** (blocker for identity): no dispatch in
  `zc-sim`; lever toggle and viewer axe-strip are two ad-hoc
  precedents that must migrate into it, not multiply.
- **Immediate neighbour-update seam** (blocker for reversion):
  schedule-only `neighbor_changed`; shared with sponge,
  dispenser/dropper, note block, beds, concrete powder, rails.
- **Conductor derivation** from render layer: schema needs the
  explicit axis before more partial blocks clone farmland.
- **Extents duplication** meshing vs physics: third customer
  (path) makes the shared-constant refactor due.
- **Directional opacity**: light engine cannot express
  filterLight-0 partial blocks; farmland + path both wait.

## 7. Owner questions

- Q1: Land dirt path **with** the use-on-block seam wave
  (recommended — row alone is a creative-only fake), or register
  the inert row now under the 2026-12-26 "registration first,
  systems later" decision and accept it is unmakeable in
  Survival until the seam lands? The seam also unblocks hoe
  tilling (farmland is currently creative-only in Survival),
  which argues for the seam wave sooner rather than later.
- Q2: Village generation deferral acceptable for `--`
  (recommended yes — structures are their own programme), with
  flatten + till + reversion + spawn pins as the `--` gate?
- Q3: Conductor-axis split now (fixing farmland in the same
  commit) or record-and-clone? Recommended now: two rows is the
  cheapest moment to split the axis.

`--` recommended held until flatten + till + same-tick cover
reversion + spawn/conductor pins land; village generation,
directional light, and audio as named deferrals.
