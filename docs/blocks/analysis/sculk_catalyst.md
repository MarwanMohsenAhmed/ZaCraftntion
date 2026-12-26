# sculk_catalyst — deep analysis

Block: `minecraft:sculk_catalyst`. ZaCraftntion: **absent
entirely** — no state, item, tile, recipe, or behaviour arm
names it (grep `sculk_catalyst` over `crates/` is empty; only
the BLOCK-LIST entry and the sibling `zc:sculk` cube, state
821, exist). Allocation needed, counts only, no ids claimed:
**2 states / 1 item / 5 tiles** + a block entity. Faithful
tiles verified present in both local clones
(`sculk_catalyst_bottom`, `sculk_catalyst_side`,
`sculk_catalyst_top`, `sculk_catalyst_side_bloom`,
`sculk_catalyst_top_bloom`, f32 + f64); the two bloom tiles
are animated strips (32×256 / 64×512 = 8 frames, frametime
1) and must be cropped to frame 1 like prismarine/sculk
until animated textures exist.

Headline: this is not a glowing cube. It is the **producer
end of the sculk XP economy**: it listens for living-entity
deaths, confiscates the XP the corpse would have dropped,
and spends it as travelling "charge" that converts terrain
into sculk, veins, sensors, and shriekers. Every input and
output of that loop is missing here — no XP values on mobs,
no XP system to confiscate from, no block-entity store to
hold charge clusters, no sculk vein/sensor/shrieker to grow,
no `sculk_replaceable` set to convert. An inert emissive
cube would fake parity; worse, the obvious host helper
`emissive_cube` hardcodes `ToolTag::Pickaxe`, so even the
static row would land with the wrong tool (hoe is correct).

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **2 states**: `bloom` (bool). Dump: 26.1 block 1005,
  states 25299–25300, default 25300; 1.21.11 block 1003,
  states 25097–25098. Identical rows in both versions.
  Default is `bloom=false` `[verify default-state decode —
  dump default is the max id, so do not assume min=false
  when allocating]`. `bloom=true` is transient: set on a
  death-triggered bloom, cleared by scheduled tick after
  the bloom duration (8 ticks `[verify decompiled
  BLOOM_DURATION]`); it swaps side/top tiles to the bloom
  variants and drives soul particles + bloom sound. It is
  not redstone-driven and placement always yields
  `bloom=false`.
- **Static row**: full opaque cube, hardness **3.0**, blast
  resistance **3.0**, `filterLight` **15**, emission **6**
  in both bloom states (bloom brightens the texture, not
  the light level), stack 64, non-flammable, does not catch
  from lava `[verify]`. Map colour **29 COLOR_BLACK** —
  same as the landed `zc:sculk` sibling (unlike the sensor,
  whose Java map is 23; do not over-apply that correction).
  Note-block instrument harp (default). Dedicated
  `sculk_catalyst` sound type incl. a bloom event; no
  `SoundGroup` variant exists here. Full collision,
  spawnable top `[verify]`.
- **Harvest**: hoe is fastest but there is **no harvest
  gate** — any tool or hand breaks it (hand 4.5 s, wooden
  hoe 2.25 s, iron hoe 0.75 s). Drop is **Silk Touch
  only**: without silk it drops **5 XP and no item**, the
  family pattern (sculk 1 XP, sensor/shrieker/catalyst
  5 XP). So the props arm is `drop = None` + an XP amount
  that has nowhere to live today (no XP system, no
  `xp_range` field, no enchantment context — shared with
  ores/sculk/sensor/shrieker). Landing it with a guaranteed
  self-drop would silently delete the silk economy, same
  bug class as nylium.
- **Piston**: has a block entity, so Java pistons cannot
  move it — `PushReaction::Block` `[verify against
  generator; Bedrock differs]`. Slime/honey do not stick.
- **Block entity**: `minecraft:sculk_catalyst` BE holds the
  spreader state — a list of charge clusters, each with
  charge amount, current block position, a decay/update
  delay, and pending vein faces `[verify Java NBT shape
  against decompiled SculkSpreader; Wiki block-data section
  documents the Bedrock format]`. Charge is therefore
  **per-catalyst state that survives save/load**, not a
  block-state property; breaking the catalyst destroys its
  clusters (charge in a broken block is lost).

## 2. Identity: death → charge → growth

1. **Trigger**: a living entity (mob or player, by any
   means — including wither/warden; ender dragon blooms
   but yields no charge, a pinned bug/negative) dies within
   **Euclidean distance 8** (Java; Bedrock 10 is a clone
   trap) of a catalyst. Only the **nearest** catalyst
   blooms. The corpse must be directly above a solid block
   and not below the catalyst, else no bloom. Bloom fires
   even for zero-XP deaths (armor stands count as living —
   pinned bug; zero-XP player still blooms, keep-inventory
   prevents consumption). Multiple simultaneous deaths can
   be consumed by one bloom `[verify coalescing rules]`.
