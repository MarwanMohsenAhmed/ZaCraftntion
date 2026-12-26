//! Collision and raycast shape mapping from `zc-registry` block definitions.

use zc_registry::builtin::{DoorHinge, HorizontalFacing, TrapdoorHalf};
use zc_registry::{builtin, BlockDef, BlockShape, BlockStateId, Registry, RenderLayer};
use zc_world::{BlockPos, World, MAX_Y, MIN_Y};

use crate::math::{Aabb, Vec3};

#[inline]
fn door_shape(facing: HorizontalFacing, open: bool, hinge: DoorHinge) -> Aabb {
    let t = 3.0 / 16.0;
    let side = if !open {
        facing
    } else if hinge == DoorHinge::Left {
        facing.clockwise()
    } else {
        facing.counter_clockwise()
    };
    match side {
        // Door occupies the edge opposite its opening direction (flush with closed side).
        HorizontalFacing::North => Aabb::new(Vec3::new(0.0, 0.0, 1.0 - t), Vec3::ONE),
        HorizontalFacing::South => Aabb::new(Vec3::ZERO, Vec3::new(1.0, 1.0, t)),
        HorizontalFacing::East => Aabb::new(Vec3::ZERO, Vec3::new(t, 1.0, 1.0)),
        HorizontalFacing::West => Aabb::new(Vec3::new(1.0 - t, 0.0, 0.0), Vec3::ONE),
    }
}

#[inline]
fn trapdoor_shape(facing: HorizontalFacing, half: TrapdoorHalf, open: bool) -> Aabb {
    let t = 3.0 / 16.0;
    if !open {
        return match half {
            TrapdoorHalf::Bottom => Aabb::new(Vec3::ZERO, Vec3::new(1.0, t, 1.0)),
            TrapdoorHalf::Top => Aabb::new(Vec3::new(0.0, 1.0 - t, 0.0), Vec3::ONE),
        };
    }
    match facing {
        HorizontalFacing::North => Aabb::new(Vec3::new(0.0, 0.0, 1.0 - t), Vec3::ONE),
        HorizontalFacing::South => Aabb::new(Vec3::ZERO, Vec3::new(1.0, 1.0, t)),
        HorizontalFacing::East => Aabb::new(Vec3::ZERO, Vec3::new(t, 1.0, 1.0)),
        HorizontalFacing::West => Aabb::new(Vec3::new(1.0 - t, 0.0, 0.0), Vec3::ONE),
    }
}

#[inline]
fn fence_gate_shape(facing: HorizontalFacing) -> Aabb {
    match facing {
        HorizontalFacing::North | HorizontalFacing::South => Aabb::new(
            Vec3::new(0.0, 0.0, 6.0 / 16.0),
            Vec3::new(1.0, 1.0, 10.0 / 16.0),
        ),
        HorizontalFacing::East | HorizontalFacing::West => Aabb::new(
            Vec3::new(6.0 / 16.0, 0.0, 0.0),
            Vec3::new(10.0 / 16.0, 1.0, 1.0),
        ),
    }
}

/// Local `[0, 1]^3` extents for [`BlockShape::NonFull`] blocks, matching
/// `zc-meshing`'s `non_full_extents` boxes without depending on `zc-meshing`.
#[inline]
fn non_full_shape(id: BlockStateId) -> Aabb {
    if let Some(dp) = builtin::door_props(id) {
        return door_shape(dp.facing, dp.open, dp.hinge);
    }
    if let Some(tp) = builtin::trapdoor_props(id) {
        return trapdoor_shape(tp.facing, tp.half, tp.open);
    }
    if let Some(gp) = builtin::fence_gate_props(id) {
        return fence_gate_shape(gp.facing);
    }
    if id == builtin::SOUL_SAND {
        return Aabb::new(Vec3::ZERO, Vec3::new(1.0, 14.0 / 16.0, 1.0));
    }
    if builtin::is_repeater(id) || builtin::is_comparator(id) {
        return Aabb::new(Vec3::ZERO, Vec3::new(1.0, 2.0 / 16.0, 1.0));
    }
    if builtin::is_daylight_detector(id) {
        return Aabb::new(Vec3::ZERO, Vec3::new(1.0, 6.0 / 16.0, 1.0));
    }
    if builtin::is_pressure_plate(id) {
        return Aabb::new(
            Vec3::new(1.0 / 16.0, 0.0, 1.0 / 16.0),
            Vec3::new(15.0 / 16.0, 1.0 / 16.0, 15.0 / 16.0),
        );
    }
    if builtin::is_rail(id) {
        return Aabb::new(Vec3::ZERO, Vec3::new(1.0, 2.0 / 16.0, 1.0));
    }
    if builtin::is_button(id) {
        return Aabb::new(
            Vec3::new(5.0 / 16.0, 0.0, 6.0 / 16.0),
            Vec3::new(11.0 / 16.0, 2.0 / 16.0, 10.0 / 16.0),
        );
    }
    if builtin::is_lever_any(id) {
        return Aabb::new(
            Vec3::new(6.0 / 16.0, 0.0, 6.0 / 16.0),
            Vec3::new(10.0 / 16.0, 8.0 / 16.0, 10.0 / 16.0),
        );
    }
    if builtin::is_tripwire_hook(id) || builtin::is_tripwire(id) {
        return Aabb::new(
            Vec3::new(4.0 / 16.0, 0.0, 4.0 / 16.0),
            Vec3::new(12.0 / 16.0, 4.0 / 16.0, 12.0 / 16.0),
        );
    }
    match id {
        builtin::TORCH | builtin::REDSTONE_TORCH | builtin::REDSTONE_TORCH_OFF => Aabb::new(
            Vec3::new(7.0 / 16.0, 0.0, 7.0 / 16.0),
            Vec3::new(9.0 / 16.0, 10.0 / 16.0, 9.0 / 16.0),
        ),
        builtin::LANTERN => Aabb::new(
            Vec3::new(5.0 / 16.0, 8.0 / 16.0, 5.0 / 16.0),
            Vec3::new(11.0 / 16.0, 1.0, 11.0 / 16.0),
        ),
        id if builtin::is_redstone_wire(id) => {
            Aabb::new(Vec3::ZERO, Vec3::new(1.0, 1.0 / 16.0, 1.0))
        }
        id if builtin::farmland_moisture(id).is_some() || id == builtin::DIRT_PATH => {
            Aabb::new(Vec3::ZERO, Vec3::new(1.0, 15.0 / 16.0, 1.0))
        }
        id if id.get() >= 776 && id.get() <= 791 => {
            Aabb::new(Vec3::ZERO, Vec3::new(1.0, 1.0 / 16.0, 1.0))
        }
        _ => Aabb::new(Vec3::splat(4.0 / 16.0), Vec3::splat(12.0 / 16.0)),
    }
}

