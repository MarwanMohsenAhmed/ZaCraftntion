# dark_oak_wood — deep analysis

Block-by-block parity programme. This is the wood (bark-all-faces)
form of the dark oak log family; the family spec and the degenerate
map-colour proof live in `dark_oak_log.md`, the stripped-log delta in
`stripped_dark_oak_log.md`, and neither is re-derived here. This file
verifies only what is wood-specific — map colour 26 on every axis,
the 4→3 recipe, appearance/strip behaviour — against the landed
wave-12 implementation. Sources: minecraft-data Java 26.1 local dump
(blocks/items/recipes, verified by direct read for this file),
Minecraft Wiki via `dark_oak_log.md` §1, our code at HEAD `b82881d`
(registry 302 states, tiles 112/256). Headline: **map 26 everywhere
is correct and structurally cannot drift** — descriptor
`map_inner = map_bark = map_wood = 26`, the props arm is a flat
`p.map_color = 26`, and the descriptor key-override agrees, so no
axis/form branch can produce anything else; dark oak is also the one
species untouched by the wave-12 `map_wood` correction that
invalidated `spruce_wood.md` §1.2. The real gap is elsewhere and
bigger than this block: **the dark_oak log family has no item rows**
— `zc:dark_oak_wood` (and log/stripped/stripped-wood) exist as block
states, recipe ingredients, and drop keys, but no `ItemDef` was ever
appended, so mining drops nothing, both recipes are dead, and
`/give` cannot resolve them. The same hole covers birch, jungle,
acacia, cherry, and mangrove families (24 missing items): the
species-adder script's item anchor silently stopped matching after
`cargo fmt` wrapped its target line, and its other edits masked the
no-op.

## 1. Minecraft spec (wood-specific, confirmed)

### 1.1 Row

`minecraft:dark_oak_wood`, block id 77, states 219–221,
`axis ∈ {x,y,z}` default y (dump-verified by direct read:
hardness **2.0**, resistance/blast **2.0**, `mineable/axe`,
filterLight 15, emission 0, opaque, stack 64, drop item 178 =
dark_oak_wood). No correct-tool requirement: drops itself by hand
(hand 60 ticks, wooden axe 30, diamond axe 8, as dark_oak_log).
Silk/Fortune no effect. Defining trait vs dark_oak_log: **bark
texture on all six faces**, no end-grain caps. Axis is still real
state: placement orientation (clicked face: top/bottom→y,
north/south→z, east/west→x), and which stripped state axe-stripping
produces. Breaking any axis drops the one dark_oak_wood item. Tags:
`dark_oak_logs`, `logs`, `logs_that_burn`, `mineable/axe` (Wiki tag
table via `dark_oak_log.md` §1). Sound generic wood (dark oak has no
species sound type), note-block bass, friction 0.6, push NORMAL,
opaque redstone conductor, suffocates, mob-spawn surface.
Flammability ignite 5 / burn 5, fuel 300 ticks, smelts to charcoal,
JE no-direct-lava-ignition quirk. ⚠ Wiki-generic log rules; the dump
carries none of these fields.

### 1.2 Map colour — 26 on all axes, all forms (verified)

Dark oak is the degenerate species (`dark_oak_log.md` §1.2, verified
there three ways): **26 COLOR_BROWN for log axis=y, log axis=x/z,
stripped log, wood, and stripped wood** — the only overworld log
whose top/bark pair collapses. The Wiki map-colour table lists
"Dark Oak (Planks, Log, Stripped Log, Wood, Stripped Wood, …)"
under 26 with **no "(side)" qualifier** — contrast "Spruce Log
(side)" under 26 with its top under 34 — and the Log infobox gives
dark oak a single 26 where every other species gets a pair. For
this block specifically that means wood is 26 axis=y, 26 axis=x,
26 axis=z: there is no axis function to get wrong, and the
wave-12 `map_wood` discovery (wood form is a per-species constant
underivable from inner/bark — acacia 21, cherry 43, pale 11) is a
no-op here because all three constants coincide at 26. Clone traps
are numeric only: oak arm gives 13/34 (both wrong), spruce arm
gives 34 stripped/y (wrong) with lying 26 right by coincidence —
the dangerous half-pass — and planks-copy gives 26, the right
answer for the wrong reason (dark_oak_planks is also 26). ⚠
Wiki-sourced — dump has no map colours; a Mojang data-generator
pull would settle it definitively, but three independent Wiki
listings agree and no source conflicts.

### 1.3 Recipes — 4→3 dump-verified, planks-out Wiki

| Recipe | Shape | Result |
|---|---|---|
| 4 dark_oak_log → dark_oak_wood | 2×2 `[[141,141],[141,141]]` | **3** dark_oak_wood |
| 4 stripped_dark_oak_log → stripped_dark_oak_wood | 2×2 `[[154,154],[154,154]]` | **3** stripped_dark_oak_wood |
| 1 dark_oak_wood → dark_oak_planks | shapeless ⚠ | 4 dark_oak_planks |

