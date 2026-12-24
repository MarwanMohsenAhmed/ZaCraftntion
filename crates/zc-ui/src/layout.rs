//! Pure, deterministic layout functions shared identically by drawing and
//! pointer hit-testing.
//!
//! Every screen layout is computed from `(viewport_width, viewport_height)` and
//! pure scalar state so that `draw` and `handle(Click | MouseMove)` are
//! guaranteed to agree on every rectangle.

use crate::draw::LayoutRect;
use crate::font::{text_height, FONT_LINE_HEIGHT};
use crate::types::{PauseItem, SettingsRow, HEART_COUNT, HELP_LINES, HOTBAR_SLOTS};

/// Computes the deterministic integer UI scale factor for `(vw, vh)`.
///
/// Returns `0.0` when either viewport dimension is `0`; otherwise returns an
/// integer float in `1.0..=6.0`.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn ui_scale(viewport_width: u32, viewport_height: u32) -> f32 {
    if viewport_width == 0 || viewport_height == 0 {
        return 0.0;
    }
    let min_dim = viewport_width.min(viewport_height) as f32;
    (min_dim / 360.0).floor().clamp(1.0, 6.0)
}

/// Deterministic layout geometry for [`crate::Screen::Pause`].
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct PauseLayout {
    /// `false` when the viewport is degenerate (`0×0`).
    pub valid: bool,
    /// Text/UI scale factor.
    pub scale: f32,
    /// Bounding panel behind the pause buttons.
    pub panel: LayoutRect,
    /// Top-left anchor for the centered `"PAUSED"` title.
    pub title_y: f32,
    /// Exact button rectangles for [`PauseItem::ALL`].
    pub items: [LayoutRect; PauseItem::ALL.len()],
}

/// Computes the deterministic pause menu layout for `(viewport_width, viewport_height)`.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn compute_pause_layout(viewport_width: u32, viewport_height: u32) -> PauseLayout {
    let scale = ui_scale(viewport_width, viewport_height);
    if scale <= 0.0 {
        return PauseLayout {
            valid: false,
            scale: 0.0,
            panel: LayoutRect::default(),
            title_y: 0.0,
            items: [LayoutRect::default(); PauseItem::ALL.len()],
        };
    }

    let vw = viewport_width as f32;
    let vh = viewport_height as f32;
    let count = PauseItem::ALL.len();
    let pad = (10.0 * scale).min(vh * 0.04);
    let title_h = text_height(scale);
    let title_gap = (8.0 * scale).min(vh * 0.03);
    let avail_for_items = (vh - pad * 4.0 - title_h - title_gap).max(count as f32 * 10.0);

    let gap = (4.0 * scale).min((avail_for_items / (count as f32)) * 0.2);
    let raw_btn_h = (avail_for_items - gap * ((count - 1) as f32)) / (count as f32);
    let btn_h = raw_btn_h.clamp(10.0, 22.0 * scale);
    let btn_w = (180.0 * scale).min((vw - pad * 4.0).max(40.0));

    let items_total_h = btn_h * (count as f32) + gap * ((count - 1) as f32);
    let panel_w = (btn_w + pad * 2.0).min(vw);
    let panel_h = (title_h + title_gap + items_total_h + pad * 2.0).min(vh);
    let panel_x = ((vw - panel_w) * 0.5).max(0.0);
    let panel_y = ((vh - panel_h) * 0.5).max(0.0);
    let title_y = panel_y + pad;
    let first_y = title_y + title_h + title_gap;
    let btn_x = panel_x + (panel_w - btn_w) * 0.5;

    let mut items = [LayoutRect::default(); PauseItem::ALL.len()];
    for (i, slot) in items.iter_mut().enumerate() {
        *slot = LayoutRect::new(btn_x, first_y + (i as f32) * (btn_h + gap), btn_w, btn_h);
    }

    PauseLayout {
        valid: true,
        scale,
        panel: LayoutRect::new(panel_x, panel_y, panel_w, panel_h),
        title_y,
        items,
    }
}

