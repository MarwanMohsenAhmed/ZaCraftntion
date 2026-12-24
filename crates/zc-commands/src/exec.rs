use std::fmt;

use zc_registry::{BlockStateId, Registry};
use zc_world::{BlockPos, World};

use crate::coord::{
    resolve_block_pos, resolve_position, resolve_rotation, CoordError, LookAngles, Pos3,
};
use crate::selector::{SelectorArg, SelectorBase, TargetSelector};
use crate::spec::{closest_match, command_names, format_help_all, format_help_command};
use crate::types::{
    Command, FillMode, Gamemode, NamespacedId, PermissionLevel, SetBlockMode, TimeAction,
    TimeQuery, MAX_FILL_VOLUME, MAX_GIVE_COUNT, MIN_GIVE_COUNT, TICKS_PER_DAY,
};

/// Stable target identifier resolved by `CallerContext` in v1.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TargetId(pub String);

impl TargetId {
    /// Constructs a new `TargetId`.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }

    /// Returns the identifier string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TargetId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Read-only snapshot of world clocks provided by `CallerContext`.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct WorldTime {
    /// Current day-time tick counter.
    pub day_time: u64,
    /// Total elapsed game ticks.
    pub game_time: u64,
}

impl WorldTime {
    /// Returns the time of day (`day_time % TICKS_PER_DAY`).
    #[must_use]
    pub const fn time_of_day(self) -> u64 {
        self.day_time % TICKS_PER_DAY
    }

    /// Returns the elapsed day count (`day_time / TICKS_PER_DAY`).
    #[must_use]
    pub const fn day_count(self) -> u64 {
        self.day_time / TICKS_PER_DAY
    }
}

/// Caller context trait implemented by clients (chat player, CLI, future command block,
/// or test double).
pub trait CallerContext {
    /// Human-readable caller name (e.g. player username or `"@"` for command blocks).
    fn caller_name(&self) -> &str;

    /// Caller's world-space origin for `~` relative and `^` local coordinates.
    fn caller_position(&self) -> Pos3;

    /// Caller's look orientation in radians (matching `zc-sim` convention).
    fn caller_look(&self) -> LookAngles;

    /// Caller's permission level (`0..=4`).
    fn permission_level(&self) -> PermissionLevel;

    /// Current world generation seed for `/seed`.
    fn world_seed(&self) -> u64;

    /// Current world clock values for `/time query`.
    fn world_time(&self) -> WorldTime;

    /// Resolves a plain player name to a `TargetId` if that player exists/is online.
    fn resolve_player(&self, name: &str) -> Option<TargetId>;
}

/// Single committed world block edit returned by `setblock` or `fill`.
///
/// Mirrors `zc_sim::BlockEdit` and `zc_behavior::BehaviorEdit` (16 bytes, `Copy`, `Eq`)
/// so the composition root can feed every edit to `BehaviorEngine::neighbor_changed`
/// and `zc-lighting` relighting.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct WorldEdit {
    /// `pos` field.
    pub pos: BlockPos,
    /// `old_state` field.
    pub old_state: BlockStateId,
    /// `new_state` field.
    pub new_state: BlockStateId,
}

/// Honest accounting returned on `CommandOutcome::fill_stats` for every `fill` execution.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct FillStats {
    /// Total cells inside the inclusive bounding box.
    pub volume: usize,
    /// Cells mutated (`old_state != new_state`, matching `edits.len()`).
    pub placed: usize,
    /// In-bounds, loaded cells that already held the target state (no edit emitted).
    pub unchanged: usize,
    /// Cells skipped because `y` was outside `MIN_Y..=MAX_Y`.
    pub skipped_out_of_bounds: usize,
    /// Cells skipped because their chunk was not loaded.
    pub skipped_unloaded: usize,
    /// Cells intentionally skipped by `keep` (non-air) or `outline` (interior).
    pub skipped_mode: usize,
}

