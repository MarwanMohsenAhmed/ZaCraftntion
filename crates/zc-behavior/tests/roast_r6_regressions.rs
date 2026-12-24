//! Reproduction and regression tests for the R6 hostile roast of `zc-behavior`
//! (redstone + TNT + pistons + falling/redstone interaction).

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use zc_behavior::{
    BehaviorEngine, ScheduleRequest, MAX_EDITS_PER_UPDATE, MAX_PISTON_EDITS, MAX_PISTON_SCHEDULES,
    MAX_SCHEDULES_PER_UPDATE, MAX_TNT_EXPLOSION_EDITS, MAX_TNT_EXPLOSION_SCHEDULES,
};
use zc_registry::{builtin, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, Direction, World};

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct TestScheduledUpdate {
    due_tick: u64,
    priority: i8,
    sequence: u64,
    pos: BlockPos,
}

impl Ord for TestScheduledUpdate {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.due_tick, self.priority, self.sequence, self.pos).cmp(&(
            other.due_tick,
            other.priority,
            other.sequence,
            other.pos,
        ))
    }
}

impl PartialOrd for TestScheduledUpdate {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Default)]
struct TestScheduleQueue {
    heap: BinaryHeap<Reverse<TestScheduledUpdate>>,
    next_seq: u64,
}

impl TestScheduleQueue {
    fn schedule(&mut self, pos: BlockPos, current_tick: u64, delay: u64, priority: i8) {
        let entry = TestScheduledUpdate {
            due_tick: current_tick.saturating_add(delay),
            priority,
            sequence: self.next_seq,
            pos,
        };
        self.next_seq += 1;
        self.heap.push(Reverse(entry));
    }

    fn enqueue_all(&mut self, current_tick: u64, reqs: &[ScheduleRequest]) {
        for req in reqs {
            self.schedule(req.pos, current_tick, req.delay_ticks, req.priority);
        }
    }

