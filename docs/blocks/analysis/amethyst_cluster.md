# amethyst_cluster — deep analysis and exact-parity plan

Status: studied; block absent entirely.
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json`
/ `items.json` (local `~/workspace/minecraft-data-ref/`), Minecraft
Wiki "Amethyst Cluster" (accessed 2026-12-26), Faithful sparse
clones `~/workspace/faithful-ref/f32|f64`, and the current
ZaCraftntion code cited inline.

## 0. Verdict in one paragraph

`amethyst_cluster` is absent entirely: no states, item, tile,
placement rule, loot, growth stage, or geode source. It is not a
glowing purple cube; it is the mature fourth stage of a directional,
support-attached crystal family. Minecraft gives it **12 states**
(`facing` six directions x `waterlogged`), hardness/blast
**1.5/1.5**, emission **5**, `filterLight` **0**, map colour **24
COLOR_PURPLE**, harp instrument, stack 64, and a rotated cross-plane
model anchored to a sturdy face. Its identity is the renewable
shard loop: budding amethyst randomly advances small -> medium ->
large -> cluster, then a pickaxe harvest pays **4 amethyst shards**
(Fortune can raise the payout to 8/12/16), while hand, another tool,
piston breakage, or another non-pickaxe method pays **2**; Silk Touch
instead pays the cluster item itself. ZaCraftntion has the inert
`budding_amethyst` cube (state 816) and `amethyst_block` (815), but
no buds, cluster, shard item, budding growth, sturdy-face support
system, directional cross geometry, break-context loot, enchantments,
waterlogging semantics, or geodes. Allocation for this block alone:
**12 states / 1 block item / 1 tile**, plus the shared
`amethyst_shard` material item; the complete crystal family is
**48 states / 4 block items / 4 tiles + shard**. Landing an inert
cube or a vertical cross plant would fake parity and lose facing,
support, collision, and harvest identity.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:amethyst_cluster`, block + item, stack 64 | data (block 980, item 1419 in 26.1; block 978, item 1418 in 1.21.11) |
| Block states | 12: `facing=north/east/south/west/up/down` x `waterlogged=false/true`; default `facing=up`, dry | data (states 23404-23415 in 26.1; 23202-23213 in 1.21.11) + Wiki |
| Hardness / blast | 1.5 / 1.5 | data + Wiki |
| Tool | pickaxe is fastest, but **no harvest gate**: hand and wrong tools still produce the non-pickaxe loot | data (no `harvestTools` gate) + Wiki breaking table |
| Emission | 5 | data (`emitLight: 5`) + Wiki |
| Light filtering | `filterLight = 0`; transparent, no face occlusion | data + Wiki |
| Map colour | 24 COLOR_PURPLE | Wiki |
| Note-block instrument | default harp | Wiki |
| Sound | dedicated `amethyst_cluster` sound type plus quiet chime overlay; projectile hit plays its breaking/chime sound | Wiki |
| Flammable | no; does not catch fire from lava | Wiki |
| Waterloggable | yes | data + Wiki |
| Piston | destroyed rather than moved; piston/sticky-piston breakage pays the 2-shard non-pickaxe loot | Wiki; push reaction Destroy inferred from behaviour |
| Renewable | yes, through budding amethyst in geodes | Wiki |

The three bud stages share the same state schema and 1.5/1.5
hardness/blast, with emission 1 (small), 2 (medium), and 4 (large).
They are separate blocks/items, not an `age` property on the cluster.
That distinction matters for loot, models, collision extents, and
Silk Touch: each stage drops its own item under Silk Touch, while
only the mature cluster pays shards without it.

### 1.2 Shape, model, placement, and support

- **Model:** a directional cross model: two rotated cutout planes
  using the single `amethyst_cluster` texture, oriented so the
  crystal grows away from its supporting face. `facing` is the
  growth direction, opposite the support. A floor cluster faces
  `up`; a ceiling cluster faces `down`; wall clusters face
  horizontally away from the wall.
