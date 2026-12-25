# birch_log — deep analysis and parity plan

Sources: minecraft-data Java 26.1 + 1.21.11 `blocks.json` (identical rows
for this family), Minecraft Wiki `Log` / `Birch` / map-art table
(semantics, map colours), `birch_planks.md` + `birch_sapling.md` +
`oak_log.md` (sibling analyses), ZaCraftntion code at `cb86f97`.
No `spruce_log.md` exists yet, so oak (full family) and pale oak wood
(partial second species) are the two precedents in code. **Birch is the
third log species and the descriptor deadline**: oak is hand-written,
pale oak was cloned as a special case, and a third clone is how this
becomes ten copies of the same logic.

## 1. Minecraft spec (exact)

### 1.1 Identity and states

`minecraft:birch_log`, rotated pillar, **3 states** `axis ∈ {x, y, z}`,
default `axis=y` (dump: block id 51, states 142–144). End-grain caps on
the two faces perpendicular to `axis`, white bark with black flecks on
the other four. Family — four blocks, each `axis` ×3 = **12 states**:

| Block | Dump id | Difference |
|---|---|---|
| `birch_log` | 51 | white bark sides, pale end-grain caps |
| `stripped_birch_log` | 62 | pale stripped grain sides, ring caps; axe-strip only |
| `birch_wood` | 73 | white bark on **all six** faces; crafted 4 logs 2×2 → 3 |
| `stripped_birch_wood` | 81 | stripped grain all six; 4 stripped logs → 3, or axe-strip birch_wood |

All four share (dump-verified, identical to oak): hardness **2.0**,
blast resistance **2.0**, `mineable/axe`, filterLight 15, emission 0,
full-cube collision/selection, stack 64, drops itself with any tool
including bare hand (no tier gate, no Fortune/Silk effect), tags
`logs`, `logs_that_burn`, `birch_logs`, `mineable/axe`,
`overworld_natural_logs` [verify tag list against Mojang tag data —
dump carries no tags].

### 1.2 Map colours — the white-bark trap

Axis-dependent, and **not** oak's 13/34 and not uniformly birch-planks
2. Birch is the species where bark colour and end colour diverge most:

| State | Map colour |
|---|---|
| `birch_log axis=y` | **2 SAND** (end grain, RGB 247,233,163) |
| `birch_log axis=x/z` | **14 QUARTZ** (white bark side) |
| `stripped_birch_log` any axis | **2 SAND** |
| `birch_wood` any axis | **2 SAND** [verify — see below] |
| `stripped_birch_wood` any axis | **2 SAND** |

Cross-checked in `birch_planks.md`: Wiki map-art table lists birch
log (vertical)/stripped/wood under `2 SAND`, and the log *side* is
14 QUARTZ. The `birch_wood` row is the one to re-verify before `--`:
by oak's pattern (wood = bark colour on all axes, PODZOL 34) one
would predict QUARTZ 14 for birch_wood, but the map-art listing says
SAND 2 — wood blocks take a constant map colour, and birch's constant
is apparently SAND, not the bark colour. Do not "fix" it to 14 by
analogy; verify against Mojang block registration data. Pale oak wood
already carries the same class of inferred-colour debt in code
(`builtin.rs` pale arm: quartz 14 / stone 11, marked verify).

### 1.3 Placement, mining, stripping

Identical mechanics to oak (`oak_log.md` §1.2–1.4), species-blind:

- Axis from **clicked face**: top/bottom → y, north/south → z,
  east/west → x. Same for stripped/wood forms. One item per form;
  breaking any axis drops that form's item.
- Mining: hand 60 ticks (3.0 s), wooden axe 30, stone 15, iron 10,
  diamond 8 (hardness 2.0 formula; copper/gold/netherite rows in
  oak_log.md §1.3). Always self-drop.
- Axe right-click strips log → stripped log, wood → stripped wood,
  **same axis**, 1 durability, irreversible, no drop. Use beats place.
- Explosion: blast 2.0; JE drop decay 1/power (TNT → 25%) unless
  gamerule off — shared explosion-parity gap, not birch-specific.

### 1.4 Fire, fuel, smelting

- Flammability **5 / 5** (encouragement/flammability), all four forms,
  same as every overworld log. JE lava quirk: no direct lava ignition.
- Furnace fuel **300 ticks** (1.5 items) per log/wood/stripped form.
- Smelting any form → **1 charcoal**.
- Note-block instrument **bass**, sound group `wood`, friction 0.6,
  push reaction NORMAL, opaque redstone conductor, suffocates,
  spawn surface on top, leaf-decay anchor via `#logs` (any species'
  leaves — birch log anchors oak leaves in Minecraft, axis/form
  irrelevant).

### 1.5 Recipes (species-exact — the LOGS trap)

