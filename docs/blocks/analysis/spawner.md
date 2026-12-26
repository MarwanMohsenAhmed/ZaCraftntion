# Spawner — deep analysis

Block: `minecraft:spawner` (display name "Monster Spawner").
ZaCraftntion: **absent entirely** — no state, item, tile,
behaviour arm, or block entity names it (`grep -rn spawner
crates/` is empty; only the BLOCK-LIST line exists, unmarked).
Allocation needed, counts only, no ids claimed: **1 state /
1 item / 1 tile**, plus a block entity — the single state is
deceptive: everything that makes this block itself (which mob,
how often, how many, how far the player must be) lives in the
block entity, so a registered cube with the cage texture would
fake parity while doing literally nothing. This is the classic
counterpart of `trial_spawner` (already analysed): simpler state
machine, but it is the one survival players actually farm, and
its natural sources are dungeons/mineshafts/fortresses rather
than one late-game structure. Faithful tile verified present in
both local clones (f32 32×32 RGBA, f64 64×64): single
`spawner.png`, no `.mcmeta` (not animated), alpha spans 0–255 —
a cutout cage, not an opaque cube texture. Not yet bundled in
either pack's `tiles/` directory.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **1 state, no properties.** Dump: 26.1 block 198, state 3888;
  1.21.11 block 197, state 3687; identical row otherwise. All
  variation is block-entity data (`mob_spawner`), never state.
- **Static row**: hardness **5.0**, blast resistance **5.0**,
  stack 64, `filterLight` **1** (light passes almost
  unattenuated — the cage is mostly holes), emission 0,
  full-cube collision and outline in Java, non-flammable, does
  not catch fire from lava, note-block instrument **bass drum**,
  metal sound group (Java `block.metal.*`, pitch-shifted).
  Map colour not in the dump `[verify from generator data —
  do not guess a palette id]`.
- **Tool**: `mineable/pickaxe`; the dump's `harvestTools` lists
  all seven pickaxes (wooden through netherite, copper
  included), so any pickaxe mines at full speed — there is no
  tier gate above wooden. Clone trap in reverse: hardness 5.0
  with blast only 5.0 (not the 6.0 of iron-block-class rows),
  and the pickaxe matters for the *reward*, not a drop.
- **Drops nothing, ever** — `drops: []` in the dump, Silk Touch
  does **not** recover it (pinned negative; briefly true in
  Beta 1.9 pre4, removed pre5). Instead, breaking it **with a
  pickaxe drops 15–43 XP** (`15 + rand(15) + rand(15)`);
  breaking it with anything else drops nothing at all, XP
  included. Obtainable only via Creative inventory, pick-block,
  or `/give`; no recipe, no survival source for the block
  itself. A placed spawner defaults to **pig**.
- **Piston-immovable**: cannot be pushed or pulled
  (`PushReaction::Block`), like obsidian and the trial spawner.
- **Configuration**: using a **spawn egg** on it sets the mob
  type (renamed egg → named mobs `[verify]`). Full config in
  block-entity NBT, defaults in parentheses: `SpawnData`
  (entity template incl. equipment/attributes), `SpawnPotentials`
  (weighted list for multi-mob spawners), `SpawnCount` (**4**),
  `SpawnRange` (**4**), `Delay` (current countdown, initial
  **20**), `MinSpawnDelay` (**200**), `MaxSpawnDelay` (**800**),
  `MaxNearbyEntities` (**6**), `RequiredPlayerRange` (**16**).
  Commands can set all of these and spawn any entity type,
  including non-mobs; survival-relevant spawners use defaults.
- **Activation**: a non-Spectator player within a **spherical
  radius of 16 blocks from the block centre** (15.5 from the
  block surface). No line-of-sight requirement (unlike the
  trial spawner). Outside that radius the countdown simply
  does not run — it is not reset. Does not spawn on Peaceful
  for hostile mobs `[verify exact Peaceful interaction]` or
  with the `spawner_blocks_work` gamerule off `[verify name
  in 26.1]`.
- **Spawn cycle**: when the delay reaches zero it makes
  `SpawnCount` (**4**) attempts, then re-rolls the delay
  uniformly in **[200, 799] ticks** (10–39.95 s). Each attempt
  picks a random position: horizontal centre within
  `SpawnRange` (**4**) of the spawner centre, feet at the
  spawner's Y layer **−1, 0, or +1** — a nominal **9×3×9**
  volume, with the exact reachable volume mob-size-dependent
  (e.g. spider ≈9.4×2.9×9.4, silverfish ≈8.4×2.3×8.4).
  Attempts are independent: producing fewer than 4 is normal.
