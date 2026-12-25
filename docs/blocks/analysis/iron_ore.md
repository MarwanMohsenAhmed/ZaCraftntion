# iron_ore — deep analysis and exact-parity plan

Status: studied, not implemented (the row already exists; this analysis
audits it). Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 `blocks.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Iron Ore" generation
and drops semantics (from knowledge, flagged `[verify]` where the exact
placed-feature numbers need a Mojang worldgen data pull), and the
current ZaCraftntion code cited inline.

## 0. Verdict in one paragraph

The static row is already correct — hardness 3, blast 3, stone-tier
pickaxe required, drops 1 raw iron, Faithful tile bundled, item form
present — so iron_ore needs **zero new states, tiles, or items**. Every
gap is in the systems around it: (1) generation is one invented
triangle (y −56..64, peak 12, random-walk veins of 4–7) instead of
Minecraft's three placed features (small uniform veins, a middle
triangle peaking near y 16, and a high mountain triangle peaking at
y 256 that we cannot produce at all above y 64); (2) veins replace
only `stone`, never granite/diorite/andesite/tuff, and there is no
deepslate variant or deepslate transition, so deep iron renders as
stone-hosted ore forever; (3) Fortune and Silk Touch do not exist, so
raw-iron yield is fixed at 1 and the ore block itself is unobtainable
in survival; (4) raw iron is a dead end — no furnace, no iron ingot
item — so the entire point of mining it (the stone→iron progression
gate) leads nowhere. Fix order: enchantment context in loot, furnace
+ ingot, then a placed-feature generation rework measured against a
per-chunk y-histogram, with deepslate as its own block wave.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:iron_ore`, block + item, stack 64 | data |
| States | 1 (no properties; state id 131 in 26.1) | data |
| Hardness | 3.0 | data + Wiki |
| Blast resistance | 3.0 | data (`resistance`) |
| Luminous / light filtering | emission 0, `filterLight` 15 (fully opaque) | data |
| Collision / shape | full cube | data `boundingBox: block` |
| Waterloggable | no | Wiki |
| Flammable | no (ignite/burn odds 0) | Wiki |
| Map color | 11 STONE (same as host rock) `[verify]` | Wiki |
| Sound group | stone | Wiki |
| Note-block instrument | basedrum (stone family) | Wiki |
| Push reaction | NORMAL (piston-pushable, sticks) | Wiki |
| Tool | pickaxe, **stone tier or better** required for drops (`needs_stone_tool` tag; material `incorrect_for_wooden_tool`) | data + Wiki |
| Tags | `mineable/pickaxe`, `needs_stone_tool`, `iron_ores`, `overworld_carver_replaceables`-class replaceable-by-ore host rules (see 1.4) | Wiki data values |
| Renewable | no (finite worldgen; villager/iron-golem routes yield ingots, not ore) | Wiki |

The deepslate twin `minecraft:deepslate_iron_ore` is a **separate
block** (hardness 4.5, blast 3, same drops/tool), generated when an
iron vein cell lands in deepslate (y ≤ 0 with a gradient transition
roughly y 0..−8). It is not a state of iron_ore and must not be
modelled as one; it gets its own row when deepslate lands.

### 1.2 Breaking and drops

Mining times (hardness 3, JE formula `ceil(hardness·30/speed)` ticks
when harvestable, `ceil(hardness·100/speed)` when not):

| Tool | Speed | Ticks | Seconds | Drop |
|---|---|---|---|---|
| Hand | 1 | 300 | 15.0 | none |
| Wooden pickaxe | 2 | 150 | 7.5 | none (below tier) |
| Golden pickaxe | 12 | 25 | 1.25 | none (gold harvests at wood tier) |
| Stone pickaxe | 4 | 23 | 1.15 | 1 raw iron |
| Iron pickaxe | 6 | 15 | 0.75 | 1 raw iron |
| Diamond pickaxe | 8 | 12 | 0.60 | 1 raw iron |
| Netherite pickaxe | 9 | 10 | 0.50 | 1 raw iron |

