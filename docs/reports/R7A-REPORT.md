# R7a Stage Report: `zc-commands` (Neon)

Date: 2026-12-24  
Scope: New crate `crates/zc-commands` built strictly from `docs/guides/{zc-registry,zc-world,zc-sim,zc-behavior}.md` and `docs/ARCHITECTURE.md` (verified against labelled discardable test doubles; test doubles excluded from deliverable zip).

## 1. Grammar as Implemented (v1)

- Optional leading `/`, leading/trailing whitespace ignored, hard cap `MAX_INPUT_LEN = 4096` UTF-8 bytes, zero panics on any UTF-8.
- Nine commands in `COMMAND_SPECS`:
  - `help [command]`
  - `tp <target> <x> <y> <z> [yaw pitch]`
  - `time set <day|noon|night|midnight|ticks>` | `time add <ticks>` | `time query [daytime|gametime|day]`
  - `seed`
  - `gamemode <survival|creative|adventure|spectator> [target]`
  - `give <target> <item> [count]` (count bounds `1..=6400` enforced at execution)
  - `setblock <x> <y> <z> <block> [replace|keep|destroy]`
  - `fill <x1> <y1> <z1> <x2> <y2> <z2> <block> [replace|keep|hollow|outline]` (cap `32,768` cells, deterministic ascending YZX order)
  - `say <message...>`
- Coordinates: absolute (`1.5`), relative (`~`, `~-2.5`), local (`^`, `^1.0`). Mixing `^` with absolute/`~` in a `Coords3` is a parse error; `^` on `tp` rotation angles is a parse error. Pure resolution matches `zc-sim` Y-up right-handed radians and floors negatives (`-0.1 -> -1`, `-1.5 -> -2`).
- Target selectors: `@p`, `@a`, `@e`, `@s`, `@r`, plain player names (`[A-Za-z0-9_]{1..=32}`), and bracket arguments `type=`, `distance=` (`5`, `..5`, `2..`, `2..5`), `limit=` (`>= 1`), `sort=` (`nearest|furthest|random|arbitrary`), `name=` (unquoted or double-quoted with `\"` and `\\`, optional `!` negation on `type=` and `name=`). Unknown or duplicate keys, unterminated brackets/quotes, and trailing garbage return exact byte-span `ParseError`s with deterministic Levenshtein suggestions where applicable.
- Block/item identifiers: `zc:<name>` or bare `<name>` (defaults to `zc:`), charset validated to `[a-z0-9_.-]` / `[a-z0-9_./-]`. Resolved via `Registry::id_by_key` at execution; unknown names return `CommandError::UnknownBlock` / `CommandError::UnknownItem` (never silent air).
- Single source of truth: `COMMAND_SPECS` drives `help`, `complete`, permission lookup, and unknown-command suggestions.

## 2. Permission Table (`0..=4`)

| Level | Constant | Commands |
|---:|---|---|
| `0` | `PermissionLevel::ALL` | `help` |
| `1` | `PermissionLevel::MODERATOR` | `say` |
| `2` | `PermissionLevel::GAMEMASTER` | `seed`, `tp`, `time`, `gamemode`, `give`, `setblock`, `fill` |
| `3` | `PermissionLevel::ADMIN` | *(reserved for future admin commands)* |
| `4` | `PermissionLevel::OWNER` | *(reserved for future operator commands)* |

Permissions are checked first in `execute`, before target resolution, registry lookup, or world access.

## 3. Exact Verification Results (Sandbox VM Only)

Environment: `Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, `Linux 6.12.105+ x86_64`, `rustc 1.100.1`, `cargo 1.100.1`, `rustfmt 1.11.0-stable`, `clippy 0.1.100`. Verified against labelled discardable `zc-registry` and `zc-world` test doubles.

- `cargo fmt -p zc-commands -- --check` — **PASS** (exit 0, 0 formatting diffs).
- `cargo clippy -p zc-commands --all-targets --no-deps -- -D warnings -W clippy::pedantic` — **PASS** (exit 0, 0 warnings, 0 errors).
- `cargo test -p zc-commands` — **PASS** (**14 passed, 0 failed**: 0 lib unit tests + 13 integration tests in `tests/commands_tests.rs` including 10,000-input deterministic UTF-8 fuzz test + 1 crate doc-test in `src/lib.rs`).
- `cargo run --release -p zc-commands --example bench_commands` — **PASS**:
  - `parse (mixed 9 cmds)`: `100,000 ops` | `24.047 ms` | `240.47 ns/op`
  - `complete (block prefix)`: `100,000 ops` | `32.303 ms` | `323.03 ns/op`
  - `fill 4,096 cells (16x16x16)`: `1,000 ops` | `284.940 ms` | `284.94 us/op`
  - `fill 32,768 cells (max cap)`: `200 ops` | `472.287 ms` | `2,361.44 us/op`

## 4. Deferred Items

- Out-of-scope v1 commands (`summon`, `kill`, `execute`, `effect`, `scoreboard`, `gamerule`) — rejected as `UnknownCommand` with suggestion machinery intact.
- Entity selector resolution (`@p`, `@a`, `@e`, `@r`) — parsed to full AST; execution returns `CommandError::EntitySelectorsUnavailable` until `zc-entities` exists.
- Dedicated non-block item registry — `give` validates against `zc-registry` block states in v1.
- Command blocks (impulse/chain/repeat, conditional mode, comparator signal, chain recursion cap) — stage 2b after R7a roast.
- Chat UI, command history, and relight/behavior wiring — owned by `zc-game` composition root.
- Integration verification against the real workspace `zc-registry` and `zc-world` crates (not included in this package; verified against labelled guide-built doubles here).

## 5. Deliverable Archive

- Archive filename: `zacraftntion-r7a-commands.zip`
- Contents: `crates/zc-commands/`, `docs/guides/zc-commands.md`, `docs/design/R7A-COMMANDS-DESIGN.md`, `R7A-REPORT.md`.
- Excluded: `target/`, temporary workspace `Cargo.toml`, and discardable `zc-registry`/`zc-world` test doubles.
- Note: The final byte size and SHA-256 of `zacraftntion-r7a-commands.zip` are computed after archive creation and reported in the delivery message (a zip archive cannot embed its own SHA-256).
