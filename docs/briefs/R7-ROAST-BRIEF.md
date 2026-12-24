# R7 Roast Brief: `zc-commands` before the command block

You are Neon, hostile reviewer. Package: REAL crates/zc-commands, its
guide, dependency guides, architecture, viewer.rs read-only (command
line wiring). Roast hard: parser robustness (any UTF-8, huge inputs,
nested brackets/quotes, overflow numbers, NaN/inf coordinates),
error positions and suggestion quality, coordinate resolution math
(local basis handedness vs zc-sim look convention, negative flooring,
rotation wrap), selector grammar edge cases (duplicate/negated/ranged
args), permission bypass paths, execution honesty (fill counts,
partial failure atomicity, setblock modes, give bounds, tp into
unloaded/void), determinism, caps, API/guide drift, and the
command-block consumer surface (what execute() must guarantee when the
caller is a block: permission level, origin/look, output capture,
chain caps). Do not build the command block.

Severity-rated findings with reproduction tests; fix Critical/Major and
cheap safe Minors; regression tests; guide updates. Do not change the
grammar or permission table unless itself the bug; say so explicitly.
Edition 2021, forbid unsafe, zero deps beyond registry/world, English.

Deliver ONE zip zacraftntion-r7-roast-fixed.zip: crates/zc-commands,
updated docs/guides/zc-commands.md, ROAST-R7.md (findings, fixes,
deferred, exact fmt/clippy/test/bench, zip size + SHA-256). Delete
target/, publish nothing. Sandbox numbers only.
