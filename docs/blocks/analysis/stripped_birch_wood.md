# stripped_birch_wood — deep analysis

Block-by-block parity programme. This is the stripped,
grain-on-all-faces form of the birch log family. The family spec
and generation plan live in `birch_log.md`, the stripped-log delta
in `stripped_birch_log.md`, and the unstripped wood-form delta in
`birch_wood.md`. This file verifies only what is specific to
`stripped_birch_wood`: map colour, obtaining routes, appearance,
and the current implementation at HEAD `ea10d2b`.

Headline: **map colour 2 SAND on all three axes is verified, and
the implemented block is now materially correct** — states, item,
fuel, texture, placement, stripping target, leaf anchoring, drop,
planks recipe, and the 4 stripped logs → 3 stripped wood recipe
row all exist. The remaining block-specific problem is not the
row: one-key `craft_first` always chooses birch planks before the
4→3 recipe, so that crafting route is unreachable through the
current UX. The survival ingredient source also remains absent
because birch leaves, sapling growth, and birch terrain generation
do not exist yet.

## 1. Minecraft spec

### 1.1 Identity and row

`minecraft:stripped_birch_wood` is a rotated pillar with
`axis ∈ {x, y, z}`, default `axis=y`. The pale stripped-birch
grain texture appears on **all six faces**; unlike
`stripped_birch_log`, the faces perpendicular to the axis do not
show ring/end-grain caps. Axis remains real state because it
controls placement orientation and grain direction.

Family-standard properties from `birch_log.md` §1:

- hardness **2.0**, blast resistance **2.0**;
- axe-fastest, but no correct-tool requirement; drops itself by
  hand on every axis, with no Fortune/Silk Touch change;
- opaque full cube, filterLight 15, emission 0, full collision
  and selection shape, stack 64;
- sound group `wood`, note-block instrument bass, friction 0.6,
  push reaction NORMAL, opaque redstone conductor, suffocating,
  mob-spawn surface;
- tags include `birch_logs`, `logs`, `logs_that_burn`, and
  `mineable/axe` [tag list still to verify against Mojang tag
  data; the structured dump carries no tags];
- flammability ignite **5** / burn **5**, furnace fuel **300
  ticks**, and smelting produces **1 charcoal**;
- leaf-decay anchor through `#logs`, regardless of species or
  axis.

Placement axis follows the clicked face: top/bottom → `y`,
north/south → `z`, east/west → `x`. One item represents all
three axes, and breaking any axis drops that same item. Mining
times follow the hardness-2.0 log family: hand 60 ticks, wooden
axe 30, stone axe 15, iron axe 10, diamond axe 8.

### 1.2 Map colour — verified 2 on all axes

**`stripped_birch_wood` axis=x, axis=y, and axis=z are all map
colour 2 SAND.**

The Minecraft Wiki map-colour table lists birch **Stripped Wood**
under `2 SAND` without an axis qualifier. The only birch log-family
entry under `14 QUARTZ` is the unstripped **Birch Log side**. That
distinction is the whole trap:

| State | Map colour |
|---|---:|
| `birch_log axis=y` | 2 SAND |
| `birch_log axis=x/z` | 14 QUARTZ |
| `stripped_birch_log`, any axis | 2 SAND |
| `birch_wood`, any axis | 2 SAND |
| **`stripped_birch_wood`, any axis** | **2 SAND** |

There is no lying-axis QUARTZ state once the white bark has been
removed. Provenance remains Wiki-based because minecraft-data
does not carry map colours; a Mojang data-generator/registration
pull would be the definitive confirmation. Nothing in the current
evidence supports 14 for this block.

### 1.3 Obtaining

There are two survival production routes:

1. **Axe-strip placed `birch_wood`** → `stripped_birch_wood`,
   preserving axis, costing 1 axe durability, irreversible, with
   no item drop. Axe use on already-stripped wood is a no-op.
2. **Craft 4 `stripped_birch_log` in a shaped 2×2 grid** →
   **3 `stripped_birch_wood`**. The ingredient is exact species
   and exact form: mixed log/stripped-log inputs, another species,
   or birch wood itself do not satisfy it. The inventory grid is
   sufficient; no crafting table is required. Because the recipe
   is shaped, a 1×4 line must refuse in a real grid.

