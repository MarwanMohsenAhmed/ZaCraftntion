# Sand — deep analysis and parity plan

Status: analysis only, awaiting owner approval. No code changed by this report.
Target: Java Edition behavior (the project's reference edition), structured
values from minecraft-data 26.1, semantics from Minecraft Wiki, checked
2026-12-25.

Sources:

- `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json` — `sand`,
  `red_sand`, `suspicious_sand`, `glass`, `tnt`, `white_concrete_powder`
  entries.
- Minecraft Wiki: <https://minecraft.wiki/w/Sand>,
  <https://minecraft.wiki/w/Falling_block>,
  <https://minecraft.wiki/w/Entity>, <https://minecraft.wiki/w/Torch>,
  <https://minecraft.wiki/w/Concrete_Powder>,
  <https://minecraft.wiki/w/Cacti>, <https://minecraft.wiki/w/Reeds>,
  <https://Minecraft.wiki/w/Dead_bush>,
  <https://minecraft.wiki/w/Turtle_Egg>,
  <https://minecraft.wiki/w/Damage>.
- ZaCraftntion: `crates/zc-registry/src/builtin.rs`,
  `crates/zc-registry/src/lib.rs`, `crates/zc-behavior/src/falling.rs`,
  `crates/zc-behavior/src/lib.rs`, `crates/zc-behavior/src/piston.rs`,
  `crates/zc-terrain/src/lib.rs`, `crates/zc-entities/src/types.rs`,
  `crates/zc-sim/src/interaction.rs`, `crates/zc-meshing/src/tiles.rs`,
  `docs/blocks/PHASE0-FOUNDATION.md`, `docs/blocks/basics-audit-table.md`.

---

## 1. Minecraft spec (exact)

### 1.1 Identity and numeric properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:sand`, block + item, translation key `block.minecraft.sand` | Wiki data values |
| Block states | **1** (no properties; minecraft-data state id 118, min=max=default=118) | blocks.json |
| Hardness | **0.5** | blocks.json, Wiki infobox |
| Blast resistance | **0.5** | blocks.json `resistance`, Wiki infobox |
| Tool | shovel is fastest (`mineable/shovel`); **not required** — hand/wrong tool still drops the block | blocks.json material; Wiki breaking table (no "incorrect tool, drops nothing" marker) |
| Breaking time | hand 0.75 s; wooden shovel 0.4; stone 0.2; copper 0.15; iron 0.15; diamond/netherite/golden 0.1 s | Wiki |
| Drops | itself, always (1× sand item), including explosion and failed falling landing | blocks.json `drops:[59]` (item id 59 = sand); Wiki |
| Stack size | 64 | blocks.json |
| Opacity / light | fully opaque (`filterLight` 15), emits 0, not transparent | blocks.json |
| Collision / shape | full 1×1×1 cube (`boundingBox: "block"`) | blocks.json |
| Flammable | **No**; does not catch fire from lava | Wiki infobox |
| Map color | **2 `SAND`**, base RGB **247, 233, 163** (`#F7E9A3`) | Wiki infobox |
| Note block instrument | Snare Drum (sand under a note block) | Wiki infobox |
| Friction | default 0.6 (no sand-specific override; not in structured dump, Wiki materials) | Wiki |
| Piston push reaction | **Normal** — pushed and sticky-pulled like ordinary solid blocks (material "Sand … Pushed") | Wiki materials table |
| Renewable | only via wandering trader trade (8 sand for 1 emerald, 6% offer chance, 8 in stock) plus the end-portal duplication glitch (§1.9) | Wiki |
| Tags (Java) | block: `bamboo_plantable_on`, `enderman_holdable`, `sand`, `lush_ground_replaceable`, `mineable/shovel`; item: `sand`, `smelts_to_glass`. The `#minecraft:sand` tag = {sand, red_sand, suspicious_sand} and drives cactus/turtle-egg/bamboo/sugar-cane support | Wiki data values + block tags |

Related variants (only where they affect sand):

- `red_sand`: same hardness/resistance 0.5/0.5, shovel, 1 state, drops
  itself, map color 15 `COLOR_ORANGE`. Interchangeable with sand in TNT
  and sandstone→red sandstone recipes and plant support, but **cannot**
  substitute in concrete powder. Smelts to glass. (blocks.json, Wiki
  Red Sand.)
- `suspicious_sand`: hardness/resistance 0.25, `dusted` 0–3 (4 states),
  drops nothing when mined, becomes regular sand when brushed, and —
  unlike sand — when it falls and lands on a non-full block it breaks
  **without** dropping an item (loot lost). Piston push destroys it; it
  cannot be sticky-pulled. These are suspicious-sand rules, not sand
  rules; they matter here only because the falling-block engine must
  support per-family landing policy. (blocks.json, Wiki Falling Block /
  Suspicious Sand.)

### 1.2 Gravity — the falling block entity (core mechanic)

Sand is a **gravity-affected block**. The exact Java mechanics:

1. **Trigger.** When the block below sand becomes *replaceable* (air,
   water, lava, fire, tall grass, etc. — the `replaceable` block
   property), or sand receives a block update while unsupported, the
   block is removed from the grid and a **falling block entity**
   (`minecraft:falling_block`) spawns in its place. Sand generated
   floating (worldgen overhangs, structure placement) stays put —
   emitting `falling_dust` particles — until it receives a block update;
   then the whole connected cluster can chain-collapse as each falling
   block updates its neighbours.
2. **Entity form.** Hitbox **0.98 × 0.98** blocks. No health, cannot be
   attacked, immune to status effects, passes through other entities
   without colliding (projectiles ricochet off it). It is *not* slowed
   or pushed by water/lava currents, but is affected by explosions,
   bubble columns, pistons, slime-block launching, cobweb slowing, and
   honey-block side sliding.
3. **Fall physics.** Per tick, in order **acceleration → position →
   drag**: `vy -= 0.04` blocks/tick², position integrates velocity,
   then `vy *= 0.98`. Terminal velocity **1.96 blocks/tick = 39.2
   blocks/s**. Distance fallen from rest (computed from that
   recurrence): tick 1 → 0.04, 2 → 0.12, 3 → 0.24, 5 → 0.58,
   10 → 2.07, 15 → 4.38, 20 → 7.43, 30 → 15.46, 40 → 25.68,
   60 → 51.16 blocks. So a 1-block drop takes ~7 ticks to cross,
   a 10-block drop ~24 ticks, and long falls accelerate to 39.2 b/s.
4. **Landing.** The entity falls until it hits the top surface of a
   block. It converts back into a placed sand block at the nearest
   on-grid cell **iff** the cell containing the bottom centre of its
   hitbox is replaceable **and** the block below that cell can support
   it (has a solid top surface / is not replaceable). Otherwise it
   **breaks and drops 1× sand item** — the classic cases:
   - landing in a cell occupied by a non-solid block (torch, rail,
     redstone dust, lever…), and
   - landing on a less-than-full-height block (bottom slab, soul sand,
     farmland, dirt path, turtle egg — egg is unharmed, sand becomes
     the item).
   - Torch nuance: sand *resting directly on* a torch does not start
     falling (the torch cell is not replaceable from above in that
     check — gravity blocks do not fall into a torch cell directly
     beneath them), but sand that *falls from higher* onto a torch
     standing on solid ground breaks into an item; if there is air
     under the torch it falls through.
   - Cobweb: falls slowly through; if it touches ground while still
     inside the cobweb it becomes an item.
   - Upward bubble column: floats on top of the water until the column
     is blocked/removed.
   - Water/lava: falls straight through fluids (fluids are replaceable)
     and lands on the floor beneath; this is how sand covers underwater
     TNT so the explosion breaks blocks normally again.
5. **Lifetime caps.** A falling block that has existed **> 600 ticks
   (30 s)** destroys itself and drops as an item; **> 100 ticks (5 s)**
   outside the build limits (void) likewise drops as an item.
6. **No landing damage.** Sand (and gravel, red sand, dragon egg,
   concrete powder) deals **no** damage on landing — that is
   anvil/pointed-dripstone behaviour only. Verified against the Wiki
   falling-block table ("Deals damage: No").
7. **Suffocation.** If landed sand covers a player/mob head (eyeline
   inside the opaque full cube), the victim takes **1 HP every
   half-second (10 ticks)** suffocation damage until free. The entity
   inside a solid block can move out but not back in. This is a generic
   in-wall rule, not sand-specific, but sand traps are its main source.
8. **Stack behaviour.** A column of sand over a removed support falls
   as individual entities, bottom first as updates propagate; they land
   and re-stack in order. Sand placed by a player against a wall with
   air below immediately becomes a falling entity (placement itself is
   the update).

### 1.3 Pistons and falling sand

- Placed sand is a normal pushable block: pushed sideways/up/down,
  sticky-pulled, counts toward the 12-block push limit. After a push
  that leaves it unsupported it receives an update and falls.
- A *falling* sand entity can be pushed by a piston head / moving
  slime block mid-fall (entity push), changing its horizontal position;
  it then lands wherever its bottom centre ends up. This is the basis
  of sand-duper and sand-door contraptions.
- Sand falling onto a piston head / extended piston arm lands on the
  solid top surface if the landing cell is replaceable.

### 1.4 Uses (recipes and interactions that name sand)

| Use | Exact rule |
|---|---|
| Smelting | 1 sand + any fuel → 1 **glass**, **0.1 XP**, furnace 200 ticks (10 s) per item (blast furnace/smoker do not accept sand) |
| TNT | 5 gunpowder + 4 sand in X/checker pattern → 1 TNT; any mix of sand/red sand across the 4 slots |
| Sandstone | 2×2 sand → 1 sandstone |
| Concrete powder | shapeless: **4 sand + 4 gravel + 1 dye → 8** concrete powder of that colour; red sand **not** accepted; powder then hardens to concrete on water contact (powder's rule, listed because it consumes sand) |
| Cactus support | cactus placeable/grows only on sand, red sand, suspicious sand, or cactus; breaks if a solid block or lava is horizontally adjacent |
| Sugar cane support | placeable on sand (and dirt family, moss, mud…) only if a horizontally adjacent block to the support is water/waterlogged/frosted ice |
| Bamboo / kelp | sand is a valid substrate (`bamboo_plantable_on`, kelp farming on sand) |
| Dead bush | placeable on any sand, terracotta, dirt family, podzol, mud, grass block, mycelium, moss, farmland (sand is one of several, not exclusive) |
| Turtle eggs | placeable anywhere, **hatch only on sand/red sand/suspicious sand**; falling sand onto eggs becomes an item, eggs unharmed |
| Enderman | sand is `enderman_holdable`; a sand-carrying enderman drops the block on death |
| Ambient sound | rare `block.sand.idle` when sand/red sand is 8 blocks away in ≥3 of 4 horizontal directions and air is directly above the emitting sand |
| Underwater TNT cover | falling sand/gravel covering primed TNT in water restores normal block breaking (concrete powder only in 1-deep water) |

### 1.5 Sounds (Java `sand` sound type)

`block.sand.break` vol 1.0 pitch 0.8; `block.sand.place` 1.0/0.8;
`block.sand.hit` 0.25/0.5; `block.sand.fall` 0.5/0.75;
`block.sand.step` 0.15/1.0; attenuation distance 16. Plus ambient
`block.sand.idle` 1.0/1.0 under the §1.4 conditions.

### 1.6 Natural generation

Deserts and beaches in ~4-block-deep layers over sandstone; disk
formations replacing dirt in shallow water (rivers/lakes/oceans, most
grassy biomes except swamps); single unsupported layer as lukewarm/warm
ocean floor; warm/cold ocean ruins, desert villages/wells/pyramids,
trial-chamber entrances. Desert pyramid chests: 1–8 sand, 59% chance.
Floating sand can generate and collapses on first update (§1.2.1).

### 1.7 Duplication glitch (note only)

Java sand duplication is real and Mojang-tolerated: a falling sand
entity pushed by a sticky piston into an End portal in the same tick it
transitions dimensions both lands in the Overworld and arrives in the
End, duplicating the block (the standard renewable-sand farm; anti-dupe
mods patch it optionally because vanilla keeps it deliberately). It
requires dimensions/portals we do not have. **Recommendation: do not
plan to replicate**; it should only ever appear as an emergent bug, and
our design (single-owner world, atomic entity→block conversion) should
make the equivalent race impossible rather than reproduce it.

---

## 2. ZaCraftntion today

### 2.1 What exists and already matches

- **Registry row**: `zc:sand`, state id **4**, `opaque_cube("zc:sand",
  0.5, ToolTag::Shovel)` (`crates/zc-registry/src/builtin.rs:21,365`) —
  hardness 0.5 ✓, shovel ✓, opacity 15 ✓ (opaque cube), emission 0 ✓,
  full-cube shape + collision ✓, single state ✓. The basics audit
  already records sand as an exact numeric match
  (`docs/blocks/basics-audit-table.md`: `0.5/0.5`, shovel, 15/15, 1
  state, "match").
- **Texture**: Faithful sand tile assigned in both packs —
  `sand = "tiles/sand.png"` in
  `crates/zc-render/assets/packs/faithful-32x/pack.toml` and
  `faithful-64x/pack.toml`; meshing tile id 5
  (`crates/zc-meshing/src/tiles.rs:22,105`), all six faces same tile,
  matching Minecraft's single-texture cube. No tint (correct: sand is
  pre-coloured in Faithful).
- **Gravity exists in cell-step form**: `zc-behavior` moves sand/gravel
  down **one cell per scheduled update, delay 2 ticks**
  (`FALLING_TICK_DELAY = 2`, priority −10,
  `crates/zc-behavior/src/lib.rs:63-64,114-116,277-280`;
  `crates/zc-behavior/src/falling.rs`). It wakes neighbours of the
  vacated and destination cells, crushes/overwrites non-support below,
  and piston-pushed sand is re-woken so it falls after a push
  (`crates/zc-behavior/src/piston.rs:215`). Stacks collapse cell by
  cell and re-stack correctly in the common case.
- **Terrain**: desert surface = sand; ocean floor = sand (gravel
  patches); plains/forest coast at `surface_y <= sea_level + 2` =
  sand beach (`crates/zc-terrain/src/lib.rs:858-868`). A guard prevents
  floating surface/subsoil sand over carved caves by substituting the
  subsoil block (`lib.rs:481-482,586`) — i.e. we currently *prevent*
  the floating-sand generation Minecraft allows.
- **Piston**: sand is an ordinary pushable/pullable block in the push
  line (not in the poppable or immovable classes,
  `crates/zc-behavior/src/piston.rs:57-85`), matching Normal push
  reaction.

### 2.2 What differs (behavioural, not numeric)

1. **Fall kinematics are wrong.** Ours: instant start, constant
   1 cell / 2 ticks = **10 blocks/s**, teleporting cell to cell with
   no intermediate position. Minecraft: entity with acceleration
   0.04 b/tick², drag 0.98, terminal 39.2 b/s (§1.2.3). Consequences
   a player feels: a 1-block sand drop in Minecraft takes ~7 ticks
   of visible falling; ours snaps down in 2 ticks. A 30-block fall
   takes Minecraft ~38 ticks accelerating; ours takes 60 ticks at
   constant speed. There is no falling *object* to see, push, shoot,
   or land on a moving piston.
2. **Support test is collision-based, not replaceable/solid-top.**
   `is_falling_support` = "has collision and not fluid"
   (`falling.rs:68-76`). Divergences:
   - **Torch/lever/wire below**: no collision → not support → sand
     steps down *into and overwrites* the torch cell, deleting it
     with no drop (code comment admits "overwriting air, fluid, or
     torch; no drops in R6a", `falling.rs` step body). Minecraft:
     sand resting on a torch does not fall at all; sand falling from
     height onto a torch breaks into a sand **item** and the torch
     survives.
   - **Slab/lantern below**: has collision → support → sand rests on
     top of a bottom slab occupying the cell above it. Minecraft:
     bottom slab top is not a full solid top for landing; falling
     sand becomes an item. (Our lantern-as-support is likewise
     invented; Minecraft lantern is not a full cube and falling sand
     breaks on it.)
   - **Leaves**: collision → support. Minecraft leaves have a solid
     top surface for falling blocks? No — leaves are not a valid
     landing support in the replaceable check sense used here; in
     Java, falling sand lands *on* leaves only if the landing cell
     above leaves is replaceable and leaves count as supporting —
     actually leaves do support falling blocks in current Java (they
     are full cubes with collision). This one happens to agree; it is
     listed to show the rule must be data (`solid top surface`), not
     inferred from collision.
   - **Fluids**: agree in outcome (sand sinks through water/lava to
     the floor), but ours overwrites fluid cells one at a time,
     deleting fluid volume; Minecraft's entity passes through and the
     fluid remains/closes behind it. Ours also deletes a fluid source
     permanently where Minecraft preserves it.
   - **Unknown states** conservatively support (good safety rule,
     keep).
3. **No item drops anywhere in the chain.** Failed landing, crushed
   torch/wire, mined sand: nothing drops. `EntityKind::ItemDrop` is
   reserved and spawn-rejected (`crates/zc-entities/src/types.rs:34,
   43-45,360`); sim breaking is creative instant-break with no loot
   (`crates/zc-sim/src/interaction.rs`). So the entire Minecraft
   "breaks into an item" branch is missing, not just for sand.
4. **No suffocation.** Nothing checks eyeline-inside-opaque-block for
   player or mobs; landed sand over a head is harmless (and the
   player can be pushed/stand inside it). Generic gap, sand is its
   showcase.
5. **Gravity is hardcoded by state id**, `is_falling_block` =
   sand||gravel (`zc-behavior/src/lib.rs:277-280`), exactly the debt
   Phase 0 names (`docs/blocks/PHASE0-FOUNDATION.md`: "sand/gravel
   gravity hardcoded by key"). Red sand, concrete powder ×16,
   suspicious sand/gravel, anvil, dragon egg, scaffolding, pointed
   dripstone all need the same engine with different landing policy —
   none can be added today without editing behavior code per block.
6. **No blast resistance field**: TNT destruction uses the
   hardness<50 proxy (Phase 0 doc). Sand hardness 0.5 = resistance
   0.5 coincidentally, so sand itself explodes correctly by accident;
   the field is still owed.
7. **Missing schema fields for sand's row**: blast_resistance 0.5,
   drops = self, flammability (0,0), friction 0.6, push_reaction
   Normal, sound_group Sand, map_color 2, gravity true, support
   rules/tags (`#sand` membership for cactus/cane/egg support),
   instrument Snare. `BlockDef` today is only
   key/opacity/emission/face_occlusion/render_layer/shape/
   has_collision/hardness/tool (`crates/zc-registry/src/lib.rs:164-183`).
8. **No recipes/smelting/crafting system at all** — glass-from-sand,
   TNT, sandstone, concrete powder are all unrepresentable today.
   This is a game-system gap (furnace + crafting engines), not a sand
   gap, but sand parity is incomplete without at least the data rows.
9. **No falling-block entity kind.** `EntityKind` = Pig/Zombie/
   Villager/ItemDrop(reserved). No entity carries a `BlockStateId`
   payload, no entity renders as a textured cube, entities are not
   saved with block payloads, and behavior (registry+world only)
   cannot spawn entities — there is **no behavior↔entities seam** in
   the composition root for "block becomes entity" or "entity becomes
   block/item".
10. **Generation differences**: no sandstone under desert/beach sand
    (sandstone block does not exist yet), no underwater sand disks in
    rivers/lakes, no floating sand (actively prevented, §2.1), beach
    rule is a height band rather than a beach biome, ocean floor
    sand/gravel patch rule is ours. Cosmetic/worldgen parity, lower
    severity than mechanics.
11. **Ambient/idle sound, falling-dust particles, landing sound**:
    no audio engine, no particle system — deferred systems, data
    recorded in §1.4/§1.5 for when they land.
12. **Placement**: sim placement replaceable check is air/fluid only
    (`interaction.rs:126`); Minecraft also replaces tall grass, snow
    layer, fire, etc. Not sand-specific, but sand placement into
    replaceable plants is part of feel. Also no sneak-place /
    support-aware placement semantics yet.

---

## 3. Gap table

Severity: **S1** = player-visible wrong physics/core rule;
**S2** = missing system sand depends on; **S3** = data/cosmetic debt.

| # | Gap | Minecraft | ZaCraftntion today | Sev |
|---|---|---|---|---|
| G1 | Fall model | Falling entity, accel 0.04, drag 0.98, terminal 39.2 b/s, 0.98 hitbox | Cell teleport, 10 b/s constant, 2-tick delay | **S1** |
| G2 | Landing on torch/wire/lever | Breaks into sand item, torch survives; resting on torch doesn't fall | Overwrites and deletes torch, no drop; resting sand falls through | **S1** |
| G3 | Landing on slab/lantern/non-full | Breaks into item | Rests on top (collision = support) | **S1** |
| G4 | Item drops | Failed landing/mining/explosion drop sand item | No drops system; ItemDrop reserved/rejected | **S1** |
| G5 | Suffocation | 1 HP / 10 ticks, eyeline in opaque cube | None | **S1** |
| G6 | Support predicate | Replaceable-below trigger + solid-top-surface landing, per-block data | `has_collision && !fluid` inference | **S1** |
| G7 | Gravity family | Data-driven family (sand, gravel, red/suspicious, powder, anvil, egg…) with per-family landing policy | Hardcoded sand‖gravel ids in behavior | **S2** |
| G8 | Behavior↔entities seam | Block⇄entity conversion is core engine plumbing | No seam; behavior cannot spawn entities | **S2** |
| G9 | Schema fields | blast 0.5, drops, flammability, friction, push, sound, map color, gravity, tags | None of these fields exist | **S2** |
| G10 | Recipes/smelting | Glass (0.1 XP), TNT, sandstone, concrete powder 4+4+1→8 | No crafting/furnace systems | **S2** |
| G11 | Plant/egg support tags | `#sand` drives cactus/cane/bamboo/egg/dead-bush rules | Plants/eggs don't exist; no tag system | **S2** |
| G12 | Fluid interaction | Entity sinks through, fluid preserved; bubble-column float; cobweb slow | Overwrites/deletes fluid cells; no cobweb/bubble column | **S2** |
| G13 | Piston vs falling entity | Mid-fall entity pushable; lands at new column | Only placed sand pushable; no entity to push | **S2** |
| G14 | Lifetime caps | 600 ticks / 100 ticks void → item | Cell-stepper falls forever until support or world edge stops it | **S3** |
| G15 | Worldgen | 4-deep over sandstone, disks, floating sand collapses on update | Height-band beaches, no sandstone, floating prevented | **S3** |
| G16 | Sound/particles | `sand` sound type, idle ambience, falling dust | No audio/particle engines | **S3** |
| G17 | Mining time | 0.75 s hand → 0.1 s diamond shovel | Creative instant-break | **S2** (global) |
| G18 | Duplication glitch | End-portal sand dupe, Mojang-tolerated | Absent (no portals) | Won't fix (§1.7) |

Already at parity: hardness, tool, opacity, emission, shape,
collision, single state, texture assignment (Faithful 32+64),
placed-sand piston push/pull, stack collapse outcome, sinking through
fluids outcome, desert/beach/ocean-floor presence.

---

## 4. Parity plan (dependency-ordered)

Owner rules respected: behavior/commands depend on registry+world
only; entities on registry/world/physics; additions get their own
engine or modify the single owner. State ids append-only: sand stays
id 4 forever; nothing below renumbers anything.

### Step 0 — Phase 0 schema slice for sand (zc-registry)

Add the Phase 0 fields (already designed in
`docs/blocks/PHASE0-FOUNDATION.md`) with sand's exact row:
`blast_resistance: 0.5`, `gravity: true`, `drops: self`,
`flammability: (0,0)`, `friction: 0.6`, `push_reaction: Normal`,
`sound_group: Sand`, `map_color: 2`, `instrument: SnareDrum`,
`replaceable: false`, `solid_top_surface: true`, tag membership
`SAND` (bitset or generated tag table). Two fields are new beyond the
Phase 0 table and are the real enablers:

- `replaceable: bool` — can a falling block / placement / fluid enter
  this cell (air, fluids, fire, plants…).
- `solid_top_surface: bool` — can a falling block land and re-form on
  top of this block (full cubes, top slabs, leaves; **not** bottom
  slabs, soul sand, farmland, lantern, torch).

These must be data, not derived from `has_collision` — G2/G3/G6 are
exactly the derivation failing. Validator test asserts sand's row
equals §1.1.

### Step 1 — Item drops engine seam (zc-entities)

Un-reserve `ItemDrop`: entity carrying `(item_id, count)`, item
physics (gravity 0.04, drag 0.98 vertical / 0.98 horizontal,
terminal 1.96 b/tick — same constants as falling blocks), pickup,
despawn (Minecraft: 6000 ticks / 5 min), save/load. This is a
prerequisite for G2/G4 and for every block's drops; sand is just its
first consumer. Rendering: small textured cube/billboard using the
block's Faithful tile (32/64 packs already carry `sand.png`).

### Step 2 — Falling-block entity (zc-entities) + conversion seam

The architectural heart (§5). Design:

- `EntityKind::FallingBlock { state: BlockStateId, age_ticks: u32,
  drop_item: bool }` owned by zc-entities (registry/world/physics
  deps suffice: it needs registry for landing predicates, world for
  collision/landing cell, physics for swept AABB movement).
- **Behavior decides, composition root executes.** zc-behavior keeps
  its registry+world-only dependency: when a gravity block loses
  support it emits a `BehaviorOutcome` request
  `SpawnFallingBlock { pos, state }` instead of moving the block
  itself, and clears the cell. The composition root (viewer today,
  zc-game later) owns both BehaviorEngine and EntityStore and
  performs the spawn — same pattern as behavior already reporting
  edits/schedule requests it cannot execute alone.
- **Landing is an entity→world request**: entities tick returns
  `EntityEvent::FallingBlockLanded { state, cell }` or
  `FallingBlockBroke { state, pos }` (→ spawn ItemDrop); composition
  root writes the block (if the cell is still replaceable at write
  time; if a piston/player filled it meanwhile, fall back to item —
  Minecraft's occupied-cell rule) and wakes behavior neighbours
  (chain collapse, fluid reaction, redstone) through the existing
  neighbor-wake path.
- Physics: velocity integration exactly §1.2.3 (accel → move with
  swept collision via zc-physics → drag), 0.98×0.98 AABB, no entity
  collision, fluid pass-through (no buoyancy/current), cobweb/bubble
  hooks as medium flags when those blocks exist.
- Landing predicate (single owner: zc-entities landing code reading
  registry data): bottom-centre cell replaceable **and** block below
  `solid_top_surface` → place; else break to item. Torch special
  case falls out of the data if torch is `replaceable: false` for
  the *trigger* check but the landing cell containing a torch is
  non-replaceable → item. That asymmetry (trigger vs landing) is
  real Minecraft behaviour and must be two predicates, not one:
  `falls_into(state)` for support loss, `landing_cell_ok(state)`
  for re-forming.
- Age caps: >600 ticks, or >100 ticks below/above build limits →
  break to item.
- Save/replay: falling entities persist (state, pos, vel, age) in
  zc-save entity section; replay records them like other entities.
  Determinism: f64 physics, no hash-order dependence — same rules
  as existing entities.
- Rendering: entity cube with the block's six tiles from the active
  Faithful pack (32 or 64), interpolated between ticks like mobs.
  No new texture work: `sand.png` exists in both packs.

Cell-step `falling.rs` is then deleted; `is_falling_block` becomes
`registry.get(state).gravity`. Gravel/red sand/concrete powder/
suspicious variants inherit the engine by data row + landing policy
enum (`PlaceOrDrop`, `BreakNoDrop` for suspicious, `HardenInWater`
for concrete powder, `DamageOnLand` for anvil/dripstone later).

### Step 3 — Suffocation (zc-sim player + zc-entities mobs)

Generic rule, sand is the test case: if the eye cell is an opaque
full cube (`opacity == 15 && shape == FullCube`, with Minecraft's
exception list as data later), apply 1 HP per 10 ticks with hurt
cooldown interaction defined once. Player side in zc-sim (it owns
player state), mob side in zc-entities tick; shared predicate from
registry data. Also "can move out of, not back into" a solid block
is a physics collision nuance — record as known deviation until
physics grows inside-block movement rules.

### Step 4 — Mining/drops wiring for sand (zc-sim)

When survival mining lands (global system): hardness 0.5 with shovel
speeds §1.1, drops self with any tool/hand. Until then, creative
break + failed-landing item are the visible wins. Explosion drop:
sand destroyed by TNT drops itself (loot table row `drops: self`
consumed by behavior explosion once blast resistance replaces the
hardness proxy).

### Step 5 — Recipes as data (future crafting/furnace engines)

Register rows now in the Phase 0 generated tables so the engines,
when built, light sand up for free: smelt sand→glass 0.1 XP;
TNT 5 gunpowder + 4 (sand|red_sand); sandstone 2×2; concrete
powder 4 sand + 4 gravel + dye → 8 (red sand rejected — the recipe
must name `zc:sand`, not the `#sand` tag; TNT names the tag).
No engine work in the sand task itself.

### Step 6 — Support tags for plants/eggs (when those blocks arrive)

`#sand` tag = {sand, red_sand, suspicious_sand} consumed by cactus
(only `#sand` or cactus below), sugar cane (`#sand`/dirt-family +
adjacent water), bamboo, dead bush (wider set), turtle egg hatch
check (`#sand` below). Sand's obligation is only correct tag
membership from Step 0.

### Step 7 — Worldgen polish (zc-terrain, lowest priority)

Sandstone block + 4-deep desert/beach layers over it; underwater
disks; allow floating sand to generate and rely on update-collapse
(remove the anti-floating substitution once Step 2 makes collapse
correct and cheap); beach biome band refinement. Each is separable
and none blocks mechanics parity.

### Tests (exact assertions, per step)

- Registry: sand row equals §1.1 (hardness 0.5, blast 0.5, gravity,
  map_color 2, sound Sand, push Normal, flammability 0, tags ∋ SAND,
  replaceable=false, solid_top=true); state id still 4; BUILTIN
  count unchanged by this task.
- Falling physics: from rest, entity y after 1/2/3/5/10/20 ticks
  equals §1.2.3 distances within 1e-9 (0.04/0.119/0.237/0.584/
  2.073/7.426); velocity never exceeds 1.96 b/tick; 1-block drop
  lands on tick 7±1 and re-forms in the cell below start.
- Landing matrix: on stone → block; on bottom slab → item, slab
  intact; on torch-on-stone from 3 high → item, torch intact;
  resting on torch (placed, then neighbor update) → does not fall;
  on wire/lever → item; into water column → lands on floor, water
  source preserved; on leaves → block; on lantern → item.
- Stack: 5-high column, remove support → 5 entities, land as
  5-high column, no loss/duplication (count blocks+items conserved
  every tick — the anti-dupe invariant).
- Piston: push placed sand sideways off a ledge → falls in new
  column; push falling entity horizontally → lands in shifted
  column; sticky-pull sand → pulled, then falls if unsupported.
- Caps: entity aged 601 ticks mid-air (NoGravity test hook or
  cobweb) → item; below MIN_Y for 101 ticks → item.
- Suffocation: player eye in landed sand → exactly 1 HP per
  10 ticks; eye in glass/leaves → 0; mob same.
- Drops: mined sand → 1 item; explosion-destroyed sand → 1 item;
  item despawns at 6000 ticks; pickup merges to stack 64.
- Determinism: same scenario twice → identical world hash + entity
  states (existing probe style); save/load mid-fall → lands
  identically.
- Texture: both Faithful packs contain `sand.png`, tile id 5 maps
  all faces, atlas test covers 32 and 64 (already true; assert in
  pack test so it stays true).

Estimated size: Step 0 small (schema slice, shared with all
basics); Step 1 medium (item entity + render + save); Step 2
**large** (new entity kind, seam, physics integration, render,
save/replay, deleting cell-stepper, landing matrix); Step 3 small;
Steps 4–6 data-only until their engines exist; Step 7 medium,
deferrable. Sand alone is not large — the falling-block *engine*
is, and it is bought once for ~25 gravity blocks.

---

## 5. Architecture blockers and redesign

### Blocker A — Cell-step falling vs falling entity (the big one)

Current `zc-behavior/src/falling.rs` moves the block one cell per
2 ticks inside the grid. No tuning of delay/priority can reproduce
Minecraft: acceleration curve, mid-air entity existence (pushable,
visible, landable-on), torch/slab item-break, fluid preservation,
and stack timing all require an entity. **Redesign: §4 Step 2.**
Alternatives considered:

1. *Keep cell-step, add landing rules only* (torch/slab → item):
   cheap, fixes G2/G3 outcomes, but fall feel stays wrong (G1),
   no mid-air interaction (G13), fluid deletion stays (G12), and
   every gravity family inherits the wrong model. Rejected as the
   end state; acceptable only as a stopgap if the owner wants
   outcomes before feel.
2. *Falling entity owned by zc-behavior*: violates the dependency
   law (behavior = registry+world; entity physics/render/save live
   elsewhere) and duplicates entity infrastructure. Rejected.
3. *Falling entity in zc-entities + outcome/event seam through the
   composition root* (recommended): respects every dependency rule,
   reuses physics/save/replay/render paths, behavior stays pure
   decision logic. Cost: composition root (viewer, later zc-game)
   grows a small translation layer; two new outcome/event variants;
   determinism must be tested across the seam. This is the same
   shape as primed TNT will need, so the seam is bought once.

### Blocker B — No item-drop entity

`ItemDrop` reserved/rejected; without it every "breaks into an
item" rule is unimplementable and mining/explosion drops have
nowhere to go. **Redesign: §4 Step 1**, before or with Step 2.
Note the item entity and falling entity share physics constants —
implement one integration helper in zc-physics/entities and reuse.

### Blocker C — Support/landing predicates derived from collision

`has_collision` cannot express replaceable vs solid-top vs
torch-asymmetry. **Redesign: data fields** `replaceable` +
`solid_top_surface` (+ landing policy enum per gravity family) in
zc-registry, consumed by behavior trigger and entities landing.
Cost is schema width, paid once in Phase 0; every future block
(stairs, fences, snow layers, scaffolding) needs these anyway.

### Blocker D — Gravity hardcoded by id

`is_falling_block` matches two ids. **Redesign:** `gravity: bool`
+ `landing_policy` in BlockDef; behavior asks the registry.
Without this, red sand/concrete powder/anvil each become behavior
code edits — the exact per-block code the family-engine rule bans.

### Blocker E — No suffocation / inside-block rules

Player/mob damage has no in-wall check; physics has no
move-out-not-in rule. **Redesign:** §4 Step 3 (damage) now;
inside-block movement recorded as deviation until physics work.
Sand traps are a headline Minecraft mechanic, so damage parity
should not wait for the movement nuance.

### Non-blockers

Texture (Faithful 32/64 sand present, tile wired), state id
(append-only respected, sand needs no new states), atlas capacity
(sand already occupies tile 5), terrain placement (works, polish
only), piston push of placed sand (already Normal), blast outcome
for sand specifically (0.5=0.5 coincidence until the field lands).

---

## 6. Open questions for the owner

1. **Fall feel now or outcomes first?** Full falling-entity engine
   (Step 2, large, correct feel + all interactions) vs stopgap
   landing-rules on the cell-stepper (small, correct torch/slab
   outcomes, wrong feel). Recommendation: engine, since gravel,
   red sand, concrete powder, anvil all queue behind it — but it
   is the single biggest item in this report.
2. **Item drops before falling entity, or together?** Drops are
   needed by mining/explosions too. Recommendation: drops first
   (Step 1), it de-risks Step 2's break-to-item branch.
3. **Suffocation damage on the player in current survival?**
   1 HP/10 ticks is lethal in 10 s buried. Minecraft-exact, but
   with placeholder mob/player collision it may feel unfair until
   inside-block movement exists. Ship exact, or ship with a grace
   period until physics catches up?
4. **Floating sand in worldgen**: allow Minecraft-style floating
   clusters that collapse on update (needs Step 2 first), or keep
   our anti-floating terrain guard permanently as a deviation?
5. **Sand duplication**: confirm won't-replicate (§1.7), i.e.
   renewable sand only via wandering-trader-style trade if/when
   trading exists — or does the owner want a deliberate renewable
   sand source designed in (trader, crushing gravel→sand, etc.)
   since concrete/TNT/glass consume sand at scale?
6. **Ambient idle sound + falling-dust particles**: record-only
   until audio/particle engines, or pull a minimal particle system
   forward because falling sand without dust reads badly?
