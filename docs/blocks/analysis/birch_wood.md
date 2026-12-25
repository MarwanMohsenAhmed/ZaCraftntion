# birch_wood — deep analysis

Block-by-block parity programme. This is the wood
(bark-on-all-faces) form of the birch log family; the family spec
and generation plan live in `birch_log.md`, the stripped-log delta
in `stripped_birch_log.md`, and the wood-form map-colour correction
in `oak_wood.md`. This file verifies only what is wood-specific —
map colour, the 4→3 recipe, appearance/strip behaviour — against
the current implementation. Sources: Minecraft Wiki `Wood`
infobox and crafting section (checked 2026-12-25), `birch_log.md`
§1 (minecraft-data Java 26.1 family row), our code at HEAD
`b82881d` (registry 302 states, tiles 112/256).

Headline: **the placed block is correct, including
`map_wood: 2` constant on all axes, and the 4 birch logs → 3
birch wood recipe row exists — but birch wood is still not a
usable survival item.** None of the four birch log-family forms
has an `ITEMS` row, so the recipe ingredient and result do not
resolve, mining drops nothing, and the species-exact planks recipe
cannot consume birch forms either. This is not birch-only: the
same 24 item rows are missing for birch, jungle, acacia, cherry,
dark oak, and mangrove. Even after that fix, one-key
`craft_first` reaches birch planks before birch wood, so the
4→3 recipe remains unreachable through the current crafting UX.

## 1. Minecraft spec (wood-specific, confirmed)

### 1.1 Row

`minecraft:birch_wood` is a rotated pillar with
`axis ∈ {x, y, z}`, default `axis=y`, and the white birch bark
texture on **all six faces**. Unlike `birch_log`, the faces
perpendicular to the axis do not show end-grain caps. Axis is
still real state: placement orientation follows the clicked face
(top/bottom → y, north/south → z, east/west → x), bark grain
rotates with it, and axe-stripping preserves it.

Family-standard properties (`birch_log.md` §1.1, §1.4):
hardness **2.0**, blast resistance **2.0**, axe-fastest but no
correct-tool requirement, drops itself by hand on any axis,
opaque full cube, filterLight 15, emission 0, stack 64, sound
wood, note-block bass, friction 0.6, push NORMAL, opaque
redstone conductor, suffocates, mob-spawn surface. Tags include
`birch_logs`, `logs`, `logs_that_burn`, and `mineable/axe`.
Flammability ignite 5 / burn 5, furnace fuel 300 ticks
(1.5 items), smelts to charcoal. Silk Touch and Fortune do not
change the self-drop.

### 1.2 Map colour — `map_wood: 2`, constant

**Birch wood is 2 SAND on all three axes.** The Minecraft Wiki
`Wood` infobox lists one map colour per wood species; for birch
that value is `2 SAND`. That single-value listing is the
wood-form rule: wood does not inherit the log's axis function.

The contrast inside the birch family is the trap:

| State | Map colour |
|---|---|
| `birch_log axis=y` | 2 SAND (end grain) |
| `birch_log axis=x/z` | 14 QUARTZ (white bark) |
| `stripped_birch_log`, any axis | 2 SAND |
| **`birch_wood`, any axis** | **2 SAND** |
| `stripped_birch_wood`, any axis | 2 SAND |

So the descriptor needs three values for birch —
`map_inner: 2`, `map_bark: 14`, `map_wood: 2` — even though
`map_wood` happens to equal `map_inner`. Deriving wood from
bark would paint lying birch wood 14; deriving it from inner
would accidentally work for birch but fail cherry/pale/acacia
(`oak_wood.md` §1.2). The explicit `map_wood` field is therefore
correct design, and birch's value **2 is verified**, not a
placeholder. The remaining uncertainty is provenance only:
Wiki-sourced, because the structured dump carries no map
colours; a Mojang data-generator pull would be the definitive
confirmation.

### 1.3 Recipes

