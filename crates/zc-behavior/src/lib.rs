//! Deterministic fluid flow, falling-block, and redstone behavior rules for `ZaCraftntion`.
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
mod redstone;

use zc_registry::builtin::{self, FluidKind};
use zc_registry::{BlockStateId, Registry};
use zc_world::{BlockPos, Direction, World};

pub use redstone::{
    compute_wire_power, is_lamp_powered, is_redstone_conductor, is_strongly_powered_solid,
    is_torch_inhibited, is_weakly_powered_solid,
};

/// Scheduled update delay for water blocks (in 20 TPS ticks).
pub const WATER_TICK_DELAY: u64 = 5;

/// Scheduled update delay for lava blocks (in 20 TPS ticks).
pub const LAVA_TICK_DELAY: u64 = 15;

/// Scheduled update delay for falling sand and gravel blocks (in 20 TPS ticks).
pub const FALLING_TICK_DELAY: u64 = 2;

/// Scheduled update delay for redstone blocks (in 20 TPS ticks).
pub const REDSTONE_TICK_DELAY: u64 = 1;

/// Maximum redstone signal power level (`0..=15`).
pub const MAX_REDSTONE_POWER: u8 = 15;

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

/// Queue priority for redstone updates (runs after falling blocks and before fluids).
pub const PRIORITY_REDSTONE: i8 = -5;

/// Queue priority for fluid updates (runs after falling blocks and redstone on the same tick).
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
/// call can commit (1 self level update + 4 horizontal fluid spread/interaction edits;
/// redstone updates commit at most 1 edit).
pub const MAX_EDITS_PER_UPDATE: usize = 5;

/// Maximum number of deduplicated [`ScheduleRequest`]s a single
/// [`BehaviorEngine::scheduled_update`] call can return (worst-case fluid step is 19;
/// worst-case redstone step is 18).
pub const MAX_SCHEDULES_PER_UPDATE: usize = 19;

/// Maximum number of deduplicated [`ScheduleRequest`]s [`BehaviorEngine::neighbor_changed`]
/// can return (`pos` + 6 cardinal neighbors + up to 18 distance-2 redstone cells
/// reachable through adjacent solid conductors).
pub const MAX_SCHEDULES_PER_NEIGHBOR_CHANGE: usize = 25;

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
        push_schedule_dedup(&mut self.schedule, req);
    }
}

