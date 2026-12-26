# sunflower — deep analysis and exact-parity plan

Block: `minecraft:sunflower`. ZaCraftntion: **absent entirely** —
no state, item, tile, recipe, or behaviour arm names it
(`grep -rin sunflower crates/` is empty; only
`docs/blocks/BLOCK-LIST.md` line 576 lists it, unmarked).
Allocation needed, counts only, no ids claimed:
**2 states / 1 item / 4 tiles**. All four Faithful tiles
verified present in both local clones (`sunflower_bottom`,
`sunflower_top`, `sunflower_front`, `sunflower_back`, f32+f64,
single frame, no animated strip), none bundled in the packs.
Analysed against the tree at `9a4a63b` (registry 916 states,
tiles 451/1024, studied 493/1168).

Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps
(block/item/recipe rows read directly), Minecraft Wiki
`Sunflower` (map colour, flammability, compost, bone-meal
duplication, generation, support list). Conflict order:
official > structured dump > Wiki. The dump carries no map
colours, flammability, compost, or duplication data, so those
are Wiki-sourced.

## 0. Verdict in one paragraph

Sunflower is **the proving case for the double-plant family**
(sunflower/lilac/rose_bush/peony/tall_grass/large_fern/
pitcher_plant — all `half=lower/upper`, all absent here), and
it is the family's hardest member because its head is not a
cross: the upper half carries a flat east-facing head plane
(front texture east, back texture west) on top of the stem
cross. Nothing it needs exists yet: **two-cell atomic
placement** (`try_place` writes exactly one cell), **partner
cleanup** (breaking/support-loss/piston/fluid on either half
must remove both and drop exactly one item), **east-facing
head geometry** (meshing emits one cross tile per cell; there
is no per-half tile selection, no oriented plane, no
front/back pair), and its two identity consumers — **bone-meal
duplication** (bone meal item exists but is inert; no
use-on-block seam) and **2 yellow dye** (dye item + recipe
engine exist, this recipe does not). A single cross-plant row
cloned from dandelion would fake parity in exactly the way
the candle/lever inset boxes did. Land it as the double-plant
descriptor's first row, not solo. `--` after two-cell
placement + partner cleanup with single-drop + head geometry
+ dye recipe, with bone-meal duplication, compost, bees, and
sunflower-plains generation as recorded system deferrals.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified, identical in 26.1 (block 557, states
12915–12916) and 1.21.11 (block 555, states 12713–12714):
**2 states**, one property `half` ∈ {upper, lower}, default
state is **lower** (12916/12714 — note the dump lists values
upper-first; allocation order must not assume lower is the
first state id). Item id 525 (26.1) / 524 (1.21.11), stack 64.
Hardness **0.0**, resistance **0.0**, filterLight **0**,
emitLight 0, transparent, boundingBox `empty` (no collision),
drops `[525]` (itself). No `waterlogged` state in Java
(Bedrock clone trap — do not allocate it), no `facing` state:
the head's east orientation is baked into the model, not a
property, and does not turn to follow the sun.

Wiki infobox: renewable yes, broken instantly by hand or any
item (0.05 s, 1 tick), blast 0, not luminous, transparent,
flammable JE (encourage 60; burn odds 100 as landed for the
small-flower arm `[verify]` against the fire table), catches
fire from lava, **map colour 7 PLANT** (green on maps — not
yellow; the dye-colour/map-colour conflation wave 22 already
made once), sound type `grass`, note-block instrument harp.
Push reaction Destroy. Fuel 0. No XP. Tags include `flowers`,
`tall_flowers`, `bee_attractive`, `replaceable_by_trees`,
`enchantment_power_transmitter` (does not block
enchanting-table bookshelf power); **not** in
`minecraft:replaceable` — you cannot place a block through
either half. **Not pottable** (tall flowers have no
`potted_*` form — negative pinned against the small-flower
clone).

### 1.2 Model — the part that is not a cross plant

- **Lower half**: cross plant (two diagonal quads) with
  `sunflower_bottom` (stem + leaves), pre-coloured, **no
  biome tint**.