Drops without enchantments: exactly **1 `raw_iron`**, and **0 XP**
(unlike coal/diamond/lapis — raw-metal ores pay XP at smelting time,
0.7 XP per ingot, not at mining). Explosion destruction drops with
the usual `1/power` decay; no other loot entries.

**Fortune** (ore-drops formula, applies to raw iron): count =
`1 + max(0, rand(0..=level+1) − 1)` where the roll is uniform over
`level+2` outcomes. Means: Fortune I ≈ 1.33, II ≈ 1.75, III ≈ 2.20
raw iron per ore; max counts 2/3/4. **Silk Touch** drops the
`iron_ore` block item itself instead (then smeltable directly, or
placed as decoration / fortune-mined later). Fortune and Silk Touch
are mutually exclusive; neither affects XP (still 0).

### 1.3 Smelting and downstream

- `raw_iron` → `iron_ingot`: furnace 200 ticks, blast furnace 100
  ticks, 0.7 XP. `iron_ore` and `deepslate_iron_ore` blocks smelt to
  the same ingot at the same rate (the silk-touch path).
- 9 raw iron ⇄ 1 `block_of_raw_iron` (hardness 5, blast 6, stone
  pick) — storage compaction, its own block row later.
- Iron ingot is the progression gate: iron tools/armour, bucket,
  shears, rails, hopper, anvil, etc. None of that chain exists yet
  (see §2), which is why this block's parity is mostly downstream.

### 1.4 Generation (Java, 1.18+ distribution)

Three placed features, all vein ("blob") features that replace the
ore-host set — stone, granite, diorite, andesite, tuff (→ `iron_ore`)
and deepslate (→ `deepslate_iron_ore`) — and respect
`discard_on_air_exposure` (a vein cell exposed to air may be skipped,
which is why cave walls are not paved with ore):

| Feature | Vein size | Attempts/chunk | Height distribution | Air-exposure discard |
|---|---|---|---|---|
| `ore_iron_small` | 4 | 10 | uniform y −64..72 | 0 `[verify]` |
| `ore_iron_middle` | 9 | 10 | triangle y −24..56, peak ≈ 16 | 0 `[verify]` |
| `ore_iron_upper` | 9 | 90 | triangle y 80..384, peak 256 | 0.5 `[verify]` |

Exact counts/discard chances are `[verify]` against Mojang
configured/placed-feature data (not in the minecraft-data dump);
the shape of the distribution is not in doubt: a modest deep
component, a mid-depth peak around y 16 (the classic "mine at y 16"
iron band, now secondary), and a huge high-altitude component that
only materialises inside tall mountains (most attempts land in air
above terrain and place nothing — exposed mountain iron is the
intended early-game source). Vein shape is Minecraft's two-sphere
ellipsoid blob, not a random walk; cells outside the host set
(caves, water, dirt, existing ore) are simply not replaced.

Additionally, rare **large iron veins** (the `ore_vein` feature,
y roughly −60..−8 `[verify]`): long diagonal bodies of tuff with
iron ore and occasional raw-iron blocks embedded. This is a separate
worldgen system (shared with copper veins in granite) and is
explicitly out of scope for this block's row; recorded here so its
absence is a decision, not an oversight.

Iron ore also appears as structure loot only as ingots/raw iron,
never as the block; no biome modifies the three features above
(badlands extra gold has no iron analogue).

## 2. ZaCraftntion today

- **Registry row exists and is right**: state 15,
  `opaque_cube("zc:iron_ore", 3.0, ToolTag::Pickaxe)`
  (`crates/zc-registry/src/builtin.rs:719`), props arm shared with
  coal/gold/diamond (`builtin.rs:1251`): blast 3.0, map colour 11,
  `requires_correct_tool`, `tool_tier = Stone`, `drop = "zc:raw_iron"`.
  Sound defaults to Stone; spawn-surface/sight-opaque derive from the
  full-cube shape. No state/tile/item allocation needed.