- **Per-attempt validity**: the mob must not collide with
  blocks/entities at the spot, and the mob's own spawn
  conditions apply **except** the solid-ground requirement —
  mobs can spawn mid-air. Light rules still apply per mob:
  most hostiles need block light **0** (one torch on the
  spawner disables a zombie/skeleton/spider spawner across the
  whole volume), blaze/silverfish need light **≤11**
  (disabling needs a 9-block luminance-15 pattern or equivalent),
  magma cubes ignore light entirely (disable by filling the
  volume). Biome is **not** checked for most mobs — a mooshroom
  spawner works in plains if mycelium is in range; a pig
  spawner still needs grass blocks under the spawn spots.
  Water/lava and other medium rules apply per mob as usual.
- **Nearby cap**: if **6 or more** entities of the same type
  are inside a **9×9×9** region around the spawner, the cycle
  produces nothing (and the delay re-rolls `[verify]`). The cap
  counts *any* same-type entities in the box, not only ones
  this spawner produced — farms work by moving mobs out of
  the box quickly. Spawned mobs despawn by the normal rules
  (unlike trial-spawner mobs, which never naturally despawn).
- **Natural generation** (the survival identity of the block):
  dungeon/monster room — zombie **50%**, skeleton **25%**,
  spider **25%**; mineshaft — cave spider; stronghold portal
  room — silverfish; nether fortress — blaze; woodland
  mansion (rare room) — spider; bastion remnant treasure —
  magma cube. Each generated spawner is preconfigured in its
  block entity; the block state is identical everywhere.
- **Presentation**: spinning miniature of the configured mob
  inside the cage, speeding up as the delay runs down (large
  mobs scaled to fit), flame/smoke particles while a player is
  in range. The miniature is a rendered entity model, not a
  texture; the cage texture alone reads as an empty cage.

## 2. ZaCraftntion current state

- Nothing exists: no state/item/tile, no block-entity store
  anywhere (`zc-world` columns hold sections + light only), no
  per-position persistent data in save v1 (`ZCSAVE01` palette
  keys + entities + command blocks only). Same architectural
  hole as chest/furnace/dispenser/trial spawner — this block
  is another consumer, not a new kind of problem.
- Entities: only Pig/Zombie/Villager (+ item drops, falling
  blocks). Of the natural spawner roster, zombie and pig
  (the placed default) exist; skeleton, spider, cave spider,
  silverfish, blaze, and magma cube do not. No spawn eggs, no
  equipment/attributes on mobs, no named-mob support.
- Behaviour cannot see entities at all: `BehaviorOutcome`
  (`crates/zc-behavior/src/lib.rs:224`) carries block edits,
  schedules, command triggers, falling-block spawns, and
  `(pos, item_key)` drops — no channel for "spawn mob X at
  pos", no player-presence/range query, no same-type nearby
  count. Natural surface spawning exists in `zc-entities`
  (`spawn_natural_around`, annulus + `spawn_surface` gate) but
  is surface/passive-oriented and not a per-mob spawn-rules
  table (no light-level, medium, or ground-block conditions
  per mob kind).
- No XP system at all (`grep -rni experience crates/` empty):
  the 15–43 XP pickaxe reward — the only survival payoff for
  breaking one — has nowhere to go. No gamerules, no
  difficulty/Peaceful setting, no particles, no audio.
- No structures: dungeons, mineshafts, strongholds, fortresses,
  mansions, and bastions do not generate; terrain has no
  structure placement system. So even a working spawner would
  be Creative/configured-only until structures land.
- Registry props can already express the static row:
  `BlockProps` has blast, push reaction, map colour, sound,
  tool tier + requires-correct-tool, drop, spawn_surface,
  sight_opaque. Two fields are missing for exactness:
  note-block `instrument` (shared gap, bass drum here) and any
  XP-on-break value (shared with ores/sculk). `filterLight 1`
  maps to light opacity 1; the cutout cage needs the Cutout
  render layer with occlusion **none** — cloning an opaque
  cube host would cull neighbours' faces and wrongly make it
  a redstone conductor, and cloning `glass_def` (opacity 0)
  would invert the light row. `spawn_surface` should be
  explicitly false `[verify: mobs do not spawn standing on a
  spawner in Minecraft — it is not a valid spawn floor]`.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| State/item/tile | 1 / 1 / 1 Faithful cutout | absent | XS data |
| Block entity (mob, potentials, delay, ranges) | full NBT config | no BE store at all | **architecture** |
| Activation (16-block sphere, non-Spectator) | yes | behaviour cannot see entities/players | architecture |
| Spawn cycle (4 attempts, 200–799 re-roll, 9×3×9) | yes | no mob-spawn channel in `BehaviorOutcome` | architecture |
| Per-mob spawn rules (light 0 / ≤11 / any, grass, medium, no ground rule) | per-mob table | surface annulus only, no rules table | medium |
| Nearby cap (≥6 same type in 9×9×9) | counts any same-type | no entity query from behaviour | architecture |
| Mob roster | zombie/skeleton/spider/cave spider/silverfish/blaze/magma cube + pig default | zombie + pig only | content, large |
| Break reward 15–43 XP with pickaxe, no drop ever | yes | no XP system; drop=None is representable | medium |
| Spawn-egg reconfiguration | use-on-block | no eggs, no use-on-block seam | medium |
| Natural generation (dungeon 50/25/25, mineshaft, stronghold, fortress, mansion, bastion) | 6 structures | no structures system | large |
| Static row (5.0/5.0, opacity 1, push Block, metal, bass drum) | yes | representable except instrument field | XS |
| Miniature mob render, particles, sounds | yes | no particles/audio/entity-in-block render | polish, deferred |

