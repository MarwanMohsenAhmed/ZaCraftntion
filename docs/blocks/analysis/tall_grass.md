# tall_grass — deep analysis and exact-parity plan

Block: `minecraft:tall_grass` → proposed ZaCraftntion
`zc:tall_grass`. ZaCraftntion: **absent entirely** — no state,
item, tile, props arm, loot arm, placement rule, behaviour arm,
or terrain feature names it (`grep -R tall_grass crates/` is
empty; only `docs/blocks/BLOCK-LIST.md` lists it, unmarked).
Allocation needed, counts only, no ids claimed:
**2 states / 1 item / 2 tiles**. Both Faithful tiles verified
present in both local clones (`tall_grass_bottom`,
`tall_grass_top`; f32 32×32, f64 64×64, single frame, not
animated strips), none bundled in the packs.

Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps
(block/item rows read directly), Minecraft Wiki `Tall Grass`
(loot, generation, compost, colour, flammability, tags) and
`Vegetation` (configured feature). Conflict order:
official > structured dump > Wiki. The dump carries no map
colour, flammability, support tags, compost, or loot
probabilities, so those are Wiki-sourced. Analysed at HEAD
`eb7ab54`; concurrent uncommitted registry/meshing edits in the
tree are the parent's and are not counted as landed here.

## 0. Verdict in one paragraph

Tall grass is **the grass member of the double-plant family**
(tall_grass/large_fern/sunflower/lilac/rose_bush/peony — all
`half=lower/upper`, all absent here), and it must not land as
a taller clone of landed `short_grass` (state 621). Its
identity is four things, none of which exist: **two-cell
atomic placement** (`try_place` writes exactly one cell),
**partner cleanup with exactly one loot roll** (breaking,
support loss, piston, or fluid on either half removes both
halves and pays once — 12.5% wheat seeds, or 2 short grass
with shears), **bone-meal conversion** (bone meal on short
grass creates it; bone meal on tall grass itself does *not*
duplicate it, unlike tall flowers), and **natural generation**
(`patch_tall_grass`, ~8.6 per chunk in its biomes; terrain
here generates no vegetation at all). The static row is easy
and mostly templated by short grass — 0/0, cross plant, no
collision, opacity 0, map **7 PLANT**, grass sound,
flammability 60/100, push Destroy, replaceable, biome
**grass** tint on greyscale tiles — but a single cross row, or
two independent cross rows, would fake parity: two rows pay
loot twice, leave floating halves, and place without headroom
checks. Land it as a row of the double-plant descriptor
(sunflower analysis §4), with loot mode = seed-roll/shears-2×
short, explicitly split from tall flowers' self-drop and
bone-meal duplication. `--` after two-cell placement +
partner cleanup with single loot roll + per-half tiles/tint
land with pin tests, with bone-meal conversion, shears item,
generation, compost, and sheep grazing as named system
deferrals — or held until bone meal + generation make the
loop playable (owner Q1).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified, identical shape in 26.1 (block 561, states
12923–12924) and 1.21.11 (block 559, states 12721–12722):
**2 states**, one property `half` ∈ {upper, lower}, default
state is **lower** (12924/12722 — note the dump lists values
upper-first; allocation order must not assume lower is the
first state id). Item id 529 (26.1) / 528 (1.21.11), stack 64.
Hardness **0.0**, resistance **0.0**, filterLight **0**,
emitLight 0, transparent, boundingBox `empty` (no collision
in either half). `drops: []` in both dumps — the dump does
not encode the seed probability or the shears alternative;
loot semantics below are Wiki. No `waterlogged` state in Java
(Bedrock clone trap — do not allocate it), no `facing`.

