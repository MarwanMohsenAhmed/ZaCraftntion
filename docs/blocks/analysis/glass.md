# Block analysis: `glass` (`minecraft:glass` → `zc:glass`)

Status: **studied, awaiting owner approval** (no code changed by this report).
Date: 2026-12-25. Sources, in the program's priority order:

1. Structured dump: `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json`
   (+ `items.json`), PrismarineJS/minecraft-data, game 26.1. Glass family
   rows read in full: `glass`, 16× `*_stained_glass`, `tinted_glass`,
   `glass_pane`, 16× `*_stained_glass_pane`.
2. Minecraft Wiki: "Glass" <https://minecraft.wiki/w/Glass>, "Stained Glass",
   "Glass Pane", "Opacity" <https://Minecraft.wiki/w/Opaque>, "Culling"
   <https://minecraft.wiki/w/Culling>, "Waterlogging", "Beacon"
   (behavior semantics, redstone, spawning, beam, culling rules).
3. Our code: `crates/zc-registry/src/{lib,builtin}.rs`,
   `zc-meshing/src/{mesher,tiles}.rs`, `zc-lighting/src/transfer.rs`,
   `zc-behavior/src/{redstone,piston}.rs`, `zc-entities/src/store.rs`,
   `zc-render/src/{renderer,atlas,resource_pack}.rs` + `shader.wgsl`,
   Faithful packs `crates/zc-render/assets/packs/faithful-{32x,64x}/`
   and Faithful source tiles under `~/workspace/faithful-ref/f{32,64}/`,
   `docs/blocks/PHASE0-FOUNDATION.md`.

Headline: glass's registry row is already exact on every field the current
schema can express, same-type internal-face culling already matches
Minecraft, and Faithful 32x/64x tiles are wired. The real findings are
rendering-model ones: **vanilla clear glass is a cutout block, ours is
translucent with depth-write off and no backface culling**, and the family
(stained/tinted/panes) cannot be added as pure data rows until atlas
capacity, per-quad transparency sorting, connection-state shapes, and
waterlogging are decided. Gameplay gaps are the shared ones (mining/drops/
items) plus two glass-specific rules we get wrong today: mobs can spawn on
our glass, and nothing records that mobs treat glass as opaque for sight.

---

## 1. Minecraft spec

### 1.1 Identity, states, family

| Property | Value | Source |
|---|---|---|
| Registry name | `minecraft:glass` | blocks.json |
| Block id (26.1 dump) | 101; state id 562 (single state, `states: []`) | blocks.json |
| Item form | `minecraft:glass`, stack 64 | blocks.json/items.json |
| Shape | full cube 1×1×1, collision = outline = full cube | blocks.json `boundingBox: "block"`, Wiki |
| Support / gravity | none; floats | Wiki |
| Waterloggable | **no** (full cube; placing in water displaces it, water texture shows through the sides) | Wiki "Waterlogging" table |
| Random tick | no | — |
| Renewable | yes (smelt sand) | Wiki |

Family (same hardness/resistance/tool rules unless noted):

| Block | States | filterLight | Drops (dump) | Notes |
|---|---|---|---|---|
| `glass` | 1 | 0 | `[]` (silk-touch only, §1.3) | clear, cutout render type |
| 16× `*_stained_glass` | 1 each | 0 | `[]` (silk only) | translucent render type; colors beacon beam |
| `tinted_glass` | 1 | **15** | `[196]` = itself, **no silk touch needed** | translucent; blocks all light; crafted 4 amethyst shards + glass |
| `glass_pane` | **32** = east/north/south/west/waterlogged bools | 0 | `[]` (silk only) | cutout; thin connecting shape §1.6 |
| 16× `*_stained_glass_pane` | 32 each (512 total) | 0 | `[]` (silk only) | translucent; colors beacon beam like full stained |

Family total: 34 block ids, **561 states**. All stack 64.

### 1.2 Numeric properties (glass, stained, panes; tinted differs where noted)

