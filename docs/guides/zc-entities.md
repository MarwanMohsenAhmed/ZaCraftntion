# Library Guide: `zc-entities`

## 1. Purpose and Non-Goals

`zc-entities` owns the deterministic mob simulation core for ZaCraftntion (R8a):
- Bounded, single-owner entity store (`EntityStore`) with stable, session-unique `EntityId(u64)` allocation (never reused within a session).
- Active v1 mob archetypes (`Pig`, `Zombie`, `Villager` placeholder) with canonical namespaced keys (`EntityKind::key`, `EntityKind::from_key`), plus reserved `ItemDrop` variant (rejected on v1 spawn).
- Fixed 20 TPS (`TICK_DT = 0.05` s) entity physics integration through `zc-physics` (`move_and_collide`, step assist `STEP_HEIGHT = 0.6`, `query_aabb_medium`, `query_point_medium`, `block_collision_aabb`, `is_aabb_free`, `integrate_vertical_step`, and `constants::*`).
- Deterministic steering AI owned by an internal `SplitMix64` PRNG (`EntityRng`): wander/idle/look-around + flee burst (`Pig`, `Villager`), player chase + climb-verified 1-block jump-when-blocked + exact 20-tick cooldown melee attack (`Zombie`), ahead-below hazard avoidance (drops > 3.0 blocks, lava, and unloaded chunk borders when wandering/fleeing; ignored by chasing `Zombie`), and water/lava buoyancy swimming with climb-verified shoreline exit boost.
- Health, damage, origin-based knockback impulse (clamped to `TERMINAL_VELOCITY`), hurt-flash countdown, fall damage (with pre/post/swept fluid reset), lava contact damage, void damage below `MIN_Y`, and death removal.
- Bounded per-tick event stream (`EntityEvent::{Spawned, Damaged, Died, AttackPlayer, Landed}`) with overflow drop tracking (`dropped_events_last_tick()`).
- Zero-allocation ascending-`EntityId` `EntitySnapshot` iteration, `EntitySnapshot::aabb()`, `EntityStore::nearest_snapshot()` (`@e` distance + type helper), and deterministic 64-bit FNV-1a `snapshot_hash()`.
- Deterministic natural surface spawning (`spawn_natural_around`, `spawn_natural_kind_around`) with capacity-bounded attempts, anti-stacking overlap rejection, extreme-radius guards, and failure reporting.

`zc-entities` deliberately does **not** own (deferred to later stages):
- Rendering, animation rigs, pose interpolation, or GPU buffers (`zc-render`, future `zc-animation`).
- Entity-vs-entity collision/separation, melee hitbox raycasts, or projectiles (`zc-entities` R8b).
- Item drops, loot tables, XP orbs, killer/player attribution, or inventory (`zc-entities` R8b / `zc-sim`).
- Grid/A* pathfinding, line-of-sight occlusion raycasts, custom entity nametags (`@e[name=...]`), or village structures/trading (`zc-entities` R8b / `zc-structures`).
- Daylight zombie burning, drowning/oxygen meters, fire ticks, status effects, breeding, or despawning.
- World storage or block definitions (`zc-world`, `zc-registry`), or persistence/replay wire formats (`zc-save`, `zc-replay`).

## 2. Dependencies

- Internal crate dependencies:
  - `zc-registry` — reads `Registry` and `RenderLayer` (for dry solid surface checks during natural spawning).
  - `zc-world` — reads `World`, `BlockPos`, `MIN_Y`, and `EMPTY_HEIGHTMAP_VALUE` (for unloaded-chunk freeze checks, void threshold, and heightmap surface queries).
  - `zc-physics` — reads `Vec3`, `Aabb`, `Medium`, `MediumOverlap`, `MoveResult`, `move_and_collide`, `query_aabb_medium`, `query_point_medium`, `block_collision_aabb`, `is_aabb_free`, `fluid_constants`, `integrate_vertical_step`, and `constants::*`.
- External crate dependencies: **none** (`std` only, including tests and benchmark example).
- Edition & portability: Rust edition `2021` (no `let`-chains), no GPU, window, filesystem, thread, wall-clock, or OS dependencies; `wasm32`-ready.
- Safety: `#![forbid(unsafe_code)]` is enforced directly in `src/lib.rs`.

## 3. Concepts and Invariants

