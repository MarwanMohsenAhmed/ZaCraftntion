# Wave 6 report — pale_oak_wood, pale_oak_planks, mangrove_planks, bamboo_planks, bamboo_mosaic

Date: 2026-12-25 night run. Studied 35/1168 (+ wave 8 analyses done,
40 after marking), `--` still 0. Registry 179 -> 186 states,
tiles 62 -> 67, atlas capacity 64 -> 256.

## Verdict first

The atlas ceiling is gone: grid 8x8 -> 16x16 (256 tiles), untinted
mask u64 -> [u64; 4] through atlas/resource-pack/renderer and 8 mask
words in the WGSL uniform. Faithful atlas is now 1024px (32x) /
2048px (64x) - watch VRAM on the Vega, owner verdict. All five
blocks landed; pale_oak_wood is the first non-oak log-family block
with real axis states and clicked-face placement.

## Per block

- **pale_oak_wood** (183-185, axis x/y/z): bark tile all faces,
  2.0/2.0 axe, flammability 5/5, fuel 300, drop self, placement axis
  from clicked face, creative list hides axis variants. Map colours
  14 (y) / 11 (lying) are INFERRED per analysis 1.3 - verify before
  `--`. Deferred: pale log/stripped family, axe-strip (no stripped
  target yet), 4 wood -> planks species recipe, pale garden source.
- **pale_oak_planks**: map 14 QUARTZ (not 36), generic planks arm,
  in PLANKS group.
- **mangrove_planks**: map 28 COLOR_RED (not 26), PLANKS member.
- **bamboo_planks**: map 18 COLOR_YELLOW (analyses conflicted 18 vs
  22; 22 is light gray, rejected - verify), new
  `SoundGroup::BambooWood`, PLANKS member.
- **bamboo_mosaic**: explicitly NOT in PLANKS; own props arm
  (3.0 blast, map 18, BambooWood, flammability 5/20), fuel 300,
  recipe 2 bamboo planks -> 1 mosaic. The generic `_planks` guard
  trap (default props + wrong drop) is closed by the explicit arm.

All planks: 2.0/3.0 axe self-drop flammability 5/20 fuel 300
Faithful 32/64. Deferred: species log/leaves/biome sources, family
shapes, fire/furnace consumers.

## Verification

fmt + clippy `-D warnings` clean, full workspace tests pass
(atlas dimension/mask tests updated to 16x16, UI entries
reg.len()-40). Next: wave 7 saplings need cross geometry + support
+ tree placer (biggest system yet) - sequencing decision in report
to owner; wave 8 bedrock fixes are small (creative break, spawn
surface, map colour, item row).
