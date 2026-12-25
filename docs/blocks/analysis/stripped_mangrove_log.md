# stripped_mangrove_log — deep analysis

Block-by-block parity programme. Stripped variant of the mangrove
family; family spec, prop-root tree and map pair live in
`mangrove_log.md` and are **not** re-derived here. This file confirms
only what is stripped-specific: map colour, recipes, strip
interaction, and current-code traps. Sources: minecraft-data Java
26.1 local dump (blocks/items/recipes, read directly for this file),
Minecraft Wiki via `mangrove_log.md` §1.2 (Log infobox sprites +
Stripped Log list, fetched 2026-12-25), our code at HEAD `894c1c3`
(registry 269 states, atlas 101/256 tiles; descriptor landed wave 11,
birch/jungle/acacia/cherry rows landed wave 12, mangrove family not
in it). Headline: **map colour 28 COLOR_RED on all three axes —
confirmed**. Stripping collapses mangrove's 28/34 pair to the inner
vermilion everywhere, so a lying stripped log (28) maps differently
from the lying unstripped log it came from (34 PODZOL bark) and
identically to mangrove_planks (28). It does not exist yet; it should
land as 3 of the family's 12 states in the mangrove_log wave
(BLOCK-LIST 78, this block line 90), not as its own wave — axe-strip
is its only survival source, so alone it has nothing to strip.

## 1. Minecraft spec (stripped-specific, confirmed)

### 1.1 Row

`minecraft:stripped_mangrove_log`, block id 69, states 195–197,
`axis ∈ {x,y,z}` default y, item id 156, stack 64 (dump-verified
directly: hardness **2.0**, resistance/blast **2.0**, drops [156]).
`mineable/axe`, no correct-tool requirement (drops itself by hand),
filterLight 15, emission 0, opaque full cube. Break ticks as
oak/spruce (hand 60, wooden axe 30, stone 15, iron 10, diamond 8).
Vermilion stripped grain on side faces, stripped end-grain caps on
the faces perpendicular to axis. Placement axis from clicked face
(top/bottom→y, north/south→z, east/west→x); breaking any axis drops
the one item. Silk/Fortune no effect. Explosion drop decay 1/power
(JE). Sound generic wood (mangrove has no species sound type —
cherry/bamboo are the exceptions), note-block bass, friction 0.6,
push NORMAL, opaque redstone conductor, suffocates, mob-spawn
surface. Flammability ignite 5 / burn 5, fuel 300 ticks, smelts to
charcoal, `logs_that_burn`. ⚠ Wiki-generic log rules; dump carries
none of these fields. Tags `mangrove_logs`, `logs`, `logs_that_burn`,
`mineable/axe` [tag list verify against Mojang tag data — dump
carries no tags]. Never generates naturally (mangrove_log §1.4:
swamp trees and trial chambers use unstripped log only; no fallen
mangrove logs either).

### 1.2 Map colour — confirmed 28 on ALL axes

**`stripped_mangrove_log` axis=x, y and z are all map colour 28
COLOR_RED.** This is the rotated-pillar stripped rule applied to
mangrove's pair (mangrove_log §1.2): unstripped log axis=y = 28
(inner/top), axis=x/z = 34 PODZOL (grey-brown bark); stripped forms
show the inner colour on every axis. Wiki Stripped Log list agrees
with the Log infobox pair. So:

- Descriptor row `map_inner: 28, map_bark: 34`; the landed
  `log_map_color` (stripped → inner, lying unstripped → bark, end
  grain → inner) already yields stripped log 28/28/28, stripped
  wood 28/28/28, log y=28 x/z=34, wood y=28 x/z=34 with zero new
  code. Test must assert the full 12-state table, because the
  interesting cells are the lying ones.
- Stripping visibly changes the map for lying logs only: axis=x/z
  goes 34 → 28, axis=y stays 28. Same shape as acacia (11 → 15),
  opposite of dark oak (26 → 26, no visible change).
- Clone traps, all live in sibling arms: oak arm → stripped 13
  (wrong); spruce arm → stripped 34 (wrong, and dangerously
  plausible because 34 is mangrove's real bark colour — a spruce
  copy looks right on lying unstripped and wrong everywhere else);
  planks-copy 28 everywhere gives this block right by coincidence
  while painting lying unstripped logs 28 instead of bark 34.
  MC-249171 ("map color for mangrove log is incorrect") is why older
  references may disagree; 28/34 is the current Wiki pair
  `[verify on any Mojang data-generator pull — dump has no map
  colours]`.

