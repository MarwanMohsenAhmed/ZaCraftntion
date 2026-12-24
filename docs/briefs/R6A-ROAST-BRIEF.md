# R6a Roast Brief: `zc-behavior` fluids + falling blocks

You are Neon, adversarial review-and-fix. Locked roast gate after R6a
(fluid flow + falling blocks) and before the redstone/TNT/piston substage
builds on this engine. Owner ordered continuing without his verdict; judge
rules against the pinned contract in `docs/guides/zc-behavior.md` and the
R6a brief, not taste.

Package: REAL `crates/zc-behavior` source (fix this), guides for
registry/world/sim/behavior, architecture, and `viewer.rs` as read-only
composition-root context (queue draining, edit relight/remesh). Registry
and world are guides-only: labelled test doubles, separable, discarded.

Attack list (minimum):
1. Fluid level math: every level transition water and lava, falling
   column recompute, decay/drying cascades, infinite-water false
   positives/negatives, source stability in oceans/lava lakes/caves,
   flow into/through slabs, torches, lanterns, leaves, glass, other
   fluid, unloaded borders, MIN_Y/MAX_Y edges, chunk-border seams.
2. Interaction table completeness: every water/lava source/flowing
   combination from every direction (above, below, horizontal).
3. Scheduling contract: duplicate requests, missing follow-ups (fluid
   that stops spreading forever), infinite schedule loops (stable state
   rescheduling itself), priority/delay correctness, outcome bounds,
   neighbour-change coverage for edits the viewer makes (break under
   sand, place beside fluid, break a source, place a source).
4. Falling blocks: columns, landing on slab top/bottom, lantern, fluid
   surfaces, torch overwrite, support removed mid-fall, unloaded below,
   MIN_Y, gravel vs sand, block above following correctly.
5. Determinism: neighbour order, dedup order, same sequence twice =
   identical edits and world hash; no hash-map/float/clock dependence.
6. Robustness/performance: panics, overflow at extreme coordinates,
   per-call allocations, outcome caps under adversarial worlds (checker-
   board fluids, full-chunk water), bench with machine context.
7. Guide-vs-code drift: every public item, constant, bound, and wiring
   claim in the guide checked against code and viewer.rs.

Rules: severity-rate Critical/Major/Minor with evidence; fix all
Critical/Major and cheap safe Minors with a regression test each; deferred
Minors need written reasons. Preserve public API unless Critical. Do not
retune pinned delays/decay/levels. Update the guide where behaviour
changed. Edition 2021, forbid unsafe, zero external deps, English.
Verify fmt, clippy pedantic -D warnings, full tests exact counts, bench.
Delete target/, publish nothing.

Deliverable: ONE zip `zacraftntion-r6a-roast-fixed.zip` with
`crates/zc-behavior`, updated `docs/guides/zc-behavior.md`, and
`ROAST-R6A.md` (findings by severity, fixes, regression tests, deferred,
breaking changes if any, exact verification, zip size + SHA-256).