impl FillStats {
    /// Total skipped cells (`skipped_out_of_bounds + skipped_unloaded + skipped_mode`).
    #[must_use]
    pub const fn skipped(self) -> usize {
        self.skipped_out_of_bounds + self.skipped_unloaded + self.skipped_mode
    }
}

/// Structured side effect returned by `execute` for the composition root to apply.
#[derive(Clone, Debug, PartialEq)]
pub enum CommandEffect {
    /// Teleport `target` to `pos`, optionally updating `yaw`/`pitch` (in radians).
    Teleport {
        /// `target` field.
        target: TargetId,
        /// `pos` field.
        pos: Pos3,
        /// `yaw` field.
        yaw: Option<f64>,
        /// `pitch` field.
        pitch: Option<f64>,
    },
    /// Set the world day-time clock to `ticks`.
    /// `TimeSet { ticks` field.
    /// `TimeSet { ticks` field.
    /// `TimeSet { ticks` field.
    /// `TimeSet { ticks` field.
    /// `TimeSet { ticks` field.
    /// `TimeSet { ticks` field.
    TimeSet {
        /// `ticks` field.
        ticks: u64,
    },
    /// Advance the world day-time clock by `ticks`.
    /// `TimeAdd { ticks` field.
    /// `TimeAdd { ticks` field.
    /// `TimeAdd { ticks` field.
    /// `TimeAdd { ticks` field.
    /// `TimeAdd { ticks` field.
    /// `TimeAdd { ticks` field.
    TimeAdd {
        /// `ticks` field.
        ticks: u64,
    },
    /// Change `target`'s gamemode.
    /// `GamemodeChange { target` field.
    /// `GamemodeChange { target` field.
    /// `GamemodeChange { target` field.
    /// `GamemodeChange { target` field.
    /// `GamemodeChange { target` field.
    /// `GamemodeChange { target` field.
    GamemodeChange {
        /// `target` field.
        target: TargetId,
        /// `mode` field.
        mode: Gamemode,
    },
    /// Give `count` of `item` (resolved to `block_state`) to `target`.
    GiveItem {
        /// `target` field.
        target: TargetId,
        /// `item` field.
        item: NamespacedId,
        /// `block_state` field.
        block_state: BlockStateId,
        /// `count` field.
        count: u32,
    },
    /// Broadcast a formatted message from `sender`.
    /// `Broadcast { sender` field.
    /// `Broadcast { sender` field.
    /// `Broadcast { sender` field.
    /// `Broadcast { sender` field.
    /// `Broadcast { sender` field.
    /// `Broadcast { sender` field.
    Broadcast {
        /// `sender` field.
        sender: String,
        /// `message` field.
        message: String,
    },
    /// Notification that `setblock ... destroy` broke a non-air block.
    BlockDestroyed {
        /// `pos` field.
        pos: BlockPos,
        /// `old_state` field.
        old_state: BlockStateId,
    },
}

/// Result of a successful command execution.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandOutcome {
    /// Human-readable English feedback lines.
    pub messages: Vec<String>,
    /// Structured non-world effects for the composition root to apply.
    pub effects: Vec<CommandEffect>,
    /// Deterministic list of committed world block edits (in ascending YZX order for `fill`).
    pub edits: Vec<WorldEdit>,
    /// Detailed cell counts when the executed command was `fill`.
    pub fill_stats: Option<FillStats>,
}

