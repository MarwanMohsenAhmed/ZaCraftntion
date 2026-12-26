//! Wave 6 final god systems: spawner & trial spawner state machines, per-player vault,
//! command block conditional/always-active chain evaluator, structure/jigsaw/test stubs,
//! creaking heart day/night, dried ghast & sniffer egg hatch timers, moving piston render
//! state, and infested stone silk-touch vs silverfish stub.

use zc_registry::{builtin, BlockStateId, Registry};
use zc_world::{BlockPos, Direction, World};

use crate::{
    command_block::is_command_block_powered, commit_edit, is_loaded_in_bounds,
    piston::direction_from_facing, BehaviorOutcome,
};

// ---------------------------------------------------------------------------
// 1. Monster Spawner
// ---------------------------------------------------------------------------

/// Deterministic runtime state for a `spawner` block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpawnerState {
    /// Mob identifier spawned (e.g. `"zc:zombie"`).
    pub mob_key: String,
    /// Remaining ticks until next spawn wave.
    pub delay_ticks: u16,
    /// Minimum reset delay (`200` ticks = 10s).
    pub min_delay: u16,
    /// Maximum reset delay (`800` ticks = 40s).
    pub max_delay: u16,
    /// Mobs attempted per wave (`4`).
    pub spawn_count: u8,
    /// Nearby cap of the same mob before pausing (`6`).
    pub max_nearby: u8,
}

impl Default for SpawnerState {
    fn default() -> Self {
        Self {
            mob_key: "zc:zombie".to_owned(),
            delay_ticks: 20,
            min_delay: 200,
            max_delay: 800,
            spawn_count: 4,
            max_nearby: 6,
        }
    }
}

/// Advances a `SPAWNER` by 1 tick when a player is within 16 blocks (`player_dist_sq <= 256.0`),
/// returning the list of `(mob_key, spawn_pos)` requests when the timer fires.
pub fn tick_spawner(
    world: &World,
    pos: BlockPos,
    state: &mut SpawnerState,
    player_dist_sq: f64,
    nearby_same_mob: u8,
    next_bounded: &mut dyn FnMut(u64) -> u64,
) -> Vec<(String, BlockPos)> {
    if !is_loaded_in_bounds(world, pos)
        || world.get_block(pos) != builtin::SPAWNER
        || player_dist_sq > 256.0
    {
        return Vec::new();
    }
    if state.delay_ticks > 0 {
        state.delay_ticks -= 1;
        return Vec::new();
    }
    let span = u64::from(state.max_delay.saturating_sub(state.min_delay).max(1));
    state.delay_ticks = state.min_delay.saturating_add(next_bounded(span) as u16);

    if nearby_same_mob >= state.max_nearby {
        return Vec::new();
    }
    let allowed =
        usize::from(state.max_nearby - nearby_same_mob).min(usize::from(state.spawn_count));
    let mut spawns = Vec::with_capacity(allowed);
    for _ in 0..allowed {
        let dx = (next_bounded(9) as i32) - 4;
        let dz = (next_bounded(9) as i32) - 4;
        let cand = BlockPos::new(pos.x + dx, pos.y, pos.z + dz);
        if is_loaded_in_bounds(world, cand) && world.get_block(cand).is_air() {
            spawns.push((state.mob_key.clone(), cand));
        }
    }
    spawns
}

// ---------------------------------------------------------------------------
// 2. Trial Spawner
// ---------------------------------------------------------------------------

/// Lifecycle phase of a `trial_spawner`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TrialSpawnerPhase {
    /// Waiting for a player within 14 blocks.
    Inactive,
    /// Spawning and tracking active wave mobs.
    Active,
    /// Wave cleared; ejecting trial key / loot.
    Ejecting,
    /// 30-minute cooldown before re-arming.
    Cooldown,
}

/// Deterministic runtime state for a `trial_spawner`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrialSpawnerState {
    /// Current phase.
    pub phase: TrialSpawnerPhase,
    /// Whether triggered under Bad Omen (ominous trial).
    pub ominous: bool,
    /// Mob key spawned in this trial (`"zc:breeze"` by default).
    pub mob_key: String,
    /// Remaining mobs to defeat in current wave.
    pub mobs_remaining: u8,
    /// Remaining cooldown ticks.
    pub cooldown_ticks: u32,
}

