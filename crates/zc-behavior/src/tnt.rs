use zc_registry::{builtin, BlockStateId, Registry, RenderLayer};
use zc_world::{BlockPos, World};

use crate::redstone::{is_lamp_powered, is_redstone_conductor, is_redstone_reactive};
use crate::{
    commit_edit, is_loaded_in_bounds, is_redstone_source, is_tnt, is_tnt_primed, BehaviorEngine,
    BehaviorOutcome, ScheduleRequest, MAX_TNT_EXPLOSION_SCHEDULES, NEIGHBOR_ORDER,
    PRIORITY_TNT_EXPLOSION, TNT_CHAIN_FUSE_MIN, TNT_CHAIN_FUSE_MOD, TNT_EXPLOSION_RADIUS,
    TNT_FUSE_TICKS,
};

const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0100_0000_01b3;

/// Grid half-extent for O(1) schedule deduplication around an explosion center.
/// Covers radius 4 + 1-hop cardinal neighbors + 2-hop redstone conductor wakeups (`4 + 2 = 6`).
const DEDUP_HALF_EXTENT: i32 = TNT_EXPLOSION_RADIUS + 2;
const DEDUP_SIDE: usize = (DEDUP_HALF_EXTENT as usize) * 2 + 1; // 13
const DEDUP_VOLUME: usize = DEDUP_SIDE * DEDUP_SIDE * DEDUP_SIDE; // 2197

/// Returns `true` if unprimed TNT at `pos` is currently powered by any loaded,
/// in-bounds cardinal neighbor (source, wire with `power > 0`, or strongly
/// powered solid). Reuses the R6b1 redstone lamp power query directly.
#[must_use]
pub fn is_tnt_powered(world: &World, registry: &Registry, pos: BlockPos) -> bool {
    is_lamp_powered(world, registry, pos)
}

/// Computes the deterministic chain-priming fuse duration (in ticks, `10..=30`)
/// for a TNT block at `pos` caught inside another explosion's blast radius.
///
/// Algorithm: 64-bit FNV-1a over the 12 little-endian bytes of `(pos.x, pos.y, pos.z)`
/// followed by a `SplitMix64` avalanche finalizer, returning `10 + (hash % 21)`.
/// Uses no RNG state and is identical across platforms.
#[must_use]
pub const fn tnt_chain_fuse_ticks(pos: BlockPos) -> u64 {
    let mut h = FNV_OFFSET_BASIS;
    h = fnv1a_i32_le(h, pos.x);
    h = fnv1a_i32_le(h, pos.y);
    h = fnv1a_i32_le(h, pos.z);
    // SplitMix64 finalizer for uniform distribution across adjacent coordinates.
    h ^= h >> 30;
    h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^= h >> 31;
    TNT_CHAIN_FUSE_MIN + (h % TNT_CHAIN_FUSE_MOD)
}

const fn fnv1a_i32_le(mut h: u64, v: i32) -> u64 {
    let bytes = v.to_le_bytes();
    let mut i = 0;
    while i < 4 {
        h ^= bytes[i] as u64;
        h = h.wrapping_mul(FNV_PRIME);
        i += 1;
    }
    h
}

/// Handles a scheduled update on unprimed `TNT`: primes it when powered and
/// schedules its explosion after [`TNT_FUSE_TICKS`] (80 ticks) at
/// [`PRIORITY_TNT_EXPLOSION`] (0).
pub(crate) fn step_tnt_unprimed(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
) -> BehaviorOutcome {
    if !is_tnt_powered(world, registry, pos) {
        return BehaviorOutcome::default();
    }
    let mut outcome = BehaviorOutcome::default();
    if commit_edit(world, registry, pos, builtin::TNT_PRIMED, &mut outcome) {
        outcome.push_schedule(ScheduleRequest {
            pos,
            delay_ticks: TNT_FUSE_TICKS,
            priority: PRIORITY_TNT_EXPLOSION,
        });
        engine.schedule_eligible_neighbors(registry, world, pos, &mut outcome);
    }
    outcome
}

