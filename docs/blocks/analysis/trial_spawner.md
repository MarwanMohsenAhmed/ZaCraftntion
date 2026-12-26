# Trial Spawner — deep analysis

Block: `minecraft:trial_spawner`. ZaCraftntion: **absent
entirely** — no state, item, tile, behaviour arm, or block entity
names it (`grep trial crates/` is empty; only the BLOCK-LIST line
exists). Allocation needed, counts only, no ids claimed:
**12 states / 1 item / 11 tiles**, plus a block entity — this is
not a cube row, it is a per-position state machine with mob
tracking, loot ejection, and a 30-minute persistent cooldown.
Landing an inert 50-hardness cube would fake parity in exactly
the way the candle/lever approximations did, except worse: the
block's entire identity is behaviour. Faithful tiles verified
present in both local clones (f32 + f64):
`trial_spawner_bottom`, `side_{active,inactive}{,_ominous}`,
`top_{active,inactive,ejecting_reward}{,_ominous}` — 11 tiles.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **12 states**: `ominous` (bool) × `trial_spawner_state`
  (enum: `inactive`, `waiting_for_players`, `active`,
  `waiting_for_reward_ejection`, `ejecting_reward`,
  `cooldown`). Dump: 26.1 block 1157, states 29657–29668,
  default 29663 (`ominous=false, inactive`); 1.21.11 block 1155,
  identical row. The state property is *written by the block
  entity*, not by placement — a placed spawner starts `inactive`
  because no mob is configured in it.
- **Static row**: hardness 50.0, blast resistance 50.0, stack 64,
  `filterLight` 1 (partially transparent — light passes almost
  unattenuated, unlike an opaque cube), full-cube collision,
  non-flammable, does not catch fire from lava, map colour
  **11 STONE**, note-block instrument bass drum, dedicated
  `trial_spawner` sound type.
