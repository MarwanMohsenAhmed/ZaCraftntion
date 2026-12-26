# Block analysis: `white_stained_glass_pane` (`minecraft:white_stained_glass_pane` → `zc:white_stained_glass_pane`)

Status: **studied, awaiting owner approval** (no code changed by this report).
Sources, in the program's priority order:

1. Structured dump: `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json`
   and `items.json`, cross-checked against `1.21.11`. Rows read in full:
   `white_stained_glass_pane`, `glass_pane`, `white_stained_glass`.
2. Minecraft Wiki semantics for stained glass panes, glass panes, stained
   glass, beacon beams, and map colours. Constants absent from the dump are
   flagged where they still need decompiled-data verification.
3. Our code: `crates/zc-registry/src/{lib,builtin}.rs`,
   `crates/zc-meshing/src/{mesher,tiles}.rs`,
   `crates/zc-physics/src/shapes.rs`, `crates/zc-behavior/src/lib.rs`,
   `crates/zc-items/src/lib.rs`, `crates/zc-render/src/shader.wgsl`, the
   prior analyses `glass_pane.md` and `white_stained_glass.md`, and the
   Faithful source tiles under `~/workspace/faithful-ref/f{32,64}/`.

Headline: `white_stained_glass_pane` is absent entirely. It is **not** a
white version of a thin slab and not merely the full stained-glass cube made
narrow: it is one member of the 17-block pane/bars connection family, with
**32 states** (`east/north/south/west` connection booleans × `waterlogged`),
a multipart post-plus-arms union shape, neighbour-derived state that must
recompute immediately, translucent blended rendering, and a beacon-beam tint
consumer. The apparently reusable white stained-glass row is itself a clone
trap: it currently uses `RenderLayer::Cutout`, while its Faithful side tile
is mostly alpha 102/255, below our shader's 0.5 cutout threshold. Copying
that row would discard most of the pane face. `--` should be held until
connection recompute, union collision/raycast, multipart translucent meshing,
family-aware internal-face handling, and the recipe all land together; beacon
tinting and Silk Touch can be named deferrals only if the owner accepts them.

---

## 1. Minecraft spec

### 1.1 Identity, states, and family

| Property | Value | Source |
|---|---|---|
| Registry name | `minecraft:white_stained_glass_pane` | blocks.json |
| Block id, 26.1 dump | 500; states 11460–11491 (**32**) | blocks.json |
| Block id, 1.21.11 dump | 498; states 11258–11289 (**32**) | blocks.json |
| State properties | `east`, `north`, `south`, `west`, `waterlogged`; all bool | blocks.json |
| Default state | 11491 in 26.1; connection-bit interpretation `[verify bit order]` | blocks.json |
| Item form | `minecraft:white_stained_glass_pane`, stack 64 | items.json |
| Support / gravity | none; it floats and never needs support below | Wiki |
| Random tick | no | Wiki/general block behaviour |
| Renewable | yes, through glass/dye crafting | Wiki |

The stained-pane family is 16 colours × 32 states = **512 states**. Adding
clear `glass_pane` gives 17 pane blocks × 32 = **544 states**, before iron
and copper bars, which share the same connection machinery. White must
therefore be implemented as a descriptor row, not as 32 hand-written special
cases. The descriptor needs at least: colour identity, side tile, pane-top
tile, render layer, map colour, sound, drop rule, and beacon tint.

### 1.2 Numeric and behavioural properties

