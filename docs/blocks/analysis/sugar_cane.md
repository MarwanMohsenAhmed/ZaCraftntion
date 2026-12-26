# sugar_cane — deep analysis and exact-parity plan

Block: `minecraft:sugar_cane` → proposed ZaCraftntion
`zc:sugar_cane/a0..a15`. Analysed at HEAD `ac1e998`; the block is
**absent entirely** (no state, item, tile, recipe, behaviour, or
generation; only the unmarked `sugar_cane` row in
`docs/blocks/BLOCK-LIST.md`). No ids are claimed here — allocation is
the parent's to serialise (counts only: **16 states / 1 item / 1
tile**). Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local
dumps (read directly), Minecraft Wiki `Sugar Cane` (placement list,
growth, generation, compost, piston, biome tint). Conflict order:
official > structured dump > Wiki. The dump encodes no placement,
growth, map colour, or compost data, so those are Wiki-sourced;
constants not verified against a decompiled pull are flagged
`[verify]`.

## 0. Verdict in one paragraph

Sugar cane is not a decorative cross plant; it is a **water-adjacency
column crop** whose identity is three coupled rules, none of which
exists here yet: (1) placement/survival only on a fixed soil set
whose block is horizontally adjacent to water (or a waterlogged
block / frosted ice), or stacked on cane; (2) a 16-step `age`
counter that advances **only on the top segment**, adding one block
of height on the 16th random tick, capped at 3 grown blocks, in any
light; (3) uprooting with self-drop when support or water goes away,
including the whole column above. The static row is trivial
(hardness/blast 0/0, cross/cutout/no collision, map 7 PLANT, grass
sound, not flammable, push Destroy, self-drop, stack 64, one
Faithful tile in both packs), and most hosts already exist: cross
meshing with grass tint channel, random-tick sampler at Java's
3/section/tick, delay-1 plant support pops with a drops channel,
piston `PushReaction::Destroy` classification, paper item. The
missing pieces are the cane-specific support predicate (soil set +
water adjacency — the current `sapling_can_survive_on` is the wrong
set and has no water term), the age/growth arm, loot on piston pop
(currently lootless for every Destroy block), the sugar item +
both recipes, and generation. Bone meal must **not** work (Java;
Bedrock grows it to 3 — clone trap).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified identical in 26.1 (block 282, states 6947–6962) and
1.21.11 (block 281, states 6746–6761): **16 states** `age=0..15`,
default age 0, hardness **0.0**, resistance **0.0**, filterLight
**0**, emitLight 0, transparent, bounding box `empty` (no
collision), stack 64, `drops: [257]` = the sugar cane item itself
(self-drop at every age; the item is also the planting item — no
separate seed). Wiki: mined instantly with anything (0.05 s nominal
breaking time), map colour **7 PLANT**, note-block instrument harp
(default), sound type **grass**, **not flammable** and does not
catch fire from lava (unlike short grass/flowers at 60/100 — do not
clone the ground-plant flammability row), push reaction Destroy
(piston push breaks it with drop; sticky pull does nothing), not
replaceable `[verify]`, compost chance **50%**. Model is
`tinted_cross`: two diagonal quads spanning ~14.4×16×14.4 model
units (the cross is inset, not corner-to-corner) `[verify exact
extents against the Mojang model]`, tinted by biome **grass**
colour (plains `#91BD59`; desert `#BFB755`, jungle `#59C93C`,
badlands `#90814D`, swamp `#6A7039`, …). One texture serves all 16
ages — age is invisible.

### 1.2 Placement and survival (the identity predicate)

Cane may be placed, and survives, only when **either**:

- the block below is another sugar cane (any age), **or**
- the block below is in the soil set — grass block, dirt, coarse
  dirt, rooted dirt, podzol, mycelium, sand, red sand, suspicious
  sand, moss block, pale moss block, mud, muddy mangrove roots —
  **and** at least one of the four blocks horizontally adjacent to
  that soil block is water, a waterlogged block, or frosted ice.

Fine points that farm designs depend on:

- Water must be side-adjacent to the **soil** block, at soil level:
  diagonal water, water above the soil, and water beside the cane
  itself do not count.
- The water cell may be covered by any block above it; covered
  water still counts. Flowing water counts (any water fluid state)
  `[verify source-vs-flow distinction — Wiki says "water"]`.
- Snowy variants of grass/podzol are the same block in Java, so
  they support cane; our separate snowy states must be in the set.
- Muddy mangrove roots support cane at any axis; plain mangrove
  roots do not (mirror of the sapling rule, where muddy roots
  support and plain roots do not).
- Not in the set: farmland, clay, gravel, stone, soul sand/soil,
  packed mud, moss carpet. Do not reuse `sapling_can_survive_on`
  (dirt family + muddy roots + mud, no sand/mycelium/moss, no water
  term) or the ground-plant soil rule.
