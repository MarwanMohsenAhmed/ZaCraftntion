# acacia_planks — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json`, `items.json`, `recipes.json`, local dump), Minecraft Wiki
(Planks / Log map-color table), `docs/blocks/analysis/spruce_planks.md`
and `oak_planks.md` (template species), our code at HEAD `a8f8b39`
(Phase-0 `BlockProps`, `zc-items`, survival mining, falling-block entity,
oak log family + strip, leaves states/decay, and a first crafting engine
all landed since the oak report). Headline: acacia_planks is mechanically
identical to oak/spruce planks except map color and texture; every gap is
either "species does not exist here yet" or a shared system (tag
ingredients, fire, furnace, shape family, savanna worldgen). It is the
fourth plank species in list order (oak done as template, spruce/birch/
jungle studied in this wave), so it is further evidence for the
species-descriptor decision in the spruce report §4.1 — by acacia, hand
cloning would mean a fourth copy of the same arms.

## 1. Minecraft spec

### 1.1 The block itself

| Property | Value |
|---|---|
| States | **1** (no properties; block id 17, state id 19 in 26.1 dump) |
| Hardness | 2.0 |
| Blast resistance | 3.0 |
| Tool | axe (`mineable/axe`); **no correct-tool requirement** — drops itself by hand or anything |
| Break time | hand 60 ticks (3.0 s); wooden axe 30; stone 15; copper 12; iron 10; diamond 8; netherite 7; gold 5 (`ceil(hardness × 30 / speed)`) |
| Drops | 1× acacia_planks item (stack 64, item id 40 in 26.1); explosion drop decay per JE rules |
| Opacity / light | opaque, filterLight 15, emission 0; suffocates, valid mob-spawn surface, redstone conductor like any opaque cube |
| Collision/selection | full cube |
| Flammability | **ignite odds 5, burn odds 20**; catches fire from lava (overworld species; crimson/warped are the non-flammable exception). Note the log itself does *not* catch from lava in JE — planks do |
| Fuel (item) | **300 ticks** (15 s = 1.5 smelts); family: slab 150, stairs/fence/gate/trapdoor/plate 300, door/sign 200, button 100, boat 1200 |
| Map color | **15 COLOR_ORANGE** (verified: Wiki planks/log tables list acacia as `15 COLOR_ORANGE`; oak is 13 WOOD, spruce 34 PODZOL — this is the one numeric species difference in the row, and the easiest field for a hand clone to get wrong, since acacia *log sides* are 11 STONE grey bark while planks/end grain are orange) |
| Sound group | wood |
| Note block instrument | bass |
| Friction | 0.6 (default) |
| Piston | push reaction NORMAL |
| Tags | `#minecraft:planks` (block + item), `mineable/axe` |
| Renewable | yes (acacia trees in savanna / savanna plateau / windswept savanna; flat-topped, leaning trunks — tree shape is not oak-shaped, see §5 B3) |
| Worldgen | savanna village buildings (planks, stairs, fences); never terrain |

### 1.2 Crafting

- **1 acacia_log / acacia_wood / stripped_acacia_log /
  stripped_acacia_wood → 4 acacia_planks**, shapeless, 2×2 grid OK.
  (Local minecraft-data `recipes.json` lists only the acacia_log variant
  — same dump limitation flagged for spruce; Wiki confirms all four
  matching log/wood forms. Flagged, §6.)
- Species-specific recipes (exact, same shapes as oak): slab 3→6;
  stairs 6→4; fence 4 planks + 2 stick →3; fence gate 2 + 4 stick →1;
  door 6→3; trapdoor 6→2; pressure plate 2→1; button 1→1 shapeless;
  sign 6 + 1 stick →3; hanging sign 6 stripped log + 2 chain →6;
  boat 5→1; chest boat = boat + chest.
- **Tag recipes**: acacia planks satisfy `#minecraft:planks` everywhere
  oak does — crafting table (4), chest (8), stick (2→4), wooden tools,
  bed, bookshelf, barrel, beehive, jukebox, note block, piston (3),
  shield, loom, cartography/fletching tables, grindstone, chiseled
  bookshelf, tripwire hook, bowl. Crucially, tag slots may **mix
  species** in one craft (2 oak + 2 acacia = crafting table). Also used
  to repair wooden-tier tools in an anvil (no anvil here yet).
- Acacia adds no new recipe *shapes*; it only widens the `#planks` set
  and the log→planks source set. Both must be data, not new match arms.

