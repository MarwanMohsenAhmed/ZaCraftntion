# Library Guide: `zc-ui`

## 1. Purpose and Non-Goals

`zc-ui` is the pure-logic UI state machine, deterministic layout engine, embedded 5×7 bitmap font, and renderer-agnostic draw-list crate for ZaCraftntion (R10). It owns:
- Renderer-agnostic 2D draw commands (`DrawCmd::Rect`, `DrawCmd::Tile`, `DrawCmd::Text`) and shared `LayoutRect` geometry.
- Embedded 5×7 monochrome bitmap font (`ASCII 32..=126`, unknown char → `'?'`), exact `text_width` / `text_height`, and horizontal run-merged quad expansion (`expand_text`, `expand_text_into`, `rasterize_text`).
- Screen state machine (`UiState`, `Screen = None | Pause | Inventory | Settings | Death | Help`) over abstract `UiEvent` (`Key`, `Click`, `MouseMove`) returning typed `UiAction`.
- Pause menu (9 items, keyboard wrap + mouse hover/click), creative block inventory (all non-air `Registry` states with caller tile closure, case-insensitive search filter, arrow navigation, row scrolling, number-key hotbar target slot `1..=9`, `Tab` digit-search toggle), settings (clamped FOV `60..=110` step `5`, sensitivity `0.5..=2.0` step `0.25`, day-length presets), death respawn screen, and static controls help screen.
- In-game HUD extras (`Screen::None`): 10-heart health row (half-heart resolution), toggleable debug line (FPS/XYZ/seed/day), recording indicator (red dot + ticks), playback progress bar (clamped fraction + tick/duration), command input prompt, and toast banner.
- Pure deterministic layout functions shared identically by drawing and pointer hit-testing.

`zc-ui` deliberately does **not** own:
- Windowing, OS input polling, or cursor grab (`winit` / `zc-game`).
- GPU pipelines, vertex upload, texture atlases, or quad rendering (`zc-render` / viewer).
- Crosshair or hotbar rendering (already rendered by the viewer / `zc-render` — deliberately not redrawn by `zc-ui`).
- World mutation, simulation ticks, saving/loading, replay recording/playback, or command execution (`zc-sim`, `zc-save`, `zc-replay`, `zc-commands`, `zc-game`).
- Unicode/TrueType font shaping, rich-text wrapping, or mouse-wheel scroll events (deferred to later stages).

## 2. Dependencies

- Internal crate dependencies:
  - `zc-registry` — reads `BlockStateId` and `Registry` (`iter()`, `BlockDef::key`) for creative inventory population.
- External crate dependencies: **none** (`std` only, including dev/tests).
- Platform portability: zero GPU, window, input, filesystem, thread, or OS dependencies; compiles cleanly for native and `wasm32`.
- Safety & lints: `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`, Rust edition 2021 syntax only (no `let`-chains), zero warnings under `cargo clippy --no-deps --all-targets -- -D warnings -W clippy::pedantic`.

## 3. Concepts and Invariants

- **Coordinate system:** Top-left origin `(0.0, 0.0)`, `+x` right, `+y` down, in viewport pixels (`f32`).
- **Single-source layout contract:** Every screen computes its geometry via a pure function (`compute_pause_layout`, `compute_inventory_layout`, `compute_settings_layout`, `compute_death_layout`, `compute_help_layout`, `compute_hud_layout`). Both `UiState::draw` and `UiState::handle(Click | MouseMove)` call the exact same function, guaranteeing zero drift between visual rectangles and hit targets.
- **Deterministic scaling:** `ui_scale(vw, vh)` returns `0.0` when `vw == 0 || vh == 0`, else `((min(vw, vh) as f32) / 360.0).floor().clamp(1.0, 6.0)`.
- **Embedded 5×7 font contract:**
  - Covers printable ASCII `32..=126` (`95` glyphs); any other `char` maps deterministically to `'?'`.
  - Exact single-line width for `n > 0` chars: `(n * 6 - 1) as f32 * scale` (`5` px glyph + `1` px gap, no trailing gap). Multi-line width returns the maximum line width across `'\n'`-separated lines (`'\r'` ignored).
  - `rasterize_text` merges consecutive lit horizontal pixels per glyph row into a single `DrawCmd::Rect`, keeping typical lines in the tens of quads rather than hundreds or thousands.
  - `expand_text` preserves all `DrawCmd::Rect` and `DrawCmd::Tile` commands in exact painter's order and emits zero `DrawCmd::Text` entries.
