# Block analysis: `polished_andesite` (`minecraft:polished_andesite` → `zc:polished_andesite`)

Status: **studied, awaiting owner approval** (no code changed by this report).
Date: 2026-12-25. Sources, in the program's priority order:

1. Structured dump: `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json`
   (+ `items.json`, `recipes.json`), PrismarineJS/minecraft-data, game 26.1.
2. Minecraft Wiki, "Polished Andesite" —
   <https://minecraft.wiki/w/Polished_Andesite> (map color, instrument,
   sounds, mining, obtaining, trading) and "Andesite" for family recipes.
3. Our code: `crates/zc-registry/src/{lib,builtin}.rs`,
   `crates/zc-items/src/lib.rs`, `crates/zc-meshing/src/tiles.rs`,
   Faithful packs under `crates/zc-render/assets/packs/faithful-{32x,64x}/`,
   upstream Faithful sparse clones `~/workspace/faithful-ref/f{32,64}/`.
4. Format/precedent: `docs/blocks/analysis/polished_granite.md` (same
   igneous wave; this report is its andesite counterpart and reuses its
   verified system findings, re-checked against current code).

Headline: polished andesite is stone's twin with a different texture and
drop, and — unlike polished granite (map color 10 `DIRT`) — it keeps
stone's map color **11 `STONE`**. One state, full opaque cube, no
behavior of its own. The cube is one registry row + one tile + one item;
everything else (andesite to craft from, crafting, stonecutter,
slab/stairs shapes) is family/system work shared with the whole igneous
wave, so it should land as part of that wave, not alone.

---

## 1. Minecraft spec

### 1.1 Identity and states

| Property | Value | Source |
|---|---|---|
| Registry name | `minecraft:polished_andesite` | blocks.json `name` |
| Block id (26.1 dump) | 7 (andesite is 6; granite pair 2/3, diorite pair 4/5) | blocks.json `id` |
| Block states | **1** (`minStateId = maxStateId = defaultState = 7`, `states: []`) | blocks.json |
| Item form | `minecraft:polished_andesite`, stack size 64 | blocks.json/items.json |
| Bounding/collision shape | full cube `1×1×1` (`boundingBox: "block"`) | blocks.json |
| Support requirement | none (floats, no gravity) | Wiki (ordinary solid) |
| Waterloggable | no (full cube) | Wiki (not listed) |
| Random tick | no | — |
| Block entity | none | — |
| Block tags | expected `mineable/pickaxe` only, by analogy with polished granite — notably **not** `base_stone_overworld` / ore-replaceable tags raw andesite carries, so ores and replacement features never generate into it. **Uncertainty:** tags are not in the minecraft-data dump; verify against the Mojang data-generator tag report before relying on this | Wiki data values (granite precedent) |
| Renewable | yes (crafted from andesite; andesite is renewable via diorite + cobblestone) | Wiki infobox |

### 1.2 Numeric properties

Identical to stone except drop (and texture):

| Property | Value | Source |
|---|---|---|
| Hardness | **1.5** | blocks.json, Wiki |
| Blast resistance | **6.0** (same as stone; building substitute, not blast-proof) | blocks.json `resistance`, Wiki |
| Luminous / emission | no / **0** | blocks.json `emitLight` |
| Transparent | no | blocks.json, Wiki |
| Light filtered (opacity) | **15** (fully opaque) | blocks.json `filterLight` |
| Flammable | no; does not catch fire from lava | Wiki infobox |
| Friction | 0.6 (default; not in dump) | Wiki (general) |
| Push reaction | normal (piston pushes/pulls, counts toward the 12 limit, not sticky) | Wiki (piston mechanics) |
| Map color | **11 `STONE`**, base RGB (112, 112, 112) — verified on Wiki; same as stone/cobblestone, *unlike* polished granite's 10. Do not copy the granite row's map color across the wave | Wiki infobox |
| Note-block instrument | bass drum (block below note block) | Wiki infobox |
| Sound group | `stone`: `block.stone.break/place/step/hit/fall`, break/place volume 1.0 pitch 0.8, attenuation 16 | Wiki sounds table |
| Suffocation | yes — full opaque cube, 1 HP / 0.5 s head-inside (Java general rule) | Wiki (general) |
| Redstone conduction | opaque solid conductor, strong/weak powering exactly like stone | Wiki (redstone mechanics) |
| Comparator output / beacon base | none / no | — |
| Enderman pickup | no | Wiki (general) |
| Spawn surface | yes, ordinary full cube top | general mob-spawn rule |
| Fuel | no (`fuel_ticks = 0`) | general |

