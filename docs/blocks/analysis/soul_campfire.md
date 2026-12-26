# soul_campfire — deep analysis and exact-parity plan

Status: studied; **absent entirely** — no states, item, tiles, recipe,
or behaviour in `crates/` (`grep -ri campfire crates/` finds only a
`#logs` doc comment in `zc-registry/src/builtin.rs`). Sibling `campfire`
is likewise absent; this analysis covers the shared campfire machine
once, with soul-specific deltas pinned, so the two land as one family
wave, not two clones.
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json` /
`items.json` / `recipes.json` (local `~/workspace/minecraft-data-ref/`),
Minecraft Wiki "Soul Campfire" / "Campfire" (from knowledge, flagged
where unverified), sibling analyses `soul_soil.md`, `soul_sand.md`,
`hay_block.md`, and the current ZaCraftntion code cited inline.

## 0. Verdict in one paragraph

Soul campfire is a 4-slot cooking machine + light source + smoke
column + contact-damage block, not a glowing cube: **32 states**
(`facing` × `lit` × `signal_fire` × `waterlogged`), hardness/blast
2.0/2.0, axe-fastest with no harvest gate, emission **10 when lit**
(regular campfire 15 — the soul variant is dimmer, clone trap),
`filterLight 0`, and the drop is **soul soil**, not itself and not
charcoal (regular campfire drops charcoal; Silk Touch drops the block).
Every identity system is missing: no block-entity store for the four
cooking slots/timers, no use-on-block seam to load food / douse with a
shovel / relight with flint and steel, no food/cooking table consumer
(hunger does not exist), no particle engine for the smoke column, no
contact-damage query, no waterlogging convention. Allocation:
**32 states / 1 item / 3 tiles** (soul fire + lit log + shared unlit
log; animated strips cropped to first frame) **+ 1 block entity**.
Landing an inert emissive cube would fake parity in exactly the class
already rejected for candle/lever. `--` held until cooking + douse/
relight + signal smoke + contact damage work end-to-end.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:soul_campfire`, block + item, stack 64 | data (block 860, item 1377 in 26.1; block 858 in 1.21.11) |
| Block states | 32: `facing` (n/s/w/e) × `lit` × `signal_fire` × `waterlogged` | data (states 20909–20940 in 26.1) |
| Default state | facing north, lit=true, signal_fire=false, waterlogged=false (dump `defaultState` 20912) | data |
| Hardness / blast | 2.0 / 2.0 | data + Wiki |
| Emission | **10 lit, 0 unlit** (campfire: 15 lit) | data `emitLight: 10` (default state is lit) + Wiki |
| Light filtering | `filterLight = 0`, transparent | data |
| Tool | axe fastest (`mineable/axe`), **no harvest gate** | data + Wiki |
| Drops | **1 soul soil** without Silk Touch; itself with Silk Touch; contents spill | data (`drops: [soul_soil]`) + Wiki |
| Collision/outline | low log-pile box, well under full cube (exact extents `[verify]` vs Mojang model) | Wiki |
| Map colour / instrument / sound | `[verify]` — not in dump; do not guess (campfire family) | — |
| Push reaction | Normal `[verify]`; moved campfire keeps contents? `[verify]` | — |
| Flammable | no (it *is* fire; does not burn away, never burns out) | Wiki |
| Renewable | yes — crafted; breaking refunds the soul soil centre | Wiki |

Breaking: hand `ceil(2.0*30/1) = 60` ticks (3 s); wooden axe (speed 2)
30 ticks; diamond axe (speed 8) 8 ticks. Any tool/hand pays the soul
soil. The refund makes soul soil renewable from soul sand (craft with
soul sand, break for soul soil) — pinned in `soul_soil.md`.

### 1.2 Placement

- Placed **lit** by default; placed in water (or water flowing in)
  becomes waterlogged + unlit. `facing` points toward the placer
  (inverse of piston convention, shared with carved pumpkin/loom).
- No support requirement: it can sit on any face and float if the
  block below is removed `[verify]`. It is not gravity-affected.
- `signal_fire` is **derived, not chosen**: true iff a hay bale is
  directly below; recomputed on neighbour change. It is stored in the
  state anyway (Java), so the derivation must run on placement and on
  every edit below — the immediate neighbour-update seam again.

### 1.3 Cooking (the identity)

- Block entity holds **4 slots**, each one raw food item + its own
  timer. Right-click with a cookable item loads one into a free slot
  (item renders on the logs, quadrant by slot + facing).
- Cook time **600 ticks (30 s)** per item — 3× slower than a furnace
  (200), no fuel ever, only while `lit`. Unlit/waterlogged pauses
  timers `[verify: pause vs reset]`.
- Finished item pops out as an item entity above the campfire.
- Cookable set = furnace food smelting results (beef→steak, potato→
  baked potato, kelp→dried kelp, etc.) `[verify exact table vs
  Mojang cooking recipes]`; non-food smeltables (sand, ore) refused.
