# repeater — deep analysis

## Headline

Absent entirely: no states, item, tiles, or behaviour in tree
(`grep -ri repeater crates/` is empty; only the BLOCK-LIST entry
exists). It is a **directional diode with a programmable delay and a
lock input**, not a slab: dump-verified identical in 26.1 (block 299,
states 7034–7097) and 1.21.11 (block 298) — **64 states**
(`delay` 1–4 × `facing` 4 × `locked` × `powered`), hardness/blast
0/0, instant-break any tool, `filterLight` 0, emission 0, stack 64,
self-drop. Allocation: 64 states / 1 item / 2 tiles (`repeater`,
`repeater_on` verified in both Faithful f32/f64 clones, none bundled;
sides reuse the stone-slab side). An inert 2/16 slab row would fake
parity while passing no signal — but unlike most system blocks, every
seam it needs except locking-by-comparator already exists in some
form, so this is one of the cheapest real redstone wins available.

## Minecraft spec

- **Shape/support:** 2/16-tall plate, full footprint, collision =
  outline. Not waterloggable (Java). Placed only on a sturdy top face
  (opaque blocks, upside-down slabs/stairs, glass, furnaces…); pops
  and drops itself if support is removed/moved, if water/lava flows
  into it, or if a piston tries to push it (push reaction Destroy).
- **Facing:** horizontal only; output ("front") points **away from
  the placer** — signal travels in the direction the player looks.
  Input is the back cell only; sides are ignored except locking.
- **Diode + boost (identity):** when the back cell is powered by any
  means (active source, powered dust, powered repeater/comparator
  facing it, strongly **or weakly** powered opaque block), output
  turns on at full strength **15** regardless of input strength
  (input 1 → output 15). Nothing travels front→back or side→side.
- **Output profile:** front cell only. An opaque block in front is
  **strongly powered** (adjacent dust/components read 15 through it);
  dust/components in front are powered directly. No power up, down,
  back, or sideways.
- **Delay:** `delay` 1–4 redstone ticks = **2/4/6/8 game ticks**
  (0.1–0.4 s), applied to both turn-on and turn-off. Right-click use
  cycles 1→2→3→4→1 (even holding a block; sneak-use must not cycle).
  Fresh placement is delay 1. Consequences that must hold:
  - An on-pulse shorter than the delay is **stretched** to the delay
    length at the output; an off-pulse shorter than the delay is
    swallowed `[verify exact scheduled-tick semantics in DiodeBlock —
    pulse behaviour is the classic off-by-one trap]`.
  - Chained repeaters sum delays; each adds ≥2 game ticks.
  - Changing delay mid-flight does not reschedule a pending tick
    `[verify]`.
- **Locking:** a powered repeater (or comparator) facing into either
  **side** sets `locked=true`: output freezes in its current state,
  input changes are ignored, a bedrock bar appears in the model.
  Side dust/sources/blocks do **not** lock — only a diode output
  aimed at the side. On unlock, normal behaviour resumes and the
  output re-evaluates against current input `[verify whether a tick
  pending at lock time is dropped or fires harmlessly]`.
- **Dust interaction:** dust connects to back and front, not sides.
  Dust behind drives it at any strength >0; dust in front reads 15
  and decays from there; dust beside is neither powered by it nor
  able to drive it.
- **Loot:** self-drop by hand/any tool, support-pop and fluid/piston
  destruction also drop it. Explosion always drops `[verify decay]`.
- **Recipe:** 2 redstone torches + 1 redstone dust + 3 stone → 1,
  shaped, table required. **All ingredients already exist in tree**
  (`zc:redstone_torch`, `zc:redstone`, `zc:stone` items) — recipe is
  landable the day the item lands. Also jungle-temple loot (no
  structures yet).
- **Other data:** wood sound group; map colour, note-block
  instrument, flammability all `[verify — do not clone slab/stone
  values blindly]`; spawn surface false; comparator reading a
  repeater outputs 15/0 `[verify]`.

## Current ZaCraftntion behaviour

- **Nothing:** no registry rows (registry is at 927 states, repeater
  unallocated), no item, no bundled tiles, no behaviour arm.
- **Redstone v1 it would plug into** (`crates/zc-behavior/src/redstone.rs`):
  - `source_powers_direction` is boolean and direction-aware already
    (lever/redstone block all directions — lever wrongly so; lit
    torch all but Down). A powered repeater = "true only toward
    facing" fits this seam exactly; `is_strongly_powered_solid` and
    `is_neighbor_powering` would then give strong-front-block and
    front-component power for free, and `compute_wire_power` gives
    front dust 15.
  - `is_redstone_reactive` / `is_redstone_block` gate who wakes on
    neighbour change; `update_delay` hard-codes
    `REDSTONE_TICK_DELAY = 1` for all redstone — **there is no
    per-state delay**: a repeater needs delay 2/4/6/8 read from its
    own state, which `update_delay(state)` can express (it already
    takes the state) but no current block exercises.
  - The scheduled queue (`zc-sim/src/schedule.rs`) dedups exact
    `(due_tick, priority, pos)` only, so multiple pending ticks for
    one repeater at different due ticks coexist — pulse stretching
    is representable. Priorities are coarse (`PRIORITY_REDSTONE=-5`
    for everything); Minecraft diode tick priority varies with
    context `[verify DiodeBlock priority rules]` — same-tick
    repeater chains/clocks may order differently here.
  - Input reading has a hole: `is_neighbor_powering` accepts source /
    powered wire / **strongly** powered solid, but not a **weakly**
    powered solid (only `is_torch_inhibited` checks weak). A repeater
    behind a weakly powered block must turn on; cloning the lamp
    check would miss it.
  - Wire power is omnidirectional (`compute_wire_power` takes any
    adjacent wire >0, any adjacent source per
    `source_powers_direction`). For the repeater this is mostly safe
    **iff** input is read from the back cell only and output emitted
    front-only — but dust beside/behind must not be lit by it, which
    front-only emission guarantees. Dust connection geometry/visuals
    don't exist anyway (thin box, no connection arms).
