//! Integration test suite for `zc-physics`.
//!
//! Pins exact collision, movement, step-assist, tunnelling, boundary, fluid,
//! placement, raycast, determinism, far-coordinate precision, and layout invariants.

#![forbid(unsafe_code)]

use std::mem::size_of;
use zc_physics::constants::{
    integrate_vertical_step, DEFAULT_TICK_DT, GRAVITY, JUMP_VELOCITY, LAVA_FLUID,
    PLAYER_EYE_HEIGHT, PLAYER_HALF_WIDTH, PLAYER_HEIGHT, PLAYER_WIDTH, STEP_HEIGHT,
    TERMINAL_VELOCITY, WATER_FLUID,
};
use zc_physics::{
    collision_shape, fluid_constants, is_aabb_free, move_and_collide, query_aabb_medium,
    query_point_medium, raycast, targeting_shape, would_block_overlap_aabb, Aabb, AxisContacts,
    FluidConstants, Medium, MediumOverlap, MoveResult, RaycastHit, Vec3,
};
use zc_registry::{builtin, face_mask, BlockDef, BlockShape, Registry, RenderLayer, ToolTag};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, Direction, World, MAX_Y, MIN_Y};

fn assert_near(actual: f64, expected: f64, tol: f64, label: &str) {
    assert!(
        (actual - expected).abs() <= tol,
        "{label}: expected {expected} +/- {tol}, got {actual}"
    );
}

fn world_with_chunks(chunks: &[(i32, i32)]) -> (Registry, World) {
    let reg = Registry::builtin();
    let mut world = World::new();
    for &(cx, cz) in chunks {
        world.insert_chunk(ChunkPos::new(cx, cz), ChunkColumn::new());
    }
    (reg, world)
}

fn fill_floor(
    world: &mut World,
    reg: &Registry,
    x_range: std::ops::RangeInclusive<i32>,
    y: i32,
    z_range: std::ops::RangeInclusive<i32>,
) {
    for x in x_range {
        for z in z_range.clone() {
            world
                .set_block(BlockPos::new(x, y, z), builtin::STONE, reg)
                .unwrap();
        }
    }
}

#[test]
fn fall_and_land_exact_and_100_resting_ticks() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    fill_floor(&mut world, &reg, 0..=8, 0, 0..=8);

    // Drop from y = 4.0 onto stone floor top at y = 1.0.
    let mut aabb = Aabb::from_player_feet(Vec3::new(4.5, 4.0, 4.5));
    let mut vy = 0.0;
    let mut landed = false;

    for _ in 0..40 {
        let (dy, next_vy) =
            integrate_vertical_step(vy, GRAVITY, TERMINAL_VELOCITY, DEFAULT_TICK_DT);
        let res = move_and_collide(&world, &reg, aabb, Vec3::new(0.0, dy, 0.0));
        aabb = res.aabb;
        if res.on_ground {
            landed = true;
            assert!(res.contacts.neg_y, "landing must set neg_y contact");
            assert_eq!(
                aabb.min.y.to_bits(),
                1.0_f64.to_bits(),
                "must land bit-exact at y=1.0"
            );
            assert!(is_aabb_free(&world, &reg, aabb), "must not penetrate floor");
            break;
        }
        vy = next_vy;
    }
    assert!(landed, "player must land on floor within 40 ticks");

    // 100 resting ticks under gravity: bit-exact y = 1.0, on_ground every tick, zero jitter.
    for tick in 0..100 {
        let (dy, _) = integrate_vertical_step(0.0, GRAVITY, TERMINAL_VELOCITY, DEFAULT_TICK_DT);
        let res = move_and_collide(&world, &reg, aabb, Vec3::new(0.0, dy, 0.0));
        aabb = res.aabb;
        assert!(res.on_ground, "tick {tick}: must stay on_ground");
        assert!(res.contacts.neg_y, "tick {tick}: must report neg_y contact");
        assert_eq!(
            aabb.min.y.to_bits(),
            1.0_f64.to_bits(),
            "tick {tick}: must remain bit-exact at y=1.0 without sinking"
        );
        assert_eq!(res.actual_delta.y, 0.0, "tick {tick}: zero vertical drift");
        assert!(
            is_aabb_free(&world, &reg, aabb),
            "tick {tick}: no penetration"
        );
    }
}

#[test]
fn jump_arc_apex_in_range_20_tps_and_euler() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    fill_floor(&mut world, &reg, 0..=8, 0, 0..=8);

    // 1. Midpoint integration at 20 TPS (primary contract).
    let mut aabb = Aabb::from_player_feet(Vec3::new(4.5, 1.0, 4.5));
    let mut vy = JUMP_VELOCITY;
    let mut max_height = 0.0_f64;
    let mut apex_tick = 0usize;

    for tick in 1..=30 {
        let (dy, next_vy) =
            integrate_vertical_step(vy, GRAVITY, TERMINAL_VELOCITY, DEFAULT_TICK_DT);
        let res = move_and_collide(&world, &reg, aabb, Vec3::new(0.0, dy, 0.0));
        aabb = res.aabb;
        let h = aabb.feet_center().y - 1.0;
        if h > max_height {
            max_height = h;
            apex_tick = tick;
        }
        vy = if res.on_ground { 0.0 } else { next_vy };
        if res.on_ground && tick > 1 {
            break;
        }
    }
    assert!(
        (1.25..1.5).contains(&max_height),
        "20 TPS midpoint apex {max_height} must be in [1.25, 1.5)"
    );
    assert_near(max_height, 1.26, 1.0e-12, "exact 20 TPS midpoint apex");
    assert_eq!(apex_tick, 6, "apex occurs at tick 6 (0.30 s)");

    // 2. Move-then-gravity Euler at 20 TPS also stays in [1.25, 1.5).
    let mut euler_aabb = Aabb::from_player_feet(Vec3::new(4.5, 1.0, 4.5));
    let mut euler_vy = JUMP_VELOCITY;
    let mut euler_max = 0.0_f64;
    for tick in 1..=30 {
        let dy = euler_vy * DEFAULT_TICK_DT;
        let res = move_and_collide(&world, &reg, euler_aabb, Vec3::new(0.0, dy, 0.0));
        euler_aabb = res.aabb;
        euler_max = euler_max.max(euler_aabb.feet_center().y - 1.0);
        euler_vy = (euler_vy - GRAVITY * DEFAULT_TICK_DT).max(-TERMINAL_VELOCITY);
        if res.on_ground && tick > 1 {
            break;
        }
    }
    assert!(
        (1.25..1.5).contains(&euler_max),
        "20 TPS Euler apex {euler_max} must also be in [1.25, 1.5)"
    );

    // 3. Smaller dt (60 TPS) produces the same apex with integrate_vertical_step.
    let dt_60 = 1.0 / 60.0;
    let mut aabb_60 = Aabb::from_player_feet(Vec3::new(4.5, 1.0, 4.5));
    let mut vy_60 = JUMP_VELOCITY;
    let mut max_60 = 0.0_f64;
    for tick in 1..=100 {
        let (dy, next_vy) = integrate_vertical_step(vy_60, GRAVITY, TERMINAL_VELOCITY, dt_60);
        let res = move_and_collide(&world, &reg, aabb_60, Vec3::new(0.0, dy, 0.0));
        aabb_60 = res.aabb;
        max_60 = max_60.max(aabb_60.feet_center().y - 1.0);
        vy_60 = next_vy;
        if res.on_ground && tick > 1 {
            break;
        }
    }
    assert_near(max_60, 1.26, 1.0e-12, "60 TPS midpoint apex matches 20 TPS");
}