- Placement refusal is a refusal (item not consumed), as with wheat
  on non-farmland today.
- Stacking by hand is unbounded: cane on cane always places, any
  height. Only *growth* caps at 3 (natural generation can reach 4,
  and cross-chunk patch bleed can theoretically exceed that).

### 1.3 Growth — exact algorithm

On random tick (Java `randomTickSpeed` default 3 per 16³ section
per tick; mean one random tick per block per 4096/3 ≈ 1365 ticks
≈ 68.3 s), for a cane segment:

```text
if the cell above is not air: do nothing        // only the top ages
count cane segments below (height = 1 + cane directly beneath)
if height >= 3: do nothing                      // grown cap
if age == 15:
    place cane age 0 in the cell above
    reset this segment to age 0
else:
    age += 1
```

Consequences, all player-visible:

- A fresh top segment needs **16 random ticks** to add one block:
  mean 16 × 1365 ticks ≈ **18.2 min** per block of height on Java
  (Wiki rounds to 18), with wide variance (sum of 16 geometric
  waits). Height 1→3 mean ≈ 36.4 min.
- **Light is irrelevant** — grows in complete darkness, underground,
  any dimension. Do not clone wheat's light ≥ 9 gate or sapling
  light rules.
- Lower segments never age while covered; their stored age is
  whatever it was when they were the top (0 after a growth event,
  since growth resets the parent). Harvesting the top two of a
  3-column leaves a base at age 0, so the regrowth clock restarts
  in full — the standard farm assumption.
- A manually stacked 4+ column never grows and its top never ages;
  a top segment with a solid block above never ages either (age
  resumes when the cell above clears) `[verify: air-only vs
  replaceable-above — Wiki/algorithm says air]`.
- **Bone meal does nothing in Java.** Bedrock grows cane to 3 with
  one bone meal; implementing that would be a parity bug here.
- Growth requires the chunk loaded/simulated (shared random-tick
  host behaviour, already true of our sampler).

### 1.4 Uprooting, breaking, pistons, fluids

- When the support becomes invalid (soil removed/replaced, or the
  cane below broken), the segment uproots and **drops itself**;
  the segment above then loses its support in turn, so a whole
  column cascades down segment by segment, each dropping one cane.
  Breaking the base of a 3-column by hand therefore yields 3 cane
  (1 mined + 2 uprooted) `[verify cascade timing: same-tick chain
  vs 1-tick-per-segment scheduled updates]`.
- When all adjacent water is removed, the base uproots on the next
  block update or random tick (Java is lazy here; Bedrock is
  immediate — another clone trap). The water cell is diagonal to
  the cane, so no direct neighbour update reaches it; this laziness
  is observable and should be preserved, not "fixed".
- Direct mining at any age, any tool or hand: instant, drops 1
  cane. Fortune/Silk Touch change nothing (self-drop already).
- Piston push into cane, or pushing another block into its cell:
  cane breaks and drops itself; it does not count toward the
  12-block push limit. Sticky pull: nothing (not pulled, not
  broken). This is the farm harvesting mechanism (observer +
  piston at height 2/3), so the drop is identity, not polish.
- Flowing water/lava washing over cane breaks it with drop
  `[verify]` (shared wash-away gap with torches/plants); explosion
  drops decay by 1/power `[shared explosion deferral]`. Fire does
  not spread to it (not flammable, §1.1).

### 1.5 Generation and sources

- Overworld surface patches next to water: a patch attempt places
  up to 20 columns within 4 blocks horizontally of one point, all
  at the same height; a column lands only on air over valid soil
  with water horizontally adjacent to the soil. Column height
  2 (11/18), 3 (5/18), or 4 (2/18). Attempt frequency by biome:
  desert every chunk, swamp 1/3, badlands family 1/5, most others
  1/6; absent from cherry grove, meadow, grove, snowy slopes,
  frozen/jagged/stony peaks, mangrove swamp, and cave biomes.
  Surface-pinned: never underground.
- Wandering trader sells 1 cane for 1 emerald (6% of offers, 8 in
  stock). No other survival source; the crop is renewable once
  found.

### 1.6 Consumers

- **Paper**: 3 cane in a row → 3 paper (shaped; our ingredient-count
  recipes approximate shape — 3 cane → 3 paper, table or inventory?
  Java paper is craftable in the 2×2 inventory grid `[verify]`).
  Paper item already exists (`zc:paper`, book recipe landed) but
  has **no source** today — cane is its missing head.
- **Sugar**: 1 cane → 1 sugar. Sugar item does not exist here yet;
  downstream cake/pumpkin pie/fermented spider eye/speed potions
  all absent.
