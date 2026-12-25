//! Comprehensive integration test suite for `zc-sim` (R5b).

use std::f64::consts::FRAC_PI_2;
use std::mem::size_of;
use zc_physics::constants::{PLAYER_EYE_HEIGHT, SNEAK_SPEED, SPRINT_SPEED, WALK_SPEED};
use zc_physics::{Medium, Vec3};
use zc_registry::{builtin, BlockStateId, Registry};
use zc_sim::{
    look_direction, ActionOutcome, ActionRefusal, BlockEdit, InputFrame, MoveMode, PlayerState,
    ScheduleError, ScheduledQueue, ScheduledUpdate, Sim, SimRng, TickAccumulator,
    ACTION_COOLDOWN_TICKS, COYOTE_TICKS, DEFAULT_HOTBAR, DEFAULT_RANDOM_TICKS_PER_SECTION,
    HOTBAR_SIZE, MAX_PITCH, MAX_TICKS_PER_FRAME, TICK_DT,
};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World, SECTION_COUNT};

fn flat_world(reg: &Registry) -> World {
    let mut world = World::new();
    for cx in -1..=1 {
        for cz in -1..=1 {
            world.insert_chunk(ChunkPos::new(cx, cz), ChunkColumn::new());
        }
    }
    for x in -16..32 {
        for z in -16..32 {
            world
                .set_block(BlockPos::new(x, 0, z), builtin::STONE, reg)
                .unwrap();
        }
    }
    world
}

fn assert_player_bits_eq(a: &PlayerState, b: &PlayerState) {
    assert_eq!(a.feet.x.to_bits(), b.feet.x.to_bits());
    assert_eq!(a.feet.y.to_bits(), b.feet.y.to_bits());
    assert_eq!(a.feet.z.to_bits(), b.feet.z.to_bits());
    assert_eq!(a.velocity.x.to_bits(), b.velocity.x.to_bits());
    assert_eq!(a.velocity.y.to_bits(), b.velocity.y.to_bits());
    assert_eq!(a.velocity.z.to_bits(), b.velocity.z.to_bits());
    assert_eq!(a.yaw.to_bits(), b.yaw.to_bits());
    assert_eq!(a.pitch.to_bits(), b.pitch.to_bits());
    assert_eq!(a.on_ground, b.on_ground);
    assert_eq!(a.mode, b.mode);
    assert_eq!(a.selected_slot, b.selected_slot);
    assert_eq!(a.hotbar, b.hotbar);
}

#[test]
fn spawn_fall_land_and_rest_stable() {
    let reg = Registry::builtin();
    let mut world = flat_world(&reg);
    let mut sim = Sim::new(Vec3::new(4.5, 5.0, 4.5), 1);

    let mut landed_tick = None;
    for t in 1..=60 {
        let report = sim.step(&mut world, &reg, &InputFrame::default());
        assert_eq!(report.tick, t);
        if report.landed {
            landed_tick = Some(t);
            break;
        }
    }

    assert!(landed_tick.is_some(), "player should land on floor");
    assert!(sim.player().on_ground);
    assert_eq!(sim.player().feet.y.to_bits(), 1.0_f64.to_bits());
    assert_eq!(sim.player().velocity.y.to_bits(), 0.0_f64.to_bits());

    // Rest for 60 more ticks and verify bit-exact stability.
    for _ in 0..60 {
        let report = sim.step(&mut world, &reg, &InputFrame::default());
        assert!(sim.player().on_ground);
        assert!(!report.landed);
        assert_eq!(sim.player().feet.y.to_bits(), 1.0_f64.to_bits());
        assert_eq!(sim.player().velocity.y.to_bits(), 0.0_f64.to_bits());
    }
}

#[test]
fn walk_acceleration_to_walk_speed_and_friction_stop() {
    let reg = Registry::builtin();
    let mut world = flat_world(&reg);
    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 10.5), 2);
    sim.step(&mut world, &reg, &InputFrame::default());
    assert!(sim.player().on_ground);

    let walk_in = InputFrame {
        forward: true,
        ..InputFrame::default()
    };
    for _ in 0..10 {
        sim.step(&mut world, &reg, &walk_in);
    }
    let speed = (-sim.player().velocity.z).abs();
    assert!(
        (speed - WALK_SPEED).abs() < 1.0e-6,
        "expected walk speed {WALK_SPEED}, got {speed}"
    );
    assert!(sim.player().feet.z < 10.5);

    // Release movement keys and verify friction stops player completely.
    for _ in 0..20 {
        sim.step(&mut world, &reg, &InputFrame::default());
    }
    assert_eq!(sim.player().velocity.x, 0.0);
    assert_eq!(sim.player().velocity.z, 0.0);
}

#[test]
fn sprint_faster_than_walk_and_sneak_slower() {
    let reg = Registry::builtin();
    let mut world = flat_world(&reg);

    let run_speed = |world: &mut World, input: InputFrame| -> f64 {
        let mut sim = Sim::new(Vec3::new(4.5, 1.0, 20.5), 3);
        sim.step(world, &reg, &InputFrame::default());
        for _ in 0..10 {
            sim.step(world, &reg, &input);
        }
        let v = sim.player().velocity;
        (v.x * v.x + v.z * v.z).sqrt()
    };

    let walk_v = run_speed(
        &mut world,
        InputFrame {
            forward: true,
            ..InputFrame::default()
        },
    );
    let sprint_v = run_speed(
        &mut world,
        InputFrame {
            forward: true,
            sprint: true,
            ..InputFrame::default()
        },
    );
    let sneak_v = run_speed(
        &mut world,
        InputFrame {
            forward: true,
            sneak: true,
            ..InputFrame::default()
        },
    );
    let sneak_sprint_v = run_speed(
        &mut world,
        InputFrame {
            forward: true,
            sprint: true,
            sneak: true,
            ..InputFrame::default()
        },
    );
    let back_sprint_v = run_speed(
        &mut world,
        InputFrame {
            back: true,
            sprint: true,
            ..InputFrame::default()
        },
    );

    assert!((walk_v - WALK_SPEED).abs() < 1.0e-6);
    assert!((sprint_v - SPRINT_SPEED).abs() < 1.0e-6);
    assert!((sneak_v - SNEAK_SPEED).abs() < 1.0e-6);
    assert!(sprint_v > walk_v);
    assert!(sneak_v < walk_v);
    assert!((sneak_sprint_v - SNEAK_SPEED).abs() < 1.0e-6);
    assert!((back_sprint_v - WALK_SPEED).abs() < 1.0e-6);
}

