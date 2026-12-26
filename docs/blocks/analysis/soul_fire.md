# Soul Fire — deep analysis

Status: studied 2026-12-26. Soul fire is **absent** from ZaCraftntion
(registry 927 states, 454 tiles, 518/1168 studied at analysis time). This
document is analysis only: no IDs allocated, no code, no BLOCK-LIST mark,
no `--`.

Target edition: **Java Edition**. Bedrock differences (obtainable item via
inventory editing, `/setblock` on any support) are out of scope.

Sources:

- Minecraft Wiki, "Soul Fire": <https://minecraft.wiki/w/Soul_Fire>
- Sibling analysis `docs/blocks/analysis/fire.md` (the 512-state fire
  system; this document covers only what differs — read that first)
- Local PrismarineJS `minecraft-data` dumps, 1.21.11 and 26.1
  (`~/workspace/minecraft-data-ref/data/pc/*/blocks.json`)
- Faithful sparse clones `~/workspace/faithful-ref/f32|f64`
- Current ZaCraftntion code: `zc-registry`, `zc-behavior`, `zc-sim`,
  `zc-entities`, `zc-meshing`, `zc-render`, `zc-items`, `zc-terrain`.

## Verdict

Soul fire is the **cheap sibling** of fire: exactly **1 state**, no age, no
side booleans, no scheduled-tick engine, no spread, no burnout. It is a
support-gated, eternal, double-damage flame that exists only on soul sand
or soul soil. Almost everything expensive in `fire.md` (512-state encoding,
spread algorithm, RNG threading, environment context, gamerule radius)
does **not** apply here.

What still blocks it is the shared substrate, not soul fire itself: there
is no ignition entry point (no flint and steel, no fire charge, no
use-on-block seam), no entity burning model (`fire_ticks`, damage-immunity
window, in-fire overlap query), no animated flame rendering, and no
immediate neighbour-update seam for the support-loss pop. Landing an inert
emissive cross now would fake the identity (a harmless blue decoration
players can walk through) — but unlike fire, the honest wave here is
small: 1 state + support pop + damage + ignition branch, and it can land
**before** the full fire engine, provided the ignition seam branches on
support from day one.

## 1. Minecraft specification

### 1.1 Identity and static properties

| Property | Java Edition soul fire |
|---|---|
| Block states | **1** (no properties at all) |
| Dump identity | 1.21.11 block 196, state 3686; 26.1 block 197, state 3887; identical both versions |
| Hardness / blast resistance | 0 / 0 |
| Light emission | **10** (normal fire: 15) |
| Opacity | Transparent, `filterLight = 0` |
| Collision | None (empty bounding box in dump) |
| Targeting | Targetable — punching extinguishes it instantly, any tool, no durability loss, drops nothing |
| Map colour | **17 COLOR_LIGHT_BLUE** (normal fire: 4 FIRE) |
| Sound | Wool sound type `[verify — assumed same as fire]`; ambient crackle + extinguish fizz shared with fire |
| Item form | **None in Java** — unobtainable, no `/give`; dump `drops: []`, no item row |
| Flammable / catches from lava | No / No |
| Push reaction | Destroy `[verify — assumed same as fire]` |
| Replaceable | Yes — placing a block into it replaces/extinguishes it `[verify]` |

Allocation when landed: **1 state / 0 items / 2 tiles** (animated, §1.5).

### 1.2 Support rule — the whole identity

Soul fire can exist **only** with soul sand or soul soil directly below.
That is the entire survival condition:

- Igniting soul sand/soil (flint and steel, fire charge, explosion fire
  such as bed/ghast fireball) creates soul fire instead of normal fire.
  The ignition entry point must branch on the support block; there is no
  player-facing choice.
- It **never spreads**, never burns out neighbouring blocks, never ages,
  and never extinguishes on its own — no rain death, no age-15 death, no
  fuel requirement. Adjacent flammable blocks are completely safe next to
  it (this is its main survival use: a permanent, spread-proof light/trap).
- It is removed only by: punching it, replacing it, water contact
  `[verify flowing-water replacement]`, or a block update finding the
  block below is no longer soul sand/soil. In Java even `/setblock
  soul_fire` on another support does not stick.
- No side attachment: unlike fire's five derived booleans, soul fire
  renders only as the floor flame. It cannot hang under a block or cling
  to a wall.

Clone traps pinned against the fire sibling: 1 state not 512; emission 10
not 15; map 17 not 4; damage 2 not 1 (§1.3); no spread/burnout/age/rain
rules at all; support is a two-block whitelist below, not fire's
"solid top OR any flammable neighbour" and not the dimension infiniburn
tag (normal fire on netherrack/magma is eternal-but-spreading; soul fire
is eternal-and-inert — do not merge the two mechanisms).

### 1.3 Entity damage and burning

- Inside the block: **2 HP damage attempt per tick**, reduced by the
  10-tick damage-immunity window to an effective **2 HP per half second**
  — exactly double normal fire. Fire Resistance negates it (Fire
  Protection ≥ 7 total is marked Bedrock-only on the Wiki; Java threshold
  `[verify]`, same open item as `fire.md` §6).
