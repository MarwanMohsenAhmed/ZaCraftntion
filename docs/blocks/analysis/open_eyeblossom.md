# open_eyeblossom — deep analysis and exact-parity plan

Status: studied; absent entirely (no state, item, tile, or
behaviour in any crate). This file covers `open_eyeblossom`
and pins deltas for its inseparable sibling
`closed_eyeblossom` — the pair is one flower in two
day/night forms and must land together; neither form alone
is the block. Potted forms (`potted_open_eyeblossom`,
`potted_closed_eyeblossom`) belong to the flower-pot family
(already marked studied) but their transition rule is
pinned here because it differs. Java Edition is the target
unless stated. Sources: PrismarineJS minecraft-data 26.1 +
1.21.11 `blocks.json`/`items.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Eyeblossom" (accessed 2026-12-26), Faithful clones
`~/workspace/faithful-ref/f32|f64`, and the current
ZaCraftntion code cited inline. No state, tile, or item ids
are claimed here; the parent serialises allocation. The
pair needs **2 states, 2 items, 3 tiles** (open, open
emissive overlay, closed — §1.5).

## 0. Verdict in one paragraph

The eyeblossom is a small cross flower whose identity is a
**time-of-day state machine**: closed by day, open at
night, flipping on random tick and then *communicating* —
each flipped flower schedules checks on neighbours within
7×5×7, so a field opens as a visible wave rather than
independently. The open form's eye renders at maximum
brightness (emissive overlay tile) while emitting **zero**
block light — dump `emitLight: 0` is correct and must not
be "fixed" to a glow value. Map colours split by form
(open 15 COLOR_ORANGE, closed 6 METAL), dyes split by form
(open → orange dye, closed → gray dye), stew effects split
by form (open Blindness 11 s, closed Nausea 7 s), and bees
interact only with the open form (pollinate + Poison
25 ticks). In ZaCraftntion today nothing exists, and the
three structural blockers are: `zc-behavior::random_tick`
receives only `sky_darkening`, never day time, and its
dispatch is hand-listed (a `random_tick = true` row with no
arm is a silent no-op — the mushroom-spread trap); the
Cross meshing path hard-codes `pack_flags(tint, false)`,
so the emissive eye cannot render even though
`open_eyeblossom_emissive.png` exists in both Faithful
clones; and the ground-plant support machinery
(`sapling_can_survive_on`, hard-coded `is_ground_plant`
621..=642) refuses most legal supports (farmland, mycelium,
moss, pale moss, muddy roots variants) and excludes any
appended plant by construction.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Open | Closed | Source |
|---|---|---|---|
| Identifier | `minecraft:open_eyeblossom` | `minecraft:closed_eyeblossom` | dump + Wiki |
| Block states | **1, no properties** | **1, no properties** | dump `states: []` |
| Item | block item, stack 64 | block item, stack 64 | dump |
| Hardness / blast | 0 / 0, instant-break any tool/hand | same | dump + Wiki |
| Drop | itself, in current form | itself, in current form | dump `drops` + Wiki |
| Light | emission **0**, `filterLight = 0` | same | dump |
| Eye brightness | max-brightness overlay, no light cast | n/a (eye hidden) | Wiki |
| Map colour | **15 COLOR_ORANGE** | **6 METAL** | Wiki infobox |
| Flammable (JE) | ignite 60 `[verify burn odds]`; does not catch from lava | same | Wiki infobox |
| Instrument | harp (default) | harp | Wiki |
| Sound type | `grass` + dedicated open/close/idle events | same | Wiki |
| Compost | 65% | 65% | Wiki |
| Tags | `flowers`, `small_flowers` (block + item) | same | Wiki |
| Renewable | yes | yes | Wiki |

Dump rows: 26.1 open block 1163, single state 29868, item
231, `drops: [231]`, `boundingBox: "empty"`, transparent;
closed block 1164, state 29869, item 232. 1.21.11 open
block 1161, state 29666, item 230; closed 1162/29667/231 —
identical shape in both versions. Potted pair: 26.1 blocks
1165/1166, drops `[1227, 231]` / `[1227, 232]` (pot +
flower). Not waterloggable in JE `[verify]`.

Clone traps pinned: (a) emission 0 despite the glowing eye —
giving the row `emission > 0` lights the surroundings and
also flips the mesher's emissive derivation
(`mesher.rs:739`), wrong on both axes; (b) map colour is
per-form, neither is the flower-family 7 PLANT; (c)
flammability 60 ignite matches the landed flower arm
(60/100) `[verify burn]` but lava-ignition is No, which
has no field yet (shared hole); (d) the two forms are
separate blocks with separate items — a single state with
an `open` property would break drop identity, dye recipes,
and `/give` parity.

### 1.2 Placement and survival

Plantable on: grass block, dirt, coarse dirt, rooted
dirt, farmland, podzol, mycelium, moss block, pale moss
block, mud, muddy mangrove roots (Wiki). Note farmland is
legal here — the flower-vs-sapling support split already
recorded for the ground-plant family (farmland supports
flowers, not saplings). Breaks (dropping itself) if water
or lava flows over it, a piston extends/pushes into its
cell, or the support block is moved or destroyed (Wiki) —
push reaction Destroy, wash-away with drop.

### 1.3 Day/night transition (the identity)

- Closed during the day, open at night; in dimensions
  without a day/night cycle (Nether, End) the form never
  changes. Since 1.21.5 the transition is based on fixed
  day time `[verify exact open/close tick thresholds —
  moonrise/moonset; pin from Mojang data before coding]`.
  JE also exposes environment attribute
  `gameplay/eyeblossom_open` (26.1-era; record, don't
  fake).
- On **random tick** a flower checks whether its form
  matches the time of day; if it flips, it emits particles
  and a sound (`block.eyeblossom.open_long` /
  `close_long` for time-driven flips) and schedules a tick
  for every other eyeblossom within **7×5×7** centred on
  itself (±3 horizontal, ±2 vertical). Those neighbours
  run the same check and propagate further — the wave.
  Communication flips use the short `open`/`close` sounds.
- **Potted** eyeblossoms flip only on their own random
  tick and never send or receive communication.
- Flips are detected by observers and sculk sensors
  (block-change / game-event consumers; both absent here).
- An open eyeblossom on a pale moss block randomly emits
  eerie idle sounds (`block.eyeblossom.idle`).

### 1.4 Sources and consumers

- Generation: closed form on grass blocks or pale moss
  blocks in the pale garden biome, plus abandoned-camp
  variants there. No other biome.
- Bone meal on a grass block **in a pale garden** can
  generate eyeblossoms on the target and adjacent grass in
  **15×5×15** (JE); they generate closed and flip on a
  subsequent tick if it is night. (BE: 7×5×7, always stays
  closed until its own cycle; BE bone meal directly on a
  flower spreads it — both BE-only, do not port.)
- Wandering trader sells **open** eyeblossom for 1 emerald
  (6% offer chance, 7 in stock); never sells closed.
- Dye: open → **orange dye**, closed → **gray dye**
  (shapeless, inventory-legal).
- Suspicious stew: open → Blindness 11 s (JE), closed →
  Nausea 7 s; also via feeding a brown mooshroom and
  milking with a bowl.
- Bees: pollinate open only; touching an open eyeblossom
  inflicts Poison 25 ticks (not on Peaceful); bees can be
  led with open, not bred/grown; feeding one poisons
  without angering. Closed: bees ignore entirely (no
  attraction, no poison, cannot be fed).
- Bee-nest tree rule: oak/birch/cherry saplings within 2
  blocks of an eyeblossom (either form `[verify]`) have
  5% to grow with a bee nest + 2–3 bees.
- Compost 65% both forms.

### 1.5 Textures (Faithful, verified)

In both `f32` and `f64` clones, single-frame (mcmeta is
only `mipmap_strategy: strict_cutout`, not animation):
`open_eyeblossom.png` (32×32 / 64×64),
`open_eyeblossom_emissive.png` (the eye overlay, same
size), `closed_eyeblossom.png`. None bundled in the packs
yet. Allocation: **3 tiles** for the pair. The emissive
tile is an overlay composited over the base cross at full
brightness — it must not enter the atlas as a standalone
face tile, and the item form renders at ambient brightness
(no emissive in inventory).

## 2. ZaCraftntion today

- Absent entirely: `grep eyeblossom crates/` is empty; no
  states, items, tiles, recipes, or behaviour. BLOCK-LIST
  lines 1182–1183 unmarked (potted pair already marked
  studied via the pot family).
- Cross-plant machinery exists (flowers 626–642) but is
  closed to newcomers: `is_ground_plant(id)` is the
  hard-coded range `621..=642` (`builtin.rs:3229`), and
  placement/pop key on `sapling_can_survive_on`
  (`builtin.rs:1673`, `interaction.rs:66,166`,
  `zc-behavior/src/lib.rs:408,498,635,835`) whose list
  (dirt family + muddy roots + mud) refuses farmland,
  mycelium, moss block, pale moss block (landed, state
  863), and rooted dirt — all legal eyeblossom supports.
  Support-loss pop is lootless today; Minecraft drops the
  flower.
- `random_tick` (`zc-behavior/src/lib.rs:545`) receives
  `sky_darkening: u8` (0 noon, 11 midnight) and dispatches
  by hand-listed arms (leaves, sapling, farmland, wheat,
  grass). There is no day-time parameter and no eyeblossom
  arm; setting `random_tick = true` on a new row without
  an arm reproduces the silent no-op already recorded for
  mushroom spread. Day time exists elsewhere
  (`zc-commands` `day_time`, viewer `day_ticks`) but never
  reaches behaviour. `sky_darkening` is also the wrong
  signal: the transition keys on fixed day time, not
  brightness, and must not fire in no-cycle dimensions
  (no dimension concept exists yet — single world).
- Scheduled ticks exist (queue with delay/priority), so
  the 7×5×7 communication wave is representable once a
  behaviour arm can scan neighbours and schedule them;
  outcome edit caps vs a large field flipping in one tick
  need a pin `[verify]`.
- Meshing: Cross path (`mesher.rs:773`) hard-codes
  `pack_flags(tint, false)` — emissive always false for
  cross plants, so the eye overlay cannot render; there is
  no overlay-quad pass at all (shared with firefly bush /
  brown mushroom emissive records). No particle system
  (flip particles, idle ambience homeless) and no audio
  engine (open/close/idle sounds homeless).
- Items/recipes: only `zc:yellow_dye` and `zc:red_dye`
  exist (`zc-items/src/lib.rs:417-418`); orange and gray
  dye items are absent, so both dye recipes are
  unlandable until the dye wave. No suspicious stew, bowl
  chain, status effects, bees, wandering trader, composter
  consumer (`compost` field exists only on the leaves
  descriptor), pale garden biome, or bone-meal use seam —
  every source and consumer in §1.4 is behind an absent
  system; a landed pair would be creative-only.
- Pale moss block exists (state 863) but nothing keys on
  it: no idle-sound hook, no generation.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Rows/items/tiles | 2 blocks, 2 items, 3 tiles | absent | XS data |
| Day/night flip | random-tick, fixed day time | no day time in behaviour; no arm | **identity** |
| Communication wave | 7×5×7 scheduled propagation | queue exists, no producer | **identity** |
| Emissive eye | overlay at max brightness, emission 0 | Cross emissive hard-coded false; no overlay pass | **identity (visual)** |
| Support set | 11 soils incl. farmland/pale moss | stale sapling list; pop lootless; id-range gate | wrong placement |
| Map colours | 15 open / 6 closed | flower arm would paint 7 | clone trap |
| Dyes | orange / gray | dye items absent | consumer |
| Stew/bees/compost | Blindness/Nausea, bee poison, 65% | all systems absent | consumer |
| Source | pale garden gen, bone-meal scatter, trader | no biome/use seam/trader | creative-only |
| Particles/audio | flip particles, open/close/idle sounds | no systems | deferral |

## 4. Parity plan (dependency-ordered)

1. **Ground-plant family fixes first** (shared, already
   queued): replace `is_ground_plant` id range with a
   descriptor/predicate, split flower vs sapling support
   sets (farmland flowers-only), add moss/pale moss/
   mycelium/rooted dirt to the flower set, pop-with-drop.
   Eyeblossom must not land on the stale predicate.
2. **Rows + items + tiles**: two Cross states, emission 0,
   `filterLight 0`, map 15/6, flammability 60/`[verify]`,
   grass sound, push Destroy, self-drop per form; bundle
   the 3 Faithful tiles in both packs. Pin tests: emission
   stays 0, map colours per form, drop identity per form.
3. **Day-time plumbing**: pass day time (and a
   has-day-cycle flag, trivially true until dimensions) into
   `random_tick`; add the eyeblossom arm — flip if form
   mismatches fixed-time threshold `[verify ticks]`, then
   schedule all eyeblossoms in 7×5×7. Potted forms flip
   without communicating. Deterministic under replay
   (seeded sampler already is).
4. **Emissive overlay**: Cross path gains an overlay tile
   + emissive flag per descriptor (open form only); item
   rendering stays ambient. Shared with firefly bush.
5. **Consumers as their systems land**: orange/gray dye
   items + recipes (dye wave), compost 65% (composter),
   stew effects (status-effect core), bee pollinate/poison
   + nest rule (bees), trader offer, pale-garden
   generation + bone-meal scatter 15×5×15 (biome + use
   seam), flip particles/sounds (particle/audio systems),
   observer/sculk detection (game-event bus).

`--` held until the flip + communication wave + emissive
eye + support/pop work end-to-end in Survival; a static
pair of cross flowers would fake the identity. Named
deferrals acceptable only if recorded: particles, sounds,
bees, stew, generation.

## 5. Owner questions

- Land the pair inert-but-flipping (steps 1–4, creative-fed)
  ahead of the pale garden biome, or hold for generation
  so the first field is survival-obtainable?
- Day-time plumbing shape: widen `random_tick` signature
  now (touches every arm) vs a behaviour context struct —
  turtle-egg hatching and daylight detector queue behind
  the same decision.
- Emissive overlay exactness: overlay quad pass now, or
  interim pre-composited tile with the eye baked bright
  (wrong in inventory/darkness gradations)?
- Does `--` require the bone-meal scatter source, or is
  flip + wave + eye + dye enough with generation deferred?
