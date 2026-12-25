# mangrove_roots — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json` + `blockCollisionShapes.json`, local dump), Minecraft
Wiki (Mangrove Roots / Fire / Fluid / Waterlogging, fetched
2026-12-25), `mangrove_log.md` + `mangrove_propagule.md` (siblings),
our code at HEAD `12f4494` (registry 209 states, atlas 81/256 tiles).
Headline: this is the programme's purest "looks non-full, behaves
full" block. The model is a see-through lattice of root tendrils and
light filtering is only 1, yet collision and targeting are the
complete unit cube, mobs spawn on it, redstone conducts through it
(even waterlogged), and entities inside it do not suffocate. It is
waterloggable despite being a full block, and in Java the contained
source does **not** flow out of any face. It is not a log for any
consumer that matters: no planks, no charcoal, no leaf-decay anchor,
no campfire/smoker log slot, no axe-strip — but it is furnace fuel
(300 ticks) and compostable (30%). Nothing of it exists in
ZaCraftntion today, and the two systems it forces — real waterlogging
mechanics and a schema-level redstone-conductor flag — are worth more
than the row itself.

## 1. Minecraft spec

### 1.1 Identity and static properties (26.1 dump + Wiki)

`minecraft:mangrove_roots`, block id 58, **2 states** (163–164):
`waterlogged ∈ {false, true}`, default false. One item, stack 64,
renewable (propagule-grown trees; also trial-chamber entrance rooms
and mangrove swamp generation).

| Property | Value |
|---|---|
| Hardness / blast | **0.7 / 0.7** |
| Tool | `mineable/axe`, **no correct-tool requirement** — drops itself by hand or any tool |
| Light | emission 0, **filterLight 1** (partial transparency, −1 per block) |
| Collision / outline | **full unit cube** `[0,0,0]–[1,1,1]` (collision-shape dump shape 1, same as stone) |
| Model | full-cube faces with cutout lattice textures: `mangrove_roots_side` ×4, `mangrove_roots_top` top (bottom reuses top `[verify model json]`) |
| Map colour | **34 PODZOL** (same as mangrove bark — correct, not a copy error) |
| Sound | dedicated `mangrove_roots` sound type (not generic wood) |
| Note-block instrument | bass (JE) |
| Push reaction | NORMAL — pistons push/pull it; it does not pop like leaves |
| Friction | 0.6 (default) `[verify]` |
| Mob spawn | **mobs spawn on top** in JE (MC-260628, WAI) |
| Suffocation | **none** — players/mobs inside the cell do not suffocate, despite full collision |
| Redstone | **conducts** — power passes through and strongly/weakly powers neighbours, dry or waterlogged; unusual for a transparent block (copper grates do not) |
| Flammable | ignite **5** / burn **20** (planks class, Wiki Fire table), catches from lava; waterlogged state is non-flammable like all waterlogged blocks |
| Fuel | **300 ticks** (15 s, smelts 1.5) |
| Compost | **30%** to raise composter level by 1 |
| Tags | `mineable/axe`, `mangrove_roots_can_grow_through`, `mangrove_logs_can_grow_through`. **Not** `#logs`, not `#logs_that_burn`, not `#mangrove_logs` (that tag is exactly the 4 log-family variants) `[verify tag dump]` |

Break times (hardness 0.7, harvestable by hand): hand 21 ticks
(1.05 s), wooden axe 11 (0.55), stone 6 (0.3), copper 5 (0.25),
iron 4 (0.2), diamond/netherite 3 (0.15), gold 2 (0.1). Silk Touch /
Fortune: no effect (self-drop already). Explosion: blast 0.7, JE
drop decay 1/power; the waterlogged state shares the water source's
explosion resistance in practice `[verify exact ray rule]`.

### 1.2 The shape paradox — three shapes, three answers

There are no non-full boxes anywhere in this block; the lattice is
purely texture alpha on cube faces:

- **Render**: 6 full faces, cutout alpha, face-culling like leaves
  (internal faces between adjacent roots culled; faces against
  opaque neighbours culled). You see through the gaps in the
  texture, not through missing geometry.
