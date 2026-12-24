# R8 Roast Brief: `zc-entities` hostile review

You are Neon. Hostile-review the REAL crates/zc-entities in the
package before combat/drops/trading expand on it. Fix Critical/Major
and cheap safe Minors with regression tests; defer the rest with
reasons. Pinned numbers (chase 16, band 4, attack 1.6/3HP/20 ticks,
fall floor(blocks-3), speeds, caps) stay unless itself the bug.

Attack: determinism (RNG consumption order, iteration order, float
non-finite spawn/damage inputs), AI state machine edges (flee into
walls/drops/lava, zombie target loss/reacquire, jump spam, swim
ledge loop, wander heading into unloaded chunks), physics abuse
(step assist through ceilings, knockback into walls/void, fall
distance farming across water/landing, entity tunneling at high
velocity), store integrity (id exhaustion, cap, damage dead id,
events overflow ordering, snapshot during death), spawn validity
(inside blocks/fluids/steep slopes, density, radius extremes),
performance (per-tick allocations, quadratic scans), guide drift.
Viewer wiring is read-only context (summon/melee/health in viewer.rs);
flag consumer contract gaps for drops/XP/selectors (@e resolution
needs nearest-by-distance + type filter support from snapshots).
Edition 2021, forbid unsafe, zero deps, English. Deliver ONE zip
zacraftntion-r8-roast-fixed.zip: crates/zc-entities, updated guide,
ROAST-R8.md (findings by severity, fixes, deferred, exact
fmt/clippy/test/bench, zip size + SHA-256). Delete target/.