| Property | Value | Notes |
|---|---:|---|
| Hardness | **0.3** | dump + Wiki |
| Blast resistance | **0.3** | dump `resistance` |
| Assigned tool | **none** | every tool mines at hand speed; 9 ticks / 0.45 s by the normal hardness formula |
| Harvest gate | none for breaking; drop is enchantment-gated instead | see §1.3 |
| Emission | **0** | dump `emitLight` |
| Light filtered / opacity | **0** | dump `filterLight`; it neither dims nor colours ordinary light |
| Transparent | yes | dump |
| Render type | **translucent blended** | unlike clear pane's cutout rendering |
| Map colour | **0 `NONE`** | important: unlike full white stained glass, whose map colour is dye-family white |
| Note-block instrument | hat | Wiki |
| Sound group | glass | Wiki |
| Flammable / fuel | no / no | Wiki/general |
| Friction | 0.6 default | no special surface physics |
| Push reaction | normal | piston push and sticky pull; counts toward 12 |
| Waterlogged piston move | water is stripped | pane-family rule |
| Redstone | non-conductor; does not relay power | transparent-block rule |
| Comparator output | none | no block entity/state output |
| Mob spawning | not a valid spawn surface | thin/non-full shape; also no zombie-reinforcement exception for panes |
| Suffocation | no | non-full transparent shape |
| Enderman pickup | no | general rule |
| Beacon beam | **tints the beam white/dye colour** | same effect as full stained glass; stacked colours average in beam order |
| Cartography map locking | **no** | only clear glass pane locks a map; stained panes do not |

Mob line-of-sight needs one verification pass before coding:
`glass_pane.md` records glass/panes as sight-opaque for AI, while
`white_stained_glass.md` records stained glass as see-through with a
`[verify]` marker. Do not silently inherit either claim. The safe analysis
position is: light opacity is definitely 0; `sight_opaque` is a separate
AI predicate and must be pinned from Java behaviour/decompiled data.

### 1.3 Mining, drops, crafting, and generation

- **Drops itself only with Silk Touch; otherwise nothing.** The dump's
  `drops: []` is the non-Silk case. Fortune does not create a drop. Explosion
  destruction likewise should not yield the pane.
- Crafting route 1, bulk: **6 white stained glass → 16 white stained glass
  panes** in two rows of three.
- Crafting route 2, dyeing panes: **8 clear glass panes around 1 white dye
  → 8 white stained glass panes**.
- There is no reverse recipe back to stained glass or clear panes, and no
  re-dyeing a white pane to another colour.
- White stained glass itself is made from 8 clear glass + white dye; white
  dye comes from bone meal or lily of the valley. The full survival chain
  therefore also depends on smelting sand/red sand into glass.
- Natural generation: white stained glass panes occur in plains village
  temples. Structure generation is absent in ZaCraftntion, so this is a
  recorded consumer, not a reason to fake terrain generation.
- Trail-ruins suspicious-gravel loot includes some other stained-pane
  colours, but white is not the colour pinned by the sources checked here;
  do not add it to that loot table by family symmetry without verification.

### 1.4 Connection rules — the identity of the block

- The four horizontal booleans are **derived from neighbours**, not chosen
  directly by the player. They are computed at placement and recomputed on
  every relevant neighbour change in the same tick.
- A pane arms toward neighbouring panes/bars of any colour/material in the
  bars family: white connects to red stained pane, clear pane, iron bars,
  and copper bars. Colour equality is irrelevant to connection.
- It also arms toward a neighbouring block presenting the required sturdy
  face in that horizontal direction. It does not arm toward air, fluids,
  leaves, or partial shapes lacking that sturdy face.
- The exact connectable set for fences, walls, gates, trapdoors, slabs,
  stairs, and similar partial blocks is Java per-block data. It must be
  pinned against decompiled `IronBarsBlock`-family attachment logic before
  implementation; the Wiki summary is the acceptance floor. Bedrock edge
  cases must not be imported.
- Connections are horizontal only. Stacked panes do not arm vertically;
  each cell has its own post/arms.
- Placing a connectable neighbour extends the arm immediately; breaking it
  retracts the arm immediately. A scheduled one-tick-late recompute leaves a
  visibly floating arm or a gap in a window wall and is not parity.
- Explicit command-set connection states are not durable identity: the next
  neighbour update derives them again.

### 1.5 Geometry, collision, raycast, and rendering

- Multipart model: a centred **2×2 px post** (`7/16..9/16` on x and z, full
  height) plus a 2 px-thick, full-height arm from the post to each connected
  cell edge.
- Unconnected = bare post. East+west or north+south = straight 2 px wall.
  Two adjacent arms = L/corner. Three = T. Four = cross.
