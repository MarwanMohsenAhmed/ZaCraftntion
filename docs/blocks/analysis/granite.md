# Block analysis: `granite` (`minecraft:granite` → `zc:granite`)

Status: **studied, awaiting owner approval** (no code changed by this report).
Date: 2026-12-25. Sources, in the program's priority order:

1. Structured dump: `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json`
   (+ `items.json`, `materials.json`, `recipes.json`), PrismarineJS
   minecraft-data, game 26.1.
2. Minecraft Wiki, "Granite" — <https://minecraft.wiki/w/Granite>
   (mining table, map color, sound group, stonecutter table, generation
   semantics; page as crawled 2026-12-25).
3. Our code: `crates/zc-registry/src/builtin.rs` + `lib.rs`,
   `crates/zc-items/src/lib.rs`, `crates/zc-meshing/src/tiles.rs`,
   `crates/zc-terrain/src/{lib,features}.rs`, Faithful packs under
   `crates/zc-render/assets/packs/faithful-{32x,64x}/`, upstream Faithful
   sparse clones `~/workspace/faithful-ref/{f32,f64}`.
4. `docs/blocks/analysis/stone.md` — granite is stone's sibling: same
   hardness/blast/tool numbers, different drop (itself, not cobblestone),
   different map color, plus a generation pocket and a polished family.
   Everything stone.md says about generic opaque-cube behaviour
   (conduction, pistons, suffocation) applies unchanged; this report
   does not repeat it except where granite differs.

Headline: **granite does not exist in ZaCraftntion at all** — no state,
no item, no tile, no terrain pocket, no recipe (verified by grep: the
only `granite` hits in the repo are BLOCK-LIST lines and mentions in
other analysis docs). But unlike the wave-1/2 blocks, it needs **zero
new architecture for the block itself**: Phase-0 `BlockProps`, the
`zc-items` mining/loot engine, item drops, and Survival mode all landed
on 2026-12-25, so granite is one data row + one item + one tile + one
terrain feature. The expensive parts are its **family** (polished /
slab / stairs / wall = 497 further states, connection-shape geometry)
and **crafting/stonecutting**, which do not exist yet for any block.

---

## 1. Minecraft spec

### 1.1 Identity and states

| Property | Value | Source |
|---|---|---|
| Registry name | `minecraft:granite` | blocks.json `name` |
| Block id (26.1 dump) | 2 | blocks.json `id` |
| Block states | **1** (`minStateId = maxStateId = defaultState = 2`, `states: []`) | blocks.json |
| Item form | `minecraft:granite`, stack size 64 | blocks.json/items.json |
| Bounding/collision shape | full cube `1×1×1` (`boundingBox: "block"`) | blocks.json |
| Support requirement / gravity | none / no | Wiki (ordinary solid) |
| Waterloggable | no (full cube, no state) | blocks.json `states: []` |
| Random tick | no | — |
| Renewable | yes (craftable, §1.4) | Wiki infobox |
| Tags | `base_stone_overworld`, `stone_ore_replaceables`, `mineable/pickaxe`, `dripstone_replaceable_blocks`, `lush_ground_replaceable`, `moss_replaceable` | Wiki data values |

### 1.2 Numeric properties

| Property | Value | Source |
|---|---|---|
| Hardness | **1.5** | blocks.json, Wiki |
| Blast resistance | **6.0** (same as stone) | blocks.json `resistance`, Wiki |
| Luminous / emission | no / **0** | blocks.json `emitLight`, Wiki |
| Transparent | no | blocks.json, Wiki |
| Light filtered (opacity) | **15** (fully opaque) | blocks.json `filterLight` |
| Flammable / catches fire from lava | no / no | Wiki infobox |
| Friction | 0.6 (default; not in dump) | Wiki general default |
| Push reaction | normal (pushed/pulled, counts toward 12 limit) | Wiki piston mechanics (generic opaque cube) |
| Map color | **10 `DIRT`**, base RGB (151, 109, 77) — *not* stone's 11; this is the pinkish-brown on maps | Wiki infobox |
| Note-block instrument | bass drum (block below note block) | Wiki infobox |
| Sound group | `stone`: `block.stone.break/place/step/hit/fall`, break/place volume 1.0 pitch 0.8, hit volume 0.25 pitch 0.5, attenuation 16 | Wiki sounds table |
| Suffocation | yes (opaque full cube, 1 HP / 0.5 s head-in-block, Java) | Wiki general rule |
| Redstone conduction | solid conductor, strong/weak powering exactly as stone | Wiki redstone mechanics |
| Comparator output / beacon base / enderman pickup | none / no / no | Wiki (generic; not in pickup list) |

