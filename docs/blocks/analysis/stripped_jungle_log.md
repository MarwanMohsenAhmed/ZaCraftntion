# stripped_jungle_log — deep analysis

Block-by-block parity programme. This is the stripped variant of the
jungle log family; the family spec, descriptor argument, generation
and owner questions live in `jungle_log.md` and are **not** re-derived
here. This file confirms only what is stripped-specific: map colour,
sound, recipes, the strip interaction, and the cocoa-support
question `jungle_log.md` §1.4 left open. Sources: minecraft-data Java
26.1 local dump (blocks/items/recipes, read directly), Minecraft Wiki
(Cocoa / Wood / Log semantics), our code at HEAD `3343b38` (registry
221 states, tiles 85/256, species descriptor + spruce family landed
in wave 11). Uncertainties flagged **[verify]**, never invented.

Headline: mechanically jungle_log with stripped appearance, map
colour **10 DIRT on all axes**, generic wood sound — and the cocoa
answer reverses `jungle_log.md`'s guess: **cocoa pods support on all
four jungle forms** (log, wood, stripped log, stripped wood), so
stripping a cocoa-bearing trunk does **not** pop its pods. The
support predicate is species-level (`#jungle_logs`), not exact-block.
At committed HEAD the whole jungle family is still absent; a parallel
uncommitted working-tree change observed while writing adds
birch/jungle/acacia/cherry families on the descriptor (jungle row
`map_inner: 10, map_bark: 34, SoundGroup::Wood` — consistent with
this file, but ids there are provisional, unverified by this
analysis, and not claimed here).

## 1. Minecraft spec (stripped-specific, confirmed)

### 1.1 Row (dump-verified)

`minecraft:stripped_jungle_log`, block id 63, states 177–179,
`axis ∈ {x,y,z}` default y (state 178). Hardness **2.0**, blast
**2.0**, `mineable/axe`, no harvest-tool requirement (drops itself
by hand; drop item 151 = itself), filterLight 15, emission 0, opaque
full cube, stack 64. Break ticks as jungle_log (hand 60, wooden axe
30, diamond axe 8; `jungle_log.md` §1.1). Stripped grain
(`stripped_jungle_log`) on the four side faces, stripped end grain
(`stripped_jungle_log_top`) on the axis-perpendicular faces.
Placement axis from clicked face; any axis drops the one item.
Silk Touch / Fortune no effect. Explosion drop decay 1/power
(shared, unimplemented).

### 1.2 Map colour and sound — two of the confirmations asked for

- **Map colour 10 DIRT on all three axes.** Jungle pair is inner
  10 / bark 34 (`jungle_log.md` §1.2: axis=y → 10, lying unstripped
  → 34); stripped forms show the inner colour everywhere, so a
  lying stripped jungle log is 10 where a lying unstripped one is
  34. Clone traps: oak stripped arm gives 13 all axes (right shape,
  wrong number); jungle axis rule without the stripped exception
  gives 34 lying (wrong); spruce stripped gives 34 all axes (the
  bark number here, coincidence trap). Descriptor form already
  landed: `log_map_color` returns `map_inner` when `form % 2 == 1`
  (stripped) or axis=y — jungle row needs only `map_inner: 10,
  map_bark: 34`. **[verify]** 10-all-axes against a Mojang
  data-generator report / in-game map before `--`; dump carries no
  map colours, value is Wiki-table + oak-pattern inference
  (carried from `jungle_log.md` §1.2, still open).
- **Sound: generic wood.** Jungle has no species sound type
  (exceptions are cherry `CHERRY_WOOD`, bamboo, mangrove roots);
  stripped and unstripped share `SoundGroup::Wood`, which is also
  what the descriptor row carries. Note-block instrument bass,
  friction 0.6, piston push NORMAL, opaque redstone conductor,
  suffocates, valid mob-spawn surface. ⚠ Wiki-generic log rules;
  dump carries none of these fields.