- **Tile**: meshing tile 17, Faithful 32x/64x `iron_ore.png` bundled
  and mapped in both `pack.toml`s; procedural fallback exists in
  `zc-render/src/atlas.rs`. Deepslate tile exists upstream
  (`deepslate_iron_ore.png` in faithful-ref) but is unbundled — no
  deepslate block exists anywhere in the codebase.
- **Items**: `zc:iron_ore` block item and `zc:raw_iron` material both
  registered (`crates/zc-items/src/lib.rs:131,156`). Raw iron has
  **no consumer**: no furnace/smelting, no `iron_ingot` item at all,
  no raw-iron block, no recipe uses it. Iron tools exist as items
  but are uncraftable (no ingot ingredient exists).
- **Mining/loot**: `can_harvest` + `break_ticks`
  (`zc-items/src/lib.rs:361ff`) already produce the exact §1.2 table,
  including golden pickaxe at wood tier (speed 12, no drop).
  `resolve_loot` falls through to the schema drop: exactly 1 raw
  iron, no XP (correct — MC pays 0), but also no Fortune multiplier
  and no Silk Touch branch; the function takes no enchantment
  context (its own comment defers this).
- **Generation**: one `OreSpec` (`crates/zc-terrain/src/features.rs:277`):
  y −56..64, single triangle peak y 12, `base_prob 0.25` per 8³ cell,
  vein length 4–7 as a clamped 6-way random walk, replaces **only**
  `builtin::STONE` strictly below the surface height. Consequences
  vs §1.4: nothing above y 64 (no mountain iron — and our terrain
  rarely exceeds that anyway), no small-vein uniform component, vein
  sizes/shapes wrong (walk revisits cells, so placed count < length),
  no granite/diorite/andesite/tuff hosts (those blocks now exist but
  veins cannot cut through them), no air-exposure discard (cave-wall
  iron is over-represented), no deepslate conversion at depth, and
  abundance is an uncalibrated probability rather than
  attempts-per-chunk — the only test asserts coal > iron > gold
  ordering (`terrain_tests.rs:355`), not counts or a y-histogram.
- **Explosion/piston**: generic systems apply (blast 3 destructible,
  push NORMAL); explosion drop-decay `1/power` is the known global
  gap, not iron-specific.

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | Raw iron dead-ends: no furnace, no iron ingot, iron tools uncraftable | blocks progression purpose | furnace/smelting system (shared) |
| 2 | No Fortune multiplier (yield fixed 1 vs 1.33/1.75/2.20 means) | parity | enchantment context in `resolve_loot` |
| 3 | No Silk Touch (ore block unobtainable in survival) | parity | same enchantment context |
| 4 | Generation: single invented triangle vs 3 placed features; no y>64 mountain band, no uniform small veins | parity + game feel | `zc-terrain` placed-feature rework |
| 5 | Vein shape random walk 4–7 vs ellipsoid blob size 9/4 | parity (counts) | `zc-terrain` |
| 6 | Host set stone-only; granite/diorite/andesite/tuff immune to veins | parity | `zc-terrain` replace-set |
| 7 | No deepslate/deepslate_iron_ore; deep iron in stone host | parity, own block wave | registry + terrain transition |
| 8 | No air-exposure discard; cave walls over-ored | feel | `zc-terrain` |
| 9 | Abundance uncalibrated; no per-chunk count / y-histogram test | verification | terrain probe + test |
| 10 | Large iron veins (tuff bodies) absent | deferred system | ore-vein feature (with copper) |
| 11 | Explosion drop decay | global, not iron-specific | `zc-behavior` TNT |

Nothing in the row itself (hardness/blast/tier/drop/tile/item/map
colour/sound) needs changing. `--` is not earnable until at least
gaps 1–4 and 6 close; gap 7 is arguably a different block's wave but
iron below y 0 cannot look right without it.

