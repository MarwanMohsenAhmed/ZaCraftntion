# Cactus Flower — deep analysis

Block: `minecraft:cactus_flower` (Java, added 1.21.5
"Spring to Life"). ZaCraftntion: **absent entirely** — no
registry state, item, tile, or recipe (`grep` over
`crates/` finds only `zc:cactus`, state 873). Allocation
needed, counts only: **1 new state / 1 new item / 1 new
tile** for the block itself, plus **1 consumer item**
(`zc:pink_dye`, counted in the plan). There is **no**
`potted_cactus_flower` in Minecraft — it cannot be placed
in a flower pot, so no second BLOCK-LIST entry follows
from it. Faithful tile verified present in both local
packs (`cactus_flower.png`, f32 32×32, f64 64×64, palette
PNG; `.png.mcmeta` in both packs is `strict_cutout`
mipmap strategy only — single frame, not an animated
strip, no cropping needed), but not yet bundled into
either pack's `tiles/` or `pack.toml`.

Dump-verified identical in 26.1 (block 280, item 342,
state 6945) and 1.21.11 (block 279, item 341, state
6744): 1 state, hardness 0, resistance 0, stack 64,
transparent, `emitLight` 0, `filterLight` 0,
`boundingBox: empty`, drops itself.

## 1. Minecraft spec (Java, Wiki semantics)

- **Identity**: the pink flower that caps a finished
  cactus. Its value is split: a renewable **pink dye**
  source for desert/badlands bases, a full bee flower,
  and a decoration placeable on almost any solid top.
  The placed row is trivial; the identity is the
  **growth event** that creates it — a cactus that
  flowers stops growing.
- **1 state**: no block properties (no facing, age, or
  `waterlogged`). Cross-style flower model, transparent,
  no collision, emission 0, stack 64. Exact outline box
  `[verify Mojang model]` — do not assume the standard
  small-flower box. Tags `#flowers` + `#small_flowers`
  `[verify]` against dump.
- **Static row**: hardness **0**, blast resistance **0**,
  breaks instantly by hand or any item. Flammability
  `[verify]` — do not clone the small-flower 60/100 arm
  without checking; a flower on a cactus in a desert is
  exactly where a wrong flammability row would show.
- **Map colour**: **20 COLOR_PINK** — this is the
  anti-clone trap. Every landed small flower is map 7
  PLANT; cactus flower is one of the exceptions and
  shows pink on maps. **Note-block instrument**: default
  (harp) `[verify]`. **Sound**: generic `grass` type
  `[verify]`.
- **Drops**: itself, always, mined by hand or any item.
  Shears/Silk Touch/Fortune are irrelevant — no
  shears-only or silk-only branch exists to clone. When
  the supporting block is removed it uproots and drops
  itself as an item. Washed away by water / popped by
  piston: drops itself `[verify]`; broken by lava:
  nothing `[verify]`. Explosion drop decay `[verify]`.
- **Placement — NOT the small-flower rule**: placeable
  on **cactus blocks, farmland, or any block providing
  center support at its top** (full cubes, but also
  narrow supports such as end rods, lightning rods,
  anvils). This is the sturdy-face/center-support
  predicate, not the dirt-tag set: stone, sand, and
  planks all support it, which no landed flower allows.
  Cloning `sapling_can_survive_on` would be wrong in
  both directions. Not `#replaceable` `[verify]`.
  **Cannot be placed in a flower pot** (Wiki flags this
  as a bug, but it is current behaviour — pin the
  negative, do not invent a potted form).
- **Natural generation**: desert and badlands (incl.
  eroded/wooded) on top of generated cacti;
  **naturally generated cacti have a 25% chance** to
  carry a flower on top.
- **Growth (the identity)**: when a cactus would grow,
  the flower may grow instead — cactus **1–2 blocks
  high: 10%** chance to flower instead of growing
  taller; cactus **3 blocks high: 25%**. The flower
  only grows if the **four horizontally adjacent blocks
  at the flower's cell are air**. A cactus with a
  flower on top **can no longer grow** — the flower is
  a growth cap, and harvesting it re-enables growth
  `[verify]` exact age reset on harvest. (Wiki's
  optimal automatic-farm harvest interval, 34 min
  6.45 s, falls out of the cactus age cycle; pin the
  underlying age probabilities, not the interval.)
- **Bone meal: nothing.** No duplication, no forced
  flowering — neither the Bedrock/tall-flower direct
  duplication nor a cactus-growth boost. Renewal is
  only the growth event above plus generation.
- **Pink dye**: 1 cactus flower → **1 pink dye**,
  shapeless, inventory-grid legal `[verify]` in dump.
  Not 2 (tall-flower yield trap), and the only
  flower-route pink dye that does not need red + white
  mixing.
- **Composting**: **30%** chance to raise compost level
  by 1 (stack average ≈2.74 bone meal) — **not** the
  65% small-flower row. Second anti-clone trap after
  map colour.
- **Bees (full flower)**: bees pollinate it (+1 honey
  level on return), the item leads/breeds/grows bees
  (follow within 6 blocks holding it). Note the
  emergent hazard: bees pollinating a flower still on
  its cactus can take cactus damage and die — that
  falls out of cactus contact damage, not flower data.
- **Negatives pinned**: no suspicious-stew effect
  `[verify]` (it is not in the stew flower list — do
  not assign it a status effect by analogy); no flower
  pot form; no bone-meal interaction. Wandering-trader
  trade and enderman pickup `[verify]` before adding
  either row.

