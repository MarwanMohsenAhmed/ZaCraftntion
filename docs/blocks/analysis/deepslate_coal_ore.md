# deepslate_coal_ore — deep analysis and exact-parity plan

Status: studied, not implemented. Java Edition is the target unless
stated. Sources: PrismarineJS minecraft-data 26.1 `blocks.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Coal Ore"
(minecraft.wiki, accessed 2026-12-25), sibling analyses
`coal_ore.md` and `deepslate_gold_ore.md` (shared systems are
referenced, not re-derived), and the current ZaCraftntion code cited
inline. No state, tile, or item ids are claimed; the parent
serialises allocation.

## 0. Verdict in one paragraph

First, the generation question this analysis was asked to settle:
**deepslate_coal_ore does generate naturally — it is not a
creative/Silk-Touch-only block — but it is one of the rarest
naturally occurring blocks in the game**, because it exists only
where two distributions barely overlap: coal's lower batch bottoms
out at Y=0 with density tapering to ~zero at the bottom (trapezoid
0..192, peak Y=96), while the deepslate host only appears in the
noisy stone→deepslate transition around Y=8..0 and below. A deepslate
coal cell therefore needs a coal blob whose origin rolled in the
extreme lower tail (or whose downward extent reaches below its
origin) *and* a host cell that rolled deepslate (or tuff below Y=0).
The block itself is a trivial `coal_ore` clone with three changed
numbers (hardness 4.5 not 3.0, map colour 59 DEEPSLATE not 11 STONE,
deepslate sound type) and identical drops/tool/blast/XP — one
registry row, one tile, one item. Everything hard is around it, and
all of it is shared: no deepslate/tuff host exists in ZaCraftntion,
our coal generation is inverted versus Minecraft (peak 44, down to
Y=−24, stone-only), and the XP/Fortune/Silk-Touch systems coal feeds
do not exist yet (see `coal_ore.md` §2.2–2.3). Land the row now;
natural occurrence at the correct *rarity* is the real test, and it
falls out of the host layer + host-aware ore feature planned in
`deepslate_gold_ore.md` steps 2–3 — with one coal-specific trap:
any interim "variant by Y<0" hack would make deepslate coal
*common* in our world (our coal tail below Y=0 is fat), inverting
the exact rarity that defines this block. Do not ship that.

## 1. Minecraft spec

### 1.1 Identity and static properties (vs `coal_ore`)

| Property | deepslate_coal_ore | coal_ore | Source |
|---|---|---|---|
| Identifier | `minecraft:deepslate_coal_ore`, block + item, stack 64 | `minecraft:coal_ore` | data + Wiki |
| States | 1 (no properties) | 1 | data |
| Hardness | **4.5** | 3.0 | data + Wiki |
| Blast resistance | 3.0 | 3.0 | data (`resistance`) + Wiki |
| Luminous / light filter | emission 0, `filterLight = 15` (fully opaque) | same | data |
| Collision / shape | full cube, solid, suffocating | same | data `boundingBox: block` |
| Tool | pickaxe, **any tier** (wooden harvests; `needs_stone_tool` etc. do NOT apply — unlike deepslate gold/iron, the deepslate variant does not raise the tier) | same | Wiki + data `harvestTools` [verify tier tag absence in Mojang data] |
| Drops (no Silk Touch) | 1 coal | 1 coal | Wiki |
| Fortune | I: 1–2, II: 1–3, III: 1–4 coal (ore-bonus formula and means 1.33/1.75/2.20 in `coal_ore.md` §1.2) | same | Wiki |
| Silk Touch | drops the deepslate_coal_ore block itself, no coal, no XP — the only way to *relocate* it; the block item is otherwise creative/`/give` only | same (own variant) | Wiki |
| Experience on mine | **uniform 0–2 points** as orbs, no Silk Touch only; Fortune does not affect XP; explosion gives none | same | Wiki |
| Map colour | **59 DEEPSLATE** | 11 STONE | Wiki |
| Sound type | deepslate | stone | Wiki `[verify]` exact group name in data |
| Note-block instrument | bass drum | bass drum | Wiki `[verify]` for variant |
| Flammable | no | no | Wiki |
| Friction / push reaction | default 0.6 / NORMAL (piston-movable) | same | defaults |
| Waterloggable | no | no | Wiki |
| Renewable | no | no | Wiki |
| Tags (block) | `coal_ores`, `mineable/pickaxe`, `overworld_carver_replaceables` `[verify]` exact set; notably **no** `needs_*_tool` tag | same | Wiki data values |
| Smelting | ore block → 1 coal + 0.1 XP stored in furnace (furnace 200 ticks, blast furnace 100 `[verify]` blast accepts ore) — same recipe slot as plain variant | same | Wiki |

Breaking times (JE, unenchanted; ticks at 20 TPS in parentheses,
`ceil(hardness × 30 / speed)` harvestable / `ceil(hardness × 100 /
speed)` non-harvestable — the rule our engine already implements):

| Tool | deepslate_coal_ore | drops? |
|---|---|---|
| Hand | 22.5 s (450) | no |
| Wooden pickaxe (speed 2) | 3.4 s (68) | 1 coal + 0–2 XP |
| Stone pickaxe (speed 4) | 1.7 s (34) | yes |
| Copper pickaxe (speed 5, not builtin here) | 1.35 s (27) | yes |
| Iron pickaxe (speed 6) | 1.15 s (23) | yes |
| Diamond pickaxe (speed 8) | 0.85 s (17) | yes |
| Netherite pickaxe (speed 9, not builtin here) | 0.75 s (15) | yes |
| Golden pickaxe (speed 12) | 0.6 s (12) | yes — fast *and* valid tier here, unlike gold ore |

The 1.5× hardness is the only gameplay difference from `coal_ore`
(wooden pickaxe: 68 ticks vs 45). Blast resistance deliberately
does not scale (3.0 both).

### 1.2 Natural generation — rare by construction, not absent

There is no separate "deepslate coal" feature and no
exposed-only rule. The same two coal batches from `coal_ore.md`
§1.3 place every cell, and each cell takes the variant of the host
it replaces:

- Upper batch: 30 attempts/chunk, blobs 0–37, uniform Y 136..320 —
  never produces the deepslate variant (no deepslate host up there).
- Lower batch: 20 attempts/chunk, blobs 0–37, trapezoid Y 0..192
  peaking at Y=96, **50% discard of air-exposed cells**
  (`discard_chance_on_air_exposure: 0.5`). This batch is the only
  possible source, and only from its extreme lower tail.
- Replaceable hosts: stone, granite, diorite, andesite → `coal_ore`;
  **deepslate → `deepslate_coal_ore`** at any Y where deepslate
  occurs; **tuff → deepslate variant only below Y=0**, plain variant
  at/above Y=0 (the Y condition is on the tuff rule, as with gold).
- Why so rare — three multiplicative filters:
  1. **Height tail:** trapezoid density at Y≈0 is near zero; the
     overwhelming majority of lower-batch origins roll near Y=96.
     Origins never roll below Y=0 at all; cells below Y=0 occur
     only via a blob's downward extent from a near-0 origin, which
     bounds the variant to roughly the top few blocks of the
     deepslate layer (Wiki phrasing: "rarely generates at the top
     of the deepslate layer"). It does **not** occur at diamond
     depth: third-party guides claiming a "steady trickle" in
     Y=−58 strip mines are wrong — no coal feature reaches there.
     Exact lowest reachable Y depends on the blob algorithm's
     vertical extent `[verify]` against Mojang configured-feature
     data; do not hardcode a bound until then.
  2. **Host roll:** in the Y≈8..0 transition band only a fraction
     of cells are deepslate (noisy blend, solid deepslate at/below
     Y=0 `[verify]` exact noise rule — `deepslate_gold_ore.md`
     §1.2); a low coal cell replacing stone/granite/diorite/
     andesite/tuff(≥0) is plain `coal_ore` even at Y=1.
  3. **Exposure discard:** half of air-exposed lower-batch cells
     are deleted, so even the rare generated cell is usually
     buried, not visible on a cave wall. "Only exposed" is the
     opposite of the truth.
- Net player experience: most players never see one naturally; it
  is a collector's block obtained by Silk-Touching the rare find
  (or creative). Its *absence* from a normal deep mine is correct
  behaviour, and a parity test must assert rarity, not presence.
- Other sources: none known in structures/loot `[verify]`. Coal
  ore also generates in small amounts alongside underground
  fossils, but that is the plain variant — fossil coal below Y=0
  was removed in development (Wiki history), so fossils are not a
  deepslate-coal source `[verify]` current fossil feature. Villager
  trades give coal items, never the ore block.

### 1.3 Interactions summary

- Explosion: blast 3.0; coal drop subject to explosion decay
  (survives with probability `1/power`, TNT ⇒ 25%); no XP.
- Piston: NORMAL push/pull, counts toward the 12-block limit.
- Fire/lava: does not burn or catch. Redstone: opaque full cube,
  conducts like stone/deepslate. Support/spawn: sturdy full cube.
- No random tick, no gravity, not replaceable, not waterloggable.

## 2. ZaCraftntion today

| Aspect | State in code |
|---|---|
| The block | **Absent.** No registry row, no item, no tile; `grep deepslate crates/` returns nothing. BLOCK-LIST line 69, unmarked; host `deepslate` is line 1142. Registry `BUILTIN_COUNT = 204`, tiles `BUILTIN_TILE_COUNT = 76` at analysis time (atlas is past the old 64 cap — no atlas blocker). |
| Host rock | **Absent** (same as gold analysis): no deepslate, no tuff; terrain fill writes stone from below the soil to bedrock (`MIN_Y = -64`). There is no transition band for a variant to hide in. |
| `coal_ore` row | Exists, state 14, `opaque_cube("zc:coal_ore", 3.0, ToolTag::Pickaxe)` (`crates/zc-registry/src/builtin.rs:735`). Props arm shared by coal/iron/gold/diamond (`builtin.rs:1283ff`): blast 3.0, **map colour 11 hardcoded for the family**, `requires_correct_tool`, tier Wood for coal, drop `zc:coal`. The deepslate row needs the per-key map exception (59) — the clone trap `deepslate_gold_ore.md` §2 already flagged; if gold/iron deepslate rows landed the pattern first, reuse it. |
| Mining/loot | Machinery ready: `zc-items::can_harvest` (tag + tier ≥ Wood), `break_ticks` 30/100 rule, `resolve_loot` (`zc-items/src/lib.rs:410`) falls through to `props.drop` = 1 coal. `zc:coal` item exists and its fuel is now correct — `fuel_material("zc:coal", 1600)` (line 168), fixing the data bug `coal_ore.md` §2.4 reported. Torch recipe exists (line 555). |
| XP | **Does not exist** — no orb entity, no player points/level, `resolve_loot` returns only `Vec<(ItemId, u8)>` with no XP channel (`coal_ore.md` §2.2). This is the one place deepslate coal differs from deepslate gold: gold correctly drops no mining XP, coal owes 0–2, so this block *is* gated on the XP system for full parity. |
| Enchantments | None: Fortune never multiplies (always exactly 1 coal), Silk Touch never applies (block unobtainable in survival even once the row exists). Shared with all ores (`coal_ore.md` §2.3, plan step 4). |
| Sound | `SoundGroup` (`crates/zc-registry/src/lib.rs:200ff`) has Stone/Wood/Gravel/Grass/Sand/Glass/Metal/Leaves/BambooWood/None — **no Deepslate variant** yet (unless the gold/iron deepslate wave adds it first; check before duplicating). Data-only debt until audio lands, but add it with the row. |
| Tile/texture | Faithful `deepslate_coal_ore.png` verified present in both sparse clones (`~/workspace/faithful-ref/f32|f64/assets/minecraft/textures/block/`), **not bundled** in either pack. One tile, all faces, no tint. |
| Coal generation | Present but inverted (`zc-terrain/src/features.rs:265ff` `ORE_SPECS[0]`): Y −24..120, peak 44, lattice probability 0.36, vein walk 6–11, replaces **only `builtin::STONE`**, strictly subterranean. Versus Minecraft: coal exists at Y −24..−1 where Minecraft has essentially none, nothing above 120, no host set, no variant swap, no exposure discard (exposure is forbidden instead of halved). If a variant were emitted by a naive Y<0 rule on top of this distribution, deepslate coal would be *routine* below Y=0 — the exact inversion of Minecraft rarity. This is why the interim hack rejected for gold is even worse here. |
| Furnace | Absent: smelting the ore block → coal + 0.1 XP has no consumer; charcoal item also absent (torch accepts coal only). Shared furnace wave. |
| Explosion loot | TNT destruction drops nothing for ores (Minecraft: coal at 25% per TNT, no XP). Shared gap, `coal_ore.md` §2.6. |

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = wrong in
specific systems, L = metadata/future systems.

| # | Aspect | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Block exists | row + item + tile | absent entirely | **H** |
| 2 | Natural occurrence | generates, but extremely rare: lower-batch tail × deepslate host in Y≈8..0 band, buried-biased | impossible — no host, no variant emission | **H** (shared host + ore feature) |
| 3 | Rarity sign | deepslate variant ≪ plain variant; absent at diamond depth | current coal distribution would make a Y-rule variant common below 0 | **H** (trap — see §4 step 3) |
| 4 | Hardness 4.5 / blast 3.0 / any-pickaxe tier / 1 coal | exact numbers §1.1 | machinery ready, row missing | M (one row) |
| 5 | Map colour 59, deepslate sound | distinct from plain ore | family arm hardcodes 11; no Deepslate sound variant | M (clone trap) |
| 6 | XP drop | uniform 0–2 orbs | no XP system | **H** for `--` (shared; unlike deepslate gold) |
| 7 | Fortune 1–4 / Silk Touch → block | enchantment loot | no enchantments | M (shared) |
| 8 | Generation distribution (both variants) | 30 + 20 attempts/chunk, blobs 0–37, trapezoid peak 96 + uniform 136..320, 50% exposure discard, 6-host replace-set | lattice prob, walk 6–11, −24..120 peak 44, stone-only, exposure forbidden | **H** (shared ore-feature rewrite) |
| 9 | Smelting ore → coal + 0.1 XP | furnace/blast furnace | no furnace | M (shared) |
| 10 | Explosion loot | coal @ 1/power, no XP | nothing | L (shared) |
| 11 | Fossil coal | plain variant only, not below Y=0 `[verify]` | no fossils/structures | L |
| 12 | Piston NORMAL, opaque conductor, spawn surface | standard full cube | defaults match once row exists | — |

## 4. Parity plan

Dependency order. Step 1 is this block; steps 2–3 are the shared
deepslate-cluster systems designed in `deepslate_gold_ore.md`
§4 steps 2–3 — build once there, consume here. Step 4 is the
coal-specific shared debt from `coal_ore.md` §4.

### Step 1 — the row (independent, do first)

Allocation: **1 state id, 1 tile id, 1 item id** (parent
serialises; claim none here).

- Registry: append `zc:deepslate_coal_ore` as
  `opaque_cube(..., 4.5, ToolTag::Pickaxe)`. Extend the ore props
  arm (`builtin.rs:1283ff`) with the key: blast 3.0,
  `requires_correct_tool`, tier **Wood** (explicitly not Stone —
  the variant does not raise the tier), drop `zc:coal`, and the
  per-key map-colour exception 59 for deepslate variants vs 11
  plain. If deepslate gold/iron already split the arm's map colour
  into a key match, add this key to the 59 side; do not re-hardcode.
- `SoundGroup::Deepslate` variant + set on this row, unless the
  gold/iron deepslate wave already added it (check first — one
  variant total). Plain coal ore stays Stone.
- Meshing: one tile constant, all faces, `TintChannel::None`;
  bundle Faithful 32x + 64x `deepslate_coal_ore.png` (verified in
  both clones) into both packs' `pack.toml` + `TILE_NAMES`, keeping
  Faithful credit/license hygiene. Procedural fallback: dark-grey
  ore variant beside the existing coal-ore arm (missing-tile only).
- Items: `block_item("zc:deepslate_coal_ore", ...)` appended;
  creative inventory picks it up via the items-not-states filter.
  Stack 64, no fuel (the *coal item* burns; the ore block does not).
- No behaviour code. Mining/loot/piston/lighting/spawn fall out of
  the row + existing engines. Until steps 2–3 land the block is
  creative-only — say so in the wave report, as with gold.

### Step 2 — deepslate host layer (shared, gold plan step 2)

Deepslate block + cobbled deepslate + tuff rows and the terrain
transition (noisy blend Y≈8..0, solid ≤0, exact noise `[verify]`
from Mojang worldgen data). For coal this layer is not just an
occurrence prerequisite — its *thinness* in the Y 0..8 band is half
of the rarity mechanism. A transition that puts solid deepslate
too high (e.g. solid from Y=8) would multiply deepslate-coal
frequency several-fold even with correct coal heights; the
statistical test in step 3 catches this only if both pieces are
measured together.

### Step 3 — host-aware ore feature with coal parameters (shared, gold plan step 3)

Replace `ORE_SPECS` lattice/walk with attempts/chunk + height
providers + blob placer + host→variant mapping, parameterised per
ore. Coal configuration:

- Upper batch: 30 attempts/chunk, uniform Y 136..320 (clamp to
  `MAX_Y = 191` and record the deviation, or raise world height —
  owner decision already open in `coal_ore.md` §6.3), blob 0–37,
  discard 0.
- Lower batch: 20 attempts/chunk, trapezoid Y 0..192 peak 96,
  blob 0–37 (configured size 17 `[verify]`), discard 0.5 on air
  exposure.
- Host mapping: `{stone, granite, diorite, andesite} → coal_ore`,
  `{deepslate} → deepslate_coal_ore`,
  `{tuff} → deepslate_coal_ore if y < 0 else coal_ore`.
- **No interim Y-rule.** Emitting the variant by Y<0 over today's
  distribution (fat tail to Y=−24, stone host) produces common
  deepslate coal embedded in pale stone — wrong look, wrong rarity,
  and a worldgen-hash break when ripped out. Creative-only row
  until the real feature lands, exactly as recommended for gold.
- Stats: split `coal_ore_blocks` into plain/deepslate counts so
  rarity is a measured number in terrain probes, not a claim.

### Step 4 — coal shared consumers (from `coal_ore.md` §4)

XP core + loot-carries-XP (`xp_range: (0,2)` on both coal variants;
orbs on mining path only, suppressed for Silk/explosion), Fortune/
Silk enchantment context in `resolve_loot` (bonus formula §1.1;
silk → own block item, which step 1 registers), furnace smelting
(ore → coal + 0.1 XP; charcoal + `coals` tag for torches),
explosion drop-decay. None of this is deepslate-coal-specific; the
block becomes a data row in each system. Note the asymmetry with
deepslate gold: gold reaches mining parity without XP, coal does
not — sequence the XP wave before claiming `--` for either coal
variant.

### Tests (exact assertions)

Registry/items: hardness 4.5, blast 3.0, map 59, sound Deepslate,
tier Wood, requires-correct-tool, drop `zc:coal`; plain coal ore
still hardness 3.0 / map 11 / sound Stone (clone-trap regression);
`break_ticks`: hand 450, wood pick 68, stone pick 34, iron pick
23, diamond pick 17, gold pick 12; `can_harvest` false for hand/
axe/shovel, true for every pickaxe tier including wood and gold;
`resolve_loot` = exactly 1 coal with wooden pickaxe, empty by
hand. Meshing/pack: tile resolves in both Faithful packs, no tint.
Terrain (steps 2–3, fixed seed, wide statistical tolerances):
deepslate-variant cells occur **only** where the replaced host was
deepslate, or tuff with y<0 — assert by construction/instrumentation,
not by Y; variant count is a small fraction of plain coal count
(order-of-magnitude bound, e.g. <1% `[verify]` expected rate from
Mojang parameters before fixing the bound — the assertion's job is
to catch the Y-rule inversion, not to pin an unverified constant);
zero variant cells below the blob-reach bound once verified
(certainly zero at Y≤−16 under any plausible blob extent — a
regression tripwire against distribution drift); air-exposed
lower-batch coal fraction measurably below the no-discard control;
chunk-border blobs unclipped; determinism hash updated deliberately
with the change called out. Save/replay: round-trip a placed
deepslate coal ore (key palette).

## 5. Architecture blockers

### B1. Host-before-ore ordering (programme-level)

Same as `deepslate_gold_ore.md` B1: BLOCK-LIST puts this ore at
line 69 and `deepslate` at 1142. For coal the dependency is
sharper than for gold: gold's variant is the *majority* case (peak
Y=−16 in solid deepslate), so a wrong host layer shows up
immediately as wrong-looking common ore; coal's variant is a
rare-tail product of *both* the height distribution and the
transition-band host fraction, so it can be silently wrong by an
order of magnitude in either direction while looking fine in a
screenshot. Only the statistical test (variant fraction + host
provenance) verifies it. Recommendation unchanged: pull the
deepslate cluster (deepslate + cobbled + tuff + ores) forward as
one dependency unit.

### B2. Ore generation model mismatch (shared)

`deepslate_gold_ore.md` B2 applies verbatim: lattice probability +
bounded walk + single-host replace cannot express attempts/chunk,
trapezoid heights, exposure discard, blob shapes, or host→variant
mapping. Coal adds the largest parameter swing of any ore (peak
44 → 96, floor −24 → 0, plus an entire second batch above 136 that
our `MAX_Y = 191` truncates), so its before/after counts will move
the most and need reporting per `coal_ore.md` §4 step 5. Exact blob
algorithm/configured sizes need the Mojang worldgen data pull
(`[verify]` items in §1.2); without it, generation is
statistically matched and must be labelled approximate.

### B3. XP channel in loot (shared, coal-blocking)

`resolve_loot` returns items only; there is no XP value, orb
entity, or player level state anywhere (`coal_ore.md` §2.2).
Deepslate gold could ignore this; deepslate coal cannot reach
mining parity without it. The fix is the `coal_ore.md` §4 steps
2–3 design (orb entity + `LootOutcome`/`xp_range` in props),
decided once for all XP ores (coal, diamond, emerald, lapis,
redstone, quartz, nether gold) rather than a coal-only hack.

### Non-blockers checked

Registry/item/tile append-only allocation (1/1/1); atlas capacity
(76 tiles, past the 64 cap); mining/loot engines (tier gate, 30/100
rule, drop key exist); coal item + correct 1600-tick fuel already
landed; Faithful tiles present in both resolutions; lighting/
physics/piston defaults for an opaque full cube; save palette
(unique key); no random tick/gravity/waterlogging; no piglin/Nether
tags to defer (unlike gold).

## 6. Open questions for owner

1. **Sequencing** (shared with gold/iron deepslate): pull deepslate
   + cobbled deepslate + tuff forward with the deepslate-ore
   cluster, or ship ore rows creative-only until BLOCK-LIST ~1142?
   Recommendation: pull forward — for coal, rarity parity is
   unverifiable until host + feature exist together.
2. **Generation fidelity:** Mojang worldgen data pull for exact
   blob algorithm, configured size, transition noise, and the
   expected deepslate-coal rate (to set the statistical bound), or
   statistically-matched approximation labelled as such?
3. **World height:** clamp coal's upper batch at `MAX_Y = 191`
   (recorded deviation; loses most mountain coal) or raise height
   toward 320? Already open from `coal_ore.md`; this block's
   variant is unaffected either way, plain coal is not.
4. **`--` criteria:** row + host-aware generation at correct rarity
   but without XP/Fortune/Silk/furnace — consistent with prior
   waves (no `--` yet): no. Confirm the standing rule, noting coal
   additionally waits on the XP system that gold doesn't need.
5. **Fossils:** when structures land, fossil coal is plain-variant
   only (not below Y=0) `[verify]` — confirm no deepslate-coal
   structure source is expected.

## 7. Size estimate

This block alone (step 1): XS — one row, one tile ×2 packs, one
item, possibly one sound variant (if gold/iron didn't add it),
tests; same shape as the planks/igneous cube waves. Natural
occurrence at correct rarity: step 2 (deepslate layer) M–L +
step 3 (ore-feature rewrite) M, both shared with every deepslate
ore and fixing all four existing ore distributions. Mining parity
additionally needs the XP slice of step 4 (M, shared) that
deepslate gold skips; Fortune/Silk (M) and furnace (M–L) ride
their own waves. The distinctive cost of this block is not code —
it is verification: proving a negative (near-absence, correct
host provenance, nothing at depth) with statistics instead of
screenshots.
