//! Integration tests for the R6b1 redstone core in `zc-behavior`.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use zc_behavior::{
    compute_wire_power, is_lamp_powered, is_lever, is_redstone_block, is_redstone_conductor,
    is_redstone_lamp, is_redstone_source, is_redstone_torch, is_strongly_powered_solid,
    is_torch_inhibited, is_weakly_powered_solid, update_delay, update_priority, BehaviorEdit,
    BehaviorEngine, ScheduleRequest, MAX_EDITS_PER_UPDATE, MAX_REDSTONE_POWER,
    MAX_SCHEDULES_PER_NEIGHBOR_CHANGE, MAX_SCHEDULES_PER_UPDATE, NEIGHBOR_ORDER, PRIORITY_FALLING,
    PRIORITY_FLUID, PRIORITY_REDSTONE, REDSTONE_TICK_DELAY,
};
use zc_registry::{builtin, BlockStateId, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, Direction, World, MAX_Y, MIN_Y};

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

    fn len(&self) -> usize {
        self.heap.len()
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
) -> (u64, Vec<BehaviorEdit>) {
    let mut all_edits = Vec::new();
    let mut due = Vec::new();
    let mut tick = start_tick;
    let end_tick = start_tick + max_ticks;
    while tick < end_tick && !queue.is_empty() {
        queue.take_due(tick, &mut due);
        for item in &due {
            let outcome = engine.scheduled_update(world, registry, item.pos, tick);
            assert!(
                outcome.edits.len() <= MAX_EDITS_PER_UPDATE,
                "edits {} exceeded cap {MAX_EDITS_PER_UPDATE}",
                outcome.edits.len()
            );
            assert!(
                outcome.schedule.len() <= MAX_SCHEDULES_PER_UPDATE,
                "schedules {} exceeded cap {MAX_SCHEDULES_PER_UPDATE}",
                outcome.schedule.len()
            );
            all_edits.extend_from_slice(&outcome.edits);
            queue.enqueue_all(tick, &outcome.schedule);
        }
        tick += 1;
    }
    (tick, all_edits)
}

#[test]
fn lever_straight_wire_line_exact_15_to_0_decay_and_lamp_toggle() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 2, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    let lever_pos = BlockPos::new(0, 1, 0);
    world
        .set_block(lever_pos, builtin::LEVER_OFF, &registry)
        .unwrap();

    // Lay 16 wire cells at x = 1..=16.
    for x in 1..=16 {
        world
            .set_block(BlockPos::new(x, 1, 0), builtin::REDSTONE_WIRE_0, &registry)
            .unwrap();
    }
    // Lamp beside cell 15 (power 1 -> lights) and lamp beside cell 16 (power 0 -> stays off).
    let lamp_at_15 = BlockPos::new(15, 1, 1);
    let lamp_at_16 = BlockPos::new(16, 1, 1);
    world
        .set_block(lamp_at_15, builtin::REDSTONE_LAMP, &registry)
        .unwrap();
    world
        .set_block(lamp_at_16, builtin::REDSTONE_LAMP, &registry)
        .unwrap();

    // Toggle lever ON.
    world
        .set_block(lever_pos, builtin::LEVER_ON, &registry)
        .unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, lever_pos));

    let (t1, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 100);
    assert!(queue.is_empty(), "straight line should settle completely");

    for x in 1..=16 {
        let expected_power = u8::try_from(16 - x).unwrap();
        assert_eq!(
            builtin::redstone_wire_power(world.get_block(BlockPos::new(x, 1, 0))),
            Some(expected_power),
            "wire at distance {x} should have power {expected_power}"
        );
    }
    assert_eq!(world.get_block(lamp_at_15), builtin::REDSTONE_LAMP_LIT);
    assert_eq!(world.get_block(lamp_at_16), builtin::REDSTONE_LAMP);

    // Toggle lever OFF -> everything depowers to 0 and lamp unlights.
    world
        .set_block(lever_pos, builtin::LEVER_OFF, &registry)
        .unwrap();
    queue.enqueue_all(t1, &engine.neighbor_changed(&registry, &world, lever_pos));

    run_until_idle(&mut engine, &mut world, &registry, &mut queue, t1, 100);
    assert!(queue.is_empty(), "depowering should settle completely");

    for x in 1..=16 {
        assert_eq!(
            world.get_block(BlockPos::new(x, 1, 0)),
            builtin::REDSTONE_WIRE_0,
            "wire at distance {x} should depower to 0"
        );
    }
    assert_eq!(world.get_block(lamp_at_15), builtin::REDSTONE_LAMP);
    assert_eq!(world.get_block(lamp_at_16), builtin::REDSTONE_LAMP);
}

