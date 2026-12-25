# acacia_wood — deep analysis

Block-by-block parity programme. Wood (bark-all-faces) form of the
acacia log family; family spec in `acacia_log.md`, stripped delta in
`stripped_acacia_log.md`, wood-form map-colour correction in
`oak_wood.md` §1.2 — none re-derived here. This file verifies the
acacia-specific headline — **map colour 21 COLOR_GRAY, neither
inner 15 nor bark 11** — and audits the landed row against current
code. Sources: minecraft-data Java 26.1 local dump (direct read for
this file), Minecraft Wiki `Wood` infobox + `Map item format`
colour table (re-checked by web search for this file), our code at
HEAD `b82881d` (registry 302 states). Headline: **the block row,
descriptor, map colour, tiles, and both recipes are landed and
correct — but the item does not exist.** `zc-items` has no
`zc:acacia_wood` (nor any birch/jungle/acacia/cherry/dark-oak/
mangrove log-family item), so breaking acacia_wood drops nothing,
the 4→3 recipe can never fire (ingredient and result keys both
unresolvable), and wood→planks is equally dead. Creative placement
works because the creative inventory is registry-driven. This is
the wave-12 species-adder's missing step, and acacia_wood is where
it is most visible because its map colour proves the descriptor
landed while its economy did not.

## 1. Minecraft spec (wood-specific, confirmed)

### 1.1 Row

`minecraft:acacia_wood`, block id 75, states 213–215,
`axis ∈ {x,y,z}` default y (dump-verified by direct read:
hardness **2.0**, resistance/blast **2.0**, `mineable/axe`,
filterLight 15, emission 0, opaque, stack 64, drops item 175 =
acacia_wood). No correct-tool requirement: drops itself by hand
(hand 60 ticks, wooden axe 30, diamond axe 8, as acacia_log).
Defining trait vs acacia_log: **grey bark texture on all six
faces** — no orange end-grain caps. Axis is still real state:
placement orientation (clicked face: top/bottom→y, north/south→z,
east/west→x), bark-grain direction, and which stripped state
axe-stripping produces. Breaking any axis drops the one
acacia_wood item. Tags (Wiki, re-checked): `acacia_logs`, `logs`,
`logs_that_burn`, `mineable/axe` (block and item). Sound generic
wood (acacia has no species sound type), note-block bass,
friction 0.6, push NORMAL, opaque redstone conductor, suffocates,
mob-spawn surface. Flammability ignite 5 / burn 5, fuel 300
ticks, smelts to charcoal, JE no-direct-lava-ignition quirk.
⚠ Wiki-generic log rules; the dump carries none of these fields.

### 1.2 Map colour — 21 COLOR_GRAY, neither inner nor bark ✔ verified

Acacia is the proof species for the wood-form constant
(`oak_wood.md` §1.2): log pair is **inner 15 COLOR_ORANGE /
bark 11 STONE**, stripped forms are 15 on all axes, but
**acacia_wood is 21 COLOR_GRAY on all three axes** — a third
value, underivable from the pair by any inner/bark formula.
Re-verified for this file from two independent Wiki reads:

- `Wood` infobox lists one map colour per species in order
  (oak 13, spruce 34, birch 2, jungle 10, **acacia 21**, dark
  oak 26, mangrove 28, cherry 43, pale oak 11, crimson 54,
  warped 57) — where `Log` lists pairs.
- `Map item format` colour table row **21 COLOR_GRAY** lists
  "Acacia **Wood**" alongside grey wool/carpet/concrete; acacia
  log appears under 15 (vertical) / 11 (side) elsewhere, wood
  appears only under 21, unqualified by axis.

Full acacia family map table (the anti-clone pin):

| Form | axis=y | axis=x/z |
|---|---|---|
| log | 15 | 11 |
| stripped log | 15 | 15 |
| **wood** | **21** | **21** |
| stripped wood | 15 | 15 |

Clone traps, all silent: inner-copy → 15/15 (orange, wrong);
bark-copy → 11/11 (wrong); log axis-rule → 15/11 (both wrong);
planks-copy → 15 (planks are 15, wrong); spruce-wood copy →
34 (wrong). Only a stored per-species constant (`map_wood`)
expresses it — which is why acacia, not oak, is the regression
test that matters: oak/spruce/birch/jungle/mangrove wood =
inner and dark oak is degenerate, so a formula bug passes
6 of 9 species and fails acacia/cherry/pale.
⚠ Still Wiki-sourced (dump has no map colours); two agreeing
reads + the grey-bark/orange-planks visual identity make 21
high-confidence. A Mojang data-generator pull remains the
definitive settle, same pass as cherry 43 / pale 11.

