# Twisting vines — deep analysis

Status: studied 2026-12-26. `twisting_vines` is absent from
ZaCraftntion: no states, no item, no tile in either bundled pack, and
no behaviour (`grep -rn twisting_vines crates/` finds nothing). This
document is analysis only: it allocates no IDs, changes no code or
BLOCK-LIST, and does not claim the block is done (`--`).

Target edition: **Java Edition**.

Sources used:

- Minecraft Wiki, "Twisting Vines" (growth, loot, placement,
  climbing, compost, data values)
- Local PrismarineJS `minecraft-data` dumps (1.21.11 and 26.1
  `blocks.json`/`items.json`, dump-verified identical for this block
  apart from ID numbering)
- Current ZaCraftntion code (`zc-registry`, `zc-sim`, `zc-behavior`,
  `zc-meshing`, `zc-physics`, `zc-items`, `zc-terrain`)
- `docs/blocks/analysis/vine.md` and `ladder.md` (shared climbable
  seam), `sugar_cane.md` (column-crop cascade precedent)

## Verdict

Twisting vines are not a cube row; they are a **two-block upward
growing-plant column** whose identity is three behaviours: the tip
**grows upward** on random ticks (converting its old cell into the
body block `twisting_vines_plant`), the whole column is **climbable**
with no wall needed, and harvest is a **33% drop roll** that shears /
Silk Touch / Fortune III raise to 100%. Landing 26 inert tip states
without the body block, growth, and climbing would be fake parity —
a cyan cross plant that does nothing. The good news: the hosts exist
or are already designed by siblings — random-tick dispatch with
caller-seeded RNG (`zc-behavior`), the Cross shape, the climbable
movement mode designed in `ladder.md`/`vine.md`, and the loot-roll
channel other crops wait on. Twisting vines should land as one family
wave with `twisting_vines_plant` (and ideally mirrored by
`weeping_vines` + `weeping_vines_plant`, the downward twin sharing
every mechanic with the direction flipped).

Allocation: **27 states** (26 tip ages + 1 body), **1 item**,
**2 tiles**.

## 1. Minecraft specification

### 1.1 Identity and static properties

| Property | Java Edition twisting vines |
|---|---|
| Block states | `age` 0–25 = **26** (the growing tip) |
| Sibling block | `twisting_vines_plant`, 1 state, no item form — the body segments below the tip |
| Dump identity | 26.1 block 880, states 21004–21029, item 256; 1.21.11 block 878, states 20802–20827, item 255; plant is the next block in both |
| Item form | Own item "Twisting Vines", stacks to 64; plants the tip |
| Hardness / blast resistance | 0 / 0 (instant break, any tool) |
| Tool | Shears nominally fastest; irrelevant at hardness 0 except for loot (§1.4) |
| Light emission / filtering | 0 / 0, transparent |
| Collision | **None** — non-solid, entities pass through; bounding box "empty" in the dump |
| Map colour | 23 COLOR_CYAN |
| Sound | `weeping_vines` sound type (shared with the crimson twin) |
| Flammable | **No**; does not catch fire from lava (Nether plant — do not clone the overworld plant 60/100 row) |
| Push reaction | Destroy `[verify]` (piston pops segments) |
| Waterloggable | No `[verify]` |
| Note-block instrument | Default harp |
| Compost | 50% chance to raise level |
| Tags | `#climbable` (both tip and plant) |

The age is a **growth budget, not a height**: a freshly placed tip
starts at a random age `[verify placement age distribution — believed
uniform 0–25 like kelp/cave vines, which caps a placed column's
remaining growth]`, and each growth step increments it. At age 25 the
tip stops forever. This is why natural columns vary in final height
and why a farmed column tops out at 26 segments only if the placed
tip rolled age 0.

### 1.2 Placement and support

- Placed on top of any block except transparent blocks (leaves,
  fences, …) — i.e. a sturdy top face, far more permissive than
  sugar cane's soil+water predicate. It can also be placed against
  the side/underneath in the sense that the item places into the
  cell above a support; the column only ever grows **up**.
- Support survival: a segment survives if the block below is a
  sturdy support **or** another twisting-vines segment (tip or
  plant). Removing the base support breaks the whole column above,
  each segment rolling its own 33% drop (§1.4) — the classic
  harvest-by-breaking-the-support farm.
- Breaking a middle segment leaves everything above unsupported;
  those segments break with the 33% roll regardless of the tool used
  on the segment actually mined.
- Timing is the shared immediate-neighbour-update decision: delay-1
  cleanup leaves a floating climbable column for a tick, observable
  and exploitable (climb a column whose base is gone).
