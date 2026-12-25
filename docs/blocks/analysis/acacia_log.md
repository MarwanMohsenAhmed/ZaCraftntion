# acacia_log — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json`, local dump), Minecraft Wiki (Log / Stripped Log /
Wood map-colour tables), `docs/blocks/analysis/spruce_log.md`
(descriptor design §4.1, followed here, not re-derived) +
`acacia_planks.md` + `acacia_sapling.md` (siblings) + `oak_log.md`,
our code at HEAD `16fbf43` (registry 205 states, atlas 77/256 tiles).
Headline: acacia_log is mechanically oak/spruce with an orange end
grain and grey bark — the family row is trivial data **if** the
spruce_log §4.1 species descriptor lands; without it this is clone
#4 of the oak log machinery (oak, pale wood, spruce, then acacia,
with birch/jungle/cherry/dark-oak/mangrove queued behind). What is
acacia-specific: map pair **top 15 COLOR_ORANGE / bark 11 STONE**
(no existing props arm is right; pale's inferred 14/11 gets the bark
right by coincidence and the top wrong), planks (176) and sapling
(190/195) already in tree but stranded (no log to craft planks from,
sapling stalls at stage 1), and the savanna tree is a **leaning,
forking trunk** with a flat umbrella canopy — the one growth shape
in the set that a straight-trunk parameterisation cannot fake, so
the survival loop needs the forking trunk placer from
`acacia_sapling.md`, not just a species row.

## 1. Minecraft spec

### 1.1 The block and its family (26.1 dump-verified)

`minecraft:acacia_log`, rotated pillar, **3 states** `axis ∈ {x,y,z}`,
default `axis=y` (block id 53, states 148–150). End-grain caps on
the faces perpendicular to axis, grey bark on the other four.
Family, same shape as oak/spruce, all hardness **2.0**, blast
**2.0**, `mineable/axe`, no correct-tool requirement (drops itself
by hand), filterLight 15, emission 0, full cube, stack 64:

| Block | 26.1 block/state ids | Difference |
|---|---|---|
| `acacia_log` | 53 / 148–150 | bark sides, end caps; tree trunk |
| `stripped_acacia_log` | 64 / 180–182 | axe-strip a placed log, axis kept, 1 durability, irreversible |
| `acacia_wood` | 75 / 213–215 | bark on all six faces; craft 4 logs 2×2 → 3 |
| `stripped_acacia_wood` | 83 / 237–239 | stripped grain all faces; axe-strip acacia_wood, or 4 stripped logs → 3 |

Break times identical to oak/spruce (hand 60 ticks, wooden axe 30,
stone 15, copper 12, iron 10, diamond 8, netherite 7, gold 5).
Silk/Fortune no effect. Explosion drop decay 1/power (JE).
Placement axis from clicked face (top/bottom→y, north/south→z,
east/west→x), one item per variant, breaking any axis drops that
variant's item. Axe-use strips same-axis, use beats placement,
sneaking does not prevent it (oak_log §1.4).

### 1.2 Map colours — the species numbers

