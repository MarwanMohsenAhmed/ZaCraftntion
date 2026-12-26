# warped_stem — deep analysis and parity plan

Sources: minecraft-data Java 26.1 + 1.21.11 `blocks.json` (structured
values, identical for this family in both), Minecraft Wiki
`Log`/`Stripped Log`/`Planks`/`Huge fungus` (semantics, map colours),
Faithful clones `~/workspace/faithful-ref/f32|f64`, ZaCraftntion code as
of analysis (concurrent waves may shift counts — no ids claimed here,
counts only). Sibling analysis: `crimson_stem.md` — the two families
share every mechanic and every clone trap; this file records the warped
numbers and where the landed warped rows already diverge.

## 1. Minecraft spec (exact)

### 1.1 Identity and states

`minecraft:warped_stem`, the Nether "log" of huge warped fungi.
Dump-verified both versions: 26.1 block 862, states 20945–20947,
default `axis=y` (20946); 1.21.11 block 860, states 20743–20745.
**3 states**: `axis ∈ {x, y, z}` — a rotated pillar exactly like
oak_log: end-grain caps on the two faces perpendicular to `axis`, bark
on the other four. Hardness **2.0**, blast **2.0**, `mineable/axe`,
opacity 15 (filterLight 15), emission 0, full-cube
collision/selection, stack 64, drops itself with any tool including
bare hand (no harvest gate, no Fortune/Silk effect). Item id 146 both
versions.

Family (same row, separate blocks, each `axis` ×3 = 12 states total):

| Block | Difference |
|---|---|
| `warped_stem` | bark sides, end-grain caps |
| `stripped_warped_stem` | stripped grain sides + ring caps; axe-strip only |
| `warped_hyphae` | bark on **all six** faces; crafted 4 stems 2×2 → 3 |
| `stripped_warped_hyphae` | stripped grain all six; 4 stripped stems → 3, or axe-strip hyphae |

This is the log/wood family with renamed forms: stem = log,
hyphae = wood. Nothing else about the pillar mechanics differs.

### 1.2 The identity: it is fungus, not wood

Everything that makes warped stem *not* an oak clone (identical split
to crimson):

- **Non-flammable**: ignite odds 0, burn odds 0, all four forms (and
  warped planks and every warped wood product). Fire can sit on it; it
  never burns away and fire does not spread through it. JE: does not
  catch fire from lava (Bedrock does — do not clone).
- **Not furnace fuel**: 0 ticks, all forms and planks. Oak log is 300.
- **Not smeltable to charcoal.** No smelting recipe at all.
- **No warped boat** (planks are in `#planks` but the boat recipe
  excludes crimson/warped). Sticks/tools crafted from warped planks
  *are* fuel — the exclusion is the material, not the products.
- Tags: `#warped_stems` (all four forms) ⊂ `#logs` — so campfire
  (3× `#logs`), smoker, and leaf-decay anchoring accept stems — but
  **not** `#logs_that_burn`. That split is the whole design: log
  consumers yes, fire consumers no.
- Sound type is dedicated **`stem`** (not `wood`), shared with
  crimson. Note-block instrument **bass** (same as logs). Map colour
  **56 WARPED_STEM** for stem, stripped stem, and warped planks on
  every axis (no inner/bark split — both faces are 56); hyphae and
  stripped hyphae **57 WARPED_HYPHAE** `[verify id: sequence 52
  crimson nylium / 53 crimson stem / 54 crimson hyphae / 55 warped
  nylium / 56 warped stem / 57 warped hyphae / 58 warped wart; 53, 56
  and 58 Wiki-confirmed, 54/57 by sequence]`. Warped nylium is 55,
  warped wart block 58 — note our landed rows say 58 and 55
  respectively (§2, both wrong, apparently swapped).
- Friction 0.6, push NORMAL, opaque redstone conductor, suffocates,
  spawn surface — ordinary opaque cube, same as oak.
- No mob interaction on the stem itself: hoglin repulsion belongs to
  the warped *fungus* plant, not the stem/hyphae/planks. Do not wire
  a repulsion radius onto this family.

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

