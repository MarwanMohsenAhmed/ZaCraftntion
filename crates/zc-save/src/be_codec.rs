#![allow(
    clippy::too_many_lines,
    clippy::many_single_char_names,
    clippy::ref_option,
    clippy::cast_possible_truncation
)]

//! Binary encoding and decoding for `SECTION_TAG_BLOCK_ENTITIES` (save format v2).

use std::collections::HashSet;

use zc_world::{BeItemStack, BlockEntity, BlockPos, ContainerKind, FurnaceBeKind, World};

use crate::io::{Reader, Writer};
use crate::types::{SaveError, MAX_BLOCK_ENTITIES, MAX_KEY_LEN};

const MAX_SLOTS_PER_CONTAINER: usize = 64;
const MAX_ENCHANTS_PER_ITEM: usize = 32;
const MAX_PATTERNS_PER_BANNER: usize = 32;
const MAX_PAGES_PER_BOOK: usize = 256;
const MAX_TEXT_LEN: usize = 4096;

fn write_str(w: &mut Writer, s: &str, max_len: usize) -> Result<(), SaveError> {
    w.write_string("block_entity.str", s, max_len, true)
}

fn read_str(r: &mut Reader<'_>, max_len: usize) -> Result<String, SaveError> {
    r.read_string("block_entity.str", max_len, true)
}

fn write_opt_str(w: &mut Writer, s: &Option<String>, max_len: usize) -> Result<(), SaveError> {
    match s {
        None => {
            w.write_u8(0);
            Ok(())
        }
        Some(v) => {
            w.write_u8(1);
            write_str(w, v, max_len)
        }
    }
}

fn read_opt_str(r: &mut Reader<'_>, max_len: usize) -> Result<Option<String>, SaveError> {
    match r.read_u8()? {
        0 => Ok(None),
        1 => Ok(Some(read_str(r, max_len)?)),
        v => Err(SaveError::InvalidBool {
            field: "opt_string",
            value: v,
        }),
    }
}

fn write_item(w: &mut Writer, item: &Option<BeItemStack>, depth: u8) -> Result<(), SaveError> {
    match item {
        None => {
            w.write_u8(0);
            Ok(())
        }
        Some(st) => {
            w.write_u8(1);
            write_str(w, &st.item_key, MAX_KEY_LEN)?;
            w.write_u8(st.count);
            w.write_u16(st.damage);
            w.write_u16(st.max_damage);
            write_opt_str(w, &st.custom_name, MAX_KEY_LEN)?;
            w.write_u16(st.repair_cost);
            let enc_len = st.enchantments.len().min(MAX_ENCHANTS_PER_ITEM);
            w.write_u16(enc_len as u16);
            for (ek, el) in st.enchantments.iter().take(enc_len) {
                write_str(w, ek, MAX_KEY_LEN)?;
                w.write_u8(*el);
            }
            if depth == 0 {
                if let Some(sub) = &st.shulker_contents {
                    w.write_u8(1);
                    let slen = sub.len().min(MAX_SLOTS_PER_CONTAINER);
                    w.write_u16(slen as u16);
                    for s in sub.iter().take(slen) {
                        write_item(w, s, 1)?;
                    }
                } else {
                    w.write_u8(0);
                }
            } else {
                w.write_u8(0);
            }
            Ok(())
        }
    }
}

