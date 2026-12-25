# Cobweb — deep analysis

Status: studied 2026-12-25. ZaCraftntion state **620** already landed in
wave 21. This document is analysis only: it does not claim the block is done
(`--`), allocate new IDs, or change code.

Target edition: **Java Edition**. Bedrock-only differences, especially
waterlogging, are explicitly out of scope.

Sources used:

- Minecraft Wiki, “Cobweb”: <https://Minecraft.wiki/w/Web>
- Minecraft Wiki, “Weaving”: <https://minecraft.wiki/w/Weaving>
- Local PrismarineJS `minecraft-data` dumps:
  - `~/workspace/minecraft-data-ref/data/pc/1.21.11/blocks.json`
  - `~/workspace/minecraft-data-ref/data/pc/26.1/blocks.json`
  - matching `items.json` files for harvest-tool/drop ID resolution
- Current ZaCraftntion code and `docs/blocks/reports/wave-21-wool-cobweb-plants.md`.

## Verdict

The static shell landed, but cobweb does not yet behave like cobweb.

What is right today: one state, hardness/blast resistance 4/4, opacity 1,
cutout full-cell targeting shape, no collision, dedicated sound group,
Faithful 32x/64x tile, and nonflammable odds in the data row.

What is wrong or missing is the block's actual purpose and economy:

1. **No movement slowdown at all** for the player, mobs, item drops, or
   falling blocks; cobweb contact also does not cancel fall damage.
2. **Mining/loot are inverted in practice.** Hand and wrong tools currently
   break it in 6 seconds and drop string. Minecraft takes about 20.05 seconds
   and drops nothing; shears drop the cobweb, while a non-Silk-Touch sword
   drops string. Neither shears nor swords exist as items yet.
3. **Water, lava, and pistons do not destroy it correctly.** Water and piston
   pushes should destroy it and drop one string; flowing lava should destroy
   it with no drop. Today fluids are blocked by the cell and pistons treat it
   as an ordinary movable block.
4. **Map colour is wrong:** current value 8; Minecraft uses **3 (WOOL)**.
5. Fire data is correct—cobweb is not flammable and does not catch fire from
   lava—but there is no fire-spread/ignition engine yet, so that is only a
   data-row property, not verified behavior. Flowing-lava destruction is a
   separate rule and is missing.

Cobweb should therefore remain studied/partial, not done. The first real
implementation wave should be the overlap/slow-zone query plus destruction
causes; tool/loot parity needs shears/swords or a deliberately small tool-class
wave.

## 1. Minecraft specification

### 1.1 Identity and static properties

| Property | Java Edition cobweb |
|---|---|
| Block states | One block, one state, no properties |
| Dump identity | 1.21.11 block ID 129/state 2047; 26.1 block ID 129/state 2247 |
| Hardness | 4.0 |
| Blast resistance | 4.0 |
| Stack size | 64 |
| Collision | None; entities pass into/through the cell |
| Targeting/outline | Full cell for interaction purposes |
| Transparency/light | Partially transparent; diffuses sky light; `filterLight = 1` |
| Light emission | 0 |
| Map colour | **3, WOOL** |
| Note-block instrument | Default harp |
| Sound | Dedicated cobweb sound type |
| Waterloggable | **No in Java Edition** |
| Flammable | **No** |
| Catches fire from lava | **No** |
| Renewable | Yes, through generated structures and Weaving-effect deaths; no survival crafting recipe |

The minecraft-data dump reports an empty bounding box and transparent block.
That means no collision box; it must not be interpreted as “not targetable.”
Its material string is misspelled `coweb` in the dump and has no gameplay
meaning for ZaCraftntion.

Cobweb is a brewing ingredient:

- cobweb + water bottle → mundane potion;
- cobweb + awkward potion → potion of Weaving.

Brewing, status effects, paintings, signs, structures, and spawners are
consumer systems that do not exist yet. They should not be faked as inert
cobweb-specific code.

### 1.2 Breaking, tools, durability, and loot

Cobweb loot is **tool- and cause-dependent**. The simplified minecraft-data
`drops` value resolves to string, but treating that as unconditional loot is
wrong.