#[test]
fn wall_stop_and_tangential_slide() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    fill_floor(&mut world, &reg, 0..=10, 0, 0..=10);
    for y in 1..=3 {
        for z in 0..=10 {
            world
                .set_block(BlockPos::new(6, y, z), builtin::STONE, &reg)
                .unwrap();
        }
    }

    let player = Aabb::from_player_feet(Vec3::new(5.5, 1.0, 3.0));
    let res = move_and_collide(&world, &reg, player, Vec3::new(0.8, 0.0, 0.5));

    assert!(res.contacts.pos_x, "must contact +X wall");
    assert!(!res.contacts.pos_z, "must not contact Z");
    assert_eq!(
        res.aabb.max.x.to_bits(),
        6.0_f64.to_bits(),
        "snapped flush to x=6.0"
    );
    assert_near(res.feet_center.x, 5.7, 1.0e-12, "feet X = 6.0 - 0.3");
    assert_near(
        res.feet_center.z,
        3.5,
        1.0e-12,
        "full tangential Z motion preserved",
    );
    assert!(res.on_ground, "remains grounded while sliding along wall");
}

#[test]
fn ceiling_bonk_stops_upward_motion() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    fill_floor(&mut world, &reg, 0..=6, 0, 0..=6);
    fill_floor(&mut world, &reg, 0..=6, 3, 0..=6); // Ceiling bottom at y = 3.0

    let player = Aabb::from_player_feet(Vec3::new(3.5, 1.0, 3.5)); // max.y = 2.8
    let res = move_and_collide(&world, &reg, player, Vec3::new(0.0, 0.5, 0.0));

    assert!(res.hit_head, "must report hit_head");
    assert!(res.contacts.pos_y, "must report pos_y contact");
    assert!(!res.on_ground, "lifted 0.2 off floor");
    assert_eq!(
        res.aabb.max.y.to_bits(),
        3.0_f64.to_bits(),
        "head snapped to ceiling y=3.0"
    );
    assert_near(res.feet_center.y, 1.2, 1.0e-12, "rose exactly 0.2 blocks");
}

#[test]
fn inside_corner_stops_both_axes() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    fill_floor(&mut world, &reg, 0..=10, 0, 0..=10);
    for y in 1..=3 {
        for z in 0..=6 {
            world
                .set_block(BlockPos::new(6, y, z), builtin::STONE, &reg)
                .unwrap();
        }
        for x in 0..=6 {
            world
                .set_block(BlockPos::new(x, y, 6), builtin::STONE, &reg)
                .unwrap();
        }
    }

    let player = Aabb::from_player_feet(Vec3::new(5.5, 1.0, 5.5));
    let res = move_and_collide(&world, &reg, player, Vec3::new(0.5, 0.0, 0.5));

    assert!(
        res.contacts.pos_x && res.contacts.pos_z,
        "must contact both walls"
    );
    assert_eq!(res.aabb.max.x.to_bits(), 6.0_f64.to_bits());
    assert_eq!(res.aabb.max.z.to_bits(), 6.0_f64.to_bits());
    assert!(is_aabb_free(&world, &reg, res.aabb));
}

#[test]
fn step_assist_slab_succeeds_full_block_and_low_ceiling_fail() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    fill_floor(&mut world, &reg, 0..=10, 0, 0..=10);

    // 1. Bottom slab at (5, 1, 2) -> y in [1.0, 1.5], height 0.5 <= STEP_HEIGHT (0.6).
    world
        .set_block(BlockPos::new(5, 1, 2), builtin::OAK_SLAB_BOTTOM, &reg)
        .unwrap();
    let player = Aabb::from_player_feet(Vec3::new(4.6, 1.0, 2.5));
    let res = move_and_collide(&world, &reg, player, Vec3::new(0.4, -0.07, 0.0));
    assert!(res.stepped_up, "walking into 0.5 slab must step up");
    assert!(res.on_ground, "must be grounded on slab");
    assert_eq!(
        res.feet_center.y.to_bits(),
        1.5_f64.to_bits(),
        "feet exact on slab top"
    );
    assert_near(
        res.feet_center.x,
        5.0,
        1.0e-12,
        "full horizontal step preserved",
    );

    // 2. Full block at (5, 1, 5) -> height 1.0 > STEP_HEIGHT (0.6): must NOT step up.
    world
        .set_block(BlockPos::new(5, 1, 5), builtin::STONE, &reg)
        .unwrap();
    let player_wall = Aabb::from_player_feet(Vec3::new(4.6, 1.0, 5.5));
    let res_wall = move_and_collide(&world, &reg, player_wall, Vec3::new(0.4, -0.07, 0.0));
    assert!(!res_wall.stepped_up, "full block must not trigger step-up");
    assert!(res_wall.contacts.pos_x);
    assert_eq!(res_wall.aabb.max.x.to_bits(), 5.0_f64.to_bits());
    assert_eq!(res_wall.feet_center.y.to_bits(), 1.0_f64.to_bits());

    // 3. Bottom slab at (5, 1, 8) with ceiling at (5, 3, 8) -> headroom 3.0 - 1.5 = 1.5 < 1.8.
    world
        .set_block(BlockPos::new(5, 1, 8), builtin::OAK_SLAB_BOTTOM, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(5, 3, 8), builtin::STONE, &reg)
        .unwrap();
    let player_low = Aabb::from_player_feet(Vec3::new(4.6, 1.0, 8.5));
    let res_low = move_and_collide(&world, &reg, player_low, Vec3::new(0.4, -0.07, 0.0));
    assert!(!res_low.stepped_up, "step into low ceiling must fail");
    assert_eq!(res_low.aabb.max.x.to_bits(), 5.0_f64.to_bits());
    assert_eq!(res_low.feet_center.y.to_bits(), 1.0_f64.to_bits());
    assert!(is_aabb_free(&world, &reg, res_low.aabb));

    // 4. Airborne player approaching slab must NOT step up.
    let player_air = Aabb::from_player_feet(Vec3::new(4.6, 1.2, 2.5));
    let res_air = move_and_collide(&world, &reg, player_air, Vec3::new(0.4, 0.0, 0.0));
    assert!(!res_air.stepped_up, "airborne player must not step up");
    assert_eq!(res_air.aabb.max.x.to_bits(), 5.0_f64.to_bits());
}

