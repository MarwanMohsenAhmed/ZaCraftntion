# Block analysis: `diorite` (`minecraft:diorite` → `zc:diorite`)

Status: **studied, awaiting owner approval** (no code changed by this report).
Date: 2026-12-25. Sources, in the program's priority order:

1. Structured dump: `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json`
   (+ `items.json`, `recipes.json`, `materials.json`),
   PrismarineJS/minecraft-data, game 26.1.
2. Minecraft Wiki, "Diorite" — <https://minecraft.wiki/w/Diorite> and
   "Ore (feature)" — <https://minecraft.wiki/w/Ore_(feature)>
   (generation parameters, map color, sounds, stonecutting).
3. Our code: `crates/zc-registry/src/builtin.rs` + `lib.rs` (`BlockProps`),
   `crates/zc-items/src/lib.rs`, `crates/zc-meshing/src/tiles.rs`,
   `crates/zc-terrain/src/{lib,features}.rs`, Faithful packs under
   `crates/zc-render/assets/packs/faithful-{32x,64x}/`, upstream Faithful
   checkouts `~/workspace/faithful-ref/f{32,64}`, and
   `docs/blocks/analysis/stone.md` (format + shared-system findings;
   note stone.md predates the items/survival landing, so its
   "no mining/drops" gaps are closed — see §2.1).

Headline: diorite is stone's sibling — one state, full opaque cube,
identical hardness/blast/tool numbers, drops **itself** (unlike stone →
cobblestone). It does not exist in ZaCraftntion at all yet (zero hits for
`diorite`/`granite`/`andesite`/`quartz` in `crates/`), but every system it
needs already landed with waves 1–2: Phase-0 `BlockProps`, `zc-items`
mining/loot, item-drop entities, tile atlas + Faithful packs. The block
itself is one registry row + one item row + one tile. The real work is
around it: **terrain pockets** (its only natural source), the
**polished/slab/stairs/wall family**, and **crafting** (no recipe engine
exists, and its recipe needs nether quartz, which also does not exist).

---

## 1. Minecraft spec

### 1.1 Identity and states

| Property | Value | Source |
|---|---|---|
| Registry name | `minecraft:diorite` | blocks.json `name` |
| Block id (26.1 dump) | 4 | blocks.json `id` |
| Block states | **1** (`minStateId = maxStateId = defaultState = 4`, `states: []`) | blocks.json |
| Item form | `minecraft:diorite`, stack size 64 | blocks.json `stackSize`, items.json id 4 |
| Bounding/collision shape | full cube `1×1×1` (`boundingBox: "block"`) | blocks.json |
| Support requirement | none (floats, no gravity) | Wiki (ordinary solid) |
| Waterloggable | no | Wiki (full cube, not listed) |
| Random tick | no | — |
| Renewable | yes (craftable, §1.4) | Wiki infobox |

### 1.2 Numeric properties

Identical to stone except map color:

| Property | Value | Source |
|---|---|---|
| Hardness | **1.5** | blocks.json, Wiki |
| Blast resistance | **6.0** (same as stone; Wiki explicitly notes it substitutes for stone in blast terms) | blocks.json `resistance`, Wiki |
| Luminous / emission | no / **0** | blocks.json `emitLight` |
| Transparent | no | blocks.json, Wiki |
| Light filtered (opacity) | **15** (fully opaque) | blocks.json `filterLight` |
| Flammable | no; does not catch fire from lava | Wiki infobox |
| Friction | 0.6 (default; not in dump) | Wiki (general) |
| Push reaction | normal (piston pushes/pulls, counts toward 12 limit, not sticky) | Wiki (piston mechanics) |
| Map color | **14 `QUARTZ`**, base RGB (255, 252, 245) — *not* stone's 11 `STONE` | Wiki infobox |
| Note-block instrument | bass drum | Wiki infobox |
| Sound group | `stone` sound type (`block.stone.break/place/step/hit/fall`, volume 1.0, pitch 0.8, attenuation 16) | Wiki sounds table |
| Suffocation | yes — full opaque cube (1 HP / 0.5 s head-inside, Java) | Wiki (general rule) |
| Redstone conduction | **solid conductor**, strong/weak powering exactly like stone (see stone.md §1.2) | Wiki (redstone mechanics) |
| Comparator output | none (no block entity) | — |
| Beacon base | no | Wiki |
| Enderman pickup | no | Wiki (general) |
| Mob spawn surface | yes (ordinary opaque full cube) | Wiki (general) |