- **Ownership & storage:** `EntityStore` has one owner (no `Rc`/`RefCell`). Living entities are stored in a contiguous `Vec<Entity>` strictly sorted by ascending `EntityId`. No `HashMap` or `HashSet` is used anywhere in the crate.
- **Session-unique `EntityId`:** Allocated sequentially starting at `1` (`u64`), refusing allocation at `u64::MAX` (`SpawnError::IdExhausted`). Dead or removed IDs are never reused. Because IDs are strictly increasing, `spawn()` appends in O(1) while preserving sorted order, and `get()`/`get_mut()`/`remove()` use O(log N) binary search. Callers using `get_mut()` must **not** mutate `Entity::id`.
- **Coordinate & orientation convention:** Matches `zc-world`, `zc-physics`, and `zc-sim`:
  - Feet-centre `(x, y, z)` where `y = aabb.min.y`.
  - `yaw = 0.0` faces `-Z` (North); `+yaw` turns right toward `+X` East.
  - `yaw_forward_xz(yaw) = (yaw.sin(), -yaw.cos())`.
- **Collision scope (v1) & velocity clamp:** Entities collide with world blocks via `zc_physics::move_and_collide` (including automatic `STEP_HEIGHT = 0.6` slab step-assist), **not** with each other in v1. Every velocity component is sanitized (non-finite -> `0.0`) and clamped to `[-TERMINAL_VELOCITY, TERMINAL_VELOCITY]` (`±54.0` blocks/s, max `2.7` blocks/tick per axis) on knockback and physics entry, preventing knockback-stacking launches, horizontal sweep DoS, and tunneling.
- **Unloaded chunk freeze:** Before stepping an entity, `EntityStore::tick` checks `world.contains_chunk(entity.feet.block_pos().chunk_pos())`. If `false`, the entity is completely frozen for that tick (no movement, no gravity, no AI, no damage, no `age_ticks` increment, and no RNG consumption).
- **Void rule below `MIN_Y` (`-64`):** Any entity in a loaded chunk with `feet.y < -64.0` takes `VOID_DAMAGE_PER_TICK = 4.0` HP per tick (`DamageSource::Void`) until dead. Void damage does not trigger flee or consume RNG.
- **Fall damage rule (pinned v1):**
  - `fall_distance` accumulates `-moved.actual_delta.y` while falling in `Medium::Air`; entering or sweeping vertically through water or lava (checked pre-move, post-move, and across downward vertical sweeps so shallow 1-block pools and high-speed passes break falls) resets `fall_distance = 0.0` and prevents fall damage.
  - On dry landing (`!was_on_ground && moved.on_ground && !touched_fluid && fall_distance > 0.0`), emits `EntityEvent::Landed { id, fall_blocks }` and evaluates `compute_fall_damage(fall_blocks, impact_speed)`:
    - `0.0` if `fall_blocks <= 3.0` (`FALL_SAFE_BLOCKS`) or downward landing speed `< 12.0` blocks/s (`FALL_SPEED_THRESHOLD`).
    - Otherwise `floor(fall_blocks - 3.0)` HP (`4.0` blocks -> `1.0` HP, `5.0` -> `2.0`, `8.0` -> `5.0`, `10.0` -> `7.0`, `23.0` -> `20.0`).
