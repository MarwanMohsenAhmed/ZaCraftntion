//! `zc-sim` — Fixed 20 TPS deterministic player simulation for `ZaCraftntion`.
//!
//! Owns [`Sim`], [`PlayerState`], [`InputFrame`], [`TickAccumulator`],
//! [`TickReport`], [`BlockEdit`], [`ScheduledQueue`], and [`SimRng`].
//! Borrows `&mut World` and `&Registry` per tick; never relights or remeshes.
//!
//! # Example
//!
//! ```
//! use zc_physics::Vec3;
//! use zc_registry::{builtin, Registry};
//! use zc_sim::{InputFrame, Sim, TickAccumulator};
//! use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};
//!
//! let registry = Registry::builtin();
//! let mut world = World::new();
//! world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
//! for x in 0..8 {
//!     for z in 0..8 {
//!         world
//!             .set_block(BlockPos::new(x, 0, z), builtin::STONE, &registry)
//!             .unwrap();
//!     }
//! }
//!
//! let mut sim = Sim::new(Vec3::new(4.5, 2.0, 4.5), 42);
//! let mut acc = TickAccumulator::new();
//! let ticks = acc.advance(0.10);
//! assert_eq!(ticks, 2);
//! for _ in 0..ticks {
//!     let _report = sim.step(&mut world, &registry, &InputFrame::default());
//! }
//! let _render_feet = sim.interpolated_feet(acc.alpha());
//! ```

#![forbid(unsafe_code)]

pub mod accumulator;
pub mod input;
mod interaction;
mod movement;
pub mod player;
pub mod rng;
pub mod schedule;

pub use accumulator::TickAccumulator;
pub use input::{clamp_pitch, horizontal_basis, look_direction, InputFrame, MAX_PITCH};
pub use player::{MoveMode, PlayerState, DEFAULT_HOTBAR, HOTBAR_SIZE};
pub use rng::{SimRng, DEFAULT_RANDOM_TICKS_PER_SECTION, MAX_RANDOM_TICKS_PER_SECTION};
pub use schedule::{ScheduleError, ScheduledQueue, ScheduledUpdate, MAX_SCHEDULED_UPDATES};

use interaction::{step_interaction, InteractionTrackers};
use movement::{step_movement, MovementTrackers};
use zc_physics::constants::{DEFAULT_TICK_DT, PLAYER_EYE_HEIGHT};
use zc_physics::{AxisContacts, Medium, Vec3};
use zc_registry::{BlockStateId, Registry};
use zc_world::{BeItemStack, BlockPos, ChunkPos, World};

/// Fixed simulation tick duration in seconds (20 TPS), referenced directly from `zc-physics`.
pub const TICK_DT: f64 = DEFAULT_TICK_DT;

/// Fixed simulation tick rate in ticks per second.
pub const TICKS_PER_SECOND: u32 = 20;

/// Default maximum ticks executed per render frame before dropping excess backlog.
pub const MAX_TICKS_PER_FRAME: u32 = 5;

/// Grace window (in ticks) after walking off a ledge during which jumping still succeeds.
pub const COYOTE_TICKS: u8 = 3;

/// Input buffer window (in ticks) allowing a jump pressed just before landing to fire on contact.
pub const JUMP_BUFFER_TICKS: u8 = 3;

/// Multiplier applied to walk/sprint speed while flying.
pub const FLY_SPEED_MULTIPLIER: f64 = 2.5;

/// Creative block break/place raycast reach in blocks.
pub const INTERACT_REACH: f64 = 5.0;

/// Repeat interval (in ticks) when break or place is held continuously.
pub const ACTION_COOLDOWN_TICKS: u8 = 5;

/// A single committed block mutation produced during a simulation tick.
///
/// The composition root consumes these to drive `zc-lighting` updates and
/// `World::consume_dirty()` for `zc-meshing` / `zc-render`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct BlockEdit {
    /// World coordinates of the modified block.
    pub pos: BlockPos,
    /// Previous block state before the edit.
    pub old_state: BlockStateId,
    /// New block state written into the world.
    pub new_state: BlockStateId,
}