/// Returns `true` if a non-air, non-TNT block is destroyed by a v1 TNT explosion.
///
/// Rules:
/// - Fluids (`fluid_kind.is_some()` or `RenderLayer::Fluid`) survive and shield nothing.
/// - Blocks with blast resistance below 100 are destroyed (stone 6,
///   cobblestone 6, dirt 0.5; radius falloff is a later refinement).
/// - Obsidian (1200), bedrock/command (3.6M) and unknown ids survive.
///   Blast resistance is its own Minecraft field, never hardness.
fn is_blast_destructible(state: BlockStateId, registry: &Registry) -> bool {
    if state.is_air() || builtin::fluid_kind(state).is_some() {
        return false;
    }
    match registry.get(state) {
        Some(def) => {
            !matches!(def.render_layer, RenderLayer::Fluid) && def.props.blast_resistance < 100.0
        }
        None => false,
    }
}

/// Stack-allocated O(1) schedule deduplicator for cells within `[-6..=6]^3` of `center`.
struct ExplosionScheduleGrid {
    center: BlockPos,
    /// `0` means absent; `k > 0` means stored at `outcome.schedule[k - 1]`.
    slots: [u16; DEDUP_VOLUME],
}

impl ExplosionScheduleGrid {
    fn new(center: BlockPos) -> Self {
        Self {
            center,
            slots: [0; DEDUP_VOLUME],
        }
    }

    fn slot_index(&self, pos: BlockPos) -> Option<usize> {
        let dx = pos.x.checked_sub(self.center.x)?;
        let dy = pos.y.checked_sub(self.center.y)?;
        let dz = pos.z.checked_sub(self.center.z)?;
        if !(-DEDUP_HALF_EXTENT..=DEDUP_HALF_EXTENT).contains(&dx)
            || !(-DEDUP_HALF_EXTENT..=DEDUP_HALF_EXTENT).contains(&dy)
            || !(-DEDUP_HALF_EXTENT..=DEDUP_HALF_EXTENT).contains(&dz)
        {
            return None;
        }
        let ux = usize::try_from(dx + DEDUP_HALF_EXTENT).ok()?;
        let uy = usize::try_from(dy + DEDUP_HALF_EXTENT).ok()?;
        let uz = usize::try_from(dz + DEDUP_HALF_EXTENT).ok()?;
        Some((uy * DEDUP_SIDE + uz) * DEDUP_SIDE + ux)
    }

    fn push(&mut self, outcome: &mut BehaviorOutcome, req: ScheduleRequest) {
        let Some(slot_idx) = self.slot_index(req.pos) else {
            return;
        };
        let existing_tag = self.slots[slot_idx];
        if existing_tag != 0 {
            let idx = usize::from(existing_tag - 1);
            let existing = &mut outcome.schedule[idx];
            if (req.delay_ticks, req.priority) < (existing.delay_ticks, existing.priority) {
                existing.delay_ticks = req.delay_ticks;
                existing.priority = req.priority;
            }
            return;
        }
        if outcome.schedule.len() >= MAX_TNT_EXPLOSION_SCHEDULES {
            return;
        }
        if let Ok(tag) = u16::try_from(outcome.schedule.len() + 1) {
            self.slots[slot_idx] = tag;
            outcome.schedule.push(req);
        }
    }
}

