# Observer — deep analysis

Block: `minecraft:observer`. ZaCraftntion: **absent entirely** —
no state, item, tile, recipe, or behaviour arm names it (grep
`observer` over `crates/` is empty; only the BLOCK-LIST entry
exists). Allocation needed, counts only, no ids claimed:
**12 states / 1 item / 5 tiles**. Faithful tiles verified
present in both local clones (`observer_front`, `observer_back`,
`observer_back_on`, `observer_side`, `observer_top`, f32 + f64).

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **12 states**: `facing` (6: north/east/south/west/up/down) ×
  `powered` (bool). Dump: 26.1 block 676, states 14852–14863,
  default 14857; 1.21.11 block 674, states 14650–14661.
  Identical rows in both versions. Default facing is north,
  `powered=false` `[verify default-state decode]`.
- **Static row**: hardness 3.0, blast resistance 3.0, stack 64,
  `filterLight` 15 (fully opaque cube, full collision,
  suffocates, spawnable top), emission 0 in both powered
  states (the red back dot is texture only, not light),
  non-flammable, drops itself. Map colour 11 STONE and
  bass-drum note instrument `[verify both — stone-family
  defaults, not in dump]`. Dedicated stone-like sound type.
- **Harvest gate**: any pickaxe (dump `harvestTools` = all
  seven pickaxes, wooden and golden included) — this is a
  `ToolTier::Wood` gate, not stone-tier like copper. Hand
  breaks it with no drop. Breaking times (JE): hand 15 s,
  wooden 2.25 s, stone 1.15 s, iron 0.75 s, diamond 0.6 s,
  golden 0.4 s `[verify copper/netherite rows]`.
