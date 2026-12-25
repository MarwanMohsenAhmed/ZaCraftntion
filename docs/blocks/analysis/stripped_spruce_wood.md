# stripped_spruce_wood — deep analysis

Block-by-block parity programme. This is form 3 (stripped wood,
stripped grain on all six faces) of the spruce log family; the
family spec and descriptor design live in `spruce_log.md`, the
stripped-log delta in `stripped_spruce_log.md`, and the wood-form
delta in `spruce_wood.md` — none re-derived here. This file
verifies only what is stripped-wood-specific: map colour 34, the
two production paths, appearance, and what still does not work.
Sources: minecraft-data Java 26.1 local dump (blocks/items/recipes,
verified by direct read for this file), Minecraft Wiki via the
family files, our code at HEAD `ea10d2b` (registry 302 states,
tiles 112/256). Headline: **the row landed correct in wave 11 and
map 34 on all three axes is confirmed in both encodings** —
descriptor `map_inner: 34` with the form-3 rule, and the props
prefix arm — with item, tiles, both recipes, strip target, leaf
anchor and planks-out all present. What remains is not the row:
the 4→3 recipe is **one-key-unreachable** behind planks-first
crafting, **creative axe-stripping does nothing** (the second
production path is survival-gated in the viewer), the survival
ingredient chain still has no source, and **no test names this
block** — map 34 is a triple coincidence (inner = `map_wood` =
spruce planks) that a value-only assertion cannot distinguish
from three different wrong formulas.

## 1. Minecraft spec (stripped-wood-specific, confirmed)

### 1.1 Row

`minecraft:stripped_spruce_wood`, block id 80, states 228–230,
`axis ∈ {x,y,z}` default y (dump-verified by direct read:
hardness **2.0**, resistance/blast **2.0**, `mineable/axe`,
filterLight 15, emission 0, opaque, stack 64, drop item 160 =
stripped_spruce_wood, full-cube collision). No correct-tool
requirement: drops itself by hand (hand 60 ticks, wooden axe 30,
diamond axe 8, as every spruce form). Silk/Fortune no effect.
Defining trait vs stripped_spruce_log: **stripped side grain on
all six faces** — no stripped end-grain caps on the
axis-perpendicular faces. Axis is still real state: placement
orientation, grain direction, and identity, even though every
face uses the same texture (modulo UV grain rotation, §3 gap 6).
Placement axis from clicked face (top/bottom→y, north/south→z,
east/west→x); breaking any axis drops the one item. Tags:
`spruce_logs`, `logs`, `logs_that_burn`, `mineable/axe` (Wiki tag
table via `spruce_log.md` §1.3) — so it anchors leaves and is a
generic campfire/smoker log. Sound generic wood (spruce has no
species sound type, unlike cherry), note-block bass, friction
0.6, push NORMAL, opaque redstone conductor, suffocates,
mob-spawn surface. Flammability ignite 5 / burn 5, fuel 300
ticks, smelts to charcoal, JE no-direct-lava-ignition quirk.
⚠ Wiki-generic log rules; the dump carries none of these fields.

### 1.2 Map colour — 34 PODZOL on all axes, verified

**34 on x, y and z.** Stripped forms show the inner colour
everywhere, and spruce inner is 34 PODZOL (`spruce_log.md` §1.2:
Wiki Log infobox pair 34/26 + Stripped Log list + map-colour
table, cross-checked three ways in the family file). No axis
function: a lying stripped spruce wood is 34, where a lying
unstripped spruce *log* is 26 COLOR_BROWN.

Two coincidences make this value treacherous to test:

