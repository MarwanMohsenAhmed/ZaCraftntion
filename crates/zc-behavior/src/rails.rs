//! Rail connection geometry solver and powered/detector/activator rail signal logic.

use zc_registry::builtin::{self, RailKind, RailShape};
use zc_registry::{BlockStateId, Registry};
use zc_world::{BlockPos, Direction, World};

use crate::redstone::is_position_powered;
use crate::{commit_edit, is_loaded_in_bounds, BehaviorOutcome};

/// Maximum propagation distance for powered and activator rails (Minecraft Java: 8).
pub const RAIL_POWER_PROPAGATION_LIMIT: usize = 8;

/// Returns `true` if `pos` holds any rail block.
fn has_rail_at(world: &World, pos: BlockPos) -> bool {
    is_loaded_in_bounds(world, pos) && builtin::is_rail(world.get_block(pos))
}

/// Checks if a neighbor rail exists in horizontal direction `dir` at `y`, `y + 1`, or `y - 1`.
/// Returns `(connected, is_above)`.
fn neighbor_rail_in_dir(world: &World, pos: BlockPos, dir: Direction) -> (bool, bool) {
    let Some(side) = pos.checked_offset(dir) else {
        return (false, false);
    };
    if let Some(above) = side.checked_offset(Direction::Up) {
        if has_rail_at(world, above) {
            return (true, true);
        }
    }
    if has_rail_at(world, side) {
        return (true, false);
    }
    if let Some(below) = side.checked_offset(Direction::Down) {
        if has_rail_at(world, below) {
            return (true, false);
        }
    }
    (false, false)
}

/// Resolves the Minecraft rail connection geometry for a rail at `pos`.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn resolve_rail_shape(
    world: &World,
    pos: BlockPos,
    kind: RailKind,
    current_shape: RailShape,
    powered: bool,
) -> RailShape {
    let (n, n_up) = neighbor_rail_in_dir(world, pos, Direction::North);
    let (s, s_up) = neighbor_rail_in_dir(world, pos, Direction::South);
    let (e, e_up) = neighbor_rail_in_dir(world, pos, Direction::East);
    let (w, w_up) = neighbor_rail_in_dir(world, pos, Direction::West);

    let ns = n || s;
    let ew = e || w;

    // Straight / ascending cases when only one axis has connections (or non-regular rail).
    if kind != RailKind::Regular {
        if ew && !ns {
            if e_up {
                return RailShape::AscendingEast;
            }
            if w_up {
                return RailShape::AscendingWest;
            }
            return RailShape::EastWest;
        }
        if ns && !ew {
            if n_up {
                return RailShape::AscendingNorth;
            }
            if s_up {
                return RailShape::AscendingSouth;
            }
            return RailShape::NorthSouth;
        }
        if ew && ns {
            // Preserve existing axis on intersection for straight-only rails.
            return match current_shape {
                RailShape::EastWest | RailShape::AscendingEast | RailShape::AscendingWest => {
                    if e_up {
                        RailShape::AscendingEast
                    } else if w_up {
                        RailShape::AscendingWest
                    } else {
                        RailShape::EastWest
                    }
                }
                _ => {
                    if n_up {
                        RailShape::AscendingNorth
                    } else if s_up {
                        RailShape::AscendingSouth
                    } else {
                        RailShape::NorthSouth
                    }
                }
            };
        }
        return current_shape;
    }

    // Plain rail: supports curves and T-junction redstone switching.
    let count = usize::from(n) + usize::from(s) + usize::from(e) + usize::from(w);
    match count {
        0 => current_shape,
        1 => {
            if n_up {
                RailShape::AscendingNorth
            } else if s_up {
                RailShape::AscendingSouth
            } else if e_up {
                RailShape::AscendingEast
            } else if w_up {
                RailShape::AscendingWest
            } else if ns {
                RailShape::NorthSouth
            } else {
                RailShape::EastWest
            }
        }
        2 => {
            if n && s {
                if n_up {
                    RailShape::AscendingNorth
                } else if s_up {
                    RailShape::AscendingSouth
                } else {
                    RailShape::NorthSouth
                }
            } else if e && w {
                if e_up {
                    RailShape::AscendingEast
                } else if w_up {
                    RailShape::AscendingWest
                } else {
                    RailShape::EastWest
                }
            } else if s && e {
                RailShape::SouthEast
            } else if s && w {
                RailShape::SouthWest
            } else if n && w {
                RailShape::NorthWest
            } else {
                RailShape::NorthEast
            }
        }
        3 => {
            // T-junction: redstone power switches between the two perpendicular curve branches.
            if n && s && e {
                if powered {
                    RailShape::NorthEast
                } else {
                    RailShape::SouthEast
                }
            } else if n && s && w {
                if powered {
                    RailShape::NorthWest
                } else {
                    RailShape::SouthWest
                }
            } else if e && w && s {
                if powered {
                    RailShape::SouthWest
                } else {
                    RailShape::SouthEast
                }
            } else if powered {
                RailShape::NorthWest
            } else {
                RailShape::NorthEast
            }
        }
        _ => {
            // 4-way: switch between SouthEast (unpowered) and NorthWest (powered).
            if powered {
                RailShape::NorthWest
            } else {
                RailShape::SouthEast
            }
        }
    }
}

