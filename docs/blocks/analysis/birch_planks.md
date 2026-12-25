# birch_planks — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json`, `items.json`, `recipes.json`, local dump), Minecraft Wiki
(Planks — map-color table), `docs/blocks/analysis/oak_planks.md` and
`spruce_planks.md` (template + species-descriptor question), our code at
HEAD `a8f8b39` (wave-2 core landed: log family, leaves decay, crafting,
axe-strip; spruce studied but **not implemented**). Headline:
birch_planks is mechanically identical to oak/spruce planks except map
color and texture — and it is species #3, the exact point where the
spruce report said hand-cloning stops being cheap. Since spruce was
never actually cloned, the descriptor refactor is still at its cheapest:
only oak exists to migrate, and one descriptor table can land oak +
spruce + birch together.

## 1. Minecraft spec

### 1.1 The block itself

| Property | Value |
|---|---|
| States | **1** (no properties; block id 15, state id 17 in 26.1 dump) |
| Hardness | 2.0 |
| Blast resistance | 3.0 (dump `resistance`) |
| Tool | axe (`mineable/axe`); **no correct-tool requirement** — drops itself by hand or anything |
| Break time | hand 60 ticks (3.0 s); wooden axe 30; stone 15; copper 12; iron 10; diamond 8; netherite 7; gold 5 (`ceil(hardness × 30 / speed)`) |
| Drops | 1× birch_planks item (item id 38, stack 64; dump `drops: [38]`); explosion drop decay per JE rules |
| Opacity / light | opaque, filterLight 15, emission 0; suffocates, valid mob-spawn surface, redstone conductor like any opaque cube |
| Collision/selection | full cube |
| Flammability | **ignite odds 5, burn odds 20**; catches fire from lava (overworld species; crimson/warped are the non-flammable exception) |
| Fuel (item) | **300 ticks** (15 s = 1.5 smelts); family: slab 150, stairs/fence/gate/trapdoor/plate 300, door/sign 200, button 100, boat 1200 |
| Map color | **2 SAND** — verified, see below. Oak is 13 WOOD, spruce 34 PODZOL |
| Sound group | wood |
| Note block instrument | bass |
| Friction | 0.6 (default) |
| Piston | push reaction NORMAL |
| Tags | `#minecraft:planks` (block + item), `mineable/axe` |
| Renewable | yes (birch trees, forest/birch forest/old-growth birch forest; tall birch variants) |
| Worldgen | village buildings etc.; never terrain |

**Map color verification (asked: "birch is 12?"):** No. 12 is WATER.
The Wiki Planks infobox lists species map colors in order — oak 13
WOOD, spruce 34 PODZOL, **birch 2 SAND**, jungle 10 DIRT, acacia 15
COLOR_ORANGE, dark oak 26 COLOR_BROWN, mangrove 28 COLOR_RED, cherry
36 TERRACOTTA_WHITE, pale oak 14 QUARTZ, bamboo 22 COLOR_LIGHT_GRAY,
bamboo mosaic 18 COLOR_YELLOW, crimson 53, warped 56 — and the Map
art color table independently lists birch planks/log(vertical)/
stripped/wood/sign/plate/trapdoor/stairs/slab/fence/gate/door/shelf
under `2 SAND` (RGB 247,233,163). minecraft-data `blocks.json` carries
no map-color field at all, so this is Wiki-sourced, cross-checked two
ways on the Wiki; not dump-verifiable. Note the birch *log side* is
14 QUARTZ (axis-dependent, like oak) — that belongs to birch_log's
report; planks are uniformly 2.

### 1.2 Crafting

- **1 birch_log / birch_wood / stripped_birch_log / stripped_birch_wood
  → 4 birch_planks**, shapeless, 2×2 grid OK. (Local `recipes.json`
  lists only `ingredients: [136]` = birch_log → 4 birch_planks; the
  wood/stripped variants are Wiki-confirmed, same dump limitation
  flagged in the spruce report. §6.)
- Species-specific recipes (exact, same shapes as oak/spruce): slab
  3→6; stairs 6→4; fence 4 planks + 2 stick →3; fence gate 2 + 4
  stick →1; door 6→3; trapdoor 6→2; pressure plate 2→1; button 1→1
  shapeless; sign 6 + 1 stick →3; hanging sign 6 stripped log + 2
  chain →6; boat 5→1; chest boat = boat + chest.
- **Tag recipes**: birch planks satisfy `#minecraft:planks` everywhere
  oak does — crafting table (4), chest (8), stick (2→4), wooden tools,
  bed, bookshelf, barrel, beehive, jukebox, note block, piston (3),
  shield, loom, cartography/fletching tables, grindstone, chiseled
  bookshelf, tripwire hook, bowl. No new recipe *shapes*; birch is
  further proof the tag must resolve across species (see §2 — ours
  currently does not).

