# Tube Coral (plant) — deep analysis

Block: `minecraft:tube_coral` — the small blue coral **plant**,
not `tube_coral_block`. ZaCraftntion: **absent entirely** — no
state, item, tile, recipe, or behaviour arm names it. The only
coral in tree is the ten opaque cubes `zc:{,dead_}{tube,brain,
bubble,fire,horn}_coral_block` (states 835–844, items, tiles,
props arms in `crates/zc-registry/src/builtin.rs`), and those
cubes are a clone trap for this block on almost every axis
(see §1). Dump-verified identical in 26.1 (block 763, states
15157–15158, item 660) and 1.21.11 (block 761, states
14955–14956, item 659): **2 states** (`waterlogged` false/true),
hardness **0.0**, blast **0.0**, transparent, emission 0,
`filterLight` **1**, material `default` (no harvest tool),
`drops: []`, bounding box `empty`, stack 64. Allocation
needed, counts only, no ids claimed: **2 states / 1 item /
1 tile** for tube coral alone; its death partner
`dead_tube_coral` is a further **2 states / 1 item / 1 tile**,
and the full non-solid coral family (5 species × plant + dead
plant + fan + dead fan + wall fan + dead wall fan) is
**120 states / 20 items / 20 tiles** — wall fans have no item
of their own, the fan item places floor or wall form.
Faithful tile verified present, single-frame, in both local
clones: `tube_coral.png` is 32×32 in f32 and 64×64 in f64
(no animation strip, unlike seagrass), with
`dead_tube_coral.png`, `tube_coral_fan.png`, and
`dead_tube_coral_fan.png` likewise present for the family.
None of the plant/fan tiles is bundled in either pack yet —
only the ten `*_coral_block` tiles are.

## 1. Minecraft spec (Java; Wiki semantics)

- **Identity**: a non-solid underwater decoration plant, the
  blue member of the five-coral family (tube/brain/bubble/
  fire/horn), each in plant, fan, wall-fan, and block forms,
  each with a dead grey counterpart. It is not a land plant
  and not a small cube: crossed-quad model, **no collision**,
  instant-break by hand, and it **dies** out of water (below).
  No crafting recipe produces or consumes it; not fuel, not
  compostable `[verify]`, no XP on mine.
- **2 states**: `waterlogged` only. Unlike seagrass (inherent
  water, 1 state, no dry form), coral has a real dry state —
  placing it in air is legal, it just starts dying. Placing
  it into a water source yields `waterlogged=true` and the
  cell then behaves as water for flow/swim/bucket purposes
  under the general waterlogging convention.
- **Static row**: hardness **0**, blast **0**, emission 0,
  `filterLight` **1** (not 0 — the seagrass/cross-plant clone
  value; one level of light is absorbed), non-flammable and
  does not catch fire from lava, piston push reaction
  Destroy `[verify]`, replaceable? **No** `[verify]` — unlike
  short grass/seagrass it is not in the replaceable set;
  placing a block into its cell is refused, it must be broken
  first. Does not conduct redstone, support anything, or
  suffocate.
- **Shape**: crossed quads, no collision; outline extents
  `[verify]` against the Mojang model before landing (do not
  assume the generic bush box).
- **Harvest — Silk-Touch-only, any tool**: hand, sword,
  pickaxe, shears, anything without Silk Touch → **drops
  nothing** (dump `drops: []` is the no-silk truth, not a
  data bug). Silk Touch on **any** tool type → drops 1 tube
  coral item; mining it does not decrease tool durability
  (instant-break). The dead partner is stricter: Silk Touch
  **pickaxe** only (dump: `dead_tube_coral` material
  `mineable/pickaxe` with harvest tools, vs living material
  `default`) — a Silk axe/shovel/hoe gets nothing from dead
  coral. Explosion/support-loss/piston destruction yields
  nothing `[verify]`.
