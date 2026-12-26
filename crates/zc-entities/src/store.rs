//! Single-owner, bounded, deterministic entity store (`EntityStore`).

use std::collections::BTreeMap;

use zc_physics::constants::TERMINAL_VELOCITY;
use zc_physics::{block_collision_aabb, is_aabb_free, query_aabb_medium, Aabb, Vec3};
use zc_registry::Registry;
use zc_world::{BlockPos, World, EMPTY_HEIGHTMAP_VALUE, MIN_Y};

use crate::ai::{initial_ai_state, step_ai, trigger_flee, yaw_forward_xz};
use crate::mob_ai::MobExtra;
use crate::mobs::MobKind;
use crate::physics::step_entity_physics;
use crate::rng::EntityRng;
use crate::types::{
    AiState, DamageOutcome, DamageSource, Entity, EntityError, EntityEvent, EntityId, EntityKind,
    EntitySnapshot, NaturalSpawnReport, SpawnError,
};
use crate::{
    HURT_FLASH_TICKS, KNOCKBACK_HORIZONTAL, KNOCKBACK_VERTICAL, LAVA_DAMAGE_PER_TICK, MAX_ENTITIES,
    MAX_EVENTS_PER_TICK, NATURAL_SPAWN_ATTEMPTS_PER_ENTITY, VOID_DAMAGE_PER_TICK,
    ZOMBIE_ATTACK_COOLDOWN_TICKS, ZOMBIE_ATTACK_DAMAGE, ZOMBIE_ATTACK_RANGE,
};

/// Bounded, deterministic, single-owner store for active entities.
///
/// Entities are stored in a contiguous `Vec<Entity>` strictly sorted by ascending
/// `EntityId`. No `HashMap` is used anywhere, guaranteeing deterministic tick order,
/// RNG consumption, and snapshot order.
#[derive(Clone, Debug)]
pub struct EntityStore {
    entities: Vec<Entity>,
    next_id: u64,
    capacity_limit: usize,
    event_limit: usize,
    rng: EntityRng,
    tick_count: u64,
    pending_events: Vec<EntityEvent>,
    dropped_events_pending: usize,
    dropped_events_last_tick: usize,
    extras: BTreeMap<EntityId, MobExtra>,
}

