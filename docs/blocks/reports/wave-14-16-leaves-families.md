# Waves 14-16 report — leaves families (spruce..mangrove)

Date: 2026-12-25 night run. Registry 314 -> 538 states (+224),
tiles 121 -> 129. Studied 85 -> 90 after wave-18 marking.

## Verdict first

All nine leaves species share one descriptor system. Distance
maintenance, decay, persistent placement and decay loot are
species-generic; oak legacy ids untouched.

## What landed

- `LEAVES_SPECIES` descriptor (name, base, sapling item/denom,
  tinted, map colour) + `leaves_props/leaves_state/is_leaves`.
  New species 28 contiguous states each: spruce 314, birch 342,
  jungle 370, acacia 398, cherry 426, dark_oak 454, pale_oak
  482, mangrove 510 (base = d1p0w0; item state d7p0w0 = base+24).
- Behavior: distance recompute through any leaves species,
  anchor any #logs (bamboo excluded), random-tick decay d7
  non-persistent with stale guard, species preserved on update.
- Loot per species: sapling 5% (jungle 2.5%), mangrove ->
  propagule 5% [verify rate], sticks 2% all, apple oak-only
  0.5% (dark oak apple unverified, not added).
- Tint: foliage tint spruce/birch/jungle/acacia/dark/mangrove;
  cherry (map 20) and pale fixed colour untinted.
- Faithful tiles both packs; creative inventory one entry per
  species; placed leaves persistent any species.

## Deferred

Tree placers per species (sapling growth still oak-only),
biomes, shears/silk self-drop, waterlogged decay leaves water,
per-biome tint, azalea/flowering leaves (separate family),
mangrove propagule hanging on leaves, cherry petal particles,
pale leaves map colour [verify], Fast-graphics opaque mode.

## Verification

fmt + clippy `-D warnings` clean, full workspace tests pass.