- **Collision, outline, projectile, and raycast shape are the same union of
  up to five boxes.** A single bounding AABB is wrong: for an L-shaped pane
  it blocks/targets the empty quadrant; for a post-only pane an 8/16 centred
  fallback is four times too thick in each horizontal axis.
- Side faces use `white_stained_glass.png`; horizontal edges and arm end
  caps use `white_stained_glass_pane_top.png`. Both tiles were verified in
  the Faithful f32 and f64 source clones.
- Faithful alpha measured from the source PNGs:
  - side tile f32: 890 pixels alpha 102, 124 alpha 163, 10 alpha 155;
    f64 has the same proportions (3580/496/20). There are no fully opaque
    or fully transparent side pixels.
  - pane-top tile f32: 896 transparent, 128 alpha 230; f64: 3584
    transparent, 512 alpha 230. The visible edge strip is translucent too.
- Therefore the correct render layer is **Translucent**, with cropped UVs on
  arm faces and no alpha-test discard. Our cutout shader discards alpha
  below 0.5, so alpha-102 pixels (0.4) would disappear if the current
  stained-glass template were copied.
- Internal faces between connected panes/bars need family-aware handling.
  Two adjacent white panes normally have different state ids because their
  connection bits differ, so state-id equality cannot decide culling. The
  mesher must know which faces are internal to the connected multipart
  union and avoid doubled translucent frames inside a window wall, while
  still drawing faces against different colours/materials where Minecraft
  does. Exact same-colour/different-colour/arm-end rules need pin tests from
  the multipart model, not a generic full-cube rule.
- Opacity 0 means no light attenuation beyond normal distance falloff and no
  coloured light. A white pane roof/wall does not darken the room behind it.

### 1.6 Waterlogging

- The pane is waterloggable: placement into water, or bucket interaction,
  gives the same cell a contained water source. Water can flow from
  non-solid faces, can be removed by bucket, and follows waterlogging
  interaction rules with lava.
- `waterlogged` is half of the 32-state allocation. Allocating only the 16
  dry states now and appending wet states later is an append-only one-way
  layout choice shared by clear panes, all stained panes, and bars.

### 1.7 Beacon tint

- A white stained glass pane directly in a beacon beam tints the beam with
  the white dye colour, exactly as a full white stained glass block does.
- With multiple stained blocks/panes stacked in the beam, the first sets the
  colour and each additional layer averages its dye RGB with the current
  beam RGB, in bottom-to-top order.
- Clear panes pass the beam unchanged; tinted glass blocks it rather than
  tinting it. Those are negative cases the future beacon implementation
  must not blur together.
- The pane descriptor should carry an explicit beam tint rather than deriving
  it from map colour: white pane map colour is 0 `NONE`, but its beam tint
  is still white. This is a concrete clone trap.

---

## 2. ZaCraftntion today

### 2.1 What exists

- Full `zc:white_stained_glass` exists at state **760**, with item row and
  Faithful side tile **301**. All 16 full stained-glass colours exist at
  states 760–775, tiles 301–316.
- Its row is `glass_def`: hardness 0.3, opacity 0, emission 0, no face
  occlusion, `FullCube`, no tool, collision true — but
  `RenderLayer::Cutout`.
- Its props arm (`key.ends_with("_stained_glass")`) sets blast 0.3, dye map
  colour, glass sound, `drop = None`, and `spawn_surface = false`.
- Registry currently has 926 builtin definitions plus implicit air
  (**927 states**, ids 0–926). Tile count is **454/1024**, so atlas space is
  no longer the blocker it was when `glass_pane.md` was written.
- Faithful source clones contain all 16 `*_stained_glass_pane_top.png`
  tiles. White needs **one new bundled tile** (pane top); its side tile can
  reuse tile 301. The full stained-pane family needs 16 pane-top tiles and
  can reuse the 16 existing stained-glass side tiles.
- Only yellow and red dye items exist. There is no white dye item, no clear
  glass pane, and no stained-glass-pane recipe.

### 2.2 What is absent

No `white_stained_glass_pane` state, item, pane-top tile, recipe, connection
descriptor, or beacon consumer exists. More importantly, the three systems
identified in `glass_pane.md` are still absent:

1. **Multi-box union shape.** `BlockShape` remains
   `Empty/FullCube/SlabBottom/SlabTop/NonFull/Cross`. `NonFull` resolves to
   one AABB through duplicated tables in `zc-meshing/src/mesher.rs`
   (`non_full_extents`) and `zc-physics/src/shapes.rs` (`non_full_shape`),
   with a centred 8/16 fallback. Neither can represent post-plus-arms, and
   collision/raycast APIs return `Option<Aabb>`, singular.
2. **Immediate neighbour-derived recompute.** `BehaviorEngine::
   neighbor_changed` still returns only deduplicated `ScheduleRequest`s. It
   cannot rewrite a neighbouring pane's connection bits during the same edit
   application. There is no sturdy-face predicate or bars-family membership
   predicate in the registry.
3. **Family-aware meshing/culling.** Full-cube cutout/translucent culling is
   `neighbor_id != block_id`. Connected white panes have different ids, and
   a white pane beside a red pane or iron bars is a different block again.
   `NonFull` face emission only checks whether a single box face is flush;
   it has no multipart arm/end-cap logic or cropped-UV model.

### 2.3 Clone traps in the current tree

- **Cutout trap:** copying `glass_def` gives `RenderLayer::Cutout`. The
  shader discards alpha `< 0.5`; most of the white side tile is alpha 102,
  so the broad face would vanish and only higher-alpha border/streak pixels
  would remain. This also means the existing full stained-glass cubes need
  a render-layer audit; the pane wave should not entrench their layer.
- **Suffix trap:** `key.ends_with("_stained_glass")` does **not** match
  `zc:white_stained_glass_pane`. A naive pane row would fall through to
  defaults: blast 0 instead of 0.3, stone sound instead of glass, and a
  self-drop instead of Silk-only/no-drop. Broadening the suffix naively is
  also wrong because it would assign the dye map colour, while the pane's
  map colour is 0 `NONE`.
- **Spawn/sight defaults:** shape-derived defaults would make a `NonFull`
  pane non-spawn-surface, which is correct, but `sight_opaque` would follow
  opacity 0 and become false without resolving the AI sight question in
  §1.2. Both fields should be explicit in the family descriptor.
- **Recipe trap:** the 6 → 16 recipe can resolve as soon as the pane item
  exists because white stained glass exists. The 8 clear panes + white dye
  → 8 recipe cannot: both clear pane and white dye are absent. Landing only
  the first recipe is honest if recorded; claiming both would be fake.
- **Inventory trap:** without variant hiding, creative inventory would show
  up to 32 white pane states instead of one item entry. Leaves precedent is
  a hardcoded hiding list; the pane family should not add 544 manual cases.

---

## 3. Gap table

| # | Gap | Severity | Notes |
|---|---|---|---|
| 1 | No 32 states / item / pane-top tile | blocker, identity | allocation is small: 32 states, 1 item, 1 new tile for white |
| 2 | No multi-box union shape in meshing + physics + raycast | blocker | shared with clear pane, bars, fence, wall, stairs |
| 3 | No immediate neighbour recompute seam | blocker | schedule-only `neighbor_changed`; arm lag is observable |
| 4 | No sturdy-face / bars-family connection predicate | blocker | exact Java attach table still `[verify]` |
| 5 | Current stained template is Cutout, pane must be Translucent | high | alpha 102 side face would be discarded by cutout shader |
| 6 | Family-aware internal-face culling absent | high | state-id equality fails across connection states/colours |
| 7 | Waterlogged half of allocation | medium | 32 now vs 16 dry now is append-only one-way |
| 8 | Silk-only drop unrepresentable | medium | land `drop = None` + recorded Silk alternative |
| 9 | Second recipe blocked | medium | clear pane + white dye absent; 6 → 16 can land |
| 10 | Beacon beam tint consumer absent | medium | descriptor must carry tint separately from map colour 0 |
| 11 | Sight-opacity predicate unresolved | medium | prior analyses conflict; pin before coding |
| 12 | Creative-inventory variant hiding | low | 32 states must collapse to one entry |
| 13 | Plains village temple generation absent | low | structure consumer, recorded only |

