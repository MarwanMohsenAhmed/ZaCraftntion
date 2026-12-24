use crate::error::ReplayError;
use crate::{HOTBAR_SLOTS, MAX_EDITS_PER_FRAME, MAX_ENTITIES_PER_FRAME, MAX_KEY_LEN};
use zc_save::{PlayerSave, SaveMetadata};
use zc_world::{BlockPos, World};

/// Per-tick player state recorded in a replay delta frame.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayerFrame {
    /// `feet`.
    pub feet: [f64; 3],
    /// `yaw`.
    pub yaw: f64,
    /// `pitch`.
    pub pitch: f64,
    /// `fly`.
    pub fly: bool,
    /// `selected_slot`.
    pub selected_slot: u8,
    /// `health`.
    pub health: f32,
}

impl PlayerFrame {
    /// Constructs a `PlayerFrame` from a `zc_save::PlayerSave` (used as fallback when no
    /// delta frame exists at or before the requested seek tick).
    #[must_use]
    pub const fn from_player_save(save: &PlayerSave) -> Self {
        Self {
            feet: save.feet,
            yaw: save.yaw,
            pitch: save.pitch,
            fly: save.fly,
            selected_slot: save.selected_slot,
            health: save.health,
        }
    }
}

/// Per-tick entity snapshot recorded in a replay delta frame.
#[derive(Clone, Debug, PartialEq)]
pub struct EntityFrame {
    /// `id`.
    pub id: u64,
    /// `kind_key`.
    pub kind_key: String,
    /// `feet`.
    pub feet: [f64; 3],
    /// `yaw`.
    pub yaw: f64,
    /// `health`.
    pub health: f32,
    /// `hurt_flash`.
    pub hurt_flash: u8,
}

/// Single block state change applied during a recorded tick, identified by registry key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockEditFrame {
    /// `pos`.
    pub pos: BlockPos,
    /// `new_state_key`.
    pub new_state_key: String,
}

/// Delta frame recorded for a single simulation tick.
#[derive(Clone, Debug, PartialEq)]
pub struct ReplayFrame {
    /// `tick`.
    pub tick: u64,
    /// `day_ticks`.
    pub day_ticks: u64,
    /// `player`.
    pub player: PlayerFrame,
    /// `entities`.
    pub entities: Vec<EntityFrame>,
    /// `edits`.
    pub edits: Vec<BlockEditFrame>,
}

/// Reconstructed state returned by `Replay::seek(tick)`.
#[derive(Clone, Debug)]
pub struct ReplayState {
    /// `world`.
    pub world: World,
    /// `meta`.
    pub meta: SaveMetadata,
    /// `player`.
    pub player: PlayerFrame,
    /// `entities`.
    pub entities: Vec<EntityFrame>,
    /// `day_ticks`.
    pub day_ticks: u64,
    /// `tick`.
    pub tick: u64,
}

/// Validates that `v` is finite and canonicalizes `-0.0` to `+0.0`.
pub(crate) fn canon_f64(v: f64, field: &'static str) -> Result<f64, ReplayError> {
    if !v.is_finite() {
        return Err(ReplayError::NonFiniteFloat { field });
    }
    Ok(if v == 0.0 { 0.0 } else { v })
}

/// Validates that `v` is finite and canonicalizes `-0.0` to `+0.0`.
pub(crate) fn canon_f32(v: f32, field: &'static str) -> Result<f32, ReplayError> {
    if !v.is_finite() {
        return Err(ReplayError::NonFiniteFloat { field });
    }
    Ok(if v == 0.0 { 0.0 } else { v })
}