- **Inventory determinism:** Entries iterate `registry.iter()` in strictly ascending `BlockStateId` order, skipping `id.is_air()`. Filtering is case-insensitive ASCII substring matching on `BlockDef::key`.
- **No-panic guarantee:** Zero panics on degenerate (`0×0`, `1×1`), tiny (`320×240`), or huge (`7680×4320` 8K) viewports, non-finite pointer/settings/HUD floats (`NaN`, `±Inf`), empty registries, or empty filter results.

## 4. Public API Reference

### Draw List (`draw`)
```rust
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCmd {
    Rect { x: f32, y: f32, w: f32, h: f32, color: [f32; 4] },
    Tile { x: f32, y: f32, size: f32, tile_id: u16 },
    Text { x: f32, y: f32, scale: f32, text: String, color: [f32; 4] },
}

#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct LayoutRect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
impl LayoutRect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self;
    pub fn contains(self, px: f32, py: f32) -> bool;
    pub fn center(self) -> (f32, f32);
    pub const fn to_draw_cmd(self, color: [f32; 4]) -> DrawCmd;
}

pub fn expand_text(cmds: &[DrawCmd]) -> Vec<DrawCmd>;
pub fn expand_text_into(cmds: &[DrawCmd], out: &mut Vec<DrawCmd>);
```

### Embedded 5×7 Bitmap Font (`font`)
```rust
pub const FONT_GLYPH_WIDTH: u32 = 5;
pub const FONT_GLYPH_HEIGHT: u32 = 7;
pub const FONT_CHAR_ADVANCE: u32 = 6;
pub const FONT_LINE_HEIGHT: u32 = 8;
pub const FONT_FIRST_ASCII: u8 = 32;
pub const FONT_LAST_ASCII: u8 = 126;
pub const FONT_GLYPH_COUNT: usize = 95;

pub const fn glyph_bitmap(ch: char) -> [u8; 7];
pub fn text_width(text: &str, scale: f32) -> f32;
pub fn text_height(scale: f32) -> f32;
pub fn rasterize_text(x: f32, y: f32, scale: f32, text: &str, color: [f32; 4], out: &mut Vec<DrawCmd>);
```