- **Upper half**: stem cross with `sunflower_top` **plus** a
  vertical head plane on the east side of the cell:
  `sunflower_front` facing east, `sunflower_back` facing
  west. The head always faces east regardless of placement
  direction, biome, or time of day.
- Outline/targeting shape is a plant box smaller than the
  cell, per half `[verify exact extents against decompiled
  DoublePlantBlock shapes before pinning]`; collision empty
  in both halves. Random XZ offset: tall flowers do **not**
  get the small-plant random offset `[verify]` — do not clone
  the dry-grass offset behaviour.

Four tiles is the family maximum (lilac/rose/peony need 2:
bottom/top crosses; tall_grass/large_fern 2, tinted). Any
descriptor that assumes one tile per half breaks on this row.

### 1.3 Placement and support — two cells, atomic

Plantable on the dirt-family support set (grass block, dirt,
coarse dirt, rooted dirt, farmland, podzol, mycelium, moss
block, mud, muddy mangrove roots) `[verify list against
current Wiki]`. Placement requires **both** the target cell
and the cell above to be replaceable (air/fluid-free in
practice; the upper cell must not be obstructed), support
below the lower half, and writes lower+upper **atomically** —
there is no observable state with only one half from player
placement. Placement against a wall/ceiling click still
roots at the clicked cell per normal plant rules; it never
hangs. If support is removed or converted, the whole plant
breaks and **drops one sunflower**. Piston push destroys
both halves with the same single drop. Fluid flowing into
either cell washes the plant away with single drop.

### 1.4 Breaking and loot — exactly one, from either half

Breaking **either** half (hand, any tool, shears — no shears
alternative, that is tall grass) drops exactly **1 sunflower
item** and removes the partner half with no second drop.
Explosion likewise (subject to explosion drop decay).
Fortune/Silk Touch change nothing. The failure mode to pin
against: a naive two-row landing where each half has
`drop = zc:sunflower` pays **two** items per plant, and a
partner-cleanup that runs through the normal break path
double-pays the same way. Loot belongs to the plant, not
the cell.

### 1.5 Bone-meal duplication — the renewable loop

Using **bone meal on a sunflower drops one additional
sunflower item** (tall flowers duplicate; they do not grow
taller, and the placed plant is unchanged). This is the
family's renewal identity and the reason sunflower plains
are a dye farm. Negatives: bone meal does not duplicate
small flowers (it spreads them via grass-block mechanics),
does not work on tall_grass/large_fern (those grow from
their short forms instead — opposite direction), and the
duplicated item pops as an entity, it is not placed.
`[verify]` whether targeting the upper half also duplicates
in current Java before pinning the use seam.

### 1.6 Yellow dye ×2 — the headline consumer

Dump-verified recipe, both versions: **1 sunflower →
2 yellow_dye**, shapeless, inventory-grid legal. Sibling
sources: dandelion → 1, golden_dandelion → 1, wildflowers
→ 1 (absent). The ×2 is the point — sunflower is the best
yellow-dye source in the game, which is why duplication
(§1.5) matters economically. Here `zc:yellow_dye` already
exists as a material item and the dandelion/poppy dye
recipes already landed, so this recipe is landable the day
the item row exists; dyeing consumers (wool etc.) remain
their own systems.

### 1.7 Compost, bees, generation

- **Compost: 65%** chance to raise composter level (tall
  flowers sit in the 65% tier with small flowers) `[verify]`.
  No composter block behaviour and no item-side compost
  field exist here (leaves-descriptor `compost` is the only
  compost data in tree).
- **Bees**: `bee_attractive`; bees pollinate sunflowers like
  other flowers. No bees, hives, or flower-identity field
  exist (only leaves-descriptor `is_flower`).
- **Generation**: sunflower plains biome (dense sunflower
  patches) and flower-forest/meadow flower placement.
  Terrain has zero vegetation and no sunflower-plains biome,
  so until generation lands the block is creative-fed —
  labelled, not faked. Wandering-trader sale `[verify]`
  is the other survival source in Java.

## 2. Current ZaCraftntion behaviour

