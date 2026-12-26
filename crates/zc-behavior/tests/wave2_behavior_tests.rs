//! Wave 2 behavior tests: analog redstone (repeater, comparator, observer,
//! button, pressure plates, lever/torch strong-power correction, target,
//! daylight detector, tripwire), doors/trapdoors/fence gates, rails signal &
//! geometry, copper oxidation, and slime/honey piston adhesion.

use zc_behavior::{BehaviorEngine, BehaviorOutcome, ScheduleRequest};
use zc_registry::{builtin, BlockStateId, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, Direction, World};

/// Minimal deterministic scheduler harness matching `redstone_tests.rs`.
struct Harness {
    world: World,
    registry: Registry,
    engine: BehaviorEngine,
    tick: u64,
    queue: Vec<(u64, i8, BlockPos)>,
}

impl Harness {
    fn new() -> Self {
        let registry = Registry::builtin();
        let mut world = World::new();
        for cz in -1..=2 {
            for cx in -1..=2 {
                let mut col = ChunkColumn::new();
                for lx in 0..16 {
                    for lz in 0..16 {
                        let _ = col.set_block(lx, 63, lz, builtin::STONE, &registry);
                    }
                }
                world.insert_chunk(ChunkPos::new(cx, cz), col);
            }
        }
        Self {
            world,
            registry,
            engine: BehaviorEngine::new(),
            tick: 0,
            queue: Vec::new(),
        }
    }

    fn set(&mut self, pos: BlockPos, id: BlockStateId) {
        let _ = self.world.set_block(pos, id, &self.registry);
    }

    fn place_and_notify(&mut self, pos: BlockPos, id: BlockStateId) {
        let _ = self.world.set_block(pos, id, &self.registry);
        let imm = self
            .engine
            .immediate_neighbor_update(&mut self.world, &self.registry, pos);
        self.enqueue(imm);
        let nb = self
            .engine
            .neighbor_changed(&self.registry, &self.world, pos);
        self.enqueue_reqs(nb);
    }

    fn enqueue(&mut self, outcome: BehaviorOutcome) {
        self.enqueue_reqs(outcome.schedule);
    }

    fn enqueue_reqs(&mut self, reqs: Vec<ScheduleRequest>) {
        for req in reqs {
            let due = self.tick + req.delay_ticks;
            let entry = (due, req.priority, req.pos);
            if !self.queue.contains(&entry) {
                self.queue.push(entry);
            }
        }
    }

    fn step_one_tick(&mut self) {
        self.tick += 1;
        let mut due = Vec::new();
        let mut keep = Vec::new();
        for item in self.queue.drain(..) {
            if item.0 <= self.tick {
                due.push(item);
            } else {
                keep.push(item);
            }
        }
        self.queue = keep;
        due.sort_by_key(|&(t, p, pos)| (t, p, pos.y, pos.z, pos.x));
        for (_, _, pos) in due {
            let out = self
                .engine
                .scheduled_update(&mut self.world, &self.registry, pos, self.tick);
            self.enqueue(out);
        }
    }

    fn run_ticks(&mut self, n: u64) {
        for _ in 0..n {
            self.step_one_tick();
        }
    }

    fn get(&self, pos: BlockPos) -> BlockStateId {
        self.world.get_block(pos)
    }
}

