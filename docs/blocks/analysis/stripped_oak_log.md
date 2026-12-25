# stripped_oak_log — deep analysis

Block-by-block parity programme. This block **already exists**
(states 127–129) and is the precedent every other stripped variant
was cloned from; the family spec lives in `oak_log.md` and is not
re-derived here. This file verifies the row against Minecraft —
map colour 13 in particular — and audits its recipe consumers
(hanging sign, shelf). Sources: minecraft-data Java 26.1 local
dump (blocks/items/recipes, verified by direct read), Minecraft
Wiki via `oak_log.md` §1, our code at HEAD `894c1c3` (registry 269
states, tiles 101/256). Headline: the row itself is exact —
hardness/blast 2/2, map **13 on all axes**, Wood sound, 5/5,
fuel 300, strip/placement/anchor/meshing all generic since the
wave-11 descriptor. Every gap is a consumer: the 4→3 stripped-wood
recipe is missing despite being expressible today, hanging sign
and shelf systems don't exist, and axe-stripping silently does
nothing in Creative.

## 1. Minecraft spec (stripped-specific, confirmed)

### 1.1 Row

`minecraft:stripped_oak_log`, block id 68, states 192–194,
`axis ∈ {x,y,z}` default y (dump-verified). Hardness **2.0**,
blast **2.0**, `mineable/axe`, no correct-tool requirement (drops
itself by hand, item 148), filterLight 15, emission 0, opaque
full cube, stack 64. Break ticks: hand 60, wooden axe 30, stone
15, iron 10, diamond 8 (Wiki table via `oak_log.md` §1.3).
Stripped grain on the four side faces, ring caps on the
axis-perpendicular faces. Placement axis from clicked face;
breaking any axis drops the one item. Silk/Fortune no effect.
Explosion-destroyed drops itself with probability 1/power in JE
(TNT → 25%) unless `blockExplosionDropDecay` is off.

### 1.2 Map colour 13 — the confirmation asked for

- **Map colour 13 WOOD on all three axes.** Oak's pair is inner
  13 / bark 34 (`oak_log.md` §1.7: unstripped axis=y → 13,
  axis=x/z → 34 PODZOL); stripped forms show the inner colour
  everywhere, so a lying stripped oak log is 13 where a lying
  unstripped one is 34 — stripping visibly changes the map.
  Same rule gives stripped oak wood 13, oak wood 34 all axes.
  ⚠ Wiki-sourced (Log infobox + Stripped Log list); the dump
  carries no map colours. No conflict across sibling analyses
  (spruce 34, birch 2, jungle 10, acacia 15, cherry 36, dark
  oak 26, pale 14 — all inner-on-all-axes).
- **Sound: generic wood** (oak has no species sound type, unlike
  cherry). Note-block instrument bass, friction 0.6, push
  NORMAL, opaque redstone conductor, suffocates, mob-spawn
  surface. ⚠ Wiki-generic log rules.
- Flammability ignite 5 / burn 5, fuel 300 ticks, smelts to
  charcoal, `logs_that_burn` member, JE no-direct-lava-ignition
  quirk. Not compostable. ⚠ Wiki-generic.

### 1.3 Strip interaction (how this block comes to exist)

- Axe-use on a placed `oak_log` (any axis) → stripped, **same
  axis**, 1 axe durability in Survival, **no durability cost in
  Creative (stripping still works)**, irreversible, no item
  drop, strip sound. Use beats placement; sneaking does not
  prevent stripping in JE.
- Axe-use on `oak_wood` → `stripped_oak_wood`, **not** this
  block. Axe-use on stripped oak log itself: nothing (placement
  proceeds normally).
- No crafting recipe creates it (dump: no recipe with result
  148) and trees never grow it. Natural source is structure
  generation only — plains-village beams use stripped oak
  (`oak_log.md` §1.7) [verify exact palette at village scoping].

### 1.4 Recipes — where stripped is load-bearing

Dump-verified (`recipes.json` 26.1, item ids resolved):