### 1.3 Mining and drops (exact)

- Tool class: **pickaxe** (`material: "mineable/pickaxe"`). Any pickaxe,
  wooden or better, is required for a drop; hand or non-pickaxe breaks
  it eventually and **drops nothing** (Wiki "Breaking"; blocks.json
  `harvestTools` = the seven pickaxes 914/919/924/929/934/939/944:
  wooden, copper, stone, golden, iron, diamond, netherite).
- Drop with a pickaxe: **1× polished andesite itself** (blocks.json
  `drops: [7]`). No stone→cobblestone-style asymmetry: Silk Touch and
  Fortune change nothing (single guaranteed self-drop).
- Explosion drop: Java modern rule — TNT-destroyed blocks always drop
  their loot (1× itself); other explosions drop with probability
  `1 / explosion power`. (Same open owner decision as stone.md;
  whichever rule is picked applies here unchanged.)
- Breaking times are stone's table verbatim (hardness 1.5, formula
  `ceil(hardness × 30 / speed)` correct tool, `× 100` without):

  | Tool | Speed | Ticks | Seconds |
  |---|---|---|---|
  | Hand / wrong tool | 1 | 150 | 7.50 |
  | Wooden pickaxe | 2 | 23 | 1.15 |
  | Stone pickaxe | 4 | 12 | 0.60 |
  | Copper pickaxe | 5 | 9 | 0.45 |
  | Iron pickaxe | 6 | 8 | 0.40 |
  | Golden pickaxe | 12 | 4 | 0.20 |
  | Diamond pickaxe | 8 | 6 | 0.30 |
  | Netherite pickaxe | 9 | 5 | 0.25 |

  Our `zc-items` has no copper/netherite tools yet (wood/stone/iron/
  diamond/gold only), so those two rows are data-ready but unreachable
  until those tool materials land.

### 1.4 Obtaining / production

- **Crafting (the main route)**: **2×2 andesite → 4 polished andesite**
  (recipes.json: `inShape [[6,6],[6,6]] → {id 7, count 4}`; item 6 =
  andesite). Lossless 1:1 conversion, fits the 2×2 inventory grid, no
  table required. Strictly dependent on andesite existing first —
  andesite itself is mined from underground pockets or crafted from
  diorite + cobblestone (2×2 checkerboard → 2 andesite; belongs to the
  andesite report).
- **Stonecutter**: **1 andesite → 1 polished andesite**. The cutter also
  skips the polishing step: 1 andesite → 2 polished andesite slabs or
  1 polished andesite stairs directly, and 1 polished andesite →
  2 slabs / 1 stairs. **Uncertainty:** stonecutting recipes are not in
  minecraft-data `recipes.json` (crafting only); ratios are from the
  Wiki "Andesite" stonecutting table, consistent with the granite
  family, but not dump-verified.
- **Natural generation**: polished andesite does **not** generate in
  stone pockets (that is raw andesite); it appears pre-placed as one
  block in **igloo basements** and in **woodland mansions** (Wiki). No
  terrain-pocket work for this block; structures are a separate system
  (`zc-structures`, not built).
- **Trading**: journeyman mason villager sells 4 polished andesite for
  1 emerald (29% offer chance, Java; Wiki). Villager trading does not
  exist yet; recorded for completeness, no action.
