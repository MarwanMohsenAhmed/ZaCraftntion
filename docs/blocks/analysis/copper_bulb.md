# Copper Bulb — deep analysis

Block: `minecraft:copper_bulb`, representative of the 8-block
oxidation/waxing family. ZaCraftntion: **absent entirely** — no
state, item, tile, recipe, or behaviour arm names it (copper ore,
deepslate copper ore, raw copper block, and the plain/cut/
chiseled/grate copper cubes have landed; no bulb). Allocation
needed, counts only, no ids claimed: **4 states / 1 item / 4
tiles** for this block; **32 states / 8 items / 16 tiles** for
the whole family (waxed variants reuse the unwaxed tiles).
Faithful tiles verified present in both local clones
(`copper_bulb{,_lit,_powered,_lit_powered}.png` and the
exposed/weathered/oxidized sets, f32 + f64).

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **Family**: 8 blocks — 4 oxidation stages (copper, exposed,
  weathered, oxidized) × waxed/unwaxed. Dump: 26.1 block 1073
  (`copper_bulb`) through 1080 (waxed oxidized); 1.21.11 blocks
  1071–1078. Identical rows in both versions.
- **4 states per block**: `lit` (bool) × `powered` (bool).
  Default `lit=false, powered=false`. The two bits are
  independent: all four combinations are reachable and render
  differently (four textures per stage).
- **Static row**: hardness 3.0, blast resistance 6.0, stack 64,
  `filterLight` 15 (fully opaque cube, full collision, suffocates,
  spawnable top), non-flammable, does not catch fire from lava,
  drops itself. Note-block instrument harp (default).
- **Harvest gate**: stone pickaxe or better (`mineable/pickaxe` +
  `needs_stone_tool` tags; dump `harvestTools` = stone, copper,
  iron, diamond, netherite pickaxes). Hand, wooden, and golden
  pickaxes break it with **no drop** — golden is the clone trap
  (fast, wrong tier). Breaking times (JE): hand 15 s, wooden
  7.5 s, stone 1.15 s, copper 0.9 s, iron 0.75 s, diamond 0.6 s,
  netherite 0.5 s, golden 1.3 s.
- **Light**: unlit emits 0 at every stage. Lit emission depends
  on oxidation stage, waxed or not: **15 / 12 / 8 / 4**
  (unoxidized / exposed / weathered / oxidized). This is the
  only vanilla light whose brightness is a function of a
  weathering clock.
- **Toggle identity (the block)**: it is a 1-bit memory, not a
  lamp. On the **rising edge** of redstone power it instantly
  flips `lit` and sets `powered=true`; while power is held,
  nothing further changes; on the falling edge only
  `powered=false` is written and `lit` **persists** with no
  power at all. The next pulse flips it back. Contrast redstone
  lamp: lit exactly while powered (plus its 4-tick off delay).
  A level-triggered implementation (`lit := powered`) is the
  failure mode to guard against — it would look right in a
  lever-on screenshot and be wrong in every real circuit.
- **Powered indicator**: while `powered=true` a red crystal/dot
  shows in the centre of every face texture, lit or not. An
  observer watching the bulb fires on both `powered` edges
  (and on `lit` flips, which coincide with the rising edge).
- **Conductivity**: **not conductive**, despite being an opaque
  cube. Strongly/weakly powering it does not relay power to
  neighbours or dust, unlike stone — and unlike the redstone
  lamp, which *is* a conductor. The two light blocks have
  opposite conductivity; copying the lamp arm either way is a
  parity bug. Dust can still sit on top of it (full-cube top
  face) and power it from above.
- **Comparator read**: a comparator reading the bulb outputs
  **15 while lit, 0 while unlit, regardless of oxidation
  stage** — it reads the `lit` bit, not the light level. Bulb +
  comparator is the canonical compact T flip-flop. The bulb
  itself emits no redstone power to dust/components directly.
