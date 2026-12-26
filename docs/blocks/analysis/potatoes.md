# potatoes — deep analysis and exact-parity plan

Block: `minecraft:potatoes` → ZaCraftntion `zc:potatoes/a0..a7`
(proposed; **absent entirely today** — `grep -ri potato crates/`
is empty, no states, no item, no tiles, no behaviour). Sources:
PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps (read
directly), Minecraft Wiki `Potato` / `Crop` mechanics (growth
points, loot, bone meal, food values). Conflict order:
official > structured dump > Wiki. The dump encodes no growth
formula, loot probabilities, map colour, flammability, or food
values, so those are Wiki-sourced; constants not verified
against a decompiled pull are flagged `[verify]`.

## 0. Verdict in one paragraph

Potatoes are the second crop and the cheapest possible reuse
of the wheat skeleton — same 8 age states, same farmland gate,
same growth-points formula, same bone-meal advance — with two
identity differences that must not be cloned away: **(1) the
item is the seed**: there is no separate seeds item, the
`potato` food item plants age 0 and is also the harvest, so
the loop is self-feeding and the item row must be a
`block_item`, not a `material`; **(2) the loot is a binomial
plus a poison roll**: age 0–6 pays exactly 1 potato, age 7
pays `1 + Binomial(3 + Fortune, 4/7)` potatoes (mean 2 5⁄7)
plus an independent **2% poisonous potato**. Everything the
crop needs already exists except the rows themselves — wheat
(658–665) landed the cross/cutout def, farmland gate in
`zc-sim`, support pop and random-tick growth in
`zc-behavior`, and the age-loot arm pattern in `zc-items` —
but those wheat hooks are all hard-coded to `wheat_age()`, so
landing potatoes by copy-paste would create a third copy of
crop logic (carrots/beetroots/stems still to come). The right
wave generalises wheat's hooks into a crop descriptor
(age decoder + loot + item) and adds potatoes as data. Two
inherited wheat bugs must be fixed in the same pass or
potatoes inherit them: flat 1/4 growth (Minecraft spans
1/3 hydrated rows to 1/13 dry solid) and night growth
stopped by sky-darkening subtraction (Minecraft checks raw
brightness; moonlit crops keep growing). Food identity
(potato 1 hunger, baked 5, poisonous 2 + poison chance)
cannot land — no hunger/eating system exists — so the item
is plantable-but-inedible until the food system; record, do
not fake.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified identical shape in 26.1 (block id 442, states
10667–10674) and 1.21.11 (block id 440, states
10465–10472): **8 states** `age=0..7`, hardness **0.0**,
resistance **0.0**, filterLight **0**, emitLight 0,
transparent, bounding box `empty` (no collision), stack 64,
`drops: [1229]` (the `potato` item id — a possible drop, not
a self-drop; the crop block has no item form, the potato
itself is the item). Items dump-verified: `potato`,
`baked_potato`, `poisonous_potato`, all stack 64.
Wiki: sound type crop/grass class [verify exact group],
flammable in the small-plant class (encourage 60) [verify],
map colour [verify against Wiki infobox — do not clone
wheat's landed 18 COLOR_YELLOW without checking; potato
foliage is green, wheat's yellow is the exception], push
reaction Destroy, not replaceable, outline height grows
with age [verify per-age shape heights; wheat currently uses
shared sapling cross extents at every age].

Textures: only **4 stage tiles** for 8 ages
(`potatoes_stage0..3`, verified present in both Faithful
f32 and f64 clones) — unlike wheat's 8. Age→stage mapping
is pairs (0–1, 2–3, 4–5, 6–7) [verify against Mojang model
JSON before wiring; an off-by-one here makes age 6 look
mature or age 7 look immature, both player-visible].

### 1.2 Placement and support

A potato item plants age 0 **only on farmland** (any
moisture 0–7). The crop pops (with loot) if the farmland
below is removed or reverts to dirt. Farmland rules are
shared with wheat (hoe-tilled, hydration scan, dry revert
only when no crop above — the crop-above check must
recognise potatoes, see §2). No other soil works: not dirt,
not grass, not moss, not mycelium (negative pin — sapling
support list must not leak into crops).

### 1.3 Growth — exact formula (shared crop engine)

Identical to wheat §1.3 (`wheat.md`): on random tick
(mean one per block per 4096/3 ≈ 1365 ticks ≈ 68.3 s at
`randomTickSpeed` 3), if age < 7 and **raw brightness at
the crop ≥ 9** (sky light ignoring time of day — open sky
always qualifies, night included):

```
f = 1.0
for each of the 3x3 blocks below/around-below the crop:
    g = 3.0 if farmland with moisture >= 1
        1.0 if farmland with moisture = 0
        0.0 otherwise
    if not the centre block: g /= 4
    f += g
if (same crop north or south) and (same crop east or west),
   or same crop on any diagonal:
    f /= 2          // once only
grow one age with probability 1 / (floor(25 / f) + 1)
```

"Same crop" means same block class (potatoes next to wheat
do **not** trigger each other's penalty; potatoes next to
potatoes of any age do) [verify cross-crop reading against
decompiled `CropBlock` — the check is `block == this`].
Reference points: hydrated rows f=10 → 1/3, mean maturity
≈23.9 min; hydrated solid f=5 → 1/6, ≈47.8 min; dry rows
f=4 → 1/7, ≈55.8 min; dry solid f=2 → 1/13, ≈103.5 min.
Bone meal advances **2–5 ages** instantly, capped at 7, no
light requirement. Beetroot's 2/3 probability multiplier
does **not** apply to potatoes (negative pin for the shared
engine: multiplier is per-crop data, default 1).

### 1.4 Loot — exact distribution

Any tool or hand, instant break:

- **Age 0–6:** exactly **1 potato**. Fortune does not
  change this. No poisonous roll.
- **Age 7:** potatoes `1 + Binomial(3 + Fortune level, 4/7)`:
  - Fortune 0: 1–4, mean 2 5⁄7 ≈ 2.714
    (1: 7.87%, 2: 31.49%, 3: 41.98%, 4: 18.66%)
  - Fortune I: 1–5, mean ≈ 3.286; II: 1–6, ≈3.857;
    III: 1–7, ≈4.429
  - **plus** independent **2%** chance of **1 poisonous
    potato** (Fortune does not affect the 2%) [verify
    independence and exact rate against loot table].
- Silk Touch does not return the crop (no block item);
  shears have no special behaviour.
- Support-loss pop, fluid wash-away, piston destruction
  pay the same table; explosion loot decays 1/power
  [shared explosion deferral].

Note the structural difference from wheat: wheat's binomial
pays *seeds* beside a fixed 1 wheat; potato's binomial pays
the *crop item itself*, so a mature harvest always nets
≥ 0 replant profit and averages +1.714. Do not clone the
wheat arm's two-item shape.

### 1.5 Item identity and consumers

- **Food** (Wiki): raw potato restores **1 hunger**,
  saturation 0.6; baked potato **5 hunger**, saturation 6.0;
  poisonous potato **2 hunger**, saturation 1.2, **60%
  chance of Poison I for 4 s** [verify all against Wiki
  food table]. Eating needs hunger/saturation/effects —
  none exist (see §2).
- **Smelting:** potato → baked potato (furnace/smoker/
  campfire) — furnace absent, recorded in `furnace.md`.
- **Compost:** potato 65%, baked potato 85%,
  **poisonous potato 0%** (negative pin, `composter.md`).
- **Breeding:** pigs breed with potato (also carrot/
  beetroot); no pig breeding behaviour exists.
- **Villagers:** farmer villagers plant/harvest potatoes;
  village farm generation includes potato plots [verify
  biome variants]; villager farming absent.
- **Sources besides farming:** zombie rare drop 2.5%
  potato (baked if burning — `fire.md`), shipwreck/village
  loot [verify tables]; no survival source exists today
  except creative, because there is no village generation
  and zombie loot has no rare-drop arm [verify].
- Rabbit stew uses baked potato (`brown_mushroom.md`);
  crafting absent for it.

## 2. Current ZaCraftntion behaviour

- **Absent entirely:** no `zc:potatoes` states, no
  `zc:potato`/`zc:baked_potato`/`zc:poisonous_potato` items,
  no tiles in either pack, no loot, no recipe. Registry is
  at 873 defs + air (states 0–873) at analysis time;
  allocation is the parent's to serialise (8 states,
  3 items — or 1 item now, baked/poisonous with food/
  furnace — and 4 tiles).
