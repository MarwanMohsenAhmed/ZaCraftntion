# bamboo_block — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json`/`items.json`/`recipes.json`, local dump), Minecraft Wiki
(Block of Bamboo / Block of Stripped Bamboo / Bamboo),
`docs/blocks/analysis/spruce_log.md` (species-descriptor design, §4.1),
`bamboo_planks.md` + `bamboo_mosaic.md` (siblings, already landed),
our code at HEAD `12f4494` (registry 209 states, atlas 81/256 tiles).
Headline: bamboo_block is the descriptor's stress test. It is a
rotated pillar like a log (axis x/y/z, axe-strip, end caps), but it is
**not a log**: only two forms exist (block + stripped, no "wood"
all-bark form), it is in `#minecraft:bamboo_blocks` and **not** in
`#minecraft:logs`/`logs_that_burn`, it yields **2** planks not 4, it
cannot be smelted into charcoal, its source is a crafted 3×3 of nine
bamboo stalks (not a tree), and its sound is `bamboo_wood`. A
descriptor that conflates "pillar" with "log" gets at least four
behaviours wrong (leaf anchor, charcoal, campfire/smoker ingredient,
planks yield); §4.1 splits those predicates. The block itself is
trivial data — 6 states, 2 items, 4 tiles — and its planks (181) and
mosaic (182) already exist stranded, waiting for exactly this source.

## 1. Minecraft spec

### 1.1 The block and its stripped variant (26.1 dump-verified)

`minecraft:bamboo_block` ("Block of Bamboo"), rotated pillar,
**3 states** `axis ∈ {x,y,z}`, default `axis=y` (block id 60, states
168–170). End-cap texture on the faces perpendicular to axis, green
stalk-bundle side on the other four. Exactly **one** sibling form —
there is no bamboo equivalent of oak_wood/stripped_oak_wood:

| Block | 26.1 block/state ids | Difference |
|---|---|---|
| `bamboo_block` | 60 / 168–170 | green sides, pale end caps; crafted 9 bamboo 3×3 |
| `stripped_bamboo_block` | 70 / 198–200 | axe-strip a placed block, axis kept, 1 durability, irreversible; yellow sides + end caps |

Both: hardness **2.0**, blast **2.0**, `mineable/axe`, no
correct-tool requirement (drops itself by hand), filterLight 15,
emission 0, full opaque cube, stack 64, item ids 147 / 170. Break
times identical to logs/planks (hand 60 ticks, wooden axe 30, stone
15, copper 12, iron 10, diamond 8, netherite 7, gold 5). Silk/Fortune
no effect. Explosion drop decay 1/power (JE). Placement axis from
clicked face (top/bottom→y, north/south→z, east/west→x), one item per
form, breaking any axis drops that form's item. Axe-use strips
same-axis, use beats placement, sneaking does not prevent it
(oak_log §1.4 rules).

### 1.2 Map colours — top 18, side 7 (Wiki-verified)

Rotated-pillar rule as spruce_log §1.2: `axis=y` shows the top/inner
colour, `axis=x/z` the side colour; the stripped form shows the inner
colour on all axes. For bamboo (Wiki infobox pair, top sprite listed
first; stripped infobox single entry):

- **Inner/top: 18 COLOR_YELLOW** — block axis=y, stripped block
  (all axes). Coincides with bamboo_planks/mosaic as landed (18).
- **Side: 7 PLANT** — block axis=x/z only. The green stalk bundle
  maps green, unlike every log species whose bark colour is a brown/
  grey family colour.

Clone traps, all directions: copying the oak props arm gives 13/34;
spruce gives 34/26; pale gives 14/11; copying the bamboo *planks*
value gives 18/18 (lying blocks map yellow instead of green — the
subtlest failure, since 18 is half right). The pair (18, 7) must come
from species data. Note the sibling analyses conflicted on whether
bamboo *planks* is 18 or 22 COLOR_LIGHT_GRAY (bamboo_planks.md says
18, bamboo_mosaic.md says 22; code landed 18 with a verify comment in
`builtin.rs`). That conflict does **not** touch this block: the
bamboo_block infobox pair 18/7 and stripped 18 are independently
listed. Do not "fix" one from the other.

### 1.3 Fire, fuel, sound, tags — where bamboo is not a log

