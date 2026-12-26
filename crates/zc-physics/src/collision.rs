//! Swept AABB collision resolution, step-assist, and placement overlap queries.

use zc_registry::{BlockStateId, Registry};
use zc_world::{BlockPos, World, MAX_Y};

use crate::constants::STEP_HEIGHT;
use crate::math::{floor_to_i32, Aabb, Vec3, CONTACT_EPS, GROUND_PROBE_EPS};
use crate::shapes::{collision_shape, for_each_block_collision_aabb};

/// Per-face contact flags reported by [`move_and_collide`].
#[allow(clippy::struct_excessive_bools)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct AxisContacts {
    /// Contacted a collider while moving in `+X`.
    pub pos_x: bool,
    /// Contacted a collider while moving in `-X`.
    pub neg_x: bool,
    /// Contacted a collider while moving in `+Y` (ceiling).
    pub pos_y: bool,
    /// Contacted a collider while moving in `-Y` (floor).
    pub neg_y: bool,
    /// Contacted a collider while moving in `+Z`.
    pub pos_z: bool,
    /// Contacted a collider while moving in `-Z`.
    pub neg_z: bool,
}

impl AxisContacts {
    /// Returns `true` if any horizontal (`±X` or `±Z`) contact occurred.
    #[inline]
    #[must_use]
    pub const fn any_horizontal(self) -> bool {
        self.pos_x || self.neg_x || self.pos_z || self.neg_z
    }

    /// Returns `true` if any contact occurred on any axis.
    #[inline]
    #[must_use]
    pub const fn any(self) -> bool {
        self.pos_x || self.neg_x || self.pos_y || self.neg_y || self.pos_z || self.neg_z
    }
}

/// Output of [`move_and_collide`].
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct MoveResult {
    /// Resolved world-space AABB after collision and optional step-assist.
    pub aabb: Aabb,
    /// Feet-centre position of `aabb` (`aabb.feet_center()`).
    pub feet_center: Vec3,
    /// Actual displacement applied (`aabb.feet_center() - initial.feet_center()`).
    pub actual_delta: Vec3,
    /// Per-axis contact flags for the resolved movement.
    pub contacts: AxisContacts,
    /// `true` if the resolved AABB is supported from below.
    pub on_ground: bool,
    /// `true` if upward movement was blocked by a ceiling (`contacts.pos_y`).
    pub hit_head: bool,
    /// `true` if automatic step-assist elevated the entity onto a step.
    pub stepped_up: bool,
}

