# bamboo_mosaic — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json`, `items.json`, `recipes.json`, local dump), Minecraft Wiki
(Bamboo Mosaic / Bamboo Mosaic Slab / Bamboo Mosaic Stairs),
`docs/blocks/analysis/spruce_planks.md` + `oak_planks.md` (template),
`birch_planks.md` (map-color cross-check), our code at HEAD `f2f4ad1`.
Headline: bamboo_mosaic is the bamboo family's one irregular — a
planks-class decorative cube that is **not** planks: it is crafted from
slabs, is not in `#minecraft:planks`, and its entire derived family is
slab + stairs only. Mechanically it is one `opaque_cube` row; the work
is (a) its two prerequisites (bamboo_planks, bamboo_slab) do not exist
here, and (b) a pre-seeded props arm for it in our registry is both
unreachable and wrong (map color), detailed in §2 — exactly the
clone-drift trap the spruce report warned about.

## 1. Minecraft spec

### 1.1 The block itself

| Property | Value |
|---|---|
| States | **1** (no properties; block id 24, state id 28 in 26.1 dump) |
| Hardness | 2.0 |
| Blast resistance | 3.0 |
| Tool | axe (`mineable/axe`); **no correct-tool requirement** — drops itself by hand or anything |
| Break time | hand 60 ticks (3.0 s); wooden axe 30; stone 15; copper 12; iron 10; diamond 8; netherite 7; gold 5 (`ceil(hardness × 30 / speed)`, same table as planks) |
| Drops | 1× bamboo_mosaic item (stack 64; dump `drops: [48]` = own item); explosion drop decay per JE rules |
| Opacity / light | opaque, filterLight 15, emission 0; suffocates, valid mob-spawn surface, redstone conductor like any opaque cube |
| Collision/selection | full cube; same herringbone texture all six faces, no axis/orientation |
| Flammability | **ignite odds 5**, catches fire from lava (Wiki infobox "Flammable Yes (5)"); burn odds **20 assumed** planks-class — not separately verified, see Uncertainty |
| Fuel (item) | **300 ticks** (15 s = 1.5 smelts, Wiki); mosaic slab 150 (0.75 smelts JE), mosaic stairs 300 |
| Map color | **18 COLOR_YELLOW** (Wiki; corroborated by `birch_planks.md`: "bamboo mosaic 18 COLOR_YELLOW", bamboo planks 22 COLOR_LIGHT_GRAY) |
| Sound group | bamboo wood in JE (distinct from generic wood — **unverified here**, see Uncertainty); our `SoundGroup` has only `Wood` |
| Note block instrument | bass |
| Friction | 0.6 (default) |
| Piston | push reaction NORMAL |
| Tags | `mineable/axe`. **Not in `#minecraft:planks`** (tag lists bamboo_planks, not mosaic — Bedrock tag list checked; JE tag dump not in local data, flagged §6): mosaic cannot substitute for planks in sticks/tools/chest/etc. |
| Renewable | yes, via bamboo (jungle/bamboo jungle); never generates naturally as a block |
| Worldgen | none (crafted only) |

### 1.2 Crafting — verified in dump

- **2 bamboo_slab → 1 bamboo_mosaic**, shaped **vertical** column.
  Dump-verified: `recipes.json` result item 48 = `inShape [[280],[280]]`
  (280 = bamboo_slab). Vertical matters: 2 slabs side-by-side
  horizontally is not a recipe. The 1×2 column fits the inventory 2×2
  grid — no crafting table required.
- Full chain (all dump-verified except stripped variant):
  9 bamboo → 1 block of bamboo (`ingredients` ×9 item 270);
  1 block of bamboo → **2** bamboo_planks (shapeless; Wiki adds
  stripped block of bamboo → 2 as well, dump lists only unstripped);
  3 bamboo_planks in a row → 6 bamboo_slab;
  2 bamboo_slab vertical → 1 bamboo_mosaic.
  Net: 1 mosaic ≡ 1 bamboo_planks worth of material
  (3 planks → 6 slabs → 3 mosaic); no material gain/loss vs planks,
  it is a pure pattern conversion. There is **no reverse recipe**
  (mosaic cannot be un-crafted to slabs/planks).
- Mosaic as ingredient — only two recipes in the whole game:
  3 bamboo_mosaic in a row → 6 bamboo_mosaic_slab (dump `[[48,48,48]]`);
  6 bamboo_mosaic stair pattern → 4 bamboo_mosaic_stairs
  (dump `[[48,-,-],[48,48,-],[48,48,48]]`, mirror accepted in JE).
  Both need a crafting table (3-wide).
- No stonecutter recipe (wood family), no smelting (it is fuel, not
  smeltable; bamboo blocks notably do **not** smelt to charcoal).