- Flammability **ignite 5** (Wiki infobox), **catches fire from lava:
  Yes** — unlike logs, which have the JE no-direct-lava-ignition quirk
  (oak_log §1.5). Burn odds **5 assumed** log-class ⚠ [verify] — dump
  carries no flammability field and the infobox shows only the ignite
  number. Not in `logs_that_burn` (see tags), yet flammable: the tag
  is not the flammability mechanism, per-block odds are.
- Fuel **300 ticks** per item, both forms (1.5 smelts). Chain
  efficiency: 9 bamboo items smelt 2.25 raw, 1 block 1.5, the 2
  planks from it 3.0 — block is the fuel-worst form, planks optimal.
- **No charcoal**: unlike logs, neither form smelts into charcoal
  (MC-257428, works-as-intended). Any charcoal recipe keyed on a
  generic log/pillar group must exclude bamboo explicitly.
- Sound group **`bamboo_wood`** (`block.bamboo_wood.break/place/hit/
  step/fall`), whole bamboo family. Our `SoundGroup::BambooWood`
  already exists and planks/mosaic already use it — no enum work.
- Tags (Wiki data values, both forms): block `mineable/axe` +
  **`bamboo_blocks`**; item `bamboo_blocks`. **Not** `logs`, **not**
  `logs_that_burn`, not `overworld_natural_logs`. Consequences that
  must be modelled, not assumed from pillar shape:
  - Leaf-decay anchor (`#logs` consumer): bamboo block beside oak
    leaves does **not** stop decay. This is the inverse of the live
    pale_oak_wood bug (spruce_log §2.6): pale must anchor and
    doesn't; bamboo must not anchor and a naive `is_pillar` anchor
    would make it.
  - Campfire (3× `#logs`) / smoker (4× `#logs`) ingredients: bamboo
    blocks are not accepted (verify against recipe data when those
    land; the tag absence is the evidence).
  - Charcoal: excluded (above), consistent with tag absence.
- Note-block instrument bass, friction 0.6, push NORMAL, opaque
  redstone conductor, suffocates, mob-spawn surface. ⚠
  instrument/friction Wiki-generic; we have no instrument field.

### 1.4 Crafting — the irregular chain

- **9 bamboo (item) → 1 bamboo_block**, shaped 3×3 full grid
  (dump-verified: 9× item 270 → 147). Needs a crafting table by
  shape. **Cannot be crafted back into 9 bamboo** — one-way
  compression, unlike storage blocks.
- **1 bamboo_block → 2 bamboo_planks**, shapeless (dump-verified:
  `[147] → {45, count 2}`). **Half the log yield.** Stripped form
  also → 2 (Wiki crafting-usage table lists both; dump lists only
  the unstripped variant — same known dump limitation as spruce
  wood/stripped variants, spruce_log §1.3). The recipe ingredient is
  therefore the `#bamboo_blocks` any-of group {block, stripped},
  count 1, result 2 — the first planks recipe whose yield is not 4.
- Stripped form as ingredient (dump-verified): bamboo_hanging_sign
  6 stripped + 2 chain → 6; bamboo_shelf 6 stripped → 6 (not
  planks — do not generate from a planks template, bamboo_planks
  §1.2). Unstripped block's only crafting use is the planks recipe.
- No 4→3 "wood" recipe, no stonecutter, no smelting input. Mosaic is
  downstream of planks→slab, not of this block directly
  (bamboo_mosaic.md §1.2).

### 1.5 Source: the bamboo stalk (separate blocks, needed for survival)

The block never generates in terrain and is not a tree product. Its
only survival source is the bamboo plant item (item 270), from:

- `bamboo` stalk block (id 792, **12 states** age 0–1 × leaves
  none/small/large × stage 0–1, hardness/blast 1/1, filterLight 0,
  `sword_instantly_mines`) and `bamboo_sapling` shoot (id 791,
  1 state, 1/1); both drop 1 bamboo item per segment. Potted form
  exists (793). BLOCK-LIST lines 810–812 — far behind this block.
- Growth: planted on grass/dirt/coarse/rooted dirt/gravel/mycelium/
  podzol/sand/red sand/suspicious sand+gravel/mud/moss/shoot/itself;
  top needs light ≥ 9; random tick 1/3 chance to grow one segment
  (mean ≈4096 ticks ≈205 s at default randomTickSpeed 3); height cap
  12–16 (per-plant); bone meal +1–2 segments; breaking any segment
  breaks and drops every segment above; piston push pops it as item.
  Flammable stalk ignite 60, shoot not flammable ⚠ Wiki.