#[test]
fn high_velocity_no_tunnelling_floor_and_wall() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    // 1-block thick floor at y = 10.
    fill_floor(&mut world, &reg, 2..=8, 10, 2..=8);

    // Terminal velocity in one 20 TPS tick = -2.7 blocks, plus extreme -15.0 blocks/tick.
    for dy in [-TERMINAL_VELOCITY * DEFAULT_TICK_DT, -15.0] {
        let player = Aabb::from_player_feet(Vec3::new(5.5, 12.0, 5.5));
        let res = move_and_collide(&world, &reg, player, Vec3::new(0.0, dy, 0.0));
        assert!(res.on_ground, "dy={dy}: must stop on 1-block floor");
        assert_eq!(
            res.feet_center.y.to_bits(),
            11.0_f64.to_bits(),
            "dy={dy}: no floor tunnelling"
        );
    }

    // 1-block thick wall at x = 8, y = 11..=13.
    for y in 11..=13 {
        for z in 2..=8 {
            world
                .set_block(BlockPos::new(8, y, z), builtin::STONE, &reg)
                .unwrap();
        }
    }
    let player_h = Aabb::from_player_feet(Vec3::new(4.5, 11.0, 5.5));
    let res_h = move_and_collide(&world, &reg, player_h, Vec3::new(20.0, 0.0, 0.0));
    assert!(
        res_h.contacts.pos_x,
        "must stop on 1-block wall at +20 blocks/tick"
    );
    assert_eq!(
        res_h.aabb.max.x.to_bits(),
        8.0_f64.to_bits(),
        "no wall tunnelling"
    );

    // Thin 0.5-block slab floor at y = 20.
    world
        .set_block(BlockPos::new(5, 20, 5), builtin::OAK_SLAB_BOTTOM, &reg)
        .unwrap();
    let player_s = Aabb::from_player_feet(Vec3::new(5.5, 25.0, 5.5));
    let res_s = move_and_collide(&world, &reg, player_s, Vec3::new(0.0, -10.0, 0.0));
    assert!(res_s.on_ground);
    assert_eq!(
        res_s.feet_center.y.to_bits(),
        20.5_f64.to_bits(),
        "no slab tunnelling"
    );
}

#[test]
fn negative_coordinates_movement_and_collision() {
    let (reg, mut world) = world_with_chunks(&[(-1, -1)]);
    fill_floor(&mut world, &reg, -12..=-4, -20, -12..=-4);
    world
        .set_block(BlockPos::new(-7, -19, -8), builtin::OAK_SLAB_BOTTOM, &reg)
        .unwrap();
    for y in -19..=-17 {
        world
            .set_block(BlockPos::new(-5, y, -8), builtin::STONE, &reg)
            .unwrap();
    }

    // Land in negative chunk and negative Y.
    let p0 = Aabb::from_player_feet(Vec3::new(-8.5, -17.0, -7.5));
    let land = move_and_collide(&world, &reg, p0, Vec3::new(0.0, -5.0, 0.0));
    assert!(land.on_ground);
    assert_eq!(land.feet_center.y.to_bits(), (-19.0_f64).to_bits());

    // Step up onto slab at x = -7 in negative coordinates.
    let step = move_and_collide(&world, &reg, land.aabb, Vec3::new(1.5, -0.07, 0.0));
    assert!(step.stepped_up);
    assert_eq!(step.feet_center.y.to_bits(), (-18.5_f64).to_bits());

    // Hit wall at x = -5.
    let wall = move_and_collide(&world, &reg, step.aabb, Vec3::new(3.0, 0.0, 0.0));
    assert!(wall.contacts.pos_x);
    assert_eq!(wall.aabb.max.x.to_bits(), (-5.0_f64).to_bits());
}

#[test]
fn unloaded_chunk_barrier_and_vertical_world_bounds() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    fill_floor(&mut world, &reg, 10..=15, 10, 4..=10);

    // 1. Horizontal barrier at loaded chunk edge x = 16.0 (chunk (1, 0) is unloaded).
    let player = Aabb::from_player_feet(Vec3::new(15.2, 11.0, 7.5));
    let res = move_and_collide(&world, &reg, player, Vec3::new(2.0, 0.0, 0.0));
    assert!(
        res.contacts.pos_x,
        "unloaded chunk must block horizontal movement"
    );
    assert_eq!(res.aabb.max.x.to_bits(), 16.0_f64.to_bits());

    // 2. Unloaded chunk barrier also holds above MAX_Y so player cannot jump over border.
    let high = Aabb::from_player_feet(Vec3::new(15.2, f64::from(MAX_Y) + 5.0, 7.5));
    let res_high = move_and_collide(&world, &reg, high, Vec3::new(2.0, 0.0, 0.0));
    assert!(
        res_high.contacts.pos_x,
        "unloaded barrier holds above MAX_Y"
    );
    assert_eq!(res_high.aabb.max.x.to_bits(), 16.0_f64.to_bits());

    // 3. Above MAX_Y in loaded chunk is open air.
    let open = move_and_collide(&world, &reg, high, Vec3::new(0.0, 3.0, 0.0));
    assert!(!open.hit_head);
    assert_near(
        open.feet_center.y,
        f64::from(MAX_Y) + 8.0,
        1.0e-12,
        "open air above MAX_Y",
    );

    // 4. Below MIN_Y is solid floor at y = -64.0.
    let low = Aabb::from_player_feet(Vec3::new(5.5, f64::from(MIN_Y) + 1.0, 5.5));
    let floor = move_and_collide(&world, &reg, low, Vec3::new(0.0, -5.0, 0.0));
    assert!(floor.on_ground, "below MIN_Y must act as solid floor");
    assert_eq!(floor.feet_center.y.to_bits(), f64::from(MIN_Y).to_bits());
}