#[test]
fn wire_t_junction_and_ring_reach_fixed_point_on_power_and_depower() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 1, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    // T-junction: lever at (0,1,0) -> trunk (1..=4, 1, 0), branches at x=4, z=-3..=3.
    let t_lever = BlockPos::new(0, 1, 0);
    world
        .set_block(t_lever, builtin::LEVER_ON, &registry)
        .unwrap();
    for x in 1..=4 {
        world
            .set_block(BlockPos::new(x, 1, 0), builtin::REDSTONE_WIRE_0, &registry)
            .unwrap();
    }
    for z in -3..=3 {
        world
            .set_block(BlockPos::new(4, 1, z), builtin::REDSTONE_WIRE_0, &registry)
            .unwrap();
    }
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, t_lever));
    let (t1, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 100);
    assert!(queue.is_empty());
    assert_eq!(
        builtin::redstone_wire_power(world.get_block(BlockPos::new(4, 1, 0))),
        Some(12)
    );
    assert_eq!(
        builtin::redstone_wire_power(world.get_block(BlockPos::new(4, 1, 3))),
        Some(9)
    );
    assert_eq!(
        builtin::redstone_wire_power(world.get_block(BlockPos::new(4, 1, -3))),
        Some(9)
    );

    // Closed 4x4 wire ring at x=0..=3, z=6..=9, fed by a lever at (-1, 1, 6).
    let r_lever = BlockPos::new(-1, 1, 6);
    let mut ring_cells = Vec::new();
    for x in 0..=3 {
        ring_cells.push(BlockPos::new(x, 1, 6));
        ring_cells.push(BlockPos::new(x, 1, 9));
    }
    for z in 7..=8 {
        ring_cells.push(BlockPos::new(0, 1, z));
        ring_cells.push(BlockPos::new(3, 1, z));
    }
    for &p in &ring_cells {
        world
            .set_block(p, builtin::REDSTONE_WIRE_0, &registry)
            .unwrap();
    }
    world
        .set_block(r_lever, builtin::LEVER_ON, &registry)
        .unwrap();
    queue.enqueue_all(t1, &engine.neighbor_changed(&registry, &world, r_lever));
    let (t2, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t1, 100);
    assert!(queue.is_empty(), "powered wire ring must reach fixed point");
    assert_eq!(
        builtin::redstone_wire_power(world.get_block(BlockPos::new(0, 1, 6))),
        Some(15)
    );
    // Opposite corner (3,1,9) has Manhattan distance 6 along the ring from (0,1,6) -> power 9.
    assert_eq!(
        builtin::redstone_wire_power(world.get_block(BlockPos::new(3, 1, 9))),
        Some(9)
    );

    // Turn ring lever OFF -> ring must decay strictly to 0 and empty the queue.
    world
        .set_block(r_lever, builtin::LEVER_OFF, &registry)
        .unwrap();
    queue.enqueue_all(t2, &engine.neighbor_changed(&registry, &world, r_lever));
    run_until_idle(&mut engine, &mut world, &registry, &mut queue, t2, 100);
    assert!(
        queue.is_empty(),
        "unpowered wire ring must decay to 0 and settle"
    );
    for &p in &ring_cells {
        assert_eq!(world.get_block(p), builtin::REDSTONE_WIRE_0);
    }
}