#[inline]
fn is_valid_aabb(aabb: Aabb) -> bool {
    aabb.is_finite()
        && aabb.min.x <= aabb.max.x
        && aabb.min.y <= aabb.max.y
        && aabb.min.z <= aabb.max.z
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum Axis {
    X,
    Y,
    Z,
}

#[inline]
fn axis_min(aabb: Aabb, axis: Axis) -> f64 {
    match axis {
        Axis::X => aabb.min.x,
        Axis::Y => aabb.min.y,
        Axis::Z => aabb.min.z,
    }
}

#[inline]
fn axis_max(aabb: Aabb, axis: Axis) -> f64 {
    match axis {
        Axis::X => aabb.max.x,
        Axis::Y => aabb.max.y,
        Axis::Z => aabb.max.z,
    }
}

#[inline]
fn snap_axis_max(mut aabb: Aabb, axis: Axis, new_max: f64) -> Aabb {
    match axis {
        Axis::X => {
            let size = aabb.max.x - aabb.min.x;
            aabb.max.x = new_max;
            aabb.min.x = new_max - size;
        }
        Axis::Y => {
            let size = aabb.max.y - aabb.min.y;
            aabb.max.y = new_max;
            aabb.min.y = new_max - size;
        }
        Axis::Z => {
            let size = aabb.max.z - aabb.min.z;
            aabb.max.z = new_max;
            aabb.min.z = new_max - size;
        }
    }
    aabb
}

#[inline]
fn snap_axis_min(mut aabb: Aabb, axis: Axis, new_min: f64) -> Aabb {
    match axis {
        Axis::X => {
            let size = aabb.max.x - aabb.min.x;
            aabb.min.x = new_min;
            aabb.max.x = new_min + size;
        }
        Axis::Y => {
            let size = aabb.max.y - aabb.min.y;
            aabb.min.y = new_min;
            aabb.max.y = new_min + size;
        }
        Axis::Z => {
            let size = aabb.max.z - aabb.min.z;
            aabb.min.z = new_min;
            aabb.max.z = new_min + size;
        }
    }
    aabb
}

#[inline]
fn offset_axis(aabb: Aabb, axis: Axis, delta: f64) -> Aabb {
    match axis {
        Axis::X => aabb.offset(Vec3::new(delta, 0.0, 0.0)),
        Axis::Y => aabb.offset(Vec3::new(0.0, delta, 0.0)),
        Axis::Z => aabb.offset(Vec3::new(0.0, 0.0, delta)),
    }
}

#[inline]
fn overlaps_perp(moving: Aabb, block: Aabb, axis: Axis) -> bool {
    match axis {
        Axis::X => {
            moving.max.y > block.min.y + CONTACT_EPS
                && moving.min.y < block.max.y - CONTACT_EPS
                && moving.max.z > block.min.z + CONTACT_EPS
                && moving.min.z < block.max.z - CONTACT_EPS
        }
        Axis::Y => {
            moving.max.x > block.min.x + CONTACT_EPS
                && moving.min.x < block.max.x - CONTACT_EPS
                && moving.max.z > block.min.z + CONTACT_EPS
                && moving.min.z < block.max.z - CONTACT_EPS
        }
        Axis::Z => {
            moving.max.x > block.min.x + CONTACT_EPS
                && moving.min.x < block.max.x - CONTACT_EPS
                && moving.max.y > block.min.y + CONTACT_EPS
                && moving.min.y < block.max.y - CONTACT_EPS
        }
    }
}

#[inline]
fn block_pos_for_axis(axis: Axis, a: i32, b: i32, c: i32) -> BlockPos {
    match axis {
        Axis::X => BlockPos::new(a, b, c),
        Axis::Y => BlockPos::new(b, a, c),
        Axis::Z => BlockPos::new(b, c, a),
    }
}

/// Sweeps `aabb` along a single `axis` by signed displacement `delta`.
///
/// Returns `(resolved_aabb, actual_delta, hit_collider)`. Iterates layers along
/// the sweep axis in the direction of motion so high-velocity sweeps exit as
/// soon as the nearest blocking plane is found, while taking the exact extremum
/// over all overlapping colliders in each layer (order-independent).
#[allow(clippy::too_many_lines)]
fn sweep_axis(
    world: &World,
    registry: &Registry,
    aabb: Aabb,
    axis: Axis,
    delta: f64,
) -> (Aabb, f64, bool) {
    if delta == 0.0 || !delta.is_finite() {
        return (aabb, 0.0, false);
    }

    let (min_b, max_b, min_c, max_c) = match axis {
        Axis::X => (
            floor_to_i32(aabb.min.y + CONTACT_EPS),
            floor_to_i32(aabb.max.y - CONTACT_EPS),
            floor_to_i32(aabb.min.z + CONTACT_EPS),
            floor_to_i32(aabb.max.z - CONTACT_EPS),
        ),
        Axis::Y => (
            floor_to_i32(aabb.min.x + CONTACT_EPS),
            floor_to_i32(aabb.max.x - CONTACT_EPS),
            floor_to_i32(aabb.min.z + CONTACT_EPS),
            floor_to_i32(aabb.max.z - CONTACT_EPS),
        ),
        Axis::Z => (
            floor_to_i32(aabb.min.x + CONTACT_EPS),
            floor_to_i32(aabb.max.x - CONTACT_EPS),
            floor_to_i32(aabb.min.y + CONTACT_EPS),
            floor_to_i32(aabb.max.y - CONTACT_EPS),
        ),
    };

    if min_b > max_b || min_c > max_c {
        return (offset_axis(aabb, axis, delta), delta, false);
    }

    let mut best_d = delta;
    let mut hit_plane: Option<f64> = None;

    if delta > 0.0 {
        let lead = axis_max(aabb, axis);
        let start_a = floor_to_i32(lead - CONTACT_EPS);
        let mut end_a = floor_to_i32(lead + delta + CONTACT_EPS);
        if axis == Axis::Y && end_a > MAX_Y + 1 {
            // Above MAX_Y, loaded chunks are uniform open air and unloaded chunks
            // are solid at every Y, so checking one layer above MAX_Y suffices.
            end_a = start_a.max(MAX_Y + 1);
        }

        for cell_a in start_a..=end_a {
            if f64::from(cell_a) > lead + best_d + CONTACT_EPS {
                break;
            }
            for cell_b in min_b..=max_b {
                for cell_c in min_c..=max_c {
                    let pos = block_pos_for_axis(axis, cell_a, cell_b, cell_c);
                    for_each_block_collision_aabb(world, registry, pos, |block_box| {
                        if !overlaps_perp(aabb, block_box, axis) {
                            return;
                        }
                        let face = axis_min(block_box, axis);
                        if face >= lead - CONTACT_EPS {
                            let allowed = (face - lead).max(0.0);
                            if allowed < best_d || (hit_plane.is_none() && allowed <= best_d) {
                                best_d = allowed;
                                hit_plane = Some(face);
                            }
                        }
                    });
                }
            }
        }

        if let Some(plane) = hit_plane {
            let resolved = snap_axis_max(aabb, axis, plane);
            (resolved, axis_max(resolved, axis) - lead, true)
        } else {
            (offset_axis(aabb, axis, delta), delta, false)
        }
    } else {
        let lead = axis_min(aabb, axis);
        let start_a = floor_to_i32(lead + CONTACT_EPS);
        let end_a = floor_to_i32(lead + delta - CONTACT_EPS);

        let mut cell_a = start_a;
        while cell_a >= end_a {
            if f64::from(cell_a) + 1.0 < lead + best_d - CONTACT_EPS {
                break;
            }
            for cell_b in min_b..=max_b {
                for cell_c in min_c..=max_c {
                    let pos = block_pos_for_axis(axis, cell_a, cell_b, cell_c);
                    for_each_block_collision_aabb(world, registry, pos, |block_box| {
                        if !overlaps_perp(aabb, block_box, axis) {
                            return;
                        }
                        let face = axis_max(block_box, axis);
                        if face <= lead + CONTACT_EPS {
                            let allowed = (face - lead).min(0.0);
                            if allowed > best_d || (hit_plane.is_none() && allowed >= best_d) {
                                best_d = allowed;
                                hit_plane = Some(face);
                            }
                        }
                    });
                }
            }
            if axis == Axis::Y && cell_a > MAX_Y + 1 && hit_plane.is_none() {
                // Above MAX_Y in loaded chunks is open air; jump directly to MAX_Y.
                if end_a > MAX_Y {
                    break;
                }
                cell_a = MAX_Y;
                continue;
            }
            if cell_a == end_a {
                break;
            }
            cell_a -= 1;
        }

        if let Some(plane) = hit_plane {
            let resolved = snap_axis_min(aabb, axis, plane);
            (resolved, axis_min(resolved, axis) - lead, true)
        } else {
            (offset_axis(aabb, axis, delta), delta, false)
        }
    }
}

/// Checks whether `aabb` rests on a solid surface within [`GROUND_PROBE_EPS`].
#[inline]
fn probe_ground(world: &World, registry: &Registry, aabb: Aabb) -> bool {
    let (_, _, hit) = sweep_axis(world, registry, aabb, Axis::Y, -GROUND_PROBE_EPS);
    hit
}

/// Sweeps horizontally along `X` and `Z`, resolving the dominant horizontal axis
/// first (breaking ties deterministically with `X` before `Z`).
fn sweep_horizontal(
    world: &World,
    registry: &Registry,
    aabb: Aabb,
    dx: f64,
    dz: f64,
) -> (Aabb, f64, f64, bool, bool) {
    if dx.abs() >= dz.abs() {
        let (after_x, actual_x, hit_x) = sweep_axis(world, registry, aabb, Axis::X, dx);
        let (after_z, actual_z, hit_z) = sweep_axis(world, registry, after_x, Axis::Z, dz);
        (after_z, actual_x, actual_z, hit_x, hit_z)
    } else {
        let (after_z, actual_z, hit_z) = sweep_axis(world, registry, aabb, Axis::Z, dz);
        let (after_x, actual_x, hit_x) = sweep_axis(world, registry, after_z, Axis::X, dx);
        (after_x, actual_x, actual_z, hit_x, hit_z)
    }
}

/// Sweeps `aabb` through `world` by displacement `delta`, resolving collisions
/// in `Y`-first then dominant-horizontal-axis order, with automatic step-assist
/// up to [`STEP_HEIGHT`] (`0.6` blocks) when grounded.
///
/// - **Zero heap allocation:** stack-only primitives; relies on zero-alloc
///   `World::contains_chunk`, `World::get_block`, and `Registry::get`.
/// - **Deterministic:** identical inputs yield bit-for-bit identical outputs.
/// - **No tunnelling:** exact per-axis swept cell traversal prevents skipping
///   through thin floors or walls at any finite displacement.
/// - **Non-finite inputs:** if `aabb` or `delta` contains `NaN` or `±inf`,
///   returns the original `aabb` with zero displacement and no contacts.
#[must_use]
pub fn move_and_collide(world: &World, registry: &Registry, aabb: Aabb, delta: Vec3) -> MoveResult {
    let start_feet = aabb.feet_center();
    if !is_valid_aabb(aabb) || !delta.is_finite() {
        return MoveResult {
            aabb,
            feet_center: start_feet,
            actual_delta: Vec3::ZERO,
            contacts: AxisContacts::default(),
            on_ground: false,
            hit_head: false,
            stepped_up: false,
        };
    }

    // 1. Resolve vertical motion first.
    let (post_y, actual_y, hit_y) = sweep_axis(world, registry, aabb, Axis::Y, delta.y);
    let hit_head = delta.y > 0.0 && hit_y;
    let landed_y = delta.y < 0.0 && hit_y;
    let was_on_ground = landed_y || (actual_y <= 0.0 && probe_ground(world, registry, post_y));

    // 2. Resolve normal horizontal motion.
    let (normal_aabb, normal_x, normal_z, norm_hit_x, norm_hit_z) =
        sweep_horizontal(world, registry, post_y, delta.x, delta.z);

    // 3. Evaluate step-assist if grounded and blocked horizontally.
    if was_on_ground && (norm_hit_x || norm_hit_z) && (delta.x != 0.0 || delta.z != 0.0) {
        let (lifted_aabb, actual_lift, _) =
            sweep_axis(world, registry, post_y, Axis::Y, STEP_HEIGHT);
        if actual_lift > CONTACT_EPS {
            let (step_horiz, stepped_x, stepped_z, step_hit_x, step_hit_z) =
                sweep_horizontal(world, registry, lifted_aabb, delta.x, delta.z);
            let (step_final, _, step_hit_down) =
                sweep_axis(world, registry, step_horiz, Axis::Y, -actual_lift);
            let step_grounded = step_hit_down || probe_ground(world, registry, step_final);
            let norm_dist_sq = normal_x * normal_x + normal_z * normal_z;
            let step_dist_sq = stepped_x * stepped_x + stepped_z * stepped_z;

            if step_dist_sq > norm_dist_sq + 1.0e-9
                && step_final.min.y > post_y.min.y + CONTACT_EPS
                && step_grounded
            {
                let feet_center = step_final.feet_center();
                let contacts = AxisContacts {
                    pos_x: delta.x > 0.0 && step_hit_x,
                    neg_x: delta.x < 0.0 && step_hit_x,
                    pos_y: hit_head,
                    neg_y: true,
                    pos_z: delta.z > 0.0 && step_hit_z,
                    neg_z: delta.z < 0.0 && step_hit_z,
                };
                return MoveResult {
                    aabb: step_final,
                    feet_center,
                    actual_delta: feet_center - start_feet,
                    contacts,
                    on_ground: true,
                    hit_head,
                    stepped_up: true,
                };
            }
        }
    }

    let on_ground = actual_y <= 0.0
        && ((landed_y && normal_x == 0.0 && normal_z == 0.0)
            || probe_ground(world, registry, normal_aabb));
    let feet_center = normal_aabb.feet_center();
    let contacts = AxisContacts {
        pos_x: delta.x > 0.0 && norm_hit_x,
        neg_x: delta.x < 0.0 && norm_hit_x,
        pos_y: hit_head,
        neg_y: landed_y,
        pos_z: delta.z > 0.0 && norm_hit_z,
        neg_z: delta.z < 0.0 && norm_hit_z,
    };

    MoveResult {
        aabb: normal_aabb,
        feet_center,
        actual_delta: feet_center - start_feet,
        contacts,
        on_ground,
        hit_head,
        stepped_up: false,
    }
}

/// Returns `true` iff `aabb` does not strictly overlap any solid collider in
/// `world` (respecting the unloaded-chunk solid policy and `y < MIN_Y` floor,
/// with [`CONTACT_EPS`] tolerance so standing flush on a floor counts as free).
///
/// Returns `false` if `aabb` has non-finite coordinates.
#[must_use]
pub fn is_aabb_free(world: &World, registry: &Registry, aabb: Aabb) -> bool {
    if !is_valid_aabb(aabb) {
        return false;
    }
    let min_x = floor_to_i32(aabb.min.x + CONTACT_EPS);
    let max_x = floor_to_i32(aabb.max.x - CONTACT_EPS);
    let min_y = floor_to_i32(aabb.min.y + CONTACT_EPS);
    let max_y = floor_to_i32(aabb.max.y - CONTACT_EPS);
    let min_z = floor_to_i32(aabb.min.z + CONTACT_EPS);
    let max_z = floor_to_i32(aabb.max.z - CONTACT_EPS);

    if min_x > max_x || min_y > max_y || min_z > max_z {
        return true;
    }

    for y in min_y..=max_y {
        for z in min_z..=max_z {
            for x in min_x..=max_x {
                let pos = BlockPos::new(x, y, z);
                let mut blocked = false;
                for_each_block_collision_aabb(world, registry, pos, |block_box| {
                    if block_box.intersects_with_eps(aabb, CONTACT_EPS) {
                        blocked = true;
                    }
                });
                if blocked {
                    return false;
                }
            }
        }
    }
    true
}

/// Returns `true` iff placing `block_id` at `block_pos` would produce a solid
/// collider that strictly overlaps `aabb` (inset by [`CONTACT_EPS`]).
///
/// Intended for block-placement validation in `zc-sim` (refusing to place a
/// solid block inside the player while allowing non-colliding blocks like
/// torches or blocks touching only the player's feet).
#[must_use]
pub fn would_block_overlap_aabb(
    block_pos: BlockPos,
    block_id: BlockStateId,
    registry: &Registry,
    aabb: Aabb,
) -> bool {
    if !is_valid_aabb(aabb) {
        return false;
    }
    let Some(def) = registry.get(block_id) else {
        return false;
    };
    if !def.has_collision {
        return false;
    }
    if zc_registry::shapes::has_wave4_model(block_id) {
        if let Some(boxes) =
            zc_registry::shapes::wave4_model_boxes(block_id, [BlockStateId::AIR; 6], registry)
        {
            return boxes.into_iter().any(|mb| {
                let local = Aabb::new(
                    Vec3::new(
                        f64::from(mb.min[0]),
                        f64::from(mb.min[1]),
                        f64::from(mb.min[2]),
                    ),
                    Vec3::new(
                        f64::from(mb.max[0]),
                        f64::from(mb.max[1]),
                        f64::from(mb.max[2]),
                    ),
                );
                Aabb::from_block_local(block_pos, local).intersects_with_eps(aabb, CONTACT_EPS)
            });
        }
    }
    let Some(local) = collision_shape(block_id, def) else {
        return false;
    };
    let world_box = Aabb::from_block_local(block_pos, local);
    world_box.intersects_with_eps(aabb, CONTACT_EPS)
}
