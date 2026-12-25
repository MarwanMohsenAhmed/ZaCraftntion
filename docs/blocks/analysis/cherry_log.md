# cherry_log — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json`, local dump), Minecraft Wiki (Log / Stripped Log / Wood /
map-colour table), `docs/blocks/analysis/spruce_log.md` (family
template + species-descriptor design §4.1, not re-derived here),
`cherry_planks.md` + `cherry_sapling.md` (siblings), our code at HEAD
`16fbf43` (registry 205 states, atlas 77/256 tiles). Headline:
cherry_log is mechanically the oak/spruce log family — 12 states,
hardness/blast 2.0/2.0, axe, strip, 1→4 planks — with three
cherry-only traps: (1) the map-colour pair is **36 TERRACOTTA_WHITE
(top) / 43 TERRACOTTA_GRAY (bark)**, neither of them pink despite the
pale-pink planks and leaves; (2) cherry has its **own sound type**
(`CHERRY_WOOD`), which our `SoundGroup` cannot express yet (bamboo
already forced this precedent with `BambooWood`); (3) the cherry tree
is the only **branching** trunk in the log set — horizontal branch
logs (axis x/z) are load-bearing structure, so axis placement,
lying-log bark UV rotation, and the leaf-decay anchor all matter for
the grown tree itself, not just for player building. Cherry planks
(wave 5) and cherry sapling (wave 8) already exist stranded: planks
have no log to craft from, the sapling stage-advances and stalls.
This family is the missing middle of that loop; cherry_leaves
(BLOCK-LIST line 113) and the branching placer close it.

## 1. Minecraft spec

### 1.1 The block and its family (26.1 dump-verified)

`minecraft:cherry_log`, rotated pillar, **3 states** `axis ∈ {x,y,z}`,
default `axis=y` (block id 54, states 151–153). End-grain caps on the
faces perpendicular to axis, dark bark on the other four — the bark
is near-black with a purple tint, the end grain pale pink; that
contrast is the species' whole visual identity. Family, same shape as
oak/spruce (spruce_log §1.1), all hardness **2.0**, blast **2.0**,
`mineable/axe`, no correct-tool requirement (drops itself by hand),
filterLight 15, emission 0, full cube, stack 64:

| Block | 26.1 block/state ids | Difference |
|---|---|---|
| `cherry_log` | 54 / 151–153 | bark sides, end caps; tree trunk + branches |
| `stripped_cherry_log` | 65 / 183–185 | axe-strip a placed log, axis kept, 1 durability, irreversible |
| `cherry_wood` | 76 / 216–218 | bark on all six faces; craft 4 logs 2×2 → 3 |
| `stripped_cherry_wood` | 84 / 240–242 | stripped grain all faces; axe-strip cherry_wood, or 4 stripped logs → 3 |

Break times identical to oak/spruce (hand 60 ticks, wooden axe 30,
stone 15, copper 12, iron 10, diamond 8, netherite 7, gold 5).
Silk/Fortune no effect. Explosion drop decay 1/power (JE). Placement
axis from clicked face (top/bottom→y, north/south→z, east/west→x),
one item per variant, breaking any axis drops that variant's item.
Axe-use strips same-axis, use beats placement, sneaking does not
prevent it (oak_log §1.4).

### 1.2 Map colours — the pink trap (Wiki-verified)

Rotated-pillar rule (spruce_log §1.2): `axis=y` shows the top/inner
colour, `axis=x/z` the bark colour; stripped forms show the inner
colour on all axes; wood inherits the log's axis function despite
bark on every face. For cherry:

- **Inner/top: 36 TERRACOTTA_WHITE** — log axis=y, stripped log,
  wood axis=y, stripped wood (all axes). Map-colour table lists
  "Cherry (Planks, Log (vertical), Stripped Log, Wood, Stripped
  Wood, …)" under 36; cherry_planks §1 already verified this two
  ways. Coincides with cherry_planks 36.
