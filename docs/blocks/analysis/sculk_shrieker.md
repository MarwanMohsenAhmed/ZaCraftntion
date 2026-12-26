# sculk_shrieker — deep analysis

Block: `minecraft:sculk_shrieker`. ZaCraftntion: **absent
entirely** — no state, item, tile, recipe, or behaviour arm
names it (`grep -ri "shrieker|warden|vibration|darkness"
crates/` is empty; only the BLOCK-LIST entry exists, next to
its equally absent siblings sensor / calibrated sensor / vein /
catalyst; plain `sculk` landed as state 821). Allocation
needed, counts only, no ids claimed: **8 states / 1 item /
5 tiles** + a block entity. Faithful tiles verified present in
both local clones (f32 + f64): `sculk_shrieker_side`,
`sculk_shrieker_top`, `sculk_shrieker_bottom`,
`sculk_shrieker_inner_top`, `sculk_shrieker_can_summon_inner_top`
— the two inner-top tiles are 10-frame animated strips
(32×320 at 32x) and must be cropped to frame 1 like
prismarine/sculk until animated textures exist.

Headline: this is not a cube with a sound. It is the alarm
half of the deep-dark stealth system — a block entity that
listens (via sensors) for player-caused vibrations, shrieks
for exactly 90 ticks, drives a **per-player warning level**
stored on the player (not the block), inflicts Darkness, and
at warning 4 attempts to summon a **warden**. Every one of
those nouns — vibration, warning level, Darkness, warden,
block entity — is absent from the tree. An inert cube row
would fake parity and, worse, would have to guess the
`can_summon` placement rule that is the block's whole
identity: the same item places a harmless decoration or
(naturally generated only) a warden alarm, and mining
permanently strips the dangerous form.

Target baseline: local structured dump, Minecraft 26.1,
cross-checked against 1.21.11; identical rows for this block.
Behaviour numbers from the Minecraft Wiki; constants flagged
`[verify]` need decompiled/generator confirmation before
implementing, not wiki prose.

## Minecraft spec (26.1, dump-verified)

- **8 states**: `can_summon` (bool) × `shrieking` (bool) ×
  `waterlogged` (bool). Dump: 26.1 block 1006, states
  25301–25308, default 25308; 1.21.11 block 1004, states
  25099–25106, default 25106. Identical in both versions.
  Default is `can_summon=false, shrieking=false,
  waterlogged=false` `[verify default-state decode — the
  dump's max-id default implies reverse bool ordering]`.
  Item id 433 (26.1), stack 64.
- **Static row**: hardness 3.0, blast resistance 3.0,
  `filterLight` 1 (not 15 — shape-based light occlusion;
  JE "not transparent", BE transparent — clone trap),
  `emitLight` 0 in every state (the glowing souls are
  texture/particles, not light), non-flammable, does not
  catch fire from lava, waterloggable, map colour 29
  COLOR_BLACK, note-block instrument harp (default),
  dedicated `sculk_shrieker` sound type.
