//! Integration tests for `zc-behavior` fluid flow and falling blocks.

#![allow(
    clippy::assertions_on_constants,
    clippy::uninlined_format_args,
    clippy::assert_is_empty,
    clippy::items_after_statements
)] // fixture assertions
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::mem::size_of;

use zc_behavior::{
    falling_level, is_falling_block, next_horizontal_level, update_delay, update_priority,
    BehaviorConfig, BehaviorEdit, BehaviorEngine, BehaviorOutcome, ScheduleRequest,
    FALLING_TICK_DELAY, HORIZONTAL_DIRECTIONS, LAVA_FALLING_LEVEL, LAVA_TICK_DELAY,
    MAX_EDITS_PER_UPDATE, MAX_SCHEDULES_PER_NEIGHBOR_CHANGE, MAX_SCHEDULES_PER_UPDATE,
    NEIGHBOR_ORDER, PRIORITY_FALLING, PRIORITY_FLUID, WATER_FALLING_LEVEL, WATER_TICK_DELAY,
};
use zc_registry::builtin::{self, FluidKind};
use zc_registry::{BlockStateId, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World, MAX_Y, MIN_Y};

/// Minimal test-only scheduled queue mirroring `zc-sim`'s `ScheduledQueue`
/// ordering contract `(due_tick, priority, sequence, pos)` without depending on `zc-sim`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct TestScheduledEntry {
    due_tick: u64,
    priority: i8,
    sequence: u64,
    pos: BlockPos,
}

#[derive(Default)]
struct TestScheduleQueue {
    heap: BinaryHeap<Reverse<TestScheduledEntry>>,
    next_seq: u64,
}

impl TestScheduleQueue {
    fn enqueue(&mut self, current_tick: u64, req: ScheduleRequest) {
        let entry = TestScheduledEntry {
            due_tick: current_tick.saturating_add(req.delay_ticks),
            priority: req.priority,
            sequence: self.next_seq,
            pos: req.pos,
        };
        self.next_seq += 1;
        self.heap.push(Reverse(entry));
    }

    fn enqueue_all(&mut self, current_tick: u64, reqs: &[ScheduleRequest]) {
        for &req in reqs {
            self.enqueue(current_tick, req);
        }
    }

    fn take_due(&mut self, current_tick: u64, out: &mut Vec<TestScheduledEntry>) {
        out.clear();
        while let Some(&Reverse(top)) = self.heap.peek() {
            if top.due_tick <= current_tick {
                self.heap.pop();
                out.push(top);
            } else {
                break;
            }
        }
    }

    fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }
}

fn make_flat_world(registry: &Registry, chunk_radius: i32, floor_y: i32) -> World {
    let mut world = World::new();
    for cx in -chunk_radius..=chunk_radius {
        for cz in -chunk_radius..=chunk_radius {
            world.insert_chunk(ChunkPos::new(cx, cz), ChunkColumn::new());
            let base_x = cx * 16;
            let base_z = cz * 16;
            for lx in 0..16 {
                for lz in 0..16 {
                    world
                        .set_block(
                            BlockPos::new(base_x + lx, floor_y, base_z + lz),
                            builtin::STONE,
                            registry,
                        )
                        .unwrap();
                }
            }
        }
    }
    world
}

fn run_until_idle(
    engine: &mut BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    queue: &mut TestScheduleQueue,
    start_tick: u64,
    max_ticks: u64,
) -> (u64, Vec<BehaviorEdit>) {
    let mut due = Vec::new();
    let mut all_edits = Vec::new();
    let mut tick = start_tick;
    while tick < start_tick + max_ticks && !queue.is_empty() {
        queue.take_due(tick, &mut due);
        for item in &due {
            let outcome = engine.scheduled_update(world, registry, item.pos, tick);
            assert!(
                outcome.edits.len() <= MAX_EDITS_PER_UPDATE,
                "edits exceeded cap: {}",
                outcome.edits.len()
            );
            assert!(
                outcome.schedule.len() <= MAX_SCHEDULES_PER_UPDATE,
                "schedules exceeded cap: {}",
                outcome.schedule.len()
            );
            queue.enqueue_all(tick, &outcome.schedule);
            all_edits.extend_from_slice(&outcome.edits);
        }
        tick += 1;
    }
    (tick, all_edits)
}

#[test]
fn water_flat_floor_exact_level_map_and_7_cell_reach() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 1, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    let origin = BlockPos::new(0, 1, 0);
    world.set_block(origin, builtin::WATER, &registry).unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, origin));

    let (_end_tick, edits) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 200);
    assert!(queue.is_empty(), "water should settle completely");
    assert!(!edits.is_empty());

    for dx in -9i32..=9 {
        for dz in -9i32..=9 {
            let dist = dx.abs() + dz.abs();
            let pos = BlockPos::new(dx, 1, dz);
            let actual = world.get_block(pos);
            let expected = if dist == 0 {
                builtin::WATER
            } else if dist <= 7 {
                builtin::fluid_state(FluidKind::Water, u8::try_from(8 - dist).unwrap()).unwrap()
            } else {
                builtin::AIR
            };
            assert_eq!(
                actual, expected,
                "mismatch at ({}, 1, {}) dist={}",
                dx, dz, dist
            );
        }
    }
}

#[test]
fn water_poured_off_ledge_falls_as_column_and_spreads_at_bottom() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 1, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    // Build a 1-block ledge at (0, 5, 0) with stone walls on N/S/W so water pours off +X.
    world
        .set_block(BlockPos::new(0, 5, 0), builtin::STONE, &registry)
        .unwrap();
    for &(wx, wz) in &[(-1, 0), (0, -1), (0, 1)] {
        world
            .set_block(BlockPos::new(wx, 6, wz), builtin::STONE, &registry)
            .unwrap();
    }
    let source = BlockPos::new(0, 6, 0);
    world.set_block(source, builtin::WATER, &registry).unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, source));

    run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 200);
    assert!(queue.is_empty());

    // Column at x=1 from y=6 down to y=1 must all be WATER_LEVEL_7.
    for y in 1..=6 {
        assert_eq!(
            world.get_block(BlockPos::new(1, y, 0)),
            builtin::WATER_LEVEL_7,
            "expected falling water level 7 at (1, {}, 0)",
            y
        );
    }

    // Mid-air cells beside the column (y=2..=6) must stay AIR (no mid-air horizontal spread).
    for y in 2..=6 {
        for &(x, z) in &[(2, 0), (1, 1), (1, -1)] {
            assert_eq!(
                world.get_block(BlockPos::new(x, y, z)),
                builtin::AIR,
                "water should not spread mid-air to ({}, {}, {})",
                x,
                y,
                z
            );
        }
    }

    // At the bottom floor (y=1), the falling column (level 7) spreads horizontally 6..=1.
    for d in 1..=6 {
        let expected =
            builtin::fluid_state(FluidKind::Water, u8::try_from(7 - d).unwrap()).unwrap();
        assert_eq!(world.get_block(BlockPos::new(1 + d, 1, 0)), expected);
    }
    assert_eq!(world.get_block(BlockPos::new(8, 1, 0)), builtin::AIR);
}

#[test]
fn water_source_removed_decays_and_dries_completely() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 1, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    // Place a source on a ledge so both a falling column and bottom puddle exist.
    world
        .set_block(BlockPos::new(0, 3, 0), builtin::STONE, &registry)
        .unwrap();
    let source = BlockPos::new(0, 4, 0);
    world.set_block(source, builtin::WATER, &registry).unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, source));

    let (t1, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 200);
    assert!(queue.is_empty());
    assert_eq!(
        world.get_block(BlockPos::new(1, 1, 0)),
        builtin::WATER_LEVEL_7
    );

    // Remove the source and notify neighbors.
    world.set_block(source, builtin::AIR, &registry).unwrap();
    queue.enqueue_all(t1, &engine.neighbor_changed(&registry, &world, source));

    run_until_idle(&mut engine, &mut world, &registry, &mut queue, t1, 500);
    assert!(queue.is_empty(), "drying should finish cleanly");

    // Every non-stone cell in the region must be AIR.
    for x in -10..=10 {
        for z in -10..=10 {
            for y in 1..=5 {
                let p = BlockPos::new(x, y, z);
                if p == BlockPos::new(0, 3, 0) {
                    continue;
                }
                assert_eq!(
                    world.get_block(p),
                    builtin::AIR,
                    "expected AIR after drying at {:?}",
                    p
                );
            }
        }
    }
}

