# amethyst_block — deep analysis and exact-parity plan

Status: studied; row landed in the concurrent wave-36 working tree
(state 815, uncommitted at analysis time), one data bug, identity
systems absent.
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json`
/ `items.json` (local `~/workspace/minecraft-data-ref/`), Minecraft
Wiki "Block of Amethyst" / "Block property" (accessed 2026-12-26),
and the current ZaCraftntion code cited inline.

## 0. Verdict in one paragraph

`amethyst_block` is a single-state opaque cube and the landed row
is nearly exact: state 815 (`builtin::AMETHYST_BLOCK`), hardness
1.5, blast 1.5, map colour 24 COLOR_PURPLE, Faithful tile 342 on
all faces in both packs, stack-64 block item, self-drop. Two
things are wrong: the harvest gate is `ToolTier::Stone` where
Minecraft accepts **any pickaxe** (wooden included — dump
`harvestTools` lists all 7 pickaxes), and the sound is generic
`Stone` where Minecraft has a dedicated `amethyst` sound type with
a chime overlay. Everything that makes the block obtainable or
special is absent: no amethyst shard item, so the 4-shard recipe
cannot resolve; no geode generation (its natural source); no
buds/cluster/budding growth loop that produces shards; and no
vibration resonance — the block's identity behaviour, re-emitting
a sculk sensor's received vibration frequency from its own
position so sensors can be chained wirelessly. Allocation for
this block: **0 new states, 0 tiles, 0 items**; the family around
it needs budding growth + 4 bud/cluster blocks (12 states each,
facing x waterlogged) and the shard item.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:amethyst_block`, block + item, stack 64 | data (block 978 / item 88 in 26.1; block 976 in 1.21.11) |
| Block states | 1 (no properties) | data (`states: []`, state 23402 in 26.1) |
| Hardness | 1.5 | data + Wiki |
| Blast resistance | 1.5 (low — creeper/TNT destroy it easily) | data (`resistance`) + Wiki |
| Luminous | no (emission 0) — the bright texture glows only visually | data + Wiki |
| Light filtering | `filterLight = 15`, blocks light; Wiki lists transparency "Partial (blocks light)" | data + Wiki |
| Collision / shape | full cube; valid mob-spawn surface | data + Wiki block-property list |
| Tool | pickaxe, **any tier harvests** incl. wooden/golden (`harvestTools` = all 7 pickaxes) | data + Wiki |
| Drops | itself with any pickaxe; hand/wrong tool breaks slower, no drop | Wiki |
| Map colour | 24 COLOR_PURPLE | Wiki |
| Sound | dedicated `amethyst` sound type + chime overlay (see §1.3) | Wiki |
| Flammable | no; does not catch fire from lava | Wiki |
| Piston | normal push/pull (contrast budding amethyst: immovable) | Wiki [verify] |
| Note block instrument | **JE: harp (default)**; BE bass drum is the clone trap | Wiki |
| Beacon base | no | Wiki family listing [verify] |
| Fuel | no | — |

Mining times (hardness 1.5, correct-tool class): hand 7.5 s no
drop, wooden 1.15 s, stone 0.6 s, iron 0.4 s, diamond 0.3 s,
golden 0.2 s — identical to purpur/prismarine, but the gate is
wood-tier, not stone.

### 1.2 Obtaining

- **Crafting:** 4 amethyst shards in a 2x2 square -> 1 block of
  amethyst (inventory-legal, `needs_table: false`). One-way:
  the block never uncrafts back into shards (negative pinned —
  a generic storage-block 9<->1 or 4<->1 sweep must not add the
  reverse).
- **Natural generation:** inner wall of amethyst geodes, with
  calcite and smooth basalt as the next two outer layers and a
  hollow centre. Geodes generate underground in the Overworld
  (roughly y -58..30 [verify exact distribution against Mojang
  feature data]); some inner-wall blocks are budding amethyst
  instead, with buds/clusters growing on exposed faces.
- **Renewable loop:** budding amethyst grows small -> medium ->
  large bud -> cluster on random ticks; a mature cluster mined
  with a pickaxe drops 4 shards (Fortune raises it, cap 16
  [verify loot table]); buds drop nothing without Silk Touch.
  Budding amethyst itself drops nothing ever, even Silk Touch,
  and is piston-immovable — it can only be farmed in place.
