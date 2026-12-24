//! Single-owner, bounded, deterministic entity store (`EntityStore`).

use zc_physics::{block_collision_aabb, is_aabb_free, query_aabb_medium, Aabb, Vec3};
use zc_registry::{Registry, RenderLayer};
use zc_world::{BlockPos, World, EMPTY_HEIGHTMAP_VALUE, MIN_Y};

use crate::ai::{initial_ai_state, step_ai, trigger_flee, yaw_forward_xz};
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
        };
        self.entities.push(entity);
        self.push_pending_event(EntityEvent::Spawned { id, kind, pos });
        Ok(id)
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
    /// bounded by `self.event_limit()`.
    pub fn drain_events(&mut self, out: &mut Vec<EntityEvent>) {
        out.clear();
        for ev in self.pending_events.drain(..) {
            if out.len() >= self.event_limit {
                break;
            }
            out.push(ev);
        }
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
        let event_limit = self.event_limit;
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
            ) {
                any_died = true;
            }
        }

        if any_died {
            self.entities.retain(|e| e.health > 0.0);
        }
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
        if self.entities.len() >= self.capacity_limit {
            report.cap_reached = true;
            return report;
        }

        let max_attempts = count.saturating_mul(NATURAL_SPAWN_ATTEMPTS_PER_ENTITY);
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
            let dist = radius * self.rng.next_f64().sqrt();
            let cand_x = center.x + dist * angle.cos();
            let cand_z = center.z + dist * angle.sin();
            let col_pos = Vec3::new(cand_x, center.y, cand_z).block_pos();

            let Some(feet) = find_surface_feet(world, registry, col_pos.x, col_pos.z, kind) else {
                report.failures += 1;
                continue;
            };

            match self.spawn(kind, feet) {
                Ok(id) => report.spawned.push(id),
                Err(SpawnError::StoreFull { .. }) => {
                    report.cap_reached = true;
                    break;
                }
                Err(_) => {
                    report.failures += 1;
                }
            }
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
        push_bounded_event(&mut self.pending_events, self.event_limit, event);
    }
}

/// Steps a single entity by one tick; returns `true` if the entity died on this tick.
fn tick_single_entity(
    entity: &mut Entity,
    world: &World,
    registry: &Registry,
    player_pos: Option<Vec3>,
    rng: &mut EntityRng,
    events: &mut Vec<EntityEvent>,
    event_limit: usize,
) -> bool {
    let chunk_pos = entity.feet.block_pos().chunk_pos();
    if !world.contains_chunk(chunk_pos) {
        return false;
    }

    entity.age_ticks = entity.age_ticks.saturating_add(1);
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
        )
    {
        return true;
    }

    let steering = step_ai(entity, world, registry, player_pos, rng);
    let phys = step_entity_physics(entity, world, registry, medium, steering);

    if let Some(fall_blocks) = phys.landed_fall_blocks {
        push_bounded_event(
            events,
            event_limit,
            EntityEvent::Landed {
                id: entity.id,
                fall_blocks,
            },
        );
        if phys.fall_damage > 0.0
            && apply_and_emit_damage(
                entity,
                phys.fall_damage,
                DamageSource::Fall,
                rng,
                events,
                event_limit,
            )
        {
            return true;
        }
    }

    maybe_zombie_attack(entity, player_pos, events, event_limit);
    false
}

fn apply_and_emit_damage(
    entity: &mut Entity,
    amount: f32,
    source: DamageSource,
    rng: &mut EntityRng,
    events: &mut Vec<EntityEvent>,
    event_limit: usize,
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
        );
    }
}

fn push_bounded_event(buf: &mut Vec<EntityEvent>, limit: usize, event: EntityEvent) {
    if buf.len() < limit {
        buf.push(event);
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
        if origin.is_finite() {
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
            entity.velocity.x += kx * KNOCKBACK_HORIZONTAL;
            entity.velocity.z += kz * KNOCKBACK_HORIZONTAL;
            entity.velocity.y = entity.velocity.y.max(KNOCKBACK_VERTICAL);
            entity.on_ground = false;
        }
    }

    if entity.health > 0.0 {
        trigger_flee(entity, source.knockback_origin(), rng);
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
    if !def.has_collision || def.render_layer == RenderLayer::Fluid {
        return None;
    }

    let surface_aabb = block_collision_aabb(world, registry, surface_pos)?;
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
