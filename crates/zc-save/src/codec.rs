//! Encoding, decoding, and header inspection for the `ZCSAVE01` v1 binary format.

use std::collections::{BTreeSet, HashMap, HashSet};

use zc_registry::{BlockStateId, Registry};
use zc_world::{
    ChunkColumn, ChunkPos, ChunkSection, World, SECTION_COUNT, SECTION_SIZE, SECTION_VOLUME,
};

use crate::be_codec::{decode_block_entities, encode_block_entities};
use crate::crc32::crc32_ieee_parts;
use crate::entity_codec::{decode_entity_extras, encode_entity_extras};
use crate::io::{Reader, Writer};
use crate::types::{
    CommandBlockSave, EntityExtraSave, EntitySave, LoadedSave, LoadedSaveV2, PlayerSave, SaveError,
    SaveInfo, SaveMetadata, FORMAT_VERSION, HOTBAR_SLOTS, MAGIC, MAX_BLOCK_ENTITIES, MAX_CHUNKS,
    MAX_COMMAND_BLOCKS, MAX_COMMAND_LEN, MAX_ENTITIES, MAX_FILE_BYTES, MAX_KEY_LEN,
    MAX_NON_EMPTY_SECTIONS, MAX_PALETTE_SIZE, MAX_RLE_RUNS, MAX_SECTIONS, MAX_SECTION_BYTES,
    MIN_FORMAT_VERSION, SECTION_TAG_BLOCK_ENTITIES, SECTION_TAG_CHUNKS, SECTION_TAG_COMMAND_BLOCKS,
    SECTION_TAG_ENTITIES, SECTION_TAG_ENTITY_EXTRAS, SECTION_TAG_METADATA,
};
use crate::varint::{decode_varint_u32, encode_varint_u32};

const MIN_SECTION_FRAME_BYTES: usize = 16; // 4-byte tag + 8-byte len + 4-byte CRC32
const MIN_CHUNK_BYTES: usize = 4 + 4 + SECTION_COUNT; // x, z, 16 empty flags
const MIN_PALETTE_ENTRY_BYTES: usize = 4 + 1; // u32 len + >= 1 UTF-8 byte
const MIN_RLE_RUN_BYTES: usize = 2; // 1-byte run_len + 1-byte palette_idx
const MIN_COMMAND_ENTRY_BYTES: usize = 12 + 4; // [i32; 3] + u32 len
const MIN_ENTITY_ENTRY_BYTES: usize = 4 + 1 + 24 + 8 + 4; // len + >=1 byte + feet + yaw + health

/// Serializes a world, metadata, command blocks, and entities into deterministic `ZCSAVE01` v1 bytes.
///
/// Output is strictly deterministic:
/// - Sections are written in canonical order: `METADATA (1)`, `CHUNKS (2)`, `COMMAND_BLOCKS (3)`, `ENTITIES (4)`.
/// - Chunks are written in `world.sorted_chunk_positions()` ascending `(x, z)` order.
/// - Per-section palettes are ordered by first occurrence in canonical YZX scan order (`(y << 8) | (z << 4) | x`).
/// - Command blocks are sorted by `[x, y, z]` lexicographically (duplicates return `Err(SaveError::DuplicateCommandPos)`).
/// - Entities are written in the caller's slice order (callers should pass ascending `EntityId` order).
/// - Negative zero (`-0.0`) floats are canonicalized to `+0.0`.
/// - Light arrays are intentionally omitted; callers must relight after [`load_world`].
///
/// # Errors
///
/// Returns [`SaveError`] if any cap is exceeded, any float is non-finite, any health is negative,
/// `selected_slot >= 9`, a block state ID is missing from `registry`, a command position is
/// duplicated, a key is empty, malformed, or oversized, or the encoded file exceeds [`MAX_FILE_BYTES`].
pub fn save_world(
    world: &World,
    registry: &Registry,
    meta: &SaveMetadata,
    commands: &[CommandBlockSave],
    entities: &[EntitySave],
) -> Result<Vec<u8>, SaveError> {
    let mut out = Writer::with_capacity(4096);
    out.write_bytes(&MAGIC);
    out.write_u32(FORMAT_VERSION);

    let meta_payload = encode_metadata(meta, registry)?;
    write_section(&mut out, SECTION_TAG_METADATA, &meta_payload)?;

    let chunks_payload = encode_chunks(world, registry)?;
    write_section(&mut out, SECTION_TAG_CHUNKS, &chunks_payload)?;

    let commands_payload = encode_command_blocks(commands)?;
    write_section(&mut out, SECTION_TAG_COMMAND_BLOCKS, &commands_payload)?;

    let entities_payload = encode_entities(entities)?;
    write_section(&mut out, SECTION_TAG_ENTITIES, &entities_payload)?;

    if world.block_entity_count() > 0 {
        let be_payload = encode_block_entities(world)?;
        write_section(&mut out, SECTION_TAG_BLOCK_ENTITIES, &be_payload)?;
    }

    let bytes = out.into_inner();
    if bytes.len() > MAX_FILE_BYTES {
        return Err(SaveError::FileTooLarge {
            size: bytes.len(),
            max: MAX_FILE_BYTES,
        });
    }
    Ok(bytes)
}