- Flammability ignite 5 / burn 5, fuel **300 ticks**, smelts to
  charcoal, `logs_that_burn` member, JE lava does not ignite logs
  directly. ⚠ Wiki-generic, same as unstripped.

### 1.3 Cocoa support — the open question, answered

`jungle_log.md` §1.4 guessed exact-`jungle_log`-only support
("stripping a trunk pops its pods"). **That guess is wrong.**
Minecraft Wiki (Cocoa page): "A cocoa pod can be placed on jungle
logs, jungle wood, stripped jungle logs and stripped jungle wood";
the Wood page likewise: cocoa beans place "on the side of both
jungle logs and stripped jungle logs". Consequences:

- Support set = all four jungle family forms, any axis — i.e. the
  `#jungle_logs` tag. Descriptor predicate when cocoa lands:
  `log_family(id)` species == jungle, **form/axis irrelevant**.
  This is *easier* than the exact-block quirk feared: no
  form-sensitive identity needed for cocoa (species identity still
  is — oak/spruce/etc. never support, planks never support).
- Stripping a trunk (log → stripped log, wood → stripped wood)
  keeps every pod alive. Axe-strip and cocoa farming compose:
  strip first or after, pods survive either way.
- Placement is side-face only (pod occupies the horizontal
  neighbour cell, facing away from support); support removed /
  piston-pushed / flowing water → pod pops and drops beans
  (age 2 → 3 beans, younger → 1 **[verify exact]**). Growth
  age 0→1→2 random tick, bone-mealable. Worldgen pods only on
  natural jungle trees, never sapling-grown (`jungle_log.md`
  §1.4) — unchanged.
- **[verify]** against decompiled `CocoaBlock.canSurvive` /
  Mojang tag data in the cocoa wave: Wiki is consistent and
  uncontradicted, but the local dump has no behaviour/tag fields
  to confirm `#jungle_logs` membership mechanically. Do not
  implement the exact-block version on the old guess.
- Cocoa block itself (dump: id 396, hardness 0.2, blast 3.0,
  12 states age 0–2 × facing, filterLight 0) is its own
  BLOCK-LIST row; nothing cocoa-shaped belongs in this block's
  implementation beyond the species predicate above.

### 1.4 Strip interaction (how this block comes to exist)

- Axe-use on placed `jungle_log` (any axis) → stripped, **same
  axis**, 1 axe durability, irreversible, no drop. Use beats
  placement; sneaking does not prevent stripping. Pods on the
  trunk survive (§1.3).
- Axe-use on `jungle_wood` → `stripped_jungle_wood`, **not** this
  block. Axe-use on stripped jungle log itself: nothing
  (placement proceeds normally).
- No other production path: dump `recipes.json` has **no recipe
  resulting in stripped_jungle_log** (verified: result id 151
  absent), and it does not generate in trees. No structure is a
  meaningful source **[verify]** jungle temple / shipwreck
  palettes (`jungle_log.md` §1.6) — renewable source is stripping
  tree logs only.

### 1.5 Recipes — where stripped is load-bearing (dump-verified)

Item ids resolved from 26.1 dump (`stripped_jungle_log` = 151,
`iron_chain` = 400):

| Recipe | Shape | Result |
|---|---|---|
| 1 stripped jungle log → jungle planks | shapeless ⚠ | 4 `jungle_planks` |
| 4 stripped jungle log → stripped jungle wood | 2×2 `[[151,151],[151,151]]` | 3 `stripped_jungle_wood` (162) |
| 6 stripped jungle log + 2 iron chain → jungle hanging sign | chains top corners, logs 2 rows of 3 | 6 `jungle_hanging_sign` (1004) |

- ⚠ Planks: dump lists only `jungle_log` (137) → 4 planks;
  stripped/wood variants Wiki-sourced (known dump limitation,
  same as spruce). All four forms feed the species `any_of`
  group — and must never join oak's `LOGS` group (would craft
  oak planks; the parallel working tree's `JUNGLE_LOGS` group is
  the right shape).