Wiki infobox: renewable yes, tool shears (quickest; any tool
breaks it, 0.05 s / 1 tick — hardness 0 makes shears' speed
advantage unobservable except through loot), blast 0,
hardness 0, not luminous, transparent, **flammable Yes (60)**
with burn odds 100 as landed for the grass arm, catches fire
from lava, **map colour 7 PLANT**, note-block instrument
default harp, sound type `grass`. Push reaction Destroy.
Fuel 0 (not furnace fuel — unlike dead bush / dry grass at
100 ticks; do not clone). No XP. Tags: `replaceable`,
`replaceable_by_trees`, `enchantment_power_transmitter`
(does not block enchanting-table bookshelf power — it is in
`#replaceable`, which the transmitter tag contains),
`sword_efficient`, `mineable/axe` (speed only; no harvest
gate). Notably, unlike tall flowers, tall grass **is**
`#replaceable`: placing any block into either half destroys
the whole plant with **no drop** (Wiki, verbatim in
substance). Not pottable — there is no `potted_tall_grass`
(negative pinned against the small-flower clone).

### 1.2 Model and colour

- **Lower half**: cross plant (two diagonal quads) with
  `tall_grass_bottom`; **upper half**: cross plant with
  `tall_grass_top`. No head plane (that is sunflower only),
  no facing, no random XZ offset `[verify]` — the offset
  behaviour belongs to dry grass / small plants; do not
  clone it onto double plants without Mojang model data.
- **Tint: biome grass colour**, identical rule to short
  grass and the grass-block top (plains `#91BD59`, forest
  `#79C05A`, jungle `#59C93C`, savanna/desert `#BFB755`,
  cherry grove `#B6DB61`, pale garden `#878D76`, …), applied
  by location regardless of source. Item colour in JE is the
  fixed temperature-0.5/downfall-1.0 sample `#7CBD6B`. The
  Faithful tiles are greyscale and expect this multiply —
  measured mean RGB of opaque pixels ≈ (126,126,126) bottom
  / (150,148,150) top at 32x, (125,125,125)/(150,148,150)
  at 64x. This is **not** the foliage (leaves) colormap —
  the exact channel short grass originally got wrong.
- Outline/targeting shape is a plant box smaller than the
  cell, per half, and Wiki notes most two-block plants have
  a **disproportionately large hitbox** compared to other
  plants `[verify exact extents against decompiled
  DoublePlantBlock shapes before pinning]`; collision empty
  in both halves.

### 1.3 Placement and support — two cells, atomic

Plantable on the vegetation support set (`#supports_vegetation`
= `#substrate_overworld` + farmland): grass block, dirt,
coarse dirt, podzol, mycelium, rooted dirt, moss block, pale
moss block, mud, muddy mangrove roots, farmland (snowy
grass/podzol are the same blocks and also support). Notably
**not** sand, red sand, terracotta, gravel, stone, or leaves
— the dry-vegetation support extension is the inverse trap.
Placement requires support below the lower half **and both**
the target cell and the cell above to be replaceable, and
writes lower+upper **atomically** — no observable lone half
from player placement. Unsupported or obstructed placement
is refused, not placed-then-popped. If support is removed
or converted, the whole plant breaks and rolls its normal
loot once (§1.4). Piston push destroys both halves (push
Destroy) with the same single roll; fluid flowing into
either cell washes the plant away with the single roll;
explosion destroys it subject to explosion drop decay
(1/power). It does not need light to survive, does not grow
on its own, and is not waterloggable — water flowing in
destroys it. The upper half's survival depends on the lower
half being its partner, not on soil — a per-cell support
check cloned from ground plants pops the head immediately.

### 1.4 Breaking and loot — exactly one roll, from either half

- **Normal break (hand or any non-shears tool), either half:
  12.5% (1/8) chance of exactly 1 wheat seed**, otherwise
  nothing. Never drops the tall grass item, never drops
  short grass this way. Identical base rate to short grass.
- **Fortune** raises the count when the roll succeeds:
  Fortune I **1–3**, II **1–5**, III **1–7** seeds [Wiki;
  distribution within the range is unverified — pull the
  Mojang loot table before implementing, do not assume
  uniform; same flag as short grass].
