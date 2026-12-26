# Stone pressure plate — deep analysis

Status: studied 2026-12-26. `stone_pressure_plate` is absent from
ZaCraftntion: no states, no item, no recipe, and — the real work — no
entity-presence sensing anywhere in `zc-behavior` (it cannot see the
player or entities at all). This document is analysis only: it
allocates no IDs, changes no code or BLOCK-LIST, and does not claim
the block is done (`--`). Landing needs **2 states, 1 item, 0 new
tiles** plus an entity-sensing seam shared by the whole pressure-plate
family (16 wooden/stone variants + 2 weighted in 26.1).

Target edition: **Java Edition**. Bedrock differences (waterloggable
plates) are out of scope; Java plates are not waterloggable and cannot
be broken by fluids.

Sources used:

- Minecraft Wiki, "Pressure Plate" (activation box, support rules,
  strong/weak profile, fluid immunity)
- Local PrismarineJS `minecraft-data` dumps (1.21.11 and 26.1
  `blocks.json`, identical shape both versions)
- Current ZaCraftntion code (`zc-registry`, `zc-behavior/redstone.rs`,
  `zc-sim` interaction, `zc-entities`, `zc-meshing`, `zc-physics`,
  `zc-items`)

## Verdict

The block row is trivial; the identity is an **entity sensor with a
redstone emission profile our model cannot yet express**. Three
separate holes, in dependency order:

1. **Sensing**: `zc-behavior` has no access to player/entity AABBs.
   Activation is entity-driven (step on → powered immediately), and
   release is a scheduled recheck every 20 ticks. Somebody above
   behavior (sim/root) must feed presence in, or behavior gains an
   entity-view parameter. This is the same wall TNT entity damage and
   cobweb slowdown hit.
2. **Emission profile**: powered plate = weak power 15 to all direct
   neighbours + **strong power to the block below only**. Current
   `source_powers_direction` is boolean all-directions (lever) or
   all-but-down (torch); there is no weak/strong distinction per
   direction, and `is_strongly_powered_solid` only recognises
   lever/torch sources. A plate wired as "another lever" would
   strongly power sideways blocks — observably wrong (dust beside a
   block beside the plate would light).
3. **Support**: plate sits on a sturdy top face (rigid or centre
   support shape; fences/panes/walls qualify, leaves do not), pops
   with drop when support is removed, and is **not** washed away by
   water/lava (it contains fluids). No sturdy-face predicate exists
   yet — shared with wall torch/ladder.

Landing an inert 2-state row first would fake parity; land with the
sensing seam, or not at all.

## 1. Minecraft specification

### 1.1 Identity and static properties

| Property | Java Edition stone pressure plate |
|---|---|
| Block states | `powered` ∈ {false, true} = 2, default false |
| Dump identity | 1.21.11 block 258, states 6594–6595; 26.1 block 259, states 6795–6796 |
| Item form | Own item, stacks to 64, drops itself |
| Hardness / blast resistance | 0.5 / 0.5 |
| Tool | Pickaxe fastest; hand harvests (no correct-tool gate) `[verify: dump says mineable/pickaxe, no needs-tool tag known]` |
| Light emission / filtering | 0 / 0, transparent |
| Collision | None (non-solid; entity stands on block beneath) |
| Outline shape | 14×14 footprint centred (1/16 inset each side), height 1/16 unpowered, 1/32 powered |
| Map colour | 11 STONE `[verify]` |
| Sound | Stone sound type; click on/off (stone pitch, higher than wooden) |
| Flammable | No |
| Push reaction | Destroy (piston pops it, drops item) |
| Waterloggable | No (Java); fluids flow around, never break it |
| Note-block instrument | Bass drum (stone class) `[verify]` |
| Recipe | 2 stone side by side → 1 plate (inventory-legal 2-wide) |
| Mob spawning | Mobs do not spawn on pressure plates |

Texture: the plate model reuses the plain `stone` texture on all
faces (no dedicated pressure-plate texture exists in Faithful either —
verified: no `*pressure*` file in f32/f64 block textures). So **0 new
tiles**; meshing crops the stone tile to the 14×14×1/16 box, which
needs sub-box UV cropping the mesher does not do yet (see §3).

### 1.2 Activation (the identity)

- **Who triggers**: players, mobs, and armor stands only. Dropped
  items, arrows, minecarts, falling blocks, XP orbs do **not**
  trigger a stone plate (that is the wooden plate's job; polished
  blackstone matches stone). A minecart's *passenger* can trigger it
  diagonally at a curved rail corner; the cart itself cannot.
