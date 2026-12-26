//! Integration tests for R6b2 TNT explosions and pistons in `zc-behavior`.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use zc_behavior::{
    direction_from_facing, is_piston_base, is_piston_head, is_piston_powered,
    is_redstone_conductor, is_tnt, is_tnt_powered, is_tnt_primed, tnt_chain_fuse_ticks,
    update_delay, update_priority, BehaviorEdit, BehaviorEngine, ScheduleRequest, MAX_PISTON_EDITS,
    MAX_PISTON_SCHEDULES, MAX_TNT_EXPLOSION_EDITS, MAX_TNT_EXPLOSION_SCHEDULES, PISTON_PUSH_LIMIT,
    PISTON_TICK_DELAY, PRIORITY_FALLING, PRIORITY_FLUID, PRIORITY_PISTON, PRIORITY_REDSTONE,
    PRIORITY_TNT_EXPLOSION, PRIORITY_TNT_PRIME, REDSTONE_TICK_DELAY, TNT_CHAIN_FUSE_MIN,
    TNT_CHAIN_FUSE_MOD, TNT_EXPLOSION_RADIUS, TNT_FUSE_TICKS,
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

fn make_chunk_grid(chunk_radius: i32) -> World {
    let mut world = World::new();
    for cx in -chunk_radius..=chunk_radius {
        for cz in -chunk_radius..=chunk_radius {
            world.insert_chunk(ChunkPos::new(cx, cz), ChunkColumn::new());
        }
    }
    world
}

fn fill_floor(world: &mut World, registry: &Registry, chunk_radius: i32, floor_y: i32) {
    for cx in -chunk_radius..=chunk_radius {
        for cz in -chunk_radius..=chunk_radius {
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
}

fn run_until_idle(
    engine: &mut BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    queue: &mut TestScheduleQueue,
    start_tick: u64,
    max_ticks: u64,
) -> (u64, Vec<(u64, BehaviorEdit)>) {
    let mut all_edits = Vec::new();
    let mut due = Vec::new();
    let mut tick = start_tick;
    let end_tick = start_tick + max_ticks;
    while tick < end_tick && !queue.is_empty() {
        queue.take_due(tick, &mut due);
        for item in &due {
            let outcome = engine.scheduled_update(world, registry, item.pos, tick);
            assert!(
                outcome.edits.len() <= MAX_TNT_EXPLOSION_EDITS,
                "edits {} exceeded cap {MAX_TNT_EXPLOSION_EDITS}",
                outcome.edits.len()
            );
            assert!(
                outcome.schedule.len() <= MAX_TNT_EXPLOSION_SCHEDULES,
                "schedules {} exceeded cap {MAX_TNT_EXPLOSION_SCHEDULES}",
                outcome.schedule.len()
            );
            // Verify strict deduplication in every outcome.
            for i in 0..outcome.schedule.len() {
                for j in (i + 1)..outcome.schedule.len() {
                    assert_ne!(
                        outcome.schedule[i].pos, outcome.schedule[j].pos,
                        "duplicate schedule position in outcome"
                    );
                }
            }
            for &edit in &outcome.edits {
                all_edits.push((tick, edit));
            }
            queue.enqueue_all(tick, &outcome.schedule);
        }
        tick += 1;
    }
    (tick, all_edits)
}

#[test]
fn lever_powers_tnt_exact_80_tick_fuse_crater_radius_and_hardness_rules() {
    let registry = Registry::builtin();
    let mut world = make_chunk_grid(1);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    let center = BlockPos::new(8, 10, 8);
    // Build a solid stone cube around center covering radius 5.
    for dy in -5..=5 {
        for dz in -5..=5 {
            for dx in -5..=5 {
                let p = BlockPos::new(center.x + dx, center.y + dy, center.z + dz);
                world.set_block(p, builtin::STONE, &registry).unwrap();
            }
        }
    }

    // Place protected blocks inside radius 4: obsidian, bedrock, and water source (enclosed).
    let obsidian_pos = BlockPos::new(center.x + 2, center.y, center.z);
    let bedrock_pos = BlockPos::new(center.x - 2, center.y, center.z);
    let water_pos = BlockPos::new(center.x, center.y, center.z + 2);
    // Enclose water in obsidian so it doesn't flow away after the crater opens.
    for dir in zc_behavior::NEIGHBOR_ORDER {
        let p = water_pos.offset(dir);
        if p != center {
            world.set_block(p, builtin::OBSIDIAN, &registry).unwrap();
        }
    }
    world
        .set_block(obsidian_pos, builtin::OBSIDIAN, &registry)
        .unwrap();
    world
        .set_block(bedrock_pos, builtin::BEDROCK, &registry)
        .unwrap();
    world
        .set_block(water_pos, builtin::WATER, &registry)
        .unwrap();

    // Place TNT at center and lever adjacent.
    let lever_pos = BlockPos::new(center.x, center.y, center.z - 1);
    world.set_block(center, builtin::TNT, &registry).unwrap();
    world
        .set_block(lever_pos, builtin::LEVER_ON, &registry)
        .unwrap();
    assert!(is_tnt_powered(&world, &registry, center));

    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, lever_pos));

    // Advance tick by tick to verify exact priming tick (1) and explosion tick (81 = 1 + 80).
    let mut due = Vec::new();
    let mut prime_tick = None;
    let mut explode_tick = None;
    for tick in 0..=120_u64 {
        queue.take_due(tick, &mut due);
        for item in &due {
            let outcome = engine.scheduled_update(&mut world, &registry, item.pos, tick);
            for edit in &outcome.edits {
                if edit.pos == center && edit.new_state == builtin::TNT_PRIMED {
                    prime_tick = Some(tick);
                }
                if edit.pos == center
                    && edit.old_state == builtin::TNT_PRIMED
                    && edit.new_state == builtin::AIR
                {
                    explode_tick = Some(tick);
                }
            }
            queue.enqueue_all(tick, &outcome.schedule);
        }
        // Toggle lever off and back on mid-fuse at tick 20: primed TNT must ignore further power.
        if tick == 20 {
            world
                .set_block(lever_pos, builtin::LEVER_OFF, &registry)
                .unwrap();
            queue.enqueue_all(tick, &engine.neighbor_changed(&registry, &world, lever_pos));
            world
                .set_block(lever_pos, builtin::LEVER_ON, &registry)
                .unwrap();
            queue.enqueue_all(tick, &engine.neighbor_changed(&registry, &world, lever_pos));
        }
    }

    assert_eq!(prime_tick, Some(1), "TNT should prime on redstone tick 1");
    assert_eq!(
        explode_tick,
        Some(1 + TNT_FUSE_TICKS),
        "TNT must explode after exactly 80 ticks"
    );

    // Let any woken water settle.
    run_until_idle(&mut engine, &mut world, &registry, &mut queue, 121, 100);
    assert!(queue.is_empty(), "queue should settle after explosion");

    // Verify exact radius-4 sphere and hardness survival rules.
    assert_eq!(world.get_block(center), builtin::AIR);
    assert_eq!(world.get_block(obsidian_pos), builtin::OBSIDIAN);
    assert_eq!(world.get_block(bedrock_pos), builtin::BEDROCK);
    assert_eq!(world.get_block(water_pos), builtin::WATER);

    // Stone at distance exactly 4 (4,0,0) -> destroyed; stone at (4,1,0) (dist^2 = 17 > 16) -> survives.
    assert_eq!(
        world.get_block(BlockPos::new(center.x + 4, center.y, center.z)),
        builtin::AIR
    );
    assert_eq!(
        world.get_block(BlockPos::new(center.x + 4, center.y + 1, center.z)),
        builtin::STONE
    );
    assert_eq!(
        world.get_block(BlockPos::new(center.x + 5, center.y, center.z)),
        builtin::STONE
    );
}

