//! Deterministic entity simulation core for `ZaCraftntion` (R8a).
//!
//! Owns the bounded `EntityStore`, stable session-unique `EntityId` allocation,
//! fixed 20 TPS physics integration via `zc-physics`, deterministic steering AI
//! (`Pig`, `Zombie`, `Villager` placeholder), health/damage/knockback/death events,
//! ascending-ID render/replay snapshots, and deterministic natural surface spawning.
//!
//! # Usage
//!
//! ```
//! use zc_entities::{EntityKind, EntityStore};
//! use zc_physics::Vec3;
//! use zc_registry::{builtin, Registry};
//! use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};
//!
//! let reg = Registry::builtin();
//! let mut world = World::new();
//! world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
//! for x in 0..16 {
//!     for z in 0..16 {
//!         world.set_block(BlockPos::new(x, 0, z), builtin::GRASS_BLOCK, &reg).unwrap();
//!     }
//! }
//!
//! let mut store = EntityStore::new(42);
//! let pig_id = store.spawn(EntityKind::Pig, Vec3::new(8.5, 1.0, 8.5)).unwrap();
//! let mut events = Vec::new();
//! store.tick(&world, &reg, None, &mut events);
//!
//! let snap = store.snapshots().next().unwrap();
//! assert_eq!(snap.id, pig_id);
//! ```

#![forbid(unsafe_code)]

pub mod ai;
pub mod bedrock;
mod jsonc;
pub mod mob_ai;
pub mod mobs;
pub mod models;
pub mod physics;
pub mod rng;
pub mod store;
pub mod types;

pub use ai::{is_drop_ahead, is_player_in_zombie_range, yaw_forward_xz, yaw_from_delta_xz};
pub use bedrock::{
    bedrock_entity_id_for_mob, BedrockAnimation, BedrockBone, BedrockBoneChannel,
    BedrockClientEntity, BedrockCube, BedrockError, BedrockFaceUv, BedrockGeometry,
    BedrockImportReport, BedrockMobBinding, BedrockModelBox, BedrockPack,
};
pub use mob_ai::{
    can_spawn_mob, check_despawn, compute_mount_ride, step_mob_goal, try_breed_pair,
    DespawnOutcome, MobExtra, MobGoalAction, SpawnCapConfig, BABY_GROWTH_TICKS, CREEPER_FUSE_TICKS,
    MOB_LEASH_MAX_DIST,
};
pub use mobs::{resolve_mob_drops, MobArchetype, MobCategory, MobDef, MobDrop, MobKind, MOB_DEFS};
pub use models::{build_mob_model_boxes, ModelBox};
pub use physics::compute_fall_damage;
pub use rng::EntityRng;
pub use store::EntityStore;
pub use types::{
    AiState, DamageOutcome, DamageSource, Entity, EntityError, EntityEvent, EntityId, EntityKind,
    EntitySnapshot, NaturalSpawnReport, SpawnError,
};

/// Fixed simulation timestep in seconds (20 TPS), matching `zc_physics::constants::DEFAULT_TICK_DT`.
pub const TICK_DT: f64 = zc_physics::constants::DEFAULT_TICK_DT;

/// Fixed simulation tick rate in ticks per second.
pub const TICKS_PER_SECOND: u32 = 20;

/// Default maximum number of living entities in an `EntityStore`.
pub const MAX_ENTITIES: usize = 1024;

/// Maximum number of `EntityEvent` entries retained or emitted per tick.
pub const MAX_EVENTS_PER_TICK: usize = 2048;

/// Minimum wander walk duration in ticks (2.0 s at 20 TPS).
pub const WANDER_WALK_MIN_TICKS: u16 = 40;

/// Maximum wander walk duration in ticks (5.0 s at 20 TPS).
pub const WANDER_WALK_MAX_TICKS: u16 = 100;

