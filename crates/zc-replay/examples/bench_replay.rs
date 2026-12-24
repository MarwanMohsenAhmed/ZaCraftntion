//! Replay benchmark example.
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::too_many_lines
)]

use std::time::Instant;

use zc_registry::{builtin, BlockStateId, Registry};
use zc_replay::{
    wrap_angle_rad, BlockEditFrame, CameraKeyframe, CameraTrack, EntityFrame, PlayerFrame,
    Recorder, Replay, ReplayFrame, TimeRemap, TimeRemapPoint, DEFAULT_CHECKPOINT_INTERVAL,
};
use zc_save::{save_world, EntitySave, PlayerSave, SaveMetadata};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn make_arena(reg: &Registry) -> World {
    let mut world = World::new();
    for cx in -2..=2 {
        for cz in -2..=2 {
            let mut col = ChunkColumn::new();
            for lx in 0..16 {
                for lz in 0..16 {
                    col.set_block(lx, -64, lz, builtin::BEDROCK, reg).unwrap();
                    for y in 0..4 {
                        col.set_block(lx, y, lz, builtin::STONE, reg).unwrap();
                    }
                    col.set_block(lx, 4, lz, builtin::GRASS_BLOCK, reg).unwrap();
                }
            }
            world.insert_chunk(ChunkPos::new(cx, cz), col);
        }
    }
    world
}

