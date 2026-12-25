# suspicious_gravel — deep analysis and exact-parity plan

Status: studied, not implemented. Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 `blocks.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Suspicious Gravel"
(accessed 2026-12-25), `docs/blocks/analysis/gravel.md` (falling/loot
precedent), `docs/blocks/analysis/oak_leaves.md` (format), and the current
ZaCraftntion code cited inline. Sibling `suspicious_sand` shares every
mechanic below except loot tables, generation sites, and the conversion
target (sand); design once, instantiate twice.

## 0. Verdict in one paragraph

The block does not exist in ZaCraftntion at all — no state, item, tile, or
mention in code — and it is the first block whose identity is not in its
state: a naturally generated suspicious gravel carries a hidden loot table
(and seed) in a **block entity**, and a player-placed one carries nothing.
The static row is trivial (4 `dusted` states, hardness/blast 0.25, shovel,
gravity, drops nothing, no flint ever), but parity needs four systems we do
not have: per-cell block-entity storage (world + save), a brush item with a
held use-on-block interaction, structure generation that assigns loot
(cold ocean ruins, trail ruins), and ~40 loot items that mostly do not
exist yet. Two existing systems are actively wrong for it and would
silently produce non-Minecraft behaviour if the row were added naively:
falling blocks land as blocks in our engine (suspicious gravel must
**always break on landing, dropping nothing**), and `is_falling_block` is
a hardcoded sand/gravel pair, so a new gravity block would not even
schedule its fall.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:suspicious_gravel`, block + item, stack 64, added 1.20 | Wiki |
| Hardness | **0.25** (gravel is 0.6 — much softer) | data + Wiki |
| Blast resistance | **0.25** (gravel 0.6) | data + Wiki |
| Luminous / light filtering | emission 0, `filterLight = 15`, opaque full cube | data |
| Collision / shape | full cube | data `boundingBox: block` |
| Waterloggable | no | data states (only `dusted`) |
| Flammable | no; does not catch fire from lava | Wiki |
| Map color | 11 STONE (same as gravel) | Wiki |
| Note-block instrument | snare drum (same as gravel/sand) | Wiki |
| Sound group | gravel [verify — Wiki infobox omits; block uses `SoundType.GRAVEL` in JE data] | — |
| Push reaction | **DESTROY**: breaks immediately when pushed by a piston; cannot be pulled by sticky piston, slime, or honey; loot destroyed | Wiki |
| Gravity | yes, but fragile: breaks on landing from any height (1.4) | Wiki |
| Renewable | no | Wiki |
| Tags | `mineable/shovel`; no dedicated suspicious-block tag known [verify] | data `material` |

### 1.2 Block states — 4

`dusted` 0–3 (data: state ids 125–128 in 26.1, default 125 = `dusted=0`).
`dusted` is purely the brushing-progress visual: each stage swaps the
texture on **all six faces** (`suspicious_gravel_0..3`; all four Faithful
tiles verified present unbundled in `~/workspace/faithful-ref/f32|f64`).
It has no effect on hardness, drops, light, or collision. A freshly
generated or placed block is `dusted=0`; brushing raises it (1.3),
abandoning a half-brushed block lets it decay back to 0 stage by stage.

### 1.3 Brushing (the archaeology interaction)

- Tool: **brush** item (durability 64; recipe feather over copper ingot
  over stick, vertical column). Hold use on the block; brushing only works
  while continuously targeting it.
- Total excavation time **96 game ticks (4.8 s)**, split per stage
  6+20+30+40 ticks by the Wiki's accounting (exact tick boundaries at
  which `dusted` increments [verify against Mojang behaviour — the split
  implies stages advance at cumulative 6/26/56 ticks and extraction at 96,
  which is not the naive 24-tick quarters a clone would implement]).
- If the block was **naturally generated**, its loot item gradually emerges
  from the face the player **started** brushing (the hit direction is
  stored in the block entity); at 96 ticks the item pops out as a dropped
  item and the block **converts to ordinary gravel** (`minecraft:gravel`,
  which then obeys normal gravel rules, including falling if unsupported).
- If the block was **placed by a player** (creative, commands, or the
  600-tick fall item of 1.4), it has no loot table: brushing still runs the
  full 96 ticks, produces nothing, and still converts it to gravel.
- Stopping early: the block holds its `dusted` stage for a few seconds,
  then returns toward 0 one stage at a time; loot is **not** lost by
  stopping (exact hold/decay schedule [verify]).
- Brush durability cost is 1 per completed excavation [verify whether
  charged on completion only or also on abandoned brushing].
- Brushing works underwater (cold ocean ruins are submerged) and from any
  face, including top/bottom.
