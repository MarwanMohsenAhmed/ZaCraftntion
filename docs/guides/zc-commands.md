# Library Guide: `zc-commands`

## 1. Purpose and Non-Goals

`zc-commands` owns the pure command parser, coordinate resolver, target selector AST, permission-checked dispatcher, execution core, and unified spec-table help/completion engine for ZaCraftntion (R7a, stage 2 start):
- Pure, bounded (`MAX_INPUT_LEN = 4096` bytes), panic-free UTF-8 parser (`parse`) with exact char-boundary-safe byte-span diagnostics and deterministic Levenshtein suggestions.
- Pinned v1 command set (9 commands): `help`, `tp`, `time`, `seed`, `gamemode`, `give`, `setblock`, `fill`, `say`.
- Typed coordinate parsing (`Absolute`, `Relative ~`, `Local ^`) and pure resolution (`resolve_position`, `resolve_block_pos`, `resolve_rotation`) with negative-coordinate floor semantics, yaw wrapping to `[-180°, 180°)` (`[-π, π)`), pitch clamping to `[-90°, 90°]`, and Y-up right-handed look basis matching `zc-sim`.
- Full target selector AST (`@p`, `@a`, `@e`, `@s`, `@r`, plain player names, and bracket arguments `type=`, `distance=`, `limit=`, `sort=`, `name=`).
- Permission levels `0..=4` (`PermissionLevel`) enforced by `execute` before target/block/world access.
- Execution core (`execute`) returning human feedback messages, structured `CommandEffect` values, deterministic ascending-YZX `Vec<WorldEdit>` lists, and honest `FillStats` (`placed`, `unchanged`, `skipped_unloaded`, `skipped_out_of_bounds`, `skipped_mode`) with a hard `32,768`-cell volume cap checked before any world edit.
- Single source of truth (`COMMAND_SPECS`) driving `help`, `complete`, permission checks, and unknown-command suggestions.

`zc-commands` deliberately does **not** own:
- Chat UI, command history, keybindings, or HUD rendering (`zc-game`).
- Command block state, block entity storage, or redstone trigger wiring (`zc-behavior` + `zc-game`, stage 2b).
- Entity storage, entity selector resolution (`@p`, `@a`, `@e`, `@r`), `summon`, `kill`, `execute`, status effects, or item drop spawning (`zc-entities` / later stages).
- Relighting (`zc-lighting`), meshing (`zc-meshing`), or block neighbor wakeups (`zc-behavior`) — the composition root feeds `CommandOutcome::edits` into `BehaviorEngine::neighbor_changed` and `zc-lighting`.
- World storage or registry definitions (`zc-world`, `zc-registry`).

## 2. Dependencies

- Internal crate dependencies:
  - `zc-registry` — `BlockStateId`, `Registry` (`id_by_key` for block/item resolution).
  - `zc-world` — `BlockPos`, `World`, `WorldError` (`contains_chunk`, `get_block`, `set_block`).
- External crate dependencies: **none** (`std` only, including tests and benchmark example).
- Edition & portability: Rust edition `2021` (no `let`-chains), no GPU/window/OS/thread/wall-clock dependencies in the library, `wasm32`-ready.
- Safety: `#![forbid(unsafe_code)]` is enforced directly in `src/lib.rs`.

## 3. Concepts and Invariants

### Grammar (v1, as implemented)

