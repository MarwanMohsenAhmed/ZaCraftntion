# Peony — deep analysis

Block: `minecraft:peony`. ZaCraftntion: **absent entirely**
(no state, item, tile, recipe, or behaviour; `grep peony
crates/` is empty, BLOCK-LIST entry unmarked) and it is a
**two-block tall flower**, not a one-cell cross plant:
dump-verified identical in 26.1 (block 560, states
12921–12922) and 1.21.11 (block 558, states 12719–12720) —
**2 states** (`half=upper|lower`, default lower),
hardness/blast **0/0**, transparent, `filterLight 0`,
emission 0, empty collision, stack 64, self-drop.
Allocation: **2 states / 1 item / 2 tiles**
(`peony_bottom` + `peony_top`, both verified single-frame
in Faithful f32 32×32 and f64 64×64, no `.mcmeta` — no
cropping). Registering one cross state with the top tile
would fake parity and lose the identity.

## 1. Minecraft spec (Java)

- **Family**: one of six `DoublePlantBlock`s (sunflower,
  lilac, rose bush, peony, tall grass, large fern), all
  `half=upper|lower`, all absent here. Peony/lilac/rose
  bush/sunflower are the tall *flowers* (self-drop, dye,
  bees); tall grass/large fern drop nothing/seeds — do not
  clone loot across the six. Sibling analyses:
  `lilac.md`, `rose_bush.md`, `sunflower.md` share the
  machinery; peony's deltas are dye colour and generation.
- **Placement is atomic two-cell**: placing the item writes
  `lower` in the clicked cell and `upper` above it; both
  cells must be replaceable and the lower cell needs valid
  soil below. Refused (not placed-then-popped) if the upper
  cell is blocked, at world ceiling, or soil invalid.
  Support = standard flower dirt set (grass, dirt, coarse
  dirt, rooted dirt, farmland, podzol, mycelium, moss,
  pale moss `[verify]`, mud, muddy mangrove roots); not
  sand/stone/leaves.
- **Partner integrity**: breaking either half removes the
  other half in the same edit; the drop is **exactly one**
  peony item total (never two, never zero in survival by
  hand/any tool; shears/Silk/Fortune change nothing).
  Support loss under the lower half pops the whole plant
  with the same one-item drop. Piston push reaction
  Destroy (piston extending into either half destroys the
  plant, drops one item `[verify]` upper-half case);
  washed away by water likewise. Not `#replaceable`.
- **Static row**: map colour **7 PLANT** (not pink dye
  colour — the wave-22 small-flower trap), grass sound,
  harp instrument, flammable 60/100 `[verify]` burn odds,
  no lava ignition `[verify]`, no biome tint (pre-coloured
  tiles), cross model per half (bottom tile lower, top tile
  upper), no collision either half.
- **Pink dye**: 1 peony → **2 pink dye**, shapeless,
  inventory-grid legal — the tall-flower doubling (small
  flowers give 1; pink tulip gives 1 pink). Clone traps:
  lilac/allium give *magenta*, not pink; do not clone dye
  colour or count across siblings.
- **Bone meal identity**: bone meal used **directly on a
  placed peony drops a copy of the peony item** (consumes
  the bone meal, plant unchanged) — the tall-flower
  duplication farm. This is the exact inverse of small
  flowers, where bone meal on the flower does nothing in
  Java. Bone meal on grass can also scatter peonies in
  flower-forest/birch contexts `[verify]` gradient rules.
- **Generation**: flower forest and birch forest
  `[verify]` exact biome list (incl. old-growth birch)
  and patch parameters against Mojang configured-feature
  data; siblings diverge (sunflower = sunflower plains,
  lilac/rose bush add forest `[verify]`); never transcribe
  prose densities. Renewable via bone meal regardless.
- **Composter 65%** (flower tier). **Bees**:
  `bee_attractive` — pollination, item leads/breeds/grows
  bees, counts for the 5% bee-nest sapling roll.
  `enderman_holdable`, `sword_efficient` `[verify]` tags.
- **Negatives pinned**: cannot go in a flower pot (no
  `potted_peony` — tall flowers excluded); not a suspicious
  stew ingredient; no fuel/brewing/smelting use; wandering
  trader may sell it `[verify]` offer.

## 2. Current ZaCraftntion behaviour

