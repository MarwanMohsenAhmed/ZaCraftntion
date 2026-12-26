//! Wave 5 world growth and utility mechanics: ice/frosted ice melting, budding amethyst,
//! pointed dripstone growth & cauldron drip-fill, sculk spread, copper bulb flip-flop,
//! suspicious sand/gravel archaeology brushing, and spawner/trial spawner/vault stubs.

use zc_registry::builtin::{self, FluidKind};
use zc_registry::{BlockStateId, Registry};
use zc_world::{BlockPos, Direction, World};

use crate::{commit_edit, is_loaded_in_bounds, redstone, BehaviorOutcome, NEIGHBOR_ORDER};

/// Random-tick handler for `ICE`, `FROSTED_ICE`, `BUDDING_AMETHYST`, and `POINTED_DRIPSTONE`.
const ARCHAEOLOGY_LOOT: &[&str] = &[
    "zc:emerald",
    "zc:diamond",
    "zc:gold_nugget",
    "zc:coal",
    "zc:brick",
    "zc:sniffer_egg",
];

pub(crate) fn random_tick_world_growth(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: BlockStateId,
    next_bounded: &mut dyn FnMut(u64) -> u64,
    outcome: &mut BehaviorOutcome,
) {
    // 1. Frosted ice: ages 0 -> 1 -> 2 -> 3 -> water.
    if let Some(age) = builtin::frosted_ice_age(state) {
        if age < 3 {
            let _ = commit_edit(
                world,
                registry,
                pos,
                builtin::frosted_ice_state(age + 1),
                outcome,
            );
        } else {
            let _ = commit_edit(world, registry, pos, builtin::WATER, outcome);
        }
        return;
    }

    // 2. Ice: melts to water if any adjacent block has emission >= 12 (torch, glowstone, lava, fire).
    if state == builtin::ICE {
        let near_heat = NEIGHBOR_ORDER.iter().any(|&dir| {
            pos.checked_offset(dir)
                .filter(|&p| is_loaded_in_bounds(world, p))
                .and_then(|p| registry.get(world.get_block(p)))
                .is_some_and(|d| d.emission >= 12)
        });
        if near_heat {
            let _ = commit_edit(world, registry, pos, builtin::WATER, outcome);
        }
        return;
    }

    // 3. Budding amethyst: grows small -> medium -> large -> cluster on one random adjacent face.
    if state == builtin::BUDDING_AMETHYST {
        let dir = NEIGHBOR_ORDER[(next_bounded(6) as usize) % NEIGHBOR_ORDER.len()];
        if let Some(adj) = pos.checked_offset(dir) {
            if is_loaded_in_bounds(world, adj) {
                let cur = world.get_block(adj);
                let next = if cur.is_air() || cur == builtin::WATER {
                    Some(builtin::SMALL_AMETHYST_BUD)
                } else if cur == builtin::SMALL_AMETHYST_BUD {
                    Some(builtin::MEDIUM_AMETHYST_BUD)
                } else if cur == builtin::MEDIUM_AMETHYST_BUD {
                    Some(builtin::LARGE_AMETHYST_BUD)
                } else if cur == builtin::LARGE_AMETHYST_BUD {
                    Some(builtin::AMETHYST_CLUSTER)
                } else {
                    None
                };
                if let Some(n) = next {
                    let _ = commit_edit(world, registry, adj, n, outcome);
                }
            }
        }
        return;
    }

    // 4. Pointed dripstone: drip-fills cauldron below when water/lava sits above supporting dripstone block,
    //    or grows one block downward if water is above.
    if state == builtin::POINTED_DRIPSTONE || builtin::dripstone_props(state).is_some() {
        let fluid_above = find_dripstone_source_fluid(world, pos);
        if let Some(fluid) = fluid_above {
            // Try filling a cauldron up to 10 blocks below.
            for dy in 1..=10 {
                let check = BlockPos::new(pos.x, pos.y - dy, pos.z);
                if !is_loaded_in_bounds(world, check) {
                    break;
                }
                let s = world.get_block(check);
                if s.is_air() {
                    continue;
                }
                if let Some((kind, level)) = builtin::cauldron_props(s) {
                    let next_cauldron = match (fluid, kind, level) {
                        (FluidKind::Water, 0, _) => Some(builtin::cauldron_state(1, 1)),
                        (FluidKind::Water, 1, lvl) if lvl < 3 => {
                            Some(builtin::cauldron_state(1, lvl + 1))
                        }
                        (FluidKind::Lava, 0, _) => Some(builtin::cauldron_state(2, 3)),
                        _ => None,
                    };
                    if let Some(nc) = next_cauldron {
                        let _ = commit_edit(world, registry, check, nc, outcome);
                        return;
                    }
                }
                break;
            }
            // Otherwise if water is above and space directly below is air, grow dripstone downward.
            if matches!(fluid, FluidKind::Water) {
                if let Some(below) = pos.checked_offset(Direction::Down) {
                    if is_loaded_in_bounds(world, below) && world.get_block(below).is_air() {
                        let _ = commit_edit(
                            world,
                            registry,
                            below,
                            builtin::POINTED_DRIPSTONE,
                            outcome,
                        );
                    }
                }
            }
        }
    }
}