| Property | Value | Source |
|---|---|---|
| Hardness | **0.3** | blocks.json, Wiki |
| Blast resistance | **0.3** | blocks.json `resistance`, Wiki |
| Luminous / emission | no / **0** | blocks.json |
| Transparent | yes | blocks.json, Wiki |
| Light filtered (opacity) | **0** — sky and block light pass with no extra reduction (normal 1/step distance falloff only); stained glass does **not** color or dim light. Tinted glass: **15**, fully light-blocking | blocks.json `filterLight`, Wiki "Opacity" |
| Flammable | no; does not catch fire from lava | Wiki |
| Friction | 0.6 (default) | Wiki general |
| Push reaction | normal: piston pushes/pulls, counts toward 12, sticky-pullable | Wiki piston mechanics |
| Map color | **0 `NONE`** (invisible on maps) | Wiki |
| Note-block instrument | hat (sticks) | Wiki |
| Sound group | `glass`: `block.glass.break/place/step/hit/fall`, volume 1.0, pitch 1.0 | Wiki sounds table |
| Suffocation | **no** — transparent full cube; head inside glass does not suffocate (suffocation requires an opaque/suffocating cube) | Wiki general rule |
| Comparator output | none | — |
| Enderman pickup | no | Wiki general |

### 1.3 Mining, drops, obtaining

- **No assigned tool**: mined at the same speed with anything, **0.45 s**
  (9 ticks) in Java (Wiki mining table: hardness 0.3, default column).
  No tool tier requirement, no speed bonus from pickaxe/axe/etc.
- **Drops itself only with Silk Touch; otherwise drops nothing** (dump
  `drops: []` encodes the non-silk case). Same for stained glass and all
  panes. Explosion destruction likewise yields nothing (loot table has
  only the silk-touch alternative). Tinted glass is the exception: drops
  itself with any tool/hand.
- Smelting: sand or red sand → glass, 0.1 XP. Crafting: 6 glass →
  16 glass panes; 8 glass + dye → 8 stained glass (same color pane:
  6 stained → 16 stained panes); 4 amethyst shards + 1 glass → tinted.
  Glass is an ingredient for beacon, daylight detector, end crystal,
  harness.
- World generation: village/mansion/ancient-city windows are panes;
  full glass rarely generates (e.g. some structures). Not a terrain
  surface block.

### 1.4 Light, spawning, mob sight

- Light: opacity 0 both channels. A glass roof keeps sky light 15 under
  it (straight-down sky column unbroken); block light crosses glass at
  the ordinary 1-per-cell cost. This is why glass roofs work for farms.
  Tinted glass is the deliberate opposite: filterLight 15, a fully dark
  room behind tinted glass in daylight, and it blocks a beacon beam.
- **Mobs cannot spawn on glass** (or stained glass/panes; narrow Wiki
  exception: zombie reinforcements can spawn on stained glass blocks,
  not panes). Glass is excluded from valid spawn surfaces despite being
  a full collision cube — spawn-surface validity is a per-block flag,
  not derivable from shape/collision.
- **Mob sight treats glass as completely opaque**: mobs cannot see
  targets through glass (head-turning toward a player through glass is
  visual only). Sight opacity is a separate property from light
  opacity — glass is 0 for light, 15-equivalent for AI line-of-sight.
- Heightmaps: glass counts for `MOTION_BLOCKING`/`WORLD_SURFACE`
  (collision cube) but not `LIGHT_BLOCKING`.

### 1.5 Redstone, beacon, pistons, support

- **Not a redstone conductor**: dust/components can be placed on glass
  but cannot power it; glass cannot be strongly/weakly powered and does
  not relay power. Java quirk: vertical redstone on glass transmits
  **up, not down**, and glass cannot cut a vertical wire — functionally
  a top slab in circuits. Torches/redstone torches place on top of
  glass, not on its sides (side attachment needs a sturdy face; glass
  top face is sturdy for placement-from-above purposes in the torch
  rule, sides are not).
- Beacon beam passes through clear glass and panes unchanged; stained
  glass/panes tint it (first stained block sets color, each next
  averages RGB); tinted glass and any opaque block stop the beam.
- Piston: normal movable block (push + sticky pull). A waterlogged
  pane pushed by a piston loses its waterlogged state.
- Support: glass supports wire/torches/rails etc. placed on top like
  other full cubes; it needs no support itself.