    fn take_due(&mut self, current_tick: u64, out: &mut Vec<TestScheduledUpdate>) {
        out.clear();
        while let Some(Reverse(top)) = self.heap.peek() {
            if top.due_tick > current_tick {
                break;
            }
            if let Some(Reverse(item)) = self.heap.pop() {
                out.push(item);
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
            for lx in 0..16 {
                for lz in 0..16 {
                    let x = cx * 16 + lx;
                    let z = cz * 16 + lz;
                    world
                        .set_block(BlockPos::new(x, floor_y, z), builtin::STONE, registry)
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
) -> u64 {
    let mut due = Vec::new();
    let mut tick = start_tick;
    let end_tick = start_tick + max_ticks;
    while tick < end_tick && !queue.is_empty() {
        queue.take_due(tick, &mut due);
        for item in &due {
            let outcome = engine.scheduled_update(world, registry, item.pos, tick);
            assert!(outcome.edits.len() <= MAX_TNT_EXPLOSION_EDITS);
            assert!(outcome.schedule.len() <= MAX_TNT_EXPLOSION_SCHEDULES);
            for i in 0..outcome.schedule.len() {
                for j in (i + 1)..outcome.schedule.len() {
                    assert_ne!(
                        outcome.schedule[i].pos, outcome.schedule[j].pos,
                        "duplicate schedule position in outcome"
                    );
                }
            }
            queue.enqueue_all(tick, &outcome.schedule);
        }
        tick += 1;
    }
    tick
}

/// F-01: Piston popping a `LEVER_ON` or lit `REDSTONE_TORCH` must wake distance-2
/// reactive blocks powered through an adjacent solid conductor.
#[test]
fn f01_piston_popping_lever_or_torch_wakes_conductor_bridged_devices() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 1, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    let east = u8::try_from(Direction::East.index()).unwrap();
    let piston_ret = builtin::piston_state(false, false, east).unwrap();

    // Case A: Piston at (0,1,0) pushes STONE at (1,1,0) onto LEVER_ON at (2,1,0).
    // LEVER_ON strongly powers STONE at (2,1,1), which lights REDSTONE_LAMP_LIT at (2,1,2).
    let piston_pos = BlockPos::new(0, 1, 0);
    let pusher_lever = BlockPos::new(0, 1, -1);
    let pushed_stone = BlockPos::new(1, 1, 0);
    let popped_lever = BlockPos::new(2, 1, 0);
    let conductor = BlockPos::new(2, 1, 1);
    let lamp = BlockPos::new(2, 1, 2);

    world.set_block(piston_pos, piston_ret, &registry).unwrap();
    world
        .set_block(pushed_stone, builtin::STONE, &registry)
        .unwrap();
    world
        .set_block(popped_lever, builtin::LEVER_ON, &registry)
        .unwrap();
    world
        .set_block(conductor, builtin::STONE, &registry)
        .unwrap();
    world
        .set_block(lamp, builtin::REDSTONE_LAMP_LIT, &registry)
        .unwrap();

    // Power the piston to push stone and pop the lever.
    world
        .set_block(pusher_lever, builtin::LEVER_ON, &registry)
        .unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&world, pusher_lever));
    let t1 = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 30);
    assert!(queue.is_empty());
    assert_eq!(world.get_block(popped_lever), builtin::STONE);
    assert_eq!(
        world.get_block(lamp),
        builtin::REDSTONE_LAMP,
        "lamp behind conductor must unlight after piston pops LEVER_ON"
    );

    // Case B: Piston head directly pops lit REDSTONE_TORCH at (1,1,6),
    // which was strongly powering STONE at (1,1,7) and wire at (1,1,8).
    let p2 = BlockPos::new(0, 1, 6);
    let p2_lever = BlockPos::new(0, 1, 5);
    let popped_torch = BlockPos::new(1, 1, 6);
    let cond2 = BlockPos::new(1, 1, 7);
    let wire2 = BlockPos::new(1, 1, 8);

    world.set_block(p2, piston_ret, &registry).unwrap();
    world
        .set_block(popped_torch, builtin::REDSTONE_TORCH, &registry)
        .unwrap();
    world.set_block(cond2, builtin::STONE, &registry).unwrap();
    world
        .set_block(wire2, builtin::REDSTONE_WIRE_15, &registry)
        .unwrap();

    world
        .set_block(p2_lever, builtin::LEVER_ON, &registry)
        .unwrap();
    queue.enqueue_all(t1, &engine.neighbor_changed(&world, p2_lever));
    run_until_idle(&mut engine, &mut world, &registry, &mut queue, t1, 30);
    assert!(queue.is_empty());
    assert_eq!(
        world.get_block(wire2),
        builtin::REDSTONE_WIRE_0,
        "wire behind conductor must depower after piston head pops lit REDSTONE_TORCH"
    );
}

/// F-02: Extended piston whose head sits in an unloaded chunk must abort retract
/// with zero edits rather than orphaning its head across the chunk border.
#[test]
fn f02_piston_retract_aborts_when_head_chunk_is_unloaded() {
    let registry = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    world.insert_chunk(ChunkPos::new(1, 0), ChunkColumn::new());

    let east = u8::try_from(Direction::East.index()).unwrap();
    let piston_ext = builtin::piston_state(false, true, east).unwrap();
    let head_east = builtin::piston_head_state(east).unwrap();

    let base_pos = BlockPos::new(15, 1, 0); // chunk (0, 0)
    let head_pos = BlockPos::new(16, 1, 0); // chunk (1, 0)
    world.set_block(base_pos, piston_ext, &registry).unwrap();
    world.set_block(head_pos, head_east, &registry).unwrap();

    // Unload chunk (1, 0) containing the piston head.
    let saved_chunk = world.remove_chunk(ChunkPos::new(1, 0)).unwrap();

    // Attempt to retract while head chunk is unloaded: must abort with zero edits.
    let mut engine = BehaviorEngine::new();
    let outcome = engine.scheduled_update(&mut world, &registry, base_pos, 2);
    assert!(
        outcome.is_empty(),
        "retract must abort with zero edits when head chunk is unloaded"
    );
    assert_eq!(
        world.get_block(base_pos),
        piston_ext,
        "piston base must remain extended until head chunk is loaded"
    );

    // Reload chunk (1, 0): now retract succeeds atomically and cleans up both base and head.
    world.insert_chunk(ChunkPos::new(1, 0), saved_chunk);
    let outcome2 = engine.scheduled_update(&mut world, &registry, base_pos, 4);
    assert_eq!(outcome2.edits.len(), 2);
    assert_eq!(
        world.get_block(base_pos),
        builtin::piston_state(false, false, east).unwrap()
    );
    assert_eq!(world.get_block(head_pos), builtin::AIR);
}

/// F-03: Retracting piston must only remove a piston head matching its own facing,
/// never another perpendicular or opposing piston's head occupying `pos + facing`.
#[test]
fn f03_piston_retract_does_not_destroy_foreign_piston_head() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 1, 0);
    let mut engine = BehaviorEngine::new();

    let east = u8::try_from(Direction::East.index()).unwrap();
    let north = u8::try_from(Direction::North.index()).unwrap();
    let sticky_ext_east = builtin::piston_state(true, true, east).unwrap();
    let sticky_ret_east = builtin::piston_state(true, false, east).unwrap();
    let normal_ext_north = builtin::piston_state(false, true, north).unwrap();
    let head_north = builtin::piston_head_state(north).unwrap();

    // Piston A (sticky, extended, facing East) at (0,1,0) lost its own head;
    // Piston B (extended, facing North) at (1,1,1) has its head at (1,1,0).
    let piston_a = BlockPos::new(0, 1, 0);
    let shared_cell = BlockPos::new(1, 1, 0);
    let piston_b = BlockPos::new(1, 1, 1);
    let behind_shared = BlockPos::new(2, 1, 0);

    world
        .set_block(piston_a, sticky_ext_east, &registry)
        .unwrap();
    world
        .set_block(piston_b, normal_ext_north, &registry)
        .unwrap();
    world.set_block(shared_cell, head_north, &registry).unwrap();
    world
        .set_block(behind_shared, builtin::STONE, &registry)
        .unwrap();

    // Piston A is unpowered -> retracts. It must retract its own base without touching
    // Piston B's head or pulling `behind_shared` into Piston B's head cell.
    let outcome = engine.scheduled_update(&mut world, &registry, piston_a, 2);
    assert_eq!(world.get_block(piston_a), sticky_ret_east);
    assert_eq!(
        world.get_block(shared_cell),
        head_north,
        "foreign piston head facing North must not be destroyed by East-facing retract"
    );
    assert_eq!(
        world.get_block(behind_shared),
        builtin::STONE,
        "sticky retract without its own matching head must not pull through foreign head"
    );
    assert_eq!(outcome.edits.len(), 1);
}

