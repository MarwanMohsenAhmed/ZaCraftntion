//! Replay integration tests.
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::too_many_lines
)]

use std::f64::consts::{FRAC_PI_2, PI};

use zc_registry::{builtin, BlockStateId, Registry};
use zc_replay::{
    catmull_rom_f64, crc32_ieee, shortest_angle_delta, wrap_angle_rad, BlockEditFrame,
    CameraKeyframe, CameraTrack, EntityFrame, PlayerFrame, Recorder, Replay, ReplayError,
    ReplayFrame, TimeRemap, TimeRemapPoint, DEFAULT_CHECKPOINT_INTERVAL, FORMAT_VERSION, MAGIC,
    MAX_CAMERA_KEYFRAMES, MAX_CHECKPOINTS, MAX_EDITS_PER_FRAME, MAX_ENTITIES_PER_FRAME,
    MAX_FILE_BYTES, MAX_FRAMES, MAX_SECTIONS, MAX_SECTION_BYTES, MAX_TIME_REMAP_POINTS,
    SECTION_TAG_CAMERA_TRACK, SECTION_TAG_CHECKPOINTS, SECTION_TAG_FRAMES, SECTION_TAG_HEADER,
    SECTION_TAG_TIME_REMAP,
};
use zc_save::{save_world, EntitySave, PlayerSave, SaveMetadata};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn make_base_world(reg: &Registry) -> World {
    let mut world = World::new();
    for cx in -1..=1 {
        for cz in -1..=1 {
            world.insert_chunk(ChunkPos::new(cx, cz), ChunkColumn::new());
        }
    }
    for x in -4..12 {
        for z in -4..12 {
            world
                .set_block(BlockPos::new(x, 0, z), builtin::STONE, reg)
                .unwrap();
            world
                .set_block(BlockPos::new(x, 1, z), builtin::GRASS_BLOCK, reg)
                .unwrap();
        }
    }
    world
}

fn make_player_save(player: &PlayerFrame) -> PlayerSave {
    PlayerSave {
        feet: player.feet,
        velocity: [0.0, 0.0, 0.0],
        yaw: player.yaw,
        pitch: player.pitch,
        fly: player.fly,
        selected_slot: player.selected_slot,
        hotbar: [
            builtin::STONE,
            builtin::WATER,
            builtin::REDSTONE_WIRE_0,
            builtin::LEVER_OFF,
            builtin::REDSTONE_LAMP,
            builtin::OAK_SLAB_BOTTOM,
            builtin::GLASS,
            builtin::GLOWSTONE,
            BlockStateId::AIR,
        ],
        health: player.health,
    }
}

fn make_entity_saves(entities: &[EntityFrame]) -> Vec<EntitySave> {
    entities
        .iter()
        .map(|e| EntitySave {
            kind_key: e.kind_key.clone(),
            feet: e.feet,
            yaw: e.yaw,
            health: e.health,
        })
        .collect()
}

struct GroundTruth {
    tick: u64,
    day_ticks: u64,
    world_hash: u64,
    player: PlayerFrame,
    entities: Vec<EntityFrame>,
}

fn build_scripted_session(reg: &Registry) -> (Vec<u8>, Vec<GroundTruth>) {
    let mut world = make_base_world(reg);
    let mut rec = Recorder::new(DEFAULT_CHECKPOINT_INTERVAL);
    let mut truth = Vec::with_capacity(1301);

    let edit_cycle: [(&str, BlockStateId); 10] = [
        ("zc:water", builtin::WATER),
        ("zc:water_level_7", builtin::WATER_LEVEL_7),
        ("zc:water_level_4", builtin::WATER_LEVEL_4),
        ("zc:lava_level_2", builtin::LAVA_LEVEL_2),
        ("zc:lever_on", builtin::LEVER_ON),
        ("zc:redstone_wire_15", builtin::REDSTONE_WIRE_15),
        (
            "zc:redstone_wire_7",
            builtin::redstone_wire_state(7).unwrap(),
        ),
        ("zc:redstone_lamp_lit", builtin::REDSTONE_LAMP_LIT),
        ("zc:oak_slab_bottom", builtin::OAK_SLAB_BOTTOM),
        ("zc:air", builtin::AIR),
    ];

    for tick in 0..=1300u64 {
        let t = tick as f64;
        let day_ticks = 6000 + tick;
        let player = PlayerFrame {
            feet: [
                0.5 + t * 0.02,
                2.0 + (t * 0.05).sin() * 0.25,
                0.5 + t * 0.01,
            ],
            yaw: wrap_angle_rad(t * 0.03),
            pitch: (t * 0.02).sin() * 0.6,
            fly: (tick / 200) % 2 == 1,
            selected_slot: (tick % 9) as u8,
            health: 20.0 - ((tick / 100) % 5) as f32,
        };
        let entities = vec![
            EntityFrame {
                id: 1,
                kind_key: "zc:pig".to_owned(),
                feet: [2.5 + (t * 0.01).cos(), 2.0, 2.5 + (t * 0.01).sin()],
                yaw: wrap_angle_rad(t * 0.05),
                health: 10.0,
                hurt_flash: if tick % 150 < 10 {
                    (10 - (tick % 150)) as u8
                } else {
                    0
                },
            },
            EntityFrame {
                id: 2,
                kind_key: "zc:zombie".to_owned(),
                feet: [-2.0 + t * 0.005, 2.0, 4.0],
                yaw: wrap_angle_rad(-t * 0.04),
                health: 20.0 - ((tick / 300) as f32),
                hurt_flash: 0,
            },
            EntityFrame {
                id: 3,
                kind_key: "zc:villager".to_owned(),
                feet: [6.0, 2.0, -2.0 + (t * 0.02).sin()],
                yaw: wrap_angle_rad(1.2),
                health: 20.0,
                hurt_flash: if tick == 777 { 10 } else { 0 },
            },
        ];

        let mut edits = Vec::new();
        if tick > 0 && tick % 2 == 0 {
            let (key, state_id) = edit_cycle[((tick / 2) as usize) % edit_cycle.len()];
            let bx = ((tick as i32) % 12) - 2;
            let bz = (((tick / 12) as i32) % 12) - 2;
            let pos = BlockPos::new(bx, 2, bz);
            world.set_block(pos, state_id, reg).unwrap();
            edits.push(BlockEditFrame {
                pos,
                new_state_key: key.to_owned(),
            });
        }

        if tick == 0 || tick == 600 || tick == 1200 {
            let meta = SaveMetadata {
                seed: 0xDEAD_BEEF_CAFE_0001,
                day_ticks,
                game_tick: tick,
                player: make_player_save(&player),
            };
            let ent_saves = make_entity_saves(&entities);
            let save_bytes = save_world(&world, reg, &meta, &[], &ent_saves).unwrap();
            rec.push_checkpoint(tick, save_bytes).unwrap();
        }

        // First frame of a checkpoint tick may carry empty delta (edits already baked into checkpoint).
        let frame_edits = if tick == 0 || tick == 600 || tick == 1200 {
            Vec::new()
        } else {
            edits
        };

        rec.push_frame(ReplayFrame {
            tick,
            day_ticks,
            player: player.clone(),
            entities: entities.clone(),
            edits: frame_edits,
        })
        .unwrap();

        truth.push(GroundTruth {
            tick,
            day_ticks,
            world_hash: world.world_hash(),
            player,
            entities,
        });
    }

    let bytes = rec.finish().unwrap();
    (bytes, truth)
}