/// Reason a requested break or place action did not modify the world.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum ActionRefusal {
    /// Raycast hit no targetable block within [`INTERACT_REACH`].
    NoTarget,
    /// Targeted block is unbreakable (`hardness < 0.0`, e.g. bedrock).
    Unbreakable,
    /// Placement cell is outside world Y bounds or inside an unloaded chunk.
    OutOfBoundsOrUnloaded,
    /// Placement cell already holds a non-air, non-fluid block.
    TargetOccupied,
    /// Placing the selected block would overlap the player's collision AABB.
    OverlapsPlayer,
    /// Selected hotbar slot holds air or an unregistered block state.
    InvalidHotbarState,
}

/// Outcome of an attempted break or place action during a tick.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ActionOutcome {
    /// The action modified the world and produced a [`BlockEdit`].
    Succeeded(BlockEdit),
    /// The action was rejected without modifying the world.
    Refused(ActionRefusal),
}

/// Non-block held item capability synced from the composition root (`zc-items`)
/// so `zc-sim` can resolve deterministic use-on-block actions without depending
/// on `zc-items`.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum HeldUseItem {
    /// No special use-on-block item held (hand, block item, pickaxe, etc.).
    #[default]
    None,
    /// Any axe tool (strips logs, wood, and stems).
    Axe,
    /// Any hoe tool (tills soil to farmland or coarse/rooted dirt to dirt).
    Hoe,
    /// Any shovel tool (flattens soil blocks to dirt path).
    Shovel,
    /// Bone meal consumable (fertilizes wheat, saplings, and grass blocks).
    BoneMeal,
    /// Shears tool (carves pumpkins).
    Shears,
    /// Honeycomb consumable (waxes un-waxed copper blocks).
    Honeycomb,
    /// Flint and steel (ignites fire/soul fire, campfires, candles, and primes TNT).
    FlintAndSteel,
    /// Water bucket (fills cauldrons, waterlogs blocks, or places water).
    WaterBucket,
    /// Lava bucket (fills cauldrons or places lava).
    LavaBucket,
    /// Powder snow bucket (fills cauldrons or places powder snow).
    PowderSnowBucket,
    /// Empty bucket (empties full cauldrons or drains waterlogged/source blocks).
    Bucket,
    /// Archaeology brush (brushes suspicious sand and gravel).
    Brush,
    /// Eye of Ender (inserts into an empty end portal frame and activates the portal).
    EyeOfEnder,
    /// Standard trial key (unlocks a standard vault).
    TrialKey,
    /// Ominous trial key (unlocks an ominous vault).
    OminousTrialKey,
}

/// Kind of use-on-block action that succeeded during a simulation tick.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum UseAction {
    /// Toggled a lever.
    ToggleLever,
    /// Stripped bark from a log, wood, or stem with an axe.
    AxeStrip,
    /// Tilled soil into farmland or dirt with a hoe.
    HoeTill,
    /// Flattened soil into a dirt path with a shovel.
    ShovelFlatten,
    /// Applied bone meal to a crop, sapling, or grass block.
    BoneMeal,
    /// Carved a pumpkin with shears.
    ShearsCarve,
    /// Waxed an un-waxed copper block with honeycomb.
    WaxCopper,
    /// Scraped wax or one oxidation stage from a copper block with an axe.
    AxeScrape,
    /// Hand-toggled a non-iron door.
    ToggleDoor,
    /// Hand-toggled a non-iron trapdoor.
    ToggleTrapdoor,
    /// Hand-toggled a fence gate.
    ToggleFenceGate,
    /// Cycled a redstone repeater's delay (1 -> 2 -> 3 -> 4 -> 1).
    CycleRepeater,
    /// Toggled a redstone comparator between Compare and Subtract mode.
    ToggleComparatorMode,
    /// Toggled a daylight detector between normal and inverted mode.
    ToggleDaylightDetector,
    /// Pressed a button.
    PressButton,
    /// Opened a container block (chest, barrel, shulker box, ender chest, hopper, dispenser, dropper, crafter, decorated pot).
    OpenContainer,
    /// Opened a furnace-family block (furnace, blast furnace, smoker).
    OpenFurnace,
    /// Opened a workstation block (crafting table, enchanting table, anvil, grindstone, stonecutter, loom, cartography, smithing, brewing stand, beacon, conduit).
    OpenWorkstation,
    /// Rang a bell.
    RingBell,
    /// Interacted with a composter (composted an item or harvested bone meal).
    UseComposter,
    /// Harvested honeycomb from a full beehive or bee nest.
    HarvestBeehive,
    /// Charged a respawn anchor with glowstone.
    ChargeRespawnAnchor,
    /// Set the player's respawn point on a bed or charged respawn anchor.
    SetRespawnBed,
    /// Opened a sign for editing.
    EditSign,
    /// Waxed a sign with honeycomb.
    WaxSign,
    /// Toggled a music disc in a jukebox.
    ToggleJukebox,
    /// Interacted with a lectern.
    UseLectern,
    /// Ignited fire, campfire, candle, or primed TNT with flint and steel.
    Ignite,
    /// Extinguished a campfire with a shovel.
    Extinguish,
    /// Waterlogged a block or placed water with a water bucket.
    Waterlog,
    /// Drained a waterlogged block or scooped a fluid with an empty bucket.
    DrainWaterlog,
    /// Filled or emptied a cauldron with a bucket.
    CauldronUse,
    /// Brushed suspicious sand or gravel with an archaeology brush.
    BrushArchaeology,
    /// Harvested sweet berries or glow berries by hand.
    HarvestBerries,
    /// Inserted an Eye of Ender into an end portal frame.
    InsertEndEye,
    /// Teleported a dragon egg by hand interaction.
    TeleportDragonEgg,
    /// Unlocked a trial vault with a trial key.
    UnlockVault,
    /// Lit a Nether portal frame with flint and steel.
    LightPortal,
}

