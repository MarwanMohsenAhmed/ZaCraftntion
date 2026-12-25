# mangrove_planks — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json`, `items.json`, `recipes.json`, local dump — all mangrove
rows and recipes below dump-verified), Minecraft Wiki (Planks, Mangrove
Swamp, Mangrove Propagule, Mangrove Roots),
`docs/blocks/analysis/spruce_planks.md` (format/template species) plus
the birch/dark_oak reports' cross-verified map-color column, our code at
HEAD `f2f4ad1`. Headline: the planks row itself is mechanically identical
to oak/spruce except map color **28 COLOR_RED** and texture — but
mangrove is the first species whose *source chain* is not "sapling →
tree → log": there is no mangrove sapling, the tree grows from a hanging
**propagule** on arching **roots** over mud/water in a biome we do not
have. The block is S; making it survival-obtainable like Minecraft is
the most expensive source chain of any planks species so far.

## 1. Minecraft spec

### 1.1 The block itself

| Property | Value |
|---|---|
| States | **1** (no properties; block id 22, state id 26 in 26.1 dump) |
| Hardness | **2.0** |
| Blast resistance | **3.0** |
| Tool | **axe** (`mineable/axe`); **no correct-tool requirement** — drops itself by hand or anything |
| Break time | hand 60 ticks (3.0 s); wooden axe 30; stone 15; copper 12; iron 10; diamond 8; netherite 7; gold 5 (`ceil(hardness × 30 / speed)`) |
| Drops | 1× mangrove_planks item (stack 64, dump item 44); explosion drop decay per JE rules |
| Opacity / light | opaque, filterLight 15, emission 0; suffocates, valid mob-spawn surface, redstone conductor like any opaque cube |
| Collision/selection | full cube |
| Flammability | **ignite odds 5, burn odds 20**; catches fire from lava (overworld species; crimson/warped are the non-flammable exception; the log itself does *not* catch from lava in JE — planks do). Not in the dump — generic-planks Wiki value, flagged §6 |
| Fuel (item) | **300 ticks** (15 s = 1.5 smelts); family: slab 150, stairs/fence/gate/trapdoor/plate 300, door/sign 200, button 100, boat 1200. Generic-planks values, flagged §6 |
| Map color | **28 COLOR_RED** — verified against the species column cross-checked in birch_planks.md §1.1 and dark_oak_planks.md §1.1 (oak 13 WOOD, spruce 34 PODZOL, birch 2, jungle 10, acacia 15, dark oak 26, **mangrove 28**, cherry 36, pale oak 14). The reddish-brown texture tempts 26 COLOR_BROWN (dark oak) or 34 PODZOL; both wrong. Wiki-sourced, not in dump — flagged §6 |
| Sound group | wood |
| Note block instrument | bass |
| Friction | 0.6 (default) |
| Piston | push reaction NORMAL |
| Tags | `#minecraft:planks` (block + item), `mineable/axe` |
| Renewable | yes, but only via the propagule chain (§1.3) |
| Worldgen | never terrain; mangrove swamp trees give logs, not planks; no village type uses mangrove planks in JE (flagged §6 — verify before any structure work) |

### 1.2 Crafting

- **1 mangrove_log / mangrove_wood / stripped_mangrove_log /
  stripped_mangrove_wood → 4 mangrove_planks**, shapeless, 2×2 grid OK.
  Dump `recipes.json` lists only the mangrove_log variant (item 142 →
  4× item 44) — same dump limitation as spruce; Wiki confirms all four
  matching log/wood forms. **Mangrove roots and muddy mangrove roots do
  NOT convert to planks** — they are not logs; a player chopping a whole
  mangrove tree gets planks only from the trunk above the roots.
- Species-specific recipes (dump-verified shapes, same as oak/spruce):
  slab 3→6; stairs 6→4; fence 4 planks + 2 stick →3; fence gate
  2 planks + 4 stick →1; door 6→3; trapdoor 6→2; pressure plate 2→1;
  button 1→1 shapeless; sign 6 + 1 stick →3; hanging sign 6 stripped
  mangrove log + 2 chain →6; boat 5→1; chest boat = boat + chest;
  wood 4 log →3; stripped wood 4 stripped log →3.
