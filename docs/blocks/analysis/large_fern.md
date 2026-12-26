# Large Fern — deep analysis

Block: `minecraft:large_fern`. ZaCraftntion: **absent
entirely** — no state, item, tile, or behaviour arm names it
(`grep -rn large_fern crates/` is empty; `docs/blocks/
BLOCK-LIST.md:581` lists it unmarked). Allocation needed,
counts only, no ids claimed: **2 states / 1 item / 2 tiles**.
It is the two-block-tall form of `fern` (state 622, tile 160,
analysed in `fern.md`), and the pair is a renewable loop:
bone meal on a fern grows a large fern, shears on the large
fern return **2 fern items**. Neither half of that loop can
run today — bone meal is an inert material item, there is no
shears item, and there is no double-plant machinery anywhere
in the tree. Faithful tiles verified present in both local
clones as single frames (no `.mcmeta` animation):
`large_fern_bottom.png` and `large_fern_top.png`, 32×32 in
f32 and 64×64 in f64. Unlike tall seagrass there is no
animated strip to crop; unlike fern the two halves use
*different* tiles, so a one-tile clone of the sibling row
renders the top half with the bottom texture.

## 1. Minecraft spec (Java; dump + Wiki semantics)

- **Identity**: a non-solid, **two-block-tall** land plant,
  the grown form of `fern`. Renewable. The two cells are one
  logical plant: breaking or invalidating either half removes
  both, with exactly one loot roll for the whole plant.
- **2 states**: `half=lower|upper`, nothing else — no
  `waterlogged` (not waterloggable; water flowing in destroys
  it with the loot roll), no `age`, no facing. Dump-verified
  identical in 26.1 (block 562, states 12925–12926, default
  12926) and 1.21.11 (block 560, states 12723–12724):
  hardness **0**, resistance **0**, `filterLight` 0,
  `emitLight` 0, transparent, boundingBox `empty` (no
  collision), stack 64. The dump lists `drops: []` — the same
  omission as fern/short grass seed loot; do **not** land
  drop-nothing on dump authority (see `fern.md` §1.2).
- **Item**: exists, stack 64, places **both halves
  atomically** (lower at the clicked cell, upper above;
  placement refused if the upper cell is not replaceable or
  the support is wrong — exact refusal rules `[verify]`).
  Survival-obtainable **only** from taiga village house
  chests (and Creative/`/give`); shearing the plant never
  yields the large-fern item itself, it yields 2 small ferns.
  This is the sharpest contrast with tall seagrass (no item
  at all) and the sharpest similarity to tall grass.
- **Static row** (both halves): hardness 0 / blast 0,
  instant break (0.05 s floor) with every tool on either
  half, shears named fastest but the edge is unobservable
  except through loot. Emission 0, opacity 0, map colour
  **7 PLANT**, note-block instrument harp (default), sound
  type `grass`, flammable **60 ignite / 100 burn** and
  catches fire from lava (same data as fern — verify burn
  odds against the fern row, do not assume), replaceable,
  piston push reaction Destroy. Tags shared with fern:
  `replaceable_by_trees`, `enchantment_power_transmitter`
  `[verify]` both halves.
- **Shape**: crossed-quad plant model per half (bottom tile
  on `half=lower`, top tile on `half=upper`), biome-tinted
  greyscale taking the **grass** colour channel like fern,
  not foliage. No collision. Outline/targeting box is the
  disproportionately large double-plant hitbox the Wiki
  calls out (tall seagrass is the exception) — exact extents
  `[verify]` against the Mojang model; do not clone the
  single-fern bush box or assume a full 1×2×1.