| Recipe | Shape | Result |
|---|---|---|
| 4 `birch_log` → `birch_wood` | shaped 2×2 | **3** `birch_wood` |
| 4 `stripped_birch_log` → `stripped_birch_wood` | shaped 2×2 | **3** `stripped_birch_wood` |
| 1 birch log form → `birch_planks` | shapeless | 4 `birch_planks` |

- The 4→3 ingredient is **exact species and exact form**:
  four unstripped birch logs. Two logs + two stripped logs,
  birch mixed with another species, or birch wood itself craft
  nothing. There is no reverse recipe; conversion is one-way
  and lossy (4 logs → 3 wood → 12 planks, versus 16 planks
  directly), so wood is a building block, not storage.
- 2×2 means the inventory grid is sufficient; no crafting table
  is required. It is shaped, so a 1×4 line must refuse in a
  real grid.
- Any of the four birch forms yields birch planks, never oak
  planks. The any-form half is Wiki/tag semantics; structured
  recipe dumps flatten the tag and list the plain log.
- Axe-use on placed birch wood produces stripped birch wood,
  same axis, one durability, irreversible, no drop. Use beats
  placement; sneaking does not prevent stripping.
- `#logs` consumers accept birch wood: campfire, smoker, and
  leaf-decay anchoring. No species-exact consumer names
  birch wood itself; hanging signs take stripped birch *log*.
- Natural generation: trees generate birch log, never birch
  wood. Wood is crafted, then optionally stripped. Structure
  palettes using birch wood specifically remain **[verify]** at
  structure scoping and are not a row blocker.

## 2. ZaCraftntion today (HEAD `b82881d`)

### 2.1 What is correct

- **States and descriptor row**: birch family states are
  221–232; wood form 2 is `[228, 227, 229]` in descriptor
  axis order x/y/z, i.e. **227 = axis=y, 228 = axis=x,
  229 = axis=z**. Keys are `zc:birch_wood`,
  `zc:birch_wood/axis_x`, and `zc:birch_wood/axis_z`, all
  `opaque_cube(…, 2.0, ToolTag::Axe)`. `BIRCH_WOOD = 227`.
- **Map colour correct in the final props**: descriptor row is
  `map_inner: 2, map_bark: 14, map_wood: 2`.
  `log_map_color` returns `map_wood` for form 2 regardless of
  axis, and `apply_minecraft_props` finishes with the
  descriptor-authority override `log_map_color_for_key`, so
  registry props for 227/228/229 are all **2**. The older birch
  prefix arm still computes lying unstripped forms as 14 before
  that override; it is dead logic for map colour, not a live
  wrong value, but it is exactly the duplication that can drift.
- **Other props**: blast 2.0, Wood sound, ignite/burn 5/5 from
  the birch arm; opaque/full-cube/collision/spawn-surface/
  sight-opaque from the cube defaults; no correct-tool gate.
  Default drop key is the base key before `/`, so all three
  axes intend to drop `zc:birch_wood`. The intention is right;
  §2.2 is why it still produces nothing.
- **Appearance**: `LOG_TILES` birch row is
  `[end 85, side 86, stripped_end 87, stripped_side 88]`.
  Generic meshing sets `wood = form >= 2`, suppressing end
  faces, so birch wood renders bark tile 86 on all six faces;
  stripped birch wood renders stripped-side tile 88 on all six.
  Faithful `birch_log.png` is bundled in both 32x and 64x
  packs. Minecraft also reuses the log bark texture for wood,
  so no dedicated wood tile is missing. Lying-axis bark-grain
  UV rotation is still absent (shared pillar debt).
- **Placement, strip, anchor, creative list**: sim placement
  rewrites axis from the clicked face while preserving form;
  viewer axe-strip uses generic `stripped_form` (227→230,
  228→231, 229→232); leaves anchor through `is_log` +
  `in_logs_tag`; creative inventory hides axis variants
  semantically via `log_family`, showing the axis=y state once.
  Strip still lives in the viewer and only inside the survival
  branch, so creative axe-stripping does nothing — shared
  composition debt, not birch-specific.