/// Typed errors returned by `execute`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandError {
    /// Caller permission level is below the command's required level.
    PermissionDenied {
        /// `command` field.
        command: &'static str,
        /// `required` field.
        required: PermissionLevel,
        /// `actual` field.
        actual: PermissionLevel,
    },
    /// `help <name>` referenced a command not in `COMMAND_SPECS`.
    UnknownHelpCommand {
        /// `name` field.
        name: String,
        /// `suggestion` field.
        suggestion: Option<String>,
    },
    /// Block name is not registered in `Registry` (never silently replaced with air).
    /// `UnknownBlock { name` field.
    /// `UnknownBlock { name` field.
    /// `UnknownBlock { name` field.
    /// `UnknownBlock { name` field.
    /// `UnknownBlock { name` field.
    /// `UnknownBlock { name` field.
    UnknownBlock {
        /// `name` field.
        name: String,
    },
    /// Item name is not registered in `Registry`.
    /// `UnknownItem { name` field.
    /// `UnknownItem { name` field.
    /// `UnknownItem { name` field.
    /// `UnknownItem { name` field.
    /// `UnknownItem { name` field.
    /// `UnknownItem { name` field.
    UnknownItem {
        /// `name` field.
        name: String,
    },
    /// `give` count is outside `MIN_GIVE_COUNT..=MAX_GIVE_COUNT`.
    /// `InvalidCount { count` field.
    /// `InvalidCount { count` field.
    /// `InvalidCount { count` field.
    /// `InvalidCount { count` field.
    /// `InvalidCount { count` field.
    /// `InvalidCount { count` field.
    InvalidCount {
        /// `count` field.
        count: u32,
        /// `min` field.
        min: u32,
        /// `max` field.
        max: u32,
    },
    /// Target player name or filtered `@s` did not match any target.
    /// `TargetNotFound { name` field.
    /// `TargetNotFound { name` field.
    /// `TargetNotFound { name` field.
    /// `TargetNotFound { name` field.
    /// `TargetNotFound { name` field.
    /// `TargetNotFound { name` field.
    TargetNotFound {
        /// `name` field.
        name: String,
    },
    /// Entity selectors (`@p`, `@a`, `@e`, `@r`) require `zc-entities` (deferred past v1).
    /// `EntitySelectorsUnavailable { base` field.
    /// `EntitySelectorsUnavailable { base` field.
    /// `EntitySelectorsUnavailable { base` field.
    /// `EntitySelectorsUnavailable { base` field.
    /// `EntitySelectorsUnavailable { base` field.
    /// `EntitySelectorsUnavailable { base` field.
    EntitySelectorsUnavailable {
        /// `base` field.
        base: SelectorBase,
    },
    /// Coordinate or rotation resolution failed.
    InvalidCoordinate(CoordError),
    /// `setblock` target `y` is outside `MIN_Y..=MAX_Y`.
    /// `OutOfWorldBounds { pos` field.
    /// `OutOfWorldBounds { pos` field.
    /// `OutOfWorldBounds { pos` field.
    /// `OutOfWorldBounds { pos` field.
    /// `OutOfWorldBounds { pos` field.
    /// `OutOfWorldBounds { pos` field.
    OutOfWorldBounds {
        /// `pos` field.
        pos: BlockPos,
    },
    /// `setblock` target chunk is not loaded.
    /// `ChunkUnloaded { pos` field.
    /// `ChunkUnloaded { pos` field.
    /// `ChunkUnloaded { pos` field.
    /// `ChunkUnloaded { pos` field.
    /// `ChunkUnloaded { pos` field.
    /// `ChunkUnloaded { pos` field.
    ChunkUnloaded {
        /// `pos` field.
        pos: BlockPos,
    },
    /// `fill` bounding box exceeds `MAX_FILL_VOLUME` (`32_768`); zero edits were applied.
    /// `FillVolumeExceeded { volume` field.
    /// `FillVolumeExceeded { volume` field.
    /// `FillVolumeExceeded { volume` field.
    /// `FillVolumeExceeded { volume` field.
    /// `FillVolumeExceeded { volume` field.
    /// `FillVolumeExceeded { volume` field.
    FillVolumeExceeded {
        /// `volume` field.
        volume: u128,
        /// `max` field.
        max: usize,
    },
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PermissionDenied {
                command,
                required,
                actual,
            } => write!(
                f,
                "permission denied for '/{command}': requires level {required}, caller has level {actual}"
            ),
            Self::UnknownHelpCommand { name, suggestion } => {
                write!(f, "unknown command '{name}' in help lookup")?;
                if let Some(ref sug) = suggestion {
                    write!(f, " (did you mean '{sug}'?)")?;
                }
                Ok(())
            }
            Self::UnknownBlock { name } => write!(f, "unknown block '{name}'"),
            Self::UnknownItem { name } => write!(f, "unknown item '{name}'"),
            Self::InvalidCount { count, min, max } => {
                write!(f, "invalid item count {count}; expected {min}..={max}")
            }
            Self::TargetNotFound { name } => write!(f, "target '{name}' not found"),
            Self::EntitySelectorsUnavailable { base } => write!(
                f,
                "selector '{base}' requires entity resolution (deferred to zc-entities); only '@s' and player names are supported in v1"
            ),
            Self::InvalidCoordinate(err) => write!(f, "invalid coordinate: {err}"),
            Self::OutOfWorldBounds { pos } => {
                write!(f, "position {pos} is outside world vertical bounds")
            }
            Self::ChunkUnloaded { pos } => {
                write!(f, "chunk {} containing {pos} is not loaded", pos.chunk_pos())
            }
            Self::FillVolumeExceeded { volume, max } => write!(
                f,
                "fill volume {volume} exceeds maximum allowed volume of {max} blocks"
            ),
        }
    }
}

