# Wither Rose — deep analysis

Block: `minecraft:wither_rose` (Java, small flower since 1.14).
ZaCraftntion: **already registered** in the wave-22 flower
family — state **639**, tile **177**, 1 item — and the static
row is correct, but its identity is entirely absent: it is the
only flower that **hurts you**, and the only one whose survival
source is a boss kill. No status-effect system, no entity-contact
seam, no wither, no black dye, no stew, no bees.
Allocation needed, counts only: **0 new states / 0 new items /
0 new tiles** for the block itself (`potted_wither_rose` is a
separate BLOCK-LIST entry, dump block 436; `black_dye` is a
consumer item, counted in the plan). Faithful tile verified
present in both local clones **and** both bundled packs
(`wither_rose.png`, f32 32×32 RGBA, f64 64×64 palette;
`.png.mcmeta` is mipmap-only `strict_cutout` — single frame,
not an animated strip, no cropping needed).

## 1. Minecraft spec (Java, Wiki semantics)

- **Identity**: a black rose that inflicts the **Wither**
  status effect on contact, spawned where the wither boss
  kills a mob. Consumer value: black dye source and the
  Wither suspicious-stew flower. Renewable only through
  wither kills (plus bone-meal flower spread, see below) —
  it never generates naturally in terrain.
- **1 state**: no block properties (no facing, age, or
  `waterlogged` — dump-verified identical in 26.1 block 170 /
  state 2334 and 1.21.11 block 169 / state 2133, `states: []`,
  `boundingBox: "empty"`, `filterLight` 0, `emitLight` 0,
  stack 64, item id 244/243). Tags `#flowers` +
  `#small_flowers` (block and item) `[verify]` against dump.
  Cross model, transparent, no collision.
- **Static row**: hardness **0**, blast resistance **0**,
  any tool / by hand, breaks effectively instantly,
  flammable JE ignite 60 / burn 100, does not catch fire
  from lava, push reaction **Destroy**.
- **Contact damage (the identity)**: any entity whose
  bounding box intersects the rose's cell receives
  **Wither I for 2 seconds (40 ticks)**, refreshed while
  standing in it. Wither drains 1 HP per 40 ticks at level I
  and can kill (unlike poison). Immune: the wither itself and
  undead mobs (wither skeletons, zombies, skeletons — undead
  are immune to the Wither effect generally); the wither
  skeleton is the notable case because it farms alongside
  the boss `[verify exact immunity set]`. This applies to
  the player, passive mobs, bees, and item-adjacent entities
  alike — it is a placed-block hazard, not a mob attack.
- **Drops**: itself, always, with any item or by hand
  (dump `drops: [244]`). Shears/Silk/Fortune irrelevant.
  Also drops itself when washed away, piston-popped, or
  support-popped; lava destroys it with no drop. Explosion
  drop decay `[verify]`.
- **Support** (plantable on): the small-flower dirt set —
  grass block, dirt, coarse dirt, rooted dirt, farmland,
  podzol, mycelium, moss block, mud, muddy mangrove roots —
  **plus the Nether substrates**: netherrack, soul sand,
  soul soil, crimson nylium, warped nylium `[verify full
  list]`. The Nether extension is the clone trap: copying
  allium/poppy support verbatim refuses exactly the ground
  a wither fight happens on. Not `#replaceable`.
- **Map colour**: **7 PLANT** — not black; the black head is
  the clone trap. **Note-block instrument**: harp (default).
  **Sound**: generic `grass` sound type.
- **Survival source**: when the wither boss kills a mob
  (not undead, not another wither `[verify]`), a wither rose
  is placed at the death position if the cell is replaceable
  (air, grass, flowers, etc. `[verify predicate]`); if the
  cell is occupied by a non-replaceable block, the rose
  drops as an item instead `[verify]`. No terrain
  generation, no chest loot, no trader. Bone meal on a grass
  block in a flower-forest/meadow flower gradient **can**
  produce wither roses as part of the small-flower spread
  pool `[verify — editions/versions differ; do not assume]`,
  which would make it farmable without the boss.
- **Consumers**:
  - **Black dye**: 1 wither rose → 1 black dye (shapeless,
    inventory-legal). One of only two renewable black-dye
    sources (ink sac is the other).
  - **Suspicious stew**: bowl + brown mushroom + red
    mushroom + wither rose → stew granting **Wither for
    7 seconds** — the only harmful stew.
  - **Composter**: 65% layer chance (small-flower tier).
  - **Bees**: a valid bee flower (pollination, breeding,
    leading) — but the bee takes Wither damage while
    pollinating it, a real if minor cost `[verify]`.
  - **Flower pot**: `potted_wither_rose` (separate entry);
    potted form does **not** inflict Wither.
  - Endermen cannot pick it up (not in `#enderman_holdable`)
    `[verify]`.

## 2. Current ZaCraftntion behaviour

- **Row landed and correct**: `sapling_def("zc:wither_rose")`
  at state 639 (`crates/zc-registry/src/builtin.rs:2793`) —
  Cross shape, Cutout, opacity 0, emission 0, no collision,
  hardness 0. Props arm shared with the other 14 small
  flowers (`builtin.rs:3486`): blast 0, map 7 PLANT, Grass
  sound, ignite 60 / burn 100, push Destroy,
  `spawn_surface = false`, `replaceable = false`. All of
  that matches Minecraft. Default drop = itself, correct.
