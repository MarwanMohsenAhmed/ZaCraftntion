# Tripwire — deep analysis

Block: `minecraft:tripwire`, the block form of the string item.
**Absent entirely** from ZaCraftntion: no states, no tile, no
circuit, and `zc:string` exists only as a non-placeable
`material(...)` item (`crates/zc-items/src/lib.rs`). This is the
sensor half of the pair analysed in `tripwire_hook.md`; neither
half means anything alone. Two corrections to that file, found
while writing this one: the Faithful `tripwire.png` is **not**
an animated strip (single frame in both packs, see §2), and
`powered` is a **per-segment** state, not a whole-circuit one —
only the segments an entity actually intersects become
`powered=true`; the hooks are what both turn on.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki cross-checked)

Identical row in both dumps (26.1 block 402, states 9599–9726;
1.21.11 block 401, states 9398–9525):

- **128 states**: seven booleans — `attached`, `disarmed`,
  `east`, `north`, `powered`, `south`, `west`. Default is all
  false. No `waterlogged` in Java (Bedrock clone trap), no
  facing. Two combinations are unobtainable in survival and
  exist for command/save parity: `disarmed=true` with
  `powered=false`, and `attached=true` with no opposite
  connection pair. Allocate all 128 anyway — state ids are
  append-only and the connection bits are neighbour-derived,
  exactly like redstone wire power and leaves distance.
- Hardness 0.0, blast resistance 0.0, instant-break with any
  tool or hand, no harvest gate, stack 64, `filterLight` 0,
  emission 0, no collision (`boundingBox: empty`), transparent,
  map colour 0 NONE, note-block instrument default (harp),
  not flammable, does not catch fire from lava. Sound type is
  **stone** (a known Mojang quirk, MC-269884 — do not "fix" it
  to wool/cobweb), plus dedicated circuit sounds:
  `block.tripwire.attach` (0.4 vol, 0.7 pitch),
  `click_on` (0.4/0.6), `click_off` (0.4/0.5),
  `detach` (0.4, pitch 12/11–4/3). Block tag:
  `wall_post_override` (walls do not connect a post into it).
- **Item identity**: there is no tripwire item. The string item
  (dump item 949 in 26.1) places this block and is what it
  drops. String is also a crafting ingredient (bow, fishing
  rod, lead, loom, candle, bundle, scaffolding, white wool,
  crossbow) and a mob/barter/fishing/cat-gift drop — those
  sources are out of scope here, but they are why the item
  already exists in tree as a material.
- **Placement**: use string pointing at any surface facing the
  target cell. There is **no support requirement** — tripwire
  floats in air, on walls' sides, under ceilings; removing the
  block below does not pop it (the pre-1.9 ground/air
  `suspended` distinction is gone). This is the opposite of the
  hook, which needs a sturdy side face. Placement immediately
  derives the four connection booleans from horizontal
  neighbours (tripwire or tripwire hooks) and re-evaluates
  `attached` for the whole line [verify whether a hook only
  counts as a connection when it faces the segment].
- **The circuit**: a straight horizontal line of **1–40**
  tripwire blocks between two hooks that face inward along the
  line, all at the same Y. When valid, every segment and both
  hooks get `attached=true` and the hooks visually extend.
  Lines may run parallel, stacked, and **intersecting** — a
  segment at a crossing belongs to both circuits and can
  activate each [verify `attached` when only one of the two
  crossing circuits is valid]. A 41st segment, a gap, a bend,
  a Y step, or a hook facing away breaks validity; the string
  itself stays placed and keeps its connection bits.
- **Hitbox (the trap in the row)**: no collision ever, but the
  targeting/entity-sensor box depends on `attached`:
  attached = 3/32 (0.09375) tall with its bottom raised 1/16
  above the cell floor (y ∈ [0.0625, 0.15625]); unattached =
  0.5 tall from the floor (y ∈ [0, 0.5]). Horizontal extents
  full-cell [verify Mojang shape]. So completing a circuit
  *shrinks* the sensor — an entity standing in the cell above
  the string, or a dropped item resting on the block below at
  the wrong height, can stop intersecting. Any single-box
  `NonFull` clone gets one of the two regimes wrong.
