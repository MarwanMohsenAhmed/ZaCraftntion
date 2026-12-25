# stripped_pale_oak_log — deep analysis

Block-by-block parity programme. Sources: minecraft-data Java 26.1
(`blocks.json`/`items.json`/`recipes.json`, local dump),
`pale_oak_log.md` (sibling; map-colour cross-check §1.2, creaking
heart §1.4), `stripped_birch_log.md` / `stripped_spruce_log.md`
(format + stripped-form precedents), our code at HEAD `3343b38`
(registry 221 states, tiles 85/256, species descriptor landed in
wave 11). This file confirms the three things the parent asked
for — map colour, creaking-heart counting, recipes — and records
what changed since `pale_oak_log.md` was written: the descriptor
now exists, so this block is sentinel-cell data, not a clone. The
one trap that survives the descriptor is props: pale props are
still a hand-written key arm, and cloning it naively paints lying
stripped logs map 11 instead of 14.

## 1. Minecraft spec

### 1.1 Identity and states (26.1 dump-verified)

`minecraft:stripped_pale_oak_log`, rotated pillar, **3 states**
`axis ∈ {x,y,z}`, default `axis=y` (block id 67, states 189–191,
default 190; item id 155). Stripped grain on the four side faces,
ring caps on the two faces perpendicular to `axis`. Hardness
**2.0**, blast **2.0**, `mineable/axe`, no correct-tool
requirement (drops itself by hand, any axis → same item),
filterLight 15, emission 0, full cube, stack 64, tags
`pale_oak_logs` / `logs` / `logs_that_burn` / `mineable/axe`
[tag list verify against Mojang tag data — dump carries no tags].
Flammability ignite 5 / burn 5, fuel **300 ticks**, smelts to
1 charcoal, sound wood, note-block bass, push NORMAL, opaque
conductor, suffocates, mob-spawn surface, leaf-decay anchor via
`#logs` (⚠ Wiki-generic log rules, as flagged in
`pale_oak_log.md` §1.3). Placement axis from clicked face
(top/bottom→y, north/south→z, east/west→x). Mining ticks as oak:
hand 60, wooden axe 30, stone 15, iron 10, diamond 8. Silk/Fortune
no effect. Explosion drop decay 1/power (JE).

Obtaining: **axe right-click on `pale_oak_log`** → stripped, same
axis, 1 durability, irreversible, no item drop, use beats
placement, sneaking does not prevent it. No crafting recipe
produces it (exact dump search: item 155 appears only as an
ingredient, §1.4), and no worldgen feature places it — stripped
forms never generate (`pale_oak_log.md` §1.5). Axe on an
already-stripped log is a no-op. Note the source block
`pale_oak_log` itself does not exist in ZaCraftntion yet (§2), so
this block has no survival source until the family-completion
wave lands both.

### 1.2 Map colour — confirmed 14 on ALL axes

**`stripped_pale_oak_log` axis=x, y and z are all map colour
14 QUARTZ.** The unstripped log is 14 (axis=y, end grain) / 11
STONE (axis=x/z, bark); stripping removes the bark, so the axis
rule collapses to the inner colour everywhere — same shape as
stripped birch (2 all axes) and stripped spruce (34 all axes).
Provenance is the two-way Wiki cross-check already done in
`pale_oak_log.md` §1.2: Log infobox pair list gives pale oak
14/11 (pair immediately before poplar 22/34 — column alignment
checked against the post-26.1 poplar entry), and the Stripped Log
inner-colour list reads …, cherry 36, **pale 14**, poplar 22, …,
consistent with `pale_oak_planks` map 14 already in our props.
Status: **Wiki-verified two ways, not Mojang-dump-verified**
(minecraft-data carries no map colours); a data-generator pull
remains the only stronger source, optional before `--`
(`pale_oak_log.md` §6 Q5, inherited).

