# pale_oak_wood — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json`/`items.json`/`recipes.json`, local dump), Minecraft Wiki
(Wood / Stripped Wood / Log / Pale Oak), `docs/blocks/analysis/oak_log.md`
+ `spruce_planks.md` (templates), our code at HEAD `f2f4ad1`.
Headline: pale_oak_wood is mechanically oak_wood with a different bark
texture and map colours — but it is the **first non-oak log-family block**
to reach the programme, and every piece of log machinery we have is
hardcoded `oak_*`. The block itself is trivial data; the decision it
forces (generalize the log family by species, or clone oak a second
time) is the real work. It also arrives in BLOCK-LIST order **before**
pale_oak_log / pale_oak_planks / stripped_pale_oak_wood, so on its own
it is unobtainable in survival: its recipe consumes pale_oak_log, its
stripped form is a different block, and its planks output does not
exist yet.

**Newer-block caution:** pale oak was added in Java 1.21.4 (The Garden
Awakens, pale garden biome). The live Wiki already documents a later
species (poplar, post-26.1) in the same tables, which shifts variant
ordering in infoboxes — values below are anchored to the local 26.1
dump wherever the dump carries them, and Wiki-only values are flagged
in §6. Do not re-derive numbers from the live Wiki tables without
checking which column is pale oak.

## 1. Minecraft spec

### 1.1 The block itself (26.1 dump-verified unless noted)

| Property | Value |
|---|---|
| States | **3**: `axis ∈ {x, y, z}`, default `axis=y` (block id 20, states 22–24 in 26.1) |
| Model | bark texture (`pale_oak_log.png`) on **all six faces** — no end-grain caps; axis only rotates bark grain direction |
| Hardness | 2.0 |
| Blast resistance | 2.0 |
| Tool | axe (`mineable/axe`); **no correct-tool requirement** — drops itself by hand or anything |
| Break time | hand 60 ticks (3.0 s); wooden axe 30; stone 15; copper 12; iron 10; diamond 8; netherite 7; gold 5 (`ceil(2.0 × 30 / speed)`, same table as oak_log §1.3) |
| Drops | 1× pale_oak_wood item (stack 64, item id 177 in 26.1), any axis; Silk Touch/Fortune no effect; explosion drop decay 1/power in JE |
| Opacity / light | opaque, filterLight 15, emission 0; suffocates, valid mob-spawn surface, redstone conductor like any opaque cube |
| Collision/selection | full cube, all axes |
| Flammability | **ignite odds 5, burn odds 5** (logs are 5/5, not planks' 5/20; Wiki fire table, same as oak_log §1.5); in `logs_that_burn` tag (Wiki tag table). JE quirk inherited from logs: does not catch fire directly from lava. ⚠ pale-specific odds not in dump — §6 |
| Fuel (item) | **300 ticks** (15 s = 1.5 smelts); smelting → 1 charcoal (Wiki generic log/wood rules; ⚠ §6) |
| Map colour | ⚠ **axis-dependent, values inferred — see §1.3** |
| Sound group | wood (⚠ generic, §6) |
| Note block instrument | bass (⚠ generic, §6) |
| Friction | 0.6 (default) |
| Piston | push reaction NORMAL |
| Tags | block+item: `pale_oak_logs`, `logs`, `logs_that_burn`; block also `mineable/axe` (Wiki tag table) |
| Renewable | yes, via pale oak trees (pale garden; 2×2 saplings only, like dark oak) |
| Worldgen | **wood itself does not generate** — trees/camps generate pale_oak_log; wood is crafted/stripped only |

### 1.2 Family and conversions

Same 4-block × 3-axis family shape as oak (oak_log §1.1), all
hardness/blast 2.0/2.0, axe, filterLight 15, stack 64 (dump-verified
for all four):

| Block | 26.1 block/state ids | Difference |
|---|---|---|
| `pale_oak_log` | 56 / 157–159 | bark sides, end-grain caps; tree trunk |
| `stripped_pale_oak_log` | 67 / 189–191 | axe-strip a placed log, axis kept, 1 durability, irreversible |
| **`pale_oak_wood`** | **20 / 22–24** | **bark all faces (this report)** |
| `stripped_pale_oak_wood` | 86 / 246–248 | stripped grain all faces; axe-strip pale_oak_wood, or craft 4 stripped logs → 3 |

Conversions (dump `recipes.json` verified where marked ✓):

- **4 pale_oak_log in 2×2 → 3 pale_oak_wood** ✓ (shaped; exact 2×2,
  a 3×3 grid also accepts it in the corner — shaped recipe, not
  shapeless count).
- 4 stripped_pale_oak_log 2×2 → 3 stripped_pale_oak_wood ✓.
- Axe-use on placed pale_oak_wood → stripped_pale_oak_wood, same axis,
  1 durability, use beats placement (oak_log §1.4 rules).
- 1 pale_oak_wood → **4 pale_oak_planks**, shapeless. ⚠ Dump only
  lists `pale_oak_log → 4 planks`; wood/stripped variants are
  Wiki-sourced (same dump limitation flagged in spruce_planks §1.2).
- Placement axis from clicked face, identical to oak_log §1.2
  (top/bottom→y, north/south→z, east/west→x); one item, axis decided
  at placement, breaking any axis drops the same item.
- Leaf-decay anchor: `#logs` membership means pale_oak_wood (any axis,
  stripped or not) anchors **any** species' leaves at distance 1 —
  species does not need to match.
- Tag-ingredient consumer: campfire/smoker recipes accept it via
  `#logs` (dump expands these per-species; pale_oak_wood appears as a
  campfire/smoker ingredient ✓). Creaking heart recipe uses
  pale_oak_**log**, not wood — do not wire wood into it.

### 1.3 Map colours (the one genuinely uncertain number)

Rotated-pillar map colour is a function of axis: `axis=y` shows the
log's top/inner colour, `axis=x/z` the bark colour — and wood inherits
the log's function despite showing bark on every face (our oak code
already encodes this: oak wood y=13 WOOD, x/z=34 PODZOL).

