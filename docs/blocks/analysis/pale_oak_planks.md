# pale_oak_planks — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json`, `items.json`, `recipes.json`, local dump), Minecraft Wiki
(Planks, infobox read 2026-12-25), `docs/blocks/analysis/spruce_planks.md`
and `oak_planks.md` (template species), our code at HEAD `f2f4ad1`
(Phase-0 `BlockProps`, `zc-items`, survival mining, count-based crafting,
and the spruce_planks row all landed). Headline: pale_oak_planks is
mechanically identical to oak/spruce planks except texture and map
color — and the map color is exactly where our code is already wrong:
`apply_minecraft_props` pre-seeds `"zc:pale_oak_planks" => 36`, but 36
TERRACOTTA_WHITE is **cherry**; pale oak is **14 QUARTZ** (Wiki infobox,
sprite-labelled per species). The same pre-seeded table is also wrong
for mangrove (ours 26, MC 28 COLOR_RED) and bamboo (ours 2, MC 18
COLOR_YELLOW; bamboo_mosaic unverified). This is the spruce report's
§4.1 clone-drift warning, already realised in data nobody has exercised
yet because the row does not exist.

## 1. Minecraft spec

### 1.1 The block itself

| Property | Value |
|---|---|
| States | **1** (no properties; block id 21, state id 25 in 26.1 dump) |
| Hardness | 2.0 |
| Blast resistance | 3.0 |
| Tool | axe (`mineable/axe`); **no correct-tool requirement** — drops itself by hand or anything |
| Break time | hand 60 ticks (3.0 s); wooden axe 30; stone 15; copper 12; iron 10; diamond 8; netherite 7; gold 5 (`ceil(hardness × 30 / speed)`) |
| Drops | 1× pale_oak_planks item (stack 64, item id 43 in dump); explosion drop decay per JE rules |
| Opacity / light | opaque, filterLight 15, emission 0; suffocates, valid mob-spawn surface, redstone conductor like any opaque cube |
| Collision/selection | full cube |
| Flammability | **ignite odds 5, burn odds 20**; catches fire from lava (Wiki infobox lists pale oak in the flammable/catches-from-lava group; crimson/warped are the exception). The 5/20 pair is the overworld-planks standard — see uncertainty flags |
| Fuel (item) | **300 ticks** (15 s = 1.5 smelts); family: slab 150, stairs/fence/gate/trapdoor/plate 300, door/sign 200, button 100, boat 1200 (assumed uniform with oak/spruce; verify per block) |
| Map color | **14 QUARTZ** — verified sprite-labelled in the Wiki Planks infobox (oak 13, spruce 34, birch 2, jungle 10, acacia 15, dark oak 26, mangrove 28, cherry 36, **pale oak 14**, poplar 22, bamboo 18, crimson 53, warped 56). NOT 36 as pre-seeded in our code |
| Sound group | wood |
| Note block instrument | bass |
| Friction | 0.6 (default) |
| Piston | push reaction NORMAL |
| Tags | `#minecraft:planks` (block + item), `mineable/axe` (Wiki data table) |
| Renewable | yes (pale oak trees, pale garden biome; sapling from pale oak leaves) |
| Worldgen | pale garden trees; never terrain. Added in The Garden Awakens (1.21.4) as the "white planks" species |

### 1.2 Crafting

- **1 pale_oak_log / pale_oak_wood / stripped_pale_oak_log /
  stripped_pale_oak_wood → 4 pale_oak_planks**, shapeless, 2×2 grid OK.
  The local minecraft-data `recipes.json` lists only the pale_oak_log
  variant (`ingredients [140] → 43×4` — dump limitation, same as spruce);
  Wiki confirms all four matching log/wood forms. Flagged, §6.
  Note BLOCK-LIST order puts `pale_oak_wood` immediately *before*
  pale_oak_planks and `pale_oak_log` ~30 entries later, so the recipe
  chain cannot be tested end-to-end until the log family wave.
- Species-specific recipes (exact, same shapes as oak/spruce): slab
  3→6; stairs 6→4; fence 4 planks + 2 stick →3; fence gate 2 + 4 stick
  →1; door 6→3; trapdoor 6→2; pressure plate 2→1; button 1→1 shapeless;
  sign 6 + 1 stick →3; hanging sign 6 stripped log + 2 chain →6;
  boat 5→1; chest boat = boat + chest.
- **Tag recipes**: pale oak planks satisfy `#minecraft:planks`
  everywhere oak does — crafting table (4), chest (8), stick (2→4),
  wooden tools, bed, bookshelf, barrel, beehive, jukebox, note block,
  piston (3), shield, loom, cartography/fletching tables, grindstone,
  chiseled bookshelf, tripwire hook, bowl. Tag ingredients are
  **per-slot** in MC: a crafting table may mix 2 oak + 2 pale oak
  planks. That mixing case is where our current crafting engine
  diverges (§2, gap 4).