/// Deterministic layout geometry for [`crate::Screen::Inventory`].
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct InventoryLayout {
    /// `false` when the viewport is degenerate (`0×0`).
    pub valid: bool,
    /// Text/UI scale factor.
    pub scale: f32,
    /// Outer modal panel rectangle.
    pub panel: LayoutRect,
    /// Vertical anchor for the title text.
    pub title_y: f32,
    /// Search input bar rectangle.
    pub search_box: LayoutRect,
    /// Inner grid region containing tile cells.
    pub grid_area: LayoutRect,
    /// Number of columns per grid row (`>= 1` when `valid`).
    pub cols: usize,
    /// Number of simultaneously visible grid rows (`>= 1` when `valid`).
    pub visible_rows: usize,
    /// Total rows required to hold `filtered_count` items.
    pub total_rows: usize,
    /// Clamped top visible row index.
    pub scroll_row: usize,
    /// Maximum valid `scroll_row` (`total_rows.saturating_sub(visible_rows)`).
    pub max_scroll_row: usize,
    /// Square cell width/height in pixels.
    pub cell_size: f32,
    /// Gap between adjacent cells in pixels.
    pub cell_gap: f32,
    /// Scrollbar track rectangle when `total_rows > visible_rows`.
    pub scrollbar_track: Option<LayoutRect>,
    /// Scrollbar thumb rectangle when `total_rows > visible_rows`.
    pub scrollbar_thumb: Option<LayoutRect>,
    /// Footer bar displaying hovered/selected block key.
    pub footer_rect: LayoutRect,
    /// 9 clickable hotbar target-slot indicator rectangles.
    pub hotbar_slots: [LayoutRect; HOTBAR_SLOTS],
}

impl InventoryLayout {
    /// Returns the exact cell rectangle for `(visible_row, col)` if within
    /// `0..self.visible_rows` and `0..self.cols`.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn cell_rect(&self, visible_row: usize, col: usize) -> Option<LayoutRect> {
        if !self.valid || visible_row >= self.visible_rows || col >= self.cols {
            return None;
        }
        let step = self.cell_size + self.cell_gap;
        Some(LayoutRect::new(
            self.grid_area.x + (col as f32) * step,
            self.grid_area.y + (visible_row as f32) * step,
            self.cell_size,
            self.cell_size,
        ))
    }

    /// Returns the exact cell rectangle for a `filtered_index` if it is
    /// currently visible within `scroll_row..scroll_row + visible_rows`.
    #[must_use]
    pub fn cell_rect_for_index(&self, filtered_index: usize) -> Option<LayoutRect> {
        if !self.valid || self.cols == 0 {
            return None;
        }
        let row = filtered_index / self.cols;
        let col = filtered_index % self.cols;
        if row < self.scroll_row || row >= self.scroll_row + self.visible_rows {
            return None;
        }
        self.cell_rect(row - self.scroll_row, col)
    }

    /// Hit-tests `(px, py)` against all currently visible inventory cells and
    /// returns the matching index in `0..filtered_count`.
    #[must_use]
    pub fn hit_test_cell(&self, px: f32, py: f32, filtered_count: usize) -> Option<usize> {
        if !self.valid || filtered_count == 0 || self.cols == 0 {
            return None;
        }
        for vrow in 0..self.visible_rows {
            let abs_row = self.scroll_row + vrow;
            for col in 0..self.cols {
                let idx = abs_row * self.cols + col;
                if idx >= filtered_count {
                    return None;
                }
                if let Some(rect) = self.cell_rect(vrow, col) {
                    if rect.contains(px, py) {
                        return Some(idx);
                    }
                }
            }
        }
        None
    }

    /// Hit-tests `(px, py)` against the 9 target-slot selector boxes.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)]
    pub fn hit_test_hotbar_slot(&self, px: f32, py: f32) -> Option<u8> {
        if !self.valid {
            return None;
        }
        for (i, rect) in self.hotbar_slots.iter().enumerate() {
            if rect.contains(px, py) {
                return Some(i as u8);
            }
        }
        None
    }
}

