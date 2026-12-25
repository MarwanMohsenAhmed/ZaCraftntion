# Block analysis: `polished_granite` (`minecraft:polished_granite` → `zc:polished_granite`)

Status: **studied, awaiting owner approval** (no code changed by this report).
Date: 2026-12-25. Sources, in the program's priority order:

1. Structured dump: `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json`
   (+ `items.json`, `recipes.json`), PrismarineJS/minecraft-data, game 26.1.
2. Minecraft Wiki, "Polished Granite" —
   <https://minecraft.wiki/w/Polished_Granite> (map color, instrument,
   sounds, mining, obtaining) and "Granite" for the family recipes.
3. Our code: `crates/zc-registry/src/{lib,builtin}.rs`,
   `crates/zc-items/src/lib.rs`, `crates/zc-meshing/src/tiles.rs`,
   `crates/zc-render/src/atlas.rs`, Faithful packs under
   `crates/zc-render/assets/packs/faithful-{32x,64x}/`, upstream Faithful
   sparse clones `~/workspace/faithful-ref/f{32,64}/`.
4. Format/precedent: `docs/blocks/analysis/stone.md` (note: that report
   predates the Phase-0 `BlockProps` schema and the `zc-items` engine;
   where it says mining/drops/blast data do not exist, they now do —
   this report is written against current code).

Headline: polished granite is stone's twin with a different texture,
map color, and drop. One state, full opaque cube, no behavior of its
own. The block itself is a one-row registry addition plus one tile plus
one item; everything else it needs (granite to craft from, crafting,
stonecutter, slab/stairs shapes) is family/system work shared with the
whole igneous wave (granite, diorite, andesite and their polished forms),
so it should land as part of that wave, not alone.

---

## 1. Minecraft spec

### 1.1 Identity and states

| Property | Value | Source |
|---|---|---|
| Registry name | `minecraft:polished_granite` | blocks.json `name` |
| Block id (26.1 dump) | 3 (granite is 2; the pair sits right after stone=1) | blocks.json `id` |
| Block states | **1** (`minStateId = maxStateId = defaultState = 3`, `states: []`) | blocks.json |
| Item form | `minecraft:polished_granite`, stack size 64 | blocks.json/items.json `stackSize` |
| Bounding/collision shape | full cube `1×1×1` (`boundingBox: "block"`) | blocks.json |
| Support requirement | none (floats, no gravity) | Wiki (ordinary solid) |
| Waterloggable | no (full cube) | Wiki (not listed) |
| Random tick | no | — |
| Block entity | none | — |
| Block tags | `mineable/pickaxe` only — notably **not** `base_stone_overworld` / ore-replaceable tags that raw granite carries, so ores and dripstone/lush/moss replacement never generate into it | Wiki data values |
| Renewable | yes (crafted from granite; granite is renewable via diorite+quartz) | Wiki infobox |

### 1.2 Numeric properties

Identical to stone except map color and drop:

| Property | Value | Source |
|---|---|---|
| Hardness | **1.5** | blocks.json, Wiki |
| Blast resistance | **6.0** (same as stone; a building substitute, not blast-proof) | blocks.json `resistance`, Wiki |
| Luminous / emission | no / **0** | blocks.json `emitLight` |
| Transparent | no | blocks.json, Wiki |
| Light filtered (opacity) | **15** (fully opaque) | blocks.json `filterLight` |
| Flammable | no; does not catch fire from lava | Wiki infobox |
| Friction | 0.6 (default; not in dump) | Wiki (general) |
| Push reaction | normal (piston pushes/pulls, counts toward the 12 limit, not sticky) | Wiki (piston mechanics) |
| Map color | **10 `DIRT`**, base RGB (151, 109, 77) — *not* stone's 11; this is the one data-row field that differs from a copy-pasted stone row and the easiest to get wrong | Wiki infobox |
| Note-block instrument | bass drum (block below note block) | Wiki infobox |
| Sound group | `stone`: `block.stone.break/place/step/hit/fall`, volume 1.0, pitch 0.8 (hit 0.25/0.5, fall 0.5/0.7), attenuation 16 | Wiki sounds table |
| Suffocation | yes — full opaque cube, 1 HP / 0.5 s head-inside (Java general rule) | Wiki (general) |
| Redstone conduction | opaque solid conductor, strong/weak powering exactly like stone | Wiki (redstone mechanics) |
| Comparator output / beacon base | none / no | — |
| Enderman pickup | no | Wiki (general) |
| Spawn surface | yes, ordinary full cube top | general mob-spawn rule |
| Fuel | no (not burnable, `fuel_ticks = 0`) | general |

