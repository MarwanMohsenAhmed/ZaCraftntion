# Calibrated Sculk Sensor — deep analysis

Block: `minecraft:calibrated_sculk_sensor`. ZaCraftntion: **absent
entirely** — no state, item, tile, recipe, or behaviour arm names it
(grep `calibrated_sculk_sensor`, `sculk_sensor`, `amethyst_shard`, and
`comparator` over `crates/` is empty; only the BLOCK-LIST entry and the
sibling `zc:sculk` cube, state 821, exist). Allocation needed, counts
only, no ids claimed: **384 states / 1 item / 3 calibrated-specific
tiles** (`calibrated_sculk_sensor_top`,
`calibrated_sculk_sensor_input_side`,
`calibrated_sculk_sensor_amethyst`) **plus the 5 shared sensor tiles**
from `sculk_sensor.md` (`sculk_sensor_side`, `sculk_sensor_bottom`,
`sculk_sensor_top` is replaced by the calibrated top, and the two
tendril strips) — 8 tiles standalone, 3 marginal if the plain sensor
lands first — plus a block entity. All eight Faithful tiles verified
present in both local clones (f32 + f64); the tendril tiles are
animated strips (32×512 / 64×1024 = 16 frames, active frametime 1,
inactive frametime 2) and must be cropped to frame 1 like
prismarine/sculk until animated textures exist. The three calibrated
tiles are single-frame.

Headline: this is not a second sensor cube. It is the plain sensor's
whole **game-event / vibration machine** (see `sculk_sensor.md`, whose
listener design this analysis assumes and does not re-derive) with
four deltas that are its identity: **double range (16)**, **faster
cycle (10 active + 10 cooldown)**, a **directional redstone input
that filters to one frequency**, and **one dead output face**. Every
one of those deltas hits a seam that does not exist here: there is no
event bus to filter, no analog input query to read the filter with,
no per-direction analog output profile to suppress one face of, and
no facing-aware placement for a horizontal-only device. Landing it
before the plain sensor's machine would clone the machine; landing it
as an inert cube would fake parity in exactly the way the
lever/candle approximations were rejected. It should be the second
row of a parameterised listener descriptor, never a fork.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **384 states**: `facing` (north/south/west/east, horizontal only) ×
  `power` (0–15) × `sculk_sensor_phase`
  (`inactive` / `active` / `cooldown`) × `waterlogged` (bool).
  Dump: 26.1 block 1002, states 24786–25169, default 24787;
  1.21.11 block 1000, states 24584–24967, default 24585. Identical
  rows in both versions. Default is `facing=north, power=0,
  phase=inactive, waterlogged=false` `[verify default-state decode]`.
  As with the plain sensor, most of the space is unreachable by
  construction (`power>0` only in `active`), but all 384 must be
  allocated because `/setblock` and save round-trip can name any of
  them `[verify unreachable combos preserved verbatim on load]`.
  This is the largest single-block state allocation in the sculk
  family and one of the largest in the game; the registry is
  append-only u16, so the waterlogged half (192 states) rides the
  project-wide waterlogging convention decision — allocate now or
  192 dry states, owner call, never silently.
- **Facing semantics (clone trap)**: `facing` is the direction the
  amethyst **input** face points — i.e. the input side is the face
  at `pos + facing`, and placement sets it **opposite** the
  direction the player faces. This is the reverse of piston/command
  placement here (`facing_from_look` in
  `crates/zc-sim/src/interaction.rs:55` faces the block the way the
  player looks, including up/down). A calibrated arm must invert
  the horizontal look direction and clamp vertical looks to the
  horizontal dominant axis `[verify exact yaw-sector rule against
  decompiled placement]`. Getting the sign wrong puts the filter
  input on the wrong face and is invisible in tests that only check
  "a facing was stored" — pin with a place-while-facing-south →
  input-on-north test.
