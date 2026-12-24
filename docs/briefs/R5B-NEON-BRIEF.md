# ZaCraftntion Rust — R5b Brief: `zc-sim` (fixed-tick player simulation)

You are Neon, implementing one library of a clean Rust voxel engine for
Marwan (computer engineer). Read this brief plus the attached guides before
writing code. R5 is the first playable slice: R5a `zc-physics` is finished
and documented; **this chat is R5b `zc-sim` only**. Afterwards Muse
integrates a playable viewer (mouse look, WASD, break/place, hotbar,
crosshair) and the owner tests movement feel on his Ryzen 5 3400G + Vega
iGPU + 16 GB RAM. A paired physics+sim roast follows the owner test,
before behavior (fluids/redstone) work.

## How this project works

Built **library by library**. You receive **only guides** (registry, world,
physics), `docs/ARCHITECTURE.md`, the guides README, and this brief — not
source. Your sandbox contains labelled **test doubles** for `zc-registry`,
`zc-world`, and `zc-physics` implementing only the documented API subset
you use, same names/types/signatures/constants/values as the guides —
especially physics movement constants, `move_and_collide`, raycast,
medium queries, and `integrate_vertical_step`. Doubles are scaffolding,
discarded on integration, and contain no simulation logic beyond the
documented physics behaviour your tests rely on. Use only documented API;
gaps go in the report, never invented silently.

Zero external dependencies. Core crate: no GPU/window/OS dependency,
wasm-portable, `#![forbid(unsafe_code)]`. English code/comments/docs, no
Arabic in code. Do not publish or push. No rendering, HUD, inventory UI,
entities, mobs, health/hunger, items/drops, crafting, fluids flow,
redstone, commands, CLI scripting, saving, or networking in this stage.

## Step 1 — Design note (short, before code)

Write `docs/SIM-DESIGN-R5B.md` (1–2 pages) arguing: ownership split
(sim vs world vs viewer), tick order inside one 20 TPS tick, input model,
movement integration order (accel/friction/gravity/collide) and why the
jump arc matches the physics guide's pinned apex, coyote-time/jump-buffer
values, fly/swim models, break/place rules and repeat cooldown, scheduled
and random update queue design for the future behavior stage, determinism
guarantees and their limits (f64, RNG), and render interpolation support.
Argue any disagreement with this brief concretely, then implement; do not
stop after Step 1.

## Locked decisions (argue only with evidence)

- **Fixed 20 TPS.** `TICK_DT = 0.05`. Provide a frame-time accumulator
  helper: given variable frame `dt`, how many whole ticks to run, capped
  (expected max 5) with backlog dropped past the cap so a hitch cannot
  spiral; expose interpolation alpha and previous/current player feet
  positions so the viewer can render smoothly between ticks.
- **Ownership:** the viewer owns `World` (rendering snapshots) and
  `Registry`; `Sim` owns player state, tick counter, RNG, and update
  queues, and borrows `&mut World` + `&Registry` per tick. Sim never
  relights or remeshes: it reports block edits, and the composition root
  calls lighting/meshing. State this contract in the guide with a wiring
  example.
- **Input is a deterministic per-tick intent struct** (name yours, e.g.
  `InputFrame`): forward/back/left/right, jump, sprint, sneak-or-down,
  absolute yaw/pitch (viewer owns mouse sensitivity), break held, place
  held, hotbar select (`Option<u8>`), toggle-fly edge. No keyboard/mouse
  types, no OS events. This same struct is the future replay/CLI seam,
  but do not build CLI/replay now.