#[test]
fn infinite_water_two_sources_over_solid_and_over_source() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 0, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    let s1 = BlockPos::new(4, 1, 4);
    let mid = BlockPos::new(5, 1, 4);
    let s2 = BlockPos::new(6, 1, 4);

    // Confine the 3-block trough with stone walls so we isolate the middle cell.
    for x in 3..=7 {
        world
            .set_block(BlockPos::new(x, 1, 3), builtin::STONE, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(x, 1, 5), builtin::STONE, &registry)
            .unwrap();
    }
    world
        .set_block(BlockPos::new(3, 1, 4), builtin::STONE, &registry)
        .unwrap();
    world
        .set_block(BlockPos::new(7, 1, 4), builtin::STONE, &registry)
        .unwrap();

    world.set_block(s1, builtin::WATER, &registry).unwrap();
    world.set_block(s2, builtin::WATER, &registry).unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, s1));
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, s2));

    run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 100);
    assert_eq!(
        world.get_block(mid),
        builtin::WATER,
        "middle cell over solid floor must become a water source"
    );

    // Also verify infinite water over a water source below (y=2 over y=1 water source).
    let s1_top = BlockPos::new(4, 2, 4);
    let mid_top = BlockPos::new(5, 2, 4);
    let s2_top = BlockPos::new(6, 2, 4);
    world.set_block(s1_top, builtin::WATER, &registry).unwrap();
    world.set_block(s2_top, builtin::WATER, &registry).unwrap();
    world
        .set_block(mid_top, builtin::WATER_LEVEL_7, &registry)
        .unwrap();
    let outcome = engine.scheduled_update(&mut world, &registry, mid_top, 100);
    assert_eq!(world.get_block(mid_top), builtin::WATER);
    assert!(outcome
        .edits
        .iter()
        .any(|e| e.pos == mid_top && e.new_state == builtin::WATER));

    // Verify lava does NOT form infinite sources.
    let mut lava_world = make_flat_world(&registry, 0, 0);
    lava_world
        .set_block(BlockPos::new(4, 1, 4), builtin::LAVA, &registry)
        .unwrap();
    lava_world
        .set_block(BlockPos::new(6, 1, 4), builtin::LAVA, &registry)
        .unwrap();
    lava_world
        .set_block(BlockPos::new(5, 1, 4), builtin::LAVA_LEVEL_3, &registry)
        .unwrap();
    engine.scheduled_update(&mut lava_world, &registry, BlockPos::new(5, 1, 4), 15);
    assert_eq!(
        lava_world.get_block(BlockPos::new(5, 1, 4)),
        builtin::LAVA_LEVEL_3
    );
}

#[test]
fn lava_spreads_slower_and_shorter_levels_3_2_1_then_stop() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 0, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    assert_eq!(update_delay(builtin::WATER), Some(WATER_TICK_DELAY));
    assert_eq!(update_delay(builtin::LAVA), Some(LAVA_TICK_DELAY));
    const _: () = assert!(LAVA_TICK_DELAY > WATER_TICK_DELAY);

    let origin = BlockPos::new(8, 1, 8);
    world.set_block(origin, builtin::LAVA, &registry).unwrap();
    let reqs = engine.neighbor_changed(&registry, &world, origin);
    assert_eq!(reqs.len(), 1);
    assert_eq!(reqs[0].delay_ticks, LAVA_TICK_DELAY);
    queue.enqueue_all(0, &reqs);

    // At tick 14 (before 15), lava has not spread yet.
    run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 15);
    assert_eq!(world.get_block(BlockPos::new(9, 1, 8)), builtin::AIR);

    // Run to completion.
    run_until_idle(&mut engine, &mut world, &registry, &mut queue, 15, 200);
    assert!(queue.is_empty());

    for dx in -5i32..=5 {
        for dz in -5i32..=5 {
            let dist = dx.abs() + dz.abs();
            let pos = BlockPos::new(8 + dx, 1, 8 + dz);
            let expected = match dist {
                0 => builtin::LAVA,
                1 => builtin::LAVA_LEVEL_3,
                2 => builtin::LAVA_LEVEL_2,
                3 => builtin::LAVA_LEVEL_1,
                _ => builtin::AIR,
            };
            assert_eq!(
                world.get_block(pos),
                expected,
                "lava mismatch at ({}, 1, {}) dist={}",
                8 + dx,
                8 + dz,
                dist
            );
        }
    }
}

#[test]
fn water_lava_interactions_stone_and_cobblestone() {
    let registry = Registry::builtin();
    let mut engine = BehaviorEngine::new();

    // 1. Water flowing into lava source -> OBSIDIAN.
    {
        let mut world = make_flat_world(&registry, 0, 0);
        world
            .set_block(BlockPos::new(4, 1, 4), builtin::WATER, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(5, 1, 4), builtin::LAVA, &registry)
            .unwrap();
        let outcome = engine.scheduled_update(&mut world, &registry, BlockPos::new(4, 1, 4), 5);
        assert_eq!(world.get_block(BlockPos::new(5, 1, 4)), builtin::OBSIDIAN);
        assert!(outcome.edits.iter().any(|e| {
            e.pos == BlockPos::new(5, 1, 4)
                && e.old_state == builtin::LAVA
                && e.new_state == builtin::OBSIDIAN
        }));
    }

    // 2. Water flowing into flowing lava -> COBBLESTONE.
    {
        let mut world = make_flat_world(&registry, 0, 0);
        world
            .set_block(BlockPos::new(4, 1, 4), builtin::WATER, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(5, 1, 4), builtin::LAVA_LEVEL_2, &registry)
            .unwrap();
        let outcome = engine.scheduled_update(&mut world, &registry, BlockPos::new(4, 1, 4), 5);
        assert_eq!(
            world.get_block(BlockPos::new(5, 1, 4)),
            builtin::COBBLESTONE
        );
        assert!(outcome.edits.iter().any(|e| {
            e.pos == BlockPos::new(5, 1, 4)
                && e.old_state == builtin::LAVA_LEVEL_2
                && e.new_state == builtin::COBBLESTONE
        }));
    }

    // 3. Lava source touched by water on the side -> OBSIDIAN in the
    //    lava cell; the water survives (Minecraft rule 3).
    {
        let mut world = make_flat_world(&registry, 0, 0);
        world
            .set_block(BlockPos::new(4, 1, 4), builtin::LAVA, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(5, 1, 4), builtin::WATER, &registry)
            .unwrap();
        engine.scheduled_update(&mut world, &registry, BlockPos::new(4, 1, 4), 15);
        assert_eq!(world.get_block(BlockPos::new(4, 1, 4)), builtin::OBSIDIAN);
        assert_eq!(world.get_block(BlockPos::new(5, 1, 4)), builtin::WATER);
    }

    // 4. Lava source touched by flowing water -> OBSIDIAN in lava cell.
    {
        let mut world = make_flat_world(&registry, 0, 0);
        world
            .set_block(BlockPos::new(4, 1, 4), builtin::LAVA, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(5, 1, 4), builtin::WATER_LEVEL_5, &registry)
            .unwrap();
        engine.scheduled_update(&mut world, &registry, BlockPos::new(4, 1, 4), 15);
        assert_eq!(world.get_block(BlockPos::new(4, 1, 4)), builtin::OBSIDIAN);
        assert_eq!(
            world.get_block(BlockPos::new(5, 1, 4)),
            builtin::WATER_LEVEL_5
        );
    }

    // 5. Downward water into lava source -> OBSIDIAN; downward water into flowing lava -> COBBLESTONE;
    //    downward lava into water -> STONE.
    {
        let mut world = make_flat_world(&registry, 0, 0);
        world
            .set_block(BlockPos::new(2, 2, 2), builtin::WATER, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(2, 1, 2), builtin::LAVA, &registry)
            .unwrap();
        engine.scheduled_update(&mut world, &registry, BlockPos::new(2, 2, 2), 5);
        assert_eq!(world.get_block(BlockPos::new(2, 1, 2)), builtin::OBSIDIAN);

        world
            .set_block(BlockPos::new(6, 2, 2), builtin::WATER, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(6, 1, 2), builtin::LAVA_LEVEL_3, &registry)
            .unwrap();
        engine.scheduled_update(&mut world, &registry, BlockPos::new(6, 2, 2), 5);
        assert_eq!(
            world.get_block(BlockPos::new(6, 1, 2)),
            builtin::COBBLESTONE
        );

        world
            .set_block(BlockPos::new(10, 2, 2), builtin::LAVA, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(10, 1, 2), builtin::WATER_LEVEL_7, &registry)
            .unwrap();
        engine.scheduled_update(&mut world, &registry, BlockPos::new(10, 2, 2), 15);
        assert_eq!(world.get_block(BlockPos::new(10, 1, 2)), builtin::STONE);
    }
}

