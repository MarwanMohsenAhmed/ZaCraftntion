//! UI state machine (`UiState`), event handling (`handle`), and draw-list
//! generation (`draw`).

use zc_registry::{BlockStateId, Registry};

use crate::draw::{DrawCmd, LayoutRect};
use crate::font::{text_height, text_width};
use crate::layout::{
    compute_death_layout, compute_help_layout, compute_hud_layout, compute_inventory_layout,
    compute_pause_layout, compute_settings_layout, HudLayout, InventoryLayout,
};
use crate::types::{
    PauseItem, Screen, SettingsRow, UiAction, UiCtx, UiEvent, UiKey, DAY_LENGTH_PRESETS,
    DEFAULT_MAX_HEALTH, FOV_MAX, FOV_MIN, FOV_STEP, HELP_LINES, HOTBAR_SLOTS, MAX_SEARCH_CHARS,
    SENSITIVITY_MAX, SENSITIVITY_MIN, SENSITIVITY_STEP,
};

// Shared colour palette (RGBA in [0.0, 1.0]).
const COLOR_DIM_BG: [f32; 4] = [0.0, 0.0, 0.0, 0.55];
const COLOR_DEATH_BG: [f32; 4] = [0.28, 0.03, 0.03, 0.72];
const COLOR_PANEL_BG: [f32; 4] = [0.10, 0.11, 0.14, 0.92];
const COLOR_PANEL_BORDER: [f32; 4] = [0.32, 0.36, 0.44, 1.0];
const COLOR_BTN_BG: [f32; 4] = [0.18, 0.20, 0.25, 0.95];
const COLOR_BTN_SELECTED: [f32; 4] = [0.28, 0.44, 0.72, 0.98];
const COLOR_BTN_BORDER: [f32; 4] = [0.55, 0.72, 0.98, 1.0];
const COLOR_TEXT: [f32; 4] = [0.95, 0.96, 0.98, 1.0];
const COLOR_TEXT_MUTED: [f32; 4] = [0.72, 0.75, 0.80, 1.0];
const COLOR_TEXT_ACCENT: [f32; 4] = [1.0, 0.90, 0.45, 1.0];
const COLOR_DEATH_TITLE: [f32; 4] = [0.96, 0.25, 0.22, 1.0];
const COLOR_SEARCH_BG: [f32; 4] = [0.06, 0.07, 0.09, 0.96];
const COLOR_CELL_BG: [f32; 4] = [0.15, 0.17, 0.21, 0.95];
const COLOR_CELL_SELECTED: [f32; 4] = [0.32, 0.50, 0.80, 0.98];
const COLOR_SCROLL_TRACK: [f32; 4] = [0.08, 0.09, 0.11, 0.90];
const COLOR_SCROLL_THUMB: [f32; 4] = [0.46, 0.52, 0.62, 0.95];
const COLOR_HEART_EMPTY: [f32; 4] = [0.12, 0.10, 0.12, 0.88];
const COLOR_HEART_FULL: [f32; 4] = [0.88, 0.14, 0.18, 1.0];
const COLOR_HUD_PILL: [f32; 4] = [0.05, 0.06, 0.08, 0.72];
const COLOR_REC_DOT: [f32; 4] = [0.95, 0.15, 0.15, 1.0];
const COLOR_PLAYBACK_TRACK: [f32; 4] = [0.08, 0.09, 0.12, 0.85];
const COLOR_PLAYBACK_FILL: [f32; 4] = [0.24, 0.74, 0.46, 0.95];
const COLOR_TOAST_BG: [f32; 4] = [0.08, 0.10, 0.14, 0.88];

/// Converts player health (`0.0..=20.0`) into discrete half-hearts (`0..=20`).
///
/// Non-finite or `<= 0.0` health maps to `0`. Positive fractional values round
/// up (`ceil`) so a player with `0.1..1.0` HP still displays 1 half-heart.
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn health_to_half_hearts(health: f32) -> u8 {
    if !health.is_finite() || health <= 0.0 {
        return 0;
    }
    let clamped = health.clamp(0.0, DEFAULT_MAX_HEALTH);
    (clamped.ceil() as u8).min(20)
}

/// Computes the clamped replay playback progress fraction in `0.0..=1.0`.
///
/// Returns `0.0` when `duration == 0`.
#[must_use]
#[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
pub fn playback_fraction(tick: u64, duration: u64) -> f32 {
    if duration == 0 {
        return 0.0;
    }
    let clamped = tick.min(duration);
    ((clamped as f64) / (duration as f64)).clamp(0.0, 1.0) as f32
}

/// Pure UI state machine owning the active [`Screen`] and transient per-screen
/// selection, search filter, and scroll state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UiState {
    /// Currently active screen (`Screen::None` means in-game HUD only).
    pub screen: Screen,
    pause_selected: usize,
    settings_selected: usize,
    inventory_search: String,
    inventory_selected: usize,
    inventory_scroll_row: usize,
    inventory_target_slot: Option<u8>,
    inventory_search_digits: bool,
    death_hovered: bool,
    help_hovered: bool,
}

impl UiState {
    /// Creates a new `UiState` starting on [`Screen::None`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Transitions directly to `screen` and resets transient focus state for
    /// that screen.
    pub fn open_screen(&mut self, screen: Screen) {
        self.screen = screen;
        match screen {
            Screen::None => {}
            Screen::Pause => {
                self.pause_selected = 0;
            }
            Screen::Inventory => {
                self.inventory_selected = 0;
                self.inventory_scroll_row = 0;
                self.inventory_search_digits = false;
            }
            Screen::Settings => {
                self.settings_selected = 0;
            }
            Screen::Death => {
                self.death_hovered = true;
            }
            Screen::Help => {
                self.help_hovered = true;
            }
        }
    }

