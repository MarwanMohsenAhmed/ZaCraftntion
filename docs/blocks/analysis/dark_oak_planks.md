# dark_oak_planks — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json`, `recipes.json`, local dump), Minecraft Wiki (Planks,
Map item format), `docs/blocks/analysis/spruce_planks.md` (format +
species strategy) and `oak_planks.md` (template species), our code at
HEAD `a8f8b39` (crafting landed in `ac33512` since the spruce report —
but oak-hardcoded, see §2/§3). Headline: dark_oak_planks is
mechanically identical to oak/spruce planks except map color and
texture; every gap is "species does not exist here yet", the
oak-hardcoded recipe table, or a shared system (fire, furnace, shape
family, dark-forest worldgen). No dark-oak-specific behaviour code is
needed or should be written.

## 1. Minecraft spec

### 1.1 The block itself

| Property | Value |
|---|---|
| States | **1** (no properties; block id 19, state id 21 in 26.1 dump) |
| Hardness / blast resistance | **2.0 / 3.0** (dump-verified) |
| Tool | axe (`mineable/axe`); **no correct-tool requirement** — drops itself by hand or anything (`harvestTools: null` in dump) |
| Break time | hand 60 ticks (3.0 s); wooden axe 30; stone 15; copper 12; iron 10; diamond 8; netherite 7; gold 5 (`ceil(hardness × 30 / speed)`) |
| Drops | 1× dark_oak_planks item (stack 64); explosion drop decay per JE rules |
| Opacity / light | opaque, filterLight 15, emission 0; suffocates, valid mob-spawn surface, redstone conductor like any opaque cube |
| Collision/selection | full cube |
| Flammability | **ignite odds 5, burn odds 20**; catches fire from lava (overworld species; crimson/warped are the non-flammable exception) |
| Fuel (item) | **300 ticks** (15 s = 1.5 smelts); family: slab 150, stairs/fence/gate/trapdoor/plate 300, door/sign 200, button 100, boat 1200 |
| Map color | **26 COLOR_BROWN** (RGB 102,76,51) — verified: Wiki Planks map-color list in species order (oak 13 WOOD, spruce 34 PODZOL, birch 2 SAND, jungle 10 DIRT, acacia 15 COLOR_ORANGE, **dark oak 26 COLOR_BROWN**, mangrove 28, cherry 36, pale oak 14, …) and Map item format color table lists "Dark Oak (Planks, Log, Stripped Log, Wood, Stripped Wood, Sign, Pressure Plate, Trapdoor, Stairs, Slab, Fence Gate, Fence, Door)" under 26. This is the one numeric species difference in the row vs oak (13) / spruce (34) |
| Sound group | wood |
| Note block instrument | bass |
| Friction | 0.6 (default) |
| Piston | push reaction NORMAL |
| Tags | `#minecraft:planks` (block + item), `mineable/axe` |
| Renewable | yes, with a catch: dark oak saplings grow **only in a 2×2 arrangement** (single sapling never grows — unique among overworld species) into the huge dark oak tree |
| Worldgen | dark forest biome trees; woodland mansion construction; never terrain |

### 1.2 Crafting

- **1 dark_oak_log / dark_oak_wood / stripped_dark_oak_log /
  stripped_dark_oak_wood → 4 dark_oak_planks**, shapeless, 2×2 grid
  OK. (Local `recipes.json` lists only ingredient item 141 =
  dark_oak_log → 4× item 42 = dark_oak_planks; the wood/stripped
  variants are Wiki-sourced, same dump limitation as spruce. Flagged
  §6.)
- Species-specific recipes (exact, same shapes as oak/spruce): slab
  3→6; stairs 6→4; fence 4 planks + 2 stick →3; fence gate 2 + 4
  stick →1; door 6→3; trapdoor 6→2; pressure plate 2→1; button 1→1
  shapeless; sign 6 + 1 stick →3; hanging sign 6 stripped log + 2
  chain →6; boat 5→1; chest boat = boat + chest.
- **Tag recipes**: dark oak planks satisfy `#minecraft:planks`
  everywhere oak does — crafting table (4), chest (8), stick (2→4),
  wooden tools, bed, bookshelf, barrel, beehive, jukebox, note block,
  piston (3), shield, loom, cartography/fletching tables, grindstone,
  chiseled bookshelf, tripwire hook, bowl. **Mixed species in one
  craft is legal in MC** (e.g. 2 oak + 2 dark oak planks → crafting
  table); this matters for our recipe representation, §3 gap 3.