- **Support**: must sit on a block with a **solid top face**
  (sturdy-face predicate, not a soil list and not mere
  opacity — sand, stone, planks, coral block all qualify).
  Remove the support and it pops, dropping nothing. It does
  **not** require water in its own cell to be placed or to
  survive the placement tick — water governs *death*, not
  support. Contrast seagrass (water source in own cell +
  opaque non-magma below) and saplings (soil-tag list): both
  predicates are wrong clones here.
- **Death (the identity behaviour)**: if **no** neighbouring
  cell (all six faces) is water or a waterlogged block, and
  it is not itself waterlogged, living coral turns into
  `dead_tube_coral` after **3 to 4.95 seconds** in Java
  (60–99 ticks, scheduled — it dies even with
  `randomTickSpeed=0`, so this is a scheduled tick armed on
  placement/neighbour change, not a random tick). Flowing
  water counts, not only sources; a waterlogged neighbour
  (slab/stair/fence/etc.) counts. Death is **permanent**:
  re-adding water, bone meal, nothing revives dead coral.
  The item in inventory never dies; only placed coral does.
  The same rule applies to the already-landed
  `tube_coral_block` cube (any of six faces wet keeps it
  alive) — which today never dies at all (see §2).
- **Map colour**: **25 COLOR_BLUE** (brain 20, bubble 24,
  fire 28, horn 18; dead forms grey `[verify]` exact id).
  Not 7 PLANT, not 12 WATER.
- **Note-block instrument**: **Bass Drum** (all coral and
  dead coral, plant and block; fans are harp — a family
  split to pin per form, not per species).
- **Sound**: `wet_grass` type (break/place 0.8/0.8, hit
  0.25/0.5, step 0.15/1.0, fall 0.5/0.75), shared with
  seagrass/kelp/fans. The coral **block** uses the dedicated
  `coral_block` type instead — another cube-clone trap; our
  landed cubes currently use `SoundGroup::Stone`, also wrong
  for the cube, but that is the cube's own audit.
- **Generation**: coral reefs in **warm ocean** biomes only
  (Java): plants/fans/wall fans on and around coral-block
  structures. Dead forms do not generate in Java reefs
  (Bedrock does — do not clone).
- **Bonemeal (renewability)**: bone meal used on dirt,
  coarse dirt, sand, red sand, gravel, or clay **underwater
  in a warm ocean** (Java; Bedrock any biome — do not clone)
  scatters seagrass in a 5×5 area, with some attempts
  becoming coral plant/fan/wall fan instead (roughly 1-in-4
  of growth attempts `[verify]` exact distribution). Bone
  meal never grows coral **blocks** and never revives dead
  coral. Tube coral carries tags `corals`, `coral_plants`,
  `underwater_bonemeals`.
- **Clone traps**:
  - **vs `tube_coral_block`** (landed, state 835): opaque
    full cube, 1.5/6.0, pickaxe harvest gate, `filterLight`
    15, `coral_block` sound, normal pickaxe drops the
    **dead** block, Silk pickaxe drops the living block.
    The plant is 0/0, no collision, `filterLight` 1,
    `wet_grass`, Silk-any-tool or nothing. Copying the cube
    row inverts every field except map colour 25 and bass
    drum. Shared traits are only: death rule, map colour,
    instrument, warm-ocean source.
  - **vs `dead_tube_coral`**: same shape/states, grey tile,
    never dies, never revives, and the harvest gate tightens
    to Silk **pickaxe**. Landing the living plant without
    the dead partner makes the death transition
    unrepresentable — they are one allocation decision.
  - **vs fan / wall fan**: fan is a flat upright plane on a
    solid top face (2 states), wall fan attaches to a solid
    side face (`facing` × `waterlogged`, 8 states), same
    item as the fan, harp instrument. One descriptor family,
    three geometries; the plant's cross model must not be
    stretched into a fan.
  - **vs seagrass**: inherent water vs `waterlogged` pair;
    shears loot vs Silk loot; opaque-below support vs
    sturdy-top support; map 12 vs 25; replaceable vs not
    `[verify]`; animated tile vs static. Shared: cross
    model, `wet_grass`, underwater bonemeal tag, no
    collision.