fn read_item(r: &mut Reader<'_>, depth: u8) -> Result<Option<BeItemStack>, SaveError> {
    let present = r.read_u8()?;
    if present == 0 {
        return Ok(None);
    }
    if present != 1 {
        return Err(SaveError::InvalidBool {
            field: "item_present",
            value: present,
        });
    }
    let item_key = read_str(r, MAX_KEY_LEN)?;
    let count = r.read_u8()?.clamp(1, 64);
    let damage = r.read_u16()?;
    let max_damage = r.read_u16()?;
    let custom_name = read_opt_str(r, MAX_KEY_LEN)?;
    let repair_cost = r.read_u16()?;
    let enc_len = r.read_u16()? as usize;
    if enc_len > MAX_ENCHANTS_PER_ITEM {
        return Err(SaveError::TooManyEntities {
            count: enc_len,
            max: MAX_ENCHANTS_PER_ITEM,
        });
    }
    let mut enchantments = Vec::with_capacity(enc_len);
    for _ in 0..enc_len {
        let ek = read_str(r, MAX_KEY_LEN)?;
        let el = r.read_u8()?;
        enchantments.push((ek, el));
    }
    let has_sub = r.read_u8()?;
    let shulker_contents = match has_sub {
        0 => None,
        1 if depth == 0 => {
            let slen = r.read_u16()? as usize;
            if slen > MAX_SLOTS_PER_CONTAINER {
                return Err(SaveError::TooManyEntities {
                    count: slen,
                    max: MAX_SLOTS_PER_CONTAINER,
                });
            }
            let mut sub = Vec::with_capacity(slen);
            for _ in 0..slen {
                sub.push(read_item(r, 1)?);
            }
            Some(sub)
        }
        v => {
            return Err(SaveError::InvalidBool {
                field: "shulker_contents",
                value: v,
            });
        }
    };
    Ok(Some(BeItemStack {
        item_key,
        count,
        damage,
        max_damage,
        custom_name,
        repair_cost,
        enchantments,
        shulker_contents,
    }))
}