#[test]
fn lever_strong_attached_vs_weak_side_and_torch_strong_above_only() {
    let mut h = Harness::new();
    // Floor lever at (4, 64, 4) attached to stone below at (4, 63, 4).
    // Side stone at (5, 64, 4) should NOT be strongly powered by floor lever,
    // so wire at (6, 64, 4) stays unpowered!
    h.set(BlockPos::new(5, 64, 4), builtin::STONE);
    h.set(BlockPos::new(6, 64, 4), builtin::REDSTONE_WIRE_0);
    h.place_and_notify(
        BlockPos::new(4, 64, 4),
        builtin::lever_state(Direction::Down.index() as u8, true),
    );
    h.run_ticks(6);
    assert_eq!(
        builtin::redstone_wire_power(h.get(BlockPos::new(6, 64, 4))),
        Some(0)
    );

    // Wall lever at (4, 64, 4) attached to East stone at (5, 64, 4) DOES
    // strongly power (5, 64, 4), so wire at (6, 64, 4) gets power 15!
    h.place_and_notify(
        BlockPos::new(4, 64, 4),
        builtin::lever_state(Direction::East.index() as u8, true),
    );
    h.run_ticks(6);
    assert_eq!(
        builtin::redstone_wire_power(h.get(BlockPos::new(6, 64, 4))),
        Some(15)
    );

    // Torch at (10, 64, 4) strongly powers stone ABOVE at (10, 65, 4) -> wire at (11, 65, 4) = 15.
    h.set(BlockPos::new(10, 65, 4), builtin::STONE);
    h.set(BlockPos::new(11, 64, 4), builtin::STONE);
    h.set(BlockPos::new(11, 65, 4), builtin::REDSTONE_WIRE_0);
    h.place_and_notify(BlockPos::new(10, 64, 4), builtin::REDSTONE_TORCH);
    h.run_ticks(6);
    assert_eq!(
        builtin::redstone_wire_power(h.get(BlockPos::new(11, 65, 4))),
        Some(15)
    );

    // Separate torch at (10, 64, 10) does NOT strongly power stone BESIDE at (11, 64, 10),
    // so wire at (12, 64, 10) stays 0.
    h.set(BlockPos::new(11, 64, 10), builtin::STONE);
    h.set(BlockPos::new(12, 64, 10), builtin::REDSTONE_WIRE_0);
    h.place_and_notify(BlockPos::new(10, 64, 10), builtin::REDSTONE_TORCH);
    h.run_ticks(6);
    assert_eq!(
        builtin::redstone_wire_power(h.get(BlockPos::new(12, 64, 10))),
        Some(0)
    );
}

#[test]
fn repeater_delay_1_through_4_and_side_lock() {
    // Verify exact turn-on delay for delay=1 (2t) and delay=4 (8t), plus side lock.
    for (delay, expected_ticks) in [(1u8, 2u64), (2, 4), (3, 6), (4, 8)] {
        let mut h = Harness::new();
        let rep_pos = BlockPos::new(5, 64, 5);
        // Repeater facing East: rear is West (4, 64, 5), output is East (6, 64, 5).
        h.set(
            rep_pos,
            builtin::repeater_state(builtin::HorizontalFacing::East, delay, false, false),
        );
        h.set(BlockPos::new(6, 64, 5), builtin::REDSTONE_WIRE_0);
        h.place_and_notify(BlockPos::new(4, 64, 5), builtin::REDSTONE_BLOCK);

        // Before expected_ticks, repeater is still unpowered.
        h.run_ticks(expected_ticks - 1);
        assert_eq!(
            builtin::repeater_props(h.get(rep_pos)).map(|p| p.3),
            Some(false),
            "delay {delay} turned on too early"
        );
        // At expected_ticks, repeater turns on and boosts output wire to 15.
        h.run_ticks(1);
        assert_eq!(
            builtin::repeater_props(h.get(rep_pos)).map(|p| p.3),
            Some(true),
            "delay {delay} did not turn on at {expected_ticks} ticks"
        );
        h.run_ticks(2);
        assert_eq!(
            builtin::redstone_wire_power(h.get(BlockPos::new(6, 64, 5))),
            Some(15)
        );
    }

    // Side lock: a powered repeater facing South into the North side of our East-facing repeater
    // locks it in its current powered state even when the rear input is removed.
    let mut h = Harness::new();
    let rep_pos = BlockPos::new(5, 64, 5);
    let lock_pos = BlockPos::new(5, 64, 4);
    h.set(
        rep_pos,
        builtin::repeater_state(builtin::HorizontalFacing::East, 1, false, false),
    );
    h.place_and_notify(BlockPos::new(4, 64, 5), builtin::REDSTONE_BLOCK);
    h.run_ticks(4);
    assert_eq!(
        builtin::repeater_props(h.get(rep_pos)),
        Some((builtin::HorizontalFacing::East, 1, false, true))
    );

    // Engage side lock from North (facing South into rep_pos), powered by redstone block at (5,64,3).
    h.set(BlockPos::new(5, 64, 3), builtin::REDSTONE_BLOCK);
    h.place_and_notify(
        lock_pos,
        builtin::repeater_state(builtin::HorizontalFacing::South, 1, false, true),
    );
    h.run_ticks(4);
    assert_eq!(
        builtin::repeater_props(h.get(rep_pos)),
        Some((builtin::HorizontalFacing::East, 1, true, true))
    );

    // Remove rear source: locked repeater must stay powered!
    h.place_and_notify(BlockPos::new(4, 64, 5), BlockStateId::AIR);
    h.run_ticks(8);
    assert_eq!(
        builtin::repeater_props(h.get(rep_pos)),
        Some((builtin::HorizontalFacing::East, 1, true, true))
    );

    // Unlock: now repeater drops to unpowered.
    h.place_and_notify(lock_pos, BlockStateId::AIR);
    h.run_ticks(6);
    assert_eq!(
        builtin::repeater_props(h.get(rep_pos)),
        Some((builtin::HorizontalFacing::East, 1, false, false))
    );
}