impl std::error::Error for CommandError {}

impl From<CoordError> for CommandError {
    fn from(value: CoordError) -> Self {
        Self::InvalidCoordinate(value)
    }
}

/// Executes a parsed `Command` after checking caller permissions against `COMMAND_SPECS`.
///
/// Mutates `world` only for `setblock` and `fill` (recording every committed change in
/// `CommandOutcome::edits` in deterministic order). Returns structured `CommandEffect`s
/// for all non-block actions so the composition root can apply them.
///
/// # Errors
/// Returns `CommandError::PermissionDenied` if the caller lacks the required level,
/// or a typed execution error if target resolution, block/item lookup, bounds, or
/// volume checks fail.
pub fn execute(
    command: &Command,
    ctx: &dyn CallerContext,
    world: &mut World,
    registry: &Registry,
) -> Result<CommandOutcome, CommandError> {
    let required = command.required_permission();
    let actual = ctx.permission_level();
    if !actual.satisfies(required) {
        return Err(CommandError::PermissionDenied {
            command: command.name(),
            required,
            actual,
        });
    }

    match command {
        Command::Help { command: target } => exec_help(target.as_deref()),
        Command::Tp {
            target,
            destination,
            rotation,
        } => exec_tp(target, *destination, *rotation, ctx),
        Command::Time { action } => Ok(exec_time(*action, ctx)),
        Command::Seed => Ok(exec_seed(ctx)),
        Command::Gamemode { mode, target } => exec_gamemode(*mode, target.as_ref(), ctx),
        Command::Give {
            target,
            item,
            count,
        } => exec_give(target, item, *count, ctx, registry),
        Command::SetBlock { pos, block, mode } => {
            exec_setblock(*pos, block, *mode, ctx, world, registry)
        }
        Command::Fill {
            from,
            to,
            block,
            mode,
        } => exec_fill(*from, *to, block, *mode, ctx, world, registry),
        Command::Say { message } => Ok(exec_say(message, ctx)),
    }
}

fn exec_help(target: Option<&str>) -> Result<CommandOutcome, CommandError> {
    let messages = match target {
        None => format_help_all(),
        Some(name) => format_help_command(name).ok_or_else(|| {
            let names = command_names();
            let sug = closest_match(name, &names, 2).map(str::to_owned);
            CommandError::UnknownHelpCommand {
                name: name.to_owned(),
                suggestion: sug,
            }
        })?,
    };
    Ok(CommandOutcome {
        messages,
        ..CommandOutcome::default()
    })
}

