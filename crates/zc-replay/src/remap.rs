use crate::error::ReplayError;
use crate::types::canon_f64;
use crate::MAX_TIME_REMAP_POINTS;

/// Control point mapping a playback `replay_tick` to a recorded `source_tick`.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct TimeRemapPoint {
    /// `replay_tick`.
    pub replay_tick: f64,
    /// `source_tick`.
    pub source_tick: f64,
}

/// Validates and canonicalizes a `TimeRemapPoint`.
pub(crate) fn validate_remap_point(pt: TimeRemapPoint) -> Result<TimeRemapPoint, ReplayError> {
    let replay_tick = canon_f64(pt.replay_tick, "time_remap.replay_tick")?;
    if replay_tick < 0.0 {
        return Err(ReplayError::NegativeValue {
            field: "time_remap.replay_tick",
        });
    }
    let source_tick = canon_f64(pt.source_tick, "time_remap.source_tick")?;
    if source_tick < 0.0 {
        return Err(ReplayError::NegativeValue {
            field: "time_remap.source_tick",
        });
    }
    Ok(TimeRemapPoint {
        replay_tick,
        source_tick,
    })
}

/// Piecewise-linear time remap curve (`replay_tick -> source_tick`) for slow-motion,
/// freeze-frame, or fast-forward playback.
///
/// Control points must have strictly increasing `replay_tick` (`p[i].replay_tick < p[i+1].replay_tick`)
/// and non-decreasing `source_tick` (`p[i].source_tick <= p[i+1].source_tick`).
/// An empty `TimeRemap` represents the identity mapping (`t -> t.max(0.0)`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TimeRemap {
    points: Vec<TimeRemapPoint>,
}

impl TimeRemap {
    /// Creates an identity time remap (no control points).
    #[must_use]
    pub const fn identity() -> Self {
        Self { points: Vec::new() }
    }

    /// Constructs a validated `TimeRemap` from control points.
    ///
    /// # Errors
    ///
    /// Returns `ReplayError::TooManyTimeRemapPoints`, `ReplayError::NonFiniteFloat`,
    /// `ReplayError::NegativeValue`, or `ReplayError::NonMonotonicTimeRemap` on invalid input.
    pub fn new(points: Vec<TimeRemapPoint>) -> Result<Self, ReplayError> {
        if points.len() > MAX_TIME_REMAP_POINTS {
            return Err(ReplayError::TooManyTimeRemapPoints {
                count: points.len(),
                max: MAX_TIME_REMAP_POINTS,
            });
        }
        let mut remap = Self {
            points: Vec::with_capacity(points.len()),
        };
        for pt in points {
            remap.push(pt)?;
        }
        Ok(remap)
    }

    /// Appends a control point, enforcing monotonic `replay_tick` (strict) and `source_tick` (non-decreasing).
    ///
    /// # Errors
    ///
    /// Returns `ReplayError::TooManyTimeRemapPoints`, `ReplayError::NonFiniteFloat`,
    /// `ReplayError::NegativeValue`, or `ReplayError::NonMonotonicTimeRemap` on invalid input.
    pub fn push(&mut self, point: TimeRemapPoint) -> Result<(), ReplayError> {
        if self.points.len() >= MAX_TIME_REMAP_POINTS {
            return Err(ReplayError::TooManyTimeRemapPoints {
                count: self.points.len() + 1,
                max: MAX_TIME_REMAP_POINTS,
            });
        }
        let pt = validate_remap_point(point)?;
        if let Some(prev) = self.points.last() {
            if pt.replay_tick <= prev.replay_tick || pt.source_tick < prev.source_tick {
                return Err(ReplayError::NonMonotonicTimeRemap {
                    index: self.points.len(),
                });
            }
        }
        self.points.push(pt);
        Ok(())
    }

    /// Returns the validated control points slice.
    #[must_use]
    pub fn points(&self) -> &[TimeRemapPoint] {
        &self.points
    }

    /// Number of control points.
    #[must_use]
    pub fn len(&self) -> usize {
        self.points.len()
    }

    /// Returns `true` if this is the identity remap (zero control points).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    /// Evaluates the mapped `source_tick` for a given `replay_tick`.
    ///
    /// - Non-finite `replay_tick` returns `0.0`.
    /// - Empty (identity) remap returns `replay_tick.max(0.0)`.
    /// - Before the first control point or after the last control point, holds the endpoint `source_tick`.
    #[must_use]
    pub fn sample(&self, replay_tick: f64) -> f64 {
        if !replay_tick.is_finite() {
            return 0.0;
        }
        if self.points.is_empty() {
            return if replay_tick <= 0.0 { 0.0 } else { replay_tick };
        }
        let n = self.points.len();
        if n == 1 || replay_tick <= self.points[0].replay_tick {
            return self.points[0].source_tick;
        }
        if replay_tick >= self.points[n - 1].replay_tick {
            return self.points[n - 1].source_tick;
        }

        let mut lo = 0usize;
        let mut hi = n - 1;
        while lo + 1 < hi {
            let mid = lo + (hi - lo) / 2;
            if self.points[mid].replay_tick <= replay_tick {
                lo = mid;
            } else {
                hi = mid;
            }
        }

        let p0 = self.points[lo];
        let p1 = self.points[lo + 1];
        let span = p1.replay_tick - p0.replay_tick;
        let u = if span > 0.0 {
            ((replay_tick - p0.replay_tick) / span).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (p0.source_tick + (p1.source_tick - p0.source_tick) * u)
            .clamp(p0.source_tick, p1.source_tick)
    }
}
