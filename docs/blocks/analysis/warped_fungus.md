# warped_fungus — deep analysis and exact-parity plan

Block: `minecraft:warped_fungus` → ZaCraftntion
`zc:warped_fungus`. **Absent entirely** at HEAD `eaefcfb`
(registry 900 states 0–899, tiles 440/1024;
`grep -ri fungus crates/` is empty — no state, item, tile, or
behaviour; the BLOCK-LIST entry is unmarked). Counts only, no
ids claimed: allocation is **1 state / 1 item / 1 tile**.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local
dumps (blocks/items read directly), Minecraft Wiki
`Warped_Fungus` (placement set, bone-meal rules, map colour,
hoglin repulsion, compost, sound, tags; page crawled
2026-12-26). Conflict order: official > structured dump >
Wiki. The dump carries no behaviour, map colour, sound, or
tag data, so those are Wiki-sourced. Sibling analyses:
`crimson_fungus.md` (the pair partner — same machine, opposite
pairing; this file pins the warped deltas and does not repeat
its shared reasoning in full), `warped_nylium.md` (substrate,
state 881), `warped_stem.md` / `twisting_vines.md` (huge-
fungus components), `brown_mushroom.md` (the overworld
mushroom this must **not** be cloned from).

## 0. Verdict in one paragraph