```text
line         := ws* ('/' )? command ws*       // ws = Unicode char::is_whitespace; no ws after '/'
command      := help | tp | time | seed | gamemode | give | setblock | fill | say

help         := "help" (ws+ '/'? word)?       // bare '/' rejected
tp           := "tp" ws+ target ws+ coords3 (ws+ rot_coord ws+ rot_coord)?
time         := "time" ws+ ( "set" ws+ (time_preset | u64)
                           | "add" ws+ u64
                           | "query" (ws+ time_query)? )
seed         := "seed"
gamemode     := "gamemode" ws+ gm_name (ws+ target)?
give         := "give" ws+ target ws+ namespaced_id (ws+ u32)?
setblock     := "setblock" ws+ coords3 ws+ namespaced_id (ws+ setblock_mode)?
fill         := "fill" ws+ coords3 ws+ coords3 ws+ namespaced_id (ws+ fill_mode)?
say          := "say" ws+ <non-empty rest of line, trailing whitespace trimmed>

coords3      := coord ws+ coord ws+ coord     // all Local '^', or none Local
coord        := finite_f64 | '~' finite_f64? | '^' finite_f64?
rot_coord    := finite_f64 | '~' finite_f64?  // degrees; '^' rejected

target       := player_name | '@' ('p'|'a'|'e'|'s'|'r') ('[' sel_args? ']')?
player_name  := [A-Za-z0-9_]{1..=32}
sel_args     := sel_arg (',' sel_arg)*        // no duplicate keys, no trailing ','
sel_arg      := "type" '=' '!'? namespaced_id
              | "distance" '=' (dist | ".." dist | dist ".." | dist ".." dist)
              | "limit" '=' positive_u32
              | "sort" '=' ("nearest"|"furthest"|"random"|"arbitrary")
              | "name" '=' '!'? (quoted_string | unquoted_token)

namespaced_id := ([a-z0-9_.-]+ ':')? [a-z0-9_./-]+   // bare names default to "zc:"
time_preset   := "day" (1000) | "noon" (6000) | "night" (13000) | "midnight" (18000)
time_query    := "daytime" | "gametime" | "day"
gm_name       := "survival" | "creative" | "adventure" | "spectator"
setblock_mode := "replace" | "keep" | "destroy"
fill_mode     := "replace" | "keep" | "hollow" | "outline"
```

### Permission Table (`0..=4`)

| Level | Constant | Commands Required at Level | Notes |
|---:|---|---|---|
| `0` | `PermissionLevel::ALL` | `help` | Read-only discovery for all callers. |
| `1` | `PermissionLevel::MODERATOR` | `say` | System-tagged broadcast (`[caller] msg`). |
| `2` | `PermissionLevel::GAMEMASTER` | `seed`, `tp`, `time`, `gamemode`, `give`, `setblock`, `fill` | Gameplay & world commands; matches future command-block execution level. |
| `3` | `PermissionLevel::ADMIN` | *(reserved)* | Future server administration commands. |
| `4` | `PermissionLevel::OWNER` | *(reserved)* | Future operator/shutdown commands. |

- `execute` checks `ctx.permission_level().satisfies(command.required_permission())` **first**, before resolving targets, blocks, or coordinates.

### Coordinate, Execution & Determinism Invariants

- **UTF-8 span safety:** Every `ParseError::span` returned by `parse(input)` is guaranteed to satisfy `input.is_char_boundary(span.start) && input.is_char_boundary(span.end) && span.start <= span.end && span.end <= input.len()`, including `InputTooLong` on multi-byte UTF-8 inputs.
- **Look basis (matching `zc-sim`):** Y-up, right-handed, `yaw` and `pitch` in radians (`yaw = 0` faces `-Z`, `+yaw` turns right toward `+X`, `+pitch` looks up toward `+Y`):
  - `forward = (sin(yaw)*cos(pitch), sin(pitch), -cos(yaw)*cos(pitch))`
  - `left = (-cos(yaw), 0, -sin(yaw))`
  - `up = (-sin(yaw)*sin(pitch), cos(pitch), cos(yaw)*sin(pitch))`
  - Local `(^dl, ^du, ^df)` resolves to `origin + left*dl + up*du + forward*df`.