/// Minimum wander idle duration in ticks (1.0 s at 20 TPS).
pub const WANDER_IDLE_MIN_TICKS: u16 = 20;

/// Maximum wander idle duration in ticks (4.0 s at 20 TPS).
pub const WANDER_IDLE_MAX_TICKS: u16 = 80;

/// Minimum interval between idle look-around yaw turns in ticks (0.75 s).
pub const LOOK_AROUND_MIN_TICKS: u16 = 15;

/// Maximum interval between idle look-around yaw turns in ticks (1.75 s).
pub const LOOK_AROUND_MAX_TICKS: u16 = 35;

/// Speed multiplier applied during passive mob flee bursts (`Pig` and `Villager`).
pub const FLEE_SPEED_MULTIPLIER: f64 = 1.6;

/// Duration of a passive mob flee burst in ticks (2.0 s at 20 TPS).
pub const FLEE_DURATION_TICKS: u16 = 40;

/// Maximum horizontal distance (in blocks) at which a `Zombie` chases the player.
pub const ZOMBIE_CHASE_RANGE: f64 = 16.0;

/// Maximum vertical height difference (in blocks) for `Zombie` player detection.
pub const ZOMBIE_HEIGHT_BAND: f64 = 4.0;

/// Horizontal chase speed of a `Zombie` in blocks/second.
pub const ZOMBIE_CHASE_SPEED: f64 = 2.8;

/// Maximum 3D distance (in blocks) for a `Zombie` melee attack.
pub const ZOMBIE_ATTACK_RANGE: f64 = 1.6;

/// Melee attack damage dealt by a `Zombie` in HP.
pub const ZOMBIE_ATTACK_DAMAGE: f32 = 3.0;

/// Exact cooldown between consecutive `Zombie` melee attacks in ticks (1.0 s at 20 TPS).
pub const ZOMBIE_ATTACK_COOLDOWN_TICKS: u16 = 20;

/// Maximum safe drop depth (in blocks) before wandering drop-avoidance halts movement.
pub const DROP_AVOID_DEPTH: i32 = 3;

/// Extra horizontal probe distance (in blocks) beyond half-width for drop avoidance.
pub const DROP_PROBE_AHEAD: f64 = 0.6;

/// Safe fall distance (in blocks) before fall damage begins.
pub const FALL_SAFE_BLOCKS: f64 = 3.0;

/// Minimum downward landing speed (in blocks/second) required to incur fall damage.
pub const FALL_SPEED_THRESHOLD: f64 = 12.0;

/// Lava contact damage dealt per tick in HP.
pub const LAVA_DAMAGE_PER_TICK: f32 = 1.0;

/// Void damage dealt per tick below `zc_world::MIN_Y` (`-64`) in HP.
pub const VOID_DAMAGE_PER_TICK: f32 = 4.0;

/// Horizontal knockback impulse speed (in blocks/second) applied on origin-bearing damage.
pub const KNOCKBACK_HORIZONTAL: f64 = 6.0;

/// Vertical knockback pop speed (in blocks/second) applied on origin-bearing damage.
pub const KNOCKBACK_VERTICAL: f64 = 4.2;

/// Hurt-flash counter duration set on damage in ticks (0.5 s at 20 TPS).
pub const HURT_FLASH_TICKS: u8 = 10;

/// Minimum distance from the spawn centre for hostile natural spawns.
/// Minecraft keeps hostiles 24+ blocks from the player; our loaded world
/// is smaller, so 18 still guarantees no zombie materialises in the
/// player's face (owner report 2026-12-25).
pub const HOSTILE_SPAWN_MIN_DISTANCE: f64 = 18.0;

/// Minimum distance from the spawn centre for passive natural spawns.
pub const PASSIVE_SPAWN_MIN_DISTANCE: f64 = 4.0;

/// Maximum candidate surface probes per requested entity in natural surface spawning.
pub const NATURAL_SPAWN_ATTEMPTS_PER_ENTITY: usize = 8;
