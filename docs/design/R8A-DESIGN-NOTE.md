# R8a Design Note: `zc-entities` Core

## 1. Goal and Scope Boundaries

`zc-entities` is the first deterministic entity simulation slice for ZaCraftntion. It owns:

- A bounded, single-owner entity store (`EntityStore`) with session-unique `EntityId(u64)` allocation (never reused).
- Fixed 20 TPS (`TICK_DT = 0.05` s) deterministic entity simulation driven through `zc-physics` (`move_and_collide`, step assist, `query_aabb_medium`, `block_collision_aabb`, `is_aabb_free`, `integrate_vertical_step`, and `constants::*`).
- Three active v1 mob kinds (`Pig`, `Zombie`, `Villager` placeholder) plus a reserved `ItemDrop` enum variant (rejected on v1 spawn).
- Deterministic, RNG-owned steering AI: wander/idle/look-around + flee burst (`Pig`, `Villager`), chase + jump-when-blocked + 20-tick cooldown melee attack (`Zombie`), drop avoidance when wandering, and water/lava buoyancy swimming.
- Health, damage, knockback impulse, hurt-flash countdown, fall damage, lava contact damage, void damage, and death removal with typed bounded event emission.
- Zero-allocation ascending-`EntityId` `EntitySnapshot` iteration and deterministic snapshot hashing for rendering and replay.
- Deterministic natural surface spawning (`spawn_natural_around` and `spawn_natural_kind_around`) with bounded attempts and failure reporting.

Out of scope in R8a (deferred to later stages):

- Rendering, animation rigs, pose interpolation, and GPU buffers (`zc-render` / future `zc-animation`).
- Entity-vs-entity separation/collision and melee hitbox raycasts (deferred to `zc-entities` R8b).
- Item drops, loot tables, XP orbs, and inventory (`zc-entities` R8b / `zc-sim`).
- Grid/A* pathfinding, line-of-sight raycasting, and village structures/trading (`zc-entities` R8b / `zc-structures`).
- Daylight burning for zombies, drowning/oxygen meters, fire ticks, status effects, breeding, and despawning.
- On-disk serialization (`zc-save`) and replay delta encoding (`zc-replay`).

## 2. Key Design Decisions and Trade-Offs

### 2.1 Storage Layout: Sorted `Vec<Entity>` vs. `BTreeMap` vs. `HashMap` / ECS

`ARCHITECTURE.md` explicitly states: *"No ECS framework until `zc-entities` is designed on its own evidence"* and *"Determinism: hash-map iteration order must never affect simulation, generation, hashing, or replay."*

| Option | Iteration Order | Lookup by `EntityId` | Memory & Cache | Allocation Behaviour |
|---|---|---|---|---|
| `HashMap<EntityId, Entity>` | Nondeterministic (must sort every tick/snapshot) | O(1) expected | Scattered buckets | Extra sort buffer every tick |
| `BTreeMap<EntityId, Entity>` | Strictly ascending | O(log N) | Node pointer chasing | Per-node heap allocs |
| **Sorted `Vec<Entity>` (chosen)** | **Strictly ascending** | **O(log N) binary search** | **Contiguous cache lines** | **Single contiguous buffer, O(1) append** |

Because `EntityId` is strictly monotonically increasing (`1, 2, 3, ...`) and never reused:

1. **Appending a newly spawned entity** to the end of `Vec<Entity>` preserves strictly ascending `EntityId` order in **O(1)** without sorting.
2. **Ticking and snapshotting** scan a single contiguous slice in strictly ascending `EntityId` order with zero allocations and optimal L1/L2 prefetching (especially important for weak-hardware targets).
3. **Batch death removal** at the end of `tick()` uses `Vec::retain`, preserving ascending order in a single O(N) pass. Direct `damage()` death removal uses `Vec::remove`, which shifts at most `MAX_ENTITIES = 1024` compact structs (~160 bytes each, a few microseconds in the rare case of out-of-tick death).
4. **Zero `HashMap` anywhere in the crate** eliminates hash-order nondeterminism structurally.

### 2.2 Tick Contract and Event Lifecycle