- **Loot — one roll per plant, never per half**:
  - Normal break (hand or any non-shears tool, either half):
    **12.5% (1/8) chance of 1 wheat seeds**, else nothing.
    Never drops itself or a fern this way.
  - **Fortune** raises the count on a successful roll:
    I → 1–3, II → 1–5, III → 1–7 seeds; distribution within
    the range `[verify]` via Mojang loot table, same open
    item as fern/short grass. Fortune + shears: shears win,
    no seed roll.
  - **Shears → exactly 2 `fern` items**, no seed roll. The
    2 is the whole plant's yield from either half; partner
    cleanup must never drop a second pair (total is never
    4). Which half's loot condition fires is `[verify]`
    against the loot table before landing.
  - **Replacement is lootless**: placing any block into
    either half destroys the whole plant with no seed roll
    (Wiki explicit). This differs from support-loss popping,
    which rolls normal loot — pin both paths separately.
  - Support loss, fluid wash-away, piston destroy: whole
    plant removed, normal loot roll `[verify]` per path
    (fern semantics). Explosion: loot subject to explosion
    decay 1/power `[verify]`.
  - No XP on mine. **Composter 65%** (fern is 30% — do not
    clone either number onto the other).
- **Support and placement**: lower half survives only on the
  dirt-family soil set (grass block, podzol, mycelium, dirt,
  coarse dirt, rooted dirt, mud, muddy mangrove roots, moss
  block, pale moss block, farmland; snowy variants of grass/
  podzol included). Not sand/gravel/stone/leaves/"any solid
  top". Upper half's support is the lower half itself; an
  orphaned half (partner broken, replaced, or support gone)
  removes the whole plant. Unsupported placement is refused,
  not placed-then-popped. No light requirement.
- **Generation**: naturally **only in taiga, snowy taiga, and
  old growth taiga** biomes (fern additionally generates in
  jungle — large fern does not; cloning fern's biome list
  over-generates). Also in front of some taiga village
  houses. Exact patch densities are Mojang configured-feature
  data `[verify]` by pull; do not invent scatter rates. No
  jungle/taiga biome exists in `zc-terrain` today, so there
  is no survival source even in principle.
- **Bone meal — it is a product, not a target**: bone meal
  on a `fern` grows it into large fern (atomic: lower
  replaces the fern, upper appears above, or nothing
  changes; consumption/refusal when the cell above is
  blocked `[verify]`). Bone meal on large fern itself does
  nothing further — no third block, no spread `[verify]`.
  Bone meal on a grass block in taiga-family biomes can
  scatter ferns/large ferns among the vegetation `[verify]`
  JE scope, same open item as `fern.md` §1.4.
- **Clone traps**:
  - **vs `fern`**: 1 state / 1 tile / compost 30% / shears
    → 1 fern / jungle+taiga generation. Large fern is
    2 states / 2 tiles / compost 65% / shears → 2 ferns /
    taiga-only. Only the seed roll, soil set, map, sound,
    and tint channel are shared.
  - **vs `tall_grass`**: the true sibling skeleton (item
    places both halves, seed loot, shears → 2 short grass,
    compost 65%, chest-loot item). Differences are biome
    home (plains-family vs taiga-only), tiles, and the
    bone-meal parent (short grass vs fern). Landing one
    should parameterise the other, not fork it.
  - **vs `tall_seagrass`**: wet, inherent water both cells,
    no item, opaque non-magma support, map 12 WATER,
    non-flammable, shears → 2 seagrass. Only the
    `half=lower|upper` skeleton and partner cleanup are
    shared; see `tall_seagrass.md`.
  - **vs `tall_dry_grass`**: not two blocks at all (single
    state, no `half`) despite the name — the name trap runs
    in both directions.

## 2. Current ZaCraftntion behaviour

- **Absent**: no `zc:large_fern` in `crates/zc-registry`, no
  item in `zc-items`, no tiles in `zc-meshing`/`zc-render`
  pack lists, no behaviour/terrain arm. The sibling `fern`
  is fully landed (state 622 via `sapling_def`, tile 160,
  grass tint channel, seed loot arm shared with short grass)
  and is the nearest template — per-cell shape, instant
  break, map, sound, flammability, and tint channel are all
  already right; everything two-cell is missing.