### 1.3 Mining and drops (exact)

- Tool class: **pickaxe** (`material: "mineable/pickaxe"`). Any pickaxe
  tier, wooden or better, is required for a drop; hand or non-pickaxe
  breaks it eventually and **drops nothing** (Wiki "Breaking";
  blocks.json `harvestTools` = the seven pickaxes 914/919/924/929/934/
  939/944).
- Drop with a pickaxe: **1× diorite itself** (blocks.json `drops: [4]`).
  This is the one behavioral difference from stone (→ cobblestone) and
  cobblestone (→ itself at hardness 2.0): diorite is self-dropping at
  hardness 1.5, so Silk Touch changes nothing and Fortune does nothing
  (single guaranteed drop, no count randomisation).
- Explosion drop: loot (= itself) under the modern Java rule (TNT-destroyed
  blocks always drop; other explosions `1 / power` probability) — same
  open owner decision as stone.md §6.2.
- Breaking times: hardness 1.5 ⇒ **identical table to stone**
  (`ticks = ceil(1.5 × 30 / speed)` correct tool, `× 100` without;
  speeds from `materials.json` `mineable/pickaxe`):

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

  Wiki publishes the same seconds (7.5 / 1.15 / 0.6 / 0.45 / 0.4 / 0.3 /
  0.25 / 0.2). Efficiency/Haste scale speed; creative breaks instantly.

### 1.4 Obtaining / production

- **Natural generation (primary source)**: Overworld ore-blob feature
  `ore_diorite`, all biomes, ellipsoidal blobs like granite/andesite:
  - spawn size **64** (max ≈864 blocks per blob, Wiki blob table),
  - **2 tries per chunk**, uniform height **y 0..60**,
  - plus **1⁄6 chance** per chunk of a blob at uniform **y 64..128**
    (the "upper" batch that surfaces in mountains),
  - Java replace set: **stone, andesite, granite, tuff** in the upper
    stone layer; **deepslate, tuff** in the deep layer (Wiki ore-feature
    replace table; diorite page: "can replace stone, andesite, granite,
    tuff, and deepslate"). Air-exposure skip = 0 (blobs can be exposed
    in caves/cliffs).
  - Reciprocally, ordinary ore blobs (coal/iron/…) **can replace
    diorite** (it is in their replace set alongside stone/andesite/
    granite/tuff), so veins cut through diorite pockets.
  - Structures: generates in weaponsmith, tannery, and mason houses in
    **snowy villages** (Wiki). No structure system exists here yet.
  - *Uncertainty flag:* the 2 + 1⁄6 tries and y-ranges are the Wiki's
    current ore-feature table (post-1.18 worldgen); minecraft-data 26.1
    carries no worldgen feature data to cross-check against, and exact
    blob ellipsoid shaping (two-sphere interpolation in vanilla) is not
    reproduced by our terrain's ore-vein lattice — see §5.
- **Crafting diorite** (shaped, checkerboard): 2× cobblestone + 2×
  nether quartz → **2× diorite** (`recipes.json`: `inShape
  [[cobblestone, quartz],[quartz, cobblestone]]`, result count 2;
  quartz = items.json id 902). This makes diorite renewable but gated
  on the Nether (quartz ore) in vanilla progression.
- **Diorite as ingredient** (each product is its own block; family note):
  - **Polished diorite**: 4× diorite (2×2) → 4× polished diorite
    (shaped; `recipes.json` result id 5 count 4). Polished diorite is a
    separate 1-state block, hardness 1.5 / blast 6, drops itself,
    map color also 14 QUARTZ (Wiki; not in dump — flag: verify when its
    own report lands).
  - **Granite**: diorite + nether quartz (shapeless) → 1× granite
    (`recipes.json` granite `ingredients [4, 902]`). Diorite is the
    *only* crafting route to granite.
  - **Andesite**: diorite + cobblestone (shapeless) → **2× andesite**
    (`recipes.json` andesite `ingredients [4, 35]`, count 2).
  - **Diorite slab**: 3× diorite in a row → 6× slab. **Diorite stairs**:
    6× diorite stair pattern → 4× stairs. **Diorite wall**: 6× diorite
    (2 rows of 3) → 6× wall. Polished variants likewise from polished
    diorite (slab 3→6, stairs 6→4; **no polished wall** exists).
  - **Stonecutting** (Wiki cutting table; not in `recipes.json`, which
    is crafting-only): 1× diorite → 2× diorite slab, 1× diorite stairs,
    1× diorite wall, 1× polished diorite, 2× polished diorite slab,
    1× polished diorite stairs.