    /// Returns the currently highlighted pause menu index (`0..9`).
    #[must_use]
    pub const fn pause_selected(&self) -> usize {
        self.pause_selected
    }

    /// Returns the currently highlighted settings row index (`0..4`).
    #[must_use]
    pub const fn settings_selected(&self) -> usize {
        self.settings_selected
    }

    /// Returns the current creative inventory search filter string.
    #[must_use]
    pub fn inventory_search(&self) -> &str {
        &self.inventory_search
    }

    /// Returns the currently selected index within the filtered inventory list.
    #[must_use]
    pub const fn inventory_selected(&self) -> usize {
        self.inventory_selected
    }

    /// Returns the current top visible row index of the creative inventory grid.
    #[must_use]
    pub const fn inventory_scroll_row(&self) -> usize {
        self.inventory_scroll_row
    }

    /// Returns the active hotbar target slot (`0..=8`) for inventory picks.
    #[must_use]
    pub fn inventory_target_slot(&self, ctx: &UiCtx<'_>) -> u8 {
        self.inventory_target_slot
            .unwrap_or(ctx.selected_slot)
            .min(8)
    }

    /// Returns whether number keys `'1'..='9'` in Inventory currently type into
    /// the search filter (`true`) rather than selecting hotbar target slots
    /// (`false`, default). Toggled with [`UiKey::Tab`].
    #[must_use]
    pub const fn inventory_search_digits(&self) -> bool {
        self.inventory_search_digits
    }

