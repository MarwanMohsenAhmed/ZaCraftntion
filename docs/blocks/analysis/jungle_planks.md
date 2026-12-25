# jungle_planks — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json`, `items.json`, `recipes.json`, local dump — jungle family
rows read directly), Minecraft Wiki (Planks; Map item format colour
table), `docs/blocks/analysis/spruce_planks.md` (format + species
strategy) and `oak_planks.md` (template species), our code at HEAD
`a8f8b39` (Phase-0 `BlockProps`, `zc-items`, survival mining, falling
entity, log family + leaves states, and a first crafting engine all
landed). Headline: jungle_planks is mechanically identical to
oak/spruce planks except map color and texture; every gap is either
"species does not exist here yet" or a shared system. The one new
finding since the spruce report: crafting now exists but hardcodes
`zc:oak_planks` as the ingredient of every generic recipe, so the
`#minecraft:planks` tag gap is no longer hypothetical — adding jungle
planks without fixing it produces a planks species that cannot make a
crafting table, sticks, or wooden tools, which is visibly wrong in
survival the moment a player holds it.

## 1. Minecraft spec

### 1.1 The block itself

| Property | Value |
|---|---|
| States | **1** (no properties; block id 16, state id 18 in 26.1 dump) |
| Hardness | 2.0 |
| Blast resistance | 3.0 |
| Tool | axe (`mineable/axe`); **no correct-tool requirement** — drops itself by hand or anything |
| Break time | hand 60 ticks (3.0 s); wooden axe 30; stone 15; copper 12; iron 10; diamond 8; netherite 7; gold 5 (`ceil(hardness × 30 / speed)`) |
| Drops | 1× jungle_planks item (stack 64); explosion drop decay per JE rules |
| Opacity / light | opaque, filterLight 15, emission 0; suffocates, valid mob-spawn surface, redstone conductor like any opaque cube |
| Collision/selection | full cube |
| Flammability | **ignite odds 5, burn odds 20**; catches fire from lava (overworld species; crimson/warped are the non-flammable exception) |
| Fuel (item) | **300 ticks** (15 s = 1.5 smelts); family: slab 150, stairs/fence/gate/trapdoor/plate 300, door/sign 200, button 100, boat 1200 |
| Map color | **10 DIRT** (verified: Wiki map colour table lists Jungle Planks under 10 DIRT, `#976d4d`; oak is 13 WOOD, spruce 34 PODZOL — third distinct value in three species, so map color is per-species data, never a planks constant. Note jungle *log side* is 34 PODZOL while log top/planks are 10 — map color is per-state for logs, per-species for planks) |
| Sound group | wood |
| Note block instrument | bass |
| Friction | 0.6 (default) |
| Piston | push reaction NORMAL |
| Tags | `#minecraft:planks` (block + item), `mineable/axe` |
| Renewable | yes (jungle trees: small jungle trees and 2×2 mega jungle trees from 4 saplings, the tallest overworld trees, with branches and cocoa pods on trunks; jungle/sparse jungle/bamboo jungle biomes) |
| Worldgen | jungle trees via logs; planks themselves in some shipwreck variants (flagged §6 — not dump-verified); never terrain |

### 1.2 Crafting

- **1 jungle_log / jungle_wood / stripped_jungle_log /
  stripped_jungle_wood → 4 jungle_planks**, shapeless, 2×2 grid OK.
  (Local minecraft-data `recipes.json` lists only the jungle_log
  variant — item 137 → 4× item 39 — same dump limitation as spruce;
  Wiki confirms all four matching log/wood forms. Flagged, §6.)
- Species-specific recipes (exact, same shapes as oak/spruce): slab
  3→6; stairs 6→4; fence 4 planks + 2 stick →3; fence gate 2 + 4
  stick →1; door 6→3; trapdoor 6→2; pressure plate 2→1; button 1→1
  shapeless; sign 6 + 1 stick →3; hanging sign 6 stripped log + 2
  chain →6; boat 5→1; chest boat = boat + chest.