/// Survival inventory cost incurred by a [`UseAction`].
///
/// Creative mode ignores this cost; Survival mode applies it to the active slot.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum UseCost {
    /// Free (no item consumption or tool wear).
    None,
    /// Damage the held tool by 1 durability point.
    Durability,
    /// Consume 1 item from the active stack.
    ConsumeOne,
}

/// Per-tick simulation report returned by [`Sim::step`].
#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::struct_excessive_bools)]
pub struct TickReport {
    /// Tick counter after this step completes (1 after the first step).
    pub tick: u64,
    /// Committed block edits in deterministic order (break before place).
    pub edits: Vec<BlockEdit>,
    /// Outcome of a break attempt if break fired this tick.
    pub break_result: Option<ActionOutcome>,
    /// Outcome of a place attempt if place fired this tick.
    pub place_result: Option<ActionOutcome>,
    /// Use-on-block action and Survival inventory cost if one succeeded this tick.
    pub use_action: Option<(UseAction, UseCost)>,
    /// Block position targeted by a Wave 3 container/furnace/workstation/block-entity interaction.
    pub interacted_pos: Option<BlockPos>,
    /// Item stacks dropped during this tick (e.g., packed shulker box or composter bone meal).
    pub dropped_items: Vec<BeItemStack>,
    /// Axis contacts reported by `zc_physics::move_and_collide`.
    pub contacts: AxisContacts,
    /// Dominant fluid medium overlapping the player's body AABB (queried at step 3).
    pub medium: Medium,
    /// Fluid medium at the player's eye position (queried at step 3).
    pub eye_medium: Medium,
    /// `true` if a dry jump fired this tick.
    pub jumped: bool,
    /// `true` if the player transitioned from airborne to grounded this tick.
    pub landed: bool,
    /// `true` if step-assist lifted the player onto a ledge/slab this tick.
    pub stepped_up: bool,
    /// `true` if upward motion struck a ceiling this tick.
    pub hit_head: bool,
}

/// Fixed-tick simulation state owning the player, tick counter, deterministic RNG,
/// and scheduled update queue.
///
/// Borrows `&mut World` and `&Registry` during [`Sim::step`]; never owns world
/// storage and never performs lighting or meshing.
#[derive(Clone, Debug)]
pub struct Sim {
    player: PlayerState,
    prev_feet: Vec3,
    tick: u64,
    rng: SimRng,
    scheduled: ScheduledQueue,
    movement: MovementTrackers,
    interaction: InteractionTrackers,
    held_use_item: HeldUseItem,
    ender_chest: Vec<Option<BeItemStack>>,
    respawn_point: Option<BlockPos>,
    pending_shulker_item: Option<BeItemStack>,
}

impl Sim {
    /// Creates a new simulation with the player spawned at `spawn_feet` and the
    /// deterministic RNG initialized from `seed`.
    #[must_use]
    pub fn new(spawn_feet: Vec3, seed: u64) -> Self {
        Self {
            player: PlayerState::spawn(spawn_feet),
            prev_feet: spawn_feet,
            tick: 0,
            rng: SimRng::new(seed),
            scheduled: ScheduledQueue::new(),
            movement: MovementTrackers::default(),
            interaction: InteractionTrackers::default(),
            held_use_item: HeldUseItem::None,
            ender_chest: vec![None; 27],
            respawn_point: None,
            pending_shulker_item: None,
        }
    }

