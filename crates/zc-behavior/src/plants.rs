//! Wave 5 crops, vertical plants, aquatic flora, eggs, vines, mushrooms, moss,
//! azalea, eyeblossom, and soil spread behavior.

use zc_registry::builtin::{self, FluidKind};
use zc_registry::{BlockStateId, Registry};
use zc_world::{BlockPos, Direction, World};

use crate::{commit_edit, is_loaded_in_bounds, BehaviorOutcome, HORIZONTAL_DIRECTIONS};

/// Maximum natural growth height for sugar cane and cactus.
pub const MAX_REED_HEIGHT: i32 = 3;
/// Maximum natural growth height for bamboo.
pub const MAX_BAMBOO_HEIGHT: i32 = 16;

/// Returns `true` if `state` is a valid soil for farmland-based crops.
#[must_use]
pub fn is_farmland(state: BlockStateId) -> bool {
    builtin::farmland_moisture(state).is_some()
}

/// Returns `true` if `state` is a valid soil for sweet berry bushes, bamboo, moss, etc.
#[must_use]
pub fn is_plant_soil(state: BlockStateId) -> bool {
    matches!(
        state,
        builtin::DIRT
            | builtin::GRASS_BLOCK
            | builtin::GRASS_BLOCK_SNOWY
            | builtin::PODZOL
            | builtin::PODZOL_SNOWY
            | builtin::COARSE_DIRT
            | builtin::ROOTED_DIRT
            | builtin::MOSS_BLOCK
            | builtin::PALE_MOSS_BLOCK
            | builtin::MYCELIUM
    ) || is_farmland(state)
}

/// Returns `true` if `state` is sand or red sand (valid for cactus/sugar cane/turtle eggs).
#[must_use]
pub fn is_sand_like(state: BlockStateId) -> bool {
    matches!(state, builtin::SAND | builtin::RED_SAND)
}

/// Returns `true` if any horizontal neighbor of `pos` is water-bearing or frosted ice.
#[must_use]
pub fn has_adjacent_water(world: &World, pos: BlockPos) -> bool {
    HORIZONTAL_DIRECTIONS.iter().any(|&dir| {
        pos.checked_offset(dir)
            .filter(|&p| is_loaded_in_bounds(world, p))
            .is_some_and(|p| {
                let s = world.get_block(p);
                builtin::is_water_bearing(s) || builtin::frosted_ice_age(s).is_some()
            })
    })
}

/// Counts contiguous identical blocks downward starting at `pos` (inclusive).
#[must_use]
fn column_height_below(world: &World, pos: BlockPos, target: BlockStateId) -> i32 {
    let mut h = 1;
    let mut cur = pos;
    while h < 20 {
        let Some(below) = cur.checked_offset(Direction::Down) else {
            break;
        };
        if !is_loaded_in_bounds(world, below) || world.get_block(below) != target {
            break;
        }
        h += 1;
        cur = below;
    }
    h
}