- **Bark: 43 TERRACOTTA_GRAY** — log axis=x/z, wood axis=x/z. The
  Log infobox species sequence ends "…36 TERRACOTTA_WHITE /
  43 TERRACOTTA_GRAY" for cherry, and the Wood infobox carries 43
  in the cherry position. ⚠ The map-colour table's unqualified
  "Wood" under 36 conflicts at face value; reading it as the
  vertical case (parallel to "Log (vertical)") reconciles both
  surfaces, but verify against a Mojang data-generator pull before
  `--` if one happens (see Uncertainty).

Clone traps, all directions: oak arm gives 13/34, spruce 34/26,
pale 14/11 — all wrong. Guessing from the texture gives 20
COLOR_PINK (that is cherry **leaves and sapling** only) or 42
TERRACOTTA_PINK (nothing cherry). The pair (36, 43) must come from
species data — exactly what the spruce §4.1 descriptor's
`map_top`/`map_bark` fields exist for. Note the descriptor also
needs per-part colours beyond the log family: cherry planks/log 36
vs leaves/sapling 20 (cherry_planks §4.1), so one species-level
colour is insufficient; the log pair and the foliage colour are
separate fields.

### 1.3 Sound, fire, fuel, crafting, tags

- **Sound type `CHERRY_WOOD`** — cherry log/wood/planks family uses
  a dedicated sound set (added with the species in 1.20), distinct
  from generic wood. ⚠ Wiki-generic; dump carries no sound field.
  Our `SoundGroup` has `Wood` and `BambooWood` but no cherry
  variant, and cherry_planks currently rides the generic planks arm
  (Wood) — so this is a family-wide gap, not log-only. Descriptor
  needs a per-species sound field; adding `SoundGroup::CherryWood`
  follows the bamboo precedent. (Cherry sapling likewise has
  `CHERRY_SAPLING` sound and COLOR_PINK map colour — wave 8 shipped
  it with generic Grass/7; flagged in cherry_sapling §1, fix with
  the same pass.)
- Flammability **ignite 5 / burn 5** (log class, not planks 5/20);
  `logs_that_burn` member; JE quirk: no direct lava ignition.
  ⚠ Wiki-generic, no cherry exception known.
- Fuel **300 ticks** per item, all four variants; smelting any
  variant → 1 charcoal. ⚠ Wiki-generic log rules.
- Crafting: **1 cherry log/wood/stripped/stripped-wood → 4
  cherry_planks** shapeless (⚠ dump `recipes.json` limitation as
  spruce §1.3 — verify which variants it lists); **4 cherry_log
  2×2 → 3 cherry_wood**; **4 stripped_cherry_log → 3
  stripped_cherry_wood** (shaped 2×2). Recipe group must be
  species-exact: the current `LOGS` group feeds `zc:oak_planks`
  (birch_log §2 trap) — cherry keys must never enter it; they need
  their own `CHERRY_LOGS` group → cherry_planks.
- Tags: `cherry_logs`, `logs`, `logs_that_burn`, `mineable/axe`.
  `#logs` consumers: campfire/smoker ingredients; leaf-decay anchor
  for **any** species' leaves — for cherry this includes its own
  branch logs anchoring its own canopy (§1.4).
- Note-block instrument bass, friction 0.6, push NORMAL, opaque
  redstone conductor, suffocates, mob-spawn surface. ⚠ Wiki-generic.

### 1.4 Generation and sapling growth (output side)

Full tree spec in `cherry_sapling.md`, not re-derived; the parts
that make this block non-trivial:

- **Branching trunk**: short main trunk (~4–6 logs `[verify]`) forks
  into **1–3 branches**; each branch runs **horizontally** (logs
  axis x/z) then bends up, ending in its own canopy (radius ~4
  `[verify]`, leaves hanging 1–2 deep below branch-end edges).
  Cherry is the only overworld log whose *grown* form routinely
  contains lying logs — mega spruce/jungle branch logs are the only
  parallel. Consequences: the placer must write axis-correct branch
  states (not just axis=y columns), clearance checks must cover
  branch paths, and lying-log bark UV rotation (oak B4, still open)
  is visible on every natural cherry tree, not just player builds.