- **Static row**: identical to the plain sensor — hardness 1.5,
  blast resistance 1.5, stack 64, emission **1** in every phase,
  `filterLight` **0** (light passes through despite the full-cube
  collision box; dump `boundingBox: block`, Wiki "Transparent:
  Yes"), non-flammable, does not catch from lava, map colour
  **23 COLOR_CYAN** (Java; do not copy the sibling `zc:sculk`
  map 29), note-block instrument harp (default), dedicated
  `sculk_sensor` sound type (shared with the plain sensor; no
  `SoundGroup` variant exists here). Full collision, spawnable top
  `[verify]`, sight opacity `[verify — filterLight 0 suggests mobs
  see through it, pin before wiring]`.
- **Harvest**: hoe fastest, **no harvest gate** — any tool or hand
  breaks it (hand 2.25 s; wooden hoe 1.15 s; golden 0.2 s). Drop is
  **Silk Touch only**; without silk, **5 XP and no item**. Same
  unexpressible drop as the plain sensor: interim `drop = None`
  labelled XP/silk-pending. A guaranteed self-drop would silently
  delete the silk economy — worse here than for the plain sensor,
  because the calibrated sensor is craftable, so self-drop would
  also make the recipe a one-way duplication-free loop that
  Minecraft deliberately does not allow.
- **Piston**: **immovable** — `PushReaction::Block`, no slime/honey
  stick. Already honoured by `crates/zc-behavior/src/piston.rs:99`;
  one explicit props field, default `Normal` would be wrong.
- **Identity delta 1 — range 16**: detects game events in a
  spherical radius of **16 blocks** (plain: 8). Travel delay is
  still **1 tick per block**, so a max-range vibration takes up to
  ~16 ticks to arrive, during which the sensor is deaf. The
  listener registry therefore cannot assume the plain sensor's
  radius for its spatial index or its occlusion raycast length;
  range must be a descriptor parameter, and the wool-occlusion ray
  is twice as long (more edge-grazing cases, same
  `[verify raycast rule]` as the plain sensor).
- **Identity delta 2 — cycle 10 + 10**: on arrival, `active` for
  **10 ticks**, then `cooldown` for **10 ticks**, then `inactive`
  (plain: 30 + 10). Minimum retrigger period is travel + 20 ticks.
  Placement cooldown: the plain sensor starts in a 10-tick
  cooldown; assume the same here `[verify — Wiki does not restate
  it for the calibrated variant]`. Active/cooldown lengths are
  descriptor parameters alongside range.
- **Identity delta 3 — frequency filter input**: a redstone signal
  fed into the **input face** (`pos + facing` side) with strength
  **1–15** makes the sensor detect **only** vibrations of that
  frequency; strength **0** (no input) detects all frequencies.
  The input is read as a redstone component input — since 23w14a it
  accepts signals "more consistently with other Redstone
  components", including **through a block** (strongly powered
  solid in front of the input face counts). What is sampled is the
  **strength**, not a boolean: dust decaying to 7 in front of the
  input filters to frequency 7. Open timing question, flagged not
  guessed: is the filter sampled at **event emission**, at
  **arrival/activation**, or continuously (a filter change while a
  vibration is in flight retunes or discards it)?
  `[verify against decompiled CalibratedSculkSensorBlock /
  VibrationListener accept logic]`. The answer decides whether the
  in-flight event record must snapshot the filter or re-read the
  world on arrival, so it must be pinned before the listener is
  wired, not after.
- **Identity delta 4 — dead output face**: while active, output
  `power` = `max(1, 15 - floor(15 / 16 * distance))` (plain uses
  15/8; same `[verify distance definition]` as the plain sensor).
  Emission is in every direction **except the input face**: the
  block **below** is strongly powered at that strength; top and
  the three non-input sides behave as though the sensor itself is
  the strongly powered block; the input side emits **nothing** —
  which is what makes the filter input usable without the sensor
  feeding its own output back into its filter. This is a
  per-direction (strength, strong/weak/none) profile keyed by
  `facing`, the hardest proving case for the analog seam: strength
  varies per activation *and* one direction is suppressed by
  state.
- **Same-tick selection**: unfiltered, if several vibrations arrive
  in the same tick the **highest frequency** wins (Wiki: some
  actions emit two vibrations at once — eating is 3 + 8, landing
  with fall damage is 2 + 7 — and unfiltered detection picks the
  highest; filtered detection can pick either). This pins the
  selector rule the plain-sensor analysis left `[verify]` for the
  calibrated unfiltered case; whether the plain sensor shares the
  highest-frequency rule is still `[verify]`. Losers are discarded,
  not queued. Note the interaction with the filter: filtering is
  an accept/reject gate on candidates, selection is among accepted
  candidates — with a filter set, at most one frequency can win,
  but two same-frequency events at different distances still need
  a tie-break `[verify — closest vs first-registered]`, because
  distance decides output strength.
