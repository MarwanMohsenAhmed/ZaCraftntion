//! Release benchmark for `zc-entities` (100 mixed mobs per tick).
//!
//! Run with: `cargo run --release -p zc-entities --example bench_entities`

use std::hint::black_box;
use std::time::Instant;

use zc_entities::{EntityKind, EntityStore};
use zc_physics::Vec3;
use zc_registry::{builtin, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn build_arena(reg: &Registry) -> World {
    let mut world = World::new();
    // 5x5 chunks (80x80 blocks) with flat grass floor, a few slabs, stone walls, and a water pond.
    for cx in -2..=2 {
        for cz in -2..=2 {
            let mut col = ChunkColumn::new();
            for lx in 0..16 {
                for lz in 0..16 {
                    col.set_block(lx, 0, lz, builtin::GRASS_BLOCK, reg).unwrap();
                }
            }
            world.insert_chunk(ChunkPos::new(cx, cz), col);
        }
    }
    for x in -4..=4 {
        world
            .set_block(BlockPos::new(x, 1, 6), builtin::OAK_SLAB_BOTTOM, reg)
            .unwrap();
    }
    for z in -4..=4 {
        world
            .set_block(BlockPos::new(8, 1, z), builtin::STONE, reg)
            .unwrap();
    }
    for x in -8..=-4 {
        for z in -8..=-4 {
            world
                .set_block(BlockPos::new(x, 0, z), builtin::WATER, reg)
                .unwrap();
        }
    }
    world
}

fn main() {
    let reg = Registry::builtin();
    let world = build_arena(&reg);
    let mut store = EntityStore::new(0xC0FF_EE42);

    // Spawn 100 mixed mobs: 40 Pigs, 35 Zombies, 25 Villagers.
    for i in 0..100_i32 {
        let kind = if i < 40 {
            EntityKind::Pig
        } else if i < 75 {
            EntityKind::Zombie
        } else {
            EntityKind::Villager
        };
        let gx = (i % 10) * 4 - 18;
        let gz = (i / 10) * 4 - 18;
        let pos = Vec3::new(f64::from(gx) + 0.5, 1.0, f64::from(gz) + 0.5);
        store.spawn(kind, pos).unwrap();
    }

    let player = Some(Vec3::new(0.5, 1.0, 0.5));
    let mut events = Vec::with_capacity(256);

    // Warmup 50 ticks.
    for _ in 0..50 {
        store.tick(&world, &reg, player, &mut events);
    }

    let ticks: u32 = 2_000;
    let start = Instant::now();
    let mut total_events: usize = 0;
    for _ in 0..ticks {
        store.tick(&world, &reg, player, &mut events);
        total_events += events.len();
    }
    let elapsed = start.elapsed();

    let total_ms = elapsed.as_secs_f64() * 1_000.0;
    let us_per_tick = elapsed.as_secs_f64() * 1_000_000.0 / f64::from(ticks);
    let ns_per_entity_tick = elapsed.as_secs_f64() * 1_000_000_000.0 / (f64::from(ticks) * 100.0);
    let hash = black_box(store.snapshot_hash());

    println!("zc-entities bench (100 mixed mobs: 40 Pig, 35 Zombie, 25 Villager)");
    println!("  ticks:              {ticks}");
    println!("  living_at_end:      {}", store.len());
    println!("  total_time_ms:      {total_ms:.3}");
    println!("  us_per_tick:        {us_per_tick:.2}");
    println!("  ns_per_entity_tick: {ns_per_entity_tick:.2}");
    println!("  total_events:       {total_events}");
    println!("  final_hash:         0x{hash:016x}");
}
