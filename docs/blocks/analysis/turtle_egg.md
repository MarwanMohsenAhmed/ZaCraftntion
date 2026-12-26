# Turtle Egg — deep analysis

Status: studied 2026-12-26. `turtle_egg` is absent from
ZaCraftntion: no states, no item, no tiles, no turtle entity.
This document is analysis only: it allocates no IDs, changes no
code or BLOCK-LIST, and does not claim the block is done (`--`).
Landing it needs **12 states, 1 item, 3 tiles** — but its
identity is not the rows. It is a **merge-on-place cluster of
1–4 eggs that cracks on a night-weighted random tick, hatches
only on sand, and is trampled one egg at a time by entities
standing or falling on it**. Every one of those verbs is a
missing seam today.

Target edition: **Java Edition**.

Sources used:

- Minecraft Wiki, "Turtle Egg"
- Local PrismarineJS `minecraft-data` dumps (26.1 block 745,
  states 15090–15101, item 647; 1.21.11 block 743, states
  14888–14899, item 646 — identical rows), including
  `blockCollisionShapes.json`
- Faithful 32x/64x sparse clones (tile inventory)
- Current ZaCraftntion code (`zc-registry`, `zc-meshing`,
  `zc-physics`, `zc-sim`, `zc-items`, `zc-behavior`,
  `zc-entities`)

## Verdict

Turtle egg is a small block that touches five systems, four of
which do not exist: (1) **merge-on-place accumulation**
(right-clicking an existing cluster adds an egg instead of
placing beside it — shared with pink petals / wildflowers /
leaf litter / candles), (2) **entity-contact/standing**
(trampling, shared with pressure plates / tripwire / farmland),
(3) **partial-cluster removal** (mining, trampling and piston
push each remove exactly one egg, not the block), (4)
**time-of-day-aware random tick** (hatch chance is a function
of day time, which `zc-behavior::random_tick` never receives —
it gets only `sky_darkening`), and (5) a **turtle entity** to
hatch into and to lay eggs (breeding, home beach, scute).
Registering 12 inert rows first would give a decorative egg
that cannot be clustered, trampled, or hatched — the
fake-parity class. If rows land early under
registration-first, they must be labelled interim.

## 1. Minecraft specification

### 1.1 Identity and static properties

| Property | Java Edition turtle egg |
|---|---|
| Block states | `eggs` 1–4 × `hatch` 0–2 (12 states), default eggs=1, hatch=0 |
| Dump identity | 26.1 block 745, states 15090–15101; 1.21.11 block 743, states 14888–14899 |
| Item form | Own item, stacks to 64 |
| Hardness / blast resistance | 0.5 / 0.5 |
| Tool | Any tool; hand breaks in 0.75 s |
| Drops | **Nothing** without Silk Touch (dump `drops: []`); Silk Touch on any tool drops 1 egg item per egg removed |
| Light | Emission 0, filterLight 0, transparent |
| Map colour | 2 SAND |
| Sound | `metal` sound type in JE (clone trap — not stone/egg) `[verify pitch 1.2]` |
| Flammable / lava ignition | No / No |
| Push reaction | Destroy, one egg at a time, no drop `[verify per-egg piston semantics]` |
| Waterloggable | No (JE; Bedrock yes — do not import) |
| Note-block instrument | Harp (default) |
| Support / gravity | **None** — floats in mid-air, no gravity, no support pop; can even support a hanging lantern below |
| Spawn surface | No (partial block) |

### 1.2 Geometry — cluster model, two collision boxes

The model is 1–4 separate egg meshes in fixed quadrant
positions, textured by crack stage: `turtle_egg`,
`turtle_egg_slightly_cracked`, `turtle_egg_very_cracked` —
3 tiles, all verified present single-frame in Faithful 32x
and 64x clones, none bundled. Collision/outline is a single
union box per egg count (dump `blockCollisionShapes.json`,
26.1):

