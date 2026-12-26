//! Copper random-tick oxidation with Java neighbor-stage weighting.

use zc_registry::builtin::{self, CopperStage};
use zc_registry::Registry;
use zc_world::{BlockPos, World};

use crate::doors::door_partner_pos;
use crate::{commit_edit, is_loaded_in_bounds, BehaviorOutcome};

/// Runs one random tick on an un-waxed copper block at `pos`.
///
/// Implements Minecraft Java's oxidation rules:
/// - Base attempt chance `64 / 1125` (~5.69%) per random tick.
/// - Scans all blocks within Manhattan distance `<= 4` (`|dx| + |dy| + |dz| <= 4`):
///   - If any neighboring un-waxed copper block has a *lower* oxidation stage,
///     oxidation is blocked this tick.
///   - Otherwise counts `same` and `higher` stage copper neighbors and scales
///     the progression probability by `((higher + 1) / (higher + same + 1))^2 * m`
///     where `m = 0.75` for `Unaffected` and `1.0` for `Exposed` / `Weathered`.
/// - When a copper door oxidizes, its partner half oxidizes atomically too.
pub(crate) fn random_tick_copper(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    next_bounded: &mut dyn FnMut(u64) -> u64,
    outcome: &mut BehaviorOutcome,
) {
    let state = world.get_block(pos);
    let Some(stage) = builtin::copper_oxidation_stage(state) else {
        return;
    };
    let Some(next_state) = builtin::copper_next_oxidized(state) else {
        return;
    };

    // Base Minecraft chance: 64 / 1125.
    if next_bounded(1125) >= 64 {
        return;
    }

    let mut same: u64 = 0;
    let mut higher: u64 = 0;
    for dx in -4..=4_i32 {
        for dy in -4..=4_i32 {
            for dz in -4..=4_i32 {
                let dist = dx.abs() + dy.abs() + dz.abs();
                if dist == 0 || dist > 4 {
                    continue;
                }
                let n_pos = BlockPos::new(pos.x + dx, pos.y + dy, pos.z + dz);
                if !is_loaded_in_bounds(world, n_pos) {
                    continue;
                }
                let Some(n_stage) = builtin::copper_oxidation_stage(world.get_block(n_pos)) else {
                    continue;
                };
                if n_stage < stage {
                    return;
                }
                if n_stage > stage {
                    higher += 1;
                } else {
                    same += 1;
                }
            }
        }
    }

    // Integer fixed-point probability out of 10_000:
    // ratio = (higher + 1) / (higher + same + 1)
    // p = ratio^2 * (7500 if Unaffected else 10000)
    let num = higher + 1;
    let den = higher + same + 1;
    let modifier: u64 = if stage == CopperStage::Unaffected {
        7_500
    } else {
        10_000
    };
    let threshold = (num * num * modifier) / (den * den);
    if next_bounded(10_000) >= threshold {
        return;
    }

    if commit_edit(world, registry, pos, next_state, outcome) {
        // Keep two-cell copper doors synchronized when either half oxidizes.
        if let Some(dp) = builtin::door_props(state) {
            if let Some(partner_pos) = door_partner_pos(pos, dp.half) {
                if is_loaded_in_bounds(world, partner_pos) {
                    let partner_state = world.get_block(partner_pos);
                    if let Some(next_partner) = builtin::copper_next_oxidized(partner_state) {
                        let _ = commit_edit(world, registry, partner_pos, next_partner, outcome);
                    }
                }
            }
        }
    }
}