- **Shelf recipe now dump-verified** (spruce report left it open):
  6 stripped mangrove log in two rows of 3 → **6 mangrove_shelf**.
  Powered/side_chain behaviour still unverified — own report later.
- **Tag recipes**: mangrove planks satisfy `#minecraft:planks`
  everywhere oak does. The dump expands tag recipes per species, and
  the mangrove expansion is concrete proof of the set: crafting table
  (4), chest (8), stick (2→4), wooden sword/pickaxe/axe/shovel/hoe
  (and wooden spear, 26.1), beds ×16 colours (3), bookshelf (6),
  chiseled bookshelf (6 + 3 slab), barrel (6 + 2 slab), beehive (6),
  bowl (3→4), cartography/fletching tables (4), grindstone (2),
  jukebox (8), loom (2), note block (8), piston (3), shield (6),
  smithing table (4), tripwire hook (1). Mangrove adds no new recipe
  *shapes*; it adds one more species the `#planks` tag must resolve
  across — and our current crafting hardcodes `zc:oak_planks` in every
  one of these slots (§2).

### 1.3 The source chain: propagule, roots, mangrove swamp (the mangrove difference)

Every other studied species: sapling item → planted on dirt/grass →
tree (trunk on ground) → logs → planks. Mangrove breaks all three
steps:

- **No sapling.** The propagule replaces it. `mangrove_propagule`:
  **40 states** (age 0–4 × hanging × stage 0–1 × waterlogged),
  hardness 0, filterLight 0, item stack 64 (dump). It generates
  **hanging under mangrove leaves**, aging 0→4 while hanging; the
  player harvests it (breaks it) to get the item — mangrove leaves do
  not drop propagules the way oak leaves drop saplings (flagged §6:
  exact drop conditions by age/hanging to verify in the propagule
  report; compost chance also unverified here).
- **Planting/growth**: a propagule is planted on mud/dirt-family ground
  (also plantable underwater on suitable ground — exact support list
  for its own report), grows through stage 0→1 (bonemeal works), then
  into a full mangrove tree. It can also be re-hung under leaves.
- **Roots**: the tree does not sit on the ground. `mangrove_roots`
  (**2 states**, waterlogged; hardness/blast **0.7/0.7**, axe,
  filterLight **1** — light passes almost freely, dump-verified) form
  an arching root system above mud/shallow water, trunk rising from
  the roots. Roots are waterloggable, have a non-full-cube model
  (own report), and drop themselves. `muddy_mangrove_roots`
  (**3 states**, axis x/y/z; 0.7/0.7, **shovel**, opaque filterLight 15)
  forms where roots grow into mud, and is also craftable:
  **1 mud + 1 mangrove_roots → 1 muddy_mangrove_roots** shapeless
  (dump-verified). Neither roots variant yields planks or (verify in
  own report) counts as log fuel/tag member.
- **Biome**: mangrove swamp — warm, shallow water over mud, mangrove
  trees with hanging propagules, mud/mud-brick source. This is a
  terrain + mud + water-edge generation package, not a tree feature
  dropped into forest. `mangrove_leaves`: 28 states (distance ×
  persistent × waterlogged), 0.2/0.2, hoe, filterLight 1 (dump) —
  same state model as oak leaves, different tint/texture.
- **Log family**: mangrove_log / stripped / wood / stripped wood,
  3 axis states each (12 total), hardness/blast **2.0/2.0** (note:
  logs are blast 2, planks blast 3 — dump-verified, easy clone error),
  axe, opaque. Axe-stripping applies as oak.

### 1.4 The mangrove family (26.1 state counts dump-verified)

