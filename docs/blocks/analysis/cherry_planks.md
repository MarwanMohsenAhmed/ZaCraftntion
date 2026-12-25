# cherry_planks — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json`, `items.json`, `recipes.json`, local dump), Minecraft Wiki
(Planks; map-colour table), `docs/blocks/analysis/spruce_planks.md` and
`oak_planks.md` (template species), our code at HEAD `a8f8b39` (wave-2
core landed: log family, leaves states, count-based crafting in
`zc-items`). Headline: cherry_planks is mechanically identical to
oak/spruce planks; its two traps are (1) the map colour is **not pink**
despite the pale-pink texture, and (2) our new crafting engine is
oak-hardcoded, so a naive cherry row would be uncraftable and unusable
in generic recipes — the `#planks` tag question spruce raised is now a
concrete code debt, not a hypothetical.

## 1. Minecraft spec

### 1.1 The block itself

| Property | Value |
|---|---|
| States | **1** (no properties; block id 18, state id 20 in 26.1 dump) |
| Hardness | 2.0 |
| Blast resistance | 3.0 |
| Tool | axe (`mineable/axe`); **no correct-tool requirement** — drops itself by hand or anything |
| Break time | hand 60 ticks (3.0 s); wooden axe 30; stone 15; copper 12; iron 10; diamond 8; netherite 7; gold 5 (`ceil(hardness × 30 / speed)`) |
| Drops | 1× cherry_planks item (stack 64); explosion drop decay per JE rules |
| Opacity / light | opaque, filterLight 15, emission 0; suffocates, valid mob-spawn surface, redstone conductor like any opaque cube |
| Collision/selection | full cube |
| Flammability | **ignite odds 5, burn odds 20**; catches fire from lava (overworld species; crimson/warped are the non-flammable exception). Not in the dump — Wiki/generic-planks value, flagged §6 |
| Fuel (item) | **300 ticks** (15 s = 1.5 smelts); family: slab 150, stairs/fence/gate/trapdoor/plate 300, door/sign 200, button 100, boat 1200. Generic-planks values, flagged §6 |
| Map color | **36 TERRACOTTA_WHITE** — verified two ways: Wiki Planks infobox lists cherry under 36 in the per-species map-colour enumeration, and the map-colour table lists "Cherry (Planks, Log (vertical), Stripped Log, Wood, Stripped Wood, Sign, Pressure Plate, Trapdoor, Stairs, Slab, Fence Gate, Fence, Door)" under id 36. The pale-pink texture tempts 20 COLOR_PINK or 42 TERRACOTTA_PINK; both are wrong for planks. 20 COLOR_PINK is cherry **leaves and sapling** only. This is exactly the clone-and-forget field spruce §4.1 warned about (oak 13 WOOD, spruce 34 PODZOL, cherry 36) |
| Sound group | wood |
| Note block instrument | bass |
| Friction | 0.6 (default) |
| Piston | push reaction NORMAL |
| Tags | `#minecraft:planks` (block + item), `mineable/axe` (Wiki) |
| Renewable | yes (cherry trees, cherry grove biome only — rare, mountainous; saplings from leaves) |
| Worldgen | cherry grove trees; village/trial-chamber decoration in some structures (unverified here); never terrain |

### 1.2 Crafting (dump-verified unless noted)

- **1 cherry_log → 4 cherry_planks**, shapeless (`recipes.json`:
  ingredient item 139 → 4× item 41). Wiki: cherry_wood,
  stripped_cherry_log and stripped_cherry_wood also each yield 4 —
  dump lists only the log variant (same dump limitation as spruce,
  flagged §6). 4 cherry_log → 3 cherry_wood; 4 stripped → 3
  stripped_wood (dump-verified).
- Species-specific recipes (all dump-verified shapes/counts): slab
  3→6; stairs 6→4; fence 4 planks + 2 stick →3; fence gate
  2 planks + 4 stick →1; door 6→3; trapdoor 6→2; pressure plate
  2→1; button 1→1 shapeless; sign 6 planks + 1 stick →3;
  **hanging sign 2 iron_chain + 6 stripped_cherry_log →6** (note:
  stripped logs, *not* planks — planks are not an ingredient);
  **shelf 6 stripped_cherry_log →6** (dump-verified here, unlike
  spruce where it was unverified; same shape assumed for spruce);
  boat 5 planks →1; chest boat = boat + chest.
- **Tag recipes**: cherry planks satisfy `#minecraft:planks`
  everywhere oak does — crafting table (4), chest (8), stick (2→4),
  wooden tools, bed, bookshelf, barrel, beehive, jukebox, note
  block, piston (3), shield, loom, cartography/fletching tables,
  grindstone, chiseled bookshelf, tripwire hook, bowl. Mixed-species
  planks in one grid are accepted in MC (tag ingredient per slot).