- **Rotation normalization:** `resolve_rotation` wraps yaw into `[-180°, 180°)` (`[-π, π)`) and clamps pitch to `[-90°, 90°]` (`[-π/2, π/2]`) so repeated relative teleports cannot overflow or invert the camera.
- **Negative block flooring:** `resolve_block_pos` applies `f64::floor()` per axis (`-0.1 -> -1`, `-1.0 -> -1`, `-1.5 -> -2`) and validates `i32::MIN..=i32::MAX`.
- **Teleport bounds policy:** `tp` validates that destination `x`, `y`, `z` floor within `i32::MIN..=i32::MAX` (rejecting extreme finite values like `1e300` with `CoordError::OutOfBlockBounds`), while allowing unloaded chunks (for chunk streaming) and Y outside `MIN_Y..=MAX_Y` (creative flight / void); `zc-game` owns unloaded/void teleport policy.
- **No silent air:** Unknown block/item names return `CommandError::UnknownBlock` / `CommandError::UnknownItem`.
- **Execution honesty (`setblock destroy`):** `setblock ... destroy` emits `CommandEffect::BlockDestroyed` only when the target cell was non-air **and** actually changed (`old_state != new_state`). Replacing a block with the identical state is a clean no-op with zero edits and zero effects.
- **Fill cap & deterministic order:** `fill` computes inclusive box volume in `u128` before any write; volumes `> MAX_FILL_VOLUME` (`32,768`) return `Err(CommandError::FillVolumeExceeded)` with zero edits. Accepted fills iterate strictly in ascending `(y, z, x)` order, and `placed + unchanged + skipped() == volume` always holds.
- **Non-entity callers (`@s`):** `CallerContext::self_target()` defaults to `Some(TargetId::new(self.caller_name()))` for player callers; non-entity callers (command blocks, server console) override it to return `None` so `@s` and omitted-target `/gamemode` fail cleanly with `CommandError::TargetNotFound`.
- **Single spec table:** `COMMAND_SPECS` is the sole authority for `help`, `complete`, permission lookup, and unknown-command suggestions.

## 4. Public API Reference

### Constants

```rust
pub const MAX_INPUT_LEN: usize = 4096;
pub const MAX_FILL_VOLUME: usize = 32_768;
pub const MIN_GIVE_COUNT: u32 = 1;
pub const MAX_GIVE_COUNT: u32 = 6_400;
pub const MAX_PLAYER_NAME_LEN: usize = 32;
pub const DEFAULT_NAMESPACE: &str = "zc";
pub const TICKS_PER_DAY: u64 = 24_000;
pub const TIME_DAY: u64 = 1_000;
pub const TIME_NOON: u64 = 6_000;
pub const TIME_NIGHT: u64 = 13_000;
pub const TIME_MIDNIGHT: u64 = 18_000;
pub const SELECTOR_ARG_KEYS: &[&str] = &["type", "distance", "limit", "sort", "name"];
pub const TIME_SUBCOMMANDS: &[&str] = &["set", "add", "query"];
pub const COMMAND_SPECS: &[CommandSpec];
```

### Core Types (`types`)

```rust
pub struct Span { pub start: usize, pub end: usize }
impl Span {
    pub const fn new(start: usize, end: usize) -> Self;
    pub const fn point(offset: usize) -> Self;
}

#[repr(transparent)]
pub struct PermissionLevel(u8);
impl PermissionLevel {
    pub const ALL: Self;        // 0
    pub const MODERATOR: Self;  // 1
    pub const GAMEMASTER: Self; // 2
    pub const ADMIN: Self;      // 3
    pub const OWNER: Self;      // 4
    pub const MAX: u8 = 4;
    pub const fn new(level: u8) -> Option<Self>;
    pub const fn get(self) -> u8;
    pub const fn satisfies(self, required: Self) -> bool;
}

pub struct NamespacedId { /* private */ }
impl NamespacedId {
    pub fn parse(raw: &str) -> Result<Self, &'static str>;
    pub fn as_str(&self) -> &str;
    pub fn namespace(&self) -> &str;
    pub fn name(&self) -> &str;
}

pub enum Gamemode { Survival, Creative, Adventure, Spectator }
pub enum SetBlockMode { Replace, Keep, Destroy }
pub enum FillMode { Replace, Keep, Hollow, Outline }
pub enum TimePreset { Day, Noon, Night, Midnight }
pub enum TimeQuery { Daytime, Gametime, Day }
pub enum TimeAction { Set(u64), Add(u64), Query(TimeQuery) }

pub enum Command {
    Help { command: Option<String> },
    Tp { target: TargetSelector, destination: Coords3, rotation: Option<Rotation> },
    Time { action: TimeAction },
    Seed,
    Gamemode { mode: Gamemode, target: Option<TargetSelector> },
    Give { target: TargetSelector, item: NamespacedId, count: u32 },
    SetBlock { pos: Coords3, block: NamespacedId, mode: SetBlockMode },
    Fill { from: Coords3, to: Coords3, block: NamespacedId, mode: FillMode },
    Say { message: String },
}
impl Command {
    pub const fn name(&self) -> &'static str;
    pub fn required_permission(&self) -> PermissionLevel;
}
```