/// Maps a block state and its `BlockDef` to its optional local `[0, 1]^3`
/// collision bounding box.
///
/// - `has_collision == false` or `BlockShape::Empty`: `None`.
/// - `BlockShape::FullCube`: unit cube `[0, 1]^3`.
/// - `BlockShape::SlabBottom`: `[0, 1] × [0, 0.5] × [0, 1]`.
/// - `BlockShape::SlabTop`: `[0, 1] × [0.5, 1] × [0, 1]`.
/// - `BlockShape::NonFull`: per-block extents matching `zc-meshing` (only when
///   `def.has_collision` is `true`, e.g. `zc:lantern`; torch/wire/lever stay `None`).
#[inline]
#[must_use]
pub fn collision_shape(id: BlockStateId, def: &BlockDef) -> Option<Aabb> {
    if !def.has_collision {
        return None;
    }
    match def.shape {
        BlockShape::Empty => None,
        BlockShape::FullCube => Some(Aabb::new(Vec3::ZERO, Vec3::ONE)),
        BlockShape::SlabBottom => Some(Aabb::new(Vec3::ZERO, Vec3::new(1.0, 0.5, 1.0))),
        BlockShape::SlabTop => Some(Aabb::new(Vec3::new(0.0, 0.5, 0.0), Vec3::ONE)),
        BlockShape::NonFull => Some(non_full_shape(id)),
        BlockShape::Cross => Some(Aabb::new(
            Vec3::new(0.125, 0.0, 0.125),
            Vec3::new(0.875, 1.0, 0.875),
        )),
    }
}

/// Returns the world-space collision `Aabb` for a block cell, applying the
/// unloaded-chunk and vertical-bounds policies:
///
/// 1. Unloaded horizontal chunk (`!world.contains_chunk(pos.chunk_pos())`):
///    solid unit cube (blocks movement at any `y`).
/// 2. Below `MIN_Y` (`pos.y < -64`): solid unit cube (world floor).
/// 3. Above `MAX_Y` (`pos.y > 191`, in a loaded chunk): `None` (open air).
/// 4. Loaded in-bounds cell: `collision_shape(id, def)` translated to `pos`.
#[inline]
#[must_use]
pub fn block_collision_aabb(world: &World, registry: &Registry, pos: BlockPos) -> Option<Aabb> {
    if !world.contains_chunk(pos.chunk_pos()) || pos.y < MIN_Y {
        return Some(Aabb::unit_cube(pos));
    }
    if pos.y > MAX_Y {
        return None;
    }
    let id = world.get_block(pos);
    let def = registry.get(id)?;
    let local = collision_shape(id, def)?;
    Some(Aabb::from_block_local(pos, local))
}

/// Returns `true` iff a block definition can be targeted by a voxel raycast.
///
/// Targetable blocks are non-`Empty` and non-`Fluid` (solid cubes, slabs,
/// torches, lanterns, levers, redstone wire); air, water, and lava are not targetable.
#[inline]
#[must_use]
pub const fn is_targetable(def: &BlockDef) -> bool {
    !matches!(def.shape, BlockShape::Empty) && !matches!(def.render_layer, RenderLayer::Fluid)
}