#[test]
fn scripted_session_1300_ticks_exact_seek_and_boundaries() {
    let reg = Registry::builtin();
    let (bytes, truth) = build_scripted_session(&reg);
    let replay = Replay::load(&bytes, &reg).unwrap();

    assert_eq!(replay.checkpoint_interval(), 600);
    assert_eq!(replay.duration_ticks(), 1300);
    assert_eq!(replay.checkpoint_ticks(), vec![0, 600, 1200]);
    assert_eq!(replay.frame_count(), 1301);

    let mut sample_ticks: Vec<u64> = (0..=1300).step_by(37).collect();
    for boundary in [0, 1, 599, 600, 601, 1199, 1200, 1201, 1299, 1300] {
        if !sample_ticks.contains(&boundary) {
            sample_ticks.push(boundary);
        }
    }
    sample_ticks.sort_unstable();

    for t in sample_ticks {
        let state = replay.seek(t).unwrap();
        let expected = &truth[t as usize];
        assert_eq!(state.tick, expected.tick, "tick mismatch at {t}");
        assert_eq!(
            state.day_ticks, expected.day_ticks,
            "day_ticks mismatch at {t}"
        );
        assert_eq!(
            state.world.world_hash(),
            expected.world_hash,
            "world_hash mismatch at tick {t}"
        );
        assert_eq!(state.player, expected.player, "player mismatch at tick {t}");
        assert_eq!(
            state.entities, expected.entities,
            "entities mismatch at tick {t}"
        );
        assert_eq!(state.meta.seed, 0xDEAD_BEEF_CAFE_0001);
    }

    assert_eq!(
        replay.seek(1301).unwrap_err(),
        ReplayError::TickOutOfRange {
            tick: 1301,
            duration_ticks: 1300,
        }
    );
}

#[test]
fn frame_tick_gaps_caller_edit_order_and_checkpoint_only_fallback() {
    let reg = Registry::builtin();
    let mut world = make_base_world(&reg);
    let p0 = PlayerFrame {
        feet: [1.0, 2.0, 3.0],
        yaw: 0.5,
        pitch: -0.2,
        fly: false,
        selected_slot: 1,
        health: 20.0,
    };
    let meta0 = SaveMetadata {
        seed: 99,
        day_ticks: 500,
        game_tick: 0,
        player: make_player_save(&p0),
    };
    let cp0 = save_world(
        &world,
        &reg,
        &meta0,
        &[],
        &[EntitySave {
            kind_key: "zc:pig".to_owned(),
            feet: [3.0, 2.0, 3.0],
            yaw: 0.0,
            health: 10.0,
        }],
    )
    .unwrap();

    // First test: checkpoint-only (no frames at all) falls back to checkpoint meta + entities.
    let mut rec_only = Recorder::new(600);
    rec_only.push_checkpoint(0, cp0.clone()).unwrap();
    let bytes_only = rec_only.finish().unwrap();
    let loaded_only = Replay::load(&bytes_only, &reg).unwrap();
    let st0 = loaded_only.seek(0).unwrap();
    assert_eq!(st0.world.world_hash(), world.world_hash());
    assert_eq!(st0.player, p0);
    assert_eq!(st0.entities.len(), 1);
    assert_eq!(st0.entities[0].id, 1);
    assert_eq!(st0.entities[0].kind_key, "zc:pig");
    assert_eq!(st0.day_ticks, 500);

    // Second test: frame tick gaps (frames at 5 and 10) + multiple edits to same pos in caller order.
    let mut rec = Recorder::new(600);
    rec.push_checkpoint(0, cp0).unwrap();
    let p5 = PlayerFrame {
        feet: [5.0, 2.0, 3.0],
        yaw: 1.0,
        pitch: 0.0,
        fly: true,
        selected_slot: 2,
        health: 18.0,
    };
    let pos = BlockPos::new(2, 2, 2);
    rec.push_frame(ReplayFrame {
        tick: 5,
        day_ticks: 505,
        player: p5.clone(),
        entities: Vec::new(),
        edits: vec![
            BlockEditFrame {
                pos,
                new_state_key: "zc:stone".to_owned(),
            },
            BlockEditFrame {
                pos,
                new_state_key: "zc:glowstone".to_owned(),
            },
        ],
    })
    .unwrap();
    rec.push_frame(ReplayFrame {
        tick: 10,
        day_ticks: 510,
        player: p0.clone(),
        entities: Vec::new(),
        edits: vec![BlockEditFrame {
            pos,
            new_state_key: "zc:glass".to_owned(),
        }],
    })
    .unwrap();

    let bytes = rec.finish().unwrap();
    let replay = Replay::load(&bytes, &reg).unwrap();

    // At tick 3 (before first frame at 5): world unchanged, falls back to checkpoint player.
    let s3 = replay.seek(3).unwrap();
    assert_eq!(s3.world.world_hash(), world.world_hash());
    assert_eq!(s3.player, p0);

    // At tick 7 (between frame 5 and 10): frame 5 edits applied in caller order -> GLOWSTONE, player from frame 5.
    world.set_block(pos, builtin::GLOWSTONE, &reg).unwrap();
    let s7 = replay.seek(7).unwrap();
    assert_eq!(s7.world.get_block(pos), builtin::GLOWSTONE);
    assert_eq!(s7.world.world_hash(), world.world_hash());
    assert_eq!(s7.player, p5);
    assert_eq!(s7.day_ticks, 505);
    assert_eq!(s7.tick, 7);

    // At tick 10: glass applied.
    world.set_block(pos, builtin::GLASS, &reg).unwrap();
    let s10 = replay.seek(10).unwrap();
    assert_eq!(s10.world.get_block(pos), builtin::GLASS);
    assert_eq!(s10.world.world_hash(), world.world_hash());
}

#[test]
fn determinism_and_negative_zero_canonicalization() {
    let reg = Registry::builtin();
    let world = make_base_world(&reg);
    let meta = SaveMetadata {
        seed: 1,
        day_ticks: 0,
        game_tick: 0,
        player: make_player_save(&PlayerFrame {
            feet: [0.0, 2.0, 0.0],
            yaw: 0.0,
            pitch: 0.0,
            fly: false,
            selected_slot: 0,
            health: 20.0,
        }),
    };
    let cp = save_world(&world, &reg, &meta, &[], &[]).unwrap();

    let make = |neg_zero: bool| {
        let z = if neg_zero { -0.0f64 } else { 0.0f64 };
        let z32 = if neg_zero { -0.0f32 } else { 0.0f32 };
        let mut rec = Recorder::new(600);
        rec.push_checkpoint(0, cp.clone()).unwrap();
        rec.push_frame(ReplayFrame {
            tick: 0,
            day_ticks: 0,
            player: PlayerFrame {
                feet: [z, 2.0, z],
                yaw: z,
                pitch: z,
                fly: false,
                selected_slot: 0,
                health: z32,
            },
            entities: vec![EntityFrame {
                id: 1,
                kind_key: "zc:pig".to_owned(),
                feet: [z, 2.0, z],
                yaw: z,
                health: z32,
                hurt_flash: 0,
            }],
            edits: Vec::new(),
        })
        .unwrap();
        let mut cam = CameraTrack::new();
        cam.push(CameraKeyframe {
            tick: 0,
            pos: [z, 5.0, z],
            yaw: z,
            pitch: z,
            roll: z,
            fov_deg: 70.0,
        })
        .unwrap();
        rec.set_camera_track(cam);
        let remap = TimeRemap::new(vec![
            TimeRemapPoint {
                replay_tick: z,
                source_tick: z,
            },
            TimeRemapPoint {
                replay_tick: 10.0,
                source_tick: 5.0,
            },
        ])
        .unwrap();
        rec.set_time_remap(remap);
        rec.finish().unwrap()
    };

    assert_eq!(make(false), make(true));
}

