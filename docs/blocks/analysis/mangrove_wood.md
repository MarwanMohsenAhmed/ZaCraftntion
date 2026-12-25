# mangrove_wood — deep analysis

Block-by-block parity programme. This is the wood (bark-all-faces)
form of the mangrove log family; the family spec lives in
`mangrove_log.md`, the stripped-log delta in
`stripped_mangrove_log.md`, and neither is re-derived here. This
file verifies only what is wood-specific — above all the
`map_wood` constant, which wave 12 landed as a guess
(`map_wood: 28`, copied from `map_inner`, flagged [verify]) —
against the landed implementation. Sources: minecraft-data Java
26.1 local dump (blocks/items/recipes, verified by direct read
for this file), Minecraft Wiki Wood + Map item format pages
(read for this file), our code at HEAD `ea10d2b` (registry 302
states, tiles 112/256). Headline: **the guess was right —
mangrove_wood map colour is 28 COLOR_RED on all three axes**,
i.e. `map_wood = map_inner = 28`, not the bark colour 34. The
Wiki Wood infobox lists one constant per species in species
order (oak 13, spruce 34, birch 2, jungle 10, acacia 21, dark
oak 26, **mangrove 28**, cherry 43, pale oak 11, crimson 54,
warped 57), and the map-colour table's row 28 lists "Mangrove
(Planks, Log (vertical), Stripped Log, **Wood**, Stripped Wood,
…)" — log axis-qualified, wood not. So the descriptor row
`map_inner: 28, map_bark: 34, map_wood: 28` is correct as
landed, and mangrove joins oak/spruce/birch/jungle in the
wood = inner camp (cherry/pale = bark, acacia 21 = neither,
dark oak degenerate). The remaining gaps are the shared ones:
recipe one-key priority, no survival source (no mangrove swamp,
leaves, roots, or tree; propagule stalls at stage 1; and
mangrove_wood is the rare wood form that *does* generate
naturally — trial-chamber entrance rooms — a structure system
that does not exist), creative axe-strip, and zero tests naming
this block. The wave-12 item-row hole that dark_oak_wood.md
reported is **closed** for this family (`e81a7a9` appended the
24 rows + guard test), so mining, recipes, and `/give` resolve.

## 1. Minecraft spec (wood-specific, confirmed)

### 1.1 Row

`minecraft:mangrove_wood`, block id 78, states 222–224,
`axis ∈ {x,y,z}` default y (dump-verified by direct read:
hardness **2.0**, resistance/blast **2.0**, `mineable/axe`,
filterLight 15, emission 0, opaque, stack 64, drop item 179 =
mangrove_wood). No correct-tool requirement: drops itself by
hand (hand 60 ticks, wooden axe 30, diamond axe 8, as
mangrove_log). Silk/Fortune no effect. Defining trait vs
mangrove_log: **bark texture on all six faces**, no end-grain
caps — the vermilion inner wood never shows. Axis is still real
state: placement orientation (clicked face: top/bottom→y,
north/south→z, east/west→x), and which stripped state
axe-stripping produces. Breaking any axis drops the one
mangrove_wood item. Tags: `mangrove_logs`, `logs`,
`logs_that_burn`, `mineable/axe` (Wiki tag table via
`mangrove_log.md` §1). Sound generic wood (mangrove has no
species sound type — contrast cherry), note-block bass,
friction 0.6, push NORMAL, opaque redstone conductor,
suffocates, mob-spawn surface. Flammability ignite 5 / burn 5,
fuel 300 ticks, smelts to charcoal, JE no-direct-lava-ignition
quirk. ⚠ Wiki-generic log rules; the dump carries none of
these fields.

### 1.2 Map colour — 28 COLOR_RED on all axes (verified, was [verify])

Mangrove log is a pair species (`mangrove_log.md` §1.2, pair
pinned there from the Log infobox): inner/end grain **28
COLOR_RED**, lying bark **34 PODZOL**, stripped forms 28 on
every axis (`stripped_mangrove_log.md`, confirmed). The wood
form was the open cell: wave 12's `map_wood` correction
(wood = per-species constant, underivable from inner/bark)
landed mangrove as 28 by inner-copy with an explicit [verify],
because the sibling analyses had not pinned it. Verified now,
two independent Wiki reads:

1. **Wood infobox** single-value list, in the article's species
   order (oak, spruce, birch, jungle, acacia, dark oak,
   mangrove, cherry, pale oak, crimson, warped): 13 WOOD,
   34 PODZOL, 2 SAND, 10 DIRT, 21 COLOR_GRAY, 26 COLOR_BROWN,
   **28 COLOR_RED**, 43 TERRACOTTA_GRAY, 11 STONE,
   54 CRIMSON_HYPHAE, 57 WARPED_HYPHAE. Position 7 = mangrove
   = 28. The same list cross-validates every other landed
   `map_wood` (spruce 34, birch 2, jungle 10, acacia 21,
   dark 26, cherry 43, pale 11), so the ordering read is
   sound.
2. **Map item format colour table**, row 28 COLOR_RED lists
   "Mangrove (Planks, Log **(vertical)**, Stripped Log,
   **Wood**, Stripped Wood, Sign, Door, …)" — the log entry is
   axis-qualified, the wood entry is not, which is exactly the
   constant-all-axes semantics. Row 34 PODZOL correspondingly
   carries the mangrove log side (via `mangrove_log.md` §1.2),
   not mangrove wood.

So mangrove_wood is 28 axis=y, 28 axis=x, 28 axis=z. Clone
traps, in ascending sneakiness: bark-copy gives 34 (wrong
everywhere — and 34 is a *real* mangrove colour, the lying-log
bark, so it looks plausible); axis-rule (the pre-`map_wood`
implementation) gives 28 y / 34 lying, half right; planks-copy
gives 28, the right answer for the wrong reason
(mangrove_planks is also 28, and planks-copy is exactly the
reasoning that fails acacia/cherry/pale). Only the stored
constant is correct reasoning. ⚠ Wiki-sourced — the dump has
no map colours; a Mojang data-generator pull would settle it
definitively, but two independent Wiki listings agree, the
infobox list cross-validates all eight sibling constants
already accepted, and no source conflicts. The [verify] on
wave 12's 28 can be retired.

### 1.3 Recipes — 4→3 dump-verified, planks-out Wiki

| Recipe | Shape | Result |
|---|---|---|
| 4 mangrove_log → mangrove_wood | 2×2 `[[142,142],[142,142]]` | **3** mangrove_wood |
| 4 stripped_mangrove_log → stripped_mangrove_wood | 2×2 `[[156,156],[156,156]]` | **3** stripped_mangrove_wood |
| 1 mangrove_wood → mangrove_planks | shapeless ⚠ | 4 mangrove_planks |

- Both 4→3 recipes verified by direct read of 26.1
  `recipes.json` for this file (item ids resolved:
  mangrove_log 142, mangrove_wood 179, stripped log 156,
  stripped wood 167). Ingredient is **exact form + exact
  species**: 2 logs + 2 stripped craft nothing; roots and
  muddy roots are **not** ingredients (they are not `#logs`
  and yield no planks — the roots-cluster negative identity
  from `mangrove_log.md`/`mangrove_roots.md`); wood is not an
  ingredient (no uncrafting; 4 logs → 3 wood → 12 planks vs
  16 direct). 2×2 means inventory-grid legal, no table.
- ⚠ Planks row: dump lists only mangrove_log (142) → 4
  mangrove_planks (44); wood/stripped variants are
  Wiki-sourced (known dump tag-flattening,
  `mangrove_log.md` §1.3).
- Other consumers: campfire (3× `#logs`) and smoker
  (4× `#logs`) accept mangrove_wood as a generic log; no
  species-exact consumer names it (hanging sign and shelf take
  stripped *log* 156, not wood — dump shapes
  `[[400,None,400],[156×3],[156×3]]` → 6 and
  `[[156×3],[None×3],[156×3]]` → 6, verified this file).
  Charcoal smelting is the furnace consumer.
- Axe-strip: axe-use on placed mangrove_wood (any axis) →
  stripped_mangrove_wood, **same axis**, 1 durability,
  irreversible, no drop; use beats placement, sneaking does
  not prevent it. Second production path for stripped wood
  besides the recipe.