- Shard consumers beyond this block: spyglass (1 shard + 2
  copper ingots), tinted glass (4 shards around glass -> 2),
  calibrated sculk sensor (3 shards + sculk sensor). All absent
  here; recorded so the shard item lands with its full recipe set.

### 1.3 Identity behaviours

1. **Vibration resonance.** Placed adjacent to a sculk sensor or
   calibrated sculk sensor, when that sensor receives a
   vibration the amethyst block re-emits the same frequency as a
   new vibration originating at the amethyst block's position.
   Another sensor within its 8-block detection radius can hear
   the re-emission, chaining wireless signals arbitrarily far.
   Re-emitted vibrations are **not** heard by allays, even if the
   original came from a note block (negative pinned).
2. **Chime sounds.** Dedicated `amethyst` sound type
   (`block.amethyst_block.break/place/hit/fall/step`) plus a
   quiet `block.amethyst_block.chime` overlay on general
   interaction (walking on it: volume ~0.26, pitch 0.5-1.78)
   and louder chimes when hit by a projectile (volume 0.2,
   pitch 0.5-1.7). No other block chimes like this.
3. Decorative purple building block otherwise; no redstone
   emission, no comparator output, no container behaviour.

### 1.4 Family

- `budding_amethyst`: 1 state, 1.5/1.5, map 24, same sound
  family; drops nothing under any tool incl. Silk; piston
  immovable; random-tick bud growth on its six faces (growth
  chance/conditions [verify decompiled] — commonly cited 20%
  per random tick attempt into air/water). Landed here as state
  816 with `drop = None` and a "piston Block later" comment.
- `small/medium/large_amethyst_bud`, `amethyst_cluster`: 12
  states each (facing x waterlogged), 1.5/1.5, emission
  1/2/4/5, filterLight 0, custom cross-ish models, support =
  any full face [verify]; cluster drops 4 shards (pickaxe),
  buds nothing (Silk self-drop). All absent here.
- Geode shell siblings `calcite` (landed 814) and
  `smooth_basalt` (landed wave 35) complete the structure
  palette; neither has generation yet.

## 2. Current ZaCraftntion behaviour

- Registry: `opaque_cube("zc:amethyst_block", 1.5,
  ToolTag::Pickaxe)` at state 815
  (`crates/zc-registry/src/builtin.rs:2749`), props arm
  (`builtin.rs:3626`): blast 1.5, map 24, `SoundGroup::Stone`,
  `ToolTier::Stone`, `requires_correct_tool`. Blast/map match
  §1.1; **tier is wrong** (Stone vs any-pickaxe Wood) and sound
  is the generic group. Opacity/emission/shape from
  `opaque_cube` (15/0/full cube, collision on) — correct,
  including spawn surface default.
- Meshing: tile 342 `amethyst_block` on every face
  (`crates/zc-meshing/src/tiles.rs:711,1263`), Faithful 32x and
  64x tiles bundled and registered in `pack.toml` /
  `resource_pack.rs:427`. No tint (correct: pre-coloured).
  Bud/cluster tiles exist in both Faithful clones (animated
  strips with `.mcmeta`) but are not bundled.
- Items: `block_item("zc:amethyst_block",
  builtin::AMETHYST_BLOCK)` (`crates/zc-items/src/lib.rs:619`),
  stack 64, self-drop via schema default, `/give` resolves.
  **No `zc:amethyst_shard` item and no recipe** (grep: no
  `amethyst_shard`/`spyglass`/`tinted_glass` in any crate), so
  in Survival the block is unobtainable; Creative only.
- Budding sibling: state 816, tile 343, same arm plus
  `drop = None`; but push reaction is still Normal (comment
  defers piston-Block), tier also Stone (moot — no drop), and
  there is no random-tick growth, so it is an inert purple cube
  indistinguishable in behaviour from the plain block.
- Absent entirely: shard item, buds/cluster, geode generation
  in `zc-terrain`, sculk sensors / vibration system (grep: no
  `sculk`/`vibration`/`geode` in crates), projectile-hit sound
  hook, dedicated sound group (no `Amethyst` variant in
  `SoundGroup`, `crates/zc-registry/src/lib.rs:200`), audio
  engine generally.