### Screens, Events, Actions, Settings, Context (`types`)
```rust
pub const HOTBAR_SLOTS: usize = 9;
pub const HEART_COUNT: usize = 10;
pub const DEFAULT_MAX_HEALTH: f32 = 20.0;
pub const FOV_MIN: f32 = 60.0;
pub const FOV_MAX: f32 = 110.0;
pub const FOV_STEP: f32 = 5.0;
pub const DEFAULT_FOV: f32 = 75.0;
pub const SENSITIVITY_MIN: f32 = 0.5;
pub const SENSITIVITY_MAX: f32 = 2.0;
pub const SENSITIVITY_STEP: f32 = 0.25;
pub const DEFAULT_SENSITIVITY: f32 = 1.0;
pub const DAY_LENGTH_PRESETS: [u64; 5] = [6_000, 12_000, 24_000, 48_000, 72_000];
pub const DEFAULT_DAY_LENGTH: u64 = 24_000;
pub const MAX_SEARCH_CHARS: usize = 64;
pub const HELP_LINES: [&str; 12];

pub enum Screen { None, Pause, Inventory, Settings, Death, Help }
pub enum UiKey { Up, Down, Left, Right, Enter, Escape, Tab, Char(char), Backspace }
pub enum UiEvent { Key(UiKey), Click { x: f32, y: f32 }, MouseMove { x: f32, y: f32 } }
pub enum UiAction {
    None, Resume, Save, Load, ToggleRecord, TogglePlayback, Quit, Respawn,
    PickBlock { state: BlockStateId }, SelectSlot(u8),
    SetFov(f32), SetSensitivity(f32), SetDayLength(u64), OpenScreen(Screen),
}

pub enum PauseItem { Resume, Save, Load, ToggleRecord, TogglePlayback, Inventory, Settings, Help, Quit }
impl PauseItem {
    pub const ALL: [Self; 9];
    pub const fn label(self, recording: bool, playback: bool) -> &'static str;
}

pub enum SettingsRow { Fov, Sensitivity, DayLength, Back }
impl SettingsRow { pub const ALL: [Self; 4]; }

pub struct UiSettings { pub fov_deg: f32, pub sensitivity: f32, pub day_length_ticks: u64 }
impl UiSettings { pub fn clamped(self) -> Self; }

pub struct UiCtx<'a> {
    pub viewport_width: u32,
    pub viewport_height: u32,
    pub registry: &'a Registry,
    pub tile_for_state: &'a dyn Fn(BlockStateId) -> u16,
    pub hotbar: [BlockStateId; HOTBAR_SLOTS],
    pub selected_slot: u8,
    pub health: f32,
    pub settings: UiSettings,
    pub show_debug: bool,
    pub recording: bool,
    pub record_ticks: u64,
    pub playback: bool,
    pub playback_tick: u64,
    pub playback_duration: u64,
    pub fps: f32,
    pub position: [f64; 3],
    pub seed: u64,
    pub day_ticks: u64,
    pub command_input: Option<&'a str>,
    pub toast: Option<&'a str>,
}
impl<'a> UiCtx<'a> {
    pub fn new(viewport_width: u32, viewport_height: u32, registry: &'a Registry, tile_for_state: &'a dyn Fn(BlockStateId) -> u16) -> Self;
}
```

### Pure Layout Functions (`layout`)
```rust
pub fn ui_scale(viewport_width: u32, viewport_height: u32) -> f32;
pub fn compute_pause_layout(viewport_width: u32, viewport_height: u32) -> PauseLayout;
pub fn compute_inventory_layout(viewport_width: u32, viewport_height: u32, filtered_count: usize, scroll_row: usize) -> InventoryLayout;
pub fn compute_settings_layout(viewport_width: u32, viewport_height: u32) -> SettingsLayout;
pub fn compute_death_layout(viewport_width: u32, viewport_height: u32) -> DeathLayout;
pub fn compute_help_layout(viewport_width: u32, viewport_height: u32) -> HelpLayout;
pub fn compute_hud_layout(viewport_width: u32, viewport_height: u32) -> HudLayout;

impl InventoryLayout {
    pub fn cell_rect(&self, visible_row: usize, col: usize) -> Option<LayoutRect>;
    pub fn cell_rect_for_index(&self, filtered_index: usize) -> Option<LayoutRect>;
    pub fn hit_test_cell(&self, px: f32, py: f32, filtered_count: usize) -> Option<usize>;
    pub fn hit_test_hotbar_slot(&self, px: f32, py: f32) -> Option<u8>;
}
```

