# pale_oak_log — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json`/`recipes.json`, local dump), Minecraft Wiki (Log /
Stripped Log map-colour lists, Pale Oak, Creaking Heart — read
2026-12-25), `spruce_log.md` + `pale_oak_wood.md` +
`pale_oak_sapling.md` (siblings/templates), our code at HEAD
`16fbf43` (registry 205 states, tiles 77/256). Headline: pale_oak_log
is mechanically oak_log, and half its family already shipped out of
order — `pale_oak_wood` (183–185, bark tile 66), `pale_oak_planks`
(179) and `pale_oak_sapling` (198/202) exist, but the log itself,
stripped log and stripped wood do not, so the wood is uncraftable,
unstrippable, and does not anchor leaves. This block is therefore a
**family-completion** wave (9 states, 3 items, 3 tiles), not a row.
Two pale-specific findings: (1) the inferred map pair **14 QUARTZ
(axis=y) / 11 STONE (axis=x/z)** from `pale_oak_wood.md` §1.3 is now
cross-checked against two independent Wiki lists and stands (§1.2);
(2) pale oak log is the only log with a **load-bearing identity
predicate** beyond `#logs` — creaking-heart activation and resin
growth key on "is a pale oak log-family block, and what is its axis",
which a key-prefix check gets wrong in both directions (§1.4). That
makes the spruce_log §4.1 species descriptor (or at minimum a
`LogRef` species+variant+axis lookup) a correctness requirement
here, not just debt hygiene.

**Newer-block caution** (inherited): pale oak arrived in Java 1.21.4
(The Garden Awakens). Live Wiki tables now include post-26.1 poplar;
column order is a misread trap. Numbers below are anchored to the
26.1 dump where it carries them; Wiki-only values are flagged.

## 1. Minecraft spec

### 1.1 The block and its family (26.1 dump-verified)

`minecraft:pale_oak_log`, rotated pillar, **3 states**
`axis ∈ {x,y,z}`, default `axis=y` (block id 56, states 157–159).
Bark sides, end-grain caps on axis-perpendicular faces. Family, all
hardness **2.0**, blast **2.0**, `mineable/axe`, no correct-tool
requirement (drops itself by hand), filterLight 15, emission 0, full
cube, stack 64:

| Block | 26.1 block/state ids | Difference | In ZaCraftntion |
|---|---|---|---|
| `pale_oak_log` | 56 / 157–159 | bark sides, end caps; tree trunk | **absent** |
| `stripped_pale_oak_log` | 67 / 189–191 | axe-strip a placed log, axis kept, 1 durability, irreversible | **absent** |
| `pale_oak_wood` | 20 / 22–24 | bark all faces; craft 4 logs 2×2 → 3 | states 183–185 ✓ |
| `stripped_pale_oak_wood` | 86 / 246–248 | stripped grain all faces; axe-strip wood, or 4 stripped logs → 3 | **absent** |

Break times as oak: hand 60 ticks, wooden axe 30, stone 15, copper
12, iron 10, diamond 8, netherite 7, gold 5. Silk/Fortune no effect.
Explosion drop decay 1/power (JE). Placement axis from clicked face
(top/bottom→y, north/south→z, east/west→x); breaking any axis drops
that variant's item. Axe-use strips same-axis (log→stripped log,
wood→stripped wood), use beats placement, sneaking does not prevent
it (oak_log §1.4).

### 1.2 Map colours — inferred pair now cross-checked

Rotated-pillar rule: `axis=y` shows top/inner colour, `axis=x/z` the
bark colour; stripped forms show inner on all axes; wood inherits
the log's axis function despite bark on every face.
`pale_oak_wood.md` §1.3 inferred **14/11** from conflicting
secondary sources. Verification this wave, two independent Wiki
lists:

- **Log infobox pair list**, species order oak, spruce, birch,
  jungle, acacia, dark oak, mangrove, cherry, **pale oak**, poplar,
  then crimson/warped singles: …, cherry 36/43, **pale oak 14
  QUARTZ / 11 STONE**, poplar 22/34, stems 53/56. The poplar pair
  after pale is what makes the column alignment checkable — pale is
  the pair immediately before 22/34.
- **Stripped Log list** (inner colour only, same species order):
  13, 34, 2, 10, 15, 26, 28, 36, **14**, 22, 53, 56 — pale stripped
  = 14, consistent with inner=14 and with pale_oak_planks 14
  already in our props arm.