impl EntityStore {
    /// Creates a new `EntityStore` seeded with `seed` and default caps
    /// (`MAX_ENTITIES = 1024`, `MAX_EVENTS_PER_TICK = 2048`).
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self::with_capacity_limit(seed, MAX_ENTITIES)
    }

    /// Creates a new `EntityStore` with a custom maximum entity count `capacity_limit`.
    #[must_use]
    pub fn with_capacity_limit(seed: u64, capacity_limit: usize) -> Self {
        Self {
            entities: Vec::new(),
            next_id: 1,
            capacity_limit,
            event_limit: MAX_EVENTS_PER_TICK,
            rng: EntityRng::new(seed),
            tick_count: 0,
            pending_events: Vec::new(),
            dropped_events_pending: 0,
            dropped_events_last_tick: 0,
            extras: BTreeMap::new(),
        }
    }

    /// Returns the number of currently living entities.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entities.len()
    }

    /// Returns `true` if there are no living entities.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entities.is_empty()
    }

    /// Returns the configured maximum entity capacity.
    #[must_use]
    pub const fn capacity_limit(&self) -> usize {
        self.capacity_limit
    }

    /// Returns the per-tick bounded event cap.
    #[must_use]
    pub const fn event_limit(&self) -> usize {
        self.event_limit
    }

    /// Returns the number of events dropped due to `event_limit` during the most recent
    /// `tick()` or `drain_events()` call.
    #[must_use]
    pub const fn dropped_events_last_tick(&self) -> usize {
        self.dropped_events_last_tick
    }

    /// Returns the total number of ticks stepped by this store.
    #[must_use]
    pub const fn tick_count(&self) -> u64 {
        self.tick_count
    }

    /// Returns a reference to the store's deterministic PRNG.
    #[must_use]
    pub const fn rng(&self) -> &EntityRng {
        &self.rng
    }

    /// Looks up a living entity by `EntityId` in O(log N) via binary search.
    #[must_use]
    pub fn get(&self, id: EntityId) -> Option<&Entity> {
        let idx = self.entities.binary_search_by_key(&id, |e| e.id).ok()?;
        self.entities.get(idx)
    }

    /// Looks up a mutable reference to a living entity by `EntityId` in O(log N).
    ///
    /// Callers must not mutate `Entity::id` (doing so violates the ascending-ID invariant).
    pub fn get_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        let idx = self.entities.binary_search_by_key(&id, |e| e.id).ok()?;
        self.entities.get_mut(idx)
    }

    /// Spawns a new entity of `kind` at feet-centre position `pos`.
    ///
    /// Allocates a monotonically increasing `EntityId` that is never reused in this session,
    /// preserves strictly ascending `EntityId` storage order in O(1), and queues an
    /// `EntityEvent::Spawned` event (subject to `event_limit`).
    ///
    /// # Errors
    /// - `SpawnError::UnsupportedKind` if `kind` is not spawnable in v1 (`EntityKind::ItemDrop`).
    /// - `SpawnError::InvalidPosition` if `pos` contains non-finite coordinates.
    /// - `SpawnError::StoreFull` if `self.len() >= self.capacity_limit`.
    /// - `SpawnError::IdExhausted` if the `u64` ID counter has reached `u64::MAX`.
    pub fn spawn(&mut self, kind: EntityKind, pos: Vec3) -> Result<EntityId, SpawnError> {
        if !kind.is_spawnable_v1() {
            return Err(SpawnError::UnsupportedKind(kind));
        }
        if !pos.is_finite() {
            return Err(SpawnError::InvalidPosition);
        }
        if self.entities.len() >= self.capacity_limit {
            return Err(SpawnError::StoreFull {
                capacity: self.capacity_limit,
            });
        }
        if self.next_id == u64::MAX {
            return Err(SpawnError::IdExhausted);
        }

        let id = EntityId::new(self.next_id);
        self.next_id += 1;

        let yaw = self.rng.next_yaw();
        let ai_state = initial_ai_state(&mut self.rng);
        let max_health = kind.max_health();

        let entity = Entity {
            id,
            kind,
            feet: pos,
            velocity: Vec3::ZERO,
            yaw,
            health: max_health,
            max_health,
            on_ground: false,
            age_ticks: 0,
            hurt_flash_ticks: 0,
            attack_cooldown_ticks: 0,
            fall_distance: 0.0,
            ai_state,
            blocked_horizontally: false,
            item_id: 0,
            item_count: 0,
            pickup_delay_ticks: 0,
            block_state: 0,
            mob_kind: match kind {
                EntityKind::Pig => Some(MobKind::Pig),
                EntityKind::Zombie => Some(MobKind::Zombie),
                EntityKind::Villager => Some(MobKind::Villager),
                _ => None,
            },
        };
        self.entities.push(entity);
        self.push_pending_event(EntityEvent::Spawned { id, kind, pos });
        Ok(id)
    }

    /// Spawns an item-drop entity carrying (`item_id`, `count`).
    /// `item_id` is the opaque raw `zc-items` id; this crate never
    /// interprets it. Pickup delay 10 ticks, despawn at 6000 ticks
    /// (5 minutes, Minecraft), small upward pop velocity.
    ///
    /// # Errors
    /// `InvalidPosition`, `StoreFull`, or `IdExhausted` as in [`Self::spawn`].
    pub fn spawn_item_drop(
        &mut self,
        pos: Vec3,
        item_id: u16,
        count: u8,
    ) -> Result<EntityId, SpawnError> {
        if !pos.is_finite() {
            return Err(SpawnError::InvalidPosition);
        }
        if self.entities.len() >= self.capacity_limit {
            return Err(SpawnError::StoreFull {
                capacity: self.capacity_limit,
            });
        }
        if self.next_id == u64::MAX {
            return Err(SpawnError::IdExhausted);
        }
        let id = EntityId::new(self.next_id);
        self.next_id += 1;
        self.entities.push(Entity {
            id,
            kind: EntityKind::ItemDrop,
            feet: pos,
            velocity: Vec3::new(0.0, 2.0, 0.0),
            yaw: 0.0,
            health: 5.0,
            max_health: 5.0,
            on_ground: false,
            age_ticks: 0,
            hurt_flash_ticks: 0,
            attack_cooldown_ticks: 0,
            fall_distance: 0.0,
            ai_state: initial_ai_state(&mut self.rng),
            blocked_horizontally: false,
            item_id,
            item_count: count,
            pickup_delay_ticks: 10,
            block_state: 0,
            mob_kind: None,
        });
        Ok(id)
    }

    /// Spawns a falling-block entity carrying raw block state `state`
    /// at feet-centre `pos` (cell centre x/z, cell bottom y).
    /// Minecraft motion: `vy -= 0.04` b/tick^2, move, `vy *= 0.98`
    /// (terminal ~39.2 b/s). Landing emits `FallingLanded` (replaceable
    /// cell) or `FallingBroke` (torch/bottom-slab occupant survives,
    /// no loot roll); the composition root applies the outcome.
    ///
    /// # Errors
    /// `InvalidPosition`, `StoreFull`, or `IdExhausted` as in [`Self::spawn`].
    pub fn spawn_falling_block(&mut self, pos: Vec3, state: u16) -> Result<EntityId, SpawnError> {
        if !pos.is_finite() {
            return Err(SpawnError::InvalidPosition);
        }
        if self.entities.len() >= self.capacity_limit {
            return Err(SpawnError::StoreFull {
                capacity: self.capacity_limit,
            });
        }
        if self.next_id == u64::MAX {
            return Err(SpawnError::IdExhausted);
        }
        let id = EntityId::new(self.next_id);
        self.next_id += 1;
        self.entities.push(Entity {
            id,
            kind: EntityKind::FallingBlock,
            feet: pos,
            velocity: Vec3::ZERO,
            yaw: 0.0,
            health: 5.0,
            max_health: 5.0,
            on_ground: false,
            age_ticks: 0,
            hurt_flash_ticks: 0,
            attack_cooldown_ticks: 0,
            fall_distance: 0.0,
            ai_state: initial_ai_state(&mut self.rng),
            blocked_horizontally: false,
            item_id: 0,
            item_count: 0,
            pickup_delay_ticks: 0,
            block_state: state,
            mob_kind: None,
        });
        Ok(id)
    }

    /// Collects item drops within pickup range of `player_feet`
    /// (horizontal < 1.2, vertical < 1.5, delay elapsed), removing
    /// them and returning `(item_id, count)` payloads in id order.
    pub fn collect_item_drops(&mut self, player_feet: Vec3) -> Vec<(u16, u8)> {
        let mut out = Vec::new();
        self.entities.retain(|e| {
            if e.kind != EntityKind::ItemDrop || e.pickup_delay_ticks > 0 {
                return true;
            }
            let dx = e.feet.x - player_feet.x;
            let dz = e.feet.z - player_feet.z;
            let dy = (e.feet.y - player_feet.y).abs();
            if dx * dx + dz * dz < 1.44 && dy < 1.5 {
                out.push((e.item_id, e.item_count));
                false
            } else {
                true
            }
        });
        out
    }

    /// Spawns a ballistic arrow entity with initial velocity (blocks/tick) and damage.
    ///
    /// # Errors
    /// `InvalidPosition`, `StoreFull`, or `IdExhausted` as in [`Self::spawn`].
    pub fn spawn_arrow(
        &mut self,
        pos: Vec3,
        velocity: Vec3,
        damage: f32,
    ) -> Result<EntityId, SpawnError> {
        if !pos.is_finite() || !velocity.is_finite() {
            return Err(SpawnError::InvalidPosition);
        }
        if self.entities.len() >= self.capacity_limit {
            return Err(SpawnError::StoreFull {
                capacity: self.capacity_limit,
            });
        }
        if self.next_id == u64::MAX {
            return Err(SpawnError::IdExhausted);
        }
        let id = EntityId::new(self.next_id);
        self.next_id += 1;
        let dmg = damage.max(0.5);
        self.entities.push(Entity {
            id,
            kind: EntityKind::Arrow,
            feet: pos,
            velocity,
            yaw: 0.0,
            health: dmg,
            max_health: dmg,
            on_ground: false,
            age_ticks: 0,
            hurt_flash_ticks: 0,
            attack_cooldown_ticks: 0,
            fall_distance: 0.0,
            ai_state: initial_ai_state(&mut self.rng),
            blocked_horizontally: false,
            item_id: 0,
            item_count: 0,
            pickup_delay_ticks: 0,
            block_state: 0,
            mob_kind: None,
        });
        Ok(id)
    }

    /// Spawns a thrown ender pearl entity with initial velocity (blocks/tick).
    ///
    /// # Errors
    /// `InvalidPosition`, `StoreFull`, or `IdExhausted` as in [`Self::spawn`].
    pub fn spawn_ender_pearl(&mut self, pos: Vec3, velocity: Vec3) -> Result<EntityId, SpawnError> {
        if !pos.is_finite() || !velocity.is_finite() {
            return Err(SpawnError::InvalidPosition);
        }
        if self.entities.len() >= self.capacity_limit {
            return Err(SpawnError::StoreFull {
                capacity: self.capacity_limit,
            });
        }
        if self.next_id == u64::MAX {
            return Err(SpawnError::IdExhausted);
        }
        let id = EntityId::new(self.next_id);
        self.next_id += 1;
        self.entities.push(Entity {
            id,
            kind: EntityKind::EnderPearl,
            feet: pos,
            velocity,
            yaw: 0.0,
            health: 5.0,
            max_health: 5.0,
            on_ground: false,
            age_ticks: 0,
            hurt_flash_ticks: 0,
            attack_cooldown_ticks: 0,
            fall_distance: 0.0,
            ai_state: initial_ai_state(&mut self.rng),
            blocked_horizontally: false,
            item_id: 0,
            item_count: 0,
            pickup_delay_ticks: 0,
            block_state: 0,
            mob_kind: None,
        });
        Ok(id)
    }

    /// Spawns an experience orb carrying `xp_value` points.
    ///
    /// # Errors
    /// `InvalidPosition`, `StoreFull`, or `IdExhausted` as in [`Self::spawn`].
    pub fn spawn_xp_orb(&mut self, pos: Vec3, xp_value: u16) -> Result<EntityId, SpawnError> {
        if !pos.is_finite() {
            return Err(SpawnError::InvalidPosition);
        }
        if self.entities.len() >= self.capacity_limit {
            return Err(SpawnError::StoreFull {
                capacity: self.capacity_limit,
            });
        }
        if self.next_id == u64::MAX {
            return Err(SpawnError::IdExhausted);
        }
        let id = EntityId::new(self.next_id);
        self.next_id += 1;
        self.entities.push(Entity {
            id,
            kind: EntityKind::XpOrb,
            feet: pos,
            velocity: Vec3::new(0.0, 0.15, 0.0),
            yaw: 0.0,
            health: 5.0,
            max_health: 5.0,
            on_ground: false,
            age_ticks: 0,
            hurt_flash_ticks: 0,
            attack_cooldown_ticks: 0,
            fall_distance: 0.0,
            ai_state: initial_ai_state(&mut self.rng),
            blocked_horizontally: false,
            item_id: xp_value,
            item_count: 1,
            pickup_delay_ticks: 2,
            block_state: 0,
            mob_kind: None,
        });
        Ok(id)
    }

    /// Spawns any of the 85 registered Minecraft mobs by [`MobKind`], attaching
    /// its default [`MobExtra`] record.
    ///
    /// # Errors
    /// Returns [`SpawnError::StoreFull`], [`SpawnError::InvalidPosition`], or
    /// [`SpawnError::IdExhausted`] on invalid input or capacity limits.
    pub fn spawn_mob(&mut self, mob_kind: MobKind, pos: Vec3) -> Result<EntityId, SpawnError> {
        if !pos.is_finite() {
            return Err(SpawnError::InvalidPosition);
        }
        if self.entities.len() >= self.capacity_limit {
            return Err(SpawnError::StoreFull {
                capacity: self.capacity_limit,
            });
        }
        if self.next_id == u64::MAX {
            return Err(SpawnError::IdExhausted);
        }
        let id = EntityId::new(self.next_id);
        self.next_id += 1;
        let def = mob_kind.def();
        let kind = match mob_kind {
            MobKind::Pig => EntityKind::Pig,
            MobKind::Zombie => EntityKind::Zombie,
            MobKind::Villager => EntityKind::Villager,
            _ => EntityKind::Mob,
        };
        let yaw = self.rng.next_yaw();
        let ai_state = initial_ai_state(&mut self.rng);
        let entity = Entity {
            id,
            kind,
            feet: pos,
            velocity: Vec3::ZERO,
            yaw,
            health: def.max_health,
            max_health: def.max_health,
            on_ground: false,
            age_ticks: 0,
            hurt_flash_ticks: 0,
            attack_cooldown_ticks: 0,
            fall_distance: 0.0,
            ai_state,
            blocked_horizontally: false,
            item_id: 0,
            item_count: 0,
            pickup_delay_ticks: 0,
            block_state: 0,
            mob_kind: Some(mob_kind),
        };
        self.entities.push(entity);
        self.extras.insert(id, MobExtra::new(mob_kind));
        Ok(id)
    }

    /// Spawns a mob from a `zc-items` spawn egg key (e.g. `"zc:creeper_spawn_egg"`).
    ///
    /// # Errors
    /// Returns [`SpawnError::UnsupportedKind`] if `egg_key` is not a valid spawn egg,
    /// or standard spawn errors on capacity/position failure.
    pub fn spawn_from_egg(&mut self, egg_key: &str, pos: Vec3) -> Result<EntityId, SpawnError> {
        let Some(mob_kind) = MobKind::from_spawn_egg_key(egg_key) else {
            return Err(SpawnError::UnsupportedKind(EntityKind::Mob));
        };
        self.spawn_mob(mob_kind, pos)
    }

    /// Returns the extended mob state for `id`, if present.
    #[must_use]
    pub fn extra(&self, id: EntityId) -> Option<&MobExtra> {
        self.extras.get(&id)
    }

    /// Returns mutable extended mob state for `id`, if present.
    pub fn extra_mut(&mut self, id: EntityId) -> Option<&mut MobExtra> {
        self.extras.get_mut(&id)
    }

    /// Returns all extended mob records in deterministic `EntityId` order.
    #[must_use]
    pub const fn extras(&self) -> &BTreeMap<EntityId, MobExtra> {
        &self.extras
    }

    /// Collects all experience orbs within pickup range of `player_feet` and returns total XP gained.
    pub fn collect_xp_orbs(&mut self, player_feet: Vec3) -> u32 {
        let mut total = 0u32;
        self.entities.retain(|e| {
            if e.kind != EntityKind::XpOrb || e.pickup_delay_ticks > 0 {
                return true;
            }
            let dx = e.feet.x - player_feet.x;
            let dz = e.feet.z - player_feet.z;
            let dy = (e.feet.y - player_feet.y).abs();
            if dx * dx + dz * dz < 2.25 && dy < 1.8 {
                total = total.saturating_add(u32::from(e.item_id));
                false
            } else {
                true
            }
        });
        total
    }

    /// Removes an entity by `EntityId` without emitting a `Died` event.
    /// Returns the removed `Entity` if it existed.
    pub fn remove(&mut self, id: EntityId) -> Option<Entity> {
        let idx = self.entities.binary_search_by_key(&id, |e| e.id).ok()?;
        Some(self.entities.remove(idx))
    }

    /// Deals `amount` damage to entity `id` from `source`.
    ///
    /// Applies hurt-flash, knockback impulse away from `source.knockback_origin()` (if present),
    /// flee burst for `Pig`/`Villager`, and removes the entity immediately if `health <= 0.0`.
    /// Emits `EntityEvent::Damaged` (and `EntityEvent::Died` on death) into the pending event queue.
    /// Non-finite knockback origins are sanitized to `DamageSource::Generic { origin: None }`.
    ///
    /// # Errors
    /// - `EntityError::InvalidDamageAmount` if `!amount.is_finite() || amount <= 0.0`.
    /// - `EntityError::NotFound` if `id` is not a living entity in this store.
    pub fn damage(
        &mut self,
        id: EntityId,
        amount: f32,
        source: DamageSource,
    ) -> Result<DamageOutcome, EntityError> {
        if !amount.is_finite() || amount <= 0.0 {
            return Err(EntityError::InvalidDamageAmount);
        }
        let source = source.sanitized();
        let idx = self
            .entities
            .binary_search_by_key(&id, |e| e.id)
            .map_err(|_| EntityError::NotFound(id))?;

        let (kind, pos, remaining_health, died) = {
            let entity = &mut self.entities[idx];
            apply_damage_to_entity(entity, amount, source, &mut self.rng);
            (
                entity.kind,
                entity.feet,
                entity.health,
                entity.health <= 0.0,
            )
        };

        self.push_pending_event(EntityEvent::Damaged {
            id,
            kind,
            amount,
            source,
            remaining_health,
        });

        if died {
            self.entities.remove(idx);
            self.push_pending_event(EntityEvent::Died {
                id,
                kind,
                pos,
                source,
            });
        }

        Ok(DamageOutcome {
            dealt: amount,
            remaining_health,
            died,
        })
    }

    /// Drains any pending events (e.g. from `spawn` or `damage`) into `out`,
    /// bounded by `self.event_limit()`, updating `dropped_events_last_tick()`.
    pub fn drain_events(&mut self, out: &mut Vec<EntityEvent>) {
        out.clear();
        let mut dropped = self.dropped_events_pending;
        self.dropped_events_pending = 0;
        for ev in self.pending_events.drain(..) {
            if out.len() >= self.event_limit {
                dropped = dropped.saturating_add(1);
            } else {
                out.push(ev);
            }
        }
        self.dropped_events_last_tick = dropped;
    }

    /// Advances all living entities by one fixed 20 TPS tick (`TICK_DT = 0.05` s).
    ///
    /// Clears `events`, drains any pending events from prior `spawn`/`damage` calls,
    /// steps all entities in strictly ascending `EntityId` order, emits tick events
    /// up to `self.event_limit()`, and removes entities that died during the tick.
    pub fn tick(
        &mut self,
        world: &World,
        registry: &Registry,
        player_pos: Option<Vec3>,
        events: &mut Vec<EntityEvent>,
    ) {
        self.drain_events(events);
        let player_pos = player_pos.filter(|p| p.is_finite());
        let event_limit = self.event_limit;
        let mut dropped = self.dropped_events_last_tick;
        let mut any_died = false;

        for entity in &mut self.entities {
            if tick_single_entity(
                entity,
                world,
                registry,
                player_pos,
                &mut self.rng,
                events,
                event_limit,
                &mut dropped,
            ) {
                any_died = true;
            }
        }

        if any_died {
            self.entities.retain(|e| e.health > 0.0);
        }
        self.dropped_events_last_tick = dropped;
        self.tick_count = self.tick_count.saturating_add(1);
    }

    /// Spawns up to `count` mixed mobs (`Pig`, `Zombie`, `Villager`, chosen deterministically
    /// via the store's PRNG) on valid dry solid surfaces within `radius` blocks of `center`.
    pub fn spawn_natural_around(
        &mut self,
        center: Vec3,
        radius: f64,
        count: usize,
        world: &World,
        registry: &Registry,
    ) -> NaturalSpawnReport {
        self.spawn_natural_impl(None, center, radius, count, world, registry)
    }

    /// Spawns up to `count` mobs of a specific `kind` on valid dry solid surfaces within
    /// `radius` blocks of `center`.
    pub fn spawn_natural_kind_around(
        &mut self,
        kind: EntityKind,
        center: Vec3,
        radius: f64,
        count: usize,
        world: &World,
        registry: &Registry,
    ) -> NaturalSpawnReport {
        self.spawn_natural_impl(Some(kind), center, radius, count, world, registry)
    }

    fn spawn_natural_impl(
        &mut self,
        fixed_kind: Option<EntityKind>,
        center: Vec3,
        radius: f64,
        count: usize,
        world: &World,
        registry: &Registry,
    ) -> NaturalSpawnReport {
        let mut report = NaturalSpawnReport::default();
        if count == 0 || !center.is_finite() || !radius.is_finite() || radius < 0.0 {
            return report;
        }
        if let Some(k) = fixed_kind {
            if !k.is_spawnable_v1() {
                return report;
            }
        }
        let remaining_cap = self.capacity_limit.saturating_sub(self.entities.len());
        if remaining_cap == 0 {
            report.cap_reached = true;
            return report;
        }

        let effective_count = count.min(remaining_cap);
        let max_attempts = effective_count.saturating_mul(NATURAL_SPAWN_ATTEMPTS_PER_ENTITY);
        let min_i32 = f64::from(i32::MIN);
        let max_i32 = f64::from(i32::MAX);

        for _ in 0..max_attempts {
            if report.spawned.len() >= count {
                break;
            }
            if self.entities.len() >= self.capacity_limit {
                report.cap_reached = true;
                break;
            }

            report.attempts += 1;
            let kind = if let Some(k) = fixed_kind {
                k
            } else {
                let pick = self.rng.next_bounded(3) as usize;
                EntityKind::SPAWNABLE_V1[pick]
            };

            let angle = self.rng.next_f64() * std::f64::consts::TAU;
            // Annulus sampling: when the caller asks for a wide area,
            // hostiles never spawn inside HOSTILE_SPAWN_MIN_DISTANCE of
            // the centre (the player) and passives keep a small
            // personal space. A caller that explicitly scopes a small
            // radius (<= the exclusion distance, e.g. radius 0 at an
            // exact spot) gets plain disc sampling inside that scope.
            let min_dist = if kind == EntityKind::Zombie {
                crate::HOSTILE_SPAWN_MIN_DISTANCE
            } else {
                crate::PASSIVE_SPAWN_MIN_DISTANCE
            };
            let dist = if radius > min_dist {
                (min_dist * min_dist
                    + self.rng.next_f64() * (radius * radius - min_dist * min_dist))
                    .sqrt()
            } else {
                radius * self.rng.next_f64().sqrt()
            };
            let cand_x = center.x + dist * angle.cos();
            let cand_z = center.z + dist * angle.sin();
            if !cand_x.is_finite() || !cand_z.is_finite() {
                report.failures += 1;
                continue;
            }
            let fx = cand_x.floor();
            let fz = cand_z.floor();
            if fx < min_i32 || fx > max_i32 || fz < min_i32 || fz > max_i32 {
                report.failures += 1;
                continue;
            }
            let col_pos = Vec3::new(cand_x, center.y, cand_z).block_pos();

            let Some(feet) = find_surface_feet(world, registry, col_pos.x, col_pos.z, kind) else {
                report.failures += 1;
                continue;
            };

            // Prevent stacking newly spawned mobs inside already-living entities.
            let mob_aabb = Aabb::from_feet_center(feet, kind.width(), kind.height());
            if self.entities.iter().any(|e| e.aabb().intersects(mob_aabb)) {
                report.failures += 1;
                continue;
            }

            match self.spawn(kind, feet) {
                Ok(id) => report.spawned.push(id),
                Err(SpawnError::StoreFull { .. } | SpawnError::IdExhausted) => {
                    report.cap_reached = true;
                    break;
                }
                Err(_) => {
                    report.failures += 1;
                }
            }
        }
        if report.spawned.len() < count && self.entities.len() >= self.capacity_limit {
            report.cap_reached = true;
        }
        report
    }

    /// Returns a zero-allocation iterator of `EntitySnapshot`s in strictly ascending `EntityId` order.
    pub fn snapshots(
        &self,
    ) -> impl ExactSizeIterator<Item = EntitySnapshot>
           + DoubleEndedIterator
           + std::iter::FusedIterator
           + '_ {
        self.entities.iter().map(Entity::snapshot)
    }

    /// Finds the nearest living entity snapshot within `max_distance` blocks (3D feet distance)
    /// of `origin`, optionally filtered by `kind_filter`.
    ///
    /// Zero-allocation O(N) scan with deterministic tie-breaking by lowest ascending `EntityId`.
    /// Returns `None` if `origin` or `max_distance` is non-finite, `max_distance < 0.0`, or no
    /// living entity matches.
    #[must_use]
    pub fn nearest_snapshot(
        &self,
        origin: Vec3,
        max_distance: f64,
        kind_filter: Option<EntityKind>,
    ) -> Option<(EntitySnapshot, f64)> {
        if !origin.is_finite() || !max_distance.is_finite() || max_distance < 0.0 {
            return None;
        }
        let max_dist_sq = max_distance * max_distance;
        let mut best: Option<(EntitySnapshot, f64)> = None;
        for entity in &self.entities {
            if let Some(required) = kind_filter {
                if entity.kind != required {
                    continue;
                }
            }
            if !entity.feet.is_finite() {
                continue;
            }
            let dist_sq = (entity.feet - origin).length_squared();
            if dist_sq <= max_dist_sq && best.is_none_or(|(_, best_sq)| dist_sq < best_sq) {
                best = Some((entity.snapshot(), dist_sq));
            }
        }
        best.map(|(snap, dist_sq)| (snap, dist_sq.sqrt()))
    }

    /// Computes a deterministic 64-bit FNV-1a hash over all current entity snapshots
    /// in ascending `EntityId` order (using IEEE-754 bit patterns for floats).
    #[must_use]
    pub fn snapshot_hash(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mix = |hash: &mut u64, bytes: &[u8]| {
            for &b in bytes {
                *hash ^= u64::from(b);
                *hash = hash.wrapping_mul(0x0100_0000_01b3);
            }
        };
        for snap in self.snapshots() {
            mix(&mut h, &snap.id.get().to_le_bytes());
            mix(&mut h, &[snap.kind.hash_tag()]);
            mix(&mut h, &snap.feet.x.to_bits().to_le_bytes());
            mix(&mut h, &snap.feet.y.to_bits().to_le_bytes());
            mix(&mut h, &snap.feet.z.to_bits().to_le_bytes());
            mix(&mut h, &snap.yaw.to_bits().to_le_bytes());
            mix(&mut h, &snap.health.to_bits().to_le_bytes());
            mix(&mut h, &snap.max_health.to_bits().to_le_bytes());
            mix(&mut h, &[snap.hurt_flash_ticks]);
        }
        h
    }

    fn push_pending_event(&mut self, event: EntityEvent) {
        push_bounded_event(
            &mut self.pending_events,
            self.event_limit,
            event,
            &mut self.dropped_events_pending,
        );
    }
}