/// Encodes a `ZCSAVE01` v2 byte buffer including optional extended mob entity data
/// (`SECTION_TAG_ENTITY_EXTRAS`).
///
/// # Errors
/// Returns [`SaveError`] on any validation, limit, or framing error.
pub fn save_world_v2(
    world: &World,
    registry: &Registry,
    meta: &SaveMetadata,
    commands: &[CommandBlockSave],
    entities: &[EntitySave],
    entity_extras: &[EntityExtraSave],
) -> Result<Vec<u8>, SaveError> {
    let mut out = Writer::with_capacity(4096);
    out.write_bytes(&MAGIC);
    out.write_u32(FORMAT_VERSION);

    let meta_payload = encode_metadata(meta, registry)?;
    write_section(&mut out, SECTION_TAG_METADATA, &meta_payload)?;

    let chunks_payload = encode_chunks(world, registry)?;
    write_section(&mut out, SECTION_TAG_CHUNKS, &chunks_payload)?;

    let commands_payload = encode_command_blocks(commands)?;
    write_section(&mut out, SECTION_TAG_COMMAND_BLOCKS, &commands_payload)?;

    let entities_payload = encode_entities(entities)?;
    write_section(&mut out, SECTION_TAG_ENTITIES, &entities_payload)?;

    if world.block_entity_count() > 0 {
        let be_payload = encode_block_entities(world)?;
        write_section(&mut out, SECTION_TAG_BLOCK_ENTITIES, &be_payload)?;
    }

    if !entity_extras.is_empty() {
        let ee_payload = encode_entity_extras(entity_extras)?;
        write_section(&mut out, SECTION_TAG_ENTITY_EXTRAS, &ee_payload)?;
    }

    let bytes = out.into_inner();
    if bytes.len() > MAX_FILE_BYTES {
        return Err(SaveError::FileTooLarge {
            size: bytes.len(),
            max: MAX_FILE_BYTES,
        });
    }
    Ok(bytes)
}

/// Decodes a `ZCSAVE01` v1/v2 byte buffer, including optional `SECTION_TAG_ENTITY_EXTRAS`.
///
/// # Errors
/// Returns [`SaveError`] on framing, CRC, version, or payload validation errors.
pub fn load_world_v2(bytes: &[u8], registry: &Registry) -> Result<LoadedSaveV2, SaveError> {
    let base = load_world(bytes, registry)?;
    let mut entity_extras = Vec::new();
    let mut r = Reader::new(bytes);
    let _ = r.read_slice(MAGIC.len() + 4)?;
    let mut seen = false;
    let mut section_count = 0_usize;
    while r.remaining() > 0 {
        let (tag, payload) = read_section_frame(&mut r, &mut section_count, true)?;
        if tag == SECTION_TAG_ENTITY_EXTRAS {
            if seen {
                return Err(SaveError::DuplicateSection { tag });
            }
            seen = true;
            let mut sub = Reader::new(payload);
            entity_extras = decode_entity_extras(&mut sub)?;
            if sub.remaining() != 0 {
                return Err(SaveError::TrailingSectionData {
                    tag,
                    extra_bytes: sub.remaining(),
                });
            }
        }
    }
    Ok(LoadedSaveV2 {
        base,
        entity_extras,
    })
}

/// Decodes and validates a `ZCSAVE01` v1 byte buffer into a [`LoadedSave`].
///
/// Light arrays are not stored in v1; loaded chunks have uniform `0` sky/block light and
/// freshly computed heightmaps. Callers must run lighting (`zc-lighting`) and mark chunks dirty
/// for meshing as needed.
///
/// Unknown section tags with valid bounds and CRC32 are skipped for forward compatibility.
/// Unknown block keys fail loudly with [`SaveError::UnknownBlockKey`].
///
/// # Errors
///
/// Returns [`SaveError`] on any framing, version, CRC32, cap, UTF-8, key-format, float, health,
/// palette, RLE, duplicate, missing-section, or trailing-data violation. Never panics on any byte slice.
#[allow(clippy::too_many_lines)]
pub fn load_world(bytes: &[u8], registry: &Registry) -> Result<LoadedSave, SaveError> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(SaveError::FileTooLarge {
            size: bytes.len(),
            max: MAX_FILE_BYTES,
        });
    }

    let mut reader = Reader::new(bytes);
    read_file_header(&mut reader)?;

    let mut meta: Option<SaveMetadata> = None;
    let mut world: Option<World> = None;
    let mut commands: Option<Vec<CommandBlockSave>> = None;
    let mut entities: Option<Vec<EntitySave>> = None;
    let mut block_entities: Option<Vec<(zc_world::BlockPos, zc_world::BlockEntity)>> = None;
    let mut entity_extras_seen = false;
    let mut section_count: usize = 0;

    while reader.remaining() > 0 {
        let all_required_seen =
            meta.is_some() && world.is_some() && commands.is_some() && entities.is_some();
        let (tag, payload) =
            read_section_frame(&mut reader, &mut section_count, all_required_seen)?;

        match tag {
            SECTION_TAG_METADATA => {
                if meta.is_some() {
                    return Err(SaveError::DuplicateSection { tag });
                }
                let mut sub = Reader::new(payload);
                let parsed = decode_metadata(&mut sub, registry)?;
                if sub.remaining() != 0 {
                    return Err(SaveError::TrailingSectionData {
                        tag,
                        extra_bytes: sub.remaining(),
                    });
                }
                meta = Some(parsed);
            }
            SECTION_TAG_CHUNKS => {
                if world.is_some() {
                    return Err(SaveError::DuplicateSection { tag });
                }
                let mut sub = Reader::new(payload);
                let parsed = decode_chunks(&mut sub, registry)?;
                if sub.remaining() != 0 {
                    return Err(SaveError::TrailingSectionData {
                        tag,
                        extra_bytes: sub.remaining(),
                    });
                }
                world = Some(parsed);
            }
            SECTION_TAG_COMMAND_BLOCKS => {
                if commands.is_some() {
                    return Err(SaveError::DuplicateSection { tag });
                }
                let mut sub = Reader::new(payload);
                let parsed = decode_command_blocks(&mut sub)?;
                if sub.remaining() != 0 {
                    return Err(SaveError::TrailingSectionData {
                        tag,
                        extra_bytes: sub.remaining(),
                    });
                }
                commands = Some(parsed);
            }
            SECTION_TAG_ENTITIES => {
                if entities.is_some() {
                    return Err(SaveError::DuplicateSection { tag });
                }
                let mut sub = Reader::new(payload);
                let parsed = decode_entities(&mut sub)?;
                if sub.remaining() != 0 {
                    return Err(SaveError::TrailingSectionData {
                        tag,
                        extra_bytes: sub.remaining(),
                    });
                }
                entities = Some(parsed);
            }
            SECTION_TAG_ENTITY_EXTRAS => {
                if entity_extras_seen {
                    return Err(SaveError::DuplicateSection { tag });
                }
                entity_extras_seen = true;
            }
            SECTION_TAG_BLOCK_ENTITIES => {
                if block_entities.is_some() {
                    return Err(SaveError::DuplicateSection { tag });
                }
                let mut sub = Reader::new(payload);
                let parsed = decode_block_entities(&mut sub)?;
                if sub.remaining() != 0 {
                    return Err(SaveError::TrailingSectionData {
                        tag,
                        extra_bytes: sub.remaining(),
                    });
                }
                block_entities = Some(parsed);
            }
            _ => {
                // Unknown section tag: bounds and CRC32 already verified; skip for forward compatibility.
            }
        }
    }

    let meta = meta.ok_or(SaveError::MissingSection {
        tag: SECTION_TAG_METADATA,
    })?;
    let mut world = world.ok_or(SaveError::MissingSection {
        tag: SECTION_TAG_CHUNKS,
    })?;
    if let Some(bes) = block_entities {
        for (pos, be) in bes {
            world.set_block_entity(pos, be);
        }
    }
    let commands = commands.ok_or(SaveError::MissingSection {
        tag: SECTION_TAG_COMMAND_BLOCKS,
    })?;
    let entities = entities.ok_or(SaveError::MissingSection {
        tag: SECTION_TAG_ENTITIES,
    })?;

    Ok(LoadedSave {
        world,
        meta,
        commands,
        entities,
    })
}

