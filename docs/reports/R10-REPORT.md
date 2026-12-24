# R10 Stage Report: `zc-ui`

## 1. Summary

Built new pure-logic UI crate `crates/zc-ui` strictly from the provided dependency guides (`docs/guides/zc-registry.md`, `docs/guides/zc-render.md`, `docs/guides/zc-sim.md`, `docs/ARCHITECTURE.md`) using a discardable, labelled `zc-registry` test double for local compilation and testing (excluded from the deliverable zip).

- **Dependencies:** `zc-registry` only; zero external dependencies (`std` only).
- **Edition & safety:** Rust edition 2021 syntax only (zero `let`-chains), `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`, English.
- **No GPU/window/input/OS dependencies:** `wasm32`-ready. No GPU, FPS, or owner-hardware claims are made.

## 2. Screens & State Machine

`UiState { pub screen: Screen }` implements a deterministic state machine over `UiEvent` (`Key(UiKey)`, `Click { x, y }`, `MouseMove { x, y }`):

| Screen | Purpose & Controls |
|---|---|
| `Screen::None` | In-game HUD extras only (no crosshair/hotbar): 10-heart health row (half-heart resolution via `health_to_half_hearts`), toggleable debug line (`FPS`, `XYZ`, `Seed`, `Day`), recording indicator (red dot + `REC <n>t`), playback progress bar (clamped fraction + `PLAY tick/duration`), command input prompt (`> <cmd>_`), and toast banner. `Esc` opens `Pause`. |
| `Screen::Pause` | 9 items (`Resume`, `Save (F5)`, `Load (F9)`, `Record: ON/OFF`, `Playback: ON/OFF`, `Inventory`, `Settings`, `Help`, `Quit`). Dim background, highlighted selection, `Up`/`Down`/`Tab` wrap navigation, `Enter`, `Esc` resume, mouse hover & click. |
| `Screen::Inventory` | Creative palette over all non-air `Registry` states in ascending `BlockStateId` order. Caller-supplied `tile_for_state` closure emits `DrawCmd::Tile`. Case-insensitive substring search filter on `BlockDef::key`, arrow navigation with automatic row scrolling & scrollbar, `Enter`/click emits `PickBlock { state }`, `1..=9` (or hotbar strip click) selects target slot (`SelectSlot(0..=8)`), `Tab` toggles digit-search mode, `Esc` closes. Empty filter result is safe. |
| `Screen::Settings` | 3 clamped settings + `Back`: FOV `60..=110` step `5`, Sensitivity `0.5..=2.0` step `0.25`, Day Length presets `[6_000, 12_000, 24_000, 48_000, 72_000]`. `Left`/`Right` and mouse `-`/`+` buttons emit typed actions only on actual value change; non-finite values clamp safely. `Esc`/`Back` returns to `Pause`. |
| `Screen::Death` | Red-tinted overlay, `"You died"` heading, `"Respawn"` button. `Enter` or button click emits `UiAction::Respawn` and returns to `Screen::None`. `Esc` is ignored. |
| `Screen::Help` | Centered panel listing 12 static control lines (`HELP_LINES`) and `"Back"` button. `Esc`, `Enter`, or click `"Back"` returns to `Screen::Pause`. |

## 3. Typed `UiAction` Variants

- `None`, `Resume`, `Save`, `Load`, `ToggleRecord`, `TogglePlayback`, `Quit`, `Respawn`
- `PickBlock { state: BlockStateId }`
- `SelectSlot(u8)` (0-based `0..=8` hotbar target slot chosen via `1..=9` or inventory slot click)
- `SetFov(f32)`, `SetSensitivity(f32)`, `SetDayLength(u64)`
- `OpenScreen(Screen)`

## 4. Embedded 5×7 Bitmap Font & Layout Rules

- **Font (`src/font.rs`):** 95 printable ASCII glyphs (`32..=126`, 5×7 pixels, `665` bytes in static memory); any other `char` maps to `'?'`.
- **Width (`text_width`):** Exact `(n * 6 - 1) as f32 * scale` for `n > 0` chars on a line (max across `'\n'` lines, `'\r'` ignored; `0.0` for empty or non-positive/non-finite scale).
- **Run-merging (`expand_text`, `expand_text_into`, `rasterize_text`):** Merges contiguous lit horizontal pixels per glyph row into single `DrawCmd::Rect` quads while preserving `DrawCmd::Rect` and `DrawCmd::Tile` in exact painter's order (zero `DrawCmd::Text` in output).
- **Shared deterministic layout (`src/layout.rs`):** `ui_scale(vw, vh)` maps viewports to integer scale `1.0..=6.0` (`0.0` at `0×0`). Every screen's `compute_*_layout` function is shared identically by `draw` and `handle(Click | MouseMove)`, with `safe_clamp` preventing any panic across `0×0`, `1×1`, `320×240`, `1280×720`, and `7680×4320` (8K).

## 5. Exact Verification Results

Environment: Linux sandbox VM, `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)`, tested against the labelled discardable `zc-registry` test double.

| Command | Result |
|---|---|
| `cargo fmt -p zc-ui -- --check` | **PASS** (exit 0, 0 diffs) |
| `cargo clippy -p zc-ui --no-deps --all-targets -- -D warnings -W clippy::pedantic` | **PASS** (exit 0, 0 warnings) |
| `cargo test -p zc-ui` | **PASS** (exit 0: `0` unit + `13` integration + `1` doc-test = **14 passed, 0 failed, 0 ignored**) |

Let-chain scan across `crates/zc-ui/**/*.rs`: **0** occurrences. `unsafe` usage: forbidden via `#![forbid(unsafe_code)]`.

## 6. Deferred Items

- Mouse-wheel scroll events and draggable scrollbar thumb (inventory scrolling currently uses arrow keys).
- Non-ASCII / Unicode font glyphs and text truncation ellipses on very narrow viewports.
- Live viewer wiring (`winit` event translation, 2D quad/tile GPU pass in `zc-render` / `zc-game`).
- Full workspace integration verification against the real `crates/zc-registry` (to be run by Muse upon integration).

## 7. Deliverable Archive

- File: `zacraftntion-r10-ui.zip` (contains `crates/zc-ui`, `docs/guides/zc-ui.md`, `docs/design/R10-UI-DESIGN.md`, and `R10-REPORT.md`; `target/` deleted; discardable `zc-registry` test double excluded).
- Note: Exact archive byte size and SHA-256 digest of the final `zacraftntion-r10-ui.zip` are computed directly from the packaged file and reported in the delivery message (cannot be embedded inside the zip itself without circular hashing).
