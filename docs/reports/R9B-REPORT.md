# R9b Report: `zc-replay`

## 1. Summary

Implemented new crate `crates/zc-replay` from the dependency guides (`zc-save`, `zc-world`, `zc-registry`, `zc-sim`, `zc-entities`, and `ARCHITECTURE.md`) using discardable labelled test doubles for local compilation, testing, and benchmarking.

- **Format (`ZCREP001` v1):** 8-byte magic `"ZCREP001"`, `u32 LE` version `1`, tagged IEEE 802.3 CRC32 sections (`tag || length || payload` covered by CRC32):
  - `1` (`HEADER`, required): `checkpoint_interval: u64`, `duration_ticks: u64`.
  - `2` (`CHECKPOINTS`, required): monotonic `u64` ticks starting at `0`, opaque `zc-save` (`ZCSAVE01`) payloads.
  - `3` (`FRAMES`, required): first-occurrence `entity_kind_palette` and `block_key_palette` (registry keys only, never raw `u16` IDs), plus canonical LEB128 varint-framed delta frames (player, entities strictly sorted by ascending `id`, block edits in caller order).
  - `4` (`CAMERA_TRACK`, optional): sorted `CameraKeyframe` records.
  - `5` (`TIME_REMAP`, optional): monotonic `TimeRemapPoint` records.
  - Unknown tags (`0` or `>= 6`): length/bounds/CRC32 verified and skipped.
- **Seek semantics:** `Replay::seek(t)` rejects `t > duration_ticks`, loads the latest checkpoint `C` with `C.tick <= t` via `zc_save::load_world`, applies edits from frames in `(C.tick, t]` in ascending tick and caller order, and takes `player`/`entities`/`day_ticks` from the latest frame `<= t` (falling back to checkpoint metadata/entities if no frame exists `<= t`).
- **Camera spline & time remap:** Uniform Catmull-Rom ($\tau = 0.5$, clamped phantom endpoints) for 3D position, wrap-aware shortest-arc interpolation for `yaw`/`roll`, linear clamped `pitch` ($[-\pi/2, +\pi/2]$) and `fov_deg` ($[30.0, 110.0]$), endpoint hold outside range, last-wins duplicate tick keyframes, and piecewise-linear monotonic `TimeRemap`.
- **Constraints honored:** Dependencies strictly `zc-save`, `zc-world`, `zc-registry` (zero external dependencies), Rust edition `2021` (no `let`-chains), `#![forbid(unsafe_code)]`, English, `target/` deleted before packaging, nothing published or pushed.

## 2. Size Report & Benchmark

Measured in `--release` on sandbox VM (`Intel(R) Xeon(R) 6985P-C`, 2 vCPU, Linux `6.12.105+ x86_64`, `rustc 1.100.1`) against labelled `zc-registry`/`zc-world`/`zc-save` test doubles (not owner hardware; no GPU/FPS claims):

- **Workload:** 5×5 chunks, 1,301 ticks (`0..=1300`), 3 entities (`zc:pig`, `zc:zombie`, `zc:villager`), 1 fluid/redstone/slab block edit per tick, 3 checkpoints (`0, 600, 1200`), 3 camera keyframes, 4 time remap points.
- **Total `.zcrep` size:** `254,457` bytes (**`195.59` B/tick**)
  - 3× checkpoints: `17,222` bytes (`13.24` B/tick)
  - Delta frames + header + camera + time remap: `237,235` bytes (`182.35` B/tick)
- **`Replay::load` (200 iters):** `147.266 ms` total | **`0.736 ms/op`**
- **`Replay::seek(599)` worst-case 599 deltas (200 iters):** `185.115 ms` total | **`0.926 ms/op`**

## 3. Exact Verification Commands & Results

All commands run in `work/` with `rustc 1.100.1`, `cargo 1.100.1`, `clippy 0.1.100`, `rustfmt 1.11.0-stable`:

1. `cargo fmt -p zc-replay -- --check` — **PASS** (exit 0, zero diffs).
2. `cargo clippy -p zc-replay --all-targets --no-deps -- -D warnings -W clippy::pedantic` — **PASS** (exit 0, zero warnings).
3. `cargo test -p zc-replay` — **PASS** (**14 passed, 0 failed**):
   - Unit tests (`src/lib.rs`): `4 passed` (`crc32::tests::ieee_standard_check_vectors`, `varint::tests::u32_roundtrip_boundaries`, `varint::tests::u64_roundtrip_boundaries`, `varint::tests::rejects_non_canonical_and_overflow`).
   - Integration tests (`tests/replay_tests.rs`): `9 passed` (1300-tick scripted session exact seek + boundaries, frame tick gaps + caller edit order + checkpoint-only fallback, byte determinism + `-0.0` canonicalization, optional camera/remap + unknown section skip, recorder validation rejections, corruption matrix + cap rejections, 10,000-iteration mutation fuzz with 0 panics, camera spline math + wraps + clamps + duplicates, time remap identity + slow-mo + non-monotonic rejections).
   - Doc-tests (`src/lib.rs`): `1 passed`.
4. `cargo run --release -p zc-replay --example bench_replay` — **PASS** (exit 0, numbers above).

## 4. Deferred Items

- Integration against real workspace `zc-registry`, `zc-world`, and `zc-save` crates (verified here against guide-derived labelled test doubles).
- Stream compression (zstd/deflate) and entity delta quantization (v2 or optional section tag).
- Sequential scrubbing cursor cache (`(last_tick, World)`) and post-seek relighting/meshing/export (`zc-lighting`, `zc-meshing`, `zc-render`, `zc-game`).
- Platform storage adapters (filesystem / OPFS / IndexedDB).

## 5. Deliverable Package

- Archive: `zacraftntion-r9b-replay.zip` containing:
  - `crates/zc-replay/` (with `target/` deleted; labelled test doubles excluded)
  - `docs/guides/zc-replay.md`
  - `docs/design/R9B-ZC-REPLAY-DESIGN.md`
  - `R9B-REPORT.md`
- Exact final zip byte size and SHA-256 digest are computed from the actual generated `zacraftntion-r9b-replay.zip` file and reported in chat.
