# chiseled_copper — deep analysis and exact-parity plan

Status: studied. Family representative for the 8-block chiseled
copper set (4 oxidation stages × waxed/unwaxed). The four unwaxed
stages landed concurrently with this analysis as static rows
(`chiseled_copper` state 847, exposed 851, weathered 855,
oxidized 859, inside the copper batch 845–860); the waxed four
are absent. Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Chiseled Copper" + "Oxidation" (accessed 2026-12-26), and the
current ZaCraftntion code cited inline. No ids are claimed by
this document beyond the landed rows.

## 0. Verdict in one paragraph

The cube row is exact and the identity is entirely missing.
Dump-verified in both versions: single state per stage,
hardness/blast 3.0/6.0, opaque full cube, stone-tier pickaxe
gate, stack-64 self-drop item, Faithful tiles in both packs
(375/379/383/387). But chiseled copper is not a decorative cube
that happens to be orange — it is one cell of the **oxidation
system**: unwaxed blocks age exposed → weathered → oxidized on
random ticks with a neighbourhood-coupled probability, honeycomb
waxes them frozen, axes scrape wax or one stage back, lightning
de-oxidizes, and every crafting route preserves the stage of its
ingredients. None of that exists here: `random_tick` is false on
the landed rows, there are no waxed states, no copper ingot, no
cut copper slab, no stonecutter, no honeycomb, and no recipe
mentions copper at all, so the block is creative-only and
frozen at whatever stage it was placed. Two data bugs ride
along: the shared `_ if key.contains("copper")` props arm
(`builtin.rs`) paints all four stages map colour 15, where
Minecraft uses 15 / 44 / 56 / 55 per stage, and sound is generic
`Metal` instead of the dedicated copper sound type.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:chiseled_copper` (+ exposed/weathered/oxidized, + 4 waxed) | data |
| Block states | **1 per block**, 8 blocks total (26.1 ids 1017–1024; chiseled = 1020, state 25322; 1.21.11 id 1018, state 25120) | data, both versions |
| Hardness / blast | 3.0 / 6.0, all 8 | data + Wiki |
| Luminous / opacity | emission 0, `filterLight` 15 (fully opaque) | data |
| Collision / shape | full cube on all faces; the carved face pattern is texture-only, identical on every face, no facing state | data + Wiki |
| Waterloggable / flammable | no / no; does not catch fire from lava | Wiki |
| Map colour | fresh **15 COLOR_ORANGE**, exposed **44 TERRACOTTA_LIGHT_GRAY**, weathered **56 WARPED_STEM**, oxidized **55 WARPED_NYLIUM**; waxed copies its stage | Wiki infobox |
| Note-block instrument | trumpet, per-stage variants (exposed/weathered/oxidized trumpet) | Wiki |
| Sound group | dedicated `copper` type (place/break/step/hit/fall), plus wax-on/wax-off/scrape interaction sounds | Wiki |
| Push reaction | normal | Wiki general |
| Tags | `mineable/pickaxe`, `needs_stone_tool` [verify exact tag list] | data material |
| Renewable | yes, via copper farming + crafting | Wiki |

### 1.2 Breaking, tools, drops

- **Stone pickaxe or better harvests.** Dump `harvestTools`
  lists five pickaxes in both versions: stone, copper (Copper
  Age tier, speed 5), iron, diamond, netherite. Hand, wooden,
  golden, or wrong tool: breaks eventually, drops **nothing**.
  Mining ticks at hardness 3.0: stone pickaxe
  `ceil(3.0*30/4) = 23`, iron 15, diamond 12.
- Drop is itself, one, at its current stage — mining never
  resets oxidation, and waxed drops waxed. No XP, no Fortune or
  Silk Touch effect (already self-drop).
- Explosion: blast 6.0, ordinary drop decay; no special
  immunity.

### 1.3 Obtaining — every route preserves stage

1. **Crafting:** 2 cut copper slabs of the *same* stage and
   wax state, stacked vertically (1×2, fits the 2×2 inventory
   grid) → 1 chiseled copper of that stage/wax. Mismatched
   slabs do not craft. The chain behind it: 9 copper ingots →
   block of copper; 4 blocks → 4 cut copper; 3 cut copper →
   6 cut copper slabs — all stage-preserving.
2. **Stonecutter:** 1 block of copper → **4** chiseled copper,
   or 1 cut copper → **1**, stage and wax carried over.
3. **Waxing recipe:** chiseled copper + honeycomb (shapeless,
   inventory grid) → waxed, same stage. Also by using
   honeycomb on the placed block.
4. **Generation:** trial chambers decorate with chiseled copper;
   waxed chiseled and waxed oxidized chiseled generate there.
   No other natural source.
5. There is **no** recipe back out: chiseled copper never
   uncrafts to slabs, cut copper, or ingots (pinned negative —
   do not let a generic storage-block sweep add one).

### 1.4 Oxidation — the identity behaviour

Unwaxed copper ages one stage at a time, driven only by random
ticks (Java; water, rain, and weather are irrelevant — pinned
negative against the intuitive model):

- On a random tick, with probability **64/1125** (≈5.69%) the
  block enters "pre-oxidation".
- It then scans all **non-waxed** copper blocks within taxicab
  (Manhattan) distance **4**. If any has a **lower** oxidation
  level, it does not oxidize. Otherwise, with `a` = nearby
  non-waxed copper count and `b` = nearby count at a higher
  level, `c = (b+1)/(a+1)` and the oxidation probability is
  `m·c²`, where `m = 0.75` for fresh copper, `1` for
  exposed/weathered. Oxidized is terminal.
- Consequences: a lone block averages ≈26.7 min to exposed,
  then ≈20 min per stage (≈66.7 min fresh → oxidized at
  default random tick speed 3); same-stage neighbours slow it
  quadratically (one same-stage neighbour → ¼ rate), and a
  fresher neighbour blocks progress entirely. Waxed neighbours
  are invisible to the scan.
- The scan is over **all** oxidizable copper (blocks, cut,
  stairs, slabs, grates, bulbs, doors, …), not just chiseled —
  oxidation level is a per-block-family property, so the system
  needs one descriptor table mapping every copper state to
  (family, stage, waxed, next-stage state), not per-block code.

### 1.5 Reversal and freezing

- **Honeycomb use** on a placed unwaxed block waxes it at its
  current stage; waxed never oxidizes and is excluded from
  neighbours' scans.
- **Axe use** on waxed removes only the wax; on unwaxed
  exposed/weathered/oxidized scrapes back exactly one stage;
  on fresh unwaxed does nothing. Costs 1 durability.
- **Lightning** striking copper (directly or via a lightning
  rod's radius [verify exact radius/cleaning count]) removes
  oxidation — one stage per affected block in Java [verify]
  — and strips wax.
- None of these change hardness/blast/drop; oxidation is
  appearance + map colour + instrument only for this block
  (unlike the copper bulb, whose light level drops per stage).

## 2. Current ZaCraftntion behaviour

- States 847/851/855/859 are `opaque_cube(..., 3.0, Pickaxe)`
  rows (`builtin.rs` copper batch 845–860) with block items
  (`zc-items`) and Faithful tiles 375/379/383/387 in both packs
  (`zc-meshing/src/tiles.rs`); tile PNGs verified present in
  both bundled packs and both upstream clones.
- One shared props arm `_ if key.contains("copper")` sets blast
  6.0, map colour **15 for every stage**, `SoundGroup::Metal`,
  stone-tier gate. The gate and blast are right; the map
  colours for exposed/weathered/oxidized are wrong (44/56/55),
  and the substring arm is a trap: it also catches
  `copper_ore`/`deepslate_copper_ore`/`raw_copper_block` if arm
  order ever changes (today their exact arms win first — verify
  before touching).
- `random_tick` defaults false and no behaviour module knows
  oxidation (`zc-behavior` random-tick dispatch covers leaves,
  sapling, farmland, wheat, grass): placed chiseled copper
  never ages.
- No waxed states/items/tiles; no `zc:copper_ingot`, no cut
  copper slab, no honeycomb item, no stonecutter, no recipe
  mentions any copper block — survival-unobtainable, and the
  stage-preserving recipe lattice cannot even be expressed
  until slabs + ingot exist.
- No use-on-block seam, so honeycomb-wax and axe-scrape have
  nowhere to live (same hole as door toggle, sign edit, hoe
  till); no lightning/weather system for de-oxidation; no
  trial-chamber generation; no `instrument` field on
  `BlockProps`, so the trumpet identity is unrecorded; no
  `SoundGroup::Copper` variant.

## 3. Gap table

| # | Gap | Severity | Notes |
|---|---|---|---|
| 1 | No oxidation: `random_tick` false, no ageing system | **Identity** | §1.4 formula; descriptor-driven across all copper families |
| 2 | Waxed 4 states/items absent (tiles reuse stage tiles) | High | append-only allocation; waxed = frozen + scan-invisible |
| 3 | No survival source: no ingot/slab/stonecutter/recipes | High | stage-preserving lattice, §1.3 |
| 4 | Map colours 15/15/15/15 vs 15/44/56/55 | Medium | XS fix in the shared arm; pin tests |
| 5 | No honeycomb wax / axe scrape (use-on-block seam) | Medium | shared seam; durability cost |
| 6 | Sound `Metal` vs dedicated copper type | Low | new `SoundGroup` variant, data-only until audio |
| 7 | No trial-chamber generation | Low | structures wave |
| 8 | No lightning de-oxidation | Low | weather wave; radius [verify] |
| 9 | Instrument trumpet unrecorded | Low | shared `instrument` field |
| 10 | Zero tests name chiseled copper | Low | pin row + stage table |

## 4. Plan, dependency order

1. **XS data pass (now):** per-stage map colours in the copper
   arm (match on stage prefix, keep ore/raw arms exact and
   first), `SoundGroup::Copper` variant, pin tests naming all
   four stages (hardness, blast, gate, map, self-drop).
2. **Waxed allocation:** append 4 waxed states + items reusing
   stage tiles (0 new tiles); props identical to stage except
   oxidation-exempt flag. Decide the descriptor shape here:
   one `COPPER_FAMILIES` table (family → 8 states in
   stage×wax order) in `zc-registry`, consumed by behaviour,
   recipes, and the axe/honeycomb seam — chiseled is one row;
   block/cut/grate/bulb/door/stairs/slab rows join as they land.
3. **Oxidation engine (`zc-behavior`):** `random_tick = true`
   on unwaxed stages 0–2 only; on tick, 64/1125 gate, then
   Manhattan-4 scan through the descriptor (any lower stage →
   abort; else `m·((b+1)/(a+1))²` roll), emit one edit to the
   next-stage state. Caller-seeded RNG like leaves/grass.
   Tests: lone-block rate sanity via seeded rolls, fresher
   neighbour blocks, same-stage neighbour quarters, waxed
   neighbour ignored, oxidized terminal.
4. **Source chain:** copper ingot item + furnace smelting
   (raw copper/ore → ingot) prerequisite; recipes 9 ingots →
   block, 4 blocks → 4 cut, 3 cut → 6 slabs (needs slab
   family), 2 slabs → chiseled — generated per stage×wax from
   the descriptor, never hand-written 8×; stonecutter routes
   (block → 4, cut → 1) with that system.
5. **Use-on-block seam:** honeycomb wax + axe scrape/wax-off
   as generic copper arms in the shared seam (sneak-bypass,
   durability), plus honeycomb item (bees/nest source later;
   creative/give until then, labelled).
6. **Consumers:** trial-chamber generation with structures;
   lightning cleaning with weather; `instrument` field
   (trumpet per stage) with the note-block wave.

## 5. Owner questions

- Land the oxidation engine with this family as the proving
  case, or hold until more copper families (bulb/door/stairs)
  exist so the descriptor is designed against all shapes at
  once? (Recommended: now — block/cut/chiseled/grate already
  give four families, and the scan is shape-blind.)
- `--` criteria: recommended held until oxidation + waxed +
  at least the slab recipe route land; the static cube alone
  is an unobtainable, never-ageing decoration.
- Waxed allocation order: append waxed chiseled now, or batch
  all waxed copper in one allocation wave to keep family state
  ranges contiguous?

## 6. Uncertainties flagged, not invented

- Exact tag list beyond `mineable/pickaxe`/`needs_stone_tool`.
- Lightning cleaning radius and stages removed per strike in
  Java 26.1.
- Whether the `contains("copper")` arm currently shadows any
  ore/raw props (arm order read, not executed).
