# stripped_bamboo_block — deep analysis

Block-by-block parity programme. This is the stripped variant of the
bamboo pillar; the family spec, descriptor amendments, source chain
and owner questions live in `bamboo_block.md` and are **not**
re-derived here. This file confirms only what is stripped-specific:
map colour, planks yield, charcoal exclusion, recipes, and the strip
interaction. Sources: minecraft-data Java 26.1 local dump
(blocks/items/recipes, verified by direct read for this file),
Minecraft Wiki via `bamboo_block.md` §1, our code at HEAD `894c1c3`
(registry 269 states, tiles 101/256; wave-11 descriptor landed,
birch/jungle/acacia/cherry families landed wave 12 as descriptor
rows). Headline: **map 18 COLOR_YELLOW on all three axes, yields
2 bamboo planks (not 4), and never smelts into charcoal** — the
three confirmations requested. It does not exist yet (no bamboo
pillar family in `crates/`), and it must not land as a naive
descriptor row: the landed `WoodSpecies` table has none of the
three bamboo amendments `bamboo_block.md` §4.1 asked for (forms
kind, `in_logs_tag`, `planks_yield`), and `is_log` is literally
`log_family(id).is_some()` feeding the leaves anchor — so a plain
bamboo row would make stripped bamboo anchor oak leaves, which
Minecraft does not.

## 1. Minecraft spec (stripped-specific, confirmed)

### 1.1 Row

`minecraft:stripped_bamboo_block` ("Block of Stripped Bamboo"),
block id 70, states 198–200, `axis ∈ {x,y,z}` default y
(defaultState 199), item id 170 stack 64, drops `[170]`
(dump-verified). Hardness **2.0**, blast **2.0**, `mineable/axe`,
no correct-tool requirement (drops itself by hand), filterLight
15, emission 0, opaque full cube. Break ticks as bamboo_block
(hand 60, wooden axe 30, stone 15, iron 10, diamond 8). Yellow
stripped grain on the four side faces, stripped end caps on the
axis-perpendicular faces — the green stalk bundle is gone, so a
stripped pillar reads yellow where the unstripped one reads green
from the side. Placement axis from clicked face
(top/bottom→y, north/south→z, east/west→x); breaking any axis
drops the one item. Silk/Fortune no effect. Explosion drop decay
1/power (JE). There is no wood/stripped-wood form: this is form 1
of 2, and axe-use on it is a no-op (placement proceeds).

### 1.2 The three confirmations

- **Map colour 18 COLOR_YELLOW on all three axes.** Stripped forms
  show the inner colour everywhere (bamboo inner/top = 18, side =
  7 PLANT; `bamboo_block.md` §1.2, Wiki infobox pair + stripped
  single entry 18). No axis function: a lying stripped bamboo
  block is 18, where a lying unstripped one is 7 — stripping
  visibly changes the map from green to yellow. Clone traps: oak
  stripped 13, spruce stripped 34, cherry stripped 36 (all right
  shape, wrong number); copying the bamboo_block axis rule
  without the stripped exception gives 7 lying (wrong); copying
  bamboo *planks* 18 gives the right number here by coincidence
  and the wrong one for lying unstripped (18 vs 7) — the pair
  (18, 7) must be asserted together or the half-right copy
  passes. Descriptor form: `map_inner` whenever stripped,
  regardless of axis — exactly the landed `log_map_color` rule
  (`form % 2 == 1 || axis == 1 → map_inner`), so a bamboo row
  `(18, 7)` needs no new map code. ⚠ Wiki-sourced; dump carries
  no map colours. The bamboo-planks 18-vs-22 sibling conflict
  does not touch this block (`bamboo_block.md` §1.2).