### Coordinates (`coord`)

```rust
pub struct Pos3 { pub x: f64, pub y: f64, pub z: f64 }
impl Pos3 { pub const fn new(x: f64, y: f64, z: f64) -> Self; pub fn is_finite(self) -> bool; }

pub struct LookAngles { pub yaw: f64, pub pitch: f64 }
impl LookAngles {
    pub const fn new(yaw: f64, pitch: f64) -> Self;
    pub fn from_degrees(yaw_deg: f64, pitch_deg: f64) -> Self;
    pub fn to_degrees(self) -> (f64, f64);
    pub fn basis(self) -> LookBasis;
}

pub struct LookBasis { pub left: Pos3, pub up: Pos3, pub forward: Pos3 }
pub enum Coordinate { Absolute(f64), Relative(f64), Local(f64) }
impl Coordinate { pub const fn is_local(self) -> bool; }

pub struct Coords3 { pub x: Coordinate, pub y: Coordinate, pub z: Coordinate }
impl Coords3 {
    pub const fn new(x: Coordinate, y: Coordinate, z: Coordinate) -> Self;
    pub const fn is_all_local(self) -> bool;
    pub const fn is_mixed_local(self) -> bool;
}

pub struct Rotation { pub yaw: Coordinate, pub pitch: Coordinate }
pub enum CoordError { NonFinite, MixedLocalCoordinates, LocalRotationUnsupported, OutOfBlockBounds }

pub fn resolve_position(coords: Coords3, origin: Pos3, look: LookAngles) -> Result<Pos3, CoordError>;
pub fn resolve_block_pos(coords: Coords3, origin: Pos3, look: LookAngles) -> Result<BlockPos, CoordError>;
pub fn resolve_rotation(rot: Rotation, current: LookAngles) -> Result<LookAngles, CoordError>;
```

### Selectors (`selector`)

```rust
pub enum SelectorBase { NearestPlayer, AllPlayers, AllEntities, SelfEntity, RandomPlayer }
pub enum SortOrder { Nearest, Furthest, Random, Arbitrary }
pub struct DistanceRange { pub min: Option<f64>, pub max: Option<f64> }
impl DistanceRange { pub fn contains(self, distance: f64) -> bool; }
pub enum SelectorArg {
    Type { id: NamespacedId, negated: bool },
    Distance(DistanceRange),
    Limit(u32),
    Sort(SortOrder),
    Name { value: String, negated: bool },
}
impl SelectorArg { pub const fn key(&self) -> &'static str; }
pub enum TargetSelector {
    PlayerName(String),
    Entity { base: SelectorBase, args: Vec<SelectorArg> },
}
impl TargetSelector { pub const fn self_entity() -> Self; }
```

### Parser, Spec Table, and Completion (`parser`, `spec`, `complete`)

