# acacia_sapling — deep analysis and exact-parity plan

Status: studied, not implemented. Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 `blocks.json` / `items.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki "Sapling" /
"Acacia" / "Tree definition" / "Bone Meal" (crawled 2026-12-25), a
PaperMC issue quoting the vanilla acacia configured-feature JSON
(secondary evidence for tree parameters), a decompiled-source snippet of
`ForkingTrunkPlacer` / `AcaciaFoliagePlacer` (secondary, flagged where
used), sibling analyses `oak_sapling.md` / `oak_leaves.md` for the shared
plant systems, and the current ZaCraftntion code cited inline. Figures
not in the dump and not confirmed against Mojang-primary data are flagged
`[verify]`. No ids are claimed; allocation needs are stated for the
parent ledger to serialise.

## 0. Verdict in one paragraph

Nothing exists yet: no acacia sapling block, item, tile, or growth logic,
and — unlike oak — not even the renewable loop around it (no acacia log
family, no acacia leaves to drop it, no savanna to find it in; only
acacia planks exist, in the parent's uncommitted wave-5 tree). The block
itself is tiny — 2 states (`stage` 0/1), hardness 0, no collision,
opacity 0, cross model — and it rides the same three shared systems as
every sapling (cross/plant geometry, support predicate + pop drops,
runtime tree generation; see `oak_sapling.md` §4). What makes acacia
the forcing case is the tree: a **leaning, forking trunk** with a flat
umbrella canopy, which neither the terrain oak placer nor a straight-
trunk parameterisation can produce, and whose leaves need species-
general decay support (today's leaves code is oak-only and would let an
acacia canopy rot off its own trunk). Allocation for the sapling row
itself: **2 state ids, 1 tile id, 1 item id** (new block item, stack 64,
fuel 100 ticks). Prerequisites outside the row: acacia log family
(12 states), acacia leaves (28 states), their tiles — which together
exceed the atlas headroom (62/64 in the parent tree), so atlas growth
gates family completion even though the sapling tile alone fits.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:acacia_sapling`, block + item, stack 64 | data (block id 29, item id 53) |
| Hardness | 0.0 (0.05 s break, any tool/hand) | data + Wiki |
| Blast resistance | 0.0 | data (`resistance`) |
| Luminous / light filtering | emission 0, `filterLight = 0` (fully transparent to light) | data |
| Collision | **none** — empty collision shape; entities walk through; a tree growing while the player stands in the cell can push/suffocate them | data `boundingBox: empty` + Wiki |
| Outline/targeting shape | centred box, commonly cited 12/16 wide × 12/16 tall `[verify: exact box not in dump]` | Wiki/model |
| Render model | **cross**: two diagonal quads (X from above), cutout alpha, same texture both stages, no tint (texture pre-coloured) `[verify tint against Faithful tile at bundle time]` | Wiki/model |
| Waterloggable | **no** — no `waterlogged` state; water/lava flowing into the cell breaks it (drops item) | data states (only `stage`) |
| Replaceable | no — placing a block into its cell is refused; it must be broken `[verify]` | Wiki |
| Push reaction | DESTROY (piston pushing it, or pushing a block into its cell, pops it and drops the item; not sticky-pulled) | Wiki |
| Flammable | plant-class odds, commonly cited ignite 60 / burn 100 `[verify — sources conflict on whether saplings catch at all; settle from Mojang fire data]` | Wiki Fire table |
| Map color | 7 PLANT (all saplings except cherry 20, pale oak 6) | Wiki infobox |
| Sound group | grass `[verify]` | Wiki |
| Note-block instrument | default (harp) | Wiki |
| Compost | 30% chance to raise compost level by 1 (≈2.74 saplings per bone meal on average) | Wiki |
| Fuel | **100 ticks** (smelts 0.5 items) | Wiki furnace fuel list |
| Renewable | yes (acacia leaves 5% base, §1.5) | Wiki |

### 1.2 Block states — 2

