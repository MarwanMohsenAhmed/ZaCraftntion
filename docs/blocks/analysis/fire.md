# Fire — deep analysis

Status: studied 2026-12-26. Fire is **absent** from ZaCraftntion at HEAD
`bb0fa05` (registry 674 states, 206 tiles). This document is analysis only:
it does not allocate IDs, change code, or mark the block done (`--`).

Target edition: **Java Edition**. Bedrock differences (random-tick fire,
obtainable item, `dofiretick`) are out of scope except where flagged.

Sources used:

- Minecraft Wiki, “Fire”: <https://minecraft.wiki/w/Fire>
- Minecraft Wiki, “Game rule”: <https://minecraft.wiki/w/Game_rule>
- Local PrismarineJS `minecraft-data` dumps, 1.21.11 and 26.1
  (`~/workspace/minecraft-data-ref/data/pc/*/blocks.json`, `items.json`)
- Decompiled-algorithm transcription of `FireBlock.tick` / lava random tick
  (frontcage “Wood Lighting Explained”, quoting 1.16-era mappings; formulas
  cross-checked against the current Wiki spread section — re-verify against a
  Mojang/decompiled pull for the target version before coding, see §6)
- Current ZaCraftntion code: `zc-registry`, `zc-behavior`, `zc-sim`,
  `zc-entities`, `zc-physics`, `zc-meshing`, `zc-render`, `zc-items`.

## Verdict

Fire is not a block row, it is a **system**: 512 states, a scheduled-tick
engine with its own RNG/environment inputs, an entity burning model
(`fire_ticks`), two ignition items, lava ignition, and animated
side-attached rendering. None of the five exists today. What *does* exist is
the fuel data: `BlockProps.ignite_odds` / `burn_odds` are already populated
for the landed families — but two landed values are wrong (§3.2) and the
schema cannot express three Minecraft distinctions the engine needs
(catch-from-lava, burn-away-vs-only-catch, infiniburn).

Do **not** land an inert fire cube first. A creative-only emissive cross
would fake parity, teach wrong placement/damage expectations, and burn
512 append-only state IDs on an encoding that has not been decided (§4.1).
The smallest honest wave is registry states + scheduled engine + damage,
with items/rendering in the same or immediately following wave.

## 1. Minecraft specification

### 1.1 Identity and static properties

| Property | Java Edition fire |
|---|---|
| Block states | **512** = `age` 0–15 × `east/north/south/up/west` booleans |
| Dump identity | 1.21.11 block 195, states 3174–3685; 26.1 block 196, states 3375–3886; identical property set both versions |
| Hardness / blast resistance | 0 / 0 |
| Light emission | **15** (soul fire: 10, single state, separate block) |
| Opacity | Transparent, `filterLight = 0` |
| Collision | None (empty bounding box in dump) |
| Targeting | Targetable — punching fire extinguishes it; break time 0.05 s (1 tick), any tool, no durability loss, drops nothing |
| Map colour | **4 FIRE** |
| Sound | Wool sound type for break/place/hit; plus `block.fire.ambient` crackle and `block.fire.extinguish` |
| Item form | **None in Java** — unobtainable, no `/give`; dump `drops: []`, no fire item row |
| Flammable itself | No; does not catch from lava |
| Push reaction | Destroy (piston removes it, no drop) `[verify]` |
| Replaceable | Yes — placing a block into fire extinguishes/replaces it |

The five booleans are **derived model state**, not gameplay state:
`north/south/east/west/up` record which neighbouring faces are flammable
(the flame renders attached to those faces; `up` = flammable block above,
flame hangs from it). They are recomputed on neighbour change. `age` is the
only simulation state. Any encoding must keep age authoritative and sides
recomputable; storing 512 hand-written defs is the failure mode to avoid
(§4.1).