    /// Returns all non-air registry entries matching the current inventory
    /// search filter (case-insensitive ASCII substring on `BlockDef::key`) in
    /// deterministic ascending `BlockStateId` order.
    #[must_use]
    pub fn filtered_inventory_entries<'a>(
        &self,
        registry: &'a Registry,
    ) -> Vec<(BlockStateId, &'a str)> {
        let needle = self.inventory_search.to_ascii_lowercase();
        let mut entries = Vec::new();
        for (id, def) in registry.iter() {
            if id.is_air() {
                continue;
            }
            if needle.is_empty() || def.key.to_ascii_lowercase().contains(&needle) {
                entries.push((id, def.key));
            }
        }
        entries
    }

    /// Handles a single [`UiEvent`] against the current screen and returns a
    /// typed [`UiAction`] for the host to execute.
    pub fn handle(&mut self, event: UiEvent, ctx: &UiCtx<'_>) -> UiAction {
        match self.screen {
            Screen::None => self.handle_none(event),
            Screen::Pause => self.handle_pause(event, ctx),
            Screen::Inventory => self.handle_inventory(event, ctx),
            Screen::Settings => self.handle_settings(event, ctx),
            Screen::Death => self.handle_death(event, ctx),
            Screen::Help => self.handle_help(event, ctx),
        }
    }

    /// Appends draw commands for the active screen (or HUD extras when
    /// `self.screen == Screen::None`) into `out`.
    ///
    /// Does not clear `out`, allowing callers to compose or clear it
    /// explicitly. Emits nothing when the viewport is `0×0`.
    pub fn draw(&self, ctx: &UiCtx<'_>, out: &mut Vec<DrawCmd>) {
        if ctx.viewport_width == 0 || ctx.viewport_height == 0 {
            return;
        }
        match self.screen {
            Screen::None => draw_hud(ctx, out),
            Screen::Pause => self.draw_pause(ctx, out),
            Screen::Inventory => self.draw_inventory(ctx, out),
            Screen::Settings => self.draw_settings(ctx, out),
            Screen::Death => self.draw_death(ctx, out),
            Screen::Help => self.draw_help(ctx, out),
        }
    }

    fn handle_none(&mut self, event: UiEvent) -> UiAction {
        if let UiEvent::Key(UiKey::Escape) = event {
            self.open_screen(Screen::Pause);
            return UiAction::OpenScreen(Screen::Pause);
        }
        UiAction::None
    }

    fn handle_pause(&mut self, event: UiEvent, ctx: &UiCtx<'_>) -> UiAction {
        let count = PauseItem::ALL.len();
        match event {
            UiEvent::Key(UiKey::Up) => {
                self.pause_selected = if self.pause_selected == 0 {
                    count - 1
                } else {
                    self.pause_selected - 1
                };
                UiAction::None
            }
            UiEvent::Key(UiKey::Down | UiKey::Tab) => {
                self.pause_selected = (self.pause_selected + 1) % count;
                UiAction::None
            }
            UiEvent::Key(UiKey::Escape) => {
                self.open_screen(Screen::None);
                UiAction::Resume
            }
            UiEvent::Key(UiKey::Enter) => self.activate_pause_item(self.pause_selected),
            UiEvent::MouseMove { x, y } => {
                let layout = compute_pause_layout(ctx.viewport_width, ctx.viewport_height);
                if layout.valid {
                    for (i, rect) in layout.items.iter().enumerate() {
                        if rect.contains(x, y) {
                            self.pause_selected = i;
                            break;
                        }
                    }
                }
                UiAction::None
            }
            UiEvent::Click { x, y } => {
                let layout = compute_pause_layout(ctx.viewport_width, ctx.viewport_height);
                if layout.valid {
                    for (i, rect) in layout.items.iter().enumerate() {
                        if rect.contains(x, y) {
                            self.pause_selected = i;
                            return self.activate_pause_item(i);
                        }
                    }
                }
                UiAction::None
            }
            UiEvent::Key(_) => UiAction::None,
        }
    }

    fn activate_pause_item(&mut self, idx: usize) -> UiAction {
        let item = PauseItem::ALL[idx.min(PauseItem::ALL.len() - 1)];
        match item {
            PauseItem::Resume => {
                self.open_screen(Screen::None);
                UiAction::Resume
            }
            PauseItem::Save => UiAction::Save,
            PauseItem::Load => UiAction::Load,
            PauseItem::ToggleRecord => UiAction::ToggleRecord,
            PauseItem::TogglePlayback => UiAction::TogglePlayback,
            PauseItem::Inventory => {
                self.open_screen(Screen::Inventory);
                UiAction::OpenScreen(Screen::Inventory)
            }
            PauseItem::Settings => {
                self.open_screen(Screen::Settings);
                UiAction::OpenScreen(Screen::Settings)
            }
            PauseItem::Help => {
                self.open_screen(Screen::Help);
                UiAction::OpenScreen(Screen::Help)
            }
            PauseItem::Quit => UiAction::Quit,
        }
    }

    fn handle_inventory(&mut self, event: UiEvent, ctx: &UiCtx<'_>) -> UiAction {
        let entries = self.filtered_inventory_entries(ctx.registry);
        let filtered_count = entries.len();
        let layout = compute_inventory_layout(
            ctx.viewport_width,
            ctx.viewport_height,
            filtered_count,
            self.inventory_scroll_row,
        );
        self.inventory_scroll_row = layout.scroll_row;
        if filtered_count == 0 {
            self.inventory_selected = 0;
        } else if self.inventory_selected >= filtered_count {
            self.inventory_selected = filtered_count - 1;
        }

        match event {
            UiEvent::Key(key) => self.handle_inventory_key(key, &entries, &layout),
            UiEvent::MouseMove { x, y } => {
                if let Some(idx) = layout.hit_test_cell(x, y, filtered_count) {
                    self.inventory_selected = idx;
                }
                UiAction::None
            }
            UiEvent::Click { x, y } => {
                if let Some(idx) = layout.hit_test_cell(x, y, filtered_count) {
                    self.inventory_selected = idx;
                    if let Some(&(state, _)) = entries.get(idx) {
                        return UiAction::PickBlock { state };
                    }
                }
                if let Some(slot) = layout.hit_test_hotbar_slot(x, y) {
                    self.inventory_target_slot = Some(slot);
                    return UiAction::SelectSlot(slot);
                }
                UiAction::None
            }
        }
    }

    fn handle_inventory_key(
        &mut self,
        key: UiKey,
        entries: &[(BlockStateId, &str)],
        layout: &InventoryLayout,
    ) -> UiAction {
        let filtered_count = entries.len();
        match key {
            UiKey::Escape => {
                self.open_screen(Screen::None);
                UiAction::OpenScreen(Screen::None)
            }
            UiKey::Tab => {
                self.inventory_search_digits = !self.inventory_search_digits;
                UiAction::None
            }
            UiKey::Backspace => {
                if self.inventory_search.pop().is_some() {
                    self.inventory_selected = 0;
                    self.inventory_scroll_row = 0;
                }
                UiAction::None
            }
            UiKey::Char(ch) => {
                if !self.inventory_search_digits && ('1'..='9').contains(&ch) {
                    let slot = (ch as u8) - b'1';
                    self.inventory_target_slot = Some(slot);
                    return UiAction::SelectSlot(slot);
                }
                if ch.is_ascii()
                    && !ch.is_ascii_control()
                    && self.inventory_search.len() < MAX_SEARCH_CHARS
                {
                    self.inventory_search.push(ch);
                    self.inventory_selected = 0;
                    self.inventory_scroll_row = 0;
                }
                UiAction::None
            }
            UiKey::Left | UiKey::Right | UiKey::Up | UiKey::Down => {
                self.move_inventory_selection(key, filtered_count, layout);
                UiAction::None
            }
            UiKey::Enter => {
                if let Some(&(state, _)) = entries.get(self.inventory_selected) {
                    UiAction::PickBlock { state }
                } else {
                    UiAction::None
                }
            }
        }
    }

    fn move_inventory_selection(
        &mut self,
        key: UiKey,
        filtered_count: usize,
        layout: &InventoryLayout,
    ) {
        if filtered_count == 0 || layout.cols == 0 {
            return;
        }
        match key {
            UiKey::Left => {
                if self.inventory_selected > 0 {
                    self.inventory_selected -= 1;
                }
            }
            UiKey::Right => {
                if self.inventory_selected + 1 < filtered_count {
                    self.inventory_selected += 1;
                }
            }
            UiKey::Up => {
                self.inventory_selected = self.inventory_selected.saturating_sub(layout.cols);
            }
            UiKey::Down => {
                let next = self.inventory_selected.saturating_add(layout.cols);
                self.inventory_selected = next.min(filtered_count - 1);
            }
            _ => return,
        }
        self.ensure_inventory_selection_visible(layout.cols, layout.visible_rows);
    }

    fn ensure_inventory_selection_visible(&mut self, cols: usize, visible_rows: usize) {
        if cols == 0 || visible_rows == 0 {
            return;
        }
        let sel_row = self.inventory_selected / cols;
        if sel_row < self.inventory_scroll_row {
            self.inventory_scroll_row = sel_row;
        } else if sel_row >= self.inventory_scroll_row + visible_rows {
            self.inventory_scroll_row = sel_row + 1 - visible_rows;
        }
    }

    fn handle_settings(&mut self, event: UiEvent, ctx: &UiCtx<'_>) -> UiAction {
        let count = SettingsRow::ALL.len();
        match event {
            UiEvent::Key(UiKey::Up) => {
                self.settings_selected = if self.settings_selected == 0 {
                    count - 1
                } else {
                    self.settings_selected - 1
                };
                UiAction::None
            }
            UiEvent::Key(UiKey::Down | UiKey::Tab) => {
                self.settings_selected = (self.settings_selected + 1) % count;
                UiAction::None
            }
            UiEvent::Key(UiKey::Left) => step_setting(self.settings_selected, -1, ctx),
            UiEvent::Key(UiKey::Right) => step_setting(self.settings_selected, 1, ctx),
            UiEvent::Key(UiKey::Enter) => {
                if self.settings_selected == count - 1 {
                    self.open_screen(Screen::Pause);
                    UiAction::OpenScreen(Screen::Pause)
                } else {
                    UiAction::None
                }
            }
            UiEvent::Key(UiKey::Escape) => {
                self.open_screen(Screen::Pause);
                UiAction::OpenScreen(Screen::Pause)
            }
            UiEvent::MouseMove { x, y } => {
                let layout = compute_settings_layout(ctx.viewport_width, ctx.viewport_height);
                if layout.valid {
                    for (i, rect) in layout.rows.iter().enumerate() {
                        if rect.contains(x, y) {
                            self.settings_selected = i;
                            break;
                        }
                    }
                }
                UiAction::None
            }
            UiEvent::Click { x, y } => {
                let layout = compute_settings_layout(ctx.viewport_width, ctx.viewport_height);
                if layout.valid {
                    for i in 0..3 {
                        if layout.minus_buttons[i].contains(x, y) {
                            self.settings_selected = i;
                            return step_setting(i, -1, ctx);
                        }
                        if layout.plus_buttons[i].contains(x, y) {
                            self.settings_selected = i;
                            return step_setting(i, 1, ctx);
                        }
                    }
                    if layout.rows[count - 1].contains(x, y) {
                        self.settings_selected = count - 1;
                        self.open_screen(Screen::Pause);
                        return UiAction::OpenScreen(Screen::Pause);
                    }
                }
                UiAction::None
            }
            UiEvent::Key(_) => UiAction::None,
        }
    }

    fn handle_death(&mut self, event: UiEvent, ctx: &UiCtx<'_>) -> UiAction {
        match event {
            UiEvent::Key(UiKey::Enter) => {
                self.open_screen(Screen::None);
                UiAction::Respawn
            }
            UiEvent::MouseMove { x, y } => {
                let layout = compute_death_layout(ctx.viewport_width, ctx.viewport_height);
                self.death_hovered = layout.valid && layout.respawn_button.contains(x, y);
                UiAction::None
            }
            UiEvent::Click { x, y } => {
                let layout = compute_death_layout(ctx.viewport_width, ctx.viewport_height);
                if layout.valid && layout.respawn_button.contains(x, y) {
                    self.open_screen(Screen::None);
                    return UiAction::Respawn;
                }
                UiAction::None
            }
            UiEvent::Key(_) => UiAction::None,
        }
    }

    fn handle_help(&mut self, event: UiEvent, ctx: &UiCtx<'_>) -> UiAction {
        match event {
            UiEvent::Key(UiKey::Escape | UiKey::Enter) => {
                self.open_screen(Screen::Pause);
                UiAction::OpenScreen(Screen::Pause)
            }
            UiEvent::MouseMove { x, y } => {
                let layout = compute_help_layout(ctx.viewport_width, ctx.viewport_height);
                self.help_hovered = layout.valid && layout.back_button.contains(x, y);
                UiAction::None
            }
            UiEvent::Click { x, y } => {
                let layout = compute_help_layout(ctx.viewport_width, ctx.viewport_height);
                if layout.valid && layout.back_button.contains(x, y) {
                    self.open_screen(Screen::Pause);
                    return UiAction::OpenScreen(Screen::Pause);
                }
                UiAction::None
            }
            UiEvent::Key(_) => UiAction::None,
        }
    }

    #[allow(clippy::cast_precision_loss)]
    fn draw_pause(&self, ctx: &UiCtx<'_>, out: &mut Vec<DrawCmd>) {
        let layout = compute_pause_layout(ctx.viewport_width, ctx.viewport_height);
        if !layout.valid {
            return;
        }
        let vw = ctx.viewport_width as f32;
        let vh = ctx.viewport_height as f32;

        out.push(DrawCmd::Rect {
            x: 0.0,
            y: 0.0,
            w: vw,
            h: vh,
            color: COLOR_DIM_BG,
        });
        draw_panel(layout.panel, layout.scale, out);

        let title = "PAUSED";
        let tw = text_width(title, layout.scale);
        out.push(DrawCmd::Text {
            x: layout.panel.x + (layout.panel.w - tw) * 0.5,
            y: layout.title_y,
            scale: layout.scale,
            text: title.to_string(),
            color: COLOR_TEXT,
        });

        for (i, &item) in PauseItem::ALL.iter().enumerate() {
            let rect = layout.items[i];
            let selected = i == self.pause_selected;
            let label = item.label(ctx.recording, ctx.playback);
            draw_button(rect, label, layout.scale, selected, out);
        }
    }

    #[allow(clippy::cast_precision_loss)]
    fn draw_inventory(&self, ctx: &UiCtx<'_>, out: &mut Vec<DrawCmd>) {
        let entries = self.filtered_inventory_entries(ctx.registry);
        let filtered_count = entries.len();
        let layout = compute_inventory_layout(
            ctx.viewport_width,
            ctx.viewport_height,
            filtered_count,
            self.inventory_scroll_row,
        );
        if !layout.valid {
            return;
        }

        out.push(DrawCmd::Rect {
            x: 0.0,
            y: 0.0,
            w: ctx.viewport_width as f32,
            h: ctx.viewport_height as f32,
            color: COLOR_DIM_BG,
        });
        draw_panel(layout.panel, layout.scale, out);

        let title = "CREATIVE INVENTORY";
        let tw = text_width(title, layout.scale);
        out.push(DrawCmd::Text {
            x: layout.panel.x + (layout.panel.w - tw) * 0.5,
            y: layout.title_y,
            scale: layout.scale,
            text: title.to_string(),
            color: COLOR_TEXT,
        });

        // Search box.
        out.push(layout.search_box.to_draw_cmd(COLOR_SEARCH_BG));
        let mode_hint = if self.inventory_search_digits {
            " [1-9:txt]"
        } else {
            ""
        };
        let search_label = format!("Search: {}_{mode_hint}", self.inventory_search);
        let text_pad = (4.0 * layout.scale).min(8.0);
        let sy = layout.search_box.y + (layout.search_box.h - text_height(layout.scale)) * 0.5;
        out.push(DrawCmd::Text {
            x: layout.search_box.x + text_pad,
            y: sy,
            scale: layout.scale,
            text: search_label,
            color: COLOR_TEXT,
        });

        let sel_idx = if filtered_count == 0 {
            None
        } else {
            Some(self.inventory_selected.min(filtered_count - 1))
        };
        draw_inventory_grid(&layout, &entries, sel_idx, ctx.tile_for_state, out);

        if let (Some(track), Some(thumb)) = (layout.scrollbar_track, layout.scrollbar_thumb) {
            out.push(track.to_draw_cmd(COLOR_SCROLL_TRACK));
            out.push(thumb.to_draw_cmd(COLOR_SCROLL_THUMB));
        }

        let target_slot = usize::from(self.inventory_target_slot(ctx));
        draw_inventory_footer(&layout, &entries, sel_idx, target_slot, text_pad, out);
    }

    #[allow(clippy::cast_precision_loss)]
    fn draw_settings(&self, ctx: &UiCtx<'_>, out: &mut Vec<DrawCmd>) {
        let layout = compute_settings_layout(ctx.viewport_width, ctx.viewport_height);
        if !layout.valid {
            return;
        }
        let clamped = ctx.settings.clamped();

        out.push(DrawCmd::Rect {
            x: 0.0,
            y: 0.0,
            w: ctx.viewport_width as f32,
            h: ctx.viewport_height as f32,
            color: COLOR_DIM_BG,
        });
        draw_panel(layout.panel, layout.scale, out);

        let title = "SETTINGS";
        let tw = text_width(title, layout.scale);
        out.push(DrawCmd::Text {
            x: layout.panel.x + (layout.panel.w - tw) * 0.5,
            y: layout.title_y,
            scale: layout.scale,
            text: title.to_string(),
            color: COLOR_TEXT,
        });

        let labels = [
            format!("FOV: {:.0} deg", clamped.fov_deg),
            format!("Sensitivity: {:.2}x", clamped.sensitivity),
            format!("Day Length: {}t", clamped.day_length_ticks),
            "Back".to_string(),
        ];
        let text_pad = (6.0 * layout.scale).min(12.0);
        let th = text_height(layout.scale);

        for (i, label) in labels.iter().enumerate() {
            let rect = layout.rows[i];
            let selected = i == self.settings_selected;
            if i < 3 {
                out.push(rect.to_draw_cmd(if selected {
                    COLOR_BTN_SELECTED
                } else {
                    COLOR_BTN_BG
                }));
                if selected {
                    draw_border(rect, layout.scale.min(2.0), COLOR_BTN_BORDER, out);
                }
                out.push(DrawCmd::Text {
                    x: rect.x + text_pad,
                    y: rect.y + (rect.h - th) * 0.5,
                    scale: layout.scale,
                    text: label.clone(),
                    color: COLOR_TEXT,
                });
                draw_button(layout.minus_buttons[i], "-", layout.scale, false, out);
                draw_button(layout.plus_buttons[i], "+", layout.scale, false, out);
            } else {
                draw_button(rect, label, layout.scale, selected, out);
            }
        }
    }

    #[allow(clippy::cast_precision_loss)]
    fn draw_death(&self, ctx: &UiCtx<'_>, out: &mut Vec<DrawCmd>) {
        let layout = compute_death_layout(ctx.viewport_width, ctx.viewport_height);
        if !layout.valid {
            return;
        }
        let vw = ctx.viewport_width as f32;
        let vh = ctx.viewport_height as f32;

        out.push(DrawCmd::Rect {
            x: 0.0,
            y: 0.0,
            w: vw,
            h: vh,
            color: COLOR_DEATH_BG,
        });

        let title = "You died";
        let tw = text_width(title, layout.title_scale);
        out.push(DrawCmd::Text {
            x: (vw - tw) * 0.5,
            y: layout.title_y,
            scale: layout.title_scale,
            text: title.to_string(),
            color: COLOR_DEATH_TITLE,
        });

        draw_button(
            layout.respawn_button,
            "Respawn",
            layout.scale,
            self.death_hovered,
            out,
        );
    }

    #[allow(clippy::cast_precision_loss)]
    fn draw_help(&self, ctx: &UiCtx<'_>, out: &mut Vec<DrawCmd>) {
        let layout = compute_help_layout(ctx.viewport_width, ctx.viewport_height);
        if !layout.valid {
            return;
        }

        out.push(DrawCmd::Rect {
            x: 0.0,
            y: 0.0,
            w: ctx.viewport_width as f32,
            h: ctx.viewport_height as f32,
            color: COLOR_DIM_BG,
        });
        draw_panel(layout.panel, layout.scale, out);

        let title = "CONTROLS";
        let tw = text_width(title, layout.scale);
        out.push(DrawCmd::Text {
            x: layout.panel.x + (layout.panel.w - tw) * 0.5,
            y: layout.title_y,
            scale: layout.scale,
            text: title.to_string(),
            color: COLOR_TEXT,
        });

        for (i, &line) in HELP_LINES.iter().enumerate() {
            let y = layout.lines_y + (i as f32) * layout.line_step;
            if y + text_height(layout.scale) > layout.back_button.y {
                break;
            }
            out.push(DrawCmd::Text {
                x: layout.lines_x,
                y,
                scale: layout.scale,
                text: line.to_string(),
                color: COLOR_TEXT_MUTED,
            });
        }

        draw_button(
            layout.back_button,
            "Back",
            layout.scale,
            self.help_hovered,
            out,
        );
    }
}

