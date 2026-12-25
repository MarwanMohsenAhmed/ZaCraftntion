# water — deep analysis and exact-parity plan

Status: studied, core system implemented, parity incomplete. Java Edition
is the target unless stated. Sources: PrismarineJS minecraft-data 26.1
`blocks.json` (local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Water" / fluid mechanics (from memory, flagged `[verify]` where the exact
constant was not re-checked against a primary source this pass),
`docs/blocks/analysis/oak_leaves.md` §1.4/§5-B4 (waterlogging design), and
the current ZaCraftntion code cited inline.

## 0. Verdict in one paragraph

Water is the most complete block in the game today — source + 7 flowing
levels, 5-tick flow delay, decay 1/cell, down-first spread, infinite-source
rule, lava contact (cobble/obsidian/stone), replaceable placement, piston
pop, blast immunity, swim/drag/buoyancy for player and mobs, level-scaled
surface mesh, plains tint `#3F76E4` exact in shader. What is missing is
everything around the core: no slope-seeking spread (water spreads all
four ways instead of hunting the nearest drop within 4 blocks), no
falling state (a waterfall is just level 7, so it lands one level weak
and renders short), no current push on entities (flowing water is still
water you can swim in), no drowning, no bucket, no waterlogging system
(leaves states exist dormant), no wash-away of torches/wire/plants, no
flow texture/animation/corner-averaged surface, no biome tint or
underwater fog, and the consumers that make water matter — farmland
hydration, concrete powder, sponge, fire extinguishing — do not exist
yet because those blocks/systems do not. None of this needs an
architecture redesign; it needs one flow-algorithm correction, one
appended falling state (or eight), a flow-vector query in physics, and
the shared use-on-block/waterlogging systems already designed elsewhere.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:water`, **no item** (bucket is the item form) | Wiki |
| Hardness / blast resistance | 100 / 100 (not mineable, not targetable by hand) | data dump |
| Luminous | no (emission 0) | data |
| Light filtering | `filterLight = 1` — each water layer costs 1 light level, sky and block alike; deep water is dark by accumulation, not by a big per-block cost. **Not 3** in current JE data | data dump |
| Collision | none (`boundingBox: empty`); entities enter the cell | data |
| Replaceable | yes — placing a block into water replaces it; water flows into replaceable blocks and destroys them (1.3) | Wiki |
| Push reaction | DESTROY (piston pops it, no drop, not sticky-pulled) | Wiki |
| Map color | 12 WATER | Wiki |
| Sound | ambient water / splash / swim / bubble (entity-side) | Wiki |
| Renewable | yes (infinite-source rule, 1.3) | Wiki |
| Nether | cannot be placed; bucket empties as steam + hiss | Wiki |

### 1.2 Block states — 16 (`level` 0–15)

Data dump: state ids 86–101, one property `level` 0–15, default 86.

- `level=0`: **source**. Amount 8. Never decays, bucket-scoopable,
  spreads at full strength.
- `level=1..7`: **flowing**. Amount = 8 − level (7 down to 1). Height
  and spread strength fall with amount; level 7 is the last cell of a
  flat run (7 cells from a source on flat ground).
- `level=8..15`: **falling** variants (water with water above it, i.e. a
  waterfall column). `isFalling = level >= 8`; amount reads as 8 for
  spread/render purposes `[verify: exact amount encoding of 9–15 — the
  originating amount is preserved in the +8 offset but getAmount clamps
  falling to 8]`. A falling column does not spread horizontally
  mid-fall; where it lands on solid ground it spreads like a source
  (next cell level 1, full 7-cell reach).

Surface render height ≈ amount/9 of a block (source 8/9 ≈ 0.889)
`[verify]`, with per-corner heights averaged from neighbouring fluid
amounts so flowing surfaces slope instead of stepping. If the cell above
is the same fluid, height is full (1.0) and no top face shows.

### 1.3 Flow algorithm

- **Tick delay 5 ticks** (0.25 s) between flow steps. Neighbour change
  schedules the fluid cell; each step recomputes its own level from
  feeders, then spreads.
- **Down first**: if the cell below can accept water (air/replaceable,
  or same fluid weaker), water flows down and (unless the below cell is
  a source it rests on) does not spread horizontally that step.
- **Slope-seeking horizontal spread**: when spreading sideways, water
  searches up to **4 blocks** in each horizontal direction for a drop
  (a cell where water could flow down). It spreads only toward the
  direction(s) with the shortest path to a drop; if no drop is within
  range, it spreads all four ways. This is why water poured near a
  ledge runs to the ledge instead of pooling symmetrically, and it is
  observable in every farm/trench build.
- **Decay**: horizontal spread loses 1 amount per cell (level +1);
  amount 0 = dry. A flowing cell whose feeders vanish decays stepwise
  on successive 5-tick steps, it does not vanish instantly.
- **Infinite source**: a flowing cell with **≥2 horizontal source
  neighbours** and a solid block **or a water source** below becomes a
  source (gamerule `waterSourceConversion`, default true). This is the
  2×2 / 1×3 infinite pool. Diagonal sources do not count; support below
  must present a solid top face `[verify: bottom-slab/lantern-class
  partial blocks]`.
- **Wash-away**: flowing into a replaceable non-air block (torch,
  redstone dust, rails, plants, snow layer, fire, …) destroys it,
  dropping its item where the block drops one; fire is extinguished
  with no drop. Water does not flow into waterloggable blocks — it
  waterlogs them instead (1.7), and does not displace lava (contact
  rules instead: flowing lava + water → cobblestone in the lava cell,
  lava source + water → obsidian, lava flowing down into water → stone
  in the water cell).
- **Update order**: scheduled fluid ticks run in schedule order; the
  result is deterministic given the same edit sequence but not
  order-independent mid-flow (fronts meet asymmetrically). Parity =
  same delay + same spread rules, not identical front shapes under
  different edit orders.

### 1.4 Entities in water

- **Current push**: flowing water accelerates entities along the flow
  direction (gradient of amount, including the downward pull of a
  falling column). Strength ≈ 0.014 blocks/tick² added velocity for
  water `[verify constant]`; this is what carries items/mobs/boats in
  streams and item elevators. Source/still water has no current.
- **Buoyancy/swim**: entities float; holding jump swims up, sneak sinks.
  Player: wading is slow, sprint-swimming enters the swim pose
  (0.6-block height, fits 1-block gaps) at near-sprint speed; normal
  swim ≈ 2.2 b/s `[verify]`. Most mobs paddle to the surface; undead
  sink and walk the bottom; item entities and XP orbs float up to the
  surface. Falling into water negates fall damage (any depth ≥1 block
  of water at landing, roughly).
- **Drowning**: air supply 300 ticks (15 s) with eyes underwater, then
  2 damage (1 heart) per second until air or death `[verify exact
  first-damage offset]`. Refills fast at the surface. Respiration /
  turtle shell / conduit extend it. Zombies submerged 30 s convert to
  drowned; skeletons to strays `[verify]`.
- **Extinguish**: entering water clears entity fire ticks instantly;
  burning arrows/projectiles are doused. Blazes, endermen, snow
  golems take water damage (entity rules, not water's).
- **Mining underwater**: 5× slower unless Aqua Affinity; not standing
  on ground is another 5×. Movement drag applies to projectiles too
  (arrows slow and drop).
- **Bubble columns** (magma block below → downward drag, soul sand →
  upward) are a water-column state driven by the block below — future
  blocks, noted here because they modify the medium query.

### 1.5 Consumers (other blocks reading water)

- **Farmland hydration**: moisture 0–7; water (source, flowing, or
  waterlogged) within 4 blocks horizontally at farmland level or one
  above sets moisture 7; random-tick drying otherwise.
- **Concrete powder**: any adjacent water (incl. flowing/waterlogged)
  converts it to concrete immediately, also when falling into water.
- **Sponge**: placed dry sponge absorbs water (sources + flowing, and
  waterlogged contents `[verify]`) in a bounded flood-fill around it
  (≤65 blocks, ~7×7×7 reach `[verify]`) and becomes wet sponge;
  smelting/furnace or Nether dries it.
- **Bucket**: scoops **source only** (flowing cannot be scooped);
  placing creates a source, or waterlogs a waterloggable block;
  dispenser can scoop/place. Water bucket also places in the Nether →
  evaporates.
- **Ice**: source water with a cold biome and low light freezes to ice
  on random tick (top layer); ice melts near light. Cauldrons fill
  from rain/dripstone. Kelp/seagrass/coral grow in water; sugar cane
  needs adjacent water to plant/grow.
- **Explosion**: TNT (or creeper) exploding **in** water destroys no
  blocks (damage to entities reduced); water blocks themselves are
  blast-immune and absorb blast rays.
- **Redstone**: water is not a conductor; it washes away dust/torches
  (1.3) which is the interaction that matters.

### 1.6 Rendering

- Two animated textures: `water_still` (top/bottom, 32 frames) and
  `water_flow` (sides, 32 frames), greyscale, multiplied by **biome
  water tint** (plains `#3F76E4`, swamp `#617B64`, mangrove swamp and
  warm/lukewarm/cold oceans differ `[verify values]`), blended across
  biome borders. Side UVs rotate/scroll along the current direction
  with speed ∝ flow strength.
