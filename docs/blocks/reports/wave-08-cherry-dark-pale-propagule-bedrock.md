# Wave 8 report — cherry_sapling, dark_oak_sapling, pale_oak_sapling, mangrove_propagule, bedrock

Date: 2026-12-25 night run. Studied 45/1168, `--` still 0.
Registry 196 -> 204 states, tiles 72 -> 76.

## Verdict first

Four more plant rows ride the wave-7 sapling system; bedrock's
four small parity fixes landed. A def-ordering bug was caught by
the wave-7 pop test (new defs inserted before sapling defs shifted
ids) and fixed by reordering + hardening the cube-append tool to
append at the end of BUILTIN_DEFS.

## Per block

- **cherry/dark_oak/pale_oak saplings** (196-198 + stage1 200-202):
  Cross, support/pop, stage advance, fuel 100, Faithful tiles.
  Dark/pale are mega-only in Minecraft: a lone sapling correctly
  never grows a tree here either (stage 1 parks); 2x2 growth waits
  for their log/leaves. Cherry branching tree likewise deferred;
  no pink petals from growth (worldgen only).
- **mangrove_propagule** (199/203): standing form only, no light
  gate (decompiled behaviour, special-cased), fuel 100. Deferred:
  hanging age 0-4 form under leaves, waterlogged planting, mud
  support, mangrove tree with prop roots.
- **bedrock**: map colour 11, stone sound, `spawn_surface=false`
  (mobs no longer spawn on it), item row appended (`/give bedrock`
  resolves, survival-unobtainable: no recipe/loot), and creative
  instant-break now breaks it (sim guard removed; survival refusal
  remains in break_ticks). Test updated to parity. Deferred: void
  damage below y-64 (invisible floor remains - owner call),
  dimensions, wither/dragon immunity tags.
- Bonus catch from wave-10 coal analysis: coal fuel 0 -> 1600
  ticks (`fuel_material` helper) before the furnace wave ships it
  broken.

## Verification

fmt + clippy `-D warnings` clean, full workspace tests pass.
Next: wave 9 red_sand + registry-aware gravity wake scheduling,
lava delay 15 -> 30 + player lava damage, water falling state;
suspicious blocks wait for block-entity loot + brush.