/// Steps a single entity by one tick; returns `true` if the entity died on this tick.
#[allow(clippy::too_many_arguments)]
fn tick_single_entity(
    entity: &mut Entity,
    world: &World,
    registry: &Registry,
    player_pos: Option<Vec3>,
    rng: &mut EntityRng,
    events: &mut Vec<EntityEvent>,
    event_limit: usize,
    dropped: &mut usize,
) -> bool {
    if !entity.health.is_finite() || entity.health <= 0.0 {
        entity.health = 0.0;
        return true;
    }
    if !entity.feet.is_finite() {
        return false;
    }

    let chunk_pos = entity.feet.block_pos().chunk_pos();
    if !world.contains_chunk(chunk_pos) {
        return false;
    }

    entity.age_ticks = entity.age_ticks.saturating_add(1);
    entity.pickup_delay_ticks = entity.pickup_delay_ticks.saturating_sub(1);
    // Item drops despawn after 5 minutes (6000 ticks).
    if entity.kind == EntityKind::ItemDrop && entity.age_ticks > 6000 {
        entity.health = 0.0;
        return true;
    }
    entity.hurt_flash_ticks = entity.hurt_flash_ticks.saturating_sub(1);
    entity.attack_cooldown_ticks = entity.attack_cooldown_ticks.saturating_sub(1);

    if entity.feet.y < f64::from(MIN_Y)
        && apply_and_emit_damage(
            entity,
            VOID_DAMAGE_PER_TICK,
            DamageSource::Void,
            rng,
            events,
            event_limit,
            dropped,
        )
    {
        return true;
    }

    let medium = query_aabb_medium(world, registry, entity.aabb());
    if medium.in_lava
        && apply_and_emit_damage(
            entity,
            LAVA_DAMAGE_PER_TICK,
            DamageSource::Lava,
            rng,
            events,
            event_limit,
            dropped,
        )
    {
        return true;
    }

    if entity.kind == EntityKind::FallingBlock {
        return tick_falling_block(entity, world, registry, events, event_limit, dropped);
    }
    if matches!(entity.kind, EntityKind::Arrow | EntityKind::EnderPearl) {
        return tick_projectile(entity, world, registry, events, event_limit, dropped);
    }
    if entity.kind == EntityKind::XpOrb {
        return tick_xp_orb(entity, player_pos);
    }

    let steering = step_ai(entity, world, registry, player_pos, medium.in_lava, rng);
    let phys = step_entity_physics(entity, world, registry, medium, steering);

    if let Some(fall_blocks) = phys.landed_fall_blocks {
        push_bounded_event(
            events,
            event_limit,
            EntityEvent::Landed {
                id: entity.id,
                fall_blocks,
            },
            dropped,
        );
        if phys.fall_damage > 0.0
            && entity.kind != EntityKind::ItemDrop
            && apply_and_emit_damage(
                entity,
                phys.fall_damage,
                DamageSource::Fall,
                rng,
                events,
                event_limit,
                dropped,
            )
        {
            return true;
        }
    }

    maybe_zombie_attack(entity, player_pos, events, event_limit, dropped);
    false
}