#[test]
fn optional_sections_camera_remap_and_unknown_section_skip() {
    let reg = Registry::builtin();
    let world = make_base_world(&reg);
    let p = PlayerFrame {
        feet: [0.0, 2.0, 0.0],
        yaw: 0.0,
        pitch: 0.0,
        fly: false,
        selected_slot: 0,
        health: 20.0,
    };
    let meta = SaveMetadata {
        seed: 7,
        day_ticks: 0,
        game_tick: 0,
        player: make_player_save(&p),
    };
    let cp = save_world(&world, &reg, &meta, &[], &[]).unwrap();

    let mut rec = Recorder::new(600);
    rec.push_checkpoint(0, cp).unwrap();
    rec.push_frame(ReplayFrame {
        tick: 0,
        day_ticks: 0,
        player: p,
        entities: Vec::new(),
        edits: Vec::new(),
    })
    .unwrap();
    let mut cam = CameraTrack::new();
    cam.push(CameraKeyframe {
        tick: 0,
        pos: [0.0, 10.0, 0.0],
        yaw: 0.0,
        pitch: -0.3,
        roll: 0.0,
        fov_deg: 75.0,
    })
    .unwrap();
    cam.push(CameraKeyframe {
        tick: 100,
        pos: [10.0, 10.0, 0.0],
        yaw: 1.5,
        pitch: -0.1,
        roll: 0.2,
        fov_deg: 60.0,
    })
    .unwrap();
    rec.set_camera_track(cam.clone());
    let remap = TimeRemap::new(vec![
        TimeRemapPoint {
            replay_tick: 0.0,
            source_tick: 0.0,
        },
        TimeRemapPoint {
            replay_tick: 200.0,
            source_tick: 100.0,
        },
    ])
    .unwrap();
    rec.set_time_remap(remap.clone());

    let mut bytes = rec.finish().unwrap();

    // Append a forward-compatible unknown section (tag = 99) with valid CRC32.
    let unknown_payload = b"future-metadata";
    let start = bytes.len();
    bytes.extend_from_slice(&99u32.to_le_bytes());
    bytes.extend_from_slice(&(unknown_payload.len() as u64).to_le_bytes());
    bytes.extend_from_slice(unknown_payload);
    let crc = crc32_ieee(&bytes[start..]);
    bytes.extend_from_slice(&crc.to_le_bytes());

    let replay = Replay::load(&bytes, &reg).unwrap();
    assert_eq!(replay.camera_track(), Some(&cam));
    assert_eq!(replay.time_remap(), Some(&remap));
    assert_eq!(replay.unknown_section_count(), 1);
}

#[test]
fn recorder_validation_rejections() {
    let reg = Registry::builtin();
    let world = make_base_world(&reg);
    let p = PlayerFrame {
        feet: [0.0, 2.0, 0.0],
        yaw: 0.0,
        pitch: 0.0,
        fly: false,
        selected_slot: 0,
        health: 20.0,
    };
    let meta = SaveMetadata {
        seed: 1,
        day_ticks: 0,
        game_tick: 0,
        player: make_player_save(&p),
    };
    let cp = save_world(&world, &reg, &meta, &[], &[]).unwrap();

    // Missing tick-0 checkpoint on first push.
    let mut r1 = Recorder::new(600);
    assert_eq!(
        r1.push_checkpoint(600, cp.clone()),
        Err(ReplayError::MissingTickZeroCheckpoint)
    );
    // Missing tick-0 checkpoint on finish with no checkpoints.
    assert_eq!(r1.finish(), Err(ReplayError::MissingTickZeroCheckpoint));

    // Invalid checkpoint interval 0.
    let mut r0 = Recorder::new(0);
    r0.push_checkpoint(0, cp.clone()).unwrap();
    assert_eq!(r0.finish(), Err(ReplayError::InvalidCheckpointInterval));

    // Non-monotonic checkpoint tick.
    let mut r2 = Recorder::new(600);
    r2.push_checkpoint(0, cp.clone()).unwrap();
    assert_eq!(
        r2.push_checkpoint(0, cp.clone()),
        Err(ReplayError::NonMonotonicCheckpointTick {
            previous: 0,
            got: 0
        })
    );
    r2.push_checkpoint(600, cp.clone()).unwrap();
    assert_eq!(
        r2.push_checkpoint(599, cp.clone()),
        Err(ReplayError::NonMonotonicCheckpointTick {
            previous: 600,
            got: 599
        })
    );

    // Non-monotonic frame tick.
    r2.push_frame(ReplayFrame {
        tick: 10,
        day_ticks: 10,
        player: p.clone(),
        entities: Vec::new(),
        edits: Vec::new(),
    })
    .unwrap();
    assert_eq!(
        r2.push_frame(ReplayFrame {
            tick: 10,
            day_ticks: 10,
            player: p.clone(),
            entities: Vec::new(),
            edits: Vec::new(),
        }),
        Err(ReplayError::NonMonotonicFrameTick {
            previous: 10,
            got: 10
        })
    );

    // Unsorted / duplicate entities rejected.
    assert_eq!(
        r2.push_frame(ReplayFrame {
            tick: 11,
            day_ticks: 11,
            player: p.clone(),
            entities: vec![
                EntityFrame {
                    id: 5,
                    kind_key: "zc:pig".to_owned(),
                    feet: [0.0, 2.0, 0.0],
                    yaw: 0.0,
                    health: 10.0,
                    hurt_flash: 0,
                },
                EntityFrame {
                    id: 3,
                    kind_key: "zc:zombie".to_owned(),
                    feet: [1.0, 2.0, 0.0],
                    yaw: 0.0,
                    health: 20.0,
                    hurt_flash: 0,
                },
            ],
            edits: Vec::new(),
        }),
        Err(ReplayError::EntitiesNotSorted {
            previous_id: 5,
            got_id: 3
        })
    );

    // Unknown block key rejected on Replay::load.
    let mut r3 = Recorder::new(600);
    r3.push_checkpoint(0, cp).unwrap();
    r3.push_frame(ReplayFrame {
        tick: 1,
        day_ticks: 1,
        player: p,
        entities: Vec::new(),
        edits: vec![BlockEditFrame {
            pos: BlockPos::new(0, 2, 0),
            new_state_key: "zc:nonexistent_block".to_owned(),
        }],
    })
    .unwrap();
    let bad_key_bytes = r3.finish().unwrap();
    assert_eq!(
        Replay::load(&bad_key_bytes, &reg).unwrap_err(),
        ReplayError::UnknownBlockKey {
            key: "zc:nonexistent_block".to_owned()
        }
    );
}

fn build_section(tag: u32, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(16 + payload.len());
    out.extend_from_slice(&tag.to_le_bytes());
    out.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    out.extend_from_slice(payload);
    let crc = crc32_ieee(&out);
    out.extend_from_slice(&crc.to_le_bytes());
    out
}

