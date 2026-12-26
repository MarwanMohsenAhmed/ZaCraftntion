# daylight_detector — deep analysis

## Headline

Absent entirely: no states, item, tiles, or behaviour in tree
(`grep -ri daylight crates/` is empty; only the BLOCK-LIST entry exists).
It is an **analog sky-light sensor**, not a slab: 32 states
(`inverted` × `power` 0–15), dump-verified identical in 26.1
(block 474, states 11279–11310) and 1.21.11 (block 472) —
hardness/blast 0.2/0.2, axe-fastest with **no harvest gate**,
`filterLight` 0, emission 0, stack 64, self-drop. Allocation:
32 states / 1 item / 3 tiles (top, inverted top, side — all verified
in both Faithful f32/f64 clones, none bundled). Its identity is a
continuously recomputed analog output; an inert half-slab row would
fake parity while emitting nothing.

## Minecraft spec

- **Shape:** half-block slab (8/16 tall, full footprint), collision =
  outline. Not waterloggable in Java. Floats: no support requirement,
  no support pop.
- **Power computation (identity):** a block-entity ticker recomputes
  `power` from the sky light at the block position and the sun angle:
  effective sky brightness is reduced by the time-of-day sky darkening,
  then adjusted by a cosine of the sun's angle so output ramps smoothly
  through dawn/dusk rather than stepping with the integer light level.
  Exact formula/constants `[verify decompiled DaylightDetectorBlockEntity]`
  — do not approximate from wiki prose. Consequences that must hold:
  - Open sky at noon → 15; midnight → 0; dawn/dusk intermediate.
  - Under opaque cover → 0 at all times (sky light 0 above).
  - Rain/thunder reduces output (weather raises sky darkening).
  - Block light (torches, lava) has **no** effect — sky only.
  - Underground/cave: 0. In the Nether/End (no sky light cycle): 0
    `[verify End behaviour]`.
- **Inverted mode:** `inverted=true` outputs `15 − power` (night
  sensor: 15 at midnight, 0 at noon). Toggled by right-click use
  (no item consumed); toggling also swaps the top texture to the
  inverted (dark blue) tile. Sneak-use must not toggle (placement
  bypass rule).
- **Redstone emission:** weak power equal to `power` on all sides
  `[verify strong/weak per direction]`; adjacent wire receives that
  strength and decays from it. It does not strongly power solid
  blocks `[verify]`. Comparator reading it outputs `power` directly
  (analog container-style readout).
- **Update cadence:** ticker-driven, but the state only changes (and
  neighbours only update) when the computed value changes; output is
  stable within a tick. Placement computes immediately (no 1-tick 0
  flash) `[verify]`.
- **Loot:** self-drop by hand/any tool, explosion always drops
  `[verify explosion decay]`. No Silk requirement.
- **Recipe:** 3 glass + 3 nether quartz + 3 wooden slabs (any species)
  → 1, shaped; table required. Glass exists; nether quartz item and
  slab family completeness are the blockers (oak slab exists with the
  known species-leak recipe).
- **Other data:** map colour `[verify — likely WOOD/brown family]`,
  wood sound group, note-block instrument bass `[verify]`,
  flammability `[verify — wooden component; do not clone slab 5/20
  blindly]`, piston push Normal, spawn surface: top face is a half
  slab — no mob spawning on it `[verify]`.

## Current ZaCraftntion behaviour

- Nothing: no registry row, item, tile, placement, or emission.
- Hosts that exist and are reusable:
  - `sky_darkening` already threads through `zc-behavior`
    (0 noon / 11 midnight) for grass/sapling brightness —
    `world.get_sky_light(pos).saturating_sub(sky_darkening)` is the
    exact input shape the detector needs.
  - Sky light storage/query (`get_sky_light`) exists in `zc-world`.
  - Half-slab geometry exists (`SlabBottom` shape, meshing + physics),
    though extents tables are duplicated between meshing/physics.
  - Wire power decay exists (16 wire states).
- Hosts that do **not** exist:
  - **Analog emission:** `source_powers_direction` in
    `crates/zc-behavior/src/redstone.rs` is boolean (15-or-nothing:
    lever, redstone block, torch). There is no strength-valued source
    query, so a detector emitting 7 cannot be expressed; wire input
    computation assumes full-strength sources.
  - **Continuous ticker / active block entities:** no BE store, no
    per-tick active set. Behaviour is event/schedule/random-tick
    driven; nothing recomputes a passive block's state as time passes.
    Random tick is the wrong host (3 samples/section/tick — output
    would lag minutes and differ per detector).
  - **Time-of-day as behaviour input:** `sky_darkening` is a coarse
    integer derived from time; the sun-angle cosine term needs the
    raw day time / angle, which behaviour does not receive.
  - **Weather:** no rain/thunder system, so the weather reduction
    term has no producer.
  - **Use-on-block seam:** right-click toggle is inexpressible
    (`try_place` hard-codes lever; no sneak-bypass) — shared blocker
    with doors/candles/composter.
  - **Comparator:** absent, so the analog readout consumer doesn't
    exist (shared with target/sculk sensor).

## Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States | 32 (`inverted`×`power`) | none | row absent |
| Shape | 8/16 slab | SlabBottom host exists | reusable |
| Power source | sky light + sun angle + weather, ticker | `sky_darkening` int only | no angle/weather/ticker |
| Emission | weak analog 0–15 all sides | boolean 15-or-nothing | analog seam missing |
| Inverted toggle | right-click use | no use seam | shared blocker |
| Comparator readout | `power` | no comparator | shared |
| Recipe | glass+quartz+slabs | quartz item absent | feedstock |
| Tiles | 3 Faithful | verified, not bundled | copy at landing |

## Dependency-ordered plan

1. **Analog emission seam (shared, do first):** strength-valued
   source query `source_power_direction(state, dir) -> u8` replacing/
   generalising the boolean; wire input takes max over sources minus
   decay. Proving consumers: daylight detector, target, sculk sensor,
   comparator output. Pin lever/torch/block = 15 regressions.
2. **Row + geometry:** 32 states, SlabBottom, 3 tiles, item, props
   (0.2/0.2, axe, no gate, filterLight 0). Default placed state
   computes power immediately once step 3 exists; before that, label
   creative-only inert — do not ship a silent 0.
3. **Ticker:** active-BE-lite registry (positions of detectors) or a
   behaviour-level per-tick scan of registered sensor positions;
   recompute from sky light + day-time angle; emit neighbour updates
   only on value change. Needs day time (not just `sky_darkening`)
   threaded into behaviour — decide the exact context struct so
   weather can join later without another signature break.
4. **Use toggle:** ride the use-on-block seam when it lands
   (inverted flip + immediate recompute + texture swap is state-driven).
5. **Recipe + quartz chain:** nether quartz item (ore/Nether) or
   creative-fed interim labelled as such; slab tag group for the
   any-species ingredient.
6. **Weather term** when weather exists; **comparator readout** with
   the comparator wave.

## `--` recommendation

Hold `--` until analog emission + ticker recompute (noon 15 / midnight
0 / covered 0 / inverted complement pinned by tests) + toggle land.
Recipe/weather/comparator may be named deferrals. Owner questions:
ticker architecture (BE store vs sensor registry — affects furnace/
campfire/sensor family), and whether the analog seam jumps the queue
ahead of further registration, since target/sculk/comparator all wait
on it.