For pale oak the Wiki infobox value lists (now including post-26.1
poplar) and secondary sources disagree in presentation: one source
lists pale_oak_wood under **14 QUARTZ**, another under **11 STONE**.
Both are consistent with the axis rule if the pair is
**axis=y → 14 QUARTZ** (pale inner wood; matches stripped pale oak and
pale planks colour family) and **axis=x/z → 11 STONE** (grey bark).
That pair is this report's recommendation, but it is **inferred, not
dump-verified** — minecraft-data carries no map colours. Verify
against a Mojang data-generator report or an in-game map before this
block can earn `--`. What is certain: it is **not** oak's 13/34, and
copying the oak arm verbatim would be wrong. (Related trap already in
code: `apply_minecraft_props` planks arm has no pale_oak_planks case,
so pale planks would silently default to map colour 13 when added —
fix in the pale_oak_planks wave, expected 14.)

### 1.4 Pale-oak specifics vs oak

- Bark is grey/desaturated, planks near-white — texture-only
  difference; no tint (unlike leaves, log/wood tiles are pre-coloured
  in Faithful and vanilla).
- Source biome is pale garden (dark-oak-like 2×2 trunk, creaking
  hearts, pale hanging moss, resin) — all worldgen/entity work owned
  by pale_oak_log / biome reports, not this block. Wood needs none of
  it to exist, but survival obtainability needs the log.
- No other mechanical divergence from oak_wood found: same hardness,
  blast, tool, fuel, flammability class, tags modulo species tag.

## 2. ZaCraftntion today

- **Pale oak does not exist at all**: no registry row, item, tile, pack
  entry, recipe, or terrain source. `grep pale crates/` hits only the
  (missing) planks map-colour default noted in §1.3.
- The oak template it would clone is complete for the row and most
  behaviour, but **oak-hardcoded at every touchpoint**:
  - `zc-registry`: `oak_log_family_state`/`oak_log_family` helpers
    (family 0–3 × axis, ids 8, 125–135); `apply_minecraft_props`
    string-match arm `starts_with("zc:oak_log") | …` setting blast 2,
    map 13/34, sound Wood, ignite/burn 5/5, drop-by-prefix.
  - `zc-meshing::tile_for_face`: oak family arm — wood = bark tile all
    faces, log = end tile on axis-perpendicular faces. **No UV
    rotation** (oak_log report B4 still open): lying-log bark grain
    direction is wrong on axis-parallel faces; pale wood inherits
    this exactly.
  - `zc-sim::interaction::try_place`: axis-from-clicked-face rewrite,
    gated on `oak_log_family(place_id)`.
  - Viewer axe-strip: gated on `oak_log_family(hit)`, family 0/2 →
    family+1, 1 durability. (Strip lives in the viewer example, not
    zc-sim — composition-root debt, pre-existing.)
  - `zc-behavior::leaves`: decay anchor = `oak_log_family(state).is_some()`
    — a pale log/wood placed beside oak leaves would **not** anchor
    them today, violating the `#logs` rule.
  - `zc-items`: oak family items `fuel_block(…, 300)`; `LOGS` const =
    4 oak keys feeding the any-log→oak_planks recipe. **No oak_wood
    crafting recipe exists** (4 logs → 3 wood unimplemented even for
    oak), no furnace/smelting (fuel_ticks has no consumer), no fire
    engine (ignite/burn odds have no consumer).