#[test]
fn source_ocean_and_lava_lake_stable_zero_edits() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 0, 0);
    let mut engine = BehaviorEngine::new();

    // Create a stone-walled 5x5x2 water ocean and 5x5x2 lava lake.
    for x in 1..=7 {
        for z in 1..=7 {
            for y in 1..=2 {
                let border = x == 1 || x == 7 || z == 1 || z == 7;
                let state = if border {
                    builtin::STONE
                } else {
                    builtin::WATER
                };
                world
                    .set_block(BlockPos::new(x, y, z), state, &registry)
                    .unwrap();
            }
        }
    }
    for x in 8..=14 {
        for z in 8..=14 {
            for y in 1..=2 {
                let border = x == 8 || x == 14 || z == 8 || z == 14;
                let state = if border {
                    builtin::STONE
                } else {
                    builtin::LAVA
                };
                world
                    .set_block(BlockPos::new(x, y, z), state, &registry)
                    .unwrap();
            }
        }
    }

    let hash_before = world.world_hash();
    for round in 0..5u64 {
        for x in 2..=6 {
            for z in 2..=6 {
                for y in 1..=2 {
                    let out = engine.scheduled_update(
                        &mut world,
                        &registry,
                        BlockPos::new(x, y, z),
                        round,
                    );
                    assert!(out.is_empty(), "water ocean should be completely stable");
                }
            }
        }
        for x in 9..=13 {
            for z in 9..=13 {
                for y in 1..=2 {
                    let out = engine.scheduled_update(
                        &mut world,
                        &registry,
                        BlockPos::new(x, y, z),
                        round,
                    );
                    assert!(out.is_empty(), "lava lake should be completely stable");
                }
            }
        }
    }
    assert_eq!(world.world_hash(), hash_before);
}

#[test]
fn flow_stops_at_unloaded_chunk_border_without_writing_or_panicking() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 0, 0); // Only chunk (0, 0) loaded.
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    let border_pos = BlockPos::new(15, 1, 8);
    world
        .set_block(border_pos, builtin::WATER, &registry)
        .unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, border_pos));

    run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 100);
    assert!(queue.is_empty());

    // Chunk (1, 0) is unloaded; must never be created, written, or panicked on.
    assert!(!world.contains_chunk(ChunkPos::new(1, 0)));
    assert_eq!(world.get_block(BlockPos::new(16, 1, 8)), builtin::AIR);
    // Inside loaded chunk (0, 0), water still flowed west/north/south.
    assert_eq!(
        world.get_block(BlockPos::new(14, 1, 8)),
        builtin::WATER_LEVEL_7
    );

    // Calling scheduled_update on unloaded chunk or out-of-bounds Y is a safe no-op.
    assert!(engine
        .scheduled_update(&mut world, &registry, BlockPos::new(16, 1, 8), 100)
        .is_empty());
    assert!(engine
        .scheduled_update(&mut world, &registry, BlockPos::new(0, MIN_Y - 1, 0), 100)
        .is_empty());
    assert!(engine
        .scheduled_update(&mut world, &registry, BlockPos::new(0, MAX_Y + 1, 0), 100)
        .is_empty());
}

#[test]
fn fluids_do_not_replace_solid_torch_slab_or_lantern() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 0, 0);
    let mut engine = BehaviorEngine::new();

    let center = BlockPos::new(5, 1, 5);
    world.set_block(center, builtin::WATER, &registry).unwrap();
    world
        .set_block(BlockPos::new(5, 1, 6), builtin::TORCH, &registry)
        .unwrap();
    world
        .set_block(BlockPos::new(5, 1, 4), builtin::OAK_SLAB_BOTTOM, &registry)
        .unwrap();
    world
        .set_block(BlockPos::new(6, 1, 5), builtin::LANTERN, &registry)
        .unwrap();
    world
        .set_block(BlockPos::new(4, 1, 5), builtin::STONE, &registry)
        .unwrap();

    let outcome = engine.scheduled_update(&mut world, &registry, center, 5);
    assert!(outcome.is_empty());
    assert_eq!(world.get_block(BlockPos::new(5, 1, 6)), builtin::TORCH);
    assert_eq!(
        world.get_block(BlockPos::new(5, 1, 4)),
        builtin::OAK_SLAB_BOTTOM
    );
    assert_eq!(world.get_block(BlockPos::new(6, 1, 5)), builtin::LANTERN);
    assert_eq!(world.get_block(BlockPos::new(4, 1, 5)), builtin::STONE);
}

#[test]
fn sand_column_converts_to_falling_entities_bottom_first() {
    // Minecraft model: unsupported gravity blocks convert to falling
    // entities (zc-entities owns motion/landing), bottom of the column
    // first; behavior emits one spawn per conversion and clears cells.
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 0, 0);
    let mut engine = BehaviorEngine::new();
    for y in 4..=6 {
        world
            .set_block(BlockPos::new(4, y, 4), builtin::SAND, &registry)
            .unwrap();
    }
    // Supported column (floor at y=0..1 in flat world helper is below;
    // y=4 has air below) -> bottom converts first.
    let out = engine.scheduled_update(&mut world, &registry, BlockPos::new(4, 4, 4), 2);
    assert_eq!(out.falling_spawns.len(), 1);
    assert_eq!(out.falling_spawns[0].pos, BlockPos::new(4, 4, 4));
    assert_eq!(out.falling_spawns[0].state, builtin::SAND);
    assert_eq!(world.get_block(BlockPos::new(4, 4, 4)), builtin::AIR);
    assert_eq!(world.get_block(BlockPos::new(4, 5, 4)), builtin::SAND);
    // Next conversions follow as support disappears.
    let out = engine.scheduled_update(&mut world, &registry, BlockPos::new(4, 5, 4), 2);
    assert_eq!(out.falling_spawns.len(), 1);
    let out = engine.scheduled_update(&mut world, &registry, BlockPos::new(4, 6, 4), 2);
    assert_eq!(out.falling_spawns.len(), 1);
    // Resting on a full cube: no conversion.
    world
        .set_block(BlockPos::new(4, 1, 4), builtin::SAND, &registry)
        .unwrap();
    let out = engine.scheduled_update(&mut world, &registry, BlockPos::new(4, 1, 4), 2);
    assert!(out.falling_spawns.is_empty());
    assert_eq!(world.get_block(BlockPos::new(4, 1, 4)), builtin::SAND);
}

#[test]
fn sand_over_water_and_torch_converts_occupants_survive() {
    // Old cell-teleport model deleted the torch; Minecraft converts to
    // an entity and the torch/water survive (entity breaks into an
    // item on the torch cell - asserted in zc-entities tests).
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 0, 0);
    let mut engine = BehaviorEngine::new();
    world
        .set_block(BlockPos::new(4, 1, 4), builtin::TORCH, &registry)
        .unwrap();
    world
        .set_block(BlockPos::new(4, 2, 4), builtin::WATER, &registry)
        .unwrap();
    world
        .set_block(BlockPos::new(4, 3, 4), builtin::SAND, &registry)
        .unwrap();
    let out = engine.scheduled_update(&mut world, &registry, BlockPos::new(4, 3, 4), 2);
    assert_eq!(out.falling_spawns.len(), 1);
    assert_eq!(world.get_block(BlockPos::new(4, 3, 4)), builtin::AIR);
    assert_eq!(world.get_block(BlockPos::new(4, 2, 4)), builtin::WATER);
    assert_eq!(world.get_block(BlockPos::new(4, 1, 4)), builtin::TORCH);
}

#[test]
fn gravel_over_bottom_slab_and_lantern_converts_bounds_safe() {
    // Bottom slab / lantern are NOT support in Minecraft: gravel
    // converts to an entity and breaks into an item on them.
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 0, 0);
    let mut engine = BehaviorEngine::new();
    world
        .set_block(BlockPos::new(2, 1, 2), builtin::OAK_SLAB_BOTTOM, &registry)
        .unwrap();
    world
        .set_block(BlockPos::new(2, 2, 2), builtin::GRAVEL, &registry)
        .unwrap();
    let out = engine.scheduled_update(&mut world, &registry, BlockPos::new(2, 2, 2), 2);
    assert_eq!(out.falling_spawns.len(), 1);
    assert_eq!(
        world.get_block(BlockPos::new(2, 1, 2)),
        builtin::OAK_SLAB_BOTTOM
    );
    world
        .set_block(BlockPos::new(6, 1, 2), builtin::LANTERN, &registry)
        .unwrap();
    world
        .set_block(BlockPos::new(6, 2, 2), builtin::GRAVEL, &registry)
        .unwrap();
    let out = engine.scheduled_update(&mut world, &registry, BlockPos::new(6, 2, 2), 2);
    assert_eq!(out.falling_spawns.len(), 1);
    assert_eq!(world.get_block(BlockPos::new(6, 1, 2)), builtin::LANTERN);
    // Top slab IS support (full top surface).
    world
        .set_block(BlockPos::new(8, 1, 2), builtin::OAK_SLAB_TOP, &registry)
        .unwrap();
    world
        .set_block(BlockPos::new(8, 2, 2), builtin::SAND, &registry)
        .unwrap();
    let out = engine.scheduled_update(&mut world, &registry, BlockPos::new(8, 2, 2), 2);
    assert!(out.falling_spawns.is_empty());
    assert_eq!(world.get_block(BlockPos::new(8, 2, 2)), builtin::SAND);
    // Bounds: MIN_Y and unloaded chunk are safe no-ops.
    let bottom = BlockPos::new(10, MIN_Y, 10);
    world.set_block(bottom, builtin::SAND, &registry).unwrap();
    assert!(engine
        .scheduled_update(&mut world, &registry, bottom, 10)
        .is_empty());
    assert_eq!(world.get_block(bottom), builtin::SAND);
    let unloaded = BlockPos::new(100, 10, 100);
    assert!(engine
        .scheduled_update(&mut world, &registry, unloaded, 10)
        .is_empty());
}