```rust
pub enum ParseErrorKind {
    InputTooLong, EmptyInput, UnknownCommand, MissingArgument, TrailingInput,
    InvalidNumber, MixedLocalCoordinates, LocalRotationUnsupported, InvalidKeyword,
    InvalidIdentifier, InvalidTarget, UnknownSelectorArg, DuplicateSelectorArg,
    InvalidSelectorValue, MalformedSelectorSyntax,
}
pub struct ParseError {
    pub kind: ParseErrorKind,
    pub span: Span,
    pub message: String,
    pub suggestion: Option<String>,
}
impl ParseError { pub const fn byte_offset(&self) -> usize; }

pub fn parse(input: &str) -> Result<Command, ParseError>;

pub struct CompletionContext<'a> { pub blocks: &'a [&'a str], pub players: &'a [&'a str] }
impl<'a> CompletionContext<'a> {
    pub const fn with_blocks(blocks: &'a [&'a str]) -> Self;
    pub const fn new(blocks: &'a [&'a str], players: &'a [&'a str]) -> Self;
}
pub fn complete(input: &str, blocks: &[&str]) -> Vec<String>;
pub fn complete_with_context(input: &str, ctx: &CompletionContext<'_>) -> Vec<String>;

pub enum ArgKind {
    CommandName, Target, Coord, Rotation, LiteralSet(&'static [&'static str]),
    TimeValue, Gamemode, BlockOrItem, Count, SetBlockMode, FillMode, GreedyMessage,
}
pub struct ArgSpec { pub name: &'static str, pub kind: ArgKind, pub optional: bool }
pub struct CommandSpec {
    pub name: &'static str,
    pub permission: PermissionLevel,
    pub usage: &'static str,
    pub summary: &'static str,
    pub args: &'static [ArgSpec],
}
pub fn find_command_spec(name: &str) -> Option<&'static CommandSpec>;
pub fn command_names() -> Vec<&'static str>;
pub fn format_help_all() -> Vec<String>;
pub fn format_help_command(name: &str) -> Option<Vec<String>>;
pub fn arg_kind_literals(kind: ArgKind) -> &'static [&'static str];
pub fn time_value_literals(subcommand: &str) -> &'static [&'static str];
pub fn closest_match<'a>(input: &str, candidates: &[&'a str], max_distance: usize) -> Option<&'a str>;
pub fn levenshtein(a: &str, b: &str) -> usize;
```

### Execution Core (`exec`)

```rust
pub struct TargetId(pub String);
impl TargetId { pub fn new(name: impl Into<String>) -> Self; pub fn as_str(&self) -> &str; }

pub struct WorldTime { pub day_time: u64, pub game_time: u64 }
impl WorldTime { pub const fn time_of_day(self) -> u64; pub const fn day_count(self) -> u64; }

pub trait CallerContext {
    fn caller_name(&self) -> &str;
    fn caller_position(&self) -> Pos3;
    fn caller_look(&self) -> LookAngles;
    fn permission_level(&self) -> PermissionLevel;
    fn world_seed(&self) -> u64;
    fn world_time(&self) -> WorldTime;
    fn resolve_player(&self, name: &str) -> Option<TargetId>;
    fn self_target(&self) -> Option<TargetId> { Some(TargetId::new(self.caller_name())) }
}

pub struct WorldEdit { pub pos: BlockPos, pub old_state: BlockStateId, pub new_state: BlockStateId }
pub struct FillStats {
    pub volume: usize,
    pub placed: usize,
    pub unchanged: usize,
    pub skipped_out_of_bounds: usize,
    pub skipped_unloaded: usize,
    pub skipped_mode: usize,
}
impl FillStats { pub const fn skipped(self) -> usize; }

pub enum CommandEffect {
    Teleport { target: TargetId, pos: Pos3, yaw: Option<f64>, pitch: Option<f64> },
    TimeSet { ticks: u64 },
    TimeAdd { ticks: u64 },
    GamemodeChange { target: TargetId, mode: Gamemode },
    GiveItem { target: TargetId, item: NamespacedId, block_state: BlockStateId, count: u32 },
    Broadcast { sender: String, message: String },
    BlockDestroyed { pos: BlockPos, old_state: BlockStateId },
}
pub struct CommandOutcome {
    pub messages: Vec<String>,
    pub effects: Vec<CommandEffect>,
    pub edits: Vec<WorldEdit>,
    pub fill_stats: Option<FillStats>,
}
pub enum CommandError {
    PermissionDenied { command: &'static str, required: PermissionLevel, actual: PermissionLevel },
    UnknownHelpCommand { name: String, suggestion: Option<String> },
    UnknownBlock { name: String },
    UnknownItem { name: String },
    InvalidCount { count: u32, min: u32, max: u32 },
    TargetNotFound { name: String },
    EntitySelectorsUnavailable { base: SelectorBase },
    InvalidCoordinate(CoordError),
    OutOfWorldBounds { pos: BlockPos },
    ChunkUnloaded { pos: BlockPos },
    FillVolumeExceeded { volume: u128, max: usize },
}

pub fn execute(
    command: &Command,
    ctx: &dyn CallerContext,
    world: &mut World,
    registry: &Registry,
) -> Result<CommandOutcome, CommandError>;
```

