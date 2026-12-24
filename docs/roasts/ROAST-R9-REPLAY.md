# R9 Replay Hostile Review (`ROAST-R9-REPLAY.md`)

Reviewer: Neon
Target: `crates/zc-replay` (`ZCREP001` v1) verified against real workspace `crates/zc-registry`, `crates/zc-world`, and `crates/zc-save`
Read-only context audited: `crates/zc-render/examples/viewer.rs` (F6/F7 recording & playback wiring)

---

## 1. Executive Verdict

`crates/zc-replay` had a clean core architecture (zero external dependencies, `#![forbid(unsafe_code)]`, edition 2021, canonical LEB128 varints, IEEE CRC32 framing, count×min-size allocation guards, and deterministic encoding), but hostile review against the real `zc-save` / `zc-world` / `zc-registry` crates exposed **2 Critical** defects, **3 Major** defects, **3 Minor** defects in `zc-replay`, plus **8 read-only Viewer F6/F7 gaps** that must be addressed before game UI and video export rely on `ZCREP001`.

All Critical, Major, and cheap safe Minor defects in `crates/zc-replay` have been **fixed with regression tests** and **zero `ZCREP001` v1 wire-format byte changes**.

---

## 2. Findings in `crates/zc-replay` (by Severity)

### Critical

1. **C1 — Hostile checkpoint seek-time bomb & smaller-registry trap (`src/codec.rs:decode_checkpoints`) — FIXED**
   - **Defect:** `decode_checkpoints` only called `zc_save::inspect_header(save_slice)`. In the real `zc-save`, `inspect_header` validates outer framing/CRCs, `METADATA` structure (without registry lookup), and raw section counts (`CHUNKS`/`COMMAND_BLOCKS`/`ENTITIES`), but skips chunk palette/RLE parsing, duplicate chunk checks, `MAX_NON_EMPTY_SECTIONS` decompression-bomb checks, entity float/health/key validation, command UTF-8/duplicate checks, and `Registry` resolution.
   - **Impact:** (a) A crafted `.zcrep` with valid outer/inner CRCs and malformed chunk RLE (`EmptyPalette`, `ZeroRleRunLength`, `RleLengthMismatch`, `TooManyNonEmptySections`) or `NaN` entity health passed `Replay::load` and detonated later on `Replay::seek`. (b) Loading a replay with a smaller `Registry` lacking block keys present in a checkpoint's chunks or hotbar succeeded on `Replay::load` and failed partway through playback/export on `Replay::seek`.
   - **Fix:** `decode_checkpoints` now validates every checkpoint against `registry` via `zc_save::load_world(save_slice, registry)` and immediately drops the returned `LoadedSave` so peak RAM stays O(1 checkpoint).
   - **Regression tests:** `hostile_checkpoint_seek_time_bomb_rejected_at_load`, `load_with_smaller_registry_rejected_at_load_for_checkpoint_blocks`.

2. **C2 — Seek exactness bug on frame gaps across checkpoint boundaries (`src/replay.rs:seek`) — FIXED**
   - **Defect:** `Replay::seek(tick)` selected `player`, `entities`, and `day_ticks` using `if end_frame > 0 { self.frames[end_frame - 1] }`. When a replay had a frame at tick `5`, a frame gap across a checkpoint at tick `600`, and a caller called `seek(600)` or `seek(605)`, `end_frame` was `1` (pointing to tick `5 < 600`). `seek` loaded the world and `meta` from checkpoint `600` but returned stale `player`, `entities`, and `day_ticks` from tick `5`.
   - **Fix:** Changed condition to `if end_frame > 0 && self.frames[end_frame - 1].tick >= cp.tick`, so `player`, `entities`, and `day_ticks` come from the latest frame in `[C.tick, tick]`, falling back to checkpoint `C`'s `meta` and `entities` whenever no frame exists at or after `C.tick`. Updated `docs/guides/zc-replay.md` §3.1 step 5 to match.
   - **Regression tests:** `seek_frame_gap_across_checkpoint_uses_checkpoint_state_not_stale_frame`, `seek_excludes_edits_at_checkpoint_tick_but_uses_frame_player_and_entities`.

### Major

