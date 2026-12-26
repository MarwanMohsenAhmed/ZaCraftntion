# Wildflowers — deep analysis

Block: `minecraft:wildflowers` (Java 1.21.5 "Spring to Life").
ZaCraftntion: **absent entirely** — no states, item, tiles, or
behaviour (`grep -ri wildflower crates/` is empty). It is not a
small-flower cube/cross clone: it is the second member of the
**segmented ground-cover family** (pink petals / wildflowers /
leaf litter), where up to four pieces share one cell. Allocation
needed, counts only: **16 states / 1 item / 2 tiles**
(`wildflowers.png` + `wildflowers_stem.png`, both verified
present single-frame in the local Faithful f32 32×32 and f64
64×64 clones, not yet bundled). Landing it as one Cross state
would fake parity — the amount mechanic is the identity.

## 1. Minecraft spec (newer Java, Wiki semantics)

- **16 states**: `facing` (north/south/west/east) ×
  `flower_amount` 1–4. Dump-verified identical in 26.1
  (block 1114, states 27830–27845) and 1.21.11 (block 1112,
  states 27628–27643). No `waterlogged` state — do not clone
  the sea-pickle/candle waterlogging onto it. Tags: `#flowers`,
  `#bee_attractive`, `#inside_step_sound_blocks` (block + item);
  note it is **not** in `#small_flowers` `[verify]` — the
  segmented family is its own thing, so small-flower tag
  consumers (suspicious stew!) must not inherit it blindly:
  wildflowers are **not** a stew ingredient `[verify]`.
- **Static row**: hardness **0**, blast **0**, `filterLight` 0,
  transparent, empty collision (dump `boundingBox: empty`),
  emission 0, stack 64, breaks instantly by hand/any tool, no
  harvest gate; shears/Silk Touch/Fortune irrelevant. Map
  colour **7 PLANT** (not yellow/white — petal-colour clone
  trap, same as blue orchid). Instrument harp (default)
  `[verify]`. Sound: dedicated `wildflowers` sound type
  `[verify]` pitches — no variant exists here. Flammable
  ignite/burn odds `[verify]`; does not catch fire from lava
  `[verify]`.
- **Segment placement (identity)**: placing wildflowers into a
  cell that already holds wildflowers **increments
  `flower_amount`** (max 4, then placement refuses / targets
  the adjacent cell per normal rules `[verify]` exact
  full-cell behaviour), consuming one item per increment.
  `facing` is set from the placer's horizontal facing at first
  placement and is **not** changed by later increments
  `[verify]`; the four segments fill quadrants in facing order,
  so facing rotates which quadrant fills first. This is the
  pink-petals/leaf-litter mechanic — implement once as a
  segmented-cover descriptor, not three forks.
- **Drops scale with amount**: breaking pays **exactly
  `flower_amount` items** (a 3-segment cell drops 3), by hand
  or any tool. Same count on support-loss pop / piston pop /
  wash-away `[verify]` each channel; lava pays nothing
  `[verify]`; explosion decay `[verify]`. Schema
  guaranteed-single-drop cannot express this — loot must read
  the amount from the broken state.
- **Support**: dirt-tag set like small flowers (grass, dirt,
  coarse/rooted dirt, farmland, podzol, mycelium, moss, pale
  moss, mud, muddy mangrove roots) `[verify]` exact set —
  generation biomes do not restrict placement. Not
  `#replaceable` by other blocks `[verify]`, but self-replaceable
  for the increment (above) — that asymmetry is the trap for a
  generic replaceable flag.
- **Model/tint**: flat-ish segmented planes per quadrant, not a
  full-cell cross: each segment is a small cluster (blossom
  plane + stem planes). The **stem tile is biome-tinted**
  (foliage colour of the biome at the block's position —
  birch forest `#88BB67`, plains `#91BD59`, etc.), the blossom
  tile is pre-coloured yellow/white and untinted. Two tiles,
  two tint behaviours in one block. Per-biome tint does not
  exist here yet (plains foliage everywhere), so interim stems
  would be plains-green in every biome — label it.
- **Natural generation**: birch forest, old growth birch
  forest, and meadow only, with random `flower_amount` (and
  facing `[verify]` distribution); also in abandoned camps
  `[verify]` (structure absent here). Patch density/feature
  parameters `[verify]`. Not in unused birch hills variants.
- **Bone meal, two routes**: (a) on wildflowers themselves —
  each use **drops one copy as an item** (tall-flower
  duplication; it does *not* increment `flower_amount` —
  several guides claim otherwise, Wiki says drop-a-copy,
  pin with a test); (b) on grass blocks in birch/old-growth
  birch/meadow — the biome flower feature can spawn
  wildflowers, the renewable worldgen route. Bone meal on
  grass elsewhere never yields them.
- **Yellow dye**: 1 wildflowers → 1 yellow dye, shapeless /
  inventory-legal (dandelion mirror). `zc:yellow_dye` already
  exists, so this recipe is landable the day the item lands —
  but note the economy: a 4-segment cell is 4 dye, and
  bone-meal duplication makes it farmable.
- **Bees**: bee-attractive flower — pollination, lead/breed
  `[verify]` breeding set, and counts for the 5% bee-nest roll
  when oak/birch/cherry saplings grow within 2 blocks (2–3
  bees), despite not being `#small_flowers` `[verify]` the
  nest-roll flower set explicitly includes it.
- **Composter**: **30%** chance (segmented-cover tier — *not*
  the small-flower 65%; pink petals/leaf litter share 30%
  `[verify]`). Clone trap if the flower arm's 65% is copied.
- **Trading**: wandering trader sells 1 for 1 emerald
  (chance/stock `[verify]`). No crafting source for the block
  itself; no flower-pot form `[verify]` (segmented cover
  cannot be potted — do not invent `potted_wildflowers`).