- **Oxidation**: unwaxed bulbs random-tick through the four
  stages like all copper, preserving `lit`/`powered` across the
  stage change (so a lit bulb visibly dims 15→12→8→4 over
  time). Waxed bulbs never oxidize. Axe scraping removes wax
  first, then one oxidation stage per use, preserving
  `lit`/`powered`; lightning deoxidizes in a radius like other
  copper. Honeycomb use waxes in place. Exact oxidation
  probability/neighbour-count formula is the shared copper
  system, not bulb-specific `[verify]` against decompiled
  `WeatheringCopper` when that wave lands — do not invent a
  per-block rate.
- **Map colours** (per stage, waxed same): unoxidized **15
  COLOR_ORANGE**, exposed **44 TERRACOTTA_LIGHT_GRAY**,
  weathered **56 WARPED_STEM**, oxidized **55 WARPED_NYLIUM**.
  Not a dye-colour ramp; cloning wool/concrete tables is wrong.
- **Sound**: dedicated `copper_bulb` sound type (break/place/
  step/hit/fall), plus `block.copper_bulb.turn_on` /
  `turn_off` toggle sounds (attenuation 6) and the shared
  wax-on/wax-off/scrape item sounds.
- **Recipe**: shaped, crafting table required — 3 matching
  blocks of copper (same oxidation stage **and** same waxed
  state; cut/chiseled copper do not substitute) in the
  top-centre, middle-left, middle-right slots, 1 blaze rod
  centre, 1 redstone dust bottom-centre → **4 bulbs** of the
  matching stage/waxing. Plus shapeless waxing: unwaxed bulb +
  honeycomb → waxed bulb, stage preserved.
- **Generation**: trial chambers generate lit, waxed bulbs at
  random oxidation stages. No terrain generation.
- **Placement**: placed unlit. Placing directly against an
  already-active source — whether the placement neighbour
  update counts as a rising edge and toggles it on — is
  `[verify]` against Java behaviour before pinning; the
  `powered` bit must at minimum end up mirroring the input so
  the first real pulse is not swallowed or doubled.
- **Piston**: normal push reaction (movable, sticky-pullable);
  `lit`/`powered` travel with the block and re-evaluate at the
  destination like any neighbour update `[verify]` for the
  moved-into-power edge case, same question as placement.

## 2. Current ZaCraftntion behaviour

- **Absent**: no `zc:copper_bulb` (or any family member) in
  `crates/zc-registry/src/builtin.rs`, `crates/zc-items`, tiles,
  or behaviour. `docs/blocks/BLOCK-LIST.md` lines 1092–1099 list
  all 8 unmarked. Concurrent parent work has landed the copper
  cubes (states 845–860: block/cut/chiseled/grate × 4 stages,
  unwaxed only) — the bulb's recipe ingredient exists as a
  block, but see below.
- **Nearest relative, redstone lamp** (states 23/24): correct
  emission-per-state pattern (`BlockDef.emission` 0/15),
  Faithful off/on tiles, reactive `step_lamp` in
  `crates/zc-behavior/src/redstone.rs`. But its semantics are
  the inverse of the bulb's (level-triggered, symmetric 1-tick
  timing vs Minecraft instant-on/4-tick-off — see
  `redstone_lamp.md`), and it is currently hard-excluded from
  `is_redstone_conductor`, which is wrong for the lamp but
  would be right for the bulb. The bulb must not inherit the
  lamp arm by analogy.
- **Power query exists**: `is_lamp_powered` already answers
  "is any neighbour powering this cell" (active source, powered
  wire, strongly powered solid) — exactly the input the bulb's
  edge detector needs, subject to the inherited caveats (lever
  strongly powers all six directions; wire pointing away still
  powers; weak-power relay incomplete).
