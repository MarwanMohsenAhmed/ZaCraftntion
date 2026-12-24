# R9a Brief: `zc-save` — strict versioned world save format

You are Neon. Build NEW crate `crates/zc-save` from the guides
(registry/world + architecture). Stage 3 starts: persistence.
This format will be roasted strictly before replay builds on it,
so design for hostile input from day one.

## Pinned v1 format

- File: magic `ZCSAVE01`, format_version u32 = 1, then sections:
  metadata, chunks, command_blocks, entities; each section:
  tag u32, length u64, payload, CRC32 (IEEE, hand-implemented,
  table-driven) of payload. Unknown section tags: skip if length
  sane (forward compat), document. Trailing garbage = error.
  All integers little-endian; floats as raw bits; strings u32 len
  + UTF-8 validated. Hard caps everywhere (file size, chunk count,
  palette size, string len, entity count, command count) with typed
  errors; no allocation from untrusted length without cap check;
  no panics on any byte input (fuzz test: 10k deterministic
  mutations of a valid save must Err or load-valid, never panic).
- Metadata (plain data, no sim/entities deps): seed u64,
  day_ticks u64, game_tick u64, player { feet [f64;3], velocity
  [f64;3], yaw f64, pitch f64, fly bool, selected_slot u8,
  hotbar [u16;9] as registry KEYS not raw ids, health f32 }.
  Non-finite floats rejected on load.
- Chunks: for each loaded chunk (sorted order): chunk x/z i32,
  per section (16): empty flag; if non-empty: palette of registry
  key strings (state identity by key, never raw session id),
  then 4096 cells as RLE runs (varint run_len + varint palette_idx)
  in documented index order matching ChunkSection layout
  (verify from world guide: index = ? state it in guide).
  Light arrays NOT saved (relight on load; document why).
  Unknown block keys on load: typed error listing first unknown
  key (placeholder policy is a later Minecraft-import decision;
  v1 fails loudly, never silent air).
- Command blocks: count + entries { pos [i32;3], command String }
  sorted by pos, duplicates = error, command len cap 4096.
- Entities: count + entries { kind_key String, feet [f64;3],
  yaw f64, health f32 } (plain data; caller respawns).
- API: `save_world(world, registry, meta, commands, entities)
  -> Result<Vec<u8>, SaveError>`, `load_world(bytes, registry)
  -> Result<LoadedSave { world, meta, commands, entities },
  SaveError>`, plus `inspect_header(bytes) -> Result<SaveInfo>`
  (version, seed, chunk/entity/command counts) without building
  the world. Deterministic bytes: same inputs = identical file
  (sorted chunks/commands, palette order by first occurrence in
  scan order or sorted — pick one, document, test byte equality
  of double save).
- Deps: zc-registry + zc-world only. Zero external deps (CRC32 and
  varint hand-written), edition 2021, forbid unsafe, English,
  guide in mandatory format with full byte-layout spec (the guide
  IS the format spec; a second implementer must match bytes).

## Tests required

- Roundtrip: generated-style world (multiple chunks, negative
  coords, all 124 builtin states placed, empty sections) ->
  save -> load -> world_hash equal, meta/commands/entities equal.
- Byte determinism double-save; inspect_header counts.
- Corruption matrix: bad magic, bad version, truncated at every
  section boundary, CRC flip, length lies (huge/overflowing),
  unknown key, duplicate command pos, non-finite floats, RLE
  overrun/underrun vs 4096, palette index OOB, trailing garbage,
  unknown section tag skipped.
- Fuzz mutations 10k no panic. Size report: bytes/chunk for a
  terrain-like fixture (document fixture construction).
- Bench save+load of 5x5 chunk fixture.

## Deliverable

ONE zip `zacraftntion-r9a-save.zip`: `crates/zc-save`,
`docs/guides/zc-save.md`, design note, `R9A-REPORT.md` (byte layout
summary, caps table, size numbers, exact fmt/clippy/test/bench,
deferred incl. compression + Anvil import seam, zip size+SHA-256).
Delete target/, publish nothing.
