# Composter — deep analysis

Block: `minecraft:composter`. ZaCraftntion: **absent entirely** — no
state, item, tile, recipe, or behaviour arm names it
(`grep -rin composter crates/` is empty; `docs/blocks/BLOCK-LIST.md`
line 928 lists it unmarked). Allocation needed, counts only, no ids
claimed: **9 states / 1 item / 5 tiles**, plus an item-side
compost-chance table. No block entity: the whole machine state is
the `level` block-state property, which makes this the cheapest
workstation in the game to land honestly. Faithful tiles verified
present in both local clones (`composter_bottom.png`,
`composter_compost.png`, `composter_ready.png`,
`composter_side.png`, `composter_top.png`, f32 + f64).

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **9 states**: `level` int 0–8, default 0. Levels 1–7 are compost
  layers rising inside the bin; level 7 is full but not ready;
  level 8 is ready bone meal. Dump: 26.1 block 909, states
  21743–21751; 1.21.11 block 907, states 21541–21549. Identical
  rows in both versions.
- **Static row**: hardness 0.6, blast resistance 0.6, stack 64,
  emission 0, `filterLight` 0 (light passes through the open bin),
  drops itself at every level — breaking a full composter does
  **not** pay the bone meal or refund the inputs.
- **Tool**: axe-fastest (`mineable/axe`), **no harvest gate** —
  hand mining still drops it. Wooden-workstation class, same
  0.6/0.6 as the crafting table.
- **Shape**: open-top bin, not a solid cube. Four walls plus a
  floor; the compost surface rises with `level` inside. Entities
  can fall/stand inside the bin on the compost surface, and the
  outline/collision is the bin walls, so a player inside must jump
  out. Exact wall thickness and per-level surface heights are
  Mojang-model data `[verify]` — do not guess extents; this is a
  multi-box model (walls + floor + level surface), the same
  geometry class as candle/lever/stairs the owner already flagged.
  The dump's `boundingBox: block` / `transparent: false` do not
  capture this; `filterLight 0` is the tell.
- **Filling identity**: using a compostable item on the composter
  consumes one item (not in Creative) and rolls the item's compost
  chance to raise `level` by 1. **The first item into an empty
  (level 0) composter always succeeds** (100% regardless of tier);
  every later layer rolls the tier chance. A failed roll still
  consumes the item. Non-compostable items do nothing and are not
  consumed. At level 7 no more items are accepted.
- **Ready transition**: on reaching level 7 the composter schedules
  a tick and becomes level 8 after **20 ticks (1 second)**, with
  the top texture changing from `composter_compost` to
  `composter_ready`. This delay is observable and must not be
  collapsed into an instant level 7→8.
- **Harvest**: using the composter at level 8 (empty hand or any
  item `[verify]` sneak/held-item rules) pops out exactly **1 bone
  meal** as a dropped item and resets to level 0. Using it at
  levels 1–6 with a non-compostable item does nothing; there is no
  partial emptying.
- **Compost tiers** (chance per item after the guaranteed first):
  - **30%**: seeds (wheat/melon/pumpkin/beetroot/torchflower),
    pitcher pod, saplings, leaves (all species incl. plain azalea
    leaves), short grass, kelp, dried kelp, seagrass, sweet
    berries, glow berries, hanging roots, mangrove roots,
    mangrove propagule, moss carpet, pink petals, small dripleaf.
  - **50%**: dried kelp block, cactus, melon slice, sugar cane,
    tall grass, vines, twisting/weeping vines, nether sprouts,
    glow lichen, flowering azalea leaves.
  - **65%**: apple, azalea (bush), beetroot, carrot, potato,
    wheat, cocoa beans, flowers, ferns, mushrooms, mushroom stem,
    lily pad, melon (block), pumpkin, carved pumpkin `[verify]`,
    moss block, nether wart, roots (crimson/warped), sea pickle,
    shroomlight, big dripleaf, spore blossom.
  - **85%**: baked potato, bread, cookie, hay bale, mushroom
    blocks, nether wart block, warped wart block, flowering
    azalea (bush), torchflower, pitcher plant.
  - **100%**: cake, pumpkin pie.
  Expected items per bone meal with the guaranteed first layer:
  `1 + 6/p` → 21 (30%), 13 (50%), ≈10.2 (65%), ≈8.1 (85%), 7
  (100%). Negatives pinned: bamboo, poisonous potato, meat, fish,
  and bone meal itself are **not** compostable; grass block is
  Bedrock-only compostable, never in Java.