- **Collision + targeting/outline**: the whole cube. You stand on
  it, pathfinding treats it as solid, the selection box is the cube,
  and you cannot slip between tendrils. Any implementation that
  reaches for `BlockShape::NonFull` with inset boxes (torch/lantern
  pattern) is wrong in movement, raycast, falling-block support,
  and wire support simultaneously.
- **Light/sight**: filterLight 1 and no face occlusion, like leaves.
  A stack of roots dims light by 1 per block; sky light does not
  stop. It is not sight-opaque.

Consequences that fall out of "full cube + transparent": it supports
redstone wire/torches and falling blocks (full top face), it is a
valid mob-spawn surface, and it conducts redstone — while glass and
leaves, the other transparent full cubes, do none of the last two
the same way (glass: no spawn, no conduction; leaves: no spawn, no
conduction). Roots are the exception row in every derivation table
that infers behaviour from opacity or render layer.

### 1.3 Waterlogging — full-block rules

- Placed into a **water source** → `waterlogged=true`, source
  preserved in the cell. Placed into flowing water → dry, flow
  replaced `[verify]`. Water bucket on dry roots waterlogs them;
  empty bucket on waterlogged roots removes the water, roots stay.
- The contained source **does not flow out** in JE: full
  waterloggable blocks (roots, leaves, copper grates) stop source
  spread from every face (Wiki Fluid). This is the opposite of
  slabs/stairs, which leak from non-full faces. It also cannot feed
  infinite-source generation through any face.
- Breaking waterlogged roots leaves a **water source** behind.
  Flowing water never washes roots away (not replaceable, not in
  `washed_away_by_fluids`).
- The cell is a water medium: entities in it swim/breathe as in a
  source, aquatic mobs can be placed inside, lava contact follows
  water-source rules (cobblestone/obsidian formation) without
  destroying the roots `[verify exact contact matrix]`.
- Piston push/pull normally **removes** the waterlogged state (the
  water vanishes; short-pulse sticky spit-out is the exception that
  retains it) — general JE waterlogging rule.
- Rendering: the water is visible through the lattice gaps (fluid
  surface/inside faces render with the block), tinted per biome.

### 1.4 What roots are not — negative identity

- **No planks**: roots/muddy roots are excluded from the mangrove
  log→planks group (mangrove_log §1.3). Adding them to a species
  any-of group is the mangrove recipe trap.
- **No charcoal**: smelting input is log/wood/stripped variants
  only; roots burn as fuel but do not smelt into charcoal.
- **No leaf anchor**: not in `#logs`, so leaves beside roots only
  still decay. This is the negative test that distinguishes a real
  `is_log` predicate from "any mangrove wood".
- **No axe-strip**: axe is only the mining tool; right-click does
  nothing special.
- **No plant support**: plain roots are not in
  `#supports_vegetation` / `#supports_mangrove_propagule` — saplings
  and propagules cannot be planted on them (muddy mangrove roots
  can; the support list names muddy roots, clay, mud, soils — never
  plain roots) `[verify tag dump]`. Full top face still supports
  wire, torches, falling blocks, and mob spawns; plant support is a
  tag, not a shape consequence.
- **No decay/support requirement**: player-placed roots float
  forever; removing the trunk above does not affect them. They are
  not leaves and not a plant block.
- **Crafting**: exactly one recipe consumes them — shapeless
  **1 mud + 1 mangrove_roots → 1 muddy_mangrove_roots**
  (dump-verified). Nothing crafts roots themselves.

### 1.5 Generation and the tree

Natural roots come only from mangrove trees (swamp generation,
propagule growth, trial-chamber entrance decoration). The root
placer spreads up to 5 blocks horizontally from the trunk base,
seeking solid ground up to 11 below in a 9×9 area; cells in water
are written `waterlogged=true`, cells passing through mud become
`muddy_mangrove_roots` instead, mud does not count as landing-solid,
and air roots are allowed (mangrove_log §1.4, propagule §1.6 for the
full feature spec and its `[verify]` parameter list). Roots are in
both grow-through tags, so a second mangrove can grow through an
existing root system. Exact placer parameters are Mojang
configured-feature data — do not guess them.

## 2. ZaCraftntion today

