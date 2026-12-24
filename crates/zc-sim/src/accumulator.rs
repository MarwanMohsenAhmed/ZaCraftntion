//! Fixed-timestep frame accumulator for 20 TPS simulation.

use crate::{MAX_TICKS_PER_FRAME, TICK_DT};

/// Bridges variable render frame durations (`frame_dt`) to fixed 20 TPS whole ticks.
///
/// Caps the number of ticks returned per frame (default [`MAX_TICKS_PER_FRAME`] = 5)
/// and drops excess backlog past the cap so a frame hitch cannot spiral.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct TickAccumulator {
    accumulated: f64,
    max_ticks_per_frame: u32,
}

impl TickAccumulator {
    /// Creates a new accumulator with `max_ticks_per_frame = MAX_TICKS_PER_FRAME` (5).
    #[must_use]
    pub const fn new() -> Self {
        Self {
            accumulated: 0.0,
            max_ticks_per_frame: MAX_TICKS_PER_FRAME,
        }
    }

    /// Creates a new accumulator with a custom per-frame tick cap (clamped to at least 1).
    #[must_use]
    pub const fn with_max_ticks(max_ticks: u32) -> Self {
        let clamped = if max_ticks == 0 { 1 } else { max_ticks };
        Self {
            accumulated: 0.0,
            max_ticks_per_frame: clamped,
        }
    }

    /// Advances the accumulator by `frame_dt` seconds and returns the number of
    /// whole 20 TPS ticks to run this frame.
    ///
    /// Non-finite or non-positive `frame_dt` values are ignored and return `0`.
    /// When the number of whole ticks exceeds `max_ticks_per_frame` (including
    /// overflow on huge finite `frame_dt`), the returned count is capped at
    /// `max_ticks_per_frame` and the remaining backlog is dropped (`accumulated = 0.0`).
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn advance(&mut self, frame_dt: f64) -> u32 {
        if !frame_dt.is_finite() || frame_dt <= 0.0 {
            return 0;
        }
        self.accumulated += frame_dt;
        let cap_f64 = f64::from(self.max_ticks_per_frame);
        let raw_ticks = (self.accumulated / TICK_DT).floor();
        if !self.accumulated.is_finite() || !raw_ticks.is_finite() || raw_ticks > cap_f64 {
            self.accumulated = 0.0;
            return self.max_ticks_per_frame;
        }
        if raw_ticks <= 0.0 {
            return 0;
        }
        let ticks = raw_ticks as u32;
        self.accumulated -= f64::from(ticks) * TICK_DT;
        if self.accumulated < 0.0 {
            self.accumulated = 0.0;
        }
        ticks
    }

    /// Returns the render interpolation factor in `[0.0, 1.0]` representing
    /// fractional progress toward the next simulation tick.
    #[must_use]
    pub fn alpha(&self) -> f64 {
        (self.accumulated / TICK_DT).clamp(0.0, 1.0)
    }

    /// Returns the unconsumed accumulated time in seconds.
    #[must_use]
    pub const fn accumulated_seconds(&self) -> f64 {
        self.accumulated
    }

    /// Returns the maximum number of ticks allowed per frame.
    #[must_use]
    pub const fn max_ticks_per_frame(&self) -> u32 {
        self.max_ticks_per_frame
    }

    /// Resets any leftover accumulated time to zero.
    pub fn reset(&mut self) {
        self.accumulated = 0.0;
    }
}

impl Default for TickAccumulator {
    fn default() -> Self {
        Self::new()
    }
}
