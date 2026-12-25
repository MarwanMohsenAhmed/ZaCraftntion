# stripped_birch_log — deep analysis and parity plan

Sources: `birch_log.md` (sibling analysis, incl. its Wiki map-art
cross-check), minecraft-data Java 26.1 + 1.21.11 `blocks.json` /
`items.json` / `recipes.json` (identical rows), ZaCraftntion code at
`12f4494`. This is the stripped form of the birch family; everything
species-generic is already pinned in `birch_log.md` and not re-derived
here. The two things this file exists to confirm are the map colour
and the recipe set, because both differ from the unstripped log.

## 1. Minecraft spec (exact)

### 1.1 Identity and states

`minecraft:stripped_birch_log`, rotated pillar, **3 states**
`axis ∈ {x, y, z}`, default `axis=y` (dump: block id 62, states
174–176, default 175; item id 150). Pale stripped grain on the four
side faces, ring caps on the two faces perpendicular to `axis`.
Hardness **2.0**, blast **2.0**, `mineable/axe`, filterLight 15,
emission 0, full-cube collision/selection, stack 64, drops itself
with any tool including bare hand (no tier gate, no Fortune/Silk
effect), tags `logs` / `logs_that_burn` / `birch_logs` /
`mineable/axe` [tag list verify against Mojang tag data — dump
carries no tags]. Flammability 5/5, fuel **300 ticks**, smelts to
1 charcoal, sound `wood`, note-block bass, push NORMAL, spawn
surface, leaf-decay anchor via `#logs` (any species' leaves, any
axis). Placement axis from clicked face (top/bottom → y,
north/south → z, east/west → x); one item for all three axes;
breaking any axis drops the same item. Mining ticks as oak/birch
log: hand 60, wooden axe 30, stone 15, iron 10, diamond 8.

### 1.2 Map colour — confirmed 2 on ALL axes

**`stripped_birch_log` axis=x, y and z are all map colour 2 SAND.**
This is the point of divergence from `birch_log`, whose lying states
(axis=x/z) are 14 QUARTZ (white bark side) while axis=y is 2. Once
stripped, the white bark is gone: side grain and end grain both take
the pale SAND colour, so there is no axis rule left. Confirmed via
the Wiki map-art listing cross-checked in `birch_log.md` §1.2
(stripped birch listed under `2 SAND` with no axis qualifier, unlike
the unstripped log side under 14). The minecraft-data dump carries
no map colours, so this rests on the Wiki table, same provenance as
every other species' map pair; Mojang registration data would be
the final confirmation if the owner wants it before `--`.

Implementation consequence: a species descriptor that stores only
`(map_end, map_bark)` = (2, 14) for birch would paint lying
stripped logs QUARTZ 14 — wrong. The descriptor needs the stripped
colour as its own field (or per-form colours): birch is
log (2 end / 14 bark), stripped log 2, wood 2 [verify, see
`birch_log.md` §1.2], stripped wood 2. Birch is the species that
proves `(end, bark)` alone is not enough.

### 1.3 Obtaining — axe only, no crafting recipe

- **Axe right-click on `birch_log`** → `stripped_birch_log`, **same
  axis**, 1 durability, irreversible, no item drop. This is the
  only survival source: exact search of `recipes.json` shows no
  recipe with stripped birch log as result, and no tree/worldgen
  feature places it (structures use stripped oak/spruce, not birch
  [verify if structure scope ever opens]).
- Axe on an already-stripped log does nothing (no second strip, no
  revert to bark).

### 1.4 Recipes consuming it

Dump-verified exact recipes (item 150 as ingredient):

| Recipe | Shape | Result |
|---|---|---|
| Stripped birch wood | 4× stripped_birch_log in 2×2 | **3× stripped_birch_wood** |
| Birch hanging sign | 2× iron_chain top corners + 6× stripped_birch_log (two full rows) | **6× birch_hanging_sign** |
| Birch shelf | 6× stripped_birch_log (top row + bottom row, middle empty) | **6× birch_shelf** |

Plus tag/semantic recipes the dump flattens or omits:

- **1× stripped_birch_log → 4× birch_planks**, shapeless,
  species-exact. Caveat: `recipes.json` lists only
  `birch_log → birch_planks` — the dump does not expand the
  `#birch_logs` ingredient variants (same flattening for oak:
  only `oak_log` listed, stripped/wood variants absent). Wiki
  semantics: any of the four birch forms yields birch planks, and
  never oak planks. Trust the Wiki here, not the dump's silence.
- Generic `#logs` consumers accept it as one of the log slots:
  campfire / soul campfire (3 logs bottom row + 3 sticks + coal /
  charcoal / soul material), smoker (4 logs around a furnace).
  Dump confirms stripped birch variants of all three.
- Furnace: fuel 300 ticks; smelting → 1 charcoal (shared furnace
  gap, data note only).

Note the exactness split: planks accepts **any single** birch form
(count 1, summed `any_of` group is correct), but stripped wood
requires **4 of this exact form** — 2 birch_log + 2
stripped_birch_log must be refused, and 4 birch_log makes
birch_wood, not stripped wood. Hanging sign and shelf are
species-exact on this form: stripped oak log does not substitute.

## 2. ZaCraftntion today