2. **Confiscation**: the dead entity drops **no XP orbs**.
   Its natural XP value (as if player/wolf-killed) becomes
   sculk charge 1:1, seeded into the block beneath the
   corpse. Up to **1000** charge can sit in one block.
   This is an interception of the XP-drop path, not a
   post-hoc pickup: the orbs never exist.
3. **Growth**: charge converts the seeded block to sculk
   if it is in the `sculk_replaceable` tag (surface
   materials of most Overworld/Nether/End biomes; end stone
   is the odd member that is also dragon-immune — see
   `end_stone.md`), costing **1 charge per sculk block**
   (up to 1 block per XP point). Non-convertible charged
   blocks grow sculk veins on their faces instead (vein on
   a non-convertible block also costs 1); a newly grown
   sculk block tries to grow up to 20 veins on adjacent
   faces `[verify exact vein attempt count/cost rules]`.
   Veins never sit on sculk faces and are removed when
   their host converts. Growth cannot happen in a fully
   surrounded cell unless neighbours are veins. Catalysts
   themselves are never grown — the family output is
   sculk/vein/sensor/shrieker only.
4. **Discharge/decay**: every other tick, charged sculk/
   vein blocks hand **all** their charge to a random
   adjacent sculk/vein/replaceable block; clusters merge,
   wander, and decay when they keep discharging without
   converting (decay is slower near the catalyst, faster
   far away — exact decay formula `[verify decompiled]`,
   do not invent). Charge that cannot discharge anywhere
   stays and eventually decays. Breaking a charged block
   destroys its charge.
5. **Construction**: discharging charge can grow a sculk
   **sensor (9%)** or **shrieker (1%)** on top of sculk
   `[verify: per-discharge chance vs fixed 10-charge cost —
   Wiki and growth-article wordings differ; pin from
   decompiled code before implementing]`, suppressed when
   2+ sensors/shriekers already sit in a 9×3×9 box around
   the bloom origin. Growth-grown shriekers have
   `can_summon=false` (no darkness, no warden). Sensors/
   shriekers never receive charge themselves.
6. **Presentation**: bloom state + soul particles rising
   from the catalyst and along charge paths, bloom sound.
   No particle engine exists here (shared gap).

## 3. Obtaining / generation

- Natural generation only in the **deep dark** biome;
  ancient-city chests hold 1–2 at 15.9% `[verify loot
  table]`. No deep dark, ancient city, or structure loot
  exists in `zc-terrain`.
- A **warden drops 1 catalyst** on death (Looting does not
  affect it) — the only renewable source. No warden (or
  any hostile beyond zombie) exists in `zc-entities`.
- No recipe. Silk Touch mining is the relocation route;
  both enchantments and XP are absent, so even a
  creative-placed catalyst could not be legitimately
  recovered in survival today.

## 4. Current behaviour in ZaCraftntion

- Nothing: no rows. The family present today is exactly
  one inert cube (`zc:sculk`, state 821, tile 348, drop
  `None`, map 29, generic Stone sound) whose own analysis
  already names the catalyst as its missing producer.
- **Death events exist but go nowhere**: `zc-entities`
  emits `EntityEvent::Died { kind, pos, source }`; the
  viewer composition root only `println!`s it. There is no
  routing from entity death to `zc-behavior` (dependency
  rules: behavior → registry+world, entities →
  registry/world/physics; neither may see the other), so
  the catalyst listener needs a composition-root seam —
  the same seam pressure plates / standing-on queries
  need, but event-shaped rather than polled.
- **No XP anywhere**: mobs (pig/zombie/villager only) carry
  no XP value, death drops no orbs, the player has no
  level/XP, mining pays no XP. Confiscation has nothing to
  confiscate and the 5-XP mining payout has no channel.
- **No block-entity store** in `zc-world`, no BE section
  in `zc-save`; charge clusters have nowhere to live and
  could not round-trip a save. Scheduled ticks and
  caller-seeded RNG do exist in `zc-behavior`, so the
  discharge cadence and bloom reset have a host once
  cluster state exists.
- **Outputs absent**: sculk vein (128 multi-face states),
  sensor (96), shrieker (8) all unlanded; only plain sculk
  can receive growth. No `sculk_replaceable` tag/set —
  note `BlockProps.replaceable` is placement-replaceable
  (air/fluids/plants), a different predicate; reusing it
  for conversion would eat torches and spare stone, the
  exact inverse of the tag.
- **No catalyst index**: finding the nearest catalyst
  within 8 blocks of a death means scanning ~2,100 cells
  of the sphere per death or maintaining a BE position
  registry; neither exists. (Scan-per-death is probably
  fine at current mob counts, but it is a design choice
  to record, not discover later.)
