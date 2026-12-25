# mangrove_log — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json`/`recipes.json`, local dump), Minecraft Wiki (Log /
Stripped Log map-colour tables, fetched 2026-12-25),
`docs/blocks/analysis/spruce_log.md` (template + descriptor design),
`mangrove_planks.md` + `mangrove_propagule.md` (siblings, tree spec),
our code at HEAD `16fbf43` (registry 205 states, atlas 77/256 tiles).
Headline: the log family itself is mechanically oak/spruce with map
pair **28 COLOR_RED (top) / 34 PODZOL (bark)** — but mangrove is the
one species whose trunk does not stand on the ground. The tree is
held up by `mangrove_roots` prop roots that seek ground up to 5
blocks out and 11 down, convert mud they pass through into
`muddy_mangrove_roots`, and waterlog in the swamp shallows; the
renewal item is a hanging propagule, not a sapling, and mangrove
leaves drop no propagules. So this block's row is trivial data under
the spruce descriptor, while its *source chain* is the hardest tree
feature in the game plus three sibling blocks (roots, muddy roots,
leaves) and a biome. Planks (180) and standing propagule (199/203)
already exist stranded: planks have no log to craft from, the
propagule stage-advances but grows nothing.

## 1. Minecraft spec

### 1.1 The block and its family (26.1 dump-verified)

`minecraft:mangrove_log`, rotated pillar, **3 states** `axis ∈ {x,y,z}`,
default `axis=y` (block id 57, states 160–162). End-grain caps on the
faces perpendicular to axis, grey-brown bark on the other four.
Family, same shape as oak/spruce, all hardness **2.0**, blast **2.0**
(logs are blast 2, planks blast 3 — clone error flagged in
mangrove_planks §1.3), `mineable/axe`, no correct-tool requirement
(drops itself by hand), filterLight 15, emission 0, full cube,
stack 64:

| Block | 26.1 block/state ids | Difference |
|---|---|---|
| `mangrove_log` | 57 / 160–162 | bark sides, end caps; tree trunk + branches |
| `stripped_mangrove_log` | 69 / 195–197 | axe-strip a placed log, axis kept, 1 durability, irreversible; vermilion grain |
| `mangrove_wood` | 78 / 222–224 | bark on all six faces; craft 4 logs 2×2 → 3 (dump-verified) |
| `stripped_mangrove_wood` | 87 / 249–251 | stripped grain all faces; axe-strip mangrove_wood, or 4 stripped logs → 3 (dump-verified) |

Break times identical to oak/spruce (hand 60 ticks, wooden axe 30,
stone 15, copper 12, iron 10, diamond 8, netherite 7, gold 5).
Silk/Fortune no effect. Explosion drop decay 1/power (JE). Placement
axis from clicked face (top/bottom→y, north/south→z, east/west→x),
one item per variant, breaking any axis drops that variant's item.
Axe-use strips same-axis, use beats placement, sneaking does not
prevent it (oak_log §1.4).

Species-specific consumers of the stripped form: 6 stripped
mangrove logs (two rows of 3, middle empty) → 6 `mangrove_hanging_sign`
and → 6 `mangrove_shelf` (both dump-verified recipes). No other
species' stripped log substitutes — hanging signs/shelves are
species-exact, so the descriptor's per-species keys are load-bearing
beyond planks.

### 1.2 Map colours — the species numbers (Wiki-verified 2026-12-25)

Rotated-pillar rule: `axis=y` shows the top/inner colour, `axis=x/z`
the bark colour; stripped forms show the inner colour on all axes;
wood inherits the log's axis function despite bark on every face.
For mangrove (Wiki Log infobox, mangrove top/side sprites read
directly; Stripped Log list agrees):

- **Inner/top: 28 COLOR_RED** — log axis=y, stripped log, wood
  axis=y, stripped wood (all axes). Coincides with mangrove_planks
  28: the vermilion interior is the species colour.
- **Bark: 34 PODZOL** — log axis=x/z, wood axis=x/z. The grey-brown
  bark, same value as oak bark and as `mangrove_roots` (34 PODZOL,
  Wiki roots infobox) — a lying mangrove log and the roots under it
  are the same map colour, which is correct, not a copy error.