| Block | States | Hard/Blast | Notes |
|---|---|---|---|
| mangrove_slab | 6 (type × waterlogged) | 2 / 3 | double merges, opaque; single filterLight 0 |
| mangrove_stairs | 80 (facing × half × shape × waterlogged) | 2 / 3 | shape neighbour-derived |
| mangrove_fence | 32 (4 connect bools × waterlogged) | 2 / 3 | collision 1.5 high |
| mangrove_fence_gate | 32 (facing × in_wall × open × powered) | 2 / 3 | redstone + hand open |
| mangrove_door | 64 (facing × half × hinge × open × powered) | 3 / 3 | two-block, hand-openable |
| mangrove_trapdoor | 64 (facing × half × open × powered × waterlogged) | 3 / 3 | climbable over ladder |
| mangrove_pressure_plate | 2 (powered) | 0.5 / 0.5 | any entity incl. items/arrows |
| mangrove_button | 24 (face × facing × powered) | 0.5 / 0.5 | wooden pulse 30 ticks |
| mangrove_sign / wall / hanging / wall hanging | 32 / 8 / 64 / 8 | 1 / 1 | block-entity text; sign item stacks 16 |
| mangrove_shelf | 64 (facing × powered × side_chain × waterlogged) | 2 / 3 | recipe dump-verified §1.2; behaviour not |
| mangrove_boat / chest boat | entity + item, stack 1 | — | not blocks |

Family total excl. shelf/boats: **416 states**, identical to
oak/spruce. All axe-mineable, flammable 5/20 (verify per block in own
reports), map color 28, bass instrument. Source-side relatives are
*additional* to the family: log family 12 states, leaves 28,
propagule 40, roots 2, muddy roots 3, potted propagule 1.

## 2. ZaCraftntion today

- **Mangrove does not exist at all**: no registry row, no item, no
  tile, no pack entry, no log/leaves/propagule/roots, and terrain has
  no swamp of any kind — biomes are Ocean/Plains/Forest/Desert/
  RockyHills (`zc-terrain/src/config.rs`), trees are oak-only
  (`features.rs`), there is no mud block for roots to stand in. Even
  with a planks row added, survival has no source for it: no tree, no
  log, and (§ below) crafting would not accept it anyway.
- **The spruce precedent was hand-cloning, and it worked**: spruce
  planks now exists as `opaque_cube("zc:spruce_planks", 2.0, Axe)`
  (state 172), an `apply_minecraft_props` arm returning map color 34,
  tile 56, `fuel_block(..., 300)` item, Faithful tiles in both packs.
  So the oak template is proven cloneable in an afternoon — and the
  drift risk spruce §4.1 warned about is now live: birch/jungle/
  acacia/cherry/dark_oak/mangrove/bamboo/pale_oak planks are all
  studied-or-queued species waiting on the same four hand-written
  touchpoints (registry row, props arm, item, tile+pack lines).
- **Crafting exists now but is oak-hardcoded**: `zc-items` `RECIPES`
  has the log→planks recipe via an `any_of` group (`LOGS` = 4 oak
  forms — the mechanism a `#planks` tag needs already exists), but
  crafting_table, stick, oak_slab and all wooden tools name
  `zc:oak_planks` literally. A mangrove planks item added today could
  be placed and burned (once a furnace exists) but could not make a
  stick or a crafting table — a visible parity break, not a subtle
  one. This is the first species where "row only" actively misleads.
- Mining/loot need nothing new: `break_ticks`/`resolve_loot` are
  species-agnostic (hand 60 ticks, self-drop from `props.drop`).
- Faithful source tiles exist locally and unbundled, both resolutions:
  `~/workspace/faithful-ref/{f32,f64}/…/block/mangrove_planks.png`
  plus log/stripped/log_top, leaves, door top/bottom, trapdoor, sign,
  hanging sign, shelf, propagule (+hanging), roots side/top,
  muddy roots side/top. Bundling follows Faithful License v4 hygiene:
  only needed tiles, credit + license copy already in each pack,
  document in `pack.toml`. Note roots/propagule tiles are animated
  upstream (`.png.mcmeta` present) — first-frame rule applies as with
  water/lava/lantern.