#[test]
fn comparator_compare_and_subtract_modes() {
    let mut h = Harness::new();
    // Comparator at (8, 64, 5) facing East.
    // Rear input: target block at (7, 64, 5) with power 12.
    // Side input (from North, pointing South): comparator at (8, 64, 4) fed by target block at (8, 64, 3).
    h.set(BlockPos::new(7, 64, 5), builtin::target_state(12));
    h.set(BlockPos::new(8, 64, 3), builtin::target_state(7));
    h.place_and_notify(
        BlockPos::new(8, 64, 4),
        builtin::comparator_state(
            builtin::HorizontalFacing::South,
            builtin::ComparatorMode::Compare,
            7,
        ),
    );
    h.set(BlockPos::new(9, 64, 5), builtin::REDSTONE_WIRE_0);

    // Compare mode: rear 12 >= side 7 -> output 12.
    h.place_and_notify(
        BlockPos::new(8, 64, 5),
        builtin::comparator_state(
            builtin::HorizontalFacing::East,
            builtin::ComparatorMode::Compare,
            0,
        ),
    );
    h.run_ticks(6);
    assert_eq!(
        builtin::comparator_props(h.get(BlockPos::new(8, 64, 5))).map(|p| p.2),
        Some(12)
    );
    assert_eq!(
        builtin::redstone_wire_power(h.get(BlockPos::new(9, 64, 5))),
        Some(12)
    );

    // Compare mode: raise side to 14 (> rear 12) -> output 0.
    h.place_and_notify(BlockPos::new(8, 64, 3), builtin::target_state(14));
    h.run_ticks(8);
    assert_eq!(
        builtin::comparator_props(h.get(BlockPos::new(8, 64, 5))).map(|p| p.2),
        Some(0)
    );

    // Subtract mode: rear 12 - side 7 = 5.
    h.place_and_notify(BlockPos::new(8, 64, 3), builtin::target_state(7));
    h.place_and_notify(
        BlockPos::new(8, 64, 5),
        builtin::comparator_state(
            builtin::HorizontalFacing::East,
            builtin::ComparatorMode::Subtract,
            0,
        ),
    );
    h.run_ticks(8);
    assert_eq!(
        builtin::comparator_props(h.get(BlockPos::new(8, 64, 5))).map(|p| p.2),
        Some(5)
    );
    assert_eq!(
        builtin::redstone_wire_power(h.get(BlockPos::new(9, 64, 5))),
        Some(5)
    );
}

