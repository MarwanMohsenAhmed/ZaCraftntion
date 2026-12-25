# spruce_planks — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json`, `items.json`, `recipes.json`, local dump), Minecraft Wiki
(Planks), `docs/blocks/analysis/oak_planks.md` (the template species),
our code at HEAD `bee8f4a`+ (Phase-0 `BlockProps`, `zc-items`, survival
mining all landed since the oak report). Headline: spruce_planks is
mechanically identical to oak_planks except map color and texture; every
gap is either "species does not exist here yet" or a shared system
(crafting, fire, furnace, shape family). It is therefore the test case
for the wood-species strategy: if adding spruce means copy-pasting oak
match arms in four crates, the next ten species will be unmaintainable.

## 1. Minecraft spec

### 1.1 The block itself

| Property | Value |
|---|---|
| States | **1** (no properties; block id 14, state id 16 in 26.1) |
| Hardness | 2.0 |
| Blast resistance | 3.0 |
| Tool | axe (`mineable/axe`); **no correct-tool requirement** — drops itself by hand or anything |
| Break time | hand 60 ticks (3.0 s); wooden axe 30; stone 15; copper 12; iron 10; diamond 8; netherite 7; gold 5 (`ceil(hardness × 30 / speed)`) |
| Drops | 1× spruce_planks item (stack 64); explosion drop decay per JE rules |
| Opacity / light | opaque, filterLight 15, emission 0; suffocates, valid mob-spawn surface, redstone conductor like any opaque cube |
| Collision/selection | full cube |
| Flammability | **ignite odds 5, burn odds 20**; catches fire from lava (overworld species; crimson/warped are the non-flammable exception) |
| Fuel (item) | **300 ticks** (15 s = 1.5 smelts); family: slab 150, stairs/fence/gate/trapdoor/plate 300, door/sign 200, button 100, boat 1200 |
| Map color | **34 PODZOL** (oak is 13 WOOD — the one numeric species difference in the row) |
| Sound group | wood |
| Note block instrument | bass |
| Friction | 0.6 (default) |
| Piston | push reaction NORMAL |
| Tags | `#minecraft:planks` (block + item), `mineable/axe` |
| Renewable | yes (spruce trees, taiga/snowy taiga/old-growth taiga; 2×2 mega spruce from 4 saplings) |
| Worldgen | taiga/snowy village buildings etc.; never terrain |

### 1.2 Crafting

- **1 spruce_log / spruce_wood / stripped_spruce_log / stripped_spruce_wood
  → 4 spruce_planks**, shapeless, 2×2 grid OK. (The local minecraft-data
  `recipes.json` only lists the spruce_log variant — dump limitation;
  Wiki confirms all four matching log/wood forms. Flagged, §6.)
- Species-specific recipes (exact, same shapes as oak): slab 3→6;
  stairs 6→4; fence 4 planks + 2 stick →3; fence gate 2 + 4 stick →1;
  door 6→3; trapdoor 6→2; pressure plate 2→1; button 1→1 shapeless;
  sign 6 + 1 stick →3; hanging sign 6 stripped log + 2 chain →6;
  boat 5→1; chest boat = boat + chest.
- **Tag recipes**: spruce planks satisfy `#minecraft:planks` everywhere
  oak does — crafting table (4), chest (8), stick (2→4), wooden tools,
  bed, bookshelf, barrel, beehive, jukebox, note block, piston (3),
  shield, loom, cartography/fletching tables, grindstone, chiseled
  bookshelf, tripwire hook, bowl. Tag ingredients are a crafting-engine
  requirement (oak report §1.2); spruce adds no new recipe *shapes*, it
  only proves the tag must resolve across species.

### 1.3 The spruce family (26.1 state counts verified in dump)

| Block | States | Hard/Blast | Notes |
|---|---|---|---|
| spruce_slab | 6 (type × waterlogged) | 2 / 3 | double merges, opaque; single filterLight 0 |
| spruce_stairs | 80 (facing × half × shape × waterlogged) | 2 / 3 | shape neighbour-derived |
| spruce_fence | 32 (4 connect bools × waterlogged) | 2 / 3 | collision 1.5 high |
| spruce_fence_gate | 32 (facing × in_wall × open × powered) | 2 / 3 | redstone + hand open |
| spruce_door | 64 (facing × half × hinge × open × powered) | 3 / 3 | two-block, hand-openable |
| spruce_trapdoor | 64 (facing × half × open × powered × waterlogged) | 3 / 3 | climbable over ladder |
| spruce_pressure_plate | 2 (powered) | 0.5 / 0.5 | any entity incl. items/arrows |
| spruce_button | 24 (face × facing × powered) | 0.5 / 0.5 | wooden pulse 30 ticks |
| spruce_sign / wall / hanging / wall hanging | 32 / 8 / 64 / 8 | 1 / 1 | block-entity text; sign item stacks 16 |
| spruce_shelf | 64 (facing × powered × side_chain × waterlogged) | 2 / 3 | new in 26.1; recipe/behaviour not verified here — own report later |
| spruce_boat / chest boat | entity + item, stack 1 | — | not blocks |

