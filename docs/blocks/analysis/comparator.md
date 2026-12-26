# comparator — deep analysis

## Headline

Absent entirely: no states, item, tiles, or behaviour in tree
(`grep -ri comparator crates/` is empty; only the BLOCK-LIST entry
exists). It is an **analog signal processor and container meter**, not
a slab and not a repeater clone: dump-verified identical in 26.1
(block 473, states 11263–11278) and 1.21.11 (block 471) — **16
states** (`facing` 4 × `mode` compare/subtract × `powered`),
hardness/blast 0/0, instant-break any tool, `filterLight` 0, emission
0, stack 64, self-drop (item 722). Allocation: 16 states / 1 item /
2 tiles (`comparator`, `comparator_on` verified in both Faithful
f32/f64 clones, none bundled; sides reuse the stone-slab side). The
trap: `powered` is only a boolean "output > 0" — the actual output
**strength 0–15 lives in a block entity** in Java
(`ComparatorBlockEntity.outputSignal`), so the 16 states alone cannot
represent the block. An inert 2/16 plate, or a boolean diode cloned
from the repeater plan, would fake parity while passing no analog
signal and reading no container — the two things the block exists for.

## Minecraft spec

- **Shape/support:** 2/16-tall plate, full footprint, collision =
  outline. Not waterloggable (Java). Placed only on a sturdy top face
  (opaque blocks, upside-down slabs/stairs, glass, furnaces…); pops
  and drops itself if support is removed/moved, if water/lava flows
  into it, or if a piston tries to push it (push reaction Destroy).
- **Facing:** horizontal only; the arrow/front points **away from the
  placer** — output leaves the front. Rear cell is the main input,
  left/right cells are side inputs, front is output only.
- **No boost (anti-repeater identity):** output strength equals the
  computed value, never refreshed to 15. Rear 5 with no side input →
  output 5. Chaining comparators preserves strength; chaining dust
  decays it.
- **Compare mode (default, front torch down/unlit):**
  `output = rear if rear >= max(left, right) else 0`. Equal side
  input still passes the rear signal unchanged.
- **Subtract mode (front torch up/lit):**
  `output = max(rear - max(left, right), 0)`. Rear 12, side 5 → 7.
  Basis of comparator clocks and hopper-clock/item-sorter thresholds.
- **Mode toggle:** right-click use flips compare ⇄ subtract (even
  holding a block; sneak-use must not toggle). Fresh placement is
  compare mode.
- **Delay:** fixed **1 redstone tick = 2 game ticks** (0.1 s) for any
  output change, from rear or side input, including strength-only
  changes (rear 5→9 takes 2 ticks to appear at the front). Not
  adjustable. Comparators generally do not respond to 1-game-tick
  pulses `[verify exact DiodeBlock/ComparatorBlock scheduled-tick
  semantics — same off-by-one trap family as the repeater]`.
- **Side-input sources are restricted:** side inputs are accepted
  only from redstone dust, block of redstone, repeaters, other
  comparators, and observers in specific scenarios `[verify observer
  case]`. A lever/torch/strongly-or-weakly powered solid block beside
  it does **not** count as a side input — unlike the rear, which
  accepts power by any means (source, dust, diode front, powered
  opaque block). This asymmetry is the classic clone trap: reusing a
  generic "neighbour power" read for all three inputs is wrong.