- eggs=1: (3,0,3)–(12,7,12) sixteenths — 9×7×9, offset
  toward the north-west, **not centred** (clone trap for a
  centred-box assumption).
- eggs=2–4: (1,0,1)–(15,7,15) — 14×7×14.

Height is 7/16 at every count, so entities stand on top of
the cluster — which is exactly how trampling triggers.
Today `BlockShape::NonFull` extents live in two duplicated
hand tables (`zc-meshing::non_full_extents`,
`zc-physics::shapes`) with a centred 8/16 fallback; turtle
egg needs per-state extents (2 distinct boxes) in both, plus
a **multi-box model** (up to 4 egg sub-boxes with cropped
UVs) or the cluster renders as one stretched egg — the
lever/candle fake class Marwan rejected. Crack-stage tile
selection is per-state (`tile_for_face` arm keyed on
`hatch`), the easy part.

### 1.3 Placement — merge-on-place cluster

- Placing on an empty cell creates eggs=1, hatch=0. Placing
  **against an existing cluster** (right-clicking it with an
  egg item) increments `eggs` up to 4, **preserving `hatch`
  progress**; at eggs=4 it refuses / places normally beside
  `[verify exact refusal vs adjacent placement]`.
- No support requirement: eggs can be placed on any block,
  floating, even mid-air against a wall face — placement must
  **not** inherit the sapling/ground-plant soil gate.
- Each placement consumes one item, including merges.
- Sneak-right-click places adjacent instead of merging
  (sneak-bypass convention) `[verify]`.

ZaCraftntion `try_place` places the hotbar state verbatim
into the face-adjacent cell and explicitly refuses
`existing == place_id`; there is no merge-on-place arm, no
sneak-bypass, and no clicked-block accumulation anywhere.
This is the same seam segmented ground cover
(pink_petals/wildflowers/leaf_litter, segment_amount 1–4)
needs — build it once, descriptor-driven, not egg-only.

### 1.4 Hatching — night-weighted random tick

- Eggs hatch only when the block **below is sand, red sand,
  or suspicious sand** (any dimension); on anything else they
  sit forever. Note the asymmetry: placement anywhere,
  hatching only on sand — do not turn the hatch substrate
  into a placement gate.
- On a random tick on sand: crack chance is **1/500**
  normally, but **100%** when day time is in
  **21062–21904 ticks** (the pre-dawn window, ~48 s). Each
  crack advances `hatch` 0→1→2; the third crack hatches:
  the block is removed and **all eggs hatch simultaneously**,
  one baby turtle per egg, facing south. Average 4–5 nights,
  90% within 7, because ~95% of cracks happen in the window.
  (26.1 note: hatch chance is driven by the
  `gameplay/turtle_egg_hatch_chance` environment attribute;
  eggs hatch outside the Overworld again as of 26.1.)
- Progress requires the chunk to receive random ticks
  (player within ~128 blocks horizontally in practice) —
  that falls out of the existing sampler if eggs are only
  sampled in loaded, simulated sections `[verify sampler
  range vs 128]`.
- Sleeping through the night skips the window — emergent
  from day-time, no special case.

ZaCraftntion blockers: `BehaviorEngine::random_tick`
receives `sky_darkening` (0 noon / 11 midnight) but **not
day time**, so the 21062–21904 window is inexpressible —
darkening is flat 11 across the whole window and hours
around it. The dispatch is a hand list (leaves / sapling /
farmland / wheat / grass); a `random_tick = true` row with
no arm is a silent no-op (the mushroom-spread trap). And
`BehaviorOutcome` has no entity-spawn channel — only edits,
schedules, command triggers, falling-block spawns, and item
drops — so even a correct crack arm cannot produce baby
turtles. There is also no turtle entity kind
(`EntityKind` = pig / zombie / villager / item drop /
falling block), no baby/growth state, no scute item.

### 1.5 Trampling — entity contact identity