Family total excl. shelf/boats: **416 states**, identical to oak.
All axe-mineable, flammable 5/20 (verify per block in own reports),
map color 34, bass instrument.

## 2. ZaCraftntion today

- **Spruce does not exist at all**: no registry row, no item, no tile, no
  pack entry, no spruce log/leaves/sapling, terrain grows oak only
  (`zc-terrain/src/features.rs` oak canopy; no taiga biome). Even with a
  planks row added, survival has no source for it until spruce trees or
  crafting-from-log exist.
- The oak template it would clone is now complete for the row itself:
  `opaque_cube("zc:oak_planks", 2.0, Axe)` + `apply_minecraft_props`
  arm (blast 3, map 13, wood sound, ignite/burn 5/20, drop self,
  spawn surface) in `zc-registry/src/builtin.rs`; item
  `fuel_block("zc:oak_planks", …, 300)` in `zc-items`; mining/loot via
  `break_ticks`/`resolve_loot` (hand 60 ticks, self-drop — formula
  already species-agnostic); tile 12, Faithful 32x/64x `oak_planks.png`
  in both packs.
- Faithful source tiles exist locally and unbundled:
  `~/workspace/faithful-ref/{f32,f64}/…/block/spruce_planks.png` (plus
  spruce log/leaves/door/trapdoor/sign/shelf). Bundling must follow
  Faithful License v4 hygiene: only needed tiles, credit + license copy
  already in each pack, document in `pack.toml`.
- Shared systems still absent (same as oak): crafting/recipes/tags,
  fire spread (odds fields exist, no engine), furnace (fuel_ticks field
  exists on item, no consumer), shape/connection family engine,
  waterlogging, note-block instrument field (no `instrument` in
  `BlockProps`), explosion drop decay.
- Atlas: 42/64 tiles used, `untinted_tile_mask` u64 cap — spruce planks
  needs 1 tile; the full family (door top/bottom, trapdoor, sign…) does
  not fit the remaining 22 alongside other waves.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Species existence | row + item + texture | nothing spruce anywhere | **High** for this block; trivial data once allocated |
| 2 | Survival source | spruce trees (taiga) → log → 4 planks | oak-only terrain, no crafting | **High** — row alone is creative-only |
| 3 | Crafting + `#planks` tag | log/wood/stripped → 4; tag accepted in ~20 generic recipes | no crafting engine | High, shared (oak §4.3) |
| 4 | Mining/drops | hand 60 ticks self-drop, axe faster | engine done, no spruce row to feed it | Low — data entry |
| 5 | Flammability/fuel | 5/20, catches from lava; fuel 300 | fields exist, no fire/furnace engine | Medium, shared |
| 6 | Family shapes | 416 states (+64 shelf) | oak slab 2 states only; no shape engine | Medium, shared (oak §4.2) |
| 7 | Map color / instrument | 34 PODZOL / bass | map_color field exists; no instrument field | Low |
| 8 | Species duplication risk | 13 plank species, data-driven in MC | oak is hand-written arms in registry/items/meshing/packs | **High architectural** — see §4.1 |

## 4. Parity plan

### 4.1 Species strategy: data-driven rows, not per-species code (decision needed before implementation)

Oak is currently four hand-written touchpoints: a `BUILTIN_DEFS` row, an
`apply_minecraft_props` match arm, an `ITEMS` entry, a `tile_for_face`
arm + pack.toml lines. Cloning that ×13 species ×~15 family blocks is
~800 hand arms and guarantees drift (oak map 13 vs spruce 34 is exactly
the kind of field a clone forgets). Recommendation:

- One const species descriptor table (in `zc-registry`): species key,
  map_color, flammability (5/20 overworld, 0/0 nether), fuel ticks
  (300 / 0 nether), log/leaves/planks keys, tile names. Bamboo is the
  known irregular (planks from block of bamboo, mosaic variant) — the
  descriptor needs an escape hatch field, not a special-case branch
  scattered through crates.
- Row/item/tile generation from the descriptor via `const fn` builders
  feeding the existing static tables. This preserves `&'static str`
  keys and append-only ids; do **not** move to runtime-owned keys just
  for species. Generated tables were already the PHASE0 direction for
  the 416-state families; planks species are the smallest place to
  prove the pattern before stairs/fence generation depends on it.
- `apply_minecraft_props` match arms keyed by string should shrink to
  descriptor lookups for all wood rows; species exceptions (nether
  non-flammable, bamboo source) live as descriptor data.
