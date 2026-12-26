# chorus_plant — deep analysis and exact-parity plan

Status: studied; block absent entirely from ZaCraftntion.
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json` /
`items.json` / `foods.json` (local `~/workspace/minecraft-data-ref/`),
Minecraft Wiki "Chorus Plant" (accessed 2026-12-26), Faithful sparse
clones `~/workspace/faithful-ref/f32|f64`, and the current
ZaCraftntion code cited inline.

## 0. Verdict in one paragraph

`chorus_plant` is absent: no states, no item, no tile, no behaviour
(`grep -rin chorus crates/` returns nothing; only the BLOCK-LIST rows
for `chorus_plant` / `chorus_flower` exist). It is not a cube but a
**six-direction connection-state branching plant**: 64 states
(`down/east/north/south/up/west` booleans, dump-verified identical in
26.1 block 656, states 14642–14705, and 1.21.11 block 654, states
14440–14503), hardness/blast 0.4/0.4, axe-fastest with no harvest
gate, `filterLight = 1`, map colour 24 COLOR_PURPLE, wood sound,
one Faithful tile (`chorus_plant.png`, present in both f32 and f64
clones). Its identity is three systems, none of which exist here:
(1) neighbour-derived connection bits driving a multi-box
core-plus-arms model (the same geometry hole as fence/pane/stairs,
but six-directional instead of four); (2) a structural support rule
whose failure cascades — felling the trunk breaks everything above,
each block paying a 50% chorus-fruit roll; and (3) the chorus
flower growth algorithm that produces the plant in the first place
(plant itself never grows; only `chorus_flower` age 0–5 does).
The block item is Creative-only in Minecraft — survival breaking
pays 0–1 chorus fruit, never the block, not even with Silk Touch —
so a naive self-drop cube landing would be wrong in three separate
ways (shape, drop, support). Allocation to land: **64 states,
1 tile, 1 block item + 1 fruit item** (fruit is the loot and the
purpur-chain input; popped fruit waits on the furnace).

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:chorus_plant`, block + item, stack 64 | data (item 325 in 26.1) |
| Block states | 64 = 6 booleans `down/east/north/south/up/west` | data, both versions |
| Default state | all connections `true` (14705 / 14503) [verify bit order] | data `defaultState = maxStateId` |
| Hardness | 0.4 | data + Wiki |
| Blast resistance | 0.4 | data (`resistance`) + Wiki |
| Luminous | no (emission 0) | data |
| Light filtering | `filterLight = 1` (nearly transparent to light) | data |
| Tool | axe fastest, **no harvest gate** — any tool/hand drops | data `plant;mineable/axe`, no `harvestTools` |
| Drops | 0–1 chorus fruit, 50% each, Fortune no effect; never itself, Silk included | Wiki + data `drops: [1284]` = chorus_fruit |
| Map colour | 24 COLOR_PURPLE | Wiki |
| Sound | wood group (changed from grass in 1.14-era) | Wiki |
| Flammable | no (ignite 0 / burn 0) [verify] | Wiki |
| Piston | breaks when pushed/pulled (destroy reaction) [verify] | Wiki |
| Note block instrument | bass [verify — wood-sound blocks are bass] | Wiki |
| Beacon base / fuel / compost | no / no / no [verify compost] | Wiki |
| Waterloggable | no | data (no `waterlogged` property) |

Mining times (hardness 0.4, axe): hand 0.6 s, wooden axe 0.3 s,
stone/copper 0.15 s, iron 0.1 s, diamond/netherite/golden ~0.1 s
(Wiki table; exact tick rounding [verify] against the mining
formula already in `zc-items`).

### 1.2 Connection states and model

Each boolean says whether the plant extends an arm from its centre
toward that neighbour. Connections are **derived, not chosen**:
a direction is `true` when the neighbouring cell holds chorus
plant, chorus flower, or — downward only — end stone [verify the
exact predicate against decompiled `ChorusPlantBlock`; the Wiki
support text implies end stone counts below, and flower tips cap
branch ends]. The model is multipart: a central core plus one arm
box per true direction, all textured with the single
`chorus_plant` tile. Exact box extents (core and arm cross-section)
are `[verify]` against the Mojang model JSON — do not guess them;
the collision/outline shape is the union of the same boxes, so a
straight trunk segment is a centred column, not a full cube, and
you can walk past its corners. This is the fence/pane multi-box
problem extended to six directions and vertical arms.

### 1.3 Support rule and cascade (the identity)

