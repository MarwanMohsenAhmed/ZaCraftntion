# stripped_oak_wood — deep analysis

Block-by-block parity programme. This block **already exists**
(states 133–135) as form 3 of the oak log family; the family spec
lives in `oak_log.md`, the wood-form correction in `oak_wood.md`,
and the stripped-log precedent in `stripped_oak_log.md`. This file
verifies only what is specific to stripped oak wood: map colour
13, its two production paths, its recipe consumers, and whether
the current generic machinery actually reaches it. Sources:
minecraft-data Java 26.1 local dump (block/item rows read
directly; recipes cross-checked against the sibling analyses'
dump reads), Minecraft Wiki `Stripped Wood` (checked
2026-12-25), and our working tree at HEAD `ea10d2b` plus parallel
uncommitted family work (the stripped-oak row itself is not part
of that in-flight change).

Headline: the row is exact and, unlike when `oak_wood.md` was
written, the **4 stripped oak log → 3 stripped oak wood recipe
now exists** as data. Map colour is **13 WOOD on all axes** in
both the descriptor and final registry props. The remaining gaps
are reachability and consumers, not allocation: one-key crafting
still chooses oak planks before the 4→3 recipe, so that recipe
is data-correct but practically unreachable through the current
craft key; axe-stripping oak wood works in Survival but does
nothing in Creative; and the descriptor map-colour override does
not parse oak's legacy underscore axis keys, leaving this block
correct via the hand-written props arm while lying `oak_wood`
remains exposed to the old axis rule. Campfire/smoker, charcoal,
fire, audio, and plains-village generation are shared absent
systems.

## 1. Minecraft spec (stripped-wood-specific, confirmed)

### 1.1 Row

`minecraft:stripped_oak_wood`, block id 79, states 225–227,
`axis ∈ {x,y,z}` with default state 226 (axis=y), item id 159
(dump-verified by direct read). Hardness **2.0**, blast
resistance **2.0**, `mineable/axe`, no correct-tool requirement
(it drops itself by hand from any axis), filterLight 15,
emission 0, opaque full cube, stack 64. Breaking times match
the log family: hand 3.0 s (60 ticks), wooden axe 1.5 s (30),
stone 0.75 s, iron 0.5 s, diamond 0.4 s, golden 0.25 s.
Silk Touch and Fortune do not change the self-drop.
Explosion-destroyed blocks drop themselves with probability
1/power in Java Edition unless `blockExplosionDropDecay` is
disabled (TNT power 4 → 25%), as with the sibling stripped log.

The defining visual trait is the stripped-grain texture on
**all six faces**. Unlike `stripped_oak_log`, there are no ring
caps on the axis-perpendicular faces. Axis still exists: it
controls grain orientation and is preserved when oak wood is
stripped, and placement derives it from the clicked face
(top/bottom → y, east/west → x, north/south → z). Breaking any
axis drops the same single item.

Tags are `oak_logs`, `logs`, `logs_that_burn`, and
`mineable/axe` for the block; the item carries `oak_logs`,
`logs`, and `logs_that_burn` (Wiki data-values table). Sound is
generic wood, note-block instrument bass, flammability ignite
odds 5 / burn odds 5, Java Edition does not catch fire directly
from lava, fuel value 300 ticks (1.5 items), and smelting it
produces charcoal. Those last values are Wiki-generic log-family
rules; the dump carries no sound, map-colour, flammability, or
fuel fields.

### 1.2 Map colour 13 — the confirmation asked for

**Stripped oak wood is 13 WOOD on all three axes.** Three
readings agree:

- Wiki `Stripped Wood` infobox lists one colour per species;
  stripped oak is explicitly **13 WOOD**, with no axis pair.
- Oak's inner colour is 13 and bark colour is 34; stripped
  forms show the inner colour everywhere, so lying stripped oak
  wood is 13 where lying unstripped oak log is 34.
- `oak_wood.md` §1.2 found the map colour table's row 13 lists
  oak planks, vertical oak log, stripped log, wood, and
  stripped wood without an axis qualification on stripped wood.

This must not be confused with two neighbouring rules:

- `oak_log`: axis=y → 13, axis=x/z → 34.
- `oak_wood`: constant 13 in Minecraft, despite bark texture
  on every face. It coincidentally equals stripped oak wood,
  but for a different reason (`map_wood`, not stripped-inner).