#[test]
fn tnt_chain_priming_deterministic_short_fuse_and_outside_radius_untouched() {
    let registry = Registry::builtin();
    let mut world = make_chunk_grid(1);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    let tnt1 = BlockPos::new(8, 10, 8);
    let tnt2_in = BlockPos::new(11, 10, 8); // distance 3 <= 4
    let tnt3_out = BlockPos::new(13, 10, 8); // distance 5 > 4
    let tnt4_preprimed = BlockPos::new(8, 10, 11); // distance 3 <= 4, already primed

    world.set_block(tnt1, builtin::TNT, &registry).unwrap();
    world.set_block(tnt2_in, builtin::TNT, &registry).unwrap();
    world.set_block(tnt3_out, builtin::TNT, &registry).unwrap();
    world
        .set_block(tnt4_preprimed, builtin::TNT_PRIMED, &registry)
        .unwrap();
    // Schedule tnt4_preprimed to explode at tick 200 (keeps its fuse even when tnt1 explodes at 81).
    queue.schedule(tnt4_preprimed, 0, 200, PRIORITY_TNT_EXPLOSION);

    let lever = BlockPos::new(7, 10, 8);
    world
        .set_block(lever, builtin::LEVER_ON, &registry)
        .unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, lever));

    let (_end_tick, edits) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 250);
    assert!(queue.is_empty());

    let expected_chain_fuse = tnt_chain_fuse_ticks(tnt2_in);
    assert!(
        (TNT_CHAIN_FUSE_MIN..TNT_CHAIN_FUSE_MIN + TNT_CHAIN_FUSE_MOD)
            .contains(&expected_chain_fuse),
        "chain fuse {expected_chain_fuse} out of 10..=30"
    );

    let tnt1_explode = edits
        .iter()
        .find(|(_, e)| {
            e.pos == tnt1 && e.old_state == builtin::TNT_PRIMED && e.new_state == builtin::AIR
        })
        .map(|(t, _)| *t);
    let tnt2_prime = edits
        .iter()
        .find(|(_, e)| e.pos == tnt2_in && e.new_state == builtin::TNT_PRIMED)
        .map(|(t, _)| *t);
    let tnt2_explode = edits
        .iter()
        .find(|(_, e)| {
            e.pos == tnt2_in && e.old_state == builtin::TNT_PRIMED && e.new_state == builtin::AIR
        })
        .map(|(t, _)| *t);
    let tnt4_explode = edits
        .iter()
        .find(|(_, e)| {
            e.pos == tnt4_preprimed
                && e.old_state == builtin::TNT_PRIMED
                && e.new_state == builtin::AIR
        })
        .map(|(t, _)| *t);

    assert_eq!(tnt1_explode, Some(81));
    assert_eq!(tnt2_prime, Some(81));
    assert_eq!(tnt2_explode, Some(81 + expected_chain_fuse));
    assert_eq!(
        tnt4_explode,
        Some(200),
        "already-primed TNT in radius must keep its original fuse"
    );

    // Note: tnt3_out at x=13 is distance 2 from tnt2_in (x=11), so tnt2_in's explosion
    // chains tnt3_out; let's also verify a TNT outside BOTH blast radii is completely untouched!
    let tnt_far = BlockPos::new(20, 10, 8);
    world.set_block(tnt_far, builtin::TNT, &registry).unwrap();
    let tnt_solo = BlockPos::new(15, 10, 8); // distance 5 from tnt_far
    world
        .set_block(tnt_solo, builtin::TNT_PRIMED, &registry)
        .unwrap();
    queue.schedule(tnt_solo, 300, 1, PRIORITY_TNT_EXPLOSION);
    run_until_idle(&mut engine, &mut world, &registry, &mut queue, 300, 20);
    assert_eq!(
        world.get_block(tnt_far),
        builtin::TNT,
        "TNT outside blast radius must remain untouched"
    );
}

