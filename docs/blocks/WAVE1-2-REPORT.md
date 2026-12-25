# Block-by-block programme — wave 1+2 report (2026-12-25)

Studied (`-` in BLOCK-LIST): grass_block, dirt, stone, cobblestone, sand,
gravel, oak_log, oak_leaves, oak_planks, glass = 10 / 1168.
Done (`--`): none yet — see criteria below. Reports: `docs/blocks/analysis/`.

## Architecture / logic that had to change (owner question)

The 5 wave-1 blocks themselves were almost exact as data rows. Every real
problem was shared architecture, in order of severity:

1. **Fluid interaction model was wrong** (cobblestone): flow-into-target
   conversion overwrote the water cell and made obsidian from source lava
   flowing sideways. Minecraft is contact-based and converts the lava
   cell. Fixed: `contact_solidify` in zc-behavior, tests assert both cells.
2. **Schema could not express Minecraft** (all 5): no blast resistance
   (TNT used hardness proxy), no push reaction (piston used hardness;
   leaves were pushable, obsidian only immovable by accident), no tool
   tier/drops, no gravity/random-tick/replaceable/spawn-surface flags.
   Fixed: `BlockProps` Phase-0 row with Minecraft values; TNT, piston,
   falling dispatch, and natural spawn now read data, not heuristics.
3. **Random-tick dispatch missing** (grass/dirt/leaves): sampler existed
   in zc-sim unwired, behavior had no entry, stored sky light is noon
   forever. Fixed: `BehaviorEngine::random_tick` + `sky_darkening` param,
   grass spread/decay exact rules, viewer wiring at randomTickSpeed 3.
4. **No items/mining/drops** (all 5): creative instant-break only.
   Fixed: new `zc-items` engine (55 items, tools with Minecraft
   speed/tier/durability, 36-slot inventory, exact mining ticks, loot
   incl. gravel flint 10% and leaves table), real `ItemDrop` entities
   (pickup delay, 5-min despawn), viewer Survival mode on F4
   (hold-to-mine, drops, pickup, place-consume, tool break).
5. **Falling model wrong** (sand/gravel): cell teleport at 10 b/s vs
   Minecraft falling-block entity (accel 0.04, drag 0.98, terminal
   39.2), torch landing inverted (we delete the torch; Minecraft breaks
   the sand into an item). NOT fixed yet — designed in sand.md: entity in
   zc-entities, behavior emits spawn outcomes. Item drops (its
   prerequisite) now exist, so this is unblocked.
6. **Tint/render bugs found by wave 2**: Faithful leaves+water tiles are
   greyscale but tint was disabled (grey leaves/water in game); clear
   glass was Translucent, Java is Cutout. Fixed both; shader tints set
   to exact plains colours. Per-biome tint still deferred (per-vertex
   RGB + biome provider, shared with leaves/water).
7. **State representation decision** (leaves/log/planks/glass families):
   Minecraft state ids (u16 fits 35,723), not side data. Keys must encode
   properties until save v2. Waterlogging as a state axis must be decided
   before family waves. Connection-shape geometry (stairs/fence/pane/
   wall) needs multi-box collision + neighbour-derived states — one
   shared engine, not per-block hacks. Atlas 42/64 tiles; mask is u64,
   growth needed before stained/pane/wood waves.

Also landed: snowy grass state id 124 + Faithful snow tiles (41/42 pack
tiles), lava opacity 15->1 (filterLight), lever hardness 0->0.5,
bottom slabs spawn-proof.

## Commits (all pushed)

- `4100821` BLOCK-LIST 1168
- `348f800`/`7dbbb43` wave-1 analyses (5)
- `0e0ced6` fluid contact rules
- `977b1dc` Phase-0 BlockProps + tint/glass fixes
- `96a411b` wave-2 analyses marked studied (10)
- `5b0af1e` random tick + grass + snowy
- `aa01138` zc-items + item drops + Survival F4

Verified each step: fmt, clippy --workspace --all-targets -D warnings,
workspace tests. Owner's Windows/Vega run remains the visual/feel verdict.

## `--` (done) criteria and what blocks the first five

A block earns `--` when: properties exact, states exact, behavior exact
for systems that exist, Faithful 32/64 assigned, tests assert it.
Remaining blockers per block:
- grass_block: per-biome tint (deferred), hoe/shovel conversions
  (farmland/dirt_path blocks + tool-use), silk-touch drop.
- dirt: family (coarse/rooted/podzol/mycelium/farmland/path/mud),
  hoe/shovel conversions.
- stone: family (slab/stairs/button/plate/bricks/infested), smelting,
  explosion drop decay 1/power + blast falloff profile.
- cobblestone: family (mossy/slab/stairs/wall), smelting/stonecutter.
- sand: falling-block entity engine, suffocation, support predicates,
  smelting to glass, cactus/cane support tags.

## Recommended next order

1. Falling-block entity engine (sand/gravel parity, ~25 gravity blocks).
2. Tool-use-on-block (axe strip log, hoe farmland, shovel path) +
   oak_log axis/stripped states + placement-by-clicked-face + meshing
   UV rotation.
3. Leaves 28-state distance/persistent + decay cascade.
4. Crafting (recipes + `#planks` tag ingredients) + furnace smelting —
   removes survival starter-tools deviation.
5. Continue study waves in parallel (next registry order after glass:
   air is trivial, then granite/diorite/andesite/deepslate family...).