## 2. Current ZaCraftntion behaviour

- **Registry/items/tiles**: nothing. The wave-22 flower family
  (states 626–642) is single-state Cross plants; there is no
  segmented-cover descriptor, no `flower_amount` concept, and
  neither Faithful tile is bundled.
- **Placement cannot increment**: `try_place` in
  `crates/zc-sim/src/interaction.rs` refuses
  `existing == place_id` as `TargetOccupied` and otherwise
  requires the target cell's `props.replaceable`; there is no
  "place into own kind to grow amount" branch, no placer-facing
  capture for plants (piston/log arms exist as precedent), and
  no sneak-bypass. A naive row would place one segment and
  refuse the other three — the identity inverted.
- **Meshing cannot segment**: Cross emits full-cell diagonal
  quads with one tile and one tint channel per face
  (`tile_for_face`/`tint_for_face`); there is no quadrant
  sub-geometry, no per-segment plane set, and no way to tint
  the stem planes while leaving blossom planes untinted in the
  same cell. The stretched-inset-box fallback is the
  lever/candle fake class Marwan rejected.
- **Loot cannot count**: schema drop is a single key
  (`p.drop`, variant keys drop the base item); `resolve_loot`
  arms exist for some families but nothing reads an amount
  property to pay N copies, and the support-loss pop in
  `step_ground_plant` (`crates/zc-behavior/src/lib.rs`) drops
  nothing except dead bush's stick. `is_ground_plant` is the
  hard-coded range 621–642, so new states need the predicate
  extended or descriptorised.
- **Support subset**: `sapling_can_survive_on` covers only the
  landed dirt subset (rooted dirt/farmland/mycelium/moss/pale
  moss exist as blocks but are not in the survive set) —
  shared flower-family gap.
- **Absent consumers/systems**: no birch-forest/meadow biomes
  (`zc-terrain` Biome is Ocean/Plains/Forest/Desert/
  RockyHills) and no vegetation features, so no generation;
  bone-meal item exists but no use-on-block seam, so neither
  duplication route; no bees/pollination/nest roll; no
  composter; no wandering trader; per-biome tint absent
  (plains foliage `#77AB2F` everywhere). Yellow dye item +
  recipe machinery **do** exist, so the dye recipe is the one
  consumer ready to wire.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States/item/tiles | 16 / stack 64 / 2 tiles | absent | allocate 16/1/2 |
| Hardness/blast/tool | 0 / 0 / any, instant | — | row data only |
| Segment placement | place-into-self increments to 4, facing from placer | `try_place` refuses same-id | identity absent |
| Drops | exactly `flower_amount` items, all channels | schema single drop; pop drops nothing | amount-aware loot absent |
| Model/tint | quadrant planes; stem biome-tinted, blossom not | full-cell Cross, one tile/tint | segmented geometry absent |
| Support | dirt-tag set | landed subset, range predicate 621–642 | subset + descriptor |
| Map/instrument/sound | 7 PLANT / harp / dedicated | no instrument field / no sound variant | shared fields |
| Generation | birch/old-growth birch/meadow, random amount | no such biomes/features | biome + feature absent |
| Bone meal | on flower: drop a copy; on grass in biome: feature | item only, no use seam | system absent |
| Yellow dye | 1 → 1 dye | dye item exists, no wildflowers item | landable with item |
| Bees/compost/trader | attractive + nest roll; compost 30%; trader row | none | traps to pin (30% ≠ 65%) |

## 4. Plan (dependency-ordered, counts only)

1. **Segmented-cover descriptor** shared by pink petals /
   wildflowers / leaf litter (16 states each): facing × amount
   state layout, quadrant fill order, support set, drop-count
   = amount, compost 30%. Decide state-key layout once —
   append-only ids make this a one-way choice.
2. **Rows + tiles** (+16 states / +1 item / +2 tiles): props
   arm (blast 0, map 7, push Destroy, replaceable false,
   spawn_surface false), Faithful tiles bundled both packs,
   yellow-dye recipe wired immediately; pin tests: map 7,
   self-drop count by amount, no waterlogged variant.
3. **Placement increment** in `zc-sim`: place-into-own-kind
   branch (amount < 4 → amount+1, consume item, keep facing;
   amount = 4 → normal adjacent placement `[verify]`),
   placer-facing capture on first placement, support gate via
   descriptor; extend/replace the `is_ground_plant` range.
4. **Segmented meshing**: quadrant plane sets per amount ×
   facing, blossom tile untinted + stem tile foliage-tinted;
   empty collision, plane-union targeting `[verify]` outline.
   Interim plains tint labelled until per-biome tint lands.
5. **Amount-aware loot + pop**: break/pop/piston/wash pay
   `flower_amount` copies; support-loss pop drops (family-wide
   fix, dead-bush precedent).
6. **Consumers as systems land**, traps pinned: bone-meal
   use seam (drop-a-copy on flower — test it does *not*
   increment amount; grass-in-biome feature route); birch/
   meadow biomes + vegetation feature with random amount;
   bee-attractive + nest-roll sets include it; composter 30%;
   wandering-trader row `[verify]`.

## 5. Owner questions

- Land wildflowers solo, or as the 3-block segmented-cover
  family wave (pink petals + leaf litter same descriptor,
  48 states total)? Recommended: family wave — the descriptor
  is the work, rows are cheap.
- `--` criteria: recommended held until segment placement +
  amount drops + segmented model work end-to-end, with
  generation/bone-meal/bees as named deferrals; a single Cross
  state must not earn `--`.
- Interim tint: accept plains-green stems everywhere until
  per-biome tint, or hold the row for the tint wave?