#[test]
fn corruption_matrix_and_cap_rejections() {
    let reg = Registry::builtin();
    let world = make_base_world(&reg);
    let p = PlayerFrame {
        feet: [0.0, 2.0, 0.0],
        yaw: 0.0,
        pitch: 0.0,
        fly: false,
        selected_slot: 0,
        health: 20.0,
    };
    let meta = SaveMetadata {
        seed: 1,
        day_ticks: 0,
        game_tick: 0,
        player: make_player_save(&p),
    };
    let cp = save_world(&world, &reg, &meta, &[], &[]).unwrap();
    let mut rec = Recorder::new(600);
    rec.push_checkpoint(0, cp).unwrap();
    rec.push_frame(ReplayFrame {
        tick: 0,
        day_ticks: 0,
        player: p,
        entities: Vec::new(),
        edits: Vec::new(),
    })
    .unwrap();
    let valid = rec.finish().unwrap();

    // 1. Bad magic
    let mut bad_magic = valid.clone();
    bad_magic[0] ^= 0xFF;
    assert!(matches!(
        Replay::load(&bad_magic, &reg),
        Err(ReplayError::InvalidMagic { .. })
    ));

    // 2. Bad version
    let mut bad_ver = valid.clone();
    bad_ver[8..12].copy_from_slice(&2u32.to_le_bytes());
    assert_eq!(
        Replay::load(&bad_ver, &reg).unwrap_err(),
        ReplayError::UnsupportedVersion {
            found: 2,
            expected: FORMAT_VERSION
        }
    );

    // 3. Exhaustive every-single-byte truncation
    for cut in 0..valid.len() {
        assert!(
            Replay::load(&valid[..cut], &reg).is_err(),
            "truncation at {cut} unexpectedly succeeded"
        );
    }

    // 4. Bit flip in section tag, length, payload, and CRC32
    let mut flip_tag = valid.clone();
    flip_tag[12] ^= 0x01;
    assert!(matches!(
        Replay::load(&flip_tag, &reg),
        Err(ReplayError::CrcMismatch { .. })
    ));
    let mut flip_payload = valid.clone();
    flip_payload[24] ^= 0x01;
    assert!(matches!(
        Replay::load(&flip_payload, &reg),
        Err(ReplayError::CrcMismatch { .. })
    ));
    let mut flip_crc = valid.clone();
    let last = flip_crc.len() - 1;
    flip_crc[last] ^= 0x80;
    assert!(matches!(
        Replay::load(&flip_crc, &reg),
        Err(ReplayError::CrcMismatch { .. })
    ));

    // 5. Trailing garbage after valid file
    let mut trailing = valid.clone();
    trailing.extend_from_slice(&[0xAA, 0xBB, 0xCC]);
    assert_eq!(
        Replay::load(&trailing, &reg).unwrap_err(),
        ReplayError::TrailingData { extra_bytes: 3 }
    );

    // 6. Duplicate section
    let mut dup_sec = valid.clone();
    dup_sec.extend_from_slice(&build_section(SECTION_TAG_HEADER, &[1u8; 16]));
    assert_eq!(
        Replay::load(&dup_sec, &reg).unwrap_err(),
        ReplayError::DuplicateSection {
            tag: SECTION_TAG_HEADER
        }
    );

    // 7. Missing required section (only header)
    let mut missing = Vec::new();
    missing.extend_from_slice(&MAGIC);
    missing.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    let mut hdr = Vec::new();
    hdr.extend_from_slice(&600u64.to_le_bytes());
    hdr.extend_from_slice(&0u64.to_le_bytes());
    missing.extend_from_slice(&build_section(SECTION_TAG_HEADER, &hdr));
    assert_eq!(
        Replay::load(&missing, &reg).unwrap_err(),
        ReplayError::MissingSection {
            tag: SECTION_TAG_CHECKPOINTS
        }
    );

    // 8. TooManySections cap
    let mut many_sec = Vec::new();
    many_sec.extend_from_slice(&MAGIC);
    many_sec.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    for _ in 0..=MAX_SECTIONS {
        many_sec.extend_from_slice(&build_section(99, &[]));
    }
    assert_eq!(
        Replay::load(&many_sec, &reg).unwrap_err(),
        ReplayError::TooManySections { max: MAX_SECTIONS }
    );

    // 9. SectionTooLarge cap
    let mut huge_sec = Vec::new();
    huge_sec.extend_from_slice(&MAGIC);
    huge_sec.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    huge_sec.extend_from_slice(&SECTION_TAG_HEADER.to_le_bytes());
    huge_sec.extend_from_slice(&(MAX_SECTION_BYTES + 1).to_le_bytes());
    huge_sec.extend_from_slice(&0u32.to_le_bytes());
    assert_eq!(
        Replay::load(&huge_sec, &reg).unwrap_err(),
        ReplayError::SectionTooLarge {
            tag: SECTION_TAG_HEADER,
            length: MAX_SECTION_BYTES + 1,
            max: MAX_SECTION_BYTES
        }
    );

    // 10. TooManyCheckpoints cap
    let mut bad_cp_cap = Vec::new();
    bad_cp_cap.extend_from_slice(&MAGIC);
    bad_cp_cap.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    bad_cp_cap.extend_from_slice(&build_section(SECTION_TAG_HEADER, &hdr));
    bad_cp_cap.extend_from_slice(&build_section(
        SECTION_TAG_CHECKPOINTS,
        &((MAX_CHECKPOINTS as u32) + 1).to_le_bytes(),
    ));
    bad_cp_cap.extend_from_slice(&build_section(SECTION_TAG_FRAMES, &[0u8; 12]));
    assert_eq!(
        Replay::load(&bad_cp_cap, &reg).unwrap_err(),
        ReplayError::TooManyCheckpoints {
            count: MAX_CHECKPOINTS + 1,
            max: MAX_CHECKPOINTS
        }
    );

    // 11. TooManyFrames cap & count*min-size guard
    let mut bad_frame_cap = Vec::new();
    bad_frame_cap.extend_from_slice(&MAGIC);
    bad_frame_cap.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    bad_frame_cap.extend_from_slice(&build_section(SECTION_TAG_HEADER, &hdr));
    // Valid checkpoint section from `valid`? Easier: construct minimal valid checkpoint section.
    let mut cp_sec_payload = Vec::new();
    cp_sec_payload.extend_from_slice(&1u32.to_le_bytes());
    cp_sec_payload.extend_from_slice(&0u64.to_le_bytes());
    let cp_raw = save_world(&world, &reg, &meta, &[], &[]).unwrap();
    cp_sec_payload.extend_from_slice(&(cp_raw.len() as u64).to_le_bytes());
    cp_sec_payload.extend_from_slice(&cp_raw);
    bad_frame_cap.extend_from_slice(&build_section(SECTION_TAG_CHECKPOINTS, &cp_sec_payload));

    let mut frames_over = Vec::new();
    frames_over.extend_from_slice(&0u32.to_le_bytes());
    frames_over.extend_from_slice(&0u32.to_le_bytes());
    frames_over.extend_from_slice(&((MAX_FRAMES as u32) + 1).to_le_bytes());
    bad_frame_cap.extend_from_slice(&build_section(SECTION_TAG_FRAMES, &frames_over));
    assert_eq!(
        Replay::load(&bad_frame_cap, &reg).unwrap_err(),
        ReplayError::TooManyFrames {
            count: MAX_FRAMES + 1,
            max: MAX_FRAMES
        }
    );

    // Count * min-size guard (1000 frames claimed in 12 bytes -> UnexpectedEof without allocating)
    let mut frames_bomb = Vec::new();
    frames_bomb.extend_from_slice(&MAGIC);
    frames_bomb.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    frames_bomb.extend_from_slice(&build_section(SECTION_TAG_HEADER, &hdr));
    frames_bomb.extend_from_slice(&build_section(SECTION_TAG_CHECKPOINTS, &cp_sec_payload));
    let mut frames_tiny = Vec::new();
    frames_tiny.extend_from_slice(&0u32.to_le_bytes());
    frames_tiny.extend_from_slice(&0u32.to_le_bytes());
    frames_tiny.extend_from_slice(&1000u32.to_le_bytes());
    frames_bomb.extend_from_slice(&build_section(SECTION_TAG_FRAMES, &frames_tiny));
    assert!(matches!(
        Replay::load(&frames_bomb, &reg),
        Err(ReplayError::UnexpectedEof { .. })
    ));

    // Camera & TimeRemap caps
    let mut bad_cam = valid.clone();
    bad_cam.extend_from_slice(&build_section(
        SECTION_TAG_CAMERA_TRACK,
        &((MAX_CAMERA_KEYFRAMES as u32) + 1).to_le_bytes(),
    ));
    assert_eq!(
        Replay::load(&bad_cam, &reg).unwrap_err(),
        ReplayError::TooManyCameraKeyframes {
            count: MAX_CAMERA_KEYFRAMES + 1,
            max: MAX_CAMERA_KEYFRAMES
        }
    );

    let mut bad_remap = valid.clone();
    bad_remap.extend_from_slice(&build_section(
        SECTION_TAG_TIME_REMAP,
        &((MAX_TIME_REMAP_POINTS as u32) + 1).to_le_bytes(),
    ));
    assert_eq!(
        Replay::load(&bad_remap, &reg).unwrap_err(),
        ReplayError::TooManyTimeRemapPoints {
            count: MAX_TIME_REMAP_POINTS + 1,
            max: MAX_TIME_REMAP_POINTS
        }
    );

    // Pin constants
    assert_eq!(MAX_FILE_BYTES, 512 * 1024 * 1024);
    assert_eq!(MAX_FRAMES, 2_000_000);
    assert_eq!(MAX_EDITS_PER_FRAME, 65_536);
    assert_eq!(MAX_ENTITIES_PER_FRAME, 4_096);
    assert_eq!(MAX_CHECKPOINTS, 4_096);
}