### 1.6 Rendering model (the part that matters most for us)

Render types in Java: **clear glass and glass pane are `cutout`**
(alpha-test, depth write on; texture alpha is binary — frame/streak
opaque, interior fully transparent). **Stained glass, stained panes,
and tinted glass are `translucent`** (alpha blend; Faithful alpha
measured §2.4: stained ≈102/255 interior, tinted ≈110/255). There are
**no connected textures in vanilla Java**: every exposed face shows the
full border frame; continuity comes only from internal-face culling.

Face-culling matrix (Wiki "Opacity"/"Culling": glass culls only
same-block-id neighbors; opaque full cubes cull everything facing them):

| Pair (A face toward B) | A face rendered? | Why |
|---|---|---|
| glass → same glass | **no** (both sides) | same-id skip-rendering; cuboid shows only outer shell |
| glass → different stained color / tinted / clear↔stained | **yes** (both interface faces) | same-id rule only; green does not cull yellow |
| glass → opaque full cube (stone) | no; stone → glass **yes** | stone occlusion shape full; glass occlusion empty |
| glass → air / water / lava | yes; fluid → glass yes | neither occludes |
| glass → leaves | yes (leaves do not occlude for culling; fancy/fast affects leaf-leaf only) | occlusion shape empty for glass |
| pane → pane/bars (`#bars` tag) | connecting arms merge; shared internal faces culled horizontally in the connection direction | multipart model + same-tag culling |
| pane → opaque | arm extends to the block face; no face inside the opaque block | connection state, not culling |

Lighting/AO: glass contributes no ambient occlusion and does not darken
neighbor faces; smooth lighting samples through it. The frame pixels
are lit like an ordinary face (directional shade), interior is absent,
not darkened.

Translucent sorting in Java is per-quad within a chunk section
(transparency sort on section rebuild / camera move), which is what
keeps stacked stained glass layering correct.

### 1.7 Pane geometry (family, for the plan)

32 states: `east/north/south/west` connection bools × `waterlogged`.
Geometry is a multipart model: center post **2×2 px** (7/16..9/16 on
both axes, full height) plus one arm per true connection — arm is
2 px thick, extends from post to the block edge, full height.
Unconnected pane = bare post. Collision/outline = the same union of
boxes (not a full cube); never horizontal. Connections form toward
sturdy full faces and toward panes/bars; exact connectable set (fences,
walls, gates) is per-block data in Java (`#bars`, wall/fence connection
rules) and must be pinned when the family wave lands. Waterlogged pane
contains a water source in the same cell: it flows out of non-solid
faces, can be bucketed, and lava contact converts per waterlogging
rules (cannot become stone).

---

## 2. ZaCraftntion today

### 2.1 Registry row — exact

`crates/zc-registry/src/builtin.rs`: `zc:glass`, state id **11**, tile
**13** (`zc-meshing/src/tiles.rs`, all six faces), `opacity 0`,
`emission 0`, `face_occlusion NONE`, `RenderLayer::Translucent`,
`shape FullCube`, `has_collision true`, `hardness 0.3`, `tool None`.
Every value matches Minecraft except the render-layer classification
(§2.3). Tests in `zc-registry/src/lib.rs` assert opacity 0, translucent,
no face occlusion, full cube, motion-blocking, not light-blocking.
No stained/tinted/pane states exist; registry is at 124 states,
atlas at 40/64 tiles.

### 2.2 Meshing culling — matches, and is already tested

`zc-meshing/src/mesher.rs::should_emit_face`: full-cube
Cutout/Translucent faces emit iff neighbor does not occlude the entry
face **and** `neighbor_id != block_id`. Consequences, verified by
`fixture_04_glass_culling_and_stone_interaction` and
`fixture_06_water_pool_column_and_glass_interactions`:

- single glass = 6 translucent quads; two adjacent = **10** (internal
  pair culled both sides) — Minecraft shell behavior ✓
- stone beside glass: stone 6 opaque (face toward glass kept), glass
  5 (face toward stone culled) ✓
- water beside glass: water side face toward glass kept, glass keeps
  all 6 including toward water ✓ (matches §1.6 matrix)
