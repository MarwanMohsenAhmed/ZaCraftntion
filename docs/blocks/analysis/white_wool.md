# white_wool — deep analysis and exact-parity plan

Block family: `minecraft:white_wool` as representative of all 16
wool colours → ZaCraftntion `zc:white_wool` … `zc:black_wool`,
states **604–619**, tiles **142–157**. Analysed at HEAD `3bd2c32`.
Concurrent uncommitted work was present in the tree and is not
counted as landed here; the wool rows below are the landed rows.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps
(blocks/items read directly), Minecraft Wiki `Wool` / `Fire` /
`Sheep` / `Shears` / `Smelting` (map colours, flammability,
dyeing, sheep loop, fuel, consumers). Conflict order:
official > structured dump > Wiki. The dump has no map colours,
flammability, fuel, dye, or sheep data, so those are Wiki-sourced.

## 0. Verdict in one paragraph

The static cube skeleton is right — 16 single-state opaque cubes,
hardness/blast **0.8/0.8**, opacity 15, emission 0, full collision,
stack-64 items, self-drop, hand break 24 ticks / 1.2 s, wool sound
group, flammability data **ignite 30 / burn 60**, and Faithful
tiles in both packs — but the family shipped with the same
clone-from-appearance disease as the flower arm. **(1) 7 of 16 map
colours are wrong** (§1.2): magenta, light blue, cyan, purple,
blue, brown, and green; light blue/cyan are swapped, green clones
lime's value, and black is only correct by falling through a
wildcard arm that would silently paint any future `*_wool` key
black. The function still carries its own `[verify against Wiki
list]` comment — this analysis is that verification, and it fails.
**(2) Fuel is 0; Java wool burns 100 ticks** (0.5 items), the same
omission class as note block / bookshelf / dead bush before their
fixes. **(3) Tool tag is `None`; Minecraft shears break wool in
0.25 s**, and `ToolTag::Shears` already exists in the registry —
but the item model has one speed per tool while shears are
target-dependent (5 on wool, 15 on leaves/cobweb, 2 elsewhere),
so adding a shears item naively either breaks wool timing or
leaves/cobweb timing. Around those, the entire survival identity
is absent: no 4-string recipe, no dyeing recipes, only 2 of 16 dye
items, no shears item, no sheep entity at all, and no consumer
(bed, carpet, banner, painting, note-block guitar, vibration
damping, shepherd trades, structure generation). `--` after the
XS data fixes (map colours + explicit black, fuel 100, shears tag)
+ string/dye recipes + pin tests at family criteria, with
sheep/shears/consumers as recorded loop deferrals — or held until
the sheep loop lands, since shearing is this block's renewable
identity (owner Q1).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified (26.1): block ids **140–155**, single states
**2293–2308** (no properties on any colour), item ids **213–228**,
hardness **0.8**, resistance **0.8**, filterLight **15**,
emitLight 0, transparent false, material `wool`, stack 64,
self-drop for every colour. 1.21.11 rows are identical apart from
ids. Colour order in the dump is the dye order we landed: white,
orange, magenta, light blue, yellow, lime, pink, gray, light
gray, cyan, purple, blue, brown, green, red, black. White is the
**undyed** variant — unlike stained glass and terracotta there is
no separate plain block; every other colour is white wool plus
dye, and any colour can be re-dyed to any other, including back
to white with white dye. Bleach is Bedrock/Education only and
must not be imported.

Wiki infobox: renewable yes, tool any (shears fastest, §1.3),
blast 0.8, hardness 0.8, not luminous, opaque, **flammable Yes
(30)**, **catches fire from lava: Yes**, sound type `wool`,
note-block instrument **guitar**, stackable 64 same colour only.
Full cube: collision, targeting, redstone conduction, spawn
surface, and sight opacity all follow the opaque-cube rule with
no wool-specific exception. Push reaction normal, friction 0.6.
Tags include `wool` and `dampens_vibrations` (§1.6); the
`occludes_vibration_signals` behaviour is identity data, not
derivable from opacity — glass is sight-opaque and does not
dampen, wool does both.

