# Wave 4 report — andesite, polished_andesite, coarse_dirt, podzol, spruce_planks

Date: 2026-12-25 night run. Studied 30/1168 (wave 6 analyses landed),
`--` still 0. Registry 168 -> 174 states, tiles 51 -> 57/64.

## Verdict first

Five data-only cubes on existing systems, plus two shared fixes the
analyses demanded: a generic `_planks` props arm with per-species map
colours (spruce 34, never oak's 13) and recipes for coarse dirt and
andesite renewal. Spruce planks exist but have no survival source yet
(no spruce log/biome) and generic recipes still name oak planks —
wave 5 fixes that with mixed-species `#planks` crafting.

## Per block

- **andesite / polished_andesite**: 1.5/6, pickaxe-required self-drop,
  map colour 11, Faithful tiles; polished 2x2 -> 4; renewal recipe
  diorite + cobblestone -> 2 andesite. Deferred: pockets, family
  slab/stairs/wall, stonecutter.
- **coarse_dirt**: 0.5/0.5 shovel self-drop, map 10, gravel sound;
  grass spread cannot convert it (spread targets exact dirt state —
  immune by construction); recipe 2 dirt + 2 gravel -> 4. Deferred:
  hoe->dirt / shovel->path conversions (tool-use wave), biome patches.
- **podzol + podzol_snowy**: 0.5/0.5 shovel, drops dirt, map 34,
  inert (no spread/decay/random tick), top/side Faithful tiles,
  snowy state reusing snow tiles, creative inventory hides snowy
  variant. Deferred: taiga generation, silk-touch self-drop,
  snowy derivation with snow layers.
- **spruce_planks**: 2/3 axe, flammability 5/20, fuel 300, map 34,
  generic planks arm. Deferred: spruce log/leaves/biome source,
  family shapes, `#planks` mixed crafting (wave 5), fire/furnace.

## Verification

fmt + clippy `-D warnings` clean, full workspace tests pass.
Atlas 57/64 tiles: wave 5 planks (+5) fits at 62; atlas growth +
tint-mask widening required before wave 6 families. Owner verdict
pending. Next: wave 5 planks species + mixed `#planks` crafting,
report; wave 6 (pale oak wood/planks, mangrove, bamboo, mosaic)
analyses already studied.