- **Family state counts** (blocks.json, for allocation planning):
  polished diorite 1 state; diorite/polished slabs 6 each
  (`type` top/bottom/double × `waterlogged`); diorite/polished stairs
  80 each (`facing` 4 × `half` 2 × `shape` 5 × `waterlogged` 2);
  diorite wall **324** (`east/north/south/west` none/low/tall × `up` ×
  `waterlogged`). All family members hardness 1.5 / blast 6 / pickaxe /
  drop themselves (slab double drops 2 — loot-table detail, dump only
  lists the item id; flag for slab report). Slab/stairs/wall
  `filterLight: 0`, `transparent: false` in the dump (non-full shapes
  don't block light like a cube; exact per-shape opacity is a
  connection-geometry-wave question).
- **Trading**: journeyman mason buys 16× diorite for 1 emerald
  (29% JE; Wiki). No villager trading system here yet.
- No smelting recipe in or out. No infested variant (silverfish hide
  only in stone/deepslate variants).

### 1.5 Interactions summary

| System | Diorite behavior |
|---|---|
| Fluids | not waterloggable; fluids flow around/over; no fluid creates or destroys it (contrast stone/cobble/obsidian generators) |
| Fire/lava | not flammable, does not ignite from adjacent lava |
| Pistons | pushed/pulled normally, counts in the 12 limit, not sticky, does not break |
| Explosions | resistance 6, identical profile to stone |
| Redstone | opaque solid conductor, strong/weak as stone; components sit on/against it |
| Entities | full collision; suffocates; mobs spawn/path over it; endermen don't pick it up |
| Light | opacity 15, emits 0 |
| Falling | no gravity |
| Silk Touch / Fortune | no effect (already drops itself, count fixed) |

---

## 2. ZaCraftntion today

### 2.1 What already exists and is reusable as-is

Diorite needs **no new engine and no diorite-specific code**. Everything
below landed in waves 1–2 and treats a new opaque cube generically:

- **Registry schema**: `BlockProps` (`crates/zc-registry/src/lib.rs:225`)
  already carries `blast_resistance`, `friction`, `push`, ignite/burn
  odds, `random_tick`, `gravity`, `replaceable`, `map_color`, `sound`
  (`SoundGroup::Stone` exists), `tool_tier`, `requires_correct_tool`,
  `drop`, `spawn_surface`, `sight_opaque`. `apply_minecraft_props`
  (`builtin.rs:701`) defaults `drop = Some(key)`, `sight_opaque` from
  opacity 15, `spawn_surface` for full cubes — so diorite's row is the
  stone arm (`builtin.rs:714`) minus the cobblestone drop override, with
  `map_color = 14` instead of 11: blast 6.0, tier Wood,
  `requires_correct_tool = true`, drop itself by default.
  `opaque_cube("zc:diorite", 1.5, ToolTag::Pickaxe)` (`builtin.rs:335`,
  cf. stone at :368) gives opacity 15, emission 0, full occlusion,
  `RenderLayer::Opaque`, `BlockShape::FullCube`, collision.
- **Mining/loot**: `zc-items` resolves break ticks and loot from the
  registry row generically (`break_ticks`/`resolve_loot` in
  `crates/zc-items/src/lib.rs`; loot special-cases only gravel/leaves).
  With the row above, survival mining yields exactly the §1.3 table and
  1× diorite item with any pickaxe, nothing by hand — **zero items code**
  beyond appending one `block_item("zc:diorite", …)` row to `ITEMS`
  (`lib.rs:101`, cf. stone :102). Item-drop entities, pickup, inventory,
  and viewer Survival (F4) already work for any drop key.
