# pumpkin_stem — deep analysis and exact-parity plan

Block: `minecraft:pumpkin_stem`, with `minecraft:attached_pumpkin_stem`
as its inseparable partner (a mature stem that has produced, or sits
beside, a pumpkin *is* the attached block; analysing one without the
other would plan half a machine). Item form is
`minecraft:pumpkin_seeds`; the fruit is `minecraft:pumpkin` (state 676
here, analysed in `pumpkin.md`). Sources: PrismarineJS minecraft-data
26.1 + 1.21.11 local dumps (blocks/items read directly), Minecraft
Wiki pumpkin-seeds/farming/block-tints pages, and the current tree.
Conflict order: official > structured dump > Wiki. The dump encodes
no growth formula, loot probabilities, map colour, tint, or
flammability, so those are Wiki-sourced; anything not verified
against a decompiled/generator pull is flagged `[verify]`.

## 0. Verdict in one paragraph

Pumpkin stem is **absent entirely** — no states, no
`zc:pumpkin_seeds` item, no tiles bundled, no loot, no recipe — so
the pumpkin block that landed in wave 26 is still survival-
unobtainable: there is no way to grow one and no seed source. This
is not another wheat clone. Wheat's identity is "age in place, harvest
in place"; the stem's identity is **spatial**: at age 7 it stops
ageing and instead, on each successful growth roll, picks **one
random horizontal side** and tries to place a pumpkin in that cell
(air above one of 12 valid ground blocks), converting itself into
`attached_pumpkin_stem` facing the fruit; removing the fruit reverts
it to an age-7 stem that can fruit again, indefinitely. Three traps
for a naive implementation: (1) the fruit attempt must check **only
the one randomly chosen side** — scanning all four sides makes farms
up to 4× too productive and destroys the layout economics the Wiki
tutorial documents; (2) the Faithful stem tiles are **greyscale** and
the colour is a per-age tint (`#00FF00` → `#E0C71C`), so bundling the
tile without a tint channel renders a grey stalk; (3) cloning wheat
imports its known bugs (flat 1/4 growth, night growth stopped by sky
darkening, lootless support pop, farmland dry-revert recognising only
wheat). Land it as a **stem descriptor pair** with melon stem (same
machine, different fruit/seeds/tile), on top of the shared exact
crop-growth function the beetroot analysis already specifies.
Allocation: **12 states** (8 ages + 4 attached facings), **2 tiles**,
**1 item** (seeds); melon twin doubles that. No ids claimed here;
the parent serialises allocation (registry is at 927 states at
analysis time and moving).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified, identical shape in 26.1 (`pumpkin_stem` block id 364,
states 8342–8349; `attached_pumpkin_stem` id 362, states 8334–8337)
and 1.21.11 (ids 363/361, states 8141–8148 / 8133–8136):

- **`pumpkin_stem`: 8 states** `age=0..7`. Hardness **0.0**, blast
  **0.0**, filterLight **0**, emitLight 0, transparent, bounding box
  `empty` (no collision), stack 64 (the seeds item), dump
  `drops: [0]` — i.e. no guaranteed drop; the real loot is the
  age-scaled seed binomial in §1.4. No tool is fastest and there is
  no harvest gate; hand breaks it in 0.05 s (hardness 0 ⇒ 1 tick in
  our mining model).
- **`attached_pumpkin_stem`: 4 states** `facing=north|south|west|east`
  (pointing at the fruit). Same 0.0/0.0/transparent/no-collision row;
  dump `drops: [1109]` in 26.1 (the pumpkin_seeds item id — a
  possible drop, same binomial as age 7, §1.4). It has no item form
  of its own and cannot be placed directly in survival.
- Wiki infobox/tags: map colour **7 PLANT** `[verify — do not clone
  wheat's landed 18]`, block tags `crops` + `bee_growables`, sound
  type `crop` `[verify]`, push reaction Destroy `[verify]`, not
  replaceable `[verify]`, flammability: crops are the non-flammable
  exception among small plants `[verify stem specifically — wheat/
  beetroot analyses pin 0/0 for those]`. Note-block instrument
  default harp (no instrument field here yet, shared deferral).