3. **M1 — `Recorder::push_checkpoint` accepted arbitrary garbage bytes (`src/recorder.rs:push_checkpoint`) — FIXED**
   - **Defect:** `Recorder::push_checkpoint` only checked `!save_bytes.is_empty()` and `<= MAX_SECTION_BYTES`, allowing arbitrary non-`ZCSAVE01` bytes to be recorded and emitted by `Recorder::finish()`, producing unloadable `.zcrep` files.
   - **Fix:** Added `zc_save::inspect_header(&save_bytes)` validation in `Recorder::push_checkpoint`, returning `ReplayError::CheckpointSaveError { tick, source }` immediately at record time.
   - **Regression test:** `recorder_push_checkpoint_rejects_invalid_save_bytes`.

4. **M2 — `wrap_angle_rad` violated `[-pi, pi)` on values just below `-pi`, and `shortest_angle_delta` overflowed to `NaN` on extreme finite angles (`src/camera.rs`) — FIXED**
   - **Defect:** `(angle + PI).rem_euclid(TAU) - PI` for `angle = -PI - 1e-16` evaluated `(-1e-16).rem_euclid(TAU) == TAU` (due to IEEE-754 rounding of `-1e-16 + TAU == TAU`), returning `+PI` outside the documented half-open interval `[-pi, pi)`. Additionally, `shortest_angle_delta(-1e308, 1e308)` computed `to - from = +inf` and returned `NaN`, and `k1.yaw + delta * u` lost precision or overflowed for large cumulative yaws.
   - **Fix:** `wrap_angle_rad` returns `0.0` on non-finite inputs and folds `wrapped >= PI` to `-PI`; `shortest_angle_delta` wraps both `from` and `to` before subtracting; `CameraTrack::sample` wraps `k1.yaw` and `k1.roll` before adding `delta * u`.
   - **Regression test:** `camera_wrap_angle_half_open_and_extreme_values`.

5. **M3 — Guide-as-spec ambiguities vs implementation (`docs/guides/zc-replay.md`) — FIXED**
   - **Defect:** The guide left several decoder vs encoder rules ambiguous or outdated: (a) §3.1 step 5 specified `F.tick <= t` instead of `C.tick <= F.tick <= t`; (b) §5.5 implied the decoder enforced first-occurrence palette ordering when only the encoder emits it (matching `zc-save`); (c) §5.2 did not state that the decoder accepts sections in any order; (d) §5.3 did not clarify that `checkpoint_interval` is nominal metadata; (e) §5.6/§5.7 did not state decoder behavior on explicit `count == 0` optional sections; (f) §7 still referenced "test doubles" instead of the real workspace crates.
   - **Fix:** Updated `docs/guides/zc-replay.md` across §§1, 2, 3.1, 3.2, 3.3, 5.3–5.7, 6, and 7 with exact normative encoder/decoder semantics and real-crate test/benchmark numbers.

### Minor

6. **m1 — `catmull_rom_f64` endpoint FP overflow/drift at `u == 0.0` and `u == 1.0` (`src/camera.rs`) — FIXED**
   - **Defect:** Evaluating the cubic polynomial at `u == 0.0` or `u == 1.0` computed `0.0 * (2*p0 - 5*p1 + ...)` which could produce `NaN` for extreme finite positions (`1e308`) or 1-ULP endpoint drift.
   - **Fix:** Short-circuit exact `u == 0.0 => p1` and `u == 1.0 => p2` in `catmull_rom_f64`.
   - **Regression test:** `camera_wrap_angle_half_open_and_extreme_values`.

7. **m2 — `TimeRemap::sample` `-0.0` identity edge & 1-ULP segment overshoot (`src/remap.rs`) — FIXED**
   - **Defect:** `replay_tick.max(0.0)` on `-0.0` and unclamped `p0.source_tick + (p1.source_tick - p0.source_tick) * u` risked `-0.0` or 1-ULP overshoot above `p1.source_tick` breaking strict monotonicity at segment boundaries.
   - **Fix:** Identity returns `if replay_tick <= 0.0 { 0.0 } else { replay_tick }`; interior interpolation clamps to `.clamp(p0.source_tick, p1.source_tick)`.
   - **Regression test:** `time_remap_negative_zero_and_fp_monotonicity`.

