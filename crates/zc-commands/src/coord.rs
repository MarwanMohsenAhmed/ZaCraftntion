use std::fmt;
use zc_world::BlockPos;

/// Double-precision 3D position in world coordinates (Y-up, right-handed).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Pos3 {
    /// World X coordinate.
    pub x: f64,
    /// World Y coordinate.
    pub y: f64,
    /// World Z coordinate.
    pub z: f64,
}

impl Pos3 {
    /// Constructs a new 3D position.
    #[must_use]
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// Returns `true` if all three components are finite.
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}

/// Caller look orientation in radians, matching `zc-sim`'s Y-up right-handed convention:
/// - `yaw = 0.0` faces `-Z` (North); `+yaw` turns right toward `+X` (East).
/// - `pitch = 0.0` is horizontal; `+pitch` looks up (`+Y`).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct LookAngles {
    /// Yaw angle in radians.
    pub yaw: f64,
    /// Pitch angle in radians.
    pub pitch: f64,
}

impl LookAngles {
    /// Constructs look angles from radians.
    #[must_use]
    pub const fn new(yaw: f64, pitch: f64) -> Self {
        Self { yaw, pitch }
    }

    /// Constructs look angles from degrees.
    #[must_use]
    pub fn from_degrees(yaw_deg: f64, pitch_deg: f64) -> Self {
        Self {
            yaw: yaw_deg.to_radians(),
            pitch: pitch_deg.to_radians(),
        }
    }

    /// Returns `(yaw_deg, pitch_deg)` converted to degrees.
    #[must_use]
    pub fn to_degrees(self) -> (f64, f64) {
        (self.yaw.to_degrees(), self.pitch.to_degrees())
    }

    /// Computes the orthonormal local `(left, up, forward)` basis for `^` local coordinates.
    #[must_use]
    pub fn basis(self) -> LookBasis {
        let sin_yaw = self.yaw.sin();
        let cos_yaw = self.yaw.cos();
        let sin_pitch = self.pitch.sin();
        let cos_pitch = self.pitch.cos();

        let forward = Pos3::new(sin_yaw * cos_pitch, sin_pitch, -cos_yaw * cos_pitch);
        let left = Pos3::new(-cos_yaw, 0.0, -sin_yaw);
        // right = (cos_yaw, 0, sin_yaw); up = right x forward
        let up = Pos3::new(-sin_yaw * sin_pitch, cos_pitch, cos_yaw * sin_pitch);

        LookBasis { left, up, forward }
    }
}

/// Orthonormal local coordinate frame derived from `LookAngles`.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct LookBasis {
    /// Unit vector pointing to the caller's left (`^1 ^0 ^0`).
    pub left: Pos3,
    /// Unit vector pointing along the caller's local up (`^0 ^1 ^0`).
    pub up: Pos3,
    /// Unit vector pointing along the caller's look direction (`^0 ^0 ^1`).
    pub forward: Pos3,
}

/// Single parsed coordinate axis value.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Coordinate {
    /// Absolute world coordinate (`10.5`).
    Absolute(f64),
    /// Relative offset from caller origin (`~`, `~-2.5`).
    Relative(f64),
    /// Local offset along `(left, up, forward)` look basis (`^`, `^3.0`).
    Local(f64),
}

impl Coordinate {
    /// Returns `true` if this coordinate is `Local`.
    #[must_use]
    pub const fn is_local(self) -> bool {
        matches!(self, Self::Local(_))
    }
}

/// Three-axis parsed coordinate triple.
///
/// Invariant enforced by the parser: either all three axes are `Coordinate::Local`,
/// or none of them are.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Coords3 {
    /// X axis coordinate (or local left offset).
    pub x: Coordinate,
    /// Y axis coordinate (or local up offset).
    pub y: Coordinate,
    /// Z axis coordinate (or local forward offset).
    pub z: Coordinate,
}

