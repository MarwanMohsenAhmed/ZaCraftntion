# fern — deep analysis and exact-parity plan

Block: `minecraft:fern` → ZaCraftntion `zc:fern`, state **622**,
tile **160**. Analysed at HEAD `c76ee01` (registry 643 states,
tiles 181/256; landed wave 21 `d7f9506`, tint corrected wave 22
`1766445`).
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps
(blocks/items read directly), Minecraft Wiki `Fern` / `Large
Fern` / `Wheat Seeds` (loot, generation biomes, bone meal,
compost). Conflict order: official > structured dump > Wiki —
with one documented dump omission below (§1.2). The dump has no
map colours, flammability, support tags, or loot probabilities,
so those are Wiki-sourced.

## 0. Verdict in one paragraph

Fern is short grass's sibling in almost every mechanic, and ours
already treats it that way: single state, hardness/blast **0/0**,
cross plant, no collision, opacity 0, map **7 PLANT**, grass
sound, flammability data 60/100, replaceable, push Destroy,
stack-64 item, mined loot **12.5% (1/8) one wheat seed** via the
shared `"zc:short_grass" | "zc:fern"` arm, and — since wave 22 —
the correct **grass** tint channel over a measured-greyscale
Faithful tile (mean 128³ @32x), so it matches the grass block it
stands on instead of rendering leaves-green. What is missing is
everything around the row, identical in shape to short_grass but
with a fern-specific identity: **(1)** no placement support gate
(`try_place` gates saplings only), so fern places floating/on
stone and then pops **lootless** a tick later, where Minecraft
refuses the placement and pays the seed roll on support loss;
**(2)** no shears item and the loot arm ignores the held tool,
so the fern item is unobtainable in survival — shears are its
only collection path; **(3)** the survival source does not
exist at all: fern generates only in jungle/taiga-family biomes,
none of our five biomes (Ocean/Plains/Forest/Desert/RockyHills)
is one of them, and terrain scatters zero vegetation anywhere;
**(4)** bone meal → large fern (two-block plant, shears return
**2** ferns) is absent — no bone meal, no `large_fern` states,
no double-plant machinery. `--` after placement gate + pop loot
+ pin tests at family criteria, with shears/generation/bone-meal
as recorded loop deferrals — or held until a jungle/taiga biome
exists, since biome-restricted generation is this block's entire
identity versus short grass (owner Q1).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified: block id 131, single state (26.1 state 2249,
1.21.11 state 2049, no properties), item id 203, hardness
**0.0**, resistance **0.0**, filterLight **0**, emitLight 0,
transparent true, boundingBox `empty` (no collision), stack 64.
Identical row to short_grass (block 130) except identity — the
two are distinct blocks, not variants, and never convert into
each other.

Wiki: renewable yes, tool shears (quickest; any tool breaks
it), blast 0, hardness 0, not luminous, transparent,
**flammable Yes (60)**, catches fire from lava, **map colour
7 PLANT** (JE), note-block instrument default harp, sound type
`grass`. Breaking time 0.05 s (1 tick; hardness 0 is instant for
every tool, shears' speed edge unobservable except through the
loot alternative). Tags: `replaceable`,
`replaceable_by_trees`, `enchantment_power_transmitter` (fern
between enchanting table and bookshelf does not block power).
Model: cross (two diagonal quads), biome-tinted greyscale
texture taking the **grass** colour of the biome — in its home
biomes that is jungle/taiga green, not plains `#91BD59`; the
classification (grass channel, not foliage) is what must be
right today, the value waits for per-biome tint. Outline shape
is a plant box smaller than the full cell [verify exact extents
against decompiled `BushBlock` shape before pinning; shared
with short_grass].

### 1.2 Loot — and a dump omission to not "fix"