### 1.3 Recipes — dump-verified

| Recipe | Shape | Result |
|---|---|---|
| 4 acacia_log → acacia_wood | 2×2 `[[138,138],[138,138]]` | **3** acacia_wood (175) |
| 4 stripped_acacia_log → stripped_acacia_wood | 2×2 `[[152,152],[152,152]]` | **3** stripped_acacia_wood (163) |
| 1 acacia_wood → acacia_planks | shapeless ⚠ | 4 acacia_planks (40) |

- Both 4→3 recipes verified by direct read of 26.1
  `recipes.json` for this file (acacia_log item 138,
  stripped log 152, wood 175, stripped wood 163). Ingredient
  exact species + exact form: 2 log + 2 stripped crafts
  nothing; acacia_wood is not an ingredient (one-way, lossy:
  4 logs → 3 wood → 12 planks vs 16 direct; building block,
  not storage).
- 2×2 = inventory-grid legal, no table required.
- ⚠ Planks row: dump lists only acacia_log (138) → 4 planks;
  wood/stripped variants are Wiki `#acacia_logs` semantics
  (known dump tag-flattening, `acacia_log.md` §1.3).
- Other consumers: campfire (3× `#logs`), smoker (4× `#logs`),
  charcoal smelting. No species-exact consumer names
  acacia_wood (hanging sign/shelf take stripped *log*).
- Axe-strip: axe-use on placed acacia_wood (any axis) →
  stripped_acacia_wood same axis, 1 durability, irreversible,
  no drop; use beats placement, sneak does not prevent.
  Second production path for stripped wood.
- Natural generation: **savanna villages** (Wiki `Wood`:
  "Acacia wood can generate in savanna villages") — unlike
  spruce_wood's believed-none. Trees/sapling growth output
  acacia_log only, never wood. Structure palette ⚠ [verify]
  exact buildings/axes at structure scoping; recorded here so
  the savanna-village wave does not omit it.

## 2. ZaCraftntion today (HEAD `b82881d`, post wave 12)

- **States/descriptor correct**: acacia row in `WOOD_SPECIES`
  (`builtin.rs`): states `[[246,245,247],[249,248,250],
  [252,251,253],[255,254,256]]` (axis x/y/z), so acacia_wood
  **251 = axis=y, 252 = x, 253 = z**; keys `zc:acacia_wood`,
  `zc:acacia_wood/axis_x`, `zc:acacia_wood/axis_z`, all
  `opaque_cube(…, 2.0, ToolTag::Axe)`. `ACACIA_WOOD` const 251.
  Row: `map_inner: 15, map_bark: 11, map_wood: 21`,
  `SoundGroup::Wood`, `in_logs_tag: true`, `planks_yield: 4`.
- **Map colour 21 correct in both encodings that matter**:
  `log_map_color` per-form match (form 2 → `map_wood` = 21,
  all axes; form 0 lying → 11; forms 1/3 → 15), and the
  descriptor-authority override `log_map_color_for_key` applied
  at the end of `apply_minecraft_props`, which overwrites the
  stale per-species props arm. ⚠ That arm still computes
  `stripped || !axis_ → 15 else 11` for acacia_wood — dead
  value, overridden before anyone reads it, but it is exactly
  the wrong formula sitting in the tree: if the override is
  ever reordered/removed, acacia_wood silently becomes 15/11
  and only this species (plus cherry/pale) notices. Same
  duplication debt as `spruce_wood.md` gap 5, here with a
  wrong-not-just-duplicated arm.
- **Appearance correct**: meshing `LOG_TILES` acacia row
  `[end 93, side 94, stripped_end 95, stripped_side 96]`;
  generic `tile_for_face` arm (`wood = form >= 2`) suppresses
  end faces, so 251/252/253 render bark tile 94 on all six
  faces, stripped wood renders 96 on all six. Faithful
  `acacia_log.png` bundled both packs (tiles + pack.toml
  verified); Minecraft has no dedicated wood texture either.
- **Placement/strip/anchor generic**: sim clicked-face axis
  via `log_family` (form preserved); viewer axe-strip via
  `stripped_form` (251→254, 252→255, 253→256); leaves anchor
  via `is_log` + `in_logs_tag`. Creative inventory hides axis
  variants semantically (log axis ≠ y). Known shared bug:
  creative axe-strip does nothing (strip block inside
  `if self.survival`, `stripped_oak_log.md` gap 1).