- Lingering burn after leaving is the **same** as normal fire: shared
  `fire_ticks` counter, 1 HP per second while `fire_ticks > 0`, player
  −20 grace, mob 160. Soul fire does not make the lingering phase hotter;
  only in-block contact is doubled. One burning model serves both blocks
  (plus lava), with in-block damage rate as the per-block parameter
  (fire 1, soul fire 2, soul campfire 2).
- Item drops in soul fire burn up like in fire (netherite-family and
  ancient debris immune) `[verify — assumed shared]`.
- Fire-immune kinds (most Nether mobs; exceptions skeleton, enderman,
  piglin, piglin brute, hoglin) are immune to soul fire too.
- **Piglins are repelled by soul fire** (piglin brutes are not) — same
  repulsion family as soul torch/lantern/campfire. Repulsion radius/mechanism
  `[verify against piglin AI when that kind exists]`; no piglin kind exists
  in tree today, so this is a recorded consumer, not a blocker.

### 1.4 Generation

Soul fire generates naturally only in the soul sand valley biome, and
exclusively **on soul soil** — never on soul sand, not even in the same
biome or the nether wastes. ZaCraftntion has no Nether, no soul sand
valley, and no soul-block generation at all (`zc-terrain` biomes are
Ocean/Plains/Forest/Desert/RockyHills), so generation is a named deferral
behind dimensions; survival access meanwhile is ignition on soul
sand/soil the player placed — which itself has no survival source until
the Nether exists. Record honestly: creative-fed until dimensions land.

### 1.5 Rendering and sound

- Two animated textures `soul_fire_0` / `soul_fire_1`, verified in both
  Faithful clones: f32 strips are 32×1024 (32 frames), f64 64×2048.
  `soul_fire_0.png.mcmeta` rotates frame order by 16 (frames 16–31 then
  0–15), exactly like `fire_0`; `soul_fire_1` is plain sequential. Honour
  the `.mcmeta` order or the two layers play half a cycle out of phase.
  Neither tile is bundled in the packs yet (only `soul_sand`/`soul_soil`
  tiles are).
- Model: floor flame quads only (no side/up quads — no state booleans),
  cutout, full-bright. Same animated-tile strategy question as fire
  (shader time uniform vs static first frame); decide once for fire, soul
  fire, water, lava. A static first-frame crop is the established interim
  (prismarine/magma/sea lantern precedent) but a frozen flame reads worse
  than a frozen prismarine — owner call, §5.
- Particles: smoke + embers like fire, turquoise tint. No particle system
  exists; deferred with fire's.
- Sounds: ambient crackle, extinguish fizz — shared identifiers with fire,
  no audio system exists; record, don't synthesise.

## 2. What ZaCraftntion has today

- **Supports landed:** `zc:soul_sand` (state 675) and `zc:soul_soil`
  (state 827), both 0.5/0.5, map 26, Sand sound, Faithful tiles bundled.
  The two-block whitelist can be expressed against existing keys today.
  (Soul sand's slowdown/sink physics is separately deferred; irrelevant
  here except that soul fire must not inherit it.)
- **No fire of any kind:** no `zc:fire`, no `zc:soul_fire`, nothing in
  `zc-behavior` ticks, spreads, or damages by flame. `BlockProps`
  ignite/burn odds exist as fuel data with no reader.
- **No ignition path:** no flint and steel item, no fire charge item
  (flint and iron ingot items exist; blaze powder/gunpowder do not), and
  `zc-sim` interaction is break/place/lever-toggle only — no generic
  use-on-block action with clicked face, durability/consumption, or
  refusal rules. This seam is shared with bone meal/brush/hoe/waxing;
  soul fire is one of its cheapest proving cases because validity is a
  two-key whitelist.
- **No burning model:** `zc-entities` `DamageSource` has
  Attack/Fall/Lava/Void/Generic — no Fire variant; no `fire_ticks` field,
  no damage-immunity window (hurt flash is visual), lava damage is
  1 HP/tick in entities vs 4 HP/10 ticks viewer-side (two models already
  disagree; `fire.md` §2.3). No in-fire overlap query
  (`query_aabb_medium` covers water/lava only).
- **No support-pop seam:** `neighbor_changed` in `zc-behavior` only
  schedules; soul fire needs same-tick removal when its support is
  removed/replaced, or it floats and damages for a tick (observable-wrong,
  same immediate-update seam sponge/dispenser/note-block/fire demand).
  A delay-1 scheduled pop is a recordable deviation, cheaper here than
  for fire because there is no flame-quad-on-removed-wall case.
- **Meshing:** `BlockShape::Cross` is the closest precedent but soul fire
  is floor quads, full-bright, animated; targetable-but-no-collision
  needs the cobweb precedent (outline yes, `has_collision = false`).
  Punch-extinguish must consume no tool durability and drop nothing —
  hardness 0 + drop None may already cover it `[verify viewer path]`.