/// Inspects a `ZCSAVE01` v1 save buffer without constructing a [`World`] or decoding chunks/entities.
///
/// Validates magic, version, section framing, CRC32 checksums, required section presence,
/// complete `METADATA` structure (without registry lookup), and count caps/minimum-size bounds,
/// returning [`SaveInfo`] with version, seed, ticks, and chunk/command/entity counts.
///
/// # Errors
///
/// Returns [`SaveError`] if framing, version, CRC32, required sections, metadata fields, or caps
/// are invalid. Never panics on any byte slice.
#[allow(clippy::too_many_lines)]
pub fn inspect_header(bytes: &[u8]) -> Result<SaveInfo, SaveError> {
    if bytes.len() > MAX_FILE_BYTES {
        return Err(SaveError::FileTooLarge {
            size: bytes.len(),
            max: MAX_FILE_BYTES,
        });
    }

    let mut reader = Reader::new(bytes);
    let format_version = read_file_header(&mut reader)?;

    let mut meta_summary: Option<(u64, u64, u64)> = None;
    let mut chunk_count: Option<u32> = None;
    let mut command_count: Option<u32> = None;
    let mut entity_count: Option<u32> = None;
    let mut be_seen = false;
    let mut ee_seen = false;
    let mut unknown_section_count: usize = 0;
    let mut section_count: usize = 0;

    while reader.remaining() > 0 {
        let all_required_seen = meta_summary.is_some()
            && chunk_count.is_some()
            && command_count.is_some()
            && entity_count.is_some();
        let (tag, payload) =
            read_section_frame(&mut reader, &mut section_count, all_required_seen)?;

        match tag {
            SECTION_TAG_METADATA => {
                if meta_summary.is_some() {
                    return Err(SaveError::DuplicateSection { tag });
                }
                let mut sub = Reader::new(payload);
                let summary = inspect_metadata(&mut sub)?;
                if sub.remaining() != 0 {
                    return Err(SaveError::TrailingSectionData {
                        tag,
                        extra_bytes: sub.remaining(),
                    });
                }
                meta_summary = Some(summary);
            }
            SECTION_TAG_CHUNKS => {
                if chunk_count.is_some() {
                    return Err(SaveError::DuplicateSection { tag });
                }
                let mut sub = Reader::new(payload);
                let count = sub.read_u32()?;
                let count_usize = usize::try_from(count).map_err(|_| SaveError::TooManyChunks {
                    count: usize::MAX,
                    max: MAX_CHUNKS,
                })?;
                if count_usize > MAX_CHUNKS {
                    return Err(SaveError::TooManyChunks {
                        count: count_usize,
                        max: MAX_CHUNKS,
                    });
                }
                if count_usize == 0 && sub.remaining() != 0 {
                    return Err(SaveError::TrailingSectionData {
                        tag,
                        extra_bytes: sub.remaining(),
                    });
                }
                sub.ensure_min_entries(count_usize, MIN_CHUNK_BYTES)?;
                chunk_count = Some(count);
            }
            SECTION_TAG_COMMAND_BLOCKS => {
                if command_count.is_some() {
                    return Err(SaveError::DuplicateSection { tag });
                }
                let mut sub = Reader::new(payload);
                let count = sub.read_u32()?;
                let count_usize =
                    usize::try_from(count).map_err(|_| SaveError::TooManyCommandBlocks {
                        count: usize::MAX,
                        max: MAX_COMMAND_BLOCKS,
                    })?;
                if count_usize > MAX_COMMAND_BLOCKS {
                    return Err(SaveError::TooManyCommandBlocks {
                        count: count_usize,
                        max: MAX_COMMAND_BLOCKS,
                    });
                }
                if count_usize == 0 && sub.remaining() != 0 {
                    return Err(SaveError::TrailingSectionData {
                        tag,
                        extra_bytes: sub.remaining(),
                    });
                }
                sub.ensure_min_entries(count_usize, MIN_COMMAND_ENTRY_BYTES)?;
                command_count = Some(count);
            }
            SECTION_TAG_ENTITIES => {
                if entity_count.is_some() {
                    return Err(SaveError::DuplicateSection { tag });
                }
                let mut sub = Reader::new(payload);
                let count = sub.read_u32()?;
                let count_usize =
                    usize::try_from(count).map_err(|_| SaveError::TooManyEntities {
                        count: usize::MAX,
                        max: MAX_ENTITIES,
                    })?;
                if count_usize > MAX_ENTITIES {
                    return Err(SaveError::TooManyEntities {
                        count: count_usize,
                        max: MAX_ENTITIES,
                    });
                }
                if count_usize == 0 && sub.remaining() != 0 {
                    return Err(SaveError::TrailingSectionData {
                        tag,
                        extra_bytes: sub.remaining(),
                    });
                }
                sub.ensure_min_entries(count_usize, MIN_ENTITY_ENTRY_BYTES)?;
                entity_count = Some(count);
            }
            SECTION_TAG_BLOCK_ENTITIES => {
                if be_seen {
                    return Err(SaveError::DuplicateSection { tag });
                }
                let mut sub = Reader::new(payload);
                let count = sub.read_u32()? as usize;
                if count > MAX_BLOCK_ENTITIES {
                    return Err(SaveError::TooManyEntities {
                        count,
                        max: MAX_BLOCK_ENTITIES,
                    });
                }
                be_seen = true;
            }
            SECTION_TAG_ENTITY_EXTRAS => {
                if ee_seen {
                    return Err(SaveError::DuplicateSection { tag });
                }
                let mut sub = Reader::new(payload);
                let count = crate::varint::decode_varint_u32(&mut sub)? as usize;
                if count > MAX_ENTITIES {
                    return Err(SaveError::TooManyEntities {
                        count,
                        max: MAX_ENTITIES,
                    });
                }
                ee_seen = true;
            }
            _ => {
                unknown_section_count += 1;
            }
        }
    }

    let (seed, day_ticks, game_tick) = meta_summary.ok_or(SaveError::MissingSection {
        tag: SECTION_TAG_METADATA,
    })?;
    let chunk_count = chunk_count.ok_or(SaveError::MissingSection {
        tag: SECTION_TAG_CHUNKS,
    })?;
    let command_count = command_count.ok_or(SaveError::MissingSection {
        tag: SECTION_TAG_COMMAND_BLOCKS,
    })?;
    let entity_count = entity_count.ok_or(SaveError::MissingSection {
        tag: SECTION_TAG_ENTITIES,
    })?;

    Ok(SaveInfo {
        format_version,
        seed,
        day_ticks,
        game_tick,
        chunk_count,
        command_count,
        entity_count,
        unknown_section_count,
    })
}

