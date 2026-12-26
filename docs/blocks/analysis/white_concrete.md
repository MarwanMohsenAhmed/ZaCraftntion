# white_concrete — deep analysis and exact-parity plan

Block family: `minecraft:white_concrete` as representative of all 16
concrete colours → ZaCraftntion `zc:white_concrete` …
`zc:black_concrete`, states **696–711**, tiles **237–252** in the
working tree at analysis time. **Concurrent-work warning:** those rows
were uncommitted parent work when this analysis ran (HEAD `1b95a62`,
registry/tiles/items/pack files modified, 32 Faithful PNGs untracked);
they are audited here as the proposed landing, not counted as shipped.
`white_concrete_powder` … `black_concrete_powder` do **not** exist in
the tree at all — no states, items, tiles, or recipes — and that is
the whole story of this family: concrete is a two-block system whose
first half (the decorative cube) landed and whose second half (the
gravity powder + water hardening that is the only survival source)
has not. Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local
dumps (blocks read directly), Minecraft Wiki `Concrete` /
`Concrete Powder` semantics (recipe, hardening rules, negatives).
Conflict order: official > structured dump > Wiki. The dump has no
map colours, sound, instrument, recipe, or hardening data, so those
are Wiki-sourced.

## 0. Verdict in one paragraph

The landed cube rows are **exact**: 16 single-state opaque cubes,
hardness/blast **1.8/1.8**, opacity 15, emission 0, full collision,
any-pickaxe harvest gate (`ToolTier::Wood` +
`requires_correct_tool`), stone sound, dye map colours 8/15–29,
stack-64 self-drop items, Faithful tiles in both packs. Nothing in
the static row needs fixing except the same wildcard-black fragility
the wool analysis flagged (`concrete_map_color` falls through `_ =>
29`, so a future `*_concrete`-suffixed key — notably
`*_concrete_powder` — would silently paint black if it ever matched
the arm; see §2.3). The identity is entirely missing: **(1)** no
concrete powder family (16 states/items/tiles), so concrete is
creative-only with no survival source; **(2)** no hardening rule
(powder touching water → concrete), which needs the shared
immediate neighbour-update seam plus a falling-landing hook;
**(3)** only **2 of 16 dye items** exist (yellow, red), so even with
powder only two colours would be craftable; **(4)** the atlas is at
**253/256 tiles**, so powder's 16 tiles overflow to 269 — this
family is the one that forces the atlas-strategy decision (grow
beyond 16×16 vs UV rotation vs second atlas) that beds were expected
to force. `--` held until powder + hardening + dye items + recipe
land; the cube alone must not earn it, because in Minecraft you
cannot obtain this block without the powder loop.

## 1. Minecraft spec

### 1.1 Identity and static properties (concrete)

Dump-verified (26.1): block ids **710–725**, single states
**15030–15045** (no properties on any colour), hardness **1.8**,
resistance **1.8**, filterLight **15**, emitLight 0, transparent
false, material `mineable/pickaxe`, stack 64, self-drop for every
colour, `harvestTools` = all seven pickaxes (wood through netherite
plus gold) — i.e. **any pickaxe harvests, hand/wrong tool drops
nothing**. 1.21.11 rows identical apart from ids (708–723, states
14828–14843). Colour order is dye order: white, orange, magenta,
light blue, yellow, lime, pink, gray, light gray, cyan, purple,
blue, brown, green, red, black. White is a dyed colour here (white
dye), not an undyed default — unlike wool there is no plain variant
and no colour is cheaper than another.

Wiki-sourced static data: map colour = the dye colour (white
`COLOR_WHITE` 8, orange 15, magenta 16, light blue 17, yellow 18,
lime 19, pink 20, gray 21, light gray 22, cyan 23, purple 24, blue
25, brown 26, green 27, red 28, black `COLOR_BLACK` 29) — the same
table wool uses after its wave-25 correction. Sound group stone.
Note-block instrument **bass drum** (stone-family default; no
`instrument` field exists in our schema yet — shared gap, §2.4).
Flammability 0/0, not fuel, push reaction normal (piston-movable),
not a beacon base (pin the negative when beacon lands: concrete is
decorative, iron/gold/emerald/diamond/netherite blocks only),
redstone conductor (full opaque cube). Blast 1.8 is deliberately
weak — barely above hardness, far below stone's 6 — so creepers and
TNT shred concrete builds; do not "fix" it upward.

