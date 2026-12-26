# quartz_bricks — deep analysis

Quartz Bricks. ZaCraftntion state **888** (`zc:quartz_bricks`), tile **433**,
landed concurrently in the parent wave (uncommitted at audit time); this
file audits that row. Sources: PrismarineJS minecraft-data 26.1
(block 943, state 23095) + 1.21.11 (block 941, state 22893) — identical
for this block — Minecraft Wiki semantics, in-tree code audit,
`quartz_block.md` sibling analysis.

## 1. Minecraft spec (exact)

- Single state, no properties. Hardness **0.8**, blast resistance **0.8**,
  opaque full cube, filterLight 15, emission 0, stack 64, self-drop.
  Identical stat line to quartz block / chiseled / pillar — notably
  **not** smooth quartz (2.0/6.0); do not clone the smooth row.
- Harvest: **any pickaxe** (dump `harvestTools` = all 7 pickaxes incl.
  copper/netherite; wooden tier suffices). Hand/wrong tool breaks it and
  drops nothing. Breaking ticks match quartz block: hand 80 (4.0 s),
  wooden 12, stone 6, iron 4, diamond 3, golden 2.
- Map colour **14 QUARTZ**. Sound type `stone`. Note-block instrument
  **bass drum** (whole quartz family). Non-flammable, does not catch
  fire from lava. Not a beacon base (negative: only iron/gold/diamond/
  emerald/netherite blocks qualify). Standard pushable full cube for
  pistons.
- Texture: one tile on all six faces (brick courses), unlike quartz
  block's framed top/side/bottom set. No axis/facing states — the
  pattern orientation is fixed regardless of placement direction.
- Crafting: **4 quartz blocks (2×2) → 4 quartz bricks**,
  inventory-grid legal. **One-way**: cannot be uncrafted back to quartz
  blocks or nether quartz (no storage-style reverse recipe; same
  negative as the quartz block itself).
- Stonecutter: **1 quartz block → 1 quartz bricks** (the efficient
  route; also reachable from chiseled/pillar/smooth? — no: stonecutter
  quartz recipes take the plain quartz block as input only
  `[verify against Mojang recipe data when transcribing]`).
- As ingredient: none. Quartz bricks are a terminal decorative block —
  no slab/stairs/wall variants exist in Minecraft (negative pinned so
  the geometry wave does not invent them by family analogy; slab/stairs
  exist only for quartz block and smooth quartz).
- Natural generation: none. Crafted/stonecut only; no structure loot,
  no villager trade (mason sells quartz block/pillar, not bricks).

## 2. ZaCraftntion current state

- Registry: `opaque_cube("zc:quartz_bricks", 0.8, ToolTag::Pickaxe)` at
  state 888, appended after polished basalt — hardness, tool tag,
  opacity, shape all exact.
- Props arm: blast 0.8, map 14, Stone sound — exact, **but the arm omits
  `tool_tier = ToolTier::Wood` + `requires_correct_tool = true`** that
  the quartz_block/chiseled/pillar arm sets. Defaults are
  `ToolTier::None` / `false`, so today quartz bricks drop themselves
  when broken by hand — a live data bug, not a deferral (see gap 1).
- Tile 433 `quartz_bricks`, Faithful 32x (32×32) + 64x (64×64) copied
  into both packs, single tile all faces in `tile_for_face` — exact.
- Item row exists (`block_item("zc:quartz_bricks", …)`, stack 64),
  self-drop via schema default.
- No recipe: grep finds no quartz recipe at all in `zc-items` (the
  4→4 bricks recipe is absent, as is 4 quartz → quartz block).
  No stonecutter engine exists (`grep stonecut crates/` empty).
- No `zc:quartz` (nether quartz) item and no `nether_quartz_ore`
  block, so the whole family feedstock is missing (shared with
  `quartz_block.md` gap 1).

## 3. Gaps

1. **Harvest gate missing (XS bug).** Add the two props lines (or fold
   `zc:quartz_bricks` into the existing quartz-family arm, whose body
   is otherwise identical — clippy identical-arm rule favours the
   merge). Pin with a test: hand-break drops nothing, wooden pickaxe
   drops the block. Until fixed, survival mining is wrong in the
   player's favour.
2. **No crafting recipe, but landable now.** 4 quartz blocks → 4
   quartz bricks needs only items already in tree (`zc:quartz_block`
   690, `zc:quartz_bricks` 888); `Recipe` shape supports it
   (`needs_table: false`, 2×2 inventory-legal). This is the cheapest
   survival route in the family — it makes bricks obtainable the
   moment quartz blocks are, with no new systems. Pin the one-way
   negative in the same test (no reverse recipe).
3. **No stonecutter route.** 1 quartz block → 1 bricks waits on the
   stonecutting engine + GUI (see `stonecutter.md`); quartz bricks
   join the queue of landed outputs (stone bricks, blackstone,
   deepslate, tuff, cut copper…) whose survival routes that engine
   unlocks. Do not fake it with an auto-pick crafting recipe — the
   4→4 crafting route already covers obtainability honestly.
4. **Feedstock chain absent (shared).** Even with gap 2 fixed, quartz
   blocks themselves are creative-only: no nether quartz item, no
   nether quartz ore, no Nether. Bricks inherit that ceiling; fixing
   it is the quartz_block plan step 1, not bricks-specific work.
5. **No instrument field.** Bass drum identity unrecorded;
   `BlockProps.instrument` still missing project-wide (note-block
   wave). Per-block data, not derived from Stone sound.
6. Shared deferrals: explosion drop decay (1/power), Silk/Fortune
   no-ops beyond self-drop, zero pin tests on the row.

## 4. Plan (dependency order)

1. XS now: merge props arm with quartz family (gate fix) + pin tests
   (gate, blast/map, hand vs wooden-pickaxe drop).
2. XS now: recipe 4 quartz blocks → 4 quartz bricks
   (`needs_table: false`) + one-way-negative test.
3. With quartz feedstock wave: `zc:quartz` item + `nether_quartz_ore`
   row + 4 quartz → quartz block, making bricks survival-reachable
   end-to-end (ore XP deferred with the XP channel).
4. With stonecutter wave: transcribe 1 quartz block → 1 quartz
   bricks into the stonecutting table (verify input set against
   Mojang data; do not assume chiseled/pillar/smooth inputs).
5. `instrument: BassDrum` when the note-block field lands.

## 5. Owner questions

- `--` criteria: recommend after gaps 1–2 (gate + recipe) plus the
  shared feedstock chain; the cube row and tile are already exact,
  and there is no geometry/behaviour identity beyond that. Stonecutter
  route and instrument as named deferrals, or held as conditions?
- None bricks-specific beyond that; Nether-source timing is the
  quartz_block owner question, not re-asked here.
