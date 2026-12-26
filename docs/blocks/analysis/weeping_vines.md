# Weeping Vines — deep analysis

Status: studied 2026-12-26. `weeping_vines` is absent from
ZaCraftntion: no states, no item, no tile in either bundled pack, no
behaviour (`grep -rn weeping crates/` finds nothing; only the two
BLOCK-LIST entries `weeping_vines` / `weeping_vines_plant`). This
document is analysis only: it allocates no IDs, changes no code or
BLOCK-LIST, and does not claim the block is done (`--`).

Landing needs **27 states, 1 item, 2 tiles** for the family — 26
`age` states for the growing head (`weeping_vines`) plus 1 stateless
body block (`weeping_vines_plant`, the next BLOCK-LIST entry, which
cannot be separated from this analysis) — plus four shared systems:
the `#climbable` movement mode (ladder/vine analyses), a
ceiling-attachment placement/support arm with same-tick cascade
breaking, a random-tick downward-growth module, and the use-on-block
seam for bone meal / shears-cropping. The mirror sibling
`twisting_vines` (+ `_plant`) is the same machine with direction
flipped; build one direction-parameterised growing-plant descriptor,
not two copies. Cave vines (glow berries) are the third member of
the same Java class family and should reuse it too.

Target edition: **Java Edition**. Bedrock differences are out of
scope; nothing Bedrock-specific was found that tempts a clone except
shears-cropping, which is Java-only behaviour to *keep*, not drop.

Sources used:

- Minecraft Wiki, "Weeping Vines" (breaking/loot table, growth,
  placement, bone meal, shears, compost, map colour, instrument,
  sound type, tags)
- Local PrismarineJS `minecraft-data` dumps (1.21.11 and 26.1
  `blocks.json` / `items.json`, dump-verified identical for this
  family)
- Current ZaCraftntion code (`zc-registry`, `zc-sim`
  movement/interaction, `zc-behavior`, `zc-meshing`, `zc-physics`,
  `zc-items`, `zc-terrain`)
- `docs/blocks/analysis/ladder.md` and `vine.md` (climbable seam,
  support-pop timing), `sugar_cane.md` (column crop, piston-pop
  loot hole), `composter.md` (compost data)

## Verdict

Weeping vines are not a cube row and not a ground plant; they are a
**two-block hanging column machine**. The identity is four
behaviours: the head **grows downward** on random ticks converting
itself to body as it goes (age 0→25, max 26 segments from a fresh
placement), the whole column is **climbable** with no wall needed,
breaking any segment **cascades** through everything below it with a
33% loot roll per segment, and the tip can be **cropped with
shears** to freeze growth permanently. Landing 27 inert Cross
states without growth + climbing + cascade would be fake parity — a
red decoration that neither hangs, grows, nor holds the player.

The good news: the hosts mostly exist. Cross meshing with cutout
alpha is landed (saplings/flowers/wheat), random-tick dispatch with
caller-seeded RNG is landed (3 samples/section/tick, the exact
Minecraft sampling the growth pacing assumes), `hit.face` placement
context exists in `try_place` (log axis uses it), probabilistic loot
arms exist in `resolve_loot` (gravel/leaves), and both Faithful
tiles are verified in the f32/f64 clones. The missing pieces are
the same shared seams every hanging/climbing plant waits on:
climbable movement, sturdy-face predicate, immediate neighbour
updates, use-on-block (bone meal/shears), and a loot-roll channel
for cascade/piston pops. Weeping vines are a clean proving case for
the growing-plant descriptor because the column is one-dimensional:
no spread, no facing, no connection states.

## 1. Minecraft specification

### 1.1 Identity and static properties