#[test]
fn priority_falling_executes_before_fluid_on_same_tick() {
    const _: () = assert!(PRIORITY_FALLING < PRIORITY_FLUID);
    assert_eq!(update_priority(builtin::SAND), Some(PRIORITY_FALLING));
    assert_eq!(update_priority(builtin::GRAVEL), Some(PRIORITY_FALLING));
    assert_eq!(update_priority(builtin::WATER), Some(PRIORITY_FLUID));
    assert_eq!(update_priority(builtin::LAVA), Some(PRIORITY_FLUID));
    assert_eq!(update_priority(builtin::STONE), None);

    let mut queue = TestScheduleQueue::default();
    let fluid_pos = BlockPos::new(1, 1, 1);
    let sand_pos = BlockPos::new(2, 2, 2);

    // Enqueue fluid first, then falling, both due on tick 10.
    queue.enqueue(
        5,
        ScheduleRequest {
            pos: fluid_pos,
            delay_ticks: WATER_TICK_DELAY,
            priority: PRIORITY_FLUID,
        },
    );
    queue.enqueue(
        8,
        ScheduleRequest {
            pos: sand_pos,
            delay_ticks: FALLING_TICK_DELAY,
            priority: PRIORITY_FALLING,
        },
    );

    let mut due = Vec::new();
    queue.take_due(10, &mut due);
    assert_eq!(due.len(), 2);
    assert_eq!(due[0].pos, sand_pos);
    assert_eq!(due[1].pos, fluid_pos);
}

#[test]
fn neighbor_changed_returns_deterministic_bounded_requests() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 0, 0);
    let engine = BehaviorEngine::new();

    let center = BlockPos::new(5, 5, 5);
    world.set_block(center, builtin::WATER, &registry).unwrap();
    world
        .set_block(BlockPos::new(5, 6, 5), builtin::SAND, &registry)
        .unwrap();
    world
        .set_block(BlockPos::new(5, 4, 5), builtin::GRAVEL, &registry)
        .unwrap();
    world
        .set_block(BlockPos::new(5, 5, 6), builtin::LAVA, &registry)
        .unwrap();
    world
        .set_block(BlockPos::new(5, 5, 4), builtin::STONE, &registry)
        .unwrap();

    let reqs = engine.neighbor_changed(&registry, &world, center);
    assert!(reqs.len() <= MAX_SCHEDULES_PER_NEIGHBOR_CHANGE);
    let positions: Vec<BlockPos> = reqs.iter().map(|r| r.pos).collect();
    // center, Up (sand), Down (gravel), South (lava). North (stone), East/West (air) excluded.
    assert_eq!(
        positions,
        vec![
            center,
            BlockPos::new(5, 6, 5),
            BlockPos::new(5, 4, 5),
            BlockPos::new(5, 5, 6),
        ]
    );
    assert_eq!(NEIGHBOR_ORDER.len(), 6);
    assert_eq!(HORIZONTAL_DIRECTIONS.len(), 4);
}

#[test]
fn determinism_scripted_sequence_identical_edits_and_world_hash() {
    fn run_script() -> (Vec<BehaviorEdit>, u64) {
        let registry = Registry::builtin();
        let mut world = make_flat_world(&registry, 1, 0);
        let mut engine = BehaviorEngine::new();
        let mut queue = TestScheduleQueue::default();

        // Water source, lava source nearby, sand column, gravel over slab.
        world
            .set_block(BlockPos::new(0, 1, 0), builtin::WATER, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(3, 1, 0), builtin::LAVA, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(-3, 4, 2), builtin::SAND, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(-3, 5, 2), builtin::SAND, &registry)
            .unwrap();
        world
            .set_block(
                BlockPos::new(-5, 1, -2),
                builtin::OAK_SLAB_BOTTOM,
                &registry,
            )
            .unwrap();
        world
            .set_block(BlockPos::new(-5, 4, -2), builtin::GRAVEL, &registry)
            .unwrap();

        for p in [
            BlockPos::new(0, 1, 0),
            BlockPos::new(3, 1, 0),
            BlockPos::new(-3, 4, 2),
            BlockPos::new(-3, 5, 2),
            BlockPos::new(-5, 4, -2),
        ] {
            queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, p));
        }

        let (t1, mut edits) =
            run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 120);

        // Remove the water source midway and let it drain.
        world
            .set_block(BlockPos::new(0, 1, 0), builtin::AIR, &registry)
            .unwrap();
        queue.enqueue_all(
            t1,
            &engine.neighbor_changed(&registry, &world, BlockPos::new(0, 1, 0)),
        );
        let (_t2, edits2) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t1, 300);
        edits.extend(edits2);
        (edits, world.world_hash())
    }

    let (edits_a, hash_a) = run_script();
    let (edits_b, hash_b) = run_script();
    assert!(!edits_a.is_empty());
    assert_eq!(edits_a, edits_b);
    assert_eq!(hash_a, hash_b);
}

#[test]
fn outcome_bounds_never_exceeded_even_in_worst_case() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 0, 0);
    let mut engine = BehaviorEngine::new();

    // Worst-case fluid step: flowing water cell upgrading from level 1 to level 7 (water above),
    // surrounded on all 4 horizontal sides by lava sources (turning all 4 into stone),
    // while every neighbor of those 4 lava cells is water (eligible to be scheduled).
    let center = BlockPos::new(8, 2, 8);
    for x in 5..=11 {
        for z in 5..=11 {
            for y in 1..=3 {
                world
                    .set_block(BlockPos::new(x, y, z), builtin::WATER, &registry)
                    .unwrap();
            }
        }
    }
    world
        .set_block(center, builtin::WATER_LEVEL_1, &registry)
        .unwrap();
    world
        .set_block(BlockPos::new(8, 1, 8), builtin::WATER, &registry)
        .unwrap();
    for dir in HORIZONTAL_DIRECTIONS {
        world
            .set_block(center.offset(dir), builtin::LAVA, &registry)
            .unwrap();
    }

    let outcome: BehaviorOutcome = engine.scheduled_update(&mut world, &registry, center, 5);
    // Contact converts all 4 lava sources to obsidian in one update;
    // bounds must hold regardless.
    assert!(outcome.edits.len() >= 4, "edits: {}", outcome.edits.len());
    assert!(outcome.edits.len() <= MAX_EDITS_PER_UPDATE);
    assert!(outcome.schedule.len() <= MAX_SCHEDULES_PER_UPDATE);

    // Ensure all scheduled positions in one outcome are unique (deduplicated).
    for i in 0..outcome.schedule.len() {
        for j in (i + 1)..outcome.schedule.len() {
            assert_ne!(
                outcome.schedule[i].pos, outcome.schedule[j].pos,
                "duplicate schedule position in outcome"
            );
        }
    }
}

#[test]
fn type_sizes_and_api_helpers() {
    assert_eq!(size_of::<BehaviorEdit>(), 16);
    assert_eq!(size_of::<ScheduleRequest>(), 24);
    assert_eq!(size_of::<BehaviorConfig>(), 32);
    assert_eq!(size_of::<BehaviorEngine>(), 32);

    assert!(is_falling_block(builtin::SAND));
    assert!(is_falling_block(builtin::GRAVEL));
    assert!(!is_falling_block(builtin::STONE));
    assert!(!is_falling_block(BlockStateId::AIR));

    assert_eq!(falling_level(FluidKind::Water), WATER_FALLING_LEVEL);
    assert_eq!(falling_level(FluidKind::Lava), LAVA_FALLING_LEVEL);

    assert_eq!(next_horizontal_level(FluidKind::Water, 8), 7);
    assert_eq!(next_horizontal_level(FluidKind::Water, 1), 0);
    assert_eq!(next_horizontal_level(FluidKind::Lava, 8), 3);
    assert_eq!(next_horizontal_level(FluidKind::Lava, 3), 2);
    assert_eq!(next_horizontal_level(FluidKind::Lava, 2), 1);
    assert_eq!(next_horizontal_level(FluidKind::Lava, 1), 0);

    let custom = BehaviorEngine::with_config(BehaviorConfig {
        water_tick_delay: 7,
        lava_tick_delay: 20,
        falling_tick_delay: 3,
        infinite_water: false,
    });
    let registry = Registry::builtin();
    assert_eq!(custom.update_delay(&registry, builtin::WATER), Some(7));
    assert_eq!(custom.update_delay(&registry, builtin::LAVA), Some(20));
    assert_eq!(custom.update_delay(&registry, builtin::SAND), Some(3));
    // Gravity wake is schema-driven: red sand wakes like sand.
    assert_eq!(custom.update_delay(&registry, builtin::RED_SAND), Some(3));
    assert_eq!(custom.update_delay(&registry, builtin::STONE), None);
}