Rotated-pillar rule (spruce_log §1.2): `axis=y` shows the top/inner
colour, `axis=x/z` the bark colour; stripped forms show the inner
colour on all axes; wood inherits the log's axis function despite
bark on every face. For acacia (Wiki planks/log tables, already
verified in `acacia_planks.md` §1: "acacia *log sides* are 11 STONE
grey bark while planks/end grain are orange"):

- **Inner/top: 15 COLOR_ORANGE** — log axis=y, stripped log, wood
  axis=y, stripped wood (all axes). Coincides with acacia_planks 15.
- **Bark: 11 STONE** — log axis=x/z, wood axis=x/z.

Clone traps, every direction: oak arm gives 13/34 (both wrong),
spruce gives 34/26 (both wrong), pale's inferred 14/11 gets bark
right by coincidence and top wrong, and copying the acacia_planks
row (15 everywhere) makes lying logs orange on maps. The pair
(15, 11) must come from species data — under the descriptor this is
two fields in one row; under cloning it is the fourth hand-written
chance to get it wrong.

### 1.3 Fire, fuel, crafting, tags

- Flammability **ignite 5 / burn 5** (log class, not planks 5/20);
  `logs_that_burn` member; JE quirk: no direct lava ignition
  (oak_log §1.5). ⚠ Wiki-generic, not in dump — no overworld-log
  exception known.
- Fuel **300 ticks** per item, all four variants; smelting any
  variant → 1 charcoal. ⚠ Wiki-generic log rules.
- Crafting: **1 acacia log/wood/stripped/stripped-wood → 4
  acacia_planks** shapeless (⚠ dump `recipes.json` lists only the
  acacia_log variant — known dump limitation, spruce_planks §1.2);
  **4 acacia_log 2×2 → 3 acacia_wood**; **4 stripped_acacia_log →
  3 stripped_acacia_wood** (shaped 2×2; fits inventory grid).
- Tags: `acacia_logs`, `logs`, `logs_that_burn`, `mineable/axe`
  (block+item; Wiki tag table). `#logs` consumers: campfire (3),
  smoker (4) ingredients; leaf-decay anchor for **any** species'
  leaves (axis/variant/species irrelevant).
- Sound group wood, note-block instrument bass, friction 0.6, push
  NORMAL, opaque redstone conductor, suffocates, mob-spawn surface.
  ⚠ sound/instrument Wiki-generic.

### 1.4 Generation and sapling growth (output side)

- Natural: acacia trees in savanna, savanna plateau, windswept
  savanna; savanna village buildings (logs axis x/z as beams,
  stripped variants). Wood/stripped-wood never generate; crafted/
  stripped only. Fallen acacia logs ⚠ [verify — fallen-tree
  generation is species-limited in JE; do not wire without data].
- Sapling growth output (full spec in `acacia_sapling.md` §1.4.1,
  not re-derived): **forking trunk placer**, base height 5 +
  rand 2 + rand 2; trunk leans diagonally 1–3 steps near the top,
  optional second fork 1–2 steps below the lean start running 1–3
  diagonal steps the other way; flat umbrella canopy (usually 2
  leaf layers, sometimes 3; tree ≈ 8 blocks tall). Three visible
  forms: diagonal trunk/single canopy, mid fork/two canopies,
  straight trunk through a small lower canopy to a higher second.
  **Branch/trunk logs are all placed `axis=y`** despite the diagonal
  lean — no axis=x/z in grown trees. Generated leaf distance must
  settle ≤ 6 from a log or the canopy decays (`acacia_sapling.md`
  §1.4.2) — the forking shape makes this a real constraint, not a
  formality: canopy cells overhang the fork ends by 1–3 blocks.
  Exact distributions are configured-feature data `[verify]` there;
  this block only needs to *be* the placed state, and to anchor
  acacia_leaves (28 states, BLOCK-LIST line 112, not yet landed).

## 2. ZaCraftntion today

- **No acacia log family at all**: no registry row, item, tile, pack
  entry, or recipe. What exists around it: `acacia_planks` (state
  176, map 15, fuel 300, in `PLANKS` tag group — creative-only,
  nothing crafts into it from a log), `acacia_sapling` (190,
  stage1 195, Cross shape, support pop, fuel 100 — growth stops at
  stage 1: `zc-behavior/src/sapling.rs` grows oak only). No
  acacia_leaves.
- **Log machinery is oak-hardcoded plus the pale clone**, exactly as
  inventoried in spruce_log §2 (six touchpoints: registry helpers +
  forked key naming, props string arms, meshing `tile_for_face`
  arms, sim axis-from-clicked-face arms, viewer-side axe-strip
  gated on `oak_log_family`, leaves anchor `oak_log_family(state)
  .is_some()` at `zc-behavior/src/leaves.rs:28`, items `LOGS` group
  = 4 oak keys → oak_planks). Nothing acacia-specific has been
  added since; the live pale-anchor bug (pale_oak_wood does not
  anchor oak leaves, violating `#logs`) is still open and acacia
  inherits it: an acacia log beside oak leaves would not anchor
  them, and future acacia leaves would decay off their own trunk.
- **One acacia-specific ordering trap**: the sapling props arm
  matches `key.contains("_sapling")` and its drop chain has
  `key.starts_with("zc:acacia") => "zc:acacia_sapling"`. Acacia log
  keys do not contain `_sapling`, so they cannot fall into that arm
  today — but any future prefix-based log arm must be ordered/tested
  against it, and the descriptor (§4.1 of spruce_log) removes the
  whole class by resolving keys through the species table instead
  of prefix matching.
- **Recipe model constraint** (spruce_log §2, unchanged): count-based
  ingredients + summed `any_of`, no shape, `craft_first` order =
  priority. Acacia consequences identical to spruce: 4→3 wood is
  species-exact single-key (model enforces no mixed-species wood);
  planks-vs-wood priority collision needs the owner call already
  posed in spruce_log §6 Q2 — acacia adds no new wrinkle, but
  `ACACIA_LOGS` must be its own group: adding acacia keys to the
  existing oak `LOGS` group would make acacia logs craft **oak**
  planks (the birch/jungle analyses flag the same trap).
- **Terrain**: 5 biomes (Ocean/Plains/Forest/Desert/RockyHills),
  oak trees only. No savanna, no forking/leaning placer, no village
  structures. Sapling growth placer is oak-only inline in behavior;
  terrain and growth share no tree code. The acacia shape cannot be
  approximated by recolouring the oak placer — a straight orange
  trunk with a round canopy reads as oak, not acacia (§1.4).
- **Textures**: Faithful source present unbundled both resolutions:
  `acacia_log.png` (bark), `acacia_log_top.png` (end),
  `stripped_acacia_log.png`, `stripped_acacia_log_top.png`,
  `acacia_leaves.png` under `~/workspace/faithful-ref/{f32,f64}/…/
  block/`. Wood reuses bark tile, stripped wood reuses stripped
  side — 4 tiles for the family. Atlas 77/256 — capacity is not a
  constraint. No tint (bark/end are fixed-colour; leaves tint is
  the leaves wave's problem).
- Engines that already consume the row correctly once it exists:
  mining/loot (hardness/axe/self-drop), blast/piston/spawn/
  conduction/suffocation, save palette (key-based), lighting
  (opacity 15), creative inventory (axis-state exclusion must come
  from the descriptor, not another hardcoded list).

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Species existence | 12 states + 4 items + 4 tiles | nothing acacia-log anywhere; planks/sapling stranded | **High** for this block; trivial data once allocated |
| 2 | Log-family generalization | 10+ species × 12 states, data-driven | oak helpers + pale clone, 6 touchpoints (spruce_log §2) | **High architectural** — acacia is clone #4 if descriptor skipped |
| 3 | Map colours | top 15 / bark 11 (§1.2) | no row; oak 13/34, spruce 34/26, pale 14/11, planks 15/15 all wrong | Low, but the field clones get wrong |
| 4 | Recipes | any-of-4 → 4 acacia_planks; 4→3 wood; 4 stripped→3 | planks exist, no log recipe; wood recipe missing for **all** species | Medium; `ACACIA_LOGS` group must not join oak `LOGS`; priority collision spruce_log §6 Q2 |
| 5 | Axe-strip | log→stripped, wood→stripped wood, axis kept | oak only, viewer-side | Medium — falls out of descriptor |
| 6 | Leaf anchor `#logs` | any log anchors any leaves | oak only; pale broken live, acacia would repeat | Medium — silent wrongness |
| 7 | Sapling growth output | forking/leaning trunk + umbrella canopy, logs axis=y | sapling stalls at stage 1; no acacia_leaves; no forking placer | **High** for survival loop; shape is species-defining |
| 8 | Savanna worldgen | acacia savanna/plateau/windswept + villages | oak-only, 5 biomes, no savanna | High for renewable source; separate terrain work |
| 9 | Flammability 5/5, fuel 300, charcoal | yes | fields exist (oak arm); no fire/furnace engine | Medium, shared |
| 10 | UV rotation, lying bark grain | grain along axis | absent (oak B4) | Low–Medium, shared pillars; grown acacia never exposes it (axis=y only), placed beams do |
| 11 | Mining/drops/piston/spawn | §1.1 | engines done, species-agnostic | Low — data entry |

## 4. Parity plan

### 4.1 Descriptor row — the whole implementation, if spruce_log §4.1 lands

Acacia needs **zero new match arms** under the species descriptor:
one `WoodSpecies` row — `name: "acacia"`, explicit `[variant][axis]`
state ids and slash-form keys (`zc:acacia_log`, `zc:acacia_log/
axis_x`, …, `stripped_acacia_log`, `acacia_wood`,
`stripped_acacia_wood`), `map_top: 15`, `map_bark: 11`,
`ignite_odds: 5`, `burn_odds: 5`, `fuel_ticks: 300`,
`planks_key: "zc:acacia_planks"`, `complete: true` — plus a
`LOG_TILES` row [bark, end, stripped_side, stripped_end] in
zc-meshing. Placement axis, axe-strip (`stripped_form`), leaf
anchor (`is_log`), props (blast 2, Wood sound, drop per variant,
map by axis/variant), and creative-inventory axis exclusion all
resolve generically. If the descriptor is rejected at spruce/birch,
acacia becomes clone #4 with map pair (15, 11) hand-written —
flagged as debt, not recommended; each clone also re-rolls the
§2 sapling-arm ordering trap.

### 4.2 Acacia family itself — S, data entry once ids allocated

1. Registry: 12 states `opaque_cube(…, 2.0, Axe)`, keys per §4.1
   (axis=y = bare key). Props from descriptor: blast 2, map 15/11,
   Wood, 5/5, drop per variant, requires_correct_tool false,
   spawn_surface true, push NORMAL.
2. Items: 4 × `fuel_block(key, axis_y_state, 300)`, stack 64.
3. Meshing/packs: 4 tiles (`acacia_log.png`, `acacia_log_top.png`,
   `stripped_acacia_log.png`, `stripped_acacia_log_top.png`) into
   faithful-32x + faithful-64x, pack.toml entries, License v4
   hygiene as oak; tile names `acacia_log_side/end`,
   `stripped_acacia_log_side/end` following oak naming. No tint.
4. Recipes: `any_of ACACIA_LOGS ×1 → 4 acacia_planks` (own group,
   never oak `LOGS`); `4× acacia_log → 3 acacia_wood`;
   `4× stripped_acacia_log → 3 stripped_acacia_wood`;
   `needs_table: false` (2×2). Order per spruce_log §6 Q2
   (recommend planks-first, wood present + unit-tested, one-key
   reachability documented as blocked on recipe chooser/grid).
5. Strip/placement/anchor: no acacia code if descriptor lands.
6. Growth + terrain: **not** this block's row, but `--` scope (§6):
   growth needs acacia_leaves (28 states, own BLOCK-LIST entry
   line 112) + forking trunk placer + umbrella foliage placer per
   `acacia_sapling.md` (shared `zc-trees` composable placer
   recommended there; acacia is its forcing case alongside cherry
   branching and mega spruce); savanna needs biome work.
   Recommend: family + recipes + strip ship now; growth in the
   acacia_leaves wave, savanna separately. Do **not** ship a
   straight-trunk placeholder tree — wrong shape is worse than a
   stalled sapling, because it would need a save-visible retcon.

### 4.3 Allocation needs (claiming NO ids — main agent ledger assigns)

- This family: **12 block state ids, 4 item ids, 4 tile ids**.
  Registry 205 → 217, tiles 77 → 81/256. No capacity issue.
- BLOCK-LIST order is acacia_log (line 74) → stripped_acacia_log
  (85) → acacia_wood (96) → stripped_acacia_wood (104) →
  acacia_leaves (112): interleaved with other species' logs.
  Recommend allocating the 12-state family together in the
  acacia_log wave (descriptor row is all-or-nothing anyway);
  stripped/wood entries then mark studied/done with it.
- `--` criteria proposal: 12 states + items + tiles + placement
  axis + strip both conversions + planks/wood recipes + map pair
  15/11 + leaf anchor. Growth/savanna/fire/furnace/UV-rotation are
  shared-system deferrals recorded here — owner confirms (§6).

### 4.4 Tests (exact assertions, when implemented)

- Rows: all 12 acacia states hardness 2, blast 2, ignite/burn
  (5,5), axe, requires_correct_tool false, drop = own variant;
  map colours: log y=15, log x/z=11, stripped log all 15, wood
  y=15, wood x/z=11, stripped wood all 15. (The 15/11 pair is the
  anti-clone assertion: oak/spruce/pale/planks copies all fail it.)
- Descriptor: acacia row differs from oak/spruce rows only in
  name/keys/states/map pair/planks key; `log_family` round-trips
  all 12; `stripped_form` log→stripped, wood→stripped wood, same
  axis, None on stripped variants.
- Placement: 6 clicked faces → axis y/y/z/z/x/x per variant.
- Meshing: axis=x log East/West = end tile, other 4 = bark; wood
  all bark; stripped wood all stripped-side; axis=z stripped log
  North/South = stripped end.
- Strip: axe on axis=z acacia log → stripped axis=z, durability
  −1; axe on acacia_wood → stripped wood same axis; axe on
  stripped → no-op; non-axe → placement. Sapling-arm regression:
  acacia_log drop is itself, never `zc:acacia_sapling` (§2 trap).
- Mining: hand 60 ticks drops 1; wooden axe 30; diamond axe 8.
- Recipes: each of 4 acacia variants → 4 acacia_planks (not oak,
  not spruce); 4 acacia logs → 3 acacia_wood; 3 logs → no wood;
  2 oak + 2 acacia logs → no wood of either; 4 stripped → 3
  stripped wood.
- Leaves anchor: oak leaves beside acacia_log (any axis/variant)
  get distance 1, do not decay; removing the log starts decay.
- Texture: both packs resolve all 4 tiles, not `missing`.

## 5. Architecture blockers

- **B1 (decision, inherited): descriptor now vs clone #4**
  (spruce_log §4.1/§6 Q1). Acacia adds no new argument except
  arithmetic: every species cloned before the refactor is another
  species the migration must touch, and birch/jungle/cherry/
  dark-oak/mangrove/pale-completion are already queued. The
  descriptor row above is the entire acacia implementation; the
  clone is 6 touchpoints again.
- **B2 (shared): recipe shape + chooser.** Count-based model
  approximates 2×2 wood acceptably; one-key `craft_first` cannot
  offer both planks and wood from 4 logs (spruce_log §2). Accept +
  document; do not block the family on it.
- **B3 (survival loop): acacia_leaves + forking placer.** Log alone
  does not close the loop: sapling stalls at stage 1, canopy block
  absent, and the leaning/forking shape needs the composable
  trunk×foliage placer (`acacia_sapling.md`), shared with cherry
  branching / mega spruce / jungle mega. Sequenced there; leaves
  wave is the unlock. Placeholder straight tree explicitly
  rejected (§4.2 step 6).
- **B4 (worldgen): no savanna.** Renewable natural source needs
  biome + acacia generation + villages. Separate terrain
  programme; family can ship crafting/creative-first with `--`
  criteria stating so.
- **B5 (shared, pre-existing): fire engine, furnace/charcoal, UV
  rotation, strip in viewer.** Acacia inherits all four; data
  (odds/fuel) lands with the row via descriptor so engines consume
  it when they arrive.
- Non-blockers checked: state-id space (205/65536), atlas (77/256),
  save palette (explicit keys in descriptor), lighting/physics
  (full opaque cube), items tag groups (summed `any_of` already
  landed for PLANKS), sapling props arm (no key collision, §2 —
  test-locked in §4.4).

## 6. Open questions for owner

1. Descriptor generalization (spruce_log §6 Q1, still the gating
   decision) — acacia is clone #4 if deferred again; confirm the
   row-only path (§4.1) or accept the clone debt explicitly.
2. Recipe priority planks-first vs wood-first (spruce_log §6 Q2) —
   same answer should apply to all species; acacia must not
   diverge.
3. `--` scope: family+recipes+strip+anchor now, growth/savanna/
   fire/furnace as recorded shared deferrals — or hold `--` until
   the sapling loop closes with acacia_leaves + forking placer?
4. Allocate all 12 states in the acacia_log wave (recommended)
   despite BLOCK-LIST interleaving, marking stripped/wood entries
   with it?
5. Growth sequencing: forking placer as part of a shared
   `zc-trees` composable placer (acacia/cherry/mega-spruce/jungle)
   vs acacia-only placer in behavior — recommend shared, per
   `acacia_sapling.md`; confirm no straight-trunk placeholder.

## Uncertainty flags

- Map pair **15 COLOR_ORANGE (top) / 11 STONE (bark)** is
  Wiki-sourced via `acacia_planks.md` verification (planks/log
  tables); minecraft-data carries no map colours. Top coincides
  with planks 15 (already landed), bark 11 is the new number —
  verify before `--` if a Mojang data-generator pull happens.
- Flammability 5/5, JE lava quirk, fuel 300, charcoal, sound wood,
  instrument bass: Wiki-generic log rules; dump carries none of
  these fields. Low risk, flagged per programme convention.
- Planks from wood/stripped variants: Wiki-sourced; dump lists
  only acacia_log → 4 acacia_planks (known dump limitation).
- Fallen acacia log generation, exact forking-placer distributions
  and canopy row parameters: `[verify]` in `acacia_sapling.md`,
  not re-derived here.
- Savanna village structure composition (which acacia variants,
  beam axes): not pinned; structure programme, not this row.

## Size estimate

Acacia family itself: **S** (12 states + 4 items + 4 tiles +
3 recipes, zero behaviour code under descriptor). Descriptor +
migration: **M shared**, priced in spruce_log §4.1 — acacia is
pure data once it lands, clone #4 if it doesn't. Growth/leaves/
savanna: separate waves per `acacia_sapling.md`.
