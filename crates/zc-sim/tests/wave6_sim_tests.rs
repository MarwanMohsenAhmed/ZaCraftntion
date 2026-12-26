//! Wave 6 simulation interaction tests: Nether portal lighting with flint &
//! steel, End portal Eye of Ender insertion & activation, dragon egg bare-hand
//! teleport, ominous trial key vault unlock, and heavy core / dried ghast
//! waterlogging.

use zc_physics::Vec3;
use zc_registry::{builtin, Registry};
use zc_sim::{HeldUseItem, InputFrame, Sim, UseAction};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn flat_sim_world() -> (World, Registry) {
    let reg = Registry::builtin();
    let mut world = World::new();
    for cx in -1..=1 {
        for cz in -1..=1 {
            world.insert_chunk(ChunkPos::new(cx, cz), ChunkColumn::new());
        }
    }
    for x in -12..=20 {
        for z in -12..=20 {
            world
                .set_block(BlockPos::new(x, 0, z), builtin::STONE, &reg)
                .unwrap();
        }
    }
    (world, reg)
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
fn flint_and_steel_lights_nether_portal_via_sim() {
    let (mut world, reg) = flat_sim_world();
    // 2x3 X-axis obsidian frame at z = 5, inner air x in 4..=5, y in 2..=4
    for x in 4..=5 {
        world
            .set_block(BlockPos::new(x, 1, 5), builtin::OBSIDIAN, &reg)
            .unwrap();
        world
            .set_block(BlockPos::new(x, 5, 5), builtin::OBSIDIAN, &reg)
            .unwrap();
    }
    for y in 2..=4 {
        world
            .set_block(BlockPos::new(3, y, 5), builtin::OBSIDIAN, &reg)
            .unwrap();
        world
            .set_block(BlockPos::new(6, y, 5), builtin::OBSIDIAN, &reg)
            .unwrap();
    }

    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 2.5), 7);
    sim.set_held_use_item(HeldUseItem::FlintAndSteel);
    // Aim at top face of bottom obsidian block (4, 1, 5)
    look_at(&mut sim, Vec3::new(4.5, 1.98, 5.5));
    let rep = click_place(&mut sim, &mut world, &reg);
    assert_eq!(rep.use_action.map(|(a, _)| a), Some(UseAction::LightPortal));
    assert_eq!(
        world.get_block(BlockPos::new(4, 2, 5)),
        builtin::NETHER_PORTAL
    );
    assert_eq!(
        world.get_block(BlockPos::new(5, 4, 5)),
        builtin::NETHER_PORTAL
    );
}

#[test]
fn eye_of_ender_completes_end_portal_and_dragon_egg_teleports_and_vault_unlocks() {
    let (mut world, reg) = flat_sim_world();

    // 1. End portal frame with 11 eyes already inserted, 12th empty at (4, 1, 5)
    let cx = 5;
    let cy = 1;
    let cz = 7;
    let ring = [
        (cx - 1, cz - 2),
        (cx, cz - 2),
        (cx + 1, cz - 2),
        (cx - 1, cz + 2),
        (cx, cz + 2),
        (cx + 1, cz + 2),
        (cx - 2, cz - 1),
        (cx - 2, cz),
        (cx - 2, cz + 1),
        (cx + 2, cz - 1),
        (cx + 2, cz),
        (cx + 2, cz + 1),
    ];
    for &(fx, fz) in &ring {
        world
            .set_block(
                BlockPos::new(fx, cy, fz),
                builtin::END_PORTAL_FRAME_EYE,
                &reg,
            )
            .unwrap();
    }
    let twelfth = BlockPos::new(cx - 1, cy, cz - 2); // (4, 1, 5)
    world
        .set_block(twelfth, builtin::END_PORTAL_FRAME, &reg)
        .unwrap();

    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 2.5), 11);
    sim.set_held_use_item(HeldUseItem::EyeOfEnder);
    look_at(&mut sim, Vec3::new(4.5, 1.4, 5.5));
    let rep_eye = click_place(&mut sim, &mut world, &reg);
    assert_eq!(
        rep_eye.use_action.map(|(a, _)| a),
        Some(UseAction::InsertEndEye)
    );
    assert_eq!(world.get_block(twelfth), builtin::END_PORTAL_FRAME_EYE);
    assert_eq!(
        world.get_block(BlockPos::new(cx, cy, cz)),
        builtin::END_PORTAL
    );

    // 2. Bare-hand DRAGON_EGG teleport
    let egg_pos = BlockPos::new(4, 1, 4);
    world.set_block(egg_pos, builtin::DRAGON_EGG, &reg).unwrap();
    sim.set_held_use_item(HeldUseItem::None);
    look_at(&mut sim, Vec3::new(4.5, 1.5, 4.5));
    let rep_egg = click_place(&mut sim, &mut world, &reg);
    assert_eq!(
        rep_egg.use_action.map(|(a, _)| a),
        Some(UseAction::TeleportDragonEgg)
    );
    assert_eq!(world.get_block(egg_pos), builtin::AIR);

    // 3. OminousTrialKey unlocks VAULT and drops zc:heavy_core
    let vault_pos = BlockPos::new(2, 1, 4);
    world
        .set_block(vault_pos, builtin::VAULT_OMINOUS_ACTIVE, &reg)
        .unwrap();
    sim.set_held_use_item(HeldUseItem::OminousTrialKey);
    look_at(&mut sim, Vec3::new(2.5, 1.5, 4.5));
    let rep_vault = click_place(&mut sim, &mut world, &reg);
    assert_eq!(
        rep_vault.use_action.map(|(a, _)| a),
        Some(UseAction::UnlockVault)
    );
    assert!(rep_vault
        .dropped_items
        .iter()
        .any(|item| item.item_key == "zc:heavy_core"));
}

#[test]
fn water_bucket_waterlogs_heavy_core_and_dried_ghast() {
    let (mut world, reg) = flat_sim_world();
    let hc_pos = BlockPos::new(4, 1, 5);
    let dg_pos = BlockPos::new(6, 1, 5);
    world.set_block(hc_pos, builtin::HEAVY_CORE, &reg).unwrap();
    world.set_block(dg_pos, builtin::DRIED_GHAST, &reg).unwrap();

    let mut sim = Sim::new(Vec3::new(5.0, 1.0, 2.5), 19);
    sim.set_held_use_item(HeldUseItem::WaterBucket);
    look_at(&mut sim, Vec3::new(4.5, 1.25, 5.5));
    let rep1 = click_place(&mut sim, &mut world, &reg);
    assert_eq!(rep1.use_action.map(|(a, _)| a), Some(UseAction::Waterlog));
    assert_eq!(world.get_block(hc_pos), builtin::HEAVY_CORE_WATERLOGGED);

    look_at(&mut sim, Vec3::new(6.5, 1.3, 5.5));
    let rep2 = click_place(&mut sim, &mut world, &reg);
    assert_eq!(rep2.use_action.map(|(a, _)| a), Some(UseAction::Waterlog));
    assert_eq!(world.get_block(dg_pos), builtin::DRIED_GHAST_WL_0);
}