## 2. Current ZaCraftntion behaviour

- **Absent**: no `zc:tube_coral` (plant) in `zc-registry`,
  `zc-items`, `zc-meshing` tiles, `zc-render` pack list,
  behaviour, or terrain. No coral plant/fan/wall fan of any
  species, living or dead; no seagrass/kelp/sea pickle
  either. Only the ten coral **block** cubes exist
  (835–844) with items, tiles, map colours 25/20/24/28/18
  (dead 21), blast 6.0, any-pickaxe gate — and they never
  die, drop themselves without Silk (living cube should drop
  the dead cube), and use Stone sound. The death system
  this analysis needs is therefore owed to landed blocks
  too, not only to the plant.
- **Nearest template**: `plant_def`/`sapling_def` in
  `crates/zc-registry/src/builtin.rs` — `BlockShape::Cross`,
  cutout, hardness 0, no collision. Shape and instant-break
  are right; the props arms behind it (map 7, Grass sound,
  flammable 60/100, replaceable, seed/self drop) are all
  wrong for coral and need an explicit arm.
- **Support system is land-shaped**: `is_ground_plant` is a
  hard-coded id range (621..=642) that silently excludes any
  appended plant, and placement/pop key on
  `sapling_can_survive_on` (dirt family). Coral on sand/
  stone/coral-block seabed would be refused or pop; there
  is no sturdy-top-face predicate anywhere yet (shared with
  pressure plates, buttons, signs, snow layers).
- **No waterlogging convention**: waterlogged states exist
  only as hand-paired leaves/mangrove-roots keys with no
  general placement-into-water, flow, swim, or bucket
  semantics. A `waterlogged=true` coral state landed today
  would be a dry cross plant with a different key: water
  would not flow from it, swimmers would not be in water,
  and placing into a water cell would displace the water.
- **No death scheduler**: behaviour has scheduled ticks and
  random ticks, but nothing arms a 60–99-tick
  neighbour-water check on placement/neighbour change, and
  neighbour updates are schedule-only (delay-1) rather than
  the immediate seam death/support-pop want. `random_tick`
  dispatch has no coral arm — and must not gain one for
  death, since Java death ignores `randomTickSpeed`.
- **No Silk Touch**: no enchantment context in
  `resolve_loot` (`zc-items` notes Fortune/Silk layer on
  later); existing silk-only blocks land `drop = None` as
  the honest interim. Coral would join them: unobtainable
  in Survival until Silk exists, which also gates the
  landed living cubes' correct loot.
- **Bonemeal/generation**: `zc:bone_meal` item exists with
  no use-on-block interaction; `zc-terrain` has an `Ocean`
  biome but no warm-ocean biome, no reef feature, no
  underwater vegetation. Creative-only until those land.
- **Sound/instrument**: no `WetGrass` variant in
  `SoundGroup`, no `instrument` field in `BlockProps`
  (project-wide gap; bass drum unrecordable today).

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States | 2 (`waterlogged`), dead partner 2 | 0 (only cube 835) | absent; allocate pair together |
| Item/tile | stack 64; static Faithful tile both packs | none; tile in clones, not bundled | row + tile copy trivial |
| Hardness/blast | 0 / 0, instant, any tool | cross template matches | explicit props arm needed |
| Light | emission 0, `filterLight` 1 | template opacity 0 | row data; don't clone seagrass 0 |
| Harvest | Silk any-tool → self; else nothing. Dead: Silk pickaxe only | no Silk/enchantment context | loot condition system; interim `drop=None` |
| Shape | cross quads, no collision, outline `[verify]` | `BlockShape::Cross` exists | extents `[verify]` |
| Support | sturdy top face; pop, no drop | soil list + hard-coded plant id range | sturdy-face predicate + descriptor |
| Death | no water contact → dead in 60–99 scheduled ticks, permanent, ignores randomTickSpeed | nothing; landed cubes never die | scheduled death arm, family-wide |
| Waterlogging | real pair; wet cell is water | hand-paired keys, no fluid semantics | shared waterlogging convention |
| Map/instrument/sound | 25 BLUE / bass drum / `wet_grass` | no WetGrass group, no instrument field | shared variant/field |
| Flammability | non-flammable, no lava ignition | plant arms 60/100 | don't clone |
| Generation | warm-ocean reefs, living only (JE) | Ocean biome, no reefs/warm ocean | biome + reef feature |
| Bonemeal | warm-ocean underwater scatter, ~1/4 coral `[verify]` | bone meal item, no use seam | interaction + seagrass partner |
| Family | 120 states / 20 items / 20 tiles | 10 cubes only | descriptor wave, 3 geometries |