### Usage Example

```rust
use zc_commands::{complete, execute, parse, CallerContext, LookAngles, PermissionLevel, Pos3, TargetId, WorldTime};
use zc_registry::Registry;
use zc_world::{ChunkColumn, ChunkPos, World};

// Implement CallerContext on player/CLI/command-block state (returning `None` from `self_target()` for command blocks), then:
// let cmd = parse("/fill 0 64 0 3 66 3 stone hollow")?;
// let outcome = execute(&cmd, &caller, &mut world, &registry)?;
// for edit in &outcome.edits { /* feed to BehaviorEngine::neighbor_changed + zc-lighting */ }
```

## 5. Data Layout and Memory

Measured and test-pinned sizes on `x86_64` Linux (`rustc 1.100.1`):
- `PermissionLevel`, `Gamemode`, `SetBlockMode`, `FillMode`, `SelectorBase`, `SortOrder`: **1 byte** each.
- `WorldEdit`, `Span`, `LookAngles`: **16 bytes** each.
- `Pos3`: **24 bytes**.
- **Bounded memory:** `parse` rejects inputs `> 4,096` bytes before allocation; `fill` caps `edits.len() <= 32,768` (`32,768 * 16 B = 512 KiB` worst-case edit vector).

## 6. Errors and Edge Cases

### Complete Error Catalogue

- **Parse errors (`ParseErrorKind`):** `InputTooLong` (char-boundary aligned), `EmptyInput`, `UnknownCommand` (with closest command suggestion), `MissingArgument`, `TrailingInput`, `InvalidNumber` (including `NaN`/`±inf` and numeric `time set` overflow/negatives), `MixedLocalCoordinates`, `LocalRotationUnsupported`, `InvalidKeyword` (with closest keyword suggestion; also rejects `/help /`), `InvalidIdentifier`, `InvalidTarget`, `UnknownSelectorArg` (with closest key suggestion), `DuplicateSelectorArg` (checked before value parsing), `InvalidSelectorValue` (`limit=0`, negative/`-0.0` distance, `min > max`, `..` empty bounds, `...` triple dots, unquoted structural chars `!`, `"`, `[`, `=` in `name=`), `MalformedSelectorSyntax` (unterminated `[` or `"`, unsupported escapes with exact `\x` span, missing `=`, trailing `,`, trailing chars after `]`).
- **Coordinate errors (`CoordError`):** `NonFinite`, `MixedLocalCoordinates`, `LocalRotationUnsupported`, `OutOfBlockBounds`.
- **Execution errors (`CommandError`):** `PermissionDenied`, `UnknownHelpCommand`, `UnknownBlock`, `UnknownItem`, `InvalidCount`, `TargetNotFound`, `EntitySelectorsUnavailable`, `InvalidCoordinate`, `OutOfWorldBounds`, `ChunkUnloaded`, `FillVolumeExceeded`.
- **No panics:** Verified across all edge cases, multi-byte UTF-8 boundary slicing, and 10,000 deterministic pseudo-random UTF-8 strings.