Chorus plant breaks automatically (50% fruit roll per block) when
its surroundings are invalid. Wiki wording, both clauses:

1. A plant with at least one horizontally adjacent chorus plant
   breaks unless at least one vertically adjacent block is air.
2. A plant breaks unless the block below is chorus plant or end
   stone, **or** any horizontally adjacent block is a chorus plant
   that itself sits above chorus plant or end stone.

Consequence: breaking one trunk block generally fells everything
above it in a same-tick cascade, each block rolling its 50% fruit
drop; flowers caught in the cascade drop nothing (flowers only
drop when broken directly / shot / exploded — that asymmetry is
the farm-harvest skill: shoot flowers first, then chop). The
cascade is neighbour-update driven and immediate; a delay-1
scheduled pop would be observable-wrong (floating segments for a
tick, wrong drop timing) — same immediate-update seam as
sponge/bed/stairs/fence.

Placement: the item exists only in Creative/`/give`. Placing it
must run the same connection derivation and support check as
growth-produced plant [verify: does a Creative-placed unsupported
plant pop immediately, or only on neighbour update?].

### 1.4 Obtaining and the chorus chain

- **Natural generation:** chorus trees on the outer End islands
  (End Highlands / Midlands / Barrens), typically 10–15 blocks
  tall, up to ~22; generated by simulating flower growth.
- **Farming:** plant a chorus flower on end stone — works in any
  dimension, any light level. The flower grows (random tick,
  age 0→5, branching), converting its cell to chorus plant and
  sprouting new flowers at branch tips; age-5 (purple) flowers
  stop. Bone meal has no effect. Unrestricted plant: 5–22 tall,
  1–8 flowers (avg ~3.7). Growth algorithm details belong to the
  `chorus_flower` analysis; plant is its output, never its driver.
- **Harvest:** 0–1 chorus fruit per plant block (50%). Fruit:
  food 4 hunger / 2.4 saturation (data `foods.json`), eating
  teleports the eater randomly within ±8 blocks and negates fall
  damage; smelting fruit → popped chorus fruit (0.1 XP), and
  4 popped → 4 purpur blocks (purpur row already landed, state
  688, currently creative-only for exactly this reason), plus
  end rod recipe (popped fruit + blaze rod).
- **Negatives pinned:** no crafting recipe for the plant block;
  Silk Touch does **not** recover it; Fortune does not change
  the fruit roll; the plant block itself is not food/fuel.

### 1.5 Consumers and interactions

- Endermen do not pick it up [verify]; it is not a valid support
  for chorus flower (end stone only — the flower-on-plant
  negative matters for the growth algorithm).
- Fire: non-flammable despite plant material [verify]; lava
  contact behaviour is the generic destroy/fluid rule.
- Comparator / redstone: none (not a conductor in any special
  sense; `filterLight 1` means it must not relay strong power
  like an opaque cube — conductor derivation must not classify
  it opaque).
- Sculk/vibration: no special interaction.
- End-city / outer-island generation and the End dimension are
  the natural source; an Overworld farm needs only end stone
  (landed, state 681) + flowers, so farming parity does not
  strictly wait on the dimension — only the first flower does.

## 2. Current ZaCraftntion behaviour

- Nothing: no `zc:chorus_plant` state, item, tile, loot arm, or
  behaviour. `zc:chorus_fruit` / `zc:popped_chorus_fruit` items
  also absent, so even the loot target does not exist.
- Neighbouring pieces that do exist: `end_stone` (681) and
  `end_stone_bricks` (682) landed wave 27; `purpur_block` (688)
  and `purpur_pillar` (689, y-axis only) landed wave 28;
  Faithful `chorus_plant.png` / `chorus_flower.png` /
  `chorus_flower_dead.png` verified present in both sparse
  clones, none copied into the bundled packs yet.
- Machinery that would be (mis)used by a naive landing:
  `BlockShape::NonFull` renders one box from
  `non_full_extents` in `crates/zc-meshing/src/mesher.rs`
  (centred 8/16 fallback), physics has its own duplicated
  extents table — a single centred box is exactly the
  "small blocks look wrong" class already flagged for
  torch/lantern/lever, and here it would also collide wrong
  (full-height column vs arm union).
- `neighbor_changed` in `crates/zc-behavior/src/lib.rs` is
  schedule-only; there is no immediate neighbour-recompute seam
  for connection bits or the support cascade, and no loot-roll
  intent channel distinguishing cascade-pop (50% fruit) from
  direct break (50% fruit) from replacement-overwrite (nothing)
  — plant pop today is lootless.