- Natural generation: **yes, uniquely among the woods
  analysed so far** — Wiki Wood article: "Mangrove wood can
  generate in some entrance rooms of trial chambers." It
  never generates in mangrove trees (trunk/branches are
  mangrove_log; roots are mangrove_roots/muddy roots) and
  propagule growth outputs log, never wood. So the survival
  sources are crafting (needs mangrove_log: swamp tree or
  grown propagule) and trial-chamber looting — both systems
  absent here (see §2). ⚠ Trial-chamber palette detail
  (which rooms, axis distribution) [verify] at structure
  scoping; the existence claim is Wiki-direct.

## 2. ZaCraftntion today (HEAD `ea10d2b`, post wave 12 + item fix)

The family landed in wave 12 part 2 as descriptor data; the
item rows landed in `e81a7a9`. Verified in tree:

- **States**: form 2 of the mangrove descriptor row
  (`builtin.rs` `WOOD_SPECIES`, states
  `[[282,281,283],[285,284,286],[288,287,289],[291,290,292]]`,
  axis order x/y/z), i.e. **287 = axis=y, 288 = axis=x,
  289 = axis=z**; keys `zc:mangrove_wood`,
  `zc:mangrove_wood/axis_x`, `zc:mangrove_wood/axis_z`, all
  `opaque_cube(…, 2.0, ToolTag::Axe)`. `MANGROVE_WOOD`
  const = 287.
- **Map 28 correct, by descriptor authority**: descriptor row
  `map_inner: 28, map_bark: 34, map_wood: 28` with per-form
  `log_map_color` (form 2 → `map_wood` = 28 all axes), and
  `log_map_color_for_key` override at the end of
  `apply_minecraft_props` writes it into props. The hand props
  prefix arm (`builtin.rs:1612`, blast 2.0, Wood sound,
  ignite/burn 5/5) still computes the old axis rule
  (stripped-or-no-axis → 28, lying → 34) underneath — for
  lying mangrove_wood that is 34, **wrong**, and only the
  descriptor override makes the final value 28. Correct
  output, stale formula in tree: deleting or reordering the
  override silently regresses lying wood (and acacia/cherry/
  pale) while leaving log/stripped correct. This is the
  props-arm duplication debt flagged in every wood analysis;
  mangrove is a live instance, unlike dark oak where it is
  unobservable.
- **Appearance correct**: meshing `LOG_TILES` mangrove row
  `[end 105, side 106, stripped_end 107, stripped_side 108]`;
  generic arm `wood = form >= 2` suppresses end faces, so
  mangrove_wood renders bark tile 106 on all six faces,
  stripped wood tile 108 on all six. Faithful
  `mangrove_log.png` bundled in both packs (verified tile
  listing; no dedicated wood texture exists in Minecraft
  either). Lying-bark grain UV rotation absent, shared
  pillar debt — wood exposes it on caps too.
- **Placement/strip/anchor generic**: sim clicked-face axis
  via `log_family`/`log_family_state`; viewer axe-strip via
  `stripped_form` (form 2 → form 3 same axis, 287→290,
  288→291, 289→292) — but strip sits inside the survival
  path, so **creative axe-stripping does nothing**
  (Minecraft strips in Creative at no durability cost;
  recorded in `stripped_oak_log.md`, applies to all
  species); leaves anchor via `is_log` + `in_logs_tag: true`
  — and correctly, mangrove_roots/muddy roots are not in
  the descriptor, so they will not anchor leaves or enter
  `MANGROVE_LOGS` when the roots cluster lands (negative
  identity preserved by construction; pin it with a test
  then). Creative inventory hides axis variants
  semantically, showing axis=y once.
- **Items present (hole closed)**: `fuel_block("zc:mangrove_wood",
  MANGROVE_WOOD, 300)` and the other three family rows are in
  `ITEMS` (appended `e81a7a9` with the other 20 missing
  species rows + the key-resolution guard test). Mining any
  axis drops the item (axis-variant drop = base key, wave-12
  fix), `/give mangrove_wood` resolves, fuel 300 attaches.
- **Recipes present as data**: `MANGROVE_LOGS` any-of group
  (exactly the four forms, no roots) → 4 mangrove_planks,
  species-exact; 4× `zc:mangrove_log` → 3 `zc:mangrove_wood`
  and 4× stripped → 3 stripped wood, exact-key ingredients,
  `needs_table: false`, landed wave 12 part 2. Placed after
  planks recipes, so one-key `craft_first` picks planks
  first — documented owner decision, wood one-key-unreachable
  while ≥1 log held, pending grid/chooser. Known priority
  collision, not new here.
