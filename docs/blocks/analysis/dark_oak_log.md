# dark_oak_log — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json`/`items.json`, local dump), Minecraft Wiki (Log /
Stripped Log infobox map-colour lists, Map item format colour table,
Dark Oak / Dark Forest), `docs/blocks/analysis/spruce_log.md`
(template + species-descriptor design §4.1, referenced not
re-derived), `dark_oak_sapling.md` (MegaOnly growth, 2x2 detection),
`dark_oak_planks` wave-5 row, our code at HEAD `16fbf43` (registry
205 states, atlas 77/256 tiles). Headline: dark_oak_log is
mechanically oak_log again — 12-state family, hardness/blast 2/2 —
with two species-specific twists. First, its map colour is
**degenerate: 26 COLOR_BROWN on every axis and every variant**
(top, bark, stripped, wood all 26), the only overworld log whose
top/bark pair collapses; the descriptor row is `(26, 26)` and any
clone arm (oak 13/34, spruce 34/26, pale 14/11) is wrong in at
least one direction. Second, it is the trunk of the only
**mega-only** tree among the early species: no 1x1 dark oak ever
grows from a sapling, the natural trunk is 2x2 with irregular
horizontal branch logs, and the biome (dark forest) plus its
structures (woodland mansion, badlands mineshaft supports, pillager
outpost, ancient city) are the log's real consumers. The row is
trivial data once the spruce-wave descriptor exists; without it,
dark oak is clone #6 in BLOCK-LIST order (spruce 71, birch 72,
jungle 73, acacia 74, cherry 75, dark oak 76) and must not be
hand-cloned. What exists around it today: `dark_oak_planks`
(wave 5, map 26, fuel 300, in `PLANKS` group) and
`dark_oak_sapling` (wave 8, stage 0/1, correctly never grows
alone — but also never grows as 2x2, because there is no log or
leaves to grow into). The survival loop is open at both ends.

## 1. Minecraft spec

### 1.1 The block and its family (26.1 dump-verified)

`minecraft:dark_oak_log`, rotated pillar, **3 states**
`axis ∈ {x,y,z}`, default `axis=y` (block id 55, states 154–156).
End-grain caps perpendicular to axis, near-black bark elsewhere.
Family, same shape as oak/spruce, all hardness **2.0**, blast
**2.0**, `mineable/axe`, no correct-tool requirement (drops itself
by hand), filterLight 15, emission 0, full cube, stack 64:

| Block | 26.1 block/state ids | Difference |
|---|---|---|
| `dark_oak_log` | 55 / 154–156 | bark sides, end caps; 2x2 tree trunk + branches |
| `stripped_dark_oak_log` | 66 / 186–188 | axe-strip placed log, axis kept, 1 durability, irreversible |
| `dark_oak_wood` | 77 / 219–221 | bark all six faces; craft 4 logs 2x2 → 3 |
| `stripped_dark_oak_wood` | 85 / 243–245 | stripped grain all faces; axe-strip wood, or 4 stripped logs → 3 |

Break times identical to oak/spruce (hand 60 ticks, wooden axe 30,
stone 15, copper 12, iron 10, diamond 8, netherite 7, gold 5).
Silk/Fortune no effect. Explosion drop decay 1/power (JE).
Placement axis from clicked face, one item per variant, breaking
any axis drops that variant's item. Axe-use strips same-axis, use
beats placement (oak_log §1.4).

### 1.2 Map colour — the degenerate pair (Wiki-verified)

Rotated-pillar rule (spruce_log §1.2): axis=y shows top colour,
axis=x/z bark colour, stripped shows inner colour, wood inherits
the log's axis function. For dark oak both colours are the same:

- **26 COLOR_BROWN everywhere** — log axis=y, log axis=x/z,
  stripped log (all axes), wood (all axes), stripped wood (all
  axes). Coincides with dark_oak_planks 26 (already in our props
  arm) and with spruce's *bark* colour.

Evidence: Wiki Log infobox colour list has two entries per species
except dark oak (and the nether stems), which has one (26); the
Map item format colour table lists "Dark Oak (Planks, Log,
Stripped Log, Wood, Stripped Wood, …)" under 26 with **no "(side)"
qualifier** — contrast "Spruce Log (side)" under 26 and "Spruce
(Log (vertical), …)" under 34 in the same table. Stripped Log
infobox likewise gives dark oak a single 26.