    /// Executes exactly one fixed 20 TPS simulation tick.
    ///
    /// Tick order:
    /// 1. Snapshot `prev_feet` for render interpolation.
    /// 2. Apply look orientation, hotbar selection, and `toggle_fly` edge.
    /// 3. Query body and eye fluid mediums.
    /// 4. Update coyote-time and jump-buffer timers.
    /// 5. Integrate horizontal and vertical velocity using `zc-physics` constants.
    /// 6. Resolve swept collision via `zc_physics::move_and_collide`.
    /// 7. Process creative break and place interactions (break before place).
    /// 8. Update edge trackers and advance the tick counter.
    pub fn step(
        &mut self,
        world: &mut World,
        registry: &Registry,
        input: &InputFrame,
    ) -> TickReport {
        // 1. Snapshot previous feet position for interpolation.
        self.prev_feet = self.player.feet;

        // 2. Apply view orientation, hotbar selection, and fly mode toggle.
        self.player.set_look(input.yaw, input.pitch);
        if let Some(slot) = input.hotbar_select {
            let _ = self.player.select_slot(slot);
        }
        if input.toggle_fly {
            match self.player.mode {
                MoveMode::Walk => {
                    self.player.mode = MoveMode::Fly;
                    self.player.on_ground = false;
                    if self.player.velocity.y < 0.0 {
                        self.player.velocity.y = 0.0;
                    }
                    self.movement.coyote_ticks = 0;
                    self.movement.jump_buffer_ticks = 0;
                }
                MoveMode::Fly => {
                    self.player.mode = MoveMode::Walk;
                }
            }
        }

        // 3–6. Medium query, jump timers, velocity integration, and swept collision.
        let move_out = step_movement(world, registry, &mut self.player, &mut self.movement, input);

        // 7. Break / use-on-block / place.
        let mut inter_out = step_interaction(
            world,
            registry,
            &self.player,
            self.held_use_item,
            &mut self.rng,
            &mut self.interaction,
            &mut self.respawn_point,
            &mut self.pending_shulker_item,
            input,
        );

        // 8. Advance tick counter and run active block-entity ticker (furnaces, hoppers,
        // brewing stands, beehives, beacons, conduits).
        self.tick = self.tick.saturating_add(1);
        let be_changed = zc_behavior::tick_all_block_entities(world, registry, self.tick);
        for pos in be_changed {
            let new_state = world.get_block(pos);
            inter_out.edits.push(BlockEdit {
                pos,
                old_state: new_state,
                new_state,
            });
        }

        TickReport {
            tick: self.tick,
            edits: inter_out.edits,
            break_result: inter_out.break_result,
            place_result: inter_out.place_result,
            use_action: inter_out.use_action,
            interacted_pos: inter_out.interacted_pos,
            dropped_items: inter_out.dropped_items,
            contacts: move_out.contacts,
            medium: move_out.medium,
            eye_medium: move_out.eye_medium,
            jumped: move_out.jumped,
            landed: move_out.landed,
            stepped_up: move_out.stepped_up,
            hit_head: move_out.hit_head,
        }
    }

    /// Returns the current simulation tick count (`0` before the first [`Sim::step`]).
    #[must_use]
    pub const fn tick(&self) -> u64 {
        self.tick
    }

    /// Returns the active non-block held use-item capability.
    #[must_use]
    pub const fn held_use_item(&self) -> HeldUseItem {
        self.held_use_item
    }

    /// Sets the active non-block held use-item capability (synced from hotbar).
    pub fn set_held_use_item(&mut self, item: HeldUseItem) {
        self.held_use_item = item;
    }

    /// Returns an immutable reference to the player state.
    #[must_use]
    pub const fn player(&self) -> &PlayerState {
        &self.player
    }

    /// Returns a mutable reference to the player state (e.g. for hotbar edits or teleporting).
    pub fn player_mut(&mut self) -> &mut PlayerState {
        &mut self.player
    }

    /// Returns the player's feet position from the start of the most recent tick.
    #[must_use]
    pub const fn prev_feet(&self) -> Vec3 {
        self.prev_feet
    }