/// Random-tick handler for all Wave 5 crops, vertical plants, eggs, vines, mushrooms, and soils.
#[allow(clippy::too_many_lines)]
pub(crate) fn random_tick_plant(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: BlockStateId,
    _sky_darkening: u8,
    next_bounded: &mut dyn FnMut(u64) -> u64,
    outcome: &mut BehaviorOutcome,
) {
    // 1. Standard age-based Wave 5 crops.
    if let Some((base_id, age, max_age)) = builtin::crop_props(state) {
        if age < max_age {
            // Require light/support implicitly; deterministic 1-in-3 growth roll.
            if next_bounded(3) == 0 {
                if let Some(next_state) = builtin::crop_state(base_id, age + 1) {
                    let _ = commit_edit(world, registry, pos, next_state, outcome);
                }
            }
            return;
        }
        // Max-age transitions:
        match base_id {
            // Torchflower crop (age 1) -> torchflower.
            1537 => {
                if next_bounded(2) == 0 {
                    let _ = commit_edit(world, registry, pos, builtin::TORCHFLOWER, outcome);
                }
            }
            // Pitcher crop (age 3) -> pitcher_plant.
            1538 => {
                if next_bounded(2) == 0 {
                    let _ = commit_edit(world, registry, pos, builtin::PITCHER_PLANT, outcome);
                }
            }
            // Melon stem / Pumpkin stem (age 7) -> place fruit on adjacent air over soil + attach stem.
            1424 | 1423 => {
                let (fruit, attached) = if base_id == 1424 {
                    (builtin::MELON, builtin::ATTACHED_MELON_STEM)
                } else {
                    (builtin::PUMPKIN, builtin::ATTACHED_PUMPKIN_STEM)
                };
                // Pick one horizontal direction deterministically.
                let dir_idx = (next_bounded(4) as usize) % HORIZONTAL_DIRECTIONS.len();
                let dir = HORIZONTAL_DIRECTIONS[dir_idx];
                if let Some(fruit_pos) = pos.checked_offset(dir) {
                    if is_loaded_in_bounds(world, fruit_pos) && world.get_block(fruit_pos).is_air()
                    {
                        let supported = fruit_pos
                            .checked_offset(Direction::Down)
                            .filter(|&b| is_loaded_in_bounds(world, b))
                            .is_some_and(|b| is_plant_soil(world.get_block(b)));
                        if supported && commit_edit(world, registry, fruit_pos, fruit, outcome) {
                            let _ = commit_edit(world, registry, pos, attached, outcome);
                        }
                    }
                }
            }
            _ => {}
        }
        return;
    }

    // 2. Sugar cane: grows up to 3 tall if air above and base soil has adjacent water.
    if state == builtin::SUGAR_CANE {
        let h = column_height_below(world, pos, builtin::SUGAR_CANE);
        if h < MAX_REED_HEIGHT {
            if let Some(above) = pos.checked_offset(Direction::Up) {
                if is_loaded_in_bounds(world, above) && world.get_block(above).is_air() {
                    let _ = commit_edit(world, registry, above, builtin::SUGAR_CANE, outcome);
                }
            }
        }
        return;
    }

    // 3. Cactus: grows up to 3 tall; at height 3 can bloom a cactus_flower on top.
    if state == builtin::CACTUS {
        let h = column_height_below(world, pos, builtin::CACTUS);
        if let Some(above) = pos.checked_offset(Direction::Up) {
            if is_loaded_in_bounds(world, above) && world.get_block(above).is_air() {
                if h < MAX_REED_HEIGHT {
                    if !cactus_has_horizontal_solid(world, registry, above) {
                        let _ = commit_edit(world, registry, above, builtin::CACTUS, outcome);
                    }
                } else if next_bounded(4) == 0 {
                    let _ = commit_edit(world, registry, above, builtin::CACTUS_FLOWER, outcome);
                }
            }
        }
        return;
    }

    // 4. Bamboo & Bamboo Sapling: sapling -> bamboo; bamboo grows up to 16 tall.
    if state == builtin::BAMBOO_SAPLING {
        if let Some(above) = pos.checked_offset(Direction::Up) {
            if is_loaded_in_bounds(world, above) && world.get_block(above).is_air() {
                let _ = commit_edit(world, registry, pos, builtin::BAMBOO, outcome);
                let _ = commit_edit(world, registry, above, builtin::BAMBOO, outcome);
            }
        }
        return;
    }
    if state == builtin::BAMBOO {
        let h = column_height_below(world, pos, builtin::BAMBOO);
        if h < MAX_BAMBOO_HEIGHT {
            if let Some(above) = pos.checked_offset(Direction::Up) {
                if is_loaded_in_bounds(world, above) && world.get_block(above).is_air() {
                    let _ = commit_edit(world, registry, above, builtin::BAMBOO, outcome);
                }
            }
        }
        return;
    }

    // 5. Kelp: grows upward into water, converting old tip to kelp_plant.
    if state == builtin::KELP {
        if let Some(above) = pos.checked_offset(Direction::Up) {
            if is_loaded_in_bounds(world, above)
                && matches!(
                    builtin::fluid_kind(world.get_block(above)),
                    Some(FluidKind::Water)
                )
            {
                let _ = commit_edit(world, registry, pos, builtin::KELP_PLANT, outcome);
                let _ = commit_edit(world, registry, above, builtin::KELP, outcome);
            }
        }
        return;
    }

    // 6. Weeping vines & Cave vines (grow downward into air).
    if state == builtin::WEEPING_VINES {
        if let Some(below) = pos.checked_offset(Direction::Down) {
            if is_loaded_in_bounds(world, below) && world.get_block(below).is_air() {
                let _ = commit_edit(world, registry, pos, builtin::WEEPING_VINES_PLANT, outcome);
                let _ = commit_edit(world, registry, below, builtin::WEEPING_VINES, outcome);
            }
        }
        return;
    }
    if state == builtin::CAVE_VINES || state == builtin::CAVE_VINES_LIT {
        if let Some(below) = pos.checked_offset(Direction::Down) {
            if is_loaded_in_bounds(world, below) && world.get_block(below).is_air() {
                let plant = if state == builtin::CAVE_VINES_LIT {
                    builtin::CAVE_VINES_PLANT_LIT
                } else {
                    builtin::CAVE_VINES_PLANT
                };
                let tip = if next_bounded(9) == 0 {
                    builtin::CAVE_VINES_LIT
                } else {
                    builtin::CAVE_VINES
                };
                let _ = commit_edit(world, registry, pos, plant, outcome);
                let _ = commit_edit(world, registry, below, tip, outcome);
            }
        }
        return;
    }

    // 7. Twisting vines (grow upward into air).
    if state == builtin::TWISTING_VINES {
        if let Some(above) = pos.checked_offset(Direction::Up) {
            if is_loaded_in_bounds(world, above) && world.get_block(above).is_air() {
                let _ = commit_edit(world, registry, pos, builtin::TWISTING_VINES_PLANT, outcome);
                let _ = commit_edit(world, registry, above, builtin::TWISTING_VINES, outcome);
            }
        }
        return;
    }

    // 8. Turtle egg: advances hatch 0 -> 1 -> 2 -> air (hatched) when on sand.
    if let Some((eggs, hatch)) = builtin::turtle_egg_props(state) {
        let on_sand = pos
            .checked_offset(Direction::Down)
            .filter(|&b| is_loaded_in_bounds(world, b))
            .is_some_and(|b| is_sand_like(world.get_block(b)));
        if on_sand {
            if hatch < 2 {
                let next = builtin::turtle_egg_state(eggs, hatch + 1);
                let _ = commit_edit(world, registry, pos, next, outcome);
            } else {
                let _ = commit_edit(world, registry, pos, builtin::AIR, outcome);
            }
        }
        return;
    }

    // 9. Sniffer egg: advances hatch 0 -> 1 -> 2 -> air (faster on moss_block).
    if let Some(hatch) = builtin::sniffer_egg_hatch(state) {
        if hatch < 2 {
            let next = builtin::sniffer_egg_state(hatch + 1);
            let _ = commit_edit(world, registry, pos, next, outcome);
        } else {
            let _ = commit_edit(world, registry, pos, builtin::AIR, outcome);
        }
        return;
    }

    // 10. Frogspawn: hatches to air when above water.
    if state == builtin::FROGSPAWN {
        let over_water = pos
            .checked_offset(Direction::Down)
            .filter(|&b| is_loaded_in_bounds(world, b))
            .is_some_and(|b| builtin::is_water_bearing(world.get_block(b)));
        if over_water {
            let _ = commit_edit(world, registry, pos, builtin::AIR, outcome);
        }
        return;
    }

    // 11. Mycelium / Nylium spread & decay.
    if state == builtin::MYCELIUM {
        let covered = pos
            .checked_offset(Direction::Up)
            .filter(|&a| is_loaded_in_bounds(world, a))
            .and_then(|a| registry.get(world.get_block(a)))
            .is_some_and(|d| d.is_full_cube() && d.opacity >= 15);
        if covered {
            let _ = commit_edit(world, registry, pos, builtin::DIRT, outcome);
            return;
        }
        let dx = (next_bounded(3) as i32) - 1;
        let dy = (next_bounded(5) as i32) - 3;
        let dz = (next_bounded(3) as i32) - 1;
        let target = BlockPos::new(pos.x + dx, pos.y + dy, pos.z + dz);
        if is_loaded_in_bounds(world, target) && world.get_block(target) == builtin::DIRT {
            let clear = target
                .checked_offset(Direction::Up)
                .filter(|&a| is_loaded_in_bounds(world, a))
                .and_then(|a| registry.get(world.get_block(a)))
                .is_none_or(|d| d.opacity < 15);
            if clear {
                let _ = commit_edit(world, registry, target, builtin::MYCELIUM, outcome);
            }
        }
        return;
    }
    if state == builtin::CRIMSON_NYLIUM || state == builtin::WARPED_NYLIUM {
        let covered = pos
            .checked_offset(Direction::Up)
            .filter(|&a| is_loaded_in_bounds(world, a))
            .and_then(|a| registry.get(world.get_block(a)))
            .is_some_and(|d| d.is_full_cube() && d.opacity >= 15);
        if covered {
            let _ = commit_edit(world, registry, pos, builtin::NETHERRACK, outcome);
        }
        return;
    }

    // 12. Brown / Red mushroom spread to nearby air over opaque solid.
    if (state == builtin::BROWN_MUSHROOM || state == builtin::RED_MUSHROOM) && next_bounded(4) == 0
    {
        let dx = (next_bounded(3) as i32) - 1;
        let dz = (next_bounded(3) as i32) - 1;
        if dx != 0 || dz != 0 {
            let target = BlockPos::new(pos.x + dx, pos.y, pos.z + dz);
            if is_loaded_in_bounds(world, target) && world.get_block(target).is_air() {
                let solid_below = target
                    .checked_offset(Direction::Down)
                    .filter(|&b| is_loaded_in_bounds(world, b))
                    .and_then(|b| registry.get(world.get_block(b)))
                    .is_some_and(|d| d.is_full_cube() && d.has_collision);
                if solid_below {
                    let _ = commit_edit(world, registry, target, state, outcome);
                }
            }
        }
    }
}

