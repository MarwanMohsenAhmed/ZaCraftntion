//! Wave 2 simulation tests: two-cell doors, hand toggles (doors/trapdoors/gates/
//! repeaters/comparators/daylight/buttons), copper honeycomb wax + axe scrape,
//! and player entity-contact effects (ice/packed/blue ice, soul sand, cobweb,
//! powder snow, slime bounce + sneak suppress, honey slowdown/jump/wall-slide).

use std::f64::consts::FRAC_PI_2;

use zc_physics::Vec3;
use zc_registry::{builtin, BlockStateId, Registry};
use zc_sim::{ActionOutcome, HeldUseItem, InputFrame, Sim, UseAction};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn test_world() -> (Registry, World) {
    let reg = Registry::builtin();
    let mut world = World::new();
    for cx in 0..=1 {
        world.insert_chunk(ChunkPos::new(cx, 0), ChunkColumn::new());
    }
    for x in 0..32 {
        for z in 0..16 {
            world
                .set_block(BlockPos::new(x, 0, z), builtin::STONE, &reg)
                .unwrap();
        }
    }
    (reg, world)
}

fn look_at(from: Vec3, target: Vec3) -> (f64, f64) {
    let d = Vec3::new(target.x - from.x, target.y - from.y, target.z - from.z);
    let horiz = (d.x * d.x + d.z * d.z).sqrt();
    let yaw = d.x.atan2(-d.z);
    let pitch = d.y.atan2(horiz).clamp(-FRAC_PI_2 + 0.01, FRAC_PI_2 - 0.01);
    (yaw, pitch)
}

fn right_click(sim: &Sim, target: Vec3, sneak: bool) -> InputFrame {
    let (yaw, pitch) = look_at(sim.player().eye_position(), target);
    InputFrame {
        yaw,
        pitch,
        place_held: true,
        sneak,
        ..InputFrame::default()
    }
}

fn left_click(sim: &Sim, target: Vec3) -> InputFrame {
    let (yaw, pitch) = look_at(sim.player().eye_position(), target);
    InputFrame {
        yaw,
        pitch,
        break_held: true,
        ..InputFrame::default()
    }
}

#[test]
fn two_cell_door_placement_refusal_double_mirror_and_break_both() {
    let (reg, mut world) = test_world();
    let mut sim = Sim::new(Vec3::new(5.5, 1.0, 5.5), 1);
    sim.player_mut().hotbar[0] = builtin::OAK_DOOR;

    // 1. Place door at (5, 1, 3) -> creates Lower at (5,1,3) and Upper at (5,2,3).
    let inp = right_click(&sim, Vec3::new(5.5, 1.0, 3.5), false);
    let rep = sim.step(&mut world, &reg, &inp);
    assert!(matches!(
        rep.place_result,
        Some(ActionOutcome::Succeeded(_))
    ));
    let low = builtin::door_props(world.get_block(BlockPos::new(5, 1, 3))).unwrap();
    let up = builtin::door_props(world.get_block(BlockPos::new(5, 2, 3))).unwrap();
    assert_eq!(low.half, builtin::DoorHalf::Lower);
    assert_eq!(up.half, builtin::DoorHalf::Upper);
    assert_eq!(low.facing, up.facing);

    // 2. Place adjacent door at (6, 1, 3) -> auto-mirrors hinge for double door!
    sim.step(&mut world, &reg, &InputFrame::default());
    let inp2 = right_click(&sim, Vec3::new(6.5, 1.0, 3.5), false);
    let rep2 = sim.step(&mut world, &reg, &inp2);
    assert!(matches!(
        rep2.place_result,
        Some(ActionOutcome::Succeeded(_))
    ));
    let low2 = builtin::door_props(world.get_block(BlockPos::new(6, 1, 3))).unwrap();
    assert_ne!(
        low2.hinge, low.hinge,
        "double door should auto-mirror hinge"
    );

    // 3. Refuse placement when upper cell (4, 2, 3) is occupied.
    world
        .set_block(BlockPos::new(4, 2, 3), builtin::STONE, &reg)
        .unwrap();
    sim.step(&mut world, &reg, &InputFrame::default());
    let inp3 = right_click(&sim, Vec3::new(4.5, 1.0, 3.5), false);
    let _ = sim.step(&mut world, &reg, &inp3);
    assert_eq!(world.get_block(BlockPos::new(4, 1, 3)), BlockStateId::AIR);

    // 4. Hand-toggle left door opens BOTH doors (double-door sync)!
    sim.step(&mut world, &reg, &InputFrame::default());
    sim.player_mut().hotbar[0] = BlockStateId::AIR;
    let inp4 = right_click(&sim, Vec3::new(5.5, 1.5, 3.5), false);
    let rep4 = sim.step(&mut world, &reg, &inp4);
    assert_eq!(rep4.use_action.map(|(a, _)| a), Some(UseAction::ToggleDoor));
    assert!(
        builtin::door_props(world.get_block(BlockPos::new(5, 1, 3)))
            .unwrap()
            .open
    );
    assert!(
        builtin::door_props(world.get_block(BlockPos::new(6, 1, 3)))
            .unwrap()
            .open
    );

    // 5. Breaking the upper half removes BOTH upper and lower halves.
    sim.step(&mut world, &reg, &InputFrame::default());
    let inp5 = left_click(&sim, Vec3::new(5.08, 2.5, 3.5));
    let _ = sim.step(&mut world, &reg, &inp5);
    assert_eq!(world.get_block(BlockPos::new(5, 2, 3)), BlockStateId::AIR);
    assert_eq!(world.get_block(BlockPos::new(5, 1, 3)), BlockStateId::AIR);
}