- **Standing sign does NOT use stripped logs**: `jungle_sign`
  (992) = 6 jungle planks + 1 stick → 3 (dump-verified). Only
  the **hanging** sign consumes stripped logs, species-exact:
  unstripped jungle log must be rejected (negative test §4).
- Tags: `jungle_logs`, `logs`, `logs_that_burn`, `mineable/axe`.
  `#logs` consumers: campfire (3), smoker (4), leaf-decay anchor
  for any species' leaves (form/axis irrelevant — already generic
  via `is_log` at HEAD).

## 2. ZaCraftntion today

- **Committed HEAD `3343b38`: jungle family absent entirely** —
  no registry row, item, tile or recipe for any jungle form;
  `jungle` hits are planks (175), sapling (189/194), their tiles
  and items. But the architecture blocker from `jungle_log.md`
  is **paid**: wave 11 landed `WOOD_SPECIES` descriptor
  (`states[form][axis]`, sentinel 0, `map_inner`/`map_bark`/
  `sound`), const `log_family` / `log_family_state` / `is_log` /
  `stripped_form` / `log_map_color`, generic meshing `LOG_TILES`,
  sim clicked-face axis, viewer strip via `stripped_form`, leaves
  anchor via `is_log`. Spruce family (209–220) is the worked
  example; jungle is now a data row, not clone #3.
- **Parallel uncommitted work observed** (not this analysis, not
  verified, ids provisional): birch/jungle/acacia/cherry family
  rows + descriptor entries + props arms + `JUNGLE_LOGS` recipe
  group in the working tree. Jungle descriptor values match §1.2
  (inner 10 / bark 34 / Wood) and its props arm encodes
  stripped-or-axis-y → 10 else 34. If that lands as-is, this
  block's remaining gaps reduce to §3 rows 4–6 (recipes beyond
  planks, cocoa, signs) plus test coverage. This file claims no
  ids either way.
- **Props are still per-species prefix arms**, not descriptor-
  generated: each species adds a `starts_with` arm with its map
  pair hardcoded (spruce arm at HEAD; jungle arm in the parallel
  tree). Works, but the arm is the one place a new species can
  still clone wrong (e.g. `starts_with("zc:jungle")` would
  swallow planks/sapling — current arm correctly enumerates
  `jungle_log`/`stripped_jungle`/`jungle_wood`). Descriptor-
  driven props (blast 2, 5/5, `log_map_color`, species sound)
  would delete the class; recorded, not blocking.
- **Cocoa: absent entirely** — no block, item, or support code
  in `crates/` (grep: zero). When it lands, predicate is
  species==jungle any form (§1.3); descriptor already exposes it.
- **Signs: absent entirely** — no sign/hanging-sign block, chain
  item, campfire or smoker. Hanging sign is block-entity text +
  attached/rotation/waterlogged states (dump: 64 states) — a
  sign-system wave; this block is only an ingredient row in it.
- **4→3 wood recipes: absent for every species** at HEAD
  (oak/spruce included); recipe model (count ingredients +
  summed `any_of`, `needs_table`, `craft_first`) can express
  4× stripped → 3 stripped wood as exact single-key counts, but
  summed `any_of` must not be used (2 stripped + 2 unstripped
  would wrongly craft). Planks-vs-wood one-key priority
  collision inherited from `spruce_log.md`.
- **Textures**: Faithful source present unbundled both
  resolutions: `stripped_jungle_log.png` (side) +
  `stripped_jungle_log_top.png` (end) under
  `~/workspace/faithful-ref/{f32,f64}/…/block/` (verified listing;
  parallel tree already copies jungle tiles in). Stripped wood
  reuses the side tile all faces. Atlas 85/256 at HEAD — no
  capacity issue. Bundle per Faithful License v4 hygiene.
- Engines ready once row exists: mining/loot (axe, self-drop by
  hand), blast/piston/spawn/conduction/suffocation via opaque
  cube, save palette (key-based), lighting (opacity 15), strip
  via `stripped_form`, anchor via `is_log`.

