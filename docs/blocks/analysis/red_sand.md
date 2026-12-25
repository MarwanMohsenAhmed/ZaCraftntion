# Red sand — deep analysis and parity plan

Status: analysis only, awaiting owner approval. No code changed by this
report. Target: Java Edition behaviour, structured values from
minecraft-data 26.1, semantics from Minecraft Wiki, checked 2026-12-25.

Sources:

- `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json` — `red_sand`
  (id 39, state 123), `sand`, `suspicious_sand` entries.
- Minecraft Wiki: <https://minecraft.wiki/w/Red_Sand>,
  <https://minecraft.wiki/w/Sand>, <https://minecraft.wiki/w/Falling_block>,
  <https://minecraft.wiki/w/Concrete_Powder>,
  <https://minecraft.wiki/w/Cactus>, <https://minecraft.wiki/w/Sugar_Cane>,
  <https://minecraft.wiki/w/Badlands>.
- ZaCraftntion: `crates/zc-registry/src/builtin.rs` (sand props arm),
  `crates/zc-behavior/src/lib.rs` + `falling.rs`,
  `crates/zc-entities/src/store.rs` (falling entity),
  `crates/zc-items/src/lib.rs`, `crates/zc-terrain/src/config.rs` + `lib.rs`,
  `crates/zc-meshing/src/tiles.rs`, viewer falling-landing handler in
  `crates/zc-render/examples/viewer.rs`.
- Companion: `docs/blocks/analysis/sand.md` — gravity/falling-entity
  mechanics are specified there in full and are **not** repeated here
  except where red sand differs. Note sand.md predates implementation:
  its §2–§5 gaps G1–G5 (cell-step falling, no item drops, no
  suffocation) have since landed (falling entity, item drops,
  suffocation, Phase-0 props). This report describes the code as it is
  today: registry 186 states, 67 tiles, atlas mask widened to `[u64; 4]`.

---

## 1. Minecraft spec (exact)

### 1.1 Identity and numeric properties