| Property | Java Edition weeping vines |
|---|---|
| Blocks | `weeping_vines` (head, has item) + `weeping_vines_plant` (body, no item) |
| Head states | `age` 0–25 = **26** states, default age 0 |
| Body states | **1**, no properties |
| Dump identity | 26.1: head block 878 (states 20977–21002), body 879; 1.21.11: head 876, body 877; identical hardness/material |
| Item form | `weeping_vines` item only, stacks to 64; body has no item form (Creative pick-block gives the head item `[verify]`) |
| Hardness / blast resistance | 0 / 0 both blocks — instant break with anything |
| Tool | Shears fastest and loot-guaranteeing (§1.4); no harvest gate — hand breaks and rolls loot |
| Light emission / filtering | 0 / 0, transparent |
| Collision | **None** — non-solid, entities pass through (dump `boundingBox: empty`) |
| Outline/targeting | Full-cell box `[verify against Mojang model]`; model is crossed diagonal planes, head tile vs body tile |
| Map colour | 35 NETHER (Wiki) |
| Sound | Dedicated `weeping_vines` sound type (roots-family samples), climb steps use `block.vine.step`, cropping plays `block.growing_plant.crop` |
| Flammable | **No**; does not catch fire from lava (nether plant — do not clone the overworld plant 60/100 row) |
| Push reaction | Destroy `[verify]` (piston pops the segment) |
| Waterloggable | **No**; flowing water washing it away `[verify]` |
| Note-block instrument | Default harp (Wiki) |
| Compost | 50% chance to raise level |
| Tint | None — tile is pre-coloured crimson; no biome tint |
| Tags | `#climbable` (both head and body) |
| Fuel / recipe | Neither — no crafting recipe uses or produces it; not fuel |

Dump trap: `blocks.json` lists `drops: []` for both blocks. That is
the dump failing to represent the probabilistic loot table, not
"no drop" — §1.4 is the real table. Do not land `drop = None` from
the dump.

### 1.2 Head/body column structure

A strand is a vertical column hanging from a support: zero or more
body segments (`weeping_vines_plant`) on top, exactly one head
(`weeping_vines`, carrying `age`) at the bottom tip. A fresh
placement is a lone head at age 0. Each growth step converts the
old head cell to body and places a new head one cell below with
`age + 1`. Consequences that must be pinned, because they are the
farming/decorating mechanics:

- Maximum strand length from one age-0 placement is **26 segments**
  (head reaches age 25 and stops). Age is therefore "segments
  already grown", not a maturity texture — head and body tiles do
  not change with age.
- Breaking the tip head does **not** promote the body above into a
  head. The strand simply stops growing. Regrowth requires placing
  a new vine item under the body (fresh age-0 head — the standard
  length-reset trick) or bone meal (§1.3).
- Placing a vine item under an existing body/head segment is legal
  and creates a new age-0 head there `[verify exact placement
  predicate against decompiled canSurvive]`.
- Natural strands may start with head age > 0, so generated length
  plus remaining growth is capped variably `[verify generation
  age/length distribution]`.

### 1.3 Placement, support, growth, bone meal, shears

- **Placement:** only against the **bottom face** of a block with a
  sturdy downward face (full-cube class), or under an existing
  weeping-vine segment. Side/top faces refuse. Exact sturdy-face
  predicate shared with ladder/wall-torch/sign `[verify]`. No light
  requirement at any point — it grows in the Nether dark; do not
  clone the wheat/sapling light gate.
- **Support survival:** each segment needs the cell above to be a
  sturdy support or another weeping-vine segment. Removing support
  breaks the whole strand below it in the **same tick**
  (neighbour-update cascade), each segment rolling its 33% drop
  (§1.4) regardless of what removed the support. Delay-1 scheduled
  cleanup (our current plant-pop model) leaves a floating climbable
  strand for a tick — observable, and the cascade loot timing is
  wrong. This is the shared immediate-update seam.
- **Growth:** per random tick on the head, **10% chance** to grow
  one segment downward if `age < 25` and the cell below is air
  (replaceable-cell predicate `[verify]` — growth into water,
  plants, or a half-slab top must be pinned). At default random
  tick speed (3 samples/section/tick) the mean interval is
  4096 / (3 × 0.1) ≈ **13,653 ticks ≈ 11.38 minutes per segment**,
  matching the Wiki. Body segments never random-tick. Growth stops
  at age 25 or when blocked below; a blocked head does not bank
  growth.
- **Bone meal:** usable on **any** segment of the strand, extends
  the whole chain downward from the head. Exact segments-per-use
  distribution `[verify decompiled]` — do not guess a number.
  Bone meal on an age-25 (cropped) tip presumably does nothing
  `[verify]`. Dispenser bone-meal behaviour `[verify]`.
- **Shears cropping (Java only):** using shears on the tip head
  sets `age = 25`, permanently stopping growth, plays
  `block.growing_plant.crop`, costs shears durability `[verify]`.
  This is a use-on-block action, not a break. Shears on a body
  segment do nothing special `[verify]`.