/// F-04: Falling sand/gravel must wake redstone/TNT/piston devices at its destination
/// cell (both when completing a solid conductor bridge and when crushing a source/wire).
#[test]
fn f04_falling_sand_wakes_destination_redstone_bridge_and_crushed_source() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 1, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    // Case A: Sand at (2, 2, 0) falls into (2, 1, 0), bridging LEVER_ON at (1, 1, 0)
    // and REDSTONE_LAMP at (3, 1, 0). The lamp must wake and light up.
    let lever_a = BlockPos::new(1, 1, 0);
    let sand_a = BlockPos::new(2, 2, 0);
    let land_a = BlockPos::new(2, 1, 0);
    let lamp_a = BlockPos::new(3, 1, 0);

    world
        .set_block(lever_a, builtin::LEVER_ON, &registry)
        .unwrap();
    world
        .set_block(lamp_a, builtin::REDSTONE_LAMP, &registry)
        .unwrap();
    world.set_block(sand_a, builtin::SAND, &registry).unwrap();

    queue.enqueue_all(0, &engine.neighbor_changed(&world, sand_a));
    let t1 = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 30);
    assert!(queue.is_empty());
    assert_eq!(world.get_block(land_a), builtin::SAND);
    assert_eq!(
        world.get_block(lamp_a),
        builtin::REDSTONE_LAMP_LIT,
        "lamp must light up when falling sand completes a strong conductor bridge"
    );

    // Case B: Sand at (8, 2, 0) falls onto LEVER_ON at (8, 1, 0), crushing it.
    // LEVER_ON was powering a direct lamp at (7, 1, 0) AND a lamp at (10, 1, 0)
    // through STONE conductor at (9, 1, 0). Both lamps must unlight.
    let sand_b = BlockPos::new(8, 2, 0);
    let crushed_lever = BlockPos::new(8, 1, 0);
    let direct_lamp = BlockPos::new(7, 1, 0);
    let cond_b = BlockPos::new(9, 1, 0);
    let bridged_lamp = BlockPos::new(10, 1, 0);

    world
        .set_block(crushed_lever, builtin::LEVER_ON, &registry)
        .unwrap();
    world
        .set_block(direct_lamp, builtin::REDSTONE_LAMP_LIT, &registry)
        .unwrap();
    world.set_block(cond_b, builtin::STONE, &registry).unwrap();
    world
        .set_block(bridged_lamp, builtin::REDSTONE_LAMP_LIT, &registry)
        .unwrap();
    world.set_block(sand_b, builtin::SAND, &registry).unwrap();

    queue.enqueue_all(t1, &engine.neighbor_changed(&world, sand_b));
    let t2 = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t1, 30);
    assert!(queue.is_empty());
    assert_eq!(world.get_block(crushed_lever), builtin::SAND);
    assert_eq!(
        world.get_block(direct_lamp),
        builtin::REDSTONE_LAMP,
        "direct lamp must unlight when sand crushes LEVER_ON"
    );
    assert_eq!(
        world.get_block(bridged_lamp),
        builtin::REDSTONE_LAMP,
        "conductor-bridged lamp must unlight when sand crushes LEVER_ON"
    );

    // Case C: Sand at (2, 2, 6) falls onto REDSTONE_WIRE_15 at (2, 1, 6), crushing it.
    // Wire was weakly powering STONE at (3, 1, 6), inhibiting REDSTONE_TORCH_OFF at (3, 2, 6).
    // Torch must wake and relight.
    let sand_c = BlockPos::new(2, 2, 6);
    let crushed_wire = BlockPos::new(2, 1, 6);
    let cond_c = BlockPos::new(3, 1, 6);
    let torch_c = BlockPos::new(3, 2, 6);

    world
        .set_block(crushed_wire, builtin::REDSTONE_WIRE_15, &registry)
        .unwrap();
    world.set_block(cond_c, builtin::STONE, &registry).unwrap();
    world
        .set_block(torch_c, builtin::REDSTONE_TORCH_OFF, &registry)
        .unwrap();
    world.set_block(sand_c, builtin::SAND, &registry).unwrap();

    queue.enqueue_all(t2, &engine.neighbor_changed(&world, sand_c));
    run_until_idle(&mut engine, &mut world, &registry, &mut queue, t2, 30);
    assert!(queue.is_empty());
    assert_eq!(world.get_block(crushed_wire), builtin::SAND);
    assert_eq!(
        world.get_block(torch_c),
        builtin::REDSTONE_TORCH,
        "torch on weakly powered solid must relight when sand crushes the feeding wire"
    );
}