/// Computes the deterministic creative inventory layout for
/// `(viewport_width, viewport_height, filtered_count, scroll_row)`.
#[must_use]
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn compute_inventory_layout(
    viewport_width: u32,
    viewport_height: u32,
    filtered_count: usize,
    scroll_row: usize,
) -> InventoryLayout {
    let scale = ui_scale(viewport_width, viewport_height);
    if scale <= 0.0 {
        return empty_inventory_layout();
    }

    let vw = viewport_width as f32;
    let vh = viewport_height as f32;
    let pad = (8.0 * scale).min(vw * 0.04).min(vh * 0.04);
    let panel_w = (vw * 0.78).clamp(
        vw.min(260.0),
        (540.0 * scale).min(vw - pad * 2.0).max(vw.min(260.0)),
    );
    let panel_h = (vh * 0.82).clamp(
        vh.min(200.0),
        (420.0 * scale).min(vh - pad * 2.0).max(vh.min(200.0)),
    );
    let panel_x = ((vw - panel_w) * 0.5).max(0.0);
    let panel_y = ((vh - panel_h) * 0.5).max(0.0);
    let panel = LayoutRect::new(panel_x, panel_y, panel_w, panel_h);

    let title_h = text_height(scale);
    let title_y = panel_y + pad;

    let search_h = safe_clamp(14.0 * scale, 12.0, panel_h * 0.14);
    let search_y = title_y + title_h + pad * 0.6;
    let search_box = LayoutRect::new(
        panel_x + pad,
        search_y,
        (panel_w - pad * 2.0).max(16.0),
        search_h,
    );

    let footer_h = safe_clamp(13.0 * scale, 11.0, panel_h * 0.12);
    let slot_h = safe_clamp(14.0 * scale, 12.0, panel_h * 0.12);
    let footer_y = panel_y + panel_h - pad - footer_h;
    let hotbar_y = footer_y - pad * 0.5 - slot_h;

    let grid_top = search_y + search_h + pad * 0.6;
    let grid_bottom = (hotbar_y - pad * 0.5).max(grid_top + 16.0);
    let grid_avail_h = (grid_bottom - grid_top).max(16.0);
    let scroll_w = (6.0 * scale).min(16.0);
    let grid_avail_w = (panel_w - pad * 2.0 - scroll_w - pad * 0.5).max(16.0);

    let cell_gap = (4.0 * scale).min(8.0);
    let desired_cell = safe_clamp(24.0 * scale, 16.0, grid_avail_w.min(grid_avail_h));
    let step = desired_cell + cell_gap;
    let cols = (((grid_avail_w + cell_gap) / step).floor() as usize).clamp(1, 12);
    let visible_rows = (((grid_avail_h + cell_gap) / step).floor() as usize).clamp(1, 10);

    let used_grid_w = (cols as f32) * desired_cell + ((cols - 1) as f32) * cell_gap;
    let used_grid_h = (visible_rows as f32) * desired_cell + ((visible_rows - 1) as f32) * cell_gap;
    let grid_x = panel_x + pad + ((grid_avail_w - used_grid_w) * 0.5).max(0.0);
    let grid_area = LayoutRect::new(grid_x, grid_top, used_grid_w, used_grid_h);

    let total_rows = if filtered_count == 0 {
        0
    } else {
        filtered_count.div_ceil(cols)
    };
    let max_scroll_row = total_rows.saturating_sub(visible_rows);
    let clamped_scroll = scroll_row.min(max_scroll_row);

    let (scrollbar_track, scrollbar_thumb) = compute_scrollbar(
        panel_x + panel_w - pad - scroll_w,
        grid_top,
        scroll_w,
        used_grid_h,
        visible_rows,
        total_rows,
        clamped_scroll,
        max_scroll_row,
    );
    let footer_rect = LayoutRect::new(
        panel_x + pad,
        footer_y,
        (panel_w - pad * 2.0).max(16.0),
        footer_h,
    );
    let hotbar_slots = compute_hotbar_strip(panel_x, panel_w, pad, hotbar_y, slot_h, scale);

    InventoryLayout {
        valid: true,
        scale,
        panel,
        title_y,
        search_box,
        grid_area,
        cols,
        visible_rows,
        total_rows,
        scroll_row: clamped_scroll,
        max_scroll_row,
        cell_size: desired_cell,
        cell_gap,
        scrollbar_track,
        scrollbar_thumb,
        footer_rect,
        hotbar_slots,
    }
}

