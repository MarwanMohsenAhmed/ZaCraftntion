# Stonecutter — deep analysis

Block: `minecraft:stonecutter`. ZaCraftntion: **absent entirely** —
no state, item, tile, recipe, GUI, or behaviour arm names it
(`grep -rin stonecutter crates/` is empty; `docs/blocks/BLOCK-LIST.md`
lists it unmarked). Allocation needed, counts only, no ids claimed:
**4 states / 1 item / 4 tiles** (top, side, bottom, saw; the saw tile
is animated in Faithful and must be cropped to its first frame like
prismarine/magma until animated textures land). Faithful tiles
verified present in both local clones (`stonecutter_top.png`,
`stonecutter_side.png`, `stonecutter_bottom.png`,
`stonecutter_saw.png` + `.mcmeta`, f32 + f64); none are in the
bundled packs yet. Its identity is not the cube row — it is a
**second recipe engine** (one input → player-chosen output) plus a
GUI, and neither exists here.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **4 states**: `facing` ∈ {north, south, west, east}, default north
  in the dump; placement faces the saw **toward the placer**
  (inverted vs piston, same convention as carved pumpkin / end
  portal frame). Dump: 26.1 block 847, states 20801–20804;
  1.21.11 block 845, states 20599–20602. Identical rows.
- **Static row**: hardness 3.5, blast resistance 3.5, stack 64,
  emission 0, drops itself. `filterLight` 0 in the dump despite
  `transparent: false` — it is **not a full cube**: collision and
  outline are a slab-like box **9/16 tall** (dump collision shape
  `[0, 0, 0, 1, 0.5625, 1]`), so it does not suffocate, does not
  conduct redstone like a cube `[verify conductor flag]`, light
  passes over/through the cell, and mobs can step/jump onto it.
  The saw blade is a thin vertical plane standing proud of the
  9/16 base in the model but is **not** part of the collision box —
  rendering it as a stretched inset box would join the
  lever/torch/lantern approximation class Marwan already flagged.
- **Tool**: pickaxe-fastest (`mineable/pickaxe`) **with harvest
  gate** — dump `harvestTools` lists all seven pickaxes (wooden,
  copper, stone, golden, iron, diamond, netherite), so any pickaxe
  harvests and hand/other tools drop nothing. Note the gate is
  any-pickaxe, not stone-tier like the copper family.
- **Crafting recipe**: 1 iron ingot over 3 stone (shaped, needs a
  crafting table) → 1 stonecutter. Both ingredients already exist
  here (`zc:iron_ingot`, `zc:stone`), so the recipe is landable the
  moment the item exists — but shaped patterns are approximated by
  ingredient counts in our `Recipe`, an accepted deviation to label.
- **Use identity — the stonecutting GUI**: using the block opens a
  menu with one input slot and a scrollable list of outputs for
  whatever stone-like block is inserted; picking an output converts
  **1 input → 1 output**, except slabs which yield **2**. No fuel,
  no time, no XP (unlike furnace), unlimited repeat while input
  lasts, shift-click bulk conversion. The conversion is
  **lossless-count but one-way**: you cannot un-cut stairs back to
  the base block, and the stonecutter route is strictly more
  efficient than crafting for stairs/walls (1:1 vs 6→4 / 6→6).
- **Recipe set is data, not code**: vanilla stonecutting recipes
  cover stone, cobblestone, stone bricks (+mossy/cracked/chiseled),
  granite/diorite/andesite (+polished), sandstone/red sandstone
  (+cut/chiseled/smooth), quartz (+chiseled/pillar/smooth),
  prismarine, purpur, nether bricks, red nether bricks, blackstone
  family, deepslate family, tuff family, mud bricks, resin bricks,
  copper family (block → cut/chiseled/grate/bulb-stage-preserving),
  end stone bricks, brick block, and their slab/stairs/wall forms
  where those exist. Exact table must be transcribed from Mojang
  recipe data, not hand-invented `[verify count]`. Many outputs are
  blocks we have already landed as cubes (stone bricks, polished
  igneous, sandstone family, quartz family, blackstone, deepslate,
  tuff, mud bricks, cut/chiseled copper) — today they are
  creative-only or crafting-gated precisely because this engine is
  missing; several analyses (blackstone, chiseled copper, mud
  bricks) already pin stonecutter routes as their survival source.
- **Villager workstation**: a stonecutter is the mason's job-site
  block; an unemployed villager within range claims it and becomes
  a mason (trades: clay/brick/stone/quartz/terracotta economy).
  No villager professions exist here (villager is a placeholder
  entity), so this is a recorded consumer, not a blocker.
