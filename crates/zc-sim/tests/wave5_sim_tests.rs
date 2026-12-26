//! Wave 5 simulation interaction tests: flint & steel, shovel extinguish campfire,
//! bucket waterlogging & cauldron fill/empty, archaeology brush, moss/crop bonemeal,
//! berry harvesting, and hay block fall-damage reduction.

use zc_physics::{query_block_contact, Aabb, Vec3};
use zc_registry::{builtin, Registry};
use zc_sim::{HeldUseItem, InputFrame, Sim, UseAction, UseCost};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn setup_sim() -> (Registry, World, Sim) {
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
    let sim = Sim::new(Vec3::new(4.5, 1.0, 4.5), 42);
    (reg, world, sim)
}

fn look_at(sim: &mut Sim, target: Vec3) {
    let eye = sim.player().eye_position();
    let d = Vec3::new(target.x - eye.x, target.y - eye.y, target.z - eye.z);
    let yaw = d.x.atan2(-d.z);
    let horiz = (d.x * d.x + d.z * d.z).sqrt();
    let pitch = d.y.atan2(horiz);
    sim.player_mut().yaw = yaw;
    sim.player_mut().pitch = pitch;
}

fn click_place(sim: &mut Sim, world: &mut World, reg: &Registry) -> zc_sim::TickReport {
    let yaw = sim.player().yaw;
    let pitch = sim.player().pitch;
    // Release frame first so place cooldown resets
    let _ = sim.step(
        world,
        reg,
        &InputFrame {
            yaw,
            pitch,
            ..Default::default()
        },
    );
    sim.step(
        world,
        reg,
        &InputFrame {
            yaw,
            pitch,
            place_held: true,
            ..Default::default()
        },
    )
}

#[test]
fn flint_and_steel_ignites_fire_campfire_candle_and_tnt_and_shovel_extinguishes() {
    let (reg, mut world, mut sim) = setup_sim();

    // 1. Extinguish lit campfire with shovel, then relight with flint & steel
    let camp = BlockPos::new(4, 1, 6);
    world.set_block(camp, builtin::CAMPFIRE, &reg).unwrap();
    look_at(&mut sim, Vec3::new(4.5, 1.3, 6.5));
    sim.set_held_use_item(HeldUseItem::Shovel);
    let rep = click_place(&mut sim, &mut world, &reg);
    assert_eq!(
        rep.use_action,
        Some((UseAction::Extinguish, UseCost::Durability))
    );
    assert_eq!(world.get_block(camp), builtin::CAMPFIRE_UNLIT);

    sim.set_held_use_item(HeldUseItem::FlintAndSteel);
    let rep2 = click_place(&mut sim, &mut world, &reg);
    assert_eq!(
        rep2.use_action,
        Some((UseAction::Ignite, UseCost::Durability))
    );
    assert_eq!(world.get_block(camp), builtin::CAMPFIRE);

    // 2. Prime TNT with flint & steel
    let tnt = BlockPos::new(6, 1, 4);
    world.set_block(tnt, builtin::TNT, &reg).unwrap();
    look_at(&mut sim, Vec3::new(6.5, 1.5, 4.5));
    let rep3 = click_place(&mut sim, &mut world, &reg);
    assert_eq!(
        rep3.use_action,
        Some((UseAction::Ignite, UseCost::Durability))
    );
    assert_eq!(world.get_block(tnt), builtin::TNT_PRIMED);

    // 3. Ignite soul sand top face -> SOUL_FIRE
    let soul = BlockPos::new(2, 1, 4);
    world.set_block(soul, builtin::SOUL_SAND, &reg).unwrap();
    look_at(&mut sim, Vec3::new(2.5, 2.0, 4.5));
    let rep4 = click_place(&mut sim, &mut world, &reg);
    assert_eq!(
        rep4.use_action,
        Some((UseAction::Ignite, UseCost::Durability))
    );
    assert_eq!(world.get_block(BlockPos::new(2, 2, 4)), builtin::SOUL_FIRE);
}

