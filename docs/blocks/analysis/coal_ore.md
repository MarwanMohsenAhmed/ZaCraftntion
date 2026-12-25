# coal_ore — deep analysis and exact-parity plan

Status: studied, not implemented (the block already exists as an early
core row; this analysis audits it). Java Edition is the target unless
stated. Sources: PrismarineJS minecraft-data 26.1 `blocks.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Coal Ore" (accessed
2026-12-25), and the current ZaCraftntion code cited inline. No state,
tile, or item ids are claimed by this document; the parent serialises
allocation.

## 0. Verdict in one paragraph

The static row is already correct — hardness 3, blast 3, any pickaxe
harvests, one coal drops, Faithful tile bundled in both packs, item
form exists, and veins generate underground — so coal_ore is the
closest thing to done in this wave. What is missing is everything the
block *feeds*: there is **no XP system at all** (no experience orbs,
no player level/points, no HUD bar), so the 0–2 XP drop silently does
not exist; **no enchantments**, so Fortune (1–4 coal) and Silk Touch
(ore block itself) cannot occur; the coal item has `fuel_ticks: 0`
instead of 1600, so even when a furnace lands coal would not burn;
and generation is a home-grown lattice walk (y −24..120, peak 44,
veins 6–11, stone-only, strictly subterranean) that inverts
Minecraft's actual distribution (two batches peaking at y=96 and in
mountains above 136, blobs up to 37, replacing six host rocks, often
exposed on cliffs). The block needs no new row; it needs three shared
systems (XP, enchantment context in loot, ore-feature generation)
that every other ore will reuse.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:coal_ore`, block + item, stack 64 | data + Wiki |
| Block states | **1** (no properties; 26.1 state id 133) | data |
| Hardness | 3 | data + Wiki |
| Blast resistance | 3 | data (`resistance`) + Wiki |
| Luminous / opacity | emission 0, `filterLight` 15 (fully opaque) | data |
| Collision / shape | full cube, solid, suffocating | data `boundingBox: block` |
| Waterloggable | no | Wiki (full cube, not listed) |
| Flammable | no; does not catch fire from lava | Wiki infobox |
| Map color | 11 STONE (same grey as host stone) | Wiki |
| Note-block instrument | bass drum (block below note block) | Wiki |
| Sound group | `stone` | Wiki |
| Push reaction | normal (piston pushes/pulls, counts toward 12) | Wiki general |
| Tags | `coal_ores`, `mineable/pickaxe`, `overworld_carver_replaceables` [verify exact tag set in Mojang data] | Wiki data values |
| Renewable | no (finite worldgen; villager trades give coal, not ore) | Wiki |

Sibling: `deepslate_coal_ore` (hardness 4.5, blast 3, same drops/XP)
is a **separate block**, next in BLOCK-LIST; this analysis covers the
stone variant only, but every system below must be shared with it.

### 1.2 Breaking, tools, drops, XP

- **Any pickaxe harvests** — wooden is enough (tool tier: wood).
  Hand or wrong tool: block breaks eventually (15 s) and drops
  **nothing**, no XP.
- Breaking times (JE, seconds): hand 15, wooden pickaxe 2.25, stone
  1.15, copper 0.9, iron 0.75, diamond 0.6, netherite 0.5, golden 0.4.
  (Copper/netherite tiers do not exist in ZaCraftntion yet.)
- Without Silk Touch: drops **1 coal**, modified by Fortune via the
  standard ore-bonus formula `count = 1 + max(0, rand(fortune+2) − 1)`
  where `rand(n)` is uniform on `0..n-1`:

  | Fortune | Range | Distribution | Mean |
  |---|---|---|---|
  | 0 | 1 | always | 1.00 |
  | I | 1–2 | 2/3, 1/3 | 1.33 |
  | II | 1–3 | 1/2, 1/4, 1/4 | 1.75 |
  | III | 1–4 | 2/5, 1/5, 1/5, 1/5 | 2.20 |

- **XP: uniform 0–2 points** (mean 1) dropped as experience orbs when
  mined without Silk Touch. Fortune does **not** affect XP. Silk
  Touch suppresses XP entirely. Explosion destruction drops no XP.
- Silk Touch (any pickaxe): drops the **coal_ore block item** itself,
  no coal, no XP. This is the only way to obtain the block in
  survival (plus creative inventory).
- Explosion: loot table applies `explosion_decay` — each coal drop
  survives with probability `1/power` (TNT power 4 ⇒ 25%); no XP,
  Fortune irrelevant [verify: decay applies per item stack entry].
- The coal item: fuel **1600 ticks** (smelts 8 items), torch recipe
  1 coal + 1 stick → 4, 9 coal → coal_block, smelting coal_ore (or
  deepslate variant) in a furnace → 1 coal + 0.1 XP stored in furnace.

