# Block analysis: `andesite` (`minecraft:andesite` → `zc:andesite`)

Status: **studied, awaiting owner approval** (no code changed by this report).
Date: 2026-12-25. Sources, in the program's priority order:

1. Structured dump: `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json`
   (+ `items.json`, `recipes.json`, `materials.json`), PrismarineJS
   minecraft-data, game 26.1.
2. Minecraft Wiki, "Andesite" — <https://minecraft.wiki/w/Andesite>
   (mining table, map color, sound group, generation, crafting/cutting
   tables, trading; page as crawled 2026-12-25).
3. Our code: `crates/zc-registry/src/{builtin,lib}.rs`,
   `crates/zc-items/src/lib.rs`, `crates/zc-meshing/src/tiles.rs`,
   `crates/zc-terrain/src/features.rs`, Faithful packs under
   `crates/zc-render/assets/packs/faithful-{32x,64x}/`, upstream Faithful
   sparse clones `~/workspace/faithful-ref/{f32,f64}`.
4. Sibling reports `granite.md` / `diorite.md` / `stone.md` — andesite is
   the third igneous pocket rock: same hardness/blast/tool numbers as
   stone, self-drop (not cobblestone), map color identical to stone,
   plus a polished/slab/stairs/wall family. Generic opaque-cube
   behaviour (conduction, pistons, suffocation) is covered there and
   not repeated except where andesite differs.

Headline: **andesite does not exist in ZaCraftntion at all** — no state,
no item, no tile, no terrain pocket, no recipe (verified by grep: the
only `andesite` hits in the repo are BLOCK-LIST lines). But it needs
**zero new architecture for the block itself**: Phase-0 `BlockProps`,
the `zc-items` mining/loot engine, item drops, and Survival mode all
landed on 2026-12-25, so andesite is one data row + one item + one tile.
Its distinguishing features vs granite/diorite: its renewal recipe
(**1 diorite + 1 cobblestone → 2 andesite**) needs no quartz, so it is
the cheapest of the three to make renewable once diorite and crafting
exist; and its map color is stone's own 11, so even the data row is a
near-clone of stone's. The expensive parts are shared: **terrain pockets**
(large blobs, not our small ore veins), the **family** (497 further
states, connection-shape geometry), and **crafting/stonecutting**, which
do not exist yet for any block.

---

## 1. Minecraft spec

### 1.1 Identity and states

| Property | Value | Source |
|---|---|---|
| Registry name | `minecraft:andesite` | blocks.json `name` |
| Block id (26.1 dump) | 6 | blocks.json `id` |
| Block states | **1** (`minStateId = maxStateId = defaultState = 6`, `states: []`) | blocks.json |
| Item form | `minecraft:andesite`, stack size 64 | blocks.json/items.json (item id 6) |
| Bounding/collision shape | full cube `1×1×1` (`boundingBox: "block"`) | blocks.json |
| Support requirement / gravity | none / no | Wiki (ordinary solid) |
| Waterloggable | no (full cube, no state) | blocks.json `states: []` |
| Random tick | no | — |
| Renewable | yes (craftable, §1.4) | Wiki infobox |
| Tags | presumably the granite/diorite set (`base_stone_overworld`, `stone_ore_replaceables`, `mineable/pickaxe`, …) — **not verified** from Mojang tag data in this pass; confirm before any tag consumer relies on it | flagged uncertainty |

### 1.2 Numeric properties

| Property | Value | Source |
|---|---|---|
| Hardness | **1.5** | blocks.json, Wiki |
| Blast resistance | **6.0** (Wiki: same as stone, usable as a stone substitute when building) | blocks.json `resistance`, Wiki |
| Luminous / emission | no / **0** | blocks.json `emitLight`, Wiki |
| Transparent | no | blocks.json, Wiki |
| Light filtered (opacity) | **15** (fully opaque) | blocks.json `filterLight` |
| Flammable / catches fire from lava | no / no | Wiki infobox |
| Friction | 0.6 (default; not in dump) | Wiki general default |
| Push reaction | normal (pushed/pulled, counts toward 12 limit) | Wiki piston mechanics (generic opaque cube) |
| Map color | **11 `STONE`**, base RGB (112, 112, 112) — identical to stone, unlike granite (10) and diorite (14) | Wiki infobox |
| Note-block instrument | bass drum (block below note block) | Wiki infobox |
| Sound group | `stone`: `block.stone.break/place/step/hit/fall`, break/place volume 1.0 pitch 0.8, hit volume 0.25 pitch 0.5, attenuation 16 | Wiki sounds table |
| Suffocation | yes (opaque full cube, 1 HP / 0.5 s head-in-block, Java) | Wiki general rule |
| Redstone conduction | solid conductor, strong/weak powering exactly as stone | Wiki redstone mechanics |
| Comparator output / beacon base / enderman pickup | none / no / no | Wiki (generic; not in pickup list) |
| Mob spawn surface | yes (ordinary opaque full cube) | Wiki general rule |