- **Yield 2 bamboo planks.** `1 stripped_bamboo_block → 2
  bamboo_planks`, shapeless, half the log yield. Dump-verified
  for the unstripped form (`ingredients [147] → {45, count 2}`);
  the stripped variant is Wiki crafting-table only — the dump
  lists no recipe with ingredient 170 producing planks, the same
  known tag-flattening limitation as every species' stripped/wood
  planks variants (spruce precedent). The recipe ingredient is
  therefore the `#bamboo_blocks` any-of group {bamboo_block,
  stripped_bamboo_block} ×1 → **2**. Traps: joining the oak
  `LOGS` group crafts oak planks; copying a log planks recipe
  yields 4; both wrong in different directions, so the test must
  assert result key *and* count for both forms.
- **No charcoal.** Neither bamboo form smelts into charcoal
  (MC-257428, works-as-intended; `bamboo_block.md` §1.3). Dump
  corroboration: charcoal (item 898) has no crafting/smelting
  recipe entry at all in `recipes.json` (smelting is not in this
  dump), so the exclusion rests on Wiki + the bug report, and on
  tag absence: both forms are in `#bamboo_blocks`, **not** in
  `#logs` / `logs_that_burn`. Consequences that must be data, not
  pillar-shape inference: no leaf-decay anchor, not a campfire
  (3× `#logs`) or smoker (4× `#logs`) ingredient, no charcoal.
  Any future furnace/campfire recipe keyed on a generic
  log/pillar group must exclude bamboo explicitly — and with the
  descriptor as landed, "generic group" is exactly what a bamboo
  row would join (§2).

### 1.3 Sound, fire, fuel

- Sound **`bamboo_wood`**, shared with unstripped; our
  `SoundGroup::BambooWood` already exists and bamboo
  planks/mosaic already use it — the descriptor row / props arm
  must set it, never generic Wood (spruce-copy trap) and never
  CherryWood. Note-block instrument bass, friction 0.6, push
  NORMAL, opaque redstone conductor, suffocates, mob-spawn
  surface. ⚠ Wiki-generic; no instrument field exists.
- Flammability ignite **5**, burn **5 assumed** log-class ⚠
  [verify] (dump has no flammability field), and **catches fire
  from lava: Yes** — unlike logs' JE no-direct-lava-ignition
  quirk. Not in `logs_that_burn` yet flammable: per-block odds,
  not the tag, are the mechanism. Fire engine must read per-block
  data when it lands.
- Fuel **300 ticks** (1.5 smelts), same as unstripped. Chain
  note: stripping does not change fuel value; 2 planks from it
  (600) remain the fuel-optimal form.

### 1.4 Strip interaction (how this block comes to exist)

- Axe-use on a placed `bamboo_block` (any axis) → stripped,
  **same axis**, 1 axe durability, irreversible, no item drop.
  Use beats placement; sneaking does not prevent stripping.
- Axe-use on stripped bamboo itself: nothing (placement proceeds
  normally). There is no second strip step and no wood form to
  strip from — unlike logs, form 0→1 is the whole graph.
- No other production path: no crafting recipe creates it
  (dump: no recipe result 170), and it never generates in terrain
  (the pillar itself is crafted from 9 bamboo; stripped is
  player-made only).

### 1.5 Recipes consuming stripped bamboo (dump-verified)

- `1 → 2 bamboo_planks` — Wiki (§1.2); dump lists unstripped
  only.
- **6 stripped + 2 iron_chain → 6 bamboo_hanging_sign**
  (dump: inShape chain/empty/chain over two rows of 170, result
  {1010, 6}). Species-and-form exact: unstripped bamboo block
  must be rejected.
- **6 stripped → 6 bamboo_shelf** (dump: two rows of 170 with an
  empty middle row, result {307, 6}). Not planks — do not
  generate from a planks template.
- No 4→3 wood recipe, no stonecutter, no smelting input, no
  recipe back to bamboo items or to the unstripped block.
  Standing bamboo sign does not use stripped blocks
  (planks + stick, per family pattern).

## 2. ZaCraftntion today

