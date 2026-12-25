# spruce_log — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json`/`items.json`, local dump), Minecraft Wiki (Log / Stripped
Log / Wood map-colour tables), `docs/blocks/analysis/oak_log.md` +
`pale_oak_wood.md` + `spruce_planks.md` + `spruce_sapling.md`
(templates/siblings), our code at HEAD `cb86f97` (registry 204 states,
atlas 76/256 tiles after growth). Headline: spruce_log is mechanically
oak_log with different map colours and textures — but it is the
**third** log species, and the descriptor generalization recommended
twice (spruce_planks §4.1, pale_oak_wood §4.1) was not taken: pale oak
wood landed as a hand clone (`pale_oak_wood_state`/`is_pale_oak_wood`,
its own props arm, its own sim placement arm). Cloning again for
spruce makes four copies of the same logic (oak family, pale wood,
spruce family, then birch/jungle/… queued in BLOCK-LIST). The block is
trivial data; §4.1 designs the species descriptor concretely, with
oak+pale migration, so this wave pays the debt instead of tripling it.
Unlike pale wood, spruce already has its planks (wave 4) and sapling
(wave 7) in tree, so the recipe chain log → 4 spruce_planks is
testable the day the family lands; what still blocks survival parity
is spruce_leaves (growth output + decay anchor consumer), taiga
worldgen, fire, and furnace.

## 1. Minecraft spec

### 1.1 The block and its family (26.1 dump-verified)

`minecraft:spruce_log`, rotated pillar, **3 states** `axis ∈ {x,y,z}`,
default `axis=y` (block id 50, states 139–141). End-grain caps on the
faces perpendicular to axis, bark on the other four. Family, same
shape as oak (oak_log §1.1), all hardness **2.0**, blast **2.0**,
`mineable/axe`, no correct-tool requirement (drops itself by hand),
filterLight 15, emission 0, full cube, stack 64:

| Block | 26.1 block/state ids | Difference |
|---|---|---|
| `spruce_log` | 50 / 139–141 | bark sides, end caps; tree trunk |
| `stripped_spruce_log` | 61 / 171–173 | axe-strip a placed log, axis kept, 1 durability, irreversible |
| `spruce_wood` | 72 / 204–206 | bark on all six faces; craft 4 logs 2×2 → 3 |
| `stripped_spruce_wood` | 80 / 228–230 | stripped grain all faces; axe-strip spruce_wood, or 4 stripped logs → 3 |

Break times identical to oak (hand 60 ticks, wooden axe 30, stone 15,
copper 12, iron 10, diamond 8, netherite 7, gold 5). Silk/Fortune no
effect. Explosion drop decay 1/power (JE). Placement axis from clicked
face (top/bottom→y, north/south→z, east/west→x), one item per variant,
breaking any axis drops that variant's item. Axe-use strips same-axis,
use beats placement, sneaking does not prevent it (oak_log §1.4).

### 1.2 Map colours — the species numbers (Wiki-verified)

Rotated-pillar rule: `axis=y` shows the top/inner colour, `axis=x/z`
the bark colour; stripped forms show the inner colour on all axes;
wood inherits the log's axis function despite bark on every face.
For spruce (Wiki Log infobox pair + Stripped Log list + map-colour
table "Spruce Log (side)" under 26):

- **Inner/top: 34 PODZOL** — log axis=y, stripped log, wood axis=y,
  stripped wood (all axes). Coincides with spruce_planks 34.
- **Bark: 26 COLOR_BROWN** — log axis=x/z, wood axis=x/z.

Clone trap, both directions: copying the oak props arm gives y=13
(wrong) and lying=34 (also wrong — 34 is spruce's *top*, oak's bark).
Copying pale gives 14/11. There is no existing arm that is right for
spruce; the pair (34, 26) must come from species data.

### 1.3 Fire, fuel, crafting, tags