- **Tag recipes**: jungle planks satisfy `#minecraft:planks`
  everywhere oak does — crafting table (4), chest (8), stick (2→4),
  wooden tools, bed, bookshelf, barrel, beehive, jukebox, note block,
  piston (3), shield, loom, cartography/fletching tables, grindstone,
  chiseled bookshelf, tripwire hook, bowl. **Mixing species is legal
  in Minecraft**: a crafting table from 2 oak + 2 jungle planks
  works, because each grid slot independently matches the tag. This
  matters for our recipe model (§2, gap 3).

### 1.3 The jungle family (26.1 state counts verified in dump)

| Block | States | Hard/Blast | Notes |
|---|---|---|---|
| jungle_slab | 6 (type × waterlogged) | 2 / 3 | double merges, opaque; single filterLight 0 |
| jungle_stairs | 80 (facing × half × shape × waterlogged) | 2 / 3 | shape neighbour-derived |
| jungle_fence | 32 (4 connect bools × waterlogged) | 2 / 3 | collision 1.5 high |
| jungle_fence_gate | 32 (facing × in_wall × open × powered) | 2 / 3 | redstone + hand open |
| jungle_door | 64 (facing × half × hinge × open × powered) | 3 / 3 | two-block, hand-openable |
| jungle_trapdoor | 64 (facing × half × open × powered × waterlogged) | 3 / 3 | climbable over ladder |
| jungle_pressure_plate | 2 (powered) | 0.5 / 0.5 | any entity incl. items/arrows |
| jungle_button | 24 (face × facing × powered) | 0.5 / 0.5 | wooden pulse 30 ticks |
| jungle_sign / wall / hanging / wall hanging | 32 / 8 / 64 / 8 | 1 / 1 | block-entity text; sign item stacks 16 |
| jungle_shelf | 64 (facing × powered × side_chain × waterlogged) | 2 / 3 | new in 26.1; recipe/behaviour not verified here — own report later |
| jungle_boat / chest boat | entity + item, stack 1 | — | not blocks |

Family total excl. shelf/boats: **416 states**, identical to
oak/spruce (dump-verified per block above). All axe-mineable,
flammable 5/20 (verify per block in own reports), map color 10,
bass instrument. Jungle-specific neighbours outside the planks
family: jungle_log/wood/stripped forms (3 axis states each, hardness
2, blast 2), jungle_leaves (28 states, same model as oak), jungle
sapling (2 stage states), cocoa (grows on jungle log sides — a
jungle-log interaction, not planks).

## 2. ZaCraftntion today

- **Jungle does not exist at all**: no registry row, no item, no
  tile, no pack entry, no jungle log/leaves/sapling (grep for
  `jungle` across `crates/` is empty), terrain grows oak only
  (`zc-terrain/src/features.rs` oak canopy; `Biome` enum is
  Ocean/Plains/Forest/Desert/RockyHills — no jungle biome). Even with
  a planks row added, survival has no source for it until jungle
  trees or crafting-from-jungle-log exist.
- The oak template it would clone is complete for the row itself:
  `opaque_cube("zc:oak_planks", 2.0, Axe)` + `apply_minecraft_props`
  arm (blast 3, map 13, wood sound, ignite/burn 5/20, drop self,
  spawn surface) in `zc-registry/src/builtin.rs`; item
  `fuel_block("zc:oak_planks", …, 300)` in `zc-items`; mining/loot
  via `break_ticks`/`resolve_loot` (hand 60 ticks, self-drop —
  formula already species-agnostic); tile 12, Faithful 32x/64x
  `oak_planks.png` in both packs. Registry is at 168 builtin states,
  tiles at 47/64 (`BUILTIN_TILE_COUNT`, u64 tint-mask cap).
