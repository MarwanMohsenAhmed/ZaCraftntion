# Block analysis: `copper_grate` (`minecraft:copper_grate` → `zc:copper_grate`)

Status: **studied; concurrent parent wave audited** (this report changed no
code, BLOCK-LIST, or commits).

Sources, in priority order:

1. Structured dumps: `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json`
   and `items.json`, cross-checked against `1.21.11`.
2. Minecraft Wiki semantics for transparency, waterlogging, oxidation,
   waxing/scraping, lightning, crafting, and stonecutting.
3. Current ZaCraftntion tree: `crates/zc-registry/src/builtin.rs`,
   `crates/zc-items/src/lib.rs`, `crates/zc-meshing/src/tiles.rs`,
   `crates/zc-behavior/src/redstone.rs`, and bundled Faithful tiles.

Headline: the four unwaxed oxidation stages landed concurrently as states
848/852/856/860 with correct hardness 3.0, blast 6.0, stone-tier pickaxe
gate, stack-64 self-drop items, and Faithful tiles in both packs. But they
landed through `opaque_cube`, which makes the grate's defining property
false: Minecraft copper grate is a **transparent full-collision cube** with
`filterLight 0`, cutout holes, no redstone conduction, and no mob spawning
on top; ours has opacity 15, full face occlusion, opaque render layer,
default spawn surface, and opacity-derived redstone conduction. The tile
itself is roughly half transparent pixels, so the current row renders and
lights like a solid copper block with a grate picture, not a grate. The
family is also only half allocated: Minecraft has 8 blocks × 2 waterlogged
states = 16 states; ours has 4 unwaxed dry states, no waxed variants, no
waterlogging, no oxidation tick, no wax/scrape use actions, and no recipe
or stonecutter route.

---

## 1. Minecraft spec

### 1.1 Identity, states, family

| Property | Value |
|---|---|
| Registry name | `minecraft:copper_grate` |
| 26.1 block id / states | 1065; states 27047–27048 (**2**) |
| 1.21.11 block id / states | 1063; states 26845–26846 (2) |
| State property | `waterlogged` bool only |
| Default | not waterlogged |
| Item | `minecraft:copper_grate`, stack 64 |
| Family | 4 oxidation stages × waxed/unwaxed = **8 blocks**, each × waterlogged = **16 states / 8 items** |
| Family members | `copper_grate`, `exposed_`, `weathered_`, `oxidized_`, and `waxed_` forms of all four |
| Support / gravity | none; full cube, floats without support |
| Renewable | yes, through copper mining/smelting |

Oxidation stage and wax are separate block identities, not state
properties. Only waterlogging is a state bit. This matters for allocation:
a descriptor should model `(form = grate, stage 0..3, waxed bool,
waterlogged bool)`, shared with copper block/cut/chiseled/bulb/door/etc.,
rather than treating each grate as an unrelated cube.

### 1.2 Numeric and behavioural properties

| Property | Minecraft value |
|---|---|
| Hardness | **3.0** |
| Blast resistance | **6.0** |
| Tool | pickaxe-efficient |
| Harvest gate | **stone tier or better**: stone/copper/iron/diamond/netherite pickaxe; wooden/golden pickaxe and hand drop nothing |
| Drop | itself when harvested correctly, including waxed/stage identity |
| Emission | 0 |
| Light filtered | **0**; sky/block light passes with only normal distance falloff |
| Transparent | yes; see-through perforations |
| Collision / outline | full 1×1×1 cube; perforations are visual, entities/projectiles do not pass through |
| Face occlusion | does not occlude neighbouring faces like an opaque cube |
| Redstone | **non-conductor**; does not relay strong/weak power |
| Mob spawning | mobs cannot spawn on top |
| Flammable | no |
| Friction | default 0.6 |
| Push reaction | normal movable; sticky piston can pull it |
| Waterlogging | yes; can contain a water source in the same cell |
| Sound | copper-family sound `[verify exact sound group]` |
| Map colour | stage-dependent copper colours `[verify table]`; do not clone one colour across stages |
| Note-block instrument | `[verify]`; no instrument field exists yet |

