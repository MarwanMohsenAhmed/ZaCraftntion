use zc_registry::builtin::{self, FluidKind};
use zc_registry::{BlockStateId, Registry, RenderLayer};
use zc_world::{BlockPos, Direction, World};

use crate::{
    commit_edit, falling_level, is_loaded_in_bounds, next_horizontal_level, same_fluid_kind,
    BehaviorEngine, BehaviorOutcome, HORIZONTAL_DIRECTIONS,
};

pub(crate) fn step_fluid(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    kind: FluidKind,
    initial_level: u8,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    let mut current_level = initial_level;
    let fall_lvl = falling_level(kind);
    let mut notify_pos_neighbors = false;

    // Step 1: Recompute own level if flowing (sources never decay).
    if current_level < builtin::FLUID_SOURCE_LEVEL {
        let desired = compute_desired_level(engine, world, registry, pos, kind, current_level);
        if desired == 0 {
            if commit_edit(world, registry, pos, builtin::AIR, &mut outcome) {
                engine.schedule_eligible_neighbors(world, pos, &mut outcome);
            }
            return outcome;
        }
        if desired != current_level {
            if let Some(new_state) = builtin::fluid_state(kind, desired) {
                let decayed = desired < current_level;
                if commit_edit(world, registry, pos, new_state, &mut outcome) {
                    current_level = desired;
                    if let Some(req) = engine.schedule_request_for(pos, new_state) {
                        outcome.push_schedule(req);
                    }
                    if decayed {
                        engine.schedule_eligible_neighbors(world, pos, &mut outcome);
                        // Do not back-spread on the same tick a fluid cell decayed.
                        return outcome;
                    }
                    notify_pos_neighbors = true;
                }
            }
        }
    }

    // Step 2: Spread (downward first; horizontal only when not falling through below).
    let incoming_is_source = current_level == builtin::FLUID_SOURCE_LEVEL;
    let flow_down_blocked_horizontal = try_flow_down(
        engine,
        world,
        registry,
        pos,
        kind,
        incoming_is_source,
        fall_lvl,
        &mut outcome,
    );
    if !flow_down_blocked_horizontal {
        let spread_level = next_horizontal_level(kind, current_level);
        if spread_level > 0 {
            for dir in HORIZONTAL_DIRECTIONS {
                let target = match pos.checked_offset(dir) {
                    Some(p) if is_loaded_in_bounds(world, p) => p,
                    _ => continue,
                };
                try_flow_into_target(
                    engine,
                    world,
                    registry,
                    target,
                    kind,
                    incoming_is_source,
                    spread_level,
                    &mut outcome,
                );
            }
        }
    }

    if notify_pos_neighbors {
        engine.schedule_eligible_neighbors(world, pos, &mut outcome);
    }

    outcome
}

fn compute_desired_level(
    engine: &BehaviorEngine,
    world: &World,
    registry: &Registry,
    pos: BlockPos,
    kind: FluidKind,
    current_level: u8,
) -> u8 {
    let fall_lvl = falling_level(kind);

    // Check horizontal neighbors for both feeding level and infinite-water sources.
    let mut max_horizontal_feed: u8 = 0;
    let mut horizontal_sources: u8 = 0;

    for dir in HORIZONTAL_DIRECTIONS {
        let n_pos = match pos.checked_offset(dir) {
            Some(p) if is_loaded_in_bounds(world, p) => p,
            _ => continue,
        };
        let n_state = world.get_block(n_pos);
        if let Some(n_kind) = builtin::fluid_kind(n_state) {
            if same_fluid_kind(n_kind, kind) {
                if let Some(n_level) = builtin::fluid_level(n_state) {
                    if n_level == builtin::FLUID_SOURCE_LEVEL {
                        horizontal_sources += 1;
                    }
                    let fed = next_horizontal_level(kind, n_level);
                    if fed > max_horizontal_feed {
                        max_horizontal_feed = fed;
                    }
                }
            }
        }
    }

    // Infinite-water rule (water only): 2+ horizontal water sources + solid-or-water-source below.
    if matches!(kind, FluidKind::Water)
        && engine.config().infinite_water
        && horizontal_sources >= 2
        && has_infinite_water_support_below(world, registry, pos)
    {
        return builtin::FLUID_SOURCE_LEVEL;
    }

    // Falling column check: if cell above is same fluid kind, desired is at least fall_lvl.
    if let Some(above) = pos.checked_offset(Direction::Up) {
        if is_loaded_in_bounds(world, above) {
            let above_state = world.get_block(above);
            if let Some(above_kind) = builtin::fluid_kind(above_state) {
                if same_fluid_kind(above_kind, kind) {
                    return if current_level > fall_lvl {
                        current_level
                    } else {
                        fall_lvl
                    };
                }
            }
        }
    }

    max_horizontal_feed
}