### 1.3 Mining and drops (exact)

- Tool class: **pickaxe** (`material: "mineable/pickaxe"`). Any pickaxe,
  wooden or better, is required for a drop; by hand or with a
  non-pickaxe it breaks eventually and **drops nothing** (Wiki:
  "Andesite can be mined using any pickaxe. If mined without a pickaxe,
  it drops nothing."). blocks.json `harvestTools` = exactly the seven
  pickaxes: wooden 914, copper 919, stone 924, golden 929, iron 934,
  diamond 939, netherite 944 (item ids from `items.json`).
- Drop with a pickaxe: **1× andesite itself** (blocks.json `drops: [6]`).
  Key difference from stone (→ cobblestone): andesite is self-dropping,
  so **Silk Touch changes nothing** and **Fortune does nothing** (single
  guaranteed drop, no count randomisation).
- Explosion drop: andesite itself, under the same general Java rule as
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
  shared items gap, not an andesite gap. Golden harvests at wood tier in
  our model, which is ≥ andesite's requirement, so gold drops andesite
  (correct: any pickaxe qualifies).

### 1.4 Obtaining / production

- **Natural generation (Java)**: ore-blob pockets in the Overworld, all
  biomes, in two batches (Wiki): first batch **2 attempts per chunk**,
  blobs of size **0–864** blocks, elevations **y 0..60**; second batch
  **1⁄6 chance** per chunk, blobs of size 0–864, elevations
  **y 64..128** (the upper batch that surfaces in mountains). Java
  replace set: **stone, diorite, granite, tuff, and deepslate** (Wiki
  states this explicitly for Java; the Bedrock set differs — it also
  replaces the polished variants — and Bedrock coral-reef generation
  must not be copied). **Uncertainty flags:** (a) "size 0–864" is the
  resulting blob block count, not the configured-feature size parameter
  (the ellipsoid `size` value, height-distribution shape — uniform vs
  trapezoid — and air-exposure skip live in Mojang's worldgen data,
  e.g. `ore_andesite_upper`/`ore_andesite_lower`, which we have not
  pulled); (b) the Wiki page does not edition-scope the attempt counts
  the way it scopes the replace set, so treat 2/chunk + 1⁄6 as
  Wiki-reported, to be confirmed against the Mojang data-generator
  worldgen report before `--`. Exact parameters need that report;
  see §6 Q1.
- **Crafting (shapeless)**: **1 diorite + 1 cobblestone → 2 andesite**
  (`recipes.json`: ingredients item ids [4, 35], result id 6 count 2;
  Wiki crafting table). This is what makes andesite renewable, and it is
  the friendliest renewal recipe of the three pocket rocks: cobblestone
  already exists in ours (block + item), diorite is a sibling in this
  same study wave, and no nether quartz is involved (contrast granite =
  diorite+quartz, diorite = cobblestone+quartz). The 2× yield also makes
  andesite the natural bulk-conversion sink once crafting lands.
- **Trading**: journeyman mason villager buys 16 andesite for 1 emerald
  (Java probability 29%, 16 in stock, villager XP 20, price multiplier
  0.05 — Wiki). Villager trading does not exist in ours; listed for
  completeness.
- **No smelting recipe** in or out (not in `recipes.json` as a furnace
  result; andesite is not fuel).

### 1.5 Family (each is its own BLOCK-LIST entry; numbers from blocks.json)

All family members: hardness **1.5**, blast **6.0**, `mineable/pickaxe`,
any-pickaxe harvest, drop themselves ×1, stack 64. Slab/stairs/wall have
`filterLight: 0` in the dump (non-full shapes do not block light fully)
and are waterloggable via state.

| Block | Dump id | States | State properties | Drop item id |
|---|---|---|---|---|
| `polished_andesite` | 7 | 1 | — | 7 |
| `andesite_slab` | 820 | 6 | `type` top/bottom/double × `waterlogged` | 709 |
| `polished_andesite_slab` | 822 | 6 | `type` × `waterlogged` | 711 |
| `andesite_stairs` | 807 | 80 | `facing` 4 × `half` 2 × `shape` 5 × `waterlogged` | 692 |
| `polished_andesite_stairs` | 809 | 80 | `facing` × `half` × `shape` × `waterlogged` | 694 |
| `andesite_wall` | 832 | 324 | `east/north/south/west` none/low/tall (3⁴=81) × `up` × `waterlogged` | 467 |

Family total beyond andesite itself: **497 states, 6 items**. There is
no polished-andesite wall in Minecraft. Polished andesite's map color /
sound group were not verified from a primary source in this pass
(presumably stone sound group; map color to confirm from its own Wiki
page when that block is studied — do not copy andesite's 11 blindly,
even though stone-family polished variants usually keep the base color).

**Crafting recipes** (`recipes.json`, shaped; ingredient item id 6 =
andesite, 7 = polished andesite):

| Result | Recipe | Yield |
|---|---|---|
| Polished andesite | 2×2 andesite | 4 |
| Andesite slab | 3 andesite in a row | 6 |
| Andesite stairs | 6 andesite stair pattern | 4 |
| Andesite wall | 3×2 andesite | 6 |
| Polished andesite slab | 3 polished andesite in a row | 6 |
| Polished andesite stairs | 6 polished andesite stair pattern | 4 |

**Stonecutter recipes** (Wiki "Cutting" table; stonecutter recipes are
*not* in the dump's `recipes.json`, which is crafting-table only —
verify against Mojang recipe data when crafting lands):

| Input | Output | Yield |
|---|---|---|
| Andesite | Andesite slab | 2 |
| Andesite | Andesite stairs | 1 |
| Andesite | Andesite wall | 1 |
| Andesite | Polished andesite | 1 |
| Andesite | Polished andesite slab | 2 |
| Andesite | Polished andesite stairs | 1 |

Note the last two: polished slab/stairs cut **directly from raw
andesite**, skipping the polished block. Whether polished andesite also
cuts into its own slab/stairs is the expected symmetric case but was
not verified on this page — flag for the polished_andesite report.

### 1.6 Interactions summary

Andesite is an ordinary opaque cube in every system: fluids flow around
it (not waterloggable, no fluid-formation rule involves it), not
flammable, piston-normal, blast 6 (destroyed by point-blank TNT,
survives at distance/behind shielding under the resistance falloff),
redstone solid conductor, full collision + suffocation, no gravity, no
random tick, mobs spawn on top of it. The only andesite-specific
behaviours in the whole game are: self-drop, the diorite+cobblestone→2
recipe, the pocket generation (including being replaceable by the other
pocket rocks' blobs and, via `stone_ore_replaceables`, by ore veins),
and the family recipes. Even its map color is shared with stone.

---

## 2. ZaCraftntion today

### 2.1 What exists that andesite will reuse (all landed 2026-12-25)

- **Phase-0 schema**: `BlockProps` in `crates/zc-registry/src/lib.rs`
  already has every field andesite needs — `blast_resistance`,
  `friction` (default 0.6), `push` (default Normal), `ignite/burn_odds`
  (default 0), `random_tick`/`gravity`/`replaceable` (default false),
  `map_color`, `sound` (`SoundGroup::Stone` is the default),
  `tool_tier`, `requires_correct_tool`, `drop: Option<&'static str>`,
  `spawn_surface`/`sight_opaque` (auto-set for opaque full cubes in
  `apply_minecraft_props`, `builtin.rs:701ff`). Stone's row is the exact
  template: `opaque_cube("zc:stone", 1.5, ToolTag::Pickaxe)`
  (`builtin.rs:368`) plus the `"zc:stone"` props arm
  (`builtin.rs:714-720`: blast 6.0, map 11, tier Wood, requires tool,
  drop cobblestone). Andesite's row differs in exactly one field:
  `drop: Some("zc:andesite")` — which is also what the
  `p.drop = Some(key)` default already yields, so the props arm may not
  even need to name the drop.
- **Mining/loot engine**: `zc-items` `break_ticks` / `can_harvest` /
  `resolve_loot` (`crates/zc-items/src/lib.rs`) already implement the
  §1.3 formula and tier gate generically from the registry row, and
  `resolve_loot`'s default arm returns `props.drop ×1`. Andesite needs
  **no loot code at all** — contrast gravel/leaves, which have
  hard-coded probabilistic arms. Survival hold-to-mine, item-drop
  entities, pickup, and place-consume are wired in the viewer (F4).
  Cobblestone (recipe ingredient) already exists as block + item.
- **Meshing**: `tile_for_face` (`crates/zc-meshing/src/tiles.rs`) maps a
  state to one tile on all faces for plain cubes (e.g. `builtin::STONE
  => STONE`); andesite is one more match arm. Full-cube culling/AO/
  lighting path is generic.
- **Faithful textures exist upstream**: `andesite.png` and
  `polished_andesite.png` are present in both sparse clones
  (`~/workspace/faithful-ref/f32|f64/assets/minecraft/textures/block/`),
  so both packs can take the tile at native 32/64 resolution,
  pre-coloured, no tint, all six faces — same assignment pattern as
  `stone.png`. License hygiene per pack `CREDITS.md`/`LICENSE.txt`
  already in place; only the needed tile gets copied.
- **Terrain machinery (partial)**: `zc-terrain/src/features.rs` already
  does deterministic, pure-function ore veins replacing subterranean
  stone (`OreSpec` table at `features.rs:265`, "only replaces
  `builtin::STONE`" at `features.rs:341`). Chunk-border purity is
  already solved there (neighbourhood function, no cross-chunk writes).
  But see §2.2: the existing veins are tiny (size 3–11) with a ±3-block
  neighbourhood scan, while andesite blobs reach ~864 blocks — the
  machinery pattern transfers, the parameters and scan radius do not.

### 2.2 What is missing

- **The block itself**: no `zc:andesite` row in `BUILTIN_DEFS`
  (`builtin.rs:367`, 124 defs + air = `BUILTIN_COUNT 125`), no
  `builtin::ANDESITE` constant, no `apply_minecraft_props` arm. It
  cannot be placed, `/setblock`-ed, saved, or generated.
- **The item**: no `zc:andesite` in `zc-items` `ITEMS` (55 items,
  append-only), so even if the block existed, `resolve_loot` would
  return nothing (`item_by_key("zc:andesite")` → `None`) and it could
  not sit in a hotbar.
- **The tile**: no andesite tile id (`BUILTIN_TILE_COUNT = 42`, ids
  0..=41, 41 = snow; note the stale `0..=39` doc comment in
  `tiles.rs:8`), no `tiles/andesite.png` in either Faithful pack, no
  `pack.toml` entry. An unmapped state renders `MISSING` (tile 0).
- **Terrain pockets**: no andesite/granite/diorite pockets; underground
  is stone + 4 ore types only (`ORE_SPECS` coal/iron/gold/diamond,
  sizes 3–11, probability-based). Three specific mismatches with §1.4:
  (a) **scale** — a blob of up to ~864 blocks has a radius of roughly
  6 blocks, so the ±3 neighbourhood padding in `place_ores_in_column`
  would clip blobs at chunk borders and break the no-seam invariant;
  pocket placement needs a wider neighbourhood scan, whose cost on the
  owner's weak machine must be measured, not assumed. (b) **replace
  set** — ores replace stone only today; Minecraft pocket blobs replace
  stone/diorite/granite/tuff/deepslate and ore veins replace andesite
  (via `stone_ore_replaceables`), so feature ordering (pockets first,
  then ores, matching Minecraft) and the replaceable set must be decided
  as the three pocket rocks land together. (c) **height range** — our
  world is y −64..191 with terrain surface far below Minecraft's, so
  y 0..60 / 64..128 cannot be transcribed literally without checking
  where our stone actually is; the upper batch in particular may land
  mostly in air. This is a worldgen-mapping decision, not a copy-paste.
- **Crafting / stonecutting**: no recipe engine exists for any block
  (no `zc-crafting` crate, no furnace, no stonecutter block), so the
  diorite+cobblestone→2 recipe and all §1.5 recipes are unimplementable
  today. Diorite itself also does not exist yet (sibling study in this
  wave). This is the shared crafting milestone, not andesite-specific —
  but andesite is its cheapest first customer (both ingredients are
  plain cubes, no quartz, no tags).
- **Family shapes**: `BlockShape` (`zc-registry/src/lib.rs:132`) has
  only Empty/FullCube/SlabBottom/SlabTop/NonFull. Oak slab exists as two
  hand-made states; there is no stairs shape, no wall connection shape,
  no neighbour-derived state recomputation, no waterlogging state axis,
  and meshing/physics use a single `non_full_extents` box per state.
  Stairs (multi-box, corner shapes) and walls (connection states,
  1.5-high collision vs visual) cannot be expressed. This is the
  connection-shape engine already flagged in the wave-1/2 report.
- **Minor systems**: no suffocation damage, no maps (map_color is stored
  data only), no audio (sound group is stored data only), no note
  block, no villager trading, no copper/netherite tool tiers. All
  shared, all already recorded against stone; andesite inherits them.

---

## 3. Gap table

Severity: **blocker** = parity impossible until fixed · **major** =
player-visible wrong/missing behaviour · **minor** = data/feel detail ·
**none** = already at parity (or free once the row lands).

| Property / behavior | Minecraft | Ours today | Severity |
|---|---|---|---|
| Block existence | `minecraft:andesite`, 1 state | absent entirely | **blocker** (but one data row) |
| Hardness / blast / opacity / emission | 1.5 / 6.0 / 15 / 0 | schema ready, no row | none once row lands |
| Shape / collision / conduction / piston | opaque full cube, normal push | generic paths correct for any opaque cube | none once row lands |
| Mining times | §1.3 table (150 hand … 4 gold) | `break_ticks` generic, exact formula | none once row lands (copper/netherite rows untestable: no such tools) |
| Pickaxe required for drop | yes, any tier | `can_harvest` + tier Wood gate generic | none once row lands |
| Drop | 1× itself; silk/fortune no-op | `resolve_loot` default arm = `props.drop ×1` | none once item exists |
| Item form | stack 64, placeable | no `zc:andesite` item | **blocker** (one append) |
| Texture | Faithful `andesite.png` all faces | upstream file exists, not copied/mapped | **blocker** (one tile, both packs) |
| Map color | 11 STONE (112,112,112) | field exists, no maps consume it | minor |
| Sound group | `stone`, pitch 0.8 | `SoundGroup::Stone` default, no audio | minor |
| Natural generation | blobs 0–864, 2/chunk y 0..60 + 1⁄6 y 64..128, replace stone/diorite/granite/tuff/deepslate | no pockets; ore machinery is size 3–11, ±3 scan, stone-only replace; exact Java params unverified (§1.4 flags) | **major** |
| Crafting andesite | shapeless diorite + cobblestone → 2 | no crafting engine; no diorite yet (cobblestone exists) | **major** (shared milestone) |
| Polished andesite | 1 state, 2×2 craft, stonecut | absent | major (family; same one-row pattern) |
| Slab/stairs/wall family | 6 + 80 + 324 (+6 + 80 polished) states, waterlogged | shape system cannot express stairs/walls/connections | **blocker** for family (connection-shape engine) |
| Stonecutter recipes | §1.5 table incl. polished-from-raw | no stonecutter block/engine | major (shared milestone) |
| Explosion behaviour | blast 6 falloff, drops itself | blast data consumed by TNT; falloff profile still TODO (wave-1/2 report) | minor (shared) |
| Suffocation / trading / note block | yes / mason trade / bass drum | absent | minor (shared) |

---

## 4. Parity plan (dependency order)

Allocation warning first: state ids, tile ids, and item ids are
append-only and several blocks are being studied/implemented in
parallel. This report **claims no concrete ids**. The numbers below are
exact needs; the parent serialising implementation through one ledger
assigns the real ids in implementation order (wave-1/2 rule).

1. **Registry row** — owner `zc-registry` (`builtin.rs`).
   Append `opaque_cube("zc:andesite", 1.5, ToolTag::Pickaxe)` to
   `BUILTIN_DEFS`, add a `pub const ANDESITE` at the ledger-assigned id,
   bump `BUILTIN_COUNT`, add an `apply_minecraft_props` arm mirroring
   stone's (`builtin.rs:714-720`): `blast_resistance = 6.0`,
   `map_color = 11`, `tool_tier = Wood`, `requires_correct_tool = true`,
   drop self (`Some("zc:andesite")`, or rely on the key default — prefer
   explicit, matching stone's arm style), sound defaults to
   `SoundGroup::Stone`, friction/push/fire/random-tick/gravity/
   replaceable all defaults, spawn_surface/sight_opaque auto-true.
   Needs: **1 state**. Knock-ons in the same commit: the
   `BUILTIN_DEFS.len() + 1 == BUILTIN_COUNT` assert (automatic), UI
   inventory count test (broke at 123→124 last time), save palette
   (key-based, no change), block_preview gallery (verify it enumerates
   the registry). Implement granite/diorite/andesite rows in one batch
   if the ledger allows — they are the same commit shape three times.
2. **Item** — owner `zc-items`. Append
   `block_item("zc:andesite", builtin::ANDESITE)` to `ITEMS`
   (append-only, never insert — inserting would renumber every later
   item id and corrupt saved inventories/drops). Needs: **1 item**.
   No loot code: `resolve_loot` default arm + `can_harvest` already
   give §1.3.
3. **Tile + Faithful packs** — owners `zc-meshing` (tile id) and
   `zc-render` (pack assets). Add one tile constant at the
   ledger-assigned id (atlas capacity 64, tint mask u64 — andesite is
   untinted so mask pressure is nil; fix the stale `0..=39` comment in
   `tiles.rs:8` while there), one `builtin::ANDESITE => <tile>` arm in
   `tile_for_face`, copy `andesite.png` from `faithful-ref/f32` and
   `f64` into both packs' `tiles/`, add
   `andesite = "tiles/andesite.png"` to both `pack.toml` files, update
   the pack header tile count. Needs: **1 tile**. No tint entry
   (pre-coloured), no composite, license files already present.
   Verify in block_preview gallery + viewer under both
   `--resource-pack faithful64` and default 32x.
4. **Terrain pockets** — owner `zc-terrain` (`features.rs`). Add a
   pocket-blob feature for the three igneous rocks together (shared
   machinery, three parameter sets), not andesite alone: deterministic
   pure-neighbourhood placement like `place_ores_in_column`, but with a
   neighbourhood scan wide enough for ~864-block blobs (measure cost;
   the current ±3 padding is insufficient and would seam at chunk
   borders). Replace set: `builtin::STONE` only until
   granite/diorite/tuff/deepslate exist, then extend to the Java set
   (stone/diorite/granite/tuff/deepslate); decide feature order vs ores
   (Minecraft: pockets can be replaced by ore veins — pockets first,
   ores second). Height mapping needs an explicit decision (§2.2c):
   Minecraft y 0..60 + 64..128 vs our surface/stone distribution.
   **Exact Java parameters are unverified** (§1.4): either pull Mojang's
   worldgen data first (preferred, §6 Q1) or land clearly-labelled
   approximate pockets (Wiki attempt counts/heights, ellipsoid blobs)
   and keep andesite at `-` studied rather than `--` done until
   parameters are sourced. Determinism + chunk-border no-seam tests
   must cover the larger radius.
5. **Crafting + stonecutting milestone** — new owner crate
   (e.g. `zc-crafting`, deps registry+items only) + stonecutter block
   when its turn comes. Andesite's recipe rows to register then:
   shapeless diorite+cobblestone→2 andesite (needs diorite block+item
   first; cobblestone already exists — no quartz, no tag ingredients,
   all concrete items), 2×2→4 polished, slab/stairs/wall shaped
   recipes, and the six stonecutter rows in §1.5 (verify stonecutter
   data against Mojang recipes, not only Wiki). Andesite is a good
   first end-to-end test case for the milestone precisely because its
   renewal recipe is quartz-free and yields 2.
6. **Family wave** — owners `zc-registry` (states), `zc-meshing` +
   `zc-physics` (multi-box shapes), `zc-sim` (placement by clicked
   face/hit position + neighbour state recomputation), `zc-items`
   (6 items). Exact allocation needs: polished_andesite 1 state +
   1 tile (`polished_andesite.png`, both packs) + 1 item;
   andesite_slab 6 states, polished_andesite_slab 6, andesite_stairs
   80, polished_andesite_stairs 80, andesite_wall 324 — **497 states,
   1 extra tile** (slab/stairs/wall reuse the andesite/polished tile on
   all faces), **6 items**. Blocked on: connection-shape geometry
   (stairs corner shapes, wall low/tall/up), waterlogging state
   convention, placement context (facing/half from click), and
   state-key encoding for save (keys must encode properties until save
   v2, per leaves/log findings). Do not hand-write 497 rows: generated
   state tables or a family-state generator in the registry is a
   prerequisite, same conclusion as leaves (28) and planks (~416).
   The three pocket-rock families are identical in shape (497 states
   each), so the generator should be parameterised by base block from
   the start.
7. **Minor consumers when their systems land**: map color → maps,
   sound group → audio, suffocation → entities/sim head-in-opaque
   check, mason trade → trading, copper/netherite pickaxes → items
   tool ladder. No andesite work in any of them beyond the data row.

### Tests to add (exact assertions)

- Registry: andesite def equals §1.2 (hardness 1.5, blast 6.0, opacity
  15, emission 0, map_color 11, tier Wood, requires tool, drop
  `zc:andesite`, sound Stone, push Normal, spawn_surface true);
  exactly 1 state; id == allocated ledger value (append-only guard);
  all pre-existing ids unchanged (stone still 1, snowy grass still 124).
- Items/mining: `break_ticks(andesite, …)` == {hand 150, wooden 23,
  stone 12, iron 8, golden 4, diamond 6}; `can_harvest` false for
  hand/axe/shovel, true for every pickaxe incl. golden;
  `resolve_loot` with wooden pickaxe == `[(andesite_item, 1)]`, by hand
  == `[]`; item max_stack 64, kind Block(ANDESITE).
- Meshing/packs: `tile_for_face(ANDESITE, dir)` == allocated tile for
  all six dirs; `tint_for_face == None`; both pack.toml files resolve
  `andesite` and the PNGs exist at 32×32 / 64×64.
- Terrain: same seed → identical andesite positions across two
  generations (determinism); andesite only replaces the agreed replace
  set (never air, water, bedrock, or surface blocks); blob count/size
  within the sourced parameter bounds once §6 Q1 is answered;
  chunk-border blob has no seam (generate neighbouring chunks in both
  orders, compare) — this is the test the current ±3 scan would fail.
- Crafting (when step 5 lands): shapeless diorite+cobblestone in any
  grid positions → exactly 2 andesite; 2×2 andesite → 4 polished;
  stonecutter andesite → polished slab ×2 directly (the skip-polished
  row).
- Family (when step 6 lands): state counts 1/6/6/80/80/324, double
  slab loot *(verify: double slab drops 2× slab in Minecraft — confirm
  from loot data at implementation, do not assume)*, wall connection
  states recompute on neighbour change, waterlogged variants retain
  water.

---

## 5. Architecture blockers and redesign proposal

1. **The block itself: no blocker.** Like granite/diorite, andesite is
   pure data on existing engines — Phase-0 schema, items/loot, meshing
   tile table. That is the payoff of the wave-1/2 foundation work:
   every plain opaque cube from here is a ledger-allocation exercise,
   not an engineering project. Andesite is the cheapest of the three
   pocket rocks (map color and props arm clone stone; renewal recipe
   needs no quartz).
2. **Allocation ledger (process blocker, parallel waves).** Parallel
   agents must not each claim the same next state/tile/item id. This
   report claims none. Andesite's needs: **1 state, 1 tile, 1 item**
   (family: +497 states, +1 tile, +6 items). Recommendation stands:
   one ledger recording allocations in implementation order; analysis
   docs state needs, not final ids.
3. **Pocket-blob scale (terrain blocker, shared by 3 rocks).** Our ore
   machinery assumes veins of ≤11 blocks and a ±3 scan; Minecraft
   pocket blobs reach ~864 blocks. Widening the neighbourhood scan
   multiplies per-chunk feature cost, which matters on the owner's
   Ryzen 5 3400G / 16 GB machine. Redesign direction: one shared
   pocket feature with per-rock parameters and a scan radius derived
   from max blob radius, cost measured before/after; do not bolt three
   separate pocket implementations onto `features.rs`. Height-range
   mapping (§2.2c) is part of the same decision.
4. **Connection-shape geometry (family blocker).** Stairs/walls need
   multi-box collision+visuals, neighbour-derived states, and
   family-keyed culling; `BlockShape` + single `non_full_extents` box
   cannot express them, and physics copies meshing's extents by hand.
   Redesign direction already identified in glass/oak_planks reports:
   one shape definition owned by registry (list of boxes per state or
   per family rule), consumed by both meshing and physics, states
   generated not hand-rowed. The three pocket-rock families (497
   states each, identical structure) should ride that engine as
   parameterised data, not precede it with per-rock hacks.
5. **Crafting/stonecutting absence (shared milestone).** Andesite is
   renewable only through crafting, and its whole family is
   recipe-gated. Until `zc-crafting` exists, andesite in Survival is
   mine-only (finite pockets), playable but not parity. Recipe data
   source decision (hand table vs generated from Mojang data) belongs
   to that milestone; andesite's 13 recipe rows (§1.4–1.5) are
   enumerated here so they can be transcribed verbatim.
6. **Worldgen parameter provenance (data blocker).** Wiki attempt
   counts/heights are reported but not edition-scoped, and the
   configured-feature size/distribution/air-exposure values are not in
   our dump. Options: (a) pull Mojang data-generator worldgen JSON
   (configured/placed features) — authoritative, also unblocks every
   future ore/pocket; (b) approximate from Wiki numbers and label it.
   Recommendation (a) before marking andesite `--`; (b) is acceptable
   to get pockets visible in game sooner, with the `--` withheld.
   Either way, do not use Bedrock replace-set/coral numbers as Java
   values.

---

## 6. Open questions for the owner

1. **Generation parameters**: pull Mojang worldgen data now (exact blob
   size/count/height/distribution for all three pocket rocks and every
   later ore), or land approximate pockets from Wiki numbers first and
   source exact values before `--`? (Same question as granite Q1 —
   answer once for all three.)
2. **Height mapping**: Minecraft pockets sit at y 0..60 and 64..128;
   our terrain surface/stone distribution differs. Transcribe literally,
   or remap relative to our sea level/surface so the upper batch
   actually surfaces in our mountains?
3. **Family scope in this wave**: implement andesite +
   polished_andesite (both plain cubes) now and defer slab/stairs/wall
   to the connection-shape engine, or hold the whole family until that
   engine exists? (Recommendation: cubes now — they are free; shapes
   later, shared. Same call as granite/diorite, ideally one decision
   for all three rocks.)
4. **Ore-vs-pocket replacement order**: allow ore veins to replace
   andesite/granite/diorite (Minecraft tag behaviour) from the start,
   or stone-only until tuff/deepslate exist to complete the replace
   set?
5. **Crafting order**: andesite's renewal recipe (diorite+cobblestone→2)
   is the cheapest crafting test case. When crafting lands, is the
   stonecutter in the same milestone or later? Family access differs a
   lot (stonecutter is the efficient path; crafting-only still reaches
   everything).

---

## Estimate

- Andesite block parity (steps 1–3): **one registry row + one item +
  one tile + two PNG copies + tests** — under an hour of implementation,
  zero new architecture, cheapest `--` candidate of the three pocket
  rocks, gated only on terrain parameters (step 4) and crafting
  (step 5) if the owner counts generation/renewal inside `--`.
- Terrain pockets: shared three-rock feature; scan-radius cost
  measurement and parameter sourcing are the real work, not the blob
  placement itself.
- Family (497 states): blocked on connection-shape engine + generated
  state tables; data-only after that, parameterised across all three
  pocket rocks.
- Crafting/stonecutting: shared milestone, 13 andesite recipe rows
  ready to transcribe from §1.4–1.5.