- different-id translucent neighbors (future stained colors) will keep
  both interface faces automatically, because the rule keys on state
  id inequality ✓ — but see §5: the same rule **fails for pane
  connection states**, where one block has 32 ids and same-block
  neighbors usually have *different* ids.

AO/smooth light: `face_occlusion NONE` means glass never occludes AO
samples and light samples pass through — matches §1.6. One subtlety:
glass faces themselves receive AO from neighboring opaque blocks
(corners where glass meets stone darken). Java applies AO to glass
frame faces too (cutout model, `ambientocclusion` default true), so
this is parity, not a bug — worth a screenshot check in preview, not
a code change.

### 2.3 Render pipeline — wrong layer for clear glass

`zc-render/src/renderer.rs`: translucent pipeline = alpha blending,
**depth write off, backface culling off** (`cull_mode: None`), drawn
pass 3 after opaque+cutout, sections sorted back-to-front
(`sections.rs` visible plan) but **quads within a section are in
mesher scan order, never sorted**. `shader.wgsl::fs_translucent`
outputs texture alpha unmodified.

For clear glass this produces three deviations from Java:

1. **Far inner faces render.** No backface culling + glass keeps all
   outer-shell faces means looking at a glass box you see the far
   side's frame mirrored through the near side, double-drawn. Java
   cutout glass culls back faces; you see the far frame once, as the
   far wall's front face. Ours draws near-front, near-back (culled in
   Java by winding), far-front, far-back — up to 2× frame density on
   edges/streak, order-dependent.
2. **No depth write** means glass frames do not occlude later
   translucent/fluid geometry correctly: water behind glass vs glass
   behind water within one section resolves by scan order, not depth.
   Section-level back-to-front only fixes cross-section cases.
3. **Alpha is binary anyway** (§2.4), so blending buys nothing for
   clear glass; it only adds sorting exposure. The correct fix is
   classification, not sorting: clear glass (and future clear pane)
   → `RenderLayer::Cutout`, exactly like Java. Cutout pipeline already
   exists (alpha-test discard < 0.5, depth write on, backface cull)
   and the mesher culling rule already treats Cutout and Translucent
   identically for full cubes, so this is a one-line registry change
   plus test updates — but it changes which `LayerMesh` glass lands
   in, so stats/preview expectations move with it.

Stained/tinted genuinely need translucent + sorting (§5 B2).

### 2.4 Faithful tiles — assigned and measured

Both packs map `glass = "tiles/glass.png"`, tile 13, all faces, no
tint override (correct: pre-colored, tint channel none for glass).
Measured alpha histograms:

| Tile | 32x | 64x | Reading |
|---|---|---|---|
| clear `glass.png` | 890 px α0, 134 px α255 | 3580 α0, 516 α255 | binary; frame+streak opaque, interior empty — cutout-ready |
| `red_stained_glass.png` (source, not yet packed) | 890 α102, 124 α163, 10 α155 | 3580 α102, 496 α163, 20 α172 | true translucent; frame more opaque than interior |
| `tinted_glass.png` (source) | 900 α110, 124 α200 | 3600 α110, 496 α200 | true translucent, darker |
| `glass_pane_top.png` (source) | 896 α0, 128 α255 | 3584 α0, 512 α255 | binary edge strip for pane top/bottom/arm ends |

Atlas handling: mip downsampling is alpha-weighted
(`downsample_tile_2x2`), so frame color does not bleed black into
interior at distance, and a render test asserts glass mean alpha is
preserved across mips. One gap: transparent-RGB **dilation** is applied
only to a hardcoded cutout list (leaves/wire/redstone-torch/lever) in
`atlas.rs`/`resource_pack.rs`; glass is not in it. Faithful's α0 pixels
carry RGB (0,0,0), so linear minification at mip 0→1 boundary can
dark-fringe the frame's inner edge by a texel. Magnification is
Nearest, so close-up is clean. Fix is adding glass (and future pane/
stained tiles) to the dilation set — or better, dilating by
alpha<255 presence rather than by tile id list (§4 step 2).

