# grass_block — deep analysis and parity plan

Block: `minecraft:grass_block` → ours `zc:grass_block` (state id 3).
Status: analysis only, awaiting owner approval. No code changed.

Sources, in the program's priority order:

1. Structured data: `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json`
   (grass_block entry), `items.json`, `materials.json`, `tints.json`,
   `blockCollisionShapes.json` in the same folder.
2. Minecraft Wiki, "Grass Block" (minecraft.wiki, crawled 2026-12-25) for
   behavior semantics; "Block behaviour (Java Edition)" for property defaults
   (friction 0.6, pushReaction NORMAL).
3. Our code: `crates/zc-registry/src/builtin.rs`, `zc-terrain`, `zc-behavior`,
   `zc-meshing/src/tiles.rs`, `zc-render` (shader + Faithful packs),
   `docs/blocks/PHASE0-FOUNDATION.md`, `docs/blocks/basics-audit-table.md`.

Java Edition is the reference edition throughout.

---

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:grass_block`, item form exists, stack 64 | blocks.json id 8, items.json id 27 |
| Hardness (destroy time) | **0.6** | blocks.json, Wiki infobox |
| Blast resistance | **0.6** | blocks.json `resistance`, Wiki |
| Preferred tool | **shovel** (`mineable/shovel`); no minimum tier, `requiresCorrectToolForDrops = false` — bare hand drops loot | blocks.json `material`, no `harvestTools`; Wiki breaking table |
| Breaking time (s) | hand 0.9; wooden shovel 0.45; stone 0.25; copper 0.2; iron 0.15; diamond 0.15; netherite 0.15 (JE); golden 0.1 | Wiki |
| Shovel speed multipliers | wood 2, stone 4, copper 5, iron 6, diamond 8, netherite 9, gold 12 | materials.json `mineable/shovel` |
| Transparent | No; `filterLight = 15` (fully opaque), `emitLight = 0` | blocks.json |
| Collision / outline shape | Full 1×1×1 cube (`boundingBox: "block"`, collision shape id 1 = full cube) | blocks.json, blockCollisionShapes.json |
| Flammable | No; does not catch fire from lava | Wiki infobox |
| Friction (slipperiness) | **0.6** (the default for almost all blocks) | Block behaviour page: default `friction 0.6f`; grass does not override |
| Speed / jump factor | 1.0 / 1.0 (defaults, not overridden) | Block behaviour page |
| Piston push reaction | **NORMAL** (pushable and pullable by sticky pistons; default, not overridden) | Block behaviour page |
| Gravity | No (stays floating) | Wiki / common knowledge, no falling behavior |
| Map color | JE: **7 PLANT** (rgb(0,124,0) base); BE: grass tint | Wiki infobox |
| Note block instrument | Default (Harp) | Wiki infobox |
| Sound type | `grass` — break/place `block.grass.break/place` vol 1.0 pitch 0.8; hit vol 0.25 pitch 0.5; fall vol 0.5 pitch 0.75; step vol 0.15 pitch 1.0; attenuation 16 | Wiki sounds table |
| Renewable | Yes (spreads onto dirt) | Wiki infobox |
| Block tags (JE) | `animals_spawnable_on`, `bamboo_plantable_on`, `dry_vegetation_may_place_on`, `enderman_holdable`, `valid_spawn`, `moss_replaceable`, `lush_ground_replaceable`, `mineable/shovel`, `grass_blocks`, `sniffer_diggable_block` (one mirror lists also `dirt`) | Wiki data values |
| Randomly ticking | **Yes** (`isRandomlyTicking = true`) — spread and death are random-tick driven | Wiki spread/death sections |

### 1.2 Block states

Exactly **one** property, two states (blocks.json: `minStateId 8`,
`maxStateId 9`, `defaultState 9`):

| Property | Values | Default | Meaning |
|---|---|---|---|
| `snowy` | `false`, `true` | `false` | If true, the block uses the snowy side texture (and, in JE, an untinted grey top). True in-game when snow layer, powder snow, or a snow block sits directly on top. |

State ids in the 26.1 dump: 8 and 9; default (snowy=false) is 9, so
snowy=true is 8. (Our ids are unrelated; see §4.2.)

The snowy variant **cannot be obtained as an item** in regular gameplay, not
even with Silk Touch; JE commands can give a grass block item whose placed
state is snowy. Removing the snow above reverts it to normal grass
(neighbor update, immediate — not random tick).

### 1.3 Drops and obtaining

- Mined with any tool **without** Silk Touch (including bare hand): drops
  **1× dirt** (blocks.json `drops: [28]`, item 28 = dirt). Fortune does not
  change this.
- Mined with a **Silk Touch** tool (any tool type): drops **1× grass block**
  item. The snowy state is lost; the item places as snowy=false.
- Explosion: blast resistance 0.6, so TNT/creeper destroy it easily; loot
  follows the normal block loot table subject to explosion drop decay.
- Endermen can pick up grass blocks (`enderman_holdable`) and drop the held
  block when killed — the only non-Silk-Touch way to obtain the item.
- Natural generation: surface layer of most Overworld biomes, villages,
  ancient cities, disks in mangrove swamp mud.

### 1.4 Spread (random tick)

Grass spreads onto plain **dirt only** — not coarse dirt, not rooted dirt.
On each random tick landing on a grass block:

1. **Decay check first** (§1.5). If it cannot survive, it becomes dirt and
   does not spread.
2. **Source light gate:** the light level in the cell directly above the
   source must be **≥ 9** (max of sky and block light, time-of-day adjusted
   for sky). Below 9, no spread attempt.
3. **Four attempts:** it picks 4 random target positions in the
   **3×5×3** box around itself: dx ∈ {−1,0,1}, dy ∈ {−3,−2,−1,0,+1}
   (source sits in the second-topmost layer: 1 up, 3 down), dz ∈ {−1,0,1}.
   Each selected position is converted independently if eligible — so one
   random tick can convert 0–4 dirt blocks, and repeated/duplicate picks are
   wasted. Spread is therefore faster downhill (3 down vs 1 up) and jumps
   gaps; blocks "in the way" do not matter.
4. **Target eligibility:** target is dirt, **and** the cell above the target
   passes the survival test (§1.5 formula), **and** the cell above the
   target contains no fluid (water, lava, or a waterlogged block). The
   actual light level above the target does not otherwise matter: grass
   spreads under glass, fences, torches, ice and slime blocks (light-filtering
   but not fluid), but a bottom slab / stair whose light-blocking face is
   against the dirt blocks it (JE).
5. A dirt block under a single snow layer that receives grass becomes
   **snowy** grass (snowy state derived from the block above at conversion).

Random tick rate context: JE default `randomTickSpeed = 3` — per game tick,
3 random positions per 16×16×16 section are ticked. A given block is
random-ticked on average once per 4096/(3·20) ≈ 68 seconds. Our sampler
already uses 3 per section (`zc-sim` `DEFAULT_RANDOM_TICKS_PER_SECTION = 3`)
but nothing consumes it yet (see §2).

### 1.5 Death / decay (random tick)

On random tick, if the grass block cannot survive it reverts to **dirt**
(snowy state irrelevant; result is plain dirt).

Survival test (the JE `SpreadingGrassBlock.canSurvive` shape, consistent
with the Wiki's wording): let `above` be the cell directly above.

```
survives  ⇔  rawBrightness(above) ≥ 4   OR   lightBlock(above) ≤ 2
dies      ⇔  rawBrightness(above) < 4   AND  lightBlock(above) > 2
```

- `rawBrightness` = max(sky light with time-of-day darkening, block light)
  in the cell above.
- `lightBlock` = how much light the covering block stops (0 for glass/air,
  1 for water, 2 for ice, 15 for opaque cubes; bottom slabs/stairs count as
  light-blocking on their solid face in JE).

Consequences, all matching the Wiki text: an opaque block on top kills it
(brightness above drops and lightBlock 15 > 2); deep water/ice stacks kill it
once brightness above falls below 4; a torch nearby (block light) keeps it
alive under an opaque cover only if the cell above itself reaches ≥ 4 —
note the cover cell is what is measured, so a fully opaque cover makes the
measured cell dark regardless of torches beside it. Snow layer on top does
**not** kill it by itself (snow layer lightBlock is low; instead it sets
`snowy=true`), but thicker snow (≥2 layers) does kill it on random tick,
per the Wiki snow article.

⚠️ Boundary wording: the Wiki prose says transparent covers kill grass when
light above is "four or below", while the formula above dies only below 4.
The formula is the long-standing JE implementation shape; the prose is a
simplification. Implementation must pick one and pin it with a test; this
report recommends the formula (`< 4` dies, `= 4` survives) and flags it as
the one number to re-verify against a live JE test before locking.

### 1.6 Snow interaction

- Snow layer / powder snow / snow block directly above → `snowy=true`
  (neighbor update, immediate). Removing it → `snowy=false`.
- Snowy rendering (JE): sides use `grass_block_snow` texture; top uses the
  normal grass top texture **without biome tint** (renders grey, normally
  hidden under the snow). Bottom is dirt as usual.
- Grass spreading into dirt under one snow layer produces snowy grass (§1.4).
- ≥2 snow layers above eventually kill it (§1.5).

### 1.7 Biome tinting

- The top texture (`grass_block_top`) and the side **overlay**
  (`grass_block_side_overlay`, the green fringe over the dirt side) are
  greyscale and multiplied by a per-position biome grass color. The dirt
  part of the side and the bottom are untinted. Color depends only on the
  block's location biome, not on how it was placed. Adjacent biomes blend
  (JE blends tint over a radius, default biome blend 2 → 5×5 samples).
- Color comes from a temperature/downfall colormap with per-biome overrides.
  Reference values (Wiki table): plains **#91BD59**, forest #79C05A,
  dark forest #507A32, jungle #59C93C, desert/savanna #BFB755,
  badlands #90814D, swamp #6A7039 (and #4C763C cold variant),
  cherry grove #B6DB61, pale garden #878D76, snowy plains #80B497,
  ocean #8EB971, mushroom fields #55C93F, meadow #83BB6D, taiga #86B783.
  Inventory sprite tint (temp 0.5, downfall 1.0): **#7CBD6B**.
- tints.json in the dump only carries the override biomes (badlands family,
  cherry grove, dark forest, swamp/mangrove, pale garden) with color 0 =
  "use colormap" for the rest — the colormap itself is not in the dump.

### 1.8 Other interactions (systems we mostly do not have yet)

| Interaction | Minecraft rule | Our system exists? |
|---|---|---|
| Sheep grazing | Sheep eats grass block → becomes dirt; sheared sheep regrows wool; babies graze more, mature 1 min faster per graze | No sheep entity — out of scope until entities wave |
| Hoe tilling | Hoe on grass → farmland | No items/tools/farmland — out of scope |
| Shovel flattening | Shovel on top/side with air above → dirt path, 1 durability | No items/dirt path — out of scope |
| Bone meal | On grass: grows short/tall grass, ferns (BE), flowers in area | No bone meal/plants — out of scope |
| Animal spawning | JE: animals occasionally spawn on grass with light ≥ 9 above (rare; most spawn with terrain) | Partial: our natural spawn uses surface rules, not grass-specific — note only |
| Passive mob AI | Passives wander toward grass blocks / light | No — out of scope |
| Enderman pickup | `enderman_holdable` | No enderman — out of scope |
| Composter | BE only: 30% +1 level. JE: not compostable | No composter — out of scope |
| Water above | Kills via light (§1.5) and blocks spread target (§1.4); grass itself is not waterloggable | Fluids exist; rule implementable in spread/decay |
| Piston | Pushable/pullable, moves as normal block; snowy state travels with it, then neighbor update re-derives snowy from new above-cell | Pistons exist; push already works for any normal block |
| Fire/lava adjacency | Not flammable, not ignited by lava | No fire system — record property only |

---

## 2. ZaCraftntion today

### 2.1 Registry (`crates/zc-registry/src/builtin.rs:364`, `lib.rs:164`)

- One state: `GRASS_BLOCK = BlockStateId(3)`, key `"zc:grass_block"`,
  `opaque_cube("zc:grass_block", 0.6, ToolTag::Shovel)` → opacity 15,
  emission 0, face_occlusion ALL, Opaque layer, FullCube, collision true,
  hardness 0.6, tool Shovel. **All of these already match Minecraft.**
- No `snowy` state. `BUILTIN_COUNT = 124` (ids 0..=123, append-only rule).
- `BlockDef` has no fields for: blast_resistance, drops/loot, tool tier /
  requires_correct_tool, flammability, friction, push_reaction, sound_group,
  map_color, random_tick, family, state_props — exactly the Phase 0 list in
  `docs/blocks/PHASE0-FOUNDATION.md`. Basics audit row: grass_block
  `0.6/0.6 | shovel | 15/15 | 0/0 | 2 states | match` — numeric core matches,
  state count 2 is Minecraft's, ours is 1.

### 2.2 Behavior (`crates/zc-behavior`)

- **Zero grass logic.** No spread, no decay, no snowy derivation.
  `scheduled_update` dispatches falling/redstone/TNT/piston/command/fluid
  only; `neighbor_changed` wakes scheduled-update blocks only.
- The random-tick sampler exists in `zc-sim`
  (`sample_random_ticks`, default 3/section, deterministic RNG) but is
  consumed only by tests/bench — the viewer composition root never calls it,
  and `zc-behavior` has no random-tick entry point. The plumbing is half
  built: sampler yes, dispatch no.
- Light is readable from behavior's allowed deps: `World::get_sky_light` /
  `get_block_light` (`zc-world/src/world.rs:229,280`). Caveat from the crate
  walk: `get_sky_light` returns 15 for unloaded chunks by design — spread/
  decay must gate on loaded chunks or grass at world edge behaves as if in
  full sun. Also stored sky light is the noon value; Minecraft's
  `rawBrightness` applies time-of-day darkening, which lives in the viewer
  (day_ticks), not in world/behavior. See blocker B2.
- TNT explosion destroys by hardness proxy (`hardness < 50`): grass 0.6 is
  destroyed, which coincidentally matches blast 0.6 behavior qualitatively,
  but for the wrong reason and with no drop.

### 2.3 Meshing / rendering / textures

- `zc-meshing/src/tiles.rs:100-104`: Up → `GRASS_TOP` (tile 3), Down →
  `DIRT` (tile 2), sides → `GRASS_SIDE` (tile 4). Correct face assignment
  for snowy=false.
- Tint: `tint_for_face` tags only the **top** face `TintChannel::Grass`
  (`tiles.rs:173`). The side tile is a pre-composited dirt+overlay PNG with
  tint disabled in pack.toml (`grass_side = false`), overlay baked at plains
  green. So side fringe never changes with biome — deviation from §1.7.
- Shader tint is one fixed color: sRGB ≈ (0.48, 0.78, 0.30) ≈ **#7AC74D**
  (`shader.wgsl` `tint_color` case 1) — not plains #91BD59, not inventory
  #7CBD6B, and identical in every biome. Vertex carries only a tint
  *channel* (2 bits in flags), no per-position color; meshing has no biome
  input; world stores no biome per column. See blocker B1.
- Faithful packs (`crates/zc-render/assets/packs/faithful-32x|64x`):
  `grass_top.png` = Faithful `grass_block_top` (greyscale, tint on — good),
  `grass_side.png` = composite of `grass_block_side` + plains-tinted
  `grass_block_side_overlay`. **No snowy tile in either pack.**
  Faithful source has exactly one snowy file per resolution:
  `grass_block_snow.png` (32×32 / 64×64, RGBA) — the snowy **side**. There
  is no separate snowy top file; JE reuses `grass_block_top` untinted.
- Atlas: 40 builtin tiles, 8×8 grid, 64-bit tint mask — adding 1 snowy
  tile (41) fits without atlas growth.

### 2.4 Terrain (`zc-terrain`)

- Grass is the Plains/Forest surface block (and gentle RockyHills),
  dirt subsoil 2–4 deep (`lib.rs:331`, `surface_block_with_context`).
  Desert = sand, Ocean floor = sand/gravel, coast = sand. No snowy biome,
  no snow placement, so terrain never needs snowy=true today.
- Trees only spawn on grass/dirt; trunk converts grass under it to dirt
  (matches Minecraft oak behavior) — `features.rs:522,600`.
- Biome is a pure function of (seed, x, z) inside terrain; it is **not**
  stored in the world, so render/behavior cannot ask "what biome is this
  column" after generation, and player-placed grass far from spawn has no
  biome answer at all. See blocker B1.

### 2.5 Mining / drops / items

- Creative instant-break only (`zc-sim` interaction, 5-tick cooldown);
  hardness is recorded but does not drive break time; no drops, no item
  entities for blocks, no Silk Touch, no tools in hand. Grass is in the
  hotbar (slot 1) and placeable; `/setblock`/`/fill` resolve `grass_block`
  by key. So §1.3 is entirely unimplemented, as for every block — this is a
  Phase 0 / survival-systems gap, not grass-specific.

---

## 3. Gap table

Severity: **H** = visible wrong behavior in normal play today;
**M** = wrong in reachable situations / blocks parity sign-off;
**L** = cosmetic, future-system, or record-only.

| # | Property / behavior | Minecraft | Ours | Severity |
|---|---|---|---|---|
| 1 | Hardness 0.6, opacity 15, emission 0, full cube, collision, shovel | as §1.1 | identical | — match |
| 2 | `snowy` state | 2 states, derived from snow above | 1 state, no snow blocks exist | M (needs snow block first) |
| 3 | Spread to dirt | random tick, light ≥9 above source, 4 tries in 3×5×3, target survival + no fluid above | absent | **H** |
| 4 | Decay to dirt | random tick, dies if brightness above <4 and cover lightBlock >2 | absent (grass lives forever under stone/water) | **H** |
| 5 | Random tick dispatch | 3/section/tick, all randomly-ticking blocks | sampler exists in zc-sim, never called by viewer, no behavior entry point | **H** (blocks #3/#4 and leaves decay etc.) |
| 6 | Biome tint, top | per-position biome color, blended | one fixed #7AC74D everywhere | M |
| 7 | Biome tint, side overlay | overlay tinted per biome, dirt part not | overlay baked plains-green into composite tile, tint off | M |
| 8 | Snowy textures | side `grass_block_snow`, top untinted grey | not in packs, no tile id | M (with #2) |
| 9 | Blast resistance 0.6 | explosion model uses resistance | no field; TNT hardness proxy destroys it anyway | L for grass, H schema-wide |
| 10 | Drops: dirt / Silk Touch grass | loot table | no drops at all | M (survival system, all blocks) |
| 11 | Break times per shovel tier | 0.9s hand … 0.1s gold | creative instant | M (survival system, all blocks) |
| 12 | Friction 0.6 / speed / jump 1.0 | defaults | physics has no per-block friction; effective behavior ≈ default | L (record in schema) |
| 13 | Push reaction NORMAL | piston push/pull | pistons push it (generic) | — match in effect |
| 14 | Flammable No / lava-ignite No | property | no fire system, no field | L record-only |
| 15 | Map color 7 PLANT | maps | no maps, no field | L record-only |
| 16 | Sound group `grass` | break/place/step/hit/fall | no audio, no field | L record-only |
| 17 | Tags (`animals_spawnable_on`, `enderman_holdable`, …) | data-driven tags | no tag system | L until consumers exist |
| 18 | Sheep/hoe/shovel/bone-meal/enderman interactions | §1.8 | systems absent | L out of scope now |
| 19 | Animal spawn on grass light ≥9 | JE passive spawning | our spawn is surface-based, not grass/light-gated | L |
| 20 | Terrain placement | biome surface rules, snowy biomes get snow+snowy grass | plains/forest/rocky grass, no snow biome | L (terrain scope, not block parity) |

---

## 4. Parity plan

Dependency order. Owners respect the crate rules: behavior/commands →
registry+world only; additions modify the single owning engine.

### Step 0 — Phase 0 schema fields this block needs (zc-registry)

From the already-approved Phase 0 table, grass consumes:
`blast_resistance: f32 = 0.6`, `random_tick: bool = true`,
`flammability: (0,0)`, `friction: f32 = 0.6`, `push_reaction: Normal`,
`sound_group: Grass`, `map_color: 7 (Plant)`, `drops: loot ref`
(dirt; silk-touch → self), `family: SpreadingGrass` (or a generic
`spread_target` relation — see Step 2), `state_props: [snowy: bool]`.
Grass must not get bespoke fields; if Phase 0 has not landed when grass is
implemented, land these fields generically for all 124 states in the same
change (generated table), not grass-only.

### Step 1 — snowy state (zc-registry, zc-meshing, zc-render packs)

1. Append one state id: **`GRASS_BLOCK_SNOWY = 124`** (next free id;
   `BUILTIN_COUNT` 124 → 125). Existing id 3 keeps meaning snowy=false
   forever (append-only rule; saves/replays/import mapping unaffected).
   Key: `"zc:grass_block_snowy"` following the existing variant-key
   convention (cf. `zc:oak_slab_top`, `zc:redstone_lamp_lit`); the
   `state_props` table records it as grass_block[snowy=true] for
   command/import mapping. Alternative considered: same key with property
   table only — rejected, every current variant has its own key and
   save format stores keys.
2. Def identical to id 3 (opaque cube, 0.6, shovel).
3. New tile id **41 `GRASS_SIDE_SNOWY`** (`BUILTIN_TILE_COUNT` 40 → 41,
   fits 8×8 atlas and 64-bit tint mask). `tile_for_face(124, _)`:
   Up → `GRASS_TOP`, Down → `DIRT`, sides → `GRASS_SIDE_SNOWY`.
   `tint_for_face(124, Up)` → `TintChannel::None` (JE untinted grey top);
   sides None (snow texture is pre-colored).
4. Faithful assignment (both packs, same mapping):
   - `tiles/grass_side_snowy.png` ← Faithful `grass_block_snow.png`
     (32×32 from f32 source, 64×64 from f64 source), verbatim.
   - Top reuses existing `grass_top.png` (Faithful `grass_block_top`);
     no new file. pack.toml: add tile line; tint: `grass_side_snowy = false`
     (pre-colored); `grass_top` tint stays on (the untinted snowy top is
     achieved by meshing not tagging the channel, not by pack tint).
   - CREDITS.md in each pack: add grass_block_snow to the tile list.
5. Snowy derivation lives in **zc-behavior** neighbor-update path, but it
   can only activate once a snow layer / snow block / powder snow state
   exists to sit above. Until then id 124 is reachable via
   `/setblock grass_block_snowy` and preview, and derivation code is
   written against a registry predicate `is_snow_cover(state)` that
   returns false for all current states. Do **not** fake it with an
   unrelated block. When snow lands: on any edit at pos, if block below
   is grass (either state), set it to 124 if above is snow-cover else 3 —
   immediate, in the same edit outcome, no schedule delay (Minecraft
   neighbor update). Piston moves: after a move, re-derive for moved
   grass and for grass under the vacated/occupied cells.

### Step 2 — spread + decay (zc-behavior, new module `spreading.rs`)

Family-level, not grass-hardcoded: mycelium and podzol are the same
`SpreadingGrassBlock` family in Minecraft (podzol does not spread in JE —
actually podzol/mycelium: mycelium spreads like grass, podzol does not;
encode per-family parameters: `spreads: bool`, `spread_target: dirt`,
`result_state`, `snowy_result_state`). For now one family instance: grass.

API: `BehaviorEngine::random_tick(&mut self, world, registry, pos, rng) -> BehaviorOutcome`
— behavior owns the rule, caller (viewer/composition, later zc-game) owns
sampling and applying edits/relight/remesh exactly as with scheduled
updates. RNG must be passed in / owned deterministically (behavior is
currently deterministic and RNG-free; add a seeded RNG field to
BehaviorEngine or take `&mut dyn FnMut() -> u32` — recommend a small
SplitMix64 field seeded from world seed at construction, matching
zc-entities precedent; determinism tests then pin sequences).

Algorithm per random tick on grass (id 3 or 124):

```
above = pos + (0,1,0)
if !can_survive(world, registry, pos):        # decay
    edit pos -> DIRT; return