The brief specifies:
- `tick(world, registry, player_pos, events)`
- `damage(id, amount, source)` -> events; death removes entity and emits `Died`
- `EntityEvent` drained per tick, bounded.

To avoid double-delivery while supporting both immediate caller inspection and per-tick draining:

- `EntityStore` owns a bounded `pending_events: Vec<EntityEvent>` (capped at `MAX_EVENTS_PER_TICK = 2048`).
- `spawn()` pushes `EntityEvent::Spawned` into `pending_events` (if under cap).
- `damage()` applies damage, knockback, hurt-flash, flee trigger, and death removal immediately, pushes `Damaged` (and `Died` if fatal) into `pending_events`, and returns `Result<DamageOutcome, EntityError>` so callers get immediate typed confirmation (`dealt`, `remaining_health`, `died`).
- `tick(&mut self, world, registry, player_pos: Option<Vec3>, events: &mut Vec<EntityEvent>)` clears `events`, drains `pending_events` into `events`, simulates all entities in ascending `EntityId` order, appends tick-generated events (`Damaged`, `Died`, `AttackPlayer`, `Landed`) up to `MAX_EVENTS_PER_TICK`, and removes entities that died during the tick.
- `drain_events(&mut self, out: &mut Vec<EntityEvent>)` is also provided for callers inspecting events between ticks without stepping simulation.

Taking `player_pos: Option<Vec3>` instead of bare `Vec3` lets headless tests and future server/replay ticks run cleanly when no player is present (`None`).

### 2.3 Physics Integration, Unloaded Chunks, and Void Rules

- **Unloaded chunks**: Before integrating an entity, we check `world.contains_chunk(entity.feet.block_pos().chunk_pos())`. If `false`, the entity is **frozen** for that tick: no gravity, no movement, no AI state advance, no damage, and no RNG consumption. This prevents mobs from falling or wandering into unloaded chunk barriers.
- **Void below `MIN_Y` (`-64`)**: `zc-physics` treats `y < MIN_Y` as a solid collision floor, so normal gravity cannot push an entity below `-64.0`. However, an entity explicitly spawned or teleported below `MIN_Y` (`feet.y < -64.0`) takes `VOID_DAMAGE_PER_TICK = 4.0` HP per tick (`DamageSource::Void`), dying deterministically rather than remaining trapped forever.
- **Step assist & wall jump**: `zc_physics::move_and_collide` automatically steps up `STEP_HEIGHT = 0.6` (0.5-block slabs) when grounded. Full 1.0-block walls cannot be stepped by assist; when a chasing `Zombie` is grounded in air and experiences horizontal contact without stepping up, it triggers a jump (`velocity.y = JUMP_VELOCITY = 8.4`, apex `1.26` blocks in 6 ticks) to climb the 1-block ledge.
- **Fluid buoyancy**: When `query_aabb_medium` reports `in_water` or `in_lava`, the entity uses `zc_physics::fluid_constants(dominant)` and applies upward `swim_thrust` against scaled gravity with fluid drag, clamped to `[-max_speed, max_speed]`. When a swimming entity is blocked horizontally with its upper half in air, a shoreline exit boost (`JUMP_VELOCITY * 0.75`, matching `zc-sim`) lifts it cleanly onto a 1-block bank.

### 2.4 Fall Damage and Lava Damage

- **Fall damage**: Tracked via `fall_distance: f64` (accumulating downward `actual_delta.y` while airborne in `Medium::Air`; reset to `0.0` while grounded or in any fluid). On landing (`!was_on_ground && on_ground && !in_fluid`):
  - If `fall_distance > 0.0`, emit `EntityEvent::Landed { id, fall_blocks: fall_distance }`.
  - Damage triggers iff `fall_distance > FALL_SAFE_BLOCKS` (`3.0`) **and** landing downward speed `>= FALL_SPEED_THRESHOLD` (`12.0` blocks/s; a free fall of 3.0 blocks under `GRAVITY = 28.0` reaches ~12.96 blocks/s).
  - Formula: `damage = (fall_distance - 3.0).floor() as f32` (0 for `<= 3.999`, 1 for `4.0`, 2 for `5.0`, etc.). Exposed as pure function `compute_fall_damage(fall_blocks, impact_speed)`.
