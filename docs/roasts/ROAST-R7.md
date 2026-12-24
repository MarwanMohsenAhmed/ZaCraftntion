# R7 Hostile Review Report (`ROAST-R7.md`) — `crates/zc-commands`

Reviewer: **Neon** (hostile audit before command blocks are built on `zc-commands`)
Target: `crates/zc-commands` (`src/*.rs`, `tests/commands_tests.rs`, `examples/bench_commands.rs`), `docs/guides/zc-commands.md`, with read-only inspection of `crates/zc-render/examples/viewer.rs` and dependency guides (`zc-registry.md`, `zc-world.md`, `zc-sim.md`, `ARCHITECTURE.md`).
Policy compliance: Rust edition `2021` (no `let`-chains), `#![forbid(unsafe_code)]`, zero external dependencies beyond `zc-registry` and `zc-world`, English only, command block reviewed (not built).

---

## Grammar & Permission Table Verdict

- **Grammar:** **Unchanged.** All parser fixes tighten bug edges (`0...5` triple-dot ranges, `-0.0` distances, unquoted structural chars `!`, `"`, `[`, `=` in `name=`, bare `/help /`) without altering any valid v1 command syntax.
- **Permission table (`0..=4`):** **Unchanged.** `execute()` enforces `ctx.permission_level().satisfies(command.required_permission())` before any target, block, or coordinate work, and `Command::required_permission()` fails closed to `PermissionLevel::OWNER` if a lookup ever misses. No permission bypass path was found inside `zc-commands`.

---

## Findings by Severity

### Critical (0)

No memory-safety, panic-in-production-hotpath, or permission-bypass vulnerabilities were found.

### Major (7 — all fixed)

1. **`F-01` [MAJOR] `setblock ... destroy` emitted `CommandEffect::BlockDestroyed` on no-op replacement (`old_state == new_state`)**
   - **Where:** `crates/zc-commands/src/exec.rs` (`exec_setblock`)
   - **Problem:** Running `/setblock 3 64 3 stone destroy` when `(3, 64, 3)` was already `zc:stone` returned `edits: []` and `"Block at (3, 64, 3) is already zc:stone"`, yet still pushed `CommandEffect::BlockDestroyed`. Under a repeating command block, this would become an infinite item-drop duplication exploit once `zc-entities` spawns drops on `BlockDestroyed`.
   - **Fix:** Check `if old_state == new_state` and return early with empty `effects` and `edits` *before* emitting `BlockDestroyed`.
   - **Regression test:** `regression_f01_setblock_destroy_noop_does_not_emit_block_destroyed`.

2. **`F-02` [MAJOR] `resolve_rotation` did not wrap yaw or clamp pitch**
   - **Where:** `crates/zc-commands/src/coord.rs` (`resolve_rotation`)
   - **Problem:** Repeated relative teleports (`/tp @s ~ ~ ~ ~90 ~`) grew `yaw` unboundedly until trigonometric precision degraded or overflowed `f64`, and `/tp @s 0 64 0 0 180` produced inverted upside-down pitch (`> ±90°`), which `viewer.rs:566` copies directly into `self.look_pitch`.
   - **Fix:** Wrap resolved yaw degrees into `[-180.0, 180.0)` (`[-π, π)`) and clamp resolved pitch degrees to `[-90.0, 90.0]` (`[-π/2, π/2]`). Local look basis `(left, up, forward)` was audited and verified orthonormal and right-handed (`det = +1`) matching `zc-sim`'s Y-up convention (`yaw = 0 -> -Z`, `+yaw -> +X`, `+pitch -> +Y`).
   - **Regression tests:** `regression_f02_rotation_wraps_yaw_and_clamps_pitch`, `regression_local_basis_orthonormal_right_handed_and_span_boundary_invariant`.

3. **`F-03` [MAJOR] `CallerContext` assumed every caller is a `zc:player` entity — command blocks could teleport, give items to, or change gamemode of `"@"`**
   - **Where:** `crates/zc-commands/src/exec.rs` (`CallerContext`, `exec_gamemode`, `resolve_target_v1`)
   - **Problem:** A command block calling `/tp @s 0 64 0`, `/tp @s[type=zc:player] 0 64 0`, `/give @s stone`, or `/gamemode creative` (omitted target) succeeded and emitted effects targeting `TargetId("@")`.
   - **Fix:** Added a backward-compatible defaulted method `CallerContext::self_target(&self) -> Option<TargetId>` (defaulting to `Some(TargetId::new(self.caller_name()))` for player callers). Command blocks override it to return `None`, causing `@s` and omitted-target `/gamemode` to fail cleanly with `CommandError::TargetNotFound { name: "@s" }`.
   - **Regression test:** `regression_f03_command_block_caller_rejects_self_target_and_omitted_gamemode`.

