//! Grass block random-tick spread and decay (Minecraft rules).
//!
//! Spread: source grass with effective brightness >= 9 above it makes
//! 4 attempts in a 3x5x3 box (dx/dz in -1..=1, dy in -3..=1); a dirt
//! target converts when it can survive (brightness above >= 4, cover
//! opacity <= 2, no fluid above).
//! Decay: grass under brightness < 4 with cover opacity > 2 reverts
//! to dirt. Effective brightness = max(block light, sky light minus
//! sky darkening), so night (darkening 11) stops spread.

use zc_registry::{builtin, Registry};
use zc_world::{BlockPos, World};

use crate::{commit_edit, is_loaded_in_bounds, BehaviorOutcome};

fn brightness_above(world: &World, pos: BlockPos, sky_darkening: u8) -> u8 {
    let Some(above) = pos.checked_offset(zc_world::Direction::Up) else {
        return 15;
    };
    if !is_loaded_in_bounds(world, above) {
        return 0;
    }
    let sky = world.get_sky_light(above).saturating_sub(sky_darkening);
    sky.max(world.get_block_light(above))
}

fn can_survive(world: &World, registry: &Registry, pos: BlockPos, sky_darkening: u8) -> bool {
    let Some(above) = pos.checked_offset(zc_world::Direction::Up) else {
        return true;
    };
    if !is_loaded_in_bounds(world, above) {
        return false;
    }
    let cover = world.get_block(above);
    if builtin::fluid_kind(cover).is_some() {
        return false;
    }
    let cover_opacity = registry.get(cover).map_or(15, |d| d.opacity);
    brightness_above(world, pos, sky_darkening) >= 4 && cover_opacity <= 2
}

/// One random tick on a grass/snowy-grass block. `next_bounded(bound)`
/// returns a uniform value in `0..bound` (caller owns the seeded RNG,
/// keeping behavior deterministic and replay-safe).
pub(crate) fn random_tick_grass(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    sky_darkening: u8,
    next_bounded: &mut dyn FnMut(u64) -> u64,
    outcome: &mut BehaviorOutcome,
) {
    if !can_survive(world, registry, pos, sky_darkening) {
        // Decay only when truly dark under an opaque cover; a fluid
        // cover also kills (deep water), matching can_survive failure
        // with brightness < 4 or opaque/fluid cover.
        let above = pos.checked_offset(zc_world::Direction::Up);
        let cover_opaque = above.is_some_and(|a| {
            is_loaded_in_bounds(world, a)
                && (builtin::fluid_kind(world.get_block(a)).is_some()
                    || registry.get(world.get_block(a)).map_or(15, |d| d.opacity) > 2)
        });
        if cover_opaque && brightness_above(world, pos, sky_darkening) < 4 {
            commit_edit(world, registry, pos, builtin::DIRT, outcome);
        }
        return;
    }
    if brightness_above(world, pos, sky_darkening) < 9 {
        return;
    }
    for _ in 0..4 {
        let dx = next_bounded(3) as i32 - 1;
        let dy = next_bounded(5) as i32 - 3;
        let dz = next_bounded(3) as i32 - 1;
        let (Some(tx), Some(ty), Some(tz)) = (
            pos.x.checked_add(dx),
            pos.y.checked_add(dy),
            pos.z.checked_add(dz),
        ) else {
            continue;
        };
        let target = BlockPos::new(tx, ty, tz);
        if !is_loaded_in_bounds(world, target) {
            continue;
        }
        if world.get_block(target) == builtin::DIRT
            && can_survive(world, registry, target, sky_darkening)
        {
            commit_edit(world, registry, target, builtin::GRASS_BLOCK, outcome);
        }
    }
}