Adjacent grates with identical oxidation and wax state are invisible when
viewed through one another in vanilla. That is a family/state-keyed culling
rule, not ordinary opaque-face culling: same stage+wax neighbours should
not draw the shared internal grate faces, while different stage/wax
neighbours remain distinguishable. Waterlogged identity should not change
the grate-face identity except for the contained water rendering `[verify]`.

### 1.3 Obtaining

- Crafting table: **4 copper blocks of the same oxidation/wax form in a
  diamond pattern → 4 copper grates of that form**. Stage/wax must match;
  mixed-stage inputs do not produce a grate.
- Stonecutter: **1 copper block → 4 copper grates** of the same form.
  This is the efficient route and is a separate system dependency.
- Waxing recipe: grate + honeycomb → waxed grate of same stage. The same
  conversion can be done by using honeycomb on a placed grate.
- Trial chambers generate waxed copper grates; structure generation is a
  consumer, not a substitute for crafting.
- Behind the recipe: copper ingots do not exist yet in ZaCraftntion, nor
  does smelting raw copper/copper ore into ingots, nor the 9-ingot copper
  block recipe. The concurrently landed copper block rows therefore do not
  yet make grates survival-obtainable.

### 1.4 Oxidation, waxing, scraping, lightning

Copper grate uses the shared copper weathering system:

- Unwaxed grates oxidize randomly through normal → exposed → weathered →
  oxidized. Oxidation is neighbour-aware in vanilla: nearby copper at
  lower/higher stages changes the probability, so isolated blocks and
  large copper builds age differently. Exact constants and the
  Manhattan-distance neighbour scan must be pinned from decompiled/Mojang
  data before implementation; do not invent a flat random chance.
- Waxed grates never oxidize.
- Honeycomb used on an unwaxed grate converts it to the waxed form at the
  same stage, preserving waterlogged state.
- Axe used on a waxed grate removes wax only, preserving stage and
  waterlogged state.
- Axe used on an exposed/weathered/oxidized unwaxed grate scrapes it back
  exactly one stage. Axe on normal unwaxed grate does nothing special.
- Lightning deoxidizes struck/nearby unwaxed copper according to the shared
  copper lightning rule; waxed grates are immune. Exact radius/probability
  belongs to the copper-family/lightning wave `[verify]`.
- These are use-on-block actions with durability/sound/particle feedback.
  They must share the general held-item use seam with axe stripping, hoe
  tilling, shovel paths, shears, flint and steel, and door toggling; a
  grate-only viewer hack would repeat the Creative axe-strip bug class.

### 1.5 Waterlogging

- A grate placed into water, or bucketed with water, becomes waterlogged:
  the same cell contains a water source while retaining full collision.
- Contained water flows out through faces according to normal waterlogging
  rules, can be removed by bucket, and interacts with lava as contained
  water rather than turning the grate itself into stone/cobblestone.
- Piston movement strips waterlogging in vanilla waterlogged-block
  behaviour `[verify grate-specific]`.
- The grate is not a fluid-pass-through block in the sense of an open
  channel: waterlogging is the mechanism. Claims that water simply flows
  through a dry grate should not be implemented without decompiled/Wiki
  confirmation.

---

## 2. ZaCraftntion today

### 2.1 What landed concurrently

At analysis time the parent wave had already added:

- States: `COPPER_GRATE = 848`, `EXPOSED_COPPER_GRATE = 852`,
  `WEATHERED_COPPER_GRATE = 856`, `OXIDIZED_COPPER_GRATE = 860`,
  interleaved with copper block/cut/chiseled rows.
- Definitions: all four use `opaque_cube(..., 3.0, ToolTag::Pickaxe)`.
- Props: a generic `_ if key.contains("copper")` arm sets blast 6.0,
  map colour 15, `SoundGroup::Metal`, `ToolTier::Stone`, and
  `requires_correct_tool = true`.
- Items: stack-64 block items for all four unwaxed stages.
- Tiles: `copper_grate` tile 376, exposed 380, weathered 384, oxidized
  388; Faithful 32x/64x PNGs are bundled and manifest entries exist.

