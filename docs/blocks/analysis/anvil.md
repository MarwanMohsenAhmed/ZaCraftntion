# Anvil — deep analysis

Block: `minecraft:anvil` (family: `anvil`, `chipped_anvil`,
`damaged_anvil` — three separate blocks, one per damage stage).
ZaCraftntion: **absent entirely** — no state, item, tile, recipe,
screen, or behaviour arm names it (`grep -rin anvil crates/` finds
only three doc comments anticipating it: `zc-registry` gravity field,
`zc-behavior` falling notes). `docs/blocks/BLOCK-LIST.md` lines
486–488 list all three stages unmarked. Allocation needed, counts
only, no ids claimed: **12 states (4 per stage) / 3 items / 4 tiles**
(one shared side tile `anvil.png` + one top tile per stage:
`anvil_top`, `chipped_anvil_top`, `damaged_anvil_top` — all four
verified present in both Faithful clones f32 + f64, none bundled).

Headline: the anvil is **three identities stacked**: (1) a gravity
block that falls and *damages entities it lands on*, (2) a
multi-box model (base plate + waist + top slab) rotated by facing —
not a cube, and (3) the enchantment/repair/rename workstation whose
entire menu identity sits on per-stack enchantment data + XP levels,
neither of which exists. The falling half is unusually close:
`props.gravity` + the falling-block entity already work for
sand/gravel/powder, so a placed anvil would fall correctly the day
its row lands. The workstation half is the same hard wall as
grindstone/enchanting. Landing an inert full cube would fake parity
in exactly the class the owner flagged for candle/lever (2026-12-26).

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **12 states family-wide**: each stage block has `facing` ∈
  {north, south, west, east} only. Dump: 26.1 blocks 467/468/469,
  states 11195–11198 / 11199–11202 / 11203–11206; 1.21.11 blocks
  465/466/467, states 10993–11104 area. Identical rows in both
  versions. No waterlogged state (Java), no `damage` property —
  damage stage is *which block it is*, so degradation is a block
  swap preserving `facing`.
- **Static row** (all three stages identical): hardness 5.0, blast
  resistance **1200.0** (obsidian class — TNT-proof in practice),
  stack 64, emission 0, `filterLight` 0 (non-opaque model, light
  passes around the waist), drops itself (stage preserved — a mined
  damaged anvil drops a damaged anvil item). Map colour iron-grey
  `[verify id]`, dedicated anvil sound group (place/break/use/land
  clang), note-block instrument iron xylophone `[verify]` (no
  `instrument` field exists yet — shared gap).
- **Tool**: pickaxe-fastest (`mineable/pickaxe`) **with harvest
  gate** — dump `harvestTools` lists all seven pickaxes (wooden
  through netherite, golden included), so any pickaxe drops it and
  hand/other tools drop nothing. Clone trap: do not copy the
  crafting-table/workstation axe-no-gate row; this is the grindstone
  class (pickaxe + gate), hardness 5.0 not 2.0.
- **Placement**: `facing` is horizontal, derived from the placer's
  look direction (long axis of the top slab runs perpendicular to
  facing `[verify exact convention]`). Needs **no support to place
  against a wall** but is gravity-affected: placed with air (or any
  non-supporting block) below, it immediately converts to a falling
  entity. Piston push/pull normal `[verify]` — pushed off a ledge
  it then falls.
- **Model**: multi-box union, rotated per `facing` — a wide thin
  base plate, a narrower waist, and a full-width top slab whose
  long axis overhangs on two sides. Collision/outline is that
  union, not a full cube: you can stand in the corner notch beside
  the waist, and the top face is not a full 1×1 support surface.
  Exact box extents must come from the Mojang model, not be guessed
  `[verify]`. Tiles: side texture on base/waist/top sides, stage
  top texture on the slab top, cropped UVs per box.
