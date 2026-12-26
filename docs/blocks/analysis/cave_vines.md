# Cave Vines — deep analysis

Status: studied 2026-12-26. `cave_vines` is absent from ZaCraftntion:
no states, no `glow_berries` item, no tile in either bundled pack, no
behaviour (`grep -rn cave_vine crates/` finds nothing; only the two
BLOCK-LIST entries `cave_vines` / `cave_vines_plant`). This document
is analysis only: it allocates no IDs, changes no code or BLOCK-LIST,
and does not claim the block is done (`--`).

Landing needs **54 states, 1 item, 4 tiles** for the family — 52
states for the growing head (`cave_vines`: `age` 0–25 × `berries`)
plus 2 for the body (`cave_vines_plant`: `berries` only, the next
BLOCK-LIST entry, inseparable from this analysis) — plus the shared
growing-plant machine designed in `weeping_vines.md` / `kelp.md`
(head/body column, `#climbable` movement, ceiling attachment with
cascade breaking, use-on-block seam), and two cave-vine-specific
pieces on top: **per-state light emission 14** when `berries=true`
(the only luminous member of the family) and a **harvest interaction**
(right-click picks the berry without breaking). The item is not a
vine item: it is `glow_berries`, a food that doubles as the planting
item — so this block also waits on the hunger/food system for its
item identity, though planting can land before eating.

Target edition: **Java Edition**. Bedrock differences (berries
regrowing on existing segments, nether growth quirks) are out of
scope; in Java existing segments **never** grow berries naturally —
that negative is the farming identity, do not clone sweet-berry
behaviour onto it.

Sources used:

- Minecraft Wiki, "Glow Berries" (growth odds, bone meal, shears,
  light, food values, compost, loot sources)
- Local PrismarineJS `minecraft-data` dumps (1.21.11 and 26.1
  `blocks.json` / `items.json` / `foods.json`, dump-verified
  identical for this family)
- Current ZaCraftntion code (`zc-registry`, `zc-sim`, `zc-behavior`,
  `zc-meshing`, `zc-items`, `zc-terrain`)
- `docs/blocks/analysis/weeping_vines.md` (growing-plant descriptor),
  `kelp.md` (age-budget column), `vine.md` / `ladder.md` (climbable
  seam)

## Verdict