| Recipe | Shape | Result |
|---|---|---|
| 1 stripped oak log → oak planks | shapeless ⚠ | 4 `oak_planks` |
| 4 stripped oak log → stripped oak wood | 2×2 `[[148,148],[148,148]]` | 3 `stripped_oak_wood` |
| 6 stripped oak log + 2 iron chain → oak hanging sign | chains top corners `[[400,·,400],[148×3],[148×3]]` | 6 `oak_hanging_sign` |
| 6 stripped oak log → oak shelf | two rows of 3, empty middle row `[[148×3],[·],[148×3]]` | 6 `oak_shelf` |

- ⚠ Planks: dump lists only `oak_log` (item 134) → 4 planks;
  stripped/wood variants are Wiki-sourced (known dump tag
  flattening). All four family variants feed the species group.
- **Standing sign does NOT use stripped logs**: `oak_sign` =
  6 oak planks + 1 stick → 3 (dump-verified). Only the
  **hanging** sign consumes stripped logs, species-and-form
  exact: unstripped oak log, stripped oak wood, and every other
  species' stripped log must all be rejected (negative tests
  §4). Chain is `iron_chain` in 26.1 naming (item 400).
- **Shelf** is the second exact consumer (newer than the sign):
  6 stripped oak logs → 6 oak shelves, same exactness. Shelf
  block itself: id 188, 64 states (`facing`×`powered`×
  `side_chain`×`waterlogged`), hardness 2.0, blast 3.0,
  filterLight 0 — a powered, chain-connecting storage block,
  not a row. Hanging sign: id 234, 64 states
  (`attached`×`rotation 0–15`×`waterlogged`), hardness 1.0,
  stack 16, block-entity text.
- Tags: `oak_logs`, `logs`, `logs_that_burn`, `mineable/axe`.
  `#logs` consumers: campfire (3), smoker (4), leaf-decay anchor
  for any species' leaves (variant/axis irrelevant).

## 2. ZaCraftntion today (verified at `894c1c3`)

- **Row exact.** States 127 (y) / 128 (x) / 129 (z),
  `opaque_cube("zc:stripped_oak_log[_axis_x|_axis_z]", 2.0,
  ToolTag::Axe)` — opacity 15, emission 0, FullCube, collision.
  Legacy underscore key suffixes, unlike newer species'
  `/axis_x`; keys are save-palette identity, so renaming is a
  migration, not a cleanup (owner Q3).
- **Descriptor row correct**: oak `states[1] = [128,127,129]`,
  `map_inner: 13, map_bark: 34`, `SoundGroup::Wood`;
  `log_map_color` stripped rule yields **13 on x/y/z** ✓.
- **Props arm agrees, but is a hand clone**: the oak-family arm
  in `apply_minecraft_props` sets blast 2.0, map 13 unless
  lying-and-unstripped (→34), Wood, ignite/burn 5/5, and an
  explicit per-form drop remap — which is load-bearing, because
  the generic default drop (base key before `/`) cannot fix
  underscore axis keys; without the arm, 128/129 would drop a
  nonexistent item. Two sources of truth (descriptor + arm)
  currently agree for oak; nothing asserts they keep agreeing
  for any species.
- **Item exact**: `fuel_block("zc:stripped_oak_log",
  STRIPPED_OAK_LOG, 300)`, stack 64. Mining: `can_harvest`
  always true (no tier gate), `break_ticks` hand 60 / wooden
  axe 30 — matches §1.1. Loot falls through to props drop =
  itself, any axis ✓.
- **Strip works in Survival, broken in Creative**: viewer
  axe-use is generic via `builtin::stripped_form` (same axis,
  1 durability, stripped target is a no-op, oak_wood →
  stripped wood not this block ✓) — but the whole block sits
  inside `if self.survival`, so **Creative axe-stripping does
  nothing at all** (MC: strips, no durability cost). Also
  viewer-side, not zc-sim use-on-block; repeats every tick
  while RMB held (sweep-stripping works; MC repeat cadence
  [verify], cosmetic); no strip sound/particles (no audio).
- **Placement/meshing/anchor generic**: sim clicked-face axis
  via `log_family`; meshing `LOG_TILES[0]` stripped end 42 /
  side 43, end faces axis-perpendicular, wood forms grain
  all faces; Faithful tiles bundled both packs
  (`stripped_oak_log_end/side.png`, pack.toml wired); leaves
  anchor via `is_log` (stripped anchors any leaves ✓);
  creative inventory lists 127, hides 128/129 ✓.