fn main() {
    let reg = Registry::builtin();
    let mut world = make_arena(&reg);
    let mut rec = Recorder::new(DEFAULT_CHECKPOINT_INTERVAL);

    let edit_cycle: [(&str, BlockStateId); 8] = [
        ("zc:water", builtin::WATER),
        ("zc:water_level_7", builtin::WATER_LEVEL_7),
        ("zc:water_level_4", builtin::WATER_LEVEL_4),
        ("zc:lever_on", builtin::LEVER_ON),
        ("zc:redstone_wire_15", builtin::REDSTONE_WIRE_15),
        ("zc:redstone_lamp_lit", builtin::REDSTONE_LAMP_LIT),
        ("zc:oak_slab_bottom", builtin::OAK_SLAB_BOTTOM),
        ("zc:air", builtin::AIR),
    ];

    let mut total_checkpoint_bytes = 0usize;

    for tick in 0..=1300u64 {
        let t = tick as f64;
        let day_ticks = 6000 + tick;
        let player = PlayerFrame {
            feet: [0.5 + t * 0.02, 5.0, 0.5 + t * 0.01],
            yaw: wrap_angle_rad(t * 0.03),
            pitch: (t * 0.02).sin() * 0.4,
            fly: false,
            selected_slot: (tick % 9) as u8,
            health: 20.0,
        };
        let entities = vec![
            EntityFrame {
                id: 1,
                kind_key: "zc:pig".to_owned(),
                feet: [2.5 + (t * 0.01).cos(), 5.0, 2.5],
                yaw: wrap_angle_rad(t * 0.05),
                health: 10.0,
                hurt_flash: 0,
            },
            EntityFrame {
                id: 2,
                kind_key: "zc:zombie".to_owned(),
                feet: [-2.0 + t * 0.005, 5.0, 4.0],
                yaw: wrap_angle_rad(-t * 0.04),
                health: 20.0,
                hurt_flash: 0,
            },
            EntityFrame {
                id: 3,
                kind_key: "zc:villager".to_owned(),
                feet: [6.0, 5.0, -2.0 + (t * 0.02).sin()],
                yaw: 1.2,
                health: 20.0,
                hurt_flash: 0,
            },
        ];

        let mut edits = Vec::new();
        if tick > 0 {
            let (key, id) = edit_cycle[(tick as usize) % edit_cycle.len()];
            let bx = ((tick as i32) % 16) - 8;
            let bz = (((tick / 16) as i32) % 16) - 8;
            let pos = BlockPos::new(bx, 5, bz);
            world.set_block(pos, id, &reg).unwrap();
            edits.push(BlockEditFrame {
                pos,
                new_state_key: key.to_owned(),
            });
        }

        if tick == 0 || tick == 600 || tick == 1200 {
            let meta = SaveMetadata {
                seed: 42,
                day_ticks,
                game_tick: tick,
                player: PlayerSave {
                    feet: player.feet,
                    velocity: [0.0, 0.0, 0.0],
                    yaw: player.yaw,
                    pitch: player.pitch,
                    fly: player.fly,
                    selected_slot: player.selected_slot,
                    hotbar: [BlockStateId::AIR; 9],
                    health: player.health,
                },
            };
            let ent_saves: Vec<EntitySave> = entities
                .iter()
                .map(|e| EntitySave {
                    kind_key: e.kind_key.clone(),
                    feet: e.feet,
                    yaw: e.yaw,
                    health: e.health,
                })
                .collect();
            let cp = save_world(&world, &reg, &meta, &[], &ent_saves).unwrap();
            total_checkpoint_bytes += cp.len();
            rec.push_checkpoint(tick, cp).unwrap();
        }

        let frame_edits = if tick == 0 || tick == 600 || tick == 1200 {
            Vec::new()
        } else {
            edits
        };

        rec.push_frame(ReplayFrame {
            tick,
            day_ticks,
            player,
            entities,
            edits: frame_edits,
        })
        .unwrap();
    }

    let cam = CameraTrack::from_keyframes(&[
        CameraKeyframe {
            tick: 0,
            pos: [0.0, 12.0, -10.0],
            yaw: 0.0,
            pitch: -0.3,
            roll: 0.0,
            fov_deg: 70.0,
        },
        CameraKeyframe {
            tick: 600,
            pos: [12.0, 15.0, 0.0],
            yaw: 1.5,
            pitch: -0.2,
            roll: 0.05,
            fov_deg: 65.0,
        },
        CameraKeyframe {
            tick: 1300,
            pos: [0.0, 12.0, 12.0],
            yaw: 3.1,
            pitch: -0.25,
            roll: 0.0,
            fov_deg: 75.0,
        },
    ])
    .unwrap();
    rec.set_camera_track(cam);

    let remap = TimeRemap::new(vec![
        TimeRemapPoint {
            replay_tick: 0.0,
            source_tick: 0.0,
        },
        TimeRemapPoint {
            replay_tick: 600.0,
            source_tick: 600.0,
        },
        TimeRemapPoint {
            replay_tick: 1000.0,
            source_tick: 800.0,
        },
        TimeRemapPoint {
            replay_tick: 1500.0,
            source_tick: 1300.0,
        },
    ])
    .unwrap();
    rec.set_time_remap(remap);

    let bytes = rec.finish().unwrap();
    let ticks = 1301usize;
    let delta_and_overhead = bytes.len().saturating_sub(total_checkpoint_bytes);

    println!("=== zc-replay benchmark (5x5 chunks, 1301 ticks, 3 entities, 1 edit/tick, 3 checkpoints) ===");
    println!(
        "Total .zcrep size:      {} bytes ({:.2} B/tick)",
        bytes.len(),
        bytes.len() as f64 / ticks as f64
    );
    println!(
        "Checkpoint bytes (3x):  {} bytes ({:.2} B/tick)",
        total_checkpoint_bytes,
        total_checkpoint_bytes as f64 / ticks as f64
    );
    println!(
        "Delta+header+cam/remap: {} bytes ({:.2} B/tick)",
        delta_and_overhead,
        delta_and_overhead as f64 / ticks as f64
    );

    // Warmup
    let replay = Replay::load(&bytes, &reg).unwrap();
    let _ = replay.seek(599).unwrap();

    let load_iters = 200usize;
    let t0 = Instant::now();
    let mut load_checksum = 0u64;
    for _ in 0..load_iters {
        let r = Replay::load(&bytes, &reg).unwrap();
        load_checksum ^= r.duration_ticks();
    }
    let load_ms = t0.elapsed().as_secs_f64() * 1000.0;
    println!(
        "Replay::load ({load_iters} iters):      {:.3} ms total | {:.3} ms/op (chk={load_checksum})",
        load_ms,
        load_ms / load_iters as f64
    );

    let seek_iters = 200usize;
    let t1 = Instant::now();
    let mut seek_checksum = 0u64;
    for _ in 0..seek_iters {
        let st = replay.seek(599).unwrap();
        seek_checksum ^= st.world.world_hash();
    }
    let seek_ms = t1.elapsed().as_secs_f64() * 1000.0;
    println!(
        "Replay::seek(599) ({seek_iters} iters): {:.3} ms total | {:.3} ms/op (599 deltas, chk=0x{seek_checksum:016x})",
        seek_ms,
        seek_ms / seek_iters as f64
    );
}
