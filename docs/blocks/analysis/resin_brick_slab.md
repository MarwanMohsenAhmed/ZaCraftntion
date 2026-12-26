# resin_brick_slab — deep analysis

Status: absent entirely (no state, item, recipe, or tile row).
No ids claimed here; allocation counts only. Java Edition is
the target. Sources: PrismarineJS minecraft-data 26.1 and
1.21.11 `blocks.json` / `items.json` / `recipes.json` (local
`~/workspace/minecraft-data-ref/`), the slab-family semantics
already pinned in `oak_slab.md`, `resin_block.md`, and the
current ZaCraftntion tree cited inline.

## 0. Verdict in one paragraph

`resin_brick_slab` is the stone-family half of the resin
bricks set: **6 states** (`type ∈ {top, bottom, double}` ×
`waterlogged`), hardness **1.5**, blast **6.0**, pickaxe with
a harvest gate (any pickaxe, i.e. wood tier), map colour
**37 TERRACOTTA_ORANGE**, non-flammable, not fuel. It is not
a cube and must not be registered as one: its identity is the
shared slab machinery (clicked-face/hit-height half selection,
merge into `double`, double drops 2, waterlogging) that
ZaCraftntion only has in embryo — oak slab exists as 2 dry
states (21/22), always places bottom, and cannot merge. The
material row itself is cheap: the Faithful texture is just
`resin_bricks.png` (no dedicated slab tile in either clone),
already bundled byte-identical in both packs as tile 390, so
allocation is **6 states / 1 item / 0 new tiles** (or 3 dry
states if the waterlogging convention is deferred — the
append-only owner decision shared with every slab). The
recipe feedstock (`zc:resin_bricks`) already exists, and the
slab is itself a feedstock: 2 slabs craft the already-landed
`chiseled_resin_bricks`. The survival chain is still blocked
one step further up: resin bricks need the absent
`resin_brick` item (smelted resin clump), so until
furnace/clump land the whole family is Creative-only.