- **Normal break (hand or any non-shears tool): 12.5% (1/8)
  chance of exactly 1 wheat seed**, otherwise nothing. Never
  drops itself this way. Wiki states this on both the `Fern`
  page ("same characteristics as grass… 12.5% chance of
  dropping 1 unit of wheat seeds") and the `Wheat Seeds` page
  (short grass, tall grass, fern, large fern all 12.5%).
- **Dump anomaly:** both local dumps list fern `drops: []`
  while short_grass lists `drops: [952]` (wheat_seeds). This is
  a dump omission, not a game difference — do **not** "correct"
  our loot arm to drop nothing on dump authority. Recorded here
  so a future audit doesn't re-litigate it; a Mojang loot-table
  pull settles it definitively.
- **Fortune** raises the count on a successful roll: I → 1–3,
  II → 1–5, III → 1–7 seeds [Wiki; distribution within the
  range flagged *verify* on the Wiki itself — pull the Mojang
  loot table, do not assume uniform; same open item as
  short_grass]. Fortune on shears adds no seeds; the shears
  alternative wins.
- **Shears: drops the fern item itself** (1), no seed roll —
  the only survival way to obtain the item from the block.
  Shearing a **large fern** drops **2 fern items** (the large
  fern item itself is chest-loot only, taiga village houses).
- **Placing any block into/onto it destroys it with no drop**
  (replaceable; replacement is explicitly lootless, unlike
  support-loss popping).
- **Support loss** pops it and **rolls normal loot** (seed
  chance applies). **Fluid flow** washes it away with the loot
  roll; **piston** destroys it (push reaction destroy) with
  loot; **explosion** destroys it, loot subject to explosion
  decay (1/power).
- **Sheep grazing** destroys it and regrows a sheared sheep's
  wool (shared with short grass).
- **Composter: 30%** chance to raise level by 1. (Large fern
  is 65% — do not clone that number onto fern; one secondary
  source conflates them.)
- No crafting recipe uses fern; no generated chest loot for
  the small fern item.

### 1.3 Support and placement

Placeable/survives only on the dirt-family soil set: **grass
block, podzol, mycelium, dirt, coarse dirt, rooted dirt, mud,
muddy mangrove roots, moss block, pale moss block, farmland**
(snowy grass/podzol are the same blocks and also support).
Not sand, gravel, stone, leaves, or "any solid top" — soil
identity is the rule. Unsupported placement is refused, not
placed-then-popped. Neighbour update with support gone pops
it with loot (§1.2). No light requirement; not waterloggable —
water flowing in destroys it with loot.

### 1.4 Generation — the fern identity

Ferns generate **only in jungle, taiga, snowy taiga, old
growth taiga (and variants)**, scattered alongside short
grass; large ferns only in the taiga family. This biome
restriction is the whole reason fern exists as a separate
block from short grass: same mechanics, different home. Exact
patch densities/placement features are Mojang configured-
feature data [verify by pull; do not invent scatter rates].
Bone meal on a grass block in fern biomes can also produce
ferns among the scatter [verify JE scope — one secondary
source claims Bedrock-only; Wiki vegetation rules need the
Mojang feature pull to settle].

### 1.5 Bone meal — fern → large fern

Bone meal on a fern grows it into **large fern**: a two-block
plant (`half=lower/upper`, dump block 562, states 12925–12926
in 26.1), hardness/blast 0/0, same loot table (12.5% seed,
Fortune ranges), shears drop **2 small ferns**, compost 65%,
item chest-loot only. Growing requires the cell above to be
replaceable/air [verify exact refusal behaviour]. This is the
renewability loop: 1 fern + bone meal → large fern → shear →
2 ferns. It needs the double-plant machinery (atomic two-cell
placement, partner cleanup on every removal path, lootless
replacement of either half) shared with tall grass, beds, and
doors — the same edit-application seam recorded in the bed
and dispenser analyses.

## 2. Current ZaCraftntion behaviour (HEAD c76ee01)

- **Registry** (`crates/zc-registry/src/builtin.rs`): state 622
  via `sapling_def("zc:fern")` — Cross shape, Cutout, opacity
  0, no collision, hardness 0. Props arm shared with
  short_grass/dead_bush/bush/short_dry_grass: blast 0, map 7
  (dead_bush 34 / short_dry_grass 18 split out), Grass sound,
  ignite 60 / burn 100, push Destroy, `spawn_surface = false`,
  replaceable, `drop = None` (loot in items engine). All
  correct. `is_ground_plant` covers 621–642, so fern gets the
  scheduled support check.
- **Meshing/render**: tile 160, Faithful both packs bundled and
  registered in `pack.toml`; tile measured greyscale (mean
  128,128,128 @32x, 123³ @64x) confirming it expects the tint
  multiply. `tint_for_face` routes `SHORT_GRASS | FERN` →
  `TintChannel::Grass` since wave 22 — the Foliage-channel bug
  the short_grass analysis flagged is **fixed for fern too**;
  plains value `#91BD59` everywhere until per-biome tint.
  (Bush remains on Foliage, unverified — separate check.)
- **Loot** (`crates/zc-items/src/lib.rs`): shared arm
  `"zc:short_grass" | "zc:fern"` → `next_bounded(8) == 0` →
  1 wheat seed. Exact for the normal break. The arm receives
  no held-tool/enchantment context, and no shears item exists
  anywhere in `ITEMS`, so the shears self-drop is
  unrepresentable today, not merely unwired. Item row
  `block_item("zc:fern", FERN)` exists (stack 64, creative/
  `/give` reachable).
- **Support pop** (`step_ground_plant`, zc-behavior): survives
  on `sapling_can_survive_on` = {dirt, grass, snowy grass,
  coarse dirt, podzol, snowy podzol, muddy roots ×3, mud} —
  the correct subset of §1.3 for landed blocks (mycelium,
  rooted dirt, moss, pale moss, farmland don't exist yet;
  plain mangrove roots correctly excluded, sand correctly
  refused for fern — the sandy exception is dead/dry only).
  On pop it commits air and drops **nothing** (only dead_bush
  drops a stick); Minecraft rolls the 1/8 seed. The pop path
  has no RNG channel — same gap as short_grass.
- **Placement** (`try_place`, zc-sim): support gate exists for
  saplings only (`is_sapling(place_id) && !sapling_supported`).
  Fern (and every ground plant/flower) places floating or on
  stone, then pops lootless next tick. Minecraft refuses.
- **Generation**: none. `zc-terrain` biomes are
  Ocean/Plains/Forest/Desert/RockyHills — no jungle, no taiga
  — and no vegetation scatter of any kind is emitted, so fern
  has no survival source even in principle. Creative/`/give`
  only; seed loot has nothing to break.
- **Absent systems**: shears item, Fortune/enchantment context
  in loot, bone meal item + use-on-block, `large_fern` states
  + double-plant machinery, composter + compost-chance field
  (30% has nowhere to live), sheep grazing, fluid wash-away
  (flow only enters air/replaceable-checked cells — fern
  blocks flow instead of washing with loot), piston-destroy
  loot, explosion loot decay, fire engine (60/100 is data
  only), per-biome grass tint, `replaceable_by_trees` /
  `enchantment_power_transmitter` schema flags.
- **Tests**: zero tests name fern. The shared loot arm and
  shared props arm mean a fern-specific regression (e.g.
  someone splitting the arm and fat-fingering the bound, or
  the dump `drops: []` "fix") ships green today.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|-----|----------|----------|
| 1 | No placement support gate; floating placement then lootless pop | visible wrong | XS — extend sim gate to `is_ground_plant` with per-plant soil predicate |
| 2 | Support-loss pop drops nothing; MC rolls 1/8 seed | loot wrong | S — loot-roll intent channel on `BehaviorOutcome` (shared: pop/wash/piston; replacement stays lootless) |
| 3 | No shears item; loot arm has no held-tool context; fern item survival-unobtainable | loop open | S–M — shears item (2 iron ingots; ingot item itself pending) + tool context in `resolve_loot` |
| 4 | No jungle/taiga biome, no vegetation scatter; no survival source | identity absent | L — biome wave + Mojang feature data; do not scatter fern in plains/forest as a stopgap (erases the identity) |
| 5 | Bone meal → large fern absent (item, use seam, 2 states, double-plant) | renewability absent | L — shared double-plant machinery with tall grass/beds |
| 6 | Fortune seed ranges absent; distribution unverified | deferral | M — enchantment context, Mojang loot pull first |
| 7 | Compost 30% has no field/consumer | deferral | XS data when composter lands; record 30 ≠ large fern 65 |
| 8 | Fluid wash-away / piston loot / explosion decay / sheep / fire | shared deferrals | per-system waves |
| 9 | Per-biome grass tint value (jungle/taiga green vs plains) | cosmetic | with biome tint wave; channel already correct |
| 10 | Zero fern tests; dump `drops: []` trap undocumented in code | regression risk | XS pins (§4) + comment on loot arm |

## 4. Plan (dependency order)

1. **XS correctness**: placement gate for ground plants in
   `try_place` (soil predicate per plant kind — fern/short
   grass/flowers dirt-family, dead/dry +sand, mushrooms
   opaque/mycelium-class); comment on the shared loot arm
   recording the dump `drops: []` omission so nobody "fixes"
   fern to drop nothing. Pin tests: fern on stone refused,
   fern on grass/podzol/mud accepted, fern on sand refused
   (anti-clone vs dead_bush), loot bound exactly 8 with
   forced RNG (0 → seed, 1–7 → nothing), map == 7, tint
   channel == Grass, tile greyscale.
2. **Loot-roll channel**: `BehaviorOutcome` intent for
   "roll normal loot at pos" consumed by the composition root
   (behavior can't see items/RNG policy), wired for support
   pop first; replacement-overwrite stays lootless — pin both
   paths separately. Then fluid wash-away and piston-destroy
   reuse it.
3. **Shears**: item + recipe (needs iron ingot item), held-tool
   context into `resolve_loot`; fern/short grass/leaves/cobweb
   shears alternatives land together. Pin: shears → fern item
   exactly 1, no seed roll consumed.
4. **Biome + generation wave**: jungle/taiga biomes with
   per-biome grass tint values, vegetation scatter from Mojang
   configured-feature data (fern only in its biomes, mixed
   with short grass; large fern taiga-only). No invented
   densities.
5. **Bone meal + double-plant**: use-on-block seam, bone meal
   item, `large_fern` lower/upper states (append-only, claim
   ids in that wave), partner cleanup, shears → 2 ferns,
   compost data 30/65 split when composter lands.

## 5. Owner questions

1. `--` at family criteria (gate + pop loot + pins, loop
   deferrals recorded) or held until jungle/taiga generation
   exists? Recommend family criteria — but note fern without
   its biomes is indistinguishable from short grass, so holding
   is defensible here in a way it isn't for the sibling.
2. Scatter stopgap: explicitly **not** recommended to place
   fern in current Forest biome "for looks" — it would teach
   the wrong biome identity and need removal later. Confirm
   no-stopgap, or accept Forest scatter as a recorded
   deviation?
3. Mojang loot/feature pull before Fortune + generation
   numbers (recommended), or Wiki acceptance with the
   distribution/density `[verify]` flags carried?
