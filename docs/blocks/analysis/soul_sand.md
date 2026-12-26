# soul_sand — deep analysis and exact-parity plan

Status: studied; state 675 landed in wave 26 as a static cube.
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json` /
`items.json` (local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Soul Sand" (accessed 2026-12-26), and the current ZaCraftntion code
cited inline.

## 0. Verdict in one paragraph

The static row is mostly right — state 675, hardness/blast 0.5/0.5,
shovel-fastest with no harvest gate, map colour 26, Faithful tile 207
in both packs, stack-64 block item, correctly **not** gravity-affected
despite the name — but soul sand's entire identity is missing: it does
not slow or sink entities, its collision box is a full cube instead of
14/16 tall, it creates no upward bubble column under water, nether wart
cannot grow on it (wart itself is absent), it is not a soul-fire base,
and the wither cannot be summoned on it. The sound group is also wrong
(`Sand` instead of the dedicated soul-sand sound type). Allocation to
fix the row itself: **0 new states, 0 tiles, 0 items**; the bubble
column is a separate block family that will claim its own states when
that wave lands. `--` must wait for slow+sink movement and the bubble
column at minimum.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:soul_sand`, block + item, stack 64 | data (block 286, item 361 in 26.1) |
| Block states | 1 (no properties) | data (`states: []`, min=max=6998 in 26.1) |
| Hardness | 0.5 | data + Wiki |
| Blast resistance | 0.5 | data (`resistance`) + Wiki |
| Luminous | no (emission 0) | data |
| Light filtering | `filterLight = 15`, fully opaque | data |
| Tool | shovel fastest (`mineable/shovel`), **no harvest gate** — hand drops it | data + Wiki |
| Drops | itself, any tool or hand | data (`drops: [soul_sand]`) |
| Gravity | **none** — unlike sand/gravel it never falls | Wiki |
| Flammable | no; does not catch fire from lava | Wiki |
| Map colour | 26 COLOR_BROWN | Wiki |
| Note-block instrument | Cow Bell | Wiki |
| Sound type | dedicated `soul_sand` (not generic sand) | Wiki |
| Push reaction | Normal (pistons move it) | general rules |
| Collision shape | full footprint, **14/16 tall** (entities sink 2 px = 0.125) | Wiki |
| Outline/targeting | full cube visually; collision top is lowered | Wiki |
| Tags | `soul_fire_base_blocks`, `soul_speed_blocks`, `wither_summon_base_blocks`, `mineable/shovel` | Wiki |
| Renewable | no (finite Nether/ancient-city resource) | Wiki |

Breaking: hand `ceil(0.5*30/1) = 15` ticks; wooden shovel (speed 2)
8 ticks; diamond shovel (speed 8) 2 ticks. No tier ever gates the drop.

### 1.2 Movement: slow + sink (the identity)

- Walking on or just above soul sand slows players and mobs by
  approximately **41.91%**: walk speed 4.317 → **2.508 m/s** with no
  Speed/Slowness effects. The underlying code value is a velocity
  multiplier (`speedFactor`) of **0.4** applied to horizontal motion;
  the observed 58.09% is the equilibrium of that multiplier against
  normal ground acceleration/friction, not a flat 0.4× cap. Any
  implementation that simply caps speed at 0.4× (1.73 m/s) is wrong.
- Standing on it, entities **sink 0.125 blocks** (2 px) because the
  collision box top is at 14/16. This also lowers the eye/hitbox, so
  projectiles can graze over a soul-sand floor edge.
- Applies to sneaking, walking, sprinting, crawling, and swimming at
  the surface just above it; not to gliding/elytra [verify gliding].
- Cover rules: a solid cover of any non-zero thickness directly above
  prevents sinking; a cover **thicker than half a block** also removes
  the slow. A carpet (1/16) on top therefore stops the sink but the
  slow remains [verify carpet case against decompiled]; a bottom slab
  (exactly half) is the boundary case [verify].
- **Soul Speed** boots (I–III, treasure enchantment) cancel the slow
  and instead add speed on `soul_speed_blocks` (soul sand + soul soil),
  at the cost of boot durability per distance travelled, with soul
  particle effects. No enchantment system exists here yet; record the
  contract so the slow implementation leaves the hook.
