# Block analysis: `polished_diorite` (`minecraft:polished_diorite` → `zc:polished_diorite`)

Status: **studied, awaiting owner approval** (no code changed by this report).
Date: 2026-12-25. Sources, in the program's priority order:

1. Structured dump: `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json`
   (+ `items.json`, `recipes.json`, `materials.json`), PrismarineJS/
   minecraft-data, game 26.1.
2. Minecraft Wiki: "Polished Diorite" <https://minecraft.wiki/w/Polished_Diorite>,
   "Diorite" <https://minecraft.wiki/w/Diorite>, "Polished Diorite Slab",
   "Stonecutter" (map color, sounds, stonecutting table, natural generation).
3. Our code: `crates/zc-registry/src/{lib,builtin}.rs`, `crates/zc-items/src/lib.rs`,
   `crates/zc-meshing/src/{tiles,mesher}.rs`, `crates/zc-render/src/{atlas,resource_pack}.rs`,
   Faithful packs `crates/zc-render/assets/packs/faithful-{32x,64x}/`,
   upstream Faithful clones `~/workspace/faithful-ref/{f32,f64}/`,
   `crates/zc-behavior/src/{tnt,piston,redstone}.rs`, `crates/zc-terrain/src/`,
   `docs/blocks/BLOCK-LIST.md`, `docs/blocks/analysis/stone.md` (format + shared gaps).

Headline: polished diorite is a **stone clone with a different texture, map
color, and drop** — one state, full opaque cube, hardness 1.5, blast 6,
pickaxe-required, drops itself. The cube itself needs **zero new engine
code**: one registry row, one item row, one tile. Everything hard around it
is shared and already known: there is **no crafting/stonecutter engine** (so
no survival way to obtain it), **no diorite** to craft it from, and its
slab/stairs family needs the waterlogging + multi-box-shape decisions.
Uncertainty flags are marked **[verify]** where the dump/Wiki do not pin a
value down.

---

## 1. Minecraft spec

### 1.1 Identity and states

| Property | Value | Source |
|---|---|---|
| Registry name | `minecraft:polished_diorite` | blocks.json `name` |
| Block id (26.1 dump) | 5 | blocks.json `id` |
| Block states | **1** (`minStateId = maxStateId = defaultState = 5`, `states: []`) | blocks.json |
| Item form | `minecraft:polished_diorite` (item id 5), stack size 64 | items.json, blocks.json `stackSize` |
| Bounding/collision shape | full cube `1×1×1` (`boundingBox: "block"`) | blocks.json |
| Support requirement | none (floats, no gravity) | Wiki (ordinary solid) |
| Waterloggable | no (full cube; its slab/stairs are — §1.5) | Wiki (not listed) |
| Random tick | no | — |
| Renewable | yes (craftable from diorite, which is craftable) | Wiki infobox |

### 1.2 Numeric properties

| Property | Value | Source |
|---|---|---|
| Hardness | **1.5** | blocks.json, Wiki |
| Blast resistance | **6.0** (same as stone) | blocks.json `resistance`, Wiki |
| Luminous / emission | no / **0** | blocks.json `emitLight` |
| Transparent | no | blocks.json, Wiki |
| Light filtered (opacity) | **15** (fully opaque) | blocks.json `filterLight` |
| Flammable / catches fire from lava | no / no | Wiki infobox |
| Friction | 0.6 (default; not in dump) | Wiki (general default) **[verify at data-table generation]** |
| Push reaction | normal (pushed/pulled, counts toward the 12-block limit, not sticky) | Wiki (piston mechanics, general) |
| Map color | **14 `QUARTZ`**, base RGB (255, 252, 245) — note: *not* stone's 11 `STONE`; diorite family is quartz-white on maps | Wiki infobox |
| Note-block instrument | bass drum (block below note block) | Wiki infobox |
| Sound group | `stone` sound type: `block.stone.break/place/step/hit/fall`, break/place volume 1.0 pitch 0.8, attenuation 16 | Wiki sounds table |
| Suffocation | yes — full opaque cube (1 HP / 0.5 s head-inside, Java) | Wiki (general rule) |
| Redstone conduction | **solid conductor**, strong/weak powering exactly like stone (see stone.md §1.2) | Wiki (general "solid block" rule) |
| Mob spawn surface | yes (full opaque cube top) | general rule |
| Comparator output | none (no block entity) | — |
| Beacon base / enderman pickup | no / no | Wiki (general lists) |
| Fuel | no (not burnable, `fuel_ticks` 0) | general |

