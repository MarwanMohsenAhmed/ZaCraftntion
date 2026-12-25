# chiseled_sandstone — deep analysis and exact-parity plan

Block: `minecraft:chiseled_sandstone` → ZaCraftntion
`zc:chiseled_sandstone`, state **600**, side tile **139**
(top `sandstone_top`, bottom `sandstone_bottom`).
Analysed at HEAD `9186b24` (registry 604 states, tiles 142/256;
landed wave 20, `125281c`).
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps
(blocks/items/recipes read directly), Minecraft Wiki
`Chiseled Sandstone` / `Sandstone` (map colour, instrument,
breaking, generation, stonecutting). Conflict order:
official > structured dump > Wiki. The dump has no map colours,
instruments, or stonecutter recipes, so those are Wiki-sourced.

## 0. Verdict in one paragraph

The static row is exact — single state, hardness/blast **0.8/0.8**,
opaque full cube, map **2 SAND**, stone sound, Faithful creeper-face
side tile with sandstone top/bottom, stack-64 self-drop item — but
two survival behaviours are wrong or absent. **(1) The pickaxe gate
is missing:** Minecraft drops nothing when mined without a pickaxe
(any pickaxe, wooden included); our props arm never sets
`requires_correct_tool`, so `can_harvest` returns true for a bare
hand, which both drops the block and mines it at the harvestable
rate (24 ticks instead of Minecraft's 80-tick no-drop hand break).
The same hole covers sandstone/cut/smooth, which share the arm —
one XS fix, four blocks. **(2) It cannot be crafted:** the only
crafting recipe is 2 sandstone slabs stacked vertically → 1
(dump-verified `[[286],[286]] → 199`), and there is no
`sandstone_slab` block/item in the tree (only oak slab exists), so
the recipe was correctly not faked with full blocks — but that
leaves chiseled creative/`/give`-only until the slab family or the
stonecutter (1 sandstone → 1 chiseled, Wiki) lands. Everything
else missing is a consumer/source system: desert pyramid / warm
ocean ruins / trial chamber generation (no structures, and desert
terrain does not even emit plain sandstone strata yet), the
note-block bass-drum instrument (no instrument field in
`BlockProps`), and family shapes (slab/stairs/wall conversions).
`--` at family criteria once the tool gate + pin tests land and a
production path (slab recipe or stonecutter) exists; generation
and instrument as recorded deferrals.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified (26.1 and 1.21.11 identical): block id 107, single
state (26.1 state 579, no properties), item id 199, hardness
**0.8**, blast resistance **0.8**, filterLight **15** (fully
opaque), emitLight 0, transparent false, material
`mineable/pickaxe`, drops itself (item 199), stack 64, full-cube
collision/targeting, no gravity (unlike sand — the family
identity fact), not flammable, does not catch fire from lava,
push reaction normal, redstone conductor (opaque cube), mobs
spawn on it, note-block instrument **bass drum** (Wiki infobox —
the stone-family instrument; sand itself is snare, so deriving
from the ingredient is the clone trap).

Wiki infobox: renewable yes, **map colour 2 SAND** (shared by the
whole sandstone family including smooth), sound type stone.
Textures: carved creeper face on the four sides, `sandstone_top`
on top, `sandstone_bottom` underneath — i.e. only the side
texture is unique; top/bottom are plain sandstone's. No facing
property: the face does not rotate toward the placer, all four
sides identical.

Harvest tools in the dump are **all seven pickaxes** — wooden,
copper, stone, golden, iron, diamond, netherite. There is no
tier gate beyond "is a pickaxe" (no `needs_*_tool` tag); golden
pickaxe harvests it, unlike lapis/iron-tier ores.

### 1.2 Breaking

Wiki breaking table (JE): hand **4.0 s, no drop**; wooden pickaxe
0.6 s; stone 0.3 s; copper 0.25 s; iron 0.2 s; diamond/netherite
0.15 s; golden 0.1 s. In 20 TPS ticks: hand 80 (no drop), wood
12, stone 6, iron 4, diamond 3, gold 2 — exactly
`ceil(0.8·100/1)` non-harvestable and `ceil(0.8·30/speed)`
harvestable, so our `break_ticks` formula reproduces the table
*iff* `can_harvest` is false for non-pickaxes. Drop is always
exactly itself, enchantment-independent (Fortune does nothing;
Silk Touch identical to normal). Explosion drop decay 1/power is
the shared unimplemented rule.

### 1.3 Obtaining — crafting, stonecutting, generation

- **Crafting (dump-verified):** 2× sandstone slab in a vertical
  column → 1 chiseled sandstone (`[[286],[286]] → {199, 1}`).
  Shape matters: side-by-side slabs do not work in Minecraft;
  our count-based recipe model cannot express the column, same
  recorded debt as the 2×2 wood recipes. Note the ingredient is
  the *slab* (item 286), never full sandstone — a
  `2× zc:sandstone` substitute would be a parity break (it would
  also make the conversion lossy in the wrong direction: two
  full blocks for what two slabs = ⅔ block should cost).
- **Stonecutting (Wiki; not in dump recipes):** 1 sandstone →
  1 chiseled sandstone. This is the efficient path and the only
  1:1 variant conversion; cut sandstone is likewise 1:1 there
  vs 4→4 at the table.
- **As ingredient (dump-verified):** 3 chiseled sandstone in a
  row → 6 sandstone slabs — the slab recipe accepts sandstone
  *or* chiseled (two dump rows, items 198 and 199 both →
  `{286, 6}`). So chiseled is not a dead end once slabs exist;
  the round trip slab→chiseled→slab is lossy (2 slabs → 1
  chiseled → 2 slabs is exact actually: 3 chiseled → 6 slabs,
  so 1 chiseled = 2 slabs both ways — no duplication, no loss).
- **Natural generation (Wiki):** desert pyramids, warm ocean
  ruins, trial chambers. (Secondary sources also list desert
  wells/village accents for the family; the chiseled-specific
  Wiki list is the three above — do not assert wells for this
  block without a structure-palette pull.) No terrain generation:
  unlike plain sandstone it never forms strata under desert sand.

### 1.4 Family context (the traps)

- **Smooth sandstone is the odd sibling:** hardness 2.0 / blast
  6.0 vs 0.8/0.8 for sandstone/chiseled/cut, and it is a smelting
  product. Our wave-20 rows already encode this split correctly;
  a "family = one props arm" refactor must keep smooth out of
  the 0.8 arm (it currently has its own).
- **Sandstone slab is harder than the full block:** slab
  hardness 2.0 / blast 6.0 (dump block 612) vs chiseled 0.8/0.8.
  Cloning the chiseled row for the slab — or vice versa — is
  wrong in both directions. The slab also has 6 states
  (type × waterlogged), not 1.
- **Red sandstone family mirrors everything** (chiseled red
  sandstone: same numbers, creeper face, slab recipe, map colour
  differs — COLOR_ORANGE family). When it lands it should be a
  data row beside this one, not a copy of the arm with numbers
  retyped.
- **Instrument bass drum, not snare:** sand → snare, sandstone
  family → bass drum. Any future instrument derivation keyed on
  material/name substring ("sand") misclassifies this block.

## 2. Current ZaCraftntion behaviour

Landed wave 20 (`125281c`), verified in tree at `9186b24`:

- Registry: state 600, `opaque_cube("zc:chiseled_sandstone", 0.8,
  ToolTag::Pickaxe)` (`builtin.rs:2013`) — opacity 15, full cube,
  collision, face occlusion all — exact.
- Props arm shared with sandstone/cut (`builtin.rs:2290`):
  blast 0.8, map 2, `SoundGroup::Stone` — exact. Drop defaults
  to base key `zc:chiseled_sandstone` — exact. `sight_opaque`
  and `spawn_surface` derive true from opacity/shape — exact.
  Push Normal, flammability 0/0, friction 0.6, gravity false —
  exact by default.
- **Tool gate absent:** the arm sets neither
  `requires_correct_tool` nor `tool_tier`, so both keep
  `BlockProps::DEFAULT` (`false` / `ToolTier::None`).
  `can_harvest` (`zc-items`) short-circuits true when
  `requires_correct_tool` is false → bare hand and every wrong
  tool (axe/shovel/hoe) harvest and drop the block, at
  `ceil(0.8·30/1) = 24` ticks instead of 80/no-drop. Pickaxe
  speeds/times are already correct because the harvestable
  branch is taken. Stone/cobble/lapis arms show the intended
  pattern (`tool_tier = Wood` + `requires_correct_tool = true`
  for any-pickaxe blocks); the sandstone arm simply never got it.
  Scope: sandstone 599, chiseled 600, cut 601, smooth 602 — all
  four drop by hand today.
- Meshing: side tile 139 `chiseled_sandstone`, top
  `SANDSTONE_TOP`, bottom `SANDSTONE_BOTTOM` (`tiles.rs:578`) —
  exact face assignment. Faithful PNGs bundled in both 32x/64x
  packs, pack.toml + TILE_NAMES entries present.
- Item: `block_item("zc:chiseled_sandstone", …)` — stack 64,
  fuel 0, creative entry present, `/give` resolves.
- Recipes: **none producing or consuming chiseled.** Sandstone
  (4 sand → 1) and cut (4 sandstone → 4) exist; the slab-column
  recipe cannot exist yet because `zc:sandstone_slab` is neither
  block nor item (only oak slab, states 21/22, is in the tree).
  No stonecutter block/system. So in survival the block is
  unobtainable: no recipe, no generation, and the hand-drop bug
  is currently the *only* way a survival player who somehow
  placed one (creative switch) gets it back.
- Generation: none. `zc-terrain` has a Desert biome but emits
  sand surface only — no sandstone strata under it, no desert
  pyramid/well/village, no ocean ruins, no trial chambers
  (no `zc-structures` yet). Plain sandstone is itself
  craft-only today, so even the stonecutter path would be fed
  by crafted sandstone.
- Zero tests name chiseled sandstone (or the sandstone family):
  map 2, face tiles, hand-no-drop, and recipe absence are all
  unpinned — which is how the tool-gate hole shipped green,
  same class as the wave-12 item rows.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|-----|----------|----------|
| 1 | No pickaxe gate: hand/wrong-tool drops it in 24 ticks (MC: 80, no drop). All 4 sandstone variants | **Live bug** | XS: `tool_tier=Wood, requires_correct_tool=true` in both arms |
| 2 | No production path: slab ingredient absent, no stonecutter | Survival-unobtainable | S–M: sandstone slab family (6 states) + column recipe, or stonecutter system |
| 3 | No generation (pyramid/ocean ruins/trial chambers); no sandstone strata under desert | Source absent | L: structures + terrain strata (family-wide) |
| 4 | Note-block instrument bass drum unrepresented (no field) | Data absent | XS field now, consumer with audio |
| 5 | Family shapes absent: slab/stairs/wall + conversions (3 chiseled → 6 slabs dump-verified) | Family incomplete | M: shape-geometry wave |
| 6 | Zero tests name the block/family | Drift risk | XS pin list §4 |
| 7 | Shared: explosion drop decay, shaped-recipe modelling (slab column), red sandstone mirror family | Deferred | recorded |

## 4. Plan (dependency order)

1. **Tool gate (XS, do first):** in the shared
   sandstone/chiseled/cut arm and the smooth arm add
   `p.tool_tier = ToolTier::Wood; p.requires_correct_tool = true;`
   — "any pickaxe" is tier Wood because golden is tier Wood in
   our tool table and Minecraft accepts golden here (contrast
   lapis, stone tier, golden refused — pin both). Regression
   tests: hand `can_harvest == false`, `break_ticks == 80`,
   loot empty; wooden pickaxe 12 ticks + self-drop; golden
   pickaxe harvests; axe/shovel refuse. Assert for all four
   family states, not just 600.
2. **Pin tests (XS):** map colour == 2 (value, not arm
   agreement), blast 0.8, side/top/bottom tile ids per face,
   drop key resolves via the key-resolution guard, item stack
   64/fuel 0. Anti-clone pins: smooth stays 2.0/6.0 (not swept
   into the 0.8 arm), slab-when-it-lands is 2.0/6.0 (not cloned
   from chiseled).
3. **Production path (choose order, owner Q1):**
   a. *Sandstone slab family* — 6 states (bottom/top/double ×
      waterlogged; waterlogged inert until waterlogging wave,
      same convention as leaves), hardness 2.0/blast 6.0, map 2,
      recipes 3 sandstone → 6 and 3 chiseled → 6, then
      2 slabs → 1 chiseled (count model; column shape recorded
      debt). This also unlocks stairs/wall ingredient chains.
   b. *Stonecutter* — block + recipe-type system (1 sandstone →
      1 chiseled/cut, 1 → 2 slabs, stairs/walls); bigger, but
      it is the canonical variant-conversion system for every
      stone family queued behind this one. Do not fake it as
      crafting recipes: 1 sandstone → 1 chiseled at a table
      would be a parity break.
4. **Instrument field (XS data):** add `instrument` to
   `BlockProps` (or a registry-side table) with bass drum for
   the sandstone family before note-block audio work derives it
   from sound group/name. No consumer yet; data-only, like
   compost/is_flower were.
5. **Generation (L, family-wide, later):** sandstone strata
   under desert/beach sand in `zc-terrain` first (feeds the
   whole family), then structures (desert pyramid palette
   includes chiseled; warm ocean ruins; trial chambers) with
   Mojang structure data — do not hand-invent palettes.
6. **Red sandstone mirror** when its BLOCK-LIST turn comes:
   same arm shape, own tiles/map colour, chiseled red slab
   recipe — reuse, don't retype numbers.

## 5. Owner questions

1. Production path order: sandstone slab family first (smaller,
   unlocks the dump recipe) or stonecutter first (canonical
   system, more families benefit)? Recommend slab first,
   stonecutter as its own wave.
2. `--` after tool gate + pins + one production path, with
   generation/instrument/shapes as recorded deferrals
   (recommended), or hold for desert structures?
3. Accept Wiki map 2 / bass drum now (dump has neither) pending
   a Mojang data-generator pull, consistent with prior waves?

## 6. Uncertainty

- Map colour 2 and bass-drum instrument are Wiki-only (dump has
  no such fields); both are family-consistent and low-risk.
- Stonecutter 1:1 conversion is Wiki-only; dump recipes.json
  does not carry stonecutting. Verify against Mojang recipe
  data when the stonecutter wave scopes.
- Desert well / village chiseled usage is asserted by secondary
  sources, not the Wiki chiseled page (pyramids, warm ocean
  ruins, trial chambers). Structure palettes need Mojang data;
  nothing asserted here beyond the Wiki list.
- Slab-column shape enforcement waits on the crafting-grid
  model; count-equivalent 2 slabs → 1 is the interim form,
  same documented debt as 4→3 wood.