Survival/placement validity (`canSurvive`): fire survives if the block below
has a solid top surface **or** any adjacent block is flammable. It cannot
float: unsupported fire is removed on neighbour update / next fire tick.
Fire on soul sand/soil becomes **soul fire** instead (different block:
1 state, emission 10, damage 2 HP per half-second, never spreads, burns
forever on soul blocks). Soul fire is a sibling wave, but the ignition
entry point must branch on it from day one or every caller needs rework.

### 1.2 The scheduled-tick engine (exact algorithm)

Java fire runs on **scheduled ticks, not random ticks**;
`random_tick_speed` does not affect it. On placement and on each fire tick
it reschedules itself after a uniform **30–39 ticks** (`30 + nextInt(10)`).

One fire tick, in order (age = `i`, below-block infiniburn = `flag`):

1. Reschedule self in 30–39 ticks (before anything can return early).
2. Rain: if not infiniburn, raining on the fire cell or a horizontal
   neighbour (`canDie`), extinguish with probability `0.20 + 0.03·i`
   (20% at age 0 → 65% at age 15), then stop.
3. Age: `i = min(15, i + nextInt(3)/2)` — +1 with probability 1/3 per tick.
   Mean time to age 15 ≈ 45 ticks-of-fire ≈ 1,552 game ticks (~78 s);
   minimum 450 ticks. Age is written back even if nothing else changes.
4. Early extinguish (not infiniburn): if **no** adjacent block is flammable
   and (below has no solid top **or** `i > 3`), remove and stop. Note the
   asymmetry: fire on a solid non-flammable floor with no fuel survives
   until age exceeds 3, then dies next tick; floating fire dies at once.
   If `i == 15`, block below is not flammable, extinguish with prob. 1/4
   per tick and stop.
5. Burn-out (`checkBurnOut`) on the six neighbours, in order
   east, west, down, up, north, south. Denominators: **300** sideways,
   **250** up/down, **−50** in increased-burnout (humid) biomes. Neighbour
   with burn odds `F` is consumed with probability `F / denominator`:
   - TNT: primes instead of vanishing (fuse 80, §1.5).
   - Otherwise the cell becomes fire with probability `5 / (i + 10)`
     (age `i` with prob. 4/5, `i+1` with prob. 1/5, capped 15), else air.
     Rain on that cell forces air.
   - Multiple adjacent fires each roll independently — fuel between two
     fires burns roughly twice as fast. This is observable and must not be
     deduplicated away.
6. Spread: scan the 3×6×3 box `dx,dz ∈ [-1,1]`, `dy ∈ [-1,4]`, skipping
   self. For each **air** cell, `L` = **maximum** ignite odds over its six
   neighbours (not the sum — more fuel around a cell does not help).
   If `L > 0`:
   - `rate = floor((L + 40 + 7·difficulty) / (i + 30))`,
     difficulty Peaceful 0 / Easy 1 / Normal 2 / Hard 3;
   - humid biome: `rate = floor(rate / 2)`;
   - denominator `K = 100`, `+100` per level above `dy = 1`
     (dy 2 → 200, dy 3 → 300, dy 4 → 400);
   - ignite with probability `(rate + 1) / K` (`nextInt(K) <= rate`),
     unless rain can die on the target cell;
   - new fire age = `i` (4/5) or `i + 1` (1/5), capped 15.
   Worked example, Normal, age 0, dy ≤ 1: planks (L=5) → rate 1 → 2% per
   fire tick per cell; leaves/wool (L=30) → rate 2 → 3%; grass/flowers
   (L=60) → rate 3 → 4%. The +40 bias deliberately compresses the table:
   ignite odds are **not** proportional spread speeds. At age 15 planks
   still give rate 1 — old fire spreads almost as well; age mainly gates
   burnout replacement (step 5) and rain death.
7. Infiniburn: if the block below is in the dimension's
   `#infiniburn_*` tag (overworld: netherrack, magma block; nether adds
   soul sand/soil class; End: bedrock), steps 2 and 4 are skipped — fire
   never ages out or rain-dies, but still burns out neighbours and
   spreads. Eternal fire exists only on top, never on sides.