Mining: wooden pickaxe speed 2 → `ceil(1.8*30/2)` = **27 ticks**
(1.35 s); hand `ceil(1.8*100/1)` = 180 ticks, no drop. Our mining
formula reproduces both exactly.

### 1.2 Concrete powder — the missing half

Dump-verified (26.1): block ids **726–741**, single states
**15046–15061**, hardness **0.5**, resistance **0.5**, filterLight
15, material `mineable/shovel`, stack 64, self-drop, **no harvest
gate** (hand harvests, shovel is speed only). Wiki: gravity block
(falls like sand), map colour = dye colour (same table as §1.1),
sound group sand, instrument **snare** (sand-family) [verify against
instrument table when the field lands], flammability 0/0, not fuel,
push normal. Powder is **not waterloggable** and has no states.

Recipe (the only source of either block): **4 sand + 4 gravel + 1
matching dye → 8 concrete powder**, shapeless, all nine slots, so
crafting table required. Negatives that must be pinned: **red sand
cannot substitute** for sand; in Java the dye must be the dye item
itself (bone meal / lapis / cocoa / ink sac substitution is Bedrock
only — white powder needs white dye crafted from bone meal first);
there is **no recipe for concrete directly** and no way back from
concrete to powder.

### 1.3 Hardening rule (powder → concrete)

Powder solidifies into same-colour concrete **immediately** when it
comes into contact with water, specifically when it is:

- placed **into** a water cell (source or flowing; the water is
  replaced, concrete placement sound plays);
- placed **next to** water (any of the 6 faces, source or flowing;
  the water survives — one water block hardens a whole stack placed
  against it);
- **falling into** water (the falling block solidifies on contact
  with the water surface instead of sinking through like sand);
- next to a **waterlogged block** on a side water can flow out of
  (Java only; e.g. open side of a waterlogged stair hardens, back
  side and waterlogged leaves do not).

Negatives, all load-bearing for the implementation:

- **Rain does not harden.** Splash water bottles do not. A
  water-filled cauldron does not. **Powder in item form** tossed
  into water does not — only the placed/falling block converts.
- Powder **falling past** water in midair (adjacent column) does
  not harden; it must land in / touch the water cell.
- Powder that **lands next to** water (falling entity comes to rest
  beside a water cell) hardens only after a subsequent block update
  — landing itself is not the trigger in that geometry. This is the
  subtlest case and the one a naive "check neighbours on land"
  implementation gets observably wrong in the other direction.
- Lava does not harden (it destroys/burns per falling-block rules).

Conversion is same-colour, in-place, no item, no XP, and the
resulting concrete then obeys §1.1 (pickaxe to collect).

### 1.4 Consumers and generation

Concrete/powder generate nowhere naturally in 26.1 (no structures
use them; they are purely player-made). Consumers are decorative
building, map art (the dye map colours are the point), and — in
versions after our 26.1 baseline — concrete slabs/stairs (added
26.3, September 2026, per Wiki reporting; **not** in the 26.1
BLOCK-LIST and must not be allocated until the list is re-pulled).
No mob interaction, no villager trades of note, no redstone
special-casing beyond full-cube conduction.

## 2. Current ZaCraftntion state

### 2.1 What landed (uncommitted at analysis time)

- States **696–711** `opaque_cube(..., 1.8, ToolTag::Pickaxe)` in
  `crates/zc-registry/src/builtin.rs`, constants
  `WHITE_CONCRETE`…`BLACK_CONCRETE`, registry count 712.
- Props arm `_ if key.ends_with("_concrete")`: blast 1.8, map colour
  via `concrete_map_color`, `SoundGroup::Stone`, `ToolTier::Wood`,
  `requires_correct_tool = true`. Every value matches §1.1.