Consequences: (a) descriptor row `map_top: 26, map_bark: 26` —
the axis branch in props becomes unobservable for this species,
so the test must assert 26 on all 12 states, not a pair
difference; a future "simplify to one colour" refactor keyed on
dark oak would silently break every other species. (b) Clone
traps: oak arm gives 13/34 (both wrong), spruce arm gives 34/26
(top wrong, bark right by coincidence — the dangerous half-pass),
pale arm 14/11 (both wrong).

### 1.3 Fire, fuel, crafting, tags

Identical to spruce_log §1.3 with species substitution; not
re-derived:

- Flammability **ignite 5 / burn 5**, `logs_that_burn`; JE no
  direct lava ignition. ⚠ Wiki-generic, not in dump.
- Fuel **300 ticks** all four variants; smelt any variant →
  charcoal. ⚠ Wiki-generic.
- Crafting: **1 any-of-4 → 4 dark_oak_planks** shapeless (⚠ dump
  lists only the log variant, known limitation); **4 dark_oak_log
  → 3 dark_oak_wood**; **4 stripped → 3 stripped wood** (2x2,
  `needs_table: false`). Same `craft_first` planks-vs-wood
  priority collision as spruce §2 — inherited, not re-litigated.
- Tags: `dark_oak_logs`, `logs`, `logs_that_burn`, `mineable/axe`.
  `#logs` consumers: campfire/smoker ingredients, leaf-decay
  anchor for any species' leaves.
- Sound wood, instrument bass, friction 0.6, push NORMAL, opaque
  conductor, suffocates, mob-spawn surface. ⚠ Wiki-generic.

### 1.4 Generation: dark forest, 2x2 mega trunk, structures

- **Biome**: dark forest only (roofed forest pre-1.13). Dense
  dark oaks with broad flat canopies close the roof; hostile mobs
  spawn under it in daytime — that darkness is a *lighting*
  consequence of canopy density + dark_oak_leaves opacity, not a
  log property, but it is the biome's identity and the reason
  canopy shape/density parity matters when terrain lands. Mixed
  oak/birch, huge mushrooms, leaf litter, pumpkins on the floor
  (floor blocks are their own BLOCK-LIST entries).
- **Tree shape**: trunk **2x2** axis=y logs, irregular branch logs
  attached to the trunk (horizontal, axis=x/z — the main natural
  source of lying dark oak logs, and the case lying-bark UV
  rotation debt shows on), wide flat canopy, dirt forced under
  the trunk even over air/water/cliff. Exact trunk height range,
  branch placement probabilities and canopy radii are
  configured-feature data `[verify]` (dark_oak_sapling.md flags
  the same); do not guess parameters (granite-pocket precedent).
  Vines cover trunk logs on some generated trees ("dying" variant
  ⚠ [verify rate]) — decoration, worldgen-only.
- **Sapling growth output** (spec in `dark_oak_sapling.md`):
  MegaOnly — single sapling never grows, parks at stage 1, eats
  bone meal; 2x2 square, any member advancing consumes all four;
  clearance 3x3 column ≥7 above the NW sapling plus 5x5
  unobstructed for the top 3 layers, no horizontal clearance at
  base. Grown tree = same 2x2 trunk + branches + canopy; no
  vines. This block only needs to *be* the placed states
  (axis=y trunk, axis=x/z branches).
- **Structures** (all deferred systems, recorded so the row is
  not wired wrong): woodland mansion (dark forest + pale garden;
  logs/planks/stripped as beams and pillars, plus two rooms with
  **1x1 dark oak trees that cannot be grown** — structure-placed,
  not a growth mode), badlands mineshaft supports (dark oak, not
  spruce — spruce_log §1.4 cross-ref), pillager outpost, ancient
  city. Wood/stripped variants never generate in trees; mansion
  uses stripped variants as building material ⚠ [verify which].
- **Leaves pairing**: dark_oak_leaves (BLOCK-LIST 114) drop
  saplings 5%, sticks 2%, and **apples 0.5%** like oak ⚠ [verify
  — apple is oak+dark-oak only, the clone trap recorded in the
  sapling analyses]. Log's role: decay anchor via `#logs`.

## 2. ZaCraftntion today

- **No dark oak log family at all**: no registry row, item, tile,
  pack entry, or recipe. Present neighbours: `dark_oak_planks`
  (state 178, map 26, fuel 300, `PLANKS` group — creative-sourced,
  no log to craft from) and `dark_oak_sapling` (197/201, Cross,
  support pop, fuel 100). Sapling growth: `sapling.rs` oak-only
  ("only oak has a tree today"); dark oak stage-1 parking is
  accidentally correct for singles and wrong for 2x2 — there is
  no MegaOnly grower kind yet, and no log/leaves states to place
  even if there were.