Procedural fallback tile (no pack) also exists (`atlas.rs` glass
pattern, interior mostly transparent, test-asserted) — but Faithful
is the only bundled pack now, so fallback only matters for external
packs missing the tile.

### 2.5 Lighting, redstone, piston, spawning, physics

- **Lighting** (`zc-lighting/src/transfer.rs`): opacity 0, face
  occlusion none; sky-15 straight down through opacity-0 is preserved,
  block-light step cost `max(1, opacity)` = 1. Glass roof = full
  daylight under it ✓ parity. (Tinted glass later: opacity 15 row
  gives full block for free ✓.)
- **Redstone** (`zc-behavior/src/redstone.rs`): conductor requires
  `RenderLayer::Opaque`, so glass is a non-conductor ✓; wire support
  requires full cube + collision + non-fluid, so wire sits on glass ✓.
  Vertical-wire up-not-down quirk is unimplemented, but our wire has
  no vertical runs at all yet — that is a wire-model gap, not glass.
  Torch side-attachment rules are likewise placement-system scope.
  ⚠️ Interaction with §2.3 fix: moving glass to Cutout keeps it a
  non-conductor (rule keys on Opaque specifically) ✓ safe.
- **Piston** (`zc-behavior/src/piston.rs`): glass classifies Movable
  via hardness ∈ [0,50) proxy — correct outcome, wrong mechanism
  (Phase 0 `push_reaction` replaces the proxy program-wide).
- **Spawning** (`zc-entities/src/store.rs::find_surface_feet`): support
  check is collision + footprint ≥ mob width. Glass is a full
  collision cube, so **mobs natural-spawn on glass today** ✗ (§1.4).
  There is no per-block spawn-surface flag in `BlockDef`.
- **Physics/collision**: full cube collision ✓; raycast targeting
  full cube ✓; no suffocation system exists at all (glass correctly
  harmless by accident; opaque cubes wrongly harmless too — shared).
- **Mob sight**: zombie chase has no line-of-sight check at all
  (known gap); when LOS lands it must treat glass as sight-opaque,
  which no current field expresses (`opacity` is light, and is 0).
- **Terrain**: glass does not generate in terrain ✓ (structures are
  future scope; village windows will want panes).
- **Mining/drops/items**: creative instant-break, no drops, no silk
  touch, no smelting/crafting — shared systems, glass is the poster
  child (its entire drop rule is "silk touch or nothing").

---

## 3. Gap table

| # | Property / behavior | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|---|
| G1 | Clear glass render type | cutout, depth write, backface cull | translucent, depth-write off, no cull → double frames, order artifacts vs water | **High** (visible every window) |
| G2 | Internal-face culling same glass | culled both sides | culled both sides, tested | — parity |
| G3 | Culling vs opaque / fluid / different color | §1.6 matrix | matches today; different-color case works by id inequality once family exists | — parity |
| G4 | Light opacity / sky column | 0 / 15 preserved | 0 / preserved | — parity |
| G5 | Hardness / tool / mining time | 0.3, any tool, 0.45 s | 0.3, tool None; creative instant-break, hardness unread | Medium (shared mining system) |
| G6 | Drops | silk-touch only, else nothing; explosion nothing | nothing ever (accidentally right without silk, wrong with it) | Medium (shared items/loot) |
| G7 | Blast resistance | 0.3 | absent; TNT hardness proxy destroys it (right outcome, wrong profile at range) | Low for glass (shared Phase 0) |
| G8 | Mob spawn on glass | never | **yes** (collision+footprint only) | Medium, glass-specific |
| G9 | Mob sight through glass | opaque to AI | no LOS system; no sight-opacity field | Medium (shared AI, needs schema flag) |
| G10 | Redstone conduction / wire support | non-conductor, supports wire, vertical up-only | non-conductor ✓, supports ✓, vertical wire absent entirely | Low (wire model) |
| G11 | Beacon beam | passes; stained tints; tinted blocks | no beacon | Low (future block) |
| G12 | Map color / instrument / sounds | NONE / hat / glass group | no fields (Phase 0 list covers) | Low (shared schema) |
| G13 | Transparent-RGB dilation | n/a (Java atlas handles) | glass excluded from dilation list → possible dark fringe at minification | Low |
| G14 | Stained ×16 + tinted | exist, translucent, filterLight 0 / 15 | absent; atlas 40/64 tiles cannot hold family + panes as-is | Medium (family wave) |
| G15 | Panes ×17, 32 states each | connecting thin shape, waterloggable | absent; shape system has no connection-state geometry; waterlogging inexpressible | **High for family** (architecture §5) |
| G16 | Smelt sand→glass, pane/stained/tinted recipes | exist | no smelting/crafting | Medium (shared systems) |
| G17 | Suffocation | no (transparent) | no (no system) | — parity by accident |
| G18 | Piston push/pull | normal | movable via hardness proxy | — parity outcome |