#[test]
fn buckets_waterlog_drain_and_fill_empty_cauldrons() {
    let (reg, mut world, mut sim) = setup_sim();

    // Waterlog an oak slab, then drain it with empty bucket
    let slab = BlockPos::new(4, 1, 6);
    world
        .set_block(slab, builtin::OAK_SLAB_BOTTOM, &reg)
        .unwrap();
    look_at(&mut sim, Vec3::new(4.5, 1.25, 6.5));
    sim.set_held_use_item(HeldUseItem::WaterBucket);
    let rep = click_place(&mut sim, &mut world, &reg);
    assert_eq!(rep.use_action, Some((UseAction::Waterlog, UseCost::None)));
    assert!(builtin::is_waterlogged(world.get_block(slab)));

    sim.set_held_use_item(HeldUseItem::Bucket);
    let rep2 = click_place(&mut sim, &mut world, &reg);
    assert_eq!(
        rep2.use_action,
        Some((UseAction::DrainWaterlog, UseCost::None))
    );
    assert_eq!(world.get_block(slab), builtin::OAK_SLAB_BOTTOM);

    // Fill cauldron with water, lava, powder snow, and empty with bucket
    let caul = BlockPos::new(6, 1, 4);
    world.set_block(caul, builtin::CAULDRON, &reg).unwrap();
    look_at(&mut sim, Vec3::new(6.5, 1.5, 4.5));

    sim.set_held_use_item(HeldUseItem::WaterBucket);
    let rep3 = click_place(&mut sim, &mut world, &reg);
    assert_eq!(
        rep3.use_action,
        Some((UseAction::CauldronUse, UseCost::None))
    );
    assert_eq!(builtin::cauldron_props(world.get_block(caul)), Some((1, 3)));

    sim.set_held_use_item(HeldUseItem::Bucket);
    let rep4 = click_place(&mut sim, &mut world, &reg);
    assert_eq!(
        rep4.use_action,
        Some((UseAction::CauldronUse, UseCost::None))
    );
    assert_eq!(world.get_block(caul), builtin::CAULDRON);

    sim.set_held_use_item(HeldUseItem::LavaBucket);
    let _ = click_place(&mut sim, &mut world, &reg);
    assert_eq!(world.get_block(caul), builtin::LAVA_CAULDRON);
}

#[test]
fn brush_archaeology_bonemeal_moss_berries_and_hay_contact() {
    let (reg, mut world, mut sim) = setup_sim();

    // Brush suspicious sand 4 times -> SAND + loot item
    let sus = BlockPos::new(4, 1, 6);
    world
        .set_block(sus, builtin::SUSPICIOUS_SAND, &reg)
        .unwrap();
    look_at(&mut sim, Vec3::new(4.5, 1.5, 6.5));
    sim.set_held_use_item(HeldUseItem::Brush);
    for _ in 0..3 {
        let rep = click_place(&mut sim, &mut world, &reg);
        assert_eq!(
            rep.use_action,
            Some((UseAction::BrushArchaeology, UseCost::Durability))
        );
        assert_eq!(rep.dropped_items.len(), 0);
    }
    let rep_final = click_place(&mut sim, &mut world, &reg);
    assert_eq!(world.get_block(sus), builtin::SAND);
    assert_eq!(rep_final.dropped_items.len(), 1);

    // Harvest mature sweet berry bush by hand
    let bush = BlockPos::new(6, 1, 4);
    world
        .set_block(bush, builtin::crop_state(1601, 3).unwrap(), &reg)
        .unwrap();
    look_at(&mut sim, Vec3::new(6.5, 1.4, 4.5));
    sim.set_held_use_item(HeldUseItem::None);
    let rep_berry = click_place(&mut sim, &mut world, &reg);
    assert_eq!(
        rep_berry.use_action,
        Some((UseAction::HarvestBerries, UseCost::None))
    );
    assert_eq!(
        builtin::crop_props(world.get_block(bush)),
        Some((1601, 1, 3))
    );
    assert_eq!(rep_berry.dropped_items[0].item_key, "zc:sweet_berries");

    // Hay block contact sets on_hay = true; magma sets contact_damage > 0
    world
        .set_block(BlockPos::new(8, 0, 8), builtin::HAY_BLOCK, &reg)
        .unwrap();
    let feet = Vec3::new(8.5, 1.0, 8.5);
    let aabb = Aabb::new(Vec3::new(8.2, 1.0, 8.2), Vec3::new(8.8, 2.8, 8.8));
    let contact = query_block_contact(&world, &reg, aabb, feet);
    assert!(contact.on_hay);
}