/// Encodes all block entities in `world` in canonical `BlockPos` order.
#[allow(clippy::too_many_lines)]
pub(crate) fn encode_block_entities(world: &World) -> Result<Vec<u8>, SaveError> {
    let count = world.block_entity_count();
    if count > MAX_BLOCK_ENTITIES {
        return Err(SaveError::TooManyEntities {
            count,
            max: MAX_BLOCK_ENTITIES,
        });
    }
    let mut w = Writer::with_capacity(count * 32 + 8);
    w.write_u32(count as u32);
    for (pos, be) in world.block_entities() {
        w.write_i32(pos.x);
        w.write_i32(pos.y);
        w.write_i32(pos.z);
        match be {
            BlockEntity::Container {
                kind,
                slots,
                custom_name,
                lock_key,
                double_partner,
                cooldown_ticks,
                disabled_slots,
                open_count,
            } => {
                w.write_u8(0);
                w.write_u8(*kind as u8);
                let slen = slots.len().min(MAX_SLOTS_PER_CONTAINER);
                w.write_u16(slen as u16);
                for s in slots.iter().take(slen) {
                    write_item(&mut w, s, 0)?;
                }
                write_opt_str(&mut w, custom_name, MAX_KEY_LEN)?;
                write_opt_str(&mut w, lock_key, MAX_KEY_LEN)?;
                if let Some(p) = double_partner {
                    w.write_u8(1);
                    w.write_i32(p.x);
                    w.write_i32(p.y);
                    w.write_i32(p.z);
                } else {
                    w.write_u8(0);
                }
                w.write_u16(*cooldown_ticks);
                w.write_u16(*disabled_slots);
                w.write_u16(*open_count);
            }
            BlockEntity::Furnace {
                kind,
                input,
                fuel,
                output,
                burn_time,
                burn_duration,
                cook_time,
                cook_total,
                stored_xp,
            } => {
                if !stored_xp.is_finite() {
                    return Err(SaveError::NonFiniteFloat {
                        field: "furnace.stored_xp",
                    });
                }
                w.write_u8(1);
                w.write_u8(*kind as u8);
                write_item(&mut w, input, 0)?;
                write_item(&mut w, fuel, 0)?;
                write_item(&mut w, output, 0)?;
                w.write_u16(*burn_time);
                w.write_u16(*burn_duration);
                w.write_u16(*cook_time);
                w.write_u16(*cook_total);
                let canon_xp = if *stored_xp == 0.0 { 0.0 } else { *stored_xp };
                w.write_f32("furnace.stored_xp", canon_xp)?;
            }
            BlockEntity::BrewingStand {
                bottles,
                ingredient,
                blaze_powder,
                fuel,
                brew_time,
            } => {
                w.write_u8(2);
                for b in bottles {
                    write_item(&mut w, b, 0)?;
                }
                write_item(&mut w, ingredient, 0)?;
                write_item(&mut w, blaze_powder, 0)?;
                w.write_u8(*fuel);
                w.write_u16(*brew_time);
            }
            BlockEntity::Sign {
                front_lines,
                back_lines,
                glowing,
                waxed,
                color,
            } => {
                w.write_u8(3);
                for l in front_lines {
                    write_str(&mut w, l, MAX_TEXT_LEN)?;
                }
                for l in back_lines {
                    write_str(&mut w, l, MAX_TEXT_LEN)?;
                }
                w.write_u8(u8::from(*glowing));
                w.write_u8(u8::from(*waxed));
                w.write_u8(*color);
            }
            BlockEntity::Banner {
                base_color,
                patterns,
            } => {
                w.write_u8(4);
                w.write_u8(*base_color);
                let plen = patterns.len().min(MAX_PATTERNS_PER_BANNER);
                w.write_u16(plen as u16);
                for (pk, pc) in patterns.iter().take(plen) {
                    write_str(&mut w, pk, MAX_KEY_LEN)?;
                    w.write_u8(*pc);
                }
            }
            BlockEntity::Lectern {
                book_title,
                pages,
                current_page,
            } => {
                w.write_u8(5);
                write_opt_str(&mut w, book_title, MAX_KEY_LEN)?;
                let plen = pages.len().min(MAX_PAGES_PER_BOOK);
                w.write_u16(plen as u16);
                for p in pages.iter().take(plen) {
                    write_str(&mut w, p, MAX_TEXT_LEN)?;
                }
                w.write_u16(*current_page);
            }
            BlockEntity::Jukebox {
                record_key,
                ticks_playing,
            } => {
                w.write_u8(6);
                write_opt_str(&mut w, record_key, MAX_KEY_LEN)?;
                w.write_u64(*ticks_playing);
            }
            BlockEntity::Bell {
                ringing_ticks,
                ring_direction,
            } => {
                w.write_u8(7);
                w.write_u8(*ringing_ticks);
                w.write_u8(*ring_direction);
            }
            BlockEntity::Beehive {
                bee_count,
                honey_level,
                flower_ticks,
            } => {
                w.write_u8(8);
                w.write_u8(*bee_count);
                w.write_u8(*honey_level);
                w.write_u32(*flower_ticks);
            }
            BlockEntity::Beacon {
                level,
                primary_effect,
                secondary_effect,
            } => {
                w.write_u8(9);
                w.write_u8(*level);
                write_opt_str(&mut w, primary_effect, MAX_KEY_LEN)?;
                write_opt_str(&mut w, secondary_effect, MAX_KEY_LEN)?;
            }
            BlockEntity::Conduit {
                active,
                frame_blocks,
                range,
            } => {
                w.write_u8(10);
                w.write_u8(u8::from(*active));
                w.write_u8(*frame_blocks);
                w.write_u8(*range);
            }
            BlockEntity::Bed { color, occupied } => {
                w.write_u8(11);
                w.write_u8(*color);
                w.write_u8(u8::from(*occupied));
            }
        }
    }
    Ok(w.into_inner())
}