impl Coords3 {
    /// Constructs a new `Coords3`.
    #[must_use]
    pub const fn new(x: Coordinate, y: Coordinate, z: Coordinate) -> Self {
        Self { x, y, z }
    }

    /// Returns `true` if all three axes are `Coordinate::Local`.
    #[must_use]
    pub const fn is_all_local(self) -> bool {
        self.x.is_local() && self.y.is_local() && self.z.is_local()
    }

    /// Returns `true` if local coordinates are mixed with non-local coordinates.
    #[must_use]
    pub const fn is_mixed_local(self) -> bool {
        let count =
            (self.x.is_local() as u8) + (self.y.is_local() as u8) + (self.z.is_local() as u8);
        count == 1 || count == 2
    }
}

/// Optional yaw/pitch rotation arguments (in degrees, `Absolute` or `Relative` only).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Rotation {
    /// Yaw angle in degrees (`Absolute` or `Relative`).
    pub yaw: Coordinate,
    /// Pitch angle in degrees (`Absolute` or `Relative`).
    pub pitch: Coordinate,
}

/// Errors produced during pure coordinate or rotation resolution.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CoordError {
    /// An input or resolved floating-point value is `NaN` or infinite.
    NonFinite,
    /// `Coords3` mixes `^` local coordinates with absolute or `~` relative coordinates.
    MixedLocalCoordinates,
    /// A `Rotation` coordinate used `^` local syntax, which is invalid for angles.
    LocalRotationUnsupported,
    /// A resolved block coordinate exceeds `i32::MIN..=i32::MAX`.
    OutOfBlockBounds,
}

impl fmt::Display for CoordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFinite => f.write_str("resolved coordinate is not finite"),
            Self::MixedLocalCoordinates => {
                f.write_str("cannot mix '^' local coordinates with absolute or '~' coordinates")
            }
            Self::LocalRotationUnsupported => {
                f.write_str("local '^' coordinates are not valid for yaw/pitch rotation")
            }
            Self::OutOfBlockBounds => {
                f.write_str("resolved block coordinate exceeds 32-bit integer bounds")
            }
        }
    }
}

impl std::error::Error for CoordError {}

/// Resolves a `Coords3` against `origin` and `look` into a world-space `Pos3`.
///
/// # Errors
/// Returns `CoordError::MixedLocalCoordinates` if local and non-local axes are mixed,
/// or `CoordError::NonFinite` if inputs or results are non-finite.
pub fn resolve_position(
    coords: Coords3,
    origin: Pos3,
    look: LookAngles,
) -> Result<Pos3, CoordError> {
    if coords.is_mixed_local() {
        return Err(CoordError::MixedLocalCoordinates);
    }
    if !origin.is_finite() || !look.yaw.is_finite() || !look.pitch.is_finite() {
        return Err(CoordError::NonFinite);
    }

    let resolved = if coords.is_all_local() {
        let (Coordinate::Local(dl), Coordinate::Local(du), Coordinate::Local(df)) =
            (coords.x, coords.y, coords.z)
        else {
            return Err(CoordError::MixedLocalCoordinates);
        };
        let basis = look.basis();
        Pos3::new(
            origin.x + basis.left.x * dl + basis.up.x * du + basis.forward.x * df,
            origin.y + basis.left.y * dl + basis.up.y * du + basis.forward.y * df,
            origin.z + basis.left.z * dl + basis.up.z * du + basis.forward.z * df,
        )
    } else {
        let rx = match coords.x {
            Coordinate::Absolute(v) => v,
            Coordinate::Relative(d) => origin.x + d,
            Coordinate::Local(_) => return Err(CoordError::MixedLocalCoordinates),
        };
        let ry = match coords.y {
            Coordinate::Absolute(v) => v,
            Coordinate::Relative(d) => origin.y + d,
            Coordinate::Local(_) => return Err(CoordError::MixedLocalCoordinates),
        };
        let rz = match coords.z {
            Coordinate::Absolute(v) => v,
            Coordinate::Relative(d) => origin.z + d,
            Coordinate::Local(_) => return Err(CoordError::MixedLocalCoordinates),
        };
        Pos3::new(rx, ry, rz)
    };

    if !resolved.is_finite() {
        return Err(CoordError::NonFinite);
    }
    Ok(resolved)
}

