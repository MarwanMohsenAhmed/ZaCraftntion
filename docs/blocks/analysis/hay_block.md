# Hay bale (`hay_block`) — deep analysis

Scope: Java Edition behaviour, checked against the local PrismarineJS
minecraft-data dumps for 26.1 and 1.21.11 and the Minecraft Wiki.
ZaCraftntion state **686** is the landed row. This file is analysis
only; it claims no new state ids.

## Headline

The static cube is mostly right — hardness/blast 0.5/0.5, opaque,
map colour 18, grass sound, ignite/burn odds 60/20, Faithful
top/side tiles, stack-64 item, and the 9-wheat recipe all landed.
But the block's identity is missing: Minecraft has **three axis
states** and ZaCraftntion has one vertical-only state; the hoe is
not registered as the fast tool; the reverse recipe (bale → 9
wheat) is absent; and the signature **80% fall-damage reduction**
does not exist anywhere — the player takes no fall damage at all
yet, and mob fall damage ignores the landing block. Campfire signal
smoke, composting (85%), banjo instrument, target/straw-bed
recipes, animal feeding, and village generation are all consumers
that do not exist yet.

## 1. Minecraft specification

### Identity and states

- Block/item id `minecraft:hay_block`, display name "Hay Bale"
  (Canadian English "Straw Bale"). Dump-verified identical in
  26.1 (block 537, states 12893–12895) and 1.21.11 (block 535,
  states 12691–12693).
- One property: `axis` ∈ {x, y, z}, default **y**. Placement
  follows the clicked face exactly like a log: clicking a
  top/bottom face gives axis y, east/west faces axis x,
  north/south faces axis z. There is no six-sided "wood" variant.
- Full opaque cube: collision, outline, and targeting are the
  whole cell in every axis. Light filter 15, emission 0.
- Item form stacks to 64; mining any axis drops the one item.

### Mining and drops

- Hardness 0.5, blast resistance 0.5.
- Preferred tool is the **hoe** (`mineable/hoe`), but there is no
  harvest gate: hand and every wrong tool still drop the bale,
  only slower. Wiki breaking times: hand 0.75 s, wooden hoe
  0.4 s, stone 0.2 s, iron 0.15 s, diamond/netherite/golden
  0.1 s. (Copper hoe 0.15 s exists in newer versions; ZaCraftntion
  has no copper tools.)
- No Silk Touch/Fortune distinction: always itself.

### Crafting

- 9 wheat filling the 3×3 grid → 1 hay bale (table required).
- 1 hay bale anywhere in the grid → **9 wheat** (inventory-legal,
  shapeless). This is the storage contract: a stack of 64 bales
  is 576 wheat = 192 bread.
- Ingredient for: target block (bale centred, 4 redstone dust on
  the cardinal sides) and straw bed (3 bales in a row → 4 straw
  beds; newer-version block, verify against the target version
  before landing).

### Fall damage (the signature behaviour)

- Landing on a hay bale multiplies fall damage by **0.2** before
  enchantment/effect reductions. With the Java base formula
  `floor((fall_distance − safe_distance) × multiplier)` and a
  player safe distance of 3, damage is
  `floor((distance − 3) × 0.2)` HP.
- Wiki examples (no enchantments/effects): 8–12 blocks → 1 HP,
  13–17 → 2 HP, 98–102 → 19 HP, 103–107 → 20 HP (lethal from
  full health), 118–123 → 23 HP. A 100-block drop onto hay is
  survivable at full health; ~120 needs absorption hearts.
- It cushions, never cancels (unlike slime/water) and never
  bounces. Stacking bales does not compound the reduction; only
  the landing surface matters. Landing on the bale's edge counts
  (fixed in Java 1.20-era snapshots).
- Applies to entities generally, not only players (mobs landing
  on hay take the reduced damage too), subject to each entity's
  own safe-fall distance/multiplier rules.

### Fire

- Flammable: ignite odds **60**, burn odds **20** (catches easily,
  burns away at planks speed).
- Does **not** catch fire from lava (lava-ignition negative; this
  is the same class as azalea leaves/flowers — spread-flammable
  but not lava-flammable).

### Consumers and interactions

- **Campfire signal fire:** a campfire directly on top of a hay
  bale raises its smoke column from 10 to **25 blocks**. The bale
  is not consumed.
- **Composter:** 85% chance to raise compost level by 1
  (deliberately inefficient vs composting the 9 wheat directly).
- **Note block:** instrument is **banjo** when the bale is under
  the note block.