- **Activation**: an entity intersecting a segment's hitbox
  sets that segment `powered=true`. Almost everything counts —
  players, mobs, dropped items, minecarts, boats, arrows,
  fishing bobbers, even vexes that ignore block collision.
  Java exclusions: spectator players, area effect clouds,
  thrown eyes of ender, the ender dragon, markers, and items
  clipped inside solid blocks. Touching a **hook** does not
  activate anything. `powered` tripwire emits **no redstone
  power itself** despite the name; only the hooks output
  (strongly into their attachment block, weakly to adjacent
  components/dust at 15 — see `tripwire_hook.md`). An observer
  facing a segment pulses on its activate/deactivate edges
  even with no hooks attached, which makes bare string an
  entity detector in its own right.
- **Update algorithm (exact, and asymmetric)**: when a segment
  activates, it updates its immediate neighbours, then searches
  **south and west only** (never east/north) for a hook fewer
  than 41 blocks away, facing it, joined by continuous
  tripwire; a found hook re-validates its whole circuit and
  turns on button-style. The segment schedules a recheck tick
  **10 game ticks** later; if still intersected it stays on
  and reschedules +10, otherwise it deactivates and sends the
  same neighbour + south/west updates. Consequences: switch-off
  is quantised to 10-tick boundaries from first contact (an
  entity leaving at tick 25 keeps the signal until tick 30),
  and the south/west-only search is observable in update
  order with crossing circuits. Reproducing "powered while
  touched, checked every tick" is *close* but not parity.
- **Breaking / disarming**: breaking a segment by hand or any
  tool drops 1 string and, if it was part of a valid circuit,
  pulses both hooks for **5 redstone ticks (10 game ticks,
  0.5 s)**. Breaking with **shears** drops the string with
  **no pulse** — internally the segment is set
  `disarmed=true` (with `powered=true`, hence the unobtainable
  combination above) before removal so the hooks know not to
  fire; `disarmed` is a transient removal flag, not a
  persistent placed mode. Either way the hooks' `attached`
  flips to false, which an observer can detect — the
  disarm-alarm trick. Breaking a hook or its attachment block
  sends **no** pulse. Water flowing into the cell removes the
  segment and drops string (and counts as a break for the
  pulse [verify]); a piston pushing it or moving a block into
  its cell destroys it with string drop (push reaction
  destroy); lava flowing in destroys it with **no** drop.
  Blast resistance 0 means any explosion destroys it
  [verify explosion drop decay — our explosion drops nothing
  at all today].
- **Generation**: five segments + four hooks wired to
  dispensers in every jungle pyramid; several more in trial
  chambers. No other natural source. Tripwire does not
  prevent mob spawning and does not block ender-pearl
  teleport into its cell from being prevented — it is used
  to *stop* pearling through a space [verify exact pearl
  interaction before implementing].

## 2. Current ZaCraftntion behaviour

- `grep -ri tripwire crates/` is empty. `zc:string` is
  `material("zc:string")` — `ItemKind::Material`, explicitly
  "no placement". Converting it to `block_item("zc:string",
  <default tripwire state>)` is the whole item-side change,
  but it must wait for the state allocation, and every recipe
  already consuming string must keep resolving (item id is
  append-only; kind change is safe, renumbering is not).
- **No entity-contact seam** (the identity blocker, shared
  with pressure plates / big dripleaf / sculk shrieker /
  campfire): `zc-behavior` cannot see entities at all.
  `BehaviorOutcome` carries edits/schedule/triggers/falling
  spawns/drops — no entity query, no contact channel.
  `zc-entities` has AABBs (`Entity::aabb()`, item drops,
  falling blocks) and the player AABB lives in `zc-sim`, but
  nothing composes them into a per-cell intersection query the
  behaviour layer can call. Tripwire is the hardest customer:
  up to 40 sensor cells per circuit, per-segment `powered`,
  10-tick recheck quantisation, and an exclusion list
  (spectator/cloud/eye/dragon/marker/clipped-item) that needs
  entity *kind* visibility, not just boxes.
