# Design Note: `zc-commands` (R7a — Parser, Selectors, Dispatcher Core)

Status: Design argument prior to implementation (R7a, stage 2 start).  
Scope: Pure command parser, coordinate resolver, target selector AST, permission-checked dispatcher, execution core, and unified spec-table help/completion. No chat UI, no command block, no entities.

## 1. Architectural Position and Dependency Boundary

`zc-commands` is a pure core crate that depends only on `zc-registry` and `zc-world` (zero external crates, `std` only, `#![forbid(unsafe_code)]`, Rust edition 2021, `wasm32`-ready).

- **Clients sit above `zc-commands`:** chat UI, CLI/script runner, and future command blocks (`zc-behavior`/`zc-game`) all call `parse`, `complete`, and `execute`. None of those clients are pulled into `zc-commands`.
- **No dependency on `zc-sim`, `zc-lighting`, `zc-behavior`, or `zc-entities`:**
  - `execute` borrows `&mut World` and `&Registry` directly for `setblock` and `fill`, returning a deterministic `Vec<WorldEdit>` (`{ pos, old_state, new_state }`, 16 bytes, identical in shape to `zc_sim::BlockEdit` and `zc_behavior::BehaviorEdit`). The composition root feeds those edits to `BehaviorEngine::neighbor_changed` and `zc-lighting` relighting.
  - Non-block mutations (teleport, time set/add, gamemode change, give item, broadcast) are returned as structured `CommandEffect` values rather than mutating `Sim` or entity tables directly. This keeps `zc-commands` decoupled from `zc-sim` and `zc-entities`, makes execution trivially testable against small doubles, and makes command execution deterministic and replay-friendly.

## 2. Single Source of Truth: `COMMAND_SPECS`

Help text, tab-completion, and unknown-command suggestions are all driven from one static table `COMMAND_SPECS: &[CommandSpec]`.

- **Why:** Hand-maintained help strings and completion tables drift from the parser. By encoding each command's `name`, `permission`, `summary`, `usage`, and ordered `ArgSpec` slice in `COMMAND_SPECS`:
  1. `help` and `help <command>` format directly from `COMMAND_SPECS`.
  2. `complete(input, &CompletionContext)` walks the active command's `ArgSpec` slice to suggest command names, subcommands (`set`/`add`/`query`), enum values (`survival`/`creative`/`adventure`/`spectator`, `replace`/`keep`/`destroy`/`hollow`/`outline`), selector prefixes (`@p`/`@a`/`@e`/`@s`/`@r`), player names, and block/item names from caller-provided lists.
  3. Unknown-command diagnostics compute deterministic Levenshtein edit distance against `COMMAND_SPECS` names (tie-broken by table order) so typos like `/setblok` suggest `setblock` and out-of-scope commands (`summon`, `kill`, `execute`) are cleanly rejected as unknown with the same suggestion machinery.

## 3. Pure Lexer/Parser and Byte-Position Diagnostics

- **Bounded input:** `MAX_INPUT_LEN = 4096` bytes. Checked before scanning so hostile or corrupted inputs cannot cause unbounded allocation or quadratic work.
- **Byte-indexed cursor (`Cursor<'a>`):** Tracks exact UTF-8 byte offsets into the original `&str`. Never panics on any valid UTF-8 (including multi-byte characters, control characters, empty strings, or trailing whitespace).
- **Structured `ParseError`:** Carries `kind: ParseErrorKind`, `span: Span { start, end }` (byte offsets into the original input), `message: String` (human English), and `suggestion: Option<String>`.
- **Optional leading `/`:** Both `tp @s 0 64 0` and `/tp @s 0 64 0` are accepted; byte spans always refer to offsets in the original input string.
- **No silent coercions:** Unknown selector keys, duplicate selector keys, unterminated `[...]`, mixed `^` local with absolute/`~` coordinates, non-finite floats (`NaN`/`inf`), invalid `NamespacedId` characters, and trailing tokens after a complete command all produce typed `ParseError`s at the exact offending byte span.

## 4. Coordinates and Pure Resolution

- **`Coordinate` enum:** `Absolute(f64)`, `Relative(f64)`, `Local(f64)`.
- **No mixing local and world axes:** A `Coords3` must be either all `Local` (`^dx ^dy ^dz`) or any combination of `Absolute` and `Relative`. Mixing `^` with absolute/`~` in the same 3-tuple is rejected at parse time because local axes are rotated relative to the look basis while absolute/relative axes are world-aligned.
- **Look basis convention (matching `zc-sim`):** Y-up, right-handed, `yaw` and `pitch` in radians (`yaw = 0` faces `-Z` North, `+yaw` turns right toward `+X` East, `+pitch` looks up toward `+Y`):
  - `forward = (sin(yaw) * cos(pitch), sin(pitch), -cos(yaw) * cos(pitch))`
  - `right   = (cos(yaw), 0.0, sin(yaw))`
  - `left    = (-cos(yaw), 0.0, -sin(yaw))`
  - `up      = right × forward = (-sin(yaw) * sin(pitch), cos(pitch), cos(yaw) * sin(pitch))`
  - Local resolution: `origin + left * dx + up * dy + forward * dz`.
