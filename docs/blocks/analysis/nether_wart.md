# nether_wart — deep analysis and exact-parity plan

Block: `minecraft:nether_wart` → proposed ZaCraftntion
`zc:nether_wart/a0..a3`, item `zc:nether_wart`. **Absent
entirely** today: no crop states, no item, no stage tiles, no
placement/growth/loot behaviour. The similarly named
`zc:nether_wart_block` already exists as state 695, but it is
the crimson-forest/storage cube, not this crop and not a
substitute for it. Counts only, no ids claimed: **4 states /
1 item / 3 tiles**. Sources: PrismarineJS minecraft-data
26.1 + 1.21.11 local dumps (read directly), Minecraft Wiki
`Nether Wart` (growth, loot, generation, recipes, compost),
and the current ZaCraftntion tree. Conflict order: official >
structured dump > Wiki. The dump encodes no growth chance,
loot distribution, map colour, flammability, or outline
shape, so those are Wiki-sourced; constants not verified
against Mojang model/decompiled data are flagged `[verify]`.

## 0. Verdict in one paragraph

Nether wart is a small crop with unusually strict identity
rules, and almost every wheat rule is the wrong rule for it.
It has **4 ages (0–3)** but only **3 textures** because ages
1 and 2 share `nether_wart_stage1`; it plants **only on soul
sand** — explicitly not soul soil, farmland, dirt, or
netherrack — grows in any dimension, ignores light, water,
hydration, neighbours, and bone meal, and advances on a flat
**10% roll per random tick**. Immature plants return exactly
the one planted wart; age 3 pays **2–4**, with Fortune
raising only the maximum by one per level (Fortune III:
2–7). The item is simultaneously planting stock, the base
brewing ingredient (water bottle → awkward potion), a
crafting ingredient for nether wart block and red nether
bricks, a 65% compost input, and a master-cleric trade good.
ZaCraftntion already has the two support neighbours that make
the key negative test possible — soul sand (state 675) and
soul soil (state 827) — plus wheat's cross-crop skeleton, but
that skeleton is hard-coded to `wheat_age()`, farmland, light
≥ 9, and a flat 1/4 roll. Landing wart by cloning wheat
would therefore be wrong in support, pacing, light, loot,
and bone-meal behaviour. It should land either as a row in
the proposed crop descriptor (with its own support/growth
parameters, not wheat's) or as a small explicit arm; the
descriptor is preferred because carrots/potatoes/beetroots
already need the same generalisation.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified (26.1 block 384 / 1.21.11 block 383, identical
shape): **4 states** `age=0..3`, hardness **0.0**, blast
resistance **0.0**, filterLight **0**, emitLight **0**,
transparent, bounding box `empty` (no collision), stack 64,
`drops: [1120]` in 26.1 (the nether wart item id; the crop's
item form is the wart itself, used as planting stock). Item
dump: `nether_wart`, stack 64, no food/tool data.

Wiki: map colour **28 COLOR_RED** (same value already landed
on `zc:nether_wart_block`), **not flammable** and does not
catch fire from lava — do not clone the generic plant
flammability row. Dedicated Java sound type
(`block.nether_wart.break`, `item.nether_wart.plant`; hit/
step/fall fall back to stone sounds). Push reaction Destroy
(crop class; piston harvest is a standard farm technique),
not replaceable, instant break with any tool or hand, no
harvest gate, no Silk Touch crop return. Instrument and
exact per-age outline heights are not in the dump
`[verify]`; Wiki notes the age-2/3 hitbox relationship only
loosely ("stage 3 is three pixels taller" than the shared
middle texture stages), so exact outline extents per age
must come from Mojang model data before wiring, not be
guessed. The model is the crop "hash"/cross class with a
one-pixel downward offset (bottom texture row hidden in the
soul sand), not a full cube and not an inset box.

Visual stages: ages map many-to-one onto three textures —
age 0 → `nether_wart_stage0`, ages 1–2 →
`nether_wart_stage1`, age 3 → `nether_wart_stage2`.
Faithful `nether_wart_stage0/1/2.png` verified present in
both the `f32` and `f64` clones; neither pack bundles them
yet (only `nether_wart_block` and `warped_wart_block` tiles
are in tree).

### 1.2 Placement and support

- Plants **only on soul sand**. Soul soil is the famous
  near-miss and must refuse; farmland/dirt/sand/netherrack
  likewise. This is a single-block support predicate, not a
  soil tag.
- No light, water, hydration, or dimension requirement:
  wart planted on soul sand grows in the overworld, the End,
  or a sealed dark box at the same rate as in the Nether.
- Placement can be aimed against side/underside faces as
  long as the resulting cell sits on soul sand (Java 1.14+);
  the support test is on the cell below the crop, not the
  clicked face.
- If the soul sand below is removed or replaced, the crop
  pops and pays its loot table (age-dependent, §1.4).
  Piston push destroys it with loot. Flowing water/lava
  wash-away destroys it with loot [shared fluid deferral].
- No trampling mechanic (soul sand is not farmland; jumping
  on it does not revert it), no moisture state to track.

### 1.3 Growth — exact rule

On random tick, if age < 3: advance one age with
probability **10%** (`next_bounded(10) == 0` equivalent).
That is the whole formula:

- No light gate (grows at light 0).
- No hydration/neighbour growth-points, no same-crop
  penalty, no biome/dimension factor.
- **Bone meal does nothing** — not consumed, no particles,
  no advance. This negative must be pinned; a generic
  crop bone-meal arm sweeping wart in would be a parity bug.
- At default random-tick speed the mean is ≈13,653 game
  ticks (≈11.38 min) per age step, ≈40,960 ticks
  (≈34.13 min) planting → mature. Variance is large; the
  only throughput lever is more plants, plus Fortune at
  harvest.

Do not clone wheat's current flat 1/4 roll or its
sky-darkening light gate; wart is slower (1/10) and
light-blind.

### 1.4 Loot — exact distribution

Any tool or hand, instant break:

- **Age 0–2:** exactly **1 nether wart**. Fortune does not
  change this.
- **Age 3:** **2–4 nether wart** uniform (mean 3). Fortune
  raises the maximum by 1 per level: Fortune I 2–5,
  II 2–6, III 2–7. It does not raise the minimum.
  Exact distribution shape beyond min/max/mean
  `[verify against loot table]` before pinning percentages;
  the min/max contract is Wiki-explicit.
- Support-loss pop, wash-away, and piston destruction pay
  the same table; explosion loot decays by 1/power [shared
  explosion deferral].
- No seed/produce split: the drop is the planting stock
  itself, like carrots/potatoes, unlike wheat.

### 1.5 Item consumers and survival sources

- **Brewing (identity consumer):** nether wart + water
  bottle → awkward potion, the base of nearly every potion
  (Weakness is the exception). No brewing stand, bottles,
  potions, or status effects exist in tree, so a landed
  wart item would be plantable/craftable but not brewable —
  label, do not fake.
- **Nether wart block:** 9 nether wart → 1 block,
  **one-way** (the block cannot be crafted back; this is
  why wart-block composting/storage is a trap). The block
  row already exists (state 695, hoe, map 28); the recipe
  does not. Landable the day the item lands.
- **Red nether bricks:** 2 nether wart + 2 nether brick
  *items* (checkerboard) → 1 red nether bricks. The block
  row exists; the `zc:nether_brick` item does not (it comes
  from smelting netherrack — no furnace), so this recipe
  cannot resolve yet. Do not substitute the nether bricks
  block for the item.
- **Compost:** 65% chance to raise compost level. No
  composter/`compost_chance` item field yet (only the
  leaves descriptor carries compost data, consumerless).
- **Trade:** master cleric buys 22 nether wart for
  1 emerald, stock 12. Villager is a placeholder; no
  professions/trades.
- **Generation (survival source):** nether fortress soul
  sand gardens near stairwells (Wiki: twenty plants in the
  garden structure) and housing-unit bastion courtyards;
  fortress chests 3–7 at 17.9%. No Nether dimension,
  structures, or chest loot exist here, so wart would be
  creative-fed until one source lands — same labelled class
  as carrots/potatoes. Soul sand itself is also
  creative-only today (no Nether generation), which makes
  the whole farm loop creative-fed, not just the seed.
- **Advancement:** planting wart counts for "A Seedy
  Place" (one of 7 qualifying crops). No advancement
  system; recorded only.

Negatives pinned: not edible, not fuel, bone meal inert,
soul soil does not support it, nether wart block does not
uncraft into wart, wart does not grow on farmland, light
and water are irrelevant, Fortune never helps immature
plants, chicken breeding use was removed in 1.8 (do not
clone).

## 2. Current ZaCraftntion behaviour

- **Crop:** absent in every layer — no registry states, no
  `zc:nether_wart` item, no stage tiles in either Faithful
  pack, no loot arm, no behaviour. `BLOCK-LIST.md` line is
  unmarked. `grep -rn nether_wart crates/` matches only
  `nether_wart_block` (state 695, tile 236) and
  `warped_wart_block`.
- **Support blocks exist:** soul sand state 675
  (`opaque_cube`, shovel, map 26, Sand sound) and soul soil
  state 827 are both landed with items and tiles, so the
  soul-sand-only predicate and the soul-soil refusal test
  are expressible today. Soul sand's own identity gaps
  (slowdown/sink/bubble column) are recorded in
  `soul_sand.md` and do not block wart.
- **Wheat template it must not clone blindly:**
  - `zc-sim/interaction.rs`: placement gate is
    `wheat_age(place_id)` → farmland below, hard-coded.
    Wart needs soul sand below and no light check.
  - `zc-behavior::step_ground_plant`: support pop knows
    wheat/farmland, ground plants, mushrooms — and pays
    almost nothing (lootless pop, dead-bush stick aside).
    Wart pop must pay age loot.
  - `random_tick_wheat`: flat 1/4 roll behind a light ≥ 9
    gate that subtracts sky darkening. Wart needs 1/10
    with no light term at all.
  - `zc-items::resolve_loot`: wheat arm parses the
    `zc:wheat/aN` key suffix; a second age-loot crop hits
    the two-precedents limit noted in `wheat.md`/`carrots.md`
    — pass `BlockStateId`/descriptor+age instead of adding
    a second key-parse arm. No enchantment/Fortune context
    exists, so the Fortune maximum-widening is recorded,
    not implemented, exactly like wheat seeds.
  - `zc-meshing/tiles.rs`: per-age tile match on
    `wheat_age`; wart needs the many-to-one 4-age/3-tile
    mapping, and cross extents shared with saplings/crops
    (per-age outline heights `[verify]`, §1.1).
- **Consumers:** no brewing/potions/status effects, no
  composter or item `compost_chance`, no villager trades,
  no `zc:nether_brick` item or furnace for the red-bricks
  recipe, no Nether/structures/chest loot for a survival
  source. The 9→1 wart-block recipe is the only consumer
  landable with the item itself.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | Crop/item/tiles absent entirely (4 states, 1 item, 3 tiles) | Identity | S |
| 2 | Soul-sand-only placement/support predicate (soul soil must refuse) not modelled; crop seams hard-coded `wheat_age`/farmland | High | S (descriptor row or explicit arm) |
| 3 | Growth arm absent; wheat's 1/4 + light gate would be wrong if cloned (wart: 1/10, light-blind, bone-meal-inert) | High, player-visible pacing | XS once dispatched |
| 4 | Age loot absent (0–2 → 1; 3 → 2–4, Fortune widens max only); support/piston pop currently lootless | High | S (loot-roll intent channel, shared) |
| 5 | 9 wart → nether wart block recipe absent (block exists, one-way) | Low | XS once item lands |
| 6 | Brewing identity absent (awkward potion; no stand/bottles/effects) | High (item identity) | L (own system wave) |
| 7 | No survival source (fortress/bastion generation, chest loot; soul sand also creative-only) | High (creative-fed) | L (Nether + structures) |
| 8 | Red nether bricks recipe blocked on `zc:nether_brick` item + furnace | Medium | M (smelting wave) |
| 9 | Compost 65%, cleric trade, advancement absent | Deferred systems | — |
| 10 | Map colour 28 / non-flammable / dedicated sound / outline heights / loot distribution shape unverified in dump | Low | XS data audit |

## 4. Plan (dependency order)

1. **Land the row:** 4 states `zc:nether_wart/a0..a3` via
   `sapling_def` (cross/cutout/opacity 0/no collision/
   hardness 0), props arm: blast 0, map 28, random_tick,
   push Destroy, spawn_surface false, replaceable false,
   flammability 0/0, `drop = None` (age loot in items
   engine), sound per §3.10 audit (dedicated group or
   nearest existing, labelled). Copy
   `nether_wart_stage0/1/2` from both Faithful clones;
   meshing maps ages 0→stage0, 1–2→stage1, 3→stage2.
   Creative inventory exposes one wart entry, not 4 ages.
2. **Item + placement:** `zc:nether_wart` as
   `block_item("zc:nether_wart", NETHER_WART)` so holding
   wart plants age 0. Placement gate in `zc-sim`: cell
   below must be exactly soul sand (state 675); refuse on
   soul soil/farmland/dirt with a pin test for each. No
   light check. Prefer expressing this through the crop
   descriptor from `carrots.md` plan step 1 (support
   predicate as data) over a second hard-coded arm; if the
   descriptor has not landed, a small explicit wart arm is
   acceptable but must not fork wheat's code by copy.
3. **Growth:** random-tick dispatch for wart ages:
   age < 3 and `next_bounded(10) == 0` → age + 1. No light,
   hydration, neighbour, or dimension term. Pin tests:
   seeded sweep advances ≈10% of random ticks; growth at
   light 0; age 3 never advances; bone-meal negative
   recorded for the use-on-block seam (wart excluded from
   any generic crop bone-meal list).
4. **Loot + pop:** age 0–2 → 1 wart; age 3 → 2–4 uniform
   (`2 + next_bounded(3)`), written so Fortune later widens
   the bound to `3 + fortune` without touching the minimum.
   Route support-loss/piston pop through the loot-roll
   intent channel when it lands (shared with wheat/plants);
   until then wart pops lootless like wheat — recorded
   deviation. Pin tests: immature exactly 1 over forced
   RNG sweep; mature count in 2..=4, mean ≈3 seeded.
5. **Recipe:** 9 `zc:nether_wart` → 1
   `zc:nether_wart_block`, one-way, no reverse recipe
   (negative pinned). Red nether bricks recipe waits for
   the `zc:nether_brick` item (smelting wave); do not
   substitute the bricks block.
6. **Deferred, recorded not faked:** brewing chain
   (stand/bottles/awkward potion/effects), Nether
   generation + fortress/bastion/chest survival source,
   compost 65% field, cleric trade, Fortune context,
   explosion loot decay, advancement, per-age outline
   heights from Mojang model data.

## 5. Architecture notes

- Wart is the crop that proves the descriptor needs
  **support and growth as parameters**, not just age range
  and tiles: farmland+light+growth-points (wheat/carrots),
  farmland+×2/3 (beetroots), soul-sand+flat-1/10+no-light
  (wart) are three different machines sharing only the
  age-state/cross/loot skeleton. A descriptor that hard-codes
  wheat's machine and adds wart as a row would silently
  mis-grow it.
- The item being planting stock + brewing ingredient +
  crafting ingredient + compost input is another instance
  of the carrot pattern (one item, several use seams);
  right-click resolution must stay target-based (soul sand
  → plant; brewing stand/composter handle their own use
  when those seams land).
- Soul sand vs soul soil is a one-state predicate with a
  famous false friend; encode it as an explicit state
  comparison (or descriptor support set containing only
  soul sand), never a name-prefix/`contains("soul")` match —
  the copper substring-arm trap in another form.

## 6. Owner questions

1. Land wart now as creative-fed (plantable/growable/
   harvestable on creative soul sand, no brewing, no
   survival source) with the crop descriptor, or hold until
   brewing/Nether so the first wart is fully itself?
   (Recommended: land with descriptor; wheat/bread and
   carrot precedents label the missing consumers.)
2. `--` criteria: after row + soul-sand gate + 1/10 growth
   + age loot + recipe + pins, with brewing/source/compost
   as named deferrals — or held until brewable +
   survival-obtainable?
3. Descriptor-first (wait for / bundle with the
   carrots-potatoes-beetroots generalisation) vs a small
   explicit wart arm now and descriptor refactor later?