- **Survival source blocked**: no mangrove swamp biome, no
  mangrove_leaves, no roots/mud, propagule is standing-form
  only and stalls at stage 1 (no tree placer), and no trial
  chambers — so neither Minecraft source (craft from swamp/
  grown logs, loot entrance rooms) exists. Mangrove_wood is
  creative/`/give` only today, and its ingredient
  mangrove_log is equally source-less in survival
  (`mangrove_log.md` gaps). Nothing wood-specific to build;
  the loop is the family/cluster work.
- **No test names mangrove_wood**: grep of `crates/*/tests/`
  finds no mangrove-family assertions (map 28×3 vs log
  28/34 contrast, bark-all-faces, strip 289→292, drop-by-axis,
  recipe exactness/negatives, roots-exclusion all
  unasserted). The `e81a7a9` guard test covers item
  resolution for every descriptor form, which is the class
  fix; species pins are still missing.
- Shared consumers absent as everywhere: fire engine (5/5
  data inert), furnace (charcoal; fuel row now present),
  campfire/smoker (`#logs` ingredient), note-block
  instrument field, hanging sign/shelf (stripped-log
  consumers, recorded exactness).

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Map colour | 28 all axes (Wiki ×2, §1.2) | 28 via descriptor override; stale props arm computes lying 34 underneath | None today — verified; Medium drift risk if override moves |
| 2 | 4→3 recipe reachability | grid arrangement disambiguates | data present, planks-first one-key order ⇒ unreachable | Medium — owner call, shared all species |
| 3 | Survival source | swamp/grown logs → craft; trial-chamber entrance rooms | no swamp/leaves/roots/tree/structures; propagule stalls stage 1 | High for loop, separate cluster waves |
| 4 | Creative axe-strip | strips, no durability cost | strip is survival-path only in viewer | Low–Medium, shared; S hoist or sim use-on-block |
| 5 | Tests | — | guard test covers item resolution; no mangrove pins (map/strip/drop/recipe/roots-negative) | Medium — map 28 was a guess until this file |
| 6 | Bark-grain UV rotation, lying axis | grain runs along axis | absent, all pillars | Low–Medium, shared |
| 7 | Fire/fuel/charcoal/campfire/smoker | 5/5, 300, charcoal, `#logs` | data present incl. fuel row, no engines/blocks | Low, shared deferrals |
| 8 | Row itself (states/tiles/items/strip/anchor/recipes data) | §1 | **landed correct, wave 12 + `e81a7a9`** | None — verified this file |

## 4. Parity plan (delta only)

1. **Retire the [verify]**: `map_wood: 28` is confirmed
   (§1.2); no code change. Optionally update the wave-12
   report line that flagged mangrove 28 [verify] when the
   report is next touched — analysis record is enough.
2. **Pin it with tests** (XS, with the next family-touching
   commit): map 28 on 287/288/289 and stripped wood
   290–292, contrasted with log 281 = 28 / 282 = 34 and
   stripped log 284–286 = 28 (the full 12-state table);
   `tile_for_face` bark 106 on all 6 faces for 287–289,
   stripped-side 108 for 290–292; drop of 288/289 =
   `zc:mangrove_wood`; strip 289 → 292 axis kept; recipes
   4 logs → 3 wood, 2+2 mixed → none, roots/muddy roots as
   ingredient → none (once those blocks exist), 1 wood →
   4 mangrove_planks (not oak); oak leaves beside 287
   distance 1, beside roots decay (roots wave).
3. **Delete the stale map lines in per-species props arms**
   (shared cleanup, owner Q in sibling files): descriptor
   override is the single authority; the mangrove arm's
   lying-34 is the concrete wrong formula waiting for a
   reorder. Keep blast/sound/flammability in arms until
   props go fully descriptor-driven.
4. Recipe priority (gap 2) and creative strip (gap 4):
   shared decisions already recorded (`spruce_log.md` §6 Q2,
   `stripped_oak_log.md`); mangrove adds no new argument.
   Do not use the `needs_table: true` hack.