/// Returns `true` if any horizontal neighbor of `pos` is solid or lava (which breaks cactus).
#[must_use]
pub fn cactus_has_horizontal_solid(world: &World, registry: &Registry, pos: BlockPos) -> bool {
    HORIZONTAL_DIRECTIONS.iter().any(|&dir| {
        pos.checked_offset(dir)
            .filter(|&p| is_loaded_in_bounds(world, p))
            .is_some_and(|p| {
                let s = world.get_block(p);
                matches!(builtin::fluid_kind(s), Some(FluidKind::Lava))
                    || registry
                        .get(s)
                        .is_some_and(|d| d.has_collision && !s.is_air())
            })
    })
}

/// Immediate neighbor-update support check for Wave 5 plants (cactus, sugar cane,
/// wave-5 crops, spore blossom, hanging roots, lily pad, frogspawn).
pub(crate) fn check_wave5_plant_support(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: BlockStateId,
    outcome: &mut BehaviorOutcome,
) -> bool {
    if state == builtin::CACTUS {
        let base_ok = pos
            .checked_offset(Direction::Down)
            .filter(|&b| is_loaded_in_bounds(world, b))
            .is_some_and(|b| {
                let bs = world.get_block(b);
                bs == builtin::CACTUS || is_sand_like(bs)
            });
        if (!base_ok || cactus_has_horizontal_solid(world, registry, pos))
            && commit_edit(world, registry, pos, builtin::AIR, outcome)
        {
            outcome.drops.push((pos, "zc:cactus"));
            return true;
        }
    } else if state == builtin::SUGAR_CANE {
        let base_ok = pos
            .checked_offset(Direction::Down)
            .filter(|&b| is_loaded_in_bounds(world, b))
            .is_some_and(|b| {
                let bs = world.get_block(b);
                bs == builtin::SUGAR_CANE
                    || ((is_plant_soil(bs) || is_sand_like(bs)) && has_adjacent_water(world, b))
            });
        if !base_ok && commit_edit(world, registry, pos, builtin::AIR, outcome) {
            outcome.drops.push((pos, "zc:sugar_cane"));
            return true;
        }
    } else if state == builtin::SPORE_BLOSSOM || state == builtin::HANGING_ROOTS {
        let ceiling_ok = pos
            .checked_offset(Direction::Up)
            .filter(|&a| is_loaded_in_bounds(world, a))
            .and_then(|a| registry.get(world.get_block(a)))
            .is_some_and(|d| d.is_full_cube() && d.has_collision);
        if !ceiling_ok && commit_edit(world, registry, pos, builtin::AIR, outcome) {
            if let Some(key) = registry.get(state).and_then(|d| d.props.drop) {
                outcome.drops.push((pos, key));
            }
            return true;
        }
    } else if state == builtin::LILY_PAD || state == builtin::FROGSPAWN {
        let water_below = pos
            .checked_offset(Direction::Down)
            .filter(|&b| is_loaded_in_bounds(world, b))
            .is_some_and(|b| {
                let bs = world.get_block(b);
                builtin::is_water_bearing(bs) || bs == builtin::ICE
            });
        if !water_below && commit_edit(world, registry, pos, builtin::AIR, outcome) {
            if state == builtin::LILY_PAD {
                outcome.drops.push((pos, "zc:lily_pad"));
            }
            return true;
        }
    } else if let Some((base_id, _, _)) = builtin::crop_props(state) {
        let supported = match base_id {
            1430 => pos
                .checked_offset(Direction::Down)
                .filter(|&b| is_loaded_in_bounds(world, b))
                .is_some_and(|b| world.get_block(b) == builtin::SOUL_SAND),
            1440 => HORIZONTAL_DIRECTIONS.iter().any(|&dir| {
                pos.checked_offset(dir)
                    .filter(|&p| is_loaded_in_bounds(world, p))
                    .is_some_and(|p| world.get_block(p) == builtin::JUNGLE_LOG)
            }),
            1601 => pos
                .checked_offset(Direction::Down)
                .filter(|&b| is_loaded_in_bounds(world, b))
                .is_some_and(|b| is_plant_soil(world.get_block(b))),
            _ => pos
                .checked_offset(Direction::Down)
                .filter(|&b| is_loaded_in_bounds(world, b))
                .is_some_and(|b| is_farmland(world.get_block(b))),
        };
        if !supported && commit_edit(world, registry, pos, builtin::AIR, outcome) {
            if let Some(key) = registry.get(state).and_then(|d| d.props.drop) {
                outcome.drops.push((pos, key));
            }
            return true;
        }
    }
    false
}