- Static-row hosts are ready except the tool trap:
  `emissive_cube(key, 3.0, 6)` gives opacity 15/full cube
  but hardcodes Pickaxe; the row needs a hoe variant or a
  props/tool override, plus `drop = None`, blast 3.0,
  map 29, `PushReaction::Block`, and a new
  `SoundGroup::SculkCatalyst` (family sweep should add
  Sculk/SculkSensor/SculkShrieker together).

## 5. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | No XP system: mob XP values, orb drops, player XP, mining payout channel (`xp_range`) — confiscation and 5-XP drop both homeless | H | entities/items/sim (shared ores/sculk family) |
| 2 | No block-entity store/save section for charge clusters (amount/pos/delay/faces per cluster) | H | world/save (shared chest/furnace/sensor) |
| 3 | No death→behavior seam: `EntityEvent::Died` only printed in viewer; nearest-catalyst query (scan vs BE registry) undecided | H | composition root (`zc-game`/viewer) |
| 4 | Growth outputs absent: sculk vein/sensor/shrieker rows; `sculk_replaceable` conversion set (≠ `props.replaceable`) | H | registry/behavior |
| 5 | Charge algorithm constants unverified: decay formula, vein attempts/costs, sensor/shrieker construction rule (9%/1% vs 10-charge), bloom duration, coalescing | M | verify decompiled before coding |
| 6 | Static row absent; `emissive_cube` Pickaxe trap vs hoe; silk-only drop unrepresentable without enchantment context | M | registry/items |
| 7 | No survival source: deep dark/ancient city generation, warden drop, silk relocation | M | terrain/entities |
| 8 | Bloom presentation: soul particles, bloom sound, animated bloom tiles (crop frame 1 interim) | L | render/audio (shared) |
| 9 | No `SoundGroup::SculkCatalyst`, no `instrument` field (harp default) | L | registry (shared) |

## 6. Plan (dependency-ordered)

1. **XS static row** (only if an inert landing is wanted,
   labelled creative-only): 2 states (`bloom` false/true),
   hoe tool — extend `emissive_cube` with a tool parameter
   rather than cloning it — emission 6, blast 3.0, map 29,
   `drop = None`, `PushReaction::Block`, 5 Faithful tiles
   (bloom strips cropped), item row, pin tests (no harvest
   gate; hand breaks it; emission in both states). Do not
   award `--` for this.
2. **XP core** (shared, biggest lever): per-kind XP values
   in `zc-entities`, orb entity + player XP/level in sim,
   `xp_range`/loot-XP channel on props; wire owed payouts
   (sculk 1, catalyst/sensor/shrieker 5, ores). Death XP
   must be computed at one choke point so the catalyst can
   confiscate it before orbs spawn.
3. **Block-entity store** (shared): plain-data BE map in
   `zc-world` keyed by position, save v2 tagged section,
   spill/cleanup on break/piston/explosion. Catalyst BE =
   cluster list; sensor BE rides the same store.
4. **Death seam**: composition root forwards
   `EntityEvent::Died` (+ player death) to a behavior
   entry point with kind/pos/XP value; nearest-catalyst
   search within Euclidean 8 (record scan-vs-registry
   choice), solid-block-below + not-below-catalyst gates,
   bloom state set + scheduled reset, XP confiscation.
5. **Spreader**: cluster discharge every other tick via
   scheduled updates with caller-seeded RNG (determinism/
   replay hash must include cluster state), conversion
   against an explicit `sculk_replaceable` set, vein
   placement (needs vein row + multi-face geometry),
   decay and construction rules pinned from decompiled
   constants first — no invented numbers.
6. **Family + source**: sensor/shrieker construction
   outputs, vibration system for their identity, deep
   dark biome + ancient city loot, warden + catalyst drop,
   Silk Touch relocation. Particles/bloom sound with the
   shared presentation waves.

`--` recommended held until death-triggered bloom +
confiscation + charge spread converting terrain (sculk +
veins at minimum) + 5-XP/silk mining work end-to-end;
sensor/shrieker construction, generation, and particles
as named deferrals or held for full parity — owner call.

## 7. Owner questions

- Land the inert 2-state row now (creative decoration,
  labelled) or hold the whole block until the XP core +
  BE store exist, so it never ships as a fake?
- Does the XP core jump the queue? Catalyst, sensor,
  shrieker, plain sculk, and every landed ore already owe
  XP payouts; it is the family's shared prerequisite.
- Nearest-catalyst lookup: scan the r=8 sphere per death
  (simple, ~2,100 cell reads) or maintain a BE position
  registry (needed anyway if sensors/shriekers listen)?
- `--` criteria: is spread-to-sculk/veins enough, or must
  sensor/shrieker construction + a survival source land
  first?