### 1.3 The acacia family (26.1 state counts verified in dump)

| Block | States | Hard/Blast | Notes |
|---|---|---|---|
| acacia_slab | 6 (type × waterlogged) | 2 / 3 | double merges, opaque; single filterLight 0 |
| acacia_stairs | 80 (facing × half × shape × waterlogged) | 2 / 3 | shape neighbour-derived |
| acacia_fence | 32 (4 connect bools × waterlogged) | 2 / 3 | collision 1.5 high |
| acacia_fence_gate | 32 (facing × in_wall × open × powered) | 2 / 3 | redstone + hand open |
| acacia_door | 64 (facing × half × hinge × open × powered) | 3 / 3 | two-block, hand-openable |
| acacia_trapdoor | 64 (facing × half × open × powered × waterlogged) | 3 / 3 | climbable over ladder |
| acacia_pressure_plate | 2 (powered) | 0.5 / 0.5 | any entity incl. items/arrows |
| acacia_button | 24 (face × facing × powered) | 0.5 / 0.5 | wooden pulse 30 ticks |
| acacia_sign / wall / hanging / wall hanging | 32 / 8 / 64 / 8 | 1 / 1 | block-entity text; sign item stacks 16 |
| acacia_shelf | 64 (facing × powered × side_chain × waterlogged) | 2 / 3 | new in 26.1; recipe/behaviour not verified here — own report later |
| acacia_boat / chest boat | entity + item, stack 1 | — | not blocks |

Family total excl. shelf/boats: **416 states**, identical to oak/spruce.
All axe-mineable, flammable 5/20 (verify per block in own reports),
map color 15, bass instrument. Source-side relatives (separate blocks/
reports): acacia_log / stripped / wood / stripped wood (3 axis states
each, hardness/blast 2/2), acacia_leaves (28 states, 0.2/0.2),
acacia_sapling (2 stage states).

## 2. ZaCraftntion today

- **Acacia does not exist at all**: no registry row, no item, no tile, no
  pack entry, no acacia log/leaves/sapling, no savanna biome; terrain
  grows oak only. Even with a planks row added, survival has no source
  for it until acacia trees or crafting-from-acacia-log exist.
- The oak template it would clone is complete for the row itself:
  `opaque_cube("zc:oak_planks", 2.0, Axe)` + `apply_minecraft_props`
  arm (blast 3, map 13, wood sound, ignite/burn 5/20, drop self,
  spawn surface) in `zc-registry/src/builtin.rs`; item
  `fuel_block("zc:oak_planks", …, 300)` in `zc-items`; mining/loot via
  `break_ticks`/`resolve_loot` (hand 60 ticks, self-drop — formula
  already species-agnostic); tile 12, Faithful 32x/64x `oak_planks.png`
  in both packs.
- **Crafting now exists but is oak-hardcoded** (new since spruce report):
  `zc-items::RECIPES` is a count-based list (no grid shape), with an
  `any_of` group mechanism — currently `LOGS` = the 4 oak log forms →
  4 oak planks. Generic recipes name `zc:oak_planks` exactly (crafting
  table 4, stick 2, wooden tools), so they are *not* `#planks` tag
  recipes yet, and `any_of` requires the full count from a **single**
  key, so mixed-species tag crafts (2 oak + 2 acacia) cannot be
  expressed even by listing species in a group. `craft_first` priority
  (table recipes first) is a viewer one-key-crafting deviation, not MC
  grid semantics.
- Faithful source tiles exist locally and unbundled:
  `~/workspace/faithful-ref/{f32,f64}/…/block/acacia_planks.png` (plus
  acacia log/stripped/leaves/door/trapdoor/sign/shelf). Bundling must
  follow Faithful License v4 hygiene: only needed tiles, credit +
  license copy already in each pack, document in `pack.toml`. Never
  generate/train from Faithful work.
- Shared systems still absent: fire spread (ignite/burn odds fields
  exist in `BlockProps`, no engine consumes them), furnace (fuel_ticks
  field exists on item, no consumer), shape/connection family engine,
  waterlogging, note-block instrument field (no `instrument` in
  `BlockProps`), explosion drop decay, anvil repair.
- Atlas: 47 tiles allocated (0–46, pack header says 46 of 47 used),
  capacity 64, `untinted_tile_mask` u64 cap — acacia planks needs
  1 tile; the full family (door top/bottom, trapdoor, sign…) does not
  fit the remaining ~17 alongside the spruce/birch/jungle waves.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Species existence | row + item + texture | nothing acacia anywhere | **High** for this block; trivial data once allocated |
