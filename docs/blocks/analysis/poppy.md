# poppy — deep analysis and exact-parity plan

Block: `minecraft:poppy` → ZaCraftntion `zc:poppy`, state **629**,
tile **167**. Landed wave 22 (`1766445`); first analysed at
`c76ee01`, **re-audited at HEAD `6dd5608`** after the wave-23
flower audit fixes. Concurrent uncommitted work in the tree is
the parent's and is not counted as landed here.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps
(blocks/items read directly), Minecraft Wiki `Poppy` / `Flower` /
`Block tag` (map colour, flammability, support list, generation,
bone meal, bees, compost, stew). Conflict order:
official > structured dump > Wiki. The dump has no map colours,
flammability, tags, support rules, or generation, so those are
Wiki-sourced.

## 0. Verdict in one paragraph

The static row is now correct — single state 629, hardness/blast
**0/0**, cross plant, no collision, opacity 0, instant break,
self-drop, stack-64 item, Faithful tile 167 in both packs,
untinted pre-coloured texture, **map colour 7 PLANT**,
**`replaceable = false`**, flammability **60/100**, placement
support gate, and the **red dye item + 1 poppy → 1 red dye
recipe** (all fixed/landed in the wave-23 flower audit; the
first analysis's three data errors are closed). What remains
wrong today: **(1) support-loss pop is lootless** —
`step_ground_plant` drops only a stick for dead bush, so
breaking the soil under a poppy deletes it, where Minecraft
drops the poppy (same for piston-destroy/fluid wash-away when
those paths land). **(2) The soil predicate is stale:**
`sapling_can_survive_on` still lists only the wave-13 dirt set,
so poppy is refused on — and pops off — farmland (650–657),
mycelium (679), moss block (817), rooted dirt (874) and pale
moss block (863), all landed blocks that support it in
Minecraft. Around those, the survival loop is absent at both
ends: terrain generates no vegetation (five biomes, no flower
patches or gradients), and consumers are missing — dyeing
(only the dye recipe landed), suspicious stew/food/effects,
composter (65%), bees, flower pot, bone meal. `--` held per
programme rule (no partial `--`); nearest honest milestone is
pop loot + soil-predicate refresh + pin tests, with
generation/consumers as recorded deferrals.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified: block id 160 (26.1) / 159 (1.21.11), single state
(26.1 state 2324, 1.21.11 state 2123, no properties), item id
233 / 232, hardness **0.0**, resistance **0.0**, filterLight **0**,
emitLight 0, transparent true, boundingBox `empty` (no
collision), stack 64, `drops: [poppy item]` — itself.
`potted_poppy` exists as a separate block (26.1 id 425, drops
flower pot + poppy); it is a different BLOCK-LIST entry, not a
state of this one.

Wiki infobox: renewable yes, tool any (instant break by hand or
any item, 0.05 s / 1 tick), blast 0, hardness 0, not luminous,
transparent, **flammable JE Yes (60)** (Bedrock 30 — do not
import), **catches fire from lava: No**, **map colour 7 PLANT**
(rgb 0,124,0 — the green is the plant class, not the petal
colour; every small flower shares it), sound type `grass`,
note-block instrument default harp. Model: cross (two diagonal
quads), pre-coloured texture, **no biome tint** — unlike short
grass/fern, the poppy tile is not greyscale and takes no
multiplier in any biome. Outline shape is a plant box smaller
than the cell [verify exact extents against decompiled
`FlowerBlock`/`BushBlock` shape — believed 2..14 in x/z with
height below 16/16 — before pinning; ours targets 2..14 × full
height].

Tags (Wiki data values): `flowers`, `small_flowers`,
`bee_attractive`, and via `small_flowers` also
`enderman_holdable`, `sword_efficient`, `replaceable_by_trees`.
Item tags mirror `flowers` / `small_flowers`. Conspicuously
**absent**: `replaceable`. A poppy cell is occupied for
placement purposes; `replaceable_by_trees` only lets tree
features overwrite it during generation/growth. It is not
waterloggable, needs no light to survive, does not grow, spread,
or wilt, and has no random tick.

### 1.2 Breaking and loot

- **Break by hand or any tool: drops itself (1 poppy),
  instantly.** No Fortune/Silk/shears alternative — the loot
  table is a plain self-drop; enchantments change nothing.
- **Support loss** (soil below broken/moved/converted): pops and
  **drops itself**. Same for **water or lava flowing into the
  cell**, and for a **piston extending into or pushing a block
  into the cell** (push reaction destroy, with drop).
- **Explosion**: destroyed, drop subject to the usual explosion
  decay (1/power).
- **Placement into the cell is refused** (not replaceable, §1.1)
  — there is no lootless-replacement path for poppy, unlike
  short grass. Tree generation overwriting it
  (`replaceable_by_trees`) is the one silent-removal path and is
  generation-internal.
- Mob sources of the item: iron golems drop **0–2 poppies** on
  death (Looting does not affect it); an enderman holding a
  small flower drops it; baby villagers may gift a poppy under
  Hero of the Village [JE]. Chest loot: plains village house,
  1 poppy at ~12.1%. Wandering trader sells poppies [verify
  price/count against current trade table before encoding].

### 1.3 Support and placement

Placeable/survives only on the dirt-family soil set: **grass
block, dirt, coarse dirt, rooted dirt, farmland, podzol,
mycelium, moss block, mud, muddy mangrove roots** (Wiki list;
pale moss block joins with its wave — short-grass analysis lists
it, poppy page does not yet; treat as [verify] until the soil
tag is pulled). Notably **not** sand, gravel, stone, leaves,
sandstone, or "any full-cube top": soil identity is the rule.
Snowy grass/podzol variants are the same blocks and support.
Placement on unsupported ground is **refused**, not
placed-then-popped; neighbour update with support gone pops it
with drop (§1.2). Flowers can be found on dirt paths in
generated villages where players cannot place them — generation
is not bound by the placement rule, do not "fix" that.
Also placeable into a **flower pot**, producing `potted_poppy`
(separate block; breaking the pot returns pot + poppy).

### 1.4 Natural generation

Poppies generate on dirt/grass as part of vegetation features
next to dandelions — the default flower pair of most grassy
biomes, most common in plains and windswept hills. They can
generate in any Overworld biome **except** a Wiki-listed set
(mountains JE-only — meadows excepted — and the usual
flowerless biomes; pull the exact exclusion list from Mojang
configured-feature/biome data before encoding, do not transcribe
prose). In jungles, bamboo/sparse jungles, savannas and savanna
plateaus they are **twice as common**; in flower forests,
meadows, and plains they are placed by **flower gradients**
(position-dependent species selection, shared with tulips etc. —
in plains/sunflower plains/dripstone caves/deep dark, poppies
cannot appear in tulip-only gradient zones). Structure sources:
plains/savanna/taiga village decoration, meadow abandoned camps
[newer content — version-scope [verify]], potted poppies in
woodland mansions. Exact patch counts/radii/weights are Mojang
configured-feature data, none asserted here.

### 1.5 Bone meal (post-generation)

- **Bone meal on a grass block** in a poppy biome: poppies may
  generate on the target and adjacent grass in a **15×5×15** JE
  area, subject to the same gradient/tulip-zone restrictions as
  natural generation (§1.4). This is the renewable-farming path
  and it is biome-table-driven, not poppy-specific logic.
- **Bone meal directly on a poppy (JE): nothing.** Small flowers
  do not duplicate; only tall (two-block) flowers drop a copy.
  The 7×7 scatter-around-a-flower behaviour is **Bedrock-only**
  — do not import it. (Dandelion↔poppy cross-appearance is part
  of that Bedrock rule.)

### 1.6 Uses — every consumer

- **Red dye**: 1 poppy → **1 red dye**, shapeless, inventory-
  legal. Red dye then dyes wool/beds/banners/candles/concrete
  powder/terracotta etc. and mixes (red+white→pink,
  red+yellow→orange). The dye item exists in the dump (26.1 id
  1081) but not in our `ITEMS`.
- **Suspicious stew**: bowl + red mushroom + brown mushroom +
  poppy (shelf mushroom substitutes for either mushroom in
  newer data [verify version scope]) → stew granting **Night
  Vision for 5 seconds** on eating, plus normal stew
  hunger/saturation. Also obtainable by feeding a poppy to a
  brown mooshroom and milking with a bowl. The flower→effect
  mapping is per-species data (poppy = Night Vision 5 s); it
  must not be derived from dye colour or name.
- **Composter: 65%** chance to raise level by 1 (a stack of 64
  averages ~5.94 bone meal). Small-flower tier, not the 30%
  leaves/grass tier and not 50%.
- **Bees**: poppy is `bee_attractive`/`flowers` — bees pollinate
  it (honey level +1 on return to hive/nest); the item **leads
  and breeds bees** and grows baby bees; oak/birch/cherry
  saplings grown **within 2 blocks** of a poppy (any flower)
  have a **5%** chance to grow with a bee nest containing 2–3
  bees. Flower identity must be data: cherry leaves and
  flowering azalea leaves are flowers, pale oak leaves and
  plain azalea leaves are not — tint/name shortcuts misclassify
  siblings (recorded in leaves analyses).
- **Decoration / flower pot** (§1.3). **Enderman holdable**
  (§1.1 tags). No fuel value, no smelting, no brewing use.

## 2. Current ZaCraftntion behaviour (HEAD `6dd5608`)

### 2.1 What is exact

- State 629 (`builtin::POPPY`), one state, `sapling_def` cross
  shape: hardness 0, opacity 0, emission 0, cutout, no
  collision, `ToolTag::None` — instant break, any hand.
- Flower props arm (`builtin.rs`, 15 small flowers): blast 0.0,
  **map colour 7 PLANT** (not dye colour), sound `Grass`,
  **ignite/burn 60/100**, push `Destroy`, `spawn_surface =
  false`, **`replaceable = false`** (short grass/fern/dead
  bush correctly keep `true` in their own arm). Self-drop via
  default `p.drop = Some(key)`; `resolve_loot` → `(poppy, 1)`,
  Fortune-proof by absence.
- Item row `block_item("zc:poppy", builtin::POPPY)`, stack 64,
  `/give` resolvable, creative entry present. **Red dye landed:**
  `zc:red_dye` material + shapeless 1 poppy → 1 dye,
  `needs_table: false` (inventory-legal, correct). Dyeing
  wool/beds/etc. and dye mixing are absent — the recipe alone
  is not dyeing parity.
- Tile 167, Faithful `poppy.png` in both 32x/64x packs;
  `tint_for_face` returns `None` — pre-coloured, correct.
- **Placement gate landed:** `try_place` refuses ground plants
  (621–642) without soil below (dry plants keep the sand
  exception; wheat farmland-only). Minecraft's refuse-up-front
  behaviour, not place-then-pop.
- Support pop exists: `is_ground_plant` 621–642,
  `step_ground_plant` pops to air when soil fails; sand
  correctly does not support poppy, mushroom opaque-below
  exception does not leak to it.

### 2.2 What is wrong today

1. **Pop is lootless.** `step_ground_plant` pushes a drop only
   for dead bush (623 → stick). Poppy support-loss must drop
   the poppy item (§1.2); piston-destroy and fluid wash-away
   must reuse the same drop when they land. The outcome
   `drops` channel already carries `(pos, key)` — no RNG
   needed. Replacement-overwrite is now impossible (fix:
   `replaceable = false`), so the two paths must not merge.
2. **Soil predicate stale.** `sapling_can_survive_on` =
   {dirt, grass, snowy grass, coarse dirt, podzol, snowy
   podzol, muddy roots ×3, mud} — its own comment says
   "farmland/mycelium/mud/moss join when those blocks land",
   and they have: farmland 650–657, mycelium 679, moss block
   817, rooted dirt 874, pale moss block 863 [verify pale moss
   in soil tag]. Poppy placement is refused on all of them
   and pops off them — observable today, family-wide (every
   ground plant + saplings share the predicate; check sapling
   soil set separately before widening — sapling and flower
   soil sets are similar but not identical in Minecraft).
3. **No lava-ignition bit.** Flammability 60/100 is recorded
   but `BlockProps` cannot express "flammable, catches from
   lava: No"; when the fire engine lands, poppy would ignite
   from lava pools it should survive beside. (Lava *flowing
   into* the cell still destroys it with drop, §1.2.)
4. **Targeting box full height** (2..14 × 0..16) vs
   Minecraft's shorter plant outline [verify extents, §1.1].
   Inherited sapling box; pin once for the flower family.
5. **Zero tests name poppy.** The wave-23 fixes shipped
   without per-block pins; map/replaceable/flammability/pop
   loot can regress silently (family-arm class).

### 2.3 What is absent (systems, not row data)

- **Generation**: `zc-terrain` has five biomes and zero
  vegetation scatter — no flower patches, gradients, or
  village/mansion sources. Poppy is creative/`/give`-fed;
  nothing to break in survival. Identity gap, shared with
  every flower/grass.
- **Consumers**: no dyeing/mixing, no bowl/stew/food/effect
  system (Night Vision needs effects + render path), no
  composter or `compost_chance` on `ItemDef` (poppy 65%), no
  bees/nests/honey, no flower pot, no bone meal item or
  use-on-block seam, no golem/enderman/villager/trader/chest
  sources.
- **Flower identity data**: `is_flower` exists only on the
  leaves descriptor (cherry/flowering azalea); `BlockProps`
  has none. Deriving it from `is_ground_plant` would sweep in
  grass/fern/dead bush/bush/dry grass/mushrooms — all wrong
  for bees.
- **Fire engine, fluid wash-away, piston-destroy loot,
  explosion decay**: shared deferrals; poppy's data (push
  Destroy, 60/100) is ready for them.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| State/hardness/blast/opacity | 1 state, 0/0, filterLight 0 | exact (629) | — |