### 2.2 The blocking gap: no birch family items

`crates/zc-items/src/lib.rs` has **no `ITEMS` rows** for
`zc:birch_log`, `zc:stripped_birch_log`, `zc:birch_wood`, or
`zc:stripped_birch_wood`. Oak, pale oak, and spruce families
have their four `fuel_block(…, 300)` rows; birch, jungle,
acacia, cherry, dark oak, and mangrove have none — **24 missing
rows** in total. Nothing generates item rows from the block
registry or `WOOD_SPECIES`; `item_by_key` searches only the
hand-maintained `ITEMS` table.

Consequences for birch wood specifically:

1. **The 4→3 recipe cannot fire.** The recipe row itself is
   present and data-correct —
   `ingredients: &[("zc:birch_log", 4)]`, `result_count: 3`,
   `needs_table: false` — but `craft_first` resolves the
   ingredient with `item_by_key("zc:birch_log")`, gets `None`,
   and skips the recipe. The result key is equally unresolved.
   A partial fix is dangerous: adding only the ingredient item
   would let `craft_first` consume four logs and then return
   `None` at `item_by_key(recipe.result)?`. All four family
   rows must land atomically.
2. **Mining drops nothing.** `resolve_loot` follows the props
   drop key `zc:birch_wood` into `item_by_key`, gets `None`,
   and returns an empty loot vec on every axis. Same for the
   other three birch forms.
3. **Planks recipe is dead for birch.** `BIRCH_LOGS` correctly
   lists the four forms and feeds `zc:birch_planks`, but every
   group member is unresolved, so no birch form can be consumed
   to craft planks. Birch planks remain obtainable only because
   the planks item row itself exists.
4. **No survival stack, fuel, or hotbar placement.** Without an
   item definition there is no stack-64 block item, no
   `fuel_ticks: 300`, and nothing for `sync_hotbar` to mirror
   into a placeable state. Creative inventory can still place
   the block state directly, which masks the gap in creative
   testing.

Root cause is architectural, not a typo in one row: block
states, descriptor rows, recipe groups, and recipe rows were
added by the species-adder path, while item rows remained a
separate manual table with no cross-check. The test suite has
no birch-family assertions and no “every recipe/drop key
resolves” invariant, so six species shipped with dead recipes
while all tests stayed green.

### 2.3 Recipe reachability and shape

Even with item rows added, the current one-key crafting cannot
reach birch wood. `RECIPES` order puts all planks recipes —
including `BIRCH_LOGS ×1 → 4 birch_planks` — before the
4→3 wood recipes, and `craft_first` returns the first matching
recipe. Both are `needs_table: false`, so the table-first pass
does not separate them. Holding four birch logs and pressing
craft consumes one log into four planks; repeated presses never
accumulate the four-log ingredient. The recipe comment already
documents this as accepted debt pending a grid/chooser.

The count-based model does enforce exact species+form and
result count 3, and mixed 2+2 inputs refuse by construction.
What it cannot express is the shaped 2×2 arrangement: once a
grid exists, a 1×4 line must refuse. Faking
`needs_table: true` would be wrong twice — Minecraft crafts
this in the inventory grid, and the table-first pass would make
wood pre-empt planks at tables.

### 2.4 Survival source and shared consumers

- **Ingredient source absent**: no birch leaves, birch sapling
  stalls at stage 1 (only oak grows), terrain generates oak
  trees only, and there is no birch forest / old-growth /
  forest-mix generation. So even after the item fix, birch logs
  are creative/`setblock`-only and the recipe has no survival
  input. This is the family loop gap from `birch_log.md`, not
  wood-specific, but it decides whether the block is honestly
  survival-obtainable.
- **Shared consumers absent**: no furnace (fuel 300 cannot be
  recorded until the item row exists; charcoal smelting has no
  engine), no fire engine for the 5/5 data, no campfire/smoker,
  no note-block instrument field. Explosion drop decay
  (Minecraft 1/power) is the shared explosion-parity gap.