### 1.3 The pale oak family (26.1 state counts verified in dump)

| Block | States | Hard/Blast | Notes |
|---|---|---|---|
| pale_oak_slab | 6 (type × waterlogged) | 2 / 3 | double merges, opaque; single filterLight 0 |
| pale_oak_stairs | 80 (facing × half × shape × waterlogged) | 2 / 3 | shape neighbour-derived |
| pale_oak_fence | 32 (4 connect bools × waterlogged) | 2 / 3 | collision 1.5 high |
| pale_oak_fence_gate | 32 (facing × in_wall × open × powered) | 2 / 3 | redstone + hand open |
| pale_oak_door | 64 (facing × half × hinge × open × powered) | 3 / 3 | two-block, hand-openable |
| pale_oak_trapdoor | 64 (facing × half × open × powered × waterlogged) | 3 / 3 | climbable over ladder |
| pale_oak_pressure_plate | 2 (powered) | 0.5 / 0.5 | any entity incl. items/arrows |
| pale_oak_button | 24 (face × facing × powered) | 0.5 / 0.5 | wooden pulse 30 ticks |
| pale_oak_sign / wall / hanging / wall hanging | 32 / 8 / 64 / 8 | 1 / 1 | block-entity text; sign item stacks 16 |
| pale_oak_shelf | 64 (facing × powered × side_chain × waterlogged) | 2 / 3 | new in 26.1; recipe/behaviour not verified here — own report later |
| pale_oak_boat / chest boat | entity + item, stack 1 | — | not blocks |

Family total excl. shelf/boats: **416 states**, identical to oak/spruce.
All axe-mineable; map color 14 QUARTZ and bass instrument assumed
family-wide (button/plate map color is NONE in some species — verify
per block; flagged §6). Source blocks: pale_oak_log / _wood /
stripped variants are 3 states each (axis x/y/z), hardness/blast 2/2;
pale_oak_leaves 28 states, 0.2/0.2; pale_oak_sapling 2 states (stage).

## 2. ZaCraftntion today

- **Pale oak does not exist at all**: no registry row, no item, no tile,
  no pack entry, no pale oak log/leaves/sapling, no pale garden biome
  (terrain grows oak only). The *only* mention in the codebase is the
  pre-seeded map-color arm `"zc:pale_oak_planks" => 36` in
  `apply_minecraft_props` (`zc-registry/src/builtin.rs`) — which is
  **wrong** (14 QUARTZ; 36 is cherry). The same arm's mangrove 26
  (MC 28) and bamboo 2 (MC 18) entries are likewise wrong, i.e. the
  pre-seeded table was written from memory and never exercised.
- The template it would clone is now proven twice: oak (row id 10) and
  spruce (`opaque_cube("zc:spruce_planks", 2.0, ToolTag::Axe)`,
  `fuel_block(…, 300)` item, tile + Faithful pack entries, props via
  the shared `_planks` arm: blast 3, wood sound, ignite/burn 5/20,
  drop = own key, spawn_surface true). Pale oak needs the same four
  touchpoints; the shared arm already handles everything except the
  map-color value it gets wrong.
- Crafting now exists (`zc-items` `RECIPES` + `craft_first`) but is
  oak-hardcoded: table/sticks/tools/slab all name `zc:oak_planks`
  literally, and the log→planks recipe's `any_of` group `LOGS` lists
  only the four oak log forms. `any_of` semantics: **one** key from the
  group must cover the full count (`count_of(id) >= count`), so even
  after adding pale oak to a planks group, mixed-species crafting
  (2 oak + 2 pale oak → table, legal in MC) would fail. Spruce planks
  already shipped with this limitation — it cannot craft a table today.
- Faithful source tiles exist locally and unbundled:
  `~/workspace/faithful-ref/{f32,f64}/assets/minecraft/textures/block/pale_oak_planks.png`
  (plus pale oak log/stripped/leaves/door/trapdoor/sign/hanging
  sign/shelf/sapling). Bundling follows Faithful License v4 hygiene:
  only needed tiles, credit + license copy already in each pack,
  document in `pack.toml`.
- Atlas pressure is now real: `BUILTIN_TILE_COUNT = 57` of the 64-tile
  cap (u64 `untinted_tile_mask`), 7 slots left. This planks wave alone
  (pale oak, mangrove, bamboo + mosaic…) can exhaust it; atlas growth
  is a prerequisite for the family waves, not a during-wave fix.