### 1.3 Natural generation (Java, current)

Two placed features per chunk, Overworld, all biomes:

| Batch | Attempts/chunk | Blob size | Height | Shape |
|---|---|---|---|---|
| Upper | 30 | 0–37 | y 136..320 | uniform |
| Lower | 20 | 0–37 | y 0..192 | trapezoid, peak y=96 |

- Lower batch: **50% discard when exposed to air** (`discard_chance_on_air_exposure: 0.5`) — cave-wall coal is halved, buried coal is not.
- Replaceable hosts (`stone_ore_replaceables` / deepslate rule):
  stone, granite, diorite, andesite, tuff → `coal_ore`; deepslate
  (and tuff below y=0 [verify]) → `deepslate_coal_ore`. Because the
  lower batch bottoms at y=0 and deepslate starts ~y=8→0, deepslate
  coal is rare — a handful of blocks near the transition.
- Blob shape is the vanilla ore feature (ellipsoid-ish union along a
  random axis), not a random walk; "size 0–37" is the placed count
  range after host replacement failures, configured size 17
  [verify against Mojang worldgen data before implementing].
- Net effect players feel: coal is a **surface/mountain** resource —
  cliff faces and peaks are full of it; deep mining finds almost none
  below y=0. This is the opposite of the pre-1.18 intuition.

## 2. ZaCraftntion today

### 2.1 Row, props, item, texture — correct

- State 14 (`builtin::COAL_ORE`, `crates/zc-registry/src/builtin.rs:221`),
  `opaque_cube("zc:coal_ore", 3.0, ToolTag::Pickaxe)` (line 718).
- Props arm shared with iron/gold/diamond (line 1251): blast 3.0,
  map_color 11, `requires_correct_tool = true`, coal tier
  `ToolTier::Wood`, drop `"zc:coal"`. All match §1.1/§1.2.
- Item `block_item("zc:coal_ore", …)` and material `"zc:coal"`
  (`crates/zc-items/src/lib.rs:130,155`); torch recipe 1 coal +
  1 stick → 4 exists (line 540).
- Faithful `coal_ore.png` bundled in both 32x and 64x packs, tile
  registered (`zc-meshing/src/tiles.rs:43`, `resource_pack.rs:101`).
- Mining: `can_harvest`/`break_ticks` in zc-items implement the
  tier gate and the 30/100-factor formula, so wooden pickaxe =
  ceil(3·30/2) = 45 ticks = 2.25 s ✓, hand = 300 ticks = 15 s, no
  drop ✓. `resolve_loot` falls through to the schema drop: exactly
  1 coal, deterministic, RNG untouched.

### 2.2 XP — does not exist

A workspace grep for experience/XP finds only light levels and tool
tiers. There is no `ExperienceOrb` entity kind (`EntityKind` is
Pig/Zombie/Villager/ItemDrop/FallingBlock,
`crates/zc-entities/src/types.rs:37`), no player points/level state,
no level curve, no HUD bar, no save field, no `/xp` command, and
`resolve_loot` returns only `Vec<(ItemId, u8)>` — there is no channel
for a loot result to carry XP even if a table wanted to. Mining coal
therefore yields silently less than Minecraft, and the same hole
swallows mob-kill XP, furnace XP, breeding, trading, and enchanting
costs later.

### 2.3 Enchantments — do not exist

`resolve_loot`'s own doc comment says "Fortune/Silk Touch layer on
later via enchantment context" (`zc-items/src/lib.rs:396`). Items
carry no enchantment data (`ItemDef` is key/stack/kind/fuel;
inventory stacks have no per-stack metadata), there is no enchanting
table/anvil/book system, and the viewer break path
(`crates/zc-render/examples/viewer.rs:708`) passes only the held
`ItemDef`. Consequences for coal: Fortune multiplier never applies
(always exactly 1), Silk Touch never applies (ore block unobtainable
in survival despite its item row existing), glass-style silk-only
drops are hardcoded `drop: None` instead of a loot rule.

### 2.4 Coal item fuel — wrong value waiting for a furnace

`material("zc:coal")` sets `fuel_ticks: 0`. Minecraft coal is 1600.
No furnace exists yet so nothing observes this today, but it is a
one-line data bug that will otherwise ship inside the furnace wave
and read as "coal doesn't burn". Charcoal does not exist as an item
either (torch recipe accepts coal only; Minecraft accepts both via
the `coals` tag).

### 2.5 Generation — present but inverted