- Recipe model constraint: `zc-items::Recipe` is count-based
  (`ingredients` + `any_of` groups, `needs_table` flag) with **no
  shape** — it cannot distinguish 2×2-shaped 4→3 wood from any other
  4-log consumption, and `craft_first` priority ordering is the only
  disambiguation. A pale (and oak) wood recipe added naively as
  `4× log → 3 wood` would also fire from a 2×2 inventory grid —
  which is actually correct for this recipe (2×2 fits inventory
  crafting in MC) — but would compete with 1-log→4-planks in
  `craft_first` order. Shape fidelity (rejecting e.g. a 1×4 line)
  needs a grid UI / shaped-recipe engine that does not exist.
- Textures: Faithful source tiles exist locally, unbundled, both
  resolutions: `pale_oak_log.png` (bark — the only tile this block
  needs), `pale_oak_log_top.png`, `stripped_pale_oak_log.png`,
  `stripped_pale_oak_log_top.png` under
  `~/workspace/faithful-ref/{f32,f64}/…/block/`. No
  `pale_oak_wood.png` exists upstream — vanilla/Faithful wood reuses
  the log bark texture on all faces, same as oak.
- Atlas headroom is nearly gone: `BUILTIN_TILE_COUNT = 57` of 64
  (u64 tint mask cap), 56 tile files per pack. The full pale log
  family needs 4 tiles (bark, end, stripped side, stripped end) →
  61/64, leaving 3. **Atlas growth must land before the next wood
  species after pale**, not during it.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Species existence | 3 axis states + item + bark tile | nothing pale anywhere | **High** for this block; trivial data once allocated |
| 2 | Survival source chain | pale log (pale garden) → craft wood | no pale log/planks/stripped-wood, no pale terrain | **High** — row alone is creative-only; BLOCK-LIST order puts wood before its ingredients |
| 3 | Log-family generalization | 10+ species × 4 variants × 3 axes, data-driven | oak hardcoded in registry/meshing/sim/viewer/leaves/items | **High architectural** — pale is the cheapest point to generalize (§4.1) |
| 4 | Crafting 4 logs → 3 wood | shaped 2×2 | no wood recipe even for oak; recipe model has no shape | Medium, shared |
| 5 | Axe-strip wood → stripped wood | use-on-block, axis kept, 1 durability | works for oak only; stripped pale wood absent | Medium — falls out of §4.1 + family states |
| 6 | Leaf anchor `#logs` | any log/wood anchors any leaves | oak family only | Medium — silent wrongness once pale exists without fix |
| 7 | Map colour | 14 QUARTZ (y) / 11 STONE (x,z), inferred | no row; oak clone would give 13/34 | Low, but **verify before `--`** (§1.3) |
| 8 | Flammability 5/5, fuel 300, charcoal | yes | fields exist on oak arm; no fire/furnace engine | Medium, shared |
| 9 | UV rotation for lying axis | bark grain along axis | absent (oak B4) | Low–Medium, shared with all pillars |
| 10 | Atlas capacity | — | 57/64 tiles; pale family → 61/64 | **High scheduling** — growth blocks species #3 |
| 11 | Mining/drops/piston/spawn/conduction | table §1.1 | engines done, species-agnostic; needs only the row | Low — data entry |

## 4. Parity plan

### 4.1 Species strategy: generalize the log family now (decision needed)

Spruce_planks §4.1 recommended a species descriptor before cloning
planks; pale_oak_wood is where the same fork hits the **log** family,
with six hardcoded touchpoints instead of four. Recommendation,
unchanged in shape:

- One const descriptor per species in `zc-registry`: species key,
  map-colour pair (top/bark), flammability (5/5 overworld, 0/0 nether
  stems), fuel ticks (300 / 0), tile names (bark/end/stripped
  side/stripped end), log/leaves/planks keys.