Clone traps: copying the oak arm gives y=13 (wrong) and lying=34
(right by accident — the dangerous half); copying spruce gives
34/26 (both wrong, and 34-on-top looks plausible because bark is
34); copying the planks value 28 for all axes loses the bark. The
pair (28, 34) must come from species data. Historical note: MC-249171
("map color for mangrove log is incorrect") is why older references
disagree; the current Wiki pair above is the one to implement
`[verify against Mojang data-generator pull if one happens]`.

### 1.3 Fire, fuel, crafting, tags

- Flammability **ignite 5 / burn 5** (log class, not planks 5/20);
  `logs_that_burn` member. ⚠ Wiki-generic, not in dump. Wiki Log
  infobox lists mangrove among logs that catch fire from lava;
  spruce_log §1.3 recorded a JE no-direct-lava-ignition quirk from
  oak_log §1.5 — the two statements need reconciling in the fire
  wave, not per species `[verify]`.
- Fuel **300 ticks** per item, all four variants; smelting any
  variant → 1 charcoal. ⚠ Wiki-generic log rules.
- Crafting: **1 mangrove log/wood/stripped/stripped-wood → 4
  mangrove_planks** shapeless (⚠ dump lists only the mangrove_log
  variant, item 142 → 44×4 — known dump limitation, mangrove_planks
  §1.2); **4 mangrove_log 2×2 → 3 mangrove_wood**; **4
  stripped_mangrove_log → 3 stripped_mangrove_wood** (both
  dump-verified shaped). **Roots and muddy roots yield no planks**
  (mangrove_planks §1.2) — only the trunk above the roots is
  planks-grade wood; adding roots to the species any-of group is
  the mangrove-specific recipe trap.
- Tags: `mangrove_logs`, `logs`, `logs_that_burn`, `mineable/axe`.
  `#logs` consumers: campfire (3), smoker (4); leaf-decay anchor
  for **any** species' leaves. **`mangrove_roots` is not in
  `#logs`** `[verify tag dump]` — roots do not anchor leaves, do
  not feed campfire/smoker log slots, and (per mangrove_planks
  §1.3, unverified there) may or may not be furnace fuel `[verify
  roots/muddy-roots fuel ticks before their rows land]`.
- Sound group wood, note-block instrument bass, friction 0.6, push
  NORMAL, opaque redstone conductor, suffocates, mob-spawn surface.
  ⚠ sound/instrument Wiki-generic.

### 1.4 Generation: prop roots, muddy conversion, branching trunk

Full tree spec lives in `mangrove_propagule.md` §1.6; the log-side
facts:

- Natural source is the **mangrove swamp** (mud, shallow water) and
  trial-chamber structures (Wiki Log generation list — the only
  structure using mangrove logs; no village type). Fallen mangrove
  logs do **not** generate (fallen trees are oak/spruce/birch/
  jungle/poplar only, Wiki). Wood/stripped variants never generate.
- **Prop roots**: the trunk base is elevated on a root pyramid.
  `mangrove_roots` (block 58, states 163–164: `waterlogged` bool;
  hardness/blast **0.7/0.7**, axe, filterLight **1**, map 34,
  non-full lattice model, drops itself) spreads up to **5 blocks
  horizontally** from the trunk base, seeking solid ground up to
  **11 blocks below** in a 9×9 area; roots in water are waterlogged,
  air roots are allowed, mud does **not** count as landing-solid.
- **Muddy conversion**: root cells passing through **mud** become
  `muddy_mangrove_roots` (block 59, states 165–167: axis x/y/z;
  0.7/0.7, **shovel**, opaque filterLight 15) instead of plain
  roots. Also craftable shapeless: **1 mud + 1 mangrove_roots → 1
  muddy_mangrove_roots** (dump-verified, items 32+143 → 144).
  Muddy roots are a propagule support block; plain roots are not
  `[verify support tag membership]`. Conversion is a tree-feature
  write, not a block interaction: placing roots into/against mud by
  hand does not convert, and muddy roots never revert.
- **Trunk/branches**: short main trunk (axis=y) with diagonal
  branches spreading up to 5 blocks out, branch logs axis following
  branch direction (x/z segments); overall up to ~27 tall, canopy
  ~17×17 (Wiki extremes `[verify]`). Canopy is `mangrove_leaves`
  (block 96, 28 states distance×persistent×waterlogged, 0.2/0.2,
  hoe, filterLight 1) with vine + hanging-propagule decorators and
  1% bee nest on growth. Leaves drop sticks only — **no propagule
  leaf loot**; renewal is hanging maturation under the canopy
  (propagule §1.3), so a grown tree that writes no hanging
  propagules breaks the loop even if trunk/roots/canopy are right.
