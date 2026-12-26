//! Deterministic fluid flow, falling-block, redstone, TNT, piston, and
//! command-block trigger behavior rules for `ZaCraftntion`.
//!
//! `zc-behavior` depends only on `zc-registry` and `zc-world` (never
//! `zc-commands` or `zc-sim`). It never owns the world or scheduled-update
//! queue, and never calls lighting, meshing, or command execution. Instead,
//! callers (such as `zc-game` / viewer) drain due entries from `zc-sim`'s
//! scheduled queue, invoke [`BehaviorEngine::scheduled_update`], enqueue the
//! returned [`ScheduleRequest`]s, execute commands for any returned
//! [`BehaviorOutcome::triggers`] (including walking chain command blocks along
//! `facing`), and pass committed [`BehaviorEdit`]s to `zc-lighting` /
//! `zc-meshing`.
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
//! assert!(outcome.triggers.is_empty());
//! assert_eq!(world.get_block(BlockPos::new(4, 1, 5)), builtin::WATER_LEVEL_7);
//! ```

#![forbid(unsafe_code)]

mod command_block;
mod falling;
mod fluid;
mod grass;
mod leaves;
mod piston;
mod redstone;
mod sapling;
mod tnt;

use zc_registry::builtin::{self, FluidKind};
use zc_registry::{BlockStateId, Registry};
use zc_world::{BlockPos, Direction, World};

pub use command_block::is_command_block_powered;
pub use piston::{direction_from_facing, is_piston_powered};
pub use redstone::{
    compute_wire_power, is_lamp_powered, is_redstone_conductor, is_strongly_powered_solid,
    is_torch_inhibited, is_weakly_powered_solid,
};
pub use tnt::{is_tnt_powered, tnt_chain_fuse_ticks};

/// Scheduled update delay for water blocks (in 20 TPS ticks).
pub const WATER_TICK_DELAY: u64 = 5;

/// Scheduled update delay for lava blocks (in 20 TPS ticks).
pub const LAVA_TICK_DELAY: u64 = 30; // Minecraft overworld (10 ultrawarm)

/// Scheduled update delay for falling sand and gravel blocks (in 20 TPS ticks).
pub const FALLING_TICK_DELAY: u64 = 2;

/// Scheduled update delay for redstone blocks and unprimed TNT (in 20 TPS ticks).
pub const REDSTONE_TICK_DELAY: u64 = 1;

/// Scheduled update delay for piston extend/retract reactions (in 20 TPS ticks).
pub const PISTON_TICK_DELAY: u64 = 2;

/// Scheduled update delay for command-block trigger/powered-bit updates (in 20 TPS ticks).
pub const COMMAND_BLOCK_TICK_DELAY: u64 = 1;

/// Standard TNT fuse duration after priming by redstone power (80 ticks = 4 s at 20 TPS).
pub const TNT_FUSE_TICKS: u64 = 80;

/// Minimum chain-primed TNT fuse duration (in ticks).
pub const TNT_CHAIN_FUSE_MIN: u64 = 10;

/// Modulus for deterministic chain-primed TNT fuse duration (`10 + hash % 21` in `10..=30`).
pub const TNT_CHAIN_FUSE_MOD: u64 = 21;

/// Integer blast radius (in blocks) for a v1 TNT explosion (`dx^2 + dy^2 + dz^2 <= 16`).
pub const TNT_EXPLOSION_RADIUS: i32 = 4;

/// Maximum number of movable blocks a piston can push in one extension.
pub const PISTON_PUSH_LIMIT: usize = 12;

/// Registry kind index for impulse command blocks (`88..=99`).
pub const COMMAND_BLOCK_KIND_IMPULSE: u8 = 0;

/// Registry kind index for chain command blocks (`100..=111`).
pub const COMMAND_BLOCK_KIND_CHAIN: u8 = 1;

/// Registry kind index for repeat command blocks (`112..=123`).
pub const COMMAND_BLOCK_KIND_REPEAT: u8 = 2;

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

/// Queue priority for unprimed TNT priming checks (runs before redstone sources/wires
/// on the same tick so a newly primed TNT is not double-scheduled by an adjacent lever/wire).
pub const PRIORITY_TNT_PRIME: i8 = -6;