- **Lava damage**: On every tick where `query_aabb_medium` reports `in_lava`, the entity takes `LAVA_DAMAGE_PER_TICK = 1.0` HP (`DamageSource::Lava`), killing a 10 HP `Pig` in 10 ticks (0.5 s) and a 20 HP `Zombie`/`Villager` in 20 ticks (1.0 s).

### 2.5 Deterministic AI & Drop Avoidance

- **PRNG**: `EntityStore` owns a 64-bit `SplitMix64` PRNG seeded at construction. No wall clock, no thread-local state.
- **Orientation**: Matches `zc-sim` (`yaw = 0.0` faces `-Z`, `+yaw` turns right toward `+X`, `forward = (sin(yaw), 0, -cos(yaw))`).
- **Pig & Villager**:
  - `Idle` (`20..=80` ticks = 1–4 s) with periodic look-around yaw turns (`15..=35` ticks, offset in `[-PI/3, +PI/3]`).
  - `Wander` (`40..=100` ticks = 2–5 s) along a randomly chosen heading.
  - `Flee` (`40` ticks = 2.0 s at `1.6x` walk speed) triggered on non-fatal damage, steering away from the damage origin (or random heading if originless).
- **Drop avoidance**: During `Wander` (and `Flee`), when grounded, the mob probes ahead-below at `half_width + DROP_PROBE_AHEAD` (`0.6` blocks) along its heading. It checks the 3 blocks below its feet level (`y - 1`, `y - 2`, `y - 3`) via `zc_physics::block_collision_aabb`. If none has collision (a drop `> 3` blocks), it aborts the walk, zeroes horizontal velocity, and transitions to `Idle` so it never walks off the cliff. `Zombie` ignores drop avoidance while `Chase` is active.
- **Zombie**:
  - Chases `player_pos` when horizontal distance `<= 16.0` blocks and `|player.y - feet.y| <= 4.0` blocks.
  - Attacks when 3D distance `<= 1.6` blocks and `attack_cooldown == 0`, emitting `EntityEvent::AttackPlayer { attacker, kind: Zombie, damage: 3.0 }` and setting `attack_cooldown = 20` ticks (exact 20-tick interval between attacks).
  - Outside chase range or height band, reverts to `Idle`/`Wander` with drop avoidance.

### 2.6 Deterministic Natural Surface Spawning

`spawn_natural_around(center, radius, count, world, registry)` (and `spawn_natural_kind_around`) runs up to `count * 8` deterministic attempts:
1. Sample `(angle, r = radius * sqrt(u))` from the store PRNG and snap to column center `(bx + 0.5, bz + 0.5)`.
2. Reject unloaded chunks via `world.get_chunk(chunk_pos)`.
3. Query `ChunkColumn::motion_blocking_height(lx, lz)`; reject empty columns (`-65`) and fluid surfaces (`RenderLayer::Fluid` or `!has_collision`).
4. Place `feet.y` on `block_collision_aabb(...).max.y` (handling both full cubes and slabs).
5. Verify `is_aabb_free` and `!query_aabb_medium(...).is_in_fluid()`.
6. Spawn via `self.spawn(kind, feet)`; stop early on `StoreFull` and return `NaturalSpawnReport { spawned, attempts, failures, cap_reached }`.

## 3. Dependency Verification

`crates/zc-entities` depends strictly on:
- `zc-registry` (block metadata, `RenderLayer`, `BlockStateId`)
- `zc-world` (`World`, `BlockPos`, `ChunkPos`, `MIN_Y`, `EMPTY_HEIGHTMAP_VALUE`)
- `zc-physics` (`Vec3`, `Aabb`, `move_and_collide`, `query_aabb_medium`, `block_collision_aabb`, `is_aabb_free`, `fluid_constants`, `integrate_vertical_step`, `constants::*`)

Zero external dependencies, `#![forbid(unsafe_code)]`, Rust edition 2021, `wasm32`-ready.