Gating: since 1.21.11 the gamerule is
**`fire_spread_radius_around_player`** (default **128**, `0` = fire never
ticks/spreads/burns out but still damages, `-1` = unlimited), replacing
`doFireTick` + `allowFireTicksAwayFromPlayer`. Fire outside the radius of
every player is frozen mid-age. There is no gamerule/difficulty/weather/
player-distance context anywhere in ZaCraftntion today (§3.4).

### 1.3 Flammability data (the two odds and the two hidden bits)

Wiki table, landed families only (ignite / burn / catches-from-lava):

| Family | Ignite | Burn | From lava |
|---|---:|---:|---|
| Logs, stripped logs, wood, stripped wood, bamboo block | 5 | 5 | Yes |
| Planks, wooden slabs/stairs/fences/gates, bamboo mosaic, mangrove roots | 5 | 20 | Yes |
| TNT, vines | 15 | 100 | Yes (TNT primes) |
| Bookshelf, lectern, bee nest | 30 | 20 | Yes |
| Leaves, wool | 30 | 60 | Yes |
| Azalea, flowering azalea, dried kelp block | 30 | 60 | **No** |
| Bamboo stalk | 60 | 60 | Yes |
| Flowers (1-block), sweet berry bush | 60 | 100 | **No** |
| Short/tall grass, fern, dead bush, bush, dry grasses | 60 | 100 | Yes |

Three distinctions the current two-`u8` schema cannot express:

1. **Catch-from-lava ≠ flammable.** Azalea leaves and 1-block flowers
   spread/burn normally but lava never ignites them; scaffolding/hay bale
   likewise. Needs a `catches_from_lava: bool` (or a lava-odds field).
2. **Catch but never burn away.** Crafting table, chest, note block, beds,
   doors, signs, trapdoors, pressure plates, barrels, campfires etc. have
   ignite odds (fire spreads onto/around them and lava lights them) but
   burn odds **0** — they are permanent fire anchors. Encoding them as
   5/20 (current crafting table) makes them consumable fuel, which is
   wrong; encoding 0/0 makes them fireproof, also wrong.
3. **Infiniburn support** is a per-dimension tag on the *support* block,
   not a property of fire. Needs data on netherrack/magma/soul blocks when
   they land, plus a dimension context to pick the tag.

Non-flammable negatives to pin: saplings, cobweb, ladder, lever, rails,
redstone torch, torch, piston, moss — ignite 0, burn 0, no lava catch.
Waterlogged flammable blocks do not burn (mangrove roots dry 5/20,
waterlogged 0/0 — already encoded correctly in tree).

### 1.4 Ignition sources