/// One tick of Minecraft falling-block motion. `velocity.y` is in
/// blocks/tick for this kind only. Returns true when the entity is
/// finished (landed/broke/void) and must be removed.
fn tick_projectile(
    entity: &mut Entity,
    world: &World,
    registry: &Registry,
    events: &mut Vec<EntityEvent>,
    event_limit: usize,
    dropped: &mut usize,
) -> bool {
    if entity.age_ticks > 1200 {
        entity.health = 0.0;
        return true;
    }
    let gravity = if entity.kind == EntityKind::Arrow {
        0.05
    } else {
        0.03
    };
    let prev = entity.feet;
    let next = Vec3::new(
        prev.x + entity.velocity.x,
        prev.y + entity.velocity.y,
        prev.z + entity.velocity.z,
    );
    #[allow(clippy::cast_possible_truncation)]
    let cell = BlockPos::new(
        next.x.floor() as i32,
        next.y.floor() as i32,
        next.z.floor() as i32,
    );
    let hit_solid = cell.is_in_bounds()
        && world.contains_chunk(cell.chunk_pos())
        && registry
            .get(world.get_block(cell))
            .is_some_and(|d| d.has_collision);
    if hit_solid {
        match entity.kind {
            EntityKind::Arrow => {
                push_bounded_event(
                    events,
                    event_limit,
                    EntityEvent::ArrowHit {
                        id: entity.id,
                        pos: prev,
                        damage: entity.health,
                    },
                    dropped,
                );
            }
            EntityKind::EnderPearl => {
                push_bounded_event(
                    events,
                    event_limit,
                    EntityEvent::PearlLanded {
                        id: entity.id,
                        pos: prev,
                    },
                    dropped,
                );
            }
            _ => {}
        }
        entity.health = 0.0;
        return true;
    }
    entity.feet = next;
    entity.velocity.x *= 0.99;
    entity.velocity.z *= 0.99;
    entity.velocity.y = (entity.velocity.y - gravity) * 0.99;
    false
}

