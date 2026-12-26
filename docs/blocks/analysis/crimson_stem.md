# crimson_stem — deep analysis and parity plan

Sources: minecraft-data Java 26.1 + 1.21.11 `blocks.json`/`items.json`
(structured values, identical for this family in both), Minecraft Wiki
`Log`/`Stripped Log`/`Planks` (semantics, map colours), Faithful clones
`~/workspace/faithful-ref/f32|f64`, ZaCraftntion code as of analysis
(registry 885 states, tiles to 423+; concurrent waves may shift counts —
no ids claimed here, counts only).

## 1. Minecraft spec (exact)

### 1.1 Identity and states

`minecraft:crimson_stem`, the Nether "log" of huge crimson fungi.
Dump-verified both versions: 26.1 block 871, states 20962–20964,
default `axis=y` (20963); 1.21.11 block 869, states 20760–20762.
**3 states**: `axis ∈ {x, y, z}` — a rotated pillar exactly like oak_log:
end-grain caps on the two faces perpendicular to `axis`, bark on the
other four. Hardness **2.0**, blast **2.0**, `mineable/axe`, opacity 15
(filterLight 15), emission 0, full-cube collision/selection, stack 64,
drops itself with any tool including bare hand (no harvest gate, no
Fortune/Silk effect). Item id 145 both versions.

Family (same row, separate blocks, each `axis` ×3 = 12 states total):

| Block | Difference |
|---|---|
| `crimson_stem` | bark sides, end-grain caps |
| `stripped_crimson_stem` | stripped grain sides + ring caps; axe-strip only |
| `crimson_hyphae` | bark on **all six** faces; crafted 4 stems 2×2 → 3 |
| `stripped_crimson_hyphae` | stripped grain all six; 4 stripped stems → 3, or axe-strip hyphae |

This is the log/wood family with renamed forms: stem = log,
hyphae = wood. Nothing else about the pillar mechanics differs.

### 1.2 The identity: it is fungus, not wood

Everything that makes crimson stem *not* an oak clone:

- **Non-flammable**: ignite odds 0, burn odds 0, all four forms (and
  crimson planks and every crimson wood product). Fire can sit on it;
  it never burns away and fire does not spread through it. JE: does not
  catch fire from lava (Bedrock does — do not clone).
- **Not furnace fuel**: 0 ticks, all forms and planks. Oak log is 300.
- **Not smeltable to charcoal.** No smelting recipe at all.
- **No crimson boat** (planks are in `#planks` but boat recipe excludes
  crimson/warped). Sticks/tools crafted from crimson planks *are* fuel —
  the exclusion is the material, not the products.
- Tags: `#crimson_stems` (all four forms) ⊂ `#logs` — so campfire
  (3× `#logs`), smoker, and leaf-decay anchoring accept stems — but
  **not** `#logs_that_burn`. That split is the whole design: log
  consumers yes, fire consumers no.
- Sound type is dedicated **`stem`** (not `wood`). Note-block
  instrument **bass** (same as logs). Map colour **53 CRIMSON_STEM**
  for stem, stripped stem, and crimson planks on every axis (no
  inner/bark split — both faces are 53); hyphae and stripped hyphae
  **54 CRIMSON_HYPHAE** `[verify id: sequence 52 nylium / 53 stem /
  54 hyphae / 55 warped nylium / 56 warped stem / 57 warped hyphae /
  58 warped wart; 53 and 56 Wiki-confirmed, 54 by sequence]`.
  Crimson nylium is 52 CRIMSON_NYLIUM, warped nylium 55 — note our
  landed rows say 28 and 58 respectively (§2, both wrong).
- Friction 0.6, push NORMAL, opaque redstone conductor, suffocates,
  spawn surface — ordinary opaque cube, same as oak.

### 1.3 Placement, mining, stripping

- Axis from clicked face, identical to logs: top/bottom → y,
  north/south → z, east/west → x. One item; breaking any axis drops it.