- **No immediate neighbour-update seam**: `neighbor_changed`
  in `crates/zc-behavior/src/lib.rs` only returns deduplicated
  `ScheduleRequest`s; state flips happen in `scheduled_update`
  a tick later. Minecraft toggles the bulb **instantly** in the
  neighbour update. A delay-1 bulb is observable: 1-tick pulses
  can be swallowed entirely (power gone before the step runs,
  edge never seen), and observer/comparator timing shifts.
  This is the same shared seam sponge/dispenser/note-block/
  lamp-on-edge need; the bulb is another proving case, and
  arguably the cleanest, since its whole identity is an edge.
- **No oxidation system**: landed copper cubes are static rows;
  no random-tick weathering dispatch (`random_tick` in
  `zc-behavior` handles leaves/saplings/farmland/wheat/grass
  only), no waxed variants of anything, no axe-scrape or
  honeycomb use-on-block seam (axe stripping is viewer-side,
  logs only, and broken in Creative), no lightning.
- **No comparator, no observer**: the bulb's defining consumer
  (comparator reads `lit` → T flip-flop) cannot be expressed;
  there is no analog-output channel on `BlockProps` and no
  comparator block. Observer likewise absent.
- **Recipe chain broken at both ends**: no `zc:copper_ingot`
  item and no furnace, so copper blocks have no survival
  producer; no `zc:blaze_rod` item (no blazes/Nether); no
  `zc:honeycomb` (no bees). Redstone dust exists. The shaped
  pattern itself (3+1+1 → 4, stage-matched) also exceeds the
  current `Recipe` model: ingredients are keyed counts with
  `any_of` groups, so "three of the *same* stage, output stage
  follows input" needs either 8 explicit recipes (fine) — but
  shaped-position fidelity is already approximated by the
  one-key craft, consistent with existing recipes.
- **Sound**: no `SoundGroup::CopperBulb` variant; no audio
  engine consumes sound groups yet regardless.

## 3. Gap table

| # | Aspect | Minecraft | ZaCraftntion | Severity |
|---|--------|-----------|--------------|----------|
| 1 | Existence | 8 blocks × 4 states | absent | H |
| 2 | Toggle semantics | rising-edge flip, `lit` persists unpowered | no arm; lamp arm is level-triggered (inverse) | H |
| 3 | Toggle timing | instant, same neighbour update | schedule-only seam, ≥1 tick, short pulses swallowed | H |
| 4 | Light by stage | lit 15/12/8/4, unlit 0 | no states to carry emission | H |
| 5 | Oxidation clock | random-tick stage advance, bits preserved | no weathering system at all | H |
| 6 | Wax/scrape | honeycomb wax, axe unwax/deoxidize | no items, no use-on-block seam | M |
| 7 | Comparator read | 15 lit / 0 unlit, stage-independent | no comparator, no analog channel | M |
| 8 | Conductivity | non-conductive opaque cube | conductor derived from opaque full cube → would relay | M |
| 9 | Recipe | 3 matching copper blocks + blaze rod + dust → 4 | blaze rod/copper ingot/furnace absent | M |
| 10 | Harvest gate | stone-tier pickaxe, golden excluded | no row (gate model can express it: `ToolTier::Stone`) | L |
| 11 | Map colours | 15/44/56/55 per stage | no row | L |
| 12 | Observer/sound/generation | powered-edge observe, toggle sounds, trial chambers | all absent systems | L |

## 4. Implementation plan (dependency-ordered)

1. **Descriptor family rows** (`zc-registry`): one
   `COPPER_BULB` descriptor table — 8 rows (stage × waxed),
   each with 4 appended states ordered
   `(lit,powered)` = (F,F),(F,T),(T,F),(T,T) or documented
   equivalent, default (F,F) as the item state. Hardness 3.0,
   blast 6.0, opacity 15, emission per stage on lit states
   only (15/12/8/4), `ToolTag::Pickaxe`,
   `tool_tier = Stone`, `requires_correct_tool = true`, map
   colours 15/44/56/55, drop = own item from all 4 states,
   non-flammable. Add `SoundGroup::CopperBulb`. Pin tests:
   emission matrix, gate (golden pickaxe drops nothing),
   map colours, drop-from-lit. Decide the key encoding now
   (separate keys per stage like Minecraft vs one key + props)
   with save-v2 in mind — append-only ids make this one-way.
