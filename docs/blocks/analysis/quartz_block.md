# quartz_block — deep analysis

Block of Quartz. ZaCraftntion state **690** (`zc:quartz_block`), landed with
chiseled (691), pillar (692), smooth (693). Sources: PrismarineJS
minecraft-data 26.1 + 1.21.11 (identical for this block), Minecraft Wiki
semantics, in-tree code audit.

## 1. Minecraft spec (exact)

- Single state, no properties. Hardness **0.8**, blast resistance **0.8**,
  opaque full cube, filterLight 15, emission 0, stack 64.
- Harvest: **any pickaxe** (wooden tier suffices, dump `harvestTools` =
  all 7 pickaxes incl. copper/netherite). Hand/wrong tool: breaks, drops
  nothing. Breaking ticks: hand 80 (4.0 s), wooden 12, stone 6, iron 4,
  diamond 3, golden 2.
- Map colour **14 QUARTZ**. Sound type `stone`. Note-block instrument
  **bass drum** (all quartz-family blocks). Non-flammable, does not catch
  fire from lava. Not a beacon base block (negative: only iron/gold/
  diamond/emerald/netherite blocks qualify).
- Faces: distinct top / side / bottom textures (framed border); bottom
  texture is the plain one smooth quartz reuses on all faces.
- Crafting: **4 nether quartz → 1 block of quartz**, 2×2, inventory-grid
  legal. **One-way**: cannot be uncrafted back into nether quartz (unlike
  other mineral blocks) — quartz blocks are not quartz storage.
- As ingredient:
  - 2 quartz blocks (stacked) → 2 quartz pillars.
  - 4 quartz blocks (2×2) → 4 quartz bricks.
  - 3 quartz blocks (row) → 6 quartz slabs; 6 → 4 quartz stairs
    (any quartz block variant accepted for slab/stairs recipes).
  - Smelting: 1 quartz block → 1 smooth quartz, 0.1 XP.
  - Stonecutter: 1 quartz block → 1 chiseled / 1 pillar / 1 quartz
    bricks / 2 slabs / 1 stairs.
  - Chiseled is crafted from 2 quartz slabs, not directly from the block
    (crafting-table route).
- Natural generation: 4 quartz blocks in each bridge-type bastion
  remnant. Master-level mason villagers sell 1 quartz block for
  1 emerald (and likewise quartz pillar).

## 2. ZaCraftntion current state

- Registry: `opaque_cube("zc:quartz_block", 0.8, ToolTag::Pickaxe)` at
  690; props arm shared with chiseled/pillar: blast 0.8, map 14, Stone
  sound, `ToolTier::Wood` + `requires_correct_tool` — **all exact**.
- Tiles 228 top / 229 side / 230 bottom, Faithful 32x+64x, correct
  per-face mapping in `tile_for_face`. Smooth quartz (693) correctly
  reuses tile 230 on all faces.
- Item row exists (`block_item`, stack 64), self-drop via schema default.
- Mining ticks reproduce Java exactly under the shared formula.

## 3. Gaps

1. **No source chain (blocker for survival obtainability).** There is no
   `zc:quartz` (nether quartz) item and no `nether_quartz_ore` block, so
   the defining 4-quartz recipe cannot exist; the block is
   creative-only. Nether quartz ore itself: hardness/blast 3.0/3.0, any
   pickaxe, drops 1 nether quartz (+XP 2–5, Fortune widens), Nether
   generation — needs the ore row, the item, XP, and eventually the
   Nether dimension/terrain for natural supply.
2. **No family recipes.** Pillar (2→2), bricks (4→4, block itself
   absent), slab/stairs (blocks absent, geometry systems pending),
   smelting to smooth (no furnace), stonecutter routes (no stonecutter).
   The one-way/no-uncraft negative must be pinned when recipes land —
   do not add a storage-style reverse recipe by analogy with lapis/iron.
3. **Pillar is a single state.** Minecraft `quartz_pillar` has
   `axis` x/y/z (3 states, placed by clicked face like logs). Ours (692)
   is upright-only; lying pillars impossible. Same for purpur pillar.
   Fix is the log-axis placement arm generalised to pillar descriptor —
   append 2 states, keep 692 as axis=y.
4. **No instrument field.** Bass drum identity unrecorded;
   `BlockProps.instrument` still missing project-wide (note-block wave).
   Must be per-block data, not derived from Stone sound (stone itself is
   also bass drum, but e.g. lapis block is harp despite stone sound).
5. **No generation/trading.** Bastion bridge quartz and mason trades wait
   on structures/villager-trade systems. Recorded so the block is not
   treated as purely crafted when those land.
6. Shared deferrals: explosion drop decay (1/power), Silk/Fortune
   (no-ops here beyond self-drop), piston behaviour is standard
   pushable full cube (already correct via schema defaults).

## 4. Plan (dependency order)

1. XS, with next items wave: add `zc:quartz` item + `nether_quartz_ore`
   row (3.0/3.0, any-pickaxe gate, drop quartz; XP deferred with ore
   XP channel) + recipe 4 quartz → quartz block (`needs_table: false`).
2. Family recipes as their blocks land: pillar 2→2, bricks 4→4
   (add `quartz_bricks` cube), slab/stairs with geometry wave,
   smooth via furnace wave, stonecutter table with stonecutter wave.
   Pin the no-uncraft negative in the recipe test.
3. Pillar axis states + clicked-face placement (shared with purpur
   pillar and log-axis code).
4. `instrument: BassDrum` when the note-block field lands.
5. Bastion generation + mason trade with structures/trading systems.

## 5. Owner questions

- `--` criteria: recommend holding until source chain (quartz item +
  ore + recipe) and pillar axis land; the cube row itself is exact.
- Nether quartz supply before the Nether exists: creative-only, or a
  temporary overworld source? (Recommend creative-only, no fake source.)