### 1.3 The mosaic family — slab/stairs only

This is the whole family. Unlike bamboo_planks (full wood set: fence,
gate, door, trapdoor, plate, button, signs, shelf, raft), mosaic has
**no** fence/door/button/plate/sign/shelf variants.

| Block | States (26.1 dump) | Hard/Blast | Notes |
|---|---|---|---|
| bamboo_mosaic | 1 | 2 / 3 | this report |
| bamboo_mosaic_slab | 6 (type top/bottom/double × waterlogged) | 2 / 3 | double merges, opaque, filterLight 15-class; single partial (blocks light JE), waterloggable; fuel 150 |
| bamboo_mosaic_stairs | 80 (facing × half × shape × waterlogged) | 2 / 3 | shape neighbour-derived (straight/inner/outer); fuel 300 |

Family total: **87 states, 3 items, 1 texture** (slab and stairs reuse
the mosaic tile on all faces). All axe, flammable ignite 5, map color
18, bass instrument. Prerequisites outside the family: bamboo_planks
(1 state) and bamboo_slab (6 states) — separate BLOCK-LIST entries
(lines 47 and 627), without which mosaic is uncraftable in survival.

## 2. ZaCraftntion today

- **Nothing bamboo exists**: no registry row, item, tile, pack entry,
  recipe, bamboo plant/block/planks/slab, no jungle/bamboo-jungle
  biome (terrain grows oak only). Grep for `bamboo` across
  registry/items/meshing finds exactly one hit — the trap below.
- **Pre-seeded props arm is dead code and wrong**
  (`zc-registry/src/builtin.rs`, `apply_minecraft_props`): the planks
  arm's guard is `key.ends_with("_planks") || oak_slab_bottom/top`, so
  `zc:bamboo_mosaic` never enters it — yet inside, the map-color match
  already lists `"zc:bamboo_planks" | "zc:bamboo_mosaic" => 2`. Two
  bugs in one: (1) unreachable for mosaic; (2) value **2 is wrong for
  both** — mosaic is 18 COLOR_YELLOW, bamboo planks 22
  COLOR_LIGHT_GRAY (2 is birch SAND, copied). Third trap if the guard
  is naively widened: the arm's drop logic is
  `if key.ends_with("_planks") { key } else { "zc:oak_slab" }`, so
  mosaic would drop **oak slabs**, and `spawn_surface` logic is
  slab-specific. The arm must be restructured (explicit key list or
  descriptor table per spruce §4.1), not just extended.
- The oak/spruce template otherwise fits unchanged:
  `opaque_cube(key, 2.0, Axe)` row; props blast 3 / map 18 / ignite 5 /
  burn 20 / drop self / spawn surface; item `fuel_block(..., 300)`;
  mining/loot already species-agnostic (hand 60 ticks, self-drop).
- Crafting engine now exists (`zc-items` `RECIPES`, landed since the
  spruce report) but is **count-based, not shape-based**: `Recipe` =
  ingredient counts + `any_of` groups + `needs_table` flag. It can
  express `2× bamboo_slab → 1 mosaic, needs_table: false`, but cannot
  distinguish vertical (legal) from horizontal (illegal) placement,
  nor stair-pattern mirroring. All current recipes are oak/stone;
  `#planks` is emulated by `any_of` lists — mosaic must **not** be
  added to any planks `any_of` group.
- Slab precedent: oak slab exists as 2 states (bottom/top,
  `BlockShape::SlabBottom/SlabTop`, opacity 0, no double, no
  waterlogged). No stairs shape/state machinery exists at all
  (no `BlockShape` stair variant, no neighbour-derived shape).
- Faithful source tile exists locally, unbundled, both resolutions:
  `~/workspace/faithful-ref/{f32,f64}/assets/minecraft/textures/block/bamboo_mosaic.png`
  (likewise `bamboo_planks.png`, `bamboo_block*.png`,
  `stripped_bamboo_block*.png`). Bundling follows Faithful License v4
  hygiene already in each pack (needed tiles only, credit + license).
- Atlas pressure: `BUILTIN_TILE_COUNT = 57` of 64 (56 pack files +
  missing), `untinted_tile_mask` u64 cap. Mosaic needs 1 tile and its
  slab/stairs share it — fits; the full bamboo wave (planks, block
  side/top, stripped side/top, mosaic = ~6 tiles) nearly exhausts the
  remaining 7 alongside other species waves. Atlas growth is a
  wave-level blocker, not a mosaic-level one.