- Flammability **ignite 5 / burn 5** (log class, not planks 5/20);
  `logs_that_burn` member; JE quirk: no direct lava ignition
  (oak_log §1.5). ⚠ Wiki-generic, not in dump (dump carries no
  flammability field) — no overworld-log exception known.
- Fuel **300 ticks** per item, all four variants; smelting any
  variant → 1 charcoal. ⚠ Wiki-generic log rules.
- Crafting: **1 spruce log/wood/stripped/stripped-wood → 4
  spruce_planks** shapeless (⚠ dump `recipes.json` lists only the
  spruce_log variant — known dump limitation, spruce_planks §1.2);
  **4 spruce_log 2×2 → 3 spruce_wood**; **4 stripped_spruce_log →
  3 stripped_spruce_wood** (shaped 2×2; fits inventory grid).
- Tags: `spruce_logs`, `logs`, `logs_that_burn`, `mineable/axe`
  (block+item; Wiki tag table). `#logs` consumers: campfire (3),
  smoker (4) ingredients; leaf-decay anchor for **any** species'
  leaves (axis/variant/species irrelevant).
- Sound group wood, note-block instrument bass, friction 0.6, push
  NORMAL, opaque redstone conductor, suffocates, mob-spawn surface.
  ⚠ sound/instrument Wiki-generic.

### 1.4 Generation and sapling growth (output side)

- Natural: spruce/pine trees in taiga, snowy taiga, old-growth taiga
  (mega spruce, podzol floor), windswept variants; taiga village
  buildings (logs axis x/z as beams, stripped variants), mineshaft
  supports in badlands use dark oak, not spruce — do not wire.
  Fallen spruce logs generate in old-growth taiga ⚠ [verify].
  Wood/stripped-wood never generate; crafted/stripped only.
- Sapling growth output (full spec in `spruce_sapling.md`, not
  re-derived): single sapling → spruce (conical, trunk ~6–10) or
  pine (bare trunk ~7–11, canopy top); 2×2 saplings → mega spruce
  (2×2 trunk ~15–25, branch logs axis x/z, **podzol conversion** in
  a disc around the base — renewable podzol source) or mega pine
  (no conversion ⚠ split flagged there). Grown trunk logs axis=y.
  Exact heights/distributions are configured-feature data `[verify]`
  there; this block only needs to *be* the placed state.

## 2. ZaCraftntion today

- **No spruce log family at all**: no registry row, item, tile, pack
  entry, or recipe. What exists around it: `spruce_planks` (state
  172, map 34, fuel 300, in `PLANKS` tag group), `spruce_sapling`
  (187/192, Cross shape, support pop — but growth stops at stage 1:
  `zc-behavior/src/sapling.rs` "only oak has a tree today", non-oak
  stage-1 saplings return forever), podzol (171, the mega-spruce
  conversion target, currently inert/creative-sourced).
