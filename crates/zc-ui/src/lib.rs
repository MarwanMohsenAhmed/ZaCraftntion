//! Pure UI logic, deterministic layout, embedded 5×7 bitmap font, and
//! renderer-agnostic draw list for `ZaCraftntion`.
//!
//! `zc-ui` has zero windowing, GPU, input-library, filesystem, or external
//! crate dependencies. The host viewer feeds abstract [`UiEvent`] values into
//! [`UiState::handle`], receives typed [`UiAction`] commands, and renders the
//! [`DrawCmd`] list produced by [`UiState::draw`] (optionally expanding all
//! [`DrawCmd::Text`] commands into run-merged [`DrawCmd::Rect`] quads via
//! [`expand_text`]).
//!
//! # Example
//!
//! ```
//! use zc_registry::Registry;
//! use zc_ui::{expand_text, DrawCmd, Screen, UiAction, UiCtx, UiEvent, UiKey, UiState};
//!
//! let registry = Registry::builtin();
//! let tile_fn = |id: zc_registry::BlockStateId| id.get();
//! let ctx = UiCtx::new(1280, 720, &registry, &tile_fn);
//!
//! let mut ui = UiState::new();
//! assert_eq!(ui.screen, Screen::None);
//!
//! // Pressing Escape opens the Pause menu.
//! let action = ui.handle(UiEvent::Key(UiKey::Escape), &ctx);
//! assert_eq!(action, UiAction::OpenScreen(Screen::Pause));
//!
//! // Draw and expand all text commands into solid-colour quads.
//! let mut cmds = Vec::new();
//! ui.draw(&ctx, &mut cmds);
//! let quads = expand_text(&cmds);
//! assert!(!quads.is_empty());
//! assert!(quads.iter().all(|c| !matches!(c, DrawCmd::Text { .. })));
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod draw;
pub mod font;
pub mod layout;
pub mod state;
pub mod types;

pub use draw::{expand_text, expand_text_into, DrawCmd, LayoutRect};
pub use font::{
    glyph_bitmap, rasterize_text, text_height, text_width, FONT_CHAR_ADVANCE, FONT_FIRST_ASCII,
    FONT_GLYPH_COUNT, FONT_GLYPH_HEIGHT, FONT_GLYPH_WIDTH, FONT_LAST_ASCII, FONT_LINE_HEIGHT,
};
pub use layout::{
    compute_death_layout, compute_help_layout, compute_hud_layout, compute_inventory_layout,
    compute_pause_layout, compute_settings_layout, ui_scale, DeathLayout, HelpLayout, HudLayout,
    InventoryLayout, PauseLayout, SettingsLayout,
};
pub use state::{health_to_half_hearts, playback_fraction, UiState};
pub use types::{
    PauseItem, Screen, SettingsRow, UiAction, UiCtx, UiEvent, UiKey, UiSettings,
    DAY_LENGTH_PRESETS, DEFAULT_DAY_LENGTH, DEFAULT_FOV, DEFAULT_MAX_HEALTH, DEFAULT_SENSITIVITY,
    FOV_MAX, FOV_MIN, FOV_STEP, HEART_COUNT, HELP_LINES, HOTBAR_SLOTS, MAX_SEARCH_CHARS,
    SENSITIVITY_MAX, SENSITIVITY_MIN, SENSITIVITY_STEP,
};
