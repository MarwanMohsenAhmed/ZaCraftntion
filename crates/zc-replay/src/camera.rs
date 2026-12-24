use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::error::ReplayError;
use crate::types::canon_f64;
use crate::MAX_CAMERA_KEYFRAMES;

/// Minimum clamped camera vertical FOV in degrees.
pub const MIN_FOV_DEG: f64 = 30.0;
/// Maximum clamped camera vertical FOV in degrees.
pub const MAX_FOV_DEG: f64 = 110.0;
/// Minimum clamped camera pitch in radians (`-pi / 2`).
pub const MIN_PITCH_RAD: f64 = -FRAC_PI_2;
/// Maximum clamped camera pitch in radians (`+pi / 2`).
pub const MAX_PITCH_RAD: f64 = FRAC_PI_2;

/// Keyframe on a cinematic camera track.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct CameraKeyframe {
    /// `tick`.
    pub tick: u64,
    /// `pos`.
    pub pos: [f64; 3],
    /// `yaw`.
    pub yaw: f64,
    /// `pitch`.
    pub pitch: f64,
    /// `roll`.
    pub roll: f64,
    /// `fov_deg`.
    pub fov_deg: f64,
}

/// Sampled camera pose at a fractional tick.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct CameraPose {
    /// `pos`.
    pub pos: [f64; 3],
    /// `yaw`.
    pub yaw: f64,
    /// `pitch`.
    pub pitch: f64,
    /// `roll`.
    pub roll: f64,
    /// `fov_deg`.
    pub fov_deg: f64,
}

/// Wraps any finite angle in radians into `[-pi, pi)`. Returns `0.0` for non-finite inputs.
#[must_use]
pub fn wrap_angle_rad(angle: f64) -> f64 {
    if !angle.is_finite() {
        return 0.0;
    }
    let wrapped = (angle + PI).rem_euclid(TAU) - PI;
    if wrapped == 0.0 {
        0.0
    } else if wrapped >= PI {
        -PI
    } else {
        wrapped
    }
}

/// Computes the signed shortest angular displacement from `from` to `to` in `[-pi, pi)`.
/// Returns `0.0` if either input is non-finite.
#[must_use]
pub fn shortest_angle_delta(from: f64, to: f64) -> f64 {
    if !from.is_finite() || !to.is_finite() {
        return 0.0;
    }
    wrap_angle_rad(wrap_angle_rad(to) - wrap_angle_rad(from))
}

/// Clamps camera pitch to `[-pi/2, +pi/2]`.
#[must_use]
pub fn clamp_pitch(pitch: f64) -> f64 {
    pitch.clamp(MIN_PITCH_RAD, MAX_PITCH_RAD)
}

/// Clamps camera vertical FOV to `[30.0, 110.0]` degrees.
#[must_use]
pub fn clamp_fov_deg(fov_deg: f64) -> f64 {
    fov_deg.clamp(MIN_FOV_DEG, MAX_FOV_DEG)
}

/// Evaluates a 1D uniform Catmull-Rom spline (tension `0.5`) at `u in [0.0, 1.0]`.
#[must_use]
#[allow(clippy::float_cmp)] // exact endpoint short-circuit for u == 0.0 / u == 1.0
pub fn catmull_rom_f64(p0: f64, p1: f64, p2: f64, p3: f64, u: f64) -> f64 {
    if u == 0.0 {
        return p1;
    }
    if u == 1.0 {
        return p2;
    }
    let u2 = u * u;
    let u3 = u2 * u;
    0.5 * ((2.0 * p1)
        + (-p0 + p2) * u
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * u2
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * u3)
}

/// Validates and canonicalizes a `CameraKeyframe`.
pub(crate) fn validate_camera_keyframe(kf: CameraKeyframe) -> Result<CameraKeyframe, ReplayError> {
    Ok(CameraKeyframe {
        tick: kf.tick,
        pos: [
            canon_f64(kf.pos[0], "camera.pos")?,
            canon_f64(kf.pos[1], "camera.pos")?,
            canon_f64(kf.pos[2], "camera.pos")?,
        ],
        yaw: canon_f64(kf.yaw, "camera.yaw")?,
        pitch: canon_f64(kf.pitch, "camera.pitch")?,
        roll: canon_f64(kf.roll, "camera.roll")?,
        fov_deg: canon_f64(kf.fov_deg, "camera.fov_deg")?,
    })
}

/// Sorted cinematic camera track.
///
/// Keyframes are maintained in strictly ascending `tick` order. Inserting a keyframe with
/// a `tick` that already exists overwrites the earlier keyframe ("last wins").
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraTrack {
    keyframes: Vec<CameraKeyframe>,
}