`stage` ∈ {0, 1} (data: state ids 37–38, default 37 = stage 0). Stage is
pure growth progress: no visual or property difference. A placed sapling
is stage 0. Each successful growth advance flips 0→1; the next advance
attempts to grow the tree (§1.4). Bone meal and random ticks drive the
same advance function. Single sapling only: acacia is a 1×1 tree — a 2×2
arrangement grows nothing as a combined tree (unlike dark oak/jungle/
spruce mega variants).

### 1.3 Support: placement and survival

A sapling survives only on a valid support block directly below. The
support set is the dirt-family tag plus farmland and moss; commonly
documented members: grass block, dirt, coarse dirt, rooted dirt,
podzol, mycelium, farmland (any moisture), moss block, mud, muddy
mangrove roots `[verify: exact tag membership per version — pale moss
in newer versions, mud/root membership, and grass/mycelium listing all
need Mojang tag data; the dump has no tags]`. Dirt paths are explicitly
**not** support. Sand, gravel, stone, planks, leaves, snow are not
valid even though several are full cubes — a whitelist, not a solidity
test.

- Placement: only if the cell below the placement cell is valid support
  (side-click works when the below-cell qualifies; ceiling-click never).
- Support removed/changed/piston-moved: on neighbour update the sapling
  **pops off and drops itself as an item** — no falling entity, no
  silent vanish. Same outcome when water or lava flows into its cell,
  and when a piston pushes it or moves a block into its cell.
- It is not a support itself: nothing needing a sturdy top face rests
  on a sapling; a sapling cannot sit on a sapling.
- Wiki nuance: a sapling somehow present on a non-support block
  (commands, piston/support replacement) can still grow in JE
  `[verify exact conditions]` — a parity edge case, not a placement
  rule; do not implement placement on stone because of it.
- Underwater placement on dirt `[verify]` (placement into a water cell
  over valid support vs immediate fluid pop).

### 1.4 Growth

Random tick (JE `SaplingBlock.randomTick`, `randomTickSpeed = 3`):

```
if rawBrightness(pos.above) >= 9 and random.nextInt(7) == 0:
    advance()
advance():
    if stage == 0: stage = 1
    else: tryGrowTree()   # on failure, stays stage 1 [verify]
```

- Light gate is the **raw brightness of the cell above the sapling**,
  sky-darkening included (open-sky saplings do not advance at midnight;
  block light ≥ 9 above works underground). The 1/7 gate is per random
  tick that passes the light check `[verify against Mojang-primary;
  Wiki/community mechanics]`.
- Cadence: a given block is random-ticked on average once per
  4096/(3·20) ≈ 68 s, so one advance ≈ 7 ticks ≈ 8 min expected in full
  daylight, planting→tree (two advances) ≈ **16 min expected**, wide
  geometric variance. Night/light shortfalls stretch this.
- Bone meal: use-on-block, **45%** chance per application to call the
  same `advance()`; failure still consumes the bone meal. Bone meal
  **bypasses the light gate** but not space/support requirements, so an
  obstructed stage-1 sapling can waste bone meal. Expected ≈ 2/0.45 ≈
  4.4 bone meal per tree from stage 0 when unobstructed. Green
  particles on use (cosmetic). Dispenser application is later scope.
- On successful growth the support block under the trunk converts to
  dirt (grass → dirt; `[verify which supports convert — farmland,
  podzol, mycelium, moss, mud]`).
- No bee-nest decorator for acacia (oak/birch only) — do not add
  flower/bee logic here. No decorators in the quoted feature config.

#### 1.4.1 The acacia tree (leaning/forking trunk, flat canopy)

Configured feature (PaperMC-quoted vanilla JSON, secondary evidence —
`[verify against current Mojang data report; values may have shifted
by 26.1/26.3]`):