- **Comparator output**: frequency of the last detected vibration
  (1–15) from the block entity's `last_vibration_frequency`,
  independent of distance-based `power`. With a filter set this is
  trivially the filter value; unfiltered it is the diagnostic that
  makes the frequency table readable. No comparator block exists
  here.
- **Frequency table**: identical to the plain sensor (1 step/swim/
  flap … 15 entity die/explode, each with a `resonate_N` twin) —
  see `sculk_sensor.md`. Frequencies are properties of the event,
  emitted by the actor; the filter only compares against them.
  Filtered resonance: an adjacent amethyst block re-emits only
  vibrations matching the filter (it re-emits what the sensor
  detected, and a filtered sensor detects only its frequency).
- **Inherited behaviour** (same as plain sensor, not re-derived):
  sneaking suppresses frequency 1–3 vibrations, stepping directly
  on the sensor always activates it; wool/carpet occlusion and
  dampening; amethyst resonance relay; player-caused detections
  relay to sculk shriekers within 8 blocks of the **sensor**
  (not 16 — the shrieker relay radius does not scale with the
  calibrated range `[verify]`); sensors do not detect other sculk
  sources or the warden (Java); waterlogged sensors detect but
  are silent. Source attribution must ride with the event.
- **Block entity**: `minecraft:calibrated_sculk_sensor` BE, same
  payload as the plain sensor: `last_vibration_frequency` plus the
  `listener` (incoming event distance/game_event/source pos/
  source and projectile-owner UUIDs, `event_delay`, selector
  candidate). The filter value itself is **not** stored — it is
  re-read from the world input — which is why the sampling-timing
  question above matters for save/load: an in-flight vibration
  saved mid-flight resumes against whatever filter the input
  presents after load `[verify]`.
- **Model**: full cube plus four animated tendril planes on top
  (shared with plain sensor) plus the amethyst input dressing:
  `calibrated_sculk_sensor_input_side` on the facing face,
  `calibrated_sculk_sensor_top` on top (amethyst stripe pointing
  toward the input), `calibrated_sculk_sensor_amethyst` on the
  crystal element. Facing therefore rotates three things: which
  side gets the input tile, the top tile's stripe orientation
  (UV rotation — the mesher has none; lying logs/glazed terracotta
  wait on the same seam), and the amethyst element position
  (multi-box/cropped-UV wave, lever/candle class). A cube with the
  input tile on a fixed side would lie about where the filter
  input is — the one thing the player must be able to read off
  the model. Collision/outline is the plain cube
  `[verify tendrils/amethyst have no collision of their own]`.
- **Source**: **crafting only** — it does not generate naturally.
  Recipe: 1 sculk sensor + 3 amethyst shards in a T (shards above,
  left, right of the sensor), crafting table. Neither ingredient
  exists here: no sculk sensor item, no amethyst shard item
  (`zc:amethyst_block` 815 and `zc:budding_amethyst` 816 exist as
  inert cubes; shard source — amethyst clusters — absent). The
  recipe is shaped; our `Recipe` (`crates/zc-items/src/lib.rs:1019`)
  is ingredient-counts only, so the T shape cannot be expressed
  exactly — a counts-only 3-shard + 1-sensor recipe is an
  approximation to label, or wait for shaped crafting. Renewable
  in Minecraft once the plain sensor and shard chains exist;
  creative-only here until both do.

## 2. Current ZaCraftntion behaviour

- **Absent**: registry at 902 states (`BUILTIN_COUNT`), tiles at
  442 (`BUILTIN_TILE_COUNT`) at analysis time (parent wave in
  flight; counts only, no ids claimed). No item, recipe, or
  behaviour arm. The plain sensor is also absent, so there is no
  listener machine to parameterise yet — this block cannot land
  before `sculk_sensor.md`'s plan steps 1–3 (event bus, listener
  registry, analog seam) without forking them.
- **No game-event system**: nothing emits, routes, or listens to
  typed events (full audit in `sculk_sensor.md`). The filter has
  nothing to filter; range 16 vs 8 is meaningless without a
  listener registry whose spatial query takes a radius.