- **Placement/use:** `try_place` (`zc-sim/src/interaction.rs`)
  hard-codes orientation for command blocks and pistons via
  `facing_from_look` (dominant axis incl. Up/Down — repeater needs
  horizontal-only, look-direction facing, i.e. output away from
  placer; note the piston placement direction was already found
  inverted vs Minecraft, so pin repeater facing with a test, don't
  copy the piston arm). Right-click use exists only as the lever
  toggle hack before hotbar validation; delay cycling needs the same
  slot plus sneak-bypass (no sneak concept in interaction yet).
  Support gate: only sapling/plant/wheat soil checks exist; no
  sturdy-face predicate, no support pop for props (wire pops via its
  own step; torch/lever float — repeater must not join them).
- **Geometry:** `BlockShape::NonFull` + `non_full_extents`
  (`zc-meshing/src/mesher.rs`) is a single stretched box — the
  lever/torch fake class. Correct model is multi-box: 2/16 base +
  two mini torches (rear torch slides with delay, both swap to
  `repeater_on` texture when powered, bedrock bar when locked),
  rotated by facing. Mesher has no UV/model rotation, so even the
  base plate's arrow would point one way for all facings.

## Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States/item/tiles | 64 / 1 / 2 | none | allocate append-only |
| Diode boost | back any >0 → front 15 | no block | input read back-only |
| Delay | 2/4/6/8 game ticks, both edges | all redstone delay 1 | per-state `update_delay` |
| Pulse stretch/swallow | shorter than delay | queue allows it | tick semantics `[verify]` |
| Locking | side diode freezes output | no comparator; no lock read | side-repeater lock landable now |
| Strong front block | yes | seam exists | front-only source arm |
| Weak-block input | drives repeater | `is_neighbor_powering` misses weak | extend input check |
| Delay cycling | right-click, sneak bypass | lever hack only | use-on-block slot |
| Support pop | sturdy top, pops+drop | no predicate | shared sturdy-face seam |
| Model | base+2 torches, rotates | single stretched box | multi-box + rotation |
| Recipe | torch+dust+stone | ingredients exist | landable with item |

## Plan (dependency order)

1. **Registry descriptor** (`zc-registry`): 64 states keyed
   `zc:repeater` with delay/facing/locked/powered accessors mirroring
   the leaves/log descriptor pattern; props 0/0, opacity 0,
   NonFull, no collision beyond 2/16 plate `[verify collision vs
   outline]`, push Destroy, drop self, spawn_surface false. Item row
   + recipe (ingredients already in tree) + 2 Faithful tiles bundled
   both packs.
2. **Behaviour** (`zc-behavior/src/redstone.rs`): add to
   `is_redstone_reactive`/`is_redstone_block`; `update_delay` returns
   `2*delay` for repeater states; step function: if locked, only
   re-derive `locked` from side diodes; else compare back-cell input
   (source/wire/strong **and weak** solid/diode-front) against
   `powered` and flip on scheduled tick per DiodeBlock semantics
   `[verify pulse rules first, pin with tests: delay 1–4 on/off
   latency, 1-tick pulse into delay-4 stretches, off-pulse
   swallowed, chain sums, input strength 1 → output 15]`.
   `source_powers_direction`: powered repeater true only toward
   facing. Wake neighbourhood on flip (front cell + through-front
   conductor, and side neighbours of repeaters it might lock).
3. **Locking:** derive `locked` from a powered repeater in either
   side cell facing into this block (comparator arm added when
   comparator lands — same predicate, "diode output aimed at side").
   Lock/unlock transitions wake the block; unlock re-evaluates input.
4. **Placement/use** (`zc-sim`): horizontal facing = player look
   direction (output away), delay 1, powered/locked computed at
   placement `[verify no 1-tick flash]`; sturdy-top support gate +
   support pop with drop (shared predicate — wire/torch/lever are
   fellow customers); right-click cycles delay, sneak bypasses.
5. **Model** (`zc-meshing`): interim 2/16 plate with correct
   on/off top tile is honest-but-ugly; full parity waits on the
   multi-box model system (base + sliding rear torch + lock bar,
   facing rotation) shared with comparator/lever/candle.
6. **Tests:** the pin list in step 2 plus diode negatives (front/
   side power never drives it, side dust doesn't lock, output never
   leaks sideways/back), lock freeze/unlock, support pop drop,
   recipe resolution.

## Architecture blockers / owner questions

- **Tick priority:** single `PRIORITY_REDSTONE` vs Minecraft's
  context-dependent diode priorities — clocks and same-tick chains
  are the observable difference. Accept v1 ordering or add diode
  priority tiers now? `[verify exact Java rules before deciding]`
- **Use-on-block seam:** delay cycling via another hard-coded arm in
  `try_place` (lever precedent) vs waiting for the general
  use-on-block seam (door/sign/candle/daylight all queueing).
- **Model:** land behaviour with interim plate, or hold the whole
  block for multi-box models? (Registration-first decision
  2026-12-26 suggests land it; the plate at least reads on/off.)
- `--` held until delay/pulse/lock pins + support pop + model land;
  comparator-side locking can be a named deferral since comparator
  itself is absent.