- **Absent entirely.** No `zc:sunflower` key, state, item,
  tile, recipe, or props arm. The 17 small flowers/mushrooms
  landed wave 22 (states 626–642) as single-cell
  `sapling_def` crosses; no tall plant of any kind exists.
- **Placement is one cell.** `try_place`
  (`crates/zc-sim/src/interaction.rs`) resolves one
  `place_pos`, checks replaceable + support gates
  (`is_sapling`, `is_ground_plant`, wheat), and writes one
  `BlockEdit`. There is no two-cell write, no upper-cell
  obstruction check, no atomicity, and no clicked-face form
  selection. Beds/doors need the same seam; sunflower is
  its simplest customer (no facing, no BE, no sleep).
- **Ground-plant machinery is range-hardcoded.**
  `is_ground_plant` is `621..=642` (`builtin.rs:3193`);
  appending sunflower states outside that range silently
  excludes them from placement gate, behaviour dispatch
  (`zc-behavior/src/lib.rs:408,498,635`), and pop logic
  unless the predicate becomes descriptor-driven. This is
  the silent-arm-loss class already hit in waves 23–25.
- **Support pop is delay-1 and lootless.**
  `step_ground_plant` (`zc-behavior/src/lib.rs:815`) checks
  soil below and pops to air, dropping only a stick for
  dead bush (623); flowers drop nothing on pop where
  Minecraft drops the flower. For sunflower the check is
  also structurally wrong: the upper half's "below" is the
  lower half, not soil, so a cloned arm pops the head
  immediately, and the lower half popping leaves a floating
  head until its own tick.
- **Meshing is one cross tile per cell.** Cross shape emits
  two diagonal quads with the cell's tile; there is no
  per-half tile pair, no oriented east plane, no front/back
  texture pair, and meshing/physics extents tables are
  duplicated. The head plane is a small case of the
  multi-box/custom-model wave (lever/candle/stairs class),
  but simpler: one axis-aligned plane, no rotation state.
- **Bone meal is inert.** `zc:bone_meal` exists as a
  material item; there is no use-on-block seam at all
  (`try_place` hard-codes the lever toggle), no sneak-bypass,
  so duplication — and every other held-item use — is
  inexpressible today.
- **Dye chain is half-ready.** `zc:yellow_dye` item and
  shapeless recipe engine exist; only the sunflower item
  row and the ×2 recipe are missing.
- **No generation, bees, compost, or flower identity.**
  Terrain places no vegetation; no bee entity; composter
  studied only; no general `is_flower`/bee-attractive field
  on `BlockProps`.

## 3. Gap table

| # | Aspect | Minecraft | ZaCraftntion | Severity |
|---|--------|-----------|--------------|----------|
| G1 | States/item/tiles | 2 half states, 1 item, 4 tiles | absent entirely | identity |
| G2 | Placement | two-cell atomic, upper-cell + support gate | one-cell `try_place`, no partner write | identity |
| G3 | Partner cleanup | break/support/piston/fluid removes both, drops 1 | delay-1 lootless pop, per-cell only | identity |
| G4 | Head geometry | east front/back plane + stem cross (upper) | single cross tile per cell | identity (visual) |
| G5 | Loot | exactly 1 from either half, any method | schema drop would pay per-cell (2×) | correctness trap |
| G6 | Bone-meal duplication | +1 item entity, plant unchanged | bone meal inert, no use seam | identity consumer |
| G7 | Yellow dye | 1 → 2, shapeless | dye item exists, recipe absent | landable now* |
| G8 | Static row | 0/0, map 7, 60/100, Destroy, not replaceable | no row; small-flower arm is the template | XS once rows land |
| G9 | Compost 65% / bees | composter tier, bee-attractive | no composter behaviour, no bees/field | system deferral |
| G10 | Source | sunflower plains, trader `[verify]` | no vegetation generation; creative-fed | system deferral |
| G11 | Predicate ranges | descriptor identity | `is_ground_plant` hardcoded 621..=642 | silent-loss trap |

\* landable the day the item row lands; nothing else blocks it.

## 4. Dependency-ordered plan