- Translucent; surface visible from above and below (backface drawn
  with the still texture); corner-averaged heights (1.2); faces between
  same fluid culled except the step face of the taller cell.
- **Underwater**: fog colour = biome water colour, short fog distance
  growing the longer you stay under (up to a cap), screen overlay tint,
  lightmap shifts blue. Particles: splash on entry, bubbles from
  drowning/entities, drips through ceilings under water.

### 1.7 Waterlogging

Hundreds of blocks (slabs, stairs, fences, leaves, …) carry a
`waterlogged` state containing a **source**. Rules (oak_leaves §1.4):
contained water hydrates farmland, converts concrete powder, is
bucket-removable, counts as water for swim/drown medium, and is left
behind as a source when the block is removed. Whether it spreads out
into neighbouring air depends on the block: most waterlogged blocks do
spread like a source; waterlogged leaves in JE notably do not. Placing
a waterloggable block into a source waterlogs it; bucketing water onto
it waterlogs instead of replacing.

## 2. ZaCraftntion today

| Aspect | State in code |
|---|---|
| Registry | 8 states: source id 12 `zc:water`, flowing levels 7..1 ids 25–31 (`builtin.rs:216,242-255`); internal scale is inverted vs MC (ours 8=source, 7..1 flowing; MC 0=source, 1..7 flowing, 8..15 falling). No falling state. Opacity 1 ✓ (= `filterLight 1`), emission 0, `RenderLayer::Fluid`, `BlockShape::Empty`, no collision, hardness 100 (`builtin.rs:625ff`, `water_flow` 937ff). Props arm (`builtin.rs:1234`): blast 100 ✓, push Destroy ✓, replaceable ✓, spawn_surface false ✓, drop none ✓ — but `map_color` never set (stays default 0, MC 12). |
| Flow engine | `zc-behavior/src/fluid.rs` `step_fluid`: recompute own level from horizontal feeders + above-column, contact solidification, down-first, horizontal spread suppressed while falling through. Delay `WATER_TICK_DELAY = 5` ✓ (`lib.rs:60`), decay 1 ✓ (`next_horizontal_level`), scheduled via `neighbor_changed` + outcome schedule requests, deterministic queue. |
| Infinite source | Implemented ✓: ≥2 horizontal sources + solid-or-source below (`fluid.rs:149ff`), config toggle `infinite_water` default true. Support test = `has_collision && render_layer != Fluid` — counts lanterns/torches-class colliders MC would not `[verify MC partial-block rule]`. |
| Spread direction | **All four horizontal directions always** (when not falling). No slope-seeking search. Water pools symmetrically and spills away from ledges — visibly non-MC in trenches/farms. |
| Falling | Column cells are level 7 (`WATER_FALLING_LEVEL = 7`, `lib.rs:111`). Landing spread = level 6, reach 6 — **one short** of MC's source-strength landing (level 1 in MC terms, reach 7). A cell under a source and a cell under a level-1 trickle are the same state. `compute_desired_level` returns `max(current, 7)` when any same fluid is above, ignoring horizontal feeders that could sustain more. |
| Wash-away | **Absent.** `try_flow_into_target` only enters air or upgrades weaker same-fluid; `try_flow_down` stops on any non-air non-fluid. Water will not wash a torch, wire, or plant — it dams against them. No drop channel in `BehaviorOutcome` for washed blocks (same missing channel as sapling pop, oak_sapling analysis). |
| Lava contact | ✓ exact three rules, both cells asserted in tests (wave 1). Opposite fluid is scheduled, never overwritten. |
| Medium/swim | `zc-physics/src/medium.rs`: point + AABB queries against level-scaled surface `14/16 · level/8`; waterlogged cells not counted (no system). Player (`zc-sim/src/movement.rs:180ff`): drag 4.0/s, gravity scale 0.25, swim thrust 14, max speed 2.2, jump = swim up, sneak = sink, ledge-exit boost. No sprint-swim pose/speed (sprint input ignored in fluid), no 0.6-height swim AABB. Mobs (`zc-entities/src/physics.rs:71ff`): buoyancy `swim_thrust − gravity·scale` net upward, shoreline exit boost, fall damage negated by fluid contact incl. swept check ✓. Items use the same integrator (float up). |
| Current push | **Absent everywhere.** No flow-vector query exists; player/mobs/items in a stream feel only drag. Item transport, mob grinders, boat streams cannot work. |
| Drowning | **Absent.** No air supply anywhere; viewer health (`viewer.rs:138ff`) is zombie/suffocation only. Player can sit on a lake bottom forever. No underwater mining penalty (mining is viewer hold-to-mine, medium-blind). Player fall damage itself does not exist yet, so water negation is moot for the player. |
| Extinguish/fire | No fire system, no burning entities (lava damage is per-tick contact). Nothing to extinguish yet — hook belongs to the fire wave. |
| Bucket/items | No bucket item; water has no item row. Creative hotbar contains placeable source water (`zc-sim/src/player.rs:16`) — convenient, non-MC (MC creative also cannot place water directly). Survival has **no way to obtain or move water** at all: no scoop, no place. |
| Waterlogging | States exist on oak leaves (28-state family, dormant false); no contained-water semantics anywhere: fluid engine, medium query, meshing, bucket, removal leftover all unimplemented (oak_leaves §5-B4 design stands). |
| Consumers | Farmland, concrete powder, sponge, ice, cauldron, bubble column, kelp/cane: blocks do not exist. No `is_water_near` hydration helper. TNT: fluids survive and "shield nothing" (`tnt.rs:88ff`) — a TNT primed underwater still destroys surrounding blocks, MC destroys none. Piston: fluid popped to air, no drop ✓ (`piston.rs:62ff`). |
| Meshing/render | Tile 14, one texture all faces, first animation frame only (`pack.toml:7,31`); flat top at `14/16·level/8` (source 0.875 vs MC ≈0.889 — close), full height when same fluid above ✓, step-face culling between levels ✓ (`mesher.rs:372ff`). No corner averaging (stepped surface), no flow texture/UV direction, no animation. Tint channel Water on all 8 states (`tiles.rs:319`), shader plains `#3F76E4` exact (`shader.wgsl:77`), greyscale Faithful tile with tint enabled ✓. No biome tint (shared B5), no underwater fog/overlay, no splash/bubble particles. |
| Lighting | Opacity 1 → cost 1/layer via transfer `max(1, opacity)` ✓ matches `filterLight 1`. Sky 15 straight down stays 15 only through opacity-0 cells, so ocean depth darkens correctly. |
| Terrain | Sea level 63, source fill below sea over sand/gravel (`zc-terrain` config/features); no rivers, lakes above sea level, aquifers, or waterfalls in generation; generated water is all source, settles trivially. |
| Raycast/targeting | Fluids traversed, not targeted (`zc-physics/src/raycast.rs:144`) ✓ MC-like for breaking; but bucket targeting (source/waterlogged) will need a fluid-aware ray mode. Placement into water: replaceable ✓ (`zc-sim/src/interaction.rs:155ff`); placing waterloggable-into-source does not waterlog (no system). |

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = wrong in
specific systems, L = metadata/future systems.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Slope-seeking spread | hunt drop ≤4 blocks, spread only toward it | spreads all 4 ways | **H** |
| 2 | Current push | stream carries entities/items | no current at all | **H** |
| 3 | Falling state | level 8–15, lands at source strength, reach 7 | level 7, lands weak, reach 6 | **H** |
| 4 | Drowning | 300-tick air, then 1 heart/s | infinite breath | **H** (survival) |
| 5 | Bucket | scoop source / place source / waterlog | no bucket; survival cannot move water | **H** (survival) |
| 6 | Wash-away | flow destroys torch/wire/plants/fire, drops items | dams against them | **H** |
| 7 | Waterlogging system | contained source semantics (1.7) | dormant leaf states only | M (blocks slab/stair waves) |
| 8 | Sprint-swim | pose + near-sprint speed + 1-block gaps | one swim speed 2.2, standing AABB | M |
| 9 | Surface rendering | corner-averaged slope, flow texture + direction UV, 32-frame animation | flat stepped top, one static tile all faces | M |
| 10 | Biome tint + underwater fog | per-biome colour, fog/overlay | plains colour everywhere, clear underwater | M |
| 11 | TNT in water | no block destruction | destroys around the water | M |
| 12 | Infinite-source support | solid top face or source `[verify partials]` | any colliding non-fluid (lantern counts) | L |
| 13 | Map color | 12 | 0 (unset) | L |
| 14 | Consumers | farmland hydration, concrete powder, sponge, ice, cauldron | blocks absent; no hydration helper | M (with those waves) |
| 15 | Extinguish | fire/entities doused | no fire system to douse | L (fire wave) |
| 16 | Underwater mining | 5× slower (+5× ungrounded) | medium-blind | L |
| 17 | Bubble columns, kelp/cane, boats, fishing | medium modifiers/consumers | absent | L (future blocks) |
| 18 | Creative water placement | no water item even in creative | hotbar places source directly | L (owner choice) |
| 19 | Flow delay/decay/down-first/infinite/contact/replaceable/piston/blast/opacity/tint colour | as spec | ✓ exact | — |