/// Returns the two track endpoint directions for a straight/ascending rail shape.
const fn straight_rail_endpoints(shape: RailShape) -> (Direction, Direction) {
    match shape {
        RailShape::EastWest | RailShape::AscendingEast | RailShape::AscendingWest => {
            (Direction::East, Direction::West)
        }
        _ => (Direction::North, Direction::South),
    }
}

/// Walks along connected rails of `kind` (`Powered` or `Activator`) in `dir` up to
/// [`RAIL_POWER_PROPAGATION_LIMIT`] (`8`) steps to check if any rail along the line
/// is directly powered by redstone.
fn find_direct_power_along_rail(
    world: &World,
    registry: &Registry,
    start: BlockPos,
    kind: RailKind,
    dir: Direction,
    steps_remaining: usize,
) -> bool {
    if steps_remaining == 0 {
        return false;
    }
    let Some(side) = start.checked_offset(dir) else {
        return false;
    };
    let candidates = [
        Some(side),
        side.checked_offset(Direction::Up),
        side.checked_offset(Direction::Down),
    ];
    for cand in candidates.into_iter().flatten() {
        if !is_loaded_in_bounds(world, cand) {
            continue;
        }
        let Some((cand_kind, cand_shape, _)) = builtin::rail_props(world.get_block(cand)) else {
            continue;
        };
        if cand_kind != kind {
            continue;
        }
        let (d1, d2) = straight_rail_endpoints(cand_shape);
        if d1 != dir && d2 != dir {
            continue;
        }
        if is_position_powered(world, registry, cand) {
            return true;
        }
        return find_direct_power_along_rail(world, registry, cand, kind, dir, steps_remaining - 1);
    }
    false
}

/// Returns `true` if a `Powered` or `Activator` rail at `pos` should be powered
/// (directly or via propagation up to 8 rails along its connected track).
#[must_use]
pub fn is_rail_signal_powered(
    world: &World,
    registry: &Registry,
    pos: BlockPos,
    kind: RailKind,
    shape: RailShape,
) -> bool {
    if is_position_powered(world, registry, pos) {
        return true;
    }
    let (d1, d2) = straight_rail_endpoints(shape);
    find_direct_power_along_rail(world, registry, pos, kind, d1, RAIL_POWER_PROPAGATION_LIMIT)
        || find_direct_power_along_rail(
            world,
            registry,
            pos,
            kind,
            d2,
            RAIL_POWER_PROPAGATION_LIMIT,
        )
}

/// Immediate update handler for any rail cell at `pos`.
pub(crate) fn step_rail_immediate(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: BlockStateId,
    outcome: &mut BehaviorOutcome,
) {
    let Some((kind, shape, cur_powered)) = builtin::rail_props(state) else {
        return;
    };
    let direct_power = is_position_powered(world, registry, pos);
    let new_shape = resolve_rail_shape(world, pos, kind, shape, direct_power);
    let new_powered = match kind {
        RailKind::Regular => false,
        RailKind::Detector => cur_powered,
        RailKind::Powered | RailKind::Activator => {
            is_rail_signal_powered(world, registry, pos, kind, new_shape)
        }
    };
    if let Some(new_state) = builtin::rail_state(kind, new_shape, new_powered) {
        if new_state != state {
            let _ = commit_edit(world, registry, pos, new_state, outcome);
        }
    }
}
