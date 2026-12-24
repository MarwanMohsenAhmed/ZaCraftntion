use std::collections::{HashMap, HashSet};

use zc_registry::{BlockStateId, Registry};
use zc_world::BlockPos;

use crate::camera::{validate_camera_keyframe, CameraKeyframe, CameraTrack};
use crate::crc32::crc32_ieee;
use crate::error::ReplayError;
use crate::remap::{validate_remap_point, TimeRemap, TimeRemapPoint};
use crate::types::{canon_f32, canon_f64, validate_key, PlayerFrame, ReplayFrame};
use crate::varint;
use crate::{
    FORMAT_VERSION, HOTBAR_SLOTS, MAGIC, MAX_BLOCK_PALETTE, MAX_CAMERA_KEYFRAMES, MAX_CHECKPOINTS,
    MAX_EDITS_PER_FRAME, MAX_ENTITIES_PER_FRAME, MAX_ENTITY_KIND_PALETTE, MAX_FILE_BYTES,
    MAX_FRAMES, MAX_KEY_LEN, MAX_SECTIONS, MAX_SECTION_BYTES, MAX_TIME_REMAP_POINTS,
    SECTION_TAG_CAMERA_TRACK, SECTION_TAG_CHECKPOINTS, SECTION_TAG_FRAMES, SECTION_TAG_HEADER,
    SECTION_TAG_TIME_REMAP,
};

#[derive(Clone, Debug)]
pub(crate) struct CheckpointRecord {
    /// `tick`.
    pub tick: u64,
    /// `save_bytes`.
    pub save_bytes: Vec<u8>,
}

#[derive(Clone, Debug)]
pub(crate) struct CompactEntity {
    /// `id`.
    pub id: u64,
    /// `kind_idx`.
    pub kind_idx: u32,
    /// `feet`.
    pub feet: [f64; 3],
    /// `yaw`.
    pub yaw: f64,
    /// `health`.
    pub health: f32,
    /// `hurt_flash`.
    pub hurt_flash: u8,
}

#[derive(Copy, Clone, Debug)]
pub(crate) struct CompactEdit {
    /// `pos`.
    pub pos: BlockPos,
    /// `state_id`.
    pub state_id: BlockStateId,
}

#[derive(Clone, Debug)]
pub(crate) struct CompactFrame {
    /// `tick`.
    pub tick: u64,
    /// `day_ticks`.
    pub day_ticks: u64,
    /// `player`.
    pub player: PlayerFrame,
    /// `entities`.
    pub entities: Vec<CompactEntity>,
    /// `edits`.
    pub edits: Vec<CompactEdit>,
}

#[derive(Clone, Debug)]
pub(crate) struct DecodedReplay {
    /// `checkpoint_interval`.
    pub checkpoint_interval: u64,
    /// `duration_ticks`.
    pub duration_ticks: u64,
    /// `checkpoints`.
    pub checkpoints: Vec<CheckpointRecord>,
    /// `entity_kind_palette`.
    pub entity_kind_palette: Vec<String>,
    /// `frames`.
    pub frames: Vec<CompactFrame>,
    /// `camera_track`.
    pub camera_track: Option<CameraTrack>,
    /// `time_remap`.
    pub time_remap: Option<TimeRemap>,
    /// `unknown_section_count`.
    pub unknown_section_count: usize,
}

