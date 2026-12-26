# redstone_wire — deep analysis

## Headline

Present and functional as a **power-only** wire, but it is not yet
Minecraft redstone wire. Dump-verified 26.1 (block 202, states
4011–5306): **1,296 states** = `power` 0–15 × four horizontal
connections (`north/east/south/west` ∈ `up|side|none`, 3⁴=81),
hardness/blast 0.0/0.0, `filterLight` 0, emission 0, transparent,
empty collision box, stack 64, drops item 718 (`redstone` dust).
ZaCraftntion allocates only **16 states** (ids 36–51,
`zc:redstone_wire_0..15`, `crates/zc-registry/src/builtin.rs:2178`)
— the connection half of the state (81×) does not exist, so wire
shape, pointing, dot/cross form, and up-the-side runs are all
inexpressible. Worse for feel: signal propagation is **scheduled
1 tick per cell** (`REDSTONE_TICK_DELAY = 1`,
`crates/zc-behavior/src/lib.rs:70`), so a 15-long line takes 15
ticks to light and 15 to die; Java recomputes wire power
**instantly within the same tick** via neighbour updates. This is
very likely a large part of "الريدستون مش شغال كويس" (owner,
2026-12-25): circuits that are instant in Minecraft visibly crawl
here, and diagonal (one-block-up/down) runs — the standard way to
climb — do not conduct at all.

## Minecraft spec

- **States:** `power` 0–15; per horizontal direction a connection
  `none` (no visual/power link), `side` (flat link to same-level
  neighbour), `up` (link climbing the side of the block toward wire
  one level higher). Connection states are *derived* from
  neighbours on every neighbour change, not player-chosen — except
  the dot/cross toggle below. Default state 5171.
- **Power computation (identity):** wire power = max over inputs,
  where adjacent wire contributes its power − 1, and power sources /
  strongly powered conductors contribute their strength (15 for
  lever/torch/block). Signal therefore travels at most 15 wire
  cells from a strength-15 source, decaying 1 per cell. Recompute
  is **immediate** (same tick, recursive neighbour updates with
  update-order quirks), not scheduled: a whole network settles in
  the tick the source changes. Repeaters/comparators are the
  components that add delay; wire adds none.
- **Diagonal conduction:** wire connects to wire one block higher
  or lower diagonally, **unless a conductive (opaque) block sits
  above the lower wire**, which cuts the link. This is how dust
  climbs stairs/slopes. The `up` connection value renders the dust
  climbing the block face. A transparent block (glass, slab) above
  the lower wire does not cut it, and wire on a transparent support
  can still be powered from below-diagonal `[verify exact cut
  rules per support type]`.
- **Connection/pointing rules:** wire points toward adjacent wire,
  power components, and transmission-component connection points
  (repeater/comparator in/out, etc.). It does **not** auto-point at
  mechanism components in Java (exceptions: piston back/sides) —
  a lamp/door beside a straight line is powered only if the line's
  geometry already points into it. One neighbour → straight line
  pointing both ways; two+ → corner/T/cross as needed; zero
  neighbours → **cross** (plus shape, powers all four sides),
  right-click toggles cross ↔ **dot** (powers no side, only the
  block below). Toggling is a use-on-block action, sneak-bypassed.
- **Weak powering:** powered wire weakly powers (a) the conductive
  block **below** it and (b) conductive blocks it **points into**,
  at its own strength. Weakly powered blocks activate adjacent
  mechanisms/repeaters/comparators but cannot power other wire.
  Wire never strongly powers anything and does not power the block
  above it. Non-conductive blocks (glass, glowstone, slabs…) cannot
  be powered at all. Comparator reading wire outputs its power
  (analog), and wire is a valid comparator input/side input.
- **Support:** dust places on conductive blocks **and** glowstone,
  glass, upside-down slabs, upside-down stairs, hoppers `[verify
  full sturdy-top-face list]`. Losing support pops it and drops
  1 dust. It is washed away by flowing water (drops), destroyed by
  pistons (drops), push reaction Destroy. Not waterloggable.
- **Shape:** no collision; outline/selection is a flat 1/16-ish
  plate following the connection shape (dot, line, corner, cross,
  plus up-face strips for `up` links). Entities walk through.
- **Rendering:** greyscale dust textures (`redstone_dust_dot`,
  `redstone_dust_line0/line1`, overlay) tinted by power — dark
  maroon at 0 ramping to bright red at 15; powered wire also emits
  red particles. The model is assembled from connection pieces,
  not a box.
