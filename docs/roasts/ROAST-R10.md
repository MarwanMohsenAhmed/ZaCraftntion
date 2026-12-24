# R10 Hostile Review Report: `zc-ui` (`ROAST-R10.md`)

- **Reviewer:** Neon
- **Scope:** Real `crates/zc-ui` compiled and tested against real `crates/zc-registry` (`124` built-in block states, `123` non-air), `docs/guides/zc-ui.md`, and read-only audit of `crates/zc-render/examples/viewer.rs`.
- **Constraints Verified:** Rust edition 2021 syntax only (no `let`-chains), `#![forbid(unsafe_code)]`, zero external crate dependencies beyond `zc-registry`, English only, `target/` deleted prior to packaging, nothing published or pushed.
- **Toolchain:** `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`.

---

## 1. Summary of Findings (`crates/zc-ui` & `docs/guides/zc-ui.md`)

| ID | Severity | Location | Issue | Status |
|----|----------|----------|-------|--------|
| **M1** | **Major** | `src/state.rs` (`draw_hud_*`) | Hostile/extreme `UiCtx` HUD values (`fps = f32::MAX`, `position = [1e300, -1e300, ...]`, long `command_input`, multiline `toast`, `u64::MAX` ticks) generated **6,704–7,883 out-of-bounds quads** extending 10,000+ px outside the viewport; `draw_hud_debug` pill width clamped to `vw` instead of `vw - dx` (overflowing right by `margin`), `draw_hud_recording` pill width was unclamped, and `draw_hud_playback` label `x` went negative on narrow viewports. | **Fixed** + regression test |
| **M2** | **Major** | `src/layout.rs`, `src/state.rs` (`draw_border`, `draw_hud_hearts`, `draw_inventory_grid`) | Hardcoded layout minimum floors (`.max(40.0)`, `.max(80.0)`, `.max(16.0)`, `.max(count * 10.0)`) and unclamped `draw_border` / heart `inner_w` / tile `tile_size` caused negative `x`/`y` coordinates and rectangles extending outside `[0, vw] × [0, vh]` on tiny/narrow viewports (`1×1`, `64×64`, `200×600`). Also hardened `InventoryLayout::cell_rect_for_index` and `hit_test_cell` with checked arithmetic. | **Fixed** + regression test |
| **M3** | **Major** | `src/state.rs` (`open_screen`) | `UiState::open_screen(Screen::Inventory)` did not reset `self.inventory_target_slot = None`. If the user selected a slot inside Inventory, closed Inventory, changed `ctx.selected_slot` in gameplay, and reopened Inventory, `inventory_target_slot(&ctx)` returned the stale slot instead of syncing to `ctx.selected_slot`. | **Fixed** + regression test |
| **M4** | **Major** | `src/font.rs` (`text_width`, `text_height`, `rasterize_text`) | Huge finite `scale` (`f32::MAX`) overflowed `text_width` and `text_height` to `f32::INFINITY` and caused `rasterize_text` to emit `DrawCmd::Rect` commands with non-finite `x`/`w`. | **Fixed** + regression test |
| **m1** | **Minor** | `src/state.rs` (`draw_inventory`, `draw_settings`, `draw_help`, `draw_button`) | Typing 64 chars into Inventory search at `320×240` emitted **308 out-of-bounds quads** past the search box and viewport; long custom block keys, settings labels (`Day Length: u64::MAX`), and narrow-viewport labels could similarly overflow containers. Fixed via `fit_single_line` / `push_bounded_text` (tail-preserving for search & command input). | **Fixed** + regression test |
| **m2** | **Minor** | `docs/guides/zc-ui.md` | Referenced the discardable `zc-registry` test double and 14 tests; did not reflect viewport-bounded clamping, single-line truncation, `open_screen(Inventory)` slot resync, or host viewer wiring invariants. | **Fixed** |

**Critical findings in `crates/zc-ui`:** None (`0`).

---

## 2. Clean Areas Verified (No Bugs Found)

