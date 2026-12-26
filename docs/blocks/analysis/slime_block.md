# slime_block — deep analysis and exact-parity plan

Status: studied; row landed in the concurrent parent wave
(state 865, tile 394), but as a `glass_def` clone with neither
of the block's two identities — bounce and piston stickiness.
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11
`blocks.json` (local `~/workspace/minecraft-data-ref/`),
Minecraft Wiki "Slime Block" (accessed 2026-12-26), and the
current ZaCraftntion code cited inline. Uncertain constants are
flagged `[verify]`, never invented.

## 0. Verdict in one paragraph

`slime_block` is a single-state translucent full cube whose
identity is entirely dynamic: entities landing on top bounce
with no fall damage, and pistons moving it drag every adjacent
movable block (the flying-machine block). The landed row gets
the static shell mostly right — state 865
(`builtin::SLIME_BLOCK`), Faithful tile 394 on all faces in
both packs (byte-identical to the f32/f64 clones, uniform
alpha 180), stack-64 block item, self-drop, full-cube
collision, blast 0, friction data 0.8 — but `glass_def`
hard-codes hardness **0.3** (Minecraft **0**, instant break)
and opacity **0** (Minecraft `filterLight` **1**), the props
arm sets map colour **19** (Minecraft **1 GRASS**) and generic
`Grass` sound (Minecraft has a dedicated `slime_block` type),
and the render layer is Cutout where a uniform-alpha tile
needs Translucent sorting (the ice/stained-glass class). Both
identities are absent: nothing in `zc-sim`, `zc-entities`, or
`zc-physics` reads `props.friction`, landing zeroes vertical
velocity and applies normal fall damage, and the piston
engine moves a strict 1-cell-wide line with no adjacency
closure, so a slime block beside a piston drags nothing.
Survival is unreachable: no `slimeball` item, no slime mob,
neither 9-ball compression nor the reverse recipe, and the
sticky-piston recipe that consumes slimeballs cannot resolve
either. Allocation: **0 new states, 0 tiles, 0 items** for
this block; the work is a data pass, a landing-surface query
shared by player and mobs, and a piston adjacency-closure
rewrite shared with honey.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:slime_block`, block + item, stack 64 | data (block 523 in 26.1; 521 in 1.21.11) |
| Block states | 1 (no properties) | data (`states: []`, state 12532 in 26.1) |
| Hardness | **0** — instant break, any held item, even under Mining Fatigue; break time 0.05 s | data + Wiki |
| Blast resistance | **0** | data (`resistance`) + Wiki |
| Tool | any tool / hand; no `harvestTools`, material `default` | data + Wiki |
| Drops | itself, always | Wiki |
| Luminous | no (emission 0) | data + Wiki |
| Light filtering | `filterLight = 1`, transparent (JE partial) | data + Wiki |
| Map colour | **1 GRASS** | Wiki |
| Sound | dedicated `slime_block` sound type | Wiki |
| Friction | **0.8** (slightly slippery, less than ice 0.98) | Wiki behaviour; value [verify decompiled] |
| Speed factor | walking on top is slowed [verify exact factor] | Wiki |
| Flammable | no; does not catch fire from lava | Wiki |
| Note block instrument | default (harp) | Wiki |
| Redstone | non-conductor (transparent) | derived from transparency [verify] |
| Spawn surface | no (transparent) [verify] | family rule |
| Piston | normal push; **sticky**: drags adjacent movable blocks; not pulled by non-sticky piston | Wiki |
| Beacon base / fuel | no / no | family listing [verify] |

Clone traps: honey block is the mirror sibling (also 0/0,
`filterLight` 1, friction 0.8) but slows descent on its sides,
does not bounce, and **never sticks to slime** — any shared
"sticky cube" arm that makes them stick to each other, or
gives honey a bounce, is wrong. Glazed terracotta is the
other non-stick exception (push-only).

### 1.2 Bounce and fall damage

- A player or mob falling onto the **top** face takes **no
  fall damage** and bounces to a height proportional to
  impact velocity. Sneaking on landing cancels the bounce
  and still takes no fall damage (current JE; older guides
  claiming sneak restores damage are stale). Holding jump
  gives a normal jump instead [verify].
- Bounce decays fast: 50-block fall → ~22-block bounce,
  255-block fall → ~50, maximum bounce height **57.625**
  blocks. Exact velocity transform (Java reverses and scales
  vertical velocity, commonly cited as ×−1.0 before drag
  integration) is `[verify decompiled]` — acceptance tests
  should pin the Wiki heights, not a guessed factor.
- Side/bottom contact does not bounce, unless a piston is
  moving the block into the entity (see §1.3 launch).
- Most mobs bounce; exceptions include chickens, ghasts,
  bats, phantoms, bees, parrots, vexes (slow-falling /
  flying kinds). Items, falling blocks, minecarts, and boats
  do **not** bounce; particles do.
- Thin blocks on top (carpet, rail, trapdoor, repeater,
  comparator, pressure plate) do not stop the bounce;
  half-blocks (slab, cake) do. This means the landing query
  is "support chain through non-full thin blocks", not just
  the cell directly under the feet [verify exact set].
- Bouncing emits a vibration of frequency 2 (sculk sensor
  consumer; no vibration system here yet).

### 1.3 Piston stickiness

- When a piston pushes a slime block, or a sticky piston
  pulls one, the slime block attempts to move **all adjacent
  blocks** in the same direction. Adjacent slime blocks
  recurse (a 2×2×2 cube moves as a unit and drags everything
  touching the cube). Moved blocks may themselves push
  further blocks in the direction of motion.
- It can move anything a sticky piston can pull, **except
  honey blocks** (slime and honey never stick). Glazed
  terracotta adjacent to moving slime is ignored, not moved.
- An adjacent immovable block (obsidian, bedrock, extended
  piston, …) is simply ignored — the slime block still
  moves. But if an adjacent *movable* block is itself
  blocked by an immovable block, the whole move fails,
  including a sticky pull (piston retracts pulling nothing).
- Liquids are neither moved nor blocking; blocks move into
  their space.
- A non-sticky piston does not pull slime back. A slime
  block is not moved merely because an adjacent non-slime
  block is piston-moved.
- The **12-block piston limit** counts every moved block,
  slime included; exceeding it fails the whole move
  atomically. A piston cannot move itself through a slime
  loop, but multi-piston flying machines work.
- Entities ahead of a piston-pushed slime block are launched
  in the push direction at initial speed **20 blocks/s**
  (exceptions: ender dragon, item frames, paintings).
  Pulling launches nothing. This is the entity-launcher use
  and the workaround for items/falling blocks not bouncing.

### 1.4 Obtaining and uses

- **Compression:** 9 slimeballs filling a 3×3 grid → 1 slime
  block (table recipe). **Reversible:** 1 block → 9
  slimeballs (inventory-legal). True storage block; both
  directions land together.
- **Slimeball source:** slimes (swamp surface at night,
  slime chunks underground), magma-cube crafting
  (magma cream → 2 slimeballs is the reverse; slimeball +
  blaze powder → magma cream), panda sneeze, wandering
  trader. None exist here: no slime mob, no swamp biome, no
  blaze powder.
- **Consumers:** sticky piston (piston + slimeball),
  lead (4 string + slimeball), magma cream, potion of
  Oozing brewing ingredient (awkward potion + slime block).
  Sticky piston blocks exist here but their recipe cannot
  resolve without the slimeball item.
- No natural generation of the block itself.

## 2. Current ZaCraftntion behaviour

- Registry: `glass_def("zc:slime_block")` at state 865
  (`crates/zc-registry/src/builtin.rs:2909`). `glass_def`
  (`builtin.rs:1792`) hard-codes hardness 0.3, opacity 0,
  `RenderLayer::Cutout`, full cube, collision. Props arm
  (`builtin.rs:3951`): blast 0, map 19, `SoundGroup::Grass`,
  friction 0.8. Wrong vs §1.1: hardness (0.3 vs 0 — not
  instant-break in Survival), opacity (0 vs 1), map (19 vs
  1), sound (generic vs dedicated), render layer (Cutout on
  a uniform alpha-180 tile renders effectively opaque;
  needs Translucent, joining the stained-glass/ice sorting
  question). Right: blast, friction data, collision, shape,
  self-drop, item, tile.
- Friction is data only: `props.friction` exists
  (`crates/zc-registry/src/lib.rs:258`, comment even cites
  "slime 0.8") but no movement code reads it — player
  (`crates/zc-sim/src/movement.rs`) and mobs
  (`crates/zc-entities/src/physics.rs`) damp with the flat
  `GROUND_FRICTION` constant. Same unconsumed-field gap as
  the whole ice family. The walk-slowdown (speed factor)
  has no field at all.
- No bounce, no fall protection: player landing zeroes
  `velocity.y` (`movement.rs:313`) with no landing-surface
  query; mob landing computes normal fall damage via
  `compute_fall_damage` (`physics.rs:28,239`) regardless of
  the block landed on. There is no ground-block query seam
  in either path — the same seam ice friction, soul sand,
  cobweb, magma hot floor, and hay/bed fall cushioning all
  wait on.
- No stickiness: the piston engine
  (`crates/zc-behavior/src/piston.rs`) scans a single
  1-cell-wide line up to `PISTON_PUSH_LIMIT` (12) on extend
  and pulls exactly one cell on sticky retract. There is no
  adjacency closure, no recursive slime/honey handling, no
  ignore-immovable-neighbour rule, and no entity launch
  (behaviour cannot see entities at all). Slime currently
  classifies as plain `Movable` via `PushReaction::Normal`.
- Redstone: non-conductor today only by accident of the
  Cutout render layer (`is_redstone_conductor` requires
  `RenderLayer::Opaque`, `redstone.rs:49`); switching to
  Translucent keeps that true, but it is derived, not data —
  the explicit conductor field the glowstone/lamp/grate
  analyses all ask for would pin it.
- Survival-dead: no `zc:slimeball` item anywhere in
  `crates/`, no compression/reverse/sticky-piston recipes,
  no slime mob (`EntityKind` is pig/zombie/villager plus
  item-drop/falling-block), no swamp. Creative/`/give` only.
- Zero pin tests for the row.

## 3. Gap table

| # | Gap | Severity | Blocked on |
|---|---|---|---|
| 1 | No bounce / fall-damage negation (identity 1) | identity | landing-surface query in sim + entities |
| 2 | No piston adjacency closure (identity 2) | identity | piston rewrite, shared with honey |
| 3 | No entity launch on piston push (20 b/s) | identity | behaviour↔entity seam |
| 4 | Hardness 0.3 / opacity 0 / map 19 / Cutout (glass clone) | data bug, XS | dedicated def or parametrised `glass_def` |
| 5 | Friction 0.8 unconsumed; no speed-factor field | shared | ground-surface movement seam (ice family) |
| 6 | No slimeball item, no recipes either direction | survival | item + 2 recipes (XS once item exists) |
| 7 | No slime mob / swamp / slime chunks | survival source | mob + biome waves |
| 8 | Dedicated sound type, spawn-surface, conductor pin | data, XS | sound-group + conductor field |
| 9 | Thin-block-on-top bounce passthrough | polish | landing query design |
| 10 | Vibration freq 2, particles bounce, brewing Oozing | deferred consumers | sculk / particle / brewing systems |

## 4. Dependency-ordered plan

1. **XS data pass** (`zc-registry`): replace `glass_def` with
   a translucent-cube def (hardness 0, opacity 1, Translucent
   layer, full collision) parametrised so honey/ice/stained
   glass share it; map 1; `spawn_surface = false`; pin tests
   (hardness 0 instant break, blast 0, friction 0.8, map 1,
   non-conductor). Add `SoundGroup::Slime` or record generic
   as labelled deviation.
2. **Landing-surface query** (`zc-physics` or shared helper):
   given feet AABB + downward contact, resolve the supporting
   block through thin non-full blocks (carpet/rail/plate
   passthrough set `[verify]`). Consume it in player movement
   and mob physics: on slime contact, negate fall damage,
   reset fall distance, and reflect vertical velocity
   (sneak → no reflect, still no damage; jump held → normal
   jump). Acceptance: 50-block fall bounces ≈22, cap
   ≈57.625, items/falling blocks do not bounce. This seam
   also unblocks ice friction, soul-sand slow, magma floor,
   hay cushion — design once.
3. **Friction/speed consumer**: derive ground damping from
   `props.friction` and add a `speed_factor` field (slime
   slowdown value `[verify]`); shared with ice family.
4. **Piston adjacency closure** (`zc-behavior/src/piston.rs`):
   replace the line scan with Java's structure — collect the
   moved set by BFS: piston line blocks, plus for each moved
   slime/honey block its adjacent movable blocks (excluding
   the opposite sticky type and glazed terracotta), each of
   which pushes its own line; ignore immovable neighbours of
   sticky blocks but fail atomically if a movable block's
   path is blocked; enforce the 12 limit over the whole set;
   sticky retract pulls the closure, non-sticky never pulls
   slime. Honey lands in the same wave (identical closure,
   non-stick pair rule). Acceptance: 2×2×2 slime cube moves
   as unit, slime beside obsidian still extends, blocked
   neighbour fails pull, 13th block fails, flying-machine
   engine cycle works.
5. **Entity launch**: behaviour↔entity intent channel —
   piston-pushed slime launches entities ahead at 20 b/s,
   pull launches nothing. Same seam trial spawner/vault and
   dispenser work needs; do not fake it viewer-side.
6. **Survival chain**: `zc:slimeball` item + 9⇄1 recipes +
   sticky-piston recipe (piston + slimeball) + lead recipe
   when string exists; slime mob with split-on-death and
   swamp/slime-chunk spawning as its own mob wave.
7. **Deferred consumers**: vibration frequency 2 on bounce,
   particle bounce, potion of Oozing brewing, note-block
   harp pin when `instrument` field lands.

## 5. Owner questions

- `--` criteria: recommended held until bounce + piston
  closure + slimeball chain land; the static row alone is
  exactly the fake-parity class Marwan flagged for
  candle/lever. Creative-only interim row already landed —
  keep as labelled deviation or hold marking until step 2?
- Piston closure is a rewrite of a working engine: land it
  as its own wave with the flying-machine acceptance test,
  or batch with honey + glazed-terracotta push-only
  enforcement (recommended together — one closure, three
  sticky rules)?
- Bounce velocity transform: pin acceptance to Wiki heights
  (50→22, cap 57.625) and tune, or wait for decompiled
  constants `[verify]` before implementing?