- **Model/tint (the visible identity):** one greyscale tile
  (`pumpkin_stem.png`, verified present in both Faithful clones,
  single frame, cutout alpha) tinted per age by the stem colour
  ramp, biome-independent: age 0 `#00FF00`, 1 `#20F704`, 2
  `#40EF08`, 3 `#60E70C`, 4 `#80DF10`, 5 `#A0D714`, 6 `#C0CF18`,
  7 `#E0C71C` — i.e. `r = age*32, g = 255 - age*8, b = age*4`.
  Attached stem uses `attached_pumpkin_stem.png` (also in both
  clones) at the constant age-7 colour `#E0C71C`, modelled bent
  toward its facing. The unattached stem's outline/selection box
  grows with age `[verify per-age extents against Mojang models;
  wheat currently uses shared cross extents at every age]`. A
  fully-grown stem therefore has 5 appearances (upright + 4 bent).

### 1.2 Placement and support

Seeds plant **only on farmland** (any moisture 0–7), producing an
age-0 stem. Java crops additionally require **light ≥ 8 at the crop
cell to plant** `[verify stem inherits the shared crop rule and
raw-vs-effective brightness — beetroot analysis §1.2 records the
same open pin for wheat]`. The stem pops with its loot table if the
farmland below is removed, trampled, or reverts to dirt; piston push
destroys it with drops; fluid wash-away pays the same table
`[verify lava vs water]`. Farmland dry-revert must treat a stem
above as a crop (see §2 — today it only checks wheat, so a stem
would not protect its farmland and would then pop lootless: two
bugs for the price of one clone).

### 1.3 Growth and fruiting — exact mechanics