- 1 stem (any of the four forms) → **4 warped planks** (2.0/3.0, axe,
  map 56, non-flammable, not fuel, in `#planks`).
- 4 warped stems 2×2 → 3 warped hyphae; 4 stripped stems → 3 stripped
  hyphae. Exact-form only, mixed forms refuse. No cross-species mixing
  with crimson forms in either recipe.
- Campfire/soul campfire bottom row and smoker accept stems via
  `#logs`. Hanging sign recipe takes **stripped** warped stem
  (6 stripped + 2 chains → 6); shelf takes 6 stripped stems.
  Standing sign: warped planks + stick. No boat, no charcoal.
- Composter: not compostable. Villager/piglin: no special role.

### 1.5 Generation / renewable loop

Huge warped fungi in warped forest (Nether): stem trunk, warped wart
block canopy, shroomlight, twisting vines. Renewable: warped fungus
on warped nylium + bone meal (40% grow chance per use `[verify]`), or
bone meal on nylium spreads fungi/roots/sprouts nearby. Nylium reverts
to netherrack under a full opaque block above it. No overworld source;
bastion loot does not include stems `[verify]`.

### 1.6 Textures (Faithful, verified both clones)

`warped_stem.png` side is an **animated strip**: 32×160 (f32) /
64×320 (f64), 5 frames, `.mcmeta` present. `warped_stem_top.png`,
`stripped_warped_stem.png`, `stripped_warped_stem_top.png`,
`warped_planks.png` are single-frame. Hyphae reuses the (animated)
stem side on all faces; stripped hyphae reuses stripped side. Family
total: 4 tiles (stem side, stem end, stripped side, stripped end);
the planks tile is already in both packs.

## 2. ZaCraftntion today

- **Stem family absent entirely**: `grep -rn warped crates/` finds only
  `warped_wart_block`, `warped_nylium`, and `warped_planks` rows
  (landed in concurrent waves). No stem/stripped/hyphae states, items,
  tiles, or recipes. BLOCK-LIST lines 881–884 unmarked.
- **The host machinery is ready and descriptor-driven** — same as
  crimson, this is among the cheapest families left because oak
  already paid for it:
  - `WOOD_SPECIES` descriptor (`zc-registry/src/builtin.rs:823`):
    10 species × `states[form][axis]`, map_inner/bark/wood, sound,
    `in_logs_tag`, `planks_yield`. `log_family`, `log_family_state`,
    `is_log`, `stripped_form`, `log_map_color` all generic.
  - Placement axis-from-clicked-face generic in `zc-sim` via
    `log_family`; meshing generic via `LOG_TILES[species]`
    `[end, side, stripped end, stripped side]` + end-face rule in
    `tile_for_face` (`zc-meshing/src/tiles.rs:926,1058`); wood form =
    side tile everywhere, exactly hyphae semantics.
  - Axe stripping generic via `stripped_form` — but viewer-side,
    Survival-only; Creative axe-strip does nothing (known bug, shared).
  - Leaf anchor generic via `is_log`.
- **Three descriptor traps a naive "add species row" hits** (identical
  to crimson; fix once for both):
  1. **Map colour form rule**: `log_map_color` returns `map_inner`
     for form 3 (stripped wood). Warped needs per-form
     [56, 56, 57, 57] — stripped *hyphae* is hyphae-coloured, not
     stem-coloured. `map_inner=56, map_bark=56, map_wood=57` gets
     forms 0–2 right and form 3 wrong (56 vs 57). Needs a fourth
     field (`map_stripped_wood`) or a `[u8; 4]` per-form table.
  2. **Key parser**: `log_map_color_for_key` parses only `_log` /
     `_wood` suffixes; `zc:warped_stem`, `zc:warped_hyphae` (and
     stripped forms) fall through to `None`, so props-arm map colour
     would silently stay default. Extend the parser to
     `_stem`/`_hyphae` or, better, make the descriptor the authority
     by state id instead of key string.
  3. **Props arms are per-species key prefixes** and every existing
     log arm sets `ignite_odds = 5; burn_odds = 5`. Cloning one makes
     warped flammable — the identity inverted. The warped arm must
     set blast 2.0, map 56/57, sound, and explicitly 0/0 fire. Same
     trap downstream: `fuel_block(..., 300)` item rows (must be plain
     `block_item`, fuel 0).