Implementation consequence, and the live trap: the descriptor
already encodes this correctly — pale row is
`map_inner: 14, map_bark: 11` and `log_map_color` returns inner
for odd forms (stripped) on every axis (`builtin.rs:208`). But
props are **not** descriptor-driven yet: `apply_minecraft_props`
has a hand arm matching `starts_with("zc:pale_oak_wood")` with
map `axis_x|axis_z → 11 else 14` (`builtin.rs:1349`). Two failure
modes when this block lands:

- Row added with no props arm → defaults (blast 0, map 0, wrong
  drop handling).
- Arm widened by cloning the wood rule → lying stripped log
  (axis=x/z) gets map **11**, wrong; and widening the prefix to
  `zc:pale_oak` would also swallow planks (blast 3, 5/20) and
  sapling (blast 0) — arm order makes it silent corruption.
  Widening must enumerate the four family key prefixes
  (`pale_oak_log`, `stripped_pale_oak_log`, `pale_oak_wood`,
  `stripped_pale_oak_wood`) with the stripped→14 rule and
  per-form drop keys (axis variants drop the bare form item),
  or better, drive the arm from `log_family`/`log_map_color`
  and delete the key matching. The anti-clone test is map == 14
  for axis x, y, z (§4).

### 1.3 Creaking heart — stripped counts for activation, not the recipe

Confirmed from `pale_oak_log.md` §1.4, restated for this form
because the answer splits three ways:

- **Activation: YES, stripped counts.** A placed creaking heart
  is dormant/awake iff the neighbours at ±its axis are each one
  of the four pale family variants — `pale_oak_log`,
  **`stripped_pale_oak_log`**, `pale_oak_wood`,
  `stripped_pale_oak_wood` — **with the same axis value as the
  heart**. Alignment, not enclosure; side faces need nothing.
  So a heart column built from stripped logs works, and mixing
  forms (stripped above, wood below) works, provided axes match.
  A stripped log on the wrong axis (e.g. axis=x beside an axis=y
  heart) does not count.
- **Recipe: NO.** Creaking heart crafting is
  `pale_oak_log / resin_block / pale_oak_log` vertical column,
  ingredient **plain log only** (dump-verified shape);
  stripped log does not substitute. Do not wire a
  `PALE_OAK_LOGS` any-of group into that recipe when the heart
  wave lands — the any-of group is for planks only.
- **Generation: moot.** Natural hearts replace a trunk log
  completely covered by other pale logs; stripped forms never
  generate, so stripped never participates. Chance conflict
  (20% attempt vs 10% of trees) stays `[verify]`
  (`pale_oak_log.md` §1.4).
- **Resin clumps:** grow on "nearby pale oak logs" when a linked
  creaking is hit; whether stripped variants accept clumps is
  still `[verify]` — possibly a different answer from
  activation, same predicate, variant filter if needed.

Predicate design is already satisfied by the landed descriptor:
`log_family(id) -> Option<(species, form, axis)>`
(`builtin.rs:152`) accepts all 12 pale states with correct axis
and rejects planks/sapling/leaves — the two prefix-matching
failure modes (`starts_with("zc:pale_oak")` false-positives
planks/sapling, misses `zc:stripped_pale_oak_*`). The heart wave
consumes species+axis from it; no pale-specific API needed. No
heart/resin/creaking code exists yet (`grep creaking|resin
crates/` empty; BLOCK-LIST line 218 unstudied).

### 1.4 Recipes consuming it (dump-verified)

Exact dump recipes with item 155 as ingredient:

| Recipe | Shape | Result |
|---|---|---|
| Stripped pale oak wood | 4× stripped_pale_oak_log in 2×2 | **3× stripped_pale_oak_wood** |
| Pale oak hanging sign | 2× iron_chain top corners + 6× stripped_pale_oak_log (two full rows) | **6× pale_oak_hanging_sign** |
| Pale oak shelf | 6× stripped_pale_oak_log (top + bottom rows, middle empty) | **6× pale_oak_shelf** |
| Campfire | sticks + coal/charcoal + 3× log slot | 1× campfire |
| Soul campfire | sticks + soul material + 3× log slot | 1× soul_campfire |
| Smoker | 4× log around furnace | 1× smoker |

