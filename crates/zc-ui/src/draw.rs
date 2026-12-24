//! Draw-list commands, layout rectangles, and text expansion.

use crate::font::rasterize_text;

/// A single renderer-agnostic 2D UI draw command in top-left pixel coordinates.
///
/// Coordinates use `x` increasing right, `y` increasing down, with `(0.0, 0.0)`
/// at the top-left corner of the viewport. Colours are linear/sRGB RGBA floats
/// in `[0.0, 1.0]` as interpreted by the host renderer.
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCmd {
    /// Solid-colour axis-aligned rectangle.
    Rect {
        /// Left edge in viewport pixels.
        x: f32,
        /// Top edge in viewport pixels.
        y: f32,
        /// Width in viewport pixels.
        w: f32,
        /// Height in viewport pixels.
        h: f32,
        /// RGBA colour `[r, g, b, a]`.
        color: [f32; 4],
    },
    /// Square texture-atlas tile icon (e.g. a block icon from the host atlas).
    Tile {
        /// Left edge in viewport pixels.
        x: f32,
        /// Top edge in viewport pixels.
        y: f32,
        /// Width and height in viewport pixels.
        size: f32,
        /// Host atlas tile identifier supplied by `UiCtx::tile_for_state`.
        tile_id: u16,
    },
    /// Bitmap text string. Call [`expand_text`] or [`expand_text_into`] to
    /// convert every `DrawCmd::Text` into run-merged [`DrawCmd::Rect`] quads
    /// using the embedded 5×7 font.
    Text {
        /// Left edge of the first glyph in viewport pixels.
        x: f32,
        /// Top edge of the first line in viewport pixels.
        y: f32,
        /// Pixel scale factor (`1.0` = 5×7 px glyphs, `2.0` = 10×14 px glyphs).
        scale: f32,
        /// Text content (ASCII `32..=126`; other characters render as `'?'`).
        text: String,
        /// RGBA colour `[r, g, b, a]`.
        color: [f32; 4],
    },
}

/// Axis-aligned layout rectangle shared by drawing and pointer hit-testing.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct LayoutRect {
    /// Left edge in viewport pixels.
    pub x: f32,
    /// Top edge in viewport pixels.
    pub y: f32,
    /// Width in viewport pixels.
    pub w: f32,
    /// Height in viewport pixels.
    pub h: f32,
}

impl LayoutRect {
    /// Creates a new layout rectangle.
    #[must_use]
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    /// Returns `true` if the point `(px, py)` lies inside `[x, x + w) × [y, y + h)`.
    ///
    /// Non-finite coordinates or non-positive dimensions always return `false`.
    #[must_use]
    pub fn contains(self, px: f32, py: f32) -> bool {
        if !px.is_finite()
            || !py.is_finite()
            || !self.x.is_finite()
            || !self.y.is_finite()
            || !self.w.is_finite()
            || !self.h.is_finite()
            || self.w <= 0.0
            || self.h <= 0.0
        {
            return false;
        }
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }

    /// Returns the centre point `(x + w * 0.5, y + h * 0.5)` of the rectangle.
    #[must_use]
    pub fn center(self) -> (f32, f32) {
        (self.x + self.w * 0.5, self.y + self.h * 0.5)
    }

    /// Converts this layout rectangle into a [`DrawCmd::Rect`] with `color`.
    #[must_use]
    pub const fn to_draw_cmd(self, color: [f32; 4]) -> DrawCmd {
        DrawCmd::Rect {
            x: self.x,
            y: self.y,
            w: self.w,
            h: self.h,
            color,
        }
    }
}

/// Expands every [`DrawCmd::Text`] in `cmds` into run-merged [`DrawCmd::Rect`]
/// quads while preserving [`DrawCmd::Rect`] and [`DrawCmd::Tile`] in exact
/// painter's order.
///
/// The returned `Vec<DrawCmd>` is guaranteed to contain zero `DrawCmd::Text`
/// entries.
#[must_use]
pub fn expand_text(cmds: &[DrawCmd]) -> Vec<DrawCmd> {
    let mut out = Vec::with_capacity(cmds.len());
    expand_text_into(cmds, &mut out);
    out
}

/// Appends `cmds` into `out`, expanding every [`DrawCmd::Text`] into run-merged
/// [`DrawCmd::Rect`] quads while preserving [`DrawCmd::Rect`] and
/// [`DrawCmd::Tile`] in exact painter's order.
///
/// Reusing `out` across frames avoids per-frame heap allocations in steady state.
pub fn expand_text_into(cmds: &[DrawCmd], out: &mut Vec<DrawCmd>) {
    for cmd in cmds {
        match cmd {
            DrawCmd::Rect { .. } | DrawCmd::Tile { .. } => out.push(cmd.clone()),
            DrawCmd::Text {
                x,
                y,
                scale,
                text,
                color,
            } => rasterize_text(*x, *y, *scale, text, *color, out),
        }
    }
}
