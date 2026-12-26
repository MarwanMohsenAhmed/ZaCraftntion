# white_carpet — deep analysis and exact-parity plan

Block family: `minecraft:white_carpet` as representative of all 16
wool carpets → proposed `zc:white_carpet` … `zc:black_carpet`.
Analysed against the current tree (registry 776 states, 317 tiles;
concurrent work not counted). Sources: PrismarineJS minecraft-data
26.1 local dump (read directly), Minecraft Wiki `Carpet` / `Fire`
(shape, support, flammability, fuel, dyeing, llama, vibration).
Conflict order: official > structured dump > Wiki. No ids are
claimed here; allocation is the parent's to serialise.

## 0. Verdict in one paragraph

Carpet is absent entirely — no states, items, recipes, or tiles —
but it is one of the cheapest families left: **16 single-state
blocks, 0 new tiles** (the model reuses the wool texture of the
same colour, already landed as tiles 142–157), hardness/blast
**0.1/0.1**, a **1/16-tall full-footprint box**, filterLight **0**
(light passes through, so carpet over glowstone hides the source
and keeps the light — its signature trick), map colours identical
to wool, flammability **60/20** catching from lava, fuel **67
ticks**, recipe **2 same-colour wool → 3 carpet**, and since 1.20
shapeless re-dyeing **1 carpet + 1 dye → 1 carpet** of the dye's
colour. The work is not the rows, it is three shape/support
decisions the engine has not made yet: (1) the 1/16 box must exist
in **both** duplicated extents tables (meshing `non_full_extents`,
physics `non_full_shape`) or it renders thin and collides as the
centred 8/16 fallback — the farmland drift class; (2) support is
**any non-air block below** (fences, walls, other carpets, even
non-solid blocks), not the sturdy-face predicate wall torch and
ladder need — carpet must not be folded into that wave's gate;
(3) `spawn_surface = false` is identity, not decoration: carpet's
main survival use is spawn-proofing floors and fence tops. Around
that: piston pop-off over holes, falling-block breaking, llama
decoration, horizontal-only vibration damping, and igloo/mansion
generation are recorded deferrals. `--` after rows + shape lockstep
+ support pop with drop + recipes + pin tests at family criteria;
llama/vibration/generation held as named loop deferrals.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified (26.1): block ids **538–553**, single states
**12896–12911** (no properties on any colour), hardness **0.1**,
resistance **0.1**, filterLight **0**, emitLight 0, stack 64,
self-drop for every colour. Colour order is the dye order already
landed for wool: white, orange, magenta, light blue, yellow,
lime, pink, gray, light gray, cyan, purple, blue, brown, green,
red, black. White is the undyed variant; there is no separate
plain carpet.

Wiki infobox: renewable yes, tool any, blast 0.1, hardness 0.1,
not luminous, **transparent: yes** (in the light sense — see §1.2),
flammable **JE 60 / BE 30**, catches fire from lava yes, sound
type `wool`, stackable 64 same colour only. Note-block instrument
is guitar via the wool material **[verify]** — record it when the
`instrument` field lands, do not derive it from the sound group
(the lapis-block lesson).

### 1.2 Shape, light, and the opaque-but-clear paradox

- Outline/collision box: full footprint × **1/16 tall**
  (`[0,0,0]–[1,1/16,1]`), same visual thickness as a pressure
  plate. It is solid to walk on: entities stand 1/16 above the
  support block, which is exactly why carpet on a fence lets the
  player jump on top while mobs still cannot cross.
- **filterLight 0**: carpet does not decrease light passing
  through it, despite being rendered opaque. Carpet over a
  light-emitting floor block hides the source and keeps full
  illumination. In our schema that is `opacity: 0` with an opaque
  render layer — the cobweb combination inverted (cobweb is
  cutout with opacity 1). Do not clone wool's opacity 15.
- Sight opacity: carpet does not block line of sight in any
  meaningful way (1/16 tall); `sight_opaque` false follows from
  opacity 0, no special case.
- Redstone: non-conductive, carries no signal, not a source.
  Conduction in our engine derives from opacity, so opacity 0
  gives this for free — pin it with a test anyway, because a
  future "opaque render ⇒ conductor" refactor would break it.