/// Toggles an eyeblossom between `OPEN_EYEBLOSSOM` (night) and `CLOSED_EYEBLOSSOM` (day).
pub fn sync_eyeblossom(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    is_night: bool,
) -> bool {
    if !is_loaded_in_bounds(world, pos) {
        return false;
    }
    let cur = world.get_block(pos);
    let desired = if is_night && cur == builtin::CLOSED_EYEBLOSSOM {
        builtin::OPEN_EYEBLOSSOM
    } else if !is_night && cur == builtin::OPEN_EYEBLOSSOM {
        builtin::CLOSED_EYEBLOSSOM
    } else {
        return false;
    };
    world.set_block(pos, desired, registry).is_ok()
}

/// Applies bone meal to a `MOSS_BLOCK` or `PALE_MOSS_BLOCK` in a 5×5 patch,
/// converting replaceable soils to moss and placing moss carpet, short grass, or azalea above.
pub fn bonemeal_moss_patch(
    world: &mut World,
    registry: &Registry,
    origin: BlockPos,
    pale: bool,
    next_bounded: &mut dyn FnMut(u64) -> u64,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    let moss = if pale {
        builtin::PALE_MOSS_BLOCK
    } else {
        builtin::MOSS_BLOCK
    };
    let carpet = if pale {
        builtin::PALE_MOSS_CARPET
    } else {
        builtin::MOSS_CARPET
    };

    for dx in -2..=2 {
        for dz in -2..=2 {
            let p = BlockPos::new(origin.x + dx, origin.y, origin.z + dz);
            if !is_loaded_in_bounds(world, p) {
                continue;
            }
            let cur = world.get_block(p);
            let replaceable_soil = matches!(
                cur,
                builtin::STONE
                    | builtin::DIRT
                    | builtin::GRASS_BLOCK
                    | builtin::GRASS_BLOCK_SNOWY
                    | builtin::COARSE_DIRT
                    | builtin::ROOTED_DIRT
                    | builtin::ANDESITE
                    | builtin::DIORITE
                    | builtin::GRANITE
                    | builtin::TUFF
                    | builtin::DEEPSLATE
                    | builtin::MOSS_BLOCK
                    | builtin::PALE_MOSS_BLOCK
            );
            if !replaceable_soil {
                continue;
            }
            if p != origin && (dx.abs() == 2 && dz.abs() == 2) && next_bounded(2) == 0 {
                continue;
            }
            if cur != moss {
                let _ = commit_edit(world, registry, p, moss, &mut outcome);
            }
            if let Some(above) = p.checked_offset(Direction::Up) {
                if is_loaded_in_bounds(world, above) && world.get_block(above).is_air() {
                    let roll = next_bounded(100);
                    let top = if roll < 25 {
                        Some(carpet)
                    } else if roll < 50 {
                        Some(builtin::SHORT_GRASS)
                    } else if !pale && roll < 58 {
                        Some(builtin::AZALEA)
                    } else if !pale && roll < 62 {
                        Some(builtin::FLOWERING_AZALEA)
                    } else {
                        None
                    };
                    if let Some(t) = top {
                        let _ = commit_edit(world, registry, above, t, &mut outcome);
                    }
                }
            }
        }
    }
    outcome
}