Per-event sound scalars beyond break/place (step/hit/fall volume/pitch)
belong to the audio wave; pin them from the Wiki sound table / `sounds.json`
when `zc-audio` lands rather than copying numbers here **[verify]**.

### 1.3 Mining and drops (exact)

- Tool class: **pickaxe** (`material: "mineable/pickaxe"`). **Any pickaxe,
  wooden or better, is required for a drop**; by hand or with a non-pickaxe
  it breaks eventually and **drops nothing** (Wiki "Breaking"; blocks.json
  `harvestTools` = exactly the seven pickaxes 914/919/924/929/934/939/944:
  wooden/copper/stone/golden/iron/diamond/netherite).
- Drop with a pickaxe: **1× polished diorite itself** (blocks.json
  `drops: [5]`). Unlike stone→cobblestone there is no downgrade step.
- **Silk Touch / Fortune**: no effect (already drops itself, single
  guaranteed item, no count randomisation).
- Explosion drop: itself, under the general Java rule (TNT-destroyed blocks
  always drop loot; other explosions `1/power` probability) — shared
  explosion-loot decision, see stone.md §6.2.
- Breaking times (Java, on ground; `ticks = ceil(hardness × 30 / speed)`
  with correct tool, `hardness × 100 / speed` without; speeds from
  `materials.json` `mineable/pickaxe`). Identical to stone (same hardness):

  | Tool | Speed | Ticks | Seconds |
  |---|---|---|---|
  | Hand / wrong tool | 1 | 150 | 7.50 |
  | Wooden pickaxe | 2 | 23 | 1.15 |
  | Stone pickaxe | 4 | 12 | 0.60 |
  | Copper pickaxe | 5 | 9 | 0.45 |
  | Iron pickaxe | 6 | 8 | 0.40 |
  | Golden pickaxe | 12 | 4 | 0.20 |
  | Diamond pickaxe | 8 | 6 | 0.30 |
  | Netherite pickaxe | 9 | 5 | 0.25 |

### 1.4 Obtaining / production

- **Crafting (the main route)**: **2×2 diorite → 4 polished diorite**
  (recipes.json result id 5: `inShape [[4,4],[4,4]]`, count 4). One-to-one
  material ratio; fits the 2×2 inventory grid. Ingredient `diorite`
  (id 4) itself crafts from 2 cobblestone + 2 nether quartz checkerboard
  → 2 diorite, and generates in underground ore blobs replacing
  stone/andesite/granite/tuff/deepslate (Java) — both are the separate
  `diorite` block report's territory; polished diorite has **no ore-blob
  generation**.
- **Stonecutting**: **1 diorite → 1 polished diorite** (Wiki stonecutter
  table). Same ratio as crafting, no 2×2 batching. The stonecutter also
  skips the polishing step entirely: 1 diorite → 2 polished diorite slabs
  or 1 polished diorite stairs directly (§1.5).
- **Natural generation**: only inside **warm ocean ruins** structures
  (Wiki). Not terrain blobs, not exposed cliff stone.
- **Trading**: journeyman mason villager sells 4× polished diorite for
  1 emerald (Wiki trade table; exact uses/XP/price-multiplier columns
  **[verify]** when villagers/trading land — not needed for the block).
- **Smelting**: none in either direction (not a furnace input or output).
- **Fluid interaction**: none (no stone-generator-style rule; fluids flow
  around it, it is not waterloggable).

### 1.5 Family: slab and stairs (separate BLOCK-LIST entries)

`polished_diorite_slab` (BLOCK-LIST line 833) and
`polished_diorite_stairs` (line 819) are their own blocks with their own
reports; recorded here because polished diorite is their ingredient and the
owner asked for the family picture. **There is no polished diorite wall**
(the wall variant exists only for raw diorite).