## 4. Dependency-ordered plan

1. **Block-entity store** (shared with chest/furnace/dispenser/
   trial spawner/vault/sign): plain-data per-position record,
   save v2 tagged section, replay-hash participation. The
   classic spawner is the *simplest* serious BE consumer
   (one mob template + a countdown + six numbers, no entity
   references, no player set) — a good proving case before
   the trial spawner's tracking machinery, if the owner wants
   a BE proving case that is not a container.
2. **Row**: 1 state, hardness/blast 5.0/5.0, any-pickaxe tool
   row with `drop = None`, light opacity 1, Cutout layer with
   occlusion none, `PushReaction::Block`, metal sound,
   `spawn_surface = false`, 1 Faithful tile in both packs,
   item stack 64. Inert until step 4 — label Creative-only,
   do not mark `--`. Pin tests: light passes with −1, neighbour
   faces not culled, piston cannot move it, Silk Touch (when
   it exists) still drops nothing.
3. **Behaviour↔entity seam** (shared with trial spawner,
   pressure plates, sculk): root-executor intent channel for
   mob spawns; player-presence query (position + gamemode);
   same-type count query in a box. Deterministic RNG from
   caller seed, as elsewhere — the delay re-roll and attempt
   positions must replay exactly.
4. **Spawner ticker** in `zc-behavior`: active only while a
   player is within 16 of centre; countdown in the BE;
   on zero, 4 attempts in the 9×3×9 volume with per-mob
   validity (collision, light rule, medium, ground-block
   rule, **no** solid-ground requirement), nearby-cap check
   (≥6 same type in 9×9×9 → produce nothing), delay re-roll
   [200, 799]. Acceptance tests: zombie spawner in darkness
   with a player at 15 blocks produces ≤4/cycle and stops at
   6 nearby; torch on top (light >0 everywhere) produces 0;
   player at 17 blocks freezes the countdown without resetting
   it; pig spawner needs grass in range; mobs spawn mid-air
   over a pit.
5. **Per-mob spawn-rules table** in `zc-entities`: light
   ceiling, medium, ground-block predicate, size — shared
   with natural spawning so the two systems cannot drift.
   Zombie (light 0) and pig (grass) are the interim proving
   pair; each new mob kind adds its row with its entity wave.
6. **XP core** (shared queue-jump question with ores/sculk/
   enchanting): orb entity or direct grant, level curve, HUD,
   save. Until then the pickaxe break reward is a named
   deferral, not silently zero — breaking a spawner for
   nothing is observably wrong to any survival player.
7. **Spawn eggs + use-on-block seam**: egg items per mob kind,
   use sets `SpawnData` (and name from renamed egg). Shares
   the seam with axe-strip/hoe-till/door-toggle work.
8. **Mob roster** for natural spawners: skeleton, spider,
   cave spider, silverfish, blaze, magma cube — each its own
   entity wave; zombie-only dungeon is the interim.
9. **Structures**: dungeon first (smallest: cobblestone room,
   spawner, 1–2 chests — but chests need the BE store too),
   then mineshaft/stronghold/fortress/mansion/bastion. Until
   then the block is Creative/configured-only.
10. **Presentation**: spinning miniature (needs entity models
    rendered in-block, scaled), flame/smoke particles, sounds
    — after the particle/audio engines exist.

## 5. Owner questions / uncertainties

- Land the inert 1-state row early for Creative building, or
  hold until the BE store exists so it never reads as done?
  (Recommendation: same as trial spawner — row is harmless if
  labelled; `--` only after steps 3–5 with tests, and the XP
  reward in step 6 is part of "like Minecraft" for this block
  specifically, since it is the block's only survival payoff.)
- Is the classic spawner the right BE-store proving case
  (simpler than trial spawner, no container GUI), or do
  chest/furnace come first because survival needs them sooner?
- Dungeon generation priority vs other structures — it is the
  smallest structure and the only early-game spawner source,
  but it drags in chests + loot tables.
- `[verify]` items flagged inline: map colour id, Peaceful /
  gamerule interaction and exact gamerule name in 26.1,
  delay re-roll when the nearby cap blocks a cycle, renamed-
  egg naming, `spawn_surface` exactness. Pin from generator
  data/decompiled source when implementing, do not guess.
