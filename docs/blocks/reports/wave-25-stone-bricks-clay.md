# Wave 25 report — stone bricks, clay, terracotta + audit fixes

Registry 668 -> 674, tiles 200 -> 206. Studied 129 -> 135.

- stone_bricks/mossy/cracked/chiseled (668-671): 1.5/6.0
  pickaxe gate, recipe 4 stone -> 4 stone bricks.
- clay (672): drops 4 clay balls, 4 balls -> clay.
- terracotta (673): 1.25/4.2 pickaxe gate; smelting source
  deferred (furnace).
- Audit fixes: wheat/clay/redstone loot arms actually landed
  (silent replace no-op caught by wheat analysis), seeds
  plantable item, wool map colours corrected (7 of 16) +
  fuel 100, farmland map 10 + physics 15/16 box.

Verified fmt/clippy -D warnings/full tests.
