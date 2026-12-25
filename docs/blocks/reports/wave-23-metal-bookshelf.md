# Wave 23 report — metal blocks, bricks, bookshelf, mossy, diamond

Registry 643 -> 650, tiles 181 -> 188. Studied 114 -> 120.

- gold_block/iron_block/diamond_block (643/644/648): tiers
  iron/stone/iron, 9 ingot/gem <-> block recipes, ingot items
  pulled forward (smelting source still absent).
- bricks (645): 4 brick -> bricks; clay/brick smelting absent.
- bookshelf (646): drops 3 books, recipe 6 planks + 3 books,
  book/paper/leather items. Enchanting boost deferred.
- mossy_cobblestone (647), deepslate_diamond_ore (649, iron
  tier, diamond drop, XP deferred).
- Flower data audit fixes: map 7 PLANT not dye colours,
  replaceable false, flammability 60/100; dead bush map 13
  fuel 100; brown mushroom emission 1 map 26; dye recipes
  yellow/red + golden dandelion.

Verified fmt/clippy -D warnings/full tests.

ERRATUM (same night): the seven props arms were deleted by a
flower-audit region replace before commit 91af032, so tiers/
blast/map claims were not live. Restored with Wiki-verified
values (gold map 30, iron map 6 + Iron sound, bricks map 28,
bookshelf flammability/fuel, mossy map 11) plus an
opaque-cube props guard test so anchor collisions fail loudly.