- **Collision/targeting shape:** a centred partial box, not the
  full cell and not the visual cross planes. Wiki collision tables
  pin the mature cluster at **13/16 wide** across the support face
  and **7/16 deep/high** along its facing axis; exact extents should
  still be checked against Mojang's model/shape data before coding
  (`[verify Mojang shape]`). Thus an `up` cluster occupies roughly
  x/z `1.5/16..14.5/16`, y `0..7/16`, rotated for the other facings.
  It is collidable and targetable, but not a full cube, not a valid
  mob-spawn surface, and does not occlude neighbouring faces.
- **Placement:** clicked-face placement. Clicking a valid support
  face places the cluster in the adjacent cell with `facing` equal
  to that face's outward direction. The support is therefore the
  neighbour at `pos - facing`.
- **Support predicate:** the supporting neighbour must present a
  sturdy/full face toward the cluster. Full blocks qualify; some
  partial blocks qualify only on their full face (for example the
  underside of a stair or the full face of a slab). Fences, walls,
  panes, bars, chains, heads, lanterns, cauldrons, anvils, chests,
  pointed dripstone, and other blocks without a suitable full face
  do not. Leaves, big dripleaf, honey block, and chorus flower are
  explicitly excluded even where a simplistic solid/full test might
  accept them. The exact predicate and exclusion set need
  decompiled/tag verification before implementation; do not replace
  it with `opacity == 15`, `FullCube`, or “any collision”.
- **Support loss:** if the supporting face stops being valid, the
  cluster cannot survive and breaks. The break must use the
  non-pickaxe loot path (2 shards for a mature cluster) rather than
  silently deleting it; exact timing/loot for every support-loss
  cause is `[verify]` against decompiled update logic.
- **Water:** the crystal can be waterlogged. Growth into a water
  source produces the waterlogged state; placing into water must
  preserve water rather than damming/replacing it. Flowing-water
  interaction, bucket pickup, and flow-out behaviour belong to the
  shared waterlogging convention and must be pinned there, not
  invented locally.
- **Replacement:** not freely replaceable like grass or wire;
  another block cannot simply overwrite a placed cluster.

### 1.3 Growth and natural generation

- Amethyst geodes generate underground in the Overworld. Their
  inner amethyst/budding-amethyst wall can expose buds and clusters
  on budding faces. Geode shell siblings `calcite`,
  `smooth_basalt`, `amethyst_block`, and `budding_amethyst` already
  exist as rows here, but no geode feature generates them.
- Only a bud/cluster attached to **budding amethyst** participates
  in growth. A Silk-Touch cluster placed decoratively on another
  valid support does not grow or regress; a bud placed on budding
  amethyst can advance even if player-placed.
- On each random tick received by budding amethyst, Java logic has
  a **20%** chance to attempt one update: choose one of six faces;
  if that neighbouring cell is air or a water source, create a
  small bud facing outward (waterlogged if water); if it already
  holds the matching bud stage facing outward, advance it one
  stage; if obstructed or already a mature cluster, that attempt
  does nothing. It does not retry another face in the same attempt.
- Growth sequence is small bud -> medium bud -> large bud ->
  cluster. There is no bone-meal acceleration. The mature cluster
  is terminal.
- Budding amethyst itself is not obtainable, drops nothing even
  with Silk Touch, and is piston-immovable, so the farm stays where
  the geode generated. Those sibling rules are part of the cluster's
  renewable identity, not optional flavour.

### 1.4 Breaking and loot

| Break context | Mature cluster loot |
|---|---|
| Any tool with Silk Touch | 1 `amethyst_cluster` item |
| Pickaxe without Silk Touch/Fortune | 4 `amethyst_shard` |
| Fortune I pickaxe | 4 shards normally; 1/3 chance of 8; mean 5.33 |
| Fortune II pickaxe | 4 normally; 25% chance each of 8 or 12; mean 7 |
| Fortune III pickaxe | 4 normally; 20% chance each of 8, 12, or 16; mean 8.8 |
| Hand, non-pickaxe tool, piston breakage, other non-pickaxe method | 2 `amethyst_shard` |

Important negatives and traps:

- The dump's `drops: [903]` in 26.1 identifies the shard item; it
  does **not** mean one shard, a guaranteed self-drop, or a normal
  schema drop. Count and context come from the loot table.