- **Comparator**: a comparator reading the composter outputs
  signal strength **equal to `level`** (0 empty … 7 full-not-ready,
  8 ready). No scaling. This is the cleanest analog-output proving
  case in the game: the value is literally the state property.
- **Hoppers**: a hopper above inserts compostable items (same
  chance roll, same guaranteed first layer); a hopper below
  extracts the bone meal only at level 8, resetting to 0. Side
  hoppers neither insert nor extract. A downward dropper above
  also feeds it `[verify]` dispenser/dropper exact rules.
- **Recipe**: 7 wooden slabs in a U (bottom row + both side
  columns), any wood species mixed `[verify]` tag membership —
  `#minecraft:wooden_slabs`. Survival-reachable the moment one
  slab species exists.
- **Farmer workstation**: an unemployed villager claiming a
  composter becomes a farmer; farmers harvest crops, compost
  surplus, and apply bone meal. Also generates in village farms.
- **Sound/map/instrument**: wood sound group; map colour, note
  instrument (bass drum for wood `[verify]`), flammability
  (wooden, ignite/burn odds `[verify]`), and furnace fuel value
  (workstations generally 300 ticks `[verify]` composter
  specifically) are not in the dump — pin from generator data,
  do not clone the crafting table blindly.
- **Particles**: green sparkle particles on a successful layer
  rise; fill sound per attempt `[verify]` success/failure sounds.

## 2. Current ZaCraftntion behaviour

- Nothing: no `zc:composter` state/item/tile/recipe/behaviour.
  `grep -rin composter crates/` returns zero hits.
- The output item exists but is inert: `zc:bone_meal` is a plain
  `material(...)` row (`crates/zc-items/src/lib.rs:442`) with no
  use behaviour anywhere — bone meal cannot be applied to
  saplings/crops/grass either, so even a working composter would
  pay into a dead-end item today.
- Compost data is scattered and consumerless: `LeavesSpecies`
  carries a `compost` field (30, flowering azalea 50) in
  `crates/zc-registry/src/builtin.rs:1330ff`, and per-block
  analyses pin tiers for saplings (30), mushrooms (65), moss
  block (65 `[verify]`), shroomlight (65), hay bale (85),
  nether/warped wart blocks (85), pumpkin (65) — but `ItemDef`
  (`crates/zc-items/src/lib.rs:45`) has **no compost-chance
  field**, so most of those numbers have nowhere to live.
- No use-on-block seam: `try_place` in
  `crates/zc-sim/src/interaction.rs:70` still hard-codes the lever
  toggle before hotbar validation; there is no held-item-use
  dispatch, no sneak-bypass, and no item-consumption channel from
  interaction back to inventory. Feeding a composter is
  inexpressible, exactly like door toggle, sign edit, axe strip
  in Creative, and jukebox insert.
- The scheduled-tick host for the 20-tick ready transition does
  exist: `zc-behavior` has delay/priority `ScheduleRequest`s and
  caller-seeded RNG (grass/leaves/sapling random ticks), so the
  level 7→8 timer and the chance roll have a deterministic home.
- No comparator, no analog-output channel, no hopper: the
  redstone source model is boolean 15-or-nothing, so comparator
  output = level (0–8) is unrepresentable twice over.
- Only one slab species exists (`zc:oak_slab`, bottom/top states,
  fuel 150), and its recipe leaks across planks species; the
  7-slab U recipe needs shaped crafting, which does not exist
  (`Recipe` is ingredient-count only, `craft_first` one-key).
- Villager is a placeholder wander/flee body
  (`crates/zc-entities/src/types.rs:41`, trading deferred): no
  professions, no workstation claiming, no farming AI.
- Meshing/physics extents are single-box `NonFull` tables
  duplicated across `zc-meshing` and `zc-physics` (already
  drifting — farmland/carpet needed lockstep fixes); an open bin
  with a rising interior surface cannot be expressed, and an
  inset-box approximation would look wrong in exactly the class
  the owner flagged for lever/candle/lantern.

## 3. Gap table