// ============================================================================
// R6a Roast Regression & Adversarial Tests
// ============================================================================

#[test]
fn water_channel_dries_completely_and_partial_decay_re_spreads() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 1, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    // Build a 1-wide stone-walled channel along +X from x=0..=8 at y=1.
    for x in -1..=9 {
        world
            .set_block(BlockPos::new(x, 1, -1), builtin::STONE, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(x, 1, 1), builtin::STONE, &registry)
            .unwrap();
    }
    world
        .set_block(BlockPos::new(-1, 1, 0), builtin::STONE, &registry)
        .unwrap();

    let source = BlockPos::new(0, 1, 0);
    world.set_block(source, builtin::WATER, &registry).unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, source));
    let (t1, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 200);
    assert!(queue.is_empty());
    assert_eq!(
        world.get_block(BlockPos::new(1, 1, 0)),
        builtin::WATER_LEVEL_7
    );
    assert_eq!(
        world.get_block(BlockPos::new(7, 1, 0)),
        builtin::WATER_LEVEL_1
    );

    // Remove the source and verify the full 7-cell channel dries completely to AIR.
    world.set_block(source, builtin::AIR, &registry).unwrap();
    queue.enqueue_all(t1, &engine.neighbor_changed(&registry, &world, source));
    let (_t2, dry_edits) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t1, 400);
    assert!(queue.is_empty());
    assert!(!dry_edits.is_empty());
    for x in 0..=8 {
        assert_eq!(world.get_block(BlockPos::new(x, 1, 0)), builtin::AIR);
    }

    // Also verify partial decay still re-spreads when a second source remains at x=3.
    world.set_block(source, builtin::WATER, &registry).unwrap();
    world
        .set_block(BlockPos::new(3, 1, 0), builtin::WATER, &registry)
        .unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, source));
    queue.enqueue_all(
        0,
        &engine.neighbor_changed(&registry, &world, BlockPos::new(3, 1, 0)),
    );
    let (t3, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 100);
    assert!(queue.is_empty());

    world.set_block(source, builtin::AIR, &registry).unwrap();
    queue.enqueue_all(t3, &engine.neighbor_changed(&registry, &world, source));
    run_until_idle(&mut engine, &mut world, &registry, &mut queue, t3, 200);
    assert!(queue.is_empty());
    assert_eq!(
        world.get_block(BlockPos::new(2, 1, 0)),
        builtin::WATER_LEVEL_7
    );
    assert_eq!(
        world.get_block(BlockPos::new(1, 1, 0)),
        builtin::WATER_LEVEL_6
    );
    assert_eq!(
        world.get_block(BlockPos::new(0, 1, 0)),
        builtin::WATER_LEVEL_5
    );
}

#[test]
fn regression_falling_block_not_deleted_on_custom_registry_missing_state() {
    let full_registry = Registry::builtin();
    let minimal_registry = Registry::builder().build(); // Only AIR (0) is registered.
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());

    let pos = BlockPos::new(4, 5, 4);
    let below = BlockPos::new(4, 4, 4);
    world.set_block(pos, builtin::SAND, &full_registry).unwrap();

    let mut engine = BehaviorEngine::new();
    let outcome = engine.scheduled_update(&mut world, &minimal_registry, pos, 2);
    assert!(outcome.is_empty());
    assert_eq!(
        world.get_block(pos),
        builtin::SAND,
        "SAND must not be cleared when destination write cannot succeed in custom registry"
    );
    assert_eq!(world.get_block(below), builtin::AIR);
}

#[test]
fn regression_schedule_request_for_is_const_fn() {
    // No longer const: gravity wake reads the registry schema.
    let engine = BehaviorEngine::new();
    let registry = Registry::builtin();
    const POS: BlockPos = BlockPos::new(1, 2, 3);
    let water_req = engine.schedule_request_for(&registry, POS, builtin::WATER);
    let lava_req = engine.schedule_request_for(&registry, POS, builtin::LAVA);
    let sand_req = engine.schedule_request_for(&registry, POS, builtin::SAND);
    let stone_req = engine.schedule_request_for(&registry, POS, builtin::STONE);
    #[allow(non_snake_case)]
    let (WATER_REQ, LAVA_REQ, SAND_REQ, STONE_REQ) = (water_req, lava_req, sand_req, stone_req);

    assert_eq!(
        WATER_REQ,
        Some(ScheduleRequest {
            pos: POS,
            delay_ticks: WATER_TICK_DELAY,
            priority: PRIORITY_FLUID,
        })
    );
    assert_eq!(
        LAVA_REQ,
        Some(ScheduleRequest {
            pos: POS,
            delay_ticks: LAVA_TICK_DELAY,
            priority: PRIORITY_FLUID,
        })
    );
    assert_eq!(
        SAND_REQ,
        Some(ScheduleRequest {
            pos: POS,
            delay_ticks: FALLING_TICK_DELAY,
            priority: PRIORITY_FALLING,
        })
    );
    assert_eq!(STONE_REQ, None);
}