if brightness(world, above) < 9: return        # source gate
repeat 4 times:
    target = pos + (rand(-1..=1), rand(-3..=1), rand(-1..=1))
    if world.get_block(target) == DIRT
       and can_survive(world, registry, target)
       and fluid_kind(world.get_block(target+up)) is none:
           edit target -> (is_snow_cover(above target) ? 124 : 3)

can_survive(pos):
    above_state = world.get_block(pos+up)
    brightness(above) >= 4 || opacity(above_state) <= 2
brightness(cell) = max(sky_light(cell) - sky_darkening, block_light(cell))
```

Notes / exactness decisions:
- `opacity` is our registry field; Minecraft `lightBlock` for slabs/stairs
  is face-dependent. Our oak slabs have opacity 0 with NEG_Y/POS_Y face
  occlusion — a bottom slab above dirt would pass `opacity <= 2` and grass
  would spread under it, where JE blocks it. Fix within existing data:
  treat cover as light-blocking if `opacity > 2` **or** its face_occlusion
  includes the Down face (bottom slab NEG_Y? verify which mask bit is the
  underside) — encode as `light_block_down(state)` helper in zc-behavior
  reading registry only. Pin with test.
- Unloaded chunks: if pos or target chunk unloaded, skip (never trust the
  sky=15 unloaded default). `is_loaded_in_bounds` already exists in behavior.
- Edits go through `BehaviorOutcome` like every other behavior; caller
  relights/remeshes. Spread conversion dirt→grass changes opacity 15→15,
  no light change; decay likewise. Snowy flips likewise. Cheap.
- Coarse/rooted dirt: when those blocks exist they are simply not `DIRT`,
  so the target check already excludes them. No code change needed then.

### Step 3 — wire random ticks into the game loop (viewer now, zc-game later)

Per sim tick: `sim.next_random_ticks(&loaded_chunks)` (3/section default =
JE randomTickSpeed 3), for each position look up state; if
`registry.def(state).random_tick`, call `behavior.random_tick(...)` and
apply outcome edits through the same path as scheduled updates. This is
composition-root work; when `zc-game` exists it moves there unchanged.
Cost: 25 chunks × 16 sections × 3 = 1,200 samples/tick, almost all air/
stone rejected by one registry lookup — negligible; bench exists
(`bench_sim` random-tick sampling).

### Step 4 — biome tint (see blocker B1 for the redesign decision)

Minimum parity step (no architecture change): change shader grass tint to
plains **#91BD59** so the common case is exact, and re-bake side overlay
composite at #91BD59 instead of current plains-ish bake (verify current
bake color when implementing). Full parity needs B1.

### Step 5 — drops/mining (survival systems, not grass-specific)

When loot/mining lands: grass loot = dirt ×1, Silk Touch → grass_block ×1
(snowy state never drops as snowy); break time from hardness 0.6 with
shovel multipliers wood 2 / stone 4 / copper 5 / iron 6 / diamond 8 /
netherite 9 / gold 12, hand divisor giving 0.9 s. Record now in schema
(Step 0), implement with the survival wave. Explosion drop decay likewise.

### Tests to add (exact assertions)

zc-registry:
- `GRASS_BLOCK == 3`, `GRASS_BLOCK_SNOWY == 124`, `BUILTIN_COUNT == 125`;
  both defs: hardness 0.6, opacity 15, emission 0, FullCube, collision,
  Shovel; keys distinct; state_props maps 124 → grass_block[snowy=true].

zc-meshing:
- tile_for_face(124): Up=GRASS_TOP(3), Down=DIRT(2), 4 sides=41.
- tint_for_face(124, Up) == None; tint_for_face(3, Up) == Grass;
  tint_for_face(3, sides) == None (until B1 overlay work).

zc-behavior (deterministic seeded RNG; construct small worlds):
- Decay: grass with stone above, brightness above 0 → dirt after 1 random
  tick. Grass with glass above, brightness 15 → survives 100 ticks.
  Grass with water above and brightness above = 3 → dirt; = 4 → survives
  (pins the §1.5 boundary). Grass under bottom oak slab, brightness 0 →
  dirt (face-occlusion rule). Grass in unloaded chunk → no edit.
- Source gate: grass brightness above = 8, dirt adjacent eligible →
  no conversion in 100 ticks; = 9 → conversion occurs.
- Spread geometry: dirt at (+1,+1,0), (−1,−3,+1) eligible → eventually
  converts; dirt at (0,+2,0) and (2,0,0) and (0,−4,0) never converts in
  1,000 ticks. Max 4 conversions per tick (surround with eligible dirt,
  assert edits ≤ 4 and each edit dirt→grass).
- Target rules: dirt with water above never converts; dirt with glass
  above converts; dirt with bottom slab above never converts; coarse
  dirt placeholder (use stone until coarse exists — skip) — assert only
  DIRT converts (stone/sand adjacent never change).
- Snowy: with a test-only snow-cover predicate stub… (defer until snow
  block exists; then: place snow layer above grass → 124 same tick;
  remove → 3; spread into dirt under snow layer → 124; 2 snow layers →
  decay to dirt).
- Determinism: same seed + same world → identical edit sequence over
  500 random ticks (hash compare), matching project determinism rule.

zc-render:
- Both Faithful packs load with tile 41 present, replaced_count +1,
  grass_side_snowy pixel sample equals source grass_block_snow corner/
  center pixels at 32 and 64; tint mask bit 41 set (untinted).

Viewer/integration (manual or scripted): cover grass with stone, wait —
turns dirt; dirt patch next to grass in daylight fills in; at night
without torches spread stalls (needs B2 sky darkening to be true).

---

## 5. Architecture blockers

### B1 — No per-position biome tint (blocks §1.7 full parity)

Today: vertex carries a 2-bit tint *channel*; shader maps channel → one
fixed color; meshing input is a section snapshot with no biome data; world
stores no biome; terrain biome is a pure function not persisted; side
overlay is baked into the tile. Minecraft needs a color per block position
(top + side overlay), blended across biome borders.

Alternatives:
- **A. Per-vertex RGB tint** (Minecraft's own approach): meshing takes a
  biome-color provider `fn(BlockPos) -> [u8;3]` (grass/foliage/water
  channels), writes tint RGB into the vertex (needs vertex format change:
  28 B vertex has flags+light packed; add 3 B tint + pad → 32 B, or steal
  bits). Side overlay becomes a second quad layer or alpha-blended overlay
  pass — bigger meshing change; simpler: keep composite side tile but
  generate it untinted-greyscale-overlay-over-dirt is impossible in one
  tile (dirt part must not tint). Real fix: two quads for grass sides
  (dirt side + overlay cutout quad), exactly like MC model. Cost: medium —
  vertex format + meshing signature + biome provider + terrain must expose
  biome_at(x,z) as a pure function callable from meshing (it already is
  pure inside terrain; needs public API and seed plumbing into meshing,
  which currently depends on registry+world only — biome provider as a
  trait/callback avoids a terrain dependency), plus biome blend sampling.
  Also fixes leaves/water tint properly later.
- **B. Biome stored per column in world** (u8 per column, saved): meshing
  reads snapshot biome; player-placed blocks inherit column biome like MC.
  Cost: world format + save format + streaming seam changes; still needs
  per-vertex color to reach the shader. More invasive than A, more
  Minecraft-faithful for edited/imported worlds.
- **C. Status quo + exact plains color** (Step 4): zero architecture cost,
  wrong color in forest/desert/etc. and side fringe fixed. Acceptable
  interim only.

Recommendation: **C now** (one-line shader + re-bake), **A in the wave that
adds multiple biomes with distinct grass colors** (snowy/desert/jungle
terrain), designed once for grass+foliage+water. B only if imported worlds
(Anvil) need stored biomes anyway — decide then, A works with either source.

### B2 — No time-of-day sky darkening in light model (blocks exact §1.4/§1.5)

Stored sky light is static (noon). Minecraft brightness subtracts sky
darkening at night (up to 11), which is why spread stalls at night and
uncovered grass can die in moonlight under water. Our behavior layer
(registry+world deps) cannot see day_ticks (viewer-owned).

Alternatives:
- **A.** Pass `sky_darkening: u8` (0..=11) into `random_tick` from the
  composition root, computed from day_ticks. One parameter, no crate
  changes. Behavior stays pure/testable. **Recommended.**
- **B.** Move day cycle into zc-sim/world state. Larger refactor, touches
  save/replay; do it when zc-game composition root is built, then A’s
  parameter is fed from there.

Until A lands, spread/decay use stored light = permanent noon: decay still
works under opaque covers (brightness 0), spread works at night — a visible
deviation to record, not paper over.

### B3 — Random-tick dispatch does not exist (blocks §1.4/§1.5, leaves decay, crops…)

Sampler exists (zc-sim), consumer does not. This is not a redesign, just
the missing composition wiring + behavior entry point (Steps 2–3). Flagged
because every future randomly-ticking block (leaves, crops, fire, ice)
needs the same seam; build it once here, generically, gated by the
`random_tick` schema flag — not grass-special-cased in the viewer.

### B4 — Schema cannot express drops/blast/etc. (Phase 0, already planned)

`BlockDef` lacks the fields in Step 0. Already designed in
PHASE0-FOUNDATION.md; grass adds no new field beyond that table. The
`&'static str` key limitation does not block grass (both keys are static);
it blocks runtime datapack/import placeholder blocks later — not this block.