- **No tests name birch wood**: map constant, bark-all-faces,
  axis drop, strip target, recipe exactness, and item existence
  are all unasserted.

## 3. Gap table

| # | Gap | Minecraft | Ours | Severity |
|---|---|---|---|---|
| 1 | Birch family item rows | 4 block items, stack 64, fuel 300 | **absent** (24 rows across 6 species) | **High** — recipe, loot, planks, fuel all dead |
| 2 | 4 logs → 3 wood reachability | player chooses in grid | row present, item-unresolved, then planks-first unreachable | **High** for survival use |
| 3 | Recipe shape | shaped 2×2, inventory-legal | exact count only; no arrangement model | Medium — grid/chooser system |
| 4 | Survival ingredient source | birch trees / sapling growth | no birch leaves, growth, biome, or terrain trees | High for loop, family waves |
| 5 | Map colour | 2 constant, all axes | **correct**: descriptor + override; stale prefix arm underneath | Low — drift risk only |
| 6 | Bark all faces | bark ×6, grain along axis | bark tile ×6 ✓, UV rotation ✗ lying | Low–Medium, shared |
| 7 | Strip / placement / anchor | §1.3 | generic ✓; strip viewer-side, survival-only | Low, shared composition debt |
| 8 | Fire / fuel / charcoal / campfire / smoker / bass | consumers exist | odds data only; fuel blocked on item row | Low, shared systems |
| 9 | Tests | — | no birch-family assertions; no key-resolution invariant | Medium — this is how gap 1 shipped |

## 4. Parity plan (delta only)

No new states or tiles. The block row, descriptor row, tiles,
recipe rows, and generic machinery already exist.

1. **Append the missing item rows atomically.** For birch:
   `fuel_block` rows for log/stripped-log/wood/stripped-wood,
   each fuel 300, mapped to the axis=y states
   221/224/227/230. Append-only item ids; never insert into
   the middle of `ITEMS`. Strongly recommend landing all
   **24 rows** (birch, jungle, acacia, cherry, dark oak,
   mangrove) in the same change — the other five species have
   the identical dead-recipe/dead-loot bug, and fixing birch
   alone recreates the asymmetry. Size **XS data**.
2. **Add the invariant that prevents recurrence** (the actual
   fix): a test asserting every `WOOD_SPECIES` form's base key
   resolves via `item_by_key` to a block item pointing at that
   form's axis=y state with fuel 300 — or, broader and better,
   every recipe ingredient/result key and every builtin props
   drop key resolves. The species-adder script should also
   emit item rows, but the test is what makes omission
   impossible to ship silently again.
3. **Decide recipe priority with the owner** (inherited,
   still open): planks-first with wood one-key-unreachable
   until grid/chooser (current documented debt), wood-first
   (both reachable — planks at 1–3 logs, wood at ≥4 — but
   surprises planks-crafters), or hold `--` until the chooser.
   Do not use the `needs_table: true` hack. Shape fidelity
   (reject 1×4) lands with the grid engine either way.
4. **Land birch assertions**: map colours 227/228/229 → 2 via
   both registry props and `log_map_color`; contrast pins
   birch log 221 → 2, 222/223 → 14, stripped wood
   230/231/232 → 2; `tile_for_face` bark tile 86 on all six
   faces × three axes, stripped-side 88 ×6 for stripped wood;
   drop of 228/229 resolves to the `zc:birch_wood` item;
   strip 229 → 232 (axis=z kept); recipe 4 birch logs →
   3 birch wood consuming exactly 4; negatives 3 logs,
   2 log + 2 stripped, 4 spruce logs (→ spruce wood, never
   birch), 4 stripped → stripped wood not birch wood;
   1 birch wood → 4 birch planks and not oak planks; priority
   behaviour pinned to the §6 decision; oak leaves beside
   birch wood at distance 1.
