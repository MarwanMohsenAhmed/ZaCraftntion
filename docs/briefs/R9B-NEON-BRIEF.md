# R9b Brief: `zc-replay` — record, seek, cinematic camera spline

You are Neon. Build NEW crate `crates/zc-replay` from the guides
(save/world/registry/sim/entities + architecture). Replay Studio
core: deterministic recording format + seek + camera keyframes.
No rendering/export in this crate (zc-game later); pure data + math.

## Pinned v1 design

- File `.zcrep`: magic `ZCREP001`, version u32=1, tagged CRC32
  sections like zc-save (hand-written codec in-crate; depend on
  zc-save for checkpoint payloads, zc-world, zc-registry; zero
  external deps). Same hostile-input rules: caps, typed errors,
  no panics, 10k mutation fuzz.
- Model: checkpoint every 600 ticks (30 s) = full zc-save bytes
  (save_world output) stored opaque; delta frames for ticks
  between checkpoints. Frame: tick u64, day_ticks u64, player
  {feet, yaw, pitch, fly, selected_slot, health}, entities
  [{id u64, kind_key, feet, yaw, health, hurt_flash u8}],
  block edits [{pos, new_state_key}] applied that tick.
  First frame of a checkpoint tick may be empty delta.
  Recording API: `Recorder::new(checkpoint_interval)`,
  `push_checkpoint(tick, save_bytes)`, `push_frame(frame)`,
  `finish() -> Vec<u8>`; validation: monotonic ticks, checkpoint
  at tick 0 required, frame tick gaps allowed (document seek
  semantics: state at t = checkpoint <= t + edits of frames
  (checkpoint_tick, t], player/entities from latest frame <= t).
- Playback API: `Replay::load(bytes, registry)`, `duration_ticks`,
  `checkpoint_ticks()`, `seek(tick) -> Result<ReplayState, _>`
  where ReplayState { world (loaded via zc-save + edits applied),
  meta from checkpoint, player, entities, day_ticks, tick }.
  Seek must be exact: recording a scripted session and seeking
  every tick reproduces recorded world_hash + player/entity state.
  Edits reference states by registry key; unknown key = error.
  Caps: file 512 MiB, frames 2_000_000, edits/frame 65_536,
  entities/frame 4_096, checkpoints 4_096; count*min-size guards.
- Camera spline (pure math, f64): `CameraKeyframe { tick, pos
  [f64;3], yaw, pitch, roll, fov_deg }`, `CameraTrack` sorted,
  `sample(tick_f64) -> CameraPose` Catmull-Rom for position,
  shortest-arc slerp-like interpolation for yaw/roll (wrap-aware),
  linear pitch/fov clamped (pitch +-pi/2, fov 30..=110);
  before first/after last holds endpoint; single keyframe static;
  duplicate tick keyframes: last wins (document). Time remap:
  `TimeRemap` piecewise-linear (replay_tick -> source_tick) with
  monotonic validation, sample for slow-motion playback.
  Camera track + time remap serialize as optional sections.
- Determinism: same recorder inputs = identical bytes (sorted
  entities by id enforced/validated, edits in caller order kept).
- Guide in mandatory format = byte spec + seek semantics +
  spline math definitions precise enough to reimplement.

## Tests required

- Scripted session (world edits incl. fluids/redstone states,
  moving player, 3 entities, 1300 ticks, checkpoints at 0/600/
  1200): seek every 37th tick + boundaries, world_hash and
  player/entity equality vs recorded ground truth.
- Corruption matrix + 10k fuzz no panic; cap rejections;
  non-monotonic tick rejection; missing tick-0 checkpoint.
- Spline: endpoints, midpoint values vs hand-computed Catmull-Rom,
  yaw wrap through +-pi, roll wrap, clamps, single/empty track.
- Time remap: identity, 0.5x slow segment, non-monotonic rejected.
- Size report: bytes/tick for scripted session; bench seek
  worst-case (599 deltas) + load.

## Deliverable

ONE zip `zacraftntion-r9b-replay.zip`: `crates/zc-replay`,
`docs/guides/zc-replay.md`, design note, `R9B-REPORT.md` (format,
seek semantics, spline math, size, exact fmt/clippy/test/bench,
deferred, zip size + SHA-256 from actual file). Delete target/.
Edition 2021, forbid unsafe, English.