- **Recipes: only planks.** Stripped is in oak `LOGS` any-of
  ×1 → 4 oak planks ✓. **Missing: 4 stripped → 3 stripped oak
  wood** — result item exists, recipe model expresses it today
  as exact-key ingredient ×4 (summed any-of would wrongly
  accept 2 stripped + 2 unstripped); the same recipe is
  missing for every species, plus 4 log → 3 wood. Priority
  collision: holding 4 stripped logs, one-key craft fires
  planks first (recipe order) — wood unreachable until a
  chooser/grid exists (inherited owner question).
- **Hanging sign / shelf / chain / campfire / smoker / note
  block: absent entirely** (grep: zero hits in `crates/`).
  Neither exact consumer has a result block, item, or
  `iron_chain` ingredient. Sign needs block-entity text +
  rotation/attached/waterlogged placement; shelf needs
  powered/side_chain/waterlogged + storage behaviour. Both are
  system waves; do not fake with inert items.
- **Shared consumers absent**: furnace (charcoal smelt; fuel
  300 data ready), fire engine (5/5 data ready), audio
  (Wood/bass data only — no instrument field in `BlockProps`),
  explosion drop decay (destroyed stripped log drops nothing
  vs MC 1/power), villages (no natural stripped source;
  terrain grows unstripped `OAK_LOG` trunks only), lying-log
  bark/grain UV rotation.
- **No exact tests pin this block**: no test in `crates/*/tests`
  references `log_family`/`stripped_form`/`is_log`/
  `log_map_color` (grep) — map 13, axis drop, strip axis
  preservation, and anchor behaviour are currently
  regression-unprotected despite being the family precedent.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Row/states/item/tiles | 3 states, 2/2, stack 64 | exact (127–129, tiles 42/43) | None |
| 2 | Map colour | 13 all axes | 13 all axes (descriptor + props arm agree) | None; drift unasserted |
| 3 | Strip production | axe, axis kept, Survival −1 durability, Creative free | Survival ✓; **Creative does nothing**; viewer-side | **Medium** — only behavioural bug |
| 4 | 4→3 stripped wood recipe | exact-form 2×2 | missing (all species); expressible today | Medium, S fix |
| 5 | Hanging sign recipe | 6 stripped + 2 iron_chain → 6, exact | no sign/chain system | Medium; sign-system wave |
| 6 | Shelf recipe | 6 stripped → 6, exact | no shelf system | Medium; shelf-system wave |
| 7 | Planks recipe | any variant → 4 | ✓ via `LOGS` any-of | None (priority collision shared) |
| 8 | Leaf anchor `#logs` | stripped anchors | ✓ via `is_log` | None |
| 9 | Charcoal/campfire/smoker/fire/audio | consumers exist | data ready (300, 5/5, Wood), engines absent | Low, shared |
| 10 | Natural source | plains-village beams ⚠ | no villages/structures | Low; terrain programme |
| 11 | Explosion drop | 1/power decay | drops nothing | Low, shared |
| 12 | Tests | — | no exact descriptor/strip/map tests | Low; cheap insurance |

## 4. Parity plan (dependency order)

1. **Recipe row (today, XS)**: add `4× zc:stripped_oak_log → 3
   zc:stripped_oak_wood` exact-key, `needs_table: false` (2×2
   class), and the sibling `4× oak_log → 3 oak_wood` in the
   same change; roll the pair per species as families land.
   Decide planks-vs-wood one-key priority once (recommend
   planks-first + documented debt until grid/chooser).
2. **Creative strip fix (S)**: hoist the viewer strip block out
   of `if self.survival`; damage the axe only in Survival.
   Longer term move strip into zc-sim use-on-block with the
   other tool-use interactions (hoe/shovel/bone meal queue) —
   don't block the fix on the migration.