#[test]
fn breaking_primed_tnt_cancels_explosion() {
    let registry = Registry::builtin();
    let mut world = make_chunk_grid(0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    let center = BlockPos::new(8, 5, 8);
    let stone = BlockPos::new(9, 5, 8);
    let lever = BlockPos::new(7, 5, 8);
    world.set_block(center, builtin::TNT, &registry).unwrap();
    world.set_block(stone, builtin::STONE, &registry).unwrap();
    world
        .set_block(lever, builtin::LEVER_ON, &registry)
        .unwrap();

    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, lever));
    // Run up to tick 10 so TNT is primed.
    let (_t, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 10);
    assert_eq!(world.get_block(center), builtin::TNT_PRIMED);

    // Break primed TNT before its 80-tick fuse expires.
    world.set_block(center, builtin::AIR, &registry).unwrap();
    queue.enqueue_all(10, &engine.neighbor_changed(&registry, &world, center));

    // Run past tick 81.
    let (_t2, edits) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 10, 100);
    assert!(queue.is_empty());
    assert!(edits.is_empty(), "broken primed TNT must produce no crater");
    assert_eq!(world.get_block(stone), builtin::STONE);
}

#[test]
fn explosion_wakes_sand_above_and_fluid_beside_and_clips_at_unloaded_border() {
    let registry = Registry::builtin();
    // Only chunk (0, 0) is loaded (x in 0..=15, z in 0..=15).
    let mut world = make_chunk_grid(0);
    fill_floor(&mut world, &registry, 0, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    // Place TNT at (8, 5, 8); stone roof at (8, 9, 8) (dist 4 -> destroyed); sand at (8, 10, 8) (dist 5 -> wakes & falls!).
    let tnt = BlockPos::new(8, 5, 8);
    let roof = BlockPos::new(8, 9, 8);
    let sand = BlockPos::new(8, 10, 8);
    // Water source at (13, 5, 8) (dist 5) held back by stone wall at (12, 5, 8) (dist 4 -> destroyed -> water flows in!).
    let wall = BlockPos::new(12, 5, 8);
    let water = BlockPos::new(13, 5, 8);
    let water_floor = BlockPos::new(13, 4, 8);

    world
        .set_block(tnt, builtin::TNT_PRIMED, &registry)
        .unwrap();
    world.set_block(roof, builtin::STONE, &registry).unwrap();
    world.set_block(sand, builtin::SAND, &registry).unwrap();
    world.set_block(wall, builtin::STONE, &registry).unwrap();
    world
        .set_block(water_floor, builtin::OBSIDIAN, &registry)
        .unwrap();
    world.set_block(water, builtin::WATER, &registry).unwrap();

    queue.schedule(tnt, 0, 1, PRIORITY_TNT_EXPLOSION);
    run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 150);
    assert!(queue.is_empty());

    assert_eq!(world.get_block(roof), builtin::AIR);
    assert_eq!(
        world.get_block(sand),
        builtin::AIR,
        "sand above crater must wake and fall"
    );
    // Falling-entity model: behavior converts sand to an entity; the
    // composition root lands it (zc-entities tests cover landing).
    assert_ne!(
        world.get_block(BlockPos::new(8, 1, 8)),
        builtin::SAND,
        "behavior alone must not teleport sand to the floor"
    );
    assert!(
        builtin::fluid_kind(world.get_block(wall)).is_some(),
        "water beside crater must wake and flow into vacated wall cell"
    );

    // Clipping at unloaded chunk border: detonate at x = 15 (chunk (1, 0) unloaded).
    let border_tnt = BlockPos::new(15, 5, 8);
    world
        .set_block(border_tnt, builtin::TNT_PRIMED, &registry)
        .unwrap();
    let outcome = engine.scheduled_update(&mut world, &registry, border_tnt, 200);
    assert_ne!(outcome.edits.len(), 0);
    assert!(!world.contains_chunk(ChunkPos::new(1, 0)));
    for edit in &outcome.edits {
        assert!(
            edit.pos.x <= 15,
            "explosion must not write into unloaded chunk"
        );
    }
    for req in &outcome.schedule {
        assert!(
            req.pos.x <= 15,
            "explosion must not schedule into unloaded chunk"
        );
    }
}

