//! Core `f64` math types (`Vec3`, `Aabb`) and contact tolerances for `zc-physics`.

use std::ops::{Add, Div, Mul, Neg, Sub};
use zc_world::BlockPos;

use crate::constants::{PLAYER_HEIGHT, PLAYER_WIDTH};

/// Separation epsilon (in blocks) used to prevent 1-ULP floating-point drift
/// from snagging on adjacent flush block faces.
pub const CONTACT_EPS: f64 = 1.0e-7;

/// Downward probe distance (in blocks) used to confirm resting ground support
/// when vertical displacement is zero or non-positive.
pub const GROUND_PROBE_EPS: f64 = 1.0e-5;

/// Converts an `f64` coordinate to an `i32` block index via floor, clamping to
/// the representable `i32` range.
#[inline]
#[must_use]
#[allow(clippy::cast_possible_truncation)]
pub(crate) fn floor_to_i32(value: f64) -> i32 {
    let floored = value.floor();
    if floored <= f64::from(i32::MIN) {
        i32::MIN
    } else if floored >= f64::from(i32::MAX) {
        i32::MAX
    } else {
        floored as i32
    }
}

/// Three-dimensional vector in Y-up right-handed world space (1 unit = 1 block).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Vec3 {
    /// East-west component in blocks.
    pub x: f64,
    /// Vertical component in blocks (Y-up).
    pub y: f64,
    /// North-south component in blocks.
    pub z: f64,
}

impl Vec3 {
    /// Zero vector `(0.0, 0.0, 0.0)`.
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
    /// Unit vector `(1.0, 1.0, 1.0)`.
    pub const ONE: Self = Self::new(1.0, 1.0, 1.0);
    /// Unit `+X` vector.
    pub const X: Self = Self::new(1.0, 0.0, 0.0);
    /// Unit `+Y` vector.
    pub const Y: Self = Self::new(0.0, 1.0, 0.0);
    /// Unit `+Z` vector.
    pub const Z: Self = Self::new(0.0, 0.0, 1.0);

    /// Constructs a new `Vec3`.
    #[inline]
    #[must_use]
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    /// Constructs a `Vec3` with all components set to `v`.
    #[inline]
    #[must_use]
    pub const fn splat(v: f64) -> Self {
        Self { x: v, y: v, z: v }
    }

    /// Multiplies all components by a scalar.
    #[inline]
    #[must_use]
    pub fn scale(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    /// Dot product of `self` and `rhs`.
    #[inline]
    #[must_use]
    pub fn dot(self, rhs: Self) -> f64 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }

    /// Squared Euclidean length.
    #[inline]
    #[must_use]
    pub fn length_squared(self) -> f64 {
        self.dot(self)
    }

    /// Euclidean length.
    #[inline]
    #[must_use]
    pub fn length(self) -> f64 {
        self.length_squared().sqrt()
    }

    /// Returns a unit-length vector in the same direction, or `None` if `self`
    /// has zero length or contains non-finite components.
    #[inline]
    #[must_use]
    pub fn normalized(self) -> Option<Self> {
        if !self.is_finite() {
            return None;
        }
        let len = self.length();
        if len == 0.0 || !len.is_finite() {
            return None;
        }
        Some(self.scale(1.0 / len))
    }

    /// Component-wise minimum.
    #[inline]
    #[must_use]
    pub fn min(self, rhs: Self) -> Self {
        Self::new(self.x.min(rhs.x), self.y.min(rhs.y), self.z.min(rhs.z))
    }

    /// Component-wise maximum.
    #[inline]
    #[must_use]
    pub fn max(self, rhs: Self) -> Self {
        Self::new(self.x.max(rhs.x), self.y.max(rhs.y), self.z.max(rhs.z))
    }

    /// Component-wise absolute value.
    #[inline]
    #[must_use]
    pub fn abs(self) -> Self {
        Self::new(self.x.abs(), self.y.abs(), self.z.abs())
    }

    /// Returns `true` iff all three components are finite.
    #[inline]
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    /// Floors each component into the containing integer `BlockPos`.
    #[inline]
    #[must_use]
    pub fn block_pos(self) -> BlockPos {
        BlockPos::new(
            floor_to_i32(self.x),
            floor_to_i32(self.y),
            floor_to_i32(self.z),
        )
    }
}

impl Add for Vec3 {
    type Output = Self;

    #[inline]
    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl Sub for Vec3 {
    type Output = Self;

    #[inline]
    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl Neg for Vec3 {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self::Output {
        Self::new(-self.x, -self.y, -self.z)
    }
}

impl Mul<f64> for Vec3 {
    type Output = Self;

    #[inline]
    fn mul(self, rhs: f64) -> Self::Output {
        self.scale(rhs)
    }
}

impl Div<f64> for Vec3 {
    type Output = Self;

    #[inline]
    fn div(self, rhs: f64) -> Self::Output {
        Self::new(self.x / rhs, self.y / rhs, self.z / rhs)
    }
}

/// Axis-aligned bounding box stored as world-space `min` and `max` corners.
///
/// Entity position convention is **feet-centre**: `(x, z)` is the horizontal
/// centre and `y = min.y` is the bottom of the feet.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Aabb {
    /// Minimum (lowest) corner in world space.
    pub min: Vec3,
    /// Maximum (highest) corner in world space.
    pub max: Vec3,
}

impl Aabb {
    /// Constructs an `Aabb` from explicit `min` and `max` corners.
    ///
    /// # Panics
    /// Panics in debug builds if `min` exceeds `max` on any axis.
    #[inline]
    #[must_use]
    pub fn new(min: Vec3, max: Vec3) -> Self {
        debug_assert!(
            min.x <= max.x && min.y <= max.y && min.z <= max.z,
            "Aabb min ({min:?}) must be <= max ({max:?})"
        );
        Self { min, max }
    }