### 1.2 Map colours — the verified table

Wiki `Wool` infobox, all 16, against the landed
`wool_map_color` (`builtin.rs:2297-2315`):

| State | Colour | Landed | Minecraft | Status |
|---|---|---|---|---|
| 604 | white | 8 | 8 SNOW | ✓ |
| 605 | orange | 15 | 15 COLOR_ORANGE | ✓ |
| 606 | magenta | 24 | **16 COLOR_MAGENTA** | ✗ |
| 607 | light_blue | 23 | **17 COLOR_LIGHT_BLUE** | ✗ swapped with cyan |
| 608 | yellow | 18 | 18 COLOR_YELLOW | ✓ |
| 609 | lime | 19 | 19 COLOR_LIGHT_GREEN | ✓ |
| 610 | pink | 20 | 20 COLOR_PINK | ✓ |
| 611 | gray | 21 | 21 COLOR_GRAY | ✓ |
| 612 | light_gray | 22 | 22 COLOR_LIGHT_GRAY | ✓ |
| 613 | cyan | 17 | **23 COLOR_CYAN** | ✗ swapped with light blue |
| 614 | purple | 26 | **24 COLOR_PURPLE** | ✗ |
| 615 | blue | 27 | **25 COLOR_BLUE** | ✗ |
| 616 | brown | 34 | **26 COLOR_BROWN** | ✗ |
| 617 | green | 19 | **27 COLOR_GREEN** | ✗ clones lime |
| 618 | red | 28 | 28 COLOR_RED | ✓ |
| 619 | black | 29 (wildcard) | 29 COLOR_BLACK | ✓ value, fragile arm |

The wrong values are dye-order guesses: magenta landed on
purple's 24, purple on brown's 26, blue on green's 27 — a shifted
run — while brown's 34 belongs to no wool colour at all. Anti-clone
warning: cobweb's map colour **3 WOOL** is the generic material
colour shared with beds and mushroom stem; it is **not** white
wool's 8 SNOW, and neither value may be "fixed" from the other.

### 1.3 Breaking and loot

- **Any tool or hand harvests; shears are fastest.** Default
  1.2 s (24 ticks), shears 0.25 s (5 ticks). Shears mining
  efficiency is target-dependent: **5 on wool**, 15 on leaves and
  cobweb, 2 elsewhere — `ceil(0.8*30/5) = 5` ticks in our formula.
  There is **no harvest gate**: `requires_correct_tool` must stay
  false. Cobweb's shears/sword gate is the wrong template to copy;
  for wool, shears are speed only.
- **Drop is always itself, 1 block.** Fortune does not change it,
  Silk Touch is irrelevant, explosion drop follows generic decay.
- Shears durability: **238** (JE; 239 is Bedrock), 1 point per
  block broken or sheep sheared, no damage on a failed shear
  attempt (already-shorn sheep). Crafted from **2 iron ingots**
  diagonally, inventory-legal (fits 2×2).

### 1.4 Obtaining — crafting and dyeing

- **4 string in a 2×2 square → 1 white wool**, inventory-legal.
  This is the only colour craftable without dye or sheep.
- **Any wool + matching dye → that colour**, shapeless,
  inventory-legal, one block per dye. Re-dyeing works from any
  colour to any colour in Java, including white dye back to
  white wool; dyeing a block the colour it already is still
  consumes the dye.
- Dye items exist for all 16 colours in Minecraft, sourced from
  flowers, minerals, smelting, mob drops, dye mixing, and trades.
  The wool recipes only need the dye items to exist; dye sources
  are their own wave, but a dye item with no source and no mixing
  recipe is creative-only and must be labelled as such, not
  presented as dyeing parity.

### 1.5 Obtaining — sheep

The renewable loop, and the block's survival identity:

- **Shearing an adult sheep yields 1–3 wool** of the sheep's
  colour, no damage to the sheep; Fortune/Looting do not affect
  the count. **Unshorn adult death drops 1 wool** (plus mutton);
  a sheared sheep drops no wool on death; lambs cannot be sheared
  and drop nothing.