8. **m3 — Parser edge test coverage gaps (`tests/replay_tests.rs`) — FIXED**
   - **Defect:** Existing tests did not explicitly exercise reordered sections, explicit `count == 0` optional sections, `NaN`/negative player health, `selected_slot == 9`, duplicate entity IDs in a frame, uppercase keys, or unused palette entries.
   - **Fix:** Added `parser_reordered_sections_empty_optionals_and_field_rejections`.

---

## 3. Deferred Items (with Reasons)

1. **D1 — Enforcing first-occurrence palette ordering on decode (Minor — Deferred):**
   - **Reason:** Matches `zc-save`'s design (encoder emits canonical first-occurrence order for byte determinism; decoder enforces valid key syntax, uniqueness, bounds, and zero unused entries). Rejecting reordered palettes would break compatibility with any future third-party/streaming encoder without any safety benefit. Documented clearly in `docs/guides/zc-replay.md` §5.5.
2. **D2 — `CameraTrack::from_keyframes` $O(n^2)$ worst-case on reverse-sorted input up to 65,536 keyframes (Minor — Deferred):**
   - **Reason:** `from_keyframes` calls `push()` which uses `Vec::insert` after binary search. Typical tracks have < 1,000 keyframes and are pushed in ascending tick order ($O(n)$). Optimizing via sort-and-dedup is a low-priority perf improvement, not a correctness or safety issue.
3. **D3 — Rejecting non-empty `edits` on checkpoint ticks (`F.tick == C.tick`) (Minor — Deferred):**
   - **Reason:** `Recorder::push_frame` and `Recorder::push_checkpoint` can be called in either order, and `viewer.rs` currently emits non-empty edits on checkpoint ticks 600, 1200, etc. Rejecting them would break existing callers; `seek` already excludes `F.tick == C.tick` cleanly and the guide now advises recorders to emit empty edits on checkpoint ticks.
