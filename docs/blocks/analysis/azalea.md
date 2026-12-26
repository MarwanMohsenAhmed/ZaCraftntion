# azalea — deep analysis and exact-parity plan

Status: studied; block absent, item present but dead. This file
covers `azalea` (the bush) and pins deltas for its sibling
`flowering_azalea`, which is the same block with different
tiles, compost chance, and flower identity — land as a pair.
Not to be confused with `azalea_leaves` /
`flowering_azalea_leaves` (landed, states 538–593; see
`azalea_leaves.md`). Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11
`blocks.json`/`items.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Azalea"
and "Azalea tree" (accessed 2026-12-26), and the current
ZaCraftntion code cited inline. No state, tile, or item ids are
claimed here; the parent serialises allocation. The pair needs
2 states, 5 tiles, and 0 new items (both item rows exist as
non-placeable materials — §2).

## 0. Verdict in one paragraph

The bush is a **solid** one-state block, not a cross plant and
not a sapling: full-cube collision (mobs can even spawn on top
of it in JE, unlike most transparent blocks), instant-break by
hand, drops itself, and it **never grows on its own** — bone
meal is the only route to an azalea tree (45% per use, 3×5×3
clearance, block below converts to rooted dirt). In
ZaCraftntion today only the item half exists: `zc:azalea` and
`zc:flowering_azalea` are `material(...)` rows
(`crates/zc-items/src/lib.rs:350-351`) fed by the leaves loot
table (descriptor `sapling_item`, denom 20 = 5%,
`builtin.rs:1561-1574`), but there is no block state to place,
no fuel value, and no compost consumer — a dead-end item that
accumulates in inventories with no use. The three traps:
cloning `sapling_def` (Cross shape, no collision) or the
`zc:bush` ground-plant arm (replaceable, drop=None, flammability
60/100) inverts solidity, loot, and fire behaviour at once; the
model is a multi-box composite (outer cube top/side + inner
cross `azalea_plant`) our one-tile-per-face mesher cannot
express; and the support predicate it would ride
(`sapling_can_survive_on`) is stale — it refuses moss, rooted
dirt, farmland, mycelium, pale moss, and clay, all legal
supports and all already landed as blocks.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:azalea`; block + item, stack 64 | dump + Wiki |
| Block states | **1, no properties**; not waterloggable in JE (BE yes) | dump `states: []` + Wiki |
| Hardness / blast resistance | 0 / 0 — instant-break, any tool or hand, always drops itself | dump + Wiki |
| Collision / shape | **solid full cube** despite transparent render; mobs spawn on top in JE | Wiki ("solid block", spawn quirk) |
| Light | emission 0, `filterLight = 0` (fully transparent to light) | dump |
| Flammable | ignite odds 30, burn odds 60 `[verify burn]`; does **not** catch fire from lava | Wiki infobox |
| Map colour | **7 PLANT** (rgb 0,124,0) | Wiki |
| Note-block instrument | default (harp) | Wiki |
| Push reaction | DESTROY — piston extending into it breaks it (with drop); flowing water washes it away | Wiki |
| Sound type | dedicated `azalea` (`block.azalea.*`, break/place vol 1.0 pitch 1.0, step 0.15/1.0) | Wiki |
| Compost | **65%** to raise level (flowering: **85%**) | Wiki |
| Fuel | 100 ticks (smelts 0.5 items) | Wiki |
| Renewable | yes | Wiki |

Dump rows: 26.1 block id 1110, single state 27811, item id
205, `drops: [205]`; 1.21.11 block 1108, state 27609 —
identical shape. Sibling `flowering_azalea`: block 1111,
state 27812, item 206, same statics except compost 85% and
flower identity for bees (plain azalea is not a bee flower
`[verify]`; the leaves descriptor already encodes this split
via `is_flower`, `builtin.rs:1451`). Potted forms exist
(`potted_azalea_bush` / `potted_flowering_azalea_bush`, dump
blocks 1148/1149, drops pot + bush) — flower-pot family, out
of scope here.

### 1.2 Placement and survival

Placeable only on: grass block, dirt, coarse dirt, rooted
dirt, podzol, moss block, farmland, mud, muddy mangrove
roots, clay (Wiki "Azalea"); the "Azalea tree" page adds
mycelium and pale moss block `[verify which list is exact —
likely the tree page, matching the flower support set]`.
Support loss pops it **with its item drop** (it is not in the
lootless-pop class). No light requirement for placement or
survival. It does not spread, age, or random-tick.