- Replace `oak_log_family`/`oak_log_family_state` with a
  species-aware lookup `(species, variant, axis) ↔ BlockStateId`
  generated from the descriptor + an append-only id table. Oak ids
  8, 125–135 keep their meaning forever (saves/terrain); the table
  records them as oak's allocation, new species append.
- All six consumers switch to the generalized predicate:
  props arm (descriptor lookup, kills the `starts_with` string match
  and its pale-planks-default trap), meshing tile arm, sim placement
  axis rewrite, viewer strip (variant 0/2 → +1 within species),
  leaves anchor (`is_log_family(state)` — any species), items
  (`LOGS` any-of group generated per species for planks; `#logs`
  group for campfire/smoker later).
- Keys follow the oak precedent until state_props/save-v2:
  `zc:pale_oak_wood`, `zc:pale_oak_wood_axis_x`,
  `zc:pale_oak_wood_axis_z` (axis=y is the bare key).

Cheaper alternative: clone oak helpers as `pale_oak_log_family` etc.
Cost: every future species (spruce/birch/… logs are already queued in
BLOCK-LIST) clones six touchpoints again, and the leaves-anchor and
props-arm traps multiply. Recommend against; pale is the last cheap
exit, same argument as spruce planks.

### 4.2 Pale_oak_wood itself — S, data entry once ids are allocated

1. Registry: 3 states, `opaque_cube` hardness 2.0 axe; props blast
   2.0, map colour 14 (y) / 11 (x,z) pending §1.3 verification, sound
   Wood, ignite/burn 5/5, drop `zc:pale_oak_wood`,
   requires_correct_tool false, spawn_surface true, push NORMAL.
2. Item: `fuel_block("zc:pale_oak_wood", <axis=y state>, 300)`,
   stack 64.
3. Meshing/packs: 1 tile (bark), all faces, all axes; bundle Faithful
   `pale_oak_log.png` → `tiles/pale_oak_log_side.png` (name it for the
   log, since pale_oak_log reuses it) into faithful-32x and
   faithful-64x with pack.toml entries, License v4 hygiene as oak.
   No tint.
4. Recipes (when family items exist): `4× zc:pale_oak_log → 3×
   zc:pale_oak_wood`, `needs_table: false` (2×2 fits inventory grid),
   ordered in `RECIPES` so `craft_first` does not eat 4 logs into
   planks first — **and add the missing oak equivalent in the same
   change** or the asymmetry is a bug farm. Species-exact: mixed
   oak+pale logs must not craft either wood (count-based model
   already enforces this if ingredients are single-key).
   `1× pale_oak_wood → 4 pale_oak_planks` joins the pale any-of
   log group once pale planks exist; do **not** add pale keys to
   oak's `LOGS` group (would craft oak planks from pale wood).
5. Strip: no pale-specific code if §4.1 lands — viewer strip becomes
   species-generic; needs stripped_pale_oak_wood states to exist to
   be observable.

### 4.3 Allocation needs (claiming NO ids — main agent ledger assigns)

- This block: **3 block state ids, 1 item id, 1 tile id** (bark,
  shared with pale_oak_log sides).
- Full pale log family (log/stripped log/wood/stripped wood):
  12 state ids, 4 item ids, 4 tile ids total (bark, end, stripped
  side, stripped end). Pale planks/leaves/sapling are separate
  BLOCK-LIST entries/reports.
- Sequencing warning: BLOCK-LIST order is wood (44) → planks (45) →
  sapling → log (77) → stripped log → stripped wood. Implementing
  strictly in list order ships an unobtainable block for several
  waves. Recommend allocating the 12-state family together when
  pale_oak_log's wave arrives, or pulling log+stripped-wood forward
  with this block; owner's call (§6). `--` for pale_oak_wood
  arguably requires: obtainable (recipe from pale log), strippable,
  planks-convertible, correct map colours verified — i.e. family +
  §1.3 verification, not just the row.

### 4.4 Tests (exact assertions, when implemented)

- Row: all 3 axes hardness 2, blast 2, ignite/burn (5,5), tool axe,
  requires_correct_tool false, drop self; map colour y=14, x/z=11
  (update if §1.3 verification overturns).
- Descriptor parity: oak vs pale log-family rows differ **only** in
  key/map-colour pair/tile — the anti-clone-drift test.
- Placement: 6 clicked faces → axis y/y/z/z/x/x for pale wood item.
- Meshing: bark tile on all 6 faces for each axis (contrast
  pale_oak_log end caps once it exists).
