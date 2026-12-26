//! `ZaCraftntion` playable viewer (R5): walk/fly/swim, break/place, hotbar.
//!
//! Click the window to capture the mouse. `V` toggles the old free-fly
//! camera, `F` toggles sim fly mode, `Esc` releases the mouse (again to quit).
//!
//! Run with:
//! ```powershell
//! cargo run --release -p zc-render --example viewer
//! cargo run --release -p zc-render --example viewer -- --seed 42
//! cargo run --release -p zc-render --example viewer -- --seed "alpine-lake"
//! ```

#![forbid(unsafe_code)]
#![allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)] // spawn coords, MiB stats, and mouse pixel deltas are small

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Instant;

use glam::Vec3;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{
    DeviceEvent, DeviceId, ElementState, MouseButton, MouseScrollDelta, WindowEvent,
};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, KeyCode, ModifiersState, PhysicalKey};
use winit::window::{CursorGrabMode, Window, WindowId};

use zc_behavior::BehaviorEngine;
use zc_commands::{
    complete, execute, parse, CallerContext, CommandEffect, Gamemode, LookAngles, PermissionLevel,
    Pos3, TargetId, WorldTime,
};
use zc_entities::{
    build_mob_model_boxes, DamageSource, EntityEvent, EntityKind, EntityStore, MobKind,
};
use zc_items::{break_ticks, item_by_key, item_def, resolve_loot, Inventory, ItemKind, ItemStack};
use zc_lighting::LightEngine;
use zc_meshing::{tiles, Mesher};
use zc_physics::{raycast, Vec3 as PhysicsVec3};
use zc_registry::{builtin, BlockStateId, Registry};
use zc_render::{
    load_entity_textures, load_resource_pack, Camera, CameraInput, EntityBox, EntityTexturePack,
    FrameStats, HudState, HudVertex, ProceduralAtlas, Renderer, RendererConfig,
    ResourcePackSummary, SeedController, ViewerArgs,
};
use zc_replay::{BlockEditFrame, EntityFrame, PlayerFrame, Recorder, Replay, ReplayFrame};
use zc_save::{CommandBlockSave, EntitySave, PlayerSave, SaveMetadata};
use zc_sim::{
    ActionOutcome, HeldUseItem, InputFrame, MoveMode, ScheduledUpdate, Sim, TickAccumulator,
    UseCost,
};
use zc_terrain::{TerrainConfig, TerrainGenerator};
use zc_ui::{DrawCmd, Screen, UiAction, UiCtx, UiEvent, UiKey, UiSettings, UiState};
use zc_world::{ChunkPos, Direction, World, SECTION_COUNT};

#[derive(Default)]
#[allow(clippy::struct_excessive_bools)] // held-key state, one bool per key by design
struct PlayKeys {
    forward: bool,
    back: bool,
    left: bool,
    right: bool,
    jump: bool,
    sprint: bool,
    sneak: bool,
}

#[allow(clippy::struct_excessive_bools)] // app mode/input flags, not a state machine
/// Survival starter kit until crafting exists: wooden tools so mining
/// is testable from minute one (documented deviation, remove with crafting).
fn starter_inventory() -> Inventory {
    let mut inv = Inventory::new();
    for (slot, key) in ["zc:wooden_pickaxe", "zc:wooden_axe", "zc:wooden_shovel"]
        .iter()
        .enumerate()
    {
        if let Some(id) = item_by_key(key) {
            inv.slots[slot] = Some(ItemStack::new(id, 1));
        }
    }
    inv
}

/// Resolves the non-block use-on-block capability for an inventory slot.
fn held_use_item_for(inventory: &Inventory, slot: u8) -> HeldUseItem {
    let Some(def) = inventory
        .slots
        .get(usize::from(slot))
        .and_then(|st| *st)
        .and_then(|st| item_def(st.item))
    else {
        return HeldUseItem::None;
    };
    if def.key == "zc:bone_meal" {
        return HeldUseItem::BoneMeal;
    }
    if def.key == "zc:honeycomb" {
        return HeldUseItem::Honeycomb;
    }
    match def.kind {
        ItemKind::Tool {
            tag: zc_registry::ToolTag::Axe,
            ..
        } => HeldUseItem::Axe,
        ItemKind::Tool {
            tag: zc_registry::ToolTag::Hoe,
            ..
        } => HeldUseItem::Hoe,
        ItemKind::Tool {
            tag: zc_registry::ToolTag::Shovel,
            ..
        } => HeldUseItem::Shovel,
        ItemKind::Tool {
            tag: zc_registry::ToolTag::Shears,
            ..
        } => HeldUseItem::Shears,
        _ => HeldUseItem::None,
    }
}

/// Mirrors inventory hotbar slots into the sim hotbar (block items
/// place their state; tools/materials/empty place nothing) and syncs
/// the active slot's non-block use-on-block capability.
fn sync_hotbar(inventory: &Inventory, sim: &mut Sim) {
    for (slot, stack) in inventory.slots.iter().take(9).enumerate() {
        sim.player_mut().hotbar[slot] = match stack.and_then(|st| item_def(st.item)).map(|d| d.kind)
        {
            Some(ItemKind::Block(state)) => state,
            _ => BlockStateId::AIR,
        };
    }
    let active = sim.player().selected_slot;
    sim.set_held_use_item(held_use_item_for(inventory, active));
}

#[allow(clippy::struct_excessive_bools)] // app state flags, one per feature toggle
struct ViewerApp {
    args: ViewerArgs,
    atlas: ProceduralAtlas,
    pack_summary: Option<ResourcePackSummary>,
    entity_textures: EntityTexturePack,
    registry: Registry,
    seeds: SeedController,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    camera: Camera,
    input: CameraInput,
    modifiers: ModifiersState,
    dragging: bool,
    last_cursor: Option<(f64, f64)>,

    // R5 playable state. The viewer owns the world; Sim borrows it per tick
    // and reports edits, which are relit and remeshed here.
    world: Option<World>,
    sim: Option<Sim>,
    accumulator: TickAccumulator,
    lighting: LightEngine,
    behavior: BehaviorEngine,
    due_updates: Vec<ScheduledUpdate>,
    mesher: Mesher,
    play_mode: bool,
    captured: bool,
    play_keys: PlayKeys,
    break_held: bool,
    place_held: bool,
    pending_toggle_fly: bool,
    pending_hotbar: Option<u8>,
    look_yaw: f64,
    look_pitch: f64,
    /// Some(buffer) while typing a `/` command in-window.
    command_input: Option<String>,
    /// Command-block position being edited with U, if any.
    command_edit_target: Option<zc_world::BlockPos>,
    /// Stored command text per command block (block-entity stand-in
    /// until zc-save; not persisted yet).
    command_store: HashMap<zc_world::BlockPos, String>,
    /// Mob simulation store (R8a entities).
    entities: EntityStore,
    /// Scratch entity events drained per tick.
    entity_events: Vec<EntityEvent>,
    /// Player health (zombie attacks); respawns at 20 on death.
    player_health: f32,
    /// Ticks until the next melee swing can land (hold-to-attack).
    attack_cooldown_ticks: u32,
    /// Post-hit invulnerability ticks (Minecraft-style hurt cooldown,
    /// so a zombie pack cannot delete 20 HP in one tick).
    hurt_cooldown_ticks: u32,
    /// Survival mode (F4): timed mining, drops, inventory consumption.
    /// Creative (default) keeps instant break/place.
    survival: bool,
    /// Player inventory (hotbar slots 0..9 mirror into sim hotbar).
    inventory: Inventory,
    /// Current mining target + progress ticks (survival hold-to-mine).
    mining: Option<(zc_world::BlockPos, BlockStateId, u32)>,
    /// Day-time ticks for `/time` (0..24000; 1000 = morning).
    day_ticks: u64,
    /// Active replay recorder (F6), if recording.
    recorder: Option<Recorder>,
    /// Ticks recorded so far in the active recording.
    record_tick: u64,
    /// Loaded replay in playback mode (F7), if any.
    playback: Option<Replay>,
    /// Current playback tick.
    playback_tick: u64,
    /// Whether playback auto-advances.
    playback_playing: bool,
    /// Entity frames of the current playback tick (for rendering).
    playback_entities: Vec<EntityFrame>,
    /// Save bytes of the live world captured before playback.
    pre_playback_save: Option<Vec<u8>>,
    /// Command edits made outside sim ticks, recorded next frame.
    pending_replay_edits: Vec<BlockEditFrame>,
    /// Playback time accumulator (20 TPS advance).
    playback_accum: f64,
    /// Menu/inventory/settings UI state (zc-ui).
    ui: UiState,
    /// UI settings values (FOV/sensitivity/day length).
    ui_settings: UiSettings,
    /// Debug HUD line visibility (F3 toggles print + line).
    show_debug: bool,
    /// Set by `UiAction::Quit`; event handlers exit the loop.
    quit_requested: bool,
    /// Last cursor position in physical pixels (UI clicks).
    cursor_pos: (f64, f64),

    day_factor: f32,
    target_day_factor: f32,

    last_frame: Instant,
    fps_accum_time: f64,
    fps_accum_frames: u32,
    last_fps: f64,
    console_stats_timer: f64,
    last_stats: FrameStats,
    fatal_error: Option<String>,
}

impl ViewerApp {
    fn new(
        args: ViewerArgs,
        atlas: ProceduralAtlas,
        pack_summary: Option<ResourcePackSummary>,
        entity_textures: EntityTexturePack,
    ) -> Self {
        let now = Instant::now();
        Self {
            seeds: SeedController::new(args.seed),
            args,
            atlas,
            pack_summary,
            entity_textures,
            registry: Registry::builtin(),
            window: None,
            renderer: None,
            camera: Camera::default(),
            input: CameraInput::default(),
            modifiers: ModifiersState::empty(),
            dragging: false,
            last_cursor: None,
            world: None,
            sim: None,
            accumulator: TickAccumulator::new(),
            lighting: LightEngine::new(),
            behavior: BehaviorEngine::new(),
            due_updates: Vec::new(),
            mesher: Mesher::with_capacity([2048, 256, 64, 256]),
            play_mode: true,
            captured: false,
            play_keys: PlayKeys::default(),
            break_held: false,
            place_held: false,
            pending_toggle_fly: false,
            pending_hotbar: None,
            command_input: None,
            command_edit_target: None,
            command_store: HashMap::new(),
            entities: EntityStore::new(0x5a43_2026),
            entity_events: Vec::new(),
            player_health: 20.0,
            attack_cooldown_ticks: 0,
            hurt_cooldown_ticks: 0,
            survival: false,
            inventory: starter_inventory(),
            mining: None,
            day_ticks: 1000,
            recorder: None,
            record_tick: 0,
            playback: None,
            playback_tick: 0,
            playback_playing: false,
            playback_entities: Vec::new(),
            pre_playback_save: None,
            pending_replay_edits: Vec::new(),
            playback_accum: 0.0,
            ui: UiState::new(),
            ui_settings: UiSettings::default(),
            show_debug: false,
            quit_requested: false,
            cursor_pos: (0.0, 0.0),
            look_yaw: 0.35,
            look_pitch: -0.30,
            day_factor: 1.0,
            target_day_factor: 1.0,
            last_frame: now,
            fps_accum_time: 0.0,
            fps_accum_frames: 0,
            last_fps: 0.0,
            console_stats_timer: 0.0,
            last_stats: FrameStats::default(),
            fatal_error: None,
        }
    }

    fn update_window_title(&self) {
        let Some(window) = self.window.as_ref() else {
            return;
        };
        if let Some(buffer) = self.command_input.as_ref() {
            window.set_title(&format!(
                "/{buffer}_  (Enter=run, Tab=complete, Esc=cancel) | ZaCraftntion"
            ));
            return;
        }
        if self.seeds.is_editing() {
            window.set_title(&format!(
                "Enter seed: {}_  (Enter=apply, Esc=cancel) | ZaCraftntion R4",
                self.seeds.edit_buffer()
            ));
            return;
        }
        let seed = self.seeds.current();
        let mode = if self.target_day_factor > 0.5 {
            "Day"
        } else {
            "Night"
        };
        let play = if self.play_mode {
            match self.sim.as_ref() {
                Some(sim) => {
                    let player = sim.player();
                    let block = self
                        .registry
                        .get(player.selected_block())
                        .map_or("?", |def| def.key);
                    let fly = if player.mode == MoveMode::Fly {
                        " FLY"
                    } else {
                        ""
                    };
                    format!(
                        "PLAY{fly} slot {} {block} pos ({:.0},{:.0},{:.0}){}",
                        player.selected_slot + 1,
                        player.feet.x,
                        player.feet.y,
                        player.feet.z,
                        if self.captured {
                            ""
                        } else {
                            " - click to capture mouse"
                        }
                    )
                }
                None => "PLAY".to_owned(),
            }
        } else {
            "FREE CAMERA (V = play)".to_owned()
        };
        if self.last_fps > 0.0 {
            let ms = 1000.0 / self.last_fps;
            window.set_title(&format!(
                "ZaCraftntion R5 | {play} | seed 0x{seed:x} | {:.1} FPS ({ms:.1} ms) | {mode}",
                self.last_fps
            ));
        } else {
            window.set_title(&format!(
                "ZaCraftntion R5 | {play} | seed 0x{seed:x} ({seed}) | {mode}"
            ));
        }
    }