- **State Machine Matrix (`6 screens × 11 keys + Click + MouseMove`):** All `Esc` paths verified (`None -> Pause`, `Pause -> None (Resume)`, `Inventory -> None (OpenScreen(None))`, `Settings -> Pause`, `Help -> Pause`, `Death -> Death (None)`). `Screen::Death` cannot be escaped by `Escape`, `Tab`, `Backspace`, characters, arrows, or outside clicks; only `Enter` or clicking the Respawn button emits `UiAction::Respawn`.
- **Layout vs Drawn Geometry & Hit-Test Drift:** Verified across `320×240`, `640×480`, `1280×720`, `1920×1080`, `2560×1080` (21:9), `3440×1440` (ultrawide), `5120×1440` (32:9), and `7680×4320` (8K). Every drawn button, `-`/`+` stepper, Back/Respawn button, visible inventory cell, and hotbar slot matches `compute_*_layout` within `< 1e-4` px, and clicking its drawn centre triggers the exact hover and action with zero drift.
- **Inventory Logic:** Air (`BlockStateId::AIR`) is strictly excluded and unpickable (verified on both air-only registry and real 124-state builtin registry). Non-ASCII Unicode and control chars are rejected; 64-char cap is enforced; selection and scroll clamp cleanly when filter shrinks; `Tab` toggles `'1'..='9'` between hotbar slot selection and search digits while `'0'` types into search in both modes.
- **Settings Exactness & Float Drift:** 1,000+ repeated round-trip steps across FOV (`60..=110` step `5`) and sensitivity (`0.5..=2.0` step `0.25`) produce **zero float drift** (bit-exact `to_bits()` equality because `5.0` and `0.25 = 2^-2` are exact in IEEE 754 `f32`), and stepping at min/max emits `UiAction::None`.
- **Font Integrity:** All `95` printable ASCII glyphs (`32..=126`) are pairwise distinct, fit within 5 columns (`0x1F`), and only `' '` is blank. `rasterize_text` run-merged output matches a naive 1×1 pixel rasterizer **pixel-for-pixel** (`1,234` lit pixels → `846` merged rects on full ASCII + `\n`/`\r\n` sample, zero duplicates/overlaps).
- **HUD Boundaries:** `health_to_half_hearts` handles `NaN`, `±Inf`, negative, `-0.0`, `0.0`, fractional `ceil`, `20.0`, and `> 20.0`/`f32::MAX` cleanly; `playback_fraction` handles `duration == 0` without division by zero and clamps `tick > duration` to `1.0`.

---

## 3. Draw-List Command Counts at `1920×1080` (Real `zc-registry`, 124 states / 123 non-air)

| Screen | Raw Commands | `Rect` | `Tile` | `Text` | After `expand_text` |
|--------|-------------:|-------:|-------:|-------:|--------------------:|
| `Screen::None` (all HUD extras ON) | 32 | 27 | 0 | 5 | 665 |
| `Screen::Pause` | 29 | 19 | 0 | 10 | 620 |
| `Screen::Inventory` (full 12×8 visible grid) | 231 | 123 | 96 | 12 | 645 |
| `Screen::Settings` | 31 | 20 | 0 | 11 | 479 |
| `Screen::Death` | 8 | 6 | 0 | 2 | 122 |
| `Screen::Help` (all 12 control lines) | 25 | 11 | 0 | 14 | 2,011 |

---

## 4. Read-Only Viewer Wiring Audit (`crates/zc-render/examples/viewer.rs`)

`viewer.rs` was **not modified** (read-only context). The following input-routing, state-sync, and gameplay-edge gaps must be fixed before owner gameplay testing locks the UI:

1. **Major — `UiAction::SelectSlot` is deferred to `pending_hotbar`, so `PickBlock` writes to the wrong slot (`viewer.rs:1338-1349`, `2165-2177`):** `SelectSlot(slot)` sets `self.pending_hotbar = Some(slot.min(8))`, which is only consumed inside `step_play()` — and `step_play()` does not run while `ui.screen != Screen::None`. Consequently, picking a block after pressing `1..=9` or clicking a hotbar slot in Inventory overwrites the *previous* `sim.player().selected_slot` instead of the slot highlighted in Inventory. **Fix:** Apply `sim.player_mut().selected_slot = slot.min(8)` immediately in `UiAction::SelectSlot`.
2. **Major — 3D camera drifts while Pause/Inventory/Death is open (`viewer.rs:2165-2186`):** In `RedrawRequested`, `if self.play_mode && self.ui.screen == Screen::None { ... } else { self.camera.apply_input(&self.input, dt); }` falls into the `else` branch whenever a menu is open in play mode. Because held `self.input` keys are not cleared on menu open and key releases are swallowed at line 1903, the camera flies away in the background while paused. **Fix:** Gate `camera.apply_input` on `!self.play_mode && self.ui.screen == Screen::None` and clear `self.play_keys` and `self.input` whenever opening any menu.
3. **Major — Stuck movement keys on menu open (`viewer.rs:550`, `1903-1929`, `1933-1953`):** `WindowEvent::KeyboardInput` returns early on `!pressed` when `ui.screen != Screen::None`, swallowing key-up events for any movement key held when `Esc`, `E`, or Death triggered. **Fix:** Clear `self.play_keys = PlayKeys::default()`, `self.input = CameraInput::default()`, `self.break_held = false`, `self.place_held = false` on every transition into a non-`None` screen.
4. **Major — `Esc` in play mode when uncaptured exits the app instead of opening Pause (`viewer.rs:1933-1945`):** After closing Inventory (`Esc`) or Alt-Tabbing (`Focused(false)`), `self.captured` is `false`. Pressing `Esc` hits `else { event_loop.exit(); }` and immediately quits instead of opening `Screen::Pause`. **Fix:** In `play_mode`, `Esc` from `Screen::None` should always open `Screen::Pause` (via `self.ui.open_screen(Screen::Pause)`), reserving quit for the Pause menu's Quit button.
5. **Major — Direct mutation of `self.ui.screen` bypasses `UiState::open_screen` (`viewer.rs:550`, `1936`, `1947`):** Setting `self.ui.screen = Screen::Death / Pause / Inventory` skips `open_screen(...)` resets (`death_hovered`, `pause_selected`, `inventory_selected`, `inventory_scroll_row`, `inventory_target_slot`, `inventory_search_digits`). **Fix:** Always call `self.ui.open_screen(...)`.
6. **Major — `MouseWheel` leaks to hotbar/camera while menus are open (`viewer.rs:1782-1798`):** `WindowEvent::MouseWheel` does not check `self.ui.screen != Screen::None`, so scrolling while Pause/Settings/Inventory/Death is open mutates `pending_hotbar` or free-camera speed. **Fix:** Return early from `MouseWheel` when `self.ui.screen != Screen::None`.
7. **Major — Death while `command_input` or `seeds.is_editing()` is open blocks Respawn (`viewer.rs:547-551`, `1801-1903`):** If a zombie kills the player while typing a `/` command or seed, `command_input` / `seeds.is_editing()` takes priority over `ui.screen == Screen::Death` in `KeyboardInput`, so pressing `Enter` submits a command instead of respawning. Also, during replay playback, `playback_seek` clamps `self.player_health = player.health.clamp(1.0, 20.0)` (`viewer.rs:1203`), masking recorded death frames (`health = 0.0`) as 1 half-heart. **Fix:** Cancel `command_input` and `seeds` edit on death, and remove the `1.0` lower clamp in `playback_seek` (use `clamp(0.0, 20.0)`).
8. **Minor — Cursor capture desync on Resume/Close (`viewer.rs:1308-1311`), unmapped hotbar tiles (`viewer.rs:458-470`), and `toast: None` (`viewer.rs:1261`, `1304`):** `handle_ui_event` uncaptures when opening a menu but never re-captures on `Resume`/`Respawn`/`OpenScreen(None)`; `hotbar_hud()` maps only 10 hardcoded blocks (other blocks picked from Inventory render as `MISSING` in the viewer hotbar); `toast` is never populated. **Coordinate scale note:** Both `viewport_size()` (`window.inner_size()`) and `WindowEvent::CursorMoved` use physical pixels in `winit`, so pointer hit-testing and `build_ui_vertices` NDC conversion are consistent (no physical/logical mismatch), though `cursor_pos` defaults to `(0.0, 0.0)` before the first `CursorMoved`.