- **Meshing/render**: full-cube path; only a `tile_for_face` arm
  (`crates/zc-meshing/src/tiles.rs`) mapping the new state to a new tile
  on all six faces. Atlas is at 42/64 tiles (`BUILTIN_TILE_COUNT = 42`,
  tiles 0..41), so capacity exists today (growth past 64 remains a
  known future blocker, WAVE1-2-REPORT §7).
- **Textures**: upstream Faithful has `diorite.png` and
  `polished_diorite.png` in both checkouts
  (`~/workspace/faithful-ref/f32|f64/assets/minecraft/textures/block/`),
  pre-coloured, no tint, no compositing. Bundling follows the established
  license hygiene: copy only the needed tile into each pack's `tiles/`,
  add the `pack.toml` line, credit already present. (Not yet copied —
  packs currently hold 41 tiles, no diorite.)
- **Generic systems**: redstone opaque conduction, piston push
  (reads `push` reaction since `977b1dc`), TNT blast (reads
  `blast_resistance`), natural spawn surface, physics collision,
  lighting opacity — all consume the row, none special-case stone, so
  diorite inherits stone's verified behavior.
- **Terrain patterns to copy**: underground gravel pockets
  (`SALT_UG_GRAVEL`, `crates/zc-terrain/src/lib.rs:63,373`) and the ore
  vein lattice (`features.rs:339+`, pure world-space, chunk-border-safe)
  are the existing blob mechanisms; diorite pockets are a parameter
  change (bigger, rarer, y-banded), not a new subsystem.

### 2.2 What is missing

- **The block itself**: no `zc:diorite` state, no item, no tile, no pack
  entries. `BUILTIN_COUNT = 125` (states 0..124, last allocated
  `GRASS_BLOCK_SNOWY = 124`); diorite needs **1 appended state id** from
  the shared allocation ledger (next free is 125, but granite /
  polished_granite / polished_diorite / andesite analyses are running in
  parallel — the ledger, not this report, assigns the number; ids are
  append-only and never renumbered).
- **Terrain generation**: no diorite (or granite/andesite/tuff/deepslate)
  pockets; underground is stone-to-bedrock with gravel pockets and ore
  veins that replace **only `builtin::STONE`** (`features.rs:426`). Two
  consequences: (a) no natural diorite source exists until pockets land;
  (b) once pockets land, ore veins must be allowed to replace diorite
  (and siblings) or veins will visibly stop at pocket boundaries,
  contrary to Minecraft. Also our column has no deepslate transition,
  so the deep replace set (deepslate/tuff) and the y 0..60 / 64..128
  bands map onto a stone column whose surface sits near y≈64–68 —
  band semantics need an explicit decision (§5, §6).
- **Family blocks**: polished diorite (1 state, +1 tile), slabs (6+6
  states), stairs (80+80), wall (324) — none exist; slab/stairs/wall
  additionally wait on the connection-shape geometry engine
  (multi-box collision, neighbour-derived states, waterlogging
  convention) already flagged as a shared blocker. Tiles: slab/stairs/
  wall reuse the diorite/polished tiles, so family tile cost is
  **2 tiles total** (diorite + polished_diorite).
- **Crafting**: there is **no recipe engine at all** (no crafting/
  stonecutter code in any crate), no `zc:quartz` item, no nether quartz
  ore, no Nether. So diorite's crafting recipe (cobble+quartz→2), its
  use as granite/andesite ingredient, polished/slab/stairs/wall recipes,
  and all stonecutting are blocked on the crafting milestone + a quartz
  source, not on diorite. Until then diorite is obtainable only from
  terrain pockets (and creative inventory once registered).
- **Minor/absent consumers**: map color 14 is storable today but no maps
  exist; `SoundGroup::Stone` is storable but no audio engine consumes
  it; note-block instrument has no field/system; suffocation damage
  does not exist; mason trading and snowy-village structures do not
  exist. All shared, none diorite-specific.

---

## 3. Gap table

Severity: **blocker** = parity impossible until fixed · **major** =
player-visible wrong behavior · **minor** = data/feel detail ·
**none** = already at parity (or inherited generic behavior).

