//! Wave 1 simulation tests (slabs, use-on-block, sneak-bypass).

use std::f64::consts::FRAC_PI_2;

use zc_physics::Vec3;
use zc_registry::{builtin, BlockStateId, Registry};
use zc_sim::{ActionOutcome, ActionRefusal, HeldUseItem, InputFrame, Sim, UseAction, UseCost};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn test_world() -> (Registry, World) {
    let reg = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    for x in 0..16 {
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

fn right_click_input(sim: &Sim, target: Vec3, sneak: bool) -> InputFrame {
    let (yaw, pitch) = look_at(sim.player().eye_position(), target);
    InputFrame {
        yaw,
        pitch,
        place_held: true,
        sneak,
        ..InputFrame::default()
    }
}

#[test]
fn slab_clicked_half_placement_and_double_merge_both_cases() {
    let (reg, mut world) = test_world();
    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 4.5), 1);
    sim.player_mut().hotbar[0] = builtin::OAK_SLAB_BOTTOM;

    // 1. Clicking Up face of floor -> places Bottom slab at (4, 1, 2).
    let inp1 = right_click_input(&sim, Vec3::new(4.5, 1.0, 2.5), false);
    let rep1 = sim.step(&mut world, &reg, &inp1);
    assert!(matches!(
        rep1.place_result,
        Some(ActionOutcome::Succeeded(_))
    ));
    assert_eq!(
        world.get_block(BlockPos::new(4, 1, 2)),
        builtin::OAK_SLAB_BOTTOM
    );

    // Release right-click.
    sim.step(&mut world, &reg, &InputFrame::default());

    // 2. Case 1 merge: clicking Up (inner) face of Bottom slab merges to OAK_SLAB_DOUBLE.
    let inp2 = right_click_input(&sim, Vec3::new(4.5, 0.5 + 1.0, 2.5), false);
    let rep2 = sim.step(&mut world, &reg, &inp2);
    assert!(matches!(
        rep2.place_result,
        Some(ActionOutcome::Succeeded(_))
    ));
    assert_eq!(
        world.get_block(BlockPos::new(4, 1, 2)),
        builtin::OAK_SLAB_DOUBLE
    );

    // 3. Clicking upper half (local_y > 0.5) of a side wall places Top slab.
    world
        .set_block(BlockPos::new(4, 2, 1), builtin::STONE, &reg)
        .unwrap();
    sim.step(&mut world, &reg, &InputFrame::default());
    let inp3 = right_click_input(&sim, Vec3::new(4.5, 2.75, 2.0), false);
    let _ = sim.step(&mut world, &reg, &inp3);
    assert_eq!(
        world.get_block(BlockPos::new(4, 2, 2)),
        builtin::OAK_SLAB_TOP
    );

    // 4. Case 2 merge: placing against adjacent stone into cell already holding OAK_SLAB_TOP merges.
    sim.step(&mut world, &reg, &InputFrame::default());
    let inp4 = right_click_input(&sim, Vec3::new(4.5, 2.25, 2.0), true); // sneak does NOT prevent merge
    let _ = sim.step(&mut world, &reg, &inp4);
    assert_eq!(
        world.get_block(BlockPos::new(4, 2, 2)),
        builtin::OAK_SLAB_DOUBLE
    );

    // 5. Cross-family slab does NOT merge (spruce slab on oak bottom slab).
    world
        .set_block(BlockPos::new(6, 1, 4), builtin::OAK_SLAB_BOTTOM, &reg)
        .unwrap();
    sim.player_mut().hotbar[0] = builtin::SPRUCE_SLAB_BOTTOM;
    sim.step(&mut world, &reg, &InputFrame::default());
    let inp5 = right_click_input(&sim, Vec3::new(6.5, 1.5, 4.5), false);
    let _ = sim.step(&mut world, &reg, &inp5);
    assert_eq!(
        world.get_block(BlockPos::new(6, 1, 4)),
        builtin::OAK_SLAB_BOTTOM
    );
    assert_eq!(
        world.get_block(BlockPos::new(6, 2, 4)),
        builtin::SPRUCE_SLAB_BOTTOM
    );
}

