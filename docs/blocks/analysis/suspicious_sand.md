# suspicious_sand — deep analysis and exact-parity plan

Status: studied, not implemented. Java Edition target. Sources:
PrismarineJS minecraft-data 26.1 `blocks.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Suspicious Sand"
(accessed 2026-12-25), sibling analyses `sand.md` §1.1/§1.2 and
`gravel.md` §1.6 (suspicious gravel shares this whole system), current
code cited inline. No ids claimed; allocation counts only.

## 0. Verdict in one paragraph

The block row is trivial (4 `dusted` states, 0.25/0.25, shovel, opaque
cube, Faithful tiles `suspicious_sand_0..3` present in f32+f64) but
suspicious sand is not a block, it is the visible tip of **archaeology**:
a brush item with a 96-tick hold interaction, a block entity storing a
loot table + seed per naturally generated block, three structure loot
tables whose items mostly do not exist yet (pottery sherds, sniffer egg,
suspicious stew…), and structure generation (desert pyramid buried room,
desert well, warm ocean ruins) in a project with no `zc-structures`
crate and no block-entity storage anywhere. Its fragility rules are the
exact inverse of sand's and collide head-on with three current
shortcuts: falling scheduling is an id pair (`is_falling_block` =
sand/gravel only), `FallingLanded` re-places any falling state (MC:
suspicious blocks **always break, no drop, after any fall**), and the
viewer's `FallingBroke` handler drops `item_by_key(def.key)` — which
would hand the player the creative-only item. Recommendation: land the
row + fragility rules with suspicious_gravel as one brushable-family
wave, but `--` waits for brush + block entity + at least one structure;
shipping the cube alone creates a decorative sand that lies about loot.
Note the task brief's "trail ruins" is suspicious **gravel**, never sand.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:suspicious_sand`, block + item, stack 64 | Wiki |
| Hardness / blast | **0.25 / 0.25** (half of sand's 0.5) | data + Wiki |
| Tool | shovel fastest (`mineable/shovel`); **no tool required and no tool helps** — drops nothing however broken, Silk Touch included | data `drops: []`, Wiki |
| Breaking time | hand 0.4 s, wooden shovel 0.2, stone/copper/iron 0.1, diamond/netherite/gold 0.05 (instant-mineable) | Wiki |
| Drops | **nothing, ever, by mining/explosion/piston/fall** (one JE quirk, §1.3) | Wiki |
| Opacity | opaque, `filterLight` 15, emission 0 | data |
| Shape / collision | full cube | data `boundingBox: block` |
| Flammable | no, does not catch from lava | Wiki |
| Map color | 2 SAND (`#F7E9A3`, same as sand) | Wiki |
| Note-block instrument | snare drum (as sand) | Wiki |
| Sound | own group `block.suspicious_sand.*` (break/place pitch 0.8) | Wiki |
| Push reaction | **DESTROY**: piston push breaks it (no drop), sticky piston cannot pull it, slime/honey do not drag it | Wiki |
| Renewable | no. Survival-obtainable as an item only via the >600-tick fall quirk (§1.3); otherwise Creative inventory / pick-block / commands | Wiki |
| Tags | `mineable/shovel`, `sand` (cactus/turtle-egg/bamboo/sugar-cane support; turtle eggs hatch only on sand/red sand/suspicious sand) [verify full tag list] | Wiki, sand.md |

### 1.2 States — `dusted` 0–3

4 states (data ids 119–122, default `dusted=0`). `dusted` is purely the
brushing-progress visual: texture `suspicious_sand_<dusted>.png` on all
faces, cracks deepening per stage. It is **not** placement data —
players place `dusted=0`, worldgen places `dusted=0`, and the only
writer is the brush interaction (§1.4) plus its decay back to 0. No
waterlogging, no axis. The loot is **not** in the state: it lives in a
block entity (§1.5), which is why two visually identical `dusted=0`
blocks differ (natural = loot, player-placed = empty).

### 1.3 Fragility — gravity and piston (inverse of sand)

- Gravity-affected like sand (unsupported → falling-block entity,
  same 0.04/0.98 physics), **but it always breaks with no drop after
  falling any distance**, even landing cleanly on a full cube. Loot is
  destroyed. This is the anti-griefing core of archaeology: you cannot
  relocate a loot block.
- JE quirk: if the falling entity falls **>600 ticks (30 s)** — upward
  bubble column, stacked cobwebs — it drops as a suspicious sand
  **item** (loot not retained). This is the only survival source of
  the item. Gravel.md already recommends not replicating until
  archaeology exists; same here, flag as deliberate deviation if skipped.
- Piston: push destroys (no drop, does not count toward the 12-block
  push limit as a movable — DESTROY class), sticky pull does nothing.
- Explosion: destroyed, drops nothing (blast 0.25, so effectively
  always destroyed in radius).
- Mining any tool/Silk Touch/Fortune: nothing. The block item in
  Creative places an **empty** block: brushing it yields nothing and
  still converts it to sand.

### 1.4 Brushing (the brush item interaction)

- Brush: crafted feather + copper ingot + stick (vertical), durability
  **64** (JE), 1 durability per completed suspicious block. Also
  brushes armadillos for scutes (16 durability) — mob system, out of
  scope here. No brush, copper, or feather exists in `zc-items` today.
- Hold use on the block: **96 ticks (4.8 s)** total, `dusted` advances
  at cumulative **6 / 26 / 56 / 96** ticks (stage lengths 6+20+30+40).
  The buried item visually emerges from the face first brushed
  (rendering: item model sliding out of that face — needs the block
  entity's loot + hit face; cosmetic but very visible).
- At 96: item extracted (drops as item entity at the block), block
  **converts to regular `sand`** (dusted state gone), brush −1 durability.
- Interrupt: block holds its stage a few seconds, then `dusted`
  decays one stage at a time back to 0; loot is **not** lost and
  brushing can resume. Exact hold/decay tick counts [verify against
  BrushableBlockEntity behaviour — Wiki says only "a few seconds…
  gradually"].
- Brushing an empty (player-placed) block: same 96 ticks, same
  conversion to sand, no item. Brushing requires staying in reach /
  line-of-sight on the same block [verify exact cancel conditions:
  moving out of reach, looking away, switching item].

### 1.5 Loot — block entity + structure tables

Naturally generated suspicious sand carries a **brushable block
entity**: loot table id + loot seed, rolled when brushing completes
(item determined then, emerging visual uses it during stages).
Player-placed blocks have an empty block entity. Exactly **1 item
stack** per block, from the generating structure's table:

**Desert pyramid** (`brushable-desert-temple`, total weight 8, all ×1):
archer sherd, miner sherd, prize sherd, skull sherd, emerald,
gunpowder, TNT, diamond — each weight 1 (12.5%).

**Desert well** (`brushable-desert-well`, total weight 8): arms-up
sherd ×2, brewer sherd ×2, brick, emerald, stick, suspicious stew —
25%/25%/12.5%×4.

**Warm ocean ruins** (`brushable-warm-ocean-ruins`, total weight 15):
coal, emerald, wheat, wooden hoe, gold nugget — weight 2 each
(13.3%); angler sherd, shelter sherd, snort sherd, sniffer egg,
iron axe — weight 1 each (6.7%).

Of these 19 distinct items, ZaCraftntion has: stick, TNT block,
wooden hoe, iron axe (verify iron tier exists), coal [verify]. Missing:
7 pottery sherds, emerald, gunpowder, diamond, brick, suspicious stew,
wheat, gold nugget, sniffer egg. Loot tables must be data referencing
item keys, so missing items degrade to empty rolls until their waves —
but silently empty archaeology is worse than deferred archaeology
(owner question 2).

### 1.6 Generation

- **Desert pyramid**: buried side room (5×5) under the pyramid,
  collapsed staircase; 6–8 of its sand blocks are suspicious
  [verify exact count/placement rule]. Pyramid itself (sandstone
  structure, TNT trap chamber, chests) does not exist here.
- **Desert well**: small sandstone well in desert; suspicious sand in
  two layers beneath the water source [verify count]. Smallest
  structure of the three — the natural first archaeology site.
- **Warm ocean ruins**: sandstone ruins in warm/lukewarm ocean;
  suspicious sand scattered in/around the ruin floor. Needs ocean
  biome variants (warm vs cold decides sand vs gravel) — terrain has
  one Ocean biome today.
- **Trail ruins / cold ocean ruins**: suspicious **gravel**, not sand
  (sibling block, same system).
- Worldgen-placed suspicious sand must not fall during generation
  (supported by structure floors) and its block entity (table+seed)
  must persist in save format; seed derived deterministically from
  world seed + position for replay/save stability.

## 2. ZaCraftntion today

| Aspect | State in code |
|---|---|
| Registry | Absent. No state, no item, no tile. Registry 186 states / 67 tiles at time of writing (parent wave in flight — counts move). |
| Falling scheduling | `is_falling_block` (`zc-behavior/src/lib.rs:297`) is a hard-coded sand/gravel id pair used at the neighbour-wake sites (:373, :396, :480); only one site (:588) reads `props.gravity`. A new gravity row would sit floating when its support is removed — the exact caveat recorded in the wave reports. |
| Falling landing | `zc-entities` emits `FallingLanded` (replaceable cell) / `FallingBroke` (torch/bottom-slab). Viewer `FallingLanded` re-places the state verbatim (`viewer.rs:768`) — MC suspicious sand must break even on a clean landing. Viewer `FallingBroke` drops `item_by_key(def.key)` (`viewer.rs:781`) — with a creative item row present this would drop the unobtainable item. Both are live traps the moment the row lands naively (e.g. via the cube-adding helper, which also defaults self-drop). |
| Piston | Ready: `PushReaction::Destroy` → `Poppable` (`piston.rs:98`), destroyed to air, not sticky-pulled, no drop emitted. Setting `push = Destroy` is exact MC behaviour for free. |
| Drops/loot | `resolve_loot` (`zc-items`) falls back to `props.drop`; `drop: None` gives the correct nothing-forever mining rule with zero new code — provided nobody "fixes" it to self-drop. No weighted-table loot representation exists (gravel/leaves are hard-coded match arms). |
| Brush / use-on-block | No brush item, no copper ingot, no feather. Only use-interaction precedent is axe-strip, a viewer-side intercept (`viewer.rs:620`) — instant, no hold duration, no progress state, no cancel semantics. Brushing is a 96-tick held interaction: new sim-level system. |
| Block entities | **None anywhere**: no per-cell side data in world storage (`Box<[u16;4096]>` sections), no save section for them, no behaviour outcome carrying loot. This is the deepest gap — archaeology loot, and later chests/furnaces/signs, all need this layer. |
| Structures/terrain | No `zc-structures`; terrain biomes Ocean/Plains/Forest/Desert/RockyHills, desert surface is plain sand (`zc-terrain/src/lib.rs:858`), no wells/pyramids/ruins, no warm/cold ocean split. No natural source can exist today. |
| Textures | Faithful `suspicious_sand_0..3.png` verified present in both `~/workspace/faithful-ref/f32` and `f64`. 4 tiles needed (one per dusted stage, all faces). |
| Creative inventory | Items-not-states filter exists; dusted 1–3 must be hidden, dusted=0 shown once (same pattern as snowy grass/podzol_snowy). |

## 3. Gap table

Severity: H = visible wrong behaviour / missing core, M = wrong in a
specific system, L = metadata/future.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Block row (4 dusted states, 0.25/0.25, shovel, opaque) | exists | absent | H |
| 2 | Brush interaction (96-tick hold, stages 6/26/56/96, convert to sand, −1 durability) | core mechanic | no brush item, no held-use system | **H** |
| 3 | Block-entity loot (table+seed, natural vs placed) | per-block | no block entities at all | **H** |
| 4 | Structure generation (pyramid room, well, warm ruins) | 3 sites | no structures crate | **H** |
| 5 | Fall = always break, no drop, loot lost | any fall | `FallingLanded` would re-place it; scheduling id-pair wouldn't even wake it | **H** (trap) |
| 6 | FallingBroke item drop | never | viewer drops `item_by_key(def.key)` → creative item leak | **H** (trap) |
| 7 | Mining/explosion drops | nothing, Silk Touch too | `drop: None` gives this free **if** row is hand-written, not helper-generated | M (trap) |
| 8 | Piston DESTROY, no sticky pull | yes | `PushReaction::Destroy` already exact | — (data only) |
| 9 | Loot tables (3, weighted, 19 items) | data | no weighted loot; ~14 items missing | H |
| 10 | Emerging-item render during brushing | item slides from brushed face | no such render path | M |
| 11 | Interrupt decay of dusted | holds, then stage-by-stage to 0 | no system; exact ticks [verify] | M |
| 12 | >600-tick fall drops item (JE quirk) | only survival source | falling entity has no age-based drop rule | L (deliberate-skip candidate) |
| 13 | Map color 2, snare instrument, own sound group | metadata | map color field exists; sound group variant needed [verify SoundGroup has Sand only] | L |
| 14 | `sand` tag support (cactus/turtle egg hatch) | member | no tag system; consumers absent | L |
| 15 | Creative item (dusted=0 only, empty loot) | yes | needs item row + inventory filter | M |

## 4. Parity plan (dependency order)

Allocation for the row itself: **4 state ids, 4 tile ids, 1 item id**
(creative/placed-empty). Brush item +1 item id when it lands.
Suspicious gravel should land in the same wave (identical system,
+4/+4/+1) — building archaeology for one of the pair is waste.

### Step 1 — row + fragility (data + two trap fixes, no archaeology yet)

Registry: 4 states `zc:suspicious_sand` (dusted=0) +
`zc:suspicious_sand/d1..d3` encoded keys (leaves precedent) until save
v2 key+props; hardness 0.25, shovel, opaque full cube. Props:
blast 0.25, map 2, sound Sand (own group later), `gravity = true`,
`push = Destroy`, `drop = None` **explicitly** (comment why: helper
defaults would self-drop), spawn_surface true [verify], sight_opaque
true. Meshing: tile per dusted stage, all faces, Faithful 32/64 ×4.
Item row (block item, dusted=0), creative filter hides d1–d3.

Trap fixes, in the same commit, because the row activates them:
(a) falling wake sites read `props.gravity` via registry instead of
the `is_falling_block` id pair (delete the pair; sand/gravel rows
already carry the flag) — this also unblocks concrete powder/anvil;
(b) falling landing policy becomes per-family data: entities/behaviour
need a "breaks on any landing, drops nothing" outcome for brushable
states — cleanest is a props flag (e.g. `fall_breaks: bool`) read by
the composition root when handling `FallingLanded`/`FallingBroke`:
brushable → air + no item, always; (c) `FallingBroke` item spawn
gated on `props.drop.is_some()` (or the same flag) so no-drop blocks
can never leak their creative item — audit gravel (drop=self, still
correct, no flint roll) and sand under the new gate.

After step 1 the block is honest but inert: placeable in creative,
fragile exactly like MC, brushable by nothing, lootless. That is a
safe parking state, **not** `--`.

### Step 2 — block-entity layer (shared architecture, the real work)

Per-cell side data keyed by position: world storage gains a sparse
map (only cells that need it), save format gains a block-entity
section (key + payload, CRC'd like other sections), behaviour/sim get
read/write access, removal of the block clears its entity (mining,
piston pop, explosion, fall-break, brush-convert). First payload:
`Brushable { loot_table: &'static str / enum, seed: u64, item: Option<rolled> }`.
Design it generic (enum payload) — chests, furnaces, signs, spawners
are queued behind this same door. Determinism: seed stored, roll via
seeded RNG at brush completion; replay records the outcome as today.

### Step 3 — brush item + held-use interaction (sim)

Brush item (durability 64; recipe feather+copper+stick waits on those
items — creative/give first, recipe when copper/feather waves land).
Held-use system in `zc-sim`, generalising the axe-strip viewer
intercept: while use held + brush + target brushable + in reach,
advance progress; write `dusted` at 6/26/56; at 96 emit outcome
(convert to sand, spawn rolled item, damage brush). Cancel on
release/look-away/out-of-reach/item-switch [verify MC conditions];
on cancel start decay timer (hold then −1 stage per interval
[verify ticks]) driven by scheduled behaviour updates, not random
tick. Emerging-item render: viewer draws the rolled item model
offset from the brushed face by stage progress — needs block-entity
read + item render; placeholder box acceptable v1 if owner agrees,
but it is the signature visual of archaeology.

### Step 4 — loot tables as data (zc-items)

Weighted single-roll tables (the three above, verbatim weights) keyed
by table id; entries reference item keys and skip/empty-roll on
missing items **loudly in tests** (assert which entries are missing)
so archaeology never silently yields nothing. Sherds/sniffer
egg/stew/emerald/diamond/gunpowder/brick/wheat/gold-nugget items land
as material rows in this step even before their own systems (sherd →
decorated pot, sniffer egg → block/mob are later waves).

### Step 5 — first structure: desert well (zc-structures seed)

Smallest site, desert biome exists: sandstone well + water + 2 layers
suspicious sand beneath with `brushable-desert-well` entities,
deterministic placement from world seed, spacing/rarity [verify MC
well frequency — rare]. Then desert pyramid buried room (needs
pyramid structure proper — big), then warm ocean ruins (needs
warm-ocean biome split + ocean floor structures). Each structure is
its own analysis; suspicious sand only requires that generation
writes state + block entity atomically and supported (no fall).

### Tests (exact assertions)

Registry: 4 states round-trip dusted accessors, keys unique/save-safe,
props exact (0.25, Destroy, gravity, drop None). Mining: every tool +
hand → no drop; explosion → no drop. Piston: push destroys, no drop,
not counted movable; sticky retract leaves it. Falling: support
removed → entity → lands on stone → **air, no item** (the headline
test); lands on torch/slab → air, no item; sand/gravel landing
behaviour unchanged under the new policy gate (regression). Brush:
96 held ticks → sand + exactly 1 item from table (seeded, assert
which), brush durability −1; stage states at ticks 6/26/56; release
at stage 2 → decays to 0, loot intact, re-brush completes; placed
block brushes to sand with no item. Loot: weighted distribution
seeded-sampled per table; missing-item entries enumerated. Save:
block entity table+seed round-trips; mining the block clears it.
Generation (well): deterministic positions, suspicious sand supported
(no fall on load), entities present with well table.

## 5. Architecture blockers

### B1. Block entities do not exist (shared, gating)

One-state-per-cell is total today: storage, save, meshing, behaviour
outcomes. Archaeology loot is the first *required* per-cell payload
(leaves/grass encoded everything in state ids; loot table+seed cannot
— 3 tables × seed space). Sparse position-keyed map + save section +
clear-on-remove semantics must be designed once for brushable/chest/
furnace/sign/spawner. This, not the block row, is the wave.

### B2. Held-use interaction does not exist (shared)

All interactions are instant (place, strip, lever). Brushing needs
sustained-target progress with cancel conditions and stage writes —
the same shape as eating, bow draw, shield block. Build in sim as a
general held-use state machine; brush is first consumer. Viewer-side
intercept (strip precedent) would strand progress/cancel/replay.

### B3. Falling policy is hard-coded per outcome (small, step 1)

Id-pair scheduling + unconditional re-place + unconditional item drop
are three sand/gravel assumptions baked into behaviour/viewer. Props
flags (`gravity` already exists; add fall-break/no-drop policy) fix
all three and unblock concrete powder (falls, converts in water) and
anvil (falls, damages) later. Do not special-case suspicious keys in
the viewer.

### B4. Structures + biome variants (shared, gating `--`)

No structures crate, no warm ocean, desert has no features beyond
surface sand. Without a site, natural loot blocks cannot exist and
the block is creative-only — by the programme's own rule that is not
`--`, however exact the row. Desert well is the cheapest honest site.

### Non-blockers checked

Atlas (4 tiles; growth already landed/landing in wave 6 — verify
headroom at implementation), piston (Destroy exact today), mining
drop (None exact today), opacity/collision/lighting (plain opaque
cube), Faithful tiles (present both resolutions), u16 ids.

## 6. Open questions for owner

1. **Sequencing**: row+fragility now (step 1, inert but honest,
   suspicious gravel alongside) with archaeology as its own later
   wave — or hold both blocks until brush+block-entity+well can land
   together? Recommendation: step 1 now (trap fixes B3 are owed to
   every future gravity block anyway), archaeology wave scheduled
   explicitly, no `--` until a well can be brushed in survival.
2. **Loot items**: land sherds/egg/stew/etc. as inert material items
   with the tables (brushing yields real items whose systems come
   later), or trim tables to existing items (non-MC odds)?
   Recommendation: inert items, exact weights.
3. **>600-tick fall quirk**: replicate (only survival item source) or
   documented deviation? Recommendation: skip until cobweb/bubble
   column exist — unreachable without them anyway.
4. **Emerging-item render** in v1 of brushing, or placeholder until
   item-render work? It is the visible payoff of the 96 ticks.
5. **First structure**: desert well (small, desert exists) vs pyramid
   room (iconic, needs whole pyramid)? Recommendation: well.

## 7. Size estimate

Step 1 (both suspicious blocks): S — 8 rows, 8 tiles, 2 items, three
trap fixes + tests. Step 2 block entities: M–L shared. Step 3 brush +
held-use: M. Step 4 loot data + inert items: S–M. Step 5 well: M
(first-structure overhead). Full parity ≈ archaeology wave of its own;
the block row is the cheapest part of it.