- Growth clearance is mangrove-specific: ≥6 empty above the
  propagule; dirt and any log/wood/stripped variant in the volume
  do not block and stay in place (propagule §1.6) — wider
  replaceable-set than oak's, and it means a second mangrove can
  grow through the first one's trunk leaving logs interleaved.
- Exact root/trunk/foliage/decorator parameters are Mojang
  configured-feature data, not in the dump `[verify — data pull or
  explicit statistical approximation, owner call already open in
  propagule §6 Q3]`. Do not guess them into code.

## 2. ZaCraftntion today

- **No mangrove log family at all**: no registry row, item, tile,
  pack entry, or recipe. What exists around it: `mangrove_planks`
  (state 180, map 28, fuel 300, in `PLANKS` group — creative-only,
  no log to craft from), `mangrove_propagule` standing form only
  (199/203, wave 8: Cross, soil support, no light gate, stage
  advance; hanging age 0–4 form, waterlogged planting, and tree
  growth all deferred). No mangrove leaves, roots, muddy roots,
  mud, or clay anywhere in `crates/`.
- **Log machinery is still oak-hardcoded + pale clone** at HEAD
  `16fbf43` — the spruce_log §4.1 descriptor has not landed yet
  (wave 11 implementation pending; spruce/birch/jungle analyses all
  demand it). Touchpoints unchanged: registry helpers
  (`oak_log_family*` builtin.rs:86–108, `pale_oak_wood_state`
  :446), props string arms, meshing arm (tiles.rs:212), sim two
  axis arms (interaction.rs:120–136), viewer axe-strip gated on
  oak (viewer.rs:642), leaves anchor oak-only (leaves.rs:28 — pale
  wood beside oak leaves still does not anchor, live `#logs` bug),
  items `LOGS` = 4 oak keys → oak_planks. Mangrove sits at
  BLOCK-LIST line 78, after acacia/cherry/dark_oak/pale_oak logs
  (74–77): if the descriptor lands in the spruce wave as designed,
  mangrove is pure data; if clones continue, mangrove is clone #7
  and the migration debt is the story, not this block.
- **Sapling/growth**: `zc-behavior/src/sapling.rs` grows oak only;
  propagule stage-1 returns forever (no tree attempt), and there is
  no root placer, branch placer, decorator system, or runtime tree
  placer at all (terrain oak placer is generation-only). The
  propagule's support list is the generic soil set — mud/clay/
  muddy-roots supports cannot exist until those rows land.
- **Waterlogging**: leaves carry an inert waterlogged axis;
  propagule/roots waterlogging is load-bearing (underwater
  planting, submerged roots) and unbuilt (propagule §5 B2). A
  mangrove tree grown in water with dry roots is visibly wrong in
  exactly the biome it belongs to.
- **Terrain**: 5 biomes (Ocean/Plains/Forest/Desert/RockyHills),
  oak trees only. No mangrove swamp, no mud generation, no shallow
  warm-water edge. No survival source for log or propagule until
  biome/trader; creative/give first.
- **Textures**: Faithful source present unbundled both resolutions:
  `mangrove_log.png` (bark), `mangrove_log_top.png` (end),
  `stripped_mangrove_log.png`, `stripped_mangrove_log_top.png`,
  plus `mangrove_leaves.png`, `mangrove_roots_side/top.png`
  (animated, `.mcmeta`), `muddy_mangrove_roots_side/top.png` under
  `~/workspace/faithful-ref/{f32,f64}/…/block/`. Wood reuses bark
  tile, stripped wood reuses stripped side — 4 tiles for the log
  family. Atlas 77/256 — capacity not a constraint.
- Engines that already consume the row correctly once it exists:
  mining/loot (hardness/axe/self-drop), blast/piston/spawn/
  conduction/suffocation, save palette (key-based), lighting
  (opacity 15), creative inventory (axis-state exclusion must come
  from descriptor, not another hardcoded list). Recipe model:
  count-based + summed `any_of`, no shape, `craft_first` priority —
  spruce §2 consequences apply verbatim (species-exact 4→3 wood
  approximated; planks-vs-wood one-key collision, owner call
  already open).

## 3. Gap table