### 1.3 Growing the tree — bone meal only

Unlike saplings, an azalea **never auto-grows**. Bone meal
application: **45%** chance to grow an azalea tree, provided
a 3×5×3 volume above is clear of everything except leaves and
logs (no horizontal clearance needed at the base — a 1-deep
hole still grows). The grown tree is an oak-log trunk (bent,
branches offset 1–2 blocks at layers 3–5) with azalea leaves
and flowering-azalea patches; the block below the trunk
converts to **rooted dirt** (one block, no hanging roots —
the deep root column is natural-generation only). Growing
works anywhere, not only over lush caves. Bone meal consumed
whether or not the roll succeeds `[verify]`.

### 1.4 Sources

- Lush caves: generates commonly on moss blocks (with
  flowering variant mixed in).
- Azalea leaves decay/mine (non-shears, non-Silk): **5%**
  bush drop, Fortune raises to 6.25/8.33/10% at I/II/III.
  Flowering leaves drop the flowering bush likewise.
- Bone meal on a moss block: each block in a 3×3–7×7 area
  has **15%** chance to sprout an azalea and **5%** a
  flowering azalea (moss-spread feature; also grows grass,
  moss carpet, etc.).
- No recipe. Renewable loop: bush → bone meal → tree →
  leaves → 5% bushes; moss + bone meal is the faster farm.

### 1.5 Model and textures

Composite model: an outer cube (`azalea_top` on top,
`azalea_side` on sides, bottom `[verify]`) with an inner
cross plant (`azalea_plant`) inside it — the bush look is
the two layers together. Faithful tiles verified present in
both sparse clones (f32 + f64): `azalea_top.png`,
`azalea_side.png`, `azalea_plant.png`; flowering sibling has
`flowering_azalea_top/side.png` and reuses the plant layer
`[verify]`. None are bundled in either pack yet. Allocation:
3 tiles plain + 2 flowering = **5 tiles** for the pair
(potted variants would add 3 each, later).

## 2. ZaCraftntion today

- **No block state.** `grep azalea crates/` hits only the
  leaves family (states 538–593, tiles, descriptor rows) and
  the two material items. There is nothing to place.
- **Item exists but is a dead end.** `material("zc:azalea")`
  and `material("zc:flowering_azalea")`
  (`zc-items/src/lib.rs:350-351`): not placeable
  (`ItemKind::Material`, no state), `fuel_ticks = 0` (should
  be 100), no compost consumer anywhere (composter absent;
  descriptor `compost` field exists for leaves only,
  `builtin.rs:1454`, unconsumed). The leaves loot already
  pays these items at 5% (`sapling_denom: 20`), so players
  accumulate unusable bushes today.
- **Clone templates all wrong.** `sapling_def`
  (`builtin.rs:1974`) is Cross/no-collision — the bush is
  solid. The `zc:bush` arm (`builtin.rs:3492`) is
  replaceable, drop=None, ignite/burn 60/100, Grass sound —
  azalea is none of those (not replaceable, self-drop,
  30/60, dedicated sound, spawn surface **true**). A naive
  `opaque_cube` row inverts light (`filterLight` 15 vs 0)
  and transparency. Needs an explicit row + props arm:
  FullCube, collision, opacity 0, Cutout, hardness 0,
  blast 0, map 7, push Destroy, spawn_surface true,
  flammability 30/60, self-drop.
- **Support machinery stale and range-keyed.**
  `sapling_can_survive_on` (`builtin.rs:1673`) allows only
  dirt family + muddy roots + mud — refuses moss (817),
  rooted dirt (874), farmland (650–657), mycelium (679),
  pale moss (863), clay (672), all landed and all legal.
  `is_ground_plant` is a hard-coded id range 621..=642
  (`builtin.rs:3229`) that silently excludes any appended
  plant, and ground-plant pop is lootless — azalea must pop
  **with** drop. Placement gate rides the same predicate
  (`zc-sim/src/interaction.rs:166`).
- **No bone-meal use seam.** `zc:bone_meal` is an inert
  material (`zc-items/src/lib.rs:443`); `try_place`
  hard-codes only the lever toggle, no use-on-block dispatch,
  no sneak-bypass. The 45% tree roll, moss scatter, and
  every other bone-meal target wait on that shared seam.