#[test]
fn fuzz_10000_mutations_no_panics() {
    let reg = Registry::builtin();
    let world = make_base_world(&reg);
    let p = PlayerFrame {
        feet: [1.0, 2.0, 3.0],
        yaw: 0.2,
        pitch: -0.1,
        fly: false,
        selected_slot: 0,
        health: 20.0,
    };
    let meta = SaveMetadata {
        seed: 42,
        day_ticks: 10,
        game_tick: 0,
        player: make_player_save(&p),
    };
    let cp = save_world(&world, &reg, &meta, &[], &[]).unwrap();
    let mut rec = Recorder::new(600);
    rec.push_checkpoint(0, cp).unwrap();
    rec.push_frame(ReplayFrame {
        tick: 0,
        day_ticks: 10,
        player: p.clone(),
        entities: vec![EntityFrame {
            id: 1,
            kind_key: "zc:pig".to_owned(),
            feet: [2.0, 2.0, 2.0],
            yaw: 0.0,
            health: 10.0,
            hurt_flash: 3,
        }],
        edits: vec![BlockEditFrame {
            pos: BlockPos::new(1, 2, 1),
            new_state_key: "zc:stone".to_owned(),
        }],
    })
    .unwrap();
    let seed_bytes = rec.finish().unwrap();

    // Deterministic SplitMix64 PRNG
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut next_u64 = || {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };

    for iter in 0..10_000usize {
        let mode = next_u64() % 5;
        let mut buf = if mode == 4 {
            let len = (next_u64() as usize) % 256;
            let mut b = Vec::with_capacity(len);
            for _ in 0..len {
                b.push((next_u64() & 0xFF) as u8);
            }
            b
        } else {
            seed_bytes.clone()
        };

        match mode {
            0 if !buf.is_empty() => {
                // Flip 1..=4 bits
                let flips = ((next_u64() % 4) + 1) as usize;
                for _ in 0..flips {
                    let idx = (next_u64() as usize) % buf.len();
                    let bit = 1u8 << (next_u64() % 8);
                    buf[idx] ^= bit;
                }
            }
            1 if !buf.is_empty() => {
                // Truncate at random offset
                let cut = (next_u64() as usize) % buf.len();
                buf.truncate(cut);
            }
            2 if buf.len() > 24 => {
                // Overwrite a 4-byte or 8-byte word with extreme boundary values
                let idx = (next_u64() as usize) % (buf.len() - 8);
                let extreme = match next_u64() % 4 {
                    0 => u64::MAX,
                    1 => 0,
                    2 => 0x7FF8_0000_0000_0000, // NaN
                    _ => next_u64(),
                };
                buf[idx..idx + 8].copy_from_slice(&extreme.to_le_bytes());
            }
            3 => {
                // Append or insert random bytes
                let extra = ((next_u64() % 32) + 1) as usize;
                for _ in 0..extra {
                    buf.push((next_u64() & 0xFF) as u8);
                }
            }
            _ => {}
        }

        // Must never panic on load or seek.
        if let Ok(rep) = Replay::load(&buf, &reg) {
            let _ = rep.seek(0);
            let _ = rep.seek(rep.duration_ticks());
        }
        let _ = iter;
    }
}

#[test]
fn camera_spline_endpoints_catmull_rom_wraps_clamps_and_duplicates() {
    // Empty track
    let empty = CameraTrack::new();
    assert_eq!(empty.sample(0.0), None);
    assert_eq!(empty.sample(f64::NAN), None);

    // Single keyframe static (with out-of-range pitch/fov clamped)
    let mut single = CameraTrack::new();
    single
        .push(CameraKeyframe {
            tick: 10,
            pos: [1.0, 2.0, 3.0],
            yaw: 3.0 * PI,
            pitch: 5.0,
            roll: -3.0 * PI,
            fov_deg: 200.0,
        })
        .unwrap();
    let ps = single.sample(0.0).unwrap();
    assert_eq!(ps.pos, [1.0, 2.0, 3.0]);
    assert!((ps.pitch - FRAC_PI_2).abs() < 1e-12);
    assert!((ps.fov_deg - 110.0).abs() < 1e-12);
    assert_eq!(single.sample(500.0), Some(ps));
    assert_eq!(single.sample(f64::INFINITY), None);

    // Duplicate tick: last wins
    let mut dup = CameraTrack::new();
    dup.push(CameraKeyframe {
        tick: 10,
        pos: [1.0, 0.0, 0.0],
        yaw: 0.0,
        pitch: 0.0,
        roll: 0.0,
        fov_deg: 70.0,
    })
    .unwrap();
    dup.push(CameraKeyframe {
        tick: 10,
        pos: [9.0, 8.0, 7.0],
        yaw: 0.5,
        pitch: 0.1,
        roll: 0.0,
        fov_deg: 80.0,
    })
    .unwrap();
    assert_eq!(dup.len(), 1);
    assert_eq!(dup.sample(10.0).unwrap().pos, [9.0, 8.0, 7.0]);

    // 4-keyframe Catmull-Rom midpoint vs hand-computed (-P0 + 9*P1 + 9*P2 - P3) / 16
    let track = CameraTrack::from_keyframes(&[
        CameraKeyframe {
            tick: 0,
            pos: [0.0, 0.0, 0.0],
            yaw: 0.0,
            pitch: -2.0, // clamped to -PI/2
            roll: 0.0,
            fov_deg: 10.0, // clamped to 30.0
        },
        CameraKeyframe {
            tick: 10,
            pos: [10.0, 4.0, -2.0],
            yaw: 3.0,
            pitch: -1.0,
            roll: -3.0,
            fov_deg: 50.0,
        },
        CameraKeyframe {
            tick: 20,
            pos: [20.0, 12.0, 6.0],
            yaw: -3.0,
            pitch: 1.0,
            roll: 3.0,
            fov_deg: 90.0,
        },
        CameraKeyframe {
            tick: 30,
            pos: [30.0, 8.0, 14.0],
            yaw: 0.0,
            pitch: 2.0, // clamped to +PI/2
            roll: 0.0,
            fov_deg: 150.0, // clamped to 110.0
        },
    ])
    .unwrap();

    // Before first / after last holds endpoints
    assert_eq!(track.sample(-5.0).unwrap().pos, [0.0, 0.0, 0.0]);
    assert!((track.sample(-5.0).unwrap().pitch - (-FRAC_PI_2)).abs() < 1e-12);
    assert!((track.sample(-5.0).unwrap().fov_deg - 30.0).abs() < 1e-12);
    assert_eq!(track.sample(100.0).unwrap().pos, [30.0, 8.0, 14.0]);
    assert!((track.sample(100.0).unwrap().pitch - FRAC_PI_2).abs() < 1e-12);
    assert!((track.sample(100.0).unwrap().fov_deg - 110.0).abs() < 1e-12);

    // Midpoint of middle segment [10, 20] at tick 15.0 (u = 0.5):
    // Hand-computed: (-P0 + 9*P1 + 9*P2 - P3) / 16
    let expected_x = (-0.0 + 9.0 * 10.0 + 9.0 * 20.0 - 30.0) / 16.0; // 240 / 16 = 15.0
    let expected_y = (-0.0 + 9.0 * 4.0 + 9.0 * 12.0 - 8.0) / 16.0; // 136 / 16 = 8.5
    let expected_z = (-0.0 + 9.0 * (-2.0) + 9.0 * 6.0 - 14.0) / 16.0; // 22 / 16 = 1.375
    let mid = track.sample(15.0).unwrap();
    assert!((mid.pos[0] - expected_x).abs() < 1e-12);
    assert!((mid.pos[1] - expected_y).abs() < 1e-12);
    assert!((mid.pos[2] - expected_z).abs() < 1e-12);
    assert!((catmull_rom_f64(0.0, 4.0, 12.0, 8.0, 0.5) - 8.5).abs() < 1e-12);

    // Yaw wrap through +-PI: from 3.0 to -3.0, shortest delta is +(TAU - 6.0) ~ +0.283185...
    // Midpoint angle is 3.0 + 0.14159265... = +PI -> wrapped to -PI (abs == PI, NOT 0.0!).
    assert!(shortest_angle_delta(3.0, -3.0) > 0.0);
    assert!((mid.yaw.abs() - PI).abs() < 1e-12);

    // Roll wrap through +-PI: from -3.0 to +3.0, shortest delta is -(TAU - 6.0) ~ -0.283185...
    // Midpoint angle is -3.0 - 0.14159265... = -PI (abs == PI, NOT 0.0!).
    assert!(shortest_angle_delta(-3.0, 3.0) < 0.0);
    assert!((mid.roll.abs() - PI).abs() < 1e-12);

    // Linear pitch & FOV at midpoint
    assert!(mid.pitch.abs() < 1e-12);
    assert!((mid.fov_deg - 70.0).abs() < 1e-12);
}

