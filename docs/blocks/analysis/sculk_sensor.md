# Sculk Sensor — deep analysis

Block: `minecraft:sculk_sensor`. ZaCraftntion: **absent entirely** —
no state, item, tile, recipe, or behaviour arm names it (grep
`sculk_sensor` over `crates/` is empty; only the BLOCK-LIST entry
and the sibling `zc:sculk` cube, state 821, exist). Allocation
needed, counts only, no ids claimed: **96 states / 1 item /
5 tiles** + a block entity. Faithful tiles verified present in
both local clones (`sculk_sensor_top`, `sculk_sensor_side`,
`sculk_sensor_bottom`, `sculk_sensor_tendril_active`,
`sculk_sensor_tendril_inactive`, f32 + f64); the two tendril
tiles are animated strips (32×512 / 64×1024 = 16 frames,
frametime 1) and must be cropped to frame 1 like
prismarine/sculk until animated textures exist.

Headline: this is not a glowing cube with a redstone arm. It is
the consumer end of Minecraft's whole **game-event / vibration
system** — every action in the game emitting a typed, frequencied
event, a listener registry with travel delay and wool occlusion,
and an analog redstone output. None of that infrastructure
exists here, and an inert cube would fake parity in exactly the
way the lever/candle approximations were rejected.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **96 states**: `power` (0–15) × `sculk_sensor_phase`
  (`inactive` / `active` / `cooldown`) × `waterlogged` (bool).
  Dump: 26.1 block 1001, states 24690–24785, default 24691;
  1.21.11 block 999, states 24488–24583. Identical rows in both
  versions. Default is `power=0, phase=inactive,
  waterlogged=false` `[verify default-state decode]`. Note the
  state space is mostly unreachable by construction: `power>0`
  only in `active`, `power=0` in `inactive`/`cooldown` — but all
  96 must be allocated because `/setblock` and save round-trip
  can name any of them `[verify unreachable combos are preserved
  verbatim on load]`.
- **Static row**: hardness 1.5, blast resistance 1.5, stack 64,
  emission **1** in every phase (active only brightens the
  tendril texture, not the light level), `filterLight` **0** —
  light passes through it despite the full-cube collision box
  (dump `boundingBox: block`, Wiki "Transparent: Yes"). This is
  the glowstone/lamp trap class: opacity must be 0, not derived
  from the cube shape. Non-flammable, does not catch from lava.
  Map colour **23 COLOR_CYAN** (Java; Bedrock 29 is a clone
  trap — do not copy the sibling `zc:sculk` map 29). Note-block
  instrument harp (default). Dedicated `sculk_sensor` sound
  type; no `SoundGroup` variant exists here. Full collision,
  spawnable top `[verify]`, sight opacity `[verify — filterLight
  0 suggests mobs see through it, pin before wiring]`.
- **Harvest**: hoe is fastest but there is **no harvest gate** —
  any tool or hand breaks it (hand 2.25 s; wooden hoe 1.15 s;
  golden 0.2 s). Drop is **Silk Touch only**: without silk it
  drops **5 XP and no item**, like the sibling sculk cube. So
  the props arm is `drop = None` + an XP amount that has
  nowhere to live today (no XP system, no `xp_range` field, no
  enchantment context — shared with ores/sculk/catalyst).
  Landing it with a guaranteed self-drop would silently delete
  the silk economy, same bug class as nylium.
- **Piston**: **immovable** — `PushReaction::Block`. Pistons
  cannot push or pull it; slime/honey do not stick to it. Our
  piston already honours `PushReaction::Block`
  (`crates/zc-behavior/src/piston.rs:99`), so this is one props
  field, but it must be set explicitly: the default is `Normal`
  and a cloned cube arm would make it pushable.