impl Default for TrialSpawnerState {
    fn default() -> Self {
        Self {
            phase: TrialSpawnerPhase::Inactive,
            ominous: false,
            mob_key: "zc:breeze".to_owned(),
            mobs_remaining: 0,
            cooldown_ticks: 0,
        }
    }
}

/// Advances a `trial_spawner` state machine, updating its world block state and returning
/// any ejected reward item key when a wave completes.
pub fn tick_trial_spawner(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: &mut TrialSpawnerState,
    player_nearby: bool,
    mobs_defeated_this_tick: u8,
    outcome: &mut BehaviorOutcome,
) -> Option<&'static str> {
    if !is_loaded_in_bounds(world, pos) {
        return None;
    }
    match state.phase {
        TrialSpawnerPhase::Inactive => {
            if player_nearby {
                state.phase = TrialSpawnerPhase::Active;
                state.mobs_remaining = if state.ominous { 6 } else { 4 };
                let next = if state.ominous {
                    builtin::TRIAL_SPAWNER_OMINOUS_ACTIVE
                } else {
                    builtin::TRIAL_SPAWNER_ACTIVE
                };
                let _ = commit_edit(world, registry, pos, next, outcome);
            }
            None
        }
        TrialSpawnerPhase::Active => {
            state.mobs_remaining = state.mobs_remaining.saturating_sub(mobs_defeated_this_tick);
            if state.mobs_remaining == 0 {
                state.phase = TrialSpawnerPhase::Ejecting;
                let _ = commit_edit(
                    world,
                    registry,
                    pos,
                    builtin::TRIAL_SPAWNER_EJECTING,
                    outcome,
                );
            }
            None
        }
        TrialSpawnerPhase::Ejecting => {
            state.phase = TrialSpawnerPhase::Cooldown;
            state.cooldown_ticks = 36_000;
            let _ = commit_edit(
                world,
                registry,
                pos,
                builtin::TRIAL_SPAWNER_COOLDOWN,
                outcome,
            );
            Some(if state.ominous {
                "zc:ominous_trial_key"
            } else {
                "zc:trial_key"
            })
        }
        TrialSpawnerPhase::Cooldown => {
            state.cooldown_ticks = state.cooldown_ticks.saturating_sub(1);
            if state.cooldown_ticks == 0 {
                state.phase = TrialSpawnerPhase::Inactive;
                let _ = commit_edit(world, registry, pos, builtin::TRIAL_SPAWNER, outcome);
            }
            None
        }
    }
}

// ---------------------------------------------------------------------------
// 3. Vault (Per-Player Single Claim)
// ---------------------------------------------------------------------------

/// Per-position state for a `vault` block enforcing single reward per player.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VaultState {
    /// Whether this is an ominous vault (requires ominous trial key, can yield `heavy_core`).
    pub ominous: bool,
    /// Player IDs that have already unlocked this vault.
    pub rewarded_players: Vec<String>,
}

/// Attempts to unlock a `VAULT` at `pos` for `player_id` using a normal or ominous trial key.
/// Returns `Some(loot_key)` on first unlock per player and updates the vault block state.
pub fn try_unlock_vault(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: &mut VaultState,
    player_id: &str,
    key_is_ominous: bool,
    outcome: &mut BehaviorOutcome,
) -> Option<&'static str> {
    if !is_loaded_in_bounds(world, pos) {
        return None;
    }
    if state.ominous != key_is_ominous {
        return None;
    }
    if state.rewarded_players.iter().any(|p| p == player_id) {
        return None;
    }
    state.rewarded_players.push(player_id.to_owned());
    let next = if state.ominous {
        builtin::VAULT_OMINOUS_ACTIVE
    } else {
        builtin::VAULT_EJECTING
    };
    let _ = commit_edit(world, registry, pos, next, outcome);
    Some(if state.ominous {
        "zc:heavy_core"
    } else {
        "zc:emerald"
    })
}