- **Absent entirely**: no `bamboo_block` / `stripped_bamboo_block`
  state, item, tile or recipe anywhere in `crates/` (grep-clean);
  no bamboo item/stalk either. What exists: `bamboo_planks`
  (181, map 18, BambooWood, fuel 300, in `PLANKS` group, still
  uncraftable — no source) and `bamboo_mosaic` (182, explicit
  arm, recipe deviation 2 planks → mosaic recorded in
  `bamboo_block.md` §2). Registry 269 states, tiles 101/256 —
  capacity is not a constraint (family needs 6 states / 2 items /
  4 tiles, +1 item if `zc:bamboo` lands with it).
- **The descriptor landed without the bamboo amendments.**
  Wave 11 shipped `WoodSpecies { name, states: [[u16;3];4],
  map_inner, map_bark, sound }` with const `log_family`,
  `log_family_state`, `is_log`, `stripped_form`, `log_map_color`;
  wave 12 added birch/jungle/acacia/cherry as pure rows. None of
  `bamboo_block.md` §4.1's three fields exist: no forms kind
  (sentinel zeros would mean "never exists" for bamboo vs
  "not yet allocated" for pale — conflated), no `in_logs_tag`,
  no `planks_yield`. And `is_log(id)` is defined as
  `log_family(id).is_some()` and consumed by
  `zc-behavior::leaves` distance computation — the anchor fix
  shipped exactly as §4.1 warned. **Adding bamboo as a plain row
  today makes both forms anchor oak leaves.** That is the single
  easiest parity bug to ship in this wave, and no existing test
  catches it. `stripped_form` (0→1) and `log_map_color`
  (stripped→inner) already do the right thing for a 2-form row
  with forms 2/3 sentinel; sim clicked-face axis and viewer
  axe-strip are generic over `log_family`/`stripped_form`, so
  placement and stripping need zero bamboo code once the row is
  safe to add.
- **Props are still per-species prefix arms** in
  `apply_minecraft_props` (oak/spruce/birch/… each hand-set
  blast/map/sound/odds). A bamboo arm must be exact-key shaped
  (`zc:bamboo_block` + `zc:stripped_bamboo_block` prefixes with
  axis suffixes), **never** `starts_with("zc:bamboo")` — that
  swallows planks, mosaic and every future bamboo family block —
  and must set map by the stripped rule (stripped 18 all axes,
  unstripped 18 y / 7 lying), `BambooWood`, ignite/burn 5/5,
  blast 2. Default drop is now base-key-before-`/` (wave-12
  axis-drop fix), so axis variants drop the form item correctly
  with no arm work. Sapling drop chain ordering
  (`starts_with("zc:acacia")` class of trap) does not touch
  bamboo keys, but a regression assert costs nothing.
- **Items/recipes**: planks/mosaic `fuel_block(…, 300)` exist; no
  `BAMBOO_BLOCKS` group; per-species `*_LOGS` groups feed
  planks ×4 recipes. Bamboo needs its own group → bamboo_planks
  **×2**, plus `9× zc:bamboo → 1 bamboo_block` (needs_table)
  if the bamboo item lands in the family wave
  (`bamboo_block.md` §6 Q2, recommend yes). Hanging sign / shelf
  / iron_chain / campfire / smoker / furnace do not exist —
  stripped bamboo's sign/shelf recipes wait for those systems;
  do not fake inert items.
- **Textures**: Faithful `stripped_bamboo_block.png` (side) +
  `stripped_bamboo_block_top.png` (cap) verified present
  unbundled in both `~/workspace/faithful-ref/f32` and `f64`,
  alongside the unstripped pair — 4 tiles for the family, no
  tint. Meshing `LOG_TILES` is a parallel per-species table;
  bamboo row is `[cap, side, stripped_cap, stripped_side]` and
  the generic arm already puts caps on axis-perpendicular faces
  for form 0/1 (no wood-form exception to worry about).
- **Creative inventory**: axis-variant exclusion is a hardcoded
  state list in `zc-ui`; bamboo axis x/z states (4 of 6) need
  entries, or descriptor derivation if that debt is paid.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Existence | 3 states (family 6) + item + 2 tiles (family 4) | nothing; planks/mosaic stranded | High for block; S data once allocated |