- **No analog input query**: redstone reading here is boolean.
  `source_powers_direction` (`crates/zc-behavior/src/redstone.rs:27`)
  answers true/false at strength 15 for lever/redstone-block/lit
  torch; `compute_wire_power` returns 15 for any adjacent source
  or strongly powered solid, else decayed wire power. Reading a
  filter needs the inverse: **strength delivered into one named
  face**, including through a strongly powered solid, from dust,
  sources, and (later) repeaters/comparators. No such query
  exists; `is_neighbor_powering` collapses everything to bool.
  This input-strength query is shared with comparator side-input
  and repeater locking — design it once, directionally.
- **No analog/directional output profile**: output is the same
  boolean seam. The calibrated sensor needs strength 1–15,
  below-strong, elsewhere-self-strong, and **none toward
  `facing`** — state-dependent direction suppression. The
  conductor derivation (`is_redstone_conductor`: full cube +
  collision + opaque layer) would also misfire on a
  `filterLight 0` full cube; needs the explicit
  conductor/emission-profile field.
- **No facing placement for horizontal devices**: `try_place`
  orients pistons/command blocks along look (including vertical)
  and logs by clicked face. Nothing places opposite-look,
  horizontal-clamped. The inversion is a three-line arm once the
  state exists, but it is a new placement class (observer,
  dispenser, and other horizontal-facing devices will want
  variants of it — note observer/dispenser face *toward* look
  differently again; do not generalise blindly).
- **No per-sensor state store**: scheduled queue carries
  `(due_tick, priority, pos)` with no payload
  (`crates/zc-sim/src/schedule.rs`); `BehaviorOutcome`
  (`crates/zc-behavior/src/lib.rs:224`) has edits/schedule/
  triggers/falling spawns/drops, no event or listener channel.
  In-flight vibrations over a 16-block radius (up to ~16 ticks
  deaf), selector candidates, and `last_vibration_frequency`
  have nowhere to live; no block-entity store, save v1 has no BE
  section.
- **No XP / Silk Touch / enchantment context**: 5-XP-or-silk drop
  unexpressible; interim `drop = None` labelled.
- **Occlusion/dampening tags absent**: wool (16) and carpet (16)
  rows exist with no vibration flags; no centre-to-centre raycast
  helper (physics DDA is targeting, different semantics).
- **Ingredients absent**: no sculk sensor, no amethyst shard, no
  shaped crafting. Amethyst block row exists for resonance.
- **What exists to build on**: scheduled queue with priorities,
  `neighbor_changed` wake machinery, piston `PushReaction::Block`
  handling, sneak input state, wool/carpet/amethyst rows, hoe
  tool rows (speed-only arm expressible), `facing_from_look`
  as the thing to invert and clamp.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/item/tiles | 384 / 1 / 3 + 5 shared + BE | absent | blocker |
| Game events + listener | typed/frequencied/attributed, travel delay, deafness | no event system (plain sensor plan) | **identity** |
| Range / cycle | 16 sphere; active 10 + cooldown 10 | no listener to parameterise | **identity** |
| Frequency filter | input-face strength 1–15 selects one frequency, 0 = all, through-block accepted | no analog input query; boolean redstone only | **identity** |
| Dead output face | no emission toward `facing`; below strong, else self-strong, strength by distance/16 | boolean 15-or-nothing, no direction profile | **identity** |
| Facing placement | input opposite player look, horizontal only | look-facing (piston) and clicked-face (log) only | high |
| Selector | highest frequency unfiltered; filtered tie-break `[verify]` | no candidate store | high |
| Comparator frequency | last frequency from BE | no comparator, no BE, no analog channel | high |
| Wool occlusion/dampening | centre-ray occlusion over 16 blocks + dampening | wool rows only, no tags/raycast | high |
| Sneak suppression | freq 1–3 silent; on-top always fires | sneak state exists, unconsumed | high |
| Amethyst resonance | adjacent amethyst re-emits detected (filtered) frequency | amethyst inert cube | medium |
| Shrieker relay | player-attributed, 8 from sensor `[verify radius]` | no shrieker/warden; attribution undesigned | medium (design now) |
| Drop | silk self / else 5 XP, hoe fastest, no gate | `drop=None` expressible; XP/silk absent | medium |
| Recipe | shaped T: sensor + 3 shards | neither ingredient exists; counts-only recipes | medium |
| Piston | immovable, no stick | `PushReaction::Block` honoured, must set | low (one field) |
| Model | cube + tendrils + amethyst input dressing, facing-rotated top stripe | tiles copyable; tendrils/amethyst need multi-box wave, top needs UV rotation | medium |
| Persistence | BE listener + last frequency save | save v1: no BE/scheduled ticks | shared |