| # | Gap | MC | Ours | Sev |
|---|---|---|---|---|
| 1 | Species existence | 12 states + 4 items + 4 tiles | nothing mangrove-log anywhere | **High** for this block; trivial data under descriptor |
| 2 | Log-family generalization | 10+ species × 12, data-driven | oak helpers + pale clone, 7 touchpoints | **High architectural** — decided in spruce wave, mangrove inherits verdict |
| 3 | Map pair | top 28 / bark 34 (§1.2) | no row; oak clone 13/34 half-right, spruce 34/26 both wrong | Low, but the field clones get wrong |
| 4 | Recipes | any-of-4 → 4 mangrove_planks; 4→3 wood; 4 stripped→3; stripped→sign/shelf later | planks exist, no log recipe; wood recipe missing all species | Medium; roots-in-group trap §1.3 |
| 5 | Axe-strip | log→stripped, wood→stripped wood, axis kept | oak only, viewer-side | Medium — falls out of descriptor |
| 6 | Leaf anchor `#logs` | any log anchors any leaves; roots do not | oak only; pale broken live | Medium — fix + roots negative test |
| 7 | Prop roots + muddy conversion | roots seek ground ≤5 out/≤11 down, mud→muddy, waterlogged roots | no roots/muddy/mud blocks, no root placer | **High** for tree identity; sibling rows + feature |
| 8 | Propagule growth output | branching trunk, canopy, vines, hanging propagules, 1% bee nest | propagule stalls stage 1; no leaves | **High** for survival loop; hardest tree |
| 9 | Mangrove swamp worldgen | mud + shallow water + trees + hanging propagules | oak-only, 5 biomes, no mud | High for renewable source; separate terrain work |
| 10 | Flammability 5/5, fuel 300, charcoal | yes | fields exist; no fire/furnace engine | Medium, shared |
| 11 | UV rotation, lying bark grain | grain along axis | absent (oak B4); branch logs expose it most | Low–Medium, shared pillars |
| 12 | Mining/drops/piston/spawn | §1.1 | engines done, species-agnostic | Low — data entry |

## 4. Parity plan

### 4.1 Descriptor row (assumes spruce §4.1 lands; else this is clone #7)

Mangrove adds **zero design** to the descriptor: one `WoodSpecies`
row — name `mangrove`, 12 explicit state ids + slash keys
(`zc:mangrove_log`, `zc:mangrove_log/axis_x`, …, likewise stripped/
wood/stripped-wood, axis=y = bare key), `map_top: 28`,
`map_bark: 34`, ignite/burn 5/5, fuel 300, planks key
`zc:mangrove_planks`, `complete: true`. Props, meshing tiles
([bark, end, stripped_side, stripped_end]), sim placement axis,
viewer strip via `stripped_form`, leaves anchor via `is_log`, and
creative-inventory exclusion all derive from the table. If the
descriptor was rejected in the spruce wave, fallback is another
props arm with pair (28, 34) — flagged debt, and by mangrove the
clone count itself is the argument to revisit §6 Q1.

### 4.2 Mangrove family itself — S, data entry once ids allocated

1. Registry: 12 states `opaque_cube(…, 2.0, Axe)`; props from
   descriptor (blast 2, map 28/34, Wood sound, 5/5, drop per
   variant, requires_correct_tool false, spawn_surface true, push
   NORMAL).
2. Items: 4 × `fuel_block(key, axis_y_state, 300)`, stack 64.
3. Meshing/packs: 4 tiles (`mangrove_log.png`, `mangrove_log_top.png`,
   `stripped_mangrove_log.png`, `stripped_mangrove_log_top.png`)
   into faithful-32x + faithful-64x with pack.toml entries, License
   v4 hygiene as oak; tile names `mangrove_log_side/end`,
   `stripped_mangrove_log_side/end`. No tint (pre-coloured).
4. Recipes: `any_of MANGROVE_LOGS ×1 → 4 mangrove_planks` where the
   group is exactly the 4 log-family base keys — **roots/muddy
   roots excluded, negative-tested**; `4× mangrove_log → 3
   mangrove_wood`; `4× stripped_mangrove_log → 3
   stripped_mangrove_wood`; `needs_table: false`. Order per the
   open planks-vs-wood priority call (spruce §6 Q2, recommend
   planks-first). Hanging-sign/shelf recipes wait for those blocks
   but must reference the stripped key species-exactly when they
   land.
5. Strip/placement/anchor: no mangrove code under descriptor.