Plus tag/semantic recipes the dump flattens:

- **1× stripped_pale_oak_log → 4× pale_oak_planks**, shapeless,
  species-exact. Dump lists only `pale_oak_log → pale_oak_planks`
  (the `#pale_oak_logs` variants are not expanded — same
  flattening as oak/birch/spruce). Wiki semantics: any of the
  four pale forms yields pale planks, never oak planks.
- Furnace: fuel 300 ticks; smelting → 1 charcoal (shared furnace
  gap, data note only).

Exactness split (same as stripped birch): planks accepts **any
single** pale form (summed `any_of` group correct), but stripped
wood requires **4 of this exact form** — 2 pale_oak_log + 2
stripped must be refused, and 4 plain logs make pale_oak_wood,
not stripped wood. Hanging sign and shelf are species-**and**
form-exact: plain pale log or stripped oak log does not
substitute. Campfire/smoker accept it via generic `#logs`.

## 2. ZaCraftntion today

**Absent entirely** — no state, item, tile, or recipe (registry
221, tiles 85/256 at `3343b38`). What changed since
`pale_oak_log.md` (written at registry 205): the **species
descriptor landed** (wave 11, spruce family). Pale row exists as
sentinel proof case: `states: [[0,0,0],[0,0,0],[184,183,185],
[0,0,0]]`, `map_inner: 14, map_bark: 11` (`builtin.rs:130`), and
const helpers `log_family` / `log_family_state` / `is_log` /
`stripped_form` / `log_map_color` are generic. Consequences:

- Sim clicked-face axis, viewer axe-strip (`stripped_form`),
  leaves anchor (`is_log` — pale wood anchors leaves now, live
  bug fixed), and meshing `LOG_TILES` are all species-generic;
  this block needs **zero new match arms** in those consumers.
  `stripped_form(pale_oak_log)` starts working the day both
  forms are allocated; stripped form is terminal by construction
  (odd form → `None`).
- Meshing pale `LOG_TILES` row is currently
  `[PALE_OAK_WOOD ×4]` (tile 66 bark everywhere,
  `tiles.rs:179`) — correct only while wood is the sole form.
  Family completion must set it to
  `[end, bark(66), stripped_end, stripped_side]`; leaving it
  would render stripped log with bark texture on every face.
- Props remain the exception (§1.2): hand key arm for
  `pale_oak_wood` only, map rule axis-based, drop fixed to
  `zc:pale_oak_wood`. This is now the **only** hand-cloned
  touchpoint left for pale, and the map-11-lying-stripped trap
  lives there.
- Items: `pale_oak_wood` fuel-300 item exists; no
  `PALE_OAK_LOGS` recipe group (oak `LOGS` group feeds oak
  planks — adding pale keys there crafts oak planks, the
  standing species trap). Pale planks (179) and sapling (198/202)
  exist stranded; sapling correctly never grows alone
  (mega-only), growth placer oak-only, no pale_oak_leaves.
- Faithful `stripped_pale_oak_log.png` +
  `stripped_pale_oak_log_top.png` verified present unbundled in
  f32 clone (f64 same set per `pale_oak_log.md` §2); bark tile
  66 already bundled both packs. No tint.
- No creaking heart / creaking / resin / hanging sign / shelf /
  campfire / smoker / furnace / fire engine — §1.3/§1.4
  consumers are future waves; data recorded here so they don't
  re-derive exactness.

## 3. Gap table

