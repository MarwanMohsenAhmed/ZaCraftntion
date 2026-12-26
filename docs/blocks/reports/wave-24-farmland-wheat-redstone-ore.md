# Wave 24 report — farmland, wheat, redstone ore

Registry 650 -> 668, tiles 188 -> 200. Studied 125 -> 129.

- farmland (650-657 moisture): 15/16 box, hydration scan
  water within 4 horizontal, dry reverts to dirt without crop,
  drops dirt. Hoe tilling use-on-block deferred (no seam yet);
  creative-placeable.
- wheat (658-665 age): cross crop, light>=9 growth simplified
  1/4 roll (exact growth-speed formula deferred), mature loot
  wheat + seeds, immature seed, bread recipe, placement gate
  farmland-only, support pop. Seed planting from inventory
  deferred with use-on-block seam.
- redstone_ore pair (666/667): iron tier, 4-5 dust loot.
- Placement support gates for ground plants (refuse instead of
  pop-after-place).

Verified fmt/clippy -D warnings/full tests.