2. **Tiles** (`zc-meshing` + packs): 16 Faithful tiles
   (4 stages × lit/powered), waxed states alias unwaxed tiles.
   Atlas is 32×32 since wave 29, so no capacity issue.
3. **Edge behaviour** (`zc-behavior`): `is_copper_bulb(state)`
   + decode/encode helpers in registry; reactive arm reading
   input via the existing `is_lamp_powered` query (rename to a
   neutral `is_cell_powered` when touched). Transition table,
   exactly: `powered` := input; if input rose (was F, now T)
   then `lit` := !`lit`. Falling edge never touches `lit`.
   Land on the **immediate neighbour-update seam** when it
   exists; if the family lands before it, a delay-1 scheduled
   step must be labelled an approximation in the report, with
   the swallowed-pulse case named — not silently shipped as
   parity. Wake neighbours on flip (comparator/observer later;
   wire must *not* be powered by the bulb).
4. **Non-conductor exclusion**: add bulbs to the explicit
   non-conductor set in `is_redstone_conductor` alongside
   pistons/command blocks — and do **not** let the pending
   lamp-conductivity fix sweep the bulb in; pin both directions
   with tests (lamp relays, bulb does not) in the same commit
   that fixes the lamp.
5. **Items + recipes** (`zc-items`): 8 block items, stack 64.
   8 explicit shaped recipes (stage/wax-matched copper block
   ×3 + blaze rod + redstone → 4) once `zc:blaze_rod` exists;
   waxing recipes once `zc:honeycomb` exists. Until then the
   family is creative-only — say so in the wave report, do not
   fake the ingredient with a substitute.
6. **Oxidation system** (shared copper wave, not bulb-only):
   random-tick weathering dispatch over a copper descriptor
   (all copper families: block/cut/chiseled/grate/bulb/door/
   trapdoor/bars/chain/lantern…), stage advance preserving
   non-stage state bits (`lit`/`powered` here), waxed rows
   excluded, neighbour-count probability `[verify]` from
   decompiled data. Bulb acceptance test: lit bulb dims
   15→12→8→4 across stages without ever toggling.
7. **Use-on-block seam**: axe scrape (wax off, then stage
   down, bits preserved, durability cost, Creative included)
   and honeycomb wax, generalising the log-strip arm into sim
   with sneak-bypass. Shared with strip/till/path/bone-meal.
8. **Comparator + observer consumers**: analog-output query
   `comparator_output(state) -> u8` on props/descriptor
   (bulb: lit ? 15 : 0) landed with the comparator block;
   observer fires on `powered`/`lit` change via the general
   block-change notification. T flip-flop integration test:
   button → bulb → comparator → lamp toggles per press.
9. **Deferred, recorded**: trial-chamber generation (lit waxed
   random-stage bulbs), lightning deoxidation, toggle/wax/
   scrape sounds (audio engine), sulfur-cube archetype
   (26.x, out of 26.1 scope).

## 5. Owner questions

- Land the bulb family **before** the immediate-update seam
  (delay-1 toggle, labelled approximation, short pulses
  swallowed) or hold it as a proving case for that seam?
  Recommendation: hold the behaviour, land rows/tiles only if
  a creative-mode light is wanted sooner.
- Creative-only family ahead of blaze rod/furnace/honeycomb
  (wool/concrete precedent) vs waiting for the survival chain?
- `--` criteria: recommended after edge toggle on the
  immediate seam + oxidation + wax/scrape + comparator read;
  not held for trial chambers/lightning/audio.
- Key encoding for stage/waxed families (8 keys vs 1 key +
  props) — bulb is a small proving case before doors/bars/
  chains multiply the decision.