- Flowing water/lava washing segments away: `[verify]`; lava does
  not ignite them (not flammable, above).

### 1.3 Growth (the identity)

Random-tick driven; no light requirement (Nether plant).

1. Per random tick on the **tip** block: **10%** chance to grow one
   block upward, if the cell above is air (replaceable `[verify
   exact predicate]`) and age < 25.
2. On growth, the old tip cell becomes `twisting_vines_plant` and a
   new tip appears above with `age + 1`. Body segments never grow,
   never random-tick.
3. Mean pacing at default random-tick speed: one segment per
   ~13,653 game ticks ≈ **11.38 minutes** per column (Wiki figure;
   follows from 10% × 3 samples/section/tick over 4096 cells).
4. **Bone meal** on any segment grows the column immediately
   `[verify segments-per-use distribution — believed 1 + geometric
   tail like other growing plants; do not guess]`. Bone meal on
   warped nylium can also sprout 1–3-tall twisting vines on nearby
   warped nylium / netherrack / warped wart block (that half belongs
   to the nylium analysis; recorded here as the renewable source).
5. **Shears on the tip** set its age to 25 — permanent growth stop,
   with the `block.growing_plant.crop` sound. This is a use-on-block
   action, not a break. Bone meal does not restart a cropped tip
   `[verify]`.
6. Growth into a ceiling simply stops (no age change) and resumes
   if the obstruction is removed before age 25 `[verify]`.

### 1.4 Loot

- Direct break of any segment (tip or plant): **33%** chance of 1
  twisting vines item; Fortune I 55%, II 77%, III 100%.
- Shears or Silk Touch: always 1.
- Unsupported segments breaking from support loss: flat **33%**,
  tool/Fortune of the original break do not carry.
- Explosion: `[verify decay behaviour]`.
- Best harvest is therefore from the top down with shears, or
  support-break farming at 33% per segment.

Note the dump asymmetry: 26.1 `blocks.json` lists `drops: [256]`
(the item) while 1.21.11 lists `drops: []` — the dump's drop field
cannot express the 33% roll either way; the Wiki loot table above is
authoritative. Do not land a guaranteed self-drop from the 26.1 row.

### 1.5 Climbing and entity interaction

- `#climbable`: standing inside any segment and holding jump climbs;
  with a solid block behind, walk-forward also climbs. Sneak hangs
  in place. This is the ladder movement mode with the vine twist —
  no wall required (shared design in `ladder.md`/`vine.md`; constants
  `[verify against decompiled climbable movement]`, not guessed here).
- Fall-damage negation: entering a segment resets fall distance, so
  a placed vine works like a water bucket for landing. (Historical
  bug MC-185695 made this unreliable; current behaviour `[verify]`.)
- Entities inside a segment are exempt from entity pushing and
  cramming damage.
- Mobs pathing/climbing on vines: deferred consumer, recorded.

### 1.6 Generation and sources

- Natural generation only in the **warped forest** biome (Nether):
  on the ground (warped nylium) and on warped huge fungus features.
  Column heights/age seeding at generation `[verify]`.
- Renewable loop: harvest → replant on any sturdy block → bone meal
  or wait. No crafting recipe uses twisting vines (compost only).
- Wandering trader / chest loot: `[verify — believed none]`.

## 2. Current ZaCraftntion behaviour

- **Absent entirely.** No `zc:twisting_vines` or
  `zc:twisting_vines_plant` states, item, or tiles; BLOCK-LIST lines
  899–900 unmarked. Faithful tiles `twisting_vines.png` and
  `twisting_vines_plant.png` verified present single-frame in both
  local clones (32×32 / 64×64) — 2 tiles to copy, no strip cropping.
- **Cross shape exists** (`BlockShape::Cross`, no collision) and is
  the right interim geometry: Minecraft's model is crossed planes
  `[verify exact plane inset/rotation vs our diagonal quads]`.
- **Random-tick host exists**: `zc-behavior` dispatch gated on
  `props.random_tick` with caller-seeded RNG; wheat/farmland/grass/
  leaves/sapling arms are the precedents. No growing-plant arm.
- **No climbable movement**: nothing in `zc-sim`/`zc-physics` reads a
  climbable flag; ladder/vine analyses design the seam, unbuilt.
  Fall-distance reset on entering a medium likewise absent (shared
  with cobweb/soul sand/powder snow medium query).
- **No shears item, no Silk Touch/Fortune** (enchantment context
  absent tree-wide), so the loot table's guaranteed branches are
  inexpressible; the 33% base roll needs the loot-roll intent
  channel other crops (wheat seeds, chorus fruit) already wait on —
  schema `drop` is guaranteed-or-nothing today.