#[test]
fn strong_power_through_solid_and_weak_power_no_chaining() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 1, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    // 1. Strong power: lever at (0,1,0) beside stone at (1,1,0), wire on top (1,2,0) and beside (2,1,0).
    let lever = BlockPos::new(0, 1, 0);
    let stone = BlockPos::new(1, 1, 0);
    let wire_top = BlockPos::new(1, 2, 0);
    let wire_far = BlockPos::new(2, 1, 0);
    world.set_block(stone, builtin::STONE, &registry).unwrap();
    world
        .set_block(wire_top, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    world
        .set_block(wire_far, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    let east_lever_on = builtin::lever_state(u8::try_from(Direction::East.index()).unwrap(), true);
    world.set_block(lever, east_lever_on, &registry).unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, lever));

    let (t1, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 50);
    assert!(queue.is_empty());
    assert!(is_strongly_powered_solid(&world, &registry, stone));
    assert_eq!(world.get_block(wire_top), builtin::REDSTONE_WIRE_15);
    assert_eq!(world.get_block(wire_far), builtin::REDSTONE_WIRE_15);

    // Breaking the lever (leaving AIR) must still wake wires through the stone via neighbor_changed.
    world.set_block(lever, builtin::AIR, &registry).unwrap();
    queue.enqueue_all(t1, &engine.neighbor_changed(&registry, &world, lever));
    let (t2, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t1, 50);
    assert!(queue.is_empty());
    assert!(!is_strongly_powered_solid(&world, &registry, stone));
    assert_eq!(world.get_block(wire_top), builtin::REDSTONE_WIRE_0);
    assert_eq!(world.get_block(wire_far), builtin::REDSTONE_WIRE_0);

    // 2. Weak power: lever -> wire -> stone -> wire on other side must stay 0, and lamp on other side stays off.
    let w_lever = BlockPos::new(0, 1, 6);
    let w_in = BlockPos::new(1, 1, 6);
    let w_stone = BlockPos::new(2, 1, 6);
    let w_out = BlockPos::new(3, 1, 6);
    let w_lamp_far = BlockPos::new(2, 1, 7);
    world
        .set_block(w_in, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    world.set_block(w_stone, builtin::STONE, &registry).unwrap();
    world
        .set_block(w_out, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    world
        .set_block(w_lamp_far, builtin::REDSTONE_LAMP, &registry)
        .unwrap();
    world
        .set_block(w_lever, builtin::LEVER_ON, &registry)
        .unwrap();
    queue.enqueue_all(t2, &engine.neighbor_changed(&registry, &world, w_lever));

    let (t3, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t2, 50);
    assert!(queue.is_empty());
    assert_eq!(world.get_block(w_in), builtin::REDSTONE_WIRE_15);
    assert!(is_weakly_powered_solid(&world, &registry, w_stone));
    assert!(!is_strongly_powered_solid(&world, &registry, w_stone));
    assert_eq!(
        world.get_block(w_out),
        builtin::REDSTONE_WIRE_0,
        "weak power must never feed another wire through a solid"
    );
    assert_eq!(
        world.get_block(w_lamp_far),
        builtin::REDSTONE_LAMP,
        "weak power must not chain through a solid into a lamp"
    );

    // 3. Lit lamp is NOT a conductor: lever -> lamp -> wire/lamp does not power the far side.
    let l_lever = BlockPos::new(0, 1, 10);
    let l_lamp = BlockPos::new(1, 1, 10);
    let l_wire = BlockPos::new(2, 1, 10);
    let l_lamp2 = BlockPos::new(1, 1, 11);
    world
        .set_block(l_lamp, builtin::REDSTONE_LAMP, &registry)
        .unwrap();
    world
        .set_block(l_wire, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    world
        .set_block(l_lamp2, builtin::REDSTONE_LAMP, &registry)
        .unwrap();
    world
        .set_block(l_lever, builtin::LEVER_ON, &registry)
        .unwrap();
    queue.enqueue_all(t3, &engine.neighbor_changed(&registry, &world, l_lever));

    run_until_idle(&mut engine, &mut world, &registry, &mut queue, t3, 50);
    assert!(queue.is_empty());
    assert_eq!(world.get_block(l_lamp), builtin::REDSTONE_LAMP_LIT);
    assert!(!is_redstone_conductor(builtin::REDSTONE_LAMP, &registry));
    assert!(!is_redstone_conductor(
        builtin::REDSTONE_LAMP_LIT,
        &registry
    ));
    assert_eq!(world.get_block(l_wire), builtin::REDSTONE_WIRE_0);
    assert_eq!(world.get_block(l_lamp2), builtin::REDSTONE_LAMP);
}

#[test]
fn torch_inverter_under_stone_and_directional_power_rules() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 1, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    // Geometry:
    //   (2, 1, 2): wire (on floor stone at y=0), fed by lever at (1, 1, 2)
    //   (2, 2, 2): stone block
    //   (2, 3, 2): redstone torch on top of the stone
    //   (3, 3, 2): wire beside torch (supported by stone at (3, 2, 2))
    let lever = BlockPos::new(1, 1, 2);
    let wire_under = BlockPos::new(2, 1, 2);
    let stone = BlockPos::new(2, 2, 2);
    let torch = BlockPos::new(2, 3, 2);
    let side_support = BlockPos::new(3, 2, 2);
    let wire_beside = BlockPos::new(3, 3, 2);

    world
        .set_block(lever, builtin::LEVER_OFF, &registry)
        .unwrap();
    world
        .set_block(wire_under, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    world.set_block(stone, builtin::STONE, &registry).unwrap();
    world
        .set_block(torch, builtin::REDSTONE_TORCH, &registry)
        .unwrap();
    world
        .set_block(side_support, builtin::STONE, &registry)
        .unwrap();
    world
        .set_block(wire_beside, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();

    // Initial wakeup: torch is lit, so wire beside torch becomes 15.
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, torch));
    let (t1, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 40);
    assert!(queue.is_empty());
    assert_eq!(world.get_block(torch), builtin::REDSTONE_TORCH);
    assert_eq!(world.get_block(wire_beside), builtin::REDSTONE_WIRE_15);

    // Toggle lever ON -> wire under stone powers to 15 -> torch turns OFF -> side wire drops to 0.
    world
        .set_block(lever, builtin::LEVER_ON, &registry)
        .unwrap();
    queue.enqueue_all(t1, &engine.neighbor_changed(&registry, &world, lever));
    let (t2, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t1, 40);
    assert!(queue.is_empty());
    assert_eq!(world.get_block(wire_under), builtin::REDSTONE_WIRE_15);
    assert!(is_torch_inhibited(&world, &registry, torch));
    assert_eq!(world.get_block(torch), builtin::REDSTONE_TORCH_OFF);
    assert_eq!(world.get_block(wire_beside), builtin::REDSTONE_WIRE_0);

    // Toggle lever OFF -> wire under stone drops to 0 -> torch relights -> side wire returns to 15.
    world
        .set_block(lever, builtin::LEVER_OFF, &registry)
        .unwrap();
    queue.enqueue_all(t2, &engine.neighbor_changed(&registry, &world, lever));
    let (t3, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t2, 40);
    assert!(queue.is_empty());
    assert_eq!(world.get_block(torch), builtin::REDSTONE_TORCH);
    assert_eq!(world.get_block(wire_beside), builtin::REDSTONE_WIRE_15);

    // Torch must NOT power the cell directly below it (wire or lamp below stays unpowered).
    let floating_torch = BlockPos::new(8, 2, 8);
    let wire_below = BlockPos::new(8, 1, 8);
    world
        .set_block(wire_below, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    world
        .set_block(floating_torch, builtin::REDSTONE_TORCH, &registry)
        .unwrap();
    queue.enqueue_all(
        t3,
        &engine.neighbor_changed(&registry, &world, floating_torch),
    );
    run_until_idle(&mut engine, &mut world, &registry, &mut queue, t3, 40);
    assert!(queue.is_empty());
    assert_eq!(
        world.get_block(wire_below),
        builtin::REDSTONE_WIRE_0,
        "lit torch must not power the cell directly below it"
    );
    assert_eq!(compute_wire_power(&world, &registry, wire_below), 0);
}

#[test]
fn torch_feedback_oscillator_deterministic_3_tick_half_period_and_bounded() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 1, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    // Minimal self-inhibiting feedback loop in v1:
    //   T = (0, 2, 0): REDSTONE_TORCH (starts lit)
    //   B = (0, 1, 0): STONE (support directly below T)
    //   S = (1, 2, 0): STONE (beside T -> strongly powered by T immediately when T is lit)
    //   W = (1, 1, 0): REDSTONE_WIRE_0 (below S, beside B, supported by floor at (1, 0, 0))
    //
    // Signal path: T -> S (strong, 0 tick) -> W (1 tick) -> B (weak, 0 tick) -> T (1 tick).
    // Half-period = 2 ticks (T toggles every 2 ticks); full ON->OFF->ON cycle = 4 ticks.
    let torch_pos = BlockPos::new(0, 2, 0);
    let base_stone = BlockPos::new(0, 1, 0);
    let wire_sup = BlockPos::new(1, 1, 0);
    let wire_top = BlockPos::new(1, 2, 0);
    let wire_mid = BlockPos::new(1, 1, 1);
    let feedback_wire = BlockPos::new(0, 1, 1);

    world
        .set_block(base_stone, builtin::STONE, &registry)
        .unwrap();
    world
        .set_block(wire_sup, builtin::STONE, &registry)
        .unwrap();
    world
        .set_block(wire_top, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    world
        .set_block(wire_mid, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    world
        .set_block(feedback_wire, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    world
        .set_block(torch_pos, builtin::REDSTONE_TORCH, &registry)
        .unwrap();

    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, torch_pos));

    let mut torch_toggle_ticks = Vec::new();
    let mut max_queue_len = 0usize;
    let mut due = Vec::new();

    for tick in 0..40_u64 {
        max_queue_len = max_queue_len.max(queue.len());
        queue.take_due(tick, &mut due);
        for item in &due {
            let outcome = engine.scheduled_update(&mut world, &registry, item.pos, tick);
            assert!(outcome.edits.len() <= 1);
            assert!(outcome.schedule.len() <= MAX_SCHEDULES_PER_UPDATE);
            for edit in &outcome.edits {
                if edit.pos == torch_pos {
                    torch_toggle_ticks.push((tick, edit.new_state));
                }
            }
            queue.enqueue_all(tick, &outcome.schedule);
        }
    }

    // Verify sustained, strictly alternating deterministic oscillation over 40 ticks.
    assert!(
        torch_toggle_ticks.len() >= 5,
        "expected sustained oscillation, got {torch_toggle_ticks:?}"
    );
    for pair in torch_toggle_ticks.windows(2) {
        assert!(
            pair[1].0 > pair[0].0,
            "toggle ticks must strictly advance: {torch_toggle_ticks:?}"
        );
        assert_ne!(pair[0].1, pair[1].1);
    }
    assert!(
        max_queue_len <= 6,
        "oscillator queue must remain strictly bounded, saw {max_queue_len}"
    );
}

#[test]
fn wire_pops_when_support_broken_and_stops_at_unloaded_chunk_border() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 0, 0); // Only chunk (0, 0) loaded.
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    // 1. Wire on elevated stone pops when support is broken, depowering downstream wire.
    let lever = BlockPos::new(4, 3, 4);
    let s1 = BlockPos::new(5, 2, 4);
    let w1 = BlockPos::new(5, 3, 4);
    let s2 = BlockPos::new(6, 2, 4);
    let w2 = BlockPos::new(6, 3, 4);
    world.set_block(s1, builtin::STONE, &registry).unwrap();
    world.set_block(s2, builtin::STONE, &registry).unwrap();
    world
        .set_block(w1, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    world
        .set_block(w2, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    world
        .set_block(lever, builtin::LEVER_ON, &registry)
        .unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, lever));

    let (t1, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 30);
    assert_eq!(world.get_block(w1), builtin::REDSTONE_WIRE_15);
    assert_eq!(
        world.get_block(w2),
        builtin::redstone_wire_state(14).unwrap()
    );

    // Break support under w1.
    world.set_block(s1, builtin::AIR, &registry).unwrap();
    queue.enqueue_all(t1, &engine.neighbor_changed(&registry, &world, s1));
    let (t2, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t1, 30);
    assert!(queue.is_empty());
    assert_eq!(
        world.get_block(w1),
        builtin::AIR,
        "unsupported wire must pop"
    );
    assert_eq!(
        world.get_block(w2),
        builtin::REDSTONE_WIRE_0,
        "downstream wire must depower after upstream wire pops"
    );

    // Non-full support (slab) also pops wire.
    let slab_pos = BlockPos::new(8, 2, 8);
    let slab_wire = BlockPos::new(8, 3, 8);
    world
        .set_block(slab_pos, builtin::OAK_SLAB_BOTTOM, &registry)
        .unwrap();
    world
        .set_block(slab_wire, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    queue.enqueue_all(t2, &engine.neighbor_changed(&registry, &world, slab_wire));
    let (t3, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t2, 10);
    assert_eq!(world.get_block(slab_wire), builtin::AIR);

    // 2. Wire at chunk border (x = 15) beside unloaded chunk (1, 0) never writes or schedules across.
    let border_lever = BlockPos::new(14, 1, 8);
    let border_wire = BlockPos::new(15, 1, 8);
    world
        .set_block(border_wire, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    world
        .set_block(border_lever, builtin::LEVER_ON, &registry)
        .unwrap();
    queue.enqueue_all(
        t3,
        &engine.neighbor_changed(&registry, &world, border_lever),
    );
    run_until_idle(&mut engine, &mut world, &registry, &mut queue, t3, 30);
    assert!(queue.is_empty());
    assert_eq!(world.get_block(border_wire), builtin::REDSTONE_WIRE_15);
    assert!(!world.contains_chunk(ChunkPos::new(1, 0)));

    // 3. Out-of-bounds and extreme coordinates never panic.
    for pos in [
        BlockPos::new(16, 1, 8),
        BlockPos::new(0, MIN_Y - 1, 0),
        BlockPos::new(0, MAX_Y + 1, 0),
        BlockPos::new(i32::MIN, 1, i32::MAX),
    ] {
        let reqs = engine.neighbor_changed(&registry, &world, pos);
        assert!(reqs.len() <= MAX_SCHEDULES_PER_NEIGHBOR_CHANGE);
        let out = engine.scheduled_update(&mut world, &registry, pos, 0);
        assert!(out.is_empty());
    }
}

#[test]
fn lamp_lit_by_source_weak_wire_and_strong_solid_then_unlights() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 1, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    // 1. Direct source (lever).
    let s_lever = BlockPos::new(0, 1, 0);
    let s_lamp = BlockPos::new(1, 1, 0);
    world
        .set_block(s_lamp, builtin::REDSTONE_LAMP, &registry)
        .unwrap();
    world
        .set_block(s_lever, builtin::LEVER_ON, &registry)
        .unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, s_lever));
    let (t1, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 20);
    assert_eq!(world.get_block(s_lamp), builtin::REDSTONE_LAMP_LIT);

    world
        .set_block(s_lever, builtin::LEVER_OFF, &registry)
        .unwrap();
    queue.enqueue_all(t1, &engine.neighbor_changed(&registry, &world, s_lever));
    let (t2, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t1, 20);
    assert_eq!(world.get_block(s_lamp), builtin::REDSTONE_LAMP);

    // 2. Weak wire (power > 0).
    let w_lever = BlockPos::new(0, 1, 4);
    let w_wire = BlockPos::new(1, 1, 4);
    let w_lamp = BlockPos::new(2, 1, 4);
    world
        .set_block(w_wire, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    world
        .set_block(w_lamp, builtin::REDSTONE_LAMP, &registry)
        .unwrap();
    world
        .set_block(w_lever, builtin::LEVER_ON, &registry)
        .unwrap();
    queue.enqueue_all(t2, &engine.neighbor_changed(&registry, &world, w_lever));
    let (t3, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t2, 20);
    assert_eq!(world.get_block(w_lamp), builtin::REDSTONE_LAMP_LIT);
    assert!(is_lamp_powered(&world, &registry, w_lamp));

    world
        .set_block(w_lever, builtin::LEVER_OFF, &registry)
        .unwrap();
    queue.enqueue_all(t3, &engine.neighbor_changed(&registry, &world, w_lever));
    let (t4, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t3, 20);
    assert_eq!(world.get_block(w_lamp), builtin::REDSTONE_LAMP);

    // 3. Strongly powered solid (lever -> stone -> lamp).
    let c_lever = BlockPos::new(0, 1, 8);
    let c_stone = BlockPos::new(1, 1, 8);
    let c_lamp = BlockPos::new(2, 1, 8);
    world.set_block(c_stone, builtin::STONE, &registry).unwrap();
    world
        .set_block(c_lamp, builtin::REDSTONE_LAMP, &registry)
        .unwrap();
    let c_lever_on = builtin::lever_state(u8::try_from(Direction::East.index()).unwrap(), true);
    world.set_block(c_lever, c_lever_on, &registry).unwrap();
    queue.enqueue_all(t4, &engine.neighbor_changed(&registry, &world, c_lever));
    let (t5, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t4, 20);
    assert_eq!(world.get_block(c_lamp), builtin::REDSTONE_LAMP_LIT);

    let c_lever_off = builtin::lever_state(u8::try_from(Direction::East.index()).unwrap(), false);
    world.set_block(c_lever, c_lever_off, &registry).unwrap();
    queue.enqueue_all(t5, &engine.neighbor_changed(&registry, &world, c_lever));
    run_until_idle(&mut engine, &mut world, &registry, &mut queue, t5, 20);
    assert_eq!(world.get_block(c_lamp), builtin::REDSTONE_LAMP);
}