#[test]
fn piston_push_1_and_12_blocks_and_fail_on_13_or_immovable() {
    let registry = Registry::builtin();
    let mut world = make_chunk_grid(2);
    fill_floor(&mut world, &registry, 2, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    let east = u8::try_from(Direction::East.index()).unwrap();
    let piston_retracted = builtin::piston_state(false, false, east).unwrap();
    let piston_extended = builtin::piston_state(false, true, east).unwrap();
    let head_east = builtin::piston_head_state(east).unwrap();

    // 1. Push 1 block.
    let p1 = BlockPos::new(0, 1, 0);
    let l1 = BlockPos::new(0, 1, -1);
    world.set_block(p1, piston_retracted, &registry).unwrap();
    world
        .set_block(BlockPos::new(1, 1, 0), builtin::STONE, &registry)
        .unwrap();
    world.set_block(l1, builtin::LEVER_ON, &registry).unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, l1));
    let (t1, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 20);
    assert!(queue.is_empty());
    assert_eq!(world.get_block(p1), piston_extended);
    assert_eq!(world.get_block(BlockPos::new(1, 1, 0)), head_east);
    assert_eq!(world.get_block(BlockPos::new(2, 1, 0)), builtin::STONE);

    // 2. Push exactly 12 blocks (+ wire in 13th cell pops and does not count toward 12!).
    let p12 = BlockPos::new(0, 1, 4);
    let l12 = BlockPos::new(0, 1, 3);
    world.set_block(p12, piston_retracted, &registry).unwrap();
    for dx in 1..=12 {
        world
            .set_block(BlockPos::new(dx, 1, 4), builtin::STONE, &registry)
            .unwrap();
    }
    world
        .set_block(BlockPos::new(13, 1, 4), builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    world.set_block(l12, builtin::LEVER_ON, &registry).unwrap();
    queue.enqueue_all(t1, &engine.neighbor_changed(&registry, &world, l12));
    let (t2, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t1, 30);
    assert!(queue.is_empty());
    assert_eq!(world.get_block(p12), piston_extended);
    assert_eq!(world.get_block(BlockPos::new(1, 1, 4)), head_east);
    for dx in 2..=13 {
        assert_eq!(world.get_block(BlockPos::new(dx, 1, 4)), builtin::STONE);
    }

    // 3. 13 movable blocks -> fails silently with zero edits, then succeeds when 13th is removed.
    let p13 = BlockPos::new(0, 1, 8);
    let l13 = BlockPos::new(0, 1, 7);
    world.set_block(p13, piston_retracted, &registry).unwrap();
    for dx in 1..=13 {
        world
            .set_block(BlockPos::new(dx, 1, 8), builtin::STONE, &registry)
            .unwrap();
    }
    world.set_block(l13, builtin::LEVER_ON, &registry).unwrap();
    queue.enqueue_all(t2, &engine.neighbor_changed(&registry, &world, l13));
    let (t3, edits_fail) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t2, 20);
    assert!(edits_fail.is_empty(), "13-block push must make zero edits");
    assert_eq!(world.get_block(p13), piston_retracted);

    // 4. Obsidian, bedrock, primed TNT, extended piston, and piston head block extension.
    let immovables = [
        builtin::OBSIDIAN,
        builtin::BEDROCK,
        builtin::TNT_PRIMED,
        piston_extended,
        head_east,
    ];
    for (idx, &blocker) in immovables.iter().enumerate() {
        let z = 12 + i32::try_from(idx * 2).unwrap();
        let pb = BlockPos::new(0, 1, z);
        let lb = BlockPos::new(0, 1, z - 1);
        world.set_block(pb, piston_retracted, &registry).unwrap();
        world
            .set_block(BlockPos::new(1, 1, z), builtin::STONE, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(2, 1, z), blocker, &registry)
            .unwrap();
        world.set_block(lb, builtin::LEVER_ON, &registry).unwrap();
        let out = engine.scheduled_update(&mut world, &registry, pb, t3);
        assert!(
            out.edits.is_empty(),
            "immovable {blocker} must block piston with zero partial edits"
        );
        assert_eq!(world.get_block(pb), piston_retracted);
        assert_eq!(world.get_block(BlockPos::new(1, 1, z)), builtin::STONE);
    }
}