| Shape/collision/tint | cross, none, untinted | exact; tile 167 both packs | — |
| Break/loot | instant, self-drop always | exact via default drop | — |
| Map colour | 7 PLANT | 7 (fixed wave 23) | — |
| Replaceable | false (not in tag) | false (fixed wave 23) | — |
| Flammability | JE 60, lava-safe | 60/100; no lava bit in schema | XS schema, engine deferred |
| Placement gate | refused off-soil | refused (landed) | — |
| Support pop loot | drops poppy | lootless | XS via drops channel |
| Soil set | dirt family + rooted/mycelium/moss/farmland/pale moss/mud | stale subset; refuses/pops on 5 landed soils | XS predicate refresh |
| Targeting outline | plant box < full height [verify] | 2..14 × full height | XS once verified |
| Generation | patches + gradients, most biomes | none; 5 biomes, no vegetation | L, identity gap |
| Bone meal | grass scatter 15×5×15 biome-gated; on poppy nothing (JE) | no item/seam | M, with use-on-block |
| Red dye | 1 poppy → 1 dye, dyeing + mixing | item+recipe landed; dyeing absent | M dyeing |
| Suspicious stew | Night Vision 5 s | no food/effects | L |
| Composter | 65% | no block/field | M |
| Bees | pollinate, breed/lead, 5% nest ≤2 blocks | no bees, no `is_flower` on props | L |
| Flower pot | `potted_poppy` | absent (own list entry) | M, pot family |
| Mob/chest/trade sources | golem 0–2, enderman, gift, chest, trader | none | with mobs/structures |