| 2 | Survival source | savanna acacia trees → log → 4 planks; savanna villages | oak-only terrain, no savanna | **High** — row alone is creative-only |
| 3 | Crafting + `#planks` tag | 4 log forms → 4; tag accepted in ~20 generic recipes, species may mix per slot | engine exists but oak-exact ingredients; `any_of` single-key only, no mixing, no grid shape | High, shared — acacia is where oak-hardcoding breaks visibly |
| 4 | Mining/drops | hand 60 ticks self-drop, axe faster | engine done, no acacia row to feed it | Low — data entry |
| 5 | Flammability/fuel | 5/20, catches from lava; fuel 300 | fields exist, no fire/furnace engine | Medium, shared |
| 6 | Family shapes | 416 states (+64 shelf) | oak slab 2 states only; no shape engine | Medium, shared (oak §4.2) |
| 7 | Map color / instrument | 15 COLOR_ORANGE / bass | map_color field exists; no instrument field | Low — but 15 vs log-side 11 is a clone trap |
| 8 | Species duplication risk | 13 plank species, data-driven in MC | oak hand-written arms in registry/items/meshing/packs/recipes | **High architectural** — see §4.1; acacia would be copy #4 |

## 4. Parity plan

### 4.1 Species strategy: data-driven rows, not per-species code (spruce §4.1, restated because acacia depends on it)

Oak is currently five hand-written touchpoints: a `BUILTIN_DEFS` row, an
`apply_minecraft_props` match arm, an `ITEMS` entry, a `tile_for_face`
arm + pack.toml lines, and `RECIPES`/`LOGS` entries. Cloning that ×13
species ×~15 family blocks guarantees drift (map color 13 oak / 34
spruce / 15 acacia is exactly the field a clone forgets). Recommendation
unchanged from spruce report:

- One const species descriptor table (in `zc-registry`): species key,
  map_color, flammability (5/20 overworld, 0/0 nether), fuel ticks
  (300 / 0 nether), log/leaves/planks keys, tile names. Bamboo is the
  known irregular (planks from block of bamboo, mosaic variant) — the
  descriptor needs an escape-hatch field, not special-case branches
  scattered through crates.
- Row/item/tile/recipe generation from the descriptor via `const fn`
  builders feeding the existing static tables. Preserves `&'static str`
  keys and append-only ids; do **not** move to runtime-owned keys just
  for species.
- Recipes generated likewise: per-species log→planks (any_of the 4
  matching log forms) + family recipes from descriptor; generic recipes
  reference a `#planks` set built from the same table. The recipe engine
  must additionally learn **mixed tag ingredients**: a tag ingredient of
  count N is satisfied by any combination of member items summing to N
  (consume across species), which today's single-key `any_of` cannot do.
  That change belongs to the crafting engine, once, not per species.
- If spruce/birch/jungle were already hand-cloned by implementation
  time, acacia is the last cheap point to refactor before dark oak /
  mangrove / cherry / pale oak multiply the copies. Owner call (§6).

### 4.2 Acacia planks itself — S, data entry once ids are allocated

1. Registry: 1 state, `opaque_cube` hardness 2 axe; props blast 3,
   map_color **15**, sound Wood, ignite/burn 5/20, drop
   `zc:acacia_planks`, requires_correct_tool false, spawn_surface true,
   friction/push defaults.
2. Item: `fuel_block` 300 ticks, stack 64, places the state.
3. Meshing/packs: 1 tile, all faces; bundle Faithful
   `acacia_planks.png` into faithful-32x and faithful-64x with
   pack.toml entries (license hygiene as oak; document in pack header).
4. Crafting: generated log→planks recipe (any_of 4 acacia log forms,
   needs_table false) — only meaningful once acacia_log items exist;
   add `zc:acacia_planks` to the `#planks` set wherever tags land.
5. No behaviour code. Mining, loot, blast, piston, spawn all consume
   existing data paths.

### 4.3 Allocation needs (claiming NO ids — main agent ledger assigns)

