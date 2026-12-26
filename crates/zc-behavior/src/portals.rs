//! Wave 6 portals (`nether_portal`, `end_portal`, `end_portal_frame`, `end_gateway`),
//! dimension teleport stubs, and `dragon_egg` teleportation.

use std::collections::{HashSet, VecDeque};

use zc_registry::{builtin, BlockStateId, Registry};
use zc_world::{BlockPos, Direction, World};

use crate::{commit_edit, is_loaded_in_bounds, BehaviorOutcome, NEIGHBOR_ORDER};

/// Logical dimension identifier for portal teleportation stubs.
///
/// Honest stub note: multi-world / dimension terrain generation and switching are not
/// yet implemented in `zc-world`/`zc-terrain`; portals resolve deterministic target
/// coordinates and dimension tags for the composition root.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum DimensionId {
    /// Standard Overworld (`minecraft:overworld`).
    Overworld,
    /// The Nether (`minecraft:the_nether`, 8:1 XZ scaling).
    Nether,
    /// The End (`minecraft:the_end`).
    End,
}

/// Deterministic destination computed when an entity enters a portal.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct PortalDestination {
    /// Target dimension.
    pub dimension: DimensionId,
    /// Target arrival coordinates.
    pub target_pos: BlockPos,
}

/// Computes the deterministic Nether portal destination with authentic 8:1 XZ scaling.
#[must_use]
pub const fn nether_portal_destination(from: DimensionId, pos: BlockPos) -> PortalDestination {
    match from {
        DimensionId::Overworld | DimensionId::End => PortalDestination {
            dimension: DimensionId::Nether,
            target_pos: BlockPos::new(pos.x.div_euclid(8), pos.y, pos.z.div_euclid(8)),
        },
        DimensionId::Nether => PortalDestination {
            dimension: DimensionId::Overworld,
            target_pos: BlockPos::new(pos.x.saturating_mul(8), pos.y, pos.z.saturating_mul(8)),
        },
    }
}

/// Computes the deterministic End portal destination.
#[must_use]
pub const fn end_portal_destination(from: DimensionId) -> PortalDestination {
    match from {
        DimensionId::End => PortalDestination {
            dimension: DimensionId::Overworld,
            target_pos: BlockPos::new(0, 64, 0),
        },
        DimensionId::Overworld | DimensionId::Nether => PortalDestination {
            dimension: DimensionId::End,
            target_pos: BlockPos::new(100, 49, 0),
        },
    }
}

/// Computes the deterministic End gateway destination (outer End islands stub).
#[must_use]
pub const fn end_gateway_destination(origin: BlockPos) -> PortalDestination {
    let tx = if origin.x.abs() < 128 && origin.z.abs() < 128 {
        1024
    } else {
        0
    };
    PortalDestination {
        dimension: DimensionId::End,
        target_pos: BlockPos::new(tx, 75, 0),
    }
}

/// Attempts to light a Nether portal frame containing air cell `origin` along the X or Z axis.
///
/// Validates a rectangular obsidian frame (`inner width 2..=21`, `inner height 3..=21`;
/// corners optional like vanilla) and fills the interior with `NETHER_PORTAL` (X-axis) or
/// `NETHER_PORTAL_Z` (Z-axis).
pub fn try_light_nether_portal(
    world: &mut World,
    registry: &Registry,
    origin: BlockPos,
) -> BehaviorOutcome {
    if !is_loaded_in_bounds(world, origin) || !world.get_block(origin).is_air() {
        return BehaviorOutcome::default();
    }
    if let Some(out) = try_light_axis(world, registry, origin, true) {
        return out;
    }
    if let Some(out) = try_light_axis(world, registry, origin, false) {
        return out;
    }
    BehaviorOutcome::default()
}

