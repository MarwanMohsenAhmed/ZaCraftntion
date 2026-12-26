# blackstone — deep analysis

Status: landed as state 797 (wave 35 batch, with polished 798,
polished bricks 799, gilded 800). One state, no properties.
Dump-verified identical in 26.1 (block 924, state 21831) and
1.21.11 (block 922, state 21629): hardness 1.5, blast
resistance 6.0, `mineable/pickaxe`, filterLight 15, emitLight
0, stack 64, self-drop, full-cube bounding box. Blackstone is
the Nether's cobblestone analogue — its identity is mostly in
recipes and generation, not the cube row.

## What is exact today

- Registry row `opaque_cube("zc:blackstone", 1.5, Pickaxe)` at
  state 797 (`crates/zc-registry/src/builtin.rs`), props arm
  blast 6.0, map colour 29 (COLOR_BLACK), Stone sound,
  `ToolTier::Wood` + `requires_correct_tool` — any pickaxe
  harvests, hand/wrong tool breaks slower with no drop,
  matching the dump `harvestTools` set (all seven pickaxes).
  Mining ticks therefore match cobblestone exactly (same
  1.5/6.0 row), as in vanilla.
- Faithful tile 322 on all six faces, present in both 32x and
  64x packs; block item row exists, stack 64, self-drop via
  the schema default.
- Non-flammable, not fuel, push reaction default (Normal),
  spawn surface default, opaque conduction — all match
  vanilla negatives (blackstone conducts redstone like stone).
- Opaque-cube props guard covers the arm, so silent deletion
  would fail tests (wave-23 lesson).

## Gaps

1. **No survival source.** Vanilla generation is Nether-only:
   basalt-deltas terrain (big blobs, 25 attempts/chunk, radius
   3–7, y 0–127, replacing netherrack), ore blobs in other
   Nether biomes (2 attempts/chunk, size 0–160, y 5–31 JE),
   bastion remnants, and piglin bartering (8–16 per gold
   ingot). There is no Nether dimension, bastion structure, or
   piglin; `zc-terrain` has zero blackstone. Today the block
   is creative-only. Do not fake with overworld scatter.
2. **Cobblestone-substitute identity absent.** Vanilla
   blackstone (with cobblestone and cobbled deepslate,
   mixable in one grid) crafts stone tools, furnace, and
   brewing stand, and repairs stone tools on an anvil — but
   explicitly NOT dispenser/dropper/piston/lever or
   andesite/diorite recipes (MC-177904, WAI). This is a
   tag-shaped rule (`#stone_tool_materials`-style group with
   a pinned exclusion list), and `zc-items` has no tag system:
   recipes name exact keys / `any_of` groups, and no recipe
   mentions blackstone at all. Landing it means an
   `any_of` stone-materials group on exactly the tool/furnace/
   brewing recipes — a blanket cobblestone→group sweep would
   wrongly include dispenser/piston when those land.
3. **Polishing recipes absent.** 4 blackstone → 4 polished
   blackstone (2×2, inventory-legal) and 4 polished → 4
   polished bricks, plus the full stonecutter ladder
   (1 blackstone → polished / bricks / chiseled / wall /
   stairs / 2 slabs at each tier). Both target blocks and
   items already exist, so the two 2×2 recipes are landable
   today with `needs_table: false`; stonecutter routes wait
   on the stonecutter. Cracked bricks (smelt polished bricks)
   wait on the furnace.
4. **Family shapes absent.** Blackstone slab/stairs/wall and
   the polished slab/stairs/wall/button/pressure-plate set
   are separate blocks (BLOCK-LIST 944–959), none landed.
   Stairs/wall wait on connection-shape geometry; slab on
   slab merge/clicked-half; button/plate on the redstone
   emission-profile work (polished plate is a mob-only
   detector in vanilla — identity, not a stone-plate clone).
5. **Note-block instrument absent.** Bass drum, like other
   stone-family blocks; blocked on the `BlockProps.instrument`
   field (shared with note block analysis). Must come from
   the mapping table, not be derived from sound group.
6. **Map colour 29 assumed.** COLOR_BLACK is the expected
   value [verify against Mojang data]; no pin test names this
   block, so a wrong value would pass silently — the same
   silent-error class as the wool/clay colours. Sound group
   Stone matches the vanilla `block.stone.*` sound events
   per Wiki, but is likewise unpinned.
7. **Consumers deferred:** snout smithing-template duplication
   (7 diamonds + template + blackstone), Stone Age advancement
   via blackstone-first, explosion drop decay (1/power,
   shared), Fortune/Silk (self-drop already correct, Silk is
   a no-op).

## Plan (dependency order)

1. XS: pin tests for hardness/blast/gate/map/sound; land the
   two 2×2 polishing recipes (`needs_table: false`).
2. With the recipe-tag/`any_of` group pass: stone-materials
   group on stone tools + furnace + brewing stand only, with
   the dispenser/dropper/piston/lever exclusion pinned by
   test before those recipes exist.
3. With shape-geometry wave: slab/stairs/wall family as one
   descriptor batch; button/plate with emission profiles.
4. With dimensions/structures: Nether generation (deltas +
   blobs at the constants above), bastions, piglin bartering.

`--` recommended held until a survival source (Nether
generation or bartering) and the cobblestone-substitute
recipes land; the cube row itself is exact.