- Shared systems still absent: fire spread (odds fields, no engine),
  furnace (fuel_ticks field, no consumer), waterlogging convention,
  connection/shape engine (stairs), note-block instrument field (no
  `instrument` in `BlockProps`), bamboo-wood `SoundGroup` variant,
  explosion drop decay.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Block existence | row + item + texture | nothing bamboo anywhere | **High** for this block; trivial data once allocated |
| 2 | Survival source chain | bamboo → block → 2 planks → slab → mosaic | no bamboo plant/block/planks/slab, no jungle | **High** — row alone is creative-only; mosaic is 4 crafting steps from the plant |
| 3 | Props arm trap | map 18, drop self | pre-seeded arm unreachable for mosaic, map 2 wrong (also wrong for bamboo_planks, should be 22), naive fix drops oak_slab | **High** — silent wrong-data bug waiting for the implementer |
| 4 | Recipe shape | 2 slabs **vertical** only, 2×2 grid OK | count-based recipes: any 2 slabs craft it; `needs_table:false` expressible | Medium — behaviour deviation until grid-shape recipes land |
| 5 | Not-planks semantics | excluded from `#planks`, only slab/stairs recipes consume it | no tag system; `any_of` lists hand-maintained | Medium — one careless `any_of` addition makes mosaic craft sticks/tools |
| 6 | Family shapes | slab 6 states, stairs 80 | oak slab 2-state precedent; no stairs machinery, no double/waterlogged | Medium, shared shape engine (oak §4.2) |
| 7 | Flammability/fuel | ignite 5 (burn 20 assumed), fuel 300/150/300 | fields exist, no fire/furnace engine | Medium, shared |
| 8 | Map color / instrument / sound | 18 / bass / bamboo-wood (unverified) | map_color field exists (wrong pre-seed); no instrument field; `SoundGroup::Wood` only | Low |
| 9 | Mining/drops | hand 60 ticks self-drop, axe faster | engine done, no row to feed it | Low — data entry |

## 4. Parity plan

### 4.1 Fix the props arm first (do not clone it)

Restructure the planks props arm in `builtin.rs` before adding bamboo:
explicit match on full keys (or the species descriptor table from
spruce §4.1, with mosaic as the documented escape-hatch entry —
planks-class props, non-planks tag/recipe behaviour). Correct values:
bamboo_planks map **22**, bamboo_mosaic (+ slab/stairs) map **18**,
drop = own item key for every entry, spawn_surface false only for
bottom slabs. Add a test asserting no two species share a map color
by accident and every `_planks`/mosaic key resolves drop-to-self —
this arm has already drifted once before the block existed.

### 4.2 Bamboo mosaic itself — S, data entry once ids are allocated

1. Registry: 1 state, `opaque_cube("zc:bamboo_mosaic", 2.0, Axe)`;
   props blast 3, map_color **18**, sound Wood (until bamboo-wood
   variant is verified/added), ignite/burn 5/20, drop
   `zc:bamboo_mosaic`, requires_correct_tool false, spawn_surface true.
2. Item: `fuel_block` 300 ticks, stack 64, places the state.
3. Meshing/packs: 1 tile, all faces; bundle Faithful
   `bamboo_mosaic.png` into faithful-32x and faithful-64x with
   pack.toml entries (license hygiene as oak/spruce).
4. Recipe: `2× zc:bamboo_slab → 1 zc:bamboo_mosaic`,
   `needs_table: false` (2×2 column). Document the shape deviation
   (horizontal also crafts) in the recipe comment until grid recipes
   exist. Keep mosaic out of every planks `any_of` group.
5. No behaviour code. Mining, loot, blast, piston, spawn consume
   existing data paths.

### 4.3 Family + prerequisites (sequence, not mosaic scope creep)

- Prerequisites first or same wave: bamboo_planks (row/item/tile,
  map 22) and bamboo_slab (oak-slab-pattern 2 states interim, or full
  6 if slab engine lands first), plus their recipes
  (block→2 planks needs bamboo_block; 3 planks→6 slab, needs_table).
  Without bamboo_block/bamboo plant the chain is still creative-fed —
  `--` criteria must state which link counts as "obtainable".
- Mosaic slab: mirror oak slab pattern (bottom/top interim; double +
  waterlogged with slab engine), item fuel 150, recipe
  `3× mosaic → 6`, needs_table true, shares mosaic tile,
  spawn_surface false for bottom only.
- Mosaic stairs: defer to stairs shape engine (80 states,
  neighbour-derived shape, waterlogged); recipe `6× mosaic → 4`,
  needs_table true, item fuel 300, shares mosaic tile. Do not
  hand-roll a one-off stair shape for mosaic — first stairs species
  pays for the engine, mosaic should not be it unless owner orders
  bamboo-first.

### 4.4 Allocation needs (claiming NO ids — main agent ledger assigns)