- **Detection box**: entity collision box intersecting the plate's
  footprint extruded to **0.25 blocks tall** (not the 1/16 visual).
  Flying/swimming entities within that quarter-block trigger it;
  entities moving fast enough can phase through between ticks.
- **On step**: `powered=true` immediately (entity-inside event, same
  tick), click sound.
- **Release**: after activation the plate schedules a recheck every
  **20 game ticks** (1 s); if no qualifying entity intersects at a
  recheck, `powered=false`. Minimum on-time is therefore up to 20
  ticks depending on phase — stepping off does not release instantly.
  `[verify exact first-recheck scheduling: on activation vs on
  entity exit, against decompiled BasePressurePlateBlock]`
- Multiple entities: any one qualifying entity holds it powered;
  count does not matter (weighted plates differ).

### 1.3 Redstone emission

While powered:

- **Weak power 15** to all six direct neighbours (dust, repeaters/
  comparators facing away, lamps, pistons, TNT, doors adjacent).
- **Strong power** to the block directly below: that block then
  powers dust/devices beside *it*. This is the plate's signature —
  a plate on stone lights dust on the ground next to the stone.
- No power when unpowered; signal is binary 0/15 (no analog level;
  comparator reads 15/0 `[verify]`).

### 1.4 Placement and support

- Placed on top of a block with rigid or centre support shape:
  full cubes, fences, walls, glass panes, hoppers, upside-down
  stairs/slabs, closed trapdoors, scaffolding, etc. **Not** leaves,
  not TNT. Side/bottom attachment is impossible; clicking a side
  face may snap to the top of the block under the destination cell.
- Support removed → plate pops and drops itself (also when the
  support is destroyed by explosion/piston). Timing follows the
  shared immediate-update decision (delay-1 pop is observable).
- Fluids never wash it away — plates are used to dam water/lava.
  This is the opposite of torch/wire wash policy; the wash table
  must be per-block data, not a shape default.
- Piston push: destroyed, drops item. Piston cannot move it.

### 1.5 Family context (design once)

26.1 has 18 pressure plates: stone + polished blackstone (living
only), 14 wooden-class (any entity: 12 wood species + crimson +
warped), light/heavy weighted (`power` 0–15, any entity, recheck
10 ticks, strength = count / ceil(count/10)). All share shape,
support, emission profile, and sensing; they differ in trigger
predicate, state axis, material data, and recipe. The descriptor
should be family-shaped from day one:

```text
PressurePlateKind { trigger: LivingOnly | AnyEntity | Weighted{per},
                    material props, recipe ingredient }
```

Weighted plates additionally need analog emission (power level, not
boolean) — the emission-profile work in §3 should carry a level so
weighted/detector-rail/comparator do not force a second redesign.

## 2. Current ZaCraftntion state

- **Absent entirely**: grep finds no `pressure_plate` in `crates/`;
  only BLOCK-LIST entries. No states/item/recipe.
- **Redstone sources today** (`zc-behavior/src/redstone.rs`):
  `source_powers_direction` knows lever (all 6) and lit torch (all
  but down), boolean only. `is_strongly_powered_solid` checks
  neighbours against that function; `is_neighbor_powering` adds
  powered wire. There is no weak-vs-strong per-direction profile and
  no analog level from a source block.
- **No entity sensing**: `zc-behavior` depends on registry+world
  only; `scheduled_update`/`neighbor_changed` receive no player or
  entity data. Player lives in `zc-sim`, mobs/items in
  `zc-entities` (`EntityKind::{Pig,Zombie,Villager,ItemDrop,
  FallingBlock}` + player). Nothing queries "which AABBs intersect
  this cell" for behavior.
- **Scheduled queue exists** and can carry the 20-tick recheck
  (dedup exact, priorities defined); redstone delay constant is
  1 tick for wire/torch steps.
- **Placement** (`zc-sim` `try_place`): single-cell, support gates
  exist for saplings/ground plants/wheat only; no sturdy-top-face
  predicate, no snap-to-top behaviour.
- **Meshing/physics shapes**: `NonFull` extents tables exist in both
  `zc-meshing` (`non_full_extents`, wire = full footprint 1/16) and
  `zc-physics` (duplicated, drifting — farmland lesson). No 14×14
  inset box, no state-dependent height (powered 1/32), no sub-box
  UV crop (wire UV already deferred).
- **Items**: `zc:stone` exists, so the 2-stone recipe resolves the
  day the item lands. No click sounds (no audio engine at all).

## 3. Gap table