- Shared systems still absent: fire spread (ignite/burn odds fields
  exist, no engine), furnace (fuel_ticks on item, no consumer),
  shape/connection family engine, waterlogging, note-block instrument
  field (no `instrument` in `BlockProps`), explosion drop decay,
  shaped-grid crafting UI (recipes are count-based `craft_first`).
- **Atlas pressure is now concrete**: 57/64 tiles used
  (`BUILTIN_TILE_COUNT = 57`, pack.toml "56 of 57"), `untinted_tile_mask`
  is u64. Remaining 7 tiles vs pending planks species alone —
  birch, jungle, acacia, cherry, dark_oak, mangrove, bamboo,
  pale_oak = 8 tiles. **The planks wave itself overflows the atlas**
  before any family/log/leaves tile is counted. Atlas growth (and
  widening the tint mask) is no longer "before the family wave"; it
  is before this wave finishes.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Species existence | row + item + texture | nothing mangrove anywhere | **High** for this block; trivial data once allocated |
| 2 | Survival source | mangrove swamp → propagule → rooted tree → log → 4 planks | no swamp/mud/propagule/roots/log; oak-only terrain | **High** — hardest source chain of any planks; row alone is creative-only |
| 3 | `#planks` tag in crafting | mangrove accepted in ~25 generic recipes (dump §1.2) | crafting exists, ingredients hardcoded `zc:oak_planks`; `any_of` mechanism exists unused for planks | **High, shared** — mangrove row without this is visibly broken |
| 4 | Log→planks recipe | 4 log/wood forms → 4 | `any_of` LOGS group is oak-only; no mangrove log item exists | High — needs log family or recipe is dead data |
| 5 | Mining/drops | hand 60 ticks self-drop, axe faster | engine done, no mangrove row to feed it | Low — data entry |
| 6 | Flammability/fuel | 5/20, catches from lava; fuel 300 | fields exist, no fire/furnace engine | Medium, shared |
| 7 | Family shapes | 416 states (+64 shelf) | oak slab 2 states only; no shape engine | Medium, shared |
| 8 | Map color / instrument | **28 COLOR_RED** / bass | map_color field exists; no instrument field | Low — but 28 vs dark-oak 26 is the clone trap |
| 9 | Atlas capacity | — | 57/64 tiles; 8 pending planks species > 7 free tiles | **High architectural** — growth needed mid-wave |
| 10 | Species duplication | 13 plank species, data-driven in MC | oak + spruce hand-cloned across 4 crates; 8 more species queued | **High architectural** — spruce §4.1 decision still open, now with 2 clones to migrate |

## 4. Parity plan

### 4.1 Species strategy + atlas: decide once, before the next clone

Spruce was hand-cloned (§2) — reasonable for one species, but the
queue behind mangrove makes the arithmetic unavoidable: 8 planks
species × 4 touchpoints now, ~15 family blocks × 13 species later,
and the atlas physically cannot hold even the 8 planks tiles.
Recommendation, unchanged from spruce §4.1 but now urgent:

- One const species descriptor table in `zc-registry`: species key,
  map_color (oak 13 / spruce 34 / birch 2 / jungle 10 / acacia 15 /
  dark oak 26 / **mangrove 28** / cherry 36 / pale oak 14 / bamboo
  22+18 / crimson 53 / warped 56), flammability (5/20 overworld, 0/0
  nether), fuel ticks (300 / 0 nether), log/leaves/planks keys, tile
  names, source kind (sapling vs **propagule** vs bamboo vs fungus —
  mangrove is why this field must exist; bamboo/nether are the other
  irregulars needing an escape hatch, not scattered branches).
- Row/item/tile/recipe generation from the descriptor via `const fn`
  builders feeding the existing static tables; `&'static str` keys and
  append-only ids preserved. Generic recipes reference a `#planks`
  `any_of` group generated from the same table — this closes gap 3
  for every species at once and deletes the oak hardcoding.
