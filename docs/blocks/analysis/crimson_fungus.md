# crimson_fungus — deep analysis and exact-parity plan

Block: `minecraft:crimson_fungus` → ZaCraftntion
`zc:crimson_fungus`. **Absent entirely** at HEAD `f2f5413`
(registry 889 states 0–888, tiles 434/1024; `grep -ri fungus
crates/` is empty — no state, item, tile, or behaviour; the
BLOCK-LIST entry is unmarked). Counts only, no ids claimed:
allocation is **1 state / 1 item / 1 tile**. Sources:
PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps
(blocks read directly), Minecraft Wiki `Crimson_Fungus`
(placement set, bone-meal rules, map colour, compost, sound,
tags; page crawled 2026-12-26). Conflict order:
official > structured dump > Wiki. The dump carries no
behaviour, map colour, sound, or tag data, so those are
Wiki-sourced. Sibling analyses: `crimson_nylium.md` (the
support/growth substrate, state 880), `brown_mushroom.md`
(the overworld mushroom this must **not** be cloned from),
`shroomlight.md` / `nether_wart_block.md` (huge-fungus canopy
components, already landed).

## 0. Verdict in one paragraph

Crimson fungus is a one-state cross plant whose identity is
being the **seed of the huge crimson fungus** and the
**hoglin breeding item** — neither consumer exists. The static
row is trivial and the cross-plant skeleton already exists
(`sapling_def`/`plant_def`, states 621–642), so landing the
row is XS; but three clone traps wait in that skeleton.
**(1) It is not a mushroom:** no light rule at all (brown/red
mushrooms need light ≤12 + no sky off override supports;
fungi plant at any light), no random-tick spread (mushrooms
spread at 4%; fungi never self-spread — renewal is bone meal
on nylium), and its support set is a fixed soil list, not
the mushrooms' full-top-surface geometry predicate.
**(2) It is not a flower:** flammability is **0/0** (the
flower props arm carries ignite 60 / burn 100), map colour
is **35 NETHER** (not plant green 7, not dye red 28), sound
is the dedicated `fungus` type (not grass), and it is not
`#replaceable`. **(3) Growth is substrate-locked:** bone
meal grows it huge only on **crimson** nylium specifically
(40% per use) — warped nylium, soul soil, and every other
legal support refuse, a same-type check with no precedent in
the sapling/mushroom code. Everything downstream is absent:
no bone-meal use seam (the item is inert material), no huge-
fungus placer, no crimson stem/hyphae or weeping vines for
the canopy/trunk, no hoglin to breed, no flower pot, no
composter (65%), no Nether/crimson-forest generation or
bastion loot — so a landed row today is creative-only
decoration. `--` held until row + support predicate +
support-pop-with-drop land, with bone-meal growth and a
survival source as named system deferrals (owner Q1/Q2).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified, identical in 26.1 and 1.21.11 apart from ids:
block id 876 (26.1) / 874 (1.21.11), **1 state** (no
properties; 26.1 state 20975), hardness **0.0**, resistance
**0.0**, filterLight **0**, emitLight **0** (unlike brown
mushroom's 1 — do not clone the emission), transparent true,
boundingBox `empty` (no collision), material `default` (no
effective tool, no harvest gate), stack 64, drops itself,
renewable. Wiki infobox agrees and adds: tool any (instant
mine, 0.05 s), **flammable No, does not catch fire from
lava**, **map colour 35 NETHER** (rgb 112,2,0 — the
netherrack colour, not crimson nylium's dedicated 52 and
not dye red 28), note-block instrument default harp,
dedicated **`fungus` sound type** (`block.fungus.*`, pitch
0.8 — distinct from grass and from the nylium/wart types).
Block tags: `enderman_holdable` only — notably **not**
`replaceable`, not `replaceable_by_trees`, not in any
mushroom tag. Model: cross quads, untinted pre-coloured
texture. Faithful `crimson_fungus.png` verified in both
clones (f32 32×32, f64 64×64, single frame; the `.mcmeta`
is only `mipmap_strategy: strict_cutout`, no animation
strip to crop — unlike sculk/sea lantern). The warped
sibling differs only in texture/map colour/support pairing
and item-vs-block texture; crimson uses one texture for
both forms.

### 1.2 Placement and support — a soil list, no light rule

Crimson fungi may be placed **only** on: grass block, dirt,
coarse dirt, podzol, farmland, rooted dirt, moss block,
**nylium (either type)**, mycelium, soul soil, mud, and
muddy mangrove roots. Attempting placement on any other
block fails (refused, item not consumed). It requires a
solid block underneath and **pops off and drops itself**
when support is removed or replaced. There is **no light
requirement in either direction** — full skylight on dirt
is legal, which is the exact opposite of the mushroom rule
and the single most likely clone bug, since states 641/642
sit in the same ground-plant range. Negative space worth
pinning: **netherrack is not a support** (the fungus grows
on nylium, not on the raw Nether floor), **soul sand is
not** (soul *soil* is — the same asymmetry as the basalt
generator), plain mangrove roots are not (muddy roots are),
pale moss is not listed `[verify]`, and no slab/stair top
qualifies. Farmland qualifies at any moisture. Every
support in the list already exists as a row (grass/dirt/
coarse/podzol, farmland 650–657, rooted dirt, moss block
817, nylium 880/881, mycelium 679, soul soil 827, mud 313,
muddy roots 310–312), so the predicate is landable today
with no new blocks. It can also go in a flower pot
(`potted_crimson_fungus`, separate block; mining the pot
drops pot and fungus separately) — no pot exists yet.

### 1.3 Bone meal — two distinct interactions

- **On the fungus:** if (and only if) it is planted on
  **crimson nylium**, bone meal has a **40%** chance per
  use to grow a huge crimson fungus, consuming the bone
  meal either way `[verify consumption on failed roll]`.
  On warped nylium or any other support, bone meal does
  nothing (no consumption `[verify]`). This same-type
  substrate lock dates to 20w09a; earlier snapshots allowed
  any nylium — do not clone that.
- **On nylium:** bone meal sprouts Nether vegetation in
  the surrounding area (fungi, roots, sprouts), biased
  toward the nylium's own type — this is the renewal loop
  for the fungus itself and belongs to the nylium analysis;
  exact weights/area `[verify decompiled]`, not guessed
  here. Crimson fungus can appear from warped nylium too,
  just less often (mirroring natural generation: common in
  crimson forest, rare in warped forest).

The huge fungus itself: crimson stem trunk (thin column or
plus-shaped thick trunk), nether wart block + shroomlight
canopy, weeping vines hanging from the canopy. Growth may
replace certain blocks including slabs and torches.
Exact placer geometry/heights `[verify]` against Mojang
data before implementing — the sapling tree shapes in
`zc-behavior/src/sapling.rs` are already approximate and
must not be cloned as fungus parity. Of the components,
nether wart block (695), shroomlight (829), and crimson
planks (885) exist; **crimson stem, hyphae, stripped
variants, and weeping vines do not**, so the structure
cannot be placed even if the placer existed.

### 1.4 Obtaining and consumers

- **Breaking:** instant, always drops itself, any tool or
  hand, no Fortune/Silk interaction. Support loss, piston
  push (push reaction Destroy), and fluid flow pop it
  **with** its drop — the loot-on-pop channel the ground-
  plant code mostly lacks (only dead bush pays a stick).
- **Generation:** crimson forest (common) and warped
  forest (rare), on nylium. No Nether dimension, biomes,
  or structures exist in terrain (5 overworld biomes, zero
  vegetation), so no survival source.
- **Loot:** bastion remnant hoglin-stable chest, 2–7 at
  22.8%. No structures/loot tables exist. Piglin bartering
  explicitly does **not** offer it (removed in 20w09a;
  early-snapshot guides claiming ~9.17% are stale — pinned
  negative). An enderman holding one drops it on death; no
  enderman exists.
- **Hoglin breeding:** feeding crimson fungus breeds
  hoglins and prevents despawn, but does not stop them
  attacking. No hoglin (entities are pig/zombie/villager),
  no breeding system. Negative: it does **not** repel
  hoglins (that is warped fungus, placed) and does not
  craft a fungus-on-a-stick (also warped) or mushroom stew
  (overworld mushrooms only).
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
  true). A fungus arm must be its own row (map 35, 0/0
  flammability, `random_tick` **false**), not a third
  member of either arm. No `SoundGroup::Fungus` variant
  exists; grass is the interim approximation, labelled.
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
  already flags "bone-meal vegetation sprouting cannot
  happen (crimson fungus/roots/nether sprouts blocks do
  not exist)" and wrong drop/gate/map colour. Landing the
  fungus row unblocks naming it in that system but does
  not fix nylium.
