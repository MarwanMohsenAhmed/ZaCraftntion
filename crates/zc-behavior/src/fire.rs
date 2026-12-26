//! Wave 5 fire engine: regular fire spread/burnout/extinguish, soul fire support,
//! ignition helper, and campfire cooking stub.

use zc_registry::builtin;
use zc_registry::{BlockStateId, Registry};
use zc_world::{BlockPos, Direction, World};

use crate::{commit_edit, is_loaded_in_bounds, BehaviorOutcome, NEIGHBOR_ORDER};

/// Default campfire cooking duration in game ticks (30 seconds at 20 TPS).
pub const CAMPFIRE_COOK_TICKS: u16 = 600;
/// Maximum simultaneous food slots on a campfire.
pub const CAMPFIRE_MAX_SLOTS: usize = 4;

/// Returns `true` if `state` is soul sand or soul soil (supports `SOUL_FIRE` and infinite burn).
#[must_use]
pub const fn is_soul_fire_base(state: BlockStateId) -> bool {
    state.get() == builtin::SOUL_SAND.get() || state.get() == builtin::SOUL_SOIL.get()
}

/// Returns `true` if `state` burns forever (netherrack, magma block).
#[must_use]
pub const fn is_infinite_burn_base(state: BlockStateId) -> bool {
    state.get() == builtin::NETHERRACK.get() || state.get() == builtin::MAGMA_BLOCK.get()
}

/// Returns `true` if `pos` has an adjacent water-bearing block (extinguishes fire).
#[must_use]
pub fn touches_water(world: &World, pos: BlockPos) -> bool {
    NEIGHBOR_ORDER.iter().any(|&dir| {
        pos.checked_offset(dir)
            .filter(|&p| is_loaded_in_bounds(world, p))
            .is_some_and(|p| builtin::is_water_bearing(world.get_block(p)))
    })
}

/// Returns `true` if `pos` can sustain regular fire (solid below or flammable neighbor).
#[must_use]
pub fn has_fire_support(world: &World, registry: &Registry, pos: BlockPos) -> bool {
    if let Some(below) = pos.checked_offset(Direction::Down) {
        if is_loaded_in_bounds(world, below)
            && registry
                .get(world.get_block(below))
                .is_some_and(|d| d.is_full_cube() && d.has_collision)
        {
            return true;
        }
    }
    NEIGHBOR_ORDER.iter().any(|&dir| {
        pos.checked_offset(dir)
            .filter(|&p| is_loaded_in_bounds(world, p))
            .and_then(|p| registry.get(world.get_block(p)))
            .is_some_and(|d| d.props.ignite_odds > 0)
    })
}

/// Ignites `pos` (if air): places `SOUL_FIRE` above soul sand/soil, otherwise `FIRE`.
pub fn ignite_at(world: &mut World, registry: &Registry, pos: BlockPos) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    if !is_loaded_in_bounds(world, pos) || !world.get_block(pos).is_air() {
        return outcome;
    }
    if touches_water(world, pos) {
        return outcome;
    }
    let below_soul = pos
        .checked_offset(Direction::Down)
        .filter(|&b| is_loaded_in_bounds(world, b))
        .is_some_and(|b| is_soul_fire_base(world.get_block(b)));
    if below_soul {
        let _ = commit_edit(world, registry, pos, builtin::SOUL_FIRE, &mut outcome);
    } else if has_fire_support(world, registry, pos) {
        let _ = commit_edit(world, registry, pos, builtin::FIRE, &mut outcome);
    }
    outcome
}

/// Immediate neighbor-update check for `FIRE` and `SOUL_FIRE` (support + water extinguish).
pub(crate) fn check_fire_immediate(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: BlockStateId,
    outcome: &mut BehaviorOutcome,
) -> bool {
    if state == builtin::SOUL_FIRE {
        let ok = !touches_water(world, pos)
            && pos
                .checked_offset(Direction::Down)
                .filter(|&b| is_loaded_in_bounds(world, b))
                .is_some_and(|b| is_soul_fire_base(world.get_block(b)));
        if !ok {
            return commit_edit(world, registry, pos, builtin::AIR, outcome);
        }
        return false;
    }
    if builtin::fire_age(state).is_some()
        && (touches_water(world, pos) || !has_fire_support(world, registry, pos))
    {
        return commit_edit(world, registry, pos, builtin::AIR, outcome);
    }
    false
}