- Living entities (player, mobs, livestock; **not bats, never
  turtles**) that fall onto or stand on a cluster trample
  **one egg at a time**, no drop: falling onto it has a
  **1/3** chance per landing; standing on it has **1/100
  per game tick**. Sneak-walking prevents trampling;
  jumping still breaks eggs. Armor stands trample (bug,
  pinned); non-living entities (arrows, items, falling
  blocks) do not — a falling block landing on eggs breaks
  into an item and leaves the eggs unharmed.
- **Zombie variants seek eggs out**: husks, drowned, zombie
  villagers, zombified piglins (and zombies) path to eggs
  with 2 air blocks above within a 47×7×47 JE detection box
  unless `mobGriefing` is false; a nearby survival player /
  villager / iron golem takes priority over the eggs (except
  for zombified piglins). This is a farm-relevant AI goal
  (zombie baiting), not decoration.

ZaCraftntion has no entity-contact/standing seam at all:
`zc-behavior` cannot see entities, physics reports support
only as a boolean to the mover, and nothing routes "entity
landed/stood on block X" back into behaviour. Zombie AI
(`zc-entities::ai`) chases the player only — no egg-seeking
goal, no `mobGriefing` gamerule. Trampling is the hardest
customer of the shared contact seam after tripwire:
per-tick standing rolls for every entity on the block,
landing rolls distinct from standing, sneak exemption,
kind exclusions (turtle/bat/non-living), one-egg decrement.

### 1.6 Removal — one egg at a time, Silk-only loot

- Mining a cluster removes **one egg per break**, unlike
  candles/sea pickles which break whole. Without Silk Touch:
  no drop. With Silk Touch (any tool): 1 egg item, and
  `hatch` resets — the item carries no crack progress.
- Piston push destroys one egg, no drop. Explosion destroys
  eggs `[verify whole cluster vs per-egg]`. Fluid flow /
  wash-away `[verify]`.
- Creative break: one egg or whole cluster `[verify]`.

ZaCraftntion blockers: `try_break` sets the cell to air
unconditionally — partial-cluster removal needs a
descriptor arm in the break path (decrement `eggs`, remove
at 0) shared with trampling and piston. `resolve_loot`
takes `def` + held item but no enchantment context, so
Silk-only loot is unrepresentable; honest interim is
drop=None always (never self-drop — free relocation is
what Silk charges for), same call as ender chest / panes.

### 1.7 Sources — breeding chain absent

No recipe. Survival source is turtle breeding: two adults
fed seagrass, one returns to its **home beach**, digs in
sand, lays 1–4 eggs. That needs the turtle entity (adult +
baby + growth + scute drop on maturity), seagrass item,
breeding/love mode, home-position memory, and beach
spawning — none exist. Until then the block is
creative-only; do not invent a recipe or generation.

## 2. Current ZaCraftntion state

- No `turtle_egg` states, item, tiles, or turtle entity
  anywhere in `crates/` (grep-clean); BLOCK-LIST entry
  unmarked. Sand / red sand exist; suspicious sand is
  deferred with archaeology, so the hatch substrate set is
  initially {sand, red sand}.
- Random-tick sampler exists (3 positions/section/tick,
  caller-seeded RNG) but behaviour gets `sky_darkening`,
  not day time; dispatch is hand-listed per family.
- No merge-on-place, no sneak-bypass, no partial break:
  `try_place` refuses same-id targets, `try_break` clears
  the whole cell.
- No entity-contact/standing seam; behaviour cannot see
  entities; `BehaviorOutcome` cannot spawn mobs.
- No enchantment context in loot (Silk inexpressible).
- Geometry: single-box `NonFull` extents duplicated in
  meshing/physics, centred fallback, stretched UVs; no
  multi-box cluster model.
- Zombie AI exists (chase/attack) but no egg goal, no
  pathfinding to a block target, no `mobGriefing`.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/item/tiles | 12 (eggs×hatch), stack-64 item, 3 crack tiles | Absent | Registration |
