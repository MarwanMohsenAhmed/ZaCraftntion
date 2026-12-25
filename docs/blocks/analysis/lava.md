# lava — deep analysis and exact-parity plan

Status: studied, not implemented (analysis only). Java Edition is the
target unless stated. Sources: PrismarineJS minecraft-data 26.1
`blocks.json` (local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Lava" / "Fluid" / "Fire" semantics, and the current ZaCraftntion code
cited inline. Values marked `[verify]` are from memory of Wiki/vanilla
behaviour and must be confirmed against Wiki or Mojang data before they
are baked into code — they are flagged, never silently asserted.

## 0. Verdict in one paragraph

Lava is one of our oldest and most complete blocks — source + 3 flowing
states (ids 13, 32–34), emission 15, contact solidification
(cobble/stone/obsidian) already owner-corrected and exhaustively
tested, deep-cave terrain basins, a lava swim medium, and mob lava
damage — but it is wrong in several player-visible ways: it ticks at
**15 ticks instead of Minecraft's 30** (every lava dynamic runs at
double speed), its compressed levels render and *measure* at roughly
half Minecraft's heights (a falling lava column only counts as lava in
its bottom third for damage/swimming), the **player takes no lava
damage and never catches fire** in Survival, mobs take 1 HP/tick
(20 HP/s) instead of 4 HP per 10 ticks plus 15 s of burning, there is
no slope-seeking flow, no fire ignition of nearby flammables, no
bucket (so no lava bucket, no 20,000-tick furnace fuel, no cauldron
drip renewal, no basalt generator), and no ultrawarm/Nether parameter
set (10-tick delay, 7-block spread). The static row is nearly exact;
the work is fluid-parameter parity, the fire/entity-burning system,
and the bucket/cauldron family.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:lava`, fluid, **no item** (obtained via lava bucket) | Wiki |
| Hardness / blast resistance | 100 / 100 (unbreakable, explosion-immune) | data 26.1 |
| Luminous | **emission 15** (maximum) | data `emitLight: 15` |
| Light filtering | `filterLight = 1` | data |
| Collision / shape | empty bounding box, no collision; not targetable by normal raycast (bucket uses fluid raycast) | data `boundingBox: empty`, Wiki |
| Push reaction | DESTROY (piston breaks it, no drop, sticky does not pull) | Wiki |
| Replaceable | yes — placing a block into lava replaces it | Wiki |
| Map colour | 16 FIRE `[verify]` | Wiki |
| Sound | ambient lava pops (random), sizzle/extinguish on water contact `[verify exact events]` | Wiki |
| Renewable | yes, only via pointed-dripstone cauldron drip (1.7); **no infinite-source rule** like water | Wiki |

### 1.2 States — `level` 0–15

One property, 16 state values (data 26.1: `level` int 0–15):

- `level=0`: source block, fluid amount 8.
- `level=1..7`: flowing, amount `8 − level` (7 down to 1).
- `level=8..15`: falling column, amount 8 regardless (`level − 8` is
  the horizontal distance the column originated from).

Rendered/measured surface height is `amount / 9` of a block for a cell
with no same fluid above (source ≈ 0.889, amount 6 ≈ 0.667, amount 2
≈ 0.222) `[verify /9 vs model constants]`; a cell with the same fluid
directly above renders full height. Corner heights average neighbours,
and the top face UV rotates/scales with the flow vector — flowing lava
visibly streams downhill. Textures are animated (`lava_still`,
`lava_flow` frame strips).

### 1.3 Flow rules

- **Tick delay: 30 ticks (1.5 s) in the Overworld, 10 ticks in
  ultrawarm dimensions (the Nether).** Water is 5. Lava is therefore
  6× slower than water overworld, 2× in the Nether.
- **Drop-off: 2 per horizontal cell overworld** → amounts 8 → 6 → 4 → 2,
  spread **3 blocks** from a source on flat ground. **Ultrawarm
  drop-off 1** → amounts 7..1, spread **7 blocks**, like water.
- **Slope seeking:** before spreading horizontally, lava searches for
  a drop (hole) within slope-find distance **2 overworld / 4
  ultrawarm** (water: 4) and preferentially flows toward the nearest
  drop(s) instead of spreading in all four directions. This is why a
  lava stream on a slope hugs a path instead of sheeting evenly.
- Downward flow takes priority: lava over a replaceable cell falls
  (falling state, amount 8) and does not spread horizontally mid-fall
  until it lands; a falling column landing on a source lake spreads
  from the lake surface.
- Flowing lava destroys replaceable non-fluid blocks it enters
  (plants, torches, snow layers, rails, etc.); their drops burn.
  It does not flow into solid blocks, closed trapdoors/fence gates,
  or waterlogged cells (it interacts instead, 1.4).
- Flow pushes entities along the flow vector (current force, weaker
  than water's in practice because of lava drag, 1.5).
- Sources never decay; flowing cells recompute from neighbours and
  recede when the source is removed, one delay-step at a time.
- No infinite lava: two adjacent sources never create a third.

### 1.4 Contact with water, ice, soul soil

Direction matters — which fluid flows into which decides the product:

| Situation | Result | Cell |
|---|---|---|
| Water flows into / touches a lava **source** (above or beside) | **obsidian** | lava source cell; water survives |
| Water flows into **flowing** lava | **cobblestone** | lava cell (cobblestone-generator geometry) |
| Lava flows **down into** water | **stone** | water cell (stone-generator geometry) |
| Lava flows over **soul soil** with **blue ice** adjacent to the soul soil | **basalt** | lava cell `[verify exact adjacency: blue ice beside/below soul soil]` |
| Water bucket emptied in ultrawarm dimension | water evaporates (fizz, no block) | — |

Lava meeting a waterlogged block, wet sponge, etc. follows the same
fluid-interaction table `[verify edge cases]`. Solidification plays
the extinguish sizzle and spawns smoke particles.

### 1.5 Entities: damage, burning, swimming

- **Lava damage: 4 HP (2 hearts) per hit**, damage type `lava`,
  subject to the standard hurt-invulnerability window, so continuous
  immersion effectively deals 4 HP every 10 ticks (8 HP/s).
- **Ignition: entities in lava are set on fire for 15 s (300 fire
  ticks).** Fire then deals 1 HP/s (every 20 ticks) until it expires
  or is extinguished (water, rain, powder snow). Fire ticks keep
  burning after leaving the lava — escaping does not stop the damage.
- Fire-immune mobs (nether mobs, magma cubes, blazes, etc.) take
  neither lava nor fire damage and do not ignite. Armour and Fire
  Protection reduce lava/fire damage; Fire Resistance negates both.
- **Item entities burn up in lava** (effectively immediate) except
  fire-immune items (netherite gear). XP orbs likewise. Boats burn/
  sink; TNT touching lava/fire is primed.
- **Swimming is slow and heavy:** per-tick velocity drag ≈ ×0.5 in
  lava vs ×0.8 in water `[verify]`, weak buoyancy/slow sink, no
  sprint-swim, jumping out onto a 1-block shore is hard, and vision
  is a dense orange fog with a lava overlay at eye level. Fall damage
  is negated by landing in lava (but you are now on fire).
- Mobs pathfind-avoid lava where their AI allows; panicking/burning
  mobs flee.

### 1.6 Igniting blocks (random tick)

Lava random-ticks: it attempts to place fire in air cells near
flammable blocks — flammables within roughly 2 blocks horizontally
and 1 block vertically of lava can catch `[verify exact sampling
algorithm and radii]` — gated by the fire-spread gamerule
(`doFireTick` historically; newer versions rename/split it
`[verify for target version]`). This is the classic "wooden house too
close to a lava pool burns down" rule. Ember particles and pop sounds
accompany it. Fire itself then spreads/burns per flammability odds
(ignite/burn data we already store per block).

### 1.7 Bucket, furnace, cauldron

- **Empty bucket** scoops a lava **source** only (flowing lava cannot
  be scooped) → **lava bucket**; placing it creates a source.
  Dispensers can scoop/place too.
- **Lava bucket is furnace fuel: 20,000 ticks (100 smelts)**, and the
  empty bucket is returned as a crafting/smelting remainder.
- **Cauldron:** lava bucket fills a cauldron → `lava_cauldron`
  (emission 15, data-verified); empty bucket retrieves it. Entities
  standing in a lava cauldron take lava damage/ignite `[verify]`.
- **Renewable lava:** a pointed dripstone stalactite under a lava
  source (source above a solid block, dripstone hanging below it)
  drips into a cauldron below, eventually filling it with lava —
  random-tick driven, slow `[verify exact chance/rate]`. This is the
  only renewable lava source.
- Lava under a cauldron/dripstone variants, lava in dispensers as
  weapon, and lava + pointed dripstone damage are family scope.

### 1.8 Generation

Surface lava lakes and springs (rare, can ignite forests), cave lava
pools, aquifers, ravines, ruined portals/blacksmiths, and — since
1.18 — caves below about **y = −54 are flooded with lava** (the lava
level) `[verify exact level]`. Nether: vast lava seas at y ≈ 31,
lava falls, deltas. Lava is a primary deep-cave light source
(emission 15) and hazard.

## 2. ZaCraftntion today

| Aspect | State in code |
|---|---|
| Registry | 4 states: id 13 `zc:lava` (source), 32/33/34 `zc:lava_level_3/2/1`. Opacity 1 (= filterLight 1 ✓), emission 15 ✓, Fluid layer, Empty shape, no collision, hardness 100 (`builtin.rs` lava + `lava_flow` rows). Props arm (`zc:lava*`): blast 100 ✓, push Destroy ✓, replaceable ✓, spawn_surface false ✓, drop None ✓, sound None, **map_color left 0**, **random_tick false**. |
| Level model | Shared scale: source = 8, lava flowing compressed to 3/2/1 (`fluid_level`/`fluid_state`/`next_horizontal_level` in `builtin.rs` + `zc-behavior/src/lib.rs`): source → 3 → 2 → 1 → 0, i.e. correct 3-block overworld reach, but amounts are 3/2/1 where MC has 6/4/2, and falling reuses level 3 (`LAVA_FALLING_LEVEL = 3`). No states exist for amounts 7/5/3/1 (ultrawarm) or a distinct falling state. |
| Tick delay | `LAVA_TICK_DELAY = 15` (`zc-behavior/src/lib.rs:63`, configurable via `BehaviorConfig.lava_tick_delay`). **MC is 30 overworld / 10 ultrawarm** — ours is 2× too fast overworld and there is no dimension parameter at all. |
| Flow algorithm | `zc-behavior/src/fluid.rs`: recompute-or-decay flowing cells, contact step, down-first, then spread to **all four** horizontal neighbours. No slope seeking, no flow-vector/current, cannot flow into replaceable non-air blocks (torch/slab/lantern explicitly block it — test `fluids_do_not_replace_solid_torch_slab_or_lantern`), no waterlogged interaction. Infinite-source rule correctly water-only. |
| Contact | Implemented and owner-corrected: flowing lava + water above/beside → cobblestone in lava cell; source + water above/beside → obsidian; lava down into water → stone in water cell; horizontal flow into opposite fluid schedules contact, never overwrites. Exhaustive direction matrix + owner-correction tests exist. Approximation: conversion is geometry-based (any water above/beside), not flow-direction-based, so static-adjacency edge cases can pick cobble where MC's who-flowed-into-whom rule picks stone and vice versa `[characterise in tests]`. No basalt (soul soil/blue ice/basalt blocks do not exist), no sizzle/particles (no audio/particle system). |
| Heights / medium | Surface height `14/16 × level/8` (`zc-physics/src/medium.rs`): source 0.875 (≈ MC 0.889 ✓), flowing 3/2/1 → 0.33/0.22/0.11 vs MC ≈ 0.67/0.44/0.22 (**half height**), falling column 0.33 vs MC full — so head-height lava in a waterfall does not register as lava for medium/damage/swim queries. Meshing uses the same level-scaled heights; one tile (15) all faces, Faithful first frame of the animated texture (`pack.toml` note), no flow tile, no UV flow rotation, no corner averaging. |
| Player | Swim medium exists with invented constants (`LAVA_FLUID`: gravity scale 0.20, drag 8/s, thrust 10, max speed 1.2 b/s; test asserts only "slower than water"). **No player lava damage, no ignition, no fire ticks, no fog/overlay** — viewer health changes only from zombies and suffocation. Survival players can swim in lava indefinitely. |
| Mobs/items | `LAVA_DAMAGE_PER_TICK = 1.0` applied every tick AABB overlaps lava (`zc-entities/src/store.rs`): 20 HP/s vs MC 8 HP/s + burning. No fire-tick state on entities, no burning after exit, no fire-immune species flag, no armour/Fire-Resistance hook. ItemDrop (5 HP) survives ~5 ticks instead of burning immediately; FallingBlock (5 HP) also takes lava damage, which MC falling-block entities do not `[verify]`. AI avoids lava when pathing and flees on lava damage ✓ (behaviour exists, numbers wrong). No current push on entities. |
| Bucket/fuel/cauldron | No bucket items at all in `zc-items`, no furnace, so lava bucket / 20,000-tick fuel / remainder-bucket model all absent (`fuel_ticks: u16` would fit 20,000, but `ItemDef` has no remainder field). No cauldron, lava_cauldron, pointed dripstone, basalt, soul soil, or blue ice blocks. |
| Ignition | No fire engine; lava `random_tick = false`, so lava never ignites nearby wood/leaves despite flammability odds being stored in `BlockProps` (ignite/burn). TNT in lava does not prime from lava contact. |
| Terrain | Deep-cave floor basins only: 2D mask (`is_lava_basin`, fbm scale 1/64) fills open carved caves at y −55..−53 with source lava (`zc-terrain/src/features.rs`). No surface lakes/springs, no aquifer/ravine lava, no "all caves below lava level flooded" rule, no Nether. Owner verdict on record: caves/lava feel weak. |
| Raycast/placement | Fluids are traversed by the targeting raycast ✓ (MC-like for breaking); no fluid-raycast mode for buckets. Placing blocks into lava replaces it ✓ via `replaceable`. Creative hotbar can place lava source directly (dev convenience, MC creative uses bucket). |

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = wrong in
specific systems, L = metadata/future systems.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Tick delay | 30 overworld / 10 ultrawarm | 15, no dimension param | **H** (all lava dynamics 2× fast) |
| 2 | Player lava damage + ignition | 4 HP/10 ticks + 15 s fire | none; swim forever | **H** |
| 3 | Mob damage cadence | 4 HP per 10 ticks + burning after exit | 1 HP/tick (20/s), no fire state | **H** |
| 4 | Flowing/falling heights | amounts 6/4/2, falling full; height amount/9 | levels 3/2/1 at half height; falling column ⅓ height for render + medium | **H** |
| 5 | Slope seeking | prefer flow toward drop within 2 (4 ultrawarm) | sheets in all 4 directions | M–H (stream shapes wrong) |
| 6 | Igniting flammables | random-tick fire placement near lava, gamerule-gated | never; no fire engine | **H** (with fire wave) |
| 7 | Bucket / lava bucket fuel | scoop source, place source, 20,000-tick fuel + bucket remainder | no buckets, no furnace | M (items/furnace-gated) |
| 8 | Cauldron + dripstone renewal | lava cauldron (light 15), drip fills cauldron | blocks absent | M |
| 9 | Basalt generator | lava over soul soil + blue ice → basalt | blocks absent | M |
| 10 | Flow into replaceables | destroys plants/torches/snow, drops burn | blocked by torch/slab/lantern alike | M |
| 11 | Item burning | items/XP burn ~immediately (netherite immune) | 5 HP ≈ 5 ticks; no immunity flag | M |
| 12 | Swim physics | drag ×0.5/tick `[verify]`, weak buoyancy, fog/overlay, no sprint-swim | invented constants, relative-only test, no fog | M |
| 13 | Current push | flow vector pushes entities | none | M (shared with water) |
| 14 | Ultrawarm parameter set | delay 10, drop-off 1, spread 7, slope 4, water evaporates | no dimension concept in behavior config | M (Nether-gated) |
| 15 | Contact direction nuance | who-flows-into-whom picks cobble vs stone | geometry approximation | L–M |
| 16 | Generation | surface lakes/springs, cave pools, below −54 flooded `[verify]`, Nether seas | deep basin mask y −55..−53 only | M |
| 17 | Rendering | animated still/flow tiles, flow UV rotation, corner heights, fog | static first frame, one tile, flat level heights | M |
| 18 | Map colour / sound | 16 FIRE `[verify]`; pops/sizzle | 0; silent (no audio system) | L |
| 19 | Emission 15 / filter 1 / blast 100 / push Destroy / replaceable / no infinite lava / contact products | as spec | ✓ exact, tested | — |

## 4. Parity plan

Dependency order. Steps 0–1 are lava/fluid-local and cheap; steps 2–5
ride shared systems (fire, entity status, items/furnace, block
families) and should land with those waves, lava as a consumer.

### Step 0 — immediate numeric fixes (independent, do first)

- `LAVA_TICK_DELAY` 15 → **30**. Update behaviour tests that step lava
  (they must advance 30 ticks per spread step; cobble-generator cycle
  time doubles to MC's). Water stays 5.
- Height mapping: keep state ids, reinterpret flowing levels as MC
  amounts 6/4/2 for height purposes — i.e. surface height becomes
  `amount/9` with amount = {source 8, L3 6, L2 4, L1 2} in
  `zc-physics::medium` and the mesher's fluid height, instead of
  `14/16 × level/8`. Falling columns need full height: until a
  falling state exists (step 1), a lava cell with lava directly above
  measures/renders full height (MC's own rule for stacked fluid).
- Map colour 16 `[verify]` in the `zc:lava*` props arm.
- Tests: exact spread timing (source placed at t, first ring at
  t+30, second t+60, third t+90, no fourth ring); medium query at
  head height inside a falling column = Lava; flowing heights
  6/9, 4/9, 2/9.

### Step 1 — fluid parameter set + slope seeking (`zc-behavior`, shared with water)

Replace the hardcoded kind branches with a parameter struct consumed
by `fluid.rs`:

```rust
struct FluidParams { tick_delay: u64, drop_off: u8, slope_find: u8 }
 // water:            5, 1, 4
 // lava overworld:  30, 2, 2
 // lava ultrawarm:  10, 1, 4