- **Landed warped siblings already diverge** (fix in the same wave):
  - `warped_planks` props arm: blast 3.0 ✓, but map **55 → 56**,
    sound Wood (dedicated stem/wood-type `[verify]`), and the arm
    never sets flammability — it sits *before* the generic
    `key.ends_with("_planks")` arm (which sets 5/20), so today it
    inherits DEFAULT 0/0 by accident. Correct value, fragile reason:
    pin 0/0 explicitly in the arm so a future arm reorder cannot
    silently make warped planks flammable.
  - `warped_planks` item is plain `block_item` — fuel 0 ✓ (identity
    preserved). But `PLANKS` tag group (`zc-items/src/lib.rs:1006`)
    has 10 members and excludes crimson/warped planks, so `#planks`
    recipes (table, sticks, slab) silently refuse Nether wood.
  - `warped_nylium` map **58 → 55** (58 is warped wart); generic
    Stone sound vs dedicated nylium type `[verify]`. Crimson nylium
    has the mirror bug (28 → 52, see `crimson_stem.md`).
  - `warped_wart_block` row exists (hoe, map 58) as the canopy part.
- **Sound**: `SoundGroup` has no `Stem` variant (Wood, CherryWood,
  BambooWood exist). Add `Stem` once for both species or accept Wood
  as labelled deviation; no audio engine consumes it yet either way.
  No `instrument` field exists anywhere (bass unrecorded, shared).
- **Animated side tile**: atlas is single-frame; every animated
  Faithful strip so far (prismarine, magma, sea lantern, sculk) was
  cropped to frame 1. Warped side must be cropped the same way or it
  corrupts the tile; animation itself is the shared shader-time gap.
  Hyphae shows the animated tile on all six faces, so the frozen
  frame is more visible there than on a stem.
- **No survival source**: no Nether dimension, no warped forest, no
  huge fungus, no warped fungus item/block, no bone-meal use seam.
  `warped_nylium` + `warped_wart_block` + `shroomlight` rows exist as
  the other huge-fungus parts, all creative-only today. Warped planks
  already landed, so the 1→4 recipe resolves the day the stem rows do.
- UV rotation for lying stems: same gap as lying logs (bark grain
  vertical on top/bottom faces of axis x/z) — shared mesher gap, not
  stem-specific.

## 3. Gap table

| Property / behaviour | Minecraft | Ours | Severity |
|---|---|---|---|
| States | 4 forms × axis 3 = 12 | absent | High (but descriptor-ready) |
| Placement axis from clicked face | yes | generic, works once row exists | ✅ host |
| Axe strip stem/hyphae | yes, Creative too | generic `stripped_form`, viewer Survival-only | Medium (shared bug) |
| Hardness/blast 2.0/2.0, axe, no gate, self-drop | — | row data only | XS |
| **Non-flammable 0/0** | yes, identity | clone trap: every log arm sets 5/5; planks 0/0 by arm-order accident | **High if cloned** |
| **Not fuel, no charcoal** | yes, identity | planks fuel 0 ✓; stem items must not be `fuel_block` | Medium (pin test) |
| `#logs` yes / `#logs_that_burn` no | split tags | `in_logs_tag` one bool; no burn-tag consumer yet | Medium (field split when fire lands) |
| Map colour 56/56/57/57 per form | yes | descriptor form rule gives form 3 = 56; key parser misses `_stem` | Medium (descriptor fix) |
| Sound `stem`, instrument bass | dedicated | no `Stem` variant, no instrument field | Low (shared) |
| Recipes 1→4 planks, 4→3 hyphae | yes | planks landed, recipes absent | High (same wave) |
| `PLANKS` tag membership | warped in `#planks` | 10 members, no crimson/warped | Medium |
| Warped planks props | map 56, 0/0 explicit | map 55, 0/0 implicit | XS fix |
| Warped nylium map | 55 | landed 58 | XS fix |
| Faithful tiles | 4 (+ planks in packs), side animated 5f | verified in clones, stem tiles not in packs | Low (crop frame 1) |
| Huge fungus / forest / bone-meal loop | survival source | no Nether, no fungus, no use seam | High (creative-only) |
| Hoglin repulsion | fungus plant only, not stem | absent (correctly not on stem) | ✅ negative pinned |
| Campfire/smoker/hanging-sign/shelf consumers | `#logs`, stripped stem | absent systems | Deferred |