- **Descriptor not yet landed**: HEAD still has oak-hardcoded
  `oak_log_family`/`oak_log_family_state` (builtin.rs:86/108)
  plus the pale wood clone; leaves anchor is
  `oak_log_family(state).is_some()` (leaves.rs:28) — the live
  pale bug from spruce_log §2. Dark oak's implementation is
  therefore *sequenced behind* the spruce-wave descriptor
  (spruce_log §4.1): if that lands, dark oak is one descriptor
  row `(26, 26)` + 12 states + 4 items + 4 tiles + 3 recipes,
  zero new match arms. If it doesn't, dark oak must not become
  clone #6 — that is the whole point of doing spruce first.
- **Terrain**: 5 biomes, oak trees only, no dark forest, no 2x2
  trunk placer (oak growth/terrain placers are 1x1 columns; the
  2x2 trunk + branch placer is new code shared with mega
  spruce/jungle/pale — `zc-trees` composable placer from the
  sapling analyses), no structures at all (mansion/mineshaft/
  outpost/ancient city all absent), no vines.
- **Textures**: Faithful source present unbundled both
  resolutions: `dark_oak_log.png` (bark), `dark_oak_log_top.png`
  (end), `stripped_dark_oak_log.png`,
  `stripped_dark_oak_log_top.png`, `dark_oak_leaves.png` under
  `~/workspace/faithful-ref/{f32,f64}/…/block/`. Wood reuses bark
  tile, stripped wood reuses stripped side — 4 tiles. Atlas
  77/256, no capacity constraint. No tint (dark oak leaves are
  biome-tinted in MC ⚠ — leaves-wave concern, log tiles untinted).
- Engines already species-agnostic once the row exists: mining/
  loot, blast/piston/spawn/conduction/suffocation, save palette
  (key-based), lighting (opacity 15), creative inventory (axis
  exclusion via descriptor `log_family`, per spruce §4.1 step 8).
- Shared absences inherited: fire engine (5/5 data only),
  furnace/charcoal, lying-log UV rotation (branch logs expose
  it), strip in viewer not zc-sim, recipe shape/chooser.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Species existence | 12 states + 4 items + 4 tiles | nothing dark-oak-log anywhere; planks+sapling stranded | **High** for this block; trivial data under descriptor |
| 2 | Descriptor prerequisite | data-driven species | oak helpers + pale clone; spruce §4.1 not yet landed | **High architectural** — dark oak is clone #6 if sequenced wrong |
| 3 | Map colour | 26 everywhere (degenerate pair) | no row; spruce clone half-passes (bark 26 ✓, top 34 ✗) | Low, but the half-pass makes it the sneakiest clone trap |
| 4 | Recipes | any-of-4 → 4 dark_oak_planks; 4→3 wood; 4 stripped→3 | planks exist, no log recipe; wood recipe missing all species | Medium; priority collision inherited |
| 5 | Axe-strip | log→stripped, wood→stripped wood, axis kept | oak only, viewer-side | Medium — falls out of descriptor |
| 6 | Leaf anchor `#logs` | any log anchors any leaves | oak only; pale broken live | Medium — fixed by descriptor `is_log` |
| 7 | MegaOnly 2x2 growth | 2x2 saplings → 2x2 trunk + branches + canopy | sapling parks forever (single ✓ by accident, 2x2 ✗); no leaves | **High** for survival loop; needs leaves + MegaOnly grower + 2x2 placer |
| 8 | Dark forest worldgen | dense 2x2 trees, closed canopy, daytime darkness | oak-only, 5 biomes, no dark forest | High for renewable source; separate terrain work |
| 9 | Structures | mansion (incl. 1x1 trees), badlands mineshaft, outpost, ancient city | no structures | Medium — recorded, not this row |
| 10 | Flammability/fuel/charcoal | 5/5, 300, charcoal | fields exist via descriptor; no fire/furnace | Medium, shared |
| 11 | UV rotation, lying bark | grain along axis; branch logs common | absent | Low–Medium, shared pillars, more visible here |
| 12 | Mining/drops/piston/spawn | §1.1 | engines done | Low — data entry |

## 4. Parity plan

### 4.1 Row itself — S, data entry under the spruce descriptor

Assumes spruce_log §4.1 descriptor landed (oak+pale migrated,
`log_family`/`is_log`/`stripped_form`, meshing `LOG_TILES`,
generic props/sim/strip/anchor). If it has not, this wave's first
step is that migration, not a dark oak clone.