## 4. Plan (dependency-ordered)

1. **XS row pair** (creative/placed-only, labelled): tube +
   dead tube, 2+2 states / 1+1 items / 1+1 tiles; `Cross`,
   hardness 0, blast 0, `filterLight` 1, map 25 (dead grey
   `[verify]`), non-flammable, push Destroy `[verify]`,
   `drop = None` interim (Silk-only truth); Faithful tiles
   copied into both packs; pin tests for row data. Labelled
   partial: no death, no support rule, displaces water
   until steps 2–3 land. Decide first whether the whole
   120-state family allocates in one descriptor wave
   (recommended — species differ only in tile/map colour)
   or tube alone proves the row.
2. **Sturdy-top-face support**: shared predicate +
   placement gate + support-loss pop (no drop), replacing
   the soil-list/hard-coded-range path for coral; descriptor
   membership instead of `is_ground_plant` id range.
3. **Waterlogging convention** (shared wave): placement into
   water sets `waterlogged=true`; wet cell flows/swims/
   buckets as water; drying/wetting transitions on neighbour
   change. Consumers: all coral forms, slabs, stairs,
   panes, fences, signs — design once, append-only states
   already allocated in step 1.
4. **Death system**: on placement and neighbour change, if
   living coral (plant/fan/wall fan/**block**) has no water
   or waterlogged neighbour and is not waterlogged, arm a
   scheduled tick 60–99 ticks out (seeded RNG); on fire,
   re-check contact, then swap to the dead counterpart
   preserving `waterlogged`/facing. Must run at
   `randomTickSpeed=0`; must not revive. This also fixes
   the landed cubes 835–839, whose loot arm (normal pickaxe
   → dead cube) should land in the same wave.
5. **Silk Touch loot**: enchantment context in
   `resolve_loot`; living plant/fan Silk-any-tool → self,
   dead plant/fan Silk-pickaxe → self, living cube Silk
   pickaxe → living / plain pickaxe → dead. Until then
   Survival-unobtainable is the honest state, recorded not
   faked with a self-drop.
6. **Fan + wall-fan geometry**: flat plane and side-attached
   plane models (multi-box/plane seam shared with
   ladder/vine/lichen), clicked-face form selection from
   the one fan item, harp instrument per form.
7. **Bonemeal + generation**: use-on-block seam; warm-ocean
   biome; underwater scatter (substrate list, 5×5, seagrass
   majority, coral fraction `[verify]`) riding the seagrass
   wave; reef structure feature. `WetGrass` sound group and
   `instrument` field ride their shared waves.

## 5. Owner questions

- Allocate the full 120-state non-solid coral family in one
  descriptor wave (recommended; death/support/waterlogging
  are family systems), or land tube + dead tube first as the
  proving pair and accept four more identical waves?
- Land the labelled XS row before waterlogging/death exist
  (placed coral displaces water and never dies — visibly
  wrong in an aquarium), or hold until steps 3–4 so coral
  never exists in an immortal form? Note the landed cubes
  already have the immortal defect.
- `--` criteria: recommended held until support pop,
  waterlogged fluid semantics, death timing (60–99 ticks,
  permanent, randomTickSpeed-independent), and Silk loot
  all work; reef generation and bonemeal scatter arguably
  ride terrain/interaction scope, not this block's `--`
  gate.