#[test]
fn time_remap_identity_slow_mo_and_non_monotonic_rejected() {
    // Identity
    let id = TimeRemap::identity();
    assert!(id.is_empty());
    assert!((id.sample(0.0) - 0.0).abs() < 1e-12);
    assert!((id.sample(42.5) - 42.5).abs() < 1e-12);
    assert!((id.sample(-5.0) - 0.0).abs() < 1e-12);
    assert!((id.sample(f64::NAN) - 0.0).abs() < 1e-12);

    // 1.0x [0..100], 0.5x slow segment [100..300 -> 100..200], freeze [300..350 -> 200], 2.0x [350..400 -> 200..300]
    let remap = TimeRemap::new(vec![
        TimeRemapPoint {
            replay_tick: 0.0,
            source_tick: 0.0,
        },
        TimeRemapPoint {
            replay_tick: 100.0,
            source_tick: 100.0,
        },
        TimeRemapPoint {
            replay_tick: 300.0,
            source_tick: 200.0,
        },
        TimeRemapPoint {
            replay_tick: 350.0,
            source_tick: 200.0,
        },
        TimeRemapPoint {
            replay_tick: 400.0,
            source_tick: 300.0,
        },
    ])
    .unwrap();

    assert!((remap.sample(50.0) - 50.0).abs() < 1e-12);
    assert!((remap.sample(200.0) - 150.0).abs() < 1e-12);
    assert!((remap.sample(325.0) - 200.0).abs() < 1e-12);
    assert!((remap.sample(375.0) - 250.0).abs() < 1e-12);
    assert!((remap.sample(999.0) - 300.0).abs() < 1e-12);

    // Non-monotonic replay_tick (equal or decreasing) rejected
    assert_eq!(
        TimeRemap::new(vec![
            TimeRemapPoint {
                replay_tick: 10.0,
                source_tick: 10.0,
            },
            TimeRemapPoint {
                replay_tick: 10.0,
                source_tick: 20.0,
            },
        ]),
        Err(ReplayError::NonMonotonicTimeRemap { index: 1 })
    );
    assert_eq!(
        TimeRemap::new(vec![
            TimeRemapPoint {
                replay_tick: 20.0,
                source_tick: 10.0,
            },
            TimeRemapPoint {
                replay_tick: 10.0,
                source_tick: 20.0,
            },
        ]),
        Err(ReplayError::NonMonotonicTimeRemap { index: 1 })
    );

    // Backwards source_tick rejected
    assert_eq!(
        TimeRemap::new(vec![
            TimeRemapPoint {
                replay_tick: 0.0,
                source_tick: 50.0,
            },
            TimeRemapPoint {
                replay_tick: 100.0,
                source_tick: 49.0,
            },
        ]),
        Err(ReplayError::NonMonotonicTimeRemap { index: 1 })
    );

    // Negative / NaN rejected
    assert_eq!(
        TimeRemap::new(vec![TimeRemapPoint {
            replay_tick: -1.0,
            source_tick: 0.0,
        }]),
        Err(ReplayError::NegativeValue {
            field: "time_remap.replay_tick"
        })
    );
    assert_eq!(
        TimeRemap::new(vec![TimeRemapPoint {
            replay_tick: 0.0,
            source_tick: f64::NAN,
        }]),
        Err(ReplayError::NonFiniteFloat {
            field: "time_remap.source_tick"
        })
    );
}

#[test]
fn seek_frame_gap_across_checkpoint_uses_checkpoint_state_not_stale_frame() {
    let reg = Registry::builtin();
    let mut world = make_base_world(&reg);

    let p0 = PlayerFrame {
        feet: [0.0, 2.0, 0.0],
        yaw: 0.1,
        pitch: 0.0,
        fly: false,
        selected_slot: 0,
        health: 20.0,
    };
    let meta0 = SaveMetadata {
        seed: 77,
        day_ticks: 100,
        game_tick: 0,
        player: make_player_save(&p0),
    };
    let cp0 = save_world(
        &world,
        &reg,
        &meta0,
        &[],
        &[EntitySave {
            kind_key: "zc:pig".to_owned(),
            feet: [1.0, 2.0, 1.0],
            yaw: 0.0,
            health: 10.0,
        }],
    )
    .unwrap();

    let p5 = PlayerFrame {
        feet: [5.0, 2.0, 0.0],
        yaw: 0.5,
        pitch: -0.1,
        fly: true,
        selected_slot: 2,
        health: 15.0,
    };
    let e5 = vec![EntityFrame {
        id: 7,
        kind_key: "zc:pig".to_owned(),
        feet: [2.0, 2.0, 2.0],
        yaw: 0.2,
        health: 8.0,
        hurt_flash: 4,
    }];

    // Advance world for checkpoint at tick 600 (no frames between 6 and 609).
    let cp600_pos = BlockPos::new(3, 2, 3);
    world
        .set_block(cp600_pos, builtin::GLOWSTONE, &reg)
        .unwrap();
    let p600 = PlayerFrame {
        feet: [600.0, 2.0, 0.0],
        yaw: 1.2,
        pitch: 0.3,
        fly: false,
        selected_slot: 4,
        health: 19.0,
    };
    let meta600 = SaveMetadata {
        seed: 77,
        day_ticks: 700,
        game_tick: 600,
        player: make_player_save(&p600),
    };
    let cp600 = save_world(
        &world,
        &reg,
        &meta600,
        &[],
        &[EntitySave {
            kind_key: "zc:zombie".to_owned(),
            feet: [601.0, 2.0, 0.0],
            yaw: -0.5,
            health: 20.0,
        }],
    )
    .unwrap();

    let p610 = PlayerFrame {
        feet: [610.0, 2.0, 0.0],
        yaw: 1.5,
        pitch: 0.0,
        fly: false,
        selected_slot: 5,
        health: 17.0,
    };
    let e610 = vec![EntityFrame {
        id: 9,
        kind_key: "zc:zombie".to_owned(),
        feet: [611.0, 2.0, 0.0],
        yaw: -0.4,
        health: 16.0,
        hurt_flash: 2,
    }];

    let mut rec = Recorder::new(600);
    rec.push_checkpoint(0, cp0).unwrap();
    rec.push_frame(ReplayFrame {
        tick: 5,
        day_ticks: 105,
        player: p5.clone(),
        entities: e5.clone(),
        edits: Vec::new(),
    })
    .unwrap();
    rec.push_checkpoint(600, cp600).unwrap();
    rec.push_frame(ReplayFrame {
        tick: 610,
        day_ticks: 710,
        player: p610.clone(),
        entities: e610.clone(),
        edits: Vec::new(),
    })
    .unwrap();

    let bytes = rec.finish().unwrap();
    let replay = Replay::load(&bytes, &reg).unwrap();

    // Tick 599 uses frame 5 (latest in [0, 599]).
    let s599 = replay.seek(599).unwrap();
    assert_eq!(s599.player, p5);
    assert_eq!(s599.entities, e5);
    assert_eq!(s599.day_ticks, 105);

    // Tick 600 and tick 605 MUST fall back to checkpoint 600, NOT stale frame 5!
    for t in [600u64, 605u64] {
        let st = replay.seek(t).unwrap();
        assert_eq!(st.tick, t);
        assert_eq!(st.world.get_block(cp600_pos), builtin::GLOWSTONE);
        assert_eq!(st.player, p600, "stale player at tick {t}");
        assert_eq!(st.day_ticks, 700, "stale day_ticks at tick {t}");
        assert_eq!(st.entities.len(), 1);
        assert_eq!(st.entities[0].id, 1);
        assert_eq!(st.entities[0].kind_key, "zc:zombie");
    }

    // Tick 610 uses frame 610 (in [600, 610]).
    let s610 = replay.seek(610).unwrap();
    assert_eq!(s610.player, p610);
    assert_eq!(s610.entities, e610);
    assert_eq!(s610.day_ticks, 710);
}

