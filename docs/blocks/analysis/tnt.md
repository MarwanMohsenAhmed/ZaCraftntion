# TNT — deep analysis

Status: studied 2026-12-26. ZaCraftntion states **56** (`zc:tnt`) and
**57** (`zc:tnt_primed`) already exist. Analysis only: no code, no
BLOCK-LIST edit, no `--` claim, no new ids claimed.

Target: Java Edition. Sources: Minecraft Wiki "TNT" / "Explosion",
local PrismarineJS dumps (`data/pc/1.21.11` and `26.1` blocks.json),
current code at HEAD `3bd2c32`.

## Verdict

The fuse numbers are right and the block primes and detonates, but
almost everything that makes TNT *TNT* in Minecraft is approximated or
absent: primed TNT is a block state, not a gravity entity; the
explosion is a deterministic radius-4 sphere with a blast<100 cutoff,
not the ray-cast power-4 model; destroyed blocks drop nothing; entities
take no damage or knockback; water does not shield; and there is no
crafting recipe (no gunpowder item). Marwan's 2026-12-25 complaint
("الـ tnt بينفجر بس بعد عذاب") is consistent with this: the only
ignition path is redstone power via a scheduled update, with no
flint-and-steel/fire/projectile ignition and no visible primed entity
falling/flashing.

## 1. Minecraft spec

### 1.1 Static row
- One block, states: `unstable=false|true` (dump: 26.1 block 177,
  states 2341-2342, default 2342; 1.21.11 block 176, states
  2140-2141). Placed TNT is always `unstable=false`; `true` is
  command-only and primes when broken by a non-Creative player.
- Hardness 0, blast resistance 0, opaque, filterLight 15, stack 64,
  instant-break by hand, self-drop (stable). Grass sound type.
  Flammable: ignite encouragement 15, burn 100 [Wiki infobox].
  Map colour COLOR_RED (28) [verify against Wiki list].
- Recipe: 5 gunpowder + 4 sand (or red sand, exact species per craft)
  in checkerboard -> 1 TNT, crafting table.

### 1.2 Ignition paths (all -> primed entity, fuse 80 unless noted)
1. Redstone power: direct signal into the block or powering an
   adjacent block. TNT does not conduct the signal onward.
2. Flint and steel / fire charge use on the block.
3. Fire: burning adjacent / lava contact ignites it (fire spread).
4. Burning projectile (flaming arrow) hit.
5. Another explosion destroying it: fuse becomes random **10-29**
   ticks (some sources round to 10-30; decompiled JE is
   `10 + rand.nextInt(20)` [verify]).
6. Breaking `unstable=true` TNT outside Creative.
- Gamerule `tntExplodes` (26.x: `tnt_explodes`), default true; when
  false TNT cannot prime/explode [version scope verify].

### 1.3 Primed TNT entity
- Priming replaces the block with an entity 0.98x0.98 at block centre,
  initial velocity +0.2 y, 0.02 horizontal random direction; gravity,
  water drag/buoyancy behaviour, piston-pushable as entity, cannot be
  mined, only `/kill` removes it.
- Fuse 80 ticks (4 s); texture flashes white every 10 ticks in the
  last phase (blink period 0.5 s). Fuse pauses in unloaded chunks.
- Explosion centre ~0.06 above entity feet; power **4**.

### 1.4 Explosion model (the identity)
- 1,352 rays from centre to a 16^3 shell; each ray strength
  `(0.7 + rand*0.6) * power`; steps of 0.3 blocks; each step loses
  0.225; entering a non-air block loses `(blast_resistance + 0.3)*0.3`
  extra. A block is destroyed if any ray reaches it with strength > 0.
  Consequences: crater is irregular, shielding works (a wall protects
  what is behind it), max reach ~6.9 blocks in air, obsidian/bedrock/
  water (blast 100) stop rays — TNT in/under water destroys no blocks
  (but still damages entities, reduced).
- Destroyed blocks drop their loot with probability `1/power`
  (= 25% for TNT) per block [JE: drop decay; container contents and
  some blocks always drop]. TNT caught in the blast primes with the
  short fuse instead of dropping. Primed TNT entities in range are
  flung, not re-fused.
- Entity damage: based on exposure (ray visibility), distance falloff
  within `2*power` radius; knockback along centre->entity; armour/
  blast protection reduce. Fire-setting only for fireball-type
  explosions, not TNT.

## 2. Current ZaCraftntion behaviour