---

## 4. Parity plan (dependency order)

**Step 1 — clear glass to Cutout (S, do now, no dependencies).**
`builtin.rs`: glass `render_layer: Translucent → Cutout`. Mesher rule
already identical for full cubes; redstone conductor rule keys on
Opaque, unaffected; lighting unaffected. Update registry test
(`RenderLayer::Translucent` assertion), meshing fixtures 04/06 (glass
quads move translucent→cutout counts), render stats expectations.
Verify in block_preview: glass wall 9×9 shows single frames, glass
box far wall drawn once, water behind glass stable from both sides.
This alone closes G1 and makes clear glass visually Java-exact with
the Faithful tile.

**Step 2 — dilation by alpha presence (S).** Replace hardcoded
cutout-tile dilation lists in `atlas.rs`/`resource_pack.rs` with
"dilate any tile containing α<255 pixels" (glass, future panes/
stained; opaque tiles unaffected since no transparent pixels).
Closes G13 permanently for the family. Test: glass tile α0 pixel
adjacent to frame carries frame RGB after load, alpha unchanged.

**Step 3 — Phase 0 schema fields glass consumes (shared, designed).**
Row becomes: blast_resistance 0.3, tool_tier none,
requires_correct_tool false, drops = loot ref `silk_touch_self`
(nothing otherwise), flammability (0,0), friction 0.6,
push_reaction Normal, sound_group Glass, map_color 0 NONE,
random_tick false, gravity false, family Cube. Plus two fields this
analysis adds to the Phase 0 list: **`spawn_surface: bool`** (glass
false; also leaves/ice/etc. later) and **`sight_opaque: bool`**
(glass true despite opacity 0; consumed by entities LOS when it
lands). Both are one-bit data, generated-table friendly.

**Step 4 — spawn-surface enforcement (S).** `find_surface_feet`
rejects `!def.spawn_surface`. Test: natural spawn over a glass floor
spawns 0; over stone spawns >0; explicit `spawn()` (commands) still
works on glass (Java `/summon` ignores spawn rules).

**Step 5 — mining/drops/loot (shared milestone, glass acceptance
cases).** Any tool 9 ticks; break without silk → no item entity;
with silk → 1 glass item; explosion → nothing; tinted → itself
always. These become loot-table data (`silk_touch` condition), not
glass code. Smelting sand→glass (0.1 XP) and recipes (6→16 panes,
8+dye→8 stained, 4 shards+glass→tinted) land with crafting/furnace
systems as data rows.

**Step 6 — stained + tinted full cubes (M, family wave).**
Append 17 state ids after the then-current registry end (coordinate
with grass snowy id 124 allocation — ids are append-only, order by
landing). Rows identical to glass except: stained `Translucent`,
opacity 0; tinted `Translucent`, **opacity 15**, drops self.
Faithful tiles: `<color>_stained_glass.png`, `tinted_glass.png` from
source packs into both 32x/64x packs. **Atlas capacity is the
constraint**: 40 used / 64 cap; +17 = 57 fits, panes do not (§5 B3).
Culling needs no change (id-inequality rule gives §1.6 matrix).
Acceptance tests: red beside blue keeps both interface faces
(12 quads for the pair minus outer culls — assert exact counts like
fixture_04); red beside red = 10; tinted glass in a sky column drops
light below to 0-ish per transfer rules; stained roof keeps sky 15.