- Generation: scattered single shoots in jungle, dense stands in
  bamboo jungle, **not** in sparse jungle. Secondary sources: jungle
  temple / shipwreck chest loot, panda drops, jungle fishing junk
  ⚠ [verify per version]. None of this exists here (§2).
- Bamboo item side-uses that arrive with the item: fuel **50 ticks**
  (0.25 smelts — weakest fuel), 2 bamboo vertical → 1 stick,
  6 bamboo + 1 string → 6 scaffolding, panda breeding food. Not
  compostable.

## 2. ZaCraftntion today

- **No bamboo_block / stripped / bamboo item / stalk anywhere.**
  What exists around it, landed in wave 6: `bamboo_planks` (state
  181, map 18, `BambooWood`, fuel 300, in `PLANKS` any-of group) and
  `bamboo_mosaic` (182, explicit props arm, map 18, fuel 300, not in
  `PLANKS`). Both are creative-sourced: planks have **no recipe**
  (no block to craft from), and mosaic's recipe is a recorded
  deviation — `2 bamboo_planks → 1 mosaic` in `zc-items` RECIPES,
  where Minecraft is 2 bamboo *slabs* vertical (slab doesn't exist
  yet). Landing bamboo_block must not compound this: the planks
  recipe it adds is any-of {block, stripped} ×1 → **2**, and the
  mosaic deviation stays flagged until bamboo_slab lands.
- **Log machinery is still oak-hardcoded + pale clone** (HEAD
  `12f4494`; spruce descriptor §4.1 not yet landed — wave 11 is
  queued to do it). The six touchpoints, bamboo-relevant deltas:
  1. `zc-registry`: `oak_log_family_state`/`oak_log_family`
     (4 forms × axis) and `pale_oak_wood_state`/`is_pale_oak_wood`
     (wood only). Bamboo needs 2 forms × axis; a third hand clone
     (`bamboo_block_state`) is exactly what spruce §4.1 exists to
     prevent — but the descriptor as designed assumes 4 forms
     (§4.1 below).
  2. `apply_minecraft_props`: oak arm (map 13/34, Wood, 5/5,
     drop-by-prefix) and pale arm (14/11). Neither is right for
     bamboo (18/7, BambooWood); a clone arm is a third chance to
     ship a wrong pair, and prefix matching is actively dangerous
     here: `key.starts_with("zc:bamboo")` would swallow planks,
     mosaic, and every future bamboo family block (door, fence,
     sign…), while `starts_with("zc:stripped_bamboo")` ordering
     vs the sapling drop chain shows how prefix arms rot.
  3. `zc-meshing::tile_for_face`: oak-family arm (end tile on
     axis-perpendicular faces unless wood form; stripped swap).
     Bamboo is the simple case — no wood form, so end faces always
     take the cap tile — but only if the arm is descriptor-driven;
     today bamboo states would fall through to whatever default
     tile the match ends with. No UV rotation for lying side grain
     (shared oak B4).
  4. `zc-sim::try_place`: two duplicated axis-from-clicked-face arms
     (pale, then oak). Bamboo clone = third copy.
  5. Viewer axe-strip: gated on `oak_log_family`, family 0/2 →
     family+1. Bamboo form 0 → 1 fits the even→odd pattern *if*
     allocated as variants 0/1, but the gate excludes it today;
     pale wood likewise unstrippable. Strip still viewer-side.
  6. `zc-behavior::leaves::computed_distance`: anchor =
     `oak_log_family(state).is_some()`. **Bamboo must stay
     non-anchoring** (§1.3). If the spruce-wave fix widens the
     anchor to a generic `is_log(descriptor)` and bamboo is added
     to the descriptor table as just another row, bamboo would
     wrongly anchor leaves unless the descriptor carries the
     distinction (§4.1). This is the single easiest parity bug to
     ship in this wave, and no existing test would catch it.
  7. `zc-items`: planks/mosaic `fuel_block(…, 300)` exist; no
     bamboo item, no block items, `LOGS` const is 4 oak keys →
     oak_planks ×4. Adding bamboo keys to `LOGS` would craft
     **oak** planks at yield 4 — both wrong. Needs its own
     `BAMBOO_BLOCKS` group → bamboo_planks ×2.
  8. Creative inventory (`zc-ui`): axis-state exclusion is a
     hardcoded state list (184/185 pale, sapling stage-1s, …).
     Bamboo axis x/z states need exclusion entries or, preferably,
     descriptor derivation (show axis=y only) per spruce §4.1.8.
