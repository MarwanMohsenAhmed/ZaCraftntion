//! Pure command parser, coordinate resolver, target selector AST, permission-checked
//! dispatcher, execution core, and unified spec-table help/completion for `ZaCraftntion`.
//!
//! # Example
//!
//! ```
//! use zc_commands::{
//!     complete, execute, parse, CallerContext, LookAngles, PermissionLevel, Pos3, TargetId,
//!     WorldTime,
//! };
//! use zc_registry::Registry;
//! use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};
//!
//! struct DemoCaller;
//!
//! impl CallerContext for DemoCaller {
//!     fn caller_name(&self) -> &str { "Neon" }
//!     fn caller_position(&self) -> Pos3 { Pos3::new(0.0, 64.0, 0.0) }
//!     fn caller_look(&self) -> LookAngles { LookAngles::new(0.0, 0.0) }
//!     fn permission_level(&self) -> PermissionLevel { PermissionLevel::GAMEMASTER }
//!     fn world_seed(&self) -> u64 { 42 }
//!     fn world_time(&self) -> WorldTime { WorldTime { day_time: 1000, game_time: 5000 } }
//!     fn resolve_player(&self, name: &str) -> Option<TargetId> {
//!         (name == "Neon").then(|| TargetId::new(name))
//!     }
//! }
//!
//! let registry = Registry::builtin();
//! let mut world = World::new();
//! world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
//!
//! let cmd = parse("/setblock ~1 ~0 ~0 stone").unwrap();
//! let outcome = execute(&cmd, &DemoCaller, &mut world, &registry).unwrap();
//! assert_eq!(outcome.edits.len(), 1);
//! assert_eq!(outcome.edits[0].pos, BlockPos::new(1, 64, 0));
//!
//! let completions = complete("/gamemode c", &[]);
//! assert_eq!(completions, vec!["creative"]);
//! ```

#![forbid(unsafe_code)]

/// Tab-completion generated from the command spec table.
pub mod complete;
/// Absolute/relative/local coordinates and pure resolution.
pub mod coord;
/// Permission-checked execution core and structured effects.
pub mod exec;
/// Command grammar parser with positioned errors.
pub mod parser;
/// Target selector AST (`@p`, `@a`, `@e`, `@s`, `@r`, names, args).
pub mod selector;
/// Single source of truth: command specs, help, permissions.
pub mod spec;
/// Shared command types, gamemodes, permission levels, constants.
pub mod types;

pub use complete::{complete, complete_with_context, CompletionContext};
pub use coord::{
    resolve_block_pos, resolve_position, resolve_rotation, CoordError, Coordinate, Coords3,
    LookAngles, LookBasis, Pos3, Rotation,
};
pub use exec::{
    execute, CallerContext, CommandEffect, CommandError, CommandOutcome, FillStats, TargetId,
    WorldEdit, WorldTime,
};
pub use parser::{parse, ParseError, ParseErrorKind};
pub use selector::{
    DistanceRange, SelectorArg, SelectorBase, SortOrder, TargetSelector, SELECTOR_ARG_KEYS,
};
pub use spec::{
    arg_kind_literals, closest_match, command_names, find_command_spec, format_help_all,
    format_help_command, levenshtein, time_value_literals, ArgKind, ArgSpec, CommandSpec,
    COMMAND_SPECS, TIME_SUBCOMMANDS, TIME_VALUE_LITERALS,
};
pub use types::{
    Command, FillMode, Gamemode, NamespacedId, PermissionLevel, SetBlockMode, Span, TimeAction,
    TimePreset, TimeQuery, DEFAULT_NAMESPACE, MAX_FILL_VOLUME, MAX_GIVE_COUNT, MAX_INPUT_LEN,
    MAX_PLAYER_NAME_LEN, MIN_GIVE_COUNT, TICKS_PER_DAY, TIME_DAY, TIME_MIDNIGHT, TIME_NIGHT,
    TIME_NOON,
};
