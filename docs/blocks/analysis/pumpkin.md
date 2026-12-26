# Pumpkin — deep analysis

Block: `pumpkin` (with `carved_pumpkin` as its inseparable partner).
ZaCraftntion state **676** landed wave 26; carved is 677.
Dump-verified against minecraft-data 26.1 (block 360, single state
8332) and 1.21.11 (block 359, state 8131): identical rows.

## 1. Minecraft spec

- **One state, no properties.** Unlike carved pumpkin (facing ×4),
  plain pumpkin has no facing: top/bottom texture, identical sides.
  Hardness 1.0, blast 1.0, axe-fastest, hand harvests (no gate),
  opacity/filterLight 15, emission 0, full-cube collision/targeting,
  stack 64, self-drop. Map colour COLOR_ORANGE (15). Sound: wood
  type. Not flammable, not fuel. Push reaction normal.
- **Carving:** shears used on a placed pumpkin convert it to
  `carved_pumpkin` facing the player, drop 4 pumpkin seeds, cost 1
  shears durability. This is the *only* survival source of carved
  pumpkin and a seed source. Carved pumpkin is also wearable as a
  helmet (enderman eye-contact protection, overlay) and is the
  head block for iron/snow golem construction (T-shape / column,
  placed last) — plain pumpkin does **not** work for golems.
- **Farming:** pumpkin stem (age 0–7) on farmland; mature stem
  tries to place a pumpkin on adjacent farmland/dirt/grass/etc.
  (side cell must be air above a valid ground block), stem becomes
  `attached_pumpkin_stem` facing the fruit. Breaking the fruit
  leaves the attached stem, which regrows fruit. Seeds from
  carving, stem loot (age-scaled), chests, wandering trader.
- **Crafting:** pumpkin + sugar + egg → pumpkin pie (food).
  Pumpkin seeds → 4 seeds item from 1 pumpkin in grid (shapeless)
  [verify exact: 1 pumpkin → 4 seeds]. Composter: pumpkin 65%
  [verify], seeds 30% [verify].
- **Generation:** pumpkin patches in most overworld biomes
  (rare, surface), woodland mansion farms, taiga village farms,
  pillager outposts [verify list]. Villager farmer trades.
- **Note-block instrument:** bass drum (wood-family) [verify].
  Bees/foxes: foxes can carry; no special mob interaction.
  Endermen can pick up and place pumpkins (carved too).

## 2. ZaCraftntion today

- State 676 `opaque_cube("zc:pumpkin", 1.0, ToolTag::Axe)`, props
  arm shared with carved: blast 1.0, map 15, `SoundGroup::Wood`.
  No harvest gate — correct. Self-drop via schema default; item
  row `block_item` exists, stack 64.
- Tiles: `pumpkin_top` 208 up/down, `pumpkin_side` 209 sides —
  correct for plain pumpkin in both Faithful packs.
- **Carved pumpkin is wrong visually:** single state 677 with the
  carved face texture on **all four sides** (`tiles.rs` match arm
  returns `CARVED_PUMPKIN` for every non-vertical direction).
  Minecraft carved has the face on exactly one side (`facing`),
  plain side texture elsewhere. This is the visible defect.
- No shears item, no use-on-block seam, so carving is impossible;
  carved pumpkin is creative-only. No pumpkin seeds, sugar, egg,
  or pie items; no stem/attached-stem blocks; no golems; no
  helmet/armour slots; no composter; terrain generates no
  pumpkins. Survival-obtainable today: **no** (no source at all).

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Static row | 1.0/1.0 axe, map 15, wood | exact | — |
| Tiles | top/side | exact | — |
| Carved facing | 4 states, face one side | 1 state, face all sides | High (visual) |
| Carving | shears → carved + 4 seeds | absent (no shears/seam) | High |
| Farming | stem ages, attached stem, fruit placement | absent | High |
| Recipes | pie, seeds | absent (no ingredients) | Medium |
| Golems | carved head construction | absent | Medium |
| Helmet | carved wearable, enderman rule | absent | Low |
| Generation | patches, structures | absent | Medium |
| Compost/instrument | data | no fields | Low |

## 4. Plan (dependency order)

1. **Carved facing (XS, do first):** append 3 carved states
   (677 stays facing-north default), placement arm sets facing
   opposite player look (face toward player), tile arm returns
   face tile only on the facing side, `pumpkin_side` elsewhere.
   Owner: zc-registry + zc-meshing + zc-sim placement.
2. **Shears + use-on-block seam (shared):** shears item
   (2 iron ingots), general use dispatch; carve arm converts
   676 → carved facing player, drops 4 `zc:pumpkin_seeds`
   (new item), 1 durability. Same seam unblocks axe-strip
   Creative fix, hoe tilling, door toggle.
3. **Stem farming:** `pumpkin_stem` age 0–7 cross states +
   `attached_pumpkin_stem` facing ×4; growth reuses wheat
   growth-points function; fruit placement rule + attached
   conversion; seeds plantable on farmland like wheat seeds.
   Melon stem shares the machinery (descriptor pair).
4. **Recipes/food:** sugar (sugar cane), egg (chicken), pie as
   food item (needs food/eating system), seeds shapeless.
5. **Generation:** surface patch feature in terrain scatter;
   structure farms wait for structures.
6. **Golems/helmet:** with entity construction + armour waves;
   pin negative: plain pumpkin never triggers golem, carved
   required, head placed last.

## 5. Architecture blockers

- Use-on-block seam (shared with door/bed/furnace/hoe/shears) is
  the single blocker for carving; no pumpkin-specific design.
- Facing placement context (player yaw) exists for pistons/
  command blocks; carved reuses it.
- Crop-growth function should be family-shared (wheat analysis
  already recommends extracting `growth_points`).

## 6. Owner questions / uncertainties

- `--` criteria: recommend held until carved facing + carving +
  stem farming land; static row alone is exact but the block is
  survival-unobtainable and its partner renders wrong.
- [verify] seeds recipe count, compost chances, instrument,
  generation biome list against Wiki/decompiled before coding.
- Helmet overlay/enderman rule scope when armour lands.