- Mining times = oak log table (hardness 2.0, axe-effective, no gate):
  hand 3.0 s, wooden axe 1.5, stone 0.75, copper 0.6, iron 0.5,
  golden 0.25, diamond 0.4, netherite 0.35.
- Axe use on placed stem → stripped stem, same axis, 1 durability,
  irreversible; hyphae → stripped hyphae likewise. Use beats placement
  (holding an axe against a stem strips, sneak does not prevent in JE).
- Explosion: blast 2.0, drop decay 1/power (TNT → 25%).

### 1.4 Crafting / economy

- 1 stem (any of the four forms) → **4 crimson planks** (2.0/3.0,
  axe, map 53, non-flammable, not fuel, in `#planks`).
- 4 crimson stems 2×2 → 3 crimson hyphae; 4 stripped stems → 3
  stripped hyphae. Exact-form only, mixed forms refuse.
- Campfire/soul campfire bottom row and smoker accept stems via
  `#logs`. Hanging sign recipe takes **stripped** crimson stem
  (6 stripped + 2 chains → 6); shelf takes 6 stripped stems.
  Standing sign: crimson planks + stick. No boat, no charcoal.
- Composter: not compostable. Villager/piglin: no special role.

### 1.5 Generation / renewable loop

Huge crimson fungi in crimson forest (Nether): stem trunk, nether
wart block canopy, shroomlight, weeping vines. Renewable: crimson
fungus on crimson nylium + bone meal (40% grow chance per use
`[verify]`), or bone meal on nylium spreads fungi/roots nearby.
Nylium reverts to netherrack under a full opaque block above it.
No overworld source; bastion loot does not include stems `[verify]`.

### 1.6 Textures (Faithful, verified both clones)

`crimson_stem.png` side is an **animated strip**: 32×160 (f32) /
64×320 (f64), 5 frames, `.mcmeta` interpolate, frametime 10.
`crimson_stem_top.png`, `stripped_crimson_stem.png`,
`stripped_crimson_stem_top.png`, `crimson_planks.png` are single-frame.
Hyphae reuses the (animated) stem side on all faces; stripped hyphae
reuses stripped side. Family total: 4 tiles (stem side, stem end,
stripped side, stripped end) + 1 planks tile.

## 2. ZaCraftntion today

- **Absent entirely**: `grep -rn crimson crates/` finds only
  `crimson_nylium` (state 880, landed concurrently) and warped wart /
  warped nylium siblings. No stem/stripped/hyphae/planks states, items,
  tiles, or recipes. BLOCK-LIST lines 890–893 unmarked.
- **The host machinery is ready and descriptor-driven** — this is the
  cheapest family left because oak already paid for it:
  - `WOOD_SPECIES` descriptor (`zc-registry/src/builtin.rs:790`):
    10 species × `states[form][axis]`, map_inner/bark/wood, sound,
    `in_logs_tag`, `planks_yield`. `log_family`, `log_family_state`,
    `is_log`, `stripped_form`, `log_map_color` all generic.
  - Placement axis-from-clicked-face generic in
    `zc-sim/src/interaction.rs:119` via `log_family`.
  - Meshing generic: `LOG_TILES[species]` `[end, side, stripped end,
    stripped side]` + end-face rule in `tile_for_face`
    (`zc-meshing/src/tiles.rs:915,1047`); wood form = side tile
    everywhere, exactly hyphae semantics.
  - Axe stripping generic via `stripped_form` — but viewer-side,
    Survival-only (`zc-render/examples/viewer.rs:627`); Creative
    axe-strip does nothing (known bug, shared).
  - Leaf anchor generic via `is_log` (`zc-behavior/src/leaves.rs:28`).