#[test]
fn jump_apex_in_pinned_range_and_lands_back() {
    let reg = Registry::builtin();
    let mut world = flat_world(&reg);
    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 4.5), 4);
    sim.step(&mut world, &reg, &InputFrame::default());
    assert!(sim.player().on_ground);

    let start_y = sim.player().feet.y;
    let mut max_y = start_y;
    let mut landed = false;

    for tick in 0..40 {
        let input = InputFrame {
            jump: tick == 0,
            ..InputFrame::default()
        };
        let report = sim.step(&mut world, &reg, &input);
        if tick == 0 {
            assert!(report.jumped);
        }
        if sim.player().feet.y > max_y {
            max_y = sim.player().feet.y;
        }
        if tick > 0 && report.landed {
            landed = true;
            break;
        }
    }

    let apex = max_y - start_y;
    assert!(
        (1.25..1.5).contains(&apex),
        "jump apex {apex} must be in [1.25, 1.5)"
    );
    assert!(
        (apex - 1.26).abs() < 1.0e-9,
        "20 TPS midpoint jump apex should match zc-physics pinned 1.26, got {apex}"
    );
    assert!(landed, "player should land back on floor");
    assert_eq!(sim.player().feet.y.to_bits(), start_y.to_bits());
}

#[test]
fn coyote_jump_succeeds_inside_window_and_fails_after() {
    let reg = Registry::builtin();

    let make_ledge = || -> World {
        let mut world = World::new();
        world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
        for x in 0..16 {
            for z in 5..16 {
                world
                    .set_block(BlockPos::new(x, 0, z), builtin::STONE, &reg)
                    .unwrap();
            }
        }
        world
    };

    let walk_off_and_jump = |delay_air_ticks: u8| -> bool {
        let mut world = make_ledge();
        let mut sim = Sim::new(Vec3::new(4.5, 1.0, 5.2), 5);
        sim.step(&mut world, &reg, &InputFrame::default());
        assert!(sim.player().on_ground);

        let walk = InputFrame {
            forward: true,
            ..InputFrame::default()
        };
        while sim.player().on_ground {
            sim.step(&mut world, &reg, &walk);
        }

        for _ in 0..delay_air_ticks {
            let r = sim.step(&mut world, &reg, &InputFrame::default());
            assert!(!r.jumped);
        }

        let jump_in = InputFrame {
            jump: true,
            ..InputFrame::default()
        };
        let r = sim.step(&mut world, &reg, &jump_in);
        r.jumped
    };

    for delay in 0..COYOTE_TICKS {
        assert!(
            walk_off_and_jump(delay),
            "coyote jump should succeed after {delay} airborne ticks"
        );
    }
    assert!(
        !walk_off_and_jump(COYOTE_TICKS),
        "coyote jump must fail after {COYOTE_TICKS} airborne ticks"
    );
}

#[test]
fn buffered_jump_fires_on_landing_and_expires_if_too_early() {
    let reg = Registry::builtin();
    let mut world = flat_world(&reg);

    // Drop from y = 1.12 so landing occurs on tick 2 (inside 3-tick jump buffer).
    let mut sim = Sim::new(Vec3::new(4.5, 1.12, 4.5), 6);
    let r1 = sim.step(
        &mut world,
        &reg,
        &InputFrame {
            jump: true,
            ..InputFrame::default()
        },
    );
    assert!(!r1.jumped);
    assert!(!sim.player().on_ground);

    let mut fired = false;
    for _ in 0..5 {
        let r = sim.step(&mut world, &reg, &InputFrame::default());
        if r.jumped {
            fired = true;
            break;
        }
    }
    assert!(fired, "buffered jump should fire automatically on landing");
    assert!(sim.player().velocity.y > 0.0);

    // Pressing jump far above ground (y = 4.0) expires before landing.
    let mut high_sim = Sim::new(Vec3::new(4.5, 4.0, 4.5), 6);
    high_sim.step(
        &mut world,
        &reg,
        &InputFrame {
            jump: true,
            ..InputFrame::default()
        },
    );
    let mut expired_fired = false;
    for _ in 0..20 {
        let r = high_sim.step(&mut world, &reg, &InputFrame::default());
        if r.jumped {
            expired_fired = true;
        }
    }
    assert!(
        !expired_fired,
        "jump buffer must expire before late landing"
    );
}

#[test]
fn wall_stop_while_walking() {
    let reg = Registry::builtin();
    let mut world = flat_world(&reg);
    for x in 0..10 {
        for y in 1..=3 {
            world
                .set_block(BlockPos::new(x, y, 2), builtin::STONE, &reg)
                .unwrap();
        }
    }

    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 5.0), 7);
    sim.step(&mut world, &reg, &InputFrame::default());

    let walk_north = InputFrame {
        forward: true,
        ..InputFrame::default()
    };
    let mut hit_wall = false;
    for _ in 0..40 {
        let r = sim.step(&mut world, &reg, &walk_north);
        if r.contacts.neg_z {
            hit_wall = true;
        }
    }

    assert!(hit_wall, "player should contact wall on -Z");
    assert!(
        (sim.player().feet.z - 3.3).abs() < 1.0e-7,
        "player should stop flush at z = 3.3, got {}",
        sim.player().feet.z
    );
    assert_eq!(sim.player().velocity.z, 0.0);
}