fn step_setting(row_idx: usize, dir: i32, ctx: &UiCtx<'_>) -> UiAction {
    let clamped = ctx.settings.clamped();
    match SettingsRow::ALL.get(row_idx).copied() {
        Some(SettingsRow::Fov) => {
            let delta = if dir < 0 { -FOV_STEP } else { FOV_STEP };
            let next = (clamped.fov_deg + delta).clamp(FOV_MIN, FOV_MAX);
            if (next - clamped.fov_deg).abs() > f32::EPSILON {
                UiAction::SetFov(next)
            } else {
                UiAction::None
            }
        }
        Some(SettingsRow::Sensitivity) => {
            let delta = if dir < 0 {
                -SENSITIVITY_STEP
            } else {
                SENSITIVITY_STEP
            };
            let next = (clamped.sensitivity + delta).clamp(SENSITIVITY_MIN, SENSITIVITY_MAX);
            if (next - clamped.sensitivity).abs() > f32::EPSILON {
                UiAction::SetSensitivity(next)
            } else {
                UiAction::None
            }
        }
        Some(SettingsRow::DayLength) => {
            let current = clamped.day_length_ticks;
            let next = step_day_length_preset(current, dir);
            if next == current {
                UiAction::None
            } else {
                UiAction::SetDayLength(next)
            }
        }
        Some(SettingsRow::Back) | None => UiAction::None,
    }
}

