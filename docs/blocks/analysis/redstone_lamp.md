# Redstone Lamp — deep analysis

Block: `minecraft:redstone_lamp`. ZaCraftntion states 23
(`zc:redstone_lamp`, unlit) / 24 (`zc:redstone_lamp_lit`), item
`zc:redstone_lamp`, tiles 26 (off) / 27 (on), Faithful in both
packs. Allocation needed: **0 states / 0 tiles / 0 items** — the
block already exists and mostly works; what is wrong is its
timing, its conductivity, and its obtainability.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **2 states**: `lit` (bool). Default unlit. Dump: block 395
  (26.1) / 394 (1.21.11), hardness 0.3, blast resistance 0.3,
  stack 64, `filterLight` 15 (fully opaque), bounding box full
  block, drops itself.
- **Light**: lit emits block light **15**; unlit emits 0. It is
  an opaque cube in both states — blocks sky light, suffocates,
  mobs can spawn on top of it (even lit, for mobs that ignore
  light level).
- **Activation**: lights when it receives redstone power from
  any of the six neighbours:
  - an adjacent active power component (lever/button on it,
    redstone block, daylight detector, redstone torch — except
    a torch attached to the lamp itself does not light it,
    because a torch does not power the block it is attached to);
  - an adjacent **powered opaque block** (strongly or weakly
    powered), including above/below;
  - a powered repeater/comparator facing into it;
  - adjacent powered dust **configured to point at the lamp**
    (or on top of it, or directionless). Dust pointing *away*
    from the lamp does **not** light it — the classic
    "lamp won't light" trap.
  - No quasi-connectivity: power delivered to the cell above
    the lamp does nothing (that is piston/dispenser behaviour;
    do not import it here).
- **Timing (the identity)**: turns **on instantly** — the state
  flips in the same neighbour update that delivers power, no
  scheduled delay. Turns **off after 4 game ticks** (2 redstone
  ticks, 0.2 s) via a scheduled tick; if power returns before
  the 4 ticks elapse it simply stays lit. Consequences players
  build on: a 1–3 tick power pulse still produces a visible
  flash with a minimum lit duration, and lamp chains/off-edges
  lag on-edges by exactly 4 ticks. (Bedrock is 6 ticks off;
  Java is the target.)
- **Conductivity**: the lamp is a normal opaque **conductor**.
  Strongly powering a lamp (e.g. lever attached to it, torch
  under it, repeater facing it) makes it relay power to
  adjacent components and dust like stone does; weakly powering
  it (dust pointing in / on top) relays to adjacent components
  but not to dust. Dust can sit on top of it and is cut off
  from stepping down its side, as with any conductor. This is
  the opposite of most redstone components (observer, piston,
  dispenser are insulators) and is load-bearing in compact
  circuits: a lamp can be a circuit node, not just an endpoint.
- **Breaking**: any tool or hand, drops itself (lit or unlit).
  No harvest gate. Glass sound group. Map colour **37
  TERRACOTTA_ORANGE** (Java). Note-block instrument harp
  (default). Non-flammable, not fuel. Piston push reaction
  normal (movable, both states; a moved lit lamp re-evaluates
  power at its new position like any neighbour update).
- **Recipe**: shaped plus — 1 glowstone block centre, 4
  redstone dust on the cardinal slots → 1 lamp. Needs a
  crafting table (3×3 pattern). Both ingredients already exist
  in tree (`zc:glowstone`, `zc:redstone`).
- **Generation**: ancient-city redstone rooms only. No natural
  terrain generation.

## 2. Current ZaCraftntion behaviour

What already works, verified in tree:

- States 23/24 with correct hardness 0.3, blast 0.3, opacity
  15, emission 0/15, full-cube collision, glass sound, drop
  `zc:redstone_lamp` from both states (props arm in
  `builtin.rs`), stack-64 block item, Faithful off/on tiles
  26/27 in both packs, registry tests pin emission 0/15.
- Reactive behaviour exists: `is_lamp_powered` +
  `step_lamp` in `crates/zc-behavior/src/redstone.rs` flip
  23↔24 when any neighbour is an active source, powered wire
  (>0), or a strongly powered solid. Tests cover lever-direct,
  weak wire (power 1 lights, power 0 at wire cell 16 does
  not), and lever→stone→lamp relay, power and depower.

What is wrong or missing:

1. **Timing is symmetric 1-tick; Minecraft is instant-on /
   4-tick-off.** The lamp is in `is_redstone_block`, so
   `update_delay` gives it the generic
   `REDSTONE_TICK_DELAY = 1` for both edges and
   `neighbor_changed` only *schedules* it. Observable
   deviations: a lamp lights 1 tick late (a same-tick
   observer/comparator read or a 1-tick pulse can miss it
   entirely — pulse shorter than the schedule can be swallowed
   because `step_lamp` re-reads current power, so on+off
   inside one tick = never lit, where Java flashes), and it
   goes dark 3 ticks early (minimum lit time and off-edge
   delay that circuits use as a 4-tick pulse extender are
   absent). This is the shared immediate-neighbour-update seam
   (sponge/dispenser/note/bed/door) plus an asymmetric
   scheduled-off: on must be applied at edit application, off
   must schedule exactly 4 ticks and re-check power then.
