# gold_ore — deep analysis and exact-parity plan

Status: studied, not implemented (no code changed by this report).
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 `blocks.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Gold Ore" (accessed
2026-12-25), and the current ZaCraftntion code cited inline. Values not
pinned by those sources are flagged `[verify]` rather than invented.

## 0. Verdict in one paragraph

The block row itself is already exact — hardness 3, blast 3, pickaxe,
iron-tier harvest gate, map colour 11, Faithful tile, block item, and a
real `zc:raw_gold` material item that drops 1-per-ore — and mining times
reproduce the Wiki table to the tick, including the golden-pickaxe trap
(fast, 1.25 s, but harvests nothing). Everything wrong with gold_ore is
around the row, not in it: **generation is a different distribution**
(one invented band, y −58..20 peaking −28, 3–5-block random walks,
stone-only replacement, no air-exposure discard, no badlands batch, no
deepslate variant below y≈0, roughly a quarter of Minecraft's per-chunk
yield), and **the gold economy dead-ends at raw gold** (no furnace, no
gold ingot item, no Fortune/Silk Touch, no XP system — mining XP is
correctly 0 but smelting's 1.0 XP has nowhere to go). No new state, tile,
or item ids are needed for this block; the work is one terrain
re-parameterisation plus three shared systems (enchantments, furnace,
XP) that every ore shares.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:gold_ore`, block + item, stack 64 | data + Wiki |
| Block states | **1** (26.1 state id 129, no properties) | data |
| Hardness | 3 | data + Wiki |
| Blast resistance | 3 | data (`resistance`) |
| Luminous / light filtering | emission 0, `filterLight` 15 (fully opaque) | data |
| Collision / shape | full cube, solid | data `boundingBox: block` |
| Waterloggable | no | Wiki (not listed) |
| Flammable | no (ignite/burn odds 0) | Wiki (not flammable) |
| Map colour | 11 STONE (stone-host ores take the host colour; deepslate variant takes deepslate's) `[verify]` | convention; our row already 11 |
| Sound group | stone (`block.stone.*`, pitch 0.8) | Wiki sounds table |
| Note-block instrument | bass drum (block under note block) | Wiki |
| Push reaction | Normal (pushed/pulled, counts toward 12) | default |
| Friction | default 0.6 | default |
| Random tick | no | — |
| Tags | `gold_ores`, `guarded_by_piglins`, `mineable/pickaxe`, `needs_iron_tool`; item also `piglin_loved` | Wiki data values |
| Renewable | no (finite veins; piglin bartering gives ingots/nuggets, not ore) | Wiki |

### 1.2 Breaking, tool tier, drops

`needs_iron_tool`: an **iron pickaxe or better** (iron, diamond,
netherite; copper is stone-tier and does **not** qualify `[verify]`
against the 26.1 harvest-tool ids 934/939/944 in the dump) is required
for any drop. Below that tier the block still breaks, slowly, and drops
nothing. The golden pickaxe is the classic trap: speed 12 but wood
harvest tier, so it breaks gold ore in 1.25 s and yields nothing.

| Tool | Break time | Drop |
|---|---|---|
| Hand / wrong tool | 15 s | nothing |
| Wooden pickaxe | 7.5 s | nothing |
| Stone (copper) pickaxe | 3.75 s (3 s) | nothing |
| Golden pickaxe | 1.25 s | nothing (wood tier) |
| Iron pickaxe | 0.75 s | 1 raw gold |
| Diamond pickaxe | 0.6 s | 1 raw gold |
| Netherite pickaxe | 0.5 s | 1 raw gold |

Drops (loot table, mined with a qualifying pickaxe):

- **1 raw gold** base. Raw gold is a plain material item (stack 64);
  9 craft into a block of raw gold and back.
- **Fortune** multiplies the count with the standard ore distribution
  (not uniform): Fortune I → 1 (2/3) or 2 (1/3), avg ≈1.33;
  II → 1 (1/2), 2 (1/4), 3 (1/4), avg 1.75;
  III → 1 (40%), 2/3/4 (20% each), avg 2.2. Wiki states the ranges
  1–2 / 1–3 / 1–4; the weights are the shared `ore_drops` Fortune
  formula `[verify weights against loot data before implementing]`.
- **Silk Touch** → the gold_ore block item itself (then smeltable,
  §1.3). Fortune and Silk Touch are mutually exclusive.
- **Mining XP: 0.** Unlike coal/diamond/redstone/lapis/emerald/nether
  quartz, gold (and iron/copper) ore drops no experience when mined —
  the XP is deferred to smelting (§1.3). Any implementation that adds
  "ore XP" generically must exempt gold/iron/copper.
- Explosion destruction drops the loot subject to explosion drop-decay
  (each block independently survives with probability 1/power in JE);
  no tool tier applies to explosion drops `[verify: JE explosion loot
  ignores harvest tier — yes for ores, drop-decay only]`.
- Piston: normal push/pull. Fire: does not burn; dropped items burn in
  lava/fire like any item (raw gold is not fireproof; only netherite
  items are).

### 1.3 Smelting and the gold chain

- Gold ore **or** raw gold smelts (furnace, 200 ticks / 10 s) into
  **1 gold ingot**, granting **1.0 XP** on extraction `[verify XP value
  against recipe data; 1.0 is the long-standing JE value, iron is 0.7]`.
  Blast furnace: same output/XP in 100 ticks.
- Silk-Touch ore → smelt is therefore 1 ingot + 1.0 XP guaranteed,
  vs Fortune III mining ≈2.2 raw gold ≈2.2 ingots + 2.2 XP — Fortune
  wins on yield, Silk wins only for decoration/transport. This balance
  is why both enchantment paths matter and neither can be stubbed.
- Downstream (out of scope, listed so the chain is visible): gold
  ingot → nuggets (×9), block of gold (9), golden tools/armour,
  powered rail, clock, glistering melon, golden carrot/apple, netherite
  ingot (4 gold + 4 scrap). None of these items exist in ZaCraftntion
  yet (§2).

### 1.4 Natural generation (the part that is actually wrong today)

Gold generates as ore features (blobs), Overworld only, in **three
batches** (Wiki; parameters are Mojang configured-feature data —
`ore_gold`, `ore_gold_lower`, `ore_gold_extra`):

| Batch | Attempts/chunk | Blob size | Y range | Distribution | Air-exposure rule |
|---|---|---|---|---|---|
| Main (`ore_gold`) | 4 | 0–13 | −64..32 | triangle, peak **−16** | 50% of blocks exposed to air discarded ("buried") |
| Lower (`ore_gold_lower`) | ½ (50% of chunks) | 0–13 | −64..−48 | uniform | 50% buried discard |
| Badlands extra (`ore_gold_extra`) | **50** | 0–13 | 32..256 | uniform | **no** discard — generates exposed in cliffs |

- Replaceable hosts: stone, andesite, diorite, granite, tuff (JE),
  deepslate. **Host determines variant**: replacing tuff/deepslate
  yields **deepslate_gold_ore** (hardness 4.5, blast 3, same drops/tier,
  deepslate sound/map colour); all other hosts yield gold_ore. Since
  deepslate takes over below y≈0 (transition band y 0..−8 `[verify]`),
  most deep "gold" a player mines is the deepslate variant; plain
  gold_ore dominates y 0..32 and the badlands batch.
- Blob size "0–13" is the feature size parameter; the placed count per
  blob is smaller on average (ellipsoid walk with host/air rejection),
  which is why 4.5 attempts/chunk still yields roughly **~25 gold-family
  blocks per chunk** all-heights in measured JE worlds (third-party
  counts of generated chunks; treat as order-of-magnitude, `[verify]`
  by generating/counting if exact yield parity is wanted). Badlands
  chunks measure ~2.5× that, with the surplus above y 32.
- The buried rule is per-block: a candidate ore cell with any
  air-exposed face (adjacent air/fluid `[verify exact predicate]`)
  fails its 50% roll and stays host rock. Observable consequence:
  cave walls are gold-poor relative to solid rock at the same Y;
  strip-mining solid stone out-yields cave exploration for gold
  specifically. Badlands gold ignores this and visibly flecks cliffs.
- Badlands = badlands, wooded badlands, eroded badlands biomes only.
  The batch's y 32..256 range mostly wastes attempts above terrain;
  effective gold lands y 32..~80 where the hills are.

### 1.5 Interactions summary

- Piglins: mining gold ore (any variant, incl. nether) angers nearby
  piglins even in full gold armour (`guarded_by_piglins`); dropped
  gold_ore/raw_gold items are `piglin_loved` (picked up/inspected).
  Nether-system scope; recorded so the tags are not lost.
- Note block below → bass drum (shared note-block system).
- No gravity, no random tick, no fluid interaction, no redstone
  behaviour (opaque conductor like stone).

## 2. ZaCraftntion today

| Aspect | State in code |
|---|---|
| Registry | Id 16 `zc:gold_ore`, `opaque_cube(…, 3.0, ToolTag::Pickaxe)` (`crates/zc-registry/src/builtin.rs:720`); props arm shared with coal/iron/diamond ores (`builtin.rs:1251`): blast 3.0, map colour 11, `requires_correct_tool = true`, `tool_tier = Iron` (the `_ =>` arm), `drop = Some("zc:raw_gold")`. **Every static value matches §1.1.** |
| Items | Block item `zc:gold_ore` (`crates/zc-items/src/lib.rs:132`) and material `zc:raw_gold` (`lib.rs:157`) both exist, stack 64 via constructors. No `gold_ingot`, `gold_nugget`, `raw_gold_block`, or `gold_block` item anywhere in `crates/`. |
| Mining/loot | `can_harvest` (tag + tier ≥ Iron), `break_ticks` (30/100 factor), `resolve_loot` falls through to `props.drop × 1` (`zc-items/src/lib.rs:361–437`). Computed times: hand 300 ticks (15 s), wood 150 (7.5 s), stone 75 (3.75 s), gold 25 (1.25 s, no drop — tier Wood), iron 15 (0.75 s), diamond 12 (0.6 s). **Exact vs §1.2 table** (netherite/copper tools don't exist yet; speeds 9/5 are documented in the crate header). Viewer spawns the drop as an item entity and damages the tool (`viewer.rs:708`). |
| Enchantments | None. `resolve_loot` doc says "Fortune/Silk Touch layer on later via enchantment context" (`lib.rs:396`); `ItemStack` carries no enchantment data, tools have no enchantability. Fortune multiplier and Silk self-drop are both impossible today — for every block, not just gold. |
| XP | No experience system at all (no orbs, levels, or XP field found in items/entities/behavior). Mining XP 0 is therefore accidentally correct; smelting XP has no sink. |
| Furnace/smelting | None. `ItemDef.fuel_ticks` exists (planks/log 300, slab 150) as data with no consumer; no furnace block, smelting recipe type, or blast furnace. Raw gold is a dead-end inventory item: it cannot be smelted, crafted (no raw_gold_block), or used. |
| Meshing/texture | Tile 18 (`crates/zc-meshing/src/tiles.rs:47`), Faithful 32x+64x `gold_ore.png` bundled and mapped in both `pack.toml`s; procedural fallback `ore_pixel(…, [246,208,56], 303)` (`zc-render/src/atlas.rs:698`). Opaque cube, no tint. Correct. |
| Generation | One invented spec in `ORE_SPECS` (`crates/zc-terrain/src/features.rs:284`): y **−58..20**, peak **−28**, `base_prob` 0.11 per 8³ cell, vein walk length **3–5** steps (6-way random walk clamped ±3 of origin, revisits waste steps), triangular `depth_band_weight` with a 0.05 floor. Placement (`place_ores_in_column`, `features.rs:353`) replaces **only `builtin::STONE`**, only below the column surface height, runs after cave carving — so cave-wall stone is fully eligible and there is **no buried/air-exposure discard**. No biome input: `Biome` has Ocean/Plains/Forest/Desert/RockyHills (`zc-terrain/src/config.rs:10`), no badlands, so no extra batch. No deepslate/tuff blocks exist in the registry at all, so the variant split cannot occur; stone (and gold_ore in it) extends to world floor −64. World Y range −64..191 (`zc-world/src/coords.rs:102`) also caps any future badlands batch at 191, not 256. |
| Yield estimate | Derived, not measured: per chunk, gold cells ≈ 2×2 (x/z) × ~10 (y) = 40 cells × avg prob ≈0.11×~0.5 ≈ 2.2 veins × ≤4 placed (walk revisits/clamp/host misses) ≈ **6–9 blocks/chunk**, vs MC ~25 gold-family/chunk (§1.4) — and ours is concentrated y −58..20 with peak −28 instead of triangle-to-32 peak −16 + lower band. `[verify by running terrain_probe/bench_terrain stats over ≥256 chunks before retuning]` — `TerrainStats.gold_ore_blocks` already exists for exactly this. |
| Explosion | Blast 3 < 100 → destroyed by TNT (`zc-behavior/src/tnt.rs:95`); destroyed blocks drop **nothing** (no explosion loot path; viewer only loots mining and leaf decay). MC: loot with 1/power drop-decay. Shared explosion-loot gap. |
| Tests | Terrain tests assert only ordering (iron > gold > diamond counts, gold > 0; `terrain_tests.rs:356`); items tests cover harvest gating on stone/obsidian, not gold tier specifically; no test pins gold break ticks, drop key, or generation band. |

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = wrong in
specific systems, L = metadata/future systems.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Generation band/shape | triangle −64..32 peak −16 + uniform lower −64..−48 (½ chunk) | single band −58..20 peak −28, 0.05 floor | **H** |
| 2 | Vein size / yield | blobs 0–13, 4.5 attempts/chunk, ~25/chunk | walks 3–5 steps, ~6–9/chunk est. | **H** |
| 3 | Buried rule | 50% of air-exposed ore discarded (main+lower) | cave walls fully eligible → cave gold over-represented | **H** |
| 4 | Badlands extra batch | 50 attempts/chunk, y 32..256, no discard | no badlands biome, no batch | **H** (biome-gated) |
| 5 | Deepslate variant | host tuff/deepslate → deepslate_gold_ore (4.5) | no deepslate/tuff blocks; gold_ore to −64 | **H** (shared geology) |
| 6 | Replaceable hosts | stone/andesite/diorite/granite/tuff/deepslate | stone only (igneous blocks exist but never generate underground) | M |
| 7 | Fortune | ×1–4 raw gold, avg 2.2 at III | always ×1 (no enchantments) | **H** (shared) |
| 8 | Silk Touch | drops ore block | impossible; ore block only via creative | M (shared) |
| 9 | Smelting | ore/raw → ingot, 200 ticks, 1.0 XP | no furnace, no ingot item; raw gold dead-ends | **H** (shared) |
| 10 | XP | mining 0; smelting 1.0 | no XP system (mining accidentally right) | M (shared) |
| 11 | Explosion loot | loot × 1/power decay, no tier gate | destroyed, drops nothing | M (shared) |
| 12 | Piglin tags | guarded_by_piglins / piglin_loved | no tag system, no piglins | L |
| 13 | Note-block bass drum | yes | no note block | L |
| 14 | Hardness/blast/tier/drop/map/sound/tile | 3 / 3 / iron / raw gold / 11 / stone / Faithful | ✓ all exact, incl. break-time table | — |
| 15 | Raw gold item | material, stack 64 | ✓ exists | — |

## 4. Parity plan

Dependency order. Steps 1–2 are gold/ore-specific and cheap; steps 3–5
are shared systems gold merely consumes — do not build gold-only
versions of them.

### Step 1 — generation re-parameterisation (`zc-terrain`, ore-family)

Replace the single `OreSpec` row for gold with the three MC batches as
data (attempts, size, y-range, distribution kind, buried flag, biome
gate), and generalise `place_ores_in_column` from "probability per 8³
cell + random walk" to MC-shaped feature placement: per chunk, N
attempts at uniform x/z in chunk, y from the batch distribution
(triangle = average of two uniforms over the range, peak at midpoint
−16 for −64..32 — note MC triangle peak is the range midpoint, so
peak −16 falls out of the range, no separate peak parameter), blob =
ellipsoid-ish cluster of `size` cells around the origin `[exact MC
blob geometry is Mojang ore-feature code; approximate with a bounded
random walk of length ≤ size if exact shape is not required — owner
question 1]`. Per candidate cell: host must be in the replaceable set
(step 2), buried batches roll 50% discard if any face neighbour is
air/fluid at placement time (needs neighbour reads across chunk
borders — the existing ±3 padding pattern covers origin spill; buried
check needs the carved column + neighbour columns' edge cells, or
evaluate buried against the pure cave field function instead of placed
blocks, which is border-safe and deterministic — preferred).
Badlands batch stays dormant until a badlands biome exists; encode the
row now with its biome gate so it activates with the biome, and clamp
its y range to world max 191 (documented deviation, §5).
Retune against measured yield: assert in a terrain test over a fixed
seed set that gold-family blocks/chunk and the y-histogram peak land in
agreed bands (not exact counts — distribution parity, since our RNG
stream will never match Mojang's). Same treatment then applies to
coal/iron/diamond rows (their analyses will supply parameters); build
the batch machinery once for all ores.

### Step 2 — host set + deepslate variant (shared geology, gold consumes)

When deepslate/tuff and underground igneous pockets land (granite/
diorite/andesite analyses already flag pockets as deferred), ore
placement takes a host→variant map: {stone, andesite, diorite,
granite} → `zc:gold_ore`, {tuff, deepslate} → new
`zc:deepslate_gold_ore` (append 1 state, 1 tile, 1 item; hardness 4.5,
blast 3, iron tier, drop raw gold, deepslate sound/map colour — all
data on the existing ore props arm, which should become a per-ore
table instead of the current 4-key match with `_ => Iron` fallthrough
before more ores/variants are added; that fallthrough is a trap: the
next ore added silently inherits iron tier + diamond drop). Until
geology lands, step 1 alone still fixes band/yield/buried; variant
split is explicitly deferred, not forgotten.

### Step 3 — enchantment context in loot (shared, items engine)

`resolve_loot` gains a context struct (fortune level, silk touch bool,
explosion power optional) instead of growing parameters per block;
`ItemStack` gains enchantment storage (append-only save concern —
version the stack format). Gold's table as data: silk → self item;
else raw_gold × fortune_multiplier(level, rng) with the §1.2 weights.
Same context serves leaves (Fortune denominators already recorded),
gravel, coal/diamond XP-orbs-on-mine (not gold), glass silk. Explosion
loot (gap 11) rides the same context: behavior emits destroyed-block
outcomes, composition root rolls loot with drop-decay 1/power and no
tier gate. Do not special-case gold in `resolve_loot`'s match — ore
loot (base item, fortune-applies, silk-self, mine-XP range) belongs in
the registry props/loot table so deepslate variant and future ores are
rows, not code.

### Step 4 — furnace + ingot chain (shared)

Furnace block + smelting recipe table (input → output, cook ticks, XP)
in `zc-items` (recipes are item data; block-entity state is the
furnace wave's problem): `gold_ore → gold_ingot`, `raw_gold →
gold_ingot`, both 200 ticks / 1.0 XP; blast furnace 100 ticks when it
lands. New item `zc:gold_ingot` (append-only), later nugget/block/
raw_gold_block + crafting (9↔1). Fuel data already exists
(`fuel_ticks`) waiting for this consumer. This step is what makes
mining gold *mean* anything in survival; until it lands, gold_ore
parity is cosmetic-plus-loot.

### Step 5 — XP system (shared, minimal slice)

Experience orbs/levels owned by entities+player state; smelting
extraction grants recipe XP (fractional XP accumulates — 1.0 is whole,
but iron's 0.7 forces the fractional-accumulator design now). Gold's
only requirements: mining grants **0** (pin with a test so a generic
"ore XP" table can't regress it), smelting grants 1.0. Enchanting
table/anvil consumption is later; XP gain + level curve is the slice
gold needs.

### Tests (exact assertions)

Registry/items: gold props (3/3, Iron tier, requires tool, drop
raw_gold, map 11); `can_harvest` false for hand/wood/stone/golden
pickaxe, true iron/diamond; `break_ticks` = 300/150/75/25/15/12 for
hand/wood/stone/gold/iron/diamond; loot ×1 raw gold unenchanted,
nothing below tier. Post-step-3: Fortune distribution over seeded RNG
within tolerance of §1.2 weights (or exact sequence for a fixed seed),
silk → ore item, fortune+silk impossible by construction. Terrain:
fixed-seed histogram — no gold above y 32 outside badlands, peak bin
contains −16, lower-band presence −64..−48, buried discard measurably
reduces cave-wall gold vs discard-off, per-chunk yield in agreed band,
determinism (same seed → same column hash), border veins not clipped
(existing padding test pattern). Post-step-4/5: smelt ore and raw gold
→ ingot + 1.0 XP; mining grants 0 XP.

## 5. Architecture blockers

### B1. Ore generation model is the wrong shape — contained redesign

Current model (hash per 8³ cell → probability → 3–5-step walk) cannot
express attempts-per-chunk, blob size 13, triangle-vs-uniform batches,
biome-gated batches, buried discard, or host→variant mapping. This is
not a parameter tweak; `OreSpec`/`place_ores_in_column` need the batch
table of step 1. Contained to `zc-terrain` (registry+world deps
suffice; biome query already exists as `biome_at_i64`, it just has no
badlands value yet). All four current ores plus every future ore
(redstone, lapis, emerald — emerald is single-block mountain veins,
another shape) ride this machinery, so design the batch row generally
(attempts may be fractional, size, distribution, buried, biome set,
host map) rather than gold-shaped.

### B2. Geology prerequisites (deepslate/tuff/igneous pockets/badlands)

Variant split, host set, and the badlands batch are gated on worldgen
content that does not exist: no deepslate layer, no tuff, igneous
blocks never generate, five biomes with no badlands, world top 191 <
256. None of these should be built *for gold*; gold's plan encodes its
rows so each activates as geology lands. `--` for gold_ore therefore
cannot be earned before at least deepslate + badlands exist, unless the
owner scopes `--` to exclude generation completeness (question 2).

### B3. Enchantments, furnace, XP — three shared systems, none gold-owned

Fortune/Silk (loot context + stack data + save versioning), furnace
(block entity + recipe table + fuel consumer), XP (orbs/levels/
fractional accumulation). Each is program-wide; gold is a row in each.
Sequencing among them is the owner's call; gold survival value unlocks
in order furnace > Fortune > XP-display.

### Non-blockers checked

State/tile/item allocation (none needed for gold_ore itself; deepslate
variant is +1/+1/+1 when geology lands), atlas (tile 18 already
bundled both packs), mining math (exact today), loot plumbing (item
drops spawn, tool damage applied), save/replay (key `zc:gold_ore`
stable, id 16 append-only preserved), determinism (hash-based
placement is already pure per seed/coords; batch model must keep the
pure-function property — attempts derived from chunk coords + seed,
never from load order).

## 6. Open questions for owner

1. **Blob geometry**: approximate MC blobs with our bounded random walk
   (distribution/yield parity, different vein shapes) or implement
   Mojang's ellipsoid ore-feature geometry from configured-feature data
   (closer shapes, more code)? Recommendation: walk with size ≤13 and
   yield/histogram tests; vein *shape* is barely observable underground.
2. **`--` scope**: does gold_ore earn `--` with correct row/loot/
   distribution but before deepslate variant + badlands batch exist
   (geology-gated), or does `--` wait for the full family? Same question
   as other cube blocks; recommendation: mark `--` only when a player
   cannot tell the difference in normal play — that requires at least
   the deepslate split, since most deep gold would otherwise be the
   wrong block/hardness.
3. **Yield target**: match MC ~25 gold-family/chunk (more than double
   today's estimate — gold gets much more common, golden tools/apples
   economy shifts) or keep our scarcer tuning as a deliberate deviation?
   Recommendation: match MC; scarcity was never a stated design goal,
   and Fortune/furnace balance assumes MC supply.
4. **World height**: badlands batch to y 256 needs MAX_Y raised from
   191 (256-tall columns → taller world format/save/perf on Vega) or
   accept clamp at 191 (badlands hills rarely exceed ~120 anyway, so
   practical loss ≈ 0)? Recommendation: clamp, document, revisit with
   mountain-height work.

## 7. Size estimate

Gold-specific: step 1 M (batch machinery in `zc-terrain` + histogram
tests; shared by all ores, gold is the first row), step 2 S when
geology lands (1 state/tile/item + host map row + ore props table
refactor). Shared prerequisites: enchantments L, furnace M–L, XP M,
deepslate/badlands geology L (program-wide). The row/loot/mining side
is done today; gold_ore reaches distribution parity with step 1 alone,
survival-meaningful parity with step 4, and full parity only when
geology + enchantments + XP land.