- **Crafting landed since the spruce report** (`zc-items` `RECIPES` +
  `Inventory::craft_first`, viewer one-key crafting) — but every
  generic recipe hardcodes the ingredient key `"zc:oak_planks"`:
  crafting table (4), stick (2), oak slab (3), wooden
  pickaxe/axe/shovel/hoe. The `Recipe.any_of` mechanism exists
  (alternative single-ingredient groups, used for oak log forms →
  planks) and its doc comment already names `#minecraft:planks` as
  the intended use, but no recipe uses it for planks yet. Two limits
  of `any_of` as written: (a) it requires the full `count` from
  **one** key, so mixed-species tag crafting (2 oak + 2 jungle)
  cannot be expressed; (b) `craft_first` is priority-ordered
  one-key crafting with no grid, so "which species got consumed" is
  a policy decision the engine must make explicitly.
- Faithful source tiles exist locally and unbundled:
  `~/workspace/faithful-ref/{f32,f64}/assets/minecraft/textures/block/jungle_planks.png`
  (plus jungle log/leaves/door top+bottom/trapdoor/sign/hanging
  sign/sapling/shelf in both resolutions). Bundling must follow
  Faithful License v4 hygiene: only needed tiles, credit + license
  copy already in each pack, document in `pack.toml`.
- Shared systems still absent (same as oak/spruce): fire spread
  (odds fields exist, no engine), furnace (fuel_ticks field exists
  on item, no consumer), shape/connection family engine,
  waterlogging, note-block instrument field (no `instrument` in
  `BlockProps`), explosion drop decay, tag system proper.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Species existence | row + item + texture | nothing jungle anywhere | **High** for this block; trivial data once allocated |
| 2 | Survival source | jungle/mega-jungle trees → log → 4 planks | oak-only terrain, no jungle biome/log | **High** — row alone is creative-only |
| 3 | `#planks` tag in crafting | any species, mixed species per slot | crafting exists but hardcodes `zc:oak_planks`; `any_of` can't express mixed-species counts | **High, shared** — jungle planks would be unusable for table/sticks/tools |
| 4 | Log→planks recipe | 4 log forms → 4 jungle planks | recipe engine + `any_of` ready; no jungle log items to feed it | Medium — data once jungle_log exists |
| 5 | Mining/drops | hand 60 ticks self-drop, axe faster | engine done, no jungle row to feed it | Low — data entry |
| 6 | Flammability/fuel | 5/20, catches from lava; fuel 300 | fields exist, no fire/furnace engine | Medium, shared |
| 7 | Family shapes | 416 states (+64 shelf) | oak slab 2 states only; no shape engine | Medium, shared (oak §4.2) |
| 8 | Map color / instrument | **10 DIRT** / bass | map_color field exists; no instrument field | Low — but 10 ≠ oak 13 ≠ spruce 34 proves per-species data |
| 9 | Species duplication risk | 13 plank species, data-driven in MC | oak hand-written arms in registry/items/meshing/packs/recipes | **High architectural** — spruce §4.1, now with a 5th touchpoint (recipes) |

## 4. Parity plan

### 4.1 Species strategy (unchanged from spruce §4.1, one addition)

Do not hand-clone oak a third/fourth time. One const species
descriptor table in `zc-registry` (species key, map_color —
oak 13 / spruce 34 / jungle 10 is the proof this must be data,
flammability, fuel ticks, log/leaves/planks keys, tile names;
bamboo/nether irregulars as descriptor fields), generating
row/item/tile/recipe entries into the existing static tables,
preserving `&'static str` keys and append-only ids. Jungle adds
nothing new to that design except urgency: recipes are now a fifth
hand-written touchpoint, and every species added before the
descriptor lands is another set of recipe arms to migrate.

### 4.2 Fix the `#planks` ingredient before/with the jungle row (shared, S–M)

1. Introduce a `PLANKS` key list (all planks species items) in
   `zc-items`, generated from the species descriptor (§4.1) or
   hand-listed until it lands.