- Each block yields **exactly one item stack, once**; it never regenerates
  (after conversion it is plain gravel).

### 1.4 Breaking, falling, piston, explosion — loot destruction

Suspicious gravel **drops nothing when destroyed, by any means**, and the
buried loot is permanently lost:

- **Mining**: shovel is the efficient tool but no tool is required and
  nothing drops — not the block, not gravel, and **never flint** (the
  gravel 10%-flint table does not apply). Silk Touch and Fortune change
  nothing; it is unobtainable by mining. Breaking times: hand 0.4 s
  (8 ticks), wooden shovel 0.2 (4), stone/copper/iron 0.1 (2),
  diamond/netherite/golden 0.05 (1 tick, effectively instant). These match
  the standard formula with hardness 0.25 and *no* correct-tool
  requirement (factor 30, not 100) — see the trap in §3.
- **Falling**: unsupported, it converts to a falling-block entity like
  gravel, but on landing it **always breaks** — it never places as a block,
  even onto a full supporting cube, and drops nothing; loot destroyed.
  Sole exception (JE): if it falls for **more than 600 ticks (30 s)** —
  upward bubble column, stacked cobwebs — it drops as a suspicious gravel
  **item**, without its loot. This is the only survival obtain path.
- **Piston**: push reaction DESTROY (1.1) — a push breaks it in place with
  no drop; sticky pull, slime, and honey cannot move it. Loot destroyed.
- **Explosion**: blast resistance 0.25; destroyed blocks drop nothing and
  loot is lost (explosion drop-decay is moot — there is no drop).
- **Fluids**: falls through water; brushing underwater is intended play.
  Falling into lava burns the entity like other falling blocks [verify].

### 1.5 Loot tables (structure-assigned, one roll of one item)

The table is chosen by the generating structure and stored in the block
entity at generation; the item itself is rolled from the stored seed when
brushing starts/completes [verify roll timing]. Three tables feed this
block:

**Cold ocean ruins** (`archaeology/ocean_ruin_cold`, total weight 15):
coal 2, emerald 2, wheat 2, wooden hoe 2, gold nugget 2, blade pottery
sherd 1, explorer sherd 1, mourner sherd 1, plenty sherd 1, iron axe 1.

**Trail ruins common** (`archaeology/trail_ruins_common`, total weight 45):
weight 2 each — blue dye, brick, brown candle, clay, emerald, green
candle, light blue dye, orange dye, purple candle, red candle, wheat,
white dye, wooden hoe, yellow dye; weight 1 each — beetroot seeds, blue /
light blue / magenta / pink / purple / red stained glass panes, coal, dead
bush, flower pot, lead, oak hanging sign, spruce hanging sign, string,
wheat seeds, gold nugget.

**Trail ruins rare** (`archaeology/trail_ruins_rare`, total weight 12,
weight 1 each): burn, danger, friend, heart, heartbreak, howl, sheaf
pottery sherds; host, raiser, shaper, wayfinder armor trim smithing
templates; music disc Relic. (Suspicious blocks are the only source of
pottery sherds and of these four trims; Relic is exclusive to this table.)

Which trail-ruins blocks are common vs rare is decided by the structure
piece that placed them, not by a per-block coin flip [verify the
common:rare proportion and placement rule before generating].

### 1.6 Generation

- **Cold ocean ruins**: normal/cold/frozen ocean and deep variants,
  sometimes on adjacent beach; suspicious gravel scattered in the ruin
  floor and surrounding seabed gravel.
- **Trail ruins**: buried in taiga / old-growth / jungle biomes; some of
  the gravel in the structure is replaced with suspicious gravel (common
  and rare pools per piece).
- Never in desert pyramids/wells or warm ocean ruins — those are
  suspicious **sand**. No other natural source; not craftable, not traded,
  not in chest loot.

## 2. ZaCraftntion today

- **Absent entirely.** No state/item/tile; `grep suspicious|brush|dusted`
  over `crates/` is empty. Registry is at 186 states, 67 tiles (atlas
  already grown past the old 64 cap). The four Faithful tiles exist in the
  reference clones, unbundled.
- **Gravel precedent** (`builtin.rs`): state 5, hardness 0.6, shovel,
  `gravity = true`, blast 0.6, map 11, `SoundGroup::Gravel`; loot in
  `zc-items::resolve_loot` is an exact-key arm `"zc:gravel"` → 10% flint
  else gravel. A distinct `zc:suspicious_gravel…` key cannot fall into the
  flint arm — safe — but the default arm drops `props.drop`, so the row
  must set `drop = None` explicitly or it will drop itself.
