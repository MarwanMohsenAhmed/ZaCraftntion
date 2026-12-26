//! Integration tests for R7b command-block triggers in `zc-behavior`.

use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap};
use std::mem::size_of;

use zc_behavior::{
    compute_wire_power, is_command_block, is_command_block_powered, is_redstone_conductor,
    update_delay, update_priority, BehaviorEdit, BehaviorEngine, BehaviorOutcome, ScheduleRequest,
    COMMAND_BLOCK_KIND_CHAIN, COMMAND_BLOCK_KIND_IMPULSE, COMMAND_BLOCK_KIND_REPEAT,
    COMMAND_BLOCK_TICK_DELAY, MAX_EDITS_PER_UPDATE, MAX_SCHEDULES_PER_NEIGHBOR_CHANGE,
    MAX_SCHEDULES_PER_UPDATE, MAX_TRIGGERS_PER_UPDATE, PRIORITY_COMMAND_BLOCK, PRIORITY_FALLING,
    PRIORITY_FLUID, PRIORITY_PISTON, PRIORITY_REDSTONE, PRIORITY_TNT_EXPLOSION, PRIORITY_TNT_PRIME,
    TNT_FUSE_TICKS,
};
use zc_registry::{builtin, Registry};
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

/// Manual scheduled-update queue mirroring `zc-sim`'s ordering contract
/// `(due_tick, priority, sequence, pos)` with `(due_tick, pos)` deduplication
/// (the composition-root contract required so self-rescheduling repeat blocks
/// run at most once per tick even when a neighbor also schedules them).
#[derive(Default)]
struct DedupScheduleQueue {
    heap: BinaryHeap<Reverse<TestScheduledUpdate>>,
    seen: BTreeSet<(u64, BlockPos)>,
    next_seq: u64,
}

