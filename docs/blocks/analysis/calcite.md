# calcite — deep analysis

Status: landed in the current working tree as state 814, with
Faithful tile 341 and a block-item row. The row is close, but
two static values are wrong and the block has no survival
source: the harvest gate is one tier too strict, the map
colour is wrong, and neither amethyst geodes nor stony peaks
generate. Calcite is a plain decorative cube in the target
data; its identity is where it generates, not special
behaviour.

Target baseline is the local structured dump used by the
block programme: Minecraft 26.1, cross-checked against
1.21.11. Both agree exactly for this block. The live Wiki
also describes later 26.2/26.4 additions (sulfur-cube
archetype, ice-cave generation, and a calcite
slab/stairs/wall/pillar/polished family); those blocks and
systems are outside the current 1,168-block / 26.1 list and
are recorded at the end, not counted as current gaps.

## Minecraft spec (26.1, dump-verified; 1.21.11 identical)

- One block, one state, no properties. 26.1 block id 998,
  state 24687; 1.21.11 block id 996, state 24485.
- Full opaque cube: hardness 0.75, blast resistance 0.75,
  `filterLight` 15, `emitLight` 0, full-cube bounding box,
  collision and face occlusion on all six faces.
- Tool: `mineable/pickaxe`; **any pickaxe** harvests it,
  wooden and golden included (the dump `harvestTools` set is
  all seven pickaxes). Mined without a pickaxe it drops
  nothing. Breaking times: hand/wrong tool 3.75 s, wooden
  0.6 s, stone 0.3 s, copper 0.25 s, iron/netherite-class
  0.2–0.15 s, golden 0.1 s.
- Drops itself ×1 with a pickaxe; stack 64. No XP, no
  Fortune effect (single self-drop; Fortune cannot multiply
  it), Silk Touch is a no-op. Explosion drop decay is the
  shared 1/power rule.
- Map colour **36 TERRACOTTA_WHITE** — the muted
  terracotta palette, not dye white 8. Note-block
  instrument: bass drum. Dedicated `calcite` sound type
  (`block.calcite.break/place/hit/step/fall`), not generic
  stone.
- Non-flammable, does not catch fire from lava, not fuel,
  normal piston push reaction (movable, sticky-pullable),
  redstone-conducting opaque cube, valid mob spawn surface,
  no gravity, no random tick, not replaceable. Friction is
  the default 0.6.
- Non-renewable and uncraftable in 26.1: no recipe produces
  or consumes calcite (dump recipe scan: zero mentions), no
  smelting, no trade, no mob drop. Every survival block
  comes from world generation.
- Natural generation, two sources in 26.1:
  1. **Amethyst geodes** — calcite is the middle shell,
     between the smooth-basalt outer layer and the amethyst
     inner layer (with ~8.3% budding amethyst) around a
     hollow centre. Geodes attempt once per chunk with a
     1/24 rarity filter, origin Y −58..30, in any Overworld
     biome; the attempt fails if the chosen origin block is
     air or in `#geode_invalid_blocks` (bedrock, water,
     lava, ice, packed ice, blue ice). ~95% generate with a
     crack exposing the interior.
  2. **Stony peaks** — calcite generates in strips/bands
     through the exposed stone surface of the warm peak
     biome (temperature 1.0, downfall 0.3), alongside stone,
     andesite, granite, gravel, emerald ore, and infested
     stone. This is a biome surface rule, not an ore blob:
     the bands follow the terrain surface.

## What is exact today

- Registry row `opaque_cube("zc:calcite", 0.75, Pickaxe)`
  at state 814 (`crates/zc-registry/src/builtin.rs`):
  opacity 15, emission 0, full face occlusion, opaque
  render layer, full-cube shape and collision — all match.
- Props arm sets blast resistance 0.75 and
  `requires_correct_tool = true`; the schema-default drop
  resolves to `zc:calcite` itself, so pickaxe mining drops
  the block and hand mining drops nothing. Mining speed
  comes from the shared hardness/tool formula, so the
  breaking-time ladder above holds for the tiers that exist
  (wood/stone/iron/diamond/gold; copper and netherite tools
  do not exist yet, shared item gap).
- Faithful tile 341 on all six faces, present in both the
  bundled 32x and 64x packs; block-item row exists
  (`crates/zc-items/src/lib.rs`), stack 64.
- Defaults that happen to match vanilla negatives:
  non-flammable (0/0), not fuel, normal push reaction,
  spawn surface true, sight-opaque, redstone conduction via
  the opaque-full-cube rule, no gravity/random tick.
- The opaque-cube props guard covers the arm, so silent
  deletion of the whole arm would fail tests (wave-23
  lesson). It does not pin individual values, which is how
  the two errors below survive.

## Gaps

1. **Harvest gate one tier too strict (bug).** The props arm
   sets `tool_tier = ToolTier::Stone`, so a wooden (or
   golden, which harvests at wood tier) pickaxe breaks
   calcite slowly and drops nothing. Minecraft accepts any
   pickaxe. Fix: `ToolTier::Wood`, keeping
   `requires_correct_tool = true`. This is the same
   over-gate class as the stone-bricks recipe and the
   netherrack/magma missing-gate errors found by earlier
   analyses, in the opposite direction.