- Recipes likewise generated: per-species log→planks + family recipes
  from descriptor, generic recipes referencing the `#planks` tag set
  built from the same table. One table, four consumers
  (registry/items/meshing+packs/recipes) — that is the parity guarantee.

Cheaper alternative if owner prefers speed now: hand-clone oak for
spruce only, refactor when species #3 (birch) arrives. Cost: birch wave
then pays the refactor plus two species of migration. Recommend doing
the descriptor with spruce, while only oak exists to migrate.

### 4.2 Spruce planks itself — S, data entry once ids are allocated

1. Registry: 1 state, `opaque_cube` hardness 2 axe; props blast 3,
   map_color **34**, sound Wood, ignite/burn 5/20, drop
   `zc:spruce_planks`, requires_correct_tool false, spawn_surface true,
   friction/push defaults.
2. Item: `fuel_block` 300 ticks, stack 64, places the state.
3. Meshing/packs: 1 tile, all faces; bundle Faithful
   `spruce_planks.png` into faithful-32x and faithful-64x with
   pack.toml entries (license hygiene as oak).
4. Tag membership `#planks` recorded wherever tags land (no tag system
   exists yet — descriptor table in §4.1 is its natural home).
5. No behaviour code. Mining, loot, blast, piston, spawn all consume
   existing data paths.

### 4.3 Allocation needs (claiming NO ids — main agent ledger assigns)

- 1 block state id (planks), 1 tile id, 1 item id for this block.
- Family later: 416 state ids (480 with shelf), ~11 item ids
  (slab/stairs/fence/gate/door/trapdoor/plate/button/sign/hanging
  sign/boat; chest boat +1), tiles at least planks(shared slab/stairs/
  fence/gate/plate/button), door bottom, door top, trapdoor, sign,
  hanging sign, shelf variants — exact tile count depends on shape
  engine UV design; atlas must grow past 64 + widen tint mask before
  the family wave, not during it.
- Spruce log/leaves/sapling are separate blocks/reports; planks parity
  (`--`) arguably needs the log→planks recipe, which needs spruce_log
  to exist. Sequence planks row with or after spruce_log.

### 4.4 Tests (exact assertions, when implemented)

- Row: hardness 2, blast 3, map 34, ignite/burn (5,20), drop self,
  tool axe, requires_correct_tool false — and a descriptor-table test
  asserting oak/spruce differ **only** in key/map_color/tile.
- Mining: hand 60 ticks drops 1; wooden axe 30; diamond axe 8.
- Recipe (when crafting lands): each of spruce_log, spruce_wood,
  stripped_spruce_log, stripped_spruce_wood → 4 spruce_planks
  shapeless; crafting_table accepts spruce planks via `#planks` and
  rejects spruce_log; spruce slab recipe rejects oak planks
  (species-specific).
- Fuel (when furnace lands): 1 spruce planks = 300 ticks = 1.5 smelts.
- Texture: both packs resolve spruce_planks tile, not `missing`.

## 5. Architecture blockers

- **B1 (decision, this block): species generation vs hand-cloning**
  (§4.1). Not a code impossibility — a fork that gets 13× more
  expensive if taken wrong. Spruce is the cheapest point to decide.
- **B2 (shared, from oak): crafting + tag ingredients, fire engine,
  furnace, connection-shape/waterlogging engine, atlas growth.**
  Spruce planks row itself is blocked by none of these; its `--`
  (obtainable + usable like MC) is blocked by crafting + spruce_log.
- **B3 (worldgen): no taiga/spruce trees.** Renewable-source parity
  needs biome + spruce tree generation (incl. 2×2 mega). Separate
  terrain work; planks can ship creative/crafting-first if owner
  accepts source lag, but then `--` criteria must say so explicitly.

## 6. Open questions for owner

1. Species strategy: descriptor-generated rows now (recommended), or
   hand-clone spruce and refactor at birch?
2. Scope: spruce planks row+item+texture only, or pull spruce_log
   forward with it so the recipe chain is testable end-to-end?
3. Shelf (26.1, 64 states): in family scope or deferred until its
   behaviour is verified? (Recommend defer; flagging uncertainty —
   recipe and powered behaviour not checked in this report.)
4. Taiga/spruce worldgen timing vs crafting: which source path makes
   spruce survival-real first?

## Uncertainty flags

- minecraft-data recipes dump lists only spruce_log→planks; the
  wood/stripped variants are Wiki-sourced, not dump-verified.
- Family flammability 5/20 assumed uniform for spruce variants;
  verify per block (sign/button/plate especially) in their reports.
- Spruce shelf recipe/behaviour unverified.
- Explosion drop decay and lava-ignition exact mechanics belong to
  fire/explosion reports, not re-derived here.

## Size estimate

Planks itself: **S** (1 state + 1 item + 1 tile, zero behaviour code).
Species descriptor refactor: **M shared**, pays for all 13 species.
Family: **L shared** shape engine (oak §4.2), then per-species data.
