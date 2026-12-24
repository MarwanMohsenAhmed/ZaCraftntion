//! Browser/mobile preview shell: same world, lighting, meshing, and renderer
//! as the native viewer, hosted on a canvas with touch controls.
//!
//! Query parameters: `?seed=<decimal|0xhex|text>&radius=<1..=3>`
//! (default seed `alpine-lake`, radius 2 for mobile memory/GPU budgets).

#![cfg(target_arch = "wasm32")]
#![allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use glam::Vec3;
use wasm_bindgen::prelude::*;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::platform::web::{EventLoopExtWebSys, WindowAttributesExtWebSys};
use winit::window::{Window, WindowId};

use zc_lighting::LightEngine;
use zc_meshing::Mesher;
use zc_registry::Registry;
use zc_render::{parse_seed, Camera, CameraInput, Renderer, RendererConfig};
use zc_terrain::{TerrainConfig, TerrainGenerator};
use zc_world::{ChunkPos, World, SECTION_COUNT};

struct Inner {
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    registry: Registry,
    camera: Camera,
    keyboard: CameraInput,
    touch: CameraInput,
    seed: u64,
    seed_label: String,
    radius: i32,
    day_factor: f32,
    target_day_factor: f32,
    dragging: bool,
    last_pos: Option<(f64, f64)>,
    last_ms: f64,
    frames: u32,
    fps_ms: f64,
}

type Shared = Rc<RefCell<Inner>>;

thread_local! {
    static STATE: RefCell<Option<Shared>> = const { RefCell::new(None) };
}

fn set_text(id: &str, text: &str) {
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        if let Some(el) = doc.get_element_by_id(id) {
            el.set_text_content(Some(text));
        }
    }
}