// ---------------------------------------------------------------------------
// 4. Command Block Modes & Conditional Chain Evaluator
// ---------------------------------------------------------------------------

/// Metadata flags for a command block (`impulse`, `chain`, or `repeat`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandBlockMeta {
    /// If `true`, executes only when the preceding command block in the chain succeeded.
    pub conditional: bool,
    /// If `true`, does not require redstone power to execute.
    pub always_active: bool,
}

/// Walks a contiguous line of `CHAIN` command blocks starting after `origin` along its `facing`,
/// returning the ordered list of chain block positions eligible to execute given `prev_succeeded`
/// and each block's [`CommandBlockMeta`].
pub fn evaluate_command_block_chain(
    world: &World,
    registry: &Registry,
    origin: BlockPos,
    mut prev_succeeded: bool,
    mut meta_for: impl FnMut(BlockPos) -> CommandBlockMeta,
    mut execute_fn: impl FnMut(BlockPos) -> bool,
) -> Vec<BlockPos> {
    let mut executed = Vec::new();
    let Some(mut cur_dir) =
        builtin::command_block_facing(world.get_block(origin)).and_then(direction_from_facing)
    else {
        return executed;
    };
    let mut cur = origin;
    for _ in 0..64 {
        let Some(next) = cur.checked_offset(cur_dir) else {
            break;
        };
        if !is_loaded_in_bounds(world, next) {
            break;
        }
        let st = world.get_block(next);
        if builtin::command_block_kind(st) != Some(crate::COMMAND_BLOCK_KIND_CHAIN) {
            break;
        }
        let meta = meta_for(next);
        let powered = meta.always_active || is_command_block_powered(world, registry, next);
        let cond_ok = !meta.conditional || prev_succeeded;
        if powered && cond_ok {
            prev_succeeded = execute_fn(next);
            executed.push(next);
        } else {
            prev_succeeded = false;
        }
        cur = next;
        let Some(next_dir) = builtin::command_block_facing(st).and_then(direction_from_facing)
        else {
            break;
        };
        cur_dir = next_dir;
    }
    executed
}

// ---------------------------------------------------------------------------
// 5. Structure Block, Structure Void, Jigsaw, Test Block, Test Instance Block
// ---------------------------------------------------------------------------

/// Captured structure palette entry relative to capture origin.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct StructureCell {
    /// Relative offset `(dx, dy, dz)`.
    pub offset: (i32, i32, i32),
    /// Captured block state.
    pub state: BlockStateId,
}

/// Captures a `size = (sx, sy, sz)` region starting at `origin`, omitting `STRUCTURE_VOID` cells.
#[must_use]
pub fn structure_capture_region(
    world: &World,
    origin: BlockPos,
    size: (i32, i32, i32),
) -> Vec<StructureCell> {
    let mut cells = Vec::new();
    for dy in 0..size.1.clamp(0, 48) {
        for dz in 0..size.2.clamp(0, 48) {
            for dx in 0..size.0.clamp(0, 48) {
                let p = BlockPos::new(origin.x + dx, origin.y + dy, origin.z + dz);
                if !is_loaded_in_bounds(world, p) {
                    continue;
                }
                let st = world.get_block(p);
                if st == builtin::STRUCTURE_VOID {
                    continue;
                }
                cells.push(StructureCell {
                    offset: (dx, dy, dz),
                    state: st,
                });
            }
        }
    }
    cells
}

/// Pastes captured [`StructureCell`]s at `origin`, skipping `STRUCTURE_VOID` so existing blocks survive.
pub fn structure_paste_region(
    world: &mut World,
    registry: &Registry,
    origin: BlockPos,
    cells: &[StructureCell],
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    for c in cells {
        if c.state == builtin::STRUCTURE_VOID {
            continue;
        }
        let target = BlockPos::new(
            origin.x + c.offset.0,
            origin.y + c.offset.1,
            origin.z + c.offset.2,
        );
        let _ = commit_edit(world, registry, target, c.state, &mut outcome);
    }
    outcome
}

/// Jigsaw block connection data stub.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JigsawMeta {
    /// Target structure pool key (e.g. `"zc:village/houses"`).
    pub target_pool: String,
    /// Local joint name.
    pub name: String,
    /// Target joint name to match.
    pub target: String,
    /// Final replacement state once assembled.
    pub final_state: BlockStateId,
}

