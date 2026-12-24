//! Deterministic fluid flow and falling-block behavior rules for `ZaCraftntion`.
//!
//! `zc-behavior` depends only on `zc-registry` and `zc-world`. It never owns
//! the world or scheduled-update queue, and never calls lighting or meshing.
//! Instead, callers (such as `zc-game` / viewer) drain due entries from
//! `zc-sim`'s scheduled queue, invoke [`BehaviorEngine::scheduled_update`],
//! enqueue the returned [`ScheduleRequest`]s, and pass committed
//! [`BehaviorEdit`]s to `zc-lighting` / `zc-meshing`.
//!
//! # Example
//!
//! ```
//! use zc_behavior::{BehaviorEngine, WATER_TICK_DELAY, update_delay};
//! use zc_registry::{Registry, builtin};
//! use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};
//!
//! let registry = Registry::builtin();
//! let mut world = World::new();
//! world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
//! world.set_block(BlockPos::new(4, 0, 4), builtin::STONE, &registry).unwrap();
//! world.set_block(BlockPos::new(4, 1, 4), builtin::WATER, &registry).unwrap();
//!
//! assert_eq!(update_delay(builtin::WATER), Some(WATER_TICK_DELAY));
//!
//! let mut engine = BehaviorEngine::new();
//! let outcome = engine.scheduled_update(&mut world, &registry, BlockPos::new(4, 1, 4), 5);
//! assert_eq!(outcome.edits.len(), 4);
//! assert_eq!(world.get_block(BlockPos::new(4, 1, 5)), builtin::WATER_LEVEL_7);
//! ```

#![forbid(unsafe_code)]

mod falling;
mod fluid;

use zc_registry::builtin::{self, FluidKind};
use zc_registry::{BlockStateId, Registry};
use zc_world::{BlockPos, Direction, World};

/// Scheduled update delay for water blocks (in 20 TPS ticks).
pub const WATER_TICK_DELAY: u64 = 5;

/// Scheduled update delay for lava blocks (in 20 TPS ticks).
pub const LAVA_TICK_DELAY: u64 = 15;

/// Scheduled update delay for falling sand and gravel blocks (in 20 TPS ticks).
pub const FALLING_TICK_DELAY: u64 = 2;

/// Horizontal level decay per cell for water.
pub const WATER_DECAY: u8 = 1;

/// Conceptual horizontal decay per cell for lava (compressed into `LAVA_LEVEL_3..=1`).
pub const LAVA_DECAY: u8 = 2;

/// Flowing level assigned to a falling water column.
pub const WATER_FALLING_LEVEL: u8 = 7;

/// Flowing level assigned to a falling lava column.
pub const LAVA_FALLING_LEVEL: u8 = 3;

/// Queue priority for falling blocks. Lower values run first on the same tick
/// in `zc-sim`'s min-heap `ScheduledQueue`.
pub const PRIORITY_FALLING: i8 = -10;

/// Queue priority for fluid updates (runs after falling blocks on the same tick).
pub const PRIORITY_FLUID: i8 = 0;

/// Fixed 6-neighbor iteration order (`Up, Down, South, North, East, West`),
/// matching `zc_world::Direction::ALL`.
pub const NEIGHBOR_ORDER: [Direction; 6] = Direction::ALL;

/// Fixed horizontal spread order (`South, North, East, West`), matching the
/// horizontal subsequence of `zc_world::Direction::ALL`.
pub const HORIZONTAL_DIRECTIONS: [Direction; 4] = [
    Direction::South,
    Direction::North,
    Direction::East,
    Direction::West,
];

/// Maximum number of world edits a single [`BehaviorEngine::scheduled_update`]
/// call can commit (1 self level update + 4 horizontal fluid spread/interaction edits).
pub const MAX_EDITS_PER_UPDATE: usize = 5;

/// Maximum number of deduplicated [`ScheduleRequest`]s a single
/// [`BehaviorEngine::scheduled_update`] call can return.
pub const MAX_SCHEDULES_PER_UPDATE: usize = 19;

/// Maximum number of [`ScheduleRequest`]s [`BehaviorEngine::neighbor_changed`]
/// can return (`pos` plus its 6 cardinal neighbors).
pub const MAX_SCHEDULES_PER_NEIGHBOR_CHANGE: usize = 7;

/// A single committed block state mutation produced by a behavior step.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BehaviorEdit {
    /// World coordinates of the modified block.
    pub pos: BlockPos,
    /// Previous block state before the edit.
    pub old_state: BlockStateId,
    /// New block state written into the world.
    pub new_state: BlockStateId,
}

/// A request to enqueue a future scheduled update into `zc-sim`'s queue.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ScheduleRequest {
    /// Block position to update when due.
    pub pos: BlockPos,
    /// Delay in sim ticks from enqueue time.
    pub delay_ticks: u64,
    /// Queue priority; lower runs first on the same tick.
    pub priority: i8,
}

