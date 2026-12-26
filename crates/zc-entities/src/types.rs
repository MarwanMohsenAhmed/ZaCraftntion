//! Core data types, events, and error enums for `zc-entities`.

use std::fmt;

use zc_physics::{Aabb, Vec3};

use crate::mobs::MobKind;

/// Stable, session-unique entity identifier. Never reused within a session.
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntityId(u64);

impl EntityId {
    /// Constructs an `EntityId` from a raw `u64`.
    #[must_use]
    pub const fn new(raw: u64) -> Self {
        Self(raw)
    }

    /// Returns the underlying `u64` identifier.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl fmt::Display for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Entity({})", self.0)
    }
}

/// Entity archetype in `zc-entities`.
///
/// `ItemDrop` is reserved for future stages and is rejected by v1 spawn helpers.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum EntityKind {
    /// Passive farm mob: wanders, avoids drops > 3 blocks, flees when damaged.
    Pig,
    /// Hostile mob: chases player within 16 blocks, jumps 1-block steps, attacks on cooldown.
    Zombie,
    /// Placeholder villager body with wander/flee AI (trading deferred).
    Villager,
    /// Dropped item entity (spawned via `spawn_item_drop`).
    ItemDrop,
    /// Falling gravity block (sand/gravel/...), spawned via
    /// `spawn_falling_block`; lands as a block or breaks into an item.
    FallingBlock,
    /// Ballistic arrow projectile fired from a bow or crossbow.
    Arrow,
    /// Thrown ender pearl projectile that teleports on impact.
    EnderPearl,
    /// Experience orb carrying XP points (`item_id` stores XP value).
    XpOrb,
    /// Generic mob from the 85-mob registry (`Entity::mob_kind` identifies species).
    Mob,
}

impl EntityKind {
    /// All spawnable mob kinds in R8a v1, in canonical deterministic order.
    pub const SPAWNABLE_V1: [Self; 3] = [Self::Pig, Self::Zombie, Self::Villager];

    /// Canonical namespaced identifier (`"zc:<name>"`) matching `zc-commands` selectors.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Pig => "zc:pig",
            Self::Zombie => "zc:zombie",
            Self::Villager => "zc:villager",
            Self::ItemDrop => "zc:item_drop",
            Self::FallingBlock => "zc:falling_block",
            Self::Arrow => "zc:arrow",
            Self::EnderPearl => "zc:ender_pearl",
            Self::XpOrb => "zc:xp_orb",
            Self::Mob => "zc:mob",
        }
    }

    /// Resolves a bare (`"pig"`) or namespaced (`"zc:pig"`) entity key into an `EntityKind`.
    #[must_use]
    pub fn from_key(raw: &str) -> Option<Self> {
        let name = raw.strip_prefix("zc:").unwrap_or(raw);
        match name {
            "pig" => Some(Self::Pig),
            "zombie" => Some(Self::Zombie),
            "villager" => Some(Self::Villager),
            "item_drop" => Some(Self::ItemDrop),
            "falling_block" => Some(Self::FallingBlock),
            "arrow" => Some(Self::Arrow),
            "ender_pearl" => Some(Self::EnderPearl),
            "xp_orb" => Some(Self::XpOrb),
            "mob" => Some(Self::Mob),
            _ => None,
        }
    }

    /// Horizontal AABB width in blocks.
    #[must_use]
    pub const fn width(self) -> f64 {
        match self {
            Self::Pig => 0.9,
            Self::Zombie | Self::Villager | Self::Mob => 0.6,
            Self::ItemDrop | Self::EnderPearl => 0.25,
            Self::FallingBlock => 0.98,
            Self::Arrow | Self::XpOrb => 0.5,
        }
    }

    /// Vertical AABB height in blocks.
    #[must_use]
    pub const fn height(self) -> f64 {
        match self {
            Self::Pig => 0.9,
            Self::Zombie | Self::Villager | Self::Mob => 1.95,
            Self::ItemDrop | Self::EnderPearl => 0.25,
            Self::FallingBlock => 0.98,
            Self::Arrow | Self::XpOrb => 0.5,
        }
    }

    /// Default maximum health points (HP).
    #[must_use]
    pub const fn max_health(self) -> f32 {
        match self {
            Self::Pig => 10.0,
            Self::Zombie | Self::Villager | Self::Mob => 20.0,
            Self::ItemDrop | Self::FallingBlock | Self::Arrow | Self::EnderPearl | Self::XpOrb => {
                5.0
            }
        }
    }

    /// Base horizontal walking speed in blocks/second.
    #[must_use]
    pub const fn walk_speed(self) -> f64 {
        match self {
            Self::Pig => 2.2,
            Self::Zombie | Self::Villager | Self::Mob => 2.0,
            Self::ItemDrop | Self::FallingBlock | Self::Arrow | Self::EnderPearl | Self::XpOrb => {
                0.0
            }
        }
    }

    /// Returns `true` if this kind can be spawned in R8a v1.
    #[must_use]
    pub const fn is_spawnable_v1(self) -> bool {
        matches!(self, Self::Pig | Self::Zombie | Self::Villager)
    }

    /// Returns a compact discriminant tag used for deterministic hashing.
    #[must_use]
    pub(crate) const fn hash_tag(self) -> u8 {
        match self {
            Self::Pig => 1,
            Self::Zombie => 2,
            Self::Villager => 3,
            Self::ItemDrop => 4,
            Self::FallingBlock => 5,
            Self::Arrow => 6,
            Self::EnderPearl => 7,
            Self::XpOrb => 8,
            Self::Mob => 9,
        }
    }
}