- **Lava contact damage:** While `query_aabb_medium` reports `in_lava`, the entity takes `LAVA_DAMAGE_PER_TICK = 1.0` HP every tick (`DamageSource::Lava`). Passive mobs trigger flee once on lava entry and retain that flee heading instead of re-rolling RNG every tick.
- **Swim buoyancy:** In water or lava, entities use `zc_physics::fluid_constants(dominant)` and actively apply upward `swim_thrust` against scaled gravity with fluid drag, clamped to `[-max_speed, max_speed]`. When horizontally blocked while actively steering with head in `Medium::Air` and clear 1-block landing space above the bank ahead, a shoreline exit boost (`JUMP_VELOCITY * 0.75`) assists climbing onto 1-block banks without bobbing infinitely against 2+ block walls. No drowning in v1.
- **AI rules (deterministic, seeded PRNG):**
  - **Pig & Villager:** Alternate between `Idle` (`20..=80` ticks = 1–4 s, with periodic look-around yaw turns every `15..=35` ticks within `±PI/3`) and `Wander` (`40..=100` ticks = 2–5 s at `walk_speed`). Non-fatal damage triggers `Flee` (`40` ticks = 2.0 s at `1.6x` walk speed) away from the damage origin (or random heading if originless).
  - **Drop, lava, wall & unloaded-chunk avoidance:** Grounded `Wander` and `Flee` probe ahead at `half_width + 0.15` and `half_width + 0.6` blocks (`DROP_PROBE_AHEAD`). `is_drop_ahead` checks actual surface support depth `feet.y - surface_aabb.max.y <= 3.0` (`DROP_AVOID_DEPTH`, accurate for both full blocks and slabs). `Wander` halts to `Idle` on drops > 3.0 blocks, lava ahead (when not already in lava), unloaded chunk borders, or horizontal wall contact. `Flee` probes deterministic escape headings (`+PI`, `+PI/2`, `-PI/2`) when blocked or facing a hazard and halts to `Idle` if boxed in on all sides. `Zombie` ignores drop/lava avoidance while `Chase` is active.
  - **Zombie:** Enters `Chase` when `player_pos` is `Some(p)` (finite) with horizontal distance `<= 16.0` blocks (`ZOMBIE_CHASE_RANGE`) and `|p.y - feet.y| <= 4.0` blocks (`ZOMBIE_HEIGHT_BAND`). Steers directly toward `p` at `2.8` blocks/s (`ZOMBIE_CHASE_SPEED`). When grounded in air, horizontally blocked without stepping up, and verified to have headroom + clear 1-block landing space ahead, jumps with `JUMP_VELOCITY` (`8.4` blocks/s) to clear 1-block walls without jump-spamming against 2+ block walls or low ceilings. Attacks when 3D distance `<= 1.6` blocks (`ZOMBIE_ATTACK_RANGE`) and `attack_cooldown_ticks == 0`, emitting `EntityEvent::AttackPlayer { attacker, kind: Zombie, damage: 3.0 }` and setting `attack_cooldown_ticks = 20` (exact 20-tick interval). Reverts to `Idle`/`Wander` outside range or height band. Daylight burning is deferred.
- **Natural surface spawning (`spawn_natural_around` / `spawn_natural_kind_around`):**
  - Bounds attempts by `count.min(remaining_capacity) * 8` (`NATURAL_SPAWN_ATTEMPTS_PER_ENTITY`) so huge `count` values cannot hang on unloaded worlds.
  - Samples `(angle, r = radius * sqrt(u))` around `center`, rejecting non-finite or out-of-`i32`-bounds candidates, then snaps to block column center `(bx + 0.5, bz + 0.5)`.
  - Rejects unloaded chunks, empty heightmap columns (`-65`), fluid or non-colliding top blocks, obstructed AABBs (`!is_aabb_free`), fluid-overlapping AABBs, and AABBs overlapping already-living entities (no stacking).
  - Places `feet.y` on `block_collision_aabb(...).max.y` (works on full cubes and slabs).
  - Stops early when `count` is reached or `EntityStore` hits `capacity_limit`, returning `NaturalSpawnReport { spawned, attempts, failures, cap_reached }`.
- **Determinism:** Identical seed + identical world + identical spawn/damage/tick inputs produce bit-for-bit identical `EntitySnapshot` streams, `EntityEvent` streams, and `snapshot_hash()` on the same platform. No `f64::mul_add`, no `HashMap`, no wall clock.

## 4. Public API Reference

### Constants