So: log y=14, log x/z=11, stripped log all 14, wood y=14 / x/z=11
(already coded, `builtin.rs` pale arm), stripped wood all 14.
Status upgrade: **inferred → Wiki-verified two ways**. Still not
Mojang-dump-verified (minecraft-data carries no map colours); a
data-generator pull remains the only stronger source, optional
before `--` (§6).

### 1.3 Fire, fuel, crafting, tags

- Flammability **ignite 5 / burn 5**, `logs_that_burn`; JE quirk: no
  direct lava ignition. ⚠ Wiki-generic, not in dump; no pale
  exception known.
- Fuel **300 ticks** all four variants; smelting any → 1 charcoal.
  ⚠ Wiki-generic.
- Crafting (dump `recipes.json` verified shapes):
  - **1 pale_oak_log → 4 pale_oak_planks** shapeless ✓ (dump lists
    only the log variant; wood/stripped → planks is Wiki-sourced,
    same dump limitation as spruce/pale-wood analyses).
  - **4 pale_oak_log 2×2 → 3 pale_oak_wood** ✓ shaped.
  - **4 stripped_pale_oak_log 2×2 → 3 stripped_pale_oak_wood** ✓.
  - **Creaking heart: pale_oak_log / resin_block / pale_oak_log
    vertical column → 1 creaking_heart** ✓ — ingredient is the
    **plain log only**: stripped log, wood and stripped wood do
    **not** substitute in the recipe, even though all four count
    for activation (§1.4). Do not wire a `pale_oak_logs` any-of
    group into this recipe.
  - Campfire/smoker accept it via `#logs` ✓ (dump expands).
- Tags: `pale_oak_logs`, `logs`, `logs_that_burn`, `mineable/axe`
  (block+item). `#logs` consumers: campfire/smoker, leaf-decay
  anchor for **any** species' leaves.
- Sound wood, instrument bass, friction 0.6, push NORMAL, opaque
  conductor, suffocates, mob-spawn surface. ⚠ Wiki-generic.

### 1.4 Creaking heart — the surrounded/aligned-log rules

This is the one place pale oak log identity is load-bearing, and
"surrounded" conflates two different rules that must not be merged:

**Activation (placed heart): alignment, not enclosure.** A creaking
heart becomes dormant (day) / awake (night) iff it sits **in a line
between two pale oak log-family blocks on its own axis** — the
neighbours at ±axis must each be one of `pale_oak_log`,
`stripped_pale_oak_log`, `pale_oak_wood`, `stripped_pale_oak_wood`
**with the same axis value as the heart**. The four side faces need
nothing; a heart in an open column of three works. Removing either
aligned neighbour reverts it to `uprooted` (if no creaking is
currently projected). Heart states: `axis` + `creaking_heart_state
∈ {uprooted, dormant, awake}` + `natural` bool. Awake window is
night (12600–23400 ticks), Overworld only; spawning/resin/creaking
mechanics belong to the creaking_heart analysis (BLOCK-LIST line
218), but the **predicate** belongs here: `is_pale_oak_log_family
(state) -> Option<axis>`. A key-prefix implementation fails both
ways: `starts_with("zc:pale_oak")` also matches planks/sapling/
leaves (wrong positives), and misses `zc:stripped_pale_oak_*`
(wrong negatives). Species+variant+axis must come from structured
data — spruce_log §4.1 descriptor `LogRef` with a species check.

**Generation (natural heart): enclosure.** In naturally generated
pale oaks the heart replaces a trunk log that is **completely
covered by other pale oak logs, never exposed to air**, in the top
trunk. Chance figures conflict across Wiki pages and are flagged,
not resolved: Pale Oak page says **20% attempt per tree, failing if
no fully-hidden log exists**; Creaking Heart page says **10% of
trees**. These are compatible if ~half of attempts fail the
hidden-log test, but that reconciliation is a guess — `[verify]`
against Mojang worldgen data before implementing either number.
Sapling-grown pale oaks **never** contain hearts (also no hanging
moss / moss patch — `pale_oak_sapling.md` §0). Hearts also generate
in certain abandoned-camp variants ⚠ [verify which].