## 4. Parity plan

Dependency order. Steps 1–3 are water-specific and small; 4–6 ride
shared systems already designed (use-on-block, waterlogging B4,
per-biome tint B5, animated tiles).

### Step 1 — flow algorithm parity (`zc-behavior/src/fluid.rs`)

- **Slope-seeking**: before horizontal spread, for each direction run
  the MC search: walk up to 4 cells (through air/replaceable/same-fluid
  weaker cells at decreasing amount) looking for a cell that can flow
  down; record distance-to-drop per direction; spread only into
  directions tied for shortest, all four if none found. Pure function
  of world+registry, unit-testable without the engine. Keep the
  existing down-first and falling-suppression rules.
- **Falling state**: append **one** state `zc:water_falling` (claim no
  id here; parent serialises) rather than MC's eight 8–15 variants —
  amount of a falling column is unobservable except render height
  (full) and landing spread (source strength), both constants. If a
  future observer/datapack surface needs level 9–15 fidelity, split
  then; saves store keys, so `zc:water_falling` migrates cleanly.
  `fluid_level` returns 8 (source amount) for it, `is_falling` helper
  added; `try_flow_down` writes falling, landing spread uses
  `next_horizontal_level(8) = 7` in our scale (full reach ✓);
  `compute_desired_level` with same fluid above → falling, but still
  take `max` with horizontal feed so a source-fed cell under a trickle
  is not demoted. Meshing/medium surface height for falling = 1.0 when
  same fluid above, else source height. Lava gets the same treatment
  in its own analysis (its falling level 3 has the identical off-by-one).