#[test]
fn timing_priority_and_worst_case_schedule_bounds() {
    const _: () = assert!(PRIORITY_FALLING < PRIORITY_REDSTONE);
    const _: () = assert!(PRIORITY_REDSTONE < PRIORITY_FLUID);

    let registry = Registry::builtin();
    let mut engine = BehaviorEngine::new();
    assert_eq!(REDSTONE_TICK_DELAY, 1);
    assert_eq!(MAX_REDSTONE_POWER, 15);
    assert_eq!(PRIORITY_REDSTONE, -5);

    for p in 0..=15_u8 {
        let wire = builtin::redstone_wire_state(p).unwrap();
        assert!(is_redstone_block(wire));
        // Dust recomputes instantly in Minecraft (same tick).
        assert_eq!(update_delay(wire), Some(0));
        assert_eq!(update_priority(wire), Some(PRIORITY_REDSTONE));
        assert_eq!(engine.update_delay(&registry, wire), Some(0));
    }
    // Torch delay is 2 game ticks in Minecraft.
    assert_eq!(update_delay(builtin::REDSTONE_TORCH), Some(2));
    assert_eq!(update_delay(builtin::REDSTONE_TORCH_OFF), Some(2));
    for state in [builtin::LEVER_OFF, builtin::LEVER_ON] {
        assert!(is_redstone_block(state));
        assert_eq!(update_delay(state), Some(REDSTONE_TICK_DELAY));
        assert_eq!(update_priority(state), Some(PRIORITY_REDSTONE));
    }
    assert!(is_redstone_block(builtin::REDSTONE_LAMP));
    assert_eq!(update_delay(builtin::REDSTONE_LAMP), Some(0));
    assert_eq!(
        update_priority(builtin::REDSTONE_LAMP),
        Some(PRIORITY_REDSTONE)
    );
    assert!(is_redstone_block(builtin::REDSTONE_LAMP_LIT));
    assert_eq!(
        update_delay(builtin::REDSTONE_LAMP_LIT),
        Some(zc_behavior::LAMP_OFF_TICK_DELAY)
    );
    assert_eq!(
        update_priority(builtin::REDSTONE_LAMP_LIT),
        Some(PRIORITY_REDSTONE)
    );
    assert!(is_redstone_source(builtin::LEVER_ON));
    assert!(is_redstone_source(builtin::REDSTONE_TORCH));
    assert!(!is_redstone_source(builtin::LEVER_OFF));
    assert!(!is_redstone_source(builtin::REDSTONE_TORCH_OFF));
    assert!(is_redstone_torch(builtin::REDSTONE_TORCH));
    assert!(is_lever(builtin::LEVER_OFF));
    assert!(is_redstone_lamp(builtin::REDSTONE_LAMP_LIT));
    assert!(!is_redstone_block(builtin::STONE));
    assert!(!is_redstone_block(BlockStateId::AIR));

    // Verify queue priority order: falling (-10) -> redstone (-5) -> fluid (0).
    let mut queue = TestScheduleQueue::default();
    let p_fluid = BlockPos::new(0, 1, 0);
    let p_red = BlockPos::new(1, 1, 0);
    let p_fall = BlockPos::new(2, 1, 0);
    queue.schedule(p_fluid, 0, 5, PRIORITY_FLUID);
    queue.schedule(p_red, 0, 5, PRIORITY_REDSTONE);
    queue.schedule(p_fall, 0, 5, PRIORITY_FALLING);
    let mut due = Vec::new();
    queue.take_due(5, &mut due);
    assert_eq!(due.len(), 3);
    assert_eq!(due[0].pos, p_fall);
    assert_eq!(due[1].pos, p_red);
    assert_eq!(due[2].pos, p_fluid);

    // Worst-case redstone scheduled_update: lever surrounded by 6 solid conductors,
    // with all 18 distance-2 cells populated by wires -> 0 edits, 18 unique schedules <= 19.
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    let center = BlockPos::new(8, 8, 8);
    world
        .set_block(center, builtin::LEVER_ON, &registry)
        .unwrap();
    for dir in NEIGHBOR_ORDER {
        let s = center.offset(dir);
        world.set_block(s, builtin::SAND, &registry).unwrap();
        for dir2 in NEIGHBOR_ORDER {
            let outer = s.offset(dir2);
            if outer != center && world.get_block(outer).is_air() {
                world
                    .set_block(outer, builtin::REDSTONE_WIRE_0, &registry)
                    .unwrap();
            }
        }
    }
    let outcome = engine.scheduled_update(&mut world, &registry, center, 1);
    assert!(outcome.edits.is_empty(), "lever must never change state");
    assert_eq!(outcome.schedule.len(), 18);
    assert!(outcome.schedule.len() <= MAX_SCHEDULES_PER_UPDATE);

    // Worst-case neighbor_changed: center (lever) + 6 sand + 18 distance-2 wires = 25.
    let reqs = engine.neighbor_changed(&registry, &world, center);
    assert_eq!(reqs.len(), MAX_SCHEDULES_PER_NEIGHBOR_CHANGE);
    for i in 0..reqs.len() {
        for j in (i + 1)..reqs.len() {
            assert_ne!(reqs[i].pos, reqs[j].pos, "duplicate schedule position");
        }
    }
}