### State Machine & HUD Helpers (`state`)
```rust
pub fn health_to_half_hearts(health: f32) -> u8;
pub fn playback_fraction(tick: u64, duration: u64) -> f32;

pub struct UiState { pub screen: Screen, /* private */ }
impl UiState {
    pub fn new() -> Self;
    pub fn open_screen(&mut self, screen: Screen);
    pub const fn pause_selected(&self) -> usize;
    pub const fn settings_selected(&self) -> usize;
    pub fn inventory_search(&self) -> &str;
    pub const fn inventory_selected(&self) -> usize;
    pub const fn inventory_scroll_row(&self) -> usize;
    pub fn inventory_target_slot(&self, ctx: &UiCtx<'_>) -> u8;
    pub const fn inventory_search_digits(&self) -> bool;
    pub fn filtered_inventory_entries<'a>(&self, registry: &'a Registry) -> Vec<(BlockStateId, &'a str)>;
    pub fn handle(&mut self, event: UiEvent, ctx: &UiCtx<'_>) -> UiAction;
    pub fn draw(&self, ctx: &UiCtx<'_>, out: &mut Vec<DrawCmd>);
}
```

### Usage Example
```rust
use zc_registry::Registry;
use zc_ui::{expand_text_into, Screen, UiCtx, UiEvent, UiKey, UiState};

let reg = Registry::builtin();
let tile_fn = |id: zc_registry::BlockStateId| id.get();
let ctx = UiCtx::new(1280, 720, &reg, &tile_fn);

let mut ui = UiState::new();
let _action = ui.handle(UiEvent::Key(UiKey::Escape), &ctx);
assert_eq!(ui.screen, Screen::Pause);

let mut raw_cmds = Vec::new();
let mut expanded = Vec::new();
ui.draw(&ctx, &mut raw_cmds);
expand_text_into(&raw_cmds, &mut expanded);
```

## 5. Data Layout and Memory

Measured and test-pinned sizes on `x86_64` Linux (`rustc 1.100.1`):
- `Screen`, `PauseItem`, `SettingsRow`: **1 byte** each.
- `UiKey`: **4 bytes** (niche-optimized around `char`).
- `UiEvent`: **12 bytes**.
- `LayoutRect`, `UiSettings`, `UiAction`: **16 bytes** each.
- Embedded 5×7 font table `GLYPHS`: `95 × 7 = 665` bytes in static read-only memory (`RODATA`).
- **Hot-path allocation behaviour:** Callers should retain and `.clear()` two `Vec<DrawCmd>` buffers across frames (one passed to `UiState::draw`, one passed to `expand_text_into`) to avoid steady-state buffer reallocations. `DrawCmd::Text` owns a `String`; on HUD-only frames with no debug/recording/playback/command/toast text, `UiState::draw` performs zero heap allocations.

## 6. Errors and Edge Cases

- **No runtime errors or panics:** No public function returns `Result` or panics on runtime input.
- **Degenerate & extreme viewports:** `0×0` emits zero draw commands and rejects all hit-tests (`valid == false`). All viewports from `1×1` through `320×240`, `1280×720`, ultrawide (`2560×1080`, `3440×1440`, `5120×1440`), and `7680×4320` (8K) clamp layout rectangles and drawn quads strictly within `[0, vw] × [0, vh]` with finite, non-negative widths and heights.
- **Non-finite & extreme floats:** `NaN` / `±Inf` in pointer coordinates return `false` from `LayoutRect::contains`; non-finite `health` renders 0 hearts; non-finite `settings` fall back to defaults before stepping; non-finite `fps` / `position` sanitize to `0` / `0.0` and extreme finite values (`>= 1e9`) format compactly in scientific notation; non-finite, `<= 0.0`, or `f32`-overflowing text scales (`f32::MAX`) return `0.0` width/height and emit zero quads.
- **Single-line text clamping & sanitization:** `DrawCmd::Text` emitted by `UiState::draw` (HUD debug/recording/playback/command/toast, inventory search/footer, settings labels, help lines, buttons, and titles) sanitizes embedded `\r`/`\n` into single-line text and truncates with `...` whenever rendered width would exceed its container or viewport bounds (tail-preserving for search and command input so typed characters remain visible).
- **Inventory target slot sync:** `UiState::open_screen(Screen::Inventory)` resets the transient target-slot override so reopening Inventory always syncs to `ctx.selected_slot.min(8)`, while preserving slot selection across searches and picks within an open Inventory session.
- **Empty inventory filter:** Arrow keys, `Enter`, clicks, mouse moves, and `draw` are safe no-ops when zero blocks match the search query.
- **Playback duration 0:** `playback_fraction(tick, 0)` returns `0.0` (no division by zero); `tick > duration` clamps to `1.0`.