- **1 birch log form (any of the four) → 4 birch_planks**, shapeless.
  Species matters: birch never yields oak planks and vice versa.
- **4 birch_log (2×2) → 3 birch_wood**; **4 stripped_birch_log →
  3 stripped_birch_wood**. (This recipe is missing even for oak today
  — see §2.)
- Tag consumers via `#logs` / `#birch_logs`: campfire (3 logs),
  smoker (4 logs), hanging sign (6 stripped + 2 chain, species-exact
  stripped form). Birch planks already satisfy `#planks` (landed
  wave 5); the missing half is this source recipe.

### 1.6 Generation — birch forest

- **Birch forest**: birch trees only, dense. **Old-growth birch
  forest**: tall ("super") birch — straight trunk well above normal
  height (to ~13 [verify exact distribution]; `birch_sapling.md`
  pins sapling-grown tall chance at **0%**, worldgen-only).
- **Forest**: oak + birch mix. **Meadow**: occasional lone oak/birch.
  Dark forest small birch share [verify]. Proportions/densities are
  configured-feature + biome data, not in the dump — exact parity
  needs a Mojang worldgen data pull or explicitly approximate shapes
  (granite-pocket / sapling precedent).
- Normal birch tree: straight trunk **5–7**, no branches, blob canopy
  radius 2 (oak-like layers, slightly narrower top [verify foliage
  placer params]). Trunk axis=y. No 2×2 form.
- Bee nests generate on some birch (and oak) in birch forest /
  old-growth / meadow / flower forest [verify chance]; fallen birch
  logs in birch biomes since 1.21.2 [verify — if adopted, first
  natural axis=x/z log source]. Villages use oak/spruce, not birch
  (plains village stripped oak); birch log is otherwise not a
  structure staple [verify].

## 2. ZaCraftntion today

**Birch log does not exist.** No state, item, tile, or recipe. What
exists around it: `birch_planks` (174, map 2, `#planks` member),
`birch_sapling` (188/193) whose stage-1 growth **stalls forever**
(`zc-behavior/src/sapling.rs`: "only oak has a tree today", other
species advance stage and wait), and no birch leaves. So birch planks
are creative-only and the sapling is a dead end until this family +
birch leaves land.

The oak family machinery birch would clone is spread over **seven
hand-written touchpoints**, and pale oak wood already added a parallel
clone at most of them:

1. **Registry rows + helpers** (`zc-registry/src/builtin.rs`): oak
   12 states non-contiguous (legacy 8 = axis=y, 125–135 appended),
   `oak_log_family_state(family, axis)` / `oak_log_family(id)` match
   tables; pale oak wood 183–185 with its own
   `pale_oak_wood_state/is_pale_oak_wood`. Registry now 204 states.
   Key naming is already inconsistent: oak `zc:oak_log_axis_x` vs
   pale `zc:pale_oak_wood/axis_x` — pick one convention for birch
   (recommend slash-props form; never rename oak, save compat).
2. **Props arm** (`apply_minecraft_props`): oak key-prefix arm
   hardcodes map 13/34 + drop resolution by prefix chain; pale has a
   separate arm with inferred colours. A generic `_log`/`_wood` arm
   written carelessly would also catch future species with wrong
   colours — per-species (end, bark) colour pair must be data.
3. **Meshing** (`zc-meshing/src/tiles.rs`): oak family match arm
   computes end-face from (family, axis); pale wood is a single-tile
   arm (bark all faces, correct only because only the wood form
   exists). Tiles 76/256 — atlas growth already landed (16×16,
   `[u64;4]` tint mask), so 4 birch tiles are not a capacity issue.
   Lying-log bark UV rotation still missing for oak (grain runs
   vertical on top/bottom faces of axis=x/z) — birch inherits it.
4. **Placement** (`zc-sim/src/interaction.rs`): two cloned
   clicked-face blocks (pale, then oak). A third clone is the smell.
5. **Stripping** (viewer example, not sim): axe-use checks
   `oak_log_family` only — pale oak wood cannot even be stripped
   today, and stripping living in the viewer instead of a sim
   use-on-block path is pre-existing debt birch would deepen.
6. **Leaves anchor** (`zc-behavior/src/leaves.rs`):
   `computed_distance` anchors only on `oak_log_family` — a birch log
   beside oak leaves would not stop decay, wrong vs `#logs`. (Birch
   leaves themselves don't exist; oak-only leaves maintenance is the
   same descriptor debt on the leaves side.)
