//! Wave 4 multi-box physics collision, step-assist, and raycast tests.

use zc_physics::{
    block_collision_boxes, block_targeting_boxes, move_and_collide, raycast, Aabb, Vec3,
};
use zc_registry::builtin::{self, HorizontalFacing};
use zc_registry::Registry;
use zc_world::{BlockPos, ChunkColumn, ChunkPos, Direction, World};

fn flat_world() -> (Registry, World) {
    let registry = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    for x in 0..16 {
        for z in 0..16 {
            world
                .set_block(BlockPos::new(x, 0, z), builtin::STONE, &registry)
                .unwrap();
        }
    }
    (registry, world)
}

#[test]
fn stairs_multi_box_collision_step_up_and_raycast_passthrough() {
    let (registry, mut world) = flat_world();
    let stair_pos = BlockPos::new(4, 1, 4);
    // North-facing bottom stair: lower half [0, 0.5], upper step on North half z in [0, 0.5].
    let stair = builtin::stairs_state(builtin::OAK_STAIRS.get(), HorizontalFacing::North, false)
        .expect("oak stairs north bottom");
    world.set_block(stair_pos, stair, &registry).unwrap();
    // Place stone behind the stair at (4, 1, 3) to test raycast passthrough of the empty upper-South quadrant.
    let behind_pos = BlockPos::new(4, 1, 3);
    world
        .set_block(behind_pos, builtin::STONE, &registry)
        .unwrap();

    let cboxes = block_collision_boxes(&world, &registry, stair_pos);
    assert_eq!(cboxes.len(), 2);
    let tboxes = block_targeting_boxes(&world, &registry, stair_pos);
    assert_eq!(tboxes.len(), 2);

    // Ray aimed through the empty upper-South quadrant (y = 1.75, z = 4.75) from West -> East
    // passes through the stair cell without hitting it.
    let miss_hit = raycast(
        &world,
        &registry,
        Vec3::new(3.2, 1.75, 4.75),
        Vec3::new(1.0, 0.0, 0.0),
        3.0,
    );
    assert!(
        miss_hit.is_none(),
        "ray through empty upper-South stair quadrant must miss: {miss_hit:?}"
    );

    // Ray aimed at the solid upper-North quadrant (y = 1.75, z = 4.25) from West -> East hits the stair.
    let step_hit = raycast(
        &world,
        &registry,
        Vec3::new(3.2, 1.75, 4.25),
        Vec3::new(1.0, 0.0, 0.0),
        3.0,
    )
    .expect("ray should hit upper step of stair");
    assert_eq!(step_hit.block_pos, stair_pos);
    assert_eq!(step_hit.face, Direction::West);

    // Player walking North from z=5.4 onto the stair steps up to y=1.5 (lower half),
    // then walking further North steps up to y=2.0 (upper half).
    let player = Aabb::from_feet_center(Vec3::new(4.5, 1.0, 5.4), 0.6, 1.8);
    let step1 = move_and_collide(&world, &registry, player, Vec3::new(0.0, 0.0, -0.5));
    assert!(step1.stepped_up);
    assert!((step1.aabb.min.y - 1.5).abs() < 1e-6);

    let step2 = move_and_collide(&world, &registry, step1.aabb, Vec3::new(0.0, 0.0, -0.5));
    assert!(step2.stepped_up);
    assert!((step2.aabb.min.y - 2.0).abs() < 1e-6);
}

#[test]
fn fence_pane_and_snow_layer_multi_box_collision() {
    let (registry, mut world) = flat_world();
    let fence_pos = BlockPos::new(6, 1, 6);
    world
        .set_block(fence_pos, builtin::OAK_FENCE, &registry)
        .unwrap();

    // Isolated fence post occupies x in [6.375, 6.625], so a thin entity walking along x = 6.15 passes cleanly.
    let slim = Aabb::from_feet_center(Vec3::new(6.15, 1.0, 7.2), 0.2, 1.0);
    let pass = move_and_collide(&world, &registry, slim, Vec3::new(0.0, 0.0, -2.0));
    assert!(
        !pass.contacts.neg_z,
        "entity beside isolated fence post should pass"
    );

    // Entity centered on x = 6.5 is blocked by the fence post at z = 6.625.
    let centered = Aabb::from_feet_center(Vec3::new(6.5, 1.0, 7.2), 0.2, 1.0);
    let blocked = move_and_collide(&world, &registry, centered, Vec3::new(0.0, 0.0, -2.0));
    assert!(blocked.contacts.neg_z);
    assert!((blocked.aabb.min.z - 6.625).abs() < 1e-6);

    // 1-layer snow has no collision; 4-layer snow collides at height 0.5.
    let snow1_pos = BlockPos::new(8, 1, 6);
    let snow4_pos = BlockPos::new(10, 1, 6);
    world
        .set_block(snow1_pos, builtin::snow_layer_state(1), &registry)
        .unwrap();
    world
        .set_block(snow4_pos, builtin::snow_layer_state(4), &registry)
        .unwrap();
    assert_eq!(block_collision_boxes(&world, &registry, snow1_pos).len(), 0);
    let s4_boxes = block_collision_boxes(&world, &registry, snow4_pos);
    assert_eq!(s4_boxes.len(), 1);
    assert!((s4_boxes[0].max.y - 1.5).abs() < 1e-6);
}