/// Deterministic, bounded output of one [`BehaviorEngine::scheduled_update`] call.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BehaviorOutcome {
    /// Committed edits in deterministic order, for relight/remesh.
    pub edits: Vec<BehaviorEdit>,
    /// Follow-up updates to enqueue into the sim queue.
    pub schedule: Vec<ScheduleRequest>,
}

impl BehaviorOutcome {
    /// Returns `true` when neither edits nor schedule requests were produced.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.edits.is_empty() && self.schedule.is_empty()
    }

    pub(crate) fn push_schedule(&mut self, req: ScheduleRequest) {
        for existing in &mut self.schedule {
            if existing.pos == req.pos {
                if (req.delay_ticks, req.priority) < (existing.delay_ticks, existing.priority) {
                    existing.delay_ticks = req.delay_ticks;
                    existing.priority = req.priority;
                }
                return;
            }
        }
        self.schedule.push(req);
    }
}

/// Configuration for [`BehaviorEngine`].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BehaviorConfig {
    /// Ticks between water flow steps.
    pub water_tick_delay: u64,
    /// Ticks between lava flow steps.
    pub lava_tick_delay: u64,
    /// Ticks between falling-block steps.
    pub falling_tick_delay: u64,
    /// Whether two adjacent water sources create a third (infinite water).
    pub infinite_water: bool,
}

impl BehaviorConfig {
    /// Returns the pinned R6a default configuration.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            water_tick_delay: WATER_TICK_DELAY,
            lava_tick_delay: LAVA_TICK_DELAY,
            falling_tick_delay: FALLING_TICK_DELAY,
            infinite_water: true,
        }
    }
}

impl Default for BehaviorConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// Returns `true` if `state` is a gravity-affected falling block (`zc:sand` or `zc:gravel`).
#[must_use]
pub const fn is_falling_block(state: BlockStateId) -> bool {
    state.get() == builtin::SAND.get() || state.get() == builtin::GRAVEL.get()
}

/// Returns the default scheduled update delay (in ticks) for `state`, or `None`
/// if the block has no scheduled behavior in R6a.
#[must_use]
pub const fn update_delay(state: BlockStateId) -> Option<u64> {
    if is_falling_block(state) {
        return Some(FALLING_TICK_DELAY);
    }
    match builtin::fluid_kind(state) {
        Some(FluidKind::Water) => Some(WATER_TICK_DELAY),
        Some(FluidKind::Lava) => Some(LAVA_TICK_DELAY),
        None => None,
    }
}

/// Returns the scheduled queue priority for `state`, or `None` if the block has
/// no scheduled behavior in R6a. Lower values run first on the same tick.
#[must_use]
pub const fn update_priority(state: BlockStateId) -> Option<i8> {
    if is_falling_block(state) {
        return Some(PRIORITY_FALLING);
    }
    match builtin::fluid_kind(state) {
        Some(FluidKind::Water | FluidKind::Lava) => Some(PRIORITY_FLUID),
        None => None,
    }
}

/// Returns the falling-column level for `kind` (`7` for water, `3` for lava).
#[must_use]
pub const fn falling_level(kind: FluidKind) -> u8 {
    match kind {
        FluidKind::Water => WATER_FALLING_LEVEL,
        FluidKind::Lava => LAVA_FALLING_LEVEL,
    }
}

/// Returns the horizontal spread level produced by a fluid cell of `(kind, level)`.
///
/// Water decays by 1 per horizontal cell (`8 -> 7 -> ... -> 1 -> 0`).
/// Lava's 3 flowing states (`LAVA_LEVEL_3..=1`) represent the 3 compressed steps
/// of a decay-2 fluid (`8 -> 3 -> 2 -> 1 -> 0`). Out-of-range levels return `0`.
#[must_use]
pub const fn next_horizontal_level(kind: FluidKind, level: u8) -> u8 {
    match kind {
        FluidKind::Water => match level {
            1..=builtin::FLUID_SOURCE_LEVEL => level - WATER_DECAY,
            _ => 0,
        },
        FluidKind::Lava => match level {
            builtin::FLUID_SOURCE_LEVEL => LAVA_FALLING_LEVEL,
            2..=LAVA_FALLING_LEVEL => level - 1,
            _ => 0,
        },
    }
}

/// Stateless/configurable engine executing deterministic R6a block behaviors.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BehaviorEngine {
    config: BehaviorConfig,
}