fn draw_inventory_grid(
    layout: &InventoryLayout,
    entries: &[(BlockStateId, &str)],
    sel_idx: Option<usize>,
    tile_for_state: &dyn Fn(BlockStateId) -> u16,
    out: &mut Vec<DrawCmd>,
) {
    if entries.is_empty() {
        let msg = "No matching blocks";
        let mw = text_width(msg, layout.scale);
        out.push(DrawCmd::Text {
            x: layout.grid_area.x + (layout.grid_area.w - mw) * 0.5,
            y: layout.grid_area.y + (layout.grid_area.h - text_height(layout.scale)) * 0.5,
            scale: layout.scale,
            text: msg.to_string(),
            color: COLOR_TEXT_MUTED,
        });
        return;
    }

    let inset = (2.0 * layout.scale).min(layout.cell_size * 0.15);
    for vrow in 0..layout.visible_rows {
        let abs_row = layout.scroll_row + vrow;
        for col in 0..layout.cols {
            let idx = abs_row * layout.cols + col;
            if idx >= entries.len() {
                break;
            }
            if let Some(cell) = layout.cell_rect(vrow, col) {
                let is_sel = sel_idx == Some(idx);
                out.push(cell.to_draw_cmd(if is_sel {
                    COLOR_CELL_SELECTED
                } else {
                    COLOR_CELL_BG
                }));
                if is_sel {
                    draw_border(cell, layout.scale.min(2.0), COLOR_BTN_BORDER, out);
                }
                let (state_id, _) = entries[idx];
                let tile_id = tile_for_state(state_id);
                let tile_size = (cell.w - inset * 2.0).max(1.0);
                out.push(DrawCmd::Tile {
                    x: cell.x + inset,
                    y: cell.y + inset,
                    size: tile_size,
                    tile_id,
                });
            }
        }
    }
}