#[test]
fn piston_pushes_sand_column_which_falls_and_pops_wire_in_line() {
    let registry = Registry::builtin();
    let mut world = make_chunk_grid(1);
    fill_floor(&mut world, &registry, 1, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    let east = u8::try_from(Direction::East.index()).unwrap();
    let piston_retracted = builtin::piston_state(false, false, east).unwrap();

    // Elevated shelf at y=4, x=0..=1; open air at x=2, y=1..=6.
    world
        .set_block(BlockPos::new(0, 4, 0), builtin::STONE, &registry)
        .unwrap();
    world
        .set_block(BlockPos::new(1, 4, 0), builtin::STONE, &registry)
        .unwrap();
    // Piston at (0, 5, 0) pushes sand at (1, 5, 0) off the ledge into (2, 5, 0),
    // while sand stacked at (1, 6, 0) rests on the piston head until retract, and
    // the pushed sand at (2, 5, 0) falls immediately to (2, 1, 0).
    let piston = BlockPos::new(0, 5, 0);
    let lever = BlockPos::new(0, 5, -1);
    let sand_bot = BlockPos::new(1, 5, 0);
    let sand_top = BlockPos::new(1, 6, 0);
    world
        .set_block(piston, piston_retracted, &registry)
        .unwrap();
    world.set_block(sand_bot, builtin::SAND, &registry).unwrap();
    world.set_block(sand_top, builtin::SAND, &registry).unwrap();
    world
        .set_block(lever, builtin::LEVER_ON, &registry)
        .unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, lever));

    let (t1, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 50);
    assert!(queue.is_empty());
    // Pushed sand converts to a falling entity (landing is the
    // composition root's job); its pushed cell is vacated.
    assert_eq!(
        world.get_block(BlockPos::new(2, 5, 0)),
        builtin::AIR,
        "pushed sand must convert to a falling entity"
    );

    // Wire directly in front of a piston pops to air when pushed.
    let pw = BlockPos::new(0, 1, 6);
    let lw = BlockPos::new(0, 1, 5);
    let wire_pos = BlockPos::new(1, 1, 6);
    let stone_behind = BlockPos::new(2, 1, 6);
    world.set_block(pw, piston_retracted, &registry).unwrap();
    world
        .set_block(wire_pos, builtin::REDSTONE_WIRE_0, &registry)
        .unwrap();
    world
        .set_block(stone_behind, builtin::STONE, &registry)
        .unwrap();
    world.set_block(lw, builtin::LEVER_ON, &registry).unwrap();
    queue.enqueue_all(t1, &engine.neighbor_changed(&registry, &world, lw));
    run_until_idle(&mut engine, &mut world, &registry, &mut queue, t1, 20);
    assert_eq!(
        world.get_block(wire_pos),
        builtin::piston_head_state(east).unwrap(),
        "wire in line must pop and be replaced by piston head"
    );
    assert_eq!(
        world.get_block(stone_behind),
        builtin::STONE,
        "stone behind popped wire must not be pushed"
    );
}