/// Decodes `SECTION_TAG_BLOCK_ENTITIES` into a list of `(BlockPos, BlockEntity)`.
#[allow(clippy::too_many_lines)]
pub(crate) fn decode_block_entities(
    r: &mut Reader<'_>,
) -> Result<Vec<(BlockPos, BlockEntity)>, SaveError> {
    let count = r.read_u32()? as usize;
    if count > MAX_BLOCK_ENTITIES {
        return Err(SaveError::TooManyEntities {
            count,
            max: MAX_BLOCK_ENTITIES,
        });
    }
    let mut seen = HashSet::with_capacity(count.min(1024));
    let mut out = Vec::with_capacity(count.min(1024));
    for _ in 0..count {
        let x = r.read_i32()?;
        let y = r.read_i32()?;
        let z = r.read_i32()?;
        let pos = BlockPos::new(x, y, z);
        if !seen.insert(pos) {
            return Err(SaveError::DuplicateCommandPos { pos: [x, y, z] });
        }
        let kind_tag = r.read_u8()?;
        let be = match kind_tag {
            0 => {
                let k = r.read_u8()?;
                let kind = ContainerKind::from_u8(k).ok_or(SaveError::InvalidBool {
                    field: "container.kind",
                    value: k,
                })?;
                let slen = r.read_u16()? as usize;
                if slen > MAX_SLOTS_PER_CONTAINER {
                    return Err(SaveError::TooManyEntities {
                        count: slen,
                        max: MAX_SLOTS_PER_CONTAINER,
                    });
                }
                let mut slots = Vec::with_capacity(slen);
                for _ in 0..slen {
                    slots.push(read_item(r, 0)?);
                }
                let custom_name = read_opt_str(r, MAX_KEY_LEN)?;
                let lock_key = read_opt_str(r, MAX_KEY_LEN)?;
                let has_partner = r.read_u8()?;
                let double_partner = match has_partner {
                    0 => None,
                    1 => Some(BlockPos::new(r.read_i32()?, r.read_i32()?, r.read_i32()?)),
                    v => {
                        return Err(SaveError::InvalidBool {
                            field: "container.double_partner",
                            value: v,
                        });
                    }
                };
                let cooldown_ticks = r.read_u16()?;
                let disabled_slots = r.read_u16()?;
                let open_count = r.read_u16()?;
                BlockEntity::Container {
                    kind,
                    slots,
                    custom_name,
                    lock_key,
                    double_partner,
                    cooldown_ticks,
                    disabled_slots,
                    open_count,
                }
            }
            1 => {
                let k = r.read_u8()?;
                let kind = FurnaceBeKind::from_u8(k).ok_or(SaveError::InvalidBool {
                    field: "furnace.kind",
                    value: k,
                })?;
                let input = read_item(r, 0)?;
                let fuel = read_item(r, 0)?;
                let output = read_item(r, 0)?;
                let burn_time = r.read_u16()?;
                let burn_duration = r.read_u16()?;
                let cook_time = r.read_u16()?;
                let cook_total = r.read_u16()?;
                let stored_xp = r.read_f32("furnace.stored_xp")?;
                if !stored_xp.is_finite() {
                    return Err(SaveError::NonFiniteFloat {
                        field: "furnace.stored_xp",
                    });
                }
                BlockEntity::Furnace {
                    kind,
                    input,
                    fuel,
                    output,
                    burn_time,
                    burn_duration,
                    cook_time,
                    cook_total,
                    stored_xp: if stored_xp == 0.0 { 0.0 } else { stored_xp },
                }
            }
            2 => {
                let b0 = read_item(r, 0)?;
                let b1 = read_item(r, 0)?;
                let b2 = read_item(r, 0)?;
                let ingredient = read_item(r, 0)?;
                let blaze_powder = read_item(r, 0)?;
                let fuel = r.read_u8()?;
                let brew_time = r.read_u16()?;
                BlockEntity::BrewingStand {
                    bottles: [b0, b1, b2],
                    ingredient,
                    blaze_powder,
                    fuel,
                    brew_time,
                }
            }
            3 => {
                let front_lines = [
                    read_str(r, MAX_TEXT_LEN)?,
                    read_str(r, MAX_TEXT_LEN)?,
                    read_str(r, MAX_TEXT_LEN)?,
                    read_str(r, MAX_TEXT_LEN)?,
                ];
                let back_lines = [
                    read_str(r, MAX_TEXT_LEN)?,
                    read_str(r, MAX_TEXT_LEN)?,
                    read_str(r, MAX_TEXT_LEN)?,
                    read_str(r, MAX_TEXT_LEN)?,
                ];
                let glowing = read_bool(r, "sign.glowing")?;
                let waxed = read_bool(r, "sign.waxed")?;
                let color = r.read_u8()?;
                BlockEntity::Sign {
                    front_lines,
                    back_lines,
                    glowing,
                    waxed,
                    color,
                }
            }
            4 => {
                let base_color = r.read_u8()?;
                let plen = r.read_u16()? as usize;
                if plen > MAX_PATTERNS_PER_BANNER {
                    return Err(SaveError::TooManyEntities {
                        count: plen,
                        max: MAX_PATTERNS_PER_BANNER,
                    });
                }
                let mut patterns = Vec::with_capacity(plen);
                for _ in 0..plen {
                    let pk = read_str(r, MAX_KEY_LEN)?;
                    let pc = r.read_u8()?;
                    patterns.push((pk, pc));
                }
                BlockEntity::Banner {
                    base_color,
                    patterns,
                }
            }
            5 => {
                let book_title = read_opt_str(r, MAX_KEY_LEN)?;
                let plen = r.read_u16()? as usize;
                if plen > MAX_PAGES_PER_BOOK {
                    return Err(SaveError::TooManyEntities {
                        count: plen,
                        max: MAX_PAGES_PER_BOOK,
                    });
                }
                let mut pages = Vec::with_capacity(plen);
                for _ in 0..plen {
                    pages.push(read_str(r, MAX_TEXT_LEN)?);
                }
                let current_page = r.read_u16()?;
                BlockEntity::Lectern {
                    book_title,
                    pages,
                    current_page,
                }
            }
            6 => {
                let record_key = read_opt_str(r, MAX_KEY_LEN)?;
                let ticks_playing = r.read_u64()?;
                BlockEntity::Jukebox {
                    record_key,
                    ticks_playing,
                }
            }
            7 => {
                let ringing_ticks = r.read_u8()?;
                let ring_direction = r.read_u8()?;
                BlockEntity::Bell {
                    ringing_ticks,
                    ring_direction,
                }
            }
            8 => {
                let bee_count = r.read_u8()?;
                let honey_level = r.read_u8()?;
                let flower_ticks = r.read_u32()?;
                BlockEntity::Beehive {
                    bee_count,
                    honey_level,
                    flower_ticks,
                }
            }
            9 => {
                let level = r.read_u8()?;
                let primary_effect = read_opt_str(r, MAX_KEY_LEN)?;
                let secondary_effect = read_opt_str(r, MAX_KEY_LEN)?;
                BlockEntity::Beacon {
                    level,
                    primary_effect,
                    secondary_effect,
                }
            }
            10 => {
                let active = read_bool(r, "conduit.active")?;
                let frame_blocks = r.read_u8()?;
                let range = r.read_u8()?;
                BlockEntity::Conduit {
                    active,
                    frame_blocks,
                    range,
                }
            }
            11 => {
                let color = r.read_u8()?;
                let occupied = read_bool(r, "bed.occupied")?;
                BlockEntity::Bed { color, occupied }
            }
            v => {
                return Err(SaveError::InvalidBool {
                    field: "block_entity.kind",
                    value: v,
                });
            }
        };
        out.push((pos, be));
    }
    Ok(out)
}

fn read_bool(r: &mut Reader<'_>, field: &'static str) -> Result<bool, SaveError> {
    match r.read_u8()? {
        0 => Ok(false),
        1 => Ok(true),
        v => Err(SaveError::InvalidBool { field, value: v }),
    }
}