### 1.3 Mining and drops (exact)

- Tool class: **pickaxe** (`material: "mineable/pickaxe"`). Any pickaxe,
  wooden or better, is required for a drop; by hand or with a
  non-pickaxe it breaks eventually and **drops nothing** (Wiki:
  "Granite can be mined using any pickaxe. If mined without a pickaxe,
  it drops nothing."). blocks.json `harvestTools` = exactly the seven
  pickaxes: wooden 914, copper 919, stone 924, golden 929, iron 934,
  diamond 939, netherite 944 (item ids from `items.json`).
- Drop with a pickaxe: **1× granite itself** (blocks.json `drops: [2]`).
  This is the key difference from stone (→ cobblestone): granite is
  self-dropping, so **Silk Touch changes nothing** and **Fortune does
  nothing** (single guaranteed drop, no count randomisation).
- Explosion drop: granite itself, under the same general Java rule as
  stone (TNT-destroyed blocks always drop in modern Java; other
  explosions drop with probability `1 / power`). Loot is itself either
  way.
- Breaking times (Java, on ground; `ticks = ceil(hardness × 30 / speed)`
  with a harvesting pickaxe, `ceil(hardness × 100 / speed)` without;
  speeds from `materials.json` `mineable/pickaxe`). Identical to stone's
  table because hardness is identical; Wiki publishes the same seconds:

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

  Note for our tool ladder: `zc-items` currently has no copper or
  netherite tools (wood/stone/iron/diamond/gold only), so the copper (9)
  and netherite (5) rows are untestable until those tiers land — a
  shared items gap, not a granite gap. Golden harvests at wood tier in
  our model, which is ≥ granite's requirement, so gold drops granite
  (correct: any pickaxe qualifies).

### 1.4 Obtaining / production

- **Natural generation (Java)**: large underground pockets ("ore"
  feature) in the Overworld, replacing **stone, andesite, diorite,
  tuff, and deepslate**; also part of large copper ore veins and in
  desert-village armorer houses (Wiki). **Uncertainty flag:** neither
  the 26.1 dump nor the Wiki page gives Java's exact pocket parameters
  (attempts per chunk, vein size, height distribution — those live in
  Mojang's worldgen configured features, e.g. `ore_granite_upper` /
  `ore_granite_lower`, which we have not pulled). The Wiki page only
  quantifies **Bedrock** (2 attempts/chunk, size 0–864, y 0–60, plus a
  1/6-chance batch y 64–128) — Bedrock numbers must not be passed off
  as Java parity. Exact Java parameters need the Mojang data-generator
  worldgen report; see §6 Q1. (26.x also mentions sulfur springs on the
  Wiki page — a newer feature family we do not have; out of scope here,
  flagged so nobody treats the page as pure 26.1.)
- **Crafting (shapeless)**: **1 diorite + 1 nether quartz → 1 granite**
  (`recipes.json` result id 2: `ingredients [4, 902]`; Wiki crafting
  table). This is what makes granite renewable. Note the dependency:
  it needs diorite (next-but-one in BLOCK-LIST) and a quartz material
  item (nether quartz ore / trading — neither exists in ours yet).
- **Trading**: journeyman mason villager buys 16 granite for 1 emerald
  (Java probability 29%, 16 in stock, price multiplier 0.05 — Wiki).
  Villager trading does not exist in ours; listed for completeness.
- **No smelting recipe** in or out (not in `recipes.json` as a furnace
  result; granite is not fuel).

### 1.5 Family (each is its own BLOCK-LIST entry; numbers from blocks.json)

All family members: hardness **1.5**, blast **6.0**, `mineable/pickaxe`,
any-pickaxe harvest, drop themselves ×1, stack 64. Slab/stairs/wall have
`filterLight: 0` in the dump (non-full shapes do not block light fully)
and are waterloggable via state.

| Block | Dump id | States | State properties | Drop item id |
|---|---|---|---|---|
| `polished_granite` | 3 | 1 | — | 3 |
| `granite_slab` | 819 | 6 | `type` top/bottom/double × `waterlogged` | 708 |
| `polished_granite_slab` | 811 | 6 | `type` × `waterlogged` | 700 |
| `granite_stairs` | 806 | 80 | `facing` 4 × `half` 2 × `shape` 5 × `waterlogged` | 691 |
| `polished_granite_stairs` | 797 | 80 | `facing` × `half` × `shape` × `waterlogged` | 682 |
| `granite_wall` | 828 | 324 | `east/north/south/west` none/low/tall (3⁴=81) × `up` × `waterlogged` | 463 |

Family total beyond granite itself: **497 states, 6 items**. There is
no polished-granite wall in Minecraft. Polished granite's map color /
sound group were not verified from a primary source in this pass
(presumably stone sound group; map color to confirm from its own Wiki
page when that block is studied — do not copy granite's 10 blindly).

**Crafting recipes** (`recipes.json`, shaped unless noted):

| Result | Recipe | Yield |
|---|---|---|
| Polished granite | 2×2 granite | 4 |
| Granite slab | 3 granite in a row | 6 |
| Granite stairs | 6 granite stair pattern | 4 |
| Granite wall | 3×2 granite | 6 |
| Polished granite slab | 3 polished granite in a row | 6 |
| Polished granite stairs | 6 polished granite stair pattern | 4 |

**Stonecutter recipes** (Wiki "Cutting" table; stonecutter recipes are
*not* in the dump's `recipes.json`, which is crafting-table only —
verify against Mojang recipe data when crafting lands):

| Input | Output | Yield |
|---|---|---|
| Granite | Granite slab | 2 |
| Granite | Granite stairs | 1 |
| Granite | Granite wall | 1 |
| Granite | Polished granite | 1 |
| Granite | Polished granite slab | 2 |
| Granite | Polished granite stairs | 1 |

Note the last two: polished slab/stairs cut **directly from raw
granite**, skipping the polished block. Whether polished granite also
cuts into its own slab/stairs is the expected symmetric case but was
not verified on this page — flag for the polished_granite report.

### 1.6 Interactions summary

Granite is an ordinary opaque cube in every system: fluids flow around
it (not waterloggable, no fluid-formation rule involves it), not
flammable, piston-normal, blast 6 (destroyed by point-blank TNT,
survives at distance/behind shielding under the resistance falloff),
redstone solid conductor, full collision + suffocation, no gravity, no
random tick, mobs spawn on top of it. The only granite-specific
behaviours in the whole game are: self-drop, map color 10, the
diorite+quartz recipe, the pocket generation, and the family recipes.

---

## 2. ZaCraftntion today

### 2.1 What exists that granite will reuse (all landed 2026-12-25)

- **Phase-0 schema**: `BlockProps` in `crates/zc-registry/src/lib.rs:225`
  already has every field granite needs — `blast_resistance`, `friction`
  (default 0.6), `push` (default Normal), `ignite/burn_odds` (default 0),
  `random_tick`/`gravity`/`replaceable` (default false), `map_color`,
  `sound` (`SoundGroup::Stone` is the default), `tool_tier`,
  `requires_correct_tool`, `drop: Option<&'static str>`,
  `spawn_surface`/`sight_opaque` (auto-set for opaque full cubes in
  `apply_minecraft_props`, `builtin.rs:701ff`). Stone's row
  (`builtin.rs` `"zc:stone"` arm: blast 6.0, map 11, tier Wood,
  requires tool, drop cobblestone) is the exact template; granite's row
  differs only in `map_color: 10` and `drop: Some("zc:granite")`
  (which is also what the `p.drop = Some(key)` default already yields).
- **Mining/loot engine**: `zc-items` `break_ticks` / `can_harvest` /
  `resolve_loot` (`crates/zc-items/src/lib.rs:340ff`) already implement
  the §1.3 formula and tier gate generically from the registry row, and
  `resolve_loot`'s default arm returns `props.drop ×1`. Granite needs
  **no loot code at all** — contrast gravel/leaves, which have
  hard-coded probabilistic arms. Survival hold-to-mine, item-drop
  entities, pickup, and place-consume are wired in the viewer (F4).
- **Meshing**: `tile_for_face` (`crates/zc-meshing/src/tiles.rs`) maps a
  state to one tile on all faces for plain cubes (e.g. `builtin::STONE
  => STONE`); granite is one more match arm. Full-cube culling/AO/
  lighting path is generic.
- **Faithful textures exist upstream**: `granite.png` and
  `polished_granite.png` are present in both sparse clones
  (`~/workspace/faithful-ref/f32|f64/assets/minecraft/textures/block/`),
  so both packs can take the tile at native 32/64 resolution, pre-coloured,
  no tint, all six faces — same assignment pattern as `stone.png`.
  License hygiene per pack `CREDITS.md`/`LICENSE.txt` already in place;
  only the needed tile gets copied.
- **Terrain pocket machinery**: `zc-terrain/src/features.rs` already does
  deterministic, pure-function ore veins replacing subterranean stone
  (`OreSpec` table + `features.rs:341,426` "only replaces
  `builtin::STONE`"), which is structurally the granite pocket with a
  much larger size parameter. Chunk-border purity is already solved
  there (neighbourhood function, no cross-chunk writes).

### 2.2 What is missing

- **The block itself**: no `zc:granite` row in `BUILTIN_DEFS`
  (`builtin.rs:361ff`, 124 defs + air = `BUILTIN_COUNT 125`), no
  `builtin::GRANITE` constant, no `apply_minecraft_props` arm. It cannot
  be placed, `/setblock`-ed, saved, or generated.
- **The item**: no `zc:granite` in `zc-items` `ITEMS` (55 items,
  append-only), so even if the block existed, `resolve_loot` would
  return nothing (`item_by_key("zc:granite")` → `None`) and it could not
  sit in a hotbar. No `zc:quartz` material either (recipe ingredient).
- **The tile**: no granite tile id (`BUILTIN_TILE_COUNT = 42`, ids 0..=41,
  41 = snow), no `tiles/granite.png` in either Faithful pack, no
  `pack.toml` entry. An unmapped state renders `MISSING` (tile 0).
- **Terrain**: no granite pockets; underground is stone + 4 ore types
  only (`ORE_SPECS` coal/iron/gold/diamond). Ores replace stone only,
  so when granite pockets land, ore-vs-granite replacement order must be
  decided (Minecraft: ores generate in `stone_ore_replaceables`, which
  includes granite — granite is in that tag, §1.1).
- **Crafting / stonecutting**: no recipe engine exists for any block
  (no `zc-crafting` crate, no furnace, no stonecutter block), so the
  diorite+quartz recipe and all §1.5 recipes are unimplementable today.
  This is the shared crafting milestone, not granite-specific.
- **Family shapes**: `BlockShape` (`zc-registry/src/lib.rs:132`) has
  only Empty/FullCube/SlabBottom/SlabTop/NonFull. Oak slab exists as two
  hand-made states; there is no stairs shape, no wall connection shape,
  no neighbour-derived state recomputation, no waterlogging state axis,
  and meshing/physics use a single `non_full_extents` box per state
  (`zc-meshing/src/mesher.rs:70`, copied in `zc-physics/src/shapes.rs`).
  Stairs (multi-box, corner shapes) and walls (connection states,
  1.5-high collision vs visual) cannot be expressed. This is the
  connection-shape engine already flagged in the wave-1/2 report.
- **Minor systems**: no suffocation damage, no maps (map_color is stored
  data only), no audio (sound group is stored data only), no note
  block, no villager trading, no copper/netherite tool tiers. All
  shared, all already recorded against stone; granite inherits them.

---

## 3. Gap table

Severity: **blocker** = parity impossible until fixed · **major** =
player-visible wrong/missing behaviour · **minor** = data/feel detail ·
**none** = already at parity (or free once the row lands).

| Property / behavior | Minecraft | Ours today | Severity |
|---|---|---|---|
| Block existence | `minecraft:granite`, 1 state | absent entirely | **blocker** (but one data row) |
| Hardness / blast / opacity / emission | 1.5 / 6.0 / 15 / 0 | schema ready, no row | none once row lands |
| Shape / collision / conduction / piston | opaque full cube, normal push | generic paths correct for any opaque cube | none once row lands |
| Mining times | §1.3 table (150 hand … 4 gold) | `break_ticks` generic, exact formula | none once row lands (copper/netherite rows untestable: no such tools) |
| Pickaxe required for drop | yes, any tier | `can_harvest` + tier Wood gate generic | none once row lands |
| Drop | 1× itself; silk/fortune no-op | `resolve_loot` default arm = `props.drop ×1` | none once item exists |
| Item form | stack 64, placeable | no `zc:granite` item | **blocker** (one append) |
| Texture | Faithful `granite.png` all faces | upstream file exists, not copied/mapped | **blocker** (one tile, both packs) |
| Map color | 10 DIRT (151,109,77) | field exists, no maps consume it | minor |
| Sound group | `stone`, pitch 0.8 | `SoundGroup::Stone` default, no audio | minor |
| Natural generation | large pockets replacing stone/andesite/diorite/tuff/deepslate + copper veins | no pockets; exact Java params unknown (§1.4 flag) | **major** |
| Crafting granite | shapeless diorite + quartz → 1 | no crafting engine; no diorite/quartz yet | **major** (shared milestone) |
| Polished granite | 1 state, 2×2 craft, stonecut | absent | major (family; same one-row pattern) |
| Slab/stairs/wall family | 6 + 80 + 324 (+6 + 80 polished) states, waterlogged | shape system cannot express stairs/walls/connections | **blocker** for family (connection-shape engine) |
| Stonecutter recipes | §1.5 table incl. polished-from-raw | no stonecutter block/engine | major (shared milestone) |
| Explosion behaviour | blast 6 falloff, drops itself | blast data consumed by TNT; falloff profile still TODO (wave-1/2 report) | minor (shared) |
| Suffocation / trading / note block | yes / mason trade / bass drum | absent | minor (shared) |

---

## 4. Parity plan (dependency order)

Allocation warning first: state ids, tile ids, and item ids are
append-only and several blocks are being studied in parallel. The
numbers below are **exact needs**; the concrete ids are whatever is next
free when the parent serialises implementation through one ledger
(summary rule from wave 1/2). If granite is implemented first from
today's tree, they are: **state 125, tile 42, item index 55**.

1. **Registry row** — owner `zc-registry` (`builtin.rs`).
   Append `opaque_cube("zc:granite", 1.5, ToolTag::Pickaxe)` to
   `BUILTIN_DEFS`, add `pub const GRANITE` (next free id; 125 if first),
   bump `BUILTIN_COUNT`, add `apply_minecraft_props` arm:
   `blast_resistance = 6.0`, `map_color = 10`, `tool_tier = Wood`,
   `requires_correct_tool = true`, drop defaults to `Some("zc:granite")`,
   sound defaults to `SoundGroup::Stone`, friction/push/fire/random-tick/
   gravity/replaceable all defaults, spawn_surface/sight_opaque auto-true.
   Knock-ons the implementer must update in the same commit: the
   `BUILTIN_DEFS.len() + 1 == BUILTIN_COUNT` assert (automatic), UI
   inventory count test (broke at 123→124 last time), save palette
   (key-based, no change), block_preview gallery (automatic if it
   enumerates the registry — verify).
2. **Item** — owner `zc-items`. Append
   `block_item("zc:granite", builtin::GRANITE)` to `ITEMS` (index 55 if
   first; append-only, never insert — inserting would renumber every
   later item id and corrupt saved inventories/drops). No loot code:
   `resolve_loot` default arm + `can_harvest` already give §1.3.
   `zc:quartz` material appends with the crafting milestone (step 5),
   not before, unless the owner wants it pre-registered.
3. **Tile + Faithful packs** — owners `zc-meshing` (tile id) and
   `zc-render` (pack assets). Add `pub const GRANITE: u16 = 42` (next
   free; atlas capacity 64, tint mask u64 — granite is untinted so mask
   pressure is nil, but `BUILTIN_TILE_COUNT` 42→43), one
   `builtin::GRANITE => GRANITE` arm in `tile_for_face`, copy
   `granite.png` from `faithful-ref/f32` and `f64` into both packs'
   `tiles/`, add `granite = "tiles/granite.png"` to both `pack.toml`
   files, update the pack header tile count (41 of 42 → 42 of 43).
   No tint entry (pre-coloured), no composite, license files already
   present. Verify in block_preview gallery + viewer under both
   `--resource-pack faithful64` and default 32x.
4. **Terrain pockets** — owner `zc-terrain` (`features.rs`). Add a
   granite pocket feature on the existing pure-neighbourhood vein
   machinery: replace `builtin::STONE` only for now (andesite/diorite/
   tuff/deepslate do not exist yet; extend the replaceable set as each
   lands — granite's own tag membership means ores must also be allowed
   to replace granite, decide order: pockets first, then ores, matching
   Minecraft feature order). **Exact Java parameters are unknown**
   (§1.4): either pull Mojang's worldgen data first (preferred, §6 Q1)
   or land clearly-labelled approximate pockets (large blobs, stone
   replacement, underground) and keep granite at `-` studied rather
   than `--` done until parameters are sourced. Determinism and
   chunk-border purity tests must cover the larger radius (pockets are
   far bigger than ore veins — neighbourhood sampling cost on the
   owner's weak machine is the thing to measure).
5. **Crafting + stonecutting milestone** — new owner crate
   (e.g. `zc-crafting`, deps registry+items only) + stonecutter block
   when its turn comes. Granite's recipe rows to register then:
   shapeless diorite+quartz→granite (needs diorite block+item and
   `zc:quartz` material first), 2×2→4 polished, slab/stairs/wall shaped
   recipes, and the six stonecutter rows in §1.5 (verify stonecutter
   data against Mojang recipes, not only Wiki). Tag ingredients
   (`#minecraft:planks` lesson from oak_planks) are not needed for
   granite — all ingredients are concrete items.
6. **Family wave** — owners `zc-registry` (states), `zc-meshing` +
   `zc-physics` (multi-box shapes), `zc-sim` (placement by clicked
   face/hit position + neighbour state recomputation), `zc-items`
   (6 items). Exact allocation: polished_granite 1 state + 1 tile
   (`polished_granite.png`, both packs) + 1 item; granite_slab 6 states,
   polished_granite_slab 6, granite_stairs 80, polished_granite_stairs
   80, granite_wall 324 — **497 states, 1 extra tile** (slab/stairs/wall
   reuse the granite/polished tile on all faces), 6 items. Blocked on:
   connection-shape geometry (stairs corner shapes, wall low/tall/up),
   waterlogging state convention, placement context (facing/half from
   click), and state-key encoding for save (keys must encode properties
   until save v2, per leaves/log findings). Do not hand-write 497 rows:
   generated state tables or a family-state generator in the registry
   is a prerequisite, same conclusion as leaves (28) and planks (~416).
7. **Minor consumers when their systems land**: map color → maps,
   sound group → audio, suffocation → entities/sim head-in-opaque check,
   mason trade → trading, copper/netherite pickaxes → items tool ladder.
   No granite work in any of them beyond the data row.

### Tests to add (exact assertions)

- Registry: granite def equals §1.2 (hardness 1.5, blast 6.0, opacity 15,
  emission 0, map_color 10, tier Wood, requires tool, drop
  `zc:granite`, sound Stone, push Normal, spawn_surface true); exactly
  1 state; id == allocated ledger value (append-only guard); all
  pre-existing ids unchanged (stone still 1, snowy grass still 124).
- Items/mining: `break_ticks(granite, …)` == {hand 150, wooden 23,
  stone 12, iron 8, golden 4, diamond 6}; `can_harvest` false for
  hand/axe/shovel, true for every pickaxe incl. golden;
  `resolve_loot` with wooden pickaxe == `[(granite_item, 1)]`, by hand
  == `[]`; item max_stack 64, kind Block(GRANITE).
- Meshing/packs: `tile_for_face(GRANITE, dir) == 42` for all six dirs;
  `tint_for_face == None`; both pack.toml files resolve `granite` and
  the PNGs exist at 32×32 / 64×64.
- Terrain: same seed → identical granite positions across two
  generations (determinism); granite only replaces stone (never air,
  water, bedrock, or surface blocks); pocket count/size within the
  sourced parameter bounds once §6 Q1 is answered; chunk-border pocket
  has no seam (generate neighbouring chunks in both orders, compare).
- Family (when step 6 lands): state counts 1/6/6/80/80/324, slab double
  drops 2 slabs… *(verify: double slab loot is 2× slab in Minecraft —
  confirm from loot data at implementation, do not assume)*, wall
  connection states recompute on neighbour change, waterlogged variants
  retain water.

---

## 5. Architecture blockers and redesign proposal

1. **The block itself: no blocker.** This is the first studied block
   that is pure data on existing engines — Phase-0 schema, items/loot,
   meshing tile table, and terrain vein machinery all already express
   it. That is the payoff of the wave-1/2 foundation work and worth
   stating in the wave report: granite/diorite/andesite/polished
   variants (and every plain opaque cube after them) are now
   ledger-allocation exercises, not engineering projects.
2. **Allocation ledger (process blocker, parallel waves).** Five agents
   studying in parallel will each propose "next state 125, next tile
   42, next item 55". Only the parent implementing serially can assign
   real ids. Recommendation stands from wave 1/2: one ledger file (or
   the wave report) recording state/tile/item allocations in
   implementation order; analysis docs state needs, not final ids.
   Granite's needs: **1 state, 1 tile, 1 item** (family: +497 states,
   +1 tile, +6 items).
3. **Connection-shape geometry (family blocker).** Stairs/walls need
   multi-box collision+visuals, neighbour-derived states, and
   family-keyed culling; `BlockShape` + single `non_full_extents` box
   cannot express them, and physics copies meshing's extents by hand
   (`zc-physics/src/shapes.rs` header admits the duplication). Redesign
   direction already identified in glass/oak_planks reports: one shape
   definition owned by registry (list of boxes per state or per family
   rule), consumed by both meshing and physics, states generated not
   hand-rowed. Granite family should ride that engine, not precede it
   with granite-only hacks. Cost is the shared engine; granite adds
   data only.
4. **Crafting/stonecutting absence (shared milestone).** Granite is
   renewable only through crafting, and its whole family is
   recipe-gated. Until `zc-crafting` exists, granite in Survival is
   mine-only (finite pockets), which is playable but not parity.
   Recipe data source decision (hand table vs generated from Mojang
   data) belongs to that milestone; granite's 13 recipe rows (§1.4–1.5)
   are enumerated here so they can be transcribed verbatim.
5. **Worldgen parameter provenance (data blocker).** Exact Java pocket
   parameters are not in our dump and not on the Wiki page. Options:
   (a) pull Mojang data-generator worldgen JSON (configured/placed
   features) — authoritative, also unblocks every future ore/pocket;
   (b) approximate and label it. Recommendation (a) before marking
   granite `--`; (b) is acceptable to get pockets visible in game
   sooner, with the `--` withheld. Either way, do not use the Bedrock
   numbers from the Wiki page as Java values.

---

## 6. Open questions for the owner

1. **Generation parameters**: pull Mojang worldgen data now (exact
   pocket size/count/height for granite and every later ore), or land
   approximate pockets first and source exact numbers before `--`?
2. **Family scope in this wave**: implement granite + polished_granite
   (both plain cubes, 2 states/2 tiles/2 items) now and defer
   slab/stairs/wall to the connection-shape engine, or hold the whole
   family until that engine exists? (Recommendation: cubes now — they
   are free; shapes later, shared.)
3. **Crafting order**: granite's renewal recipe needs diorite + quartz.
   When crafting lands, is the stonecutter in the same milestone or
   later? Granite family access differs a lot (stonecutter is the
   efficient path; crafting-only still reaches everything).
4. **Ore-vs-granite replacement**: allow ore veins to replace granite
   (Minecraft tag behaviour) from the start, or stone-only until
   andesite/diorite/tuff/deepslate exist to complete the replaceable set?

---

## Estimate

- Granite block parity (steps 1–3): **one registry row + one item + one
  tile + two PNG copies + tests** — under an hour of implementation,
  zero new architecture. This is the cheapest `--` candidate so far,
  gated only on terrain parameters (step 4) and crafting (step 5) if
  the owner counts generation/renewal inside `--`.
- Terrain pockets: small feature on existing machinery; parameter
  sourcing is the real cost.
- Family (497 states): blocked on connection-shape engine + generated
  state tables; data-only after that.
- Crafting/stonecutting: shared milestone, 13 granite recipe rows ready
  to transcribe from §1.4–1.5.
