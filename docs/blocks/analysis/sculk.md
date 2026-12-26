# sculk — deep analysis

Status: landed as state 821, Faithful tile 348, block-item
row present. Static row is close: hardness/blast 0.2/0.2,
hoe tool, opaque cube, drop `None` (correct — no item drop
without Silk Touch). But the block's identity is entirely
absent: sculk is the growth medium of the deep dark, spread
by the sculk catalyst converting mob-death XP into new
sculk, and it pays 1 XP when mined. Neither XP nor the
catalyst exists, so landed sculk is a dark decorative cube
with no survival source and no payout.

Target baseline: local structured dump, Minecraft 26.1,
cross-checked against 1.21.11; identical for this block.

## Minecraft spec (26.1, dump-verified)

- One block, one state, no properties. 26.1 block id 1003,
  state 25170.
- Full opaque cube: hardness 0.2, blast resistance 0.2,
  `filterLight` 15, `emitLight` 0.
- Tool: `mineable/hoe`, hoe-fastest, **no harvest gate** —
  any tool (or hand) breaks it and collects the XP payout.
  Landed props have no tier gate: correct.
- Drops: **no item**. Mining releases **1 XP** (orb).
  Silk Touch instead drops the block itself and no XP.
  Fortune does not increase the XP.
- Map colour COLOR_BLACK (29) — landed value matches
  `[verify against generator]`. Dedicated `sculk` sound
  type (landed: generic Stone). Note-block instrument
  `[verify]`.
- Not flammable, not a beacon base, stack 64 (Silk/creative
  item), piston-movable, replaceable by sculk spread
  growth (see below).

## Identity: catalyst spread + XP economy

Sculk exists inside a loop:

1. A mob dies near a **sculk catalyst** (within its
   detection range, XP-dropping mobs only); the catalyst
   absorbs the XP that would have dropped and gains charge
   equal to the XP value.
2. The catalyst spends charge to spread: random-walk
   growth attempts convert neighbouring replaceable blocks
   (stone-like terrain, dirt, etc. — a defined replaceable
   set) into **sculk**, and place sculk veins on surfaces;
   with enough charge it can also grow sensors, shriekers,
   and catalysts. Spread consumes charge per block placed
   and decays when it cannot grow.
3. Mining the resulting sculk returns 1 XP per block —
   the renewable XP farm loop (mob farm + catalyst).

Exact charge costs, walk length/decay constants, and the
replaceable-block set are `[verify decompiled]` before
implementing; do not invent them. The family context:
sculk sensor (96 states), calibrated sensor (384), vein
(128), catalyst (2, bloom), shrieker (8) — all absent
here; vibration system (game events, frequencies, wool
occlusion) is the shared prerequisite for sensors/
shriekers, while catalyst spread needs only death events
+ XP values + scheduled/random growth ticks.

## Current behaviour in ZaCraftntion

- State 821 `opaque_cube("zc:sculk", 0.2, ToolTag::Hoe)`;
  props arm: blast 0.2, map 29, Stone sound, `drop = None`
  with comment "XP only without silk" — but there is no XP
  system, so mining pays literally nothing.
- Tile 348 from Faithful (verified present in f32/f64
  clones and both bundled packs); item row exists so
  `/give` and creative inventory resolve it.
- No generation: no deep dark biome, no ancient cities,
  no catalyst, so survival-unobtainable (Silk route also
  absent — no enchantments at all).
- No vibration/game-event system; sculk family siblings
  all absent.

## Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Static row | 0.2/0.2, hoe, opaque, map 29 | matches | — |
| Mining payout | 1 XP orb; Silk → block | nothing (no XP system) | H |
| Sound | dedicated sculk type | generic Stone | L |
| Spread | catalyst charge growth converts terrain | no catalyst, no spread | H |
| Generation | deep dark + ancient cities | none | H |
| Family | sensor/vein/catalyst/shrieker + vibrations | all absent | H |
| Instrument | `[verify]` | no field | L |

## Plan (dependency-ordered)

1. XS: `SoundGroup::Sculk` variant + pin tests for the
   landed row (gate absence is the trap — do not add a
   tier gate in a family sweep).
2. XP core (shared): orb entity, `xp_range`/loot XP
   channel on props; sculk pays exactly 1. This also
   unblocks ore XP (lapis/redstone/emerald/diamond).
3. Silk Touch (enchantment context) → self-drop, no XP.
4. Catalyst wave: death-event hook with XP value, charge
   state (block entity or scheduled-tick state), spread
   random-walk with verified constants and replaceable
   set, vein placement; sensor/shrieker growth chances.
5. Vibration system + sensor/shrieker family; deep dark
   biome + ancient city generation last.

## Owner questions

- `--` criteria: recommended held until XP payout +
  catalyst spread land; the cube alone is not sculk.
- Does the XP core jump the queue ahead of furnace/BE
  work, given how many landed ores already owe XP?