### 1.4 Breaking and loot

Instant break (hardness 0) with hand or any tool, head and body
alike. Loot per segment broken directly:

| Method | Drop chance (1 × weeping vines item) |
|---|---|
| Hand / any tool, no Fortune | 33% (1/3) |
| Fortune I / II / III | 55% / 77% / 100% (5/9, 7/9, 9/9) |
| Shears | 100% |
| Silk Touch tool | 100% |
| Unsupported cascade segment | 33% flat, regardless of tool |
| Piston pop / explosion / water wash | `[verify loot + explosion decay]` |

Harvesting is therefore bottom-up: breaking high segments cascades
the rest at flat 33% and forfeits the shears/Fortune guarantee.
Creative break pays nothing (standard). No XP. The item is the
only way back in — body segments never drop a body item.

### 1.5 Climbing

Both head and body are `#climbable`. The movement mode is the
generic one specified in `ladder.md` §1.3: engaging on the feet
cell, downward velocity clamped to −0.15 b/t slide, jump (or
moving into a solid block behind the strand) climbs at 0.2 b/t,
sneak holds position, fall distance resets while in the cell,
horizontal velocity damped. Weeping-vine specifics:

- No wall is required: a free-hanging strand in open air is
  climbable by holding jump while standing in it (Wiki), unlike a
  ladder's wall-backed geometry. Sneak hangs mid-strand.
- Falling into/through a strand: slide clamp applies, so a long
  strand is a fall-arrest — the bone-meal-extend-to-descend trick
  (Wiki) depends on growth + climbing together.
- Mobs climb by the same rules where pathfinding routes them
  `[verify mob roster behaviour]`; spiders keep their own
  wall-climb.
- Climb step sounds (`block.vine.step`) while moving in the cell —
  audio system absent, recorded as polish.

### 1.6 Generation and survival source

- Crimson forest: strands hang from ceiling crevices (netherrack /
  nylium undersides) and from huge crimson fungi (underside of the
  nether-wart-block cap). Lengths variable `[verify distribution]`.
- Bone meal on a crimson fungus grows a huge fungus **with**
  weeping vines on it — the renewable source loop, together with
  bone meal extending existing strands and the 33%/shears harvest.
- No other source: no recipe, no mob drop, no chest loot known
  `[verify]`, wandering trader does not sell it `[verify]`.
- Consumers: climbing/decoration, composter at 50%. Nothing else —
  no crafting ingredient use, not strider/piglin food, enderman
  holdable list does not include it `[verify]`.

Negatives pinned: not flammable, no lava ignition, no light gate,
no biome tint, body has no item, breaking the tip stops growth
(no head promotion), bone meal does not create strands from
nothing (only extends / via huge fungus), shears-crop is Java-only
and must not be dropped as "Bedrock parity".

## 2. Current ZaCraftntion behaviour

- **Absent entirely.** No head/body states, no item, no tiles
  bundled (both Faithful tiles verified present, single-frame
  32×32 / 64×64, in `faithful-ref/f32|f64` — head
  `weeping_vines.png`, body `weeping_vines_plant.png`, distinct
  tiles), no behaviour, no generation. Creative-only is not even
  available today; there is nothing to place.
- **Cross geometry exists.** `BlockShape::Cross` (registry) with
  diagonal cutout quads in meshing already renders
  saplings/flowers/wheat with no collision — the correct model
  class for both segments, assuming the outline/targeting box and
  any random XZ offset match `[verify; plants differ]`. No tint
  channel needed (pre-coloured tile), which avoids the foliage-tint
  question entirely.
- **Random-tick host exists.** `zc-behavior::random_tick` dispatches
  by schema `random_tick` flag with caller-seeded RNG; `zc-sim`
  samples 3 positions/section/tick. A head-only growth arm fits the
  existing dispatch exactly (leaves/sapling/wheat precedent), and
  the 11.38-minute pacing falls out of the sampler for free. But
  dispatch is hard-coded per family (`is_leaves`, `is_sapling`,
  `wheat_age`, grass) — weeping vines need a new arm, ideally a
  growing-plant descriptor shared with twisting/cave vines rather
  than a fourth hard-coded family.