- **Falling + landing damage** (identity #1): unsupported → falling
  entity (gravity 0.04 b/t², drag 0.98 — same integrator we have).
  On landing it damages entities it hits: **2 HP per block fallen,
  capped at 40 HP** `[verify rounding/helmet reduction]`, so a
  ~10-block drop kills an unarmoured player/mob; the classic anvil
  trap. Landing also risks **degrading the anvil itself**: chance
  grows with fall distance (~5% per block beyond the first
  `[verify formula]`), stage advances anvil → chipped → damaged →
  destroyed (no drop). Short falls (1 block) never degrade.
- **Use — menu** (identity #2): right-click opens a two-input +
  name-field + output menu. Inputs live in the open menu, not a
  block entity; closing returns them (dropped if inventory full).
  Hoppers/comparators read nothing. Three operations:
  - **Rename**: type a name, cost **1 XP level** (plus prior-work
    penalty, below). Renamed items keep the name through repair.
    Name tags are the alternative route (item absent here too).
  - **Repair with material**: damaged tool/armour + its repair
    material (iron ingot for iron gear, etc.) — each unit restores
    **25% of max durability**, cost 1 level per unit (+1 more if
    also renaming in the same operation `[verify]`).
  - **Combine two items** (same type, or item + enchanted book):
    durability sums + **12% of max** bonus (contrast grindstone
    5%, which strips enchantments; anvil keeps them). Enchantments
    merge: higher level wins, equal levels below max bump +1,
    incompatible enchantments (e.g. Sharpness vs Smite) are dropped
    from the second item. Book application adds/upgrades
    enchantments the same way. Cost in levels scales with the
    enchantments involved `[verify exact cost table]`.
- **Prior-work penalty** (hidden identity): every anvil operation
  raises the item's repair cost — penalty sequence 0, 1, 3, 7, 15,
  31… (doubles +1), added to the next operation's level cost. At
  **≥ 40 levels total the operation is refused** ("Too Expensive!")
  in Survival; Creative bypasses. Grindstone resets the penalty —
  the two blocks are one economy (see grindstone.md).
- **Degradation on use**: each completed operation has a **12%
  chance** to advance the stage (anvil → chipped → damaged →
  break with a clang, no drop). Expected lifetime ≈ 25 uses.
  Creative use never degrades `[verify]`.
- **Recipe**: 3 iron blocks (top row) + 1 iron ingot (centre) +
  3 iron ingots (bottom row) = **31 iron ingots** total, shaped,
  crafting table. Only the pristine stage is craftable; chipped/
  damaged are degradation products (also obtainable in Creative).
  Iron block + ingot both exist here, so feedstock is *not* blocked
  — only shaped crafting is.
- **Generation**: village weaponsmith houses, woodland mansion
  forge room, trail ruins `[verify list]`; random stage in some
  structures `[verify]`. **Not a job site** (that is the grindstone
  for weaponsmiths) — negative pinned, do not clone.
- **Negatives pinned**: not flammable, not fuel, no redstone
  output, no waterlogging, silk touch irrelevant (self-drop with
  any pickaxe, stage preserved), cannot be repaired back a stage
  (no iron-feeding heal — replacement only), falling anvil does
  not break blocks it lands on (it lands or breaks into item form
  on non-support, per falling-block rules; stage preserved in item
  form `[verify]`).

## 2. ZaCraftntion today

- Nothing: no states/items/tiles/recipe/screen. Registry is at
  927 states at time of writing; family would append 12 states +
  3 items + 4 tiles (counts only).
- **Falling engine ready**: `BlockProps.gravity`
  (`crates/zc-registry/src/lib.rs:269`, doc comment already names
  anvil), `zc-behavior/src/falling.rs` converts unsupported gravity
  blocks to `FallingSpawn`, `zc-entities` `tick_falling_block`
  integrates 0.04/0.98 and lands/breaks-into-item. A gravity-flagged
  anvil row falls and lands correctly with zero new engine code.
  Missing only: **landing damage to entities** (falling entity
  never queries entities in its path/landing cell; behaviour
  cannot see entities at all — shared entity-contact seam with
  pressure plates/tripwire) and **fall-degradation stage swap**
  (landing outcome carries the state verbatim; no per-block
  on-land hook, no seeded roll at landing).
- **No multi-box model geometry**: shapes are
  Empty/FullCube/SlabBottom/SlabTop/NonFull/Cross
  (`crates/zc-registry/src/lib.rs:132`); NonFull is a single inset
  box with stretched UVs, duplicated in meshing/physics extents.
  An anvil rendered that way is the lever/candle approximation the
  owner already rejected visually, and its collision notch and
  non-full top support would both be wrong. Facing rotation of a
  model also does not exist (logs rotate tiles by axis only).
- **No per-stack enchantment data**: `ItemStack` is
  `{item, count, damage}` (`crates/zc-items/src/lib.rs:809`) — no
  enchantments, custom name, or prior-work penalty can live on any
  item. Same hard wall as banner/shulker/grindstone. Tool
  `damage`/durability exists, so material-repair arithmetic has
  data; armour and swords do not exist yet, so the repairable set
  is tools only.
- **No XP system**: no orb entity, level curve, HUD, or level
  balance to charge 1–39 levels against. Every anvil operation is
  priced in levels; without XP the menu cannot charge anything.
- **No use-on-block seam**: `try_place` in
  `crates/zc-sim/src/interaction.rs:70` hard-codes the lever toggle
  before hotbar validation; no generic menu dispatch, no
  sneak-bypass, no workstation screens in `zc-ui`. Crafting is
  one-key `craft_first`, no shaped patterns — the 31-ingot recipe
  can only land as an ingredient-count approximation (labelled
  deviation, owner call) or wait for the grid.
- **Placement facing** exists in pieces: pistons/command blocks
  take facing from look in `try_place`; anvil needs the same arm
  (horizontal-only, stage preserved from item).

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/items/tiles | 12 / 3 / 4 | absent | XS data |
| Static row | 5.0 / 1200, pickaxe gate | n/a (absent) | XS pin |
| Model/collision | 3-box union × 4 rotations | single-box shapes only | identity (visual) |
| Placement facing | horizontal from placer | piston arm reusable | S |
| Gravity fall/land | falling entity, item-break | **engine ready** | XS flag |
| Landing entity damage | 2 HP/block, cap 40 | no entity-contact seam | **identity** |
| Fall degradation | chance ∝ fall distance | no on-land hook/roll | S |
| Use degradation | 12%/op, ~25 uses | no menu to trigger | S (after menu) |
| Rename | 1 level, name persists | no name field, no XP | **identity** |
| Material repair | 25%/unit, 1 level/unit | durability data only | **identity** |
| Combine/book merge | +12%, enchant merge rules | no enchantment data | **identity** |
| Prior-work penalty | 0,1,3,7,15,31; cap 40 | no penalty field, no XP | hidden identity |
| Menu | 2 inputs + name + output | no workstation screens | M |
| Recipe | 3 blocks + 4 ingots shaped | feedstock ready, no shaped | S |
| Generation | weaponsmith/mansion/ruins | no structures | deferred |

## 4. Plan (dependency-ordered)

1. **XS family row** (creative-only, labelled): 12 states, 3 items,
   4 Faithful tiles, hardness 5.0/blast 1200, pickaxe gate,
   `gravity: true`, `filterLight` 0, facing-from-look placement
   beside the piston arm. Falls/lands correctly day one. Interim
   NonFull inset box only if owner accepts the approximation class;
   otherwise hold render until step 2 (data can still land).
2. **Multi-box model wave** (shared stairs/door/ladder/lever/
   candle/grindstone): per-block sub-boxes, cropped UVs, facing
   rotation, one extents table for meshing/physics/raycast.
   Anvil extents pinned from Mojang model `[verify]`.
3. **Landing damage + fall degradation**: entity-contact query at
   falling-entity landing (shared pressure-plate/tripwire seam),
   damage = min(2 × fall distance, 40) `[verify formula]`, seeded
   degradation roll swapping stage state on land. Acceptance pins:
   1-block fall = no damage/no degrade; 10-block = 20 HP; damaged
   stage + degrade roll = destroyed, no drop.
4. **Use-on-block + menu seam** (shared furnace/chest/grindstone/
   loom): generic dispatch with sneak-bypass, workstation screen,
   menu-held inputs with spill-on-close, no BE needed.
5. **Per-stack payload** (shared banner/shulker/enchanting):
   enchantment list, custom name, prior-work penalty on
   `ItemStack` + save format.
6. **XP core** (shared ores/sculk/furnace/grindstone): orb, level
   curve, HUD, save; anvil charges levels, grindstone refunds.
7. **Anvil logic** as pure function in `zc-items` (inputs + name →
   output + level cost), unit-tested without UI: rename cost,
   25%/unit repair, +12% combine, enchant merge/incompatibility,
   penalty doubling, 40-level refusal, 12% use-degradation roll
   (seeded) applied to the block stage on take-output.
8. **Recipe**: shaped crafting, or ingredient-count approximation
   (3 iron blocks + 4 ingots) as labelled deviation — owner call,
   same standing question as grindstone/creaking heart.
9. **Generation**: with structures; not a `--` blocker.

## 5. Owner questions / `--` criteria

- Land the creative-only family row now (falls correctly, inset-box
  look) or hold until multi-box geometry? Note the fall/landing
  half is real behaviour, not inert — this is a stronger "land
  early" case than grindstone, but the look is the rejected class.
- Landing-damage queue: entity-contact seam is shared with
  pressure plates/tripwire/big dripleaf — does anvil trap damage
  jump that queue, or wait its turn?
- Shaped-recipe approximation vs waiting for the crafting grid —
  same standing question as other shaped recipes.
- `--` recommended only after menu operations (rename/repair/
  combine + penalty + 40 cap) work end-to-end in Survival with XP
  charging, use-degradation, landing damage, and a craftable
  recipe; generation explicitly not required. A falling-only anvil
  is half the block and must not earn `--`.
- Uncertainties flagged, not invented: exact model extents, facing
  convention, map colour id, instrument, landing-damage rounding/
  helmet interaction, fall-degradation formula, combine cost
  table, rename+repair combined cost, Creative degradation,
  generation list/stages, piston pushability, item-break stage
  preservation.