```rust
pub const TICK_DT: f64 = zc_physics::constants::DEFAULT_TICK_DT; // 0.05
pub const TICKS_PER_SECOND: u32 = 20;
pub const MAX_ENTITIES: usize = 1024;
pub const MAX_EVENTS_PER_TICK: usize = 2048;
pub const WANDER_WALK_MIN_TICKS: u16 = 40;
pub const WANDER_WALK_MAX_TICKS: u16 = 100;
pub const WANDER_IDLE_MIN_TICKS: u16 = 20;
pub const WANDER_IDLE_MAX_TICKS: u16 = 80;
pub const LOOK_AROUND_MIN_TICKS: u16 = 15;
pub const LOOK_AROUND_MAX_TICKS: u16 = 35;
pub const FLEE_SPEED_MULTIPLIER: f64 = 1.6;
pub const FLEE_DURATION_TICKS: u16 = 40;
pub const ZOMBIE_CHASE_RANGE: f64 = 16.0;
pub const ZOMBIE_HEIGHT_BAND: f64 = 4.0;
pub const ZOMBIE_CHASE_SPEED: f64 = 2.8;
pub const ZOMBIE_ATTACK_RANGE: f64 = 1.6;
pub const ZOMBIE_ATTACK_DAMAGE: f32 = 3.0;
pub const ZOMBIE_ATTACK_COOLDOWN_TICKS: u16 = 20;
pub const DROP_AVOID_DEPTH: i32 = 3;
pub const DROP_PROBE_AHEAD: f64 = 0.6;
pub const FALL_SAFE_BLOCKS: f64 = 3.0;
pub const FALL_SPEED_THRESHOLD: f64 = 12.0;
pub const LAVA_DAMAGE_PER_TICK: f32 = 1.0;
pub const VOID_DAMAGE_PER_TICK: f32 = 4.0;
pub const KNOCKBACK_HORIZONTAL: f64 = 6.0;
pub const KNOCKBACK_VERTICAL: f64 = 4.2;
pub const HURT_FLASH_TICKS: u8 = 10;
pub const NATURAL_SPAWN_ATTEMPTS_PER_ENTITY: usize = 8;
```

### Core Types (`types`)

```rust
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntityId(u64);
impl EntityId {
    pub const fn new(raw: u64) -> Self;
    pub const fn get(self) -> u64;
}
impl fmt::Display for EntityId { ... }

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum EntityKind { Pig, Zombie, Villager, ItemDrop }
impl EntityKind {
    pub const SPAWNABLE_V1: [Self; 3];
    pub const fn key(self) -> &'static str;        // "zc:pig", "zc:zombie", "zc:villager", "zc:item_drop"
    pub fn from_key(raw: &str) -> Option<Self>;    // accepts "pig" or "zc:pig"
    pub const fn width(self) -> f64;               // Pig 0.9, Zombie/Villager 0.6, ItemDrop 0.25
    pub const fn height(self) -> f64;              // Pig 0.9, Zombie/Villager 1.95, ItemDrop 0.25
    pub const fn max_health(self) -> f32;          // Pig 10.0, Zombie/Villager 20.0, ItemDrop 5.0
    pub const fn walk_speed(self) -> f64;          // Pig 2.2, Zombie/Villager 2.0, ItemDrop 0.0
    pub const fn is_spawnable_v1(self) -> bool;
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum AiState {
    Idle { remaining_ticks: u16, look_cooldown_ticks: u16 },
    Wander { remaining_ticks: u16, heading_yaw: f64 },
    Flee { remaining_ticks: u16, heading_yaw: f64 },
    Chase,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Entity {
    pub id: EntityId,
    pub kind: EntityKind,
    pub feet: Vec3,
    pub velocity: Vec3,
    pub yaw: f64,
    pub health: f32,
    pub max_health: f32,
    pub on_ground: bool,
    pub age_ticks: u64,
    pub hurt_flash_ticks: u8,
    pub attack_cooldown_ticks: u16,
    pub fall_distance: f64,
    pub ai_state: AiState,
    // plus private physics contact flag
}
impl Entity {
    pub fn aabb(&self) -> Aabb;
    pub const fn snapshot(&self) -> EntitySnapshot;
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct EntitySnapshot {
    pub id: EntityId,
    pub kind: EntityKind,
    pub feet: Vec3,
    pub yaw: f64,
    pub health: f32,
    pub max_health: f32,
    pub hurt_flash_ticks: u8,
}
impl EntitySnapshot {
    pub fn aabb(&self) -> Aabb;
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum DamageSource {
    Attack { origin: Vec3 },
    Fall,
    Lava,
    Void,
    Generic { origin: Option<Vec3> },
}
impl DamageSource {
    pub const fn knockback_origin(self) -> Option<Vec3>;
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct DamageOutcome {
    pub dealt: f32,
    pub remaining_health: f32,
    pub died: bool,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum EntityEvent {
    Spawned { id: EntityId, kind: EntityKind, pos: Vec3 },
    Damaged { id: EntityId, kind: EntityKind, amount: f32, source: DamageSource, remaining_health: f32 },
    Died { id: EntityId, kind: EntityKind, pos: Vec3, source: DamageSource },
    AttackPlayer { attacker: EntityId, kind: EntityKind, damage: f32 },
    Landed { id: EntityId, fall_blocks: f64 },
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SpawnError {
    StoreFull { capacity: usize },
    UnsupportedKind(EntityKind),
    InvalidPosition,
    IdExhausted,
}
impl fmt::Display for SpawnError { ... }
impl std::error::Error for SpawnError {}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum EntityError {
    NotFound(EntityId),
    InvalidDamageAmount,
}
impl fmt::Display for EntityError { ... }
impl std::error::Error for EntityError {}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NaturalSpawnReport {
    pub spawned: Vec<EntityId>,
    pub attempts: usize,
    pub failures: usize,
    pub cap_reached: bool,
}
```