/// Returns the local `[0, 1]^3` targeting box for raycast hit testing, or
/// `None` if the block is not targetable.
///
/// `BlockShape::NonFull` returns its real per-block extents matching `zc-meshing`
/// (with a centred `[4/16; 3]..[12/16; 3]` fallback for custom `NonFull` blocks).
#[inline]
#[must_use]
pub fn targeting_shape(id: BlockStateId, def: &BlockDef) -> Option<Aabb> {
    if !is_targetable(def) {
        return None;
    }
    match def.shape {
        BlockShape::Empty => None,
        BlockShape::FullCube => Some(Aabb::new(Vec3::ZERO, Vec3::ONE)),
        BlockShape::SlabBottom => Some(Aabb::new(Vec3::ZERO, Vec3::new(1.0, 0.5, 1.0))),
        BlockShape::SlabTop => Some(Aabb::new(Vec3::new(0.0, 0.5, 0.0), Vec3::ONE)),
        BlockShape::NonFull => Some(non_full_shape(id)),
        BlockShape::Cross => Some(Aabb::new(
            Vec3::new(0.125, 0.0, 0.125),
            Vec3::new(0.875, 1.0, 0.875),
        )),
    }
}

#[inline]
fn sample_cardinal_neighbors(
    world: &World,
    pos: BlockPos,
) -> zc_registry::shapes::CardinalNeighbors {
    let get = |dx: i32, dy: i32, dz: i32| -> BlockStateId {
        let np = BlockPos::new(pos.x + dx, pos.y + dy, pos.z + dz);
        if np.y < MIN_Y || np.y > MAX_Y || !world.contains_chunk(np.chunk_pos()) {
            BlockStateId::AIR
        } else {
            world.get_block(np)
        }
    };
    [
        get(0, 1, 0),  // Up
        get(0, -1, 0), // Down
        get(0, 0, 1),  // South
        get(0, 0, -1), // North
        get(1, 0, 0),  // East
        get(-1, 0, 0), // West
    ]
}

#[inline]
fn model_box_to_world_aabb(pos: BlockPos, mb: zc_registry::shapes::ModelBox) -> Aabb {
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
    Aabb::from_block_local(pos, local)
}

/// Visits every world-space collision [`Aabb`] for the block cell at `pos`.
///
/// For standard single-box blocks this performs zero heap allocations.
/// For Wave 4 multi-box models (stairs, walls, fences, panes, etc.) it visits
/// each sub-box resolved from the cell's 6 cardinal neighbors.
#[inline]
pub fn for_each_block_collision_aabb(
    world: &World,
    registry: &Registry,
    pos: BlockPos,
    mut f: impl FnMut(Aabb),
) {
    if !world.contains_chunk(pos.chunk_pos()) || pos.y < MIN_Y {
        f(Aabb::unit_cube(pos));
        return;
    }
    if pos.y > MAX_Y {
        return;
    }
    let id = world.get_block(pos);
    let Some(def) = registry.get(id) else {
        return;
    };
    if !def.has_collision {
        return;
    }
    if zc_registry::shapes::has_wave4_model(id) {
        let neighbors = sample_cardinal_neighbors(world, pos);
        if let Some(boxes) = zc_registry::shapes::wave4_model_boxes(id, neighbors, registry) {
            for mb in boxes {
                f(model_box_to_world_aabb(pos, mb));
            }
            return;
        }
    }
    if let Some(local) = collision_shape(id, def) {
        f(Aabb::from_block_local(pos, local));
    }
}

/// Returns all world-space collision [`Aabb`]s for the block cell at `pos`.
#[must_use]
pub fn block_collision_boxes(world: &World, registry: &Registry, pos: BlockPos) -> Vec<Aabb> {
    let mut out = Vec::new();
    for_each_block_collision_aabb(world, registry, pos, |aabb| out.push(aabb));
    out
}

/// Visits every world-space targeting [`Aabb`] for raycasting the block cell at `pos`.
#[inline]
pub fn for_each_block_targeting_aabb(
    world: &World,
    registry: &Registry,
    pos: BlockPos,
    mut f: impl FnMut(Aabb),
) {
    if !world.contains_chunk(pos.chunk_pos()) || pos.y < MIN_Y || pos.y > MAX_Y {
        return;
    }
    let id = world.get_block(pos);
    let Some(def) = registry.get(id) else {
        return;
    };
    if !is_targetable(def) {
        return;
    }
    if zc_registry::shapes::has_wave4_model(id) {
        let neighbors = sample_cardinal_neighbors(world, pos);
        if let Some(boxes) = zc_registry::shapes::wave4_model_boxes(id, neighbors, registry) {
            for mb in boxes {
                f(model_box_to_world_aabb(pos, mb));
            }
            return;
        }
    }
    if let Some(local) = targeting_shape(id, def) {
        f(Aabb::from_block_local(pos, local));
    }
}

/// Returns all world-space targeting [`Aabb`]s for raycasting the block cell at `pos`.
#[must_use]
pub fn block_targeting_boxes(world: &World, registry: &Registry, pos: BlockPos) -> Vec<Aabb> {
    let mut out = Vec::new();
    for_each_block_targeting_aabb(world, registry, pos, |aabb| out.push(aabb));
    out
}
