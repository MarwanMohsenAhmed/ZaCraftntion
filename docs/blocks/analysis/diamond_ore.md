# diamond_ore — deep analysis and exact-parity plan

Status: studied; block long landed (state 17, one of the original
core rows) with `deepslate_diamond_ore` at state 649 and
`diamond_block` beside it. Java Edition is the target unless
stated. Sources: PrismarineJS minecraft-data 26.1 + 1.21.11
`blocks.json` (local `~/workspace/minecraft-data-ref/`), Minecraft
Wiki "Diamond Ore" generation data cross-checked against placed-
feature parameters (accessed 2026-12-26), and the current
ZaCraftntion code cited inline. No ids are claimed by this
document.

## 0. Verdict in one paragraph

The row is exact — single state, hardness/blast 3/3, opaque full
cube, iron-tier pickaxe gate, stone sound, map colour 11, Faithful
tile 19 in both packs, stack-64 block item, exactly 1 diamond
drop, deepslate sibling 4.5/3 map 59 — and unlike emerald it
*does* generate, so the survival loop closes. What is wrong is
everything around the row: **generation is an invented lattice**
(y −58..−16, peak −50, veins 2–4, stone host only) versus
Minecraft's four placed features (y −64..16 triangular toward the
floor, medium veins uniform −64..−4, large veins 1-in-9 chunks,
buried veins that never touch air, air-exposure discard 50/70/
100%), so our diamonds are shallower, smaller-veined, always
plain (never the deepslate variant, because deepslate host rock
does not generate), and cave walls show them at full density
where Minecraft thins them. **XP 3–7** (tied richest ore XP),
**Fortune** (up to 4 diamonds — the single most valuable Fortune
target in the game) and **Silk Touch** do not exist system-wide.
And the diamond item dead-ends: diamond tools exist as items but
have **no crafting recipes** (only wooden tools are craftable),
so mined diamonds can only compact 9⇄1 into `diamond_block`.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:diamond_ore`, block + item, stack 64 | data (26.1 block 203) |
| Block states | **1** (no properties; 26.1 state 5307, 1.21.11 state 5106) | data, both versions |
| Hardness / blast | 3 / 3 (deepslate sibling 4.5 / 3) | data + Wiki |
| Luminous / opacity | emission 0, `filterLight` 15 (fully opaque) | data |
| Collision / shape | full cube, solid, suffocating | data `boundingBox: block` |
| Waterloggable / flammable | no / no, does not catch fire from lava | Wiki infobox |
| Map colour | 11 STONE (host colour; deepslate sibling 59) `[verify]` | convention, as lapis/gold/emerald |
| Note-block instrument | bass drum | Wiki |
| Sound group | `stone` (deepslate sibling: deepslate) | Wiki |
| Push reaction | normal | Wiki general |
| Tags | `diamond_ores`, `mineable/pickaxe`, `needs_iron_tool`, `overworld_carver_replaceables` `[verify exact set]` | Wiki data values |
| Renewable | no (finite worldgen; villager trades give diamonds, never ore) | Wiki |

### 1.2 Breaking, tools, drops, XP

- **Iron pickaxe or better harvests** (iron/diamond/netherite;
  dump `harvestTools` lists exactly three). Stone, wood, gold,
  hand, or wrong tool: breaks eventually, drops **nothing**, no
  XP. Same gate as gold/emerald, a tier above lapis/redstone.
- Without Silk Touch: drops **1 diamond**.
- **XP: uniform 3–7 points** (mean 5) as orbs — tied with emerald
  for the richest ore XP (lapis 2–5, coal 0–2). Fortune does not
  affect XP; Silk Touch suppresses it; explosion destruction
  drops no XP.
- Fortune applies the ore-bonus multiplier
  `max(0, rand(fortune+2) − 1) + 1` to the single diamond:
  Fortune I mean 1.33 (1–2), II mean 1.75 (1–3), III mean 2.2
  (1–4). This is the highest-value Fortune interaction in the
  game; a Fortune III diamond vein is a defining progression
  moment.
- Silk Touch (iron+ pickaxe): drops the **diamond_ore block item**
  itself, no diamond, no XP. Only survival route to the block;
  also the standard "bank the ore, Fortune it later" strategy,
  which needs both enchantments to mean anything.
- Smelting a silk-touched ore yields **1 diamond** + 0.2 XP
  `[verify smelt XP]` — never better than mining, completeness
  only.
- Explosion: loot applies `explosion_decay`, survival probability
  `1/power` `[verify granularity in Mojang loot data]`.

### 1.3 Natural generation — four features, not one band

Diamond is placed by **four** Java placed features, all in
stone-family hosts (stone, granite/diorite/andesite patches, tuff,
deepslate; replacing deepslate — or tuff below y=0 — yields
`deepslate_diamond_ore`, every other host plain `diamond_ore`):

| Feature | Attempts/chunk | Height | Vein size | Air-exposure discard |
|---|---|---|---|---|
| `ore_diamond` (small) | 7 | trapezoid y −144..16 (in-world −64..16, densest at −64) | 4 | 50% |
| `ore_diamond_medium` | 2 | uniform y −64..−4 | 8 | 50% |
| `ore_diamond_large` | 1 in 9 chunks | trapezoid y −144..16 | 12 | 70% |
| `ore_diamond_buried` | 4 | trapezoid y −144..16 | 8 | 100% (never touches air) |

Consequences that define the mining experience:

- Density **keeps rising to the world floor**; y=−59 (lowest
  bedrock-free layer) is the branch-mining level, and ~42% of
  trapezoid attempts are aimed below the world and wasted.
- **Cave walls are thinned**: half or more of air-touching ore is
  discarded, and the buried feature (a large share of all
  diamonds) is invisible from caves entirely — branch mining
  through solid rock beats caving for volume. Any generator that
  places ore uniformly into cave walls inverts this.
- Because most mass sits below y=0, the **deepslate variant is
  the common form** in practice and plain `diamond_ore` is the
  minority (upper tail y 0..16 plus stone pockets). A generator
  that only ever places the plain variant inverts the ratio
  completely — the mirror image of emerald's rarity trap.
- Veins reach 12 blocks (large feature); a size-2..4-only world
  never produces the jackpot vein.

### 1.4 What the drop feeds

Diamond is the progression material: diamond tools/armour,
enchanting table (2 diamonds), jukebox, firework star, armour
trim, compacts 9⇄1 with `diamond_block` (beacon base). Here:
diamond pickaxe/axe/shovel/hoe items exist (speed 8, durability
1561) but **no recipe crafts any of them** — the only tool
recipes in the tree are the four wooden ones — and there is no
armour, enchanting table, jukebox, or trim. Compaction 9⇄1
round-trips correctly (unlike emerald's one-way trap), so mined
diamonds currently do exactly one thing: become a block and back.

## 2. Current ZaCraftntion behaviour

| Aspect | State | Evidence |
|---|---|---|
| Registry row | State 17 `zc:diamond_ore`, `opaque_cube(…, 3.0, Pickaxe)`; deepslate sibling 649 (4.5), `diamond_block` 648 | `crates/zc-registry/src/builtin.rs:2081`, const `:1233` |
| Props | blast 3.0, map 11, Stone sound, `tool_tier = Iron` (via `_` fallthrough in the shared ore arm), `requires_correct_tool`, `drop = zc:diamond`; sibling arm map 59, Deepslate sound, Iron, same drop | `builtin.rs:4488`, sibling `:3586` |
| Harvest gate | pickaxe tag + tier ≥ Iron; stone/gold/hand correctly refused | `can_harvest`, `crates/zc-items/src/lib.rs` |
| Loot | schema drop: exactly 1 diamond when harvestable; no counted arm needed | `resolve_loot` `lib.rs:954` |
| Items | block items for ore/deepslate/block + `zc:diamond` material + 4 diamond tools all exist; `/give` resolves | `lib.rs:141`, `:196`, `:242` |
| Recipes | 9 diamond ⇄ diamond_block both directions, correct; **no diamond tool/armour/enchanting recipes** — only wooden tool recipes exist | `lib.rs:1449`, `:1666` |
| Texture | Tile 19 (deepslate sibling bundled), Faithful 32x+64x, no tint | `crates/zc-meshing/src/tiles.rs:49`, `resource_pack.rs:104` |
| Generation | Invented lattice: y −58..−16, peak −50, `base_prob` 0.105, veins 2–4, **replaces `builtin::STONE` only** — no deepslate/tuff/igneous hosts, so `deepslate_diamond_ore` never generates and plain ore appears at y −58 where Minecraft is deepslate; no air-exposure discard (cave walls full density); nothing above y −16 (Minecraft tail reaches 16); no medium/large/buried features | `crates/zc-terrain/src/features.rs:296`, host check `:427` |
| XP | Absent system-wide; no orbs/level/HUD/loot XP channel | `resolve_loot` signature |
| Fortune/Silk | Absent; no enchantment context | shared with all ores |
| Consumers | Diamond dead-ends at compaction; tools uncraftable | §1.4 |
| Tests | Terrain tests pin `diamond_ore_blocks > 0` and gold > diamond counts; **no loot/tier tests name diamond** (stone-refusal, iron-drop unpinned) | `crates/zc-terrain/tests/terrain_tests.rs:357` |

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | Generation is an invented band, not the four features: wrong height curve (peak −50 vs floor-loaded −64), no y −15..16 tail, veins capped 4 (no 8/12), no buried feature | **High** | zc-terrain worldgen |
| 2 | Stone-only host: `deepslate_diamond_ore` never generates; plain ore at deep y inverts the plain/deepslate ratio | **High** (shared with deepslate stratification) | zc-terrain host-rock |
| 3 | No air-exposure discard: cave walls show full density, buried-ore identity absent | Medium | zc-terrain worldgen |
| 4 | XP 3–7 absent (no XP system) | High (shared) | XP core |
| 5 | Fortune (→4, highest-value target) + Silk Touch absent | High (shared) | zc-items loot context |
| 6 | Diamond tools exist but uncraftable; diamond dead-ends at compaction | Medium, S fix | zc-items recipes |
| 7 | No furnace smelt of silk ore → 1 diamond | Low (shared) | furnace wave |
| 8 | Explosion decay unmodelled (no explosion loot) | Low (shared) | zc-behavior TNT |
| 9 | No diamond loot/tier pin tests | Medium, XS | zc-items tests |
| 10 | Map colour 11 by host convention, not Mojang-verified; tier reached via `_` fallthrough in shared ore arm (a future ore added to the arm silently inherits Iron + diamond drop) | Low | verification pass / registry hygiene |

## 4. Exact-parity plan (dependency order)

1. **XS, now:** pin tests — stone/gold/hand loot empty, iron loot
   exactly 1 diamond, deepslate sibling identical loot at
   hardness 4.5, break ticks iron vs diamond pickaxe. Make the
   ore arm's tier/drop matches explicit per key (kill the `_`
   fallthrough that currently gives diamond its Iron tier and
   drop by elimination).
2. **S, now:** diamond tool recipes (pickaxe/axe/shovel/hoe,
   shaped patterns approximated by the current ingredient-list
   recipe model, `needs_table: true`) so mined diamonds feed
   progression; same pass can add stone/iron/gold tool recipes —
   wooden-only crafting is the shared hole. Exact shaped-pattern
   parity waits for the crafting grid.
3. **Generation (worldgen wave):** replace the diamond lattice
   row with the four placed features (§1.3 table): attempts,
   trapezoid −144..16 / uniform −64..−4 heights, vein sizes
   4/8/12/8, air-exposure discard 0.5/0.5/0.7/1.0, host set
   stone/igneous/tuff/deepslate with deepslate-host → deepslate
   variant. Blocked in part on deepslate stratification (host
   rock below y=0) — until then, at minimum extend the band to
   −64..16 floor-loaded and add discard, and record the
   plain/deepslate inversion as known-wrong rather than tuning
   `base_prob` to compensate.
4. **XP core (shared):** per-block XP range (diamond uniform
   3–7), suppressed by Silk, unaffected by Fortune, none on
   explosion. Diamond + emerald are the 3–7 pins.
5. **Enchantment context (shared):** Fortune multiplier on the
   single drop (means 1.33/1.75/2.2), Silk returns block item —
   together they unlock the bank-and-Fortune strategy.
6. **Consumers (shared, later):** armour, enchanting table,
   jukebox, beacon base set including diamond_block, furnace
   smelt, explosion decay through counted loot channel.

`--` recommendation: not yet. The row and drop are exact and the
block is survival-obtainable, but generation teaches the wrong
world (shallower, plain-variant, cave-visible, small veins) and
the drop feeds nothing. Award `--` when generation step 3 (with
deepslate hosts) + XP step 4 land, Fortune/Silk/consumers as
recorded shared deferrals — or earlier only under an explicit
owner cube/core criteria decision applied to all ores at once.

## 5. Owner questions

1. Diamond tool recipes now (S, ingredient-list approximation),
   or wait for shaped crafting grid? (Recommend now — a mined
   diamond that crafts nothing breaks the progression loop the
   ore exists for.)
2. Generation: full four-feature replacement in the worldgen
   wave (recommended), or interim band extension + discard
   before deepslate stratification lands?
3. Does diamond pull the deepslate-stratification queue forward,
   since it is the ore most inverted by stone-only hosts?
4. `--` scope for ores: hold for generation+XP (recommended), or
   family criteria with those deferred?

## 6. Uncertainty

Flagged inline: map colour provenance, exact tag set, smelt XP,
explosion-decay granularity. Hardness/blast/gate, 1 diamond,
XP 3–7, Fortune means, and the four-feature generation table
(attempts, heights, vein sizes, discard chances) are dump +
Wiki/placed-feature verified. Exact vein-growth algorithm and
per-biome feature ordering need Mojang worldgen data; nothing
above is invented.
