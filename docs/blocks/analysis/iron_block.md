# iron_block — deep analysis and exact-parity plan

Block: `minecraft:iron_block` ("Block of Iron") →
ZaCraftntion `zc:iron_block`, state **644**, tile **182**.
Analysed at HEAD `eb86a86` (registry 650 states, tiles 188/256).
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps
(read directly), Minecraft Wiki `Block of Iron` (map colour,
sound type, instrument, loot, uses), current ZaCraftntion code.
Conflict order: official > structured dump > Wiki. The dump has
no map colour, sound type or instrument, so those are
Wiki-sourced and flagged as such.

## 0. Verdict in one paragraph

The visible cube landed, but its Phase-0 property row did not.
State 644 has the right key, hardness 5.0, pickaxe tag, opaque
full-cube geometry, stack-64 item, Faithful tile 182 in both
packs, self-drop identity, and both reversible 9-ingot recipes.
However, `apply_minecraft_props` has **no `zc:iron_block` arm at
all**, so the block silently keeps neutral defaults: blast
resistance **0 instead of 6**, map colour **0/none instead of
6 METAL**, sound **Stone instead of the dedicated `iron` sound
type**, tool tier **None instead of Stone**, and
`requires_correct_tool=false` instead of true. That last pair is
gameplay-visible today: bare hand breaks it in 150 ticks and
receives the block, whereas Minecraft takes 500 ticks and drops
nothing; wooden and golden pickaxes likewise wrongly harvest.
This is not an iron-only typo: every wave-23 cube
(`gold_block`, `iron_block`, `bricks`, `bookshelf`,
`mossy_cobblestone`, `diamond_block`,
`deepslate_diamond_ore`) has only its `opaque_cube` row and no
props arm, so the wave report's tier/blast claims are not live
for any of them. The immediate fix is one explicit iron arm
plus a sibling audit and pin tests. The larger identity
consumers — smelting raw iron into ingots, beacon base, iron
golem construction, anvil recipe, and note-block iron
xylophone — are absent systems and must be recorded, not faked.
No `--` until the property row and mining gate are exact and
pinned; whether `--` then waits for beacon/golem/anvil/smelting
is an owner criteria decision (§6).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified in both 26.1 and 1.21.11 (only numeric ids/state
ids differ): single state with no properties, hardness **5.0**,
blast resistance **6.0**, `filterLight` **15**, `emitLight` 0,
transparent false, full-block bounding box, stack size **64**,
material `incorrect_for_wooden_tool`, drops itself. In 26.1 it
is block id 175, state 2339, item id 90; in 1.21.11 block id
174, state 2138, item id 90.

Wiki infobox/data values:

- renewable: yes (through renewable iron supply);
- flammable: no; does not catch fire from lava;
- map colour: **6 METAL**, rgb 167,167,167;
- note-block instrument: **Iron Xylophone**;
- sound type: dedicated **`iron`**
  (`block.iron.break/place/hit/fall/step`), not generic
  `metal` and not stone;
- Java block tags: `beacon_base_blocks`, `mineable/pickaxe`,
  `needs_stone_tool`.

Three clone traps matter:

1. **Stone-tier gate despite being iron.** A stone pickaxe is
   enough; the block does not require an iron pickaxe merely
   because it is made of iron.
2. **Dedicated iron sound.** `SoundGroup::Metal` would be
   closer than the current Stone default, but still not exact:
   Java uses the `iron` sound type for this block.
3. **Instrument is independent data.** Iron xylophone cannot be
   derived safely from sound group or map colour; lapis block
   already proves those axes diverge. It needs the future
   per-block instrument field planned in `note_block.md`.

### 1.2 Breaking and drops

A stone pickaxe or better is required to obtain the block.
Hand, wooden pickaxe, golden pickaxe and wrong tools break it
eventually but drop nothing. The dump harvest set is exactly
copper, stone, iron, diamond and netherite pickaxes. Golden is
fast but remains wood-tier for harvesting.

Minecraft breaking times and the equivalent 20 TPS tick counts
are:

| Tool | Speed | Harvests | MC time | MC ticks |
|---|---:|---|---:|---:|
| Hand / wrong tool | 1 | no | 25 s | 500 |
| Wooden pickaxe | 2 | no | 12.5 s | 250 |
| Golden pickaxe | 12 | no | 2.1 s | 42 |
| Stone pickaxe | 4 | yes | 1.9 s | 38 |
| Copper pickaxe | 5 | yes | 1.5 s | 30 |
| Iron pickaxe | 6 | yes | 1.25 s | 25 |
| Diamond pickaxe | 8 | yes | 0.95 s | 19 |
| Netherite pickaxe | 9 | yes | 0.85 s | 17 |

The drop is always exactly one `iron_block` when harvested.
Fortune does not multiply it and Silk Touch changes nothing:
the normal drop is already the block, never nine loose ingots.
Explosion behaviour uses blast resistance 6.0; whether an
explosion-destroyed block drops is subject to the shared
explosion loot-decay rule (1/power), which ZaCraftntion does
not model yet. Piston push reaction is normal, friction is the
ordinary 0.6, it is a full opaque spawn/sight surface, and it
does not fall, burn, emit light or receive random ticks.

### 1.3 Crafting recipes

Dump-verified recipes naming the block:

- **Compact:** shaped 3×3, nine `iron_ingot` → one
  `iron_block`. Table-only by shape.
- **Uncraft:** shapeless, one `iron_block` → **nine**
  `iron_ingot`. Inventory-legal.
- **Anvil ingredient:** shaped recipe with three iron blocks
  across the top row, one iron ingot in the centre, and three
  iron ingots across the bottom row → one anvil. Total iron
  cost is 31 ingots.

The dump also has nine `iron_nugget` → one `iron_ingot`, but
neither the nugget item nor that recipe exists in
ZaCraftntion yet. No recipe smelts an iron block, uses it as
fuel, or substitutes `raw_iron_block` for it. In particular,
raw iron blocks are **not** beacon bases or golem material;
they must be uncrafted, smelted into ingots, then compacted.

### 1.4 Uses and consumers

1. **Compact storage:** one stack represents 576 ingots and
   reverses losslessly.
2. **Beacon base:** iron block is in `beacon_base_blocks`.
   A beacon needs a complete 3×3 layer directly beneath it;
   optional complete 5×5, 7×7 and 9×9 pyramid layers below
   raise the level. Layers may mix iron, gold, diamond,
   emerald and netherite blocks. A full iron pyramid is
   9 + 25 + 49 + 81 = **164 blocks** (1,476 ingots). Lapis
   and raw-metal blocks are excluded; the valid set must be
   explicit data, never "all storage cubes".
3. **Iron golem construction:** four iron blocks in a T shape
   with a carved pumpkin or jack o'lantern placed last on top
   of the centre immediately spawn an iron golem and consume
   the five blocks. The four corner spaces beside the upper
   T must be replaceable/air in Java; obstructing them
   prevents construction. This is a placement-triggered
   multi-block pattern, not a crafting recipe.
4. **Anvil crafting:** three blocks plus four ingots, above.
5. **Note block:** an iron block directly below a note block
   selects the iron-xylophone instrument.

### 1.5 Obtaining and survival source chain

The block does not generate as terrain. Wiki structure loot
lists it in bastion-remnant generic chests (1, 19%) and
treasure chests (2–5, 33.7%), and Java trial-chamber ominous
vaults (1, 11%) and intersection chests (1–2, 39.7%). Those
percentages are loot-table outcomes, not generation rules to
hand-code without structure/loot data.

The ordinary survival chain is iron ore/deepslate iron ore →
raw iron → furnace/blast-furnace smelting → iron ingot → nine
ingots compacted. Renewable ingot sources also exist through
iron-golem drops and trading/loot, but none is needed to define
this row. In ZaCraftntion today terrain generates iron ore and
mining yields `zc:raw_iron`, and `zc:iron_ingot` exists as a
material, but there is no furnace/smelting system connecting
them. The only in-tree recipe producing an ingot is uncrafting
an iron block, so the compact/uncraft pair is currently a
closed creative-fed loop rather than a survival-obtainable
storage block.

## 2. ZaCraftntion today (HEAD `eb86a86`)

### 2.1 What is exact