- **Shears, either half: drops 2 short grass items**, no
  seed roll. Fortune on shears does not add seeds; the
  shears alternative wins. Silk Touch does not pay the tall
  item either — shears pay short grass, full stop; a future
  silk implementation must not sweep this block into
  self-drop.
- **Placing a block into either half** (replaceable)
  destroys the whole plant **lootless** — explicitly
  different from support-loss popping, which rolls loot.
- **Support loss / fluid wash / piston destroy**: whole
  plant removed, **one** normal loot roll (seed chance;
  shears context does not apply).
- The failure modes to pin against: two independent rows
  each with the seed arm pay **two rolls** per plant; a
  partner-cleanup routed through the normal break path
  double-pays the same way; a shears arm cloned from short
  grass pays 1 short grass instead of 2. Loot belongs to
  the plant, not the cell.

### 1.5 Bone meal — conversion in, no duplication out

- **Bone meal on short grass → tall grass** (requires the
  cell above to be replaceable `[verify exact failure
  behaviour when blocked: consumed or refused]`). This is
  the renewable creation route and the reason the block is
  farmable.
- **Bone meal on a grass block, moss block, or pale moss
  block** scatters vegetation with a chance of generating
  tall grass among short grass/flowers (configured-feature
  data; exact tries/spread/weights from Mojang data, not
  hand-tuned).
- **Bone meal on tall grass itself does nothing** — tall
  flowers duplicate, tall grass/large fern do not. Wiring
  both through one "bone meal on double plant" arm without
  the family split inverts one of them (sunflower analysis
  §1.5). Bone meal source chain: bone → 3 bone meal,
  composter (§1.7), skeleton/fish drops.

### 1.6 Generation and item source

Generates in **plains, savannas, cherry groves, meadows,
pale gardens, and lush caves**, approximately **8.6 tall
grass per chunk** (Wiki average across its biomes; per-biome
density is configured-feature data — JE `patch_tall_grass`
— not a constant to invent). As an **item**, tall grass is
obtainable in survival only from **savanna village house
chests** (1 item, 45.9% chance) — shearing pays short
grass, never the tall item. No crafting recipe produces or
consumes it.

### 1.7 Compost, sheep, other consumers

- **Compost: 50%** chance to raise composter level by 1
  (short grass 30%, fern 65%, large fern 65%, tall dry
  grass 30% — per-plant values, do not clone across the
  family).
- **Sheep grazing**: sheep eat tall grass (and short grass)
  and a sheared sheep regrows wool; babies graze more
  often, mature sheep mature 1 minute faster `[verify
  tall-vs-short preference/rate against sheep AI data]`.
- **Enchanting**: `enchantment_power_transmitter` — between
  table and shelf it does not block power. No consumer or
  identity field exists here yet.
- **Fire**: flammability 60/100, catches from lava; no fire
  engine here. **Bees**: not a flower, not bee-attractive
  (negative pinned against the tall-flower clone).

## 2. Current ZaCraftntion behaviour

- **Absent entirely.** No `zc:tall_grass` key, state, item,
  tile, props arm, or loot arm. The nearest relative,
  `short_grass` (state 621, tile 159), landed wave 21 as a
  single-cell `sapling_def` cross with exact static row and
  exact 1/8 seed loot; its tint now correctly routes
  `SHORT_GRASS | FERN → TintChannel::Grass`
  (`crates/zc-meshing/src/tiles.rs:1676`). Tall grass has no
  row to inherit any of that — and must not inherit it by
  cloning, per §0/§1.4.
- **Placement is one cell.** `try_place`
  (`crates/zc-sim/src/interaction.rs`) resolves one
  `place_pos`, checks replaceable + support gates
  (`is_sapling`, `is_ground_plant`, wheat), and writes one
  `BlockEdit`. There is no two-cell write, no upper-cell
  obstruction check, no atomicity. Beds/doors need the same
  seam; tall grass is a simple customer (no facing, no BE).