/// Per-entity AI state machine.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum AiState {
    /// Standing still, occasionally looking around before picking a new wander heading.
    Idle {
        /// `remaining_ticks`.
        remaining_ticks: u16,
        /// `look_cooldown_ticks`.
        look_cooldown_ticks: u16,
    },
    /// Walking steadily along `heading_yaw` for `remaining_ticks`.
    Wander {
        /// `remaining_ticks`.
        remaining_ticks: u16,
        /// `heading_yaw`.
        heading_yaw: f64,
    },
    /// High-speed panic flee triggered by damage (Pig and Villager).
    Flee {
        /// `remaining_ticks`.
        remaining_ticks: u16,
        /// `heading_yaw`.
        heading_yaw: f64,
    },
    /// Active pursuit of the player (Zombie only).
    Chase,
}

/// Authoritative per-entity simulation state.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Entity {
    /// Stable session-unique identifier.
    pub id: EntityId,
    /// Mob archetype.
    pub kind: EntityKind,
    /// Feet-centre position in world coordinates (`zc-physics` convention).
    pub feet: Vec3,
    /// Linear velocity in blocks/second.
    pub velocity: Vec3,
    /// Facing yaw in radians (`0.0` = `-Z` North, `+yaw` turns right toward `+X` East).
    pub yaw: f64,
    /// Current health points (`> 0.0` while alive).
    pub health: f32,
    /// Maximum health points.
    pub max_health: f32,
    /// Whether the entity is currently resting on solid support.
    pub on_ground: bool,
    /// Total simulated ticks lived (frozen ticks in unloaded chunks do not increment).
    pub age_ticks: u64,
    /// Remaining hurt-flash countdown ticks for rendering feedback.
    pub hurt_flash_ticks: u8,
    /// Remaining melee attack cooldown ticks (used by `Zombie`).
    pub attack_cooldown_ticks: u16,
    /// Accumulated downward fall distance in blocks while airborne in air.
    pub fall_distance: f64,
    /// Current AI state.
    pub ai_state: AiState,
    /// Whether the previous physics step was horizontally blocked without stepping up.
    pub(crate) blocked_horizontally: bool,
    /// Item payload for `ItemDrop` (opaque `zc-items` item id raw; 0 otherwise).
    pub item_id: u16,
    /// Item payload count for `ItemDrop`.
    pub item_count: u8,
    /// Ticks before an `ItemDrop` can be picked up (Minecraft: 10 for mined drops).
    pub pickup_delay_ticks: u16,
    /// Block payload for `FallingBlock` (raw `BlockStateId`; 0 otherwise).
    pub block_state: u16,
    /// Specific registered mob kind when spawned via `MobKind` (1 byte with niche).
    pub mob_kind: Option<MobKind>,
}