fn tick_xp_orb(entity: &mut Entity, player_pos: Option<Vec3>) -> bool {
    if entity.age_ticks > 6000 {
        entity.health = 0.0;
        return true;
    }
    if let Some(pp) = player_pos {
        let dx = pp.x - entity.feet.x;
        let dy = (pp.y + 0.5) - entity.feet.y;
        let dz = pp.z - entity.feet.z;
        let dist_sq = dx * dx + dy * dy + dz * dz;
        if dist_sq > 1e-4 && dist_sq < 64.0 {
            let dist = dist_sq.sqrt();
            let pull = 0.12 * (1.0 - dist / 8.0).max(0.1);
            entity.velocity.x += (dx / dist) * pull;
            entity.velocity.y += (dy / dist) * pull;
            entity.velocity.z += (dz / dist) * pull;
        }
    }
    entity.feet.x += entity.velocity.x;
    entity.feet.y += entity.velocity.y;
    entity.feet.z += entity.velocity.z;
    entity.velocity.x *= 0.9;
    entity.velocity.y *= 0.9;
    entity.velocity.z *= 0.9;
    false
}

fn tick_falling_block(
    entity: &mut Entity,
    world: &World,
    registry: &Registry,
    events: &mut Vec<EntityEvent>,
    event_limit: usize,
    dropped: &mut usize,
) -> bool {
    // Minecraft: gravity 0.04 b/tick^2, then move, then drag 0.98.
    entity.velocity.y -= 0.04;
    let new_y = entity.feet.y + entity.velocity.y;
    entity.velocity.y *= 0.98;

    if new_y < f64::from(MIN_Y) - 1.0 {
        entity.health = 0.0;
        return true;
    }

    // Highest collision top crossed this tick under the 0.98 footprint.
    let half = 0.49;
    let x0 = (entity.feet.x - half).floor() as i32;
    let x1 = (entity.feet.x + half).floor() as i32;
    let z0 = (entity.feet.z - half).floor() as i32;
    let z1 = (entity.feet.z + half).floor() as i32;
    let y_lo = new_y.floor() as i32 - 1;
    let y_hi = entity.feet.y.floor() as i32;
    let mut land_top: Option<f64> = None;
    for cy in y_lo..=y_hi {
        for cx in x0..=x1 {
            for cz in z0..=z1 {
                let cell = BlockPos::new(cx, cy, cz);
                if let Some(aabb) = block_collision_aabb(world, registry, cell) {
                    let top = aabb.max.y;
                    let overlaps_xz = aabb.min.x < entity.feet.x + half
                        && aabb.max.x > entity.feet.x - half
                        && aabb.min.z < entity.feet.z + half
                        && aabb.max.z > entity.feet.z - half;
                    if overlaps_xz && top <= entity.feet.y + 1e-9 && top >= new_y {
                        land_top = Some(land_top.map_or(top, |t: f64| t.max(top)));
                    }
                }
            }
        }
    }

    let Some(top) = land_top else {
        entity.feet.y = new_y;
        entity.on_ground = false;
        return false;
    };

    // Landed: target cell is the cell containing the resting feet.
    // Full-cube/top-slab support -> feet on integer boundary -> cell
    // above support. Bottom slab (top +0.5) or torch cell -> that cell
    // is occupied non-replaceable -> breaks into an item, occupant stays.
    entity.feet.y = top;
    entity.on_ground = true;
    let cell = BlockPos::new(
        entity.feet.x.floor() as i32,
        top.floor() as i32,
        entity.feet.z.floor() as i32,
    );
    let occupant = world.get_block(cell);
    let replaceable =
        occupant.is_air() || registry.get(occupant).is_some_and(|d| d.props.replaceable);
    let event = if replaceable {
        EntityEvent::FallingLanded {
            id: entity.id,
            pos: Vec3::new(f64::from(cell.x), f64::from(cell.y), f64::from(cell.z)),
            state: entity.block_state,
        }
    } else {
        EntityEvent::FallingBroke {
            id: entity.id,
            pos: entity.feet,
            state: entity.block_state,
        }
    };
    push_bounded_event(events, event_limit, event, dropped);
    entity.health = 0.0;
    true
}

