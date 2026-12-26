# Target — deep analysis

Block: `minecraft:target`. ZaCraftntion: **inert cube landed
concurrently** — state 867 (`builtin::TARGET`), opaque cube
0.5/`ToolTag::Hoe`, props arm blast 0.5 / map 8 / `SoundGroup::Grass`,
stack-64 block item, Faithful `target_top` + `target_side` tiles in
both packs. Its identity — a projectile-hit analogue redstone
source — is entirely absent: 1 state where Minecraft has 16, and
nothing in the tree can hit it, because no projectile exists.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **16 states**: `power` 0–15, default 0 (26.1 block 910, states
  21752–21767; 1.21.11 block 908). The power value is stored in the
  block state itself, so an observer detects both the hit edge and
  the expiry edge in Java.
- **Static row**: hardness 0.5, blast 0.5, stack 64, opaque
  (`filterLight` 15, full collision, suffocates, spawnable top),
  emission 0, self-drop, map colour **14 QUARTZ**, grass sound type,
  note-block instrument harp (default). Flammable in Java
  (encouragement 15; burn odds `[verify]`, hay-like), does **not**
  catch fire from lava — the Bedrock non-flammable row is the clone
  trap.
- **Mining**: hoe fastest, **no harvest gate** — hand or any tool
  drops it (hand 0.75 s, wooden hoe 0.4 s, stone 0.2 s, iron/copper
  0.15 s, diamond/netherite/golden 0.1 s).
- **Hit identity**: struck by a projectile, emits redstone power
  1–15 scaled by closeness of the impact point to the centre of the
  hit face — dead-centre bullseye 15, outer edge 1. Exact formula
  (per-axis/Chebyshev distance from face centre, rounding) is
  `[verify decompiled]`; do not guess a ring table, the texture
  rings are concentric squares, hinting max-axis distance.
- **Pulse duration**: 8 game ticks for most projectiles (egg,
  snowball, ender pearl, splash/lingering potion, bottle o'
  enchanting, firework rocket, dispenser fire charge, shulker
  bullet, llama spit); **20 game ticks for arrows and tridents**
  (stone-button timing). A second hit during the pulse re-rolls
  power and restarts the timer `[verify]`.
- **Emission semantics**: while `power > 0` it is an analogue source
  of exactly that strength in all directions, **and** it is a
  conductor (since 20w18a) — the unique combination that lets it
  compact circuits: adjacent redstone dust **redirects to point
  into it** even though it is an opaque non-mechanism cube, and
  power relayed through it behaves like through stone. Whether its
  own emission strongly powers adjacent opaque blocks or only
  weakly (dust/components) is `[verify decompiled]` — pin before
  wiring into `source_powers_direction`.
- **Recipe**: 1 hay bale centre + 4 redstone dust in a plus
  (table). Renewable; also one generates in each ancient city's
  secret redstone room.
- **Advancement**: Bullseye — power-15 hit from ≥30 blocks
  horizontal. Recorded as a consumer, not a blocker.

## 2. Current behaviour in tree

- State 867 only: `power` is unrepresentable, so even a scripted
  hit could not store 1–15. Item, tiles (top/side — bottom reuses
  top, matching Minecraft), hardness/blast/hoe/sound all correct.
- **Map colour bug**: landed 8 (SNOW) vs Minecraft **14 QUARTZ**.
- **Flammability absent**: props arm sets no ignite/burn, so it
  cannot catch fire at all (fire engine also absent — shared).
- **No recipe** despite both ingredients existing (`zc:hay_block`
  state 686, `zc:redstone` dust item): creative-only today. The
  plus shape needs the shaped-grid approximation decision shared
  with other shaped recipes; ingredient-count form (1 hay + 4
  dust, `needs_table`) is landable now.
- **No projectiles anywhere**: no arrow/trident/egg/snowball entity,
  no bow/crossbow, no dispenser. `zc-entities` has pig/zombie/
  villager/item-drop/falling-block only. The hit event has no
  producer.
- **Redstone source model is boolean**: `source_powers_direction`
  returns `bool` (lever/torch/redstone-block = 15 or nothing);
  there is no analogue-source channel for a 1–15 emitter, and no
  comparator/observer to read the state. Wire power computation
  would need a strength-returning source query.
- **Conductor derivation accidentally right**: opaque full cube ⇒
  `is_redstone_conductor` true, matching Minecraft — but unpinned;
  the pending explicit-conductor-field fix (glowstone/lamp/bulb)
  must not sweep target to non-conductor. Dust-redirect geometry
  (wire connection shapes) does not exist at all — wire is an inset
  box with no connection rendering.
- Zero pin tests for the row.

## 3. Gap table

| Aspect | Minecraft | Ours | Severity |
|---|---|---|---|
| States | `power` 0–15 | 1 inert state | identity |
| Hit detection | any projectile, face-centre distance | no projectiles exist | identity |
| Pulse | 8 ticks, 20 arrow/trident | none | identity |
| Emission | analogue 1–15 all directions | boolean source model, no arm | identity |
| Dust redirect | dust points into it | no wire connection geometry | major |
| Conductor | yes (pinned) | derived yes, unpinned | minor |
| Recipe | hay + 4 dust plus | absent, ingredients exist | major |
| Map colour | 14 QUARTZ | 8 SNOW | XS bug |
| Flammability | JE flammable, no lava catch | none | minor (fire absent) |
| Observer/comparator read | state change / analogue | neither block exists | shared |

## 4. Plan (dependency-ordered)

1. **XS data pass** (`zc-registry`, `zc-items`): map 14, flammability
   row, recipe 1 hay + 4 redstone dust (`needs_table`), pin tests
   (row values, conductor=true, no harvest gate).
2. **Allocate `power` states** 1–15 appended after 867 (append-only;
   867 stays power 0 so saves/items are stable), descriptor
   `target_power(state) -> u8`, same tiles/item.
3. **Analogue source channel** (`zc-behavior/src/redstone.rs`):
   generalise `source_powers_direction` to a strength query
   (0–15) — lever/torch/block return 15, target returns its power;
   wire computation and strong/weak queries consume strength.
   This is the same channel comparator/detector-rail/daylight
   sensor need; design once. Pin strong-vs-weak semantics from
   decompiled data first.
4. **Projectile engine** (`zc-entities` + `zc-sim`): arrow first
   (bow item, gravity/drag, block-impact event carrying hit pos +
   face), then thrown items. Impact hook calls behaviour
   `on_projectile_hit(pos, face, local_xy, kind)`; target computes
   power from face-centre distance, writes state, schedules expiry
   (8/20 ticks by kind) on the existing scheduled queue, expiry
   writes power 0. Re-hit restarts timer.
5. **Wire redirect geometry** with the multi-box/connection wave:
   dust connection predicate treats target as a connectable
   component despite opacity.
6. **Consumers**: observer (state-change pulse both edges),
   comparator analogue read, Bullseye advancement hook, ancient
   city generation — each with its own system.

## 5. Owner questions

- Land the 15 extra power states + analogue channel before
  projectiles exist (scriptable via `/setblock`-style state write,
  testable in redstone probes), or hold allocation until the arrow
  lands? Recommendation: allocate + channel early; it is the
  proving case for analogue sources and unblocks comparator design.
- `--` criteria: recommended held until hit → power → pulse →
  expiry works end-to-end with at least arrows, plus recipe and
  dust redirect; not for the static cube.
- Shaped-recipe approximation (ingredient counts vs plus pattern)
  is the shared crafting decision, not target-specific.