- **Dyeing a sheep is permanent** until re-dyed: retained after
  shearing and regrowth, so one dye converts every future shear.
  A sheared sheep **cannot be dyed** until its wool regrows.
  Lambs inherit/mix parent colours by the dye-mix table [pull
  exact table from Mojang data before encoding]. A sheep named
  `jeb_` cycles rainbow visually but drops its true colour.
- **Regrowth requires grazing**: short grass, short dry grass,
  tall dry grass, and fern disappear; a grass block becomes dirt.
  Adult graze chance 1/1000 every other tick when able; babies
  1/50 and mature 1 minute faster per graze. With
  `mobGriefing=false` the block is unchanged but wool still
  regrows. No grass, no regrowth — the farm constraint is real.
- **Natural colours** (since 1.21.5, biome-group dependent): only
  white, light gray, gray, black, brown, and pink spawn
  naturally. Common colour 81.836% (white in temperate biomes,
  black in cold, brown in warm), three uncommon at 5% each, rare
  3%, pink 0.164% everywhere. The other ten colours come only
  from dye or breeding. Pre-1.21.5 fixed-white-majority tables
  must not be encoded.

### 1.6 Uses — every consumer

- **Fuel: 100 ticks** in furnace variants (0.5 items; two wool
  smelt one item, leftover burn time carries). All 16 colours.
- **Bed**: 3 matching wool + 3 any planks. **Carpet**: 2 matching
  wool → 3. **Banner**: 6 matching wool + 1 stick, base colour
  fixed at craft. **Painting**: any wool + 8 sticks, colour
  irrelevant to the result.
- **Note block**: wool underneath gives the **guitar** instrument.
  Instrument is per-block identity data; `BlockProps` has no such
  field today (note-block analysis owns that schema decision).
- **Vibration damping**: wool between a vibration source and a
  sculk sensor/shrieker/warden blocks detection; placing or
  breaking wool, walking/sprinting/jumping/landing on wool, and
  items dropped on wool are themselves undetected. This is the
  `dampens_vibrations` tag, not an opacity consequence.
- **Fire**: ignite odds **30**, burn odds **60**, catches fire
  from lava **yes** (Wiki `Fire` table, wool row grouped with
  leaves). Wool is the flammable-but-lava-unsafe counterpart to
  poppy's flammable-but-lava-safe; a fire engine that assumes
  "flammable ⇒ lava ignites" is correct for wool and wrong for
  poppy, so the lava bit belongs in the schema even though wool
  takes the default.
- **Generation**: woodland mansions (all colours except magenta,
  pink, purple), plains village shepherd/fletcher houses and
  meeting points (white, yellow), snowy village (light gray),
  pillager outpost tents (white), ancient cities (gray, blue,
  cyan, light blue). Shepherd chest loot includes wool/shears
  [verify exact table before encoding].
- **Trades**: shepherd novice buys 18 white/brown/black/gray wool
  for an emerald; apprentice sells 3 random-colour wool for an
  emerald [verify against current trade table before encoding].
- Current Wiki also lists wool slabs/stairs/harness; those are
  newer than the 26.1 / 1,168-block target scope and are **not**
  counted as gaps here [version-scope verify when BLOCK-LIST is
  extended].

## 2. Current ZaCraftntion behaviour (HEAD `3bd2c32`)

### 2.1 What is exact

- States 604–619 (`builtin.rs:199-230`), one state per colour,
  `opaque_cube(..., 0.8, ToolTag::None)` (`builtin.rs:2180-2195`):
  hardness 0.8, opacity 15, emission 0, full cube, collision,
  opaque render layer.
- Props arm `key.ends_with("_wool")` (`builtin.rs:2564-2570`):
  blast 0.8, `SoundGroup::Wool`, ignite 30, burn 60 — all exact.
  Defaults give friction 0.6, push Normal, `requires_correct_tool`
  false, and the shape-derived `sight_opaque = true` /
  `spawn_surface = true` (`builtin.rs:2328-2329`) match the
  opaque-cube rule.