| 2 | Descriptor semantics | 2-form pillar, not `#logs`, yield 2 | landed table assumes 4-form log; `is_log` = membership → anchor bug if row added naively | **High architectural** — amendments before row |
| 3 | Map colour | stripped 18 all axes; pair (18, 7) | no row; planks-copy 18 half-right, axis-rule copy 7 lying wrong | Low, assert pair together |
| 4 | Planks recipe | any-of {block, stripped} ×1 → **2** | planks uncraftable; log template gives ×4 / oak group gives oak | Medium — yield + group traps |
| 5 | Charcoal/campfire/smoker | excluded (no `#logs`, MC-257428) | no furnace/campfire yet; exclusion must be descriptor data now | Medium, shared |
| 6 | Strip | axe block→stripped same axis, then no-op | generic `stripped_form` ready, gated only by row existence | Low — falls out of descriptor |
| 7 | Sign/shelf recipes | 6 stripped (+2 chain) → 6 each, form-exact | no sign/shelf/chain systems | Medium, deferred systems |
| 8 | Source chain | 9 bamboo → block; stalk/jungle survival source | no bamboo item/stalk/biome | High for survival; family-wave sequencing |
| 9 | Fire/fuel | 5/5 [burn verify], lava-catch yes, fuel 300 | fields exist, no fire/furnace consumer | Medium, shared |
| 10 | Sound | `bamboo_wood` | `SoundGroup::BambooWood` exists, planks/mosaic use it | Low — data entry |

## 4. Parity plan

Dependency-ordered; allocation needs **3 states / 1 item / 2
tiles** for this block, landed inside the 6/2/4 family wave
(claiming no ids — main-agent ledger assigns; BLOCK-LIST
bamboo_block line 81 → stripped line 91 interleaving argues for
allocating both forms together, per `bamboo_block.md` §4.3).

1. **Descriptor amendments first** (`bamboo_block.md` §4.1, now a
   retrofit): add forms-kind discriminator (2-form pillar vs
   4-form log family, orthogonal to sentinel completeness),
   `in_logs_tag: bool`, `planks_yield: u8` to `WoodSpecies`
   with defaults keeping the 7 landed rows bit-identical
   (log family / true / 4); redefine `is_log` to consult
   `in_logs_tag`, never mere membership. Crimson/warped stems
   reuse this shape later. This step is the whole ballgame —
   everything below is data.
2. **Family rows**: 6 states `opaque_cube(…, 2.0, Axe)`, keys
   `zc:bamboo_block[/axis_x|/axis_z]`,
   `zc:stripped_bamboo_block[/axis_x|/axis_z]`; descriptor row
   `(map_inner 18, map_bark 7, BambooWood, 2-form, in_logs_tag
   false, planks_yield 2)`; exact-key props arm (blast 2, map by
   stripped rule, 5/5 odds) — no `zc:bamboo` prefix arm.
3. **Tiles/items**: 4 Faithful tiles into both packs +
   `LOG_TILES` row; 2 × `fuel_block(key, axis_y, 300)`;
   `zc:bamboo` material `fuel_material(…, 50)` if source recipe
   lands same wave.
4. **Recipes**: `BAMBOO_BLOCKS` any-of ×1 → **2** bamboo_planks;
   `9× zc:bamboo → 1 bamboo_block` needs_table. Sign/shelf/
   scaffolding wait for their systems, exactness recorded (§1.5).
5. **Creative list**: exclude 4 axis-variant states (hardcoded
   list or descriptor derivation).
6. **Tests** (exact): map stripped x/y/z = 18 and unstripped
   y = 18 / x/z = 7 in one assertion set; rows hardness/blast
   2/2, BambooWood, odds 5/5, drop own form from every axis;
   **anchor negative**: oak leaves (d7, non-persistent) adjacent
   only to stripped (and unstripped) bamboo, each axis, stay d7
   and decay — control beside spruce log d1; `is_log(stripped
   bamboo) == false` while `log_family` is `Some`;
   `stripped_form(bamboo axis=z) == stripped axis=z`,
   `stripped_form(stripped) == None`, forms 2/3 sentinel `None`;
   recipes: stripped → 2 bamboo_planks (key and count),
   unstripped → 2, bamboo never yields oak planks, 9 bamboo →
   1 block / 8 → nothing, no block → 9 bamboo; strip via axe
   same-axis + durability, axe on stripped no-op; meshing caps
   on axis-perpendicular faces both forms; creative inventory
   shows exactly 2 bamboo-pillar entries; both packs resolve
   all 4 tiles, not `missing`. Charcoal/campfire exclusion
   asserts land with those systems, keyed on `in_logs_tag`.