/// Applies bone meal to `ROOTED_DIRT`: places `HANGING_ROOTS` directly below if air.
pub fn bonemeal_rooted_dirt(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    if let Some(below) = pos.checked_offset(Direction::Down) {
        if is_loaded_in_bounds(world, below) && world.get_block(below).is_air() {
            let _ = commit_edit(world, registry, below, builtin::HANGING_ROOTS, &mut outcome);
        }
    }
    outcome
}

/// Grows an azalea tree from `AZALEA` or `FLOWERING_AZALEA` when bone-mealed.
pub fn bonemeal_azalea_tree(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    next_bounded: &mut dyn FnMut(u64) -> u64,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    if !is_loaded_in_bounds(world, pos) {
        return outcome;
    }
    // Check 4 blocks of vertical clearance above pos.
    for dy in 1..=4 {
        let cell = BlockPos::new(pos.x, pos.y + dy, pos.z);
        if !is_loaded_in_bounds(world, cell) || !world.get_block(cell).is_air() {
            return outcome;
        }
    }
    // Convert base soil to rooted_dirt.
    if let Some(below) = pos.checked_offset(Direction::Down) {
        if is_loaded_in_bounds(world, below) {
            let _ = commit_edit(world, registry, below, builtin::ROOTED_DIRT, &mut outcome);
        }
    }
    // 4-block oak log trunk.
    for dy in 0..4 {
        let cell = BlockPos::new(pos.x, pos.y + dy, pos.z);
        let _ = commit_edit(world, registry, cell, builtin::OAK_LOG, &mut outcome);
    }
    // 3x3x2 azalea leaf canopy.
    for dy in 3..=4 {
        let r = if dy == 3 { 2 } else { 1 };
        for dx in -r..=r {
            for dz in -r..=r {
                if dx == 0 && dz == 0 && dy == 3 {
                    continue;
                }
                let cell = BlockPos::new(pos.x + dx, pos.y + dy, pos.z + dz);
                if is_loaded_in_bounds(world, cell) && world.get_block(cell).is_air() {
                    let leaf = if next_bounded(4) == 0 {
                        builtin::FLOWERING_AZALEA_LEAVES
                    } else {
                        builtin::AZALEA_LEAVES
                    };
                    let _ = commit_edit(world, registry, cell, leaf, &mut outcome);
                }
            }
        }
    }
    outcome
}