    #[allow(clippy::too_many_lines)] // composition root: terrain+light+mesh+spawn
    fn build_and_upload_world(&mut self) {
        if self.recorder.is_some() {
            println!("[replay] Stopping recording before world rebuild.");
            self.toggle_recording();
        }
        if self.playback.is_some() {
            self.toggle_playback();
        }
        let Some(renderer) = self.renderer.as_mut() else {
            return;
        };

        let seed = self.seeds.current();
        let t0 = Instant::now();
        let gen = TerrainGenerator::new(seed, TerrainConfig::default());
        let spawn = gen.find_spawn();
        let center = spawn.chunk_pos();
        let r = self.args.radius.cast_signed();

        let side = usize::try_from(2 * r + 1).unwrap_or(7);
        let mut chunks = Vec::with_capacity(side * side);
        for dz in -r..=r {
            for dx in -r..=r {
                chunks.push(ChunkPos::new(center.x + dx, center.z + dz));
            }
        }

        let mut world = World::new();
        let _terrain_stats = gen.generate_region(&mut world, &self.registry, &chunks);

        self.lighting = LightEngine::new();
        let _light_stats = self
            .lighting
            .relight_chunks(&mut world, &self.registry, &chunks);
        let _ = world.consume_dirty();

        renderer.clear_sections();
        let mut mesher = Mesher::with_capacity([2048, 256, 64, 256]);
        let section_count = i32::try_from(SECTION_COUNT).unwrap_or(16);
        for &cp in &chunks {
            for sy in 0..section_count {
                let spos = cp.section_pos(sy);
                if let Ok(snap) = world.build_section_snapshot(spos) {
                    let mesh = mesher.mesh_section(&snap, &self.registry);
                    if !mesh.is_empty() {
                        renderer.upload_section(mesh);
                    }
                }
            }
        }

        // Player spawns standing on the surface; free camera starts above it.
        self.look_yaw = 0.35;
        self.look_pitch = -0.30;
        self.sim = Some(Sim::new(
            PhysicsVec3::new(
                f64::from(spawn.x) + 0.5,
                f64::from(spawn.y),
                f64::from(spawn.z) + 0.5,
            ),
            seed,
        ));
        self.accumulator = TickAccumulator::new();
        self.play_keys = PlayKeys::default();
        self.break_held = false;
        self.place_held = false;
        self.pending_toggle_fly = false;
        self.pending_hotbar = None;
        self.entities = EntityStore::new(seed ^ 0x5a43_2026);
        self.player_health = 20.0;
        // Fresh world, fresh per-world state: stored command text,
        // pending replay edits, behavior schedules, and time of day
        // must not leak from the previous seed's world.
        self.command_store.clear();
        self.command_edit_target = None;
        self.pending_replay_edits.clear();
        self.behavior = BehaviorEngine::new();
        self.due_updates.clear();
        self.day_ticks = 1000;
        if let Some(world_ref) = Some(&world) {
            let center = PhysicsVec3::new(
                f64::from(spawn.x) + 0.5,
                f64::from(spawn.y),
                f64::from(spawn.z) + 0.5,
            );
            // Morning spawn: passives only. Zombies are night spawns
            // (see tick loop) and hostile natural spawning enforces an
            // 18-block exclusion zone around the player, so nothing
            // hostile materialises in the player's face at spawn.
            let pigs = self.entities.spawn_natural_kind_around(
                EntityKind::Pig,
                center,
                28.0,
                8,
                world_ref,
                &self.registry,
            );
            let villagers = self.entities.spawn_natural_kind_around(
                EntityKind::Villager,
                center,
                28.0,
                4,
                world_ref,
                &self.registry,
            );
            println!(
                "[entities] spawned {} pigs + {} villagers around spawn; zombies come at night",
                pigs.spawned.len(),
                villagers.spawned.len()
            );
        }
        self.world = Some(world);
        self.camera = Camera::new(
            Vec3::new(
                spawn.x as f32 + 0.5,
                spawn.y as f32 + 1.62,
                spawn.z as f32 + 0.5,
            ),
            self.look_yaw as f32,
            self.look_pitch as f32,
        );

        let geom = renderer.geometry_stats();
        let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
        println!(
            "=== SEED: 0x{seed:016x} ({seed}) | history={} | R=next, Shift+R=random, Backspace/B=prev, G=type ===",
            self.seeds.history_len()
        );
        println!(
            "World ready in {elapsed_ms:.1} ms | chunks={} ({side}x{side}) | non-empty sections={}",
            chunks.len(),
            geom.sections
        );
        println!(
            "  Quads: opaque={} cutout={} translucent={} fluid={} | vertices={} | geometry={:.2} MiB (V={:.2}, I={:.2})",
            geom.opaque_quads,
            geom.cutout_quads,
            geom.translucent_quads,
            geom.fluid_quads,
            geom.total_vertices,
            geom.total_mib(),
            geom.vertex_bytes as f64 / (1024.0 * 1024.0),
            geom.index_bytes as f64 / (1024.0 * 1024.0),
        );
        self.update_window_title();
    }

    fn print_controls() {
        println!("PLAY (default): click window to capture mouse, Esc releases it");
        println!("  Mouse           : Look | Left click break | Right click place");
        println!("  W / A / S / D   : Move | Space jump/swim | Shift sprint | Ctrl/C sneak");
        println!("  F               : Toggle fly mode | 1-9 / wheel: hotbar slot");
        println!("  F4              : Toggle Survival (timed mining/drops/inventory) / Creative");
        println!("  X               : Craft first available recipe (tools/slab need crafting table near)");
        println!("  V               : Toggle free-fly camera (drag look, wheel speed)");
        println!("Seed Controls (also pass --seed <decimal | 0xHEX | \"text\"> on CLI):");
        println!("  R               : Next seed (seed + 1) | Shift+R random | B previous");
        println!("  G               : Type a custom seed in-window (Enter=apply, Esc=cancel)");
        println!("  T day/night | P screenshot.ppm | F3 stats | Esc release mouse / quit");
        println!("  / command (help, tp, time, gamemode, give, setblock, fill, seed, say)");
        println!("  U edit targeted command block (slot 7; lever slot 5, wire slot 6)");
        println!("  Mobs spawn around you; left-click hits them; /summon pig|zombie|villager");
        println!("  F5 save world to saves/world.zcsave, F9 load it");
        println!("  F6 start/stop recording to saves/replay.zcrep, F7 playback (Space play/pause, arrows scrub)");
        println!("  Esc pause menu, E creative inventory (search + click to pick), F3 debug line");
    }

