# short_grass — deep analysis and exact-parity plan

Block: `minecraft:short_grass` → ZaCraftntion `zc:short_grass`,
state **621**, tile **159**. Analysed at HEAD `a41826a` (registry
626 states, tiles 164/256; landed wave 21, `d7f9506`). Concurrent
uncommitted flower/mushroom work in the tree is the parent's and is
not counted as landed here.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps
(blocks/items read directly), Minecraft Wiki `Short Grass` /
`Wheat Seeds` / `Vegetation` (loot, support list, bone meal,
generation, map colour, flammability). Conflict order:
official > structured dump > Wiki. The dump has no map colours,
flammability, support tags, or loot probabilities, so those are
Wiki-sourced.

## 0. Verdict in one paragraph

The static row and the headline loot are exact — single state,
hardness/blast **0/0**, cross plant, no collision, opacity 0, map
**7 PLANT**, grass sound, flammability data 60/100, replaceable,
push Destroy, stack-64 item, and mined loot is precisely
**12.5% (1/8) one wheat seed** — but three things around it are
wrong or missing. **(1) Tint channel is wrong:** short grass takes
the biome **grass** colour (it matches the grass block, plains
`#91BD59`), ours routes it through `TintChannel::Foliage` (plains
`#77AB2F`, the leaves colour), so it renders a visibly different
green from the block it stands on even before per-biome tint is
considered — XS fix, and the same arm sweeps fern/bush in with it.
**(2) Placement has no support gate:** `try_place` refuses
unsupported saplings but not ground plants, so short grass can be
placed floating or on stone; it then pops on the scheduled
support check **with no loot roll**, whereas Minecraft refuses
the placement outright and pays the seed roll when support is
removed under an existing plant. **(3) The survival loop is
absent at both ends:** terrain generates no vegetation at all (no
`patch_grass`, no scatter), and there is no bone meal item, no
tall_grass block, no shears item, no sheep, and no composter — so
the block is creative/`/give`-fed, its item is unobtainable in
survival, and the seed loot, though correct, has nothing to break.
`--` after tint + placement gate + pop loot + pin tests at family
criteria, with generation/bone-meal/shears as the recorded loop
deferrals — or held until vegetation generation lands, since that
is this block's entire survival identity (owner Q1).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified: block id 130, single state (26.1 state 2248,
1.21.11 state 2048, no properties), item id 202, hardness **0.0**,
resistance **0.0**, filterLight **0**, emitLight 0, transparent
true, boundingBox `empty` (no collision), stack 64. The 26.1 dump
lists `drops: [952]` (wheat_seeds — a possible drop, not itself);
1.21.11 lists `drops: []`; neither dump encodes the probability
or the shears alternative, so loot semantics below are Wiki.

Wiki infobox: renewable yes, tool shears (quickest; any tool
breaks it), blast 0, hardness 0, not luminous, transparent,
**flammable Yes (60)**, catches fire from lava, **map colour
7 PLANT** (JE; Bedrock uses grass tint on maps — do not import),
note-block instrument default harp, sound type `grass`.
Breaking time 0.05 s default (1 tick — hardness 0 is instant for
every tool; shears' speed advantage is unobservable at hardness
0 except through the loot alternative). Tags (Wiki data values):
`replaceable`, `replaceable_by_trees`,
`enchantment_power_transmitter` — the last is the enchanting-table
bookshelf-line rule: short grass between table and shelf does not
block power. Model: cross (two diagonal quads), biome-tinted
greyscale texture. Outline shape is a plant box smaller than the
full cell [verify exact extents against decompiled
`BushBlock`/`GrassBlock` shape before pinning].

### 1.2 Loot — the identity table

- **Normal break (hand or any non-shears tool): 12.5% (1/8)
  chance of exactly 1 wheat seed**, otherwise nothing. Never
  drops itself this way.
- **Fortune** raises the count: Fortune I drops **1–3**, II
  **1–5**, III **1–7** seeds when the roll succeeds [Wiki;
  distribution within the range flagged *verify* on the Wiki
  itself — pull the Mojang loot table before implementing, do
  not assume uniform]. Fortune on shears does not add seeds;
  the shears alternative wins.
- **Shears: drops the short grass item itself** (1), no seed
  roll. This is the only survival way to obtain the item from
  the block. Tall grass sheared drops **2 short grass** (the
  tall item itself is chest-loot only).
- **Placing any block into/onto it destroys it with no drop** —
  it is replaceable, and replacement is explicitly lootless,
  unlike support-loss popping.