/// Resolves a `Coords3` to an integer `BlockPos` using floor semantics on every axis
/// (so `-0.1` floors to `-1` and `-1.5` floors to `-2`).
///
/// # Errors
/// Returns `CoordError::NonFinite` or `CoordError::MixedLocalCoordinates` on invalid inputs,
/// or `CoordError::OutOfBlockBounds` if any floored axis falls outside `i32::MIN..=i32::MAX`.
pub fn resolve_block_pos(
    coords: Coords3,
    origin: Pos3,
    look: LookAngles,
) -> Result<BlockPos, CoordError> {
    let pos = resolve_position(coords, origin, look)?;
    let bx = floor_to_i32(pos.x)?;
    let by = floor_to_i32(pos.y)?;
    let bz = floor_to_i32(pos.z)?;
    Ok(BlockPos::new(bx, by, bz))
}

/// Resolves command-line `Rotation` (in degrees, `Absolute` or `Relative`) against
/// `current` look angles (in radians) and returns the resolved `LookAngles` in radians.
///
/// Resolved yaw is wrapped into `[-180°, 180°)` (`[-π, π)`) and pitch is clamped
/// to `[-90°, 90°]` (`[-π/2, π/2]`) so repeated relative teleports cannot overflow
/// or flip the camera upside down.
///
/// # Errors
/// Returns `CoordError::LocalRotationUnsupported` if either angle is `Coordinate::Local`,
/// or `CoordError::NonFinite` if inputs or results are non-finite.
pub fn resolve_rotation(rot: Rotation, current: LookAngles) -> Result<LookAngles, CoordError> {
    if !current.yaw.is_finite() || !current.pitch.is_finite() {
        return Err(CoordError::NonFinite);
    }
    let (cur_yaw_deg, cur_pitch_deg) = current.to_degrees();
    let yaw_deg = match rot.yaw {
        Coordinate::Absolute(v) => v,
        Coordinate::Relative(d) => cur_yaw_deg + d,
        Coordinate::Local(_) => return Err(CoordError::LocalRotationUnsupported),
    };
    let pitch_deg = match rot.pitch {
        Coordinate::Absolute(v) => v,
        Coordinate::Relative(d) => cur_pitch_deg + d,
        Coordinate::Local(_) => return Err(CoordError::LocalRotationUnsupported),
    };
    if !yaw_deg.is_finite() || !pitch_deg.is_finite() {
        return Err(CoordError::NonFinite);
    }
    let wrapped_yaw = wrap_yaw_degrees(yaw_deg);
    let clamped_pitch = pitch_deg.clamp(-90.0, 90.0);
    Ok(LookAngles::from_degrees(wrapped_yaw, clamped_pitch))
}

/// Wraps an angle in degrees into the half-open interval `[-180.0, 180.0)`.
fn wrap_yaw_degrees(deg: f64) -> f64 {
    let wrapped = (deg + 180.0).rem_euclid(360.0) - 180.0;
    if wrapped == 0.0 {
        0.0
    } else {
        wrapped
    }
}

#[allow(clippy::cast_possible_truncation)]
pub(crate) fn floor_to_i32(v: f64) -> Result<i32, CoordError> {
    if !v.is_finite() {
        return Err(CoordError::NonFinite);
    }
    let floored = v.floor();
    if floored < f64::from(i32::MIN) || floored > f64::from(i32::MAX) {
        return Err(CoordError::OutOfBlockBounds);
    }
    Ok(floored as i32)
}