### Non-blockers (checked)

- State id space: u16, next id 124, fine. Atlas: tile 41 of 64, fine.
- Behavior deps: spread/decay need registry+world+light getters only —
  fits. RNG: needs a home (Step 2), small.
- Save/replay: new state id flows through key-based palette automatically;
  old saves unaffected. Commands: key resolution automatic; property
  syntax `grass_block[snowy=true]` needs state_props (Phase 0) — until
  then `grass_block_snowy` key is the spelling.

---

## 6. Open questions for owner

1. **Tint scope now:** plains-exact fixed color (Step 4, cheap) and defer
   per-biome tint to the multi-biome wave (B1-A), or pull per-vertex tint
   forward now? Recommendation: defer; our 5 biomes would mostly show
   plains/forest/desert differences, forest #79C05A vs plains #91BD59 is
   subtle, desert has no grass surface anyway.
2. **Snowy state before snow exists:** allocate id 124 + tile + textures
   now (reachable via setblock/preview, derivation dormant), or wait until
   the snow/ice family wave so it lands complete? Recommendation: allocate
   now — ids are append-only and cheap, and the preview sheet can show the
   snowy variant for approval with this block.
3. **Decay boundary:** encode `brightness < 4` dies (formula, §1.5) vs Wiki
   prose `≤ 4`. Recommendation: formula; verify once in JE if doubt.
4. **Spread speed feel:** JE rate (3/section, ≈68 s mean per block, 4 tries)
   is slow by design. Keep exact JE numbers (parity program) or expose
   randomTickSpeed as a setting from day one? Recommendation: exact JE
   default, setting later with gamerules.

---

## 7. Size estimate

- Step 0 fields for grass row only: rides on Phase 0 (not counted here).
- Step 1 snowy state+tile+packs: **S** (~0.5 day incl. tests).
- Step 2 spreading module + tests: **M** (~1 day; algorithm small, test
  matrix is the bulk).
- Step 3 random-tick wiring: **S** (~0.5 day incl. bench check).
- Step 4 plains tint exact: **XS**.
- B1-A per-biome tint (deferred): **L** (vertex format + meshing + biome
  provider + overlay quads), shared by leaves/water.
- Total for grass parity excluding Phase 0, drops/mining, and B1-A:
  **≈2 days**, most of it tests.