### 4.3 Sibling rows the tree needs (own BLOCK-LIST entries, sequenced)

`mangrove_roots` (line 79) and `muddy_mangrove_roots` (80) are the
next two entries after this block — analyse/land them as the
mangrove cluster, not as afterthoughts: roots 2 states
(waterlogged axis — mechanics per propagule §5 B2, or inert-axis
deviation recorded explicitly), 0.7/0.7 axe, filterLight 1 (opacity
1, cutout lattice — meshing shape is not a full cube visually;
collision full cube `[verify]`), map 34, self-drop, 2 tiles
(side/top, animated upstream — first-frame convention); muddy
roots 3 axis states, 0.7/0.7 shovel, opaque, axis tiles side/top,
craft mud+roots, propagule support. Then `mangrove_leaves`
(line 116, 28 states, descriptor leaves, **sticks-only loot, no
propagule drop**), `mud` + `clay` support/conversion inputs.
Allocation for this family: **12 state ids, 4 item ids, 4 tile
ids** (registry 205 → 217 if allocated next, tiles 77 → 81/256;
claiming NO ids — main ledger serialises, and acacia/cherry/
dark/pale log waves ahead in list order will move these numbers).
BLOCK-LIST interleaving: stripped_mangrove_log 90, mangrove_wood
99, stripped_mangrove_wood 108 — allocate the 12 together in the
mangrove_log wave (descriptor row is all-or-nothing), marking
stripped/wood entries with it, same recommendation as spruce §4.3.

### 4.4 Tree feature + biome (the actual parity cost, separate waves)

Root placer + branch trunk + blob foliage + decorators in
`zc-trees` per propagule §4 step 6: roots ≤5 out / ≤11 down,
landing-solid rules (mud excluded), mud→muddy-roots conversion
writes, submerged roots waterlogged, dirt/log clearance
non-blocking, vines + hanging propagules decorated, bee nest 1%
deferred until bees, edit-volume cap asserted (largest of any
tree), unloaded-chunk abort with no partial tree. Parameters from
Mojang configured-feature data or owner-approved statistical
approximation — never guessed (propagule §6 Q3, still open).
Mangrove swamp biome (mud, shallow water, tree density, hanging
propagule ages) is terrain-programme work; trial chambers later.
`--` criteria proposal: 12 states + items + tiles + placement axis
+ strip both conversions + planks/wood recipes (roots excluded) +
map pair 28/34 + leaf anchor. Growth/roots-feature/biome/fire/
furnace/UV are recorded deferrals with owners in propagule §4–6 —
or hold `--` until the propagule loop closes (§6 Q2).

### 4.5 Tests (exact assertions, when implemented)

- Rows: all 12 states hardness 2, blast 2, ignite/burn (5,5), axe,
  requires_correct_tool false, drop = own variant; map colours:
  log y=28, log x/z=34, stripped log all 28, wood y=28, wood x/z=34,
  stripped wood all 28.
- Anti-clone-drift: mangrove descriptor row differs from oak/spruce
  only in name/keys/states/map pair/planks key.
- Placement: 6 clicked faces → axis y/y/z/z/x/x per variant.
  Meshing: axis=x log East/West = end tile, other 4 = bark; wood
  all bark; stripped wood all stripped-side.
- Strip: axe on axis=z log → stripped axis=z, durability −1; axe
  on wood → stripped wood same axis; stripped → no-op.
- Mining: hand 60 ticks drops 1; wooden axe 30; diamond axe 8.
- Recipes: each of 4 variants → 4 mangrove_planks (not oak);
  **mangrove_roots and muddy_mangrove_roots → no planks** (once
  those rows exist); 4 logs → 3 wood; 2 mangrove + 2 oak logs → no
  wood; 4 stripped → 3 stripped wood.
- Leaves anchor: oak leaves beside mangrove_log (any axis/variant)
  distance 1, no decay; **leaves beside mangrove_roots only do
  decay** (roots not in `#logs`) — the mangrove-specific negative.
- Texture: both packs resolve all 4 tiles, not `missing`.
- Tree (feature wave): roots land on solids ≤11 below, spread ≤5,
  mud on root paths becomes muddy roots, submerged roots
  waterlogged, branch logs axis x/z present, hanging propagules
  decorated under canopy (forced RNG), dirt column in volume
  preserved, edit count ≤ cap, same seed → identical hash.

## 5. Architecture blockers