#[allow(clippy::too_many_lines)]
fn try_light_axis(
    world: &mut World,
    registry: &Registry,
    origin: BlockPos,
    x_axis: bool,
) -> Option<BehaviorOutcome> {
    let step = |p: BlockPos, dh: i32, dy: i32| -> BlockPos {
        if x_axis {
            BlockPos::new(p.x + dh, p.y + dy, p.z)
        } else {
            BlockPos::new(p.x, p.y + dy, p.z + dh)
        }
    };

    // Walk down to bottom obsidian bar (max 21).
    let mut base = origin;
    for _ in 0..22 {
        let below = step(base, 0, -1);
        if !is_loaded_in_bounds(world, below) {
            return None;
        }
        let s = world.get_block(below);
        if s == builtin::OBSIDIAN {
            break;
        }
        if !s.is_air() {
            return None;
        }
        base = below;
    }
    if world.get_block(step(base, 0, -1)) != builtin::OBSIDIAN {
        return None;
    }

    // Walk left (-h) to left obsidian pillar.
    let mut left_corner = base;
    for _ in 0..22 {
        let prev = step(left_corner, -1, 0);
        if !is_loaded_in_bounds(world, prev) {
            return None;
        }
        let s = world.get_block(prev);
        if s == builtin::OBSIDIAN {
            break;
        }
        if !s.is_air() {
            return None;
        }
        left_corner = prev;
    }
    if world.get_block(step(left_corner, -1, 0)) != builtin::OBSIDIAN {
        return None;
    }

    // Measure interior width (2..=21).
    let mut width = 0i32;
    while width <= 21 {
        let cur = step(left_corner, width, 0);
        if !is_loaded_in_bounds(world, cur) {
            return None;
        }
        let s = world.get_block(cur);
        if s == builtin::OBSIDIAN {
            break;
        }
        if !s.is_air() {
            return None;
        }
        width += 1;
    }
    if !(2..=21).contains(&width) {
        return None;
    }

    // Measure interior height (3..=21).
    let mut height = 0i32;
    while height <= 21 {
        let cur = step(left_corner, 0, height);
        if !is_loaded_in_bounds(world, cur) {
            return None;
        }
        let s = world.get_block(cur);
        if s == builtin::OBSIDIAN {
            break;
        }
        if !s.is_air() {
            return None;
        }
        height += 1;
    }
    if !(3..=21).contains(&height) {
        return None;
    }

    // Validate complete perimeter (bottom, top, left, right) and air interior.
    for h in 0..width {
        if world.get_block(step(left_corner, h, -1)) != builtin::OBSIDIAN
            || world.get_block(step(left_corner, h, height)) != builtin::OBSIDIAN
        {
            return None;
        }
    }
    for y in 0..height {
        if world.get_block(step(left_corner, -1, y)) != builtin::OBSIDIAN
            || world.get_block(step(left_corner, width, y)) != builtin::OBSIDIAN
        {
            return None;
        }
        for h in 0..width {
            if !world.get_block(step(left_corner, h, y)).is_air() {
                return None;
            }
        }
    }

    // Fill interior with portal panes.
    let portal_state = if x_axis {
        builtin::NETHER_PORTAL
    } else {
        builtin::NETHER_PORTAL_Z
    };
    let mut outcome = BehaviorOutcome::default();
    for y in 0..height {
        for h in 0..width {
            let cell = step(left_corner, h, y);
            let _ = commit_edit(world, registry, cell, portal_state, &mut outcome);
        }
    }
    Some(outcome)
}

/// Immediate neighbor-update check: if a `NETHER_PORTAL` / `NETHER_PORTAL_Z` loses a valid
/// supporting neighbor (obsidian or portal) on its axis, shatter the connected portal pane.
pub(crate) fn check_nether_portal_integrity(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: BlockStateId,
    outcome: &mut BehaviorOutcome,
) -> bool {
    if !builtin::is_nether_portal(state) {
        return false;
    }
    let dirs = if state == builtin::NETHER_PORTAL {
        [
            Direction::Up,
            Direction::Down,
            Direction::East,
            Direction::West,
        ]
    } else {
        [
            Direction::Up,
            Direction::Down,
            Direction::North,
            Direction::South,
        ]
    };
    let intact = dirs.iter().all(|&d| {
        pos.checked_offset(d)
            .filter(|&p| is_loaded_in_bounds(world, p))
            .is_some_and(|p| {
                let s = world.get_block(p);
                s == builtin::OBSIDIAN || s == state
            })
    });
    if intact {
        return false;
    }
    // BFS shatter connected portal pane of the same axis.
    let mut q = VecDeque::new();
    let mut seen = HashSet::new();
    q.push_back(pos);
    seen.insert(pos);
    while let Some(cur) = q.pop_front() {
        if world.get_block(cur) != state {
            continue;
        }
        let _ = commit_edit(world, registry, cur, builtin::AIR, outcome);
        for d in dirs {
            if let Some(n) = cur.checked_offset(d) {
                if is_loaded_in_bounds(world, n) && world.get_block(n) == state && seen.insert(n) {
                    q.push_back(n);
                }
            }
        }
    }
    true
}

