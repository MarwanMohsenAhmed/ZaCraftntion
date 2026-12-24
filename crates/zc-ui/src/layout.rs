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
    let pad = (10.0 * scale).min(vw * 0.04).min(vh * 0.04);
    let title_h = text_height(scale).min(vh);
    let title_gap = (8.0 * scale).min(vh * 0.03);
    let avail_for_items = (vh - pad * 4.0 - title_h - title_gap).max(0.0);

    let gap = (4.0 * scale).min((avail_for_items / (count as f32)) * 0.2);
    let raw_btn_h = ((avail_for_items - gap * ((count - 1) as f32)) / (count as f32)).max(0.0);
    let btn_h = raw_btn_h.min(22.0 * scale);
    let max_btn_w = (vw - pad * 4.0).max(0.0);
    let btn_w = (180.0 * scale).min(max_btn_w);

    let items_total_h = btn_h * (count as f32) + gap * ((count - 1) as f32);
    let panel_w = (btn_w + pad * 2.0).min(vw);
    let panel_h = (title_h + title_gap + items_total_h + pad * 2.0).min(vh);
    let panel_x = ((vw - panel_w) * 0.5).max(0.0);
    let panel_y = ((vh - panel_h) * 0.5).max(0.0);
    let title_y = (panel_y + pad).min(vh);
    let first_y = (title_y + title_h + title_gap).min(vh);
    let btn_x = (panel_x + (panel_w - btn_w) * 0.5).clamp(0.0, (vw - btn_w).max(0.0));

    let mut items = [LayoutRect::default(); PauseItem::ALL.len()];
    for (i, slot) in items.iter_mut().enumerate() {
        let raw = LayoutRect::new(btn_x, first_y + (i as f32) * (btn_h + gap), btn_w, btn_h);
        *slot = clamp_rect_to_viewport(raw, vw, vh);
    }

    PauseLayout {
        valid: true,
        scale,
        panel: clamp_rect_to_viewport(LayoutRect::new(panel_x, panel_y, panel_w, panel_h), vw, vh),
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
        let end_row = self.scroll_row.saturating_add(self.visible_rows);
        if row < self.scroll_row || row >= end_row {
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
            let abs_row = self.scroll_row.checked_add(vrow)?;
            let row_base = abs_row.checked_mul(self.cols)?;
            for col in 0..self.cols {
                let idx = row_base.checked_add(col)?;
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
    let panel = clamp_rect_to_viewport(LayoutRect::new(panel_x, panel_y, panel_w, panel_h), vw, vh);
    let inner_w = (panel.w - pad * 2.0).max(0.0);

    let title_h = text_height(scale).min(panel.h);
    let title_y = (panel.y + pad).min(vh);

    let search_h = safe_clamp(14.0 * scale, 12.0_f32.min(panel.h * 0.14), panel.h * 0.14);
    let search_y = (title_y + title_h + pad * 0.6).min(panel.y + panel.h);
    let search_box = clamp_rect_to_viewport(
        LayoutRect::new(panel.x + pad, search_y, inner_w, search_h),
        vw,
        vh,
    );

    let footer_h = safe_clamp(13.0 * scale, 11.0_f32.min(panel.h * 0.12), panel.h * 0.12);
    let slot_h = safe_clamp(14.0 * scale, 12.0_f32.min(panel.h * 0.12), panel.h * 0.12);
    let footer_y = (panel.y + panel.h - pad - footer_h).max(panel.y);
    let hotbar_y = (footer_y - pad * 0.5 - slot_h).max(panel.y);

    let grid_top = (search_box.y + search_box.h + pad * 0.6).min(hotbar_y);
    let grid_bottom = (hotbar_y - pad * 0.5).max(grid_top);
    let grid_avail_h = (grid_bottom - grid_top).max(0.0);
    let scroll_w = (6.0 * scale).min(16.0).min(inner_w * 0.25);
    let grid_avail_w = (inner_w - scroll_w - pad * 0.5).max(0.0);

    let cell_gap = (4.0 * scale).min(8.0);
    let max_cell = grid_avail_w.min(grid_avail_h);
    let desired_cell = safe_clamp(24.0 * scale, 16.0_f32.min(max_cell), max_cell);
    let (cols, visible_rows, used_grid_w, used_grid_h) = if desired_cell > 0.0 {
        let step = desired_cell + cell_gap;
        let c = (((grid_avail_w + cell_gap) / step).floor() as usize).clamp(1, 12);
        let r = (((grid_avail_h + cell_gap) / step).floor() as usize).clamp(1, 10);
        let uw = ((c as f32) * desired_cell + ((c - 1) as f32) * cell_gap).min(grid_avail_w);
        let uh = ((r as f32) * desired_cell + ((r - 1) as f32) * cell_gap).min(grid_avail_h);
        (c, r, uw, uh)
    } else {
        (1, 1, 0.0, 0.0)
    };
    let grid_x = panel.x + pad + ((grid_avail_w - used_grid_w) * 0.5).max(0.0);
    let grid_area = clamp_rect_to_viewport(
        LayoutRect::new(grid_x, grid_top, used_grid_w, used_grid_h),
        vw,
        vh,
    );

    let total_rows = if filtered_count == 0 {
        0
    } else {
        filtered_count.div_ceil(cols)
    };
    let max_scroll_row = total_rows.saturating_sub(visible_rows);
    let clamped_scroll = scroll_row.min(max_scroll_row);

    let (scrollbar_track, scrollbar_thumb) = compute_scrollbar(
        (panel.x + panel.w - pad - scroll_w).clamp(0.0, vw),
        grid_area.y,
        scroll_w,
        grid_area.h,
        visible_rows,
        total_rows,
        clamped_scroll,
        max_scroll_row,
    );
    let footer_rect = clamp_rect_to_viewport(
        LayoutRect::new(panel.x + pad, footer_y, inner_w, footer_h),
        vw,
        vh,
    );
    let hotbar_slots = compute_hotbar_strip(panel.x, panel.w, pad, hotbar_y, slot_h, scale, vw, vh);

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
        scrollbar_track: scrollbar_track.map(|r| clamp_rect_to_viewport(r, vw, vh)),
        scrollbar_thumb: scrollbar_thumb.map(|r| clamp_rect_to_viewport(r, vw, vh)),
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
    let title_h = text_height(scale).min(vh);
    let gap = (6.0 * scale).min(14.0).min(vh * 0.03);
    let max_row_h =
        ((vh - pad * 4.0 - title_h - gap * ((row_count - 1) as f32)) / (row_count as f32)).max(0.0);
    let row_h = safe_clamp(22.0 * scale, 16.0_f32.min(max_row_h), max_row_h);
    let row_w = (240.0 * scale).min((vw - pad * 4.0).max(0.0));

    let rows_total_h = row_h * (row_count as f32) + gap * ((row_count - 1) as f32);
    let panel_w = (row_w + pad * 2.0).min(vw);
    let panel_h = (title_h + pad + rows_total_h + pad * 2.0).min(vh);
    let panel_x = ((vw - panel_w) * 0.5).max(0.0);
    let panel_y = ((vh - panel_h) * 0.5).max(0.0);
    let title_y = (panel_y + pad).min(vh);
    let first_y = (title_y + title_h + pad).min(vh);
    let row_x = (panel_x + (panel_w - row_w) * 0.5).clamp(0.0, (vw - row_w).max(0.0));

    let mut rows = [LayoutRect::default(); SettingsRow::ALL.len()];
    let mut minus_buttons = [LayoutRect::default(); 3];
    let mut plus_buttons = [LayoutRect::default(); 3];
    let step_btn_w = (row_h * 0.9).min(row_w * 0.2);
    let step_gap = (4.0 * scale).min((row_w - step_btn_w * 2.0).max(0.0));

    for (i, row_rect) in rows.iter_mut().enumerate() {
        let ry = first_y + (i as f32) * (row_h + gap);
        let r = clamp_rect_to_viewport(LayoutRect::new(row_x, ry, row_w, row_h), vw, vh);
        *row_rect = r;
        if i < 3 {
            let plus_x = (r.x + r.w - step_btn_w).max(r.x);
            let minus_x = (plus_x - step_btn_w - step_gap).max(r.x);
            minus_buttons[i] =
                clamp_rect_to_viewport(LayoutRect::new(minus_x, r.y, step_btn_w, r.h), vw, vh);
            plus_buttons[i] =
                clamp_rect_to_viewport(LayoutRect::new(plus_x, r.y, step_btn_w, r.h), vw, vh);
        }
    }

    SettingsLayout {
        valid: true,
        scale,
        panel: clamp_rect_to_viewport(LayoutRect::new(panel_x, panel_y, panel_w, panel_h), vw, vh),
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
    let title_h = text_height(title_scale).min(vh);
    let btn_w = (160.0 * scale).min(vw * 0.7);
    let btn_h = safe_clamp(24.0 * scale, 18.0_f32.min(vh * 0.25), vh * 0.25);
    let gap = (18.0 * scale).min(vh * 0.12);
    let total_h = title_h + gap + btn_h;
    let title_y = ((vh - total_h) * 0.5).max(0.0);
    let btn_x = ((vw - btn_w) * 0.5).max(0.0);
    let btn_y = (title_y + title_h + gap).min((vh - btn_h).max(0.0));

    DeathLayout {
        valid: true,
        scale,
        title_scale,
        title_y,
        respawn_button: clamp_rect_to_viewport(LayoutRect::new(btn_x, btn_y, btn_w, btn_h), vw, vh),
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
    let title_h = text_height(scale).min(vh);
    let line_step = ((FONT_LINE_HEIGHT as f32) + 2.0) * scale;
    let btn_h = safe_clamp(20.0 * scale, 16.0_f32.min(vh * 0.14), vh * 0.14);
    let lines_h = line_step * (HELP_LINES.len() as f32);

    let panel_w = (260.0 * scale).min((vw - pad * 2.0).max(0.0));
    let panel_h = (title_h + pad + lines_h + pad + btn_h + pad * 2.0).min(vh);
    let panel_x = ((vw - panel_w) * 0.5).max(0.0);
    let panel_y = ((vh - panel_h) * 0.5).max(0.0);
    let panel = clamp_rect_to_viewport(LayoutRect::new(panel_x, panel_y, panel_w, panel_h), vw, vh);

    let title_y = (panel.y + pad).min(vh);
    let lines_x = (panel.x + pad).min(vw);
    let lines_y = (title_y + title_h + pad * 0.8).min(vh);
    let btn_w = (100.0 * scale).min((panel.w - pad * 2.0).max(0.0));
    let btn_x = (panel.x + (panel.w - btn_w) * 0.5).clamp(0.0, (vw - btn_w).max(0.0));
    let btn_y = (panel.y + panel.h - pad - btn_h).clamp(panel.y, (vh - btn_h).max(0.0));

    HelpLayout {
        valid: true,
        scale,
        panel,
        title_y,
        lines_x,
        lines_y,
        line_step,
        back_button: clamp_rect_to_viewport(LayoutRect::new(btn_x, btn_y, btn_w, btn_h), vw, vh),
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
    let heart_size = (8.0 * scale).min((vw * 0.4) / (HEART_COUNT as f32)).min(vh);
    let heart_gap = (2.0 * scale)
        .min(4.0)
        .min((vw * 0.4) / (HEART_COUNT as f32));
    let hearts_total_w = heart_size * (HEART_COUNT as f32) + heart_gap * ((HEART_COUNT - 1) as f32);
    // Center hearts above the bottom-center hotbar band.
    let hearts_x = ((vw - hearts_total_w) * 0.5).clamp(0.0, (vw - hearts_total_w).max(0.0));
    let hearts_y =
        (vh - hotbar_reserve - heart_size - margin * 0.5).clamp(0.0, (vh - heart_size).max(0.0));

    let mut hearts = [LayoutRect::default(); HEART_COUNT];
    for (i, rect) in hearts.iter_mut().enumerate() {
        *rect = clamp_rect_to_viewport(
            LayoutRect::new(
                hearts_x + (i as f32) * (heart_size + heart_gap),
                hearts_y,
                heart_size,
                heart_size,
            ),
            vw,
            vh,
        );
    }

    let debug_pos = (margin, margin);
    let rec_right_top = ((vw - margin).max(0.0), margin);

    let pb_w = (220.0 * scale).min((vw - margin * 2.0).max(0.0));
    let pb_h = safe_clamp(8.0 * scale, 6.0_f32.min(vh), 20.0_f32.min(vh));
    let pb_x = ((vw - pb_w) * 0.5).max(0.0);
    let pb_y = (margin + text_height(scale) + margin * 1.2).min((vh - pb_h).max(0.0));
    let playback_track = clamp_rect_to_viewport(LayoutRect::new(pb_x, pb_y, pb_w, pb_h), vw, vh);

    let cmd_h = safe_clamp(14.0 * scale, 12.0_f32.min(vh * 0.12), vh * 0.12);
    let cmd_w = (vw - margin * 2.0).max(0.0);
    let cmd_y = (vh - cmd_h - margin).max(0.0);
    let command_bar = clamp_rect_to_viewport(LayoutRect::new(margin, cmd_y, cmd_w, cmd_h), vw, vh);

    let toast_y = (playback_track.y + playback_track.h + margin * 2.0).min(vh * 0.35);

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
    if total_rows <= visible_rows || used_grid_h <= 0.0 || scroll_w <= 0.0 {
        return (None, None);
    }
    let track = LayoutRect::new(track_x, grid_top, scroll_w, used_grid_h);
    let frac = (visible_rows as f32) / (total_rows as f32);
    let thumb_h = safe_clamp(used_grid_h * frac, 10.0_f32.min(used_grid_h), used_grid_h);
    let travel = (used_grid_h - thumb_h).max(0.0);
    let ratio = if max_scroll_row == 0 {
        0.0
    } else {
        (clamped_scroll as f32) / (max_scroll_row as f32)
    };
    let thumb = LayoutRect::new(track_x, grid_top + travel * ratio, scroll_w, thumb_h);
    (Some(track), Some(thumb))
}

#[allow(clippy::cast_precision_loss, clippy::too_many_arguments)]
fn compute_hotbar_strip(
    panel_x: f32,
    panel_w: f32,
    pad: f32,
    hotbar_y: f32,
    slot_h: f32,
    scale: f32,
    vw: f32,
    vh: f32,
) -> [LayoutRect; HOTBAR_SLOTS] {
    let avail_w = (panel_w - pad * 2.0).max(0.0);
    let slot_gap = (3.0 * scale)
        .min(6.0)
        .min(avail_w / ((HOTBAR_SLOTS * 2) as f32));
    let max_slot_w =
        ((avail_w - slot_gap * ((HOTBAR_SLOTS - 1) as f32)) / (HOTBAR_SLOTS as f32)).max(0.0);
    let slot_w = slot_h.min(max_slot_w);
    let hotbar_total_w = slot_w * (HOTBAR_SLOTS as f32) + slot_gap * ((HOTBAR_SLOTS - 1) as f32);
    let hotbar_x = (panel_x + (panel_w - hotbar_total_w) * 0.5).clamp(0.0, vw);
    let mut hotbar_slots = [LayoutRect::default(); HOTBAR_SLOTS];
    for (i, rect) in hotbar_slots.iter_mut().enumerate() {
        *rect = clamp_rect_to_viewport(
            LayoutRect::new(
                hotbar_x + (i as f32) * (slot_w + slot_gap),
                hotbar_y,
                slot_w,
                slot_h,
            ),
            vw,
            vh,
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

fn clamp_rect_to_viewport(rect: LayoutRect, vw: f32, vh: f32) -> LayoutRect {
    let x = rect.x.clamp(0.0, vw);
    let y = rect.y.clamp(0.0, vh);
    let w = rect.w.max(0.0).min((vw - x).max(0.0));
    let h = rect.h.max(0.0).min((vh - y).max(0.0));
    LayoutRect::new(x, y, w, h)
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