### 1.3 The birch family (26.1 state counts verified in dump)

| Block | States | Hard/Blast | Notes |
|---|---|---|---|
| birch_slab | 6 (type × waterlogged) | 2 / 3 | double merges, opaque; single filterLight 0 |
| birch_stairs | 80 (facing × half × shape × waterlogged) | 2 / 3 | shape neighbour-derived |
| birch_fence | 32 (4 connect bools × waterlogged) | 2 / 3 | collision 1.5 high |
| birch_fence_gate | 32 (facing × in_wall × open × powered) | 2 / 3 | redstone + hand open |
| birch_door | 64 (facing × half × hinge × open × powered) | 3 / 3 | two-block, hand-openable |
| birch_trapdoor | 64 (facing × half × open × powered × waterlogged) | 3 / 3 | climbable over ladder |
| birch_pressure_plate | 2 (powered) | 0.5 / 0.5 | any entity incl. items/arrows |
| birch_button | 24 (face × facing × powered) | 0.5 / 0.5 | wooden pulse 30 ticks |
| birch_sign / wall / hanging / wall hanging | 32 / 8 / 64 / 8 | 1 / 1 | block-entity text; sign item stacks 16 |
| birch_shelf | 64 (facing × powered × side_chain × waterlogged) | 2 / 3 | new in 26.1; recipe/behaviour not verified here — own report later |
| birch_boat / chest boat | entity + item, stack 1 | — | not blocks |

Family total excl. shelf/boats: **416 states**, identical to oak and
spruce. All axe-mineable, flammable 5/20 (verify per block in own
reports), map color 2 SAND, bass instrument.

## 2. ZaCraftntion today

- **Birch does not exist at all**: no registry row, item, tile, pack
  entry, log/leaves/sapling; terrain grows oak only, no birch forest
  biome. Identical position to spruce — neither species #2 nor #3 has
  landed, so no cloning debt exists yet.
- The oak template is complete for the row: `opaque_cube("zc:oak_planks",
  2.0, Axe)` + `apply_minecraft_props` arm (blast 3, map 13, wood
  sound, ignite/burn 5/20, drop self, spawn surface; slab shares the
  arm with drop/spawn exceptions) in `zc-registry/src/builtin.rs`
  (168 builtin states); item `fuel_block("zc:oak_planks", …, 300)` in
  `zc-items`; mining/loot species-agnostic via
  `break_ticks`/`resolve_loot`; Faithful 32x/64x `oak_planks.png`
  bundled.
- **Crafting now exists but is oak-hardcoded** — this is new since the
  spruce report and it is the sharpest birch-relevant finding.
  `zc-items/src/lib.rs` `RECIPES`: log→planks uses an `any_of` group,
  but the group is `LOGS` = the four *oak* log forms only, and every
  generic recipe pins the literal ingredient `"zc:oak_planks"`
  (crafting_table 4, stick 2, wooden tools). There is no `#planks`
  tag resolution. Adding birch (or spruce) planks as a row alone
  therefore yields a block that cannot be crafted from birch logs and
  cannot substitute in any generic recipe — visibly wrong the moment a
  player holds birch planks next to a crafting recipe. The `any_of`
  mechanism is exactly the right shape for tag ingredients; it is
  just not yet fed a species-spanning group, and `ingredients` entries
  cannot express "any planks ×4" at all (count >1 from a mixed-species
  pool — MC allows 2 oak + 2 birch for a crafting table).
- Faithful source tiles exist locally, unbundled:
  `~/workspace/faithful-ref/{f32,f64}/…/block/birch_planks.png` (plus
  birch log/leaves/door/trapdoor/sign/shelf/stripped). Bundling under
  Faithful License v4 hygiene: only needed tiles, credit + license
  already in each pack, document in `pack.toml`.
- Shared systems still absent (same as oak/spruce): fire spread (odds
  fields exist, no engine), furnace (fuel_ticks on item, no consumer),
  shape/connection family engine, waterlogging, note-block instrument
  field (no `instrument` in `BlockProps`), explosion drop decay.
- Atlas: packs hold 46 (32x) / 50 (64x) tile files against the
  64-tile capacity and u64 `untinted_tile_mask` cap — birch planks
  needs 1 tile; the family does not fit alongside other waves without
  atlas growth.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Species existence | row + item + texture | nothing birch anywhere (spruce likewise) | **High** for this block; trivial data once allocated |