/// Queue priority for redstone updates (runs after falling blocks/TNT prime and before pistons/command blocks/fluids).
pub const PRIORITY_REDSTONE: i8 = -5;

/// Queue priority for piston updates (runs after redstone and before command blocks/fluids/explosions).
pub const PRIORITY_PISTON: i8 = -4;

/// Queue priority for command-block updates (runs after pistons `-4` and before fluids `0` and TNT explosions `0`).
pub const PRIORITY_COMMAND_BLOCK: i8 = -3;

/// Queue priority for fluid updates (runs after falling blocks, redstone, pistons, and command blocks).
pub const PRIORITY_FLUID: i8 = 0;

/// Queue priority for primed TNT explosions (priority 0; runs after command blocks `-3` on the same tick).
pub const PRIORITY_TNT_EXPLOSION: i8 = 0;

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

/// Maximum number of world edits a single fluid, falling, redstone, or command-block
/// [`BehaviorEngine::scheduled_update`] call can commit (1 self level update + 4
/// horizontal fluid spread/interaction edits; redstone and command-block updates commit at most 1 edit).
pub const MAX_EDITS_PER_UPDATE: usize = 5;

/// Maximum number of deduplicated [`ScheduleRequest`]s a single fluid, falling,
/// redstone, or command-block [`BehaviorEngine::scheduled_update`] call can return
/// (worst-case fluid step is 19; redstone is 18; command block is 7).
pub const MAX_SCHEDULES_PER_UPDATE: usize = 19;

/// Maximum number of command-block triggers a single [`BehaviorEngine::scheduled_update`]
/// call can emit (`1` for a firing impulse or repeat command block; `0` for chain and all
/// other blocks). [`BehaviorEngine::neighbor_changed`] never triggers directly.
pub const MAX_TRIGGERS_PER_UPDATE: usize = 1;

/// Maximum number of deduplicated [`ScheduleRequest`]s [`BehaviorEngine::neighbor_changed`]
/// can return (`pos` + 6 cardinal neighbors + up to 18 distance-2 reactive cells
/// reachable through adjacent solid conductors).
pub const MAX_SCHEDULES_PER_NEIGHBOR_CHANGE: usize = 25;

/// Maximum number of world edits a single TNT explosion update can commit
/// (exact lattice-point count in the integer sphere of radius 4: `257 <= 300`).
pub const MAX_TNT_EXPLOSION_EDITS: usize = 257;

/// Maximum number of deduplicated [`ScheduleRequest`]s a single TNT explosion
/// update can return.
pub const MAX_TNT_EXPLOSION_SCHEDULES: usize = 512;

/// Upper bound on world edits a single piston update can commit
/// (`12 * 2 + head + base = 26`; the single-write reverse shift commits at most `14`).
pub const MAX_PISTON_EDITS: usize = 26;

/// Upper bound on deduplicated [`ScheduleRequest`]s a single piston update can return
/// (a 14-cell collinear push, even when popping a power source, wakes at most `85` distinct cells, bounded by `96`).
pub const MAX_PISTON_SCHEDULES: usize = 96;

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

/// A gravity block that lost support: composition root spawns a
/// falling-block entity (`zc-entities`) at this cell. Behavior itself
/// never touches entities (dependency rule).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct FallingSpawn {
    /// Cell the block vacated.
    pub pos: BlockPos,
    /// Block state that is now falling.
    pub state: BlockStateId,
}

/// Deterministic, bounded output of one [`BehaviorEngine::scheduled_update`] call.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BehaviorOutcome {
    /// Committed edits in deterministic order, for relight/remesh.
    pub edits: Vec<BehaviorEdit>,
    /// Follow-up updates to enqueue into the sim queue.
    pub schedule: Vec<ScheduleRequest>,
    /// Command-block positions triggered on this update (at most
    /// [`MAX_TRIGGERS_PER_UPDATE`] = `1`), for the composition root to execute.
    pub triggers: Vec<BlockPos>,
    /// Falling-block entities to spawn (gravity blocks that lost support).
    pub falling_spawns: Vec<FallingSpawn>,
    /// Item drops to spawn `(pos, item key)` - sapling pop today,
    /// fluid wash-away / plant pops share this channel.
    pub drops: Vec<(BlockPos, &'static str)>,
}