- **Bone meal item exists but is inert** (`zc:bone_meal`, no
  use-on-block seam; `try_place` still hard-codes the lever toggle).
  Shears-crop likewise needs that seam plus a shears item.
- **Support-pop is plant-shaped**: existing pop logic checks the cell
  below for ground plants, delay-1, near-lootless. A column cascade
  with per-segment 33% rolls needs the immediate-update seam +
  loot-roll channel (same hole as sugar cane uproot / chorus felling).
- **No Nether, no warped forest**: terrain has 5 overworld biomes,
  zero vegetation generation. Warped nylium / warped wart block rows
  exist (creative-only), so the bone-meal-on-nylium sprouting source
  has its substrate but no use seam and no biome.
- **Compost**: `ItemDef` has no `compost_chance` field (shared gap);
  the 50% tier is recorded here for that wave.
- Creative inventory would flood 26 tip ages if states land naively;
  items-not-states filtering must show one entry (precedent: wheat/
  farmland flooding noted in earlier waves).

## 3. Gap table

| # | Gap | Severity | Shared with |
|---|---|---|---|
| 1 | No states/item/tiles (27 states, 1 item, 2 tiles) | Blocker | — |
| 2 | No growing-plant growth arm (10% random tick, tip→plant conversion, age cap 25) | Identity | weeping vines, kelp, cave vines |
| 3 | No climbable movement mode | Identity | ladder, vine, scaffolding |
| 4 | No column support cascade with per-segment 33% loot roll | Identity | sugar cane, chorus plant, bamboo |
| 5 | Loot roll inexpressible (33/55/77/100, shears/Silk guaranteed) | High | all chance-loot crops; shears + enchantments absent |
| 6 | No use-on-block seam (bone-meal grow, shears crop-to-25) | High | door/bed/furnace/composter |
| 7 | Fall-distance reset / cramming exemption in medium | Medium | cobweb, powder snow, water |
| 8 | No warped forest / Nether generation; nylium bone-meal sprouting absent | Medium | all Nether blocks |
| 9 | Compost 50% homeless (no `compost_chance` field) | Low | composter wave |
| 10 | Sound type `weeping_vines`, instrument harp unrecorded (no fields) | Low | shared schema gaps |

## 4. Implementation plan (dependency-ordered)

1. **Rows**: append 26 tip states (age 0–25, Cross, opacity 0,
   hardness/blast 0, map 23, `random_tick = true` on tip only,
   push Destroy, not flammable) + 1 plant state (same minus random
   tick) + item (block_item → tip, stack 64) + 2 Faithful tiles.
   Pin tests: hardness 0 instant break, map colour, non-flammable
   (guard against plant-row cloning), tip-only random tick.
2. **Placement/support**: sturdy-top-face predicate for the base;
   segment-on-segment support; creative inventory single entry.
   Placement age roll `[verify distribution first]`.
3. **Growth arm** in `zc-behavior` (new `growing_plant.rs`,
   direction-parameterised so weeping vines reuse it): 10% roll,
   air-above check, tip→plant + new tip age+1, age-25 stop.
   Seeded acceptance tests: mean segments over N ticks, cap
   behaviour, ceiling block/resume, body segments inert.
4. **Cascade + loot**: immediate neighbour-update seam (shared
   decision) breaking unsupported segments upward, each rolling 33%
   via the loot-roll channel; direct-break loot table with
   shears/Silk/Fortune branches landing when those systems do —
   until then land the honest 33% base roll, never guaranteed drop.
5. **Climbable movement** (shared seam from `ladder.md`): jump-to-
   climb inside segment, sneak-hang, fall-distance reset, cramming
   exemption. Acceptance: climb a free-standing column with no wall.
6. **Use-on-block**: bone meal grows (distribution verified first),
   shears set tip age 25 + crop sound; warped-nylium sprouting with
   the nylium wave.
7. **Generation** with the Nether/warped-forest wave; compost field
   with the composter wave.

`--` recommended only after growth + cascade/loot + climbing work
end-to-end in Survival; generation/bone-meal-sprouting as named
deferrals if the Nether is still absent (creative-planted columns
must at least grow, climb, and harvest correctly).

## 5. Owner questions

- Land twisting + weeping as one mirrored family wave (recommended;
  one direction-parameterised growing-plant module), or twisting
  alone first?
- `--` criteria: is creative-planted growth/climb/harvest enough
  while warped-forest generation waits on the Nether?
- Placement age: verify against decompiled/generator data before
  landing the roll — flagged, not guessed.
