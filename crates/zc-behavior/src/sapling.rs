//! Sapling support pop + growth (wave 7).
//!
//! Minecraft: random tick with brightness >= 9 in the cell above and a
//! 1/7 roll advances stage 0 -> 1 -> tree. Oak tree: trunk 4-6, two
//! radius-2 canopy layers (corners randomly skipped), radius-1 layer,
//! plus top. Other species advance stage but their trees wait for
//! their log/leaves waves (never grow the wrong species). Support
//! loss pops the sapling as an item drop via `outcome.drops`.

use zc_registry::{builtin, BlockStateId, Registry};
use zc_world::{BlockPos, World};

use crate::{BehaviorEdit, BehaviorOutcome};

fn supported(world: &World, pos: BlockPos) -> bool {
    pos.checked_offset(zc_world::Direction::Down)
        .is_some_and(|below| builtin::sapling_can_survive_on(world.get_block(below)))
}

fn set(
    world: &mut World,
    registry: &Registry,
    outcome: &mut BehaviorOutcome,
    pos: BlockPos,
    new_state: BlockStateId,
) {
    let old_state = world.get_block(pos);
    if old_state == new_state {
        return;
    }
    if world.set_block(pos, new_state, registry).is_ok() {
        outcome.edits.push(BehaviorEdit {
            pos,
            old_state,
            new_state,
        });
    }
}

/// Scheduled step: pop with drop when support is gone.
pub fn step_sapling(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: BlockStateId,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    if supported(world, pos) {
        return outcome;
    }
    if let Some(def) = registry.get(state) {
        if let Some(drop) = def.props.drop {
            outcome.drops.push((pos, drop));
        }
    }
    set(world, registry, &mut outcome, pos, BlockStateId::AIR);
    outcome
}

/// Random tick growth for any sapling at `pos`.
pub fn random_tick_sapling(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    sky_darkening: u8,
    next_bounded: &mut dyn FnMut(u64) -> u64,
    outcome: &mut BehaviorOutcome,
) {
    let state = world.get_block(pos);
    let Some(stage) = builtin::sapling_stage(state) else {
        return;
    };
    if !supported(world, pos) {
        let pop = step_sapling(world, registry, pos, state);
        outcome.edits.extend(pop.edits);
        outcome.drops.extend(pop.drops);
        return;
    }
    // Brightness in the cell above (grass helper convention).
    let Some(above) = pos.checked_offset(zc_world::Direction::Up) else {
        return;
    };
    let brightness = world
        .get_sky_light(above)
        .saturating_sub(sky_darkening)
        .max(world.get_block_light(above));
    // Mangrove propagule has no light gate (decompiled behaviour).
    let is_propagule = matches!(state.get(), 199 | 203);
    if (!is_propagule && brightness < 9) || next_bounded(7) != 0 {
        return;
    }
    if stage == 0 {
        if let Some(stage1) = builtin::sapling_stage1(state) {
            set(world, registry, outcome, pos, stage1);
        }
        return;
    }
    // Stage 1 growers: Single species grow; MegaOnly (dark/pale)
    // park at stage 1 until 2x2 mega placer; propagule separate.
    let Some(tree) = tree_for_sapling(state) else {
        return;
    };
    grow_tree(world, registry, pos, tree, next_bounded, outcome);
}

/// Approximate single-tree shape per species until Mojang
/// configured-feature data drives exact placers (zc-trees).
#[derive(Copy, Clone)]
struct TreeShape {
    log: zc_registry::BlockStateId,
    leaves_species: usize,
    trunk_min: i32,
    trunk_span: u64,
    /// `(dy from trunk top, radius)` canopy layers.
    layers: &'static [(i32, i32)],
}

fn tree_for_sapling(state: zc_registry::BlockStateId) -> Option<TreeShape> {
    // Oak/birch/jungle: blob canopy. Spruce: conical taper.
    // Acacia: flat umbrella. Cherry: wide drooping blob.
    const BLOB: &[(i32, i32)] = &[(-2, 2), (-1, 2), (0, 1), (1, 1)];
    const CONE: &[(i32, i32)] = &[(-4, 2), (-3, 2), (-2, 1), (-1, 1), (0, 1), (1, 0)];
    const UMBRELLA: &[(i32, i32)] = &[(-1, 3), (0, 2), (1, 1)];
    const WIDE: &[(i32, i32)] = &[(-2, 3), (-1, 2), (0, 2), (1, 1)];
    let shape = match state.get() {
        191 => (builtin::OAK_LOG, 0, 4, 3, BLOB),
        192 => (builtin::SPRUCE_LOG, 1, 7, 4, CONE),
        193 => (builtin::BIRCH_LOG, 2, 5, 3, BLOB),
        194 => (builtin::JUNGLE_LOG, 3, 4, 3, BLOB),
        195 => (builtin::ACACIA_LOG, 4, 5, 2, UMBRELLA),
        200 => (builtin::CHERRY_LOG, 5, 5, 3, WIDE),
        _ => return None,
    };
    Some(TreeShape {
        log: shape.0,
        leaves_species: shape.1,
        trunk_min: shape.2,
        trunk_span: shape.3,
        layers: shape.4,
    })
}

fn grow_tree(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    tree: TreeShape,
    next_bounded: &mut dyn FnMut(u64) -> u64,
    outcome: &mut BehaviorOutcome,
) {
    let trunk = tree.trunk_min + i32::try_from(next_bounded(tree.trunk_span)).unwrap_or(0);
    for dy in 1..=trunk + 1 {
        let cell = BlockPos::new(pos.x, pos.y + dy, pos.z);
        let s = world.get_block(cell);
        let replaceable = s.is_air()
            || builtin::is_leaves(s)
            || registry.get(s).is_some_and(|d| d.props.replaceable);
        if !replaceable {
            return; // stays stage 1, retry later (Minecraft)
        }
    }
    let leaves =
        builtin::leaves_state(tree.leaves_species, 7, false, false).unwrap_or(builtin::OAK_LEAVES);
    for &(dy_off, radius) in tree.layers {
        let dy = trunk + dy_off;
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                if dx == 0 && dz == 0 && dy <= trunk {
                    continue;
                }
                let corner = dx.abs() == radius && dz.abs() == radius && radius > 0;
                if corner && (dy == trunk + 1 || next_bounded(2) == 0) {
                    continue;
                }
                let cell = BlockPos::new(pos.x + dx, pos.y + dy, pos.z + dz);
                let s = world.get_block(cell);
                if s.is_air() || builtin::is_leaves(s) {
                    set(world, registry, outcome, cell, leaves);
                }
            }
        }
    }
    for dy in 0..trunk {
        let cell = BlockPos::new(pos.x, pos.y + dy, pos.z);
        set(world, registry, outcome, cell, tree.log);
    }
}