/// Attempts to activate a 3×3 `END_PORTAL` ring after inserting an Eye of Ender at `frame_pos`.
///
/// Checks candidate 3×3 interior centers adjacent to `frame_pos` to see if all 12 surrounding
/// border cells hold `END_PORTAL_FRAME_EYE`; if so, fills the 3×3 interior with `END_PORTAL`.
pub fn try_activate_end_portal(
    world: &mut World,
    registry: &Registry,
    frame_pos: BlockPos,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    if !is_loaded_in_bounds(world, frame_pos) {
        return outcome;
    }
    for cx_off in -2..=2 {
        for cz_off in -2..=2 {
            let center = BlockPos::new(frame_pos.x + cx_off, frame_pos.y, frame_pos.z + cz_off);
            let mut all_eyes = true;
            for i in -1..=1 {
                let borders = [
                    BlockPos::new(center.x + i, center.y, center.z - 2),
                    BlockPos::new(center.x + i, center.y, center.z + 2),
                    BlockPos::new(center.x - 2, center.y, center.z + i),
                    BlockPos::new(center.x + 2, center.y, center.z + i),
                ];
                for bp in borders {
                    if !is_loaded_in_bounds(world, bp)
                        || world.get_block(bp) != builtin::END_PORTAL_FRAME_EYE
                    {
                        all_eyes = false;
                        break;
                    }
                }
                if !all_eyes {
                    break;
                }
            }
            if all_eyes {
                for dx in -1..=1 {
                    for dz in -1..=1 {
                        let interior = BlockPos::new(center.x + dx, center.y, center.z + dz);
                        let _ = commit_edit(
                            world,
                            registry,
                            interior,
                            builtin::END_PORTAL,
                            &mut outcome,
                        );
                    }
                }
                return outcome;
            }
        }
    }
    outcome
}

/// Teleports a `DRAGON_EGG` at `pos` to a deterministic random air cell within `±15` XZ and `±7` Y.
pub fn teleport_dragon_egg(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    next_bounded: &mut dyn FnMut(u64) -> u64,
) -> Option<BlockPos> {
    if !is_loaded_in_bounds(world, pos) || world.get_block(pos) != builtin::DRAGON_EGG {
        return None;
    }
    for _ in 0..64 {
        let dx = (next_bounded(31) as i32) - 15;
        let dy = (next_bounded(15) as i32) - 7;
        let dz = (next_bounded(31) as i32) - 15;
        if dx == 0 && dy == 0 && dz == 0 {
            continue;
        }
        let target = BlockPos::new(pos.x + dx, pos.y + dy, pos.z + dz);
        if is_loaded_in_bounds(world, target)
            && world.get_block(target).is_air()
            && world
                .set_block(target, builtin::DRAGON_EGG, registry)
                .is_ok()
            && world.set_block(pos, builtin::AIR, registry).is_ok()
        {
            return Some(target);
        }
    }
    // Fallback: any immediate cardinal air neighbor if random attempts missed.
    for dir in NEIGHBOR_ORDER {
        if let Some(target) = pos.checked_offset(dir) {
            if is_loaded_in_bounds(world, target)
                && world.get_block(target).is_air()
                && world
                    .set_block(target, builtin::DRAGON_EGG, registry)
                    .is_ok()
                && world.set_block(pos, builtin::AIR, registry).is_ok()
            {
                return Some(target);
            }
        }
    }
    None
}