| Property / behavior | Minecraft | Ours today | Severity |
|---|---|---|---|
| Block existence | `minecraft:diorite`, 1 state | absent entirely | **blocker** (one row + item + tile) |
| Hardness / blast / opacity / emission | 1.5 / 6.0 / 15 / 0 | schema ready, values known | none once row lands |
| Shape / collision / spawn / sight | full opaque cube | `opaque_cube` + props defaults | none once row lands |
| Mining times | §1.3 table (150 hand … 4 gold) | `zc-items` generic formula, exact for 1.5 | none once row lands |
| Drop | itself with any pickaxe, nothing by hand; silk/fortune no-op | generic loot from `drop` key + tier gate | none once row lands |
| Texture | Faithful `diorite.png` all faces, 32/64 | upstream tile exists, not bundled; atlas 42/64 | minor (copy + pack.toml + tile arm) |
| Map color | 14 QUARTZ (255,252,245) | field exists, no map consumer | minor |
| Sound group / instrument | stone / bass drum | `SoundGroup::Stone` exists, no audio; no instrument field | minor |
| Redstone / piston / TNT / light | as stone | generic, verified via stone | none |
| Natural generation | size-64 blobs, 2/chunk y0–60 + 1⁄6 y64–128, replaces stone/andesite/granite/tuff/deepslate | no pockets; stone column to bedrock | **major** (only survival source) |
| Ores replace diorite | yes | veins replace STONE only (`features.rs:426`) | major once pockets land |
| Crafting diorite | 2 cobble + 2 quartz → 2 | no recipe engine, no quartz item/Nether | **blocker** (shared milestone) |
| Ingredient: granite / andesite | +quartz → 1 granite; +cobble → 2 andesite | no recipe engine; granite/andesite absent | blocker (shared + sibling blocks) |
| Polished diorite | 1 state, 4→4 craft, stonecut 1→1 | absent | major (family wave; trivial row+tile) |
| Slab / stairs / wall | 6 / 80+80 / 324 states, waterloggable, connection shapes | absent; no connection-geometry engine | major (shared engine) |
| Stonecutting | 6 outputs (§1.4) | no stonecutter/recipes | major (shared milestone) |
| Structures / trading | snowy-village houses; mason 16→emerald | no structures/trading | minor (deferred systems) |
| Suffocation | 1 HP/0.5 s | none | minor (shared) |

---

## 4. Parity plan (dependency order)

1. **Registry row** — owner `zc-registry`. Append 1 state via the shared
   ledger (do not hard-assign 125 in code review; parallel granite/
   andesite/polished work draws from the same ledger), constant
   `builtin::DIORITE`, row `opaque_cube("zc:diorite", 1.5,
   ToolTag::Pickaxe)`, props arm in `apply_minecraft_props`:
   `blast_resistance 6.0`, `map_color 14`, `tool_tier Wood`,
   `requires_correct_tool true`, drop defaults to `zc:diorite`.
   Bump `BUILTIN_COUNT`, update count-sensitive tests (UI inventory
   count broke exactly this way at 124→125 states, `0754fa4`).
2. **Item row** — owner `zc-items`. Append
   `block_item("zc:diorite", builtin::DIORITE)` to `ITEMS`
   (append-only item ids). No loot/mining code: generic path already
   yields §1.3. Creative inventory picks it up from the registry.
3. **Tile + packs** — owners `zc-meshing` (tile id + `tile_for_face` arm,
   all faces, no tint) and `zc-render` assets (copy Faithful
   `diorite.png` into `faithful-32x/tiles/` and `faithful-64x/tiles/`,
   one `pack.toml` line each, keep license/credit hygiene, only-needed
   tile). Tile id also from the ledger (next free 42; polished will
   want 43 — allocate the pair together if the family wave is approved
   as one batch). Atlas 42→43/64, no growth work needed yet.