fn draw_inventory_footer(
    layout: &InventoryLayout,
    entries: &[(BlockStateId, &str)],
    sel_idx: Option<usize>,
    target_slot: usize,
    text_pad: f32,
    out: &mut Vec<DrawCmd>,
) {
    for (i, &rect) in layout.hotbar_slots.iter().enumerate().take(HOTBAR_SLOTS) {
        let is_target = i == target_slot;
        out.push(rect.to_draw_cmd(if is_target {
            COLOR_BTN_SELECTED
        } else {
            COLOR_CELL_BG
        }));
        if is_target {
            draw_border(rect, layout.scale.min(2.0), COLOR_BTN_BORDER, out);
        }
        let num = format!("{}", i + 1);
        let nw = text_width(&num, layout.scale);
        let nh = text_height(layout.scale);
        out.push(DrawCmd::Text {
            x: rect.x + (rect.w - nw) * 0.5,
            y: rect.y + (rect.h - nh) * 0.5,
            scale: layout.scale,
            text: num,
            color: if is_target {
                COLOR_TEXT_ACCENT
            } else {
                COLOR_TEXT_MUTED
            },
        });
    }

    out.push(layout.footer_rect.to_draw_cmd(COLOR_SEARCH_BG));
    let footer_text = if let Some(idx) = sel_idx {
        let (id, key) = entries[idx];
        format!("{} (#{}) | Slot {}", key, id.get(), target_slot + 1)
    } else {
        format!("0 matches | Slot {}", target_slot + 1)
    };
    let fy = layout.footer_rect.y + (layout.footer_rect.h - text_height(layout.scale)) * 0.5;
    out.push(DrawCmd::Text {
        x: layout.footer_rect.x + text_pad,
        y: fy,
        scale: layout.scale,
        text: footer_text,
        color: COLOR_TEXT_ACCENT,
    });
}