For species where those constants diverge, form matters:
stripped wood takes `map_inner`, unstripped wood takes the
separate `map_wood` constant. Oak cannot distinguish the two
paths numerically because both are 13, which makes it a weak
regression test unless sibling species are pinned beside it.

### 1.3 Production paths

There are two survival production paths, plus natural
generation:

1. **Axe-strip placed oak wood.** Any axe used on `oak_wood`
   converts it to stripped oak wood at the **same axis**,
   irreversibly, with no item drop. Survival costs 1 axe
   durability; Creative stripping still works and costs no
   durability. Use beats ordinary placement, and sneaking does
   not prevent stripping in Java Edition. Axe-use on stripped
   oak wood itself is a no-op; axe-use on `oak_log` produces
   `stripped_oak_log`, not this block.
2. **Craft from stripped logs.** Four `stripped_oak_log` in a
   shaped 2×2 square produce **3** stripped oak wood. The
   ingredient is exact species and exact form: oak logs,
   oak wood, stripped oak wood itself, another species'
   stripped logs, and mixtures such as 2 stripped + 2
   unstripped do not satisfy it. A 1×4 line also refuses in
   Minecraft because the recipe is shaped, although it fits a
   2×2 inventory grid and therefore needs no crafting table.
3. **Natural generation.** Stripped oak wood can generate in
   plains villages (Wiki `Stripped Wood`). Oak trees generate
   oak logs, never stripped oak wood. Exact village palette
   positions and axis choices belong to structure scoping and
   should be verified from structure data rather than guessed.

### 1.4 Recipes and tag consumers

| Consumer | Minecraft rule | Exactness |
|---|---|---|
| Oak planks | 1 stripped oak wood → 4 oak planks | Species-exact result; any oak log-family form is accepted as the ingredient |
| Campfire | 3 logs + stick + coal/charcoal | Any `#logs` member, including stripped oak wood |
| Soul campfire | 3 logs + stick + soul sand/soil | Any `#logs` member |
| Smoker | 4 logs around a furnace | Any `#logs` member |
| Charcoal | Smelt 1 stripped oak wood | Any overworld log/wood form; 0.15 XP |
| Furnace fuel | Burns 300 ticks | Smelts 1.5 items |
| Leaf decay | Anchors leaves through `#logs` | Any log/wood form and axis |

Important negative space: stripped oak wood is **not** the
ingredient for an oak hanging sign or oak shelf. Those exact
consumers require `stripped_oak_log`; substituting stripped oak
wood must refuse. Likewise, standing oak sign uses oak planks
and a stick. This distinction is the main recipe-identity trap
for this block: it belongs to the broad `#logs` and oak-planks
groups, but not to stripped-log-exact recipes.

The planks conversion is Wiki-sourced in the sibling analyses
because the minecraft-data recipe dump flattens the log tag and
lists only `oak_log → oak_planks`. The 4→3 stripped-wood recipe
shape and count were dump-verified in `oak_wood.md` and
`stripped_oak_log.md`.

## 2. ZaCraftntion today

### 2.1 Row, descriptor, item, and tiles — exact

- States are 133 (axis=y), 134 (axis=x), and 135 (axis=z),
  defined as `opaque_cube(..., 2.0, ToolTag::Axe)` with legacy
  keys `zc:stripped_oak_wood`,
  `zc:stripped_oak_wood_axis_x`, and
  `zc:stripped_oak_wood_axis_z`. The underscore suffixes differ
  from newer species' `/axis_x` convention but are save-palette
  identity; renaming them would be a migration, not cleanup.
- The oak descriptor row stores form 3 as `[134, 133, 135]`
  (axis x/y/z), with `map_inner: 13`, `map_bark: 34`,
  `map_wood: 13`, `SoundGroup::Wood`, `in_logs_tag: true`, and
  `planks_yield: 4`.
- `log_map_color(133|134|135)` returns 13 through the form-3 →
  `map_inner` branch. Final registry props also give 13 on all
  three states: the oak-family props arm sets blast 2.0, Wood
  sound, ignite/burn 5/5, map 13 for any stripped key, and an
  explicit drop remap to `zc:stripped_oak_wood`.
- Item row is `fuel_block("zc:stripped_oak_wood",
  STRIPPED_OAK_WOOD, 300)`, stack 64. Mining has no tier gate;
  `break_ticks` gives hand 60 and wooden axe 30 from hardness
  2.0, and loot resolves through the explicit props drop, so
  lying states drop the base item rather than a nonexistent
  axis item.