#[test]
fn slab_step_up_while_walking() {
    let reg = Registry::builtin();
    let mut world = flat_world(&reg);
    for x in 2..8 {
        world
            .set_block(BlockPos::new(x, 1, 3), builtin::OAK_SLAB_BOTTOM, &reg)
            .unwrap();
    }

    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 5.0), 8);
    sim.step(&mut world, &reg, &InputFrame::default());

    let walk_north = InputFrame {
        forward: true,
        ..InputFrame::default()
    };
    let mut stepped = false;
    for _ in 0..20 {
        let r = sim.step(&mut world, &reg, &walk_north);
        if r.stepped_up {
            stepped = true;
            break;
        }
    }

    assert!(stepped, "player should auto-step onto bottom slab");
    assert!(
        (sim.player().feet.y - 1.5).abs() < 1.0e-7,
        "feet.y should be 1.5 on top of bottom slab, got {}",
        sim.player().feet.y
    );
    assert!(sim.player().on_ground);
}

#[test]
fn fly_toggle_up_down_and_toggle_back_fall_and_ground_landing() {
    let reg = Registry::builtin();
    let mut world = flat_world(&reg);
    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 4.5), 9);
    sim.step(&mut world, &reg, &InputFrame::default());
    assert_eq!(sim.player().mode, MoveMode::Walk);

    // Toggle to Fly.
    sim.step(
        &mut world,
        &reg,
        &InputFrame {
            toggle_fly: true,
            ..InputFrame::default()
        },
    );
    assert_eq!(sim.player().mode, MoveMode::Fly);
    assert!(!sim.player().on_ground);

    // Fly upward.
    for _ in 0..10 {
        sim.step(
            &mut world,
            &reg,
            &InputFrame {
                jump: true,
                ..InputFrame::default()
            },
        );
    }
    let high_y = sim.player().feet.y;
    assert!(high_y > 3.0, "expected player to fly up, y = {high_y}");

    // Hover until damped to rest -> no gravity fall.
    for _ in 0..20 {
        sim.step(&mut world, &reg, &InputFrame::default());
    }
    let hover_y = sim.player().feet.y;
    sim.step(&mut world, &reg, &InputFrame::default());
    assert_eq!(sim.player().feet.y.to_bits(), hover_y.to_bits());

    // Fly downward partway.
    for _ in 0..5 {
        sim.step(
            &mut world,
            &reg,
            &InputFrame {
                sneak: true,
                ..InputFrame::default()
            },
        );
    }
    assert!(sim.player().feet.y < hover_y);

    // Toggle back to Walk in midair -> falls and lands.
    sim.step(
        &mut world,
        &reg,
        &InputFrame {
            toggle_fly: true,
            ..InputFrame::default()
        },
    );
    assert_eq!(sim.player().mode, MoveMode::Walk);
    let mut landed = false;
    for _ in 0..60 {
        let r = sim.step(&mut world, &reg, &InputFrame::default());
        if r.landed {
            landed = true;
            break;
        }
    }
    assert!(landed);
    assert_eq!(sim.player().feet.y.to_bits(), 1.0_f64.to_bits());

    // Toggle to Fly on ground then immediately toggle back to Walk -> detects ground on same tick.
    sim.step(
        &mut world,
        &reg,
        &InputFrame {
            toggle_fly: true,
            ..InputFrame::default()
        },
    );
    assert_eq!(sim.player().mode, MoveMode::Fly);
    let r = sim.step(
        &mut world,
        &reg,
        &InputFrame {
            toggle_fly: true,
            ..InputFrame::default()
        },
    );
    assert_eq!(sim.player().mode, MoveMode::Walk);
    assert!(sim.player().on_ground);
    assert!(r.landed);
}

#[test]
fn swim_water_sink_slowed_thrust_rises_and_lava_slower() {
    let reg = Registry::builtin();

    let make_pool = |fluid: BlockStateId| -> World {
        let mut world = flat_world(&reg);
        for x in 2..10 {
            for z in 2..10 {
                for y in 1..=8 {
                    world
                        .set_block(BlockPos::new(x, y, z), fluid, &reg)
                        .unwrap();
                }
            }
        }
        world
    };

    // 1. Passive sink in water is slower than dry gravity fall.
    let mut dry_world = flat_world(&reg);
    let mut dry_sim = Sim::new(Vec3::new(5.5, 8.0, 5.5), 10);
    let mut water_world = make_pool(builtin::WATER);
    let mut water_sim = Sim::new(Vec3::new(5.5, 8.0, 5.5), 10);

    for _ in 0..8 {
        dry_sim.step(&mut dry_world, &reg, &InputFrame::default());
        let r = water_sim.step(&mut water_world, &reg, &InputFrame::default());
        assert_eq!(r.medium, Medium::Water);
    }
    assert!(
        water_sim.player().feet.y > dry_sim.player().feet.y + 1.0,
        "water sink ({}) must be significantly slower than dry fall ({})",
        water_sim.player().feet.y,
        dry_sim.player().feet.y
    );

    // 2. Swim thrust rises in water.
    let start_swim_y = water_sim.player().feet.y;
    for _ in 0..15 {
        water_sim.step(
            &mut water_world,
            &reg,
            &InputFrame {
                jump: true,
                ..InputFrame::default()
            },
        );
    }
    assert!(
        water_sim.player().feet.y > start_swim_y + 0.5,
        "swim thrust should rise in water"
    );

    // 3. Lava horizontal & vertical movement is slower than water.
    let mut water_w = make_pool(builtin::WATER);
    let mut lava_w = make_pool(builtin::LAVA);
    let mut w_sim = Sim::new(Vec3::new(5.5, 4.0, 8.5), 11);
    let mut l_sim = Sim::new(Vec3::new(5.5, 4.0, 8.5), 11);

    let swim_fwd = InputFrame {
        forward: true,
        jump: true,
        ..InputFrame::default()
    };
    for _ in 0..15 {
        w_sim.step(&mut water_w, &reg, &swim_fwd);
        let lr = l_sim.step(&mut lava_w, &reg, &swim_fwd);
        assert_eq!(lr.medium, Medium::Lava);
    }
    let water_dist = 8.5 - w_sim.player().feet.z;
    let lava_dist = 8.5 - l_sim.player().feet.z;
    assert!(
        lava_dist < water_dist,
        "lava horizontal distance ({lava_dist}) must be less than water ({water_dist})"
    );
    assert!(
        l_sim.player().feet.y < w_sim.player().feet.y,
        "lava vertical rise ({}) must be less than water ({})",
        l_sim.player().feet.y,
        w_sim.player().feet.y
    );
}