#[allow(clippy::cast_precision_loss)]
fn draw_hud(ctx: &UiCtx<'_>, out: &mut Vec<DrawCmd>) {
    let layout = compute_hud_layout(ctx.viewport_width, ctx.viewport_height);
    if !layout.valid {
        return;
    }
    let vw = ctx.viewport_width as f32;
    draw_hud_hearts(ctx.health, &layout, out);
    if ctx.show_debug {
        draw_hud_debug(ctx, &layout, vw, out);
    }
    if ctx.recording {
        draw_hud_recording(ctx.record_ticks, &layout, out);
    }
    if ctx.playback {
        draw_hud_playback(ctx.playback_tick, ctx.playback_duration, &layout, out);
    }
    if let Some(cmd) = ctx.command_input {
        draw_hud_command(cmd, &layout, out);
    }
    if let Some(toast) = ctx.toast {
        if !toast.is_empty() {
            draw_hud_toast(toast, &layout, vw, out);
        }
    }
}

fn draw_hud_hearts(health: f32, layout: &HudLayout, out: &mut Vec<DrawCmd>) {
    let half_hearts = health_to_half_hearts(health);
    let inset = (1.0 * layout.scale).min(2.0);
    for (i, &rect) in layout.hearts.iter().enumerate() {
        out.push(rect.to_draw_cmd(COLOR_HEART_EMPTY));
        let inner_w = (rect.w - inset * 2.0).max(1.0);
        let inner_h = (rect.h - inset * 2.0).max(1.0);
        #[allow(clippy::cast_possible_truncation)]
        let base = (i as u8) * 2;
        let rem = half_hearts.saturating_sub(base);
        if rem >= 2 {
            out.push(DrawCmd::Rect {
                x: rect.x + inset,
                y: rect.y + inset,
                w: inner_w,
                h: inner_h,
                color: COLOR_HEART_FULL,
            });
        } else if rem == 1 {
            out.push(DrawCmd::Rect {
                x: rect.x + inset,
                y: rect.y + inset,
                w: inner_w * 0.5,
                h: inner_h,
                color: COLOR_HEART_FULL,
            });
        }
    }
}

fn draw_hud_debug(ctx: &UiCtx<'_>, layout: &HudLayout, vw: f32, out: &mut Vec<DrawCmd>) {
    let fps = if ctx.fps.is_finite() && ctx.fps >= 0.0 {
        ctx.fps
    } else {
        0.0
    };
    let px = if ctx.position[0].is_finite() {
        ctx.position[0]
    } else {
        0.0
    };
    let py = if ctx.position[1].is_finite() {
        ctx.position[1]
    } else {
        0.0
    };
    let pz = if ctx.position[2].is_finite() {
        ctx.position[2]
    } else {
        0.0
    };
    let line = format!(
        "FPS:{fps:.0} XYZ:{px:.1},{py:.1},{pz:.1} Seed:{} Day:{}",
        ctx.seed, ctx.day_ticks
    );
    let pad = (3.0 * layout.scale).min(6.0);
    let lw = text_width(&line, layout.scale);
    let lh = text_height(layout.scale);
    let (dx, dy) = layout.debug_pos;
    out.push(DrawCmd::Rect {
        x: dx,
        y: dy,
        w: (lw + pad * 2.0).min(vw),
        h: lh + pad * 2.0,
        color: COLOR_HUD_PILL,
    });
    out.push(DrawCmd::Text {
        x: dx + pad,
        y: dy + pad,
        scale: layout.scale,
        text: line,
        color: COLOR_TEXT,
    });
}

fn draw_hud_recording(record_ticks: u64, layout: &HudLayout, out: &mut Vec<DrawCmd>) {
    let label = format!("REC {record_ticks}t");
    let pad = (3.0 * layout.scale).min(6.0);
    let dot_size = (6.0 * layout.scale).min(18.0);
    let gap = (4.0 * layout.scale).min(8.0);
    let lw = text_width(&label, layout.scale);
    let lh = text_height(layout.scale);
    let pill_w = pad + dot_size + gap + lw + pad;
    let pill_h = lh.max(dot_size) + pad * 2.0;
    let (rx, ry) = layout.rec_right_top;
    let pill_x = (rx - pill_w).max(0.0);
    out.push(DrawCmd::Rect {
        x: pill_x,
        y: ry,
        w: pill_w,
        h: pill_h,
        color: COLOR_HUD_PILL,
    });
    out.push(DrawCmd::Rect {
        x: pill_x + pad,
        y: ry + (pill_h - dot_size) * 0.5,
        w: dot_size,
        h: dot_size,
        color: COLOR_REC_DOT,
    });
    out.push(DrawCmd::Text {
        x: pill_x + pad + dot_size + gap,
        y: ry + (pill_h - lh) * 0.5,
        scale: layout.scale,
        text: label,
        color: COLOR_TEXT,
    });
}