2. Convert generic recipes (crafting table, stick, wooden tools,
   and future chest/piston/etc.) from `ingredients: [("zc:oak_planks", n)]`
   to a tag ingredient. `any_of: &[(PLANKS, n)]` covers
   single-species payment today; **mixed-species payment needs
   `craft_first` to sum across the group** and consume greedily
   (deterministic order — e.g. descriptor order, or largest stack
   first; owner-visible behaviour, pick one and test it). Recommend
   implementing the summed-group consumption now: it is a small
   change to the plan-resolution loop in `craft_first`, and without
   it "2 oak + 2 jungle ≠ crafting table" is a parity bug a player
   will hit in the first mixed forest.
3. Species-specific recipes (jungle slab/stairs/… when family lands)
   keep exact-key ingredients — jungle slab must reject oak planks.
4. Recipe priority: with multiple species present, `craft_first`
   order decides what one-key crafting produces (e.g. jungle log in
   inventory must not silently become oak planks — log→planks
   recipes are per-species results, so each species needs its own
   recipe row generated from the descriptor, ordered before generic
   consumers of planks).

### 4.3 Jungle planks itself — S, data entry once ids are allocated

1. Registry: 1 state, `opaque_cube` hardness 2 axe; props blast 3,
   map_color **10**, sound Wood, ignite/burn 5/20, drop
   `zc:jungle_planks`, requires_correct_tool false, spawn_surface
   true, friction/push defaults. (Warning from coarse_dirt report:
   a bare row silently inherits blast 0 / map 0 / Stone sound —
   the props arm/descriptor entry is mandatory, not optional.)
2. Item: `fuel_block` 300 ticks, stack 64, places the state.
3. Meshing/packs: 1 tile, all faces; bundle Faithful
   `jungle_planks.png` into faithful-32x and faithful-64x with
   pack.toml entries (license hygiene as oak). Tile is pre-coloured,
   no tint.
4. Tag membership: add `zc:jungle_planks` to the `PLANKS` list
   (§4.2) in the same change — shipping the row without it repeats
   gap 3.
5. No behaviour code. Mining, loot, blast, piston, spawn all
   consume existing data paths.

### 4.4 Allocation needs (claiming NO ids — main agent ledger assigns)

- 1 block state id (planks), 1 tile id, 1 item id for this block.
  Current headroom: states 168 builtin, tiles 47/64.
- Family later: 416 state ids (480 with shelf), ~11 item ids
  (slab/stairs/fence/gate/door/trapdoor/plate/button/sign/hanging
  sign/boat; chest boat +1), tiles at least planks (shared
  slab/stairs/fence/gate/plate/button), door bottom, door top,
  trapdoor, sign, hanging sign, shelf variants — exact tile count
  depends on shape-engine UV design; atlas must grow past 64 +
  widen tint mask before the family wave, not during it. Three
  planks species (spruce/birch/jungle) at 1 tile each fit in the
  remaining 17; their families do not.
- Jungle log/leaves/sapling are separate blocks/reports; planks
  parity (`--`) arguably needs the log→planks recipe, which needs
  jungle_log to exist. Sequence planks row with or after jungle_log,
  and the `PLANKS` tag fix (§4.2) with whichever species lands first.

### 4.5 Tests (exact assertions, when implemented)

- Row: hardness 2, blast 3, map **10**, ignite/burn (5,20), drop
  self, tool axe, requires_correct_tool false — and a descriptor
  test asserting oak/spruce/jungle rows differ **only** in
  key/map_color/tile.
- Mining: hand 60 ticks drops 1; wooden axe 30; diamond axe 8.
- Crafting: each of jungle_log, jungle_wood, stripped_jungle_log,
  stripped_jungle_wood → 4 jungle_planks shapeless; crafting table
  accepts 4 jungle planks, accepts **2 oak + 2 jungle** (mixed tag),
  rejects jungle_log; stick from 2 jungle planks; jungle slab
  recipe (when family lands) rejects oak planks; one-key
  `craft_first` with only jungle logs produces jungle planks, never
  oak.