## 4. Dependency-ordered plan

1. **Plain sensor machine first** (`sculk_sensor.md` steps 1–3):
   game-event bus with frequency table and source attribution;
   listener registry parameterised by **(range, active ticks,
   cooldown ticks, filter)** from day one so this block is a
   descriptor row (16, 10, 10, input-face filter), not a fork;
   analog redstone seam with per-direction (strength,
   strong/weak/none) emission and explicit conductor flag.
   Pin the filter sampling-timing question before wiring the
   listener accept path.
2. **Analog input-strength query**: strength delivered into a
   named face from dust/sources/strongly-powered solids (later
   repeater/comparator), shared with comparator side-input.
   Regression-pin existing boolean consumers (lamp, TNT, piston,
   torch inhibition) against the strength-based rewrite.
3. **Rows**: 384 states (facing × power × phase × waterlogged,
   our ordering), item, 3 calibrated tiles (+5 shared if the
   plain sensor has not landed), props arm (1.5/1.5, hoe
   speed-only no gate, emission 1, opacity 0, map 23,
   `PushReaction::Block`, drop `None` labelled XP/silk-pending,
   sound group decision). Waterlogged allocation rides the
   append-only convention decision — 384 now or 192 dry, owner
   call.
4. **Facing placement arm**: opposite horizontal look, clamped;
   pin place-facing-south → input-north, and vertical-look
   sector behaviour. Meshing: input tile on `facing` face;
   top-stripe UV rotation and amethyst element deferred to the
   UV-rotation / multi-box waves, labelled — but the input face
   must read correctly from the cube tiles alone in the interim.
5. **Filter + phase/output arm**: on candidate arrival, accept
   iff filter is 0 or equals event frequency (sampling point per
   step 1 pin); selector highest-frequency unfiltered, pinned
   tie-break filtered; active 10 → cooldown 10 → inactive,
   placement cooldown; output profile with dead `facing` face.
   Acceptance tests: strength-5 input ignores step (1) and block
   place (13), fires on equip/dismount (5); input through a
   strongly powered solid filters; dust decaying to 7 filters
   to 7; unfiltered eating (3+8) reports frequency 8, filtered
   to 3 reports 3; event at distance 16 fires at strength 1
   after ~16 ticks, distance 17 never; second event during
   travel/active/cooldown ignored; output dust on input face
   reads 0 while below/beside/above read pinned strengths;
   piston cannot push/pull, slime does not stick; wool wall at
   distance 12 blocks detection.
6. **Comparator + persistence**: `last_vibration_frequency` in BE
   store, comparator analog read; save v2 BE section round-trips
   listener + last frequency (in-flight resume vs live filter
   pinned). Amethyst resonance arm (filtered re-emission).
7. **Source chain**: plain sensor item (deep dark / ancient city /
   catalyst) + amethyst shard item (clusters) + shaped crafting
   or labelled counts-only recipe. Creative-only until then.
8. **Polish deferrals, labelled**: tendril/amethyst multi-box
   model + animation, top UV rotation, clicking sounds
   (licensed/original only, silent when waterlogged), vibration
   particles, shrieker relay + warden.

## 5. Owner questions

- Land as the plain sensor descriptor's second row (recommended)
  or rows-first creative-only inert cube like copper? An inert
  calibrated sensor that never hears and cannot be filtered is
  fake parity twice over; if rows land first they must be
  labelled deaf and unfilterable.
- Waterlogged: allocate all 384 states now (append-only bet) or
  192 dry states until the waterlogging convention is decided?
  This is the largest single allocation riding that decision.
- Recipe: counts-only approximation (3 shards + 1 sensor, any
  arrangement) labelled, or hold the recipe until shaped
  crafting exists?
- `--` criteria: recommended after event bus + listener +
  filter input + dead-face analog output + facing placement +
  occlusion/sneak + comparator frequency land, with tendril/
  amethyst model, particles, sounds, shrieker relay, and the
  ingredient source chain as labelled deferrals.
- Filter sampling timing, filtered same-frequency tie-break,
  shrieker relay radius, placement cooldown, and in-flight
  save/resume semantics each need one verified answer
  (decompiled or in-game) before step 5 wiring — flagged
  `[verify]` above, not guessed.