---

## 5. Deferred Items (with Reasons)

| ID | Severity | Item | Reason Deferred |
|----|----------|------|-----------------|
| **D1** | Minor | `UiState::screen` is `pub` (`pub screen: Screen`) | Making it private is a breaking public API change (`docs/guides/zc-ui.md` §9) and breaks existing doc-test/tests. Addressed by documenting `open_screen` contract for hosts. |
| **D2** | Minor | `Settings` and `Help` always return to `Screen::Pause` on `Esc`/`Back` | Matches locked test contract (`ui_tests.rs`); Pause is the only in-UI entry point. Return-screen stack is post-R10 polish. |
| **D3** | Minor | `UiSettings::clamped()` leaves `day_length_ticks` unclamped | Existing test (`settings_non_finite_values_clamp_safely_without_panicking`) exercises stepping from out-of-range `day_length_ticks` (`999_999` → `72_000`), and custom values may come from commands/config; host guards `.max(1)`. |
| **D4** | Minor | Mouse-wheel / scrollbar drag in Inventory (`UiEvent::Scroll`) | Explicitly listed as a non-goal/extension in `docs/guides/zc-ui.md` §1 & §8; adding a variant alters `UiEvent` (pinned at 12 bytes). |
| **D5** | Minor | Non-ASCII search characters dropped in Inventory | By design for ASCII-only `zc:*` keys and 5×7 ASCII bitmap font. |
| **D6** | Major/Minor | All 8 `viewer.rs` input-routing/sync gaps (§4) | `viewer.rs` is read-only context in this R10 roast; handed off with exact line numbers and fixes. |

---

## 6. Exact Verification Results

All checks run against real `crates/zc-registry` (124 built-in states) after all fixes:

1. **`cargo fmt --all -- --check`** — **PASS** (exit code `0`, 0 formatting diffs).
2. **`cargo clippy -p zc-ui --no-deps --all-targets -- -D warnings -W clippy::pedantic`** — **PASS** (exit code `0`, 0 warnings, 0 errors).
3. **`cargo test -p zc-ui`** — **PASS** (exit code `0`, **21 passed, 0 failed, 0 ignored**):
   - Unit tests (`src/lib.rs`): `0 passed; 0 failed; 0 ignored`
   - Integration tests (`tests/ui_tests.rs`): `13 passed; 0 failed; 0 ignored`
   - Integration tests (`tests/roast_r10_tests.rs`): `7 passed; 0 failed; 0 ignored`
   - Doc-tests (`zc_ui`): `1 passed; 0 failed; 0 ignored`

---

## 7. Package Notes

- Deliverable archive: `zacraftntion-r10-roast-fixed.zip` containing `crates/zc-ui/`, `docs/guides/zc-ui.md`, and `ROAST-R10.md` (with `target/` deleted and temporary workspace `Cargo.toml` excluded).
- Exact archive byte size and SHA-256 digest are computed on the finalized zip file and reported in the accompanying delivery summary.