2. **Map colour wrong (bug).** Landed value is 8
   (COLOR_WHITE, the dye palette). Minecraft is **36
   TERRACOTTA_WHITE**. Same silent-error class as the wool,
   clay, terracotta, and glowstone colours; needs the fix
   plus a pin test, since no test names calcite today.
3. **No survival source — geodes absent.** There is no
   geode feature anywhere in `zc-terrain`: no 1/24 chunk
   attempt, no layered shell placement, no invalid-origin
   rule, no crack. The sibling rows now exist (smooth
   basalt 802, amethyst block 815, budding amethyst 816),
   so the shell materials are ready, but amethyst buds/
   clusters (the growing crystals on budding amethyst) do
   not exist, and budding amethyst's own behaviour
   (unobtainable, piston-immovable, crystal growth) is its
   own analysis. Until the feature lands, calcite is
   creative/give-only. Do not fake it with an underground
   ore band: a calcite blob without the basalt/amethyst
   shell is visibly not a geode and would also misplace
   the rarity (geodes are chunk-feature rare, not
   ore-common).
4. **No survival source — stony peaks absent.** The biome
   set is Ocean/Plains/Forest/Desert/RockyHills
   (`crates/zc-terrain/src/config.rs`); RockyHills surface
   rules produce stone/gravel/grass only. There is no warm
   peak biome, no calcite strip surface rule, and the
   terrain height range cannot express real peak terrain
   (vanilla stony peaks can reach the Y=256 generation
   limit; our world ceiling is 191 — the same height
   decision emerald ore already forces). Adding calcite
   strips to RockyHills as-is would be a labelled
   approximation at best, not parity: wrong biome
   distribution (RockyHills is common, stony peaks are the
   second-rarest surface biome) and wrong surface context.
5. **Sound group generic.** Landed `SoundGroup::Stone`;
   Minecraft has a dedicated `calcite` sound type with its
   own break/place/hit/step/fall samples and volumes. There
   is no `Calcite` variant in `SoundGroup` and no audio
   engine consuming the groups yet, so this is a data
   placeholder to correct when the sound wave adds variants
   (same class as soul sand, bone block, basalt).
6. **Note-block instrument unrepresentable.** Bass drum,
   blocked on the shared `BlockProps.instrument` field from
   the note-block analysis. Must come from the mapping
   table, never derived from the sound group (lapis is the
   standing counterexample).
7. **No pin tests.** Nothing in the test suite names
   calcite: hardness, blast, gate tier, map colour, drop,
   and tile mapping are all unpinned, which is exactly how
   gaps 1–2 landed. The XS fix should add the pins in the
   same commit.
8. **Shared-system deferrals (not calcite-specific):**
   explosion drop decay, Fortune/Silk (both no-ops here,
   recorded so a generic sweep does not invent an effect),
   copper/netherite tool rows, and the `/give` path already
   resolves through the item row.

## Plan (dependency order)

1. XS data pass in `zc-registry`: `tool_tier` Stone → Wood,
   `map_color` 8 → 36, pin tests for
   hardness/blast/gate/map/drop. No new states, tiles, or
   items needed; allocation to finish the row is zero.
2. With the sound-variant wave: add `SoundGroup::Calcite`
   and point the arm at it; samples must be original or
   licensed, never Mojang's.
3. With the note-block wave: record bass drum via the
   `instrument` field.
4. Geode feature in `zc-terrain` (or `zc-structures` when
   it exists): 1/24 chunk attempt, Y −58..30 origin,
   invalid-origin rejection (air + `#geode_invalid_blocks`
   equivalent set), layered shell smooth basalt → calcite
   → amethyst/budding (~8.3%) → hollow, 95% crack. Depends
   on amethyst bud/cluster blocks for the interior growth;
   the calcite shell itself needs nothing new. Verify the
   exact layer-thickness/noise parameters against Mojang
   configured-feature data before implementing — the Wiki
   exposes the config shape (filling/inner/middle/outer
   layer values) but the placement algorithm must not be
   guessed.
5. Stony peaks with the biome/height work: warm-peak biome
   classification plus the calcite-strip surface rule,
   gated on the world-height decision (191 vs higher)
   already owed for emerald generation. Until then, no
   RockyHills calcite scatter presented as parity.

`--` recommended held until the XS data pass lands **and**
at least one survival source (geode feature or stony peaks)
generates calcite; a decorative cube that survival players
cannot obtain is not done, however exact the row is. If the
owner instead adopts cube-complete `--` criteria, this
block qualifies immediately after step 1.

## Later-version record (outside the 26.1 target)

The current Wiki documents post-26.1 changes that must not
be back-ported into this wave: 26.2 sulfur cubes absorb
calcite (slow-bouncy archetype), and 26.4 adds ice-cave
calcite generation plus a full calcite family (pillar,
slab, stairs, wall, polished calcite and its
slab/stairs/wall, polished calcite bricks and its
slab/stairs/wall) with crafting and stonecutting routes.
None of these exist in the 26.1 dump or BLOCK-LIST; they
arrive with the ~118-block list extension when newer data
is pulled, and the family shapes additionally wait on the
multi-box/connection geometry work.