- **Wash-away**: flow targets that are replaceable non-air (schema
  `replaceable` + a `washed_away` distinction — wire/torch/plants yes,
  water itself no) are replaced by the incoming fluid and emit a drop
  outcome. This needs the missing **drop channel in
  `BehaviorOutcome`** (shared with sapling pop / leaf decay): outcome
  carries `Vec<(BlockPos, item_key, count)>`-equivalent for the
  composition root to spawn as item drops; until it lands, wash-away
  deletes silently (still better than damming). Fire, when it exists,
  is washed with no drop + extinguish sound hook.
- **Infinite support predicate**: replace `has_collision` test with a
  solid-top-face predicate from the Phase 0 support schema (full cube
  or top slab class); source below still counts.
- Data fix: `map_color = 12` in the water props arm.

### Step 2 — current push (`zc-physics` query, `zc-sim` + `zc-entities` consume)

Add `flow_vector(world, registry, pos) -> Vec3` in `zc-physics`
(registry+world deps only): from amount gradient over horizontal
neighbours (source/falling = 8, flowing = level, waterlogged = 8 once
step 5 lands, non-fluid = ignore), normalised-ish MC-style vector,
plus downward component in falling columns. Player movement and entity
integrator add `flow · push_strength · dt` before drag, with the MC
constant `[verify 0.014/tick]` converted to per-second and asserted in
a test (item in a 7-long stream reaches the end; item in still source
pool does not drift; falling column pulls a swimming player down
against swim thrust or not — match MC outcome, assert whichever).
Boats/fishing later consume the same query.