- **Registry identity:** `IRON_BLOCK = 644`,
  `opaque_cube("zc:iron_block", 5.0, ToolTag::Pickaxe)` gives
  opacity 15, emission 0, all-face occlusion, opaque render
  layer, full-cube shape and collision.
- **Default-derived fields:** `apply_minecraft_props` sets
  sight-opaque and spawn-surface from the opaque full cube,
  and pre-seeds `drop = Some("zc:iron_block")`, so self-drop
  identity is correct. Friction 0.6, push Normal,
  ignite/burn 0/0, gravity/random-tick/replaceable false also
  match Minecraft.
- **Item:** `block_item("zc:iron_block", builtin::IRON_BLOCK)`
  gives stack 64, fuel 0 and placement of state 644.
  `zc:iron_ingot` is a stack-64 material.
- **Recipes:** nine ingots → block with `needs_table: true`,
  and block → nine ingots with `needs_table: false`. Counts
  and table gating are count-model equivalents of the shaped
  and shapeless Minecraft recipes. Round-trip is lossless.
- **Meshing/render:** tile 182 on all faces, Faithful PNGs are
  bundled at 32×32 and 64×64 with entries in both
  `pack.toml` files, and no tint is applied.

### 2.2 The missing props arm

There is no `"zc:iron_block"` match arm in
`apply_minecraft_props`. The only registry occurrence besides
the constant is the `opaque_cube` definition. Therefore these
`BlockProps::DEFAULT` values remain live:

| Field | ZaCraftntion now | Minecraft | Consequence |
|---|---:|---:|---|
| Blast resistance | 0.0 | 6.0 | Wrong explosion data; current TNT code only distinguishes `<100`, so both values are destroyed in its fixed radius today, but any falloff/resistance model inherits the error |
| Map colour | 0 (none) | 6 METAL | Invisible/wrong on maps |
| Sound | Stone | dedicated `iron` | Wrong break/place/hit/step identity once audio consumes the field |
| Tool tier | None | Stone | No tier gate |
| Requires correct tool | false | true | Hand/wrong tools harvest |

`can_harvest` returns true immediately when
`requires_correct_tool` is false. `break_ticks` then uses the
harvestable factor 30 instead of the non-harvest factor 100.
Current live mining is therefore:

| Tool | Ours now | Minecraft | Result now |
|---|---:|---:|---|
| Hand / wrong tool | 150 ticks, drops | 500, no drop | Wrong time and loot |
| Wooden pickaxe | 75, drops | 250, no drop | Wrong time and loot |
| Golden pickaxe | 13, drops | 42, no drop | Wrong time and loot |
| Stone pickaxe | 38, drops | 38, drops | Exact |
| Iron pickaxe | 25, drops | 25, drops | Exact |
| Diamond pickaxe | 19, drops | 19, drops | Exact |

Copper and netherite pickaxe items do not exist yet, so their
30- and 17-tick rows cannot be exercised in game. Existing
stone/iron/diamond rows are exact only because hardness and
tool speeds were already right; they do not prove the gate.

### 2.3 Wave-23 sibling scope

The same omission affects all seven cubes added in wave 23.
A search of `builtin.rs` finds each key only in its
`opaque_cube` row: gold, iron, bricks, bookshelf, mossy
cobblestone, diamond and deepslate diamond ore. Bookshelf has
a special three-book loot arm in `zc-items`, but its registry
blast/map/sound/tier/gate fields are still defaults; deepslate
diamond ore likewise has no live diamond drop or iron-tier
gate from a props arm. This analysis does not assign those
siblings' values, but the iron fix should trigger an audit of
the whole batch before another cube-helper wave repeats it.
The class fix is a completeness guard or checklist for newly
added opaque cubes: hardness alone is not a finished row.

### 2.4 Absent consumers and source links

- No furnace, blast furnace, smelting recipe table, XP from
  smelting, or fuel consumption; `raw_iron` cannot become
  `iron_ingot` in survival.
- No iron nugget item or 9-nugget ingot recipe.
- No beacon block, pyramid scan, beacon effects, or
  `beacon_base_blocks` data field/tag system.
- No iron golem entity or multi-block construction trigger;
  carved pumpkin/jack o'lantern placement pattern is absent.