/// Validates `<namespace>:<name>` syntax matching `zc-registry`'s key rules.
fn is_valid_namespaced_key(key: &str) -> bool {
    let Some((namespace, name)) = key.split_once(':') else {
        return false;
    };
    if namespace.is_empty() || name.is_empty() {
        return false;
    }
    let ns_ok = namespace
        .bytes()
        .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-' | b'.'));
    let name_ok = name
        .bytes()
        .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-' | b'.' | b'/'));
    ns_ok && name_ok
}

fn validate_namespaced_key(field: &'static str, key: &str) -> Result<(), SaveError> {
    if !is_valid_namespaced_key(key) {
        return Err(SaveError::InvalidKey {
            field,
            key: key.to_owned(),
        });
    }
    Ok(())
}

fn validate_health(field: &'static str, health: f32) -> Result<(), SaveError> {
    if !health.is_finite() {
        return Err(SaveError::NonFiniteFloat { field });
    }
    if health < 0.0 {
        return Err(SaveError::NegativeHealth { field });
    }
    Ok(())
}

fn read_file_header(reader: &mut Reader<'_>) -> Result<u32, SaveError> {
    let magic = reader.read_array::<8>()?;
    if magic != MAGIC {
        return Err(SaveError::InvalidMagic { found: magic });
    }
    let version = reader.read_u32()?;
    if !(MIN_FORMAT_VERSION..=FORMAT_VERSION).contains(&version) {
        return Err(SaveError::UnsupportedVersion {
            found: version,
            expected: FORMAT_VERSION,
        });
    }
    Ok(version)
}

fn write_section(out: &mut Writer, tag: u32, payload: &[u8]) -> Result<(), SaveError> {
    let len_u64 = u64::try_from(payload.len()).map_err(|_| SaveError::SectionTooLarge {
        tag,
        length: u64::MAX,
        max: MAX_SECTION_BYTES,
    })?;
    if len_u64 > MAX_SECTION_BYTES {
        return Err(SaveError::SectionTooLarge {
            tag,
            length: len_u64,
            max: MAX_SECTION_BYTES,
        });
    }
    let tag_bytes = tag.to_le_bytes();
    let len_bytes = len_u64.to_le_bytes();
    let crc = crc32_ieee_parts(&[&tag_bytes, &len_bytes, payload]);
    out.write_bytes(&tag_bytes);
    out.write_bytes(&len_bytes);
    out.write_bytes(payload);
    out.write_u32(crc);
    Ok(())
}