### 1.3 Strip interaction

Axe-use on `mangrove_log` → `stripped_mangrove_log`, **same axis**,
1 durability, irreversible; use beats placement, sneaking does not
prevent it (oak_log §1.4). Axe on `mangrove_wood` →
`stripped_mangrove_wood`, not this block; axe on stripped itself is
a no-op (no durability spent). There is no crafting recipe that
creates stripped_mangrove_log — stripping a placed log is the only
production path, which is why this row cannot ship usefully before
or without mangrove_log. Under the landed descriptor this is
already generic: `stripped_form` maps form 0→1 and 2→3 same-axis
for any species row, viewer strip included — mangrove needs the
table row, no strip code. (Strip still lives viewer-side, not in
zc-sim use-on-block; shared deferral, spruce §5.)

### 1.4 Recipes (dump-verified by direct read, 26.1 recipes.json)

Consuming recipes naming item 156, all read from the dump for this
file:

- **4× stripped_mangrove_log (2×2) → 3 stripped_mangrove_wood**
  (item 167). Exact form: 2 stripped + 2 unstripped must refuse —
  summed `any_of ×4` would wrongly accept the mix (same trap as
  every species, stripped_dark_oak §1.4).
- **6× stripped_mangrove_log + 2 iron_chain → 6
  mangrove_hanging_sign** (item 1009; shape: chain, gap, chain /
  3 stripped / 3 stripped). Species-and-form exact: unstripped
  mangrove log, stripped wood, and other species' stripped logs
  must all reject. Standing `mangrove_sign` does **not** use
  stripped logs (6 planks + stick → 3, dump pattern for signs).
- **6× stripped_mangrove_log (two rows of 3, middle empty) → 6
  mangrove_shelf** (item 313). Same exactness. Shelf is 64 states
  (facing × powered × side_chain × waterlogged, mangrove_planks
  §1.2) — a block-entity-adjacent system, not a row.
- **Campfire / soul campfire / smoker** `#logs` slots (dump shapes
  name 156 as the flattened tag variant: campfire 3 logs + 3 stick
  + coal; soul campfire soul_sand variant; smoker 4 logs around a
  furnace). These are tag membership, not stripped-specific —
  any `#logs` member substitutes, and `mangrove_roots` must not
  (roots are not in `#logs`, mangrove_log §1.3 `[verify tag]`).
- **1 → 4 mangrove_planks**: Wiki semantics via `#mangrove_logs`
  any-of (all four forms). ⚠ Dump lists only mangrove_log (142) →
  44×4 — known tag-flattening limitation, mangrove_planks §1.2.
  **Roots and muddy roots yield no planks** and must stay out of
  the species group — the mangrove-specific recipe trap
  (mangrove_log §1.3), negative test required once roots land.

No recipe creates this block (§1.3). Hanging sign, shelf,
iron_chain, campfire and smoker blocks/items do not exist in
`crates/` today (checked: no matches in registry/items), so only
the planks and stripped-wood recipes are landable with the family;
the rest are recorded exactness for their waves — do not fake inert
sign/shelf items.

## 2. ZaCraftntion today

- **Absent entirely**: no state, item, tile, pack entry or recipe
  for any mangrove log form at HEAD `894c1c3` (registry 269, tiles
  101/256). Around it: `mangrove_planks` (180, map 28, fuel 300,
  creative-only, no log to craft from), standing
  `mangrove_propagule` (199/203, stage-advances, grows nothing).
  No mangrove leaves/roots/muddy roots/mud, no swamp biome — the
  survival loop is open at both ends (mangrove_log §2, propagule
  §4–6); this row ships crafting/creative-first.
- **Descriptor is paid for**: `WOOD_SPECIES` + const
  `log_family`/`log_family_state`/`is_log`/`stripped_form`/
  `log_map_color` landed wave 11; spruce/birch/jungle/acacia/cherry
  are data rows (waves 11–12) with generic sim clicked-face axis,
  viewer axe-strip, leaves anchor via `is_log`, meshing `LOG_TILES`
  (7 rows today). Mangrove is row 8: states[form][axis] + (28, 34)
  + `SoundGroup::Wood` + 4 tiles + 4 items + `MANGROVE_LOGS`
  recipe group. Zero new match arms anywhere except props (below).
