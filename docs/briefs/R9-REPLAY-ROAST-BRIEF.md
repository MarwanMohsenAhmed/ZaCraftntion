# R9 Replay Roast Brief: `zc-replay` seek/format hostile review

You are Neon. Hostile-review REAL crates/zc-replay (+ real
zc-save/world/registry in package) before the game UI and export
build on it. Fix Critical/Major + cheap safe Minors with regression
tests; defer rest with reasons. V1 bytes may change only on proof
of unsafety/ambiguity, documented as format decisions.

Attack: seek exactness (checkpoint tick frame exclusion, gaps,
edits at checkpoint tick, entity/player fallback, day_ticks),
parser totality (truncations, section order/duplicates, palette
canonicality, varint canonicality, count*size allocation guards,
checkpoint blob validation timing — does load validate inner
save bytes or defer to seek? hostile checkpoint = seek-time
bomb?), recorder validation (non-monotonic, checkpoint spacing,
frame before checkpoint, finish without frames, huge edits),
float canonicalization (-0.0, NaN health/yaw), entity id
ordering/duplicates across frames, key validation, determinism
of bytes, camera spline math (Catmull-Rom endpoints, duplicate
ticks, yaw/roll wrap continuity, pitch/FOV clamp order, sample
outside range, non-finite keyframes), time remap monotonicity
and extrapolation, guide-as-spec ambiguities, API misuse
(seek beyond duration, load with smaller registry).
Viewer F6/F7 wiring read-only: flag recording gaps (command-block
edits after tick capture, melee/health, seed changes mid-record,
load/save during recording/playback, playback remesh cost).
Edition 2021, forbid unsafe, zero deps beyond workspace crates,
English. Deliver ONE zip zacraftntion-r9-replay-roast-fixed.zip:
crates/zc-replay, updated guide, ROAST-R9-REPLAY.md (findings,
fixes, byte decisions, deferred, exact fmt/clippy/test/bench,
zip size + SHA-256). Delete target/.