- **Save/commands:** key-based palette handles 1 key trivially (unlike
  fire's 512). `/setblock soul_fire` must enforce the support whitelist
  or be recorded as deviation; `/give soul_fire` must refuse (no item);
  creative inventory must not list it.

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | No soul fire state/row (1 state, emission 10, map 17, drop None, no item) | Blocker (trivial) | zc-registry |
| 2 | No ignition entry point: flint and steel / fire charge items + use-on-block seam with support branch | Blocker | zc-items + zc-sim |
| 3 | No burning model: `fire_ticks`, immunity window, Fire damage source, in-fire query, item-drop burning | Blocker for identity | zc-entities + viewer/sim |
| 4 | Support-loss pop needs immediate neighbour-update seam (delay-1 = deviation) | Medium | zc-behavior/zc-sim |
| 5 | Animated floor-flame rendering; atlas animation strategy undecided (shared with fire/fluids) | Medium | zc-meshing/zc-render |
| 6 | Punch-extinguish targeting (targetable, no collision, no durability, no drop) | Low | zc-sim/viewer |
| 7 | Piglin repulsion consumer (no piglin kind exists) | Deferred | zc-entities |
| 8 | Soul sand valley generation on soul soil only (no Nether/dimensions) | Deferred | zc-terrain |
| 9 | Particles, crackle/fizz audio | Low (deferred systems) | zc-render |

Note what is **not** in the table versus `fire.md`: no encoding decision,
no spread/burnout algorithm, no RNG threading, no environment context
(difficulty/rain/humidity/gamerule), no lava-ignition, no queue pressure.
Soul fire is blocked only by substrate shared with half the block list.

## 4. Implementation plan (dependency order)

1. **Registry row:** 1 state, hardness/blast 0, emission 10, opacity 0,
   map 17, replaceable, push Destroy, spawn_surface false, drop None, no
   item row, creative-hidden. Pin tests: emission ≠ fire's 15, map 17,
   no item resolves for the key.
2. **Support rule in behavior:** validity = below ∈ {soul_sand,
   soul_soil}; pop on neighbour update (immediate seam if landed,
   otherwise delay-1 scheduled with deviation recorded). No scheduled
   self-tick at all — soul fire is inert between updates.
3. **Ignition branch:** generic use-on-block in `zc-sim` (clicked face →
   target cell, validity, refusal reasons); flint and steel (durability
   64, recipe iron ingot + flint — both items exist) and fire charge
   (consumed; recipe deferred until blaze powder/gunpowder exist).
   Igniting soul sand/soil yields soul fire, anything else yields fire
   (or refusal until fire lands — decide in the wave, §5). Explosion
   ignition hooks in when explosions gain fire placement.
4. **Burning model (shared with fire/lava):** `fire_ticks` on entity +
   player (player init −20), immunity window, `DamageSource::Fire`,
   in-block rate parameter (soul fire 2 HP/attempt), item-drop burning
   with netherite immunity data, extinguish on water/rain/powder snow,
   hash/save the field. Fix the entities-vs-viewer lava rate disagreement
   in the same pass; do not add a third model.
5. **Rendering:** floor flame quads, full-bright cutout, Faithful
   `soul_fire_0/1` both packs with `.mcmeta` frame order, via the shared
   animated-tile strategy; static first-frame crop only as recorded
   interim. Particles/audio deferred with identifiers recorded.
6. **Tests to pin:** ignite soul sand → soul fire, soul soil → soul fire,
   netherrack → not soul fire; support removed → pop; adjacent planks
   never ignite over long run (no-spread negative); rain does not
   extinguish `[verify]`; in-block damage 2 HP per 10 ticks vs fire's 1;
   lingering burn 1 HP/s identical to fire; punch extinguishes, no drop,
   no durability loss; `/give` refuses; emission 10 light falloff;
   item drop burns, ancient debris item survives.

## 5. Owner questions

1. Land soul fire **before** the fire engine (cheap: row + pop + damage +
   ignition branch; flint and steel on non-soul supports refuses or is
   recorded deviation until fire lands), or bundle with the fire wave?
2. Animated flame via shader time uniform in this wave (also unblocks
   fire/water/lava), or static first-frame crop interim like prismarine?
3. `--` criteria: recommend held until ignition + support pop + double
   damage land; piglin repulsion and valley generation as named
   deferrals (both blocked on absent systems, not on soul fire).

## 6. Uncertainties flagged, not asserted

- Wool sound type, push Destroy, replaceable, water-contact removal,
  rain non-extinguishing, item-drop burning: assumed shared with fire,
  `[verify]` against Wiki/decompiled pull before coding.
- Fire Protection ≥ 7 negation is Wiki-marked Bedrock-only; Java
  threshold unverified (shared open item with `fire.md`).
- Piglin repulsion radius/mechanism unverified; no piglin kind exists to
  pin it against.
- Whether explosion-placed fire on soul blocks branches to soul fire in
  all cases (bed/ghast cited; TNT/creeper explosion fire placement
  generally `[verify]`).
