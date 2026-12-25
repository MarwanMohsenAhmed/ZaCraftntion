# poppy — deep analysis and exact-parity plan

Block: `minecraft:poppy` → ZaCraftntion `zc:poppy`, state **629**,
tile **167**. Analysed at HEAD `c76ee01` (registry 643 states,
tiles 181/256; landed wave 22, `1766445`). Concurrent uncommitted
work in the tree is the parent's and is not counted as landed here.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps
(blocks/items read directly), Minecraft Wiki `Poppy` / `Flower` /
`Block tag` (map colour, flammability, support list, generation,
bone meal, bees, compost, stew). Conflict order:
official > structured dump > Wiki. The dump has no map colours,
flammability, tags, support rules, or generation, so those are
Wiki-sourced.

## 0. Verdict in one paragraph

The static skeleton is right — single state, hardness/blast
**0/0**, cross plant, no collision, opacity 0, instant break,
self-drop, stack-64 item, Faithful tile in both packs, untinted
pre-coloured texture — but the wave-22 flower arm shipped three
data errors that are visible or behavioural today. **(1) Map
colour is 28 (COLOR_RED, the dye colour); Minecraft's is
7 PLANT** — the same clone-from-appearance class as lapis block
27→32 and pale leaves 7→6, and it almost certainly infects every
sibling row in the arm, since the arm was built from dye colours,
not map colours. **(2) `replaceable = true` is wrong:** poppy is
in `#small_flowers` / `#flowers` / `#replaceable_by_trees`, not
`#replaceable`, so in Minecraft you cannot place a block into a
poppy's cell and silently delete it — ours allows exactly that,
lootless. Short grass *is* replaceable; the flower arm copied
the plant arm without splitting that bit. **(3) Flammability is
0/0; Minecraft JE is flammable (60)** and does not catch fire
from lava — inert today only because there is no fire engine,
but the data row is wrong in the schema that engine will read.
Around those, the survival loop is absent at both ends: terrain
generates no vegetation (biomes are Ocean/Plains/Forest/Desert/
RockyHills, no flower patches or gradients), placement has no
support gate (poppy places floating/on stone, then pops lootless
a tick later — Minecraft refuses the placement and pays the item
when support is removed), and every consumer is missing: no red
dye item or dyeing, no suspicious stew/food/effects, no composter
(65%), no bees (pollination, breeding/leading, 5% nest roll), no
flower pot (`potted_poppy` is BLOCK-LIST ~444), no bone meal.
`--` after the three XS data fixes + placement gate + pop loot +
pin tests at family criteria, with generation/dye/stew/bees as
recorded loop deferrals — or held until vegetation generation
lands, since natural patches are this block's survival identity
(owner Q1).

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

## 2. Current ZaCraftntion behaviour (HEAD `c76ee01`)

### 2.1 What is exact

- State 629 (`builtin::POPPY`), one state, `sapling_def` cross
  shape: hardness 0, opacity 0, emission 0, cutout, no
  collision, `ToolTag::None` — instant break, any hand.
- Props arm (`builtin.rs` flower groups): blast 0.0, sound
  `Grass`, push `Destroy`, `spawn_surface = false`. Self-drop
  via the default `p.drop = Some(key)` before the arm (the arm
  does not null it), so `resolve_loot` falls through to
  `(poppy, 1)` — correct, and Fortune-proof by absence.
- Item row `block_item("zc:poppy", builtin::POPPY)`, stack 64,
  `/give` resolvable, creative entry present.
- Tile 167, Faithful `poppy.png` bundled in both 32x and 64x
  packs and registered in both `pack.toml`s; `tint_for_face`
  returns `None` for poppy — pre-coloured, correct in every
  biome (contrast short grass, which needed the Grass channel).
- Support pop exists: `is_ground_plant` covers 621..=642,
  `step_ground_plant` schedules on neighbour change and pops to
  air when `sapling_can_survive_on` fails. The landed soil set
  (dirt/grass/snowy grass/coarse/podzol/snowy podzol/muddy
  roots/mud) is a correct subset of §1.3 — missing soils
  (rooted dirt, mycelium, moss, farmland, pale moss) are absent
  blocks, not wrong answers. Sand correctly does not support
  poppy (the `dry` exception is dead bush/short dry grass only),
  and the mushroom opaque-below exception does not leak to it.

### 2.2 What is wrong today

1. **Map colour 28, should be 7 PLANT.** The arm groups
   `"zc:poppy" | "zc:red_tulip" | "zc:red_mushroom"` at 28 —
   that is the dye/appearance colour. Sibling warning: the
   whole wave-22 arm was assigned dye colours (dandelion 18,
   blue orchid 23, allium 24, cornflower 27…); Minecraft small
   flowers are uniformly 7 PLANT as far as poppy verifies, so
   every flower row needs the same audit before a map consumer
   exists. Red mushroom sharing the arm is a second question —
   mushroom map colours are not verified here and must not be
   swept to 7 on poppy's evidence.