Red sand is sand with a different colour, source biome, map colour, and
recipe membership. Every physical number is identical to sand.

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:red_sand`, block + item | Wiki |
| Block states | **1** (no properties; state id 123) | blocks.json |
| Hardness | **0.5** | blocks.json, Wiki |
| Blast resistance | **0.5** | blocks.json `resistance` |
| Tool | shovel fastest (`mineable/shovel`); **not required** — hand/wrong tool still drops it. Breaking: hand 0.75 s, wooden shovel 0.4, stone 0.2, iron/copper 0.15, diamond/netherite/gold 0.1 s (same table as sand) | blocks.json, Wiki |
| Drops | itself, always, 1× — mined, exploded, or failed falling landing | blocks.json `drops:[62]` |
| Stack size | 64 | Wiki |
| Opacity / light | fully opaque (`filterLight` 15), emits 0 | blocks.json |
| Collision / shape | full 1×1×1 cube | blocks.json |
| Gravity | **yes** — falling-block entity, identical to sand (accel 0.04 b/tick², drag 0.98, terminal 39.2 b/s, 0.98×0.98 hitbox, no landing damage) | Wiki |
| Flammable | no | Wiki |
| Map colour | **15 `COLOR_ORANGE`**, base RGB 216, 127, 51 — **not** sand's 2 `SAND`. Clone trap #1 | Wiki infobox |
| Note block instrument | Snare Drum (sand family) | Wiki [verify: listed for sand; red sand shares the sand sound/instrument class] |
| Sound group | `sand` (break/place 1.0/0.8, hit 0.25/0.5, fall 0.5/0.75, step 0.15/1.0), plus ambient `block.sand.idle` under the same conditions as sand (≥3 of 4 horizontal directions at distance 8, air above) | Wiki |
| Friction | default 0.6 | Wiki materials |
| Piston push reaction | **Normal** (pushed/sticky-pulled, counts to 12) | Wiki |
| Renewable | only wandering trader: **4 red sand for 1 emerald**, 6% offer chance, 6 in stock (sand is 8-for-1, stock 8 — do not copy sand's numbers) | Wiki |
| Tags (Java) | block: `sand` (= {sand, red_sand, suspicious_sand}), `mineable/shovel`, `bamboo_plantable_on`, `enderman_holdable`; item: `sand`, `smelts_to_glass`. `lush_ground_replaceable` membership [verify] | Wiki data values |

### 1.2 Gravity and falling loot (identical to sand, restated as contract)

- Unsupported (replaceable below, or block update while unsupported) →
  converts to a `falling_block` entity; stacks chain-collapse; placed
  against a wall with air below it falls immediately.
- Lands as a block iff the landing cell (bottom-centre of hitbox) is
  replaceable **and** the block below has a solid top surface.
  Otherwise it **breaks into 1× red sand item, no loot roll** — torch,
  rail, wire, lever, bottom slab, soul sand, farmland, turtle egg
  (egg unharmed). Resting directly **on** a torch does not start
  falling; falling from height onto a torch breaks to the item and the
  torch survives.
- Falls through water/lava to the floor (fluid preserved); covering
  primed TNT in water restores normal block breaking, same as sand.
- Age caps: >600 ticks, or >100 ticks outside build limits → item.
- No landing damage. Suffocation if it lands over a head: 1 HP/10 ticks.
- Piston: placed red sand pushes/pulls normally and falls afterwards
  if unsupported; the falling entity can be pushed mid-fall.

### 1.3 Uses — where red sand is and is **not** interchangeable

This is the whole point of the block. "Variant of sand" is true for
physics and false for two recipes:

| Use | Exact rule |
|---|---|
| Smelting | 1 red sand + any fuel → 1 **glass** (plain clear glass — **not** red/stained glass), **0.1 XP**, furnace 200 ticks. Item is in `#smelts_to_glass` with sand. Blast furnace/smoker do not accept it |
| TNT | 5 gunpowder + 4 sand-family in checker pattern → 1 TNT; **any mix** of sand and red sand across the 4 slots (ingredient is the `#sand` item tag minus suspicious sand — suspicious sand is not an item) |
| Red sandstone | 2×2 **red sand** → 1 **red sandstone**. Sand in the same pattern → sandstone. Mixed 2×2 (e.g. 3 red + 1 sand) crafts **nothing** — each recipe names one exact item, not the tag |
| Concrete powder | **Red sand is NOT accepted.** 4 **sand** + 4 gravel + 1 dye → 8 powder; the recipe names `minecraft:sand` exactly. Clone trap #2: a `#sand`-tag ingredient here would be a parity bug |
| Cactus support | cactus placeable/grows only on sand, red sand, suspicious sand, or cactus |
| Sugar cane support | placeable on red sand (and sand/dirt family/moss/mud…) only with horizontally adjacent water/waterlogged/frosted ice next to the support block |
| Bamboo / kelp | valid substrate (`bamboo_plantable_on`); kelp farmable on it |
| Dead bush | placeable on red sand (one of several substrates) |
| Turtle eggs | hatch only on `#sand` (sand/red/suspicious) below; falling red sand onto eggs becomes the item, eggs unharmed |
| Enderman | `enderman_holdable`; a carrier drops the red sand block on death |
| Ambient sound | `block.sand.idle`, same conditions as sand (§1.1) |

### 1.4 Natural generation (badlands / mesa)

- **Exclusively badlands biomes and variants** (badlands, eroded
  badlands, wooded badlands). No beaches, no desert, no underwater
  disks, no ocean floor — unlike sand.
- Generates **below Y ≈ 74, always in a single layer**, as the surface
  block where the badlands surface rule calls for it; unlike desert
  sand there is **no red sandstone supporting it below** (terracotta /
  stone strata are below; red sandstone is a crafted block that also
  appears in badlands terrain bands [verify exact strata rule]).
- The rest of the badlands look — terracotta colour bands, plateau
  tops, mineshafts with dark oak, cacti/dead bushes on the red sand —
  is biome/worldgen work, not this block's row. Exact surface-rule
  parameters (the Y≈74 cutoff, slope/height conditions, variant
  differences) live in Mojang worldgen data, not the structured dump;
  [verify] against a data-generator pull before claiming generation
  parity (same caveat as granite pockets).