- **Identity — vibration listener**: detects **game events**
  within a spherical radius of **8 blocks**. Every vibration
  has a type and a **frequency 1–15** (table below). When an
  event fires in range, the signal travels from source to
  sensor at **1 block per game tick**; on arrival the sensor
  enters `active` for **30 ticks**, then `cooldown` for
  **10 ticks**, then `inactive`. It is deaf while a signal is
  travelling, while active, and while cooling down — minimum
  retrigger period is travel + 40 ticks. Placing the sensor
  also starts it in a 10-tick cooldown, so it cannot hear its
  own placement contraption unpowering. (Pre-1.20 numbers were
  40 active / 1 cooldown; do not clone old guides.)
- **Same-tick selection**: if several vibrations arrive in the
  same tick, a selector picks one candidate (the block entity
  stores `listener.selector` with the candidate event and tick)
  `[verify selection rule — highest frequency vs closest —
  against decompiled VibrationSelector; the calibrated sibling's
  unfiltered mode is documented as highest-frequency]`. The
  losers are discarded, not queued.
- **Redstone output (analog, directional)**: while active,
  `power` = `max(1, 15 - floor(15 / 8 * distance))` where
  distance is from the vibration's block to the sensor
  `[verify exact distance definition — centre-to-centre vs
  block offset; Wiki claims maximum when the vibration is
  directly on top, which the naive centre distance of 1 does
  not give]`. Emission is in **every direction including up**,
  but asymmetric in kind: the block **below** is **strongly**
  powered at that strength; in all other directions the sensor
  itself behaves as the strongly powered block (so dust beside
  or above it reads the strength, and a solid beside it relays
  as weak). This is a per-direction (strength, strong/weak)
  profile, not a boolean.
- **Comparator output**: a comparator reading the sensor outputs
  the **frequency of the last detected vibration** (1–15),
  stored in the block entity as `last_vibration_frequency` —
  independent of the distance-based `power`. This is the entire
  point of the frequency table: distance on the wire, type on
  the comparator. No comparator block exists here yet either.
- **Frequency table** (1.20+ simplified scheme; pre-1.20 values
  differ and must not be cloned): 1 step/swim/flap, 2 projectile
  land/hit ground/bounce/splash, 3 item interact
  finish/projectile shoot/instrument play, 4 entity
  action/elytra glide/unequip, 5 dismount/equip, 6 mount/entity
  interact/shear, 7 entity damage, 8 drink/eat, 9 container
  close/block close/deactivate/detach, 10 container open/block
  open/activate/attach/prime fuse/note block play, 11 block
  change, 12 block destroy/fluid pickup, 13 block place/fluid
  place, 14 entity place/lightning/teleport, 15 entity
  die/explode. Each also has a `resonate_N` twin (below).
  Frequencies are properties of the **event**, emitted by the
  actor — the sensor only reads them.
- **Sneaking**: a sneaking player produces no vibrations for
  frequency 1–3 actions (moving, landing without damage, item
  interactions, shooting — though the projectile landing still
  vibrates). Stepping **directly on** the sensor always
  activates it, sneaking or not. Sneak state exists in
  `zc-sim` input/movement; nothing consumes it as an event
  suppressor today.
- **Wool occlusion**: if the ray from sensor centre to source
  centre passes through any wool block (or carpet — the
  `occludes_vibration_signals` / `dampens_vibrations` tags),
  the vibration is not detected. Footsteps on wool/carpet,
  placing/breaking wool/carpet, and wool items landing produce
  no vibration at all. Edge-grazing rays: either of the two
  edge-adjacent blocks may occlude, not both `[verify exact
  raycast rule against decompiled VibrationListener]`. Wool
  (16 colours) and carpet (16) rows exist here; no occlusion or
  dampening tag/field does.
- **Amethyst resonance**: when a sensor detects a vibration, any
  **adjacent amethyst block** re-emits it as `resonate_N` with
  the same frequency, detectable by other sensors — the relay
  mechanic. `zc:amethyst_block` (815) exists as an inert cube;
  resonance is a behaviour arm on the sensor's activation, not
  on the amethyst.