- Breaking spills all 4 slots. Hoppers cannot insert/extract
  `[verify]` (negative pinned so a generic container arm doesn't
  sweep it in).

### 1.4 Light, smoke, damage, bees, piglins

- Smoke particles rise ~10 blocks; `signal_fire` (hay bale below)
  raises the column to ~24 `[verify exact heights]`. Smoke is the
  visual identity and the bee-calming mechanism: a lit campfire
  within ~5 blocks below a hive/nest lets honey/honeycomb be
  harvested without angering bees `[verify radius]`.
- Contact damage while lit: **2 HP per tick** standing in/on it
  (regular campfire 1 HP/tick) `[verify cadence]`; sneaking on top
  negates it; Fire Resistance negates it. It does not set entities
  on fire (no fire ticks) — damage only.
- Piglins are repelled by soul fire sources; whether soul campfire
  counts is `[verify]` — do not wire it into a repulsion set on
  assumption (soul torch/lantern/fire are the documented set).
- Crackle sounds + occasional smoke puffs; no redstone output, no
  comparator readout (negatives pinned).

### 1.5 Extinguish / relight

- Right-click with a **shovel**: douse (lit→false), shovel takes
  durability damage `[verify amount]`.
- Water: waterlogged state forces unlit; flowing water into the cell
  extinguishes. Rain does **not** extinguish `[verify]`.
- Relight: flint and steel or fire charge right-click; also lit by
  fire/lava contact `[verify]`. Dispenser with flint and steel works
  in Java `[verify]`.
- Sneak-right-click bypasses all use interactions (placement against
  it), as with every use-on-block block.

### 1.6 Recipe

Dump-verified shape (26.1 `recipes.json`, result 1377):

```
.  stick  .
stick  soul_sand|soul_soil  stick
log    log    log          (any #logs, all three same slot tag)
```

3 sticks + 1 soul sand **or** soul soil + 3 `#logs` → 1 soul
campfire. Regular campfire swaps the centre for coal or charcoal.
Ingredients in tree today: `zc:stick`, `zc:soul_sand` (state 675),
`zc:soul_soil` (827), logs via `WOOD_SPECIES` descriptor. Blockers:
no shaped crafting, no `#logs` any-of group for recipes (planks group
exists; logs group does not), and the result item does not exist.
Bamboo block / mangrove roots must **not** satisfy the log slot
(not in `#logs`; pinned in `bamboo_block.md` / `mangrove_roots.md`).

### 1.7 Generation

No natural generation. Village campfires are the regular variant;
soul campfire is player-crafted only. No structure dependency.

## 2. Current ZaCraftntion state

- **Nothing landed.** No `zc:soul_campfire` key, state, item, tile, or
  recipe; `BUILTIN_COUNT` is 880 with no campfire rows. Faithful tiles
  exist in both clones (`soul_campfire_fire.png`,
  `soul_campfire_log_lit.png`, shared `campfire_log.png` for unlit;
  fire/log-lit are animated strips) but none are copied into either
  pack.
- **No block-entity store** anywhere (shared with chest/furnace/
  jukebox/vault): 4 slots + 4 timers + save round-trip have no home.
  Save v1 has no per-position data.
- **No use-on-block seam**: `try_place` in
  `crates/zc-sim/src/interaction.rs` hard-codes only the lever toggle;
  load-food / shovel-douse / flint-relight / sneak-bypass are
  inexpressible. No flint and steel or fire charge item either.
- **No food system**: `zc-items` has no hunger/saturation fields,
  bread is an inert material; there is no cooking/smelting table for
  the campfire to share with the (also absent) furnace.
- **No particle engine**: smoke column, signal height, bee calming
  all homeless; bees do not exist (`EntityKind` is pig/zombie/
  villager + drops).
- **No contact-damage / medium query**: entities take lava/void
  damage via hard-coded arms in `zc-entities`; there is no
  standing-on-block query (shared with magma hot floor, honey,
  soul sand, cobweb). Sneak state exists in sim input.
- **Shape**: `BlockShape` offers FullCube/Slab/NonFull/Cross only;
  NonFull is a single inset box with stretched UVs (torch/lantern/
  lever class). A log pile + fire plane needs the multi-box model
  wave with cropped UVs; extents tables are duplicated between
  meshing and physics and must move in lockstep.
- **Waterlogging**: only leaves/roots carry waterlogged states; the
  append-only allocation convention for new families is undecided.
  16 of the 32 states are the waterlogged half — allocating them is
  the same one-way bet as slab/stairs/door.
- **Emission per state** is representable today (each state is its
  own `BlockDef` with its own `emission`), so lit=10 / unlit=0 is
  data-only once rows exist. `signal_fire` derivation needs the
  immediate neighbour-update seam (delay-1 recompute is
  observable-wrong when the hay bale is placed/removed).