/// Deterministic layout geometry for [`crate::Screen::Settings`].
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct SettingsLayout {
    /// `false` when the viewport is degenerate (`0×0`).
    pub valid: bool,
    /// Text/UI scale factor.
    pub scale: f32,
    /// Outer modal panel rectangle.
    pub panel: LayoutRect,
    /// Vertical anchor for the title text.
    pub title_y: f32,
    /// Row rectangles for [`SettingsRow::ALL`] (`Fov`, `Sensitivity`, `DayLength`, `Back`).
    pub rows: [LayoutRect; SettingsRow::ALL.len()],
    /// Decrement (`-`) button rectangles for the 3 adjustable settings rows.
    pub minus_buttons: [LayoutRect; 3],
    /// Increment (`+`) button rectangles for the 3 adjustable settings rows.
    pub plus_buttons: [LayoutRect; 3],
}

/// Computes the deterministic settings layout for `(viewport_width, viewport_height)`.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn compute_settings_layout(viewport_width: u32, viewport_height: u32) -> SettingsLayout {
    let scale = ui_scale(viewport_width, viewport_height);
    if scale <= 0.0 {
        return SettingsLayout {
            valid: false,
            scale: 0.0,
            panel: LayoutRect::default(),
            title_y: 0.0,
            rows: [LayoutRect::default(); SettingsRow::ALL.len()],
            minus_buttons: [LayoutRect::default(); 3],
            plus_buttons: [LayoutRect::default(); 3],
        };
    }

    let vw = viewport_width as f32;
    let vh = viewport_height as f32;
    let pad = (10.0 * scale).min(vw * 0.04).min(vh * 0.04);
    let row_count = SettingsRow::ALL.len();
    let title_h = text_height(scale);
    let row_h = safe_clamp(
        22.0 * scale,
        16.0,
        (vh - pad * 4.0 - title_h) / (row_count as f32 + 1.0),
    );
    let gap = (6.0 * scale).min(14.0);
    let row_w = (240.0 * scale).min((vw - pad * 4.0).max(80.0));

    let rows_total_h = row_h * (row_count as f32) + gap * ((row_count - 1) as f32);
    let panel_w = (row_w + pad * 2.0).min(vw);
    let panel_h = (title_h + pad + rows_total_h + pad * 2.0).min(vh);
    let panel_x = ((vw - panel_w) * 0.5).max(0.0);
    let panel_y = ((vh - panel_h) * 0.5).max(0.0);
    let title_y = panel_y + pad;
    let first_y = title_y + title_h + pad;
    let row_x = panel_x + (panel_w - row_w) * 0.5;

    let mut rows = [LayoutRect::default(); SettingsRow::ALL.len()];
    let mut minus_buttons = [LayoutRect::default(); 3];
    let mut plus_buttons = [LayoutRect::default(); 3];
    let step_btn_w = (row_h * 0.9).min(row_w * 0.2);

    for (i, row_rect) in rows.iter_mut().enumerate() {
        let ry = first_y + (i as f32) * (row_h + gap);
        *row_rect = LayoutRect::new(row_x, ry, row_w, row_h);
        if i < 3 {
            let plus_x = row_x + row_w - step_btn_w;
            let minus_x = (plus_x - step_btn_w - 4.0 * scale).max(row_x);
            minus_buttons[i] = LayoutRect::new(minus_x, ry, step_btn_w, row_h);
            plus_buttons[i] = LayoutRect::new(plus_x, ry, step_btn_w, row_h);
        }
    }

    SettingsLayout {
        valid: true,
        scale,
        panel: LayoutRect::new(panel_x, panel_y, panel_w, panel_h),
        title_y,
        rows,
        minus_buttons,
        plus_buttons,
    }
}