1. Registry: 12 states `opaque_cube(…, 2.0, Axe)`, keys
   `zc:dark_oak_log`, `zc:dark_oak_log/axis_x`, `…/axis_z`,
   likewise `stripped_dark_oak_log`, `dark_oak_wood`,
   `stripped_dark_oak_wood` (axis=y = bare key, slash form per
   spruce §6 Q5). Descriptor row: name `dark_oak`,
   `map_top: 26, map_bark: 26`, ignite/burn 5/5, fuel 300,
   planks key `zc:dark_oak_planks`, complete. Props fall out:
   blast 2, Wood sound, drop per variant, requires_correct_tool
   false, spawn_surface true, push NORMAL.
2. Items: 4 × `fuel_block(key, axis_y_state, 300)`, stack 64.
   `DARK_OAK_LOGS` any-of group from descriptor base keys —
   species-exact, never added to oak's `LOGS` group (birch_log
   recipe trap).
3. Meshing/packs: 4 tiles (bark/end/stripped-side/stripped-end)
   into faithful-32x + faithful-64x, pack.toml entries, License
   v4 hygiene as oak; tile names `dark_oak_log_side/end`,
   `stripped_dark_oak_log_side/end`. No tint.
4. Recipes: `any_of DARK_OAK_LOGS ×1 → 4 dark_oak_planks`;
   `4× dark_oak_log → 3 dark_oak_wood`;
   `4× stripped_dark_oak_log → 3 stripped_dark_oak_wood`;
   `needs_table: false`. Order per spruce §6 Q2 decision
   (planks-first recommended there).
5. Strip/placement/anchor/creative-filter: no dark oak code —
   descriptor generics cover all four; verify by test (§4.3).

### 4.2 Growth + biome — sequenced, not this row

- **MegaOnly grower + 2x2 placer** (`dark_oak_sapling.md` plan):
  grower kind in sapling descriptor (single = park + eat bone
  meal when bone meal exists; 2x2 detection shared with
  spruce/jungle/pale SingleOrMega), clearance rules §1.4,
  validate-then-commit, trunk 2x2 axis=y, branch logs axis=x/z,
  canopy dark_oak_leaves distance-7 non-persistent. Needs
  dark_oak_leaves (28 states) — leaves wave is the unlock, same
  as spruce. Exact shape parameters from Mojang
  configured-feature data or owner-approved approximation —
  `[verify]`, never guessed.
- **Dark forest biome**: biome selection + dense placement +
  mixed oak/birch + huge mushrooms + floor litter; canopy
  closure daytime-darkness is emergent from density + leaves
  opacity — measure light under canopy in test, don't hardcode
  darkness. Separate terrain programme.
- **Structures**: mansion/mineshaft/outpost/ancient city consume
  the row as data when structure system exists; 1x1 mansion
  trees are structure templates, explicitly not a growth mode.
- `--` criteria proposal: 12 states + items + tiles + placement
  axis + strip both conversions + planks/wood recipes + map 26
  on all 12 + leaf anchor. Growth/biome/structures/fire/furnace/
  UV-rotation recorded shared deferrals (owner confirms, §6).

### 4.3 Allocation needs (claiming NO ids — main agent ledger assigns)

- This family: **12 block state ids, 4 item ids, 4 tile ids**.
  Relative to HEAD: registry 205 → 217, tiles 77 → 81/256 — but
  spruce/birch/jungle/acacia/cherry log families queue ahead in
  BLOCK-LIST order, so absolute ids are the ledger's, not this
  file's. No capacity issue either way.
- BLOCK-LIST interleaving: dark_oak_log 76 →
  stripped_dark_oak_log 87 → dark_oak_wood 98 →
  stripped_dark_oak_wood 106 → dark_oak_leaves 114. Recommend
  allocating the 12-state family together in the dark_oak_log
  wave (descriptor row all-or-nothing), marking stripped/wood
  entries with it — same call as spruce §4.3.