- Hay bale exists (state 686) for the signal-fire derivation;
  soul sand/soil, sticks, logs exist for the recipe.

## 3. Gap table

| # | Gap | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|---|
| 1 | Block entity: 4 cooking slots + timers + save | per-position BE | no BE store at all | **Blocker (identity)** |
| 2 | Use-on-block: load food, shovel douse, flint relight, sneak bypass | right-click dispatch | lever hard-code only | **Blocker (identity)** |
| 3 | Cooking table + food items/hunger | 600-tick food cooking | no smelting table, no hunger | **Blocker (identity)** |
| 4 | States/item/tiles/recipe rows | 32 states, stack 64, shaped recipe | absent; no shaped crafting, no `#logs` recipe group | High |
| 5 | Smoke particles + signal column | ~10 / ~24 block column, bee calming | no particles, no bees | High (visual identity) |
| 6 | Contact damage 2 HP/tick, sneak/Fire-Resist negation | standing-on query | hard-coded lava/void only | Medium |
| 7 | Multi-box log-pile model, item-on-logs rendering | cropped-UV boxes × 4 facings | stretched inset box class | Medium (visual) |
| 8 | Waterlogged half (16 states) + extinguish on inflow | waterlogged convention | undecided allocation bet | Medium |
| 9 | `signal_fire` derivation on hay-bale edit | immediate neighbour update | schedule-only `neighbor_changed` | Medium |
| 10 | Drop = soul soil, Silk = itself, spill contents | loot arm + spill channel | no rows; spill channel absent (shared containers) | Medium |
| 11 | Map colour / instrument / sound / exact extents / smoke heights | pinned values | `[verify]`, not guessed | Low |

## 4. Dependency-ordered plan

1. **Family descriptor first** (campfire + soul campfire as one
   table: emission 15/10, damage 1/2, centre ingredient, drop
   charcoal/soul soil, fire tile). Never clone the soul row from
   the regular one by copy-paste — every delta above is a trap.
2. **Rows**: 32 states × 2 blocks (or 16 dry states first if the
   waterlogging convention is still open — owner call, append-only),
   2 items, tiles copied + animated strips cropped, facing-toward-
   placer placement, lit-by-default, emission per state, drop arms
   (soul soil / charcoal), pin tests (emission split, drop split,
   no harvest gate).
3. **BE-lite store + save v2 section** (shared design with chest/
   furnace/jukebox; campfire is a small proving case: fixed 4 slots,
   no GUI). Spill-on-break through the shared container-spill channel.
4. **Use-on-block seam** (shared): held-item dispatch + sneak bypass;
   campfire arms = load cookable / shovel douse / flint-and-steel
   relight. Flint and steel + fire charge items land here.
5. **Cooking table**: one food-smelting table shared with furnace/
   smoker (campfire 600 ticks, furnace 200, smoker 100), raw/cooked
   food items; hunger system itself can lag but cooked outputs must
   exist as items.
6. **Per-tick active-BE ticking** for lit campfires only (timers,
   pop-out on finish); unlit pause semantics per `[verify]`.
7. **Immediate neighbour seam** for `signal_fire` derivation and
   water-inflow extinguish; waterlogged states if allocated.
8. **Contact damage** via the shared standing-on/medium query
   (magma/honey/soul-sand wave), sneak + Fire Resistance negation.
9. **Particles**: smoke column + signal height; bee calming when
   bees land. Audio crackle with the audio wave (original/licensed
   only, never Mojang samples).
10. **Multi-box model** in the geometry wave (log pile, fire plane,
    food items on logs by slot/facing); interim inset box only as a
    labelled deviation if rows land early.
11. **Recipe**: shaped crafting or a documented ingredient-count
    approximation (owner call, shared with all shaped recipes);
    `#logs` any-of group excluding bamboo/roots.

## 5. Owner questions

- Land the 32-state rows + recipe before the BE/cooking systems
  (creative decoration, labelled), or hold the whole family until
  cooking works? Recommendation: hold behaviour, rows may land with
  the geometry wave at the earliest.
- Waterlogged 16 states now (append-only bet) or dry 16 first?
- `--` criteria: recommended after cooking + douse/relight + signal
  smoke + contact damage + spill, with bees/piglin-repulsion as
  named deferrals.
- Shaped-recipe approximation vs waiting for the crafting grid
  (shared question; campfire shape is not inventory-legal 2×2).

## 6. Uncertainties flagged, not invented

Exact collision extents, map colour, instrument, sound type, smoke
column heights and bee radius, contact-damage cadence, timer
pause-vs-reset when doused, rain interaction, dispenser relight,
hopper refusal, piglin repulsion membership, pushed-campfire
contents behaviour. Each is `[verify]` against Wiki/decompiled data
before the corresponding wave; none blocks the row allocation.