- **B1 (inherited decision): descriptor vs clones.** Spruce §4.1
  designed it; birch/jungle repeated the demand. Mangrove is
  species #7 in list order — under descriptor this block is an
  afternoon of data; under clones it is the seventh copy of seven
  touchpoints. Nothing mangrove-specific changes the design.
- **B2 (tree feature data): root placer parameters** are Mojang
  configured-feature data (attempt counts, column patterns,
  ground-search, decorator probabilities). Wiki geometry is not
  parity. Data pull vs statistical approximation is propagule
  §6 Q3 — decide before the feature wave, not during.
- **B3 (waterlogging mechanics):** roots + propagule + leaves all
  carry waterlogged axes that are gameplay here, not metadata
  (propagule §5 B2). Shipping roots with an inert axis repeats the
  leaves deviation in the one biome where players test it first.
- **B4 (survival loop):** log alone closes nothing — propagule
  stalls, leaves/roots/mud absent, no swamp. Sequencing cluster
  (log → roots → muddy roots → leaves → feature → biome) matters
  more than any single row; `--` scope must say so honestly.
- **B5 (shared, pre-existing):** fire engine (incl. lava-ignition
  reconciliation §1.3), furnace/charcoal, UV rotation (branch logs
  expose it), strip in viewer, recipe shape/chooser. Data lands
  with the row; engines consume later.
- Non-blockers checked: state-id space (205/65536), atlas (77/256),
  save palette (explicit keys), lighting/physics (full opaque
  cube), Faithful tiles both resolutions, summed `any_of` recipe
  groups already landed.

## 6. Open questions for owner

1. Descriptor verdict from the spruce wave applies here unchanged —
   if clones were chosen there, is mangrove (clone #7) the revisit
   point, or does the family ship as data either way?
2. `--` scope: family+recipes+strip+anchor now with
   roots-feature/biome as recorded deferrals (recommended, cf.
   spruce), or hold until propagule→tree→hanging-propagule loop
   closes?
3. Cluster sequencing: land roots + muddy roots (BLOCK-LIST 79–80,
   immediately after this block) in the same wave as the log
   family, so the trunk never ships without its prop roots — or
   strict list order?
4. Tree fidelity + waterlogging slice: propagule §6 Q3/Q6 still
   open (Mojang feature data vs statistical; minimal vs general
   waterlogging) — mangrove log is where they stop being
   propagule-local questions.
5. Allocate all 12 states in the mangrove_log wave despite
   BLOCK-LIST interleaving (stripped 90 / wood 99 / stripped wood
   108), marking those entries with it? (Recommended, spruce §4.3.)

## Uncertainty flags

- Map pair **28 COLOR_RED (top) / 34 PODZOL (bark)** read directly
  from Wiki Log infobox sprites 2026-12-25, stripped list agrees;
  dump carries no map colours. MC-249171 history means old
  references may show different values — verify on any Mojang
  data-generator pull.
- Flammability 5/5, fuel 300, charcoal, sound wood, instrument
  bass: Wiki-generic log rules, not in dump. Lava-ignition line
  conflicts with oak_log §1.5 quirk `[verify in fire wave]`.
- Planks from wood/stripped variants: Wiki-sourced; dump lists
  only mangrove_log → 4. Wood/stripped-wood 4→3 and muddy-roots
  craft: dump-verified.
- Roots not in `#logs`, roots/muddy fuel ticks, roots collision
  shape, muddy-roots propagule-support membership: flagged
  `[verify]` in §1.3–1.4 — settle from tag/loot data before roots
  rows land, they decide anchor/recipe/support tests.
- Tree extremes (~27 tall, 17×17), tall_mangrove variant, decorator
  probabilities, root-placer parameters: `[verify]` per propagule
  §1.6, not re-derived here.

## Size estimate

Mangrove family itself: **S** (12 states + 4 items + 4 tiles +
3 recipes, zero behaviour code under descriptor). Roots + muddy
roots cluster: **S–M** (5 states, waterlogged axis decision,
lattice meshing). The dominant cost is shared and already scoped
elsewhere: descriptor migration **M** (spruce §4.1), mangrove tree
feature **L** (propagule §4 step 6 — root placer is a real
algorithm, largest edit volume), waterlogging mechanics **M–L**,
mangrove swamp biome **L**. This block should ship as data in its
list-order wave and earn `--` on family criteria, with the loop
closing in the cluster/feature waves behind it.