#[test]
fn seek_excludes_edits_at_checkpoint_tick_but_uses_frame_player_and_entities() {
    let reg = Registry::builtin();
    let world = make_base_world(&reg);
    let p0 = PlayerFrame {
        feet: [0.0, 2.0, 0.0],
        yaw: 0.0,
        pitch: 0.0,
        fly: false,
        selected_slot: 0,
        health: 20.0,
    };
    let meta0 = SaveMetadata {
        seed: 1,
        day_ticks: 10,
        game_tick: 0,
        player: make_player_save(&p0),
    };
    let cp0 = save_world(&world, &reg, &meta0, &[], &[]).unwrap();

    let p0_frame = PlayerFrame {
        feet: [1.0, 2.0, 1.0],
        yaw: 0.25,
        pitch: 0.0,
        fly: true,
        selected_slot: 3,
        health: 18.0,
    };
    let pos = BlockPos::new(1, 2, 1);
    let mut rec = Recorder::new(600);
    rec.push_checkpoint(0, cp0).unwrap();
    rec.push_frame(ReplayFrame {
        tick: 0,
        day_ticks: 10,
        player: p0_frame.clone(),
        entities: vec![EntityFrame {
            id: 42,
            kind_key: "zc:pig".to_owned(),
            feet: [2.0, 2.0, 2.0],
            yaw: 0.0,
            health: 10.0,
            hurt_flash: 5,
        }],
        // Edit at checkpoint tick 0 MUST NOT be applied on seek(0).
        edits: vec![BlockEditFrame {
            pos,
            new_state_key: "zc:glowstone".to_owned(),
        }],
    })
    .unwrap();

    let bytes = rec.finish().unwrap();
    let replay = Replay::load(&bytes, &reg).unwrap();
    let st = replay.seek(0).unwrap();
    assert_eq!(st.world.get_block(pos), builtin::AIR);
    assert_eq!(st.player, p0_frame);
    assert_eq!(st.entities.len(), 1);
    assert_eq!(st.entities[0].id, 42);
    assert_eq!(st.entities[0].hurt_flash, 5);
}

#[test]
fn hostile_checkpoint_seek_time_bomb_rejected_at_load() {
    let reg = Registry::builtin();
    let world = make_base_world(&reg);
    let p = PlayerFrame {
        feet: [0.0, 2.0, 0.0],
        yaw: 0.0,
        pitch: 0.0,
        fly: false,
        selected_slot: 0,
        health: 20.0,
    };
    let meta = SaveMetadata {
        seed: 1,
        day_ticks: 0,
        game_tick: 0,
        player: make_player_save(&p),
    };
    let valid_cp = save_world(&world, &reg, &meta, &[], &[]).unwrap();

    // Parse valid_cp's sections and corrupt CHUNKS with garbage after chunk_count=1
    // (still >= MIN_CHUNK_BYTES = 24 bytes so zc_save::inspect_header passes!).
    let mut hostile_cp = Vec::new();
    hostile_cp.extend_from_slice(&zc_save::MAGIC);
    hostile_cp.extend_from_slice(&zc_save::FORMAT_VERSION.to_le_bytes());

    let mut pos = 12usize;
    while pos < valid_cp.len() {
        let tag = u32::from_le_bytes(valid_cp[pos..pos + 4].try_into().unwrap());
        let len = u64::from_le_bytes(valid_cp[pos + 4..pos + 12].try_into().unwrap()) as usize;
        let payload = &valid_cp[pos + 12..pos + 12 + len];
        pos += 16 + len;

        if tag == zc_save::SECTION_TAG_CHUNKS {
            // chunk_count = 1, chunk (0,0), 16 empty flags where section 0 is non-empty (0),
            // palette_len = 0 -> EmptyPalette! Passes inspect_header, fails load_world.
            let mut bad_chunks = Vec::new();
            bad_chunks.extend_from_slice(&1u32.to_le_bytes());
            bad_chunks.extend_from_slice(&0i32.to_le_bytes());
            bad_chunks.extend_from_slice(&0i32.to_le_bytes());
            bad_chunks.push(0u8); // section 0 non-empty
            bad_chunks.extend_from_slice(&0u32.to_le_bytes()); // empty palette!
            bad_chunks.extend_from_slice(&[1u8; 15]); // sections 1..16 empty
            hostile_cp.extend_from_slice(&build_section(tag, &bad_chunks));
        } else {
            hostile_cp.extend_from_slice(&build_section(tag, payload));
        }
    }

    // Confirm inspect_header alone would have passed this bomb!
    assert!(zc_save::inspect_header(&hostile_cp).is_ok());

    // Build a valid ZCREP001 wrapping hostile_cp.
    let mut replay_bytes = Vec::new();
    replay_bytes.extend_from_slice(&MAGIC);
    replay_bytes.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    let mut hdr = Vec::new();
    hdr.extend_from_slice(&600u64.to_le_bytes());
    hdr.extend_from_slice(&0u64.to_le_bytes());
    replay_bytes.extend_from_slice(&build_section(SECTION_TAG_HEADER, &hdr));

    let mut cp_sec = Vec::new();
    cp_sec.extend_from_slice(&1u32.to_le_bytes());
    cp_sec.extend_from_slice(&0u64.to_le_bytes());
    cp_sec.extend_from_slice(&(hostile_cp.len() as u64).to_le_bytes());
    cp_sec.extend_from_slice(&hostile_cp);
    replay_bytes.extend_from_slice(&build_section(SECTION_TAG_CHECKPOINTS, &cp_sec));
    replay_bytes.extend_from_slice(&build_section(SECTION_TAG_FRAMES, &[0u8; 12]));

    assert!(matches!(
        Replay::load(&replay_bytes, &reg),
        Err(ReplayError::CheckpointSaveError {
            tick: 0,
            source: zc_save::SaveError::EmptyPalette
        })
    ));
}

#[test]
fn load_with_smaller_registry_rejected_at_load_for_checkpoint_blocks() {
    let full_reg = Registry::builtin();
    let world = make_base_world(&full_reg);
    let p = PlayerFrame {
        feet: [0.0, 2.0, 0.0],
        yaw: 0.0,
        pitch: 0.0,
        fly: false,
        selected_slot: 0,
        health: 20.0,
    };
    let meta = SaveMetadata {
        seed: 1,
        day_ticks: 0,
        game_tick: 0,
        player: make_player_save(&p),
    };
    let cp = save_world(&world, &full_reg, &meta, &[], &[]).unwrap();
    let mut rec = Recorder::new(600);
    rec.push_checkpoint(0, cp).unwrap();
    let bytes = rec.finish().unwrap();

    // Air-only registry lacks zc:stone / zc:grass_block present in checkpoint 0.
    let small_reg = Registry::builder().build();
    assert!(matches!(
        Replay::load(&bytes, &small_reg),
        Err(ReplayError::CheckpointSaveError {
            tick: 0,
            source: zc_save::SaveError::UnknownBlockKey { .. }
        })
    ));
}

#[test]
fn recorder_push_checkpoint_rejects_invalid_save_bytes() {
    let mut rec = Recorder::new(600);
    assert_eq!(
        rec.push_checkpoint(0, Vec::new()),
        Err(ReplayError::EmptyCheckpointPayload { tick: 0 })
    );
    assert!(matches!(
        rec.push_checkpoint(0, vec![0xDE, 0xAD, 0xBE, 0xEF]),
        Err(ReplayError::CheckpointSaveError { tick: 0, .. })
    ));
}

#[test]
fn camera_wrap_angle_half_open_and_extreme_values() {
    // Regression: (-PI - 1e-16) previously wrapped to +PI due to rem_euclid rounding up to TAU.
    for angle in [-PI - 1e-16, -PI - 1e-17, -PI, PI, 3.0 * PI, -3.0 * PI] {
        let w = wrap_angle_rad(angle);
        assert!(
            (-PI..PI).contains(&w),
            "wrap_angle_rad({angle}) = {w} outside [-pi, pi)"
        );
    }
    assert!(!wrap_angle_rad(-0.0).is_sign_negative());
    assert_eq!(wrap_angle_rad(f64::NAN), 0.0);
    assert_eq!(wrap_angle_rad(f64::INFINITY), 0.0);
    assert_eq!(wrap_angle_rad(f64::NEG_INFINITY), 0.0);

    // Extreme angle delta must not overflow to NaN.
    let d = shortest_angle_delta(-1e308, 1e308);
    assert!(d.is_finite() && (-PI..PI).contains(&d));
    assert_eq!(shortest_angle_delta(f64::NAN, 1.0), 0.0);

    // Catmull-Rom exact endpoints even with extreme finite values.
    assert_eq!(catmull_rom_f64(1e308, 42.0, 99.0, -1e308, 0.0), 42.0);
    assert_eq!(catmull_rom_f64(1e308, 42.0, 99.0, -1e308, 1.0), 99.0);

    // Track with huge finite yaw/roll stays finite and within [-pi, pi).
    let track = CameraTrack::from_keyframes(&[
        CameraKeyframe {
            tick: 0,
            pos: [0.0, 0.0, 0.0],
            yaw: -1e308,
            pitch: 0.0,
            roll: 1e308,
            fov_deg: 70.0,
        },
        CameraKeyframe {
            tick: 10,
            pos: [10.0, 0.0, 0.0],
            yaw: 1e308,
            pitch: 0.0,
            roll: -1e308,
            fov_deg: 70.0,
        },
    ])
    .unwrap();
    let mid = track.sample(5.0).unwrap();
    assert!(mid.yaw.is_finite() && (-PI..PI).contains(&mid.yaw));
    assert!(mid.roll.is_finite() && (-PI..PI).contains(&mid.roll));

    // Non-finite keyframe fields rejected.
    let mut t = CameraTrack::new();
    assert_eq!(
        t.push(CameraKeyframe {
            tick: 0,
            pos: [f64::NAN, 0.0, 0.0],
            yaw: 0.0,
            pitch: 0.0,
            roll: 0.0,
            fov_deg: 70.0,
        }),
        Err(ReplayError::NonFiniteFloat {
            field: "camera.pos"
        })
    );
}