- **Gravity scheduling trap**: `zc-behavior::is_falling_block` is a
  hardcoded `SAND || GRAVEL` pair (known caveat since wave 2). Setting
  `props.gravity = true` on a new row changes nothing until scheduling
  reads the registry flag.
- **Falling entity is wrong for this block**: `zc-entities` falling blocks
  land as a block in a replaceable cell (`FallingLanded`) or break into
  their own item on a non-supporting occupant (`FallingBroke`, viewer
  drops `item_by_key(def.key)`, no loot roll). Suspicious gravel must
  break with **no item on every landing**, including onto solid ground.
  Naively reusing the path would let players relocate loot blocks by
  dropping them one block — exactly what Minecraft forbids. (If the item
  row were missing, `FallingBroke` would drop nothing by accident, but
  `FallingLanded` would still place the block — wrong for the wrong
  reason.)
- **Piston**: push reaction is schema data (`PushReaction::Destroy`
  exists, leaves use it; poppable blocks go to air with no drops), so the
  piston behaviour is one props field — provided sticky-pull classification
  also reads `props.push` and refuses Destroy blocks [verify in
  `zc-behavior` piston module at implementation time].
- **No brush, no ingredients**: no `zc:brush`, copper ingot, or feather
  item; no chicken/copper-ore source chain. No held use-on-block
  interaction system — the only precedent is the viewer's axe-strip
  right-click intercept (instant, not held/progressive, viewer-side not
  sim-side).
- **No block entities**: world sections store `u16` states only; there is
  no per-cell side-data map in `zc-world`, and `zc-save` v1 persists
  palette keys only. Nowhere to store loot table, seed, brush progress,
  decay cooldown, or hit direction. This is the same wall chest, furnace,
  sign, and decorated pot will hit.
- **No loot-table system**: loot is hardcoded match arms in
  `resolve_loot`; no weighted-table data, and most of the ~40 loot items
  (sherds, trims, Relic, dyes, candles, panes, hanging signs, lead,
  flower pot, dead bush, beetroot/wheat seeds, gold nugget, emerald,
  brick, clay…) do not exist as items. Existing from the tables: only coal, wooden hoe,
  and iron axe (verified against `zc-items` keys; even wheat and string
  are absent).
- **No structures**: terrain has 5 biomes, no ocean ruins, no trail ruins,
  no structure-placement or loot-assignment pass. Even a perfect block +
  brush would have no survival source and nothing to brush.
- **Creative inventory** filters states by key conventions (snowy/axis/
  leaves variants hidden); `dusted` 1–3 must be hidden the same way,
  `dusted=0` shown (Minecraft creative inventory includes the item).

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | Block row absent: 4 `dusted` states, 4 tiles, 1 item | small | registry/meshing/items |
| 2 | `is_falling_block` hardcoded pair — gravity flag not consumed | small, shared | behavior |
| 3 | Falling landing places block / drops item; must always break, no drop, loot lost; 600-tick item-drop exception unmodelled | medium | entities + viewer |
| 4 | No block-entity side data (loot table + seed + progress + direction) in world or save | **blocker** | world/save (arch.) |
| 5 | No brush item/recipe; feather + copper sources absent | medium | items (+ mobs/ores) |
| 6 | No held use-on-block interaction (96-tick progress, stage timing, decay, face tracking, item emergence) | **blocker** | sim + behavior + render |
| 7 | No weighted loot-table system; ~35 of ~40 loot items missing | medium | items |
| 8 | No cold ocean ruins / trail ruins generation or loot assignment | **blocker for `--`** | terrain/structures |
| 9 | Mining trap: `requires_correct_tool` must stay false or hand-breaking takes 100-factor time (1.25 s vs MC 0.4 s); `drop` must be `None` | small, easy to get wrong | registry/items |

## 4. Plan (dependency order)

1. **Registry-driven gravity** (`zc-behavior`): `is_falling_block` reads
   `props.gravity` via registry instead of the id pair. Shared fix; sand/
   gravel regression tests unchanged. (Also unblocks concrete powder,
   anvil, dragon egg later.)
2. **Fragile-fall flag**: schema bit (e.g. `props.breaks_on_land`) consumed
   by `zc-entities` falling tick: landing always emits break, never place;
   composition root drops nothing. Decide the >600-tick item-drop rule here
   (entity already tracks fall time? if not, add age) — implement or
   explicitly defer with owner sign-off (§6).
3. **Rows**: 4 states `zc:suspicious_gravel/dusted{n}` (keys encode props,
   leaves precedent), hardness 0.25, shovel, `requires_correct_tool =
   false`, blast 0.25, map 11, `SoundGroup::Gravel`, `gravity = true`,
   `push = Destroy`, `drop = None`, spawn-surface/sight-opaque as gravel.
   4 tiles `suspicious_gravel_0..3` from Faithful 32/64, per-state tile
   mapping in meshing; creative filter hides dusted 1–3. Item row
   `zc:suspicious_gravel` (block item, dusted=0) for creative/pick-block/
   600-tick drop. No ids claimed here — parent serialises allocation.
