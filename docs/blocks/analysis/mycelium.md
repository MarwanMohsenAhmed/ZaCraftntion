# mycelium — deep analysis and exact-parity plan

Block: `minecraft:mycelium` → ZaCraftntion `zc:mycelium`, state
**679**, tiles **213** top / **214** side (dirt tile underneath).
Analysed in the working tree at HEAD `1c3191b` (registry 744
states, tiles 285; mycelium landed in wave 26). Sources:
PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps (block and
item rows read directly), Minecraft Wiki `Mycelium` (spread,
decay, tags, interactions). Conflict order: official > structured
dump > Wiki. The dump carries no behaviour, map colour, sound, or
tag data, so those are Wiki-sourced.

## 0. Verdict in one paragraph

The landed row is a correct-looking inert cube, not yet mycelium.
Exact today: one opaque full cube at state 679, hardness/blast
**0.6/0.6**, shovel-fastest with no harvest gate, map colour **24
COLOR_PURPLE**, grass sound, Faithful top/side tiles in both packs
with dirt underneath, stack-64 block item, normal piston push,
non-flammable, friction 0.6. Missing is everything that makes the
block itself: **random-tick spread to dirt and decay back to dirt**
(`random_tick` is false and behaviour dispatch names only grass),
the **snowy state** (Minecraft has two states; we have one), the
correct **drop** (normal mining must drop dirt and only Silk Touch
drops mycelium — ours drops itself, making it freely renewable by
hand), **mushroom support at any light level** (the placement gate
actually refuses mushrooms on mycelium because the soil predicate
excludes it), shovel-to-dirt-path conversion, spore particles,
mushroom-fields generation, and every tag consumer (mooshroom
spawning, enderman holdable, huge-mushroom placement). `--` held
until spread/decay + drop + mushroom support land; snowy state,
particles, and generation are recorded system deferrals.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified, identical in 26.1 and 1.21.11 apart from ids:
block id 373 (26.1) / 372 (1.21.11), **2 states** from the single
property `snowy` bool (26.1 states 8918–8919, default = snowy
false; 1.21.11 states 8717–8718), hardness **0.6**, resistance
**0.6**, filterLight **15**, emitLight 0, transparent false,
material `mineable/shovel`, stack 64, renewable. Item row exists
(26.1 item id 423, stack 64). The dump's drop list is item id 28
= **dirt**, confirming the normal-mining drop.