- **Terrain**: 5 biomes (Ocean/Plains/Forest/Desert/RockyHills),
  oak trees only. No jungle/bamboo-jungle biome, no stalk
  generation, no chest loot/pandas/fishing. Even with the bamboo
  item + recipes landed, survival obtainability is zero until the
  stalk (BLOCK-LIST 810–812) or a jungle biome is pulled forward.
- **Textures**: Faithful source present unbundled both resolutions:
  `bamboo_block.png` (side), `bamboo_block_top.png` (cap),
  `stripped_bamboo_block.png`, `stripped_bamboo_block_top.png`
  under `~/workspace/faithful-ref/{f32,f64}/…/block/` — 4 tiles for
  the family. Atlas 81/256, tint mask `[u64;4]` — capacity not a
  constraint. No tint (fixed colours).
- Engines that already consume the row correctly once it exists:
  mining/loot (hardness/axe/self-drop), blast/piston/spawn/
  conduction/suffocation, save palette (key-based), lighting
  (opacity 15), count-based crafting (`any_of` group + result_count
  2 already expressible; 9× bamboo needs_table expressible as
  ingredient count 9 — shape fidelity "full 3×3 only" is the known
  count-model approximation, and here it is harmless: 9 of one item
  has no other arrangement that matters).

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | Block existence | 6 states + 2 items + 4 tiles | nothing; planks/mosaic stranded without source | **High** for this block; trivial data once allocated |
| 2 | Descriptor shape | 2-form pillar, not a log | spruce §4.1 design assumes 4 forms + log semantics | **High architectural** — §4.1; bamboo is the escape-hatch proof bamboo_planks predicted |
| 3 | Leaf anchor | bamboo does **not** anchor (`#logs` absent) | anchor oak-only today (correct for bamboo by accident, wrong for pale) | **High** — generic-`is_log` fix inverts this if descriptor lacks the flag |
| 4 | Map pair | top 18 / side 7, stripped 18 | no row; every existing arm wrong; planks-copy 18/18 half-wrong | Low, but the field clones get wrong |
| 5 | Planks recipe | any-of {block, stripped} ×1 → **2** bamboo_planks | planks uncraftable; `LOGS` group would give oak ×4 | Medium — one recipe + own group; yield is the trap |
| 6 | Source chain | 9 bamboo → block; stalk plant/jungle | no bamboo item, stalk, shoot, jungle biome | **High** for survival; sequencing call §6 |
| 7 | Charcoal / campfire / smoker | excluded (no `#logs`) | no furnace/campfire yet; exclusion must be data, not discovered later | Medium, shared — record in descriptor now |
| 8 | Axe-strip | block → stripped, axis kept | oak only, viewer-side | Medium — falls out of §4.1 |
| 9 | Flammability 5/5, lava-catch yes, fuel 300 | yes | fields exist; no fire/furnace engine; lava-catch differs from logs | Medium, shared; burn odds [verify] |
| 10 | Sound | `bamboo_wood` | `SoundGroup::BambooWood` exists, planks/mosaic use it | Low — data entry, already paid |
| 11 | Mosaic recipe deviation | 2 bamboo slabs vertical → mosaic | 2 bamboo_planks → mosaic (slab absent) | Low — pre-existing; do not widen, fix at bamboo_slab |
| 12 | Mining/drops/piston/spawn | §1.1 | engines done, species-agnostic | Low — data entry |

## 4. Parity plan

### 4.1 Descriptor: bamboo forces three fields spruce didn't need

Adopt spruce_log §4.1 `WoodSpecies` table (wave 11), with these
amendments so bamboo is a row, not a branch. If wave 11 already
landed the descriptor without them, this wave adds the fields with
defaults that keep existing rows bit-identical.

