# emerald_ore — deep analysis and exact-parity plan

Status: studied; block landed in the current wave (state 794, with
`deepslate_emerald_ore` 795 and `emerald_block` 796) as a static row.
Java Edition is the target unless stated. Sources: PrismarineJS
minecraft-data 26.1 + 1.21.11 `blocks.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Emerald Ore"
(accessed 2026-12-26), and the current ZaCraftntion code cited
inline. No ids are claimed by this document beyond the landed row.

## 0. Verdict in one paragraph

The row itself is exact — single state, hardness/blast 3/3, opaque
full cube, iron-tier pickaxe gate, stone sound, map colour 11,
Faithful tile 319 in both packs, stack-64 block item, 1 emerald
drop — and the deepslate sibling (4.5/3, map 59, deepslate sound)
plus the 9-emerald compaction recipe landed with it. What is
missing is the block's entire identity: **emerald ore is the
biome-gated ore**. In Minecraft it generates *only* in mountain and
windswept-hills biomes, with a triangular height distribution
peaking at y=232 — above our world's ceiling of 191 — so neither
our biome set (Ocean/Plains/Forest/Desert/RockyHills) nor our height
range can even express its generation, and the block is
survival-unobtainable. On top of that, **XP 3–7** (the richest ore
XP in the game), **Fortune** (up to 4 emeralds) and **Silk Touch**
do not exist system-wide. Emerald the item is also a dead end: no
villager trading (its defining consumer), and the compaction is
one-way — 9 emeralds → block exists, block → 9 emeralds does not.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:emerald_ore`, block + item, stack 64 | data (26.1 block 398) |
| Block states | **1** (no properties; 26.1 state 9573, 1.21.11 state 9372) | data, both versions |
| Hardness / blast | 3 / 3 (deepslate sibling 4.5 / 3) | data + Wiki |
| Luminous / opacity | emission 0, `filterLight` 15 (fully opaque) | data |
| Collision / shape | full cube, solid, suffocating | data `boundingBox: block` |
| Waterloggable / flammable | no / no, does not catch fire from lava | Wiki infobox |
| Map colour | 11 STONE (host colour; deepslate sibling 59) `[verify]` | convention, as lapis/gold |
| Note-block instrument | bass drum | Wiki |
| Sound group | `stone` (deepslate sibling: deepslate) | Wiki |
| Push reaction | normal | Wiki general |
| Tags | `emerald_ores`, `mineable/pickaxe`, `needs_iron_tool`, `overworld_carver_replaceables` `[verify exact set]` | Wiki data values |
| Renewable | no (finite worldgen; villagers trade emeralds, never ore) | Wiki |

### 1.2 Breaking, tools, drops, XP

- **Iron pickaxe or better harvests** (iron/diamond/netherite; dump
  `harvestTools` lists exactly three). Stone, wood, gold, hand, or
  wrong tool: breaks eventually, drops **nothing**, no XP. This is
  a tier above lapis/redstone (stone) — same gate as diamond/gold.
- Without Silk Touch: drops **1 emerald**.
- **XP: uniform 3–7 points** (mean 5) as orbs — the highest ore XP
  (diamond also 3–7; lapis 2–5; coal 0–2). Fortune does not affect
  XP; Silk Touch suppresses it; explosion destruction drops no XP.
- Fortune applies the ore-bonus multiplier
  `max(0, rand(fortune+2) − 1) + 1` to the single emerald:
  Fortune I mean 1.33 (1–2), II mean 1.75 (1–3), III mean 2.2
  (1–4).
- Silk Touch (iron+ pickaxe): drops the **emerald_ore block item**
  itself, no emerald, no XP. Only survival route to the block.
- Smelting a silk-touched ore yields **1 emerald** + 0.2 XP
  `[verify smelt XP]` — never better than mining, completeness only.
- Explosion: loot applies `explosion_decay`, survival probability
  `1/power` `[verify granularity in Mojang loot data]`.

