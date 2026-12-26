# carrots — deep analysis and exact-parity plan

Block: `minecraft:carrots` → proposed ZaCraftntion
`zc:carrots/a0..a7`, item `zc:carrot`. **Absent entirely**
today: no states, no item, no tiles, no behaviour
(`grep -rn carrot crates/` is empty; only the unmarked
`carrots` line in `docs/blocks/BLOCK-LIST.md`). Counts only,
no ids claimed: **8 states / 1 item / 4 tiles**. At analysis
time the registry holds 874 states and the atlas 415 tiles,
but allocation is the parent's to serialise. Sources:
PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps (read
directly), Minecraft Wiki `Carrot` (loot distribution, light
gates, bone meal, food values). Conflict order: official >
structured dump > Wiki. The dump encodes no growth formula,
loot probabilities, map colour, or flammability, so those are
Wiki-sourced; constants not verified against a decompiled pull
are flagged `[verify]`.

## 0. Verdict in one paragraph

Carrots are the cheapest crop left because wheat already
landed the whole skeleton — 8 age states, cross/cutout/no
collision, farmland-only placement, support pop, random-tick
growth, age loot arm, plantable item — but every one of those
seams is **hard-coded to `wheat_age()`**, so landing carrots
by cloning would double the hard-coding right before
potatoes/beetroots/stems need the same code a third and
fourth time. The right wave is: generalise wheat's seams into
a small crop descriptor (age range, tile mapping, loot arm,
growth parameters), then carrots become a table row. Two
carrot-specific facts must not be cloned from wheat: **(1)
there is no seed item** — the carrot item itself is planted
(and eaten, and crafted), so `zc:carrot` is a `block_item`
pointing at age 0, exactly like `zc:wheat_seeds` points at
wheat age 0 today; **(2) 8 ages share only 4 textures**
(`carrots_stage0..3`, verified present in both Faithful
clones), so the tile mapping is many-to-one, unlike wheat's
8 tiles. Loot also differs: immature pays 1 carrot (the
planting stock back), mature pays `2 + Binomial(3 + Fortune,
4/7)` carrots, mean 3 5⁄7 — there is no second item. And the
identity beyond the farm — eating (3 hunger / 3.6
saturation), golden carrot, pig/rabbit breeding, zombie rare
drop — is entirely absent: there is no hunger/food system at
all (`zc:bread` is an inert material today), so a landed
carrot would be plantable and harvestable but not edible,
which must be labelled, not faked.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified (26.1 / 1.21.11 identical shape): block id
441/439, **8 states** `age=0..7`, hardness **0.0**,
resistance **0.0**, filterLight **0**, emitLight 0,
transparent, bounding box `empty` (no collision), stack 64,
`drops: [1228]` (the carrot item id — a possible drop, not a
self-drop; the crop block has no item form, the carrot item
is the planting stock). Wiki: sound type crop/grass class
[verify exact group], flammable small-plant class [verify
odds], map colour [verify — do not clone wheat's landed 18
COLOR_YELLOW without checking; carrot tops are green, the
mature stage shows orange], push reaction Destroy, not
replaceable, outline height grows with age [verify per-age
shape heights; wheat currently uses shared sapling cross
extents at every age].

Visual stages: 8 ages, **4 apparent stages** — the texture
changes on reaching stages 3, 5, and 8 in 1-based counting,
i.e. age→tile mapping `0,1→stage0; 2,3→stage1; 4,5,6→stage2;
7→stage3` [verify boundary ages against the Mojang model
files before wiring; the Wiki sentence is the only source
read]. Faithful `carrots_stage0..3.png` verified in both
`f32` and `f64` clones.

### 1.2 Placement and support

A carrot item plants on farmland only (any moisture),
consuming one carrot. Java-only extra gate wheat does not
have in the same form: **planting requires light ≥ 8** at
the crop position; growth requires **≥ 9** (raw brightness,
sky ignoring time of day — moonlit crops keep growing, same
rule as wheat §1.3 of `wheat.md`). The crop pops with its
loot table if the farmland below is removed, trampled, or
reverts to dirt; piston push destroys it with loot; fluid
wash-away pays loot. Farmland rules (hydration radius 4,
moisture decrement, dry-no-crop revert, trampling) are
shared with wheat — see `farmland.md` / `wheat.md` §1.2.
Rabbits seek and eat carrot crops above age 1 when
`mobGriefing` is on, reducing the age [verify exact
decrement]; no rabbit exists here.