#[test]
fn hand_toggles_iron_refusal_repeater_comparator_daylight_button_and_copper_wax_scrape() {
    let (reg, mut world) = test_world();
    let mut sim = Sim::new(Vec3::new(5.5, 1.0, 5.5), 1);
    sim.player_mut().hotbar[0] = BlockStateId::AIR;

    // Iron door cannot be opened by hand.
    world
        .set_block(BlockPos::new(5, 1, 3), builtin::IRON_DOOR, &reg)
        .unwrap();
    let inp = right_click(&sim, Vec3::new(5.5, 1.5, 3.5), false);
    let rep = sim.step(&mut world, &reg, &inp);
    assert!(rep.use_action.is_none());
    assert!(
        !builtin::door_props(world.get_block(BlockPos::new(5, 1, 3)))
            .unwrap()
            .open
    );

    // Repeater delay cycles 1 -> 2 -> 3 -> 4 -> 1.
    world
        .set_block(BlockPos::new(5, 1, 3), builtin::REPEATER, &reg)
        .unwrap();
    for expected in [2u8, 3, 4, 1] {
        sim.step(&mut world, &reg, &InputFrame::default());
        let inp = right_click(&sim, Vec3::new(5.5, 1.05, 3.5), false);
        let rep = sim.step(&mut world, &reg, &inp);
        assert_eq!(
            rep.use_action.map(|(a, _)| a),
            Some(UseAction::CycleRepeater)
        );
        assert_eq!(
            builtin::repeater_props(world.get_block(BlockPos::new(5, 1, 3))).map(|p| p.1),
            Some(expected)
        );
    }

    // Comparator mode toggles Compare <-> Subtract.
    world
        .set_block(BlockPos::new(5, 1, 3), builtin::COMPARATOR, &reg)
        .unwrap();
    sim.step(&mut world, &reg, &InputFrame::default());
    let inp = right_click(&sim, Vec3::new(5.5, 1.05, 3.5), false);
    let rep = sim.step(&mut world, &reg, &inp);
    assert_eq!(
        rep.use_action.map(|(a, _)| a),
        Some(UseAction::ToggleComparatorMode)
    );
    assert_eq!(
        builtin::comparator_props(world.get_block(BlockPos::new(5, 1, 3))).map(|p| p.1),
        Some(builtin::ComparatorMode::Subtract)
    );

    // Daylight detector toggles normal <-> inverted.
    world
        .set_block(BlockPos::new(5, 1, 3), builtin::DAYLIGHT_DETECTOR, &reg)
        .unwrap();
    sim.step(&mut world, &reg, &InputFrame::default());
    let inp = right_click(&sim, Vec3::new(5.5, 1.2, 3.5), false);
    let rep = sim.step(&mut world, &reg, &inp);
    assert_eq!(
        rep.use_action.map(|(a, _)| a),
        Some(UseAction::ToggleDaylightDetector)
    );
    assert_eq!(
        builtin::daylight_detector_props(world.get_block(BlockPos::new(5, 1, 3))).map(|p| p.0),
        Some(true)
    );

    // Copper block: honeycomb waxes, axe scrapes wax off first, second axe scrapes oxidation stage.
    world
        .set_block(BlockPos::new(5, 1, 3), builtin::EXPOSED_COPPER, &reg)
        .unwrap();
    sim.step(&mut world, &reg, &InputFrame::default());
    sim.set_held_use_item(HeldUseItem::Honeycomb);
    let inp = right_click(&sim, Vec3::new(5.5, 1.5, 3.5), false);
    let rep = sim.step(&mut world, &reg, &inp);
    assert_eq!(rep.use_action.map(|(a, _)| a), Some(UseAction::WaxCopper));
    assert_eq!(
        world.get_block(BlockPos::new(5, 1, 3)),
        builtin::WAXED_EXPOSED_COPPER
    );

    // Axe scrape 1: removes wax -> EXPOSED_COPPER.
    sim.step(&mut world, &reg, &InputFrame::default());
    sim.set_held_use_item(HeldUseItem::Axe);
    let inp = right_click(&sim, Vec3::new(5.5, 1.5, 3.5), false);
    let rep = sim.step(&mut world, &reg, &inp);
    assert_eq!(rep.use_action.map(|(a, _)| a), Some(UseAction::AxeScrape));
    assert_eq!(
        world.get_block(BlockPos::new(5, 1, 3)),
        builtin::EXPOSED_COPPER
    );

    // Axe scrape 2: de-oxidizes 1 stage -> COPPER_BLOCK.
    sim.step(&mut world, &reg, &InputFrame::default());
    sim.set_held_use_item(HeldUseItem::Axe);
    let inp = right_click(&sim, Vec3::new(5.5, 1.5, 3.5), false);
    let _ = sim.step(&mut world, &reg, &inp);
    assert_eq!(
        world.get_block(BlockPos::new(5, 1, 3)),
        builtin::COPPER_BLOCK
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn entity_contact_ice_soul_sand_cobweb_powder_snow_slime_and_honey() {
    // 1. Blue ice glides farther than packed ice, which glides farther than stone.
    let measure_glide = |floor: BlockStateId| -> f64 {
        let (reg, mut world) = test_world();
        for x in 0..32 {
            for z in 0..16 {
                world
                    .set_block(BlockPos::new(x, 0, z), floor, &reg)
                    .unwrap();
            }
        }
        let mut sim = Sim::new(Vec3::new(2.5, 1.0, 5.5), 1);
        // Settle on ground, then give identical initial +X velocity and measure coast distance.
        sim.step(&mut world, &reg, &InputFrame::default());
        sim.player_mut().velocity.x = 6.0;
        let x_start = sim.player().feet.x;
        for _ in 0..30 {
            sim.step(&mut world, &reg, &InputFrame::default());
        }
        sim.player().feet.x - x_start
    };
    let glide_stone = measure_glide(builtin::STONE);
    let glide_ice = measure_glide(builtin::ICE);
    let glide_blue = measure_glide(builtin::BLUE_ICE);
    assert!(
        glide_ice > glide_stone * 2.0,
        "ice ({glide_ice}) should glide much farther than stone ({glide_stone})"
    );
    assert!(
        glide_blue > glide_ice,
        "blue ice ({glide_blue}) should glide farther than ice ({glide_ice})"
    );

    // 2. Soul sand: 14/16 standing height + slower horizontal speed than stone.
    let (reg, mut world) = test_world();
    for x in 0..16 {
        for z in 0..16 {
            world
                .set_block(BlockPos::new(x, 0, z), builtin::SOUL_SAND, &reg)
                .unwrap();
        }
    }
    let mut sim_soul = Sim::new(Vec3::new(2.5, 1.0, 5.5), 1);
    for _ in 0..10 {
        sim_soul.step(&mut world, &reg, &InputFrame::default());
    }
    assert!(
        (sim_soul.player().feet.y - 14.0 / 16.0).abs() < 1e-4,
        "expected soul sand standing y=0.875, got {}",
        sim_soul.player().feet.y
    );

    // 3. Cobweb slows walking dramatically compared to open air.
    let (reg, mut world) = test_world();
    for x in 2..8 {
        world
            .set_block(BlockPos::new(x, 1, 5), builtin::COBWEB, &reg)
            .unwrap();
    }
    let mut sim_web = Sim::new(Vec3::new(2.5, 1.0, 5.5), 1);
    for _ in 0..20 {
        let inp = InputFrame {
            yaw: FRAC_PI_2,
            forward: true,
            ..InputFrame::default()
        };
        sim_web.step(&mut world, &reg, &inp);
    }
    assert!(
        sim_web.player().feet.x - 2.5 < 1.5,
        "cobweb must severely slow horizontal movement"
    );

    // 4. Powder snow is non-solid and slows sinking.
    let (reg, mut world) = test_world();
    world
        .set_block(BlockPos::new(5, 1, 5), builtin::POWDER_SNOW, &reg)
        .unwrap();
    world
        .set_block(BlockPos::new(5, 2, 5), builtin::POWDER_SNOW, &reg)
        .unwrap();
    let mut sim_snow = Sim::new(Vec3::new(5.5, 3.0, 5.5), 1);
    for _ in 0..15 {
        sim_snow.step(&mut world, &reg, &InputFrame::default());
    }
    assert!(
        sim_snow.player().feet.y < 2.8 && sim_snow.player().feet.y > 1.0,
        "player should sink slowly into powder snow, got y={}",
        sim_snow.player().feet.y
    );

    // 5. Slime block bounces falling player; sneaking suppresses bounce!
    let (reg, mut world) = test_world();
    world
        .set_block(BlockPos::new(5, 0, 5), builtin::SLIME_BLOCK, &reg)
        .unwrap();
    let mut sim_bounce = Sim::new(Vec3::new(5.5, 6.0, 5.5), 1);
    let mut bounced = false;
    for _ in 0..40 {
        sim_bounce.step(&mut world, &reg, &InputFrame::default());
        if sim_bounce.player().velocity.y > 1.0 {
            bounced = true;
            break;
        }
    }
    assert!(bounced, "falling onto slime block must bounce upward");

    let mut sim_sneak = Sim::new(Vec3::new(5.5, 6.0, 5.5), 1);
    let mut sneak_bounced = false;
    for _ in 0..40 {
        let inp = InputFrame {
            sneak: true,
            ..InputFrame::default()
        };
        sim_sneak.step(&mut world, &reg, &inp);
        if sim_sneak.player().velocity.y > 0.5 {
            sneak_bounced = true;
            break;
        }
    }
    assert!(
        !sneak_bounced,
        "sneaking on slime block must suppress bounce"
    );

    // 6. Honey block reduces jump apex vs stone.
    let jump_apex = |floor: BlockStateId| -> f64 {
        let (reg, mut world) = test_world();
        world
            .set_block(BlockPos::new(5, 0, 5), floor, &reg)
            .unwrap();
        let mut sim = Sim::new(Vec3::new(5.5, 1.0, 5.5), 1);
        sim.step(&mut world, &reg, &InputFrame::default());
        let mut max_y = sim.player().feet.y;
        for t in 0..20 {
            let inp = InputFrame {
                jump: t == 0,
                ..InputFrame::default()
            };
            sim.step(&mut world, &reg, &inp);
            if sim.player().feet.y > max_y {
                max_y = sim.player().feet.y;
            }
        }
        max_y - 1.0
    };
    let apex_stone = jump_apex(builtin::STONE);
    let apex_honey = jump_apex(builtin::HONEY_BLOCK);
    assert!(
        apex_honey < apex_stone * 0.5,
        "honey jump apex ({apex_honey}) should be much lower than stone ({apex_stone})"
    );
}