Trees do not generate stripped birch wood. It is crafted and/or
stripped from crafted birch wood. Any structure-palette use is a
structure-scoping **[verify]**, not a row requirement.

### 1.4 Consuming recipes and tag consumers

- **1 stripped birch wood → 4 birch planks**, shapeless and
  species-exact. Any of the four birch forms yields birch planks,
  never oak planks. Structured recipe dumps flatten the
  `#birch_logs` ingredient and may list only `birch_log`; the
  any-form behaviour is Wiki/tag semantics.
- Generic `#logs` consumers accept it: campfire/soul campfire
  log slots and the smoker's four-log ingredient.
- Furnace fuel is 300 ticks; smelting yields charcoal.
- It is **not** a substitute for `stripped_birch_log` in the
  species/form-exact birch hanging-sign or birch-shelf recipes.
  Those require stripped log, not stripped wood.

## 2. ZaCraftntion today

### 2.1 States, descriptor, and map colour

The birch family occupies states **221–232**. Stripped wood is
descriptor form 3 with axis order `[231, 230, 232]`, i.e.

- **230** = `zc:stripped_birch_wood`, axis=y;
- **231** = `zc:stripped_birch_wood/axis_x`;
- **232** = `zc:stripped_birch_wood/axis_z`.

All three are `opaque_cube(…, 2.0, ToolTag::Axe)`, and
`STRIPPED_BIRCH_WOOD = 230`.

The birch descriptor row is:

```text
map_inner: 2
map_bark: 14
map_wood: 2
sound: Wood
in_logs_tag: true
planks_yield: 4
```

For form 3, both `log_map_color` and the key-based props override
fall through to `map_inner`, yielding **2 for 230, 231, and 232**.
The older birch props prefix arm also returns 2 whenever the key
contains `stripped`, so all three paths agree for this block.
That agreement is correct, but birch alone cannot prove the
form-3 branch is semantically distinct: `map_inner` and
`map_wood` are both 2 here. The useful anti-clone contrast is
lying `birch_log` = 14 versus lying stripped birch wood = 2.

Other final props are also correct: blast resistance 2.0, Wood
sound, ignite/burn 5/5, opaque full-cube collision/spawn/sight
defaults, and no correct-tool gate. The default drop key strips
the `/axis_*` suffix, so every axis drops
`zc:stripped_birch_wood`.

### 2.2 Item, loot, appearance, and generic machinery

The wave-16 item fix landed. `ITEMS` now contains
`fuel_block("zc:stripped_birch_wood", STRIPPED_BIRCH_WOOD, 300)`:
a stack-64 block item pointing at axis=y state 230 with fuel 300.
Therefore mining any axis resolves through `resolve_loot` to one
stripped-birch-wood item instead of dropping nothing. The guard
test `every_log_form_and_recipe_key_resolves_to_item` covers this
form's base key and every recipe result/ingredient/group key,
although it does not pin birch-specific values or behaviour.

Appearance is correct at tile-selection level. The birch
`LOG_TILES` row is `[85 end, 86 bark, 87 stripped end, 88 stripped
side]`; generic meshing treats form 3 as both stripped and wood,
suppresses end faces, and selects stripped-side tile **88 on all
six faces**. Faithful `stripped_birch_log.png` is bundled in both
32x and 64x packs. Minecraft likewise reuses stripped-log side
grain for stripped wood, so no dedicated tile is missing.
Lying-axis grain UV rotation remains absent, shared pillar debt.

Generic machinery also covers the block:

- sim placement rewrites axis from the clicked face while
  preserving species/form;
- `stripped_form` maps birch wood 227/228/229 → stripped wood
  230/231/232 with axis preserved, and returns `None` for form 3;
- leaves anchor through `is_log` plus `in_logs_tag: true`;
- creative inventory hides axis variants semantically through
  `log_family`, exposing the axis=y form once.