fn exec_tp(
    target: &TargetSelector,
    destination: crate::coord::Coords3,
    rotation: Option<crate::coord::Rotation>,
    ctx: &dyn CallerContext,
) -> Result<CommandOutcome, CommandError> {
    let resolved_target = resolve_target_v1(target, ctx)?;
    let pos = resolve_position(destination, ctx.caller_position(), ctx.caller_look())?;
    let (yaw, pitch) = match rotation {
        Some(rot) => {
            let resolved_rot = resolve_rotation(rot, ctx.caller_look())?;
            (Some(resolved_rot.yaw), Some(resolved_rot.pitch))
        }
        None => (None, None),
    };
    let msg = format!(
        "Teleported {} to ({:.2}, {:.2}, {:.2})",
        resolved_target, pos.x, pos.y, pos.z
    );
    Ok(CommandOutcome {
        messages: vec![msg],
        effects: vec![CommandEffect::Teleport {
            target: resolved_target,
            pos,
            yaw,
            pitch,
        }],
        edits: Vec::new(),
        fill_stats: None,
    })
}

fn exec_time(action: TimeAction, ctx: &dyn CallerContext) -> CommandOutcome {
    match action {
        TimeAction::Set(ticks) => CommandOutcome {
            messages: vec![format!("Set the time to {ticks}")],
            effects: vec![CommandEffect::TimeSet { ticks }],
            edits: Vec::new(),
            fill_stats: None,
        },
        TimeAction::Add(ticks) => CommandOutcome {
            messages: vec![format!("Added {ticks} to the time")],
            effects: vec![CommandEffect::TimeAdd { ticks }],
            edits: Vec::new(),
            fill_stats: None,
        },
        TimeAction::Query(query) => {
            let wt = ctx.world_time();
            let (label, value) = match query {
                TimeQuery::Daytime => ("daytime", wt.time_of_day()),
                TimeQuery::Gametime => ("gametime", wt.game_time),
                TimeQuery::Day => ("day", wt.day_count()),
            };
            CommandOutcome {
                messages: vec![format!("The time ({label}) is {value}")],
                effects: Vec::new(),
                edits: Vec::new(),
                fill_stats: None,
            }
        }
    }
}

fn exec_seed(ctx: &dyn CallerContext) -> CommandOutcome {
    let seed = ctx.world_seed();
    CommandOutcome {
        messages: vec![format!("Seed: [{seed}]")],
        effects: Vec::new(),
        edits: Vec::new(),
        fill_stats: None,
    }
}

fn exec_gamemode(
    mode: Gamemode,
    target: Option<&TargetSelector>,
    ctx: &dyn CallerContext,
) -> Result<CommandOutcome, CommandError> {
    let resolved_target = match target {
        Some(sel) => resolve_target_v1(sel, ctx)?,
        None => TargetId::new(ctx.caller_name()),
    };
    let msg = format!("Set {resolved_target}'s gamemode to {mode}");
    Ok(CommandOutcome {
        messages: vec![msg],
        effects: vec![CommandEffect::GamemodeChange {
            target: resolved_target,
            mode,
        }],
        edits: Vec::new(),
        fill_stats: None,
    })
}

fn exec_give(
    target: &TargetSelector,
    item: &NamespacedId,
    count: u32,
    ctx: &dyn CallerContext,
    registry: &Registry,
) -> Result<CommandOutcome, CommandError> {
    if !(MIN_GIVE_COUNT..=MAX_GIVE_COUNT).contains(&count) {
        return Err(CommandError::InvalidCount {
            count,
            min: MIN_GIVE_COUNT,
            max: MAX_GIVE_COUNT,
        });
    }
    let resolved_target = resolve_target_v1(target, ctx)?;
    let block_state =
        registry
            .id_by_key(item.as_str())
            .ok_or_else(|| CommandError::UnknownItem {
                name: item.as_str().to_owned(),
            })?;
    let msg = format!("Gave {count} [{item}] to {resolved_target}");
    Ok(CommandOutcome {
        messages: vec![msg],
        effects: vec![CommandEffect::GiveItem {
            target: resolved_target,
            item: item.clone(),
            block_state,
            count,
        }],
        edits: Vec::new(),
        fill_stats: None,
    })
}