fn apply_and_emit_damage(
    entity: &mut Entity,
    amount: f32,
    source: DamageSource,
    rng: &mut EntityRng,
    events: &mut Vec<EntityEvent>,
    event_limit: usize,
    dropped: &mut usize,
) -> bool {
    apply_damage_to_entity(entity, amount, source, rng);
    push_bounded_event(
        events,
        event_limit,
        EntityEvent::Damaged {
            id: entity.id,
            kind: entity.kind,
            amount,
            source,
            remaining_health: entity.health,
        },
        dropped,
    );
    if entity.health <= 0.0 {
        push_bounded_event(
            events,
            event_limit,
            EntityEvent::Died {
                id: entity.id,
                kind: entity.kind,
                pos: entity.feet,
                source,
            },
            dropped,
        );
        return true;
    }
    false
}

fn maybe_zombie_attack(
    entity: &mut Entity,
    player_pos: Option<Vec3>,
    events: &mut Vec<EntityEvent>,
    event_limit: usize,
    dropped: &mut usize,
) {
    if entity.kind != EntityKind::Zombie || !matches!(entity.ai_state, AiState::Chase) {
        return;
    }
    let Some(player) = player_pos else {
        return;
    };
    if player.is_finite()
        && entity.attack_cooldown_ticks == 0
        && (player - entity.feet).length_squared() <= ZOMBIE_ATTACK_RANGE * ZOMBIE_ATTACK_RANGE
    {
        entity.attack_cooldown_ticks = ZOMBIE_ATTACK_COOLDOWN_TICKS;
        push_bounded_event(
            events,
            event_limit,
            EntityEvent::AttackPlayer {
                attacker: entity.id,
                kind: EntityKind::Zombie,
                damage: ZOMBIE_ATTACK_DAMAGE,
            },
            dropped,
        );
    }
}