- Floating red sand can generate on overhangs and collapses on first
  block update, same as sand.
- No structure loot of note (desert pyramid chests contain sand, not
  red sand). "Abandoned camps" generation is upcoming-version content,
  out of scope.

---

## 2. ZaCraftntion today

### 2.1 What already exists and would carry red sand

- **Falling engine is generic.** `scheduled_update` dispatches on
  schema data — `registry.get(state).props.gravity`
  (`zc-behavior/src/lib.rs:588`) — and `falling::step_falling` converts
  any gravity state to a `FallingSpawn`; `zc-entities` owns the entity
  (0.98 hitbox, MC motion, `FallingLanded`/`FallingBroke`); the viewer
  applies landing (set block + neighbour wake) and break-to-item
  generically by `item_by_key(def.key)` with **no loot roll**
  (`viewer.rs:768-793`) — exactly red sand's falling-loot rule, for
  free, once the item row exists.
- **Props schema**: `apply_minecraft_props` has the exact sand arm to
  mirror (`builtin.rs:1025-1031`): blast 0.5, map colour, `SoundGroup::Sand`,
  `gravity = true`. Defaults already give push Normal, flammability
  0/0, self-drop fallback.
- **Mining/loot**: hardness 0.5 + `ToolTag::Shovel` via `opaque_cube`,
  `requires_correct_tool` default false → hand drops it; mining ticks
  hand 15 / wooden shovel 8 by the shared formula. `resolve_loot`
  falls through to the schema/self drop for a plain cube.
- **Suffocation, piston push/pull, stack collapse, fluid pass-through**:
  all generic over opaque full cubes / gravity states; red sand
  inherits them.
- **Texture**: Faithful `red_sand.png` verified present in both sparse
  clones (`~/workspace/faithful-ref/f32|f64/.../block/red_sand.png`),
  unbundled. Atlas is 67 tiles with `[u64; 4]` tint mask — no capacity
  blocker. Pre-coloured, no tint.
- **Mixed-ingredient crafting precedent**: `PLANKS` tag group with
  summed consumption (`zc-items`) is exactly the mechanism TNT's
  any-mix sand slots need.

### 2.2 The trap: wake scheduling is still an id pair

`scheduled_update` is schema-driven, but **nothing would ever schedule
red sand**:

- `is_falling_block(state)` = `SAND || GRAVEL` by raw id
  (`zc-behavior/src/lib.rs:295-299`), and it gates the free
  `update_delay`/`update_priority` **and** the engine method
  `update_delay` (`lib.rs:373, 396, 480`).
- Every wake path funnels through `schedule_request_for`
  (`lib.rs:505-519`), which returns `None` when `update_delay` does:
  `neighbor_changed` (placement, support removal, landing wake),
  `schedule_eligible_neighbors` (stack above a converting block,
  fluid/redstone/TNT neighbours), piston neighbour wakes.
- Net effect of landing the row naively (state + props + tile + item):
  red sand **never falls** — placed floating it stays, support mined
  out from under it it stays, a red-sand column over falling sand
  stays. It would pass registry/props tests and look done. This is
  the same debt sand.md flagged as G7/D, half-paid: dispatch was
  generalised, scheduling was not. Concrete powder ×16, suspicious
  sand/gravel, anvil, dragon egg all queue behind the same fix.

### 2.3 Everything red sand feeds into is absent

- **No red sand row at all**: no state, item, tile, pack entries
  (grep: zero `red_sand` in `crates/`). Allocation needed: **1 state,
  1 tile, 1 item** (parent serialises ids; append-only).
- **No furnace/smelting** → glass-from-red-sand unrepresentable
  (fuel data exists item-side; no smelt recipe type, no XP).
- **No TNT recipe** (TNT block exists; gunpowder item does not), no
  sandstone/red sandstone blocks (BLOCK-LIST ~614), no concrete
  powder/dyes. So both interchangeability traps (§1.3) are currently
  untestable — they must be recorded as recipe-data obligations, not
  discovered later.