| | Slab | Stairs |
|---|---|---|
| Block id / states (26.1) | 814 / **6 states** 16434–16439: `type` top/bottom/double × `waterlogged` bool | 800 / **80 states** 15536–15615: `facing` 4 × `half` 2 × `shape` 5 (straight/inner/outer L/R) × `waterlogged` 2 |
| Hardness / blast | 1.5 / 6.0 | 1.5 / 6.0 |
| Tool / drop | any pickaxe; drops slab item 703 — **double slab drops 2** (general slab loot; dump `drops: [703]` carries no count **[verify against loot table]**) | any pickaxe; drops stairs item 685 ×1 |
| Light | `filterLight` 0 in dump; Java single slab partially blocks light, double slab fully opaque (Wiki) | `filterLight` 0; partial light blocking, shape-dependent |
| Map color / sound | 14 QUARTZ / `stone` | 14 QUARTZ / `stone` **[verify stairs infobox]** |
| Crafting | 3 polished diorite in a row → **6 slabs** (recipes.json `[[5,5,5]]` → 703×6) | 6 polished diorite in stair pattern → **4 stairs** (recipes.json `[[5,·,·],[5,5,·],[5,5,5]]` → 685×4; mirrored pattern also accepted by Java crafting generally — dump lists one orientation **[verify]**) |
| Stonecutting | 1 polished diorite → **2 slabs**; also 1 raw diorite → 2 | 1 polished diorite → **1 stairs**; also 1 raw diorite → 1 |
| Placement | bottom/top from clicked face + hit height; placing a second slab into a single slab merges to `double`; waterloggable | `facing` from player look, `half` from clicked face/hit height, `shape` derived from neighbouring stairs and updated on neighbour change; waterloggable |
| Natural generation | none | none |

Family behaviour notes: bottom slabs are spawn-proof, top/double are not
(same rule already encoded for oak slab); stairs collision/targeting is a
multi-box shape (two boxes straight, three for inner corners), not a single
AABB; neither slab nor stairs is a redstone conductor in the full-cube
sense (transparent-class for powering purposes) **[verify exact conduction
class in their own reports]**.

### 1.6 Interactions summary

| System | Polished diorite behavior |
|---|---|
| Fluids | not waterloggable; no conversion rules; lava/water flow around it |
| Fire/lava | not flammable, does not ignite from adjacent lava |
| Pistons | pushed/pulled normally, counts in the 12 limit, not sticky |
| Explosions | resistance 6: same profile as stone — point-blank TNT destroys it, distance/shielding saves it; not blast-proof |
| Redstone | opaque solid conductor, strong/weak as stone; wire/torch/lever/button/repeater sit on/against it |
| Entities | full collision; suffocates; spawnable top; endermen don't pick it up |
| Light | opacity 15, emission 0 |
| Falling | no gravity |
| Silk Touch / Fortune | no effect (drops itself regardless) |

---

## 2. ZaCraftntion today

### 2.1 The block does not exist

- **No registry row**: `grep -i diorite crates/` returns nothing.
  `crates/zc-registry/src/builtin.rs` has `BUILTIN_COUNT = 125` states
  (0 air … 124 `zc:grass_block_snowy`), `BUILTIN_DEFS` 124 rows, append-only
  ids. There is no `zc:polished_diorite`, no `zc:diorite` either.
- **No item**: `crates/zc-items/src/lib.rs` `ITEMS` (55 entries, append-only)
  has stone/cobblestone/oak_slab block items but nothing diorite.
- **No tile**: `crates/zc-meshing/src/tiles.rs` `BUILTIN_TILE_COUNT = 42`
  (0 missing … 41 snow); `tile_for_face` falls through to `MISSING` for
  unknown states. Neither Faithful pack contains the texture
  (`faithful-{32x,64x}/tiles/` = 41 PNGs, `pack.toml` 41 mappings), but the
  upstream clones already have it ready to copy:
  `~/workspace/faithful-ref/f32/assets/minecraft/textures/block/polished_diorite.png`
  (32×32) and `f64/.../polished_diorite.png` (64×64), single all-faces
  texture, pre-coloured (no tint).
- **No crafting/stonecutter/furnace engine at all**: no recipe type or
  station anywhere in `crates/`; the viewer's survival starter tools exist
  explicitly "until crafting exists" (`viewer.rs:67`). So even with the
  block added, survival players could not obtain it — no diorite, no 2×2
  recipe, no stonecutter, no ocean-ruin structures, no mason trading.
  Creative inventory/give would be the only source.
- **No terrain presence**: `zc-terrain` fills underground with
  `builtin::STONE` and ores replace stone only (`features.rs:341,426`);
  there are no granite/diorite/andesite blobs and no structures
  (ocean ruins) at all.

### 2.2 What already matches by construction (once the row exists)

