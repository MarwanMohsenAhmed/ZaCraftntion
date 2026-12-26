//! Binary encoding and decoding for `SECTION_TAG_ENTITY_EXTRAS` (save format v2).

use crate::io::{Reader, Writer};
use crate::types::{EntityExtraSave, SaveError, MAX_ENTITIES, MAX_KEY_LEN};
use crate::varint::{decode_varint_u32, encode_varint_u32};

const FLAG_PERSISTENT: u8 = 1 << 0;
const FLAG_TAMED: u8 = 1 << 1;
const FLAG_SITTING: u8 = 1 << 2;
const FLAG_SADDLED: u8 = 1 << 3;
const FLAG_HAS_NAME: u8 = 1 << 4;
const FLAG_HAS_LEASH: u8 = 1 << 5;

/// Encodes extended entity save entries for `SECTION_TAG_ENTITY_EXTRAS`.
pub(crate) fn encode_entity_extras(extras: &[EntityExtraSave]) -> Result<Vec<u8>, SaveError> {
    if extras.len() > MAX_ENTITIES {
        return Err(SaveError::TooManyEntities {
            count: extras.len(),
            max: MAX_ENTITIES,
        });
    }
    let mut w = Writer::with_capacity(extras.len() * 48 + 8);
    let count_u32 = u32::try_from(extras.len()).map_err(|_| SaveError::TooManyEntities {
        count: extras.len(),
        max: MAX_ENTITIES,
    })?;
    encode_varint_u32(count_u32, w.buf_mut());
    for e in extras {
        w.write_string("entity_extra.kind_key", &e.kind_key, MAX_KEY_LEN, false)?;
        for v in e.feet {
            w.write_f64("entity_extra.feet", v)?;
        }
        w.write_f64("entity_extra.yaw", e.yaw)?;
        w.write_f32("entity_extra.health", e.health)?;
        w.write_i32(e.baby_ticks);
        w.write_u8(e.villager_profession);
        w.write_i32(e.villager_gossip);

        let mut flags = 0_u8;
        if e.persistent {
            flags |= FLAG_PERSISTENT;
        }
        if e.tamed {
            flags |= FLAG_TAMED;
        }
        if e.sitting {
            flags |= FLAG_SITTING;
        }
        if e.saddled {
            flags |= FLAG_SADDLED;
        }
        if e.custom_name.is_some() {
            flags |= FLAG_HAS_NAME;
        }
        if e.leashed_pos.is_some() {
            flags |= FLAG_HAS_LEASH;
        }
        w.write_u8(flags);

        if let Some(name) = &e.custom_name {
            w.write_string("entity_extra.custom_name", name, MAX_KEY_LEN, false)?;
        }
        if let Some(leash) = e.leashed_pos {
            for v in leash {
                w.write_f64("entity_extra.leashed_pos", v)?;
            }
        }
    }
    Ok(w.into_inner())
}

/// Decodes `SECTION_TAG_ENTITY_EXTRAS` into a vector of [`EntityExtraSave`].
pub(crate) fn decode_entity_extras(r: &mut Reader<'_>) -> Result<Vec<EntityExtraSave>, SaveError> {
    let count = decode_varint_u32(r)? as usize;
    if count > MAX_ENTITIES {
        return Err(SaveError::TooManyEntities {
            count,
            max: MAX_ENTITIES,
        });
    }
    let mut out = Vec::with_capacity(count.min(256));
    for _ in 0..count {
        let kind_key = r.read_string("entity_extra.kind_key", MAX_KEY_LEN, false)?;
        let feet = [
            r.read_f64("entity_extra.feet")?,
            r.read_f64("entity_extra.feet")?,
            r.read_f64("entity_extra.feet")?,
        ];
        let yaw = r.read_f64("entity_extra.yaw")?;
        let health = r.read_f32("entity_extra.health")?;
        let baby_ticks = r.read_i32()?;
        let villager_profession = r.read_u8()?;
        let villager_gossip = r.read_i32()?;
        let flags = r.read_u8()?;
        let custom_name = if (flags & FLAG_HAS_NAME) != 0 {
            Some(r.read_string("entity_extra.custom_name", MAX_KEY_LEN, false)?)
        } else {
            None
        };
        let leashed_pos = if (flags & FLAG_HAS_LEASH) != 0 {
            Some([
                r.read_f64("entity_extra.leashed_pos")?,
                r.read_f64("entity_extra.leashed_pos")?,
                r.read_f64("entity_extra.leashed_pos")?,
            ])
        } else {
            None
        };
        out.push(EntityExtraSave {
            kind_key,
            feet,
            yaw,
            health,
            baby_ticks,
            custom_name,
            persistent: (flags & FLAG_PERSISTENT) != 0,
            tamed: (flags & FLAG_TAMED) != 0,
            sitting: (flags & FLAG_SITTING) != 0,
            saddled: (flags & FLAG_SADDLED) != 0,
            villager_profession,
            villager_gossip,
            leashed_pos,
        });
    }
    Ok(out)
}