- **Absent entirely**: no registry row, item, tile, pack entry, or
  recipe. Neighbours that exist: `mangrove_planks` (180, creative
  only), standing `mangrove_propagule` (199/203). No mangrove
  log/leaves, mud, muddy roots, or clay anywhere in `crates/`.
  Registry 209 states, atlas 81/256 — allocation need is **2 states,
  1 item, 2 tiles**, no capacity issue, no ids claimed here.
- **The def shape is expressible today**: oak leaves already prove
  the combination — `opacity: 1`, `face_occlusion: NONE`,
  `RenderLayer::Cutout`, `BlockShape::FullCube`, `has_collision:
  true` (`leaves_def`, builtin.rs). Roots = leaves def with
  hardness 0.7, `ToolTag::Axe`, and different props. Meshing already
  culls same-id cutout internal faces and faces against occluding
  neighbours (`should_emit_face`, mesher.rs); physics already gives
  FullCube the unit collision/targeting box (shapes.rs); lighting
  transfer `max(1, opacity)` gives the −1-per-block rule; viewer
  suffocation requires `opacity >= 15`, so roots correctly never
  suffocate; falling-block support accepts FullCube (falling.rs).
- **Two derivations break on this row**:
  1. `apply_minecraft_props` derives `spawn_surface = has_collision
     && shape == FullCube` — roots get `true`, which is **correct**
     here (unlike leaves, which need their explicit override). The
     trap is copying the leaves props arm wholesale and inheriting
     `spawn_surface = false`, push Destroy, and flammability 30/60.
  2. `is_redstone_conductor` (redstone.rs:47) requires
     `RenderLayer::Opaque` — a Cutout roots row would **not conduct**,
     the exact behaviour Wiki calls out as notable. Glass/leaves
     non-conduction is currently encoded by render layer, so there
     is no schema field to say "transparent but conducts". This
     needs a `BlockProps` flag (see §4.1), not a roots special case
     in redstone.rs — copper grates, mud bricks variants, and other
     transparent conductors/non-conductors queue behind it.
- **Waterlogging is inert metadata**: oak leaves carry a
  waterlogged axis that placement never sets, decay ignores (goes
  to air, recorded deviation), and no engine reads. `fluid_kind`
  recognises only the 8 water + 4 lava fluid states; `zc-physics`
  medium, `zc-behavior` fluid spread/contact, and sim placement
  (replaceable check replaces water with the placed block) all
  assume one block per cell with no contained fluid. There are no
  buckets. A roots row shipped now would have a decorative
  `waterlogged` state that cannot be entered, left, seen, or swum
  in — in the one biome where every natural root below the waterline
  uses it.
- **Item side**: `ItemDef.fuel_ticks` exists (roots = 300 via
  `fuel_block`), but there is no furnace to burn it, no
  `compost_chance` field and no composter, no fire engine to consume
  ignite/burn odds (fields exist in `BlockProps`), no audio engine
  and no `SoundGroup::MangroveRoots` variant (enum has Wood,
  BambooWood, CherryWood, Deepslate…), no note-block instrument
  field. `LOGS` recipe group is oak-only today; leaves anchor is
  `oak_log_family` only (leaves.rs:28) — roots correctly do not
  anchor today by absence, and must keep not anchoring after the
  descriptor `is_log` lands.
- **Textures**: Faithful `mangrove_roots_side.png` +
  `mangrove_roots_top.png` present unbundled in f32 (32×32) and f64
  (64×64), each with `.mcmeta` `dark_cutout` mipmap strategy (not
  animation — static tiles; our atlas ignores mipmap strategy,
  cutout dilation fringe is the known risk). No tint (pre-coloured).
- **Terrain/tree**: 5 biomes, oak only, no mangrove swamp, no root
  placer, propagule growth stalls at stage 1. No survival source
  until the mangrove cluster lands; creative/give first.

## 3. Gap table