### 1.3 The cherry family (26.1 state counts verified in dump)

| Block | States | Hard/Blast | Notes |
|---|---|---|---|
| cherry_slab | 6 (type × waterlogged) | 2 / 3 | double merges, opaque; single filterLight 0 |
| cherry_stairs | 80 (facing × half × shape × waterlogged) | 2 / 3 | shape neighbour-derived |
| cherry_fence | 32 (4 connect bools × waterlogged) | 2 / 3 | collision 1.5 high |
| cherry_fence_gate | 32 (facing × in_wall × open × powered) | 2 / 3 | redstone + hand open |
| cherry_door | 64 (facing × half × hinge × open × powered) | 3 / 3 | two-block, hand-openable |
| cherry_trapdoor | 64 (facing × half × open × powered × waterlogged) | 3 / 3 | climbable over ladder |
| cherry_pressure_plate | 2 (powered) | 0.5 / 0.5 | any entity incl. items/arrows |
| cherry_button | 24 (face × facing × powered) | 0.5 / 0.5 | wooden pulse 30 ticks |
| cherry_sign / wall sign | 32 / 8 | 1 / 1 | block-entity text; sign item stacks 16 |
| cherry_hanging_sign / wall hanging | 64 (attached × rotation × waterlogged) / 8 | 1 / 1 | crafted from stripped logs + chain, §1.2 |
| cherry_shelf | 64 (facing × powered × side_chain × waterlogged) | 2 / 3 | recipe dump-verified (§1.2); powered/side_chain behaviour not verified — own report |
| cherry_boat / chest boat | entity + item, stack 1 | — | not blocks; pink boat is a cherry selling point |

Family total excl. shelf/boats: **416 states**, identical to
oak/spruce (480 with shelf). All axe-mineable, flammable 5/20 and map
color 36 assumed uniform (verify per block; hanging sign/shelf
especially). Supporting species blocks, separate reports:
cherry_log / stripped / wood / stripped_wood (3 states each, axis),
cherry_leaves (28 states; map colour 20 COLOR_PINK, falling-petal
particles in MC — no particle system here), cherry_sapling (2
states, stage), potted_cherry_sapling (1).

## 2. ZaCraftntion today

- **Cherry does not exist at all**: no registry row, item, tile, pack
  entry, log/leaves/sapling; terrain biomes are
  Ocean/Plains/Forest/Desert/RockyHills (`zc-terrain/src/config.rs`)
  with oak-only trees — no cherry grove, no pink petals. Even with a
  planks row, survival has no source until cherry_log + recipe exist.
- The oak template is complete for the row: `opaque_cube("zc:oak_planks",
  2.0, Axe)` + `apply_minecraft_props` arm (blast 3, map 13, wood
  sound, ignite/burn 5/20, drop self, spawn surface) in
  `zc-registry/src/builtin.rs`; `fuel_block("zc:oak_planks", …, 300)`
  in `zc-items`; species-agnostic mining/loot; tile 12, Faithful
  32x/64x `oak_planks.png`.
- **Crafting now exists but is oak-hardcoded** (`zc-items/src/lib.rs`
  `RECIPES`, count-based, `craft_first` priority order): the only
  log→planks recipe is `any_of: LOGS` (the four oak log forms) →
  `zc:oak_planks`; crafting table, stick, slab and wooden tools all
  name `zc:oak_planks` as a literal ingredient. Consequences for
  cherry: (a) no cherry_log→cherry_planks recipe unless added
  species-specifically — adding cherry logs to the existing `LOGS`
  group would wrongly yield oak planks; (b) cherry planks would be
  rejected by every generic recipe, breaking `#planks` parity;
  (c) `any_of` groups are single-key-satisfies-count, so MC's
  mixed-species grid (e.g. 2 oak + 2 cherry → crafting table) cannot
  be expressed yet — count-based crafting sums per key, not per tag.
- Faithful source tiles exist locally, unbundled:
  `~/workspace/faithful-ref/{f32,f64}/…/block/cherry_planks.png`
  (plus cherry log/stripped/leaves/door/trapdoor/sign/hanging
  sign/shelf/sapling in both resolutions). Bundling follows Faithful
  License v4 hygiene: needed tiles only, credit + license already in
  each pack, document in `pack.toml`. No tint: cherry planks texture
  is pre-coloured pale pink; do not add to any tint channel.