#[test]
fn time_remap_negative_zero_and_fp_monotonicity() {
    let id = TimeRemap::identity();
    let z = id.sample(-0.0);
    assert_eq!(z, 0.0);
    assert!(!z.is_sign_negative());
    assert_eq!(id.sample(f64::INFINITY), 0.0);
    assert_eq!(id.sample(f64::NEG_INFINITY), 0.0);

    let remap = TimeRemap::new(vec![
        TimeRemapPoint {
            replay_tick: 0.0,
            source_tick: 0.0,
        },
        TimeRemapPoint {
            replay_tick: 3.0,
            source_tick: 7.0,
        },
        TimeRemapPoint {
            replay_tick: 10.0,
            source_tick: 7.0,
        },
        TimeRemapPoint {
            replay_tick: 100.0,
            source_tick: 1e12,
        },
    ])
    .unwrap();

    let mut prev = 0.0f64;
    for i in 0..=1000 {
        let t = f64::from(i) * 0.11;
        let s = remap.sample(t);
        assert!(s.is_finite(), "non-finite sample at {t}");
        assert!(s >= prev, "non-monotonic sample: {s} < {prev} at t={t}");
        prev = s;
    }
}

#[test]
fn parser_reordered_sections_empty_optionals_and_field_rejections() {
    let reg = Registry::builtin();
    let world = make_base_world(&reg);
    let p = PlayerFrame {
        feet: [0.0, 2.0, 0.0],
        yaw: 0.0,
        pitch: 0.0,
        fly: false,
        selected_slot: 0,
        health: 20.0,
    };
    let meta = SaveMetadata {
        seed: 1,
        day_ticks: 0,
        game_tick: 0,
        player: make_player_save(&p),
    };
    let cp = save_world(&world, &reg, &meta, &[], &[]).unwrap();

    // 1. Reordered sections (FRAMES, CHECKPOINTS, HEADER) + explicit empty optional sections
    let mut hdr = Vec::new();
    hdr.extend_from_slice(&600u64.to_le_bytes());
    hdr.extend_from_slice(&0u64.to_le_bytes());
    let mut cp_sec = Vec::new();
    cp_sec.extend_from_slice(&1u32.to_le_bytes());
    cp_sec.extend_from_slice(&0u64.to_le_bytes());
    cp_sec.extend_from_slice(&(cp.len() as u64).to_le_bytes());
    cp_sec.extend_from_slice(&cp);

    let mut reordered = Vec::new();
    reordered.extend_from_slice(&MAGIC);
    reordered.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    reordered.extend_from_slice(&build_section(SECTION_TAG_FRAMES, &[0u8; 12]));
    reordered.extend_from_slice(&build_section(SECTION_TAG_CHECKPOINTS, &cp_sec));
    reordered.extend_from_slice(&build_section(SECTION_TAG_HEADER, &hdr));
    reordered.extend_from_slice(&build_section(
        SECTION_TAG_CAMERA_TRACK,
        &0u32.to_le_bytes(),
    ));
    reordered.extend_from_slice(&build_section(SECTION_TAG_TIME_REMAP, &0u32.to_le_bytes()));

    let rep = Replay::load(&reordered, &reg).unwrap();
    assert_eq!(rep.camera_track().map(CameraTrack::len), Some(0));
    assert_eq!(rep.time_remap().map(TimeRemap::len), Some(0));

    // 2. Recorder field rejections: NaN health, negative health, invalid slot, duplicate entity ID, bad key
    let mut rec = Recorder::new(600);
    rec.push_checkpoint(0, cp).unwrap();

    let mut bad_p = p.clone();
    bad_p.health = f32::NAN;
    assert_eq!(
        rec.push_frame(ReplayFrame {
            tick: 1,
            day_ticks: 1,
            player: bad_p,
            entities: Vec::new(),
            edits: Vec::new(),
        }),
        Err(ReplayError::NonFiniteFloat {
            field: "player.health"
        })
    );

    let mut neg_p = p.clone();
    neg_p.health = -0.1;
    assert_eq!(
        rec.push_frame(ReplayFrame {
            tick: 1,
            day_ticks: 1,
            player: neg_p,
            entities: Vec::new(),
            edits: Vec::new(),
        }),
        Err(ReplayError::NegativeValue {
            field: "player.health"
        })
    );

    let mut bad_slot = p.clone();
    bad_slot.selected_slot = 9;
    assert_eq!(
        rec.push_frame(ReplayFrame {
            tick: 1,
            day_ticks: 1,
            player: bad_slot,
            entities: Vec::new(),
            edits: Vec::new(),
        }),
        Err(ReplayError::InvalidSelectedSlot { slot: 9 })
    );

    assert_eq!(
        rec.push_frame(ReplayFrame {
            tick: 1,
            day_ticks: 1,
            player: p.clone(),
            entities: vec![
                EntityFrame {
                    id: 5,
                    kind_key: "zc:pig".to_owned(),
                    feet: [0.0, 2.0, 0.0],
                    yaw: 0.0,
                    health: 10.0,
                    hurt_flash: 0,
                },
                EntityFrame {
                    id: 5,
                    kind_key: "zc:pig".to_owned(),
                    feet: [1.0, 2.0, 0.0],
                    yaw: 0.0,
                    health: 10.0,
                    hurt_flash: 0,
                },
            ],
            edits: Vec::new(),
        }),
        Err(ReplayError::EntitiesNotSorted {
            previous_id: 5,
            got_id: 5
        })
    );

    assert_eq!(
        rec.push_frame(ReplayFrame {
            tick: 1,
            day_ticks: 1,
            player: p,
            entities: Vec::new(),
            edits: vec![BlockEditFrame {
                pos: BlockPos::new(0, 2, 0),
                new_state_key: "ZC:Stone".to_owned(),
            }],
        }),
        Err(ReplayError::InvalidKey {
            field: "edit.new_state_key",
            key: "ZC:Stone".to_owned(),
        })
    );

    // 3. Unused palette entry rejected on Replay::load
    let mut unused_pal = Vec::new();
    unused_pal.extend_from_slice(&MAGIC);
    unused_pal.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    unused_pal.extend_from_slice(&build_section(SECTION_TAG_HEADER, &hdr));
    unused_pal.extend_from_slice(&build_section(SECTION_TAG_CHECKPOINTS, &cp_sec));
    let mut frames_unused = Vec::new();
    frames_unused.extend_from_slice(&0u32.to_le_bytes()); // entity palette len 0
    frames_unused.extend_from_slice(&1u32.to_le_bytes()); // block palette len 1
    let key = b"zc:stone";
    frames_unused.extend_from_slice(&(key.len() as u32).to_le_bytes());
    frames_unused.extend_from_slice(key);
    frames_unused.extend_from_slice(&0u32.to_le_bytes()); // frame_count 0 -> palette entry 0 unused!
    unused_pal.extend_from_slice(&build_section(SECTION_TAG_FRAMES, &frames_unused));
    assert_eq!(
        Replay::load(&unused_pal, &reg).unwrap_err(),
        ReplayError::UnusedPaletteEntry {
            field: "block_key_palette",
            index: 0,
        }
    );
}