| # | Gap | Minecraft | ZaCraftntion | Size |
|---|-----|-----------|--------------|------|
| 1 | Block absent | 9 level states, 0.6/0.6 axe, self-drop | nothing | S |
| 2 | Use-on-block seam | feed item / harvest bone meal, consume outside Creative, sneak-bypass | lever hard-coded in `try_place`, no held-item dispatch | M (shared) |
| 3 | Compost chance data | 5 tiers on ~90 items | leaves descriptor only; `ItemDef` has no field | S data, M audit |
| 4 | Guaranteed first layer + roll | level 0→1 always; then tier %; failure still consumes | no roll, no consumption channel | S once 2 lands |
| 5 | Ready delay | level 7→8 after 20 ticks, texture swap | scheduled host exists, no composter arm | XS |
| 6 | Bin geometry | open walls + floor + rising surface, stand inside, `filterLight 0` | single-box extents, duplicated tables | M (shared multi-box) |
| 7 | Comparator analog | output = level 0–8 | no comparator, boolean power model | M (shared) |
| 8 | Hopper in/out | top feeds, bottom extracts at 8, sides inert | no hopper at all | L (shared) |
| 9 | Recipe | 7 wooden slabs U, mixed species | one slab species, no shaped crafting | S–M |
| 10 | Bone meal use | fertilise crops/saplings/grass/moss | item inert | M (shared seam) |
| 11 | Farmer/village | workstation claim, farming AI, village generation | placeholder villager | L (deferred) |
| 12 | Particles/sound/map/fuel | green sparkles, wood sound, `[verify]` rows | no particle engine, rows unpinned | S |

## 4. Dependency-ordered plan

1. **XS rows**: 9 states (level 0–8), 1 item, 5 Faithful tiles;
   props 0.6/0.6, axe-fastest no gate, `filterLight 0`, self-drop
   all levels, wood sound; pin map/flammability/fuel/instrument
   from generator data with `[verify]` resolved, not cloned.
   Interim shape: labelled deviation only — do not ship a solid
   cube claiming parity; the bin waits on multi-box geometry (6),
   but state/level logic is shape-independent.
2. **Item compost data**: add `compost_chance: u8` (0 = not
   compostable) to `ItemDef`; populate from the tier table for
   every landed item (leaves/saplings 30, flowering azalea leaves
   50, mushrooms/wheat/pumpkin/melon/moss/shroomlight 65, hay/
   wart blocks 85, bread when it lands, …); retire or mirror the
   leaves-descriptor field so there is one source of truth.
   Negative pins: bamboo, poisonous potato, bone meal = 0.
3. **Use-on-block seam** (shared with door/bed/furnace/jukebox):
   held-item dispatch before placement, sneak-bypass, consumption
   outside Creative, refusal without consumption for
   non-compostable/full. Composter arm: level 8 → pop 1 bone meal,
   reset 0; level <7 + compostable → consume, roll
   (level 0 guaranteed), level+1 on success; level 7 → refuse.
   Seeded RNG acceptance tests: first-item guarantee, tier rates
   over N rolls, failure-consumes, full-refusal, harvest-reset,
   break-at-8 pays no bone meal.
4. **Ready timer**: behaviour arm scheduling 20 ticks on entering
   level 7 → level 8, cancelled/ignored if broken or piston-moved
   meanwhile `[verify]` moved-composter timer behaviour.
5. **Recipe**: 7 slabs U once shaped crafting or a labelled
   ingredient-count approximation is owner-approved; any-species
   slab tag when slab family lands. Until then creative-only,
   stated plainly.
6. **Multi-box bin geometry** (shared wave): walls + floor +
   per-level compost surface in one extents source consumed by
   meshing, physics, and raycast; stand-inside and jump-out
   acceptance on the owner's machine.
7. **Comparator analog channel** (shared): composter as proving
   case, output = level; then hopper top-in/bottom-out when the
   hopper lands, sides inert pinned by test.
8. **Consumers**: bone-meal use-on-block (crops/saplings/grass/
   moss spread) so the output stops dead-ending; farmer
   profession + village generation last.

## 5. Owner questions

- Land the 9-state row + feeding logic before multi-box geometry
  (bin looks like an inset box meanwhile), or hold the whole
  block for the geometry wave? Recommendation: land logic with
  the use seam — it is the cheapest workstation and proves the
  seam — but label the shape deviation in the report.
- `--` criteria: recommended after feed/roll/harvest + ready
  delay + recipe + bin geometry; comparator/hopper/farmer as
  recorded shared deferrals, not blockers.
- Shaped-crafting approximation for the 7-slab recipe (ingredient
  count 7 slabs, any arrangement) vs waiting for the crafting
  grid — same open question as creaking heart and beds.