This is the good news and the reason the cube is cheap: every engine that
touches an opaque cube already reads data, and polished diorite's data is
stone's data with three fields changed.

- **Registry shape**: `opaque_cube(key, hardness, tool)` helper
  (`builtin.rs:335`) already produces opacity 15, emission 0, face
  occlusion ALL, `RenderLayer::Opaque`, `BlockShape::FullCube`, collision,
  hardness, `ToolTag::Pickaxe` — exactly §1.1/§1.2.
- **Phase-0 props defaults** in `apply_minecraft_props` (`builtin.rs:701`):
  `drop = Some(key)` (drops itself — correct here, unlike stone),
  `sound = SoundGroup::Stone` (default), `friction = 0.6` (default),
  `push = PushReaction::Normal` (default), `sight_opaque`/`spawn_surface`
  derived true for opaque full cubes. **But** an explicit arm is still
  mandatory: without it `blast_resistance` stays 0.0, `map_color` stays 0,
  `tool_tier` stays `None` and `requires_correct_tool` stays false — i.e.
  hand-mining would drop the block, which is the one player-visible rule
  this block has. The arm is four lines (blast 6.0, map 14, tier Wood,
  requires tool), mirroring the `zc:cobblestone` arm with map color 14
  instead of 11.
- **Mining/loot**: `zc-items` `break_ticks` implements the exact
  `ceil(hardness × 30|100 / speed)` formula and `can_harvest` the
  tag+tier gate; `resolve_loot` falls through to `props.drop` ×1. With the
  props arm + item row, the whole §1.3 table works with no new code —
  except copper (9 ticks) and netherite (5 ticks) pickaxes, which don't
  exist as items yet (tools are wood/stone/iron/diamond/gold only).
- **Pistons**: classification reads `props.push` (`zc-behavior/src/piston.rs:95`),
  Normal → movable, 12-limit engine-level. Correct as-is.
- **Redstone**: generic opaque-solid strong/weak conduction
  (`zc-behavior/src/redstone.rs:95`). Correct as-is.
- **Blast**: `is_blast_destructible` reads `props.blast_resistance < 100`
  (`zc-behavior/src/tnt.rs:92`) — polished diorite (6) is destructible like
  stone. The flat-radius/no-falloff/no-shielding profile is the shared
  explosion gap from stone.md, not a diorite gap.
- **Slab geometry substrate**: `BlockShape::SlabBottom/SlabTop` exist with
  meshing extents + cropped side UVs (`zc-meshing/src/mesher.rs:25,401,564`)
  and physics/raycast AABBs (`zc-physics/src/shapes.rs:50,103`), proven by
  oak slab. What does not exist: `double` type, waterlogged variants,
  slab-merge placement, and any stairs shape (`BlockShape` is
  Empty/FullCube/SlabBottom/SlabTop/NonFull — no multi-box variant).
- **Atlas headroom**: 42/64 tiles used (`zc-render/src/atlas.rs` 8×8 grid,
  `untinted_tile_mask: u64`). One tile for polished diorite fits easily;
  the whole granite/diorite/andesite raw+polished set is 6 tiles. The
  64-tile cap is a wave-level wall (22 slots left), not this block's.

### 2.3 Missing systems that gate full parity

- Crafting (grid recipes incl. 2×2) and stonecutter (block + UI + cutting
  recipes): **absent** — this is the survival-obtainability blocker.
- `diorite` block+item (previous BLOCK-LIST entry) and its terrain blobs /
  quartz recipe: absent, so the ingredient chain is broken at the root.
- Slab `double` + merge placement + drop-count-2 loot (current
  `resolve_loot` only ever yields count 1 from `props.drop`); stairs
  multi-box shape + neighbour-derived `shape` + placement context
  (clicked face / hit position / player facing threaded through `zc-sim`
  interaction — `try_place` today places the hotbar state as-is).
- Waterlogging convention (state axis vs second fluid layer) — undecided
  program-wide; slab/stairs each double their state count on it.
- Warm ocean ruins (structures), mason trading, suffocation damage,
  maps (map_color field exists, unconsumed), audio (sound field exists,
  no `zc-audio`), note blocks. All shared, none diorite-specific.

---

## 3. Gap table

Severity: **blocker** = parity impossible until fixed · **major** =
player-visible wrong behavior · **minor** = data/feel detail ·
**none** = already at parity (or parity-by-construction once the row lands).