- **Props are the last hand-cloned touchpoint**: each species has a
  prefix arm in `apply_minecraft_props` (cherry at builtin.rs:1466
  shape: `zc:cherry_log | zc:stripped_cherry | zc:cherry_wood`,
  map = stripped-or-no-axis-suffix ? inner : bark). Mangrove arm
  must be `zc:mangrove_log | zc:stripped_mangrove |
  zc:mangrove_wood` with (28, 34) — **never** widen to
  `starts_with("zc:mangrove")`, which would swallow
  `mangrove_planks` (blast 3, flammability 5/20 — would become
  2.0/5/5) and `mangrove_propagule`. Note the sapling props arm's
  drop chain already has `_ if key.starts_with("zc:mangrove") =>
  "zc:mangrove_propagule"` (builtin.rs:1566) — it is gated by
  `key.contains("_sapling") || key.contains("propagule")`, so log
  keys never reach it, but a regression test should pin that
  `zc:mangrove_log` drops itself, not a propagule (acacia sibling
  specified the same test).
- **Axis-variant drop**: default drop is now base key before `/`
  (wave 12 fix), so `zc:stripped_mangrove_log/axis_x` drops
  `zc:stripped_mangrove_log` correctly with no arm work — the trap
  stripped_dark_oak §3.2 caught in siblings is already closed.
- **Textures**: Faithful `stripped_mangrove_log.png` +
  `stripped_mangrove_log_top.png` verified present unbundled in
  both f32/f64 clones (plus log side/top for the family); atlas
  101/256, no capacity issue. Wood reuses bark tile, stripped wood
  reuses stripped side — 4 tiles for the family, 2 of them this
  block's. No tint (pre-coloured vermilion).

## 3. Gap table

| # | Gap | MC | Ours | Sev |
|---|---|---|---|---|
| 1 | Existence | 3 states + item + 2 tiles (inside family 12/4/4) | nothing mangrove-log anywhere | **High** for block; XS data under descriptor |
| 2 | Map colour | 28 all axes; lying strip 34→28 | no row; spruce clone gives 34 stripped (plausible-wrong) | Low, the field clones get wrong |
| 3 | Strip source/target | axe log→stripped same axis, only production path | generic `stripped_form` ready, no mangrove row to apply to | Medium — falls out of family wave |
| 4 | Recipes | planks any-of-4; 4→3 stripped wood exact; sign/shelf species-exact | planks exist stranded; no log recipes; sign/shelf/chain/campfire/smoker absent | Medium; roots-in-group trap |
| 5 | Leaf anchor `#logs` | stripped log anchors any leaves; roots do not | `is_log` generic ready; roots negative untestable until roots land | Low now, test with cluster |
| 6 | Survival source | swamp trees → log → strip; trial chambers | no biome/tree/leaves/roots; propagule stalls | High for loop, separate waves (mangrove_log §4.4) |
| 7 | Shared consumers | fire 5/5, fuel 300, charcoal | fields ready; no fire/furnace engine | Medium, shared |
| 8 | UV rotation | lying stripped grain along axis | absent, shared pillars; branch logs expose it | Low–Medium, shared |

## 4. Parity plan

Land inside the mangrove_log family wave (allocate all 12 states
together despite BLOCK-LIST interleaving 78/90/99/108, marking
stripped/wood entries with it — spruce §4.3 recommendation, already
the practice for birch–cherry). This block's slice:

1. Descriptor row: name `mangrove`, 12 explicit state ids
   form-major (log, stripped, wood, stripped wood; axis y bare key,
   `/axis_x`, `/axis_z`), `map_inner: 28`, `map_bark: 34`,
   `SoundGroup::Wood`. Allocation claimed: **none** — main ledger
   serialises (registry 269 at HEAD; dark oak/pale completion may
   allocate first). Isolated size if ever split: 3 states, 1 item,
   2 tiles.
2. Props arm with the three safe prefixes (§2), blast 2, map rule
   stripped-or-bare ? 28 : 34, ignite/burn 5/5. Or drive props from
   the descriptor and delete all species arms in the same commit
   (owner Q2 — mangrove is where the arm count reaches 8).
3. Items: 4 × `fuel_block(key, axis_y_state, 300)` family-wide;
   this block `zc:stripped_mangrove_log`. Recipes:
   `MANGROVE_LOGS` any-of ×1 → 4 mangrove_planks (exactly the 4
   log-family base keys, roots excluded); 4× stripped → 3 stripped
   wood exact-key (needs exact-count ingredient, not summed
   any-of); 4× log → 3 wood likewise. Planks-vs-wood `craft_first`
   priority is the open spruce §6 Q2 call — do not diverge per
   species. Sign/shelf/campfire/smoker recipes deferred with
   exactness recorded §1.4.
