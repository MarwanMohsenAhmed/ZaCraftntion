# R9 Roast Brief: `zc-save` strict format hostile review

You are Neon. Hostile-review the REAL crates/zc-save before replay
builds on this format. A save format bug eats player worlds; be
merciless. Fix Critical/Major + cheap safe Minors with regression
tests; defer rest with reasons. Format v1 bytes may change ONLY if
a finding proves v1 unsafe/ambiguous (no released saves exist yet);
document any byte change as format decision in guide + report.

Attack: parser totality (every truncation point, length lies,
overflow in count*size, CRC collisions not required but CRC
placement/coverage, unknown-section skip bounds, duplicate tags,
section order assumptions), RLE/palette canonicality (non-minimal
runs accepted? palette duplicates/unused entries, index order vs
ChunkSection layout proof against real world crate in package),
key identity (hotbar/entity keys validation, empty/oversized/
non-UTF8, keys that resolve but wrong kind), float edge cases
(-0.0, subnormals, health NaN/inf/negative/huge, yaw extremes),
integer edges (chunk coords i32 extremes, command pos duplicates
after sort, selected_slot, day_ticks huge), determinism (hash map
iteration in encode paths, palette order stability, command sort
stability), resource exhaustion (decompression-bomb equivalents:
small file -> huge world, entity/command counts vs remaining
bytes, palette 4096 keys x 256B), roundtrip identity (world_hash,
heightmaps, light reset honesty), guide-as-spec completeness
(could a second implementer match bytes from guide alone? list
every ambiguity), API misuse (save with unregistered ids, load
into smaller registry). Viewer F5/F9 wiring read-only context:
flag atomicity/restore gaps.
Edition 2021, forbid unsafe, zero deps, English. Deliver ONE zip
zacraftntion-r9-roast-fixed.zip: crates/zc-save, updated guide,
ROAST-R9.md (findings, fixes, byte-change decisions, deferred,
exact fmt/clippy/test/bench, zip size + SHA-256). Delete target/.