impl DedupScheduleQueue {
    fn schedule(&mut self, pos: BlockPos, current_tick: u64, delay: u64, priority: i8) {
        let due_tick = current_tick.saturating_add(delay);
        if !self.seen.insert((due_tick, pos)) {
            return;
        }
        let entry = TestScheduledUpdate {
            due_tick,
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
                self.seen.remove(&(item.due_tick, item.pos));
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

fn east_facing() -> u8 {
    u8::try_from(Direction::East.index()).unwrap()
}

fn west_facing() -> u8 {
    u8::try_from(Direction::West.index()).unwrap()
}

fn run_one_tick(
    engine: &mut BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    queue: &mut DedupScheduleQueue,
    tick: u64,
    all_edits: &mut Vec<(u64, BehaviorEdit)>,
    all_triggers: &mut Vec<(u64, BlockPos)>,
) {
    let mut due = Vec::new();
    queue.take_due(tick, &mut due);
    for item in due {
        let outcome = engine.scheduled_update(world, registry, item.pos, tick);
        assert!(
            outcome.triggers.len() <= MAX_TRIGGERS_PER_UPDATE,
            "triggers exceeded cap: {}",
            outcome.triggers.len()
        );
        for edit in &outcome.edits {
            all_edits.push((tick, *edit));
        }
        for &tpos in &outcome.triggers {
            all_triggers.push((tick, tpos));
        }
        queue.enqueue_all(tick, &outcome.schedule);
    }
}

#[test]
fn impulse_rising_edge_once_held_no_retrigger_depower_clears_and_retrigger() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 0, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = DedupScheduleQueue::default();

    let lever_pos = BlockPos::new(4, 1, 4);
    let cmd_pos = BlockPos::new(5, 1, 4);
    let impulse_off =
        builtin::command_block_state(COMMAND_BLOCK_KIND_IMPULSE, false, east_facing()).unwrap();
    let impulse_on =
        builtin::command_block_state(COMMAND_BLOCK_KIND_IMPULSE, true, east_facing()).unwrap();

    world
        .set_block(lever_pos, builtin::LEVER_OFF, &registry)
        .unwrap();
    world.set_block(cmd_pos, impulse_off, &registry).unwrap();

    let mut edits = Vec::new();
    let mut triggers = Vec::new();

    // Toggle lever ON at tick 0 -> rising edge triggers once and queue settles.
    world
        .set_block(lever_pos, builtin::LEVER_ON, &registry)
        .unwrap();
    let reqs = engine.neighbor_changed(&registry, &world, lever_pos);
    queue.enqueue_all(0, &reqs);

    for tick in 1..=10 {
        run_one_tick(
            &mut engine,
            &mut world,
            &registry,
            &mut queue,
            tick,
            &mut edits,
            &mut triggers,
        );
    }

    assert_eq!(triggers, vec![(1, cmd_pos)]);
    assert_eq!(world.get_block(cmd_pos), impulse_on);
    assert!(builtin::command_block_powered(world.get_block(cmd_pos)));
    assert!(
        queue.is_empty(),
        "queue must settle after impulse rising edge"
    );

    // Held power: manual scheduled_update must be a clean no-op (no retrigger).
    let steady = engine.scheduled_update(&mut world, &registry, cmd_pos, 11);
    assert!(steady.is_empty());
    assert_eq!(steady.triggers.len(), 0);

    // Toggle lever OFF at tick 12 -> clears powered bit, no trigger, queue settles.
    world
        .set_block(lever_pos, builtin::LEVER_OFF, &registry)
        .unwrap();
    let reqs = engine.neighbor_changed(&registry, &world, lever_pos);
    queue.enqueue_all(12, &reqs);

    for tick in 13..=20 {
        run_one_tick(
            &mut engine,
            &mut world,
            &registry,
            &mut queue,
            tick,
            &mut edits,
            &mut triggers,
        );
    }

    assert_eq!(triggers.len(), 1, "depower must not trigger");
    assert_eq!(world.get_block(cmd_pos), impulse_off);
    assert!(!builtin::command_block_powered(world.get_block(cmd_pos)));
    assert!(queue.is_empty(), "queue must settle after depower");

    // Toggle lever ON again at tick 21 -> second rising edge triggers once again.
    world
        .set_block(lever_pos, builtin::LEVER_ON, &registry)
        .unwrap();
    let reqs = engine.neighbor_changed(&registry, &world, lever_pos);
    queue.enqueue_all(21, &reqs);

    for tick in 22..=30 {
        run_one_tick(
            &mut engine,
            &mut world,
            &registry,
            &mut queue,
            tick,
            &mut edits,
            &mut triggers,
        );
    }

    assert_eq!(triggers, vec![(1, cmd_pos), (22, cmd_pos)]);
    assert_eq!(world.get_block(cmd_pos), impulse_on);
    assert!(queue.is_empty());
}

#[test]
fn repeat_triggers_exact_count_over_n_ticks_and_stops_on_depower() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 0, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = DedupScheduleQueue::default();

    let lever_pos = BlockPos::new(4, 1, 4);
    let repeat_pos = BlockPos::new(5, 1, 4);
    let repeat_off =
        builtin::command_block_state(COMMAND_BLOCK_KIND_REPEAT, false, east_facing()).unwrap();
    let repeat_on =
        builtin::command_block_state(COMMAND_BLOCK_KIND_REPEAT, true, east_facing()).unwrap();

    world
        .set_block(lever_pos, builtin::LEVER_OFF, &registry)
        .unwrap();
    world.set_block(repeat_pos, repeat_off, &registry).unwrap();

    let mut edits = Vec::new();
    let mut triggers = Vec::new();

    // Power repeat block at tick 0 and drain for N = 20 ticks.
    world
        .set_block(lever_pos, builtin::LEVER_ON, &registry)
        .unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, lever_pos));

    let n_ticks: u64 = 20;
    for tick in 1..=n_ticks {
        run_one_tick(
            &mut engine,
            &mut world,
            &registry,
            &mut queue,
            tick,
            &mut edits,
            &mut triggers,
        );
        assert_eq!(
            queue.len(),
            1,
            "repeat queue must stay bounded at 1 entry after tick {tick}"
        );
    }

    assert_eq!(
        triggers.len(),
        usize::try_from(n_ticks).unwrap(),
        "repeat must trigger exactly once per tick while powered"
    );
    for (idx, &(tick, pos)) in triggers.iter().enumerate() {
        assert_eq!(tick, u64::try_from(idx).unwrap() + 1);
        assert_eq!(pos, repeat_pos);
    }
    assert_eq!(world.get_block(repeat_pos), repeat_on);
    // Only 1 world edit (the initial rising-edge powered-bit set).
    assert_eq!(edits.len(), 1);

    // Depower at tick 20 -> stops on tick 21, clears powered bit, queue empties.
    world
        .set_block(lever_pos, builtin::LEVER_OFF, &registry)
        .unwrap();
    queue.enqueue_all(
        n_ticks,
        &engine.neighbor_changed(&registry, &world, lever_pos),
    );

    for tick in (n_ticks + 1)..=(n_ticks + 10) {
        run_one_tick(
            &mut engine,
            &mut world,
            &registry,
            &mut queue,
            tick,
            &mut edits,
            &mut triggers,
        );
    }

    assert_eq!(
        triggers.len(),
        usize::try_from(n_ticks).unwrap(),
        "repeat must stop triggering immediately on depower"
    );
    assert_eq!(world.get_block(repeat_pos), repeat_off);
    assert!(queue.is_empty(), "queue must empty after repeat depowers");
}