- Meshing is generic: form 3 is both stripped and wood, so
  `tile_for_face` suppresses end faces and resolves every
  direction to `LOG_TILES[oak][3]`, stripped-side tile 43.
  Faithful 32x and 64x packs both wire
  `stripped_oak_log_side`. Tile choice is correct; grain UV
  rotation on lying blocks remains the shared pillar debt.
- Placement axis is generic through `log_family` in zc-sim,
  creative inventory lists state 133 and hides axis variants
  134/135 semantically, and leaves anchor through `is_log`.

### 2.2 Map-colour authority is only partly descriptor-driven

The final value for this block is right, but the mechanism has
a legacy-key hole. After the props match,
`log_map_color_for_key` is intended to make the descriptor the
single map-colour authority. It splits the key at `/`, strips
an optional `stripped_` prefix, then requires the remainder to
end in `_log` or `_wood`.

Oak's legacy lying keys do not satisfy that shape:
`zc:stripped_oak_wood_axis_x` becomes
`oak_wood_axis_x` after the prefix step, which ends in
`_axis_x`, not `_wood`; the helper returns `None`. The same
applies to the other legacy oak axis keys. For stripped oak
wood the hand-written oak arm still yields 13, so there is no
visible error here. But the override is not actually covering
oak axis variants, and the arm's stale comment/formula still
says lying unstripped wood takes bark 34. Consequently lying
`oak_wood` remains exposed to the pre-`map_wood` rule despite
the descriptor containing the correct constant 13.

This is a drift trap rather than a stripped-oak-wood value bug:
two sources agree for form 3 today, disagree for neighbouring
form 2, and no exact test currently pins either. The durable
fix is to derive props from the descriptor by state id, or at
minimum teach the key parser to remove legacy `_axis_x` /
`_axis_z` suffixes before form detection and cross-assert
descriptor versus props for every allocated log state.

### 2.3 Recipes — data landed, one-key reachability has not

- **Planks ✓:** `zc:stripped_oak_wood` is in the oak `LOGS`
  any-of group, and one item crafts 4 `zc:oak_planks`.
  Species-exactness is correct; it cannot craft another
  species' planks.
- **4→3 ✓ as data:** `RECIPES` now contains
  `4× zc:stripped_oak_log → 3 zc:stripped_oak_wood`,
  exact-key ingredient, `needs_table: false`. Mixed forms and
  wrong species cannot satisfy the ingredient count. The
  generic key-resolution guard also proves the result and
  ingredient items exist.
- **Reachability ✗:** recipe order is one-key craft priority,
  and oak planks appears before all 4→3 wood recipes.
  `craft_first` therefore consumes one stripped oak log into
  planks whenever the player holds at least one. With exactly
  four stripped logs, the first craft leaves three, so the
  stripped-wood recipe can never fire through that interface.
  Holding more logs only repeats planks. The recipe is correct
  data awaiting a crafting grid or recipe chooser; it is not
  yet a usable survival production path through the viewer.
- **Shape fidelity ✗:** the count-based recipe model cannot
  distinguish Minecraft's 2×2 square from a 1×4 line. That is
  currently masked by the absence of a grid, but should be
  recorded as shaped-recipe debt rather than silently treated
  as exact parity.
- **Exact-consumer negatives ✓ by absence:** no hanging-sign
  or shelf recipe exists, so stripped oak wood cannot wrongly
  substitute for stripped oak log today. When those systems
  land, their ingredient must remain exact
  `zc:stripped_oak_log`, never the oak `LOGS` group.

### 2.4 Stripping — Survival works, Creative does not

Viewer axe-use is generic through `builtin::stripped_form`:
oak wood form 2 maps to stripped oak wood form 3 at the same
axis, Survival damages the axe once, and stripped oak wood
itself returns `None`. That part is correct.

The whole strip block is nevertheless nested inside
`if self.survival`. In Creative, axe-use on oak wood does
nothing, whereas Minecraft strips it with no durability cost.
Strip also still lives in the render example rather than a
zc-sim use-on-block interaction, repeats while the button is
held, and has no strip sound or particles because there is no
audio/particle consumer for it. The Creative gate is the only
direct behavioural bug specific to obtaining this block; the
rest is shared interaction architecture.

### 2.5 Absent consumers and generation

No campfire, soul campfire, smoker, furnace/smelting, fire
engine, note-block instrument field, or audio consumer exists
in `crates/`. Fuel 300, flammability 5/5, Wood sound, and
`in_logs_tag` are therefore correct data without their main
Minecraft consumers. Charcoal production and campfire/smoker
ingredient acceptance cannot be exercised yet.

