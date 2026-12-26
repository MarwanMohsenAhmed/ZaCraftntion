//! Wave 2 entity-contact tests: cobweb & powder snow fall-damage reset,
//! slime block bounce + zero fall damage, and honey block 80% fall-damage reduction.

use zc_entities::{EntityKind, EntityStore};
use zc_physics::Vec3;
use zc_registry::{builtin, BlockStateId, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn flat_world(reg: &Registry, floor: BlockStateId) -> World {
    let mut world = World::new();
    let mut col = ChunkColumn::new();
    for lx in 0..16 {
        for lz in 0..16 {
            col.set_block(lx, 0, lz, floor, reg).unwrap();
        }
    }
    world.insert_chunk(ChunkPos::new(0, 0), col);
    world
}

fn drop_pig_health_lost(world: &World, reg: &Registry, start_y: f64, ticks: usize) -> f32 {
    let mut store = EntityStore::new(42);
    let id = store
        .spawn(EntityKind::Pig, Vec3::new(5.5, start_y, 5.5))
        .unwrap();
    let max_hp = store.get(id).unwrap().max_health;
    let mut events = Vec::new();
    for _ in 0..ticks {
        store.tick(world, reg, None, &mut events);
    }
    match store.get(id) {
        Some(e) => max_hp - e.health,
        None => max_hp,
    }
}

#[test]
fn cobweb_and_powder_snow_prevent_fall_damage() {
    let reg = Registry::builtin();

    // Baseline 10-block fall onto stone deals fall damage (> 0).
    let stone_world = flat_world(&reg, builtin::STONE);
    let stone_dmg = drop_pig_health_lost(&stone_world, &reg, 11.0, 40);
    assert!(
        stone_dmg >= 6.0,
        "10-block fall onto stone should deal >= 6 damage, got {stone_dmg}"
    );

    // Cobweb at y=1 catches a 10-block fall with zero damage.
    let mut web_world = flat_world(&reg, builtin::STONE);
    web_world
        .set_block(BlockPos::new(5, 1, 5), builtin::COBWEB, &reg)
        .unwrap();
    let web_dmg = drop_pig_health_lost(&web_world, &reg, 11.0, 80);
    assert!(
        web_dmg.abs() < f32::EPSILON,
        "cobweb must prevent fall damage, got {web_dmg}"
    );

    // Powder snow at y=1 catches a 10-block fall with zero damage.
    let mut snow_world = flat_world(&reg, builtin::STONE);
    snow_world
        .set_block(BlockPos::new(5, 1, 5), builtin::POWDER_SNOW, &reg)
        .unwrap();
    let snow_dmg = drop_pig_health_lost(&snow_world, &reg, 11.0, 80);
    assert!(
        snow_dmg.abs() < f32::EPSILON,
        "powder snow must prevent fall damage, got {snow_dmg}"
    );
}

#[test]
fn slime_bounces_without_damage_and_honey_reduces_fall_damage_80_percent() {
    let reg = Registry::builtin();

    // Slime block: bounces upward and deals zero fall damage.
    let slime_world = flat_world(&reg, builtin::SLIME_BLOCK);
    let mut store = EntityStore::new(7);
    let id = store
        .spawn(EntityKind::Pig, Vec3::new(5.5, 11.0, 5.5))
        .unwrap();
    let max_hp = store.get(id).unwrap().max_health;
    let mut events = Vec::new();
    let mut saw_bounce = false;
    for _ in 0..50 {
        store.tick(&slime_world, &reg, None, &mut events);
        if let Some(e) = store.get(id) {
            if e.velocity.y > 1.0 {
                saw_bounce = true;
            }
            assert!(
                (e.health - max_hp).abs() < f32::EPSILON,
                "slime landing must deal 0 fall damage"
            );
        }
    }
    assert!(saw_bounce, "pig falling on slime block must bounce");

    // Honey block: reduces fall damage by 80% (to 20% of stone fall damage).
    let stone_world = flat_world(&reg, builtin::STONE);
    let honey_world = flat_world(&reg, builtin::HONEY_BLOCK);
    let stone_dmg = drop_pig_health_lost(&stone_world, &reg, 11.0, 40);
    let honey_dmg = drop_pig_health_lost(&honey_world, &reg, 11.0, 40);
    assert!(
        honey_dmg > 0.0 && honey_dmg < stone_dmg * 0.35,
        "honey fall damage ({honey_dmg}) should be ~20% of stone ({stone_dmg})"
    );
}