- **Nothing registered**: no `zc:peony` state/item/tile;
  creative inventory, `/give`, and dye chain cannot reach
  it. Small flowers (626–642) exist as one-state
  `sapling_def` crosses with the correct shared props arm
  (map 7, Grass, 60/100, push Destroy, not replaceable) —
  that arm is the right row for peony too, but the host
  shape is wrong: one state, one tile.
- **Placement is one-cell**: `try_place` in
  `crates/zc-sim/src/interaction.rs` writes exactly one
  `BlockEdit`; there is no two-cell atomic placement, no
  upper-cell replaceable check, no partner cleanup on
  break. Same seam beds/doors need.
- **Support/pop**: `is_ground_plant` covers 621–642 only
  (`crates/zc-registry/src/builtin.rs`); `step_ground_plant`
  (`crates/zc-behavior/src/lib.rs`) checks soil below and
  pops **lootless** (dead bush stick excepted) on a delay-1
  schedule — wrong for peony twice (partner half would
  linger; drop must be one item). Support set
  `sapling_can_survive_on` is the landed dirt subset + mud
  (farmland/rooted dirt/mycelium/moss not yet in set).
- **Consumers absent**: no pink dye item/recipe
  (`grep pink_dye crates/` empty; only yellow/red dyes
  landed), bone meal item exists but no use-on-block seam
  (duplication inexpressible), no vegetation generation
  (terrain biomes Ocean/Plains/Forest/Desert/RockyHills,
  zero vegetation — no flower/birch forest at all), no
  composter/item compost field for flowers, no bees, no
  `is_flower` field outside the leaves descriptor, no
  instrument field. Cross meshing itself is ready (diagonal
  cutout quads, no tint) — each half is an ordinary cross.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States/item/tiles | 2 (`half`) / stack 64 / bottom+top | absent | allocation 2/1/2 |
| Placement | atomic two-cell, soil + headroom gate | one-cell `try_place` | **identity gap** (bed/door seam) |
| Break/pop | either half → both gone, exactly 1 item | lootless delay-1 pop, no partner | partner cleanup + drop |
| Static row | 0/0, map 7, grass, 60/100, Destroy | small-flower arm already correct | reuse arm, two keys |
| Pink dye | 1 peony → 2, off-table | no pink dye at all | XS once item lands |
| Bone meal | on plant → drops copy (farm) | item inert, no use seam | system; inverse-of-small-flower trap |
| Generation | flower forest/birch `[verify]` | no vegetation/biomes | survival source absent |
| Compost/bees | 65%; pollinate/breed/nest roll | none | consumer systems |
| Pot/stew | neither (negatives) | neither | pin, don't invent |

## 4. Plan (dependency-ordered, counts only)

1. **Two-cell plant descriptor** shared by all six double
   plants (2 states each = 12 states family-wide; peony
   slice 2 states / 1 item / 2 tiles): keys
   `zc:peony/lower|upper` (variant-key drop convention
   already drops base item), small-flower props arm reused,
   cross meshing per half with bottom/top tiles, item
   places lower state.
2. **Atomic placement + partner cleanup** in `zc-sim` /
   behaviour: placement validates soil below lower +
   replaceable lower and upper, writes both cells or
   refuses; breaking/popping/piston-destroying either half
   removes both and drops exactly one item (immediate
   neighbour-update seam; delay-1 cleanup is
   observable-wrong). Pin tests: blocked headroom refused,
   ceiling refused, break upper → both gone + 1 drop,
   break lower → same, support loss → both gone + 1 drop,
   never 2 drops.
3. **XS consumers**: pink dye item + 1 peony → 2 recipe
   (`needs_table: false`); extend support set as
   farmland/rooted dirt/mycelium/moss arms land.
4. **Systems as they land**: bone-meal use-on-block with
   tall-flower duplication (copy drops, plant unchanged —
   pinned against the small-flower no-op); vegetation
   generation for flower forest/birch from Mojang feature
   data `[verify]`, bone-meal grass scatter reusing it;
   composter 65 + item compost field; bees/`is_flower`;
   instrument field (harp); trader offer `[verify]`.

## 5. Owner questions

- Land peony with the other five double plants in one
  descriptor wave (12 states; tall grass/large fern loot
  diverges), or as a later slice after a lilac proving
  case?
- `--` recommended held until atomic placement + partner
  cleanup + one-item drop + dye recipe land, with bone
  meal/generation/bees as named deferrals — or stricter,
  held for a survival source?
- Interim creative-only landing acceptable (registration
  first, systems later), labelled as such?