/// Executes a deterministic radius-4 explosion for `TNT_PRIMED` at `pos`.
///
/// Scan order:
/// 1. Center `pos` is removed (`TNT_PRIMED -> AIR`).
/// 2. Offsets `(dy, dz, dx)` in `-4..=4` are scanned in strictly ascending
///    `(dy, dz, dx)` order (YZX order), skipping `(0, 0, 0)` and any cell with
///    `dx^2 + dy^2 + dz^2 > 16`.
/// 3. Unprimed TNT in radius is chain-primed with [`tnt_chain_fuse_ticks`];
///    already-primed TNT keeps its existing fuse; destructible blocks become `AIR`.
/// 4. Deduplicated wake-ups are scheduled for 6-neighbors of every edited cell
///    (plus distance-2 reactive redstone cells when a destroyed cell was a power
///    source or powered wire), bounded by [`MAX_TNT_EXPLOSION_SCHEDULES`].
pub(crate) fn step_tnt_explosion(
    engine: &BehaviorEngine,
    world: &mut World,
    registry: &Registry,
    pos: BlockPos,
) -> BehaviorOutcome {
    let mut outcome = BehaviorOutcome::default();
    let mut dedup = ExplosionScheduleGrid::new(pos);

    // 1. Remove the detonating primed TNT itself.
    let _ = commit_edit(world, registry, pos, builtin::AIR, &mut outcome);

    // 2. Deterministic YZX scan over the integer sphere dx^2 + dy^2 + dz^2 <= 16.
    let r = TNT_EXPLOSION_RADIUS;
    let r_sq = r * r;
    for dy in -r..=r {
        let Some(ty) = pos.y.checked_add(dy) else {
            continue;
        };
        for dz in -r..=r {
            let Some(tz) = pos.z.checked_add(dz) else {
                continue;
            };
            let yz_sq = dy * dy + dz * dz;
            if yz_sq > r_sq {
                continue;
            }
            for dx in -r..=r {
                if dx == 0 && dy == 0 && dz == 0 {
                    continue;
                }
                if yz_sq + dx * dx > r_sq {
                    continue;
                }
                let Some(tx) = pos.x.checked_add(dx) else {
                    continue;
                };
                let target = BlockPos::new(tx, ty, tz);
                if !is_loaded_in_bounds(world, target) {
                    continue;
                }
                let target_state = world.get_block(target);
                if target_state.is_air() || is_tnt_primed(target_state) {
                    continue;
                }
                if is_tnt(target_state) {
                    if commit_edit(world, registry, target, builtin::TNT_PRIMED, &mut outcome) {
                        dedup.push(
                            &mut outcome,
                            ScheduleRequest {
                                pos: target,
                                delay_ticks: tnt_chain_fuse_ticks(target),
                                priority: PRIORITY_TNT_EXPLOSION,
                            },
                        );
                    }
                } else if is_blast_destructible(target_state, registry) {
                    let _ = commit_edit(world, registry, target, builtin::AIR, &mut outcome);
                }
            }
        }
    }

    schedule_explosion_wakeups(engine, world, registry, &mut dedup, &mut outcome);
    outcome
}

fn schedule_explosion_wakeups(
    engine: &BehaviorEngine,
    world: &World,
    registry: &Registry,
    dedup: &mut ExplosionScheduleGrid,
    outcome: &mut BehaviorOutcome,
) {
    let edit_count = outcome.edits.len();

    // Pass 1: 6 cardinal neighbors of every destroyed/chain-primed cell.
    for i in 0..edit_count {
        let edited_pos = outcome.edits[i].pos;
        for dir in NEIGHBOR_ORDER {
            let Some(n_pos) = edited_pos.checked_offset(dir) else {
                continue;
            };
            if !is_loaded_in_bounds(world, n_pos) {
                continue;
            }
            let n_state = world.get_block(n_pos);
            if let Some(req) = engine.schedule_request_for(registry, n_pos, n_state) {
                dedup.push(outcome, req);
            }
        }
    }

    // Pass 2: if a destroyed cell was a power source or powered wire, wake
    // distance-2 reactive redstone cells through adjacent surviving conductors.
    for i in 0..edit_count {
        let edit = outcome.edits[i];
        let was_powered_wire = builtin::redstone_wire_power(edit.old_state).unwrap_or(0) > 0;
        if !is_redstone_source(edit.old_state) && !was_powered_wire {
            continue;
        }
        for dir in NEIGHBOR_ORDER {
            let Some(s_pos) = edit.pos.checked_offset(dir) else {
                continue;
            };
            if !is_loaded_in_bounds(world, s_pos) {
                continue;
            }
            if !is_redstone_conductor(world.get_block(s_pos), registry) {
                continue;
            }
            for dir2 in NEIGHBOR_ORDER {
                let Some(outer_pos) = s_pos.checked_offset(dir2) else {
                    continue;
                };
                if outer_pos == edit.pos || !is_loaded_in_bounds(world, outer_pos) {
                    continue;
                }
                let outer_state = world.get_block(outer_pos);
                if is_redstone_reactive(outer_state) {
                    if let Some(req) = engine.schedule_request_for(registry, outer_pos, outer_state)
                    {
                        dedup.push(outcome, req);
                    }
                }
            }
        }
    }
}
