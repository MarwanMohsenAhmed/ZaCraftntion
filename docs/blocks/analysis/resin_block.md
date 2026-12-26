# resin_block — deep analysis and exact-parity plan

Status: studied; row landed in the concurrent parent wave
(state 861, tile 389), but the row is a clone of its sibling
`resin_bricks` and gets the block's identity exactly wrong.
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11
`blocks.json` / `items.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Block of
Resin" / "Resin Clump" / "Creaking Heart" (accessed
2026-12-26), and the current ZaCraftntion code cited inline.

## 0. Verdict in one paragraph

`resin_block` (Block of Resin) is a single-state opaque cube
whose whole identity is being **instantly breakable**: hardness
**0**, blast resistance **0**, any tool or bare hand, drops
itself — a temporary/scaffolding block and the 9-clump storage
form of resin. The landed row instead copies `resin_bricks`:
hardness 1.5, `ToolTag::Pickaxe`, blast 1.5, map colour 15 —
every one of those four numbers is wrong (Minecraft: 0 / no
tool / 0 / **37 TERRACOTTA_ORANGE**), and the sound is generic
`Stone` where Minecraft has a dedicated `resin` sound type.
What is right: state 861 (`builtin::RESIN_BLOCK`), Faithful
tile 389 on all faces in both packs (byte-identical to the
f32/f64 clones), stack-64 block item, self-drop, opaque full
cube with collision. Everything that makes it obtainable is
absent: no `resin_clump` item or block, so neither the
9-clump compression recipe nor the reverse 1 -> 9 recipe can
resolve, and the creaking-heart recipe (pale oak log / resin
block / pale oak log) that consumes it cannot resolve either;
no creaking/creaking-heart behaviour, pale garden, or woodland
mansion loot produces clumps. Allocation for this block:
**0 new states, 0 tiles, 0 items**; the fix is a data pass
plus the clump item and three recipes.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:resin_block`, block + item, stack 64 | data (block 375 / item 414 in 26.1; block 374 / item 413 in 1.21.11) |
| Block states | 1 (no properties) | data (`states: []`, state 8921 in 26.1) |
| Hardness | **0** — broken instantly, any held item, even under Mining Fatigue | data + Wiki |
| Blast resistance | **0** (any explosion destroys it) | data (`resistance`) + Wiki |
| Tool | any tool / hand; no `harvestTools`, material `default` (no mineable tag) | data + Wiki |
| Drops | itself, always | Wiki |
| Luminous | no (emission 0) | data + Wiki |
| Light filtering | `filterLight = 15`, opaque, full cube, valid spawn surface [verify spawn] | data + Wiki |
| Map colour | **37 TERRACOTTA_ORANGE** | Wiki |
| Sound | dedicated `resin` sound type (softened in 24w44a) | Wiki |
| Flammable | no; does not catch fire from lava | Wiki |
| Note block instrument | **JE: bass drum**; BE flute is the clone trap | Wiki |
| Piston | normal push/pull, no slime/honey-style sticking (explicit negative) | Wiki |
| Beacon base / fuel | no / no | family listing [verify] |
| Added | Java 1.21.4 (24w44a), with the whole resin family | Wiki |

The contrast with the sibling is the trap: `resin_bricks` is
1.5 / 6.0, pickaxe-gated (all 7 pickaxes), map 37. The plain
block shares only the map colour and sound family with it.
Any family-uniform props arm is wrong for one of the two.

### 1.2 Obtaining and uses

- **Compression:** 9 resin clumps filling a 3x3 grid -> 1
  block of resin (table recipe). **Reversible:** 1 block ->
  9 clumps (inventory-legal). This is a true storage block,
  unlike amethyst/quartz one-way compactions — both directions
  must land together.
- **Creaking heart recipe:** pale oak log above, block of
  resin centre, pale oak log below (vertical column) -> 1
  creaking heart. Plain pale oak log only — stripped log/wood
  do not substitute in the recipe (they do substitute for
  heart *activation*; the two rules must not be conflated).
- **Temporary block:** instant break with no interactions is
  the documented use (scaffolding/bridging); blast 0 means it
  never survives an explosion.