## 2. Current ZaCraftntion behaviour

- **Absent**: no `zc:cactus_flower` state, item, tile,
  props arm, or recipe. `zc:pink_dye` also does not
  exist (only `zc:yellow_dye` / `zc:red_dye` landed,
  from dandelion/poppy in `crates/zc-items`).
- **The host cactus cannot produce it**: `zc:cactus`
  (state 873, `opaque_cube`, hardness 0.4, blast 0.4,
  map 19, Grass sound) is a **single state** — Minecraft
  cactus has `age` 0–15 (16 states, dump-verified).
  There is no cactus growth arm in `zc-behavior` (no
  `random_tick` on the row, no height scan), no contact
  damage, no sand-only support/pop rule, and the model
  is a full opaque cube where Minecraft's is inset.
  So even with the flower row landed, nothing in the
  world can ever create one except creative placement.
- **Flower machinery would mis-handle it if cloned**:
  - `is_ground_plant` is a hard-coded id range
    (621–642) in `crates/zc-registry/src/builtin.rs`;
    a newly appended flower state falls outside it, so
    placement gating (`zc-sim` interaction) and
    support-pop (`step_ground_plant` in `zc-behavior`)
    would silently not apply.
  - `sapling_can_survive_on` is the dirt-family subset
    (dirt/grass/coarse/podzol/muddy roots/mud) — wrong
    predicate for center-support placement (stone/sand/
    cactus/farmland must support; the dirt set is a
    subset of "solid top", not the rule).
  - `step_ground_plant` pops to air and drops **nothing**
    (only dead bush, state 623, drops a stick) where
    Minecraft drops the flower itself — family-wide gap
    already recorded for allium.
  - The shared small-flower props arm sets map 7,
    ignite 60 / burn 100 — map 7 is wrong here (20),
    flammability unverified.
- **Absent consumers/systems**: no pink dye item/recipe,
  no composter (30% row vacuous), no bees/pollination,
  no desert/badlands cactus generation in `zc-terrain`
  (no badlands biome; cactus feature itself absent
  `[verify]`), no sturdy-face/center-support predicate
  anywhere, no flower pot (correctly — none needed for
  this block).

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States/item/tile | 1 / stack 64 / cross | absent | 1 state / 1 item / 1 tile |
| Hardness/blast/tool | 0 / 0 / instant, any | absent | row only |
| Map colour | **20 COLOR_PINK** | flower arm would give 7 | anti-clone pin |
| Drops | self always; uproot drops self | absent; family pop drops nothing | pop loot fix |
| Placement | cactus / farmland / center support | dirt-tag predicate only | sturdy-face predicate absent |
| Generation | desert/badlands, 25% of cacti flowered | no cactus feature/badlands | worldgen absent |
| Growth | 10% (h1–2) / 25% (h3) instead of growing; air on 4 sides; caps growth | cactus 1 state, no age/growth | host machine absent |
| Bone meal | nothing | bone meal item, no use | negative pin only |
| Pink dye | 1 → 1, shapeless | no pink dye item | XS recipe + 1 item |
| Compost | **30%** (not 65%) | no composter | consumer absent |
| Bees | pollinate + lead/breed/grow | no bees | consumer absent |
| Pot/stew | no potted form; no stew effect `[verify]` | absent | negatives pinned |

## 4. Plan (dependency-ordered, counts only)

1. **Row + item + tile + dye** (1 state / 2 items /
   1 tile): Cross/Cutout row, hardness/blast 0,
   map **20**, Grass sound, push Destroy, replaceable
   false `[verify]`, self-drop; bundle Faithful
   `cactus_flower` tile both packs; `zc:pink_dye` item
   + shapeless recipe 1 → 1 mirroring yellow/red dye.
   Pin tests: map 20 (not 7), compost datum 30 when the
   field lands, no potted form registered.
2. **Center-support placement** (shared predicate, 0
   new states): sturdy-top/center-support query in
   registry (full-cube top OR explicit narrow-support
   set as those blocks land, plus cactus + farmland
   special cases), placement gate + support-pop for
   this block keyed on the predicate — **not** by
   extending the `is_ground_plant` id range or the
   dirt-tag set. Pop drops the flower (land with the
   family-wide pop-loot fix).
3. **Cactus growth machine** (host wave, counts belong
   to cactus): age states, random-tick growth with
   height scan, flower branch 10%/25% with
   four-air-sides check, growth cap while flowered,
   harvest re-enables growth. This is the renewal pole;
   without it the flower is creative-only.
4. **Generation** (shared wave): desert cactus feature
   (+ badlands biome when it lands) with 25%
   flowered-on-top roll.
5. **Consumers as they land**: composter table at
   **30%**; bees (pollinate/lead/breed/grow — all
   halves); cactus contact damage makes the
   bee-on-cactus hazard emergent, no flower-side data.

## 5. Owner questions

- `--` criteria: recommended held until the cactus
  growth branch (step 3) can create it in survival —
  row + dye alone is inert parity, same ruling as
  allium.
- Land steps 1–2 now (creative-placeable + pink dye)
  with the next flower touch, or hold the row until
  the cactus age/growth wave so it never exists
  without its source?
- Center-support predicate scope: full-cube tops only
  first (covers cactus/farmland/most building blocks),
  with narrow supports (end rod/anvil/…) added as
  those models land — acceptable interim deviation?