---

## 4. Plan (dependency-ordered)

1. **Pin the Java tables first**: exact sturdy-face/connectable set,
   same/different-colour internal-face rules, sight-opacity, and default
   state bit layout. Use decompiled data where available; Wiki rules are
   the acceptance floor.
2. **Shared multi-box shape model** (owning: `zc-registry` descriptor, one
   box-list function consumed by `zc-meshing` and `zc-physics`): state →
   fixed-capacity union of boxes. Retire the duplicated `NonFull` extents
   tables into this model so meshing, collision, raycast, placement overlap,
   and entity ground queries cannot drift. Panes/bars/fence/wall/stairs all
   consume it.
3. **Immediate neighbour-update seam** at edit application (owning:
   `zc-behavior` + sim/composition root): after any edit, neighbours with
   derived state recompute in the same tick, including replay determinism.
   Pane connection bits are a proving consumer alongside stair shape.
4. **Pane/bars family descriptor**: clear pane, 16 stained panes, iron bars,
   and copper bars as rows carrying hardness/blast/tool/drop/render layer/
   map colour/sound/beam tint/tiles. White row: 0.3/0.3, no tool, opacity 0,
   emission 0, Translucent, map 0, glass sound, drop none (Silk recorded),
   spawn-surface false, explicit sight predicate from step 1.
5. **Registry allocation**: 32 white states in one contiguous family layout
   (dry+wet decision in §5), one item stack 64, one new pane-top tile in
   both Faithful packs, side tile reusing white stained glass. Prefer
   landing all 16 stained panes in the same descriptor wave: 512 states and
   16 tiles, with white as the audited representative.
6. **Meshing**: multipart post/arm quads, cropped UVs, pane-top tile on
   horizontal edges and arm caps, translucent pass, family-aware internal
   faces. Pin tests: post-only, straight, corner, T, cross; white-white
   connected run has no doubled internal frame; white-red and white-iron
   connections arm correctly; pane against stone shows no face inside the
   stone; alpha-102 face survives because layer is Translucent.
7. **Physics/raycast**: union-box collision and targeting from the same box
   list as meshing, with an agreement test. Pin: entity cannot pass a
   straight pane wall; can pass beside a post-only pane; ray through the
   empty quadrant of an L misses; ray through an arm hits.
8. **Placement and neighbour updates**: initial bits derived from
   neighbours, no facing choice; placing/breaking neighbours extends and
   retracts arms same-tick; placement into water sets `waterlogged` if the
   wet half is allocated.
9. **Recipes and inventory**: 6 white stained glass → 16 panes immediately;
   8 clear panes + white dye → 8 when clear pane and white dye land. One
   creative-inventory entry per colour.
10. **Deferred, recorded**: Silk Touch drop, beacon tint/mixing, plains
    village temple generation, mob pathing barrier treatment, translucent
    sorting verdict on Vega with overlapping panes/water.

`--` recommended only after steps 1–9 land with pin tests and Marwan's
visual verdict on a connected white window wall. Beacon tint and Silk Touch
are identity consumers; whether they block `--` is an owner criteria call,
not something to decide silently.

---

## 5. Owner questions

1. **Waterlogged allocation**: allocate all 32 states per pane colour now
   (wet half inert until waterlogging lands) or 16 dry now and append wet
   later? Recommendation: allocate 32 to keep the 544-state pane family
   layout uniform.
2. **Family wave scope**: white alone as template, all 16 stained panes, or
   clear + stained + bars together? Atlas now has room (454/1024); the
   descriptor proof is stronger if at least clear + white + one bars row
   land together, because cutout/translucent/gate/drop contrasts are all
   exercised.
3. **Existing stained cubes**: fix their `Cutout` → `Translucent` layer in
   the same wave, after a Vega visual check, or leave them until a separate
   glass audit? The alpha measurements say the current layer is wrong.
4. **`--` criteria**: hold for beacon tint + Silk Touch, or accept them as
   named deferrals once connection/shape/render/recipe parity lands?