/// Cap honesty regression: worst-case falling step crushing `LEVER_ON` surrounded by
/// conductors + reactive cells stays within `MAX_EDITS_PER_UPDATE` (5) and
/// `MAX_SCHEDULES_PER_UPDATE` (19); worst-case 12-push piston popping `LEVER_ON`
/// stays within `MAX_PISTON_EDITS` (26) and `MAX_PISTON_SCHEDULES` (96).
#[test]
fn worst_case_caps_hold_for_falling_and_piston_source_pop() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 2, 0);
    let mut engine = BehaviorEngine::new();

    // 1. Worst-case falling step: SAND at (8, 8, 8) crushing LEVER_ON at (8, 7, 8),
    // with 5 STONE conductors around (8, 7, 8) and REDSTONE_LAMP at every distance-2 cell,
    // plus WATER above (8, 8, 8).
    let pos = BlockPos::new(8, 8, 8);
    let below = BlockPos::new(8, 7, 8);
    world.set_block(pos, builtin::SAND, &registry).unwrap();
    world
        .set_block(below, builtin::LEVER_ON, &registry)
        .unwrap();
    world
        .set_block(BlockPos::new(8, 9, 8), builtin::WATER, &registry)
        .unwrap();
    for dir in zc_behavior::NEIGHBOR_ORDER {
        if dir == Direction::Up {
            continue;
        }
        let s = below.offset(dir);
        world.set_block(s, builtin::STONE, &registry).unwrap();
        for dir2 in zc_behavior::NEIGHBOR_ORDER {
            let outer = s.offset(dir2);
            if outer != below && outer != pos && world.get_block(outer).is_air() {
                world
                    .set_block(outer, builtin::REDSTONE_LAMP, &registry)
                    .unwrap();
            }
        }
    }
    let fall_out = engine.scheduled_update(&mut world, &registry, pos, 2);
    assert_eq!(fall_out.edits.len(), 2);
    assert!(fall_out.edits.len() <= MAX_EDITS_PER_UPDATE);
    assert!(
        fall_out.schedule.len() <= MAX_SCHEDULES_PER_UPDATE,
        "falling schedules {} exceeded cap {MAX_SCHEDULES_PER_UPDATE}",
        fall_out.schedule.len()
    );

    // 2. Worst-case 12-block piston push popping LEVER_ON at cell 13, surrounded by
    // STONE conductors with lamps at distance-2 and reactive cells along all 4 sides.
    let mut pworld = make_flat_world(&registry, 2, 0);
    let east = u8::try_from(Direction::East.index()).unwrap();
    let p_pos = BlockPos::new(0, 5, 0);
    pworld
        .set_block(
            p_pos,
            builtin::piston_state(false, false, east).unwrap(),
            &registry,
        )
        .unwrap();
    pworld
        .set_block(BlockPos::new(0, 5, -1), builtin::LEVER_ON, &registry)
        .unwrap();
    for dx in 1..=12 {
        let blk = if dx % 2 == 0 {
            builtin::GRAVEL
        } else {
            builtin::SAND
        };
        pworld
            .set_block(BlockPos::new(dx, 5, 0), blk, &registry)
            .unwrap();
        for side in [
            BlockPos::new(dx, 6, 0),
            BlockPos::new(dx, 4, 0),
            BlockPos::new(dx, 5, 1),
            BlockPos::new(dx, 5, -1),
        ] {
            pworld
                .set_block(side, builtin::REDSTONE_LAMP, &registry)
                .unwrap();
        }
    }
    let term = BlockPos::new(13, 5, 0);
    pworld
        .set_block(term, builtin::LEVER_ON, &registry)
        .unwrap();
    for dir in zc_behavior::NEIGHBOR_ORDER {
        if dir == Direction::West {
            continue;
        }
        let s = term.offset(dir);
        pworld.set_block(s, builtin::STONE, &registry).unwrap();
        for dir2 in zc_behavior::NEIGHBOR_ORDER {
            let outer = s.offset(dir2);
            if outer != term && pworld.get_block(outer).is_air() {
                pworld
                    .set_block(outer, builtin::REDSTONE_LAMP, &registry)
                    .unwrap();
            }
        }
    }
    let pout = engine.scheduled_update(&mut pworld, &registry, p_pos, 2);
    assert_eq!(pout.edits.len(), 14);
    assert!(pout.edits.len() <= MAX_PISTON_EDITS);
    assert!(
        pout.schedule.len() <= MAX_PISTON_SCHEDULES,
        "piston schedules {} exceeded cap {MAX_PISTON_SCHEDULES}",
        pout.schedule.len()
    );
}