| Breaking method | Time | Loot | Durability consequence |
|---|---:|---|---|
| Shears | 0.4 s / 8 ticks | 1 cobweb | Normal shears use; JE shears durability is 238 |
| Any sword, no Silk Touch | 0.4 s / 8 ticks | 1 string | **2 durability** |
| Sword with Silk Touch | 0.4 s / 8 ticks | 1 cobweb | Sword-on-cobweb cost still needs the general durability model; obtaining this sword normally requires Creative/commands in JE |
| Hand or any other tool | Wiki: 20.05 s JE | Nothing | No harvest |
| Water touches/flows over it | Destruction, not mining | 1 string | — |
| Piston pushes it | Destruction, not movement | 1 string | — |
| Lava flows over it | Destruction, not ignition | Nothing | — |

Notes:

- Shears and every sword material have effective mining speed **15** against
  cobweb. Material tier does not make a diamond sword faster than a wooden
  sword on this block.
- The dump's `harvestTools` resolves to wooden, copper, stone, golden, iron,
  diamond, and netherite swords plus shears.
- Fortune does not change the fixed one-item result.
- The ordinary incorrect-tool formula suggests 400 ticks / 20.0 seconds,
  while the Wiki table says 20.05 seconds JE. Record both and verify the
  extra tick/rounding against target-version code or a controlled test before
  pinning the exact tick count. Do not silently choose one in implementation.
- “Catches fire from lava: no” does **not** mean lava leaves cobweb intact.
  Adjacent lava must not ignite it, but lava flowing over/into it destroys it
  and drops nothing.

Explosion loot/decay was not verified in this pass. Blast resistance is 4,
and cobweb can partially mitigate blast damage when both the target and the
explosion source are caught in it. Exact explosion drop behavior must be
checked against the loot table/decompiled target version before implementation;
do not invent a string drop or no-drop rule from the mining table.

### 1.3 Movement slowdown and entity effects

Cobweb is a non-colliding slow zone. Its defining behavior is not merely a
speed attribute modifier: horizontal movement, vertical movement, jumping,
falling, item motion, and fall-damage state all change.

Observable Java Edition behavior:

- Player and ordinary mobs move at approximately **25% of normal speed**
  while in contact with cobweb.
- With **Weaving**, that becomes approximately **50%** instead of 25%.
- A secondary exact-number source reports the living-entity stuck multiplier
  as `(0.25, 0.05, 0.25)` normally and `(0.5, 0.25, 0.5)` with Weaving:
  quarter horizontal / twentieth vertical normally, half horizontal / quarter
  vertical with Weaving. This is consistent with the Wiki's 25%/50% summary,
  but the constants and the exact point in the movement pipeline where they
  are applied should be verified against decompiled target-version code or
  controlled measurements before claiming exact parity.
- Spiders, cave spiders, shulkers, and vexes are exempt from the slow
  movement.
- Gravity-affected mobs fall at approximately **0.078 blocks/second** in
  cobweb, taking nearly 13 seconds to fall one block.
- Item entities have their horizontal momentum halted and fall about twice as
  slowly as mobs, approximately 27 seconds per block. A thrown item can be
  delayed up to about 24 seconds depending on where it enters. Items in
  cobweb do not merge with identical items on the ground.
- Experience orbs take approximately 33 seconds per block.
- Player jump height is severely reduced.
- Player block-breaking rate is limited while in cobweb.
- Falling into cobweb prevents fall damage. Contact must reset/negate the
  accumulated fall state, including for a fast fall that crosses a one-block
  web during one tick.
- Attacking while falling through cobweb counts as a critical hit, as with a
  falling attack after a jump. This is a combat-state interaction, separate
  from merely slowing velocity.
- Arrows pass through without being slowed.
- Falling blocks slow down and, in JE, drop as an item after existing for
  30 seconds.
- Empty minecarts have special timings: about 9 seconds through a cobweb with
  rail directly below, about 34 seconds if air separates cobweb and rail, and
  about 25 additional seconds per extra cobweb. Riders are unaffected unless
  they directly contact cobweb outside the vehicle.
- Cobweb on ice slows the player further. Extreme combinations—blue ice,
  sneaking, Turtle Master IV, and blocking—can nearly immobilize the player.
  The exact composition/order with ground friction and status effects was not
  verified in this pass.
- Mobs do not pathfind around cobwebs, which is why cobweb traps work. A
  movement-only implementation that also teaches AI to avoid cobweb would be
  a parity bug.

The implementation therefore needs per-entity-kind policy, not one universal
“multiply all velocity by 0.25” rule. Living entities, item drops, falling
blocks, projectiles, XP orbs, and minecarts do not all share the same result.

### 1.4 Light, spawning, placement, and generation

- Opacity/filterLight 1 is correct: cobweb diffuses sky light rather than
  acting as either air or an opaque cube.