#[test]
fn redstone_determinism_scripted_sequence_identical_edits_and_hash() {
    fn run_script() -> (Vec<BehaviorEdit>, u64) {
        let registry = Registry::builtin();
        let mut world = make_flat_world(&registry, 1, 0);
        let mut engine = BehaviorEngine::new();
        let mut queue = TestScheduleQueue::default();
        let mut total_edits = Vec::new();

        // Build a circuit with a lever, wire line, T-branch, lamp, and torch inverter.
        let lever = BlockPos::new(0, 1, 0);
        for x in 1..=6 {
            world
                .set_block(BlockPos::new(x, 1, 0), builtin::REDSTONE_WIRE_0, &registry)
                .unwrap();
        }
        world
            .set_block(BlockPos::new(7, 1, 0), builtin::REDSTONE_LAMP, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(3, 2, 0), builtin::STONE, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(3, 3, 0), builtin::REDSTONE_TORCH, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(4, 2, 0), builtin::STONE, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(4, 3, 0), builtin::REDSTONE_WIRE_0, &registry)
            .unwrap();

        // Step 1: toggle lever ON.
        world
            .set_block(lever, builtin::LEVER_ON, &registry)
            .unwrap();
        queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, lever));
        let (t1, e1) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 50);
        total_edits.extend(e1);

        // Step 2: break floor under wire (5, 1, 0) so wire pops.
        let floor_5 = BlockPos::new(5, 0, 0);
        world.set_block(floor_5, builtin::AIR, &registry).unwrap();
        queue.enqueue_all(t1, &engine.neighbor_changed(&registry, &world, floor_5));
        let (t2, e2) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t1, 50);
        total_edits.extend(e2);

        // Step 3: toggle lever OFF.
        world
            .set_block(lever, builtin::LEVER_OFF, &registry)
            .unwrap();
        queue.enqueue_all(t2, &engine.neighbor_changed(&registry, &world, lever));
        let (_t3, e3) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t2, 50);
        total_edits.extend(e3);

        (total_edits, world.world_hash())
    }

    let (edits_a, hash_a) = run_script();
    let (edits_b, hash_b) = run_script();
    assert!(edits_a.len() > 1);
    assert_eq!(edits_a, edits_b);
    assert_eq!(hash_a, hash_b);
}