- No anvil block/item/recipe or anvil UI/damage states.
- Note block exists as state 603, but `BlockProps` has no
  instrument field and there is no note playback system, so
  iron xylophone identity has nowhere to live.
- No bastion/trial-chamber structures, container loot tables
  or vaults.
- No dedicated `SoundGroup::Iron`; the enum has generic
  `Metal`, but no audio consumer was found that would make
  the distinction audible yet.
- Zero tests name `iron_block`, `IRON_BLOCK` or state 644.
  Recipe key resolution is covered only incidentally by the
  generic guard; nothing pins blast, map, sound, tier, gate,
  mining ticks or loot.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | Missing props arm: blast 0 vs 6, map 0 vs 6, Stone sound vs `iron`, tier None vs Stone, gate false vs true | **High — live mining/loot bug** | XS arm + `SoundGroup::Iron` variant |
| 2 | Hand/wood/gold wrongly harvest in 150/75/13 ticks instead of 500/250/42 with no drop | **High** | Fixed by gap 1; pin all rows |
| 3 | Same missing-arm defect across all wave-23 cubes; wave report overstates landed tiers/blast | High, family-wide | S audit + per-block arms/tests |
| 4 | No smelting: raw iron cannot become ingots, so block is not survival-obtainable through its normal chain | High for survival loop | L furnace/smelting wave |
| 5 | Beacon base identity/system absent | Medium | L beacon wave; explicit base set |
| 6 | Iron golem T-pattern construction and entity absent | Medium | L entity + placement-pattern wave |
| 7 | Anvil recipe/block absent despite ingredients existing | Medium | M/L anvil wave |
| 8 | Iron-xylophone instrument has no field/consumer | Low now, identity later | S with note-block instrument field |
| 9 | Iron nugget item/recipe absent | Low | XS item + recipe |
| 10 | Structure loot (bastion/trial chambers) absent | Low | L structures/loot wave |
| 11 | Copper/netherite pickaxes absent | Low | S tool wave |
| 12 | Zero iron-specific tests; defect shipped green | Medium | XS pin list §5 |
| 13 | Shared deferrals: shaped-grid modelling, craft-priority chooser, explosion falloff/drop decay, audio samples/engine | Low/shared | Shared waves |

Craft-priority note: holding nine ingots and one iron block at
a table makes one-key `craft_first` choose compacting another
block before uncrafting, because table recipes run first and
the compact recipe precedes the uncraft recipe. That is the
known one-key chooser limitation, not incorrect recipe data;
away from a table, uncrafting is reachable.

## 4. Exact-parity plan

1. **Land the iron props arm first (XS).** Add an explicit
   `"zc:iron_block"` arm setting blast resistance 6.0, map
   colour 6, tool tier Stone and `requires_correct_tool=true`.
   Add `SoundGroup::Iron` rather than silently using generic
   Metal, unless the owner explicitly decides sound groups are
   approximate families; if Metal is chosen as an interim, the
   deviation must be named in code/report. Keep the existing
   default self-drop or state it explicitly for readability.
2. **Audit wave 23 in the same pass.** Give gold, bricks,
   bookshelf, mossy cobblestone, diamond and deepslate diamond
   ore their own verified arms; do not copy iron values across
   the batch. Add a guard/checklist so a new `opaque_cube`
   cannot ship with neutral blast/map/gate by omission. Any
   intentional default must be allowlisted with a reason.
3. **Pin mining and recipes (§5)** in the same commit. The
   anti-clone pins are stone-pickaxe harvests, golden-pickaxe
   does not, map is 6, blast is 6, and uncraft yields nine.
4. **Furnace/smelting wave contract:** raw iron and iron ore
   smelt to iron ingot (blast furnace faster where applicable),
   with fuel/XP semantics owned by that system. Add iron
   nugget + 9-nugget recipe with the item wave. Do not add a
   crafting shortcut from raw iron to ingot/block.
5. **Beacon contract:** valid base set is explicitly
   {iron, gold, diamond, emerald, netherite}; scan complete
   3×3/5×5/7×7/9×9 layers, mixed materials allowed, lapis and
   raw iron excluded with negative tests.