- Map-colour table correct for all 16 (8, 15–29 in dye order) —
  unlike wool's first landing, no swapped pairs; this table was
  evidently copied from the corrected wool table.
- Items: 16 `block_item` rows, stack 64 via the helper, self-drop
  through schema default. `/give white_concrete` resolves.
- Tiles **237–252**, `tile_for_face` arms, `TILE_NAMES` entries,
  Faithful 32x + 64x PNGs (16 per pack) — atlas now **253/256**.

### 2.2 What is absent

- **Powder family entirely**: no `*_concrete_powder` states, items,
  tiles, gravity flag, or recipe. Concrete has no survival source;
  it is creative-inventory-only. This is the family's identity gap.
- **Hardening**: no code path converts anything on water contact.
  `zc-behavior` has fluid contact rules (lava/water → stone/cobble/
  obsidian) but no powder arm; `neighbor_changed` is schedule-only,
  so even a scheduled hardening would lag a tick behind Minecraft's
  immediate conversion (shared immediate-update seam with sponge /
  dispenser / note block / bed / rail).
- **Dye items 2/16**: only `zc:yellow_dye` and `zc:red_dye` exist
  (`crates/zc-items/src/lib.rs`). Sand and gravel items exist, so
  the recipe shape is representable today for two colours only.
- **Falling-landing hook**: falling blocks land via `zc-entities`
  (`tick_falling_block`) and the composition root; there is no
  per-state landing conversion (powder-into-water) and no
  water-contact check during fall.
- **Tests**: zero tests name concrete; the rows are unpinned (the
  opaque-cube blast guard covers blast > 0 only).

### 2.3 Fragility notes on the landed rows

- `concrete_map_color` wildcard `_ => 29` paints black for any
  unmatched key, and the props arm matches `ends_with("_concrete")`.
  When powder lands as `zc:white_concrete_powder` it will **not**
  match that arm (good), but any future `*_concrete` key typo or new
  variant silently becomes black concrete props instead of failing.
  Same disease as wool's wildcard; fix by making black explicit and
  the wildcard unreachable-by-construction (or a debug assert).
- The doc comment above `concrete_map_color` still says "Wool map
  colour by dye colour [verify against Wiki list]" — copy-paste
  residue; this analysis is the verification (table correct), the
  comment should be corrected when the rows commit.
- Atlas headroom is now **3 tiles**. Powder needs 16. Whoever lands
  powder first hits the wall beds were expected to hit; see §3.

### 2.4 Shared-schema gaps touching this family

No `BlockProps.instrument` (bass drum / snare unrecorded), no
beacon-base set to pin the negative against, no dye-item family, no
waterlogging convention for the waterlogged-neighbour hardening
case, no immediate neighbour-update seam. None is concrete-specific;
all are already tracked architecture items. Concrete adds one new
consumer to the immediate seam and one new falling-landing case.

## 3. Gap table

| # | Gap | Severity | Owner crate |
|---|-----|----------|-------------|
| 1 | Powder family absent (16 states/items/tiles, gravity, 0.5/0.5, shovel, sand sound) — concrete creative-only | Blocker (identity) | zc-registry, zc-items, zc-meshing, zc-render |
| 2 | Atlas 253/256; powder +16 tiles = 269 overflow | Blocker (allocation) | zc-meshing, zc-render |
| 3 | Hardening rule absent (place into/next to, fall into, waterlogged side) | Blocker (identity) | zc-behavior + immediate seam + zc-entities landing |
| 4 | Dye items 2/16; recipe uncraftable for 14 colours | High | zc-items |
| 5 | Powder recipe absent (4 sand + 4 gravel + dye → 8, table, red-sand negative) | High | zc-items |
| 6 | Wildcard-black map colour + stale wool doc comment | Low (XS) | zc-registry |
| 7 | Instrument bass drum/snare unrecorded (no field) | Low (shared) | zc-registry |
| 8 | Zero pin tests for the family | Medium | zc-registry, zc-items, zc-behavior |
| 9 | Concrete slabs/stairs exist in 26.3, absent from 26.1 list | Record only | docs |