#[test]
fn observer_detects_watched_face_with_2_tick_delay_and_2_tick_pulse() {
    let mut h = Harness::new();
    let obs_pos = BlockPos::new(5, 64, 5);
    // Observer watching East (dir=East), emits pulse out back (West = (4, 64, 5)).
    h.set(
        obs_pos,
        builtin::observer_state(Direction::East.index() as u8, false),
    );
    h.set(BlockPos::new(4, 64, 5), builtin::REDSTONE_WIRE_0);

    // Change block at watched East face (6, 64, 5).
    h.place_and_notify(BlockPos::new(6, 64, 5), builtin::STONE);

    // Tick 1: still off.
    h.run_ticks(1);
    assert_eq!(
        builtin::observer_props(h.get(obs_pos)),
        Some((Direction::East.index() as u8, false))
    );

    // Tick 2: pulse ON!
    h.run_ticks(1);
    assert_eq!(
        builtin::observer_props(h.get(obs_pos)),
        Some((Direction::East.index() as u8, true))
    );

    // Tick 3: still ON (2-tick pulse width) and wire behind is powered 15.
    h.run_ticks(1);
    assert_eq!(
        builtin::observer_props(h.get(obs_pos)),
        Some((Direction::East.index() as u8, true))
    );
    assert_eq!(
        builtin::redstone_wire_power(h.get(BlockPos::new(4, 64, 5))),
        Some(15)
    );

    // Tick 4: pulse OFF!
    h.run_ticks(1);
    assert_eq!(
        builtin::observer_props(h.get(obs_pos)),
        Some((Direction::East.index() as u8, false))
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn buttons_pressure_plates_target_daylight_and_tripwire() {
    let mut h = Harness::new();

    // Wood button (family 0 = oak): 30-tick pulse.
    let wood_btn = BlockPos::new(2, 64, 2);
    h.set(wood_btn, builtin::OAK_BUTTON);
    let out = h.engine.press_button(&mut h.world, &h.registry, wood_btn);
    h.enqueue(out);
    assert_eq!(
        builtin::button_props(h.get(wood_btn)).map(|b| b.2),
        Some(true)
    );
    h.run_ticks(29);
    assert_eq!(
        builtin::button_props(h.get(wood_btn)).map(|b| b.2),
        Some(true)
    );
    h.run_ticks(1);
    assert_eq!(
        builtin::button_props(h.get(wood_btn)).map(|b| b.2),
        Some(false)
    );

    // Stone button: 20-tick pulse.
    let stone_btn = BlockPos::new(4, 64, 2);
    h.set(stone_btn, builtin::STONE_BUTTON);
    let out = h.engine.press_button(&mut h.world, &h.registry, stone_btn);
    h.enqueue(out);
    assert_eq!(
        builtin::button_props(h.get(stone_btn)).map(|b| b.2),
        Some(true)
    );
    h.run_ticks(19);
    assert_eq!(
        builtin::button_props(h.get(stone_btn)).map(|b| b.2),
        Some(true)
    );
    h.run_ticks(1);
    assert_eq!(
        builtin::button_props(h.get(stone_btn)).map(|b| b.2),
        Some(false)
    );

    // Pressure plates: wood (any entity), stone (living only), light weighted (count), heavy weighted (ceil/10).
    let wood_p = BlockPos::new(2, 64, 5);
    let stone_p = BlockPos::new(4, 64, 5);
    let gold_p = BlockPos::new(6, 64, 5);
    let iron_p = BlockPos::new(8, 64, 5);
    h.set(wood_p, builtin::OAK_PRESSURE_PLATE);
    h.set(stone_p, builtin::STONE_PRESSURE_PLATE);
    h.set(gold_p, builtin::LIGHT_WEIGHTED_PRESSURE_PLATE);
    h.set(iron_p, builtin::HEAVY_WEIGHTED_PRESSURE_PLATE);

    let o = h
        .engine
        .update_pressure_plate(&mut h.world, &h.registry, wood_p, 1, false);
    h.enqueue(o);
    let o = h
        .engine
        .update_pressure_plate(&mut h.world, &h.registry, stone_p, 3, false);
    h.enqueue(o);
    let o = h
        .engine
        .update_pressure_plate(&mut h.world, &h.registry, gold_p, 7, false);
    h.enqueue(o);
    let o = h
        .engine
        .update_pressure_plate(&mut h.world, &h.registry, iron_p, 25, true);
    h.enqueue(o);
    assert_eq!(
        builtin::pressure_plate_props(h.get(wood_p)).map(|p| p.2),
        Some(15)
    );
    assert_eq!(
        builtin::pressure_plate_props(h.get(stone_p)).map(|p| p.2),
        Some(0)
    );
    assert_eq!(
        builtin::pressure_plate_props(h.get(gold_p)).map(|p| p.2),
        Some(7)
    );
    assert_eq!(
        builtin::pressure_plate_props(h.get(iron_p)).map(|p| p.2),
        Some(3)
    );

    // Stone plate activates for living entity, then releases after 20 ticks when empty.
    let o = h
        .engine
        .update_pressure_plate(&mut h.world, &h.registry, stone_p, 1, true);
    h.enqueue(o);
    assert_eq!(
        builtin::pressure_plate_props(h.get(stone_p)).map(|p| p.2),
        Some(15)
    );
    let o = h
        .engine
        .update_pressure_plate(&mut h.world, &h.registry, stone_p, 0, false);
    h.enqueue(o);
    h.run_ticks(20);
    assert_eq!(
        builtin::pressure_plate_props(h.get(stone_p)).map(|p| p.2),
        Some(0)
    );

    // Target block: arrow holds 20 ticks with analog strength 11.
    let tgt = BlockPos::new(10, 64, 2);
    h.set(tgt, builtin::TARGET);
    let o = h
        .engine
        .trigger_target(&mut h.world, &h.registry, tgt, 11, true);
    h.enqueue(o);
    assert_eq!(builtin::target_power(h.get(tgt)), Some(11));
    h.run_ticks(19);
    assert_eq!(builtin::target_power(h.get(tgt)), Some(11));
    h.run_ticks(1);
    assert_eq!(builtin::target_power(h.get(tgt)), Some(0));

    // Daylight detector: normal vs inverted with sky light 15 and sky_darkening 4 -> normal=11, inverted=4.
    let dl = BlockPos::new(12, 64, 2);
    h.set(dl, builtin::DAYLIGHT_DETECTOR);
    let _ = h.world.set_sky_light(dl, 15);
    let o = h
        .engine
        .update_daylight_detector(&mut h.world, &h.registry, dl, 4);
    h.enqueue(o);
    assert_eq!(
        builtin::daylight_detector_props(h.get(dl)),
        Some((false, 11))
    );
    h.set(dl, builtin::daylight_detector_state(true, 0));
    let o = h
        .engine
        .update_daylight_detector(&mut h.world, &h.registry, dl, 4);
    h.enqueue(o);
    assert_eq!(builtin::daylight_detector_props(h.get(dl)), Some((true, 4)));

    // Tripwire hook pair across 3 tripwire blocks: attach & trigger 10-tick pulse.
    h.set(BlockPos::new(1, 64, 10), builtin::STONE);
    h.set(BlockPos::new(7, 64, 10), builtin::STONE);
    h.set(
        BlockPos::new(2, 64, 10),
        builtin::tripwire_hook_state(builtin::HorizontalFacing::East, false, false),
    );
    h.set(
        BlockPos::new(6, 64, 10),
        builtin::tripwire_hook_state(builtin::HorizontalFacing::West, false, false),
    );
    for x in 3..=5 {
        h.place_and_notify(BlockPos::new(x, 64, 10), builtin::TRIPWIRE);
    }
    assert_eq!(
        builtin::tripwire_hook_props(h.get(BlockPos::new(2, 64, 10))),
        Some((builtin::HorizontalFacing::East, true, false))
    );
    assert_eq!(
        builtin::tripwire_hook_props(h.get(BlockPos::new(6, 64, 10))),
        Some((builtin::HorizontalFacing::West, true, false))
    );
    let o = h
        .engine
        .trigger_tripwire(&mut h.world, &h.registry, BlockPos::new(4, 64, 10));
    h.enqueue(o);
    assert_eq!(
        builtin::tripwire_hook_props(h.get(BlockPos::new(2, 64, 10))).map(|p| p.2),
        Some(true)
    );
    assert_eq!(
        builtin::tripwire_hook_props(h.get(BlockPos::new(6, 64, 10))).map(|p| p.2),
        Some(true)
    );
    h.run_ticks(10);
    assert_eq!(
        builtin::tripwire_hook_props(h.get(BlockPos::new(2, 64, 10))).map(|p| p.2),
        Some(false)
    );
}

#[test]
fn doors_trapdoors_fence_gates_redstone_and_double_door_sync() {
    let mut h = Harness::new();

    // Place a double oak door facing North at x=5 (left hinge) and x=6 (right hinge).
    let left_low = builtin::door_state(builtin::DoorProps {
        family: 0,
        facing: builtin::HorizontalFacing::North,
        half: builtin::DoorHalf::Lower,
        hinge: builtin::DoorHinge::Left,
        open: false,
        powered: false,
    })
    .unwrap();
    let left_up = builtin::door_state(builtin::DoorProps {
        half: builtin::DoorHalf::Upper,
        ..builtin::door_props(left_low).unwrap()
    })
    .unwrap();
    let right_low = builtin::door_state(builtin::DoorProps {
        family: 0,
        facing: builtin::HorizontalFacing::North,
        half: builtin::DoorHalf::Lower,
        hinge: builtin::DoorHinge::Right,
        open: false,
        powered: false,
    })
    .unwrap();
    let right_up = builtin::door_state(builtin::DoorProps {
        half: builtin::DoorHalf::Upper,
        ..builtin::door_props(right_low).unwrap()
    })
    .unwrap();
    h.set(BlockPos::new(5, 64, 5), left_low);
    h.set(BlockPos::new(5, 65, 5), left_up);
    h.set(BlockPos::new(6, 64, 5), right_low);
    h.set(BlockPos::new(6, 65, 5), right_up);

    // Power the left door with a redstone block at (4, 64, 5) -> both halves AND double partner open!
    h.place_and_notify(BlockPos::new(4, 64, 5), builtin::REDSTONE_BLOCK);
    assert!(
        builtin::door_props(h.get(BlockPos::new(5, 64, 5)))
            .unwrap()
            .open
    );
    assert!(
        builtin::door_props(h.get(BlockPos::new(5, 65, 5)))
            .unwrap()
            .open
    );
    assert!(
        builtin::door_props(h.get(BlockPos::new(6, 64, 5)))
            .unwrap()
            .open
    );
    assert!(
        builtin::door_props(h.get(BlockPos::new(6, 65, 5)))
            .unwrap()
            .open
    );

    // Break upper half of right door -> lower half pops to air on neighbor update!
    h.place_and_notify(BlockPos::new(6, 65, 5), BlockStateId::AIR);
    assert_eq!(h.get(BlockPos::new(6, 64, 5)), BlockStateId::AIR);

    // Trapdoor & fence gate open on redstone power and close on depower.
    let td_pos = BlockPos::new(10, 64, 5);
    let fg_pos = BlockPos::new(12, 64, 5);
    h.set(td_pos, builtin::IRON_TRAPDOOR);
    h.set(fg_pos, builtin::OAK_FENCE_GATE);
    h.place_and_notify(BlockPos::new(11, 64, 5), builtin::REDSTONE_BLOCK);
    assert!(builtin::trapdoor_props(h.get(td_pos)).unwrap().open);
    assert!(builtin::fence_gate_props(h.get(fg_pos)).unwrap().open);
    h.place_and_notify(BlockPos::new(11, 64, 5), BlockStateId::AIR);
    assert!(!builtin::trapdoor_props(h.get(td_pos)).unwrap().open);
    assert!(!builtin::fence_gate_props(h.get(fg_pos)).unwrap().open);
}

#[test]
fn rails_geometry_curves_slopes_and_8_block_powered_propagation() {
    let mut h = Harness::new();

    // Curve on plain rail: North + East neighbors -> NorthEast curve.
    h.set(BlockPos::new(5, 64, 4), builtin::RAIL);
    h.set(BlockPos::new(6, 64, 5), builtin::RAIL);
    h.place_and_notify(BlockPos::new(5, 64, 5), builtin::RAIL);
    assert_eq!(
        builtin::rail_props(h.get(BlockPos::new(5, 64, 5))),
        Some((
            builtin::RailKind::Regular,
            builtin::RailShape::NorthEast,
            false
        ))
    );

    // Ascending slope: rail at (10, 64, 5) with rail up-East at (11, 65, 5).
    h.set(BlockPos::new(11, 64, 5), builtin::STONE);
    h.set(BlockPos::new(11, 65, 5), builtin::RAIL);
    h.place_and_notify(BlockPos::new(10, 64, 5), builtin::RAIL);
    assert_eq!(
        builtin::rail_props(h.get(BlockPos::new(10, 64, 5))).map(|r| r.1),
        Some(builtin::RailShape::AscendingEast)
    );

    // Powered rail 8-block propagation: 10 powered rails along +X, redstone block beside x=0.
    // Rails x=0..=8 (9 rails total: distance 0..=8) are powered; x=9 (distance 9) stays unpowered!
    for x in 0..10 {
        h.set(
            BlockPos::new(x, 64, 12),
            builtin::rail_state(
                builtin::RailKind::Powered,
                builtin::RailShape::EastWest,
                false,
            )
            .unwrap(),
        );
    }
    h.place_and_notify(BlockPos::new(0, 64, 11), builtin::REDSTONE_BLOCK);
    for x in 0..=8 {
        assert_eq!(
            builtin::rail_props(h.get(BlockPos::new(x, 64, 12))).map(|r| r.2),
            Some(true),
            "powered rail at distance {x} should be powered"
        );
    }
    assert_eq!(
        builtin::rail_props(h.get(BlockPos::new(9, 64, 12))).map(|r| r.2),
        Some(false),
        "powered rail at distance 9 must NOT be powered"
    );

    // Detector rail outputs signal when occupied and powers adjacent wire.
    let dr = BlockPos::new(2, 64, 14);
    let w = BlockPos::new(3, 64, 14);
    h.set(dr, builtin::DETECTOR_RAIL);
    h.set(w, builtin::REDSTONE_WIRE_0);
    let o = h
        .engine
        .set_detector_rail_powered(&mut h.world, &h.registry, dr, true);
    h.enqueue(o);
    h.run_ticks(2);
    assert_eq!(builtin::redstone_wire_power(h.get(w)), Some(15));
}

#[test]
fn copper_random_tick_oxidation_and_wax_protection() {
    let mut h = Harness::new();
    let cu = BlockPos::new(4, 64, 4);
    let waxed = BlockPos::new(12, 64, 4);
    h.set(cu, builtin::COPPER_BLOCK);
    h.set(waxed, builtin::WAXED_COPPER_BLOCK);

    // Drive deterministic random ticks until unwaxed copper oxidizes at least one stage.
    let mut oxidized = false;
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut rng = |bound: u64| -> u64 {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) % bound.max(1)
    };
    for _ in 0..400 {
        let _ = h
            .engine
            .random_tick(&mut h.world, &h.registry, cu, 0, &mut rng);
        if h.get(cu) == builtin::EXPOSED_COPPER {
            oxidized = true;
            break;
        }
    }
    assert!(oxidized, "unwaxed copper must oxidize under random ticks");

    // Waxed copper never oxidizes across 500 random ticks.
    for _ in 0..500 {
        let _ = h
            .engine
            .random_tick(&mut h.world, &h.registry, waxed, 0, &mut rng);
        assert_eq!(h.get(waxed), builtin::WAXED_COPPER_BLOCK);
    }
}

#[test]
fn slime_and_honey_piston_adhesion_and_mutual_non_stick() {
    let mut h = Harness::new();

    // Sticky piston at (2, 64, 5) facing East pushes a slime block at (3, 64, 5)
    // which drags an adjacent stone block at (3, 65, 5) AND a stone block at (3, 64, 6),
    // while a honey block at (3, 64, 4) does NOT stick to slime!
    h.set(
        BlockPos::new(2, 66, 5),
        builtin::piston_state(true, false, Direction::East.index() as u8).unwrap(),
    );
    h.set(BlockPos::new(3, 66, 5), builtin::SLIME_BLOCK);
    h.set(BlockPos::new(3, 67, 5), builtin::STONE);
    h.set(BlockPos::new(3, 66, 4), builtin::HONEY_BLOCK);

    // Power piston from West (1, 66, 5).
    h.place_and_notify(BlockPos::new(1, 66, 5), builtin::REDSTONE_BLOCK);
    h.run_ticks(4);

    // Slime + stone above moved +1 East to x=4; honey stayed at x=3!
    assert_eq!(h.get(BlockPos::new(4, 66, 5)), builtin::SLIME_BLOCK);
    assert_eq!(h.get(BlockPos::new(4, 67, 5)), builtin::STONE);
    assert_eq!(h.get(BlockPos::new(3, 66, 4)), builtin::HONEY_BLOCK);

    // Retract sticky piston: pulls slime AND stone above back to x=3!
    h.place_and_notify(BlockPos::new(1, 66, 5), BlockStateId::AIR);
    h.run_ticks(4);
    assert_eq!(h.get(BlockPos::new(3, 66, 5)), builtin::SLIME_BLOCK);
    assert_eq!(h.get(BlockPos::new(3, 67, 5)), builtin::STONE);
}