- **Clump source (upstream):** resin clumps are a multi-face
  block (128 states: 6 face booleans x waterlogged, hardness
  0, filterLight 1, no collision) placed by a creaking heart
  on pale oak log/wood faces within taxicab distance 2 when
  its creaking is attacked at night (12600–23400 ticks) by a
  player, tamed wolf, or player-caused explosion — 2–3 clumps
  per hit, 5-second cooldown; also 1–3 clumps drop when a
  heart is mined without Silk Touch or destroyed (Fortune
  raises the cap), and clumps appear in woodland mansion
  chests. Clumps also smelt into resin brick items (0.1 XP),
  feeding the bricks family and orange armour trim.
- No natural generation of the block itself [verify: pale
  garden structures do not place resin blocks; only clumps
  and hearts generate].

### 1.3 Family

- `resin_clump`: 128 states, absent here (no state/item/tile;
  Faithful tile exists in both clones). Identity is the
  multi-face placement + heart-driven growth, not a cube.
- `resin_bricks` + stairs (80) / slab (6) / wall (324) /
  chiseled: 1.5/6.0 pickaxe family. Bricks landed as state
  862 / tile 390 with blast 1.5 (wrong, 6.0), map 15 (wrong,
  37), and no harvest gate (wrong, any pickaxe) — the same
  clone error mirrored. Shapes wait on multi-box geometry.
- `creaking_heart`: landed inert as state 864; axis states,
  dormant/active states, creaking mob, resin exudation, and
  Silk/Fortune loot all absent. It is both the clump source
  and this block's main consumer.
- `resin_brick` item (smelted clump, trim material): absent;
  needs furnace/smelting.

## 2. Current ZaCraftntion behaviour

- Registry: `opaque_cube("zc:resin_block", 1.5,
  ToolTag::Pickaxe)` at state 861
  (`crates/zc-registry/src/builtin.rs:2898`), props arm
  (`builtin.rs:3919`): blast 1.5, map 15, `SoundGroup::Stone`,
  no tier/gate. Hardness, tool, blast, and map are all wrong
  vs §1.1; in Survival it mines like stone bricks instead of
  breaking instantly, and survives explosions it should not.
  Opacity/emission/shape from `opaque_cube` (15/0/full cube,
  collision, spawn surface default) are correct. Note the
  opaque-cube props guard (blast > 0) would *reject* the
  correct blast 0 — the guard needs a hardness-0 exemption
  or this block can never be fixed without tripping it.
- Meshing: tile 389 `resin_block` on every face
  (`crates/zc-meshing/src/tiles.rs:813,1422`), Faithful 32x
  and 64x tiles bundled, registered in `pack.toml` /
  `resource_pack.rs:474`, byte-identical to the clones. No
  tint (correct: pre-coloured).
- Items: `block_item("zc:resin_block", builtin::RESIN_BLOCK)`
  (`crates/zc-items/src/lib.rs:678`), stack 64, self-drop via
  schema default, `/give` resolves. **No `zc:resin_clump`
  item and no recipes** (grep: no `resin_clump` in any
  crate), so in Survival the block is unobtainable and
  uncraftable in both directions; Creative only. Pale oak
  log item exists, so the creaking-heart recipe is one
  ingredient (this block, present) away from resolving once
  written — but the heart it produces is inert.
- Mining engine: hardness 0 already means 1-tick break
  (`crates/zc-items/src/lib.rs:823`), so the instant-break
  identity needs only the data fix, no new mechanism.
  Mining Fatigue does not exist; the "instant even fatigued"
  negative is free until effects land.
- Absent entirely: clump block/item, creaking mob + heart
  behaviour, pale garden biome/generation, woodland mansion
  loot, furnace (clump -> resin brick), dedicated `Resin`
  sound group (no variant in `SoundGroup`,
  `crates/zc-registry/src/lib.rs:200`), `instrument` field.
