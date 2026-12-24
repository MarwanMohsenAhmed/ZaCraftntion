//! Benchmark for `zc-save`: save, load, and `inspect_header` on a 5x5 terrain-like chunk fixture.

use std::hint::black_box;
use std::time::Instant;

use zc_registry::{builtin, BlockStateId, Registry};
use zc_save::{
    inspect_header, load_world, save_world, CommandBlockSave, EntitySave, PlayerSave, SaveMetadata,
};
use zc_world::{ChunkColumn, ChunkPos, World, MIN_Y};

fn build_5x5_terrain(registry: &Registry) -> World {
    let mut world = World::new();
    for cz in -2..=2 {
        for cx in -2..=2 {
            let mut col = ChunkColumn::new();
            for lz in 0..16usize {
                for lx in 0..16usize {
                    let wx = cx * 16 + i32::try_from(lx).unwrap();
                    let wz = cz * 16 + i32::try_from(lz).unwrap();
                    let wave = ((wx.wrapping_mul(3) + wz.wrapping_mul(5)) & 15) - 7;
                    let surface_y = 64 + (wave / 2);

                    col.set_block(lx, MIN_Y, lz, builtin::BEDROCK, registry)
                        .unwrap();
                    for y in (MIN_Y + 1)..=(surface_y - 4) {
                        let ore_hash =
                            (wx.wrapping_mul(73) ^ y.wrapping_mul(37) ^ wz.wrapping_mul(19)) & 63;
                        let block = if y < -32 && ore_hash == 0 {
                            builtin::DIAMOND_ORE
                        } else if y < 0 && ore_hash == 1 {
                            builtin::GOLD_ORE
                        } else if ore_hash == 2 || ore_hash == 3 {
                            builtin::IRON_ORE
                        } else if ore_hash == 4 || ore_hash == 5 {
                            builtin::COAL_ORE
                        } else {
                            builtin::STONE
                        };
                        col.set_block(lx, y, lz, block, registry).unwrap();
                    }
                    for y in (surface_y - 3)..surface_y {
                        col.set_block(lx, y, lz, builtin::DIRT, registry).unwrap();
                    }
                    if surface_y < 62 {
                        col.set_block(lx, surface_y, lz, builtin::SAND, registry)
                            .unwrap();
                        for y in (surface_y + 1)..=62 {
                            col.set_block(lx, y, lz, builtin::WATER, registry).unwrap();
                        }
                    } else {
                        col.set_block(lx, surface_y, lz, builtin::GRASS_BLOCK, registry)
                            .unwrap();
                    }
                }
            }
            world.insert_chunk(ChunkPos::new(cx, cz), col);
        }
    }
    world
}

#[allow(clippy::too_many_lines)]
fn main() {
    let registry = Registry::builtin();
    let world = build_5x5_terrain(&registry);
    let chunk_count = world.loaded_chunk_count();
    let non_empty_sections: usize = world
        .sorted_chunk_positions()
        .iter()
        .map(|&p| world.get_chunk(p).unwrap().non_empty_section_count())
        .sum();

    let meta = SaveMetadata {
        seed: 0x0123_4567_89AB_CDEF,
        day_ticks: 6_000,
        game_tick: 120_000,
        player: PlayerSave {
            feet: [0.5, 65.0, 0.5],
            velocity: [0.0, 0.0, 0.0],
            yaw: 0.0,
            pitch: 0.0,
            fly: false,
            selected_slot: 0,
            hotbar: [
                builtin::STONE,
                builtin::DIRT,
                builtin::GRASS_BLOCK,
                builtin::COBBLESTONE,
                builtin::OAK_PLANKS,
                builtin::TORCH,
                builtin::GLASS,
                builtin::WATER,
                BlockStateId::AIR,
            ],
            health: 20.0,
        },
    };

    let commands: Vec<CommandBlockSave> = (0..16)
        .map(|i| CommandBlockSave {
            pos: [i * 2, 65, -i],
            command: format!("/setblock {} 66 {} zc:torch", i * 2, -i),
        })
        .collect();

    let entities: Vec<EntitySave> = (0..64)
        .map(|i| {
            let kind = match i % 3 {
                0 => "zc:pig",
                1 => "zc:zombie",
                _ => "zc:villager",
            };
            EntitySave {
                kind_key: kind.to_owned(),
                feet: [f64::from(i % 16) + 0.5, 65.0, f64::from(i / 16) + 0.5],
                yaw: f64::from(i) * 0.1,
                health: 20.0,
            }
        })
        .collect();

    let saved = save_world(&world, &registry, &meta, &commands, &entities).unwrap();
    let loaded_check = load_world(&saved, &registry).unwrap();
    assert_eq!(loaded_check.world.world_hash(), world.world_hash());

    let iters: u32 = 200;

    // Warmup
    for _ in 0..10 {
        let b = save_world(&world, &registry, &meta, &commands, &entities).unwrap();
        let _ = black_box(load_world(&b, &registry).unwrap());
    }

    let t_save = Instant::now();
    for _ in 0..iters {
        let b = save_world(
            black_box(&world),
            black_box(&registry),
            black_box(&meta),
            black_box(&commands),
            black_box(&entities),
        )
        .unwrap();
        black_box(b);
    }
    let save_elapsed = t_save.elapsed();

    let t_load = Instant::now();
    for _ in 0..iters {
        let l = load_world(black_box(&saved), black_box(&registry)).unwrap();
        black_box(l);
    }
    let load_elapsed = t_load.elapsed();

    let t_inspect = Instant::now();
    for _ in 0..iters {
        let info = inspect_header(black_box(&saved)).unwrap();
        black_box(info);
    }
    let inspect_elapsed = t_inspect.elapsed();

    let total_bytes = saved.len();
    #[allow(clippy::cast_precision_loss)]
    let bytes_per_chunk = total_bytes as f64 / chunk_count as f64;
    #[allow(clippy::cast_precision_loss)]
    let bytes_per_section = total_bytes as f64 / non_empty_sections as f64;

    println!("=== zc-save 5x5 Terrain Fixture Benchmark ===");
    println!(
        "Fixture: {chunk_count} chunks, {non_empty_sections} non-empty sections, {} commands, {} entities",
        commands.len(),
        entities.len()
    );
    println!(
        "Encoded size: {total_bytes} bytes ({bytes_per_chunk:.1} B/chunk, {bytes_per_section:.1} B/non-empty section)"
    );
    println!("World hash: 0x{:016x}", world.world_hash());
    println!(
        "save_world    ({iters} iters): {:.3} ms total | {:.3} ms/op",
        save_elapsed.as_secs_f64() * 1000.0,
        save_elapsed.as_secs_f64() * 1000.0 / f64::from(iters)
    );
    println!(
        "load_world    ({iters} iters): {:.3} ms total | {:.3} ms/op",
        load_elapsed.as_secs_f64() * 1000.0,
        load_elapsed.as_secs_f64() * 1000.0 / f64::from(iters)
    );
    println!(
        "inspect_header({iters} iters): {:.3} ms total | {:.3} ms/op ({:.1} us/op)",
        inspect_elapsed.as_secs_f64() * 1000.0,
        inspect_elapsed.as_secs_f64() * 1000.0 / f64::from(iters),
        inspect_elapsed.as_secs_f64() * 1_000_000.0 / f64::from(iters)
    );
}