## 4. Dependency-ordered plan

1. **XS data hygiene (with the concrete commit):** explicit black
   arm, fix the doc comment, pin tests — hardness/blast/gate/map
   colour per colour, wooden-pickaxe 27 ticks, hand no-drop.
2. **Atlas decision (owner, blocks step 3):** grow atlas beyond
   16×16 (Vega VRAM cost at 64x), UV-rotation packing, or second
   atlas page. Powder is a clean forcing case: 16 same-shape tiles,
   no rotation savings available, so this family argues for growth
   or paging, not rotation. Do not land powder with missing-tile
   fallback as a silent placeholder.
3. **Powder rows:** 16 states appended after current count (claim
   no ids here), `gravity = true`, 0.5/0.5, `ToolTag::Shovel`, no
   harvest gate, sand sound, dye map colours, 16 items, 16 Faithful
   tiles both packs. Falling behaviour comes free from the schema
   gravity flag (`update_delay` / `step_falling` already generic).
4. **Dye items + recipe:** remaining 14 dye items (sources deferred
   per dye — flowers, ink, cocoa, lapis, bone meal — item rows
   first), 16 recipes `4 sand + 4 gravel + dye → 8 powder`,
   `needs_table: true` (nine slots). Pin red-sand and
   bone-meal-substitution negatives in tests/comments. Recipe
   priority: no collision with existing recipes (sandstone is
   4 sand; coarse dirt is dirt+gravel), so `craft_first` ordering
   is safe.
5. **Hardening, placement cases:** on the immediate
   neighbour-update seam, powder with any water neighbour (source
   or flowing, any level) converts in the same edit application.
   Placement into a water cell converts instead of placing powder.
   Until the seam exists, a delay-1 scheduled conversion is a
   labelled deviation, not parity — record it as such if shipped
   interim. Waterlogged-neighbour case waits for the waterlogging
   convention; record the open-side rule now so it is not
   reinvented wrong later.
6. **Hardening, falling case:** falling powder whose entity enters
   a water cell solidifies as concrete at that cell (does not sink,
   does not drop item). Falling past water: no conversion. Landing
   beside water: no conversion until next block update — implement
   by *not* checking neighbours in the landing path, only in the
   neighbour-update path. Item-form powder in water: no conversion
   (already true; pin it).
7. **Family pin tests:** recipe counts, hardening matrix (into /
   beside / fall-in / fall-past / land-beside / item-form / rain
   n/a), colour preservation for all 16, powder hand-harvest,
   concrete gate, map colours. Screenshot matrix for Marwan's
   Faithful verdict (powder grain vs concrete flat colour is the
   visual identity of the family).

## 5. `--` criteria recommendation

Hold `--` for all 32 blocks (16 concrete + 16 powder) until steps
1–6 land together: powder craftable in all 16 colours, hardening
matrix exact including the land-beside negative, atlas decision
made and powder tiles real in both packs. The concrete cube alone
is a correct row but an unobtainable block; marking it `--` now
would repeat the inert-row mistake this programme exists to avoid.
If Marwan prefers family-criteria `--` at "cube exact + powder loop
landed, waterlogged case deferred", that is a one-line owner call —
the waterlogged-side case is the only hardening sub-case that
legitimately waits on another system.

## 6. Owner questions

1. Atlas strategy now that powder (not beds) hits the wall first:
   grow, page, or rotate — and does the 64x VRAM verdict on Vega
   gate it?
2. Interim delay-1 hardening labelled as deviation, or hold powder
   until the immediate neighbour-update seam lands?
3. Dye items: rows-only now with sources deferred, or wait for the
   dye-source wave (flowers/ink/cocoa/lapis/bone meal)?
4. `--` criteria per §5, and whether concrete+powder mark studied
   as one family file (this one) or powder gets its own analysis
   when it lands.