- **Generation**: mason houses in villages contain one; no
  structures system exists, so survival source is crafting only
  until villages land.
- **Negatives pinned**: no block entity (nothing is stored — closing
  the GUI returns the input; a hopper cannot insert/extract, unlike
  furnace/chest), no redstone interaction, no comparator output,
  not flammable, saw does not damage entities standing on it,
  piston push reaction normal `[verify]`, map colour stone-grey
  `[verify 11]`, sound stone group `[verify dedicated type]`,
  note-block instrument bass drum `[verify]`.

## 2. Current ZaCraftntion behaviour

- Nothing: no `zc:stonecutter` state/item/tile/recipe; `/give
  stonecutter` cannot resolve. The 9/16 shape has a home waiting —
  `BlockShape::NonFull` with extents tables in meshing and physics
  (carpet 1/16 and farmland 15/16 already landed this way) — but
  the saw plane needs the multi-box model wave, and the two extents
  tables are duplicated and known to drift.
- **No second recipe engine**: `zc-items::Recipe` is crafting-only
  (ingredients + `any_of` + `needs_table`), resolved by
  `craft_first(table_in_reach)` behind the viewer's one-key X.
  There is no station field, no one-input-many-outputs choice, and
  no output-selection UI — `craft_first` picks for the player,
  which is exactly wrong for a stonecutter (the choice *is* the
  mechanic). Reusing `Recipe` with a `needs_stonecutter` flag would
  silently auto-pick the first output; do not.
- **No GUI screen**: `zc-ui::Screen` has None/Pause/Inventory/
  Settings/Death/Help; no container/station screen, no slot
  interaction model, no recipe-list widget. The UI redesign
  (mockups first, ordered 2026-12-25) is the natural home.
- **No use-on-block seam**: `try_place` still hard-codes the lever
  toggle; opening a station GUI on use, with sneak-bypass to place
  against it, cannot be expressed. Same seam doors/beds/furnace/
  jukebox wait on.
- Facing placement exists in embryo (piston/command orientation
  from look direction, log axis from clicked face) but the
  toward-placer horizontal facing is its own convention to pin.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Block row (4 facing states) | 3.5/3.5, any-pickaxe gate | absent | XS data |
| Shape | 9/16 base + saw plane, filterLight 0 | absent; NonFull extents ready, saw needs multi-box | M (model wave) |
| Crafting recipe | iron ingot + 3 stone | ingredients exist, item absent | XS |
| Stonecutting engine | 1→1 (slabs 1→2), player-chosen | no station recipes at all | **identity** |
| GUI | input slot + output list | no station screen | **identity** |
| Use seam | open GUI, sneak-bypass | lever hard-coded in `try_place` | shared blocker |
| Recipe data table | ~100+ conversions `[verify]` | none; many outputs already landed | M data |
| Mason workstation | job site + trades | no professions | deferred consumer |
| Village generation | mason house | no structures | deferred |
| Animated saw tile | animated | crop first frame (established rule) | XS |

## 4. Plan (dependency-ordered)

1. **XS row**: 4 facing states, 1 item, 4 tiles (saw cropped),
   NonFull 9/16 extents in both meshing and physics tables,
   any-pickaxe gate, crafting recipe; pin tests (gate, extents,
   recipe resolution). Labelled interim: saw plane approximated or
   omitted until multi-box models — owner's call, do not stretch
   the saw tile over the base box.
2. **Stonecutting data + engine** (`zc-items`): separate
   `StonecuttingRecipe { input, result, count }` table transcribed
   from Mojang data, query `outputs_for(input)`; unit tests pin
   slab ×2, one-way negatives, copper stage preservation. Keep it
   out of crafting `Recipe`/`craft_first`.
3. **Use-on-block seam** (shared): station-open intent, sneak
   bypass; stonecutter as a proving case alongside door toggle.
4. **GUI screen** in the UI redesign: input slot, output list with
   counts, click/shift-click conversion, close returns input.
   Interim before GUI: none recommended — an auto-picking X-key
   conversion would fake the mechanic.
5. **Consumers**: mason profession + trades with villager work;
   village mason-house generation with structures; animated saw
   with animated textures.

## 5. Owner questions

- Land the inert row + recipe now (creative decoration, honest
  label) or hold until engine + GUI land together? Several landed
  families' survival routes wait on this block either way.
- `--` criteria: recommended only after engine + GUI + full recipe
  table work end-to-end; mason/village as later consumers.
- Interim saw rendering: omit blade, inset-box approximation, or
  wait for multi-box model wave?