- Mobs can spawn **inside** cobwebs. This is different from cobweb being a
  valid support surface underneath a mob.
- Undead mobs do not catch fire from sunlight if under a cobweb or if their
  head is inside one.
- Ordinary blocks can be placed on/against cobwebs.
- In JE, paintings can be placed on cobweb sides; signs can be placed on sides
  and on top. Those attachment systems do not exist yet.
- Natural generation includes mineshafts, stronghold libraries, igloo
  basements, abandoned villages, woodland-mansion spider-spawner rooms, trial
  chambers around specific trial spawners, and abandoned camps. Abandoned-camp
  chests/barrels can also contain cobweb loot.
- When an entity with Weaving dies, 2–3 cobwebs can generate in a 3×3×3 cube
  centered on the death position:
  - only above blocks with a full top face;
  - never on top of another cobweb;
  - non-player generation respects `mobGriefing=false`.

No structures, trial spawners, Weaving effect, brewing, paintings, or signs
system exists yet, so generation/consumers are deferred. The absence of those
systems does not excuse the missing slowdown, loot, or destruction rules for
placed cobweb.

## 2. Current ZaCraftntion behavior

### 2.1 Registry, item, texture, and shape

State 620 is defined as `COBWEB` in `crates/zc-registry/src/builtin.rs`.
`cobweb_def()` currently provides:

- key `zc:cobweb`;
- hardness 4.0;
- opacity 1;
- emission 0;
- no face occlusion;
- `RenderLayer::Cutout`;
- `BlockShape::FullCube`;
- preferred tool `ToolTag::Shears`;
- `has_collision: false`;
- default `BlockProps` before the family/props arm.

The props arm sets blast resistance 4.0, dedicated `SoundGroup::Cobweb`,
`spawn_surface = false`, and `drop = Some("zc:string")`. It also sets
`map_color = 8`, which is wrong; Minecraft is 3.

Because the remaining props are defaults:

- push reaction remains `Normal`, so pistons can move it;
- ignite/burn odds remain 0/0, correctly nonflammable as data;
- `requires_correct_tool` remains false, so every held item/hand is treated
  as harvest-capable;
- replaceable remains false.

`zc:cobweb` exists as a block item in `crates/zc-items/src/lib.rs`, and
`zc:string` exists as a material item. Tile 158 is assigned, with Faithful
32x and 64x pack entries. Meshing emits cutout full-cube faces and suppresses
internal faces between adjacent cobwebs through the generic cutout same-block
rule.

The shape/collision split is broadly right: no collision, but a full-cell
targeting shape. The comment on `cobweb_def()` already admits the missing
piece: “movement slowdown deferred to physics medium query.”

### 2.2 Slowdown: absent

`zc-physics::Medium` models only `Air`, `Water`, and `Lava`.
`MediumOverlap` reports only `in_water` and `in_lava`, and
`classify_block_medium` returns `Air` for every non-fluid render layer.
Cobweb is cutout, so it is invisible to the medium query.

Consequences:

- Player movement in `zc-sim` branches on fly/fluid/dry movement only; it
  never asks whether the player AABB overlaps cobweb.
- Entity physics in `zc-entities` branches on fluid/dry movement only.
- Falling blocks take a separate `tick_falling_block` path before generic
  entity physics and also never query cobweb.
- Item drops use generic entity physics with no cobweb policy, horizontal
  halt, slow fall, or merge suppression.
- Cobweb contact does not reset fall distance. Entities reset fall distance
  on fluid contact, including swept fluid contact, but there is no equivalent
  cobweb contact path.
- Jump suppression, slower block breaking in cobweb, and critical-hit falling
  state are absent.
- Current relevant entity kinds are pig, zombie, villager, item drop, and
  falling block. There are no spiders/cave spiders/shulkers/vexes to exempt
  yet, and no arrows/XP orbs/minecarts as relevant systems.

So the current block is a non-colliding decorative cube texture. A player or
mob can walk/fall through it at normal speed, and a long fall through one
cobweb does not gain Minecraft's fall-damage protection.

### 2.3 Mining and loot: wrong in both directions

`ToolTag` has `Shears` but no `Sword` variant. There is no shears item and no
sword item. That alone makes both correct harvest routes unavailable.

The generic mining path then makes the fallback wrong:

- `can_harvest` returns true for hand/every held item because cobweb does not
  set `requires_correct_tool`.