- **No cactus, sugar cane, bamboo, dead bush, turtle egg, enderman,
  wandering trader** — every support/tag consumer in §1.3 is a future
  block's obligation; red sand's obligation is correct `#sand`-family
  membership when a tag system lands (today: no tag field in
  `BlockProps`; `PLANKS`/`LOGS` are items-side constants).
- **No badlands biome**: terrain has 5 biomes (Ocean/Plains/Forest/
  Desert/RockyHills, `zc-terrain/src/config.rs:10-25`); desert surface
  is sand (`lib.rs:858`). No terracotta, no mesa strata. Red sand
  would be **creative-only** with no survival source — the spruce
  planks situation, but worse: planks at least craft into things.
- **Falling-entity render is a placeholder box** with a hardcoded
  sand-tan colour (`viewer.rs:1183`, `[0.85, 0.75, 0.55]`) for every
  falling state — falling red sand would render the wrong colour
  (gravel already does). Generic debt, visible here.
- **Resting-on-torch deviation inherited**: `is_falling_support`
  (full cube / top slab only, `falling.rs:79-89`) means red sand
  resting on a torch converts and breaks to the item, where Minecraft
  leaves it resting. Same known deviation as sand/gravel; fixing it
  is a trigger-vs-landing predicate split (sand.md §4 Step 2), not
  red-sand work — but red sand must not be marked `--` on a claim
  that includes torch-resting parity.

---

## 3. Gap table

Severity: **S1** = player-visible wrong core behaviour;
**S2** = missing system this block depends on; **S3** = data/cosmetic.

| # | Gap | Minecraft | ZaCraftntion today | Sev |
|---|---|---|---|---|
| G1 | Block row | 1 state, 0.5/0.5, shovel, map 15, gravity, Sand sound | Absent entirely | S1 |
| G2 | Wake scheduling | Any gravity block falls on update | `is_falling_block` id pair → red sand never scheduled, never falls (§2.2) | **S1** |
| G3 | Map colour | 15 COLOR_ORANGE | Would clone sand's 2 if arm copied carelessly | S3 (trap) |
| G4 | Smelting | → plain glass, 0.1 XP, 200 t | No furnace/smelting/XP | S2 |
| G5 | TNT any-mix | 4 slots any sand/red mix | No gunpowder, no TNT recipe; `PLANKS` mechanism ready | S2 |
| G6 | Red sandstone | 2×2 red → red sandstone; mixed crafts nothing | Block absent | S2 |
| G7 | Concrete powder exclusion | Red sand rejected | Powder/dyes absent; obligation must be recorded | S2 (trap) |
| G8 | Plant/egg support | Cactus/cane/bamboo/dead bush/turtle-egg `#sand` rules | Plants/eggs absent; no tag field | S2 |
| G9 | Generation | Badlands single layer below Y≈74 | No badlands biome/terracotta; creative-only | S2 |
| G10 | Renewable source | Wandering trader 4-for-1 emerald, 6%, stock 6 | No trader/villager trading | S3 |
| G11 | Falling render | Textured cube, red | Placeholder tan box for all falling states | S3 |
| G12 | Torch-resting | Rests on torch, breaks only falling onto it | Converts + breaks (inherited sand deviation) | S3 |
| G13 | Enderman/ambient sound | Holdable; `block.sand.idle` | No enderman, no audio engine | S3 |

Already at parity once the row lands (inherited, verified in code):
fall kinematics, landing matrix incl. break-to-own-item with no loot
roll, stack collapse, fluid pass-through, piston Normal, suffocation,
mining times/drops, Faithful tile availability in 32/64.

---

## 4. Parity plan (dependency-ordered)

Allocation: **1 state id, 1 tile id, 1 item id**, appended (parent
serialises; nothing renumbers). The `add_cubes`-style row is the easy
10%; steps 1 and 3 are the actual work.

### Step 1 — Registry-aware gravity scheduling (zc-behavior) — do first

Kill the id pair properly instead of extending it to a triple:

- `schedule_request_for` / `update_delay` / `update_priority` need the
  registry to ask `props.gravity`. `neighbor_changed(world, pos)`
  currently takes no registry; `schedule_eligible_neighbors` likewise.
  Thread `&Registry` through both (callers in behavior/viewer already
  hold it) or store nothing and pass it — behavior's dependency law
  (registry+world) permits this; it is an API widening, not a new dep.