- **Bee nest**: cherry is in the sapling bee-nest set with oak and
  birch — grown within 2 blocks of flowers → **5%** chance of a bee
  nest attached to the trunk side `[verify: exact side/height rule
  on a branching trunk]`. No bees/nests/flowers exist yet; recorded
  so the growth wave does not silently drop it.
- **Pink petals are NOT a growth output** — petal patches are
  cherry-grove worldgen decoration (separate block). A grown cherry
  tree spawns no petals (cherry_sapling §1, corrected
  misremembering; do not re-add).
- Natural: cherry grove biome only (rare, mountainous), trees +
  pink petal patches + bee nests on some trunks. No village/structure
  use of cherry logs in vanilla generation `[verify]`. Wood/stripped
  variants never generate; crafted/stripped only.
- Cherry leaves are **fixed pink, no biome tint** (pre-coloured
  texture, animated falling-petal `.mcmeta`); the log tiles are
  likewise untinted. Nothing cherry enters the tint mask.

## 2. ZaCraftntion today

- **No cherry log family at all**: no registry row, item, tile, pack
  entry, or recipe. What exists around it: `cherry_planks` (state
  177, map 36, fuel 300, in `PLANKS` group, tile 60),
  `cherry_sapling` (196/200, Cross, support/pop, fuel 100, tile 72 —
  but growth stops at stage 1: `zc-behavior/src/sapling.rs` oak-only
  tree, non-oak stage-1 returns forever; also generic Grass sound /
  map 7 instead of CHERRY_SAPLING / COLOR_PINK 20, §1.3).
- **Log machinery is oak-hardcoded plus the pale clone** — the six
  touchpoints inventoried in spruce_log §2 (registry helpers
  `oak_log_family`/`pale_oak_wood_state`, two props arms, meshing
  arms, two sim placement arms, viewer axe-strip gated on oak,
  leaves anchor `oak_log_family(state).is_some()`), unchanged at
  HEAD `16fbf43`. Cherry cloned the same way is copy #4 (oak, pale,
  spruce/birch/jungle queued ahead in BLOCK-LIST lines 71–74,
  cherry at 75). The spruce §4.1 descriptor design already absorbs
  cherry as one data row (`map_top 36, map_bark 43`) plus one field
  it does not yet have: per-species **sound** (§1.3). Add
  `sound: SoundGroup` to the descriptor row and a
  `SoundGroup::CherryWood` variant; oak/spruce/birch/… = Wood,
  bamboo already proves the enum grows per-species.
- **Live anchor bug applies**: pale_oak_wood beside oak leaves does
  not anchor them today (`zc-behavior/src/leaves.rs:28`); a cherry
  trunk cloned without the descriptor `is_log` fix would not anchor
  oak leaves, and cherry leaves (when they land) would decay off
  their own branch logs — for cherry the branch logs *are* the
  canopy support, so this is the species where the bug is most
  visible.
- **Recipes**: `LOGS` group (4 oak keys) → oak_planks only; no
  cherry-planks-from-log recipe (no log), no 4→3 wood recipe for
  any species, recipe priority collision (planks vs wood under
  one-key `craft_first`) exactly as spruce §2. No furnace (fuel/
  charcoal consumerless), no fire engine (5/5 consumerless).
- **Terrain/growth**: 5 biomes, oak trees only, no cherry grove, no
  branching placer (terrain `features.rs` oak blob + behavior
  oak-only growth, not shared code), no bee nests/flowers/pink
  petals. Sapling loop cannot close until leaves + branching
  placer land (cherry_sapling plan).
- **Textures**: Faithful source present unbundled both resolutions:
  `cherry_log.png` (bark), `cherry_log_top.png` (end),
  `stripped_cherry_log.png`, `stripped_cherry_log_top.png`,
  `cherry_leaves.png` (+`.mcmeta`) under
  `~/workspace/faithful-ref/{f32,f64}/…/block/`. Wood reuses bark
  tile, stripped wood reuses stripped side — 4 tiles for the
  family. Atlas 77/256 — capacity not a constraint. No tint.
