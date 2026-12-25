# nether_gold_ore — deep analysis and exact-parity plan

Status: studied, not implemented (no code changed by this report).
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Nether Gold Ore"
(values from memory of the article, accessed values flagged `[verify]`
where not pinned by the dump), `gold_ore.md` (sibling analysis, same
format), and the current ZaCraftntion code cited inline. Nothing below
is invented silently: unpinned numbers carry `[verify]`.

## 0. Verdict in one paragraph

The block does not exist in ZaCraftntion at all — no state, tile, item,
or mention in `crates/` — and neither does anything it touches: no
Nether dimension, no netherrack host, no gold nugget item, no piglin
to anger, no Fortune/Silk Touch, no furnace, no XP. The row itself is
trivial (one opaque cube, hardness/blast 3, Faithful tile already in
the local f32/f64 reference clones), and its loot roll (2–6 nuggets)
is representable today because `resolve_loot` already returns counted
stacks with a caller RNG. The two traps are both clone-from-gold_ore
traps: **any pickaxe harvests it** (wood tier, not gold_ore's iron
tier — even a golden pickaxe works here), and it drops **nuggets, not
raw gold**, which inverts the enchantment economics (Silk Touch +
smelting beats Fortune III, opposite of gold_ore). Full parity is
gated on three program-wide systems — the Nether itself, piglins with
guarded-block aggro plumbing, and the shared enchantment/furnace/XP
stack — so this block cannot earn `--` on any near-term wave; it can
only land as a correct creative-mode row plus loot, explicitly waiting
on its dimension.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:nether_gold_ore`, block + item, stack 64 | data |
| Block states | **1** (26.1 state id 135, no properties) | data |
| Hardness | 3 | data |
| Blast resistance | 3 | data (`resistance`) |
| Luminous / light filtering | emission 0, `filterLight` 15 (fully opaque) | data |
| Collision / shape | full cube, solid | data `boundingBox: block` |
| Waterloggable | no | Wiki convention `[verify]` |
| Flammable | no (ignite/burn odds 0); sits in a fire-rich dimension unburned | Wiki `[verify]` |
| Map colour | host colour, i.e. netherrack's — MapColor NETHER (35) `[verify]` | convention (cf. gold_ore = stone 11) |
| Sound group | netherrack-like (`block.netherrack.*`) or a dedicated nether-ore set `[verify — 1.16 added nether ore sounds for quartz/gold; check sound registry before adding a `SoundGroup` variant]` | Wiki sounds table |
| Note-block instrument | bass drum (block under note block) | stone-class convention `[verify]` |
| Push reaction | Normal | default |
| Friction | default 0.6 | default |
| Random tick | no | — |
| Tags | `gold_ores`, `guarded_by_piglins`, `mineable/pickaxe` — **no `needs_iron_tool`**; item also `piglin_loved` | Wiki data values `[verify tag list]` |
| Renewable | no (finite veins; piglin bartering yields nuggets/ingots, never the ore) | Wiki |

### 1.2 Breaking, tool tier, drops

The headline difference from `gold_ore`: **no tier gate beyond
"a pickaxe"**. Wooden, golden, copper `[verify copper qualifies —
it is stone-tier, so yes if the gate is purely `mineable/pickaxe`]`,
stone, iron, diamond, netherite pickaxes all harvest. Hand/wrong tool
breaks it slowly and drops nothing. Break times are gold_ore's table
(same hardness 3) with the drop column flipped for wood/gold:

| Tool | Break time | Drop |
|---|---|---|
| Hand / wrong tool | 15 s | nothing |
| Wooden pickaxe | 7.5 s | 2–6 gold nuggets |
| Golden pickaxe | 1.25 s | 2–6 gold nuggets (contrast gold_ore: nothing) |
| Stone (copper) pickaxe | 3.75 s (3 s) | 2–6 gold nuggets |
| Iron pickaxe | 0.75 s | 2–6 gold nuggets |
| Diamond pickaxe | 0.6 s | 2–6 gold nuggets |
| Netherite pickaxe | 0.5 s | 2–6 gold nuggets |

Drops (loot table, mined with any pickaxe):

- **2–6 gold nuggets**, uniform (mean 4). Nugget is a plain material,
  stack 64; 9 nuggets ⇄ 1 gold ingot by crafting. One ore ≈ 0.44
  ingot unenchanted — this is a trickle source, not a gold mine; its
  real roles are early golden carrots/apples/power rails and feeding
  piglin-adjacent play.
- **Fortune widens the uniform range** (not the `ore_drops` multiplier
  gold_ore uses): I → 2–8 (mean 5), II → 2–10 (mean 6), III → 2–12
  (mean 7) `[verify exact ranges/weights against loot data —
  `uniform_bonus_count` with multiplier 2 on a 2–6 base gives these
  ranges with a trapezoidal, not uniform, distribution; pin the
  distribution, not just the endpoints, before implementing]`.
- **Silk Touch** → the nether_gold_ore block item itself. Smelted
  (§1.3) that is a guaranteed full ingot, which **beats Fortune III**
  (mean 7 nuggets ≈ 0.78 ingot). Exact inversion of gold_ore, where
  Fortune III (≈2.2 raw) beats Silk+smelt (1 ingot). Any shared
  "ore enchantment" code must keep both formulas as per-ore data;
  a single generic ore-loot function will get one of the two wrong.
- **Mining XP: 0** `[verify]` — consistent with gold/iron/copper ore;
  XP is deferred to smelting. (Nether quartz ore is the Nether ore
  that *does* drop mining XP; do not copy its row.)
- Explosion destruction drops the nugget loot subject to JE explosion
  drop-decay (1/power per block), no tool-tier gate `[verify, same
  caveat as gold_ore §1.2]`. In practice: ghast/bed/TNT mining of
  nether gold is a real JE technique precisely because the loot
  survives explosions.
- Piston: normal push/pull — note the interaction with §1.4: pushing
  the block does **not** anger piglins, only player-breaking does
  `[verify]`. Fire/lava: block unburned; dropped nuggets burn like
  any non-netherite item.

### 1.3 Smelting and the gold chain

- Nether gold ore smelts (furnace 200 ticks, blast furnace 100) into
  **1 gold ingot + 1.0 XP** `[verify XP; same value as gold ore/raw
  gold in gold_ore.md §1.3]`. Nuggets do not smelt.
- Chain visibility (all missing in ZaCraftntion today): gold nugget →
  ingot (9), ingot → nuggets (9), golden carrot (8 nuggets + carrot),
  glistering melon slice, clock, powered rail (6 ingots), golden
  tools/armour, netherite ingot (4 gold ingots + 4 scrap). Piglin
  bartering consumes gold **ingots**, not nuggets/ore — but piglins
  pick up and inspect dropped nuggets/ore (`piglin_loved`, §1.4).

### 1.4 Piglin anger (`guarded_by_piglins`) — the signature behaviour

- When a player **breaks** nether gold ore (also gold ore variants,
  gold block, gilded blackstone, and opens/loots guarded containers),
  piglins within **16 blocks** `[verify radius and whether line of
  sight is required]` become hostile to that player — **even if the
  player wears gold armour**, which normally pacifies them. This is
  the block's defining gameplay: the Nether's easiest gold is guarded
  by its inhabitants, so mining it in a crimson forest / bastion area
  is a fight-or-flee decision.
- Anger is per-player targeted aggro with a duration, spreads to
  nearby piglins, and piglin brutes are always hostile regardless
  `[verify durations/spread radius against piglin AI data when
  piglins are designed — do not bake numbers here]`.
- Dropped nether_gold_ore / gold nugget items are `piglin_loved`:
  piglins pick them up and inspect them (and a piglin holding gold
  is distracted from attacking `[verify]`). Bartering proper needs a
  thrown gold ingot.
- Non-player destruction (explosion, piston move, falling) does not
  trigger guarded anger `[verify]` — the trigger is the player's
  break action, which has an architectural consequence (§5, B3): the
  break path must emit an attributed event, not just mutate the world.

### 1.5 Natural generation (Nether only)

- Host: **netherrack only** — veins replace netherrack, so the ore is
  common in nether wastes / crimson / warped / soul sand valley
  netherrack and scarce where the terrain is basalt/blackstone
  (basalt deltas) `[verify biome list]`.
- Feature (`ore_gold_nether`) `[verify all parameters against Mojang
  configured-feature data before implementing]`: **10 attempts per
  chunk, vein size 10, uniform height y 10..117**, no air-exposure
  ("buried") discard — exposed veins on cave/cliff faces are normal
  and visible, unlike overworld gold's 50% buried rule.
- Yield intuition: 10×10 with host/air rejection lands well under
  100 blocks/chunk placed; combined with mean-4 nuggets the Nether
  is nugget-rich but ingot-poor per block, matching §1.2 economics.
  `[verify by counting generated JE chunks if yield parity is wanted]`
- No deepslate-style variant: one block, one host, whole height range.
  Nether height itself is 0..255 with a bedrock ceiling at ~128 and
  buildable roof above; generation band 10..117 sits under the ceiling.

### 1.6 Interactions summary

- No gravity, random tick, fluid, or redstone behaviour; opaque
  conductor like stone. Water cannot be placed in the Nether (evaporates)
  — dimension rule, not block rule, recorded so nobody implements it
  per-block.
- Note block below → bass drum (shared note-block system).

## 2. ZaCraftntion today

| Aspect | State in code |
|---|---|
| Registry | **Absent.** No `zc:nether_gold_ore` anywhere in `crates/` (grep: only `docs/blocks/BLOCK-LIST.md:70`). Registry is at 204 states (`BUILTIN_COUNT`, `builtin.rs:11`), append-only, so the row is +1 state whenever allocated — this report claims no id. |
| Ore props arm (trap) | `apply_minecraft_props` matches `"zc:coal_ore" \| "zc:iron_ore" \| "zc:gold_ore" \| "zc:diamond_ore"` (`builtin.rs:1283`) with fallthroughs: tier `_ => Iron`, drop `_ => "zc:diamond"`, map colour hardcoded 11. **Adding nether_gold_ore to that arm naively yields iron-tier gating, diamond drops, and stone map colour — three wrong values from one line.** It needs its own arm (tier Wood, drop nugget, map colour 35 `[verify]`) or the per-ore table gold_ore.md step 2 already recommends. |
| Items | No `gold_nugget`, no `gold_ingot` (only `zc:raw_gold` material, `zc-items/src/lib.rs:170`, and golden tools at wood tier). Nugget = +1 material item; block item = +1. Crafting 9⇄1 needs the ingot item from the furnace/gold-chain wave. |
| Mining/loot machinery | Ready for the base roll: `can_harvest` (tag + tier), `break_ticks` (30/100 factor) reproduce §1.2 times exactly as they do for gold_ore; `resolve_loot` (`zc-items/src/lib.rs:410`) returns `Vec<(ItemId, u8)>` with caller `next_bounded` RNG — gravel (1/10 flint) and oak leaves already roll counted loot, so `2 + next_bounded(5)` nuggets is a small match arm or, preferably, loot-table data. But the schema fallthrough (`props.drop × 1`, `lib.rs:446`) cannot express a count range: drop key alone is insufficient, the count distribution must live somewhere (loot descriptor, §4 step 1). |
| Enchantments | None (no Fortune/Silk context, no enchantment data on `ItemStack`) — same shared gap as gold_ore §2. Both §1.2 enchantment paths impossible today. |
| Furnace / XP | None. `fuel_ticks` data exists with no consumer; no smelting recipes, no `gold_ingot`, no XP orbs/levels. Silk+smelt path and smelting XP have no sink. |
| Dimension / Nether | **No dimension concept at all.** Grep for dimension/nether/portal in `crates/` finds only `ToolTier::Netherite` and wgpu types. One world, Y −64..191, five overworld biomes (Ocean/Plains/Forest/Desert/RockyHills, `zc-terrain/src/config.rs:10`), no netherrack block, no portal, no coordinate scaling, save format has no dimension field. Generation (§1.5) has literally nowhere to run. |
| Piglins / entities | `EntityKind` = Pig, Zombie, Villager, ItemDrop, FallingBlock (`zc-entities/src/types.rs:36`). No piglin, no neutral-mob aggro model (zombie is always-hostile chase; pig/villager flee), no gold-armour pacification, no bartering, no item pickup/inspect AI. §1.4 is entirely unbuilt. |
| Tags | No tag system: `guarded_by_piglins`, `piglin_loved`, `gold_ores` have no representation; block/item properties are struct fields + key matches. Each tag consumer so far would be a hardcoded key list unless a tag registry lands. |
| Break events | Mining completes in the viewer/sim path and spawns loot; there is no attributed "player X broke block B at P" event bus for AI to consume. Guarded anger (§1.4) needs exactly that, with actor identity (multiplayer-shaped even if single-player today). |
| Texture | `nether_gold_ore.png` present in both Faithful reference clones (`~/workspace/faithful-ref/f32|f64/.../block/`), not bundled. Tiles at 76 (`BUILTIN_TILE_COUNT`, `zc-meshing/src/tiles.rs:9`); +1 tile, opaque cube, no tint. Atlas headroom is the atlas-growth programme's problem, not this block's. |
| Explosion loot | Blast 3 < 100 → TNT destroys it; destroyed blocks drop nothing (no explosion loot path). MC: nuggets × 1/power decay. Shared gap, but unusually visible here because explosion-mining is a standard Nether technique (§1.2). |
| Tests | Nothing to pin yet; gold_ore.md already notes no test pins gold tier/break ticks — add both ores' tables together (§4). |

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = wrong in
specific systems, L = metadata/future systems. "Shared" = program-wide
system this block merely consumes.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Existence (state/tile/item) | 1 state, Faithful texture, block item | absent entirely | **H** |
| 2 | Harvest gate | any pickaxe (wood tier), golden pickaxe works | n/a; naive ore-arm clone gives iron tier (wrong) | **H** (trap) |
| 3 | Drop | 2–6 gold nuggets uniform | no nugget item; schema drop is ×1 only | **H** |
| 4 | Piglin anger on break | guarded, 16-block aggro, gold armour no protection | no piglins, no tags, no break events | **H** (shared, signature) |
| 5 | Generation | Nether, netherrack host, 10/chunk size-10 veins y 10..117, exposed OK | no dimension, no netherrack, no Nether terrain | **H** (shared) |
| 6 | Fortune | range widens 2–8/2–10/2–12 `[verify distribution]` | no enchantments | **H** (shared) |
| 7 | Silk Touch + smelt | ore block → 1 ingot + 1.0 XP, beats Fortune III | no silk, no furnace, no ingot, no XP | **H** (shared) |
| 8 | Nugget economy | 9⇄1 ingot crafting, golden carrot etc. | no nugget/ingot items or recipes | M (shared) |
| 9 | Piglin loved item | piglins pick up/inspect ore + nuggets | no piglin, no pickup AI | M (shared) |
| 10 | Explosion loot | nuggets × 1/power decay, no tier gate | destroyed, drops nothing | M (shared) |
| 11 | Map colour / sound | netherrack colour 35 `[verify]`, nether-ore/netherrack sound `[verify]` | no row; `SoundGroup` has no nether variant (`zc-registry/src/lib.rs:200`) | L |
| 12 | Tags | gold_ores / guarded_by_piglins / piglin_loved | no tag system | L (but #4/#9 need it) |
| 13 | Note-block bass drum | yes | no note block | L |
| 14 | Hardness/blast/shape/opacity | 3 / 3 / full cube / opaque | trivially exact when row lands (data-verified) | — |
| 15 | Mining XP 0 | 0 `[verify]` | no XP system (accidentally right) | — |

## 4. Parity plan

Dependency order. Step 1 is this block's own work and can land any
time; steps 2–5 are shared systems in the order they unlock survival
meaning. Do not build nether-gold-only versions of any of them.

### Step 1 — row + nugget loot (registry/items/meshing, small)

Append 1 state `zc:nether_gold_ore` (opaque cube, hardness 3,
pickaxe), 1 tile (bundle Faithful 32/64 `nether_gold_ore.png` with
the usual credit hygiene), block item + `zc:gold_nugget` material
item. Props in its **own arm** — blast 3, `requires_correct_tool`,
`tool_tier = Wood`, map colour 35 `[verify]`, sound Stone until the
nether sound question (§1.1) is resolved — or, better, land the
per-ore props table gold_ore.md step 2 recommends and make this its
fifth row, deleting the `_ => Iron / _ => diamond` fallthrough trap
for every future ore (nether quartz, emerald, redstone, lapis all
queue behind it). Loot: count distribution as data. Minimal honest
shape: a loot descriptor on the ore row (base item, count range,
fortune mode: `WidenRange` here vs `OreMultiplier` for gold_ore,
silk-self flag, mine-XP range) consumed by `resolve_loot`'s
enchantment context when it lands; until then a match arm
`2 + next_bounded(5)` with a comment pointing at the descriptor
design is acceptable but must not become the pattern for the next
five ores. Creative-inventory visibility like other ores. This step
alone = correct block, correct mining, correct unenchanted loot,
obtainable only via creative/give — say so in the wave report, do
not imply survival obtainability.

### Step 2 — gold chain items + crafting (items, small, shared)

`zc:gold_ingot` material; recipes 9 nuggets → ingot, 1 ingot →
9 nuggets (shapeless, no table needed for nugget→ingot? JE: both
shapeless `[verify]`). Unlocks §1.3 economics minus furnace. Golden
carrot/clock/rails wait for their own blocks/items.

### Step 3 — enchantment context + furnace + XP (shared, gold_ore.md steps 3–5)

Exactly the shared stack gold_ore already specified: loot context
(fortune level, silk, explosion power), stack enchantment data,
furnace + smelting table (`nether_gold_ore → gold_ingot`, 200 ticks,
1.0 XP `[verify]`), fractional-XP accumulator. This block's rows:
fortune = widen-range formula (§1.2, distribution pinned from loot
data first), silk = self, mine XP = 0 (pin with a test; nether quartz
must not leak its XP row here), explosion = nugget loot × 1/power.
Sequencing vs gold_ore is identical; whichever ore lands second is
pure data.

### Step 4 — the Nether (shared, program-scale; this block is a row in it)

Dimension identity in world/save/replay (dimension id on chunks,
per-dimension height — Nether 0..255 vs our −64..191), netherrack +
Nether terrain/biomes, portal block + travel + 8:1 coordinate
scaling, lava oceans, no-water rule, ambient rules. Only then does
§1.5 generation become a feature row: host = netherrack, 10
attempts/chunk, size 10, uniform y 10..117, no buried discard
`[verify params]` — expressible in the ore-batch machinery
gold_ore.md step 1 designs (attempts/size/distribution/buried/biome
gate/host map), with a dimension gate added to the batch row.
**Nothing in step 4 should be built for this block**; it is listed so
the dependency is explicit and `--` is not promised early.

### Step 5 — piglins + guarded aggro (entities + tags + break events, shared)

Three pieces, in order: (a) a tag registry (block/item tag sets as
data; `guarded_by_piglins`, `piglin_loved`, `gold_ores` are rows,
consumed by AI/loot instead of key matches); (b) attributed break
events from the sim/viewer mining path (actor, position, block key)
delivered to entities — design multiplayer-shaped, deterministic,
replay-safe; (c) piglin mob: neutral-until-provoked AI, gold-armour
pacification with the guarded-break exception (§1.4), anger
duration/spread, item pickup/inspect, bartering (ingot in, loot
table out), zombification in overworld `[verify scope]`. This block
contributes only its two tag rows; every other guarded block
(gold block, gilded blackstone, containers) rides the same plumbing.

### Tests (exact assertions)

Registry/items (step 1): props 3/3, tier Wood, requires tool, drop
nugget, map colour as resolved; `can_harvest` true for wooden and
golden pickaxe (the anti-gold_ore assertion), false hand/axe;
`break_ticks` 300/150/75/25/15/12 hand/wood/stone/gold/iron/diamond;
loot over seeded RNG: counts only in 2..=6, endpoints reachable,
mean ≈4 over a fixed large sample or exact sequence for a fixed
seed; nothing below pickaxe. Step 2: 9⇄1 recipes round-trip.
Step 3: fortune ranges/distribution per pinned loot data, silk →
ore item, smelt → ingot + XP, mining XP exactly 0, explosion decay.
Step 4 (when Nether exists): fixed-seed histogram — veins only in
netherrack, y within 10..117, exposed veins present (no buried
discard), per-chunk yield in agreed band, determinism. Step 5:
breaking the ore with a piglin in radius aggros it despite gold
armour; explosion/piston destruction does not; dropped nuggets are
picked up. Determinism/replay: loot RNG from caller seed, break
events in the recorded stream.

## 5. Architecture blockers

### B1. No dimension system — the real blocker

One world, one height range, one biome set, save/replay with no
dimension field. The Nether is not a biome: it needs dimension-scoped
chunk storage, its own terrain generator and height profile, portal
travel with coordinate scaling, and per-dimension rules (water,
respawn, mob spawning). That is a program phase, not a block wave.
Until it lands, nether_gold_ore parity caps at "correct row + loot,
creative-only", and `--` is unreachable regardless of row quality —
a player in normal play can never encounter the block. Same verdict
shape as gold_ore's deepslate/badlands gating, one level larger.

### B2. Ore props/loot fallthrough traps (small, fix before adding rows)

`builtin.rs:1283` arm defaults tier Iron + drop diamond + map 11 for
any key added to it; `resolve_loot` schema fallthrough is drop ×1
with no count range, fortune mode, silk, or XP fields. Both were
fine for four overworld ores and both silently corrupt this block.
Fix as data tables (per-ore props row, loot descriptor) in step 1 —
the next ores (nether quartz: XP-dropping, fortune-multiplier;
emerald; redstone: count range + XP; lapis: count range) each break
a different assumption of the current shape, so the table pays for
itself immediately.

### B3. No tags, no attributed break events, no neutral-mob AI

Guarded anger needs all three (§4 step 5). The break-event piece is
the subtle one: today breaking is a viewer/sim mutation + loot spawn;
piglin aggro, statistics, advancements, and replay all want an
attributed, deterministic event. Design it once, generally
(actor/pos/block/tool), not as a piglin callback hacked into mining.
Neutral-mob AI (provoked state, per-player anger, pacification rules)
is likewise a new AI class next to always-hostile zombie and fleeing
passives; piglin is its first consumer, enderman/wolf/iron golem
follow.

### Non-blockers checked

State/tile/item allocation (+1/+1/+2, append-only, no id claimed
here), texture (Faithful tile in both reference clones), mining math
(exact today, incl. golden-pickaxe-harvests case once tier = Wood),
counted-loot plumbing (`Vec<(ItemId, u8)>` + caller RNG already
rolls gravel/leaves), item-drop entities, save key stability
(`zc:nether_gold_ore` once allocated). Atlas headroom (76 tiles) is
the standing atlas-growth programme, not specific to this block.

## 6. Open questions for owner

1. **Land the row before the Nether?** Step 1 (+2) makes a correct,
   creative-obtainable block with exact loot now, waiting on its
   dimension — or hold the whole block until the Nether phase so
   nothing ships unobtainable in survival? Recommendation: land
   step 1 with the next ore wave (it forces the B2 table fixes while
   they are cheap), report it as creative-only, no `--`.
2. **`--` scope**: confirm `--` waits for generation + piglin anger
   (i.e. the Nether phase), not just row/loot correctness.
   Recommendation: yes — the block's identity *is* "guarded gold in
   the Nether"; without both, a player can absolutely tell.
3. **Verify list ownership**: fortune distribution, generation
   parameters (10/size-10/y10..117), piglin radius 16 + LOS, map
   colour 35, sound group, smelting XP 1.0, mining XP 0 — pull from
   Mojang data generator / loot + configured-feature data when the
   relevant step starts, or accept Wiki values? Recommendation:
   Mojang data for loot/generation (they are data files), Wiki for
   piglin behaviour (AI code, no data file).
4. **Nether phase timing** (program question this block exposes):
   dimension system is prerequisite for ~100 BLOCK-LIST entries
   (netherrack, quartz, basalt, blackstone, crimson/warped, soul
   blocks, ancient debris…). Schedule it as its own phase after the
   overworld basics, or interleave? No recommendation — owner's
   roadmap call; this analysis only records that nether_gold_ore
   cannot finish before it.

## 7. Size estimate

Block-specific: step 1 S (1 state/tile, 2 items, own props arm or
ore-table row, loot roll, tests), step 2 S (ingot + 2 recipes,
shared with gold chain). Shared prerequisites: enchantments L,
furnace M–L, XP M (all already scoped in gold_ore.md), tags +
break events + neutral AI + piglin L, **Nether dimension XL**
(program phase). Row/loot parity is an afternoon; survival parity
is gated on the largest unbuilt system in the game. Report it that
way — studied, row-ready, dimension-blocked.