/// Resolves the neighbor attachment cell for a `JIGSAW` block facing `dir`.
#[must_use]
pub fn jigsaw_attachment_pos(world: &World, pos: BlockPos, dir: Direction) -> Option<BlockPos> {
    if !is_loaded_in_bounds(world, pos) || world.get_block(pos) != builtin::JIGSAW {
        return None;
    }
    pos.checked_offset(dir)
        .filter(|&p| is_loaded_in_bounds(world, p))
}

/// `GameTest` mode for `test_block`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TestBlockMode {
    /// Starts the test on redstone pulse.
    Start,
    /// Logs a message.
    Log,
    /// Marks the test failed.
    Fail,
    /// Marks the test passed.
    Accept,
}

/// Result of running a `test_instance_block` stub.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestInstanceResult {
    /// Test identifier.
    pub test_name: String,
    /// Whether the test passed.
    pub passed: bool,
    /// Diagnostic message.
    pub message: String,
}

/// Evaluates a `test_instance_block` at `pos` against an expected marker block at `check_pos`.
#[must_use]
pub fn run_test_instance_stub(
    world: &World,
    pos: BlockPos,
    test_name: &str,
    check_pos: BlockPos,
    expected: BlockStateId,
) -> TestInstanceResult {
    if !is_loaded_in_bounds(world, pos) || world.get_block(pos) != builtin::TEST_INSTANCE_BLOCK {
        return TestInstanceResult {
            test_name: test_name.to_owned(),
            passed: false,
            message: "test_instance_block missing".to_owned(),
        };
    }
    let actual = if is_loaded_in_bounds(world, check_pos) {
        world.get_block(check_pos)
    } else {
        builtin::AIR
    };
    let passed = actual == expected;
    TestInstanceResult {
        test_name: test_name.to_owned(),
        passed,
        message: if passed {
            "passed".to_owned()
        } else {
            format!("expected {expected:?}, got {actual:?}")
        },
    }
}

// ---------------------------------------------------------------------------
// 6. Creaking Heart (Pale Oak Sandwich + Day/Night)
// ---------------------------------------------------------------------------

/// Returns `true` if `pos` is sandwiched between two `PALE_OAK_LOG` blocks along Y, X, or Z.
#[must_use]
pub fn is_creaking_heart_aligned(world: &World, pos: BlockPos) -> bool {
    const AXES: [(Direction, Direction); 3] = [
        (Direction::Up, Direction::Down),
        (Direction::East, Direction::West),
        (Direction::North, Direction::South),
    ];
    AXES.iter().any(|&(a, b)| {
        let ok_a = pos
            .checked_offset(a)
            .filter(|&p| is_loaded_in_bounds(world, p))
            .is_some_and(|p| world.get_block(p) == builtin::PALE_OAK_LOG);
        let ok_b = pos
            .checked_offset(b)
            .filter(|&p| is_loaded_in_bounds(world, p))
            .is_some_and(|p| world.get_block(p) == builtin::PALE_OAK_LOG);
        ok_a && ok_b
    })
}

/// Updates a `creaking_heart` block state based on pale-oak log alignment and `is_night`.
/// Returns `true` if the heart is now `CREAKING_HEART_AWAKE` (creaking summon stub).
pub fn update_creaking_heart(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    is_night: bool,
    outcome: &mut BehaviorOutcome,
) -> bool {
    if !is_loaded_in_bounds(world, pos) {
        return false;
    }
    let cur = world.get_block(pos);
    if !matches!(
        cur,
        builtin::CREAKING_HEART | builtin::CREAKING_HEART_AWAKE | builtin::CREAKING_HEART_DORMANT
    ) {
        return false;
    }
    let desired = if !is_creaking_heart_aligned(world, pos) {
        builtin::CREAKING_HEART
    } else if is_night {
        builtin::CREAKING_HEART_AWAKE
    } else {
        builtin::CREAKING_HEART_DORMANT
    };
    let _ = commit_edit(world, registry, pos, desired, outcome);
    desired == builtin::CREAKING_HEART_AWAKE
}