**Step 7 — panes (L, own sub-wave, §5 B4/B5).** 17 blocks × 32
states = 544 appended ids. Needs, in order: connection-state shape
geometry in meshing (post + arms as box union, per-state extents),
matching collision/targeting boxes in physics (multi-box, not the
single `BoxExtents` used today), placement/neighbor-update logic
recomputing connection bools (behavior or sim placement hook),
same-block culling keyed on **block family id, not state id**,
waterlogging (§5 B5), Faithful pane tiles (side = glass/stained tile,
top/arm-end = `*_pane_top.png`). Do not start panes until B4/B5
decisions are made; full-cube family (step 6) does not depend on it.

**Tests to add (exact assertions):**
- registry: glass layer Cutout, opacity 0, hardness 0.3 (exists,
  update layer).
- meshing fixture_04/06 updated counts; new: 3×3×3 glass cube =
  54 cutout quads (outer shell only: 6 faces × 9), 0 translucent.
- meshing: glass against leaves keeps glass face; glass against
  water keeps both (exists).
- lighting: sky 15 above glass column → 15 below glass, 15 at floor
  cell under glass roof (exists implicitly? add explicit).
- entities: spawn-on-glass rejection (step 4).
- render: dilation test (step 2); pack test glass α histogram
  binary in both packs (guards cutout classification assumption).
- family (step 6): culling matrix counts above; tinted opacity.

---

## 5. Architecture blockers

**B1 — Render-layer taxonomy is per-block but Java's is per-block
too; ours is just misassigned for clear glass.** Not a redesign:
`RenderLayer` already has Cutout. The lesson for the family wave is
that layer must come from data (generated table), because
glass/stained/tinted/pane split across cutout/translucent in a way
nobody should hand-remember. Recommendation: step 1 now, layer as
generated field in Phase 0.

**B2 — Translucent sorting is section-granular; stained/tinted
need quad-granular.** Within a section, translucent quads draw in
mesher scan order with depth-write off. Two overlapping stained
panes/blocks in one section will layer wrong from half the viewing
angles (Java re-sorts translucent quads per section). Options:
(A) accept artifacts for stained (visible, ugly in glass builds —
the exact builds stained glass exists for); (B) renderer-side index
re-sort per frame for translucent sections in view: needs quad
centroids (derivable from vertices at upload; store per-quad
centroid + index groups), CPU cost proportional to visible
translucent quads, re-upload index buffer when camera crosses
section-relative thresholds — contained in zc-render, no mesher/
vertex-format change; (C) depth-write on for translucent + alpha
test hybrid (wrong for stacked stained: nearer pane would occlude
farther color build-up). Recommend **B**, scheduled with step 6,
not before: clear glass after step 1 never enters this pass, so
nothing current is blocked. Water already lives with this today;
B fixes water-vs-stained too.

**B3 — Atlas capacity 64 tiles vs family tile demand.** Current
40/64. Stained+tinted full cubes +17 → 57/64 fits. Panes need
`pane_top` per color + clear = +17 → 74 > 64, before any other
wave (wood sets, ores, etc. will blow past 64 immediately).
Options: (A) grow atlas grid 8×8 → 8×16 / 16×16 (shader already
parameterizes cols/rows via fog_params; `untinted_tile_mask` is u64
= 64 tiles hard cap in shader + atlas — mask must widen or move to
a per-tile flag texture/buffer); (B) tint one stained tile
programmatically via vertex tint color (needs tint channel widened
from 4 biome types to RGB — same work as per-biome grass tint,
shared); (C) both: grow atlas now (mechanical), tint later.
Recommend **A with mask redesign** as part of Phase 0/atlas work,
before pane wave; do not squeeze panes into 64 by dropping tiles.