- **Shape**: custom voxel shape with a named `TOP_Y` constant
  and shape-based light occlusion in the Mojang class
  (`SculkShriekerBlock extends BaseEntityBlock implements
  SimpleWaterloggedBlock, BucketPickup`); exact collision /
  outline / occlusion extents `[verify Mojang model]` — do
  not assume a full cube from the dump's `boundingBox:
  "block"`. The model is multi-element (base, corner
  tendrils, recessed inner top whose texture differs by
  `can_summon`), so a single stretched inset box would be
  the lever/candle fake-parity class.
- **Tool / drops**: `mineable/hoe`, hoe-fastest, **no harvest
  gate** — any tool or hand breaks it (hand 4.5 s, wooden
  hoe 2.25 s, diamond hoe 0.6 s). Drops: **itself only with
  Silk Touch; otherwise 5 XP and no item**. Fortune does not
  raise the XP `[verify]`. Dump `drops: []` hides both
  branches — do not land `drop = None` *or* guaranteed
  self-drop. Explosion loot `[verify]`.
- **Pistons**: cannot be moved by pistons or sticky pistons
  (push reaction Block — pin it; a default Normal clone
  would let players relocate a live alarm).
- **No recipe, no compost, no fuel.** Renewable only in the
  harmless form (catalyst growth, below); the
  warden-summoning form is non-renewable.

## Identity: activation → warning → Darkness → warden

### The can_summon split (the identity)

- Naturally generated shriekers (deep dark, much commoner in
  ancient cities) have `can_summon=true`: they inflict
  Darkness and can summon wardens.
- Player-placed and catalyst-grown shriekers have
  `can_summon=false` forever: they still shriek (sound +
  particles, observer-detectable) but never inflict Darkness,
  never raise warning, never summon. The inner-top texture
  differs (dimmer souls, opposite spin) so the two forms are
  visually distinguishable — both tiles must land, selected
  by state, or the player cannot tell a live alarm from a
  decoration.
- Mining destroys the dangerous form permanently: even Silk
  Touch drops an item that places back as `can_summon=false`.
  There is no way to move a live shrieker. This is a
  placement-rule + loot-rule pair, not a data row.

### Activation (only players, two routes)

1. **Stepping on it**: a player standing on the black centre
   of the top activates it, even while sneaking. Non-player
   entities never trigger it. This needs an entity-standing /
   step-on seam with a centre-region test — behaviour
   currently cannot see entities at all (shared with pressure
   plates, big dripleaf, magma/honey standing queries).
2. **Via sculk sensor**: a sensor triggered within an
   8-block spherical radius activates it, **only if the
   vibration was player-caused** (this player-only filter is
   its redstone use), and not if the straight line
   sensor→shrieker passes through wool (vibration occlusion).
   Direct vibrations do not trigger it; amethyst-block
   re-emission can relay a player vibration to a distant
   shrieker. Minecart-riding vibrations are a pinned negative
   (passing in a minecart, even through tripwire, does not
   trigger). Works waterlogged on both ends.

Either route sets `shrieking=true` for **exactly 90 ticks**
(4.5 s), with shriek particles and the shriek sound; an
observer watching it pulses on the state change (the
player-only redstone filter build). No sensor responds to
the shriek itself — shriekers cannot chain-relay vibrations.

### Warning level (per-player state, not block state)

- Each activation of a `can_summon=true` shrieker adds 1 to
  the **activating player's** warning level (0–4). Four
  different shriekers count the same as one shrieker four
  times. Multiplayer blame: other players within 16 blocks
  are also blamed — all blamed players' levels are set to
  (highest among them + 1) and their decay timers reset
  `[verify exact blame radius/rounding]`.
- Decay: −1 per 10 minutes (12,000 ticks) without an
  activation. Level caps at 4 and **does not reset after a
  warden spawns** — a fifth activation can summon another.
- **Cooldown**: 10 s per player after triggering a natural
  shrieker (includes the 4.5 s shriek, so 5.5 s of quiet
  after it ends); during cooldown that player cannot trigger
  any shrieker. Placed/catalyst shriekers have no such
  cooldown `[verify]`.
- Warning subtitles escalate per level ("Warden approaches"
  → "Warden takes notice angrily"); audio/subtitle system
  absent here, Mojang samples must not be bundled.

### Payoff at shriek end

- **Darkness**: all Survival/Adventure players within 40
  blocks get Darkness for 12 s — but only if the triggering
  player is still in range when the shriek ends; if they
  fled out of range, nobody gets Darkness (warning still
  increments). Needs a status-effect system (none exists)
  plus the Darkness rendering/vignette behaviour.
- **Warden summon**: at warning level 4, when the shriek
  ends the shrieker makes up to 20 spawn attempts in an
  11×13×11 box centred on itself, highest available position,
  only if no other warden is within 24 blocks; total failure
  plays a roar instead. **Breaking the shrieker mid-shriek
  forces the spawn attempt immediately** — the break path
  must consult the block entity, not just drop loot.
- Peaceful difficulty or the `spawn_wardens` gamerule off:
  natural shriekers behave as placed ones (shriek only, no
  cooldown/warning/Darkness/summon). No difficulty or
  gamerule system exists here.

### Source / renewal

- Deep dark biome (infrequent) and ancient cities (common),
  `can_summon=true`. No deep dark, no structures here.
- Sculk catalyst: 1% chance to grow a shrieker on top of a
  sculk block during spread — always `can_summon=false`.
  Catalyst itself is absent (see `sculk.md` for the spread
  loop); this is the renewable-but-harmless route.
- Creative/`/give` item places `can_summon=false`.

## Current behaviour in ZaCraftntion

- Absent entirely: no states in the 900-state registry, no
  item row, none of the 5 tiles in either bundled pack, no
  props arm. Sibling state: only plain `sculk` (821, tile
  348, drop `None`, XP payout also missing) exists;
  sensor/calibrated/vein/catalyst all absent, so even the
  activation input (sensor) has no producer.
- **No vibration/game-event system**: nothing emits, travels,
  occludes (wool), or receives vibrations; no frequencies,
  no player-caused attribution, no amethyst re-emission.
  This is the shared prerequisite for the whole sculk
  sensor family, not a shrieker-local feature.
- **No block-entity store**: the Mojang block is a
  `BaseEntityBlock` with a ticker (shriek timing, end-of-
  shriek payoff, break-mid-shriek summon). Scheduled ticks
  exist (`zc-behavior` schedule requests, `zc-sim` queue),
  but there is no per-position BE data, no active-BE tick
  set, and behaviour cannot see entities or the player.
- **No per-player persistent state seam**: warning level +
  decay timer + cooldown must live on the player and survive
  save/load; `zc-save` has a `PlayerSave` (position, health,
  hotbar, fly) with no warning/effect fields, and there is
  no status-effect system for Darkness (or anything else).
- **No warden**: `EntityKind` is Pig/Zombie/Villager/
  ItemDrop/FallingBlock. No warden entity, emergence,
  vibration-based AI, sonic boom, or spawn-attempt logic;
  no difficulty/gamerule switches to gate it.
- **No XP system**: the 5-XP non-Silk payout (and sculk's
  1 XP) has nowhere to go; no Silk Touch/enchantment
  context for the self-drop branch. Landing the row today
  with either drop choice teaches a wrong economy.
- **Geometry**: `BlockShape` is Empty/FullCube/Slab/NonFull/
  Cross with single-box `non_full_extents` duplicated in
  meshing and physics (8/16 fallback). The multi-element
  model + `can_summon` inner-top swap + animated strip
  cannot be expressed; a stretched inset box repeats the
  defect class already flagged for lever/candle.
- **Waterlogged** half of the states rides the undecided
  project-wide waterlogging convention (append-only
  allocation bet shared with stairs/door/rail/sign families).

## Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Row | 8 states, 3.0/3.0, hoe no gate, map 29, harp | absent | M |
| can_summon split | natural=true; placed/catalyst/mined=false forever, texture differs | no placement/loot rule, no states | H |
| Activation | step-on-centre (even sneaking) or player-caused sensor vibration ≤8, wool-occluded | no standing seam, no vibrations, no sensor | H |
| Shriek | 90 ticks, particles/sound, observer pulse | no BE/ticker, no particles/audio, observer absent | H |
| Warning level | per-player 0–4, blame ≤16, decay 12,000 t, 10 s cooldown, no reset | no player state, no save fields | H |
| Darkness | 12 s, Survival/Adventure ≤40, trigger-player-in-range condition | no status effects | H |
| Warden | ≤20 attempts, 11×13×11, none within 24, break-mid-shriek forces attempt | no warden entity/AI | H |
| Drops | Silk → self (defused); else 5 XP, no item | no XP, no enchantments | M |
| Piston | immovable (Block) | would clone Normal if row landed naively | M |
| Model/light | multi-element, filterLight 1 shape occlusion, animated inner top | single-box extents, no animation | M |
| Source | deep dark / ancient cities; catalyst 1% harmless | no biome/structures/catalyst | H |
| Gates | Peaceful / `spawn_wardens` gamerule defuse natural form | no difficulty/gamerules | L |

## Plan (dependency-ordered)

1. **Decide allocation first** (owner): 8 states incl.
   waterlogged now vs 4 dry states; inert row now (labelled
   creative-only, `can_summon` placement always false, drop
   choice labelled deviation) vs hold until the family wave.
   Do not land a self-dropping cube silently — it inverts
   both the loot and the defuse-on-mine identity.
2. **Static row + model**: 8 states, props (3.0/3.0, hoe, no
   gate, map 29, push Block, filterLight 1), 5 tiles with
   inner-top selected by `can_summon` (animated strips
   cropped), multi-box geometry in the shared custom-model
   wave with verified extents; pin tests for gate absence,
   push Block, and the two inner-top tiles.
3. **Block-entity store + ticker** (shared with
   furnace/chest/jukebox): shrieking timer, end-of-shriek
   payoff hook, break-mid-shriek interception. Scheduled
   ticks alone cannot carry the triggering-player reference.
4. **Vibration system + sculk sensor family**: game events
   with source attribution (player-caused flag), travel,
   wool occlusion, sensor receive → shrieker activation
   within 8; amethyst re-emission; minecart negatives.
   Step-on-centre activation rides the entity-standing seam
   (pressure-plate/big-dripleaf wave).
5. **Per-player warning state**: level + decay timer +
   cooldown on the player, blame rule, save-format fields,
   Peaceful/`spawn_wardens` gates; Darkness via the
   status-effect system with the in-range condition.
6. **Warden**: entity + emergence + spawn-attempt solver
   (20 tries, 11×13×11, 24-block exclusion, roar on
   failure), then its AI as its own programme — the
   shrieker is only its summoner.
7. **XP + Silk Touch** payout branches; catalyst growth
   (1%, defused) with the catalyst wave; deep dark +
   ancient city generation last (the only `can_summon=true`
   source).

## Owner questions

- Inert row now vs hold for the vibration/sensor family
  wave? Recommendation: hold behaviour, but if a row lands
  for creative completeness it must place defused, drop
  nothing (XP labelled missing), and never claim `--`.
- Waterlogged allocation: 8 states now (append-only bet) or
  4 dry states until the convention is decided?
- `--` criteria: recommended held until activation (both
  routes) + warning/Darkness + warden summon + defuse rules
  work end-to-end; anything less is a decoration, not a
  shrieker.
- Queue order: does the vibration system (sensor family)
  jump ahead of other system waves (furnace/BE, multi-box
  models), given it also gates the warden and deep dark?