- **Shrieker relay**: player-caused vibrations detected by a
  sensor are passed to sculk shriekers within 8 blocks of the
  **sensor** (wool between sensor and shrieker blocks this
  too). Source attribution (player vs dispenser vs mob) must
  therefore ride along with the event. Shrieker/warden do not
  exist here; the attribution field must be designed in from
  the start or retrofitted painfully.
- **Negatives pinned**: sensors do not detect vibrations from
  other sculk sources or from the warden (Java). Waterlogged
  sensors still detect but are **silent** (no clicking).
  Fluid flow, wire shape changes, repeater/comparator setting
  changes, and several support-loss pops produce no vibration
  (Wiki list) — event emission is per-action opt-in in
  Minecraft, not "any block change vibrates".
- **Block entity**: `minecraft:sculk_sensor` BE holds
  `last_vibration_frequency` and the `listener` (incoming event:
  distance, game_event id, source pos, source/projectile-owner
  UUIDs; `event_delay` ticks remaining; selector candidate).
  In-flight vibrations and the last frequency therefore
  survive save/load in Minecraft `[verify delay resumes vs
  restarts]`.
- **Model**: full cube (top/side/bottom tiles) plus four
  tendril planes on top that animate (inactive sway vs active
  clicking, 16-frame strips). The tendrils are part of the
  block model, cutout planes above the cube top face — the
  multi-box/cropped-UV wave (lever/candle class), not a
  stretched inset box. Collision/outline is the plain cube
  `[verify tendrils have no collision/outline of their own]`.
- **Source**: deep dark biome + ancient cities (chest loot
  1–3 @ 23%), and sculk catalyst has a 9% chance to generate
  one on top of sculk when spreading. No deep dark, ancient
  city, catalyst, or shrieker exists here — creative-only
  until then. **Recipe**: none for the sensor itself; it is an
  ingredient for the calibrated sensor (sensor + 3 amethyst
  shards, T shape) — amethyst shard item does not exist here.
- **Calibrated sibling** (separate analysis, shared machine):
  384 states (`facing` × power × phase × waterlogged), range
  **16**, active **10** ticks, cooldown 10, amethyst input side
  emits nothing and a signal into it filters to exactly that
  frequency (no input = all frequencies, highest wins),
  strength formula uses 15/16. Design the listener
  parameterised by (range, active ticks, filter) once, or the
  sibling becomes a copy-paste fork.

## 2. Current ZaCraftntion behaviour

- **Absent**: registry is at 900 states (`BUILTIN_COUNT`),
  tiles at 440 (`BUILTIN_TILE_COUNT`) at analysis time (parent
  wave in flight; counts only, no ids claimed). No item, no
  recipe, no behaviour arm. The sculk family present today is
  exactly one inert cube (`zc:sculk`, drop `None`, map 29).
- **No game-event system at all**. Nothing in `crates/` emits,
  routes, or listens to typed events: player movement, block
  place/break, piston motion, entity damage/death, item drops,
  explosions — none of them produce a vibration record, and
  there is no listener registry to deliver one to. This is the
  identity gap; everything else is plumbing behind it. Event
  producers are spread across `zc-sim` (player actions),
  `zc-behavior` (pistons, TNT, fluids), `zc-entities` (mob
  movement/damage/death) and the viewer composition root —
  behaviour cannot see entities today, so the event bus has to
  live at composition-root level or in a new crate both sides
  can depend on without breaking the dependency rules
  (behaviour → registry+world only; entities →
  registry/world/physics).
- **Redstone output seam is boolean**. `source_powers_direction`
  (`crates/zc-behavior/src/redstone.rs:27`) answers true/false
  at strength 15; `compute_wire_power` returns 15 for any
  adjacent source or strongly powered solid. A sensor needs
  per-direction **strength 1–15** with the below-strong /
  elsewhere-self-strong asymmetry, and wire power must become
  `max(strength)` not `15 if any`. Same analog seam target
  block and comparator wait on; sensor is its hardest proving
  case because strength varies per activation.