fn read_section_frame<'a>(
    reader: &mut Reader<'a>,
    section_count: &mut usize,
    all_required_seen: bool,
) -> Result<(u32, &'a [u8]), SaveError> {
    let rem = reader.remaining();
    if rem < MIN_SECTION_FRAME_BYTES {
        if all_required_seen {
            return Err(SaveError::TrailingData { extra_bytes: rem });
        }
        return Err(SaveError::UnexpectedEof {
            needed: MIN_SECTION_FRAME_BYTES,
            remaining: rem,
        });
    }

    *section_count += 1;
    if *section_count > MAX_SECTIONS {
        return Err(SaveError::TooManySections { max: MAX_SECTIONS });
    }

    let tag = reader.read_u32()?;
    let length = reader.read_u64()?;
    if length > MAX_SECTION_BYTES {
        return Err(SaveError::SectionTooLarge {
            tag,
            length,
            max: MAX_SECTION_BYTES,
        });
    }

    let rem_after_hdr = reader.remaining();
    let payload_len = usize::try_from(length).map_err(|_| SaveError::SectionLengthOutOfBounds {
        tag,
        length,
        remaining: rem_after_hdr,
    })?;
    let needed_with_crc =
        payload_len
            .checked_add(4)
            .ok_or(SaveError::SectionLengthOutOfBounds {
                tag,
                length,
                remaining: rem_after_hdr,
            })?;
    if needed_with_crc > rem_after_hdr {
        return Err(SaveError::SectionLengthOutOfBounds {
            tag,
            length,
            remaining: rem_after_hdr,
        });
    }

    let payload = reader.read_slice(payload_len)?;
    let expected_crc = reader.read_u32()?;
    let actual_crc = crc32_ieee_parts(&[&tag.to_le_bytes(), &length.to_le_bytes(), payload]);
    if actual_crc != expected_crc {
        return Err(SaveError::CrcMismatch {
            tag,
            expected: expected_crc,
            actual: actual_crc,
        });
    }

    Ok((tag, payload))
}

fn encode_metadata(meta: &SaveMetadata, registry: &Registry) -> Result<Vec<u8>, SaveError> {
    if usize::from(meta.player.selected_slot) >= HOTBAR_SLOTS {
        return Err(SaveError::InvalidSelectedSlot {
            slot: meta.player.selected_slot,
        });
    }
    validate_health("player.health", meta.player.health)?;

    let mut w = Writer::with_capacity(256);
    w.write_u64(meta.seed);
    w.write_u64(meta.day_ticks);
    w.write_u64(meta.game_tick);

    for v in meta.player.feet {
        w.write_f64("player.feet", v)?;
    }
    for v in meta.player.velocity {
        w.write_f64("player.velocity", v)?;
    }
    w.write_f64("player.yaw", meta.player.yaw)?;
    w.write_f64("player.pitch", meta.player.pitch)?;
    w.write_bool(meta.player.fly);
    w.write_u8(meta.player.selected_slot);
    w.write_f32("player.health", meta.player.health)?;

    for id in meta.player.hotbar {
        let def = registry
            .get(id)
            .ok_or(SaveError::UnknownBlockStateId { id })?;
        w.write_string("player.hotbar", def.key, MAX_KEY_LEN, false)?;
    }

    Ok(w.into_inner())
}

fn inspect_metadata(reader: &mut Reader<'_>) -> Result<(u64, u64, u64), SaveError> {
    let seed = reader.read_u64()?;
    let day_ticks = reader.read_u64()?;
    let game_tick = reader.read_u64()?;

    for _ in 0..3 {
        let _ = reader.read_f64("player.feet")?;
    }
    for _ in 0..3 {
        let _ = reader.read_f64("player.velocity")?;
    }
    let _ = reader.read_f64("player.yaw")?;
    let _ = reader.read_f64("player.pitch")?;
    let _ = reader.read_bool("player.fly")?;
    let selected_slot = reader.read_u8()?;
    if usize::from(selected_slot) >= HOTBAR_SLOTS {
        return Err(SaveError::InvalidSelectedSlot {
            slot: selected_slot,
        });
    }
    let health = reader.read_f32("player.health")?;
    validate_health("player.health", health)?;

    for _ in 0..HOTBAR_SLOTS {
        let key = reader.read_str("player.hotbar", MAX_KEY_LEN, false)?;
        validate_namespaced_key("player.hotbar", key)?;
    }

    Ok((seed, day_ticks, game_tick))
}

fn decode_metadata(
    reader: &mut Reader<'_>,
    registry: &Registry,
) -> Result<SaveMetadata, SaveError> {
    let seed = reader.read_u64()?;
    let day_ticks = reader.read_u64()?;
    let game_tick = reader.read_u64()?;

    let feet = [
        reader.read_f64("player.feet")?,
        reader.read_f64("player.feet")?,
        reader.read_f64("player.feet")?,
    ];
    let velocity = [
        reader.read_f64("player.velocity")?,
        reader.read_f64("player.velocity")?,
        reader.read_f64("player.velocity")?,
    ];
    let yaw = reader.read_f64("player.yaw")?;
    let pitch = reader.read_f64("player.pitch")?;
    let fly = reader.read_bool("player.fly")?;
    let selected_slot = reader.read_u8()?;
    if usize::from(selected_slot) >= HOTBAR_SLOTS {
        return Err(SaveError::InvalidSelectedSlot {
            slot: selected_slot,
        });
    }
    let health = reader.read_f32("player.health")?;
    validate_health("player.health", health)?;

    let mut hotbar = [BlockStateId::AIR; HOTBAR_SLOTS];
    for slot in &mut hotbar {
        let key = reader.read_str("player.hotbar", MAX_KEY_LEN, false)?;
        let id = registry
            .id_by_key(key)
            .ok_or_else(|| SaveError::UnknownBlockKey {
                key: key.to_owned(),
            })?;
        *slot = id;
    }

    Ok(SaveMetadata {
        seed,
        day_ticks,
        game_tick,
        player: PlayerSave {
            feet,
            velocity,
            yaw,
            pitch,
            fly,
            selected_slot,
            hotbar,
            health,
        },
    })
}

