//! Wave A projectile & XP orb entity tests: arrow ballistic impact, ender pearl
//! teleport event, and XP orb magnetic attraction & collection.

use zc_entities::{EntityEvent, EntityKind, EntityStore};
use zc_physics::Vec3;
use zc_registry::{builtin, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn flat_world() -> (World, Registry) {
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
    (world, reg)
}

#[test]
fn arrow_and_ender_pearl_fly_and_emit_impact_events_and_xp_orb_collects() {
    let (world, reg) = flat_world();
    let mut store = EntityStore::new(42);

    // 1. Spawn arrow aimed downward-forward -> should hit stone floor and emit ArrowHit
    let arrow_id = store
        .spawn_arrow(Vec3::new(4.5, 4.0, 4.5), Vec3::new(0.4, -0.3, 0.0), 9.0)
        .unwrap();
    assert_eq!(EntityKind::from_key("zc:arrow"), Some(EntityKind::Arrow));

    // 2. Spawn ender pearl aimed downward-forward -> should hit stone floor and emit PearlLanded
    let pearl_id = store
        .spawn_ender_pearl(Vec3::new(4.5, 3.0, 6.5), Vec3::new(0.2, -0.35, 0.0))
        .unwrap();
    assert_eq!(
        EntityKind::from_key("zc:ender_pearl"),
        Some(EntityKind::EnderPearl)
    );

    // 3. Spawn XP orb carrying 17 XP near player at (8.5, 1.0, 8.5)
    let _orb_id = store.spawn_xp_orb(Vec3::new(6.5, 1.2, 8.5), 17).unwrap();
    assert_eq!(EntityKind::from_key("zc:xp_orb"), Some(EntityKind::XpOrb));

    let player_pos = Vec3::new(8.5, 1.0, 8.5);
    let mut arrow_hit = false;
    let mut pearl_landed = false;
    let mut collected_xp = 0u32;

    for _ in 0..40 {
        let mut events = Vec::new();
        store.tick(&world, &reg, Some(player_pos), &mut events);
        for ev in events {
            match ev {
                EntityEvent::ArrowHit { id, damage, .. } if id == arrow_id => {
                    assert!((damage - 9.0).abs() < 1e-5);
                    arrow_hit = true;
                }
                EntityEvent::PearlLanded { id, .. } if id == pearl_id => {
                    pearl_landed = true;
                }
                _ => {}
            }
        }
        collected_xp += store.collect_xp_orbs(player_pos);
    }

    assert!(arrow_hit, "expected ArrowHit event");
    assert!(pearl_landed, "expected PearlLanded event");
    assert_eq!(
        collected_xp, 17,
        "expected XP orb to drift and be collected"
    );
}