fn write_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn write_i32(out: &mut Vec<u8>, v: i32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn write_u64(out: &mut Vec<u8>, v: u64) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn write_f64(out: &mut Vec<u8>, v: f64) {
    let c = if v == 0.0 { 0.0 } else { v };
    out.extend_from_slice(&c.to_bits().to_le_bytes());
}

fn write_f32(out: &mut Vec<u8>, v: f32) {
    let c = if v == 0.0 { 0.0 } else { v };
    out.extend_from_slice(&c.to_bits().to_le_bytes());
}

fn write_str(out: &mut Vec<u8>, s: &str) -> Result<(), ReplayError> {
    let len = u32::try_from(s.len()).map_err(|_| ReplayError::StringTooLong {
        field: "key",
        len: s.len(),
        max: MAX_KEY_LEN,
    })?;
    write_u32(out, len);
    out.extend_from_slice(s.as_bytes());
    Ok(())
}

fn write_section(out: &mut Vec<u8>, tag: u32, payload: &[u8]) -> Result<(), ReplayError> {
    let len_u64 = payload.len() as u64;
    if len_u64 > MAX_SECTION_BYTES {
        return Err(ReplayError::SectionTooLarge {
            tag,
            length: len_u64,
            max: MAX_SECTION_BYTES,
        });
    }
    let start = out.len();
    write_u32(out, tag);
    write_u64(out, len_u64);
    out.extend_from_slice(payload);
    let crc = crc32_ieee(&out[start..]);
    write_u32(out, crc);
    Ok(())
}

#[allow(clippy::too_many_lines)]
pub(crate) fn encode_replay(
    checkpoint_interval: u64,
    checkpoints: &[CheckpointRecord],
    frames: &[ReplayFrame],
    camera_track: Option<&CameraTrack>,
    time_remap: Option<&TimeRemap>,
) -> Result<Vec<u8>, ReplayError> {
    if checkpoint_interval == 0 {
        return Err(ReplayError::InvalidCheckpointInterval);
    }
    if checkpoints.is_empty() || checkpoints[0].tick != 0 {
        return Err(ReplayError::MissingTickZeroCheckpoint);
    }
    if checkpoints.len() > MAX_CHECKPOINTS {
        return Err(ReplayError::TooManyCheckpoints {
            count: checkpoints.len(),
            max: MAX_CHECKPOINTS,
        });
    }
    if frames.len() > MAX_FRAMES {
        return Err(ReplayError::TooManyFrames {
            count: frames.len(),
            max: MAX_FRAMES,
        });
    }

    let last_cp_tick = checkpoints.last().map_or(0, |c| c.tick);
    let last_frame_tick = frames.last().map_or(0, |f| f.tick);
    let duration_ticks = last_cp_tick.max(last_frame_tick);

    let mut out = Vec::new();
    out.extend_from_slice(&MAGIC);
    write_u32(&mut out, FORMAT_VERSION);

    // Section 1: HEADER
    let mut header_buf = Vec::with_capacity(16);
    write_u64(&mut header_buf, checkpoint_interval);
    write_u64(&mut header_buf, duration_ticks);
    write_section(&mut out, SECTION_TAG_HEADER, &header_buf)?;

    // Section 2: CHECKPOINTS
    let mut cp_buf = Vec::new();
    let cp_count =
        u32::try_from(checkpoints.len()).map_err(|_| ReplayError::TooManyCheckpoints {
            count: checkpoints.len(),
            max: MAX_CHECKPOINTS,
        })?;
    write_u32(&mut cp_buf, cp_count);
    for cp in checkpoints {
        if cp.save_bytes.is_empty() {
            return Err(ReplayError::EmptyCheckpointPayload { tick: cp.tick });
        }
        let cp_len = cp.save_bytes.len() as u64;
        if cp_len > MAX_SECTION_BYTES {
            return Err(ReplayError::SectionTooLarge {
                tag: SECTION_TAG_CHECKPOINTS,
                length: cp_len,
                max: MAX_SECTION_BYTES,
            });
        }
        write_u64(&mut cp_buf, cp.tick);
        write_u64(&mut cp_buf, cp_len);
        cp_buf.extend_from_slice(&cp.save_bytes);
    }
    write_section(&mut out, SECTION_TAG_CHECKPOINTS, &cp_buf)?;

    // Section 3: FRAMES (with canonical first-occurrence palettes)
    let mut ent_palette: Vec<&str> = Vec::new();
    let mut ent_map: HashMap<&str, u32> = HashMap::new();
    let mut blk_palette: Vec<&str> = Vec::new();
    let mut blk_map: HashMap<&str, u32> = HashMap::new();

    for frame in frames {
        for ent in &frame.entities {
            if !ent_map.contains_key(ent.kind_key.as_str()) {
                if ent_palette.len() >= MAX_ENTITY_KIND_PALETTE {
                    return Err(ReplayError::TooManyPaletteEntries {
                        field: "entity_kind_palette",
                        count: ent_palette.len() + 1,
                        max: MAX_ENTITY_KIND_PALETTE,
                    });
                }
                let idx = u32::try_from(ent_palette.len()).map_err(|_| {
                    ReplayError::TooManyPaletteEntries {
                        field: "entity_kind_palette",
                        count: ent_palette.len() + 1,
                        max: MAX_ENTITY_KIND_PALETTE,
                    }
                })?;
                ent_palette.push(ent.kind_key.as_str());
                ent_map.insert(ent.kind_key.as_str(), idx);
            }
        }
        for edit in &frame.edits {
            if !blk_map.contains_key(edit.new_state_key.as_str()) {
                if blk_palette.len() >= MAX_BLOCK_PALETTE {
                    return Err(ReplayError::TooManyPaletteEntries {
                        field: "block_key_palette",
                        count: blk_palette.len() + 1,
                        max: MAX_BLOCK_PALETTE,
                    });
                }
                let idx = u32::try_from(blk_palette.len()).map_err(|_| {
                    ReplayError::TooManyPaletteEntries {
                        field: "block_key_palette",
                        count: blk_palette.len() + 1,
                        max: MAX_BLOCK_PALETTE,
                    }
                })?;
                blk_palette.push(edit.new_state_key.as_str());
                blk_map.insert(edit.new_state_key.as_str(), idx);
            }
        }
    }

    let mut frames_buf = Vec::new();
    let ent_pal_len =
        u32::try_from(ent_palette.len()).map_err(|_| ReplayError::TooManyPaletteEntries {
            field: "entity_kind_palette",
            count: ent_palette.len(),
            max: MAX_ENTITY_KIND_PALETTE,
        })?;
    write_u32(&mut frames_buf, ent_pal_len);
    for key in &ent_palette {
        write_str(&mut frames_buf, key)?;
    }

    let blk_pal_len =
        u32::try_from(blk_palette.len()).map_err(|_| ReplayError::TooManyPaletteEntries {
            field: "block_key_palette",
            count: blk_palette.len(),
            max: MAX_BLOCK_PALETTE,
        })?;
    write_u32(&mut frames_buf, blk_pal_len);
    for key in &blk_palette {
        write_str(&mut frames_buf, key)?;
    }

    let frame_count = u32::try_from(frames.len()).map_err(|_| ReplayError::TooManyFrames {
        count: frames.len(),
        max: MAX_FRAMES,
    })?;
    write_u32(&mut frames_buf, frame_count);

    for frame in frames {
        varint::encode_u64(frame.tick, &mut frames_buf);
        varint::encode_u64(frame.day_ticks, &mut frames_buf);

        for &c in &frame.player.feet {
            write_f64(&mut frames_buf, c);
        }
        write_f64(&mut frames_buf, frame.player.yaw);
        write_f64(&mut frames_buf, frame.player.pitch);
        frames_buf.push(u8::from(frame.player.fly));
        frames_buf.push(frame.player.selected_slot);
        write_f32(&mut frames_buf, frame.player.health);

        let ent_count = u32::try_from(frame.entities.len()).map_err(|_| {
            ReplayError::TooManyEntitiesInFrame {
                count: frame.entities.len(),
                max: MAX_ENTITIES_PER_FRAME,
            }
        })?;
        varint::encode_u32(ent_count, &mut frames_buf);
        for ent in &frame.entities {
            varint::encode_u64(ent.id, &mut frames_buf);
            let kind_idx = ent_map[ent.kind_key.as_str()];
            varint::encode_u32(kind_idx, &mut frames_buf);
            for &c in &ent.feet {
                write_f64(&mut frames_buf, c);
            }
            write_f64(&mut frames_buf, ent.yaw);
            write_f32(&mut frames_buf, ent.health);
            frames_buf.push(ent.hurt_flash);
        }

        let edit_count =
            u32::try_from(frame.edits.len()).map_err(|_| ReplayError::TooManyEditsInFrame {
                count: frame.edits.len(),
                max: MAX_EDITS_PER_FRAME,
            })?;
        varint::encode_u32(edit_count, &mut frames_buf);
        for edit in &frame.edits {
            write_i32(&mut frames_buf, edit.pos.x);
            write_i32(&mut frames_buf, edit.pos.y);
            write_i32(&mut frames_buf, edit.pos.z);
            let state_idx = blk_map[edit.new_state_key.as_str()];
            varint::encode_u32(state_idx, &mut frames_buf);
        }
    }
    write_section(&mut out, SECTION_TAG_FRAMES, &frames_buf)?;

    // Section 4: CAMERA_TRACK (optional)
    if let Some(track) = camera_track {
        if !track.is_empty() {
            let mut cam_buf = Vec::with_capacity(4 + track.len() * 64);
            let count =
                u32::try_from(track.len()).map_err(|_| ReplayError::TooManyCameraKeyframes {
                    count: track.len(),
                    max: MAX_CAMERA_KEYFRAMES,
                })?;
            write_u32(&mut cam_buf, count);
            for kf in track.keyframes() {
                write_u64(&mut cam_buf, kf.tick);
                for &c in &kf.pos {
                    write_f64(&mut cam_buf, c);
                }
                write_f64(&mut cam_buf, kf.yaw);
                write_f64(&mut cam_buf, kf.pitch);
                write_f64(&mut cam_buf, kf.roll);
                write_f64(&mut cam_buf, kf.fov_deg);
            }
            write_section(&mut out, SECTION_TAG_CAMERA_TRACK, &cam_buf)?;
        }
    }

    // Section 5: TIME_REMAP (optional)
    if let Some(remap) = time_remap {
        if !remap.is_empty() {
            let mut remap_buf = Vec::with_capacity(4 + remap.len() * 16);
            let count =
                u32::try_from(remap.len()).map_err(|_| ReplayError::TooManyTimeRemapPoints {
                    count: remap.len(),
                    max: MAX_TIME_REMAP_POINTS,
                })?;
            write_u32(&mut remap_buf, count);
            for pt in remap.points() {
                write_f64(&mut remap_buf, pt.replay_tick);
                write_f64(&mut remap_buf, pt.source_tick);
            }
            write_section(&mut out, SECTION_TAG_TIME_REMAP, &remap_buf)?;
        }
    }

    if out.len() > MAX_FILE_BYTES {
        return Err(ReplayError::FileTooLarge {
            size: out.len(),
            max: MAX_FILE_BYTES,
        });
    }

    Ok(out)
}

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.pos)
    }

    fn check_count_bytes(&self, count: usize, min_entry_bytes: usize) -> Result<(), ReplayError> {
        let needed = count
            .checked_mul(min_entry_bytes)
            .ok_or(ReplayError::UnexpectedEof {
                needed: usize::MAX,
                remaining: self.remaining(),
            })?;
        if needed > self.remaining() {
            return Err(ReplayError::UnexpectedEof {
                needed,
                remaining: self.remaining(),
            });
        }
        Ok(())
    }

    fn read_bytes(&mut self, n: usize) -> Result<&'a [u8], ReplayError> {
        let rem = self.remaining();
        if n > rem {
            return Err(ReplayError::UnexpectedEof {
                needed: n,
                remaining: rem,
            });
        }
        let slice = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(slice)
    }

    fn read_u8(&mut self) -> Result<u8, ReplayError> {
        Ok(self.read_bytes(1)?[0])
    }

    fn read_u32(&mut self) -> Result<u32, ReplayError> {
        let b = self.read_bytes(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_i32(&mut self) -> Result<i32, ReplayError> {
        let b = self.read_bytes(4)?;
        Ok(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_u64(&mut self) -> Result<u64, ReplayError> {
        let b = self.read_bytes(8)?;
        Ok(u64::from_le_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }

    fn read_f64(&mut self, field: &'static str) -> Result<f64, ReplayError> {
        let v = f64::from_bits(self.read_u64()?);
        canon_f64(v, field)
    }

    fn read_f32(&mut self, field: &'static str) -> Result<f32, ReplayError> {
        let v = f32::from_bits(self.read_u32()?);
        canon_f32(v, field)
    }

    fn read_bool(&mut self, field: &'static str) -> Result<bool, ReplayError> {
        match self.read_u8()? {
            0 => Ok(false),
            1 => Ok(true),
            v => Err(ReplayError::InvalidBool { field, value: v }),
        }
    }

    fn read_varint_u32(&mut self) -> Result<u32, ReplayError> {
        varint::decode_u32(self.data, &mut self.pos)
    }

    fn read_varint_u64(&mut self) -> Result<u64, ReplayError> {
        varint::decode_u64(self.data, &mut self.pos)
    }

    fn read_key(&mut self, field: &'static str) -> Result<&'a str, ReplayError> {
        let len = self.read_u32()? as usize;
        if len > MAX_KEY_LEN {
            return Err(ReplayError::StringTooLong {
                field,
                len,
                max: MAX_KEY_LEN,
            });
        }
        let bytes = self.read_bytes(len)?;
        let s = std::str::from_utf8(bytes).map_err(|_| ReplayError::InvalidUtf8 { field })?;
        validate_key(s, field)?;
        Ok(s)
    }
}

#[allow(clippy::too_many_lines)]
pub(crate) fn decode_replay(
    bytes: &[u8],
    registry: &Registry,
) -> Result<DecodedReplay, ReplayError> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(ReplayError::FileTooLarge {
            size: bytes.len(),
            max: MAX_FILE_BYTES,
        });
    }

    let mut r = Reader::new(bytes);
    let magic_slice = r.read_bytes(8)?;
    let mut magic = [0u8; 8];
    magic.copy_from_slice(magic_slice);
    if magic != MAGIC {
        return Err(ReplayError::InvalidMagic { found: magic });
    }
    let version = r.read_u32()?;
    if version != FORMAT_VERSION {
        return Err(ReplayError::UnsupportedVersion {
            found: version,
            expected: FORMAT_VERSION,
        });
    }

    let mut header_payload: Option<&[u8]> = None;
    let mut checkpoints_payload: Option<&[u8]> = None;
    let mut frames_payload: Option<&[u8]> = None;
    let mut camera_payload: Option<&[u8]> = None;
    let mut remap_payload: Option<&[u8]> = None;
    let mut unknown_section_count = 0usize;
    let mut total_sections = 0usize;

    while r.remaining() > 0 {
        if r.remaining() < 16 {
            if header_payload.is_some() && checkpoints_payload.is_some() && frames_payload.is_some()
            {
                return Err(ReplayError::TrailingData {
                    extra_bytes: r.remaining(),
                });
            }
            return Err(ReplayError::UnexpectedEof {
                needed: 16,
                remaining: r.remaining(),
            });
        }
        total_sections += 1;
        if total_sections > MAX_SECTIONS {
            return Err(ReplayError::TooManySections { max: MAX_SECTIONS });
        }

        let frame_start = r.pos;
        let tag = r.read_u32()?;
        let length = r.read_u64()?;
        if length > MAX_SECTION_BYTES {
            return Err(ReplayError::SectionTooLarge {
                tag,
                length,
                max: MAX_SECTION_BYTES,
            });
        }
        let len_usize =
            usize::try_from(length).map_err(|_| ReplayError::SectionLengthOutOfBounds {
                tag,
                length,
                remaining: r.remaining(),
            })?;
        if len_usize.checked_add(4).is_none_or(|n| n > r.remaining()) {
            return Err(ReplayError::SectionLengthOutOfBounds {
                tag,
                length,
                remaining: r.remaining(),
            });
        }
        let payload = r.read_bytes(len_usize)?;
        let crc_end = r.pos;
        let expected_crc = r.read_u32()?;
        let actual_crc = crc32_ieee(&bytes[frame_start..crc_end]);
        if actual_crc != expected_crc {
            return Err(ReplayError::CrcMismatch {
                tag,
                expected: expected_crc,
                actual: actual_crc,
            });
        }

        match tag {
            SECTION_TAG_HEADER => {
                if header_payload.replace(payload).is_some() {
                    return Err(ReplayError::DuplicateSection { tag });
                }
            }
            SECTION_TAG_CHECKPOINTS => {
                if checkpoints_payload.replace(payload).is_some() {
                    return Err(ReplayError::DuplicateSection { tag });
                }
            }
            SECTION_TAG_FRAMES => {
                if frames_payload.replace(payload).is_some() {
                    return Err(ReplayError::DuplicateSection { tag });
                }
            }
            SECTION_TAG_CAMERA_TRACK => {
                if camera_payload.replace(payload).is_some() {
                    return Err(ReplayError::DuplicateSection { tag });
                }
            }
            SECTION_TAG_TIME_REMAP => {
                if remap_payload.replace(payload).is_some() {
                    return Err(ReplayError::DuplicateSection { tag });
                }
            }
            _ => {
                unknown_section_count += 1;
            }
        }
    }

    let (checkpoint_interval, duration_ticks) =
        decode_header(header_payload.ok_or(ReplayError::MissingSection {
            tag: SECTION_TAG_HEADER,
        })?)?;
    let checkpoints = decode_checkpoints(
        checkpoints_payload.ok_or(ReplayError::MissingSection {
            tag: SECTION_TAG_CHECKPOINTS,
        })?,
        registry,
    )?;
    let (entity_kind_palette, frames) = decode_frames(
        frames_payload.ok_or(ReplayError::MissingSection {
            tag: SECTION_TAG_FRAMES,
        })?,
        registry,
    )?;

    let camera_track = match camera_payload {
        Some(p) => Some(decode_camera_track(p)?),
        None => None,
    };
    let time_remap = match remap_payload {
        Some(p) => Some(decode_time_remap(p)?),
        None => None,
    };

    let last_cp_tick = checkpoints.last().map_or(0, |c| c.tick);
    let last_frame_tick = frames.last().map_or(0, |f| f.tick);
    let computed_duration = last_cp_tick.max(last_frame_tick);
    if duration_ticks != computed_duration {
        return Err(ReplayError::DurationMismatch {
            header: duration_ticks,
            computed: computed_duration,
        });
    }

    Ok(DecodedReplay {
        checkpoint_interval,
        duration_ticks,
        checkpoints,
        entity_kind_palette,
        frames,
        camera_track,
        time_remap,
        unknown_section_count,
    })
}

fn decode_header(payload: &[u8]) -> Result<(u64, u64), ReplayError> {
    let mut r = Reader::new(payload);
    let checkpoint_interval = r.read_u64()?;
    if checkpoint_interval == 0 {
        return Err(ReplayError::InvalidCheckpointInterval);
    }
    let duration_ticks = r.read_u64()?;
    if r.remaining() != 0 {
        return Err(ReplayError::TrailingSectionData {
            tag: SECTION_TAG_HEADER,
            extra_bytes: r.remaining(),
        });
    }
    Ok((checkpoint_interval, duration_ticks))
}

fn decode_checkpoints(
    payload: &[u8],
    registry: &Registry,
) -> Result<Vec<CheckpointRecord>, ReplayError> {
    let mut r = Reader::new(payload);
    let count = r.read_u32()? as usize;
    if count == 0 {
        return Err(ReplayError::MissingTickZeroCheckpoint);
    }
    if count > MAX_CHECKPOINTS {
        return Err(ReplayError::TooManyCheckpoints {
            count,
            max: MAX_CHECKPOINTS,
        });
    }
    // Minimum per checkpoint: 8 (tick) + 8 (byte_len) + 1 (non-empty save payload) = 17 B.
    r.check_count_bytes(count, 17)?;
    let mut checkpoints = Vec::with_capacity(count.min(256));
    let mut prev_tick: Option<u64> = None;

    for i in 0..count {
        let tick = r.read_u64()?;
        if i == 0 && tick != 0 {
            return Err(ReplayError::MissingTickZeroCheckpoint);
        }
        if let Some(prev) = prev_tick {
            if tick <= prev {
                return Err(ReplayError::NonMonotonicCheckpointTick {
                    previous: prev,
                    got: tick,
                });
            }
        }
        prev_tick = Some(tick);

        let byte_len = r.read_u64()?;
        if byte_len == 0 {
            return Err(ReplayError::EmptyCheckpointPayload { tick });
        }
        if byte_len > MAX_SECTION_BYTES {
            return Err(ReplayError::SectionTooLarge {
                tag: SECTION_TAG_CHECKPOINTS,
                length: byte_len,
                max: MAX_SECTION_BYTES,
            });
        }
        let len_usize = usize::try_from(byte_len).map_err(|_| ReplayError::UnexpectedEof {
            needed: usize::MAX,
            remaining: r.remaining(),
        })?;
        let save_slice = r.read_bytes(len_usize)?;
        // Fully validate each checkpoint against `registry` up front (dropping the decoded
        // world immediately so peak RAM stays O(1 checkpoint)) to prevent seek-time bombs
        // and smaller-registry failures during playback or export.
        let _ = zc_save::load_world(save_slice, registry)
            .map_err(|source| ReplayError::CheckpointSaveError { tick, source })?;

        checkpoints.push(CheckpointRecord {
            tick,
            save_bytes: save_slice.to_vec(),
        });
    }

    if r.remaining() != 0 {
        return Err(ReplayError::TrailingSectionData {
            tag: SECTION_TAG_CHECKPOINTS,
            extra_bytes: r.remaining(),
        });
    }
    Ok(checkpoints)
}

#[allow(clippy::too_many_lines)]
fn decode_frames(
    payload: &[u8],
    registry: &Registry,
) -> Result<(Vec<String>, Vec<CompactFrame>), ReplayError> {
    let mut r = Reader::new(payload);

    // 1. Entity kind palette
    let ent_pal_len = r.read_u32()? as usize;
    if ent_pal_len > MAX_ENTITY_KIND_PALETTE {
        return Err(ReplayError::TooManyPaletteEntries {
            field: "entity_kind_palette",
            count: ent_pal_len,
            max: MAX_ENTITY_KIND_PALETTE,
        });
    }
    // Minimum key encoding: 4 (len) + 3 ("a:b") = 7 B.
    r.check_count_bytes(ent_pal_len, 7)?;
    let mut ent_palette = Vec::with_capacity(ent_pal_len.min(256));
    let mut ent_seen: HashSet<&str> = HashSet::with_capacity(ent_pal_len.min(256));
    for _ in 0..ent_pal_len {
        let key = r.read_key("entity_kind_palette")?;
        if !ent_seen.insert(key) {
            return Err(ReplayError::DuplicatePaletteEntry {
                field: "entity_kind_palette",
                key: key.to_owned(),
            });
        }
        ent_palette.push(key.to_owned());
    }
    let mut ent_used = vec![false; ent_pal_len];

    // 2. Block key palette (resolved to BlockStateId up front)
    let blk_pal_len = r.read_u32()? as usize;
    if blk_pal_len > MAX_BLOCK_PALETTE {
        return Err(ReplayError::TooManyPaletteEntries {
            field: "block_key_palette",
            count: blk_pal_len,
            max: MAX_BLOCK_PALETTE,
        });
    }
    r.check_count_bytes(blk_pal_len, 7)?;
    let mut blk_palette = Vec::with_capacity(blk_pal_len.min(256));
    let mut blk_seen: HashSet<&str> = HashSet::with_capacity(blk_pal_len.min(256));
    for _ in 0..blk_pal_len {
        let key = r.read_key("block_key_palette")?;
        if !blk_seen.insert(key) {
            return Err(ReplayError::DuplicatePaletteEntry {
                field: "block_key_palette",
                key: key.to_owned(),
            });
        }
        let state_id = registry
            .id_by_key(key)
            .ok_or_else(|| ReplayError::UnknownBlockKey {
                key: key.to_owned(),
            })?;
        blk_palette.push(state_id);
    }
    let mut blk_used = vec![false; blk_pal_len];

    // 3. Frames
    let frame_count = r.read_u32()? as usize;
    if frame_count > MAX_FRAMES {
        return Err(ReplayError::TooManyFrames {
            count: frame_count,
            max: MAX_FRAMES,
        });
    }
    // Minimum per frame: 1 (tick) + 1 (day_ticks) + 46 (player) + 1 (ent_count) + 1 (edit_count) = 50 B.
    r.check_count_bytes(frame_count, 50)?;
    let mut frames = Vec::with_capacity(frame_count.min(4096));
    let mut prev_tick: Option<u64> = None;

    for _ in 0..frame_count {
        let tick = r.read_varint_u64()?;
        if let Some(prev) = prev_tick {
            if tick <= prev {
                return Err(ReplayError::NonMonotonicFrameTick {
                    previous: prev,
                    got: tick,
                });
            }
        }
        prev_tick = Some(tick);

        let day_ticks = r.read_varint_u64()?;
        let feet = [
            r.read_f64("player.feet")?,
            r.read_f64("player.feet")?,
            r.read_f64("player.feet")?,
        ];
        let yaw = r.read_f64("player.yaw")?;
        let pitch = r.read_f64("player.pitch")?;
        let fly = r.read_bool("player.fly")?;
        let selected_slot = r.read_u8()?;
        if usize::from(selected_slot) >= HOTBAR_SLOTS {
            return Err(ReplayError::InvalidSelectedSlot {
                slot: selected_slot,
            });
        }
        let health = r.read_f32("player.health")?;
        if health < 0.0 {
            return Err(ReplayError::NegativeValue {
                field: "player.health",
            });
        }
        let player = PlayerFrame {
            feet,
            yaw,
            pitch,
            fly,
            selected_slot,
            health,
        };

        let ent_count = r.read_varint_u32()? as usize;
        if ent_count > MAX_ENTITIES_PER_FRAME {
            return Err(ReplayError::TooManyEntitiesInFrame {
                count: ent_count,
                max: MAX_ENTITIES_PER_FRAME,
            });
        }
        // Minimum per entity: 1 (id) + 1 (kind_idx) + 24 (feet) + 8 (yaw) + 4 (health) + 1 (hurt_flash) = 39 B.
        r.check_count_bytes(ent_count, 39)?;
        let mut entities = Vec::with_capacity(ent_count.min(256));
        let mut prev_ent_id: Option<u64> = None;
        for _ in 0..ent_count {
            let id = r.read_varint_u64()?;
            if let Some(prev_id) = prev_ent_id {
                if id <= prev_id {
                    return Err(ReplayError::EntitiesNotSorted {
                        previous_id: prev_id,
                        got_id: id,
                    });
                }
            }
            prev_ent_id = Some(id);

            let kind_idx = r.read_varint_u32()?;
            let kind_usize = kind_idx as usize;
            if kind_usize >= ent_pal_len {
                return Err(ReplayError::PaletteIndexOutOfBounds {
                    field: "entity_kind_palette",
                    index: kind_idx,
                    palette_len: ent_pal_len,
                });
            }
            ent_used[kind_usize] = true;

            let e_feet = [
                r.read_f64("entity.feet")?,
                r.read_f64("entity.feet")?,
                r.read_f64("entity.feet")?,
            ];
            let e_yaw = r.read_f64("entity.yaw")?;
            let e_health = r.read_f32("entity.health")?;
            if e_health < 0.0 {
                return Err(ReplayError::NegativeValue {
                    field: "entity.health",
                });
            }
            let hurt_flash = r.read_u8()?;
            entities.push(CompactEntity {
                id,
                kind_idx,
                feet: e_feet,
                yaw: e_yaw,
                health: e_health,
                hurt_flash,
            });
        }

        let edit_count = r.read_varint_u32()? as usize;
        if edit_count > MAX_EDITS_PER_FRAME {
            return Err(ReplayError::TooManyEditsInFrame {
                count: edit_count,
                max: MAX_EDITS_PER_FRAME,
            });
        }
        // Minimum per edit: 12 (pos) + 1 (state_idx) = 13 B.
        r.check_count_bytes(edit_count, 13)?;
        let mut edits = Vec::with_capacity(edit_count.min(256));
        for _ in 0..edit_count {
            let x = r.read_i32()?;
            let y = r.read_i32()?;
            let z = r.read_i32()?;
            let state_idx = r.read_varint_u32()?;
            let state_usize = state_idx as usize;
            if state_usize >= blk_pal_len {
                return Err(ReplayError::PaletteIndexOutOfBounds {
                    field: "block_key_palette",
                    index: state_idx,
                    palette_len: blk_pal_len,
                });
            }
            blk_used[state_usize] = true;
            edits.push(CompactEdit {
                pos: BlockPos::new(x, y, z),
                state_id: blk_palette[state_usize],
            });
        }

        frames.push(CompactFrame {
            tick,
            day_ticks,
            player,
            entities,
            edits,
        });
    }

    for (index, &used) in ent_used.iter().enumerate() {
        if !used {
            return Err(ReplayError::UnusedPaletteEntry {
                field: "entity_kind_palette",
                index,
            });
        }
    }
    for (index, &used) in blk_used.iter().enumerate() {
        if !used {
            return Err(ReplayError::UnusedPaletteEntry {
                field: "block_key_palette",
                index,
            });
        }
    }

    if r.remaining() != 0 {
        return Err(ReplayError::TrailingSectionData {
            tag: SECTION_TAG_FRAMES,
            extra_bytes: r.remaining(),
        });
    }

    Ok((ent_palette, frames))
}

fn decode_camera_track(payload: &[u8]) -> Result<CameraTrack, ReplayError> {
    let mut r = Reader::new(payload);
    let count = r.read_u32()? as usize;
    if count > MAX_CAMERA_KEYFRAMES {
        return Err(ReplayError::TooManyCameraKeyframes {
            count,
            max: MAX_CAMERA_KEYFRAMES,
        });
    }
    // Each keyframe is 8 + 24 + 8 + 8 + 8 + 8 = 64 bytes.
    r.check_count_bytes(count, 64)?;
    let mut track = CameraTrack::new();
    let mut prev_tick: Option<u64> = None;

    for _ in 0..count {
        let tick = r.read_u64()?;
        if let Some(prev) = prev_tick {
            if tick <= prev {
                return Err(ReplayError::NonMonotonicCameraTick {
                    previous: prev,
                    got: tick,
                });
            }
        }
        prev_tick = Some(tick);

        let kf = validate_camera_keyframe(CameraKeyframe {
            tick,
            pos: [
                r.read_f64("camera.pos")?,
                r.read_f64("camera.pos")?,
                r.read_f64("camera.pos")?,
            ],
            yaw: r.read_f64("camera.yaw")?,
            pitch: r.read_f64("camera.pitch")?,
            roll: r.read_f64("camera.roll")?,
            fov_deg: r.read_f64("camera.fov_deg")?,
        })?;
        track.push(kf)?;
    }

    if r.remaining() != 0 {
        return Err(ReplayError::TrailingSectionData {
            tag: SECTION_TAG_CAMERA_TRACK,
            extra_bytes: r.remaining(),
        });
    }

    Ok(track)
}

fn decode_time_remap(payload: &[u8]) -> Result<TimeRemap, ReplayError> {
    let mut r = Reader::new(payload);
    let count = r.read_u32()? as usize;
    if count > MAX_TIME_REMAP_POINTS {
        return Err(ReplayError::TooManyTimeRemapPoints {
            count,
            max: MAX_TIME_REMAP_POINTS,
        });
    }
    // Each point is 16 bytes (2 x f64).
    r.check_count_bytes(count, 16)?;
    let mut remap = TimeRemap::identity();
    for _ in 0..count {
        let pt = validate_remap_point(TimeRemapPoint {
            replay_tick: r.read_f64("time_remap.replay_tick")?,
            source_tick: r.read_f64("time_remap.source_tick")?,
        })?;
        remap.push(pt)?;
    }
    if r.remaining() != 0 {
        return Err(ReplayError::TrailingSectionData {
            tag: SECTION_TAG_TIME_REMAP,
            extra_bytes: r.remaining(),
        });
    }
    Ok(remap)
}