6. **Golem contract:** placement of carved pumpkin/jack
   o'lantern last checks the T pattern in all four horizontal
   orientations, required clear corner cells, consumes four
   iron blocks plus the head block, and spawns the golem
   immediately. Pattern recognition belongs in the shared
   placement/edit seam, not a viewer-only special case, so
   replay/save/setblock semantics can be decided explicitly.
7. **Anvil contract:** shaped 3 blocks + 4 ingots recipe when
   anvil states/UI land; count-model recipe alone would make
   an inert anvil item and should not be faked early.
8. **Note-block contract:** add per-block instrument data with
   harp default; iron block maps to iron xylophone. Never
   derive it from `SoundGroup::Iron`, map colour 6, or a
   `_block` suffix.
9. **Structures/loot:** add bastion/trial-chamber loot only
   from structure loot-table data; do not scatter iron blocks
   in terrain to imitate chest loot.

## 5. Tests to pin

- Registry: state 644 key `zc:iron_block`, hardness 5.0,
  blast **6.0**, opacity 15, emission 0, map **6**, sound
  **Iron** (or explicitly documented interim Metal), tier
  Stone, requires-correct-tool true, push Normal,
  flammability 0/0, friction 0.6, drop `zc:iron_block`.
- Mining ticks/loot: hand 500/no drop, wooden pickaxe
  250/no drop, golden pickaxe 42/no drop, stone 38/one block,
  iron 25/one block, diamond 19/one block. Add copper 30 and
  netherite 17 when those tools exist.
- Wrong-tool negative: an iron axe/shovel/hoe does not
  harvest merely because its tier is high; pickaxe tag and
  stone tier are both required.
- Recipes: 9 ingots at a table → 1 block and consumes all 9;
  8 ingots refuses; 9 ingots without a table refuses; 1 block
  anywhere → 9 ingots; round-trip 9 → block → 9 is lossless.
- Items/render: both keys resolve, stack 64, fuel 0, block
  item places state 644, tile 182 on all six faces, no tint.
- Completeness guard: every wave-23 cube has non-default
  verified props or an explicit allowlist entry; at minimum
  assert iron blast/map/gate are not neutral defaults.
- Future consumer negatives/positives, written when systems
  land: raw iron block does not power a beacon or build a
  golem; mixed valid beacon layers activate; obstructed golem
  T does not spawn/consume; pumpkin placed before the final
  iron block does not trigger construction; note block on
  iron selects iron xylophone; anvil recipe consumes exactly
  3 blocks + 4 ingots.

## 6. Owner questions

1. Add `SoundGroup::Iron` now for exact sound-type data, or
   use generic `Metal` until the audio wave and accept a named
   deviation? Recommendation: add Iron now; the enum already
   carries other dedicated Minecraft sound types.
2. After the props arm + pins, may iron block earn `--` at
   family criteria with smelting/beacon/golem/anvil/note
   instrument as recorded consumer deferrals, or should `--`
   wait until at least smelting makes it survival-obtainable?
   Recommendation: hold `--` until smelting lands, because
   compact storage is the block's core survival function and
   currently its ingredient has no survival source.
3. Should the wave-23 sibling audit be one corrective commit
   before the next five-block batch? Recommendation: yes;
   otherwise the same neutral-default defect keeps shipping
   behind correct-looking textures and recipes.

## 7. Uncertainty

- Map colour 6 METAL, dedicated `iron` sound type, iron
  xylophone instrument, tags and structure-loot percentages
  are Wiki-sourced; the local structured dump does not carry
  those fields. Hardness, blast, opacity, stack, harvest set,
  drop and recipes are dump-verified in two versions.
- Wiki lists a newer "sulfur cube archetype: Slow Flat" for
  iron block. No such mob/field exists in ZaCraftntion; it is
  out of scope here and should not drive a speculative props
  field.
- Exact golem clear-cell/replaceable semantics and beacon
  effect/level rules should be pulled from current Java data
  or decompiled behaviour in their own waves; this file pins
  the iron-block-facing contract, not every consumer rule.
- Explosion drop probability is not asserted beyond the shared
  1/power decay deferral already recorded by the programme.