#[test]
fn chain_mirrors_powered_bit_and_never_triggers_from_power() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 0, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = DedupScheduleQueue::default();

    let lever_pos = BlockPos::new(4, 1, 4);
    let chain_pos = BlockPos::new(5, 1, 4);
    let chain_off =
        builtin::command_block_state(COMMAND_BLOCK_KIND_CHAIN, false, east_facing()).unwrap();
    let chain_on =
        builtin::command_block_state(COMMAND_BLOCK_KIND_CHAIN, true, east_facing()).unwrap();

    world
        .set_block(lever_pos, builtin::LEVER_OFF, &registry)
        .unwrap();
    world.set_block(chain_pos, chain_off, &registry).unwrap();

    let mut edits = Vec::new();
    let mut triggers = Vec::new();

    // Power ON: chain mirrors powered bit to true, emits 0 triggers, settles.
    world
        .set_block(lever_pos, builtin::LEVER_ON, &registry)
        .unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, lever_pos));

    for tick in 1..=10 {
        run_one_tick(
            &mut engine,
            &mut world,
            &registry,
            &mut queue,
            tick,
            &mut edits,
            &mut triggers,
        );
    }

    assert!(triggers.is_empty(), "chain must never trigger from power");
    assert_eq!(world.get_block(chain_pos), chain_on);
    assert!(queue.is_empty());

    // Power OFF: chain clears powered bit to false, emits 0 triggers, settles.
    world
        .set_block(lever_pos, builtin::LEVER_OFF, &registry)
        .unwrap();
    queue.enqueue_all(10, &engine.neighbor_changed(&registry, &world, lever_pos));

    for tick in 11..=20 {
        run_one_tick(
            &mut engine,
            &mut world,
            &registry,
            &mut queue,
            tick,
            &mut edits,
            &mut triggers,
        );
    }

    assert_eq!(triggers.len(), 0);
    assert_eq!(world.get_block(chain_pos), chain_off);
    assert!(queue.is_empty());
}