1. **Form count / kind.** Spruce's `states: [[u16;3];4]` with
   sentinel cells can represent bamboo (variants 2/3 sentinel), but
   `complete: false` would then mean two different things: pale
   "forms exist in MC, not yet allocated" vs bamboo "forms do not
   exist in MC, never allocate". Conflating them invites a future
   wave to "complete" bamboo with invented wood forms. Add an
   explicit discriminator, e.g.
   `forms: PillarForms::LogFamily | PillarForms::BambooBlock`
   (or `variant_count: u8` + `complete: bool` kept orthogonal).
   Generic helpers: `stripped_form` maps 0→1 for bamboo and
   0→1/2→3 for logs, `None` for sentinel *and* for
   never-exists cells; recipes/strip/creative-list iterate only
   real variants.
2. **Log-tag semantics split from pillar mechanics.** Placement
   axis, meshing caps, and stripping key on "is pillar" (all rows).
   Leaf anchor, charcoal, campfire/smoker ingredients key on
   `in_logs_tag: bool` — true for oak/spruce/pale/…, **false for
   bamboo**. `is_log(id)` (anchor predicate) must consult the flag,
   never mere descriptor membership. Likewise `charcoal: bool` can
   derive from `in_logs_tag` today (bamboo is the only exception
   and it aligns), but record the derivation in a comment/test so a
   future exception (nether stems: in `logs`? no — crimson/warped
   stems are `crimson_stems`/`warped_stems`, also not charcoal)
   doesn't silently inherit wrongly. Nether stems are the next
   2-form, non-`#logs` pillar rows — bamboo's shape is their
   template, another reason to model it properly once.
3. **Planks yield + source recipe as data.** `planks_yield: u8`
   (4 logs, **2 bamboo**) and the any-of group derived from real
   variant base keys ({bamboo_block, stripped_bamboo_block}).
   Source acquisition differs in kind (9 bamboo items vs tree), so
   no generic "source recipe" field — the 9→1 recipe is a plain
   `zc-items` row (§4.2), not descriptor-generated. Sound already
   needs a per-row field for cherry (cherry_log analysis:
   `CHERRY_WOOD`); bamboo row sets `BambooWood`, map pair (18, 7),
   ignite/burn (5, 5), fuel 300.

Anti-clone test additions (spruce §4.4 style): bamboo descriptor row
differs from log rows exactly in forms/in_logs_tag/planks_yield/
sound/map pair; `is_log(bamboo_block_axis_y) == false` while
`log_family(...)` (pillar ref) is `Some`; oak leaves beside bamboo
block (any axis/form) keep distance 7 and decay, beside spruce/pale
log distance 1 (one test pins both directions of the anchor bug).

### 4.2 Bamboo family itself — S, data entry once ids allocated

1. Registry: 6 states `opaque_cube(…, 2.0, Axe)`, keys
   `zc:bamboo_block`, `zc:bamboo_block/axis_x`, `…/axis_z`,
   `zc:stripped_bamboo_block`, `…/axis_x`, `…/axis_z` (axis=y =
   bare key; slash form per spruce §6 Q5 recommendation). Props via
   descriptor: blast 2, map 18/7 (stripped 18 all axes),
   `BambooWood`, ignite/burn 5/5, drop per form,
   requires_correct_tool false, spawn_surface true, push NORMAL.
   If descriptor is rejected, fallback is a dedicated exact-key arm
   — **not** a `starts_with("zc:bamboo")` prefix arm (§2.2).
2. Items: 2 × `fuel_block(key, axis_y_state, 300)`, stack 64.
   Plus, if the source recipe lands in the same wave (§6 Q2):
   `zc:bamboo` material item, `fuel_material(…, 50)`, stack 64 —
   item only, no state/tile; its block form is the stalk wave.
3. Meshing/packs: 4 tiles (side/cap × unstripped/stripped) into
   faithful-32x + faithful-64x, pack.toml entries, License v4
   hygiene as oak; tile names `bamboo_block_side/end`,
   `stripped_bamboo_block_side/end` following oak naming. Cap tile
   on axis-perpendicular faces, side elsewhere, both forms (no
   wood-form exception). No tint.
4. Recipes: `any_of BAMBOO_BLOCKS ×1 → 2 bamboo_planks`,
   needs_table false; `9× zc:bamboo → 1 bamboo_block`,
   needs_table true (3×3 shape class). Optional same-wave:
   `2× zc:bamboo → 1 stick` (vertical in MC; count model accepts
   any arrangement — recorded approximation, needs_table false).
   Scaffolding/hanging-sign/shelf wait for string/chain/shelf
   blocks. Recipe priority: planks-from-block vs block-from-bamboo
   cannot collide (disjoint ingredients); no craft_first issue.
