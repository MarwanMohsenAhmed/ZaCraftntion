//! Hands-on probe for `zc-entities`: zombie chase + attack events, pig
//! flee after damage, fall damage, natural spawning, and the lantern
//! spawn-surface guard.
//!
//! Run: `cargo run -p zc-entities --example entities_probe`

#![forbid(unsafe_code)]

use zc_entities::{DamageSource, EntityEvent, EntityKind, EntityStore};
use zc_physics::Vec3;
use zc_registry::{builtin, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn flat_world(reg: &Registry) -> World {
    let mut world = World::new();
    for cx in -1..=1 {
        for cz in -1..=1 {
            world.insert_chunk(ChunkPos::new(cx, cz), ChunkColumn::new());
        }
    }
    for x in -16..32 {
        for z in -16..32 {
            let _ = world.set_block(BlockPos::new(x, 0, z), builtin::GRASS_BLOCK, reg);
        }
    }
    world
}

#[allow(clippy::too_many_lines)] // one linear demo script
fn main() {
    let reg = Registry::builtin();
    let world = flat_world(&reg);
    let mut events: Vec<EntityEvent> = Vec::new();
    println!("== zc-entities probe ==");

    // Zombie chases a stationary player 10 blocks away, then attacks.
    let mut store = EntityStore::new(42);
    let zombie = store
        .spawn(EntityKind::Zombie, Vec3::new(4.5, 1.0, 14.5))
        .expect("spawn zombie");
    let player = Vec3::new(4.5, 1.0, 4.5);
    let start = store.get(zombie).expect("zombie").feet;
    let mut attacks = 0;
    for _ in 0..200 {
        store.tick(&world, &reg, Some(player), &mut events);
        attacks += events
            .iter()
            .filter(|e| matches!(e, EntityEvent::AttackPlayer { .. }))
            .count();
    }
    let end = store.get(zombie).expect("zombie").feet;
    println!(
        "zombie chase 10s: z {:.1} -> {:.1} (player z=4.5), attack events={attacks}",
        start.z, end.z
    );

    // Pig flees after taking damage.
    let mut store = EntityStore::new(7);
    let pig = store
        .spawn(EntityKind::Pig, Vec3::new(8.5, 1.0, 8.5))
        .expect("spawn pig");
    for _ in 0..5 {
        store.tick(&world, &reg, None, &mut events);
    }
    let before = store.get(pig).expect("pig").feet;
    let outcome = store
        .damage(
            pig,
            2.0,
            DamageSource::Attack {
                origin: Vec3::new(8.5, 1.0, 10.5),
            },
        )
        .expect("damage pig");
    for _ in 0..40 {
        store.tick(&world, &reg, None, &mut events);
    }
    let after = store.get(pig).expect("pig").feet;
    let fled = ((after.x - before.x).powi(2) + (after.z - before.z).powi(2)).sqrt();
    println!(
        "pig hit for 2 (health left {}): fled {fled:.1} blocks in 2s",
        outcome.remaining_health
    );

    // Fall damage: drop a villager 12 blocks.
    let mut store = EntityStore::new(9);
    let villager = store
        .spawn(EntityKind::Villager, Vec3::new(8.5, 13.0, 8.5))
        .expect("spawn villager");
    for _ in 0..100 {
        store.tick(&world, &reg, None, &mut events);
    }
    let v = store.get(villager).expect("villager");
    println!(
        "villager dropped 12 blocks: feet y={:.1}, health {}/{} (fall damage floor(fall-3))",
        v.feet.y, v.health, v.max_health
    );

    // Natural spawning on grass, and NOT on a lone hanging lantern.
    let mut store = EntityStore::new(123);
    let report = store.spawn_natural_around(Vec3::new(8.5, 1.0, 8.5), 12.0, 14, &world, &reg);
    println!(
        "natural spawn on grass: {} spawned, {} attempts, {} failures",
        report.spawned.len(),
        report.attempts,
        report.failures
    );

    let mut lantern_world = World::new();
    lantern_world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    let _ = lantern_world.set_block(BlockPos::new(8, 5, 8), builtin::LANTERN, &reg);
    let mut store = EntityStore::new(123);
    let report = store.spawn_natural_kind_around(
        EntityKind::Pig,
        Vec3::new(8.5, 6.0, 8.5),
        0.0,
        1,
        &lantern_world,
        &reg,
    );
    println!(
        "natural spawn over lone lantern: {} spawned (guard: support footprint must fit the mob)",
        report.spawned.len()
    );
}