    /// Constructs an `Aabb` from a feet-centre position, horizontal `width`
    /// (shared across X and Z), and vertical `height`.
    #[inline]
    #[must_use]
    pub fn from_feet_center(feet: Vec3, width: f64, height: f64) -> Self {
        let half_w = width * 0.5;
        Self::new(
            Vec3::new(feet.x - half_w, feet.y, feet.z - half_w),
            Vec3::new(feet.x + half_w, feet.y + height, feet.z + half_w),
        )
    }

    /// Constructs the standard player `Aabb` (`0.6 × 1.8 × 0.6`) from feet-centre.
    #[inline]
    #[must_use]
    pub fn from_player_feet(feet: Vec3) -> Self {
        Self::from_feet_center(feet, PLAYER_WIDTH, PLAYER_HEIGHT)
    }

    /// Constructs the unit-cube `Aabb` occupying `pos` (`[x, x+1] × [y, y+1] × [z, z+1]`).
    #[inline]
    #[must_use]
    pub fn unit_cube(pos: BlockPos) -> Self {
        let min = Vec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z));
        Self::new(min, min + Vec3::ONE)
    }

    /// Translates a local `[0, 1]^3` block-space `Aabb` into world space at `pos`.
    #[inline]
    #[must_use]
    pub fn from_block_local(pos: BlockPos, local: Self) -> Self {
        let origin = Vec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z));
        Self::new(origin + local.min, origin + local.max)
    }

    /// Returns the `min` corner.
    #[inline]
    #[must_use]
    pub const fn min(self) -> Vec3 {
        self.min
    }

    /// Returns the `max` corner.
    #[inline]
    #[must_use]
    pub const fn max(self) -> Vec3 {
        self.max
    }

    /// Returns the dimensions `(max - min)`.
    #[inline]
    #[must_use]
    pub fn size(self) -> Vec3 {
        self.max - self.min
    }

    /// Returns the geometric centre of the box.
    #[inline]
    #[must_use]
    pub fn center(self) -> Vec3 {
        Vec3::new(
            f64::midpoint(self.min.x, self.max.x),
            f64::midpoint(self.min.y, self.max.y),
            f64::midpoint(self.min.z, self.max.z),
        )
    }

    /// Returns the feet-centre position `((min.x + max.x) * 0.5, min.y, (min.z + max.z) * 0.5)`.
    #[inline]
    #[must_use]
    pub fn feet_center(self) -> Vec3 {
        Vec3::new(
            f64::midpoint(self.min.x, self.max.x),
            self.min.y,
            f64::midpoint(self.min.z, self.max.z),
        )
    }

    /// Translates the box by `delta`.
    #[inline]
    #[must_use]
    pub fn offset(self, delta: Vec3) -> Self {
        Self {
            min: self.min + delta,
            max: self.max + delta,
        }
    }

    /// Expands the box symmetrically outward on both sides by `amount` per axis.
    /// Negative components shrink along that axis (clamped so `min <= max`).
    #[inline]
    #[must_use]
    pub fn expand(self, amount: Vec3) -> Self {
        let min = self.min - amount;
        let max = self.max + amount;
        Self::new(
            Vec3::new(min.x.min(max.x), min.y.min(max.y), min.z.min(max.z)),
            Vec3::new(min.x.max(max.x), min.y.max(max.y), min.z.max(max.z)),
        )
    }

    /// Shrinks the box symmetrically inward on both sides by `amount` per axis.
    /// Clamps to the midpoint if `2 * amount` exceeds the box size on an axis.
    #[inline]
    #[must_use]
    pub fn shrink(self, amount: Vec3) -> Self {
        let c = self.center();
        let min = Vec3::new(
            (self.min.x + amount.x).min(c.x),
            (self.min.y + amount.y).min(c.y),
            (self.min.z + amount.z).min(c.z),
        );
        let max = Vec3::new(
            (self.max.x - amount.x).max(c.x),
            (self.max.y - amount.y).max(c.y),
            (self.max.z - amount.z).max(c.z),
        );
        Self::new(min, max)
    }

    /// Returns `true` iff `self` and `other` have strictly positive overlap on
    /// all three axes (touching faces do not count as intersecting).
    #[inline]
    #[must_use]
    pub fn intersects(self, other: Self) -> bool {
        self.min.x < other.max.x
            && self.max.x > other.min.x
            && self.min.y < other.max.y
            && self.max.y > other.min.y
            && self.min.z < other.max.z
            && self.max.z > other.min.z
    }

    /// Returns `true` iff `self` and `other` overlap by more than `eps` on all
    /// three axes.
    #[inline]
    #[must_use]
    pub fn intersects_with_eps(self, other: Self, eps: f64) -> bool {
        self.min.x < other.max.x - eps
            && self.max.x > other.min.x + eps
            && self.min.y < other.max.y - eps
            && self.max.y > other.min.y + eps
            && self.min.z < other.max.z - eps
            && self.max.z > other.min.z + eps
    }

    /// Returns `true` iff `point` lies inside or on the boundary of `self`.
    #[inline]
    #[must_use]
    pub fn contains_point(self, point: Vec3) -> bool {
        point.x >= self.min.x
            && point.x <= self.max.x
            && point.y >= self.min.y
            && point.y <= self.max.y
            && point.z >= self.min.z
            && point.z <= self.max.z
    }

    /// Returns `true` iff all min and max coordinates are finite.
    #[inline]
    #[must_use]
    pub fn is_finite(self) -> bool {
        self.min.is_finite() && self.max.is_finite()
    }
}