/// Checks if a pointed dripstone stalactite hangs beneath a block with water or lava directly above it.
#[must_use]
fn find_dripstone_source_fluid(world: &World, pos: BlockPos) -> Option<FluidKind> {
    let mut cur = pos;
    for _ in 0..8 {
        let above = cur.checked_offset(Direction::Up)?;
        if !is_loaded_in_bounds(world, above) {
            return None;
        }
        let s = world.get_block(above);
        if s == builtin::POINTED_DRIPSTONE || builtin::dripstone_props(s).is_some() {
            cur = above;
            continue;
        }
        // `above` is the ceiling block (e.g. dripstone_block); check fluid directly on top of it.
        let fluid_pos = above.checked_offset(Direction::Up)?;
        if !is_loaded_in_bounds(world, fluid_pos) {
            return None;
        }
        let fs = world.get_block(fluid_pos);
        if builtin::is_water_bearing(fs) {
            return Some(FluidKind::Water);
        }
        if matches!(builtin::fluid_kind(fs), Some(FluidKind::Lava)) {
            return Some(FluidKind::Lava);
        }
        return None;
    }
    None
}

/// Sculk catalyst spread stub: converts up to `charge` nearby stone/dirt/deepslate/tuff
/// blocks around `origin` into `SCULK` and places `SCULK_VEIN` on adjacent exposed air.
pub fn spread_sculk(
    world: &mut World,
    registry: &Registry,
    origin: BlockPos,
    charge: usize,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    let mut remaining = charge;
    for dy in -1..=1 {
        for dx in -2..=2 {
            for dz in -2..=2 {
                if remaining == 0 {
                    return outcome;
                }
                let p = BlockPos::new(origin.x + dx, origin.y + dy, origin.z + dz);
                if !is_loaded_in_bounds(world, p) {
                    continue;
                }
                let s = world.get_block(p);
                let convertible = matches!(
                    s,
                    builtin::STONE
                        | builtin::DIRT
                        | builtin::GRASS_BLOCK
                        | builtin::DEEPSLATE
                        | builtin::TUFF
                        | builtin::ANDESITE
                        | builtin::DIORITE
                        | builtin::GRANITE
                );
                if convertible && commit_edit(world, registry, p, builtin::SCULK, &mut outcome) {
                    remaining -= 1;
                    if let Some(above) = p.checked_offset(Direction::Up) {
                        if is_loaded_in_bounds(world, above) && world.get_block(above).is_air() {
                            let _ = commit_edit(
                                world,
                                registry,
                                above,
                                builtin::SCULK_VEIN,
                                &mut outcome,
                            );
                        }
                    }
                }
            }
        }
    }
    outcome
}

/// Immediate/scheduled redstone rising-edge flip-flop update for any of the 8 copper bulb variants.
///
/// On a rising edge (`!was_powered && now_powered`), toggles `lit`.
/// On a falling edge (`was_powered && !now_powered`), clears `powered` while keeping `lit`.
pub fn step_copper_bulb(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: BlockStateId,
    outcome: &mut BehaviorOutcome,
) {
    let Some((base_id, lit, was_powered)) = builtin::copper_bulb_props(state) else {
        return;
    };
    let now_powered = redstone::is_position_powered(world, registry, pos);
    let next_lit = if !was_powered && now_powered {
        !lit
    } else {
        lit
    };
    if next_lit != lit || now_powered != was_powered {
        if let Some(next_state) = builtin::copper_bulb_state(base_id, next_lit, now_powered) {
            let _ = commit_edit(world, registry, pos, next_state, outcome);
        }
    }
}

/// Brushes `SUSPICIOUS_SAND` or `SUSPICIOUS_GRAVEL`: advances `dusted` `0 -> 1 -> 2 -> 3`,
/// and on brushing stage 3 converts the block into regular `SAND`/`GRAVEL` and returns
/// a deterministic archaeological loot item key.
pub fn brush_suspicious(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
) -> Option<(BlockStateId, Option<&'static str>)> {
    if !is_loaded_in_bounds(world, pos) {
        return None;
    }
    let state = world.get_block(pos);
    let (base_id, dusted) = builtin::suspicious_props(state)?;
    if dusted < 3 {
        let next = builtin::suspicious_state(base_id, dusted + 1)?;
        world.set_block(pos, next, registry).ok()?;
        Some((next, None))
    } else {
        let final_block = if base_id == 1372 {
            builtin::SAND
        } else {
            builtin::GRAVEL
        };
        world.set_block(pos, final_block, registry).ok()?;
        let hash = (pos.x.wrapping_mul(73_856_093)
            ^ pos.y.wrapping_mul(19_349_663)
            ^ pos.z.wrapping_mul(83_492_791))
        .unsigned_abs() as usize;
        Some((
            final_block,
            Some(ARCHAEOLOGY_LOOT[hash % ARCHAEOLOGY_LOOT.len()]),
        ))
    }
}

/// God-lite spawner / trial spawner tick stub: returns `Some(mob_key)` when `pos` holds
/// a `SPAWNER` or `TRIAL_SPAWNER` and `player_dist_sq <= 256.0` (16-block activation radius)
/// and `cooldown_ticks == 0`.
#[must_use]
pub fn tick_spawner_stub(
    world: &World,
    pos: BlockPos,
    player_dist_sq: f64,
    cooldown_ticks: u32,
) -> Option<&'static str> {
    if !is_loaded_in_bounds(world, pos) || cooldown_ticks > 0 || player_dist_sq > 256.0 {
        return None;
    }
    let state = world.get_block(pos);
    if state == builtin::SPAWNER {
        Some("zc:zombie")
    } else if state == builtin::TRIAL_SPAWNER {
        Some("zc:breeze")
    } else {
        None
    }
}

/// God-lite vault unlock stub: returns deterministic loot when unlocking a `VAULT` with a trial key.
#[must_use]
pub fn unlock_vault_stub(world: &World, pos: BlockPos, ominous: bool) -> Option<&'static str> {
    if !is_loaded_in_bounds(world, pos) || world.get_block(pos) != builtin::VAULT {
        return None;
    }
    if ominous {
        Some("zc:heavy_core")
    } else {
        Some("zc:emerald")
    }
}