### `EntityRng` (`rng`)

```rust
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct EntityRng { /* private */ }
impl EntityRng {
    pub const fn new(seed: u64) -> Self;
    pub const fn state(self) -> u64;
    pub fn next_u64(&mut self) -> u64;
    pub fn next_bounded(&mut self, bound: u32) -> u32;
    pub fn next_range_u16(&mut self, min: u16, max: u16) -> u16;
    pub fn next_f64(&mut self) -> f64;
    pub fn next_yaw(&mut self) -> f64;
}
```

### Free Functions (`ai`, `physics`, re-exported at root)

```rust
pub fn yaw_forward_xz(yaw: f64) -> (f64, f64);
pub fn yaw_from_delta_xz(dx: f64, dz: f64) -> f64;
pub fn is_drop_ahead(world: &World, registry: &Registry, feet: Vec3, width: f64, heading_yaw: f64) -> bool;
pub fn is_player_in_zombie_range(zombie_feet: Vec3, player_pos: Vec3) -> bool;
pub fn compute_fall_damage(fall_blocks: f64, impact_speed: f64) -> f32;
```

### `EntityStore` (`store`, re-exported at root)

```rust
#[derive(Clone, Debug)]
pub struct EntityStore { /* private */ }

impl EntityStore {
    pub fn new(seed: u64) -> Self;
    pub fn with_capacity_limit(seed: u64, capacity_limit: usize) -> Self;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub const fn capacity_limit(&self) -> usize;
    pub const fn event_limit(&self) -> usize;
    pub const fn dropped_events_last_tick(&self) -> usize;
    pub const fn tick_count(&self) -> u64;
    pub const fn rng(&self) -> &EntityRng;
    pub fn get(&self, id: EntityId) -> Option<&Entity>;
    pub fn get_mut(&mut self, id: EntityId) -> Option<&mut Entity>;
    pub fn spawn(&mut self, kind: EntityKind, pos: Vec3) -> Result<EntityId, SpawnError>;
    pub fn remove(&mut self, id: EntityId) -> Option<Entity>;
    pub fn damage(&mut self, id: EntityId, amount: f32, source: DamageSource) -> Result<DamageOutcome, EntityError>;
    pub fn drain_events(&mut self, out: &mut Vec<EntityEvent>);
    pub fn tick(&mut self, world: &World, registry: &Registry, player_pos: Option<Vec3>, events: &mut Vec<EntityEvent>);
    pub fn spawn_natural_around(&mut self, center: Vec3, radius: f64, count: usize, world: &World, registry: &Registry) -> NaturalSpawnReport;
    pub fn spawn_natural_kind_around(&mut self, kind: EntityKind, center: Vec3, radius: f64, count: usize, world: &World, registry: &Registry) -> NaturalSpawnReport;
    pub fn snapshots(&self) -> impl ExactSizeIterator<Item = EntitySnapshot> + DoubleEndedIterator + std::iter::FusedIterator + '_;
    pub fn nearest_snapshot(&self, origin: Vec3, max_distance: f64, kind_filter: Option<EntityKind>) -> Option<(EntitySnapshot, f64)>;
    pub fn snapshot_hash(&self) -> u64;
}
```

### Usage Example

```rust
use zc_entities::{EntityKind, EntityStore};
use zc_physics::Vec3;
use zc_registry::{builtin, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

let reg = Registry::builtin();
let mut world = World::new();
world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
for x in 0..16 {
    for z in 0..16 {
        world.set_block(BlockPos::new(x, 0, z), builtin::GRASS_BLOCK, &reg).unwrap();
    }
}

let mut store = EntityStore::new(42);
let _report = store.spawn_natural_around(Vec3::new(8.0, 1.0, 8.0), 6.0, 5, &world, &reg);
let mut events = Vec::new();
store.tick(&world, &reg, Some(Vec3::new(8.5, 1.0, 8.5)), &mut events);
if let Some((nearest, dist)) = store.nearest_snapshot(Vec3::new(8.5, 1.0, 8.5), 16.0, Some(EntityKind::Pig)) {
    let _ = (nearest.id, nearest.aabb(), dist);
}
```