fn push_bounded_event(
    buf: &mut Vec<EntityEvent>,
    limit: usize,
    event: EntityEvent,
    dropped: &mut usize,
) {
    if buf.len() < limit {
        buf.push(event);
    } else {
        *dropped = dropped.saturating_add(1);
    }
}

fn apply_damage_to_entity(
    entity: &mut Entity,
    amount: f32,
    source: DamageSource,
    rng: &mut EntityRng,
) {
    entity.health = (entity.health - amount).max(0.0);
    entity.hurt_flash_ticks = HURT_FLASH_TICKS;

    if let Some(origin) = source.knockback_origin() {
        if origin.is_finite() && entity.feet.is_finite() {
            let dx = entity.feet.x - origin.x;
            let dz = entity.feet.z - origin.z;
            let dist_sq = dx * dx + dz * dz;
            let (kx, kz) = if dist_sq > 1.0e-12 {
                let inv = 1.0 / dist_sq.sqrt();
                (dx * inv, dz * inv)
            } else {
                let (fx, fz) = yaw_forward_xz(entity.yaw);
                (-fx, -fz)
            };
            let cur_x = if entity.velocity.x.is_finite() {
                entity.velocity.x
            } else {
                0.0
            };
            let cur_y = if entity.velocity.y.is_finite() {
                entity.velocity.y
            } else {
                0.0
            };
            let cur_z = if entity.velocity.z.is_finite() {
                entity.velocity.z
            } else {
                0.0
            };
            entity.velocity.x =
                (cur_x + kx * KNOCKBACK_HORIZONTAL).clamp(-TERMINAL_VELOCITY, TERMINAL_VELOCITY);
            entity.velocity.z =
                (cur_z + kz * KNOCKBACK_HORIZONTAL).clamp(-TERMINAL_VELOCITY, TERMINAL_VELOCITY);
            entity.velocity.y = cur_y.clamp(KNOCKBACK_VERTICAL, TERMINAL_VELOCITY);
            entity.on_ground = false;
        }
    }

    if entity.health > 0.0 {
        match source {
            DamageSource::Void => {}
            DamageSource::Lava => {
                // Keep existing coherent flee heading in lava instead of re-rolling every tick.
                if !matches!(entity.ai_state, AiState::Flee { .. }) {
                    trigger_flee(entity, None, rng);
                }
            }
            DamageSource::Attack { .. } | DamageSource::Fall | DamageSource::Generic { .. } => {
                trigger_flee(entity, source.knockback_origin(), rng);
            }
        }
    }
}