| Merge-on-place | Click cluster +1 egg, hatch preserved, cap 4 | `try_place` refuses same-id; no sneak-bypass | **Identity** |
| Hatching | Sand-only, 1/500 vs 100% pre-dawn window, all hatch at once | No day time in random tick; no dispatch arm; no mob-spawn channel | **Identity** |
| Turtle entity | Baby hatches facing south; breeding lays eggs; scute | No turtle kind, no breeding/home/scute | **Identity / source** |
| Trampling | Fall 1/3, stand 1/100/tick, sneak-safe, kind exclusions | No entity-contact seam | **Identity** |
| Zombie egg-seeking | 47×7×47, 2-air rule, mobGriefing, target priority | Zombie chases player only | Behaviour |
| Partial removal | Mine/trample/piston remove 1 egg | Break clears whole cell | Behaviour |
| Loot | Silk-only, 1 item, hatch resets | No enchantment context; interim drop=None | Clone trap |
| Model | 1–4 egg sub-boxes, crack tiles | Single stretched box fallback | Visual (Marwan's class) |
| Collision | eggs=1 offset 9×7×9; eggs≥2 14×7×14 | Duplicated extents tables, centred fallback | Geometry |
| Support | Floats, no gravity, supports lantern below | Must not inherit plant soil gate / pop | Clone trap |
| Sound / map | Metal sound, map 2 SAND | Defaults would be wrong if cloned from sand/stone | Clone trap |

## 4. Dependency-ordered plan

1. **Merge-on-place seam** (shared with segmented ground
   cover + candles): clicked-block accumulation arm in
   `try_place`, sneak-bypass, per-family cap and
   state-preservation descriptor. Pin: merge preserves
   `hatch`, cap refuses, sneak places adjacent, item
   consumed per merge.
2. **Rows + geometry**: 12 states, item, 3 Faithful tiles,
   per-state extents (eggs=1 offset box, eggs≥2 wide box)
   from one shared source for meshing+physics, multi-box
   cluster model with cropped UVs, crack tile per `hatch`,
   drop=None interim, push Destroy, map 2, metal sound,
   no support gate/pop. Pin extents and no-drop.
3. **Partial-removal arm**: break/trample/piston decrement
   `eggs`, remove at 0; loot hook ready for Silk context.
4. **Day time into random tick** (shared): pass day time
   (or a hatch-chance value) alongside `sky_darkening`;
   crack arm gated on sand/red-sand/suspicious-sand below,
   1/500 vs window-100%, seeded RNG only. Pin window
   boundaries 21062/21904 and substrate set.
5. **Turtle entity + spawn channel**: `BehaviorOutcome`
   mob-spawn intents executed at the composition root;
   baby turtle kind facing south, growth, scute on
   maturity; hatch removes block and spawns `eggs` babies.
6. **Entity-contact seam** (shared with plates/tripwire):
   landing + standing events with kind/sneak context;
   trample rolls 1/3 and 1/100, exclusions
   (turtle/bat/non-living), one-egg decrement, falling-block
   negative.
7. **Zombie egg goal**: detection box, 2-air rule,
   `mobGriefing`, player/villager/golem priority; needs
   block-target pathing beyond current chase steering.
8. **Breeding source**: seagrass, love mode, home beach,
   digging/laying 1–4; beach spawning. Until then
   creative-only, labelled.

`--` held until merge + hatch-on-sand with the night window
+ trampling + partial removal work end-to-end; zombie
seeking and breeding as named deferrals only if Marwan
accepts creative-sourced eggs meanwhile.

## 5. Owner questions

- Registration-first interim (12 inert rows, labelled) or
  hold until merge-on-place + contact seams exist, since an
  unclusterable, untrampleable, unhatchable egg is the fake
  class?
- Is turtle egg the proving case for merge-on-place
  (ahead of pink petals/candles), and for the
  entity-contact seam (ahead of pressure plates)?
- Day-time plumbing shape: pass raw day time into
  `random_tick`, or a precomputed per-block chance
  (environment-attribute style, as 26.1 does)?
- Zombie egg-seeking in `--` criteria, or deferred with
  mob AI generally?