#[test]
fn swim_water_ledge_exit_does_not_trap_player() {
    let reg = Registry::builtin();
    let swim_fwd = InputFrame {
        forward: true,
        jump: true,
        ..InputFrame::default()
    };
    let mut bank_world = flat_world(&reg);
    for x in 2..8 {
        for z in 4..8 {
            bank_world
                .set_block(BlockPos::new(x, 1, z), builtin::WATER, &reg)
                .unwrap();
            bank_world
                .set_block(BlockPos::new(x, 2, z), builtin::WATER, &reg)
                .unwrap();
        }
        for z in 2..4 {
            bank_world
                .set_block(BlockPos::new(x, 1, z), builtin::STONE, &reg)
                .unwrap();
            bank_world
                .set_block(BlockPos::new(x, 2, z), builtin::STONE, &reg)
                .unwrap();
        }
    }
    let mut exit_sim = Sim::new(Vec3::new(4.5, 1.5, 4.5), 12);
    let mut exited_onto_bank = false;
    for _ in 0..40 {
        exit_sim.step(&mut bank_world, &reg, &swim_fwd);
        if exit_sim.player().feet.y >= 3.0 && exit_sim.player().feet.z < 3.8 {
            exited_onto_bank = true;
            break;
        }
    }
    assert!(
        exited_onto_bank,
        "player must be able to exit water onto shoreline ledge, ended at {:?}",
        exit_sim.player().feet
    );
}

#[test]
fn break_stone_bedrock_creative_and_break_through_water() {
    let reg = Registry::builtin();
    let mut world = flat_world(&reg);

    world
        .set_block(BlockPos::new(4, 2, 3), builtin::WATER, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(4, 2, 2), builtin::STONE, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(4, 2, 1), builtin::BEDROCK, &reg)
        .unwrap();

    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 5.5), 13);
    sim.step(&mut world, &reg, &InputFrame::default());

    let aim_stone = InputFrame {
        yaw: 0.0,
        pitch: -0.05,
        break_held: true,
        ..InputFrame::default()
    };
    let r1 = sim.step(&mut world, &reg, &aim_stone);
    assert_eq!(
        r1.edits,
        vec![BlockEdit {
            pos: BlockPos::new(4, 2, 2),
            old_state: builtin::STONE,
            new_state: BlockStateId::AIR,
        }]
    );
    assert_eq!(
        r1.break_result,
        Some(ActionOutcome::Succeeded(BlockEdit {
            pos: BlockPos::new(4, 2, 2),
            old_state: builtin::STONE,
            new_state: BlockStateId::AIR,
        }))
    );
    assert_eq!(world.get_block(BlockPos::new(4, 2, 2)), BlockStateId::AIR);
    assert_eq!(world.get_block(BlockPos::new(4, 2, 3)), builtin::WATER);

    sim.step(&mut world, &reg, &InputFrame::default());
    let r2 = sim.step(&mut world, &reg, &aim_stone);
    // Creative instant-break includes bedrock (Minecraft parity);
    // survival refusal lives in break_ticks, not here.
    assert_eq!(r2.edits.len(), 1);
    assert_eq!(world.get_block(BlockPos::new(4, 2, 1)), BlockStateId::AIR);
}