impl Entity {
    /// Returns the world-space collision AABB for this entity's current feet position.
    #[must_use]
    pub fn aabb(&self) -> Aabb {
        let (w, h) = match self.mob_kind {
            Some(mk) => {
                let def = mk.def();
                (def.width, def.height)
            }
            None => (self.kind.width(), self.kind.height()),
        };
        Aabb::from_feet_center(self.feet, w, h)
    }

    /// Builds an immutable render/replay snapshot of this entity.
    #[must_use]
    pub const fn snapshot(&self) -> EntitySnapshot {
        EntitySnapshot {
            id: self.id,
            kind: self.kind,
            feet: self.feet,
            yaw: self.yaw,
            health: self.health,
            max_health: self.max_health,
            hurt_flash_ticks: self.hurt_flash_ticks,
            item_id: self.item_id,
            item_count: self.item_count,
            block_state: self.block_state,
            mob_kind: self.mob_kind,
        }
    }
}

/// Immutable per-entity snapshot yielded in ascending `EntityId` order for render and replay.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct EntitySnapshot {
    /// `id`.
    pub id: EntityId,
    /// `kind`.
    pub kind: EntityKind,
    /// `feet`.
    pub feet: Vec3,
    /// `yaw`.
    pub yaw: f64,
    /// `health`.
    pub health: f32,
    /// `max_health`.
    pub max_health: f32,
    /// Hurt-flash countdown ticks for rendering.
    pub hurt_flash_ticks: u8,
    /// Item payload for `ItemDrop`.
    pub item_id: u16,
    /// Item payload count.
    pub item_count: u8,
    /// Block payload for `FallingBlock`.
    pub block_state: u16,
    /// Specific registered mob kind, if any.
    pub mob_kind: Option<MobKind>,
}

impl EntitySnapshot {
    /// Returns the world-space collision AABB for this snapshot's feet position and kind.
    #[must_use]
    pub fn aabb(&self) -> Aabb {
        let (w, h) = match self.mob_kind {
            Some(mk) => {
                let def = mk.def();
                (def.width, def.height)
            }
            None => (self.kind.width(), self.kind.height()),
        };
        Aabb::from_feet_center(self.feet, w, h)
    }
}

/// Cause of damage dealt to an entity.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum DamageSource {
    /// Direct attack originating from `origin` (applies knockback away from `origin`).
    Attack {
        /// Attack origin position.
        origin: Vec3,
    },
    /// Fall impact damage (no horizontal knockback).
    Fall,
    /// Lava contact damage (no horizontal knockback).
    Lava,
    /// Void damage below `zc_world::MIN_Y` (no horizontal knockback).
    Void,
    /// Generic external damage with an optional knockback origin.
    Generic {
        /// Optional knockback origin.
        origin: Option<Vec3>,
    },
}

impl DamageSource {
    /// Returns the knockback origin position, if this damage source carries one.
    #[must_use]
    pub const fn knockback_origin(self) -> Option<Vec3> {
        match self {
            Self::Attack { origin } => Some(origin),
            Self::Generic { origin } => origin,
            Self::Fall | Self::Lava | Self::Void => None,
        }
    }

    /// Replaces any non-finite knockback origin with an originless `Generic` source
    /// so non-finite floats never leak into `EntityEvent` streams.
    #[must_use]
    pub(crate) fn sanitized(self) -> Self {
        match self {
            Self::Attack { origin } if !origin.is_finite() => Self::Generic { origin: None },
            Self::Generic { origin: Some(v) } if !v.is_finite() => Self::Generic { origin: None },
            other => other,
        }
    }
}

/// Result returned by `EntityStore::damage`.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct DamageOutcome {
    /// Requested damage amount applied (health clamped at `0.0`).
    pub dealt: f32,
    /// Entity health after damage (`0.0` if died).
    pub remaining_health: f32,
    /// `true` if the entity died and was removed from the store.
    pub died: bool,
}