- **Conductor derivation would misfire**: `is_redstone_conductor`
  derives from full-cube + collision + opaque render layer.
  The sensor is a full cube with `filterLight 0`; depending on
  the render layer chosen it either conducts like stone
  (wrong — it is a device whose output profile is explicit)
  or is excluded by accident. Needs the explicit
  conductor/emission-profile field other analyses keep asking
  for, pinned, not derived.
- **No pending-vibration representation**. The sim queue
  (`crates/zc-sim/src/schedule.rs:64`) dedups exact
  `(due_tick, priority, pos)` triples and carries no payload —
  an in-flight vibration (source pos, frequency, attribution,
  distance) cannot ride it. `BehaviorOutcome` has edits /
  schedule / triggers / falling spawns / drops, no event or
  listener channel. Phase timing (active 30 → cooldown 10 →
  inactive) fits scheduled updates, but the travel delay and
  deafness rules need per-sensor state: either the BE store
  (absent) or a composition-root listener table keyed by pos.
- **No block-entity store, no save section for it**: save v1
  has no BE, no scheduled ticks, no player section.
  `last_vibration_frequency` (comparator identity) and
  in-flight events have nowhere to persist.
- **No XP, no Silk Touch, no enchantment context**: the
  5-XP-or-silk drop cannot be expressed; interim `drop = None`
  matches the sibling sculk precedent but must be labelled.
- **Occlusion/dampening tags absent**: wool/carpet rows exist
  but carry no vibration flags; no centre-to-centre raycast
  helper exists (physics DDA is for targeting, different
  semantics).
- **Generation absent**: no deep dark biome, ancient city,
  catalyst spread, shrieker, or warden in `zc-terrain` /
  `zc-entities`. Creative-only source, labelled.
- **What does exist to build on**: scheduled queue with
  priorities, `neighbor_changed` wake machinery, piston
  `PushReaction::Block` handling, sneak input state, amethyst
  block row, wool/carpet rows, hoe tool rows (speed-only arm
  is expressible: `ToolTag::Hoe`, `requires_correct_tool =
  false`).

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/item/tiles | 96 / 1 / 5 + BE | absent | blocker |
| Game events | typed, frequencied, attributed, emitted by every action | no event system anywhere | **identity** |
| Listener | range 8 sphere, 1 tick/block travel, deaf while travelling/active/cooldown | no registry, no payload queue | **identity** |
| Phase machine | inactive → active 30 → cooldown 10; placement cooldown 10 | schedulable, but no per-sensor state store | **identity** |
| Analog output | strength by distance, below strong / elsewhere self-strong | boolean 15-or-nothing | **identity** |
| Comparator frequency | last frequency from BE | no comparator, no BE, no analog channel | high |
| Wool occlusion/dampening | centre-ray occlusion + no-vibration cases | wool rows only, no tags/raycast | high |
| Sneak suppression | freq 1–3 silent while sneaking; on-top always fires | sneak state exists, unconsumed | high |
| Amethyst resonance | adjacent amethyst re-emits `resonate_N` | amethyst inert cube | medium |
| Shrieker relay | player-attributed, 8 from sensor, wool-blockable | no shrieker/warden; attribution undesigned | medium (design now) |
| Drop | silk self / else 5 XP, hoe fastest, no gate | `drop=None` expressible; XP/silk absent | medium |
| Piston | immovable, no stick | `PushReaction::Block` honoured, must set | low (one field) |
| Model | cube + animated tendril planes, emission 1, opacity 0 | cube tiles copyable; tendrils need multi-box wave, strips cropped | medium |
| Source | deep dark / ancient city / catalyst 9% | none; creative-only | shared |
| Persistence | BE listener + last frequency save | save v1: no BE/scheduled ticks | shared |