/// Deterministic fire tick: ages fire `0..=15`, burns adjacent blocks with `burn_odds > 0`,
/// spreads to adjacent air cells next to flammable blocks (`ignite_odds > 0`), and extinguishes
/// when expired unless burning on netherrack/magma.
pub fn tick_fire(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    next_bounded: &mut dyn FnMut(u64) -> u64,
    outcome: &mut BehaviorOutcome,
) {
    if !is_loaded_in_bounds(world, pos) {
        return;
    }
    let state = world.get_block(pos);
    let Some(age) = builtin::fire_age(state) else {
        return;
    };
    if touches_water(world, pos) || !has_fire_support(world, registry, pos) {
        let _ = commit_edit(world, registry, pos, builtin::AIR, outcome);
        return;
    }

    let infinite = pos
        .checked_offset(Direction::Down)
        .filter(|&b| is_loaded_in_bounds(world, b))
        .is_some_and(|b| is_infinite_burn_base(world.get_block(b)));

    // 1. Try burning adjacent flammable blocks (`burn_odds > 0`).
    for dir in NEIGHBOR_ORDER {
        let Some(n_pos) = pos.checked_offset(dir) else {
            continue;
        };
        if !is_loaded_in_bounds(world, n_pos) {
            continue;
        }
        let n_state = world.get_block(n_pos);
        if n_state == builtin::TNT {
            let _ = commit_edit(world, registry, n_pos, builtin::TNT_PRIMED, outcome);
            continue;
        }
        let burn_odds = registry.get(n_state).map_or(0, |d| d.props.burn_odds);
        if burn_odds > 0 && next_bounded(300) < u64::from(burn_odds) {
            let replacement = if next_bounded(2) == 0 {
                builtin::fire_state(age.min(15))
            } else {
                builtin::AIR
            };
            let _ = commit_edit(world, registry, n_pos, replacement, outcome);
        }
    }

    // 2. Try spreading to nearby air cells adjacent to flammable blocks (`ignite_odds > 0`).
    for dx in -1..=1 {
        for dz in -1..=1 {
            for dy in -1..=2 {
                if dx == 0 && dy == 0 && dz == 0 {
                    continue;
                }
                let target = BlockPos::new(pos.x + dx, pos.y + dy, pos.z + dz);
                if !is_loaded_in_bounds(world, target)
                    || !world.get_block(target).is_air()
                    || touches_water(world, target)
                {
                    continue;
                }
                let max_ignite = NEIGHBOR_ORDER
                    .iter()
                    .filter_map(|&d| target.checked_offset(d))
                    .filter(|&p| is_loaded_in_bounds(world, p))
                    .filter_map(|p| registry.get(world.get_block(p)))
                    .map(|d| d.props.ignite_odds)
                    .max()
                    .unwrap_or(0);
                if max_ignite > 0 && next_bounded(200) < u64::from(max_ignite) {
                    let new_age = (age + 1).min(15);
                    let _ = commit_edit(
                        world,
                        registry,
                        target,
                        builtin::fire_state(new_age),
                        outcome,
                    );
                }
            }
        }
    }

    // 3. Age / burnout.
    if !infinite {
        let next_age = age.saturating_add(1 + (next_bounded(3) as u8));
        if next_age >= 15 {
            let _ = commit_edit(world, registry, pos, builtin::AIR, outcome);
        } else {
            let _ = commit_edit(world, registry, pos, builtin::fire_state(next_age), outcome);
        }
    }
}

/// One cooking slot on a campfire (deterministic stub).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CampfireCookSlot {
    /// Raw food item key (e.g. `"zc:beef"`).
    pub raw_key: String,
    /// Cooked output item key (e.g. `"zc:cooked_beef"`).
    pub cooked_key: String,
    /// Remaining cook ticks until completion.
    pub ticks_remaining: u16,
}

/// Deterministic campfire cooking recipe table.
#[must_use]
pub fn campfire_cook_recipe(raw_key: &str) -> Option<&'static str> {
    match raw_key {
        "zc:beef" => Some("zc:cooked_beef"),
        "zc:porkchop" => Some("zc:cooked_porkchop"),
        "zc:chicken" => Some("zc:cooked_chicken"),
        "zc:mutton" => Some("zc:cooked_mutton"),
        "zc:rabbit" => Some("zc:cooked_rabbit"),
        "zc:cod" => Some("zc:cooked_cod"),
        "zc:salmon" => Some("zc:cooked_salmon"),
        "zc:potato" => Some("zc:baked_potato"),
        "zc:kelp" => Some("zc:dried_kelp"),
        _ => None,
    }
}

/// Attempts to place one raw food item onto a campfire slot list (max 4 slots).
pub fn add_campfire_item(slots: &mut Vec<CampfireCookSlot>, raw_key: &str) -> bool {
    if slots.len() >= CAMPFIRE_MAX_SLOTS {
        return false;
    }
    let Some(cooked) = campfire_cook_recipe(raw_key) else {
        return false;
    };
    slots.push(CampfireCookSlot {
        raw_key: raw_key.to_owned(),
        cooked_key: cooked.to_owned(),
        ticks_remaining: CAMPFIRE_COOK_TICKS,
    });
    true
}

/// Advances all cooking slots on a lit campfire by `ticks`, returning completed cooked item keys.
pub fn tick_campfire_slots(
    slots: &mut Vec<CampfireCookSlot>,
    lit: bool,
    ticks: u16,
) -> Vec<String> {
    if !lit {
        return Vec::new();
    }
    let mut completed = Vec::new();
    let mut i = 0;
    while i < slots.len() {
        slots[i].ticks_remaining = slots[i].ticks_remaining.saturating_sub(ticks);
        if slots[i].ticks_remaining == 0 {
            let done = slots.remove(i);
            completed.push(done.cooked_key);
        } else {
            i += 1;
        }
    }
    completed
}