#[test]
fn collision_shapes_and_non_full_extents() {
    let custom_def = |key, has_collision| BlockDef {
        key,
        opacity: 0,
        emission: 0,
        face_occlusion: face_mask::NONE,
        render_layer: RenderLayer::Cutout,
        shape: BlockShape::NonFull,
        has_collision,
        hardness: 0.0,
        tool: ToolTag::None,
        props: zc_registry::BlockProps::DEFAULT,
    };
    let mut builder = Registry::builder();
    let custom_solid = builder
        .register(custom_def("test:custom_solid_prop", true))
        .unwrap();
    let custom_pass = builder
        .register(custom_def("test:custom_pass_prop", false))
        .unwrap();
    let custom_reg = builder.build();
    let fallback = Aabb::new(Vec3::splat(4.0 / 16.0), Vec3::splat(12.0 / 16.0));
    assert_eq!(
        collision_shape(custom_solid, custom_reg.get(custom_solid).unwrap()),
        Some(fallback)
    );
    assert_eq!(
        targeting_shape(custom_solid, custom_reg.get(custom_solid).unwrap()),
        Some(fallback)
    );
    assert!(collision_shape(custom_pass, custom_reg.get(custom_pass).unwrap()).is_none());
    assert_eq!(
        targeting_shape(custom_pass, custom_reg.get(custom_pass).unwrap()),
        Some(fallback)
    );

    let reg = Registry::builtin();
    for id in [
        builtin::AIR,
        builtin::WATER,
        builtin::LAVA,
        builtin::TORCH,
        builtin::REDSTONE_TORCH,
        builtin::REDSTONE_TORCH_OFF,
        builtin::LEVER_OFF,
        builtin::LEVER_ON,
        builtin::REDSTONE_WIRE_0,
        builtin::REDSTONE_WIRE_15,
    ] {
        assert!(
            collision_shape(id, reg.get(id).unwrap()).is_none(),
            "expected no collision for {id:?}"
        );
    }

    // Lantern has has_collision=true and uses its real hanging extents box.
    let lantern_box = Aabb::new(
        Vec3::new(5.0 / 16.0, 8.0 / 16.0, 5.0 / 16.0),
        Vec3::new(11.0 / 16.0, 1.0, 11.0 / 16.0),
    );
    assert_eq!(
        collision_shape(builtin::LANTERN, reg.get(builtin::LANTERN).unwrap()),
        Some(lantern_box)
    );
    assert_eq!(
        targeting_shape(builtin::LANTERN, reg.get(builtin::LANTERN).unwrap()),
        Some(lantern_box)
    );

    let full_cube = Some(Aabb::new(Vec3::ZERO, Vec3::ONE));
    for id in [builtin::STONE, builtin::GLASS, builtin::OAK_LEAVES] {
        assert_eq!(collision_shape(id, reg.get(id).unwrap()), full_cube);
    }
    assert_eq!(
        collision_shape(
            builtin::OAK_SLAB_BOTTOM,
            reg.get(builtin::OAK_SLAB_BOTTOM).unwrap()
        ),
        Some(Aabb::new(Vec3::ZERO, Vec3::new(1.0, 0.5, 1.0)))
    );
    assert_eq!(
        collision_shape(
            builtin::OAK_SLAB_TOP,
            reg.get(builtin::OAK_SLAB_TOP).unwrap()
        ),
        Some(Aabb::new(Vec3::new(0.0, 0.5, 0.0), Vec3::ONE))
    );
}

#[test]
fn fluid_no_collision_and_medium_detection() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    fill_floor(&mut world, &reg, 0..=10, 0, 0..=10);
    world
        .set_block(BlockPos::new(3, 1, 3), builtin::WATER, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(5, 1, 3), builtin::LAVA, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(4, 1, 3), builtin::WATER, &reg)
        .unwrap();

    // Player falls straight through water to solid floor at y = 1.0.
    let p_water = Aabb::from_player_feet(Vec3::new(3.5, 2.5, 3.5));
    let res = move_and_collide(&world, &reg, p_water, Vec3::new(0.0, -2.0, 0.0));
    assert!(res.on_ground);
    assert_eq!(res.feet_center.y.to_bits(), 1.0_f64.to_bits());

    // Point queries.
    assert_eq!(
        query_point_medium(&world, &reg, Vec3::new(3.5, 1.5, 3.5)),
        Medium::Water
    );
    assert_eq!(
        query_point_medium(&world, &reg, Vec3::new(5.5, 1.5, 3.5)),
        Medium::Lava
    );
    assert_eq!(
        query_point_medium(&world, &reg, Vec3::new(3.5, 2.5, 3.5)),
        Medium::Air
    );

    // AABB queries: water only, lava only, standing flush above water, straddling both.
    let m_water = query_aabb_medium(&world, &reg, res.aabb);
    assert_eq!(
        m_water,
        MediumOverlap {
            in_water: true,
            in_lava: false
        }
    );
    assert_eq!(m_water.dominant(), Medium::Water);
    assert!(m_water.is_in_fluid());

    let p_above = Aabb::from_player_feet(Vec3::new(3.5, 2.0, 3.5));
    let m_above = query_aabb_medium(&world, &reg, p_above);
    assert_eq!(
        m_above,
        MediumOverlap {
            in_water: false,
            in_lava: false
        }
    );
    assert_eq!(m_above.dominant(), Medium::Air);

    let p_lava = Aabb::from_player_feet(Vec3::new(5.5, 1.0, 3.5));
    let m_lava = query_aabb_medium(&world, &reg, p_lava);
    assert_eq!(
        m_lava,
        MediumOverlap {
            in_water: false,
            in_lava: true
        }
    );
    assert_eq!(m_lava.dominant(), Medium::Lava);

    // Straddling x = 5.0 boundary between water (x=4) and lava (x=5).
    let p_both = Aabb::from_player_feet(Vec3::new(5.0, 1.0, 3.5));
    let m_both = query_aabb_medium(&world, &reg, p_both);
    assert_eq!(
        m_both,
        MediumOverlap {
            in_water: true,
            in_lava: true
        }
    );
    assert_eq!(m_both.dominant(), Medium::Lava);

    // Fluid constants helper.
    assert_eq!(fluid_constants(Medium::Air), None);
    assert_eq!(fluid_constants(Medium::Water), Some(WATER_FLUID));
    assert_eq!(fluid_constants(Medium::Lava), Some(LAVA_FLUID));
}

#[test]
fn placement_overlap_and_spawn_safety() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    fill_floor(&mut world, &reg, 0..=8, 0, 0..=8);

    let player = Aabb::from_player_feet(Vec3::new(4.5, 1.0, 4.5));
    assert!(
        is_aabb_free(&world, &reg, player),
        "standing flush on floor is free"
    );

    // Placing stone inside player feet or head overlaps; beneath feet does not.
    assert!(would_block_overlap_aabb(
        BlockPos::new(4, 1, 4),
        builtin::STONE,
        &reg,
        player
    ));
    assert!(would_block_overlap_aabb(
        BlockPos::new(4, 2, 4),
        builtin::STONE,
        &reg,
        player
    ));
    assert!(!would_block_overlap_aabb(
        BlockPos::new(4, 0, 4),
        builtin::STONE,
        &reg,
        player
    ));
    assert!(!would_block_overlap_aabb(
        BlockPos::new(4, 3, 4),
        builtin::STONE,
        &reg,
        player
    ));

    // Non-colliding blocks (torch, water) never block placement.
    assert!(!would_block_overlap_aabb(
        BlockPos::new(4, 1, 4),
        builtin::TORCH,
        &reg,
        player
    ));
    assert!(!would_block_overlap_aabb(
        BlockPos::new(4, 1, 4),
        builtin::WATER,
        &reg,
        player
    ));
    // Lantern uses its real hanging extents box and has_collision=true.
    assert!(would_block_overlap_aabb(
        BlockPos::new(4, 1, 4),
        builtin::LANTERN,
        &reg,
        player
    ));
    // A player standing in the same cell but clear of [5/16, 11/16] can stay unblocked.
    let beside_lantern = Aabb::new(Vec3::new(4.0, 1.0, 4.0), Vec3::new(4.25, 2.8, 4.25));
    assert!(!would_block_overlap_aabb(
        BlockPos::new(4, 1, 4),
        builtin::LANTERN,
        &reg,
        beside_lantern
    ));

    // Player overlapping unloaded chunk is NOT free.
    let edge = Aabb::from_player_feet(Vec3::new(15.9, 1.0, 4.5));
    assert!(!is_aabb_free(&world, &reg, edge));
}