## 5. Data Layout and Memory

Measured and test-verified bounds on `x86_64` Linux (`rustc 1.100.1`):
- `EntityId`: **8 bytes** (`#[repr(transparent)]` over `u64`).
- `EntityKind`: **1 byte**.
- `EntitySnapshot`: **<= 56 bytes** (`EntityId` + `EntityKind` + `Vec3` + `f64` + `2 × f32` + `u8` + padding).
- `Entity`: **<= 160 bytes** contiguous per living mob. At `MAX_ENTITIES = 1024`, the entire entity table occupies **<= 160 KiB** contiguous RAM.
- **Hot-path allocation behaviour:** `EntityStore::tick` performs **zero heap allocations** when the caller reuses the `events: &mut Vec<EntityEvent>` buffer (entities are updated in-place; dead entities are pruned with `Vec::retain`). `EntityStore::snapshots()` and `EntityStore::nearest_snapshot()` are zero-allocation.

## 6. Errors and Edge Cases

- **No panics on runtime inputs:** No public function panics on runtime inputs.
- **Non-finite inputs:** `spawn()` rejects non-finite positions (`SpawnError::InvalidPosition`); `damage()` rejects `NaN`, `±inf`, or `<= 0.0` (`EntityError::InvalidDamageAmount`) and sanitizes non-finite knockback origins to `DamageSource::Generic { origin: None }` so `EntityEvent` streams remain finite; `tick()` ignores non-finite `player_pos`, prunes any entity whose `health` was mutated to `<= 0.0` or `NaN`, skips non-finite `feet`, and sanitizes/clamps `velocity`, `fall_distance`, and `yaw`; `is_drop_ahead()` returns `false` on non-finite inputs or `width < 0.0`; `spawn_natural_around()` returns an empty `NaturalSpawnReport` on non-finite `center`/`radius` or `radius < 0.0` and rejects extreme radii whose candidates overflow `i32` block coordinates; `nearest_snapshot()` returns `None` on non-finite `origin`/`max_distance` or `max_distance < 0.0`; `compute_fall_damage()` returns `0.0` on non-finite inputs.
- **Store & event caps:** `spawn()` returns `Err(SpawnError::StoreFull { capacity })` once `len() >= capacity_limit` and `Err(SpawnError::IdExhausted)` at `u64::MAX`. Events beyond `MAX_EVENTS_PER_TICK` (`2048`) are dropped in strict FIFO order without growing buffers unboundedly, and `dropped_events_last_tick()` reports the exact dropped count.
- **Unsupported v1 kind:** `spawn(EntityKind::ItemDrop, ...)` returns `Err(SpawnError::UnsupportedKind(EntityKind::ItemDrop))`.
- **Unloaded chunks:** Entities in unloaded chunks are frozen; wandering/fleeing mobs halt before unloaded chunk borders; natural spawning never spawns into unloaded chunks and counts each unloaded probe as a failure.
- **`get_mut()` invariant:** Callers using `EntityStore::get_mut()` must never modify `Entity::id`; doing so breaks binary search and ascending-ID invariants.

## 7. Testing