Wiki infobox: flammable No, does not catch fire from lava, **map
colour 24 COLOR_PURPLE**, note-block instrument default (harp),
sound type **grass**. Full opaque cube: collision, targeting, and
light occlusion are the unit cube; it is a redstone conductor by
opacity, piston push reaction normal, and mobs can stand/spawn on
it subject to biome rules (see §1.6 — the famous "no hostile
spawns" rule belongs to the mushroom-fields biome, not the block).

Breaking times (Java): hand 0.9 s (18 ticks), wooden shovel 0.45,
stone 0.25, iron/diamond 0.15, golden 0.1. The shovel is
speed-only: hand and wrong tools still harvest the drop.

Textures: purple-grey top, dirt side with a mycelium fringe at the
top edge, plain dirt bottom. The `snowy=true` state swaps in the
snowy side/top treatment shared with grass block and podzol. The
block constantly emits small spore-like ambient particles from its
top surface — a defining visual, not decoration.

### 1.2 Obtaining

- Mining with any tool **without Silk Touch**, or by hand, drops
  **1 dirt**. Only a Silk Touch tool drops the mycelium block
  itself. There is no recipe.
- Natural source is the mushroom fields biome, where it forms the
  surface in abundance. Endermen can pick it up and drop the held
  block when killed.
- Renewability is by **spread** (§1.3): one silk-touched block can
  convert an arbitrary dirt field, which is the survival loop.

### 1.3 Spread and decay (random tick)

Mycelium is a spreading dirt variant, mechanically the grass-block
algorithm with a different result block:

- On random tick, if the light level **above the source is ≥ 9**,
  it makes spread attempts to dirt blocks within **one block
  horizontally, one up, or three down** (the same 3×5×3 attempt
  box grass uses: dx/dz ∈ −1..=1, dy ∈ −3..=+1, four attempts
  [attempt count verify against decompiled
  `SpreadingSnowyDirtBlock` before encoding; grass parity is the
  working assumption]).
- A target dirt converts only if the light above it is **≥ 4** and
  it is not covered by a light-impeding or opaque block (fluid
  cover also blocks conversion).
- **Decay**: covered by a light-impeding block with light above
  **below 4**, mycelium reverts to dirt on random tick. Transparent
  covers (including water) kill it the same way when they drag the
  light above to the threshold and the surroundings do not
  compensate. Exact boundary (`< 4` vs `≤ 4`) is stated
  inconsistently on the Wiki; pin it from the decompiled
  `canSurvive` brightness test, shared with grass, before encoding
  — do not encode two different boundaries for grass and mycelium.
- If a plant sits on dirt that mycelium spreads into, the plant
  **pops off and drops as an item** (conversion is not a valid
  support change for ordinary plants; mushrooms are the exception
  class — which plant classes pop vs survive is [verify] against
  the support predicates, sugar cane being the documented pop
  case).
- Spread competes with grass for the same dirt; whichever random
  tick converts first wins, and neither converts the other's
  finished block (targets are dirt only).

### 1.4 Snowy state

`snowy=true` when a snow layer, snow block, or powder snow sits
directly on top; the state is derived from the block above on
placement/neighbour update, exactly like grass block and podzol.
It changes only the side/top appearance. Snow cover also interacts
with decay: a snow layer is not opaque, so snowy mycelium does not
die merely for being snow-covered [verify light test with snow
layer above].

### 1.5 Interactions and support identity

- **Shovel use** converts mycelium to **dirt path** (1 durability,
  flatten sound), same as grass/dirt/podzol/coarse/rooted dirt.
- **Hoe use does not till it** — explicit negative. The workaround
  chain is shovel → dirt path → hoe → farmland.
- **Mushrooms**: red/brown mushrooms can be placed, survive, and
  spread on mycelium at **any light level**, overriding the usual
  light ≤ 12 requirement (tag
  `overrides_mushroom_light_requirement`, shared with podzol and
  nylium). Huge mushrooms can grow from mushrooms planted on it
  (tags `huge_red_mushroom_can_place_on`,
  `huge_brown_mushroom_can_place_on`), as on dirt/grass/podzol.
- It is a valid support soil for saplings and ordinary ground
  plants (dirt-family soil), and supports big dripleaf and warped
  fungus per its tags.
- Sniffers cannot dig on mycelium (negative; sniffer system
  absent).
- Bone meal has no direct mycelium action [verify negative before
  the bone-meal wave sweeps dirt-family blocks in by analogy with
  grass].

### 1.6 Tags and world identity

Java block tags (Wiki): `enderman_holdable`,
`huge_red_mushroom_can_place_on`,
`huge_brown_mushroom_can_place_on`, `moss_replaceable`,
`lush_ground_replaceable`, `mooshrooms_spawnable_on`,
`overrides_mushroom_light_requirement`, `supports_big_dripleaf`,
`supports_warped_fungus`, `mineable/shovel`, `grass_blocks`.
Item tag: `grass_blocks`.

Generation identity is biome-level: mushroom fields surface is
mycelium with huge mushrooms and mooshrooms, and hostile mobs do
not spawn naturally there. That spawn suppression must **not** be
encoded as a block property (`spawn_surface=false` would be wrong:
player-placed mycelium elsewhere is a normal spawn surface, and
mooshrooms specifically spawn on it).

## 2. ZaCraftntion today

- `crates/zc-registry/src/builtin.rs`: `MYCELIUM` = 679,
  `opaque_cube("zc:mycelium", 0.6, ToolTag::Shovel)`; props arm
  sets blast 0.6, map 24, `SoundGroup::Grass`. Everything else is
  default: friction 0.6, push Normal, ignite/burn 0,
  `random_tick=false`, no harvest gate, spawn surface true (via
  the opaque-cube default), and — critically — **drop defaults to
  the block's own key**, so mining drops mycelium itself.
- `crates/zc-meshing/src/tiles.rs`: top 213 / side 214 / dirt
  bottom; both Faithful packs carry the tiles. No snowy variant
  arm (no snowy state exists to arm).
- `crates/zc-items/src/lib.rs`: stack-64 `block_item` row exists,
  so Creative placement and `/give` resolve. No loot arm, no Silk
  Touch anywhere in the items engine.
- `crates/zc-behavior/src/grass.rs` implements the full
  spread/decay algorithm but hard-codes `GRASS_BLOCK` /
  `GRASS_BLOCK_SNOWY` as source and result; dispatch in
  `crates/zc-behavior/src/lib.rs` names only those two states.
  Mycelium never random-ticks.
- Support predicates exclude it: `sapling_can_survive_on` lists
  dirt/grass/coarse/podzol/muddy-roots/mud but not 679 (its own
  doc comment says mycelium joins "when those blocks land" — it
  has landed, the predicate was not updated). Consequences:
  saplings and ground plants refuse placement on mycelium in
  `zc-sim`, and placed ones pop via `step_ground_plant`.
  Mushrooms get the `opaque_below` exception in the pop check, so
  a mushroom placed by command survives — but the placement gate
  still refuses hand-placing one on mycelium, and there is no
  light-level rule at all in either direction (mushrooms currently
  survive in full sunlight on any opaque block, which is wrong
  everywhere except mycelium/podzol/nylium).
- Terrain has five biomes (Ocean/Plains/Forest/Desert/RockyHills);
  no mushroom fields, so no natural source. No mooshroom or
  enderman entities, no huge mushrooms, no particles system, no
  use-on-block seam for shovel flattening, no dirt path block.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Static row | 0.6/0.6, shovel, map 24, grass sound, opaque cube | exact | — |
| States | 2 (`snowy` bool) | 1 (679 only) | M |
| Drop | dirt; self only with Silk Touch | self always | **H** |
| Spread | random tick, light ≥9 source, 3×5×3 dirt targets, ≥4 + uncovered | absent | **H** |
| Decay | covered + light <4 → dirt, random tick | absent | **H** |
| Plant pop on conversion | plant above converted dirt pops with drop | n/a (no spread); pop loot channel partial | M |
| Mushroom support | place/survive/spread any light; huge-mushroom base | placement refused; no light rule anywhere | **H** |
| Soil support | saplings/plants plant on it | predicate excludes 679 | M |
| Shovel flatten | → dirt path | no use-on-block seam, no dirt path | M |
| Hoe negative | cannot till | accidentally correct (no tilling at all) | pin |
| Particles | ambient spores | no particle system | L |
| Generation | mushroom-fields surface | biome absent | M |
| Tags/consumers | mooshroom spawn, enderman hold, moss/lush replaceable | no tag system/consumers | M |
| Instrument | harp (default) | no instrument field (shared) | L |

## 4. Exact-parity plan (dependency-ordered)

1. **XS data fixes (registry/items, no new states):**
   `p.drop = Some("zc:dirt")` and `p.random_tick = true` on the
   mycelium arm; add 679 to `sapling_can_survive_on`. Pin tests:
   mining drops dirt, hand harvests, map/blast/sound values. This
   alone removes the free-renewability bug. Silk Touch self-drop
   waits for the enchantment context in the loot engine — record
   the contract now (silk → `zc:mycelium`, otherwise dirt) so the
   generic silk sweep covers grass/podzol/mycelium together.
2. **Generalise spreading dirt (zc-behavior):** parameterise
   `grass.rs` by a small descriptor — source states, result state,
   decay result — instead of hard-coded grass ids, then dispatch
   mycelium through the same `can_survive`/attempt-box code. One
   algorithm, two rows; podzol must **not** join (it does not
   spread). Resolve the `< 4` vs `≤ 4` decay boundary and the
   attempt count from decompiled data once, for both blocks.
   Conversion must pop a non-mushroom plant above the target with
   its loot — that needs the loot-roll intent channel on
   `BehaviorOutcome` already owed to ground-plant support pops;
   land them together, replacement-overwrite staying lootless.
3. **Mushroom light rule (zc-sim + zc-behavior):** introduce the
   `overrides_mushroom_light_requirement` predicate as data
   (mycelium, podzol, nylium when it lands) consulted by mushroom
   placement, support pop, and future spread: on those soils any
   light is legal; elsewhere light ≥ 13 at the mushroom pops it
   with drop on update. This fixes the current sunlight-mushroom
   error everywhere, not just on mycelium.
4. **Snowy state (registry/meshing, append-only):** append one
   `zc:mycelium_snowy` state (id claimed by the parent at
   allocation time, not here), reuse the existing snowy side/top
   tiles (0 new tiles), derive from snow/snow-block/powder-snow
   above via the same neighbour-derivation grass 124 and podzol
   173 are waiting on — land all three in the snow wave, not
   mycelium alone. Creative inventory must hide the snowy variant.
5. **Use-on-block seam consumers:** shovel flatten mycelium →
   dirt path when dirt path lands (shared dirt-family table);
   pin the hoe negative in the tilling table so mycelium/podzol
   are refused explicitly, not by omission.
6. **World systems:** mushroom-fields biome in terrain (surface
   mycelium, huge mushrooms, mooshroom spawns, hostile-spawn
   suppression as a biome rule), ambient spore particles when the
   particle system exists, enderman holdable and moss/lush
   replaceable when those systems land. Huge-mushroom growth
   consumes the `can_place_on` predicate from step 3.

Allocation summary: **+1 state** (snowy), **0 tiles**, **0 items**.
No architecture blocker beyond the already-recorded loot-intent
channel, use-on-block seam, and snow derivation.

## 5. Owner questions

1. `--` after steps 1–3 (spread/decay/drop/mushroom rule), with
   snowy/particles/biome as named deferrals — or hold for the
   mushroom-fields biome so the block is survival-reachable
   without Creative? Recommendation: steps 1–3, since spread
   makes one silk-touched block renewable and the biome is a
   terrain wave of its own.
2. Generalise `grass.rs` now (descriptor) or duplicate a
   mycelium module and merge later? Recommendation: descriptor
   now — the decay-boundary question must be answered once.
