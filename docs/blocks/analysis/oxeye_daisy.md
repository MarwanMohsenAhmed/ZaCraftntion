# Oxeye Daisy — deep analysis

Block: `minecraft:oxeye_daisy` (small flower, Java). ZaCraftntion:
**already registered** in the wave-22 flower family — 1 state /
1 item / 1 tile allocated; every consumer (dye, stew, banner
pattern, bee, generation, bonemeal, pot) is absent. Allocation
needed, counts only: **0 new states / 0 new items / 0 new tiles**
for the block itself (`potted_oxeye_daisy` is a separate
BLOCK-LIST entry, not counted here; light-gray dye and flower
charge banner pattern items are consumer-system counts, §4).
Dump-verified identical row in 26.1 (block 168, state 2332,
item 241) and 1.21.11 (block 167, state 2131, item 240).
Faithful tile verified present in both local packs and both
sparse clones (`oxeye_daisy.png`, f32/bundled-32x 32×32 RGBA,
f64/bundled-64x 64×64 palette; `.png.mcmeta` in both clones is
`mipmap_strategy: strict_cutout` only — single frame, not an
animated strip, no cropping needed).

## 1. Minecraft spec (Java, Wiki semantics)

- **Identity**: an ordinary small flower decoration whose value
  is entirely in its consumers: one of three light-gray dye
  flowers, the Regeneration suspicious-stew flower, the flower
  charge banner pattern ingredient, a bee flower, and a plains /
  sunflower plains / flower forest / meadow generation flower.
  Renewable (generation + bonemeal routes below).
- **1 state**: no block properties (no facing, age, or
  `waterlogged`); tags `#flowers` + `#small_flowers` (block and
  item). Cross model, transparent (`filterLight` 0), empty
  bounding box / no collision, emission 0, stack 64.
- **Static row**: hardness **0**, blast resistance **0**, any
  tool / by hand, breaks effectively instantly (dump:
  `diggable: true`, no `harvestTools`). Flammable JE ignite
  60 / burn 100 `[verify]` against dump; does not catch fire
  from lava `[verify]`.
- **Drops**: itself, always (dump `drops: [oxeye_daisy item]`),
  with any item or by hand. Shears and Silk Touch are
  irrelevant — no shears-only or silk-only branch to clone,
  Fortune changes nothing. Also drops itself when washed away
  by water, broken by a piston extending/pushing into its cell,
  or popped by support loss; broken by lava it drops nothing
  `[verify]`. Explosion drop decay `[verify]`.
- **Support** (plantable on): grass block, dirt, coarse dirt,
  rooted dirt, farmland, podzol, mycelium, moss block, pale
  moss block, mud, muddy mangrove roots — the standard
  small-flower dirt-tag set, farmland included `[verify]` exact
  tag membership in dump. Not `#replaceable` (placing a block
  into its cell does not silently overwrite it; grass behaviour
  is the wrong clone). No light-level survival rule for small
  flowers in Java `[verify]` — do not clone the mushroom
  light rule or Bedrock-flavoured claims.
- **Map colour**: **7 PLANT** — not white / light gray; the
  white petals and its dye colour are the clone trap.
  **Note-block instrument**: default (harp). **Sound**: generic
  `grass` sound type; no dedicated sounds.
- **Light gray dye**: 1 oxeye daisy → 1 light gray dye,
  shapeless, inventory-legal (no table) `[verify]` form in
  dump. Exactly three flowers give light gray dye: oxeye
  daisy, azure bluet, white tulip — a dye table keyed by
  petal colour would also wrongly include lily of the valley
  (white dye) `[verify]`.
- **Flower charge banner pattern**: paper + oxeye daisy →
  flower charge banner pattern item. This is the one consumer
  that is oxeye-specific rather than family-generic (the
  pattern item is then consumed in a loom with a banner +
  dye). Clone trap: no other small flower substitutes.
- **Suspicious stew**: oxeye daisy is the **Regeneration**
  flower — stew crafted with it (bowl + red mushroom + brown
  mushroom + oxeye daisy) grants Regeneration; duration
  sources conflict (Wiki flower table JE 8 s / BE 6 s, oxeye
  article 7 s restoring 2 HP) `[verify]` exact JE duration /
  amplifier in dump before pinning. Also feedable to a brown
  mooshroom, which then yields that stew when milked with a
  bowl (one flower, then back to plain mushroom stew). Clone
  trap: the effect is keyed to the flower species, so a
  generic "any small flower → stew" table without the
  per-species effect map is a parity lie (azure bluet =
  blindness, allium = fire resistance, poppy = night vision).