- **Loot/item:** breaking by hand/any tool drops 1 `redstone`
  dust; explosion drops it `[verify decay]`. The item is also a
  crafting/brewing ingredient; 9 dust ⇄ redstone block.
- **Other data:** map colour none/transparent `[verify]`, sound
  group none/stone-ish `[verify]`, flammability 0 (lava ignites
  adjacent? `[verify]`), instrument `[verify]`, spawn surface no.

## Current ZaCraftntion behaviour

- **Registry:** 16 power states 36–51 via `prop()` (opacity 0,
  Cutout, `NonFull`, no collision, hardness 0) — row basics right.
  Props arm (`builtin.rs:4585`): push Destroy, replaceable,
  spawn_surface false, drop `zc:redstone`. Blast 0 via DEFAULT.
  Left at defaults, probably wrong: `sound = Stone`,
  `map_color = 0`, friction 0.6 (irrelevant, no collision).
- **Power engine** (`crates/zc-behavior/src/redstone.rs`):
  `compute_wire_power` takes max over the **6 cardinal neighbours**:
  source (`source_powers_direction`) or strongly powered solid →
  15; adjacent wire → power−1. Decay arithmetic and the 15-cell
  reach are correct, and tests pin line decay, T-junction/ring
  fixed points, strong-through-solid, weak-no-chaining
  (`crates/zc-behavior/tests/redstone_tests.rs`). But:
  - **Delay:** every wire step is a scheduled update at
    `REDSTONE_TICK_DELAY = 1`, and each changed cell schedules its
    neighbours — propagation is 1 cell/tick both ways. Java: 0.
  - **No diagonals:** only same-cell cardinal neighbours are read,
    so dust cannot climb/descend a one-block step — the single
    most common wiring pattern after straight lines is broken.
  - **Vertical wire feeds wire:** wire directly above/below counts
    as an adjacent wire input (power−1); in Java stacked dust does
    not power the dust above/below it that way `[verify]`.
  - **Boolean sources:** `source_powers_direction` is 15-or-nothing
    (lever/redstone block all directions — lever itself is wrong,
    see lever analysis — torch all but Down). No analog strength
    input exists (daylight detector, comparator, target, sculk
    sensor all blocked on this seam), and a strongly powered solid
    always injects 15 regardless of the strength that powered it.
  - **Weak power is direction-blind:** `is_weakly_powered_solid`
    fires for *any* adjacent powered wire, including a dot that
    should power nothing sideways and a straight line passing
    beside a block it does not point into. Consumers
    (lamp/TNT/piston/torch-inhibit) read boolean `power > 0`, so
    strength is invisible downstream — fine for lamps, fatal for
    comparators.
- **Support:** `step_wire` pops wire with no full-cube-with-
  collision below — but **drops nothing** (comment admits "no drops
  in v1"), and the support predicate (`is_wire_support`: full cube
  + collision, any layer) both refuses legal supports (glass is
  full cube + collision so passes; upside-down slab/stairs/hopper
  fail) and accepts illegal ones `[verify e.g. leaves]`.
  Placement has **no support gate at all** (`try_place` in
  `crates/zc-sim/src/interaction.rs` special-cases saplings/plants/
  wheat only), so dust can be placed floating and pops a tick
  later, item lost.
- **Rendering:** one bundled tile (`redstone_wire.png`, tile 29,
  both Faithful packs) on a full-footprint 1/16 box
  (`WIRE_EXTENTS`, mesher + physics targeting extents duplicated
  in two crates). No connection geometry (every cell looks like a
  full plate), no dot/line/corner/cross, no up-face strips, **no
  power tint** — power 1 and power 15 differ only by the emissive
  flag above 0 (`mesher.rs:740`). The Faithful source tiles are
  greyscale (`redstone_dust_dot/line0/line1` verified in f32
  clone, not bundled), so tinting is mandatory, not cosmetic:
  untinted they render grey. No particles.
- **Item:** `zc:redstone` exists, places wire_0, 9⇄block recipes
  exist. Ore loot 4–5 exists. No comparator/repeater to read or
  refresh the signal; no use-on-block seam for dot/cross toggle.

## Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States | 1,296 (power × 4 connections) | 16 (power only) | identity |
| Propagation timing | instant, same tick | 1 tick/cell scheduled | identity |
| Diagonal up/down links | yes, cut by conductor above lower wire | absent | identity |
| Dot/cross + right-click toggle | yes | absent (no use seam) | major |
| Pointing rules (mechanisms not auto-pointed) | Java rules | direction-blind weak power | major |
| Weak power targets | below + pointed-into only, at strength | any adjacent, boolean | major |
| Analog input/output strength | sources & comparator read 0–15 | boolean 15-or-nothing | major |
| Support set | conductor + glass/glowstone/top slab/stairs/hopper | full-cube+collision only | minor |
| Support-loss pop | drops 1 dust | drops nothing | minor |
| Placement support gate | refused if unsupported | places, pops next tick, item lost | minor |
| Model | connection pieces + up strips | full-footprint plate box | major (look) |
| Colour | greyscale tile × power tint ramp | single tile, emissive flag only | major (look) |
| Particles | red sparkles when powered | none | cosmetic |
| Sound/map colour | `[verify]` | Stone / 0 defaults | cosmetic |

## Plan (dependency-ordered)

1. **Immediate-update seam (shared, do first):** wire recompute
   must run inside the neighbour-update cascade in the same tick,
   not via the scheduled queue. This is the same seam sponge,
   note block, observer, dispenser and lamp-on-edge need; wire is
   its highest-value customer and the fix for the owner's
   "redstone feels broken". Keep scheduled delay for
   torch/repeater-class components only. Pin: 15-cell line lights
   and dies in the tick the lever flips; ring settles same tick.
2. **Connection derivation without state explosion:** do **not**
   allocate 1,296 states. Connections are a pure function of
   neighbours (+ dot flag); derive them in behaviour for powering
   decisions and in meshing for geometry. The only stored bit
   Minecraft has that is not derivable is dot-vs-cross for an
   isolated wire — allocate **one** extra state (dot, power
   variants 0–15 → +16 states) or a descriptor flag; decide before
   allocating, append-only. Save format must round-trip the dot
   bit (key+props save v2 covers it if keyed).
3. **Diagonal conduction + cut rule** in `compute_wire_power`:
   read the 8 diagonal wire positions (4 up, 4 down), apply the
   conductor-above-lower-wire cut, remove the vertical-wire input.
   Wakeup scheduling must cover diagonal neighbours and the cut
   block position, or edits will leave stale power.
4. **Pointing-aware weak power:** weak-power query takes the
   derived connection set: below always, sides only where pointed.
   Consumers keep boolean reads for now; strength stays available
   on the wire state for the analog seam.
5. **Analog emission seam (shared):** `source_powers_direction`
   bool → strength 0–15 per direction, so daylight detector /
   target / sculk / comparator can feed wire and strongly powered
   solids relay real strength. Wire side is already strength-
   native; this is mostly the source side.
6. **Geometry + tint (multi-box model system):** connection pieces
   (dot/line/corner/T/cross + up strips) with cropped UVs from
   the Faithful `redstone_dust_*` tiles (bundle dot/line0/line1,
   both packs), per-vertex tint from the power ramp (exact RGB
   table `[verify Mojang colour function]`), targeting extents
   follow the same derived shape. Depends on the shared multi-box
   meshing work (lever/torch/candle/stairs class).
7. **Support correctness:** sturdy-top-face predicate shared with
   torch/ladder/rail placement (glass/glowstone/top-slab/top-
   stairs/hopper in, leaves out `[verify]`), placement gate in
   `try_place`, pop drops 1 dust via the loot channel, water
   wash-away drops too.
8. **Dot/cross toggle** on the use-on-block seam (sneak-bypass),
   plus particles when powered once a particle system exists.

## Architecture blockers / owner questions

- Immediate neighbour-update seam (step 1) is an architecture
  decision touching every redstone component's timing; wire,
  lamp, torch, piston and TNT tests all encode delay-1 today and
  must be re-pinned. Recommend landing it as its own wave with
  the owner told redstone timing changes globally.
- Dot state allocation (+16) vs descriptor flag: append-only,
  decide once. Recommend +16 states mirroring power, simplest
  save/meshing story.
- Update order within a tick (Java has directional update-order
  quirks that some contraptions exploit) — exact parity here is
  `[verify]` territory; deterministic fixed order is the sane v1,
  note the deviation.
- `--` held until: instant propagation, diagonal conduction,
  pointing-aware weak power, dot/cross, connection geometry with
  power tint, support pop with drop. Power arithmetic alone
  (today's state) does not earn it.