- Self-drop via the generic `p.drop = Some(key)` default
  (`builtin.rs:2332`) and `resolve_loot` fallback; hand break
  `ceil(0.8*30/1) = 24` ticks, matching Minecraft. Any held tool
  also harvests, correctly, because the gate is off.
- Items: all 16 `block_item(...)` (`zc-items/src/lib.rs:362-377`),
  stack 64, placeable, `/give`-resolvable.
- Tiles 142–157, one per colour, same tile all faces
  (`zc-meshing/src/tiles.rs:296-327`, mapping `:711-726`),
  registered in `zc-render/src/resource_pack.rs:227-242` with 16
  entries in each Faithful pack manifest and 16 PNGs per pack.
  Pre-coloured, no tint channel — correct.

### 2.2 What is wrong today

1. **7 map colours wrong** (§1.2 table), shipped under a
   `[verify against Wiki list]` comment that was never resolved.
   Inert until a map consumer exists, but the data row is wrong
   in the schema that consumer will read. Black's wildcard arm
   (`_ => 29`) is a silent-failure trap of the wave-16/23 class:
   any future `*_wool` key becomes black instead of failing.
2. **Fuel 0 on all 16 items** — `block_item` hardcodes
   `fuel_ticks: 0`; Minecraft is 100. `fuel_block(..., 100)`
   already exists and is the one-line-per-row fix.
3. **Tool tag `None`** — when a shears item lands, wool gets no
   speed bonus and breaks in 1.2 s instead of 0.25 s. The tag
   change is safe today: `can_harvest` returns true for everyone
   while `requires_correct_tool` is false, so hand harvest is
   preserved. The deeper problem is item-side (§2.3).
4. **Zero tests name wool.** The map/fuel/tag errors shipped
   green for the same reason sandstone's harvest gate and
   poppy's map colour did: family arm, no per-block pin.

### 2.3 What is absent (systems, not row data)

- **No wool recipes at all.** `zc:string` exists
  (`zc-items/src/lib.rs:384`) but 4-string → white wool does not.
  No dyeing recipes. Only `zc:yellow_dye` and `zc:red_dye` exist
  (`:416-417`, from dandelion/poppy at `:1073-1088`); the other
  14 dye items, all dye sources, and dye mixing are absent.
  The recipe schema *can* express dyeing — `any_of` groups
  already model tag ingredients — but `craft_first` drains an
  `any_of` group in listed order, so with several colours in
  inventory a one-key dye craft would consume white first
  regardless of intent. That is the known one-key/chooser
  limitation, and dyeing makes it user-visible: recipe order
  decides which colour you lose.
- **No shears item, and the tool model cannot hold it.**
  `ItemKind::Tool` carries one `speed`; shears need 5 on wool,
  15 on leaves/cobweb, 2 elsewhere. Encoding speed 5 makes
  leaves/cobweb wrong, 15 makes wool break in 1 tick. Speed
  resolution must become target-dependent (tool × block tag/key)
  before or with the shears item — this is an architecture gap
  wool exposes, shared with leaves and cobweb.
- **No sheep.** `EntityKind` is pig/zombie/villager/item-drop/
  falling-block only (`zc-entities/src/types.rs:36-48`). No
  colour/sheared/age entity state, no use-item-on-entity seam
  (shearing, dyeing), no grazing block mutation, no breeding
  colour mix, no biome-group spawn colours, no sheep model or
  wool-layer tint. Wool is creative/`/give`-fed; there is no
  survival source except the missing string recipe.
- **No identity fields**: `BlockProps` has no note-block
  `instrument`, no `dampens_vibrations`, no lava-ignition bit.
  Wool's guitar/damping/lava-yes values have nowhere to live;
  each must land with its first consumer (note block, sculk,
  fire), pinned from §1.6 rather than re-derived.
- **No consumers**: no bed/carpet/banner/painting blocks or
  recipes, no fire engine (30/60 data ready), no furnace to burn
  the fuel in, no structures, no villager trades. Sound group
  exists; no audio consumer.