- **Smelting**: none in either direction.

### 1.5 Family: slab and stairs (no wall)

Exactly two shape variants. There is **no polished andesite wall** —
the family wall is `andesite_wall` (raw andesite only, block id 832,
324 connection states), a deliberate asymmetry to not "fix" by symmetry.
Same pattern as granite.

| Block | MC block id | States | Hardness/blast | Drop | Crafting | Stonecutter |
|---|---|---|---|---|---|---|
| `polished_andesite_slab` | 822 | **6**: `type` top/bottom/double × `waterlogged` bool (states 16482–16487) | 1.5 / 6.0 | itself ×1 (double slab drops ×2 — loot-table behavior, not in dump `drops: [711]`; **flag: verify against loot table when implementing**) | 3 polished andesite in a row → 6 slabs (recipes.json `[[7,7,7]] → {711, 6}`) | 1 polished andesite (or 1 andesite) → 2 |
| `polished_andesite_stairs` | 809 | **80**: `facing` 4 × `half` top/bottom × `shape` straight/inner_left/inner_right/outer_left/outer_right × `waterlogged` bool (states 16256–16335) | 1.5 / 6.0 | itself ×1 (`drops: [694]`) | 6 polished andesite stair pattern → 4 stairs (recipes.json `[[7,-,-],[7,7,-],[7,7,7]] → {694, 4}`, mirrored pattern also valid) | 1 polished andesite (or 1 andesite) → 1 |

Family facts that constrain the shared shape engines:

- Both variants: pickaxe-required self-drop, map color 11 (slab
  verified on Wiki; stairs assumed same — **minor uncertainty**),
  `filterLight 0` in the dump. That dump value is a maximum-state
  convention for partial blocks; actual Java light behavior is
  shape-aware (single slab partially blocks, double slab is opaque).
  Do not copy `filterLight 0` blindly into our `opacity` when the slab
  engine is generalized.
- Slab placement: bottom/top by clicked half; a second slab into a
  single-slab cell merges to `double`, which behaves as a full cube
  (opacity, spawn surface, suffocation) but drops 2 slabs and is mined
  as a slab. Waterlogged single slabs hold water.