**B4 — Connection-state geometry does not exist.** `BlockShape`
(FullCube/Slab/NonFull single `BoxExtents`) cannot express pane
post+arms, fence/wall/bar shapes, or per-state extents; physics
collision/targeting likewise assumes one AABB per block
(`non_full_extents` table). Panes, fences, walls, iron bars, stairs
all need: shape = union of boxes generated from state props,
meshing emitting box-union faces with internal-face suppression,
physics sweeping against box lists, targeting raycast against box
lists. This is the single biggest family-wave engine piece and is
shared by ~6 families — design once as `zc-meshing` shape tables +
`zc-physics` multi-box collision, data-driven from state props.
Also culling identity must move from state id to **block/family id**
(pane states differ per neighbor; same-block internal faces still
cull; `#bars` cross-block culling pane↔bars). Registry needs a
`block_id` (family) distinct from state id — Phase 0 `family` field
should carry identity, not just category. Recommend designing B4
before any pane/fence/wall/stair wave; glass full cubes unaffected.

**B5 — Waterlogging is inexpressible.** One state id per cell; fluid
is its own state. A waterlogged pane is simultaneously a pane state
and a water source. Java encodes it as a bool state prop and fluid
logic reads it. For us: pane states already include the waterlogged
bit in the 32, but behavior/fluid/meshing/physics must treat
`waterlogged=true` as "water source co-located": fluid spread from
it, swimming medium inside it, water surface rendering clipped to
non-solid faces, bucket interactions, piston strips it. That is a
cross-crate convention (registry prop → behavior fluid source check
→ meshing fluid quads → physics medium query), not a pane-local
hack. Alternatives: (A) state-prop convention as Java (recommended;
matches import/save mapping to Minecraft states); (B) second
fluid layer in world storage (chunk format change, save migration,
snapshot widening — heavier, but cleaner long-term for modded
multi-fluid); (C) skip waterlogging (panes break water flow —
visible parity loss in underwater builds). Recommend **A**,
decided before pane wave, implemented with it. Clear full glass
needs none of this.

**B6 — Spawn-surface and sight-opacity are missing schema bits**
(§4 step 3). Small, but they are the pattern: several Minecraft
rules key on flags that are not derivable from shape/opacity/layer
(spawn validity, sight opacity, sturdy face, beacon-beam
transparency/color). Phase 0 generated table should carry a flags
bitfield rather than growing `BlockDef` one bool per report.
Beacon beam color per stained block is data for the beacon wave
(beam passes clear, tints stained, blocked by tinted/opaque —
`beam: Pass | Tint(rgb) | Block` enum in the same flags area).

Non-blockers checked: u16 state ids (561 family states fine),
lighting transfer (opacity 0/15 both already correct), mesher
culling rule shape (correct matrix for full cubes), save/replay
(key-palette stores `zc:glass` fine; family keys append), Faithful
licensing/tiles (source tiles present at both resolutions).

---

## 6. Open questions for owner

1. **Step 1+2 now?** Clear glass → Cutout + alpha-presence dilation
   is small, dependency-free, and fixes the double-frame look in
   every window today. Recommend yes, ahead of Phase 0.
2. **Stained/tinted timing**: with basics family wave (needs B2
   sorting + atlas headroom check), or defer until after
   mining/items? Recommend: after Phase 0 schema, before panes.
3. **Pane wave scope**: full 17×32 with waterlogging (B4+B5 engine
   work, L), or clear pane only first as the shape-engine pilot?
   Recommend clear pane pilot to prove B4/B5, then generated colors.
4. **Connected textures**: vanilla Java has none (border every
   face). Faithful likewise. Confirm we stay vanilla (no CTM
   engine) — recommend yes; revisit only as a resource-pack feature.
5. **Zombie-reinforcement spawn exception** on stained glass:
   replicate the quirk or keep spawn_surface=false uniformly?
   Recommend uniform false until reinforcements exist as a mechanic.

---

## 7. Size estimate

- Glass itself: **S** — row exact, tile assigned; step 1+2 are
  hours, step 4 (spawn flag enforcement) hours once schema bit lands.
- Full-cube family (stained+tinted): **M** — 17 rows + 17 tiles ×2
  packs + B2 quad sorting (the real cost) + culling/light tests.
- Panes: **L** — B4 shape engine + B5 waterlogging + 544 states +
  placement connection logic; bought once for panes/fences/walls/
  bars/stairs.
- Shared systems gating full parity: Phase 0 schema (incl. new
  spawn_surface/sight_opaque/beam flags), mining/drops/loot/items,
  smelting/crafting, atlas growth past 64 tiles (B3).