- Soul **soil** is the control case: same tags for soul fire / soul
  speed / wither, but no slow, no sink, no bubble column, no wart.

### 1.3 Bubble column (upward)

- Soul sand directly under a **water source** block turns that water
  into an upward bubble column; the column extends up through any
  number of contiguous water **source** blocks. Flowing water or a
  waterlogged block breaks/does not extend it.
- Entities, items, and players inside are pushed upward and can be
  launched out of the surface; a player inside regains breath (air
  refill), which is what makes soul-sand elevators and underwater
  air pockets work.
- Magma block is the downward counterpart; both share the
  `bubble_column` block (drag up/down state) in vanilla — it is a
  separate registry block, not a soul-sand state. Removing the soul
  sand or breaking the source chain collapses the column back to
  normal water.
- Exact upward velocity/acceleration constants and the drag values for
  entities vs items: [verify decompiled `BubbleColumnBlock`] before
  coding; do not invent numbers.

### 1.4 Consumers

- **Nether wart**: plantable and growable **only** on soul sand (not
  soul soil), ages 0–3, random-tick growth, harvest 2–4 wart at age 3.
  The wart block and its placement gate are both absent.
- **Soul fire**: fire placed/ignited on soul sand (or soul soil) burns
  blue as `soul_fire`, emission 10 instead of 15, and does not spread
  [verify spread rule]. Fire engine itself is absent (see fire.md).
- **Recipes**: soul torch (coal/charcoal + stick + soul sand-or-soil
  → 4), soul lantern (soul torch + 8 iron nuggets), soul campfire
  (3 logs + 3 sticks + soul sand-or-soil). All three products absent;
  the soul-sand-or-soil slot is a tag/`any_of` group, and soul soil
  does not exist yet either.
- **Wither summoning**: 4 soul sand (or soul soil, mixable) in a T
  plus 3 wither skeleton skulls on top; last skull placed triggers
  spawn, structure blocks are consumed. No wither, skulls, or
  structure-recognition system exists.
- **Generation**: soul sand valleys (surface terrain with soul soil),
  nether wastes patches below Y=34 in ~4-deep layers, ore-blob
  attempts in valleys (12/chunk, size 0–23, Y 0–31 JE), ancient cities,
  nether fortress wart rooms. No Nether dimension or structures exist;
  survival source today is Creative/`/give` only.

### 1.5 Explicit negatives (pin before neighbouring systems sweep it in)

- Not gravity-affected; never falls, never converts like sand.
- Soul soil does **not** substitute for wart or bubble columns.
- Not flammable and not a fuel; lava does not ignite it.
- No redstone emission; opaque conductor like other full cubes.
- Not compostable, not bone-mealable (the wart on it is neither
  either, beyond growth ticks).

## 2. Current ZaCraftntion behaviour

- Registry: `SOUL_SAND = 675` (`crates/zc-registry/src/builtin.rs:338`),
  `opaque_cube("zc:soul_sand", 0.5, ToolTag::Shovel)` — full-cube
  shape, opacity 15, full collision.
- Props arm (`builtin.rs:2953`): blast 0.5, map 26, `SoundGroup::Sand`.
  No gravity flag (correct), no harvest gate (correct), self-drop via
  schema default, spawn surface default true.
- Meshing: tile 207 all faces (`crates/zc-meshing/src/tiles.rs:433,930`),
  Faithful 32x/64x tiles bundled and in both `pack.toml`s.
- Items: `block_item("zc:soul_sand", builtin::SOUL_SAND)` stack 64
  (`crates/zc-items/src/lib.rs:428`); no recipes consume it.
- `BlockProps` (`crates/zc-registry/src/lib.rs:256`) has `friction`
  but **no speed-factor / velocity-multiplier field**, and nothing in
  `zc-sim` movement, `zc-physics`, or `zc-entities` references soul
  sand: `movement.rs` computes walk/sprint from constants
  (`WALK_SPEED 4.317`) with no ground-block query at all.
- No bubble-column block, no fluid drag/lift channel, no nether wart,
  no soul fire/torch/lantern/campfire, no wither, no Nether terrain.