| # | Gap | MC | Ours | Severity |
|---|---|---|---|---|
| 1 | 3 axis states + item + 2 tiles | §1.1 | absent; descriptor sentinel cells `[0,0,0]` for form 1 | **High** (with family) |
| 2 | Source block `pale_oak_log` | axe-strip source | also absent — stripped alone has no survival source | **High**; land family together |
| 3 | Map 14 all axes | §1.2 | descriptor `log_map_color` correct; props hand arm would give 11 lying if cloned | Medium (clone trap, §1.2) |
| 4 | Props arm coverage | blast 2, 5/5, drop own form | arm matches `pale_oak_wood` only; no arm → defaults | Medium |
| 5 | Meshing tiles | stripped side + end | `LOG_TILES` pale row bark×4 placeholder | Medium |
| 6 | 1 → 4 pale_oak_planks | species-exact any-form | no `PALE_OAK_LOGS` group; oak `LOGS` trap | **High** |
| 7 | 4 → 3 stripped_pale_oak_wood | exact form ×4 | missing for all species; stripped wood also absent | Medium |
| 8 | Heart activation counts stripped | §1.3 yes, same axis | predicate ready via `log_family`; heart block absent | Low here, heart wave |
| 9 | Heart recipe plain-log-only | §1.3 no substitution | no heart/resin rows; record exactness | Low, recorded |
| 10 | Hanging sign / shelf / campfire / smoker | §1.4 exact | blocks absent | Low (deferred rows) |
| 11 | Fuel 300 / charcoal / fire 5/5 | §1.1 | fuel pattern exists; no furnace/fire | Low (shared) |
| 12 | Leaf anchor, strip, placement axis | generic | **done** via descriptor (wave 11) | — |

## 4. Parity plan

Land **with the pale family-completion wave, not alone**
(`pale_oak_log.md` §4.2–4.3): stripped log without plain log has
no source, without stripped wood its ×4 recipe dangles and pale
wood stays unstrippable. Isolated allocation would be 3 states /
1 item / 2 tiles; family completion is 9 / 3 / 3 (parent
allocates, no ids claimed here). BLOCK-LIST: pale_oak_log 77 →
**stripped_pale_oak_log 88** → stripped_pale_oak_wood 107.

1. Registry: fill descriptor form-1 cells with the 3 new state
   ids (axis x/y/z order in table), defs
   `opaque_cube("zc:stripped_pale_oak_log[/axis_x|/axis_z]",
   2.0, Axe)`, axis=y bare key (slash convention, matching pale
   wood). Same for forms 0 and 3 in the family wave.
2. Props: replace/widen the pale hand arm per §1.2 — enumerate
   four family prefixes, stripped forms map 14 all axes, plain
   forms 14/11 by axis, blast 2, Wood, 5/5, drop = own bare form
   key. Preferred: derive from `log_family` + `log_map_color`
   so the next species doesn't re-clone; if arm stays key-based,
   the map-14-all-axes test below is mandatory.
3. Items/recipes: `fuel_block("zc:stripped_pale_oak_log",
   axis_y_state, 300)`; `PALE_OAK_LOGS` any-of group (4 forms)
   → 4 pale_oak_planks; exact `("zc:stripped_pale_oak_log", 4)`
   → 3 stripped_pale_oak_wood. `craft_first` planks-vs-wood
   priority is the inherited spruce collision — recommend
   planks-first + documented debt. Hanging-sign/shelf/campfire/
   smoker/heart recipes wait for their blocks; exactness
   recorded in §1.3–1.4.
4. Meshing/packs: bundle stripped side + end tiles into
   faithful-32x/64x (pack.toml + License v4 hygiene), set
   `LOG_TILES` pale row `[end, 66, stripped_end, stripped_side]`
   (end tile arrives with plain log in same wave). UI creative
   exclusion for axis x/z variants, one item shown.
5. No sim/viewer/leaves code: placement axis, axe-strip
   (log→this, this→terminal), leaf anchor all generic already.

Tests (exact, when implemented):

- Map colour == **14 for axis x, y, z** (anti-clone test);
  plain log y=14 / x,z=11 regression; stripped wood all 14.