Correct already: hardness, blast, pickaxe tag, stone-tier gate, self-drop
identity for the four unwaxed stages, stack size, and tile sourcing.

### 2.2 Identity errors in the landed row

`opaque_cube` hardcodes:

- `opacity: 15` — Minecraft is 0. A grate roof/wall currently blocks sky
  and block light completely.
- `face_occlusion: ALL` — neighbouring block faces behind/inside a grate
  run are culled as if the grate were solid, and grate-to-grate internal
  faces follow opaque-cube rules rather than same-form invisibility.
- `render_layer: Opaque` — the Faithful tile has 495/1024 transparent
  pixels at 32x (2270/4096 at 64x). In the opaque layer those holes do not
  behave as cutout transparency.
- Default props leave `spawn_surface: true`; Minecraft grates are
  spawn-proof on top.
- Redstone conduction is derived from full-cube + opacity in
  `zc-behavior/src/redstone.rs`, so the grate currently relays power like
  stone. Minecraft grate is explicitly non-conducting. This is the same
  derived-conductor defect recorded for glowstone/leaves/lamp family and
  argues for an explicit conductor/emission profile on `BlockProps`.
- Generic copper props set map colour 15 for every stage. Exposed,
  weathered, and oxidized copper have different map colours; the arm also
  sweeps copper ore/raw copper block if key matching is not narrowed by
  earlier exact arms. Pin per-stage colours before calling the row exact.
- Sound is generic Metal. Copper has dedicated sound behaviour `[verify]`;
  at minimum record it rather than silently treating Metal as parity.

The fix is not a multi-box model: vanilla grate geometry is a full cube
with a cutout texture. It needs a transparent-full-cube definition
(opacity 0, no face occlusion, cutout layer, full collision), like glass
but with pickaxe/stone-tier harvesting and copper props. That makes this
cheaper than pane/fence/stairs: no connection solver and no union shape.

### 2.3 Missing family and systems

1. **Waxed variants absent** — 4 blocks/items/tiles. Faithful waxed tiles
   reuse the same stage artwork in vanilla `[verify pack naming]`; do not
   assume new art is needed, but registry/item identity is required.
2. **Waterlogged states absent** — allocation decision is append-only.
   Existing dry states 848/852/856/860 can remain the dry defaults, with
   wet counterparts appended later, but save/replay/key encoding must know
   the pairing. Better: land a copper descriptor now that records
   stage/wax/waterlogged axes even if wet states are allocated in the
   waterlogging wave.
3. **Oxidation absent** — props do not set `random_tick`, and
   `zc-behavior::random_tick` dispatch has no copper arm. The whole copper
   family needs one weathering engine, not grate-specific timers.
4. **Use actions absent** — no honeycomb item, no wax/scrape seam, no axe
   interaction beyond log stripping. Lightning/weather systems also absent.
5. **Recipe chain absent** — no copper ingot, no furnace/smelting, no
   copper block crafting recipe, no grate recipe, no stonecutter. Landed
   rows are creative/give-only in survival.
6. **Copper descriptor absent** — block/cut/chiseled/grate stages are
   separate hand rows with a substring props arm. Oxidation transitions,
   waxing, scraping, recipes, map colours, and stonecutter outputs all
   need the same `(form, stage, waxed)` table; substring matching will
   silently misclassify future copper forms (bulb/door/trapdoor/bars).
7. **Instrument/conductor identity fields absent** — shared schema gaps;
   conductor must be explicit data, instrument must not be derived from
   sound group.

---

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Dry unwaxed states | 4 stages | 4 landed | OK |
| Waxed states/items | 4 | absent | High |
| Waterlogged | 8 wet states | absent | High |
| Hardness/blast | 3.0 / 6.0 | 3.0 / 6.0 | OK |
| Harvest | stone+ pickaxe | stone-tier gate | OK |
| Opacity | 0 | 15 | **Identity bug** |
| Render | cutout holes | opaque | **Identity bug** |
| Face occlusion | none / same-form culling | ALL | High |
| Redstone | non-conductor | conducts via opacity derivation | High |
| Spawn on top | no | default yes | Medium |
| Oxidation | neighbour-aware random tick | none | High |
| Wax/scrape | honeycomb/axe use | none | High |
| Lightning deoxidize | yes, unwaxed only | none | Medium |
| Crafting | 4 copper blocks → 4 grates | none | High |
| Stonecutter | 1 copper block → 4 grates | none | Medium |
| Survival source | copper ingot chain | raw copper dead-ends | High |
| Map colours | per stage | all 15 | Medium |
| Tiles | Faithful stage tiles | bundled 32x/64x | OK |