fn encode_chunks(world: &World, registry: &Registry) -> Result<Vec<u8>, SaveError> {
    let positions = world.sorted_chunk_positions();
    if positions.len() > MAX_CHUNKS {
        return Err(SaveError::TooManyChunks {
            count: positions.len(),
            max: MAX_CHUNKS,
        });
    }
    let count_u32 = u32::try_from(positions.len()).map_err(|_| SaveError::TooManyChunks {
        count: positions.len(),
        max: MAX_CHUNKS,
    })?;

    let mut w = Writer::with_capacity(4 + positions.len().saturating_mul(256));
    w.write_u32(count_u32);

    let mut palette_ids: HashMap<BlockStateId, u32> = HashMap::new();
    let mut palette_keys: Vec<&'static str> = Vec::new();
    let mut runs: Vec<(u32, u32)> = Vec::new();
    let mut non_empty_sections: usize = 0;

    for pos in positions {
        if let Some(col) = world.get_chunk(pos) {
            w.write_i32(pos.x);
            w.write_i32(pos.z);

            for section in col.sections() {
                if !section.is_empty() {
                    non_empty_sections += 1;
                    if non_empty_sections > MAX_NON_EMPTY_SECTIONS {
                        return Err(SaveError::TooManyNonEmptySections {
                            count: non_empty_sections,
                            max: MAX_NON_EMPTY_SECTIONS,
                        });
                    }
                }
                encode_section(
                    section,
                    registry,
                    &mut w,
                    &mut palette_ids,
                    &mut palette_keys,
                    &mut runs,
                )?;
            }
        }
    }

    Ok(w.into_inner())
}

fn encode_section(
    section: &ChunkSection,
    registry: &Registry,
    w: &mut Writer,
    palette_ids: &mut HashMap<BlockStateId, u32>,
    palette_keys: &mut Vec<&'static str>,
    runs: &mut Vec<(u32, u32)>,
) -> Result<(), SaveError> {
    if section.is_empty() {
        w.write_bool(true); // is_empty = 1
        return Ok(());
    }

    w.write_bool(false); // is_empty = 0

    palette_ids.clear();
    palette_keys.clear();
    runs.clear();

    let mut current_pidx: Option<u32> = None;
    let mut current_len: u32 = 0;

    // Canonical YZX scan order: index = (y << 8) | (z << 4) | x
    for y in 0..SECTION_SIZE {
        for z in 0..SECTION_SIZE {
            for x in 0..SECTION_SIZE {
                let id = section.get_block(x, y, z);
                let pidx = if let Some(&existing) = palette_ids.get(&id) {
                    existing
                } else {
                    let def = registry
                        .get(id)
                        .ok_or(SaveError::UnknownBlockStateId { id })?;
                    let next = u32::try_from(palette_keys.len()).map_err(|_| {
                        SaveError::PaletteTooLarge {
                            len: palette_keys.len(),
                            max: MAX_PALETTE_SIZE,
                        }
                    })?;
                    palette_keys.push(def.key);
                    palette_ids.insert(id, next);
                    next
                };

                if current_pidx == Some(pidx) {
                    current_len += 1;
                } else {
                    if let Some(prev) = current_pidx {
                        runs.push((current_len, prev));
                    }
                    current_pidx = Some(pidx);
                    current_len = 1;
                }
            }
        }
    }

    if let Some(prev) = current_pidx {
        runs.push((current_len, prev));
    }

    let palette_len_u32 =
        u32::try_from(palette_keys.len()).map_err(|_| SaveError::PaletteTooLarge {
            len: palette_keys.len(),
            max: MAX_PALETTE_SIZE,
        })?;
    w.write_u32(palette_len_u32);
    for &key in palette_keys.iter() {
        w.write_string("section.palette", key, MAX_KEY_LEN, false)?;
    }

    let run_count_u32 = u32::try_from(runs.len()).map_err(|_| SaveError::TooManyRleRuns {
        count: runs.len(),
        max: MAX_RLE_RUNS,
    })?;
    encode_varint_u32(run_count_u32, w.buf_mut());
    for &(run_len, pidx) in runs.iter() {
        encode_varint_u32(run_len, w.buf_mut());
        encode_varint_u32(pidx, w.buf_mut());
    }

    Ok(())
}

struct SectionDecodeScratch {
    palette: Vec<BlockStateId>,
    palette_seen: HashSet<BlockStateId>,
    palette_used: Vec<bool>,
}

impl SectionDecodeScratch {
    fn new() -> Self {
        Self {
            palette: Vec::new(),
            palette_seen: HashSet::new(),
            palette_used: Vec::new(),
        }
    }
}