#[test]
fn regression_next_horizontal_level_out_of_range_returns_zero() {
    // Valid water levels 8..=1 decay by 1.
    for lvl in 1..=8u8 {
        assert_eq!(next_horizontal_level(FluidKind::Water, lvl), lvl - 1);
    }
    // Out-of-range water levels return 0 consistently with lava.
    for invalid in [0u8, 9, 10, 100, u8::MAX] {
        assert_eq!(next_horizontal_level(FluidKind::Water, invalid), 0);
    }
    // Valid lava levels: 8->3, 3->2, 2->1, 1->0; all other values -> 0.
    assert_eq!(next_horizontal_level(FluidKind::Lava, 8), 3);
    assert_eq!(next_horizontal_level(FluidKind::Lava, 3), 2);
    assert_eq!(next_horizontal_level(FluidKind::Lava, 2), 1);
    assert_eq!(next_horizontal_level(FluidKind::Lava, 1), 0);
    for invalid in [0u8, 4, 5, 6, 7, 9, 100, u8::MAX] {
        assert_eq!(next_horizontal_level(FluidKind::Lava, invalid), 0);
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn exhaustive_water_lava_interaction_matrix_all_directions() {
    let registry = Registry::builtin();
    let mut engine = BehaviorEngine::new();

    // Horizontal: Minecraft contact rules. Water converts the lava
    // cell (source -> obsidian, flowing -> cobblestone). Lava converts
    // its OWN cell (source -> obsidian, flowing -> cobblestone) and
    // the water survives. Expected: (incoming, target, src_after, tgt_after).
    let cases = [
        (
            builtin::WATER,
            builtin::LAVA,
            builtin::WATER,
            builtin::OBSIDIAN,
        ),
        (
            builtin::WATER,
            builtin::LAVA_LEVEL_3,
            builtin::WATER,
            builtin::COBBLESTONE,
        ),
        (
            builtin::WATER_LEVEL_7,
            builtin::LAVA,
            builtin::WATER_LEVEL_7,
            builtin::OBSIDIAN,
        ),
        (
            builtin::WATER_LEVEL_2,
            builtin::LAVA_LEVEL_2,
            builtin::WATER_LEVEL_2,
            builtin::COBBLESTONE,
        ),
        (
            builtin::LAVA,
            builtin::WATER,
            builtin::OBSIDIAN,
            builtin::WATER,
        ),
        (
            builtin::LAVA,
            builtin::WATER_LEVEL_7,
            builtin::OBSIDIAN,
            builtin::WATER_LEVEL_7,
        ),
        (
            builtin::LAVA_LEVEL_3,
            builtin::WATER,
            builtin::COBBLESTONE,
            builtin::WATER,
        ),
        (
            builtin::LAVA_LEVEL_2,
            builtin::WATER_LEVEL_4,
            builtin::COBBLESTONE,
            builtin::WATER_LEVEL_4,
        ),
    ];

    for (incoming, target_fluid, expected_src, expected_tgt) in cases {
        for dir in HORIZONTAL_DIRECTIONS {
            let mut world = make_flat_world(&registry, 0, 0);
            let src_pos = BlockPos::new(8, 1, 8);
            let tgt_pos = src_pos.offset(dir);
            if !builtin::is_fluid_source(incoming) {
                let feeder = match builtin::fluid_kind(incoming).unwrap() {
                    FluidKind::Water => builtin::WATER,
                    FluidKind::Lava => builtin::LAVA,
                };
                let back = match dir {
                    zc_world::Direction::South => zc_world::Direction::North,
                    zc_world::Direction::North => zc_world::Direction::South,
                    zc_world::Direction::East => zc_world::Direction::West,
                    _ => zc_world::Direction::East,
                };
                world
                    .set_block(src_pos.offset(back), feeder, &registry)
                    .unwrap();
            }
            world.set_block(src_pos, incoming, &registry).unwrap();
            world.set_block(tgt_pos, target_fluid, &registry).unwrap();

            engine.scheduled_update(&mut world, &registry, src_pos, 15);
            // Flowing water may legitimately re-level from its feeder
            // before contact; assert kind for water, exact otherwise.
            let src_after = world.get_block(src_pos);
            if builtin::fluid_kind(expected_src) == Some(FluidKind::Water) {
                assert_eq!(
                    builtin::fluid_kind(src_after),
                    Some(FluidKind::Water),
                    "src water must survive incoming={incoming} dir={dir:?}"
                );
            } else {
                assert_eq!(
                    src_after, expected_src,
                    "src mismatch incoming={incoming} target={target_fluid} dir={dir:?}"
                );
            }
            assert_eq!(
                world.get_block(tgt_pos),
                expected_tgt,
                "tgt mismatch incoming={incoming} target={target_fluid} dir={dir:?}"
            );
        }
    }

    // Level-1 water has zero spread reach, but CONTACT still converts:
    // water touching a lava source makes obsidian regardless of flow.
    {
        let mut world = make_flat_world(&registry, 0, 0);
        let p = BlockPos::new(8, 1, 8);
        world
            .set_block(BlockPos::new(7, 1, 8), builtin::WATER_LEVEL_2, &registry)
            .unwrap();
        world
            .set_block(p, builtin::WATER_LEVEL_1, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(9, 1, 8), builtin::LAVA, &registry)
            .unwrap();
        engine.scheduled_update(&mut world, &registry, p, 5);
        assert_eq!(world.get_block(BlockPos::new(9, 1, 8)), builtin::OBSIDIAN);
    }

    // Downward: even level-1 flowing water/lava flows down into opposite fluid and solidifies.
    let down_cases = [
        (builtin::WATER_LEVEL_1, builtin::LAVA, builtin::OBSIDIAN),
        (
            builtin::WATER_LEVEL_1,
            builtin::LAVA_LEVEL_1,
            builtin::COBBLESTONE,
        ),
        (builtin::LAVA_LEVEL_1, builtin::WATER, builtin::STONE),
        (
            builtin::LAVA_LEVEL_1,
            builtin::WATER_LEVEL_1,
            builtin::STONE,
        ),
    ];
    for (upper, lower, expected_solid) in down_cases {
        let mut world = make_flat_world(&registry, 0, 0);
        let top = BlockPos::new(8, 2, 8);
        let bot = BlockPos::new(8, 1, 8);
        // Feed `top` horizontally so level 1 stays at level 1 during recompute.
        let feeder = match builtin::fluid_kind(upper).unwrap() {
            FluidKind::Water => builtin::WATER_LEVEL_2,
            FluidKind::Lava => builtin::LAVA_LEVEL_2,
        };
        world
            .set_block(BlockPos::new(7, 2, 8), feeder, &registry)
            .unwrap();
        world.set_block(top, upper, &registry).unwrap();
        world.set_block(bot, lower, &registry).unwrap();

        engine.scheduled_update(&mut world, &registry, top, 15);
        assert_eq!(world.get_block(bot), expected_solid);
    }

    // Upward placement: placing water directly under lava wakes lava via neighbor_changed,
    // which then flows down and turns the water into stone.
    {
        let mut world = make_flat_world(&registry, 0, 0);
        let mut queue = TestScheduleQueue::default();
        let top = BlockPos::new(8, 2, 8);
        let bot = BlockPos::new(8, 1, 8);
        world.set_block(top, builtin::LAVA, &registry).unwrap();
        world.set_block(bot, builtin::WATER, &registry).unwrap();
        queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, bot));
        run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 40);
        assert_eq!(world.get_block(bot), builtin::STONE);
    }
}

#[test]
fn infinite_water_edge_cases_and_config_toggle() {
    let registry = Registry::builtin();
    let mut engine = BehaviorEngine::new();

    // 1. Classic 2x2 diagonal pool forms 4 sources.
    {
        let mut world = make_flat_world(&registry, 0, 0);
        let mut queue = TestScheduleQueue::default();
        for x in 3..=6 {
            for z in 3..=6 {
                if (x == 4 || x == 5) && (z == 4 || z == 5) {
                    continue;
                }
                world
                    .set_block(BlockPos::new(x, 1, z), builtin::STONE, &registry)
                    .unwrap();
            }
        }
        let s1 = BlockPos::new(4, 1, 4);
        let s2 = BlockPos::new(5, 1, 5);
        world.set_block(s1, builtin::WATER, &registry).unwrap();
        world.set_block(s2, builtin::WATER, &registry).unwrap();
        queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, s1));
        queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, s2));
        run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 60);
        assert!(queue.is_empty());
        for x in 4..=5 {
            for z in 4..=5 {
                assert_eq!(world.get_block(BlockPos::new(x, 1, z)), builtin::WATER);
            }
        }
    }

    // 2. False-positive guards: must NOT form source over AIR, WATER_LEVEL_7, LAVA, TORCH, or MIN_Y.
    for below_state in [
        builtin::AIR,
        builtin::WATER_LEVEL_7,
        builtin::LAVA,
        builtin::TORCH,
    ] {
        let mut world = World::new();
        world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
        world
            .set_block(BlockPos::new(4, 2, 4), builtin::WATER, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(6, 2, 4), builtin::WATER, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(5, 2, 4), builtin::WATER_LEVEL_7, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(5, 1, 4), below_state, &registry)
            .unwrap();
        engine.scheduled_update(&mut world, &registry, BlockPos::new(5, 2, 4), 5);
        assert_eq!(
            world.get_block(BlockPos::new(5, 2, 4)),
            builtin::WATER_LEVEL_7,
            "infinite water must not trigger over {below_state}"
        );
    }

    // At MIN_Y (no cell below), infinite water must not trigger.
    {
        let mut world = World::new();
        world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
        world
            .set_block(BlockPos::new(4, MIN_Y, 4), builtin::WATER, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(6, MIN_Y, 4), builtin::WATER, &registry)
            .unwrap();
        world
            .set_block(
                BlockPos::new(5, MIN_Y, 4),
                builtin::WATER_LEVEL_7,
                &registry,
            )
            .unwrap();
        engine.scheduled_update(&mut world, &registry, BlockPos::new(5, MIN_Y, 4), 5);
        assert_eq!(
            world.get_block(BlockPos::new(5, MIN_Y, 4)),
            builtin::WATER_LEVEL_7
        );
    }

    // 3. Config toggle `infinite_water: false` disables source creation over solid floor.
    {
        let mut no_inf = BehaviorEngine::with_config(BehaviorConfig {
            infinite_water: false,
            ..BehaviorConfig::new()
        });
        let mut world = make_flat_world(&registry, 0, 0);
        world
            .set_block(BlockPos::new(4, 1, 4), builtin::WATER, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(6, 1, 4), builtin::WATER, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(5, 1, 4), builtin::WATER_LEVEL_7, &registry)
            .unwrap();
        no_inf.scheduled_update(&mut world, &registry, BlockPos::new(5, 1, 4), 5);
        assert_eq!(
            world.get_block(BlockPos::new(5, 1, 4)),
            builtin::WATER_LEVEL_7
        );
    }
}

