//! Light transfer rules for sky and block light channels.

use zc_registry::{face_mask, BlockStateId, Registry};
use zc_world::{Direction, MAX_LIGHT};

/// Light channel selector.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum LightChannel {
    Sky,
    Block,
}

/// Compact lighting-relevant properties extracted from `BlockDef`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) struct BlockLightProps {
    pub(crate) opacity: u8,
    pub(crate) emission: u8,
    pub(crate) face_occlusion: u8,
}

impl BlockLightProps {
    /// Virtual open-sky / air-like properties (transparent, non-occluding, non-emitting).
    pub(crate) const OPEN_AIR: Self = Self {
        opacity: 0,
        emission: 0,
        face_occlusion: face_mask::NONE,
    };

    #[inline]
    pub(crate) fn from_registry(registry: &Registry, id: BlockStateId) -> Self {
        match registry.get(id) {
            Some(def) => Self {
                opacity: def.opacity,
                emission: def.emission,
                face_occlusion: def.face_occlusion,
            },
            None => Self::OPEN_AIR,
        }
    }

    #[inline]
    pub(crate) const fn occludes_face(self, mask: u8) -> bool {
        mask != 0 && (self.face_occlusion & mask) == mask
    }
}

/// Sky light transferred from cell `a` (at `level_a`) to adjacent cell `b` in direction `dir`.
#[inline]
pub(crate) const fn transfer_sky(
    a: BlockLightProps,
    level_a: u8,
    b: BlockLightProps,
    dir: Direction,
) -> u8 {
    if level_a == 0 {
        return 0;
    }
    if a.occludes_face(dir.face_mask()) || b.occludes_face(dir.opposite().face_mask()) {
        return 0;
    }
    if matches!(dir, Direction::Down) && level_a == MAX_LIGHT && b.opacity == 0 {
        return MAX_LIGHT;
    }
    let cost = if b.opacity > 1 { b.opacity } else { 1 };
    level_a.saturating_sub(cost)
}

/// Sky light entering cell `b` straight down from the virtual sky layer (`y = MAX_Y + 1`, level 15)
/// or from an open-sky column cell above it.
#[inline]
pub(crate) const fn virtual_sky_entry(b: BlockLightProps) -> u8 {
    transfer_sky(BlockLightProps::OPEN_AIR, MAX_LIGHT, b, Direction::Down)
}

/// Block light transferred from cell `a` (at `level_a`) to adjacent cell `b` in direction `dir`.
///
/// A block's own `emission` radiates from its outer surface even if `a` occludes the exit face
/// (e.g. full-cube emitters such as glowstone or lit redstone lamps), whereas pass-through light
/// from other sources is blocked by `a`'s exit face occlusion. Entry face occlusion on `b` always
/// blocks incoming light.
#[inline]
pub(crate) const fn transfer_block(
    a: BlockLightProps,
    level_a: u8,
    b: BlockLightProps,
    dir: Direction,
) -> u8 {
    if b.occludes_face(dir.opposite().face_mask()) {
        return 0;
    }
    let out_level = if a.occludes_face(dir.face_mask()) || a.emission > level_a {
        a.emission
    } else {
        level_a
    };
    if out_level == 0 {
        return 0;
    }
    let cost = if b.opacity > 1 { b.opacity } else { 1 };
    out_level.saturating_sub(cost)
}