- Pickaxe is a **yield/speed distinction**, not a harvest gate.
  Setting `requires_correct_tool = true` would wrongly make hand
  mining pay nothing instead of 2 shards.
- Fortune does not turn the payout into a uniform 4-16 roll; it
  uses the discrete multiplier outcomes above. Silk Touch overrides
  shard loot entirely.
- Buds pay nothing without Silk Touch, including piston breakage;
  with Silk Touch each pays its own stage item. A family loot arm
  must not give buds the cluster's 2/4 shards.
- Explosion payout/decay and support-loss timing need loot-table /
  decompiled verification (`[verify]`); do not assume every
  explosion always pays exactly 2 if explosion decay applies.
- No recipe creates a cluster or bud. Shards craft into
  `amethyst_block` (4 in a square), spyglass, tinted glass, and
  calibrated sculk sensor; those consumers are absent here but
  explain why the shard item must land with the family.

### 1.5 Sound and interaction identity

All four stages use the amethyst-cluster sound family and make a
quiet chime overlay on general interaction; a projectile hit also
triggers the breaking/chime sound. This is distinct from
`amethyst_block`'s own chime. Exact event volumes/pitches are audio
data to verify when an audio engine exists; Mojang samples must not
be bundled. There is no redstone output, container, comparator
signal, or use-on-block action.

## 2. Current ZaCraftntion behaviour

- **Absent entirely:** grep finds no `amethyst_cluster`,
  `amethyst_bud`, or `amethyst_shard` in `crates/`. There are no
  registry states, block item, shard item, tile registration,
  placement arm, loot arm, recipe, or tests for the cluster.
  `docs/blocks/BLOCK-LIST.md` still lists `amethyst_cluster` and the
  three buds unstudied at analysis time; this analysis does not
  change that list.
- **Siblings are inert cubes:** `amethyst_block` is state 815 and
  `budding_amethyst` state 816 (`crates/zc-registry/src/builtin.rs`),
  both opaque cubes with Faithful tiles 342/343 and stack-64 block
  items. Their props arms set blast 1.5, map 24, generic
  `SoundGroup::Stone`, any-pickaxe tier, and `requires_correct_tool`;
  budding has `drop = None` with a comment deferring piston-Block.
  Budding does **not** set `random_tick`, has no growth arm, and its
  push reaction remains Normal, so it cannot produce a cluster and
  can currently be moved by pistons contrary to Minecraft.
- **No shard economy:** without `zc:amethyst_shard`, even a manually
  added cluster could not pay its defining loot, and the existing
  amethyst block has no 4-shard crafting source.
- **Geometry host is inadequate:** `BlockShape` offers Empty,
  FullCube, slab halves, single-box NonFull, and vertical Cross.
  Meshing renders NonFull as one stretched box from
  `non_full_extents` (fallback centred 8/16 cube) and Cross as
  vertical diagonal planes. Physics duplicates NonFull extents in
  `crates/zc-physics/src/shapes.rs`. Neither side can express a
  six-facing rotated cross model plus a separate 13/16 x 7/16
  collision/targeting box without new descriptor-driven geometry.
  Reusing Cross would make wall/ceiling clusters stand upright;
  reusing NonFull would repeat the lever/candle stretched-box fake.
- **Placement host is inadequate:** `try_place` in
  `crates/zc-sim/src/interaction.rs` knows `hit.face` and already
  orients pistons, command blocks, and logs, but has no attached-
  crystal arm, no sturdy-face predicate, and no general support
  validation beyond saplings/ground plants/wheat. It would need to
  derive `facing = hit.face`, validate the clicked support face,
  and select dry/waterlogged state from the destination cell.
- **Neighbour updates are schedule-only:** `BehaviorEngine::
  neighbor_changed` returns scheduled requests; it does not perform
  immediate support pruning with loot. Existing plant pops are
  special cases and do not provide a general attached-block
  support-loss channel. A cluster whose support is mined would
  float, pop late, or pop lootlessly unless that seam is built.
- **Random-tick host exists, growth arm does not:** `zc-sim`
  samples random ticks and `BehaviorEngine::random_tick` dispatches
  leaves/saplings/farmland/wheat/grass for rows with
  `random_tick = true`. Budding amethyst is not enrolled and there
  is no 20%-one-face crystal growth module.