- **Mob spawning: prevented.** Hostile mobs do not spawn on
  carpet. `spawn_surface = false` is the identity row; the
  natural-spawn footprint check must read it (it already reads
  the schema for other blocks).
- Push reaction normal, friction 0.6. Pistons can push and pull
  carpet, but it **pops off as an item if pushed onto a hole or
  pulled downward** (§1.4). Carpet also **breaks falling sand and
  gravel** landing on it — the falling block drops as an item
  instead of placing.

### 1.3 Map colours

Identical to wool, verified against the Wiki list: white 8 SNOW,
orange 15, magenta 16, light blue 17, yellow 18, lime 19, pink
20, gray 21, light gray 22, cyan 23, purple 24, blue 25, brown
26, green 27, red 28, black 29. Reuse the corrected
`wool_map_color` table by colour suffix; do not copy-paste a
second table that can drift. Anti-clone warning: cobweb/bed map
colour 3 WOOL is the generic material colour and is **not** white
carpet's 8.

### 1.4 Placement and support

- Carpet can be placed **on any block except air** (and item
  frames in Java) — including non-solid blocks, fences, walls,
  slabs, and **other carpets** (stacked layers are legal; mob AI
  treats carpet as air, so mobs cannot path over two or more
  layers — an AI/pathfinding note, not a placement rule).
- It therefore needs **no sturdy-face predicate**. This is the
  opposite gate from wall torch/ladder/pressure plate, which
  require a sturdy attachment face. Folding carpet into the
  support wave's sturdy-face check would be a parity bug:
  carpet on a fence post top, on glass, on leaves, and on
  another carpet must all succeed.
- Support loss: when the block below is removed, carpet pops
  off and **drops itself as an item**. Same for piston push
  onto a hole / pull downward, and for placement on the top
  half of tall grass or large fern, which breaks immediately
  and drops. Timing follows the shared immediate-update
  decision (sponge/dispenser/note/bed); a delay-1 scheduled pop
  via the ground-plant precedent is a labelled deviation, and
  the existing plant pop is lootless — carpet's pop must pay
  the item, so it cannot reuse `step_ground_plant` as-is.
- Water: carpet cannot be waterlogged; flowing water washes it
  away with a drop, lava destroys it without one — the shared
  wash-away policy (torch analysis), not the pressure plate's
  dam-the-fluid exception.
- Placement context: carpet only ever sits on a top face; there
  is no wall/ceiling form and no facing state. Clicking a side
  face places it in the adjacent cell if that cell's below-block
  is non-air, per the generic placement rule — no carpet-specific
  placement arm beyond the support gate.

### 1.5 Breaking, loot, fuel, fire

- **Any tool or hand harvests, no gate.** Hardness 0.1 breaks in
  `ceil(0.1*30/1) = 3` ticks by hand. Unlike wool, **shears do
  not break carpet faster** (no assigned tool; MC-192893) — the
  wool shears-speed row is the wrong template to clone. Tool tag
  `None`, `requires_correct_tool` false.
- Drop is always itself, 1 item. Fortune/Silk irrelevant.
  Explosion drop follows generic decay.
- **Fuel 67 ticks** (smelts 0.335 items; 3 carpets per smelt).
  Not wool's 100 and not the 50 of bamboo/scaffolding — a
  carpet-specific value that must be pinned, since every
  neighbouring guess is wrong.