| Property / behavior | Minecraft | Ours today | Severity |
|---|---|---|---|
| Block exists | 1 state, full opaque cube | absent from registry/items/tiles/packs | **blocker** (trivial fix: 3 rows + 1 tile) |
| Hardness / blast / opacity / emission | 1.5 / 6.0 / 15 / 0 | expressible exactly via `opaque_cube` + props arm | none (by construction) |
| Tool requirement + drop | any pickaxe → itself; hand → nothing | `can_harvest`/`resolve_loot` already implement it; needs props arm (tier Wood, requires tool) or hand-mining wrongly drops | none (by construction, arm mandatory) |
| Mining times | 150 hand … 4 gold (table §1.3) | formula exact in `zc-items`; copper/netherite tools missing | minor (shared tool-set gap) |
| Texture | Faithful 32/64 `polished_diorite.png` all faces | upstream PNGs present in faithful-ref, not copied/mapped; would render `missing` | major until tile lands, then none |
| Map color | 14 QUARTZ (255,252,245) | field exists, no maps consume it | minor |
| Sound group | `stone` | field exists (`SoundGroup::Stone` default), no audio engine | minor |
| Note instrument | bass drum | no note block / field | minor |
| Piston / redstone / spawn / sight | normal push, solid conductor, spawnable | generic data-driven paths already correct | none |
| Blast profile | resistance-6 ray falloff + shielding | flat radius, destructible flag only | major (shared explosion gap, = stone) |
| Crafting 2×2 diorite → 4 | yes | no crafting engine, no diorite | **blocker** for survival obtainability |
| Stonecutter 1 diorite → 1 | yes (+ slab/stairs shortcuts) | no stonecutter block/UI/recipes | **blocker** for that route (shared) |
| Warm ocean ruins / mason trade | generates / sold 4-per-emerald | no structures, no trading | minor (deferred systems) |
| Slab family | 6 states, double merges + drops 2, waterlogged | slab shapes exist (oak); no double/merge/waterlog/drop-count | major (family wave, separate entry) |
| Stairs family | 80 states, neighbour shape, multi-box | no stairs shape/placement context at all | major (family wave, separate entry) |
| Suffocation | 1 HP/0.5 s | none | minor (shared) |

---

## 4. Parity plan (dependency order)

State/tile numbers below are **next-free at analysis time** (registry 125
states, tiles 42/64) — parallel wave agents are allocating from the same
ledger, so the implementer must re-check the ledger and append, never
renumber. Append-only ids are forever.