5. Strip/placement/anchor: no bamboo code if §4.1 lands — strip
   via `stripped_form`, placement via pillar arm, anchor correctly
   *absent* via `in_logs_tag: false`.
6. Creative inventory: axis x/z excluded via descriptor derivation
   (spruce §4.1.8); if that derivation didn't land, add the 4
   axis-variant states to the hardcoded exclusion list and note
   the debt.

### 4.3 Allocation needs (claiming NO ids — main agent ledger assigns)

- This family: **6 block state ids, 2 item ids, 4 tile ids**
  (+1 item id if `zc:bamboo` material lands with it).
  Registry 209 → 215, tiles 81 → 85/256. No capacity issue.
- BLOCK-LIST order is bamboo_block (line 81) → stripped_bamboo_block
  (91), interleaved with other species' stripped logs. Recommend
  allocating both forms together in the bamboo_block wave
  (descriptor row is all-or-nothing; a block that cannot be
  stripped for ten waves is a parity hole with a known shape).
  Stalk/shoot/potted (810–812) stay separate unless §6 Q2 pulls
  the source chain forward.
- `--` criteria proposal: 6 states + items + tiles + placement
  axis + strip + map pair 18/7 + BambooWood + planks recipe
  (any-of, yield 2) + 9-bamboo recipe + non-anchor test. Stalk
  growth/jungle generation/fire/furnace/UV-rotation are recorded
  shared deferrals — but note survival obtainability then still
  depends on the bamboo item being obtainable, which it isn't
  until the stalk wave; owner decides if `--` waits (§6 Q3),
  consistent with spruce_log §6 Q3 framing.

### 4.4 Tests (exact assertions, when implemented)

- Rows: all 6 states hardness 2, blast 2, ignite/burn (5,5), axe,
  requires_correct_tool false, drop = own form, sound BambooWood;
  map colours: block y=18, block x/z=7, stripped all axes=18.
- Descriptor: bamboo row forms = 2-variant kind; sentinel/never
  cells return None from `log_family_state`/`stripped_form`;
  `stripped_form(stripped_bamboo) == None`; anti-clone row diff
  (§4.1) — yield 2, in_logs_tag false, sound/map differ, odds/fuel
  equal to log rows.
- **Anchor negative test**: oak leaves (distance 7, non-persistent)
  adjacent only to bamboo_block/stripped (each axis) stay distance
  7 and decay on random tick; control: same leaves beside oak log
  distance 1. (Pins §3 gap 3 both directions with spruce/pale
  positive test.)
- Placement: 6 clicked faces → axis y/y/z/z/x/x for both forms.
- Meshing: axis=x block East/West = cap tile, other 4 = side;
  axis=z stripped North/South = stripped cap; axis=y both forms
  Up/Down = cap.
- Strip: axe on axis=z bamboo_block → stripped axis=z, durability
  −1; axe on stripped → no-op/placement proceeds; non-axe →
  placement. Pale/spruce strip regression unchanged.
- Mining: hand 60 ticks drops 1 own form; wooden axe 30; diamond
  axe 8; any axis drops same item.
- Recipes: bamboo_block → 2 bamboo_planks; stripped → 2; 1 oak log
  → 4 oak planks (not bamboo, yield unchanged); bamboo block in
  `LOGS` group absent (crafting with only bamboo blocks never
  yields oak planks); 9 bamboo → 1 block, 8 bamboo → nothing;
  no recipe block → 9 bamboo (one-way); mosaic recipe unchanged
  (deviation not widened).
- Texture: both packs resolve all 4 tiles, not `missing`;
  creative inventory shows exactly 2 bamboo-block entries.

## 5. Architecture blockers