4. **Block-entity-lite decision** (§5.1) then implementation in
   `zc-world` (side map keyed by pos, cleared on cell overwrite) +
   `zc-save` v2 persistence. Minimum payload: loot table id (enum:
   none/cold-ocean/trail-common/trail-rare, extensible), seed u64, brush
   progress/cooldown, hit face. Deterministic: seed from structure
   generation RNG; loot roll via caller-seeded RNG at extraction.
5. **Brush + use interaction**: `zc:brush` item (durability 64; recipe
   feather/copper/stick once those items exist, creative-only until then —
   §6), held-use state in `zc-sim` (target pos + face + ticks), behavior
   module advancing `dusted` on the 6/26/56/96 schedule [pending verify],
   decay when released, completion = convert cell to `GRAVEL`, spawn loot
   item drop at the brushed face with outward pop, damage brush by 1.
   Item-emergence rendering (partially extruded item quad on the face) can
   lag the mechanics but `--` needs it visible.
6. **Loot tables as data** (`zc-items`): three weighted tables exactly as
   §1.5; missing loot items added as material rows in the same wave or
   stubbed with owner approval (§6) — a table entry pointing at a
   nonexistent item must fail a test, never silently yield nothing.
7. **Structures** (`zc-terrain` / future `zc-structures`): cold ocean
   ruins + trail ruins placement with per-piece loot assignment. Largest
   piece; until it lands the block is creative/command-only and cannot
   earn `--` under current practice.

Exact-assertion tests: hand/shovel mining ticks 8/4/2/1 and zero drops
incl. silk-touch context when it exists; no flint over seeded rolls;
unsupported → falls → breaks on solid ground, no item, cell empty;
piston push destroys, sticky pull refuses; brushing player-placed block
96 ticks → gravel + nothing; brushing loot-assigned block → exactly the
seeded table item + gravel; abandon at dusted=2 → decays to 0, loot
intact; dusted stage ticks at the verified boundaries; save/load preserves
loot table + seed; overwriting the cell clears side data.

## 5. Architecture blockers

### 5.1 Per-cell data: block entity vs state-encoded loot

The loot table could be encoded in extra states (4 tables incl. none ×
4 dusted = 16 states, seed derived from a pos hash) and skip block
entities entirely. That is cheap and deterministic, but: seed-from-pos
means the same coordinates always yield the same item across worlds/seeds
unless world seed is mixed in (doable), common/rare becomes visible in
state ids (datapack/debug leakage Minecraft does not have), and it does
not generalise — chest/furnace/sign/decorated-pot all need real side data
soon. Recommendation: build the side-map block-entity-lite now (step 4),
designed as the seed of the general system; suspicious sand/gravel are
its smallest possible first consumers. Owner decision (§6).

### 5.2 Held-use interaction ownership

Brushing is a 96-tick held interaction with progress, interruption, and
decay — the first of its kind (eating, bow draw, and shield will follow).
It belongs in `zc-sim` as interaction state with behavior owning the
block-side transitions, not as another viewer intercept like axe-strip.
Replay determinism: progress ticks are sim ticks, loot RNG caller-seeded.

## 6. Owner questions

1. Block-entity-lite now (recommended, §5.1) or state-encoded loot hack
   to ship the row sooner?
2. Brush recipe before feather (chicken) and copper (ore/smelting) exist:
   creative-only brush, or pull copper/feather items forward as stubs?
3. Loot items: add ~35 material rows (sherds/trims/Relic/dyes/…) with the
   tables, or defer tables until those item families have real uses
   (decorated pot, smithing, jukebox)?
4. Is `--` gated on both structures generating (cold ocean + trail ruins),
   or is brushable-in-creative with assigned loot enough for this block?
5. Implement the >600-tick falling item-drop exception, or defer as an
   obscure obtain path?
6. Verify list before implementation: dusted stage tick boundaries
   (6+20+30+40), abandon-decay schedule, brush durability charge timing,
   loot roll timing (generation vs first brush), trail common:rare
   placement rule, sound group, tag membership.

## 7. Uncertainty

Flagged inline with [verify]: exact stage-boundary ticks, decay schedule,
brush durability timing, loot-roll timing, common/rare proportion, sound
group, tags, lava-fall behaviour, wheat item existence in our registry.
Hardness/blast/states/drops/push/falling/loot weights/generation sites are
data- or Wiki-verified above. Nothing in §1.5 weights is estimated.