| # | Gap | MC | Ours | Sev |
|---|---|---|---|---|
| 1 | Existence | 2 states + item + 2 tiles | nothing | **High** for this block; S as data |
| 2 | Shape paradox | full collision/targeting/spawn/conduction, filterLight 1, cutout lattice | def expressible (leaves precedent); spawn derivation correct by luck | Medium — clone-from-leaves trap (spawn/push/flammability) |
| 3 | Redstone conduction | conducts dry + waterlogged | `is_redstone_conductor` requires Opaque layer → Cutout roots would not conduct | **High**, architectural: needs schema flag |
| 4 | Waterlogging mechanics | source contained, no outflow (JE), bucket in/out, break leaves source, swim medium, lava contact, piston dry-out | inert leaves axis only; placement replaces water; no buckets | **High** — load-bearing in its biome |
| 5 | Waterlogged rendering | water visible through lattice, biome tint | one tile/face, no fluid overlay pass | Medium |
| 6 | Negative identity | no planks/charcoal/anchor/strip/plant-support | absent = correct today; descriptor/recipe work could break it | Medium — negative tests required |
| 7 | Muddy-roots recipe | mud + roots → muddy roots | no mud, no muddy roots, no recipe | Medium — cluster sequencing |
| 8 | Fuel 300 / compost 30% / fire 5-20 | yes | fuel field only; no furnace/composter/fire | Medium, shared |
| 9 | Sound type + instrument | dedicated `mangrove_roots`, bass | no variant, no audio, no instrument field | Low, shared |
| 10 | Tree feature + swamp | root placer ≤5 out/≤11 down, mud→muddy, submerged waterlogged | no placer/biome/mud | **High** for survival loop; propagule §4 owns it |
| 11 | Mining/loot/piston/blast | §1.1 | engines done, data-driven (break ticks exact by formula) | Low — data entry |

## 4. Parity plan (dependency-ordered)

### 4.1 Schema first (small, shared)

1. `BlockProps.redstone_conductor: bool` — default derived as today
   (full cube + collision + opaque layer), explicit overrides:
   roots `true` despite Cutout; lamps/pistons/TNT/command stay
   `false` via the existing exclusion list or explicit false.
   `is_redstone_conductor` reads the flag + exclusions, never the
   render layer. Regression: glass/leaves/slabs still non-conductors,
   stone still conductor, roots conductor in both states.
2. `SoundGroup::MangroveRoots` variant (data now, audio later) —
   same pattern as BambooWood/CherryWood/Deepslate. Interim `Wood`
   is acceptable only if recorded as debt; the variant is one line.
3. Waterlogging identity in registry: `waterlogged_state(id) ->
   Option<BlockStateId>` / `is_waterlogged(id)` helpers covering
   roots + leaves (+ propagule/slab/stairs later), so fluid, sim,
   physics, and meshing ask one question. Keys follow the leaves
   convention: `zc:mangrove_roots` (dry) and
   `zc:mangrove_roots/waterlogged`.

### 4.2 The row — S, data entry

1. Registry: 2 states via a `roots_def` (leaves-def shape:
   opacity 1, occlusion NONE, Cutout, FullCube, collision true,
   hardness 0.7, Axe). Props arm explicit, **not** the leaves arm:
   blast 0.7, map 34, sound MangroveRoots, ignite/burn **5/20 dry,
   0/0 waterlogged** (per-state props), push Normal,
   `spawn_surface = true`, `sight_opaque = false`,
   `redstone_conductor = true`, drop `zc:mangrove_roots` both
   states, requires_correct_tool false, replaceable false.
2. Item: `fuel_block("zc:mangrove_roots", dry_state, 300)`, stack
   64. Creative inventory lists the dry state only (waterlogged
   hidden like leaves variants).
3. Tiles: `mangrove_roots_side` + `mangrove_roots_top` into
   faithful-32x/64x + pack.toml (License v4 hygiene); tile_for_face:
   Up/Down → top `[verify bottom]`, sides → side. No tint.
4. Recipe (when mud + muddy roots land): shapeless
   `mud ×1 + mangrove_roots ×1 → muddy_mangrove_roots ×1`,
   `needs_table: false`. Roots must **not** join any log/planks
   any-of group — negative test alongside mangrove_log §4.5.

### 4.3 Waterlogging slice (the real work, shared with leaves/propagule)

Minimum honest slice, general mechanism not roots code:

1. Placement context: sim `try_place` sees the target cell's
   existing state; placing a waterloggable block into a water
   **source** writes its waterlogged state instead of replacing;
   into flowing water writes dry. (Propagule standing placement and
   leaves inherit this.)
