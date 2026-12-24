# R9a Stage Report: `zc-save` (`ZCSAVE01` v1)

## 1. Format Layout Summary

- **Magic & Version:** 8-byte ASCII `ZCSAVE01` + `u32` LE `format_version = 1` (12 bytes total).
- **Section Framing:** Sequence of tagged frames `[tag: u32 LE][length: u64 LE][payload: length B][crc32: u32 LE]`, where CRC32 is hand-written table-driven IEEE 802.3 (`0xEDB88320`) over `payload`.
- **Canonical Sections:**
  1. `METADATA (tag = 1)`: `seed`, `day_ticks`, `game_tick` (`u64`), `player` (`feet [f64; 3]`, `velocity [f64; 3]`, `yaw f64`, `pitch f64`, `fly bool`, `selected_slot u8`, `health f32`, `hotbar` as 9 UTF-8 registry key strings).
  2. `CHUNKS (tag = 2)`: `chunk_count: u32` + sorted `(chunk_x, chunk_z)` records; each has 16 sections with `is_empty: bool`; non-empty sections store `palette_len: u32`, UTF-8 key strings (first-occurrence in YZX order `index = (y << 8) | (z << 4) | x`), `run_count: varint_u32`, and `(run_len: varint_u32, palette_idx: varint_u32)` pairs summing to `4096`. Light is omitted (relight on load).
  3. `COMMAND_BLOCKS (tag = 3)`: `count: u32` + entries `{ pos: [i32; 3], command: str }` sorted by `pos`; duplicates rejected.
  4. `ENTITIES (tag = 4)`: `count: u32` + entries `{ kind_key: str, feet: [f64; 3], yaw: f64, health: f32 }` (plain data; caller respawns).
- **Forward Compatibility & Strictness:** Unknown section tags with valid bounds and CRC32 are skipped; trailing file garbage, trailing inner-section bytes, duplicate/missing required sections, non-canonical varints, non-finite floats, invalid booleans, and unknown block keys all return typed `SaveError`s.

## 2. Hard Caps Table

| Constant | Value | Protects Against |
|----------|-------|------------------|
| `MAX_FILE_BYTES` | `268,435,456` (256 MiB) | Oversized file OOM |
| `MAX_SECTION_BYTES` | `268,435,456` (256 MiB) | Oversized section length lies |
| `MAX_SECTIONS` | `64` | Millions of empty unknown sections (CPU DoS) |
| `MAX_CHUNKS` | `65,536` | Unbounded chunk allocation |
| `MAX_PALETTE_SIZE` | `4,096` | Palette larger than 16×16×16 section |
| `MAX_RLE_RUNS` | `4,096` | RLE run count exceeding section volume |
| `MAX_KEY_LEN` | `256` | Oversized block/entity key strings |
| `MAX_COMMAND_BLOCKS` | `65,536` | Unbounded command block list |
| `MAX_COMMAND_LEN` | `4,096` | Oversized command string |
| `MAX_ENTITIES` | `65,536` | Unbounded entity list |

All count-based decodes also enforce `count * min_entry_bytes <= remaining_bytes` before any heap allocation.

## 3. Size Numbers (5×5 Terrain-Like Fixture)

- **Fixture construction** (`crates/zc-save/examples/bench_save.rs`): 5×5 chunks (`25` chunks, `225` non-empty sections) centered at `(0, 0)`, deterministic wavy terrain height `y = 56..=74`, bedrock at `y = -64`, stone fill with scattered single-block coal/iron/gold/diamond ores (`1/10` stone cells), 3 layers of dirt, sand + water basins below `y = 62`, grass surface, `16` command blocks, `64` entities.
- **Total encoded size:** `320,093` bytes
- **Bytes per chunk:** `12,803.7` B/chunk (vs. `131,072` B/chunk raw uncompressed 16×4096×2 B block storage — **~9.77%** of raw size, even with scattered single-block ore noise breaking RLE runs)
- **Bytes per non-empty section:** `1,422.6` B/section

## 4. Exact Verification Results

Environment: sandbox VM (`Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, Linux `6.12.105+ x86_64`, `rustc 1.100.1`, `cargo 1.100.1`, `rustfmt 1.11.0-stable`, `clippy 0.1.100`), compiled against labelled, discardable `zc-registry` and `zc-world` test doubles built from `docs/guides/zc-registry.md` and `docs/guides/zc-world.md`.

- **Format check:**
  - Command: `cargo fmt -p zc-save -- --check`
  - Result: **PASS** (exit code 0, zero diffs)
- **Clippy pedantic:**
  - Command: `cargo clippy -p zc-save --no-deps --all-targets -- -D warnings -W clippy::pedantic`
  - Result: **PASS** (exit code 0, 0 warnings)
- **Full test suite:**
  - Command: `cargo test -p zc-save`
  - Result: **PASS — 17 passed, 0 failed, 0 ignored**
    - Unit tests (`src/lib.rs`): `3 passed` (`crc32_ieee` standard vectors, varint boundary roundtrip, overlong/overflow varint rejection)
    - Integration tests (`tests/save_tests.rs`): `13 passed` (full roundtrip with all 124 builtin states + negative coords + empty sections + `world_hash()` equality, reordered registry ID remapping, light-omitted reset, byte-identical double save & insertion-order independence, `inspect_header` counts, full corruption matrix, unknown section skipping + `MAX_SECTIONS` cap, duplicate/missing sections, 5×5 size test, and `10,000` deterministic mutation fuzz with 0 panics)
    - Doc-tests (`src/lib.rs`): `1 passed`
- **Release benchmark:**
  - Command: `cargo run --release -p zc-save --example bench_save`
  - Fixture: `25` chunks, `225` non-empty sections, `16` commands, `64` entities, `world_hash = 0x265f62fcb225d1ed`
  - `save_world` (200 iters): `2,180.022 ms` total | **`10.900 ms/op`**
  - `load_world` (200 iters): `795.186 ms` total | **`3.976 ms/op`**
  - `inspect_header` (200 iters): `151.510 ms` total | **`0.758 ms/op`** (`757.6 µs/op`)

## 5. What Was Not Verified & Deferred Items

- **Not verified here:** Integration against the real workspace `crates/zc-registry` and `crates/zc-world` source trees (verified against labelled test doubles constructed strictly from `docs/guides/zc-registry.md` and `docs/guides/zc-world.md`). No `wasm32` target compilation was executed in this sandbox.
- **Deferred items:**
  - Stream/section compression (e.g., zstd/deflate) — intentionally deferred to keep R9a zero-dependency and roast the raw framing/RLE spec first.
  - Minecraft Java Anvil (`.mca`/NBT) import/export adapter and unknown-block placeholder sidecar section (per `docs/ARCHITECTURE.md` import seam).
  - Platform storage adapters (native atomic file save/rename, browser OPFS/IndexedDB).
  - Full `zc-replay` `.zcrep` delta format (R9b, built after R9a roast).

## 6. Deliverable Package

Archive name: `zacraftntion-r9a-save.zip` (excludes `target/` and excludes discardable test doubles). Exact zip byte size and SHA-256 digest are computed on the finalized archive and reported in the delivery message.