## 4. Parity plan (dependency-ordered)

1. **Descriptor generalisation first** (zc-registry, shared with
   crimson — do it once): per-form map colours `[u8; 4]` (or add
   `map_stripped_wood`), extend `log_map_color_for_key` to
   `_stem`/`_hyphae` or switch it to state-id lookup, add
   `SoundGroup::Stem`. Pin existing species' colours with tests
   before touching the table — 10 species × 12 states must not move.
2. **Rows** (zc-registry + zc-meshing + packs): append 12 states
   (stem/stripped/hyphae/stripped-hyphae × x/y/z, y first per family
   convention), `opaque_cube(..., 2.0, Axe)`, props arm blast 2.0 /
   map per form / `Stem` sound / **ignite 0, burn 0** / drop = own
   form item. `WOOD_SPECIES` row: name `"warped"`,
   `in_logs_tag: true`, `planks_yield: 4`. `LOG_TILES` grows by one;
   copy 4 tiles into both packs, side cropped to frame 1 (record the
   animation deferral in the tile comment). Fix warped planks map
   55→56 + explicit 0/0, warped nylium map 58→55 in the same wave.
3. **Items/recipes** (zc-items): 4 plain `block_item` rows, **fuel 0**
   (guard test: warped items `fuel_ticks == 0` while oak log is 300 —
   the negative is the identity, pin it). Recipes: any-form 1 → 4
   warped planks (species-exact group), 4 stem → 3 hyphae, 4 stripped
   stem → 3 stripped hyphae. Add `zc:warped_planks` (and crimson) to
   `PLANKS`. Item-row guard test must cover the new forms (the
   wave-13 missing-rows bug class).
4. **Verify generic hosts light up**: placement axis (6 faces ×
   forms), strip both form pairs same-axis, leaf anchor via
   `is_log`, meshing end-face per axis, hyphae side-tile everywhere.
   Acceptance tests, not eyeballs: flammability 0/0 on all 12 states
   + planks, fuel 0, map colours [56,56,57,57], mining ticks = oak
   table, recipe counts, crimson/warped forms refuse to mix.
5. **Land with crimson in one descriptor wave** (recommended): the
   parser, map-table, `Stem` sound, and `PLANKS` fixes are shared;
   landing either species alone leaves the stem/hyphae path
   half-tested and the sibling map-colour bugs in place.
6. **Survival source** (later systems, named deferrals): Nether
   dimension + warped forest + huge fungus placer (stem trunk / wart
   canopy / shroomlight / twisting vines), warped fungus + bone-meal
   use seam for the renewable loop, fire engine honouring 0/0 +
   `#logs_that_burn` exclusion, furnace honouring fuel 0 and refusing
   charcoal, campfire/hanging-sign/shelf consumers, animated-tile
   shader time, lying-stem UV rotation.

## 5. Owner questions

- Land crimson + warped as one descriptor wave (recommended; shared
  traps) or warped alone?
- `--` criteria: recommended held until non-flammable + not-fuel are
  *consumed* by fire/furnace engines and a survival source exists —
  rows + recipes alone are creative parity. Or is family-criteria
  `--` (descriptor + recipes + negatives pinned) acceptable?
- `SoundGroup::Stem` now (data-correct, consumerless) or Wood until
  audio lands?