- Grow the atlas past 64 and widen/replace the u64 `untinted_tile_mask`
  in the same wave, before allocating the 8 pending planks tiles;
  retrofitting tile ids after allocation breaks pack.toml mappings.

Cheaper alternative: hand-clone mangrove like spruce and accept that
birch…pale_oak each repeat it, with atlas growth done standalone.
Cost: the descriptor refactor then migrates 3+ species and every
recipe arm written meanwhile. Recommend descriptor + atlas now,
while only oak/spruce exist to migrate.

### 4.2 Mangrove planks itself — S, data entry once ids are allocated

1. Registry: 1 state, `opaque_cube` hardness 2 axe; props blast 3,
   map_color **28**, sound Wood, ignite/burn 5/20, drop
   `zc:mangrove_planks`, requires_correct_tool false, spawn_surface
   true, friction/push defaults.
2. Item: `fuel_block` 300 ticks, stack 64, places the state.
3. Meshing/packs: 1 tile, all faces; bundle Faithful
   `mangrove_planks.png` into faithful-32x and faithful-64x with
   pack.toml entries (license hygiene as oak/spruce).
4. Crafting: add `zc:mangrove_planks` to the generated `#planks`
   `any_of` group (§4.1) — or, if hand-cloning, to every generic
   recipe arm, which is exactly the duplication §4.1 exists to avoid.
   Species recipes (slab/stairs/…/boat) land with their family blocks.
5. No behaviour code. Mining, loot, blast, piston, spawn all consume
   existing data paths.

### 4.3 Source chain sequencing (separate blocks, listed so `--` is honest)

Planks parity (`--`: obtainable + usable like MC) needs, in dependency
order: mangrove log family (12 states, axe-strip, blast 2) for the
recipe; propagule (40 states, hanging/aging/planting/growth) +
roots/muddy roots (2+3 states, waterlogging, non-full model) + mud
for renewable growth; mangrove swamp biome + rooted-tree generation
for natural occurrence. That is three further waves minimum. If the
owner ships planks row+recipe first (creative + log-crafting once log
exists), `--` criteria must state the source lag explicitly, as with
spruce §5/B3 — but mangrove's lag is larger: even the *planting item*
is a 40-state block with its own report.

### 4.4 Allocation needs (claiming NO ids — main agent ledger assigns)

- This block: 1 block state id, 1 tile id, 1 item id.
- Family later: 416 state ids (480 with shelf), ~11 item ids
  (slab/stairs/fence/gate/door/trapdoor/plate/button/sign/hanging
  sign/boat; chest boat +1), tiles at least planks (shared slab/
  stairs/fence/gate/plate/button), door bottom, door top, trapdoor,
  sign, hanging sign, shelf — exact count depends on shape-engine UV
  design.
- Source chain later: log family 12 states / 4 items / ~4 tiles
  (log side/top, stripped side/top; wood reuses side), leaves 28
  states / 1 item / 1 tile, propagule 40 states / 1 item / 2 tiles
  (planted + hanging), roots 2 / 1 / 2 (side/top), muddy roots 3 / 1 /
  2, potted propagule 1 state. Atlas growth (§4.1) must precede all
  of it — current headroom is 7 tiles total.

### 4.5 Tests (exact assertions, when implemented)

- Row: hardness 2, blast 3, **map_color 28** (assert explicitly —
  26 is dark oak), ignite/burn (5,20), drop self, tool axe,
  requires_correct_tool false; descriptor test asserting
  oak/spruce/mangrove planks differ **only** in key/map_color/tile.
- Mining: hand 60 ticks drops 1; wooden axe 30; diamond axe 8.
- Recipe: each of mangrove_log, mangrove_wood, stripped_mangrove_log,
  stripped_mangrove_wood → 4 mangrove_planks; mangrove_roots and
  muddy_mangrove_roots → **no** planks recipe (negative test, the
  mangrove-specific trap); crafting_table and stick accept mangrove
  planks via `#planks` and reject mangrove_log; mangrove slab recipe
  rejects oak planks (species-specific).