#[test]
fn piston_retract_normal_leaves_block_sticky_pulls_and_skips_obsidian() {
    let registry = Registry::builtin();
    let mut world = make_chunk_grid(1);
    fill_floor(&mut world, &registry, 1, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    let east = u8::try_from(Direction::East.index()).unwrap();
    let normal_ret = builtin::piston_state(false, false, east).unwrap();
    let normal_ext = builtin::piston_state(false, true, east).unwrap();
    let sticky_ret = builtin::piston_state(true, false, east).unwrap();
    let sticky_ext = builtin::piston_state(true, true, east).unwrap();

    // 1. Normal piston extends then retracts -> leaves stone behind.
    let np = BlockPos::new(0, 1, 0);
    let nl = BlockPos::new(0, 1, -1);
    world.set_block(np, normal_ret, &registry).unwrap();
    world
        .set_block(BlockPos::new(1, 1, 0), builtin::STONE, &registry)
        .unwrap();
    world.set_block(nl, builtin::LEVER_ON, &registry).unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, nl));
    let (t1, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 20);
    assert_eq!(world.get_block(np), normal_ext);
    assert_eq!(world.get_block(BlockPos::new(2, 1, 0)), builtin::STONE);

    world.set_block(nl, builtin::LEVER_OFF, &registry).unwrap();
    queue.enqueue_all(t1, &engine.neighbor_changed(&registry, &world, nl));
    let (t2, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t1, 20);
    assert_eq!(world.get_block(np), normal_ret);
    assert_eq!(world.get_block(BlockPos::new(1, 1, 0)), builtin::AIR);
    assert_eq!(world.get_block(BlockPos::new(2, 1, 0)), builtin::STONE);

    // 2. Sticky piston extends then retracts -> pulls stone back to (1, 1, 4).
    let sp = BlockPos::new(0, 1, 4);
    let sl = BlockPos::new(0, 1, 3);
    world.set_block(sp, sticky_ret, &registry).unwrap();
    world
        .set_block(BlockPos::new(1, 1, 4), builtin::STONE, &registry)
        .unwrap();
    world.set_block(sl, builtin::LEVER_ON, &registry).unwrap();
    queue.enqueue_all(t2, &engine.neighbor_changed(&registry, &world, sl));
    let (t3, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t2, 20);
    assert_eq!(world.get_block(sp), sticky_ext);
    assert_eq!(world.get_block(BlockPos::new(2, 1, 4)), builtin::STONE);

    world.set_block(sl, builtin::LEVER_OFF, &registry).unwrap();
    queue.enqueue_all(t3, &engine.neighbor_changed(&registry, &world, sl));
    let (t4, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t3, 20);
    assert_eq!(world.get_block(sp), sticky_ret);
    assert_eq!(world.get_block(BlockPos::new(1, 1, 4)), builtin::STONE);
    assert_eq!(world.get_block(BlockPos::new(2, 1, 4)), builtin::AIR);

    // 3. Sticky piston extended with obsidian in front of head -> retracts without pulling obsidian.
    let op = BlockPos::new(0, 1, 8);
    let ol = BlockPos::new(0, 1, 7);
    world.set_block(op, sticky_ret, &registry).unwrap();
    world
        .set_block(BlockPos::new(2, 1, 8), builtin::OBSIDIAN, &registry)
        .unwrap();
    world.set_block(ol, builtin::LEVER_ON, &registry).unwrap();
    queue.enqueue_all(t4, &engine.neighbor_changed(&registry, &world, ol));
    let (t5, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t4, 20);
    assert_eq!(world.get_block(op), sticky_ext);

    world.set_block(ol, builtin::LEVER_OFF, &registry).unwrap();
    queue.enqueue_all(t5, &engine.neighbor_changed(&registry, &world, ol));
    run_until_idle(&mut engine, &mut world, &registry, &mut queue, t5, 20);
    assert_eq!(world.get_block(op), sticky_ret);
    assert_eq!(world.get_block(BlockPos::new(1, 1, 8)), builtin::AIR);
    assert_eq!(world.get_block(BlockPos::new(2, 1, 8)), builtin::OBSIDIAN);
}