4. **Terrain pockets** — owner `zc-terrain`. Add diorite blob feature on
   the existing pure world-space lattice (`features.rs`), parameters
   from §1.4 adapted to our column (decision §6.1): size-64-class blobs
   (much larger than ore veins — check lattice cell size at
   `features.rs:33` supports border-crossing blobs of radius ~6 without
   seams; gravel pockets are the closer precedent), 2 tries/chunk in
   the main band + 1⁄6 upper band, replace set initially {stone} plus
   granite/andesite/tuff/deepslate as those blocks land. In the same
   pass, extend ore-vein replace set from {STONE} to
   {stone, diorite, granite, andesite, tuff} so veins cut pockets.
   Determinism: seeded per-feature salt like `SALT_UG_GRAVEL`; same seed
   ⇒ same pockets regardless of chunk load order (existing invariant).
   Note: adding pockets changes generated worlds for existing seeds
   (underground only; surface/spawn unchanged) — owner decision §6.2.
5. **Family wave** (separate reports for polished_diorite; slab/stairs/
   wall ride the connection-geometry engine): polished = same recipe as
   steps 1–3 (1 state, 1 tile, map 14, drop itself). Slab/stairs/wall
   state allocations 6/80/324 (+6/80 polished) reserved in the ledger
   now so later waves don't fragment; geometry/waterlogging/culling
   belong to that shared engine, tiles reused.
6. **Crafting milestone** (shared, not diorite-owned): recipe engine
   (shaped + shapeless + stonecutting) in its own crate per scope law,
   `zc:quartz` material item, and a quartz source decision (nether
   quartz ore + Nether dimension vs interim source). Then register:
   diorite 2-cobble+2-quartz→2, granite diorite+quartz→1, andesite
   diorite+cobble→2, polished 4→4, slab/stairs/wall recipes, and the
   six stonecutting outputs. Until this lands, diorite parity is
   "minable/placeable/generating, not craftable" — same status class
   as every recipe-gated block.
7. **Deferred consumers**: maps (color 14), audio (`SoundGroup::Stone`),
   note block (bass drum), suffocation, mason trades, snowy-village
   structures. Data row already carries what's storable.

### Tests to add (exact assertions)

- Registry: `zc:diorite` def == hardness 1.5, blast 6.0, opacity 15,
  emission 0, map_color 14, tier Wood, `requires_correct_tool`, drop
  `Some("zc:diorite")`, 1 state; append-only guard on its allocated id.
- Items: `break_ticks` table == {hand 150, wood 23, stone 12, iron 8,
  gold 4, diamond 6} (copper/netherite rows when those tools exist);
  loot with wooden pickaxe == [(diorite, 1)], by hand == [], with axe
  == [].
- Meshing/packs: `tile_for_face(DIORITE, dir)` == diorite tile for all
  6 dirs; both packs resolve the tile (pack loader test), no tint flag.
- Terrain: fixed-seed chunk contains diorite only below surface, only
  replacing stone (later: sibling set), blob count/size within
  statistical bounds over N chunks (e.g. mean blocks/chunk in main band
  within ±20% of the §1.4 expectation), identical output generated
  chunk-by-chunk vs whole-region (border-seam guard), ore vein
  intersecting a pocket replaces diorite cells.
- Regression: redstone lever on diorite strongly powers it; piston
  pushes/pulls it; TNT at distance 1 destroys it, shielded diorite
  survives (same assertions as stone, proving generic inheritance).

---

## 5. Architecture blockers and redesign proposal

Diorite itself fits the current architecture with zero redesign — it is
the cheapest possible block (one state, opaque cube, self-drop, generic
everything). The blockers are all shared and already known:

1. **No crafting/recipe engine (blocker for §1.4 recipes).** Nothing in
   any crate models shaped/shapeless/stonecutting recipes, and diorite
   is unusually recipe-central: it is crafted from quartz, and is the
   sole route to granite and half the route to andesite. *Proposal*
   (unchanged from oak_planks analysis): one `zc-crafting` engine
   (deps: registry + items), recipe data table with source/version
   header generated from `recipes.json` + Wiki stonecutting, tag
   ingredients from the start. Diorite adds 3 shaped/shapeless rows +
   6 stonecutting rows to that table; no diorite code. *Cost:* the
   crafting milestone itself; diorite's marginal cost ≈ 0.
2. **No quartz source (blocker for renewability).** Quartz is a Nether
   material; we have no Nether, no nether quartz ore, no `zc:quartz`
   item. Options: (a) wait for Nether dimension work — diorite stays
   terrain-only, granite uncraftable, progression differs from vanilla
   but honestly; (b) interim quartz source (e.g. rare overworld drop)
   — deviates from Minecraft, needs owner approval as a documented
   deviation like survival starter tools. Recommendation: (a), revisit
   when dimension work is scheduled; terrain pockets make diorite
   plentiful without crafting.
