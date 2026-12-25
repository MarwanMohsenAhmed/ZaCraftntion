# oak_planks — deep analysis

Wave 2, block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json`, `items.json`, `recipes.json`), Minecraft Wiki (Planks, Fire),
our code at `0e0f9ef`+, `docs/blocks/PHASE0-FOUNDATION.md`. Main agent is
concurrently building the items/mining schema; §4.3 lists exactly what
planks need from it so the interfaces land right first time.

## 1. Minecraft spec

### 1.1 The block itself

| Property | Value |
|---|---|
| States | **1** (no properties; state id 15 in 26.1) |
| Hardness | 2.0 |
| Blast resistance | 3.0 |
| Tool | axe (`mineable/axe`); **no correct-tool requirement** — drops itself broken by hand or anything |
| Break time | hand 3.0 s; wooden axe 1.5 s; stone 0.75 s; iron 0.5 s; diamond 0.375 s; netherite ~0.35 s; gold 0.25 s (`hardness × 1.5 / tool speed`) |
| Drops | 1× oak_planks item (stack 64); explosion drop chance per JE rules |
| Opacity / light | opaque, filterLight 15, emission 0; full light block, suffocates, valid mob-spawn surface, redstone conductor (strong/weak power like any opaque cube) |
| Collision/selection | full cube |
| Flammability | **ignite odds 5, burn odds 20** (overworld planks row of the Fire table; logs are 5/5, leaves 30/60); catches fire from lava. Nether planks are the non-flammable exception — species is data, not family-wide |
| Fuel (item) | **300 ticks** burn (15 s = 1.5 smelts). Family: slab 150, stairs/fence/gate/trapdoor/pressure plate/crafting table/chest 300, door/sign 200, button 100, boat 1200, stick 100 |
| Map color | 13 WOOD |
| Sound group | wood |
| Note block instrument | bass (block underneath determines it) |
| Friction | 0.6 (default) |
| Piston | push reaction NORMAL (pushable, sticky-pullable) |
| Renewable | yes (trees); also bonus-chest loot 1–12 |
| Worldgen | village/shipwreck/mineshaft/etc. structures; never terrain |

### 1.2 Crafting — planks are the game's central ingredient

- **1 oak_log (or wood/stripped variants) → 4 oak_planks**, shapeless, 2×2 grid OK.
  This is the first recipe of survival and the reason planks gate everything.
- minecraft-data 26.1 lists **50 distinct recipe results** consuming the
  oak_planks item specifically, and in JE most of those recipes actually
  accept the **`#minecraft:planks` tag** (any species), expanded per-species
  in the data dump (crafting_table appears 12 times, once per plank species).
  **Tag ingredients are therefore a crafting-engine requirement**, not a
  nicety: without tags, every generic wooden recipe multiplies by species.
- Oak-family recipes (exact): slab 3 planks → 6; stairs 6 → 4;
  fence 4 planks + 2 stick → 3; fence gate 2 planks + 4 stick → 1;
  door 6 → 3; trapdoor 6 → 2; pressure plate 2 → 1; button 1 → 1 (shapeless);
  sign 6 + 1 stick → 3; boat 5 → 1; stick 2 planks → 4;
  crafting table 4 → 1; chest 8 → 1; wooden tools 2–3 planks + sticks.
- Planks also feed: beds (3, any species), bookshelf, barrel, beehive,
  jukebox, note block, piston (3), shield (6 + iron), loom, cartography/
  fletching/smithing tables, grindstone, chiseled bookshelf, tripwire hook, bowl.

### 1.3 The oak family (each its own block/report later; shape/state cost here)