### 1.3 Natural generation — the identity

Emerald ore is the only common ore gated by **biome**, not just
depth:

- Biomes (Java): meadow, cherry grove, grove, snowy slopes, jagged
  peaks, frozen peaks, stony peaks, windswept hills, windswept
  gravelly hills, windswept forest. Nowhere else, at any depth.
- **100 attempts per chunk**, blobs of 0–3 ores (veins are tiny;
  most attempts place nothing or a singleton), **can be exposed to
  the sky** (no discard-on-air-exposure, unlike buried lapis).
- Height: **y −16..320, triangular, peak at y=232**. The peak is
  above ZaCraftntion's world ceiling (`MAX_Y = 191`,
  `crates/zc-world/src/column.rs`), and most of the distribution's
  mass sits in tall-mountain terrain we do not generate.
- Host rocks: stone, andesite, diorite, granite, tuff (JE),
  deepslate. Replacing deepslate (or tuff below y=0) yields
  `deepslate_emerald_ore`; every other host yields plain
  `emerald_ore`. Because the distribution peaks at 232 and only
  reaches deepslate at its −16..8 tail, the deepslate sibling is
  **extremely rare** — one of the rarest natural blocks in the
  game. Any generation that places the two variants by depth band
  with comparable frequency inverts this completely.

### 1.4 What the drop feeds

Emerald is the villager-trading currency (its defining consumer),
compacts 9⇄1 with `emerald_block` (beacon base material), and is
an armour-trim material. Here: no trading, no beacon, no trim;
compaction exists only forward (9 → block), so emeralds stored as
a block are currently unrecoverable — a one-way trap no other
storage block here has (lapis/iron/gold/diamond all round-trip).

## 2. Current ZaCraftntion behaviour

| Aspect | State | Evidence |
|---|---|---|
| Registry row | State 794 `zc:emerald_ore`, `opaque_cube(…, 3.0, Pickaxe)`; siblings 795/796 | `crates/zc-registry/src/builtin.rs:2699`, const `:585` |
| Props | blast 3.0, map 11, Stone sound, `tool_tier = Iron`, `requires_correct_tool`, `drop = zc:emerald` | `builtin.rs:3462` |
| Harvest gate | pickaxe tag + tier ≥ Iron; stone/gold/hand correctly refused | `can_harvest`, `crates/zc-items/src/lib.rs` |
| Loot | schema drop: exactly 1 emerald when harvestable; no counted arm needed | `resolve_loot` `lib.rs:770` |
| Items | block items for ore/deepslate/block + `zc:emerald` material all exist; `/give` resolves | `lib.rs:594-606` |
| Recipes | 9 emerald → emerald_block (`needs_table: true`, correct 3×3); **reverse missing** | `lib.rs:1387` |
| Texture | Tile 319 (deepslate 320, block 321), Faithful 32x+64x bundled, no tint | `crates/zc-meshing/src/tiles.rs:664`, `resource_pack.rs:404` |
| Generation | **Absent** — ore lattice is coal/iron/gold/diamond in stone; no mountain/windswept biomes exist (`Biome` has 5 variants, `RockyHills` is not a Minecraft mountain biome); world ceiling 191 < distribution peak 232 | `crates/zc-terrain/src/features.rs`, `config.rs:10`, `zc-world column.rs:13` |
| XP | Absent system-wide; no orbs/level/HUD/loot XP channel | `resolve_loot` signature |
| Fortune/Silk | Absent; no enchantment context | shared with all ores |
| Consumers | No trading/beacon/trim; emerald dead-ends at compaction | — |
| Tests | **Zero tests name emerald** — tier refusal, drop, sibling parity unpinned | grep over `crates/` |

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | No natural generation; survival-unobtainable. Blocked on mountain/windswept biomes + tall terrain, not just an ore spec row | **High** | zc-terrain biomes/worldgen |
| 2 | World ceiling 191 vs distribution peak 232: even with biomes, the height curve cannot be expressed until the 191-vs-319 height decision lands | High (shared) | world height decision |
| 3 | XP 3–7 absent (no XP system) | High (shared) | XP core |
| 4 | Fortune (→4) + Silk Touch absent | High (shared) | zc-items loot context |
| 5 | Reverse recipe emerald_block → 9 emeralds missing; storage is one-way | Medium, XS fix | zc-items |
| 6 | Villager trading / beacon base / trim consumers absent; emerald dead-ends | Low (shared) | later systems |
| 7 | No furnace smelt of silk ore → 1 emerald | Low (shared) | furnace wave |
| 8 | Explosion decay unmodelled (no explosion loot) | Low (shared) | zc-behavior TNT |
| 9 | Zero emerald tests | Medium, XS | zc-items tests |
| 10 | Map colour 11 by host convention, not Mojang-verified | Low | verification pass |