## 4. Plan (dependency order)

1. **Pop loot + soil refresh (XS, one commit)** (`zc-behavior`,
   `zc-registry`): `step_ground_plant` drops the plant's own
   item key for flowers (dead-bush stick and grass seed-roll
   paths unchanged); widen the soil predicate with farmland
   650–657, mycelium 679, moss 817, rooted dirt 874, pale
   moss 863 [verify tag] — after checking the sapling soil
   set separately, splitting predicates if they differ.
   Rename `sapling_can_survive_on` to a vegetation-soil name.
2. **Pin tests** (§5) in the same commit — the wave-23 fixes
   currently have none.
3. **Identity data with first consumers** (`zc-registry`,
   `zc-items`): `is_flower` on `BlockProps` when bees land
   (15 small flowers true; leaves descriptor migrates),
   `compost_chance` on `ItemDef` (poppy 65) with the
   composter, lava-ignition bit with the fire engine, stew
   effect mapping (poppy → Night Vision 5 s) item-side in
   the food wave. No dead schema ahead of consumers.
4. **Dyeing wave**: red dye onto wool/beds/banners/candles/
   concrete powder/terracotta + mixing (red+white→pink,
   red+yellow→orange). Recipe already landed; do not present
   it as dyeing parity.
5. **Vegetation generation** (`zc-terrain` + biome wave):
   flower patch feature (poppy+dandelion default pair, biome
   exclusion/weight table, jungle/savanna ×2, gradient
   species selection) from Mojang configured-feature data —
   needs meadow/flower-forest/jungle/savanna/windswept biomes
   first. Bone-meal grass scatter reuses the biome flower
   table at 15×5×15; bone meal on poppy itself is a JE no-op
   and must stay one.