**Resin:** hitting a heart-linked creaking at night makes the heart
grow 2–3 resin clumps on **nearby pale oak logs** (5 s cooldown).
Which family variants accept clumps (plain log only, or all four?)
is `[verify]` — same predicate question as activation, possibly a
different answer. Resin clump itself is BLOCK-LIST line 387.

### 1.5 Pale garden generation (output side)

- Pale oak generates naturally **only in the pale garden** biome
  (dark-forest variant, usually adjacent to dark forest, often
  elevated): dense canopy (hostile mobs can spawn in daytime), 2×2
  trunk with irregular branch logs (dark-oak-like), pale hanging
  moss under canopy, pale moss ground patches, eyeblossoms on the
  ground, no biome music. Abandoned camps in the biome also contain
  pale oak logs ⚠ [verify structure contents].
- Sapling growth: 2×2 saplings only (lone sapling never grows,
  already our behaviour), thick trunk + irregular branches,
  dark-oak-like canopy; **no heart, no hanging moss, no moss
  patch** from growth. Exact trunk/canopy parameters are
  configured-feature data `[verify]` in `pale_oak_sapling.md`; this
  block only needs to *be* the placed state (axis=y trunk, branch
  logs axis x/z ⚠ [verify branch orientation rule]).
- Stripped/wood variants never generate; crafted/stripped only.

## 2. ZaCraftntion today

- **Family is 3/12 states.** `pale_oak_wood` 183–185 with bark tile
  66 bundled in both Faithful packs (`pale_oak_log.png`), props arm
  with map 14/11, fuel item 300, sim placement axis arm, UI
  axis-exclusion (184/185). Around it: `pale_oak_planks` 179 (map
  14, in `PLANKS` group), `pale_oak_sapling` 198/202 (stage-advance
  only, mega-only correctly never grows alone). **No log, stripped
  log, or stripped wood** row/item/tile/recipe anywhere.
- **Consequences of the missing log, live today:**
  1. Pale wood is **uncraftable** (recipe input absent) and pale
     planks have **no log→planks recipe** — `zc-items` `LOGS`
     group is oak-only and feeds oak planks; there is no
     `PALE_OAK_LOGS` group. Adding pale keys to oak's `LOGS`
     would craft oak planks from pale wood (birch_log trap).
  2. Pale wood is **unstrippable**: viewer strip is gated on
     `oak_log_family` (`viewer.rs` axe-strip), and stripped pale
     wood does not exist to strip into anyway.
  3. Pale wood **does not anchor leaves**: `zc-behavior/leaves.rs`
     anchor = `oak_log_family(state).is_some()` — live `#logs`
     violation already recorded in spruce_log §2. A pale log added
     by cloning the wood arm repeats it.
  4. Sapling loop is open at both ends: no pale_oak_leaves to drop
     saplings or canopy with, growth placer oak-only.
- **Clone traps specific to adding the log naively:**
  - Props: the pale arm matches `starts_with("zc:pale_oak_wood")`
    only. A `zc:pale_oak_log` row added without a props arm falls
    to defaults (wrong blast/map/drop handling); widening the arm
    to `starts_with("zc:pale_oak")` would swallow planks (179,
    blast 3, map 14, ignite/burn 5/20) and sapling (blast 0) —
    arm order in `apply_minecraft_props` makes this a silent
    corruption, not a compile error. Descriptor lookup
    (spruce_log §4.1 step 2) deletes the whole class.
  - Meshing: tile arm matches the three wood states → bark all
    faces. Log needs end tile on axis-perpendicular faces,
    stripped log stripped-end/stripped-side, stripped wood
    stripped-side all faces. Faithful sources present unbundled:
    `pale_oak_log_top.png`, `stripped_pale_oak_log.png`,
    `stripped_pale_oak_log_top.png` in `~/workspace/faithful-ref/
    {f32,f64}`; bark already bundled as tile 66.
  - Sim placement: two back-to-back axis arms (pale wood, oak
    family) in `interaction.rs`; log clone = third copy.
  - Key naming: pale wood uses slash form `zc:pale_oak_wood/
    axis_x`; new states should follow (`zc:pale_oak_log/axis_x`,
    axis=y bare key), oak's `_axis_x` stays recorded history.
- **Terrain/entities:** 5 biomes (Ocean/Plains/Forest/Desert/
  RockyHills), oak trees only, no pale garden, no creaking heart /
  creaking / resin / hanging moss / eyeblossom blocks or entities
  (`grep creaking|resin crates/` empty; BLOCK-LIST lines 218,
  387–399 unstudied). No fire engine, no furnace — 5/5 odds, fuel
  300 and charcoal are data without consumers, as for every log.