- **No double-plant machinery at all**: no `half` property
  convention, no atomic two-cell placement, no partner-cell
  cleanup on break/pop/replace, no one-loot-roll-per-plant
  rule. `try_place` (`zc-sim`) writes exactly one cell and
  returns one `BlockEdit`; `step_ground_plant` (`zc-behavior`)
  pops one cell to air. Whatever lands first (this, tall
  grass, sunflower/lilac/rose bush/peony, pitcher plant)
  designs that skeleton; beds/doors share the two-cell
  edit-application seam.
- **Support system is single-cell and soil-list-shaped**:
  placement gate exists (`is_ground_plant` 621..=642 +
  `sapling_supported`, refusing unsupported placement — the
  fern.md gap 1 fix has landed), but
  `sapling_can_survive_on` still covers only the landed
  subset {dirt, grass, snowy grass, coarse dirt, podzol,
  snowy podzol, muddy roots ×3, mud} — mycelium, rooted
  dirt, moss, pale moss, and farmland have since landed as
  blocks but are **not** in the predicate, so even the
  sibling fern pops on legal soil today. An upper half
  checked by this path would look for soil below itself,
  find the lower half, and pop instantly; the range check
  `621..=642` also means appended large-fern states are not
  ground plants until the predicate is generalised — a
  silent no-pop/no-gate trap if rows land without it.
- **Loot**: the `"zc:short_grass" | "zc:fern"` arm rolls
  1/8 for 1 wheat seed with no held-tool/enchantment
  context, and there is **no shears item** in `ITEMS`
  (`ToolTag::Shears` exists, cobweb uses it), so shears → 2
  ferns is unrepresentable today, not merely unwired.
  Support-loss pop drops nothing (only dead bush drops a
  stick); the pop path has no RNG/loot-roll channel, so
  the seed roll on pop/wash/piston cannot fire. Replacement
  overwrite is lootless by construction — correct for this
  block, but only by accident, and unpinned.
- **Bone meal**: `zc:bone_meal` item exists (crafting
  ingredient, 9 → bone block) but no use-on-block
  interaction exists anywhere in `zc-sim`/`zc-behavior`, so
  fern → large fern conversion cannot create this block.
- **Generation/biomes**: `zc-terrain` biomes are Ocean/
  Plains/Forest/Desert/RockyHills — no taiga, no jungle —
  and zero vegetation scatter is emitted anywhere. Creative/
  `/give` would be the only source; the taiga village chest
  route needs villages + chest loot tables, also absent.
- **Shared fields absent**: composter + compost-chance field
  (65% has nowhere to live), Fortune/enchantment loot
  context, fire engine (60/100 is data only), fluid
  wash-away with loot, explosion loot decay, per-biome
  grass tint value (channel correct, plains `#91BD59`
  everywhere), `replaceable_by_trees` /
  `enchantment_power_transmitter` schema flags, sheep
  grazing (fern/short grass only — large fern `[verify]`).
- **Tests**: zero tests name large fern (it does not exist)
  and zero name fern; the shared loot/props arms mean a
  fern-family regression ships green today.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States | 2 (`half=lower\|upper`) | 0; no `half` convention | absent; double-plant skeleton missing |
| Item | stack 64, places both halves atomically; survival only taiga village chests | none | two-cell placement + chest loot absent |
| Tiles | bottom+top, single-frame, grass-tinted | none; fern tile 160 only | absent; copy both packs, tint Grass |
| Hardness/blast | 0/0 instant, both halves | fern template matches | row data trivial |
| Loot | 1/8 seed; Fortune 1–3/1–5/1–7; shears → 2 ferns; replacement lootless; one roll/plant | seed arm exists for fern; no shears item/context; pop lootless | items + loot context + partner rule |
| Support | dirt-family soil under lower; upper on lower; orphan removes both | soil subset stale (mycelium/rooted/moss/farmland missing); single-cell pop | predicate refresh + partner rule |
| Map/sound/flammability | 7 PLANT / grass / 60/100 lava-catching | fern arm matches | don't clone compost 30 or jungle biomes |
| Compost | 65% | no composter/field | shared deferral, record 65 ≠ 30 |
| Generation | taiga/snowy/old-growth taiga only + village fronts | no taiga biome, no scatter | terrain feature + Mojang data |
| Bone meal | product of fern conversion; itself inert | bone meal item, no use interaction | interaction system + atomic conversion |