3. **Terrain band semantics (major, decision not code).** Minecraft's
   y 0..60 + 64..128 bands assume surface ≈63 and deepslate below 0.
   Our column: surface ≈64–68 at spawn, stone to bedrock at −64, no
   deepslate/tuff. Copying bands literally puts the "upper" 1⁄6 batch
   at/above our surface in hills (exposed diorite cliffs — actually
   Minecraft-like) and leaves y −64..0 pocket-free (unlike Minecraft,
   where deep blobs replace deepslate). The blob mechanism also differs:
   vanilla ellipsoids vs our lattice veins — exact blob *shape* parity
   is not achievable without reimplementing vanilla's feature RNG,
   which seed-parity deferral («لسه بعدين») already excludes. Target:
   statistical parity (size/count/bands/replace set), not shape parity.
4. **Connection-shape geometry (major, family only).** Wall 324 states
   and stairs 80 are the largest state families so far; they must not
   be hand-rowed. They wait on the shared state-props/connection engine
   (generated state tables, neighbour-derived shape, multi-box
   collision, waterlogging axis, family-keyed culling) flagged in
   WAVE1-2-REPORT. Diorite cube must not be held hostage to it: land
   cube + polished first, family shapes when the engine lands.
5. **Allocation contention (process).** Five analyses run in parallel
   (air/granite/polished_granite/diorite/polished_diorite class wave);
   state ids (next 125), tile ids (next 42), and item ids are
   append-only ledgers. This report requests **1 state / 1 tile /
   1 item** for diorite (+1/+1/+1 polished) and deliberately does not
   claim numbers.

No other redesign: no meshing change beyond a tile arm, no behavior
change, no save-format change (palette stores keys; `zc:diorite` is a
new key), no protocol/replay impact.

---

## 6. Open questions for the owner

1. **Generation bands on our column**: literal Minecraft bands
   (2/chunk y 0..60 + 1⁄6 y 64..128, nothing below 0), or adapted bands
   covering our full stone column (e.g. main band −64..60) until
   deepslate lands? Recommendation: literal bands now (matches
   Minecraft where the columns overlap, exposed upper blobs included),
   revisit with deepslate.
2. **Seed/world change**: adding pockets changes underground generation
   for existing seeds (surface unchanged). Accept as normal programme
   progress, or gate pockets behind a terrain config flag default-on?
   Recommendation: accept, note in report; config flag only if he wants
   old-seed stability.
3. **Batching**: land diorite alone, or as one igneous batch
   (granite + polished_granite + diorite + polished_diorite + andesite
   + polished_andesite: 6 states, 6 tiles, 6 items, one terrain pass
   with three pocket features)? The three pocket features share
   parameters and replace sets; batching avoids three terrain passes
   and three seed changes. Recommendation: one batch.
4. **Quartz interim source**: terrain-only diorite until Nether work
   (recommended), or an interim quartz source so crafting parity is
   reachable earlier?
5. **Family timing**: polished now with the cube (cheap), slab/stairs/
   wall deferred to connection-geometry engine (recommended) — or hold
   `--` for diorite until its full family exists? Recommendation: cube
   earns `--` on its own criteria (properties/states/behavior/texture/
   generation verified); family blocks are separate BLOCK-LIST lines
   with their own marks.

---

## Estimate

- Diorite cube: **one registry row + one item row + one tile + two pack
  files + tests** — hours, no new systems. Polished diorite: same again.
- Terrain pockets: one `zc-terrain` feature pass (blob parameters +
  ore replace-set extension + statistical tests), shared ×3 if batched
  with granite/andesite.
- Blocked on shared milestones, not diorite: crafting engine + quartz
  source (recipes), connection-geometry engine (slab/stairs/wall),
  maps/audio/note-block/suffocation/trading/structures (minor rows).
- `--` criteria for `diorite`: row exact (§1.2), mining/loot exact
  (§1.3), Faithful 32/64 assigned, pockets generating with statistical
  parity, tests above green. Crafting/family tracked on their own
  lines/milestones per §6.5.
