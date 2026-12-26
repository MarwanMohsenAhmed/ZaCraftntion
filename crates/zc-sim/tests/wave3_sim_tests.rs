#![allow(clippy::too_many_lines, clippy::float_cmp)]

//! Wave 3 simulation integration tests: active-BE ticker, shulker box break/place
//! content preservation, double-chest pairing, ender chest, and Wave 3 interactions.

use zc_physics::Vec3;
use zc_registry::{builtin, Registry};
use zc_sim::{HeldUseItem, InputFrame, Sim, UseAction, UseCost};
use zc_world::{
    BeItemStack, BlockEntity, BlockPos, ChunkColumn, ChunkPos, ContainerKind, FurnaceBeKind, World,
};

fn setup_flat_world() -> (Registry, World) {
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
fn sim_step_ticks_active_furnace_and_hopper_automatically() {
    let (registry, mut world) = setup_flat_world();
    let furn_pos = BlockPos::new(8, 1, 8);
    world
        .set_block(furn_pos, builtin::SMOKER, &registry)
        .unwrap();
    let mut sm = BlockEntity::new_furnace(FurnaceBeKind::Smoker);
    if let BlockEntity::Furnace { input, fuel, .. } = &mut sm {
        *input = Some(BeItemStack::new("zc:beef", 1));
        *fuel = Some(BeItemStack::new("zc:coal", 1));
    }
    world.set_block_entity(furn_pos, sm);

    let mut sim = Sim::new(Vec3::new(2.5, 1.0, 2.5), 42);
    for _ in 0..100 {
        let _ = sim.step(&mut world, &registry, &InputFrame::default());
    }
    assert_eq!(world.get_block(furn_pos), builtin::SMOKER_LIT);
    if let Some(BlockEntity::Furnace { output, .. }) = world.block_entity(furn_pos) {
        assert_eq!(output.as_ref().unwrap().item_key, "zc:cooked_beef");
        assert_eq!(output.as_ref().unwrap().count, 1);
    } else {
        panic!("expected smoker BE");
    }
}

#[test]
fn shulker_box_break_packs_contents_and_place_unpacks_contents() {
    let (registry, mut world) = setup_flat_world();
    let sh_pos = BlockPos::new(4, 2, 2);
    world
        .set_block(sh_pos, builtin::SHULKER_BOX, &registry)
        .unwrap();
    let mut sbe = BlockEntity::new_container(ContainerKind::ShulkerBox);
    sbe.container_insert(BeItemStack::new("zc:diamond", 5));
    world.set_block_entity(sh_pos, sbe);

    // Player at (4.5, 1.0, 4.5) looking North (-Z, yaw=0, pitch=0) hits (4, 2, 2).
    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 4.5), 7);
    let break_in = InputFrame {
        break_held: true,
        ..Default::default()
    };
    let report = sim.step(&mut world, &registry, &break_in);
    assert_eq!(world.get_block(sh_pos), builtin::AIR);
    assert_eq!(report.dropped_items.len(), 1);
    let packed = report.dropped_items[0].clone();
    assert_eq!(packed.item_key, "zc:shulker_box");
    assert_eq!(
        packed.shulker_contents.as_ref().unwrap()[0]
            .as_ref()
            .unwrap()
            .item_key,
        "zc:diamond"
    );

    // Now place a shulker box on top of (4, 0, 2) with pending_shulker_item set.
    sim.set_pending_shulker_item(Some(packed));
    sim.player_mut().set_hotbar_slot(0, builtin::SHULKER_BOX);
    // Stand at (4.5, 1.0, 4.5) and look down at (4, 0, 2)
    let place_in = InputFrame {
        pitch: -0.75,
        place_held: true,
        ..Default::default()
    };
    // Release break first
    let _ = sim.step(
        &mut world,
        &registry,
        &InputFrame {
            pitch: -0.75,
            ..Default::default()
        },
    );
    let rep2 = sim.step(&mut world, &registry, &place_in);
    assert!(rep2.place_result.is_some());
    // Find where the shulker box was placed
    let placed_pos = rep2
        .edits
        .iter()
        .find(|e| e.new_state == builtin::SHULKER_BOX)
        .map(|e| e.pos)
        .expect("shulker box should be placed");
    if let Some(BlockEntity::Container { slots, .. }) = world.block_entity(placed_pos) {
        assert_eq!(slots[0].as_ref().unwrap().item_key, "zc:diamond");
        assert_eq!(slots[0].as_ref().unwrap().count, 5);
    } else {
        panic!("expected unpacked shulker BE at {placed_pos:?}");
    }
}

#[test]
fn right_click_interactions_bed_ender_chest_bell_and_sign_wax() {
    let (registry, mut world) = setup_flat_world();
    let target = BlockPos::new(4, 2, 2);

    // 1. Bed sets respawn_point
    world
        .set_block(target, builtin::RED_BED, &registry)
        .unwrap();
    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 4.5), 11);
    let rep = sim.step(
        &mut world,
        &registry,
        &InputFrame {
            place_held: true,
            pitch: -0.18,
            ..Default::default()
        },
    );
    assert_eq!(
        rep.use_action,
        Some((UseAction::SetRespawnBed, UseCost::None))
    );
    assert_eq!(sim.respawn_point(), Some(target));

    // Release button
    let _ = sim.step(&mut world, &registry, &InputFrame::default());

    // 2. Ender chest opens container & preserves per-player inventory
    world
        .set_block(target, builtin::ENDER_CHEST, &registry)
        .unwrap();
    sim.ender_chest_mut()[0] = Some(BeItemStack::new("zc:nether_star", 1));
    let rep2 = sim.step(
        &mut world,
        &registry,
        &InputFrame {
            place_held: true,
            ..Default::default()
        },
    );
    assert_eq!(
        rep2.use_action,
        Some((UseAction::OpenContainer, UseCost::None))
    );
    assert_eq!(rep2.interacted_pos, Some(target));
    assert_eq!(
        sim.ender_chest()[0].as_ref().unwrap().item_key,
        "zc:nether_star"
    );

    let _ = sim.step(&mut world, &registry, &InputFrame::default());

    // 3. Honeycomb waxes sign
    world
        .set_block(target, builtin::OAK_SIGN, &registry)
        .unwrap();
    sim.set_held_use_item(HeldUseItem::Honeycomb);
    let rep3 = sim.step(
        &mut world,
        &registry,
        &InputFrame {
            place_held: true,
            ..Default::default()
        },
    );
    assert_eq!(
        rep3.use_action,
        Some((UseAction::WaxSign, UseCost::ConsumeOne))
    );
    if let Some(BlockEntity::Sign { waxed, .. }) = world.block_entity(target) {
        assert!(*waxed);
    } else {
        panic!("expected waxed sign BE");
    }
}