- States 56/57 opaque cubes hardness 0 (`builtin.rs:1556-1557`);
  props arm (`builtin.rs:2837-2846`): blast 0, Grass sound,
  ignite 15 / burn 100 — matches spec except **map colour unset (0)**
  and no `unstable` state (57 is our invented primed state, not
  Minecraft's second state).
- Item exists (`zc-items` `block_item("zc:tnt", TNT)`), stack 64,
  self-drop. **No recipe, no gunpowder item** — survival-unobtainable
  except Creative/`/give`.
- Tiles: side + top/bottom Faithful bundled; primed reuses same tiles,
  no flash.
- Priming: `step_tnt_unprimed` (`zc-behavior/src/tnt.rs`) on scheduled
  update; power query reuses lamp query (adjacent source / powered
  wire / strongly powered solid). Fuse `TNT_FUSE_TICKS = 80` exact;
  priority `PRIORITY_TNT_PRIME = -6`, explosion priority 0.
  **Redstone is the only ignition path.** No flint-and-steel (no item,
  no use-on-block seam), no fire engine, no projectiles, no unstable.
- Primed form is a **block state in place**: no gravity (primed TNT
  floats mid-air, does not fall ~77 blocks), no prime-motion kick, no
  entity, mineable target cell, piston treats it as a block. Fuse is
  the scheduled queue entry, so save/load mid-fuse depends on queue
  persistence [verify]; chunk unload behaviour undefined.
- Explosion `step_tnt_explosion`: deterministic sphere
  `dx^2+dy^2+dz^2 <= 16`, destroys every non-fluid block with
  blast < 100, chain-primes unprimed TNT in radius with deterministic
  hash fuse **10..=30** (`TNT_CHAIN_FUSE_MIN=10`, `MOD=21` — one tick
  wider than JE 10-29), already-primed keeps fuse, wakeups scheduled
  for neighbours + distance-2 redstone. Bounded/deduped schedules.
- **No drops** from destroyed blocks (`outcome.drops` never pushed),
  **no entity damage/knockback** (behavior cannot see entities; sim
  has no explosion channel), **no shielding** (sphere ignores walls),
  **fluids shield nothing and underwater TNT still destroys blocks**
  (explicit deviation in `is_blast_destructible` comment), no
  exposure model, no particles/sound (no audio system), no gamerule.
- Tests exist (`tnt_piston_tests.rs`: lever 80-tick fuse, crater
  radius, chain fuse determinism) — they pin the v1 approximation,
  so the parity rewrite must update them deliberately, not silently.

## 3. Gap table

| Area | Minecraft | Ours | Severity |
|---|---|---|---|
| Fuse (redstone/fire) | 80 ticks | 80 exact | OK |
| Chain fuse | random 10-29 | hash 10-30 deterministic | Low (range +1, determinism is a design choice for replay) |
| Ignition paths | redstone, flint&steel, fire charge, fire, flaming projectile, explosion, unstable break | redstone + explosion only | High (UX: "بينفجر بعد عذاب") |
| Primed form | gravity entity 0.98, kick, flash | static block state | High |
| Explosion shape | 1352-ray power-4, shielding, reach ~6.9 | sphere r=4, no shielding | High |
| Blast cutoff | per-ray resistance absorption | blast<100 binary | Medium (obsidian correct by luck) |
| Water | shields blocks completely | destroys through water | High |
| Block drops | loot at 1/power=25% | nothing | High |
| Entity damage/knockback | exposure+falloff, radius 8 | none | High |
| Recipe/source | 5 gunpowder + 4 sand/red sand | none, no gunpowder | High |
| `unstable` state | command-only trap state | absent; 57 is primed | Low |
| Map colour | COLOR_RED 28 [verify] | 0 unset | Low |
| Gamerule | tntExplodes default true | absent | Low |
| Sound/particles | fuse hiss, explosion | none (no audio/particles) | Deferred system |

## 4. Plan (dependency order)

1. **XS data**: map colour 28 [verify first]; chain fuse mod 21 -> 20
   if JE 10-29 confirmed. Pin tests.
2. **Gunpowder item + recipe** (5 gunpowder + 4 sand | 4 red sand,
   exact-species checkerboard; one-key craft count-equivalent).
   Gunpowder source (creeper/witch/ghast drops, desert temple loot)
   lands with mob loot — recipe first so the chain is representable.
3. **Primed TNT entity** in `zc-entities` (0.98 box, gravity, prime
   kick, fuse field, flash render) + `BehaviorOutcome` intent channel
   so behavior requests prime-at-pos and sim/entities own motion;
   explosion centre follows entity. Retire state 57 to a legacy/
   placeholder role or repurpose as `unstable` — **append-only ids:
   57 must keep meaning something sane for old saves** (owner call).
   Save/replay must persist fuse + velocity.
4. **Explosion engine** (shared, not TNT-only: creeper/ghast/bed/
   respawn anchor later): ray model with seeded RNG (deterministic
   per replay), shielding, water blast 100, drop decay 1/power via
   loot channel, chain-prime short fuse, entity damage/knockback via
   root-side exposure query. This is the real parity item; sphere
   model stays until it lands, documented as deviation.
5. **Ignition seams**: use-on-block (flint and steel, fire charge)
   shared with hoe/shovel/bone-meal work; fire engine ignition;
   projectile hit when arrows exist; `unstable` state + break-prime.
6. Gamerule flag on world config; fuse/explosion sound + particles
   with audio/particle systems.

## 5. Owner questions

1. Deterministic hash chain fuse (replay-friendly) vs seeded-RNG
   random fuse like JE? Recommendation: seeded RNG inside explosion
   engine, hash only until then; fix range to 10-29 either way.
2. State 57 after entity lands: keep as legacy primed placeholder for
   save compat, or repurpose as `unstable=true`? Recommendation:
   keep 57 = primed-block legacy (explodes on load/schedule),
   allocate `unstable` as a new state when command parity matters.
3. `--` criteria: hold until primed entity + ray explosion + drops +
   entity damage + recipe (recommended); ignition extras and gamerule
   as named deferrals.
4. Explosion engine priority vs fire/waterlogging/BE-store queue —
   it also unblocks creeper parity and cannon behaviour Marwan will
   test first.

## 6. Uncertainties flagged, not asserted

- Chain fuse 10-29 vs 10-30 (Wiki prose vs decompiled
  `10 + nextInt(20)`); verify with Mojang/decompiled pull.
- Map colour 28 COLOR_RED; TNT instrument/sound pitch details.
- Drop-decay exceptions (containers, shulker boxes) and exact
  exposure damage formula constants.
- Gamerule name/version scope (`tntExplodes` vs `tnt_explodes`).
- Mid-fuse save/load and unloaded-chunk behaviour in current queue.