| # | Gap | Severity |
|---|---|---|
| 1 | No entity-presence seam into behavior (player + mobs, living-only predicate, 0.25-tall detection box) | Blocker / identity |
| 2 | Emission profile: weak-all + strong-below, level-carrying; current boolean source model would strong-power sideways | Blocker / identity |
| 3 | 20-tick release recheck scheduling + immediate activation on step (entity-move event, not poll) | High |
| 4 | Sturdy-top-face support predicate (rigid/centre shapes, leaves/TNT excluded) + pop-with-drop on support loss | High (shared wall torch/ladder) |
| 5 | 2 states + item + recipe + props row (0.5/0.5, pickaxe-fast, map 11, Destroy, spawn-surface false) | Trivial once 1–2 land |
| 6 | Shape lockstep: 14×14×1/16 (1/32 powered) outline in meshing+physics, no collision, sub-box UV crop of stone tile | Medium |
| 7 | Fluid immunity (dam behaviour) vs wash-away table; piston pop drops item | Medium |
| 8 | Click sounds, comparator analog read, armor-stand/minecart-passenger triggers | Deferred (no audio/comparator/stands/carts) |

## 4. Implementation plan (dependency-ordered)

1. **Emission profile in `zc-behavior/redstone.rs`**: replace boolean
   `source_powers_direction` with a per-direction profile query
   `source_emission(state, dir) -> Option<Emission{level, strong}>`
   (lever = strong 15 all; torch = strong 15 except down — verify
   torch profile against current tests; plate = weak 15 all +
   strong below). Update `is_strongly_powered_solid`,
   `is_neighbor_powering`, `compute_wire_power` to consume it.
   Pin tests: plate on stone lights ground dust beside stone; plate
   beside stone does **not** strong-power it; dust on plate cell
   neighbours reads 15.
2. **Entity-presence seam**: root/sim passes a plain-data presence
   view into behavior ticks — e.g. `&[(Aabb, EntityClass)]` for
   player+mobs (class: Living / Item / Other), built by the
   composition root from `zc-sim` player + `zc-entities` store.
   Behavior stays dependency-clean. Activation check runs where
   entities move (root calls `pressure_plate_step(world, presence)`
   per tick for plates in cells entities intersect — spatial lookup
   by cell, not scan-all-plates) `[design: exact call site in
   viewer/root tick order, deterministic for replay]`.
3. **Registry**: append 2 states (`powered` false/true, default
   false), `NonFull`, no collision, opacity 0, props arm explicit
   (blast 0.5, map 11, Stone sound, push Destroy, spawn_surface
   false, instrument bass drum when field lands). Family descriptor
   stub for wooden/weighted kinds.
4. **Behavior**: activation sets powered + schedules recheck at
   +20; recheck re-tests presence, releases or reschedules.
   Neighbour wakeups on every powered flip (existing
   `schedule_direct_reactive_neighbors` path) so wire/lamp/piston/
   TNT react. Support-loss pop with drop via drops channel.
5. **Placement** (`zc-sim`): sturdy-top-face gate (shared predicate
   with wall torch/ladder wave), refuse otherwise; snap behaviour
   optional first cut, labelled.
6. **Meshing/physics**: one shared extents definition (kill the
   duplication for this shape at least), powered height switch,
   stone tile with cropped UVs `[verify mesher UV crop approach vs
   full-tile stretch — stretch is observable at 14/16]`.
7. **Items**: block item stack 64, recipe 2× `zc:stone` →
   1, inventory-legal.
8. **Tests**: living vs item-drop trigger, release timing phase,
   strong-below vs weak-side matrix, support pop, fluid dam,
   piston pop drop, recipe.

## 5. Deferred, with reasons

- Wooden/weighted/blackstone variants: same wave if family
  descriptor lands, else follow immediately; weighted needs analog
  emission from step 1.
- Armor stands, minecart passengers: entities do not exist.
- Click audio: no audio engine; record pitch distinction
  (stone vs wooden) for that wave.
- Comparator reading: no comparator; emission level is ready.
- Exact sturdy-face exception table: `[verify]` against decompiled
  support-shape data; FullCube+fence-class first cut must be
  labelled approximation.

## 6. Owner questions

1. Land stone alone, or the full 18-plate family in one wave
   (descriptor + analog emission included)? Recommended: family —
   sensing/emission cost is paid once, variants are rows.
2. Presence seam shape: root-built AABB slice per tick (recommended,
   replay-deterministic) vs behavior polling an entity store trait?
3. `--` criteria: recommended held until sensing + emission matrix
   + support pop + release timing all pin-tested and Marwan steps
   on one in game.