/// Deterministic layout geometry for [`crate::Screen::Death`].
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct DeathLayout {
    /// `false` when the viewport is degenerate (`0×0`).
    pub valid: bool,
    /// Base UI scale factor.
    pub scale: f32,
    /// Scale factor for the `"You died"` heading.
    pub title_scale: f32,
    /// Vertical anchor for the `"You died"` heading.
    pub title_y: f32,
    /// Clickable `"Respawn"` button rectangle.
    pub respawn_button: LayoutRect,
}

/// Computes the deterministic death screen layout for `(viewport_width, viewport_height)`.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn compute_death_layout(viewport_width: u32, viewport_height: u32) -> DeathLayout {
    let scale = ui_scale(viewport_width, viewport_height);
    if scale <= 0.0 {
        return DeathLayout {
            valid: false,
            scale: 0.0,
            title_scale: 0.0,
            title_y: 0.0,
            respawn_button: LayoutRect::default(),
        };
    }

    let vw = viewport_width as f32;
    let vh = viewport_height as f32;
    let title_scale = (scale * 2.0).min(8.0);
    let title_h = text_height(title_scale);
    let btn_w = (160.0 * scale).min((vw * 0.7).max(40.0));
    let btn_h = safe_clamp(24.0 * scale, 18.0, vh * 0.25);
    let gap = (18.0 * scale).min(vh * 0.12);
    let total_h = title_h + gap + btn_h;
    let title_y = ((vh - total_h) * 0.5).max(0.0);
    let btn_x = ((vw - btn_w) * 0.5).max(0.0);
    let btn_y = title_y + title_h + gap;

    DeathLayout {
        valid: true,
        scale,
        title_scale,
        title_y,
        respawn_button: LayoutRect::new(btn_x, btn_y, btn_w, btn_h),
    }
}

/// Deterministic layout geometry for [`crate::Screen::Help`].
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct HelpLayout {
    /// `false` when the viewport is degenerate (`0×0`).
    pub valid: bool,
    /// Text/UI scale factor.
    pub scale: f32,
    /// Outer modal panel rectangle.
    pub panel: LayoutRect,
    /// Vertical anchor for the `"CONTROLS"` heading.
    pub title_y: f32,
    /// Left X anchor for the help text lines.
    pub lines_x: f32,
    /// Top Y anchor for the first help text line.
    pub lines_y: f32,
    /// Vertical pitch between consecutive help lines.
    pub line_step: f32,
    /// Clickable `"Back"` button rectangle.
    pub back_button: LayoutRect,
}

/// Computes the deterministic help screen layout for `(viewport_width, viewport_height)`.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn compute_help_layout(viewport_width: u32, viewport_height: u32) -> HelpLayout {
    let scale = ui_scale(viewport_width, viewport_height);
    if scale <= 0.0 {
        return HelpLayout {
            valid: false,
            scale: 0.0,
            panel: LayoutRect::default(),
            title_y: 0.0,
            lines_x: 0.0,
            lines_y: 0.0,
            line_step: 0.0,
            back_button: LayoutRect::default(),
        };
    }

    let vw = viewport_width as f32;
    let vh = viewport_height as f32;
    let pad = (10.0 * scale).min(vw * 0.04).min(vh * 0.04);
    let title_h = text_height(scale);
    let line_step = ((FONT_LINE_HEIGHT as f32) + 2.0) * scale;
    let btn_h = safe_clamp(20.0 * scale, 16.0, vh * 0.14);
    let lines_h = line_step * (HELP_LINES.len() as f32);

    let panel_w = (260.0 * scale).min((vw - pad * 2.0).max(80.0));
    let panel_h = (title_h + pad + lines_h + pad + btn_h + pad * 2.0).min(vh);
    let panel_x = ((vw - panel_w) * 0.5).max(0.0);
    let panel_y = ((vh - panel_h) * 0.5).max(0.0);

    let title_y = panel_y + pad;
    let lines_x = panel_x + pad;
    let lines_y = title_y + title_h + pad * 0.8;
    let btn_w = (100.0 * scale).min((panel_w - pad * 2.0).max(40.0));
    let btn_x = panel_x + (panel_w - btn_w) * 0.5;
    let btn_y = (panel_y + panel_h - pad - btn_h).max(lines_y);

    HelpLayout {
        valid: true,
        scale,
        panel: LayoutRect::new(panel_x, panel_y, panel_w, panel_h),
        title_y,
        lines_x,
        lines_y,
        line_step,
        back_button: LayoutRect::new(btn_x, btn_y, btn_w, btn_h),
    }
}