- No food system, no teleport-on-eat, no furnace/smelting, no
  End dimension or outer-island generation, no chorus flower.

## 3. Gap table

| # | Gap | Severity | Blocked on |
|---|---|---|---|
| 1 | Block absent: 64 connection states, item, tile | H | allocation decision (64 states, append-only) |
| 2 | No multi-box union geometry (core + ≤6 arms) shared by meshing/physics/raycast | H | shared multi-box shape model (stairs/fence/pane) |
| 3 | No connection derivation on place/neighbour change | H | immediate neighbour-update seam |
| 4 | No support rule / cascade pop with 50% fruit roll | H | immediate seam + loot-roll intent channel |
| 5 | No chorus fruit item; loot arm (0–1, 50%, Fortune-immune) unrepresentable | M | item row + loot arm (XS once block lands) |
| 6 | No chorus flower (age 0–5) growth algorithm — plant has no survival producer | H | flower wave; random-tick dispatch exists |
| 7 | `filterLight 1` / non-conductor identity vs opaque-cube defaults | M | props row care (opacity 1, sight, conductor flag) |
| 8 | Piston destroy reaction, flammability 0/0, instrument — unrecorded | L | props row + instrument field |
| 9 | No End dimension / outer-island generation (natural source) | M | dimension wave; farm path needs only end stone + flower |
| 10 | Fruit eating (food + ±8 teleport + fall negation), smelting to popped, purpur/end-rod recipes | M | food + furnace waves |

## 4. Dependency-ordered plan

1. **XS data prep (no states):** add `zc:chorus_fruit` material
   item so loot/recipe references resolve when the block lands;
   copy `chorus_plant.png` into both Faithful packs only in the
   landing commit (tile count must match code).
2. **Shared multi-box shape model** (with stairs/fence/pane):
   per-state list of AABBs consumed identically by meshing,
   physics collision, and raycast targeting; chorus is the
   six-direction proving case (arms up/down as well as sideways).
   Verify core/arm extents from the Mojang model before coding.
3. **Immediate neighbour-update seam:** connection recompute and
   support check run in the update itself, cascade included,
   with loot-roll intent (cascade/direct = 50% fruit roll,
   overwrite = nothing). Same seam as sponge/bed/fence.
4. **Allocate 64 states** append-only, default = all-connected
   to mirror Minecraft's default state; creative inventory
   shows one entry (variant hiding, as leaves/wool families).
   Props: 0.4/0.4, axe-fastest no gate, opacity 1, map 24,
   wood sound, push Destroy [verify], ignite/burn 0/0,
   `spawn_surface = false`, drop = chorus fruit via loot arm
   (50% roll), never self-drop.
5. **Connection predicate + support rule** exactly as §1.2/§1.3,
   with the `[verify]` items resolved against decompiled
   `ChorusPlantBlock` first; pin tests: trunk segment shape,
   branch junction bits, end-stone-down connection, cascade
   fells above-only, horizontal-support clause, flower in
   cascade drops nothing, fruit roll bounds.
6. **Chorus flower wave** (separate analysis): age 0–5 growth,
   branching, end-stone-only planting, any-dimension farming.
   Without it the plant is Creative-only — label it as such,
   do not fake a recipe or a self-drop.
7. **Chain consumers:** furnace smelting fruit → popped
   (0.1 XP), 4 popped → 4 purpur recipe, food/teleport eating,
   End generation. Each lands with its own system.

## 5. Owner questions

- Land chorus plant + flower as one family wave (recommended —
  plant alone is an unobtainable decorative branch), or plant
  first as the six-direction multi-box proving case?
- `--` criteria: recommended held until connection model +
  support cascade + flower growth + fruit loot all land;
  cube/creative-only `--` would certify a block that neither
  looks, drops, nor survives like Minecraft's.
- State encoding: 64 explicit states now (append-only, matches
  Minecraft) vs waiting for save-v2 key+props encoding — the
  family is small enough that explicit states are cheap, but
  the decision is shared with fence/pane/stairs.

## 6. Uncertainties flagged, not invented

Default-state bit order, exact core/arm box extents, connection
predicate edge cases (flower/end-stone per direction), piston
reaction, flammability, instrument, compost, Creative-placement
support timing, and mining-tick rounding are all marked
`[verify]` above against decompiled Mojang data / model JSON.
Everything else is dump-verified in both 26.1 and 1.21.11 or
Wiki-stated.
