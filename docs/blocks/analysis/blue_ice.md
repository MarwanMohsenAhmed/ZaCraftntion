# blue_ice — deep analysis

## Headline

Blue ice already landed (state **824**, tile present in both Faithful packs,
stack-64 block item) and its static cube row is nearly exact — but its
identity, being the slipperiest block in Minecraft, is entirely absent: the
`friction` props field exists and is even set, yet **nothing in movement,
physics, or entities ever reads it**, and the value landed (0.98) is packed
ice's, not blue ice's (0.989). It is currently a blue cube that walks exactly
like stone.

## Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki for semantics)

- Single state, opaque full cube, `filterLight 15`, emission 0.
- Hardness **2.8**, blast resistance **2.8** (much harder than ice/packed
  ice at 0.5/0.5 — the clone trap of this family).
- Pickaxe is fastest but there is **no harvest gate**: any tool breaks it;
  the drop rule is enchantment-based, not tier-based — **Silk Touch on any
  tool** drops the block, anything else drops **nothing** (and no water,
  unlike plain ice melting into water in some contexts).
- **Slipperiness 0.989**, vs 0.98 for ice and packed ice and 0.6 default.
  This is the identity: entities slide, items in water currents over blue
  ice move faster, and boats reach ~72.73 m/s vs ~40 m/s on ice/packed ice.
- Map colour **5 ICE** (shared with ice/packed ice).
- Does **not melt** near light sources (packed ice shares this; plain ice
  does not).
- Crafting: **9 packed ice → 1 blue ice** (3×3, table). One-way: not a
  storage block, never crafts back. Full chain cost 81 ice.
- Basalt generator: flowing lava entering a space **above soul soil and
  horizontally adjacent to blue ice** forms basalt instead of
  cobblestone/stone. Soul *sand* does not substitute.
- Generation: underside of icebergs and large arches in frozen ocean
  biomes, piles in some snowy village houses and ancient cities; wandering
  trader sells 1 for 6 emeralds.
- Fully solid: supports placement on top, conducts redstone like a normal
  opaque cube, spawnable surface.
- Note-block instrument: chime `[verify]` — unrepresentable today (no
  `instrument` field, shared blocker).
- Future-version note: a "brittle ice" interaction (water beside blue ice)
  is reported in post-26.1 test builds; it is **not** in the 26.1 dump or
  BLOCK-LIST and must not be implemented from this analysis.

## Current ZaCraftntion behaviour

- State 824 `zc:blue_ice`, `opaque_cube(..., 2.8, ToolTag::Pickaxe)` in
  `crates/zc-registry/src/builtin.rs`; props arm sets blast 2.8, map colour
  **8**, Glass sound, `drop = None` (silk-only intent), `friction = 0.98`.
- Faithful `blue_ice` tile bundled in faithful-32x and faithful-64x;
  block item row exists in `crates/zc-items`.
- `BlockProps.friction` is documented in `crates/zc-registry/src/lib.rs`
  ("0.6 default; ice 0.98, slime 0.8") but a workspace-wide search shows
  **no consumer**: `zc-sim/src/movement.rs` damps ground velocity with the
  constant `GROUND_FRICTION = 12.0` regardless of the block underfoot, and
  entities/items have no ground-block query at all. Ice (826) and packed
  ice (823) have the same dead field.
- No crafting recipe for blue ice, and none for packed ice either
  (9 ice → packed ice also missing), so the whole 81-ice chain is absent
  even though all three block items exist.
- No Silk Touch anywhere, so `drop = None` currently means
  survival-unobtainable by mining, with no recipe fallback: creative/give
  only.
- No basalt-generator rule: `zc-behavior` fluid contact knows
  cobblestone/obsidian/stone only; soul soil does not exist yet (soul sand
  landed, and must not be wired as a substitute).
- No frozen-ocean/iceberg generation, no boats, no wandering trader.

## Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Slipperiness value | 0.989 | 0.98 (packed ice's) | data bug, XS |
| Slipperiness effect | entities/items/boats slide | field never read; walks like stone | **identity missing** |
| Map colour | 5 ICE | 8 | data bug, XS (ice/packed likely same) |
| Hardness/blast | 2.8/2.8 | 2.8/2.8 | exact |
| Opacity/emission | opaque, 0 | opaque, 0 | exact |
| Drop | silk-only self-drop | none, no silk system | shared enchantment gap |
| Recipe | 9 packed → 1, one-way | absent (packed recipe too) | landable today |
| Basalt generator | lava + soul soil + blue ice | absent; soul soil absent | fluid-rule wave |
| Generation | icebergs/frozen ocean | absent | biome wave |
| Boat speed | 72.73 m/s | no boats | entity wave |
| Sound | glass-type `[verify dedicated]` | Glass | probably exact |
| Instrument | chime `[verify]` | no field | shared |

## Dependency-ordered plan

1. **XS data pass (now):** friction 0.98 → **0.989**, map colour 8 → **5**
   (audit ice 826 and packed ice 823 in the same pass — same arm shape,
   likely same wrong 8), pin tests naming all three. Add both recipes:
   9 ice → packed ice and 9 packed ice → blue ice, `needs_table: true`,
   and pin the one-way negative (no reverse recipe in a storage sweep).
2. **Ground-friction consumer (the identity):** movement must query the
   block under the entity and derive damping/acceleration from
   `props.friction` instead of the flat `GROUND_FRICTION` constant. This is
   a schema-consumption fix, not new data: the field already exists for
   ice/packed/blue (and slime later). Decide the mapping from Minecraft's
   per-tick slipperiness model to our continuous damping once, in
   `zc-physics` constants, with tests: stopping distance on blue > packed
   > stone, and walk equilibrium unchanged on default 0.6. Apply to player
   first, then mobs and item drops (items sliding on ice is observable in
   farms); boats inherit it when they exist.
3. **Silk Touch** with the enchantment wave: self-drop for the whole ice
   family; until then blue ice is recipe-only in survival once step 1
   lands, which matches Minecraft's renewable route.
4. **Basalt generator** with soul soil + fluid-contact precedence: lava
   flowing into a cell above soul soil beside blue ice → basalt, checked
   before the cobblestone rule; pin soul-sand and packed-ice negatives.
5. **Generation** with frozen ocean/icebergs; do not fake with overworld
   scatter. Wandering-trader trade with the trading system.

## Owner questions

- `--` criteria: recommended after steps 1–2 (data + actual sliding) plus
  recipe, not held for icebergs/boats; the block's identity is the slide,
  not its source.
- Friction model: match Minecraft's discrete slipperiness arithmetic
  exactly, or keep our continuous damping tuned to the same stopping
  distances? Affects every slippery block (ice family, slime) at once.