2. **`replaceable = true`, should be false.** `try_place`
   accepts any replaceable existing cell, so placing a block
   into a poppy deletes it silently with no drop — a survival
   item-destruction path Minecraft does not have. Same arm, so
   all 15 small flowers share it; short grass/fern/dead bush
   keeping `replaceable = true` is correct and must stay.
3. **Flammability 0/0, should be ignite 60** (burn odds
   [verify — plant family convention 60/100 as landed for short
   grass; confirm poppy's pair from decompiled `FireBlock`
   odds before encoding]) with catches-from-lava **false**.
   `BlockProps` has no lava-ignition bit today; when the fire
   engine lands, "flammable but lava-safe" needs representation
   or poppy will ignite from lava pools it should survive
   beside. (Lava *flowing into* the cell still destroys it with
   drop, §1.2 — different rule.)
4. **No placement support gate.** `try_place` gates saplings
   only; poppy places floating/on stone/on sand, then pops on
   the scheduled check. Minecraft refuses up front (§1.3).
   Same gap as short grass — one generic ground-plant gate
   fixes the family; the soil predicate is shared
   (`sapling_can_survive_on`, rename owed).
5. **Pop is lootless.** `step_ground_plant` drops only for dead
   bush (stick); poppy support-loss, and by extension
   piston-destroy and fluid wash-away when those paths land,
   must drop the poppy item. The outcome `drops` channel already
   carries `(pos, key)` — poppy needs no RNG, just the key.
   Replacement-overwrite must stay lootless *and* become
   impossible via fix 2; do not merge the two paths.
6. **Targeting box full height** (2..14 × 0..16) vs Minecraft's
   shorter plant outline [verify extents, §1.1]. Minor, but it
   is the sapling box inherited wholesale; pin once for the
   flower family.

### 2.3 What is absent (systems, not row data)

- **Generation**: `zc-terrain` has five biomes and zero
  vegetation scatter — no flower patches, no gradients, no
  village/mansion/camp structures. Poppy is creative/`/give`-
  fed; there is nothing to break in survival. This is the
  block's identity gap, shared with every flower/grass.
- **Consumers**: no `zc:red_dye` item, no dyeing recipes or
  dye-mixing, no bowl/stew/food/effect system (Night Vision
  needs an effects + HUD/render path, not just a recipe), no
  composter block or `compost_chance` item field (leaves carry
  compost in their descriptor; `ItemDef` has nowhere to put
  poppy's 65%), no bees/nests/honey, no flower pot block, no
  bone meal item or use-on-block seam, no iron golem/enderman/
  villager-gift/trader sources.
- **Flower identity data**: `BlockProps` has no `is_flower`;
  the only flower flags in tree are on `LEAVES_SPECIES`
  (cherry/flowering-azalea). When bees land, poppy and the
  other 14 small flowers need the bit as data — deriving it
  from `is_ground_plant` would sweep in short grass, fern,
  dead bush, bush, dry grass, and both mushrooms, all wrong.
- **Fire engine, fluid wash-away, piston-destroy loot,
  explosion decay**: shared deferrals; poppy's data (push
  Destroy, flammability after fix 3) is ready for them.
- **Zero tests name poppy.** The map/replaceable/flammability
  errors shipped green for the same reason sandstone's harvest
  gate did: family arm, no per-block pin.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| State/hardness/blast/opacity | 1 state, 0/0, filterLight 0 | exact (629) | — |
| Shape/collision/tint | cross, none, untinted | exact; tile 167 both packs | — |
| Break/loot | instant, self-drop always | exact via default drop | — |
| Map colour | **7 PLANT** | **28 COLOR_RED** | XS fix, family-wide audit |
| Replaceable | **false** (not in tag) | **true** — silent lootless deletion | XS fix, behavioural |
| Flammability | JE 60, lava-safe | 0/0, no lava bit in schema | XS data, engine deferred |
| Placement gate | refused off-soil | places anywhere, pops later | S, family gate |
| Support pop loot | drops poppy | lootless | XS via drops channel |
| Soil set | dirt family + rooted/mycelium/moss/farmland/mud… | correct landed subset | grows with blocks |
| Targeting outline | plant box < full height [verify] | 2..14 × full height | XS once verified |
| Generation | patches + gradients, most biomes | none; 5 biomes, no vegetation | L, identity gap |
| Bone meal | grass scatter 15×5×15 biome-gated; on poppy nothing (JE) | no item/seam | M, with use-on-block |
| Red dye | 1 poppy → 1 dye, dyeing + mixing | no item/recipes | S item+recipe, M dyeing |
| Suspicious stew | Night Vision 5 s | no food/effects | L |
| Composter | 65% | no block/field | M |
| Bees | pollinate, breed/lead, 5% nest ≤2 blocks | no bees, no `is_flower` on props | L |
| Flower pot | `potted_poppy` | absent (own list entry) | M, pot family |
| Mob/chest/trade sources | golem 0–2, enderman, gift, chest, trader | none | with mobs/structures |

## 4. Plan (dependency order)