- Both 4→3 recipes verified by direct read of 26.1 `recipes.json`
  for this file (item ids resolved: dark_oak_log 141,
  dark_oak_wood 178, stripped log 154, stripped wood 165).
  Ingredient is **exact form + exact species**: 2 logs + 2 stripped
  craft nothing; 2 dark oak + 2 oak craft nothing; wood is not an
  ingredient (no uncrafting; 4 logs → 3 wood → 12 planks vs 16
  direct, so wood is a building block, not storage compression).
  2×2 means inventory-grid legal, no table required.
- ⚠ Planks row: dump lists only dark_oak_log → 4 planks; wood/
  stripped variants are Wiki-sourced (known dump tag-flattening,
  `dark_oak_log.md` §1.3).
- Other consumers: campfire (3× `#logs`) and smoker (4× `#logs`)
  accept dark_oak_wood as a generic log; no species-exact consumer
  names it (hanging sign and shelf take stripped *log* 154, not
  wood — dump-verified shapes in the table above's sibling rows).
  Charcoal smelting is the furnace consumer.
- Axe-strip: axe-use on placed dark_oak_wood (any axis) →
  stripped_dark_oak_wood, **same axis**, 1 durability, irreversible,
  no drop; use beats placement, sneaking does not prevent it.
  Second production path for stripped wood besides the recipe.
- Natural generation: **none**. Wood/stripped-wood never generate
  in dark oak trees (2×2 trunk is dark_oak_log) or, ⚠ [verify] at
  structure scoping, woodland mansions (documented palette is
  logs/planks/stripped beams). Crafted, stripped-into, or creative
  only. Sapling growth outputs dark_oak_log, never wood — and
  dark oak is MegaOnly, so even that needs the 2×2 placer.

## 2. ZaCraftntion today (HEAD `b82881d`, post wave 12 part 2)

The family landed in wave 12 as descriptor data. Verified in tree:

- **States**: form 2 of the dark_oak descriptor row
  (`builtin.rs` `WOOD_SPECIES`, states
  `[[270,269,271],[273,272,274],[276,275,277],[279,278,280]]`,
  axis order x/y/z), i.e. **275 = axis=y, 276 = axis=x,
  277 = axis=z**; keys `zc:dark_oak_wood`,
  `zc:dark_oak_wood/axis_x`, `zc:dark_oak_wood/axis_z`, all
  `opaque_cube(…, 2.0, ToolTag::Axe)`. `DARK_OAK_WOOD` const = 275.
- **Map 26 correct three times over**: descriptor row
  `map_inner: 26, map_bark: 26, map_wood: 26` with per-form
  `log_map_color` (form 2 → `map_wood`); props prefix arm
  (`builtin.rs:1602`, blast 2.0, flat `p.map_color = 26`, Wood
  sound, ignite/burn 5/5); and `log_map_color_for_key` descriptor
  override at the end of `apply_minecraft_props`. Every branch of
  every encoding yields 26, so the duplicated-logic drift risk
  that `spruce_wood.md` gap 5 flags for other species is
  **unobservable for dark oak** — a test asserting 26 on all 12
  family states pins the spec, but no plausible edit breaks it
  silently. This is the one species where the pre-`map_wood`
  axis-rule implementation was also already right.
- **Appearance correct**: meshing `LOG_TILES` dark_oak row
  `[end 101, side 102, stripped_end 103, stripped_side 104]`,
  `TILE_NAMES[101..104]` = dark_oak_log_top / dark_oak_log /
  stripped_dark_oak_log_top / stripped_dark_oak_log (verified by
  direct read); generic arm `wood = form >= 2` suppresses end
  faces, so dark_oak_wood renders bark tile 102 on all six faces,
  stripped wood tile 104 on all six. Faithful `dark_oak_log.png`
  bundled (verified `faithful-32x` tiles; no dedicated wood
  texture exists in Minecraft either).
- **Placement/strip/anchor generic**: sim clicked-face axis via
  `log_family`/`log_family_state`; viewer axe-strip via
  `stripped_form` (form 2 → form 3 same axis) — but strip sits
  inside the survival path, so **creative axe-stripping does
  nothing** (Minecraft strips in Creative at no durability cost;
  recorded in `stripped_oak_log.md`, applies to all species);
  leaves anchor via `is_log` + `in_logs_tag: true`. Creative
  inventory hides axis variants semantically (log axis ≠ y),
  showing the axis=y state once — placeable from creative today.
- **Recipes present as data**: `DARK_OAK_LOGS` any-of group →
  4 dark_oak_planks (`zc-items` line 626, species-exact, never
  oak); 4× `zc:dark_oak_log` → 3 `zc:dark_oak_wood` and
  4× stripped → 3 stripped wood (lines 734–746, exact-key
  ingredients, `needs_table: false`), landed wave 12 part 2 for
  all nine species. Placed after planks recipes, so one-key
  `craft_first` picks planks first — documented owner decision,
  wood one-key-unreachable while ≥1 log held, pending grid/
  chooser. That is the known priority collision, not new here.
- **⛔ Item rows missing — the live bug.** `ITEMS` in `zc-items`
  contains **no** `zc:dark_oak_log`, `zc:stripped_dark_oak_log`,
  `zc:dark_oak_wood`, or `zc:stripped_dark_oak_wood` row (grep
  verified; only planks fuel 300 and sapling fuel 100 exist).
  Root cause: `/tmp/add_species.py` inserted item rows by
  replacing the single-line anchor
  `fuel_block("zc:stripped_spruce_wood", …)`; after the first
  species batch, `cargo fmt` wrapped that anchor across lines, so
  every later run's item insertion silently no-opped while its
  recipe/group edits kept the script's change-assertion green.
  Scope: **birch, jungle, acacia, cherry, dark_oak, mangrove —
  6 families × 4 forms = 24 missing items** (oak, spruce, pale
  are complete). Consequences, all verified by code path:
  `resolve_loot` maps drop key → `item_by_key` → `None`, so
  **mining any of these 72 states drops nothing** (the wave-12
  axis-drop fix repaired the key, but the key resolves to no
  item); recipe ingredients/result keys resolve to no item, so
  **both 4→3 recipes and the planks any-of are dead** for these
  species even if logs were obtainable; `/give dark_oak_wood`
  fails resolution in the viewer; fuel 300 is absent with the
  row. Creative placement still works because the creative
  inventory is registry-driven, which is exactly why this hid:
  the block looks complete in creative and is inert in survival.
- **Survival source blocked anyway**: no dark forest biome, no
  dark_oak_leaves, sapling is MegaOnly and stalls at stage 1
  (correct for a lone sapling, but no 2×2 placer exists), so
  dark_oak_log itself has no survival source (`dark_oak_log.md`
  gaps). The item hole is therefore not yet player-visible in
  survival — but it makes the family untestable end-to-end and
  would surface the moment any source lands.
- **No test names dark_oak_wood**: grep of `crates/*/tests/`
  finds no dark-oak family assertions (map 26 ×12, bark-all-
  faces, strip 277→280, drop-by-axis, recipe exactness all
  unasserted). A single test resolving every `WOOD_SPECIES`
  form's base key through `item_by_key` would have caught the
  24-item hole at landing.
- Shared consumers absent as everywhere: fire engine (5/5 data
  inert), furnace (charcoal; fuel row missing per above),
  campfire/smoker (`#logs` ingredient), note-block instrument
  field, lying-bark UV rotation (wood exposes it on caps too).

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Item rows, dark_oak family (+5 sibling families) | item 178, stack 64, fuel 300 | **no `ItemDef`**; drop/recipe/`/give` all resolve to nothing | **High** — survival-inert family; 24 items, one script-anchor bug |
| 2 | Map colour | 26 all axes/forms | 26 via descriptor + props arm + key override | None — verified, drift-unobservable |
| 3 | 4→3 recipe reachability | grid arrangement disambiguates | data present, planks-first one-key order ⇒ unreachable | Medium — owner call, shared all species |
| 4 | Survival ingredient source | dark forest 2×2 trees, MegaOnly growth | no biome/leaves/placer; sapling stalls stage 1 | High for loop, separate waves (family gaps) |
| 5 | Creative axe-strip | strips, no durability cost | strip is survival-path only in viewer | Low–Medium, shared; S hoist or sim use-on-block |
| 6 | Tests | — | no dark-oak assertions; no species-item resolution test | Medium — gap 1 shipped through this hole |
| 7 | Bark-grain UV rotation, lying axis | grain runs along axis | absent, all pillars | Low–Medium, shared |
| 8 | Fire/fuel/charcoal/campfire/smoker | 5/5, 300, charcoal, `#logs` | data present except fuel row (gap 1), no engines/blocks | Low, shared deferrals |
| 9 | Row itself (states/tiles/strip/anchor/planks-out data) | §1 | **landed correct, wave 12** | None — verified this file |

## 4. Parity plan (delta only)

1. **Append the 24 missing item rows** (birch/jungle/acacia/
   cherry/dark_oak/mangrove × log/stripped/wood/stripped-wood,
   `fuel_block(…, 300)` each, append-only ids) and fix
   `/tmp/add_species.py` to anchor on a fmt-stable line and
   assert each insertion separately — the masking assertion is
   the actual defect. No new states/tiles/code paths. Size
   **XS data**, but do it as its own commit: it changes loot and
   recipe behaviour for 72 states at once.
2. **Land the guard test with it**: for every `WOOD_SPECIES`
   row and every allocated form, base key resolves via
   `item_by_key` and the item's block state is the axis=y state;
   plus dark-oak specifics — map 26 on all 12 states
   (269–280), `tile_for_face` bark 102 on all 6 faces for
   275/276/277 and stripped-side 104 for 278–280, drop of
   276/277 = `zc:dark_oak_wood`, strip 277 → 280 axis kept,
   recipes 4 logs → 3 wood, 2+2 mixed → none, 1 wood → 4
   dark_oak_planks (not oak), oak leaves beside 275 distance 1.
3. Recipe priority (gap 3) and creative strip (gap 5): shared
   decisions already recorded (`spruce_log.md` §6 Q2,
   `stripped_oak_log.md`); dark oak adds no new argument.
   Do not use the `needs_table: true` hack.
4. `--` scope: with item rows + guard test, this block is at
   family-criteria parity (row/map/appearance/strip/anchor/
   recipes all landed). Survival source, fire, furnace,
   campfire/smoker, hanging sign/shelf are recorded shared
   deferrals. BLOCK-LIST line 98; mark with the family grouping
   used for wave 12.

## 5. Architecture blockers

- **B1 (process, live): silent no-op edits in wave scripts.**
  The species adder's change-assertion passed on partial edits.
  Any future bulk-data script needs per-insertion asserts and
  fmt-stable anchors, plus a resolution guard test (plan step 2)
  so missing rows fail CI instead of hiding behind creative
  placement. This is the only blocker that is new with this
  block; everything below is inherited.
- **B2 (shared, decision): recipe chooser / grid UI** — between
  the landed 4→3 data and one-key reachability, all species.
- **B3 (survival loop, inherited):** dark_oak_leaves (28 states,
  apple 0.5% [verify] per `dark_oak_log.md`), MegaOnly 2×2
  placer, dark forest biome. Dark_oak_wood inherits the missing
  ingredient source; nothing wood-specific to build.
- **B4 (shared, pre-existing):** fire engine, furnace/charcoal,
  campfire/smoker, strip in viewer not zc-sim, lying-bark UV
  rotation, props prefix arms vs descriptor (drift-unobservable
  for dark oak specifically, live for siblings).
- Non-blockers checked: id space (302/65536), atlas (112/256),
  save palette (slash keys), lighting/physics (opaque cube),
  creative-inventory semantic hiding, `LOG_TILES` row order vs
  `WOOD_SPECIES` order (both oak/pale/spruce/birch/jungle/
  acacia/cherry/dark_oak/mangrove — verified aligned).

## 6. Open questions for owner

1. Item-row fix as its own commit for all 6 families at once
   (recommended), or per-family with each family's next wave?
   Append-only ids either way; one commit makes the loot/recipe
   behaviour change auditable in one place.
2. Recipe priority (inherited, still open): planks-first with
   wood one-key-unreachable until chooser/grid (recommended),
   or wood-first? Decide once for all species.
3. `--` for dark_oak_wood once item rows + guard test land,
   with survival source + fire/furnace as recorded deferrals
   (recommended), or hold until the MegaOnly loop closes?
4. Accept Wiki map 26-everywhere for `--` (three listings
   agree, implementation cannot drift), or require Mojang
   data-generator confirmation in the same pass that settles
   mangrove `map_wood` 28 [verify]?

## Uncertainty flags

- Map 26 all axes/forms: Wiki-sourced (dump has no map colours),
  cross-checked three ways in `dark_oak_log.md` §1.2, no
  conflict found. Implementation encodes 26 in three places, so
  even a future correction is descriptor data + one arm line.
- Planks from wood variant: Wiki; dump lists dark_oak_log only
  (tag flattening). Implemented via `DARK_OAK_LOGS`.
- 4→3 both directions: **dump-verified by direct read** this
  file, including exact-form ingredients and result count 3.
- Sound Wood / bass / 5/5 / fuel 300 / charcoal / JE lava
  quirk: Wiki-generic log rules, low risk.
- Structure generation of dark_oak_wood: believed none;
  [verify] woodland-mansion palette at structure scoping.
- Item-hole scope (24 items / 72 states): grep-verified this
  file for dark_oak and each sibling family's log key; the
  per-form count assumes the adder's anchor failed identically
  for all six families, consistent with zero `fuel_block` rows
  naming any of them.

## Size estimate

**XS**: 24 item rows + script-anchor fix + guard test; zero new
states/tiles/code paths. The block row itself shipped correct in
wave 12 — what is missing is the item identity that makes it
droppable, craftable, and giveable, for this family and five
siblings at once.