fn push_schedule_dedup(list: &mut Vec<ScheduleRequest>, req: ScheduleRequest) {
    for existing in list.iter_mut() {
        if existing.pos == req.pos {
            if (req.delay_ticks, req.priority) < (existing.delay_ticks, existing.priority) {
                existing.delay_ticks = req.delay_ticks;
                existing.priority = req.priority;
            }
            return;
        }
    }
    list.push(req);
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
    /// Returns the pinned default configuration.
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

/// Returns `true` if `state` is an active redstone power source (`LEVER_ON` or lit `REDSTONE_TORCH`).
#[must_use]
pub const fn is_redstone_source(state: BlockStateId) -> bool {
    state.get() == builtin::LEVER_ON.get() || state.get() == builtin::REDSTONE_TORCH.get()
}

/// Returns `true` if `state` is a redstone torch (lit or unlit).
#[must_use]
pub const fn is_redstone_torch(state: BlockStateId) -> bool {
    state.get() == builtin::REDSTONE_TORCH.get() || state.get() == builtin::REDSTONE_TORCH_OFF.get()
}

/// Returns `true` if `state` is a lever (off or on).
#[must_use]
pub const fn is_lever(state: BlockStateId) -> bool {
    state.get() == builtin::LEVER_OFF.get() || state.get() == builtin::LEVER_ON.get()
}

/// Returns `true` if `state` is a redstone lamp (unlit or lit).
#[must_use]
pub const fn is_redstone_lamp(state: BlockStateId) -> bool {
    state.get() == builtin::REDSTONE_LAMP.get() || state.get() == builtin::REDSTONE_LAMP_LIT.get()
}

/// Returns `true` if `state` participates in redstone scheduled updates
/// (wire, redstone torch, lever, or redstone lamp).
#[must_use]
pub const fn is_redstone_block(state: BlockStateId) -> bool {
    builtin::is_redstone_wire(state)
        || is_redstone_torch(state)
        || is_lever(state)
        || is_redstone_lamp(state)
}

/// Returns the default scheduled update delay (in ticks) for `state`, or `None`
/// if the block has no scheduled behavior.
#[must_use]
pub const fn update_delay(state: BlockStateId) -> Option<u64> {
    if is_falling_block(state) {
        return Some(FALLING_TICK_DELAY);
    }
    if is_redstone_block(state) {
        return Some(REDSTONE_TICK_DELAY);
    }
    match builtin::fluid_kind(state) {
        Some(FluidKind::Water) => Some(WATER_TICK_DELAY),
        Some(FluidKind::Lava) => Some(LAVA_TICK_DELAY),
        None => None,
    }
}

/// Returns the scheduled queue priority for `state`, or `None` if the block has
/// no scheduled behavior. Lower values run first on the same tick.
#[must_use]
pub const fn update_priority(state: BlockStateId) -> Option<i8> {
    if is_falling_block(state) {
        return Some(PRIORITY_FALLING);
    }
    if is_redstone_block(state) {
        return Some(PRIORITY_REDSTONE);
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

/// Stateless/configurable engine executing deterministic block behaviors
/// (fluids, falling blocks, and redstone).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BehaviorEngine {
    config: BehaviorConfig,
}

impl BehaviorEngine {
    /// Creates a new `BehaviorEngine` with the pinned default configuration.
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
        if is_redstone_block(state) {
            return Some(REDSTONE_TICK_DELAY);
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
    /// - If `pos` holds a redstone block (wire, torch, lamp, lever), runs one redstone step.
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
        if is_redstone_block(state) {
            return redstone::step_redstone(self, world, registry, pos, state);
        }
        if let Some(kind) = builtin::fluid_kind(state) {
            if let Some(level) = builtin::fluid_level(state) {
                return fluid::step_fluid(self, world, registry, pos, kind, level);
            }
        }
        BehaviorOutcome::default()
    }

    /// Returns deterministic, deduplicated [`ScheduleRequest`]s for `pos`, its 6
    /// cardinal neighbors (in [`NEIGHBOR_ORDER`]), and any reactive redstone blocks
    /// (wire, torch, lamp) adjacent to non-air, non-fluid, non-redstone cardinal
    /// neighbors (so placing, toggling, or breaking a source or wire beside a solid
    /// wakes redstone components on the other faces of that solid).
    ///
    /// Call this from the viewer/composition root after any player or external
    /// block edit at `pos`, and enqueue every returned request into `zc-sim`.
    #[must_use]
    pub fn neighbor_changed(&self, world: &World, pos: BlockPos) -> Vec<ScheduleRequest> {
        let mut requests = Vec::new();
        if is_loaded_in_bounds(world, pos) {
            if let Some(req) = self.schedule_request_for(pos, world.get_block(pos)) {
                push_schedule_dedup(&mut requests, req);
            }
        }
        for dir in NEIGHBOR_ORDER {
            if let Some(n_pos) = pos.checked_offset(dir) {
                if is_loaded_in_bounds(world, n_pos) {
                    if let Some(req) = self.schedule_request_for(n_pos, world.get_block(n_pos)) {
                        push_schedule_dedup(&mut requests, req);
                    }
                }
            }
        }
        // Second-hop wakeup through adjacent potential solid conductors for
        // reactive redstone blocks (wires, torches, lamps).
        for dir in NEIGHBOR_ORDER {
            let n_pos = match pos.checked_offset(dir) {
                Some(p) if is_loaded_in_bounds(world, p) => p,
                _ => continue,
            };
            let n_state = world.get_block(n_pos);
            if n_state.is_air()
                || builtin::fluid_kind(n_state).is_some()
                || is_redstone_block(n_state)
            {
                continue;
            }
            for dir2 in NEIGHBOR_ORDER {
                if let Some(outer_pos) = n_pos.checked_offset(dir2) {
                    if outer_pos != pos && is_loaded_in_bounds(world, outer_pos) {
                        let outer_state = world.get_block(outer_pos);
                        if redstone::is_redstone_reactive(outer_state) {
                            if let Some(req) = self.schedule_request_for(outer_pos, outer_state) {
                                push_schedule_dedup(&mut requests, req);
                            }
                        }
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