    /// Returns linearly interpolated feet position between `prev_feet` and `player.feet`
    /// using `alpha` clamped to `[0.0, 1.0]`.
    #[must_use]
    pub fn interpolated_feet(&self, alpha: f64) -> Vec3 {
        let a = if alpha.is_finite() {
            alpha.clamp(0.0, 1.0)
        } else {
            1.0
        };
        if a <= 0.0 {
            return self.prev_feet;
        }
        if a >= 1.0 {
            return self.player.feet;
        }
        self.prev_feet + (self.player.feet - self.prev_feet).scale(a)
    }

    /// Returns linearly interpolated eye position (`interpolated_feet + PLAYER_EYE_HEIGHT`).
    #[must_use]
    pub fn interpolated_eye(&self, alpha: f64) -> Vec3 {
        let feet = self.interpolated_feet(alpha);
        Vec3::new(feet.x, feet.y + PLAYER_EYE_HEIGHT, feet.z)
    }

    /// Schedules a block update at `pos` due in `delay` ticks from `self.tick()`.
    ///
    /// # Errors
    /// Returns [`ScheduleError::QueueFull`] if the scheduled queue is at capacity.
    pub fn schedule_update(
        &mut self,
        pos: BlockPos,
        delay: u64,
        priority: i8,
    ) -> Result<ScheduledUpdate, ScheduleError> {
        self.scheduled.schedule(pos, self.tick, delay, priority)
    }

    /// Drains all scheduled updates with `due_tick <= self.tick()` into `out` in
    /// deterministic `(due_tick, priority, sequence)` order.
    pub fn take_due_updates(&mut self, out: &mut Vec<ScheduledUpdate>) {
        self.scheduled.take_due(self.tick, out);
    }

    /// Returns an immutable reference to the scheduled update queue.
    #[must_use]
    pub const fn scheduled_queue(&self) -> &ScheduledQueue {
        &self.scheduled
    }

    /// Returns a mutable reference to the scheduled update queue.
    pub fn scheduled_queue_mut(&mut self) -> &mut ScheduledQueue {
        &mut self.scheduled
    }

    /// Samples `ticks_per_section` pseudo-random block positions per section for each
    /// chunk in `chunks` using the simulation's deterministic RNG, writing them into `out`.
    pub fn sample_random_ticks(
        &mut self,
        chunks: &[ChunkPos],
        ticks_per_section: u32,
        out: &mut Vec<BlockPos>,
    ) {
        self.rng.sample_random_ticks(chunks, ticks_per_section, out);
    }

    /// Convenience wrapper sampling [`DEFAULT_RANDOM_TICKS_PER_SECTION`] positions per section.
    #[must_use]
    pub fn next_random_ticks(&mut self, chunks: &[ChunkPos]) -> Vec<BlockPos> {
        let mut out = Vec::new();
        self.sample_random_ticks(chunks, DEFAULT_RANDOM_TICKS_PER_SECTION, &mut out);
        out
    }

    /// Returns an immutable reference to the deterministic simulation RNG.
    #[must_use]
    pub const fn rng(&self) -> &SimRng {
        &self.rng
    }

    /// Returns a mutable reference to the deterministic simulation RNG.
    pub fn rng_mut(&mut self) -> &mut SimRng {
        &mut self.rng
    }

    /// Returns the player's 27-slot per-player ender chest inventory.
    #[must_use]
    pub fn ender_chest(&self) -> &[Option<BeItemStack>] {
        &self.ender_chest
    }

    /// Returns a mutable reference to the player's 27-slot ender chest inventory.
    pub fn ender_chest_mut(&mut self) -> &mut [Option<BeItemStack>] {
        &mut self.ender_chest
    }

    /// Returns the player's current bed or respawn-anchor respawn position, if set.
    #[must_use]
    pub const fn respawn_point(&self) -> Option<BlockPos> {
        self.respawn_point
    }

    /// Sets or clears the player's respawn position.
    pub fn set_respawn_point(&mut self, pos: Option<BlockPos>) {
        self.respawn_point = pos;
    }

    /// Sets a shulker-box item stack whose nested contents will be unpacked into
    /// the next shulker box placed by the player.
    pub fn set_pending_shulker_item(&mut self, item: Option<BeItemStack>) {
        self.pending_shulker_item = item;
    }
}