---

## 4. Implementation plan (dependency order)

1. **XS identity fix (`zc-registry`)** — replace `opaque_cube` for the four
   grates with a transparent full-cube definition: opacity 0, emission 0,
   face occlusion NONE, cutout layer, full collision, hardness 3.0,
   pickaxe. Set `spawn_surface = false`. Add pin tests for opacity,
   occlusion, render layer, gate, blast, and drop identity. Verify in the
   block preview that holes are see-through and light passes.
2. **Explicit redstone non-conduction (`zc-registry` + `zc-behavior`)** —
   add conductor/emission profile data to `BlockProps` (shared with
   glowstone, glass, leaves, lamp, pane) instead of deriving conduction
   from opacity. Test lever → grate → lamp/wire does not relay, while
   ordinary opaque copper block still conducts.
3. **Copper descriptor (`zc-registry`)** — one table keyed by form
   (block/cut/chiseled/grate first) × stage × waxed, carrying state ids,
   item keys, tiles, map colours, and transition targets. Replace the
   substring copper props arm with descriptor-driven props. Allocate the
   4 waxed grate blocks/items; reuse stage tiles if Faithful/vanilla
   confirms identical artwork.
4. **Recipes (`zc-items`)** — copper ingot item first (furnace wave), then
   9 ingots → copper block, 4 same-form copper blocks → 4 grates per
   stage/wax, and grate + honeycomb → waxed grate. Shaped-pattern limits
   of the current recipe system must be recorded if the diamond pattern
   cannot be expressed exactly; do not fake it as shapeless without
   labelling the deviation. Stonecutter route waits for stonecutter.
5. **Weathering engine (`zc-behavior`)** — random-tick copper oxidation
   with vanilla neighbour-aware probability, descriptor transition
   preserving waterlogged state, waxed immunity, and replay-deterministic
   RNG. Pin constants from decompiled data; test isolated vs clustered
   copper statistically and stage progression order.
6. **Use-on-block seam (`zc-sim` + items)** — honeycomb waxing and axe
   scraping through the shared held-item interaction path, with durability,
   sneak-bypass rules, Creative behaviour, and waterlogged preservation.
   Lightning deoxidization joins when weather/lightning lands.
7. **Waterlogging allocation** — append wet states for all 8 grate forms
   under the family-wide waterlogging convention shared with slab/stairs/
   pane/rail/door. Placement into water, bucket fill/empty, contained-water
   flow, lava interaction, and piston stripping must land together.
8. **Same-form culling (`zc-meshing`)** — family-keyed internal-face
   culling for identical stage+wax grates, shared with glass/pane/bars
   culling work. Visual verdict on Marwan's Vega run: grate floor over a
   light source, grate wall against sky, mixed-stage wall.

---

## 5. Owner questions / decisions

- Land the XS transparency/conduction fix immediately, or hold grates until
  the copper descriptor wave? Recommendation: fix identity now; an opaque
  grate teaches wrong light/redstone behaviour to every test built on it.
- Allocate waterlogged grate states with the copper family, or wait for the
  global waterlogging convention? Recommendation: descriptor records the
  axis now; allocate wet states only with the shared convention.
- `--` criteria: recommended held until transparency + non-conduction +
  waxed forms + oxidation/wax/scrape + recipe chain land. Waterlogging and
  stonecutter can be recorded deferrals only if Marwan accepts
  creative/survival-partial parity; otherwise they block `--` too.
- Exact map colours, sound group, instrument, oxidation constants, and
  lightning radius/probability are `[verify]` against Mojang/decompiled
  data before implementation, not guessed from the dump.