- No tests name amethyst; the opaque-cube props guard
  (blast > 0) covers the arm against silent deletion.

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | Harvest gate `ToolTier::Stone` vs any pickaxe — wooden/golden pickaxe wrongly gets no drop | medium (data bug, XS) | registry |
| 2 | No shard item / 4-shard recipe — no survival source at all | high (identity) | items |
| 3 | No geode generation — natural source + calcite/smooth-basalt context absent | high | terrain/structures |
| 4 | No bud/cluster growth loop (budding inert, 4 bud blocks absent) — renewable source absent | high | registry/behavior/meshing |
| 5 | No vibration resonance (no sculk/vibration system) — identity behaviour | medium (system-blocked) | behavior/entities |
| 6 | Sound generic Stone vs dedicated `amethyst` type + chime overlay/projectile chime | low (audio-blocked) | registry/render |
| 7 | Budding push reaction Normal vs immovable (sibling, same wave) | medium | registry/behavior |
| 8 | No `instrument` field (JE harp — must not record BE bass drum) | low | registry |
| 9 | No pin tests (gate, map, blast, drop, one-way recipe negative) | low | registry/items |

Explicit negatives to pin: no reverse recipe to shards, not a
beacon base, not fuel, not flammable, emission 0 despite bright
texture, re-emitted vibrations inaudible to allays, budding
never drops (even Silk) and never moves.

## 4. Plan (dependency order)

1. **XS data pass** (registry/items): tier Stone -> Wood for
   815 (and 816 for consistency), pin tests for
   hardness/blast/map/gate/drop; add `zc:amethyst_shard`
   material item + recipe 4 shards -> 1 block
   (`needs_table: false`) even before shards are obtainable,
   so the loop closes the moment clusters land. Do not add a
   reverse recipe.
2. **Bud/cluster family wave**: 4 blocks x 12 states
   (facing x waterlogged — waterlogged allocation is the
   shared append-only decision), custom models via the
   multi-box geometry work, emission 1/2/4/5, support-pop,
   cluster loot 4 shards (Fortune later), budding random-tick
   growth + piston-immovable push reaction. Animated Faithful
   bud strips cropped to first frame until shader animation,
   per prismarine/magma precedent.
3. **Geode generation**: layered ellipsoid feature (smooth
   basalt / calcite / amethyst+budding inner wall, hollow
   centre, occasional crack, water filling [verify]) in
   `zc-terrain`/structures from Mojang feature parameters —
   do not fake with an ore-style scatter band; geode rarity
   and depth distribution are the identity.
4. **Shard consumers**: spyglass, tinted glass, calibrated
   sculk sensor recipes when those items/blocks land.
5. **Vibration system**: sculk sensor + vibration events +
   frequency table; amethyst resonance as a relay rule in
   that engine (adjacent sensor receives -> re-emit at
   amethyst position, allay exclusion). No interim fake.
6. **Sound**: `SoundGroup::Amethyst` variant now (data only),
   chime overlay + projectile-hit chime when audio lands;
   original/licensed samples only, never Mojang audio.
7. **Instrument field**: harp in the shared `instrument`
   table when note block is completed.

## 5. Architecture blockers

None for the cube row itself. Gaps are shared systems tracked
elsewhere: multi-box custom models + waterlogging allocation
(buds), structure/feature generation (geode), vibration/sculk
engine (resonance), audio engine + projectile events (chime),
`BlockProps.instrument` (note block), Fortune/Silk loot context
(cluster yield). Amethyst adds one new datum to those systems —
the resonance relay rule — and otherwise consumes them.

## 6. Owner questions

1. `--` criteria: hold until shard recipe + geode/bud loop
   land (recommended — Creative-only is not parity), or accept
   cube-complete after the XS tier fix?
2. Geode wave timing: with structures engine, or earlier as a
   terrain feature since all three shell blocks now exist?
3. Bud waterlogged states: allocate 12/block now, or dry-only
   6 until the waterlogging convention is decided family-wide?

## 7. Uncertainties

- Geode depth/rarity/size distribution and budding growth
  chance/conditions `[verify]` against Mojang feature data /
  decompiled before implementing; figures in §1.2 are Wiki-level.
- Cluster Fortune yield cap/distribution `[verify loot table]`.
- Piston push/pull Normal and beacon-base exclusion from Wiki
  family listings `[verify]`; budding immovable is certain.
- "Partial (blocks light)" transparency vs `filterLight = 15`:
  treated as fully light-blocking opaque cube (spawn surface
  yes); any occlusion-shape nuance `[verify decompiled]` if
  face-culling differences appear.