### 1.3 The dark oak family (26.1 state counts verified in dump)

| Block | States | Hard/Blast | Notes |
|---|---|---|---|
| dark_oak_slab | 6 (type × waterlogged) | 2 / 3 | double merges, opaque; single filterLight 0 |
| dark_oak_stairs | 80 (facing × half × shape × waterlogged) | 2 / 3 | shape neighbour-derived |
| dark_oak_fence | 32 (4 connect bools × waterlogged) | 2 / 3 | collision 1.5 high |
| dark_oak_fence_gate | 32 (facing × in_wall × open × powered) | 2 / 3 | redstone + hand open |
| dark_oak_door | 64 (facing × half × hinge × open × powered) | 3 / 3 | two-block, hand-openable |
| dark_oak_trapdoor | 64 (facing × half × open × powered × waterlogged) | 3 / 3 | climbable over ladder |
| dark_oak_pressure_plate | 2 (powered) | 0.5 / 0.5 | any entity incl. items/arrows |
| dark_oak_button | 24 (face × facing × powered) | 0.5 / 0.5 | wooden pulse 30 ticks |
| dark_oak_sign / wall / hanging / wall hanging | 32 / 8 / 64 / 8 | 1 / 1 | block-entity text; sign item stacks 16 |
| dark_oak_shelf | 64 (facing × powered × side_chain × waterlogged) | 2 / 3 | new in 26.1; recipe/behaviour not verified here — own report later |
| dark_oak_boat / chest boat | entity + item, stack 1 | — | not blocks |

Family total excl. shelf/boats: **416 states**, identical to
oak/spruce. All axe-mineable, flammable 5/20 (verify per block in own
reports), map color 26 COLOR_BROWN (whole family per Map item format
table), bass instrument. Related species blocks, own reports:
dark_oak_log/wood 3 states each (axis), dark_oak_leaves 28,
dark_oak_sapling 2.

## 2. ZaCraftntion today

- **Dark oak does not exist at all**: no registry row, no item, no
  tile, no pack entry, no dark oak log/leaves/sapling, no dark forest
  biome (terrain grows oak only). `grep dark_oak crates/` is empty.
  Even with a planks row added, survival has no source for it until
  dark oak trees (2×2 sapling growth) or crafting-from-log exist.
- The oak template it would clone is complete for the row itself:
  `opaque_cube("zc:oak_planks", 2.0, Axe)` in
  `zc-registry/src/builtin.rs` (`BUILTIN_COUNT = 164`) +
  `apply_minecraft_props` arm (blast 3, map 13, wood sound, ignite/
  burn 5/20, drop self, spawn surface); item
  `fuel_block("zc:oak_planks", …, 300)` in `zc-items`; mining/loot via
  `break_ticks`/`resolve_loot` (hand 60 ticks, self-drop — formula
  already species-agnostic); tile 12, Faithful 32x/64x
  `oak_planks.png` in both packs.
- **Crafting now exists** (`ac33512`, since the spruce report) but is
  oak-hardcoded: `zc-items` `RECIPES` lists 9 recipes, every planks
  ingredient is the exact key `"zc:oak_planks"`, and the log→planks
  recipe's `any_of` group `LOGS` contains only the four oak forms.
  The `any_of` mechanism (one key from the group satisfies `count`)
  is documented in-code as the stand-in "until a tag system lands" —
  but it cannot express MC's mixed-species tag ingredient: an
  `any_of: [(ALL_PLANKS, 4)]` crafting-table recipe would demand 4 of
  a *single* species, where MC accepts 2 oak + 2 dark oak. Dark oak
  is where this stops being theoretical if it lands before a tag
  ingredient type.
- Faithful source tiles exist locally and unbundled:
  `~/workspace/faithful-ref/{f32,f64}/assets/minecraft/textures/block/
  dark_oak_planks.png` (plus dark_oak log/log_top/leaves/sapling/
  door_bottom/door_top/trapdoor/sign/hanging_sign/shelf). Bundling
  must follow Faithful License v4 hygiene: only needed tiles, credit
  + license copy already in each pack, document in `pack.toml`.
- Shared systems still absent: fire spread (odds fields exist, no
  engine), furnace (fuel_ticks field exists on item, no consumer),
  shape/connection family engine, waterlogging, note-block instrument
  field (no `instrument` in `BlockProps`), explosion drop decay,
  true tag ingredients.