1. **Registry row** — owner `zc-registry` (`builtin.rs`).
   Append `opaque_cube("zc:polished_diorite", 1.5, ToolTag::Pickaxe)` as
   state **125** (next-free), `BUILTIN_COUNT` 125→126, const
   `POLISHED_DIORITE`. Add the `apply_minecraft_props` arm:
   `blast_resistance = 6.0`, `map_color = 14`, `tool_tier = Wood`,
   `requires_correct_tool = true` (drop/sound/friction/push/spawn/sight
   already correct by default — assert them in tests so a future default
   change can't silently break this block). Update count-sensitive tests:
   registry `contains_id(125)` negative test inverts, `checks.len() + 36`,
   `zc-ui` inventory 125→126 states / 124→125 entries.
2. **Item row** — owner `zc-items`. Append
   `block_item("zc:polished_diorite", builtin::POLISHED_DIORITE)` to
   `ITEMS` (append-only; stack 64, fuel 0). No loot/mining code: generic
   paths already produce §1.3. (Copper/netherite pickaxes are a separate
   tool-set addition; when they land, ticks 9/5 come free from the formula.)
3. **Tile + Faithful packs** — owners `zc-meshing` (tile id),
   `zc-render` (pack manifest names). Append tile **42**
   `POLISHED_DIORITE` in `tiles.rs`, `BUILTIN_TILE_COUNT` 42→43,
   `tile_for_face` arm (all faces, tint None). Append `"polished_diorite"`
   to `TILE_NAMES` in `resource_pack.rs` and bump its drift-guard assert
   42→43. Copy upstream `polished_diorite.png` into both
   `faithful-32x/tiles/` and `faithful-64x/tiles/`, add
   `polished_diorite = "tiles/polished_diorite.png"` to both `pack.toml`
   `[tiles]`, update pack header counts (41→42 of 43; `missing` stays the
   only procedural fallback) and the render test asserting
   `replaced_count == 41` → 42. Faithful License v4 hygiene: only the
   needed tile, existing CREDITS/LICENSE already in each pack, no tint
   entry (pre-coloured), no composite to document.
4. **Crafting engine + recipes** — owner: new `zc-crafting` crate
   (deps: registry+items only) or a recipes module inside `zc-items`;
   owner decision (§6). Data needed for this block: shaped 2×2
   diorite→4 polished diorite; slab row 3→6; stairs pattern 6→4
   (+mirror). Depends on `diorite` block+item landing (previous entry)
   and a crafting UI/grid in the viewer composition root. Recipe
   representation should be data (pattern + result + count), shaped and
   shapeless, so the stonecutter table can share the result/count shape.
5. **Stonecutter** — owners: block row `zc-registry`, cutting recipes in
   the crafting owner, UI in viewer/`zc-ui`. Recipes for this family:
   diorite→polished diorite ×1, diorite→polished slab ×2,
   diorite→polished stairs ×1, polished diorite→slab ×2,
   polished diorite→stairs ×1. The stonecutter block itself is its own
   BLOCK-LIST entry/report; this plan only reserves the recipe rows.
6. **Slab family** (own report, dependency sketch): 6 states
   (bottom/top/double × waterlogged) appended as one ledger block, keys
   encoding properties (`zc:polished_diorite_slab/bottom.w0` style) until
   save v2; reuse `SlabBottom/SlabTop` shapes, `double` = FullCube shape;
   placement merge + clicked-face/hit-height context in `zc-sim`;
   drop count 2 for double needs loot-count support in `zc-items`
   (`props.drop` is key-only, `resolve_loot` yields ×1 — add a count or a
   per-state loot override, shared by every double slab); bottom
   spawn-proof / top+double spawnable via props; same tile 42 all faces
   (Minecraft slab uses the polished texture on every face).
7. **Stairs family** (own report, dependency sketch): 80 states; needs the
   shared connection-shape engine — multi-box collision/targeting in
   `zc-physics`, multi-box meshing + per-box UVs in `zc-meshing`,
   neighbour-derived `shape` recomputation in `zc-behavior`/`zc-sim`,
   placement facing/half from look + hit context. Same tile 42. This is
   the expensive family step and should be built once for all stairs,
   not per material.
8. **Deferred consumers**: warm-ocean-ruin structure generation
   (`zc-terrain` structures), mason trading (`zc-entities`/villager),
   suffocation (`zc-entities`/`zc-sim`), maps (`map_color` 14), audio
   (`SoundGroup::Stone`), note block (bass drum — needs an instrument
   field or a material-class derivation when note blocks land), explosion
   ray falloff (`zc-behavior`, shared with stone).

### Tests to add (exact assertions)

- Registry: `zc:polished_diorite` def == §1.2 row (hardness 1.5, blast 6.0,
  opacity 15, emission 0, FullCube, collision, Pickaxe, tier Wood,
  requires tool, drop `zc:polished_diorite`, map 14, sound Stone,
  friction 0.6, push Normal, spawn/sight true, gravity/random/replaceable
  false); exactly 1 state; id == appended ledger value (append-only guard).
- Items/mining: `break_ticks` == {hand 150, wood 23, stone 12, iron 8,
  gold 4, diamond 6} (+copper 9 / netherite 5 when those tools exist);
  `resolve_loot` hand/wrong-tool → empty, wooden pickaxe → exactly
  `[(polished_diorite, 1)]`; item stack 64, places the registry state.
- Meshing/render: `tile_for_face` == 42 on all six directions, tint None;
  both Faithful packs report replaced 42 / fallback 1 (`missing` only);
  `TILE_NAMES[42] == "polished_diorite"`.
- Behavior regressions (generic paths, cheap to pin): piston pushes/pulls
  it and it counts toward 12; lever on it strongly powers, adjacent wire
  reads 15; TNT adjacent destroys it, obsidian-shielded copy survives
  (once falloff lands — until then assert destructible-class only).
- Crafting (when engine lands): 2×2 diorite → 4 polished diorite in any
  grid offset; 3-in-row → 6 slabs; stair pattern + mirror → 4 stairs;
  stonecutter rows of §4.5 exact counts; insufficient/wrong ingredients
  → no output, no consumption.

---

## 5. Architecture blockers and redesign proposal

**The cube has no blockers.** It is the stone path with three data fields
changed; Phase-0 schema, `zc-items` mining/loot, piston/redstone/blast
classification, meshing, and the Faithful pack pipeline all already do the
right thing. No redesign, no new state-prop machinery, no meshing change
beyond one tile arm.

The blockers are all around it, in dependency order:

1. **No crafting/stonecutter engine (survival-obtainability blocker).**
   Without it (and without `diorite`), polished diorite is creative-only.
   This is now the gating system for a whole class of blocks
   (polished variants, bricks, cut blocks) whose *only* survival source
   is a recipe. Recommendation: one recipe-data owner (new `zc-crafting`
   or inside `zc-items` — §6) covering shaped/shapeless grid recipes and
   stonecutter single-ingredient recipes as two recipe kinds over one
   result/count representation; station blocks (crafting table,
   stonecutter) stay ordinary registry blocks whose UI lives in the
   composition root. Do not bolt recipes into the viewer.
2. **Waterlogging + connection-shape + multi-box geometry (family
   blocker).** Slab needs double/merge/drop-count; stairs need 80 states,
   neighbour-derived shape, multi-box collision/meshing, and placement
   context (clicked face, hit position, player facing) that `zc-sim`
   interaction does not currently thread. These are the same shared
   decisions flagged by the oak_planks/glass reports; polished diorite
   adds nothing new except another material waiting on them. Decide the
   waterlogging convention **before** allocating slab/stairs state blocks,
   because append-only ids make a wrong first allocation permanent
   (mitigated only by key-encoded properties + save-v2 key+props).
3. **Atlas capacity (wave blocker, not this block).** 42/64 tiles, u64
   tint mask. This block takes tile 42; the six granite/diorite/andesite
   raw+polished tiles fit, but stained glass/panes/wood species will not.
   Widening (256-tile atlas + mask beyond u64) should be scheduled as its
   own render change before the tile ledger hits 64, not discovered
   mid-wave.
4. **Loot count representation (small, family).** `props.drop` is a single
   key and `resolve_loot` yields ×1; double-slab ×2 (and later glowstone
   dust ranges, etc.) need count/range in the loot layer. Cheapest correct
   shape: per-state loot override table in `zc-items` keyed by block key,
   like the existing gravel/leaves special cases, generalised.

No other redesign is needed. In particular: no terrain change for the cube
(ocean ruins are structures, deferred), no fluid/redstone/piston change,
no save-format change (palette stores the key; one state, one key).

---

## 6. Open questions for the owner

1. **Scope of `--` for this entry**: cube only (registry+item+tile+tests,
   creative-obtainable), or does done require survival obtainability
   (crafting engine + diorite chain)? Slab/stairs are separate BLOCK-LIST
   entries, so recommendation: cube `--` on the three rows + tile, with
   crafting/stonecutter tracked as the shared blocker they are — same
   convention as stone's family. Owner call.
2. **Crafting ownership**: new `zc-crafting` crate vs recipes inside
   `zc-items`? Recommendation: `zc-items` owns recipe *data* only if the
   grid/station logic stays in the composition root; a separate crate if
   recipe matching/validation logic grows (tags, shapeless, stonecutter
   kinds). Either way, not the viewer.
3. **Stonecutter priority**: it is the cheaper route for this whole family
   (and skips polishing for slab/stairs). Build it with the first crafting
   wave, or grid-crafting first and stonecutter later?
4. **Waterlogging convention** (state axis vs fluid layer) — needed before
   slab/stairs state allocation for *every* material, this one included.
5. **Deferred sources**: warm ocean ruins + mason trading — accept as
   deferred-system gaps (block still `--`-able), or hold the mark until
   structures/trading exist?
6. **Copper/netherite tools**: add to `zc-items` now so mining tables are
   complete (copper 9 / netherite 5 ticks here), or wait for the items
   wave? Data-only addition either way.

---

## Estimate

- Cube itself: **one registry row + one props arm + one item row + one
  tile + two PNG copies + count-test updates**. Smallest possible block
  implementation; every engine already does the right thing.
- Survival obtainability: gated on `diorite` (previous entry, same cube
  shape) + the crafting/stonecutter milestone — the real cost, shared by
  all polished/cut/brick families.
- Family: slab is medium (double/merge/drop-count/waterlog decision),
  stairs is large but shared (connection-shape engine built once).