3. **Exact tests (S)**: map 13 on 127/128/129 and
   `log_map_color == props.map_color` for every descriptor
   state of every species (kills arm/descriptor drift);
   `stripped_form(8/125/126) = 127/128/129`, stripped → `None`,
   oak_wood → stripped wood; drop of 128/129 resolves to
   `zc:stripped_oak_log` item; break ticks hand 60 / wood axe
   30; 4 stripped → 3 stripped wood, 2 stripped + 2 unstripped
   → no wood, 1 stripped → 4 oak planks (not spruce); oak
   leaves beside stripped log distance 1; meshing axis=x
   East/West = tile 42, other faces 43; both packs resolve
   both tiles, not `missing`.
4. **Sign wave**: `iron_chain` item + hanging-sign block
   (attached/rotation/waterlogged, block-entity text,
   ceiling/wall placement) + recipe 6 stripped oak + 2 chain
   → 6, species/form-exact. Negatives: 6 unstripped oak logs,
   6 stripped oak wood, 6 stripped spruce logs → no oak
   hanging sign. Standing sign stays planks+stick.
5. **Shelf wave**: shelf block (facing/powered/side_chain/
   waterlogged, storage + redstone behaviour) + recipe 6
   stripped oak → 6 with the same exactness negatives.
6. **Shared deferrals, recorded**: furnace charcoal, campfire/
   smoker `#logs` slots, fire engine, audio + note instrument
   field, explosion drop decay, village generation, UV
   rotation. None is stripped-oak-specific.
7. `--` scope: row + map 13 + strip (incl. Creative) +
   placement/meshing/anchor + planks and 4→3 recipes + tests.
   Hanging sign, shelf, villages, fire/furnace are recorded
   system deferrals, not silent gaps (owner Q1).

## 5. Architecture blockers

- **B1 (sign/shelf systems)**: both exact consumers need
  block-entity/storage state machinery that doesn't exist;
  this block is only an ingredient row in each. Exactness is
  recorded here so those waves don't wire an any-of group.
- **B2 (strip placement)**: tool-use-on-block lives in the
  viewer example, gated by Survival — the Creative bug is a
  symptom. zc-sim use-on-block is the durable home (shared
  with hoe/shovel/bone-meal/brush queue).
- **B3 (props duplication)**: descriptor holds map/sound, but
  `apply_minecraft_props` re-derives them per species prefix
  arm. Oak agrees today; the §4.3 cross-assert is the cheap
  guard, descriptor-driven props the eventual cleanup.
- Non-blockers checked: id space (269 states), atlas
  (101/256), save palette (key-based; underscore keys stable),
  recipe model (exact-key counts express 4→3, 6+2, 6→6;
  shape/empty-row fidelity awaits grid UI), engines
  species-agnostic.

## 6. Open questions for owner

1. `--` for stripped oak log before hanging sign/shelf exist
   (recommended: yes — both are separate system waves and the
   ingredient identity is pinned here), or hold?
2. Creative strip: quick hoist fix now (recommended), or wait
   for zc-sim use-on-block migration?
3. Rename legacy keys `zc:stripped_oak_log_axis_x` →
   `zc:stripped_oak_log/axis_x` for species consistency?
   (Recommended: no — save-palette identity; only with a
   key-alias migration in save v2.)
4. Planks-vs-wood one-key craft priority when holding 4
   stripped logs (inherited; must not diverge per species)?

## Uncertainty flags

- Map 13 all axes: Wiki-sourced, dump has no map colours;
  consistent across oak_log §1.7 and all sibling stripped
  analyses. Mojang data-generator pull would settle it.
- Planks from stripped variant: Wiki; dump lists oak_log only
  (known tag flattening). Stripped-wood, hanging-sign, and
  shelf recipes are dump-verified including shapes/counts
  (4→3, 6+2→6, 6→6).
- Sound Wood / bass / 5/5 / fuel 300 / charcoal / explosion
  decay: Wiki-generic log rules.
- Plains-village stripped-beam palette and MC hold-to-strip
  repeat cadence: [verify] at village / interaction scoping.

## Size estimate

**XS**: the block is done; remaining own-work is one recipe row,
one Creative-gate hoist, and exact tests. Everything else is
shared systems (sign, shelf, furnace, fire, villages) where
stripped oak log is a data row.