6. **Consumers as systems land**: flower pot (`potted_poppy`
   drops pot+poppy), composter (65%), bees (pollination/
   breeding/5% nest ≤2 blocks reading `is_flower`), stew +
   effects, golem/enderman/villager/trader/chest sources —
   each using §1's pinned numbers.

## 5. Pin tests to add

- Registry: state 629 key/hardness/blast/opacity; map == 7
  (anti-dye-colour pin); `replaceable == false` while
  short_grass stays true; ignite/burn == 60/100; push
  Destroy; drop key == `zc:poppy`.
- Loot: `resolve_loot` hand/any tool → exactly 1 poppy;
  support-loss pop → 1 poppy drop in outcome; placement into
  poppy cell refused and poppy survives.
- Placement: refused on stone/sand/floating, accepted on
  every soil incl. farmland/mycelium/moss/rooted dirt/pale
  moss (the stale-predicate regression pin); pop on soil
  removal drops item.
- Meshing/render: tile 167 both packs, tint channel None on all
  faces; pack manifest contains `poppy` (substring-bug class:
  `bush`/`blue_wool` precedent).
- Dye recipe 1→1 off-table (landed, pin it); when consumers
  land: compost 65
  (not 30/50); stew effect Night Vision 100 ticks; bee nest
  roll only within 2 blocks and only for `is_flower` blocks
  (short grass negative pin).

## 6. Owner questions

- **Q1 `--` criteria** (programme-wide, not poppy-specific):
  no `--` for partial work; poppy's nearest milestone is pop
  loot + soil refresh + pins, generation/consumers deferred.
  Decide once for the flower family.
- **Q2 soil predicate split**: one vegetation-soil predicate
  for saplings + flowers, or split if Minecraft's sets differ
  (verify before widening)?
- **Q3 generation data**: Mojang configured-feature pull for
  patch weights/gradients/exclusions vs approximate scatter
  in current five biomes first? (Recommend pull; gradient
  logic is not guessable from prose.)

## 7. Uncertainties flagged, not asserted

- Burn odds paired with ignite 60 (60/100 assumed from plant
  family), exact outline-box extents, pale moss in the soil
  set, shelf-mushroom stew substitution version scope, meadow
  abandoned-camp generation version scope, wandering-trader
  price/count, exact biome exclusion list and patch weights.
  Each needs decompiled/Mojang data or a targeted Wiki check
  before encoding; none is guessed in the plan above.