- **Log machinery is oak-hardcoded, plus one pale clone** — the six
  touchpoints from pale_oak_wood §2, now with pale duplicated into
  three of them:
  1. `zc-registry`: `oak_log_family_state`/`oak_log_family`
     (family 0–3 × axis, ids 8, 125–135) **and**
     `pale_oak_wood_state`/`is_pale_oak_wood` (183–185, wood only —
     pale log/stripped do not exist). Key naming already forked:
     oak `zc:oak_log_axis_x` vs pale `zc:pale_oak_wood/axis_x`.
  2. `apply_minecraft_props`: oak string-match arm (blast 2, map
     13/34 axis logic, ignite/burn 5/5, drop-by-prefix chain) **and**
     a separate pale arm (14/11). A spruce clone adds a third arm
     and a third chance to get §1.2 wrong.
  3. `zc-meshing::tile_for_face`: oak-family arm (end tile on
     axis-perpendicular faces unless wood; stripped tile swap),
     plus a pale arm (`PALE_OAK_WOOD | …_AXIS_X | …_AXIS_Z` → bark
     tile all faces, tiles.rs:329). Neither is species-generic. **No UV
     rotation** for lying-log bark grain (oak_log B4, still open).
  4. `zc-sim::interaction::try_place`: **two** axis-from-clicked-face
     arms back to back (pale, then oak), each re-deriving the same
     face→axis match. Spruce clone = third copy of 10 lines.
  5. Viewer axe-strip (`zc-render/examples/viewer.rs`): gated on
     `oak_log_family`, family 0/2 → family+1, 1 durability. Pale
     wood cannot be stripped today (no stripped pale wood exists,
     but the gate would exclude it anyway). Strip still lives in
     the viewer, not zc-sim — composition-root debt.
  6. `zc-behavior::leaves::computed_distance`: anchor =
     `oak_log_family(state).is_some()`. **Live bug**: pale_oak_wood
     beside oak leaves does not anchor them, violating `#logs`.
     Spruce without the fix repeats it; spruce leaves (when they
     land) would decay off their own trunk.
  7. `zc-items`: oak family `fuel_block(…, 300)` ×4 + pale wood
     ×1; `LOGS` const = 4 oak keys → oak_planks recipe. **No
     wood recipe exists for any species** (4 logs → 3 wood
     unimplemented even for oak/pale), no spruce-planks-from-log
     recipe (no log to feed it), no furnace (fuel/charcoal have
     no consumer), no fire engine (5/5 odds have no consumer).
- **Recipe model constraint** (pale §2, unchanged): count-based
  `ingredients` + summed `any_of` groups, `needs_table`, no shape,
  `craft_first` order = priority. Two spruce-specific consequences:
  (a) 4→3 wood is species-exact single-key ingredient — model
  already enforces no mixed-species wood; shape fidelity (reject
  1×4 line) needs grid UI, accept approximation. (b) **Priority
  collision**: 1-log→4-planks is craftable whenever ≥1 log held,
  so if planks recipe precedes wood in `RECIPES`, one-key crafting
  can never reach wood; if wood precedes, a player holding 4 logs
  pressing craft for planks gets wood. Minecraft disambiguates by
  grid arrangement; we cannot until a recipe chooser/grid exists.
  Data + tests can land either way; viewer reachability is an
  owner call (§6).
- **Terrain**: 5 biomes (Ocean/Plains/Forest/Desert/RockyHills), oak
  trees only (`features.rs` trunk = `OAK_LOG` column). No taiga, no
  spruce/pine/mega shapes, no podzol floor generation. Sapling
  growth placer is oak-only inline in behavior (no shared tree
  placer; terrain and growth do not share code).
- **Textures**: Faithful source present unbundled both resolutions:
  `spruce_log.png` (bark), `spruce_log_top.png` (end),
  `stripped_spruce_log.png`, `stripped_spruce_log_top.png`,
  `spruce_leaves.png` under `~/workspace/faithful-ref/{f32,f64}/…/
  block/`. Wood reuses bark tile, stripped wood reuses stripped
  side — 4 tiles for the family. Atlas 76/256, tint mask `[u64;4]`
  — capacity is **not** a constraint anymore (pale-era B2 closed).