#[test]
fn piston_strong_solid_power_depower_retract_and_head_cell_no_self_power() {
    let registry = Registry::builtin();
    let mut world = make_chunk_grid(1);
    fill_floor(&mut world, &registry, 1, 0);
    let mut engine = BehaviorEngine::new();
    let mut queue = TestScheduleQueue::default();

    let east = u8::try_from(Direction::East.index()).unwrap();
    let piston_ret = builtin::piston_state(false, false, east).unwrap();
    let piston_ext = builtin::piston_state(false, true, east).unwrap();

    // 1. Lever -> Stone (strong) -> Piston (extends, then retracts on lever OFF).
    let lever = BlockPos::new(0, 1, 0);
    let stone = BlockPos::new(1, 1, 0);
    let piston = BlockPos::new(2, 1, 0);
    world.set_block(stone, builtin::STONE, &registry).unwrap();
    world.set_block(piston, piston_ret, &registry).unwrap();
    let east_lever_on = builtin::lever_state(east, true);
    let east_lever_off = builtin::lever_state(east, false);
    world.set_block(lever, east_lever_on, &registry).unwrap();
    queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, lever));
    let (t1, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 20);
    assert_eq!(world.get_block(piston), piston_ext);

    world.set_block(lever, east_lever_off, &registry).unwrap();
    queue.enqueue_all(t1, &engine.neighbor_changed(&registry, &world, lever));
    let (t2, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t1, 20);
    assert_eq!(world.get_block(piston), piston_ret);

    // 2. Power arriving through piston's own head cell (pos + facing) must NOT power it.
    let p_front = BlockPos::new(0, 1, 5);
    let l_front = BlockPos::new(1, 1, 5); // directly in front (East = facing)
    world.set_block(p_front, piston_ret, &registry).unwrap();
    world
        .set_block(l_front, builtin::LEVER_ON, &registry)
        .unwrap();
    assert!(
        !is_piston_powered(&world, &registry, p_front, Direction::East),
        "power at head cell must not power piston"
    );
    queue.enqueue_all(t2, &engine.neighbor_changed(&registry, &world, l_front));
    let (t3, _) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t2, 20);
    assert_eq!(world.get_block(p_front), piston_ret);

    // 3. A retracted piston pushed by another piston keeps its exact state.
    let pusher = BlockPos::new(0, 1, 9);
    let pusher_lever = BlockPos::new(0, 1, 8);
    let north = u8::try_from(Direction::North.index()).unwrap();
    let payload_piston = builtin::piston_state(true, false, north).unwrap();
    world.set_block(pusher, piston_ret, &registry).unwrap();
    world
        .set_block(BlockPos::new(1, 1, 9), payload_piston, &registry)
        .unwrap();
    world
        .set_block(pusher_lever, builtin::LEVER_ON, &registry)
        .unwrap();
    queue.enqueue_all(
        t3,
        &engine.neighbor_changed(&registry, &world, pusher_lever),
    );
    run_until_idle(&mut engine, &mut world, &registry, &mut queue, t3, 20);
    assert_eq!(
        world.get_block(BlockPos::new(2, 1, 9)),
        payload_piston,
        "pushed retracted piston must retain its sticky/facing/retracted state"
    );
}

#[test]
fn r6b2_timing_priority_caps_helpers_and_extreme_coords() {
    const _: () = assert!(PRIORITY_FALLING < PRIORITY_REDSTONE);
    const _: () = assert!(PRIORITY_REDSTONE < PRIORITY_PISTON);
    const _: () = assert!(PRIORITY_PISTON < PRIORITY_FLUID);
    const _: () = assert!(MAX_TNT_EXPLOSION_EDITS <= 300);
    const _: () = assert!(MAX_TNT_EXPLOSION_SCHEDULES <= 512);

    assert_eq!(TNT_FUSE_TICKS, 80);
    assert_eq!(TNT_EXPLOSION_RADIUS, 4);
    assert_eq!(PISTON_TICK_DELAY, 2);
    assert_eq!(PISTON_PUSH_LIMIT, 12);
    assert_eq!(PRIORITY_PISTON, -4);
    assert_eq!(PRIORITY_TNT_EXPLOSION, 0);

    assert!(is_tnt(builtin::TNT));
    assert!(is_tnt_primed(builtin::TNT_PRIMED));
    assert_eq!(update_delay(builtin::TNT), Some(REDSTONE_TICK_DELAY));
    assert_eq!(update_priority(builtin::TNT), Some(PRIORITY_TNT_PRIME));
    assert_eq!(update_delay(builtin::TNT_PRIMED), None);
    assert_eq!(update_priority(builtin::TNT_PRIMED), None);

    let registry = Registry::builtin();
    assert!(!is_redstone_conductor(builtin::TNT_PRIMED, &registry));
    for facing in 0..6_u8 {
        assert!(direction_from_facing(facing).is_some());
        for sticky in [false, true] {
            for extended in [false, true] {
                let st = builtin::piston_state(sticky, extended, facing).unwrap();
                assert!(is_piston_base(st));
                assert!(!is_redstone_conductor(st, &registry));
                assert_eq!(update_delay(st), Some(PISTON_TICK_DELAY));
                assert_eq!(update_priority(st), Some(PRIORITY_PISTON));
            }
        }
        let hd = builtin::piston_head_state(facing).unwrap();
        assert!(is_piston_head(hd));
        assert!(!is_redstone_conductor(hd, &registry));
        assert_eq!(update_delay(hd), None);
        assert_eq!(update_priority(hd), None);
    }
    assert_eq!(direction_from_facing(6), None);

    // Worst-case 12-push edits and schedules stay strictly within documented caps.
    let mut world = make_chunk_grid(2);
    fill_floor(&mut world, &registry, 2, 0);
    let mut engine = BehaviorEngine::new();
    let east = u8::try_from(Direction::East.index()).unwrap();
    let p = BlockPos::new(0, 1, 0);
    world
        .set_block(
            p,
            builtin::piston_state(false, false, east).unwrap(),
            &registry,
        )
        .unwrap();
    world
        .set_block(BlockPos::new(0, 1, -1), builtin::LEVER_ON, &registry)
        .unwrap();
    for dx in 1..=12 {
        let blk = if dx % 2 == 0 {
            builtin::GRAVEL
        } else {
            builtin::SAND
        };
        world
            .set_block(BlockPos::new(dx, 1, 0), blk, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(dx, 1, 1), builtin::REDSTONE_WIRE_0, &registry)
            .unwrap();
    }
    let out = engine.scheduled_update(&mut world, &registry, p, 2);
    assert_eq!(out.edits.len(), 14);
    assert!(out.edits.len() <= MAX_PISTON_EDITS);
    assert!(out.schedule.len() <= MAX_PISTON_SCHEDULES);

    // Worst-case TNT explosion in solid stone: exact 257 edits <= 300, schedules <= 512.
    let center = BlockPos::new(0, 12, 0);
    for dy in -5..=5 {
        for dz in -5..=5 {
            for dx in -5..=5 {
                world
                    .set_block(
                        BlockPos::new(center.x + dx, center.y + dy, center.z + dz),
                        builtin::SAND,
                        &registry,
                    )
                    .unwrap();
            }
        }
    }
    world
        .set_block(center, builtin::TNT_PRIMED, &registry)
        .unwrap();
    let blast = engine.scheduled_update(&mut world, &registry, center, 80);
    assert_eq!(blast.edits.len(), MAX_TNT_EXPLOSION_EDITS);
    assert!(blast.schedule.len() <= MAX_TNT_EXPLOSION_SCHEDULES);

    // Extreme coordinates and Y bounds never panic.
    for extreme in [
        BlockPos::new(0, MIN_Y, 0),
        BlockPos::new(0, MAX_Y, 0),
        BlockPos::new(i32::MIN, 0, i32::MAX),
    ] {
        let _ = engine.scheduled_update(&mut world, &registry, extreme, 0);
    }
}