### Step 3 — drowning + swim parity (`zc-sim`, viewer health)

- Air supply on `PlayerState`: 300 ticks, −1/tick when eye medium is
  water, refill +[verify rate] at surface; at ≤0, 2 damage/second via
  the existing viewer health path (move health/air ownership into sim
  if the composition root is ready — otherwise viewer mirrors the
  counter exactly like suffocation does today). Creative/fly: no drain.
  HUD bubbles are UI-redesign scope; expose the value now.
- Sprint-swim: sprint+forward in water → speed ≈ sprint `[verify]`,
  AABB height 0.6 while swimming (physics shape swap + headroom check
  to stand back up), eye height follows. This touches collision
  shape plumbing — schedule with the connection-shape geometry work if
  it conflicts, drowning does not wait for it.
- Underwater mining penalty: viewer hold-to-mine multiplies ticks ×5
  when eye in water (×25 ungrounded) until enchantments exist.
- Mob drowning/conversion: zombie→drowned timer in `zc-entities` when
  those mobs matter; most-mobs-float already works via buoyancy.

### Step 4 — bucket (`zc-items` + use-on-block)

Bucket item (stack 16), water bucket (stack 1). Use system: raycast
mode that targets fluid sources and waterlogged blocks (physics ray
gains a `target_fluids` flag); scoop source → air + water bucket
(flowing refused), place → source in targeted replaceable cell or
waterlog a waterloggable target, neighbour-change scheduling as with
any edit. Dispenser behaviour deferred to dispenser wave. Decide the
creative-hotbar water block's fate then (recommendation §6).

