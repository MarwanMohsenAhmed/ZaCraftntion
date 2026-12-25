# oak_leaves — deep analysis and exact-parity plan

Status: studied, not implemented. Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 `blocks.json`/`tints.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Leaves" (accessed
2026-12-25), `docs/blocks/PHASE0-FOUNDATION.md`,
`docs/blocks/analysis/grass_block.md` (random-tick + tint design), and the
current ZaCraftntion code cited inline.

## 0. Verdict in one paragraph

The static row is nearly right (hardness 0.2, hoe, opacity 1, cutout,
full-cube collision, Faithful tile present) but the block is behaviourally
a painted cube: one state instead of 28, no decay, no distance propagation,
no persistent flag, no waterlogging, no drops, piston pushes it instead of
destroying it, and — a live visual bug — the Faithful tile is greyscale
(mean opaque RGB 143,143,143 at 32x) while both packs set
`oak_leaves = false` in `[tint]`, so the foliage tint the mesher requests
is disabled and leaves render grey. The fix is mostly shared systems
(random-tick dispatch from the grass plan, items/loot, Phase 0 schema,
waterlogging, per-biome tint) plus one contained behaviour module
(distance maintenance + decay in `zc-behavior`). State representation is
the one real design decision: 28 appended state ids is cheap and correct;
side data is not (section 5.1).

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:oak_leaves`, block + item, stack 64 | Wiki |
| Hardness | 0.2 | data + Wiki |
| Blast resistance | 0.2 | data (`resistance`) + Wiki |
| Luminous | no (emission 0) | data |
| Light filtering | `filterLight = 1`; "partial (diffuses sky light)" — each leaf layer costs 1 sky-light level, so canopy shade deepens per layer | data + Wiki |
| Collision / shape | full cube, solid to entities despite visual holes; does not block chest opening (non-solid for that interaction) | data `boundingBox: block`, Wiki |
| Waterloggable | yes, despite being a full cube | data states + Wiki |
| Flammable | ignite odds 30, burn odds 60; catches fire from lava | Wiki infobox (30) + Fire table (30/60) |
| Map color | 7 PLANT | Wiki |
| Note-block instrument | default (harp) | Wiki |
| Friction | default 0.6 (not an ice-family block) | Phase 0 default |
| Push reaction | DESTROY: destroyed when pushed by a piston; does not stick to sticky pistons, slime or honey | Wiki "Piston interactivity" |
| Compost | 30% chance to raise compost level by 1 (stack of 64 ≈ 3.05 bone meal) | Wiki |
| Tags | `leaves`, `mineable/hoe`, `lava_pool_stone_cannot_replace` | Wiki data values |
| Renewable | yes (trees) | Wiki |

There is **no snowy state** on leaves (unlike grass_block). Snow can rest
on top as a separate snow layer; the leaf texture/tint does not change.
Falling-leaf particles occasionally spawn under leaves (cosmetic, JE).

### 1.2 Block states — 28

`distance` 1–7 × `persistent` bool × `waterlogged` bool = 7·2·2 = **28
states** (data: state ids 252–279 in 26.1, default state 279 =
`distance=7, persistent=false, waterlogged=false`).