#[test]
fn slab_merge_refuses_player_overlap() {
    let (reg, mut world) = test_world();
    world
        .set_block(BlockPos::new(4, 1, 4), builtin::OAK_SLAB_BOTTOM, &reg)
        .unwrap();
    // Stand directly on top of the bottom slab (feet at y = 1.5 -> overlaps full cube at y = 1..2).
    let mut sim = Sim::new(Vec3::new(4.5, 1.5, 4.5), 1);
    sim.player_mut().hotbar[0] = builtin::OAK_SLAB_BOTTOM;
    let inp = right_click_input(&sim, Vec3::new(4.5, 1.5, 4.5), false);
    let rep = sim.step(&mut world, &reg, &inp);
    assert_eq!(
        rep.place_result,
        Some(ActionOutcome::Refused(ActionRefusal::OverlapsPlayer))
    );
    assert_eq!(
        world.get_block(BlockPos::new(4, 1, 4)),
        builtin::OAK_SLAB_BOTTOM
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn use_on_block_axe_hoe_shovel_shears_bonemeal_and_sneak_bypass() {
    let (reg, mut world) = test_world();
    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 4.5), 42);

    // 1. Axe strips oak log (preserving axis) — works directly in Sim (Creative & Survival).
    let log_pos = BlockPos::new(4, 1, 2);
    world.set_block(log_pos, builtin::OAK_LOG, &reg).unwrap();
    sim.player_mut().hotbar[0] = builtin::AIR;
    sim.set_held_use_item(HeldUseItem::Axe);
    let rep_axe = sim.step(
        &mut world,
        &reg,
        &right_click_input(&sim, Vec3::new(4.5, 1.5, 3.0), false),
    );
    assert_eq!(
        rep_axe.use_action,
        Some((UseAction::AxeStrip, UseCost::Durability))
    );
    assert_eq!(world.get_block(log_pos), builtin::STRIPPED_OAK_LOG);

    // 2. Hoe tills dirt -> farmland, coarse_dirt -> dirt, refuses podzol.
    sim.step(&mut world, &reg, &InputFrame::default());
    let dirt_pos = BlockPos::new(5, 1, 2);
    world.set_block(dirt_pos, builtin::DIRT, &reg).unwrap();
    sim.set_held_use_item(HeldUseItem::Hoe);
    let rep_hoe = sim.step(
        &mut world,
        &reg,
        &right_click_input(&sim, Vec3::new(5.5, 1.9, 2.5), false),
    );
    assert_eq!(
        rep_hoe.use_action,
        Some((UseAction::HoeTill, UseCost::Durability))
    );
    assert_eq!(world.get_block(dirt_pos), BlockStateId::new(650));

    sim.step(&mut world, &reg, &InputFrame::default());
    world
        .set_block(dirt_pos, builtin::COARSE_DIRT, &reg)
        .unwrap();
    let _ = sim.step(
        &mut world,
        &reg,
        &right_click_input(&sim, Vec3::new(5.5, 1.9, 2.5), false),
    );
    assert_eq!(world.get_block(dirt_pos), builtin::DIRT);

    sim.step(&mut world, &reg, &InputFrame::default());
    world.set_block(dirt_pos, builtin::PODZOL, &reg).unwrap();
    let rep_podzol = sim.step(
        &mut world,
        &reg,
        &right_click_input(&sim, Vec3::new(5.5, 1.9, 2.5), false),
    );
    assert_eq!(rep_podzol.use_action, None);
    assert_eq!(world.get_block(dirt_pos), builtin::PODZOL);

    // 3. Shovel flattens podzol -> dirt_path, refuses farmland.
    sim.step(&mut world, &reg, &InputFrame::default());
    sim.set_held_use_item(HeldUseItem::Shovel);
    let rep_shov = sim.step(
        &mut world,
        &reg,
        &right_click_input(&sim, Vec3::new(5.5, 1.9, 2.5), false),
    );
    assert_eq!(
        rep_shov.use_action,
        Some((UseAction::ShovelFlatten, UseCost::Durability))
    );
    assert_eq!(world.get_block(dirt_pos), builtin::DIRT_PATH);

    // 4. Shears carves pumpkin -> carved_pumpkin.
    sim.step(&mut world, &reg, &InputFrame::default());
    let pump_pos = BlockPos::new(3, 1, 2);
    world.set_block(pump_pos, builtin::PUMPKIN, &reg).unwrap();
    sim.set_held_use_item(HeldUseItem::Shears);
    let rep_sh = sim.step(
        &mut world,
        &reg,
        &right_click_input(&sim, Vec3::new(3.5, 1.5, 3.0), false),
    );
    assert_eq!(
        rep_sh.use_action,
        Some((UseAction::ShearsCarve, UseCost::Durability))
    );
    assert_eq!(world.get_block(pump_pos), builtin::CARVED_PUMPKIN);

    // 5. Bone meal advances wheat age 0 -> 2..=5.
    sim.step(&mut world, &reg, &InputFrame::default());
    let farm_pos = BlockPos::new(6, 1, 4);
    let wheat_pos = BlockPos::new(6, 2, 4);
    world
        .set_block(farm_pos, BlockStateId::new(650), &reg)
        .unwrap();
    world
        .set_block(wheat_pos, BlockStateId::new(658), &reg)
        .unwrap(); // age 0
    sim.set_held_use_item(HeldUseItem::BoneMeal);
    let rep_bm = sim.step(
        &mut world,
        &reg,
        &right_click_input(&sim, Vec3::new(6.5, 2.5, 4.5), false),
    );
    assert_eq!(
        rep_bm.use_action,
        Some((UseAction::BoneMeal, UseCost::ConsumeOne))
    );
    let new_age = builtin::wheat_age(world.get_block(wheat_pos)).expect("still wheat");
    assert!((2..=5).contains(&new_age));

    // 6. Sneak-bypass on lever: holding sneak + stone places stone instead of toggling lever.
    sim.step(&mut world, &reg, &InputFrame::default());
    let lever_pos = BlockPos::new(2, 1, 4);
    world
        .set_block(lever_pos, builtin::LEVER_OFF, &reg)
        .unwrap();
    sim.set_held_use_item(HeldUseItem::None);
    sim.player_mut().hotbar[0] = builtin::STONE;
    let rep_sn = sim.step(
        &mut world,
        &reg,
        &right_click_input(&sim, Vec3::new(2.5, 1.25, 4.5), true),
    );
    assert_eq!(rep_sn.use_action, None);
    assert_eq!(world.get_block(lever_pos), builtin::LEVER_OFF);
    assert_eq!(world.get_block(BlockPos::new(3, 1, 4)), builtin::STONE);
}