#[test]
fn tnt_and_piston_determinism_scripted_sequence_identical_edits_and_hash() {
    fn run_script() -> (Vec<(u64, BehaviorEdit)>, u64) {
        let registry = Registry::builtin();
        let mut world = make_chunk_grid(1);
        fill_floor(&mut world, &registry, 1, 0);
        let mut engine = BehaviorEngine::new();
        let mut queue = TestScheduleQueue::default();
        let mut all_edits = Vec::new();

        let east = u8::try_from(Direction::East.index()).unwrap();
        let sticky_ret = builtin::piston_state(true, false, east).unwrap();

        // Sticky piston pushes a TNT block into reach of a lit lever, priming it;
        // a second TNT sits inside the blast radius, with sand above and water beside.
        let piston = BlockPos::new(2, 2, 4);
        let p_lever = BlockPos::new(2, 2, 3);
        let tnt_start = BlockPos::new(3, 2, 4);
        let ignite_lever = BlockPos::new(5, 2, 4);
        let chain_tnt = BlockPos::new(4, 2, 7);
        let roof_sand = BlockPos::new(4, 6, 4);

        world
            .set_block(BlockPos::new(2, 1, 4), builtin::OBSIDIAN, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(3, 1, 4), builtin::STONE, &registry)
            .unwrap();
        world
            .set_block(BlockPos::new(4, 1, 4), builtin::STONE, &registry)
            .unwrap();
        world.set_block(piston, sticky_ret, &registry).unwrap();
        world.set_block(tnt_start, builtin::TNT, &registry).unwrap();
        world
            .set_block(ignite_lever, builtin::LEVER_ON, &registry)
            .unwrap();
        world.set_block(chain_tnt, builtin::TNT, &registry).unwrap();
        world
            .set_block(BlockPos::new(4, 5, 4), builtin::STONE, &registry)
            .unwrap();
        world
            .set_block(roof_sand, builtin::SAND, &registry)
            .unwrap();

        // Step 1: power piston -> pushes TNT to (4, 2, 4) adjacent to ignite_lever -> primes -> chain explodes!
        world
            .set_block(p_lever, builtin::LEVER_ON, &registry)
            .unwrap();
        queue.enqueue_all(0, &engine.neighbor_changed(&registry, &world, p_lever));
        let (t1, e1) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, 0, 200);
        all_edits.extend(e1);

        // Step 2: depower piston if still intact.
        if world.get_block(p_lever) == builtin::LEVER_ON {
            world
                .set_block(p_lever, builtin::LEVER_OFF, &registry)
                .unwrap();
            queue.enqueue_all(t1, &engine.neighbor_changed(&registry, &world, p_lever));
            let (_t2, e2) = run_until_idle(&mut engine, &mut world, &registry, &mut queue, t1, 50);
            all_edits.extend(e2);
        }

        (all_edits, world.world_hash())
    }

    let (edits_a, hash_a) = run_script();
    let (edits_b, hash_b) = run_script();
    assert!(edits_a.len() > 10);
    assert_eq!(edits_a, edits_b);
    assert_eq!(hash_a, hash_b);
}