- Free `update_delay(state)`/`update_priority(state)` const fns cannot
  see the registry: either deprecate them in favour of the engine
  methods (tests/examples import them — update those), or keep them
  documented as builtin-id fast path **only** if the engine path is
  authoritative everywhere. Recommendation: remove/rename so the trap
  cannot regrow; `is_falling_block` becomes a registry query
  `is_gravity_block(registry, state)` or is deleted.
- Regression test that would have caught §2.2: a **custom-registry**
  gravity block (not sand/gravel/red sand) placed floating via
  `neighbor_changed` gets a schedule request with falling
  delay/priority and converts. If the fix is "add RED_SAND to the id
  pair", this test must fail — that is the point.

### Step 2 — The row (zc-registry, zc-meshing, zc-items, packs)

- `opaque_cube("zc:red_sand", 0.5, ToolTag::Shovel)`; props arm
  mirroring sand **except** `map_color = 15`: blast 0.5,
  `SoundGroup::Sand`, `gravity = true`, push Normal / flammability
  0/0 / self-drop by default. Assert the arm does **not** fall into a
  generic `_sand`-suffix arm if one is ever added — sand (2) and red
  sand (15) must stay distinct rows.
- Tile: bundle Faithful `red_sand.png` into both packs (32 default +
  64), `pack.toml` entry + meshing tile const + `TILE_NAMES`, all six
  faces, no tint. Licence hygiene as per pack (credit already in
  place; only the needed tile).
- Item: `block_item("zc:red_sand", …)`, stack 64, fuel 0. Creative
  inventory picks it up via the generic filter.
- Falling render colour: at minimum key the placeholder box colour
  off the state (red sand ≠ tan); proper textured falling cube is
  the generic fix and can ride along or stay deferred — owner call.

### Step 3 — Recipe obligations recorded as data/tests when engines land

No engine work in this block's wave; the obligations, in landing
order of their systems:

1. Furnace: smelt `zc:red_sand` → `zc:glass`, 200 ticks, 0.1 XP —
   same row as sand, **plain glass** (assert result key is not a
   stained variant).
2. TNT: 5 gunpowder + `any_of(SANDS, 4)` where `SANDS =
   ["zc:sand", "zc:red_sand"]` (summed, `PLANKS` mechanism) — test
   2+2 mixed crafts, 4 red crafts.
3. Red sandstone: 4× `zc:red_sand` → 1; and the negative test:
   3 red + 1 sand crafts nothing (exact-item ingredient, not tag).
4. Concrete powder ×16: ingredient `zc:sand` **exact** — negative
   test: substituting any red sand crafts nothing. This is the
   highest-value test in this report; it is the one a tag-happy
   implementation gets wrong.
5. Support tags: when cactus/cane/bamboo/dead-bush/turtle-egg land,
   their support predicate includes red sand via the `#sand` family
   set {sand, red_sand, suspicious_sand} — one shared constant/table,
   not per-plant lists. Cactus is the strict one (only `#sand` or
   cactus); cane adds the adjacent-water condition.

### Step 4 — Badlands generation (zc-terrain, separable, gates `--`)

- New `Biome::Badlands` (+ variants later): hot/dry, plateau heights,
  terracotta strata bands, surface = red sand single layer below
  Y≈74 per §1.4, cactus/dead bush features once those blocks exist.
  Terracotta (16 colours + plain) is its own block wave; a badlands
  without it is red sand over stone — recognisable, not parity.
- Exact surface-rule numbers [verify] from Mojang worldgen data
  before claiming parity; statistical approximation must be labelled
  as such (granite-pocket precedent).
- Until this lands, red sand is creative-only: say so in the wave
  report, do not award `--`.

### Tests (exact assertions)

- Registry: row equals §1.1 (0.5/0.5, shovel, not-required, map 15,
  Sand sound, gravity, push Normal, flammability 0); distinct from
  sand's map colour; counts +1/+1/+1.