- **Placement context exists, ceiling arm does not.** `try_place`
  receives `hit.face` (log axis, piston/command orientation use
  it), but every plant gate checks the cell **below**
  (`sapling_supported`, ground-plant, wheat-on-farmland). There is
  no sturdy-face predicate, no bottom-face-only placement, and no
  "support is the cell above" survival check anywhere.
- **Support pop is delay-1 and loot-poor.** Ground plants/wheat pop
  via `neighbor_changed` → scheduled step (`step_ground_plant`),
  one tick late, with schema-drop loot only. A strand cascade needs
  same-tick recursive breaking of every segment below with an
  independent 33% roll each — neither the immediacy nor the
  loot-roll intent channel exists (same hole as chorus plant
  cascade and sugar-cane piston pop).
- **No climbable movement.** `grep climb` across sim/physics/
  entities finds nothing (ladder analysis). The player integrator
  has air/fluid media only; a landed strand today would be walked
  and fallen through like tall grass.
- **Loot host is close.** `zc-items::resolve_loot` already does
  probabilistic arms with seeded RNG (gravel flint, leaves), but
  it receives only `def` + held item: no Fortune level (no
  enchantment system), no shears item at all (`ToolTag::Shears`
  exists in the registry with no item behind it), and no way to
  distinguish direct break from cascade pop.
- **Use-on-block seam absent.** Bone meal item exists
  (`zc:bone_meal`, from the bone-block recipe) but is inert: no
  held-item use dispatch, no sneak-bypass, no consumption channel.
  Shears item, shears-crop action, and composter (50% consumer)
  are all absent; `ItemDef` has no `compost_chance` field.
- **No survival source.** Terrain biomes are
  Ocean/Plains/Forest/Desert/RockyHills — no Nether, no crimson
  forest, no huge fungi. `nether_wart_block` and `crimson_nylium`
  rows exist as creative cubes, but nothing generates a strand and
  crimson fungus itself is absent, so even the bone-meal source
  loop has no start.
- **Schema gaps:** no `climbable` flag/tag on `BlockProps`, no
  dedicated sound group (`SoundGroup` has no weeping-vines/roots
  variant), no `instrument` field (harp is the default anyway), no
  compost field. `push` reaction, `random_tick`, `map_color`,
  `replaceable` fields exist and suffice for the static row —
  replaceable value itself `[verify]`.

## 3. Gap table

| # | Minecraft | ZaCraftntion today | Severity |
|---|---|---|---|
| 1 | Head 26 age states + body 1 state, Cross model, 2 tiles | Absent; Cross meshing + Faithful tiles ready | Row work, XS–S |
| 2 | Item places on bottom face / under strand, age 0 | No item; no ceiling placement arm; no sturdy-face predicate | Identity |
| 3 | Head grows down 10%/random tick, age→25, head→body conversion | Random-tick host exists; no growing-plant arm | Identity |
| 4 | Support loss cascades same-tick, 33% roll per segment | Delay-1 pop, schema loot only, no cascade, no loot-roll channel | Identity |
| 5 | Climbable column, jump-climb, sneak-hold, fall arrest | No climbable movement mode at all | Identity |
| 6 | Loot 33% / Fortune 55/77/100 / shears+silk 100% | Probabilistic loot host exists; no shears item, no Fortune/enchants, no break-context | S + shared systems |
| 7 | Bone meal extends from any segment | Bone meal item inert; no use-on-block seam | Shared seam |
| 8 | Shears on tip sets age 25 (crop) | No shears item or use action | Shared seam |
| 9 | Crimson forest + huge fungus generation, renewable loop | No Nether/biomes/fungi; creative-only even after row lands | Source |
| 10 | Compost 50% | No composter, no `compost_chance` field | Consumer |
| 11 | Map 35, harp, dedicated sound, not flammable | Fields exist except sound group / instrument / compost | XS data |
| 12 | Piston pop, water wash, explosion loot | Piston pop lootless generally; wash-away absent | Shared holes |

## 4. Dependency-ordered plan

1. **XS rows + tiles (zc-registry, zc-items, zc-meshing):** 26 head
   states (age 0–25) + 1 body state, Cross shape, opacity 0,
   hardness/blast 0, map 35, ignite/burn 0, push Destroy
   `[verify]`, `random_tick` on head only, spawn-surface false,
   item row stack 64 planting head age 0, both Faithful tiles into
   both packs. Pin tests: state count, head-only random-tick flag,
   body has no item, dump `drops: []` trap not cloned (loot arm
   below owns drops). Decide `replaceable` and outline box from
   Mojang model data first `[verify]`, not by analogy to wheat.
