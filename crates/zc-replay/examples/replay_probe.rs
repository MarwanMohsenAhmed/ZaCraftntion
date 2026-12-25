//! Hands-on probe for `zc-replay`: record 100 ticks (player walks,
//! places a stone at tick 10, breaks it at tick 50), encode, load,
//! and seek around the edits; plus camera spline and time-remap
//! sampling.
//!
//! Run: `cargo run -p zc-replay --example replay_probe`

#![forbid(unsafe_code)]
#![allow(clippy::cast_precision_loss)] // tick/byte display only

use zc_registry::{builtin, Registry};
use zc_replay::{
    BlockEditFrame, CameraKeyframe, CameraTrack, PlayerFrame, Recorder, Replay, ReplayFrame,
    TimeRemap, TimeRemapPoint,
};
use zc_save::{save_world, PlayerSave, SaveMetadata};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn meta() -> SaveMetadata {
    SaveMetadata {
        seed: 42,
        day_ticks: 1_000,
        game_tick: 0,
        player: PlayerSave {
            feet: [8.5, 64.0, 8.5],
            velocity: [0.0, 0.0, 0.0],
            yaw: 0.0,
            pitch: 0.0,
            fly: false,
            selected_slot: 0,
            hotbar: [builtin::STONE; 9],
            health: 20.0,
        },
    }
}

#[allow(clippy::too_many_lines)] // one linear demo script
fn main() {
    let reg = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    for x in 0..16 {
        for z in 0..16 {
            let _ = world.set_block(BlockPos::new(x, 63, z), builtin::GRASS_BLOCK, &reg);
        }
    }

    let mut recorder = Recorder::new(600);
    let checkpoint = save_world(&world, &reg, &meta(), &[], &[]).expect("checkpoint save");
    recorder.push_checkpoint(0, checkpoint).expect("checkpoint");

    let tower = BlockPos::new(8, 64, 8);
    for tick in 1..=100_u64 {
        let edits = match tick {
            10 => vec![BlockEditFrame {
                pos: tower,
                new_state_key: "zc:stone".to_owned(),
            }],
            50 => vec![BlockEditFrame {
                pos: tower,
                new_state_key: "zc:air".to_owned(),
            }],
            _ => Vec::new(),
        };
        recorder
            .push_frame(ReplayFrame {
                tick,
                day_ticks: 1_000 + tick,
                player: PlayerFrame {
                    feet: [8.5, 64.0, 8.5 - tick as f64 * 0.05],
                    yaw: 0.0,
                    pitch: 0.0,
                    fly: false,
                    selected_slot: 0,
                    health: 20.0,
                },
                entities: Vec::new(),
                edits,
            })
            .expect("frame");
    }
    let bytes = recorder.finish().expect("encode");
    println!("== zc-replay probe ==");
    println!(
        "recorded 100 ticks (5s): {} bytes ({:.0} B/tick), magic {:?}",
        bytes.len(),
        bytes.len() as f64 / 100.0,
        std::str::from_utf8(&bytes[..8]).unwrap_or("?")
    );

    let replay = Replay::load(&bytes, &reg).expect("load");
    println!(
        "loaded: duration={} ticks, checkpoints={:?}",
        replay.duration_ticks(),
        replay.checkpoint_ticks()
    );
    for tick in [0_u64, 9, 10, 49, 50, 100] {
        let state = replay.seek(tick).expect("seek");
        println!(
            "seek {tick:>3}: tower stone={:<5} player z={:.2} day_ticks={}",
            state.world.get_block(tower) == builtin::STONE,
            state.player.feet[2],
            state.day_ticks
        );
    }

    // Cinematic camera: 3 keyframes, sample between them.
    let mut track = CameraTrack::new();
    for (tick, pos, yaw) in [
        (0, [0.0, 70.0, 20.0], 0.0),
        (50, [10.0, 72.0, 10.0], 0.8),
        (100, [20.0, 70.0, 0.0], 1.6),
    ] {
        track
            .push(CameraKeyframe {
                tick,
                pos,
                yaw,
                pitch: -0.2,
                roll: 0.0,
                fov_deg: 70.0,
            })
            .expect("keyframe");
    }
    for t in [0.0, 25.0, 50.0, 75.0, 100.0] {
        let pose = track.sample(t).expect("pose");
        println!(
            "camera t={t:>5.1}: pos=({:.1}, {:.1}, {:.1}) yaw={:.2} fov={:.0}",
            pose.pos[0], pose.pos[1], pose.pos[2], pose.yaw, pose.fov_deg
        );
    }

    // Slow-motion around the break: replay ticks 40..60 map to source 40..50.
    let remap = TimeRemap::new(vec![
        TimeRemapPoint {
            replay_tick: 0.0,
            source_tick: 0.0,
        },
        TimeRemapPoint {
            replay_tick: 40.0,
            source_tick: 40.0,
        },
        TimeRemapPoint {
            replay_tick: 60.0,
            source_tick: 50.0,
        },
        TimeRemapPoint {
            replay_tick: 110.0,
            source_tick: 100.0,
        },
    ])
    .expect("remap");
    for t in [0.0, 40.0, 50.0, 60.0, 110.0] {
        println!(
            "time remap replay {t:>5.1} -> source {:.1}",
            remap.sample(t)
        );
    }
}