7. **Items/recipes** (`zc-items/src/lib.rs`): 4 oak fuel rows +
   pale wood row; `LOGS` group = 4 oak forms feeding
   `zc:oak_planks`. **Trap: adding birch keys to `LOGS` makes birch
   logs craft oak planks.** Needs per-species log groups
   (`BIRCH_LOGS` → birch planks) or a species recipe table. The
   4→3 wood recipe exists for no species (no shaped/quantity-4
   same-item recipe yet — check `craft_first` expressiveness:
   `any_of (group, 4)` summed across forms would wrongly accept
   2 log + 2 stripped; Minecraft requires 4 of the *same* form, so
   this needs exact-key ingredients ×4, which the recipe schema
   already supports as `ingredients: &[("zc:birch_log", 4)]`).
8. **UI creative filter** (`zc-ui/src/state.rs`): hardcoded raw-id
   exclusion list for axis variants (125|126|128|…|184|185) — every
   species appends 8 more ids by hand. Descriptor-driven
   "is state variant" predicate should replace the list.
9. **Terrain** (`zc-terrain`): 5 biomes (Ocean/Plains/Forest/Desert/
   RockyHills), oak-only trees (`features.rs::tree_in_cell`, trunk
   4–6). No birch forest biome, no species parameter on tree
   placement. Forest biome currently grows pure oak where Minecraft
   mixes birch in.

Faithful textures: `birch_log.png`, `birch_log_top.png`,
`stripped_birch_log.png`, `stripped_birch_log_top.png` all present
unbundled in f32 **and** f64 sparse clones. No tint (white bark is
baked into the texture). Wood/stripped-wood reuse side tiles.

## 3. Gap table

| Property / behavior | Minecraft | Ours | Severity |
|---|---|---|---|
| 12 states (4 forms × axis) | yes | absent | **High** |
| Map colours 2 / 14 axis rule | §1.2 | no row; oak arm would give 13/34 | Medium (clone trap) |
| Placement axis, stripping, mining, drops | species-blind mechanics | exist, oak-wired only | Medium (descriptor) |
| 1 form → 4 birch planks | species-exact | no recipe; `LOGS` trap §2.7 | **High** (planks source) |
| 4 log → 3 wood / 4 stripped → 3 | shaped 2×2 | missing for all species | Medium |
| Fuel 300 / charcoal smelt | yes | fuel data pattern exists; no furnace | Low (shared) |
| Leaf anchor `#logs` any species | yes | oak only | Medium |
| Birch sapling grows birch tree | trunk 5–7 + canopy | stalls at stage 1; needs birch leaves too | **High** (loop) |
| Birch forest / old-growth / forest mix | §1.6 | 5 biomes, oak-only trees | High for `--`, deferrable for row |
| Faithful tiles ×4 | in upstream packs | unbundled | Low (copy) |
| Flammability 5/5 | data | schema field exists, no fire engine | Low (shared) |
| Lying-log UV rotation | grain along axis | missing (oak too) | Medium (shared meshing) |
| Creative filter axis hiding | item not states | hardcoded id list | Low (descriptor fixes) |

## 4. Parity plan (descriptor-first)

**Step 0 — species descriptor (the actual work).** One table in
zc-registry, e.g. `LogSpecies { name, states: [Option<BlockStateId>;
12] /* family×axis, sparse for oak legacy + pale partial */, tiles:
(side, end, stripped_side, stripped_end), map_end, map_bark,
planks_key }` with rows for oak (migrated, ids unchanged), pale oak
(wood-only row, other slots `None` until its log wave), birch (new).
Generic helpers replace the clones: `log_family_of(id) ->
Option<(species, family, axis)>`, `log_family_state(species, family,
axis)`, `is_log(id)` (`#logs` predicate), `stripped_form(id)`.
Consumers rewired once: props arm (colours/drop from descriptor),
meshing end-face arm, sim placement (one block), viewer strip (any
species; move to sim use-on-block if that wave is open), leaves
anchor (`is_log`), UI variant filter (`log_family_of` + axis≠y or
family-form item rule). Oak behaviour must be bit-identical after
migration — existing tests are the proof.

**Step 1 — birch rows.** Append 12 states (parent allocates ids; no
claim here), keys `zc:birch_log`, `zc:birch_log/axis_x`, … per §2.1
convention, `opaque_cube(…, 2.0, Axe)`, props via descriptor:
blast 2.0, flammability 5/5, sound Wood, map per §1.2, drop = form
item. 4 tiles appended (birch side/end, stripped side/end),
`TILE_NAMES` + both `pack.toml` + copy 8 Faithful PNGs (32/64),
credit already in pack. 4 items, fuel 300 each.

**Step 2 — recipes.** `BIRCH_LOGS` group (4 forms) → 4 birch_planks
(any_of summed is fine here — Minecraft accepts any single form,
count 1); exact-key 4×birch_log → 3 birch_wood and
4×stripped_birch_log → 3 stripped_birch_wood; **also add the missing
oak pair** while here (same schema, closes oak debt). Rename `LOGS`
→ `OAK_LOGS` for honesty. Charcoal smelt waits for furnace (data
note only).