- **Output profile:** front cell only, at the stored strength. An
  opaque block in front is **strongly powered** (adjacent dust reads
  the comparator's strength through it, not 15); dust/components in
  front receive the strength directly. No power up/down/back/side.
  A powered comparator facing a repeater/comparator side locks the
  repeater (shared diode-lock predicate, see repeater.md).
- **Container/state reading (identity #2):** with a readable block
  directly behind it, rear input = that block's analog output
  instead of redstone power:
  - Containers (chest incl. double chest as one 54-slot unit,
    trapped chest, barrel, hopper, dropper, dispenser, furnace /
    blast furnace / smoker, brewing stand, shulker box, chest
    minecart/hopper minecart, chiseled bookshelf…):
    `0` if empty, else `floor(1 + 14 × fullness)` where fullness =
    mean over slots of `count / max_stack_size` (a 16-stack item
    counts 4× a 64-stack item per item; unstackable = full slot).
    One item in a chest → 1; completely full → 15. The 22-vs-23-item
    hopper boundary (strength 1 vs 2) is the item-sorter foundation —
    rounding must be exact, no float drift.
  - **Reads through one opaque block:** comparator → opaque block →
    container still reads the container (the intermediate block must
    be a full opaque cube `[verify exact predicate]`). Two blocks of
    separation reads nothing.
  - Non-container analog outputs: cake (slices remaining → 14,12,…),
    cauldron (level 0–3), composter (level 0–8), beehive/bee nest
    (honey level 0–5), jukebox (disc identity 1–15), lectern (page
    fraction), respawn anchor (charges 0–4), end portal frame (eye
    → 15), daylight detector / sculk sensor / target are themselves
    analog sources read via dust or directly `[verify direct-read
    list per block]`, item frame attached to the block behind
    (rotation 1–8) `[verify]`.
  - Container contents changing must wake the comparator even though
    no block changed — Java does this via container `setChanged`
    neighbour updates; there is no polling.
- **Loot:** self-drop by hand/any tool; support-pop, fluid and piston
  destruction also drop it. Explosion always drops `[verify decay]`.
- **Recipe:** 3 redstone torches + 1 nether quartz + 3 stone → 1,
  shaped, table required. **All ingredients already exist in tree**
  (`zc:redstone_torch`, `zc:quartz` item landed with nether quartz
  ore, `zc:stone`) — recipe is landable the day the item lands.
- **Other data:** wood sound group; map colour, note-block
  instrument, flammability `[verify — do not clone slab/stone values
  blindly]`; spawn surface false.

## Current ZaCraftntion behaviour

- **Nothing:** no registry rows (registry at 927 states, comparator
  unallocated), no item, no bundled tiles, no behaviour arm.
- **The analog seam does not exist** (`crates/zc-behavior/src/redstone.rs`):
  `source_powers_direction` is boolean — lever/redstone block/torch
  emit "15 or nothing". Wire power is genuinely analog
  (`redstone_wire_power` 0–15, `compute_wire_power` decays by 1), so
  dust already carries strengths, but no *source* can emit 1–14:
  `compute_wire_power` returns `MAX_REDSTONE_POWER` for any adjacent
  source or strongly powered solid. A comparator outputting 7 into
  dust, or strongly powering a front block at 7, is inexpressible.
  Same blocker as target, daylight detector, sculk sensor
  (see daylight_detector.md) — comparator is its hardest customer
  because it is also an analog *consumer* on three sides.
- **No output-strength storage:** there is no block-entity store at
  all (barrel state 872 is an inert cube; chest/hopper/furnace/
  dropper/dispenser absent). Encoding strength in states instead
  would need 16 facings/modes × 16 strengths = 256 states and still
  diverge from Java save semantics — but it is a real design option
  in an append-only registry with no BE store; see owner questions.
- **Input reading holes:** `is_neighbor_powering` is boolean and
  accepts source / powered wire / strongly powered solid; it misses
  weakly powered solids (rear input needs them) and cannot return a
  strength. Side inputs need the restricted source list (dust /
  redstone block / diode front only) — no current helper expresses
  "strength from this neighbour, diode-restricted".
- **Delay:** `update_delay` hard-codes `REDSTONE_TICK_DELAY = 1` for
  all redstone; comparator needs 2. `update_delay(state)` already
  takes the state, so per-block delay is expressible (repeater needs
  2/4/6/8 the same way). Scheduled queue dedups exact
  `(due_tick, priority, pos)`, so strength-change re-scheduling
  coexists; single `PRIORITY_REDSTONE = -5` vs Java's context-
  dependent diode priorities is the shared ordering caveat.
- **Wake-ups:** `is_redstone_reactive` gates who wakes on neighbour
  change; a comparator must wake on rear/side changes *and* on
  container-content changes behind it (or behind the block behind
  it) — the latter has no producer until containers exist and emit
  change notifications. Schedule-only neighbour updates (delay ≥1)
  vs Java same-tick comparator checks is the 1-tick-pulse caveat.
- **Placement/use:** `try_place` (`zc-sim/src/interaction.rs`)
  hard-codes orientation for command blocks/pistons via
  `facing_from_look` (dominant axis incl. Up/Down — comparator needs
  horizontal-only, output away from placer; piston placement was
  already found inverted vs Minecraft, so pin facing with a test,
  don't copy the piston arm). Right-click use exists only as the
  lever toggle hack; mode toggle needs the same slot plus
  sneak-bypass (no sneak concept in interaction yet). No sturdy-face
  predicate or support pop for props (wire pops via its own step;
  torch/lever float — comparator must not join them).
- **Geometry:** `BlockShape::NonFull` single stretched box is the
  lever/torch fake class. Correct model is multi-box: 2/16 base +
  two rear mini-torches (swap to `comparator_on` when powered) +
  front torch whose height/lit state shows mode, rotated by facing.
  Mesher has no model/UV rotation, so even the base arrow would
  point one way for all facings — for a comparator the arrow *is*
  the UI, so a wrong-facing arrow is a functional defect, not polish.

## Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States/item/tiles | 16 / 1 / 2 | none | allocate append-only |
| Output strength storage | block entity 0–15 | no BE store | BE-lite or 256-state encoding (owner call) |
| Analog emission | front-only, exact strength, strong front block at strength | boolean 15-or-nothing sources | analog source seam (shared target/daylight/sculk) |
| Compare/subtract | rear vs max(side), formulas above | no block | three-input strength read |
| Side-input restriction | dust/redstone block/diode/observer only | generic boolean neighbour check | restricted-source predicate |
| Rear input | any power incl. weak solid, or analog read | boolean, misses weak | strength-returning rear read |
| Container reading | fullness formula, through 1 opaque block | no containers (barrel inert) | container BE + analog-output trait + change wake-up |
| Delay | fixed 2 game ticks, strength changes too | all redstone delay 1 | per-state `update_delay` = 2 |
| Mode toggle | right-click, sneak bypass | lever hack only | use-on-block slot |
| Repeater locking | powered comparator on side locks | repeater absent too | shared diode-lock predicate |
| Support pop | sturdy top, pops+drop | no predicate | shared sturdy-face seam |
| Model | base+3 torches, mode/power visible, rotates | single stretched box, no rotation | multi-box + rotation |
| Recipe | 3 torch+quartz+3 stone | ingredients exist | landable with item |

## Plan (dependency order)

1. **Analog source seam first** (`zc-behavior/src/redstone.rs`):
   generalise `source_powers_direction` to a strength-returning
   `source_strength_in_direction(state, dir) -> u8` (lever/block/
   torch = 15, preserving current behaviour); `compute_wire_power`
   and strong/weak solid checks consume strengths instead of
   saturating to 15. Pin existing redstone tests unchanged. This is
   the shared unlock for target/daylight/sculk — do it once, here or
   in whichever of those lands first.
2. **Strength storage decision** (owner, below): BE-lite entry
   `{ output: u8 }` keyed by pos (first real BE customer — save
   format, piston-move, break cleanup all come with it) vs
   256-state encoding (no BE, but state-space bloat and every
   strength change is a block edit/remesh). Do not allocate states
   before this is decided; it is append-only and one-way.
3. **Registry descriptor** (`zc-registry`): 16 states (or 256 per
   step 2) keyed `zc:comparator` with facing/mode/powered accessors
   mirroring the leaves/log descriptor pattern; props 0/0, opacity
   0, NonFull 2/16, push Destroy, drop self, spawn_surface false.
   Item row + recipe (ingredients in tree) + 2 Faithful tiles both
   packs.
4. **Behaviour** (`zc-behavior`): reactive + `update_delay` = 2;
   step reads rear strength (any-power read, weak solid included;
   analog-read override when a readable block sits behind, incl.
   through-one-opaque-block), side strengths via restricted-source
   predicate, applies compare/subtract formula, stores output,
   flips `powered` = output > 0, wakes front neighbourhood +
   through-front conductor + side repeaters it may lock. Pin tests:
   compare pass/block at equality, subtract arithmetic incl. clamp
   0, no-boost (rear 5 → front dust 5, decaying from 5), side lever
   ignored, rear weak-solid accepted, 2-tick latency on on/off/
   strength-change, front block strongly powered at strength.
5. **Analog-output trait for readable blocks:** `analog_output(world,
   pos) -> Option<u8>` implemented per block as they land (cake,
   cauldron, composter, beehive, lectern, respawn anchor, end portal
   frame are state-only and cheap; containers wait on the container
   BE + fullness formula with exact integer arithmetic + content-
   change wake-up of comparators behind/through-block). Until then
   rear reading is redstone-only — name it a deferral, don't fake
   container reads.
6. **Placement/use** (`zc-sim`): horizontal facing = look direction
   (output away), compare mode, output computed at placement
   `[verify no 1-tick flash]`; sturdy-top gate + support pop with
   drop; right-click toggles mode, sneak bypasses; toggle wakes the
   block (output may change).
7. **Model** (`zc-meshing`): interim 2/16 plate with correct on/off
   top tile is honest-but-ugly and the arrow won't rotate — full
   parity waits on multi-box models + facing rotation shared with
   repeater/lever/candle. Mode torch visibility is part of parity.
8. **Tests:** step-4 pins plus negatives (front/side power never
   drives rear logic, output never leaks sideways/back/up/down,
   dust beside unpowered by it), support pop drop, recipe
   resolution, repeater-lock once repeater lands.

## Architecture blockers / owner questions

- **Strength storage:** BE-lite now (comparator as first customer,
  pulls save-format/piston/break-cleanup decisions forward) or
  256-state encoding (self-contained, but 16× states and strength
  changes remesh)? Registration-first (2026-12-26) argues land the
  row; the storage choice is still one-way and needs Marwan's call.
- **Analog seam queue priority:** comparator vs target vs daylight
  detector vs sculk sensor — whoever lands first should build the
  strength-returning source seam for all four.
- **Container reading timing:** land comparator redstone-only with
  container reading as named deferral, or hold it until chest/hopper
  BE exists so its identity feature works on day one?
- **Use-on-block seam:** mode toggle via another hard-coded arm
  (lever precedent) vs waiting for the general seam (door/sign/
  candle/daylight/repeater-delay all queueing).
- **Model:** interim plate with non-rotating arrow, or hold for
  multi-box + rotation? The arrow direction is functional UI.
- `--` held until analog emission + compare/subtract pins + delay +
  support pop + model land; container reading can be a named
  deferral only if Marwan accepts redstone-only parity criteria.
