# Wave 3 report — air, granite, polished_granite, diorite, polished_diorite

Date: 2026-12-25 night run. Studied 25/1168 (wave 5 analyses landed),
`--` still 0. Registry 164 -> 168 states, tiles 47 -> 51.

## Verdict first

Air was already at parity except one wrong data row, now fixed.
The four igneous cubes needed zero new architecture — exactly as their
analyses predicted — and landed as data: registry row + Phase-0 props
+ item + Faithful tile in both packs + polished crafting recipe.
What keeps them from `--` is not the cubes: terrain pockets, family
shapes (slab/stairs/wall), stonecutter, and quartz renewal recipes.

## Per block

### air — props fixed, family deferred
`zc:air` now carries Minecraft props: replaceable, not a spawn
surface, not sight-opaque, sound None, no drop. Sim placement now
reads `props.replaceable` from schema instead of hardcoding
air/fluid (wire placement replacement comes with it, Minecraft-true).
Deferred by design: cave_air/void_air variants (need air-family flag
migration across ~30 `is_air()` sites; storage identity is an owner
decision), void below -64 and 384 height (save-format decisions).

### granite / polished_granite — cubes done
1.5 hardness, blast 6, any pickaxe required, drops itself, map
colour 10 (not stone 11), stone sound, mining table = stone
(hand 150 no drop, wooden 23, diamond 6). Faithful tiles 32/64.
Polished: 2x2 granite -> 4 recipe. Deferred: terrain pockets
(size-64 blobs; exact Java parameters need Mojang worldgen data —
Wiki numbers are Bedrock-scoped, not used), slab/stairs/wall family
(497 states, connection engine), stonecutter, diorite+quartz renewal
(no quartz/Nether yet), mason trades, ocean-ruin generation.

### diorite / polished_diorite — cubes done
Same numbers, map colour 14 QUARTZ, drops itself. Polished 2x2 -> 4.
Deferred: pockets (2 tries/chunk y0..60 + 1/6 y64..128 per Wiki,
statistical parity only until worldgen data), family, stonecutter,
cobble+quartz crafting, granite/andesite ingredient recipes (andesite
wave), structures/trades.

## Verification

fmt + clippy `--workspace --all-targets -D warnings` clean, full
workspace tests pass. Count-sensitive tests now derive from
BUILTIN_COUNT / BUILTIN_TILE_COUNT instead of hard numbers, so future
waves stop breaking them. Owner verdict pending. Next: wave 4
(andesite, polished_andesite, coarse_dirt, podzol, spruce_planks),
then wave 5 planks species with mixed-species `#planks` crafting
(analyses flagged oak-hardcoded recipes — fixing there), atlas
growth before wave 6 (51/64 tiles now).