- This block: 1 block state id, 1 tile id, 1 item id.
- Family: slab 6 state ids (2 interim) + 1 item, stairs 80 state ids
  + 1 item, **0 extra tiles** (shared mosaic tile).
- Prerequisites (their own reports): bamboo_planks 1/1/1,
  bamboo_slab 6/1/0 (shares planks tile), bamboo_block 3 states
  (axis) + 1 item + 2 tiles, stripped likewise. Full bamboo wave
  ≈ 6 tiles against 7 atlas slots left — atlas growth past 64 +
  tint-mask widening should be scheduled with/before that wave.

### 4.5 Tests (exact assertions, when implemented)

- Row: hardness 2, blast 3, map **18** (and bamboo_planks map 22 —
  regression test for the pre-seed bug), ignite/burn (5,20), drop
  self (explicitly **not** `zc:oak_slab`), tool axe,
  requires_correct_tool false.
- Mining: hand 60 ticks drops 1; wooden axe 30; diamond axe 8.
- Recipe: 2 bamboo_slab → 1 mosaic without table; 1 slab fails;
  2 bamboo_planks fails (slabs only); mosaic does **not** satisfy
  stick/crafting-table planks recipes; 3 mosaic → 6 mosaic slab
  (table); 6 mosaic → 4 mosaic stairs (table, when stairs land).
- Fuel (when furnace lands): mosaic 300, mosaic slab 150,
  mosaic stairs 300 ticks.
- Texture: both packs resolve bamboo_mosaic tile, not `missing`;
  slab/stairs resolve the same tile.

## 5. Architecture blockers

- **B1 (this block, data): the props-arm trap** (§2/§4.1) —
  unreachable guard + wrong map colors + oak_slab drop fallback.
  Cheap to fix now, silent corruption if cloned. Also evidence for
  the spruce §4.1 descriptor decision: mosaic is the escape-hatch
  case that descriptor must represent as data.
- **B2 (shared): recipe grid shapes.** Count-based `Recipe` cannot
  express vertical-only (mosaic), row-only (slabs), or stair pattern
  + mirroring. Mosaic is the smallest recipe where shape is the
  *only* distinguishing feature — good test case when grid crafting
  lands; until then accept + document deviation, or owner may prefer
  `needs_table: true` as a closer-feeling approximation (still wrong:
  JE allows 2×2).
- **B3 (shared): slab completeness + stairs shape engine +
  waterlogging** for the 86 family states; **atlas growth** for the
  bamboo wave as a whole; **fire/furnace engines** for
  flammability/fuel parity; **bamboo source** (plant, block,
  jungle biome) for survival obtainability.

## 6. Open questions for owner

1. Sequence: mosaic row+item+tile+recipe in the same wave as
   bamboo_planks + bamboo_slab (recommended — otherwise uncraftable),
   or mosaic alone creative-first?
2. Recipe deviation: accept count-based `2 slabs → mosaic` (horizontal
   also works, no table) until grid crafting, or hold the recipe?
3. Slab interim: oak-pattern 2 states (bottom/top) for bamboo +
   mosaic slabs now, full 6-state (double/waterlogged) with slab
   engine later — same call as oak, confirm it still stands.
4. Stairs: mosaic stairs wait for the general stairs engine
   (recommended), or bamboo is the pilot species for stairs?
5. Map-color fix scope: correct bamboo 22 / mosaic 18 in the props
   arm as part of this wave even if bamboo_planks lands separately?

## Uncertainty flags

- Burn odds 20 is planks-class inference; Wiki infobox verifies only
  ignite 5 + catches-from-lava for mosaic/slab/stairs. Verify against
  data-generator fire table before `--`.
- Sound group: JE bamboo wood set has its own sound type; whether
  mosaic uses it (vs generic wood) not verified here. Our
  `SoundGroup` lacks a bamboo variant either way.
- `#minecraft:planks` exclusion verified from Bedrock tag list +
  recipe behaviour (mosaic crafts no planks-tag items); JE tag dump
  not in local minecraft-data — re-verify from data generator.
- Stripped block of bamboo → 2 planks is Wiki-sourced; dump lists
  only unstripped block → 2 (same dump limitation as spruce logs).
- Explosion drop decay, lava-ignition exact mechanics: fire/explosion
  reports, not re-derived here.

## Size estimate

Mosaic itself: **S** (1 state + 1 item + 1 tile + 1 recipe, zero
behaviour code) once prerequisites exist. Props-arm restructure:
**S**, pays for every future species. Family: slab **S** on oak
pattern, stairs **L shared** shape engine. Survival chain
(bamboo plant/block/jungle): **L**, separate terrain/behaviour work.