impl BehaviorEngine {
    /// Creates a new `BehaviorEngine` with the pinned R6a default configuration.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            config: BehaviorConfig::new(),
        }
    }

    /// Creates a `BehaviorEngine` with a custom [`BehaviorConfig`].
    #[must_use]
    pub const fn with_config(config: BehaviorConfig) -> Self {
        Self { config }
    }

    /// Returns the active [`BehaviorConfig`].
    #[must_use]
    pub const fn config(&self) -> &BehaviorConfig {
        &self.config
    }

    /// Returns the configured update delay for `state`, or `None` for inert blocks.
    #[must_use]
    pub const fn update_delay(&self, state: BlockStateId) -> Option<u64> {
        if is_falling_block(state) {
            return Some(self.config.falling_tick_delay);
        }
        match builtin::fluid_kind(state) {
            Some(FluidKind::Water) => Some(self.config.water_tick_delay),
            Some(FluidKind::Lava) => Some(self.config.lava_tick_delay),
            None => None,
        }
    }

    /// Returns the [`ScheduleRequest`] for `state` at `pos` using this engine's
    /// configured delays and priorities, or `None` if `state` is inert.
    #[must_use]
    pub const fn schedule_request_for(
        &self,
        pos: BlockPos,
        state: BlockStateId,
    ) -> Option<ScheduleRequest> {
        let Some(delay_ticks) = self.update_delay(state) else {
            return None;
        };
        let Some(priority) = update_priority(state) else {
            return None;
        };
        Some(ScheduleRequest {
            pos,
            delay_ticks,
            priority,
        })
    }

    /// Executes one scheduled behavior step at `pos` for `tick`.
    ///
    /// - If `pos` is out of vertical bounds or in an unloaded chunk, returns an
    ///   empty [`BehaviorOutcome`] without mutating `world`.
    /// - If `pos` holds sand or gravel, runs one falling-block step.
    /// - If `pos` holds a built-in water or lava state, runs one fluid-flow step.
    /// - Otherwise returns an empty [`BehaviorOutcome`].
    pub fn scheduled_update(
        &mut self,
        world: &mut World,
        registry: &Registry,
        pos: BlockPos,
        _tick: u64,
    ) -> BehaviorOutcome {
        if !is_loaded_in_bounds(world, pos) {
            return BehaviorOutcome::default();
        }
        let state = world.get_block(pos);
        if is_falling_block(state) {
            return falling::step_falling(self, world, registry, pos, state);
        }
        if let Some(kind) = builtin::fluid_kind(state) {
            if let Some(level) = builtin::fluid_level(state) {
                return fluid::step_fluid(self, world, registry, pos, kind, level);
            }
        }
        BehaviorOutcome::default()
    }

    /// Returns deterministic [`ScheduleRequest`]s for `pos` and each of its 6
    /// cardinal neighbors (in [`NEIGHBOR_ORDER`]) that are loaded, in-bounds,
    /// and have a scheduled behavior.
    ///
    /// Call this from the viewer/composition root after any player or external
    /// block edit at `pos`, and enqueue every returned request into `zc-sim`.
    #[must_use]
    pub fn neighbor_changed(&self, world: &World, pos: BlockPos) -> Vec<ScheduleRequest> {
        let mut requests = Vec::new();
        if is_loaded_in_bounds(world, pos) {
            if let Some(req) = self.schedule_request_for(pos, world.get_block(pos)) {
                requests.push(req);
            }
        }
        for dir in NEIGHBOR_ORDER {
            if let Some(n_pos) = pos.checked_offset(dir) {
                if is_loaded_in_bounds(world, n_pos) {
                    if let Some(req) = self.schedule_request_for(n_pos, world.get_block(n_pos)) {
                        requests.push(req);
                    }
                }
            }
        }
        requests
    }

    pub(crate) fn schedule_eligible_neighbors(
        &self,
        world: &World,
        center: BlockPos,
        outcome: &mut BehaviorOutcome,
    ) {
        for dir in NEIGHBOR_ORDER {
            if let Some(n_pos) = center.checked_offset(dir) {
                if is_loaded_in_bounds(world, n_pos) {
                    if let Some(req) = self.schedule_request_for(n_pos, world.get_block(n_pos)) {
                        outcome.push_schedule(req);
                    }
                }
            }
        }
    }

    pub(crate) fn schedule_fluid_neighbors(
        &self,
        world: &World,
        center: BlockPos,
        outcome: &mut BehaviorOutcome,
    ) {
        for dir in NEIGHBOR_ORDER {
            if let Some(n_pos) = center.checked_offset(dir) {
                if is_loaded_in_bounds(world, n_pos) {
                    let n_state = world.get_block(n_pos);
                    if builtin::fluid_kind(n_state).is_some() {
                        if let Some(req) = self.schedule_request_for(n_pos, n_state) {
                            outcome.push_schedule(req);
                        }
                    }
                }
            }
        }
    }
}

pub(crate) fn is_loaded_in_bounds(world: &World, pos: BlockPos) -> bool {
    pos.is_in_bounds() && world.contains_chunk(pos.chunk_pos())
}

pub(crate) fn same_fluid_kind(a: FluidKind, b: FluidKind) -> bool {
    matches!(
        (a, b),
        (FluidKind::Water, FluidKind::Water) | (FluidKind::Lava, FluidKind::Lava)
    )
}

pub(crate) fn commit_edit(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    new_state: BlockStateId,
    outcome: &mut BehaviorOutcome,
) -> bool {
    if !is_loaded_in_bounds(world, pos) {
        return false;
    }
    match world.set_block(pos, new_state, registry) {
        Ok(old_state) if old_state != new_state => {
            outcome.edits.push(BehaviorEdit {
                pos,
                old_state,
                new_state,
            });
            true
        }
        Ok(_) | Err(_) => false,
    }
}