impl CameraTrack {
    /// Creates an empty camera track.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            keyframes: Vec::new(),
        }
    }

    /// Builds a sorted camera track from an arbitrary slice of keyframes.
    ///
    /// Duplicate `tick` entries resolve with last-wins semantics.
    ///
    /// # Errors
    ///
    /// Returns `ReplayError::NonFiniteFloat` if any keyframe contains a non-finite float,
    /// or `ReplayError::TooManyCameraKeyframes` if unique keyframes exceed `MAX_CAMERA_KEYFRAMES`.
    pub fn from_keyframes(keyframes: &[CameraKeyframe]) -> Result<Self, ReplayError> {
        let mut track = Self::new();
        for &kf in keyframes {
            track.push(kf)?;
        }
        Ok(track)
    }

    /// Inserts or replaces a keyframe (last wins on duplicate `tick`).
    ///
    /// # Errors
    ///
    /// Returns `ReplayError::NonFiniteFloat` if any float field is non-finite,
    /// or `ReplayError::TooManyCameraKeyframes` if adding a new tick exceeds `MAX_CAMERA_KEYFRAMES`.
    pub fn push(&mut self, keyframe: CameraKeyframe) -> Result<(), ReplayError> {
        let kf = validate_camera_keyframe(keyframe)?;
        match self.keyframes.binary_search_by_key(&kf.tick, |k| k.tick) {
            Ok(idx) => {
                self.keyframes[idx] = kf;
                Ok(())
            }
            Err(idx) => {
                if self.keyframes.len() >= MAX_CAMERA_KEYFRAMES {
                    return Err(ReplayError::TooManyCameraKeyframes {
                        count: self.keyframes.len() + 1,
                        max: MAX_CAMERA_KEYFRAMES,
                    });
                }
                self.keyframes.insert(idx, kf);
                Ok(())
            }
        }
    }

    /// Returns the sorted keyframes slice.
    #[must_use]
    pub fn keyframes(&self) -> &[CameraKeyframe] {
        &self.keyframes
    }

    /// Number of keyframes in the track.
    #[must_use]
    pub fn len(&self) -> usize {
        self.keyframes.len()
    }

    /// Returns `true` if the track has no keyframes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.keyframes.is_empty()
    }

    /// Samples the camera pose at `tick_f64`.
    ///
    /// Returns `None` if the track is empty or `tick_f64` is non-finite.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn sample(&self, tick_f64: f64) -> Option<CameraPose> {
        if self.keyframes.is_empty() || !tick_f64.is_finite() {
            return None;
        }
        let n = self.keyframes.len();
        if n == 1 || tick_f64 <= self.keyframes[0].tick as f64 {
            return Some(pose_from_keyframe(self.keyframes[0]));
        }
        let last = self.keyframes[n - 1];
        if tick_f64 >= last.tick as f64 {
            return Some(pose_from_keyframe(last));
        }

        // Binary search for segment [i, i + 1] such that k[i].tick <= tick_f64 <= k[i+1].tick.
        let mut lo = 0usize;
        let mut hi = n - 1;
        while lo + 1 < hi {
            let mid = lo + (hi - lo) / 2;
            if (self.keyframes[mid].tick as f64) <= tick_f64 {
                lo = mid;
            } else {
                hi = mid;
            }
        }

        let i = lo;
        let k0 = self.keyframes[i.saturating_sub(1)];
        let k1 = self.keyframes[i];
        let k2 = self.keyframes[i + 1];
        let k3 = self.keyframes[(i + 2).min(n - 1)];

        let t1 = k1.tick as f64;
        let t2 = k2.tick as f64;
        let span = t2 - t1;
        let u = if span > 0.0 {
            ((tick_f64 - t1) / span).clamp(0.0, 1.0)
        } else {
            0.0
        };

        let pos = [
            catmull_rom_f64(k0.pos[0], k1.pos[0], k2.pos[0], k3.pos[0], u),
            catmull_rom_f64(k0.pos[1], k1.pos[1], k2.pos[1], k3.pos[1], u),
            catmull_rom_f64(k0.pos[2], k1.pos[2], k2.pos[2], k3.pos[2], u),
        ];

        let y1 = wrap_angle_rad(k1.yaw);
        let yaw = wrap_angle_rad(y1 + shortest_angle_delta(y1, k2.yaw) * u);
        let r1 = wrap_angle_rad(k1.roll);
        let roll = wrap_angle_rad(r1 + shortest_angle_delta(r1, k2.roll) * u);

        let p1 = clamp_pitch(k1.pitch);
        let p2 = clamp_pitch(k2.pitch);
        let pitch = clamp_pitch(p1 + (p2 - p1) * u);

        let f1 = clamp_fov_deg(k1.fov_deg);
        let f2 = clamp_fov_deg(k2.fov_deg);
        let fov_deg = clamp_fov_deg(f1 + (f2 - f1) * u);

        Some(CameraPose {
            pos,
            yaw,
            pitch,
            roll,
            fov_deg,
        })
    }
}

fn pose_from_keyframe(kf: CameraKeyframe) -> CameraPose {
    CameraPose {
        pos: kf.pos,
        yaw: wrap_angle_rad(kf.yaw),
        pitch: clamp_pitch(kf.pitch),
        roll: wrap_angle_rad(kf.roll),
        fov_deg: clamp_fov_deg(kf.fov_deg),
    }
}