| 2 | Survival source | birch trees → log → 4 planks | oak-only terrain; birch_log doesn't exist | **High** — row alone is creative-only |
| 3 | Crafting source recipe | any of 4 birch log forms → 4 | `any_of` group is oak-logs-only; no birch recipe | High — mechanism exists, data doesn't |
| 4 | `#planks` tag in generic recipes | any species, mixed pools allowed | literal `"zc:oak_planks"` pinned; no mixed-pool count | **High, architectural** — birch/spruce planks would be second-class ingredients |
| 5 | Mining/drops | hand 60 ticks self-drop, axe faster | engine done, no birch row to feed it | Low — data entry |
| 6 | Flammability/fuel | 5/20, catches from lava; fuel 300 | fields exist, no fire/furnace engine | Medium, shared |
| 7 | Family shapes | 416 states (+64 shelf) | oak slab 2 states only; no shape engine | Medium, shared (oak §4.2) |
| 8 | Map color / instrument | **2 SAND** / bass | map_color field exists; no instrument field | Low — but map 2 is the field a clone of oak (13) or spruce (34) gets wrong |
| 9 | Species duplication risk | 13 plank species, data-driven in MC | oak hand-written in registry/items/meshing/packs + recipes | **High architectural** — §4.1; birch is the deadline the spruce report named |

## 4. Parity plan

### 4.1 Species descriptor — do it now, land oak+spruce+birch in one move

The spruce report (§4.1) recommended a const species descriptor table
and warned the alternative was "refactor when birch arrives, paying
migration for two species". Birch has arrived, but spruce was never
cloned, so the bill is still one species (oak) — this is the last
cheap moment. Recommendation stands, strengthened:

- One const descriptor table (in `zc-registry`): species key,
  map_color (oak 13 / spruce 34 / **birch 2** / jungle 10 / acacia 15 /
  dark oak 26 / mangrove 28 / cherry 36 / pale oak 14 / bamboo 22+18 /
  crimson 53 / warped 56 — full column verified §1.1), flammability
  (5/20 overworld, 0/0 nether), fuel ticks (300 / 0 nether),
  log/leaves/planks keys, tile names. Bamboo irregularity (planks from
  block of bamboo, mosaic variant) gets an escape-hatch field, not
  scattered branches.
- `const fn` builders generate registry rows, item entries, and tile
  mappings into the existing static tables — `&'static str` keys and
  append-only ids preserved; no runtime-owned keys.
- `apply_minecraft_props` wood arms shrink to descriptor lookups; the
  oak planks/slab shared arm (drop + spawn-surface exceptions) becomes
  descriptor data + family-shape rules, not per-species string matches.