2. **Growing-plant descriptor (zc-registry + zc-behavior):** one
   table — direction (down), head/body state ranges, age cap 25,
   growth chance 10%, support predicate — with weeping as row 0,
   twisting (up) and cave vines as future rows. No per-block
   hard-coded dispatch arm; `random_tick` consults the descriptor.
3. **Growth arm (zc-behavior):** head random tick: age < 25, cell
   below growable `[verify predicate]`, 10% seeded roll → old head
   becomes body, new head below at age+1, both edits in one
   `BehaviorOutcome`. Acceptance: seeded distribution test (mean
   interval ≈13,653 ticks at default sampling), age-25 stop,
   blocked-below stop, body never ticks, length cap 26 from age 0.
4. **Placement + support (zc-sim + zc-behavior):** sturdy-face
   predicate (shared with ladder/wall-torch), bottom-face-only
   placement in `try_place` via `hit.face`, placement under
   existing strand resets age 0. Support survival on neighbour
   update with **same-tick cascade**: recursive break downward,
   each segment emitting a 33% loot roll through a new loot-roll
   intent channel (shared with chorus/sugar-cane). If the
   immediate-update seam is not ready, land delay-1 only as a
   labelled deviation with the floating-strand tick documented —
   owner's call (§5).
5. **Climbable movement (zc-sim + zc-physics + zc-entities):** the
   generic `#climbable` mode from `ladder.md` — registry flag,
   feet-cell query, −0.15 slide clamp, 0.2 jump-climb, sneak-hold,
   fall-distance reset, horizontal damping; player first, mobs
   second. Weeping/twisting/cave vines, ladder, vine, scaffolding
   all consume it; do not build a weeping-only climb.
6. **Loot completion (zc-items):** 33% base arm for head+body,
   shears item + 100% shears/silk path, Fortune table 55/77/100
   when enchantments land, cascade context forcing flat 33%.
   Acceptance: seeded rolls at each Fortune level, cascade rolls
   independent per segment, bottom-up harvest expectation pinned.
7. **Use-on-block actions (zc-sim):** bone meal on any segment →
   extend from head by the verified distribution `[verify]`,
   consume item, sneak-bypass; shears on tip → age 25 + crop
   sound hook + durability. Same seam as door/bed/furnace; composter
   50% lands with the composter wave (`compost_chance` field).
8. **Source (zc-terrain + structures):** crimson forest biome,
   ceiling-crevice strands, huge crimson fungus (natural + bone
   meal on crimson fungus) with strand generation and age/length
   distribution `[verify]`. Until then the block is creative-fed —
   label it as such, do not fake an overworld source.

`--` recommended only after steps 1–6 land end-to-end (place,
grow, climb, cascade, loot) with the source (8) as a named
deferral, or held for generation too — owner's criteria call (§5).
Steps 7–8 complete parity but bone-meal/shears/compost are shared
systems whose timing is not this block's to dictate.

## 5. Owner questions

1. **Family batching:** land weeping head+body alone, or one
   growing-plant wave with twisting vines (mirror) since the
   descriptor is shared? Cave vines too, or later?
2. **Cascade timing:** hold for the immediate neighbour-update
   seam (correct same-tick cascade), or land delay-1 pop as a
   labelled deviation like current ground plants?
3. **Creative-fed landing:** rows + growth + climbing before any
   Nether generation exists (strand obtainable only via
   Creative/`/give`), or hold until crimson forest lands?
4. **`--` criteria:** after place/grow/climb/cascade/loot with
   bone-meal/shears/compost/generation as named deferrals, or only
   at full parity including source?
5. **Climbable order:** ladder first (wall-backed, simpler
   geometry) building the seam, or weeping vines first (free-hanging
   proves no-wall climbing)?

Uncertainties flagged `[verify]` inline, not invented: sturdy-face
predicate exactness, outline box and random offset, replaceable
flag, growth-into-cell predicate, bone-meal extension distribution
and age-25 interaction, shears durability/body behaviour, piston /
water / explosion loot, generation age/length distribution,
pick-block item, enderman/trader negatives, mob climbing roster.