- `distance`: taxicab (Manhattan, face-adjacency only — "can cross
  corners" means the path may turn, not diagonal adjacency) distance to
  the nearest log/wood block, where a log itself counts as 0, so a leaf
  touching a log has `distance=1`. Capped at 7, where 7 means "no log
  within 6 leaf-steps". The support set is the
  `prevents_nearby_leaf_decay` block tag (logs and wood, stripped or not;
  bamboo does **not** count).
- `persistent`: true when placed by a player (item placement). Worldgen
  and sapling-grown leaves are `persistent=false`. Persistent leaves
  never decay but their `distance` still updates.
- `waterlogged`: contains a water source inside the leaf cube (1.3).

Distance is **derived, continuously maintained state**, not placement
data: when a neighbour changes, the leaf schedules an update 1 game tick
later and recomputes `distance = min(7, 1 + min over 6 neighbours of
(0 if neighbour prevents decay, neighbour.distance if neighbour is
leaves, 7 otherwise))`. The change then propagates one leaf-step per tick
— observable, and exploited as "leafstone" (observers detect the state
change). Any parity implementation must reproduce the 1-tick-per-step
propagation, not instant BFS, or observer timing and decay onset differ.

### 1.3 Decay (random tick)

On a random tick, a leaf with `distance=7` **and** `persistent=false`
decays: block removed (becomes air; if waterlogged, the water remains —
see 1.4) and the decay loot table rolls (1.5). Nothing else decays it:
no light condition, no support check beyond distance. JE random-tick
rate is `randomTickSpeed = 3` per section per tick, so a given leaf is
random-ticked on average once per 4096/(3·20) ≈ 68 s; a felled tree's
canopy therefore dissolves over roughly a minute, outer leaves first
only insofar as their distance hits 7 first (distance updates cascade
inward-out at 1 tick/step after the last log is removed, then each
distance-7 leaf waits for its own random tick).

Decay is the *only* consumer of `distance`/`persistent` besides observer
detection. There is no gradual visual change.

### 1.4 Waterlogging

Waterlogged leaves contain still water that, in JE, does **not** flow out
into neighbouring air (Wiki, JE-only note) but otherwise follows
waterlogged-block rules: it hydrates farmland, turns adjacent concrete
powder into concrete, can be removed with a bucket, and when the leaf is
broken/decays/piston-destroyed the water source is left behind in the
cell. Placing leaves into a water source waterlogs them; placing water
onto leaves (bucket) waterlogs instead of replacing. Swimming, drowning
and fluid-medium physics treat the cell as water; collision remains the
full leaf cube.

### 1.5 Breaking, tools, drops

Hardness 0.2. Breaking times (JE): hand/default 0.3 s, wooden hoe 0.15,
stone/copper hoe 0.1, iron/diamond/netherite/golden hoe 0.05, shears
0.05, any sword 0.2 (sword is efficient on leaves; materials data:
`leaves` material gives shears speed 15, hoes their tier speeds).
No tool is *required* to get the chance drops; the leaf block item
itself is obtained **only** with shears or Silk Touch.

Without shears/Silk Touch, three **independent** rolls (all can succeed
on one leaf):

| Drop | Fortune 0 | I | II | III |
|---|---|---|---|---|
| 1 oak sapling | 5% (1/20) | 6.25% (1/16) | 8.33% (1/12) | 10% (1/10) |
| 1–2 sticks | 2% (1/50) | 2.22% (1/45) | 2.5% (1/40) | 3.33% (1/30) |
| 1 apple | 0.5% (1/200) | 0.556% (1/180) | 0.625% (1/160) | 0.833% (1/120) |

The same table applies to natural decay (Fortune 0 column). Burned
leaves drop nothing. Explosion destruction rolls the table subject to
explosion drop-decay (1/power in JE) — loot-context detail for the items
engine. minecraft-data lists `drops: []` because the table is
conditional; the Wiki table above is authoritative.

### 1.6 Rendering and tint

One texture all faces (`oak_leaves.png`), cutout alpha. Graphics mode
matters in JE: **Fancy** renders the holes (see-through, inner faces
drawn); **Fast** renders leaves opaque (holes become black/dark) and
culls faces between leaf blocks. Light behaviour does not change with
graphics mode (always diffuses, filter 1).

Oak is a biome-tinted leaf: texture is greyscale and multiplied by the
foliage colormap colour for the position's biome, blended across biome
borders. minecraft-data `tints.json` foliage exceptions: badlands family
`#9E814D`, cherry grove `#B6DB61`, mangrove swamp `#8DB127`, swamp
`#6A7039`, pale garden `#878D76`; all other biomes use the
temperature/humidity colormap (plains ≈ `#77AB2F`). Inventory icon is
tinted fixed `#48B518`. Spruce/birch are the fixed-colour exceptions;
oak/jungle/acacia/dark oak/mangrove are biome-tinted.

### 1.7 Interactions summary

- Piston: destroyed (push reaction DESTROY), drops via loot as if broken
  without tools? No — piston-destroyed blocks drop their loot table
  (chance rolls apply); waterlogged leaves leave water. Not pulled by
  sticky pistons; slime/honey do not drag them.
- Fire/lava: ignite 30 / burn 60, catches from lava; burned = no drops.
- Redstone: not a conductor (transparent); state changes are
  observer-detectable (leafstone, 1.2).
- Support: leaves support blocks that need a solid top (snow layer,
  torches cannot be placed on leaves' sides/top? — torch placement needs
  a sturdy face; leaves are not sturdy for most attachments. Exact
  sturdy-face rules belong to the support schema, Phase 0 `support`).
- Bees: oak/birch saplings grown within 2 blocks of flowering azalea
  leaves have 5% bee-nest chance (tree-growth system, not leaf block).
- Smelting: leaves smelt into leaf litter in current versions (Wiki);
  not a fuel. Recipe-system scope.

## 2. ZaCraftntion today

| Aspect | State in code |
|---|---|
| Registry | One state, id 9 `zc:oak_leaves`: opacity 1, emission 0, `face_occlusion: NONE`, Cutout, FullCube, collision true, hardness 0.2, `ToolTag::Hoe` (`crates/zc-registry/src/builtin.rs:371`). Numeric core already matches MC. |
| States | 1 of 28. No distance, no persistent, no waterlogged. Registry keys must be unique (`DuplicateKey` error, `zc-registry/src/lib.rs:269,412`) and save palettes store only the key (`zc-save/src/codec.rs:640ff`), so multi-state blocks currently encode state in the key name itself (e.g. `zc:redstone_wire_0..15`, command-block kinds). |
| Terrain | Oak canopy generated in `zc-terrain/src/features.rs:620ff` (radius-2/1 layers, corner trimming, leaves replace air only, trunk overwrites leaves). All leaves are the same id 9; no distance assignment at generation. |
| Behaviour | No leaf logic at all: no decay, no distance updates. Random-tick sampler exists in `zc-sim` (`sample_random_ticks`, 3/section) but the viewer never calls it and `zc-behavior` has no random-tick entry point — same unwired seam as grass (grass_block.md §B3). |
| Meshing | Tile 11 all faces, `TintChannel::Foliage` (`zc-meshing/src/tiles.rs:113,174`), cutout layer, `face_occlusion: NONE` so faces between adjacent leaves are drawn (Fancy-like always; no Fast mode). |
| Lighting | Opacity 1 already gives per-layer sky diffusion; lighting tests assert leaf gets 14 under open sky (`lighting_tests.rs:942`). This matches `filterLight=1`. |
| Piston | `classify_piston_block` (`zc-behavior/src/piston.rs:73`): leaves are hardness 0.2 full cubes → **Movable**. MC destroys them. Wrong today, and sticky pull also wrong. |
| Texture | Faithful 32x+64x `oak_leaves.png` assigned (tile 11). Tile is greyscale (measured mean opaque RGB 143³ at 32x, 150³ at 64x; 294/1024 and 1524/4096 fully transparent pixels). **Bug:** both packs' `[tint]` sets `oak_leaves = false` ("pre-coloured" assumption, wrong for Faithful leaves), disabling the foliage tint → grey leaves in game. Shader foliage colour is one fixed ≈`#5CAD3D` (sRGB 0.36/0.68/0.24, `shader.wgsl:75`) vs plains `#77AB2F`, and per-biome tint does not exist (grass B1). |
| Drops/items | No item engine; creative instant-break; `ItemDrop` reserved/rejected. Sapling/apple/stick items do not exist. Shears/Silk Touch/Fortune do not exist. |
| Waterlogging | No system: a cell is either leaves or water. Fluid engine treats leaves as a solid obstacle. |
| Placement | `zc-sim` `try_place` places the hotbar state verbatim (special-cases lever/command/piston orientation only). No persistent=true stamping, no waterlog-on-place-into-water. Leaves are not in the default hotbar. |
| Fire/compost | No fire engine, no composter. Flammability has no schema field yet (Phase 0 list). |
| Blast | No `blast_resistance` field; TNT hardness proxy destroys leaves (right outcome, wrong mechanism/profile). |

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = wrong in
specific systems, L = metadata/future systems.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Decay | distance 7 + non-persistent + random tick → gone + loot rolls | leaves immortal; felled trees leave floating canopies forever | **H** |
| 2 | Distance maintenance | derived 1–7, recomputed 1 tick after neighbour change, propagates 1 step/tick | absent | **H** (decay + leafstone) |
| 3 | Persistent | player-placed never decays | indistinguishable from worldgen leaves | **H** |
| 4 | Tint enable | greyscale tile × biome foliage colour | tint disabled in both Faithful packs → grey leaves | **H** (one-line pack fix + test) |
| 5 | Biome tint value | per-position colormap, plains #77AB2F, blended | one fixed #5CAD3D everywhere (once #4 fixed) | M |
| 6 | Piston | DESTROY, not sticky-pulled | pushed and pulled like stone | **H** |
| 7 | Drops | sapling 5% / sticks 2% / apple 0.5%, Fortune table, shears/Silk → leaf item | nothing, ever | **H** (items-gated) |
| 8 | Mining | hardness 0.2, hoe/shears/sword speeds, 0.3 s hand | creative instant-break, tool tag unread | M (shared) |
| 9 | Waterlogged | source water inside cube, no outflow (JE), left behind on removal | impossible | M |
| 10 | States | 28 | 1 | **H** (enables 1–3, 9) |
| 11 | Blast resistance | 0.2 field | hardness proxy | L (Phase 0) |
| 12 | Flammability | 30/60, lava-ignitable, burned = no drops | no fire system/field | M (future engine) |
| 13 | Fast graphics | opaque leaves option, internal faces culled | Fancy only | L (owner choice) |
| 14 | Compost 30%, map color 7, harp, tags | metadata | no fields | L (Phase 0) |
| 15 | Opacity 1 / sky diffusion | filter 1 | opacity 1 ✓ | — |
| 16 | Hardness/tool/shape/collision | 0.2 / hoe / full cube | ✓ exact | — |
| 17 | Falling-leaf particles | cosmetic | absent | L |

## 4. Parity plan

Dependency order. Steps 0–2 are shared foundations already designed in
Phase 0 / grass analysis; leaf-specific work is steps 3–6.

### Step 0 — immediate pack fix (independent, do first)

Remove `oak_leaves = false` from `[tint]` in
`crates/zc-render/assets/packs/faithful-32x/pack.toml` and
`faithful-64x/pack.toml` (Faithful leaves are greyscale like vanilla;
only `grass_side` composite and `water` are pre-coloured). Update the
render test that asserts the untinted mask
(`render_tests.rs:1622` expects GRASS_SIDE|OAK_LEAVES|WATER) and add an
assertion that the bundled leaf tile is greyscale (R=G=B on opaque
pixels) so this cannot regress silently. Set shader foliage colour to
plains `#77AB2F` as the interim fixed tint (grass plan option C),
documented as placeholder for per-biome tint.

### Step 1 — Phase 0 schema slice (shared)

`BlockDef` gains, per PHASE0-FOUNDATION.md: `blast_resistance: f32`
(leaves 0.2), `flammability: (u8,u8)` (30,60), `push_reaction` enum
(leaves DESTROY — this alone fixes gap 6 once piston classification
reads the field instead of hardness), `random_tick: bool` (true),
`map_color: u8` (7), `sound_group`, `family: Leaves`, `state_props`
(generated property table), `drops` loot reference, tags
(`leaves`, `mineable/hoe`, and the support-side tag
`prevents_nearby_leaf_decay` on log/wood rows). Piston
`classify_piston_block` switches to `push_reaction`; TNT switches to
`blast_resistance`. No leaf-specific code.

### Step 2 — random-tick dispatch (shared, from grass plan)

Wire `sim.next_random_ticks(loaded_chunks)` in the composition root and
add `BehaviorEngine::random_tick(world, registry, pos, rng, sky_darkening)`
exactly as designed in grass_block.md step 2/3. Leaves ignore
`sky_darkening`. One dispatch serves grass spread/death, leaf decay,
future crops/fire.

### Step 3 — 28 states, append-only

Keep **id 9 meaning `distance=7, persistent=false, waterlogged=false`**
(the MC default state, and the only honest reading of existing saves and
terrain output: legacy leaves are non-persistent and unsupported until
distance maintenance runs — which it will, step 4, correcting tree
canopies within ticks of load; a legacy floating canopy decaying is
correct MC behaviour). Append the other 27 states at the next free ids
(coordinate with grass snowy allocation — whoever lands first takes 124;
leaves need a contiguous 27-block). Encoding:

```
index(distance 1..=7, persistent, waterlogged)
  = ((distance-1)*2 + persistent)*2 + waterlogged      // 0..27
id  = LEAF_BASE[index]   // index 24 (d7,p0,w0) = legacy id 9
```

i.e. store an explicit `[BlockStateId; 28]` table in `zc-registry`
builtin, generated, with `oak_leaves_state(distance, persistent,
waterlogged) -> BlockStateId` and inverse accessors
`leaf_distance(id) / leaf_persistent(id) / leaf_waterlogged(id)` plus
`is_leaves(id)` family predicate (later: per-species tables, same code).
Keys must stay unique and save-safe (registry rejects duplicates; save
palette is key-only; key charset is `[a-z0-9_./-]` after the colon):
`zc:oak_leaves` for id 9 and e.g. `zc:oak_leaves/d3.p1.w0` for appended
states until save format v2 stores key+properties (section 5.1). All 28
rows share the static def except key; meshing tile/tint, physics
collision, lighting opacity key off `is_leaves`, not the single id —
audit every `builtin::OAK_LEAVES` match site (meshing tiles.rs,
render cutout set, behavior tests) to family predicates.

Terrain generation writes computed distances directly (canopy cells know
their offset from trunk; exact distance = BFS from trunk cells over the
placed canopy, or simpler: write d7 and let step-4 maintenance settle in
≤6 ticks after chunk load — visible only to observers; prefer computing
at generation for save determinism, it is a tiny local BFS in
`zc-terrain`, registry+world deps only). Player placement stamps
`persistent=true`, distance computed from neighbours at placement,
`waterlogged=true` iff placed into a water source cell (sim placement
hook, same place piston/command orientation is stamped today).
`/setblock` and commands get property syntax via `state_props` later;
until then they place the default state.

### Step 4 — distance maintenance + decay (`zc-behavior`, new `leaves.rs`)

Owner: `zc-behavior` (registry+world only — sufficient: it reads
neighbour states, writes leaf states, schedules ticks; loot is emitted
as outcome data for the composition root/items engine to spawn, exactly
like behavior edit outcomes today).

- `neighbor_changed` (existing behavior entry): if the changed cell or
  any face-neighbour is leaves, schedule a leaf update for those leaf
  cells at delay 1 tick (existing schedule queue; dedup already
  exact-duplicate-safe). Also schedule on placement/generation-settle.
- Leaf update step: recompute distance from 6 neighbours
  (`prevents_nearby_leaf_decay` tag → 0; leaves neighbour → its distance;
  else 7), `new = min(7, best+1)`; if changed, write the state with same
  persistent/waterlogged and schedule neighbours at delay 1. This
  reproduces 1-step-per-tick propagation and leafstone observer timing.
  Cap work per tick via the existing bounded queue (65,536); a felled
  mega-tree is a few hundred cells, fine.
- Random tick: if `distance==7 && !persistent`, decay: set air (or water
  source if waterlogged — step 5), emit loot outcome
  `LeafDecayDrops{pos}` for items engine to roll 5%/2%/0.5%; until items
  land, decay silently (still correct visually; drops are gap 7).
- Log removal needs no special case: neighbour-change scheduling starts
  the cascade. Log *placement* near orphaned leaves likewise re-supports
  them before their random tick fires — matches MC.

### Step 5 — waterlogging (shared system, leaves are a consumer)

General mechanism, not leaf code: schema flag `waterloggable: bool`;
fluid engine treats waterlogged states as contained source water for
hydration/concrete-powder/bucket rules but does not spread from them
(JE leaf rule; note some blocks do spread — make it a per-family flag
`waterlogged_spreads: bool`, leaves false); breaking/decay/piston-destroy
of a waterlogged state leaves `WATER` source; bucket/placement
interactions in sim. Meshing: render water surface inside the cube only
if owner wants it visible (MC renders the water block inside leaves —
mostly hidden by cutout texture; cheap version: no inner water mesh,
match MC at Fancy is a small translucent cube inset). Physics medium
query: waterlogged cell counts as water for swim/drown, collision stays
full cube. This system is shared by slabs/stairs/fences/etc. — build
once in the waterlogging wave; leaves just set the flag and get the
`waterlogged` state axis from step 3 (states exist before the system,
dormant false, same pattern as grass snowy).

### Step 6 — drops/mining via items engine (shared)

Loot table data (not code): three independent rolls with Fortune
denominators (sapling 20/16/12/10, sticks 50/45/40/30 count 1–2, apple
200/180/160/120), shears-or-Silk-Touch → leaf item, burned → empty,
explosion context decay. Mining speeds from material table (hoe tiers,
shears 15, sword efficient). Sapling/stick/apple items + sapling block
are their own analyses; leaf plan only references item ids.

### Tests (exact assertions)

Registry: 28 states round-trip through accessors; id 9 =
(d7,false,false); keys unique + save-palette round-trip preserves all 28
(this catches the key-only palette trap); BUILTIN_COUNT updated.
Behaviour: leaf touching log → d1 after 1 tick; chain of 6 leaves from
log settles d1..d6, 7th stays d7; remove log → distances increment one
step per tick (assert per-tick values, leafstone timing); persistent d7
never decays over 10,000 forced random ticks; non-persistent d7 decays
on first forced random tick and emits one loot outcome; re-placing a log
adjacent before decay re-supports (distance drops, no decay); diagonal
-only contact does not support (taxicab); corner-turning path supports.
Piston: push into leaves destroys them (air/water left), sticky retract
does not pull, leaves do not count toward 12. Lighting: sky under 1/2/3
leaf layers = 14/13/12. Meshing: all 28 states → tile 11 + Foliage tint;
adjacent-leaf faces present (Fancy). Pack: leaf tile greyscale, tint
enabled, untinted mask excludes OAK_LEAVES. Terrain: generated canopy
distances ≤6 everywhere (no self-decaying trees), deterministic hash
updated deliberately. Save/replay: canopy with mixed distances
round-trips byte-identical.

## 5. Architecture blockers

### B1. State representation at 35,723-state scale — decision needed, recommendation: state ids (what MC does)

Options: (A) every property combination is a `BlockStateId` row (28 for
oak leaves; 35,723 total fits u16 with room); (B) one id per block +
side data (distance/persistent/waterlogged in a per-cell side table).

B is wrong for us: chunk storage is `Box<[u16;4096]>` with no side
channel; save/replay/meshing/lighting/physics all consume state ids;
distance changes would need a parallel dirty/remesh/save path; and
property combinations are exactly what the id space is for (wire already
spends 16 ids on power, command blocks 36). Cost of A is registry rows
(generated, Phase 0) and the key-uniqueness/save-palette constraint:
today each state needs a unique key and saves store keys only, so keys
must encode properties (`zc:oak_leaves/d3.p1.w0`) until save v2 stores
`key + property map`. That encoding is ugly but lossless and migratable;
the alternative (save v2 first) delays every multi-state block. Recommend
A with encoded keys now, save v2 in Phase 0 proper, generated tables so
nobody hand-writes 28 rows × 11 leaf species. Family predicates
(`is_leaves`, accessors) keep behaviour code species-agnostic.

### B2. Random-tick dispatch unwired — shared, already designed

Sampler exists, viewer never calls it, behavior has no entry point
(grass B3). Leaves decay, grass spread/death, crops, fire all wait on
the same ~small wiring job. No redesign.

### B3. Items/loot engine absent — shared, gating drops

Decay without drops is visually correct but survival-wrong (saplings are
the renewable-tree loop). Loot must be data tables with contexts
(break/decay/explosion/burn, tool, Fortune, Silk Touch), owned by the
items engine; behavior emits outcomes, composition root spawns
ItemDrop entities. Do not hardcode leaf rolls in `zc-behavior`.

### B4. Waterlogging is a cross-cutting fluid state — shared system

A cell holding both a block and water breaks the one-state-per-cell
assumption everywhere it is not modelled as state: fluid spread,
medium queries, meshing, bucket interactions, removal leftovers.
Modelling it as a state axis (step 3) keeps storage intact; the fluid
engine needs the contained-source rules (step 5). Hundreds of blocks
share this; design once, leaves/slabs/stairs consume.

### B5. Per-biome tint — shared with grass (grass B1)

Vertex carries a tint *channel*, not a colour; meshing has no biome
input; world stores no biome. Interim: exact plains foliage `#77AB2F`
fixed (step 0). Full parity: per-vertex RGB tint + biome-colour
provider callback into meshing + border blending — L-sized, shared by
grass/leaves/water, schedule with multi-biome wave. Note leaves need
only the colour, no overlay geometry (simpler than grass side).

### Non-blockers checked

u16 id space (124 + 27 ≪ 65,535; full 35,723 fits), atlas (no new
tile), lighting (opacity 1 already correct), physics (full cube
already), behavior dependency rules (registry+world suffices; loot via
outcomes), schedule queue capacity/dedup for distance cascades,
determinism (distance maintenance is order-independent per tick given
the queue's (due, priority, pos) ordering — assert in tests).

## 6. Open questions for owner

1. **Fast graphics mode**: ship Fancy-only (current) or add Fast
   (opaque leaves, culled inner faces, cheaper on Vega)? MC parity
   includes the option; recommendation: Fancy default, Fast as a
   settings toggle in the UI-redesign wave, not now.
2. **Decay drops before items**: decay silently until the items engine
   lands (recommended — canopy behaviour correct now), or hold decay
   until saplings can drop?
3. **Waterlogged inner-water mesh**: render MC-style inner water cube,
   or skip (nearly invisible through cutout texture; saves meshing
   work)? Recommendation: skip until waterlogging wave proves it
   visible.
4. **Legacy canopy settle**: existing saves' id-9 leaves get distance
   maintenance on load (supported trees settle to d≤6 in ≤6 ticks;
   floating legacy canopies decay). Accept, or one-time migration
   stamping persistent=true on load? Recommendation: accept — it is
   MC-correct behaviour.

## 7. Size estimate

Leaf-specific: step 0 XS (pack lines + test), step 3 S (generated rows
+ accessors + match-site audit), step 4 M (leaves.rs + cascade tests).
Shared prerequisites: Phase 0 schema slice M (already planned),
random-tick wiring S (grass plan), items/loot L (program-wide),
waterlogging M–L (program-wide), per-biome tint L (deferred, interim
plains colour). Oak leaves reaches visual+behavioural parity (minus
drops/waterlog/tint-blend) with steps 0+1+2+3+4 ≈ 1.5–2 days; full
parity rides the shared systems. The same module then serves all 11+
leaf species as data rows.