- **Colour identity is copy-pasted, not tabled.** Sixteen rows
  repeat across registry defs, `wool_map_color`, items, tiles,
  and pack manifests with no single canonical colour table —
  exactly how green cloned lime and black fell into a wildcard.
  Dye items, dyeing recipes, sheep colours, bed/carpet/banner
  colours, and trades will each need the same 16-row mapping;
  five more hand-copied tables guarantee five more drifts.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/hardness/blast/opacity | 16×1 state, 0.8/0.8, filterLight 15 | exact (604–619) | — |
| Shape/collision/tint/tiles | full cube, pre-coloured | exact; tiles 142–157 both packs | — |
| Break/loot by hand | 1.2 s, self-drop, any tool | exact (24 ticks) | — |
| Map colours | §1.2 table | **7 of 16 wrong**, black by wildcard | XS fix, pin all 16 |
| Flammability data | ignite 30 / burn 60 / lava yes | 30/60 exact; no lava bit, no engine | data ready, engine deferred |
| Fuel | **100 ticks** | **0** | XS fix ×16 |
| Shears break speed | 0.25 s (efficiency 5) | tag `None`, no shears item | XS tag + M tool model |
| Tool speed model | shears 5/15/2 by target | one speed per tool | architecture, with shears |
| String recipe | 4 string → white, inventory | absent (string item exists) | XS |
| Dyeing recipes | any wool + dye → colour, re-dye any→any | absent; 2/16 dye items | S recipes, M dye sources |
| Sheep loop | shear 1–3, dye permanent, graze regrow | no sheep entity/seam | L, identity gap |
| Natural colours | biome-group table, pink 0.164% | no sheep/biomes for it | with sheep + biomes |
| Bed/carpet/banner/painting | §1.6 recipes | absent | with those blocks |
| Note instrument | guitar | no field in `BlockProps` | with note-block schema |
| Vibration damping | `dampens_vibrations` | no field/system | with sculk |
| Generation/trades | mansions/villages/outpost/city, shepherd | none | with structures/trades |
| Tests | — | zero name wool | pin with XS fixes |

## 4. Plan (dependency order)

1. **XS data fixes, one commit** (`zc-registry`, `zc-items`):
   correct the 7 map colours from §1.2, give black an explicit
   arm and make the wildcard unreachable-or-zero so a future
   `*_wool` key fails a pin instead of painting black; switch
   all 16 items to `fuel_block(..., 100)`; change wool rows to
   `ToolTag::Shears` keeping `requires_correct_tool = false`
   (speed-only, hand still harvests — anti-cobweb pin). Remove
   the `[verify against Wiki list]` comment; this file is the
   verification.
2. **Canonical colour table** (`zc-registry`, consumed by
   `zc-items`): one 16-row descriptor (colour name, state, map
   colour, dye key) that registry props, items, and later
   recipes/sheep/trades read, replacing parallel match arms.
   Land it with step 1 or step 3, before dyeing adds a sixth
   copy. Item ids stay append-only; new dye/shears items append,
   never insert beside the wool rows.
3. **String + dyeing recipes** (`zc-items`): 4 string → white
   wool, `needs_table: false` (2×2 — the sandstone over-gate
   lesson); 16 dyeing recipes as `any_of: [(WOOL, 1)]` plus the
   matching dye ingredient, inventory-legal, re-dye any→any
   including white. Add the 14 missing dye items in the same
   wave so recipes resolve, but label source-less dyes
   creative-only until flower/mineral/mixing sources land;
   dye-mixing recipes belong to that source wave, with yields
   pulled from Mojang data, not guessed. Record the
   `craft_first` group-drain order as a known one-key limitation
   until the recipe chooser/grid lands.
4. **Shears item + target-dependent tool speed** (`zc-items`,
   `zc-sim`): generalise speed resolution to tool × target
   (shears 5 wool / 15 leaves+cobweb / 2 default) before adding
   `zc:shears` (2 iron ingots, inventory-legal, durability 238,
   stack 1). Durability cost on block break and on successful
   shear; failed shear attempts free. This unblocks leaves and
   cobweb timing in the same move — pin all three speeds.
