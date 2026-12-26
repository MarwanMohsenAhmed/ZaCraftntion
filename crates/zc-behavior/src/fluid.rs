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
                engine.schedule_eligible_neighbors(registry, world, pos, &mut outcome);
            }
            return outcome;
        }
        if desired != current_level {
            if let Some(new_state) = builtin::fluid_state(kind, desired) {
                let decayed = desired < current_level;
                if commit_edit(world, registry, pos, new_state, &mut outcome) {
                    current_level = desired;
                    if let Some(req) = engine.schedule_request_for(registry, pos, new_state) {
                        outcome.push_schedule(req);
                    }
                    if decayed {
                        engine.schedule_eligible_neighbors(registry, world, pos, &mut outcome);
                        // Do not back-spread on the same tick a fluid cell decayed.
                        return outcome;
                    }
                    notify_pos_neighbors = true;
                }
            }
        }
    }

    // Step 1b: Water/lava contact solidification (Minecraft Fluid rules).
    // Contact is evaluated on the lava cell: flowing lava touching water
    // above or beside it becomes cobblestone IN THE LAVA CELL (water
    // survives); a lava source touched by water on top/sides becomes
    // obsidian. Water below lava is downward contact and does not
    // solidify here (lava flowing down into water makes stone instead).
    // A water cell likewise converts adjacent lava (except lava above
    // it), so placement order does not matter.
    if contact_solidify(
        engine,
        world,
        registry,
        pos,
        kind,
        current_level,
        &mut outcome,
    ) {
        return outcome;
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
        engine.schedule_eligible_neighbors(registry, world, pos, &mut outcome);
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
        if matches!(kind, FluidKind::Water) && builtin::is_waterlogged(n_state) {
            horizontal_sources += 1;
            let fed = next_horizontal_level(kind, builtin::FLUID_SOURCE_LEVEL);
            if fed > max_horizontal_feed {
                max_horizontal_feed = fed;
            }
            continue;
        }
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
            if matches!(kind, FluidKind::Water) && builtin::is_waterlogged(above_state) {
                return if current_level > fall_lvl {
                    current_level
                } else {
                    fall_lvl
                };
            }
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
    _incoming_is_source: bool,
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
                if let Some(req) = engine.schedule_request_for(registry, below, new_state) {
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
                        if let Some(req) = engine.schedule_request_for(registry, below, new_state) {
                            outcome.push_schedule(req);
                        }
                    }
                }
            }
            // Flowing column below: do not spread horizontally mid-air.
            return true;
        }
        // Opposite fluid below: lava flowing down into water makes
        // stone in the water cell (Minecraft rule 2). Water above lava
        // was already resolved by the contact step.
        if kind == FluidKind::Lava && commit_edit(world, registry, below, builtin::STONE, outcome) {
            engine.schedule_eligible_neighbors(registry, world, below, outcome);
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
    _incoming_is_source: bool,
    spread_level: u8,
    outcome: &mut BehaviorOutcome,
) {
    let target_state = world.get_block(target);

    if target_state.is_air() {
        if let Some(new_state) = builtin::fluid_state(kind, spread_level) {
            if commit_edit(world, registry, target, new_state, outcome) {
                if let Some(req) = engine.schedule_request_for(registry, target, new_state) {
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
                        if let Some(req) = engine.schedule_request_for(registry, target, new_state)
                        {
                            outcome.push_schedule(req);
                        }
                    }
                }
            }
        } else if let Some(req) = engine.schedule_request_for(registry, target, target_state) {
            // Opposite fluid: contact solidification owns conversion
            // (lava cell becomes cobble/obsidian, water survives).
            // Never overwrite the target cell by flowing into it.
            outcome.push_schedule(req);
        }
    }
}

/// Minecraft water/lava contact rules, evaluated from cell `pos`.
/// Returns true when a conversion happened and spreading must stop.
///
/// - Flowing lava with water above/beside it -> cobblestone in the
///   lava cell; the water survives (cobblestone generator geometry).
/// - Lava source with water on top/besides -> obsidian in the source
///   cell. Water below a source does not convert it; the source flows
///   down into the water and makes stone there instead.
/// - A water cell converts lava beside/below it by the same rules;
///   lava above water is left to flow down (stone).
fn contact_solidify(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    kind: FluidKind,
    level: u8,
    outcome: &mut BehaviorOutcome,
) -> bool {
    let is_water = |state: BlockStateId| {
        builtin::fluid_kind(state).is_some_and(|k| matches!(k, FluidKind::Water))
    };
    match kind {
        FluidKind::Lava => {
            let touched = std::iter::once(Direction::Up)
                .chain(HORIZONTAL_DIRECTIONS)
                .filter_map(|dir| pos.checked_offset(dir))
                .filter(|p| is_loaded_in_bounds(world, *p))
                .any(|p| is_water(world.get_block(p)));
            if !touched {
                return false;
            }
            let solid = if level == builtin::FLUID_SOURCE_LEVEL {
                builtin::OBSIDIAN
            } else {
                builtin::COBBLESTONE
            };
            if commit_edit(world, registry, pos, solid, outcome) {
                engine.schedule_eligible_neighbors(registry, world, pos, outcome);
            }
            true
        }
        FluidKind::Water => {
            let mut converted = false;
            for dir in std::iter::once(Direction::Down).chain(HORIZONTAL_DIRECTIONS) {
                let Some(n) = pos.checked_offset(dir) else {
                    continue;
                };
                if !is_loaded_in_bounds(world, n) {
                    continue;
                }
                let n_state = world.get_block(n);
                if !builtin::fluid_kind(n_state).is_some_and(|k| matches!(k, FluidKind::Lava)) {
                    continue;
                }
                let solid = if builtin::is_fluid_source(n_state) {
                    builtin::OBSIDIAN
                } else {
                    builtin::COBBLESTONE
                };
                if commit_edit(world, registry, n, solid, outcome) {
                    engine.schedule_eligible_neighbors(registry, world, n, outcome);
                    converted = true;
                }
            }
            converted
        }
    }
}