- Engines that already consume the row correctly once it exists:
  mining/loot (hardness/axe/self-drop), blast/piston/spawn/
  conduction/suffocation, save palette (key-based), lighting
  (opacity 15), creative inventory (axis-state exclusion must come
  from the descriptor, not another hardcoded list — spruce §4.1
  step 8).

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Species existence | 12 states + 4 items + 4 tiles | nothing cherry-log anywhere | **High** for this block; trivial data once allocated |
| 2 | Log-family generalization | 10+ species × 12, data-driven | oak helpers + pale clone, 6 touchpoints | **High architectural** — cherry is clone #4; spruce §4.1 |
| 3 | Map colours | top 36 / bark 43 (§1.2) | no row; every existing arm wrong; pink guesses wrong | Low, but the field clones get wrong |
| 4 | Sound type | `CHERRY_WOOD` family-wide | no `SoundGroup` variant; planks/sapling generic too | Low–Medium; descriptor needs sound field |
| 5 | Recipes | any-of-4 → 4 cherry_planks; 4→3 wood; 4 stripped→3 | planks stranded, no log recipe; wood missing all species; `LOGS`→oak trap | Medium; priority collision spruce §2 |
| 6 | Axe-strip | log→stripped, wood→stripped wood, axis kept | oak only, viewer-side | Medium — falls out of descriptor |
| 7 | Leaf anchor `#logs` | any log anchors any leaves, incl. own branches | oak only; pale broken live | Medium — worst on cherry (branch-supported canopy) |
| 8 | Sapling growth output | branching tree, axis x/z branches, bee nest 5% near flowers | sapling stalls stage 1; no cherry_leaves; no branching placer | **High** for survival loop; leaves+placer wave |
| 9 | Cherry grove worldgen | rare biome, trees + petal patches + nests | oak-only, 5 biomes | High for renewable source; separate terrain work |
| 10 | Flammability 5/5, fuel 300, charcoal | yes | fields exist via props; no fire/furnace engine | Medium, shared |
| 11 | UV rotation, lying bark grain | grain along axis | absent (oak B4) | Low–Medium; visible on every grown cherry tree |
| 12 | Mining/drops/piston/spawn | §1.1 | engines done, species-agnostic | Low — data entry |

## 4. Parity plan

### 4.1 Descriptor row, not clone #4

Adopt spruce_log §4.1 wholesale (descriptor table, generic
`log_family`/`log_family_state`/`is_log`/`stripped_form`, oak+pale
migration, meshing `LOG_TILES`, one sim arm, viewer strip via
`stripped_form`, leaves anchor via `is_log`, per-species recipe
groups, creative exclusion derived). Cherry-specific deltas to that
design:

1. Descriptor row: name `cherry`, keys slash-form
   (`zc:cherry_log`, `zc:cherry_log/axis_x`, … likewise stripped/
   wood/stripped-wood), `map_top 36`, `map_bark 43`, ignite/burn
   5/5, fuel 300, planks key `zc:cherry_planks`, complete.
2. **Add `sound: SoundGroup` to the descriptor** and
   `SoundGroup::CherryWood` to the enum (bamboo precedent);
   props arm reads sound from the row instead of hardcoding Wood.
   Same pass: cherry_planks props → CherryWood, cherry_sapling →
   its own sound/map fix if a `CherrySapling` variant is added
   (or record as deferred with the sapling row — owner call §6).
   No audio engine consumes sound groups yet; this is data parity
   so the engine lands on correct rows.
3. Per-part map colours: descriptor log pair (36/43) is separate
   from foliage colour 20 (leaves/sapling) — if the descriptor
   grows leaves/sapling fields later (cherry_planks §4.1 species
   descriptor), `foliage_map: 20` is its own field, never derived
   from `map_top`.

If the descriptor is rejected, fallback is a fourth props arm with
map pair (36, 43) + CherryWood sound — flagged as debt, not
recommended (spruce/birch/jungle analyses all say the same; cherry
adds the sound field as further proof the table needs to exist).

### 4.2 Cherry family itself — S, data entry once ids allocated

1. Registry: 12 states `opaque_cube(…, 2.0, Axe)`, keys per §4.1.
   Props from descriptor: blast 2, map 36/43, CherryWood, 5/5,
   drop per variant, requires_correct_tool false, spawn_surface
   true, push NORMAL.