#[test]
fn bone_meal_grows_sapling_and_sprouts_grass() {
    let (reg, mut world) = test_world();
    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 4.5), 7);
    sim.player_mut().hotbar[0] = builtin::AIR;
    sim.set_held_use_item(HeldUseItem::BoneMeal);

    // 1. Grass block with air above sprouts short grass / flowers.
    let gpos = BlockPos::new(4, 0, 2);
    world.set_block(gpos, builtin::GRASS_BLOCK, &reg).unwrap();
    let rep = sim.step(
        &mut world,
        &reg,
        &right_click_input(&sim, Vec3::new(4.5, 1.0, 2.5), false),
    );
    assert_eq!(
        rep.use_action,
        Some((UseAction::BoneMeal, UseCost::ConsumeOne))
    );
    assert_ne!(rep.edits.len(), 0, "grass bone meal should place plants");

    // 2. Oak sapling on dirt eventually grows into oak logs within repeated bone meal uses.
    let soil = BlockPos::new(6, 0, 4);
    let sap = BlockPos::new(6, 1, 4);
    world.set_block(soil, builtin::DIRT, &reg).unwrap();
    world.set_block(sap, BlockStateId::new(186), &reg).unwrap(); // oak_sapling stage 0
    let mut grew_tree = false;
    for _ in 0..20 {
        sim.step(&mut world, &reg, &InputFrame::default());
        let r = sim.step(
            &mut world,
            &reg,
            &right_click_input(&sim, Vec3::new(6.5, 1.5, 4.5), false),
        );
        if r.use_action.is_some() && world.get_block(sap) == builtin::OAK_LOG {
            grew_tree = true;
            break;
        }
    }
    assert!(
        grew_tree,
        "repeated bone meal should grow oak sapling into oak log"
    );
}