```

`BehaviorConfig` gains a dimension/ultrawarm flag (composition root
sets it; single-dimension today = overworld values). Slope seeking:
when spreading horizontally, evaluate each direction's slope distance
to a drop (bounded BFS/DFS in the fluid module, deterministic
tie-breaking by direction order) and flow only toward minimal-distance
directions, MC-style; if no drop in range, spread all valid
directions. This changes water too (water slope 4) — one engine, both
fluids, tests for both. Flow into replaceable non-fluid blocks:
destroy them (emit loot outcome for water; burn/no-drop for lava)
instead of treating torch/slab/lantern uniformly as walls — needs the
schema `replaceable`-by-fluid distinction (slab stays solid, torch/
plant/snow do not) `[verify per-block fluid-replaceable set]`.

State allocation (append-only, claim at implementation time, not
here): **+1 falling-lava state** (amount 8, full height, distinct
from level 3) so falling columns stop borrowing the weakest flowing
state; **+4 flowing states** (amounts 7/5/3/1) only when ultrawarm
lands, completing amounts 7..1. Keys encode amount/falling like
leaves keys do. Existing ids 13/32–34 keep meaning source/6/4/2.

### Step 2 — entity burning system (`zc-entities` + viewer player)

Shared status system, lava is the main igniter:

- Entity gains `fire_ticks: u16` and a fire-immune flag per kind.
  Lava contact: damage 4 HP with 10-tick hurt-invulnerability cadence
  (replace `LAVA_DAMAGE_PER_TICK`), set `fire_ticks = 300`. Fire:
  1 HP per 20 ticks while `fire_ticks > 0`, decrement per tick,
  extinguish in water/rain. Damage-source split `Lava` vs `Fire`
  (death messages, armour/Fire-Protection hooks later).
- ItemDrop: burn immediately in lava unless item is fire-immune
  (item flag, netherite later); FallingBlock: no lava damage
  `[verify]`. XP orbs when they exist.
- Player: same numbers in Survival (viewer health), Creative immune;
  hurt cooldown already exists (10 ticks) — reuse it so cadence
  matches mobs. Burning overlay/fog is render scope (step 5).
- TNT priming on lava/fire contact hooks into the fire system
  (step 3), not lava code.
- Tests: zombie in lava loses exactly 4 HP at t, t+10, t+20…;
  exits at 1 s, keeps burning 1 HP/s until 15 s or water; item drop
  gone same tick; player Survival cadence identical; Creative zero.

### Step 3 — fire engine + lava ignition (`zc-behavior`, new `fire.rs`)

Fire block + spread/burn-out using stored ignite/burn odds,
gamerule flag in config (default on, MC default). Lava rows set
`random_tick = true`; random-tick handler attempts fire placement
near flammables per the verified MC sampling algorithm (confirm
radii/chances first — §1.6 `[verify]`), ember particles as outcome
data for the renderer. This also unblocks leaves/planks burning,
TNT-by-fire, and campfire-adjacent systems. Lava-specific code is
only the random-tick igniter; everything else is the fire engine.

### Step 4 — bucket, furnace fuel, cauldron family (items wave)

- Items: `bucket`, `lava_bucket` (+ water/milk/powder-snow siblings
  in their waves). `ItemDef` gains `remainder: Option<ItemId>`
  (lava bucket → bucket) — needed by crafting too. Fuel data:
  lava bucket 20,000 ticks (fits `u16`).
- Use-on-block: fluid raycast mode in physics (ray stops at fluid
  source for bucket), scoop source only, place source, schedule
  fluid tick; dispenser behaviour later.
- Blocks: `cauldron`, `lava_cauldron` (emission 15), `pointed_dripstone`
  (+ drip random tick filling cauldron below a lava source —
  renewable lava), `soul_soil`, `blue_ice`, `basalt` (axis states) +
  basalt contact rule in `fluid.rs` beside cobble/stone/obsidian.
  Each is its own block analysis; lava plan only wires the
  interactions. Cauldron contents are block-state/block-entity scope
  decided in the cauldron analysis.

### Step 5 — movement, current, rendering polish

- Swim constants from MC's drag model (per-tick multipliers) instead
  of invented SI constants, or calibrate the SI constants to measured
  MC speeds (terminal sink speed, horizontal swim speed, shore-exit
  ability) with exact-assertion tests replacing the relative
  "slower than water" test. No sprint-swim in lava; fall-damage
  negation on lava landing (then ignition, step 2).
- Current force: fluid module exposes flow vector per cell (from
  level gradient + falling), entities/player accumulate push —
  shared with water, one implementation.
- Rendering: animated lava tiles (atlas frame strips + time uniform),
  `lava_flow` tile with UV rotation by flow vector, corner-averaged
  top heights, lava fog + eye overlay, ember/sizzle particles and
  sounds when audio lands. Faithful animated tiles already exist
  upstream; bundle still+flow frame strips under the existing
  licence/credit hygiene.

### Step 6 — generation (`zc-terrain`)

Surface lava lakes/springs (with fire-risk clearing rules), cave
pools at more depths, flood carved caves below the lava level
`[verify y]`, aquifer lava pockets; Nether seas/falls with the
dimension wave. Keep generation writing source state only; flow
settles via scheduled ticks after load (already the pattern).
Determinism: terrain hash changes deliberately, noted in commit.

### Tests (exact assertions, beyond step-local ones)

Contact matrix re-run at delay 30 (products unchanged, timing
doubled); slope-seeking: stream on a ledge flows only toward the
drop, flat pool spreads 3 rings amounts 6/4/2; ultrawarm config:
delay 10, 7 rings amounts 7..1, water bucket evaporates (when
buckets exist); basalt generator geometry; cauldron drip fill +
bucket round-trip; furnace: lava bucket smelts exactly 100 items and
returns bucket; ignition: planks at verified max range catch within
bounded random ticks with seeded RNG, at range+1 never; save/replay
round-trip of falling/amount states.

## 5. Architecture blockers

### B1. No dimension/ultrawarm concept — parameterise, don't fork

`BehaviorConfig` has one lava delay; MC lava behaviour is a function
of dimension properties (ultrawarm). Forking fluid code per dimension
would be wrong; the `FluidParams` struct (step 1) plus a config flag
is sufficient until a real dimension system exists. The +4 amount
states are the only registry cost, append-only.

### B2. Fire and entity-status systems absent — shared, gating gaps 2/3/6

Ignition, burning, fire immunity, and fire damage are one system
consumed by lava, fire blocks, magma, campfires, enchantments
(Flame/Fire Aspect), and the Nether. Building lava-only burning
inside `zc-entities` would have to be torn out. Step 2/3 design it
once; lava just ignites. Player health living in the viewer example
(not `zc-sim`) is the same seam suffocation already crosses — lava
damage should follow that path now and move with health when the
composition root (`zc-game`) lands.

### B3. Item remainder + use-on-block absent — shared with buckets generally

Lava bucket needs three item-system features no current item uses:
remainder on consume, fluid-targeted use, and furnace fuel with
remainder return. All bucket variants and several crafting recipes
(bowls, bottles) share them. Design in the items/furnace wave; lava
bucket is a data row afterwards.

### B4. Fluid-replaceable set is schema data we don't store

`replaceable` today means "placement replaces it". MC fluids also
need "flow destroys it" per block (torch/plant/snow yes, slab/fence
no, waterlogged special). One more `BlockProps` flag (or a fluid
interaction class enum) in the Phase-0 schema style; audit existing
rows when adding. Without it step 1's flow-through cannot be exact.

### Non-blockers checked

Registry id space (+5 states worst case), lighting (emission 15 +
opacity 1 already exact), schedule queue (delay 30 is just a number;
fewer lava updates than today), contact engine (products correct,
only timing/geometry nuance), medium query shape (height function is
the only fix), terrain (source-only writing already), save palette
(new states encode in keys like leaves until save v2).

## 6. Open questions for owner

1. **Player lava damage now or with `zc-game`?** Recommendation: now,
   through the viewer's existing health/hurt-cooldown path (same as
   suffocation) — Survival lava swimming being safe is the single
   most visible lava wrongness. Numbers: 4 HP/10 ticks + 15 s burn.
2. **Fire gamerule default:** MC default is fire spread on (houses
   near lava burn). Keep MC default, or default off until players can
   fight fires (no water bucket yet either)? Recommendation: land
   ignition with the fire engine and MC default, but only after
   buckets exist so lava can be managed.
3. **Nether/ultrawarm timing:** parameterise now (step 1, cheap) and
   allocate the +4 amount states only when a dimension exists?
   Recommendation: yes — params now, states later.
4. **Swim feel:** port MC's per-tick drag model for fluids, or keep
   our SI constants calibrated to MC speeds? Recommendation:
   calibrate + exact tests; the drag model is entangled with MC's
   whole entity physics.
5. **Cauldron/basalt grouping:** one "lava family" wave (bucket +
   cauldron + dripstone + soul soil/blue ice/basalt) after furnace,
   or split by block-list order? Recommendation: one wave — the
   interactions are the point, and each block alone is inert.
6. **Animated lava texture:** atlas frame strips + shader time now,
   or static first frame until the render-polish wave?
   Recommendation: defer with water animation; heights/flow-UV first
   (they read as correctness, animation reads as polish).

## 7. Size estimate

Lava-local: step 0 XS (delay + height mapping + tests), step 1 M
(params + slope seeking + fluid-replaceable audit, shared with
water). Shared prerequisites: entity burning S–M (step 2), fire
engine M–L (step 3, program-wide), buckets/furnace/cauldron family
M–L (step 4, mostly other blocks' analyses), movement/current/render
polish M (step 5), generation M (step 6, terrain wave). Lava reaches
core parity (flow, timing, heights, damage, ignition) with steps
0+1+2+3; full parity (bucket economy, renewable drip, basalt,
ultrawarm, animated flow) rides the family/dimension waves. No `--`
until at least steps 0–3 land and the owner has swum in it.