- Trunk placer `forking_trunk_placer`, `base_height = 5`,
  `height_rand_a = 2`, `height_rand_b = 2` → proposed trunk height
  **5–9** (base + U[0,2] + U[0,2], mode 7). Placed log count and
  vertical extent differ from proposed height because the trunk leans
  and forks (below), and clearance can clip/reject (§1.4.2).
- Foliage placer `acacia_foliage_placer`, `radius = 2`, `offset = 0`,
  declared foliage height 0: three explicit leaf rows at two heights
  forming a flat plate, with a cross-shaped skip cut through the top
  row (decompiled snippet: rows at attachment−1 radius
  `2 + radiusOffset`, attachment radius 1, attachment radius
  `1 + radiusOffset`; skip rule `y == 0 ? (|dx|>1 or |dz|>1) and
  dx≠0 and dz≠0 : |dx|==|dz|==radius`). The interaction between the
  configured radius 2 and the per-branch `radiusOffset` (main branch
  attachment carries offset 1, second branch 0 in the snippet) decides
  whether the lower plate is 5×5 or 7×7 — **`[verify]` before coding;
  do not guess a voxel template.** Wiki describes the result as a flat
  umbrella canopy, usually 2 leaf layers, sometimes 3, tree ≈ 8 blocks
  tall overall.
- Forking trunk algorithm (decompiled snippet, secondary): pick a
  random horizontal direction; lean starts at step
  `height − U[0,3] − 1`; from there, 1–3 steps (`3 − U[0,2]`) each
  shift one block horizontally while rising one — the diagonal lean.
  Foliage attachment at the top of the main trunk. Then, if a second
  random direction differs from the first, a second branch starts
  1–2 steps below the lean start and runs 1–3 diagonal steps in that
  direction, with its own foliage attachment. Result: 1–2 canopies,
  overhang 1–3 blocks (Wiki tree definition). Branch/trunk logs are
  placed from the trunk provider as `acacia_log[axis=y]`; the snippet
  shows no axis rotation for diagonal segments `[verify — modern JE
  may orient branch logs by direction]`.
- Three visible forms (Wiki): diagonal trunk with single canopy; fork
  near the middle with a canopy at each branch end; straight trunk
  through a small lower canopy to a higher second canopy.
- Leaves are `persistent=false`, distance derived from nearest
  log/wood; generated distance must settle ≤ 6 or the canopy decays
  off its own tree (see §2, oak-only decay support).
- Natural generation: savanna, savanna plateau, windswept savanna
  only. A planted sapling grows in any biome where support/light/space
  allow. Seed-for-seed parity is deferred by owner decision
  («لسه بعدين»); target statistical/shape parity with deterministic
  ZaCraftntion seeding.

#### 1.4.2 Clearance / failure