## 4. Dependency-ordered plan

1. **Game-event bus (shared, do first)**: a `GameEvent` type
   (kind → frequency table above, source pos, source
   attribution: player/mob/block/projectile-owner) emitted at
   the composition root from sim/behaviour/entity actions.
   Start with the events our game can already produce (step,
   hit ground, block place/destroy, piston activate/deactivate,
   explode, entity damage/die, item landing `[verify which
   current actions map to which event]`) and pin the negatives
   (fluid flow, wire changes emit nothing). This bus is also
   what shrieker/warden/allay will consume; do not build a
   sensor-private shortcut.
2. **Listener registry + travel queue**: sensors register by
   pos with (range, active ticks, filter) parameters so the
   calibrated sibling is a second row, not a fork. Delivery
   after `ceil(distance)` ticks `[verify rounding]`, deafness
   while travelling/active/cooldown, same-tick selector rule
   pinned by test. Wool occlusion raycast + dampening checks
   at emission/delivery `[verify which stage occludes]`.
   Decide BE-store vs composition-root table now — persistence
   (step 6) argues BE store, shared with chest/furnace/sign.
3. **Analog redstone seam**: per-direction (strength,
   strong/weak) emission profile replacing the boolean
   `source_powers_direction`; `compute_wire_power` takes max
   strength; explicit conductor flag so devices stop deriving
   it from opacity. Regression-pin lever/torch/redstone-block
   behaviour before adding the sensor arm. Target block and
   comparator land on this seam.
4. **Rows**: 96 states (power × phase × waterlogged, our
   ordering), item, 5 tiles (tendril strips cropped frame 1),
   props arm (1.5/1.5, hoe speed-only no gate, emission 1,
   opacity 0, map 23, `PushReaction::Block`, drop `None`
   labelled XP/silk-pending, sound group decision). Waterlogged
   allocation rides the project-wide append-only convention
   decision — allocate now or dry-only 48, owner call, but do
   not allocate silently.
5. **Phase machine + output arm**: on delivery, set
   `power`/phase active, wake all neighbours, schedule +30 →
   cooldown (power 0, wake), +10 → inactive; placement enters
   cooldown. Acceptance tests: step at distance 1/4/8 →
   strengths pinned by formula; second event during
   travel/active/cooldown ignored; wool wall blocks, wool
   floor step silent; sneak walk silent, sneak on top fires;
   dust below vs beside vs above reads correct strength;
   piston cannot push/pull, slime does not stick.
6. **Comparator + persistence**: `last_vibration_frequency` in
   BE store, comparator analog read; save v2 BE section
   round-trips listener + last frequency (in-flight resume
   semantics pinned). Amethyst resonance arm on activation.
7. **Source chain**: deep dark biome + ancient city loot +
   catalyst spread (9% sensor) — its own terrain wave;
   creative-only until then, labelled. Calibrated sibling
   recipe waits on amethyst shard item.
8. **Polish deferrals, labelled**: tendril multi-box model +
   animation, clicking sounds (licensed/original only, silent
   when waterlogged), vibration particles, shrieker relay +
   warden.

## 5. Owner questions

- Land the game-event bus as its own system wave (recommended —
  sensor, shrieker, warden, allay all consume it), or rows-first
  creative-only inert cube like copper? An inert sensor that
  never hears anything is fake parity; if rows land first they
  must be labelled deaf.
- Waterlogged: allocate all 96 states now (append-only bet) or
  48 dry states until the waterlogging convention is decided?
- `--` criteria: recommended after event bus + listener +
  phase/output + occlusion/sneak + comparator frequency land,
  with tendril animation, particles, sounds, shrieker relay,
  and deep-dark source as labelled deferrals.
- Selector rule, distance/strength definition, occlusion
  raycast edge rule, and in-flight persistence need one
  verified answer each (decompiled or in-game) before step 2/5
  wiring — flagged `[verify]` above, not guessed.
