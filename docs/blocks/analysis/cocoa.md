# cocoa — deep analysis and exact-parity plan

Status: studied; absent entirely (no states, item, tiles, or behaviour
in tree; `grep -ri cocoa crates/` is empty, BLOCK-LIST row unmarked).
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki "Cocoa
Beans" semantics (cross-checked 2026-12-26), Faithful sparse clones
f32/f64, `jungle_log.md` §1.4 (the support-side pin), and the current
ZaCraftntion code cited inline.

## 0. Verdict in one paragraph

`cocoa` is a side-attached crop, not a cube and not a ground plant:
12 states (`age` 0–2 × `facing` N/S/E/W), hardness 0.2 / blast 3.0,
axe-fastest with no harvest gate, filterLight 0, planted by using a
cocoa bean on the vertical side of any jungle log/wood form
(including stripped), growing one stage per successful random tick
at 20% with no light requirement, bone-mealable +1 stage, dropping
1 bean at age 0–1 and 3 beans at age 2 (Fortune and Silk Touch do
not change this in Java). None of it exists here: no pod, no cocoa
bean item, no cookie/brown-dye consumers, no jungle biome or
worldgen pods, and the two seams it needs — clicked-face attachment
placement and a support-pop that pays age-dependent loot — are only
half-built (placement knows `hit.face` for log axis; plant pop is
below-support-only and pays almost nothing). Allocation: **12
states, 1 item (`zc:cocoa_beans`), 3 tiles** (`cocoa_stage0/1/2`,
all verified in f32+f64). The jungle support side is ready: all
four forms × three axes already exist as states 233–244 behind the
`WOOD_SPECIES` descriptor.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:cocoa` block; item form is cocoa beans (`minecraft:cocoa_beans`), stack 64 | data (block 396 in 26.1; 395 in 1.21.11) + Wiki |
| Block states | 12: `age` 0–2 × `facing` north/south/west/east (default age 0, facing north) | data (states 9481–9492 in 26.1) |
| Hardness / blast | 0.2 / 3.0 — blast is 15× hardness, do not clone a plant row | data + Wiki |
| Tool | axe fastest, **no harvest gate** — any tool/hand drops beans | data (`plant;mineable/axe`, no `harvestTools`) + Wiki |
| Light | emission 0, filterLight 0 (fully light-transparent) | data |
| Collision | none — entities pass through the pod [verify outline vs collision split] | Wiki [verify] |
| Shape | small pod box hugging the support face, growing with age; exact per-age extents [verify against Mojang model, do not guess] | Wiki [verify] |
| Map colour | [verify exact id vs generator] | [verify] |
| Sound | wood-family [verify exact type] | [verify] |
| Flammable | [verify ignite/burn odds; do not assume plant defaults] | [verify] |
| Piston | destroyed and drops beans (push reaction destroy, loot-paying — opposite of chorus flower) | Wiki |
| Water | flowing water breaks it and drops beans | Wiki |
| Note instrument | harp default [verify] | [verify] |

`facing` semantics are the classic trap: it points **from the pod
toward the supporting log** (equivalently, the direction the player
faces when placing). Clicking the east face of a log puts the pod in
the cell east of the log with `facing=west`, and the pod model
bulges east, away from the log. Encoding `facing` as the clicked
face direction instead inverts every pod and breaks the support
predicate; pin the convention in the descriptor and test it.

### 1.2 Placement and support

- Planted by using cocoa beans on a **vertical side face** of
  jungle log, stripped jungle log, jungle wood, or stripped jungle
  wood — all four forms, any axis (a horizontal log's side still
  works). Top/bottom faces refuse. No other species, no jungle
  planks, no leaves.
- This resolves the `[verify]` left in `jungle_log.md` §1.4:
  stripped forms **do** support cocoa, so axe-stripping a trunk
  does **not** pop its pods. The support predicate is "species ==
  jungle, any form, any axis" — exactly what the `WOOD_SPECIES`
  descriptor can answer; never a key-prefix match.
- The log need not be part of a tree, in a jungle, or lit: isolated
  log pillars anywhere farm cocoa. Light level is irrelevant to
  planting, survival, and growth (negative pinned vs wheat).
- Survival rule: the cell behind the pod (in the `facing`
  direction) must be a jungle log/wood form. If that support is
  removed or converted to a non-jungle block, the pod pops and
  drops its age-dependent beans. Conversion jungle→jungle (strip)
  keeps it alive.
- One pod per cell; four pods can ring one log. Pods do not block
  placement of each other and have no collision.

### 1.3 Growth

- Random tick: if age < 2, **20% chance** to advance one stage.
  At default random-tick speed that averages ≈5 min 41 s per stage,
  ≈11.5 min seed-to-harvest. No light, biome, hydration, or
  neighbour condition — the simplest crop growth rule in the game,
  and the acceptance statistic: a seeded simulation must average
  5 random ticks per stage, not wheat's light-gated formula.
- Bone meal advances exactly one stage per use (two uses from
  seed to mature); on age 2 it is refused/no-op [verify whether
  the item is consumed]. Dispenser-applied bone meal also works
  [verify] once dispensers exist.
- Growth changes only `age`; `facing` and support are untouched.
  Age 2 is terminal — no decay, no over-ripening, no spreading.

### 1.4 Drops and harvest

| Age | Direct break (any tool) | Support pop / piston / water |
|---|---|---|
| 0 | 1 cocoa bean | 1 cocoa bean |
| 1 | 1 cocoa bean | 1 cocoa bean |
| 2 | 3 cocoa beans | 3 cocoa beans |

- Fortune does **not** increase Java drops (Bedrock age-2 pays
  3–4; do not clone). Silk Touch does not preserve the pod.
- Explosion drops beans subject to explosion drop decay [verify].
- Harvest loop is the identity: plant 1, harvest 3, net +2 — the
  renewable source for brown dye and cookies. Breaking early is
  exactly break-even, never a loss.

### 1.5 Generation and consumers

- Worldgen: pods generate on the trunks of naturally generated
  jungle and mega-jungle trees in jungle biomes (mature pods on
  trunk sides; exact age distribution/count per tree [verify]).
  Sapling-grown jungle trees bear **no** cocoa — cocoa is worldgen
  decoration plus player farming, never tree-growth output. Do not
  attach pod placement to `zc-behavior` sapling growth.
- Consumers, all currently absent: brown dye (1 bean → 1 dye),
  cookies (2 wheat + 1 bean → 8 cookies; wheat exists), composting
  beans [verify chance, likely 65%], parrot poisoning on feeding
  [verify], wandering-trader bean trade [verify]. The bean is also
  the planting item, so item and block land together or not at all.

## 2. Current ZaCraftntion behaviour

- **Absent entirely.** No cocoa states, no `zc:cocoa_beans` item,
  no tiles in either Faithful pack directory, no behaviour arm.
  BLOCK-LIST line 415 is unmarked.
- **Support side is ready.** Jungle log/wood/stripped forms occupy
  states 233–244 (all axes), and `WOOD_SPECIES` +
  `log_family(state)` in `crates/zc-registry/src/builtin.rs`
  already answer species/form/axis — the support predicate is a
  descriptor query, not new data. Axe stripping preserves species,
  so the strip-keeps-pods rule falls out if the predicate is
  form-agnostic.
- **Placement is half-ready.** `try_place` in
  `crates/zc-sim/src/interaction.rs` already reads `hit.face` (log
  axis orientation uses it) and computes the target cell as
  `hit.block_pos + hit.face`, which is exactly the pod cell. What
  is missing: a clicked-face attachment gate (vertical faces only,
  support must be jungle family), deriving `facing` as the
  opposite of the clicked face, and refusing top/bottom clicks.
  Existing support gates (sapling/ground-plant/wheat) all check
  the cell **below**; cocoa is the first horizontal-support
  placement and must not be shoehorned into that shape.
- **Random-tick dispatch exists.** `zc-behavior` already routes
  random ticks with caller-seeded RNG (`random_tick_wheat` is the
  template), so the 20% advance is one small arm. Wheat's
  light ≥ 9 gate and simplified roll must **not** be copied.
- **Support pop is the weak seam.** `step_ground_plant` pops
  plants whose below-support vanished, but it is below-only,
  scheduled (delay-1 neighbour update, not immediate), and its
  loot channel pays almost nothing (dead bush → stick is the only
  arm). Cocoa needs: horizontal support check keyed on `facing`,
  pop on support removal/conversion, and age-dependent bean drops
  (1/1/3) through the same loot-roll intent channel other
  pop-loot blocks wait on. Delay-1 pop is observable-wrong (pod
  floats a tick after its log breaks) — shared immediate-update
  seam, recorded not solved here.
- **Meshing would fake it today.** `BlockShape` has
  Empty/FullCube/Slab/NonFull/Cross; a pod landed as `NonFull`
  gets the torch/lantern inset-box treatment with the stage tile
  stretched over the box — the exact "small things look like full
  blocks" defect Marwan flagged for lever/candle. Correct
  rendering needs the multi-box/custom-model wave: per-age pod box
  offset toward the support face, rotated by `facing`, with
  cropped UVs; collision/raycast extents must match in both
  duplicated tables (meshing + physics) or targeting breaks.
- **Bone meal is inert.** `zc:bone_meal` item exists
  (`crates/zc-items`) but there is no use-on-block seam, so
  bone-mealing a pod cannot be expressed; same seam as axe strip
  (still viewer-side, Creative-broken), hoe till, and sign edit.
- **No survival source.** Terrain has no jungle biome, no jungle
  trees in worldgen (oak only), and no wandering trader, so even
  a landed pod is creative-only until jungle generation or a
  trader route exists. Do not fake overworld scatter on oak.

## 3. Gap table

| # | Gap | Severity | Blocked on |
|---|---|---|---|
| 1 | No states/item/tiles (12/1/3 allocation) | identity | — landable now |
| 2 | No clicked-face attachment placement (vertical face, jungle support, facing = toward log) | identity | placement gate in `zc-sim` |
| 3 | No random-tick growth (20%/stage, no light gate) | identity | — dispatch exists |
| 4 | No age-dependent loot (1/1/3) on break/pop/piston/water | identity | loot-roll intent channel |
| 5 | Support pop below-only + delay-1; horizontal support unexpressed | identity | immediate-update seam (shared) |
| 6 | Pod model would be stretched inset box; per-age extents unverified | visual identity | multi-box model wave |
| 7 | Bone meal +1 stage unexpressible | major | use-on-block seam (shared) |
| 8 | No brown dye / cookie / compost consumers | major | dye + food items |
| 9 | No jungle biome/worldgen pods; sapling trees correctly bear none | survival source | terrain biomes + jungle trees |
| 10 | Map colour / sound / flammability / instrument unverified | data | generator data check |

## 4. Dependency-ordered plan

1. **XS data pass** (`zc-registry`, `zc-items`, packs): allocate
   12 states (age-major or facing-major — pick one, document the
   index math like wheat/leaves), `zc:cocoa_beans` item stack 64,
   copy `cocoa_stage0/1/2` tiles into both Faithful packs,
   hardness 0.2 / blast 3.0 / axe / no gate / filterLight 0 /
   push-destroy props, pin tests (blast ≠ plant-clone, facing
   convention, support predicate over all 12 jungle states and
   negatives: oak log, jungle planks, jungle leaves).
2. **Placement gate** (`zc-sim`): bean item places age-0 pod only
   on vertical faces of jungle-family support, `facing` toward
   the log; refuse top/bottom and non-jungle faces without
   consuming the item. Acceptance: four pods ring one log;
   stripping the log keeps all four.
3. **Growth arm** (`zc-behavior`): random tick, age < 2, 20%
   advance, no light check; seeded acceptance test averaging
   5 ticks/stage and proving darkness does not stall growth.
4. **Loot + pop** (`zc-items` loot, `zc-behavior`): break pays
   1/1/3 by age; support removal/conversion, piston push, and
   flowing water pop with the same table. Horizontal support
   check joins the plant-pop step; immediate timing rides the
   shared immediate-update seam when it lands — until then label
   delay-1 as a known deviation, not parity.
5. **Model** (meshing + physics extents): per-age pod boxes
   against the support face, rotated by facing, cropped UVs,
   no collision, raycast matches outline. Verify extents against
   the Mojang model before coding numbers.
6. **Consumers**: brown dye recipe, cookie recipe (wheat already
   in tree), compost chance once the composter field exists.
7. **Bone meal** with the use-on-block seam: +1 stage, refused
   at age 2; dispenser route when dispensers land.
8. **Generation** with jungle biome + jungle/mega-jungle trees:
   worldgen pods on natural trunks only, never sapling-grown.

## 5. Owner questions

- `--` criteria: recommended after placement + growth + loot/pop
  + correct pod model land; held for bone meal, consumers, and
  jungle generation only if Marwan wants survival-source parity
  included — same open call as other creative-only rows.
- Land the row + farming loop before the multi-box model wave
  (pod looks like a stretched inset box meanwhile), or hold cocoa
  as a proving case for that wave alongside candle/lever?
- Immediate-pop timing: accept delay-1 pop as a labelled interim
  deviation, or bundle cocoa into the immediate-update seam wave?