#[test]
fn place_against_face_overlap_refused_replace_water_out_of_reach_and_hotbar_select() {
    let reg = Registry::builtin();
    let mut world = flat_world(&reg);

    world
        .set_block(BlockPos::new(4, 2, 2), builtin::STONE, &reg)
        .unwrap();

    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 5.5), 14);
    sim.step(&mut world, &reg, &InputFrame::default());

    // 1. Place against South face of (4, 2, 2) -> lands at (4, 2, 3) with slot 2 (STONE).
    let r1 = sim.step(
        &mut world,
        &reg,
        &InputFrame {
            yaw: 0.0,
            pitch: -0.05,
            hotbar_select: Some(2),
            place_held: true,
            ..InputFrame::default()
        },
    );
    assert_eq!(sim.player().selected_slot, 2);
    assert_eq!(sim.player().selected_block(), DEFAULT_HOTBAR[2]);
    assert_eq!(
        r1.edits,
        vec![BlockEdit {
            pos: BlockPos::new(4, 2, 3),
            old_state: BlockStateId::AIR,
            new_state: builtin::STONE,
        }]
    );
    assert_eq!(world.get_block(BlockPos::new(4, 2, 3)), builtin::STONE);

    // 2. Replace water at (4, 2, 4) with slot 6 (impulse command block,
    // placed facing the look direction: yaw 0 = North).
    world
        .set_block(BlockPos::new(4, 2, 4), builtin::WATER, &reg)
        .unwrap();
    sim.step(&mut world, &reg, &InputFrame::default());
    let r2 = sim.step(
        &mut world,
        &reg,
        &InputFrame {
            yaw: 0.0,
            pitch: -0.05,
            hotbar_select: Some(6),
            place_held: true,
            ..InputFrame::default()
        },
    );
    assert_eq!(
        r2.edits,
        vec![BlockEdit {
            pos: BlockPos::new(4, 2, 4),
            old_state: builtin::WATER,
            new_state: builtin::command_block_state(0, false, 3).unwrap(),
        }]
    );
    assert_eq!(
        world.get_block(BlockPos::new(4, 2, 4)),
        builtin::command_block_state(0, false, 3).unwrap()
    );

    // 3. Place inside player -> refused with OverlapsPlayer.
    // (Slot 2 = stone; slot 3 is now a water source, and fluid placement
    // is exempt from the player-overlap refusal by design.)
    sim.step(&mut world, &reg, &InputFrame::default());
    let r3 = sim.step(
        &mut world,
        &reg,
        &InputFrame {
            yaw: 0.0,
            pitch: -0.05,
            hotbar_select: Some(2),
            place_held: true,
            ..InputFrame::default()
        },
    );
    assert_eq!(r3.edits.len(), 0);
    assert_eq!(
        r3.place_result,
        Some(ActionOutcome::Refused(ActionRefusal::OverlapsPlayer))
    );
    assert_eq!(world.get_block(BlockPos::new(4, 2, 5)), BlockStateId::AIR);

    // 4. Out-of-reach placement refused.
    sim.step(&mut world, &reg, &InputFrame::default());
    let r4 = sim.step(
        &mut world,
        &reg,
        &InputFrame {
            yaw: 0.0,
            pitch: MAX_PITCH,
            place_held: true,
            ..InputFrame::default()
        },
    );
    assert_eq!(r4.edits.len(), 0);
    assert_eq!(
        r4.place_result,
        Some(ActionOutcome::Refused(ActionRefusal::NoTarget))
    );
}

#[test]
fn held_break_repeats_only_after_cooldown() {
    let reg = Registry::builtin();
    let mut world = flat_world(&reg);
    world
        .set_block(BlockPos::new(4, 2, 3), builtin::STONE, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(4, 2, 2), builtin::STONE, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(4, 2, 1), builtin::STONE, &reg)
        .unwrap();

    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 5.5), 15);
    sim.step(&mut world, &reg, &InputFrame::default());

    let hold_break = InputFrame {
        yaw: 0.0,
        pitch: -0.05,
        break_held: true,
        ..InputFrame::default()
    };

    let mut break_ticks = Vec::new();
    for tick in 0..12 {
        let r = sim.step(&mut world, &reg, &hold_break);
        if !r.edits.is_empty() {
            break_ticks.push(tick);
        }
    }

    let cd = usize::from(ACTION_COOLDOWN_TICKS);
    assert_eq!(break_ticks, vec![0, cd, cd * 2]);
}

#[test]
fn accumulator_16ms_frames_and_huge_frame_cap_and_interpolation() {
    let mut acc = TickAccumulator::new();
    let mut counts = Vec::new();
    let mut total_ticks = 0u32;

    // 100 frames at 16 ms = 1.60 s -> 32.0 ticks total (ticks + fractional alpha).
    for _ in 0..100 {
        let n = acc.advance(0.016);
        assert!(n <= 1, "16 ms frame must run 0 or 1 ticks, got {n}");
        counts.push(n);
        total_ticks += n;
    }
    let total_sim_ticks = f64::from(total_ticks) + acc.alpha();
    assert!(
        (total_sim_ticks - 32.0).abs() < 1.0e-9,
        "100 x 16ms should equal 32.0 ticks, got {total_sim_ticks}"
    );
    assert!(counts.contains(&0) && counts.contains(&1));

    // Huge 5-second hitch is capped at MAX_TICKS_PER_FRAME and drops backlog.
    let hitch_ticks = acc.advance(5.0);
    assert_eq!(hitch_ticks, MAX_TICKS_PER_FRAME);
    assert_eq!(acc.accumulated_seconds(), 0.0);
    assert_eq!(acc.alpha(), 0.0);

    // Non-finite / negative / zero dt do not mutate state.
    assert_eq!(acc.advance(f64::NAN), 0);
    assert_eq!(acc.advance(f64::INFINITY), 0);
    assert_eq!(acc.advance(-0.1), 0);
    assert_eq!(acc.advance(0.0), 0);

    // Verify Sim interpolation between prev_feet and current feet.
    let reg = Registry::builtin();
    let mut world = flat_world(&reg);
    let mut sim = Sim::new(Vec3::new(4.5, 5.0, 4.5), 16);
    sim.step(&mut world, &reg, &InputFrame::default());
    let prev = sim.prev_feet();
    let curr = sim.player().feet;
    assert_eq!(sim.interpolated_feet(0.0), prev);
    assert_eq!(sim.interpolated_feet(1.0), curr);
    let mid = sim.interpolated_feet(0.5);
    assert!((mid.y - (prev.y + (curr.y - prev.y) * 0.5)).abs() < 1.0e-12);
    let mid_eye = sim.interpolated_eye(0.5);
    assert!((mid_eye.y - (mid.y + PLAYER_EYE_HEIGHT)).abs() < 1.0e-12);
}