- Scheduling (the §2.2 regression): custom gravity block + red sand
  both scheduled by `neighbor_changed` at falling delay/priority;
  support removed under red sand → converts next scheduled tick;
  red column over removed support chain-collapses with block+item
  conservation every tick.
- Falling: 10-block drop ≈24 ticks, lands as block on stone/top
  slab; breaks to exactly 1 red sand item on torch/bottom
  slab/wire, occupant intact; sinks through water, source preserved;
  piston push off ledge → falls in new column; sticky pull then fall.
- Mining/loot: hand breaks in 15 ticks drops 1; wooden shovel 8
  ticks; explosion drops 1; no flint-style roll ever.
- Recipes (when systems land): §4 Step 3 items 1–4 incl. both
  negative tests.
- Packs: both Faithful packs contain `red_sand.png`, tile maps all
  faces, no tint.

Estimated size: Step 1 small-medium (API threading + test updates,
bought once for all gravity blocks); Step 2 small (data row);
Step 3 data-only per future engine; Step 4 large (biome + terracotta
family), deferrable but gates `--`.

---

## 5. Architecture blockers and redesign

### Blocker A — Scheduling keyed by id, dispatch keyed by schema (the real one)

Half-generalised gravity is worse than none: `props.gravity` on a new
row *looks* wired while `is_falling_block` silently vetoes every wake.
**Redesign: §4 Step 1** — registry-aware scheduling, delete the id
pair. Alternatives: (1) add `RED_SAND` to the pair — one line, and
concrete powder ×16 + suspicious sand/gravel + anvil each pay it again
while custom/datapack gravity blocks stay broken; rejected.
(2) Cache a gravity-id set in `BehaviorEngine` at construction —
avoids threading `&Registry`, but the engine currently holds no
registry reference and a stale set is a new failure mode if registries
are rebuilt; acceptable fallback if threading proves invasive.
Recommendation: thread the registry; it is already in hand at every
call site that matters.

### Blocker B — No tag system; recipe membership is per-recipe constants

`PLANKS`/`LOGS` constants work, but red sand shows the pattern's edge:
TNT wants the family, concrete powder wants the exact item, red
sandstone wants the exact item, cactus wants the family. With
constants, correctness depends on each recipe author choosing right —
hence the negative tests in §4 Step 3. A real tag table (block tags +
item tags in registry data) is the eventual fix and also serves
support predicates (G8); not required to land red sand, required
before the recipe count makes constants unauditable. Flag for the
crafting/tag wave, do not build it here.

### Blocker C — No badlands, no terracotta: survival source absent

Mechanics parity without obtainability is the recurring `--`
question. Red sand's only survival sources are badlands generation
and the wandering trader; we have neither biome nor trading.
**Recommendation:** land Steps 1–2 as a data+engine wave (creative-
obtainable, mechanics exact), keep `-` until badlands or trader
lands, and let the owner decide if creative-only ever earns `--`
(same open question as spruce planks / saplings — decide once,
apply to all).

### Non-blockers

Falling entity + landing/break loot (generic, exact), mining/loot,
suffocation, piston behaviour, atlas capacity (67 tiles, mask
widened), Faithful tile in both resolutions, item/drop plumbing,
mixed-ingredient crafting mechanism for TNT.

---

## 6. Open questions for the owner

1. **Scheduling fix scope**: registry-threaded scheduling now (Step 1,
   recommended — concrete powder/suspicious/anvil queue behind it),
   or one-line id-pair extension to ship red sand faster and pay the
   debt 19 more times?
2. **`--` criteria**: does creative-only + exact mechanics earn `--`,
   or does red sand wait for badlands/trader obtainability? (Decide
   once for all creative-only blocks.)
3. **Badlands sequencing**: pull the biome + terracotta family
   forward to give red sand a home, or leave generation until the
   terrain/biome wave and accept red sand as a creative palette block
   meanwhile?
4. **Falling-block render**: textured cube for all falling states
   now (fixes gravel/red sand colour together), or per-state
   placeholder colour as the cheap step?
5. **Tag system timing**: build block/item tags with the next
   crafting expansion (TNT/concrete obligations in §4 Step 3), or
   keep named constants + negative tests until datapack support
   forces it?