fn exec_setblock(
    coords: crate::coord::Coords3,
    block: &NamespacedId,
    mode: SetBlockMode,
    ctx: &dyn CallerContext,
    world: &mut World,
    registry: &Registry,
) -> Result<CommandOutcome, CommandError> {
    let pos = resolve_block_pos(coords, ctx.caller_position(), ctx.caller_look())?;
    let new_state =
        registry
            .id_by_key(block.as_str())
            .ok_or_else(|| CommandError::UnknownBlock {
                name: block.as_str().to_owned(),
            })?;

    if !pos.is_in_bounds() {
        return Err(CommandError::OutOfWorldBounds { pos });
    }
    if !world.contains_chunk(pos.chunk_pos()) {
        return Err(CommandError::ChunkUnloaded { pos });
    }

    let old_state = world.get_block(pos);
    if mode == SetBlockMode::Keep && !old_state.is_air() {
        return Ok(CommandOutcome {
            messages: vec![format!("Kept existing block at {pos} (mode: keep)")],
            effects: Vec::new(),
            edits: Vec::new(),
            fill_stats: None,
        });
    }

    let mut effects = Vec::new();
    if mode == SetBlockMode::Destroy && !old_state.is_air() {
        effects.push(CommandEffect::BlockDestroyed { pos, old_state });
    }

    if old_state == new_state {
        return Ok(CommandOutcome {
            messages: vec![format!("Block at {pos} is already {block}")],
            effects,
            edits: Vec::new(),
            fill_stats: None,
        });
    }

    let _ = world
        .set_block(pos, new_state, registry)
        .map_err(|_| CommandError::ChunkUnloaded { pos })?;

    Ok(CommandOutcome {
        messages: vec![format!("Changed the block at {pos} to {block}")],
        effects,
        edits: vec![WorldEdit {
            pos,
            old_state,
            new_state,
        }],
        fill_stats: None,
    })
}

fn exec_fill(
    from: crate::coord::Coords3,
    to: crate::coord::Coords3,
    block: &NamespacedId,
    mode: FillMode,
    ctx: &dyn CallerContext,
    world: &mut World,
    registry: &Registry,
) -> Result<CommandOutcome, CommandError> {
    let p1 = resolve_block_pos(from, ctx.caller_position(), ctx.caller_look())?;
    let p2 = resolve_block_pos(to, ctx.caller_position(), ctx.caller_look())?;

    let min_x = p1.x.min(p2.x);
    let max_x = p1.x.max(p2.x);
    let min_y = p1.y.min(p2.y);
    let max_y = p1.y.max(p2.y);
    let min_z = p1.z.min(p2.z);
    let max_z = p1.z.max(p2.z);

    let dx = (i128::from(max_x) - i128::from(min_x) + 1).unsigned_abs();
    let dy = (i128::from(max_y) - i128::from(min_y) + 1).unsigned_abs();
    let dz = (i128::from(max_z) - i128::from(min_z) + 1).unsigned_abs();
    let volume = dx.saturating_mul(dy).saturating_mul(dz);

    if volume > MAX_FILL_VOLUME as u128 {
        return Err(CommandError::FillVolumeExceeded {
            volume,
            max: MAX_FILL_VOLUME,
        });
    }

    let target_state =
        registry
            .id_by_key(block.as_str())
            .ok_or_else(|| CommandError::UnknownBlock {
                name: block.as_str().to_owned(),
            })?;

    // Safe: volume <= MAX_FILL_VOLUME (32_768) fits in usize on all supported platforms.
    let volume_usize = usize::try_from(volume).unwrap_or(MAX_FILL_VOLUME);
    let mut stats = FillStats {
        volume: volume_usize,
        ..FillStats::default()
    };
    let mut edits = Vec::new();

    // Deterministic ascending YZX order matching zc-world and zc-behavior.
    for y in min_y..=max_y {
        for z in min_z..=max_z {
            for x in min_x..=max_x {
                let pos = BlockPos::new(x, y, z);
                if !pos.is_in_bounds() {
                    stats.skipped_out_of_bounds += 1;
                    continue;
                }
                if !world.contains_chunk(pos.chunk_pos()) {
                    stats.skipped_unloaded += 1;
                    continue;
                }

                let is_shell = x == min_x
                    || x == max_x
                    || y == min_y
                    || y == max_y
                    || z == min_z
                    || z == max_z;

                let old_state = world.get_block(pos);
                let Some(desired) = desired_fill_state(mode, is_shell, old_state, target_state)
                else {
                    stats.skipped_mode += 1;
                    continue;
                };
                if old_state == desired {
                    stats.unchanged += 1;
                    continue;
                }

                if world.set_block(pos, desired, registry).is_ok() {
                    stats.placed += 1;
                    edits.push(WorldEdit {
                        pos,
                        old_state,
                        new_state: desired,
                    });
                } else {
                    stats.skipped_unloaded += 1;
                }
            }
        }
    }

    let msg = format!(
        "Filled {} block(s) ({} unchanged, {} skipped: {} unloaded, {} out of bounds, {} by mode)",
        stats.placed,
        stats.unchanged,
        stats.skipped(),
        stats.skipped_unloaded,
        stats.skipped_out_of_bounds,
        stats.skipped_mode
    );

    Ok(CommandOutcome {
        messages: vec![msg],
        effects: Vec::new(),
        edits,
        fill_stats: Some(stats),
    })
}