- **Recipes present as data**: `4× zc:acacia_log → 3
  zc:acacia_wood` and stripped twin, exact-key ingredients,
  `needs_table: false`, placed after planks recipes (one-key
  craft picks planks first — documented owner decision,
  `spruce_wood.md` gap 2). `ACACIA_LOGS` any-of group →
  4 acacia_planks, species-exact.
- **⛔ Items missing — the live break**: `zc-items` `ITEMS`
  contains **no** `zc:acacia_log`, `zc:stripped_acacia_log`,
  `zc:acacia_wood`, or `zc:stripped_acacia_wood` row (grep
  verified; same for birch, jungle, cherry, dark_oak,
  mangrove families — only oak, pale_oak, spruce got item
  rows). Consequences, all silent:
  1. `resolve_loot` default branch: drop key `zc:acacia_wood`
     (base-key fix working) → `item_by_key` → `None` →
     **breaking acacia_wood in survival drops nothing**, any
     axis, any tool. Same for the whole family.
  2. 4→3 recipe: ingredient `zc:acacia_log` unresolvable →
     `craft_first` plan fails → **never fires**, even with
     creative-given logs (there is no item to give).
  3. Wood→planks: `ACACIA_LOGS` group members all
     unresolvable → group contributes 0 → dead. (Acacia
     planks themselves exist as item + `PLANKS` group member,
     so planks→table/sticks still works from creative planks.)
  4. `/give acacia_wood` cannot resolve; fuel 300 unrecorded
     anywhere (no item row to carry it).
  The wave-12 report claimed "fuel 300 items" per species;
  that holds only for spruce (wave 11, hand-added). The
  species-adder script evidently skipped the items step for
  the six wave-12 species. No test caught it: grep of
  `crates/*/tests/` finds no acacia-family assertions, and no
  invariant test asserts every recipe/drop key resolves to an
  item.
- **Survival source blocked anyway**: no savanna biome, no
  acacia_leaves, sapling stalls at stage 1 (no leaning/forking
  placer — `acacia_log.md` explicitly recommends no
  straight-trunk placeholder), no savanna village. Even after
  the item fix, acacia_wood is creative-placed until the
  savanna loop lands; but creative→survival transitions
  (break a placed wood, craft from placed logs) must still
  behave, and today they silently eat the block.
- Shared consumers absent: fire engine (5/5 inert), furnace
  (charcoal; fuel field has nowhere to live until item row),
  campfire/smoker, note-block instrument field.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Item rows, 6 species × 4 forms | item 175, fuel 300, stack 64 | **absent** — drop/recipe/give all silently dead | **High** — silent item loss; wave-12 report overstated |
| 2 | No key-resolution invariant test | — | recipe/drop keys unchecked vs `ITEMS` | Medium — this bug class recurs per added species/block |
| 3 | Stale props arm formula 15/11 | 21 constant | overridden by descriptor authority today | Low–Medium — correct output, wrong code in tree; reorder = silent regression, acacia/cherry/pale only |
| 4 | Recipe priority vs planks | grid disambiguates | planks-first, wood one-key-unreachable (once items exist) | Medium, owner call (inherited) |
| 5 | Survival source | savanna trees + villages | no savanna/leaves/placer/village; sapling stalls | High for loop, separate waves |
| 6 | Tests naming acacia_wood | — | none (map 21/21/21, bark-all-faces, strip, drop) | Low–Medium — 21 is the anti-formula pin, currently unasserted |
| 7 | Bark-grain UV rotation, lying axis | grain along axis | absent, all pillars | Low–Medium, shared |
| 8 | Fire/fuel/charcoal/campfire/smoker | 5/5, 300, charcoal, `#logs` | data inert / fuel homeless until gap 1 | Low, shared deferrals |
| 9 | Row/map/tiles/strip/anchor/recipes-as-data | §1 | **landed correct, wave 12** | None — verified this file |

## 4. Parity plan (delta only)

1. **Add the 24 missing item rows** (birch, jungle, acacia,
   cherry, dark_oak, mangrove × log/stripped/wood/stripped-
   wood): `fuel_block("zc:<key>", builtin::<CONST>, 300)`
   appended to `ITEMS` (append-only ids; order among
   themselves is new allocation, no renumbering). Acacia
   subset: `zc:acacia_log`/245, `zc:stripped_acacia_log`/248,
   `zc:acacia_wood`/251, `zc:stripped_acacia_wood`/254.
   Fix the species-adder script to emit item rows so the next
   family (bamboo/crimson/warped) cannot repeat this. XS data.
2. **Invariant test** (zc-items): every `RECIPES` result,
   ingredient, and any-of key resolves via `item_by_key`;
   every builtin block's `props.drop` key (when `Some`)
   resolves. This one test would have caught gap 1 at wave 12
   and guards every future block wave. XS.