Warped fungus is a one-state cross plant whose identity is
threefold and none of it exists here: **seed of the huge
warped fungus** (bone meal, warped nylium only), **hoglin
repellent** when placed (Java: hoglins flee to 7 blocks;
held or on-a-stick does nothing), and **strider food**
(breeding + warped fungus on a stick steering). The static
row is trivial and the cross-plant skeleton exists
(`sapling_def`/`plant_def`, states 621–642), so landing the
row is XS — but the same three clone traps as the crimson
sibling wait in that skeleton. **(1) It is not a mushroom:**
no light rule at all (brown/red mushrooms need light ≤12 +
no sky off override supports; fungi plant at any light), no
random-tick spread (mushrooms spread at 4%; fungi never
self-spread — renewal is bone meal on nylium), and its
support set is a fixed soil list, not the mushrooms'
full-top-surface geometry predicate. **(2) It is not a
flower:** flammability is **0/0** (the flower props arm
carries ignite 60 / burn 100), map colour is **23
COLOR_CYAN** (not plant green 7, not crimson's 35 NETHER,
not warped nylium's dedicated colour), sound is the
dedicated `fungus` type (not grass), and it is not
`#replaceable`. **(3) Growth is substrate-locked:** bone
meal grows it huge only on **warped** nylium specifically
(40% per use) — crimson nylium, soul soil, and every other
legal support refuse. The warped-only fourth trap is the
repellent: it is a **placed-block** effect with a radius,
not an item property, so a row landed without a
`hoglin_repellents` membership record silently loses the
identity the moment hoglins arrive. Everything downstream
is absent: no bone-meal use seam (the item is inert
material), no huge-fungus placer, no warped stem/hyphae or
twisting vines for trunk/canopy, no hoglin or strider, no
fishing rod for the on-a-stick recipe, no flower pot, no
composter (65%), no Nether/warped-forest generation — so a
landed row today is creative-only decoration. `--` held
until row + support predicate + support-pop-with-drop land,
with bone-meal growth, hoglin repulsion, and a survival
source as named system deferrals (owner Q1/Q2).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified, identical in 26.1 and 1.21.11 apart from ids:
block id 867 (26.1) / 865 (1.21.11), **1 state** (no
properties; 26.1 state 20958), hardness **0.0**, resistance
**0.0**, filterLight **0**, emitLight **0** (unlike brown
mushroom's 1 — do not clone the emission; warped forest
glow comes from shroomlight, not the fungus), transparent
true, boundingBox `empty` (no collision), material
`default` (no effective tool, no harvest gate), stack 64,
drops itself (dump drop item id 251 in 26.1), renewable.
Wiki infobox agrees and adds: tool any (instant mine,
0.05 s), **flammable No, does not catch fire from lava**,
**map colour 23 COLOR_CYAN** (rgb 76,127,153), note-block
instrument default harp, dedicated **`fungus` sound type**
(`block.fungus.*`, pitch 0.8 — distinct from grass and from
the nylium/wart types). Block tags: `enderman_holdable`
and **`hoglin_repellents`** — notably **not** `replaceable`,
not `replaceable_by_trees`, not in any mushroom tag. Model:
cross quads, untinted pre-coloured texture. Faithful
`warped_fungus.png` verified in both clones (f32 32×32, f64
64×64, single frame; the `.mcmeta` is only
`mipmap_strategy: strict_cutout`, no animation strip to
crop — unlike sculk/sea lantern). Item texture matches the
block form in current Java (they differed only in early
20w06a–20w09a snapshots), so one tile serves both; do not
budget a second item tile from stale guides.

### 1.2 Placement and support — a soil list, no light rule

Identical set to the crimson sibling. Warped fungi may be
placed **only** on: grass block, dirt, coarse dirt, podzol,
farmland, rooted dirt, moss block, **nylium (either
type)**, mycelium, soul soil, mud, and muddy mangrove
roots. Attempting placement on any other block fails
(refused, item not consumed). It requires a solid block
underneath and **pops off and drops itself** when support
is removed or replaced. There is **no light requirement in
either direction** — full skylight on dirt is legal, the
exact opposite of the mushroom rule and the single most
likely clone bug, since states 641/642 sit in the same
ground-plant range. Negative space worth pinning:
**netherrack is not a support** (the fungus grows on
nylium, not on the raw Nether floor), **soul sand is not**
(soul *soil* is — the same asymmetry as the basalt
generator), plain mangrove roots are not (muddy roots are),
pale moss is not listed `[verify]`, and no slab/stair top
qualifies. Farmland qualifies at any moisture. Every
support in the list already exists as a row (grass/dirt/
coarse/podzol, farmland 650–657, rooted dirt, moss block
817, nylium 880/881, mycelium 679, soul soil 827, mud 313,
muddy roots 310–312), so the predicate is landable today
with no new blocks. It can also go in a flower pot
(`potted_warped_fungus`, separate block, dump id 920 in
26.1; mining the pot drops pot and fungus separately) —
and the potted form **also repels hoglins**, which the pot
wave must not forget. No pot exists yet.

### 1.3 Bone meal — two distinct interactions

- **On the fungus:** if (and only if) it is planted on
  **warped nylium**, bone meal has a **40%** chance per use
  to grow a huge warped fungus, consuming the bone meal
  either way `[verify consumption on failed roll]`. On
  crimson nylium or any other support, bone meal does
  nothing (no consumption `[verify]`). This same-type
  substrate lock dates to 20w09a; earlier snapshots allowed
  any nylium — do not clone that.
- **On nylium:** bone meal sprouts Nether vegetation in the
  surrounding area (fungi, roots, sprouts, twisting vines
  on warped), biased toward the nylium's own type — this is
  the renewal loop for the fungus itself and belongs to the
  nylium analysis; exact weights/area `[verify decompiled]`,
  not guessed here. Warped fungus can appear from crimson
  nylium too, just less often (mirroring natural
  generation: common in warped forest, rare in crimson
  forest).

The huge fungus itself: warped stem trunk (thin column or
plus-shaped thick trunk), warped wart block + shroomlight
canopy, twisting vines growing up from the canopy/floor.
Growth may replace certain blocks including slabs and
torches. Exact placer geometry/heights `[verify]` against
Mojang data before implementing — the sapling tree shapes
in `zc-behavior/src/sapling.rs` are already approximate and
must not be cloned as fungus parity. Of the components,
warped wart block (828), shroomlight (829), and warped
planks (886) exist; **warped stem, hyphae, stripped
variants, and twisting vines do not**, so the structure
cannot be placed even if the placer existed.

### 1.4 Hoglin repulsion — the warped-only identity

All hoglins, regardless of age, avoid and run up to **7
blocks** away from warped fungus **placed on a block or in
a flower pot** (Java Edition; the tag is
`hoglin_repellents`). Negatives pinned: **held** warped
fungus does not repel, **warped fungus on a stick** does
not repel, and crimson fungus never repels (it breeds
hoglins instead — the pair's identities are mirror images
and must not be merged into one "fungus" behaviour). The
exact avoidance mechanics (pathfinding goal radius vs
flee trigger, line-of-sight, baby/adult parity beyond
"regardless of age") are `[verify decompiled]` when the
hoglin lands; the 7-block figure and placed-only condition
are the contract to record now. No hoglin exists (entities
are pig/zombie/villager) and there is no tag system, so
today this is a membership datum to land with the row, not
a behaviour.

### 1.5 Obtaining and consumers

- **Breaking:** instant, always drops itself, any tool or
  hand, no Fortune/Silk interaction. Support loss, piston
  push (push reaction Destroy), and fluid flow pop it
  **with** its drop — the loot-on-pop channel the ground-
  plant code mostly lacks (only dead bush pays a stick).
- **Generation:** warped forest (common) and crimson forest
  (rare), on nylium. No Nether dimension, biomes, or
  structures exist in terrain (5 overworld biomes, zero
  vegetation), so no survival source.
- **Loot/bartering negatives:** piglin bartering does
  **not** offer warped fungus in current Java (removed
  20w10a after a brief 20w07a window at ~4.59% for 1–2;
  stale guides claiming bartering renewal are pinned
  wrong). Unlike the crimson sibling there is no bastion
  chest entry to record `[verify]`. An enderman holding
  one drops it on death; no enderman exists.
- **Strider breeding/steering:** feeding warped fungus
  breeds striders (and speeds baby growth `[verify]`);
  crafting it with a fishing rod (rod diagonally above the
  fungus; Java requires an undamaged rod `[verify]` —
  damaged-rod crafting is Bedrock) gives warped fungus on
  a stick, which steers a saddled strider and wears down
  with use. No strider, saddle, fishing rod item, or
  shaped-recipe engine exists, so both the recipe and the
  consumer are deferrals; the recipe must not be faked as
  a shapeless 1+1 that also accepts damaged rods.
- **Compost:** 65% chance to raise composter level. No
  composter and no `compost_chance` field on `ItemDef`
  (shared gap with composter analysis).

## 2. Current ZaCraftntion behaviour

Absent entirely. What exists around the hole:

- **Cross-plant skeleton:** `sapling_def` (opacity 0,
  Cutout, `BlockShape::Cross`, no collision, hardness 0,
  `ToolTag::None`) and `plant_def(key, emission)` in
  `crates/zc-registry/src/builtin.rs`; ground plants and
  flowers/mushrooms occupy states 621–642 with props arms
  (flowers: map 7, grass sound, ignite 60/burn 100, push
  Destroy, not replaceable; mushrooms: map 26/28, grass
  sound, push Destroy, not replaceable, `random_tick`
  true). A fungus arm must be its own row (map **23**, 0/0
  flammability, `random_tick` **false**), not a third
  member of either arm and not a copy of the crimson arm
  (map 35). No `SoundGroup::Fungus` variant exists; grass
  is the interim approximation, labelled.
- **Placement gates are hard-coded per family** in
  `crates/zc-sim/src/interaction.rs::try_place`: saplings
  and ground plants (621–642) check
  `sapling_can_survive_on` (dirt family + muddy roots +
  mud — states 2/3/124/170/171/173/310/311/312/313),
  wheat checks farmland. That soil set is **wrong for
  fungus in both directions**: it excludes nylium, soul
  soil, mycelium, moss, farmland, and rooted dirt (all
  legal fungus supports), so naively extending
  `is_ground_plant` to a new state would refuse the
  fungus's primary habitat. No light gate exists in
  placement today, which accidentally matches fungus (and
  is a mushroom bug, not a fungus feature to preserve by
  cloning).
- **Support pop:** `step_ground_plant` in
  `crates/zc-behavior/src/lib.rs` pops plants whose support
  fails (sapling soil, sand for dry plants, any opaque
  block for mushrooms 641/642), delay-1 via the scheduled
  queue, and pays loot only for dead bush (stick). Fungus
  needs its own support predicate in that dispatch plus a
  self-drop on pop; the mushroom `opaque_below` clause
  must not be generalised to it (stone is not a fungus
  support). Delay-1 pop vs Minecraft's same-tick pop is
  the shared immediate-update-seam deviation, already
  recorded for plants generally.
- **Bone meal is inert:** `zc:bone_meal` is a material item
  (`crates/zc-items/src/lib.rs`) with a 9→block recipe;
  there is no use-on-block seam (`try_place` hard-codes
  only the lever toggle), so neither bone-meal interaction
  in §1.3 is expressible. This is the same seam doors,
  beds, furnace, composter, and moss spread wait on.
- **Substrate landed, identity absent:** crimson/warped
  nylium (880/881) are inert cubes whose own analysis
  already flags bone-meal vegetation sprouting as
  impossible while the fungus/roots/sprouts blocks do not
  exist, plus wrong drop/gate/map colour. Landing the
  fungus row unblocks naming it in that system but does
  not fix nylium.
- **No consumers:** no hoglin/strider/enderman, no fishing
  rod, no flower pot, no composter/`compost_chance`, no
  tag system for `hoglin_repellents`/`enderman_holdable`,
  no `instrument` field (harp unrecorded, shared), no
  Nether generation.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| State/item/tile | 1 state, stack-64 self-drop, cross model | absent | XS row + item + Faithful tile |
| Hardness/blast/tool | 0/0, any tool, instant | skeleton matches (`sapling_def`) | none once row lands |
| Emission/opacity | 0 / filterLight 0 | skeleton matches | do not clone brown mushroom's 1 |
| Map colour | 23 COLOR_CYAN | no row (flower arm 7, crimson arm 35) | own props arm |
| Flammability | 0/0, no lava catch | flower arm is 60/100 | own props arm |
| Sound | dedicated `fungus` | no variant; grass interim | labelled approximation |
| Tags | `enderman_holdable`, `hoglin_repellents`; not replaceable | no tag system | record membership with row; pin replaceable false |
| Support set | 12-soil list incl. both nylium, soul soil | `sapling_can_survive_on` excludes most | new predicate, placement + pop |
| Light rule | none | none in placement (accidental match) | pin negative vs mushroom clone |
| Support pop | same-tick, drops itself | delay-1, lootless but dead bush | loot-on-pop; seam deviation |
| Random tick | none (no spread) | mushroom arm sets `random_tick` | keep false; pin |
| Bone meal on fungus | 40% huge growth, warped nylium only | bone meal inert, no use seam | shared seam + placer |
| Huge fungus | stem/wart/shroomlight/twisting-vines structure | wart+shroomlight only; no stem/vines | component rows + placer `[verify]` |
| Bone meal on nylium | sprouts fungi/roots/sprouts/vines | absent (nylium inert) | nylium system, weights `[verify]` |
| Hoglin repulsion | placed/potted only, flee to 7 blocks (Java) | no hoglin, no tags | membership datum now; AI deferral |
| Strider breed/steer | feed to breed; fungus-on-stick steers | no strider/rod/saddle | entity + item deferral |
| On-a-stick recipe | fishing rod diagonal above fungus | no rod item, no shaped crafting | deferral; do not fake shapeless |
| Compost | 65% | no composter/field | shared deferral |
| Flower pot | potted form, drops both, still repels | no pot | deferral |
| Survival source | warped/crimson forest; no bartering | none; creative-only | Nether deferral; bartering negative pinned |

## 4. Plan (dependency order)

1. **XS row (landable now, creative-fed):** append 1 state
   via `sapling_def("zc:warped_fungus")` (emission 0 — not
   `plant_def(…, 1)`), block item, Faithful tile copied to
   both packs + `pack.toml`/tile-table entries. Own props
   arm: blast 0, map **23**, push Destroy, spawn_surface
   false, replaceable false, flammability left 0/0,
   `random_tick` false. Record `hoglin_repellents` +
   `enderman_holdable` membership wherever the first tag
   datum lands (explicit set, not a name substring — the
   copper-arm lesson). Pin tests: hardness/blast 0, map
   23, not replaceable, self-drop key resolves. Land with
   the crimson sibling as a descriptor pair (one predicate,
   two pairings, maps 35/23) rather than a later clone —
   owner Q3 in `crimson_fungus.md`, same question here.
2. **Support predicate + placement/pop:** add
   `fungus_can_survive_on` in the registry (grass, dirt,
   coarse dirt, podzol, farmland any moisture, rooted
   dirt, moss block, crimson+warped nylium, mycelium,
   soul soil, mud, muddy roots — by state id, farmland by
   `farmland_moisture().is_some()`), wire into `try_place`
   (refuse unsupported, item kept) and `step_ground_plant`
   dispatch (pop **with self-drop**). Do not extend
   `is_ground_plant`'s 621–642 range to cover it; name the
   fungus states explicitly so the sapling-soil gate never
   applies. Acceptance: plants on warped nylium and soul
   soil at full skylight; refused on netherrack, soul
   sand, stone, plain mangrove roots; support removal
   drops the item.
3. **Use-on-block seam + bone meal (shared system):**
   held-item dispatch with sneak-bypass; bone meal on
   fungus checks support == warped nylium exactly, 40%
   seeded roll, consumption rules `[verify]`. Until the
   placer exists this must refuse/no-op honestly, not fake
   growth.
4. **Huge-fungus components + placer:** warped stem/hyphae
   (+ stripped) axis family and twisting vines rows first,
   then the placer from Mojang data `[verify]` geometry,
   replaceable-block set (slabs/torches), and failure
   behaviour when obstructed. Seeded acceptance tests on
   trunk/canopy composition, not eyeballing.
5. **Nylium sprouting:** bone meal on nylium vegetation
   table (fungus/roots/sprouts/twisting vines, type bias)
   with the nylium wave; roots/sprouts rows are
   prerequisites.
6. **Consumers/generation (deferrals):** hoglin avoidance
   AI consuming the recorded repellent set (placed/potted
   only, 7 blocks, held/stick negatives pinned), strider
   breeding + fungus-on-a-stick (fishing rod item, shaped
   recipe, saddle steering), flower pot (potted form keeps
   repelling), composter 65% (`compost_chance` field),
   `SoundGroup::Fungus`, `instrument` field, warped/crimson
   forest generation with the Nether.

## 5. Owner questions

- Q1: land the creative-fed row + support predicate now
  (steps 1–2, ideally paired with crimson), or hold until
  bone-meal growth can land with it? Recommendation: land
  now — the support predicate is testable today and
  nylium's sprouting plan needs the block to exist; label
  creative-only honestly.
- Q2: `--` criteria — recommended after steps 1–2 plus
  pop-with-drop pins, with growth/repulsion/strider/
  generation as named deferrals; or held until huge-fungus
  growth and hoglin repulsion work end-to-end (the identity
  argument, stronger here than for crimson because
  repulsion is a placed-block behaviour, not just a
  consumer)?
- Q3: pair landing with crimson fungus in one wave
  (recommended; shared predicate, mirrored identities), or
  strict one-block waves?