## 7. Testing

Integration test suites in `crates/zc-ui/tests/ui_tests.rs` (14 tests) and `crates/zc-ui/tests/roast_r10_tests.rs` (7 hostile-review regression tests) plus 1 crate doc-test = **22 tests**, all passing against the real `zc-registry` (124 built-in block states, 123 non-air):
1. `font_width_exact_and_edge_cases` — verifies exact `(n * 6 - 1) * scale` width, multi-line max width, height, and zero/negative/NaN scale.
2. `font_unknown_char_maps_to_question_mark_and_all_ascii_valid` — verifies non-ASCII and control chars map to `'?'`, space is blank, and all 95 ASCII `32..=126` glyphs fit within 5 columns.
3. `font_run_merge_count_bound_and_determinism` — verifies horizontal run-merging strictly beats naive per-pixel counts (`< 250` rects for a 25-char line), merges `"-----"` to 5 rects, and `expand_text` is deterministic while preserving `Rect`/`Tile` order.
4. `pause_keyboard_wrap_navigation_hover_and_click_actions` — verifies Up/Down wrap, Tab advance, Esc resume, mouse hover, and clicking the centre of every pause item yields its exact `UiAction`.
5. `inventory_filter_pick_slot_keys_scroll_and_empty_filter_safe` — verifies air exclusion, `1..=9` slot keys, hotbar click, cell click picking exact `BlockStateId`, case-insensitive filter, arrow + Enter pick, empty filter safety, scroll clamping at `320×240`, and Esc close.
6. `inventory_tab_enables_digit_search_and_tile_closure_is_used` — verifies `Tab` digit-search mode (`"level_7"` → `"zc:water_level_7"`) and caller `tile_for_state` closure output in `DrawCmd::Tile`.
7. `settings_clamps_and_emits_actions` — verifies FOV (`60..=110` step `5`), sensitivity (`0.5..=2.0` step `0.25`), day-length presets, boundary clamping, mouse `-`/`+` clicks, and Back button.
8. `settings_non_finite_values_clamp_safely_without_panicking` — verifies `NaN`/`Inf` settings and out-of-range day lengths recover safely.
9. `death_respawn_and_help_navigation` — verifies Death ignores Esc, respawns on Enter/click, Help draws all 12 `HELP_LINES`, and Back returns to Pause.
10. `hud_hearts_20_13_1_0_playback_bar_recording_debug_command_toast` — verifies exact full/half/empty hearts for `20/13/1/0` health, playback bar fill width at `25%`, recording red dot + label, debug line, command prompt, and toast banner.
11. `draw_list_snapshot_counts_all_screens_at_1280x720` — verifies rect/tile/text command count ranges and expanded draw-list validity for all 6 screens at `1280×720`.
12. `no_panics_on_zero_tiny_and_8k_viewports` — verifies all 6 screens across `0×0`, `1×1`, `320×240`, `1280×720`, and `7680×4320` with NaN/out-of-bounds pointer events and key presses.
13. `expand_text_into_reuses_buffer_and_type_sizes_pinned` — verifies zero-reallocation buffer reuse in `expand_text_into` and pins `size_of` for public types.
14. Crate doc-test in `crates/zc-ui/src/lib.rs` — verifies Pause open, `draw`, and `expand_text`.
15. `roast_r10_tests::state_machine_full_screen_by_event_matrix` — full screen × event matrix, all `Esc` paths, Death non-escapability, and Settings/Help return targets.
16. `roast_r10_tests::layout_vs_drawn_geometry_hit_test_zero_drift_across_viewports` — verifies drawn `DrawCmd::Rect` geometry matches layout and clicks every button/stepper/cell/hotbar centre across `320×240`, `640×480`, `1280×720`, `1920×1080`, `2560×1080`, `3440×1440`, `5120×1440`, and `7680×4320`.
17. `roast_r10_tests::inventory_edge_cases_filter_unicode_cap_shrink_scroll_air_target_slot` — air-only registry, unicode/control rejection, 64-char cap, filter shrink clamping, in-session target-slot persistence, and `open_screen(Inventory)` slot resync.
18. `roast_r10_tests::settings_clamp_step_exactness_float_drift_and_action_only_on_change` — 1,000+ round-trip FOV/sensitivity steps with zero float drift and `UiAction::None` at bounds.
19. `roast_r10_tests::font_all_95_glyphs_distinct_run_merge_exact_vs_naive_and_overflow_safe` — pairwise distinctness of all 95 glyphs, pixel-exact equivalence of run-merged vs naive rasterization, and `f32::MAX` overflow safety.
20. `roast_r10_tests::hud_boundary_values_and_hostile_ctx_strict_viewport_bounds` — health/playback boundaries and strict `[0, vw] × [0, vh]` bounds across `1×1`..`7680×4320` under hostile `UiCtx`.
21. `roast_r10_tests::performance_1080p_draw_list_counts_bounded` — pins bounded raw and expanded draw-list command counts at `1920×1080` across all 6 screens (full 96-tile creative inventory = 231 raw / 645 expanded).
22. `pause_focus_restores_subscreen_item_on_return` — returning from Settings/Help restores pause focus to the item that opened it (6/7); entering pause from gameplay starts on Resume.