1. **Double-plant descriptor first** (registry): family rows
   for sunflower/lilac/rose_bush/peony/tall_grass/large_fern
   (pitcher_plant later — it has a crop parent): key, lower/
   upper state pair, tiles per half (sunflower 4, others 2),
   tint mode (grass-tinted tall_grass/large_fern vs
   pre-coloured flowers), loot mode (self vs shears-only
   tall grass/fern vs seeds), dye recipe, compost chance.
   Replace the `621..=642` range predicate with descriptor
   membership so appended states cannot silently fall out
   of placement/pop dispatch (G11). Pin: every descriptor
   row resolves item + tiles in both packs.
2. **Rows + static props** (registry/items/meshing tiles):
   2 states (default lower), item, 4 Faithful tiles copied
   to both packs, props from the small-flower arm (map 7,
   60/100, Destroy, not replaceable, spawn_surface false),
   drop = self on the **lower** half only as the interim
   single-pay guard until step 3 owns loot (G5). Recipe
   1 → 2 yellow dye lands here (G7).
3. **Two-cell placement + partner cleanup** (sim + behaviour,
   the shared immediate-update seam): placement checks
   support + both cells replaceable, writes both halves in
   one edit batch; breaking either half, support loss,
   piston destroy, and fluid wash remove both and drop
   exactly one item. This is the same seam beds/doors/
   container spill need — sunflower proves it without
   facing/BE complications. Pin tests: obstructed upper
   cell refuses; break upper pays 1 and clears lower;
   break lower pays 1 and clears upper; support removal
   pays 1; no state reachable with a lone half via player
   action.
4. **Head geometry** (meshing + physics extents, one shared
   table): lower = bottom cross; upper = top cross + east
   head plane (front east, back west), cutout, no tint.
   Targeting box per half from the same extents source —
   do not add a third copy of the extents table. Visual
   verdict on Vega is Marwan's; do not claim the head reads
   correctly from tile counts.
5. **Bone-meal duplication** (use-on-block seam, when it
   lands for hoe/strip/bone-meal generally): bone meal on
   sunflower (half targeting per §1.5 `[verify]`) consumes
   one bone meal in Survival, spawns one sunflower item
   entity, plant unchanged. Family rows share the arm;
   tall_grass/large_fern explicitly excluded.
6. **Consumers/source** (systems, recorded deferrals):
   compost 65% with composter + item compost field;
   bee-attractive identity field with bees; sunflower-plains
   biome + vegetation generation; wandering trader.
   Creative-fed until then, labelled in the wave report.

`--` recommended after steps 1–4 + dye recipe land with pin
tests, bone-meal duplication/compost/bees/generation as
named deferrals — or held until step 5 if Marwan wants the
renewal loop inside `--` criteria (owner Q2). Never `--`
for a single-cell cross clone.

## 5. Clone traps pinned

- **Dandelion clone**: one state, one tile, pottable,
  stew ingredient — sunflower is none of those. It is also
  not a suspicious-stew flower.
- **Tall dry grass clone**: that block is deliberately
  one-cell despite the name; sunflower is genuinely
  two-cell. The two "tall" plants are opposite shapes.
- **Per-cell loot**: two halves × schema drop = 2 items.
  Loot is per-plant (§1.4).
- **Map colour**: 7 PLANT, not yellow/dye colour.
- **Head facing**: east always, baked in model; no facing
  state, no sun tracking, no placement-direction dependence.
- **Waterlogged**: not in Java; do not allocate a third/
  fourth state for it.
- **Bone meal direction**: duplicates tall flowers; grows
  short grass/fern into tall forms. Wiring both through one
  "bone meal on plant" arm without the family split inverts
  one of them.
- **Tint**: pre-coloured tiles, no biome tint — inverse of
  tall_grass/large_fern, which are greyscale + grass tint.

## 6. Owner questions

1. Land sunflower alone as the double-plant proving case, or
   batch the whole 6-member family (lilac/rose/peony/
   tall_grass/large_fern) in one descriptor wave? Batching
   amortises the two-cell seam; solo proves it cheaper.
2. `--` criteria: is bone-meal duplication (the renewal
   identity) required, or a named deferral like compost/
   bees/generation?
3. Creative-fed interim acceptable until sunflower-plains
   generation, as with other vegetation rows?
