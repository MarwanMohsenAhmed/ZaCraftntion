# white_concrete_powder — deep analysis

Representative of the 16-colour concrete-powder family. The hardened
partner family already landed (`zc:white_concrete` … states 696–711,
1.8/1.8, pickaxe gate, dye map colours); the powder half is absent
entirely — no states, no items, no tiles — even though the gravity
schema already names it in comments (`zc-registry/src/lib.rs:266`,
`zc-behavior/src/lib.rs:492`). This is the classic trap block: the row
is trivial, the identity is the water-contact conversion, and landing
the row alone gives coloured sand that never hardens.

## 1. Minecraft spec (Java, dump-verified 26.1)

- One state per colour, no properties (`white_concrete_powder` block
  726, single state; family = 16 blocks / 16 states).
- Hardness 0.5, blast 0.5, shovel-fastest, hand harvests (no gate),
  self-drop, stack 64, opacity 15, emission 0, full cube.
- Sound group sand; map colour = dye colour (white 8, same table as
  concrete/wool); note-block instrument snare (sand family)
  [verify]; non-flammable; piston push normal; fuel 0.
- **Gravity**: falls like sand/gravel when unsupported, converting to
  a falling-block entity; breaks into its item on non-supporting
  occupants (torch, bottom slab), no loot roll.
- **Solidification** (the identity): powder touching water becomes the
  same-colour concrete instantly. Contact means an adjacent water
  cell (source or flowing) on any of the six faces — including water
  flowing onto/against it and powder placed against existing water.
  A falling powder entity that lands in/against water solidifies
  instead of resting as powder; powder falling *through* a water
  column converts on contact rather than sinking to the bottom as
  powder [verify exact falling-entity rule against decompiled
  `ConcretePowderBlock` / `FallingBlockEntity`]. Rain does **not**
  solidify it; a waterlogged neighbour's contained water does count
  in vanilla [verify]; cauldron water does not (no adjacency).
  Conversion is same-tick on the neighbour update, not a scheduled
  delay, and the water is not consumed.
- Recipe: 4 sand (sand or red sand) + 4 gravel + 1 dye → **8**
  powder of the dye colour. Shapeless. This is the only survival
  source; concrete itself has no recipe (powder + water only), so
  the landed concrete family is currently creative-only.
- Negatives to pin: not a beacon base, not fuel, powder never drops
  concrete (mining powder yields powder), concrete never reverts,
  lava contact does nothing special (burns/destroys as a normal
  block, no hardening), powder does not solidify from adjacent
  wet sponge/farmland moisture.

## 2. ZaCraftntion today

- Powder: nothing. No `zc:*_concrete_powder` key anywhere in
  registry/items/tiles; BLOCK-LIST lines 745–760 unmarked.
- Concrete: states 696–711, `ends_with("_concrete")` props arm
  (blast 1.8, map via `concrete_map_color`, stone sound, wood-tier
  pickaxe gate), block items, Faithful tiles. Note the arm pattern:
  `zc:white_concrete_powder` does **not** end with `_concrete`, so a
  naive powder row would silently fall to default props (blast 0,
  map 0) — the wave-23 silent-arm class. The powder arm must be
  explicit and ordered before/after deliberately.
- `concrete_map_color` matches exact `zc:<colour>_concrete` keys with
  a `_ => 29` wildcard (black). Powder keys would all map black if
  fed through it unchanged — reuse requires stripping the `_powder`
  suffix or a shared dye-colour table keyed by colour name (the wool
  table has the same wildcard hazard; three copies of the dye table
  now exist: wool, concrete, and the one powder would add — extract
  one `dye_map_color(colour)`).
- Gravity infrastructure is ready and schema-driven:
  `props.gravity` wakes via `update_delay`
  (`zc-behavior/src/lib.rs:492`), `step_falling` converts to a
  `FallingSpawn`, `zc-entities` runs the entity (0.04 gravity, 0.98
  drag) and emits `FallingLanded`/`FallingBroke`. Sand/gravel/red
  sand already ride this; powder needs only the flag.
- Water contact: **no seam**. `neighbor_changed` is schedule-only;
  nothing runs an immediate conversion on edit application. Fluid
  contact rules exist inside `fluid.rs` (lava/water → obsidian/
  cobblestone/stone) but only when the fluid itself ticks, and they
  only look at fluid neighbours, never at powder. Water flowing
  against powder would schedule the water, not convert the powder.