2. Items: 4 × `fuel_block(key, axis_y_state, 300)`, stack 64.
3. Meshing/packs: 4 tiles (bark `cherry_log.png`, end
   `cherry_log_top.png`, stripped side, stripped end) into
   faithful-32x + faithful-64x, pack.toml entries, License v4
   hygiene as oak; tile names `cherry_log_side/end`,
   `stripped_cherry_log_side/end`. No tint, no `.mcmeta` (log tiles
   static; leaves animation is the leaves wave).
4. Recipes: `any_of CHERRY_LOGS ×1 → 4 cherry_planks` (species-
   exact group, never the oak `LOGS`); `4× cherry_log → 3
   cherry_wood`; `4× stripped_cherry_log → 3
   stripped_cherry_wood`; `needs_table: false`. Order per spruce
   §6 Q2 (recommend planks-first, wood documented as blocked on
   recipe chooser/grid for one-key reachability). Add missing
   wood recipes for earlier species in the same change if not
   already landed by then.
5. Strip/placement/anchor: no cherry code under descriptor.
6. Growth + terrain: **not** this block's row. `--` scope decision
   (§6): branching placer + cherry_leaves (28 states, fixed pink,
   animated) + bee-nest rule in the leaves/growth wave per
   cherry_sapling plan; cherry grove biome + petal patches
   separately. Recommend family+recipes+strip+anchor ship now;
   sapling loop closes with leaves.

### 4.3 Allocation needs (claiming NO ids — main agent ledger assigns)