- Atlas: `BUILTIN_TILE_COUNT = 47` of 64, `untinted_tile_mask` u64
  cap — dark oak planks needs 1 tile; the full family does not fit
  the remaining 17 alongside other waves.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Species existence | row + item + texture | nothing dark oak anywhere | **High** for this block; trivial data once allocated |
| 2 | Survival source | dark forest trees; 2×2-only sapling growth | oak-only terrain, no dark forest | **High** — row alone is creative/crafting-only |
| 3 | Crafting species/tag handling | dark oak forms → 4 planks; `#planks` tag incl. **mixed species** in one craft | crafting engine exists but recipes hardcode `zc:oak_planks`; `any_of` single-key cannot sum across species | **High, shared** — needs tag-ingredient type (sum over group), not more `any_of` lists |
| 4 | Mining/drops | hand 60 ticks self-drop, axe faster | engine done, no dark oak row to feed it | Low — data entry |
| 5 | Flammability/fuel | 5/20, catches from lava; fuel 300 | fields exist, no fire/furnace engine | Medium, shared |
| 6 | Family shapes | 416 states (+64 shelf) | oak slab 2 states only; no shape engine | Medium, shared (oak §4.2) |
| 7 | Map color / instrument | 26 COLOR_BROWN / bass | map_color field exists; no instrument field | Low |
| 8 | Species duplication risk | 13 plank species, data-driven in MC | oak is hand-written arms in registry/items/meshing/packs/recipes | **High architectural** — spruce §4.1 descriptor decision now also covers recipe generation; dark oak must not become hand-clone #3 |

## 4. Parity plan

### 4.1 Species strategy (unchanged from spruce §4.1, now with recipes)

One const species descriptor table in `zc-registry` (species key,
map_color — oak 13, spruce 34, dark oak **26**, …; flammability;
fuel; log/leaves/planks keys; tile names; bamboo/nether escape
hatches as data) generating rows/items/tiles/recipes into the
existing static tables. Dark oak adds one descriptor line; if spruce
was hand-cloned instead, dark oak is the last cheap point to refactor
before birch/jungle/acacia multiply the arms. Recipes generated from
the same table: per-species log-forms→planks (species-specific
`any_of` is correct there) plus generic recipes referencing a
`#planks` **tag ingredient that sums counts across member species**
— the one recipe-engine change this block forces (§3 gap 3). Do not
paper over it with per-species duplicates of generic recipes (13×
crafting tables, and mixed-species crafts still impossible).

### 4.2 Dark oak planks itself — S, data entry once ids are allocated

1. Registry: 1 state, `opaque_cube` hardness 2 axe; props blast 3,
   map_color **26**, sound Wood, ignite/burn 5/20, drop
   `zc:dark_oak_planks`, requires_correct_tool false, spawn_surface
   true, friction/push defaults.
2. Item: `fuel_block` 300 ticks, stack 64, places the state.
3. Meshing/packs: 1 tile, all faces; bundle Faithful
   `dark_oak_planks.png` into faithful-32x and faithful-64x with
   pack.toml entries (license hygiene as oak; no tint — pre-coloured
   tile, keep out of tint-eligible set).
4. Recipes: dark-oak log forms (4 keys) → 4 planks via generated
   species recipe; add `zc:dark_oak_planks` to the `#planks` tag set
   so generic recipes accept it, mixed with other species.
5. No behaviour code. Mining, loot, blast, piston, spawn all consume
   existing data paths.

### 4.3 Allocation needs (claiming NO ids — main agent ledger assigns)

- 1 block state id (planks), 1 tile id, 1 item id for this block.
- Family later: 416 state ids (480 with shelf), ~11 item ids
  (slab/stairs/fence/gate/door/trapdoor/plate/button/sign/hanging
  sign/boat; chest boat +1), tiles at least planks (shared slab/
  stairs/fence/gate/plate/button), door bottom, door top, trapdoor,
  sign, hanging sign, shelf variants — exact tile count depends on
  shape engine UV design; atlas must grow past 64 + widen tint mask
  before the family wave, not during it.
- Dark oak log/leaves/sapling are separate blocks/reports; planks
  parity (`--`) arguably needs the log→planks recipe, which needs
  dark_oak_log to exist. Sequence planks row with or after
  dark_oak_log. Renewable parity additionally needs dark forest
  worldgen + 2×2 sapling growth (sapling report owns the growth
  rule; terrain owns the biome/tree).