fn decode_chunks(reader: &mut Reader<'_>, registry: &Registry) -> Result<World, SaveError> {
    let raw_count = reader.read_u32()?;
    let chunk_count = usize::try_from(raw_count).map_err(|_| SaveError::TooManyChunks {
        count: usize::MAX,
        max: MAX_CHUNKS,
    })?;
    if chunk_count > MAX_CHUNKS {
        return Err(SaveError::TooManyChunks {
            count: chunk_count,
            max: MAX_CHUNKS,
        });
    }
    reader.ensure_min_entries(chunk_count, MIN_CHUNK_BYTES)?;

    let mut world = World::new();
    let mut scratch = SectionDecodeScratch::new();
    let mut non_empty_sections: usize = 0;

    for _ in 0..chunk_count {
        let cx = reader.read_i32()?;
        let cz = reader.read_i32()?;
        let pos = ChunkPos::new(cx, cz);
        if world.contains_chunk(pos) {
            return Err(SaveError::DuplicateChunk { pos });
        }

        let mut column = ChunkColumn::new();
        for sy in 0..SECTION_COUNT {
            let is_empty = reader.read_bool("section.is_empty")?;
            if is_empty {
                continue;
            }
            non_empty_sections += 1;
            if non_empty_sections > MAX_NON_EMPTY_SECTIONS {
                return Err(SaveError::TooManyNonEmptySections {
                    count: non_empty_sections,
                    max: MAX_NON_EMPTY_SECTIONS,
                });
            }
            if let Some(section) = column.section_mut(sy) {
                decode_section(reader, registry, section, &mut scratch)?;
            }
        }
        column.recompute_heightmaps(registry);
        world.insert_chunk(pos, column);
    }

    Ok(world)
}

#[allow(clippy::too_many_lines)]
fn decode_section(
    reader: &mut Reader<'_>,
    registry: &Registry,
    section: &mut ChunkSection,
    scratch: &mut SectionDecodeScratch,
) -> Result<(), SaveError> {
    let raw_palette_len = reader.read_u32()?;
    let palette_len = usize::try_from(raw_palette_len).map_err(|_| SaveError::PaletteTooLarge {
        len: usize::MAX,
        max: MAX_PALETTE_SIZE,
    })?;
    if palette_len == 0 {
        return Err(SaveError::EmptyPalette);
    }
    if palette_len > MAX_PALETTE_SIZE {
        return Err(SaveError::PaletteTooLarge {
            len: palette_len,
            max: MAX_PALETTE_SIZE,
        });
    }
    reader.ensure_min_entries(palette_len, MIN_PALETTE_ENTRY_BYTES)?;

    scratch.palette.clear();
    let reserve_cap = palette_len.min(256);
    if scratch.palette.capacity() < reserve_cap {
        scratch
            .palette
            .reserve(reserve_cap - scratch.palette.capacity());
    }

    let use_hash_dedup = palette_len > 32;
    if use_hash_dedup {
        scratch.palette_seen.clear();
    }

    for _ in 0..palette_len {
        let key = reader.read_str("section.palette", MAX_KEY_LEN, false)?;
        let id = registry
            .id_by_key(key)
            .ok_or_else(|| SaveError::UnknownBlockKey {
                key: key.to_owned(),
            })?;
        let is_dup = if use_hash_dedup {
            !scratch.palette_seen.insert(id)
        } else {
            scratch.palette.contains(&id)
        };
        if is_dup {
            return Err(SaveError::DuplicatePaletteEntry {
                key: key.to_owned(),
            });
        }
        scratch.palette.push(id);
    }

    let raw_run_count = decode_varint_u32(reader)?;
    let run_count = usize::try_from(raw_run_count).map_err(|_| SaveError::TooManyRleRuns {
        count: usize::MAX,
        max: MAX_RLE_RUNS,
    })?;
    if run_count == 0 {
        return Err(SaveError::RleLengthMismatch {
            expected: SECTION_VOLUME,
            got: 0,
        });
    }
    if run_count > MAX_RLE_RUNS {
        return Err(SaveError::TooManyRleRuns {
            count: run_count,
            max: MAX_RLE_RUNS,
        });
    }
    reader.ensure_min_entries(run_count, MIN_RLE_RUN_BYTES)?;

    scratch.palette_used.clear();
    scratch.palette_used.resize(palette_len, false);

    let mut cell_idx: usize = 0;
    let mut prev_pidx: Option<usize> = None;
    for _ in 0..run_count {
        let run_len_u32 = decode_varint_u32(reader)?;
        if run_len_u32 == 0 {
            return Err(SaveError::ZeroRleRunLength);
        }
        let pidx_u32 = decode_varint_u32(reader)?;
        let pidx = usize::try_from(pidx_u32).map_err(|_| SaveError::PaletteIndexOutOfBounds {
            index: pidx_u32,
            palette_len,
        })?;
        if pidx >= palette_len {
            return Err(SaveError::PaletteIndexOutOfBounds {
                index: pidx_u32,
                palette_len,
            });
        }
        let run_len = usize::try_from(run_len_u32).map_err(|_| SaveError::RleLengthMismatch {
            expected: SECTION_VOLUME,
            got: usize::MAX,
        })?;
        let next_idx = cell_idx
            .checked_add(run_len)
            .ok_or(SaveError::RleLengthMismatch {
                expected: SECTION_VOLUME,
                got: usize::MAX,
            })?;
        if next_idx > SECTION_VOLUME {
            return Err(SaveError::RleLengthMismatch {
                expected: SECTION_VOLUME,
                got: next_idx,
            });
        }
        if prev_pidx == Some(pidx) {
            return Err(SaveError::NonMinimalRleRun { index: pidx_u32 });
        }
        prev_pidx = Some(pidx);
        scratch.palette_used[pidx] = true;

        let state_id = scratch.palette[pidx];
        if !state_id.is_air() {
            for idx in cell_idx..next_idx {
                let lx = idx & 15;
                let lz = (idx >> 4) & 15;
                let ly = idx >> 8;
                section.set_block(lx, ly, lz, state_id);
            }
        }
        cell_idx = next_idx;
    }

    if cell_idx != SECTION_VOLUME {
        return Err(SaveError::RleLengthMismatch {
            expected: SECTION_VOLUME,
            got: cell_idx,
        });
    }

    if let Some(unused_idx) = scratch.palette_used.iter().position(|&used| !used) {
        return Err(SaveError::UnusedPaletteEntry { index: unused_idx });
    }

    Ok(())
}