- **Ground-plant machinery is range-hardcoded.**
  `is_ground_plant` is the contiguous range `621..=642`
  (`crates/zc-registry/src/builtin.rs:3206`); appended tall
  grass states fall outside it and silently miss the
  placement gate, behaviour dispatch, and pop logic unless
  the predicate becomes descriptor-driven — the
  silent-arm-loss class already hit in waves 23–25. The
  dry-plant exception is likewise hardcoded state ids
  `623 | 625` in both sim and behaviour; tall grass must
  **not** join that exception (no sand support, §1.3).
- **Support predicate is a soil subset.**
  `sapling_can_survive_on` (`builtin.rs:1657`) covers dirt,
  grass, snowy grass, coarse dirt, podzol, snowy podzol,
  muddy mangrove roots, mud. Mycelium, rooted dirt, moss,
  pale moss, and farmland blocks have since landed in the
  registry but have not joined the predicate, so even
  short grass pops off them today; tall grass placement
  must use the completed vegetation predicate, shared by
  placement and survival so the two never disagree.
- **Support pop is delay-1 and lootless.**
  `step_ground_plant` (`crates/zc-behavior/src/lib.rs:815`)
  checks soil below and pops to air, dropping only a stick
  for dead bush; the seed roll needs an RNG/drop-roll
  channel `BehaviorOutcome` does not have. For tall grass
  the check is also structurally wrong per-cell (§1.3):
  the upper half's "below" is the lower half, not soil.
- **Loot engine has the seed arm but no context.**
  `resolve_loot` (`crates/zc-items/src/lib.rs:991`) pays
  `"zc:short_grass" | "zc:fern"` → `next_bounded(8) == 0` →
  1 `zc:wheat_seeds`, ignoring `held` entirely. There is
  **no shears item** (`ToolTag::Shears` exists registry-side
  only), no Fortune/Silk enchantment context anywhere, and
  no tall grass arm — so the 2× short grass shears identity
  is unrepresentable, not merely unwired.
- **Meshing is one cross tile per cell.** Cross shape emits
  two diagonal quads with the cell's single tile
  (`tile_for_face`); there is no per-half tile pair, and
  meshing/physics targeting extents are duplicated tables
  (Cross targeting box 0.125..0.875 × full height in
  `crates/zc-physics/src/shapes.rs`). Two states with two
  tiles fit the existing cross path — tall grass needs no
  head-plane geometry — but each half must resolve its own
  tile and both must take `TintChannel::Grass`.
- **Bone meal is inert.** `zc:bone_meal` exists as a
  material item (plus 9→bone-block recipe); there is no
  use-on-block seam (`try_place` hard-codes the lever
  toggle), no sneak-bypass, so short→tall conversion and
  grass/moss scatter are inexpressible today.
- **No generation, sheep, compost, or chest loot.**
  `zc-terrain` emits no vegetation scatter and has no
  savanna/cherry-grove/meadow/pale-garden/lush-cave biomes;
  no sheep entity or grazing; composter studied only, no
  item-side compost field for plants (leaves-descriptor
  `compost` is the only compost data in tree); no village
  structures or chest loot tables. Until those land the
  block is creative/`/give`-fed — labelled, not faked.
- **Fluids/piston/explosion**: flow only enters air cells,
  so water is blocked by plants instead of washing them
  away with loot; piston `Poppable` destroys to air with
  no loot channel; TNT destroys (blast 0) with no
  loot/decay model. All three must remove **both** halves
  and roll once for tall grass.
- **Tests**: zero tests name tall grass (it does not exist)
  and zero name short grass/ground plants either — the
  sibling template itself is unpinned.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|-----|----------|----------|