### 1.3 Mining and drops (exact)

- Tool class: **pickaxe** (`material: "mineable/pickaxe"`). Any pickaxe,
  wooden or better, is required for a drop; hand or non-pickaxe breaks
  it eventually and **drops nothing** (Wiki "Breaking"; blocks.json
  `harvestTools` = the seven pickaxes 914/919/924/929/934/939/944:
  wooden, copper, stone, golden, iron, diamond, netherite).
- Drop with a pickaxe: **1× polished granite itself** (blocks.json
  `drops: [3]`). Unlike stone→cobblestone there is no asymmetry:
  Silk Touch changes nothing, Fortune changes nothing (single
  guaranteed self-drop).
- Explosion drop: Java modern rule — TNT-destroyed blocks always drop
  their loot (1× itself); other explosions drop with probability
  `1 / explosion power`. (Same open owner decision as stone.md §6.2;
  whichever rule is picked applies here unchanged.)
- Breaking times are stone's table verbatim (hardness 1.5, same formula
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
  diamond/gold only), so the copper (9) and netherite (5) rows are
  data-ready but unreachable until those tool materials land.

### 1.4 Obtaining / production

- **Crafting (the main route)**: **2×2 granite → 4 polished granite**
  (recipes.json: `inShape [[2,2],[2,2]] → {id 3, count 4}`; item 2 =
  granite). Lossless 1:1 conversion, works in the 2×2 inventory grid,
  no table required. This makes polished granite strictly dependent on
  granite existing first — and granite itself is mined from underground
  pockets or crafted from diorite + nether quartz (2×2 checkerboard →
  2 granite; belongs to the granite report).
- **Stonecutter**: **1 granite → 1 polished granite**. The cutter also
  skips the polishing step for the family: 1 granite → 2 polished
  granite slabs or 1 polished granite stairs directly, and
  1 polished granite → 2 slabs / 1 stairs. (Stonecutting recipes are
  not in minecraft-data `recipes.json`, which only carries crafting;
  ratios from Wiki "Granite" stonecutting table.)
- **Natural generation**: polished granite itself does **not** generate
  in stone pockets (that is raw granite); it appears pre-placed in many
  **ocean ruin** variants (Wiki). No terrain-pocket work for this block;
  structure generation is a separate system (`zc-structures`, not built).
- **Trading**: journeyman mason villager sells 4 polished granite for
  1 emerald (29% offer chance, Java). Villager trading does not exist
  yet; recorded for completeness, no action.
- **Smelting**: none in either direction (polished granite is not a
  furnace input or output).

### 1.5 Family: slab and stairs (no wall)

Polished granite has exactly two shape variants. There is **no
polished granite wall** — the granite-family wall is `granite_wall`
(raw granite only), a deliberate asymmetry to not "fix" by symmetry.

| Block | MC id | States | Hardness/blast | Drop | Crafting | Stonecutter |
|---|---|---|---|---|---|---|
| `polished_granite_slab` | 811 | **6**: `type` top/bottom/double × `waterlogged` bool (states 16416–16421) | 1.5 / 6.0 | itself ×1 (double slab drops ×2 — loot-table behavior, not in dump `drops: [700]`; flag: verify against loot table when implementing) | 3 polished granite in a row → 6 slabs (recipes.json `[[3,3,3]] → {700, 6}`) | 1 polished granite (or 1 granite) → 2 |
| `polished_granite_stairs` | 797 | **80**: `facing` 4 × `half` top/bottom × `shape` straight/inner_left/inner_right/outer_left/outer_right × `waterlogged` bool (states 15296–15375) | 1.5 / 6.0 | itself ×1 | 6 polished granite stair pattern → 4 stairs (recipes.json `[[3,-,-],[3,3,-],[3,3,3]] → {682, 4}`, mirrored pattern also valid) | 1 polished granite (or 1 granite) → 1 |

Family facts that constrain the shared shape engines:

- Both variants: pickaxe-required self-drop, `filterLight 0` in the
  dump (partial blocks do not fully block light the way the full cube
  does — the dump value is the *maximum-state* convention; actual Java
  light behavior is shape-aware. Our current slab rows should be checked
  against this when the slab engine is generalized; flagged as
  uncertainty, do not copy `filterLight 0` blindly into `opacity`).
- Slab placement: bottom/top by clicked half; placing a second slab
  into a single-slab cell merges to `double`, which then behaves as a
  full cube (opacity, spawn surface, suffocation) but still drops
  2 slabs and is mined as a slab. Waterlogged single slabs hold water.
- Stairs `shape` is neighbor-derived (corner detection from adjacent
  stairs' facing/half) and updates on neighbor change; collision is
  the two-box L (plus corner variants), not a full cube; upside-down
  (`half=top`) stairs exist. Waterloggable.
- Textures: slab and stairs reuse the single `polished_granite` texture
  on all faces (vanilla models `polished_granite_slab` /
  `polished_granite_stairs` parent the slab/stairs templates with
  `all: polished_granite`). One tile serves cube + slab + stairs.
  Uncertainty: the Faithful sparse clones here contain textures only,
  no models, so model parentage is from vanilla knowledge/Wiki, not
  verified against a local model file. The texture files themselves
  are verified present (see §2).

### 1.6 Interactions summary

| System | Polished granite behavior |
|---|---|
| Fluids | not waterloggable (cube); fluids flow around/over it; no fluid interaction produces or consumes it (contrast stone/cobblestone generators) |
| Fire/lava | not flammable, does not ignite from adjacent lava; item form does not burn as fuel (dropped item entity burns in lava like any item) |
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

- **Nothing named granite at all.** `grep -ri granite crates/` returns
  no code: no `zc:granite`, no `zc:polished_granite`, no slab/stairs,
  no item, no tile, no pack entry. BLOCK-LIST lines 30–31 list
  `granite` and `polished_granite` unmarked (this report studies the
  second; the first is a parallel report). The only mentions are
  forward references in `docs/blocks/PHASE0-FOUNDATION.md:100` and
  `stone.md`.
- **Every system the cube needs already exists and is generic**:
  - Registry: `opaque_cube(key, 1.5, ToolTag::Pickaxe)`
    (`crates/zc-registry/src/builtin.rs:335-349`) gives opacity 15,
    emission 0, face occlusion ALL, `RenderLayer::Opaque`,
    `BlockShape::FullCube`, collision — the exact Minecraft cube row.
    `BUILTIN_COUNT = 125`, ids 0..=124, append-only; next free id is
    125 but five parallel wave reports are competing for the next ids,
    so allocation must come from the single ledger at integration time,
    not be claimed here.
  - Phase-0 props: `BlockProps` (`crates/zc-registry/src/lib.rs:225-281`)
    already has every field this block needs (blast, friction, push,
    ignite/burn, random_tick, gravity, replaceable, map_color, sound,
    tool_tier, requires_correct_tool, drop, spawn_surface,
    sight_opaque). `apply_minecraft_props` (`builtin.rs:701+`) fills
    rows by exact key match; a new key with no match arm silently gets
    `BlockProps::DEFAULT` (blast 0, map_color 0, drop = own key via the
    `p.drop = Some(key)` default at `builtin.rs:707`) — so the match
    arm is mandatory, not optional polish: without it the block would
    be blast-0 (destroyed by any TNT at any range the engine checks)
    and hand-harvestable.
  - Items/mining/loot: `zc-items` `break_ticks` / `can_harvest` /
    `resolve_loot` (`crates/zc-items/src/lib.rs:338-410`) already
    implement the exact formula and the requires-correct-tool gate;
    a self-drop block needs only `drop = Some("zc:polished_granite")`
    (the default) plus a `block_item` row in `ITEMS`
    (`lib.rs:101+`, append-only ids) so the drop key resolves —
    `resolve_loot` returns empty if `item_by_key` misses, which would
    silently eat the drop if the item row is forgotten.
  - Meshing: full-cube path with per-face tile via `tile_for_face`
    (`crates/zc-meshing/src/tiles.rs`); `BUILTIN_TILE_COUNT = 42`
    (tiles 0..=41, 41 assigned + missing), atlas capacity 64 with a
    `u64` untinted mask (`crates/zc-render/src/atlas.rs:32,76`). One
    new tile fits comfortably; the igneous wave as a whole
    (granite/diorite/andesite + 3 polished = 6 tiles) takes the atlas
    to 48/64 — still inside, but this wave is the one that makes the
    atlas-growth item (mask widening) a near-term rather than distant
    problem once slab/stairs reuse is counted as free.
  - Textures: upstream Faithful files verified present at native
    resolution — `~/workspace/faithful-ref/f32/assets/minecraft/textures/block/polished_granite.png`
    (32×32) and the f64 equivalent (64×64). Not yet copied into the
    bundled packs (both packs currently carry 41 tiles, no granite
    family); pack.toml tile table + count comment must be updated in
    both packs, license hygiene as established (only needed tiles,
    credit already in place).
  - Slab shape support (for the family): `BlockShape::SlabBottom/SlabTop`
    exists with meshing extents and physics AABBs
    (`crates/zc-meshing/src/mesher.rs:401-425,713-714`,
    `crates/zc-physics/src/shapes.rs:50-51`), proven by oak slab
    (ids 21/22, tile shared with planks — the exact precedent for
    polished granite slab sharing the cube tile). What does **not**
    exist: `double` slab state/merging, waterlogged slab states,
    clicked-half placement choice in `zc-sim` interaction (placement
    context — clicked face + hit position + player facing — is the
    known pending threading item), and any stairs shape at all
    (`BlockShape` has no stairs variant; no stairs code anywhere in
    `crates/*/src`).
  - Blast: `zc-behavior/src/tnt.rs:99` reads `props.blast_resistance`
    with a `< 100` destructibility gate; per-block ray falloff is still
    TODO engine-wide (stone.md §5.2, partially landed: data yes,
    falloff profile no). Polished granite at 6.0 inherits whatever
    profile stone has — parity with stone, not yet parity with
    Minecraft's falloff.

### 2.2 What is missing

- The block row, item row, tile, and pack entries themselves (above).
- **Granite** (`zc:granite`): without it polished granite is
  unobtainable in survival (no crafting input, no stonecutter input,
  no terrain source, no ocean ruins, no mason). Creative-inventory
  placement would work the day the row lands; survival obtaining is
  gated on the granite report's implementation.
- **Crafting engine**: no recipe system exists (no crafting crate, no
  grid UI logic; `grep` for recipe/crafting across `crates/*/src`
  finds no engine). The 2×2 → 4 recipe, slab 3→6, stairs 6→4 all wait
  on it. This is the same gate oak_planks exposed (log→planks); the
  igneous wave adds three more 2×2 polished recipes and six
  slab/stairs recipes to its requirements list, plus tag ingredients
  are *not* needed here (recipes name granite/polished granite
  directly — simpler than `#minecraft:planks`).
- **Stonecutter**: no block, no UI, no cutting-recipe table. Four
  cutting routes touch this family (granite→polished, granite→polished
  slab/stairs, polished→slab/stairs). Stonecutter is its own block
  report later in BLOCK-LIST order; the recipe data should be recorded
  now so that report inherits it.
- **Stairs engine**: shape enum, two-box (corner: three-box) collision
  + raycast targeting, neighbor-derived `shape` recomputation on
  placement/neighbor change, facing/half placement from player facing
  + clicked half, waterlogging convention. Shared by every stairs
  block (~100 in the full list); polished granite stairs is as good a
  first consumer as any, but it must be built once as a family engine,
  not inside this block.
- **Waterlogging convention**: slab (6 states) and stairs (80 states)
  both carry `waterlogged`; the state-axis-vs-fluid-layer decision is
  still open program-wide and blocks exact state counts for both.
  Interim option used by oak slab (2 states, no waterlogged, no
  double) is a documented deviation, not parity.
- **Double-slab drop ×2**: loot is currently one `(item, count)` from
  `props.drop`; count is fixed 1 in `resolve_loot`'s default arm.
  Double slab needs either a per-state drop count or a loot-table
  entry keyed by state key (`zc:polished_granite_slab/double` style,
  following the key-encodes-properties convention). Small, but it is
  the first place drop *count* varies by state.
- Suffocation, map rendering, note block, audio playback, mason
  trading, ocean-ruin structures: systems absent engine-wide; the data
  row (map_color 10, sound Stone) is recorded now and consumed when
  they land, exactly as stone's row does.

---

## 3. Gap table

Severity: **blocker** = parity impossible until fixed · **major** =
player-visible wrong behavior · **minor** = data/feel detail ·
**none** = already at parity / generic system covers it.

| Property / behavior | Minecraft | Ours today | Severity |
|---|---|---|---|
| Block exists | `minecraft:polished_granite`, 1 state | absent entirely | **blocker** (one row) |
| Hardness / blast | 1.5 / 6.0 | no row; schema + TNT gate ready | none once row lands (falloff profile is engine-wide TODO) |
| Opacity / emission / shape | 15 / 0 / full cube | `opaque_cube` precedent exact | none once row lands |
| Tool / drop | any pickaxe → itself; hand → nothing | `zc-items` gate + loot ready; needs props arm + item row | none once rows land; **major** if props arm forgotten (blast 0, hand-harvest) |
| Mining times | table §1.3 | formula exact in `break_ticks`; copper/netherite tools absent | minor (tool-material wave) |
| Map color | 10 DIRT (151,109,77) | field exists, no maps | minor (record 10, not stone's 11) |
| Sound group | `stone` 1.0/0.8 | `SoundGroup::Stone` exists, no audio engine | minor |
| Texture | Faithful `polished_granite.png` all faces | upstream f32/f64 verified; not in bundled packs, no tile id | **major** (visible; one tile, shared by slab/stairs) |
| Obtaining: crafting 2×2 granite→4 | yes, inventory grid | no granite, no crafting engine | **blocker** (survival) |
| Obtaining: stonecutter 1→1 | yes | no stonecutter block/engine | **blocker** (survival route 2) |
| Obtaining: ocean ruins / mason | yes | no structures/trading | minor (deferred systems) |
| Slab family | 6 states incl. double + waterlogged, drop ×1/×2 | slab shapes exist (oak precedent); no double/waterlogged/clicked-half placement | **major** (family engine) |
| Stairs family | 80 states, neighbor-derived shape, waterlogged | no stairs shape/engine at all | **blocker** (family engine) |
| Wall variant | does not exist | does not exist | none (do not invent) |
| Redstone/piston/fire/falling | ordinary opaque solid, normal push, non-flammable, no gravity | generic paths cover all of it from the data row | none |
| Suffocation / note block | yes / bass drum | no systems | minor |

---

## 4. Parity plan (dependency order)

The cube itself needs **no polished-granite-specific behavior code**.
Steps 1–2 make the block exist and behave; steps 3–5 are the shared
systems that make it obtainable and complete its family. Owner crate
named per step; state/tile/item ids allocated from the single ledger at
integration (parallel wave reports must not each claim id 125 / tile 42).

1. **Registry row + props arm** — owner `zc-registry`
   (`builtin.rs`): append `opaque_cube("zc:polished_granite", 1.5,
   ToolTag::Pickaxe)` (1 new state id), `BUILTIN_COUNT` +1, and an
   `apply_minecraft_props` arm: `blast_resistance 6.0`,
   `map_color 10`, `sound SoundGroup::Stone`, `tool_tier Wood`,
   `requires_correct_tool true`, `drop Some("zc:polished_granite")`
   (explicit even though it equals the default — the arm must exist
   for blast/tier anyway, and explicit drop survives future default
   changes). Everything else stays `BlockProps::DEFAULT`
   (friction 0.6, push Normal, ignite/burn 0, no random tick/gravity/
   replaceable; `spawn_surface`/`sight_opaque` derived true for a full
   opaque cube at `builtin.rs:705-706`). Land together with granite,
   diorite, polished_diorite, andesite, polished_andesite rows in one
   igneous-wave commit so the six identical-except-map-color/texture
   rows are reviewed side by side (map colors: granite/polished 10,
   diorite/polished 14 `QUARTZ`?, andesite/polished 11 — **verify each
   against Wiki in its own report; do not copy 10 across**).
2. **Item row + tile + packs** — owners `zc-items`, `zc-meshing`,
   `zc-render` assets: append `block_item("zc:polished_granite", <id>)`
   (max_stack 64, fuel 0) to `ITEMS`; append tile `POLISHED_GRANITE`
   (next tile id from ledger; `BUILTIN_TILE_COUNT` +1, still ≤64);
   `tile_for_face` arm returning it for all six faces; copy
   `polished_granite.png` from faithful-ref f32/f64 into both bundled
   packs' `tiles/`, add `polished_granite = "tiles/polished_granite.png"`
   to both `pack.toml` `[tiles]`, update the "41 of 42 tiles" header
   counts, no tint entry (pre-coloured), no composite (single source
   texture, unlike grass_side). Creative inventory (`zc-ui` reads
   registry) picks it up automatically — verify it appears.
3. **Granite + crafting** — owners: granite row (its own report),
   crafting engine (new `zc-crafting` or inside `zc-items` — owner
   decision already pending from oak_planks; this block adds
   requirements, not a new decision): shaped 2×2 granite→4 polished
   granite (also fits inventory grid), 3-in-row→6 slab, stair
   pattern→4 stairs (both mirrorings). No tag ingredients needed.
   Until crafting lands, survival obtaining is impossible and the
   block is creative-only — say so in the wave report, do not mark
   `--`.
4. **Slab completion** — owners `zc-registry` (states), `zc-sim`
   (placement), `zc-meshing`/`zc-physics` (already shape-ready),
   `zc-items` (drop count): polished granite slab bottom/top states
   reusing the cube tile (oak-slab precedent), props arm (blast 6.0,
   map_color 10, tier Wood, requires tool, drop
   `zc:polished_granite_slab`, spawn_surface bottom=false/top=true per
   `builtin.rs:786` pattern), item row. Then the shared slab gaps in
   dependency order: clicked-half placement (placement-context
   threading in `zc-sim`), double-slab state + merge-on-place +
   drop ×2 (per-state drop count in loot), waterlogged states
   (program-wide convention decision). Interim bottom/top-only is the
   oak deviation; `--` for the slab waits for double at minimum.
5. **Stairs engine** — owners `zc-registry` (`BlockShape` stairs
   representation + 80-state generation, keys encoding
   facing/half/shape/waterlogged until save v2), `zc-meshing`
   (two/three-box geometry, face culling vs full cubes and other
   stairs), `zc-physics` (multi-box collision + raycast),
   `zc-sim`/`zc-behavior` (placement facing/half, neighbor shape
   recomputation), `zc-items` (item + drop). Build once for all
   stairs; polished granite stairs is a consumer, ideally not the
   first (oak/stone stairs have the same shape with more placement
   history in our world) — but if the igneous wave is where stairs
   land, this block's stairs must not get a bespoke implementation.
6. **Stonecutter recipes data** — owner: future stonecutter engine;
   record now: granite→polished granite ×1, granite→polished slab ×2,
   granite→polished stairs ×1, polished granite→slab ×2,
   polished granite→stairs ×1. (Plus granite→granite slab ×2 / stairs
   ×1 / wall ×1 from the granite report.)

### Tests to add (exact assertions)

- Registry: `zc:polished_granite` def == hardness 1.5, blast 6.0,
  opacity 15, emission 0, `FullCube`, tool Pickaxe, tier Wood,
  requires_correct_tool, map_color **10**, sound Stone, drop
  `zc:polished_granite`, spawn_surface + sight_opaque true; exactly
  1 state for the key; id > 124 (append-only, exact value from ledger).
- Items: `break_ticks` == {hand 150, wooden 23, stone 12, iron 8,
  gold 4, diamond 6}; `can_harvest` false by hand / wooden axe, true
  wooden pickaxe; `resolve_loot` pickaxe → `[(polished_granite, 1)]`,
  hand → `[]`.
- Meshing/packs: `tile_for_face` returns the polished granite tile for
  all six directions; both pack.toml files list the tile and the PNGs
  exist at 32×32 / 64×64; atlas tile count ≤ 64.
- Behavior regressions (generic, assert this block participates):
  piston pushes/pulls it and it counts toward the 12 limit; lever on
  it strongly powers it; adjacent lava does not ignite it (once fire
  exists); TNT destructibility gate treats blast 6.0 same as stone.
- Family (when steps 4–5 land): slab bottom/top/double placement and
  merge, double drop == 2, single drop == 1, hand-mined slab/stairs
  drop nothing; stairs facing/half from placement, corner shape
  transitions inner/outer on neighbor place/remove, waterlogged
  variants hold water; crafting 2×2 granite → exactly 4, slab row →
  6, stair pattern (both mirrors) → 4; stonecutter ratios per §4.6.

---

## 5. Architecture blockers and redesign proposal

The cube fits the current architecture with zero redesign — it is the
second-simplest block shape in the program after stone, and unlike
stone every system it needs (schema, mining, loot, item drops, blast
data) has already landed. The blockers are all around it:

1. **No crafting engine (blocker for survival obtaining).** Already
   exposed by oak_planks; polished granite is the first block whose
   *only* practical survival source is a recipe (stone at least
   generates and drops from fluid generators). Alternatives and owner
   (`zc-items` vs new `zc-crafting`) are the pending oak_planks
   decision; this report adds three shaped recipes + inventory-grid
   2×2 support to its spec and recommends the igneous wave not be
   marked `--` until crafting exists, however complete the rows are.
2. **No stairs shape/engine (blocker for family).** `BlockShape` is a
   closed enum (Empty/FullCube/SlabBottom/SlabTop/NonFull); stairs
   need parameterized multi-box geometry in meshing, physics
   collision, and raycast, plus neighbor-derived state. Recommendation:
   one shared connection/shape engine (stairs + fence + wall + pane
   geometry and neighbor-state derivation), designed once — the
   glass/oak_planks reports reached the same conclusion from other
   directions. Do not add `BlockShape::Stairs` as a one-off without
   the corner-shape state model, or every stairs block re-litigates it.
3. **Waterlogging + double-slab state conventions (major, shared).**
   Slab exact parity is 6 states, stairs 80; our slab precedent is 2.
   The state-axis decision (waterlogged as state property vs second
   fluid layer) and key-encodes-properties convention must be locked
   before family waves allocate hundreds of ids. Polished granite
   slab/stairs should allocate under the locked convention, not
   pre-empt it.
4. **Atlas capacity (minor, approaching).** 42/64 tiles, `u64` tint
   mask. Igneous wave +6 tiles (slab/stairs reuse cube tiles, +0) →
   48/64. No action for this block; schedule mask widening before the
   wood-species/stained waves, as already recorded.
5. **Id allocation contention (process).** Five parallel reports in
   this wave each need state ids, tile ids, and item ids. Append-only
   ids must be assigned once, in one integration commit, from a single
   ledger — no report (including this one) claims a specific next id.

No other redesign. In particular: no terrain change (polished granite
does not generate in pockets), no fluid/redstone/piston change, no
per-block behavior code.

---

## 6. Open questions for the owner

1. **Wave packaging**: land the six igneous cubes (granite, polished
   granite, diorite, polished diorite, andesite, polished andesite) in
   one commit/wave with rows+items+tiles, creative-obtainable
   immediately, survival-obtainable when crafting lands — or hold each
   block until its full obtaining chain exists? Recommendation: one
   wave, honestly labelled creative-only until crafting, `--` withheld.
2. **Crafting engine ownership/timing** (carried from oak_planks):
   `zc-items` extension vs new `zc-crafting`, and does it jump the
   queue ahead of falling-block entity / leaves states now that a
   whole wave's survival obtaining depends on it?
3. **Stairs first consumer**: build the stairs engine against oak or
   stone stairs first (more familiar placement feel to judge), with
   polished granite stairs as a pure data consumer after — or bring
   stairs in with this wave? Recommendation: engine first against one
   material, then all materials are rows.
4. **Double-slab / waterlogged interim**: accept oak-style bottom/top
   only slabs for the igneous wave (documented deviation, no `--`), or
   block the wave on the waterlogging convention? Recommendation:
   accept interim, lock the convention before the *next* family wave.
5. **Explosion drop rule** (carried from stone): Java-modern
   TNT-always-drops vs classic `1/power`. Applies unchanged here.

---

## Estimate

- Polished-granite-specific work: **one registry row + one props arm +
  one item row + one tile + two pack entries + tests** — under an hour
  inside the igneous-wave commit, zero behavior code.
- Shared work it depends on: granite (parallel report, same size),
  crafting engine (the real gate for survival), slab completion
  (double/waterlogged/placement context), stairs engine (largest item,
  shared by ~100 blocks), stonecutter (later block). Once crafting
  lands, the cube is at parity; slab/stairs parity waits on their
  family engines, and `--` should be withheld until then.