    fn set_captured(&mut self, capture: bool) {
        let Some(window) = self.window.as_ref() else {
            return;
        };
        if capture {
            let grabbed = window
                .set_cursor_grab(CursorGrabMode::Locked)
                .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined))
                .is_ok();
            if grabbed {
                window.set_cursor_visible(false);
                self.captured = true;
            }
        } else {
            let _ = window.set_cursor_grab(CursorGrabMode::None);
            window.set_cursor_visible(true);
            self.captured = false;
            self.break_held = false;
            self.place_held = false;
        }
        self.update_window_title();
    }

    fn hotbar_hud(&self) -> Option<HudState> {
        if !self.play_mode {
            return None;
        }
        let sim = self.sim.as_ref()?;
        // Delegate to the mesher's tile table so every inventory pick
        // (glass, torch, obsidian, chain/repeat command blocks, ...)
        // shows its real tile instead of the magenta MISSING checkerboard.
        let tile_for = |state: BlockStateId| tiles::tile_for_face(state, Direction::South);
        let player = sim.player();
        Some(HudState {
            selected_slot: player.selected_slot,
            hotbar_tiles: player.hotbar.map(tile_for),
        })
    }

    /// Runs fixed 20 TPS sim ticks for this frame: player step, behavior
    /// scheduled updates (fluid flow, falling blocks) drained from the sim
    /// queue, then relight and remesh exactly the sections edits dirtied.
    #[allow(clippy::too_many_lines)] // composition root tick wiring
    fn step_play(&mut self, frame_dt: f64) {
        let ticks = self.accumulator.advance(frame_dt);
        if ticks == 0 {
            return;
        }
        // Unified (pos, old, new) edit list from sim + behavior.
        let mut edits: Vec<(zc_world::BlockPos, BlockStateId, BlockStateId)> = Vec::new();
        let mut triggers: Vec<zc_world::BlockPos> = Vec::new();
        for tick_index in 0..ticks {
            let edits_start = edits.len();
            // Day cycle advances with sim time; day length from settings.
            let day_len = self.ui_settings.day_length_ticks.max(1);
            self.day_ticks = (self.day_ticks + 1) % day_len;
            self.target_day_factor = if self.day_ticks < day_len / 2 {
                1.0
            } else {
                0.0
            };
            self.attack_cooldown_ticks = self.attack_cooldown_ticks.saturating_sub(1);
            self.hurt_cooldown_ticks = self.hurt_cooldown_ticks.saturating_sub(1);
            // Hold-to-attack: a landed swing suppresses block breaking
            // for that tick (Minecraft: you hit the mob, not the wall
            // behind it).
            let mut suppress_break = false;
            if self.break_held && self.attack_cooldown_ticks == 0 && self.attack_entity() {
                self.attack_cooldown_ticks = 10;
                suppress_break = true;
            }
            let input = InputFrame {
                forward: self.play_keys.forward,
                back: self.play_keys.back,
                left: self.play_keys.left,
                right: self.play_keys.right,
                jump: self.play_keys.jump,
                sprint: self.play_keys.sprint,
                sneak: self.play_keys.sneak,
                yaw: self.look_yaw,
                pitch: self.look_pitch,
                break_held: self.break_held && !suppress_break && !self.survival,
                place_held: self.place_held,
                hotbar_select: if tick_index == 0 {
                    self.pending_hotbar.take()
                } else {
                    None
                },
                toggle_fly: tick_index == 0 && std::mem::take(&mut self.pending_toggle_fly),
            };
            let (Some(sim), Some(world)) = (self.sim.as_mut(), self.world.as_mut()) else {
                return;
            };
            let active_slot = input.hotbar_select.unwrap_or(sim.player().selected_slot);
            sim.set_held_use_item(held_use_item_for(&self.inventory, active_slot));
            let report = sim.step(world, &self.registry, &input);
            for edit in &report.edits {
                edits.push((edit.pos, edit.old_state, edit.new_state));
                let imm = self
                    .behavior
                    .immediate_neighbor_update(world, &self.registry, edit.pos);
                for ie in &imm.edits {
                    edits.push((ie.pos, ie.old_state, ie.new_state));
                }
                for req in imm.schedule {
                    let _ = sim.schedule_update(req.pos, req.delay_ticks, req.priority);
                }
                for (dpos, key) in imm.drops {
                    if let Some(item_id) = item_by_key(key) {
                        let center = PhysicsVec3::new(
                            f64::from(dpos.x) + 0.5,
                            f64::from(dpos.y) + 0.25,
                            f64::from(dpos.z) + 0.5,
                        );
                        let _ = self.entities.spawn_item_drop(center, item_id.0, 1);
                    }
                }
            }
            // Survival: placing/merging consumes the held stack; use-on-block
            // applies tool wear or item consumption; mining is timed by tool/hardness.
            // Wave 3: open container / furnace / ender chest grid overlay on right-click.
            if let Some((action, _)) = report.use_action {
                match action {
                    zc_sim::UseAction::OpenContainer => {
                        if let Some(pos) = report.interacted_pos {
                            let state = world.get_block(pos);
                            if state == zc_registry::builtin::ENDER_CHEST {
                                let slots = sim
                                    .ender_chest()
                                    .iter()
                                    .map(|s| s.as_ref().map(|st| (st.item_key.clone(), st.count)))
                                    .collect();
                                self.ui.open_container("Ender Chest", slots);
                            } else if let Some(zc_world::BlockEntity::Container {
                                kind,
                                slots,
                                ..
                            }) = world.block_entity(pos)
                            {
                                let snap = slots
                                    .iter()
                                    .map(|s| s.as_ref().map(|st| (st.item_key.clone(), st.count)))
                                    .collect();
                                self.ui.open_container(format!("{kind:?}"), snap);
                            }
                        }
                    }
                    zc_sim::UseAction::OpenFurnace => {
                        if let Some(pos) = report.interacted_pos {
                            if let Some(zc_world::BlockEntity::Furnace {
                                kind,
                                input,
                                fuel,
                                output,
                                ..
                            }) = world.block_entity(pos)
                            {
                                let snap = vec![
                                    input.as_ref().map(|st| (st.item_key.clone(), st.count)),
                                    fuel.as_ref().map(|st| (st.item_key.clone(), st.count)),
                                    output.as_ref().map(|st| (st.item_key.clone(), st.count)),
                                ];
                                self.ui.open_container(format!("{kind:?}"), snap);
                            }
                        }
                    }
                    _ => {}
                }
            }
            if self.survival {
                let slot = usize::from(sim.player().selected_slot);
                if let Some((_action, cost)) = report.use_action {
                    match cost {
                        UseCost::None => {}
                        UseCost::Durability => {
                            if self.inventory.damage_tool(slot) {
                                println!("[items] Tool broke!");
                                sync_hotbar(&self.inventory, sim);
                            }
                        }
                        UseCost::ConsumeOne => {
                            self.inventory.consume_one(slot);
                            sync_hotbar(&self.inventory, sim);
                        }
                    }
                } else if matches!(report.place_result, Some(ActionOutcome::Succeeded(_))) {
                    self.inventory.consume_one(slot);
                    sync_hotbar(&self.inventory, sim);
                }
                if self.break_held && !suppress_break {
                    let eye = sim.player().eye_position();
                    let dir = sim.player().look_direction();
                    match raycast(world, &self.registry, eye, dir, 5.0) {
                        Some(hit) => {
                            let def = self.registry.get(hit.block_state).copied();
                            let slot = usize::from(sim.player().selected_slot);
                            let held = self.inventory.slots[slot].and_then(|st| item_def(st.item));
                            let needed = def.and_then(|d| break_ticks(&d, held));
                            match (def, needed) {
                                (Some(def), Some(needed)) if def.is_breakable() => {
                                    let progress = match self.mining {
                                        Some((pos, state, p))
                                            if pos == hit.block_pos && state == hit.block_state =>
                                        {
                                            p + 1
                                        }
                                        _ => 1,
                                    };
                                    if progress >= needed {
                                        self.mining = None;
                                        if world
                                            .set_block(
                                                hit.block_pos,
                                                BlockStateId::AIR,
                                                &self.registry,
                                            )
                                            .is_ok()
                                        {
                                            edits.push((
                                                hit.block_pos,
                                                hit.block_state,
                                                BlockStateId::AIR,
                                            ));
                                            let imm = self.behavior.immediate_neighbor_update(
                                                world,
                                                &self.registry,
                                                hit.block_pos,
                                            );
                                            for ie in &imm.edits {
                                                edits.push((ie.pos, ie.old_state, ie.new_state));
                                            }
                                            for req in imm.schedule {
                                                let _ = sim.schedule_update(
                                                    req.pos,
                                                    req.delay_ticks,
                                                    req.priority,
                                                );
                                            }
                                            for (dpos, key) in imm.drops {
                                                if let Some(item_id) = item_by_key(key) {
                                                    let c = PhysicsVec3::new(
                                                        f64::from(dpos.x) + 0.5,
                                                        f64::from(dpos.y) + 0.25,
                                                        f64::from(dpos.z) + 0.5,
                                                    );
                                                    let _ = self
                                                        .entities
                                                        .spawn_item_drop(c, item_id.0, 1);
                                                }
                                            }
                                            let center = PhysicsVec3::new(
                                                f64::from(hit.block_pos.x) + 0.5,
                                                f64::from(hit.block_pos.y) + 0.25,
                                                f64::from(hit.block_pos.z) + 0.5,
                                            );
                                            let loot = resolve_loot(&def, held, &mut |b| {
                                                u64::from(sim.rng_mut().next_bounded(b as u32))
                                            });
                                            for (item, count) in loot {
                                                let _ = self
                                                    .entities
                                                    .spawn_item_drop(center, item.0, count);
                                            }
                                            if self.inventory.damage_tool(slot) {
                                                println!("[items] Tool broke!");
                                                sync_hotbar(&self.inventory, sim);
                                            }
                                        }
                                    } else {
                                        self.mining =
                                            Some((hit.block_pos, hit.block_state, progress));
                                    }
                                }
                                _ => self.mining = None,
                            }
                        }
                        None => self.mining = None,
                    }
                } else {
                    self.mining = None;
                }
            }
            // Entities tick with the player position for zombie AI.
            {
                let player_feet = sim.player().feet;
                self.entity_events.clear();
                self.entities.tick(
                    world,
                    &self.registry,
                    Some(player_feet),
                    &mut self.entity_events,
                );
                let events_snapshot = self.entity_events.clone();
                for event in &events_snapshot {
                    match event {
                        EntityEvent::AttackPlayer { damage, .. } => {
                            if self.hurt_cooldown_ticks > 0 {
                                continue;
                            }
                            self.hurt_cooldown_ticks = 10;
                            self.player_health -= damage;
                            println!(
                                "[entities] Zombie hit you for {damage} (health {:.0}/20)",
                                self.player_health.max(0.0)
                            );
                            if self.player_health <= 0.0 && self.ui.screen != Screen::Death {
                                println!("[entities] You died!");
                                self.player_health = 0.0;
                                self.ui.open_screen(Screen::Death);
                                // Inline clear: sim/world are borrowed here.
                                self.play_keys = PlayKeys::default();
                                self.break_held = false;
                                self.place_held = false;
                            }
                        }
                        EntityEvent::FallingLanded { pos, state, .. } => {
                            let cell =
                                zc_world::BlockPos::new(pos.x as i32, pos.y as i32, pos.z as i32);
                            let state = BlockStateId::new(*state);
                            let old = world.get_block(cell);
                            if world.set_block(cell, state, &self.registry).is_ok() {
                                edits.push((cell, old, state));
                                for req in
                                    self.behavior.neighbor_changed(&self.registry, world, cell)
                                {
                                    let _ =
                                        sim.schedule_update(req.pos, req.delay_ticks, req.priority);
                                }
                            }
                        }
                        EntityEvent::FallingBroke { pos, state, .. } => {
                            // Occupant survives; block breaks into its
                            // own item with NO loot roll (gravel: no flint).
                            if let Some(def) = self.registry.get(BlockStateId::new(*state)) {
                                if let Some(item) = item_by_key(def.key) {
                                    let _ = self.entities.spawn_item_drop(*pos, item.0, 1);
                                }
                            }
                        }
                        EntityEvent::Died { kind, pos, .. } => {
                            println!(
                                "[entities] {kind:?} died at ({:.0}, {:.0}, {:.0})",
                                pos.x, pos.y, pos.z
                            );
                        }
                        _ => {}
                    }
                }
            }
            // Suffocation: eye inside an opaque full cube (e.g. sand
            // landed on your head) = 1 HP per 10 ticks (Minecraft).
            if self.survival && sim.tick() % 10 == 0 {
                let eye = sim.player().eye_position();
                let cell = zc_world::BlockPos::new(
                    eye.x.floor() as i32,
                    eye.y.floor() as i32,
                    eye.z.floor() as i32,
                );
                let suffocating = self
                    .registry
                    .get(world.get_block(cell))
                    .is_some_and(|d| d.opacity >= 15 && d.has_collision);
                if suffocating && self.player_health > 0.0 {
                    self.player_health -= 1.0;
                    println!(
                        "[survival] Suffocating! health {:.0}/20",
                        self.player_health.max(0.0)
                    );
                }
            }
            // Lava: feet or eye in lava = 4 HP per 10 ticks
            // (Minecraft 4 damage per half second; fire ticks later).
            if self.survival && sim.tick() % 10 == 0 && self.player_health > 0.0 {
                let feet = sim.player().feet;
                let eye = sim.player().eye_position();
                let in_lava = [feet, eye].iter().any(|p| {
                    let cell = zc_world::BlockPos::new(
                        p.x.floor() as i32,
                        p.y.floor() as i32,
                        p.z.floor() as i32,
                    );
                    builtin::fluid_kind(world.get_block(cell)) == Some(builtin::FluidKind::Lava)
                });
                if in_lava {
                    self.player_health -= 4.0;
                    println!(
                        "[survival] Burning in lava! health {:.0}/20",
                        self.player_health.max(0.0)
                    );
                }
            }
            // Item pickup into inventory.
            if self.survival {
                let feet = sim.player().feet;
                for (item_id, count) in self.entities.collect_item_drops(feet) {
                    let leftover = self
                        .inventory
                        .add(ItemStack::new(zc_items::ItemId(item_id), count));
                    if let Some(def) = item_def(zc_items::ItemId(item_id)) {
                        println!("[items] Picked up {count}x {}", def.key);
                    }
                    if let Some(left) = leftover {
                        let _ = self.entities.spawn_item_drop(feet, left.item.0, left.count);
                    }
                }
                sync_hotbar(&self.inventory, sim);
            }
            // Drain due behavior updates; cap per tick so a huge fluid
            // cascade cannot spiral the frame (leftovers stay queued).
            let mut budget = 8192_usize;
            loop {
                self.due_updates.clear();
                sim.take_due_updates(&mut self.due_updates);
                if self.due_updates.is_empty() || budget == 0 {
                    break;
                }
                let mut due = std::mem::take(&mut self.due_updates);
                for update in due.drain(..) {
                    if budget == 0 {
                        // Re-queue the remainder for the next tick.
                        let _ = sim.schedule_update(update.pos, 1, update.priority);
                        continue;
                    }
                    budget -= 1;
                    let outcome = self.behavior.scheduled_update(
                        world,
                        &self.registry,
                        update.pos,
                        sim.tick(),
                    );
                    for edit in outcome.edits {
                        edits.push((edit.pos, edit.old_state, edit.new_state));
                    }
                    for req in outcome.schedule {
                        let _ = sim.schedule_update(req.pos, req.delay_ticks, req.priority);
                    }
                    triggers.extend(outcome.triggers);
                    for (pos, key) in outcome.drops {
                        if let Some(item) = item_by_key(key) {
                            let center = PhysicsVec3::new(
                                f64::from(pos.x) + 0.5,
                                f64::from(pos.y) + 0.25,
                                f64::from(pos.z) + 0.5,
                            );
                            let _ = self.entities.spawn_item_drop(center, item.0, 1);
                        }
                    }
                    for spawn in outcome.falling_spawns {
                        let center = PhysicsVec3::new(
                            f64::from(spawn.pos.x) + 0.5,
                            f64::from(spawn.pos.y),
                            f64::from(spawn.pos.z) + 0.5,
                        );
                        let _ = self.entities.spawn_falling_block(center, spawn.state.get());
                    }
                }
                // Keep the allocation for the next drain (roast D4).
                self.due_updates = due;
            }

            // Random ticks (grass spread/decay; leaves later): sim
            // samples 3 positions/section/tick like Minecraft
            // randomTickSpeed 3, behavior acts only on random_tick
            // schema rows. Sky darkening 0 noon -> 11 midnight.
            {
                let chunks = world.sorted_chunk_positions();
                let positions = sim.next_random_ticks(&chunks);
                let sky_darkening = ((1.0 - self.target_day_factor) * 11.0).round() as u8;
                for pos in positions {
                    let outcome = self.behavior.random_tick(
                        world,
                        &self.registry,
                        pos,
                        sky_darkening,
                        &mut |bound| u64::from(sim.rng_mut().next_bounded(bound as u32)),
                    );
                    for (pos, key) in outcome.drops {
                        if let Some(item) = item_by_key(key) {
                            let center = PhysicsVec3::new(
                                f64::from(pos.x) + 0.5,
                                f64::from(pos.y) + 0.25,
                                f64::from(pos.z) + 0.5,
                            );
                            let _ = self.entities.spawn_item_drop(center, item.0, 1);
                        }
                    }
                    for edit in outcome.edits {
                        // Leaves decay drops the same loot table as mining.
                        if builtin::is_leaves(edit.old_state) && edit.new_state.is_air() {
                            if let Some(def) = self.registry.get(edit.old_state).copied() {
                                let loot = resolve_loot(&def, None, &mut |b| {
                                    u64::from(sim.rng_mut().next_bounded(b as u32))
                                });
                                let center = PhysicsVec3::new(
                                    f64::from(edit.pos.x) + 0.5,
                                    f64::from(edit.pos.y) + 0.25,
                                    f64::from(edit.pos.z) + 0.5,
                                );
                                for (item, count) in loot {
                                    let _ = self.entities.spawn_item_drop(center, item.0, count);
                                }
                            }
                        }
                        edits.push((edit.pos, edit.old_state, edit.new_state));
                        for req in self
                            .behavior
                            .neighbor_changed(&self.registry, world, edit.pos)
                        {
                            let _ = sim.schedule_update(req.pos, req.delay_ticks, req.priority);
                        }
                    }
                }
            }

            // Replay recording: one delta frame per sim tick.
            if self.recorder.is_some() {
                self.record_tick += 1;
                let tick = self.record_tick;
                let player = sim.player();
                let frame = ReplayFrame {
                    tick,
                    day_ticks: self.day_ticks,
                    player: PlayerFrame {
                        feet: [player.feet.x, player.feet.y, player.feet.z],
                        yaw: self.look_yaw,
                        pitch: self.look_pitch,
                        fly: player.mode == MoveMode::Fly,
                        selected_slot: player.selected_slot,
                        health: self.player_health,
                    },
                    entities: self
                        .entities
                        .snapshots()
                        .map(|snap| EntityFrame {
                            id: snap.id.get(),
                            kind_key: snap.kind.key().to_owned(),
                            feet: [snap.feet.x, snap.feet.y, snap.feet.z],
                            yaw: snap.yaw,
                            health: snap.health,
                            hurt_flash: snap.hurt_flash_ticks,
                        })
                        .collect(),
                    edits: {
                        let mut frame_edits = std::mem::take(&mut self.pending_replay_edits);
                        frame_edits.extend(edits[edits_start..].iter().filter_map(
                            |(pos, _old, new_state)| {
                                self.registry.get(*new_state).map(|def| BlockEditFrame {
                                    pos: *pos,
                                    new_state_key: def.key.to_owned(),
                                })
                            },
                        ));
                        frame_edits
                    },
                };
                if let Some(recorder) = self.recorder.as_mut() {
                    if let Err(err) = recorder.push_frame(frame) {
                        println!("[replay] Recording stopped: {err}");
                        self.recorder = None;
                    }
                }
                if tick.is_multiple_of(600) && self.recorder.is_some() {
                    // Checkpoint after this tick; frame edits at the
                    // checkpoint tick are already inside the save.
                    let meta = SaveMetadata {
                        seed: self.seeds.current(),
                        day_ticks: self.day_ticks,
                        game_tick: sim.tick(),
                        player: PlayerSave {
                            feet: [player.feet.x, player.feet.y, player.feet.z],
                            velocity: [player.velocity.x, player.velocity.y, player.velocity.z],
                            yaw: self.look_yaw,
                            pitch: self.look_pitch,
                            fly: player.mode == MoveMode::Fly,
                            selected_slot: player.selected_slot,
                            hotbar: player.hotbar,
                            health: self.player_health,
                        },
                    };
                    let commands: Vec<CommandBlockSave> = self
                        .command_store
                        .iter()
                        .map(|(pos, command)| CommandBlockSave {
                            pos: [pos.x, pos.y, pos.z],
                            command: command.clone(),
                        })
                        .collect();
                    let entities: Vec<EntitySave> = self
                        .entities
                        .snapshots()
                        .map(|snap| EntitySave {
                            kind_key: snap.kind.key().to_owned(),
                            feet: [snap.feet.x, snap.feet.y, snap.feet.z],
                            yaw: snap.yaw,
                            health: snap.health,
                        })
                        .collect();
                    if let Ok(bytes) =
                        zc_save::save_world(world, &self.registry, &meta, &commands, &entities)
                    {
                        if let Some(recorder) = self.recorder.as_mut() {
                            let _ = recorder.push_checkpoint(tick, bytes);
                        }
                    }
                }
            }
        }
        self.apply_world_edits(&edits);
        // Command block triggers execute after the tick's edits land;
        // cap per frame so repeat blocks cannot spiral the frame.
        for pos in triggers.into_iter().take(256) {
            self.fire_command_block(pos);
        }
    }

    /// Executes the stored command of the command block at `pos`, then
    /// walks facing chain command blocks (cap 64, cycle-guarded).
    fn fire_command_block(&mut self, pos: zc_world::BlockPos) {
        let mut current = pos;
        let mut visited: HashSet<zc_world::BlockPos> = HashSet::new();
        for _ in 0..64 {
            if !visited.insert(current) {
                println!("[cmd] chain cycle stopped at {current}");
                return;
            }
            let Some(state) = self.world.as_ref().map(|w| w.get_block(current)) else {
                return;
            };
            if !builtin::is_command_block(state) {
                return;
            }
            let facing = builtin::command_block_facing(state).unwrap_or(3);
            let text = self
                .command_store
                .get(&current)
                .cloned()
                .unwrap_or_else(|| "say command block".to_owned());
            let (yaw, pitch) = facing_look_angles(facing);
            let ctx = ViewerCaller {
                name: "@",
                permission: PermissionLevel::GAMEMASTER,
                self_target: false,
                pos: Pos3::new(
                    f64::from(current.x) + 0.5,
                    f64::from(current.y) + 0.5,
                    f64::from(current.z) + 0.5,
                ),
                yaw,
                pitch,
                seed: self.seeds.current(),
                day_ticks: self.day_ticks,
            };
            println!("[cmd] {current} runs: {text}");
            self.execute_command_text(&text, &ctx);
            // Chain: next cell along facing must be a chain block.
            let (dx, dy, dz) = facing_offset(facing);
            let next = zc_world::BlockPos::new(current.x + dx, current.y + dy, current.z + dz);
            let next_is_chain = self.world.as_ref().is_some_and(|w| {
                builtin::command_block_kind(w.get_block(next)) == Some(builtin::COMMAND_KIND_CHAIN)
            });
            if !next_is_chain {
                return;
            }
            current = next;
        }
        println!("[cmd] chain length cap (64) reached");
    }

    /// Relights and remeshes after committed world edits (sim ticks,
    /// behavior outcomes, or `/setblock`/`/fill` command edits).
    fn apply_world_edits(&mut self, edits: &[(zc_world::BlockPos, BlockStateId, BlockStateId)]) {
        if edits.is_empty() {
            return;
        }
        let Some(world) = self.world.as_mut() else {
            return;
        };
        relight_edits(&mut self.lighting, &self.registry, world, edits);
        let Some(renderer) = self.renderer.as_mut() else {
            return;
        };
        for spos in world.consume_dirty() {
            match world.build_section_snapshot(spos) {
                Ok(snap) => {
                    let mesh = self.mesher.mesh_section(&snap, &self.registry);
                    if mesh.is_empty() {
                        renderer.remove_section(spos);
                    } else {
                        renderer.upload_section(mesh);
                    }
                }
                Err(_) => renderer.remove_section(spos),
            }
        }
    }

    /// Melee swing: damage the nearest mob roughly under the crosshair
    /// within 4.5 blocks (5 HP, knockback from the eye). Returns true
    /// when a swing landed. Cone is generous (dot > 0.80, ~37 degrees)
    /// because placeholder box mobs have no real hitbox yet; a block
    /// between eye and mob blocks the swing (line of sight).
    fn attack_entity(&mut self) -> bool {
        let Some(sim) = self.sim.as_ref() else {
            return false;
        };
        let eye = sim.player().eye_position();
        let dir = sim.player().look_direction();
        let mut best: Option<(zc_entities::EntityId, f64)> = None;
        for snap in self.entities.snapshots() {
            let center = PhysicsVec3::new(snap.feet.x, snap.feet.y + 0.9, snap.feet.z);
            let to = PhysicsVec3::new(center.x - eye.x, center.y - eye.y, center.z - eye.z);
            let dist = (to.x * to.x + to.y * to.y + to.z * to.z).sqrt();
            if dist > 4.5 || dist < 1e-6 {
                continue;
            }
            let dot = (to.x * dir.x + to.y * dir.y + to.z * dir.z) / dist;
            if dot <= 0.80 || !best.is_none_or(|(_, d)| dist < d) {
                continue;
            }
            if let Some(world) = self.world.as_ref() {
                let to_dir = PhysicsVec3::new(to.x / dist, to.y / dist, to.z / dist);
                if let Some(hit) = raycast(world, &self.registry, eye, to_dir, dist) {
                    if hit.distance < dist - 0.3 {
                        continue;
                    }
                }
            }
            best = Some((snap.id, dist));
        }
        if let Some((id, _)) = best {
            let outcome = self
                .entities
                .damage(id, 5.0, DamageSource::Attack { origin: eye });
            if let Ok(outcome) = outcome {
                println!(
                    "[entities] Hit mob: {:.0} HP left{}",
                    outcome.remaining_health,
                    if outcome.died { " (killed)" } else { "" }
                );
            }
            true
        } else {
            false
        }
    }

    /// Placeholder mob bodies: shaded boxes (body + head) per snapshot.
    fn entity_boxes(&self) -> Vec<EntityBox> {
        let mut boxes = Vec::new();
        // Playback renders recorded entity frames; live play renders
        // the entity store. Both normalize to (kind, feet, yaw, flash).
        let tick_phase = (self.sim.as_ref().map_or(0, zc_sim::Sim::tick) % 10_000) as f32 * 0.25;
        let snaps: Vec<(EntityKind, Option<MobKind>, PhysicsVec3, f64, u8, bool)> =
            if self.playback.is_some() {
                self.playback_entities
                    .iter()
                    .map(|e| {
                        let mob_k = MobKind::from_key(&e.kind_key);
                        (
                            EntityKind::from_key(&e.kind_key).unwrap_or(EntityKind::Mob),
                            mob_k,
                            PhysicsVec3::new(e.feet[0], e.feet[1], e.feet[2]),
                            e.yaw,
                            e.hurt_flash,
                            false,
                        )
                    })
                    .collect()
            } else {
                self.entities
                    .snapshots()
                    .map(|snap| {
                        let is_baby = self
                            .entities
                            .extra(snap.id)
                            .is_some_and(zc_entities::MobExtra::is_baby);
                        (
                            snap.kind,
                            snap.mob_kind,
                            snap.feet,
                            snap.yaw,
                            snap.hurt_flash_ticks,
                            is_baby,
                        )
                    })
                    .collect()
            };
        for (kind, mob_kind, feet, yaw, hurt_flash, is_baby) in snaps {
            let resolved_mob = mob_kind.or(match kind {
                EntityKind::Pig => Some(MobKind::Pig),
                EntityKind::Zombie => Some(MobKind::Zombie),
                EntityKind::Villager => Some(MobKind::Villager),
                _ => None,
            });
            if let Some(mk) = resolved_mob {
                let parts = build_mob_model_boxes(
                    mk,
                    [feet.x as f32, feet.y as f32, feet.z as f32],
                    yaw as f32,
                    0.0,
                    0.0,
                    tick_phase,
                    is_baby,
                    hurt_flash > 0,
                );
                let pack_tex = self.entity_textures.get(mk.def().key);
                for (part_idx, part) in parts.into_iter().enumerate() {
                    let color = if hurt_flash > 0 {
                        part.color
                    } else if let Some(tex) = pack_tex {
                        let region = if part_idx == 1 {
                            tex.average_region_rgba(8, 8, 8, 10)
                        } else {
                            tex.average_region_rgba(22, 26, 8, 12)
                        };
                        region.unwrap_or(part.color)
                    } else {
                        part.color
                    };
                    boxes.push(EntityBox {
                        min: part.min,
                        max: part.max,
                        color,
                    });
                }
                continue;
            }
            Self::push_non_mob_boxes(&mut boxes, kind, feet, yaw, hurt_flash);
        }
        boxes
    }

    fn push_non_mob_boxes(
        boxes: &mut Vec<EntityBox>,
        kind: EntityKind,
        feet: PhysicsVec3,
        yaw: f64,
        hurt_flash: u8,
    ) {
        let (half, height, base_color): (f32, f32, [f32; 4]) = match kind {
            EntityKind::Pig => (0.45, 0.9, [0.95, 0.62, 0.70, 1.0]),
            EntityKind::Zombie => (0.3, 1.95, [0.25, 0.55, 0.30, 1.0]),
            EntityKind::Villager => (0.3, 1.95, [0.55, 0.40, 0.25, 1.0]),
            EntityKind::Mob => (0.3, 1.8, [0.65, 0.65, 0.65, 1.0]),
            EntityKind::ItemDrop => (0.125, 0.25, [0.9, 0.8, 0.3, 1.0]),
            EntityKind::FallingBlock => (0.49, 0.98, [0.85, 0.75, 0.55, 1.0]),
            EntityKind::Arrow => (0.15, 0.15, [0.95, 0.92, 0.75, 1.0]),
            EntityKind::EnderPearl => (0.125, 0.25, [0.10, 0.55, 0.50, 1.0]),
            EntityKind::XpOrb => (0.15, 0.15, [0.45, 0.95, 0.25, 1.0]),
        };
        let color = if hurt_flash > 0 {
            [1.0, 0.25, 0.25, 1.0]
        } else {
            base_color
        };
        let (fx, fy, fz) = (feet.x as f32, feet.y as f32, feet.z as f32);
        boxes.push(EntityBox {
            min: [fx - half, fy, fz - half],
            max: [fx + half, fy + height * 0.72, fz + half],
            color,
        });
        let head_half = half * 0.85;
        let look_x = yaw.sin() as f32 * half * 0.4;
        let look_z = -yaw.cos() as f32 * half * 0.4;
        boxes.push(EntityBox {
            min: [
                fx + look_x - head_half,
                fy + height * 0.72,
                fz + look_z - head_half,
            ],
            max: [
                fx + look_x + head_half,
                fy + height,
                fz + look_z + head_half,
            ],
            color: [
                (color[0] * 1.15).min(1.0),
                (color[1] * 1.15).min(1.0),
                (color[2] * 1.15).min(1.0),
                1.0,
            ],
        });
    }

    /// Save file path (relative to the working directory).
    fn save_path() -> PathBuf {
        PathBuf::from("saves").join("world.zcsave")
    }

    /// Encodes the current live state as zc-save bytes (shared by
    /// F5 save, replay checkpoints, and pre-playback capture).
    fn encode_save_bytes(&self) -> Option<Vec<u8>> {
        let (world, sim) = (self.world.as_ref()?, self.sim.as_ref()?);
        let player = sim.player();
        let meta = SaveMetadata {
            seed: self.seeds.current(),
            day_ticks: self.day_ticks,
            game_tick: sim.tick(),
            player: PlayerSave {
                feet: [player.feet.x, player.feet.y, player.feet.z],
                velocity: [player.velocity.x, player.velocity.y, player.velocity.z],
                yaw: self.look_yaw,
                pitch: self.look_pitch,
                fly: player.mode == MoveMode::Fly,
                selected_slot: player.selected_slot,
                hotbar: player.hotbar,
                health: self.player_health,
            },
        };
        let commands: Vec<CommandBlockSave> = self
            .command_store
            .iter()
            .map(|(pos, command)| CommandBlockSave {
                pos: [pos.x, pos.y, pos.z],
                command: command.clone(),
            })
            .collect();
        let entities: Vec<EntitySave> = self
            .entities
            .snapshots()
            .map(|snap| EntitySave {
                kind_key: snap.kind.key().to_owned(),
                feet: [snap.feet.x, snap.feet.y, snap.feet.z],
                yaw: snap.yaw,
                health: snap.health,
            })
            .collect();
        zc_save::save_world(world, &self.registry, &meta, &commands, &entities).ok()
    }

    /// F5: writes the world/player/commands/entities atomically
    /// (temp file + rename) to saves/world.zcsave.
    fn save_to_disk(&mut self) {
        if self.playback.is_some() {
            println!("[save] Exit playback (F7) before saving the live world.");
            return;
        }
        let (Some(_world), Some(_sim)) = (self.world.as_ref(), self.sim.as_ref()) else {
            println!("[save] No world to save yet.");
            return;
        };
        let commands_len = self.command_store.len();
        let entities_len = self.entities.snapshots().count();
        match self.encode_save_bytes() {
            Some(bytes) => {
                let path = Self::save_path();
                let tmp = path.with_extension("zcsave.tmp");
                let write = std::fs::create_dir_all("saves")
                    .and_then(|()| std::fs::write(&tmp, &bytes))
                    .and_then(|()| std::fs::rename(&tmp, &path));
                match write {
                    Ok(()) => println!(
                        "[save] Saved {} KiB to {} ({} commands, {} mobs)",
                        bytes.len() / 1024,
                        path.display(),
                        commands_len,
                        entities_len
                    ),
                    Err(err) => println!("[save] Write failed: {err}"),
                }
            }
            None => println!("[save] Encode failed."),
        }
    }

    /// F9: loads saves/world.zcsave, relights, remeshes, restores
    /// player/commands/entities.
    fn load_from_disk(&mut self) {
        if self.recorder.is_some() {
            println!("[replay] Stopping recording before load.");
            self.toggle_recording();
        }
        if self.playback.is_some() {
            self.toggle_playback();
        }
        let path = Self::save_path();
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(err) => {
                println!("[save] Cannot read {}: {err}", path.display());
                return;
            }
        };
        let loaded = match zc_save::load_world(&bytes, &self.registry) {
            Ok(loaded) => loaded,
            Err(err) => {
                println!("[save] Load failed (file kept): {err}");
                return;
            }
        };
        println!("[save] Loading {}", path.display());
        self.apply_loaded_save(loaded);
    }

    /// Applies a decoded save/replay state: relight, remesh,
    /// restore player/commands/entities.
    #[allow(clippy::too_many_lines)]
    fn apply_loaded_save(&mut self, loaded: zc_save::LoadedSave) {
        let mut world = loaded.world;
        let chunks = world.sorted_chunk_positions();
        self.lighting = LightEngine::new();
        let _ = self
            .lighting
            .relight_chunks(&mut world, &self.registry, &chunks);
        let _ = world.consume_dirty();
        if let Some(renderer) = self.renderer.as_mut() {
            renderer.clear_sections();
            let mut mesher = Mesher::with_capacity([2048, 256, 64, 256]);
            let section_count = i32::try_from(SECTION_COUNT).unwrap_or(16);
            for &cp in &chunks {
                for sy in 0..section_count {
                    let spos = cp.section_pos(sy);
                    if let Ok(snap) = world.build_section_snapshot(spos) {
                        let mesh = mesher.mesh_section(&snap, &self.registry);
                        if !mesh.is_empty() {
                            renderer.upload_section(mesh);
                        }
                    }
                }
            }
        }
        let meta = loaded.meta;
        self.day_ticks = meta.day_ticks % 24_000;
        self.target_day_factor = if self.day_ticks < 12_000 { 1.0 } else { 0.0 };
        self.look_yaw = meta.player.yaw;
        self.look_pitch = meta.player.pitch;
        self.player_health = meta.player.health.clamp(1.0, 20.0);
        let mut sim = Sim::new(
            PhysicsVec3::new(
                meta.player.feet[0],
                meta.player.feet[1],
                meta.player.feet[2],
            ),
            meta.seed,
        );
        {
            let player = sim.player_mut();
            player.velocity = PhysicsVec3::new(
                meta.player.velocity[0],
                meta.player.velocity[1],
                meta.player.velocity[2],
            );
            player.yaw = meta.player.yaw;
            player.pitch = meta.player.pitch;
            player.mode = if meta.player.fly {
                MoveMode::Fly
            } else {
                MoveMode::Walk
            };
            player.selected_slot = meta.player.selected_slot.min(8);
            player.hotbar = meta.player.hotbar;
        }
        self.sim = Some(sim);
        self.accumulator = TickAccumulator::new();
        self.command_store = loaded
            .commands
            .into_iter()
            .map(|entry| {
                (
                    zc_world::BlockPos::new(entry.pos[0], entry.pos[1], entry.pos[2]),
                    entry.command,
                )
            })
            .collect();
        self.entities = EntityStore::new(meta.seed ^ 0x5a43_2026);
        let mut restored = 0_usize;
        for entry in &loaded.entities {
            if let Some(kind) = EntityKind::from_key(&entry.kind_key) {
                if self
                    .entities
                    .spawn(
                        kind,
                        PhysicsVec3::new(entry.feet[0], entry.feet[1], entry.feet[2]),
                    )
                    .is_ok()
                {
                    restored += 1;
                }
            }
        }
        self.world = Some(world);
        println!(
            "[save] Loaded (seed {}, {} chunks, {} commands, {restored} mobs)",
            meta.seed,
            chunks.len(),
            self.command_store.len()
        );
        self.update_window_title();
    }

    /// F6: start/stop recording gameplay to saves/replay.zcrep.
    fn toggle_recording(&mut self) {
        if self.playback.is_some() {
            println!("[replay] Exit playback (F7) before recording.");
            return;
        }
        if let Some(recorder) = self.recorder.take() {
            match recorder.finish() {
                Ok(bytes) => {
                    let path = PathBuf::from("saves").join("replay.zcrep");
                    let write = std::fs::create_dir_all("saves")
                        .and_then(|()| std::fs::write(&path, &bytes));
                    match write {
                        Ok(()) => println!(
                            "[replay] Recorded {} ticks, {} KiB to {} (F7 to watch)",
                            self.record_tick,
                            bytes.len() / 1024,
                            path.display()
                        ),
                        Err(err) => println!("[replay] Write failed: {err}"),
                    }
                }
                Err(err) => println!("[replay] Recording failed: {err}"),
            }
            self.record_tick = 0;
            return;
        }
        let Some(checkpoint) = self.encode_save_bytes() else {
            println!("[replay] No world to record yet.");
            return;
        };
        let mut recorder = Recorder::new(600);
        if let Err(err) = recorder.push_checkpoint(0, checkpoint) {
            println!("[replay] Cannot start recording: {err}");
            return;
        }
        self.recorder = Some(recorder);
        self.record_tick = 0;
        println!("[replay] Recording... F6 again to stop and save.");
    }

    /// F7: enter/leave replay playback of saves/replay.zcrep.
    /// Entering captures the live world; leaving restores it.
    fn toggle_playback(&mut self) {
        if self.playback.take().is_some() {
            self.playback_playing = false;
            self.playback_entities.clear();
            if let Some(bytes) = self.pre_playback_save.take() {
                if let Ok(loaded) = zc_save::load_world(&bytes, &self.registry) {
                    self.apply_loaded_save(loaded);
                }
            }
            println!("[replay] Playback off, live world restored.");
            return;
        }
        if self.recorder.is_some() {
            println!("[replay] Stop recording (F6) before playback.");
            return;
        }
        let path = PathBuf::from("saves").join("replay.zcrep");
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(err) => {
                println!(
                    "[replay] Cannot read {}: {err} (record with F6 first)",
                    path.display()
                );
                return;
            }
        };
        match Replay::load(&bytes, &self.registry) {
            Ok(replay) => {
                println!(
                    "[replay] Playback: {} ticks ({:.1} s). Space play/pause, Left/Right scrub 1 s, F7 exit.",
                    replay.duration_ticks(),
                    replay.duration_ticks() as f64 / 20.0
                );
                self.pre_playback_save = self.encode_save_bytes();
                self.playback = Some(replay);
                self.playback_playing = true;
                self.playback_seek(0);
            }
            Err(err) => println!("[replay] Load failed: {err}"),
        }
    }

    /// Seeks playback to `tick` (clamped) and applies the state.
    fn playback_seek(&mut self, tick: u64) {
        let Some(replay) = self.playback.as_ref() else {
            return;
        };
        let tick = tick.min(replay.duration_ticks());
        if tick == replay.duration_ticks() {
            self.playback_playing = false;
        }
        let state = match replay.seek(tick) {
            Ok(state) => state,
            Err(err) => {
                println!("[replay] Seek failed: {err}");
                return;
            }
        };
        self.playback_tick = tick;
        self.playback_entities.clone_from(&state.entities);
        let player = state.player.clone();
        let loaded = zc_save::LoadedSave {
            world: state.world,
            meta: state.meta,
            commands: Vec::new(),
            entities: Vec::new(),
        };
        self.apply_loaded_save(loaded);
        self.day_ticks = state.day_ticks % 24_000;
        self.look_yaw = player.yaw;
        self.look_pitch = player.pitch;
        self.player_health = player.health.clamp(1.0, 20.0);
        if let Some(sim) = self.sim.as_mut() {
            let p = sim.player_mut();
            p.feet = PhysicsVec3::new(player.feet[0], player.feet[1], player.feet[2]);
            p.yaw = player.yaw;
            p.pitch = player.pitch;
            p.mode = if player.fly {
                MoveMode::Fly
            } else {
                MoveMode::Walk
            };
            p.selected_slot = player.selected_slot.min(8);
        }
    }

    /// Clears all held movement/mouse state so keys released while
    /// a menu was open cannot stick when gameplay resumes.
    fn clear_held_input(&mut self) {
        self.play_keys = PlayKeys::default();
        self.input = CameraInput::default();
        self.break_held = false;
        self.place_held = false;
        self.dragging = false;
    }

    /// Current window size in physical pixels.
    fn viewport_size(&self) -> (u32, u32) {
        self.window.as_ref().map_or((1280, 720), |w| {
            let size = w.inner_size();
            (size.width.max(1), size.height.max(1))
        })
    }

    /// Builds a zc-ui context from live viewer state and runs `f`.
    fn with_ui_ctx<R>(&self, f: impl FnOnce(&UiCtx<'_>) -> R) -> R {
        let (w, h) = self.viewport_size();
        let tile_for_state = |id: BlockStateId| tiles::tile_for_face(id, Direction::South);
        let (hotbar, selected_slot, position) =
            self.sim
                .as_ref()
                .map_or(([BlockStateId::AIR; 9], 0_u8, [0.0, 0.0, 0.0]), |sim| {
                    let player = sim.player();
                    (
                        player.hotbar,
                        player.selected_slot,
                        [player.feet.x, player.feet.y, player.feet.z],
                    )
                });
        let ctx = UiCtx {
            viewport_width: w,
            viewport_height: h,
            registry: &self.registry,
            tile_for_state: &tile_for_state,
            hotbar,
            selected_slot,
            health: self.player_health,
            settings: self.ui_settings,
            show_debug: self.show_debug,
            recording: self.recorder.is_some(),
            record_ticks: self.record_tick,
            playback: self.playback.is_some(),
            playback_tick: self.playback_tick,
            playback_duration: self.playback.as_ref().map_or(0, Replay::duration_ticks),
            fps: self.last_fps as f32,
            position,
            seed: self.seeds.current(),
            day_ticks: self.day_ticks,
            command_input: self.command_input.as_deref(),
            toast: None,
        };
        f(&ctx)
    }

    /// Feeds one event to zc-ui and applies the returned action.
    /// Keeps mouse capture in sync with screen openness.
    fn handle_ui_event(&mut self, event: UiEvent) {
        // Build ctx parts first (immutable borrows), then mutate ui,
        // then apply the action with full &mut self again.
        let (w, h) = self.viewport_size();
        let tile_for_state = |id: BlockStateId| tiles::tile_for_face(id, Direction::South);
        let (hotbar, selected_slot, position) =
            self.sim
                .as_ref()
                .map_or(([BlockStateId::AIR; 9], 0_u8, [0.0, 0.0, 0.0]), |sim| {
                    let player = sim.player();
                    (
                        player.hotbar,
                        player.selected_slot,
                        [player.feet.x, player.feet.y, player.feet.z],
                    )
                });
        let ctx = UiCtx {
            viewport_width: w,
            viewport_height: h,
            registry: &self.registry,
            tile_for_state: &tile_for_state,
            hotbar,
            selected_slot,
            health: self.player_health,
            settings: self.ui_settings,
            show_debug: self.show_debug,
            recording: self.recorder.is_some(),
            record_ticks: self.record_tick,
            playback: self.playback.is_some(),
            playback_tick: self.playback_tick,
            playback_duration: self.playback.as_ref().map_or(0, Replay::duration_ticks),
            fps: self.last_fps as f32,
            position,
            seed: self.seeds.current(),
            day_ticks: self.day_ticks,
            command_input: self.command_input.as_deref(),
            toast: None,
        };
        let action = self.ui.handle(event, &ctx);
        self.apply_ui_action(action);
        // Capture sync: menus need the cursor, gameplay captures it.
        if self.ui.screen != Screen::None && self.captured {
            self.set_captured(false);
        }
    }

    /// Executes one typed action from zc-ui.
    fn apply_ui_action(&mut self, action: UiAction) {
        match action {
            UiAction::None | UiAction::Resume | UiAction::OpenScreen(_) => {}
            UiAction::Save => self.save_to_disk(),
            UiAction::Load => self.load_from_disk(),
            UiAction::ToggleRecord => self.toggle_recording(),
            UiAction::TogglePlayback => self.toggle_playback(),
            UiAction::Quit => self.quit_requested = true,
            UiAction::Respawn => {
                self.player_health = 20.0;
                let gen = TerrainGenerator::new(self.seeds.current(), TerrainConfig::default());
                let spawn = gen.find_spawn();
                if let Some(sim) = self.sim.as_mut() {
                    let player = sim.player_mut();
                    player.feet = PhysicsVec3::new(
                        f64::from(spawn.x) + 0.5,
                        f64::from(spawn.y),
                        f64::from(spawn.z) + 0.5,
                    );
                    player.velocity = PhysicsVec3::ZERO;
                }
                println!("[ui] Respawned at spawn.");
            }
            UiAction::PickBlock { state } => {
                if let Some(sim) = self.sim.as_mut() {
                    let slot = usize::from(sim.player().selected_slot.min(8));
                    sim.player_mut().hotbar[slot] = state;
                }
                if let Some(def) = self.registry.get(state) {
                    println!("[ui] Hotbar slot now {}", def.key);
                }
            }
            UiAction::SelectSlot(slot) => {
                if let Some(sim) = self.sim.as_mut() {
                    sim.player_mut().selected_slot = slot.min(8);
                }
            }
            UiAction::SetFov(fov) => {
                self.ui_settings.fov_deg = fov;
                self.camera.fov_y = fov.to_radians();
            }
            UiAction::SetSensitivity(sens) => {
                self.ui_settings.sensitivity = sens;
            }
            UiAction::SetDayLength(ticks) => {
                self.ui_settings.day_length_ticks = ticks.max(1);
                self.day_ticks %= self.ui_settings.day_length_ticks;
            }
        }
    }

    /// Converts the zc-ui draw list into HUD vertices for this frame.
    fn build_ui_vertices(&self) -> Vec<HudVertex> {
        let (w, h) = self.viewport_size();
        let mut cmds: Vec<DrawCmd> = Vec::new();
        self.with_ui_ctx(|ctx| self.ui.draw(ctx, &mut cmds));
        let expanded = zc_ui::expand_text(&cmds);
        let (wf, hf) = (w as f32, h as f32);
        let mut out: Vec<HudVertex> = Vec::with_capacity(expanded.len() * 6);
        let mut quad = |x: f32, y: f32, qw: f32, qh: f32, uv: [f32; 4], color: [f32; 4]| {
            let ndc = |px: f32, py: f32| [px / wf * 2.0 - 1.0, 1.0 - py / hf * 2.0];
            let corners = [
                (ndc(x, y), [uv[0], uv[1]]),
                (ndc(x + qw, y), [uv[2], uv[1]]),
                (ndc(x + qw, y + qh), [uv[2], uv[3]]),
                (ndc(x, y), [uv[0], uv[1]]),
                (ndc(x + qw, y + qh), [uv[2], uv[3]]),
                (ndc(x, y + qh), [uv[0], uv[3]]),
            ];
            for (pos, uv) in corners {
                out.push(HudVertex { pos, uv, color });
            }
        };
        for cmd in &expanded {
            match *cmd {
                DrawCmd::Rect {
                    x,
                    y,
                    w: qw,
                    h: qh,
                    color,
                } => {
                    quad(x, y, qw, qh, [-1.0, -1.0, -1.0, -1.0], color);
                }
                DrawCmd::Tile {
                    x,
                    y,
                    size,
                    tile_id,
                } => {
                    // Atlas: 8x8 grid, 32px cells, 8px pad, 16px tile.
                    let tile = u32::from(tile_id).min(63);
                    let col = (tile % 8) as f32;
                    let row = (tile / 8) as f32;
                    let u0 = (col * 32.0 + 8.0) / 256.0;
                    let v0 = (row * 32.0 + 8.0) / 256.0;
                    let u1 = u0 + 16.0 / 256.0;
                    let v1 = v0 + 16.0 / 256.0;
                    quad(x, y, size, size, [u0, v0, u1, v1], [1.0, 1.0, 1.0, 1.0]);
                }
                DrawCmd::Text { .. } => {}
            }
        }
        out
    }

    /// Opens the command editor for the command block under the
    /// crosshair (U key); Enter saves, Esc cancels.
    fn open_command_block_editor(&mut self) {
        let Some(sim) = self.sim.as_ref() else {
            return;
        };
        let eye = sim.player().eye_position();
        let dir = sim.player().look_direction();
        let Some(world) = self.world.as_ref() else {
            return;
        };
        let hit = zc_physics::raycast(world, &self.registry, eye, dir, 5.0);
        match hit {
            Some(hit) if builtin::is_command_block(hit.block_state) => {
                let existing = self
                    .command_store
                    .get(&hit.block_pos)
                    .cloned()
                    .unwrap_or_else(|| "say hello".to_owned());
                self.play_keys = PlayKeys::default();
                self.command_edit_target = Some(hit.block_pos);
                self.command_input = Some(existing);
                println!(
                    "[cmd] Editing command block at {} (Enter=save, Esc=cancel)",
                    hit.block_pos
                );
                self.update_window_title();
            }
            _ => println!("[cmd] Look at a command block and press U to edit it."),
        }
    }

    /// Runs one typed `/` command through zc-commands and applies its
    /// messages, effects, and world edits (behavior wake-ups included).
    fn run_command(&mut self, text: &str) {
        // Viewer-level entity commands until zc-commands grows summon.
        let body = text.trim().trim_start_matches('/');
        if let Some(rest) = body.strip_prefix("summon") {
            let kind = match rest.trim() {
                "pig" => Some(EntityKind::Pig),
                "zombie" => Some(EntityKind::Zombie),
                "villager" => Some(EntityKind::Villager),
                _ => None,
            };
            match (kind, self.sim.as_ref()) {
                (Some(kind), Some(sim)) => {
                    let feet = sim.player().feet;
                    let dir = sim.player().look_direction();
                    let pos =
                        PhysicsVec3::new(feet.x + dir.x * 3.0, feet.y + 1.0, feet.z + dir.z * 3.0);
                    match self.entities.spawn(kind, pos) {
                        Ok(id) => println!("[entities] Summoned {kind:?} #{id:?}"),
                        Err(err) => println!("[entities] Summon failed: {err}"),
                    }
                }
                _ => println!("[cmd] Usage: /summon pig|zombie|villager"),
            }
            return;
        }
        let command = match parse(text) {
            Ok(command) => command,
            Err(err) => {
                println!("[cmd] {err}");
                return;
            }
        };
        let (pos, yaw, pitch) =
            self.sim
                .as_ref()
                .map_or((Pos3::new(0.0, 64.0, 0.0), 0.0, 0.0), |sim| {
                    let player = sim.player();
                    (
                        Pos3::new(player.feet.x, player.feet.y, player.feet.z),
                        player.yaw,
                        player.pitch,
                    )
                });
        let ctx = ViewerCaller {
            name: "mark",
            permission: PermissionLevel::OWNER,
            self_target: true,
            pos,
            yaw,
            pitch,
            seed: self.seeds.current(),
            day_ticks: self.day_ticks,
        };
        self.execute_parsed(&command, &ctx);
    }

    fn execute_command_text(&mut self, text: &str, ctx: &ViewerCaller) {
        match parse(text) {
            Ok(command) => self.execute_parsed(&command, ctx),
            Err(err) => println!("[cmd] {err}"),
        }
    }

    fn execute_parsed(&mut self, command: &zc_commands::Command, ctx: &ViewerCaller) {
        let Some(world) = self.world.as_mut() else {
            return;
        };
        let outcome = match execute(command, ctx, world, &self.registry) {
            Ok(outcome) => outcome,
            Err(err) => {
                println!("[cmd] {err}");
                return;
            }
        };
        for message in &outcome.messages {
            println!("[cmd] {message}");
        }
        for effect in &outcome.effects {
            self.apply_command_effect(effect);
        }
        if !outcome.edits.is_empty() {
            // Wake behavior (fluids, falling, redstone, TNT, pistons)
            // exactly like player edits, then relight/remesh.
            let edits: Vec<(zc_world::BlockPos, BlockStateId, BlockStateId)> = outcome
                .edits
                .iter()
                .map(|edit| (edit.pos, edit.old_state, edit.new_state))
                .collect();
            if let (Some(world), Some(sim)) = (self.world.as_ref(), self.sim.as_mut()) {
                for &(pos, _, _) in &edits {
                    for req in self.behavior.neighbor_changed(&self.registry, world, pos) {
                        let _ = sim.schedule_update(req.pos, req.delay_ticks, req.priority);
                    }
                }
            }
            if self.recorder.is_some() {
                for &(pos, _old, new_state) in &edits {
                    if let Some(def) = self.registry.get(new_state) {
                        self.pending_replay_edits.push(BlockEditFrame {
                            pos,
                            new_state_key: def.key.to_owned(),
                        });
                    }
                }
            }
            self.apply_world_edits(&edits);
        }
    }

    fn apply_command_effect(&mut self, effect: &CommandEffect) {
        match effect {
            CommandEffect::Teleport {
                pos, yaw, pitch, ..
            } => {
                if let Some(sim) = self.sim.as_mut() {
                    let player = sim.player_mut();
                    player.feet = PhysicsVec3::new(pos.x, pos.y, pos.z);
                    player.velocity = PhysicsVec3::ZERO;
                    if let Some(yaw) = yaw {
                        self.look_yaw = *yaw;
                    }
                    if let Some(pitch) = pitch {
                        self.look_pitch = *pitch;
                    }
                }
            }
            CommandEffect::TimeSet { ticks } => {
                self.day_ticks = ticks % 24_000;
                self.target_day_factor = if self.day_ticks < 12_000 { 1.0 } else { 0.0 };
            }
            CommandEffect::TimeAdd { ticks } => {
                self.day_ticks = (self.day_ticks + ticks) % 24_000;
                self.target_day_factor = if self.day_ticks < 12_000 { 1.0 } else { 0.0 };
            }
            CommandEffect::GamemodeChange { mode, .. } => {
                if let Some(sim) = self.sim.as_mut() {
                    sim.player_mut().mode = match mode {
                        Gamemode::Creative | Gamemode::Spectator => MoveMode::Fly,
                        Gamemode::Survival | Gamemode::Adventure => MoveMode::Walk,
                    };
                }
            }
            CommandEffect::GiveItem { block_state, .. } => {
                if let Some(sim) = self.sim.as_mut() {
                    let player = sim.player_mut();
                    let slot = usize::from(player.selected_slot);
                    player.hotbar[slot] = *block_state;
                }
            }
            CommandEffect::Broadcast { sender, message } => {
                println!("<{sender}> {message}");
            }
            CommandEffect::BlockDestroyed { pos, .. } => {
                println!("[cmd] destroyed block at {pos}");
            }
        }
    }

    fn print_stats_line(&self, fps: f64) {
        let s = self.last_stats;
        let mode = if self.target_day_factor > 0.5 {
            "Day"
        } else {
            "Night"
        };
        println!(
            "[stats] {fps:.1} FPS | draws={} (culled={}) | sections={} (culled={}) | tris={} | {mode} | seed=0x{:x} | pos=({:.1}, {:.1}, {:.1})",
            s.draw_calls_issued,
            s.draw_calls_culled,
            s.sections_drawn,
            s.sections_culled,
            s.triangles,
            self.seeds.current(),
            self.camera.position.x,
            self.camera.position.y,
            self.camera.position.z
        );
    }
}