/// Deterministic layout geometry for in-game HUD extras ([`crate::Screen::None`]).
///
/// Crosshair and hotbar are owned by `zc-render` / the viewer and are
/// deliberately excluded here.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct HudLayout {
    /// `false` when the viewport is degenerate (`0×0`).
    pub valid: bool,
    /// Text/UI scale factor.
    pub scale: f32,
    /// Bounding rectangles for the 10 hearts above the bottom-center hotbar.
    pub hearts: [LayoutRect; HEART_COUNT],
    /// Top-left anchor for the optional debug text line.
    pub debug_pos: (f32, f32),
    /// Top-right anchor (right edge, top edge) for the recording badge.
    pub rec_right_top: (f32, f32),
    /// Track rectangle for the replay playback progress bar.
    pub playback_track: LayoutRect,
    /// Bottom-left bar rectangle for command input.
    pub command_bar: LayoutRect,
    /// Vertical anchor for centered toast banners.
    pub toast_y: f32,
}

/// Computes the deterministic HUD extras layout for `(viewport_width, viewport_height)`.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn compute_hud_layout(viewport_width: u32, viewport_height: u32) -> HudLayout {
    let scale = ui_scale(viewport_width, viewport_height);
    if scale <= 0.0 {
        return HudLayout {
            valid: false,
            scale: 0.0,
            hearts: [LayoutRect::default(); HEART_COUNT],
            debug_pos: (0.0, 0.0),
            rec_right_top: (0.0, 0.0),
            playback_track: LayoutRect::default(),
            command_bar: LayoutRect::default(),
            toast_y: 0.0,
        };
    }

    let vw = viewport_width as f32;
    let vh = viewport_height as f32;
    let margin = (8.0 * scale).min(vw * 0.03).min(vh * 0.03);

    // Reserve bottom 36*scale px for the viewer's own hotbar.
    let hotbar_reserve = (36.0 * scale).min(vh * 0.25);
    let heart_size = (8.0 * scale).min((vw * 0.4) / (HEART_COUNT as f32));
    let heart_gap = (2.0 * scale).min(4.0);
    let hearts_total_w = heart_size * (HEART_COUNT as f32) + heart_gap * ((HEART_COUNT - 1) as f32);
    // Align hearts with the left half of the bottom-center hotbar band.
    let hearts_x = ((vw - hearts_total_w) * 0.5).max(margin);
    let hearts_y = (vh - hotbar_reserve - heart_size - margin * 0.5).max(margin);

    let mut hearts = [LayoutRect::default(); HEART_COUNT];
    for (i, rect) in hearts.iter_mut().enumerate() {
        *rect = LayoutRect::new(
            hearts_x + (i as f32) * (heart_size + heart_gap),
            hearts_y,
            heart_size,
            heart_size,
        );
    }

    let debug_pos = (margin, margin);
    let rec_right_top = (vw - margin, margin);

    let pb_w = (220.0 * scale).min((vw - margin * 2.0).max(40.0));
    let pb_h = (8.0 * scale).clamp(6.0, 20.0);
    let pb_x = ((vw - pb_w) * 0.5).max(0.0);
    let pb_y = margin + text_height(scale) + margin * 1.2;
    let playback_track = LayoutRect::new(pb_x, pb_y, pb_w, pb_h);

    let cmd_h = safe_clamp(14.0 * scale, 12.0, vh * 0.12);
    let cmd_w = (vw - margin * 2.0).max(40.0);
    let cmd_y = (vh - cmd_h - margin).max(0.0);
    let command_bar = LayoutRect::new(margin, cmd_y, cmd_w, cmd_h);

    let toast_y = (pb_y + pb_h + margin * 2.0).min(vh * 0.35);

    HudLayout {
        valid: true,
        scale,
        hearts,
        debug_pos,
        rec_right_top,
        playback_track,
        command_bar,
        toast_y,
    }
}

