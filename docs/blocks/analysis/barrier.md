# barrier — deep analysis

## Headline

Absent entirely — no state, item, tile, or mention in `crates/` (the
only hits are the English word in lighting/physics tests). Barrier is
the purest "split-axes" block in the game: a **full solid cube for
collision, outline, support, suffocation, and redstone conduction**
that is simultaneously **invisible, light-transparent
(`filterLight` 0), non-spawning, and map-colourless**. Every cheap
template in the tree gets at least one axis wrong: `opaque_cube`
(bedrock clone) blocks light and renders; glass clone renders a frame,
does not conduct, and does not suffocate; `BlockShape::Empty` (air
clone) loses collision/targeting/support. The honest landing needs a
real "renders nothing" path in the mesher plus explicit
conductor/suffocation data, because both are currently *derived* from
opacity/render layer in ways barrier inverts. Dump-verified identical
in 26.1 (block 524, states 12533–12534) and 1.21.11: **2 states**
(`waterlogged` bool, default `false`), hardness −1, blast
3,600,000.75 (dump rounds to 3600000.8 — the highest of any block,
above bedrock's 3,600,000), emission 0, `filterLight` 0, stack 64,
no drops, `boundingBox: block`. Allocation: **2 states / 1 item /
1 tile** (the tile is the item/particle icon only; the block itself
must never mesh).

## Minecraft spec (Java)

- **Identity:** `minecraft:barrier`, block + item, stack 64, rarity
  **Epic** (JE). Invisible solid boundary block for map-making.
- **States:** `waterlogged=false|true` only. Default dry.
- **Hardness/blast/tool:** −1 (Survival-unbreakable by any tool),
  blast 3,600,000.75 (no explosion destroys it), no tool, no drops,
  no loot table, no recipe, not renewable.
- **Obtaining:** commands (`/give`, `/item`) only, or the Creative
  inventory **Operator Items tab** when cheats are enabled *and* that
  setting is on — it is not in the normal Creative inventory. Unlike
  command blocks, a barrier item **can be placed in Survival** by
  anyone holding it. Creative breaks it instantly, no drop.
  Pick-block in Creative gives the item.
- **Generation:** none in normal worlds; floor of debug-mode worlds.
- **Collision/outline/support:** full cube on every axis that matters
  physically — entities collide, it is targetable with a full-cube
  outline, all dependent blocks (torch, redstone dust, …) can be
  placed on/against it, falling blocks land on it. Fences, iron bars,
  glass panes do **not** visually connect to it.
- **Light/beacon:** transparent to sky and block light
  (`filterLight` 0), does not block a beacon beam.
- **Redstone:** **conductive** — it can be powered and relays signal
  like stone, despite passing light. It is one of the few conductive
  blocks that can be waterlogged (with mangrove roots; soul sand/mud
  are the non-full-cube exceptions). Dust on top is supported and
  transmits up/down through it as through any conductor.
- **Suffocation/spawn:** suffocates entities whose head is inside it;
  mobs never spawn on it (`valid spawn: No`).
- **Map colour:** 0 NONE dry, **12 WATER** waterlogged. Note-block
  instrument: default (Harp). Sound type `stone`. Friction default
  0.6. Not flammable, does not catch fire from lava.
- **Pistons:** immovable — cannot be pushed or pulled
  (`PushReaction::Block`).
- **Tags:** `dragon_immune`, `wither_immune`,
  `blocks_wind_charge_explosions`, `snow_layer_cannot_survive_on`
  (snow layer placed on a barrier does not survive — the one
  dependent-block exception to "supports everything").
- **Waterlogging (JE specifics):** placed into a water source →
  waterlogged; water bucket toggles it **in Creative only**;
  dispensers cannot add/remove its water; water does not flow out of
  a waterlogged barrier. (Bedrock differs; JE is target.)
- **Visibility particles:** in Creative, holding a barrier in the
  **main hand** makes every nearby placed barrier show the red
  circle-slash icon as a particle (client-side, fades in/out over a
  few seconds in JE; hidden on minimal particle setting; offhand no
  longer triggers it since 1.17). Holding it in Survival shows
  nothing. Breaking particles use the redstone-block texture.
  Sprinting/falling on it reportedly shows the icon as step particles
  `[verify JE]`.
- **Item icon:** red box/circle with diagonal slash
  (`item/barrier.png`); the block model defines only a breaking-
  particle texture and renders no geometry (hardcoded invisible).

## ZaCraftntion today

- **Registry:** nothing. `BUILTIN_DEFS` is 926 rows
  (`crates/zc-registry/src/builtin.rs:2019`); no `zc:barrier` key, so
  `/give`, `/setblock`, creative inventory, and save keys all fail to
  resolve it. `BlockShape` (`zc-registry/src/lib.rs:132`) has no
  invisible-solid variant; `RenderLayer` (line 119) is
  Opaque/Cutout/Translucent/Fluid — every layer meshes geometry.
- **Mesher** (`zc-meshing/src/mesher.rs:367,683,703`): skips air and
  non-fluid `BlockShape::Empty` cells; a `FullCube` always emits
  faces per `should_emit_face` (line 409). There is no
  "solid but emit nothing" path. Neighbour culling/AO read
  `face_occlusion`, so a barrier row with `face_mask::NONE` would
  correctly let adjacent stone faces emit and not AO-darken them —
  that part is already right *if* its own faces are suppressed.
- **Physics** (`zc-physics/src/shapes.rs:49,95`): collision and
  targeting derive from `has_collision` + `shape` only — a
  `FullCube` + `has_collision: true` row gets exact unit-cube
  collision and raycast targeting for free. `is_motion_blocking`
  (registry line 355) follows collision: correct for heightmaps.
- **Derived props** (`builtin.rs:3238`): `sight_opaque = opacity ==
  15` (barrier: false — plausibly correct, it is see-through
  `[verify mob LOS]`) and `spawn_surface = has_collision &&
  FullCube` (barrier would wrongly become **true**; needs the same
  explicit override bedrock has at line 3297).
- **Redstone conduction** (`zc-behavior/src/redstone.rs:49`):
  `is_redstone_conductor` = full cube + collision +
  `RenderLayer::Opaque`. Any invisible/non-opaque barrier row fails
  this and would not relay power — wrong; barrier conducts.
  `is_wire_support` (line 76) only asks full cube + collision +
  non-fluid, so dust-on-top support would already work.
- **Suffocation** (`zc-render/examples/viewer.rs:810`): viewer-side,
  `opacity >= 15 && has_collision`. Barrier (opacity 0) would not
  suffocate — wrong. No `suffocates` field exists in `BlockProps`
  (registry line 255); glass/leaves/grate non-suffocation is
  currently right only by the same opacity accident.
- **Breaking/placing:** Creative `try_break`
  (`zc-sim/src/interaction.rs:37`) breaks any targetable block
  (bedrock included) — barrier would break instantly, correct.
  Survival mining refuses hardness < 0 via `break_ticks` — correct.
  Placement is replaceable-schema-driven (line 153) with no
  operator/permission gate anywhere: a barrier item would place in
  Survival, which is Minecraft-correct for barrier (unlike command
  blocks). No pick-block exists.
- **Items/commands/UI:** no item row; `exec_give`
  (`zc-commands/src/exec.rs:508`) resolves the *registry block key*,
  so `/give zc:barrier` starts working the moment the state exists,
  item row or not — but a Survival inventory stack needs the item
  row. Creative inventory (`zc-ui/src/state.rs:180`) lists registry
  states (minus a hard-coded variant filter): barrier would appear
  unconditionally, both waterlogged variants included, with no
  operator-tab/cheats gate — Minecraft hides it by default. No
  rarity field on `ItemDef` (Epic unrepresentable, cosmetic).
  Inventory icons come from `tile_for_face` atlas tiles
  (`viewer.rs:1623`), so the icon needs a real atlas tile even
  though the block meshes nothing.
- **Textures:** no `barrier.png` in either Faithful sparse clone —
  they carry `textures/block/` only, and barrier's icon is
  `textures/item/barrier.png`. Nothing bundled; tile count is 454
  (`zc-meshing/src/tiles.rs:9`).
- **Particles:** no particle system exists, so the Creative
  hold-to-reveal icon, breaking particles, and step particles have
  no home.
- **Waterlogging:** states exist as inert variants for leaves/roots
  (`zc:mangrove_roots/waterlogged` precedent, `builtin.rs:2488`) but
  there is no placement-into-water, bucket, or flow-out semantics
  anywhere.

## Gap table

| # | Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|---|
| G1 | Existence | 2 states, item, icon | absent entirely | identity |
| G2 | Rendering | emits no geometry | every FullCube meshes; no invisible path | identity |
| G3 | Light | `filterLight` 0, beacon passes | opacity-0 row would be right; bedrock clone wrong | clone trap |
| G4 | Conduction | conductive like stone | derived from `RenderLayer::Opaque` → false | gameplay |
| G5 | Suffocation | suffocates | viewer derives from opacity 15 → false | gameplay |
| G6 | Spawn surface | never | shape-default → true unless overridden | data |
| G7 | Creative visibility | operator tab + cheats only | state-list inventory shows everything | access control |
| G8 | Hold-to-reveal | Creative main-hand icon particles | no particles at all | usability (map-making) |
| G9 | Waterlogging | source/bucket(creative)/no flow-out | inert-variant precedent only | deferred system |
| G10 | Icon tile | Faithful `item/barrier.png` | clones are block-textures only; not bundled | asset sourcing |
| G11 | Tags | dragon/wither/wind/snow-layer | no tag schema, consumers absent | deferred system |
| G12 | Rarity | Epic | no field | cosmetic |

Non-gaps once the row exists with the right split (FullCube,
collision, opacity 0, occlusion NONE, hardness −1, push Block, drop
None, sound Stone, map 0/12): collision, targeting/outline, support
for dependents, wire support, motion-blocking heightmap, neighbour
face emission + AO, lighting pass-through, Creative instant break,
Survival break refusal, piston immovability, explosion survival
(blast ≫ TNT threshold), `/give`/`/setblock` resolution, save-key
round-trip, Survival placement.

## Parity plan

Allocation: **2 states** (`zc:barrier`, `zc:barrier/waterlogged` —
roots-style key, append-only), **1 item** (`zc:barrier` →
dry state, stack 64), **1 tile** (icon/particle only).

1. **Invisible render path first (`zc-registry` + `zc-meshing`).**
   Add `RenderLayer::Invisible` (preferred over a fully-transparent
   Cutout tile, which would emit six alpha-discarded faces per cell,
   pollute layer stats, and still need an icon tile; and over
   `BlockShape::Empty`, which breaks collision/targeting/support).
   Mesher skips `Invisible` cells exactly like air for geometry but
   the cell still counts as non-air everywhere else; neighbour
   culling/AO already key on `face_occlusion = NONE`, so no neighbour
   change. Audit every `RenderLayer` match for the new variant
   (mesher, render pass selection, `is_redstone_conductor`,
   `is_wire_support`, fluid checks) — exhaustiveness is the point.
   Shared with `light` and `structure_void` when they land; do not
   build it barrier-only-shaped.
2. **Explicit conductor + suffocates data (`zc-registry`,
   `zc-behavior`, viewer).** Add `redstone_conductor: bool` and
   `suffocates: bool` to `BlockProps`, backfilled to today's derived
   values for all existing rows (conductor = opaque full cube minus
   the lamp/piston/TNT/command exclusions; suffocates = opacity-15
   collision cube), then barrier sets both **true** against its
   opacity/render layer. `is_redstone_conductor` and the viewer
   suffocation check read the fields. This also un-traps glowstone/
   lamp/grate/leaves, whose Minecraft values the derivations only
   approximate. Guard test: no row's conductor/suffocates changes in
   the backfill except named corrections.
3. **The row + item + icon.** Dry: opacity 0, emission 0, occlusion
   NONE, `Invisible`, `FullCube`, collision true, hardness −1, tool
   None; props blast 3,600,000.75, push Block, drop None, map 0,
   sound Stone, spawn_surface **false**, replaceable false,
   flammability 0/0, conductor/suffocates true. Waterlogged twin:
   identical except map 12. Item row appended; icon tile sourced
   from Faithful `item/barrier.png` (needs a non-sparse fetch or the
   item-textures tree — same sourcing gap as head skins/banner
   sheets; credit/license rules unchanged), wired to
   `tile_for_face` for UI/particles only. Creative inventory filter
   hides the waterlogged variant (one item, like leaves).
4. **Operator gating (`zc-ui`, owner-gated).** Minecraft: hidden
   unless cheats + Operator Items tab. We have neither concept;
   interim options: (a) list it like bedrock (visible, placeable —
   sandbox-honest, not parity), or (b) hide operator blocks
   (barrier, command blocks, structure blocks…) behind a settings
   toggle that defaults off. Recommend (b) as a small shared
   `operator_only` flag on the item/row when the UI redesign lands;
   until then document (a) as a known deviation, not parity.
5. **Pin tests.** Registry exact-row assert (both states);
   mesher: barrier cell emits 0 faces, adjacent stone emits its
   facing face, no AO darkening from barrier; lighting: sky/block
   light pass undiminished; physics: collision + raycast hit full
   cube; redstone: lever → barrier → wire/lamp relays, dust on top
   supported and transmits down; suffocation predicate true;
   spawn_surface false; piston push/pull refused; TNT adjacency
   survives; Creative break succeeds, Survival `break_ticks` None;
   `/give zc:barrier` resolves; creative list shows exactly one
   barrier entry.
6. **Deferred with their systems (do not stub):** hold-to-reveal
   particles + breaking/step particles (particle system; icon tile
   from step 3 is its prerequisite — without reveal, placed barriers
   are unfindable except by outline, a real map-making usability
   cost to name, not hide); waterlogging semantics (placement into
   source selects wet state, Creative bucket toggle, no flow-out,
   dispenser refusal — shared waterlogging wave); beacon pass-through
   (beacon wave reads opacity 0, already correct); fence/pane/bars
   non-connection (connection-geometry wave must exclude barrier
   explicitly — a generic "full cube connects" rule would be wrong);
   dragon/wither/wind-charge immunity + snow-layer survival (tag
   schema with first consumer); debug-world generation (world-type
   system); Epic rarity (item-schema wave); pick-block.

## Architecture blockers

- **B1. Render layer conflates geometry with material.** Barrier
  (solid, no geometry), `light` (no geometry, emission, no
  collision), and `structure_void` (no geometry, no collision,
  replaceable-ish) all need "emit nothing" decoupled from shape and
  collision. `RenderLayer::Invisible` is the minimal split; the
  alternative — a `renders: bool` on `BlockDef` — is equivalent but
  touches more match sites. Either way it must land before/with the
  row: registering barrier as Cutout/Translucent with a transparent
  tile fakes invisibility while emitting geometry and breaking
  conductor derivation differently.
- **B2. Conductor/suffocates are derived, and barrier inverts both
  derivations.** Same class as glowstone non-conduction and grate
  transparency: Minecraft treats conduction, suffocation, light
  opacity, spawn validity, and sight opacity as independent
  per-block data. Step 2's two fields are the barrier-forced minimum;
  expect `sight_opaque` to need the same treatment when mob LOS is
  audited `[verify barrier LOS]`.
- **B3. No operator/permission concept** in UI or placement (G7).
  Barrier is placeable-by-anyone but obtainable-by-operators;
  command blocks are the inverse-ish case. One shared flag + toggle
  covers the family; building it for barrier alone is premature.

## Open questions for owner

1. `RenderLayer::Invisible` (recommended) vs transparent-tile
   Cutout fake vs `renders: bool` field?
2. Creative inventory: show barrier now like bedrock, or hide
   operator blocks behind a default-off toggle (Minecraft parity)?
3. Allocate both waterlogged states now (recommended, append-only;
   wet state inert until waterlogging wave) or dry only?
4. `--` criteria: row + invisible meshing + conductor/suffocation
   pins with particles/operator-gating/waterlogging deferred to
   their systems — or hold `--` until hold-to-reveal exists, since
   without it barriers are practically unfindable once placed?
5. Icon sourcing: fetch Faithful item textures (barrier + future
   head/banner needs) into the ref clones, or draw the
   circle-slash procedurally? (Faithful licence: credit + link,
   only needed tiles.)

## Size estimate

Step 1: small-medium (one enum variant + exhaustive-match audit +
mesher skip + tests). Step 2: medium (two props fields, full-table
backfill with guard test, two consumer rewires). Step 3: small
(2 rows, 1 item, 1 tile, inventory filter line). Steps 4–6 are
owner/system-gated. No new crates; barrier is the forcing case for
two schema splits (invisible rendering, conductor/suffocates data)
that `light`, `structure_void`, glowstone, and the grate family all
need anyway.