### 1.3 Growth — exact formula

Identical growth-points machine to wheat (full derivation
and reference table in `wheat.md` §1.3): on random tick, if
age < 7 and raw brightness ≥ 9,

```
f = 1.0 + Σ over 3×3 below (3.0 hydrated farmland /
    1.0 dry farmland / 0 else; neighbours quartered)
if same crop on both axes or any diagonal: f /= 2
grow one age with probability 1 / (floor(25 / f) + 1)
```

"Same crop" for the penalty means carrots specifically —
a carrot beside wheat on both axes does **not** take the
penalty, which is exactly why alternating carrot/wheat (or
carrot/potato) rows are the optimal layout. Any descriptor
generalisation must key the penalty on crop identity, not
on "is a crop". Reference points (hydrated alternating rows
f=10 → 1/3 per random tick, mean ≈23.9 min to mature;
hydrated solid field f=5 → 1/6, ≈47.8 min; dry solid f=2 →
1/13, ≈103.5 min) carry over unchanged. Bone meal advances
**2–5 ages** instantly, capped at 7, no light requirement.

### 1.4 Loot — exact distribution

Any tool or hand, instant break:

- **Age 0–6:** exactly **1 carrot**. Fortune does not
  change this.
- **Age 7:** `2 + Binomial(3 + Fortune level, 4/7)` carrots:
  - Fortune 0: 2–5, mean 3 5⁄7 ≈ 3.571
    (2: 7.87%, 3: 31.49%, 4: 41.98%, 5: 18.66%)
  - Fortune I: 2–6, mean ≈ 4.143
  - Fortune II: 2–7, mean ≈ 4.714
  - Fortune III: 2–8, mean 5 3⁄7 ≈ 5.429

  Note the shape is wheat's seed roll shifted by one fixed
  drop (wheat age 7: 1 wheat + `1 + Binomial(3, 4/7)` seeds);
  the Bernoulli(4/7) core is shared.
- Silk Touch does not return the crop (no block item);
  shears have no special behaviour.
- Support-loss pop, wash-away, and piston destruction pay
  the same table; explosion loot decays by 1/power [shared
  explosion deferral].

### 1.5 The carrot item and its consumers

- **Food:** restores **3 hunger / 3.6 saturation**, eaten
  raw, stack 64. No hunger system exists here (see §2).
- **Golden carrot:** 1 carrot + 8 gold nuggets (shaped:
  carrot centred, nuggets around) → food 6 hunger / **14.4
  saturation** (highest of any normal food), night-vision
  potion ingredient, horse/donkey breeding. `zc:gold_nugget`
  already exists; the recipe is landable the day the item
  lands, though shaped-grid exactness is approximated by
  ingredient counts today (golden dandelion precedent:
  1 flower + 8 nuggets).
- **Breeding/tempting:** pigs and rabbits follow and breed
  on carrots; piglet growth accelerates. Pig exists as a
  placeholder entity with no breeding/tempt AI; rabbit does
  not exist.
- **Carrot on a stick:** fishing rod + carrot; no fishing
  rod, no rideable pig steering.
- **Zombie-family rare drop:** zombie/husk/zombie villager
  killed by player or tamed wolf: 2.5% chance of one of
  {iron ingot, carrot, potato} (so ≈0.83% carrot), +1%
  total per Looting level [verify split arithmetic]. This
  plus village farms and shipwreck/outpost chests are the
  survival sources of the first carrot — none exist here
  (no structures, zombie drops nothing today), so carrots
  would be creative-fed until one source lands.
- **Compost:** 65% chance per carrot [verify]; no composter
  or `compost_chance` field.
- **Villager trade:** novice farmer buys 22 carrots for
  1 emerald (25%/40% offer chance by version [verify]);
  villager exists as placeholder, no trading.
- **Farmer villager** harvests mature carrots and replants;
  absent.

## 2. Current ZaCraftntion behaviour