- Fuel (when furnace lands): 1 jungle planks = 300 ticks = 1.5
  smelts.
- Texture: both packs resolve jungle_planks tile, not `missing`.

## 5. Architecture blockers

- **B1 (decision, shared with spruce): species descriptor vs
  hand-cloning** (§4.1). Jungle is species #4 counting oak; the
  descriptor decision is now overdue rather than early — but still
  cheap, since only oak rows exist in code to migrate.
- **B2 (new, concrete): tag ingredients in the landed crafting
  engine** (§4.2). Not a blocker for the jungle row, but a blocker
  for its `--`: planks that cannot craft a table/sticks/tools are
  not "implemented like Minecraft" in any sense a player can feel.
  Mixed-species consumption policy needs an explicit choice.
- **B3 (shared, from oak): fire engine, furnace, connection-shape/
  waterlogging engine, atlas growth past 64 + tint-mask widening.**
  Jungle planks row itself is blocked by none of these; its family
  and fuel/flammability consumers are.
- **B4 (worldgen): no jungle biome/trees.** Renewable-source parity
  needs biome + jungle tree generation (small + 2×2 mega with
  branches; cocoa is a further jungle-log system). This is heavier
  than spruce/taiga: mega jungle trees are the largest tree
  generator in the overworld set. Planks can ship
  creative/crafting-first if owner accepts source lag, but then
  `--` criteria must say so explicitly.

## 6. Open questions for owner

1. Species strategy: descriptor-generated rows now (recommended,
   spruce §4.1), or hand-clone and refactor later — knowing recipes
   are now a fifth touchpoint per species?
2. Mixed-species tag crafting: implement summed-group consumption
   in `craft_first` now (recommended), or ship single-species
   `any_of` and accept "2 oak + 2 jungle ≠ table" until grid UI?
   If summed: consumption order — descriptor order or largest
   stack first?
3. Scope: jungle planks row+item+texture+tag only, or pull
   jungle_log forward with it so the recipe chain is testable
   end-to-end (same question as spruce; answer once for all species)?
4. Shelf (26.1, 64 states): in family scope or deferred until its
   behaviour is verified? (Recommend defer.)
5. Jungle worldgen (biome + mega trees) timing vs crafting: which
   source path makes jungle survival-real first, given mega-tree
   generation is the heaviest tree work in the set?

## Uncertainty flags

- minecraft-data recipes dump lists only jungle_log→planks; the
  wood/stripped variants are Wiki-sourced, not dump-verified.
- Map color 10 DIRT is Wiki-table-verified (multiple mirrors of the
  map colour table agree; jungle log side 34 vs top/planks 10
  distinction noted). Not verified against a Mojang data-generator
  report, which the local dump does not include.
- Shipwreck jungle-planks usage is from memory of structure
  palettes, not verified in dump/Wiki for this report.
- Family flammability 5/20 assumed uniform for jungle variants;
  verify per block (sign/button/plate especially) in their reports.
- Jungle shelf recipe/behaviour unverified.
- Explosion drop decay and lava-ignition exact mechanics belong to
  fire/explosion reports, not re-derived here.
- Break-time table uses the standard `ceil(hardness × 30 / speed)`
  formula already implemented in `zc-items`; copper/netherite axe
  speeds (5/9) are documented in the crate but those tools are not
  builtin items yet.

## Size estimate

Planks itself: **S** (1 state + 1 item + 1 tile + 1 tag-list entry,
zero behaviour code). `PLANKS` tag conversion of generic recipes:
**S** single-species via existing `any_of`, **S–M** with
mixed-species summed consumption. Species descriptor refactor:
**M shared**, pays for all 13 species. Family: **L shared** shape
engine (oak §4.2), then per-species data. Jungle biome + mega-tree
worldgen: **L**, separate terrain work, not required for the row.