/// Finds a valid dry solid surface position in column `(bx, bz)` for `kind`.
fn find_surface_feet(
    world: &World,
    registry: &Registry,
    bx: i32,
    bz: i32,
    kind: EntityKind,
) -> Option<Vec3> {
    let sample = BlockPos::new(bx, 0, bz);
    let chunk = world.get_chunk(sample.chunk_pos())?;
    let (lx, _, lz) = sample.local_coords();
    let top_y = chunk.motion_blocking_height(lx, lz);
    if top_y == EMPTY_HEIGHTMAP_VALUE {
        return None;
    }

    let surface_pos = BlockPos::new(bx, i32::from(top_y), bz);
    let state = world.get_block(surface_pos);
    let def = registry.get(state)?;
    // Minecraft spawn surface is data: never on glass/leaves/fluids.
    if !def.has_collision || !def.props.spawn_surface {
        return None;
    }

    let surface_aabb = block_collision_aabb(world, registry, surface_pos)?;
    // The support footprint must fit the mob: since zc:lantern gained a
    // real collision box (6/16 wide, narrower than any mob), without this
    // check natural spawning could perch mobs on hanging lanterns.
    if surface_aabb.max.x - surface_aabb.min.x < kind.width()
        || surface_aabb.max.z - surface_aabb.min.z < kind.width()
    {
        return None;
    }
    let feet = Vec3::new(f64::from(bx) + 0.5, surface_aabb.max.y, f64::from(bz) + 0.5);
    let mob_aabb = Aabb::from_feet_center(feet, kind.width(), kind.height());

    if !is_aabb_free(world, registry, mob_aabb) {
        return None;
    }
    if query_aabb_medium(world, registry, mob_aabb).is_in_fluid() {
        return None;
    }

    Some(feet)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_refuses_id_exhaustion_without_consuming_rng() {
        let mut store = EntityStore::new(7);
        store.next_id = u64::MAX;
        let rng_before = store.rng().state();
        assert_eq!(
            store.spawn(EntityKind::Pig, Vec3::new(0.5, 1.0, 0.5)),
            Err(SpawnError::IdExhausted)
        );
        assert!(store.is_empty());
        assert_eq!(store.rng().state(), rng_before);
    }
}