4. **D4 — Incremental forward seek cursor / checkpoint caching (Enhancement — Deferred):**
   - **Reason:** Explicitly out of scope for `zc-replay` v1 (belongs in `zc-game`'s playback controller per guide §8). Single `seek(599)` takes `0.583 ms/op` in `--release`.
5. **D5 — `Recorder::new(0)` deferred validation until `finish()` (API — Deferred):**
   - **Reason:** `Recorder::new` is `pub const fn` and `recorder_validation_rejections` pins `Recorder::new(0)` failing on `finish()`. Changing the signature would be a breaking public API change.

---

## 4. Format / Byte-Change Decisions

- **Decision:** **Zero `ZCREP001` v1 wire-format byte changes.**
- **Rationale:** Every Critical, Major, and Minor defect found was either a seek-semantics bug (`C2`), missing validation of existing `ZCSAVE01` checkpoint payloads (`C1`, `M1`), floating-point spline/remap math edge (`M2`, `m1`, `m2`), or specification documentation gap (`M3`). None revealed wire-level ambiguity or unsafety in `ZCREP001` v1 framing, varints, palettes, or section layouts. All existing valid `.zcrep` v1 streams remain 100% byte-compatible.

---

## 5. Read-Only Viewer F6/F7 Wiring Gaps (`crates/zc-render/examples/viewer.rs`)

`viewer.rs` was **not modified** (read-only context). The following recording and playback gaps were identified and must be fixed when wiring `zc-game` / Replay Studio:

1. **Command-block and `/` command edits are never recorded (Critical in viewer):**
   - `step_play` pushes `ReplayFrame` inside the `for tick_index in 0..ticks` loop (`lines 562–604`), but `fire_command_block` runs *after* the loop (`lines 654–656`), and typed `/` commands (`run_command` -> `execute_parsed`, `lines 1193–1290`) run outside `step_play`. Block edits from `/setblock` and `/fill` mutate `self.world` without being recorded, causing permanent world divergence until the next checkpoint.
2. **Seed changes mid-recording (`R`, `Shift+R`, `B`, `G`) corrupt active recordings (Critical in viewer):**
   - `build_and_upload_world` (`lines 269–381`) replaces `self.world`, `self.sim`, and `self.entities` without stopping `self.recorder`, mixing frames from two different worlds/seeds into one replay (causing `WorldEditError::ChunkNotLoaded` on seek). Pressing `R`/`B`/`G` during playback also overwrites the playback world without exiting playback mode.
3. **F5 Save / F9 Load / F6 Record / F7 Playback mode collisions (Critical in viewer):**
   - `F9` (`load_from_disk`) during recording replaces `self.world` without stopping `self.recorder`; during playback it is overwritten on the next tick.
   - `F5` (`save_to_disk`) during playback overwrites `saves/world.zcsave` with the playback state (which has empty `command_store` and empty `entities` because `playback_seek` passes empty vecs to `apply_loaded_save`!).
   - `F6` and `F7` do not guard against each other: pressing `F7` while recording leaves `self.recorder` dangling; pressing `F6` while playing back records playback frames.
4. **Playback runs at uncapped render FPS and relights/remeshes the entire world every frame (Major in viewer):**
   - `RedrawRequested` (`lines 1823–1827`) increments `self.playback_tick += 1` every redraw (not paced to 20 TPS via `TickAccumulator`) and calls `playback_seek`, which calls `replay.seek(tick)` + `apply_loaded_save` (full `relight_chunks` + `renderer.clear_sections()` + full world remesh every frame).
5. **Melee damage & player health recording gaps (Major in viewer):**
   - Left-click `attack_entity()` (`lines 1459–1463`) mutates `self.entities` outside `step_play` (kills before the next tick lose their final hurt frame; clicks during playback still call `attack_entity()`).
   - Player death (`lines 509–514`) resets `player_health` to `20.0` before frame capture, and `playback_seek` (`line 1144`) clamps health to `1.0..=20.0`, so `health == 0.0` is never recorded or displayed.
6. **Redundant edits on checkpoint ticks & missing tick-0 frame (Minor in viewer):**
   - At ticks `600, 1200, ...`, `viewer.rs` (`lines 589–648`) records `edits[edits_start..]` in the frame *and* saves a checkpoint containing those same edits (bloating the replay; ignored on seek).
   - `self.record_tick += 1` runs before the first frame, so tick `0` has no delta frame (falling back to checkpoint entities without `EntityId`/`hurt_flash`).
7. **Day/night visual toggle (`T`) and `playback_seek` lighting target mismatch (Minor in viewer):**
   - `T` toggles `target_day_factor` without updating `day_ticks`; on `playback_seek`, `target_day_factor` is derived from checkpoint `meta.day_ticks` inside `apply_loaded_save` and is not updated after `line 1141` sets `self.day_ticks = state.day_ticks % 24_000`.
8. **Swallowed checkpoint errors & non-atomic replay write (Minor in viewer):**
   - `lines 641–647` silently ignore `save_world` and `push_checkpoint` errors; `toggle_recording` (`line 1044`) writes `saves/replay.zcrep` non-atomically (unlike `save_to_disk`'s `.tmp` + `rename`).

---

## 6. Verification Results

Toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1`, `rustfmt 1.11.0-stable`, `clippy 0.1.100`, edition `2021`, `#![forbid(unsafe_code)]`, zero external dependencies.

- **`cargo fmt --manifest-path crates/zc-replay/Cargo.toml --check`**: **PASS** (exit 0, 0 diffs)
- **`cargo clippy -p zc-replay --all-targets -- -W clippy::pedantic -D warnings`**: **PASS** (exit 0, 0 warnings)
- **`cargo test -p zc-replay`**: **PASS — 22 passed, 0 failed, 0 ignored**
  - Unit tests (`src/lib.rs`): `4 passed; 0 failed`
  - Integration tests (`tests/replay_tests.rs`): `17 passed; 0 failed` (including 10,000-iteration SplitMix64 mutation fuzzer)
  - Doc-tests (`src/lib.rs`): `1 passed; 0 failed`
- **`cargo run --release -p zc-replay --example bench_replay`** (5×5 chunks, 1,301 ticks, 3 entities, 1 edit/tick, 3 checkpoints, real `zc-save`/`zc-world`/`zc-registry`):
  - Total `.zcrep` size: **`249,076` bytes** (`191.45 B/tick`: `11,841` B checkpoints = `9.10 B/tick` + `237,235` B delta+header+cam/remap = `182.35 B/tick`)
  - `Replay::load` (200 iters, with full `zc_save::load_world` checkpoint validation): **`219.538 ms` total | `1.098 ms/op`** (`chk=0`)
  - `Replay::seek(599)` (200 iters, 599 deltas): **`116.600 ms` total | `0.583 ms/op`** (`chk=0x0000000000000000`)