## 4. Exact-parity plan (dependency order)

1. **XS, now:** reverse recipe `emerald_block → 9 emerald`
   (inventory-legal, `needs_table: false`, matching lapis/metal
   unpacks) + pin tests: stone/gold/hand loot empty, iron loot
   exactly 1 emerald, deepslate sibling identical loot at hardness
   4.5, break ticks for iron/diamond vs stone-no-drop.
2. **Generation (biome wave, not an ore-lattice row):** do **not**
   add emerald to the current invented ore lattice as a depth band
   — a depth-band emerald in plains stone teaches exactly the
   wrong world (Minecraft emerald = "you are in mountains").
   Correct landing needs: mountain/windswept biome set (§1.3 list),
   100 attempts/chunk, blob 0–3, sky-exposure allowed, triangular
   y −16..320 peak 232, host set with deepslate-host → deepslate
   variant. Exact parameters from Mojang worldgen data.
3. **World-height decision (owner, shared):** 191 vs 319 ceiling.
   Emerald is the sharpest argument in that decision: its peak
   (232) and most mountain terrain live above 191; capping the
   curve at 191 without the decision silently makes emerald
   ~an order of magnitude rarer than Minecraft even in mountains.
4. **XP core (shared):** per-block XP range (emerald uniform 3–7),
   suppressed by Silk, unaffected by Fortune, none on explosion.
   Emerald + diamond are the 3–7 pins.
5. **Enchantment context (shared):** Fortune multiplier on the
   single drop (means 1.33/1.75/2.2), Silk returns block item.
6. **Consumers (shared, later):** villager trading (emerald's
   reason to exist), beacon base set including emerald_block,
   furnace smelt, explosion decay through counted loot channel.

`--` recommendation: not yet. The row is exact, but a biome-gated
ore that cannot occur in survival is not "like Minecraft" at family
criteria. Award `--` when generation (step 2, with the height
decision in step 3) + XP (step 4) land, Fortune/Silk/trading as
recorded shared deferrals — or earlier only under an explicit
owner cube/core criteria decision applied to all ores at once.

## 5. Owner questions

1. Reverse recipe + pin tests now (XS), or batch with next ore
   wave? (Recommend now — one-way storage is a live trap.)
2. Emerald generation waits for real mountain biomes + height
   decision (recommended), or interim `RockyHills`-only placement
   knowing biome identity and height curve are both approximations?
3. Does emerald pull the world-height (191 vs 319) decision
   forward, since its distribution peak is unrepresentable today?
4. `--` scope for ores: hold for generation+XP (recommended), or
   family criteria with those deferred?

## 6. Uncertainty

Flagged inline: map colour provenance, exact tag set, smelt XP,
explosion-decay granularity. Hardness/blast/gate, 1 emerald,
XP 3–7, Fortune means, biome list, 100 attempts/chunk, blob 0–3,
y −16..320 peak 232, and deepslate-sibling rarity are Wiki + dump
verified. Nothing above is invented; Mojang worldgen data is
required for exact placement parameters.