#[allow(clippy::cast_precision_loss, clippy::too_many_arguments)]
fn compute_scrollbar(
    track_x: f32,
    grid_top: f32,
    scroll_w: f32,
    used_grid_h: f32,
    visible_rows: usize,
    total_rows: usize,
    clamped_scroll: usize,
    max_scroll_row: usize,
) -> (Option<LayoutRect>, Option<LayoutRect>) {
    if total_rows <= visible_rows {
        return (None, None);
    }
    let track = LayoutRect::new(track_x, grid_top, scroll_w, used_grid_h);
    let frac = (visible_rows as f32) / (total_rows as f32);
    let thumb_h = safe_clamp(used_grid_h * frac, 10.0, used_grid_h);
    let travel = (used_grid_h - thumb_h).max(0.0);
    let ratio = if max_scroll_row == 0 {
        0.0
    } else {
        (clamped_scroll as f32) / (max_scroll_row as f32)
    };
    let thumb = LayoutRect::new(track_x, grid_top + travel * ratio, scroll_w, thumb_h);
    (Some(track), Some(thumb))
}

#[allow(clippy::cast_precision_loss)]
fn compute_hotbar_strip(
    panel_x: f32,
    panel_w: f32,
    pad: f32,
    hotbar_y: f32,
    slot_h: f32,
    scale: f32,
) -> [LayoutRect; HOTBAR_SLOTS] {
    let slot_gap = (3.0 * scale).min(6.0);
    let max_slot_w = ((panel_w - pad * 2.0 - slot_gap * ((HOTBAR_SLOTS - 1) as f32))
        / (HOTBAR_SLOTS as f32))
        .max(8.0);
    let slot_w = slot_h.min(max_slot_w);
    let hotbar_total_w = slot_w * (HOTBAR_SLOTS as f32) + slot_gap * ((HOTBAR_SLOTS - 1) as f32);
    let hotbar_x = panel_x + (panel_w - hotbar_total_w) * 0.5;
    let mut hotbar_slots = [LayoutRect::default(); HOTBAR_SLOTS];
    for (i, rect) in hotbar_slots.iter_mut().enumerate() {
        *rect = LayoutRect::new(
            hotbar_x + (i as f32) * (slot_w + slot_gap),
            hotbar_y,
            slot_w,
            slot_h,
        );
    }
    hotbar_slots
}

fn empty_inventory_layout() -> InventoryLayout {
    InventoryLayout {
        valid: false,
        scale: 0.0,
        panel: LayoutRect::default(),
        title_y: 0.0,
        search_box: LayoutRect::default(),
        grid_area: LayoutRect::default(),
        cols: 0,
        visible_rows: 0,
        total_rows: 0,
        scroll_row: 0,
        max_scroll_row: 0,
        cell_size: 0.0,
        cell_gap: 0.0,
        scrollbar_track: None,
        scrollbar_thumb: None,
        footer_rect: LayoutRect::default(),
        hotbar_slots: [LayoutRect::default(); HOTBAR_SLOTS],
    }
}

fn safe_clamp(val: f32, lo: f32, hi: f32) -> f32 {
    if !val.is_finite() || !lo.is_finite() || !hi.is_finite() {
        return 0.0;
    }
    if hi < lo {
        hi.max(0.0)
    } else {
        val.clamp(lo, hi)
    }
}
