# red_mushroom — deep analysis

## 1. Minecraft spec (Java, target 26.1 / 1.21.11)

Dump-verified identical in 26.1 (block id 173, single state 2337,
item id 249) and 1.21.11 (block id 172, state 2136, item 248):

- **1 state**, no properties, stack 64, hardness 0, blast
  resistance 0, transparent, `filterLight 0`, **emission 0**
  (the brown sibling emits 1; red does not — do not clone it),
  empty collision box, instantly mined by hand or any tool,
  drops itself. Map colour **28 COLOR_RED**. Note-block
  instrument: default (harp). Sound: the **grass** sound set
  despite being a fungus (Mojang-confirmed, not a bug).
  Not flammable, does not catch fire from lava, push reaction
  destroys it (plant class), not `#replaceable`.
  Tag: `enderman_holdable`.
- Model: cross planes, cutout. Faithful tile verified in both
  f32 (32×32) and f64 (64×64) clones, single frame
  (`.mcmeta` present but mipmap-only, not animated).

### Placement / survival (pre-26.4 rule — our target)

- Plantable on a block with a **full top surface** (nearly any
  opaque block: stone, planks, crafting table, pumpkin, …;
  **not** slab/stair top surfaces) only where the light level
  at the mushroom is **below 13** (≤12) and it is not directly
  under the sky. On **mycelium, podzol, or nylium** (either
  nylium) it can be planted and remain at **any** light level,
  including open skylight.
- It pops off and **drops as an item** when: the block below
  is moved/destroyed; a fluid flows over it; or a neighbouring
  block changes state while it is *not* on
  podzol/mycelium/nylium and light is ≥13. (26.4 removes the
  light requirement — that is *after* our 26.1 target; do not
  implement the new rule by accident from a current wiki read.)

### Spread (identity behaviour 1)