- Strip: axe-use on axis=z pale wood → stripped pale wood axis=z,
  durability −1; non-axe → placement proceeds.
- Mining: hand 60 ticks drops 1; wooden axe 30; diamond axe 8.
- Recipe: 4 pale logs → 3 pale wood; 3 pale logs → no craft;
  2 oak + 2 pale logs → no wood of either species; 1 pale wood →
  4 pale planks (not oak); oak 4→3 wood recipe exists and is
  species-exact too.
- Leaves anchor: oak leaves beside pale_oak_wood (any axis) get
  distance 1 and do not decay; removing it starts decay.
- Texture: both packs resolve the bark tile, not `missing`.

## 5. Architecture blockers

- **B1 (decision, this block): log-family generalization vs second
  clone** (§4.1). Not an impossibility — a fork that gets ~10× more
  expensive per species. Pale is the cheapest point because only oak
  exists to migrate.
- **B2 (scheduling): atlas 57/64.** Pale family fits (61/64) with 3
  tiles to spare; the next log species (spruce log family = 4 tiles)
  does not. Atlas growth + tint-mask widening must be scheduled
  before that wave. This block alone (1 tile) is safe either way.
- **B3 (shared): shaped-recipe fidelity.** Count-based recipes
  approximate 2×2 wood crafting acceptably (correct grid size class,
  species-exact) but cannot reject non-2×2 arrangements once a grid
  UI exists. Accept approximation now, note as recipe-engine debt;
  do not block pale on a grid UI.
- **B4 (shared, pre-existing): fire engine, furnace/smelting, UV
  rotation, strip logic living in viewer.** Pale wood inherits all
  four; none is pale-specific. Data (odds/fuel) lands with the row so
  engines consume it when they arrive.
- **B5 (worldgen): no pale garden / pale oak trees.** Renewable
  source parity needs biome + 2×2 tree + creaking-heart decisions.
  Wood can ship creative/crafting-first if owner accepts source lag,
  with `--` criteria stating so explicitly (cf. spruce B3).
- Non-blockers checked: state-id space (u16, 174 used), save palette
  (key-based, axis in key per oak precedent), lighting/physics (full
  opaque cube all axes), behaviour (no pale-specific logic; anchor
  predicate is the only touch).

## 6. Open questions for owner

1. Generalize log family by species descriptor now (recommended,
   §4.1), or clone oak helpers for pale and refactor at spruce log?
2. Scope/sequencing: pale_oak_wood row+item+tile only in list order
   (unobtainable until pale_oak_log wave), or pull the full 12-state
   pale log family forward together so recipe/strip/planks chain is
   testable end-to-end?
3. Atlas growth timing: before pale family (61/64 after) or
   immediately after, before spruce log wave? (Recommend: schedule
   now, land before next species; pale itself does not need it.)
4. Pale garden worldgen timing vs crafting-first source lag — which
   makes pale survival-real first, and does `--` wait for it?

## Uncertainty flags

- **Map colours 14 QUARTZ (axis=y) / 11 STONE (axis=x/z) are
  inferred** from the axis rule + conflicting secondary sources
  (§1.3); not in the 26.1 dump. Verify via Mojang data generator or
  in-game map before `--`. Live Wiki tables now include post-26.1
  poplar — column order is a misread trap.
- Flammability 5/5, JE lava-ignition quirk, fuel 300, charcoal
  smelting, sound group wood, instrument bass: generic log/wood
  rules from Wiki + `logs_that_burn` tag membership; none is
  pale-specifically dump-verified (dump carries none of these
  fields). Low risk — no species exception known among overworld
  logs — but flagged per newer-block caution.
- Planks conversion from wood/stripped forms: Wiki-sourced; dump
  lists only pale_oak_log → 4 pale_oak_planks (known dump
  limitation, same as spruce).
- "Wood does not generate naturally" is Wiki/worldgen knowledge, not
  dump-verifiable; abandoned-camp structure contents not checked
  block-by-block here.
- Explosion drop decay, fire-spread exact mechanics: belong to
  fire/explosion reports, not re-derived here.

## Size estimate

Pale_oak_wood itself: **S** (3 states + 1 item + 1 tile, zero
behaviour code). Log-family generalization (§4.1): **M shared**,
pays for every remaining species and fixes the leaves-anchor trap.
Full pale family + recipes: **S–M** on top once descriptor lands.
Atlas growth: separate shared item, due before species #3.
