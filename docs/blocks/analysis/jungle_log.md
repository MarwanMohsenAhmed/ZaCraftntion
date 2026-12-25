# jungle_log — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
`blocks.json` (local `~/workspace/minecraft-data-ref/`, jungle family
rows read directly), Minecraft Wiki (Log / Wood / Cocoa / Jungle Tree
semantics), `oak_log.md` (template species), `pale_oak_wood.md`
(first non-oak log-family block + species-generalization decision),
`jungle_planks.md` + `jungle_sapling.md` (species neighbours), our
code at HEAD `cb86f97`. Note: no `spruce_log.md` exists yet — spruce
log is unstudied, so oak + pale oak are the precedents. Uncertainties
are flagged **[verify]**, never invented.

Headline: jungle_log is mechanically oak_log with different textures
and map colours, plus two species-only interactions no other log has:
**cocoa pods attach only to jungle log**, and it is the trunk of the
tallest overworld trees (small jungle + 2×2 mega jungle, branches,
vine drapery, worldgen cocoa). The block row is trivial data; the
work is (a) the still-unpaid species generalization — every log
touchpoint is oak-hardcoded and pale_oak_wood was landed as a clone,
so jungle would be clone #3 — and (b) the missing jungle tree
generation that is its only survival source. Jungle planks (state
175) and jungle sapling (189/194) already exist, but the sapling
advances stage and then never grows (`zc-behavior/src/sapling.rs`:
"only oak has a tree today"), and planks have no log to craft from:
jungle_log is the missing middle of an otherwise-started species.

## 1. Minecraft spec

### 1.1 Identity, states, family (26.1 dump-verified)

`minecraft:jungle_log`, **3 states**: `axis ∈ {x, y, z}`, default
`axis=y` (block id 52, states 145–147). Rotated pillar: end-grain
(`jungle_log_top`) on the two faces perpendicular to axis, bark
(`jungle_log`) on the other four. Placement axis from clicked face,
exactly as oak_log §1.2 (top/bottom→y, north/south→z, east/west→x);
one item, axis decided at placement, any axis drops the same item.

Family — four blocks × 3 axis states = **12 states**, all hardness
**2.0**, blast **2.0**, `mineable/axe`, no correct-tool requirement
(drops itself by hand), filterLight 15, emission 0, full cube,
stack 64 (all dump-verified):

| Block | 26.1 id / states | Difference |
|---|---|---|
| `jungle_log` | 52 / 145–147 | bark sides, end caps; tree trunk; **cocoa support** |
| `stripped_jungle_log` | 63 / 177–179 | axe-strip a placed log, axis kept, 1 durability, irreversible |
| `jungle_wood` | 74 / 210–212 | bark all six faces; craft 4 jungle_log 2×2 → 3 |
| `stripped_jungle_wood` | 82 / 234–236 | stripped grain all faces; strip jungle_wood, or 4 stripped logs 2×2 → 3 |