## 3. Gap table

| # | Gap | MC | Ours (HEAD) | Severity |
|---|---|---|---|---|
| 1 | Existence | 3 states + 1 item + 2 tiles | absent (parallel tree adding family) | **High** for block; XS data on descriptor |
| 2 | Map colour | 10 all axes **[verify Mojang]** | no row; oak clone → 13, axis-rule clone → 34 lying, spruce clone → 34 all | Low, the field clones get wrong |
| 3 | Strip production | axe on jungle_log, axis kept, pods survive | generic `stripped_form` ready; no jungle target row at HEAD | Medium — falls out of family row |
| 4 | Cocoa support | all 4 jungle forms (`#jungle_logs`) | no cocoa block/predicate; old exact-block guess now corrected | Medium — cocoa wave; predicate design settled here |
| 5 | Recipes | →4 planks; 4→3 stripped wood; hanging-sign ingredient | planks exist, no log input at HEAD; wood recipe missing all species; no sign/chain items | Medium; sign part is sign-system wave |
| 6 | Survival source | jungle trees → strip | no jungle biome/tree; sapling stalls stage 1; creative/crafting-first only | **High** for `--`, terrain programme |
| 7 | Sound/flammability/fuel | Wood, 5/5, 300, charcoal | fields + descriptor sound ready; no fire/furnace consumer | Low, shared |
| 8 | Props generation | data-driven | per-species prefix arm, pair hardcoded | Low architectural debt |

## 4. Parity plan (delta on `jungle_log.md` §4)

1. Land with the jungle family as descriptor data (whether via
   the parallel tree or a fresh wave): form-1 row — 3 states
   (keys `zc:stripped_jungle_log`, `…/axis_x`, `…/axis_z`),
   1 `fuel_block(…, 300)` item, 2 tiles (stripped side/end;
   stripped wood reuses side). Descriptor `map_inner: 10,
   map_bark: 34, sound: Wood`; props blast 2, map 10 all axes,
   5/5, drop self. Allocation is part of family 12 states /
   4 items / 4 tiles — ledger assigns, this file claims none.
   BLOCK-LIST line 84, interleaved; mark with family.
2. Strip: nothing jungle-specific — `stripped_form` already
   routes log→stripped and wood→stripped-wood same axis;
   stripped is a no-op. Verify viewer durability −1 and
   use-beats-placement still hold for the new species.
3. Recipes: stripped joins `JUNGLE_LOGS` any-of → 4 jungle
   planks (never oak group); add `4× stripped_jungle_log → 3
   stripped_jungle_wood` exact-key with the other species'
   4→3 recipes in one change, planks-first priority documented.
   Hanging-sign recipe deferred to sign wave with chain item +
   sign block-entities; species-exactness recorded now.
4. Cocoa (own wave): support predicate species==jungle, any
   form/axis, side-face placement; strip-in-place must not pop
   pods. Verify §1.3 against decompiled/tag data first.
5. Tests (stripped-specific, exact): map 10 on x/y/z (and
   unstripped lying = 34 contrast); strip axis=z jungle_log →
   stripped axis=z, durability −1; axe on stripped → no strip,
   placement proceeds; axe on jungle_wood → stripped wood (not
   this block); each form → 4 jungle planks, never oak;
   4 stripped → 3 stripped wood; 2 stripped + 2 unstripped →
   no wood; hanging-sign negative (when signs land): 6
   unstripped + 2 chain → no sign; cocoa (when landed): pod
   places on all 4 forms, survives stripping its support, pops
   when support broken, refuses oak log and jungle planks;
   oak leaves beside stripped jungle log distance 1, no decay;
   meshing axis=x East/West = stripped end tile, other faces
   stripped side; both packs resolve both tiles, not `missing`;
   mining hand 60 / wooden axe 30 self-drop.