1. **XS data fixes, one commit, family-audited** (`zc-registry`):
   poppy map 28→7 after checking each sibling flower row
   against its own Wiki infobox (expected uniform 7; mushrooms
   verified separately, not swept); `replaceable = false` for
   the 15 small flowers only; ignite odds 60 with burn odds
   verified from decompiled fire odds. Record the lava-safe
   requirement on `BlockProps` design notes for the fire wave
   (do not fake a bit nothing reads — or add it with the fire
   engine's first consumer).
2. **Placement gate + pop loot** (`zc-sim`, `zc-behavior`):
   generic ground-plant support gate in `try_place` reusing the
   soil predicate (rename `sapling_can_survive_on` →
   vegetation soil predicate; mushrooms keep their opaque
   rule, dead/dry keep sand); `step_ground_plant` drops the
   plant's own item key for flowers (dead bush stick and
   grass seed-roll paths unchanged). Piston/fluid/explosion
   destroy paths reuse the same drop when they land.
3. **Identity data** (`zc-registry`, `zc-items`): `is_flower`
   on `BlockProps` (true for 15 small flowers; cherry/flowering
   azalea leaves migrate from descriptor when bees consume it)
   and `compost_chance` on `ItemDef` (poppy 65) — land with or
   just before their first consumers (bees, composter), not as
   dead fields, unless the family wave wants the table pinned
   once. Stew effect mapping (poppy → Night Vision 5 s) is
   item-side data in the food wave, keyed by flower item.
4. **Red dye** (`zc-items`): `zc:red_dye` material + shapeless
   1 poppy → 1 dye, inventory-legal (`needs_table: false` —
   the sandstone over-gate lesson). Dyeing wool/beds/etc. and
   dye mixing are their own wave; the recipe alone must not be
   presented as dyeing parity. Guard test already covers recipe
   keys resolving to items.
5. **Vegetation generation** (`zc-terrain` + biome wave):
   flower patch feature (poppy+dandelion default pair, biome
   exclusion/weight table, jungle/savanna ×2, gradient species
   selection for plains/meadow/flower-forest) from Mojang
   configured-feature data — needs the biome set to grow first
   (meadow, flower forest, jungle, savanna, windswept hills do
   not exist). Bone-meal grass scatter reuses the same biome
   flower table at 15×5×15; bone meal on poppy itself is a
   no-op in JE and must stay one.
6. **Consumers as their systems land**: flower pot family
   (`potted_poppy` drops pot+poppy), composter (65%), bees
   (pollination/breeding/5% nest roll reading `is_flower`),
   suspicious stew + effects, golem/enderman/villager/trader/
   chest sources. Each records poppy's pinned numbers from §1
   rather than re-deriving them.

## 5. Pin tests to add

- Registry: state 629 key/hardness/blast/opacity; **map == 7**
  (anti-dye-colour pin); **`replaceable == false`** while
  short_grass stays true (the split that was missed);
  ignite odds == 60; push Destroy; drop key == `zc:poppy`.
- Loot: `resolve_loot` hand/any tool → exactly 1 poppy;
  support-loss pop → 1 poppy drop in outcome; placement into
  poppy cell refused and poppy survives.
- Placement: refused on stone/sand/floating, accepted on every
  landed soil (dirt, grass, snowy grass, coarse, podzol, snowy
  podzol, mud, muddy roots); pop on soil removal drops item.
- Meshing/render: tile 167 both packs, tint channel None on all
  faces; pack manifest contains `poppy` (substring-bug class:
  `bush`/`blue_wool` precedent).
- When consumers land: dye recipe 1→1 off-table; compost 65
  (not 30/50); stew effect Night Vision 100 ticks; bee nest
  roll only within 2 blocks and only for `is_flower` blocks
  (short grass negative pin).

## 6. Owner questions

- **Q1 `--` criteria**: after XS fixes + gate + pop loot + pins
  at family criteria (recommended, generation/dye/stew/bees as
  named deferrals), or hold until vegetation generation gives
  it a survival source? Same decision as short grass — decide
  once for the flower family.
- **Q2 family audit scope**: fix all 15 flower map colours +
  replaceable bits in one commit on poppy's evidence pattern,
  or verify each sibling infobox first? (Recommend: verify
  quickly per flower, one commit — mushrooms excluded until
  their own check.)
- **Q3 identity fields now or with consumers**: `is_flower` /
  `compost_chance` pinned in the family wave, or deferred to
  bee/composter waves to avoid dead schema?
- **Q4 generation data**: Mojang configured-feature pull for
  patch weights/gradients/exclusions vs approximate scatter in
  current five biomes first? (Recommend pull; gradient logic
  is not guessable from prose.)

## 7. Uncertainties flagged, not asserted

- Burn odds paired with ignite 60 (60/100 assumed from plant
  family), exact outline-box extents, pale moss in the soil
  set, shelf-mushroom stew substitution version scope, meadow
  abandoned-camp generation version scope, wandering-trader
  price/count, exact biome exclusion list and patch weights.
  Each needs decompiled/Mojang data or a targeted Wiki check
  before encoding; none is guessed in the plan above.