## 8. Known Limits and Extension Points

- **ASCII-only 5×7 font:** Non-ASCII characters render as `'?'`. Future localization can swap or extend `font.rs` without changing `DrawCmd::Text`.
- **No mouse-wheel or drag-scrollbar events:** `UiEvent` currently carries `Key`, `Click`, and `MouseMove`; inventory scrolling is driven by arrow-key navigation across rows. Adding `UiEvent::Scroll { delta_y: f32 }` is a clean future extension.
- **Single-line text truncation:** Long block keys, search queries, debug lines, command buffers, and toasts are sanitized to a single line and truncated with `...` to fit their container and viewport bounds (no multi-line word wrapping).
- **Viewer integration seam (`zc-render` / `zc-game`):** The host translates `winit` keys/clicks (in physical pixels matching `viewport_width`/`viewport_height`) to `UiEvent`, applies returned `UiAction` values to `Sim` / `Camera` / `Renderer` / `Replay`, calls `UiState::draw`, expands text via `expand_text_into`, and batches solid `DrawCmd::Rect` quads + `DrawCmd::Tile` atlas quads in a 2D overlay pass after the 3D world pass. Host callers MUST: (1) transition screens via `UiState::open_screen(...)` rather than mutating `ui.screen` directly, (2) clear held movement keys and block `MouseWheel` / camera updates while `ui.screen != Screen::None`, (3) apply `UiAction::SelectSlot(slot)` immediately to the player's `selected_slot` so subsequent `UiAction::PickBlock` actions write to the highlighted slot, and (4) keep cursor capture synchronized when opening and closing menus.

## 9. Versioning

- **Breaking changes:** Renaming or removing `Screen`, `UiKey`, `UiEvent`, `UiAction`, `PauseItem`, `SettingsRow`, or `DrawCmd` variants; changing `UiCtx` required fields; changing `text_width` formula or `FONT_CHAR_ADVANCE`; or breaking layout/hit-test equality.
- **On-disk/wire formats:** None defined by `zc-ui`.