## 4. Plan (dependency-ordered)

1. **XS rows** (creative/setblock only, labelled): 2 states /
   1 item / 2 tiles; `Cross` shape per half, hardness 0,
   blast 0, map 7, grass sound, flammable 60/100, replaceable,
   push Destroy, spawn_surface false, drop None (loot in
   items engine); Faithful bottom/top tiles in both packs,
   tint channel Grass for both halves; generalise
   `is_ground_plant` from the 621..=642 range to a predicate
   that can include appended states, and refresh
   `sapling_can_survive_on` with mycelium/rooted dirt/moss/
   pale moss/farmland (fixes fern too). Pin tests: row data,
   tint channel, tile greyscale, dump `drops: []` comment so
   nobody "fixes" the seed roll away. Labelled partial:
   halves unlinked until step 2, item places lower only
   until step 3 — or hold the item until step 3 so it never
   exists in a half-plant form (owner Q).
2. **Double-plant partner rule** (shared skeleton, land with
   tall grass as the second row): neighbour update validates
   both halves (lower on soil, upper on lower); loss of
   support/partner/replacement removes the whole plant;
   exactly one loot decision per plant — replacement
   lootless, pop/wash/piston rolls normal loot via the
   loot-roll intent channel on `BehaviorOutcome` (shared
   with fern gap 2). Pin: break upper → both gone, one
   roll; break lower → both gone, one roll; replace upper
   → both gone, zero rolls; support removed → both gone,
   seed roll fires.
3. **Atomic two-cell placement**: item placement checks
   support + upper cell replaceable + player overlap for
   both cells, writes both halves as one edit unit (shared
   edit-application seam with beds/doors). Pin refusal
   cases: blocked above, wrong soil, upper cell occupied.
4. **Shears + loot context**: shears item (2 iron ingots —
   ingot item exists), held-tool context into `resolve_loot`;
   large fern shears → exactly 2 fern items from either
   half, fern shears → 1, no seed roll consumed; Fortune
   ranges after Mojang loot pull. Pin total-never-4.
5. **Bone-meal conversion**: use-on-block seam; fern →
   large fern atomic, refusal/consumption rules `[verify]`;
   bonemealing large fern inert `[verify]`. This closes the
   renewable loop (1 fern + bone meal → shear → 2 ferns).
6. **Taiga biome + generation**: taiga/snowy/old-growth
   taiga biomes with per-biome grass tint, vegetation
   scatter from Mojang configured-feature data (large fern
   taiga-only, fern jungle+taiga — do not merge the lists);
   taiga village house chest loot for the item. No invented
   densities, no Forest scatter stopgap (erases the biome
   identity, same ruling as fern.md Q2).
7. **Shared fields**: compost chance 65 when composter
   lands; fire/fluid-wash/explosion-decay consumers read
   the row data already pinned in step 1.

## 5. Owner questions

- Land large fern in the same wave as tall grass (shared
  double-plant descriptor, two rows), accepting each keeps
  its own BLOCK-LIST entry and studied mark? Recommended —
  the skeleton is the expensive part, the second row is
  nearly free, and forking it later is the known failure
  mode.
- Land the labelled XS rows now (halves unlinked, item
  half-placing until steps 2–3), hold the item until atomic
  placement lands, or hold everything until the
  double-plant wave so it never exists in a wrong form?
- `--` criteria: recommended held until partner cleanup +
  one-roll loot (incl. lootless replacement) + atomic
  placement + shears → 2 ferns + bone-meal conversion work
  end-to-end; taiga generation/chest loot and compost 65
  arguably ride terrain/composter scope, not this block's
  `--` gate — but without taiga it has no survival source
  at all, so holding `--` for generation is defensible in
  the same way as fern.