There are also no plains villages or structure palettes, so
the natural stripped-oak-wood source is absent. Terrain oak
trees correctly do not grow this form. Explosion handling does
not implement Java Edition's 1/power block-drop decay, so an
explosion-destroyed stripped oak wood drops nothing instead of
itself 25% of the time under TNT.

No test names stripped oak wood directly. The generic
descriptor/recipe key-resolution guard covers item existence,
but nothing pins map 13 on 133–135, all-face tile 43, strip
axis preservation, Creative stripping, drop by axis, recipe
exactness, or the current planks-first priority behaviour.

## 3. Gap table

| # | Gap | Minecraft | Ours | Severity |
|---|---|---|---|---|
| 1 | Row/states/item/tiles | 3 axis states, 2/2, stack 64, grain ×6 | exact: 133–135, tile 43 ×6, fuel 300 | None |
| 2 | Map colour | 13 all axes | descriptor and final props both 13 | None for this block |
| 3 | Map authority | one registration value | legacy axis keys bypass descriptor override; hand arm saves form 3, lying oak wood exposed | Medium drift / neighbouring bug |
| 4 | Craft production | shaped 2×2, 4 stripped logs → 3 | exact-count recipe exists, shape unmodelled | Low until grid exists |
| 5 | Recipe reachability | player chooses planks or stripped wood | planks-first one-key craft makes 4→3 unreachable | **Medium–High** survival UX |
| 6 | Axe-strip production | Survival −1 durability; Creative free | Survival ✓; Creative does nothing; viewer-side | **Medium** |
| 7 | Planks conversion | 1 → 4 oak planks | ✓ via oak `LOGS` group | None |
| 8 | Hanging sign/shelf exclusion | stripped wood must refuse; stripped log required | systems absent, so no false acceptance | None now; pin at system waves |
| 9 | Campfire/smoker/charcoal/fuel/fire | `#logs` consumers and furnace behaviour | data ready, engines/blocks absent | Medium shared systems |
| 10 | Natural generation | plains villages | no villages/structures | Low–Medium terrain programme |
| 11 | Grain orientation | texture grain follows axis | correct tile, lying UV rotation missing | Low–Medium shared pillar debt |
| 12 | Explosion drop | 1/power decay | drops nothing | Low shared |
| 13 | Tests | — | generic key guard only; no exact pins | Low, cheap insurance |

## 4. Parity plan (dependency order)

No allocation is needed: 0 states, 0 items, 0 tiles.

1. **Close the legacy-key map hole (XS).** Either derive log
   props from the descriptor by state id (preferred) or make
   `log_map_color_for_key` strip `_axis_x`/`_axis_z` before
   detecting `_log`/`_wood`. Add a cross-assert for every
   allocated descriptor state: registry `props.map_color`
   equals `log_map_color(state)`. This pins stripped oak wood
   at 13/13/13 and exposes/fixes lying oak wood in the same
   pass. Do not rename the legacy save keys as part of this.
2. **Make the existing 4→3 recipe reachable (owner decision,
   then S).** The durable fix is a crafting grid or recipe
   chooser that can also enforce the 2×2 shape. Interim
   ordering choices remain planks-first (current; stripped
   wood unreachable by craft key), wood-first (planks blocked
   while holding at least four of a form), or hold the claim
   of recipe parity until the chooser lands. Do not fake
   `needs_table: true`: Minecraft crafts this in the 2×2
   inventory grid. Whichever interim rule is chosen must apply
   uniformly to all species/forms.
3. **Fix Creative stripping (XS now, S durably).** Hoist axe
   strip out of the Survival-only viewer block and damage the
   axe only in Survival. Longer term, move it into zc-sim
   use-on-block with hoe/shovel/bone-meal/brush interactions;
   do not block the Creative fix on that migration.
4. **Exact tests (S).** Pin map 13 on 133/134/135 through both
   descriptor and registry props; sibling contrast oak log
   13/34, oak wood 13/13/13, stripped oak log 13/13/13;
   `tile_for_face` returns tile 43 for all six directions on
   all three axes; placement against top/east/north faces
   yields y/x/z; strip oak wood x/y/z → 134/133/135 and
   stripped wood → no-op; Creative strip succeeds without
   durability loss; mining/drop for 134/135 resolves to the
   base item; hand/wooden-axe ticks 60/30; recipe data accepts
   exactly four stripped oak logs and refuses 3, mixed
   2+2, four oak logs, and four stripped spruce logs; one
   stripped oak wood crafts four oak planks; current or chosen
   craft-priority behaviour is explicitly asserted rather than
   accidental. Add future negatives beside sign/shelf recipes:
   six stripped oak wood must not make either.
