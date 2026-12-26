# chorus_flower — deep analysis and exact-parity plan

Status: studied; absent entirely (no states, item, tiles, or behaviour
in tree). Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Chorus Flower" (accessed 2026-12-26), Faithful sparse clones
f32/f64, and the current ZaCraftntion code cited inline.

## 0. Verdict in one paragraph

`chorus_flower` is the growth tip and seed of the chorus plant
system, not a decorative cube: 6 states (`age` 0–5, age 5 = dead),
hardness/blast 0.4/0.4, axe-fastest with no harvest gate, filterLight
1, self-drop only when broken directly or shot. Its identity is the
random-tick growth algorithm that builds a branching chorus tree on
end stone in any dimension and any light, plus a strict placement/
support rule (above end stone or chorus plant, or above air beside
exactly one chorus plant; otherwise it breaks with no drop). None of
this exists here: no flower, no `chorus_plant` (64 connection states),
no chorus fruit, no End dimension/generation, and the support-pop
loot channel needed for its no-drop destruction paths is only
partial. Allocation: **6 states, 1 item, 2 tiles**
(`chorus_flower`, `chorus_flower_dead`, both verified in f32+f64);
the plant sibling needs 64 states + 1 tile and is a prerequisite for
anything beyond a planted age-0 flower.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:chorus_flower`, block + item, stack 64 | data (block 657 in 26.1; 655 in 1.21.11) |
| Block states | 6: `age` 0–5 (default age 0); age 5 renders dead texture | data (states 14706–14711 in 26.1) |
| Hardness / blast | 0.4 / 0.4 | data + Wiki |
| Tool | axe fastest, **no harvest gate** — any tool/hand drops itself when broken directly | data (`plant;mineable/axe`, no `harvestTools`) + Wiki |
| Light | emission 0, filterLight 1 (nearly transparent to light) | data |
| Shape | full-cube collision/targeting despite plant look [verify outline] | data (`boundingBox: block`) |
| Map colour | purple family [verify exact id vs generator] | Wiki [verify] |
| Flammable | no [verify] | Wiki |
| Piston | destroyed, **no drop** (push reaction destroy, lootless) | Wiki |
| Water | destroyed by flowing water, no drop | Wiki |
| Note instrument | harp default [verify] | — |

### 1.2 Drops — the lootless paths are the identity

- Broken directly by a player (any tool): drops itself, age reset —
  replanting a harvested dead (age 5) flower starts a new tree.
- Hit by projectile (arrow, trident JE, snowball, egg, fire charge,
  wind charge): drops itself. This is the safe harvest from a tall
  tree and a common farm mechanism.
- Explosion: drops itself subject to explosion drop chance.
- **No drop** when: pushed by piston, washed by water, support block
  destroyed, or placed in an invalid position. Support loss is
  lootless here — the opposite of saplings/ground plants, whose pop
  pays the item. Copying the plant-pop arm would be a parity bug.
- Dump `drops: []` reflects the conditional loot table, not
  "never drops".

### 1.3 Placement and support

Valid iff one of:
1. Block below is end stone, or
2. Block below is chorus plant, or
3. Block below is air **and** exactly one horizontal neighbour is
   chorus plant (branch tip overhanging).

Otherwise the block breaks immediately with no drop. End stone
bricks do **not** substitute for end stone (negative pinned in the
end_stone analysis). Placement is legal in any dimension and any
light level; a flower planted 1 block below the surface does not
grow [verify exact condition — Wiki wording].

### 1.4 Growth algorithm (random tick)

Each random tick, if age < 5 and the block above is air, the flower
attempts to grow. Bone meal has **no effect** (negative pinned).
Light is irrelevant.

Upward attempt probability depends on the unbranched plant column
directly beneath:
- 0–1 plant blocks beneath: 100%
- 2 beneath: 60%
- 3 beneath: 40%
- 4 beneath: 20%
- 5+ / branched structure: no upward attempt [verify table edges]

Upward growth succeeds only if the target cell above and its four
horizontal neighbours are all air; the target becomes a flower of
the **same age** and the old flower becomes chorus plant.

If upward growth does not occur and age < 4, horizontal branching is
attempted: 1–4 branches on an unbranched plant, 0–3 on a branched
one [verify counts], each into a random horizontal direction whose
target and surrounding cells satisfy the air-clearance rule; new
branch flowers get age+1 and the original becomes chorus plant.

If a growth attempt produces no growth, age is set to 5 (dead,
purple/dark texture) and growth stops permanently until harvested
and replanted. Successful growth plays a low teleport-like sound
(`block.chorus_flower.grow`); death plays
`block.chorus_flower.death`.

Outcome statistics (Wiki): a fully grown unrestricted plant yields
1–8 flowers, mean ≈3.7; heights 5 to rarely 22 above the end stone.
These are the acceptance numbers for any implementation — a growth
implementation that yields mean 1 or mean 8 flowers is wrong even if
every individual rule looks plausible.

### 1.5 Generation and consumers

- Natural generation: outer End islands (End Highlands), chorus
  trees at full growth with age-5 flowers at branch tips. No End
  dimension exists here, so no survival source today; do not fake
  overworld scatter.
- Chorus plant blocks drop chorus fruit (50% [verify]); fruit is
  food (teleport on eat), smelts to popped chorus fruit, and
  4 popped → 4 purpur blocks — the purpur source chain recorded as
  absent in the purpur_block analysis. The flower is therefore the
  renewable head of the whole purpur/end-rod economy.
- Bees can pollinate chorus flowers [consumer, deferred].
- Endermen do not pick up chorus flowers [verify negative].

## 2. Current ZaCraftntion behaviour

- Absent entirely: `grep chorus crates/` returns nothing; only
  BLOCK-LIST lines 675–676 (`chorus_plant`, `chorus_flower`,
  unmarked). No states/items/tiles; Faithful tiles
  `chorus_flower.png` + `chorus_flower_dead.png` exist in both
  sparse clones but are not bundled.
- End stone landed (state 681, `builtin::END_STONE`) and its
  analysis already pins "only chorus-flower support, bricks do not
  substitute" — the support target exists, the flower does not.
- Random-tick machinery exists (`zc-behavior` dispatch by
  `props.random_tick`, sapling/wheat/farmland/grass arms) and is the
  natural home: a `chorus.rs` arm beside `sapling.rs`. Caller-seeded
  RNG already satisfies determinism/replay.
- Support-pop exists for ground plants (`lib.rs` plant support
  check) but pays loot through `BehaviorOutcome.drops`; the
  lootless-pop variant chorus needs is the shared loot-intent gap
  recorded for plants generally (replacement-overwrite must also
  stay lootless).
- Placement support gates exist for ground plants/wheat (refuse
  unsupported placement); chorus instead places-then-breaks
  lootless in vanilla — observable difference: the item is consumed
  on invalid placement in Minecraft. Refusing placement would be a
  labelled deviation, not parity.
- No projectiles, no piston-pop loot channel (melon analysis: piston
  pop currently drops nothing — chorus wants exactly that, melon
  wants the opposite; the channel must be per-block data, not a
  global rule), no fluid wash-away, no bees, no food/teleport.

## 3. Gap table

| # | Gap | Severity |
|---|---|---|
| 1 | Block absent: 6 age states, item, 2 tiles | identity |
| 2 | `chorus_plant` sibling absent (64 connection states, fruit loot) — growth has nothing to convert into | identity |
| 3 | Growth algorithm absent (upward table, branching, age-to-5 death, clearance rule) | identity |
| 4 | Placement/support rule absent incl. exactly-one-neighbour overhang case and lootless break | identity |
| 5 | Lootless destruction paths (piston/water/support) vs direct/projectile self-drop — per-block pop-loot data | high |
| 6 | No End generation / survival source | high (deferred with dimension) |
| 7 | Chorus fruit → popped → purpur chain absent | consumer |
| 8 | Grow/death sounds, bee pollination, map colour/instrument pins | low |

## 4. Dependency-ordered plan

1. **XS rows**: allocate 6 age states (age 0 = item/default), item,
   2 Faithful tiles (dead texture only at age 5), props 0.4/0.4,
   axe-fastest no gate, filterLight 1, push Destroy, self-drop.
   Pin tests for static row.
2. **Plant sibling**: `chorus_plant` 64 connection states
   (neighbour-derived, immediate recompute seam shared with
   fence/pane/stairs) + fruit item/loot. Without it, step 3 cannot
   land honestly; a flower-only landing would be creative decoration
   and must be labelled as such.
3. **Growth**: `chorus.rs` random-tick arm implementing §1.4
   exactly; statistical test (seeded, N plants) asserting flower
   yield mean ≈3.7 and height distribution 5–22 — the numbers are
   the spec.
4. **Support/placement**: validity predicate §1.3, lootless break
   on support loss via per-block pop-loot data (shared channel with
   melon/pumpkin piston-break), invalid-placement item consumption.
5. **Consumers**: fruit food + teleport, smelting to popped,
   purpur recipe, End Highlands generation with the dimension wave,
   bee pollination, sounds.

Owner questions: land flower+plant as one family wave (recommended)
vs flower row first as creative-only; `--` criteria (recommended:
held until growth statistics + support/lootless matrix pass, not
held for End generation if creative planting on end stone works —
that loop is dimension-independent in vanilla).