- **Identity — block-update detector**: the front face (the
  "face" texture) watches exactly one cell: the block directly
  in front of it (`pos + facing`). When that cell receives a
  block update — placed, broken, state change (crop growth,
  fluid level change, wire power change, door toggle, another
  observer's `powered` flip, …) — the observer schedules a
  pulse. It detects **updates, not state diffs**: some blocks
  emit an update without changing state and still trigger it
  `[verify which — e.g. comparator output change, note-block
  pitch change is a state change]`. It does **not** detect
  entities, item drops, or changes in any other cell,
  including its own sides/back.
- **Pulse timing (the contract)**: 2 game ticks after the
  detected update (1 redstone tick) `powered` flips to `true`
  and stays for exactly **2 ticks**, then flips back. Output
  is signal strength **15 from the back face only**
  (`pos - facing`), strongly powering the block behind it
  `[verify strong vs weak]`; the other five faces emit
  nothing. The back texture swaps to `observer_back_on`
  (red dot) while powered.
- **Retrigger rules**: an update arriving while a pulse is
  already scheduled or while `powered=true` does **not**
  queue a second pulse and does not extend the current one —
  the observer is blind during its 2-tick on-phase and its
  2-tick wind-up. Minimum retrigger period is therefore
  4 ticks from update to next accepted update `[verify exact
  boundary tick]`. This blindness is load-bearing in real
  circuits (observer clocks, flying machines); a
  level-triggered or queue-every-update implementation looks
  right in a screenshot and fails every timing test.
- **Placement facing**: the face points **toward the player**
  (facing = opposite of the player's dominant look axis,
  including up/down from pitch) — inverted versus piston
  placement. The arrow on the top/side texture points from
  face toward back, i.e. in the output direction. Placing an
  observer does not by itself emit a pulse, even if the
  watched cell is "interesting" — only a subsequent update
  triggers it.
- **Moved by piston**: an observer pushed/pulled by a piston
  **does** emit a pulse 2 ticks after arriving (placement
  hook with the moved flag), facing preserved. This is the
  flying-machine engine: observer → piston → observer moves →
  pulse → piston… Sticky pull counts the same. Normal push
  reaction, slime/honey stick applies.
- **Conductivity**: opaque full cube, conducts redstone like
  stone (dust can sit on top; strongly powering it relays
  like any solid) `[verify — device blocks differ, cf.
  copper bulb non-conductor]`. Its own output never feeds
  back into itself; two observers facing each other form a
  4-tick-period clock `[verify period]`, and an observer
  watching another's back chains pulses with 2-tick delay
  per hop.
- **Recipe**: 6 cobblestone + 2 redstone dust + 1 nether
  quartz → 1 observer (shaped, table). No reverse recipe.
  No comparator analog output. No waterlogging. Not a
  beacon base, not fuel.
- **Persistence**: `powered` is block state and saves; a
  scheduled-but-not-yet-fired pulse is a scheduled tick and
  must survive save/load or be honestly dropped `[owner
  call — shared scheduled-tick persistence question]`.

## 2. Current ZaCraftntion behaviour

- **Absent**: registry is at 868 states (`BUILTIN_COUNT`),
  tiles at 400 (`BUILTIN_TILE_COUNT`); neither names observer.
  No item row, no recipe (cobblestone and redstone dust items
  exist; **nether quartz item does not** — only quartz-block
  family items, so the recipe cannot resolve today).
- **Detection channel does not exist**. The only edit
  notification is `BehaviorEngine::neighbor_changed(registry,
  world, pos)` (`crates/zc-behavior/src/lib.rs:677`), which
  returns schedule requests for `pos`, its 6 neighbours, and
  second-hop reactive blocks. It is called by the viewer
  after **player** edits (`viewer.rs:602, 691, 775, 958,
  1939`) — but behaviour-produced edits (fluid flow, wire
  power change, piston push, crop growth, falling landing)
  are applied from `BehaviorOutcome.edits` in the drain loop
  (`viewer.rs:876ff`) **without** a `neighbor_changed` call;
  each behaviour step must remember to wake its own neighbours
  via `schedule_eligible_neighbors`. An observer added naively
  to the reactive set would therefore see player placements
  in front of it but be blind to exactly the updates it
  exists for: wire changes, fluid changes, piston movement.
- **No pending-pulse representation**. `BehaviorEngine` is
  stateless apart from config (`lib.rs:463`); the sim queue
  (`crates/zc-sim/src/schedule.rs:64`) dedups only exact
  `(due_tick, priority, pos)` triples. Two front updates one
  tick apart would enqueue two observer schedules at
  different due ticks and double-pulse, violating the
  retrigger rule. Minecraft guards with a has-scheduled-tick
  check; we have no equivalent query.
- **Output seam is close but boolean**: `source_powers_direction`
  (`crates/zc-behavior/src/redstone.rs:27`) already answers
  per-direction emission (lever all directions — itself
  wrong, torch except down, redstone block all). A powered
  observer arm is one match case: emit only toward
  `-facing`. But the model is boolean 15-or-nothing with
  strong/weak derived from conductor checks
  (`is_strongly_powered_solid`, `is_neighbor_powering`), so
  the strong-vs-weak question above must be answered before
  wiring, not after.
- **Placement**: `try_place` (`crates/zc-sim/src/interaction.rs:70`)
  orients pistons/command blocks with `facing_from_look`
  (faces the look direction) and logs by clicked face.
  Observer needs the inverted dominant-axis facing; the
  helper exists, the sign flip and a `powered=false` pin do
  not. Direction index order here is 0=Up,1=Down,2=South,
  3=North,4=East,5=West — not dump order; the state layout
  must be defined in our order and never assumed from the
  dump's state ids.
- **Rendering**: full cube, no custom model needed — but
  `tile_for_face` (`crates/zc-meshing/src/tiles.rs:947`) must
  pick front/back/back_on/side/top by facing, and the
  mesher has **no UV rotation**, so the side/top arrow will
  point the wrong way for some facings (same known gap as
  glazed terracotta and lying logs). Bottom face tile
  (top texture reused?) `[verify against Mojang model]`.
- **Piston interaction**: pistons push arbitrary blocks and
  wake neighbours through their own outcome schedules; there
  is no "block was moved" hook, so the moved-observer pulse
  has nowhere to hang today.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/item/tiles | 12 / 1 / 5 | absent | blocker |
| Front-cell update detection | any block update in `pos+facing` | no edit-event channel; behaviour edits don't notify | **identity** |
| Pulse | +2 ticks, on for 2, 15 from back only | no schedule arm, no output arm | **identity** |
| Retrigger blindness | updates during wind-up/on ignored | queue dedups exact triples only; would double-pulse | **identity** |
| Moved-by-piston pulse | pulses 2 ticks after arrival | no moved-block hook | high (flying machines) |
| Placement facing | face toward player, 6-way | helper exists, inverted case missing | medium |
| Recipe | 6 cobble + 2 dust + 1 quartz | quartz item absent | medium |
| Arrow UV orientation | rotates with facing | no mesher UV rotation | cosmetic-medium |
| Strong vs weak output | `[verify]` | boolean model, must pin first | medium |
| Scheduled-pulse persistence | scheduled tick saves | save v1 has no scheduled ticks | shared |

## 4. Dependency-ordered plan

1. **Edit-notification seam (shared, do first)**: route every
   committed edit — player, behaviour outcome, piston move,
   falling landing, command — through one notification that
   knows the changed position, so an observer can test
   "changed cell == my front cell". This is the same
   immediate-update seam sponge/dispenser/note-block/copper
   bulb wait on; observer is its cleanest proving case
   because the watched cell is unambiguous. Decide whether
   notification is synchronous (Minecraft block updates are)
   with only the pulse scheduled, which the 2-tick contract
   requires.
2. **Pending-pulse guard**: has-scheduled-tick query on the
   sim queue (by pos + purpose) or an explicit pending set
   in the composition root; without it the retrigger rule
   cannot be honoured. Pin with a test: front updates at
   t, t+1, t+2, t+3 → exactly one pulse, on at t+2..t+3.
3. **Rows**: 12 states (facing × powered, our direction
   order), item, 5 tiles, props arm (3.0/3.0, pickaxe,
   `ToolTier::Wood` gate, map 11 `[verify]`), guard tests
   (opaque-cube props guard already exists). Conductor
   treatment pinned explicitly, not derived by accident.
4. **Behaviour arm**: on front-cell notification, if not
   powered and no pending pulse, schedule +2; scheduled step
   flips `powered` and schedules the +2 off-flip, waking
   back-side neighbours both edges. `source_powers_direction`
   arm emits only toward `-facing`. Acceptance tests:
   chain of 3 observers (2-tick hop), facing pair clock
   period, wire behind observer powers, dust beside observer
   does not, observer watching wire power change fires,
   observer watching fluid level change fires.
5. **Placement**: inverted `facing_from_look` in `try_place`,
   `powered=false` always; test all six look directions.
6. **Piston-moved pulse**: moved-block hook in piston step
   scheduling the observer pulse on arrival; flying-machine
   acceptance test (observer + sticky piston + slime).
7. **Recipe**: add nether quartz item (source chain —
   nether quartz ore / piglin barter — is its own wave;
   item + recipe can land creative-sourced first, labelled),
   then 6 cobble + 2 dust + 1 quartz.
8. **UV rotation** with the shared mesher wave; until then
   arrow orientation is a labelled cosmetic deviation.

## 5. Owner questions

- Land observer together with the edit-notification seam
  (recommended — an observer blind to behaviour edits is
  fake parity), or rows-first creative-only like copper?
- `--` criteria: recommended after detection + pulse timing
  + retrigger + piston-moved pulse + recipe; UV arrow and
  scheduled-tick persistence as labelled deferrals.
- Strong-vs-weak output and conductor status need one
  verified answer before step 4 wiring `[verify in game /
  decompiled]`, not a guess baked into the boolean model.