- Engines that already consume the row correctly once it exists:
  mining/loot (hardness/axe/self-drop), blast/piston/spawn/
  conduction/suffocation, save palette (key-based), lighting
  (opacity 15 all variants), creative inventory (needs axis-state
  exclusion like oak's — check filter is key/state-list based and
  extend via descriptor, not another hardcoded list).

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Species existence | 12 states + 4 items + 4 tiles | nothing spruce-log anywhere | **High** for this block; trivial data once allocated |
| 2 | Log-family generalization | 10+ species × 12 states, data-driven | oak helpers + pale clone, 6 touchpoints, forked key naming | **High architectural** — spruce is clone #3; §4.1 |
| 3 | Map colours | top 34 / bark 26 (§1.2) | no row; oak clone 13/34 and pale clone 14/11 both wrong | Low, but the field clones get wrong |
| 4 | Recipes | any-of-4 → 4 spruce_planks; 4→3 wood; 4 stripped→3 | planks exist, no log recipe; wood recipe missing for **all** species | Medium; priority collision §2 |
| 5 | Axe-strip | log→stripped, wood→stripped wood, axis kept | oak only, viewer-side | Medium — falls out of §4.1 |
| 6 | Leaf anchor `#logs` | any log anchors any leaves | oak only; pale already broken live | Medium — silent wrongness, fix in §4.1 |
| 7 | Sapling growth output | spruce/pine/mega + podzol conversion | sapling stalls at stage 1; no spruce_leaves to canopy with | **High** for survival loop; needs leaves wave |
| 8 | Taiga worldgen | spruce forests, mega, podzol floor, villages | oak-only, 5 biomes, no taiga | High for renewable source; separate terrain work |
| 9 | Flammability 5/5, fuel 300, charcoal | yes | fields exist (oak arm); no fire/furnace engine | Medium, shared |
| 10 | UV rotation, lying bark grain | grain along axis | absent (oak B4) | Low–Medium, shared pillars |
| 11 | Mining/drops/piston/spawn | §1.1 | engines done, species-agnostic | Low — data entry |

## 4. Parity plan

### 4.1 Species descriptor — concrete design (the decision this block forces)

One const table in `zc-registry` (registry is the dependency root;
meshing/sim/behavior/items/render all already depend on it). Tiles
stay in `zc-meshing` (registry must not depend on meshing) as a
parallel table indexed by species id.

```rust
/// Log-family variant: 0 log, 1 stripped log, 2 wood, 3 stripped wood.
pub struct WoodSpecies {
    pub name: &'static str,                 // "spruce"
    /// Append-only allocation, [variant][axis 0=x,1=y,2=z].
    /// Explicit ids, NOT arithmetic: oak is scattered (8, 125..=135),
    /// pale is partial (wood only) — the table records history.
    pub states: [[u16; 3]; 4],
    /// Full keys per state, same indexing. Explicit strings absorb
    /// the oak `_axis_x` vs pale `/axis_x` fork without renaming
    /// existing keys (save palette compatibility); new species use
    /// the slash form `zc:spruce_log/axis_x` (leaves/pale precedent).
    pub keys: [[&'static str; 3]; 4],
    pub map_top: u8,                       // spruce 34, oak 13, pale 14
    pub map_bark: u8,                      // spruce 26, oak 34, pale 11
    pub ignite_odds: u8,                   // 5 overworld, 0 nether stems
    pub burn_odds: u8,                     // 5 overworld, 0 nether
    pub fuel_ticks: u16,                   // 300 overworld, 0 nether
    pub planks_key: &'static str,          // recipe result
    pub complete: bool,                    // pale: false until log wave
}
pub const WOOD_SPECIES: &[WoodSpecies] = &[OAK, PALE_OAK, SPRUCE, …];
pub const SPECIES_OAK: u8 = 0; // index constants, append-only order
```

Pale's incompleteness: `states` for missing variants hold a sentinel
(`u16::MAX`) and `complete: false`; generic helpers return `None`
for sentinel cells, so pale wood works today and pale log slots in
later by filling data — no code change. (Alternative: `Option<u16>`
cells; sentinel keeps the table `Copy`-simple and const-loop
friendly. Either is fine; pick one, test it.)

Generic helpers replacing both hand-rolled pairs (const loops over
≤ ~13 species × 12 cells — trivially cheap, const-evaluable):

```rust
pub struct LogRef { pub species: u8, pub variant: u8, pub axis: u8 }
pub const fn log_family(id: BlockStateId) -> Option<LogRef>;
pub const fn log_family_state(species: u8, variant: u8, axis: u8)
    -> Option<BlockStateId>;
pub const fn is_log(id: BlockStateId) -> bool;          // #logs anchor
pub const fn stripped_form(id: BlockStateId) -> Option<BlockStateId>;
    // variant 0->1, 2->3, same species+axis; None if already
    // stripped or target variant not yet allocated (pale wood today)
```