/// Bounded simulation event drained per tick.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum EntityEvent {
    /// An entity was spawned into the store.
    Spawned {
        /// `id`.
        id: EntityId,
        /// `kind`.
        kind: EntityKind,
        /// `pos`.
        pos: Vec3,
    },
    /// An entity took damage.
    Damaged {
        /// `id`.
        id: EntityId,
        /// `kind`.
        kind: EntityKind,
        /// `amount`.
        amount: f32,
        /// `source`.
        source: DamageSource,
        /// `remaining_health`.
        remaining_health: f32,
    },
    /// An entity died and was removed from the store.
    Died {
        /// `id`.
        id: EntityId,
        /// `kind`.
        kind: EntityKind,
        /// `pos`.
        pos: Vec3,
        /// `source`.
        source: DamageSource,
    },
    /// A hostile entity attacked the player.
    AttackPlayer {
        /// `attacker`.
        attacker: EntityId,
        /// `kind`.
        kind: EntityKind,
        /// `damage`.
        damage: f32,
    },
    /// An entity landed on solid ground after falling `fall_blocks` in air.
    Landed {
        /// Entity that landed.
        id: EntityId,
        /// Blocks fallen before landing.
        fall_blocks: f64,
    },
    /// A falling block landed in a replaceable cell: composition root
    /// places `state` at `pos` (cell coords as floats) and wakes neighbors.
    FallingLanded {
        /// Entity that landed (already removed).
        id: EntityId,
        /// Target cell (x, y, z as block coords).
        pos: Vec3,
        /// Raw block state to place.
        state: u16,
    },
    /// A falling block landed on a non-supporting occupant (torch,
    /// bottom slab, ...): occupant survives, block breaks into an item
    /// with NO loot roll (gravel never rolls flint here).
    FallingBroke {
        /// Entity that broke (already removed).
        id: EntityId,
        /// Landing position (feet).
        pos: Vec3,
        /// Raw block state that broke.
        state: u16,
    },
    /// A ballistic arrow impacted a solid block or reached ground.
    ArrowHit {
        /// Arrow entity id.
        id: EntityId,
        /// Impact coordinates.
        pos: Vec3,
        /// Arrow damage carried on impact.
        damage: f32,
    },
    /// A thrown ender pearl impacted a solid block; caller teleports thrower to `pos`.
    PearlLanded {
        /// Pearl entity id.
        id: EntityId,
        /// Safe landing coordinates.
        pos: Vec3,
    },
}

/// Typed refusal returned by `EntityStore::spawn`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SpawnError {
    /// Store reached its configured entity capacity limit.
    StoreFull {
        /// Configured store capacity.
        capacity: usize,
    },
    /// Attempted to spawn a kind not supported in R8a v1 (e.g. `EntityKind::ItemDrop`).
    UnsupportedKind(EntityKind),
    /// Position contained `NaN` or infinite coordinates.
    InvalidPosition,
    /// Session `EntityId` counter reached `u64::MAX`.
    IdExhausted,
}

impl fmt::Display for SpawnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StoreFull { capacity } => write!(f, "entity store is full (cap {capacity})"),
            Self::UnsupportedKind(kind) => write!(f, "entity kind {kind:?} is not spawnable in v1"),
            Self::InvalidPosition => write!(f, "spawn position must be finite"),
            Self::IdExhausted => write!(f, "entity id space exhausted"),
        }
    }
}

impl std::error::Error for SpawnError {}

/// Error returned by direct entity mutations such as `EntityStore::damage`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum EntityError {
    /// No living entity with the given `EntityId` exists in the store.
    NotFound(EntityId),
    /// Damage amount was `NaN`, infinite, or `<= 0.0`.
    InvalidDamageAmount,
}

impl fmt::Display for EntityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(id) => write!(f, "entity {id} not found"),
            Self::InvalidDamageAmount => write!(f, "damage amount must be finite and > 0"),
        }
    }
}

impl std::error::Error for EntityError {}

/// Outcome summary returned by natural surface spawning helpers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NaturalSpawnReport {
    /// IDs of all newly spawned entities in creation order.
    pub spawned: Vec<EntityId>,
    /// Total candidate surface attempts performed.
    pub attempts: usize,
    /// Number of candidate attempts that failed (unloaded chunk, fluid, no surface, or blocked AABB).
    pub failures: usize,
    /// `true` if spawning stopped early because the store reached its entity cap.
    pub cap_reached: bool,
}