/// Validates `<namespace>:<name>` syntax matching `zc-registry` and `zc-save`.
pub(crate) fn validate_key(key: &str, field: &'static str) -> Result<(), ReplayError> {
    if key.is_empty() {
        return Err(ReplayError::EmptyKey { field });
    }
    if key.len() > MAX_KEY_LEN {
        return Err(ReplayError::StringTooLong {
            field,
            len: key.len(),
            max: MAX_KEY_LEN,
        });
    }
    let mut parts = key.split(':');
    let ns = match parts.next() {
        Some(s) if !s.is_empty() => s,
        _ => {
            return Err(ReplayError::InvalidKey {
                field,
                key: key.to_owned(),
            });
        }
    };
    let name = match parts.next() {
        Some(s) if !s.is_empty() => s,
        _ => {
            return Err(ReplayError::InvalidKey {
                field,
                key: key.to_owned(),
            });
        }
    };
    if parts.next().is_some() {
        return Err(ReplayError::InvalidKey {
            field,
            key: key.to_owned(),
        });
    }
    let ns_ok = ns
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'.' | b'-'));
    let name_ok = name.bytes().all(|b| {
        b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'.' | b'/' | b'-')
    });
    if !ns_ok || !name_ok {
        return Err(ReplayError::InvalidKey {
            field,
            key: key.to_owned(),
        });
    }
    Ok(())
}

/// Validates and canonicalizes a `PlayerFrame`.
pub(crate) fn validate_player_frame(player: &PlayerFrame) -> Result<PlayerFrame, ReplayError> {
    let feet = [
        canon_f64(player.feet[0], "player.feet")?,
        canon_f64(player.feet[1], "player.feet")?,
        canon_f64(player.feet[2], "player.feet")?,
    ];
    let yaw = canon_f64(player.yaw, "player.yaw")?;
    let pitch = canon_f64(player.pitch, "player.pitch")?;
    if usize::from(player.selected_slot) >= HOTBAR_SLOTS {
        return Err(ReplayError::InvalidSelectedSlot {
            slot: player.selected_slot,
        });
    }
    let health = canon_f32(player.health, "player.health")?;
    if health < 0.0 {
        return Err(ReplayError::NegativeValue {
            field: "player.health",
        });
    }
    Ok(PlayerFrame {
        feet,
        yaw,
        pitch,
        fly: player.fly,
        selected_slot: player.selected_slot,
        health,
    })
}

/// Validates and canonicalizes an `EntityFrame`.
pub(crate) fn validate_entity_frame(entity: &EntityFrame) -> Result<EntityFrame, ReplayError> {
    validate_key(&entity.kind_key, "entity.kind_key")?;
    let feet = [
        canon_f64(entity.feet[0], "entity.feet")?,
        canon_f64(entity.feet[1], "entity.feet")?,
        canon_f64(entity.feet[2], "entity.feet")?,
    ];
    let yaw = canon_f64(entity.yaw, "entity.yaw")?;
    let health = canon_f32(entity.health, "entity.health")?;
    if health < 0.0 {
        return Err(ReplayError::NegativeValue {
            field: "entity.health",
        });
    }
    Ok(EntityFrame {
        id: entity.id,
        kind_key: entity.kind_key.clone(),
        feet,
        yaw,
        health,
        hurt_flash: entity.hurt_flash,
    })
}

/// Validates and canonicalizes a complete `ReplayFrame`.
pub(crate) fn validate_replay_frame(mut frame: ReplayFrame) -> Result<ReplayFrame, ReplayError> {
    if frame.entities.len() > MAX_ENTITIES_PER_FRAME {
        return Err(ReplayError::TooManyEntitiesInFrame {
            count: frame.entities.len(),
            max: MAX_ENTITIES_PER_FRAME,
        });
    }
    if frame.edits.len() > MAX_EDITS_PER_FRAME {
        return Err(ReplayError::TooManyEditsInFrame {
            count: frame.edits.len(),
            max: MAX_EDITS_PER_FRAME,
        });
    }
    frame.player = validate_player_frame(&frame.player)?;
    let mut prev_id: Option<u64> = None;
    for ent in &mut frame.entities {
        if let Some(prev) = prev_id {
            if ent.id <= prev {
                return Err(ReplayError::EntitiesNotSorted {
                    previous_id: prev,
                    got_id: ent.id,
                });
            }
        }
        prev_id = Some(ent.id);
        *ent = validate_entity_frame(ent)?;
    }
    for edit in &frame.edits {
        validate_key(&edit.new_state_key, "edit.new_state_key")?;
    }
    Ok(frame)
}
