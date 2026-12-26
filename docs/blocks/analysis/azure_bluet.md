# Azure Bluet — deep analysis

Block: `minecraft:azure_bluet` (small flower, Java). ZaCraftntion:
**already registered** in the wave-22 flower family — 1 state /
1 item / 1 tile allocated; every consumer (dye, stew, bee,
generation, bonemeal, pot) is absent. Allocation needed, counts
only: **0 new states / 0 new items / 0 new tiles** for the block
itself (`potted_azure_bluet` is a separate BLOCK-LIST entry, not
counted here; light-gray dye item is a consumer-system count, §4).
Faithful tile verified present in both local packs
(`azure_bluet.png`, f32 32×32, f64 64×64, palette PNG, **no
`.png.mcmeta` in either pack** — single frame, not an animated
strip, no cropping needed).

## 1. Minecraft spec (Java, Wiki semantics)

- **Identity**: an ordinary small flower decoration whose value
  is entirely in its consumers: light-gray dye source, the
  blindness suspicious-stew flower, bee flower, and a plains /
  flower-forest generation flower. Renewable (generation +
  bonemeal routes below).
- **1 state**: no block properties (no facing, age, or
  `waterlogged`); tags `#flowers` + `#small_flowers` (block and
  item). Cross model, transparent, no collision, emission 0,
  stack 64.
- **Static row**: hardness **0**, blast resistance **0**, any
  tool / by hand, breaks effectively instantly. Flammable JE
  ignite 60 / burn 100 `[verify]` against dump; does not catch
  fire from lava `[verify]`.
- **Drops**: itself, always, with any item or by hand. Shears
  and Silk Touch are irrelevant — no shears-only or silk-only
  branch to clone, Fortune changes nothing. Also drops itself
  when washed away by water, broken by a piston
  extending/pushing into its cell, or popped by support loss;
  broken by lava it drops nothing `[verify]`. Explosion drop
  decay `[verify]`.
- **Support** (plantable on): grass block, dirt, coarse dirt,
  rooted dirt, farmland, podzol, mycelium, moss block, pale
  moss block, mud, muddy mangrove roots — the standard
  small-flower dirt-tag set, farmland included `[verify]` exact
  tag membership in dump. Not `#replaceable` (placing a block
  into its cell does not silently overwrite it; grass behaviour
  is the wrong clone).
- **Map colour**: **7 PLANT** — not light gray / white / azure;
  the pale flower and its dye colour are the clone trap.
  **Note-block instrument**: default (harp). **Sound**: generic
  `grass` sound type; no dedicated sounds.
- **Light gray dye**: 1 azure bluet → 1 light gray dye,
  shapeless, inventory-legal (no table) `[verify]` form in
  dump. It is one of several light-gray sources (oxeye daisy,
  white tulip, light gray dye mixing) — pinning only this one
  is fine, but the dye item itself does not exist yet (§2).
- **Suspicious stew**: azure bluet is the **Blindness** flower
  — stew crafted with it (bowl + red + brown mushroom + azure
  bluet `[verify]` exact ingredient set) grants Blindness
  **8 s** JE `[verify]` duration/amplifier in dump. Also
  feedable to a brown mooshroom, which then yields that stew
  when milked with a bowl. Clone trap: the effect is keyed to
  the flower species, so a generic "any small flower → stew"
  table without the per-species effect map is a parity lie
  (allium = fire resistance, poppy = night vision, etc.).
- **Generation**: flower patches in **plains** (incl. sunflower
  plains `[verify]`) and **flower forest** (dense, noise-banded
  flower selection); any further biomes (e.g. meadow) `[verify]`
  against the target-version feature dump — do not hand-list
  from memory. Wandering-trader sale `[verify]` (several small
  flowers are 1-emerald trades; do not assume).
- **Bonemeal duplication**: two distinct routes must not be
  conflated. (a) **Java**: bonemeal on a grass block in a
  flower forest spawns flowers by the biome's noise-banded
  selection (azure bluet among them), and bonemeal on grass in
  plains can spawn plains flowers `[verify]` exact feature
  rules. (b) **Bedrock**: bonemeal used directly on a small
  flower duplicates it. Whether direct-on-flower duplication
  exists in the target Java version is `[verify]` — implementing
  the Bedrock behaviour into a Java-parity build without that
  check is a clone trap, and omitting the Java grass route
  because "duplication is Bedrock" is the opposite trap.
- **Bees**: a bee flower — bees are attracted, pollinate it
  (pollen → hive/nest honey level), can be led and bred with
  it, and it counts as the flower for the 5% bee-nest roll
  when an oak/birch/cherry sapling grows within 2 blocks
  (2–3 bees) `[verify]` tree set. Contrast golden dandelion,
  which bees ignore except for that nest roll — copying either
  flower's bee row onto the other is wrong.
- **Compost**: 65% composter chance (standard small-flower
  value) `[verify]`; contrast golden dandelion, which cannot
  be composted at all.
- **Flower pot**: placeable in a pot as the separate
  `potted_azure_bluet` block (own BLOCK-LIST line).
- **Clone traps summary**: map colour is PLANT not dye colour;
  dye output is light gray (not white, not blue — the "azure"
  name lies); stew effect is blindness specifically; not
  `#replaceable`; bonemeal route is edition-sensitive (above);
  bee-attracting unlike golden dandelion; compostable unlike
  golden dandelion. No rabbit lure/breeding role documented
  `[verify]` before assuming dandelion behaviour clones.

## 2. Current ZaCraftntion behaviour

- **Registry**: state 632, `sapling_def("zc:azure_bluet")` in
  `crates/zc-registry/src/builtin.rs` — Cross shape, Cutout,
  opacity 0, no collision, hardness 0, `ToolTag::None`.
  Correct for a small flower.