- **No consumers:** no hoglin/enderman, no flower pot, no
  composter/`compost_chance`, no `instrument` field
  (harp unrecorded, shared), no Nether generation.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| State/item/tile | 1 state, stack-64 self-drop, cross model | absent | XS row + item + Faithful tile |
| Hardness/blast/tool | 0/0, any tool, instant | skeleton matches (`sapling_def`) | none once row lands |
| Emission/opacity | 0 / filterLight 0 | skeleton matches | do not clone brown mushroom's 1 |
| Map colour | 35 NETHER | no row (flower arm would give 7) | own props arm |
| Flammability | 0/0, no lava catch | flower arm is 60/100 | own props arm |
| Sound | dedicated `fungus` | no variant; grass interim | labelled approximation |
| Replaceable | no; `enderman_holdable` only | flowers/mushrooms already false | pin in arm + test |
| Support set | 12-soil list incl. both nylium, soul soil | `sapling_can_survive_on` excludes most | new predicate, placement + pop |
| Light rule | none | none in placement (accidental match) | pin negative vs mushroom clone |
| Support pop | same-tick, drops itself | delay-1, lootless but dead bush | loot-on-pop; seam deviation |
| Random tick | none (no spread) | mushroom arm sets `random_tick` | keep false; pin |
| Bone meal on fungus | 40% huge growth, crimson nylium only | bone meal inert, no use seam | shared seam + placer |
| Huge fungus | stem/wart/shroomlight/vines structure | wart+shroomlight only; no stem/vines | component rows + placer `[verify]` |
| Bone meal on nylium | sprouts fungi/roots/sprouts | absent (nylium inert) | nylium system, weights `[verify]` |
| Hoglin breeding | breed + no-despawn, still hostile | no hoglin/breeding | entity system deferral |
| Compost | 65% | no composter/field | shared deferral |
| Flower pot | potted form, drops both | no pot | deferral |
| Survival source | crimson/warped forest, bastion loot | none; creative-only | Nether/structures deferral |