- **Flint and steel** (item, stack 1, durability 64): use on a face places
  fire in the adjacent cell if valid; on TNT primes it directly (sneaking
  places fire instead); on soul sand/soil makes soul fire; 1 durability
  per use, including failed/blocked attempts in some cases `[verify]`.
  Recipe: iron ingot + flint (both items exist in tree; the tool doesn't).
- **Fire charge** (item, stack 64, consumed): same placement; dispenser
  shoots it as a projectile. Recipe: blaze powder + coal/charcoal +
  gunpowder (none of the three ingredient items exist yet).
- **Lava random tick** (the only natural overworld source): per random
  tick of a lava cell, gated by the same fire gamerule:
  - 2/3 “popping”: 1–2 steps up, each step a uniform cell in the 3×3
    above the previous; spark dies on a movement-blocking block; if it
    lands in air adjacent to a catch-from-lava block, ignite that air.
  - 1/3 “heating”: 3 attempts; pick a uniform cell in the lava's own 3×3
    layer; if it catches from lava and has air above, ignite the air.
  Net reach: air 1 above within 1 sideways, or 2 above within 2 sideways
  (diagonals included, probabilities non-uniform). Ignite/burn odds values
  are irrelevant to lava ignition — only the catch-from-lava bit matters.
  Bamboo block catches from lava (unlike logs' equal odds, this is the
  recorded bamboo distinction); waterlogged never catches.
- Lightning, ghast/blaze fireballs, bed/respawn-anchor explosions, End
  crystals: consumer systems, all absent; record, don't fake.
- Fire spreading into a valid nether portal frame activates the portal —
  portal system absent.

### 1.5 Entity burning and damage

- In a fire block: **1 HP damage attempt per tick**, reduced by the
  10-tick damage-immunity window to an effective **1 HP per 10 ticks**
  (half second). Soul fire: 2 HP per half second.
- `fire_ticks` counter per entity: mobs jump to **160** on exposure and
  burn exactly 160 ticks after leaving; players start at **−20** (1 s of
  grace — brief contact that ends before crossing 0 deals no lingering
  damage), crossing 0 sets 160 and continued exposure keeps extending it;
  Creative players pin at 1 and take no damage. While `fire_ticks > 0`
  outside the block: **1 HP per second**. Lava sets a longer counter
  (300) `[verify]` — same field, so lava and fire must share the model.
- Extinguish: water, rain, powder snow, water cauldron (consumes a layer).
  Burning is not a status effect; milk does not cure it. Fire Resistance
  or Fire Protection ≥ 7 total negates damage `[verify JE threshold]`.
- Item drops in fire burn up almost immediately — including obsidian
  items; only netherite-family items and ancient debris are immune.
  Falling-block entities, primed TNT: TNT primes (80-tick fuse) when its
  block burns out; a primed TNT entity in fire is unaffected beyond that.
- Meat-dropping mobs dying while burning drop cooked meat (zombie potato →
  baked potato). Beehive/bee nest catching fire ejects bees.
- Most Nether mobs are fire-immune (exceptions: skeleton, enderman,
  piglin, piglin brute, hoglin); wither/ender dragon/warden/vex/zoglin
  immune. Immunity is per-kind data, needed before those kinds exist.
- Burning entities render on fire and light their surroundings (client
  visual; no gameplay light level change).

### 1.6 Rendering and sound

- Model: floor flame quad(s) when supported from below, plus one quad per
  true side boolean against that neighbour, `up` quad under the block
  above. Two animated textures `fire_0` / `fire_1` (32-frame strips in
  Faithful 32x, `fire_0` frame order rotated by 16 in its `.mcmeta`),
  cutout, full-bright (emission 15 — no face shading/AO darkening).
- Particles: smoke + occasional lava-like embers rising; extinguish fizz.
  No particle system exists.
- Sounds: ambient crackle (random, volume 1–2, pitch 0.3–1.0 `[verify]`),
  extinguish fizz, flint-and-steel click, fire-charge whoosh. No audio
  system exists; record identifiers, don't synthesise.

## 2. What ZaCraftntion has today

### 2.1 Fuel data — present, mostly right, two wrong rows

`BlockProps { ignite_odds, burn_odds }` (`zc-registry/src/lib.rs:261`)
is populated in `apply_minecraft_props` for logs/wood 5/5, planks and
bamboo mosaic 5/20, mangrove roots 5/20 dry / 0/0 waterlogged, leaves
30/60, wool 30/60, bookshelf 30/20, ground plants and flowers 60/100,
TNT 15/100. All match §1.3. Nothing consumes the fields — grep shows
writes only, no reader in behavior/sim/entities.

Wrong today:

- **Saplings/propagule: 30/60 in tree, Minecraft 0/0** (saplings are on
  the explicit non-flammable list). A fire engine built on current data
  would burn every sapling farm. XS data fix, do it with the engine wave.
- **Crafting table: 5/20 in tree, Minecraft catch-but-never-burn**
  (ignite > 0, burn 0). Same class will recur for note block (currently
  0/0 — should catch, never burn), chest/beds/doors/signs when they land.
  The schema *can* express this (`burn_odds = 0` with `ignite_odds > 0`)
  but nothing documents that encoding, and `checkBurnOut` must treat
  burn 0 as “never consumed” while spread treats ignite > 0 as fuel.

Missing schema bits (§1.3): `catches_from_lava`, infiniburn support tag,
fire-immune entity kinds, `is_flower`-style identity for bee ejection is
unrelated but the same pattern.

### 2.2 Behavior engine — scheduled queue fits, inputs don't

`zc-behavior` already has the right skeleton: deterministic scheduled
updates via `zc-sim`'s bounded queue (65,536 entries, exact
`(due, priority, pos)` dedup), `BehaviorOutcome { edits, schedule, … }`,
caller-seeded RNG for random ticks, priority bands. Fire is a scheduled
block like fluids/TNT, delay 30–39 self-rescheduling — no new queue
needed. Three input gaps block a faithful `step_fire`:

1. **`scheduled_update` receives no RNG.** Random ticks get
   `next_bounded`; scheduled steps don't (TNT chain fuse hashes position
   instead). Fire needs ~10–60 bounded draws per tick (age, 6 burnout,
   up to 53 spread cells). Threading `next_bounded` through
   `scheduled_update` is an API change touching every caller (viewer,
   replay, probes) — do it once, generically, not as a fire-only hack.
   Draw *order* then becomes part of replay determinism: pin it in tests.
2. **No environment context.** Difficulty, rain-at-pos, humid-biome flag,
   dimension/infiniburn tag, gamerule radius + nearest-player distance:
   none exist. `BehaviorEngine` config is static delays only; terrain
   biomes are Ocean/Plains/Forest/Desert/RockyHills with no humidity
   attribute and no jungle/swamp. A `FireContext` (or general
   `EnvironmentContext`) parameter is required; defaulting difficulty to
   Normal and rain/humidity to false is acceptable v1 **only if recorded
   as deviation**, because spread rates visibly change with difficulty.
3. **Neighbour-update seam.** Side booleans and `canSurvive` recompute on
   neighbour change, and placement must schedule the first tick.
   `neighbor_changed` today only schedules; fire needs immediate
   state recompute (same seam sponge/dispenser/note-block analyses
   already demand). A delay-1 scheduled recompute is observable-wrong
   (flame quad hangs on a removed wall for a tick; floating fire damages
   for a tick) — record as deviation if taken.

Queue pressure: a forest fire is thousands of self-rescheduling entries
plus spread edits waking neighbours. 65,536 cap with exact dedup is
probably enough, but queue-full behaviour (drop = fire silently freezes)
needs a stated policy and a stress test, not discovery in play. Edits per
fire tick are bounded (≤ 6 burnout + ≤ 53 spread + age) — outcome vectors
must be sized/capped deliberately like TNT's schedule bound.

### 2.3 Entities and player — no burning model

`zc-entities` has health, hurt flash (10 ticks), damage sources, lava
contact damage (**1 HP/tick** in `store.rs` — already wrong vs Minecraft's
immunity-windowed rate, same fix), item drops with 6000-tick despawn, and
`query_aabb_medium` (water/lava overlap only). Missing: `fire_ticks` on
entity + player, damage-immunity window as a general mechanism (hurt
flash is visual only), in-fire overlap query, item-drop burning +
netherite immunity data, cooked-drop substitution, fire-immune kinds,
extinguish-on-water/rain, save/replay hashing of the new field.
Viewer player damage is viewer-side (lava 4 HP/10 ticks there vs entities'
1 HP/tick — two models already disagree; fire must not add a third).

### 2.4 Interaction, items, meshing, save

- No use-on-block action: `zc-sim` interaction is break/place/lever-toggle;
  flint-and-steel and fire charge need held-item use with clicked face,
  durability/consumption, sneak semantics (TNT), and refusal rules
  (invalid cell, water, already fire). Flint and iron ingot items exist;
  steel/fire-charge/blaze-powder/gunpowder items do not.
- Meshing: `BlockShape::Cross` diagonal quads are the closest precedent
  but fire is floor+side quads selected by state booleans, full-bright,
  animated. Atlas is static tiles (206/256 used); `fire_0`/`fire_1` are
  32-frame strips — animation needs either 64 tile slots (doesn't fit
  with beds pending) or a shader time uniform + frame-strip UV offset,
  which also unblocks water/lava animation. Decide once for all animated
  tiles. Faithful strips exist locally in both packs; `.mcmeta` frame
  order must be honoured or fire_0 plays half a cycle out of phase.