#[test]
fn raycast_all_six_faces() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    let target = BlockPos::new(5, 5, 5);
    world.set_block(target, builtin::STONE, &reg).unwrap();

    let cases = [
        (
            Vec3::new(5.5, 7.5, 5.5),
            Vec3::new(0.0, -1.0, 0.0),
            Direction::Up,
            Vec3::new(5.5, 6.0, 5.5),
        ),
        (
            Vec3::new(5.5, 3.5, 5.5),
            Vec3::new(0.0, 1.0, 0.0),
            Direction::Down,
            Vec3::new(5.5, 5.0, 5.5),
        ),
        (
            Vec3::new(5.5, 5.5, 7.5),
            Vec3::new(0.0, 0.0, -1.0),
            Direction::South,
            Vec3::new(5.5, 5.5, 6.0),
        ),
        (
            Vec3::new(5.5, 5.5, 3.5),
            Vec3::new(0.0, 0.0, 1.0),
            Direction::North,
            Vec3::new(5.5, 5.5, 5.0),
        ),
        (
            Vec3::new(7.5, 5.5, 5.5),
            Vec3::new(-1.0, 0.0, 0.0),
            Direction::East,
            Vec3::new(6.0, 5.5, 5.5),
        ),
        (
            Vec3::new(3.5, 5.5, 5.5),
            Vec3::new(1.0, 0.0, 0.0),
            Direction::West,
            Vec3::new(5.0, 5.5, 5.5),
        ),
    ];

    for (origin, dir, expected_face, expected_pt) in cases {
        let hit = raycast(&world, &reg, origin, dir, 5.0)
            .unwrap_or_else(|| panic!("expected hit on {expected_face:?}"));
        assert_eq!(hit.block_pos, target);
        assert_eq!(hit.face, expected_face);
        assert_eq!(hit.block_state, builtin::STONE);
        assert_near(hit.distance, 1.5, 1.0e-12, "distance");
        assert_near(hit.hit_point.x, expected_pt.x, 1.0e-12, "hit_point.x");
        assert_near(hit.hit_point.y, expected_pt.y, 1.0e-12, "hit_point.y");
        assert_near(hit.hit_point.z, expected_pt.z, 1.0e-12, "hit_point.z");
    }
}

#[test]
fn raycast_slabs_targetable_and_passthrough() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    world
        .set_block(BlockPos::new(4, 2, 4), builtin::OAK_SLAB_BOTTOM, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(5, 2, 4), builtin::STONE, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(4, 5, 4), builtin::OAK_SLAB_TOP, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(2, 2, 4), builtin::TORCH, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(2, 4, 4), builtin::LANTERN, &reg)
        .unwrap();

    // 1. Ray down onto bottom slab hits top at y = 2.5.
    let hit_slab = raycast(
        &world,
        &reg,
        Vec3::new(4.5, 4.0, 4.5),
        Vec3::new(0.0, -1.0, 0.0),
        5.0,
    )
    .expect("hits bottom slab top");
    assert_eq!(hit_slab.block_pos, BlockPos::new(4, 2, 4));
    assert_eq!(hit_slab.face, Direction::Up);
    assert_near(hit_slab.hit_point.y, 2.5, 1.0e-12, "slab top at +0.5");
    assert_near(hit_slab.distance, 1.5, 1.0e-12, "distance to slab top");

    // 2. Horizontal ray through empty upper half (y = 2.75) passes over slab and hits stone at x=5.
    let hit_behind = raycast(
        &world,
        &reg,
        Vec3::new(3.5, 2.75, 4.5),
        Vec3::new(1.0, 0.0, 0.0),
        5.0,
    )
    .expect("passes through slab upper half to stone behind");
    assert_eq!(hit_behind.block_pos, BlockPos::new(5, 2, 4));
    assert_eq!(hit_behind.face, Direction::West);

    // 3. Ray upward onto top slab hits bottom at y = 5.5.
    let hit_top_slab = raycast(
        &world,
        &reg,
        Vec3::new(4.5, 4.0, 4.5),
        Vec3::new(0.0, 1.0, 0.0),
        5.0,
    )
    .expect("hits top slab underside");
    assert_eq!(hit_top_slab.block_pos, BlockPos::new(4, 5, 4));
    assert_eq!(hit_top_slab.face, Direction::Down);
    assert_near(
        hit_top_slab.hit_point.y,
        5.5,
        1.0e-12,
        "top slab underside at +0.5",
    );

    // 4. Torch and lantern are targetable.
    let hit_torch = raycast(
        &world,
        &reg,
        Vec3::new(1.2, 2.5, 4.5),
        Vec3::new(1.0, 0.0, 0.0),
        5.0,
    )
    .expect("torch is targetable");
    assert_eq!(hit_torch.block_state, builtin::TORCH);
    let hit_lantern = raycast(
        &world,
        &reg,
        Vec3::new(1.2, 4.5, 4.5),
        Vec3::new(1.0, 0.0, 0.0),
        5.0,
    )
    .expect("lantern is targetable");
    assert_eq!(hit_lantern.block_state, builtin::LANTERN);
}

#[test]
fn raycast_through_water_and_lava_to_solid_behind() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    world
        .set_block(BlockPos::new(3, 5, 5), builtin::WATER, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(4, 5, 5), builtin::LAVA, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(5, 5, 5), builtin::STONE, &reg)
        .unwrap();

    let hit = raycast(
        &world,
        &reg,
        Vec3::new(1.5, 5.5, 5.5),
        Vec3::new(1.0, 0.0, 0.0),
        6.0,
    )
    .expect("ray passes through water and lava to stone");
    assert_eq!(hit.block_pos, BlockPos::new(5, 5, 5));
    assert_eq!(hit.block_state, builtin::STONE);
    assert_eq!(hit.face, Direction::West);
    assert_near(hit.distance, 3.5, 1.0e-12, "distance through fluids");
}

#[test]
fn raycast_max_distance_miss_and_invalid_inputs() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    world
        .set_block(BlockPos::new(5, 5, 5), builtin::STONE, &reg)
        .unwrap();

    // Distance to x = 5.0 from x = 1.0 is 4.0.
    assert!(raycast(&world, &reg, Vec3::new(1.0, 5.5, 5.5), Vec3::X, 3.999).is_none());
    let exact = raycast(&world, &reg, Vec3::new(1.0, 5.5, 5.5), Vec3::X, 4.0)
        .expect("hit at exact max_distance");
    assert_eq!(exact.block_pos, BlockPos::new(5, 5, 5));

    // Invalid inputs return None without panicking.
    assert!(raycast(&world, &reg, Vec3::new(1.0, 5.5, 5.5), Vec3::ZERO, 5.0).is_none());
    assert!(raycast(&world, &reg, Vec3::new(1.0, 5.5, 5.5), Vec3::X, -1.0).is_none());
    assert!(raycast(&world, &reg, Vec3::new(f64::NAN, 0.0, 0.0), Vec3::X, 5.0).is_none());
}