#[test]
fn fluid_flow_non_replaceable_blocks_chunk_seams_and_y_edges() {
    let registry = Registry::builtin();
    let mut engine = BehaviorEngine::new();

    // 1. Leaves, glass, and top slab are never replaced by water or lava.
    {
        let mut world = make_flat_world(&registry, 0, 0);
        let center = BlockPos::new(8, 1, 8);
        world.set_block(center, builtin::LAVA, &registry).unwrap();
        world
            .set_block(BlockPos::new(8, 1, 9), builtin::OAK_LEAVES, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(8, 1, 7), builtin::GLASS, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(9, 1, 8), builtin::OAK_SLAB_TOP, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(7, 1, 8), builtin::TORCH, &registry)
            .unwrap();
        let out = engine.scheduled_update(&mut world, &registry, center, 15);
        assert!(out.is_empty());
        assert_eq!(world.get_block(BlockPos::new(8, 1, 9)), builtin::OAK_LEAVES);
        assert_eq!(world.get_block(BlockPos::new(8, 1, 7)), builtin::GLASS);
        assert_eq!(
            world.get_block(BlockPos::new(9, 1, 8)),
            builtin::OAK_SLAB_TOP
        );
        assert_eq!(world.get_block(BlockPos::new(7, 1, 8)), builtin::TORCH);
    }

    // 2. Flow across negative (-1, 0) <-> (0, 0) and positive (0, 0) <-> (1, 0) chunk seams.
    {
        let mut world = make_flat_world(&registry, 1, 0);
        let mut queue = TestScheduleQueue::default();
        let neg_seam = BlockPos::new(-1, 1, 8);
        let pos_seam = BlockPos::new(15, 1, -8);
        world
            .set_block(neg_seam, builtin::WATER, &registry)
            .unwrap();
        world.set_block(pos_seam, builtin::LAVA, &registry).unwrap();
        queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, neg_seam));
        queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, pos_seam));
        run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 200);
        assert!(queue.is_empty());
        assert_eq!(
            world.get_block(BlockPos::new(0, 1, 8)),
            builtin::WATER_LEVEL_7
        );
        assert_eq!(
            world.get_block(BlockPos::new(6, 1, 8)),
            builtin::WATER_LEVEL_1
        );
        assert_eq!(
            world.get_block(BlockPos::new(16, 1, -8)),
            builtin::LAVA_LEVEL_3
        );
        assert_eq!(
            world.get_block(BlockPos::new(18, 1, -8)),
            builtin::LAVA_LEVEL_1
        );

        // Remove lava source and verify lava dries completely across the seam.
        world.set_block(pos_seam, builtin::AIR, &registry).unwrap();
        queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, pos_seam));
        run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 300);
        assert!(queue.is_empty());
        for dx in -4..=4 {
            assert_eq!(world.get_block(BlockPos::new(15 + dx, 1, -8)), builtin::AIR);
        }
    }

    // 3. MIN_Y and MAX_Y edges: water at MIN_Y spreads horizontally; water at MAX_Y falls cleanly.
    {
        let mut world = World::new();
        world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
        let min_p = BlockPos::new(8, MIN_Y, 8);
        let max_p = BlockPos::new(8, MAX_Y, 8);
        world.set_block(min_p, builtin::WATER, &registry).unwrap();
        world.set_block(max_p, builtin::WATER, &registry).unwrap();

        let out_min = engine.scheduled_update(&mut world, &registry, min_p, 5);
        assert_eq!(out_min.edits.len(), 4);
        assert_eq!(
            world.get_block(BlockPos::new(9, MIN_Y, 8)),
            builtin::WATER_LEVEL_7
        );

        let out_max = engine.scheduled_update(&mut world, &registry, max_p, 5);
        assert_eq!(out_max.edits.len(), 1);
        assert_eq!(
            world.get_block(BlockPos::new(8, MAX_Y - 1, 8)),
            builtin::WATER_LEVEL_7
        );
    }
}

#[test]
fn falling_conversion_order_and_support_removal() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 0, 0);
    let mut engine = BehaviorEngine::new();
    // Sand resting on top slab stays; removing the slab converts it.
    world
        .set_block(BlockPos::new(2, 1, 2), builtin::OAK_SLAB_TOP, &registry)
        .unwrap();
    world
        .set_block(BlockPos::new(2, 2, 2), builtin::SAND, &registry)
        .unwrap();
    let out = engine.scheduled_update(&mut world, &registry, BlockPos::new(2, 2, 2), 2);
    assert!(out.falling_spawns.is_empty());
    world
        .set_block(BlockPos::new(2, 1, 2), builtin::AIR, &registry)
        .unwrap();
    let out = engine.scheduled_update(&mut world, &registry, BlockPos::new(2, 2, 2), 2);
    assert_eq!(out.falling_spawns.len(), 1);
    assert_eq!(out.falling_spawns[0].state, builtin::SAND);
    // Out-of-order column: upper scheduled first still rests on lower
    // (lower is a full cube), then lower converts, then upper.
    world
        .set_block(BlockPos::new(10, 4, 10), builtin::SAND, &registry)
        .unwrap();
    world
        .set_block(BlockPos::new(10, 5, 10), builtin::GRAVEL, &registry)
        .unwrap();
    let out = engine.scheduled_update(&mut world, &registry, BlockPos::new(10, 5, 10), 2);
    assert!(out.falling_spawns.is_empty());
    let out = engine.scheduled_update(&mut world, &registry, BlockPos::new(10, 4, 10), 2);
    assert_eq!(out.falling_spawns[0].state, builtin::SAND);
    let out = engine.scheduled_update(&mut world, &registry, BlockPos::new(10, 5, 10), 2);
    assert_eq!(out.falling_spawns[0].state, builtin::GRAVEL);
}

#[test]
fn adversarial_checkerboard_fluids_full_chunk_ocean_and_extreme_coords() {
    let registry = Registry::builtin();

    // 1. 16x16 alternating water/lava checkerboard: deterministic, bounded, terminates.
    fn run_checkerboard(registry: &Registry) -> (usize, u64) {
        let mut world = make_flat_world(registry, 0, 0);
        let mut engine = BehaviorEngine::new();
        let mut queue = TestScheduleQueue::default();
        for x in 0..16 {
            for z in 0..16 {
                let state = if (x + z) % 2 == 0 {
                    builtin::WATER
                } else {
                    builtin::LAVA
                };
                let p = BlockPos::new(x, 1, z);
                world.set_block(p, state, registry).unwrap();
                queue.enqueue(0, engine.schedule_request_for(registry, p, state).unwrap());
            }
        }
        let (_t, edits) = run_until_idle(&mut engine, &mut world, registry, &mut queue, 0, 500);
        assert!(queue.is_empty(), "checkerboard fluids must terminate");
        (edits.len(), world.world_hash())
    }
    let (edits_a, hash_a) = run_checkerboard(&registry);
    let (edits_b, hash_b) = run_checkerboard(&registry);
    assert!(edits_a > 0);
    assert_eq!(edits_a, edits_b);
    assert_eq!(hash_a, hash_b);

    // 2. Full-chunk 16x16x2 water ocean produces zero edits and zero schedules.
    {
        let mut world = make_flat_world(&registry, 0, 0);
        let mut engine = BehaviorEngine::new();
        for x in 0..16 {
            for z in 0..16 {
                for y in 1..=2 {
                    world
                        .set_block(BlockPos::new(x, y, z), builtin::WATER, &registry)
                        .unwrap();
                }
            }
        }
        for x in 0..16 {
            for z in 0..16 {
                for y in 1..=2 {
                    let out =
                        engine.scheduled_update(&mut world, &registry, BlockPos::new(x, y, z), 5);
                    assert!(out.is_empty());
                }
            }
        }
    }

    // 3. Extreme i32::MIN / i32::MAX coordinates never panic or overflow.
    {
        let mut world = World::new();
        let mut engine = BehaviorEngine::new();
        let extreme_positions = [
            BlockPos::new(i32::MAX, 10, i32::MAX),
            BlockPos::new(i32::MIN, 10, i32::MIN),
            BlockPos::new(i32::MAX, MIN_Y, i32::MIN),
            BlockPos::new(i32::MIN, MAX_Y, i32::MAX),
            BlockPos::new(0, i32::MIN, 0),
            BlockPos::new(0, i32::MAX, 0),
        ];
        for pos in extreme_positions {
            world.insert_chunk(pos.chunk_pos(), ChunkColumn::new());
            if pos.is_in_bounds() {
                world.set_block(pos, builtin::WATER, &registry).unwrap();
            }
            let reqs = engine.neighbor_changed(&registry, &world, pos);
            assert!(reqs.len() <= MAX_SCHEDULES_PER_NEIGHBOR_CHANGE);
            let out = engine.scheduled_update(&mut world, &registry, pos, 5);
            assert!(out.edits.len() <= MAX_EDITS_PER_UPDATE);
            assert!(out.schedule.len() <= MAX_SCHEDULES_PER_UPDATE);
        }
    }
}