2. Fluid identity: `fluid_kind`/`fluid_state` answer water-source
   for waterlogged states, with a **flow-face mask** — roots/leaves
   (full faces) expose no outflow faces in JE; future slabs/stairs
   expose non-full faces. Fluid spread, infinite-source generation,
   and lava contact consume the mask; contained source never spreads
   from roots and never feeds source generation.
3. Break/destroy: removing a waterlogged block leaves `WATER`
   source (mining, explosion, piston-pop paths); decay of
   waterlogged leaves likewise (closes the recorded leaves
   deviation).
4. Medium: physics medium query treats waterlogged cells as water
   (swim, drag, drowning, lava-damage exclusion); entity placement
   inside allowed.
5. Buckets: water bucket use on dry waterloggable → waterlogged
   (bucket empties); empty bucket on waterlogged → dry + water
   bucket. Needs the tool-use-on-block generalisation already queued
   (strip/hoe/shovel/bone-meal/brush) — bucket is another row.
6. Piston: pushed/pulled waterlogged block arrives dry (state
   rewritten during move); short-pulse spit-out retention is a
   recorded deferral unless piston timing work covers it.
7. Rendering: secondary fluid pass drawing water inside waterlogged
   full-cube cutout blocks (surface + inside faces, biome tint when
   tint lands); until then waterlogged roots look dry through the
   lattice — visible deviation, recorded.

Shipping the row (§4.2) before this slice is defensible creative-first
**only** if the waterlogged state is unreachable-but-reserved and the
report says so; shipping it reachable-but-inert (e.g. `/give` /
setblock into water silently drying) repeats the leaves deviation in
a block whose natural form is half-submerged. Owner call §6 Q1.

### 4.4 Cluster + feature (separate waves, already scoped)

Mud + muddy mangrove roots (axis states, shovel, opaque, plant
support, propagule support) land with/after roots so the recipe and
conversion exist; mangrove log family + leaves + descriptor
`is_log` (roots excluded — anchor negative test); root placer +
branching trunk + decorators in `zc-trees` per propagule §4 step 6
(roots ≤5 out / ≤11 down, mud→muddy writes, submerged roots
waterlogged, grow-through tags, edit cap, unloaded-chunk abort);
mangrove swamp biome; trial chambers later. Compost field +
composter, furnace, fire engine, audio/note blocks consume the data
rows when they land.

`--` criteria proposal: 2 states + item + tiles + mining/loot +
spawn/conduction/suffocation semantics + negative identity tests +
waterlogging slice §4.3 items 1–4 (placement, containment, break,
medium). Buckets, piston dry-out, fluid overlay rendering, tree/
biome, compost/fire/furnace/audio are recorded deferrals — or hold
`--` until the tree loop closes (§6 Q4).

### 4.5 Tests (exact assertions, when implemented)

- Rows: both states hardness 0.7, blast 0.7, opacity 1, occlusion
  NONE, Cutout, FullCube, collision true, axe, requires_correct_tool
  false, map 34, push Normal, spawn_surface true, sight_opaque
  false, conductor true, drop self; ignite/burn (5,20) dry, (0,0)
  waterlogged.
- Mining: hand 21 ticks drops 1; wooden axe 11; stone axe 6;
  diamond axe 3; any-tool drop incl. shovel/pickaxe.
- Shape: collision + targeting AABB = unit cube both states;
  raycast hits the cube face, not the lattice gap; falling sand
  lands on roots; wire placed on roots has support.
- Light: sky/block light loses exactly 1 through one roots block,
  2 through two; face against opaque neighbour culled, internal
  faces between adjacent roots culled, faces against glass emitted.
- Redstone: lever → roots → wire/lamp conducts (dry and
  waterlogged); glass/leaves in the same rig do not.
- Spawn/suffocation: natural-spawn surface predicate true; eye
  inside roots takes no suffocation damage.
- Negative identity: roots → no planks recipe; roots beside oak
  leaves → leaves distance stays 7 / decay (no anchor); sapling and
  propagule placement on roots refused; axe right-click does not
  strip; roots not in `LOGS`/descriptor `is_log`.