- **Generation**: vegetation features on dirt/grass in
  **plains, sunflower plains, flower forest, and meadow**; in
  flower forest and meadow only as part of noise-banded flower
  gradients. Java-technically also capable in dripstone caves
  and deep dark (grass almost never present there — feature
  table entry, not a practical source). Natural oxeye daisies
  also in plains villages; potted form in woodland mansions
  (structure loot/decoration, separate blocks). Wandering-
  trader sale `[verify]` (several small flowers are 1-emerald
  trades; do not assume).
- **Bonemeal duplication**: two distinct routes must not be
  conflated. (a) **Java**: bonemeal on a grass block in plains,
  sunflower plains, flower forest, meadow (and technically
  dripstone caves / deep dark) can spawn oxeye daisies on the
  targeted and adjacent grass blocks in a 15×5×15 area;
  gradient-restricted in flower forest/meadow, and excluded
  from tulip-only areas in plains-like biomes `[verify]` exact
  feature rules. (b) **Bedrock**: bonemeal used directly on
  the flower duplicates it (7×5×7 grass route). Implementing
  the Bedrock direct-duplication into a Java-parity build
  without a target-version check is a clone trap, and omitting
  the Java grass route because "duplication is Bedrock" is the
  opposite trap.
- **Bees**: a bee flower — bees are attracted, pollinate it
  (pollen → hive/nest honey level +1), can be led and bred
  with it, and it counts as the flower for the 5% bee-nest
  roll when an oak/birch/cherry sapling grows within 2 blocks
  (2–3 bees) `[verify]` tree set. Contrast golden dandelion,
  which bees ignore except for that nest roll — copying either
  flower's bee row onto the other is wrong.
- **Compost**: 65% composter chance (standard small-flower
  value; a stack averages 5.94 bone meal); contrast golden
  dandelion, which cannot be composted at all.
- **Flower pot**: placeable in a pot as the separate
  `potted_oxeye_daisy` block (dump 26.1 block 433, drops pot +
  flower; own BLOCK-LIST line).
- **Clone traps summary**: map colour is PLANT not white/light
  gray; dye output is light gray (not white — lily of the
  valley is the white-dye flower); stew effect is Regeneration
  specifically, JE duration `[verify]`; banner pattern is
  oxeye-only; not `#replaceable`; bonemeal route is
  edition-sensitive (above); bee-attracting and compostable,
  unlike golden dandelion. No rabbit lure/breeding role
  documented `[verify]` before assuming dandelion behaviour
  clones.

## 2. Current ZaCraftntion behaviour

- **Registry**: state 637, `sapling_def("zc:oxeye_daisy")` in
  `crates/zc-registry/src/builtin.rs` — Cross shape, Cutout,
  opacity 0, emission 0, no face occlusion, no collision,
  hardness 0, `ToolTag::None`. Correct for a small flower;
  the `sapling_def` host name is misleading but the row values
  are the flower row (no growth/stage machinery attaches).
- **Props arm** (shared small-flower arm, merged with
  dandelion/golden dandelion/poppy/azure bluet/tulips/etc.):
  blast 0, map_color 7 PLANT (correct — not light gray),
  Grass sound, ignite 60 / burn 100, push `Destroy`,
  `spawn_surface` false, `replaceable` false. Drop unset
  beyond the schema default → self-drop. This arm is already
  the right row; oxeye daisy needs **no** species-specific
  props divergence.
- **Item**: `block_item("zc:oxeye_daisy", builtin::OXEYE_DAISY)`
  in `crates/zc-items` (line 398). **No light-gray dye**: only
  `yellow_dye` (from dandelion) and `red_dye` (from poppy)
  items/recipes exist; no `light_gray_dye` item, no oxeye
  recipe, no flower charge banner pattern item/recipe (paper
  item exists for bookshelf; banner/loom systems absent).
- **Meshing/render**: tile 175 (`crates/zc-meshing/src/tiles.rs`,
  `builtin::OXEYE_DAISY => OXEYE_DAISY`), name in
  `crates/zc-render/src/resource_pack.rs`, Faithful 32/64
  tiles present (header), cross quads, no tint (correct —
  pre-coloured white/yellow).
- **Support machinery**: `is_ground_plant(637)` true (range
  621–642), so placement in `zc-sim` interaction gates on
  `sapling_can_survive_on` below and `step_ground_plant` in
  `zc-behavior` pops it on support loss. Gaps shared with the
  whole flower family: support set is only the landed
  dirt-family subset (ids 2|3|124|170|171|173|310–313 —
  grass/dirt/snowy grass/coarse dirt/podzol/snowy podzol/
  muddy roots/mud; farmland, rooted dirt, mycelium, moss and
  pale moss blocks have since landed as blocks but are **not**
  in the survive set, so oxeye daisy currently refuses legal
  Minecraft supports), and the support-loss pop drops
  **nothing** (only dead bush, state 623, drops a stick)
  where Minecraft drops the flower itself. Pop is also
  scheduled/delayed rather than same-tick `[verify]` timing
  against the immediate neighbour-update seam.