- Rows: hardness 2, blast 2, ignite/burn (5,5), axe,
  requires_correct_tool false, drop own item from every axis.
- Strip: axe on axis=z pale log → stripped axis=z, durability
  −1; axe on stripped → no-op; axe on pale wood → stripped
  wood same axis (family wave).
- Placement 6 faces → y/y/z/z/x/x; meshing end tile only on
  ±axis faces, stripped side elsewhere; wood bark regression.
- Recipes: 1 stripped → 4 **pale** planks (not oak); 4 stripped
  → 3 stripped wood; 2 log + 2 stripped refused; 4 plain logs
  → pale wood not stripped wood.
- Heart predicate (unit, before heart exists): `log_family`
  accepts stripped pale states with correct axis, rejects
  planks/sapling/leaves and oak/spruce states; species+axis
  check distinguishes axis=x stripped from axis=y heart need.
- Leaves anchor: oak leaves beside stripped pale log distance 1.
- Save round-trip axis=x; both packs resolve stripped tiles,
  not `missing`.

## 5. Blockers and open questions

- **B1 (family sequencing):** this block is meaningless alone —
  source (pale_oak_log) and ×4 target (stripped_pale_oak_wood)
  are both absent. Descriptor blocker from `pale_oak_log.md`
  B1 is **resolved** (wave 11); remaining decision is allocating
  all 9 completion states together despite BLOCK-LIST
  interleaving (77/88/107). Recommend yes.
- **B2 (props not descriptor-driven):** last hand-cloned
  touchpoint; map/drop traps in §1.2. Fix in family wave or
  accept arm + mandatory tests. Spruce props arm has the same
  shape — a descriptor-driven props pass pays for both.
- **B3 (survival loop):** pale_oak_leaves + 2×2 growth placer +
  pale garden worldgen absent; family ships crafting/creative
  -first. `--` scope inherited from `pale_oak_log.md` §6 Q3.
- **B4 (heart/resin):** activation predicate ready; heart
  states/ticking, creaking mob, resin (target variants
  `[verify]`, §1.3), generation chance `[verify]` are their
  own waves. Do not fake activation with enclosure checks —
  alignment is the rule, stripped counts.
- Shared deferrals: fire, furnace/charcoal, UV rotation on
  lying grain, strip in viewer, recipe chooser.
- Q1: Allocate 9-state family completion in one wave
  (recommended) or strict BLOCK-LIST order?
- Q2: Descriptor-driven props now (kills §1.2 trap class for
  pale + spruce) or widened key arm + tests?
- Q3: Accept Wiki-verified map 14 (two lists) for `--`, or
  require Mojang data-generator confirmation? (Inherited
  `pale_oak_log.md` §6 Q5; same pass would settle every
  species' pair.)

## Uncertainty flags

- Map 14 all axes: Wiki-verified two ways via `pale_oak_log.md`
  §1.2 (Log pair list + Stripped Log list, poplar column
  alignment); no Mojang-dump source exists for map colours.
  Live Wiki includes post-26.1 poplar — recheck column order if
  re-deriving.
- Heart activation accepting all four same-axis variants
  (stripped included): Wiki-stated, consistent across sources
  (`pale_oak_log.md` §1.4). Recipe plain-log-only:
  dump-verified. Resin target variants and generation chance:
  `[verify]`, not re-derived here.
- Flammability 5/5, fuel 300, charcoal, sound/instrument, tags:
  Wiki-generic log rules, not pale-specifically dump-verified.
  Low risk, flagged per convention.
- Planks from stripped form: Wiki semantics; dump lists only
  plain log → planks (tag flattening, §1.4).

## Size estimate

**S** inside the family-completion wave: 3 states + 1 item +
2 tiles + props-arm fix + recipe group membership, zero
behaviour code (descriptor consumers already generic). Family
completion total 9/3/3 + `LOG_TILES` row; heart/resin/garden/
leaves separate waves.