2. **Conductivity is explicitly inverted.** `is_redstone_conductor`
   hard-excludes both lamp states ("devices never relay power
   … as solid conductors"), with a test asserting
   `!is_redstone_conductor(REDSTONE_LAMP)`. In Minecraft the
   lamp *is* a conductor: lever-on-lamp should power dust/
   components beside the lamp, torch-under-lamp should relay
   upward/sideways, dust on top of a strongly powered lamp
   should read 15. Today a lamp is a circuit dead-end, so
   vanilla layouts that route through a lamp silently break.
   Note the exclusion is currently *load-bearing* for the
   naive power model: removing it without the emission-profile
   work (weak vs strong per direction, lever attachment-only
   strong power — see lever analysis) would make lamps relay
   the over-broad lever/torch power in all directions. The fix
   belongs in the same wave as the profile, not alone.
3. **No recipe.** `zc:redstone_lamp` item exists but no
   glowstone + 4 redstone crafting row in `zc-items`, so in
   Survival the lamp is unobtainable despite both ingredients
   existing (glowstone via dust recipe, redstone via ore
   loot). The current recipe model is shapeless counts, so
   1 glowstone + 4 redstone, `needs_table: true` is an
   acceptable labelled deviation until shaped patterns land.
4. **Wire direction ignored.** Any adjacent powered wire
   lights the lamp, including dust that in Minecraft points
   away and would not. Blocked on wire connection shapes
   (wire currently has power states only, no connection
   geometry); record as inherited, fix with the wire-shape
   wave, do not special-case the lamp.
5. **Inherited source-profile errors reach the lamp.** Lever
   strongly powers all six neighbours (should be attachment
   block only) and torch profile is direction-only, so some
   lamp activations that Java would refuse currently light
   (e.g. lamp beside a solid block that is merely beside a
   lever). Fixing the profile fixes the lamp for free; lamp
   tests should gain the negative cases then.
6. **Small data**: map colour unset (0 vs Java 37); instrument
   field absent project-wide (harp is the default, so this is
   only a pin for when the field lands); no ancient-city
   generation (structures absent, correctly deferred);
   explosion drop decay absent project-wide.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States / light / tiles / item | lit bool, 15/0, self-drop | 23/24, 15/0, Faithful, item | OK |
| Turn-on timing | instant, same neighbour update | scheduled +1 tick, short pulses swallowed | H |
| Turn-off timing | scheduled 4 ticks, re-checks power | scheduled +1 tick | H |
| Conductivity | opaque conductor, relays strong/weak | explicitly non-conductor, dead-end | H |
| Recipe | glowstone + 4 dust, table | missing, survival-unobtainable | M |
| Dust direction | pointing-away dust does not light | any adjacent powered wire lights | M (inherited) |
| Source profiles | lever attachment-only strong | lever strong all directions | M (inherited) |
| Map colour | 37 TERRACOTTA_ORANGE | unset (0) | L |
| Generation | ancient-city rooms | absent | L (deferred) |

## 4. Plan (dependency order)

1. **XS data**: recipe 1 glowstone + 4 redstone
   (`needs_table: true`, shapeless-count deviation labelled),
   map colour 37 in the existing props arm. Pin tests: recipe
   resolves, both states map 37, drop from lit state.
2. **Asymmetric timing** (needs the immediate-update seam):
   on-edge applied during neighbour update at edit
   application; off-edge schedules exactly 4 ticks, and the
   scheduled step re-reads `is_lamp_powered` before unlighting
   (power returning inside the window keeps it lit with no
   flicker). Until the seam lands, an interim labelled
   deviation is delay-0 on / delay-4 off if the queue supports
   it — but do not claim parity for delay-1/delay-4. Pin
   tests: 1-tick pulse flashes and stays lit ≥4 ticks after
   power loss; re-power at tick 2 of the window never unlights;
   lamp placed already-powered lights same tick.
3. **Conductivity with the emission-profile wave**: remove the
   lamp exclusion from `is_redstone_conductor` in the same
   change that introduces level+strong per-direction emission
   (lever attachment-only, torch profile, weak-powered relay
   to components but not dust). Pin tests: lever attached to
   lamp powers adjacent dust at 15; dust pointing into lamp
   lights it and relays to an adjacent piston/lamp but not to
   adjacent dust; torch under lamp relays; lamp does not
   quasi-connect (power above lamp does nothing).
4. **Wire-shape wave**: dust connection geometry makes
   pointing-away dust not light the lamp; add the negative
   test then.
5. Deferred with contracts recorded: ancient-city generation,
   observer detection of lit flips (falls out of block-update
   emission once observer exists), explosion drop decay,
   instrument field pin (harp).

## 5. `--` criteria and owner questions

- Recommend `--` held until timing (instant-on/4-off) +
  conductivity + recipe land; the static row alone is already
  exact, so this block is a clean proving case for the
  immediate-update seam + emission profile.
- Owner: land conductivity only together with the emission
  profile (recommended — alone it amplifies the lever
  over-broad-power bug), or accept the interim deviation?
- Owner: interim delay-0/delay-4 scheduling before the
  immediate seam exists, labelled, or wait for the seam?