Shared with oak (oak_log §1.3–1.7, not re-derived): break times
hand 60 ticks, wooden axe 30, stone 15, copper 12, iron 10, diamond
8, netherite 7, gold 5; Silk Touch/Fortune no effect; explosion
drop decay 1/power; flammability **ignite 5 / burn 5** (logs, not
planks' 5/20), JE lava does not ignite logs directly; fuel **300
ticks**, smelts to charcoal; sound group wood; note-block
instrument bass; friction 0.6; piston push NORMAL; opaque redstone
conductor; suffocates; valid spawn surface; tags `logs`,
`logs_that_burn`, `jungle_logs`, `mineable/axe`. Leaf-decay anchor:
any `#logs` state anchors any species' leaves at distance 1 —
species need not match.

### 1.2 Map colour (axis-dependent — the clone trap)

Rotated-pillar rule: `axis=y` shows the inner/top colour, `axis=x/z`
the bark colour. For jungle (jungle_planks §1.1, Wiki map table):
**axis=y → 10 DIRT** (same as jungle planks), **axis=x/z → 34
PODZOL** (bark). By the oak pattern in code: stripped log/wood →
10 on all axes (stripped grain is inner wood), jungle_wood inherits
the log function (y=10, x/z=34) despite bark on every face.
**[verify]** stripped = 10 all axes against a Mojang data-generator
report or in-game map before `--`; the y=10 / lying=34 pair is
Wiki-table-sourced. Copying oak's 13/34 or pale oak's inferred
14/11 would both be wrong — third species, third pair, again proof
map colour is per-species data.

### 1.3 Crafting / economy

- 1 jungle_log / jungle_wood / stripped_jungle_log /
  stripped_jungle_wood → **4 jungle_planks**, shapeless. (Dump
  `recipes.json` lists only the jungle_log variant — same limitation
  as spruce/jungle planks; Wiki confirms all four. **[verify]** in
  dump terms only.)
- 4 jungle_log 2×2 → 3 jungle_wood; 4 stripped → 3 stripped wood
  (shaped; oak precedent — neither recipe exists in our engine yet
  even for oak).
- `#logs` tag ingredient: campfire (3), smoker (4) etc. accept
  jungle forms. Our `LOGS` group in `zc-items` is currently only
  the four oak forms and feeds oak_planks — jungle forms must NOT
  be added to that group (they would craft oak planks); they need
  their own species group feeding jungle_planks, which is exactly
  the descriptor argument (§4.1).

### 1.4 Cocoa — the species-only interaction

Cocoa (`minecraft:cocoa`, own BLOCK-LIST row, dump: hardness 0.2,
blast 3.0, **12 states** = `age 0–2 × facing N/S/E/W`, filterLight
0) is a horizontal-facing attachment block that **can only be
placed against / survive on jungle log**. Facts the jungle_log
implementation must not break, even though cocoa itself is a later
block:

- Support predicate is species-specific: the block behind the pod
  (opposite its facing) must be jungle log. **[verify]** whether
  stripped_jungle_log / jungle_wood also support cocoa or only the
  exact `jungle_log` block (any axis) — high-confidence memory says
  exact jungle_log only, which would make stripping a trunk pop its
  pods; this is precisely the kind of quirk to verify against
  Mojang data/decompiled `CocoaBlock.canSurvive` before implementing
  either block, not guess.
- Support removed/converted → pod pops and drops (age-dependent
  drop count: age 2 drops 3 cocoa beans, younger ages 1 **[verify
  exact]**); growth age 0→1→2 on random tick, bone-mealable.
- Worldgen: cocoa pods generate on jungle/mega-jungle trunks in
  jungle biomes (age 2, on trunk sides). Sapling-grown trees do
  **not** bear cocoa (jungle_sapling §1.5, flagged there too) —
  cocoa is worldgen decoration + player farming, never growth
  output. Do not attach cocoa placement to sapling growth.
- Consequence for this block: jungle_log needs a stable species
  identity other systems can predicate on ("is jungle log, variant
  X, axis Y"), not just four anonymous cube rows. A descriptor /
  family query (§4.1) provides it; key-string matching
  (`starts_with("zc:jungle_log")`) would silently include/exclude
  stripped forms depending on spelling — the cocoa quirk above
  makes that distinction load-bearing.

### 1.5 Vines on jungle trees

Vine (`minecraft:vine`, own row; dump: hardness/blast 0.2, 32
states = five face booleans, no collision, climbable, spreads
downward/sideways on random tick, shears-only drop) drapes jungle
worldgen trees: hanging from canopy edges and trunk sides. Vine
attaches to any solid face — jungle log is not special as a
support; the jungle-specific part is purely generation decoration.
Whether sapling-grown mega jungle also generates vines is
**[verify]** (jungle_sapling §1.5). Nothing vine-shaped belongs in
jungle_log's implementation beyond not blocking the decoration
hook in tree generation (§4.4).

### 1.6 Generation — small and mega jungle trees

- Biomes: jungle, sparse jungle, bamboo jungle. No jungle biome
  exists in our terrain (Ocean/Plains/Forest/Desert/RockyHills).
- **Small jungle tree** (also the single-sapling form): trunk
  height **4–7 [verify range]**, axis=y jungle log, small layered
  jungle-leaves canopy, occasional branch logs (axis x/z)
  **[verify]**. Worldgen instances may carry cocoa + vines.
- **Mega jungle tree** (2×2 saplings, or worldgen): 2×2 trunk,
  height **10–31 [verify range]** — tallest overworld tree —
  multi-layer canopy, branch logs axis x/z, vines hanging from
  canopy/trunk **[verify grown vs worldgen-only]**, cocoa on trunk
  sides in worldgen. Trunk interior logs are still ordinary
  axis=y jungle_log states (no special "mega" state).
- Structures: jungle temple uses mossy cobblestone/stone brick,
  not jungle log **[verify]**; shipwreck variants use jungle
  planks (jungle_planks §6, unverified); no structure is a
  meaningful jungle_log source. Renewable source = trees only.
- Fallen jungle logs do not generate in vanilla **[verify]** (fallen
  logs are a later/other-species feature class) — do not invent.

## 2. ZaCraftntion today

- **Jungle log family: absent entirely.** No registry row, item,
  tile, or pack entry for any of the four forms (grep `jungle` in
  `crates/` hits only planks 175, sapling 189/194, their tiles
  58/70, items, and the planks map-colour arm). Registry head:
  `BUILTIN_COUNT = 204` states, `BUILTIN_TILE_COUNT = 76` (atlas
  already grown past the old 64 cap; tint mask `[u64; 4]`).
- **Species neighbours exist but are stranded**: jungle_planks is
  craftable from nothing (no log recipe feeds it; generic `#planks`
  consumption works), jungle sapling plants/pops/stage-advances via
  the wave-7 sapling engine but stage 1 never grows a tree
  (`sapling.rs`: oak-only `grow_oak`, other species return). There
  is no jungle_leaves either (28 states, sapling drop **2.5%** —
  half oak's rate, jungle_sapling §1.1 trap).
- **Log machinery is oak-hardcoded at every touchpoint**, and pale
  oak wood landed as a partial clone rather than the generalization
  pale_oak_wood §4 recommended:
  1. Registry helpers `oak_log_family_state` / `oak_log_family`
     (family 0–3 × axis, legacy id 8 = oak axis=y) +
     `pale_oak_wood_state` / `is_pale_oak_wood` (3 states, wood
     only — no pale log/stripped forms exist).
  2. Props: `apply_minecraft_props` has a hand-written oak arm
     (blast 2, map 13/34 axis rule, 5/5, per-form drop) and a
     separate pale-wood arm (inferred 14/11). A jungle arm would be
     copy #3; a bare row without an arm silently inherits blast 0 /
     map 0 / stone sound (coarse_dirt warning).
  3. Meshing `tile_for_face`: oak family arm (end/side/stripped
     tiles by family+axis) + pale wood single-tile arm. No UV
     rotation for lying-log bark grain (oak_log B4, still open —
     jungle branch logs in mega trees would show it).
  4. Sim placement `interaction.rs`: two separate axis-rewrite
     blocks (pale wood, then oak family), clicked-face rule
     duplicated. Jungle = third copy.
  5. Viewer axe-strip: `oak_log_family` only — pale wood cannot
     even be stripped today; jungle log/wood stripping needs the
     same generalization or a third intercept.
  6. Items: `LOGS` group = four oak forms → oak_planks; fuel rows
     hand-listed per form. No 4→3 wood recipe for any species.
  7. Leaves decay anchor (`zc-behavior/src/leaves.rs`):
     `oak_log_family(state).is_some()` — a jungle canopy (when
     jungle_leaves lands) would rot off its own trunk, and jungle
     log would not anchor oak leaves, both wrong vs `#logs`.
- **Terrain/sapling growth**: oak-only trees (`features.rs`
  `tree_in_cell` Forest 0.45 / Plains 0.045, oak trunk+canopy);
  no jungle biome, no small/mega jungle generator, no cocoa/vine
  blocks or decoration. Mega jungle is the largest tree generator
  in the overworld set (2×2 trunk to ~31, branches, hundreds of
  canopy cells — edit-capacity/relight cost on the owner's Vega
  must be measured, jungle_sapling §5).
- **Textures**: Faithful source present and unbundled in both
  resolutions: `jungle_log.png`, `jungle_log_top.png`,
  `stripped_jungle_log.png`, `stripped_jungle_log_top.png` (plus
  `cocoa_stage0–2.png`, `vine.png` for their own waves). Jungle
  wood/stripped wood reuse bark/stripped-side tiles all faces — 4
  new tiles total for the family. Pre-coloured, no tint. Bundle
  per Faithful License v4 hygiene (needed tiles only, credit +
  license already in packs).

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Family existence | 12 states, 4 items, 4 tiles | nothing | **High** for block; trivial data once allocated |
| 2 | Species generalization | data-driven species | oak hardcoded ×7 touchpoints; pale = partial clone; jungle = clone #3 | **High architectural** — decision overdue since pale_oak_wood |
| 3 | Survival source | jungle biomes, small+mega trees | no biome/tree; sapling never grows; planks stranded | **High** — row alone is creative-only |
| 4 | Log→planks recipe | 4 forms → 4 jungle_planks | `LOGS` group is oak-only and must stay oak-only | Medium — species recipe group needed |
| 5 | Axe stripping | log→stripped, wood→stripped wood, axis kept | viewer intercept oak-only (pale wood unstrippable today) | Medium — falls out of generalization |
| 6 | Leaf anchor `#logs` | any log anchors any leaves | anchor = oak family only | Medium — jungle canopy would self-rot |
| 7 | Cocoa support identity | pods only on jungle log **[verify stripped/wood]** | no cocoa; no species predicate to hang it on | Medium — design constraint now, block later |
| 8 | Map colour | y=10, lying=34, stripped 10 **[verify]** | no jungle arm; bare row defaults wrong | Low data, classic clone trap |
| 9 | Mega-tree generation | 2×2, 10–31, branches, vines, cocoa | no generator; edit-capacity unmeasured | **High** for `--`, L-sized terrain/behavior work |
| 10 | Lying-log bark UV rotation | grain along axis | fixed UVs (oak B4) | Medium shared; mega branches expose it |
| 11 | Fire/fuel/charcoal | 5/5, 300t, charcoal | fields exist; no fire/furnace engine | Medium shared |
| 12 | 4→3 wood crafting | shaped 2×2 | no such recipe any species (shaped patterns absent) | Low–Medium shared |

## 4. Parity plan

### 4.1 Generalize by species descriptor — do it now, jungle is the forcing case

Pale_oak_wood recommended this and got cloned instead (wood-only,
unstrippable, own sim/meshing/props arms). Jungle needs the full
12-state family + stripping + anchor + recipe group + cocoa
predicate, so cloning now means writing every touchpoint a third
time and migrating three species later instead of two. One const
descriptor per species in `zc-registry`: species key, four form
keys, map-colour pair (top/bark), tile names, planks key; helpers
`log_family_state(species, form, axis)` /
`log_family(id) -> Option<(Species, form, axis)>` /
`is_log(id)` / `stripped_form(id)` replacing oak/pale helpers
(legacy oak id 8 and pale wood ids keep meaning — descriptor rows
encode existing ids, append-only preserved). Consumers updated
once: props arm (generated from descriptor), meshing tile arm,
sim axis rewrite (one block), viewer strip (any species),
leaves anchor (`is_log`), items (per-species log group → species
planks; fuel rows). Cocoa predicate later = `species == Jungle &&
form == Log` (pending §1.4 verify) — expressible only with this
identity. If owner rejects the refactor, fallback is clone #3
following pale pattern exactly, with the migration debt named in
the wave report — not silent.

### 4.2 Jungle family rows — S, data once ids allocated (claiming none)

- 12 states appended (log/stripped/wood/stripped-wood × axis
  y/x/z in descriptor order), `opaque_cube` hardness 2.0 axe;
  props blast 2.0, map y=10 / lying=34 / stripped=10, sound Wood,
  ignite/burn 5/5, drop = own form item, spawn_surface true,
  push NORMAL, friction default.
- 4 items `fuel_block` 300, stack 64, place axis=y state (sim
  rewrites axis from clicked face).
- 4 tiles (bark, end, stripped side, stripped end); wood = bark
  all faces, stripped wood = stripped side all faces; bundle
  Faithful 32/64 PNGs + pack.toml entries. Atlas 76 tiles today —
  fits the grown atlas; confirm headroom at allocation time.
- Recipes: jungle log group (4 forms) → 4 jungle_planks, ordered
  before generic planks consumers so one-key crafting never turns
  jungle logs into oak anything; 4→3 wood recipes deferred with
  shaped-pattern support (all species together).
- Creative inventory: one entry per form (axis variants hidden,
  oak precedent).

### 4.3 Behaviour wiring (falls out of §4.1, verify each)

Placement axis 6 faces × 4 forms; axe-strip log→stripped and
wood→stripped-wood same axis, 1 durability, use beats placement;
mining hand 60 / wooden axe 30 self-drop; leaves anchor accepts
jungle forms (test: oak leaves beside jungle log get distance 1);
piston push NORMAL; suffocation/spawn via opaque cube. No
jungle-specific behaviour code beyond descriptor data — cocoa and
vines are their own blocks (§1.4–1.5), with the support-identity
constraint recorded here so their waves don't re-derive it.

### 4.4 Source chain (separate waves, required for `--`)

1. Jungle leaves (28 states, 2.5% sapling loot — per-species loot
   data, not oak's 5%) + descriptor-based leaves maintenance.
2. Sapling growth: small jungle tree from single sapling; 2×2
   detection → mega jungle (consume 4, obstructed = zero edits,
   stays stage 1). Tree placer shared terrain+behavior, caller
   seeded RNG, explicit unloaded-chunk rule (abort, no partial
   trees), edit-capacity decision for hundreds of cells.
3. Terrain: jungle/sparse/bamboo-jungle biomes + natural
   small/mega trees with cocoa (age 2 on trunks) and vine
   decoration — decoration hooks in the placer, not hardcoded
   into sapling growth. Verify §1.6 parameters against Mojang
   configured-feature data vs Wiki ranges before coding heights.
4. Cocoa block wave: support predicate per §1.4 verify result;
   stripping a cocoa-bearing trunk behaviour follows from it.

### 4.5 Tests (exact assertions, when implemented)

- Descriptor: oak/pale/jungle rows differ only in
  key/map-colour pair/tiles; legacy oak id 8 = (oak, log, y);
  pale wood ids unchanged.
- Rows: all 12 hardness 2 / blast 2 / 5-5 / axe / self-drop;
  map colours y=10, x/z=34, stripped all 10.
- Placement: 6 clicked faces → axis y/y/z/z/x/x per form.
- Meshing: axis=x log end tile East/West only; wood bark all
  faces; stripped wood stripped-side all faces.
- Strip: axe on axis=z jungle_log → stripped axis=z, durability
  −1; jungle_wood → stripped wood; stripped target no-op; pale
  wood becomes strippable via same path (regression for clone).
- Crafting: each jungle form → 4 jungle_planks; jungle log never
  yields oak planks; oak forms still → oak planks.
- Anchor: oak leaves adjacent to jungle log (any form/axis)
  distance 1, no decay; jungle leaves (when landed) anchored by
  oak log.
- Mining: hand 60 ticks drops 1; wooden axe 30; diamond axe 8.
- Texture: both packs resolve 4 jungle tiles, not `missing`.

## 5. Architecture blockers

- **B1 (decision, overdue): species descriptor vs clone #3**
  (§4.1). Pale oak proved cloning ships faster and strands
  behaviour (unstrippable). Jungle is the last cheap moment:
  two species to migrate, and cocoa makes species identity
  load-bearing, not cosmetic.
- **B2 (worldgen/growth): no jungle biome, tree placer, or mega
  form.** Largest tree generator in the set; shared with
  jungle_sapling/jungle_leaves. Row can ship creative/crafting-
  first only if owner accepts source lag in `--` criteria.
- **B3 (shared): fire engine, furnace/charcoal, shaped recipes
  (4→3 wood), lying-log UV rotation, explosion drop decay.**
  None blocks the row; all block full parity.
- **B4 (identity for cocoa):** support predicate needs
  species+form query; key-string matching is fragile exactly
  where the stripped-support quirk lives. Resolved by B1.

## 6. Open questions for owner

1. Descriptor generalization now (recommended, §4.1) or clone
   jungle as species #3 and migrate later — knowing pale wood is
   already stranded unstrippable by the clone route?
2. Scope: full 12-state family in one wave (recommended — forms
   are data once descriptor exists) or log-only first like pale
   wood, stranding stripped/wood obtainability?
3. Source order: jungle leaves + sapling growth (small tree)
   before/with log so survival loop closes, or log row first
   creative-only? Mega jungle + biome timing vs small tree?
4. Cocoa verify (§1.4): stripped/wood support or exact jungle_log
   only — pull Mojang data/decompiled check in cocoa wave, or
   verify now because it shapes the descriptor predicate?
5. `--` criteria: does jungle_log require biome/mega-tree/cocoa
   parity, or cube+family+crafting+strip+anchor with generation
   deferred (same question as every species — answer once)?

## Uncertainty flags

- Map colours: y=10 / lying=34 Wiki-table (jungle_planks §1.1);
  stripped=10 all axes inferred from oak pattern. No Mojang
  data-generator report in local dump. Verify before `--`.
- Cocoa support exactness (stripped/wood), age drop counts,
  sapling-grown trees bearing cocoa (expected no) — §1.4.
- Tree parameters: small 4–7, mega 10–31, branch frequency,
  grown-mega vines — Wiki ranges, configured-feature data not in
  dump (jungle_sapling flags carry over).
- Dump recipes list only jungle_log→planks; other forms
  Wiki-sourced. Flammability 5/5, fuel 300, charcoal, bass
  instrument: generic log class values, not jungle-dump-verified.
- Jungle temple/shipwreck/fallen-log generation claims §1.6
  flagged inline.

## Size estimate

Descriptor generalization + migrate oak/pale: **M shared**, pays
for all remaining log species (spruce/birch/acacia/cherry/dark
oak/mangrove + pale completion). Jungle family data on top: **S**
(12 states, 4 items, 4 tiles, 1 recipe group, zero behaviour
code). Clone fallback: S now, M+ later with three species to
migrate. Jungle leaves + small-tree growth: M shared with sapling
wave. Mega jungle + jungle biomes + cocoa/vine decoration: **L**
terrain/behavior, separate programme. Cocoa block itself: S–M
once support predicate verified.