#[test]
fn owner_correction_obsidian_cobblestone_stone_interactions() {
    let registry = Registry::builtin();
    let mut engine = BehaviorEngine::new();

    // (1) Water flowing into a lava SOURCE -> OBSIDIAN (horizontal and downward).
    {
        let mut world = make_flat_world(&registry, 0, 0);
        world
            .set_block(BlockPos::new(4, 1, 4), builtin::WATER_LEVEL_7, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(3, 1, 4), builtin::WATER, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(5, 1, 4), builtin::LAVA, &registry)
            .unwrap();
        engine.scheduled_update(&mut world, &registry, BlockPos::new(4, 1, 4), 5);
        assert_eq!(world.get_block(BlockPos::new(5, 1, 4)), builtin::OBSIDIAN);

        world
            .set_block(BlockPos::new(8, 2, 8), builtin::WATER, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(8, 1, 8), builtin::LAVA, &registry)
            .unwrap();
        engine.scheduled_update(&mut world, &registry, BlockPos::new(8, 2, 8), 5);
        assert_eq!(world.get_block(BlockPos::new(8, 1, 8)), builtin::OBSIDIAN);
    }

    // (2) Water flowing into flowing lava -> COBBLESTONE (horizontal and downward).
    {
        let mut world = make_flat_world(&registry, 0, 0);
        world
            .set_block(BlockPos::new(4, 1, 4), builtin::WATER, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(5, 1, 4), builtin::LAVA_LEVEL_3, &registry)
            .unwrap();
        engine.scheduled_update(&mut world, &registry, BlockPos::new(4, 1, 4), 5);
        assert_eq!(
            world.get_block(BlockPos::new(5, 1, 4)),
            builtin::COBBLESTONE
        );

        world
            .set_block(BlockPos::new(8, 2, 8), builtin::WATER, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(8, 1, 8), builtin::LAVA_LEVEL_2, &registry)
            .unwrap();
        engine.scheduled_update(&mut world, &registry, BlockPos::new(8, 2, 8), 5);
        assert_eq!(
            world.get_block(BlockPos::new(8, 1, 8)),
            builtin::COBBLESTONE
        );
    }

    // (3) Lava flowing DOWN onto water from above -> STONE (source or flowing lava, onto source or flowing water).
    for (lava, water) in [
        (builtin::LAVA, builtin::WATER),
        (builtin::LAVA, builtin::WATER_LEVEL_5),
        (builtin::LAVA_LEVEL_3, builtin::WATER),
        (builtin::LAVA_LEVEL_2, builtin::WATER_LEVEL_3),
    ] {
        let mut world = make_flat_world(&registry, 0, 0);
        if !builtin::is_fluid_source(lava) {
            world
                .set_block(BlockPos::new(7, 2, 8), builtin::LAVA, &registry)
                .unwrap();
        }
        world
            .set_block(BlockPos::new(8, 2, 8), lava, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(8, 1, 8), water, &registry)
            .unwrap();
        engine.scheduled_update(&mut world, &registry, BlockPos::new(8, 2, 8), 15);
        assert_eq!(world.get_block(BlockPos::new(8, 1, 8)), builtin::STONE);
    }

    // (4) Flowing lava touching water horizontally -> COBBLESTONE in
    //     the LAVA cell; water survives (generator geometry).
    for water in [builtin::WATER, builtin::WATER_LEVEL_6] {
        let mut world = make_flat_world(&registry, 0, 0);
        world
            .set_block(BlockPos::new(3, 1, 4), builtin::LAVA, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(4, 1, 4), builtin::LAVA_LEVEL_3, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(5, 1, 4), water, &registry)
            .unwrap();
        engine.scheduled_update(&mut world, &registry, BlockPos::new(4, 1, 4), 15);
        assert_eq!(
            world.get_block(BlockPos::new(4, 1, 4)),
            builtin::COBBLESTONE
        );
        assert_eq!(world.get_block(BlockPos::new(5, 1, 4)), water);
    }

    // (5) Lava source touched by water on the side -> OBSIDIAN in the
    //     source cell; water survives. (A generator keeps water off the
    //     source so only the flowing cell converts, per (4).)
    for water in [builtin::WATER, builtin::WATER_LEVEL_6] {
        let mut world = make_flat_world(&registry, 0, 0);
        world
            .set_block(BlockPos::new(4, 1, 4), builtin::LAVA, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(5, 1, 4), water, &registry)
            .unwrap();
        engine.scheduled_update(&mut world, &registry, BlockPos::new(4, 1, 4), 15);
        assert_eq!(world.get_block(BlockPos::new(4, 1, 4)), builtin::OBSIDIAN);
        assert_eq!(world.get_block(BlockPos::new(5, 1, 4)), water);
    }
}

fn set_uniform_sky(world: &mut World, level: u8) {
    for x in 0..16 {
        for z in 0..16 {
            for y in 1..5 {
                let _ = world.set_sky_light(BlockPos::new(x, y, z), level);
            }
        }
    }
}

#[test]
fn grass_spread_decay_and_night_rules() {
    let registry = Registry::builtin();
    let mut engine = BehaviorEngine::new();
    // Deterministic RNG stub cycling dx=+1, dy=0, dz=0 per attempt.
    let mut cycle = [2u64, 3, 1].into_iter().cycle();
    let mut pick_east = move |_bound: u64| cycle.next().unwrap();

    // Spread: lit grass beside dirt converts the dirt.
    {
        let mut world = make_flat_world(&registry, 0, 0);
        world
            .set_block(BlockPos::new(4, 1, 4), builtin::GRASS_BLOCK, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(5, 1, 4), builtin::DIRT, &registry)
            .unwrap();
        set_uniform_sky(&mut world, 15);
        let outcome = engine.random_tick(
            &mut world,
            &registry,
            BlockPos::new(4, 1, 4),
            0,
            &mut pick_east,
        );
        assert_eq!(
            world.get_block(BlockPos::new(5, 1, 4)),
            builtin::GRASS_BLOCK
        );
        assert_eq!(outcome.edits.len(), 1);
    }
    // Night: sky darkening 11 -> brightness 4 < 9, no spread.
    {
        let mut world = make_flat_world(&registry, 0, 0);
        world
            .set_block(BlockPos::new(4, 1, 4), builtin::GRASS_BLOCK, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(5, 1, 4), builtin::DIRT, &registry)
            .unwrap();
        set_uniform_sky(&mut world, 15);
        engine.random_tick(
            &mut world,
            &registry,
            BlockPos::new(4, 1, 4),
            11,
            &mut pick_east,
        );
        assert_eq!(world.get_block(BlockPos::new(5, 1, 4)), builtin::DIRT);
    }
    // Decay: grass under opaque stone in darkness reverts to dirt.
    {
        let mut world = make_flat_world(&registry, 0, 0);
        world
            .set_block(BlockPos::new(4, 1, 4), builtin::GRASS_BLOCK, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(4, 2, 4), builtin::STONE, &registry)
            .unwrap();
        set_uniform_sky(&mut world, 0);
        engine.random_tick(
            &mut world,
            &registry,
            BlockPos::new(4, 1, 4),
            0,
            &mut pick_east,
        );
        assert_eq!(world.get_block(BlockPos::new(4, 1, 4)), builtin::DIRT);
    }
    // No decay under glass (opacity 0) even at low light.
    {
        let mut world = make_flat_world(&registry, 0, 0);
        world
            .set_block(BlockPos::new(4, 1, 4), builtin::GRASS_BLOCK, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(4, 2, 4), builtin::GLASS, &registry)
            .unwrap();
        set_uniform_sky(&mut world, 15);
        engine.random_tick(
            &mut world,
            &registry,
            BlockPos::new(4, 1, 4),
            11,
            &mut pick_east,
        );
        assert_eq!(
            world.get_block(BlockPos::new(4, 1, 4)),
            builtin::GRASS_BLOCK
        );
    }
    // Non-random-tick blocks never act.
    {
        let mut world = make_flat_world(&registry, 0, 0);
        world
            .set_block(BlockPos::new(4, 1, 4), builtin::STONE, &registry)
            .unwrap();
        set_uniform_sky(&mut world, 15);
        let outcome = engine.random_tick(
            &mut world,
            &registry,
            BlockPos::new(4, 1, 4),
            0,
            &mut pick_east,
        );
        assert!(outcome.edits.is_empty());
    }
}

#[test]
fn sapling_grows_oak_tree_and_pops_without_support() {
    let registry = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    let soil = BlockPos::new(8, 64, 8);
    let pos = BlockPos::new(8, 65, 8);
    world.set_block(soil, builtin::DIRT, &registry).unwrap();
    world
        .set_block(pos, builtin::OAK_SAPLING_STAGE1, &registry)
        .unwrap();
    world.set_sky_light(BlockPos::new(8, 66, 8), 15).unwrap();
    let mut engine = BehaviorEngine::new();
    // next_bounded(7)==0 passes the 1/7 roll; trunk roll 0 => height 4.
    let outcome = engine.random_tick(&mut world, &registry, pos, 0, &mut |_| 0);
    assert_eq!(world.get_block(pos), builtin::OAK_LOG);
    assert_eq!(world.get_block(BlockPos::new(8, 68, 8)), builtin::OAK_LOG);
    assert!(builtin::is_oak_leaves(
        world.get_block(BlockPos::new(8, 70, 8))
    ));
    assert!(
        outcome.edits.len() > 20,
        "tree edits: {}",
        outcome.edits.len()
    );

    // Support loss: sapling pops as item drop, cell becomes air.
    let pos2 = BlockPos::new(4, 65, 4);
    world
        .set_block(pos2, builtin::BIRCH_SAPLING, &registry)
        .unwrap();
    let outcome = engine.scheduled_update(&mut world, &registry, pos2, 0);
    assert!(world.get_block(pos2).is_air());
    assert_eq!(outcome.drops, vec![(pos2, "zc:birch_sapling")]);
}