- **Support loss** (soil below broken/converted): plant pops and
  **rolls its normal loot** (seed chance applies).
- **Fluid flow** washes it away with the normal loot roll;
  **piston** push destroys it (push reaction destroy) with loot;
  **explosion** destroys it, loot subject to explosion decay
  (1/power) like other blocks.
- **Sheep grazing** destroys it and regrows a sheared sheep's
  wool (babies graze more often, mature 1 min faster).
- **Composter: 30%** chance to raise level by 1.
- No crafting recipe uses it; savanna village house chest loot
  1 at 45.9% is the only generated-loot source of the item.

### 1.3 Support and placement

Placeable/survives only on: **grass block, podzol, mycelium,
dirt, coarse dirt, rooted dirt, mud, muddy mangrove roots, moss
block, pale moss block, farmland** (Wiki list; the underlying
rule is the dirt-family/`supports_vegetation` soil set — snowy
variants of grass/podzol are the same blocks and also support).
Notably **not** sand, gravel, stone, leaves, or a full-cube
top face in general — the soil identity is the rule, not
"solid below". Placement on unsupported ground is refused, not
placed-then-popped. Neighbour update with support gone pops it
with loot (§1.2). It does not need light to survive (it
generates in caves on dirt), does not grow on its own, and is
not waterloggable — water flowing in destroys it.

### 1.4 Bone meal — both directions

- **Bone meal on short grass → tall grass** (two-block plant;
  requires the cell above to be replaceable/air [verify exact
  failure behaviour when blocked: consumed or refused]).
- **Bone meal on a grass block or moss block** scatters new
  vegetation around it: short grass is the common result, with
  biome-dependent flowers/ferns and a chance of tall grass
  (JE). This is the renewable source that makes the seed loop
  farmable. Exact attempt count/spread/weights are
  configured-feature data (`patch_grass` family; vegetation
  feature defaults tries 128, xz_spread 7, y_spread 3 per Wiki
  `Vegetation`) — pull Mojang data, do not hand-tune.
- Bone meal source chain: bone → 3 bone meal, composter
  (short grass itself composts at 30%), skeleton/fish drops.

### 1.5 Generation

Random patches on grass blocks in most grassy biomes (plains,
forest, savanna, jungle, meadow, cherry grove, lush caves, pale
garden, swamp and variants), also on dirt (rarely even desert /
snowy slopes), near some trees, on farmland in woodland-mansion
wheat-farm rooms, in villages and abandoned camps. JE configured
feature `patch_grass`. Density is biome feature data, not a
constant to invent.

### 1.6 Colour

Biome **grass** colour — identical rule to the grass block top
(plains `#91BD59`, forest `#79C05A`, jungle `#59C93C`, swamp
`#6A7039`, dark forest `#507A32`, pale garden `#878D76`, …),
applied by location regardless of source. Item colour in JE is
the fixed temperature-0.5/downfall-1.0 sample `#7CBD6B`. This is
**not** the foliage (leaves) colormap — the two differ in almost
every biome, plains included (`#91BD59` vs `#77AB2F`).

## 2. Current ZaCraftntion behaviour

Landed wave 21 (`d7f9506`), state 621, tile 159, Faithful tiles
bundled both packs and registered in both `pack.toml`s.

- **Def** (`builtin.rs` `sapling_def("zc:short_grass")`): opacity
  0, cutout, `BlockShape::Cross`, no collision, hardness 0.0,
  tool None. Meshing emits diagonal cross quads; physics
  targeting box is the sapling-derived 0.125..0.875 × full
  height; collision none (`has_collision: false` wins over the
  Cross arm). Break ticks: hardness 0 → `Some(1)` for every
  held item — matches the 0.05 s table.
- **Props arm** (shared five-plant arm): blast 0, map 7, grass
  sound, ignite 60 / burn 100, push Destroy, spawn_surface
  false, replaceable true, drop None (loot in items engine).
  All correct for short grass; the arm is shared with fern /
  dead_bush / bush / short_dry_grass, whose map/sound/loot
  differ per plant and are only partly split out (map is).
- **Loot** (`zc-items`): `"zc:short_grass" | "zc:fern"` →
  `next_bounded(8) == 0` → 1 `zc:wheat_seeds`. Exact base rate.
  The arm ignores `held` entirely — no shears alternative (no
  shears item exists; `ToolTag::Shears` exists registry-side
  with no item), no Fortune (no enchantment context anywhere),
  no Silk distinction (silk on grass still seed-rolls in MC;
  only shears self-drop — a future silk implementation must not
  sweep this block in).