- `break_ticks` uses speed 1 for hand/wrong-tag tools and factor 30 because
  harvest is considered valid.
- Current hand/wrong-tool time is therefore `ceil(4 × 30) = 120` ticks, or
  6 seconds. Minecraft is about 20.05 seconds and drops nothing.
- `resolve_loot` has no cobweb-specific arm. It falls through to generic
  `props.drop`, yielding one string for hand and every tool.
- Shears should yield cobweb itself, but shears do not exist.
- A sword should yield string at effective speed 15 and cost 2 durability,
  but swords do not exist and the viewer/tool-damage path has no per-block,
  per-tool durability-cost model.
- Silk Touch sword should yield cobweb, but enchantments and loot enchantment
  context do not exist.

This is not a small loot-table typo. It requires tool identity, block-specific
effective speed, durability cost, and eventually enchantment context.

### 2.4 Water, lava, piston, fire, and explosion

Fluid flow currently enters air, upgrades same fluid, or schedules
opposite-fluid contact. Cobweb is a non-air, non-fluid cell, so:

- water does not wash it away or drop string;
- lava does not destroy it;
- cobweb effectively blocks both fluids as a solid cell despite having no
  collision.

`BehaviorOutcome.drops` already exists as a `(BlockPos, item key)` channel,
currently used for sapling/plant pops and intended to be shared by fluid
wash-away. That is the natural seam for water/piston string drops, provided
the drop is emitted exactly once.

Piston classification reads `props.push`. Cobweb's default `Normal` makes it
`Movable`. Minecraft destroys it and drops string; it does not count as a
normal pushed block. Changing the row to `PushReaction::Destroy` without drop
emission would silently delete the string, so classification and loot must
land together. The implementation must also check paths where another pushed
block moves into the cobweb cell, not only direct piston-head contact.

Fire is the one requested area where the row data is already correct:
ignite/burn odds are 0, matching nonflammable and no lava ignition. But there
is no fire-spread/ignition engine, so nothing currently proves adjacent fire
or lava behaves correctly. Flowing lava destruction remains missing and must
not be conflated with flammability.

TNT uses a deterministic radius-4 model and destroys non-fluid blocks with
blast resistance below 100. Cobweb will be destroyed, but there is no
Minecraft blast falloff, verified explosion loot/decay, or entity
blast-damage mitigation from being in cobweb.

There is no general destruction-cause loot model distinguishing mined,
water-washed, lava-destroyed, piston-destroyed, and exploded cobweb. That
missing seam is why the generic `props.drop = string` row is dangerous: it
makes one cause look right by making the others wrong.

### 2.5 Spawning, light, support, and tests

Opacity 1 correctly models light diffusion at the row level.

`spawn_surface = false` correctly prevents cobweb itself being treated as a
support surface, but Minecraft's relevant rule is that mobs can spawn inside
cobweb. Current natural-spawn search finds a motion-blocking support, requires
collision plus `spawn_surface`, then checks that the mob AABB is free and not
in fluid. It does not model a spawn position inside a cobweb cell. Because
cobweb has no collision, a mob AABB overlapping a cobweb above valid support
may already be considered free; the exact spawn-position result should be
tested rather than assumed.

Undead sunlight protection from cobweb cover/head overlap is absent; zombie
daylight burning does not query cobweb.

Placement of ordinary blocks against cobweb and sign/painting attachment were
not fully audited. Treat those as verification items when the relevant
placement/attachment systems are touched, not as established parity.

No tests name cobweb. That allowed the wrong map colour, unconditional string
loot, 6-second hand break, piston movability, fluid blocking, and absent
slowdown to ship green.

## 3. Gap ranking

| Priority | Gap | Why it matters |
|---|---|---|
| Blocker | No slowdown or fall-damage cancellation | This is cobweb's defining function; placed cobweb currently does nothing to movement |
| Blocker/high | Hand/wrong tools break in 6 s and drop string; shears/swords missing | Both correct harvest routes are unavailable and the incorrect route is rewarded |
| High | Water/lava/piston destruction absent | Cobweb blocks fluids and is piston-movable instead of being destroyed with cause-specific loot |
| Medium | Map colour 8 instead of 3 | Simple static-row error; should be pinned by test |
| Medium | Jump, mining-rate, and critical-hit interactions absent | Player feel/combat parity remains wrong even after a basic velocity multiplier |
| Medium | Entity-kind exceptions/special cases absent | Spiders/cave spiders/shulkers/vexes exempt; arrows unslowed; falling blocks/items/minecarts/XP have distinct policies |
| Medium/low | Spawn-inside-cobweb and undead sunlight protection absent | World/spawn behavior differs in mineshaft-like spaces |
| Low/deferred | Weaving generation, brewing, structures/loot, paintings/signs, blast mitigation, audio/particles | Real consumers, but they depend on systems that do not exist yet |
| Data-correct, behavior-unverified | Nonflammable / no lava ignition | Odds are 0/0, but no fire engine exists; flowing-lava destruction is separately missing |