- **Animal feeding:** fed to horses, donkeys, mules, and llamas:
  heals up to 10 hearts (20 HP), speeds foal growth by 3 minutes
  and baby-llama growth by 90 seconds, and both leads and breeds
  llamas. (Java bug, recorded not required: hostile/ridden
  skeleton horses can also be fed.)
- **Map colour** 18 `COLOR_YELLOW`; **sound type** grass.
- **Generation:** piles and interiors in plains villages (houses,
  animal pens, farms, meeting points), less often savanna/desert
  villages, under some taiga-village campfires, as
  targets/scarecrows in pillager outposts, and in abandoned
  camps. Axis varies with the structure piece.
- Wandering traders occasionally buy one bale for one emerald
  (33% trade presence) — trade-system scope, recorded only.
- Not fuel, not edible by players, no redstone emission, normal
  piston push reaction. Sulfur-cube archetype "Fast Flat" is
  newer-version metadata, out of scope until that mob exists.

## 2. ZaCraftntion today

Landed in wave 27 (registry 681 → 688):

- `HAY_BLOCK = 686`, `opaque_cube("zc:hay_block", 0.5, ToolTag::None)`
  in `crates/zc-registry/src/builtin.rs`. Props arm sets blast
  0.5, map 18, `SoundGroup::Grass`, ignite 60 / burn 20 — all
  exact. Opacity/emission/shape/collision come from the opaque
  cube helper and are exact.
- Tiles 221/222 (`hay_block_top`, `hay_block_side`) in both
  Faithful packs; `tile_for_face` puts top on Up/Down and side
  elsewhere — correct **only for axis y**, which is the only
  state that exists.
- Item row `block_item("zc:hay_block", HAY_BLOCK)` (stack 64 by
  the item defaults) and recipe 9 wheat → bale, `needs_table:
  true`. Wheat itself exists (crop ages 658–665, wheat item,
  bread), so the storage loop is half-closed.
- No test names hay anywhere in the workspace.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States | axis x/y/z (3) | one state, vertical only | High — visible in every barn build |
| Placement | clicked face picks axis (log rule) | always vertical; side clicks wrong | High |
| Side-face UV | side texture rotates with axis | fixed orientation; lying bale would show stripes wrong even if states existed (shared lying-log UV-rotation gap) | Medium |
| Fast tool | hoe, no harvest gate | `ToolTag::None`: hoe gives no speed bonus | Medium, XS fix |
| Reverse recipe | bale → 9 wheat, inventory-legal | absent; wheat goes in, never comes out | High, XS fix |
| Fall damage | ×0.2 on landing, players + mobs | player fall damage does not exist; mob `compute_fall_damage` has no landing-block input | High — signature behaviour |
| Fire | 60/20, no lava ignition | odds landed; no fire engine, no `catches_from_lava` bit in `BlockProps` | Deferred with fire wave |
| Campfire smoke | 10 → 25 blocks over hay | no campfire block/particles | Deferred |
| Compost | 85% | no composter; no item-side compost authority | Deferred |
| Instrument | banjo | no `instrument` field on `BlockProps` (shared note-block gap) | Deferred |
| Target / straw bed | recipes exist | neither block exists | Deferred |
| Feeding | heal/grow/breed horses + llamas | no such entities, no use-on-entity seam | Deferred |
| Generation | villages/outposts/camps | no structures; terrain scatters no hay | Deferred |
| Trades | wandering trader buys bale | no villagers/trades | Deferred |

## 4. Plan (dependency order)

1. **XS data pass (no new systems):**
   - Change the def tool to `ToolTag::Hoe`, keep
     `requires_correct_tool = false`. Pin mining ticks: hand
     `ceil(0.5×30/1) = 15`, wooden hoe `ceil(15/2) = 8`, stone
     hoe 4, iron hoe 3, diamond hoe 2, golden hoe 2 — verify
     against the items engine formula when landing.
   - Add reverse recipe bale → 9 wheat, `needs_table: false`.
     Guard against recipe-priority collision with the 9-wheat
     forward recipe (different ingredient sets, should be safe;
     assert both resolve).
2. **Axis states:** append two states for axis x and z, keeping
   686 as axis y (append-only; item/default unchanged). Keys
   follow the log convention (`zc:hay_block/axis_x` etc. — exact
   key spelling is the parent's allocation call, shared with
   bone_block/purpur_pillar which have the same hole). Add a
   small `hay_axis(state) -> Option<u8>`-style helper or,
   better, generalise an axis-block descriptor shared by hay,
   bone block, purpur/quartz pillars, and logs' axis handling.