5. **Sheep entity + use-on-entity seam** (`zc-entities`,
   `zc-sim`, `zc-terrain`): colour/sheared/age state; shear
   1–3 with seeded RNG, death drop 1 unshorn / 0 shorn / 0 lamb;
   dye application permanent, refused while shorn; grazing
   targets and chances from §1.5 with `mobGriefing` behaviour;
   breeding colour mix from Mojang table; biome-group natural
   colours (needs the biome set to grow past five); `jeb_`
   true-colour drop. Model/wool-layer rendering with the mob
   presentation wave; numbers here do not prove the look.
6. **Identity fields with first consumers** (`zc-registry`):
   `instrument = Guitar`, `dampens_vibrations = true`,
   lava-ignition bit defaulting yes for wool — each added when
   note block / sculk / fire engine reads it, values pinned
   from §1.6. Fire engine consumes the existing 30/60.
7. **Consumers as their systems land**: bed (3 matching wool +
   3 any planks), carpet (2 → 3), banner (6 + stick), painting
   (any wool + 8 sticks), shepherd trades, structure generation
   colour sets from §1.6. Each reads the step-2 colour table;
   none re-derives the 16 rows.

## 5. Pin tests to add

- Registry: states 604–619 keys in dye order; hardness/blast
  0.8/0.8, opacity 15, emission 0 for all 16; **map colour per
  §1.2 for every colour** (the anti-clone pin — magenta 16,
  light blue 17, cyan 23, green 27, brown 26 named explicitly);
  black explicit, unknown `*_wool` key does not resolve to 29;
  ignite 30 / burn 60; sound Wool; drop key is own key;
  `requires_correct_tool == false` while tool tag is Shears.
- Items/loot: stack 64 and **fuel 100** for all 16;
  `resolve_loot` hand/any tool → exactly 1 own colour;
  `break_ticks` hand = 24, shears = 5 once shears exist, and
  shears on leaves/cobweb = 15-efficiency timing (target-speed
  pin, not a global shears speed).
- Recipes: 4 string → white off-table; each dye + a *different*
  colour wool → target colour (re-dye proof, including white
  dye on red wool → white); dyeing consumes exactly 1 wool +
  1 dye; no bleach recipe exists.
- Meshing/render: tiles 142–157 both packs, tint None all faces,
  pack manifests contain all 16 names (substring-bug class:
  `gray_wool` vs `light_gray_wool`).
- When sheep lands: shear yield in 1..=3 of sheep colour,
  shorn death drops 0 wool, lamb shear refused, dye refused
  while shorn and retained after regrowth, graze converts
  grass block → dirt and regrows, `mobGriefing=false` regrows
  without conversion, natural-colour distribution table pinned
  per biome group with pink 0.164%.

## 6. Owner questions

- **Q1 `--` criteria**: after XS fixes + string/dye recipes +
  pins at family criteria (recommended, sheep/shears/consumers
  as named deferrals), or hold until the sheep loop gives it a
  renewable survival source? Same decision shape as
  short_grass/poppy — decide once for source-loop blocks.
- **Q2 dye wave scope**: all 14 missing dye items + dyeing
  recipes now with sources deferred (creative-only dyes
  labelled), or dyeing held until dye sources/mixing land so no
  item ships source-less?
- **Q3 colour table now or with dyeing**: canonical descriptor
  in the XS commit (touches registry+items together) or deferred
  to the recipe wave, accepting one more hand-copied table in
  between? (Recommend with XS fixes; the clone bugs are the
  evidence.)

## 7. Uncertainties flagged, not asserted

- Shepherd trade exact counts/prices and shepherd chest loot
  table; breeding colour-mix table; dye-mixing yields; baby
  graze cadence (1/50 under the same every-other-tick check
  assumed); wool slab/stairs/harness version scope against the
  26.1 target. Each needs Mojang data or a targeted Wiki check
  before encoding; none is guessed in the plan above. Map
  colours, flammability 30/60 + lava-yes, fuel 100, shears
  5/15/2 + durability 238, and the sheep yields above are
  verified, not flagged.