#[test]
fn raycast_origin_inside_solid_and_negative_coords() {
    let (reg, mut world) = world_with_chunks(&[(0, 0), (-1, -1)]);
    world
        .set_block(BlockPos::new(2, 2, 2), builtin::STONE, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(-5, -10, -5), builtin::STONE, &reg)
        .unwrap();

    // Origin strictly inside solid returns distance 0.0 and opposing dominant face.
    let origin = Vec3::new(2.5, 2.5, 2.5);
    let inside = raycast(&world, &reg, origin, Vec3::new(1.0, 0.0, 0.0), 5.0)
        .expect("origin inside solid returns hit at t=0");
    assert_eq!(inside.block_pos, BlockPos::new(2, 2, 2));
    assert_eq!(inside.distance, 0.0);
    assert_eq!(inside.hit_point, origin);
    assert_eq!(inside.face, Direction::West);

    // Negative coordinates raycast.
    let neg_hit = raycast(
        &world,
        &reg,
        Vec3::new(-2.5, -9.5, -4.5),
        Vec3::new(-1.0, 0.0, 0.0),
        5.0,
    )
    .expect("hits block in negative coordinates");
    assert_eq!(neg_hit.block_pos, BlockPos::new(-5, -10, -5));
    assert_eq!(neg_hit.face, Direction::East);
    assert_near(neg_hit.distance, 1.5, 1.0e-12, "negative coord distance");
}

#[test]
fn raycast_diagonal_tie_determinism_and_unloaded_stop() {
    // Load (0, 0) and (2, 0), leaving (1, 0) unloaded as a gap.
    let (reg, mut world) = world_with_chunks(&[(0, 0), (2, 0)]);
    world
        .set_block(BlockPos::new(3, 3, 3), builtin::STONE, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(34, 5, 5), builtin::STONE, &reg)
        .unwrap();

    // Exact diagonal ray through integer corners (0,0,0) -> (1,1,1) -> (2,2,2) -> (3,3,3).
    let first = raycast(
        &world,
        &reg,
        Vec3::new(0.5, 0.5, 0.5),
        Vec3::new(1.0, 1.0, 1.0),
        10.0,
    )
    .expect("diagonal ray hits (3,3,3)");
    for _ in 0..20 {
        let again = raycast(
            &world,
            &reg,
            Vec3::new(0.5, 0.5, 0.5),
            Vec3::new(1.0, 1.0, 1.0),
            10.0,
        )
        .expect("repeated diagonal hit");
        assert_eq!(first.block_pos, again.block_pos);
        assert_eq!(first.face, again.face);
        assert_eq!(first.distance.to_bits(), again.distance.to_bits());
        assert_eq!(first.hit_point.x.to_bits(), again.hit_point.x.to_bits());
        assert_eq!(first.hit_point.y.to_bits(), again.hit_point.y.to_bits());
        assert_eq!(first.hit_point.z.to_bits(), again.hit_point.z.to_bits());
    }

    // Ray aiming from chunk (0,0) across unloaded chunk (1,0) toward stone in chunk (2,0)
    // must stop at unloaded boundary and return None.
    let blocked = raycast(&world, &reg, Vec3::new(14.5, 5.5, 5.5), Vec3::X, 30.0);
    assert!(
        blocked.is_none(),
        "ray must terminate at unloaded chunk boundary"
    );
}

#[test]
fn determinism_bit_for_bit_across_runs() {
    fn run_scenario() -> (Vec<MoveResult>, Option<RaycastHit>) {
        let (reg, mut world) = world_with_chunks(&[(0, 0)]);
        fill_floor(&mut world, &reg, 0..=12, 0, 0..=12);
        world
            .set_block(BlockPos::new(4, 1, 4), builtin::OAK_SLAB_BOTTOM, &reg)
            .unwrap();
        world
            .set_block(BlockPos::new(6, 1, 4), builtin::STONE, &reg)
            .unwrap();
        world
            .set_block(BlockPos::new(6, 2, 4), builtin::STONE, &reg)
            .unwrap();
        world
            .set_block(BlockPos::new(5, 4, 4), builtin::STONE, &reg)
            .unwrap();

        let mut aabb = Aabb::from_player_feet(Vec3::new(2.5, 1.0, 4.5));
        let mut vy = 0.0;
        let mut results = Vec::new();

        for tick in 0..25 {
            if tick == 10 {
                vy = JUMP_VELOCITY;
            }
            let (dy, next_vy) =
                integrate_vertical_step(vy, GRAVITY, TERMINAL_VELOCITY, DEFAULT_TICK_DT);
            let res = move_and_collide(&world, &reg, aabb, Vec3::new(0.22, dy, 0.05));
            aabb = res.aabb;
            vy = if res.on_ground || res.hit_head {
                0.0
            } else {
                next_vy
            };
            results.push(res);
        }

        let eye = Vec3::new(
            aabb.feet_center().x,
            aabb.feet_center().y + PLAYER_EYE_HEIGHT,
            aabb.feet_center().z,
        );
        let hit = raycast(&world, &reg, eye, Vec3::new(0.8, -0.3, 0.2), 6.0);
        (results, hit)
    }

    let (r1, h1) = run_scenario();
    let (r2, h2) = run_scenario();
    assert_eq!(r1.len(), r2.len());
    for (a, b) in r1.iter().zip(r2.iter()) {
        assert_eq!(a.aabb.min.x.to_bits(), b.aabb.min.x.to_bits());
        assert_eq!(a.aabb.min.y.to_bits(), b.aabb.min.y.to_bits());
        assert_eq!(a.aabb.min.z.to_bits(), b.aabb.min.z.to_bits());
        assert_eq!(a.aabb.max.x.to_bits(), b.aabb.max.x.to_bits());
        assert_eq!(a.aabb.max.y.to_bits(), b.aabb.max.y.to_bits());
        assert_eq!(a.aabb.max.z.to_bits(), b.aabb.max.z.to_bits());
        assert_eq!(a.contacts, b.contacts);
        assert_eq!(a.on_ground, b.on_ground);
        assert_eq!(a.hit_head, b.hit_head);
        assert_eq!(a.stepped_up, b.stepped_up);
    }
    let (h1, h2) = (h1.expect("hit 1"), h2.expect("hit 2"));
    assert_eq!(h1.block_pos, h2.block_pos);
    assert_eq!(h1.face, h2.face);
    assert_eq!(h1.distance.to_bits(), h2.distance.to_bits());
}