- **Item + tile landed**: `block_item("zc:wither_rose",
  builtin::WITHER_ROSE)` (`crates/zc-items/src/lib.rs:400`),
  tile 177 (`crates/zc-meshing/src/tiles.rs:369,1278`),
  present in both bundled Faithful packs. Cross meshing is
  the correct model class — no stretched-box fake here.
- **Support gate too narrow**: placement and pop both use
  `sapling_can_survive_on` (dirt family + muddy roots + mud,
  `builtin.rs:1648`) via `is_ground_plant` (621–642,
  `builtin.rs:3193`). Farmland, mycelium, moss block,
  rooted dirt, and every Nether substrate (netherrack, soul
  sand/soil, both nylium — all landed as rows) refuse the
  rose today. Shared with the whole flower family, but the
  Nether half is wither-rose-specific.
- **Support pop is lootless**: `step_ground_plant`
  (`crates/zc-behavior/src/lib.rs:815`) pops to air after a
  delay-1 schedule and only dead bush (623) pays a drop.
  Mining pays the rose; support loss, piston pop, and wash
  pay nothing. Minecraft pays itself in all three.
- **No contact identity at all**: `grep -ri wither crates/`
  finds only the rose row itself. There is no status-effect
  system (no effect type, duration, amplifier, HUD, save
  field), no entity-standing/contact seam (behaviour cannot
  see entities — the shared seam pressure plates, big
  dripleaf, sculk shrieker, magma, and honey all wait on),
  and no per-tick entity-in-cell query. Standing in a wither
  rose today is standing in a poppy.
- **No source**: no wither boss (`EntityKind` is
  pig/zombie/villager/item-drop/falling-block), no
  death→block-placement seam, no bone-meal use-on-block, no
  flower-gradient generation (terrain has zero vegetation).
  Creative-inventory only.
- **No consumers**: no `black_dye` item (only yellow/red dye
  exist, `zc-items/src/lib.rs:417`), no suspicious stew or
  food/effect chain, no composter or `compost_chance` field
  on items (the leaves-descriptor `compost` field is
  leaves-only), no bees, no flower pot, no general
  `is_flower` identity field (only the leaves descriptor's
  `is_flower` for cherry/flowering azalea).

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Static row (0/0, map 7, 60/100, Destroy) | as spec | exact | — |
| Model / tile / item | cross, Faithful | cross, tile 177, item | — |
| Contact Wither I, 40 ticks, refresh | identity | absent; harmless | **identity** |
| Status-effect system | Wither drains to death | none exists | **identity** |
| Entity-contact seam | per-tick cell query | behaviour blind to entities | **identity** |
| Support set | dirt set + farmland + Nether substrates | dirt family + mud only | medium |
| Pop/wash/piston loot | drops itself | lootless pop | medium |
| Wither-kill spawning | rose at death cell | no wither, no seam | source |
| Black dye recipe | 1 rose → 1 dye | no black dye item | consumer |
| Suspicious stew | Wither 7 s | no stew/food/effects | consumer |
| Compost 65% / bees / pot | yes | none | consumer |
| Bone-meal spread pool | `[verify]` | bone meal inert | source |

## 4. Dependency-ordered plan

1. **XS data pass (now)**: widen the flower support
   predicate to the dirt-tag set + farmland, with a
   wither-rose extension arm for netherrack/soul
   sand/soul soil/nylium (explicit state set, never a name
   substring); pin tests (rose survives on soul sand and
   farmland, pops on stone, pop pays itself). Fix
   pop-loot for the whole ground-plant family in the same
   pass — schema drop, not dead-bush-only.
2. **Black dye (now)**: `zc:black_dye` material item +
   shapeless 1→1 recipe (inventory-legal, both sides
   exist once the item lands); pin the one-way negative.
   Dyeing consumers (wool/glass/terracotta) stay deferred.
3. **Status-effect core**: effect type + duration +
   amplifier on player and mobs, tick drain for Wither
   (1 HP / 40 ticks at I, can kill), HUD/save fields.
   Shared with stew, beacon, potions, warden Darkness —
   wither rose is its cheapest proving customer because
   the producer is a static block, not a mob or GUI.
4. **Entity-contact seam**: per-tick entity-in-cell query
   at composition root (behaviour stays entity-blind);
   rose arm applies Wither I/40t with the immunity set
   (wither + undead) as explicit data. Same seam then
   serves magma hot-floor, honey/soul-sand slowdown,
   pressure plates, dripleaf tilt, shrieker step-on.
5. **Wither boss + death placement**: wither entity,
   kill attribution, rose placement at death cell with
   replaceable predicate + item-drop fallback. Until then
   the rose stays creative-fed, labelled, not faked.
6. **Consumers**: suspicious stew (needs food + effect
   core from step 3), composter 65% (needs composter +
   item `compost_chance`), bees/pollination, flower pot
   pair, bone-meal flower spread (verify pool membership
   first).

## 5. `--` recommendation and owner questions

Hold `--` until contact Wither + support set + pop loot +
black dye land end-to-end; wither-boss source, stew, bees,
and compost as named deferrals (or hold for full parity —
owner call, since the source is a boss fight, not a biome).

Owner questions:
- Does the status-effect core jump the queue ahead of
  other system waves? Wither rose + stew + beacon +
  Darkness all block on it, and the rose is the simplest
  producer to prove it with.
- Interim honesty: the rose is currently a harmless black
  poppy. Label it as such in reports until step 4 lands,
  or pull the contact seam forward?
- Bone-meal spread: verify whether wither rose is in the
  Java flower-gradient pool before designing the farm —
  if yes, it is renewable without the wither and the
  source argument for `--` weakens.