`crates/zc-terrain/src/features.rs` `ORE_SPECS[0]` (line 266):
y −24..120, peak 44, base_prob 0.36 per 8³ lattice cell, vein walk
length 6–11, 6-way random walk clamped ±3 of origin, replaces only
`builtin::STONE`, and only where `by < surface_y` (strictly
subterranean — never exposed on a cliff or cave wall above the
surface column test). Differences from §1.3:

- Peak 44 vs 96; nothing above 120 (world cap `MAX_Y = 191`,
  `zc-world/src/lib.rs:58`, so the 136..320 batch is mostly
  unrepresentable until/unless height grows — but 136..191 mountains
  could still host it).
- Coal exists at y −24..−1 where Minecraft has essentially none
  (and ours is stone-variant there; no deepslate host exists yet).
- Veins ≤11 walk steps with revisits (effective often 5–8 blocks)
  vs blobs up to 37 — seams feel sparse.
- Host set is stone-only: granite/diorite/andesite pockets (when
  they generate) will be coal-free holes, and no deepslate variant
  swap.
- Exposure rule inverted: Minecraft halves air-exposed lower-batch
  coal but still shows plenty on cliffs; ours forbids exposure
  outright, so the primary early-game coal source (visible cliff
  seams) does not exist — players must dig blind or find caves.
- Abundance is tuned by feel (`ore_abundance_scale`, stats counters,
  ordering test coal > iron > gold > diamond) with no per-chunk
  attempt accounting to compare against 30+20 attempts.

### 2.6 Explosion path

TNT destruction (`zc-behavior/src/tnt.rs`) removes blocks via edits;
the viewer special-cases only leaves-decay loot. Blown-up coal_ore
drops nothing (Minecraft: coal at 25% per TNT) and, consistently, no
XP — half right by accident. This is the general explosion-loot gap,
not coal-specific, but coal is its most common early-game case.

## 3. Gap table

| # | Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|---|
| 1 | Row/props/hardness/blast/map/sound | §1.1 | matches | — |
| 2 | Harvest gate + break times | any pick, 2.25 s wood | matches (45 ticks) | — |
| 3 | Base drop | 1 coal | 1 coal | — |
| 4 | XP drop | uniform 0–2 orbs | **no XP system** | blocker for `--` |
| 5 | Fortune I–III | mean 1.33/1.75/2.20, max 4 | always 1, no enchantments | blocker |
| 6 | Silk Touch | ore block, no XP | unobtainable in survival | blocker |
| 7 | Coal fuel | 1600 ticks | `fuel_ticks: 0` | data bug |
| 8 | Charcoal + `coals` tag in torch recipe | accepted | item absent | minor |
| 9 | Smelt ore → coal + 0.1 XP | furnace | no furnace | shared system |
| 10 | Generation heights/peak | 0..192 peak 96 + 136..320 | −24..120 peak 44 | major feel |
| 11 | Blob size | 0–37 | walk 6–11, revisits | major feel |
| 12 | Host rocks | stone/granite/diorite/andesite/tuff/deepslate→variant | stone only | major |
| 13 | Air exposure | 50% discard (lower batch) | exposure forbidden | major feel |
| 14 | Explosion loot | coal @ 1/power, no XP | nothing | minor |
| 15 | Deepslate variant | separate block 4.5 | absent (next list item) | sibling wave |

## 4. Plan (dependency order, owning crate)

1. **Coal fuel data fix** (`zc-items`): `material` gains a fuel
   variant or coal row becomes `fuel_material("zc:coal", 1600)`.
   One line + assert test. Do immediately; do not wait for furnace.
2. **XP core** (new state in `zc-sim` player + `zc-entities` orb):
   `EntityKind::ExperienceOrb { value }` with vanilla behaviour
   (gravity, merge same-value orbs nearby [verify radius], pickup
   radius ~1.25 with attraction, 5 min despawn, no fall/lava rules
   [verify lava destroys orbs]), player `xp_points/xp_level` with
   the JE level curve (points-to-next `2L+7` / `5L−38` / `9L−158`
   bands), HUD bar in `zc-ui`, persistence in `zc-save`, `/xp`
   command in `zc-commands`. Deterministic: orb spawn positions from
   caller RNG like item drops.
3. **Loot result carries XP** (`zc-items`): `resolve_loot` returns
   `(Vec<(ItemId,u8)>, xp: u8)` or a `LootOutcome` struct; schema
   gains per-block `xp_range: (u8,u8)` in `BlockProps`
   (`zc-registry`) — coal/deepslate coal (0,2), later diamond/
   emerald (3,7), lapis/redstone/quartz/nether gold their own.
   Viewer spawns orbs beside item drops on the mining path only
   (decay/explosion paths pass a flag suppressing XP).
