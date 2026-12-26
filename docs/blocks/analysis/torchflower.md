# Torchflower — deep analysis

Block: `minecraft:torchflower` (Java 1.20 "Trails & Tales").
ZaCraftntion: **already registered** in the wave-22 flower
family — 1 state / 1 item / 1 tile allocated; the entire
obtaining chain (sniffer → seeds → crop) and every consumer
are absent, so in survival it is currently unobtainable
decoration. Allocation needed, counts only: **0 new states /
0 new items / 0 new tiles** for the block itself
(`torchflower_crop`, `torchflower_seeds`,
`potted_torchflower`, and the sniffer are separate
BLOCK-LIST entries, not counted here; orange dye is 1 new
item when its recipe lands, see §4). Faithful tile verified
present in both local clones (`torchflower.png`, f32 32×32,
f64 64×64, palette PNG; a `.png.mcmeta` exists in both packs
but contains **only** `mipmap_strategy: strict_cutout` — no
`animation` key, single frame, **not an animated strip, no
cropping needed** despite the name suggesting a flame).

## 1. Minecraft spec (newer Java, Wiki semantics)

- **Identity**: an "ancient" small flower, extinct in the
  wild. Placed, it is an ordinary one-block flower
  decoration; its identity is entirely in how it is
  obtained (below). Renewable only through the sniffer
  loop. **Emits no light** — the torch name is the first
  clone trap; do not clone torch/campfire emission.
- **1 state**: no block properties (no facing, age, or
  `waterlogged`); tags `#flowers` + `#small_flowers` (block
  and item). Cross model, transparent, no collision,
  emission 0, stack 64.