fn draw_hud_playback(
    playback_tick: u64,
    playback_duration: u64,
    layout: &HudLayout,
    out: &mut Vec<DrawCmd>,
) {
    let frac = playback_fraction(playback_tick, playback_duration);
    let track = layout.playback_track;
    out.push(track.to_draw_cmd(COLOR_PLAYBACK_TRACK));
    if frac > 0.0 {
        out.push(DrawCmd::Rect {
            x: track.x,
            y: track.y,
            w: track.w * frac,
            h: track.h,
            color: COLOR_PLAYBACK_FILL,
        });
    }
    let label = format!("PLAY {playback_tick}/{playback_duration}");
    let lw = text_width(&label, layout.scale);
    out.push(DrawCmd::Text {
        x: track.x + (track.w - lw) * 0.5,
        y: track.y + track.h + (2.0 * layout.scale).min(4.0),
        scale: layout.scale,
        text: label,
        color: COLOR_TEXT,
    });
}

fn draw_hud_command(cmd: &str, layout: &HudLayout, out: &mut Vec<DrawCmd>) {
    let bar = layout.command_bar;
    out.push(bar.to_draw_cmd(COLOR_HUD_PILL));
    let pad = (4.0 * layout.scale).min(8.0);
    let text = format!("> {cmd}_");
    let lh = text_height(layout.scale);
    out.push(DrawCmd::Text {
        x: bar.x + pad,
        y: bar.y + (bar.h - lh) * 0.5,
        scale: layout.scale,
        text,
        color: COLOR_TEXT,
    });
}

fn draw_hud_toast(toast: &str, layout: &HudLayout, vw: f32, out: &mut Vec<DrawCmd>) {
    let pad = (4.0 * layout.scale).min(8.0);
    let lw = text_width(toast, layout.scale);
    let lh = text_height(layout.scale);
    let pill_w = (lw + pad * 2.0).min(vw);
    let pill_h = lh + pad * 2.0;
    let pill_x = ((vw - pill_w) * 0.5).max(0.0);
    out.push(DrawCmd::Rect {
        x: pill_x,
        y: layout.toast_y,
        w: pill_w,
        h: pill_h,
        color: COLOR_TOAST_BG,
    });
    out.push(DrawCmd::Text {
        x: pill_x + pad,
        y: layout.toast_y + pad,
        scale: layout.scale,
        text: toast.to_string(),
        color: COLOR_TEXT_ACCENT,
    });
}

fn step_day_length_preset(current: u64, dir: i32) -> u64 {
    if let Some(pos) = DAY_LENGTH_PRESETS.iter().position(|&v| v == current) {
        if dir < 0 {
            DAY_LENGTH_PRESETS[pos.saturating_sub(1)]
        } else {
            DAY_LENGTH_PRESETS[(pos + 1).min(DAY_LENGTH_PRESETS.len() - 1)]
        }
    } else if dir < 0 {
        DAY_LENGTH_PRESETS
            .iter()
            .rev()
            .copied()
            .find(|&v| v < current)
            .unwrap_or(DAY_LENGTH_PRESETS[0])
    } else {
        DAY_LENGTH_PRESETS
            .iter()
            .copied()
            .find(|&v| v > current)
            .unwrap_or(DAY_LENGTH_PRESETS[DAY_LENGTH_PRESETS.len() - 1])
    }
}

fn draw_panel(panel: LayoutRect, scale: f32, out: &mut Vec<DrawCmd>) {
    out.push(panel.to_draw_cmd(COLOR_PANEL_BG));
    draw_border(panel, scale.min(2.0), COLOR_PANEL_BORDER, out);
}

fn draw_border(rect: LayoutRect, thickness: f32, color: [f32; 4], out: &mut Vec<DrawCmd>) {
    let t = thickness.max(1.0);
    out.push(DrawCmd::Rect {
        x: rect.x,
        y: rect.y,
        w: rect.w,
        h: t,
        color,
    });
    out.push(DrawCmd::Rect {
        x: rect.x,
        y: rect.y + rect.h - t,
        w: rect.w,
        h: t,
        color,
    });
    out.push(DrawCmd::Rect {
        x: rect.x,
        y: rect.y,
        w: t,
        h: rect.h,
        color,
    });
    out.push(DrawCmd::Rect {
        x: rect.x + rect.w - t,
        y: rect.y,
        w: t,
        h: rect.h,
        color,
    });
}

fn draw_button(rect: LayoutRect, label: &str, scale: f32, selected: bool, out: &mut Vec<DrawCmd>) {
    out.push(rect.to_draw_cmd(if selected {
        COLOR_BTN_SELECTED
    } else {
        COLOR_BTN_BG
    }));
    if selected {
        draw_border(rect, scale.min(2.0), COLOR_BTN_BORDER, out);
    }
    let lw = text_width(label, scale);
    let lh = text_height(scale);
    out.push(DrawCmd::Text {
        x: rect.x + (rect.w - lw) * 0.5,
        y: rect.y + (rect.h - lh) * 0.5,
        scale,
        text: label.to_string(),
        color: COLOR_TEXT,
    });
}