6. `--` scope: inherits family criteria — states+item+tiles+
   axis placement+strip+planks/wood recipes+map 10+anchor.
   Cocoa, hanging signs, jungle biome/mega-tree, fire/furnace
   are recorded shared deferrals, not silent gaps. Correct
   `jungle_log.md` §1.4 guess when that file is next touched
   (support is all-forms; stripping does not pop pods).

## 5. Architecture blockers

- **B1 (resolved since `jungle_log.md`)**: species descriptor
  landed wave 11; jungle/stripped are data. Remaining debt:
  props still per-species prefix arms (§2) — optional cleanup,
  each new arm is a fresh clone-trap surface.
- **B2 (cocoa system)**: pod block (12 states, facing attachment
  geometry, growth, bone meal, pop-on-support-loss, bean item/
  dye/cookie consumers). This block only supplies the support
  predicate; do not fake cocoa as a sapling-like cross.
- **B3 (sign system)**: hanging sign block-entities + chain
  item, as `stripped_spruce_log.md` B2. Ingredient identity
  only here.
- **B4 (source chain)**: jungle leaves (2.5% sapling loot),
  small/mega tree growth, jungle biomes — `jungle_log.md` §4.4,
  unchanged. Row ships creative/crafting-first until then.
- **B5 (shared)**: strip in viewer not zc-sim use-on-block;
  shaped-recipe approximation + craft priority; fire/furnace
  consumers for 5/5 + fuel 300 + charcoal; lying-log bark UV
  rotation (stripped grain included); explosion drop decay.
- Non-blockers checked: id space, atlas (85/256), save palette,
  sapling-arm capture (`starts_with("zc:jungle")` drop chain is
  inside the `_sapling` props arm; `zc:stripped_jungle_log`
  cannot be captured), engines species-agnostic.

## 6. Open questions for owner

1. Allocate/mark all 12 jungle family states together
   (recommended; stripped interleaved at BLOCK-LIST 84, wood 95,
   stripped wood 103) vs strict list order stranding strip
   target for waves? (Parallel tree appears to have chosen
   together — confirm and this closes.)
2. `--` for stripped jungle log before cocoa + hanging signs
   exist (recommended: yes — both are separate system waves;
   support/ingredient identity recorded here), or hold?
3. Map colour 10-all-axes: accept Wiki+pattern inference for
   `--`, or require Mojang data-generator/in-game verification
   pass (same pass settles every species' pair)?
4. Descriptor-driven props arm now (delete per-species prefix
   arms while species count is small) or keep arms as-is?

## Uncertainty flags

- Map 10 all axes: Wiki inner colour + stripped-pattern
  inference; dump has no map colours. No conflicting source.
  Verify before `--` (§6 Q3).
- Cocoa all-forms support: Minecraft Wiki Cocoa + Wood pages,
  consistent; local dump cannot confirm behaviour/tags.
  **[verify]** decompiled `CocoaBlock.canSurvive` in cocoa wave.
  This supersedes `jungle_log.md` §1.4's exact-block guess.
- Planks from stripped variant: Wiki; dump lists jungle_log
  only (known limitation). Stripped-wood and hanging-sign
  recipes dump-verified including counts (4→3, 6+2→6); no
  recipe creates stripped_jungle_log (dump-verified absence).
- Sound Wood / bass / 5/5 / fuel 300 / charcoal: Wiki-generic
  log rules; jungle having no species sound type is
  Wiki-consistent (cherry/bamboo exceptions documented as such).
- Cocoa age drop counts (3 mature / 1 young) and structure
  palettes: carried `[verify]` from `jungle_log.md`.
- Parallel working-tree family implementation: observed, not
  reviewed or tested by this analysis; HEAD statements above
  are the committed baseline.

## Size estimate

**XS as data** inside the jungle family wave (3 states + 1 item +
2 tiles + recipe-group membership, zero behaviour code — descriptor,
strip, anchor, meshing all generic since wave 11). Cocoa block
S–M own wave; sign system separate; jungle source chain L
terrain programme (`jungle_log.md`).