- 1 block state id (planks), 1 tile id, 1 item id for this block.
- Family later: 416 state ids (480 with shelf), ~11 item ids
  (slab/stairs/fence/gate/door/trapdoor/plate/button/sign/hanging
  sign/boat; chest boat +1), tiles at least planks (shared slab/stairs/
  fence/gate/plate/button), door bottom, door top, trapdoor, sign,
  hanging sign, shelf variants — exact tile count depends on shape
  engine UV design; atlas must grow past 64 + widen tint mask before
  the family wave, not during it. With spruce/birch/jungle planks also
  pending, the 64-tile cap is hit by species rows alone within a few
  waves — schedule atlas growth explicitly.
- Acacia log/leaves/sapling are separate blocks/reports; planks parity
  (`--`) arguably needs the log→planks recipe, which needs acacia_log
  to exist. Sequence planks row with or after acacia_log.

### 4.4 Tests (exact assertions, when implemented)

- Row: hardness 2, blast 3, map **15**, ignite/burn (5,20), drop self,
  tool axe, requires_correct_tool false — and a descriptor-table test
  asserting oak/spruce/acacia differ **only** in key/map_color/tile.
- Mining: hand 60 ticks drops 1; wooden axe 30; diamond axe 8.
- Recipe: each of acacia_log, acacia_wood, stripped_acacia_log,
  stripped_acacia_wood → 4 acacia_planks; crafting_table accepts
  4 acacia planks **and** a 2 oak + 2 acacia mix via `#planks`, rejects
  acacia_log; acacia slab recipe rejects oak planks (species-specific);
  oak log still yields oak planks, never acacia (no cross-species leak
  in generated any_of groups).
- Fuel (when furnace lands): 1 acacia planks = 300 ticks = 1.5 smelts.
- Texture: both packs resolve acacia_planks tile, not `missing`.

## 5. Architecture blockers

- **B1 (decision, shared): species generation vs hand-cloning** (§4.1).
  Not a code impossibility — a fork that gets 13× more expensive if
  taken wrong. Acacia is copy #4; deciding after it means migrating
  four species instead of one.
- **B2 (shared): mixed-species tag ingredients** in the crafting
  engine, fire engine, furnace, connection-shape/waterlogging engine,
  atlas growth past 64 + tint-mask widening. Acacia planks row itself
  is blocked by none of these; its `--` (obtainable + usable like MC)
  is blocked by acacia_log + tag crafting.
- **B3 (worldgen): no savanna, no acacia trees.** Renewable-source
  parity needs a savanna biome plus acacia tree generation — leaning
  trunk with flat canopy, a different feature generator from oak, not
  a retexture. Savanna villages are further out (structures). Planks
  can ship creative/crafting-first if owner accepts source lag, but
  then `--` criteria must say so explicitly.

## 6. Open questions for owner

1. Species strategy: descriptor-generated rows now (recommended,
   spruce §4.1), or keep hand-cloning through acacia and refactor later
   at higher migration cost?
2. Scope: acacia planks row+item+texture only, or pull acacia_log
   forward with it so the recipe chain is testable end-to-end?
3. Mixed-species `#planks` crafting: implement tag mixing in the
   crafting engine with this wave, or accept single-species-only tag
   crafts as a documented deviation until the grid UI lands?
4. Shelf (26.1, 64 states): in family scope or deferred until its
   behaviour is verified? (Recommend defer.)
5. Savanna/acacia worldgen timing vs crafting: which source path makes
   acacia survival-real first?

## Uncertainty flags

- minecraft-data recipes dump lists only acacia_log→planks; the
  wood/stripped variants are Wiki-sourced, not dump-verified.
- Map color 15 COLOR_ORANGE is Wiki-verified (planks/log tables), not
  present in the minecraft-data dump (no map-color field there).
- Family flammability 5/20 assumed uniform for acacia variants;
  verify per block (sign/button/plate especially) in their reports.
- Acacia shelf recipe/behaviour unverified.
- Explosion drop decay and lava-ignition exact mechanics belong to
  fire/explosion reports, not re-derived here.
- Current-code claims are at HEAD `a8f8b39`; parallel wave work
  (spruce/birch/jungle implementation, atlas growth) may land before
  this report is acted on and change §2/§4.3 numbers — re-check the
  ledger at implementation time. No ids are claimed here.

## Size estimate

Planks itself: **S** (1 state + 1 item + 1 tile, zero behaviour code).
Species descriptor refactor: **M shared**, pays for all 13 species.
Mixed tag ingredients: **S–M shared** in `zc-items` crafting.
Family: **L shared** shape engine (oak §4.2), then per-species data.
Savanna + acacia tree worldgen: **M shared** terrain work, separate wave.