impl BehaviorOutcome {
    /// Returns `true` when no edits, schedule requests, or triggers were produced.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.edits.is_empty()
            && self.schedule.is_empty()
            && self.triggers.is_empty()
            && self.falling_spawns.is_empty()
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

/// Returns `true` if `state` participates in core redstone scheduled updates
/// (wire, redstone torch, lever, or redstone lamp).
#[must_use]
pub const fn is_redstone_block(state: BlockStateId) -> bool {
    builtin::is_redstone_wire(state)
        || is_redstone_torch(state)
        || is_lever(state)
        || is_redstone_lamp(state)
}

/// Returns `true` if `state` is unprimed `TNT` (`builtin::TNT`).
#[must_use]
pub const fn is_tnt(state: BlockStateId) -> bool {
    state.get() == builtin::TNT.get()
}

/// Returns `true` if `state` is primed `TNT` (`builtin::TNT_PRIMED`).
#[must_use]
pub const fn is_tnt_primed(state: BlockStateId) -> bool {
    state.get() == builtin::TNT_PRIMED.get()
}

/// Returns `true` if `state` is any piston base (normal or sticky, retracted or extended).
#[must_use]
pub const fn is_piston_base(state: BlockStateId) -> bool {
    builtin::is_piston_base(state)
}

/// Returns `true` if `state` is any piston head.
#[must_use]
pub const fn is_piston_head(state: BlockStateId) -> bool {
    builtin::is_piston_head(state)
}

/// Returns `true` if `state` is any built-in command block (impulse, chain, or repeat; ids `88..=123`).
#[must_use]
pub const fn is_command_block(state: BlockStateId) -> bool {
    builtin::is_command_block(state)
}

/// Returns the default scheduled update delay (in ticks) for `state`, or `None`
/// if the block has no neighbor-triggered scheduled behavior.
///
/// Note: `TNT_PRIMED` intentionally returns `None` so neighbor changes never
/// reschedule or reset an active fuse; explosions are scheduled explicitly when
/// TNT is primed.
#[must_use]
pub const fn update_delay(state: BlockStateId) -> Option<u64> {
    if builtin::is_sapling(state) {
        return Some(1);
    }
    if is_falling_block(state) {
        return Some(FALLING_TICK_DELAY);
    }
    if builtin::is_redstone_wire(state) {
        // Minecraft dust recomputes instantly in the same tick.
        return Some(0);
    }
    if is_redstone_torch(state) {
        // Minecraft redstone torch delay is 2 game ticks.
        return Some(2);
    }
    if is_redstone_block(state) || is_tnt(state) {
        return Some(REDSTONE_TICK_DELAY);
    }
    if builtin::is_piston_base(state) {
        return Some(PISTON_TICK_DELAY);
    }
    if builtin::is_command_block(state) {
        return Some(COMMAND_BLOCK_TICK_DELAY);
    }
    match builtin::fluid_kind(state) {
        Some(FluidKind::Water) => Some(WATER_TICK_DELAY),
        Some(FluidKind::Lava) => Some(LAVA_TICK_DELAY),
        None => None,
    }
}

/// Returns the scheduled queue priority for `state`, or `None` if the block has
/// no neighbor-triggered scheduled behavior. Lower values run first on the same tick.
#[must_use]
pub const fn update_priority(state: BlockStateId) -> Option<i8> {
    if is_falling_block(state) {
        return Some(PRIORITY_FALLING);
    }
    if builtin::is_leaves(state)
        || builtin::is_sapling(state)
        || builtin::is_ground_plant(state)
        || builtin::wheat_age(state).is_some()
    {
        return Some(PRIORITY_FLUID);
    }
    if is_tnt(state) {
        return Some(PRIORITY_TNT_PRIME);
    }
    if is_redstone_block(state) {
        return Some(PRIORITY_REDSTONE);
    }
    if builtin::is_piston_base(state) {
        return Some(PRIORITY_PISTON);
    }
    if builtin::is_command_block(state) {
        return Some(PRIORITY_COMMAND_BLOCK);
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
/// (fluids, falling blocks, redstone, TNT, pistons, and command-block triggers).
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
    pub fn update_delay(&self, registry: &Registry, state: BlockStateId) -> Option<u64> {
        // Gravity is schema data: any gravity-flagged block wakes
        // (red sand, suspicious blocks, concrete powder, anvil).
        if registry.get(state).is_some_and(|d| d.props.gravity) {
            return Some(self.config.falling_tick_delay);
        }
        if builtin::is_leaves(state)
            || builtin::is_sapling(state)
            || builtin::is_ground_plant(state)
        {
            return Some(1);
        }
        if builtin::is_redstone_wire(state) {
            return Some(0);
        }
        if is_redstone_torch(state) {
            return Some(2);
        }
        if is_redstone_block(state) || is_tnt(state) {
            return Some(REDSTONE_TICK_DELAY);
        }
        if builtin::is_piston_base(state) {
            return Some(PISTON_TICK_DELAY);
        }
        if builtin::is_command_block(state) {
            return Some(COMMAND_BLOCK_TICK_DELAY);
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
    pub fn schedule_request_for(
        &self,
        registry: &Registry,
        pos: BlockPos,
        state: BlockStateId,
    ) -> Option<ScheduleRequest> {
        let delay_ticks = self.update_delay(registry, state)?;
        let priority = if registry.get(state).is_some_and(|d| d.props.gravity) {
            PRIORITY_FALLING
        } else {
            update_priority(state)?
        };
        Some(ScheduleRequest {
            pos,
            delay_ticks,
            priority,
        })
    }

    /// One random tick at `pos` (Minecraft randomTickSpeed sampling is
    /// the caller's job; `zc-sim` samples 3 positions/section/tick).
    /// `sky_darkening` is 0 at noon, 11 at midnight. Only blocks whose
    /// schema row sets `random_tick` act. `next_bounded` is the caller's
    /// seeded RNG so replays stay deterministic.
    pub fn random_tick(
        &mut self,
        world: &mut World,
        registry: &Registry,
        pos: BlockPos,
        sky_darkening: u8,
        next_bounded: &mut dyn FnMut(u64) -> u64,
    ) -> BehaviorOutcome {
        let mut outcome = BehaviorOutcome::default();
        if !is_loaded_in_bounds(world, pos) {
            return outcome;
        }
        let state = world.get_block(pos);
        let Some(def) = registry.get(state) else {
            return outcome;
        };
        if !def.props.random_tick {
            return outcome;
        }
        if builtin::is_leaves(state) {
            leaves::random_tick_leaves(world, registry, pos, &mut outcome);
        }
        if builtin::is_sapling(state) {
            sapling::random_tick_sapling(
                world,
                registry,
                pos,
                sky_darkening,
                next_bounded,
                &mut outcome,
            );
        }
        if builtin::farmland_moisture(state).is_some() {
            random_tick_farmland(world, registry, pos, state, &mut outcome);
        }
        if builtin::wheat_age(state).is_some() {
            random_tick_wheat(
                world,
                registry,
                pos,
                state,
                sky_darkening,
                next_bounded,
                &mut outcome,
            );
        }
        if state == builtin::GRASS_BLOCK || state == builtin::GRASS_BLOCK_SNOWY {
            grass::random_tick_grass(
                world,
                registry,
                pos,
                sky_darkening,
                next_bounded,
                &mut outcome,
            );
        }
        outcome
    }

    /// Executes one scheduled behavior step at `pos` for `tick`.
    ///
    /// - If `pos` is out of vertical bounds or in an unloaded chunk, returns an
    ///   empty [`BehaviorOutcome`] without mutating `world`.
    /// - If `pos` holds sand or gravel, runs one falling-block step.
    /// - If `pos` holds a redstone block (wire, torch, lamp, lever), runs one redstone step.
    /// - If `pos` holds unprimed `TNT`, checks power and primes with an 80-tick fuse.
    /// - If `pos` holds `TNT_PRIMED`, detonates a deterministic radius-4 explosion.
    /// - If `pos` holds a piston base, extends or retracts according to power.
    /// - If `pos` holds a command block, updates its powered bit and emits at most one trigger.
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
        // Gravity is schema data (sand/gravel today, concrete powder and
        // anvil later), not an id pair.
        if registry.get(state).is_some_and(|d| d.props.gravity) {
            return falling::step_falling(self, world, registry, pos, state);
        }
        if builtin::is_leaves(state) {
            return leaves::step_leaves(self, world, registry, pos);
        }
        if builtin::is_ground_plant(state) || builtin::wheat_age(state).is_some() {
            return step_ground_plant(world, registry, pos, state);
        }
        if builtin::is_sapling(state) {
            return sapling::step_sapling(world, registry, pos, state);
        }
        if is_redstone_block(state) {
            return redstone::step_redstone(self, world, registry, pos, state);
        }
        if is_tnt(state) {
            return tnt::step_tnt_unprimed(self, world, registry, pos);
        }
        if is_tnt_primed(state) {
            return tnt::step_tnt_explosion(self, world, registry, pos);
        }
        if builtin::is_piston_base(state) {
            return piston::step_piston(self, world, registry, pos, state);
        }
        if builtin::is_command_block(state) {
            return command_block::step_command_block(self, world, registry, pos, state);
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
    /// (wire, torch, lamp, unprimed TNT, piston base, command block) adjacent to
    /// non-air, non-fluid, non-device cardinal neighbors (so placing, toggling, or
    /// breaking a source or wire beside a solid wakes reactive components on the
    /// other faces of that solid).
    ///
    /// Never triggers command blocks directly; command-block triggers are emitted
    /// only by [`BehaviorEngine::scheduled_update`].
    ///
    /// Call this from the viewer/composition root after any player or external
    /// block edit at `pos`, and enqueue every returned request into `zc-sim`.
    #[must_use]
    pub fn neighbor_changed(
        &self,
        registry: &Registry,
        world: &World,
        pos: BlockPos,
    ) -> Vec<ScheduleRequest> {
        let mut requests = Vec::new();
        if is_loaded_in_bounds(world, pos) {
            if let Some(req) = self.schedule_request_for(registry, pos, world.get_block(pos)) {
                push_schedule_dedup(&mut requests, req);
            }
        }
        for dir in NEIGHBOR_ORDER {
            if let Some(n_pos) = pos.checked_offset(dir) {
                if is_loaded_in_bounds(world, n_pos) {
                    if let Some(req) =
                        self.schedule_request_for(registry, n_pos, world.get_block(n_pos))
                    {
                        push_schedule_dedup(&mut requests, req);
                    }
                }
            }
        }
        // Second-hop wakeup through adjacent potential solid conductors for
        // reactive redstone blocks (wires, torches, lamps, unprimed TNT, pistons, command blocks).
        for dir in NEIGHBOR_ORDER {
            let n_pos = match pos.checked_offset(dir) {
                Some(p) if is_loaded_in_bounds(world, p) => p,
                _ => continue,
            };
            let n_state = world.get_block(n_pos);
            if n_state.is_air()
                || builtin::fluid_kind(n_state).is_some()
                || is_redstone_block(n_state)
                || is_tnt_primed(n_state)
                || builtin::is_piston_base(n_state)
                || builtin::is_piston_head(n_state)
                || builtin::is_command_block(n_state)
            {
                continue;
            }
            for dir2 in NEIGHBOR_ORDER {
                if let Some(outer_pos) = n_pos.checked_offset(dir2) {
                    if outer_pos != pos && is_loaded_in_bounds(world, outer_pos) {
                        let outer_state = world.get_block(outer_pos);
                        if redstone::is_redstone_reactive(outer_state) {
                            if let Some(req) =
                                self.schedule_request_for(registry, outer_pos, outer_state)
                            {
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
        registry: &Registry,
        world: &World,
        center: BlockPos,
        outcome: &mut BehaviorOutcome,
    ) {
        for dir in NEIGHBOR_ORDER {
            if let Some(n_pos) = center.checked_offset(dir) {
                if is_loaded_in_bounds(world, n_pos) {
                    if let Some(req) =
                        self.schedule_request_for(registry, n_pos, world.get_block(n_pos))
                    {
                        outcome.push_schedule(req);
                    }
                }
            }
        }
    }

    pub(crate) fn schedule_fluid_neighbors(
        &self,
        registry: &Registry,
        world: &World,
        center: BlockPos,
        outcome: &mut BehaviorOutcome,
    ) {
        for dir in NEIGHBOR_ORDER {
            if let Some(n_pos) = center.checked_offset(dir) {
                if is_loaded_in_bounds(world, n_pos) {
                    let n_state = world.get_block(n_pos);
                    if builtin::fluid_kind(n_state).is_some() {
                        if let Some(req) = self.schedule_request_for(registry, n_pos, n_state) {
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

/// Ground plant support check: pops when soil below is gone.
/// Dead/dry plants also survive on sand; loot-on-pop is simplified
/// (dead bush drops a stick, grass seed roll needs RNG channel).
fn step_ground_plant(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: BlockStateId,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    let Some(below) = pos.checked_offset(Direction::Down) else {
        return outcome;
    };
    let support = world.get_block(below);
    let sandy = matches!(support.get(), 4 | 204); // sand, red sand
    let dry = matches!(state.get(), 623 | 625);
    let mushroom = matches!(state.get(), 641 | 642);
    let opaque_below = registry.get(support).is_some_and(|d| d.opacity >= 15);
    let wheat = builtin::wheat_age(state).is_some();
    if wheat {
        if builtin::farmland_moisture(support).is_some() {
            return outcome;
        }
    } else if builtin::sapling_can_survive_on(support)
        || (dry && sandy)
        || (mushroom && opaque_below)
    {
        return outcome;
    }
    if commit_edit(world, registry, pos, builtin::AIR, &mut outcome) && state.get() == 623 {
        outcome.drops.push((pos, "zc:stick"));
    }
    outcome
}

/// Farmland hydration: water within 4 horizontal (same level or
/// one above) sets moisture 7; otherwise moisture decrements and
/// dry farmland with no crop reverts to dirt (Minecraft).
fn random_tick_farmland(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: BlockStateId,
    outcome: &mut BehaviorOutcome,
) {
    let Some(moisture) = builtin::farmland_moisture(state) else {
        return;
    };
    let mut hydrated = false;
    'scan: for dx in -4..=4_i32 {
        for dz in -4..=4_i32 {
            for dy in 0..=1_i32 {
                let p = BlockPos::new(pos.x + dx, pos.y + dy, pos.z + dz);
                if matches!(
                    builtin::fluid_kind(world.get_block(p)),
                    Some(FluidKind::Water)
                ) {
                    hydrated = true;
                    break 'scan;
                }
            }
        }
    }
    if hydrated {
        if moisture != 7 {
            commit_edit(world, registry, pos, BlockStateId::new(657), outcome);
        }
    } else if moisture > 0 {
        commit_edit(
            world,
            registry,
            pos,
            BlockStateId::new(650 + u16::from(moisture - 1)),
            outcome,
        );
    } else {
        let above = pos
            .checked_offset(Direction::Up)
            .map_or(builtin::AIR, |a| world.get_block(a));
        if builtin::wheat_age(above).is_none() {
            commit_edit(world, registry, pos, builtin::DIRT, outcome);
        }
    }
}

/// Wheat growth: light >= 9 at crop, simplified 1/4 advance roll
/// (exact Minecraft growth-speed formula deferred, documented).
fn random_tick_wheat(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: BlockStateId,
    sky_darkening: u8,
    next_bounded: &mut dyn FnMut(u64) -> u64,
    outcome: &mut BehaviorOutcome,
) {
    let Some(age) = builtin::wheat_age(state) else {
        return;
    };
    if age >= 7 {
        return;
    }
    let sky = world.get_sky_light(pos).saturating_sub(sky_darkening);
    let light = sky.max(world.get_block_light(pos));
    if light < 9 {
        return;
    }
    if next_bounded(4) == 0 {
        commit_edit(
            world,
            registry,
            pos,
            BlockStateId::new(659 + u16::from(age)),
            outcome,
        );
    }
}
