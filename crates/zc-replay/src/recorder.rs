use crate::camera::CameraTrack;
use crate::codec::{encode_replay, CheckpointRecord};
use crate::error::ReplayError;
use crate::remap::TimeRemap;
use crate::types::{validate_replay_frame, ReplayFrame};
use crate::{MAX_CHECKPOINTS, MAX_FRAMES, MAX_SECTION_BYTES, SECTION_TAG_CHECKPOINTS};

/// Deterministic replay recorder producing `ZCREP001` v1 byte streams.
///
/// Enforces:
/// - `checkpoint_interval >= 1` (checked on `finish()`),
/// - required checkpoint at tick `0`,
/// - strictly monotonic checkpoint ticks and frame ticks (frame tick gaps allowed),
/// - entities strictly sorted by ascending `id` within each frame,
/// - caller edit order preserved,
/// - all hostile-input caps and finite float validation.
#[derive(Clone, Debug)]
pub struct Recorder {
    checkpoint_interval: u64,
    checkpoints: Vec<CheckpointRecord>,
    frames: Vec<ReplayFrame>,
    camera_track: Option<CameraTrack>,
    time_remap: Option<TimeRemap>,
}

impl Recorder {
    /// Creates a new recorder with the given nominal `checkpoint_interval` (e.g. `600` ticks = 30 s).
    #[must_use]
    pub const fn new(checkpoint_interval: u64) -> Self {
        Self {
            checkpoint_interval,
            checkpoints: Vec::new(),
            frames: Vec::new(),
            camera_track: None,
            time_remap: None,
        }
    }

    /// Returns the configured checkpoint interval in ticks.
    #[must_use]
    pub const fn checkpoint_interval(&self) -> u64 {
        self.checkpoint_interval
    }

    /// Number of checkpoints recorded so far.
    #[must_use]
    pub fn checkpoint_count(&self) -> usize {
        self.checkpoints.len()
    }

    /// Number of delta frames recorded so far.
    #[must_use]
    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }

    /// Attaches an optional cinematic camera track to serialize as section `4`.
    pub fn set_camera_track(&mut self, track: CameraTrack) {
        self.camera_track = Some(track);
    }

    /// Attaches an optional piecewise-linear time remap curve to serialize as section `5`.
    pub fn set_time_remap(&mut self, remap: TimeRemap) {
        self.time_remap = Some(remap);
    }

    /// Records an opaque `zc-save` checkpoint payload at `tick`.
    ///
    /// The first checkpoint MUST be at `tick == 0`; subsequent checkpoints MUST have strictly
    /// increasing ticks.
    ///
    /// # Errors
    ///
    /// Returns `ReplayError::TooManyCheckpoints`, `ReplayError::MissingTickZeroCheckpoint`,
    /// `ReplayError::NonMonotonicCheckpointTick`, `ReplayError::EmptyCheckpointPayload`,
    /// `ReplayError::SectionTooLarge`, or `ReplayError::CheckpointSaveError`.
    pub fn push_checkpoint(&mut self, tick: u64, save_bytes: Vec<u8>) -> Result<(), ReplayError> {
        if self.checkpoints.len() >= MAX_CHECKPOINTS {
            return Err(ReplayError::TooManyCheckpoints {
                count: self.checkpoints.len() + 1,
                max: MAX_CHECKPOINTS,
            });
        }
        if let Some(last) = self.checkpoints.last() {
            if tick <= last.tick {
                return Err(ReplayError::NonMonotonicCheckpointTick {
                    previous: last.tick,
                    got: tick,
                });
            }
        } else if tick != 0 {
            return Err(ReplayError::MissingTickZeroCheckpoint);
        }
        if save_bytes.is_empty() {
            return Err(ReplayError::EmptyCheckpointPayload { tick });
        }
        let len_u64 = save_bytes.len() as u64;
        if len_u64 > MAX_SECTION_BYTES {
            return Err(ReplayError::SectionTooLarge {
                tag: SECTION_TAG_CHECKPOINTS,
                length: len_u64,
                max: MAX_SECTION_BYTES,
            });
        }
        zc_save::inspect_header(&save_bytes)
            .map_err(|source| ReplayError::CheckpointSaveError { tick, source })?;
        self.checkpoints.push(CheckpointRecord { tick, save_bytes });
        Ok(())
    }

    /// Records a delta frame at `frame.tick`.
    ///
    /// Frame ticks MUST be strictly increasing; gaps between ticks are permitted.
    /// Entities MUST be strictly sorted by ascending `id`.
    ///
    /// # Errors
    ///
    /// Returns `ReplayError::TooManyFrames`, `ReplayError::NonMonotonicFrameTick`,
    /// `ReplayError::EntitiesNotSorted`, or field/cap validation errors.
    pub fn push_frame(&mut self, frame: ReplayFrame) -> Result<(), ReplayError> {
        if self.frames.len() >= MAX_FRAMES {
            return Err(ReplayError::TooManyFrames {
                count: self.frames.len() + 1,
                max: MAX_FRAMES,
            });
        }
        if let Some(last) = self.frames.last() {
            if frame.tick <= last.tick {
                return Err(ReplayError::NonMonotonicFrameTick {
                    previous: last.tick,
                    got: frame.tick,
                });
            }
        }
        let validated = validate_replay_frame(frame)?;
        self.frames.push(validated);
        Ok(())
    }

    /// Finalizes and encodes the replay into a deterministic `ZCREP001` v1 byte vector.
    ///
    /// # Errors
    ///
    /// Returns `ReplayError::InvalidCheckpointInterval`, `ReplayError::MissingTickZeroCheckpoint`,
    /// or size/palette cap errors.
    pub fn finish(self) -> Result<Vec<u8>, ReplayError> {
        encode_replay(
            self.checkpoint_interval,
            &self.checkpoints,
            &self.frames,
            self.camera_track.as_ref(),
            self.time_remap.as_ref(),
        )
    }
}