## 4. Plan (dependency order)

1. **XS row (landable now, creative-fed):** append 1 state
   via `sapling_def("zc:crimson_fungus")` (emission 0 —
   not `plant_def(…, 1)`), block item, Faithful tile copied
   to both packs + `pack.toml`/tile-table entries. Own
   props arm: blast 0, map **35**, push Destroy,
   spawn_surface false, replaceable false, flammability
   left 0/0, `random_tick` false. Pin tests: hardness/
   blast 0, map 35, not replaceable, self-drop key
   resolves. Warped sibling should land in the same wave
   as a descriptor pair (same machine, warped-nylium
   pairing, own map colour `[verify]`) rather than a
   later clone — owner Q3.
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
   applies. Acceptance: plants on crimson nylium and soul
   soil at full skylight; refused on netherrack, soul
   sand, stone, plain mangrove roots; support removal
   drops the item.
3. **Use-on-block seam + bone meal (shared system):**
   held-item dispatch with sneak-bypass; bone meal on
   fungus checks support == crimson nylium exactly, 40%
   seeded roll, consumption rules `[verify]`. Until the
   placer exists this must refuse/no-op honestly, not fake
   growth.
4. **Huge-fungus components + placer:** crimson stem/
   hyphae (+ stripped) axis family and weeping vines rows
   first, then the placer from Mojang data `[verify]`
   geometry, replaceable-block set (slabs/torches), and
   failure behaviour when obstructed. Seeded acceptance
   tests on trunk/canopy composition, not eyeballing.
5. **Nylium sprouting:** bone meal on nylium vegetation
   table (fungus/roots/sprouts, type bias) with the nylium
   wave; roots/sprouts rows are prerequisites.
6. **Consumers/generation (deferrals):** hoglin breeding,
   flower pot, composter 65% (`compost_chance` field),
   `SoundGroup::Fungus`, `instrument` field, crimson/
   warped forest generation + bastion loot with the Nether.

## 5. Owner questions

- Q1: land the creative-fed row + support predicate now
  (steps 1–2), or hold until bone-meal growth can land
  with it? Recommendation: land now — the support
  predicate is testable today and nylium's sprouting plan
  needs the block to exist; label creative-only honestly.
- Q2: `--` criteria — recommended after steps 1–2 plus
  pop-with-drop pins, with growth/hoglin/generation as
  named deferrals; or held until huge-fungus growth works
  end-to-end (the identity argument)?
- Q3: land warped fungus in the same wave as a pair
  (recommended; one predicate, two pairings), or keep
  strict one-block waves?