| 1 | No states/item/tiles/props — block absent entirely | Identity | XS row once descriptor exists |
| 2 | No two-cell atomic placement (support + headroom + both cells) | Identity | M (shared seam with beds/doors/double plants) |
| 3 | No partner cleanup — break/support/piston/fluid must clear both halves, one loot roll | Identity | M (immediate-update seam + loot-roll channel) |
| 4 | Loot context absent — no shears item (2× short grass), no Fortune counts, pop/wash/piston lootless | Identity consumer | S–M (shears + held/enchant context in `resolve_loot`) |
| 5 | Bone meal inert — no short→tall conversion, no grass/moss/pale-moss scatter | Loop blocker | M (use-on-block seam + feature scatter) |
| 6 | No generation (`patch_tall_grass`, ~8.6/chunk) and no savanna-chest item source | Loop blocker | M (vegetation scatter + biomes/structures) |
| 7 | `is_ground_plant` range `621..=642` + hardcoded dry ids — appended states silently excluded | Silent-loss trap | S (descriptor predicate) |
| 8 | Support predicate missing mycelium/rooted dirt/moss/pale moss/farmland | Behaviour bug (family-wide) | XS (complete the soil set once) |
| 9 | Per-half tiles + grass tint on both halves; item colour `#7CBD6B`; outline extents `[verify]` | Cosmetic | XS with rows; per-biome tint later |
| 10 | Compost 50%, sheep grazing, fire spread, explosion decay, enchanting transmitter | Deferred consumers | each with its system; values recorded here |
| 11 | Zero pin tests for the plant family | Drift risk | pin list §4 |

## 4. Plan (dependency order)

1. **Double-plant descriptor** (registry, shared with
   sunflower/lilac/rose_bush/peony/large_fern): key,
   lower/upper state pair, tiles per half (tall grass 2),
   tint mode (grass for tall grass/large fern vs
   pre-coloured tall flowers), loot mode (seed-roll +
   shears-2×-short for tall grass; self-drop for tall
   flowers), replaceable flag (true here, false for tall
   flowers), compost chance (50), bone-meal mode
   (convert-from-short, never duplicate). Replace the
   `621..=642` range predicate with descriptor membership
   and complete the vegetation soil predicate (gap 8) in
   the same wave. Pin: every descriptor row resolves item
   + tiles in both packs; tall grass tint == Grass on both
   halves; map 7; replaceable true.
2. **Rows + static props** (registry/items/meshing):
   2 states (default lower), stack-64 item, 2 Faithful
   tiles copied to both packs, props from the grass arm
   (blast 0, map 7, Grass sound, ignite 60 / burn 100,
   push Destroy, spawn_surface false, replaceable true),
   `drop = None` with loot owned by step 3 — never a
   per-half schema drop. Creative-fed interim, labelled.