- **Stripping spruce wood does not change its map colour.**
  Since the wave-12 `map_wood` correction, unstripped
  spruce_wood is also 34 on all axes (`map_wood: 34`, constant;
  `spruce_wood.md` §1.2's 34/26 axis reading is superseded).
  Unlike stripped spruce *log* (lying 26→34 on strip), the
  wood→stripped-wood strip is map-invisible. An implementation
  that derived stripped-wood colour from `map_wood` instead of
  `map_inner` would pass every spruce assertion and be wrong
  for acacia (wood 21, stripped 15), cherry (43 vs 36) and
  pale (11 vs 14).
- **Spruce planks are also 34**, so a planks-copy clone passes
  here too. The only discriminating pins are cross-form:
  log 209→34 / 210,211→26, stripped log 212–214→34, wood
  215–217→34, stripped wood 218–220→34 — asserted as a table,
  ideally beside acacia/cherry/pale where the three formulas
  diverge.

Clone traps that do fail here: oak stripped arm gives 13 all
axes; copying the spruce_log axis rule without the stripped
exception gives 26 lying. ⚠ Wiki-sourced — the dump carries no
map colours; a Mojang data-generator pull would settle it
definitively. Our implementation already encodes 34, so a flip
would be descriptor data, one line.

### 1.3 Production paths — exactly two, both exact

| Path | Rule | Result |
|---|---|---|
| Craft | 4 stripped_spruce_log, 2×2 `[[149,149],[149,149]]` | **3** stripped_spruce_wood |
| Axe-strip | axe-use on placed spruce_wood, any axis | stripped_spruce_wood, **same axis** |
| Craft out | 1 stripped_spruce_wood → spruce_planks | 4 spruce_planks ⚠ |

- The 4→3 recipe is **dump-verified by direct read** of 26.1
  `recipes.json` (result item 160 count 3; ingredient item 149
  stripped_spruce_log). Exact species + exact form: 2 stripped
  spruce logs + 2 spruce logs craft nothing; 2 spruce + 2 oak
  stripped craft nothing; spruce_wood is not an ingredient and
  there is no uncrafting back. 2×2 means inventory-grid legal,
  no crafting table. Lossy by design: 4 stripped logs → 3
  stripped wood → 12 planks vs 16 planks direct; it is a
  building block, not storage compression.
- Axe-strip: 1 durability, irreversible, no item drop, use
  beats placement, sneaking does not prevent it. Axe-use on
  stripped spruce wood itself: nothing (placement proceeds).
  Axe-use on stripped_spruce_log also does nothing — there is
  no log→wood conversion by axe, only by crafting.
- ⚠ Planks-out row is Wiki-sourced: the dump lists only
  spruce_log (135) → 4 spruce_planks (37); the other three
  forms feeding it are the known dump tag-flattening
  limitation (`spruce_log.md` §1.3).
- **Negative consumers**: hanging sign (6 stripped log + 2
  iron_chain) and shelf (6 stripped log) take stripped *log*,
  never stripped wood — species-and-form exactness recorded in
  `stripped_spruce_log.md` §1.4 so those waves do not wire an
  any-of group that accepts this block. Generic consumers that
  do accept it: campfire (3× `#logs`), smoker (4× `#logs`),
  charcoal smelting.
- Natural generation: **none**. Stripped wood never generates
  in trees; sapling growth outputs spruce_log only. Structure
  palettes use logs/stripped logs (⚠ [verify] taiga-village
  palette at structure scoping; stripped wood is not in the
  documented palette).

## 2. ZaCraftntion today (HEAD `ea10d2b`, post waves 11–12 + item fix)

The descriptor landed wave 11 and stripped spruce wood rode it
as pure data; the wave-16 item-row bug never touched spruce
(its rows were hand-added). Verified in tree:

- **States**: form 3 of the spruce descriptor row
  (`builtin.rs` `WOOD_SPECIES`, spruce states
  `[[210,209,211],[213,212,214],[216,215,217],[219,218,220]]`,
  axis order x/y/z), i.e. **218 = axis=y, 219 = axis=x,
  220 = axis=z**; keys `zc:stripped_spruce_wood`,
  `…/axis_x`, `…/axis_z`, all `opaque_cube(…, 2.0, ToolTag::Axe)`.
  `STRIPPED_SPRUCE_WOOD` const = 218.
- **Map 34 correct in both encodings, descriptor authoritative**:
  descriptor row `map_inner: 34, map_bark: 26, map_wood: 34`;
  `log_map_color` matches form 3 to the `_ => map_inner` arm
  (34 every axis), and `log_map_color_for_key` overrides props
  at the end of `apply_minecraft_props`, so `BlockProps.map_color`
  is 34 for 218/219/220 regardless of the hand prefix arm
  underneath (which also computes 34 here via its
  `stripped || !axis_` rule — correct for this form, wrong
  formula for wood form generally, masked by the override;
  gap 5). The §1.2 coincidence is live in code: form 2 reaches
  34 via `map_wood`, form 3 via `map_inner` — same value,
  different fields, exactly as Minecraft requires.
- **Item + drop correct**: `fuel_block("zc:stripped_spruce_wood",
  STRIPPED_SPRUCE_WOOD, 300)`, stack 64; default drop = base key
  before `/` (wave-12 axis-variant fix), so lying states drop
  the one item. The wave-16 guard test
  (`every_log_form_and_recipe_key_resolves_to_item`) covers this
  form's key resolution generically.
- **Appearance correct**: meshing `LOG_TILES` spruce row
  `[end 81, side 82, stripped_end 83, stripped_side 84]`;
  `tile_for_face` generic arm sets `stripped = form % 2 == 1`,
  `wood = form >= 2`, `end_face = !wood && …`, so form 3 takes
  `(true, false)` → stripped-side tile 84 on **all six faces**,
  never the stripped end cap 83. Faithful
  `stripped_spruce_log.png` bundled in both packs; Minecraft
  has no dedicated stripped-wood texture either — it reuses
  the stripped log side texture, so nothing is missing.
- **Placement/anchor generic**: sim clicked-face axis via
  `log_family`/`log_family_state` (form preserved); leaves
  anchor via `is_log` + `in_logs_tag: true` (anchors any
  species' leaves, `#logs`-correct); creative inventory hides
  axis variants 219/220 semantically (`log_family` axis ≠ 1 in
  `zc-ui`), showing the axis=y item once.
- **Both recipes present as data**: `4× zc:stripped_spruce_log
  → 3 zc:stripped_spruce_wood`, exact-key ingredient (mixed
  forms/species refuse by construction), `needs_table: false`;
  and `SPRUCE_LOGS` any-of (all four forms) → 4 spruce_planks,
  species-exact, never oak. Shape fidelity (reject 1×4) is
  approximated away by the count-based model, accepted
  programme-wide.
- **But the 4→3 is one-key-unreachable**: `craft_first` scans
  2×2 recipes in `RECIPES` order and the spruce planks recipe
  (any-of ×1, satisfied by stripped logs) precedes the wood
  recipes, so holding ≥1 stripped spruce log and pressing
  craft always makes planks first. The row is correct and
  unit-testable; player reachability waits on the recipe
  chooser/grid decision (documented in the recipe comment,
  owner call since `spruce_log.md` §6 Q2).
- **Strip path half-landed**: viewer axe-strip via generic
  `stripped_form` (form 2 → form 3 same axis, 1 durability,
  use beats place) — but the whole block sits inside
  `if self.survival`, so **creative axe-stripping does
  nothing**, where Minecraft strips in creative at no
  durability cost. Same shared bug recorded in
  `stripped_oak_log.md`; durable home is a zc-sim use-on-block
  path, not the viewer. Axe on stripped wood itself correctly
  no-ops (`stripped_form` returns `None` for form 3).
- **Survival source still blocked upstream**: both production
  paths need spruce forms that have no survival source yet —
  no taiga worldgen, sapling stalls at stage 1, no
  spruce_leaves (`spruce_log.md` B3/B4). Today stripped spruce
  wood is creative-inventory / `/give`, plus strip/craft once
  its ingredients are placed or given.
- **No test names this block**: grep of `crates/*/tests/`
  finds no spruce-family assertions beyond the generic
  key-resolution guard and a spruce_planks inventory line.
  Map 34×3, tile-84-all-faces, strip 217→220, drop-by-axis
  and recipe negatives are unasserted (§4 list).
- Shared consumers absent as everywhere: fire engine (5/5
  data inert), furnace (fuel 300 + charcoal inert),
  campfire/smoker blocks (`#logs` ingredient), note-block
  instrument field (no such schema field; friction/push/spawn
  defaults already correct for an opaque cube).

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | 4→3 recipe reachability | grid arrangement disambiguates | row landed; planks-first one-key order makes it unreachable while ≥1 stripped log held | Medium — owner priority/chooser call, blocks reachability not data |
| 2 | Creative axe-strip | strips, no durability cost | viewer strip survival-gated; creative does nothing | Low–Medium — shared bug, S hoist or sim use-on-block |
| 3 | Survival ingredient source | taiga trees / sapling growth | no taiga, sapling stalls, no spruce_leaves | High for loop, separate family waves |
| 4 | Tests | — | no assertion names stripped spruce wood; map 34 is triple-coincidence (§1.2) | Low–Medium — exactly the pin clones pass silently |
| 5 | Map logic duplicated | one data source | descriptor override wins; hand prefix arm underneath computes wood-form colour by a wrong formula | Low — drift risk; descriptor-driven props still open |
| 6 | Stripped-grain UV rotation, lying axis | grain runs along axis on caps too | absent, all pillars | Low–Medium, shared; stripped wood exposes it on all faces |
| 7 | Fire/fuel/charcoal/campfire/smoker | 5/5, 300, charcoal, `#logs` | data present, no engines/blocks | Low, shared deferrals |
| 8 | Row itself (states/item/tiles/map 34/recipes/strip/anchor/planks-out) | §1 | **landed correct, waves 11–12** | None — verified this file |

## 4. Parity plan (delta only)

1. **Land the exact assertions** (no production code): map
   table 209→34, 210/211→26, 212–214→34, 215–217→34,
   **218/219/220→34** via both `log_map_color` and registry
   `props.map_color`, with one divergent species beside it
   (acacia wood 21 vs stripped wood 15) so the form rule —
   not the value — is what is pinned; `tile_for_face` = 84 on
   all 6 faces for 218/219/220 and never 83; drop of 219/220
   = `zc:stripped_spruce_wood`; `stripped_form(217) = 220`,
   `stripped_form(220) = None`; recipes: 4 stripped spruce
   logs → 3 stripped spruce wood (direct match), 3 → none,
   2 stripped + 2 unstripped → none, 2 spruce + 2 oak
   stripped → none, 1 stripped spruce wood → 4 spruce_planks
   (not oak); placement side-face → axis=x/z form 3; oak
   leaves beside 218 at distance 1. Size **XS tests**.
2. **Recipe priority decision** (gap 1, inherited): planks-
   first with wood rows present-but-one-key-unreachable until
   chooser/grid (standing recommendation), or wood-first.
   Decide once for all species; do not fake `needs_table`.
3. **Creative strip** (gap 2): hoist the viewer strip block
   out of the survival gate (durability only in survival) as
   the S fix, or fold into the zc-sim use-on-block migration
   with the other strip consumers. Shared, not spruce-only.
4. Descriptor-driven props (gap 5) and UV rotation (gap 6):
   shared cleanups, record don't block.
5. `--` scope: row + map 34 + appearance + item + both
   recipes + strip target + anchor already landed; with the
   §4.1 assertions this block is at family-criteria parity.
   Recipe reachability, creative strip, survival source and
   fire/furnace consumers are recorded shared deferrals, none
   stripped-wood-specific. Mark with the spruce family
   grouping per `spruce_log.md` §6 Q4.

## 5. Architecture blockers

- **B1 (shared, decision): recipe chooser / grid UI.** The
  only thing between the landed 4→3 row and player
  reachability; count model already enforces exact
  species+form and 2×2 class.
- **B2 (shared): use-on-block in zc-sim.** Strip lives in the
  viewer survival path; creative strip, bone meal, brush and
  hoe/shovel actions all want the same sim-owned interaction.
  Generic `stripped_form` already gives the right answer for
  this block — only the call site is gated.
- **B3 (survival loop, inherited):** spruce_leaves + growth
  placer + taiga. Stripped spruce wood inherits the missing
  ingredient source twice over (craft and strip paths both
  start from unobtainable spruce forms); nothing
  stripped-wood-specific to build.
- **B4 (shared, pre-existing):** fire engine,
  furnace/charcoal, campfire/smoker, lying-grain UV rotation,
  props prefix arms vs descriptor. Data (5/5, fuel 300,
  map 34) already landed with the row.
- Non-blockers checked: id space (302/65536), atlas
  (112/256), save palette (slash keys), lighting/physics
  (opaque cube), item stack/fuel, creative-inventory hiding,
  key-resolution guard coverage.

## 6. Open questions for owner

1. Recipe priority (inherited, still open): planks-first
   until chooser/grid (recommended), or wood-first? One
   decision covers every species' 4→3 rows at once.
2. Creative-strip S hoist now, or wait for zc-sim
   use-on-block migration (recommended if that migration is
   near; the hoist is small either way)?
3. `--` for stripped spruce wood once §4.1 assertions land,
   with reachability/creative-strip/source as recorded
   deferrals (recommended), or hold for the sapling loop?
4. Descriptor-driven props now (deletes the spruce prefix arm
   whose wood-form formula is wrong under the override), or
   keep arms + cross-form map table test?

## Uncertainty flags

- Map 34 all axes: Wiki-sourced (Stripped Log list + spruce
  inner 34), dump carries no map colours; cross-checked in
  `spruce_log.md` §1.2 three ways, no conflict. The
  stripped-wood-specific step — form 3 takes inner, not
  `map_wood` — is invisible in spruce because both are 34;
  it is pinned by acacia/cherry/pale divergence, and our
  `log_map_color` already encodes it that way.
- 4 stripped logs → 3 stripped wood: **dump-verified by
  direct read** this file (2×2 shape, exact ingredient,
  count 3). Planks-out from this form: Wiki, dump tag
  flattening. Already implemented via `SPRUCE_LOGS`.
- Sound Wood / bass / 5/5 / fuel 300 / charcoal / JE lava
  quirk: Wiki-generic log rules, low risk.
- Structure generation: believed none; [verify]
  taiga-village palette at structure scoping.

## Size estimate

**XS**: assertions only (§4.1) for family-criteria parity; zero
new states/items/tiles/recipes/code paths. The row shipped in
wave 11, its recipe in wave 12 — this block is a test list and
two shared decisions (recipe priority, creative strip) away
from done, with the survival source inherited from the family.