#[test]
fn far_coordinate_precision_and_type_sizes() {
    // Test at x = 100_000 (chunk 6250) where f32 precision degrades badly.
    let cx = 6250;
    let bx = cx * 16 + 4; // 100_004
    let (reg, mut world) = world_with_chunks(&[(cx, 0)]);
    for x in (bx - 2)..=(bx + 3) {
        for z in 2..=6 {
            world
                .set_block(BlockPos::new(x, 0, z), builtin::STONE, &reg)
                .unwrap();
        }
    }
    world
        .set_block(BlockPos::new(bx + 2, 1, 4), builtin::STONE, &reg)
        .unwrap();

    let mut aabb = Aabb::from_player_feet(Vec3::new(f64::from(bx) + 0.5, 1.0, 4.5));
    for _ in 0..50 {
        let res = move_and_collide(&world, &reg, aabb, Vec3::new(0.1, -0.07, 0.0));
        aabb = res.aabb;
        assert!(res.on_ground);
        assert_eq!(aabb.min.y.to_bits(), 1.0_f64.to_bits());
    }
    assert_eq!(aabb.max.x.to_bits(), f64::from(bx + 2).to_bits());

    // Pin documented constants and struct sizes on 64-bit targets.
    assert_eq!(PLAYER_WIDTH.to_bits(), 0.6_f64.to_bits());
    assert_eq!(PLAYER_HALF_WIDTH.to_bits(), 0.3_f64.to_bits());
    assert_eq!(PLAYER_HEIGHT.to_bits(), 1.8_f64.to_bits());
    assert_eq!(PLAYER_EYE_HEIGHT.to_bits(), 1.62_f64.to_bits());
    assert_eq!(STEP_HEIGHT.to_bits(), 0.6_f64.to_bits());

    assert_eq!(size_of::<Vec3>(), 24);
    assert_eq!(size_of::<Aabb>(), 48);
    assert_eq!(size_of::<AxisContacts>(), 6);
    assert_eq!(size_of::<Medium>(), 1);
    assert_eq!(size_of::<MediumOverlap>(), 2);
    assert_eq!(size_of::<FluidConstants>(), 32);
    assert_eq!(size_of::<MoveResult>(), 112);
    assert_eq!(size_of::<RaycastHit>(), 48);
}

#[test]
fn regression_walk_off_ledge_clears_on_ground() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    world
        .set_block(BlockPos::new(4, 0, 4), builtin::STONE, &reg)
        .unwrap();

    // Player resting at edge of (4, 0, 4): feet x = 4.9 -> aabb x in [4.6, 5.2].
    let edge_player = Aabb::from_player_feet(Vec3::new(4.9, 1.0, 4.5));
    // Stationary downward sweep remains on_ground.
    let stay = move_and_collide(&world, &reg, edge_player, Vec3::new(0.0, -0.07, 0.0));
    assert!(
        stay.on_ground,
        "stationary player on ledge must stay on_ground"
    );

    // Moving +0.5 in X carries AABB to [5.1, 5.7], completely over air at (5, 0, 4).
    let off = move_and_collide(&world, &reg, edge_player, Vec3::new(0.5, -0.07, 0.0));
    assert!(
        !off.on_ground,
        "player carried completely off ledge must not report phantom on_ground"
    );
    assert!(off.feet_center.x > 5.3);
}

#[test]
fn regression_extreme_y_above_max_y_does_not_hang() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    world
        .set_block(BlockPos::new(4, 10, 4), builtin::STONE, &reg)
        .unwrap();

    // 1. Huge upward displacement above MAX_Y in loaded chunk finishes immediately.
    let high = Aabb::from_player_feet(Vec3::new(4.5, f64::from(MAX_Y) + 5.0, 4.5));
    let up = move_and_collide(&world, &reg, high, Vec3::new(0.0, 1.0e9, 0.0));
    assert!(!up.hit_head);
    assert_near(
        up.feet_center.y,
        f64::from(MAX_Y) + 5.0 + 1.0e9,
        1.0,
        "unblocked extreme +Y above MAX_Y",
    );

    // 2. Huge downward fall from high above MAX_Y lands cleanly on stone at y = 11.0.
    let sky = Aabb::from_player_feet(Vec3::new(4.5, 1.0e8, 4.5));
    let fall = move_and_collide(&world, &reg, sky, Vec3::new(0.0, -1.0e8, 0.0));
    assert!(fall.on_ground);
    assert_eq!(fall.feet_center.y.to_bits(), 11.0_f64.to_bits());

    // 3. Pure vertical downward raycast from high above MAX_Y hits stone at y = 11.0.
    let hit = raycast(
        &world,
        &reg,
        Vec3::new(4.5, 1.0e8, 4.5),
        Vec3::new(0.0, -1.0, 0.0),
        1.0e8,
    )
    .expect("vertical ray from high sky hits stone");
    assert_eq!(hit.block_pos, BlockPos::new(4, 10, 4));
    assert_eq!(hit.face, Direction::Up);
}

#[test]
fn regression_inverted_aabb_rejected_safely() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    world
        .set_block(BlockPos::new(4, 4, 4), builtin::STONE, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(4, 5, 4), builtin::WATER, &reg)
        .unwrap();

    let inverted = Aabb {
        min: Vec3::new(5.0, 5.0, 5.0),
        max: Vec3::new(4.0, 4.0, 4.0),
    };
    let moved = move_and_collide(&world, &reg, inverted, Vec3::new(1.0, 0.0, 0.0));
    assert_eq!(moved.aabb, inverted);
    assert_eq!(moved.actual_delta, Vec3::ZERO);
    assert!(!moved.on_ground);
    assert!(!is_aabb_free(&world, &reg, inverted));
    assert!(!would_block_overlap_aabb(
        BlockPos::new(4, 4, 4),
        builtin::STONE,
        &reg,
        inverted
    ));
    assert_eq!(
        query_aabb_medium(&world, &reg, inverted),
        MediumOverlap::default()
    );
}

#[test]
fn regression_raycast_exact_max_distance_diagonal() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    world
        .set_block(BlockPos::new(5, 5, 4), builtin::STONE, &reg)
        .unwrap();

    // From (0.0, 0.0, 4.5) along (1, 1, 0), corner of (5, 5, 4) is at exact distance 5 * sqrt(2).
    let exact_dist = 5.0 * 2.0_f64.sqrt();
    let hit = raycast(
        &world,
        &reg,
        Vec3::new(0.0, 0.0, 4.5),
        Vec3::new(1.0, 1.0, 0.0),
        exact_dist,
    )
    .expect("diagonal ray at exact max_distance must hit");
    assert_eq!(hit.block_pos, BlockPos::new(5, 5, 4));
    assert_near(hit.distance, exact_dist, 1.0e-12, "exact diagonal distance");
}