#[test]
fn scheduled_queue_order_drain_and_capacity_cap() {
    let mut q = ScheduledQueue::with_capacity_limit(5);
    let p = |x| BlockPos::new(x, 10, 0);

    let u_late = q.schedule(p(1), 0, 5, 0).unwrap();
    let u_due3_low = q.schedule(p(2), 0, 3, 2).unwrap();
    let u_due3_hi_a = q.schedule(p(3), 0, 3, -1).unwrap();
    let u_due3_hi_b = q.schedule(p(4), 0, 3, -1).unwrap();
    let u_due1 = q.schedule(p(5), 0, 1, 10).unwrap();

    assert_eq!(
        q.schedule(p(6), 0, 1, 0),
        Err(ScheduleError::QueueFull { capacity: 5 })
    );
    assert_eq!(q.len(), 5);

    let mut out = Vec::new();
    q.take_due(0, &mut out);
    assert_eq!(out.len(), 0);

    q.take_due(3, &mut out);
    assert_eq!(out, vec![u_due1, u_due3_hi_a, u_due3_hi_b, u_due3_low]);
    assert_eq!(q.len(), 1);
    assert_eq!(q.peek(), Some(u_late));

    q.take_due(5, &mut out);
    assert_eq!(out, vec![u_late]);
    assert!(q.is_empty());
}

#[test]
fn random_tick_sequence_reproducible_and_seed_sensitive() {
    let chunks = [ChunkPos::new(0, 0), ChunkPos::new(-1, 2)];

    let mut sim_a = Sim::new(Vec3::ZERO, 0xDEAD_BEEF);
    let mut sim_b = Sim::new(Vec3::ZERO, 0xDEAD_BEEF);
    let mut sim_c = Sim::new(Vec3::ZERO, 0xCAFE_BABE);

    let first_run_a = sim_a.next_random_ticks(&chunks);
    let first_run_b = sim_b.next_random_ticks(&chunks);
    let other_seed = sim_c.next_random_ticks(&chunks);

    let expected_len = chunks.len() * SECTION_COUNT * (DEFAULT_RANDOM_TICKS_PER_SECTION as usize);
    assert_eq!(first_run_a.len(), expected_len);
    assert_eq!(
        first_run_a, first_run_b,
        "identical seed must yield identical sequence"
    );
    assert_ne!(
        first_run_a, other_seed,
        "different seeds must yield different sequences"
    );

    for &pos in &first_run_a {
        assert!(pos.is_in_bounds());
        assert!(chunks.contains(&pos.chunk_pos()));
    }

    let second_run_a = sim_a.next_random_ticks(&chunks);
    let second_run_b = sim_b.next_random_ticks(&chunks);
    assert_eq!(second_run_a, second_run_b);
    assert_ne!(first_run_a, second_run_a);
}

#[test]
fn full_determinism_200_tick_script_identical_bits_and_edits() {
    let reg = Registry::builtin();

    let run_script = || -> (PlayerState, Vec<BlockEdit>, Vec<BlockPos>) {
        let mut world = flat_world(&reg);
        for x in 2..12 {
            world
                .set_block(BlockPos::new(x, 1, 2), builtin::OAK_SLAB_BOTTOM, &reg)
                .unwrap();
            world
                .set_block(BlockPos::new(x, 2, -2), builtin::STONE, &reg)
                .unwrap();
        }
        world
            .set_block(BlockPos::new(4, 1, 6), builtin::WATER, &reg)
            .unwrap();

        let mut sim = Sim::new(Vec3::new(4.5, 4.0, 8.5), 99_991);
        let mut all_edits = Vec::new();

        for t in 0..200u32 {
            let input = InputFrame {
                forward: (10..55).contains(&t) || (130..180).contains(&t),
                back: (90..105).contains(&t),
                left: (40..50).contains(&t),
                right: (140..160).contains(&t),
                jump: t == 25 || t == 55 || (112..120).contains(&t),
                sprint: (30..45).contains(&t),
                sneak: (120..128).contains(&t),
                yaw: f64::from(t % 36) * 0.04,
                pitch: if (60..88).contains(&t) {
                    -0.75
                } else {
                    -0.15 + f64::from(t % 10) * 0.03
                },
                break_held: (60..72).contains(&t),
                place_held: (75..88).contains(&t),
                hotbar_select: if t == 74 { Some(4) } else { None },
                toggle_fly: t == 110 || t == 129,
            };
            let report = sim.step(&mut world, &reg, &input);
            all_edits.extend(report.edits);
        }

        let chunks = world.sorted_chunk_positions();
        let rand_ticks = sim.next_random_ticks(&chunks);
        (*sim.player(), all_edits, rand_ticks)
    };

    let (p1, e1, r1) = run_script();
    let (p2, e2, r2) = run_script();

    assert_player_bits_eq(&p1, &p2);
    assert_eq!(e1, e2);
    assert_eq!(r1, r2);
    assert!(!e1.is_empty(), "script should exercise real block edits");
}

#[test]
fn orientation_helpers_and_documented_type_sizes() {
    let north = look_direction(0.0, 0.0);
    assert!((north.x).abs() < 1.0e-12);
    assert!((north.y).abs() < 1.0e-12);
    assert!((north.z + 1.0).abs() < 1.0e-12);

    let east = look_direction(FRAC_PI_2, 0.0);
    assert!((east.x - 1.0).abs() < 1.0e-12);
    assert!((east.z).abs() < 1.0e-12);

    assert_eq!(HOTBAR_SIZE, 9);
    assert_eq!(TICK_DT.to_bits(), 0.05_f64.to_bits());
    assert_eq!(size_of::<MoveMode>(), 1);
    assert_eq!(size_of::<ActionRefusal>(), 1);
    assert_eq!(size_of::<BlockEdit>(), 16);
    assert_eq!(size_of::<ActionOutcome>(), 20);
    assert_eq!(size_of::<TickAccumulator>(), 16);
    assert_eq!(size_of::<SimRng>(), 32);
    assert_eq!(size_of::<ScheduledUpdate>(), 32);
    assert_eq!(size_of::<PlayerState>(), 88);
    assert_eq!(size_of::<InputFrame>(), 32);
}