### Step 5 — waterlogging system (shared, oak_leaves B4)

Contained-source semantics once: fluid engine treats waterlogged
states as source for hydration/concrete/bucket/current, spread-out
per family flag (leaves false, slabs/stairs true `[verify per family]`),
removal leaves source, medium query counts the cell as water, meshing
draws inner water surface where visible. Water's own code changes are
limited to reading `waterlogged_source(state)` alongside `fluid_kind`.
Must land before slab/stairs/fence family waves allocate states.

### Step 6 — rendering (`zc-meshing`, `zc-render`)

- Corner-averaged surface heights from neighbour amounts (mesher
  already reads neighbour levels for step faces; extend to corner
  samples), falling column sides full height.
- `water_flow` tile for sides + UV rotation/scroll from the same
  flow-vector math as step 2 (meshing-side copy, registry+world only);
  still tile top/bottom.
- Animated tiles: atlas gains frame strips (32 frames still/flow) —
  shared with lava/lantern/fire; until then first frame stays.
- Per-biome tint + underwater fog/overlay ride the B5 biome-colour
  provider; interim plains colour is already exact.
- Splash/bubble particles ride the particle system when it exists.

### Step 7 — consumers as their blocks land

Hydration helper `water_within(world, pos, radius=4, dy 0..=1)` in
`zc-behavior` for farmland; concrete-powder conversion check on
neighbour change + falling landing; sponge absorb flood-fill (bounded,
deterministic order) in behavior; ice random-tick freeze with biome
temperature; TNT explosion checks `fluid_kind` at the TNT cell (and
blast-ray absorption if/when falloff lands) → no block destruction.
Each is small once steps 1/5 exist; none should be hacked into
`fluid.rs` as special cases — they are neighbour-change consumers.

### Tests (exact assertions)

Flow: source on flat spreads level 7..1 over exactly 7 cells in
35 ticks, 8th cell dry; poured 2 from a ledge spreads only toward the
ledge (cells away from ledge stay dry at every tick); no-drop-in-4
spreads 4 ways; waterfall 10 high lands and spreads full 7; removing
the source decays the run stepwise 5 ticks/level, no instant vanish;
2×2 pool refills a scooped corner to source in one fluid tick, 2
sources over air do not; torch/wire in the path washed away with drop
outcome, stone dams; infinite support over lantern does not convert,
over top slab does `[per verified MC rule]`. Current: item entity in
level-7→1 stream accelerates downstream and exits the end; still pool
zero drift over 200 ticks; player swimming upstream against level-7
current makes MC-matching progress (assert sign + bounds). Drowning:
eye under 300 ticks no damage, tick 320 first 2 damage `[per verified
offset]`, surfacing refills and stops damage, creative never drains.
Bucket: scoop source only, flowing refused, place creates source that
flows after 5 ticks, waterlog target instead of replace. Render:
corner heights for a level-7-next-to-level-1 step match averaged
amounts; falling side quad full height; tint channel on falling state.
Save/replay: falling + flowing + source mix round-trips by key.