- **No azalea tree placer.** `zc-behavior/src/sapling.rs`
  grows approximate species shapes keyed on sapling stage;
  azalea has no stage and no random-tick growth, so it must
  not enter that path at all (a random-tick arm would invent
  auto-growth Minecraft does not have). Ingredients exist:
  oak logs, azalea/flowering leaves descriptor rows, rooted
  dirt state — the placer itself (bent trunk, mixed canopy,
  clearance check, rooted-dirt conversion) does not.
- **No lush caves.** Terrain has no lush-cave biome, no moss
  generation; natural source absent. Moss block + rooted
  dirt rows landed (waves 37/47), so the bone-meal farm
  route is the nearer source once the use seam exists.
- **Mesher cannot composite.** One tile per face, Cross is a
  separate shape; cube-plus-inner-cross needs the multi-box
  model seam (same blocker as candle/lever/lantern fakes).
  Interim options: FullCube cutout with top/side tiles
  (solid, correct collision/light, missing inner cross —
  looks like a leaf cube) or Cross (looks bushy, wrong
  physics). Neither is parity; name the interim explicitly.

## 3. Gap table

| # | Gap | Severity | Shared with |
|---|---|---|---|
| 1 | No block state; item non-placeable dead end | identity | — (XS row) |
| 2 | Multi-box composite model (cube + inner cross) | visual identity | candle/lever/stairs seam |
| 3 | Support predicate stale (moss/rooted/farmland/mycelium/pale moss/clay refused); `is_ground_plant` hard-coded range; pop must drop item | placement correctness | all ground plants/flowers |
| 4 | No use-on-block seam → bone-meal 45% tree roll inexpressible | identity behaviour | composter/candle/door/etc. |
| 5 | No azalea tree placer (bent oak trunk, mixed canopy, 3×5×3 clearance, rooted-dirt conversion) | identity behaviour | `zc-trees` exact placers |
| 6 | Bone meal on moss scatter (15%/5%) absent | source chain | moss family |
| 7 | Fuel 100 + compost 65/85% unconsumed (no furnace/composter) | consumer | furnace/composter waves |
| 8 | No lush-cave generation; Fortune on leaves loot absent | source chain | biomes/enchanting |
| 9 | Dedicated `azalea` SoundGroup missing; bee flower identity (flowering only) homeless | polish/consumer | sound table, bees |

## 4. Dependency-ordered plan

1. **Row + item conversion (XS, landable now):** 2 states
   (plain + flowering), explicit props arm per §2 (solid,
   opacity 0, Cutout, map 7, push Destroy, spawn true,
   30/60, self-drop, blast 0); convert both material items
   to `block_item` + fuel 100. Pin tests: hardness/blast 0,
   opacity 0 with collision true, spawn_surface true,
   drop = self, not replaceable. Interim model = FullCube
   cutout top/side, labelled interim in the commit.
2. **Support fix (shared XS):** extend the support
   predicate with moss/pale moss/rooted dirt/farmland/
   mycelium/clay (verify exact set first), replace the
   hard-coded `is_ground_plant` range with a descriptor/props
   flag, and make azalea pop **with** drop. Audit flowers
   vs saplings sets while there (farmland supports flowers,
   not saplings — do not merge the sets blindly).
3. **Tiles:** copy 5 Faithful tiles into both packs, wire
   top/side per face; plant tile waits for step 5.
4. **Use-on-block seam + bone meal:** dispatch with
   sneak-bypass; azalea arm = 45% roll + clearance check.
   Proving-case candidate alongside composter feed.
5. **Azalea tree placer + multi-box model:** exact bent
   trunk/canopy from Mojang feature data, rooted-dirt
   conversion; composite cube+cross geometry in the shared
   multi-box seam, retiring the interim cube.
6. **Sources/consumers:** moss bone-meal scatter, lush-cave
   generation, composter 65/85, furnace fuel (already
   data-ready after step 1), bees (flowering only), potted
   variants with the flower-pot family.

`--` held until: placeable on the full support set + pop
with drop + solid composite model + bone-meal tree growth
(45%, clearance, rooted dirt) work end-to-end. Generation,
compost, and bees are named deferrals, not silent gaps.

## 5. Owner questions

1. Land the interim solid cube (step 1) now under
   registration-first, or hold the pair for the multi-box
   model so the bush never ships looking like a leaf cube?
2. Is bone-meal-on-azalea the use-on-block seam's proving
   case, or does composter/candle go first?
3. Does `--` require the moss-scatter source, or is
   leaves-loot + bone-meal tree loop enough with generation
   deferred?
