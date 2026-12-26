//! Wave 4 simulation placement orientation and in-place stacking tests.

use zc_physics::Vec3;
use zc_registry::builtin::{self, HorizontalFacing};
use zc_registry::{BlockStateId, Registry};
use zc_sim::{InputFrame, Sim};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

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

fn tap_place(sim: &mut Sim, world: &mut World, registry: &Registry, pitch: f64) {
    let _ = sim.step(
        world,
        registry,
        &InputFrame {
            place_held: true,
            pitch,
            ..Default::default()
        },
    );
    let _ = sim.step(
        world,
        registry,
        &InputFrame {
            pitch,
            ..Default::default()
        },
    );
}

#[test]
fn stairs_lantern_chain_and_rod_placement_orientation() {
    let (registry, mut world) = flat_world();
    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 5.5), 42);

    // 1. Place oak stairs on floor (4, 0, 3) -> lands at (4, 1, 3) facing North, bottom half.
    sim.player_mut().hotbar[0] = builtin::OAK_STAIRS;
    tap_place(&mut sim, &mut world, &registry, -0.65);
    let placed_stair = world.get_block(BlockPos::new(4, 1, 3));
    assert_eq!(
        builtin::stairs_props(placed_stair),
        Some((builtin::OAK_STAIRS.get(), HorizontalFacing::North, false))
    );

    // 2. Place ceiling stone at (4, 4, 3) and click its underside with SOUL_LANTERN -> hanging=true at (4, 3, 3).
    world
        .set_block(BlockPos::new(4, 4, 3), builtin::STONE, &registry)
        .unwrap();
    sim.player_mut().hotbar[0] = builtin::SOUL_LANTERN;
    tap_place(&mut sim, &mut world, &registry, 0.52);
    let placed_lantern = world.get_block(BlockPos::new(4, 3, 3));
    assert_eq!(
        builtin::lantern_props(placed_lantern),
        Some((builtin::SOUL_LANTERN.get(), true))
    );

    // 3. Place IRON_CHAIN against South face of (4, 2, 2) -> Z-axis chain at (4, 2, 3).
    world
        .set_block(BlockPos::new(4, 2, 2), builtin::STONE, &registry)
        .unwrap();
    sim.player_mut().hotbar[0] = builtin::IRON_CHAIN;
    tap_place(&mut sim, &mut world, &registry, 0.0);
    let placed_chain = world.get_block(BlockPos::new(4, 2, 3));
    assert_eq!(
        builtin::chain_props(placed_chain),
        Some((builtin::IRON_CHAIN.get(), 2))
    );
}

#[test]
fn cake_bites_candle_stacking_cover_stacking_and_snow_layers() {
    let (registry, mut world) = flat_world();
    let target = BlockPos::new(4, 2, 3);
    let mut sim = Sim::new(Vec3::new(4.85, 1.0, 5.5), 7);

    // 1. Cake: 7 bites (0 -> 1..=6 -> AIR).
    world.set_block(target, builtin::CAKE, &registry).unwrap();
    for expected_bite in 1..=6u8 {
        tap_place(&mut sim, &mut world, &registry, -0.2);
        assert_eq!(
            builtin::cake_bites(world.get_block(target)),
            Some(expected_bite)
        );
    }
    tap_place(&mut sim, &mut world, &registry, -0.2);
    assert_eq!(world.get_block(target), BlockStateId::AIR);

    // 2. Candle stacking: 1 -> 2 -> 3 -> 4 (count=1 is centered; count>=2 splits around center).
    world.set_block(target, builtin::CANDLE, &registry).unwrap();
    let mut sim = Sim::new(Vec3::new(4.5, 1.0, 5.5), 8);
    sim.player_mut().hotbar[0] = builtin::CANDLE;
    tap_place(&mut sim, &mut world, &registry, -0.2);
    assert_eq!(
        builtin::candle_props(world.get_block(target)),
        Some((builtin::CANDLE.get(), 2, false))
    );
    let mut sim = Sim::new(Vec3::new(4.375, 1.0, 5.5), 9);
    sim.player_mut().hotbar[0] = builtin::CANDLE;
    for expected_count in 3..=4u8 {
        tap_place(&mut sim, &mut world, &registry, -0.2);
        assert_eq!(
            builtin::candle_props(world.get_block(target)),
            Some((builtin::CANDLE.get(), expected_count, false))
        );
    }

    // 3. Pink petals stacking: 1 -> 2 -> 3 -> 4.
    world
        .set_block(target, builtin::PINK_PETALS, &registry)
        .unwrap();
    sim.player_mut().hotbar[0] = builtin::PINK_PETALS;
    for expected_count in 2..=4u8 {
        tap_place(&mut sim, &mut world, &registry, -0.28);
        assert_eq!(
            builtin::segmented_cover_props(world.get_block(target)),
            Some((builtin::PINK_PETALS.get(), expected_count))
        );
    }

    // 4. Snow layers stacking: 1 -> 2 -> 3 -> 4.
    world.set_block(target, builtin::SNOW, &registry).unwrap();
    sim.player_mut().hotbar[0] = builtin::SNOW;
    for expected_layers in 2..=4u8 {
        tap_place(&mut sim, &mut world, &registry, -0.26);
        assert_eq!(
            builtin::snow_layers(world.get_block(target)),
            Some(expected_layers)
        );
    }
}