Ageing uses the **shared crop growth-points formula** (identical to
wheat/carrot/potato/beetroot minus beetroot's 2/3 multiplier): on
random tick (mean one per block per 4096/3 ≈ 1365 ticks ≈ 68.3 s at
`randomTickSpeed` 3), if **raw brightness at the stem ≥ 9** (sky
light ignoring time of day — open sky qualifies day and night;
torchlight qualifies underground):

```
f = 1.0
for each of the 3x3 blocks below/around-below the stem:
    g = 3.0 if farmland with moisture >= 1
        1.0 if farmland with moisture = 0
        0.0 otherwise
    if not the centre block: g /= 4
    f += g
if (same stem type north or south) and (same stem type east or west),
   or same stem type on any diagonal:
    f /= 2          // once only; "same" = pumpkin stem vs pumpkin
                    // stem (attached counts? [verify]); a melon
                    // stem neighbour does not penalise [verify]
p = 1 / (floor(25 / f) + 1)   // per random tick
```

Reference points: hydrated alternating rows f=10 ⇒ p=1/3 (7 advances
to maturity, mean ≈ 23.9 min, same as wheat); hydrated solid field
f=5 ⇒ p=1/6; dry rows f=4 ⇒ p=1/7; dry solid f=2 ⇒ p=1/13.

**Fruiting (age 7):** the stem no longer ages. Each successful
growth roll (same p, same light gate) is a fruit attempt:

1. If a pumpkin already occupies any horizontally adjacent cell,
   the stem is (or becomes) attached and makes no attempt — one
   fruit per stem at a time, but unlimited fruit over its life.
2. Otherwise pick **one of the four horizontal directions at
   random**. Only that side is checked; an unsuitable side wastes
   the attempt (this is why one-valid-side farm layouts produce at
   1/4 the theoretical rate — do not "fix" it by scanning).
3. The chosen cell must be **air** (grass/leaf litter/snow layers
   are *not* replaced) with one of these 12 blocks beneath it:
   dirt, coarse dirt, rooted dirt, dirt path, grass block,
   farmland, podzol, mycelium, moss block, pale moss block, mud,
   muddy mangrove roots.
4. On success: place `pumpkin` in the chosen cell, convert the stem
   to `attached_pumpkin_stem` facing it, and if the ground beneath
   the fruit was farmland it **reverts to dirt** (the stem's own
   farmland is untouched).

**Attachment transitions** are neighbour-update driven both ways:
placing a pumpkin beside a mature (age-7) stem converts it to
attached facing that pumpkin `[verify: exact trigger — believed
updateShape scan of the four sides]`; removing the fruit reverts
attached → age-7 stem, which resumes fruit attempts on later growth
rolls. Breaking the fruit does not harm the stem. Bone meal
advances age by **2–5** (capped at 7, same as wheat) but does
**not** force a fruit attempt `[verify — one secondary source
claims an immediate fruit try on reaching 7 via bone meal; the Wiki
tutorial says bone meal does not help produce pumpkins; pin against
decompiled StemBlock before coding]`. Bees pollinating nearby crops
boost growth (`bee_growables`) — shared bee deferral.

### 1.4 Loot — exact distribution

Any tool or hand, instant break. Seeds dropped =
**Binomial(3, (age+1)/15)**, i.e. 0–3 seeds, mean `3(age+1)/15`:

| Age | Nothing | 1 | 2 | 3 | Mean |
|---|---|---|---|---|---|
| 0 | 81.30% | 17.42% | 1.24% | 0.03% | 0.2 |
| 1 | 65.10% | 30.04% | 4.62% | 0.24% | 0.4 |
| 2 | 51.20% | 38.40% | 9.60% | 0.80% | 0.6 |
| 3 | 39.44% | 43.02% | 15.64% | 1.90% | 0.8 |
| 4 | 29.13% | 44.44% | 22.22% | 3.70% | 1.0 |
| 5 | 21.60% | 43.20% | 28.80% | 6.40% | 1.2 |
| 6 | 15.17% | 39.82% | 34.84% | 10.16% | 1.4 |
| 7 / attached | 10.16% | 34.84% | 39.82% | 15.17% | 1.6 |

Fortune does **not** affect stem seed drops `[verify — no
apply_bonus in the stem loot table, unlike wheat seeds]`; Silk
Touch does not return the stem (no block item exists). Support-loss
pop, wash-away, and piston destruction pay the same table;
explosion loot decays by 1/power (shared explosion deferral). Note
the negative space: breaking a young stem usually pays **nothing**
(age 0: 81% empty) — a guaranteed-1-seed clone of wheat's immature
loot would be wrong.

### 1.5 Recipes, sources, consumers

- **1 pumpkin → 4 pumpkin seeds** (shapeless, inventory-legal).
  Shearing a placed pumpkin also yields 4 seeds and leaves a carved
  pumpkin (pumpkin analysis §1; needs shears + use-on-block seam).
- Seed sources: the recipe above, stem loot, chest loot (monster
  room 18.5% ×2–4, mineshaft 27.3% ×2–4, taiga village house
  40.6% ×1–5, woodland mansion 13.5% ×2–4), wandering trader
  1 emerald → 1 seed. Stems generate in woodland-mansion stem-farm
  rooms (taiga village farms are Bedrock-only). Wild pumpkins
  generate in grassy biomes — that plus the recipe is the intended
  survival bootstrap, and neither exists here yet.
- Compost: pumpkin seeds **30%**, pumpkin 65% `[verify both]`.
- Consumers, all absent systems: chicken breeding/leading/growth
  with seeds, villager farmer harvest (farmers harvest pumpkins,
  not stems), "A Seedy Place" advancement. Record, do not fake.

## 2. Current ZaCraftntion behaviour

- **Stem: nothing.** `grep pumpkin_stem crates/` is empty. No states
  in `BUILTIN_DEFS` (927 states), no `zc:pumpkin_seeds` item, no
  stem tiles bundled (only `pumpkin_top`/`pumpkin_side`/
  `carved_pumpkin` in both packs; Faithful `pumpkin_stem.png` +
  `attached_pumpkin_stem.png` verified present in the f32/f64
  clones, greyscale, single-frame), no loot arm, no seeds recipe.
  Pumpkin (676) and carved pumpkin (677) exist as exact static rows
  but are creative-only — no survival source at all.
- **The wheat skeleton it would clone** (states 658–665,
  `sapling_def` cross/cutout/opacity 0/no collision/hardness 0;
  props blast 0, map 18, Grass sound, `random_tick`, push Destroy,
  `drop = None` with age loot in `zc-items`):
  - Placement gate in `zc-sim/interaction.rs` refuses wheat unless
    farmland below — right shape, but wheat-keyed
    (`wheat_age(place_id)`) and missing the Java light ≥ 8 planting
    gate.
  - **Growth is still the placeholder:** `random_tick_wheat` in
    `zc-behavior/src/lib.rs` rolls flat 1/4, subtracts sky
    darkening (open-sky wheat stops at night), and returns early at
    age 7 — the exact point where a stem's real behaviour *starts*.
    There is no growth-points function, no fruit attempt, no
    attached conversion anywhere in the tree.
  - **Support pop is lootless:** `step_ground_plant` pops wheat to
    air with no drop. A stem cloned onto it would pay nothing at
    any age instead of the §1.4 binomial.
  - **Farmland dry-revert recognises only wheat:**
    `random_tick_farmland` reverts dry farmland unless
    `wheat_age(above)` — a stem above would not protect it.
  - `neighbor_changed` is schedule-only (delay-1): attachment
    revert (fruit removed → age-7 stem) would lag a tick and,
    worse, nothing currently re-checks a stem when a neighbouring
    cell changes, because stems don't exist in the reactive set.
- **Tint machinery is channel-based, not per-state RGB:**
  `TintChannel` (None/Grass/Foliage/Water/SpruceLeaves/BirchLeaves)
  packs into 4 flag bits with shader-side colours. There is no
  channel for the 8-step stem ramp; reusing Foliage would render
  every age plains-foliage green (wrong hue, no age read), and
  None renders the greyscale tile raw. This is a real, if small,
  rendering-design decision (see §5), shared with melon stem and
  redstone-wire power tint.
- **Fruit-ground blocks:** 11 of the 12 valid grounds already exist
  as states (dirt, coarse dirt, rooted dirt, grass, farmland,
  podzol, mycelium, moss, pale moss, mud, muddy mangrove roots);
  **dirt path does not**. The ground check must be an explicit
  state set, not a prefix match (snowy podzol/grass variants must
  not sneak in `[verify snowy variants against Java tag]`).
- **Missing shared systems:** hoe tilling (farmland creative-only —
  no use-on-block seam), bone meal use (`zc:bone_meal` item exists,
  inert), shears/carving, trampling, rain hydration, compost field
  on items, bees, villager farming, structure/chest-loot/trader
  seed sources, wild pumpkin generation.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | Block absent: 8 age states + props (map 7 `[verify]`, non-flammable `[verify]`) | Blocker (identity) | XS |
| 2 | Attached partner absent: 4 facing states, bent model | Blocker (identity) | S (geometry) |
| 3 | Item absent: `zc:pumpkin_seeds` (plantable, block-item → age 0) | Blocker (loop) | XS |
| 4 | Tiles absent + greyscale: needs per-age tint ramp, no channel exists | Blocker (visible) | S (tint design) |
| 5 | Growth: needs shared growth-points formula, raw-light ≥ 9; cloning wheat imports flat-1/4 + night-stop | High | S (family fn) |
| 6 | Fruiting machine absent: one-random-side attempt, 12-ground set, farmland→dirt under fruit, attach/revert transitions | High (identity) | M |
| 7 | Loot arm absent: Binomial(3, (age+1)/15) seeds, attached = age 7 | High | XS |
| 8 | Farmland dry-revert + placement gate + support pop are wheat-keyed, not crop-keyed | High (live bug on landing) | XS |
| 9 | Support pop lootless (shared with wheat) | Medium | S (loot-roll intent) |
| 10 | Planting light ≥ 8 gate missing (probably wheat too) | Medium | XS |
| 11 | Recipe absent: 1 pumpkin → 4 seeds (both items then exist) | Medium | XS |
| 12 | Creative inventory would flood 12 stem states | Low | XS (hide-list) |
| 13 | Bone meal +2–5 (no fruit force `[verify]`), shears/carving, bees, compost 30%, seed sources, wild pumpkins | Deferred systems | — |

## 4. Plan (dependency order)

1. **Crop descriptor first, stem second.** Generalise the wheat
   seams into data before adding states (beetroot analysis §4.1):
   `crop_age(id) -> Option<(CropKind, u8)>` beside `wheat_age`, with
   stem kinds carrying fruit state, attached-state base, and seed
   item. Every wheat-keyed check becomes crop-keyed in the same
   commit: placement farmland gate (`zc-sim`), support pop +
   farmland dry-revert protection (`zc-behavior`), creative
   hide-list (hide ages > 0 and all attached facings). Pin test:
   dry farmland under a stem does **not** revert; under air it does.
2. **States + props + tiles.** Append 8 age states
   `zc:pumpkin_stem/a0..a7` and 4 attached states
   `zc:attached_pumpkin_stem/<facing>` via `sapling_def` (cross,
   cutout, opacity 0, no collision, hardness 0); props arm blast 0,
   map **7** `[verify]`, Grass sound interim (dedicated `crop`
   sound group when sound lands — wheat shares this), `random_tick`
   on ages (attached: no random tick `[verify]`), push Destroy,
   `spawn_surface = false`, `replaceable = false`, flammability
   0/0 `[verify]`, `drop = None` (binomial loot in items). Bundle
   `pumpkin_stem.png` + `attached_pumpkin_stem.png` from both
   Faithful clones; mesher tile arm keyed by age/facing; pack.toml
   + resource-pack name list. Attached geometry: bent stem toward
   facing — if multi-box/rotated-cross geometry is not ready, ship
   upright cross as a *named* visual deferral, never a stretched
   inset box. Guard: tile/state count assertions move together.
3. **Stem tint.** Add the age ramp as data (`r=age*32, g=255-age*8,
   b=age*4`; attached = age-7 colour) via the §5 tint decision.
   Pin: age 0 renders `#00FF00`-tinted, age 7/attached
   `#E0C71C`-tinted, melon stem shares the ramp.
4. **Item + loot + recipe.** `block_item("zc:pumpkin_seeds",
   PUMPKIN_STEM)` (places age 0). Loot arm in `resolve_loot`:
   `Binomial(3, (age+1)/15)` seeds — implement as three rolls
   `next_bounded(15) < age+1`, attached treated as age 7; no
   Fortune term. Pin tests: age 0 mean 0.2 / 81.3% empty over
   seeded sweep; age 7 mean 1.6, range 0–3. Recipe 1 pumpkin →
   4 seeds, inventory-legal. This closes the survival loop the
   moment any pumpkin exists.
5. **Exact growth, shared.** Land the growth-points function
   (beetroot analysis §4.4: 3×3 soil scan, same-crop crowding
   penalty, denominator `floor(25/f)+1`, raw-light ≥ 9 with **no**
   darkening subtraction) as the family function; stems use it for
   both ageing and fruit attempts. Fixes wheat's two growth bugs in
   the same wave. Pin tests: hydrated rows denom 3; diagonal
   pumpkin stem triggers penalty, diagonal melon stem does not
   `[verify]`; sky 15 + darkening 11 + block 0 ⇒ grows.
6. **Fruiting machine** (`zc-behavior`, descriptor-driven so melon
   is a second row): age-7 successful roll ⇒ if any adjacent
   pumpkin, convert to attached facing it `[verify trigger]`; else
   roll one of 4 directions, check air + 12-ground explicit set
   (dirt path joins when it lands; snowy variants excluded
   `[verify]`), place fruit, convert to attached, revert farmland
   under fruit to dirt. Neighbour-change arm: attached stem whose
   facing cell no longer holds a pumpkin reverts to age 7;
   age-7 stem beside a pumpkin attaches. Pin tests: one valid side
   ⇒ fruit only ever on that side and ≈1/4 of successful rolls
   produce; four valid sides ⇒ every successful roll produces;
   grass-topped ground never fruits; fruit on farmland leaves dirt
   beneath; harvest fruit ⇒ stem back to age 7 and fruits again;
   second pumpkin never spawns while first stands.
7. **Pop loot.** Route crop support-pop through the loot-roll
   intent channel on `BehaviorOutcome` (shared with wheat/beetroot);
   until it lands, deterministic 0 seeds on pop is the smaller
   deviation than a guaranteed seed `[owner call, same as wheat]`.
8. **Deferred, recorded not faked:** hoe tilling + bone meal
   (+2–5, no fruit force) on the generic use-on-block seam,
   shears/carving seed source, trampling, rain, bees, compost 30%,
   chest/trader/mansion seed sources, wild pumpkin generation,
   per-age outline extents, `crop` sound group, harp instrument.

## 5. Architecture notes

- **Stems are the first crop whose behaviour writes a *neighbour*
  cell and changes its own block identity** (stem ⇄ attached).
  `BehaviorOutcome` already carries multi-cell `edits`, so no new
  channel is needed; the design point is that fruiting, attachment,
  and revert must be one descriptor-driven function shared with
  melon, not two copies — the only per-kind data is fruit state,
  seed item, tile, and key prefix.
- **Attachment revert rides the schedule-only neighbour seam.**
  Delay-1 revert is observable (attached stem pointing at air for a
  tick, fruit attempt timing shifted) but not farm-breaking; the
  immediate neighbour-update seam (already queued for sponge/
  dispenser/beds) is the exact fix. Do not build a stem-specific
  immediate path.
- **Tint ramp vs channel budget.** `TintChannel` has 4 flag bits
  (16 values, 6 used). Options: (a) one `Stem` channel + age read
  from state id in the shader — impossible, shader sees flags not
  ids; (b) 8 channels (ages 0–7, attached reuses age 7) — fits
  (6+8=14 ≤ 16) but spends half the budget on one family, and
  redstone wire (16 power tints) is queued behind it; (c) per-vertex
  RGB tint attribute — the general solution the per-biome-tint work
  already needs, and stem/wire/leaves all become data. Recommend
  (c) if the biome-tint wave is near, (b) as the honest interim
  with the budget cost named. Owner call.
- Age-in-key (`zc:pumpkin_stem/aN`) matches the wheat precedent;
  loot parses the suffix. With wheat/beetroot/stem age-loot crops
  accumulating, passing `BlockStateId` into `resolve_loot` beats
  more key parsing (flagged since the wheat analysis).
- No block entity, no waterlogging, no facing on the ageing form:
  allocation is append-only and save-compatible (palette keys
  `zc:pumpkin_stem/aN`, `zc:attached_pumpkin_stem/<facing>`).

## 6. Owner questions

1. Land pumpkin + melon stems together as one descriptor pair
   (recommended — same machine, melon fruit/seeds/slice loot
   already partially exist), or pumpkin alone first?
2. Tint route: spend 8 of 16 `TintChannel` values now, or wait for
   per-vertex RGB (biome tint) and ship greyscale interim?
3. `--` criteria: after states/item/tiles+tint/loot/exact growth/
   fruiting machine + pins (recommended), with tilling, bone meal,
   shears, and seed sources as named deferrals — or held until the
   survival loop closes (hoe + a wild-pumpkin source)?
4. Wiki constants accepted now (map 7, non-flammable, planting
   light ≥ 8, bone-meal-no-fruit, Fortune-no-effect, crowding
   same-type) vs Mojang/decompiled pull first?