fn has_infinite_water_support_below(world: &World, registry: &Registry, pos: BlockPos) -> bool {
    let below = match pos.checked_offset(Direction::Down) {
        Some(p) if is_loaded_in_bounds(world, p) => p,
        _ => return false,
    };
    let below_state = world.get_block(below);
    if below_state.is_air() {
        return false;
    }
    if let Some(FluidKind::Water) = builtin::fluid_kind(below_state) {
        if builtin::is_fluid_source(below_state) {
            return true;
        }
    }
    match registry.get(below_state) {
        Some(def) => def.has_collision && !matches!(def.render_layer, RenderLayer::Fluid),
        None => false,
    }
}

/// Attempts downward flow into `pos + Down`.
///
/// Returns `true` if downward flow occurred (or `below` is already a same-kind
/// falling stream), suppressing horizontal spread for this step.
#[allow(clippy::too_many_arguments)]
fn try_flow_down(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    kind: FluidKind,
    incoming_is_source: bool,
    fall_lvl: u8,
    outcome: &mut BehaviorOutcome,
) -> bool {
    let below = match pos.checked_offset(Direction::Down) {
        Some(p) if is_loaded_in_bounds(world, p) => p,
        _ => return false,
    };
    let below_state = world.get_block(below);

    if below_state.is_air() {
        if let Some(new_state) = builtin::fluid_state(kind, fall_lvl) {
            if commit_edit(world, registry, below, new_state, outcome) {
                if let Some(req) = engine.schedule_request_for(below, new_state) {
                    outcome.push_schedule(req);
                }
            }
        }
        return true;
    }

    if let Some(below_kind) = builtin::fluid_kind(below_state) {
        if same_fluid_kind(below_kind, kind) {
            let below_level = builtin::fluid_level(below_state).unwrap_or(0);
            if below_level == builtin::FLUID_SOURCE_LEVEL {
                // Resting on a same-kind source lake: allow horizontal spread.
                return false;
            }
            if below_level < fall_lvl {
                if let Some(new_state) = builtin::fluid_state(kind, fall_lvl) {
                    if commit_edit(world, registry, below, new_state, outcome) {
                        if let Some(req) = engine.schedule_request_for(below, new_state) {
                            outcome.push_schedule(req);
                        }
                    }
                }
            }
            // Flowing column below: do not spread horizontally mid-air.
            return true;
        }
        // Opposite fluid below: solidify and schedule neighbors of `below`.
        let solid = interaction_result(kind, incoming_is_source, below_state, true);
        if commit_edit(world, registry, below, solid, outcome) {
            engine.schedule_eligible_neighbors(world, below, outcome);
        }
        return true;
    }

    // Solid, torch, slab, lantern, or other non-replaceable block below.
    false
}

#[allow(clippy::too_many_arguments)]
fn try_flow_into_target(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    target: BlockPos,
    kind: FluidKind,
    incoming_is_source: bool,
    spread_level: u8,
    outcome: &mut BehaviorOutcome,
) {
    let target_state = world.get_block(target);

    if target_state.is_air() {
        if let Some(new_state) = builtin::fluid_state(kind, spread_level) {
            if commit_edit(world, registry, target, new_state, outcome) {
                if let Some(req) = engine.schedule_request_for(target, new_state) {
                    outcome.push_schedule(req);
                }
            }
        }
        return;
    }

    if let Some(target_kind) = builtin::fluid_kind(target_state) {
        if same_fluid_kind(target_kind, kind) {
            let target_level = builtin::fluid_level(target_state).unwrap_or(0);
            if target_level < spread_level {
                if let Some(new_state) = builtin::fluid_state(kind, spread_level) {
                    if commit_edit(world, registry, target, new_state, outcome) {
                        if let Some(req) = engine.schedule_request_for(target, new_state) {
                            outcome.push_schedule(req);
                        }
                    }
                }
            }
        } else {
            let solid = interaction_result(kind, incoming_is_source, target_state, false);
            if commit_edit(world, registry, target, solid, outcome) {
                engine.schedule_eligible_neighbors(world, target, outcome);
            }
        }
    }
}

/// Resolves water/lava solidification when `incoming_kind` flows into `target_state`.
///
/// - Water into lava source -> `OBSIDIAN`.
/// - Water into flowing lava -> `COBBLESTONE`.
/// - Lava flowing down onto any water -> `STONE`.
/// - Flowing lava into water horizontally -> `COBBLESTONE`.
/// - Source lava into water horizontally -> `OBSIDIAN`.
const fn interaction_result(
    incoming_kind: FluidKind,
    incoming_is_source: bool,
    target_state: BlockStateId,
    is_downward: bool,
) -> BlockStateId {
    match incoming_kind {
        FluidKind::Water => {
            if builtin::is_fluid_source(target_state) {
                builtin::OBSIDIAN
            } else {
                builtin::COBBLESTONE
            }
        }
        FluidKind::Lava => {
            if is_downward {
                builtin::STONE
            } else if incoming_is_source {
                builtin::OBSIDIAN
            } else {
                builtin::COBBLESTONE
            }
        }
    }
}