**Step 3 — growth loop (needs birch_leaves wave).** `grow_birch` in
sapling.rs beside `grow_oak`: trunk 5–7, canopy shape per §1.6
[verify params], clearance rules shared. Until birch leaves exist,
birch log alone still unblocks: planks source via creative/terrain,
stripping, beams. Sequence log+leaves together if the wave allows —
sapling stall is user-visible.

**Step 4 — terrain (for `--`, separable).** Birch forest biome +
old-growth variant (tall birch) + forest oak/birch mix; species
parameter on `tree_in_cell`/placer shared with sapling growth
(pure shape function, terrain + behavior consume — same extraction
`birch_sapling.md` already recommends). Bee nests / fallen logs
deferred unless owner pulls them in.

**Tests (exact):** descriptor round-trip all oak ids unchanged
(8=y log … 135) and pale 183–185; birch placement 6 faces →
y/y/z/z/x/x per form; strip axis=z birch log → stripped axis=z,
durability −1, birch_wood → stripped_birch_wood; map colours
axis=y 2, axis=x 14, stripped 2, wood 2 [pending §1.2 verify];
meshing end tile only on axis faces, wood bark all faces;
1 stripped_birch_wood → 4 birch_planks and **not** oak planks;
4 birch_log → 3 birch_wood, 2+2 mixed forms refused; birch log
anchors oak leaves distance=1; creative inventory shows 4 birch
items, no axis variants; save round-trip axis=x.

## 5. Architecture blockers

- **B1 — No species descriptor (the blocker this block exists to
  force).** Seven touchpoints §2, two species already cloned
  differently (oak full, pale partial + different key convention +
  unstrippable). Spruce/jungle/acacia/cherry/dark-oak/mangrove logs
  are all queued behind birch in BLOCK-LIST order; each clone
  multiplies the rewire cost. Descriptor must handle sparse rows
  (oak legacy id, pale wood-only) — a naive `base + family*3 + axis`
  contiguous scheme cannot express existing ids. Not a redesign of
  the registry: one const table + generic helpers, append-only ids
  untouched.
- **B2 — Stripping in the viewer, not sim.** Third consumer of
  use-on-block (lever, strip, future hoe/shovel/bone-meal). Birch
  works either way via descriptor, but every species added before
  the sim use-path lands is another viewer special case. Recommend
  descriptor now, use-path when tool-use wave opens; do not block
  birch on it.
- **B3 — Tree shape generation duplicated by design.** Terrain oak
  placer vs behavior `grow_oak` vs future `grow_birch` + birch
  forest. Extract pure species-parameterised shape function once
  (birch_sapling.md §plan) or accept three diverging tree shapes.
  Exact Minecraft shapes need Mojang configured-feature data —
  statistical parity is an owner decision, flagged in §6.
- **B4 — Recipe schema exactness.** 4→3 wood needs same-form ×4;
  schema supports exact-key ingredients today, but one-key
  `craft_first` priority ordering must not let 4 birch logs craft
  planks (4× recipe) when the player wanted wood, or vice versa —
  grid UI eventually solves intent; until then recipe order is a
  UX decision (recommend planks first, matches oak today).
- Non-blockers checked: atlas 76/256, tint mask `[u64;4]`, state-id
  space, save palette keys, lighting/physics (opaque cube all
  forms), Faithful availability both resolutions.

## 6. Open questions for owner

1. Descriptor migration of oak+pale in the birch wave (recommended,
   §4 Step 0), or birch-only clone and descriptor at spruce? Every
   wave of delay adds a clone; pale already shows the drift
   (unstrippable, different keys).
2. Birch log alone, or log+leaves+sapling-growth as one loop wave?
   Log alone leaves the sapling stalling and planks terrain-less.
3. Terrain scope for `--`: birch forest + old-growth + forest mix
   now, or row+loop first and biome later (creative/sapling source
   meanwhile)? Exact tree params: Mojang data pull vs approximate?
4. `birch_wood` map colour SAND 2 (map-art listing) vs QUARTZ 14
   (bark analogy) — verify against Mojang data before locking;
   same verification pass should settle pale oak wood's inferred
   14/11.
5. Fallen birch logs + bee nests in generation scope, or deferred?
6. Key convention: slash-props (`zc:birch_log/axis_x`, pale style)
   going forward, oak legacy keys frozen? (Recommend yes.)

## 7. Size estimate

Descriptor + oak/pale migration + consumer rewire: **M** (the real
cost, paid once for all 10 log species). Birch rows/tiles/items/
recipes on top: **S**. Growth loop: S–M with birch leaves. Terrain
biome + tall birch: **M**, separable. `--` additionally waits on
fire/furnace/UV-rotation shared systems, same as oak.