The strip interaction itself still lives in the viewer and only
inside the survival branch. Survival axe-stripping therefore
works with durability cost, but creative axe-stripping does
nothing, whereas Minecraft strips in Creative without durability
cost. This is shared composition debt, not a birch row error.

### 2.3 Recipes: data correct, one route unreachable

Both relevant recipe rows exist and resolve:

- `BIRCH_LOGS ×1 → 4 zc:birch_planks`, with stripped birch wood
  in the species-exact group;
- `ingredients: [("zc:stripped_birch_log", 4)] →
  3 zc:stripped_birch_wood`, `needs_table: false`.

The count model enforces exact species/form and result count;
mixed 2 log + 2 stripped log cannot satisfy the exact ingredient.
What it cannot express is the shaped 2×2 arrangement, so a future
grid/chooser must still reject a 1×4 line unless shape data is
added.

Reachability is the live gap. `RECIPES` places every planks recipe
before every 4→3 wood recipe, and `craft_first` returns the first
match in the applicable table pass. Both birch planks and stripped
birch wood are `needs_table: false`. Holding four stripped birch
logs therefore crafts one log into four birch planks first;
repeated one-key crafting never presents the stripped-wood recipe.
The recipe is present as data and would be executable by a grid or
chooser, but it is unreachable through the current crafting UX.
Faking `needs_table: true` would be wrong: Minecraft allows the
2×2 recipe in the inventory grid, and the table-first pass would
also change priority at tables.

### 2.4 Survival source and shared consumers

The ingredient loop is still open. There are no birch leaves,
birch sapling growth stalls at stage 1 because only oak has a
tree placer, and terrain generation produces oak trees rather
than birch forest/old-growth/forest-mix birch. Consequently,
stripped birch logs and birch wood have no normal survival source
yet; stripped birch wood is obtainable only from creative-placed
or otherwise externally supplied family blocks. This is inherited
family work, but it determines whether the block is honestly
survival-obtainable.

Shared consumers remain absent or data-only:

- no furnace, so fuel 300 is recorded on the item but charcoal
  smelting cannot run;
- no fire engine for ignite/burn 5/5;
- no campfire, soul campfire, or smoker to consume `#logs`;
- no note-block instrument field for bass, and no audio consumer
  for the Wood sound group;
- explosion loot does not yet implement Minecraft's 1/power drop
  decay;
- no birch-specific tests pin map colour, tile choice, strip
  axis, drop, recipe exactness, or recipe priority. The generic
  key-resolution guard is valuable but does not replace those
  assertions.

## 3. Gap table

| # | Area | Minecraft | ZaCraftntion today | Severity |
|---|---|---|---|---|
| 1 | Map colour | **2 SAND, all axes** | **Correct**: 230/231/232 all resolve to 2 | None; pin with test |
| 2 | States/item/drop | 3 axes, one stack-64 item, self-drop | Correct; item fuel 300 | None |
| 3 | Appearance | stripped grain ×6 | Tile 88 ×6; lying UV rotation absent | Low, shared |
| 4 | Axe-strip source | birch wood → stripped wood, same axis; creative too | Survival generic strip works; creative does nothing | Low–Medium, shared |
| 5 | 4 stripped logs → 3 | shaped 2×2, inventory-legal, player chooses | Exact-count row exists but planks-first makes it one-key-unreachable; shape unmodelled | **High for crafting parity** |
| 6 | Planks recipe | 1 form → 4 birch planks | Correct and reachable | None |
| 7 | Survival ingredient source | birch trees/saplings | No birch leaves, growth, or terrain source | High for loop, family work |
| 8 | Fire/fuel/charcoal/campfire/smoker/bass | consumers exist | Data partly present; engines/blocks absent | Low, shared systems |
| 9 | Tests | — | Generic key guard only; no stripped-birch-wood assertions | Medium |

## 4. Parity plan

No new states, tiles, items, or recipe rows are needed for this
block. The remaining work is reachability, tests, and inherited
systems.