- Atlas pressure is now real: `BUILTIN_TILE_COUNT = 51` of 64
  (granite/diorite wave took 47–50; the doc comment still says
  0..=39 — stale). 13 tiles remain for spruce/birch/jungle/acacia/
  cherry planks (5) plus everything else in flight. Cherry planks
  itself needs 1 and fits; its family does not. `untinted_tile_mask`
  u64 cap still binds at 64.
- Shared systems still absent: fire spread (odds fields, no engine),
  furnace (fuel_ticks field, no consumer), shape/connection family
  engine, waterlogging, note-block instrument field (no `instrument`
  in `BlockProps`), explosion drop decay, tag system proper
  (`any_of` is the interim), particles (cherry petals), boats.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Species existence | row + item + texture | nothing cherry anywhere | **High** for this block; trivial data once allocated |
| 2 | Map colour trap | 36 TERRACOTTA_WHITE (leaves/sapling 20 COLOR_PINK) | no row; clone would likely copy oak 13 or guess pink | Medium — one wrong constant, caught here |
| 3 | Survival source | cherry grove trees → log → 4 planks | oak-only terrain, no cherry biome/log | **High** — row alone is creative-only |
| 4 | Crafting species wiring | cherry forms → cherry planks; `#planks` in ~20 generic recipes, mixed species OK | engine exists, oak-literal ingredients; `any_of` cannot sum across species | **High, shared** — first species to hit the hardcoded engine |
| 5 | Mining/drops | hand 60 ticks self-drop, axe faster | engine done, no cherry row to feed it | Low — data entry |
| 6 | Flammability/fuel | 5/20, catches from lava; fuel 300 | fields exist, no fire/furnace engine | Medium, shared |
| 7 | Family shapes | 416 states (+64 shelf), hanging sign from stripped logs | oak slab 2 states only; no shape engine | Medium, shared |
| 8 | Atlas headroom | — | 51/64 tiles; 5 plank species in this wave alone | Medium — family wave needs growth past 64 first |
| 9 | Species duplication | 13 plank species, data-driven in MC | hand-written arms in registry/items/meshing/packs/recipes | **High architectural** (spruce §4.1, now with recipe arms too) |

## 4. Parity plan

### 4.1 Species strategy (unchanged recommendation, stronger evidence)

Spruce §4.1 recommended one const species-descriptor table
(species key, map_color, flammability, fuel, log/leaves/planks keys,
tile names) generating registry rows, items, tiles and recipes.
Cherry strengthens it: map colours are now 13/34/36 across three
species with no derivable pattern, and crafting adds a fifth
hand-written touchpoint (recipe literals) that oak-only code already
got wrong for any second species. If the descriptor was deferred at
spruce, cherry is where hand-cloning starts compounding; recommend
landing it before or with the first non-oak planks implementation,
whichever species that is. Descriptor must carry per-part map colour
(planks/log 36 vs leaves/sapling 20 for cherry — one species-level
colour is insufficient).

### 4.2 Cherry planks itself — S, data entry once ids are allocated

1. Registry: 1 state, `opaque_cube` hardness 2 axe; props blast 3,
   map_color **36**, sound Wood, ignite/burn 5/20, drop
   `zc:cherry_planks`, requires_correct_tool false, spawn_surface
   true, friction/push defaults.
2. Item: `fuel_block` 300 ticks, stack 64, places the state.
3. Meshing/packs: 1 tile, all faces, **no tint**; bundle Faithful
   `cherry_planks.png` into faithful-32x and faithful-64x with
   pack.toml entries (license hygiene as oak).
4. Crafting (minimum for `--`): species recipe
   any_of [cherry_log, cherry_wood, stripped_cherry_log,
   stripped_cherry_wood] ×1 → 4 cherry_planks, needs_table false —
   requires cherry_log item to exist (sequence with/after cherry_log
   report). Generic recipes (crafting table, stick, wooden tools)
   must accept cherry planks: interim `any_of` per recipe listing
   all implemented plank species, accepting the mixed-species-sum
   limitation explicitly until tag ingredients land; do **not** add
   cherry logs to oak's `LOGS` group.
5. No behaviour code. Mining, loot, blast, piston, spawn consume
   existing data paths.

### 4.3 Allocation needs (claiming NO ids — main agent ledger assigns)

- This block: 1 block state id, 1 tile id, 1 item id.
- Family later: 416 state ids (480 with shelf), ~11 item ids
  (slab/stairs/fence/gate/door/trapdoor/plate/button/sign/hanging
  sign/boat; chest boat +1), tiles at least planks (shared
  slab/stairs/fence/gate/plate/button), door bottom, door top,
  trapdoor, sign, hanging sign, shelf — exact count depends on
  shape-engine UV design. Atlas must grow past 64 + widen tint mask
  before the family wave; with 13 tiles left and five plank species
  in the current wave, that decision is this wave's, not the
  family's.