| Block | States | State properties | Hard/Blast | Notes |
|---|---|---|---|---|
| oak_slab | 6 | type top/bottom/double × waterlogged | 2 / 3 | double slab = two singles merged on placement; single slab filterLight 0 (light passes), double opaque |
| oak_stairs | 80 | facing 4 × half 2 × shape 5 × waterlogged | 2 / 3 | shape derived from neighbours on placement/update (straight/inner/outer corners) |
| oak_fence | 32 | N/E/S/W connect bools × waterlogged | 2 / 3 | connects to fences/gates/solid faces; collision 1.5 high (can't jump over), visual post+rails |
| oak_fence_gate | 32 | facing × in_wall × open × powered | 2 / 3 | redstone-openable, hand-openable, in_wall lowers when between walls |
| oak_door | 64 | facing × half upper/lower × hinge × open × powered | 3 / 3 | two-block tall, item places both halves; wooden = hand-openable |
| oak_trapdoor | 64 | facing × half × open × powered × waterlogged | 3 / 3 | hand-openable, climbable when open over ladder, water barrier when closed |
| oak_pressure_plate | 2 | powered | 0.5 / 0.5 | wooden plate triggers on **any entity incl. items/arrows** (stone plate: mobs/players only) |
| oak_button | 24 | face floor/wall/ceiling × facing × powered | 0.5 / 0.5 | wooden button pulse **30 ticks** (stone 20); arrow/trident can hold it |
| oak_sign / wall / hanging | 32 / 8 / 64 / 8 | rotation 16 / facing, waterlogged, attached | 1 / 1 | block entity text (both sides), dye/glow ink |
| oak_boat | — | entity + item, stack 1 | — | rideable entity, chest variant; not a block |

Family-wide: all flammable 5/20 except button/plate/sign (also 5/20 in JE
fire table for wooden variants generally — verify per block in its own
report), all axe-mineable, all bass instrument, map color 13 WOOD,
waterlogging on slab/stairs/fence/trapdoor/sign (not door/gate/plate/button).

## 2. ZaCraftntion today

- Registry: `opaque_cube("zc:oak_planks", 2.0, ToolTag::Axe)` at state id 10
  (`zc-registry/src/builtin.rs:381`) — hardness, tool, opacity 15, full cube,
  collision all already at Minecraft values. **The row is done** for every
  field the current `BlockDef` can express.
- Meshing: tile 12 on all faces; Faithful 32x and 64x `oak_planks.png`
  assigned in both packs. Texture done.
- Slab partial: `zc:oak_slab_bottom/top` ids 21/22, hardness 2 axe, opacity 0,
  correct face occlusion. Missing vs MC: double state, waterlogged,
  merge-on-place, and the double slab's opacity-15/light behaviour.
- Nothing else of the family exists. No crafting, no fuel, no fire spread,
  no items/mining yet (main agent building), TNT blast uses hardness proxy
  (planks hardness 2 < 50 → destroyed at any range inside radius 4; MC blast
  3.0 with falloff is close to that outcome point-blank, wrong at range).
- Terrain never places planks (correct — structures only, none built yet).

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Crafting source | 1 log → 4 planks; 50+ recipes consume planks, mostly via `#planks` tag | no crafting/items | **High** — planks are unobtainable in survival without it; tag ingredients required |
| 2 | Mining/drops | hand 3 s drops self; axe tiers faster | creative instant, no drop | High, shared (items engine in flight) |
| 3 | Flammability | ignite 5 / burn 20, lava ignition | no fire system, no schema field values yet | Medium — field in PHASE0 list; fire engine future; species exception (nether) must be data |
| 4 | Blast resistance | 3.0 | hardness proxy | Medium, PHASE0 field |
| 5 | Fuel value | item burns 300 ticks | no furnace/fuel data | Medium — belongs on **item** def, not block def (see §4.3) |
| 6 | Family shapes | slab 6 / stairs 80 / fence 32 / gate 32 / door 64 / trapdoor 64 / plate 2 / button 24 / signs | slab 2 states only | Medium — one shared connection/shape engine, §4.2 |
| 7 | Metadata | map color 13, sound wood, instrument bass, friction 0.6, push NORMAL | no fields | Low, PHASE0 list; defaults accidentally right except map color/instrument |
| 8 | Double slab | merge, opaque, drops 2 slabs (or 1 double item = 2) | absent | Low-Medium, placement logic in sim |

## 4. Parity plan

### 4.1 Planks row itself — S, mostly data entry into PHASE0 schema
Fill new fields when they land: `blast_resistance 3.0`,
`flammability (5, 20)`, `map_color 13`, `sound_group Wood`,
`instrument Bass`, `friction 0.6`, `push_reaction Normal`,
`drops -> self`, `requires_correct_tool false`, tags: `planks`,
`wooden_blocks`(?), `mineable/axe`. No new state ids, no texture work.

### 4.2 Family = one shared shape/connection engine, bought once
Stairs shape derivation, fence connection bools, gate in_wall, door
two-half placement, trapdoor/plate/button powered states and waterlogging
are **generic mechanisms** reused by every material family (stone, copper,
all 12 wood species…). Build once in behavior (neighbour-update derivation,
registry+world only) + meshing shape boxes + physics collision boxes
(fence 1.5-high collision is the proof collision ≠ visual shape):
- state-id cost per species: slab 6, stairs 80, fence 32, gate 32, door 64,
  trapdoor 64, plate 2, button 24, signs 112 → **~416 states/species**,
  ×12 species ≈ 5k of the 35,723 — append-only allocation must reserve
  per-family blocks, generated tables (PHASE0) not hand rows.
- Waterlogging is a cross-cutting state dimension (fluid-in-block): decide
  once whether it's a state bit per block (MC way) before family wave;
  retrofitting doubles every family state count.
- Door/sign block entities: sign text is the first real block-entity data;
  save format already has tagged sections to extend.

### 4.3 What planks need from the items/mining/crafting work in flight
Flagging for the main agent so interfaces match:
1. **Item def separate from block def**, with `fuel_ticks` on the item
   (planks 300, slab 150, door 200, button 100, boat 1200, stick 100) —
   fuel is an item property in JE data, several fuels aren't blocks.
2. **Tag ingredients** in recipes (`#planks` accepts any species) and
   **shapeless + shaped** recipe kinds; log→4 planks is shapeless 1→4.
3. **Tool speed tiers** for break time (axe speeds: wood 2, stone 4,
   copper 5, iron 6, gold 12, diamond 8, netherite 9) with
   `requires_correct_tool=false` path still dropping.
4. **Block-item placement mapping** incl. multi-state placement rules
   (slab top/bottom/double-merge, stairs facing/half from click point,
   door two halves) — placement context (clicked face + hit position)
   must reach the placement logic, current sim place is face-only.
5. Stack size 64 (boat 1), item entity drop/pickup for mining drops.

### 4.4 Tests (exact assertions, when systems land)
- Recipe: 1 oak_log → 4 oak_planks shapeless in 2×2; crafting_table recipe
  accepts oak/spruce/birch planks (tag) and rejects oak_log.
- Mining: hand break = 60 ticks drops 1; wooden axe = 30 ticks.
- Blast: planks at TNT distance where MC falloff destroys vs survives
  (pin two distances from blast model).
- Fire (when engine exists): ignite/burn odds fields = (5,20); nether
  planks (0,0) regression.
- Slab: place bottom + click top half → double state, opacity 15,
  break drops 2; waterlogged slab keeps water.
- Stairs/fence derivation matrix: straight/inner/outer, fence connect to
  fence/gate/solid, not to leaves/glass.

## 5. Architecture blockers

- **B1 (real, shared): connection-shape + waterlogging state model.**
  Current registry is flat hand-written rows with `BlockShape` enum
  (FullCube/SlabBottom/SlabTop/NonFull…). Stairs/fence/door need
  neighbour-derived state + per-state collision/visual boxes. This is the
  PHASE0 generated-tables + shape-engine decision; planks family is where
  it first bites. Recommendation: generated state tables with per-state
  shape box lists, derivation rules as data (`derives_from_neighbours`
  kind enum) executed by behavior. Do not hand-add 416 oak states.
- **B2 (interface, now): placement context.** Sim placement must carry
  hit position within face + player facing, or slab/stairs/door placement
  parity is impossible later without rework. Cheap to add while items
  engine is open.
- No blockers in meshing/lighting/save for planks itself; atlas tile
  capacity (40/64) will need growth before family textures (door top/bottom,
  trapdoor, sign…) — already known PHASE0 item.

## 6. Open questions for owner

1. Family scope order: slab-complete + stairs + fence first (building
   basics), door/trapdoor/plate/button/sign in redstone-utility wave?
   (Recommend yes.)
2. Boat: entity wave later with other rideables, or pull forward as the
   first rideable? (Recommend later; planks recipe data can exist first.)
3. Fire spread engine timing: flammability data lands with PHASE0 schema
   regardless; engine itself before or after family wave? Wooden builds
   burning down is iconic but destructive — recommend after family, with
   `doFireTick`-style gamerule default ON like MC.

## Size estimate

Planks itself: **S** (row + texture done; PHASE0 field fill + recipe data).
Family: **L shared** (shape/connection/waterlogging engine once, then
per-species data). Gated on items/crafting (in flight) for obtainability.
