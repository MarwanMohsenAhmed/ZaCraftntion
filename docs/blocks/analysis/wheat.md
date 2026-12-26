# wheat — deep analysis and exact-parity plan

Block: `minecraft:wheat` → ZaCraftntion `zc:wheat/a0..a7`,
states **658–665** (age = state − 658), tiles **190–197**
(`wheat_stage0..7`, Faithful 32x + 64x both bundled). Analysed at
HEAD `bb0fa05` (landed `2943162` "farmland hydration, wheat crop,
redstone ore pair", with farmland 650–657). Sources: PrismarineJS
minecraft-data 26.1 + 1.21.11 local dumps (read directly),
Minecraft Wiki `Wheat` / `Wheat Seeds` / `Crop` growth-points
mechanics (formula, loot distribution, bone meal). Conflict
order: official > structured dump > Wiki. The dump encodes no
growth formula, loot probabilities, map colour, or flammability,
so those are Wiki-sourced; constants not verified against a
decompiled pull are flagged.

## 0. Verdict in one paragraph

The skeleton landed correctly — 8 age states, cross/cutout/no
collision, hardness/blast **0/0**, farmland-only placement gate,
support pop, random-tick growth gated at light ≥ 9, push
Destroy, per-age Faithful tiles — but the crop loop is broken
at both ends and the growth math is a placeholder. **(1) Loot
is entirely missing:** `props.drop = None` with the comment
"age loot in items engine", but `resolve_loot` in `zc-items`
has no wheat arm, so mining wheat at *any* age drops **nothing**
— Minecraft pays 1 seed at age 0–6 and 1 wheat + 1–4 seeds
(mean 2 5⁄7) at age 7. **(2) Seeds cannot be planted:**
`zc:wheat_seeds` is a `material(...)` item with no block-state
kind, so the survival loop (grass → seeds → plant → harvest →
replant) cannot start; wheat is creative-state-fed only, and
there is also no hoe-tilling, so even farmland itself is
creative-only. **(3) Growth probability is a flat 1/4** per
random tick regardless of hydration or layout, versus
Minecraft's growth-points formula `1/(⌊25/f⌋+1)` which spans
1/3 (hydrated rows) to 1/13 (dry isolated) — ours is slower
than a good farm, faster than a bad one, and makes hydration
and row layout meaningless. **(4) Night growth is wrong:**
ours subtracts sky darkening, so open-sky wheat stops growing
at night; Minecraft checks *raw* brightness, so moonlit wheat
keeps growing. Fix order: loot arm + plantable seeds (XS, loop
identity), exact growth-points formula (S, pure function over
the 3×3 soil footprint), raw-light gate (XS), then the deferred
systems (tilling, bone meal, trampling, rain, villagers).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified (26.1 / 1.21.11 identical shape): block id
207/206, **8 states** `age=0..7`, hardness **0.0**, resistance
**0.0**, filterLight **0**, emitLight 0, transparent, bounding
box `empty` (no collision), stack 64, `drops: [952]` (the
wheat_seeds item id — a possible drop, not a self-drop; the
crop block itself has no item form, seeds are the item).
Wiki: sound type grass/crop [verify exact group], flammable
(encourage 60 class, like other small plants) [verify],
map colour **18 COLOR_YELLOW** as landed [verify against Wiki
infobox — small flowers were 7 PLANT, wheat is the yellow
exception to audit, do not sweep either way without checking],
push reaction Destroy, not replaceable, outline height grows
with age [verify per-age shape heights; ours uses the shared
sapling cross extents at every age].

### 1.2 Placement and support

Seeds plant only on farmland (any moisture). The crop pops
(with loot) if the farmland below is removed or reverts to
dirt. Farmland itself: hoe-tilled from dirt/grass/coarse
dirt/rooted dirt [verify list], moisture 0–7, hydrates to 7
when water is within 4 blocks horizontally at the same level
or one above, or when rain falls on it; random tick decrements
moisture when not hydrated; at moisture 0 with no crop above
it reverts to dirt. Landing on farmland with fall distance
tramples it back to dirt with probability scaling by fall
[verify exact trampling formula]; walking/jumping in place
does not (JE).

### 1.3 Growth — exact formula

On random tick (Java `randomTickSpeed` default 3 per
16³ section per tick, mean one random tick per block per
4096/3 ≈ 1365 ticks ≈ 68.3 s), if age < 7 and **raw
brightness at the crop ≥ 9** (raw = sky light ignoring time
of day, so open sky always qualifies, day or night; a torch
also qualifies underground):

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
    f /= 2          // once only, never /4
grow one age with probability 1 / (floor(25 / f) + 1)
```

Reference points (interior crop, farmland all around):

| Layout | f | P per random tick | Mean time to age 7 |
|---|---|---|---|
| Hydrated, alternating rows | 10 | 1/3 | ≈ 23.9 min |
| Hydrated, solid field (penalty) | 5 | 1/6 | ≈ 47.8 min |
| Dry, alternating rows | 4 | 1/7 | ≈ 55.8 min |
| Dry, solid field | 2 | 1/13 | ≈ 103.5 min |
| Hydrated edge (5 farmland) | 7.75 | 1/4 | ≈ 31.9 min |
| Single farmland, hydrated | 4 | 1/7 | ≈ 55.8 min |
| Single farmland, dry | 2 | 1/13 | ≈ 103.5 min |

Mean time = 7 advances × (4096/3) ticks ÷ P ÷ 20 ticks/s.
The floor collapses ranges: any f in (8.33, 10] rolls 1/3;
f in (6.25, 8.33] rolls 1/4. Bone meal advances wheat
**2–5 ages** instantly (capped at 7), no light requirement
[verify dispenser bone-meal parity when dispenser lands].

### 1.4 Loot — exact distribution

Any tool or hand, instant break:

- **Age 0–6:** exactly **1 wheat seed**. Fortune does not
  change this.
- **Age 7:** exactly **1 wheat** item, plus seeds
  `1 + Binomial(3 + Fortune level, 4/7)`:
  - Fortune 0: 1–4 seeds, mean 2 5⁄7 ≈ 2.714
    (1: 7.87%, 2: 31.49%, 3: 41.98%, 4: 18.66%)
  - Fortune I: 1–5, mean ≈ 3.286
  - Fortune II: 1–6, mean ≈ 3.857
  - Fortune III: 1–7, mean ≈ 4.429
- Silk Touch does not return the crop (no block item exists);
  shears have no special wheat behaviour.
- Support-loss pop, fluid wash-away, and piston destruction
  pay the same loot table; explosion loot decays by
  1/power [shared explosion deferral].

Consumers: 3 wheat → 1 bread (landed), 9 wheat → hay bale
(absent), wheat seeds compost 30% / wheat 65% [verify],
villager farmer harvesting/replanting (absent), chicken/
parrot breeding and taming with seeds (absent mobs behaviour).

## 2. Current ZaCraftntion behaviour

- **States/props** (`builtin.rs`): 658–665 via `sapling_def`
  (cross, cutout, opacity 0, no collision, hardness 0);
  props arm sets blast 0, map 18, Grass sound, `random_tick`,
  push Destroy, `spawn_surface = false`, `replaceable =
  false`, `drop = None`. No flammability odds set (0/0 —
  fireproof, wrong once fire lands). `wheat_age()` helper is
  the single age decoder. Tiles 190–197 per age, both packs.
- **Placement** (`zc-sim/interaction.rs`): wheat states refuse
  placement unless farmland is directly below — correct
  refusal semantics. But the only way to hold a wheat state
  is the creative inventory: `zc:wheat_seeds` is
  `material(...)` (`ItemKind::Material`, no block state), so
  seeds in survival cannot be planted at all. Creative
  inventory also exposes all 8 ages (and 8 farmland moistures)
  — the UI hide-list does not cover 650–665.
- **Support pop** (`zc-behavior` `step_ground_plant`): wheat
  survives only on farmland, pops to air otherwise — but
  **lootless** (only dead_bush drops a stick in that path);
  Minecraft pays the age loot table.
- **Growth** (`random_tick_wheat`): age < 7, effective light
  `max(sky − darkening, block) ≥ 9`, flat `next_bounded(4)
  == 0` (1/4). The comment honestly documents the exact
  formula as deferred. Mean maturity at the landed sampler
  (3/section/tick, `zc-sim` default matches Java): 7 ×
  1365 × 4 ticks ≈ **31.9 min** in every layout, hydrated or
  dry, rows or solid — and **zero at night** under open sky
  (darkening 11 ⇒ sky 15−11 = 4 < 9), where Minecraft grows
  at full speed. Both deviations are player-visible in the
  first farm anyone builds.
- **Farmland** (650–657): hydration scan (water within 4
  horizontal, dy 0..1) sets moisture 7, decrement otherwise,
  dry + no crop reverts to dirt — matches §1.2 except rain
  hydration (no weather system) and the crop-above check
  recognises only wheat, not future crops. No hoe tilling
  exists anywhere (hoe items exist, no use-on-block), no
  trampling.
- **Loot** (`zc-items/resolve_loot`): **no wheat arm** — the
  fallthrough reads `props.drop`, which is `None`, so every
  age drops nothing. This silently breaks even the creative
  loop: plant age 7, break it, get nothing. Zero tests name
  wheat in behavior/items/sim tests, which is how it shipped
  green (same incident class as wave-23 arms).
- **Items/recipes:** `zc:wheat` and `zc:wheat_seeds`
  materials exist; bread recipe (3 wheat) landed; hay bale,
  compost values, bone meal item all absent.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | Loot arm missing — all ages drop nothing | **Blocker** (loop identity) | XS |
| 2 | Seeds not plantable (`Material` kind, no state) | **Blocker** (loop identity) | XS |
| 3 | Flat 1/4 growth vs growth-points formula | High (farm design meaningless) | S |
| 4 | Night growth stopped (darkening subtracted) | High, visible | XS |
| 5 | Support pop lootless | Medium | S (loot-roll intent channel, shared with grass/fern) |
| 6 | No hoe tilling — farmland creative-only | High (loop start) | M (use-on-block seam) |
| 7 | No bone meal (2–5 ages) | Medium | M (same seam + item) |
| 8 | Creative inventory floods 8 ages + 8 moistures | Low | XS (hide-list) |
| 9 | Flammability 0/0, map 18 unverified, outline heights | Low | XS data audit |
| 10 | Rain hydration, trampling, villager farming, hay bale, compost | Deferred systems | — |

## 4. Plan (dependency order)

1. **Loot arm in `resolve_loot`** keyed by age parsed from
   `zc:wheat/aN` (or pass state into loot — check signature;
   key-parse matches the leaves precedent): age < 7 → 1 seed;
   age 7 → 1 wheat + `1 +` three Bernoulli(4/7) rolls via
   `next_bounded(7) < 4`. Fortune term waits for enchantment
   context; write the arm so the trial count is `3 + fortune`
   with fortune = 0 today. Pin tests: age 0/6 → exactly 1
   seed over forced RNG sweep; age 7 seed count in 1..=4,
   mean ≈ 2.714 over seeded sample; wheat item always 1.
2. **Plantable seeds:** change `zc:wheat_seeds` to
   `block_item("zc:wheat_seeds", builtin::WHEAT)` so holding
   seeds places age 0 (placement gate already enforces
   farmland). Verify `/give`, creative entry (one seeds entry,
   not 8 ages), and that grass seed loot still resolves.
   Hide ages 659–665 and moistures 651–657 from creative
   inventory (keep 658/650 or hide all and rely on seeds/hoe).
3. **Exact growth points** in `random_tick_wheat`: scan the
   3×3 below (moisture via `farmland_moisture`), centre full
   value, neighbours quarter; same-crop penalty from the 8
   neighbours at crop level (any wheat age counts — same
   block class); denominator `floor(25.0 / f) + 1` computed
   in f32 exactly as Java, roll `next_bounded(denom) == 0`.
   Extract as a pure `growth_points(world, pos) -> f32` so
   carrot/potato/beetroot reuse it (beetroot multiplies the
   probability by 2/3 — record, don't implement here).
   Pin tests: hydrated rows f=10 denom 3; solid hydrated
   f=5 denom 6; dry rows f=4 denom 7; dry solid f=2 denom
   13; diagonal-only neighbour triggers penalty; NS-only
   row does not.
4. **Raw-light gate:** drop the darkening subtraction for
   wheat (raw sky or block light ≥ 9). Audit sapling/grass
   gates separately — grass spread *does* use effective
   brightness in Minecraft, wheat does not; do not blanket-
   change. Pin: sky 15, darkening 11, block 0 ⇒ grows.
5. **Pop loot:** route support-pop through the loot-roll
   intent channel on `BehaviorOutcome` (shared design with
   short_grass/fern pop + wash-away); until it lands, at
   minimum drop 1 seed deterministically rather than nothing
   [owner call — deterministic seed is a deviation, lootless
   is a bigger one].
6. **Data audit XS:** flammability odds, map colour verify,
   per-age outline extents in meshing/physics.
7. **Deferred, recorded not faked:** hoe tilling + bone meal
   (generic use-on-block seam, shared with axe-strip/brush),
   rain hydration + trampling (weather/entity-landing),
   hay bale, compost field, villager farmer AI, village
   farm generation, explosion loot decay, Fortune context.

## 5. Architecture notes

- Growth points is a **family function**, not wheat code:
  carrot, potato, beetroot, melon/pumpkin stems share it.
  Land it once in `zc-behavior` (crop module) before the
  next crop wave clones the flat 1/4.
- The loot signature takes `&BlockDef` only; age lives in
  the key suffix today. If a second age-loot crop lands,
  prefer passing `BlockStateId` into `resolve_loot` over
  more key parsing (leaves already parse species from key —
  two precedents is the limit).
- `random_tick_wheat` and `random_tick_farmland` are free
  functions in `lib.rs`; a `crop.rs` module keeps the family
  together when stems/beetroot arrive.

## 6. Owner questions

1. `--` criteria: after loot + plantable seeds + exact
   formula + raw-light + pins (recommended), with tilling/
   bone meal/rain/villagers as named deferrals — or held
   until the survival loop closes with hoe tilling?
2. Pop loot interim: deterministic 1 seed now, or wait for
   the loot-roll intent channel?
3. Wiki constants (map 18, flammability, outline heights,
   trampling) accepted now vs Mojang/decompiled pull first?