#[test]
fn regression_coyote_exact_window_without_phantom_grounded_tick() {
    let reg = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    world
        .set_block(BlockPos::new(4, 0, 5), builtin::STONE, &reg)
        .unwrap();

    // Stand near the -Z edge of (4, 0, 5): feet z = 4.75 -> aabb z in [4.45, 5.05].
    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 4.75), 201);
    sim.step(&mut world, &reg, &InputFrame::default());
    assert!(sim.player().on_ground);

    // Step forward (-Z) to leave (4, 0, 5) completely: on_ground must drop on the exact tick
    // the AABB clears z = 5.0 (no phantom grounded tick over air).
    let walk = InputFrame {
        forward: true,
        ..InputFrame::default()
    };
    sim.step(&mut world, &reg, &walk);
    assert!(
        sim.player().aabb().max.z <= 5.0,
        "player should have cleared block edge"
    );
    assert!(
        !sim.player().on_ground,
        "must not remain on_ground after clearing ledge"
    );
}

#[test]
fn regression_jump_buffer_full_three_tick_window() {
    let reg = Registry::builtin();
    let mut world = flat_world(&reg);

    // Press jump while airborne, then land after exactly 2 airborne ticks (tick 2 lands ->
    // tick 3 fires jump, utilizing the full JUMP_BUFFER_TICKS = 3 window).
    // From y = 1.35 with vy = 0:
    //   tick 1: dy = -0.035 -> y = 1.315 (air)
    //   tick 2: dy = -0.105 -> y = 1.210 (air)
    //   tick 3: dy = -0.175 -> y = 1.035 (air)
    //   tick 4: dy = -0.245 -> lands at y = 1.0
    // Test 1: press on tick 2, land on tick 4 (2 ticks later) -> fires on tick 5.
    let mut sim_in = Sim::new(Vec3::new(4.5, 1.35, 4.5), 202);
    sim_in.step(&mut world, &reg, &InputFrame::default()); // tick 1
    let r2 = sim_in.step(
        &mut world,
        &reg,
        &InputFrame {
            jump: true,
            ..InputFrame::default()
        },
    ); // tick 2: press jump (buffer = 3)
    assert!(!r2.jumped);
    let r3 = sim_in.step(&mut world, &reg, &InputFrame::default()); // tick 3: air (buffer -> 2)
    assert!(!r3.jumped && !sim_in.player().on_ground);
    let r4 = sim_in.step(&mut world, &reg, &InputFrame::default()); // tick 4: lands (buffer -> 1)
    assert!(r4.landed && !r4.jumped);
    let r5 = sim_in.step(&mut world, &reg, &InputFrame::default()); // tick 5: fires!
    assert!(
        r5.jumped,
        "jump pressed 2 ticks before landing must fire with JUMP_BUFFER_TICKS=3"
    );

    // Test 2: press on tick 1, land on tick 4 (3 ticks later) -> expires before tick 5.
    let mut sim_out = Sim::new(Vec3::new(4.5, 1.35, 4.5), 203);
    sim_out.step(
        &mut world,
        &reg,
        &InputFrame {
            jump: true,
            ..InputFrame::default()
        },
    ); // tick 1: buffer = 3
    sim_out.step(&mut world, &reg, &InputFrame::default()); // tick 2: buffer -> 2
    sim_out.step(&mut world, &reg, &InputFrame::default()); // tick 3: buffer -> 1
    let r4_out = sim_out.step(&mut world, &reg, &InputFrame::default()); // tick 4: lands, buffer -> 0
    assert!(r4_out.landed && !r4_out.jumped);
    let r5_out = sim_out.step(&mut world, &reg, &InputFrame::default()); // tick 5: expired
    assert!(!r5_out.jumped, "jump buffer must expire after 3 full ticks");
}

#[test]
fn regression_non_finite_player_state_no_panic_and_velocity_recovers() {
    let reg = Registry::builtin();
    let mut world = flat_world(&reg);

    // 1. Non-finite feet must not panic even in debug builds.
    let mut nan_sim = Sim::new(Vec3::new(f64::NAN, 1.0, 0.0), 204);
    let r = nan_sim.step(
        &mut world,
        &reg,
        &InputFrame {
            forward: true,
            break_held: true,
            place_held: true,
            ..InputFrame::default()
        },
    );
    assert_eq!(r.medium, Medium::Air);
    assert_eq!(
        r.break_result,
        Some(ActionOutcome::Refused(ActionRefusal::NoTarget))
    );
    assert_eq!(
        r.place_result,
        Some(ActionOutcome::Refused(ActionRefusal::NoTarget))
    );

    // 2. Non-finite velocity is sanitized to 0.0 and recovers immediately.
    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 4.5), 205);
    sim.step(&mut world, &reg, &InputFrame::default());
    sim.player_mut().velocity = Vec3::new(f64::NAN, f64::INFINITY, f64::NEG_INFINITY);
    sim.step(
        &mut world,
        &reg,
        &InputFrame {
            forward: true,
            ..InputFrame::default()
        },
    );
    assert!(sim.player().velocity.is_finite());
    assert!(sim.player().feet.is_finite());
    assert!(
        sim.player().velocity.z < 0.0,
        "movement must recover from NaN/inf velocity"
    );
}