- On random tick: **4%** chance to attempt spreading, only if
  fewer than **5 red mushrooms** exist in the **9×9×3** volume
  around it (brown mushrooms don't count, and vice versa).
- Java offset algorithm: 5 iterations of a weighted random
  walk from the source — per iteration dx,dz ∈ {−1,0,1}
  uniform, dy ∈ {−1,0,1} with weights 25/50/25. In the first
  4 iterations, if the candidate cell is a valid mushroom
  position it becomes the new walk origin, else the origin
  stays; on the 5th, a valid candidate receives the new
  mushroom. Valid = empty cell, support below with full top,
  light ≤12 unless support is mycelium/podzol/nylium. Reach is
  therefore up to 5 blocks away diagonally, heavily weighted
  to within 1–2 blocks. A naive "random neighbour cell"
  implementation is observably wrong (wrong distribution, no
  diagonal-up/down chaining).

### Huge mushroom (identity behaviour 2)

- Bone meal on a planted red mushroom: **40%** per use to grow
  a huge red mushroom, provided the support is a proper block
  — podzol/mycelium/nylium at any light; grass block, dirt,
  coarse dirt, rooted dirt, mud, muddy mangrove roots, moss
  block, or pale moss block at light ≤12 (Java, pre-26.4) —
  and the column directly above is clear of solid blocks
  (Java red checks essentially the stem column, 1×height×1
  air-or-leaves including one layer above the cap; unlike
  brown it does not require the whole 7×7 canopy volume
  clear, and non-suffocating blocks in the dome are replaced
  while full blocks remain).
- Height normally 5–7, with a 1/12 chance of doubling-minus-1
  (9/11/13); minimum 5 clear above, 7 for most, 13 for all.
  Cap = five 3×3 slabs of `red_mushroom_block` in a dome
  (45 cap blocks) on a `mushroom_stem` stalk. Cap blocks drop
  0–2 red mushrooms without Silk Touch (Fortune no effect),
  themselves with Silk; stem drops nothing without Silk.
  Small mushrooms never grow huge on their own — bone meal
  only.

### Sources and consumers

- Generation: patches in poorly lit areas (light ≤12), swamp
  surface under trees, old-growth spruce/pine taiga, mushroom
  fields, anywhere in the Nether (incl. Nether roof), fallen
  trees (up to 2), witch-hut flower pot, woodland-mansion
  mushroom rooms, trial-chamber podzol. Exact per-feature
  patch chances are biome-feature config [verify from feature
  data at terrain wave; wiki figures have drifted].
- Other sources: shearing a red mooshroom → 5 (becomes a cow);
  shearing a bogged → 2 mushrooms, each may be red; zombie
  (Java, incl. zombie-horse riders since 1.21.11) rare drop
  0–1 at 50%, Looting-scaled; wandering trader sells 3 for
  1 emerald (6% offer); enderman holding one drops it.
- Recipes (dump-verified, both versions): mushroom stew =
  brown + red + bowl; suspicious stew = brown + red + bowl +
  one small flower (per-flower effect); rabbit stew = cooked
  rabbit + carrot + baked potato + red mushroom + bowl.
  All shapeless. **Not edible raw.**
- Composter: **65%** chance to raise level by 1.
- Flower pot: `potted_red_mushroom` exists (drops pot +
  mushroom). Zombie horses: fed to heal 3 HP / tempt
  (1.21.11+).

## 2. ZaCraftntion today

Registered since the flowers wave and mostly correct as a row:

- State **642** (`RED_MUSHROOM`), `sapling_def` host: Cross,
  Cutout, opacity 0, emission 0, no collision, hardness 0,
  tool None (`builtin.rs:2821`, host at `:1974`). Props arm
  shared with brown (`builtin.rs:3538`): blast 0, map **28**,
  Grass sound, push Destroy, `spawn_surface = false`,
  `replaceable = false`, `random_tick = true`, and — unlike
  the flower arm — flammability left at the 0/0 default.
  All of that matches Minecraft. Item row exists
  (`zc-items:403`), schema drop = self, `resolve_loot`
  default arm returns 1× itself. Tile **180**, Faithful
  32/64 bundled (`pack.toml:308` in both packs).
- Support pop exists in `step_ground_plant`
  (`zc-behavior:815`): mushroom survives on sapling soil
  **or any opacity-15 block below**. Scheduled delay-1 via
  `is_ground_plant` (621..=642).

The behaviour around the row is where it breaks:

1. **Placement uses the wrong soil predicate.**
   `try_place` (`zc-sim/interaction.rs:166`) gates *all*
   ground plants on `sapling_can_survive_on` (dirt family +
   muddy roots + mud). So a red mushroom **cannot be planted
   on stone, planks, mycelium, podzol, or nylium** — its
   three signature supports are all refused — while the
   pop check would happily keep it on any opaque block.
   Placement and survival predicates disagree.
2. **No light gate anywhere.** Placement on dirt in full
   noon skylight succeeds; the pop check never looks at
   light, so it also *stays* there. Minecraft refuses the
   placement and pops it on neighbour change at light ≥13.
   The whole darkness identity is absent. (Behaviour has
   `sky_darkening` and world light nibbles available; the
   predicate just doesn't read them, and `try_place` has no
   light input at all.)
3. **Pop drops nothing.** `step_ground_plant` only emits a
   drop for dead bush (stick). Support removal / fluid wash
   deletes the mushroom silently; Minecraft drops the item.
   Same defect class as the other ground plants, but here
   the drop is the block itself, so it is a pure loss bug.
4. **`random_tick = true` with no dispatch arm.** The flag
   is set ("spread (behavior TODO)") but
   `BehaviorEngine::random_tick` (`zc-behavior:545`) has
   arms only for leaves/sapling/farmland/wheat/grass. The
   mushroom is sampled and does nothing: **no spread**, the
   4% / <5-in-9×9×3 / weighted-walk machine is entirely
   absent. The seeded `next_bounded` RNG channel already
   exists, so this is a missing arm, not missing plumbing.
5. **No bone-meal use, no huge mushroom.** Bone meal item
   exists (`zc-items:443`, 9-from-block recipe) but there is
   no use-on-block seam, so it cannot be applied to
   anything. `red_mushroom_block`/`mushroom_stem` rows have
   just landed as single inert cubes (states 925/926; the
   64-state six-face property family and 0–2 loot are their
   own analyses) — there is no growth feature to place them.
6. **Consumers absent:** no bowl/stew items or recipes, no
   composter (and no `compost_chance` field — the 65% has
   nowhere to live), no flower pot / potted variant, no
   mooshroom/bogged/zombie-horse/wandering-trader/enderman
   carry, no terrain generation of mushrooms (no swamp /
   mushroom-fields / Nether biomes, no patch features).
   Survival source today is therefore: creative inventory
   only. The item is a dead end.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| State/item/tile/props row | 1/1/1, map 28, grass sound, 0/0 flammable | exact (642 / tile 180) | — |
| Emission | 0 (brown = 1) | 0 | — |
| Planting support | any full-top block | sapling soil only; mycelium/podzol/nylium refused | H |
| Light ≤12 / no skylight gate | yes, exempt on mycelium/podzol/nylium | absent in place + pop | H (identity) |
| Pop on support loss / fluid | drops item | pops, drops nothing | M |
| Spread | 4%, <5 in 9×9×3, 5-step weighted walk | flag set, no dispatch arm | H (identity) |
| Bone meal → huge mushroom | 40%, support+light+column rules, dome cap | no use seam, no feature | H (identity) |
| Generation | patches, swamp/taiga/mushroom fields/Nether | none | M (source) |
| Stews / composter 65% / pot | yes | items+systems absent | M (consumer) |
| Mob sources (mooshroom etc.) | yes | mobs absent | consumer |

## 4. Plan (dependency order)

1. **One shared survival predicate** in `zc-registry`
   (e.g. `mushroom_can_survive(support, light)`): support
   has full top face (sturdy-face predicate when it lands;
   interim opacity-15 + FullCube, explicitly excluding
   slab/stair tops) AND (support ∈ {mycelium, podzol,
   podzol_snowy?, crimson_nylium, warped_nylium} OR light
   at mushroom ≤12 and not sky-exposed). Use it in all
   three callers so they cannot drift again: `try_place`
   (needs a light read — world light nibbles + sky
   darkening at sim level), `step_ground_plant` pop, and
   spread target validation. Pin tests: plant on stone in
   darkness OK, on stone at noon refused, on podzol at
   noon OK, pop when torch placed beside it on dirt,
   no pop on mycelium.
2. **Pop drops itself:** `step_ground_plant` emits
   `zc:red_mushroom` (and brown sibling) on pop, same for
   fluid wash-away when that seam lands.
3. **Spread arm** in `random_tick`: 4% gate
   (`next_bounded(25) == 0` [verify exact denominator —
   4% may be `nextFloat < 0.04`]), count same-type in
   9×9×3 < 5, then the 5-iteration weighted walk
   (dx,dz uniform −1..1; dy 25/50/25) validating each
   candidate with the step-1 predicate; place on final
   valid candidate. Deterministic via `next_bounded`.
   Pin: seeded distribution sanity (most spreads within
   Chebyshev 2), cap at 5, no spread into light ≥13 on
   dirt, spread onto podzol in daylight.
4. **Bone-meal use seam + huge-mushroom feature** (shared
   with brown; red first or together): use-on-block
   dispatch for bone meal, 40% roll, support/light table
   above, Java red column-clear check, height 5–7 /
   1-in-12 double-minus-1, dome of 45 cap blocks + stem
   column, replace-only-non-suffocating rule. Depends on
   mushroom-block face states + 0–2 loot (their analyses)
   for a harvestable result; can land with inert cap cubes
   first if labelled.
5. **Consumers as their systems land:** bowl + three stew
   recipes (shapeless; suspicious-stew effect payload rides
   per-stack item data), `compost_chance = 65` field with
   composter, potted variant with flower-pot family,
   generation patches with swamp/mushroom-fields/Nether
   biomes, mob sources with mooshroom/bogged/trader.

## 5. Architecture notes

- This block is the cleanest proof that **placement,
  survival-pop, and spread-target are one predicate with
  three callers** — today they are three different rules
  (sapling soil / any-opaque / nonexistent) and the player
  can observe all three disagreements. The predicate needs
  light, which `try_place` currently never reads: placement
  validation becoming light-aware is a sim-level seam
  (sky darkening + light nibbles), shared with saplings'
  brightness gate and nylium conversion later.
- `random_tick` flag without a dispatch arm is a silent
  no-op class: a guard test asserting every
  `random_tick = true` builtin state has a dispatch arm
  (or an explicit exemption list) would have caught this
  and the mushroom-spread TODO at landing time.
- `--` held: row is exact, but both identity behaviours
  (darkness-gated survival/spread, bone-meal huge
  mushroom) are absent and there is no survival source or
  consumer. Steps 1–3 are small and self-contained; step 4
  rides the use-on-block seam.

## 6. Owner questions

1. Land steps 1–3 (predicate + pop drop + spread) as one
   small behaviour wave now, or wait and do red+brown+
   huge-mushroom together with the use-on-block seam?
2. Interim sturdy-top approximation (opacity-15 FullCube)
   acceptable until the sturdy-face predicate lands, given
   it wrongly allows e.g. leaves-adjacent full cubes that
   Minecraft allows anyway, but also full-cube forms
   Minecraft refuses [verify list]?
3. `--` criteria for plants: identity behaviour + source,
   or row + survival predicate enough with generation/
   consumers as named deferrals?
