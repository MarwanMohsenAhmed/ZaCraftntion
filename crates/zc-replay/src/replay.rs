use zc_registry::Registry;

use crate::camera::CameraTrack;
use crate::codec::{decode_replay, CheckpointRecord, CompactFrame};
use crate::error::ReplayError;
use crate::remap::TimeRemap;
use crate::types::{EntityFrame, PlayerFrame, ReplayState};

/// Loaded, validated `ZCREP001` v1 replay supporting exact random-access `seek(tick)`.
#[derive(Clone, Debug)]
pub struct Replay {
    registry: Registry,
    checkpoint_interval: u64,
    duration_ticks: u64,
    checkpoints: Vec<CheckpointRecord>,
    entity_kind_palette: Vec<String>,
    frames: Vec<CompactFrame>,
    camera_track: Option<CameraTrack>,
    time_remap: Option<TimeRemap>,
    unknown_section_count: usize,
}

impl Replay {
    /// Parses and validates a `ZCREP001` v1 byte slice against `registry`.
    ///
    /// Validates all section framing, IEEE CRC32 checksums, caps, monotonic ticks,
    /// complete `zc-save` checkpoint payloads against `registry`, and resolves every
    /// block edit registry key up front.
    ///
    /// # Errors
    ///
    /// Returns a typed `ReplayError` if framing, checksums, caps, monotonicity, checkpoint
    /// payloads, or registry key lookups fail.
    pub fn load(bytes: &[u8], registry: &Registry) -> Result<Self, ReplayError> {
        let decoded = decode_replay(bytes, registry)?;
        Ok(Self {
            registry: registry.clone(),
            checkpoint_interval: decoded.checkpoint_interval,
            duration_ticks: decoded.duration_ticks,
            checkpoints: decoded.checkpoints,
            entity_kind_palette: decoded.entity_kind_palette,
            frames: decoded.frames,
            camera_track: decoded.camera_track,
            time_remap: decoded.time_remap,
            unknown_section_count: decoded.unknown_section_count,
        })
    }

    /// Configured nominal checkpoint interval in ticks.
    #[must_use]
    pub const fn checkpoint_interval(&self) -> u64 {
        self.checkpoint_interval
    }

    /// Highest recorded tick across checkpoints and frames.
    #[must_use]
    pub const fn duration_ticks(&self) -> u64 {
        self.duration_ticks
    }

    /// Returns all checkpoint ticks in strictly ascending order (always starting with `0`).
    #[must_use]
    pub fn checkpoint_ticks(&self) -> Vec<u64> {
        self.checkpoints.iter().map(|c| c.tick).collect()
    }

    /// Number of delta frames in the replay.
    #[must_use]
    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }

    /// Optional cinematic camera track if section `4` was present.
    #[must_use]
    pub fn camera_track(&self) -> Option<&CameraTrack> {
        self.camera_track.as_ref()
    }

    /// Optional piecewise-linear time remap if section `5` was present.
    #[must_use]
    pub fn time_remap(&self) -> Option<&TimeRemap> {
        self.time_remap.as_ref()
    }

    /// Number of unknown forward-compatible sections skipped during `load`.
    #[must_use]
    pub const fn unknown_section_count(&self) -> usize {
        self.unknown_section_count
    }

    /// Reconstructs the exact world, player, entity, and time state at `tick`.
    ///
    /// Seek semantics:
    /// 1. Rejects `tick > self.duration_ticks()` with `ReplayError::TickOutOfRange`.
    /// 2. Selects the latest checkpoint `C` with `C.tick <= tick` and loads it via
    ///    `zc_save::load_world`.
    /// 3. Applies all block edits from frames in the half-open interval `(C.tick, tick]`
    ///    in ascending tick order and preserved caller edit order.
    /// 4. Takes `player`, `entities`, and `day_ticks` from the latest frame in `[C.tick, tick]`
    ///    (falling back to the checkpoint's `meta` and `entities` if no frame exists in `[C.tick, tick]`).
    ///
    /// # Errors
    ///
    /// Returns `ReplayError::TickOutOfRange`, `ReplayError::CheckpointSaveError`, or
    /// `ReplayError::WorldEditError`.
    pub fn seek(&self, tick: u64) -> Result<ReplayState, ReplayError> {
        if tick > self.duration_ticks {
            return Err(ReplayError::TickOutOfRange {
                tick,
                duration_ticks: self.duration_ticks,
            });
        }

        // Latest checkpoint with cp.tick <= tick (guaranteed to exist since cp[0].tick == 0).
        let cp_idx = self.checkpoints.partition_point(|c| c.tick <= tick) - 1;
        let cp = &self.checkpoints[cp_idx];

        let loaded = zc_save::load_world(&cp.save_bytes, &self.registry).map_err(|source| {
            ReplayError::CheckpointSaveError {
                tick: cp.tick,
                source,
            }
        })?;
        let mut world = loaded.world;
        let meta = loaded.meta;

        // Apply edits for frames with cp.tick < frame.tick <= tick.
        let start_frame = self.frames.partition_point(|f| f.tick <= cp.tick);
        let end_frame = self.frames.partition_point(|f| f.tick <= tick);

        for frame in &self.frames[start_frame..end_frame] {
            for edit in &frame.edits {
                world
                    .set_block(edit.pos, edit.state_id, &self.registry)
                    .map_err(|source| ReplayError::WorldEditError {
                        tick: frame.tick,
                        pos: edit.pos,
                        source,
                    })?;
            }
        }

        // Player, entities, and day_ticks come from the latest frame in [cp.tick, tick] (if any).
        let (player, entities, day_ticks) =
            if end_frame > 0 && self.frames[end_frame - 1].tick >= cp.tick {
                let latest = &self.frames[end_frame - 1];
                let mut ents = Vec::with_capacity(latest.entities.len());
                for e in &latest.entities {
                    ents.push(EntityFrame {
                        id: e.id,
                        kind_key: self.entity_kind_palette[e.kind_idx as usize].clone(),
                        feet: e.feet,
                        yaw: e.yaw,
                        health: e.health,
                        hurt_flash: e.hurt_flash,
                    });
                }
                (latest.player.clone(), ents, latest.day_ticks)
            } else {
                let mut ents = Vec::with_capacity(loaded.entities.len());
                for (idx, e) in loaded.entities.iter().enumerate() {
                    ents.push(EntityFrame {
                        id: (idx as u64) + 1,
                        kind_key: e.kind_key.clone(),
                        feet: e.feet,
                        yaw: e.yaw,
                        health: e.health,
                        hurt_flash: 0,
                    });
                }
                (
                    PlayerFrame::from_player_save(&meta.player),
                    ents,
                    meta.day_ticks,
                )
            };

        Ok(ReplayState {
            world,
            meta,
            player,
            entities,
            day_ticks,
            tick,
        })
    }
}