- **No circuit solver / immediate updates**:
  `BehaviorEngine::neighbor_changed` is schedule-only
  (delay ≥ 1). Java derives connection bits and `attached`
  the same tick as the edit, and the activation search runs
  south/west immediately. A delay-1 version visibly lags
  attach/detach, can miss a one-tick entity contact entirely,
  and gets the break-pulse ordering wrong (pulse must be
  emitted *as* the segment is removed, keyed on whether
  shears were used — information the current break path does
  not carry into behaviour).
- **No shears, no use-on-block / break-with-tool context**:
  `ToolTag::Shears` exists in the registry with no item behind
  it. `try_break`/`try_place` in `zc-sim` know the held item
  only as a selected block; survival mining knows the tool in
  `zc-items`, but "broken with shears" never reaches
  `zc-behavior`, so disarm-vs-pulse is unrepresentable today.
- **Geometry**: meshing offers one `NonFull` box per state
  with the tile stretched over it, extents duplicated in
  `zc-meshing::non_full_extents` and `zc-physics::non_full_shape`
  (fallback centred 8/16 cube for unknown ids). Tripwire
  needs connection geometry: a thin line toward each true
  connection bit (16 connection combinations × attached
  height change), cutout alpha, no collision, and a targeting
  box that switches with `attached`. The Faithful tile is
  verified in both clones — f32 `tripwire.png` 32×32 single
  frame (`.mcmeta` is only `alpha_cutoff_bias: 0.1`, **not**
  animation; correcting `tripwire_hook.md`), f64 64×64 — and
  it is sparse (92/1024 non-zero-alpha pixels in f32), so a
  stretched-box render would be a grey slab, the exact fake
  class already rejected for lever/candle. Not yet bundled
  into either pack.
- **Power host**: the segment itself must emit nothing, which
  is free — but the hooks it signals need the
  attachment-keyed strong/weak profile;
  `source_powers_direction` in `zc-behavior/src/redstone.rs`
  is still all-directions boolean for lever/redstone block
  (the recorded lever defect). Landing tripwire without that
  fix makes traps relay through every neighbouring solid.
- **Push/fluid/explosion channels exist but drop nothing**:
  piston `PushReaction::Destroy` classification is data-driven
  and ready, but popped blocks vanish with no drop (comment
  in `piston.rs`: "popped to air (no drops)"); fluid spread
  only enters air cells, so water never washes tripwire away;
  TNT explosion destroys blast < 100 with no loot channel.
  `BehaviorOutcome::drops` exists (sapling pop uses it) — the
  channel is there, the producers are not wired for this
  class. `props.replaceable` must be **false** for tripwire
  (placing a block into its cell is refused in Java; fluids
  and pistons are the removal routes, not replacement)
  [verify against `#replaceable` tag membership].
- Allocation estimate, landed as the pair it must be:
  tripwire 128 states / 0 new items (string converts) /
  1 tile, plus hook 16 states / 1 item / 1 tile. Registry is
  append-only (927 states at time of writing, moving under
  concurrent waves — allocate at landing, not from this file).
  Encode connection bits + attached/disarmed/powered so all
  seven booleans are derivable from the id arithmetically;
  the circuit solver and mesher will read them constantly.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States | 128 (7 booleans, 2 combos unobtainable) | absent; string item non-placeable | H |