#[test]
fn non_full_targeting_uses_real_extents_for_wire_torch_and_lever() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    // Redstone wire at (4, 1, 4) with stone target behind at (6, 1, 4).
    world
        .set_block(BlockPos::new(4, 1, 4), builtin::REDSTONE_WIRE_0, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(6, 1, 4), builtin::STONE, &reg)
        .unwrap();

    // High ray (y + 0.9) passes over the 1/16-tall wire and hits stone behind.
    let over_wire = raycast(
        &world,
        &reg,
        Vec3::new(2.0, 1.9, 4.5),
        Vec3::new(1.0, 0.0, 0.0),
        10.0,
    )
    .expect("ray above wire must hit stone behind");
    assert_eq!(over_wire.block_pos, BlockPos::new(6, 1, 4));
    assert_eq!(over_wire.block_state, builtin::STONE);

    // Low ray (y + 0.03) hits the wire itself.
    let hit_wire = raycast(
        &world,
        &reg,
        Vec3::new(2.0, 1.03, 4.5),
        Vec3::new(1.0, 0.0, 0.0),
        10.0,
    )
    .expect("ray at y+0.03 must hit redstone wire");
    assert_eq!(hit_wire.block_pos, BlockPos::new(4, 1, 4));
    assert_eq!(hit_wire.block_state, builtin::REDSTONE_WIRE_0);

    // Torch at (4, 1, 8): extents x,z in [7/16, 9/16], y in [0, 10/16].
    world
        .set_block(BlockPos::new(4, 1, 8), builtin::TORCH, &reg)
        .unwrap();
    // Ray beside the torch (z = 8 + 3/16, outside 7/16..9/16) misses completely.
    assert!(raycast(
        &world,
        &reg,
        Vec3::new(2.0, 1.3, 8.0 + 3.0 / 16.0),
        Vec3::new(1.0, 0.0, 0.0),
        10.0,
    )
    .is_none());
    // Ray through the torch's centre hits.
    let hit_torch = raycast(
        &world,
        &reg,
        Vec3::new(2.0, 1.3, 8.5),
        Vec3::new(1.0, 0.0, 0.0),
        10.0,
    )
    .expect("ray through torch centre must hit");
    assert_eq!(hit_torch.block_pos, BlockPos::new(4, 1, 8));
    assert_eq!(hit_torch.block_state, builtin::TORCH);

    // Lever at (4, 1, 11): extents x,z in [6/16, 10/16], y in [0, 8/16].
    world
        .set_block(BlockPos::new(4, 1, 11), builtin::LEVER_OFF, &reg)
        .unwrap();
    assert!(raycast(
        &world,
        &reg,
        Vec3::new(2.0, 1.7, 11.5),
        Vec3::new(1.0, 0.0, 0.0),
        10.0,
    )
    .is_none());
    let hit_lever = raycast(
        &world,
        &reg,
        Vec3::new(2.0, 1.25, 11.5),
        Vec3::new(1.0, 0.0, 0.0),
        10.0,
    )
    .expect("ray through lever centre must hit");
    assert_eq!(hit_lever.block_pos, BlockPos::new(4, 1, 11));
    assert_eq!(hit_lever.block_state, builtin::LEVER_OFF);
}

#[test]
fn lantern_blocks_collision_while_props_remain_walk_through() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    fill_floor(&mut world, &reg, 0..=12, 0, 0..=12);

    // Player stands on y=1.0 (head spans up to y=2.8). Lantern at (5, 2, 4) spans
    // x,z in [5+5/16, 5+11/16], y in [2.5, 3.0] — directly blocking head height.
    world
        .set_block(BlockPos::new(5, 2, 4), builtin::LANTERN, &reg)
        .unwrap();
    let player = Aabb::from_player_feet(Vec3::new(4.0, 1.0, 4.5));
    let blocked = move_and_collide(&world, &reg, player, Vec3::new(2.0, 0.0, 0.0));
    assert!(blocked.contacts.pos_x, "lantern at head height must block");
    let expected_x = 5.0 + 5.0 / 16.0 - 0.3;
    assert_near(
        blocked.feet_center.x,
        expected_x,
        1.0e-12,
        "player stops flush against lantern min.x",
    );

    // Torch, redstone wire, and lever remain walk-through.
    world
        .set_block(BlockPos::new(5, 1, 8), builtin::TORCH, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(6, 1, 8), builtin::REDSTONE_WIRE_15, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(7, 1, 8), builtin::LEVER_ON, &reg)
        .unwrap();
    let walker = Aabb::from_player_feet(Vec3::new(4.0, 1.0, 8.5));
    let through = move_and_collide(&world, &reg, walker, Vec3::new(4.5, 0.0, 0.0));
    assert!(!through.contacts.pos_x, "props must not block movement");
    assert_near(
        through.feet_center.x,
        8.5,
        1.0e-12,
        "walked straight through",
    );
}

#[test]
fn fluid_medium_respects_level_surface_height() {
    let (reg, mut world) = world_with_chunks(&[(0, 0)]);
    fill_floor(&mut world, &reg, 0..=10, 0, 0..=10);
    // Water source (surface 14/16 = 0.875) at (3, 1, 3).
    world
        .set_block(BlockPos::new(3, 1, 3), builtin::WATER, &reg)
        .unwrap();
    // Level-1 flowing water (surface 14/16 * 1/8 = 0.109375) at (5, 1, 3).
    world
        .set_block(BlockPos::new(5, 1, 3), builtin::WATER_LEVEL_1, &reg)
        .unwrap();

    // Point queries on level-1 flow.
    assert_eq!(
        query_point_medium(&world, &reg, Vec3::new(5.5, 1.9, 3.5)),
        Medium::Air
    );
    assert_eq!(
        query_point_medium(&world, &reg, Vec3::new(5.5, 1.05, 3.5)),
        Medium::Water
    );

    // Point queries on water source (surface 0.875).
    assert_eq!(
        query_point_medium(&world, &reg, Vec3::new(3.5, 1.9, 3.5)),
        Medium::Air
    );
    assert_eq!(
        query_point_medium(&world, &reg, Vec3::new(3.5, 1.5, 3.5)),
        Medium::Water
    );

    // AABB standing flush on top of source surface (feet at y = 1 + 14/16) is dry.
    let on_surface = Aabb::from_player_feet(Vec3::new(3.5, 1.0 + 14.0 / 16.0, 3.5));
    assert!(!query_aabb_medium(&world, &reg, on_surface).is_in_fluid());

    // AABB sunk halfway into source cell reports Water overlap.
    let sunk_halfway = Aabb::from_player_feet(Vec3::new(3.5, 1.0 + 7.0 / 16.0, 3.5));
    assert_eq!(
        query_aabb_medium(&world, &reg, sunk_halfway).dominant(),
        Medium::Water
    );

    // AABB above shallow level-1 flow (feet at y = 1.2 > 1.109375) is dry.
    let above_shallow = Aabb::from_player_feet(Vec3::new(5.5, 1.2, 3.5));
    assert!(!query_aabb_medium(&world, &reg, above_shallow).is_in_fluid());
}