- Fuel (when furnace lands): 1 mangrove planks = 300 ticks = 1.5 smelts.
- Texture: both packs resolve mangrove_planks tile, not `missing`.

## 5. Architecture blockers

- **B1 (decision, this wave): species descriptor vs continued
  hand-cloning, plus atlas growth past 64 / tint-mask widening**
  (§4.1). Not code impossibilities — a fork that gets ~8× more
  expensive across the queued planks species, and a hard capacity
  wall (57/64) the wave hits regardless of the descriptor call.
- **B2 (shared): `#planks` tag ingredients** — mechanism (`any_of`)
  exists, data is oak-hardcoded. Mangrove row is blocked by none of
  fire/furnace/shape/waterlogging, but its *usefulness* parity is
  blocked by this one; ship them together.
- **B3 (worldgen/source): no mangrove swamp, mud, propagule, or
  roots.** Renewable-source parity is a biome + rooted-tree package,
  the largest of any planks species. Planks can ship
  creative/crafting-first if owner accepts source lag (§4.3), with
  `--` criteria saying so.
- **B4 (shared, from oak/spruce): fire engine, furnace,
  connection-shape/waterlogging engine, instrument field, explosion
  drop decay.** None block the row; all block full `--`.

## 6. Open questions for owner

1. Species strategy: descriptor-generated rows + atlas growth now
   (recommended, §4.1), or hand-clone mangrove as spruce was cloned
   and pay migration later? Atlas growth is needed either way —
   standalone first, or bundled with the descriptor?
2. Scope: mangrove planks row+item+texture+`#planks` membership only,
   or pull mangrove_log family forward with it so log→planks is
   testable end-to-end (propagule/roots/swamp still deferred)?
3. Source-lag acceptance: is creative/crafting-first mangrove (no
   swamp, no propagule) acceptable as an interim, with `--` withheld
   until the source chain lands — or should mangrove wait behind
   species whose sapling chain is cheaper?
4. Shelf (64 states, recipe now dump-verified): in family scope or
   deferred until powered/side_chain behaviour is verified?
   (Recommend defer.)

## Uncertainty flags

- Map color 28 COLOR_RED is Wiki-sourced via the birch/dark_oak
  cross-verified column, not present in minecraft-data dump; re-verify
  against Mojang data report when pulled.
- Flammability 5/20, fuel 300 (and family fuel values), bass
  instrument, sound group: generic-planks Wiki values, not in dump.
- Log/wood/stripped → planks variants beyond mangrove_log are
  Wiki-sourced; dump lists only mangrove_log → 4.
- Propagule details deferred to its own report and **not** verified
  here: exact harvest/drop conditions by age and hanging state,
  planting support list (mud/dirt/clay/underwater), compost chance,
  bonemeal growth odds, bee-nest generation on mangrove trees.
- Roots flammability/fuel/tag membership and non-full-cube model
  extents unverified here; only hardness/blast/filterLight/waterlogged
  are dump-verified. Muddy-roots crafting (mud + roots) is
  dump-verified; natural formation rules are not.
- "No JE structure uses mangrove planks" is from memory of village
  palettes, not dump-verified.
- Family flammability 5/20 and map color 28 assumed uniform across
  mangrove variants; verify per block (sign/button/plate especially).
- Explosion drop decay and lava-ignition exact mechanics belong to
  fire/explosion reports, not re-derived here.

## Size estimate

Planks itself: **S** (1 state + 1 item + 1 tile + tag membership, zero
behaviour code). Species descriptor + atlas growth: **M shared**,
pays for all 13 species and unblocks the tile wall. Source chain
(propagule + roots + mud + swamp + rooted tree): **L**, largest of any
planks species — separate waves. Family: **L shared** shape engine,
then per-species data.
