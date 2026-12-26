# torchflower_crop — deep analysis and exact-parity plan

Block: `minecraft:torchflower_crop` (Java 1.20 "Trails & Tales";
plantable item `minecraft:torchflower_seeds`, mature form
`minecraft:torchflower`). Analysed against the current tree and
the local PrismarineJS minecraft-data dumps (26.1 + 1.21.11),
cross-checked with the Minecraft Wiki torchflower-seeds page.
Conflict order: official > structured dump > Wiki. The dump
encodes no growth formula, loot probabilities, map colour, or
flammability, so those are Wiki-sourced; anything not verified
against a decompiled/generator pull is flagged `[verify]`.

## 0. Verdict in one paragraph

`torchflower_crop` is **absent entirely** — no states, no
`zc:torchflower_seeds` item, no bundled tiles, no loot, no
growth arm — while its mature form already exists as state 628
(`zc:torchflower`, wave-22 flower family). The identity trap is
the stage count: players see **three** visual stages, but the
crop block owns only **two** states (`age=0`, `age=1`); the
third "stage" is the separate `torchflower` flower block. Growth
therefore has a **terminal transition to a different block**
(age 0 → age 1 → `torchflower`), which no landed crop does —
wheat matures in place at age 7. Allocation when implemented:
**2 states, 2 tiles, 1 item** (seeds; the flower item/state/tile
already exist). Faithful tiles `torchflower_crop_stage0.png` /
`torchflower_crop_stage1.png` verified present in both local
clones (f32 + f64), neither bundled yet, no `.mcmeta` animation
strip to crop. No ids claimed here; the parent serialises
allocation.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified, identical shape in 26.1 (block id 662, states
14797–14798) and 1.21.11 (block id 660, states 14595–14596):
**2 states** `age=0..1`, hardness **0.0**, blast resistance
**0.0**, filterLight **0**, emitLight **0** (the "torch" name is
the first clone trap — it never glows, at any stage), transparent,
bounding box `empty` (no collision), stack 64, `drops: [1286]`
in 26.1 (the torchflower_seeds item id — a possible drop, not a
self-drop; the crop has no item form, exactly like wheat).
Wiki infobox: map colour **7 PLANT** (not wheat's 18, not an
orange dye colour), **not flammable**, does not catch fire from
lava, note-block instrument default (harp), Java sound type
`crop` (Bedrock uses grass — do not clone), push reaction
Destroy `[verify]`, not replaceable `[verify]`. Breaking time
0.05 s with any tool or hand (hardness 0 ⇒ 1 tick in our mining
model). Block tags: `#crops`, `#bee_growables`. Item tags:
seeds are `#villager_plantable_seeds`. Outline/selection height
per age `[verify per-age extents; wheat currently uses the
shared cross extents at every age]`. The mature flower uses a
random XZ model offset (the visible "jump to the side" on
maturing); whether the crop stages offset too is `[verify]` —
our cross meshing has no per-position offset for any plant.

### 1.2 Placement and support