- **Absent consumers/systems** (`grep` over `crates/`): no
  light-gray dye item/recipe, no banner pattern / loom /
  banner, no suspicious stew / bowl / mooshroom / status
  effects (no Regeneration anywhere), no bees / pollination /
  bee-nest sapling roll, no composter, no flower pot /
  `potted_oxeye_daisy`, no wandering trader, no villages /
  woodland mansions. **No flower generation at all**:
  `zc-terrain` biomes are Ocean/Plains/Forest/Desert/
  RockyHills with tree features but no vegetation/flower
  feature and no sunflower-plains, flower-forest, or meadow
  biome, so oxeye daisy never spawns naturally — creative /
  `/give` only. `bone_meal` exists only as a material item
  (and a 9× recipe ingredient) — no bonemeal use-on-block
  interaction of any kind, so neither duplication route
  exists.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States/item/tile | 1 / stack 64 / cross | 637 / block item / tile 175 | landed |
| Hardness/blast/tool | 0 / 0 / any, instant | 0 / 0 / None | landed |
| Drops | self always; shears/silk/Fortune moot; lava none | self-drop default | pop-drop missing (family-wide) |
| Support | dirt-tag set incl. farmland/moss/mycelium/rooted dirt | landed subset, placement-gated | subset stale + pop loot |
| Map/instrument/sound | 7 PLANT / harp / grass | 7 / no instrument field / Grass | shared fields |
| Light gray dye | 1 → 1, shapeless, no table (3 flowers only) | no dye item, no recipe | XS consumer |
| Banner pattern | paper + oxeye → flower charge pattern (oxeye-only) | no pattern item, no banner/loom | consumer system absent |
| Suspicious stew | Regeneration, JE duration `[verify]`; brown-mooshroom route | no stew/effects/mooshroom | system absent |
| Generation | plains/sunflower plains/flower forest/meadow (+villages) | no flower feature, 3 of 4 biomes absent | worldgen absent |
| Bonemeal | JE grass-route 15×5×15 `[verify]`; BE direct duplication `[verify]` | bone_meal item only, no use interaction | system absent, edition trap |
| Bees/compost/pot | bee flower + nest roll; 65% compost; potted form | none | consumer systems absent |

## 4. Plan (dependency-ordered, counts only)

1. **XS fixes on landed row** (0 new states/tiles; +1 item if
   dye lands here): support-loss pop drops the flower
   (family-wide fix, dead-bush arm is the precedent); extend
   `sapling_can_survive_on` with the now-landed farmland /
   rooted dirt / mycelium / moss / pale moss supports (pin
   the exact dirt-tag set from dump first); add
   `light_gray_dye` item + recipes for all three source
   flowers at once (oxeye daisy, azure bluet, white tulip →
   1 each, no table, mirroring yellow/red dye) once the
   shapeless form is dump-verified — landing oxeye alone
   would leave the other two as silent parity holes; pin
   tests: map 7, replaceable false, push Destroy, self-drop
   by hand, refuses sand/stone support.
2. **Vegetation worldgen** (shared wave): flower-patch feature
   for plains + sunflower-plains, flower-forest (noise-banded
   gradients) and meadow biomes; oxeye daisy is one entry in
   the per-biome flower table with gradient/tulip-area rules
   (counts: 0 new states/items/tiles for this block; biome/
   feature counts belong to that wave). Exact biome set,
   densities and gradient function from dump `[verify]`.
3. **Bonemeal use-on-block system** (shared): decide the
   edition question first (§5), then implement the Java
   grass-route (15×5×15, biome flower table shared with
   step 2) and, only if dump-verified for target Java, direct
   flower duplication.
4. **Consumer systems as they land**, each with its trap
   pinned: suspicious stew + status effects with per-species
   effect map (oxeye daisy = Regeneration, JE duration
   dump-verified) + brown mooshroom; banner + loom with
   flower charge pattern recipe (paper + oxeye daisy,
   oxeye-only); bees (attraction/pollination/lead/breed +
   sapling bee-nest roll includes it); composter table
   includes it at 65%; flower pot + `potted_oxeye_daisy`
   (separate block, own count); wandering-trader / village /
   mansion entries only if dump-verified.
5. **Shared fields**: note-block `instrument` (harp default),
   `#flowers`/`#small_flowers` tag model, if/when those land.

## 5. Owner questions

- `--` criteria: recommended held until at least generation +
  light-gray dye + one of stew/bee/banner land; the
  placed-flower row alone is inert parity and must not be
  awarded `--` on that basis.
- Bonemeal: implement Java grass-route only, or also direct
  flower duplication if the target version is Bedrock-flavoured
  here? `[verify]` target-version behaviour before either.
- Land the XS light-gray dye (all three flowers) + pop-drop /
  support-set fix with the next flower-family touch, or batch
  with vegetation worldgen?