- Targeting: `is_targetable` excludes `Empty` shape and fluids; fire
  needs targetable-but-no-collision (cobweb precedent: full-cell outline,
  `has_collision = false`). Punch-extinguish must not consume tool
  durability and must not drop loot — mining path needs a special case or
  hardness-0 + drop-None already covers it `[verify viewer path]`.
- Save: palette is key-based, so 512 fire keys would bloat saves and the
  key table; another reason the encoding (§4.1) is a design decision, not
  512 rows. Scheduled queue is not persisted `[verify]` — fire frozen
  across save/load must reschedule on load or it never ticks again.
- Commands: `/setblock fire` should work with default state; `/give fire`
  must refuse (no item). Creative inventory must not list fire.

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | No fire states/encoding decision (512 states, age vs derived sides) | Blocker | zc-registry |
| 2 | No scheduled fire engine (age/burnout/spread/extinguish) | Blocker | zc-behavior |
| 3 | `scheduled_update` has no RNG channel | Blocker | zc-behavior/zc-sim |
| 4 | No environment context (difficulty/rain/humidity/gamerule/player radius/dimension) | Blocker for parity, deviation-able v1 | zc-behavior + root |
| 5 | Schema: no `catches_from_lava`, no infiniburn tag | High | zc-registry |
| 6 | Wrong landed odds: saplings 30/60→0/0; crafting table 5/20→catch/no-burn; note block 0/0→catch/no-burn | High (data) | zc-registry |
| 7 | No `fire_ticks`/immunity-window damage model (player + entities + items) | High | zc-entities + viewer/sim |
| 8 | No flint-and-steel / fire-charge items or use-on-block action | High | zc-items + zc-sim |
| 9 | Lava random-tick ignition absent (fluid random tick doesn't exist) | High | zc-behavior (fluid) |
| 10 | Animated side-quad rendering; atlas animation strategy undecided | Medium | zc-meshing/zc-render |
| 11 | Neighbour-update immediate recompute seam (sides/canSurvive) | Medium | zc-behavior/zc-sim |
| 12 | TNT burnout→prime wiring (fuse 80) — TNT exists, hook doesn't | Medium | zc-behavior |
| 13 | Particles, crackle/extinguish audio, burning-entity visual | Low (deferred systems) | zc-render |
| 14 | Soul fire sibling (branch at ignition, own damage/no-spread) | Medium | registry+behavior |
| 15 | Save/load reschedule; queue-full policy under forest fire | Medium | zc-save/zc-sim |

## 4. Implementation plan (dependency order)

### 4.1 Registry: encoding first (owner decision)

Options: (a) 512 real states, generated table (age-major, sides derived
bits), keys `zc:fire/age{n}.{mask}` — honest, save/replay trivial, costs
512 of ~65k IDs and generated defs machinery the registry doesn't have;
(b) 16 age states + sides recomputed at mesh time from neighbours —
quarter the IDs, but meshing snapshot must see neighbours (it does, 18³)
and save key stays small; deviation: `/setblock` with explicit side
states unrepresentable, block-state identity differs from Minecraft.
Recommend (b) only if ID pressure is judged real (35,723 Minecraft states
fit u16 with room); recommend (a) for parity. Either way: emission 15,
opacity 0, hardness/blast 0, map 4, wool sound, replaceable, push
Destroy, spawn_surface false, drop None, no item row, creative-hidden.
Add `catches_from_lava: bool` + infiniburn data to `BlockProps` in the
same wave; fix sapling/crafting-table/note-block odds with pin tests.

### 4.2 Behavior: RNG + context, then `fire.rs`

Thread `next_bounded` into `scheduled_update`; add `EnvironmentContext`
(difficulty, rain query, humid query, gamerule radius + player distance,
dimension tag) with recorded v1 defaults. Implement §1.2 exactly,
including draw order, burnout order E/W/D/U/N/S, spread scan order
(dx, dz, dy as transcribed — verify against decompiled target version),
TNT prime hook, water-neighbour extinguish on neighbour update, and
placement scheduling. Lava random tick (§1.4) in the fluid module,
sharing the catch-from-lava predicate. Bound edits/schedules per tick;
state queue-full policy.

### 4.3 Entities/player: one burning model

`fire_ticks: i32` on entity and player (player init −20), immunity
window shared with lava damage (fixing the 1 HP/tick lava bug in the same
pass), in-fire medium query, item-drop burning with immunity data,
extinguish rules, cooked-drop hook, hash/save the field. Viewer consumes
the same model — delete the viewer-side lava special case.

### 4.4 Items/interaction

Flint and steel (durability 64, recipe iron+flint) and fire charge
(consumed; recipe deferred until blaze powder/gunpowder exist — item can
land creative-first, recorded). Generic use-on-block in `zc-sim`:
clicked face → target cell, validity, soul branch, TNT prime vs sneak,
durability/consumption, refusal reasons. This seam also serves bone
meal/brush/hoe later; don't build a fire-only intercept in the viewer.

### 4.5 Rendering

Floor+side quads from side booleans (or neighbour recompute under 4.1b),
full-bright cutout, animated strip via shader time uniform (decide with
fluid animation), Faithful `fire_0`/`fire_1` both packs with `.mcmeta`
order, missing-tile fallback procedural flame. Particles/audio deferred
with identifiers recorded.

### 4.6 Tests to pin (forced-RNG, exact)

Age +1 boundary (draw 2 vs 0/1), rain 20+3·age boundary, age>3 no-fuel
death vs solid-floor survival, age-15 1/4 death, burnout denominators
300/250 and humid −50, replacement 5/(age+10) and age+1 1/5, spread
rate table (planks/leaves/grass × age 0/15 × difficulty), dy denominator
100/200/300/400, max-not-sum encouragement, humid halving, TNT prime
fuse 80, sapling non-flammable, crafting-table catch-no-burn, azalea
no-lava-catch, lava pop/heat geometry, gamerule radius 0 freeze +
damage-continues, player −20 grace, mob 160, item burn vs netherite,
queue-full forest-fire stress, save/load reschedule.

## 5. Owner questions

1. Encoding: 512 real states (parity) vs 16 age states + mesh-derived
   sides (ID economy)? (§4.1)
2. Atlas animation: shader time uniform now (also fluids) vs static
   first-frame fire until the animation wave?
3. V1 environment defaults (Normal difficulty, no rain/humidity,
   radius 128 around the single player) as recorded deviations, or block
   fire on weather/difficulty systems?
4. Soul fire in the same wave (branch + damage) or immediately after?
5. `--` criteria: recommend held until engine + damage + both ignition
   items + lava ignition land; particles/audio/generation as named
   deferrals. Fire with only flint-and-steel and no lava source is
   creative-fed in survival (flint+iron exist, so actually obtainable —
   decide if that closes the loop enough).

## 6. Uncertainties flagged, not asserted

- Algorithm transcription is 1.16-era mappings via a secondary source,
  cross-checked with current Wiki prose; constants (30–39, 300/250/−50,
  +40/+7, denominators) must be re-verified against a decompiled/Mojang
  pull for 26.1 before coding. Spread scan order and RNG draw order
  likewise.
- Push reaction Destroy, flint-and-steel durability on failed use, lava
  `fire_ticks` 300, Fire Protection ≥7 threshold (Wiki marks BE),
  ambient pitch range: all `[verify]`.
- Humid-biome list is version-sensitive (environment attribute since
  1.21.11-era); current terrain has no humid biome at all, so the flag
  is dormant until jungle/swamp land — do not fake it onto Forest.
- Whether scheduled queue persists across save/load: unverified in this
  pass; §2.4 assumes not.
