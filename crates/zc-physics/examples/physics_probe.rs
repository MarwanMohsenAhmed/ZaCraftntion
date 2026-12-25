//! Hands-on probe for `zc-physics`: swept AABB collision (fall landing,
//! no tunnelling at extreme speed, slab step-assist), DDA raycast
//! (wall hit, plus the known full-cube targeting quirk on redstone
//! wire), and fluid medium queries (including the shallow-flow quirk).
//!
//! Run: `cargo run -p zc-physics --example physics_probe`

#![forbid(unsafe_code)]

use zc_physics::constants::{GRAVITY, JUMP_VELOCITY, STEP_HEIGHT, TERMINAL_VELOCITY};
use zc_physics::{move_and_collide, query_point_medium, raycast, Aabb, Vec3};
use zc_registry::{builtin, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

#[allow(clippy::too_many_lines)] // one linear demo script
fn main() {
    let registry = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    // Stone floor y=63, wall at x=10, slab, wire, water, shallow flow, lava.
    for x in 0..16 {
        for z in 0..16 {
            let _ = world.set_block(BlockPos::new(x, 63, z), builtin::STONE, &registry);
        }
    }
    for y in 64..=66 {
        for z in 0..16 {
            let _ = world.set_block(BlockPos::new(10, y, z), builtin::STONE, &registry);
        }
    }
    let _ = world.set_block(BlockPos::new(5, 64, 8), builtin::OAK_SLAB_BOTTOM, &registry);
    let _ = world.set_block(BlockPos::new(8, 64, 6), builtin::REDSTONE_WIRE_0, &registry);
    let _ = world.set_block(BlockPos::new(12, 64, 12), builtin::WATER, &registry);
    let _ = world.set_block(BlockPos::new(12, 64, 13), builtin::WATER_LEVEL_1, &registry);
    let _ = world.set_block(BlockPos::new(13, 64, 12), builtin::LAVA, &registry);

    println!("== zc-physics probe ==");
    println!(
        "gravity {GRAVITY} b/s^2 | jump velocity {JUMP_VELOCITY} b/s | \
         terminal {TERMINAL_VELOCITY} b/s | step assist {STEP_HEIGHT} blocks"
    );
    println!(
        "jump apex = v^2/(2g) = {:.2} blocks (clears 1 block, not 2)",
        JUMP_VELOCITY * JUMP_VELOCITY / (2.0 * GRAVITY)
    );
    println!();

    println!("-- swept collision --");
    let fall = move_and_collide(
        &world,
        &registry,
        Aabb::from_player_feet(Vec3::new(2.5, 70.0, 8.5)),
        Vec3::new(0.0, -20.0, 0.0),
    );
    println!(
        "fall 20 blocks onto floor: feet y={:.4} on_ground={} (floor top is 64)",
        fall.feet_center.y, fall.on_ground
    );
    let tunnel = move_and_collide(
        &world,
        &registry,
        Aabb::from_player_feet(Vec3::new(2.5, 64.0, 2.5)),
        Vec3::new(100.0, 0.0, 0.0),
    );
    println!(
        "dash 100 blocks into wall x=10: feet x={:.4} contact +x={} \
         (player half-width 0.3, so 9.7 = flush, zero tunnelling)",
        tunnel.feet_center.x, tunnel.contacts.pos_x
    );
    let step = move_and_collide(
        &world,
        &registry,
        Aabb::from_player_feet(Vec3::new(4.5, 64.0, 8.5)),
        Vec3::new(1.0, 0.0, 0.0),
    );
    println!(
        "walk into bottom slab: feet ({:.2}, {:.2}) stepped_up={} (slab top 64.5)",
        step.feet_center.x, step.feet_center.y, step.stepped_up
    );
    println!();

    println!("-- raycast (what your crosshair hits) --");
    if let Some(hit) = raycast(
        &world,
        &registry,
        Vec3::new(2.5, 65.5, 2.5),
        Vec3::new(1.0, 0.0, 0.0),
        10.0,
    ) {
        println!(
            "east ray: hit {:?} face {:?} at distance {:.2}",
            hit.block_pos, hit.face, hit.distance
        );
    }
    if let Some(hit) = raycast(
        &world,
        &registry,
        Vec3::new(8.5, 64.9, 2.5),
        Vec3::new(0.0, 0.0, 1.0),
        10.0,
    ) {
        println!(
            "ray 0.9 above floor toward redstone wire: hit {:?} face {:?} \
             distance {:.2}  <- known quirk: wire targets as a full cube \
             though it renders 1/16 tall",
            hit.block_pos, hit.face, hit.distance
        );
    }
    println!();

    println!("-- fluid medium --");
    for (label, point) in [
        ("in water source", Vec3::new(12.5, 64.5, 12.5)),
        ("in lava", Vec3::new(13.5, 64.5, 12.5)),
        ("open air", Vec3::new(2.5, 65.5, 2.5)),
        (
            "0.9 above shallow level-1 flow",
            Vec3::new(12.5, 64.9, 13.5),
        ),
    ] {
        println!(
            "{label:<34} -> {:?}",
            query_point_medium(&world, &registry, point)
        );
    }
    println!("(last one is the known quirk: flowing fluid counts as a full cube");
    println!(" for medium queries, though level 1 renders ~0.11 blocks tall)");
}