- **Carrots:** absent in every layer — no registry states,
  no `zc:carrot` item, no tiles in either pack, no loot arm,
  no behaviour. `BLOCK-LIST.md` line is unmarked.
- **The wheat template it would clone** (all hard-coded to
  `builtin::wheat_age`, states 658–665, tiles 190–197):
  - `builtin.rs`: `sapling_def` cross/cutout/opacity 0/no
    collision/hardness 0; props arm blast 0, map 18, Grass
    sound, `random_tick`, push Destroy, `spawn_surface =
    false`, `replaceable = false`, `drop = None` (age loot
    in items engine). No flammability odds (0/0).
  - `zc-sim/interaction.rs`: placement refused unless
    farmland directly below. No light gate on planting.
  - `zc-behavior`: support pop in `step_ground_plant`
    (farmland-only, **lootless** pop), farmland dry-revert
    checks `wheat_age(above)` specifically — a carrot above
    dry farmland would not stop the revert today if carrots
    existed, a clone-trap bug waiting to happen.
  - `random_tick_wheat`: flat **1/4** advance roll, and
    light gate subtracts sky darkening, so open-sky crops
    stop growing at night — both already documented wrong
    in `wheat.md` §0; cloning propagates both errors to a
    second crop.
  - `zc-items`: `zc:wheat_seeds` is `block_item(...,
    builtin::WHEAT)` (plantable, fixed since the wheat
    analysis), loot arm pays age 0–6 → 1 seed, age 7 →
    1 wheat + `1 + Binomial(3, 4/7)` seeds via
    `next_bounded(7) < 4` — the exact Bernoulli core
    carrots need.
  - `zc-meshing/tiles.rs`: per-age tile match on
    `wheat_age`, 8 tiles for 8 ages.
- **Food:** no hunger/saturation/eating anywhere in the
  tree; `zc:bread` and `zc:wheat` are inert materials.
  A carrot item landed today could be planted and crafted
  but not eaten.
- **Sources:** no village/shipwreck/outpost generation, no
  zombie loot, no trading — survival-unobtainable, same
  class as several landed creative-only blocks; must be
  labelled as such.
- **Hoe tilling / bone meal:** still absent (use-on-block
  seam), so even farmland is creative-only and the whole
  farm loop waits on that seam regardless of crop.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | Block/item/tiles absent entirely (8 states, 1 item, 4 tiles) | Identity | S (as descriptor row) |
| 2 | Every crop seam hard-coded `wheat_age` (placement, support, farmland crop-above, growth dispatch, meshing) — clone doubles it before potatoes/beetroots | High (architecture) | S–M generalisation |
| 3 | Growth flat 1/4 + night-stopped light gate would be cloned | High, player-visible | S (shared fix, `wheat.md` plan 3–4) |
| 4 | Support pop lootless (shared with wheat) | Medium | S (loot-roll intent channel) |
| 5 | Planting light ≥ 8 gate (Java) not modelled for any crop | Low | XS in placement |
| 6 | No food/hunger system — carrot inedible, golden carrot inert | High (item identity) | L (own system wave) |
| 7 | No survival source (village farms, zombie rare drop, chests, trade) | High (creative-only) | M–L per source; zombie drop cheapest |
| 8 | Golden carrot recipe absent (nuggets exist) | Low | XS once item lands |
| 9 | Bone meal 2–5 ages, hoe tilling absent | Medium | M (use-on-block seam, shared) |
| 10 | Map colour / flammability / outline heights / tile-boundary ages unverified | Low | XS data audit |
| 11 | Rabbit crop-eating, pig breeding/tempting, carrot on a stick, compost 65%, farmer AI | Deferred systems | — |

## 4. Plan (dependency order)

1. **Crop descriptor generalisation first** (do not clone
   `wheat_age`): a small table in `zc-registry` —
   `{ key prefix, base state, max age, tile per age, loot
   kind }` — with `crop_age(state) -> Option<(Crop, u8)>`
   replacing the five `wheat_age` call sites (sim placement
   gate, behavior support pop, farmland crop-above check,
   random-tick dispatch, meshing tile lookup). Penalty and
   farmland checks key on crop identity where Minecraft
   does (growth penalty same-crop; farmland revert any
   crop). Wheat behaviour must be byte-identical after the
   refactor; existing tests are the pin.