- **Wheat skeleton exists but is wheat-shaped:**
  - Def: `sapling_def("zc:wheat/aN")` cross/cutout/opacity
    0/no collision/hardness 0, props arm keyed
    `starts_with("zc:wheat")` (blast 0, map 18, Grass,
    random_tick, push Destroy, drop None).
  - Age decoding: `builtin::wheat_age()` range check
    658–665; every consumer names wheat explicitly.
  - Placement gate (`zc-sim/interaction.rs`): refuses
    unless farmland below, keyed on `wheat_age(place_id)`.
  - Support pop (`zc-behavior step_ground_plant`): wheat
    survives only on farmland, pops **lootless** otherwise
    (only dead_bush drops a stick in that path).
  - Farmland dry-revert (`random_tick_farmland`): reverts
    to dirt when `wheat_age(above).is_none()` — potatoes
    above dry farmland would **not** hold it, so the soil
    would revert under a standing potato crop and then pop
    it. This is the easiest bug to ship in this wave.
  - Growth (`random_tick_wheat`): flat `next_bounded(4)
    == 0` (1/4) in every layout, and light gate subtracts
    sky darkening — open-sky crops stop growing at night.
    Both documented deviations in `wheat.md`, both still
    live. Mean maturity ≈31.9 min everywhere, zero at
    night.
  - Loot (`zc-items resolve_loot`): wheat arm landed
    (age 7 → 1 wheat + 1 + 3×Bernoulli(4/7) seeds;
    younger → 1 seed). Signature takes `&BlockDef`; age is
    parsed from the key suffix — potatoes would be the
    second key-parsing crop.
  - Planting: `zc:wheat_seeds` is `block_item(..., WHEAT)`,
    so the plantable-item pattern exists; potato needs the
    same with its own age-0 state.