- No tests name resin; the blast>0 guard currently passes
  only because the wrong blast value satisfies it.

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | Hardness 1.5 + pickaxe tool vs 0 / any tool — instant-break identity inverted | high (data bug, XS) | registry |
| 2 | Blast 1.5 vs 0 — survives explosions; blast>0 guard blocks the fix | medium (data bug, XS) | registry |
| 3 | Map colour 15 vs 37 TERRACOTTA_ORANGE (sibling bricks same error) | low (data bug, XS) | registry |
| 4 | No clump item; 9<->1 compression recipes absent — no survival source or storage use | high (identity) | items |
| 5 | Creaking-heart recipe absent though both ingredients exist | medium (XS once written) | items |
| 6 | No clump production: creaking/heart behaviour, pale garden, mansion loot absent | high (system-blocked) | behavior/entities/terrain |
| 7 | Sound generic Stone vs dedicated `resin` type | low (audio-blocked) | registry/render |
| 8 | Sibling `resin_bricks` blast/map/gate wrong (mirror clone error) | medium (data bug, XS) | registry |
| 9 | No `instrument` field (JE bass drum — must not record BE flute) | low | registry |
| 10 | No pin tests (hardness 0, blast 0, map, drop, both recipe directions) | low | registry/items |

Explicit negatives to pin: not flammable, no lava ignition,
not a beacon base, not fuel, no sticking/slime interaction,
normal piston push/pull, reverse recipe exists (do not sweep
it into one-way compaction families), stripped pale oak does
not substitute in the heart recipe.

## 4. Plan (dependency order)

1. **XS data pass** (registry): hardness 1.5 -> 0.0, tool
   Pickaxe -> None, blast 1.5 -> 0.0, map 15 -> 37; exempt
   hardness-0 blocks from the blast>0 props guard (or pin
   this block explicitly); fix sibling bricks in the same
   pass (blast 6.0, map 37, any-pickaxe gate); pin tests for
   both rows. This alone restores the temporary-block
   identity in Creative and Survival mining.
2. **Clump item + recipes** (items): add `zc:resin_clump`
   material item (stack 64) even before it is obtainable;
   recipes 9 clumps -> 1 block (`needs_table: true`),
   1 block -> 9 clumps (`needs_table: false`), and pale oak
   log + resin block + pale oak log -> creaking heart
   (`needs_table: true`; shaped-column exactness waits on
   the crafting grid — ingredient-count form is the labelled
   interim, per existing recipe model).
3. **Clump block wave**: 128-state multi-face block on the
   connection-geometry/multi-box work (face booleans +
   waterlogged allocation decision), instant break, support
   rules, Faithful tile already in clones.
4. **Creaking system**: heart axis/dormant/active states,
   night activation between pale oak logs, creaking mob
   (invulnerable, gaze-frozen), resin exudation on hit
   (2–3 clumps, taxicab 2, 5 s cooldown), heart loot
   1–3 clumps / Silk self / Fortune cap, pale garden biome
   + heart-in-trunk generation (10%), mansion chest loot.
   This is the renewable source; until it lands the block
   stays Creative-only despite correct data.
5. **Smelting chain**: furnace + clump -> resin brick item
   (0.1 XP) -> bricks family + trim material, when furnace
   lands.
6. **Sound/instrument**: `SoundGroup::Resin` variant now
   (data only), samples when audio lands (original/licensed
   only); bass drum in the shared `instrument` table.

## 5. Architecture blockers

None for the cube row or recipes — gap 1–5 are data/items
work on existing mechanisms (hardness-0 mining already
implemented). Shared systems tracked elsewhere: multi-face
connection geometry + waterlogging allocation (clump),
mob/AI + night/day + biome generation (creaking source),
furnace/smelting + XP (brick chain), audio engine (resin
sound), `BlockProps.instrument` (note block), shaped-recipe
grid (heart column exactness). Resin adds one datum to those
systems — the exudation rule — and otherwise consumes them.

## 6. Owner questions

1. `--` criteria: hold until clump item + both recipes +
   a survival clump source land (recommended — Creative-only
   storage block is not parity), or accept cube-complete
   after the XS data pass?
2. Blast>0 guard: exempt hardness-0 blocks generally, or
   allowlist resin/clump explicitly?
3. Creaking-heart recipe interim: ingredient-count form now
   (any arrangement), or hold for shaped crafting grid?

## 7. Uncertainties

- Spawn-surface validity and beacon-base exclusion from
  family listings `[verify]`; opaque full cube defaults
  assumed.
- No natural generation of the block itself `[verify]`
  against Mojang structure data (pale garden / mansion).
- Clump placement validity rules (which faces, replacing
  existing clumps, waterlogged behaviour) and exudation
  target selection order `[verify decompiled]` before the
  clump/creaking wave; figures in §1.2 are Wiki-level.
- Fortune cap on heart clump drops (max 6 at Fortune III)
  `[verify loot table]`.