Cave vines are not a decoration cross and not a weeping-vine reskin;
they are the **luminous, harvestable member** of the growing-plant
family. Identity is four behaviours: the head **grows downward**
converting itself to body (age budget, but — clone trap — the placed
age is **random 0–25**, not 0, so a fresh planting grows 0–25 more
segments, unlike weeping vines' guaranteed 26); each **newly grown**
segment has a **1-in-9 (≈11%)** chance to bear berries, and no other
segment ever gains them naturally; berry-bearing segments **emit
light 14** and can be **right-click harvested** for one glow berry
without breaking; and **bone meal grows berries, not length** — the
exact inverse of kelp/weeping/twisting vines, where bone meal extends
the column. Landing 54 inert Cross states would fake all of it: a
dark, unharvestable hanging plant whose item cannot be eaten or
replanted.

The hosts mostly exist, as with weeping vines: Cross cutout meshing,
random-tick dispatch with caller-seeded RNG (3 samples/section/tick),
per-state `emission` in the registry (brown mushroom precedent,
emission 1 — cave vines need 14 on the berries states, pure data),
and all four Faithful tiles verified single-frame in the f32/f64
clones. Missing are the shared seams (climbable movement,
sturdy-face predicate, immediate neighbour updates for cascade,
use-on-block for harvest/bone-meal/shears) plus food/hunger for the
item and lush-cave generation for a survival source.

## 1. Minecraft specification

### 1.1 Identity and static properties

| Property | Java Edition cave vines |
|---|---|
| Blocks | `cave_vines` (head, age-bearing) + `cave_vines_plant` (body) |
| Head states | `age` 0–25 × `berries` bool = **52**, default age 0 / berries false `[verify default berries]` |
| Body states | `berries` bool = **2** |
| Dump identity | 26.1: head block 1107 (states 27756–27807), body 1108 (27808–27809); 1.21.11: head 1105, body 1106; identical hardness/material |
| Item form | `glow_berries` only (food + planting item), stacks to 64; neither block has its own item; pick-block gives glow berries `[verify]` |
| Hardness / blast resistance | 0 / 0 both blocks — instant break with anything |
| Tool | None required; shears have a use action on the tip (§1.3), not a harvest gate |
| Light emission | **14 when `berries=true`** (head and body alike), 0 otherwise |
| Light filtering | 0, transparent |
| Collision | **None** — non-solid (dump `boundingBox: empty`) |
| Outline/targeting | Full-cell box `[verify]`; model is crossed diagonal planes, 4 tiles: head/body × lit/unlit |
| Map colour | 7 PLANT `[verify]` |
| Sound | Dedicated `cave_vines` sound type `[verify]`; harvest/pick sounds distinct |
| Flammable | `[verify — believed yes like other overworld plants; do not clone weeping vines' nether No]` |
| Push reaction | Destroy `[verify]` (piston pops the segment, berries drop) |
| Waterloggable | **No** |
| Note-block instrument | Default harp `[verify]` |
| Compost | Glow berries item: 30% chance to raise level |
| Tint | None — tiles pre-coloured; no biome tint |
| Tags | `#climbable` (both blocks), `#lush_plants_replaceable` `[verify]` |
| Food (item) | 2 hunger, 0.4 saturation, 1.6 s eat time (dump `foods.json` verified) |

Dump traps, three of them: `emitLight: 0` is the unlit value — the
berries states emit 14, and a row cloned from the dump field would
ship a permanently dark vine. `drops: []` means "loot is
state-dependent" (berries → 1 glow berry), not "no drop".
`stackSize: 64` on the blocks is boilerplate; there is no vine item
to stack.

### 1.2 Column structure and placement

Same head/body machine as weeping vines: body segments above, one
age-bearing head at the bottom tip; growth converts head → body and
places a new head below at `age + 1`, preserving each segment's own
`berries` bit through conversion. Cave-vine deltas:

- **Placed age is random 0–25** (Java), so expected further growth
  is ~12.5 segments and a planting can be born already finished
  (age 25). Breaking the tip re-randomises the new bottom segment's
  age `[verify exact re-age rule — Wiki: "breaking the vine will
  change the vine's age to a random number between 0 and 25"]`, which
  is what makes length farming possible. This is the kelp age-budget
  semantics, **not** weeping vines' age-0 start — the shared
  descriptor needs a per-kind `placed_age` policy.
- Placement: glow berries used on the **bottom face** of a block
  whose bottom face is full/sturdy ("most blocks"), or under an
  existing cave-vine segment. No light requirement. The placed head
  starts **without** berries `[verify]` — the berry you planted is
  consumed, not displayed.
- Support: the column hangs from its top support; removing support
  or breaking a segment cascades everything below it (each segment
  drops its berry if it had one). Same immediate-update seam as
  weeping vines; delay-1 cascade leaves a floating lit column for a
  tick, observable in a dark cave precisely because it glows.
- Breaking the tip does not promote the body above into a head; the
  strand stops growing until a new berry is planted under it or bone
  meal is used (§1.3 — bone meal on the bottom body segment
  re-heads it `[verify]`).

### 1.3 Growth, berries, bone meal, shears

- **Growth**: random tick on the head, **10%** chance to grow one
  segment down if the cell below is air (any non-air stops it —
  floor, water, another plant) and `age < 25`. Mean ≈11.4 minutes
  per segment at default random-tick speed. No light gate.
- **Berries**: each newly grown segment independently has **1/9
  (≈11%)** chance of `berries=true`. Existing segments never gain
  berries naturally (Java negative, §Verdict). A berry segment is
  therefore a fossil record of growth events; harvesting it makes
  that segment permanently bare until bone meal.
- **Harvest**: right-click (use) on a berry segment yields exactly
  **1 glow berry**, sets `berries=false`, plays pick sound, does not
  break or consume anything. Breaking a berry segment also yields
  exactly 1 (Fortune has no effect). Bare segments yield nothing by
  either route. Sneak-bypass applies (sneaking places against it
  instead of harvesting) `[verify]`.
- **Bone meal**: used on any bare segment (head or body) sets
  `berries=true` instantly, consuming the bone meal. It does **not**
  extend the column and does not change age — inverse of the other
  growing plants. Bone meal on an already-berry segment is refused /
  not consumed `[verify]`. Dispenser-fired bone meal works (the
  standard farm: one berry per bone meal). Pollen-carrying bees also
  fertilise bare segments `[verify Java]` — deferred with bees.
- **Shears**: used on the **tip head** sets `age=25`, permanently
  stopping growth (Java). Shears on body segments do nothing
  special. This is a use action, not a harvest gate — hand-breaking
  still collects berries.
- **Foxes** eat berries off vines `[verify]` — deferred with foxes;
  recorded so the harvest arm is entity-reusable later.

### 1.4 Climbing, recipes, generation, consumers

- `#climbable` both blocks: ladder movement contract (clamp,
  jump-climb, sneak-hold, fall cancel), no wall needed — a hanging
  cave vine is a rope. Shared seam with ladder/vine/weeping.
- No crafting recipe produces or consumes glow berries. Compost
  30% (item). Not fuel `[verify]`.
- Generation: lush caves only — hanging from ceilings (often under
  moss / clay / rooted dirt), lengths and berry density set by the
  feature `[verify feature params]`. Loot: mineshaft chests 3–6
  (38.7%), ancient city chests 1–15 (23.2%). Wandering trader does
  **not** sell them `[verify]`.
- Consumers: food/hunger, composter, bees (fertilise), foxes (eat),
  lush-cave ambience lighting (light 14 suppresses hostile spawns —
  gameplay-relevant, not just pretty). Explicit negatives: not a
  beacon base, not spawn surface, does not conduct redstone, berry
  light does not melt snow/ice at range beyond normal light rules
  `[verify — light 14 does melt adjacent snow like a torch]`.

## 2. ZaCraftntion today

- Absent entirely: no states/item/tiles/behaviour. All four Faithful
  tiles (`cave_vines`, `cave_vines_lit`, `cave_vines_plant`,
  `cave_vines_plant_lit`) verified present single-frame (32×32 /
  64×64, no animation strip) in both sparse clones, not yet copied
  into the bundled packs. Tile choice is state-driven (head/body ×
  berries) — the mesher's per-state tile arm can express this today.
- Emission: per-state `emission` exists and lighting radiates it
  (brown mushroom emission 1, torches 14). Berries states at 14 are
  pure data — **but** the lit tiles have no emissive overlay
  rendering, so berries would light the cave while looking unlit
  (same gap as brown mushroom / firefly bush; recorded, not a
  blocker for the row).
- Column machine: none of it exists yet — no head/body descriptor,
  no ceiling-attachment placement arm (`try_place` is face-adjacent
  with log-axis as the only clicked-face form), no sturdy-face
  predicate, no cascade breaking (`neighbor_changed` is
  schedule-only; plant pop is lootless), no climbable medium.
  Random-tick dispatch with caller-seeded RNG exists and is the
  correct host for the 10% growth roll; dispatch is hand-listed, so
  a missing arm is a silent no-op (the mushroom-spread trap).
- Use-on-block: absent — `try_place` hard-codes only the lever
  toggle, no sneak-bypass. Harvest, bone-meal-berries, and
  shears-crop are three use actions on one block, making cave vines
  a strong proving case for the seam; `zc:bone_meal` item exists but
  is inert, no shears item exists.
- Item/food: no `glow_berries` item; no hunger/saturation/eating
  system at all, so the item's food identity (2 / 0.4) is homeless
  and planting-from-item needs an item-class placement arm (like
  lily pad's place-on-water gesture). Loot: `resolve_loot` has no
  state parameter, so berries→1 / bare→0 needs the shared
  state-keyed loot arm (sea pickle / cake precedent).
- Terrain: biomes are Ocean/Plains/Forest/Desert/RockyHills — no
  lush caves, no mineshaft/ancient-city loot. Creative/`/give` only
  until generation lands; unlike weeping vines there is not even a
  structure-free survival source to approximate.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/item/tiles | 54 states, glow berries item, 4 Faithful tiles | Absent | S (row work) |
| Emission | Berries states emit 14, head+body | Per-state emission exists; emissive overlay absent | S data / M visual |
| Growth | 10% random tick, age budget, random placed age 0–25, re-age on break | Random-tick host exists; no column descriptor, no placed-age policy | **H (identity)** |
| Berries | 1/9 on new segment only, never regrow naturally | No berries bit behaviour | **H (identity)** |
| Harvest | Right-click pick 1, no break; break pays 1, Fortune inert | No use-on-block seam, no state-keyed loot | **H (identity)** |
| Bone meal / shears | Bone meal → berries (not length); shears tip → age 25 | Bone meal inert, no shears item, no use seam | H |
| Climbing | `#climbable` rope, no wall needed | No climbable medium | **Blocker (shared w/ ladder)** |
| Placement/support | Bottom-face sturdy attach, cascade with berry drops | No sturdy predicate, schedule-only updates, lootless pop | H (shared seams) |
| Food | 2 hunger / 0.4 saturation, eat 1.6 s | No hunger system, no item | H (item identity) |
| Generation/loot | Lush caves; mineshaft/ancient-city chests | No such biomes/structures | M (creative-only meanwhile) |
| Compost/bees/foxes | 30% compost; bee fertilise; fox eat | No composter field/bees/foxes | S (deferred consumers) |

## 4. Implementation plan (dependency-ordered)

1. **Growing-plant descriptor** (`zc-registry`, shared with
   weeping/twisting/kelp per `weeping_vines.md`): head/body kinds
   with per-kind policy fields — direction down, `placed_age:
   Random0..25` (cave) vs `Zero` (weeping), berries bit + emission
   14, bone-meal mode `Berries` vs `Extend`. 54 states, 0/0,
   opacity 0, map 7 `[verify]`, push Destroy, `random_tick` on head
   states only, 4 tiles copied from Faithful clones. Item
   `glow_berries` (stack 64) with planting arm; food values recorded
   on the item row for the hunger wave.
2. **Placement + support + cascade** (`zc-sim` + `zc-behavior`):
   bottom-face sturdy attach (shared predicate), plant-under-segment,
   random placed age from caller-seeded RNG, support-loss cascade
   paying berry loot per segment, on the immediate-update seam when
   it lands (schedule-only interim labelled). Re-age-on-tip-break
   pinned by test.
3. **Growth + berries module** (`zc-behavior`): random-tick arm,
   10% grow if below is air and age < 25, head→body conversion
   preserving berries, new head age+1 with 1/9 berries roll. Seeded
   acceptance tests: mean length from random placed age, berry
   density ≈1/9 of grown segments, age-25 stop, floor stop.
4. **Use-on-block actions** (shared seam): harvest (berries→item +
   bit clear + sound, sneak-bypass), bone meal (bare→berries,
   consume; berry segment refused), shears on tip (age=25). Dispenser
   bone-meal negative/positive pinned for the dispenser wave.
5. **State-keyed loot** (`zc-items`/`zc-behavior`): berries segment
   → 1 glow berry by break/cascade/piston/explosion `[verify
   explosion]`, bare → nothing, Fortune explicitly inert.
6. **Climbable seam** (`zc-registry` + `zc-sim`, ladder plan): both
   blocks `is_climbable`; verify free-hanging rope climb + sneak
   hold specifically.
7. **Food/hunger** (shared wave): eating glow berries 2 / 0.4,
   1.6 s; compost 30% with the shared `compost_chance` field.
8. **Generation** (`zc-terrain`, later): lush-cave ceiling strands +
   chest loot with the biome/structure waves; bee/fox consumers
   with those mobs.

## 5. Owner questions

- Land cave vines inside the growing-plant family wave
  (weeping/twisting/kelp/cave together, descriptor-first), or
  cave-first as the proving case because emission + harvest make it
  the most testable? Recommended: family wave, cave vines as the
  acceptance test that the descriptor policies are really
  parameterised (random placed age + bone-meal-berries are the two
  deltas that break a weeping-only design).
- `--` criteria: recommended held until growth + berries + harvest +
  bone meal + cascade + climbing land; food/generation/compost
  recorded as consumers. Or does the item being inedible block `--`
  since eating is half the item's identity?
- Emissive overlay: ship berries lighting the world with unlit-
  looking tiles as a labelled interim, or hold the visual until the
  overlay channel lands (shared with brown mushroom/firefly)?
- Uncertainties flagged `[verify]` inline (default berries, map
  colour, sound, flammability, re-age rule, placed berries bit,
  sneak-bypass harvest, bone-meal refusal, bee fertilise, fox eat,
  explosion loot, generation params) must be checked against
  decompiled/generator data before coding those arms, not guessed.