## 4. Recommended implementation plan

Dependency order matters. Do not start by changing `props.drop` or push
reaction in isolation; that would trade one wrong loot cause for another.

### Step 1 — Static row correction and pins

- Change map colour 8 → **3**.
- Keep hardness/blast 4/4, opacity 1, emission 0, cutout, full targeting
  shape, no collision, dedicated sound, and ignite/burn odds 0/0.
- Set piston push reaction to `Destroy` only in the same change that emits
  the piston string drop exactly once.
- Add registry/props tests pinning state 620 and every static field above.

### Step 2 — Tool identity, effective speed, durability, and mining loot

- Add `ToolTag::Sword`.
- Add shears item: stack 1, durability 238, effective speed 15 on cobweb and
  leaves and 5 on wool. A single generic tool-speed scalar must not be forced
  to represent all three cases incorrectly.
- Add sword items, or at minimum the sword tool class needed by mining/loot,
  with effective speed 15 on cobweb for every material.
- Represent block-specific effective speed and durability cost explicitly
  rather than forcing cobweb into the generic tier model.
- Mining loot by held tool/enchantment:
  - shears → cobweb;
  - sword without Silk Touch → string, durability cost 2;
  - Silk Touch sword → cobweb when enchantments exist;
  - hand/anything else → nothing.
- Break ticks:
  - shears/sword → 8;
  - hand/wrong tool → verify 400 vs 401 ticks from the 20.0/20.05 s
    discrepancy, then pin it.
- Extend loot context for enchantments when that system lands. Do not fake
  Silk Touch before then.

### Step 3 — Cobweb overlap query

- Add a physics query for AABB overlap with cobweb cells, either separate
  from fluid `Medium` or as an additional overlap flag. Cobweb is not a fluid
  and must not inherit swimming, buoyancy, drowning, or fluid-current
  behavior.
- Use strict AABB/cell overlap and the same loaded-chunk policy as medium
  queries.
- Include swept overlap for fast falls so a player/entity cannot tunnel
  through a one-block web in one tick without contact and fall-distance reset.
- Return enough information for player, mob, item, and falling-block policies
  to differ. A single boolean may be enough for contact, but the movement
  code must branch by entity kind and Weaving state.

### Step 4 — Movement policies

- Living entities: target the verified stuck multiplier and pipeline order.
  The working hypothesis is `(0.25, 0.05, 0.25)`, or `(0.5, 0.25, 0.5)` with
  Weaving, but verify before claiming exact parity.
- Observable checks: about 25% normal horizontal movement, 50% with Weaving,
  mob fall rate about 0.078 blocks/second, severely reduced jump.
- Reset fall distance on cobweb contact, including swept contact.
- Item entities: halt horizontal momentum, slow fall to roughly 27 s/block,
  and suppress merging while in cobweb.
- Falling blocks: apply cobweb slowdown in their separate tick path and drop
  as an item after 30 seconds in JE.
- Exempt spiders, cave spiders, shulkers, and vexes when those kinds exist.
- Keep arrows/projectiles unslowed when projectile entities exist.
- Preserve critical-hit falling state as a separate combat flag if/when
  player combat models it; do not derive it solely from current velocity.
- Verify ice/friction, sneaking, status-effect, and blocking composition
  before claiming the extreme slow cases.

### Step 5 — Destruction causes

Introduce or reuse a destruction-cause/drop channel covering:

- mined with tool/enchantment;
- water wash → string;
- lava flow → no drop;
- piston push → string;
- explosion → verified loot/decay rule.

Specific requirements:

- Fluid flow must be able to enter/replace cobweb under the correct cause
  rather than treating it as an ordinary solid. Java cobweb must not become
  waterlogged.
- Piston classification must destroy cobweb, not count it as a movable block,
  and emit exactly one string on every applicable extension/retraction or
  pushed-block-into-cobweb path.
- Fire spread must respect ignite/burn odds 0 once fire exists. Adjacent lava
  must not ignite cobweb, while flowing lava still destroys it without drop.
