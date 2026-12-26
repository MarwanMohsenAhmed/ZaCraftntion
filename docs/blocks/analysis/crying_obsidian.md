# crying_obsidian — deep analysis and exact-parity plan

Status: studied; state 830 landed concurrently in the parent wave
(uncommitted at analysis time), audited here.
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki "Crying
Obsidian" (accessed 2026-12-26), and the current ZaCraftntion code
cited inline.

## 0. Verdict in one paragraph

Crying obsidian is obsidian plus light 10, purple dripping
particles, and exactly one consumer: the respawn anchor recipe
(6 crying obsidian + 3 glowstone). The landed row is nearly exact —
state 830, hardness 50, blast 1200, diamond-tier pickaxe gate,
emission 10 via `emissive_cube`, map 29, Faithful tile 356 in both
packs, stack-64 block item — with **one data bug: no
`PushReaction::Block`**, so pistons can push/pull it where current
Java cannot (it was movable in early 1.16 snapshots; do not clone
that). Everything else is absent consumer/source systems: no
respawn anchor, no dripping particles (no particle engine), no
ruined portals, bastions, or piglin bartering, so survival-unobtainable
today. Allocation to finish the row: **0 new states, 0 tiles,
0 items**; the anchor is its own 5-state block.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:crying_obsidian`, block + item, stack 64 | data (block 917, item 1385 in 26.1) |
| Block states | 1 (no properties) | data (`states: []`, min=max=21820 in 26.1; 21618 in 1.21.11) |
| Hardness | 50 | data + Wiki |
| Blast resistance | 1,200 | data (`resistance`) + Wiki |
| Luminous | **light level 10**, does not melt snow/ice | data (`emitLight: 10`) + Wiki |
| Light filtering | `filterLight = 15`, fully opaque | data |
| Collision / shape | full cube (`boundingBox: block`) | data |
| Tool | pickaxe, **diamond tier or better** | Wiki + data `harvestTools` = {diamond, netherite} only |
| Drops | itself, only with diamond/netherite pickaxe; otherwise nothing | data (`drops: [crying_obsidian]`) + Wiki |
| Flammable | no | Wiki |
| Map color | 29 COLOR_BLACK [verify] | assumed same as obsidian |
| Note-block instrument | Bass Drum [verify] | obsidian family |
| Sound type | `stone` [verify dedicated group] | Wiki |
| Push reaction | **BLOCK: pistons cannot push or pull it** | Wiki (current Java) |
| Tags | `dragon_immune` (dragon cannot destroy), `mineable/pickaxe`, `needs_diamond_tool` [verify wither] | Wiki |
| Renewable | yes, only via piglin bartering | Wiki |

Breaking times identical to obsidian: diamond pickaxe 188 ticks
(9.4 s) harvestable; hand 5000 ticks no drop; iron/gold no drop.

### 1.2 Identity behaviour: dripping particles

Placed crying obsidian occasionally emits purple dripping particles
from its faces ("crying"). Purely visual: the drips do not fill
cauldrons, melt ice, or interact with blocks below. Exact spawn
rate/positions are client `animateTick` behaviour [verify constants
against decompiled]; there is no block-state or scheduled-tick
component.

### 1.3 Obtaining (no crafting, no conversion)

- **Ruined portals**: each obsidian block in the frame has a 15%
  chance (Java; Bedrock 20% is the clone trap) to generate as
  crying obsidian instead. Both dimensions.
- **Bastion remnant chests**: e.g. hoglin stable chest 1–5 at
  22.8% [verify per-chest tables].
- **Piglin bartering**: ~8.53% per gold ingot in current Java
  (40/469 after dried ghast joined the table in 1.21.6; 40/459 =
  8.71% before), yielding 1–3 blocks. The only renewable source.
- Explicit negatives: plain obsidian cannot be converted into it;
  water/lava contact never produces it; it does **not** substitute
  for obsidian in a nether portal frame (frame will not light) and
  end crystals cannot be placed on it (obsidian/bedrock only).

### 1.4 Use: respawn anchor

Sole crafting use: 6 crying obsidian (top + bottom rows) + 3
glowstone blocks (middle row) → 1 respawn anchor, crafting table.
The anchor itself (absent here) has `charges` 0–4 states, emission
0/3/7/11/15 by charge, hardness/blast 50/1200, diamond gate,
piston-immovable, charged with glowstone blocks, sets respawn in
the Nether only and explodes (bed-like) if used/set in the
Overworld or End. That is a separate block analysis; crying
obsidian's part is only being its ingredient. Advancement "Who is
Cutting Onions?" on first obtaining [consumer].

## 2. Current ZaCraftntion behaviour

- `crates/zc-registry/src/builtin.rs`: state **830**
  `emissive_cube("zc:crying_obsidian", 50.0, 10)` — opacity 15,
  emission 10, full cube, pickaxe tool. Props arm: blast 1200,
  map 29, `SoundGroup::Stone`, `ToolTier::Diamond`,
  `requires_correct_tool = true`. **No `p.push` assignment**, so it
  defaults to `PushReaction::Normal` — pistons move it, unlike
  `zc:obsidian` whose arm sets `PushReaction::Block`.
- `crates/zc-meshing/src/tiles.rs`: tile **356** on all faces;
  Faithful `crying_obsidian.png` present in both 32x and 64x packs
  (verified on disk), registered in `resource_pack.rs` + pack.toml.
- `crates/zc-items/src/lib.rs`: `block_item` row exists (stack 64,
  self-drop via schema default). No recipe mentions it; no
  respawn anchor block/item/recipe anywhere in the tree
  (`respawn_anchor` only in BLOCK-LIST, unmarked).
- No particle engine exists, so no dripping. No piglins, bartering,
  ruined portals, bastions, or Nether dimension, so no survival
  source. No dragon/wither immunity tag set (shared gap with
  obsidian; must be explicit, never blast-derived).
- Zero tests name crying obsidian.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | Piston-movable (`push` defaults Normal) vs Java BLOCK | H (identity-adjacent, obsidian-family rule) | XS: one props line + piston test mirroring obsidian's |
| 2 | No respawn anchor (5 charge states, glowstone charging, Nether respawn, wrong-dimension explosion) — the block's only use | H | L: own wave; needs dimensions + player respawn-point save section (shared with beds) + use-on-block seam |
| 3 | No dripping particles | M (visual identity) | M: particle engine, shared with dripstone/lava drips; constants [verify] |
| 4 | No survival source (ruined portal 15% frame substitution, bastion loot, piglin bartering 40/469 → 1–3) | M | L: structures + piglin AI/barter table; do not fake with ore scatter or a crafting recipe |
| 5 | No `dragon_immune` tag data (shared with obsidian/bedrock family) | L until dragon exists | S: explicit tag set in props when boss wave lands |
| 6 | Map 29 / stone sound / bass-drum instrument unverified; no `instrument` field (shared) | L | XS pins once verified |
| 7 | Zero pin tests | L | XS |

## 4. Plan (dependency order)

1. **XS data pass** (`zc-registry`): add `p.push =
   PushReaction::Block` to the crying obsidian arm; pin tests for
   hardness/blast/emission 10/diamond gate/push, plus a piston
   push+pull refusal test cloned from obsidian's.
2. **Respawn anchor wave** (own analysis first): 5 charge states,
   recipe 6 crying + 3 glowstone (both ingredients already exist,
   so the recipe lands with the block), glowstone-charge use action
   on the shared use-on-block seam, respawn-point persistence in
   save player section (joint with beds), wrong-dimension
   explosion. Until dimensions exist, decide explicitly whether an
   inert anchor row is acceptable or held — recommendation: hold,
   same rule as dispenser/chest inert rows.
3. **Particle engine**: crying drips as one emitter kind alongside
   dripstone water/lava drips; verify rate/offset constants from
   decompiled `animateTick`, do not invent.
4. **Sources with their systems**: ruined-portal frame substitution
   (15% Java) in the structures wave, bastion chest loot tables,
   piglin bartering table with the current 40/469 weight — each
   pinned above so the numbers are not re-derived wrong.
5. **Tags**: `dragon_immune` explicit set when the dragon/wither
   wave lands; never derive immunity from blast resistance
   (enchanting table counterexample, per obsidian analysis).

## 5. Owner questions

- `--` criteria: recommended after the XS push fix + pin tests
  (row-complete), not held for anchor/particles/sources — or held
  until the anchor recipe gives it a survival use?
- Respawn anchor timing: land inert row + recipe early (creative
  parity) or hold for dimensions/respawn systems?
- Particle engine priority vs other visual-identity work
  (custom models for candle/lever class)?