#[test]
fn lever_wire_impulse_strong_solid_power_and_non_conductor_no_oscillation() {
    let registry = Registry::builtin();

    // 1. All 36 command-block states (ids 88..=123) must NOT conduct redstone.
    for kind in 0..=2 {
        for powered in [false, true] {
            for facing in 0..=5 {
                let id = builtin::command_block_state(kind, powered, facing).unwrap();
                assert!(is_command_block(id));
                assert!(
                    !is_redstone_conductor(id, &registry),
                    "command block {id} must not conduct redstone"
                );
            }
        }
    }

    // 2. Lever -> wire -> impulse triggers; wire beyond command block stays 0 (no conduction).
    let mut world = make_flat_world(&registry, 0, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = DedupScheduleQueue::default();

    let lever_pos = BlockPos::new(2, 1, 4);
    let wire_in = BlockPos::new(3, 1, 4);
    let cmd_pos = BlockPos::new(4, 1, 4);
    let wire_out = BlockPos::new(5, 1, 4);
    let impulse_off =
        builtin::command_block_state(COMMAND_BLOCK_KIND_IMPULSE, false, east_facing()).unwrap();
    let impulse_on =
        builtin::command_block_state(COMMAND_BLOCK_KIND_IMPULSE, true, east_facing()).unwrap();

    world
        .set_block(lever_pos, builtin::LEVER_ON, &registry)
        .unwrap();
    world
        .set_block(wire_in, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    world.set_block(cmd_pos, impulse_off, &registry).unwrap();
    world
        .set_block(wire_out, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();

    let mut edits = Vec::new();
    let mut triggers = Vec::new();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, lever_pos));
    for tick in 1..=20 {
        run_one_tick(
            &mut engine,
            &mut world,
            &registry,
            &mut queue,
            tick,
            &mut edits,
            &mut triggers,
        );
    }

    assert_eq!(triggers, vec![(2, cmd_pos)]);
    assert_eq!(world.get_block(cmd_pos), impulse_on);
    assert_eq!(world.get_block(wire_in), builtin::REDSTONE_WIRE_15);
    assert_eq!(
        world.get_block(wire_out),
        builtin::REDSTONE_WIRE_0,
        "wire beyond command block must stay 0"
    );
    assert_eq!(compute_wire_power(&world, &registry, wire_out), 0);
    assert!(queue.is_empty());

    // 3. Lever directly beside command block still does NOT power wire on the far side.
    let mut direct_world = make_flat_world(&registry, 0, 0);
    let d_lever = BlockPos::new(3, 1, 4);
    let d_cmd = BlockPos::new(4, 1, 4);
    let d_wire = BlockPos::new(5, 1, 4);
    direct_world
        .set_block(d_lever, builtin::LEVER_ON, &registry)
        .unwrap();
    direct_world
        .set_block(d_cmd, impulse_off, &registry)
        .unwrap();
    direct_world
        .set_block(d_wire, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    assert_eq!(compute_wire_power(&direct_world, &registry, d_wire), 0);
}

#[test]
fn strong_solid_powers_impulse_weak_does_not_and_wire_loop_no_oscillation() {
    let registry = Registry::builtin();
    let mut engine = BehaviorEngine::new();
    let impulse_off =
        builtin::command_block_state(COMMAND_BLOCK_KIND_IMPULSE, false, east_facing()).unwrap();
    let impulse_on =
        builtin::command_block_state(COMMAND_BLOCK_KIND_IMPULSE, true, east_facing()).unwrap();

    // 1. Strong power through solid stone triggers impulse; weak power (wire -> stone) does NOT.
    let mut solid_world = make_flat_world(&registry, 0, 0);
    let s_lever = BlockPos::new(2, 1, 4);
    let s_stone = BlockPos::new(3, 1, 4);
    let s_cmd = BlockPos::new(4, 1, 4);
    let east_lever_on = builtin::lever_state(u8::try_from(Direction::East.index()).unwrap(), true);
    solid_world
        .set_block(s_lever, east_lever_on, &registry)
        .unwrap();
    solid_world
        .set_block(s_stone, builtin::STONE, &registry)
        .unwrap();
    solid_world
        .set_block(s_cmd, impulse_off, &registry)
        .unwrap();

    assert!(is_command_block_powered(&solid_world, &registry, s_cmd));
    let mut s_queue = DedupScheduleQueue::default();
    let mut s_edits = Vec::new();
    let mut s_triggers = Vec::new();
    s_queue.enqueue_all(
        0,
        &engine.neighbor_changed(&registry, &solid_world, s_lever),
    );
    for tick in 1..=10 {
        run_one_tick(
            &mut engine,
            &mut solid_world,
            &registry,
            &mut s_queue,
            tick,
            &mut s_edits,
            &mut s_triggers,
        );
    }
    assert_eq!(s_triggers, vec![(1, s_cmd)]);
    assert_eq!(solid_world.get_block(s_cmd), impulse_on);
    assert!(s_queue.is_empty());

    // Weak power: lever -> wire -> stone -> impulse does NOT power impulse.
    let mut weak_world = make_flat_world(&registry, 0, 0);
    weak_world
        .set_block(BlockPos::new(2, 1, 4), builtin::LEVER_ON, &registry)
        .unwrap();
    weak_world
        .set_block(BlockPos::new(3, 1, 4), builtin::REDSTONE_WIRE_15, &registry)
        .unwrap();
    weak_world
        .set_block(BlockPos::new(4, 1, 4), builtin::STONE, &registry)
        .unwrap();
    let w_cmd = BlockPos::new(5, 1, 4);
    weak_world.set_block(w_cmd, impulse_off, &registry).unwrap();
    assert!(!is_command_block_powered(&weak_world, &registry, w_cmd));

    // 5. Impulse feeding wire loop through a conductor must NOT oscillate.
    // Layout: lever(3,1,4) -> impulse(4,1,4) -> wire(5,1,4) -> stone(5,1,5) -> wire(4,1,5) -> impulse(4,1,4).
    let mut loop_world = make_flat_world(&registry, 0, 0);
    let l_lever = BlockPos::new(3, 1, 4);
    let l_cmd = BlockPos::new(4, 1, 4);
    let l_wire1 = BlockPos::new(5, 1, 4);
    let l_stone = BlockPos::new(5, 1, 5);
    let l_wire2 = BlockPos::new(4, 1, 5);
    loop_world
        .set_block(l_lever, builtin::LEVER_ON, &registry)
        .unwrap();
    loop_world.set_block(l_cmd, impulse_off, &registry).unwrap();
    loop_world
        .set_block(l_wire1, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    loop_world
        .set_block(l_stone, builtin::STONE, &registry)
        .unwrap();
    loop_world
        .set_block(l_wire2, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();

    let mut l_queue = DedupScheduleQueue::default();
    let mut l_edits = Vec::new();
    let mut l_triggers = Vec::new();
    l_queue.enqueue_all(0, &engine.neighbor_changed(&registry, &loop_world, l_lever));
    for tick in 1..=20 {
        run_one_tick(
            &mut engine,
            &mut loop_world,
            &registry,
            &mut l_queue,
            tick,
            &mut l_edits,
            &mut l_triggers,
        );
    }

    assert_eq!(l_triggers, vec![(1, l_cmd)]);
    assert_eq!(loop_world.get_block(l_wire1), builtin::REDSTONE_WIRE_0);
    assert_eq!(loop_world.get_block(l_wire2), builtin::REDSTONE_WIRE_0);
    assert!(
        l_queue.is_empty(),
        "impulse + wire + conductor loop must settle with zero oscillation"
    );
}

#[test]
fn piston_cannot_push_or_pull_and_tnt_leaves_command_block_intact() {
    let registry = Registry::builtin();
    let mut engine = BehaviorEngine::new();

    // 1. Normal and sticky pistons cannot push any command-block kind.
    for kind in [
        COMMAND_BLOCK_KIND_IMPULSE,
        COMMAND_BLOCK_KIND_CHAIN,
        COMMAND_BLOCK_KIND_REPEAT,
    ] {
        for sticky in [false, true] {
            let mut world = make_flat_world(&registry, 0, 0);
            let piston_pos = BlockPos::new(4, 1, 4);
            let cmd_pos = BlockPos::new(5, 1, 4);
            let lever_pos = BlockPos::new(4, 1, 3);
            let piston_state = builtin::piston_state(sticky, false, east_facing()).unwrap();
            let cmd_state = builtin::command_block_state(kind, false, east_facing()).unwrap();

            world
                .set_block(lever_pos, builtin::LEVER_ON, &registry)
                .unwrap();
            world
                .set_block(piston_pos, piston_state, &registry)
                .unwrap();
            world.set_block(cmd_pos, cmd_state, &registry).unwrap();

            let outcome = engine.scheduled_update(&mut world, &registry, piston_pos, 2);
            assert!(
                outcome.edits.is_empty(),
                "piston must not push command block kind={kind} sticky={sticky}"
            );
            assert_eq!(world.get_block(piston_pos), piston_state);
            assert_eq!(world.get_block(cmd_pos), cmd_state);
        }
    }

    // 2. Sticky piston retracting cannot pull a command block at distance 2.
    {
        let mut world = make_flat_world(&registry, 0, 0);
        let piston_pos = BlockPos::new(4, 1, 4);
        let head_pos = BlockPos::new(5, 1, 4);
        let cmd_pos = BlockPos::new(6, 1, 4);
        let sticky_ext = builtin::piston_state(true, true, east_facing()).unwrap();
        let sticky_ret = builtin::piston_state(true, false, east_facing()).unwrap();
        let head = builtin::piston_head_state(east_facing()).unwrap();
        let cmd_state =
            builtin::command_block_state(COMMAND_BLOCK_KIND_IMPULSE, false, east_facing()).unwrap();

        world.set_block(piston_pos, sticky_ext, &registry).unwrap();
        world.set_block(head_pos, head, &registry).unwrap();
        world.set_block(cmd_pos, cmd_state, &registry).unwrap();

        let outcome = engine.scheduled_update(&mut world, &registry, piston_pos, 2);
        assert!(
            !outcome.edits.is_empty(),
            "sticky retract must edit base and head"
        );
        assert_eq!(world.get_block(piston_pos), sticky_ret);
        assert_eq!(world.get_block(head_pos), builtin::AIR);
        assert_eq!(
            world.get_block(cmd_pos),
            cmd_state,
            "sticky piston must not pull command block"
        );
    }

    // 3. TNT detonating beside impulse, chain, and repeat command blocks leaves all 3 intact.
    {
        let mut world = make_flat_world(&registry, 0, 0);
        let tnt_pos = BlockPos::new(8, 2, 8);
        let imp_pos = BlockPos::new(9, 2, 8);
        let chn_pos = BlockPos::new(7, 2, 8);
        let rep_pos = BlockPos::new(8, 2, 9);
        let stone_pos = BlockPos::new(8, 2, 7);

        let imp =
            builtin::command_block_state(COMMAND_BLOCK_KIND_IMPULSE, false, east_facing()).unwrap();
        let chn =
            builtin::command_block_state(COMMAND_BLOCK_KIND_CHAIN, false, east_facing()).unwrap();
        let rep =
            builtin::command_block_state(COMMAND_BLOCK_KIND_REPEAT, false, east_facing()).unwrap();

        world
            .set_block(tnt_pos, builtin::TNT_PRIMED, &registry)
            .unwrap();
        world.set_block(imp_pos, imp, &registry).unwrap();
        world.set_block(chn_pos, chn, &registry).unwrap();
        world.set_block(rep_pos, rep, &registry).unwrap();
        world
            .set_block(stone_pos, builtin::STONE, &registry)
            .unwrap();

        let outcome = engine.scheduled_update(&mut world, &registry, tnt_pos, TNT_FUSE_TICKS);
        assert_eq!(outcome.triggers.len(), 0);
        assert_eq!(world.get_block(tnt_pos), builtin::AIR);
        assert_eq!(
            world.get_block(stone_pos),
            builtin::AIR,
            "adjacent stone must be destroyed"
        );
        assert_eq!(world.get_block(imp_pos), imp);
        assert_eq!(world.get_block(chn_pos), chn);
        assert_eq!(world.get_block(rep_pos), rep);
    }
}

#[test]
fn two_repeat_blocks_facing_each_other_settle_to_one_trigger_per_tick_each() {
    let registry = Registry::builtin();
    let mut world = make_flat_world(&registry, 0, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = DedupScheduleQueue::default();

    let lever_a = BlockPos::new(4, 1, 3);
    let lever_b = BlockPos::new(5, 1, 3);
    let rep_a = BlockPos::new(4, 1, 4);
    let rep_b = BlockPos::new(5, 1, 4);

    let east_repeat =
        builtin::command_block_state(COMMAND_BLOCK_KIND_REPEAT, false, east_facing()).unwrap();
    let west_repeat =
        builtin::command_block_state(COMMAND_BLOCK_KIND_REPEAT, false, west_facing()).unwrap();

    world
        .set_block(lever_a, builtin::LEVER_ON, &registry)
        .unwrap();
    world
        .set_block(lever_b, builtin::LEVER_ON, &registry)
        .unwrap();
    world.set_block(rep_a, east_repeat, &registry).unwrap();
    world.set_block(rep_b, west_repeat, &registry).unwrap();

    let mut edits = Vec::new();
    let mut triggers = Vec::new();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, lever_a));
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, lever_b));

    let n_ticks: u64 = 25;
    for tick in 1..=n_ticks {
        run_one_tick(
            &mut engine,
            &mut world,
            &registry,
            &mut queue,
            tick,
            &mut edits,
            &mut triggers,
        );
        assert_eq!(
            queue.len(),
            2,
            "two facing repeat blocks must stay bounded at 2 queue entries on tick {tick}"
        );
    }

    let count_a = triggers.iter().filter(|&&(_, p)| p == rep_a).count();
    let count_b = triggers.iter().filter(|&&(_, p)| p == rep_b).count();
    assert_eq!(count_a, usize::try_from(n_ticks).unwrap());
    assert_eq!(count_b, usize::try_from(n_ticks).unwrap());

    // Depower both -> both stop and queue empties.
    world
        .set_block(lever_a, builtin::LEVER_OFF, &registry)
        .unwrap();
    world
        .set_block(lever_b, builtin::LEVER_OFF, &registry)
        .unwrap();
    queue.enqueue_all(
        n_ticks,
        &engine.neighbor_changed(&registry, &world, lever_a),
    );
    queue.enqueue_all(
        n_ticks,
        &engine.neighbor_changed(&registry, &world, lever_b),
    );
    for tick in (n_ticks + 1)..=(n_ticks + 5) {
        run_one_tick(
            &mut engine,
            &mut world,
            &registry,
            &mut queue,
            tick,
            &mut edits,
            &mut triggers,
        );
    }
    assert!(queue.is_empty());
    assert!(!builtin::command_block_powered(world.get_block(rep_a)));
    assert!(!builtin::command_block_powered(world.get_block(rep_b)));
}

#[test]
fn border_clip_unloaded_chunks_y_bounds_and_custom_registry_safety() {
    let registry = Registry::builtin();
    let mut engine = BehaviorEngine::new();

    // 1. Chunk border clip: only chunk (0, 0) loaded; command block at x=15, z=8.
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    let lever_pos = BlockPos::new(14, 1, 8);
    let border_cmd = BlockPos::new(15, 1, 8);
    let impulse_off =
        builtin::command_block_state(COMMAND_BLOCK_KIND_IMPULSE, false, east_facing()).unwrap();
    let impulse_on =
        builtin::command_block_state(COMMAND_BLOCK_KIND_IMPULSE, true, east_facing()).unwrap();

    world
        .set_block(lever_pos, builtin::LEVER_ON, &registry)
        .unwrap();
    world.set_block(border_cmd, impulse_off, &registry).unwrap();

    let outcome = engine.scheduled_update(&mut world, &registry, border_cmd, 1);
    assert_eq!(outcome.triggers, vec![border_cmd]);
    assert_eq!(world.get_block(border_cmd), impulse_on);
    for req in &outcome.schedule {
        assert_eq!(
            req.pos.chunk_pos(),
            ChunkPos::new(0, 0),
            "must never schedule across unloaded chunk border"
        );
    }
    assert!(!world.contains_chunk(ChunkPos::new(1, 0)));

    // 2. Missing chunk and out-of-bounds Y -> empty outcome, no panics.
    let unloaded = BlockPos::new(16, 1, 8);
    assert!(engine
        .scheduled_update(&mut world, &registry, unloaded, 1)
        .is_empty());
    assert!(engine
        .scheduled_update(&mut world, &registry, BlockPos::new(8, MIN_Y - 1, 8), 1)
        .is_empty());
    assert!(engine
        .scheduled_update(&mut world, &registry, BlockPos::new(8, MAX_Y + 1, 8), 1)
        .is_empty());

    // 3. Extreme coordinates at i32::MIN / i32::MAX -> no overflow or panic.
    for extreme in [
        BlockPos::new(i32::MIN, MIN_Y, i32::MIN),
        BlockPos::new(i32::MAX, MAX_Y, i32::MAX),
        BlockPos::new(i32::MIN, MAX_Y, i32::MAX),
    ] {
        assert!(!is_command_block_powered(&world, &registry, extreme));
        assert!(engine
            .scheduled_update(&mut world, &registry, extreme, 1)
            .is_empty());
        assert_eq!(engine.neighbor_changed(&registry, &world, extreme).len(), 0);
    }

    // 4. Custom registry missing command-block states: safe empty outcome, no trigger.
    let empty_reg = Registry::builder().build();
    let outcome_custom = engine.scheduled_update(&mut world, &empty_reg, border_cmd, 2);
    assert!(outcome_custom.is_empty());
}

#[test]
fn timing_priority_ordering_caps_type_sizes_and_determinism() {
    let registry = Registry::builtin();
    let mut engine = BehaviorEngine::new();

    // Priority ordering invariant:
    // FALLING (-10) < TNT_PRIME (-6) < REDSTONE (-5) < PISTON (-4) < COMMAND_BLOCK (-3) < FLUID (0) == TNT_EXPLOSION (0).
    assert_eq!(COMMAND_BLOCK_TICK_DELAY, 1);
    assert_eq!(PRIORITY_COMMAND_BLOCK, -3);
    const {
        assert!(PRIORITY_FALLING < PRIORITY_TNT_PRIME);
        assert!(PRIORITY_TNT_PRIME < PRIORITY_REDSTONE);
        assert!(PRIORITY_REDSTONE < PRIORITY_PISTON);
        assert!(PRIORITY_PISTON < PRIORITY_COMMAND_BLOCK);
        assert!(PRIORITY_COMMAND_BLOCK < PRIORITY_FLUID);
        assert!(PRIORITY_FLUID == PRIORITY_TNT_EXPLOSION);
    }

    // All 36 command-block states return delay=1 and priority=-3.
    for kind in 0..=2 {
        for powered in [false, true] {
            for facing in 0..=5 {
                let id = builtin::command_block_state(kind, powered, facing).unwrap();
                assert_eq!(update_delay(id), Some(COMMAND_BLOCK_TICK_DELAY));
                assert_eq!(
                    engine.update_delay(&registry, id),
                    Some(COMMAND_BLOCK_TICK_DELAY)
                );
                assert_eq!(update_priority(id), Some(PRIORITY_COMMAND_BLOCK));
            }
        }
    }

    // BehaviorOutcome size and is_empty contract.
    assert_eq!(size_of::<BehaviorOutcome>(), 144); // +falling_spawns Vec
    let mut outcome = BehaviorOutcome::default();
    assert!(outcome.is_empty());
    outcome.triggers.push(BlockPos::new(0, 0, 0));
    assert!(!outcome.is_empty());

    // Worst-case caps: repeat command block surrounded by 5 reactive neighbors + 1 lever.
    let mut cap_world = make_flat_world(&registry, 0, 0);
    let center = BlockPos::new(8, 5, 8);
    let repeat_off =
        builtin::command_block_state(COMMAND_BLOCK_KIND_REPEAT, false, east_facing()).unwrap();
    cap_world.set_block(center, repeat_off, &registry).unwrap();
    cap_world
        .set_block(center.offset(Direction::Down), builtin::LEVER_ON, &registry)
        .unwrap();
    for dir in [
        Direction::Up,
        Direction::South,
        Direction::North,
        Direction::East,
        Direction::West,
    ] {
        cap_world
            .set_block(center.offset(dir), builtin::REDSTONE_LAMP, &registry)
            .unwrap();
    }
    let worst = engine.scheduled_update(&mut cap_world, &registry, center, 1);
    assert_eq!(worst.triggers.len(), 1);
    assert!(worst.triggers.len() <= MAX_TRIGGERS_PER_UPDATE);
    assert!(worst.edits.len() <= MAX_EDITS_PER_UPDATE);
    assert!(worst.schedule.len() <= MAX_SCHEDULES_PER_UPDATE);
    // 5 reactive neighbors + 1 self-reschedule = 6 <= 7 <= 19.
    assert_eq!(worst.schedule.len(), 6);

    let nc = engine.neighbor_changed(&registry, &cap_world, center);
    assert!(nc.len() <= MAX_SCHEDULES_PER_NEIGHBOR_CHANGE);

    // Priority ordering vs TNT explosion (0) on the same tick:
    // command block (-3) runs before primed TNT explosion (0).
    let mut prio_world = make_flat_world(&registry, 0, 0);
    let p_lever = BlockPos::new(4, 1, 4);
    let p_cmd = BlockPos::new(5, 1, 4);
    let p_tnt = BlockPos::new(6, 1, 4);
    let impulse_off =
        builtin::command_block_state(COMMAND_BLOCK_KIND_IMPULSE, false, east_facing()).unwrap();
    prio_world
        .set_block(p_lever, builtin::LEVER_ON, &registry)
        .unwrap();
    prio_world.set_block(p_cmd, impulse_off, &registry).unwrap();
    prio_world
        .set_block(p_tnt, builtin::TNT_PRIMED, &registry)
        .unwrap();

    let mut p_queue = DedupScheduleQueue::default();
    p_queue.schedule(p_tnt, 0, 1, PRIORITY_TNT_EXPLOSION);
    p_queue.schedule(p_cmd, 0, COMMAND_BLOCK_TICK_DELAY, PRIORITY_COMMAND_BLOCK);
    let mut due = Vec::new();
    p_queue.take_due(1, &mut due);
    assert_eq!(due.len(), 2);
    assert_eq!(
        due[0].pos, p_cmd,
        "command block (-3) must run before TNT explosion (0)"
    );
    assert_eq!(due[1].pos, p_tnt);
}

#[test]
fn command_block_determinism_identical_edits_triggers_and_world_hash() {
    let registry = Registry::builtin();
    let run_script = || {
        let mut w = make_flat_world(&registry, 0, 0);
        let mut eng = BehaviorEngine::new();
        let mut q = DedupScheduleQueue::default();
        let lev = BlockPos::new(3, 1, 4);
        let imp = BlockPos::new(4, 1, 4);
        let rep = BlockPos::new(3, 1, 5);
        let chn = BlockPos::new(3, 1, 3);
        w.set_block(
            imp,
            builtin::command_block_state(COMMAND_BLOCK_KIND_IMPULSE, false, east_facing()).unwrap(),
            &registry,
        )
        .unwrap();
        w.set_block(
            rep,
            builtin::command_block_state(COMMAND_BLOCK_KIND_REPEAT, false, east_facing()).unwrap(),
            &registry,
        )
        .unwrap();
        w.set_block(
            chn,
            builtin::command_block_state(COMMAND_BLOCK_KIND_CHAIN, false, east_facing()).unwrap(),
            &registry,
        )
        .unwrap();
        w.set_block(lev, builtin::LEVER_ON, &registry).unwrap();
        q.enqueue_all(0, &eng.neighbor_changed(&registry, &w, lev));

        let mut e = Vec::new();
        let mut t = Vec::new();
        for tick in 1..=8 {
            run_one_tick(&mut eng, &mut w, &registry, &mut q, tick, &mut e, &mut t);
        }
        w.set_block(lev, builtin::LEVER_OFF, &registry).unwrap();
        q.enqueue_all(8, &eng.neighbor_changed(&registry, &w, lev));
        for tick in 9..=12 {
            run_one_tick(&mut eng, &mut w, &registry, &mut q, tick, &mut e, &mut t);
        }
        (e, t, w.world_hash())
    };

    let (e1, t1, h1) = run_script();
    let (e2, t2, h2) = run_script();
    assert_eq!(e1, e2);
    assert_eq!(t1, t2);
    assert_eq!(h1, h2);
}