- Stairs `shape` is neighbor-derived (corner detection from adjacent
  stairs' facing/half) and updates on neighbor change; collision is
  the two-box L (plus corner variants); upside-down (`half=top`)
  stairs exist. Waterloggable.
- Textures: slab and stairs reuse the single `polished_andesite`
  texture on all faces (vanilla slab/stairs model templates with
  `all: polished_andesite`). One tile serves cube + slab + stairs.
  **Uncertainty:** the Faithful sparse clones contain textures only, no
  models, so model parentage is from vanilla knowledge/Wiki, not
  verified against a local model file. The texture files themselves
  are verified present (see §2).

### 1.6 Interactions summary

| System | Polished andesite behavior |
|---|---|
| Fluids | not waterloggable (cube); fluids flow around/over it; no fluid interaction produces or consumes it |
| Fire/lava | not flammable, does not ignite from adjacent lava; not fuel (dropped item entity burns in lava like any item) |
| Pistons | pushed/pulled normally, counts in the 12 limit, not sticky, does not break |
| Explosions | resistance 6: same profile as stone; destroyed near point-blank TNT, survives at distance/behind shielding under the ray-falloff model |
| Redstone | opaque solid conductor, strong/weak powering; wire/torch/lever/button/repeater sit on/against it |
| Entities | full collision; suffocates; mobs spawn/path on top; endermen don't pick it up |
| Light | blocks sky+block light completely (opacity 15), emits 0 |
| Falling | no gravity |
| Silk Touch / Fortune | no effect (self-drop either way) |
| Decoration only | no functional use beyond building, slab/stairs crafting, note-block bass drum, mason trade |

---

## 2. ZaCraftntion today

### 2.1 What exists

- **Nothing named andesite at all.** `grep -ri andesite crates/` returns
  no code: no `zc:andesite`, no `zc:polished_andesite`, no slab/stairs,
  no item, no tile, no pack entry. BLOCK-LIST lines 34–35 list
  `andesite` and `polished_andesite` unmarked (this report studies the
  second; the first is a parallel report). Family entries
  `andesite_stairs`/`polished_andesite_stairs`/`andesite_slab`/
  `polished_andesite_slab`/`andesite_wall` sit far down the list in
  registry order.
- **Every system the cube needs already exists and is generic**:
  - Registry: `opaque_cube(key, 1.5, ToolTag::Pickaxe)`
    (`crates/zc-registry/src/builtin.rs:335-349`) gives opacity 15,
    emission 0, face occlusion ALL, `RenderLayer::Opaque`,
    `BlockShape::FullCube`, collision — the exact Minecraft cube row.
    `BUILTIN_COUNT = 125`, ids 0..=124, append-only. This report
    **claims no id**: parallel wave reports compete for the next ids,
    so allocation comes from the single ledger at integration time.
  - Phase-0 props: `BlockProps` (`crates/zc-registry/src/lib.rs`)
    already has every field this block needs. `apply_minecraft_props`
    (`builtin.rs:701+`) fills rows by exact key match; a new key with
    no match arm silently gets `BlockProps::DEFAULT` (blast 0,
    map_color 0, drop = own key) — so the match arm is mandatory:
    without it the block would be blast-0 (destroyed by any TNT the
    engine checks) and hand-harvestable. Note the family-prefix
    derivation in that function splits the key on `_`, so
    `zc:polished_andesite` yields family `polished` — the arm must
    match the full key, not rely on family grouping shared with
    polished granite/diorite (whose map colors differ).
  - Items/mining/loot: `zc-items` `break_ticks` / `can_harvest` /
    `resolve_loot` already implement the exact formula and the
    requires-correct-tool gate; a self-drop block needs only
    `drop = Some("zc:polished_andesite")` (the default) plus a
    `block_item` row in `ITEMS` (append-only ids) so the drop key
    resolves — `resolve_loot` returns empty if `item_by_key` misses,
    which would silently eat the drop if the item row is forgotten.
  - Meshing: full-cube path with per-face tile via `tile_for_face`
    (`crates/zc-meshing/src/tiles.rs:100`); `BUILTIN_TILE_COUNT = 42`
    (tiles 0..=41, 41 assigned + missing), atlas capacity 64 with a
    `u64` untinted mask. One new tile fits; the igneous wave as a
    whole (granite/diorite/andesite + 3 polished = 6 tiles) takes the
    atlas to 48/64 — still inside, but mask widening becomes
    near-term before the wood-species/stained waves.
  - Textures: upstream Faithful files verified present at native
    resolution — `~/workspace/faithful-ref/f32/assets/minecraft/textures/block/polished_andesite.png`
    (32×32) and the f64 equivalent (64×64). Not yet copied into the
    bundled packs (both carry 41 tiles, no igneous family); pack.toml
    tile table + "41 of 42 tiles" header counts must be updated in
    both packs, license hygiene as established (only needed tiles,
    credit already in place, no composite — single source texture).
  - Slab shape support (for the family): `BlockShape::SlabBottom/SlabTop`
    exists with meshing extents and physics AABBs, proven by oak slab
    (tile shared with planks — the exact precedent for polished
    andesite slab sharing the cube tile). What does **not** exist:
    `double` slab state/merging, waterlogged slab states, clicked-half
    placement choice in `zc-sim` (placement context — clicked face +
    hit position + player facing — is the known pending threading
    item), and any stairs shape at all (`BlockShape` closed enum:
    Empty/FullCube/SlabBottom/SlabTop/NonFull; no stairs code in
    `crates/*/src`).
  - Blast: `zc-behavior` TNT reads `props.blast_resistance` with a
    `< 100` destructibility gate; per-block ray falloff is still TODO
    engine-wide. Polished andesite at 6.0 inherits stone's profile —
    parity with stone, not yet with Minecraft's falloff.

### 2.2 What is missing

- The block row, item row, tile, and pack entries themselves (above).
- **Andesite** (`zc:andesite`): without it polished andesite is
  unobtainable in survival (no crafting/stonecutter input, no terrain
  source, no igloo/mansion, no mason). Creative-inventory placement
  works the day the row lands; survival obtaining is gated on the
  andesite report's implementation.
- **Crafting engine**: no recipe system exists (grep for
  recipe/crafting across `crates/*/src` finds no engine). The 2×2 → 4
  recipe, slab 3→6, stairs 6→4 all wait on it. Same gate oak_planks
  and polished granite exposed; no tag ingredients needed here
  (recipes name andesite/polished andesite directly).
- **Stonecutter**: no block, no UI, no cutting-recipe table. Four
  cutting routes touch this family (andesite→polished,
  andesite→polished slab/stairs, polished→slab/stairs). Stonecutter
  is its own later BLOCK-LIST report; record the recipe data now so
  that report inherits it.
- **Stairs engine**: shape representation, two-box (corner: three-box)
  collision + raycast targeting, neighbor-derived `shape`
  recomputation, facing/half placement, waterlogging convention.
  Shared by every stairs block (~100 in the full list); build once as
  a family engine, not inside this block.
- **Waterlogging convention**: slab (6 states) and stairs (80 states)
  both carry `waterlogged`; the state-axis-vs-fluid-layer decision is
  still open program-wide and blocks exact state counts for both.
  Interim oak-slab style (2 states, no waterlogged, no double) is a
  documented deviation, not parity.
- **Double-slab drop ×2**: loot is currently one `(item, count)` from
  `props.drop` with count fixed 1 in `resolve_loot`'s default arm.
  Double slab needs a per-state drop count or a loot entry keyed by
  state key (`zc:polished_andesite_slab/double` style, following the
  key-encodes-properties convention).
- Suffocation, map rendering, note block, audio playback, mason
  trading, igloo/mansion structures: systems absent engine-wide; the
  data row (map_color 11, sound Stone) is recorded now and consumed
  when they land, exactly as stone's row does.

---

## 3. Gap table

Severity: **blocker** = parity impossible until fixed · **major** =
player-visible wrong behavior · **minor** = data/feel detail ·
**none** = already at parity / generic system covers it.

| Property / behavior | Minecraft | Ours today | Severity |
|---|---|---|---|
| Block exists | `minecraft:polished_andesite`, 1 state | absent entirely | **blocker** (one row) |
| Hardness / blast | 1.5 / 6.0 | no row; schema + TNT gate ready | none once row lands (falloff profile engine-wide TODO) |
| Opacity / emission / shape | 15 / 0 / full cube | `opaque_cube` precedent exact | none once row lands |
| Tool / drop | any pickaxe → itself; hand → nothing | `zc-items` gate + loot ready; needs props arm + item row | none once rows land; **major** if props arm forgotten (blast 0, hand-harvest) |
| Mining times | table §1.3 | formula exact in `break_ticks`; copper/netherite tools absent | minor (tool-material wave) |
| Map color | **11 STONE** (112,112,112), verified | field exists, no maps; granite's 10 must not be copied | minor (record 11) |
| Sound group | `stone` 1.0/0.8 | `SoundGroup::Stone` exists, no audio engine | minor |
| Texture | Faithful `polished_andesite.png` all faces | upstream f32/f64 verified 32×32/64×64; not in bundled packs, no tile id | **major** (visible; one tile, shared by slab/stairs) |
| Obtaining: crafting 2×2 andesite→4 | yes, inventory grid | no andesite, no crafting engine | **blocker** (survival) |
| Obtaining: stonecutter 1→1 | yes | no stonecutter block/engine | **blocker** (survival route 2) |
| Obtaining: igloo/mansion/mason | yes | no structures/trading | minor (deferred systems) |
| Slab family | 6 states incl. double + waterlogged, drop ×1/×2 | slab shapes exist (oak precedent); no double/waterlogged/clicked-half placement | **major** (family engine) |
| Stairs family | 80 states, neighbor-derived shape, waterlogged | no stairs shape/engine at all | **blocker** (family engine) |
| Wall variant | does not exist (only `andesite_wall`) | does not exist | none (do not invent) |
| Redstone/piston/fire/falling | ordinary opaque solid, normal push, non-flammable, no gravity | generic paths cover all of it from the data row | none |
| Suffocation / note block | yes / bass drum | no systems | minor |

---

## 4. Parity plan (dependency order)

The cube itself needs **no polished-andesite-specific behavior code**.
Steps 1–2 make the block exist and behave; steps 3–6 are the shared
systems that make it obtainable and complete its family. Owner crate
named per step. **Allocation needs (no ids claimed here — single
ledger at integration):** cube = 1 state id + 1 tile id + 1 item id;
family completion = +6 slab states + 80 stairs states + 2 item ids,
0 extra tiles (shared cube tile). Atlas headroom after the full
igneous wave: 48/64 tiles.

1. **Registry row + props arm** — owner `zc-registry` (`builtin.rs`):
   append `opaque_cube("zc:polished_andesite", 1.5, ToolTag::Pickaxe)`
   (1 new state id), `BUILTIN_COUNT` +1, and an `apply_minecraft_props`
   arm matched on the full key: `blast_resistance 6.0`,
   `map_color 11`, `sound SoundGroup::Stone`, `tool_tier Wood`,
   `requires_correct_tool true`, `drop Some("zc:polished_andesite")`
   (explicit even though it equals the default). Everything else stays
   `BlockProps::DEFAULT` (friction 0.6, push Normal, ignite/burn 0, no
   random tick/gravity/replaceable; `spawn_surface`/`sight_opaque`
   derived true for a full opaque cube). Land together with granite,
   polished_granite, diorite, polished_diorite, andesite rows in one
   igneous-wave commit so the six rows are reviewed side by side —
   map colors differ per pair (granite 10, andesite 11, diorite to
   verify in its report) and must not be copy-pasted.
2. **Item row + tile + packs** — owners `zc-items`, `zc-meshing`,
   `zc-render` assets: append `block_item("zc:polished_andesite", <id>)`
   (max_stack 64, fuel 0) to `ITEMS`; append tile `POLISHED_ANDESITE`
   (next tile id from ledger; `BUILTIN_TILE_COUNT` +1, still ≤64);
   `tile_for_face` arm returning it for all six faces; copy
   `polished_andesite.png` from faithful-ref f32/f64 into both bundled
   packs' `tiles/`, add `polished_andesite = "tiles/polished_andesite.png"`
   to both `pack.toml` `[tiles]`, update header tile counts, no tint
   entry (pre-coloured), no composite. Creative inventory (`zc-ui`
   reads registry) picks it up automatically — verify it appears.
3. **Andesite + crafting** — owners: andesite row (parallel report),
   crafting engine (new `zc-crafting` vs inside `zc-items` — owner
   decision already pending from oak_planks; this block adds
   requirements, not a new decision): shaped 2×2 andesite→4 polished
   andesite (also fits inventory grid), 3-in-row→6 slab, stair
   pattern→4 stairs (both mirrorings). No tag ingredients needed.
   Until crafting lands, survival obtaining is impossible and the
   block is creative-only — say so in the wave report, do not mark
   `--`.
4. **Slab completion** — owners `zc-registry` (states), `zc-sim`
   (placement), `zc-meshing`/`zc-physics` (already shape-ready),
   `zc-items` (drop count): polished andesite slab bottom/top states
   reusing the cube tile (oak-slab precedent), props arm (blast 6.0,
   map_color 11, tier Wood, requires tool, drop
   `zc:polished_andesite_slab`, spawn_surface bottom=false/top=true),
   item row. Then shared slab gaps in dependency order: clicked-half
   placement (placement-context threading in `zc-sim`), double-slab
   state + merge-on-place + drop ×2 (per-state drop count in loot —
   verify ×2 against the loot table first), waterlogged states
   (program-wide convention). Interim bottom/top-only is the oak
   deviation; `--` for the slab waits for double at minimum.
5. **Stairs engine** — owners `zc-registry` (stairs shape
   representation + 80-state generation, keys encoding
   facing/half/shape/waterlogged until save v2), `zc-meshing`
   (two/three-box geometry, face culling vs full cubes and other
   stairs), `zc-physics` (multi-box collision + raycast),
   `zc-sim`/`zc-behavior` (placement facing/half, neighbor shape
   recomputation), `zc-items` (item + drop). Build once for all
   stairs; polished andesite stairs is a pure data consumer, ideally
   not the first (oak/stone stairs are the more familiar placement
   feel to judge) — but never a bespoke implementation.
6. **Stonecutter recipes data** — owner: future stonecutter engine;
   record now: andesite→polished andesite ×1, andesite→polished slab
   ×2, andesite→polished stairs ×1, polished andesite→slab ×2,
   polished andesite→stairs ×1. (Plus andesite→andesite slab ×2 /
   stairs ×1 / wall ×1 from the andesite report.) Ratios Wiki-sourced,
   re-verify when the stonecutter report pulls its data.

### Tests to add (exact assertions)

- Registry: `zc:polished_andesite` def == hardness 1.5, blast 6.0,
  opacity 15, emission 0, `FullCube`, tool Pickaxe, tier Wood,
  requires_correct_tool, map_color **11**, sound Stone, drop
  `zc:polished_andesite`, spawn_surface + sight_opaque true; exactly
  1 state for the key; id append-only (exact value from ledger).
- Items: `break_ticks` == {hand 150, wooden 23, stone 12, iron 8,
  gold 4, diamond 6}; `can_harvest` false by hand / wooden axe, true
  wooden pickaxe; `resolve_loot` pickaxe → `[(polished_andesite, 1)]`,
  hand → `[]`.
- Meshing/packs: `tile_for_face` returns the polished andesite tile
  for all six directions; both pack.toml files list the tile and the
  PNGs exist at 32×32 / 64×64; atlas tile count ≤ 64.
- Behavior regressions (generic, assert this block participates):
  piston pushes/pulls it and it counts toward the 12 limit; lever on
  it strongly powers it; adjacent lava does not ignite it (once fire
  exists); TNT destructibility gate treats blast 6.0 same as stone.
- Family (when steps 4–5 land): slab bottom/top/double placement and
  merge, double drop == 2, single drop == 1, hand-mined slab/stairs
  drop nothing; stairs facing/half from placement, corner shape
  transitions inner/outer on neighbor place/remove, waterlogged
  variants hold water; crafting 2×2 andesite → exactly 4, slab row →
  6, stair pattern (both mirrors) → 4; stonecutter ratios per §4.6.

---

## 5. Architecture blockers and redesign proposal

The cube fits the current architecture with zero redesign — every
system it needs (Phase-0 schema, mining, loot, item drops, blast data)
has already landed. The blockers are all around it, identical in kind
to polished granite's:

1. **No crafting engine (blocker for survival obtaining).** Polished
   andesite's only practical survival source is a recipe. Ownership
   (`zc-items` vs new `zc-crafting`) is the pending oak_planks
   decision; this report adds three shaped recipes + inventory-grid
   2×2 support to its spec and recommends the igneous wave not be
   marked `--` until crafting exists, however complete the rows are.
2. **No stairs shape/engine (blocker for family).** `BlockShape` is a
   closed enum; stairs need parameterized multi-box geometry in
   meshing, physics collision, and raycast, plus neighbor-derived
   state. Recommendation (same as glass/oak_planks/polished_granite
   reports): one shared connection/shape engine (stairs + fence +
   wall + pane geometry and neighbor-state derivation), designed once.
   Do not add a one-off `BlockShape::Stairs` without the corner-shape
   state model.
3. **Waterlogging + double-slab state conventions (major, shared).**
   Slab exact parity is 6 states, stairs 80; our slab precedent is 2.
   Lock the state-axis decision and key-encodes-properties convention
   before family waves allocate hundreds of ids; polished andesite
   slab/stairs allocate under the locked convention, not before it.
4. **Props-arm keying trap (minor, specific to `polished_*`).**
   `apply_minecraft_props` derives a family prefix by splitting on
   `_`; all three polished igneous blocks share prefix `polished`
   while their map colors differ (granite 10, andesite 11, diorite
   TBD). Arms must match full keys; a family-grouped arm would
   silently stamp one map color on all three. Worth an explicit test
   asserting the three polished map colors independently.
5. **Atlas capacity (minor, approaching).** 42/64 tiles, `u64` tint
   mask; igneous wave +6 tiles → 48/64 (slab/stairs reuse cube tiles).
   No action for this block; schedule mask widening before
   wood-species/stained waves.
6. **Id allocation contention (process).** Parallel wave reports each
   need state/tile/item ids. Append-only ids are assigned once, in one
   integration commit, from a single ledger — this report claims none.

No other redesign: no terrain change (polished andesite does not
generate in pockets), no fluid/redstone/piston change, no per-block
behavior code.

---

## 6. Open questions for the owner

1. **Wave packaging**: land the six igneous cubes in one commit/wave
   (rows+items+tiles, creative-obtainable immediately,
   survival-obtainable when crafting lands), or hold each block until
   its full obtaining chain exists? Recommendation: one wave, honestly
   labelled creative-only until crafting, `--` withheld. (Same
   question as polished_granite §6.1 — one answer covers both.)
2. **Crafting engine ownership/timing** (carried from oak_planks):
   `zc-items` extension vs new `zc-crafting`, and does it jump the
   queue now that a whole wave's survival obtaining depends on it?
3. **Stairs first consumer**: build the stairs engine against oak or
   stone stairs first, polished andesite stairs as data consumer
   after — or bring stairs in with this wave? Recommendation: engine
   first against one material, then all materials are rows.
4. **Double-slab / waterlogged interim**: accept oak-style bottom/top
   only slabs for the igneous wave (documented deviation, no `--`),
   or block the wave on the waterlogging convention? Recommendation:
   accept interim, lock the convention before the next family wave.
5. **Explosion drop rule** (carried from stone): Java-modern
   TNT-always-drops vs classic `1/power`. Applies unchanged here.

---

## Estimate

- Polished-andesite-specific work: **one registry row + one props arm
  + one item row + one tile + two pack entries + tests** — under an
  hour inside the igneous-wave commit, zero behavior code.
- Shared work it depends on: andesite (parallel report, same size),
  crafting engine (the real gate for survival), slab completion
  (double/waterlogged/placement context), stairs engine (largest item,
  shared by ~100 blocks), stonecutter (later block). Once crafting
  lands, the cube is at parity; slab/stairs parity waits on their
  family engines, and `--` should be withheld until then.

## Uncertainties flagged

- Block tags (`mineable/pickaxe` only, no ore-replaceable) inferred by
  polished-granite analogy; not in the dump — verify via data-generator
  tag report.
- Stonecutter ratios Wiki-sourced, not in `recipes.json`.
- Double-slab drop ×2 is loot-table behavior, not in dump `drops`.
- Slab/stairs `filterLight 0` dump convention vs shape-aware Java
  light; stairs map color assumed 11 (slab verified).
- Slab/stairs texture reuse from vanilla model knowledge; Faithful
  clones here have textures only, no models to verify against.