## 7. Testing

Total test suite: **22 tests** (`21` integration tests in `crates/zc-commands/tests/commands_tests.rs` + `1` crate doc-test in `src/lib.rs`), all passing:
- `canonical_forms_parse_help_tp_time_seed_say` & `canonical_forms_parse_gamemode_give_setblock_fill` — canonical forms for all 9 commands with/without `/`.
- `malformed_variants_report_exact_byte_positions_and_suggestions` — exact byte spans, suggestions, out-of-scope commands (`summon`/`kill`/`execute`/`effect`), input length cap.
- `coordinates_resolve_absolute_relative_local_and_negative_floor` — absolute, relative, local at North/East yaw, negative floor (`-0.1 -> -1`, `-1.0001 -> -2`), rotation resolution, i32 overflow.
- `selectors_parse_all_bases_args_ranges_and_reject_bad_syntax` — all 5 bases, compound args, `..5` / `2..` / `2..5` / exact ranges, unknown arg suggestion, unterminated bracket, duplicate key, `limit=0`, inverted range.
- `execution_effects_for_help_tp_time_seed_and_say` & `execution_effects_for_gamemode_give_bounds_and_deferred_selectors` — `help`, `tp`, `time`, `seed`, `say`, `gamemode`, `give` count bounds (`0`, `6401`), unknown item, deferred `@a`.
- `setblock_replace_keep_destroy_and_unknown_block_error` — `replace`, `keep`, `destroy` (`BlockDestroyed`), unknown block refusal without silent air.
- `fill_hollow_outline_deterministic_order_cap_and_partial_skip_counts` — `outline`, `hollow`, ascending YZX edit order, partial unloaded + above-`MAX_Y` skip counts, over-cap refusal (`33,792 > 32,768`) with zero edits.
- `permission_levels_zero_through_four_enforce_access_before_execution` — levels `0..=4` checked before block lookup.
- `completion_generates_from_spec_table_for_commands_subcommands_modes_and_blocks` — command names, subcommands, gamemode, block prefix (bare and `zc:`), fill modes, targets.
- `fuzz_10k_deterministic_pseudo_random_utf8_strings_never_panic` — 10,000 deterministic pseudo-random UTF-8 strings across `parse` and `complete`.
- `documented_type_sizes_are_compact` — pins exact `size_of` values.
- `regression_f01_setblock_destroy_noop_does_not_emit_block_destroyed` — verifies no-op `setblock ... destroy` emits zero edits and zero `BlockDestroyed` effects.
- `regression_f02_rotation_wraps_yaw_and_clamps_pitch` — verifies yaw wrapping to `[-180°, 180°)` across 1,000 spins and pitch clamping to `[-90°, 90°]`.
- `regression_f03_command_block_caller_rejects_self_target_and_omitted_gamemode` — verifies command-block `CallerContext` (`self_target() -> None`) rejects `@s` and omitted-target `/gamemode` while executing named targets and world commands.
- `regression_f04_tp_rejects_out_of_i32_bounds_coordinates` — verifies `tp` rejects `1e300` and `-1e15` with `CoordError::OutOfBlockBounds`.
- `regression_f05_complete_handles_quoted_selectors_slash_space_and_help_slash` — verifies completion with quoted/spaced selectors, `/ ` rejection, and `/help /s`.
- `regression_f06_input_too_long_span_is_valid_utf8_char_boundary` — verifies `InputTooLong` on multi-byte UTF-8 straddling byte `4096` slices without panicking.
- `regression_f07_f08_f09_f10_f11_selector_and_parser_edge_cases` — verifies triple-dot and `-0.0` distance rejection, `NaN` `DistanceRange::contains`, unquoted structural chars in `name=`, exact `\x` escape span, numeric `time set` error kind, `/help /` rejection, and duplicate-key precedence.
- `regression_local_basis_orthonormal_right_handed_and_span_boundary_invariant` — verifies `LookAngles::basis` orthonormality and `+1` determinant across 40 oblique `(yaw, pitch)` pairs, plus char-boundary slicing across UTF-8 error cases.