5. `--` scope: row/map/appearance/items/strip/anchor/recipes
   are at family-criteria parity now. Survival source
   (swamp cluster + propagule tree + trial chambers), fire,
   furnace, campfire/smoker, hanging sign/shelf are recorded
   shared/cluster deferrals. BLOCK-LIST line 99; mark with
   the family grouping used for wave 12.

## 5. Architecture blockers

- **B1 (shared, live): props-arm vs descriptor duplication.**
  Map colour is computed twice; for mangrove the arm is
  actively wrong on lying wood (34) and the override saves
  it. Any refactor that drops the override regresses
  mangrove/acacia/cherry/pale wood silently. Fix is plan
  step 3 (delete arm map lines) or full descriptor-driven
  props; either is S and touches all nine species at once.
- **B2 (shared, decision): recipe chooser / grid UI** —
  between the landed 4→3 data and one-key reachability, all
  species.
- **B3 (survival loop, inherited):** mangrove cluster —
  leaves (28 states), roots/muddy roots/mud, hanging
  propagule + root-placer tree, swamp biome; plus trial
  chambers as the only natural wood-form source. Nothing
  wood-specific to build; ingredient and loot source are
  both downstream of cluster/structure waves.
- **B4 (shared, pre-existing):** fire engine, furnace/
  charcoal, campfire/smoker, strip in viewer not zc-sim,
  lying-bark UV rotation, note-block instrument field.
- Non-blockers checked: id space (302/65536), atlas
  (112/256), save palette (slash keys), lighting/physics
  (opaque cube), creative-inventory semantic hiding,
  `LOG_TILES`/`WOOD_SPECIES` order alignment (mangrove row
  9th in both), item resolution (guard test `e81a7a9`),
  roots exclusion from `MANGROVE_LOGS`/`is_log` by
  construction.

## 6. Open questions for owner

1. Accept Wiki-verified `map_wood: 28` (Wood infobox order
   cross-validated against all eight sibling constants + map
   table row 28 unqualified "Wood") and retire the wave-12
   [verify], or still require a Mojang data-generator pass?
   (Recommended: accept; same provenance as every other
   species' map values.)
2. Delete stale per-species props-arm map lines now (plan
   step 3, one S commit, mangrove lying-34 is the live wrong
   formula), or wait for full descriptor-driven props?
3. Recipe priority (inherited, still open): planks-first
   with wood one-key-unreachable until chooser/grid
   (recommended), or wood-first? Decide once for all species.
4. `--` for mangrove_wood at family criteria (row/map/
   items/recipes landed) with survival source + trial
   chambers + fire/furnace as recorded deferrals
   (recommended), or hold until the mangrove cluster closes
   the loop?

## Uncertainty flags

- Map 28 all axes: Wiki-sourced (dump has no map colours),
  verified two ways this file (§1.2) — Wood infobox
  single-value list in species order, and map-colour table
  row 28 listing Mangrove Wood unqualified while Log is
  "(vertical)"-qualified. The infobox ordering read is
  cross-validated by the other ten values matching landed/
  known constants. No source conflicts; 34 appears only as
  lying-log bark. Mojang generator pull remains the
  definitive settle, same as all species.
- Trial-chamber generation: Wiki Wood article sentence
  ("some entrance rooms"); room palette/axis distribution
  [verify] at structure scoping. Existence is enough to
  record mangrove_wood as naturally generating, unlike
  sibling woods.
- Planks from wood variant: Wiki; dump lists mangrove_log
  only (tag flattening). Implemented via `MANGROVE_LOGS`.
- 4→3 both directions: **dump-verified by direct read** this
  file, including exact-form ingredients and result count 3;
  hanging-sign/shelf stripped-log exactness likewise.
- Sound Wood / bass / 5/5 / fuel 300 / charcoal / JE lava
  quirk: Wiki-generic log rules, low risk.
- Item-row state: verified present at HEAD `ea10d2b`
  (`fuel_block` rows + guard test from `e81a7a9`); the
  24-item hole in `dark_oak_wood.md` §2 is closed, not
  re-reported as open here.

## Size estimate

**XS**: zero code change required — `map_wood: 28` was
already landed and is now verified; what remains is the
species pin tests (plan step 2) and optionally the shared
props-arm map-line deletion. The block row shipped correct in
wave 12; this file's job was settling 28 vs 34, and it is 28.