## 1. Minecraft specification

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:resin_brick_slab`, block + item, stack 64 | data (block 378 / item 417 in 26.1; block 377 / item 416 in 1.21.11) |
| Block states | **6**: `type ∈ {top, bottom, double}` × `waterlogged ∈ {false, true}`, default bottom/dry | data (states 9003–9008 in 26.1, default 9006; 8802–8807 in 1.21.11) |
| Hardness / blast | **1.5 / 6.0** | data, both dumps identical |
| Tool | pickaxe-fastest, **harvest gate**: all 7 pickaxes in `harvestTools`, hand/other tools drop nothing | data (`mineable/pickaxe`) |
| Drops | single → 1 slab item; **double → 2** slab items | data `drops: [417]` + slab loot semantics (`oak_slab.md`) |
| Luminous / light | emission 0, `filterLight = 0` (single halves do not filter; shape occlusion is directional, see §1.2) | data |
| Map colour | **37 TERRACOTTA_ORANGE** (same as resin block/bricks) | Wiki family table via `resin_block.md`; parent row in tree already 37 |
| Sound | resin-bricks sound type `[verify exact type name]` — not generic stone, not wood | family; tree parent uses `SoundGroup::Stone` (approximation) |
| Flammable / fuel | **no / no** — the oak-slab clone trap (oak is 5/20 flammable, fuel 150) | stone-family negative |
| Note block instrument | bass drum (stone-like) `[verify]` | family |
| Piston | normal push/pull, no sticking | family negative |
| Added | Java 1.21.4 with the resin family | `resin_block.md` |

Clone traps pinned: hardness 1.5, **not** the 2.0 of
`brick_slab`/`stone_brick_slab` (resin follows its parent,
like `mud_brick_slab` 1.5/3.0 follows mud bricks — but blast
here is 6.0, not mud's 3.0); gate present, unlike the
instant-break `resin_block` (0/0, any tool) — a
family-uniform resin props arm is wrong for one sibling or
the other; map 37, not oak-slab 13.

### 1.2 Slab behaviour (shared family semantics)

Per `oak_slab.md` §1, all of which applies unchanged:

- **Placement:** clicked face + hit height choose top vs
  bottom (top half of a side face, or a block underside →
  top; floor/top face → bottom).
- **Merge:** placing a resin brick slab into a cell holding
  the same-material opposite half merges into `double`,
  including clicking the exposed half-face; sneak does not
  prevent it; different materials never merge (a resin slab
  on an oak slab cell refuses / places adjacent per normal
  rules, never a mixed double).
- **Double:** full-cube shape/occlusion/conduction, drops
  **2**, mining time is the single-slab time `[verify]`,
  cannot be split back into halves.
- **Waterlogged:** single and double can hold water (placed
  into water or flowed into), renders/flows from the cell,
  bucket interactions apply.
- **Light:** `filterLight 0`; a bottom slab does not block
  sky light through its empty top half, a top slab blocks
  the downward path through its solid half — directional,
  shape-aware occlusion, already pinned by the oak lighting
  fixtures.
- **Spawning/support:** no mob spawning on bottom slabs;
  top and double are valid spawn surfaces. Falling blocks
  land on top/double, not bottom (tree already encodes this
  for oak). Bottom-slab top face is a sturdy support for
  torches/plants `[verify exact set]`.
- **Redstone:** single slab non-conductive (does not relay
  strong power, wire on a bottom slab does not power
  through); double conducts like a full cube `[verify]`.

### 1.3 Obtaining and uses

- **Crafting:** 3 resin bricks in a horizontal row → **6**
  resin brick slabs (dump-verified `recipes.json`:
  `[[415,415,415]] → 417 ×6`). 3-wide shape ⇒ crafting
  table required. Material-exact: only `resin_bricks`, no
  substitute (the oak recipe's `any_of PLANKS` species leak
  must not be repeated here).
- **Stonecutter:** 1 resin bricks → 2 slabs, standard
  stone-family route `[verify resin is in the stonecutter
  recipe set]`; no stonecutter exists in tree (shared).
- **Consumer:** 2 resin brick slabs stacked vertically →
  1 `chiseled_resin_bricks` (dump-verified:
  `[[417],[417]] → 419`). The chiseled block already landed
  (state 906-ish family row, tile 438-ish) with no recipe —
  this slab is its missing ingredient, so the two recipes
  should land together.
- **Upstream chain:** resin bricks = 4 `resin_brick` items;
  resin brick = smelted `resin_clump` (0.1 XP); clumps come
  from creaking-heart exudation / heart loot / mansion
  chests. None of clump item, furnace, or creaking exists
  in tree, so no survival source yet (see
  `resin_block.md` §1.2).
- No natural generation `[verify: pale garden / mansion
  structures do not place resin brick slabs]`.

### 1.4 Texture / model

No `resin_brick_slab.png` exists in the Faithful f32 or f64
clones — the slab model reuses `resin_bricks.png` on all
faces (half-height geometry, full tile UVs per face in the
vanilla slab model `[verify side-face UV crop vs stretch]`).
That tile is already bundled: tile **390**
(`crates/zc-meshing/src/tiles.rs:814`), byte-identical to
both clones (md5-verified 2026-12-26), registered in both
packs. **0 new tiles.** No tint (pre-coloured), no animation.

## 2. Current ZaCraftntion state

- **Absent:** no `zc:resin_brick_slab` key anywhere in
  `crates/` (grep: only `resin_block`, `resin_bricks`,
  `chiseled_resin_bricks` rows/items/tiles exist). Not in
  the creative inventory, `/give` cannot resolve it,
  BLOCK-LIST line 397 unmarked.
- **Parent row landed and now correct:** `zc:resin_bricks`
  opaque cube 1.5 / Pickaxe with props arm
  (`crates/zc-registry/src/builtin.rs:4143`): blast 6.0,
  map 37, `SoundGroup::Stone`, wood tier,
  `requires_correct_tool = true` — the mirror-clone errors
  noted in `resin_block.md` have since been fixed. The slab
  row should copy these numbers, **not** the oak slab arm
  (`builtin.rs:4439`, blast 3.0 / map-by-species / Wood /
  5/20 flammable / spawn rule) — only the spawn-surface
  rule (bottom false, top/double true) carries over.
- **Slab machinery is oak-only and partial:** states 21/22
  (`zc:oak_slab_bottom/top`, `builtin.rs:2119/2131`),
  `BlockShape::SlabBottom/SlabTop` with correct meshing
  extents, physics/raycast half boxes, per-face occlusion
  (NEG_Y/POS_Y), slab-aware culling, lighting fixtures,
  falling-block support (top yes, bottom no). No double
  state for any material, no waterlogged variant for any
  material.
- **Placement cannot express slabs:** `try_place`
  (`crates/zc-sim/src/interaction.rs:70`) orients command
  blocks, pistons, logs, leaves — no slab arm. The oak item
  always places bottom (item → state 21); top is
  creative/command-only; the replaceable-check flow refuses
  occupied cells, so merge-into-double is inexpressible.
  `hit_point` already exists in the raycast result, so
  hit-height half selection has its input.
- **Items/recipes:** `zc:resin_bricks` and
  `zc:chiseled_resin_bricks` block items exist
  (`crates/zc-items/src/lib.rs:680/742`); no resin recipes
  at all (no slab recipe, no chiseled-from-slabs recipe, no
  bricks-from-resin-brick recipe — the last blocked on the
  absent `resin_brick` item). No stonecutter engine.
- **Loot/conduction:** single-slab self-drop works via
  schema `drop` (oak precedent, `builtin.rs:4469`); double
  ×2 needs a loot arm keyed on the double state.
  `is_redstone_conductor` (`crates/zc-behavior/src/redstone.rs:49`)
  keys on full-cube opaque, so single halves are
  automatically non-conductive and a FullCube double would
  conduct — correct by construction if the double row is
  shaped right.
- **Missing shared fields:** no `instrument` in
  `BlockProps` (bass drum homeless), no `SoundGroup::Resin`
  variant (parent approximates with Stone), no
  waterlogging convention, no sturdy-face predicate.

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | Block absent: no states/item — cannot place, give, or craft it | high (identity) | registry/items |
| 2 | No double state / merge placement for any slab (shared identity gap, `oak_slab.md` gap 1) | high (system) | sim |
| 3 | No half selection: placement always bottom, top unreachable in Survival | high (system) | sim |
| 4 | Waterlogged states: 6-vs-3 allocation is the append-only convention decision | medium (owner call) | registry |
| 5 | Recipes absent: 3 bricks → 6 slabs; 2 slabs → chiseled (consumer already landed recipe-less) | medium (XS once rows exist) | items |
| 6 | Double-slab loot ×2 arm absent | medium | items/behavior |
| 7 | Survival source blocked upstream: no `resin_brick` item, furnace, clump, creaking — family Creative-only | high (system-blocked) | items/behavior/terrain |
| 8 | Stonecutter route absent (shared) | low | items/ui |
| 9 | Sound generic Stone vs resin-bricks type; no `instrument` field (bass drum) | low | registry |
| 10 | Side-face UV treatment for half geometry unverified (crop vs stretch) | low | meshing |

Explicit negatives to pin: not flammable, not fuel, hand
mining drops nothing (gate), resin slab never merges with
another material, double cannot split, `resin_block`'s
instant-break row must never be cloned onto the slab.

## 4. Plan (dependency order)

1. **Slab placement context (sim, shared):** clicked face +
   `hit_point` height → top/bottom selection; merge outcome
   (place into same-material opposite half → double,
   consume one item, exactly one edit). Land once for oak,
   every later material inherits it.
2. **Descriptor row:** add resin brick slab to the slab
   material descriptor (`oak_slab.md` plan step 4):
   {hardness 1.5, blast 6.0, Pickaxe, gate wood-tier,
   map 37, sound Stone-for-now, flammable 0/0, fuel 0,
   tile 390 reused}. Allocate 6 states, or 3 dry states if
   the owner defers waterlogging — do not allocate a
   one-state cube placeholder; that would fake parity and
   burn the key.
3. **Item + recipes (items):** `zc:resin_brick_slab` block
   item (stack 64, places bottom by default like oak);
   recipe 3× `zc:resin_bricks` → 6 slabs
   (`needs_table: true`, ingredient-exact); recipe
   2× slab → 1 `zc:chiseled_resin_bricks`
   (`needs_table: false`, vertical pair — ingredient-count
   form is the labelled interim until the shaped grid).
4. **Loot arm:** double state drops 2 slab items; pin
   single = 1, hand-mined single/double = 0 (gate).
5. **Pin tests:** row values (1.5/6.0/37/gate/not
   flammable/not fuel), half selection by face/height,
   merge both directions, cross-material merge refusal
   (resin vs oak), double loot/mining time, spawn surface
   per type, light fixtures (bottom roof passes sky, top
   blocks), conduction single vs double, both recipes.
6. **Upstream chain (separate waves):** `resin_brick` item
   + furnace smelting + clump/creaking source per
   `resin_block.md` plan; stonecutter route when that
   engine lands; `SoundGroup::Resin` + bass-drum instrument
   with the shared audio/instrument work.

## 5. Architecture blockers

Nothing resin-specific. Shared, tracked in `oak_slab.md`:
placement-context/merge outcome in `try_place`,
waterlogging state-allocation convention (one-way,
append-only), slab material descriptor, shaped-recipe
grid exactness, stonecutter engine, `BlockProps.instrument`,
furnace/smelting + XP, creaking/clump production. This
block is a cheap descriptor customer of the slab wave —
its only unique data are the row numbers, tile reuse, and
the chiseled-consumer recipe.

## 6. Owner questions

1. Allocate 6-state rows (with waterlogged) now, or dry
   3-state rows and append wet later? (Shared with all
   slabs; resin should follow the family answer, not get
   its own.)
2. Land resin with the first stone-family slab batch
   (descriptor proof with a gated pickaxe material), or
   hold until the resin survival chain (clump/furnace)
   exists?
3. `--` criteria: recommended held until merge placement +
   double loot + both recipes land (Creative-only upstream
   chain as a named deferral), or stricter — until a
   survival clump source exists?

## 7. Uncertainties

- Exact sound-type name for resin bricks/slab and whether
  it differs from plain `resin` `[verify Wiki]`.
- Stonecutter inclusion for resin bricks → slab/stairs/
  wall/chiseled `[verify recipe data]`.
- Double-slab mining time = single `[verify]`, double
  conduction `[verify]`, sturdy-support set for bottom
  slab top face `[verify]`.
- Side-face UV crop vs stretch in the vanilla slab model
  `[verify Mojang model]` before meshing pins.
- No natural generation of the slab itself `[verify]`
  against structure data.
- Note-block instrument bass drum `[verify]` (family
  inference, not dump data).