### Benchmark (`crates/zc-commands/examples/bench_commands.rs`)

Measured in `--release` on sandbox VM (`Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, Linux `6.12.105+ x86_64`, `rustc 1.100.1`), against labelled `zc-registry`/`zc-world` test doubles:

| Operation | Ops | Total | Measured Latency |
|---|---:|---:|---:|
| `parse (mixed 9 cmds)` | `100,000` | `24.101 ms` | `241.01 ns/op` |
| `complete (block prefix)` | `100,000` | `33.451 ms` | `334.51 ns/op` |
| `fill 4,096 cells (16x16x16)` | `1,000` | `170.936 ms` | `170.94 us/op` |
| `fill 32,768 cells (max cap)` | `200` | `319.300 ms` | `1,596.50 us/op` |

## 8. Known Limits and Extension Points

- **Deferred commands:** `summon`, `kill`, `execute`, `effect`, `clear`, `scoreboard`, `gamerule` are not in v1; parser rejects them cleanly as `UnknownCommand`.
- **Entity selectors (`@p`, `@a`, `@e`, `@r`):** Parsed to full AST in v1; execution returns `CommandError::EntitySelectorsUnavailable` until `zc-entities` provides an entity query interface.
- **Item catalog:** `give` currently validates item keys against `zc-registry` (block states) until a dedicated item registry exists.
- **Consumer arithmetic note (`TimeAdd`):** `CommandEffect::TimeAdd { ticks }` may carry values up to `u64::MAX`. Consumers must use wrapping or saturating arithmetic (e.g. `day_ticks.wrapping_add(ticks) % TICKS_PER_DAY`) rather than unchecked `+`.
- **Command-block consumer contract (stage 2b — reviewed, not built here):**
  1. **Permission level:** Run command blocks at `PermissionLevel::GAMEMASTER` (`2`), never `ADMIN` (`3`) or `OWNER` (`4`).
  2. **Origin, look, and `@s`:** Supply block center `(x + 0.5, y + 0.5, z + 0.5)` as `caller_position()`, facing-derived `LookAngles` as `caller_look()`, `"@"` (or custom block name) as `caller_name()`, and override `CallerContext::self_target(&self) -> Option<TargetId>` to return `None` so `@s` and omitted-target `/gamemode` fail cleanly with `TargetNotFound`.
  3. **Output capture & conditional chains:** Store the last line of `CommandOutcome::messages` (or `CommandError::to_string()`). For conditional chain blocks and comparator output, note that `execute` returns `Ok` with `edits.is_empty()` on no-op `setblock` (`keep` or already-identical block) and on 0-placed `fill` (`fill_stats.placed == 0`); stage 2b must check `fill_stats.placed > 0` / `!edits.is_empty()` / `!effects.is_empty()` (or add an explicit `success_count` in a planned breaking bump) rather than treating every `Ok(_)` as a non-zero success count.
  4. **Chain caps & recursion:** `zc-commands::execute` is pure and non-recursive, so it cannot stack-overflow internally. When feeding `CommandOutcome::edits` into `zc-behavior::BehaviorEngine::neighbor_changed` and chaining command blocks, `zc-behavior`/`zc-game` must enforce a per-tick max chain length cap and cycle guard so chained command blocks cannot infinite-loop.

## 9. Versioning

- **Breaking changes:** Changing `MAX_INPUT_LEN`, `MAX_FILL_VOLUME`, `MIN_GIVE_COUNT`, `MAX_GIVE_COUNT`, permission levels in `COMMAND_SPECS`, `LookAngles` radian convention, `fill` ascending YZX edit order, required `CallerContext` trait methods, or public enum/struct fields.
- **On-disk/wire formats:** None defined by `zc-commands`.