| Entity contact | per-segment `powered`, kind exclusions | behaviour cannot see entities | H |
| Circuit solver | attach/connection same tick, ≤40, facing pair | none; neighbour updates schedule-only | H |
| Recheck timing | 10-tick quantised switch-off, S/W search | no producer at all | M |
| Hitbox | attached 3/32 raised vs unattached 0.5 | one stretched `NonFull` box, duplicated extents | H |
| Disarm vs pulse | shears silent, hand break 10-tick pulse | no shears item, break tool invisible to behaviour | H |
| Hook output | strong into attachment only | source query all-directions boolean | H |
| Placement | any surface, floats, no support pop | no row; `try_place` has no string case | M |
| Removal drops | water/piston drop string, lava none | piston pop/fluid/explosion drop nothing | M |
| Observer edge | pulses on segment toggle, hooks or not | no observer | M |
| Geometry | 16 connection combos, thin cutout line | grey slab would fake it | M |
| Sound/map/instrument | stone + 4 circuit sounds / NONE / harp | unset / field absent for instrument | L |
| Generation | jungle pyramid + trial chamber traps | no structures/dispenser | L |

## 4. Plan (dependency order)

1. **Allocate the pair together** (never string alone — an
   inert line fakes parity, and never hook alone either):
   128 tripwire + 16 hook states, arithmetic id encoding,
   `zc:string` converted to `block_item` on the default
   state, hook item + recipe (ingot+stick+planks → 2),
   Faithful tiles bundled both packs (no crop needed —
   single frame). Props: 0/0, opacity 0, emission 0,
   `has_collision=false`, push destroy, replaceable false,
   spawn_surface false, map 0, sound Stone, drop
   `zc:string`.
2. **Connection + attached derivation on the immediate
   neighbour-update seam**: on any tripwire/hook edit,
   recompute connection bits for the edited cell and its
   horizontal neighbours, then validate lines both axes
   (≤40 segments, inward-facing hooks, same Y) and set
   `attached` on segments + hooks same tick. Pin tests:
   40 attaches / 41 does not, gap/bend/Y-step/hook-facing-away
   detach, crossing lines attach independently.
3. **Entity-contact seam**: composition-root query exposing
   entity AABBs + kind flags (player/mob/item/projectile/
   excluded) to behaviour; on entity move (or per tick over
   powered/attached segments) set per-segment `powered`,
   run the south/west hook search, schedule the 10-tick
   recheck. Parameterise for pressure plates/dripleaf/
   shrieker reuse. Pin the quantisation: contact ticks
   0–25 ⇒ hooks on until tick 30.
4. **Attachment-keyed hook power** (shared lever fix):
   strong only toward attachment, weak to adjacent
   components; pin that side solids do not relay but the
   attachment wall does, dust below the hook reads 15.
5. **Break context + shears**: shears item, held-tool carried
   into the break outcome; shears break ⇒ `disarmed`
   transient, no pulse, string drop; other break of attached
   segment ⇒ 10-tick hook pulse then detach; hook/attachment
   break ⇒ no pulse. Water wash and piston pop route through
   `BehaviorOutcome::drops` with the same pulse rule; lava
   no drop.
6. **Geometry**: connection-line model (centre + arm per true
   bit) with cropped UVs on the cutout pass, attached height
   drop, targeting/sensor box switching on `attached` from
   one shared extents source (kill the meshing/physics
   duplication for this family). Visual verdict on Vega
   before `--`.
7. **Observer + generation last**: observer edge consumer,
   jungle-pyramid/trial-chamber wiring once structures and
   dispenser exist; creative/crafting-fed until then, labelled.

`--` recommended held until attach/power/disarm work
end-to-end with the 10-tick quantisation and both hitbox
regimes pinned; rows + recipe alone are registration, not
parity.

## 5. Owner questions

- Land the pair inert now (registration-first, per
  2026-12-26 decision) or hold until the entity-contact seam
  and immediate-update seam exist? Tripwire inert is more
  visibly fake than most cubes — a string line that detects
  nothing.
- Entity-contact seam priority: tripwire (hardest, 40-cell
  line) vs pressure plate (cheapest proving case) first?
- Full 128-state allocation now (recommended, append-only
  safe) — confirm no reduced-set migration is wanted.