Total test suite: **29 tests** (`1` unit test in `src/store.rs` + `27` integration tests in `crates/zc-entities/tests/entities_tests.rs` + `1` crate doc-test in `src/lib.rs`), all passing:
- `store::tests::spawn_refuses_id_exhaustion_without_consuming_rng` — verifies `SpawnError::IdExhausted` at `u64::MAX` without consuming RNG.
- `gravity_fall_and_land_on_ground` — 3-block fall lands flush at `y = 1.0`, emits `Landed`, deals 0 damage.
- `step_up_slab_via_assist` — zombie steps smoothly onto `OAK_SLAB_BOTTOM` (`y = 1.5`) via `zc-physics` step assist.
- `wall_slide_preserves_tangential_motion` — chasing zombie blocked on `+X` wall slides cleanly along `+Z`.
- `swim_buoyancy_in_water_rises_without_drowning` — pig rises in 4-deep water pool via buoyancy without drowning.
- `entity_in_unloaded_chunk_is_frozen` — midair entity in unloaded chunk does not move, fall, age, or advance AI.
- `wander_determinism_600_ticks_identical_hash_and_bounded_area` — two 600-tick runs produce identical `snapshot_hash()` and snapshots; pig remains bounded.
- `drop_avoidance_probe_and_elevated_platform_safety` — probe detects >3-block drop, allows 2-block drop, and wandering pig stays on a 6×6 elevated platform for 600 ticks.
- `zombie_chases_jumps_1_block_attacks_with_exact_cooldown_and_loses_interest` — zombie jumps 1-block wall, reaches attack range, emits `AttackPlayer` (`3.0` HP) at exact 20-tick intervals, and loses interest beyond 16 blocks or outside the 4-block height band.
- `zombie_ignores_drop_avoidance_while_chasing` — chasing zombie steps off a 10-block ledge toward the player.
- `damage_knockback_hurt_flash_flee_burst_and_death_events` — verifies `Spawned`, `Damaged`, `Died`, hurt flash (`10` ticks), knockback velocity away from origin, `1.6x` flee burst, and invalid-damage/not-found errors.
- `fall_damage_formula_table_and_simulated_drops` — pins `compute_fall_damage` formula table (including speed threshold `12.0` b/s) and simulates an 8-block drop dealing `5.0` HP.
- `water_landing_resets_fall_distance_and_prevents_fall_damage` — 12-block drop into water deals `0.0` HP fall damage.
- `lava_damage_and_void_damage_kill_entities` — verifies `1.0` HP/tick lava death (10 ticks for Pig) and `4.0` HP/tick void death below `MIN_Y`.
- `store_cap_refusal_id_non_reuse_and_ascending_snapshot_order` — verifies `StoreFull`, `UnsupportedKind(ItemDrop)`, `InvalidPosition`, ID non-reuse after death, and ascending `EntityId` snapshot order.
- `natural_spawn_finds_surface_respects_cap_and_is_deterministic` — verifies dry surface placement, water failure counting, store cap enforcement, and exact seed determinism.
- `villager_flees_when_damaged_and_natural_kind_spawns_on_slabs` — verifies `spawn_natural_kind_around` on bottom slabs (`y = 5.5`) and Villager flee trigger on damage.
- `events_are_bounded_and_type_sizes_are_compact` — verifies `MAX_EVENTS_PER_TICK` (`2048`) cap and compact struct sizes.
- `regression_f01_shallow_1_block_and_suspended_water_prevent_fall_damage` — verifies 1-block-deep water pools and 1-block suspended water sheets break high-speed falls with 0 fall damage.
- `regression_f02_knockback_stacking_and_extreme_velocity_clamped_no_tunneling` — verifies 500x knockback stacking and `1e9` velocity injection clamp cleanly to `TERMINAL_VELOCITY` without tunneling or hanging.
- `regression_f03_natural_spawn_huge_count_extreme_radius_and_anti_stacking` — verifies `count = usize::MAX` capacity bounding, `1e300`/`f64::MAX` radius rejection, and zero-radius anti-stacking.
- `regression_f04a_drop_avoidance_exact_3_block_threshold` — verifies exact 3.0-block drop allowed, 3.5-block slab and 4.0-block drops avoided, and non-finite/negative-width guards.
- `regression_f04b_lava_and_unloaded_chunk_avoidance` — verifies wandering pigs halt before 1-block lava moats and unloaded chunk borders.
- `regression_f05_flee_avoids_walls_boxed_corner_and_lava_does_not_churn_rng` — verifies fleeing pigs redirect away from walls instead of grinding and do not churn RNG on repeated lava ticks.
- `regression_f06_zombie_no_jump_spam_swim_no_ledge_loop_and_no_ceiling_step_assist` — verifies zombies do not jump-spam against 2-block walls, do not step-assist through low ceilings, and swimming pigs do not bob infinitely against 2-block pool walls.
- `regression_f07_non_finite_damage_origin_and_mutated_dead_nan_entity_cleanup` — verifies non-finite `DamageSource` origin sanitization, non-finite `velocity`/`yaw`/`fall_distance`/`player_pos` recovery, and `tick()` pruning of `0.0`/`NaN`-health entities.
- `regression_f08_event_overflow_tracks_dropped_count_and_preserves_fifo_order` — verifies strict FIFO truncation at `2048`, exact `dropped_events_last_tick()` reporting, and reset on clean tick.
- `regression_f09_selector_keys_snapshot_aabb_and_nearest_snapshot` — verifies `EntityKind::key`/`from_key`, `EntitySnapshot::aabb`, and `EntityStore::nearest_snapshot` distance/type filtering and ascending-ID tie-breaking.
- Crate-level doc-test in `src/lib.rs`.