- **Item**: `block_item("zc:short_grass", SHORT_GRASS)` present,
  stack 64, creative inventory lists it, `/give` resolves. No
  compost field on `ItemDef`, no composter block.
- **Tint**: `tiles.rs` routes `SHORT_GRASS | FERN | BUSH` to
  `TintChannel::Foliage`. **Wrong channel** (§1.6): renders
  plains `#77AB2F` instead of grass `#91BD59`, and would follow
  the foliage colormap when per-biome tint lands. The Faithful
  tile is greyscale and expects a multiply — just the grass
  one. Fern is also grass-coloured in MC; bush needs its own
  check in its analysis — the shared arm hides per-plant tint
  identity exactly like the shared props arm.
- **Support pop**: `is_ground_plant` (621..=625) wakes on
  neighbour change (delay 1, fluid priority);
  `step_ground_plant` pops to air when below is not
  `sapling_can_survive_on` (dirt 2, grass 3, snowy grass 124,
  coarse 170, podzol 171, snowy podzol 173, muddy roots
  310–312, mud 313). That soil subset is correct as far as
  landed blocks go — mycelium/rooted dirt/moss/pale moss/
  farmland don't exist yet, and the registry comment already
  says they join when landed. **But the pop drops nothing**
  (only dead_bush pushes a stick; the comment admits the seed
  roll needs an RNG channel `BehaviorOutcome` doesn't have),
  so support-loss farming yields 0% instead of 12.5%.
- **Placement**: `try_place` gates saplings on
  `sapling_supported` but has **no ground-plant gate** — short
  grass places on stone, sand, leaves, or floating against a
  wall face, then pops a tick later lootless. Minecraft
  refuses the placement and keeps the item.
- **Replacement**: replaceable=true, so placing a block into it
  overwrites lootless — matches MC. The reverse also holds:
  placing short grass into water/wire replaces them (MC:
  plant placement into flowing water is allowed only where the
  cell is replaceable and support holds; source-water cells
  refuse [verify]).
- **Fluids**: flow only enters air cells (`try_flow_into_target`
  / `try_flow_down` check `is_air`), so water is **blocked** by
  short grass instead of washing it away with loot. Lava same.
- **Piston**: push Destroy → `Poppable`, destroyed to air,
  **no loot** (piston outcome has no drop channel for popped
  blocks generally).
- **Generation**: none. `zc-terrain` emits no vegetation
  scatter; grep finds no `SHORT_GRASS` in terrain/entities.
  No sheep entity, no grazing. No bone meal item/block
  interaction, no tall_grass state, no use-on-block system
  (axe-strip viewer intercept is the only precedent).
- **Fire**: flammability data landed, no fire engine; lava
  adjacency does nothing. **Explosion**: TNT destroys it
  (blast 0), no loot/decay model. **Enchanting**: no table, and
  `sight_opaque`/transmitter semantics have no consumer; the
  `enchantment_power_transmitter` identity is unrecorded in
  props.
- **Tests**: zero tests name short_grass / ground plants
  (grep of `crates/*/tests/` empty) — which is how the tint
  channel and placement gate shipped unnoticed.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|-----|----------|----------|
| 1 | Tint `Foliage` instead of `Grass` channel — wrong green vs its own soil, wrong colormap family for per-biome wave | Visible bug | XS (one match arm; split fern/bush per their own identity) |
| 2 | No placement support gate — places anywhere, pops lootless a tick later, item consumed | Behaviour bug | XS (reuse `sapling_supported` shape with plant soil predicate) |
| 3 | Support-loss pop drops nothing vs 12.5% seed roll | Loot bug | S (RNG/drop-roll channel on `BehaviorOutcome`, or viewer-side resolve like leaves decay) |
| 4 | No natural generation — survival source absent, seed loop dead | Loop blocker | M (vegetation scatter in terrain, biome weights from Mojang data) |
| 5 | No bone meal (item, use-on-block, grass/moss scatter, short→tall) and no tall_grass block | Loop blocker | M (use system + double-plant states + feature scatter) |
| 6 | No shears item — item unobtainable in survival, loot arm ignores held tool | Loop blocker | S (shears item + held-tool branch in loot; durability 238) |
| 7 | Fluid blocked instead of wash-away with loot; piston pop lootless | Behaviour | S (replaceable-cell flow + wash loot channel, shared with torch/wire/plants) |
| 8 | Fortune seed counts 1–3/1–5/1–7 absent (distribution unverified) | Deferred system | with enchantments; pull loot table first |
| 9 | Soil set incomplete (mycelium/rooted/moss/pale moss/farmland absent blocks) | Deferred | join predicate as blocks land; rename predicate — it is no longer sapling-only |
| 10 | Per-biome grass tint + item colour `#7CBD6B`; outline extents sapling-derived [verify] | Cosmetic | with tint wave; pin outline from decompiled shape |
| 11 | Sheep grazing, composter 30%, fire spread, explosion decay, enchanting transmitter | Deferred consumers | each with its system; compost value recorded here |
| 12 | Zero tests name the block | Drift risk | pin list §4 |

## 4. Plan (dependency order)

1. **XS correctness pass** (one commit, no new systems):
   tint arm `SHORT_GRASS | FERN → TintChannel::Grass` (bush
   decided by its own analysis, not swept); placement gate in
   `try_place` for `is_ground_plant` using the same soil
   predicate as the pop check (single predicate, two callers —
   placement and survival must never disagree); rename
   `sapling_can_survive_on` → soil/vegetation predicate or add
   `plant_can_survive_on` wrapping it, since saplings and
   ground plants share the dirt set today but diverge later
   (farmland supports grass, not saplings [verify sapling side]).
   Pin tests: tint channel == Grass; placement on stone/sand/
   air-adjacent refused, on grass/dirt/podzol/coarse/mud/muddy
   roots accepted; pop on support removal; loot bound is 8
   (forced-RNG: bound 8 → seed, bound 8 nonzero → empty —
   the anti-clone pin against leaves' 20 / jungle 40); map 7;
   replaceable overwrite lootless.
2. **Pop/wash/piston loot channel**: `BehaviorOutcome` gains a
   loot-roll intent (pos + state) resolved by the composition
   root through `resolve_loot`, mirroring leaves-decay
   resolution in the viewer — behaviour crate must not depend
   on items. Consumers: support pop, fluid wash-away (flow
   into replaceable plant cells), piston pop. Negative pin:
   block-replacement stays lootless (different path, no intent).
3. **Shears**: item (stack 1, durability 238, `ToolTag::Shears`
   already exists), loot arm branches on held shears → self
   item, no seed roll; tool damage on break in viewer path.
   Same branch shape leaves/wool/cobweb need — design once.
4. **Vegetation generation**: terrain scatter feature
   (`patch_grass`-shaped: tries/spread/weights from Mojang
   configured-feature data, not invented density), soil-gated
   placement on grass/dirt surface, biome table as biomes
   land. Deterministic per seed like existing features.
5. **Bone meal + tall grass**: bone meal item (bone → 3
   recipe needs bones; composter later), use-on-block seam
   (shared with strip/hoe/shovel — stop adding viewer
   intercepts), short→tall conversion (double-plant states,
   upper/lower, support + break-both rules, shears → 2 short),
   grass/moss-block scatter reusing step 4's feature code.
6. **Deferred consumers**: Fortune (loot-table distribution
   pulled, not guessed), composter 30% (needs `compost_chance`
   item field — leaves descriptor already records the pattern),
   sheep grazing, fire engine (60/100 data ready), per-biome
   grass tint (channel fixed in step 1 makes this a value
   change, not a reclassification), enchanting transmitter
   flag when the table lands.

## 5. Owner questions

1. `--` after steps 1–3 + pins (family criteria, generation and
   bone meal as recorded deferrals), or held until vegetation
   generation makes the seed loop actually playable? This
   block's identity is mostly its source loop, so holding is
   defensible here even though the row is exact.
2. Bone-meal/use-on-block seam: build the generic use system
   now (strip migrates into it), or one more viewer intercept?
   Recommendation: generic — bone meal, hoe, shovel, brush and
   shears-on-block are all queued behind the same seam.
3. Accept Wiki 12.5% / support list / map 7 now, with Fortune
   distribution and outline extents flagged for the Mojang
   data/decompiled pull? Recommendation: yes — base rate is
   corroborated by both Wiki pages; only the Fortune shape and
   outline are genuinely unverified.

## 6. Uncertainty flagged, not invented

- Fortune seed-count distribution within 1–3/1–5/1–7 (Wiki
  itself marks *verify*); means not asserted.
- Exact outline/selection box extents; ours is sapling-derived.
- Bone meal on short grass with blocked cell above: consumed
  vs refused; grass/moss scatter weights per biome.
- Placement into flowing vs source water; sapling-on-farmland
  negative (predicate split in step 1).
- Generation density per biome — configured-feature data
  required; no per-chunk count asserted for short grass.