- Flammability **ignite 60 / burn 20** in Java (Bedrock 30/60 is
  the clone trap — it is wool's pair swapped in), catches fire
  from lava. Data row only until the fire engine lands; the
  `catches_from_lava` bit is the shared schema gap from the
  fire analysis.

### 1.6 Obtaining — crafting and dyeing

- **2 same-colour wool side by side → 3 carpet**, shaped,
  needs a crafting table (2-wide fits 2×2, so inventory-legal
  **[verify]** — the pattern is one row of two; Java marks it
  shapeless-equivalent in the 2×2 grid. Record `needs_table`
  from the recipe dump, not from intuition).
- **Re-dyeing (1.20+): any carpet + 1 dye → 1 carpet** of the
  dye's colour, shapeless, inventory-legal, one carpet per dye.
  The old 8-white-carpets + dye → 8 recipe no longer exists;
  bleach-to-white is Bedrock/Education only and must not be
  imported. Dyeing a carpet the colour it already is still
  consumes the dye.
- Only 2 of 16 dye items exist in tree (yellow, red), so dyeing
  parity is bounded by the dye wave; the carpet recipes should
  still be written colour-generically so they light up as dyes
  land, with creative-only colours labelled as such.
- Wool source is itself deferred (no sheep, no 4-string recipe
  yet), so carpet's survival loop inherits wool's deferral —
  creative-obtainable until then, stated plainly.

### 1.7 Consumers and generation

- **Llama decoration**: tamed/trader llamas wear carpet in a
  dedicated slot, each colour a different patterned rug; shears
  remove it (1.21.6+). Needs the llama entity + equipment slot +
  entity-model rug rendering. Deferred with mobs.
- **Vibration damping**: carpet dampens sculk vibrations like
  wool but **horizontal paths only** (placing, breaking, walking,
  jumping). Identity data (`dampens_vibrations` tag with a
  direction qualifier wool does not need) — record the asymmetry
  now so the sculk wave does not clone wool's all-direction row.
- **Generation**: white/light-gray carpet in igloos (red in the
  basement when it generates), most colours in woodland
  mansions. Deferred with structures.
- **Trades**: shepherd villagers trade carpets **[verify level/
  price]** — deferred with villager trading.
- Moss carpet and pale moss carpet are **different blocks**
  (hoe-mined, different flammability, pale has connection
  states); they must not share this family's descriptor beyond
  the 1/16 box.

## 2. Current ZaCraftntion behaviour

- Nothing exists: `grep carpet crates/` returns no rows. No
  states, items, recipes, tiles, or behaviour arms. The 16
  entries sit unmarked in `docs/blocks/BLOCK-LIST.md:557-572`.
- What already exists to build on: wool states 604–619 with
  corrected map colours and Faithful tiles 142–157 in both packs
  (carpet reuses these tiles — **0 new tiles**, 0 atlas pressure);
  `SoundGroup::Wool`; `BlockShape::NonFull` with extents tables in
  meshing (`non_full_extents`, `mesher.rs:70`) and physics
  (`non_full_shape`, `shapes.rs:11`), including the exact
  full-footprint thin-box precedent `WIRE_EXTENTS`
  (`[0,0,0]–[1,1/16,1]` — carpet's box verbatim); placement
  support gates in `try_place` (sapling/ground-plant/wheat
  precedent); scheduled support pop in behaviour
  (`step_ground_plant`, lootless); `spawn_surface` schema field
  read by natural spawning; fuel as item-side data
  (`fuel_block` helper); recipe table with `any_of` groups.
- Known traps in tree: the NonFull extents tables are duplicated
  and have drifted before (farmland rendered 15/16, collided
  8/16); the fallback box is a centred 8/16 cube, so a carpet
  row landed without both extents arms renders/collides wrong
  silently; plant pop pays no drop; only yellow/red dyes exist.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/items | 16 + 16, stack 64 | absent | identity |
| Shape | 1/16 full-footprint box | NonFull fallback 8/16 cube | identity |
| Light | filterLight 0, opaque render | no row (wool clone would give 15) | identity |
| Support | any non-air below, pop+drop | no gate, pop lootless | identity |
| Spawn-proofing | mobs never spawn on carpet | `spawn_surface` field ready, no row | identity |
| Map colours | = wool table | table exists, not wired | data |
| Flammability | 60/20, lava yes | no row; fire engine absent | data/deferred |
| Fuel | 67 ticks | no item row | data |
| Recipe | 2 wool → 3 carpet | absent | loop |
| Re-dyeing | 1 carpet + dye → 1 | 2/16 dyes exist | loop, dye-wave bound |
| Piston | pop over hole / pulled down | generic push, no pop rule | behaviour |
| Falling blocks | carpet breaks sand/gravel | landing places block | behaviour |
| Wash-away | water drops, lava destroys | fluids dam against blocks | shared policy |
| Llama rug | equipment slot, 16 patterns | no llama | deferred |
| Vibration | dampens, horizontal only | no sculk system | deferred |
| Generation/trades | igloo/mansion, shepherd | no structures/trading | deferred |

## 4. Plan (dependency order)

1. **Registry rows (parent allocates 16 states).** One
   descriptor-driven family arm keyed by colour suffix, reusing
   `wool_map_color`: hardness 0.1, blast 0.1, opacity 0, opaque
   render, `BlockShape::NonFull`, collision true, tool `None`,
   no harvest gate, sound Wool, ignite 60 / burn 20,
   `spawn_surface = false`, push Normal, replaceable false,
   self-drop. Guard test: every `*_carpet` key resolves map
   colour through the wool table (no wildcard-black repeat).
2. **Shape lockstep.** Add the carpet arm to **both**
   `non_full_extents` (meshing) and `non_full_shape` (physics)
   with the wire box `[0,0,0]–[1,1/16,1]`, plus an agreement
   test asserting meshing and physics extents match for every
   NonFull state — the farmland lesson generalised, not just
   carpet-pinned. Tiles: `tile_for_face` maps each carpet state
   to its wool tile (142–157); 0 new tiles, no pack changes.
3. **Placement gate.** In `try_place`: carpet requires the cell
   below the placement position to be non-air (any block,
   including carpet/fence/glass/leaves). No sturdy-face check.
   Pin tests: on fence-top-equivalent, on carpet, on glass
   succeed; floating and underside placement refuse.
4. **Support pop with drop.** Behaviour arm: below becomes air
   ⇒ remove carpet, emit self-drop through `BehaviorOutcome`
   drops. Reuse the scheduling seam the immediate-update
   decision settles on; do not reuse lootless
   `step_ground_plant`. Same arm covers piston push-onto-hole
   and pull-down (piston executor consults support after move)
   and tall-plant-top immediate break when tall plants land.
5. **Items + recipes.** 16 `fuel_block(..., 67)` rows; 16
   recipes 2 same-colour wool → 3 carpet (`needs_table` per
   §1.6 verification); re-dye recipes written colour-generically
   (any carpet + dye → that colour) so they activate as the dye
   wave lands the other 14 dyes. Recipe-priority: dyeing a
   carpet its own colour still consumes dye — pin it.
6. **Falling-block break.** Falling-block landing check: if the
   landing cell is carpet, drop the falling block as an item
   instead of placing (and carpet survives). One arm in the
   falling executor; pin with sand-on-carpet test.
7. **Wash-away.** Join the shared fluid wash policy when it
   lands: water entry pops carpet with drop, lava without.
   Until then record as known deviation, do not special-case.
8. **Deferred, recorded:** llama rug slot + patterns + shears
   removal (mob wave), horizontal vibration damping (sculk
   wave, asymmetry vs wool pinned in §1.7), igloo/mansion
   generation (structures), shepherd trades (trading), fire
   spread consumption of the 60/20 row (fire engine),
   mob-AI carpet-as-air pathing note.

## 5. Test pins

- Hand break 3 ticks, self-drop, shears **not** faster than hand.
- Light: glowstone under carpet still lights the room at full
  strength; carpet cell opacity 0.
- Shape: meshing extents == physics extents == 1/16 box; entity
  stands 1/16 above support.
- Support: place on carpet/glass/fence succeeds, floating
  refuses; remove support ⇒ pop + exactly one carpet item.
- Spawn: natural-spawn footprint rejects carpet surface.
- Fuel 67; flammability row 60/20; map colours = wool table
  for all 16, asserted per colour.
- Recipes: 2 white wool → 3 white carpet; red dye + white
  carpet → red carpet; same-colour dye still consumed.
- Falling sand on carpet drops as item, carpet remains.
- Redstone: carpet conducts nothing (opacity-derived, pinned).

## 6. Owner questions

1. `--` at family criteria after steps 1–6 (rows, shape, support
   pop, recipes, falling-break), with llama/vibration/generation
   as recorded deferrals — or held until the llama loop, since
   decoration is half the block's identity? Recommended: family
   criteria; the survival identity is spawn-proofing + flooring,
   which steps 1–6 deliver.
2. Support-pop timing: land on the delay-1 scheduled precedent
   now (labelled deviation) or wait for the immediate-update
   seam shared with sponge/bed/door? Recommended: scheduled now,
   it is one arm to move later and carpet without pop floats.
3. `needs_table` for the 2-wool recipe and shepherd trade
   details are `[verify]` against the recipe/trade dumps before
   landing; instrument guitar likewise when the field exists.