### Benchmark (`crates/zc-entities/examples/bench_entities.rs`)

Measured in `--release` on sandbox VM (`Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, Linux `6.12.105+ x86_64`, `rustc 1.100.1`), against labelled `zc-registry`/`zc-world`/`zc-physics` test doubles:
- Workload: **100 mixed mobs** (`40` Pig, `35` Zombie, `25` Villager) in a 5×5-chunk arena with slabs, stone wall, water pond, and an active player at `(0.5, 1.0, 0.5)`, `2,000` ticks after 50 warmup ticks:
  - Total time: **`194.175 ms`** (`2,000` ticks)
  - Latency per tick (100 mobs): **`97.09 µs/tick`**
  - Latency per entity-tick: **`970.88 ns/entity-tick`**
  - Living at end: `100` | Total events: `3,275` | Final snapshot hash: `0xfcd484f1f2b9cb8d`

## 8. Known Limits and Extension Points

- **No entity-vs-entity collision:** Mobs can overlap each other after spawning in v1; soft separation impulses and combat hitboxes belong in `zc-entities` R8b.
- **No grid/A* pathfinding or line-of-sight:** Zombies steer directly toward `player_pos` within 16 blocks and jump 1-block obstacles; complex mazes or walls taller than 1 block require a future pathfinding layer.
- **R8b Drops & XP consumer contract:** `EntityKind::ItemDrop` is reserved and `EntityEvent::Died { id, kind, pos, source }` provides death position and source, but two R8b additions are required before full drops/XP:
  1. **Killer / player-kill attribution:** `DamageSource::Attack` and `EntityEvent::Died` do not yet distinguish player kills from non-player attacks or track a recent `last_player_attacker` window (e.g., player knocks mob off a cliff -> `DamageSource::Fall`).
  2. **`ItemDrop` payload & lifecycle:** Item stack ID/count, pickup delay, merge radius, and despawn timer (`age_ticks`) belong in R8b.
  3. **Overflow awareness:** Drops/XP consumers should inspect `dropped_events_last_tick()` when processing mass-kill ticks exceeding `MAX_EVENTS_PER_TICK` (`2048`).
- **`@e` selector consumer contract (`zc-commands`):**
  - `EntityKind::key()` / `EntityKind::from_key()` map `type=` selector arguments (`"zc:pig"` / `"pig"`, negated or positive).
  - `EntityStore::snapshots()` (ascending `EntityId`) and `EntityStore::nearest_snapshot(origin, max_distance, kind_filter)` support `distance=`, `type=`, `sort=nearest|furthest|arbitrary`, and `limit=` with zero allocation and deterministic tie-breaking.
  - **`name=` gap (deferred to R8b):** `Entity` and `EntitySnapshot` do not carry custom nametags yet (preserving `Copy` and `<= 56` byte snapshot layout).
- **No villager trading or professions:** `Villager` uses placeholder dimensions (`0.6 × 1.95`) and wander/flee AI until village structures and trading arrive.
- **No daylight burning or drowning:** Deferred to a future survival-rules pass (requires world time/sky-light coupling).
- **Cross-platform `sin`/`cos`/`atan2`:** Uses `std` libm `f64` trig (same caveat as `zc-sim`); `zc-replay` may quantize headings if cross-OS 1-ULP divergence matters later.

## 9. Versioning

- **Breaking changes:** Changing `TICK_DT` (`0.05`), changing AI constants/PRNG algorithm (alters replay trajectories), changing `compute_fall_damage` formula or thresholds, changing `EntityId` monotonicity/non-reuse semantics, changing `snapshot_hash()` FNV-1a stream layout, restricting `EntityStore::get_mut()` / `Entity` field visibility, or modifying fields/variants of public structs/enums.
- **On-disk/wire formats:** None defined by `zc-entities`. `snapshot_hash()` is a deterministic session/replay verification checksum.