### 4.4 Tests (exact assertions, when implemented)

- Row: hardness 2, blast 3, map 26, ignite/burn (5,20), drop self,
  tool axe, requires_correct_tool false — and a descriptor-table test
  asserting oak/spruce/dark-oak planks differ **only** in
  key/map_color/tile.
- Mining: hand 60 ticks drops 1; wooden axe 30; diamond axe 8.
- Recipe: each of dark_oak_log, dark_oak_wood,
  stripped_dark_oak_log, stripped_dark_oak_wood → 4 dark_oak_planks;
  oak log does **not** yield dark oak planks; crafting table accepts
  4 dark oak planks **and** 2 oak + 2 dark oak (mixed tag sum);
  dark-oak slab recipe (when family lands) rejects oak planks
  (species-specific).
- Fuel (when furnace lands): 1 dark oak planks = 300 ticks = 1.5
  smelts.
- Texture: both packs resolve dark_oak_planks tile, not `missing`,
  and untinted.

## 5. Architecture blockers

- **B1 (decision, shared with spruce): species descriptor generation
  vs hand-cloning** (§4.1). Dark oak is species #3 in BLOCK-LIST
  order after spruce/birch/jungle/acacia/cherry — whichever way
  spruce went, do not let dark oak become another set of hand arms
  in registry/items/meshing/packs/recipes.
- **B2 (recipe engine): tag ingredient must sum across species.**
  Current `any_of` (single key satisfies count) is correct for
  log-forms→planks but wrong for `#planks` generics. Small, contained
  change in `zc-items` recipe resolution; blocked by nothing, blocks
  honest `--` for every non-oak plank species.
- **B3 (shared): fire engine, furnace, connection-shape/waterlogging
  engine, atlas growth.** Planks row itself is blocked by none of
  these; its `--` (obtainable + usable like MC) is blocked by
  dark_oak_log + B2.
- **B4 (worldgen): no dark forest / huge dark oak tree / 2×2 sapling
  growth.** Separate terrain + sapling work; planks can ship
  creative/crafting-first if owner accepts source lag, but then `--`
  criteria must say so explicitly.

## 6. Open questions for owner

1. Species strategy (spruce §6 Q1, still open as of this report):
   descriptor-generated rows now, or hand-clone and refactor later?
   Dark oak's answer should be the same as spruce/birch — one policy
   for all 13 species.
2. Tag-ingredient summing (B2): implement with the first non-oak
   planks species, or ship species planks accepting single-species
   generic crafts as a documented deviation until then?
3. Scope: dark oak planks row+item+texture only, or pull
   dark_oak_log forward with it so the recipe chain is testable
   end-to-end?
4. Shelf (26.1, 64 states): in family scope or deferred until its
   behaviour is verified? (Recommend defer, as spruce.)
5. Dark forest worldgen + 2×2 growth timing vs crafting: which
   source path makes dark oak survival-real first?

## Uncertainty flags

- minecraft-data recipes dump lists only dark_oak_log→planks; the
  wood/stripped variants are Wiki-sourced, not dump-verified.
- Map color 26 COLOR_BROWN verified via Wiki Planks species-order
  list + Map item format table (both secondary); not read from
  Mojang data-generator output, which the local dump does not carry.
  Confidence high — two independent listings agree and the family
  table names dark oak planks explicitly.
- Family flammability 5/20 assumed uniform for dark oak variants;
  verify per block (sign/button/plate especially) in their reports.
- Dark oak shelf recipe/behaviour unverified.
- 2×2-only sapling growth and dark-forest/mansion occurrence are
  Wiki-sourced; exact tree shape/light requirements belong to the
  sapling/terrain reports, not re-derived here.
- Explosion drop decay and lava-ignition exact mechanics belong to
  fire/explosion reports, not re-derived here.

## Size estimate

Planks itself: **S** (1 state + 1 item + 1 tile + 1 generated recipe,
zero behaviour code). Tag-ingredient summing: **S–M shared** in
`zc-items`, pays for all 13 species. Species descriptor refactor:
**M shared** (spruce §4.1). Family: **L shared** shape engine (oak
§4.2), then per-species data. Dark forest worldgen: **M–L shared**
terrain, not on this block's critical path if source lag is accepted.