impl ApplicationHandler for ViewerApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("ZaCraftntion R5 | Initializing...")
            .with_inner_size(LogicalSize::new(self.args.width, self.args.height));

        let window = match event_loop.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                self.fatal_error = Some(format!("failed to create window: {e}"));
                event_loop.exit();
                return;
            }
        };

        let phys = window.inner_size();
        let cfg = RendererConfig::for_chunk_radius(self.args.radius);
        match Renderer::new_blocking_with_atlas(
            Arc::clone(&window),
            phys.width,
            phys.height,
            cfg,
            &self.atlas,
        ) {
            Ok(renderer) => {
                let info = renderer.adapter_summary();
                println!(
                    "ZaCraftntion R5 Playable Viewer | Adapter: {} | Backend: {} | Type: {} | Format: {}",
                    info.name, info.backend, info.device_type, info.surface_format
                );
                if let Some(pack) = &self.pack_summary {
                    println!(
                        "Resource pack: {} | Licence: {} | Tiles: {} replaced, {} procedural fallback",
                        pack.name, pack.license, pack.replaced_count, pack.fallback_count
                    );
                } else {
                    println!(
                        "Resource pack: procedural default (0 replaced, {} procedural)",
                        self.atlas.tile_count
                    );
                }
                Self::print_controls();
                self.renderer = Some(renderer);
                self.window = Some(window);
                self.build_and_upload_world();
                self.last_frame = Instant::now();
            }
            Err(err) => {
                self.fatal_error = Some(err.to_string());
                event_loop.exit();
            }
        }
    }

    #[allow(clippy::too_many_lines)] // single winit event dispatch match
    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Focused(false) => {
                // Prevent stuck movement keys or mouse drag after Alt-Tab.
                self.input = CameraInput::default();
                self.play_keys = PlayKeys::default();
                self.modifiers = ModifiersState::empty();
                self.dragging = false;
                self.last_cursor = None;
                if self.captured {
                    self.set_captured(false);
                }
            }
            WindowEvent::ModifiersChanged(new_mods) => {
                self.modifiers = new_mods.state();
                self.input.sprint = self.modifiers.shift_key();
            }
            WindowEvent::Resized(new_size) => {
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.resize(new_size.width, new_size.height);
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let pressed = state == ElementState::Pressed;
                if self.ui.screen != Screen::None {
                    if pressed && button == MouseButton::Left {
                        let (x, y) = self.cursor_pos;
                        self.handle_ui_event(UiEvent::Click {
                            x: x as f32,
                            y: y as f32,
                        });
                        if self.quit_requested {
                            event_loop.exit();
                        }
                    }
                    return;
                }
                if self.play_mode && !self.captured {
                    if pressed && button == MouseButton::Left {
                        self.set_captured(true);
                    }
                } else if self.play_mode {
                    match button {
                        MouseButton::Left => {
                            // Attacking runs in the tick loop
                            // (hold-to-attack with cooldown).
                            self.break_held = pressed;
                        }
                        MouseButton::Right => self.place_held = pressed,
                        _ => {}
                    }
                } else if button == MouseButton::Left {
                    self.dragging = pressed;
                    if !self.dragging {
                        self.last_cursor = None;
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor_pos = (position.x, position.y);
                if self.ui.screen != Screen::None {
                    self.handle_ui_event(UiEvent::MouseMove {
                        x: position.x as f32,
                        y: position.y as f32,
                    });
                }
                if self.dragging && !self.play_mode {
                    if let Some((lx, ly)) = self.last_cursor {
                        let scale = self
                            .window
                            .as_ref()
                            .map_or(1.0, |w| w.scale_factor().max(0.5));
                        let dx = ((position.x - lx) / scale) as f32;
                        let dy = ((position.y - ly) / scale) as f32;
                        let sens = 0.0045_f32;
                        self.camera.rotate(dx * sens, -dy * sens);
                        self.look_yaw = f64::from(self.camera.yaw);
                        self.look_pitch = f64::from(self.camera.pitch);
                    }
                    self.last_cursor = Some((position.x, position.y));
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                if self.ui.screen != Screen::None {
                    return;
                }
                let steps = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => (p.y / 32.0) as f32,
                };
                if self.play_mode {
                    if steps != 0.0 {
                        if let Some(sim) = self.sim.as_ref() {
                            let current = i32::from(sim.player().selected_slot);
                            let dir = if steps > 0.0 { -1 } else { 1 };
                            self.pending_hotbar = Some((current + dir).rem_euclid(9) as u8);
                        }
                    }
                } else {
                    self.camera.adjust_speed(steps);
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed = event.state == ElementState::Pressed;
                if self.command_input.is_some() {
                    if !pressed {
                        return;
                    }
                    match event.physical_key {
                        PhysicalKey::Code(KeyCode::Escape) => {
                            self.command_input = None;
                            self.command_edit_target = None;
                            println!("[cmd] Command entry cancelled.");
                        }
                        PhysicalKey::Code(KeyCode::Backspace) => {
                            if let Some(buffer) = self.command_input.as_mut() {
                                buffer.pop();
                            }
                        }
                        PhysicalKey::Code(KeyCode::Tab) => {
                            let buffer = self.command_input.clone().unwrap_or_default();
                            let keys: Vec<&str> =
                                self.registry.iter().map(|(_, def)| def.key).collect();
                            let options = complete(&format!("/{buffer}"), &keys);
                            if options.len() == 1 {
                                let cut = buffer.rfind(' ').map_or(0, |i| i + 1);
                                self.command_input =
                                    Some(format!("{}{} ", &buffer[..cut], options[0]));
                            } else if !options.is_empty() {
                                println!("[cmd] {}", options.join("  "));
                            }
                        }
                        PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter) => {
                            let text = self.command_input.take().unwrap_or_default();
                            let text = text.trim().trim_start_matches('/').to_owned();
                            if let Some(target) = self.command_edit_target.take() {
                                if text.is_empty() {
                                    self.command_store.remove(&target);
                                    println!("[cmd] Cleared command at {target}");
                                } else {
                                    println!("[cmd] Saved at {target}: {text}");
                                    self.command_store.insert(target, text);
                                }
                            } else if !text.is_empty() {
                                println!("[cmd] /{text}");
                                self.run_command(&format!("/{text}"));
                            }
                        }
                        _ => {
                            if let Key::Character(ref text) = event.logical_key {
                                if let Some(buffer) = self.command_input.as_mut() {
                                    for ch in text.chars().filter(|c| !c.is_control()) {
                                        buffer.push(ch);
                                    }
                                }
                            }
                        }
                    }
                    self.update_window_title();
                    return;
                }
                if self.seeds.is_editing() {
                    if !pressed {
                        return;
                    }
                    match event.physical_key {
                        PhysicalKey::Code(KeyCode::Escape) => {
                            self.seeds.cancel_edit();
                            println!("[seed] Seed entry cancelled.");
                            self.update_window_title();
                        }
                        PhysicalKey::Code(KeyCode::Backspace) => {
                            self.seeds.pop_edit_char();
                            self.update_window_title();
                        }
                        PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter) => {
                            match self.seeds.submit_edit() {
                                Ok(Some((new_seed, raw))) => {
                                    println!(
                                        "[seed] Applied seed \"{raw}\" -> 0x{new_seed:016x} ({new_seed})"
                                    );
                                    self.build_and_upload_world();
                                }
                                Ok(None) => {
                                    println!("[seed] Empty seed input; kept current seed.");
                                    self.update_window_title();
                                }
                                Err(err) => {
                                    eprintln!("[seed] Invalid seed: {}", err.message);
                                    self.update_window_title();
                                }
                            }
                        }
                        _ => {
                            if let Key::Character(ref text) = event.logical_key {
                                for ch in text.chars() {
                                    self.seeds.push_edit_char(ch);
                                }
                                self.update_window_title();
                            }
                        }
                    }
                    return;
                }

                // UI screens consume keyboard input first.
                if self.ui.screen != Screen::None {
                    if pressed {
                        let ui_key = match event.physical_key {
                            PhysicalKey::Code(KeyCode::ArrowUp) => Some(UiKey::Up),
                            PhysicalKey::Code(KeyCode::ArrowDown) => Some(UiKey::Down),
                            PhysicalKey::Code(KeyCode::ArrowLeft) => Some(UiKey::Left),
                            PhysicalKey::Code(KeyCode::ArrowRight) => Some(UiKey::Right),
                            PhysicalKey::Code(KeyCode::Enter | KeyCode::NumpadEnter) => {
                                Some(UiKey::Enter)
                            }
                            PhysicalKey::Code(KeyCode::Escape) => Some(UiKey::Escape),
                            PhysicalKey::Code(KeyCode::Tab) => Some(UiKey::Tab),
                            PhysicalKey::Code(KeyCode::Backspace) => Some(UiKey::Backspace),
                            _ => match &event.logical_key {
                                Key::Character(text) => text.chars().next().map(UiKey::Char),
                                _ => None,
                            },
                        };
                        if let Some(key) = ui_key {
                            self.handle_ui_event(UiEvent::Key(key));
                        }
                        if self.quit_requested {
                            event_loop.exit();
                        }
                    }
                    return;
                }

                if let PhysicalKey::Code(code) = event.physical_key {
                    match code {
                        KeyCode::Escape if pressed => {
                            if self.play_mode {
                                // Esc opens the pause menu (zc-ui),
                                // captured or not; quit lives there.
                                self.ui.open_screen(Screen::Pause);
                                self.set_captured(false);
                                self.clear_held_input();
                            } else if self.captured {
                                self.set_captured(false);
                            } else {
                                event_loop.exit();
                            }
                        }
                        KeyCode::KeyE if pressed && !event.repeat && self.play_mode => {
                            self.ui.open_screen(Screen::Inventory);
                            if self.captured {
                                self.set_captured(false);
                            }
                            self.clear_held_input();
                        }
                        KeyCode::KeyW => {
                            self.input.forward = pressed;
                            self.play_keys.forward = pressed;
                        }
                        KeyCode::KeyS => {
                            self.input.backward = pressed;
                            self.play_keys.back = pressed;
                        }
                        KeyCode::KeyA => {
                            self.input.left = pressed;
                            self.play_keys.left = pressed;
                        }
                        KeyCode::KeyD => {
                            self.input.right = pressed;
                            self.play_keys.right = pressed;
                        }
                        KeyCode::Space => {
                            if self.playback.is_some() {
                                if pressed && !event.repeat {
                                    self.playback_playing = !self.playback_playing;
                                    println!(
                                        "[replay] {} at tick {}",
                                        if self.playback_playing {
                                            "Playing"
                                        } else {
                                            "Paused"
                                        },
                                        self.playback_tick
                                    );
                                }
                            } else {
                                self.input.up = pressed;
                                self.play_keys.jump = pressed;
                            }
                        }
                        KeyCode::KeyE => self.input.up = pressed,
                        KeyCode::KeyQ => self.input.down = pressed,
                        KeyCode::KeyC | KeyCode::ControlLeft => {
                            self.input.down = pressed;
                            self.play_keys.sneak = pressed;
                        }
                        KeyCode::ShiftLeft | KeyCode::ShiftRight => {
                            self.input.sprint = pressed;
                            self.play_keys.sprint = pressed;
                        }
                        KeyCode::KeyV if pressed && !event.repeat => {
                            self.play_mode = !self.play_mode;
                            if !self.play_mode && self.captured {
                                self.set_captured(false);
                            }
                            if self.play_mode {
                                self.look_yaw = f64::from(self.camera.yaw);
                                self.look_pitch = f64::from(self.camera.pitch);
                            }
                            println!(
                                "[mode] {}",
                                if self.play_mode {
                                    "PLAY (click to capture mouse)"
                                } else {
                                    "FREE CAMERA (V = play)"
                                }
                            );
                            self.update_window_title();
                        }
                        KeyCode::Digit1
                        | KeyCode::Digit2
                        | KeyCode::Digit3
                        | KeyCode::Digit4
                        | KeyCode::Digit5
                        | KeyCode::Digit6
                        | KeyCode::Digit7
                        | KeyCode::Digit8
                        | KeyCode::Digit9
                            if pressed =>
                        {
                            let slot = match code {
                                KeyCode::Digit1 => 0,
                                KeyCode::Digit2 => 1,
                                KeyCode::Digit3 => 2,
                                KeyCode::Digit4 => 3,
                                KeyCode::Digit5 => 4,
                                KeyCode::Digit6 => 5,
                                KeyCode::Digit7 => 6,
                                KeyCode::Digit8 => 7,
                                _ => 8,
                            };
                            self.pending_hotbar = Some(slot);
                        }
                        KeyCode::F4 if pressed && !event.repeat => {
                            self.survival = !self.survival;
                            self.mining = None;
                            if let Some(sim) = self.sim.as_mut() {
                                if self.survival {
                                    sync_hotbar(&self.inventory, sim);
                                } else {
                                    sim.player_mut().hotbar = zc_sim::DEFAULT_HOTBAR;
                                }
                            }
                            println!(
                                "[gamemode] {}",
                                if self.survival {
                                    "Survival: timed mining, drops, inventory (wooden tools in slots 1-3)"
                                } else {
                                    "Creative: instant break/place"
                                }
                            );
                        }
                        KeyCode::KeyX if pressed && !event.repeat => {
                            // One-key crafting until grid UI: first
                            // recipe with ingredients present; 3x3
                            // recipes need a crafting table within 4.
                            let table_near = match (self.sim.as_ref(), self.world.as_ref()) {
                                (Some(sim), Some(world)) => {
                                    let f = sim.player().feet;
                                    let (cx, cy, cz) = (
                                        f.x.floor() as i32,
                                        f.y.floor() as i32,
                                        f.z.floor() as i32,
                                    );
                                    let mut found = false;
                                    for dx in -4..=4 {
                                        for dy in -2..=2 {
                                            for dz in -4..=4 {
                                                if world.get_block(zc_world::BlockPos::new(
                                                    cx + dx,
                                                    cy + dy,
                                                    cz + dz,
                                                )) == builtin::CRAFTING_TABLE
                                                {
                                                    found = true;
                                                }
                                            }
                                        }
                                    }
                                    found
                                }
                                _ => false,
                            };
                            match self.inventory.craft_first(table_near) {
                                Some((key, count, leftover)) => {
                                    println!("[craft] {count}x {key}");
                                    if let (Some(left), Some(sim)) = (leftover, self.sim.as_ref())
                                    {
                                        let feet = sim.player().feet;
                                        let _ = self.entities.spawn_item_drop(
                                            feet,
                                            left.item.0,
                                            left.count,
                                        );
                                    }
                                    if let Some(sim) = self.sim.as_mut() {
                                        sync_hotbar(&self.inventory, sim);
                                    }
                                }
                                None => println!(
                                    "[craft] nothing craftable (log->planks, 4 planks->table, 2 planks->sticks; tools/slab need table near)"
                                ),
                            }
                        }
                        KeyCode::KeyT if pressed && !event.repeat => {
                            let day_len = self.ui_settings.day_length_ticks.max(1);
                            self.day_ticks = if self.target_day_factor > 0.5 {
                                day_len * 3 / 4
                            } else {
                                day_len / 4
                            };
                            self.target_day_factor = if self.target_day_factor > 0.5 {
                                0.0
                            } else {
                                1.0
                            };
                            println!(
                                "Toggled lighting target -> {}",
                                if self.target_day_factor > 0.5 {
                                    "Day"
                                } else {
                                    "Night"
                                }
                            );
                        }
                        KeyCode::KeyR if pressed && !event.repeat => {
                            if self.modifiers.shift_key() || self.input.sprint {
                                let next = self.seeds.random_seed();
                                println!(
                                    "[seed] Random seed -> 0x{next:016x} ({next}) [regenerating...]"
                                );
                            } else {
                                let next = self.seeds.next_seed();
                                println!(
                                    "[seed] Next seed (+1) -> 0x{next:016x} ({next}) [regenerating...]"
                                );
                            }
                            self.build_and_upload_world();
                        }
                        KeyCode::Backspace | KeyCode::KeyB if pressed && !event.repeat => {
                            if let Some(prev) = self.seeds.previous_seed() {
                                println!(
                                    "[seed] Previous seed -> 0x{prev:016x} ({prev}) [regenerating...]"
                                );
                                self.build_and_upload_world();
                            } else {
                                println!("[seed] Already at the first seed in history.");
                            }
                        }
                        KeyCode::KeyG if pressed && !event.repeat => {
                            self.input = CameraInput::default();
                            self.seeds.begin_edit();
                            println!(
                                "[seed] Type a seed (decimal, 0x hex, or text), then press Enter (Esc to cancel)."
                            );
                            self.update_window_title();
                        }
                        KeyCode::KeyP if pressed && !event.repeat => {
                            if let Some(renderer) = self.renderer.as_mut() {
                                let path = PathBuf::from("screenshot.ppm");
                                match renderer.save_screenshot_ppm(
                                    &path,
                                    &self.camera,
                                    self.day_factor,
                                ) {
                                    Ok(()) => {
                                        let full = std::fs::canonicalize(&path).unwrap_or(path);
                                        println!("Saved screenshot to {}", full.display());
                                    }
                                    Err(e) => eprintln!("Screenshot failed: {e}"),
                                }
                            }
                        }
                        KeyCode::KeyU if pressed && !event.repeat && self.play_mode => {
                            self.open_command_block_editor();
                        }
                        KeyCode::Slash if pressed && !event.repeat && self.play_mode => {
                            self.play_keys = PlayKeys::default();
                            self.command_edit_target = None;
                            self.command_input = Some(String::new());
                            println!("[cmd] Type a command (try: help), Enter=run, Tab=complete, Esc=cancel.");
                            self.update_window_title();
                        }
                        KeyCode::KeyF if pressed && !event.repeat && self.play_mode => {
                            self.pending_toggle_fly = true;
                        }
                        KeyCode::F5 if pressed && !event.repeat => {
                            self.save_to_disk();
                        }
                        KeyCode::F9 if pressed && !event.repeat => {
                            self.load_from_disk();
                        }
                        KeyCode::F6 if pressed && !event.repeat => {
                            self.toggle_recording();
                        }
                        KeyCode::F7 if pressed && !event.repeat => {
                            self.toggle_playback();
                        }
                        KeyCode::ArrowRight if pressed && self.playback.is_some() => {
                            let next = self.playback_tick.saturating_add(20);
                            self.playback_seek(next);
                        }
                        KeyCode::ArrowLeft if pressed && self.playback.is_some() => {
                            let next = self.playback_tick.saturating_sub(20);
                            self.playback_seek(next);
                        }
                        KeyCode::F3 if pressed && !event.repeat => {
                            self.show_debug = !self.show_debug;
                            let fps = if self.fps_accum_time > 0.0 {
                                f64::from(self.fps_accum_frames) / self.fps_accum_time
                            } else {
                                self.last_fps
                            };
                            self.print_stats_line(fps);
                        }
                        _ => {}
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = (now - self.last_frame).as_secs_f32().clamp(0.0, 0.1);
                self.last_frame = now;

                if self.ui.screen != Screen::None && self.captured {
                    self.set_captured(false);
                }
                if self.play_mode && self.ui.screen == Screen::None {
                    if self.playback.is_some() {
                        if self.playback_playing {
                            self.playback_accum += f64::from(dt);
                            while self.playback_accum >= 0.05 && self.playback_playing {
                                self.playback_accum -= 0.05;
                                let next = self.playback_tick + 1;
                                self.playback_seek(next);
                            }
                        }
                    } else {
                        self.step_play(f64::from(dt));
                    }
                    if let Some(sim) = self.sim.as_ref() {
                        let eye = sim.interpolated_eye(self.accumulator.alpha());
                        self.camera.position = Vec3::new(eye.x as f32, eye.y as f32, eye.z as f32);
                        self.camera.yaw = self.look_yaw as f32;
                        self.camera.pitch = self.look_pitch as f32;
                    }
                } else {
                    self.camera.apply_input(&self.input, dt);
                }

                // Smooth day/night transition (~1.2 seconds).
                let diff = self.target_day_factor - self.day_factor;
                if diff.abs() > 1e-4 {
                    let step = 0.85 * dt;
                    self.day_factor += diff.clamp(-step, step);
                }

                let hud = self.hotbar_hud();
                let entity_boxes = self.entity_boxes();
                let ui_vertices = if self.play_mode {
                    self.build_ui_vertices()
                } else {
                    Vec::new()
                };
                if let Some(renderer) = self.renderer.as_mut() {
                    match renderer.render_frame_ui(
                        &self.camera,
                        self.day_factor,
                        hud.as_ref(),
                        &entity_boxes,
                        &ui_vertices,
                    ) {
                        Ok(stats) => self.last_stats = stats,
                        Err(e) => {
                            self.fatal_error = Some(e.to_string());
                            event_loop.exit();
                            return;
                        }
                    }
                }

                self.fps_accum_time += f64::from(dt);
                self.fps_accum_frames += 1;
                self.console_stats_timer += f64::from(dt);

                if self.fps_accum_time >= 0.5 {
                    let fps = f64::from(self.fps_accum_frames) / self.fps_accum_time;
                    self.last_fps = fps;
                    self.update_window_title();
                    if self.console_stats_timer >= 5.0 {
                        self.print_stats_line(fps);
                        self.console_stats_timer = 0.0;
                    }
                    self.fps_accum_time = 0.0;
                    self.fps_accum_frames = 0;
                }
            }
            _ => {}
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: DeviceId,
        event: DeviceEvent,
    ) {
        if let DeviceEvent::MouseMotion { delta } = event {
            if self.play_mode && self.captured {
                let sens = 0.0025_f64 * f64::from(self.ui_settings.sensitivity);
                self.look_yaw += delta.0 * sens;
                self.look_pitch = (self.look_pitch - delta.1 * sens).clamp(-1.569, 1.569);
            }
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }
}

/// Facing index (0=Up..5=West) to cell offset.
fn facing_offset(facing: u8) -> (i32, i32, i32) {
    match facing {
        0 => (0, 1, 0),
        1 => (0, -1, 0),
        2 => (0, 0, 1),
        4 => (1, 0, 0),
        5 => (-1, 0, 0),
        _ => (0, 0, -1),
    }
}

/// Facing index to (yaw, pitch) radians in the zc-sim look convention
/// (yaw 0 = North/-Z, +yaw toward East/+X, +pitch up).
fn facing_look_angles(facing: u8) -> (f64, f64) {
    match facing {
        0 => (0.0, std::f64::consts::FRAC_PI_2),
        1 => (0.0, -std::f64::consts::FRAC_PI_2),
        2 => (std::f64::consts::PI, 0.0),
        4 => (std::f64::consts::FRAC_PI_2, 0.0),
        5 => (-std::f64::consts::FRAC_PI_2, 0.0),
        _ => (0.0, 0.0),
    }
}

/// `zc-commands` caller context for the single local player (owner level).
struct ViewerCaller {
    name: &'static str,
    permission: PermissionLevel,
    self_target: bool,
    pos: Pos3,
    yaw: f64,
    pitch: f64,
    seed: u64,
    day_ticks: u64,
}

impl CallerContext for ViewerCaller {
    #[allow(clippy::unnecessary_literal_bound)] // trait signature fixes the lifetime
    fn caller_name(&self) -> &str {
        self.name
    }

    fn self_target(&self) -> Option<TargetId> {
        self.self_target.then(|| TargetId::new("mark"))
    }

    fn caller_position(&self) -> Pos3 {
        self.pos
    }

    fn caller_look(&self) -> LookAngles {
        LookAngles::new(self.yaw, self.pitch)
    }

    fn permission_level(&self) -> PermissionLevel {
        self.permission
    }

    fn world_seed(&self) -> u64 {
        self.seed
    }

    fn world_time(&self) -> WorldTime {
        WorldTime {
            day_time: self.day_ticks,
            game_time: self.day_ticks,
        }
    }

    fn resolve_player(&self, name: &str) -> Option<TargetId> {
        (name == "mark" || name == "player").then(|| TargetId::new("mark"))
    }
}

/// Relights after an edit batch: per-edit incremental for small batches,
/// one chunk-region relight for explosion-scale batches (>24 edits).
fn relight_edits(
    lighting: &mut LightEngine,
    registry: &Registry,
    world: &mut World,
    edits: &[(zc_world::BlockPos, BlockStateId, BlockStateId)],
) {
    if edits.len() > 24 {
        let mut chunks: Vec<ChunkPos> = Vec::new();
        for &(pos, _, _) in edits {
            let c = pos.chunk_pos();
            for dz in -1..=1 {
                for dx in -1..=1 {
                    let n = ChunkPos::new(c.x + dx, c.z + dz);
                    if world.contains_chunk(n) && !chunks.contains(&n) {
                        chunks.push(n);
                    }
                }
            }
        }
        lighting.relight_chunks(world, registry, &chunks);
    } else {
        for &(pos, old_state, new_state) in edits {
            lighting.on_block_changed(world, registry, pos, old_state, new_state);
        }
    }
}

fn main() -> ExitCode {
    let args = match ViewerArgs::parse(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("Error: {e}");
            return ExitCode::FAILURE;
        }
    };

    if args.show_help {
        println!("{}", ViewerArgs::USAGE);
        return ExitCode::SUCCESS;
    }

    // Faithful is the only bundled texture pack (owner decision
    // 2026-12-25): default Faithful 32x, --resource-pack faithful64 for
    // 64x; any other value is treated as an external pack path.
    let pack_dir_owned: Option<PathBuf> = Some(
        args.resource_pack
            .clone()
            .unwrap_or_else(|| PathBuf::from("faithful32")),
    )
    .map(|p| {
        let preset = match p.to_str() {
            Some("faithful32") => Some("faithful-32x"),
            Some("faithful64") => Some("faithful-64x"),
            _ => None,
        };
        match preset {
            Some(dir) => PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join("packs")
                .join(dir),
            None => p,
        }
    });
    let (atlas, pack_summary, entity_textures) = if let Some(pack_dir) = pack_dir_owned.as_ref() {
        let (loaded, summary) = match load_resource_pack(pack_dir) {
            Ok(pair) => pair,
            Err(err) => {
                eprintln!(
                    "Error: failed to load resource pack '{}': {err}",
                    pack_dir.display()
                );
                return ExitCode::FAILURE;
            }
        };
        let ent_pack = match load_entity_textures(pack_dir) {
            Ok(ep) => ep,
            Err(err) => {
                eprintln!(
                    "Error: failed to load entity textures from '{}': {err}",
                    pack_dir.display()
                );
                return ExitCode::FAILURE;
            }
        };
        (loaded, Some(summary), ent_pack)
    } else {
        (ProceduralAtlas::generate(), None, EntityTexturePack::new())
    };

    let event_loop = match EventLoop::new() {
        Ok(el) => el,
        Err(e) => {
            eprintln!("Error: failed to initialize event loop: {e}");
            return ExitCode::FAILURE;
        }
    };
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = ViewerApp::new(args, atlas, pack_summary, entity_textures);
    if let Err(e) = event_loop.run_app(&mut app) {
        eprintln!("Error: event loop terminated with error: {e}");
        return ExitCode::FAILURE;
    }

    if let Some(err) = app.fatal_error {
        eprintln!("Error: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