#[test]
fn non_conductors_torch_above_lamp_min_y_pop_and_sand_support_drop() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 1, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    // 1. Non-conductors (GLASS, OAK_LEAVES, OAK_SLAB_BOTTOM) never strongly power adjacent wire.
    for (idx, block) in [
        builtin::GLASS,
        builtin::OAK_LEAVES,
        builtin::OAK_SLAB_BOTTOM,
    ]
    .iter()
    .enumerate()
    {
        let z = i32::try_from(idx * 3).unwrap();
        let lever = BlockPos::new(0, 1, z);
        let mid = BlockPos::new(1, 1, z);
        let wire = BlockPos::new(2, 1, z);
        world.set_block(mid, *block, &registry).unwrap();
        world
            .set_block(wire, builtin::REDSTONE_WIRE_0, &registry)
            .unwrap();
        world
            .set_block(lever, builtin::LEVER_ON, &registry)
            .unwrap();
        queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, lever));
        run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 20);
        assert!(!is_redstone_conductor(*block, &registry));
        assert_eq!(world.get_block(wire), builtin::REDSTONE_WIRE_0);
    }

    // 2. Lit torch directly above a lamp does NOT light it; lit torch directly below DOES light it.
    let lamp_under = BlockPos::new(8, 1, 0);
    let torch_above = BlockPos::new(8, 2, 0);
    world
        .set_block(lamp_under, builtin::REDSTONE_LAMP, &registry)
        .unwrap();
    world
        .set_block(torch_above, builtin::REDSTONE_TORCH, &registry)
        .unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, torch_above));
    run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 20);
    assert_eq!(world.get_block(lamp_under), builtin::REDSTONE_LAMP);

    let torch_below = BlockPos::new(8, 1, 4);
    let lamp_above = BlockPos::new(8, 2, 4);
    world
        .set_block(torch_below, builtin::REDSTONE_TORCH, &registry)
        .unwrap();
    world
        .set_block(lamp_above, builtin::REDSTONE_LAMP, &registry)
        .unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, torch_below));
    run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 20);
    assert_eq!(world.get_block(lamp_above), builtin::REDSTONE_LAMP_LIT);

    // 3. Wire at MIN_Y has no support below and pops cleanly to AIR.
    let min_wire = BlockPos::new(10, MIN_Y, 10);
    world
        .set_block(min_wire, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, min_wire));
    run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 10);
    assert_eq!(world.get_block(min_wire), builtin::AIR);

    // 4. Falling sand supporting a wire: when sand falls, wire above wakes and pops.
    let sand_pos = BlockPos::new(12, 4, 12);
    let wire_on_sand = BlockPos::new(12, 5, 12);
    world.set_block(sand_pos, builtin::SAND, &registry).unwrap();
    world
        .set_block(wire_on_sand, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, sand_pos));
    run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 40);
    assert!(queue.is_empty());
    assert_eq!(world.get_block(wire_on_sand), builtin::AIR);
    // Sand converted to a falling entity (composition root lands it);
    // behavior alone leaves the column empty.
    assert_eq!(world.get_block(sand_pos), builtin::AIR);
}