`--` criteria proposal: family 6 states + items + tiles +
placement/strip + map pair (18, 7) with stripped 18 + BambooWood
+ planks recipe yield 2 + 9-bamboo recipe + non-anchor test.
Stalk/jungle/fire/furnace/sign/shelf/UV-rotation are recorded
shared deferrals; whether `--` waits for survival obtainability
is the owner call already framed in `bamboo_block.md` §6 Q3 —
answer consistently across species.

## 5. Architecture blockers

- **B1 (this block, decision): descriptor retrofit.** Wave 11
  landed the table without bamboo's three fields and wave 12
  proved rows are cheap — which makes "just add the row" the
  tempting wrong move: it ships the leaf-anchor bug and bakes
  yield-4/charcoal assumptions into every future generic
  consumer. Amendments are S now (7 rows, defaults), M after
  furnace/campfire consumers key on membership.
- **B2 (survival source):** stalk + jungle (`bamboo_block.md`
  B2) — stripped form is doubly downstream (craft block, then
  strip), so survival obtainability waits on the whole chain.
- **B3 (shared):** fire engine (lava-catch differs from logs —
  per-block data, not class assumptions), furnace (fuel 300,
  charcoal exclusion), hanging sign/shelf block-entity systems,
  strip still viewer-side, lying-grain UV rotation, recipe-shape
  approximation (9× count vs full 3×3; harmless here).
- Non-blockers checked: state space (269/65536), atlas
  (101/256), `BambooWood` landed, generic strip/axis/meshing/
  drop machinery, crafting model (any-of + result_count 2 +
  count-9 all expressible today).

## 6. Open questions for owner

1. Descriptor amendments (§4 step 1) as their own small commit
   before the bamboo family row — recommend yes; it is the
   difference between bamboo as data and bamboo as bug. (This
   supersedes `bamboo_block.md` §6 Q1's "fold into wave 11",
   which has already landed without them.)
2. Allocate both forms (6 states) in one family wave despite
   BLOCK-LIST interleaving (81 → 91)? Recommend yes — a block
   that cannot be stripped is a known-shape parity hole.
3. `--` before stalk/jungle survival source and before
   sign/shelf consumers, with deferrals recorded? Recommend
   yes, consistent with stripped-log siblings.
4. Burn odds 5 and campfire/smoker exclusion are Wiki/tag
   inferred [verify] — accept for landing, verify in any future
   Mojang data pull (same pass should settle planks 18-vs-22;
   stripped 18 does not depend on it).

## Uncertainty flags

- Map **18 all axes** (pair 18/7): Wiki infobox-sourced via
  `bamboo_block.md` §1.2; dump has no map colours. Stripped
  single-entry listing + pair top entry agree.
- Stripped → 2 planks: Wiki crafting table; dump verifies
  unstripped `[147] → 2` only (known tag-flattening). Low risk.
- No charcoal: MC-257428 works-as-intended + `#logs` absence;
  dump cannot corroborate (no smelting data). Campfire/smoker
  exclusion inferred from the same tag absence [verify] when
  those blocks land.
- Burn odds **5** assumed; ignite 5 + lava-catch Yes Wiki-listed.
- Instrument bass / friction 0.6: Wiki-generic, no field to
  receive the first.

## Size estimate

This block: **XS** inside the family wave (3 states + 1 item +
2 tiles, zero behaviour code). Descriptor retrofit: **S**.
Family + recipes + tests: **S**. Stalk/jungle source chain:
separate **M–L** waves (`bamboo_block.md`).