- Waterlogging: place into source → waterlogged state, source not
  destroyed; no flow appears in adjacent air after fluid ticks;
  two waterlogged roots + support do not create infinite source;
  break waterlogged → water source remains + roots item drops;
  entity medium in waterlogged cell = water; lava beside
  waterlogged roots follows source contact rules, roots survive;
  piston push → arrives dry.
- Recipe: mud + roots → 1 muddy roots; roots alone → nothing.
- Texture: both packs resolve side/top, not `missing`.

## 5. Architecture blockers

- **B1 (conductor derivation):** redstone conduction is inferred
  from render layer; roots (and copper grates inversely) prove
  conduction is independent data. Schema flag §4.1.1, small but
  touches every conductor test.
- **B2 (waterlogging mechanics):** one-cell-two-blocks has no
  representation in fluid/sim/physics/meshing today; leaves axis is
  inert precedent, propagule + roots make it load-bearing. The
  flow-face mask (full blocks contain, partial blocks leak) must be
  designed once for leaves/roots/propagule/slabs/stairs/panes.
- **B3 (cluster dependency):** recipe needs mud + muddy roots;
  survival source needs log/leaves/propagule growth + root placer +
  swamp. Row alone is creative decoration; sequencing with
  BLOCK-LIST 80 (muddy roots) and the mangrove log wave matters
  more than the row.
- **B4 (shared consumers absent):** furnace (fuel 300), composter
  (30%, no item field), fire (5/20 + lava ignition + humid-biome
  burnout), audio (dedicated sound type), note blocks (bass).
  Data lands with the row; engines consume later.
- Non-blockers checked: state-id space (209/65536), atlas (81/256),
  save palette (explicit keys), meshing culling (leaves precedent),
  physics shapes (FullCube), lighting (opacity 1), mining formula
  (exact ticks), Faithful tiles both resolutions.

## 6. Open questions for owner

1. Ship roots row creative-first with waterlogged state reserved
   but unreachable, or hold the block until the §4.3 waterlogging
   slice lands? (Recommend: row + conductor flag now, waterlogging
   slice as the immediately following system wave — roots/leaves/
   propagule all queue on it.)
2. `redstone_conductor` schema flag (recommended) vs roots
   special-case in `is_redstone_conductor`?
3. `SoundGroup::MangroveRoots` now (one line, data-complete) vs
   interim Wood until audio lands?
4. `--` scope: row + semantics + waterlogging core (§4.4 proposal)
   vs holding for tree/biome/compost/fire/furnace?
5. Cluster order: roots + muddy roots + mud in one wave (recipe
   complete on landing) vs strict BLOCK-LIST order?

## Uncertainty flags

- Bottom-face texture (top reuse) `[verify model json]`; friction
  0.6 default `[verify]`; tag memberships (`#logs` exclusion,
  grow-through tags, plant-support exclusion) from Wiki/tag
  listings, not a Mojang tag dump `[verify]`.
- Waterlogged explosion resistance and lava-contact matrix stated
  from general waterlogging rules, not roots-specific tests
  `[verify]`.
- Flammability 5/20 from Wiki Fire table (planks row incl. mangrove
  roots); dump carries no fire data. Fuel 300 / compost 30% /
  map 34 / spawn-on-top / conduction / no-suffocation: Wiki.
  Hardness/blast/filterLight/states/collision cube: 26.1 dump.
- Root-placer parameters, tree extremes, decorator probabilities:
  `[verify]` per propagule §1.6, not re-derived here.

## Size estimate

Row itself: **S** (2 states + 1 item + 2 tiles + props arm, leaves
def precedent). Conductor schema flag: **S** (one field + derivation
+ regression tests). Waterlogging slice §4.3: **M–L** shared system
(placement context, fluid identity + flow mask, break/medium,
buckets via use-on-block, overlay rendering) — the dominant cost,
already owed to leaves/propagule/slabs. Cluster (mud/muddy/log/
leaves) **S–M** data; root placer + swamp **L** (propagule §4).
Roots should land as data with the conductor flag, earn `--` on
semantics + waterlogging core, and close its survival loop with the
mangrove cluster behind it.