- **Player:** feet-centre position + velocity (physics `Vec3` f64),
  yaw/pitch, `on_ground`, mode `Walk`/`Fly`, selected hotbar slot, hotbar
  of 9 `BlockStateId`s with a documented creative default palette from
  builtin states (e.g. grass, dirt, stone, cobblestone, planks, log,
  glass, sand, torch — justify any change). Spawn API takes a feet
  position (terrain `find_spawn` wiring is the viewer's job).
- **Movement uses physics constants and `integrate_vertical_step`**
  exactly; do not invent parallel constants. Walk/sprint/sneak target
  speeds, ground/air acceleration and friction, gravity, jump velocity,
  terminal velocity all come from `zc-physics`. Jump only from ground
  with small coyote time and jump buffering (state tick counts; expected
  about 3 ticks each). Sprint only when moving forward-ish and not
  sneaking/swimming (state rule). Fly mode: no gravity, vertical from
  jump/sneak inputs, documented fly speed (multiple of walk), toggle
  preserves position/velocity sanely, landing detection when toggling
  back to walk on ground.
- **Swim:** medium from physics query each tick. In water/lava: scaled
  gravity, drag, capped speed, jump input = swim thrust upward; exiting
  water at a ledge must not trap the player (state the exit rule you
  implement, e.g. thrust while eye/feet in fluid plus step assist).
  Lava has no damage in R5b (no health yet); document that.
- **Break/place (creative, instant):** eye position = feet + eye height;
  physics raycast, reach 5.0 blocks. Break: targetable block with
  `hardness >= 0` becomes air; bedrock/air/fluids refused; edit reported.
  Place: into the face-adjacent cell only if it is air or fluid, inside
  world Y bounds and a loaded chunk, and `would_block_overlap_aabb`
  against the player is false; selected hotbar state is placed as-is
  (slab variants are whatever the palette holds; no orientation logic
  yet). Held break/place repeats on a documented cooldown (expected
  5 ticks) with immediate first action on press edge. Every successful
  edit is reported in the tick report: position, old state, new state,
  in deterministic order; refused actions report a reason enum or are
  silently absent — choose, document, test.
- **Scheduled + random update queues (skeleton for behavior stage):**
  scheduled entries (block pos, due tick, priority, insertion sequence)
  drained in deterministic (due, priority, sequence) order; API to
  schedule with delay and to take due entries each tick. Random ticks:
  deterministic seeded RNG owned by Sim, API that yields a documented
  number of pseudo-random block positions inside a caller-supplied chunk
  list per tick, same seed + same calls = same sequence. No block
  behaviour handlers yet; queues must not allocate unboundedly (state
  caps/dedup policy if any).
- **Determinism:** same initial world/player/seed + same input sequence
  = identical player state and identical edit sequence. No wall clock,
  no hash-map iteration affecting outcomes, no `mul_add`.

## Deliverable shape

`crates/zc-sim` library depending only on `zc-world`, `zc-registry`,
`zc-physics`:

- `Sim` (player, tick, RNG, queues), `PlayerState`, `InputFrame`,
  `GameMode`-like walk/fly enum, `TickReport` (edits, landed/stepped/
  medium events if useful), `BlockEdit`, accumulator helper.
- Guide `docs/guides/zc-sim.md` in the mandatory format: every public
  item, tick order, wiring example for the viewer (input mapping, edit ->
  relight/remesh dirty sections), constants referenced not duplicated,
  known limits, versioning.
- Report `R5B-REPORT.md`: design summary, tick-order diagram in text,
  test list with what each pins, bench (tick cost in a terrain-like
  fixture, labelled doubles, machine context), API list, guide gaps,
  deferred items.

## Tests (minimum; exact assertions, not smoke)

Spawn, fall, land, rest stable; walk acceleration to about walk speed
and friction stop; sprint faster than walk, sneak slower; jump apex in
[1.25, 1.5) and land back; coyote jump succeeds inside window and fails
after; buffered jump fires on landing; wall stop while walking; slab
step-up while walking; fly toggle, fly up/down, toggle back and fall;
swim: sink slowed in water, thrust rises, lava slower than water;
break stone (edit reported, cell air), bedrock refused, break through
water targets solid behind; place against face, place inside player
refused, place replacing water, place out of reach refused, hotbar
select changes placed state; held break repeats only after cooldown;
accumulator: 0.016 frame runs 0/1 ticks correctly over time, huge frame
capped; scheduled queue order (due/priority/sequence) and drain;
random-tick sequence reproducible from seed and different across seeds;
full determinism: scripted 200-tick input sequence twice, identical
final player state bits and edit list.

Bench one tick (movement + raycast action) in a fixture; target noise
next to rendering on the owner's weak CPU; report ns/op honestly.

## Verification and packaging

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings
-W clippy::pedantic`, `cargo test` (exact counts), release build. Note:
the real workspace is Rust **edition 2021** — no let-chains or other
2024-only syntax. No GPU/FPS/feel claims; feel is the owner's verdict.
Delete `target/` before packaging. Deliver ONE zip
`zacraftntion-r5b-sim.zip` containing `crates/zc-sim`, the guide, design
note, and report; test doubles labelled and clearly separable. Report
zip size and SHA-256 in chat. Publish/push nothing.