## 4. Plan (dependency order)

1. **Enchantment context in loot** (`zc-items`): extend
   `resolve_loot` with an enchantment parameter (fortune level,
   silk flag — even if no enchanted item can be obtained yet, the
   loot math lands testable). Iron arm: silk → `zc:iron_ore` ×1;
   else raw iron × `1 + max(0, next_bounded(level+2) − 1)`. Exact
   distribution tests with a scripted RNG for levels 0–3. This is
   the same context coal/diamond/lapis/redstone analyses will need;
   design it once, ore-generic (a `fortune_ore` drop kind in props
   rather than per-key match arms, if the schema allows).
2. **Furnace + iron ingot** (shared smelting wave, not iron-only):
   `iron_ingot` item, smelt recipes raw_iron/iron_ore/
   deepslate_iron_ore → ingot (200 ticks, 0.7 XP when XP exists),
   then iron tool recipes. Until this lands, iron_ore parity is
   cosmetic.
3. **Placed-feature generation rework** (`zc-terrain`): replace the
   single `OreSpec` triangle with a data table of placed features
   (size, attempts/chunk, height distribution uniform/triangle,
   discard chance) seeded per chunk; ellipsoid blob placer shared
   by all ores; host replace-set = stone/granite/diorite/andesite/
   tuff (+deepslate → deepslate variant once it exists); air-exposure
   discard check per cell. Iron rows per §1.4, numbers confirmed by
   the data pull in step 5 or explicitly shipped as Wiki-approximate.
   Determinism: pure function of seed + chunk coords, as today;
   veins crossing chunk borders need the existing ±3 neighbourhood
   discipline generalised to blob radius.
4. **Calibration test**: terrain probe histogram — iron blocks per
   chunk by y band over ≥256 chunks, asserted within a stated
   tolerance of the target distribution (middle peak near 16, small
   uniform floor, upper band zero in low terrain / present in
   mountains). Replaces the current ordering-only assertion for iron.
5. **Mojang worldgen data pull** (owner decision, granite-pocket
   precedent): exact placed-feature JSON for the three iron features
   (+ coal/gold/diamond while there) vs shipping Wiki numbers
   flagged approximate. The `[verify]` items in §1.4 close here.
6. **Deepslate wave** (separate blocks): deepslate + deepslate_iron_ore
   rows (1 state, 1 tile, 1 item each; Faithful tiles already
   upstream), terrain stone→deepslate transition gradient y 0..−8,
   ore host mapping to deepslate variants. Iron's deep component
   only becomes visually correct after this.
7. **Deferred, recorded**: large iron veins (with copper vein
   system), raw-iron block compaction (own row), blast furnace
   (furnace family), XP orbs for smelting payout.

Allocation for iron_ore itself: **0 states, 0 tiles, 0 items** —
all work is systems and generation. No architecture blocker: loot
context is an additive parameter, generation is contained in
`zc-terrain` (registry+world deps only), and the row already carries
every prop the engines consume.

## 5. Owner questions

1. Mojang worldgen data pull for exact ore placed-features now, or
   ship Wiki-approximate numbers (flagged) and calibrate by
   histogram? (Same decision as granite pockets — one pull could
   close both.)
2. Sequencing: furnace/ingot before generation rework (progression
   first), or generation first (mountain iron as the early source
   only matters once smelting exists)?
3. Deepslate wave before or after the ore generation rework? Doing
   generation first means touching the host-set code twice; doing
   deepslate first delays calibrated iron.
4. Fortune/Silk loot math now (testable, unobtainable) or wait for
   the enchanting system so it lands with a consumer?
5. Large iron/copper veins: in scope for the ore programme or
   parked until structures/caves mature?
6. Does `--` for iron_ore require the deepslate twin and large
   veins, or is row + loot + smelting + 3-feature generation enough?
