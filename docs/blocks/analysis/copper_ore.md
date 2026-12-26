# copper_ore — deep analysis and exact-parity plan

Status: studied. The block landed concurrently with this analysis
(state 803, with `deepslate_copper_ore` 804 and `raw_copper_block`
805, currently uncommitted parent work) as a static row plus a
counted loot arm. Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Copper Ore" (accessed 2026-12-26), and the current ZaCraftntion
code cited inline. No ids are claimed by this document beyond the
landed row.

## 0. Verdict in one paragraph

The row and the loot are exact — single state, hardness/blast
3/3, opaque full cube, stone-tier pickaxe gate, map colour 11,
stone sound, Faithful tile 329 in both packs, stack-64 block
item, and the signature **2–5 raw copper** drop (uniform, mean
3.5) via a counted loot arm shared with the deepslate sibling
(4.5/3, map 59, deepslate sound). What is missing is everything
around it: **copper ore does not generate anywhere** (the terrain
ore lattice knows only coal/iron/gold/diamond, replaces stone
only, and has no dripstone-cave biome for the second, much larger
generation batch), **raw copper is a dead end** (no copper ingot
item, no furnace to smelt into one, and not even the 9⇄1
raw-copper-block compaction recipe despite the block existing),
and the shared ore systems are absent — **Fortune** (mean 7.7,
max 20 at Fortune III — the largest Fortune swing of any common
ore), **Silk Touch**, and explosion decay. Copper is also the
ore whose tool tier changed under it: since the Copper Age
(1.21.9) a copper pickaxe harvests it, but no copper tools exist
here yet, so the gate is correct only for the tiers that exist.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:copper_ore`, block + item, stack 64 | data (26.1 block 1011) |
| Block states | **1** (no properties; 26.1 state 25313, 1.21.11 state 25111) | data, both versions |
| Hardness / blast | 3 / 3 (deepslate sibling 4.5 / 3) | data + Wiki |
| Luminous / opacity | emission 0, `filterLight` 15 (fully opaque) | data |
| Collision / shape | full cube, solid, suffocating | data `boundingBox: block` |
| Waterloggable / flammable | no / no, does not catch fire from lava | Wiki infobox |
| Map colour | 11 STONE (deepslate sibling 59 DEEPSLATE) | Wiki infobox |
| Note-block instrument | bass drum | Wiki |
| Sound group | `stone` (deepslate sibling: `deepslate`) | Wiki |
| Push reaction | normal | Wiki general |
| Tags | `copper_ores`, `mineable/pickaxe`, `needs_stone_tool`, `snaps_goat_horn` (plain only; deepslate lacks the last) | Wiki data values |
| Renewable | no (finite worldgen) | Wiki |
| Oxidation | **does not oxidize**, despite the green flecks in its texture — pinned negative, unlike every placed copper block | Wiki |

### 1.2 Breaking, tools, drops, XP

- **Stone pickaxe or better harvests.** Dump `harvestTools`
  lists five pickaxes in both versions: stone, **copper**
  (Copper Age tier, speed 5, between stone and iron), iron,
  diamond, netherite. Wooden, golden (wood harvest tier), hand,
  or wrong tool: breaks eventually, drops **nothing**. Breaking
  times (JE): hand 15 s, wood 7.5, stone 1.15, copper 0.9, iron
  0.75, diamond 0.6, netherite 0.5, gold 1.3 (no drop);
  deepslate sibling is exactly 1.5× each.
- Without Silk Touch: drops **2–5 raw copper, uniform** (mean
  3.5) — the most generous common-ore base drop, and the reason
  copper is abundant despite modest vein counts.
- **Fortune** applies the ore-bonus multiplier
  `max(0, rand(fortune+2) − 1) + 1` to the rolled 2–5 count:
  Fortune III mean **7.7**, maximum **20** (5 × 4). No other
  common ore swings this far, so Fortune absence is felt here
  first.
- Silk Touch (stone+ pickaxe): drops the **copper_ore block
  item** itself, no raw copper. Only survival route to the
  block.
- **No mining XP.** Like iron/gold (the other raw-drop ores),
  copper gives no experience when mined; XP comes only from
  smelting (0.7 per ingot). Do not copy coal/lapis/diamond XP
  onto it.
- Smelting the silk-touched ore (or deepslate variant) yields
  **1 copper ingot + 0.7 XP** — strictly worse than mining it
  for 2–5 raw copper, completeness only. Raw copper smelts to
  1 ingot + 0.7 XP each.
- Explosion: loot applies `explosion_decay`, survival
  probability `1/power` `[verify granularity in Mojang loot
  data]`.

### 1.3 Natural generation — two batches plus veins

Copper is a **common, shallow** ore, and its generation has a
biome twist emerald-style but inverted (bonus biome, not gate):

- **Batch 1 (everywhere):** 16 attempts per chunk in all
  Overworld biomes **except dripstone caves**, blobs of 0–16
  ores, **y −16..112, triangular, peak at y=48**.
- **Batch 2 (dripstone caves only):** another 16 attempts per
  chunk, blobs of **0–52** ores, same y range and peak. In
  dripstone caves copper is roughly three times as dense —
  the defining reason to mine there.
- Host rocks: stone, andesite, diorite, granite, tuff (JE),
  deepslate. Replacing deepslate, or tuff below y=0, yields
  `deepslate_copper_ore`; every other host yields plain
  `copper_ore`. Because the peak (48) sits well above the
  deepslate transition, the deepslate sibling is the minority
  variant — but far from rare, since the triangle's lower tail
  reaches −16.
- **Large ore veins:** above y=0, copper also generates in the
  large-vein system mixed with **granite** filler and the
  occasional **raw copper block** embedded in the vein — the
  only natural source of raw copper blocks, and a shared system
  with iron veins (tuff filler, raw iron blocks, below y=0).
  Exact vein parameters `[verify against Mojang worldgen data]`.

### 1.4 What the drop feeds

Raw copper compacts 9⇄1 with `raw_copper_block` (storage), and
smelts to **copper ingots**, which feed the whole copper family:
copper block and its cut/grate/bulb/door/trapdoor variants (all
oxidizing, waxable), lightning rod, spyglass, brush, and since
the Copper Age the copper tool/armour tier and copper golem.
Here: raw copper exists as a material, `raw_copper_block` exists
as a block, but **neither compaction direction is craftable, no
copper ingot item exists, and there is no furnace** — mined raw
copper currently does nothing at all.

## 2. Current ZaCraftntion behaviour

| Aspect | State | Evidence |
|---|---|---|
| Registry row | State 803 `zc:copper_ore`, `opaque_cube(…, 3.0, Pickaxe)`; siblings 804/805 | `crates/zc-registry/src/builtin.rs:2737`, const `:604` |
| Props | blast 3.0, map 11, Stone sound, `tool_tier = Stone`, `requires_correct_tool`, `drop = zc:raw_copper`; deepslate arm map 59 / Deepslate sound | `builtin.rs:3539` |
| Harvest gate | pickaxe tag + tier ≥ Stone; wood/gold/hand correctly refused; copper/netherite tiers have no items, so untestable | `can_harvest`, `crates/zc-items/src/lib.rs` |
| Loot | counted arm: uniform 2–5 raw copper, shared plain/deepslate | `lib.rs:846` |
| Items | block items for ore/deepslate/raw block + `zc:raw_copper` material; **no `zc:copper_ingot`**; `/give` resolves the rest | `lib.rs:607-621` |
| Recipes | **none** — 9 raw copper ⇄ raw copper block missing in both directions despite both ends existing | grep `raw_copper` in `lib.rs` |
| Texture | Tile 329 (deepslate 330, raw block 331), Faithful 32x+64x bundled, no tint | `crates/zc-meshing/src/tiles.rs:686`, `resource_pack.rs:414` |
| Generation | **Absent** — `ORE_SPECS` has 4 rows (coal/iron/gold/diamond), invented lattice probabilities, replaces subterranean `STONE` only, no dripstone-cave biome, no granite/tuff/deepslate host rule, no large veins | `crates/zc-terrain/src/features.rs:254-309,341` |
| Smelting | Absent system-wide; no furnace, raw copper and silk ore have no ingot route | shared furnace wave |
| Fortune/Silk | Absent; no enchantment context in loot | shared with all ores |
| XP | Correctly none on mining (by absence of the whole XP system, not by a pinned zero); smelt XP waits on furnace + XP core | — |
| Consumers | No copper ingot, tools, blocks, rod, spyglass, brush, golem; raw copper dead-ends | — |
| Tests | **Zero tests name copper** — gate refusal, 2–5 bounds, sibling parity unpinned | grep over `crates/` |

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | No natural generation; survival-unobtainable. Needs both batches (16/chunk, 0–16 everywhere + 0–52 dripstone-only, y −16..112 peak 48) and the host-rock rule, not just a lattice row | **High** | zc-terrain worldgen |
| 2 | Raw copper dead-ends: no copper ingot item, no furnace smelting (raw/ore → ingot + 0.7 XP) | **High** (shared) | furnace wave + zc-items |
| 3 | Compaction recipes missing both ways (9 raw ⇄ raw block) although both ends exist — XS, landable today | Medium, XS fix | zc-items |
| 4 | Fortune absent (mean 3.5 → 7.7, max 20 at III — largest common-ore swing) | High (shared) | zc-items loot context |
| 5 | Silk Touch absent (only route to the block item in survival) | High (shared) | zc-items loot context |
| 6 | Large ore veins absent (granite filler + embedded raw copper blocks above y=0; shared with iron veins) | Medium (shared) | zc-terrain veins |
| 7 | Dripstone-cave biome absent, so batch 2 has nowhere to land; a uniform-density interim teaches the wrong cave economy | Medium (shared) | zc-terrain biomes |
| 8 | Copper tool tier absent (speed 5, harvests copper ore; documented in `zc-items` header but no items) | Medium (shared) | zc-items tools |
| 9 | Explosion decay unmodelled (no explosion loot) | Low (shared) | zc-behavior TNT |
| 10 | Zero copper tests | Medium, XS | zc-items tests |
| 11 | No `instrument` field (bass drum); `snaps_goat_horn` tag unrecorded | Low (shared) | schema |

## 4. Exact-parity plan (dependency order)

1. **XS, now:** compaction recipes `9 raw_copper →
   raw_copper_block` (`needs_table: true`, 3×3) and
   `raw_copper_block → 9 raw_copper` (`needs_table: false`),
   matching the lapis/metal storage pattern; pin tests: wood/
   gold/hand loot empty, stone loot within 2–5 for both
   variants, deepslate hardness 4.5 break ticks, mean-count
   sanity over seeded rolls.
2. **Generation (worldgen wave):** do **not** add copper to the
   invented lattice as a fifth probability row with stone-only
   replacement — that gets density, hosts, and the dripstone
   bonus all wrong at once. Correct landing needs Mojang
   parameters: 16 attempts/chunk, blob 0–16, triangular
   y −16..112 peak 48, host set {stone, andesite, diorite,
   granite, tuff, deepslate} with deepslate/tuff-below-0 →
   deepslate variant. This is the same placed-feature machinery
   lapis/emerald generation waits on; copper is its cheapest
   proving case because the peak sits in ordinary stone.
3. **Dripstone caves (biome wave):** batch 2 (16/chunk, blob
   0–52) lands with the biome; until then record copper density
   in dripstone terrain as a known deviation rather than
   raising batch 1 globally to compensate.
4. **Furnace wave (shared):** `zc:copper_ingot` item; smelting
   rows raw copper → ingot and ore/deepslate ore → ingot, each
   0.7 XP; blast-furnace eligibility with the other ores.
5. **Enchantment context (shared):** Fortune multiplier on the
   rolled 2–5 (means ≈4.67/6.13/7.7 for I/II/III, max 20),
   Silk returns the block item; mining XP stays **zero** —
   pin that negative when the XP core lands so copper is not
   swept into the coal/lapis table.
6. **Large veins + copper tier (shared, later):** granite-filler
   veins with embedded raw blocks above y=0 (jointly with iron
   veins); copper tools/armour with speed 5 and stone-plus
   harvest tier, which also makes the dump's five-pickaxe gate
   fully testable.

`--` recommendation: not yet. The row and loot are exact, but an
ore that never generates and whose drop feeds nothing is not
"like Minecraft" at family criteria. Award `--` when generation
(step 2, batch 1 at minimum) + compaction + smelting route
(steps 1, 4) land, with Fortune/Silk/dripstone/veins as recorded
shared deferrals — or earlier only under an explicit owner
cube/core criteria decision applied to all ores at once.

## 5. Owner questions

1. Compaction recipes + pin tests now (XS), or batch with the
   furnace wave? (Recommend now — both ends already exist.)
2. Copper generation as the proving case for real placed-feature
   ore generation (recommended), or interim lattice row knowing
   hosts/density/dripstone bonus are all approximations?
3. Does the copper tool tier (speed 5) land with the copper
   family wave, or earlier as a pure `zc-items` addition?
4. `--` scope for ores: hold for generation + drop consumer
   (recommended), or family criteria with those deferred?

## 6. Uncertainty

Flagged inline: explosion-decay granularity, large-vein exact
parameters. Hardness/blast/gate, 2–5 uniform drop, Fortune III
mean 7.7 / max 20, both generation batches with y −16..112 peak
48, host set and deepslate-variant rule, map colours 11/59,
bass-drum instrument, tag set, no-oxidation and no-mining-XP
negatives, and smelt 0.7 XP are Wiki + dump verified. Nothing
above is invented; Mojang worldgen data is required for exact
placement parameters.
