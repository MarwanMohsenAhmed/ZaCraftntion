# R8a Brief: `zc-entities` core — mobs that move, wander, chase, die

You are Neon. Build a NEW crate `crates/zc-entities` from the guides
(registry/world/physics/sim/behavior + architecture). First entities
slice: deterministic mob simulation core. No rendering, no items/
inventory, no pathfinding grid yet (steering + step assist only),
no villagers trading. Argue design in a note, then implement.

## Scope (pinned v1)

- Entity store: stable `EntityId` (u64, never reused in a session),
  kinds `Pig`, `Zombie`, `Villager` (placeholder body, wander AI;
  trading later), plus `ItemDrop` reserved in the kind enum but not
  spawned by v1 logic. Per-entity: kind, feet position + velocity
  (f64, zc-physics Vec3), yaw, health/max_health, on_ground, age
  ticks, AI state. Bounded store (document cap, spawn refusal typed).
- Tick: fixed 20 TPS step `tick(world, registry, player_pos, events)`
  using zc-physics move_and_collide + step assist + medium query.
  Gravity/jump constants from zc-physics. Entities collide with
  blocks, not each other in v1 (document). Unloaded chunk = frozen
  (no move, no fall), void below MIN_Y = damage/death rule documented.
- AI (deterministic, seeded RNG owned by store, no wall clock):
  - Pig/Villager: wander — pick heading, walk 2-5 s, idle 1-4 s,
    occasional look-around; flee burst when damaged (speed x1.6, 2 s).
  - Zombie: if player within 16 blocks and roughly same height band,
    steer toward player, jump when blocked by 1-block step it cannot
    step; attack when within 1.6 blocks: damage event 3 HP with
    20-tick cooldown. Burns in daylight? NO — deferred, document.
  - All: avoid walking off >3-block drops when wandering (probe
    ahead-below; zombie ignores when chasing). Swim: buoyancy thrust
    in water like player swim constants, no drowning v1.
- Health/damage/death: `damage(id, amount, source)` -> events;
  death removes entity and emits `Died { id, kind, pos }` (drops/XP
  are caller policy later). Fall damage: landing speed threshold
  documented, damage = floor((fall_blocks - 3)) style formula pinned
  in guide. Lava contact damage per tick documented. Knockback
  impulse on damage away from source position.
- Events out: `EntityEvent::{Spawned, Died, Damaged, AttackPlayer
  { damage }, Landed { fall_blocks }}` drained per tick, bounded.
- Snapshot API for render/replay: iterator of `EntitySnapshot
  { id, kind, feet, yaw, health, max_health, hurt_flash_ticks }`
  deterministic order (by id). Hurt flash counter set on damage.
- Spawn helpers: `spawn(kind, pos)`, `spawn_natural_around(center,
  radius, count, world, registry)` finding surface positions
  deterministically (document algorithm + failure count).
- Deps: zc-registry, zc-world, zc-physics. Zero external deps,
  edition 2021, forbid unsafe, English, guide in mandatory format.
  Determinism: same seed + same tick inputs = identical snapshots;
  hash-map iteration never affects outcomes.

## Tests required

- Gravity fall, land on ground, step up slab/block via assist, wall
  slide, swim buoyancy, frozen in unloaded chunk.
- Wander determinism: scripted 600 ticks twice = identical snapshot
  hash; pig stays within bounded area, drop avoidance probe works.
- Zombie chases stationary player, reaches attack range, attack
  cooldown exact, loses interest beyond 16.
- Damage/knockback/death events, fall damage formula table, lava
  damage, flee burst.
- Store cap refusal, id non-reuse after death, snapshot order.
- Natural spawn finds surface, respects cap, deterministic.

## Deliverable

ONE zip `zacraftntion-r8a-entities.zip`: `crates/zc-entities`,
`docs/guides/zc-entities.md`, design note, `R8A-REPORT.md` (AI rules
as implemented, constants table, exact fmt/clippy/test/bench, deferred,
zip size + SHA-256). Delete target/, publish nothing. Bench tick with
100 mixed mobs. Sandbox numbers only.
