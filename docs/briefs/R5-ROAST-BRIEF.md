# R5 Roast Brief: `zc-physics` + `zc-sim` (paired lock-in roast)

You are Neon, doing an adversarial review-and-fix pass. This is the locked
roast gate after the R5 basic playable slice and before any behavior work
(fluids, redstone, entities) builds on these APIs. The owner has explicitly
said to continue without waiting for his movement-feel verdict, so judge
feel-adjacent constants only against the documented contract and Minecraft-
like reference values already pinned in the guides; do not retune taste.

## Package contents

- Real source: `crates/zc-physics`, `crates/zc-sim` (fix these).
- Read-only context: `docs/guides/zc-physics.md`, `docs/guides/zc-sim.md`,
  `docs/guides/zc-registry.md`, `docs/guides/zc-world.md`,
  `docs/ARCHITECTURE.md`, and `viewer.rs` (the composition root that
  consumes TickReport edits, relights, and remeshes dirty sections).
- Registry/world are NOT in the package as source; use labelled test
  doubles matching their guides, separable and discarded on integration,
  exactly as the build stages did. Physics and sim must compile against
  each other for real.

## Attack list (minimum; go beyond it)

1. Collision: corner cases, exact-contact resting, step-up into low
   ceilings, slab edges, diagonal movement into walls, tunnelling at
   terminal velocity and fly speed, unloaded-chunk walls, below-MIN_Y
   floor, above-MAX_Y, NaN/infinite velocity or position inputs.
2. Movement contract: jump apex/air time vs the pinned 1.26 blocks,
   coyote/buffer window edges (off-by-one), sprint rule leaks, sneak,
   ground/air acceleration and friction stopping distance, fly toggle
   midair/on ground/in fluid, swim thrust/drag/ledge exit, lava vs water,
   medium query at eye vs body.
3. Interaction: raycast tie-breaks, origin inside solid/fluid, reach
   measured from eye, break through fluid, bedrock/air refusal, place
   into fluid/player AABB/unloaded/out-of-Y, held repeat cooldown edges,
   break+place same tick ordering, hotbar select out of range.
4. Determinism: same seed + input script bit-identical, hash-map or
   iteration-order leaks, float non-determinism (`mul_add`, transcendentals),
   accumulator cap/backlog behaviour, interpolation at alpha edges.
5. Queues: scheduled order (due, priority, sequence), capacity overflow
   policy, random-tick reproducibility and bounds, unbounded growth.
6. API contract other engines will depend on: InputFrame completeness for
   replay/CLI, TickReport edit completeness for relight/remesh (border and
   diagonal dirty sections), error/refusal typing, guide-vs-code drift.
   Check every public item in both guides against the code.
7. Performance: per-tick allocations in the hot path, raycast/medium query
   cost, queue operations; measure, do not guess. Sandbox numbers only,
   labelled as such; no owner-hardware or FPS claims.
8. Robustness: panics, unwrap/expect on reachable paths, integer overflow
   in extreme coordinates, edition-2021 syntax, unsafe (forbidden),
   external dependencies (zero allowed).

## Rules

- Severity-rate every finding Critical / Major / Minor with evidence
  (file, line, failing scenario or test).
- Fix all Critical and Major findings and cheap safe Minors. Add a
  regression test for every fix. Deferred Minors need a written reason.
- Preserve public API unless a Critical finding forces a break; list any
  breaking change explicitly in the report.
- Do not change pinned movement constants or the jump integration method
  unless you prove they violate their own documented contract.
- Update both guides wherever behaviour or API changed; guide drift is a
  finding, not an afterthought.
- Rust edition 2021 syntax only (no let-chains), `#![forbid(unsafe_code)]`,
  zero external dependencies, English code/docs.
- Verify: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
  (pedantic clean as before), full `cargo test` with exact counts, bench
  numbers with machine context.
- Delete `target/` before packaging. Publish/push nothing.

## Deliverable

ONE downloadable zip named `zacraftntion-r5-roast-fixed.zip` containing:
`crates/zc-physics`, `crates/zc-sim`, updated `docs/guides/zc-physics.md`
and `docs/guides/zc-sim.md`, and `ROAST-R5.md` (findings by severity, fixes,
regression tests, deferred items with reasons, breaking changes if any,
exact verification results, zip size and SHA-256). Test doubles may be
included only in a clearly labelled `test-doubles/` folder.