- **Static row**: hardness **0**, blast resistance **0**,
  any tool / by hand, breaks effectively instantly,
  flammable JE 60 (burn odds `[verify]` against dump — do
  not clone Bedrock's 30), does not catch fire from lava.
- **Drops**: itself, always, with any item or by hand.
  Shears and Silk Touch are irrelevant — no shears-only or
  silk-only branch; Fortune changes nothing. Also drops
  itself when washed away by water, broken by a piston
  extending/pushing into its cell, or popped by support
  loss; broken by lava it drops nothing. Explosion drop
  decay `[verify]`. Breaking it never returns seeds — the
  seed is consumed by growing, so harvest is a one-way
  conversion (see crop, below).
- **Support** (plantable on): grass block, dirt, coarse
  dirt, rooted dirt, farmland, podzol, mycelium, moss
  block, mud, muddy mangrove roots — the standard
  small-flower dirt-tag set, farmland included (pale moss
  block `[verify]` — added to the set after 1.20; check
  target-version dump rather than assuming either way).
  Not `#replaceable` (placing a block into its cell does
  not silently overwrite it; grass/short-grass behaviour is
  the wrong clone).
- **Map colour**: **7 PLANT** — not an orange dye colour;
  the name/palette is the clone trap. **Note-block
  instrument**: default (harp) `[verify]`. **Sound**:
  generic `grass` sound type; no dedicated sounds.
- **Obtained — only via torchflower seeds from a sniffer,
  no generation**: torchflowers **do not generate
  naturally** anywhere — no biome feature, no chest loot,
  no wandering-trader trade, no crafting recipe for the
  flower itself. The sole survival chain: a sniffer
  periodically sniffs and digs up either a torchflower
  seed or a pitcher pod; the seed is planted **on farmland
  only** as the separate `torchflower_crop` block, grows
  through its stages (bone meal accelerates the crop), and
  on maturity becomes this `torchflower` block, which is
  then broken to harvest the item. Exact crop stage count
  / age property and immature-crop drop (seed back) belong
  to the crop's own analysis `[verify]` there. The flower
  item itself cannot be replanted as a crop — placed on
  dirt it is decoration, and the only way to get more is
  more seeds from more sniffer digging.
- **Clone traps vs other small flowers** (same shape/row,
  different consumers — copying e.g. the poppy/dandelion
  consumer set wholesale is wrong in both directions):
  - **Not bone-meal duplicable**: unlike other one-block
    flowers, applying bone meal to a placed torchflower
    does **not** duplicate it (JE), and it never appears
    from bone-mealing grass — it is excluded from the
    flower-spreading feature. Bone meal works only on the
    growing crop. This is the headline trap: a generic
    "small flower + bone meal → copy" rule must exclude it
    (and golden dandelion / pitcher plant likewise).
  - **Orange dye**: 1 torchflower → 1 orange dye
    (shapeless, inventory-legal `[verify]` in dump). One
    of only two orange-dye flower sources (orange tulip is
    the other); do not clone the tulip's generation — the
    dye parity hides a completely different supply chain.
  - **Suspicious stew**: usable as the flower ingredient,
    **Night Vision 5 s** JE (same effect/duration as
    poppy stew); also feedable to a brown mooshroom then
    milked with a bowl for the same stew. Exact stew
    ingredient set `[verify]` (sources differ on mushroom
    count; do not invent).
  - **Bees: fully attracted** (contrast golden dandelion,
    which bees ignore): bees pollinate torchflowers
    (honey level +1 in nest/hive), and the item breeds,
    grows, and leads bees. It also counts as the flower
    for the 5% bee-nest roll when an oak/birch/cherry
    sapling grows within 2 blocks (2–3 bees). Note this
    was a bug-fix addition during 1.20 development (bees
    initially ignored it) — pin the fixed behaviour.
  - **Composter 85%** — **not** the 65% of ordinary small
    flowers. The ancient flowers compost at the high tier;
    cloning the generic small-flower 65% row is a parity
    lie. (Seeds compost separately at their own rate —
    crop/seeds analysis.)
  - **Sniffer breeding is the seeds, not the flower**:
    torchflower *seeds* breed sniffers (two fed sniffers
    produce a sniffer egg); feeding the flower does
    nothing. Do not wire the flower item into sniffer
    breeding because the names match.
  - **Enderman pickup** (JE): endermen can pick up and
    carry torchflowers like other one-block flowers,
    dropping it if killed while holding `[verify]` tag
    membership in dump.
  - **Flower pot**: placeable in a pot as the separate
    `potted_torchflower` block (own BLOCK-LIST line).
  - No rabbit lure/breeding role is documented `[verify]`
    before assuming any dandelion rabbit behaviour clones.

## 2. Current ZaCraftntion behaviour

- **Registry**: state 628, `sapling_def("zc:torchflower")`
  in `crates/zc-registry/src/builtin.rs` — Cross shape,
  Cutout, opacity 0, no collision, hardness 0,
  `ToolTag::None`, emission 0. Correct for a small flower,
  including the no-light trap.
- **Props arm** (shared small-flower arm, merged with
  dandelion/golden_dandelion/poppy/etc.): blast 0,
  map_color 7 PLANT (correct — not orange), Grass sound,
  ignite 60 / burn 100, push `Destroy`, `spawn_surface`
  false, `replaceable` false. Drop unset → schema
  self-drop. This arm is already the right row;
  torchflower needs **no** species-specific props
  divergence.
- **Item**: `block_item("zc:torchflower", …)` in
  `crates/zc-items`. **No orange dye at all** — only
  `zc:yellow_dye` / `zc:red_dye` materials and recipes
  exist (from dandelion/poppy), so the orange-dye recipe
  cannot land as a one-liner; it needs the dye item first.
- **Meshing/render**: tile 166, name in
  `crates/zc-render/src/resource_pack.rs`, Faithful 32/64
  tiles present (above, single frame), cross quads, no
  tint (correct — pre-coloured).
- **Support machinery**: `is_ground_plant(628)` true
  (range 621–642), so placement in `zc-sim` interaction
  gates on `sapling_can_survive_on` below and
  `step_ground_plant` in `zc-behavior` pops it on support
  loss. Gaps shared with the whole flower family: support
  set is only the landed dirt-family subset (rooted dirt /
  farmland / mycelium / moss join when those blocks/arms
  land — farmland exists as a block but is not in the
  survive set `[verify]`), and the support-loss pop drops
  **nothing** (only dead bush drops a stick) where
  Minecraft drops the flower itself.
- **Absent consumers/systems** (`grep` over `crates/`):
  no sniffer, no `torchflower_seeds` item, no
  `torchflower_crop` block — the obtaining chain is
  entirely missing, so the block is creative-only; no
  orange dye item/recipe; no suspicious stew / mooshroom /
  bowl / status effects; no bees/pollination/bee-nest
  sapling roll; no composter (so the 85%-not-65% trap is
  currently vacuous); no endermen; no flower pot /
  `potted_torchflower`. Bone meal exists only as a
  material + bone-block recipe — no bone-meal interaction
  system at all, so the not-duplicable trap is currently
  vacuous but must be pinned before any generic
  flower-duplication rule lands. Generation correctly
  absent — this block must never be added to any
  vegetation feature or bone-meal flower spread.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States/item/tile | 1 / stack 64 / cross, emission 0 | 628 / block item / tile 166 | landed |
| Hardness/blast/tool | 0 / 0 / any, instant | 0 / 0 / None | landed |
| Drops | self always; shears/silk/Fortune moot; lava none; never seeds | self-drop default | pop-drop missing (family-wide) |
| Support | dirt-tag set incl. farmland/moss/mycelium | landed subset, placement-gated | subset + pop loot |
| Map/instrument/sound | 7 PLANT / harp / grass | 7 / no instrument field / Grass | shared fields |
| Obtained | sniffer digs seeds → farmland crop → flower; no generation, no trade, no recipe | unobtainable in survival | **the** identity gap (3 separate entries) |
| Bone meal | accelerates crop only; flower not duplicable, never from grass | no bone-meal system | trap to pin before duplication rule |
| Orange dye | 1 → 1 shapeless | no orange dye item | 1 new item + recipe |
| Stew | Night Vision 5 s + brown mooshroom | no stew/effects | consumer system absent |
| Bees | pollinate, breed/lead, bee-nest roll counts it | no bees | consumer system absent |
| Compost | **85%** (not generic 65%) | no composter | trap to pin when system lands |
| Sniffer breeding | seeds breed, flower does not | no sniffer | name-match trap |
| Pot/enderman | potted form; enderman pickup JE | neither | separate block / mob system |

## 4. Plan (dependency-ordered, counts only)

1. **XS fixes on landed row** (0 new states/tiles):
   support-loss pop drops the flower (family-wide fix,
   dead-bush arm is the precedent); extend
   `sapling_can_survive_on` as rooted dirt/farmland/
   mycelium/moss arms land; add `zc:orange_dye` item
   (**1 new item**) + recipe (1 torchflower → 1, mirroring
   yellow/red dye) once its shapeless form is
   dump-verified; pin tests: map 7, emission 0,
   replaceable false, push Destroy, self-drop by hand.
2. **Obtaining chain** (separate BLOCK-LIST entries, own
   counts): `torchflower_seeds` item + `torchflower_crop`
   block (farmland-only support, growth stages, bone-meal
   acceleration, maturity converts to state 628, immature
   break returns seed `[verify]`), then the sniffer
   (sniff/dig cycle yielding torchflower seeds or pitcher
   pods, seed breeding → sniffer egg). Until the sniffer
   lands, seeds have no survival source and the flower
   stays creative-only — do not fake a generation feature
   or trader trade as a substitute.
3. **Consumer systems as they land**, each with its trap
   pinned: bone-meal flower duplication **excludes**
   torchflower (and grass bone-mealing never yields it);
   composter table entry at **85%**, not the generic
   small-flower 65%; bee flower data **includes** it
   (pollination + breed/lead + sapling bee-nest roll —
   opposite of golden dandelion on the first two);
   suspicious stew Night Vision 5 s + brown mooshroom;
   enderman holdable tag; flower pot +
   `potted_torchflower` (separate block, own count).
4. **Shared fields**: note-block `instrument` (harp
   default), if/when that model lands.

## 5. Owner questions

- `--` criteria: recommended held until the obtaining
  chain works end-to-end (sniffer → seeds → crop →
  flower); the placed-flower row alone is inert parity
  and must not be awarded `--` on that basis.
- Land the XS orange-dye item + recipe + pop-drop fix
  with the next flower-family touch, or batch with the
  crop/seeds wave?
- When the sniffer wave is scheduled, does pitcher plant
  (the other ancient seed) ride the same wave so the dig
  loot table is built once?