4. Tiles: `stripped_mangrove_log` side + `stripped_mangrove_log_top`
   end into faithful-32x/64x + pack.toml + `LOG_TILES` row
   `[log_end, log_side, stripped_end, stripped_side]`, License v4
   hygiene as siblings. Creative-inventory axis exclusion from
   descriptor pattern (8 axis variants hidden), entries formula
   updated.
5. Tests (exact): map colours all 12 family states (stripped log
   28/28/28, log 34/28/34 by x/y/z, wood 34/28/34, stripped wood
   28/28/28); strip axis=z log → stripped axis=z durability −1,
   wood → stripped wood, stripped → no-op no durability; hand mine
   60 ticks drops 1 stripped item from every axis (axis-variant
   drop regression); `zc:mangrove_log` drop is itself not
   propagule (sapling-arm prefix regression); each form → 4
   mangrove_planks not oak; 4 stripped → 3 stripped wood, 2+2
   mixed refuses; roots/muddy roots → no planks (once rows exist);
   oak leaves beside stripped mangrove log distance 1 no decay,
   beside mangrove_roots only decay (cluster wave); both packs
   resolve both tiles, not `missing`.

`--` proposal: family criteria from mangrove_log §4.4 (12 states +
items + tiles + placement axis + strip both conversions +
planks/wood recipes roots-excluded + map pair + leaf anchor), with
tree feature/biome/fire/furnace/sign/shelf as recorded deferrals —
or hold until the propagule loop closes (owner Q3, inherited).

## 5. Architecture blockers

- **None specific to this block.** Descriptor, strip, anchor,
  axis placement, meshing and drop-base fix are all landed and
  generic; mangrove is the eighth data row. Remaining blockers are
  inherited and scoped elsewhere: props still hand-armed per
  species (cleanup, not blocker), exact-count recipe ingredient
  for 4→3 (shared, all species), sign/shelf block-entity systems,
  mangrove tree feature + waterlogging + swamp biome
  (mangrove_log §5 B2–B4, propagule §4–6), fire/furnace consumers.
- Non-blockers checked: state space (269/65536), atlas (101/256),
  Faithful tiles both resolutions, save palette keys, summed
  `any_of` groups, `stripped_form` sentinel safety (pale partial
  row proves missing forms return None, mangrove row is complete).

## 6. Open questions for owner

1. Allocate the 12-state family together in the mangrove_log wave
   and mark stripped (90) / wood (99) / stripped wood (108) with
   it? (Recommended; consistent with waves 11–12.)
2. Descriptor-driven props now (delete 8 prefix arms, map/sound/
   odds from `WOOD_SPECIES`) vs one more hand arm + anti-clone
   tests? Mangrove is a clean point: row values are already all in
   the table except blast/odds, which are log-generic.
3. `--` before hanging sign/shelf and before the propagule→tree
   loop closes? (Recommended yes on family criteria, deferrals
   recorded — same call as spruce/dark oak siblings.)
4. Accept Wiki 28/34 (MC-249171 history) for `--`, or require
   Mojang data-generator confirmation in a future pull? No other
   source carries map colours today.

## Uncertainty flags

- Map 28 all axes: Wiki Stripped Log list + Log infobox pair read
  2026-12-25 via mangrove_log §1.2; dump has no map colours.
  MC-249171 means stale references differ `[verify on Mojang pull]`.
- Flammability 5/5, fuel 300, charcoal, sound wood, bass, friction:
  Wiki-generic log rules, not in dump. Lava-ignition conflict
  (Wiki lists mangrove as lava-ignitable vs oak_log §1.5 JE quirk)
  `[verify in fire wave]`, inherited.
- Planks from stripped/wood forms: Wiki `#mangrove_logs`
  semantics; dump lists only mangrove_log → 4 (tag flattening).
  Stripped-wood, hanging-sign, shelf, campfire, soul campfire and
  smoker shapes: dump-verified directly for this file.
- Tags (`mangrove_logs`, `logs`, roots excluded from `logs`):
  `[verify against Mojang tag data]` — decides campfire/smoker
  substitution and the roots leaf-anchor negative test.

## Size estimate

**XS** inside the family wave: 3 states + 1 item + 2 tiles + one
descriptor row shared with the other three forms; zero behaviour
code. Family total S (12/4/4 + 3 recipes). The expensive parts are
not this block: sign/shelf systems, exact-count recipes, and the
mangrove cluster/feature/biome scoped in mangrove_log §4.3–4.4.