3. **Two-cell placement + partner cleanup + single loot
   roll** (sim + behaviour, the shared immediate-update
   seam): placement checks support + both cells replaceable
   and writes both halves in one edit batch; breaking
   either half, support loss, piston destroy, and fluid
   wash remove both and roll loot exactly once through
   `resolve_loot` (seed arm `next_bounded(8) == 0`, bound
   pinned against leaves' 20 / jungle 40); block
   replacement into either half stays lootless (different
   path, no roll intent). Pin tests: obstructed upper cell
   refuses; unsupported soil (sand/stone) refuses; break
   upper rolls once and clears lower; break lower rolls
   once and clears upper; support removal rolls once;
   replacement pays nothing; no lone half reachable via
   player action.
4. **Shears + loot context** (shared with short
   grass/fern/leaves/cobweb): shears item (stack 1,
   durability 238), held-tool branch in `resolve_loot` —
   shears on either half → 2 `zc:short_grass`, no seed
   roll; Fortune counts 1–3/1–5/1–7 land with enchantments
   after the loot-table distribution is pulled, not
   guessed. Pin: shears pay exactly 2, hand pays seed-roll
   only, silk pays no tall item.
5. **Bone-meal use seam** (when it lands for
   hoe/strip/bone-meal generally): bone meal on short
   grass converts to tall grass atomically (headroom rule
   per §1.5 `[verify]`); bone meal on grass/moss/pale-moss
   scatters vegetation reusing step 6's feature code;
   bone meal on tall grass itself is a no-op — pin the
   negative against tall-flower duplication.
6. **Generation + consumers** (systems, recorded
   deferrals): `patch_tall_grass` scatter in
   plains/savanna/cherry-grove/meadow/pale-garden/lush-cave
   biomes as they land (densities from Mojang
   configured-feature data); savanna village chest loot
   (1 @ 45.9%) with structures; compost 50% with composter
   + item compost field; sheep grazing; per-biome grass
   tint (channel fixed in step 1 makes it a value change);
   enchanting transmitter flag with the table.

`--` recommended after steps 1–3 + pin tests land, with
shears/bone-meal/generation/compost/sheep as named
deferrals — or held until steps 4–6 make the seed/shears
loop playable (owner Q1). Never `--` for a single-cell
cross clone or two independent rows.

## 5. Clone traps pinned

- **Short grass clone**: one state, one tile, shears pay
  itself ×1, compost 30% — tall grass is two states, two
  tiles, shears pay short grass ×2, compost 50%, and its
  item is chest-loot only.
- **Tall dry grass clone**: that block is deliberately
  one-cell despite the name, pre-coloured, map 18, sand/
  terracotta support, no seed roll. Tall grass is the
  opposite on every axis: two-cell, greyscale + grass
  tint, map 7, dirt-family support only, seed roll.
- **Tall flower clone**: self-drop from either half,
  bone-meal duplication, not replaceable, bee-attractive,
  compost 65% — tall grass is seed/shears loot, no
  duplication, replaceable, not a flower, compost 50%.
- **Per-cell loot**: two halves × seed arm = two rolls.
  Loot is per-plant, exactly once (§1.4).
- **Dry-support sweep**: joining the `623 | 625` sand
  exception would let tall grass stand in deserts;
  support is `#supports_vegetation` only.
- **Tint channel**: grass, not foliage, on **both** halves
  and the item (`#7CBD6B`); the bottom/top tiles are
  greyscale (measured §1.2), so no tint renders grey and
  foliage tint renders the wrong green.
- **Waterlogged**: not in Java; do not allocate extra
  states for it. **Fuel**: 0, not dead bush's 100.
  **Pottable**: no. **Silk self-drop**: no.

## 6. Owner questions

1. `--` criteria: after descriptor + two-cell placement +
   partner cleanup with single roll (steps 1–3), or held
   until shears + bone-meal conversion + generation make
   the loop playable? The block's identity is mostly its
   loop, so holding is defensible.
2. Batch the whole double-plant family in one descriptor
   wave (sunflower/lilac/rose_bush/peony/large_fern with
   tall grass), or land tall grass + large fern first as
   the tinted seed-loot pair? Batching amortises the
   two-cell seam; the loot/bone-meal split (§5) must be
   descriptor data either way.
3. Creative-fed interim acceptable until generation/chest
   loot, as with other vegetation rows?

## 7. Uncertainty flagged, not invented

- Fortune seed-count distribution within 1–3/1–5/1–7
  (Wiki ranges only); means not asserted.
- Exact outline/targeting extents per half (Wiki:
  disproportionately large hitbox); ours would be
  sapling-derived until decompiled shapes are pulled.
- Random XZ offset on double plants `[verify]` — assumed
  absent; do not clone dry-grass offset without model data.
- Bone meal on short grass with blocked cell above:
  consumed vs refused; grass/moss/pale-moss scatter
  weights per biome.
- Per-biome generation density behind the ~8.6/chunk
  average; configured-feature data required.
- Sheep grazing preference/rate for tall vs short grass.