4. **Enchantment context** (`zc-items`): per-stack enchantment
   storage is the big decision (see §5); minimal slice for ores is
   `resolve_loot(def, held, enchants: EnchantContext { fortune: u8,
   silk_touch: bool }, rng)` implementing the §1.2 bonus formula
   and silk override (drop = block's own item, XP 0), generalised
   so glass/leaves silk rules stop being hardcoded. Obtaining
   enchantments (table/anvil/books) is its own wave; the loot
   contract should land before it so ore waves aren't revisited.
5. **Ore-feature generation** (`zc-terrain`): replace lattice-walk
   `ORE_SPECS` coal entry with placed-feature semantics — attempts
   per chunk, trapezoid/uniform height providers, blob placer,
   host-replaceable set incl. igneous pockets and deepslate-variant
   swap, air-exposure discard. Shared with iron/gold/diamond (their
   parameters differ; coal's two batches are the template). Clamp
   upper batch to world height 191 and record the deviation, or
   raise `MAX_Y` — owner decision (§6). Keep stats counters and add
   a per-chunk histogram test (mean coal/chunk by y band) so tuning
   is measured, not vibes; check cost on the owner's Vega (attempts
   50/chunk × blob ≤37 host tests is trivial vs meshing).
6. **Explosion loot** (`zc-behavior` + viewer): explosion edits
   carry loot outcome with `1/power` decay roll, no XP; viewer
   spawns surviving drops. Generalises to all blocks.
7. **Furnace wave** (separate): smelt coal_ore/deepslate → coal,
   stored 0.1 XP released on output take (needs step 2), charcoal
   item + `coals` tag group in torch recipe (needs tag groups in
   recipes — `any_of` already exists).

Allocation: **0 new states, 0 new tiles, 0 new items** for coal_ore
itself. XP orb is an entity kind, not a block. Deepslate variant
claims its own row in its analysis.

## 5. Architecture blockers / decisions

- **Per-stack item metadata**: Fortune/Silk live on the tool stack,
  but `ItemStack` is (id, count) and inventory merge assumes
  identical stacks merge. Enchantments (and later damage-as-metadata,
  names, potion contents) need a metadata sidecar or a wider stack
  type; merge rule becomes "merge only if metadata equal". This is
  the same decision durability already dodged (tools are stack-1).
  Decide once, for all items — do not bolt a `fortune: u8` field
  onto tools only.
- **Loot signature churn**: `resolve_loot` has exactly two call
  sites (viewer mining, viewer leaves-decay); changing its return
  type now is cheap, after more loot tables land it is not.
- **World height vs generation**: `MAX_Y = 191` truncates the upper
  coal batch and all mountain content above it. Raising height is a
  world/save/terrain decision with perf cost on weak hardware;
  clamping is a recorded parity deviation. Either is defensible;
  silently keeping peak-44 generation is not.
- **XP orb entity budget**: orb-per-block mining plus mob XP can
  flood the 1024 entity cap; vanilla merges orbs — implement merge
  on spawn or cap-and-combine, and render as a simple glowing quad/
  box consistent with item-drop placeholder policy.
- No blocker in the block row itself: schema already expresses
  everything static. `xp_range` is the only props addition.

## 6. Owner questions

1. XP system scope now (orbs + levels + HUD + save) or XP-points-only
   counter first, orbs later? Enchanting costs are meaningless
   without levels, so half-measures strand Fortune.
2. Enchantments: full obtainment path (table + lapis + bookshelves)
   in the ore arc, or loot-contract first with creative-given
   enchanted tools to verify, table later?
3. Generation: clamp upper batch at y=191 (recorded deviation) or
   raise world height toward 320 (perf/save implications on Vega)?
4. Does `--` for coal_ore require the deepslate sibling + furnace
   smelting, or is mined-drop + XP + Fortune/Silk + generation
   enough, with smelting counted under the furnace's own mark?
5. Blob placer: exact vanilla ore-feature shape (needs Mojang
   worldgen data pull) or statistically matched ellipsoid blobs
   (attempts/heights/hosts/exposure exact, shape approximate)?

## 7. Uncertainty flags

- Exact tag membership (`coal_ores`, carver replaceables) and
  configured blob size 17 vs placed 0–37: verify from Mojang data
  generator output, not Wiki prose, before step 5.
- Tuff→deepslate-variant boundary (y<0 rule) and orb merge/lava
  rules marked [verify] above.
- Fortune distribution derived from the standard ore-bonus formula;
  confirm against loot-table JSON (`apply_bonus: ore_drops`) in the
  data pull.
- Generation parameters are current-JE Wiki values; if the target
  version pins to 26.1 dump, re-check attempts/heights there —
  blocks.json does not carry worldgen, so this needs the worldgen
  data files specifically.
