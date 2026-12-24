//! `ZaCraftntion` R4a First-Picture Viewer.
//!
//! Run with:
//! ```powershell
//! cargo run --release -p zc-render --example viewer
//! cargo run --release -p zc-render --example viewer -- --seed 42
//! cargo run --release -p zc-render --example viewer -- --seed "alpine-lake"
//! ```

#![forbid(unsafe_code)]
#![allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)] // spawn coords, MiB stats, and mouse pixel deltas are small

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Instant;

use glam::Vec3;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, KeyCode, ModifiersState, PhysicalKey};
use winit::window::{Window, WindowId};

use zc_lighting::LightEngine;
use zc_meshing::Mesher;
use zc_registry::Registry;
use zc_render::{
    load_resource_pack, Camera, CameraInput, FrameStats, ProceduralAtlas, Renderer, RendererConfig,
    ResourcePackSummary, SeedController, ViewerArgs,
};
use zc_terrain::{TerrainConfig, TerrainGenerator};
use zc_world::{ChunkPos, World, SECTION_COUNT};

struct ViewerApp {
    args: ViewerArgs,
    atlas: ProceduralAtlas,
    pack_summary: Option<ResourcePackSummary>,
    registry: Registry,
    seeds: SeedController,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    camera: Camera,
    input: CameraInput,
    modifiers: ModifiersState,
    dragging: bool,
    last_cursor: Option<(f64, f64)>,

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
    ) -> Self {
        let now = Instant::now();
        Self {
            seeds: SeedController::new(args.seed),
            args,
            atlas,
            pack_summary,
            registry: Registry::builtin(),
            window: None,
            renderer: None,
            camera: Camera::default(),
            input: CameraInput::default(),
            modifiers: ModifiersState::empty(),
            dragging: false,
            last_cursor: None,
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
        if self.last_fps > 0.0 {
            let ms = 1000.0 / self.last_fps;
            window.set_title(&format!(
                "ZaCraftntion R4 | seed 0x{seed:x} | {:.1} FPS ({ms:.1} ms) | {mode} | draws {}",
                self.last_fps, self.last_stats.draw_calls_issued
            ));
        } else {
            window.set_title(&format!(
                "ZaCraftntion R4 | seed 0x{seed:x} ({seed}) | {mode} | R/Shift+R/B/G seed"
            ));
        }
    }

    fn build_and_upload_world(&mut self) {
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

        let mut lighting = LightEngine::new();
        let _light_stats = lighting.relight_chunks(&mut world, &self.registry, &chunks);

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

        // Spawn camera 12 blocks above find_spawn looking slightly down at terrain.
        self.camera = Camera::new(
            Vec3::new(
                spawn.x as f32 + 0.5,
                spawn.y as f32 + 12.0,
                spawn.z as f32 + 0.5,
            ),
            0.35,
            -0.30,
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
        println!("Seed Controls (also pass --seed <decimal | 0xHEX | \"text\"> on CLI):");
        println!("  R               : Next seed (seed + 1)");
        println!("  Shift + R       : Random seed (system-time derived)");
        println!("  Backspace / B   : Previous seed (seed history)");
        println!("  G               : Type a custom seed in-window (Enter=apply, Esc=cancel)");
        println!("Camera & Viewer Controls:");
        println!("  Left-drag mouse : Look around (pitch clamped)");
        println!("  W / A / S / D   : Fly horizontally");
        println!("  Space / E       : Fly up");
        println!("  Q / C / Ctrl    : Fly down");
        println!("  Shift           : Sprint (2.5x speed)");
        println!("  Mouse wheel     : Adjust fly speed");
        println!("  T               : Toggle Day / Night");
        println!("  P               : Save screenshot.ppm (binary P6)");
        println!("  F               : Print live stats");
        println!("  Esc             : Quit");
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
            .with_title("ZaCraftntion R4 | Initializing...")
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
                    "ZaCraftntion R4b Viewer | Adapter: {} | Backend: {} | Type: {} | Format: {}",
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
                self.modifiers = ModifiersState::empty();
                self.dragging = false;
                self.last_cursor = None;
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
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                self.dragging = state == ElementState::Pressed;
                if !self.dragging {
                    self.last_cursor = None;
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if self.dragging {
                    if let Some((lx, ly)) = self.last_cursor {
                        let scale = self
                            .window
                            .as_ref()
                            .map_or(1.0, |w| w.scale_factor().max(0.5));
                        let dx = ((position.x - lx) / scale) as f32;
                        let dy = ((position.y - ly) / scale) as f32;
                        let sens = 0.0045_f32;
                        self.camera.rotate(dx * sens, -dy * sens);
                    }
                    self.last_cursor = Some((position.x, position.y));
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let steps = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => (p.y / 32.0) as f32,
                };
                self.camera.adjust_speed(steps);
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed = event.state == ElementState::Pressed;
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

                if let PhysicalKey::Code(code) = event.physical_key {
                    match code {
                        KeyCode::Escape if pressed => event_loop.exit(),
                        KeyCode::KeyW => self.input.forward = pressed,
                        KeyCode::KeyS => self.input.backward = pressed,
                        KeyCode::KeyA => self.input.left = pressed,
                        KeyCode::KeyD => self.input.right = pressed,
                        KeyCode::Space | KeyCode::KeyE => self.input.up = pressed,
                        KeyCode::KeyQ | KeyCode::KeyC | KeyCode::ControlLeft => {
                            self.input.down = pressed;
                        }
                        KeyCode::ShiftLeft | KeyCode::ShiftRight => self.input.sprint = pressed,
                        KeyCode::KeyT if pressed && !event.repeat => {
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
                        KeyCode::KeyF if pressed && !event.repeat => {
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

                self.camera.apply_input(&self.input, dt);

                // Smooth day/night transition (~1.2 seconds).
                let diff = self.target_day_factor - self.day_factor;
                if diff.abs() > 1e-4 {
                    let step = 0.85 * dt;
                    self.day_factor += diff.clamp(-step, step);
                }

                if let Some(renderer) = self.renderer.as_mut() {
                    match renderer.render_frame(&self.camera, self.day_factor) {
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

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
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

    let (atlas, pack_summary) = if let Some(ref pack_dir) = args.resource_pack {
        match load_resource_pack(pack_dir) {
            Ok((loaded, summary)) => (loaded, Some(summary)),
            Err(err) => {
                eprintln!(
                    "Error: failed to load resource pack '{}': {err}",
                    pack_dir.display()
                );
                return ExitCode::FAILURE;
            }
        }
    } else {
        (ProceduralAtlas::generate(), None)
    };

    let event_loop = match EventLoop::new() {
        Ok(el) => el,
        Err(e) => {
            eprintln!("Error: failed to initialize event loop: {e}");
            return ExitCode::FAILURE;
        }
    };
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = ViewerApp::new(args, atlas, pack_summary);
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
