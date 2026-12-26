# nether_bricks — deep analysis

Status: landed as state 680 (wave 26). One state, no properties.
Dump-verified identical in 26.1 (block 381, state 9334) and
1.21.11 (block 380, state 9133): hardness 2.0, blast resistance
6.0, `mineable/pickaxe`, filterLight 15, emitLight 0, stack 64,
self-drop, full-cube bounding box.

## What is exact today

- Registry row `opaque_cube("zc:nether_bricks", 2.0, Pickaxe)`
  at state 680 (`crates/zc-registry/src/builtin.rs`), props arm
  blast 6.0, map colour 28 (COLOR_RED), Stone sound,
  `ToolTier::Wood` + `requires_correct_tool` — any pickaxe
  harvests, hand/wrong tool breaks slower with no drop, matching
  the dump `harvestTools` set (all seven pickaxes incl. copper
  and netherite tiers).
- Faithful tile 215 on all six faces, present in both 32x and
  64x packs; block item row exists, stack 64, self-drop via the
  schema default.
- Non-flammable, not fuel, push reaction default (Normal),
  spawn surface default — all match vanilla negatives.
- Opaque-cube props guard covers the arm, so silent deletion
  would fail tests (wave-23 lesson).

## Gaps

1. **No survival source.** Vanilla: smelt netherrack → nether
   brick item, 4 items → nether bricks (2×2, inventory-legal);
   also fortress loot/generation. Neither the `nether_brick`
   item nor any recipe exists in `zc-items`, and smelting waits
   on the furnace/block-entity wave. Today the block is
   creative-only. The 2×2 recipe must land with
   `needs_table: false` once the item exists.
2. **Family absent.** Slab, stairs, fence, wall, cracked
   (smelt nether bricks), chiseled (2 slabs / stonecutter) and
   red nether bricks (2 nether brick + 2 nether wart) are all
   separate blocks, none landed. Stairs/fence/wall wait on
   connection-shape geometry; slab on slab merge/clicked-half.
   Stonecutter conversions (1 → slab/stairs/wall/fence/chiseled)
   wait on the stonecutter.
3. **No generation.** Nether fortresses are the natural source
   and the wither-skeleton/blaze spawn context; there is no
   Nether dimension, fortress structure, or fortress-spawn
   rules. Do not fake with terrain scatter.
4. **Sound group unverified.** Arm uses generic Stone.
   Vanilla nether bricks have a dedicated sound type in current
   versions [verify against Mojang data]; if confirmed, needs a
   `SoundGroup::NetherBricks` variant rather than a silent
   Stone default.
5. **Note-block instrument absent.** Bass drum, like other
   stone-family blocks; blocked on the `BlockProps.instrument`
   field (shared with note block analysis). Must come from the
   mapping table, not be derived from sound group.
6. **Map colour 28 assumed.** COLOR_RED is the expected value
   for the dark-red brick [verify]; no pin test names this
   block, so a wrong value would pass silently. Add a pin test
   with the family wave.
7. **Explosion drop decay / Fortune / Silk** — shared systems,
   self-drop is already correct so Silk is a no-op here;
   explosion loot decay (1/power) applies as for all blocks.

## Plan (dependency order)

1. XS: pin tests for hardness/blast/gate/map; verify sound
   group and map colour against Mojang data.
2. With furnace wave: `nether_brick` item, smelt netherrack,
   2×2 recipe (inventory-legal), cracked via smelting.
3. With shape-geometry wave: slab/stairs/fence/wall/chiseled/
   red family as one descriptor-driven batch.
4. With dimensions/structures: fortress generation + spawn
   rules.

`--` recommended held until survival source (smelting + recipe)
and family geometry land; the cube row itself is exact.