- Explosion handling needs verified loot/decay and, later, blast-damage
  mitigation when both target and source are in cobweb.

### Step 6 — Spawn, light, and attachment

- Allow natural spawn positions inside cobweb where Minecraft permits, without
  making cobweb a support surface.
- Undead sunlight checks should account for cobweb above the mob and head
  overlap.
- Verify ordinary block placement against cobweb now; verify sign/painting
  attachment when those systems land.
- Keep opacity 1 and add a light-diffusion regression test so cobweb does not
  drift to air-like 0 or opaque 15.

### Step 7 — Deferred consumers

- Structures and abandoned-camp loot.
- Weaving effect, death generation, and brewing.
- Blast-damage mitigation.
- Minecart/projectile/XP-orb special cases.
- Dedicated audio/particles.

These should be recorded as deferred consumers, not used to block the core
placed-block behavior: slowdown, loot, and fluid/piston destruction.

## 5. Exact tests to add

Registry/static:

- State 620 resolves to `zc:cobweb`; hardness/blast 4/4; opacity 1; emission
  0; map colour 3; cutout; full targeting shape; no collision; ignite/burn
  0/0; push reaction Destroy after drop emission lands.
- Faithful 32x and 64x manifests both contain the cobweb tile.

Mining matrix:

- Hand, pickaxe, axe, shovel, hoe: verified long break time, no loot.
- Shears: 8 ticks, cobweb loot, normal durability cost.
- Every sword material: 8 ticks, string loot, durability cost 2.
- Silk Touch sword, when enchantments exist: 8 ticks, cobweb loot.
- Fortune does not change count.

Fluid/piston/fire matrix:

- Water source/flow from above and side destroys cobweb, drops exactly one
  string, and does not waterlog it.
- Lava source/flow from above and side destroys cobweb with no drop.
- Adjacent fire/lava ignition does not ignite cobweb once fire exists.
- Direct piston push destroys cobweb, emits exactly one string, and does not
  count it toward the movable-block limit.
- Pushed-block-into-cobweb path, if applicable, destroys it and emits exactly
  one string; retraction does not duplicate or resurrect it.

Movement matrix:

- Player horizontal speed in cobweb is about 25% of normal; Weaving raises it
  to about 50% when effects exist.
- Player jump height is severely reduced; block-breaking rate is limited.
- Player/mob fall through one and multiple cobwebs matches the verified
  multiplier/fall-rate target.
- Long fall into one cobweb causes no fall damage, including a swept
  high-velocity crossing.
- Item drop horizontal momentum halts, fall rate is about 27 s/block, and it
  does not merge while in cobweb.
- Falling block slows in cobweb and becomes an item after 30 seconds.
- Spider/cave spider/shulker/vex exemptions and unslowed arrows when those
  entity systems exist.
- Mob AI does not pathfind around cobweb.

Spawn/light/explosion:

- Mob can spawn inside cobweb under valid conditions; cobweb is still not a
  support surface.
- Sky light diffuses through cobweb with opacity 1.
- Undead mob under cobweb or with head inside cobweb does not burn from
  sunlight.
- Explosion destroys cobweb according to blast resistance 4 and the verified
  loot/decay rule; blast mitigation is tested when entity explosion damage
  exists.

## 6. Uncertainties and owner decisions

Uncertainties to verify before exact-parity claims:

1. Hand/wrong-tool break time: Wiki 20.05 s JE vs formula-derived 20.0 s.
2. Exact stuck multiplier, application order, and composition with ice,
   sneaking, status effects, and blocking. Working values are
   `(0.25, 0.05, 0.25)` and Weaving `(0.5, 0.25, 0.5)`, but they need
   decompiled-code or controlled-test confirmation.
3. Explosion loot/decay for cobweb.
4. Exact current spawn result when a cobweb sits above valid support; test the
   AABB/support interaction rather than assuming it already matches.
5. Ordinary block placement against cobweb in the current viewer/sim path.

Owner decisions:

- Should shears/swords land as a small tool wave before cobweb slowdown, or
  should slowdown land first with loot explicitly documented as incomplete?
- Is observable 25%/50% movement enough for the first implementation, or must
  exact internal constants be pulled from decompiled code first?
- Should cobweb overlap be a separate physics query or an extension of
  `MediumOverlap`?
- Does `--` require structures/Weaving/brewing consumers, or only slowdown +
  loot + fluid/piston destruction at the family criteria?