5. **Shared consumer waves.** Furnace/smelting should consume
   fuel 300 and produce charcoal with 0.15 XP; campfire, soul
   campfire, and smoker should accept this through a real
   `#logs` group; fire should consume ignite/burn 5/5 with the
   Java no-direct-lava-ignition rule; audio/note-block work
   should consume Wood/bass. None needs a stripped-oak special
   case.
6. **Structure wave.** Plains-village palettes should place
   stripped oak wood only where structure data says it belongs,
   with generated axis preserved. Do not add it to oak-tree
   generation.
7. **`--` scope:** row + map 13 + all-face grain + placement/
   mining/drop/anchor + planks + reachable 4→3 crafting under
   the chosen interface + Survival and Creative stripping +
   exact tests. Campfire/smoker/furnace/fire/audio, villages,
   UV rotation, and explosion decay are recorded shared
   deferrals, not silent gaps.

## 5. Architecture blockers

- **B1 (recipe choice and shape):** count-based recipes plus
  one-key `craft_first` cannot represent two valid uses of the
  same ingredient or a shaped 2×2 pattern. This is now the
  main blocker to calling the landed 4→3 recipe usable parity.
  A grid/chooser is the real fix; recipe reordering only moves
  which recipe is unreachable.
- **B2 (tool-use placement):** stripping lives in the viewer
  example and inherited a Survival gate. The Creative bug is a
  symptom of interaction logic sitting in the composition
  layer instead of zc-sim use-on-block.
- **B3 (props duplication):** descriptor, per-species props
  arms, and a key parser all participate in map colour. Oak's
  legacy underscore keys fall through the parser, so the
  claimed single authority is incomplete. State-id-driven
  descriptor props remove the parser and the drift class.
- **B4 (shared consumers):** furnace, campfire/smoker, fire,
  audio, structures, explosion loot, and lying-pillar UVs are
  absent systems. Stripped oak wood is a data row in each;
  none justifies a block-specific hack.
- Non-blockers checked: state/item/tile allocation, save
  palette identity, lighting/physics (opaque cube on every
  axis), leaf anchoring, species-exact planks group, and
  hanging-sign/shelf false acceptance (absent systems cannot
  accept it today).

## 6. Open questions for owner

1. Recipe interface: build grid/chooser before claiming 4→3
   parity, or accept an interim priority rule? If interim,
   planks-first or wood-first, uniformly for all log forms?
2. Creative strip: quick viewer hoist now (recommended), or
   wait for zc-sim use-on-block migration?
3. Descriptor-driven log props by state id now
   (recommended), or patch the legacy-key parser plus
   cross-assert tests?
4. `--` for stripped oak wood before campfire/smoker/furnace,
   villages, UV rotation, and explosion decay exist
   (recommended: yes if recipe reachability and Creative strip
   are fixed; those are shared system deferrals), or hold?

## Uncertainty flags

- Map colour 13: Wiki `Stripped Wood` infobox and sibling
  map-table reads agree; minecraft-data carries no map
  colours. A Mojang data-generator pull would settle it
  definitively, but there is no conflicting source.
- Planks from stripped oak wood: Wiki/tag semantics; the dump
  lists only oak log because of known tag flattening. The
  4→3 stripped-wood recipe is dump-verified in sibling reads.
- Sound Wood, bass, flammability 5/5, fuel 300, charcoal XP,
  and explosion drop decay: Wiki-generic log-family rules.
- Plains-village generation is confirmed at block level;
  exact building pieces, positions, and axes are [verify] from
  structure data during village scoping.
- Current-code findings were read from a working tree with
  parallel uncommitted family changes. The stripped-oak row,
  recipe, strip path, and legacy-key parser behaviour cited
  here are present in that tree; registry/tile totals were
  deliberately not pinned because they are moving.

## Size estimate

**XS own-work**: legacy-key map-parser or descriptor-props fix,
Creative-strip hoist, and exact tests. The only potentially
larger item is the shared crafting grid/chooser needed to make
the already-landed 4→3 recipe genuinely reachable and shaped.
Everything else is a shared system where stripped oak wood is
already the correct data row.
