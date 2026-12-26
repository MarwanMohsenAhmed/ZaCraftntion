# cut_copper — deep analysis and exact-parity plan

Status: studied. Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Oxidation" / "Cut Copper" (accessed 2026-12-26), and the current
ZaCraftntion code cited inline. No ids are claimed by this
document; allocation is the parent's to serialise.

## 0. Verdict in one paragraph

Cut copper is absent entirely — no state, item, tile, or recipe —
and it is not one cube but the proving case for the whole copper
oxidation family: **8 blocks** for this shape alone (4 oxidation
stages × waxed/unwaxed, each a separate block id with 1 state),
inside a family of well over a hundred copper blocks (block, cut,
chiseled, grate, bulb, door, trapdoor, bars, chain, lantern,
chest, stairs, slabs, lightning rod) that all share one ageing
engine. The static row is trivial and dump-verified (3.0/6.0,
stone-tier pickaxe gate, opaque cube, stack 64, self-drop,
Faithful tiles present for all 4 stages in both packs); the
identity is the **random-tick oxidation algorithm with its
neighbourhood slowdown** (a lone block fully oxidizes in ~67
minutes of loaded time; a solid roof takes days, because fresher
neighbours within Manhattan distance 4 suppress ageing), plus
waxing with honeycomb and axe-scraping, neither of which has a
seam here yet (no honeycomb item, no bees, no use-on-block
generalisation — axe strip is still viewer-side and Creative-
broken). It is also survival-unreachable today: no copper ingot
item and no furnace, so the 4-copper-block → 4-cut-copper recipe
cannot even resolve. Landing an inert orange cube would fake
parity; `--` is recommended held until oxidation + wax/scrape +
the ingot chain land.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:cut_copper`, block + item, stack 64 | data (26.1 block 1016) |
| Block states | **1** (no properties; 26.1 state 25318) — oxidation stage and wax are separate blocks, not state | data |
| Family | exposed (1015) / weathered (1014) / oxidized (1013) cut copper + 4 waxed counterparts = 8 blocks, 8 items, 4 tiles (waxed reuses stage tile) | data + Wiki |
| Hardness / blast | 3.0 / 6.0, identical at every stage and waxed | data + Wiki |
| Luminous / opacity | emission 0, `filterLight` 15 (fully opaque) | data |
| Collision / shape | full cube, suffocating | data `boundingBox: block` |
| Waterloggable / flammable | no / no, does not catch fire from lava | Wiki |
| Map colour | stage-dependent `[verify table]`: fresh copper is orange-family, oxidized is teal-family; do not clone one value across stages | Wiki `[verify]` |
| Note-block instrument | trumpet family by stage (trumpet / trumpet_exposed / trumpet_weathered / trumpet_oxidized), waxed keeps stage instrument — recorded in `note_block.md` | Wiki |
| Sound group | `copper` dedicated type | Wiki |
| Push reaction | normal (movable, sticky-pullable) | Wiki general |
| Renewable | yes via copper farming (drowned / copper golem era sources) — consumers, not block | Wiki |

### 1.2 Breaking, tools, drops

- **Stone pickaxe or better harvests** (`incorrect_for_wooden_tool`
  material in the dump; `harvestTools` lists stone, copper, iron,
  diamond, netherite pickaxes). Wooden/golden/hand/wrong tool:
  breaks, drops nothing. Same gate as copper ore — not the
  any-pickaxe gate most decorative cubes have; cloning the
  stone-bricks row would be wrong.
- Drops **itself at its current stage/wax** — mining an oxidized
  or waxed block preserves that exact variant in the item. No
  loot roll, no XP.
- Explosion drop decay and Silk/Fortune: no effect beyond the
  shared explosion-decay system (self-drop either way).

### 1.3 Obtaining

- Crafting: **4 copper blocks → 4 cut copper** (2×2,
  inventory-legal, `needs_table: false`), and the same recipe
  stage-for-stage for exposed/weathered/oxidized inputs. Waxed
  variants: shapeless cut copper + honeycomb, or wax in place
  (below). Stonecutter: 1 copper block → 1 cut copper (and
  stage equivalents) — stonecutter absent here.
- Copper block itself is 9 copper ingots; ingots come from
  smelting raw copper / copper ore (0.7 XP). The whole chain is
  the prerequisite; there is no shortcut recipe.
- Generation: trial chambers contain cut copper in all stages
  (waxed oxidized in the decorative palette) — structure system,
  deferred; do not fake with terrain scatter.

### 1.4 Oxidation — the identity

Java algorithm (Wiki "Oxidation", decompiled constants):

- Only **random ticks** age copper; weather, water, and sky light
  play no part. Waxed blocks never age and are ignored by the
  neighbour check.
- On a random tick, an unwaxed block first rolls
  **64/1125 ≈ 5.69%** to enter "pre-oxidation". A block receives
  a random tick on average every ~1,365 game ticks at
  `randomTickSpeed 3` (3 samples per 16³ section per tick — the
  same sampler `zc-sim` already runs).
- In pre-oxidation it scans all **unwaxed copper blocks within
  Manhattan (taxicab) distance 4** — every copper shape counts
  toward every other (block, cut, chiseled, stairs, slabs, door,
  trapdoor, bars, chain, grate, bulb, lantern, chest, lightning
  rod). If any neighbour is at a **lower** oxidation stage,
  ageing is blocked outright. Otherwise the chance is scaled by
  `((higher + 1) / (higher + same + 1))²` where *higher*/*same*
  count neighbours at higher/equal stage; the unaffected stage
  additionally multiplies by **0.75**.
- Consequences to pin as acceptance numbers: a lone block
  advances a stage every ~20–23 minutes of loaded time and is
  fully oxidized in **~67 minutes** on average; one same-stage
  neighbour quarters the rate, four same-stage neighbours cut it
  to 1/25 — a solid copper roof takes days of play. This
  neighbourhood term is the behaviour players actually see;
  a flat per-block probability would be observably wrong.
- Oxidized is terminal. Stage is preserved through mining,
  pistons, and placement; only the three interactions below
  change it.

### 1.5 Waxing, scraping, lightning

- **Honeycomb use** on any unwaxed stage → waxed variant of that
  stage, consuming one honeycomb; sparkle particles. Crafting
  shapeless with honeycomb gives the same result.
- **Axe use**: on waxed → unwaxed same stage (honeycomb not
  returned); on unwaxed exposed/weathered/oxidized → one stage
  back per use; on unaffected unwaxed → nothing. Costs 1 axe
  durability per scrape in Survival, free in Creative — the same
  contract as log stripping, and the same seam.
- **Lightning**: a strike on unwaxed copper resets the struck
  block to unaffected, then makes 3–5 random walks of 1–8 steps
  through nearby copper, scraping one stage per landed step.
  Waxed blocks are immune. (Lightning rod is the usual target;
  recorded here because cut copper roofs are the visible case.)
- Advancements "Wax On" / "Wax Off" hook these interactions —
  consumer, deferred with the advancement system.

## 2. Current ZaCraftntion behaviour

- **Absent.** No `zc:cut_copper` (or any stage/waxed variant) in
  `crates/zc-registry/src/builtin.rs`, no item in
  `crates/zc-items`, no tile registered in
  `crates/zc-meshing/src/tiles.rs`. The only copper present is
  ore/raw: `copper_ore` 803, `deepslate_copper_ore` 804,
  `raw_copper_block` 805 (wave 36), and raw copper dead-ends
  there (see `copper_ore.md`).
- **No copper ingot, no furnace, no honeycomb, no bees** — every
  obtaining route is blocked upstream, not at this block.
- **Random-tick infrastructure exists and is the right shape:**
  `BlockProps.random_tick` (`zc-registry/src/lib.rs:267`) plus
  the caller-seeded sampler and dispatch in
  `crates/zc-behavior/src/lib.rs:545` (leaves, sapling, farmland,
  wheat, grass arms). There is no oxidation arm and no
  neighbourhood-scan helper; the Manhattan-4 scan is new work
  (bounded: 129 cells, but it runs per pre-oxidation roll, so it
  must early-exit on the first lower-stage neighbour).
- **No use-on-block seam.** Axe stripping is viewer-side and does
  nothing in Creative (known bug); honeycomb waxing and axe
  scraping need the same generalised seam as strip/till/path/
  bone-meal, with sneak-bypass. Landing scrape as another
  viewer special case would deepen the known debt.
- **No `SoundGroup::Copper`**, no `instrument` field on
  `BlockProps` (trumpet stages unrecordable, shared with note
  block), no tag system for "is copper / oxidation stage of"
  queries — the neighbour scan needs a descriptor, not key
  string matching.
- Faithful tiles **are present**: `cut_copper.png`,
  `exposed_cut_copper.png`, `weathered_cut_copper.png`,
  `oxidized_cut_copper.png` verified in both f32/f64 clones
  (64 copper tiles total upstream). Atlas headroom is fine at
  373/1024 tiles; the family needs 4 tiles for this shape.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | Block family absent: 8 blocks/items, 4 tiles | identity | S (descriptor rows) |
| 2 | Oxidation engine absent: 64/1125 pre-roll, Manhattan-4 scan, lower-stage block, `((h+1)/(h+s+1))²`, 0.75 unaffected factor | identity | M (one behaviour module, shared by ~15 shapes) |
| 3 | Wax/scrape interactions absent; no honeycomb item, no use-on-block seam | identity | M (seam shared with strip/till) |
| 4 | Survival chain absent: copper ingot + furnace + 4→4 recipe (+ stonecutter route) | high | furnace wave |
| 5 | Stone-tier gate (not any-pickaxe) + stage map colours `[verify]` + `SoundGroup::Copper` | data | XS |
| 6 | Lightning de-oxidation walks | low | with weather/lightning system |
| 7 | Trial-chamber generation, advancements, trumpet instrument | deferred consumers | — |

## 4. Dependency-ordered plan

1. **Descriptor first, rows second.** One copper-family table in
   `zc-registry` (shape × stage × waxed → state, tile, map
   colour, instrument) so the neighbour scan, wax/scrape, and
   recipe generation all read the same source. Cut copper is the
   cheapest proving shape (full cube, no facing/lit state);
   bulb/door/grate reuse the table later. Allocate all 8 cut
   variants together — allocating fresh-only now and stages
   later would scatter the family across the append-only id
   space.
2. **Static rows + items + tiles** (4 tiles, waxed reuses),
   stone-tier gate, self-drop, `SoundGroup::Copper`, stage map
   colours verified against the generator before pinning.
3. **Oxidation behaviour module** in `zc-behavior`: random-tick
   arm, pre-roll 64/1125, Manhattan-4 scan with early exit,
   exact probability formula, stage-advance edit. Acceptance
   tests: lone block mean stage time, lower-stage neighbour
   blocks ageing, same-stage suppression factor, waxed ignored
   both as subject and neighbour, oxidized terminal. Seeded RNG
   so the tests are deterministic, per house rules.
4. **Use-on-block seam** (shared wave): honeycomb wax + axe
   scrape arms with durability/Creative rules matching log
   stripping; fix Creative strip in the same seam rather than
   copying its bug.
5. **Ingot chain**: copper ingot item + furnace smelting row +
   9⇄1 copper block + 4→4 cut recipes per stage + shapeless
   waxing recipes. Until this lands the family is creative-only,
   which must be stated, not hidden.
6. Deferred with named owners: stonecutter route, lightning
   walks, trial chambers, advancements, trumpet instrument
   field.

## 5. Owner questions

- Land the full 8-variant cut family in one wave (recommended;
  descriptor makes stages nearly free) or fresh-only first?
- Oxidation pacing verdict is Marwan's on his machine: the
  ~67-minute lone-block figure is Minecraft-exact, but whether
  that *feels* right in ZaCraftntion sessions is a playtest call,
  not a data call. Do not silently speed it up.
- `--` criteria: recommended held until oxidation + wax/scrape +
  ingot chain land; the cube row alone is an unobtainable,
  never-ageing block, which is the opposite of this block's
  identity.