- **Composter**: 50% chance to raise level by 1 (composter block
  analysed, behaviour absent; needs the shared compost-chance
  field — cane is 50, between seeds 30 and wheat 65).
- Villager farmer / panda breeding / map + firework chains via
  paper: deferred systems, recorded only.

## 2. Current ZaCraftntion behaviour

- **Absent entirely.** `grep sugar crates/` is empty: no states in
  `BUILTIN_DEFS` (874 states at HEAD, last `zc:cactus` 873 — itself
  a single inert state, so the cactus age/growth sibling is not a
  template to clone), no `zc:sugar_cane` or `zc:sugar` item, no
  tile in either Faithful pack directory (414 tiles each; the
  source tile exists in both clones —
  `faithful-ref/f32|f64/.../block/sugar_cane.png`, 32×32 / 64×64,
  single frame, no `.mcmeta` strip), no recipe, no terrain feature.
  `zc:paper` exists as a material with the book recipe, sourceless.
- **Hosts that already fit:** `sapling_def` gives exactly the
  static shape (Cross, Cutout, opacity 0, no collision, hardness
  0); cross meshing emits two double-wound diagonal quads with
  `tint_for_face` — but corner-to-corner (full 1×1 diagonal), not
  the inset ~14.4-unit cross, and `TintChannel::Grass` is wired
  only for short grass/fern/grass-block-top (plains `#91BD59`
  everywhere; per-biome tint absent, shared). Random-tick host:
  `zc-sim` samples 3/section/tick (Java default) and
  `BehaviorEngine::random_tick` dispatches on `props.random_tick`
  with caller-seeded RNG — wheat/farmland/grass arms are the
  precedent. Support-pop host: `step_ground_plant` (delay-1
  scheduled update, `outcome.drops` channel exists) — but its soil
  predicate is sapling/ground-plant logic, and only dead bush
  drops; wheat pops lootless there today.
- **Placement host:** `zc-sim/interaction.rs` refuses unsupported
  sapling/ground-plant/wheat placement instead of pop-after-place —
  the right refusal semantics; cane needs its own gate arm
  (soil + water adjacency, or cane below), including stacking on
  cane, which no current plant allows.
- **Piston host:** `classify_piston_block` maps
  `PushReaction::Destroy` → `Poppable` (breaks, doesn't count
  toward 12, sticky pull ignores non-Movable — all correct), but
  the pop is **lootless**: `try_extend` records `popped_state` only
  for redstone wakeups and never pushes to `outcome.drops`. Every
  Destroy block (leaves, plants, wheat) shares this hole; cane
  farms make it identity-visible.
- **Water host:** `builtin::fluid_kind` recognises source + 7 flow
  levels as water — enough for the adjacency term. Waterlogged
  blocks exist only as leaves/roots states with no generic
  "contains water" query; frosted ice does not exist. Rooted dirt
  and suspicious sand do not exist either (suspicious sand is
  studied, unlanded), so two soil-set members are currently
  unrepresentable.
- **Terrain:** `zc-terrain` has 5 biomes (Ocean/Plains/Forest/
  Desert/RockyHills), coastal sand, sea level 63, oak trees only,
  zero vegetation features. No patch-feature system, no swamp/
  badlands/river biomes to hang the frequency table on.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | Block absent: 16 age states, item, tile, props row | **Blocker** (identity) | S |
| 2 | Support predicate: soil set + horizontal water adjacency to soil; stacking on cane | **Blocker** (identity) | S |
| 3 | Growth arm: top-only ageing, 16 ticks, height cap 3, no light gate, no bone meal | **Blocker** (identity) | S |
| 4 | Uproot cascade with self-drop per segment; lazy water-removal uproot | High | S (drops channel exists) |
| 5 | Piston pop lootless (shared Destroy hole) | High (farm harvest) | XS–S |
| 6 | Sugar item + paper/sugar recipes (paper currently sourceless) | High (consumer head) | XS |
| 7 | Generation: surface patches, heights 2/3/4, biome frequencies | High (survival source) | M (feature system + biomes) |
| 8 | Soil members missing: rooted dirt, suspicious sand; waterlogged/frosted-ice adjacency terms | Medium | S, partly blocked on those blocks |
| 9 | Cross inset (~14.4 units) vs corner-to-corner; per-biome grass tint | Low (visual) | S / deferred tint system |
| 10 | Compost 50% (no field, no composter behaviour), trader trade, wash-away | Deferred systems | — |

## 4. Plan (dependency order)