Migration, one commit, behaviour-preserving for oak/pale:

1. Add descriptor + helpers with oak (ids 8, 125–135, keys verbatim)
   and pale (wood 183–185, rest sentinel) rows. Equivalence test:
   for all 15 existing states, `log_family` round-trips and matches
   the old helpers' answers; old helpers deleted in the same commit
   (no wrapper left to drift).
2. `apply_minecraft_props`: delete oak + pale string arms; one arm
   resolving key → (species, variant, axis) via descriptor key
   table → blast 2, sound Wood, odds from descriptor, drop =
   `keys[variant][1]` (axis=y base key), map = `map_top` if
   stripped variant or axis=y else `map_bark`. This kills the
   drop-by-prefix chain and both clone traps (§1.2) permanently.
3. `zc-meshing`: `const LOG_TILES: [[u16; 4]; N]` = [bark, end,
   stripped_side, stripped_end] per species index; one
   `tile_for_face` arm: wood variants → bark/stripped_side all
   faces; log variants → end tile on axis-perpendicular faces.
   (UV rotation stays deferred, shared B4.)
4. `zc-sim::try_place`: one arm — `if let Some(l) = log_family(id)`
   → axis from `hit.face`, `log_family_state(l.species, l.variant,
   axis)`. Deletes both duplicate face matches.
5. Viewer strip: `stripped_form(hit)` replaces oak gate + family+1
   arithmetic; pale wood becomes strippable the day stripped pale
   wood is allocated, spruce immediately. (Moving strip into
   zc-sim use-on-block remains composition-root debt; not this wave,
   but the generic helper is the API it will consume.)
6. `zc-behavior::leaves`: anchor = `is_log(state)` — fixes the live
   pale bug and pre-fixes spruce/birch/… .
7. `zc-items`: per-species any-of group derived from descriptor
   base keys (`const SPRUCE_LOGS: &[&str] = &[keys[0][1], keys[1][1],
   keys[2][1], keys[3][1]]` via const field access), fuel items
   from `fuel_ticks`. `#logs` group for campfire/smoker later =
   concatenation of species groups, generated the same way.
8. Creative-inventory axis exclusion and any block-preview/spec
   lists: derive from `log_family` (show axis=y only), deleting
   hardcoded state lists if present.