- **No tool works on it**: material `default`, no
  `harvestTools` in the dump, no `mineable/*` tag. Breaking
  takes **75.05 s by hand and with every tool** — no pickaxe
  accelerates it (clone trap: it looks like a stone/metal block
  but is in the obsidian-class "tool does nothing" family,
  without obsidian's diamond gate). **Drops nothing when
  destroyed**, ever, including Silk Touch. Obtainable only via
  Creative inventory, pick-block, or commands; there is no
  recipe and no survival source for the block itself.
- **Piston-immovable**: cannot be pushed or pulled
  (`PushReaction::Block`), like obsidian/crying obsidian.
- **Emission is state-driven**: `inactive`/`cooldown` emit 0,
  `waiting_for_players` emits **4**, `active` (and reward
  states `[verify]`) emits **8**. The dump's `emitLight: 0` is
  only the default state — per-state emission must be data on
  each of the 12 states, not one row value.
- **Activation**: required player range **14 blocks**,
  centre-to-centre, Survival/Adventure players only, with
  direct line of sight that cannot pass through a block's
  *visual* box (differs from mob-AI LOS, which tests collision
  boxes; invisible players still count). Once active it keeps
  spawning with no range/LOS requirement. Does not activate on
  Peaceful or with `spawn_mobs`/`spawner_blocks_work` gamerules
  off. Ambient light level is irrelevant (no darkness rule —
  unlike natural spawning and the monster spawner).
- **Spawning values** (configurable in block-entity data;
  defaults differ by origin):
  | Type | Interval | Total (base/+player) | Simultaneous (base/+player) |
  |---|---|---|---|
  | Manually placed (default) | 40 ticks | 6 / +2 | 2 / +1 |
  | Trial-chamber, most mobs | 20 ticks | 6 / +2 | 3 / +0.5 |
  | Breeze | 20 ticks | 2 / +1 | 1 / +0.5 |
  | Baby zombie | 20 ticks | 6 / +2 | 2 / +0.5 |
  | Slow (chamber_8/encounter_4) | 160 ticks | 6 / +2 | 4 / +2 |
  Fractional simultaneous values floor against the live count
  `[verify exact rounding]`. Counts only ever scale **up** as
  more players are detected; leaving range never scales them
  back down. Failed spawn attempts retry after one interval.
- **Spawn positions**: line-of-sight to the spawner inside a
  **4-block spherical radius**, standard mob-spawn validity
  (no block collision, water mobs in water, etc.). Spawned mobs
  **never naturally despawn**. The spawner does not count live
  mobs in unloaded chunks toward the simultaneous cap (they can
  accumulate), but death detection for the total count works
  even unloaded — an asymmetry that must be modelled, not
  approximated away.
- **Defeat conditions**: a spawned mob counts as defeated when
  killed, when it enters a block (silverfish), changes
  dimension, moves **>47 blocks** from the spawner, or
  transforms into another entity (charged creeper excepted — it
  must still be killed). Death-spawned children (slime splits)
  do not need defeating.
- **Reward ejection**: after the last mob is defeated, wait
  **40 ticks**, then eject one reward stack **every 30 ticks,
  once per detected player**. One shared roll decides the
  class: **50% trial key for every player**, otherwise each
  player gets an individual roll from the consumables pool
  (bread 1–3 w3, cooked chicken w3, baked potato 1–3 w2,
  regeneration potion w1, swiftness potion w1; key w10/20).
  Items eject upward out of the top face as item entities.
- **Cooldown**: **36,000 ticks (30 min)**, and the timer runs
  **even while the chunk is unloaded** — this forces either a
  world-time deadline stored in the block entity or an
  unload-catch-up computation; a per-tick decrement in a loaded
  -only active set is observably wrong.
- **Ominous conversion**: a player with Bad Omen in range+LOS
  gains Trial Omen (15 min per Bad Omen level); any spawner
  that sees a Trial-Omen player converts to `ominous=true`,
  **despawning its current mobs and skipping any remaining
  cooldown** (unless it was already ominous). Ominous spawners
  from natural chambers spawn equipped mobs (helmet+chestplate,
  each 50% missing, Fire/Projectile/Protection IV `[verify]`;
  melee/ranged weapons with enchantments) or **double total
  mobs** for mobs that cannot wear equipment (spiders,
  silverfish, slimes, breezes). Every **8 seconds** (160 ticks)
  while a player is in range it spawns an ominous item spawner
  above a player or one of its mobs within 14 blocks, which
  displays a projectile 3–6 s then fires it downward; the two
  projectile types (one lingering potion from
  wind-charged/oozing/weaving/infested/strength/speed/
  slow-falling, one arrow/fire-charge/wind-charge) are fixed
  per spawner by position+seed. Ominous reward roll: **30%
  ominous trial key for all players**, else better consumables.
  After cooldown completes it reverts to non-ominous.
  Player-placed spawners keep normal loot even when ominous.
- **Configuration**: spawn egg use sets the mob type (renamed
  egg → named mobs). Natural chamber spawners are preconfigured
  per room category (melee zombie/husk/spider, small-melee
  slime/cave-spider/silverfish/baby-zombie, ranged
  skeleton/stray/bogged, breeze), one mob chosen per category
  per chamber. Full config (mob, counts, intervals, loot
  tables, ominous variants) lives in block-entity NBT.
- **Presentation**: spinning miniature of the configured mob
  inside the cage, spark burst on activation, smoke/flame
  particles while active (soul flame when ominous), shutter
  open/close, detect/spawn/eject/ambient sounds. The mob
  miniature is a rendered entity model, not a texture.

## 2. ZaCraftntion current state

- Nothing exists: no states/item/tiles, no block-entity store
  anywhere (`zc-world` columns hold sections + light only), no
  per-position persistent data in save v1 (`ZCSAVE01` palette
  keys + entities + command blocks only).
- Entities: only Pig/Zombie/Villager (+ item drops, falling
  blocks). Of the chamber roster, exactly one mob (zombie)
  exists; no skeleton/bogged/stray/spider/slime/breeze/husk/
  silverfish, no equipment/enchantments on mobs, no status
  effects (Bad Omen/Trial Omen/potions), no projectiles.
- Behaviour: `BehaviorOutcome` can emit block edits, schedules,
  falling spawns, and `(pos, item_key)` drops — no channel for
  "spawn mob X at pos with spawner tag", no entity-death
  subscription back into behaviour, no player-presence query
  (behaviour cannot see entities at all today).
- No structures: trial chambers do not generate; terrain has no
  deepslate-layer structure placement, no jigsaw/template
  system. No vault, no trial/ominous keys, no loot-table
  engine (loot is hand-armed `resolve_loot`), no gamerules, no
  difficulty setting, no particles, no audio.
- Items: bread exists; trial key, ominous trial key, cooked
  chicken, baked potato, and potions do not.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/item/tiles | 12 / 1 / 11 Faithful | absent | XS data |
| Block entity (config, timers, detected players, live-mob set) | full NBT | no BE store at all | **architecture** |
| Activation (14 + visual-box LOS, gamemode) | yes | no entity visibility in behaviour | architecture |
| Mob roster + equipment/effects | 10+ chamber mobs | zombie only | content, large |
| Spawn/defeat tracking incl. unloaded asymmetry, 47-block rule | yes | no spawn channel, no death events | architecture |
| Reward ejection + loot tables + keys | 50%/30% shared roll | no loot engine, keys absent | medium |
| Cooldown 36,000 ticks incl. unloaded | deadline-based | no BE, no world-time deadline | architecture |
| Ominous conversion + item spawners + projectiles | yes | no effects/projectiles | large |
| Trial chambers generation | jigsaw structure | no structures system | large |
| Emission 0/4/8 by state, filterLight 1, push Block, no-drop, 75 s break | yes | representable in props once rows land | XS |
| Miniature mob render, particles, sounds | yes | no particles/audio/entity-in-block render | polish, deferred |

## 4. Dependency-ordered plan

1. **Block-entity store** (shared with chest/furnace/dispenser/
   vault/sign): plain-data per-position record in `zc-world` or
   a sibling store owned by the root executor, save v2 tagged
   section, replay-hash participation. Trial spawner is the
   hardest BE consumer (timers + entity references + player
   set); designing the store against it avoids a second redesign.
2. **Rows**: 12 states with per-state emission (0/4/8),
   `filterLight` opacity 1, hardness/blast 50, no effective
   tool, `drop = None`, `PushReaction::Block`, map 11, 11
   Faithful tiles, item stack 64. Inert until step 3 — label
   Creative-only, do not mark `--`.
3. **Behaviour↔entity seam**: root-executor intent channel for
   mob spawns tagged with spawner position; entity death/
   transform/despawn events routed back; player presence +
   gamemode query; visual-box LOS raycast. Deterministic RNG
   from caller seed, as elsewhere.
4. **Spawner state machine** in `zc-behavior`: inactive →
   waiting → active → waiting_for_reward_ejection → ejecting →
   cooldown, with the pinned constants above (14, 40/20/160,
   6/+2, simultaneous table, 4-radius, 47, 40+30 ejection,
   36,000 deadline cooldown). Acceptance tests: solo default
   spawner spawns exactly 6, never >2 alive; second player
   raises totals and they never shrink; reward class roll is
   shared, consumable rolls are per-player; cooldown survives
   save/load and unload.
5. **Loot**: trial/ominous keys + consumable items + a minimal
   weighted loot-table type (shared with vault/chests) instead
   of another hand-armed match.
6. **Mob roster** for chambers (skeleton family, spider family,
   slime, husk, silverfish, breeze) — each its own entity wave;
   zombie-only spawner is the interim proving case.
7. **Ominous**: status effects (Bad Omen/Trial Omen), equipment
   + enchantments on mobs, ominous item spawner entity +
   projectiles + lingering potions. Largest single chunk;
   separable from the normal spawner.
8. **Trial chambers** structure generation (templates/jigsaw,
   deepslate layer, per-category mob selection, vault pairing).
   Until then the block is Creative/configured-only, which is
   also true of a manually placed spawner in Minecraft minus
   the chamber loot identity.
9. **Presentation**: miniature mob, particles, sounds — after
   the particle/audio engines exist; shutter/state textures
   already cover the readable state.

## 5. Owner questions / uncertainties

- Land the inert 12-state row early for Creative building, or
  hold until the BE store exists so it never reads as done?
  (Recommendation: hold behaviour claims, row is harmless if
  labelled; `--` only after steps 3–5 with tests.)
- Is trial-chamber generation in scope before other structures
  (villages, strongholds), given it also gates vault/heavy-core/
  mace/breeze content?
- `[verify]` items flagged inline: reward-state emission,
  fractional simultaneous rounding, ominous armour enchantment
  set, exact ominous consumables table — pin from generator
  data/decompiled source when implementing, do not guess.
- Multiplayer is assumed single-player today; detected-player
  scaling should still be modelled as a set so it does not need
  redesign later.