1. **Resolve recipe choice.** Land a crafting grid/recipe chooser,
   or get an explicit owner priority decision for one-key crafting:
   planks-first with 4→3 documented unreachable, wood-first (both
   reachable by count, but surprises planks crafters at ≥4 logs),
   or hold `--` until the chooser. Apply the decision uniformly to
   all species. Add shaped-recipe data when the grid lands so
   2×2 passes and 1×4 refuses.
2. **Add exact birch assertions.**
   - Registry props and `log_map_color`: 230/231/232 → **2**;
     contrast 222/223 lying birch log → 14.
   - `tile_for_face`: tile 88 on all six faces for each of
     230/231/232; no stripped-end tile 87.
   - Drop/loot: each axis → one `zc:stripped_birch_wood` item;
     item points at 230, stack 64, fuel 300.
   - Strip: 227→230, 228→231, 229→232; axe on 230/231/232 is a
     no-op. Pin creative behaviour separately once strip moves
     out of the survival-only viewer path.
   - Placement: clicked top/bottom → 230, east/west → 231,
     north/south → 232.
   - Recipes: 4 stripped birch logs → 3 stripped birch wood;
     negatives for 3 logs, 2 log + 2 stripped log, 4 birch logs
     (birch wood instead), and another species. One stripped
     birch wood → 4 birch planks and not oak planks. Pin the
     §4.1 priority behaviour explicitly.
   - Oak leaves beside stripped birch wood compute distance 1.
3. **Close the survival source in family waves**: birch leaves,
   sapling tree growth, and birch terrain/biome generation.
   Stripped birch wood needs no separate generator; it follows
   from obtainable birch logs/wood.
4. **Shared cleanup when those systems land**: move strip to a
   sim use-on-block path including Creative, add lying-grain UV
   rotation, descriptor-drive or delete stale per-species props
   arms, and wire furnace/fire/campfire/smoker/note-block
   consumers. None should be faked as birch-specific code.
5. **`--` scope**: reasonable once exact assertions land and the
   recipe is either reachable or the owner explicitly accepts
   planks-first unreachability as recorded debt. Survival source
   and shared consumers can remain recorded deferrals only by
   explicit owner call; otherwise the block is row-correct but
   not yet survival-loop complete.

## 5. Architecture blockers and owner questions

- **B1 — recipe choice/shape**: count recipes plus one-key
  `craft_first` cannot represent player choice or shaped 2×2
  arrangement. This is now the principal blocker for the crafting
  route; the block data itself is complete.
- **B2 — birch survival loop**: leaves + growth + terrain are
  family prerequisites. No stripped-wood-specific architecture is
  required.
- **B3 — shared composition/rendering**: viewer-side survival-only
  stripping and lying-pillar UV rotation.
- **B4 — shared consumers**: furnace/charcoal, fire, campfire/
  smoker, note-block instrument/audio, explosion drop decay.
- **Q1**: Recipe priority now, or hold `--` for grid/chooser?
- **Q2**: Accept Wiki provenance for map 2 all axes, or require a
  Mojang registration-data confirmation before `--`? The current
  implementation already encodes 2/2/2, so confirmation would not
  change code unless it contradicted the Wiki table.
- **Q3**: May `--` precede the birch survival source and shared
  consumers as recorded deferrals, consistent with sibling log
  forms?

## Uncertainty flags

- Map colour **2 on all axes**: Wiki map-colour table lists birch
  Stripped Wood under 2 SAND unqualified and only Birch Log side
  under 14 QUARTZ; sibling analyses cross-check the same result.
  Minecraft-data carries no map colours, so Mojang registration
  data remains the definitive provenance upgrade.
- Any-form → birch planks and `#logs` consumers: Wiki/tag
  semantics; structured dumps flatten tag ingredients.
- Tag list, structure-palette use, sound/bass/flammability/fuel/
  charcoal: family-standard Wiki semantics, consistent across the
  birch analyses; exact tag membership still needs Mojang tag data
  if tags become executable rather than descriptive.

## Size estimate

**XS** for this block: exact assertions plus the already-shared
recipe-priority decision. No allocation or data-row work remains.
The larger costs are the crafting grid/chooser and the birch
survival loop, both inherited systems rather than
stripped-birch-wood work.