- **Props arm** (shared small-flower arm, merged with
  dandelion/golden dandelion/poppy/etc.): blast 0, map_color 7
  PLANT (correct — not light gray), Grass sound, ignite 60 /
  burn 100, push `Destroy`, `spawn_surface` false,
  `replaceable` false. Drop unset beyond the schema default →
  self-drop. This arm is already the right row; azure bluet
  needs **no** species-specific props divergence.
- **Item**: `block_item("zc:azure_bluet", builtin::AZURE_BLUET)`
  in `crates/zc-items`. **No light-gray dye**: only `yellow_dye`
  (from dandelion) and `red_dye` (from poppy) items/recipes
  exist; no `light_gray_dye` item, no azure-bluet recipe.
- **Meshing/render**: tile 170 (`crates/zc-meshing/src/tiles.rs`,
  mapped from state 632), name in
  `crates/zc-render/src/resource_pack.rs`, Faithful 32/64 tiles
  present (header), cross quads, no tint (correct —
  pre-coloured).
- **Support machinery**: `is_ground_plant(632)` true (range
  621–642), so placement in `zc-sim` interaction gates on
  `sapling_can_survive_on` below and `step_ground_plant` in
  `zc-behavior` pops it on support loss. Gaps shared with the
  whole flower family: support set is only the landed
  dirt-family subset (ids 2|3|124|170|171|173|310–313; farmland
  exists as a block but is not in the survive set, rooted dirt
  / mycelium / moss / pale moss join when those arms land
  `[verify]`), and the support-loss pop drops **nothing**
  (only dead bush, state 623, drops a stick) where Minecraft
  drops the flower itself.
- **Absent consumers/systems** (`grep` over `crates/`): no
  light-gray dye item/recipe, no suspicious stew / bowl /
  mooshroom / status effects (no blindness anywhere), no bees /
  pollination / bee-nest sapling roll, no composter, no flower
  pot / `potted_azure_bluet`, no wandering trader. **No flower
  generation at all**: `zc-terrain` has Plains/Forest biomes and
  tree features but no vegetation/flower feature (no
  flower-forest biome either), so azure bluet never spawns
  naturally. `bone_meal` exists only as a material item (and a
  9× recipe ingredient) — no bonemeal use-on-block interaction
  of any kind, so neither duplication route exists.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States/item/tile | 1 / stack 64 / cross | 632 / block item / tile 170 | landed |
| Hardness/blast/tool | 0 / 0 / any, instant | 0 / 0 / None | landed |
| Drops | self always; shears/silk/Fortune moot; lava none | self-drop default | pop-drop missing (family-wide) |
| Support | dirt-tag set incl. farmland/moss/mycelium | landed subset, placement-gated | subset + pop loot |
| Map/instrument/sound | 7 PLANT / harp / grass | 7 / no instrument field / Grass | shared fields |
| Light gray dye | 1 → 1, shapeless, no table | no dye item, no recipe | XS consumer |
| Suspicious stew | blindness 8 s; brown-mooshroom route | no stew/effects/mooshroom | system absent |
| Generation | plains + flower forest patches | no flower feature, no flower-forest biome | worldgen absent |
| Bonemeal | JE grass-route `[verify]`; BE direct duplication `[verify]` | bone_meal item only, no use interaction | system absent, edition trap |
| Bees/compost/pot | bee flower + nest roll; 65% compost; potted form | none | consumer systems absent |

## 4. Plan (dependency-ordered, counts only)

1. **XS fixes on landed row** (0 new states/tiles; +1 item if
   dye lands here): support-loss pop drops the flower
   (family-wide fix, dead-bush arm is the precedent); extend
   `sapling_can_survive_on` as farmland/rooted dirt/mycelium/
   moss arms land; add `light_gray_dye` item + recipe
   (1 azure bluet → 1, no table, mirroring yellow/red dye)
   once its shapeless form is dump-verified; pin tests: map 7,
   replaceable false, push Destroy, self-drop by hand.
2. **Vegetation worldgen** (shared wave): flower-patch feature
   for plains + a flower-forest biome with noise-banded flower
   selection; azure bluet is one entry in the per-biome flower
   table (counts: 0 new states/items/tiles for this block;
   biome/feature counts belong to that wave). Exact biome set
   and densities from dump `[verify]`.
3. **Bonemeal use-on-block system** (shared): decide the
   edition question first (§5), then implement the Java
   grass-route (plains/flower-forest flower spawn) and, only if
   dump-verified for target Java, direct flower duplication.
4. **Consumer systems as they land**, each with its trap
   pinned: suspicious stew + status effects with per-species
   effect map (azure bluet = blindness 8 s `[verify]`) + brown
   mooshroom; bees (attraction/pollination/lead/breed + sapling
   bee-nest roll includes it); composter table includes it at
   65% `[verify]`; flower pot + `potted_azure_bluet` (separate
   block, own count); wandering-trader table entry only if
   dump-verified.
5. **Shared fields**: note-block `instrument` (harp default),
   `#flowers`/`#small_flowers` tag model, if/when those land.

## 5. Owner questions

- `--` criteria: recommended held until at least generation +
  light-gray dye + one of stew/bee land; the placed-flower row
  alone is inert parity and must not be awarded `--` on that
  basis.
- Bonemeal: implement Java grass-route only, or also direct
  flower duplication if the target version is Bedrock-flavoured
  here? `[verify]` target-version behaviour before either.
- Land the XS light-gray dye + pop-drop fix with the next
  flower-family touch, or batch with vegetation worldgen?