fn encode_command_blocks(commands: &[CommandBlockSave]) -> Result<Vec<u8>, SaveError> {
    if commands.len() > MAX_COMMAND_BLOCKS {
        return Err(SaveError::TooManyCommandBlocks {
            count: commands.len(),
            max: MAX_COMMAND_BLOCKS,
        });
    }

    let mut sorted: Vec<&CommandBlockSave> = commands.iter().collect();
    sorted.sort_by_key(|c| c.pos);

    for pair in sorted.windows(2) {
        if pair[0].pos == pair[1].pos {
            return Err(SaveError::DuplicateCommandPos { pos: pair[0].pos });
        }
    }

    let count_u32 = u32::try_from(sorted.len()).map_err(|_| SaveError::TooManyCommandBlocks {
        count: sorted.len(),
        max: MAX_COMMAND_BLOCKS,
    })?;
    let mut w = Writer::with_capacity(4 + sorted.len().saturating_mul(32));
    w.write_u32(count_u32);

    for entry in sorted {
        w.write_i32(entry.pos[0]);
        w.write_i32(entry.pos[1]);
        w.write_i32(entry.pos[2]);
        w.write_string(
            "command_block.command",
            &entry.command,
            MAX_COMMAND_LEN,
            true,
        )?;
    }

    Ok(w.into_inner())
}

fn decode_command_blocks(reader: &mut Reader<'_>) -> Result<Vec<CommandBlockSave>, SaveError> {
    let raw_count = reader.read_u32()?;
    let count = usize::try_from(raw_count).map_err(|_| SaveError::TooManyCommandBlocks {
        count: usize::MAX,
        max: MAX_COMMAND_BLOCKS,
    })?;
    if count > MAX_COMMAND_BLOCKS {
        return Err(SaveError::TooManyCommandBlocks {
            count,
            max: MAX_COMMAND_BLOCKS,
        });
    }
    reader.ensure_min_entries(count, MIN_COMMAND_ENTRY_BYTES)?;

    let mut out = Vec::with_capacity(count.min(1024));
    let mut seen: BTreeSet<[i32; 3]> = BTreeSet::new();

    for _ in 0..count {
        let pos = [reader.read_i32()?, reader.read_i32()?, reader.read_i32()?];
        if !seen.insert(pos) {
            return Err(SaveError::DuplicateCommandPos { pos });
        }
        let command = reader.read_string("command_block.command", MAX_COMMAND_LEN, true)?;
        out.push(CommandBlockSave { pos, command });
    }

    Ok(out)
}

fn encode_entities(entities: &[EntitySave]) -> Result<Vec<u8>, SaveError> {
    if entities.len() > MAX_ENTITIES {
        return Err(SaveError::TooManyEntities {
            count: entities.len(),
            max: MAX_ENTITIES,
        });
    }

    let count_u32 = u32::try_from(entities.len()).map_err(|_| SaveError::TooManyEntities {
        count: entities.len(),
        max: MAX_ENTITIES,
    })?;
    let mut w = Writer::with_capacity(4 + entities.len().saturating_mul(48));
    w.write_u32(count_u32);

    for entity in entities {
        if entity.kind_key.len() > MAX_KEY_LEN {
            return Err(SaveError::StringTooLong {
                field: "entity.kind_key",
                len: entity.kind_key.len(),
                max: MAX_KEY_LEN,
            });
        }
        if entity.kind_key.is_empty() {
            return Err(SaveError::EmptyKey {
                field: "entity.kind_key",
            });
        }
        validate_namespaced_key("entity.kind_key", &entity.kind_key)?;
        validate_health("entity.health", entity.health)?;

        w.write_string("entity.kind_key", &entity.kind_key, MAX_KEY_LEN, false)?;
        for v in entity.feet {
            w.write_f64("entity.feet", v)?;
        }
        w.write_f64("entity.yaw", entity.yaw)?;
        w.write_f32("entity.health", entity.health)?;
    }

    Ok(w.into_inner())
}

fn decode_entities(reader: &mut Reader<'_>) -> Result<Vec<EntitySave>, SaveError> {
    let raw_count = reader.read_u32()?;
    let count = usize::try_from(raw_count).map_err(|_| SaveError::TooManyEntities {
        count: usize::MAX,
        max: MAX_ENTITIES,
    })?;
    if count > MAX_ENTITIES {
        return Err(SaveError::TooManyEntities {
            count,
            max: MAX_ENTITIES,
        });
    }
    reader.ensure_min_entries(count, MIN_ENTITY_ENTRY_BYTES)?;

    let mut out = Vec::with_capacity(count.min(1024));
    for _ in 0..count {
        let kind_key = reader.read_str("entity.kind_key", MAX_KEY_LEN, false)?;
        validate_namespaced_key("entity.kind_key", kind_key)?;
        let kind_key = kind_key.to_owned();
        let feet = [
            reader.read_f64("entity.feet")?,
            reader.read_f64("entity.feet")?,
            reader.read_f64("entity.feet")?,
        ];
        let yaw = reader.read_f64("entity.yaw")?;
        let health = reader.read_f32("entity.health")?;
        validate_health("entity.health", health)?;
        out.push(EntitySave {
            kind_key,
            feet,
            yaw,
            health,
        });
    }

    Ok(out)
}