- **Negative block flooring:** `resolve_block_pos` applies `f64::floor()` on each axis and checks finiteness and `i32` bounds (`i32::MIN..=i32::MAX`) before converting to `BlockPos`, ensuring `-0.1 -> -1` and `-1.5 -> -2` rather than truncating toward zero.
- **Rotation in `/tp`:** Command-line `[yaw pitch]` accept `Absolute` or `Relative` degrees (rejecting `Local` `^`), resolved against the caller's current look angles (converted between degrees and radians cleanly via `LookAngles::from_degrees` / `to_degrees`) and returned in radians in `CommandEffect::Teleport` to match `zc-sim::PlayerState`.

## 5. Target Selectors and Caller Context

- **Full AST in v1:** `@p`, `@a`, `@e`, `@s`, `@r`, plain player names (`[A-Za-z0-9_]{1..=32}`), and bracket arguments `[type=..., distance=..., limit=..., sort=..., name=...]`.
  - `distance` parses exact (`5`), upper-bounded (`..5`), lower-bounded (`2..`), and closed (`2..5`) non-negative finite ranges with `min <= max`.
  - `limit` requires a positive `u32` (`>= 1`).
  - `sort` accepts `nearest`, `furthest`, `random`, `arbitrary`.
  - `type` accepts an optional `!` negation plus a validated `NamespacedId` (defaulting to `zc:`).
  - `name` accepts an optional `!` negation plus an unquoted or double-quoted string.
- **v1 Resolution Boundary (`CallerContext` trait):** Because `zc-entities` does not exist yet, `execute` resolves:
  - `@s` to the caller's `TargetId` (evaluating `name=` if present; `distance=` against self at `0.0`; `limit >= 1` trivially satisfied).
  - Plain player names via `ctx.resolve_player(name)`.
  - `@p`, `@a`, `@e`, `@r` return `Err(CommandError::EntitySelectorsUnavailable { base })` — cleanly signalling that entity-world resolution is deferred to `zc-entities`.

## 6. Permissions (Levels `0..=4`)

`PermissionLevel` is a validated `u8` newtype (`0..=4`) with constants `ALL (0)`, `MODERATOR (1)`, `GAMEMASTER (2)`, `ADMIN (3)`, `OWNER (4)`.

- Permission checking runs **first** in `execute`, before target resolution, block lookup, or world access. A caller without permission cannot probe whether a block name or player exists.
- Level mapping:
  - `0`: `help` (read-only discovery).
  - `1`: `say` (system-formatted broadcast, above plain player chat).
  - `2`: `seed`, `tp`, `time`, `gamemode`, `give`, `setblock`, `fill` (world/gameplay commands — matches the standard level `2` at which future command blocks execute).
  - `3..=4`: reserved for future server-administration commands (`op`, `kick`, `stop`, `save`).

## 7. World-Mutating Commands (`setblock` & `fill`)

- **Block validation:** Namespaced IDs (`stone` -> `zc:stone`) are resolved via `Registry::id_by_key`. Unknown keys return `Err(CommandError::UnknownBlock { name })`; `zc-commands` never silently substitutes `BlockStateId::AIR`.
- **Fill cap (`MAX_FILL_VOLUME = 32_768`):** Computed in `u128` (`(dx + 1) * (dy + 1) * (dz + 1)`) before touching the world. Volumes exceeding `32_768` fail atomically with `Err(CommandError::FillVolumeExceeded)` and zero edits.
- **Deterministic order:** `fill` iterates strictly in ascending `(y, z, x)` order (matching `zc-world` YZX layout and `zc-behavior` explosion order).
- **Honest partial-fill accounting:** Every cell in the bounding box is accounted for:
  - `placed`: cells actually mutated (`old_state != new_state`, recorded in `edits`).
  - `unchanged`: cells in bounds and loaded that already held the target state (no edit emitted).
  - `skipped_out_of_bounds`: cells outside `MIN_Y..=MAX_Y`.
  - `skipped_unloaded`: cells in bounds whose chunk is not loaded (`!world.contains_chunk(...)`).
  - `skipped_mode`: cells intentionally untouched by `keep` (non-air) or `outline` (interior).
  - Total `skipped = skipped_out_of_bounds + skipped_unloaded + skipped_mode`.
- **`give` count bounds:** `MIN_GIVE_COUNT = 1`, `MAX_GIVE_COUNT = 6_400` (100 stacks of 64), enforced at execution time via `CommandError::InvalidCount`.

## 8. Readiness for Command Blocks (Stage 2b)

Command blocks will plug into `zc-commands` without changing its core API:
1. Implement `CallerContext` for a `CommandBlockContext` carrying the command block's center `Pos3`, facing-derived `LookAngles`, `PermissionLevel::GAMEMASTER` (`2`), and world seed/time.
2. Parse stored command text once (or on edit) into `Command` and execute on rising-edge / chain / repeat triggers.
3. Read `CommandOutcome` (`edits.len()` / `messages` / `Result::is_ok()`) as the success count for conditional chain blocks and comparator signal output.
4. Forward `outcome.edits` to `BehaviorEngine::neighbor_changed` and `zc-lighting`, and apply `outcome.effects` in `zc-game`.