3. **Acacia exact assertions**: `log_map_color` and registry
   props map = 21 for 251/252/253, 15 for 254/255/256,
   log 245→15 / 246,247→11 (full §1.2 table); `tile_for_face`
   bark 94 on all 6 faces × 3 axes; drop of 252/253 =
   `zc:acacia_wood` item; strip 253→256; recipes 4 logs →
   3 wood, 2+2 mixed → none, 1 wood → 4 acacia_planks (not
   oak); oak leaves beside acacia_wood distance 1.
4. **Delete or descriptor-drive the per-species props arms**
   (gap 3) — at minimum the map-colour lines, since
   `log_map_color_for_key` is already the authority; keeping
   a wrong formula under an override is a trap for the next
   editor. Shared cleanup, do once for all species.
5. Recipe priority (gap 4): inherited owner decision,
   planks-first recommended until chooser/grid; do not block
   gaps 1–3 on it — with items landed, wood is craftable via
   direct recipe match and reachable the day a chooser exists.
6. `--` scope: after gaps 1–3, acacia_wood is at
   family-criteria parity (row + map 21 + appearance + strip
   + anchor + both recipe directions + drop). Survival
   source (savanna/village/leaves/placer), fire, furnace,
   campfire/smoker are recorded shared deferrals.
   BLOCK-LIST line 96; mark with family grouping per
   `acacia_log.md` owner questions.

## 5. Architecture blockers

- **B1 (process, live): species-adder completeness.** The
  descriptor made families data-cheap, but "data" spans five
  registries (states, descriptor row, tiles, props, items) +
  recipes; the adder covered four and silently skipped items
  for six species. Fix is the invariant test (plan 2) plus
  adder checklist — without it, every future family risks a
  silent economy hole that placement/creative testing cannot
  see. No engine change needed.
- **B2 (survival loop, inherited):** savanna biome +
  acacia_leaves (28 states) + leaning/forking placer +
  savanna village palette (incl. acacia_wood generation).
  Nothing wood-specific to build; ingredient source only.
- **B3 (shared, pre-existing):** recipe chooser/grid,
  fire/furnace/campfire/smoker, strip in viewer not zc-sim
  (+ creative-strip bug), lying-bark UV rotation, props arms
  vs descriptor duplication.
- Non-blockers checked: id space (302/65536), atlas
  (tiles ≤112/256), save palette (slash keys), lighting/
  physics (opaque cube), creative-inventory exclusion.

## 6. Open questions for owner

1. Item-row fix scope: all 24 rows + invariant test in one
   change (recommended), or acacia only with this marking?
   (Birch/jungle/cherry/dark/mangrove have the identical
   silent-drop bug today.)
2. `--` for acacia_wood after item fix + tests, with
   savanna loop as recorded deferral (recommended), or hold
   for survival source?
3. Props arms: delete map lines now that descriptor override
   is authority (recommended), or keep arms + anti-clone
   tests per species?
4. Recipe priority (inherited): planks-first until chooser
   (recommended) vs wood-first — decide once, all species.
5. Accept Wiki two-read 21 COLOR_GRAY for `--`, or require
   Mojang data-generator confirmation pass (same pass settles
   cherry 43 / pale 11 / mangrove 28-verify)?

## Uncertainty flags

- Map 21 COLOR_GRAY all axes: Wiki two-read verified this
  file (`Wood` infobox order + colour-table row 21 listing
  "Acacia Wood" unqualified); dump carries no map colours.
  High confidence; Mojang pull would be definitive.
- Planks from wood: Wiki `#acacia_logs`; dump lists log only
  (tag flattening). Already implemented via `ACACIA_LOGS`
  (dead until item rows land).
- 4→3 both directions: **dump-verified by direct read** this
  file, exact-form ingredients, count 3.
- Savanna-village generation of acacia_wood: Wiki `Wood`
  natural-generation line; exact structures/axes [verify] at
  village scoping.
- Sound Wood / bass / 5/5 / fuel 300 / charcoal / JE lava
  quirk: Wiki-generic log rules, low risk.
- Item-gap scope: verified by grep at HEAD `b82881d` for all
  six wave-12 species; if a parallel uncommitted change adds
  the rows, gap 1 closes and plan 2 (invariant test) becomes
  the remaining deliverable.

## Size estimate

**XS**: 24 item rows + 1 invariant test + acacia assertions;
zero new states/tiles/code paths. The descriptor work already
paid for everything else — this block is an item row and a
test away from family-criteria parity, and it is the species
whose map colour (21, neither 15 nor 11) proves the
`map_wood` field was necessary.