- **Three descriptor traps a naive "add species row" hits:**
  1. **Map colour form rule**: `log_map_color` returns `map_inner`
     for form 3 (stripped wood). Crimson needs per-form
     [53, 53, 54, 54] — stripped *hyphae* is hyphae-coloured, not
     stem-coloured. `map_inner=53, map_bark=53, map_wood=54` gets
     forms 0–2 right and form 3 wrong (53 vs 54). Needs a fourth
     field (`map_stripped_wood`) or a `[u8; 4]` per-form table.
     Bamboo's sentinel forms make the table safe to generalise.
  2. **Key parser**: `log_map_color_for_key` parses only `_log` /
     `_wood` suffixes; `zc:crimson_stem`, `zc:crimson_hyphae` (and
     stripped forms) fall through to `None`, so props-arm map colour
     would silently stay default. Extend the parser to
     `_stem`/`_hyphae` or, better, make the descriptor the authority
     by state id instead of key string.
  3. **Props arms are per-species key prefixes** and every existing
     arm sets `ignite_odds = 5; burn_odds = 5`. Cloning one makes
     crimson flammable — the identity inverted. The crimson arm must
     set blast 2.0, map 53/54, sound, and explicitly 0/0 fire.
     Same trap downstream: `fuel_block(..., 300)` item rows (must be
     plain `block_item`, fuel 0) and the generic
     `key.ends_with("_planks")` props arm (blast 3.0 correct, but it
     sets flammability 5/20 and map colour by match — crimson planks
     need 0/0 and 53, so the arm needs a crimson/warped exception
     before the generic rule, exactly like bamboo mosaic's).
- **Sound**: `SoundGroup` has no `Stem` variant (Wood, CherryWood,
  BambooWood exist). Add `Stem` or accept Wood as labelled deviation;
  no audio engine consumes it yet either way. No `instrument` field
  exists anywhere (bass unrecorded, shared).
- **Animated side tile**: atlas is single-frame; every animated
  Faithful strip so far (prismarine, magma, sea lantern, sculk) was
  cropped to frame 1. Crimson side must be cropped the same way or it
  corrupts the tile; animation itself is the shared shader-time gap.
  Note hyphae shows the animated tile on all six faces, so the frozen
  frame is more visible there than on a stem.
- **Sibling data bugs found while auditing** (landed concurrently,
  not this block but same wave should fix): `crimson_nylium` map
  28 → **52**, `warped_nylium` map 58 → **55** (58 is warped wart,
  whose row is correct). Both also generic Stone sound vs dedicated
  nylium type `[verify]`.
- **No survival source**: no Nether dimension, no crimson forest, no
  huge fungus, no crimson fungus item/block, no bone-meal use seam.
  `crimson_nylium` + `nether_wart_block` + `shroomlight` rows exist
  as the other huge-fungus parts, all creative-only today. Crimson
  planks absent, so even the 1→4 recipe can't resolve until planks
  land in the same wave. `PLANKS` tag group has 10 members; crimson
  (and warped) planks must join it when they land, or `#planks`
  recipes (table, sticks, slab) silently exclude Nether wood.
- UV rotation for lying stems: same gap as lying logs (bark grain
  vertical on top/bottom faces of axis x/z) — shared mesher gap,
  not stem-specific.

## 3. Gap table

| Property / behaviour | Minecraft | Ours | Severity |
|---|---|---|---|
| States | 4 forms × axis 3 = 12 | absent | High (but descriptor-ready) |
| Placement axis from clicked face | yes | generic, works once row exists | ✅ host |
| Axe strip stem/hyphae | yes, Creative too | generic `stripped_form`, viewer Survival-only | Medium (shared bug) |
| Hardness/blast 2.0/2.0, axe, no gate, self-drop | — | row data only | XS |
| **Non-flammable 0/0** | yes, identity | clone trap: every log arm sets 5/5 | **High if cloned** |
| **Not fuel, no charcoal** | yes, identity | clone trap: `fuel_block 300` rows | **High if cloned** |
| `#logs` yes / `#logs_that_burn` no | split tags | `in_logs_tag` one bool; no burn-tag consumer yet | Medium (field split when fire lands) |
| Map colour 53/53/54/54 per form | yes | descriptor form rule gives form 3 = 53; key parser misses `_stem` | Medium (descriptor fix) |
| Sound `stem`, instrument bass | dedicated | no `Stem` variant, no instrument field | Low (shared) |
| Crimson planks + 1→4, 4→3 hyphae recipes | yes | planks absent, recipes absent | High (same wave) |
| `PLANKS` tag membership | crimson in `#planks` | 10 members, no crimson | Medium |
| Planks props | 0/0 fire, map 53, fuel 0 | generic `_planks` arm = 5/20 fire | Medium (exception arm) |
| Faithful tiles | 4 + planks, side animated 5f | verified in clones, none in packs | Low (crop frame 1) |
| Huge fungus / forest / bone-meal loop | survival source | no Nether, no fungus, no use seam | High (creative-only) |
| Campfire/smoker/hanging-sign/shelf consumers | `#logs`, stripped stem | absent systems | Deferred |
| Nylium sibling map colours | 52 / 55 | landed 28 / 58 | XS fix in same wave |

## 4. Parity plan (dependency-ordered)

1. **Descriptor generalisation first** (zc-registry): per-form map
   colours `[u8; 4]` (or add `map_stripped_wood`), extend
   `log_map_color_for_key` to `_stem`/`_hyphae` or switch it to
   state-id lookup, add `SoundGroup::Stem`. Pin existing species'
   colours with tests before touching the table — 10 species × 12
   states must not move.
2. **Rows** (zc-registry + zc-meshing + packs): append 12 states
   (stem/stripped/hyphae/stripped-hyphae × x/y/z, y first per family
   convention), `opaque_cube(..., 2.0, Axe)`, props arm blast 2.0 /
   map per form / `Stem` sound / **ignite 0, burn 0** / drop = own
   form item. `WOOD_SPECIES` row: name `"crimson"`,
   `in_logs_tag: true`, `planks_yield: 4`. `LOG_TILES` grows to 11;
   copy 4 tiles into both packs, side cropped to frame 1 (record the
   animation deferral in the tile comment). Crimson planks state +
   tile + props exception (0/0, 53) in the same wave — stem without
   planks is a dead end. Fix nylium map colours 52/55 here.
3. **Items/recipes** (zc-items): 5 plain `block_item` rows, **fuel 0**
   (guard test: crimson items `fuel_ticks == 0` while oak log is
   300 — the negative is the identity, pin it). Recipes: any-form
   1 → 4 crimson planks (species-exact group like other species),
   4 stem → 3 hyphae, 4 stripped stem → 3 stripped hyphae. Add
   `zc:crimson_planks` to `PLANKS`. Item-row guard test must cover
   the new forms (the wave-13 missing-rows bug class).
4. **Verify generic hosts light up**: placement axis (6 faces ×
   forms), strip both form pairs same-axis, leaf anchor via
   `is_log`, meshing end-face per axis, hyphae side-tile everywhere.
   Acceptance tests, not eyeballs: flammability 0/0 on all 12 states
   + planks, fuel 0, map colours [53,53,54,54], mining ticks = oak
   table, recipe counts.
5. **Warped sibling** immediately after with the same descriptor row
   (map [56,56,57,57] `[verify 57]`, animated side strip, warped
   planks) — landing crimson alone leaves the descriptor's
   stem/hyphae parsing half-tested.
6. **Survival source** (later systems, named deferrals): Nether
   dimension + crimson forest + huge fungus placer (stem trunk /
   wart canopy / shroomlight / weeping vines), crimson fungus +
   bone-meal use seam for the renewable loop, fire engine honouring
   0/0 + `#logs_that_burn` exclusion, furnace honouring fuel 0 and
   refusing charcoal, campfire/hanging-sign/shelf consumers,
   animated-tile shader time, lying-stem UV rotation.

## 5. Owner questions

- Land crimson + warped as one descriptor wave (recommended; shared
  traps) or crimson alone first?
- `--` criteria: recommended held until non-flammable + not-fuel are
  *consumed* by fire/furnace engines and a survival source exists —
  rows + recipes alone are creative parity. Or is family-criteria
  `--` (descriptor + recipes + negatives pinned) acceptable?
- `SoundGroup::Stem` now (data-correct, consumerless) or Wood until
  audio lands?