- Zero tests name soul sand, so none of the above is pinned.

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | No slow: entities cross at full speed; no `speed_factor` in schema, no ground-block query in movement | identity | zc-registry + zc-sim + zc-entities |
| 2 | No sink: collision is full cube, not 14/16; meshing/physics extents would need lockstep (farmland drift lesson) | identity | zc-registry shape + zc-physics + zc-meshing |
| 3 | No bubble column block or upward drag/air-refill; fluid system has no column concept | identity | zc-behavior + zc-sim/entities |
| 4 | Nether wart absent; soul-sand-only planting contract unrecorded in code | consumer | crop wave |
| 5 | Soul fire base tag absent; fire engine absent | consumer | fire wave |
| 6 | Soul torch/lantern/campfire recipes absent; soul soil absent so `any_of` group incomplete | consumer | items |
| 7 | Wither summon structure absent | consumer | entities/structures |
| 8 | Sound group `Sand` instead of dedicated soul-sand type | data XS | zc-registry |
| 9 | No `instrument` field (cow bell) — shared with every block | shared | zc-registry |
| 10 | No generation (no Nether); Creative-only source | world | terrain/dimensions |
| 11 | Soul Speed enchantment hook absent (no enchantments at all) | shared | items/enchanting |

## 4. Dependency-ordered plan

1. **XS data**: add `SoundGroup::SoulSand`; pin tests for hardness,
   blast, map, no-gravity, no-gate drop, tile. (No state change.)
2. **Schema**: add `speed_factor: f32` (default 1.0; soul sand 0.4)
   to `BlockProps` — data, not a soul-sand special case, so cobweb
   slowdown and future blocks share the channel. Decide whether
   cobweb's stronger in-cell slow is the same field or a second
   `in_block_speed_factor` before coding either.
3. **Movement**: ground-block query in `zc-sim` movement (block under
   feet / just above for swim case) applying the 0.4 multiplier to
   horizontal velocity the vanilla way, verified by measuring
   equilibrium walk speed ≈2.508 m/s, not by asserting the multiplier
   alone. Same query for mobs in `zc-entities` and item drops.
   Cover-thickness exceptions need the cover's collision height —
   depends on the shared shape-extents work; land the uncovered case
   first and label the cover rule deferred, never silent.
4. **Sink**: 14/16 collision top via the shared extents function
   (meshing + physics + raycast in lockstep, agreement test), while
   rendering stays a full cube. Check step-assist (0.6) interaction:
   walking from soul sand up onto a full block is a 0.125 step.
5. **Bubble column wave** (with magma block): new `bubble_column`
   states, source-chain maintenance on neighbour update (immediate
   seam decision shared with sponge/dispenser), upward drag for
   player/mobs/items, air refill. Constants from decompiled source.
6. **Consumers as their waves land**: nether wart crop (soul-sand-only
   support predicate), soul fire base tag in fire engine, soul
   torch/lantern/campfire recipes once soul soil exists for the
   `any_of` group, wither structure recognition.
7. **Soul Speed** with the enchanting wave: boots check in the same
   movement query from step 3, durability drain, particles.

## 5. Architecture blockers

- Movement has no ground-block identity query; adding one touches
  player, mobs, and item drops — design it once in `zc-physics`/
  `zc-sim` rather than per-entity hacks.
- Collision extents are duplicated between meshing and physics
  (already drifted once on farmland); the 14/16 box must come from
  one shared function or it will drift again.
- Bubble column needs the immediate neighbour-update seam and a
  fluid-drag channel into entity movement; both are shared open
  decisions, not soul-sand-local choices.
- Tag system does not exist; `soul_fire_base_blocks` /
  `soul_speed_blocks` / `wither_summon_base_blocks` membership is
  currently unrepresentable except as descriptor flags — decide flags
  vs real tags before the consumer waves hard-code soul sand + soil.

## 6. Owner questions / uncertainties

- `--` criteria: recommended after slow+sink+bubble column land;
  wart/wither/fire consumers recorded as deferred, or hold for wart?
- Land slow+sink now as its own small wave, or bundle with cobweb
  slowdown (shared movement channel)?
- [verify] carpet/slab cover boundary, gliding exemption, bubble
  column drag constants, soul fire spread rule — all flagged inline,
  none invented.