1. **Rows + tile + item** (`zc-registry`, `zc-meshing`,
   `zc-items`): 16 states `zc:sugar_cane/a0..a15` via
   `sapling_def`; props arm: blast 0, map 7, Grass sound,
   flammability **0/0** (explicitly not the plant 60/100), push
   Destroy, `random_tick = true`, `spawn_surface = false`,
   `replaceable = false`, drop defaults to `zc:sugar_cane` (the
   variant-key default already strips `/aN`). One tile copied from
   both Faithful clones; `tile_for_face` arm for all ages;
   `tint_for_face` → `TintChannel::Grass`. Item
   `block_item("zc:sugar_cane", <age-0 state>)`; hide ages 1–15
   from creative inventory (wheat precedent). Pin tests: hardness/
   blast 0, map 7, not flammable, self-drop key at a0 and a15.
2. **Support predicate** (`zc-registry` helper +
   `zc-sim` placement gate + `zc-behavior` survival check, one
   shared function): `sugar_cane_can_survive(world-ish inputs)` —
   below is cane, or below ∈ soil set (grass/snowy grass, dirt,
   coarse dirt, podzol/snowy podzol, mycelium, sand, red sand,
   moss, pale moss, mud, muddy roots any axis; rooted dirt +
   suspicious sand added when they land) **and** any of the 4
   horizontal neighbours of the soil cell is water
   (`fluid_kind == Water`, source or flowing), a waterlogged state
   (leaves/roots waterlogged today; generic query when waterlogging
   convention lands), or frosted ice (when it exists). Placement
   refuses otherwise; stacking on cane always allowed. Pin tests:
   diagonal water refuses, water above soil refuses, covered water
   accepts, flowing water accepts, farmland/clay/gravel refuse,
   plain roots refuse, muddy roots accept, cane-on-cane accepts at
   height 5.
3. **Growth + uproot arm** (`zc-behavior`): schedule cane like
   ground plants (delay 1, priority fluid class) for support
   checks; `step_sugar_cane` pops to air + `outcome.drops` self
   when the predicate fails (cascade emerges from neighbour
   scheduling of the segment above — verify each pop schedules the
   cell above, else add it). Random-tick arm per §1.3 exactly: air
   above, height count below < 3, age 15 → place a0 above + reset
   self a0, else age+1; **no light check, no RNG roll** (the
   randomness is the sampler's). Water-removal laziness: do not
   add a diagonal wakeup; uproot happens when a scheduled/random
   tick next touches the base — but random tick must therefore
   also run the survival check, not only growth. Pin tests: 16
   forced random ticks grow exactly one block; lower segment never
   ages; height-3 top never ages; height-5 manual stack inert;
   solid above freezes age; darkness grows; base break cascades
   3 drops; water removal uproots on next random tick, not
   instantly.
4. **Piston pop loot** (`zc-behavior/piston.rs`): when the popped
   state's props drop is `Some(key)`, push `(term_pos, key)` to
   `outcome.drops` (cane, plants, wheat-age loot needs its roll
   channel — scope this step to schema drops and record wheat
   separately). Pin test: piston into cane base drops 1 cane,
   column above cascades, sticky pull leaves cane standing.
5. **Consumers** (`zc-items`): `zc:sugar` material; recipes
   3 cane → 3 paper, 1 cane → 1 sugar (inventory-legal per §1.6
   `[verify]`; shaped-row approximation recorded). Compost 50
   recorded for the composter wave, not faked.
6. **Generation** (`zc-terrain`, after/with vegetation features):
   surface patch attempts per §1.5 mapped onto the 5 current
   biomes (desert every chunk, plains/forest 1/6, ocean/rocky
   hills `[verify mapping — Java has no direct equivalent]`),
   heights 2/3/4 at 11/18, 5/18, 2/18, soil+water predicate reused
   from step 2, age 0 segments. Full biome frequency table waits
   on swamp/badlands/river biomes.
7. **Visual polish**: inset cross extents shared with other tinted
   crosses if the model audit confirms ~14.4 units; per-biome tint
   with the shared tint system (plains green is correct today for
   plains/forest/desert-coast generation).

## 5. Owner questions

- `--` criteria: recommended after steps 1–5 (placement, growth,
  uproot cascade, piston drop, recipes) with generation (step 6)
  as the survival-source condition — or is creative-plantable +
  farmable enough for `--` while terrain vegetation is still
  absent for every plant?
- Recipe shape honesty: paper is a shaped 3-in-a-row in Java; our
  count-based crafting accepts any arrangement. Accept as the
  standing shaped-recipe approximation, or hold paper until the
  crafting grid lands?
- Water adjacency scope for v1: water fluid only, or also
  waterlogged leaves/roots (representable today) before the
  generic waterlogging convention is decided?
- Cascade timing `[verify]` (same-tick vs 1 tick/segment) and
  air-vs-replaceable above for ageing: pin from decompiled data
  before implementing, or accept Wiki-level behaviour and record
  the deviation?