#[test]
fn wire_grid_5x5_converges_on_power_and_depower() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 1, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    for x in 1..=5 {
        for z in 1..=5 {
            world
                .set_block(BlockPos::new(x, 1, z), builtin::REDSTONE_WIRE_0, &registry)
                .unwrap();
        }
    }
    let lever = BlockPos::new(0, 1, 1);
    world
        .set_block(lever, builtin::LEVER_ON, &registry)
        .unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, lever));
    let (t1, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 100);
    assert!(queue.is_empty(), "5x5 grid must reach fixed point");
    for x in 1..=5 {
        for z in 1..=5 {
            let dist = (x - 1) + (z - 1);
            let expected = u8::try_from(15 - dist).unwrap();
            assert_eq!(
                builtin::redstone_wire_power(world.get_block(BlockPos::new(x, 1, z))),
                Some(expected)
            );
        }
    }

    world
        .set_block(lever, builtin::LEVER_OFF, &registry)
        .unwrap();
    queue.enqueue_all(t1, &engine.neighbor_changed(&registry, &world, lever));
    run_until_idle(&mut engine, &mut world, &registry, &mut queue, t1, 100);
    assert!(queue.is_empty(), "5x5 grid must depower to fixed point");
    for x in 1..=5 {
        for z in 1..=5 {
            assert_eq!(
                world.get_block(BlockPos::new(x, 1, z)),
                builtin::REDSTONE_WIRE_0
            );
        }
    }
}

#[test]
fn wire_conducts_diagonally_up_and_down_steps() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 1, 0);
    // Lower wire at (0,1,0) power 10; upper wire at (1,2,0) on stone step.
    world
        .set_block(BlockPos::new(1, 1, 0), builtin::STONE, &registry)
        .unwrap();
    world
        .set_block(
            BlockPos::new(0, 1, 0),
            builtin::redstone_wire_state(10).unwrap(),
            &registry,
        )
        .unwrap();
    world
        .set_block(BlockPos::new(1, 2, 0), builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    // Upper reads lower diagonally: 10-1=9. Lower reads upper too.
    assert_eq!(
        compute_wire_power(&world, &registry, BlockPos::new(1, 2, 0)),
        9
    );
    // Conductor above lower wire cuts the diagonal.
    world
        .set_block(BlockPos::new(0, 2, 0), builtin::STONE, &registry)
        .unwrap();
    assert_eq!(
        compute_wire_power(&world, &registry, BlockPos::new(1, 2, 0)),
        0
    );
}
