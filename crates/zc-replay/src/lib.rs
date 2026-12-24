//! `zc-replay`: deterministic replay format (`ZCREP001` v1), recorder, exact seek,
//! Catmull-Rom cinematic camera spline, and piecewise-linear time remap for `ZaCraftntion`.
//!
//! # Example
//!
//! ```rust
//! use zc_registry::{builtin, BlockStateId, Registry};
//! use zc_replay::{
//!     BlockEditFrame, PlayerFrame, Recorder, Replay, ReplayFrame, DEFAULT_CHECKPOINT_INTERVAL,
//! };
//! use zc_save::{save_world, PlayerSave, SaveMetadata};
//! use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};
//!
//! let registry = Registry::builtin();
//! let mut world = World::new();
//! world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
//! world.set_block(BlockPos::new(0, 0, 0), builtin::STONE, &registry).unwrap();
//!
//! let meta = SaveMetadata {
//!     seed: 7,
//!     day_ticks: 100,
//!     game_tick: 0,
//!     player: PlayerSave {
//!         feet: [0.5, 1.0, 0.5],
//!         velocity: [0.0, 0.0, 0.0],
//!         yaw: 0.0,
//!         pitch: 0.0,
//!         fly: false,
//!         selected_slot: 0,
//!         hotbar: [BlockStateId::AIR; 9],
//!         health: 20.0,
//!     },
//! };
//!
//! let cp0 = save_world(&world, &registry, &meta, &[], &[]).unwrap();
//! let mut rec = Recorder::new(DEFAULT_CHECKPOINT_INTERVAL);
//! rec.push_checkpoint(0, cp0).unwrap();
//! rec.push_frame(ReplayFrame {
//!     tick: 0,
//!     day_ticks: 100,
//!     player: PlayerFrame::from_player_save(&meta.player),
//!     entities: Vec::new(),
//!     edits: Vec::new(),
//! }).unwrap();
//!
//! world.set_block(BlockPos::new(1, 0, 0), builtin::GLOWSTONE, &registry).unwrap();
//! rec.push_frame(ReplayFrame {
//!     tick: 1,
//!     day_ticks: 101,
//!     player: PlayerFrame::from_player_save(&meta.player),
//!     entities: Vec::new(),
//!     edits: vec![BlockEditFrame {
//!         pos: BlockPos::new(1, 0, 0),
//!         new_state_key: "zc:glowstone".to_owned(),
//!     }],
//! }).unwrap();
//!
//! let bytes = rec.finish().unwrap();
//! let replay = Replay::load(&bytes, &registry).unwrap();
//! let state = replay.seek(1).unwrap();
//! assert_eq!(state.world.world_hash(), world.world_hash());
//! assert_eq!(state.tick, 1);
//! ```

#![forbid(unsafe_code)]

mod camera;
mod codec;
mod crc32;
mod error;
mod recorder;
mod remap;
mod replay;
mod types;
mod varint;

pub use camera::{
    catmull_rom_f64, clamp_fov_deg, clamp_pitch, shortest_angle_delta, wrap_angle_rad,
    CameraKeyframe, CameraPose, CameraTrack, MAX_FOV_DEG, MAX_PITCH_RAD, MIN_FOV_DEG,
    MIN_PITCH_RAD,
};
pub use crc32::crc32_ieee;
pub use error::ReplayError;
pub use recorder::Recorder;
pub use remap::{TimeRemap, TimeRemapPoint};
pub use replay::Replay;
pub use types::{BlockEditFrame, EntityFrame, PlayerFrame, ReplayFrame, ReplayState};

/// File magic for `.zcrep` v1 replay streams (`"ZCREP001"`).
pub const MAGIC: [u8; 8] = *b"ZCREP001";
/// Current `.zcrep` binary format version.
pub const FORMAT_VERSION: u32 = 1;
/// Default checkpoint cadence in ticks (`600` ticks = 30 s at 20 TPS).
pub const DEFAULT_CHECKPOINT_INTERVAL: u64 = 600;
/// Number of player hotbar slots (`0..=8`), matching `zc-save` and `zc-sim`.
pub const HOTBAR_SLOTS: usize = zc_save::HOTBAR_SLOTS;

/// Required section tag: replay header (`checkpoint_interval`, `duration_ticks`).
pub const SECTION_TAG_HEADER: u32 = 1;
/// Required section tag: opaque `zc-save` checkpoints.
pub const SECTION_TAG_CHECKPOINTS: u32 = 2;
/// Required section tag: key palettes + per-tick delta frames.
pub const SECTION_TAG_FRAMES: u32 = 3;
/// Optional section tag: cinematic camera spline keyframes.
pub const SECTION_TAG_CAMERA_TRACK: u32 = 4;
/// Optional section tag: piecewise-linear time remap control points.
pub const SECTION_TAG_TIME_REMAP: u32 = 5;

/// Maximum `.zcrep` file size in bytes (512 MiB).
pub const MAX_FILE_BYTES: usize = 512 * 1024 * 1024;
/// Maximum single section payload size in bytes (512 MiB).
pub const MAX_SECTION_BYTES: u64 = 512 * 1024 * 1024;
/// Maximum total section frames (known + unknown) per replay file.
pub const MAX_SECTIONS: usize = 64;
/// Maximum number of delta frames per replay file.
pub const MAX_FRAMES: usize = 2_000_000;
/// Maximum number of block edits per delta frame.
pub const MAX_EDITS_PER_FRAME: usize = 65_536;
/// Maximum number of entities per delta frame.
pub const MAX_ENTITIES_PER_FRAME: usize = 4_096;
/// Maximum number of checkpoints per replay file.
pub const MAX_CHECKPOINTS: usize = 4_096;
/// Maximum byte length of any namespaced key string.
pub const MAX_KEY_LEN: usize = 256;
/// Maximum entries in the frames block-key palette.
pub const MAX_BLOCK_PALETTE: usize = 65_536;
/// Maximum entries in the frames entity-kind palette.
pub const MAX_ENTITY_KIND_PALETTE: usize = 4_096;
/// Maximum camera keyframes in a `CameraTrack`.
pub const MAX_CAMERA_KEYFRAMES: usize = 65_536;
/// Maximum control points in a `TimeRemap`.
pub const MAX_TIME_REMAP_POINTS: usize = 65_536;