- Cherry log/leaves/sapling are separate blocks/reports; planks
  `--` needs at minimum cherry_log + the §4.2.4 recipe.

### 4.4 Tests (exact assertions, when implemented)

- Row: hardness 2, blast 3, **map_color 36** (assert explicitly —
  regression guard against pink/oak copy), ignite/burn (5,20), drop
  self, tool axe, requires_correct_tool false; descriptor test that
  oak/spruce/cherry planks differ only in key/map_color/tile.
- Mining: hand 60 ticks drops 1; wooden axe 30; diamond axe 8.
- Crafting: each of the four cherry log forms → 4 cherry_planks;
  cherry_log does **not** yield oak_planks and oak_log does not
  yield cherry_planks; crafting table and stick accept 4/2 cherry
  planks; cherry slab recipe (when family lands) rejects oak
  planks. Mixed-species generic crafting documented as known-fail
  until tag ingredients.
- Fuel (when furnace lands): 1 cherry planks = 300 ticks = 1.5
  smelts.
- Texture: both packs resolve cherry_planks tile, not `missing`,
  and tile is untinted.

## 5. Architecture blockers

- **B1 (shared, now concrete): crafting tag ingredients.** The
  count-based `RECIPES`/`any_of` model cannot express `#planks`
  with mixed species, and every generic recipe is an oak literal.
  Cherry planks row is blocked by none of this; its `--`
  (obtainable + usable like MC) is blocked by cherry_log + recipe
  wiring, and full parity by tag-sum crafting.
- **B2 (decision): species descriptor vs hand-cloning** (§4.1),
  including per-part map colours. Five plank species are being
  studied in one wave; implementing them as five hand clones across
  five touchpoints each is the expensive path.
- **B3 (shared): fire engine, furnace, connection-shape/
  waterlogging engine, atlas growth past 64 + tint-mask widening,
  instrument field, explosion drop decay.** None block the row.
- **B4 (worldgen): no cherry grove biome/tree, no petal particles.**
  Renewable-source parity needs biome + cherry tree generation
  (wide canopy, hanging leaves shape differs from oak) — separate
  terrain work. Planks can ship creative/crafting-first if owner
  accepts source lag, with `--` criteria saying so explicitly.

## 6. Open questions for owner

1. Species descriptor now (recommended, §4.1), or hand-clone the
   five wave planks and refactor after? Cherry's map colour 36 vs
   leaves 20 is the kind of per-part data the descriptor must hold.
2. Crafting interim: `any_of` plank-species lists per generic
   recipe (mixed-species sums still fail), or pull tag ingredients
   forward before implementing non-oak planks?
3. Scope: cherry planks row+item+texture+recipe only (needs
   cherry_log item pulled forward), or row-only creative until the
   cherry_log wave?
4. Cherry grove worldgen timing vs crafting: which source path
   makes cherry survival-real first? (Grove is rare in MC — faithful
   rarity vs findability on our small terrain is an owner call.)
5. Shelf (64 states, recipe now dump-verified as 6 stripped logs):
   in family scope or deferred until powered/side_chain behaviour
   is verified?

## Uncertainty flags

- Map colour 36 TERRACOTTA_WHITE is Wiki-sourced (Planks infobox
  enumeration + map-colour table), not dump-sourced —
  minecraft-data carries no map colour. Two Wiki surfaces agree;
  treat as verified but note provenance. Leaves/sapling 20
  COLOR_PINK from the same table.
- Flammability 5/20 and fuel 300 (and family fuel values) are
  generic overworld-planks values from Wiki/oak template, not
  cherry-specific dump fields; crimson/warped prove species can
  differ, so verify if a cherry-specific source appears.
- minecraft-data recipes dump lists only cherry_log→planks; the
  wood/stripped variants are Wiki-sourced. Hanging-sign and shelf
  recipes *are* dump-verified (stripped logs, not planks).
- Family flammability/map colour assumed uniform 5/20 / 36;
  verify per block (sign, hanging sign, shelf, button, plate).
- Cherry leaves sapling drop rate, petal-particle mechanics, and
  structure-loot/worldgen placement of cherry planks not verified
  here — belong to leaves/worldgen reports.
- Shelf powered/side_chain behaviour unverified; only its recipe
  and state count are dump-confirmed.

## Size estimate

Planks itself: **S** (1 state + 1 item + 1 tile + 1 recipe, zero
behaviour code). Crafting tag-sum + species descriptor: **M shared**,
pays for all 13 species. Family: **L shared** shape engine, then
per-species data. Cherry grove worldgen: **M terrain**, separate.