- **Loot host cannot express the table yet:** `resolve_loot` in
  `crates/zc-items/src/lib.rs` receives only the block definition,
  held item definition, and RNG; it first returns nothing when
  `can_harvest` fails, and its comment explicitly defers
  Fortune/Silk Touch context. It has no break-method input
  (player/piston/explosion/support loss), no enchantment context,
  and no shard item to return. Schema `props.drop` can express only
  one guaranteed item.
- **Waterlogging is only a state precedent:** leaves and mangrove
  roots encode waterlogged variants, but there is no general fluid
  semantics for placement into water, flow out of a waterlogged
  crystal, bucket interaction, or growth into a water source.
  Allocating the 12 states is therefore an append-only convention
  decision, not proof of water behaviour.
- **Textures:** Faithful `amethyst_cluster.png` exists in both
  sparse clones (32x32 in f32, 64x64 in f64) with a
  `strict_cutout` mipmap `.mcmeta`; it is a single-frame tile, not
  an animated strip. The three bud tiles likewise exist. None is
  bundled in `faithful-32x`/`faithful-64x`, registered in
  `pack.toml`, or assigned a tile id.
- **Generation/audio/enchantments absent:** no geode feature in
  terrain/structures, no dedicated amethyst sound group or audio
  engine, no projectile-hit sound hook, no `instrument` field, and
  no Fortune/Silk Touch system.

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | No cluster/bud states, items, tiles, or shard item | high (identity) | registry/items/meshing/render |
| 2 | No six-facing rotated cross model; single-box/vertical-cross hosts would fake it | high (visual identity) | meshing |
| 3 | No directional 13/16 x 7/16 collision/targeting extents; meshing/physics tables duplicated | high | registry/physics/meshing |
| 4 | No sturdy-face support predicate, clicked-face placement arm, or support-loss break with loot | high | registry/sim/behavior |
| 5 | Budding amethyst inert: no random-tick growth, wrong piston mobility | high (renewable loop) | registry/behavior |
| 6 | No break-context/enchantment loot: pickaxe 4 vs other 2, Fortune discrete outcomes, Silk self-drop | high | items/behavior/sim |
| 7 | No geode generation; no survival source for budding/cluster/shards | high | terrain/structures |
| 8 | Waterlogged states have no fluid semantics (place/grow/flow/bucket) | medium | behavior/sim/fluids |
| 9 | Dedicated sound/chime/projectile hit absent; no Amethyst sound group/audio | low-medium | registry/render/audio |
| 10 | No `instrument` field for harp; no pin tests | low | registry |

Explicit negatives to pin: no harvest gate, no recipe, no bone-meal
growth, no growth away from budding amethyst, buds never pay shards,
Silk Touch pays the stage item instead of shards, budding never
drops or moves, cluster is not a full cube/spawn surface/light
blocker, and decorative placement does not make it renewable.

## 4. Plan (dependency order)

1. **Family descriptor first** (registry): one amethyst-crystal
   descriptor covering small/medium/large/cluster with stage,
   emission 1/2/4/5, model tile, collision width/depth, loot class,
   and state layout `facing x waterlogged`. Allocate all 48 states
   together if the waterlogging convention is approved; otherwise
   record dry-only allocation as a deliberate append-only risk.
   Props: hardness/blast 1.5, opacity 0, emission by stage, map 24,
   pickaxe-fastest with `requires_correct_tool = false`, push
   Destroy, flammable 0/0, spawn surface false, sight-opaque false.
   Add the four block items and `zc:amethyst_shard`; bundle the four
   Faithful tiles in both packs with cutout handling.
2. **Directional geometry** (meshing/physics): descriptor-driven
   rotated cross planes for all six facings, shared collision and
   targeting extents rotated from the stage box, and face-culling
   that treats the crystal as non-occluding. Remove the need to
   duplicate extents by hand in meshing and physics, or add a guard
   test proving both tables agree for every stage/facing. Verify
   exact stage extents against Mojang data before pinning tests.