- Shared systems still absent: fire spread (odds fields exist, no
  engine), furnace (fuel_ticks field exists, no consumer), shape/
  connection family engine, waterlogging, note-block instrument field
  (no `instrument` in `BlockProps`), explosion drop decay, tag system
  proper (any_of groups are the interim), pale garden worldgen.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Species existence | row + item + texture | nothing pale oak anywhere | **High** for this block; trivial data once allocated |
| 2 | Map color | **14 QUARTZ** | pre-seeded **36** (cherry's) in `builtin.rs`; mangrove/bamboo entries in same table also wrong | **High** — silent wrong data, exactly the clone trap; fix table from Wiki values in same change |
| 3 | Survival source | pale garden trees → log → 4 planks | oak-only terrain, no pale oak log, no biome | **High** — row alone is creative-only |
| 4 | Crafting + `#planks` tag | 4 log forms → 4; tag per-slot, species may mix | crafting exists but oak-literal; `any_of` requires single species covering full count, so mixed planks fail; spruce already affected | High, shared — needs any_of count-splitting across group members |
| 5 | Mining/drops | hand 60 ticks self-drop, axe faster | engine done, no pale oak row to feed it | Low — data entry |
| 6 | Flammability/fuel | 5/20, catches from lava; fuel 300 | fields exist, no fire/furnace engine | Medium, shared |
| 7 | Family shapes | 416 states (+64 shelf) | oak slab 2 states only; no shape engine | Medium, shared (oak §4.2) |
| 8 | Atlas headroom | — | 57/64 tiles, u64 tint-mask cap; 7 slots for all remaining species/families | **High architectural** — growth must precede family waves |
| 9 | Map color / instrument | 14 QUARTZ / bass | map_color field exists (wrong value pre-seeded); no instrument field | Low once #2 fixed |

## 4. Parity plan

### 4.1 Fix the pre-seeded map-color table from verified values (do with this block)

The `_planks` arm in `apply_minecraft_props` should carry the
Wiki-verified table, not memory values: oak 13, spruce 34, birch 2,
jungle 10, acacia 15, dark oak 26, **mangrove 28** (fix), cherry 36,
**pale oak 14** (fix), **bamboo 18** (fix; bamboo_mosaic separate —
verify in its own report, do not keep it aliased to bamboo's value on
assumption). Add a registry test asserting each pre-seeded species
value so the table cannot silently drift again before those rows exist.
This is the cheapest possible down payment on the spruce report's §4.1
species-descriptor recommendation; whether to do the full descriptor
refactor now remains the owner's open decision from that report —
pale oak is species #3, the point spruce §4.1 named as where
hand-cloning starts costing more.

### 4.2 Pale oak planks itself — S, data entry once ids are allocated

1. Registry: 1 state, `opaque_cube` hardness 2 axe; props via shared
   `_planks` arm with map_color **14** (blast 3, sound Wood,
   ignite/burn 5/20, drop `zc:pale_oak_planks`,
   requires_correct_tool false, spawn_surface true,
   friction/push defaults).
2. Item: `fuel_block` 300 ticks, stack 64, places the state.
3. Meshing/packs: 1 tile, all faces; bundle Faithful
   `pale_oak_planks.png` into faithful-32x and faithful-64x with
   pack.toml entries (license hygiene as oak/spruce).
4. Crafting: add recipe pale-oak-log-forms → 4 pale_oak_planks
   (`any_of` group of the 4 forms, count 1 — current any_of semantics
   suffice here); convert generic recipes (table, sticks, wooden
   tools) from `zc:oak_planks` literal to a `PLANKS` any_of group
   listing oak/spruce/pale oak, **and** extend `craft_first` any_of
   resolution to split the count across group members (consume from
   several species, deterministic order) so mixed-species crafting
   matches MC per-slot tag behaviour. Species-specific recipes (slab
   etc.) stay literal per species. This retro-fixes spruce too.
5. No behaviour code. Mining, loot, blast, piston, spawn all consume
   existing data paths.

### 4.3 Allocation needs (claiming NO ids — main agent ledger assigns)

- 1 block state id (planks), 1 tile id, 1 item id for this block.
  Tile budget warning: 57/64 used; ledger should decide whether this
  wave's remaining planks species fit before atlas growth is forced.
- Family later: 416 state ids (480 with shelf), ~11 item ids
  (slab/stairs/fence/gate/door/trapdoor/plate/button/sign/hanging
  sign/boat; chest boat +1), tiles at least planks (shared slab/
  stairs/fence/gate/plate/button), door bottom, door top, trapdoor,
  sign, hanging sign, shelf variants — exact tile count depends on
  shape-engine UV design; atlas must grow past 64 + widen tint mask
  before the family wave, not during it.
- Pale oak log/wood/stripped/leaves/sapling are separate
  blocks/reports; planks parity (`--`) arguably needs the
  log→planks recipe, which needs pale_oak_log (and axe-stripping
  generalised beyond oak) to exist. Sequence planks row with or after
  the pale oak log family, or accept creative-first with `--` criteria
  saying so explicitly.

### 4.4 Tests (exact assertions, when implemented)

- Row: hardness 2, blast 3, map **14**, ignite/burn (5,20), drop self,
  tool axe, requires_correct_tool false; plus the §4.1 table test
  (mangrove 28, bamboo 18, cherry 36, pale oak 14) even before those
  rows exist, via the props function if reachable, else when rows land.
- Mining: hand 60 ticks drops 1; wooden axe 30; diamond axe 8.
- Recipe: each of pale_oak_log, pale_oak_wood, stripped_pale_oak_log,
  stripped_pale_oak_wood → 4 pale_oak_planks; crafting_table accepts
  4 pale oak planks, accepts **2 oak + 2 pale oak mixed**, rejects
  pale_oak_log; pale oak slab recipe (when family lands) rejects oak
  planks (species-specific).
- Fuel (when furnace lands): 1 pale oak planks = 300 ticks = 1.5 smelts.
- Texture: both packs resolve pale_oak_planks tile, not `missing`.

## 5. Architecture blockers

- **B1 (data integrity, this block): pre-seeded species values written
  from memory are wrong** (pale oak 36≠14, mangrove 26≠28, bamboo
  2≠18). Not a code impossibility — proof that hand-maintained
  per-species tables drift before they are even used. Fix values +
  test now (§4.1); species-descriptor decision (spruce §4.1) still
  open and now due, pale oak being species #3.
- **B2 (crafting semantics): `any_of` single-species count coverage**
  cannot express MC per-slot tag mixing. Small, contained fix in
  `craft_first` (split consumption across group members); blocks
  `#planks` parity for every species including already-shipped spruce.
- **B3 (shared, from oak/spruce): fire engine, furnace,
  connection-shape/waterlogging engine, atlas growth past 64.**
  Pale oak planks row itself is blocked by none of these; its `--`
  (obtainable + usable like MC) is blocked by pale_oak_log + B2.
- **B4 (worldgen): no pale garden / pale oak trees** (and no creaking/
  resin ecosystem around it). Renewable-source parity needs biome +
  tree generation; separate terrain work. Planks can ship
  creative/crafting-first if owner accepts source lag.

## 6. Open questions for owner

1. Species strategy (carried from spruce report, now due at species
   #3): descriptor-generated rows, or keep hand-cloning and accept
   table-drift risk that §4.1 just demonstrated?
2. Scope: pale oak planks row+item+texture only, or pull pale_oak_log
   family forward with it so the recipe chain is testable end-to-end?
3. Mixed-species crafting fix (B2) in this wave, retro-fixing spruce,
   or deferred until a grid crafting UI exists?
4. Atlas: grow past 64 (widen tint mask) before the remaining planks
   species consume the last 7 tiles, or spend them and grow during
   the family wave?
5. Shelf (26.1, 64 states): in family scope or deferred until its
   behaviour is verified? (Recommend defer.)

## Uncertainty flags

- Map color 14 QUARTZ is Wiki-infobox-verified (sprite-labelled);
  minecraft-data dump carries no map color, so no second structured
  source. Cross-check against Mojang data-generator report when pulled.
- Flammability 5/20 and fuel 300 assumed uniform overworld-planks
  values; Wiki confirms pale oak is flammable and catches from lava
  but the infobox excerpt read here did not print the numeric odds
  per species. Verify against fire/fuel tables in their reports.
- minecraft-data recipes dump lists only pale_oak_log→planks; the
  wood/stripped variants are Wiki-sourced, not dump-verified.
- Family map color/instrument assumed 14/bass throughout; button and
  pressure plate are map-color NONE in several species — verify per
  block. Family flammability likewise per block (sign/button/plate).
- Bamboo_mosaic map color not verified; current code aliases it to
  bamboo's (wrong) value — flagged, not resolved here.
- Pale oak sapling growth conditions (light/space, any biome vs pale
  garden only) and wandering-trader availability not verified here;
  belongs to sapling/worldgen reports.
- Shelf recipe/behaviour unverified. Explosion drop decay and
  lava-ignition exact mechanics belong to fire/explosion reports.

## Size estimate

Planks itself: **S** (1 state + 1 item + 1 tile, zero behaviour code).
Map-color table fix + test: **S**. Crafting any_of split-consumption:
**S–M shared**, retro-fixes spruce and unblocks every `#planks` recipe.
Family: **L shared** shape engine (oak §4.2), then per-species data.