- This family: **12 block state ids, 4 item ids, 4 tile ids**.
  Registry 205 → 217, tiles 77 → 81/256. No capacity issue.
  (Counts at HEAD `16fbf43`; spruce/birch/jungle/acacia families
  ahead in BLOCK-LIST will move the base — allocation is the
  ledger's, these are sizes only.)
- BLOCK-LIST order: cherry_log (75) → stripped_cherry_log (86) →
  cherry_wood (97) → stripped_cherry_wood (105) → cherry_leaves
  (113): interleaved with other species. Recommend allocating the
  12-state family together in the cherry_log wave (descriptor row
  all-or-nothing), marking stripped/wood entries with it — same
  call as spruce §4.3.
- `--` criteria proposal: 12 states + items + tiles + placement
  axis + strip both conversions + planks/wood recipes + map pair
  36/43 + CherryWood sound data + leaf anchor. Branching growth/
  grove/fire/furnace/UV-rotation are recorded shared deferrals,
  not silent gaps — owner confirms (§6).

### 4.4 Tests (exact assertions, when implemented)

- Rows: all 12 cherry states hardness 2, blast 2, ignite/burn
  (5,5), axe, requires_correct_tool false, drop = own variant,
  sound CherryWood; map colours: log y=36, log x/z=43, stripped
  log all 36, wood y=36, wood x/z=43, stripped wood all 36.
  Explicit anti-pink assert: no cherry log state has map 20 or 42.
- Anti-clone-drift: cherry descriptor row differs from oak/spruce
  only in name/keys/states/map pair/sound/planks key.
- Placement: 6 clicked faces → axis y/y/z/z/x/x per variant.
- Meshing: axis=x log East/West = end tile, other 4 = bark;
  wood all bark; stripped wood all stripped-side; axis=z stripped
  log North/South = stripped end; no cherry tile in tint mask.
- Strip: axe on axis=z cherry log → stripped axis=z, durability
  −1; cherry_wood → stripped wood same axis; stripped → no-op.
- Mining: hand 60 ticks drops 1; wooden axe 30; diamond axe 8.
- Recipes: each of 4 cherry variants → 4 cherry_planks (not oak);
  4 cherry logs → 3 cherry_wood; 2 cherry + 2 oak logs → no wood
  of either; cherry log never crafts oak planks (group-trap
  regression).
- Leaves anchor: oak leaves beside cherry_log (any axis/variant,
  incl. lying branch axis) get distance 1, do not decay; removing
  it starts decay.
- Texture: both packs resolve all 4 tiles, not `missing`.

## 5. Architecture blockers

- **B1 (decision): descriptor now vs clone #4** (spruce §4.1/§5 B1).
  Cherry adds a sound field to the required table shape; every
  species cloned before the refactor widens the migration.
- **B2 (shared): recipe shape + chooser** — planks/wood priority
  collision under one-key crafting (spruce §5 B2). Accept +
  document; do not block the family.
- **B3 (survival loop): cherry_leaves + branching placer.** Log
  alone does not close the loop: sapling stalls, canopy block
  absent, branching trunk unrepresentable in current placers,
  bee-nest rule unbuilt. Sequenced in cherry_sapling.md; leaves
  wave is the unlock. Branch logs must be written axis-correct by
  the placer and anchor the canopy via `is_log`.
- **B4 (worldgen): no cherry grove.** Renewable natural source
  needs biome + trees + petal patches. Separate terrain
  programme; family ships crafting/creative-first with `--`
  criteria stating so.
- **B5 (shared, pre-existing): fire engine, furnace/charcoal, UV
  rotation, strip in viewer, sound-group consumer.** Cherry
  inherits all; data (odds/fuel/sound) lands with the row so
  engines consume correct values when they arrive. UV rotation is
  more visible here than any other species (grown branches).
- Non-blockers checked: state-id space (205/65536), atlas (77/256),
  save palette (explicit keys), lighting/physics (full opaque
  cube), tint (cherry untinted everywhere), items tag groups
  (summed any_of landed).

## 6. Open questions for owner

1. Descriptor generalization (spruce §4.1, recommended) with the
   cherry sound field added — or clone a fourth time? Note spruce,
   birch, and jungle analyses all recommended the descriptor;
   whichever species lands first should pay it.
2. `SoundGroup::CherryWood` now (data parity, bamboo precedent)
   plus cherry_planks sound fix in the same pass — and cherry
   sapling sound/map (CHERRY_SAPLING / 20) with it, or deferred?
3. `--` scope: family+recipes+strip+anchor+sound now, branching
   growth/grove/fire/furnace/UV as recorded deferrals — or hold
   `--` until the sapling loop closes with cherry_leaves?
4. Allocate all 12 states in the cherry_log wave (recommended)
   despite BLOCK-LIST interleaving, marking stripped/wood with it?
5. Bee-nest-on-growth (5% near flowers) in the cherry growth wave,
   or deferred until bees exist as entities? (Nest block without
   bees is placeable decoration; rule recorded either way.)

## Uncertainty flags

- Map pair **36 TERRACOTTA_WHITE (top) / 43 TERRACOTTA_GRAY
  (bark)** is Wiki-sourced (Log + Wood infobox species sequences,
  map-colour table cherry entry); minecraft-data carries no map
  colours. The table's unqualified "Wood" under 36 vs Wood
  infobox 43 is reconciled as vertical/horizontal (§1.2) but
  flagged: verify wood axis=x/z = 43 against Mojang data before
  `--` if a data-generator pull happens.
- `CHERRY_WOOD` / `CHERRY_SAPLING` sound types, flammability 5/5,
  JE lava quirk, fuel 300, charcoal, instrument bass: Wiki-generic
  or species-page rules; dump carries none of these fields. Low
  risk, flagged per programme convention.
- Planks from wood/stripped variants: Wiki-sourced; dump recipe
  listing limitation as spruce §1.3.
- Branch count/height/canopy distributions, bee-nest exact
  placement rule on a branching trunk, cherry logs in structures:
  `[verify]` in cherry_sapling.md, not re-derived here.
- Pink petals not a growth output and bee-nest set membership
  (oak/birch/cherry) are stated in cherry_sapling.md from Wiki;
  carried here as-is.

## Size estimate

Cherry family itself: **S** (12 states + 4 items + 4 tiles +
3 recipes + 1 SoundGroup variant, zero behaviour code under
descriptor). Descriptor + oak/pale migration: **M shared**
(spruce §4.1), pays for every remaining species and fixes the live
leaves-anchor bug. Branching growth/leaves/grove: separate waves
per cherry_sapling.md.