- **Recipes generated from the same table** — the part that grew since
  spruce: per-species log-forms→planks `any_of` groups, and generic
  recipes referencing a `#planks` group built from the descriptor.
  This needs one crafting-engine extension regardless of species work:
  a counted any-of ingredient ("any 4 from group, mixed species
  allowed"), since today's `ingredients` pin one key and `any_of`
  semantics for count>1 mixed pools are unproven. Pin that semantics
  with a test (2 oak + 2 birch → crafting table) before generating
  recipes on top of it.
- One table, five consumers (registry / items / meshing+packs /
  recipes / tags). A descriptor test asserting oak/spruce/birch rows
  differ **only** in key/map_color/tile is the parity guarantee.

If the owner still prefers speed: hand-clone oak→birch (and spruce)
now, accept ~5 hand touchpoints ×2 species plus oak-pinned recipes
needing rework per species, and schedule the descriptor before jungle
(species #4). Not recommended; the recipe pinning means cloning is no
longer just data entry.

### 4.2 Birch planks itself — S, data entry once ids are allocated

1. Registry: 1 state, `opaque_cube` hardness 2 axe; props blast 3,
   map_color **2**, sound Wood, ignite/burn 5/20, drop
   `zc:birch_planks`, requires_correct_tool false, spawn_surface true,
   friction/push defaults.
2. Item: `fuel_block` 300 ticks, stack 64, places the state.
3. Meshing/packs: 1 tile, all faces; bundle Faithful
   `birch_planks.png` into faithful-32x and faithful-64x with
   pack.toml entries (license hygiene as oak).
4. Tag membership `#planks` via descriptor (§4.1); recipes per §4.1.
5. No behaviour code. Mining, loot, blast, piston, spawn all consume
   existing data paths.

### 4.3 Allocation needs (claiming NO ids — main agent ledger assigns)

- 1 block state id (planks), 1 tile id, 1 item id for this block.
  (If spruce+birch land together via descriptor: 2/2/2 plus whatever
  log/leaves rows the owner pulls forward.)
- Family later: 416 state ids (480 with shelf), ~11 item ids
  (slab/stairs/fence/gate/door/trapdoor/plate/button/sign/hanging
  sign/boat; chest boat +1), tiles at least planks (shared slab/
  stairs/fence/gate/plate/button), door bottom, door top, trapdoor,
  sign, hanging sign, shelf variants — exact tile count depends on
  shape-engine UV design; atlas must grow past 64 + widen tint mask
  before the family wave, not during it.
- Birch log/leaves/sapling are separate blocks/reports; planks parity
  (`--`) arguably needs the log→planks recipe, which needs birch_log
  (4 forms × 3 axes = 12 states, map color axis-dependent: side 14
  QUARTZ) to exist. Sequence planks row with or after birch_log.

### 4.4 Tests (exact assertions, when implemented)

- Row: hardness 2, blast 3, **map 2**, ignite/burn (5,20), drop self,
  tool axe, requires_correct_tool false — plus descriptor test: oak/
  spruce/birch differ only in key/map_color/tile.
- Mining: hand 60 ticks drops 1; wooden axe 30; diamond axe 8.
- Recipes: each of birch_log, birch_wood, stripped_birch_log,
  stripped_birch_wood → 4 birch_planks shapeless; crafting_table
  accepts 4 birch, and mixed 2 oak + 2 birch (`#planks` counted
  any-of); rejects birch_log; birch slab recipe rejects oak planks
  (species-specific); oak log recipe never yields birch planks.
- Fuel (when furnace lands): 1 birch planks = 300 ticks = 1.5 smelts.
- Texture: both packs resolve birch_planks tile, not `missing`.

## 5. Architecture blockers

- **B1 (decision, due now): species descriptor vs hand-cloning**
  (§4.1). Spruce report set birch as the refactor deadline; spruce
  not landing kept the cost at one-species migration, but the
  oak-pinned `RECIPES` table means each cloned species now also
  forks crafting data. Decide before implementation, not during.
- **B2 (crafting semantics): counted any-of / mixed-species pools.**
  `#planks` parity needs "any 4, mixed" consumption with a defined
  slot-drain order (replay determinism). Small, but it is an engine
  change in `zc-items`, not data entry — and every future tag
  (`#logs`, `#wool`, …) rides on it.
- **B3 (shared, from oak): fire engine, furnace, connection-shape/
  waterlogging engine, atlas growth.** Birch planks row is blocked by
  none; its `--` (obtainable + usable like MC) is blocked by
  birch_log + B2.
- **B4 (worldgen): no birch forest/birch trees.** Renewable-source
  parity needs biome + birch tree generation (incl. tall birch).
  Separate terrain work; planks can ship creative/crafting-first if
  owner accepts source lag, but `--` criteria must say so explicitly.

## 6. Open questions for owner

1. Species strategy, final call: descriptor-generated rows landing
   oak+spruce+birch together (recommended), or hand-clone spruce+birch
   and refactor at jungle?
2. Scope: birch planks row+item+texture only, or pull birch_log (and
   spruce_log) forward so log→planks→generic-recipe chain is testable
   end-to-end in survival?
3. Mixed-species crafting pools: exact MC behaviour (2 oak + 2 birch
   → table) from the start, or single-species any-of first with mixed
   as a noted deviation? (Recommend exact; drain order must be
   deterministic for replay either way.)
4. Shelf (26.1, 64 states): in family scope or deferred until its
   behaviour is verified? (Recommend defer, as spruce report.)
5. Birch forest worldgen timing vs crafting: which source path makes
   birch survival-real first?

## Uncertainty flags

- Map color 2 SAND is Wiki-sourced (Planks infobox + Map art table,
  agreeing); minecraft-data has no map-color field, and no Mojang data
  generator report was consulted. Confidence high, provenance noted.
  The "12" guess is wrong — 12 is WATER.
- minecraft-data recipes dump lists only birch_log→planks; the
  wood/stripped variants are Wiki-sourced, not dump-verified.
- Family flammability 5/20 and map color 2 assumed uniform across
  birch variants (Map art table lists them under SAND; fire table not
  re-checked per variant) — verify in each block's own report,
  sign/button/plate especially.
- Birch shelf recipe/behaviour unverified.
- Counted any-of mixed-pool behaviour is MC-grid truth; how it maps
  onto our one-key crafting UI (craft priority order in `RECIPES`)
  is a design question, not verified against current viewer code
  beyond `craft_first` reading.
- Explosion drop decay and lava-ignition exact mechanics belong to
  fire/explosion reports, not re-derived here.

## Size estimate

Planks itself: **S** (1 state + 1 item + 1 tile, zero behaviour code).
Species descriptor + counted-any-of crafting: **M shared**, pays for
all 13 species and every future tag. Family: **L shared** shape
engine (oak §4.2), then per-species data.