#[test]
fn regression_place_identical_fluid_refused_without_noop_edit() {
    let reg = Registry::builtin();
    let mut world = flat_world(&reg);
    world
        .set_block(BlockPos::new(4, 2, 2), builtin::STONE, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(4, 2, 3), builtin::WATER, &reg)
        .unwrap();

    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 5.5), 206);
    assert!(sim.player_mut().set_hotbar_slot(0, builtin::WATER));
    sim.step(&mut world, &reg, &InputFrame::default());

    let r = sim.step(
        &mut world,
        &reg,
        &InputFrame {
            yaw: 0.0,
            pitch: -0.05,
            place_held: true,
            ..InputFrame::default()
        },
    );
    assert_eq!(
        r.edits.len(),
        0,
        "no-op fluid placement must not emit BlockEdit"
    );
    assert_eq!(
        r.place_result,
        Some(ActionOutcome::Refused(ActionRefusal::TargetOccupied))
    );
}

#[test]
fn regression_accumulator_f64_max_does_not_brick() {
    let mut acc = TickAccumulator::new();
    let ticks = acc.advance(f64::MAX);
    assert_eq!(ticks, MAX_TICKS_PER_FRAME);
    assert_eq!(acc.accumulated_seconds(), 0.0);
    assert_eq!(acc.alpha(), 0.0);

    // Must recover cleanly on normal frames afterward.
    assert_eq!(acc.advance(TICK_DT), 1);
}

#[test]
fn regression_scheduled_update_ord_eq_consistency_and_exact_interpolation_endpoints() {
    // 1. ScheduledUpdate::cmp must agree with PartialEq when pos differs.
    let a = ScheduledUpdate {
        pos: BlockPos::new(0, 1, 0),
        due_tick: 10,
        priority: 0,
        sequence: 1,
    };
    let b = ScheduledUpdate {
        pos: BlockPos::new(1, 1, 0),
        due_tick: 10,
        priority: 0,
        sequence: 1,
    };
    assert_ne!(a, b);
    assert_ne!(a.cmp(&b), std::cmp::Ordering::Equal);
    assert_eq!(a.cmp(&b), std::cmp::Ordering::Less);

    // 2. Interpolation endpoints are bit-exact at alpha 0.0 and 1.0 even at large coordinates.
    let reg = Registry::builtin();
    let mut world = World::new();
    let cx = 6250;
    world.insert_chunk(ChunkPos::new(cx, 0), ChunkColumn::new());
    let bx = cx * 16 + 4;
    let mut sim = Sim::new(Vec3::new(f64::from(bx) + 0.1, 10.0, 4.5), 207);
    sim.step(
        &mut world,
        &reg,
        &InputFrame {
            forward: true,
            ..InputFrame::default()
        },
    );
    let f0 = sim.interpolated_feet(0.0);
    let f1 = sim.interpolated_feet(1.0);
    assert_eq!(f0.x.to_bits(), sim.prev_feet().x.to_bits());
    assert_eq!(f0.y.to_bits(), sim.prev_feet().y.to_bits());
    assert_eq!(f0.z.to_bits(), sim.prev_feet().z.to_bits());
    assert_eq!(f1.x.to_bits(), sim.player().feet.x.to_bits());
    assert_eq!(f1.y.to_bits(), sim.player().feet.y.to_bits());
    assert_eq!(f1.z.to_bits(), sim.player().feet.z.to_bits());
}

#[test]
fn lever_toggles_with_empty_or_invalid_hand() {
    // Regression (external review 2026-12-25): try_place validated the
    // hotbar before the lever-toggle check, so an empty/invalid hand
    // could not toggle a lever.
    let reg = Registry::builtin();
    let mut world = flat_world(&reg);
    world
        .set_block(BlockPos::new(4, 2, 2), builtin::LEVER_OFF, &reg)
        .unwrap();
    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 5.5), 21);
    sim.step(&mut world, &reg, &InputFrame::default());

    let aim_lever = InputFrame {
        yaw: 0.0,
        pitch: -0.1,
        place_held: true,
        ..InputFrame::default()
    };

    // Empty hand (air in selected slot) still toggles.
    sim.player_mut().hotbar[0] = BlockStateId::AIR;
    let r = sim.step(&mut world, &reg, &aim_lever);
    assert_eq!(world.get_block(BlockPos::new(4, 2, 2)), builtin::LEVER_ON);
    assert!(matches!(r.place_result, Some(ActionOutcome::Succeeded(_))));

    // Release, then invalid (unregistered) hand toggles back.
    sim.step(&mut world, &reg, &InputFrame::default());
    sim.player_mut().hotbar[0] = BlockStateId::new(999);
    let r = sim.step(&mut world, &reg, &aim_lever);
    assert_eq!(world.get_block(BlockPos::new(4, 2, 2)), builtin::LEVER_OFF);
    assert!(matches!(r.place_result, Some(ActionOutcome::Succeeded(_))));
}

#[test]
fn scheduled_queue_deduplicates_exact_duplicates() {
    // Regression (external review 2026-12-25): a repeat command block's
    // self-reschedule colliding with a neighbor-change wake for the same
    // tick would double-trigger and duplicate forever without dedup.
    let pos = BlockPos::new(4, 2, 4);
    let mut queue = ScheduledQueue::new();
    let first = queue.schedule(pos, 10, 1, -3).unwrap();
    let again = queue.schedule(pos, 10, 1, -3).unwrap();
    assert_eq!(first, again);
    assert_eq!(queue.len(), 1);

    // Different priority or due tick at the same pos stays independent.
    queue.schedule(pos, 10, 1, 0).unwrap();
    queue.schedule(pos, 10, 2, -3).unwrap();
    assert_eq!(queue.len(), 3);

    // After draining, the same key can be scheduled again.
    let mut due = Vec::new();
    queue.take_due(11, &mut due);
    assert_eq!(due.len(), 2);
    queue.schedule(pos, 11, 0, -3).unwrap();
    assert_eq!(queue.len(), 2);

    // Clear also clears the dedup index.
    queue.clear();
    queue.schedule(pos, 11, 0, -3).unwrap();
    assert_eq!(queue.len(), 1);
}