2. **Land the row:** 8 states `zc:carrots/a0..a7` via
   `sapling_def`, props arm mirroring wheat's (blast 0,
   random_tick, push Destroy, spawn_surface false,
   replaceable false, drop None) with map colour/sound/
   flammability from the §3.10 audit, not cloned blind.
   Copy `carrots_stage0..3` from both Faithful clones;
   meshing maps ages many-to-one per §1.1 verified
   boundaries. Creative inventory exposes one carrot entry,
   not 8 ages (hide-list, wheat precedent).
3. **Item + loot:** `zc:carrot` as
   `block_item("zc:carrot", CARROTS)` so holding a carrot
   plants age 0 through the existing farmland gate; add
   the Java planting light ≥ 8 check in sim placement for
   carrots (audit whether wheat has the same gate before
   applying to both — do not sweep). Loot arm in
   `resolve_loot`: age < 7 → 1 carrot; age 7 →
   `2 +` three Bernoulli(4/7) rolls, written as
   `3 + fortune` trials with fortune = 0 until enchantment
   context exists. Pin tests: age 0/6 → exactly 1 over
   forced RNG sweep; age 7 count in 2..=5, mean ≈3.571
   over seeded sample; planting consumes 1 and refuses
   off-farmland and below light 8.
4. **Exact growth, shared:** land the growth-points
   formula + raw-light gate from `wheat.md` plan steps 3–4
   as the family function in the same wave, so carrots are
   born correct and wheat is fixed by the same code. Pin
   tests: hydrated rows f=10 denom 3, solid hydrated f=5
   denom 6, dry solid f=2 denom 13, carrot beside wheat on
   both axes takes **no** penalty, carrot diagonal does,
   sky 15 + darkening 11 still grows.
5. **Golden carrot recipe** (1 carrot + 8 gold nuggets,
   ingredient-count approximation, golden-dandelion
   precedent) + `zc:golden_carrot` material. Label both
   foods inert until the hunger wave; do not fake eating.
6. **Pop loot:** route support-pop through the loot-roll
   intent channel when it lands (shared with wheat/plants);
   until then carrots pop lootless exactly like wheat —
   recorded deviation, same owner call as wheat §6.2.
7. **Deferred, recorded not faked:** hunger/food system
   (carrot 3/3.6, golden carrot 6/14.4), survival sources
   (zombie rare drop cheapest first step; village farms
   with structures), hoe tilling + bone meal (use-on-block
   seam), trampling/rain hydration, rabbit/pig behaviour,
   carrot on a stick, compost field, villager trading/
   farming, Fortune context, explosion loot decay.

## 5. Architecture notes

- Carrots are the **second** age-crop; potatoes (8 ages,
  4 tiles, poison-potato tail) and beetroots (4 ages,
  growth probability ×2/3, separate seeds) are already
  visible in the dump. The descriptor in plan step 1 is
  the difference between one crop engine and four clones —
  this wave is the last cheap moment to do it.
- Loot signature still takes `&BlockDef` only; age is
  parsed from the `zc:wheat/aN` key suffix today. A second
  age-loot crop hits the two-precedents limit noted in
  `wheat.md` §5: prefer passing `BlockStateId` (or the
  descriptor + age) into `resolve_loot` over a second
  key-parse arm.
- The carrot item being simultaneously food, planting
  stock, and crafting ingredient is the first item that
  needs an eat/use action distinct from place-block;
  whatever input seam food lands on must not break
  right-click-to-plant on farmland (Minecraft resolves by
  target: farmland → plant, otherwise eat).

## 6. Owner questions

1. Land carrots now as creative-fed (plantable/harvestable,
   inedible, no survival source) with the descriptor
   refactor, or hold until hunger + a source land so the
   first carrot is fully itself? (Recommended: land with
   refactor; inedible is labelled, wheat/bread precedent.)
2. `--` criteria: after row + item + loot + exact growth +
   pins, with food/source/bone-meal as named deferrals —
   or held until edible + survival-obtainable?
3. Zombie rare drop (2.5% split three ways) pulled forward
   as the first survival source, or wait for village
   generation?