- **B1 (decision, this block): descriptor must model non-log
  pillars** (§4.1). Spruce §4.1 as written would either exclude
  bamboo (clone #N for the one species that differs most) or
  include it wrongly (anchor/charcoal/yield). Three fields —
  forms kind, `in_logs_tag`, `planks_yield` — close it, and
  crimson/warped stems reuse the same shape later.
- **B2 (survival source): stalk + jungle.** Block + recipes alone
  leave bamboo unobtainable in survival (item exists, nothing
  drops it). Stalk is a real plant system (12 states, growth,
  support soils, segment-break cascade, sword mining) plus biome
  generation — its own wave(s), BLOCK-LIST 810–812. Pull forward
  or accept creative/crafting-first with `--` criteria stating so.
- **B3 (shared, pre-existing): fire engine** (5/5 + lava-catch
  data lands, no consumer; note bamboo's lava-catch differs from
  logs — fire engine must read per-block data, not log-class
  assumptions), **furnace** (fuel 300/50, charcoal exclusion),
  **UV rotation** for lying side grain, **strip in viewer**,
  **recipe shape** (3×3-full and vertical-stick approximations in
  count model; harmless here, recorded).
- **B4 (downstream consumers absent):** bamboo_slab (fixes mosaic
  recipe), hanging sign/shelf (stripped-form recipes), scaffolding
  (bamboo item + string), raft entity, panda. None block this
  block; stripped form's recipe value arrives with sign/shelf.
- Non-blockers checked: state-id space (209/65536), atlas
  (81/256), `SoundGroup::BambooWood` already landed, save palette
  (explicit keys), lighting/physics (full opaque cube), crafting
  model (any_of + result_count 2 + count-9 ingredient all
  expressible today).

## 6. Open questions for owner

1. Descriptor amendments (§4.1: forms kind, `in_logs_tag`,
   `planks_yield`) folded into the wave-11 spruce descriptor, or
   bamboo lands later as its own row once spruce proves the table?
   Recommend folding in — retrofitting `in_logs_tag` after the
   anchor fix ships is how the bamboo-anchor bug gets born.
2. Source chain scope this wave: (a) block+stripped+recipes only,
   bamboo item included but survival-unobtainable until stalk
   wave; (b) pull stalk+shoot forward (plant system, M) for a
   closed loop; (c) block only, no bamboo item/recipe until stalk.
   Recommend (a) — recipes testable, item id allocated once,
   stalk stays its own analysis.
3. `--` scope: family+recipes+strip+non-anchor now, stalk/jungle/
   fire/furnace as recorded deferrals — or hold `--` until bamboo
   is survival-obtainable? (Same framing as spruce §6 Q3; answer
   should be consistent across species.)
4. Allocate both forms (6 states) in the bamboo_block wave despite
   BLOCK-LIST interleaving (81 → 91)? Recommend yes.
5. Burn odds 5 and campfire/smoker exclusion are Wiki/tag-inferred
   [verify] — accept for landing, verify before `--` via Mojang
   data pull if one happens for other reasons?

## Uncertainty flags

- Map pair **18 COLOR_YELLOW (top) / 7 PLANT (side)**, stripped 18:
  Wiki infobox-sourced; dump carries no map colours. Two listings
  agree (block pair + stripped single). The bamboo *planks* 18-vs-22
  sibling conflict is a different block and does not propagate here
  (§1.2) — but a Mojang data pull settling planks should settle
  this pair in the same pass.
- Burn odds **5** assumed log-class; ignite 5 + lava-catch Yes are
  Wiki-listed. Dump has no flammability fields. Flagged [verify].
- Stripped → 2 planks: Wiki crafting table; dump lists only
  unstripped (known dump limitation, spruce precedent). Low risk.
- Campfire/smoker exclusion inferred from `#logs` absence in Wiki
  tag listing; verify against recipe/tag data when those blocks
  land. Charcoal exclusion is explicit (MC-257428 WAI), not inferred.
- Stalk growth numbers (1/3 random tick, ~4096-tick mean, 12–16
  cap, light ≥9, bone meal 1–2) and generation (jungle scattered /
  bamboo jungle dense / sparse none) are Wiki-sourced for §1.5
  context; exact configured-feature parameters belong to the stalk
  analysis, not re-derived here. Secondary sources (chest loot,
  panda, fishing) [verify] per version.
- Instrument bass / friction 0.6 / spawn surface: Wiki-generic
  pillar values; no instrument field exists to receive the first.

## Size estimate

Bamboo family itself: **S** (6 states + 2 items + 4 tiles +
2–3 recipes, zero behaviour code under descriptor). Descriptor
amendments (§4.1): **S** if folded into wave-11 spruce work,
**M** retrofit if anchor/charcoal consumers ship first. Stalk +
jungle source chain: separate **M–L** plant/biome waves.