5. **Cleanup, non-blocking**: delete or descriptor-drive the
   per-species props prefix arms so map colour has one source
   (the birch arm's lying-14 value is currently overridden,
   not live); fix the stale `log_map_color` doc comment, which
   still describes the pre-`map_wood` rule. Lying-bark UV
   rotation and viewer→sim strip migration are shared waves.
6. **`--` scope**: item rows + invariant test + recipe
   reachable under the chosen priority rule (or owner accepts
   planks-first unreachability as recorded debt). Survival
   ingredient source, fire/furnace/campfire, and UV rotation
   are recorded shared/family deferrals — but note the
   ingredient source is what makes the recipe survival-real,
   so `--` before birch leaves/growth/terrain should be an
   explicit owner call, not a default.

## 5. Architecture blockers

- **B1 (manual item table, root cause)**: `ITEMS` is a second
  hand-maintained registry keyed by string, with no compile-
  or test-time link to `WOOD_SPECIES`, `RECIPES`, or props
  drop keys. Six species of dead content shipped green. Fix
  is the §4.2 invariant test (and ideally species-adder
  emitting item rows); a generated item table is possible
  later but append-only ids make the test the safe first step.
- **B2 (recipe choice)**: count-based recipes + one-key
  `craft_first` cannot represent player choice between
  1 log → planks and 4 logs → wood. Real fix is crafting
  grid UI / recipe chooser; until then ordering decides which
  recipe is unreachable at ≥4 logs.
- **B3 (survival loop, inherited)**: birch leaves + sapling
  growth + birch terrain (`birch_log.md` §4 steps 3–4).
  Birch wood inherits the missing ingredient; nothing
  wood-specific to build.
- **B4 (shared, pre-existing)**: lying-pillar UV rotation;
  strip in viewer not zc-sim and survival-only; fire/furnace/
  campfire/smoker consumers; props prefix arms duplicating
  descriptor data. Data fields already landed with the row.
- Non-blockers checked: state space (302/65536), atlas
  (112/256), save palette (slash keys), lighting/physics
  (opaque cube), creative-inventory variant hiding (semantic,
  already correct for 228/229).

## 6. Open questions for owner

1. Land all 24 missing family item rows in one change
   (recommended), or birch only with this block's marking?
2. Recipe priority: planks-first with wood unreachable until
   chooser/grid (current debt), wood-first, or hold `--`
   until the chooser exists? Applies to all species at once.
3. `--` for birch_wood once items + tests land, with survival
   ingredient source as recorded deferral, or hold until
   birch leaves/growth/terrain close the loop?
4. Descriptor-driven props now (deletes the stale birch arm
   and its five siblings) or keep arms + anti-clone pins?

## Uncertainty flags

- Map constant 2: Minecraft Wiki `Wood` infobox single-value
  listing, consistent with `birch_log.md` §1.2 map-art
  cross-check (birch wood under 2 SAND, log side 14 QUARTZ).
  Dump carries no map colours; Mojang data-generator pull is
  the definitive confirmation. Our implementation already
  encodes 2/2/2, so a flip would be a one-field data change.
- 4→3 recipe and exact-form ingredient: Wiki crafting section
  + `birch_log.md` dump-verified family spec. Planks from
  wood/stripped forms: Wiki/tag semantics (dump flattening).
- Sound wood / bass / 5/5 / fuel 300 / charcoal: Wiki-generic
  log-family rules, consistent across family analyses.
- Birch wood in structure palettes: [verify] at structure
  scoping; tree generation never produces it (certain).

## Size estimate

**XS** for the block itself: 4 item rows (24 for the systemic
fix) + invariant test + birch assertions; zero new states,
tiles, or code paths. The costs are the §6 recipe-priority
decision and the inherited birch survival loop, not the row.
The placed block — states, `map_wood: 2`, bark-all-faces,
strip, anchor — is already at parity; what is missing is the
item that makes it obtainable.