// ---------------------------------------------------------------------------
// 7. Dried Ghast & Sniffer Egg Hatch Timers
// ---------------------------------------------------------------------------

/// Advances a `dried_ghast` hydration timer:
/// - When waterlogged, hydrates `0 -> 1 -> 2 -> 3 -> AIR` and returns `Some("zc:happy_ghast")`.
/// - When dry, dehydrates `3 -> 2 -> 1 -> 0`.
pub fn tick_dried_ghast(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    outcome: &mut BehaviorOutcome,
) -> Option<&'static str> {
    if !is_loaded_in_bounds(world, pos) {
        return None;
    }
    let (hydration, waterlogged) = builtin::dried_ghast_props(world.get_block(pos))?;
    if waterlogged {
        if hydration < 3 {
            let next = builtin::dried_ghast_state(hydration + 1, true);
            let _ = commit_edit(world, registry, pos, next, outcome);
            None
        } else {
            let _ = commit_edit(world, registry, pos, builtin::AIR, outcome);
            Some("zc:happy_ghast")
        }
    } else if hydration > 0 {
        let next = builtin::dried_ghast_state(hydration - 1, false);
        let _ = commit_edit(world, registry, pos, next, outcome);
        None
    } else {
        None
    }
}

/// Returns the hatch speed multiplier for a `SNIFFER_EGG` (`2` on `MOSS_BLOCK`, `1` otherwise).
#[must_use]
pub fn sniffer_egg_hatch_speed(world: &World, pos: BlockPos) -> u8 {
    let on_moss = pos
        .checked_offset(Direction::Down)
        .filter(|&b| is_loaded_in_bounds(world, b))
        .is_some_and(|b| world.get_block(b) == builtin::MOSS_BLOCK);
    if on_moss {
        2
    } else {
        1
    }
}

// ---------------------------------------------------------------------------
// 8. Moving Piston Render State & Settling
// ---------------------------------------------------------------------------

/// Interpolation state for a `moving_piston` cell while a block is in transit (`0.0..=1.0`).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct MovingPistonState {
    /// Block state being moved into `pos`.
    pub moved_state: BlockStateId,
    /// Direction of motion.
    pub facing: Direction,
    /// `true` while extending, `false` while retracting.
    pub extending: bool,
    /// Interpolation progress (`0.0` start -> `1.0` settled).
    pub progress: f32,
}

/// Advances a `moving_piston` render state by `delta_progress` (typically `0.5` per tick);
/// once `progress >= 1.0`, settles `moved_state` into `pos` and returns `true`.
pub fn step_moving_piston(
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
    state: &mut MovingPistonState,
    delta_progress: f32,
    outcome: &mut BehaviorOutcome,
) -> bool {
    if !is_loaded_in_bounds(world, pos) {
        return false;
    }
    state.progress = (state.progress + delta_progress).clamp(0.0, 1.0);
    if state.progress >= 1.0 {
        let _ = commit_edit(world, registry, pos, state.moved_state, outcome);
        true
    } else {
        let transit = if state.extending {
            builtin::MOVING_PISTON_EXTENDING
        } else {
            builtin::MOVING_PISTON_RETRACTING
        };
        let _ = commit_edit(world, registry, pos, transit, outcome);
        false
    }
}

// ---------------------------------------------------------------------------
// 9. Infested Stone (Silk Touch vs Silverfish Stub)
// ---------------------------------------------------------------------------

/// Outcome when breaking `infested_stone`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum InfestedBreakResult {
    /// Mined with Silk Touch: drops `"zc:stone"` and spawns no mob.
    DropStone,
    /// Mined without Silk Touch: spawns `"zc:silverfish"` (honest entity stub).
    SpawnSilverfish,
}

/// Evaluates breaking `INFESTED_STONE` with or without Silk Touch.
#[must_use]
pub const fn infested_stone_on_break(silk_touch: bool) -> InfestedBreakResult {
    if silk_touch {
        InfestedBreakResult::DropStone
    } else {
        InfestedBreakResult::SpawnSilverfish
    }
}
