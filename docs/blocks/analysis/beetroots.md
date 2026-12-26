# beetroots — deep analysis and exact-parity plan

Block: `minecraft:beetroots` (the crop; item form is
`minecraft:beetroot_seeds`, harvest item is `minecraft:beetroot`).
Analysed at HEAD `ac1e998`. Sources: PrismarineJS minecraft-data
26.1 + 1.21.11 local dumps (blocks/items/recipes read directly),
Minecraft Wiki `Beetroot Seeds` / `Beetroot` / crop-growth
mechanics, and the current tree. Conflict order: official >
structured dump > Wiki. The dump encodes no growth formula, loot
probabilities, map colour, or flammability, so those are
Wiki-sourced; anything not verified against a decompiled/generator
pull is flagged `[verify]`.

## 0. Verdict in one paragraph

Beetroots are **absent entirely** — no states, no
`zc:beetroot_seeds` / `zc:beetroot` items, no tiles bundled, no
loot, no recipes — but this is the cheapest crop left because the
wheat skeleton already exists and beetroots are wheat with three
deltas: **4 ages instead of 8** (age 3 = mature), an extra
**2/3 growth multiplier** (each successful growth roll still has
a 1/3 chance of not advancing), and much weaker bone meal
(**75% chance of +1 age**, vs wheat's 2–5 ages). The trap is
cloning wheat blindly: wheat's landed growth is still a flat 1/4
with night growth wrongly stopped by sky darkening, its support
pop is lootless, and farmland's dry-revert check recognises only
wheat — copying that code would import three known bugs and add a
fourth (beetroot would grow 1.5× too fast and mature in 3 advances
at wheat pacing). Land beetroots as the second member of a shared
crop descriptor (age count, growth multiplier, loot table,
bone-meal rule as data), not as a second copy of
`random_tick_wheat`. Faithful tiles `beetroots_stage0..3.png`
exist in both local clones (f32 + f64); none are bundled yet.
Allocation when implemented: **4 states, 4 tiles, 2 items**
(seeds + beetroot), plus bowl/soup items if the soup recipe lands
in the same wave. No ids claimed here; the parent serialises
allocation (registry is at 874 states, tiles at 415, at analysis
time — both will have moved).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified, identical shape in 26.1 (block id 665, states
14811–14814) and 1.21.11 (block id 663, states 14609–14612):
**4 states** `age=0..3`, hardness **0.0**, blast resistance
**0.0**, filterLight **0**, emitLight 0, transparent, bounding
box `empty` (no collision), stack 64, `drops: [1289]` in 26.1
(the beetroot_seeds item id — a possible drop, not a self-drop;
the crop block has no item form, seeds are the plantable item,
exactly like wheat). Wiki infobox: map colour **7 PLANT** (not
wheat's 18 — do not clone the wheat props arm), **not flammable**,
does not catch fire from lava (crops are the exception among
small plants; wheat's landed 0/0 flammability may actually be
correct for the same reason — audit together, don't sweep),
note-block instrument default harp, sound type `crop` in Java
(Bedrock uses wood — do not clone), push reaction Destroy
`[verify]`, not replaceable `[verify]`, outline/selection height
grows with age `[verify per-age extents; wheat currently uses the
shared cross extents at every age]`. Breaking time 0.05 s with
any tool or hand (hardness 0 ⇒ 1 tick in our mining model).

Items (dump): `beetroot` stack 64, `beetroot_seeds` stack 64,
`beetroot_soup` stack **1**. Food values (Wiki): beetroot
restores 1 hunger (½ drumstick) + 1.2 saturation; soup restores
6 hunger + 7.2 saturation and returns the bowl on eating
`[verify remainder behaviour against item data when food lands]`.

### 1.2 Placement and support

Seeds plant **only on farmland** (any moisture 0–7), and in Java
additionally require **light level ≥ 8 at the crop cell to plant**
(Bedrock: any light; growth needs ≥ 9 in both). This planting
light gate is easy to miss — wheat seeds have the same Java rule
`[verify wheat side]`, and our landed wheat placement checks
farmland only, so the gate is probably missing for wheat too;
record it once in the shared crop placement path, not per crop.
Whether the planting check uses raw or effective brightness is
`[verify]` — growth uses raw (see §1.3), planting is believed to
use the same raw-brightness helper, but pin it before coding.
The crop pops with its loot table if the farmland below is
removed, trampled, or reverts to dirt; piston push destroys it
with drops; fluid wash-away pays the same table `[verify lava
vs water]`. Farmland dry-revert must treat beetroots as a crop
above (see §2 — today it only checks wheat).

### 1.3 Growth — exact formula and the beetroot delta

Shared crop mechanics (same as wheat/carrot/potato): on random
tick (Java `randomTickSpeed` 3 per 16³ section per tick, mean one
random tick per block per 4096/3 ≈ 1365 ticks ≈ 68.3 s), if
age < 3 and **raw brightness at the crop ≥ 9** (sky light ignoring
time of day, so open sky qualifies day and night; torchlight
qualifies underground):

```
f = 1.0
for each of the 3×3 blocks below/around-below the crop:
    g = 3.0 if farmland with moisture ≥ 1
        1.0 if farmland with moisture = 0
        0.0 otherwise
    if not the centre block: g /= 4
    f += g
if (same crop north or south) and (same crop east or west),
   or same crop on any diagonal:
    f /= 2          // once only
base probability p = 1 / (floor(25 / f) + 1)
BEETROOT ONLY: advance with probability p × 2/3
   (equivalently: roll the shared growth chance, then a
    further 1/3 chance the stage does not advance)
```

"Same crop" for the crowding penalty means beetroots next to
beetroots (any age); wheat beside beetroots does not penalise
either `[verify mixed-crop rows against decompiled class check —
believed same-block-class]`. Reference points (interior crop,
farmland all around, mean time = 3 advances × 1365 ticks ÷
(p × 2/3) ÷ 20):

| Layout | f | p × 2/3 per random tick | Mean time to age 3 |
|---|---|---|---|
| Hydrated, alternating rows | 10 | (1/3)(2/3) = 2/9 | ≈ 15.4 min |
| Hydrated, solid field (penalty) | 5 | (1/6)(2/3) = 1/9 | ≈ 30.7 min |
| Dry, alternating rows | 4 | (1/7)(2/3) = 2/21 | ≈ 35.9 min |
| Dry, solid field | 2 | (1/13)(2/3) = 2/39 | ≈ 66.6 min |
| Single farmland, hydrated | 4 | 2/21 | ≈ 35.9 min |
| Single farmland, dry | 2 | 2/39 | ≈ 66.6 min |

So despite the 2/3 penalty beetroots mature faster than wheat
(3 advances vs 7; hydrated rows ≈15.4 min vs wheat ≈23.9 min).
Implementation note: roll the two chances as two bounded rolls
(shared denominator roll, then `next_bounded(3) != 0`) rather
than one combined fraction, so RNG consumption order matches the
family function wheat/carrot/potato will share `[verify Java roll
order — probability is identical either way, replay determinism
only needs our own order pinned]`.

**Bone meal:** one application has a **75% chance to advance
exactly 1 age** (capped at 3), no light requirement; expected
applications from age 0 = 3 / 0.75 = **4** (Wiki's "5⅓" figure
counts differently `[verify]` — the 75%/+1 rule itself is the
pinned part; do not import wheat's 2–5). Bone meal on age 3 does
nothing and is not consumed `[verify consumption-on-fail: a
failed 75% roll on an immature crop does consume]`. Dispenser
bone-meal parity deferred with dispenser.

### 1.4 Loot — exact distribution

Any tool or hand, instant break:

- **Age 0–2:** exactly **1 beetroot seed**. Fortune does not
  change this.
- **Age 3:** exactly **1 beetroot** (Java; Bedrock pays 1–2 —
  do not clone), plus seeds `1 + Binomial(3 + Fortune level, 4/7)`
  — identical seed pool to wheat:
  - Fortune 0: 1–4 seeds, mean 2 5⁄7 ≈ 2.714
    (1: 7.87%, 2: 31.49%, 3: 41.98%, 4: 18.66%)
  - Fortune III: 1–7 seeds, mean 4 3⁄7 ≈ 4.429; beetroot count
    is never Fortune-affected.
- Silk Touch does not return the crop (no block item exists);
  shears have no special behaviour.
- Support-loss pop, wash-away, and piston destruction pay the
  same table; explosion loot decays by 1/power [shared explosion
  deferral].

### 1.5 Recipes and consumers

Dump-verified recipes (both versions): **6 beetroot + 1 bowl →
1 beetroot soup** (shapeless, needs table in our recipe model
`[verify grid size: 7 ingredients ⇒ table-only, correct]`),
**1 beetroot → 1 red dye**. Our `zc:red_dye` item already exists
(poppy route); `zc:bowl` and `zc:beetroot_soup` do not. Compost:
beetroot **65%**, beetroot seeds **30%** (composter analysis
already pins both; no compost field on items yet). Other
consumers, all absent systems: pig breeding/attraction (beetroot
is a pig food), villager willingness (12 beetroots) and farmer
harvest/replant (villagers can harvest and replant beetroot
seeds), farmer trade 15 beetroot → 1 emerald, chicken breeding/
parrot taming with seeds, "A Seedy Place" advancement. Record,
do not fake.

### 1.6 Survival sources

Unlike wheat seeds (grass), beetroot seeds have **no ambient
source**: village farm plots (desert villages 20% of plots,
plains 5% `[verify other village styles]`), chest loot (monster
room 18.5% ×2–4, mineshaft 27.3% ×2–4, End City ~20.4% ×1–10,
snowy village house 66.3% ×1–5, woodland mansion 13.5% ×2–4),
trail-ruins suspicious gravel 2.2% ×1, wandering trader 1
emerald → 1 seed. None of villages/structures/traders exist yet,
so even after the crop loop lands, beetroots are
creative-seeded in survival until a structure/loot wave — same
class as several landed blocks; label it, don't invent a grass
drop.

## 2. Current ZaCraftntion behaviour

- **Beetroots: nothing.** `grep beetroot crates/` is empty. No
  states in `BUILTIN_DEFS` (874 states), no items, no tiles
  bundled (415 tiles; Faithful `beetroots_stage0..3.png` verified
  present in both `~/workspace/faithful-ref/f32` and `f64`), no
  loot arm, no recipes. Only mentions are in other analyses
  (composter compost table, farmland crop list, suspicious-gravel
  loot table).
- **The wheat skeleton it would clone** (states 658–665,
  `sapling_def` cross/cutout/opacity 0/no collision/hardness 0;
  props blast 0, map 18, Grass sound, `random_tick`, push
  Destroy, `drop = None` with age loot in `zc-items`):
  - Placement gate in `zc-sim/interaction.rs` refuses wheat
    unless farmland below — correct shape, but wheat-specific
    (`wheat_age(place_id)`) and missing the Java light ≥ 8
    planting gate.
  - Seeds are plantable (`block_item("zc:wheat_seeds", WHEAT)`)
    and loot is landed (age < 7 → 1 seed; age 7 → 1 wheat +
    `1 + Binomial(3, 4/7)` seeds) — the two blockers from the
    wheat analysis are fixed; beetroots can copy this pattern
    directly.
  - **Growth is still the placeholder:** `random_tick_wheat`
    rolls flat 1/4 and subtracts sky darkening, so open-sky
    wheat stops growing at night. Cloning it for beetroots
    imports both bugs plus wrong pacing (flat 1/4, 3 advances ⇒
    ≈13.7 min everywhere, hydrated or dry, day only).
  - **Support pop is lootless:** `step_ground_plant` pops wheat
    to air with no drop (only dead_bush pays a stick). Minecraft
    pays the age table. Beetroots would inherit this.
  - **Farmland dry-revert recognises only wheat:**
    `random_tick_farmland` reverts dry farmland to dirt unless
    `wheat_age(above)` — a beetroot (or carrot/potato/stem) above
    would not protect it, and the crop would then pop lootless.
    This is a live bug the moment a second crop lands.
  - Creative inventory (`zc-ui/state.rs`) lists registry states
    with a hide-list for variants; wheat ages 659–665 and
    farmland moistures are not hidden, so beetroots would flood
    4 more entries unless the hide-list learns crop ages.
- **Missing shared systems** (same list as wheat): hoe tilling
  (farmland itself is creative-only — no use-on-block seam),
  bone meal use (`zc:bone_meal` item exists, inert), trampling,
  rain hydration, Fortune context in loot, food/eating (no
  hunger model — beetroot/soup would be inert materials),
  compost field, villager farming, village/structure generation,
  bees pollination growth boost.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | Block absent: 4 age states + props (map 7, not wheat's 18; non-flammable) | Blocker (identity) | XS |
| 2 | Items absent: `zc:beetroot_seeds` (plantable, block-item → age 0), `zc:beetroot` | Blocker (loop) | XS |
| 3 | Tiles absent: `beetroots_stage0..3` in both packs + mesher arm | Blocker (visible) | XS |
| 4 | Growth: needs shared growth-points formula × 2/3, raw-light ≥ 9; cloning wheat imports flat-1/4 + night-stop bugs | High | S (family function) |
| 5 | Loot arm absent: age 0–2 → 1 seed; age 3 → 1 beetroot + 1+Binomial(3,4/7) seeds | High | XS |
| 6 | Farmland dry-revert + placement gate + support pop are wheat-keyed, not crop-keyed | High (live bug on landing) | XS |
| 7 | Support pop lootless (shared with wheat) | Medium | S (loot-roll intent channel) |
| 8 | Planting light ≥ 8 gate missing (probably wheat too) | Medium | XS |
| 9 | Recipes: beetroot → red dye (item exists); soup needs bowl + soup items, stack 1 | Medium | XS–S |
| 10 | Bone meal 75%/+1 (≠ wheat 2–5) | Medium | M (use-on-block seam) |
| 11 | Creative inventory floods 4 ages | Low | XS (hide-list) |
| 12 | Food values, compost 65/30, pig/villager/trade, village/loot sources, bees | Deferred systems | — |

## 4. Plan (dependency order)

1. **Crop descriptor first, beetroot second.** Generalise the
   wheat seams into data before adding states: a crop table in
   `zc-registry` (key prefix, age range/max age, growth
   multiplier numerator/denominator, mature loot, bone-meal
   rule) or at minimum `crop_age(id) -> Option<(CropKind, u8)>`
   beside `wheat_age`. Every wheat-keyed check becomes
   crop-keyed in the same commit: placement farmland gate
   (`zc-sim`), support pop + farmland dry-revert protection
   (`zc-behavior`), scheduled-update priority, creative
   hide-list (hide ages > 0 for all crops). Pin test: dry
   farmland under beetroot age 0 does **not** revert; under air
   it does.
2. **States + props + tiles.** Append 4 states
   `zc:beetroots/a0..a3` via `sapling_def`; props arm blast 0,
   map **7**, Grass sound interim (dedicated `crop` sound group
   when sound lands — wheat shares this), `random_tick`, push
   Destroy, `spawn_surface = false`, `replaceable = false`,
   flammability 0/0 (correct here, unlike most plants),
   `drop = None` (age loot in items). Bundle
   `beetroots_stage0..3.png` from both Faithful clones, mesher
   tile arm keyed by age, pack.toml + resource-pack name list.
   Guard: tile count and state count assertions move together.
3. **Items + loot.** `block_item("zc:beetroot_seeds", BEETROOTS)`
   (places age 0), `material("zc:beetroot")`. Loot arm in
   `resolve_loot` mirroring wheat's: age < 3 → 1 seed; age 3 →
   1 beetroot + `1 +` three Bernoulli(4/7) rolls, written as
   `3 + fortune` trials with fortune = 0 today. Pin tests: ages
   0–2 exactly 1 seed over RNG sweep; age 3 beetroot always 1,
   seeds in 1..=4, seeded mean ≈ 2.714.
4. **Exact growth, shared.** Land the growth-points function
   from the wheat analysis §4.3 (3×3 soil scan, crowding penalty
   by same-crop class, denominator `floor(25/f)+1`, raw-light
   ≥ 9 gate with **no** darkening subtraction) as the family
   function, with beetroot's extra `next_bounded(3) != 0` roll.
   This fixes wheat's two growth bugs in the same wave — do not
   land beetroots on the placeholder and "fix later", or two
   crops encode the wrong pacing. Pin tests: hydrated rows
   denom 3 (wheat) and beetroot advance rate 2/9 over seeded
   sample; solid hydrated denom 6; dry solid denom 13; diagonal
   beetroot triggers penalty, diagonal wheat does not `[verify
   mixed-crop]`; sky 15 + darkening 11 + block 0 ⇒ grows.
5. **Planting light gate.** Add raw brightness ≥ 8 at target
   cell to the shared crop placement path (wheat included),
   after pinning raw-vs-effective `[verify]`. Pin: farmland in
   darkness refuses seeds, torchlit farmland accepts.
6. **Recipes.** Beetroot → red dye (1→1, inventory-legal) now.
   Soup: add `zc:bowl` (stack 64) + `zc:beetroot_soup`
   (stack **1** — check `ItemDef` supports per-item stack size;
   if not, that field is the real work) + 6 beetroot + bowl
   recipe, table-required. Food/eating values recorded for the
   hunger wave, not faked as material behaviour.
7. **Pop loot.** Route crop support-pop through the loot-roll
   intent channel on `BehaviorOutcome` (shared with wheat/
   grass/fern wash-away); until it lands, deterministic 1 seed
   on pop is the smaller deviation `[owner call, same as wheat]`.
8. **Deferred, recorded not faked:** hoe tilling + bone meal
   (75%/+1) on the generic use-on-block seam, trampling, rain
   hydration, Fortune context, hunger/food, compost field
   (65/30 pinned), pig breeding, villager farming/trades,
   village farm + chest-loot seed sources, bee pollination,
   per-age outline extents, `crop` sound group, harp instrument
   field.

## 5. Architecture notes

- Beetroots are the **second crop**, which is exactly when the
  wheat-specific seams (`wheat_age` checks in sim/behavior/UI,
  farmland revert, flat growth) must become a crop family —
  carrot/potato (8 ages, self-planting item) and melon/pumpkin
  stems (attached-fruit logic) are already queued behind it.
  Descriptor-as-data now prevents four copies of
  `random_tick_wheat` with four pacing bugs.
- Age-in-key (`zc:beetroots/aN`) matches the wheat precedent;
  loot parses the key suffix. If carrot/potato make it three
  age-loot crops, prefer passing `BlockStateId` into
  `resolve_loot` over more key parsing (wheat analysis already
  flagged this limit).
- The 2/3 multiplier and 75% bone meal are **per-crop data**,
  not branches: descriptor fields `growth_keep: (2, 3)` and
  `bone_meal: ChancePlusOne(75)` vs wheat's `Always` /
  `Range(2, 5)` keep the family function branch-light.
- No block entity, no waterlogging, no facing: allocation is
  trivially append-only and save-compatible (palette keys
  `zc:beetroots/aN`).

## 6. Owner questions

1. Land beetroots together with the shared exact-growth fix
   (recommended — one wave, wheat pacing fixed too), or
   beetroot rows first on placeholder growth like wheat did?
2. `--` criteria: after states/items/tiles/loot/exact growth/
   crop-keyed farmland + pins (recommended), with tilling, bone
   meal, food, and seed sources as named deferrals — or held
   until the survival loop closes (hoe + a seed source)?
3. Soup in the same wave (needs bowl + stack-1 item support) or
   dye recipe only, soup with the food wave?
4. Wiki constants accepted now (map 7, non-flammable, planting
   light ≥ 8 raw-vs-effective, mixed-crop crowding) vs
   Mojang/decompiled pull first?