- Wiki (Acacia): needs a **3×3 column of unobstructed space at least 6
  blocks above the sapling** (7 including the sapling cell), plus
  **5×5 unobstructed layers for the top 3 layers** of the final
  height. No horizontal clearance needed at the base — a sapling in a
  1-block-deep hole can grow. A second Wiki summary ("6 spaces above,
  5×5 column") is the loose version of the same profile.
- Feature data behind it: minimum size `two_layers_feature_size`,
  `limit = 1`, `lower_size = 0`, `upper_size = 2` — radius 0 for the
  lowest layer(s), radius 2 above, i.e. the clearance profile widens
  with height; it is **not** a full 5×5×6 box. Exact scan semantics
  `[verify]`: which blocks count as free/replaceable/through-able
  (air, leaves, plants, snow, vines — config says `ignore_vines:
  true`), clipped-height behaviour (no `min_clipped_height` in the
  quoted config, so a clipped tree should fail outright rather than
  grow short), and whether failure leaves stage at 1 for retry.
- Growth must not leave a partial tree on failure: JE decides
  abandonment before writing (build-height / clipped-height checks
  precede placement); after placement begins there is no rollback.
  Leaves fill replaceable cells only and never overwrite solids;
  trunk logs overwrite the sapling cell and replaceable/through cells
  `[verify exact overwrite set]`.

### 1.5 Breaking, drops, obtaining

- Breaking: hardness 0, instant with anything; drops **itself ×1**
  always, no tool requirement, Fortune/Silk irrelevant. Explosion:
  blast 0, drops itself subject to explosion drop-decay (1/power).
  Support-pop, fluid-break, piston-destroy all drop the item (§1.3).
  Burned: no drop (fire scope). Shears: nothing special.
- From acacia leaves (decay or broken without shears/Silk Touch):
  **5%** sapling; Fortune I 6.25% (1/16), II 8.333% (1/12), III 10%
  (1/10). Sticks 2% (count 1–2) independently. **No apple** (oak/dark
  oak only). The jungle 2.5% base rate does not apply to acacia.
- Natural/placed sources (JE): two acacia saplings generate in front of
  each savanna village library; savanna village house chest 1–2 at
  71.7% `[verify version]`; wandering trader sells 1 for 5 emeralds
  (6% offer chance, 8 stock). Bonus-chest listing is Bedrock-only —
  not a JE source.
- Potted acacia sapling is a separate block/item (flower-pot system),
  not a state of this block.

### 1.6 Interactions summary

- Flower pot: pottable (separate block). Composter 30%. Fuel 100 ticks.
- Redstone: not a conductor, no output; observer sees stage change and
  growth as state changes.
- Endermen cannot pick it up `[verify holdable set]`.
- Entities: no collision, no movement slowing; item drops/mobs pass
  through. Falling blocks landing on it: plant is destroyed with drop
  `[verify against falling-block occupant rules]`.
- Trampling (ravager) is Bedrock behaviour — excluded from JE target.

## 2. ZaCraftntion today

| Aspect | State in code |
|---|---|
| Registry | **No acacia sapling row.** Committed HEAD `b9f653f` has 174 states; parent wave-5 working tree 179 (five planks species incl. `acacia_planks`). No acacia log/wood/stripped/leaves rows either — planks are the only acacia block. |
| Item | **No acacia sapling item at all** (oak at least has a material row). `zc-items` constructors support what is needed: `fuel_block(key, state, 100)` gives a stack-64 block item with fuel — no schema change for the item itself. No bone meal, no composter, no furnace consumer for the fuel value. |
| Shape/render | `BlockShape` is Empty / FullCube / SlabBottom / SlabTop / NonFull (`zc-registry/src/lib.rs`); NonFull renders one inset axis-aligned box (`non_full_extents`, `zc-meshing/src/mesher.rs`), mirrored for physics targeting (`non_full_shape`, `zc-physics/src/shapes.rs`). **No cross/diagonal plant geometry anywhere**; Empty renders nothing. Sapling needs Cross quads + no collision + a targeting box distinct from collision — shared with all saplings/plants (`oak_sapling.md` Step 1). |
| Tile/atlas | Faithful `acacia_sapling.png` exists in both local refs (f32 32×32, f64 64×64), not bundled/mapped. Atlas capacity 64, committed 57 tiles, parent tree 62 — the sapling tile fits numerically, but acacia log end/side + stripped end/side + leaves (5 more tiles) do not. Atlas growth + tint-mask widening gates the family. |
| Random tick / light | **Wired**: viewer samples 3 positions/section/tick; `BehaviorEngine::random_tick(world, registry, pos, sky_darkening, next_bounded)` gates on `props.random_tick` and dispatches grass/oak-leaves arms (`zc-behavior/src/lib.rs:528+`). Grass already implements brightness-above (`grass.rs`: `max(block, sky − sky_darkening)`) — the sapling light gate is the same query with threshold 9. No sapling arm/module exists. |
| Support predicate | **Does not exist.** `BlockProps` has no support/tag field; sim placement (`zc-sim/src/interaction.rs` `try_place`) checks replaceable-target + player overlap only, no can-survive hook. Support blocks present today: dirt, grass_block (+snowy), coarse_dirt, podzol (+snowy). Farmland/mycelium/rooted_dirt/mud/moss/muddy roots absent (later waves) — predicate must be tag/schema-driven so they join by row, not by editing sapling code. |
| Pop drops | No generic channel: `BehaviorOutcome` carries edits/schedule/triggers/falling_spawns, no loot-drop outcome. Wire pops to air dropping nothing; viewer special-cases leaves-decay loot by inspecting edits. Sapling support-pop / fluid-break / piston-pop all need item drops — generalise the outcome once (`oak_sapling.md` Step 2), don't add a second special case. |
| Leaves decay support | **Oak-only**: `zc-behavior/src/leaves.rs` support/distance logic keys on `builtin::oak_log_family` and oak leaf helpers. Acacia leaves placed by a grown tree would find no valid log anchor and decay. Needs species-general `#prevents_nearby_leaf_decay` equivalent (any log/wood family) before/with acacia leaves. |
| Leaves loot | `resolve_loot` in `zc-items` hardcodes the `zc:oak_leaves` prefix and oak rolls (sapling 5%, sticks 2%, apple 0.5%). Acacia needs species loot data: sapling 5% (Fortune denominators later), sticks 2%, **no apple**. |
| Tree generation | Terrain-only straight oak: `zc-terrain/src/features.rs` 5×5 jittered grid, trunk 4–6, 4-layer blob canopy, leaves replace air only, grass-under-trunk → dirt. No species parameter, no lean/fork, no flat canopy, not callable from behavior (pure chunk-column function of seed/grid). No savanna biome (Ocean/Plains/Forest/Desert/RockyHills only), so no natural acacia source. |
| Bone meal / use | No bone meal item, no generic held-item use-on-block (axe-strip is a viewer intercept precedent). Bone meal = item + use action following that precedent or a real use system. |
| Creative inventory | Lists items, hides state variants for known families; stage-1 state must be hidden so exactly one acacia sapling entry appears. Save palette stores keys — two states need unique keys (base + encoded stage) until save v2 key+props. |

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = wrong in
specific systems, L = metadata/future systems.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Block + item existence | 2 states, placeable, stack 64 | neither exists | **H** |
| 2 | Renewable loop | acacia leaves drop sapling 5%; sapling grows log+leaves | no acacia log/leaves; planks uncraftable from any tree | **H** |
| 3 | Tree shape | leaning/forking trunk (5–9 proposed, 1–2 branches, overhang 1–3), flat radius-2 canopy | straight oak blob only, terrain-time only | **H** |
| 4 | Growth loop | random tick, light ≥9 above, 1/7, stage 0→1→tree (~16 min mean daylight) | dispatch+light infra exist, no sapling arm | **H** |
| 5 | Cross rendering | two diagonal cutout quads, no tint | box-only mesher; no Cross shape | **H** (shared) |
| 6 | Support whitelist | dirt-family + farmland + moss only; dirt path excluded | no predicate, no placement hook | **H** (shared) |
| 7 | Pop + drop | support loss / fluid inflow / piston → item drop | no loot-drop outcome; wire pops silently | **H** (shared) |
| 8 | Clearance | two-layer profile (r0 low, r2 high), 3×3×6 + 5×5 top; fail = no partial tree | no clearance scan anywhere | M |
| 9 | Bone meal | 45% advance, bypasses light not space, consumed on fail | no item/use system | M |
| 10 | Collision/targeting | no collision; ~12/16×12/16 outline `[verify]` | no row; NonFull fallback would collide/target wrong | M |
| 11 | Leaves decay anchor | any log/wood prevents decay | oak-log-family only — acacia canopy would rot | M |
| 12 | Leaves loot | sapling 5% / sticks 2% / no apple; Fortune table | oak-hardcoded loot incl. apple | M |
| 13 | Natural source | savanna trees, village library/chest, wandering trader | no savanna/village/trader | M (obtainability) |
| 14 | Fuel 100 / compost 30% / map 7 / flammability | metadata + furnace/composter consumers | item fuel field exists, no furnace; no compost field/system; props fields exist for map/flammability | L |
| 15 | Potted variant | separate block | no pots | L (future) |
| 16 | Random-tick/light infra | 3/section, raw brightness above | **already wired** ✓ (grass/leaves consume it) | — |

## 4. Parity plan

Dependency order. Steps 1–2 are shared plant systems (designed in
`oak_sapling.md` §4 — build once, all saplings consume); acacia-specific
work is the species descriptor, tree feature, and loot. Allocation for
this row (parent ledger serialises, **no ids claimed here**):
**2 state ids, 1 tile id, 1 item id**, 0 recipes, 0 entities.
Prerequisite allocations outside the row: acacia log family 12 states /
4 items / 4 tiles (log end+side, stripped end+side; wood reuses bark),
acacia leaves 28 states / 1 tile / 1 item (shears/silk scope), bone
meal 1 item if in-wave. Atlas growth must land before the family tiles
are bundled; the sapling tile alone fits in remaining headroom but
should not consume a slot without a ledger decision.

### Step 1 — Species/tree descriptor decision (shared, do first)

One const descriptor per species — sapling states/item/tile, log family,
leaves states/tile, loot table (sapling %, sticks %, apple flag),
support tag, tree feature config (trunk placer kind + heights, foliage
kind + radius/offset, clearance profile), map colour, fuel, compost —
instead of cloning oak helpers per species. Acacia is the forcing case:
different trunk placer, different foliage, no apple, and leaves that
must anchor on acacia logs. Generalise leaves decay support to "any
log/wood family" (`#prevents_nearby_leaf_decay` equivalent) in the same
step; oak behaviour must stay bit-identical (existing decay tests are
the regression net).

### Step 2 — Cross geometry + support/pop (shared plant systems)

Per `oak_sapling.md` Steps 1–2: `BlockShape::Cross` (diagonal
double-sided cutout quads, cell light, no AO, tint none for sapling),
`has_collision = false`, targeting box 12/16×12/16 `[verify]`, opacity
0, `face_occlusion = 0`, `spawn_surface = false`,
`sight_opaque = false`, `push = Destroy`, `replaceable = false`,
`random_tick = true`, hardness/blast 0, map colour 7, drop = self.
Support predicate as schema/tag data (dirt-family + farmland + moss;
present rows: dirt, grass/snowy, coarse dirt, podzol/snowy), placement
can-survive check in sim, neighbour-change pop, and a generic
loot-drop outcome in `BehaviorOutcome` consumed by the composition
root — migrated for wire/piston/fluid pops too. Fluid flow into the
cell and piston push/move-into-cell destroy with drop; piston moving
the support block also pops the sapling.

### Step 3 — Sapling row, item, tile, loot

Two registry rows (stage 0 base key, stage 1 encoded key following
existing state-key conventions), `fuel_block("zc:acacia_sapling",
stage0, 100)` item, Faithful tile bundled in both packs (32 default /
64 selectable, licence hygiene: only needed tile, credit already in
pack), creative list shows one entry (stage 1 hidden). Generalise
leaves loot by species descriptor; acacia leaves roll sapling 5% /
sticks 2% / no apple, decay uses the same table as mining; Fortune
denominators (1/16, 1/12, 1/10) land with enchantments. When the oak
sapling block lands, its existing material item converts to a block
item in place — append-only item ids never renumber.

### Step 4 — Growth behaviour (`zc-behavior`)

Sapling module (generic over species descriptor): random-tick arm —
brightness above ≥ 9 (reuse grass `brightness_above` semantics with
`sky_darkening`), caller-seeded `next_bounded(7) == 0` gate, advance
stage 0→1, next advance attempts tree placement via Step 5; failed
attempt leaves stage 1 `[verify]` and writes nothing. Successful
growth converts support under trunk to dirt `[verify set]`. Bone meal
item + use-on-block: 45% advance, bypasses light, not space/support,
consumed on failure/obstruction `[verify consumption edge cases]`;
dispenser later. All RNG through the caller-seeded stream for
replay/save determinism.

### Step 5 — Tree feature engine (shared by growth + worldgen)

Extract a runtime tree feature callable from `zc-behavior` (world pos +
RNG + descriptor → edits) and from `zc-terrain` worldgen — not
viewer-only code, not a second copy of the oak placer. Acacia
configuration: forking trunk (proposed height 5–9; random lean
direction, lean start `height − U[0,3] − 1`, 1–3 diagonal steps;
optional second branch in a different direction starting 1–2 steps
below lean start, 1–3 diagonal steps; attachments at branch tops),
acacia foliage (radius 2, offset 0, three rows / two heights, flat
plate, cross skip — exact row radii vs `radiusOffset` `[verify]`
first), two-layer clearance profile (`limit 1, lower 0, upper 2`)
scanned before any write, clipped = fail (no `min_clipped_height`),
replaceable/through set `[verify]`, branch log axis `[verify]`.
Leaves written non-persistent with distance assigned or settled by
maintenance; logs anchor decay (Step 1). Deterministic seeded RNG
stream, separate from terrain hash where appropriate; same seed +
sequence → same tree hash.

### Step 6 — Worldgen/source integration (obtainability)

Savanna biome + acacia placement density in terrain (statistical
parity; seed parity deferred), village library saplings / house chest
loot / wandering trader offer when those systems land. Not required
for sapling mechanics; required for survival obtainability — whether
`--` demands it is an owner call (§6).

### Step 7 — Fuel/compost/potted (consumers when they land)

Fuel 100 already on the item row; furnace consumer is shared scope.
Compost 30% when composter lands (needs a compost field or descriptor
entry). Potted acacia sapling as its own block analysis later.

### Tests (exact assertions)

- Registry: two states round-trip, unique save-safe keys, one creative
  entry, props row equals §1.1 (hardness/blast 0, opacity 0, push
  Destroy, map 7, random_tick, drop self).
- Placement/support: accepted on each present support (dirt, grass,
  snowy grass, coarse dirt, podzol); rejected on stone, planks, sand,
  leaves, air, dirt path (when it exists), farmland accepted (when it
  exists); support removal pops exactly one item; fluid inflow pops;
  piston push pops; piston moving support pops; placing into the
  sapling cell refused.
- Shape/light: no collision (entity passes through), targeting box
  exact, light unchanged through cell, cross quads emitted cutout,
  no tint, both stages identical mesh.
- Growth: light 8 above never advances over forced RNG; light 9 can;
  forced 1/7 gate (6 fails, 0 advances); stage 0→1→tree; obstructed
  attempt writes nothing and keeps stage `[per verified semantics]`;
  bone meal forced 45% boundary, bypasses light 0, blocked by
  obstruction, consumed on failure.
- Clearance: 3×3×6 column + 5×5 top layers pass; obstruction in each
  profile layer fails; base-hole case (walls at base layer) grows;
  replaceable occupants (leaves/grass/snow) per verified set.
- Tree shape: seeded sample set — proposed heights within 5–9, lean
  steps 1–3, branch count 1–2, overhang 1–3, canopy radius/layers per
  verified foliage rows, log axis per verified rule, all leaves
  distance ≤ 6 and non-persistent, grass-under-trunk → dirt, no
  partial tree on failure, identical hash for identical seed/RNG.
- Loot: acacia leaves forced-RNG sapling/stick boundaries, zero apples
  over sample, decay table = mining table; sapling break/pop/fluid/
  piston each drop exactly one self item.
- Determinism/save: stage persists through save/load; grown tree
  stable across replay.

## 5. Architecture blockers

### B1. Atlas capacity — family does not fit

64-tile atlas, u64 tint mask; parent tree at 62 tiles. Sapling tile
fits, acacia family (+5 tiles) does not, and every following species
family queues behind the same wall. Growth (e.g. 16×16 grid + widened
mask) is a prerequisite for family completion and should land before
wave-6 families, per prior analyses. Owner/ledger decision: spend a
remaining slot on the sapling tile now, or grow first (§6).

### B2. Species generalisation vs oak cloning

Logs, leaves, loot, terrain trees, and decay support are oak-hardcoded
in at least four places (`leaves.rs` anchor, `resolve_loot` prefix,
terrain placer, log-family helpers). Cloning per species multiplies
every future fix by nine-plus species; the descriptor table (Step 1)
is the redesign the architecture needs, and acacia — different trunk,
foliage, and loot — is where cloning visibly breaks.

### B3. Cross geometry + support/pop are missing shared systems

Box-only mesher, no can-survive placement hook, no loot-drop outcome
channel. Designed in `oak_sapling.md` Steps 1–2; whichever sapling
lands first pays for them, the rest are rows. Until the drop channel
exists, pop behaviour cannot be MC-true (silent vanish is the current
wire precedent — do not copy it).

### B4. Runtime tree feature vs terrain-only placer

Behavior cannot call the terrain placer (wrong inputs/outputs), and
terrain cannot express lean/fork/flat-canopy. One shared feature
engine (Step 5) with placer/foliage/clearance as descriptor data is
the Minecraft-shaped answer (`TreeFeature` + pluggable parts); two
diverging implementations would drift exactly like species colours
did.

### B5. Primary-source verification debt

Tree parameters above rest on a quoted config + decompiled snippets +
Wiki, not a Mojang data report. Before Step 5 coding, verify: current
configured-feature values (26.1/26.3), foliage row radii vs
`radiusOffset`, branch log axis, clearance replaceable/through set and
clipped behaviour, failed-attempt stage retention, support tag
membership (mud/roots/pale moss/farmland), selection box, flammability
odds, support-conversion set on growth. Statistical parity may make
some of these moot — owner call (§6) — but the canopy plate size
(5×5 vs 7×7) is visible in every screenshot and must not be guessed.

### Non-blockers checked

Random-tick dispatch, brightness-above query, caller-seeded RNG, item
fuel field, piston Destroy classification, Faithful tile presence in
both refs, and double-sided cutout pipeline all already exist. No new
entity, recipe, or save-format change is needed for the row itself
(encoded stage key until save v2).

## 6. Open questions for owner

1. Land the sapling row before acacia log/leaves/tree feature (placeable
   decoration that cannot grow or be obtained in survival), or only as
   the complete renewable loop?
2. Does `--` require natural obtainability (savanna/village/trader), or
   is creative/command obtainability plus correct growth enough?
3. Atlas growth before bundling the sapling tile, or spend one of the
   two remaining slots now?
4. Statistical/shape parity for the acacia tree while seed parity is
   deferred — acceptable, or exact placer algorithm from Mojang data
   first (B5 verification list)?
5. Bone meal in the same wave as growth, or growth-only first?
6. Species descriptor table now (Step 1, touches oak paths) or minimal
   acacia-only code with generalisation deferred to the next species?

## 7. Size estimate

Sapling row alone (Steps 2–4 minus shared systems, assuming cross
geometry + support/pop already landed for another sapling): small —
2 rows, 1 item, 1 tile ×2 packs, one behavior arm, tests. Shared
systems if acacia pays for them: cross geometry + support/pop are the
`oak_sapling.md` Steps 1–2 estimate. Acacia-specific remainder: species
descriptor refactor (touches oak leaves/loot/terrain — medium, test-
guarded), forking trunk + acacia foliage + clearance in the shared
tree engine (medium; algorithm is ~100 lines once B5 numbers are
verified, the verification is the long pole), acacia log family +
leaves rows/tiles (mechanical, atlas-gated). Savanna/village/trader
obtainability is separate biome/structure scope, not sized here.