- Engines that consume the row correctly once it exists: mining/
  loot, blast/piston/spawn/conduction/suffocation, save palette
  (key-based), lighting. Atlas 77/256 — capacity not a constraint.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Family completion | 12 states + 4 items + 4 tiles | wood only (3 states, 1 item, 1 tile); log/stripped/stripped-wood absent | **High** for this block; 9 states + 3 items + 3 tiles of data |
| 2 | Recipes | log→4 planks; 4 log→3 wood; 4 stripped→3 stripped wood; heart column (plain log only) | none pale; wood uncraftable, planks uncraftable-from-log | Medium — chain testable on landing (planks+wood exist) |
| 3 | Axe-strip | log→stripped, wood→stripped wood, axis kept | oak only; pale wood unstrippable live | Medium — falls out of descriptor |
| 4 | Leaf anchor `#logs` | any log anchors any leaves | oak only; pale wood broken live | Medium — silent wrongness |
| 5 | Species descriptor | data-driven family | oak helpers + pale clone, 6 touchpoints (spruce_log §2) | **High architectural**; here also correctness (§1.4 predicate) |
| 6 | Creaking-heart predicate | any of 4 pale variants, same axis, both sides; recipe plain-log-only; resin on nearby pale logs | no heart block/entity; no pale-family predicate exists | High for heart wave; predicate design must land with descriptor |
| 7 | Map colours | 14/11, stripped 14 (§1.2) | wood arm already 14/11 ✓; no rows for rest | Low — verified pair, just apply |
| 8 | Sapling growth output | 2×2 mega pale oak, no heart/moss | sapling stalls stage 1; no pale leaves | High for survival loop; leaves wave |
| 9 | Pale garden worldgen | biome, dense 2×2 trees, hearts enclosed, moss, eyeblossom, camps | oak-only, 5 biomes | High for renewable source; separate terrain programme |
| 10 | Fire/fuel/charcoal | 5/5, 300, charcoal | fields pattern exists; no engines | Medium, shared |
| 11 | UV rotation lying bark | grain along axis | absent (oak B4) | Low–Medium, shared pillars |
| 12 | Mining/drops/piston/spawn | §1.1 | engines done, species-agnostic | Low — data entry |

## 4. Parity plan

### 4.1 Descriptor first (spruce_log §4.1, pale is the sentinel case)

Do not clone the pale-wood arm a second time. The descriptor design
in `spruce_log.md` §4.1 already anticipates pale: `WoodSpecies`
row with explicit `[variant][axis]` state ids and keys, sentinel
cells for unallocated variants, `complete: false`. Pale completion
is then **filling nine sentinel cells with data** — log (variant 0),
stripped log (1), stripped wood (3) — plus `complete: true`, and
every consumer (props map 14/11 via `map_top`/`map_bark`, meshing
`LOG_TILES`, sim placement, viewer strip via `stripped_form`,
leaves anchor via `is_log`, items groups) works with zero new match
arms. If the descriptor wave has not landed when pale log is
scheduled, pale log should wait for it or pay it — spruce/birch/
jungle analyses all queue behind the same decision, and §1.4 makes
pale the species where prefix-matching is provably wrong, so a
clone here also has to hand-write the heart predicate correctly.

One descriptor addition this block requires: species identity must
be queryable for the heart predicate —
`log_family(id) -> Option<LogRef{species, variant, axis}>` already
provides it; the heart wave consumes
`log_family(id).is_some_and(|l| l.species == SPECIES_PALE_OAK &&
l.axis == heart_axis)`. No pale-specific registry API needed.
Resin-target variants `[verify]` (§1.4) may need variant filtering
on the same `LogRef` — data, not new plumbing.

### 4.2 Family completion itself — S, data entry once ids allocated

1. Registry: 9 states `opaque_cube(…, 2.0, Axe)`, keys
   `zc:pale_oak_log[/axis_x|/axis_z]`,
   `zc:stripped_pale_oak_log[…]`, `zc:stripped_pale_oak_wood[…]`
   (axis=y bare). Props via descriptor: blast 2, map top 14 /
   bark 11 (stripped variants 14 all axes by the generic rule),
   Wood, 5/5, drop per variant, requires_correct_tool false,
   spawn_surface true, push NORMAL.