- **No food system:** `ItemKind::Material` comment says
  "crafting material / food / misc" but there is no hunger,
  saturation, eating action, or status-effect system in
  `zc-items`/`zc-sim`/`zc-entities`. A landed potato would
  be plantable and compostable-in-data only.
- **No hoe tilling, no bone meal use, no trampling, no
  rain hydration** — shared crop-loop gaps from `wheat.md`;
  farmland itself is still creative-only, so even a perfect
  potato wave leaves the survival loop unstartable until
  tilling lands.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | Block absent: 8 states, 4 tiles, props arm | **Blocker** (identity) | XS (data) |
| 2 | `zc:potato` item absent; must be `block_item` (plants age 0), not material | **Blocker** (loop) | XS |
| 3 | Loot arm absent: age<7 → 1; age 7 → 1+Binomial(3,4/7) + 2% poisonous | **Blocker** (loop) | XS |
| 4 | Wheat hooks hard-coded (`wheat_age` in sim/behavior/items) — copy-paste forks crop logic ×3 more crops | High (architecture) | S (descriptor) |
| 5 | Farmland dry-revert crop check names wheat only — soil reverts under potatoes | High, silent | XS (with #4) |
| 6 | Flat 1/4 growth vs growth-points formula (inherited) | High (farm design) | S (shared, `wheat.md` §4.3) |
| 7 | Night growth stopped by darkening (inherited) | High, visible | XS (shared) |
| 8 | Support pop lootless (inherited) | Medium | S (loot-roll intent channel) |
| 9 | No food/eating/effects — potato inedible, poisonous harmless | Medium (item identity) | L (food system) |
| 10 | No baked potato (furnace), no compost field, no pig breeding, no villager farming, no village/zombie source | Deferred systems | — |
| 11 | Map colour, flammability, outline heights, age→stage tile mapping unverified | Low | XS audit |

## 4. Plan (dependency order)

1. **Crop descriptor generalisation (do first, XS–S):**
   in `zc-registry`, a `CROPS` table (key prefix, base
   state, max age, item key, growth multiplier) with
   `crop_age(id) -> Option<(crop, age)>` replacing direct
   `wheat_age` calls in `zc-sim` placement gate,
   `zc-behavior` support pop + farmland crop-above check +
   growth dispatch. Wheat becomes row 0; behaviour
   unchanged, tests pin that. This is the seam carrots
   (8 ages), beetroots (4 ages, 2/3 multiplier), and
   melon/pumpkin stems reuse — land it now while only one
   crop exists to migrate.
2. **Rows:** 8 states `zc:potatoes/a0..a7` via
   `sapling_def`, props arm (blast 0, map colour verified,
   Grass/crop sound, random_tick, push Destroy,
   spawn_surface false, replaceable false, drop None —
   age loot in items engine, wheat precedent). 4 Faithful
   tiles `potatoes_stage0..3` into both packs, age→stage
   mapping verified against Mojang models first. Creative
   inventory: expose only the potato item, hide ages
   (wheat ages flooding the inventory is the known
   precedent to not repeat).
3. **Item:** `zc:potato` as `block_item` → age-0 state
   (stack 64). `zc:poisonous_potato` as material now
   (loot needs it); `zc:baked_potato` can wait for
   furnace/food, but adding the row now is harmless —
   parent's call. Pin: holding potato + farmland below
   places age 0; dirt below refuses; survival placement
   consumes 1.
4. **Loot arm** in `resolve_loot` keyed by crop descriptor
   + age: age < 7 → exactly 1 potato; age 7 →
   `1 +` three Bernoulli(4/7) potatoes via
   `next_bounded(7) < 4`, plus `next_bounded(50) == 0`
   poisonous potato. Write trial count as `3 + fortune`
   with fortune = 0 until enchantment context exists.
   Pin tests: age 0/6 → exactly 1, never poisonous, over
   forced RNG sweep; age 7 count in 1..=4, mean ≈2.714
   seeded; poisonous rate ≈2% seeded, independent of
   potato count.
5. **Exact growth points + raw-light gate** (shared with
   wheat, `wheat.md` §4.3–4.4): pure
   `growth_points(world, pos, crop) -> f32` over the 3×3
   soil footprint, same-crop penalty by descriptor
   identity (potato–wheat adjacency does **not** penalise
   — pin test), denominator `floor(25/f)+1`, light gate on
   raw sky/block ≥ 9 with no darkening subtraction.
   Pin: hydrated rows denom 3, solid hydrated 6, dry
   rows 7, dry solid 13, night open-sky grows, mixed
   wheat/potato rows unpenalised.
6. **Pop loot:** route support-pop through the loot-roll
   intent channel when it lands (shared with wheat/plants);
   until then potatoes pop lootless like wheat — record
   the deviation in the wave report, do not invent a
   deterministic interim without owner call (`wheat.md`
   owner question 2 covers both crops).
7. **Data audit XS:** map colour, flammability odds,
   per-age outline extents, sound group — verify, then
   set; do not clone wheat's 18/0/0 blindly.
8. **Deferred, recorded not faked:** food/eating/poison
   effect, furnace baking, compost chance field, pig
   breeding, villager farming, village farm + zombie
   rare-drop sources, hoe tilling, bone meal, trampling,
   rain hydration, Fortune context, explosion decay.

## 5. Architecture notes

- Potatoes are the proving case that the crop engine is
  **descriptor-driven, not wheat-driven**: same ages as
  wheat but different item topology (item = seed = harvest)
  and different loot shape (binomial on the item itself +
  side roll). If the descriptor cannot express both wheat
  and potatoes without special cases, it will not survive
  carrots/beetroots/stems.
- `resolve_loot` age-from-key parsing now has two crop
  precedents plus leaves species parsing; `wheat.md`
  already flagged two as the limit. Prefer passing
  `BlockStateId` (or the descriptor row) into loot in this
  wave rather than a third key parse.
- The farmland crop-above check and support pop must read
  the same descriptor — a crop recognised by one and not
  the other is exactly the silent-revert bug in §2.
- No new architecture is blocked on potatoes themselves:
  no block entity, no multi-box model (cross quads suffice,
  as wheat), no waterlogging, no immediate-update seam.
  This is a data + generalisation wave.

## 6. Owner questions

1. Land potatoes now as creative-fed crop (farmland still
   creative-only until hoe tilling), or hold the whole
   crop family until tilling closes the survival loop?
   (Recommended: land now — descriptor generalisation is
   cheaper with one crop to migrate, and wheat already set
   the creative-fed precedent.)
2. `zc:baked_potato` row now (dead item until furnace/
   food) or with the furnace wave? (Recommended: with
   furnace; poisonous must land now for loot.)
3. `--` criteria: after rows + plantable item + loot +
   exact growth + raw-light + pins, with food/tilling/
   bone meal/sources as named deferrals — or held until
   the potato is edible and survival-obtainable?
4. Wiki constants (map colour, flammability, outline
   heights, 2% poisonous rate, food values) accepted now
   vs Mojang/decompiled pull first?