- Tests (exact assertions, when implemented): all 12 states
  hardness/blast 2/2, ignite/burn (5,5), axe,
  requires_correct_tool false, drop = own variant, **map colour
  26 on every one of the 12** (degenerate-pair regression);
  placement 6 faces → axis y/y/z/z/x/x per variant; meshing
  axis=x log East/West = end tile, wood all bark, stripped wood
  all stripped-side; strip axis=z log → stripped axis=z,
  durability −1, wood → stripped wood, stripped → no-op;
  mining hand 60 / wooden axe 30 / diamond 8, drops 1;
  recipes each variant → 4 dark_oak_planks (not oak/spruce),
  4 logs → 3 wood, 2 dark oak + 2 oak logs → no wood,
  4 stripped → 3 stripped wood; anchor: oak leaves beside
  dark_oak_log any axis/variant get distance 1; anti-drift:
  dark oak descriptor row differs from spruce only in
  name/keys/states/map pair/planks key; both packs resolve
  4 tiles, not `missing`. Growth tests belong to the leaves/
  MegaOnly wave: single sapling stage-1 + forced rolls ×100 →
  no tree; 2x2 → 2x2 trunk column present, all four saplings
  consumed, branch log axis ∈ {x,z} exists `[shape params
  verify]`.

## 5. Architecture blockers

- **B1 (sequencing): descriptor before species #6.** Spruce
  §4.1 is the prerequisite; dark oak adds no new descriptor
  requirements (degenerate map pair fits the existing
  `map_top`/`map_bark` fields — a useful proof the table shape
  is right). Landing dark oak as a hand clone because its wave
  came up before the migration would repeat the pale mistake at
  larger scale.
- **B2 (survival loop): dark_oak_leaves + MegaOnly grower +
  2x2 placer.** Log alone closes nothing: sapling cannot grow
  (correctly alone, incorrectly as 2x2), canopy block absent,
  no dark forest source. Leaves wave + sapling-descriptor
  grower kind are the unlocks; placer shared with mega
  spruce/jungle/pale (`zc-trees`).
- **B3 (worldgen): no dark forest, no structures.** Renewable
  natural source and all structure consumers deferred to
  terrain/structure programmes; family ships
  crafting/creative-first with `--` criteria stating so.
- **B4 (shared, pre-existing): fire, furnace/charcoal, UV
  rotation, strip in viewer, recipe shape/chooser.** Inherited
  unchanged from spruce §5; branch logs make UV rotation more
  visible here than in 1x1 species.
- Non-blockers checked: state-id space, atlas (77/256), save
  palette (explicit keys), lighting/physics (full opaque cube),
  items any-of groups, sapling row already present (no
  allocation conflict with growth wave).

## 6. Open questions for owner

1. Confirm sequencing: dark oak family lands only after/on top
   of the spruce descriptor migration (recommended), even if
   BLOCK-LIST order reaches it first in a wave batch?
2. `--` scope: family+recipes+strip+anchor+map-26 now,
   MegaOnly growth/dark forest/structures/fire/furnace as
   recorded deferrals — or hold `--` until the 2x2 loop closes
   with dark_oak_leaves? (Same question as spruce §6 Q3; answer
   once for all log species.)
3. Allocate all 12 states in the dark_oak_log wave despite
   BLOCK-LIST interleaving (recommended, spruce precedent)?
4. Tree shape parameters (trunk height, branch probability,
   canopy radii) for the growth/biome waves: Mojang
   configured-feature data pull vs owner-approved approximation?
   Needed before MegaOnly placer, not before this row.

## Uncertainty flags

- Map colour **26 uniform** is Wiki-sourced two ways (Log
  infobox single entry; colour table lists all dark oak variants
  under 26 without "(side)"); minecraft-data carries no map
  colours. High confidence; verify in a Mojang data-generator
  pull if one happens for other reasons.
- Flammability 5/5, fuel 300, charcoal, sound wood, instrument
  bass, planks from wood/stripped variants: Wiki-generic log
  rules; dump carries none. Low risk, flagged per convention.
- Dark oak leaves apple drop 0.5%: Wiki memory, `[verify]` in
  leaves wave (oak+dark-oak only is the recorded trap).
- Tree height/branch/canopy parameters, vine coverage rate,
  mansion stripped-variant usage, exact clearance interaction
  with branch logs: `[verify]` against configured-feature data
  in the growth/biome waves, not guessed here.
- Structure list (mansion, badlands mineshaft, outpost, ancient
  city) Wiki-sourced; exact log variants/axes per structure
  belong to structure-template work.

## Size estimate

Dark oak family itself: **S** (12 states + 4 items + 4 tiles +
3 recipes + 1 descriptor row, zero behaviour code under
descriptor). Descriptor prerequisite: **M shared**, already
scoped in spruce_log §4.1 — dark oak must not pay it twice or
clone around it. MegaOnly growth + leaves + dark forest:
separate waves per `dark_oak_sapling.md`.