2. Items: 3 × `fuel_block(key, axis_y_state, 300)`, stack 64.
   (Wood item exists; do not re-append.)
3. Meshing/packs: 3 new tiles (end `pale_oak_log_top`, stripped
   side, stripped end) into faithful-32x + faithful-64x with
   pack.toml entries and License v4 hygiene; bark reuses tile 66.
   No tint. `LOG_TILES` pale row = [66, end, stripped_side,
   stripped_end].
4. Recipes: `any_of PALE_OAK_LOGS ×1 → 4 pale_oak_planks` (own
   group, never oak's `LOGS`); `4× pale_oak_log → 3 pale_oak_wood`;
   `4× stripped_pale_oak_log → 3 stripped_pale_oak_wood`;
   `needs_table: false`. Priority vs planks in `craft_first` is
   the spruce_log §2 collision — same owner call, recommend
   planks-first + documented debt. Creaking-heart recipe waits for
   resin_block + heart rows; record plain-log-only ingredient
   (§1.3) in that wave, do not pre-wire an any-of group.
5. Strip/placement/anchor: no pale code under descriptor; pale
   wood becomes strippable the day stripped wood is allocated.
6. Growth/garden/heart: not this row. `--` scope §6 Q3.

### 4.3 Allocation needs (claiming NO ids — main agent ledger assigns)

- Completion: **9 block state ids, 3 item ids, 3 tile ids**.
  Registry 205 → 214, tiles 77 → 80/256 (before/after other waves
  in flight; relative counts are the claim, not absolutes).
- BLOCK-LIST order: pale_oak_log (77) → stripped_pale_oak_log (88)
  → stripped_pale_oak_wood (107), interleaved with other species.
  Recommend allocating all 9 together in the pale_oak_log wave —
  descriptor row completion is all-or-nothing, and log without
  stripped forms ships unstrippable again. Mark stripped entries
  studied/done with it.
- `--` criteria proposal: 12/12 states + items + tiles + placement
  axis + strip both conversions + planks/wood recipes + map
  14/11/14 + leaf anchor. Growth (needs pale_oak_leaves, line
  115), pale garden, creaking heart/resin, fire/furnace,
  UV rotation are recorded shared deferrals — owner confirms.

### 4.4 Tests (exact assertions, when implemented)

- Rows: all 12 pale states hardness 2, blast 2, ignite/burn (5,5),
  axe, requires_correct_tool false, drop = own variant; map:
  log y=14, log x/z=11, stripped log all 14, wood y=14, wood
  x/z=11, stripped wood all 14.
- Descriptor: pale row `complete`, no sentinel cells;
  `stripped_form(pale_wood axis=z)` = stripped wood axis=z (was
  None); oak/pale anti-drift (rows differ only in name/keys/
  states/map pair/planks key).
- Placement: 6 clicked faces → axis y/y/z/z/x/x for log, stripped
  log, stripped wood (wood regression).
- Meshing: axis=x log East/West = end tile, other 4 bark; stripped
  log axis=z North/South = stripped end, sides stripped side;
  stripped wood all stripped side; wood all bark (regression).
- Strip: axe on axis=z pale log → stripped axis=z, durability −1;
  axe on pale wood → stripped wood same axis; axe on stripped →
  no-op; non-axe → placement.
- Mining: hand 60 ticks drops 1; wooden axe 30; diamond axe 8.
- Recipes: each of 4 pale variants → 4 pale_oak_planks (not oak);
  4 pale logs → 3 pale wood; 3 logs → no wood; 2 oak + 2 pale logs
  → no wood of either; 4 stripped logs → 3 stripped wood.
- Leaves anchor: oak leaves beside pale_oak_log (any axis/variant,
  incl. wood) distance 1, no decay; removing it starts decay
  (regression for the live pale-wood bug).
- Heart predicate (unit-level, before heart block exists):
  `log_family` species check accepts all 12 pale states with
  correct axis, rejects pale_oak_planks/sapling/leaves and every
  oak/spruce state — the two prefix-matching failure modes.
- Texture: both packs resolve end/stripped tiles, not `missing`;
  bark still tile 66.

## 5. Architecture blockers

- **B1 (decision, shared): descriptor now vs clone.** Spruce_log
  §4.1 design; pale is its sentinel-completion proof case and the
  species where identity-by-prefix is wrong (§1.4). Cloning pale
  wood's arm for log/stripped forms adds touchpoint copies #3–4
  for this species alone.
- **B2 (survival loop): pale_oak_leaves + 2×2 growth placer.**
  Log alone does not close the loop: sapling stalls at stage 1,
  canopy block absent, mega trunk/branch placer unbuilt, and the
  growth path must **exclude** heart/moss decorations
  (`pale_oak_sapling.md`). Leaves wave is the unlock.
- **B3 (worldgen): no pale garden.** Renewable natural source,
  enclosed-heart generation (20% attempt vs 10% effective —
  `[verify]`, §1.4), hanging moss, eyeblossom, camps, biome
  density/music. Separate terrain programme; family ships
  crafting/creative-first with `--` criteria stating so.
- **B4 (entity/block system): creaking heart + creaking + resin.**
  Activation predicate (§1.4) is cheap once descriptor lands;
  heart states/ticking, creaking mob (freeze-when-watched,
  invulnerable-while-linked), resin growth are their own waves
  (BLOCK-LIST 218, 387–399). Do not let heart scope block the log
  family, and do not fake activation with enclosure checks —
  alignment is the rule.
- **B5 (shared, pre-existing): fire engine, furnace/charcoal,
  recipe shape/chooser, UV rotation, strip in viewer.** Pale
  inherits all; data lands with the row via descriptor.
- Non-blockers checked: state-id space (205/65536), atlas
  (77/256), save palette (explicit keys), lighting/physics (full
  opaque cube), items any-of groups (PLANKS precedent).

## 6. Open questions for owner

1. Descriptor (spruce_log §4.1) before pale completion
   (recommended — pale fills sentinel cells, heart predicate comes
   free), or clone the pale-wood arm for the remaining 9 states
   and hand-write the heart predicate later?
2. Allocate all 9 remaining states in the pale_oak_log wave
   (recommended) despite BLOCK-LIST interleaving (77/88/107),
   marking stripped entries with it?
3. `--` scope: family+recipes+strip+anchor now, growth/garden/
   heart/fire/furnace as recorded deferrals — or hold `--` until
   the sapling loop closes with pale_oak_leaves?
4. Creaking-heart generation chance: implement 20%-attempt-with-
   hidden-log-failure (Pale Oak page) or 10%-of-trees (Heart
   page), or defer the number to a Mojang worldgen data pull
   (recommended — same pull settles branch-log orientation and
   resin-target variants)?
5. Map pair 14/11 now Wiki-verified two ways (§1.2): accept for
   `--`, or still require Mojang data-generator confirmation?

## Uncertainty flags

- Map pair **14 QUARTZ / 11 STONE** upgraded from inferred to
  Wiki-verified (Log pair list + Stripped Log list, poplar column
  alignment checked); minecraft-data carries no map colours, so
  Mojang-source confirmation is still outstanding if owner wants
  it (§6 Q5). Live Wiki includes post-26.1 poplar — recheck column
  order if re-deriving.
- Heart generation chance **20% attempt (fails without fully-hidden
  log) vs 10% of trees** — Wiki pages conflict/reconcile only by
  guess; `[verify]` via Mojang worldgen data (§1.4).
- Resin clump target variants (plain log only vs all four family
  variants) `[verify]`; activation accepting all four same-axis
  variants is Wiki-stated (Creaking Heart usage) and consistent
  across secondary sources.
- Flammability 5/5, JE lava quirk, fuel 300, charcoal, sound wood,
  instrument bass: Wiki-generic log rules, not pale-specifically
  dump-verified. Low risk, flagged per convention.
- Planks from wood/stripped variants: Wiki-sourced; dump lists
  only pale_oak_log → 4 planks. Heart recipe plain-log-only is
  dump-verified shape.
- Abandoned-camp pale log/heart contents, branch-log axis rule,
  exact mega trunk/canopy parameters: `[verify]` worldgen data,
  not re-derived here.

## Size estimate

Family completion itself: **S** (9 states + 3 items + 3 tiles +
3 recipes, zero behaviour code under descriptor). Descriptor +
oak/pale migration: **M shared** (spruce_log §4.1), pays for every
remaining species and supplies the heart predicate. Leaves/growth,
pale garden, creaking heart/creaking/resin: separate waves.