**Absent entirely** — no state, item, tile, or recipe (registry
209 states, tiles 81/256 at `12f4494`). Around it: `birch_planks`
and `birch_sapling` exist stranded (`birch_log.md` §2), and
`stripped_oak_log` exists as the oak-family precedent (3 axis
states, fuel-300 item, `LOGS` group member feeding oak planks).
All birch-family machinery gaps from `birch_log.md` §2 apply
unchanged: oak-hardcoded registry helpers / props arm / meshing
arm / sim placement / viewer stripping / leaves anchor / items
groups / UI axis-exclusion list, no species descriptor yet.
Faithful `stripped_birch_log.png` + `stripped_birch_log_top.png`
verified present unbundled in both f32 and f64 clones; no tint.

Stripped-specific traps on landing:

1. **Map colour**: §1.2 — lying stripped must stay 2, not inherit
   birch bark 14 from a naive `(end, bark)` descriptor or an
   axis-based props arm cloned from the unstripped log.
2. **Recipe group trap**: adding `zc:stripped_birch_log` to the
   existing oak `LOGS` group would make it craft **oak planks**.
   It belongs in a birch species group → birch planks only.
3. **Strip target wiring**: viewer stripping checks
   `oak_log_family` only; birch log → stripped birch must preserve
   axis and cost 1 durability, and stripped birch must not be
   strippable again (family index already at stripped form).
4. **Exact-×4 recipe**: stripped wood needs exact-key ingredient
   `("zc:stripped_birch_log", 4)`; a summed `any_of (BIRCH_LOGS, 4)`
   would wrongly accept mixed forms. One-key `craft_first`
   priority vs the 1→4 planks recipe is the inherited UX question
   (`birch_log.md` B4).

## 3. Gap table

| Property / behavior | Minecraft | Ours | Severity |
|---|---|---|---|
| 3 axis states + item + 2 tiles | yes | absent | **High** (with family) |
| Map colour 2 all axes | §1.2 | no row; bark-pair clone gives 14 lying | Medium (clone trap) |
| Axe-strip birch_log → this, same axis | only source | stripping oak-only, birch log absent | **High** |
| 1 → 4 birch_planks | species-exact | no recipe; oak `LOGS` trap | **High** |
| 4 → 3 stripped_birch_wood | exact form ×4 | missing for all species | Medium |
| Hanging sign / shelf recipes | 6× this form | blocks absent (later BLOCK-LIST) | Low (deferred rows) |
| Fuel 300 / charcoal | yes | fuel pattern exists; no furnace | Low (shared) |
| Leaf anchor `#logs` | any species | oak only | Medium |
| Campfire/smoker `#logs` slot | yes | blocks absent | Low (shared) |

## 4. Parity plan

Land **with the birch family wave, not alone**: stripped log
without birch log has no survival source, and without stripped
wood its ×4 recipe dangles. Allocation if isolated would be
3 states / 1 item / 2 tiles; the family allocation is 12 / 4 / 4
(parent allocates, no ids claimed here).

1. Species descriptor per `birch_log.md` §4 Step 0, extended with
   per-form map colours (§1.2): birch stripped = 2 constant.
2. Rows: keys `zc:stripped_birch_log` (+ `/axis_x`, `/axis_z` per
   the slash-props convention), `opaque_cube(…, 2.0, Axe)`, props
   blast 2.0, flammability 5/5, sound Wood, map 2 all axes,
   drop = own item. Tiles: stripped side + end appended, both
   pack.toml + 4 Faithful PNGs (32/64). Item fuel 300.
3. Strip wiring via descriptor `stripped_form(id)`: birch log any
   axis → stripped same axis, durability −1; stripped form is
   terminal. Meshing: end tile only on axis faces, stripped grain
   sides (lying-grain UV rotation is the shared oak debt).
4. Recipes: birch species group (4 forms) → 4 birch_planks;
   exact 4× stripped_birch_log → 3 stripped_birch_wood (and the
   birch_log → birch_wood + missing oak pair while here).
   Hanging-sign/shelf/campfire/smoker recipes wait for their
   blocks; record ingredient exactness from §1.4 so those waves
   don't re-derive it.

Tests (exact): map colour == 2 for axis x, y, z (the anti-clone
test); strip axis=z birch log → stripped axis=z, durability −1,
second axe use no-op; placement 6 faces → y/y/z/z/x/x; meshing end
tile only on ±axis faces; 1 stripped → 4 birch planks and **not**
oak planks; 4 stripped → 3 stripped wood, 2 log + 2 stripped
refused; stripped birch anchors oak leaves distance=1; creative
inventory shows 1 item, no axis variants; save round-trip axis=x.

## 5. Blockers and open questions

- **B1 — species descriptor** (inherited, `birch_log.md` B1):
  this block adds the per-form map-colour requirement to its
  shape; landing stripped birch as another hand clone repeats
  the pale-oak drift. No stripped-specific architecture beyond
  that field.
- **B2 — stripping lives in the viewer**, not a sim use-on-block
  path (inherited B2); descriptor makes birch work either way.
- Q1: Allocate the full birch family (12 states) in one wave
  despite BLOCK-LIST interleaving (log 72 → stripped 83 → wood
  94 → stripped wood 102), or strict list order? Recommend family
  together — strip source/target and ×4 recipes are one loop.
- Q2: Accept Wiki map-art provenance for map 2 all axes (and
  birch_wood 2), or require Mojang registration-data confirmation
  before `--`? Same pass settles pale oak's inferred pair.
- Q3: `craft_first` priority when holding 4 stripped logs —
  planks (1→4, repeatable) vs stripped wood (4→3)? Inherited
  from `birch_log.md` B4; recommend planks-first + documented
  debt until grid UI.

Size: **S** on top of the descriptor + birch family wave (the
descriptor migration is the M, paid once for all species).
`--` waits on the same shared systems as birch_log (fire,
furnace/charcoal, UV rotation, generation source chain).