Cost: **M shared, once**. Every later species (birch, jungle,
acacia, dark oak, mangrove, cherry, pale completion, crimson/warped
stems with 0/0 odds + 0 fuel as descriptor data) becomes: 12 state
rows + 4 items + 4 tiles + 1 descriptor row + recipes — zero new
match arms. The alternative (clone #3 for spruce) is S today and
makes the eventual migration touch 3 species × 6 sites instead of
2, with birch already queued behind it in BLOCK-LIST.

### 4.2 Spruce family itself — S, data entry once ids allocated

1. Registry: 12 states `opaque_cube(…, 2.0, Axe)`, keys
   `zc:spruce_log`, `zc:spruce_log/axis_x`, `…/axis_z`, likewise
   `stripped_spruce_log`, `spruce_wood`, `stripped_spruce_wood`
   (axis=y = bare key). Props come from descriptor (§4.1 step 2):
   blast 2, map 34/26, Wood, 5/5, drop per variant,
   requires_correct_tool false, spawn_surface true, push NORMAL.
   If descriptor is rejected (§6 Q1), fallback is a third props arm
   with map pair (34, 26) — flagged as debt, not recommended.
2. Items: 4 × `fuel_block(key, axis_y_state, 300)`, stack 64.
3. Meshing/packs: 4 tiles (bark `spruce_log.png`, end
   `spruce_log_top.png`, stripped side, stripped end) into
   faithful-32x + faithful-64x, pack.toml entries, License v4
   hygiene as oak; tile names `spruce_log_side/end`,
   `stripped_spruce_log_side/end` following oak naming. No tint.
4. Recipes: `any_of SPRUCE_LOGS ×1 → 4 spruce_planks`;
   `4× spruce_log → 3 spruce_wood`; `4× stripped_spruce_log → 3
   stripped_spruce_wood`; `needs_table: false` (2×2). **Add the
   missing oak (and pale, once its log exists) wood recipes in the
   same change** or asymmetry becomes the next bug farm. Order in
   `RECIPES` per §6 Q2 (priority collision) — recommend planks
   recipes first (common path), wood recipes present + unit-tested
   via direct recipe matching, viewer one-key reachability
   documented as blocked on recipe chooser/grid UI.
5. Strip/placement/anchor: no spruce code if §4.1 lands.
6. Sapling growth + terrain: **not** this block's row, but `--`
   scope decision (§6 Q3): growth needs spruce_leaves (28 states,
   own BLOCK-LIST entry) + conical/pine/mega placer + podzol
   conversion (`spruce_sapling.md` plan); taiga needs biome work.
   Recommend: family + recipes + strip ship now (survival-obtainable
   via creative/sapling-loop once leaves land); growth in the
   spruce_leaves wave, taiga separately.

### 4.3 Allocation needs (claiming NO ids — main agent ledger assigns)

- This family: **12 block state ids, 4 item ids, 4 tile ids**.
  Registry 204 → 216, tiles 76 → 80/256. No capacity issue.
- BLOCK-LIST order is spruce_log (line 71) → stripped_spruce_log
  (82) → spruce_wood (93) → stripped_spruce_wood (101) →
  spruce_leaves (109): interleaved with other species' logs.
  Recommend allocating the 12-state family together in the
  spruce_log wave (descriptor row is all-or-nothing anyway);
  stripped/wood entries then mark studied/done with it. Strict
  list order would ship a log that cannot be stripped into
  anything for several waves.
- `--` criteria proposal: 12 states + items + tiles + placement
  axis + strip both conversions + planks/wood recipes + map pair
  34/26 + leaf anchor. Growth/taiga/fire/furnace/UV-rotation are
  shared-system deferrals recorded here, not silent gaps — owner
  confirms (§6 Q3).

### 4.4 Tests (exact assertions, when implemented)

- Descriptor equivalence: oak 12 + pale 3 existing states map
  identically before/after migration; sentinel cells return None;
  `stripped_form(pale_wood)` is None today, Some after pale
  completion (data-only change test).
- Rows: all 12 spruce states hardness 2, blast 2, ignite/burn
  (5,5), axe, requires_correct_tool false, drop = own variant;
  map colours: log y=34, log x/z=26, stripped log all 34, wood
  y=34, wood x/z=26, stripped wood all 34.
- Anti-clone-drift: oak/spruce/pale descriptor rows differ only in
  name/keys/states/map pair/planks key (odds/fuel equal).
- Placement: 6 clicked faces → axis y/y/z/z/x/x for each spruce
  variant (and oak/pale regression).
- Meshing: axis=x log East/West = end tile, other 4 = bark;
  wood all bark; stripped wood all stripped-side; axis=z stripped
  log North/South = stripped end.
- Strip: axe on axis=z spruce log → stripped axis=z, durability
  −1; axe on spruce_wood → stripped wood same axis; axe on
  stripped → no-op/placement proceeds; non-axe → placement.
- Mining: hand 60 ticks drops 1; wooden axe 30; diamond axe 8.
- Recipes: each of 4 spruce variants → 4 spruce_planks (not oak);
  4 spruce logs → 3 spruce_wood; 3 logs → no wood; 2 oak + 2
  spruce logs → no wood of either; 4 stripped → 3 stripped wood;
  oak 4→3 wood exists and is species-exact.
- Leaves anchor: oak leaves beside spruce_log (any axis/variant)
  and beside pale_oak_wood get distance 1, do not decay; removing
  the log starts decay (regression for the live pale bug).
- Texture: both packs resolve all 4 tiles, not `missing`.

## 5. Architecture blockers

- **B1 (decision, this block): descriptor now vs clone #3** (§4.1).
  Recommended twice before, deferred twice; pale clone is the
  receipt. Spruce is the last point where migration touches only
  2 species. Not an impossibility — a fork compounding per species.
- **B2 (shared): recipe shape + chooser.** Count-based model
  approximates 2×2 wood acceptably (species-exact, correct grid
  class) but one-key `craft_first` cannot offer both planks and
  wood from 4 logs (§2). Accept + document, or pull grid UI
  forward; do not block the family on it.
- **B3 (survival loop): spruce_leaves + growth placer.** Log alone
  does not close the loop: sapling stalls at stage 1, canopy block
  absent, mega/podzol conversion unbuilt. Sequenced in
  `spruce_sapling.md`; leaves wave is the unlock.
- **B4 (worldgen): no taiga.** Renewable natural source needs biome
  + spruce/pine/mega generation + podzol floors. Separate terrain
  programme; family can ship crafting/creative-first with `--`
  criteria stating so (cf. spruce_planks B3).
- **B5 (shared, pre-existing): fire engine, furnace/charcoal, UV
  rotation, strip in viewer.** Spruce inherits all four; data
  (odds/fuel) lands with the row via descriptor so engines consume
  it when they arrive. Nether stems later are descriptor rows with
  0/0/0, proving the table shape.
- Non-blockers checked: state-id space (204/65536), atlas (76/256,
  mask widened), save palette (explicit keys in descriptor),
  lighting/physics (full opaque cube), items tag groups (summed
  any_of already landed for PLANKS).

## 6. Open questions for owner

1. Descriptor generalization now with oak+pale migration
   (recommended, §4.1), or clone oak a third time for spruce and
   refactor at birch? Note pale was the previous "refactor later"
   and later is now.
2. Recipe priority: planks-first (wood unreachable via one-key
   craft until chooser/grid) or wood-first (4-log craft surprises
   planks-intenders)? Recommend planks-first + documented debt.
3. `--` scope: family+recipes+strip+anchor now, growth/taiga/fire/
   furnace as recorded shared deferrals — or hold `--` until the
   sapling loop closes with spruce_leaves?
4. Allocate all 12 states in the spruce_log wave (recommended)
   despite BLOCK-LIST interleaving, marking stripped/wood entries
   with it?
5. Key naming for new species: slash form `zc:spruce_log/axis_x`
   (pale/leaves precedent, recommended) — oak's `_axis_x` stays
   as recorded history in the descriptor, no rename.

## Uncertainty flags

- Map pair **34 PODZOL (top) / 26 COLOR_BROWN (bark)** is
  Wiki-sourced (Log infobox species pair, Stripped Log list,
  map-colour table side entry); minecraft-data carries no map
  colours. Cross-checked three ways, no conflict found — unlike
  pale's inferred 14/11. Still, verify before `--` if a Mojang
  data-generator pull happens for other reasons.
- Flammability 5/5, JE lava quirk, fuel 300, charcoal, sound wood,
  instrument bass: Wiki-generic log rules; dump carries none of
  these fields. Low risk, flagged per programme convention.
- Planks from wood/stripped variants: Wiki-sourced; dump lists
  only spruce_log → 4 spruce_planks (known dump limitation).
- Fallen spruce logs in old-growth taiga, exact tree height
  distributions, mega spruce/pine split + which converts podzol:
  `[verify]` in `spruce_sapling.md`, not re-derived here.

## Size estimate

Spruce family itself: **S** (12 states + 4 items + 4 tiles +
3 recipes, zero behaviour code under descriptor). Descriptor +
migration of oak/pale across 6 touchpoints: **M shared**, pays for
every remaining species and fixes the live leaves-anchor bug.
Growth/leaves/taiga: separate waves per `spruce_sapling.md`.