3. **Support system** (registry/sim/behavior): implement a general
   sturdy-face predicate with the crystal exclusion set, clicked-
   face placement (`facing = hit.face`), destination-water state
   selection, and immediate neighbour-update support pruning that
   breaks through the non-pickaxe loot channel. Test full blocks,
   slab/stair full faces, fences/panes/leaves/honey exclusions,
   ceiling/wall placement, and support mined/pistoned away.
4. **Loot context** (items/behavior/sim): extend loot resolution
   with break method and enchantment context. Mature cluster:
   Silk -> self; pickaxe -> 4 plus Fortune discrete multiplier;
   otherwise -> 2 shards. Buds: Silk -> own item; otherwise
   nothing. Wire player mining, piston destruction, support loss,
   and explosion through the same context instead of schema drop.
   Pin Fortune I/II/III distributions with seeded RNG tests.
5. **Budding growth** (registry/behavior): set budding amethyst
   `random_tick = true`, push reaction Block, and add the exact
   20% one-random-face attempt into air/water source or matching
   outward bud. Preserve waterlogged state when advancing in
   water. Test obstructed-face no-retry, mature-face no-op,
   player-placed bud on budding, and decorative bud elsewhere not
   growing.
6. **Geode generation** (terrain/structures): layered geode feature
   with smooth-basalt/calcite/amethyst shell, budding fraction,
   hollow interior, exposed-face buds/clusters at plausible stages,
   and water filling where Mojang data requires it. Use Mojang
   feature parameters; do not fake with an ore scatter band.
7. **Shard consumers and polish:** 4 shards -> amethyst block
   recipe (one-way), spyglass/tinted-glass/calibrated-sensor when
   those land; `SoundGroup::AmethystCluster` data now, chime and
   projectile-hit sounds with original/licensed audio later;
   harp in the shared instrument table.

## 5. Architecture blockers

- **Multi-box/rotated model geometry:** shared with candle, lever,
  torch, stairs, doors, rails, panes, and other custom models.
  Amethyst additionally needs model orientation decoupled from a
  smaller collision box.
- **Sturdy-face predicate + immediate neighbour updates:** shared
  with torches, ladders, vines, glow lichen, cocoa, signs, and
  support-attached blocks generally. Schedule-only cleanup is
  observable-wrong and lootless pops break the shard economy.
- **Break-context loot:** player tool, piston, explosion, and
  support loss must reach one loot resolver with Fortune/Silk
  context. This is the same channel needed by beds, containers,
  cocoa, chorus, and other context-sensitive drops.
- **Waterlogging convention:** allocating `waterlogged=true` states
  before fluid semantics exist is a one-way append-only choice;
  it should be decided family-wide, not per block.
- **Structure/feature generation:** geodes need a real feature
  placer, not terrain noise bands.
- No block entity, GUI, redstone, or per-stack payload is needed;
  once geometry/support/loot/growth exist, the family is tractable.

## 6. Owner questions

1. Land all four crystal stages + shard as one family wave
   (recommended), or cluster alone first even though it cannot
   grow or be obtained in Survival?
2. Allocate all 12 states per stage now, including waterlogged,
   or dry-only 6 until the shared waterlogging convention is set?
3. `--` criteria: hold until support + geometry + loot + budding
   growth + geode source work end-to-end (recommended), or accept
   a Creative-decorative cluster earlier?
4. Geode timing: with the structures engine, or earlier as a
   terrain feature now that all shell block rows exist?

## 7. Uncertainties

- Exact collision extents for each stage `[verify Mojang shape]`;
  13/16 width and 7/16 depth for the mature cluster are Wiki-table
  values, not yet checked against decompiled shape construction.
- Exact sturdy-face predicate and exclusion list `[verify
  decompiled/tags]`; Wiki examples are not a complete predicate.
- Support-loss and explosion loot timing/decay `[verify loot table
  / decompiled]`; the 2-shard non-pickaxe rule is certain for
  hand/piston-style breakage, but every destruction cause should be
  pinned before wiring.
- Geode size/depth/rarity, budding fraction, initial bud-stage
  distribution, crack and water-filling rules `[verify Mojang
  feature data]`.
- Chime volumes/pitches and projectile-hit event details `[verify]`
  when audio lands; no Mojang samples may be bundled.