4. **`F-04` [MAJOR] `tp` accepted extreme finite coordinates (e.g., `1e300`) outside `i32` block bounds**
   - **Where:** `crates/zc-commands/src/exec.rs` (`exec_tp`)
   - **Problem:** `/tp @s 1e300 64 0` succeeded because `1e300` is finite, emitting a `Pos3` that overflows `BlockPos` / chunk math in `zc-world`/`zc-physics`.
   - **Fix:** Validate `floor_to_i32` on `pos.x`, `pos.y`, and `pos.z` in `exec_tp`, rejecting out-of-range targets with `CommandError::InvalidCoordinate(CoordError::OutOfBlockBounds)`. Unloaded chunks and void/sky Y remain intentionally allowed for streaming/flight and are documented as `zc-game` policy.
   - **Regression test:** `regression_f04_tp_rejects_out_of_i32_bounds_coordinates`.

5. **`F-05` [MAJOR] `complete_with_context` broke on quoted/spaced selector args, accepted whitespace after `/`, and missed `/help /<prefix>`**
   - **Where:** `crates/zc-commands/src/complete.rs`
   - **Problem:** `body.split_whitespace()` split `@e[name="Big Boss"]` into two tokens, shifting `arg_index` so `complete("/give @e[name=\"Big Boss\"] s", blocks)` returned `[]`. Also `complete("/ setblock", blocks)` offered `["/setblock"]` despite `parse("/ setblock")` rejecting whitespace after `/`, and `complete("/help /s", blocks)` returned `[]`.
   - **Fix:** Replaced `split_whitespace()` with a bracket/quote-aware tokenizer (`tokenize_for_completion`), rejected whitespace immediately following `/`, and stripped optional leading `/` when completing `ArgKind::CommandName`.
   - **Regression test:** `regression_f05_complete_handles_quoted_selectors_slash_space_and_help_slash`.

6. **`F-06` [MAJOR] `InputTooLong` error span could split a multi-byte UTF-8 character**
   - **Where:** `crates/zc-commands/src/parser.rs` (`parse`)
   - **Problem:** When a multi-byte UTF-8 scalar straddled byte `MAX_INPUT_LEN` (`4096`), `Span::new(MAX_INPUT_LEN, input.len())` returned a non-char-boundary `start`. Any caller slicing `&input[err.span.start..err.span.end]` panicked.
   - **Fix:** Snap `start` backward to a valid UTF-8 char boundary via `floor_char_boundary(input, MAX_INPUT_LEN)`.
   - **Regression tests:** `regression_f06_input_too_long_span_is_valid_utf8_char_boundary`, `regression_local_basis_orthonormal_right_handed_and_span_boundary_invariant`.

7. **`F-07` [MAJOR] Selector `distance=` accepted triple dots (`0...5` -> `0.0..=0.5`, `...5` -> `..=0.5`) and `-0.0`**
   - **Where:** `crates/zc-commands/src/parser.rs` (`parse_distance_range`, `parse_non_negative_distance`)
   - **Problem:** `raw.find("..")` split `"0...5"` into `"0"` and `".5"`, which `f64::from_str` parsed as `0.5`. Also `-0.0 < 0.0` is `false`, allowing negative-zero distances.
   - **Fix:** Reject `hi_str.starts_with('.')` in `parse_distance_range` and reject leading `'-'` in `parse_non_negative_distance`.
   - **Regression test:** `regression_f07_f08_f09_f10_f11_selector_and_parser_edge_cases`.

### Minor (5 — all fixed)

8. **`F-08` [MINOR] `DistanceRange::contains` returned `true` when `min` or `max` was `NaN`**
   - **Where:** `crates/zc-commands/src/selector.rs` (`DistanceRange::contains`)
   - **Fix:** Guard `if !lo.is_finite() || distance < lo` and `if !hi.is_finite() || distance > hi`.

9. **`F-09` [MINOR] Unquoted `name=` accepted structural selector chars (`!!Neon`, `foo"bar`, `foo[bar`, `foo=bar`) and bad-escape span pointed past the escape**
   - **Where:** `crates/zc-commands/src/parser.rs` (`read_selector_name_value`)
   - **Fix:** Track `escape_start` to report `Span::new(escape_start, cur.pos)` covering `\x` (including multi-byte UTF-8), and reject unquoted `name=` containing `!`, `"`, `[`, or `=`.

10. **`F-10` [MINOR] `time set` numeric errors returned `InvalidKeyword`, and `/help /` parsed as `Some("")`**
    - **Where:** `crates/zc-commands/src/parser.rs` (`parse_time`, `parse_help`)
    - **Fix:** Return `InvalidNumber` when a failed `time set` value starts with an ASCII digit/`-`/`+`, and reject bare `/` in `parse_help` with `InvalidKeyword`.

