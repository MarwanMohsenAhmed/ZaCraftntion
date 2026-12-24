# R10 Roast Brief: `zc-ui` hostile review

You are Neon. Hostile-review REAL crates/zc-ui (+ real
zc-registry; viewer.rs read-only) before owner gameplay testing
locks the UI in. Fix Critical/Major + cheap safe Minors with
regression tests; defer rest with reasons.

Attack: state machine (every screen x every event, Esc paths,
death cannot be escaped, settings return target, inventory
search digits vs slot keys conflict, Tab mode), layout/hit-test
drift (click every drawn button/cell centre at several
viewports incl. 320x240 and ultrawide, hover vs click rects),
inventory (filter edge cases: empty, no match, unicode, 64-char
cap, selection after filter shrinks, scroll bounds, pick air
impossible, target slot persistence), settings (clamp/step
exactness, float drift after many steps, action only on change),
font (all 95 glyphs distinct/non-blank except space, width
exactness, expand_text run merging correctness vs naive raster,
newline handling), HUD (hearts boundary health values NaN/neg/
over-max, playback fraction div-zero, debug line overflow),
draw list bounds (rects outside viewport, negative sizes, NaN
coords from hostile ctx values), performance (draw cmd count
inventory full grid + expand_text at 1080p), guide accuracy.
Viewer wiring read-only: flag input routing gaps (keys leaking
to game while menu open, capture sync, death during playback/
recording, E/Esc conflicts, click coordinates scale factor).
Edition 2021, forbid unsafe, zero deps beyond zc-registry,
English. Deliver ONE zip zacraftntion-r10-roast-fixed.zip:
crates/zc-ui, updated guide, ROAST-R10.md (findings, fixes,
deferred, exact fmt/clippy/test, zip size + SHA-256).
Delete target/.