## 5. Architecture blockers

### B1. Falling-state encoding — small decision, recommendation: one appended state

MC spends 8 ids (level 8–15) encoding falling + originating amount;
only falling-ness is observable in normal play. One `zc:water_falling`
state (plus lava twin) keeps the append-only id space and key-save
format intact. Cost: `/setblock` level fidelity and any future
datapack/observer surface see a coarser model — acceptable, and
splittable later because saves store keys. The inverted internal
level scale (ours 8=source) is entrenched in tests/meshing/medium;
do not flip it to MC numbering for cosmetic parity — document the
mapping at `fluid_level` instead.

### B2. Drop channel in `BehaviorOutcome` — shared, already identified

Wash-away drops, sapling pop, leaf-decay loot, piston-destroy drops
all need behavior → composition-root item-drop outcomes. Design once
(pos + item key + count, deterministic order), water consumes it.
Without it wash-away silently deletes torches — ship wash-away anyway
(damming is worse), drops follow.

### B3. Player health/air ownership — viewer vs sim

Health lives in the viewer example; drowning, suffocation, zombie
damage all poke it. Air supply in `PlayerState` (sim) with damage
emitted as an outcome is the clean split and survives the `zc-game`
composition root; mirroring suffocation's viewer-side hack is faster
but adds a third viewer-owned survival rule. Recommendation: sim owns
air + emits damage events, viewer applies to health until health moves.

### B4. Waterlogging + biome tint + animated atlas — shared systems

All three are designed elsewhere (oak_leaves B4/B5, pack first-frame
note) and gate only steps 5–6. Water core parity (steps 1–4) does not
wait for them. Animated tiles are the one with atlas-layout
consequences (frame strips vs tile-per-frame) — decide with lava/fire
in the same wave, atlas is already at 62/64 tiles.

### Non-blockers checked

Schedule queue capacity/dedup for slope-search (read-only, no extra
schedules), determinism (search is pure world read; spread order
unchanged), lighting (opacity already exact), physics deps
(flow-vector is registry+world, fits `zc-physics`), save format
(new key only), id space (1–2 appended states), terrain (source fill
unaffected), Vega cost (slope search ≤4×4 cell reads per fluid tick,
fluid ticks are sparse vs meshing).

## 6. Open questions for owner

1. **Creative hotbar water**: keep placeable source water in creative
   (convenient, non-MC) once buckets exist, or remove for parity?
   Recommendation: keep until bucket + waterlogging land, then remove
   — survival parity is unaffected either way.
2. **Falling states**: one `zc:water_falling` (recommended) or eight
   MC-exact level 8–15 states? Same question for lava.
3. **Drowning before HUD**: ship air/damage with no bubble HUD until
   UI redesign (recommended — survival correctness first), or wait?
4. **Current strength feel**: MC constant `[verify]` vs tuned for our
   drag model — assert MC outcome in tests and tune the constant to
   match observed stream speed, or take the constant literally?
5. **Slope-seeking exactness**: full MC search (recommended, it is
   ~40 lines pure) vs cheaper "prefer downhill neighbour" heuristic
   that differs in trench corners?

## 7. Size estimate

Water-specific: step 1 S–M (slope search + falling state + wash-away
+ tests), step 2 S (flow query + two integrators), step 3 S (air) +
M (sprint-swim AABB), step 4 S–M (bucket on use-system), step 6 M
(corner heights + flow UV; animation/biome-tint shared L). Shared
prerequisites: drop channel S, use-on-block S–M, waterlogging M–L,
biome tint L, animated atlas M. Core parity (steps 1–4, gaps 1–6, 11,
13) ≈ 2–3 days; full parity rides waterlogging/tint/animation and the
consumer blocks' own waves. Lava inherits step 1's falling/wash-away
machinery as data (decay 2, delay 30 `[verify overworld]`, no infinite
source, no waterlogging).