11. **`F-11` [MINOR] Duplicate selector key with invalid value masked `DuplicateSelectorArg`; `setblock`/`fill` mapped all `WorldError`s to unloaded**
    - **Where:** `crates/zc-commands/src/parser.rs` (`parse_selector_brackets`), `crates/zc-commands/src/exec.rs` (`exec_setblock`, `exec_fill`)
    - **Fix:** Check `seen_keys` before parsing the argument value; match `WorldError::OutOfHeightBounds` and `WorldError::UnknownBlockState` explicitly instead of mapping every error to `ChunkUnloaded`/`skipped_unloaded`. Also added length-difference pruning in `spec::closest_match`.

12. **`F-12` [MINOR] Corrupted 6x-repeated doc comments in `types.rs`, `selector.rs`, `exec.rs`, and API/guide drift**
    - **Where:** `src/types.rs`, `src/selector.rs`, `src/exec.rs`, `src/parser.rs`, `src/spec.rs`, `docs/guides/zc-commands.md`
    - **Fix:** Cleaned all duplicated doc comments, fixed `parser.rs` doc ("Unicode whitespace" instead of "ASCII whitespace"), updated `time` usage string in `spec.rs`, and updated `docs/guides/zc-commands.md`.

---

## Command-Block Consumer Surface Review (Reviewed, Not Built)

| Surface | Guarantee in `zc-commands` | Requirement on `zc-behavior` / `zc-game` (stage 2b) |
|---|---|---|
| **Permission level** | `execute()` enforces `PermissionLevel` before any lookup or mutation; fails closed to `OWNER`. | Command blocks must return `PermissionLevel::GAMEMASTER` (`2`), never `3` or `4`. |
| **Origin / Look / `@s`** | Local basis `(left, up, forward)` verified orthonormal & right-handed matching `zc-sim`; `CallerContext::self_target()` now returns `Option<TargetId>`. | Supply block center `(x+0.5, y+0.5, z+0.5)`, facing-derived `LookAngles`, and override `self_target()` to `None` so `@s` and omitted-target `/gamemode` fail cleanly. |
| **Output capture** | Pure: all output returned in `CommandOutcome::messages` or `CommandError` (no stdout/stderr). | Store last message line. For conditional chains & comparators, do **not** treat every `Ok(_)` as `success_count > 0` because no-op `setblock` (`keep` / identical block) and 0-placed `fill` return `Ok` with `edits.is_empty()`. |
| **Chain caps** | `execute()` is pure and non-recursive; `fill` caps volume at `32,768` before any write. | Enforce a per-tick `MAX_COMMAND_CHAIN_LENGTH` cap and cycle guard when chaining command blocks or feeding `edits` into `BehaviorEngine::neighbor_changed`. |

---

## Deferred Items & Read-Only Consumer Notes

- **`D-01` (`crates/zc-render/examples/viewer.rs`, read-only — not modified):**
  1. `viewer.rs:785-789` calls `complete(&format!("/{buffer}"), &keys)` and writes `options[0]` (which starts with `/`) directly into `buffer`, so pressing Enter runs `format!("/{text}")` -> `"//setblock"`.
  2. `viewer.rs:575` computes `(self.day_ticks + ticks) % 24_000` without wrapping addition, which panics in debug builds on `/time add 18446744073709551615`.
- **`D-02` (Explicit `success_count` on `CommandOutcome`):** Adding a `pub` field to `CommandOutcome` is a breaking change per `docs/guides/zc-commands.md` Section 9; deferred to stage 2b (or consumers inspect `fill_stats.placed` / `edits.len()` / `effects.len()`).
- **`D-03` (Entity selectors `@p`/`@a`/`@e`/`@r` & command block implementation):** Intentionally deferred to `zc-entities` and stage 2b (`zc-behavior`/`zc-game`).

---

## Exact Verification Results (Sandbox VM)

Machine context: `Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, Linux `6.12.105+ x86_64`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1`, against labelled `zc-registry`/`zc-world` test doubles matching their guides. No GPU, FPS, or owner-hardware claims.

- `cargo fmt --check -p zc-commands`: **PASS** (exit code `0`, 0 diffs)
- `cargo clippy -p zc-commands --all-targets -- -D warnings -W clippy::pedantic`: **PASS** (exit code `0`, 0 warnings, 0 errors)
- `cargo test -p zc-commands`: **PASS** (exit code `0`, **22 passed / 0 failed**: `0` unit + `21` integration in `tests/commands_tests.rs` + `1` doc-test in `src/lib.rs`)
- `cargo run --release -p zc-commands --example bench_commands`:
  - `parse (mixed 9 cmds)`: `100,000 ops` | `24.101 ms` | `241.01 ns/op` (`ok=100000`)
  - `complete (block prefix)`: `100,000 ops` | `33.451 ms` | `334.51 ns/op` (`hits=200000`)
  - `fill 4,096 cells (16x16x16)`: `1,000 ops` | `170.936 ms` | `170.94 us/op` (`edits=4096000`)
  - `fill 32,768 cells (max cap)`: `200 ops` | `319.300 ms` | `1,596.50 us/op` (`edits=6553600`)