3. **Placement:** extend the existing log arm in
   `crates/zc-sim/src/interaction.rs` (`log_family(place_id)`)
   so axis blocks take the axis from the clicked face with the
   same mapping (Up/Down→y, East/West→x, South/North→z).
4. **Meshing:** `tile_for_face` selects end tile on the two axis
   faces, side tile elsewhere. Correct stripe direction on the
   side faces of a lying bale needs mesher UV rotation — the
   same missing primitive as lying logs; land tile selection
   first and label stripe orientation a known approximation, or
   land both together if the UV-rotation wave is scheduled.
   Zero new tiles either way.
5. **Fall-damage surface seam (the real work):**
   - Add a landing-surface query: given the entity AABB and the
     block(s) directly under its feet at landing, return the
     fall-damage multiplier. Schema home: a
     `fall_damage_multiplier: f32` field on `BlockProps`
     (default 1.0, hay 0.2; bed later needs distance-halving,
     which is a different shape — decide whether one field plus
     a bed special case, or a small enum, before beds land).
   - `zc-entities`: thread the multiplier into
     `compute_fall_damage` / the landing branch in
     `physics.rs`, which today computes from distance and impact
     speed only and never looks at the landing block. Note the
     current formula also has an impact-speed threshold
     (12 b/s) that Java does not use for the base rule — flag
     for the fall-damage parity pass, do not silently keep.
   - Player: `zc-sim` reports `landed` but tracks no fall
     distance and the viewer applies no fall damage. Player fall
     damage (distance tracking, safe distance 3, hay ×0.2,
     death/respawn) is its own small wave; hay is its first
     surface consumer and should be in its test matrix.
   - Edge landing: the surface query must sample the blocks
     under the AABB footprint, not only the centre cell, so
     landing half-on a bale still cushions (Java behaviour).
6. **Deferred consumers, recorded so they are not reinvented:**
   campfire signal smoke (25 vs 10), compost 85% (item-side
   authority when the composter lands), banjo instrument field,
   target recipe (4 redstone dust + bale), straw bed (verify
   version scope), horse/llama feeding numbers above, village/
   outpost generation with per-piece axis, wandering-trader
   trade. Fire wave must honour the lava-ignition negative via
   the shared `catches_from_lava` bit.

## 5. Test pins for the landing wave

- Registry: three axis states resolve, item/default is axis y,
  hoe is fast tool with no gate, hand still drops.
- Placement matrix: six clicked faces → y/y/x/x/z/z.
- Recipes: 9 wheat → bale at a table; bale → 9 wheat without
  one; round-trip conserves wheat count.
- Fall table (player, no enchantments): 7 blocks → 0 HP,
  8 → 1, 12 → 1, 13 → 2, 102 → 19, 103 → 20 on hay; same
  heights on stone for contrast; mob landing on hay reduced;
  edge-of-bale landing cushioned; stacked bales do not compound.
- Meshing: end tile on axis faces for all three axes (stripe
  rotation asserted only if UV rotation lands).

## 6. Owner questions

1. Axis descriptor: generalise one axis-block table now (hay,
   bone block, purpur/quartz pillars) or hay-only rows and
   refactor when pillars land?
2. Fall-damage schema: `fall_damage_multiplier` field now, with
   bed distance-halving handled separately later — or design
   both shapes together before either lands?
3. `--` criteria: recommended held until axis states + hoe +
   reverse recipe + fall cushion (player and mob) land; the
   deferred consumers (campfire/composter/instrument/feeding/
   generation) are other blocks' waves and should not block it
   forever, but that is Marwan's call.

## Sources

- Local dumps: `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json`
  and `.../1.21.11/blocks.json` (states, hardness, resistance,
  material, drops), matching `items.json` (stack 64).
- Minecraft Wiki, "Hay Bale" (breaking times, fall table,
  campfire smoke 25, compost 85%, banjo, feeding, generation,
  flammable 60, no lava ignition, map colour 18).
- Tree: `crates/zc-registry/src/builtin.rs` (state 686, props
  arm), `crates/zc-meshing/src/tiles.rs` (tiles 221/222),
  `crates/zc-items/src/lib.rs` (item + forward recipe),
  `crates/zc-entities/src/physics.rs` (`compute_fall_damage`),
  `crates/zc-sim/src/interaction.rs` (log axis placement),
  `docs/blocks/reports/wave-27-end-prismarine.md`.