const fn desired_fill_state(
    mode: FillMode,
    is_shell: bool,
    existing: BlockStateId,
    target: BlockStateId,
) -> Option<BlockStateId> {
    match mode {
        FillMode::Replace => Some(target),
        FillMode::Keep => {
            if existing.is_air() {
                Some(target)
            } else {
                None
            }
        }
        FillMode::Outline => {
            if is_shell {
                Some(target)
            } else {
                None
            }
        }
        FillMode::Hollow => {
            if is_shell {
                Some(target)
            } else {
                Some(BlockStateId::AIR)
            }
        }
    }
}

fn exec_say(message: &str, ctx: &dyn CallerContext) -> CommandOutcome {
    let sender = ctx.caller_name().to_owned();
    let formatted = format!("[{sender}] {message}");
    CommandOutcome {
        messages: vec![formatted],
        effects: vec![CommandEffect::Broadcast {
            sender,
            message: message.to_owned(),
        }],
        edits: Vec::new(),
        fill_stats: None,
    }
}

fn resolve_target_v1(
    target: &TargetSelector,
    ctx: &dyn CallerContext,
) -> Result<TargetId, CommandError> {
    match target {
        TargetSelector::PlayerName(name) => ctx
            .resolve_player(name)
            .ok_or_else(|| CommandError::TargetNotFound { name: name.clone() }),
        TargetSelector::Entity { base, args } => match base {
            SelectorBase::SelfEntity => {
                let caller = ctx.caller_name();
                for arg in args {
                    match arg {
                        SelectorArg::Name { value, negated } => {
                            let matched = caller == value;
                            if (*negated && matched) || (!*negated && !matched) {
                                return Err(CommandError::TargetNotFound {
                                    name: "@s".to_owned(),
                                });
                            }
                        }
                        SelectorArg::Distance(range) => {
                            if !range.contains(0.0) {
                                return Err(CommandError::TargetNotFound {
                                    name: "@s".to_owned(),
                                });
                            }
                        }
                        SelectorArg::Type { id, negated } => {
                            let is_player = id.as_str() == "zc:player";
                            if (*negated && is_player) || (!*negated && !is_player) {
                                return Err(CommandError::TargetNotFound {
                                    name: "@s".to_owned(),
                                });
                            }
                        }
                        SelectorArg::Limit(_) | SelectorArg::Sort(_) => {}
                    }
                }
                Ok(TargetId::new(caller))
            }
            other => Err(CommandError::EntitySelectorsUnavailable { base: *other }),
        },
    }
}