fn query_params() -> (u64, String, i32) {
    let mut seed_label = "alpine-lake".to_owned();
    let mut radius = 2_i32;
    if let Some(search) = web_sys::window().and_then(|w| w.location().search().ok()) {
        for pair in search.trim_start_matches('?').split('&') {
            if let Some((key, value)) = pair.split_once('=') {
                let decoded = js_sys::decode_uri_component(value)
                    .map_or_else(|_| value.to_owned(), |v| String::from(&v));
                match key {
                    "seed" if !decoded.trim().is_empty() => seed_label = decoded,
                    "radius" => {
                        if let Ok(r) = decoded.parse::<i32>() {
                            radius = r.clamp(1, 3);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    let seed = parse_seed(&seed_label).unwrap_or(0x5a43_5232_2026_0001);
    (seed, seed_label, radius)
}

fn build_world(inner: &mut Inner) {
    let Some(renderer) = inner.renderer.as_mut() else {
        return;
    };
    let gen = TerrainGenerator::new(inner.seed, TerrainConfig::default());
    let spawn = gen.find_spawn();
    let center = spawn.chunk_pos();
    let r = inner.radius;
    let mut chunks = Vec::new();
    for dz in -r..=r {
        for dx in -r..=r {
            chunks.push(ChunkPos::new(center.x + dx, center.z + dz));
        }
    }
    let mut world = World::new();
    let _ = gen.generate_region(&mut world, &inner.registry, &chunks);
    let mut lighting = LightEngine::new();
    let _ = lighting.relight_chunks(&mut world, &inner.registry, &chunks);

    renderer.clear_sections();
    let mut mesher = Mesher::with_capacity([2048, 256, 64, 256]);
    let sections = i32::try_from(SECTION_COUNT).unwrap_or(16);
    for &cp in &chunks {
        for sy in 0..sections {
            if let Ok(snap) = world.build_section_snapshot(cp.section_pos(sy)) {
                let mesh = mesher.mesh_section(&snap, &inner.registry);
                if !mesh.is_empty() {
                    renderer.upload_section(mesh);
                }
            }
        }
    }
    inner.camera = Camera::new(
        Vec3::new(
            spawn.x as f32 + 0.5,
            spawn.y as f32 + 12.0,
            spawn.z as f32 + 0.5,
        ),
        0.35,
        -0.30,
    );
    let geom = renderer.geometry_stats();
    set_text(
        "status",
        &format!(
            "Seed \"{}\" (0x{:x}) · {}x{} chunks · {} sections · {:.1} MiB · drag to look",
            inner.seed_label,
            inner.seed,
            2 * r + 1,
            2 * r + 1,
            geom.sections,
            geom.total_mib()
        ),
    );
    set_text("seed-label", &inner.seed_label);
}

struct App {
    state: Shared,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let (canvas, width, height) = {
            let win = web_sys::window().expect("browser window");
            let doc = win.document().expect("document");
            let canvas = doc
                .get_element_by_id("game-canvas")
                .expect("canvas element")
                .dyn_into::<web_sys::HtmlCanvasElement>()
                .expect("canvas type");
            let width = win
                .inner_width()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(390.0);
            let height = win
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(700.0);
            (canvas, width, height)
        };
        let attrs = Window::default_attributes()
            .with_title("ZaCraftntion web preview")
            .with_inner_size(LogicalSize::new(width, height))
            .with_canvas(Some(canvas));
        let window = match event_loop.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                set_text("status", &format!("Could not create canvas window: {e}"));
                return;
            }
        };
        let phys = window.inner_size();
        let radius = self.state.borrow().radius;
        self.state.borrow_mut().window = Some(Arc::clone(&window));
        set_text(
            "status",
            "Starting GPU (WebGPU/WebGL2) and generating world...",
        );
        let state = Rc::clone(&self.state);
        wasm_bindgen_futures::spawn_local(async move {
            let cfg = RendererConfig::for_chunk_radius(radius.unsigned_abs());
            match Renderer::new(Arc::clone(&window), phys.width, phys.height, cfg).await {
                Ok(renderer) => {
                    let info = renderer.adapter_summary();
                    web_sys::console::log_1(
                        &format!("adapter {} backend {}", info.name, info.backend).into(),
                    );
                    let mut inner = state.borrow_mut();
                    inner.renderer = Some(renderer);
                    build_world(&mut inner);
                }
                Err(e) => set_text(
                    "status",
                    &format!(
                        "GPU start failed: {e}. Try Chrome on Android with WebGPU/WebGL enabled."
                    ),
                ),
            }
        });
    }

    #[allow(clippy::too_many_lines)] // single winit event dispatch match
    fn window_event(&mut self, _event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let mut inner = self.state.borrow_mut();
        match event {
            WindowEvent::Resized(size) => {
                if let Some(renderer) = inner.renderer.as_mut() {
                    renderer.resize(size.width, size.height);
                }
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                inner.dragging = state == ElementState::Pressed;
                if !inner.dragging {
                    inner.last_pos = None;
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if inner.dragging {
                    if let Some((lx, ly)) = inner.last_pos {
                        inner.camera.rotate(
                            ((position.x - lx) as f32) * 0.0045,
                            -((position.y - ly) as f32) * 0.0045,
                        );
                    }
                    inner.last_pos = Some((position.x, position.y));
                }
            }
            WindowEvent::Touch(touch) => match touch.phase {
                TouchPhase::Started => {
                    inner.dragging = true;
                    inner.last_pos = Some((touch.location.x, touch.location.y));
                }
                TouchPhase::Moved => {
                    if let Some((lx, ly)) = inner.last_pos {
                        inner.camera.rotate(
                            ((touch.location.x - lx) as f32) * 0.005,
                            -((touch.location.y - ly) as f32) * 0.005,
                        );
                    }
                    inner.last_pos = Some((touch.location.x, touch.location.y));
                }
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    inner.dragging = false;
                    inner.last_pos = None;
                }
            },
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed = event.state == ElementState::Pressed;
                if let PhysicalKey::Code(code) = event.physical_key {
                    match code {
                        KeyCode::KeyW => inner.keyboard.forward = pressed,
                        KeyCode::KeyS => inner.keyboard.backward = pressed,
                        KeyCode::KeyA => inner.keyboard.left = pressed,
                        KeyCode::KeyD => inner.keyboard.right = pressed,
                        KeyCode::Space | KeyCode::KeyE => inner.keyboard.up = pressed,
                        KeyCode::KeyQ | KeyCode::KeyC => inner.keyboard.down = pressed,
                        KeyCode::ShiftLeft | KeyCode::ShiftRight => {
                            inner.keyboard.sprint = pressed;
                        }
                        KeyCode::KeyT if pressed && !event.repeat => {
                            inner.target_day_factor = if inner.target_day_factor > 0.5 {
                                0.0
                            } else {
                                1.0
                            };
                        }
                        _ => {}
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                let now = js_sys::Date::now();
                let dt = (((now - inner.last_ms) / 1000.0) as f32).clamp(0.0, 0.1);
                inner.last_ms = now;
                let input = CameraInput {
                    forward: inner.keyboard.forward || inner.touch.forward,
                    backward: inner.keyboard.backward || inner.touch.backward,
                    left: inner.keyboard.left || inner.touch.left,
                    right: inner.keyboard.right || inner.touch.right,
                    up: inner.keyboard.up || inner.touch.up,
                    down: inner.keyboard.down || inner.touch.down,
                    sprint: inner.keyboard.sprint || inner.touch.sprint,
                };
                inner.camera.apply_input(&input, dt);
                let diff = inner.target_day_factor - inner.day_factor;
                if diff.abs() > 1e-4 {
                    inner.day_factor += diff.clamp(-0.85 * dt, 0.85 * dt);
                }
                let camera = inner.camera.clone();
                let day = inner.day_factor;
                if let Some(renderer) = inner.renderer.as_mut() {
                    if let Err(e) = renderer.render_frame(&camera, day) {
                        set_text("status", &format!("Render error: {e}"));
                    }
                }
                inner.frames += 1;
                inner.fps_ms += f64::from(dt) * 1000.0;
                if inner.fps_ms >= 1000.0 {
                    let fps = f64::from(inner.frames) * 1000.0 / inner.fps_ms;
                    set_text(
                        "fps",
                        &format!(
                            "{fps:.0} FPS · seed \"{}\" · radius {}",
                            inner.seed_label, inner.radius
                        ),
                    );
                    inner.frames = 0;
                    inner.fps_ms = 0.0;
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = self.state.borrow().window.as_ref() {
            window.request_redraw();
        }
    }
}

/// Touch-button input from the HTML overlay.
#[wasm_bindgen]
pub fn set_touch_input(action: &str, pressed: bool) {
    STATE.with(|cell| {
        if let Some(state) = cell.borrow().as_ref() {
            let mut inner = state.borrow_mut();
            match action {
                "forward" => inner.touch.forward = pressed,
                "backward" => inner.touch.backward = pressed,
                "left" => inner.touch.left = pressed,
                "right" => inner.touch.right = pressed,
                "up" => inner.touch.up = pressed,
                "down" => inner.touch.down = pressed,
                "sprint" => inner.touch.sprint = pressed,
                _ => {}
            }
        }
    });
}

/// Toggle day/night from the HTML overlay.
#[wasm_bindgen]
pub fn toggle_day() {
    STATE.with(|cell| {
        if let Some(state) = cell.borrow().as_ref() {
            let mut inner = state.borrow_mut();
            inner.target_day_factor = if inner.target_day_factor > 0.5 {
                0.0
            } else {
                1.0
            };
        }
    });
}

/// Regenerate with seed + 1 from the HTML overlay.
#[wasm_bindgen]
pub fn next_seed() {
    STATE.with(|cell| {
        if let Some(state) = cell.borrow().as_ref() {
            let mut inner = state.borrow_mut();
            inner.seed = inner.seed.wrapping_add(1);
            inner.seed_label = inner.seed.to_string();
            build_world(&mut inner);
        }
    });
}

/// Regenerate with a time-derived random seed from the HTML overlay.
#[wasm_bindgen]
pub fn random_seed() {
    STATE.with(|cell| {
        if let Some(state) = cell.borrow().as_ref() {
            let mut inner = state.borrow_mut();
            let entropy = (js_sys::Date::now() as u64)
                ^ ((js_sys::Math::random() * 1e9) as u64).rotate_left(21);
            inner.seed = entropy.wrapping_mul(0x9e37_79b9_7f4a_7c15);
            inner.seed_label = inner.seed.to_string();
            build_world(&mut inner);
        }
    });
}

/// Browser entry point.
///
/// # Panics
/// Panics if the browser cannot create a winit event loop.
#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    let (seed, seed_label, radius) = query_params();
    let state: Shared = Rc::new(RefCell::new(Inner {
        window: None,
        renderer: None,
        registry: Registry::builtin(),
        camera: Camera::default(),
        keyboard: CameraInput::default(),
        touch: CameraInput::default(),
        seed,
        seed_label,
        radius,
        day_factor: 1.0,
        target_day_factor: 1.0,
        dragging: false,
        last_pos: None,
        last_ms: js_sys::Date::now(),
        frames: 0,
        fps_ms: 0.0,
    }));
    STATE.with(|cell| *cell.borrow_mut() = Some(Rc::clone(&state)));
    let event_loop = EventLoop::new().expect("event loop");
    event_loop.spawn_app(App { state });
}