Seeds plant **only on farmland** (any moisture 0–7) — never on
dirt/grass, even though the mature flower accepts the full
small-flower dirt set. Cloning the flower's support set for the
crop (or the crop's for the flower) is wrong in both directions.
Java crops additionally require **light level ≥ 8 at the crop
cell to plant** `[verify torchflower inherits the generic crop
gate; wheat/beetroot analyses record the same rule]`; growth
needs raw brightness ≥ 9 (below). The crop pops with its loot
(seed back) if the farmland below is removed, trampled, or
reverts to dirt; piston push destroys it with the seed drop;
fluid wash-away pays the same `[verify lava vs water]`. Note
the asymmetry at maturity: trampling farmland under a **mature
torchflower** turns it to dirt and the flower survives (dirt is
valid flower support), while trampling under either crop age
breaks the crop and returns the seed.

### 1.3 Growth — two advances, second one changes block

Shared crop mechanics (same growth-points formula as
wheat/carrot/potato/beetroot, **without** beetroot's extra 2/3
multiplier): on random tick (Java `randomTickSpeed` 3 per 16³
section per tick, mean one random tick per block per
4096/3 ≈ 1365 ticks ≈ 68.3 s), if **raw brightness at the crop
≥ 9** (sky light ignoring time of day — open sky qualifies day
and night; torchlight qualifies underground):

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
advance with probability p = 1 / (floor(25 / f) + 1)
```

"Same crop" for the crowding penalty means `torchflower_crop`
next to `torchflower_crop` (either age); a matured neighbour is
now `torchflower`, a different block, and no longer penalises
`[verify same-block-class check]`. Each successful advance:
age 0 → age 1, age 1 → **`torchflower` block** (state 628 in
our registry). There is no age 2 and no in-place mature state —
allocating 3 crop states would be a parity lie. Reference
points (interior crop, farmland all around, mean time =
2 advances × 1365 ticks ÷ p ÷ 20):

| Layout | f | p per random tick | Mean time to flower |
|---|---|---|---|
| Hydrated, alternating rows | 10 | 1/3 | ≈ 6.8 min |
| Hydrated, solid field (penalty) | 5 | 1/6 | ≈ 13.7 min |
| Dry, alternating rows | 4 | 1/7 | ≈ 15.9 min |
| Dry, solid field | 2 | 1/13 | ≈ 29.6 min |
| Single farmland, hydrated | 4 | 1/7 | ≈ 15.9 min |
| Single farmland, dry | 2 | 1/13 | ≈ 29.6 min |

**Bone meal:** exactly **+1 transition per application**, no
RNG — age 0 → age 1, age 1 → flower; two bone meal from seed to
flower, deterministically. This is neither wheat's +2–5 ages
nor beetroot's 75%/+1; per-crop bone-meal data must express
"exactly one step, terminal step changes block". No light
requirement `[verify]`. Bone meal on the mature flower does
**not** duplicate it (pinned in `torchflower.md` — the generic
small-flower duplication rule must exclude it). Dispenser
bone-meal parity deferred with dispenser. Pollinated bees can
advance `#bee_growables` crops; exact bee growth step/chance
`[verify when bees land]`.

### 1.4 Loot — seed back, never a harvest pool

Any tool or hand, instant break:

- **Age 0 and age 1:** exactly **1 torchflower seed**. Fortune
  changes nothing; there is no binomial seed pool at any age
  (cloning wheat's mature loot is the trap — this crop's
  "harvest" is a different block).
- **Mature flower** (separate block): exactly 1 torchflower,
  **no seed returned** — the seed is consumed by growing, so
  the loop is one-way and renewable only via more sniffer
  digging. Fortune does not affect the flower either.
- Silk Touch does not return the crop (no block item exists);
  shears have no special behaviour.
- Support-loss pop, trampling, wash-away, and piston
  destruction pay the same 1 seed; explosion loot decays by
  1/power [shared explosion deferral].

### 1.5 Seeds item, consumers, and survival source

Seeds: stack 64 (dump-verified both versions). Compost **30%**
(the flower composts separately at **85%** — do not merge the
two rows). Seeds breed sniffers and chickens, reduce snifflet/
chick remaining growth by 10%, and tame parrots; feeding the
**flower** breeds nothing (name-match trap, pinned in
`torchflower.md`). Farmer villagers can **plant** torchflower
seeds but cannot harvest the mature flower `[verify version —
Wiki marks this with a footnote]`. Advancements: planting
counts for "A Seedy Place" and "Planting the Past" (record
only; no advancement system).

**Sole survival source: the sniffer.** A finished dig drops
1 torchflower seed with **50%** chance (otherwise a pitcher
pod), only when digging in dirt, grass block, podzol, coarse
dirt, rooted dirt, moss block, pale moss block, mud, or muddy
mangrove roots — **not mycelium** (the negative is pinned;
mycelium is valid flower support but invalid dig ground). No
generation, no chest loot, no wandering-trader trade, no
recipe. Until the sniffer lands, seeds — and therefore the
whole crop — are creative-only in survival; do not fake a
generation feature or trader trade as a substitute.

## 2. Current ZaCraftntion behaviour

- **Crop: nothing.** `grep torchflower_crop crates/` is empty.
  No states, no `zc:torchflower_seeds` item, no tiles bundled
  (Faithful stage0/stage1 verified in both clones), no loot arm,
  no growth arm. Mentions exist only in other analyses
  (`torchflower.md`, `farmland.md`, `composter.md`).
- **Mature form landed:** state 628 `sapling_def("zc:torchflower")`
  (Cross/Cutout/opacity 0/hardness 0/emission 0), shared
  small-flower props arm (blast 0, map 7 PLANT, Grass sound,
  ignite 60/burn 100, push Destroy, not replaceable), block
  item, tile 166. Correct row — but currently unobtainable in
  survival because the entire sniffer → seeds → crop chain is
  missing.
- **The wheat skeleton it would clone** (states 658–665,
  `sapling_def` cross; props blast 0, map 18, Grass sound,
  `random_tick`, push Destroy, `drop = None` with age loot in
  `zc-items`):
  - Placement gate in `zc-sim/interaction.rs` refuses wheat
    unless farmland below — correct shape, but wheat-specific
    (`wheat_age(place_id)`) and missing the Java light ≥ 8
    planting gate. Torchflower seeds placed today would be
    refused by nothing (no item exists) — the gate must become
    crop-keyed, not copy-pasted per crop.
  - **Growth is still the placeholder:** `random_tick_wheat`
    rolls flat 1/4 and subtracts sky darkening, so open-sky
    wheat stops growing at night. Cloning it imports both bugs
    plus wrong pacing (flat 1/4, 2 advances ⇒ ≈4.6 min
    everywhere, hydrated or dry, day only) and, worse, wheat's
    arm increments within its own age range — it has no
    terminal-transition-to-another-block concept at all.
  - **Support pop is lootless:** `step_ground_plant` pops wheat
    to air with no drop (only dead bush pays a stick).
    Minecraft pays the seed back. Torchflower would inherit
    the lootless pop.
  - **Farmland dry-revert recognises only wheat:**
    `random_tick_farmland` reverts dry farmland to dirt unless
    `wheat_age(above)` — a torchflower crop above would not
    protect it, and the crop would then pop lootless. Live bug
    the moment any second crop lands (beetroot analysis flags
    the same).
  - Creative inventory lists registry states with a hide-list
    for variants; crop ages must be hidden or both ages flood
    it (wheat ages already do).
- **Missing shared systems:** hoe tilling (farmland itself is
  creative-only — no use-on-block seam), bone meal use
  (`zc:bone_meal` item exists, inert — so the deterministic
  two-bone-meal path cannot work), trampling, rain hydration,
  Fortune context in loot (moot here — no Fortune branch),
  compost field (30% seeds / 85% flower pinned, homeless),
  sniffer (sole seed source), farmer-villager planting, bees
  (`#bee_growables` + flower pollination), `crop` sound group,
  note-block instrument field, per-position model offset.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | Block absent: 2 age states + props (map 7, non-flammable, emission 0) | Blocker (identity) | XS |
| 2 | Terminal transition age 1 → `torchflower` (628) unrepresentable in wheat-keyed growth | Blocker (identity) | S (descriptor field) |
| 3 | Seeds item absent: `zc:torchflower_seeds` plantable → age 0, stack 64 | Blocker (loop) | XS |
| 4 | Tiles absent: `torchflower_crop_stage0/1` in both packs + mesher arm | Blocker (visible) | XS |
| 5 | Growth: needs shared growth-points formula, raw-light ≥ 9; cloning wheat imports flat-1/4 + night-stop bugs | High | S (family function) |
| 6 | Loot arm absent: both ages → exactly 1 seed, no Fortune pool | High | XS |
| 7 | Farmland dry-revert + placement gate + support pop are wheat-keyed, not crop-keyed | High (live bug on landing) | XS |
| 8 | Support pop lootless (shared with wheat) | Medium | S (loot-roll intent channel) |
| 9 | Planting light ≥ 8 gate missing (probably wheat too) | Medium | XS |
| 10 | Bone meal exactly +1 transition (≠ wheat 2–5, ≠ beetroot 75%) | Medium | M (use-on-block seam) |
| 11 | Creative inventory floods 2 ages | Low | XS (hide-list) |
| 12 | Sniffer source (50% dig, dig-ground set, mycelium negative), farmer planting, bees, compost 30/85, trampling | Deferred systems | — |

## 4. Plan (dependency order)

1. **Crop descriptor first, torchflower second.** Generalise
   the wheat seams into data before adding states (shared with
   beetroot/carrot/potato queue): a crop table in `zc-registry`
   — key prefix, age range, growth multiplier, mature loot,
   bone-meal rule, and for this crop a **terminal state**
   field (`on_mature: TORCHFLOWER`) so the last advance edits
   to a different block instead of `age + 1`. Every wheat-keyed
   check becomes crop-keyed in the same commit: placement
   farmland gate (`zc-sim`), support pop + farmland dry-revert
   protection (`zc-behavior`), scheduled-update priority,
   creative hide-list. Pin test: dry farmland under
   torchflower age 0 does **not** revert; under air it does.
2. **States + props + tiles.** Append 2 states
   `zc:torchflower_crop/a0..a1` via `sapling_def`; props arm
   blast 0, map **7**, Grass sound interim (dedicated `crop`
   sound group when sound lands — wheat shares this),
   `random_tick`, push Destroy, `spawn_surface = false`,
   `replaceable = false`, flammability 0/0 (correct here,
   unlike the mature flower's 60/100 — do not share the flower
   arm), emission 0, `drop = None` (seed loot in items).
   Bundle `torchflower_crop_stage0/1.png` from both Faithful
   clones, mesher tile arm keyed by age, pack.toml +
   resource-pack name list. Guard: tile/state count assertions
   move together.
3. **Seeds item + loot.** `block_item("zc:torchflower_seeds",
   TORCHFLOWER_CROP)` (places age 0). Loot arm in
   `resolve_loot`: either age → exactly 1 seed, no RNG, no
   Fortune branch. Pin tests: ages 0–1 exactly 1 seed over RNG
   sweep; mature flower still drops itself and never a seed.
4. **Exact growth, shared.** Land the growth-points function
   (3×3 soil scan, crowding penalty by same-crop class,
   denominator `floor(25/f)+1`, raw-light ≥ 9 gate with **no**
   darkening subtraction) as the family function; torchflower's
   advance resolves through the descriptor's terminal state.
   This fixes wheat's two growth bugs in the same wave — do
   not land a second crop on the placeholder. Pin tests:
   hydrated rows denom 3, solid hydrated denom 6, dry solid
   denom 13; age 1 advance yields state 628, not a third crop
   state; diagonal mature flower does not trigger the penalty
   `[verify mixed]`; sky 15 + darkening 11 + block 0 ⇒ grows.
5. **Planting light gate.** Add raw brightness ≥ 8 at target
   cell to the shared crop placement path (wheat included),
   after pinning raw-vs-effective `[verify]`. Pin: farmland in
   darkness refuses seeds, torchlit farmland accepts; dirt
   always refuses torchflower seeds while accepting the
   flower.
6. **Pop loot.** Route crop support-pop through the loot-roll
   intent channel on `BehaviorOutcome` (shared with wheat);
   until it lands, deterministic 1 seed on pop is exact for
   this crop (no RNG in its table) — smaller deviation than
   wheat's.
7. **Deferred, recorded not faked:** hoe tilling + bone meal
   (exactly +1 transition, two to flower) on the generic
   use-on-block seam, sniffer dig source (50%, dig-ground set
   with mycelium excluded — ride the pitcher-plant wave so the
   dig loot table is built once), farmer planting (plant yes,
   harvest no), bees (`#bee_growables` advance + flower
   pollination), trampling asymmetry (crop breaks, flower
   survives), compost 30% seeds vs 85% flower, `crop` sound
   group, harp instrument field, per-age outline extents,
   model offset.

## 5. Architecture notes

- Torchflower is the **terminal-transition crop**: the first
  crop whose maturity is a different block. The descriptor
  needs an explicit mature-state field rather than assuming
  `base + max_age`; pitcher plant (two-block tall mature form)
  will stress the same seam harder, so design for both.
- Age-in-key (`zc:torchflower_crop/aN`) matches the wheat
  precedent; loot parses the key suffix. With beetroot/carrot/
  potato queued, prefer passing `BlockStateId` into
  `resolve_loot` over more key parsing (wheat analysis already
  flagged this limit).
- Bone-meal rule is per-crop data: `ExactlyOneStep` here vs
  wheat `Range(2, 5)` vs beetroot `ChancePlusOne(75)` — the
  family function stays branch-light and the terminal step
  reuses the growth transition, so bone meal and random tick
  can never disagree about what "advance" means.
- No block entity, no waterlogging, no facing: allocation is
  trivially append-only and save-compatible (palette keys
  `zc:torchflower_crop/aN`); a save containing age 1 reloads
  and matures into the already-registered flower state.

## 6. Owner questions

1. Land torchflower crop together with the shared exact-growth
   fix (recommended — one wave, wheat pacing fixed too), or
   crop rows first on placeholder growth like wheat did?
2. `--` criteria: after states/item/tiles/loot/exact growth/
   terminal transition/crop-keyed farmland + pins
   (recommended), with tilling, bone meal, and the sniffer
   source as named deferrals — or held until the survival loop
   closes (hoe + sniffer)?
3. When the sniffer wave is scheduled, does pitcher plant ride
   the same wave so the dig loot table (50/50 seed/pod) is
   built once? (Same question as `torchflower.md` §5.)
4. Wiki constants accepted now (map 7, non-flammable, planting
   light ≥ 8, crowding class, farmer-plant footnote) vs
   Mojang/decompiled pull first?