- Falling-entity landing: `tick_falling_block` lands in any
  replaceable cell (water is replaceable) and the root places the
  carried state — powder would come to rest *inside* water as powder,
  the exact observable wrongness. No water check exists in the
  landing path.
- Dyes: only `zc:yellow_dye` and `zc:red_dye` items exist; white dye
  (bone meal — item landed wave 27 as material, but bone meal is not
  white dye in Java; white dye comes from lily of the valley / bone
  meal crafting 1:1 [verify]) and the other 13 dyes are absent, so
  14 of 16 powder recipes cannot resolve today. Sand/red sand and
  gravel ingredients exist.
- Tiles: all 32 Faithful textures (`<colour>_concrete_powder.png`,
  both packs) verified present in the sparse clones; none bundled.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/items/tiles | 16/16/16 | 0/0/0 | blocker (absent) |
| Gravity fall + item-break | yes | engine ready, flag unset | trivial once row lands |
| Water-contact solidify (placed) | instant, 6 faces | no seam | **identity blocker** |
| Falling into/through water | solidifies | rests as powder in water | **identity blocker** |
| Recipe 4+4+dye → 8 | shapeless | 2/16 dyes exist | high (survival source) |
| Map colour | dye table | wildcard-black trap | medium (silent wrong) |
| Props arm | 0.5/0.5 shovel sand-sound | default-props trap | medium (silent wrong) |
| Instrument | snare [verify] | no instrument field | deferred (shared) |
| Rain/waterlogged negatives | rain no, waterlogged yes [verify] | n/a | pin before coding |

## 4. Plan (dependency-ordered)

1. **Descriptor + rows**: colour table shared with concrete
   (colour → powder state, concrete state, dye key, map colour);
   16 powder states appended, `opaque_cube(0.5, Shovel)`, explicit
   props arm (`gravity = true`, blast 0.5, sand sound, map from the
   shared dye table — extract `dye_map_color` and delete the wool/
   concrete copies in the same commit), 16 block items, 16 tiles
   both packs. Pin tests: every powder state has gravity + blast
   0.5 + non-black map except black (extends the opaque-cube guard).
2. **Solidify seam**: immediate conversion at edit application —
   when a powder cell is placed/updated with a water neighbour, or
   water appears adjacent to powder, rewrite powder → same-colour
   concrete in the same tick. This is the shared immediate
   neighbour-update seam (sponge/dispenser/note/bed/rail); powder is
   its cheapest proving case (single-cell, no BE, no spill). A
   delay-1 scheduled conversion is observable-wrong (powder visible
   for a tick, gravity may convert it first) and must be labelled a
   deviation if shipped interim.
3. **Falling conversion**: in the landing path (root applying
   `FallingLanded`, or `tick_falling_block` itself), if the landing
   cell or any face neighbour is water, place concrete instead of
   powder; falling through a water column converts at first water
   contact cell [verify exact cell]. Keep the rule in one function
   shared with step 2 (`solidify_if_wet(pos)`).
4. **Recipes + dyes**: 4 sand/red-sand + 4 gravel + dye → 8, per
   colour; land the missing dye items with their sources as they
   become available (white dye from lily of the valley, already a
   landed flower; bone meal → white dye). Recipes whose dye has no
   source yet still register (creative/crafting-table correctness),
   documented as source-deferred.
5. **Tests**: placed-against-water converts same tick; water flowing
   onto powder converts; powder dropped into a pool lands as
   concrete; powder beside lava stays powder; rain (when weather
   exists) does not convert; mining powder drops powder; recipe
   yields 8; gravity stack collapses like sand.

## 5. Architecture blockers / owner questions

- Immediate-update seam timing (shared decision): powder is the
  recommended first consumer, but if the seam waits, powder should
  wait with it rather than landing as inert coloured sand — or land
  with a labelled delay-1 deviation. Owner call.
- Dye family scope: land all 16 dye items + sources in this wave
  (flowers already landed cover several) vs powder rows + 2 working
  recipes only.
- `--` criteria: recommended only after solidify (placed + falling)
  + recipe + gravity tests; the row alone earns `-` (studied), not
  `--`.
- Uncertainties flagged `[verify]`: falling-through-water exact
  cell, waterlogged-neighbour contact, white-dye bone-meal recipe,
  snare instrument. None invented; check decompiled/Wiki before
  coding those four.
