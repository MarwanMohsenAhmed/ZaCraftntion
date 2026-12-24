# R7a Brief: `zc-commands` parser, selectors, dispatcher core

You are Neon. Build a NEW crate `crates/zc-commands` from the guides in
the package (registry/world/sim/behavior guides + architecture). This is
stage 2 start: commands first, command block after its roast. Argue the
design in a note, then implement. No chat UI, no command block, no
entities yet.

## Scope (pinned v1)

- Pure parser: `parse(input: &str) -> Result<Command, ParseError>` with
  byte-position errors, human English messages, and a suggestion where
  sensible (unknown command -> closest known name). Optional leading `/`.
  Bounded input length (document cap), no panics on any UTF-8.
- Commands: `help [command]`, `tp <target> <x> <y> <z> [yaw pitch]`,
  `time set|add|query <day|night|noon|midnight|ticks>`, `seed`,
  `gamemode <survival|creative|adventure|spectator> [target]`,
  `give <target> <item> [count]`, `setblock <x> <y> <z> <block>
  [replace|keep|destroy]`, `fill <x1> <y1> <z1> <x2> <y2> <z2> <block>
  [replace|keep|hollow|outline]`, `say <message...>`.
  `summon`/`kill`/`execute`/effects are NOT in v1; parser rejects them
  as unknown with suggestion machinery intact.
- Coordinates: absolute, `~` relative with optional offset (`~-2.5`),
  `^` local (left/up/forward) parsed into a typed `Coordinate` enum;
  resolution against an origin + look basis is a pure function you
  provide and test. Block positions floor correctly for negatives.
- Target selectors parsed to AST: `@p @a @e @s @r`, plain player names,
  and bracket args `type=`, `distance=` (ranges `..5`, `2..`, `2..5`),
  `limit=`, `sort=nearest|furthest|random|arbitrary`, `name=`.
  Unknown selector arg = parse error with position. Resolution against
  entities is later; v1 resolves only `@s`/names through a caller
  context trait you define (labelled double in tests).
- Block/item names: `zc:stone` or bare `stone` (defaults to `zc:`),
  validated charset; resolution to BlockStateId through the registry
  guide API at execution time, unknown name = typed execution error
  listing that it is unknown (no silent air).
- Permissions: each command has a required level (0..=4 table in guide);
  dispatcher checks caller level before execution, typed refusal.
- Execution core: `execute(command, ctx, world, registry) ->
  Result<CommandOutcome, CommandError>` where ctx carries caller
  identity/position/look/permission and outcome carries human message
  lines plus structured effects the composition root applies (teleport,
  time set/add, gamemode change, give item, world edits list for
  setblock/fill so the caller can feed behavior neighbor_changed and
  relight). Fill volume cap 32768 cells, checked before any edit;
  setblock/fill respect loaded chunks and Y bounds, partial fills
  report placed/skipped counts honestly. Deterministic edit order.
- `help` output and tab-completion suggestions (`complete(input) ->
  Vec<String>`) generated from one command spec table, not hand-duplicated.
- Deps: zc-registry + zc-world only. Zero external deps, edition 2021,
  forbid unsafe, English. Guide `docs/guides/zc-commands.md` in the
  mandatory format (docs/guides/README.md), including the permission
  table, grammar, error catalogue, and what command block will need.

## Tests required (minimum)

- Every command parses its canonical form; malformed variants error at
  the right position (missing arg, bad number, bad selector arg,
  unterminated bracket, trailing garbage).
- Coordinates: absolute/relative/local resolution incl. negative floor.
- Selectors: each base, ranges, limit/sort/type/name, unknown arg error.
- Execution vs doubles: tp effect, time set/add/query, gamemode,
  give count bounds, setblock replace/keep, fill hollow/outline counts,
  fill over cap refused with zero edits, unloaded chunk skip counts,
  unknown block error, permission refusal per level.
- Completion: command names, subcommands, gamemode values, block names
  prefix from a provided list.
- Fuzz-ish: 10k deterministic pseudo-random byte strings never panic.

## Deliverable

ONE zip `zacraftntion-r7a-commands.zip`: `crates/zc-commands`,
`docs/guides/zc-commands.md`, design note, `R7A-REPORT.md` (grammar as
implemented, permission table, exact fmt/clippy/test/bench, deferred,
zip size + SHA-256). Delete target/, publish nothing. Bench parse +
fill execution. Sandbox numbers only.
