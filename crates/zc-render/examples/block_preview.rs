//! External block/model preview window (outside the game).
//!
//! Orbit a single block, rows, floors, walls, stacks, cubes, a compare
//! trio, or a gallery of every registered state, with a live spec panel
//! and a `/` command line. Built for texture/model review during the
//! all-blocks program: judge tiling on 9x9 walls/floors, seams side by
//! side, and silhouettes alone, without launching the playable viewer.
//!
//! Run:
//! ```powershell
//! cargo run --release -p zc-render --example block_preview
//! cargo run --release -p zc-render --example block_preview -- --block grass_block --layout wall9
//! cargo run --release -p zc-render --example block_preview -- --block tnt --layout single --pack <dir>
//! cargo run -p zc-render --example block_preview -- --self-test
//! ```
//!
//! Mouse: drag = orbit, wheel = zoom. Keys: Left/Right or Tab cycle
//! block, 1..8 layouts (single/row/grid3/floor9/wall9/stack9/cube3/
//! gallery), C compare trio, R auto-rotate, T day/dusk/night,
//! P screenshot PPM, `/` command line, Esc quit.
//!
//! Commands: `block <name>`, `next`, `prev`, `single`, `row [n]`,
//! `grid <n>`, `floor <n>`, `wall <n>`, `stack <n>`, `cube <n>`,
//! `compare`, `gallery`, `specs`, `day`, `dusk`, `night`,
//! `rotate on|off`, `zoom <dist>`, `help`, `quit`.

#![forbid(unsafe_code)]
#![allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use glam::Vec3;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use zc_lighting::LightEngine;
use zc_meshing::{tile_for_face, Mesher};
use zc_registry::{builtin, BlockStateId, Registry};
use zc_render::{load_resource_pack, Camera, HudVertex, ProceduralAtlas, Renderer, RendererConfig};
use zc_ui::{expand_text, DrawCmd};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, Direction, World, SECTION_COUNT};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Layout {
    Single,
    Row(u32),
    Floor(u32),
    Wall(u32),
    Stack(u32),
    Cube(u32),
    Compare,
    Gallery,
}

impl Layout {
    fn label(self) -> String {
        match self {
            Self::Single => "single".to_owned(),
            Self::Row(n) => format!("row {n}"),
            Self::Floor(n) => format!("floor {n}x{n}"),
            Self::Wall(n) => format!("wall {n}x{n}"),
            Self::Stack(n) => format!("stack {n}"),
            Self::Cube(n) => format!("cube {n}x{n}x{n}"),
            Self::Compare => "compare prev/current/next".to_owned(),
            Self::Gallery => "gallery all states".to_owned(),
        }
    }
    /// (width, height, depth) of the arrangement in blocks.
    fn bounds(self, gallery_cols: u32) -> (f32, f32, f32) {
        match self {
            Self::Single => (1.0, 1.0, 1.0),
            Self::Row(n) => (n as f32, 1.0, 1.0),
            Self::Floor(n) => (n as f32, 1.0, n as f32),
            Self::Wall(n) => (n as f32, n as f32, 1.0),
            Self::Stack(n) => (1.0, n as f32, 1.0),
            Self::Cube(n) => (n as f32, n as f32, n as f32),
            Self::Compare => (5.0, 1.0, 1.0),
            Self::Gallery => (gallery_cols as f32 * 2.0, 1.0, gallery_cols as f32 * 2.0),
        }
    }
}

struct Args {
    block: String,
    layout: Layout,
    pack: Option<PathBuf>,
    self_test: bool,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args {
        block: "grass_block".to_owned(),
        layout: Layout::Single,
        pack: None,
        self_test: false,
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--block" => args.block = it.next().ok_or("--block needs a name")?,
            "--layout" => {
                let v = it.next().ok_or("--layout needs a value")?;
                args.layout = parse_layout(&v).ok_or_else(|| format!("unknown layout {v}"))?;
            }
            "--pack" => args.pack = Some(PathBuf::from(it.next().ok_or("--pack needs a dir")?)),
            "--self-test" => args.self_test = true,
            "--help" | "-h" => {
                println!("block_preview [--block <name>] [--layout single|row|grid3|floor9|wall9|stack9|cube3|compare|gallery] [--pack <dir>] [--self-test]");
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Ok(args)
}

fn parse_layout(v: &str) -> Option<Layout> {
    Some(match v {
        "single" => Layout::Single,
        "row" => Layout::Row(9),
        "grid3" | "grid" => Layout::Floor(3),
        "floor9" | "floor" => Layout::Floor(9),
        "wall9" | "wall" => Layout::Wall(9),
        "stack9" | "stack" => Layout::Stack(9),
        "cube3" | "cube" => Layout::Cube(3),
        "compare" => Layout::Compare,
        "gallery" => Layout::Gallery,
        _ => return None,
    })
}

fn resolve_block(registry: &Registry, name: &str) -> Option<BlockStateId> {
    let bare = name.strip_prefix("zc:").unwrap_or(name);
    registry
        .id_by_key(&format!("zc:{bare}"))
        .or_else(|| registry.id_by_key(name))
}

fn spec_lines(registry: &Registry, id: BlockStateId, layout: Layout, quads: u32) -> Vec<String> {
    let Some(def) = registry.get(id) else {
        return vec!["unknown block".to_owned()];
    };
    let tiles: Vec<String> = [
        Direction::Up,
        Direction::Down,
        Direction::South,
        Direction::North,
        Direction::East,
        Direction::West,
    ]
    .iter()
    .map(|&d| tile_for_face(id, d).to_string())
    .collect();
    vec![
        format!("{}  id {}", def.key, id.get()),
        format!(
            "hardness {}  tool {:?}  collision {}",
            def.hardness, def.tool, def.has_collision
        ),
        format!(
            "opacity {}  emission {}  layer {:?}",
            def.opacity, def.emission, def.render_layer
        ),
        format!(
            "shape {:?}  face-occlusion {:06b}",
            def.shape, def.face_occlusion
        ),
        format!("tiles U/D/S/N/E/W {}", tiles.join("/")),
        format!("layout {}  mesh quads {}", layout.label(), quads),
    ]
}

/// Positions (relative to origin) the layout places `current` at, plus
/// extra (pos, id) pairs for compare/gallery.
fn placements(
    registry: &Registry,
    current: BlockStateId,
    layout: Layout,
) -> Vec<(BlockPos, BlockStateId)> {
    let mut out = Vec::new();
    let mut push = |x: i32, y: i32, z: i32, id: BlockStateId| {
        out.push((BlockPos::new(x, y, z), id));
    };
    match layout {
        Layout::Single => push(0, 0, 0, current),
        Layout::Row(n) => {
            for i in 0..n as i32 {
                push(i - n as i32 / 2, 0, 0, current);
            }
        }
        Layout::Floor(n) => {
            for x in 0..n as i32 {
                for z in 0..n as i32 {
                    push(x - n as i32 / 2, 0, z - n as i32 / 2, current);
                }
            }
        }
        Layout::Wall(n) => {
            for x in 0..n as i32 {
                for y in 0..n as i32 {
                    push(x - n as i32 / 2, y, 0, current);
                }
            }
        }
        Layout::Stack(n) => {
            for y in 0..n as i32 {
                push(0, y, 0, current);
            }
        }
        Layout::Cube(n) => {
            for x in 0..n as i32 {
                for y in 0..n as i32 {
                    for z in 0..n as i32 {
                        push(x - n as i32 / 2, y, z - n as i32 / 2, current);
                    }
                }
            }
        }
        Layout::Compare => {
            let len = registry.len() as u16;
            let prev = BlockStateId::new((current.get() + len - 2) % (len - 1) + 1);
            let next = BlockStateId::new(current.get() % (len - 1) + 1);
            push(-2, 0, 0, prev);
            push(0, 0, 0, current);
            push(2, 0, 0, next);
        }
        Layout::Gallery => {
            let ids: Vec<BlockStateId> = registry
                .iter()
                .map(|(id, _)| id)
                .filter(|id| !id.is_air())
                .collect();
            let cols = (ids.len() as f64).sqrt().ceil() as i32;
            for (i, id) in ids.into_iter().enumerate() {
                let i = i as i32;
                push((i % cols) * 2 - cols, 0, (i / cols) * 2 - cols, id);
            }
        }
    }
    out
}

/// Centre of the placed blocks' bounding box (block centres, not corners),
/// used as the orbit anchor so rotation is always around the model itself.
fn center_of(placed: &[(BlockPos, BlockStateId)]) -> Vec3 {
    if placed.is_empty() {
        return Vec3::new(0.5, 0.5, 0.5);
    }
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for (pos, _) in placed {
        let c = Vec3::new(pos.x as f32 + 0.5, pos.y as f32 + 0.5, pos.z as f32 + 0.5);
        lo = lo.min(c);
        hi = hi.max(c);
    }
    (lo + hi) * 0.5
}

/// Bundled texture packs the user can cycle with F / `/pack <name>`.
/// Faithful packs: textures by the Faithful Resource Pack team
/// (<https://faithfulpack.net>), Faithful License v4, credit in-pack.
const PACK_PRESETS: [(&str, Option<&str>); 2] = [
    ("Faithful 32x", Some("faithful-32x")),
    ("Faithful 64x", Some("faithful-64x")),
];

struct PreviewApp {
    registry: Registry,
    atlas: ProceduralAtlas,
    current: BlockStateId,
    layout: Layout,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    yaw: f32,
    pitch: f32,
    distance: f32,
    auto_rotate: bool,
    day_factor: f32,
    dragging: bool,
    last_cursor: Option<(f64, f64)>,
    command: Option<String>,
    status: String,
    mesh_quads: u32,
    /// Index into `PACK_PRESETS` for F-key cycling.
    pack_index: usize,
    /// Orbit anchor: centre of the placed blocks' bounding box.
    scene_center: Vec3,
    last_frame: Instant,
    fatal: Option<String>,
}

impl PreviewApp {
    fn gallery_cols(&self) -> u32 {
        ((self.registry.len() - 1) as f64).sqrt().ceil() as u32
    }

    fn fit_distance(&mut self) {
        let (w, h, d) = self.layout.bounds(self.gallery_cols());
        let span = w.max(h).max(d);
        self.distance = (span * 1.9 + 2.5).clamp(3.0, 60.0);
    }

    fn rebuild_scene(&mut self) {
        if self.renderer.is_none() {
            return;
        }
        let gallery_cols = self.gallery_cols();
        let placed = placements(&self.registry, self.current, self.layout);
        let mut world = World::new();
        let mut chunks = Vec::new();
        for cx in -2..=2 {
            for cz in -2..=2 {
                let cp = ChunkPos::new(cx, cz);
                world.insert_chunk(cp, ChunkColumn::new());
                chunks.push(cp);
            }
        }
        // Neutral pedestal under single/compare/gallery so silhouettes
        // and support-requiring props read clearly.
        if matches!(
            self.layout,
            Layout::Single | Layout::Compare | Layout::Gallery
        ) {
            let (w, _, d) = self.layout.bounds(gallery_cols);
            let (hw, hd) = ((w / 2.0) as i32 + 1, (d / 2.0) as i32 + 1);
            for x in -hw..=hw {
                for z in -hd..=hd {
                    let _ = world.set_block(
                        BlockPos::new(x, -1, z),
                        builtin::OAK_SLAB_BOTTOM,
                        &self.registry,
                    );
                }
            }
        }
        self.scene_center = center_of(&placed);
        for (pos, id) in placed {
            let _ = world.set_block(pos, id, &self.registry);
        }
        let mut lighting = LightEngine::new();
        let _ = lighting.relight_chunks(&mut world, &self.registry, &chunks);
        let renderer = self.renderer.as_mut().expect("checked above");
        renderer.clear_sections();
        let mut mesher = Mesher::with_capacity([2048, 256, 64, 256]);
        self.mesh_quads = 0;
        for &cp in &chunks {
            for sy in 0..SECTION_COUNT as i32 {
                if let Ok(snap) = world.build_section_snapshot(cp.section_pos(sy)) {
                    let mesh = mesher.mesh_section(&snap, &self.registry);
                    if !mesh.is_empty() {
                        self.mesh_quads += mesh.stats.total_quads;
                        renderer.upload_section(mesh);
                    }
                }
            }
        }
        let lines = spec_lines(&self.registry, self.current, self.layout, self.mesh_quads);
        println!("[preview] {}", lines.join(" | "));
        if let Some(window) = &self.window {
            window.set_title(&format!(
                "ZaCraftntion Block Preview - {} - {}",
                self.registry.get(self.current).map_or("?", |d| d.key),
                self.layout.label()
            ));
        }
    }

    fn set_pack(&mut self, index: usize) {
        let (label, dir) = PACK_PRESETS[index % PACK_PRESETS.len()];
        let atlas = if let Some(dir) = dir {
            let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join("packs")
                .join(dir);
            match load_resource_pack(&path) {
                Ok((loaded, summary)) => {
                    self.status = format!(
                        "pack {} ({} tiles, {}x)",
                        summary.name, summary.replaced_count, summary.tile_size
                    );
                    loaded
                }
                Err(e) => {
                    self.status = format!("pack {label} failed: {e}");
                    return;
                }
            }
        } else {
            "pack Procedural (16x)".clone_into(&mut self.status);
            ProceduralAtlas::generate()
        };
        self.pack_index = index % PACK_PRESETS.len();
        self.atlas = atlas;
        // Atlas texture size changes with tile resolution: rebuild renderer.
        if let Some(window) = self.window.clone() {
            let phys = window.inner_size();
            let cfg = RendererConfig::for_chunk_radius(2);
            match Renderer::new_blocking_with_atlas(
                window,
                phys.width,
                phys.height,
                cfg,
                &self.atlas,
            ) {
                Ok(renderer) => {
                    self.renderer = Some(renderer);
                    self.rebuild_scene();
                }
                Err(e) => self.status = format!("renderer rebuild failed: {e}"),
            }
        }
        println!("[preview] {}", self.status);
    }

    fn set_block(&mut self, id: BlockStateId) {
        self.current = id;
        self.rebuild_scene();
    }

    fn cycle(&mut self, delta: i32) {
        let len = self.registry.len() as i32;
        let next = (i32::from(self.current.get()) - 1 + delta).rem_euclid(len - 1) + 1;
        self.set_block(BlockStateId::new(next as u16));
    }

    fn set_layout(&mut self, layout: Layout) {
        self.layout = layout;
        self.fit_distance();
        self.rebuild_scene();
    }

    fn run_command(&mut self, raw: &str, event_loop: &ActiveEventLoop) {
        let mut parts = raw.trim().trim_start_matches('/').split_whitespace();
        let Some(cmd) = parts.next() else { return };
        let arg = parts.next().unwrap_or("");
        let num = |default: u32, max: u32| arg.parse::<u32>().unwrap_or(default).clamp(1, max);
        match cmd {
            "block" => match resolve_block(&self.registry, arg) {
                Some(id) => self.set_block(id),
                None => self.status = format!("unknown block {arg}"),
            },
            "next" => self.cycle(1),
            "prev" => self.cycle(-1),
            "single" => self.set_layout(Layout::Single),
            "row" => self.set_layout(Layout::Row(num(9, 32))),
            "grid" | "floor" => self.set_layout(Layout::Floor(num(9, 32))),
            "wall" => self.set_layout(Layout::Wall(num(9, 32))),
            "stack" => self.set_layout(Layout::Stack(num(9, 32))),
            "cube" => self.set_layout(Layout::Cube(num(3, 9))),
            "compare" => self.set_layout(Layout::Compare),
            "pack" => {
                let idx = match arg {
                    "faithful32" | "faithful-32x" | "32" => Some(0),
                    "faithful64" | "faithful-64x" | "64" => Some(1),
                    _ => None,
                };
                match idx {
                    Some(i) => self.set_pack(i),
                    None => {
                        "pack faithful32|faithful64".clone_into(&mut self.status);
                    }
                }
            }
            "gallery" => self.set_layout(Layout::Gallery),
            "specs" => {
                for line in spec_lines(&self.registry, self.current, self.layout, self.mesh_quads) {
                    println!("[specs] {line}");
                }
            }
            "day" => self.day_factor = 1.0,
            "dusk" => self.day_factor = 0.45,
            "night" => self.day_factor = 0.0,
            "rotate" => self.auto_rotate = arg != "off",
            "zoom" => {
                if let Ok(d) = arg.parse::<f32>() {
                    self.distance = d.clamp(1.5, 80.0);
                }
            }
            "help" => {
                "block <name> | single row[n] grid[n] floor[n] wall[n] stack[n] cube[n] compare gallery specs day dusk night rotate on|off zoom <d> quit"
                    .clone_into(&mut self.status);
            }
            "quit" | "exit" => event_loop.exit(),
            other => self.status = format!("unknown command {other} (try help)"),
        }
    }

    fn camera(&self) -> Camera {
        let target = self.scene_center;
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let pos = target + Vec3::new(sy * cp, sp, cy * cp) * self.distance;
        // Forward must be (target - pos) normalised =
        // (-sin yaw cos pitch, -sin pitch, -cos yaw cos pitch).
        // Camera forward is (sin t cos f, sin f, -cos t cos f), so
        // f = -pitch and t = -yaw. (yaw + PI flipped the z sign and the
        // camera never actually looked at the anchor.)
        let mut cam = Camera::new(pos, -self.yaw, -self.pitch);
        cam.far = 256.0;
        cam
    }

    fn overlay_vertices(&self, width: u32, height: u32) -> Vec<HudVertex> {
        let mut cmds: Vec<DrawCmd> = Vec::new();
        let mut lines = spec_lines(&self.registry, self.current, self.layout, self.mesh_quads);
        lines.push(format!(
            "pack {}  F cycle pack  drag orbit  wheel zoom  Left/Right block  1-8 layout  C compare  R rotate  T light  P shot  / command",
            PACK_PRESETS[self.pack_index].0
        ));
        if !self.status.is_empty() {
            lines.push(self.status.clone());
        }
        if let Some(cmd) = &self.command {
            lines.push(format!("/{cmd}_"));
        }
        let scale = 2.0_f32;
        let line_h = 18.0_f32;
        let panel_w = 760.0_f32.min(width as f32 - 16.0);
        let panel_h = line_h * lines.len() as f32 + 14.0;
        cmds.push(DrawCmd::Rect {
            x: 8.0,
            y: 8.0,
            w: panel_w,
            h: panel_h,
            color: [0.02, 0.02, 0.04, 0.72],
        });
        for (i, line) in lines.iter().enumerate() {
            cmds.push(DrawCmd::Text {
                x: 16.0,
                y: 14.0 + i as f32 * line_h,
                scale,
                color: [0.92, 0.95, 1.0, 1.0],
                text: line.clone(),
            });
        }
        let expanded = expand_text(&cmds);
        let (wf, hf) = (width as f32, height as f32);
        let mut out = Vec::with_capacity(expanded.len() * 6);
        for cmd in &expanded {
            if let DrawCmd::Rect { x, y, w, h, color } = *cmd {
                let ndc = |px: f32, py: f32| [px / wf * 2.0 - 1.0, 1.0 - py / hf * 2.0];
                for pos in [
                    ndc(x, y),
                    ndc(x + w, y),
                    ndc(x + w, y + h),
                    ndc(x, y),
                    ndc(x + w, y + h),
                    ndc(x, y + h),
                ] {
                    out.push(HudVertex {
                        pos,
                        uv: [-1.0, -1.0],
                        color,
                    });
                }
            }
        }
        out
    }
}

impl ApplicationHandler for PreviewApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("ZaCraftntion Block Preview")
            .with_inner_size(LogicalSize::new(1280, 800));
        let window = match event_loop.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                self.fatal = Some(format!("window: {e}"));
                event_loop.exit();
                return;
            }
        };
        let phys = window.inner_size();
        let cfg = RendererConfig::for_chunk_radius(2);
        match Renderer::new_blocking_with_atlas(
            Arc::clone(&window),
            phys.width,
            phys.height,
            cfg,
            &self.atlas,
        ) {
            Ok(renderer) => {
                println!(
                    "[preview] adapter {} backend {}",
                    renderer.adapter_summary().name,
                    renderer.adapter_summary().backend
                );
                self.renderer = Some(renderer);
                self.window = Some(window);
                self.fit_distance();
                self.rebuild_scene();
                self.last_frame = Instant::now();
            }
            Err(e) => {
                self.fatal = Some(e.to_string());
                event_loop.exit();
            }
        }
    }

    #[allow(clippy::too_many_lines)] // single winit event dispatch match, like viewer
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(r) = self.renderer.as_mut() {
                    r.resize(size.width, size.height);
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
                        self.yaw -= (position.x - lx) as f32 * 0.0035;
                        self.pitch =
                            (self.pitch + (position.y - ly) as f32 * 0.0035).clamp(-1.35, 1.45);
                    }
                    self.last_cursor = Some((position.x, position.y));
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let steps = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
                };
                self.distance = (self.distance * (1.0 - steps * 0.04)).clamp(1.5, 80.0);
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state != ElementState::Pressed {
                    return;
                }
                if self.command.is_some() {
                    match event.logical_key {
                        Key::Named(winit::keyboard::NamedKey::Enter) => {
                            let cmd = self.command.take().unwrap_or_default();
                            self.run_command(&cmd, event_loop);
                        }
                        Key::Named(winit::keyboard::NamedKey::Escape) => self.command = None,
                        Key::Named(winit::keyboard::NamedKey::Backspace) => {
                            if let Some(c) = self.command.as_mut() {
                                c.pop();
                            }
                        }
                        Key::Character(ref s) => {
                            if let Some(c) = self.command.as_mut() {
                                c.push_str(s);
                            }
                        }
                        Key::Named(winit::keyboard::NamedKey::Space) => {
                            if let Some(c) = self.command.as_mut() {
                                c.push(' ');
                            }
                        }
                        _ => {}
                    }
                    return;
                }
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::Escape) => event_loop.exit(),
                    PhysicalKey::Code(KeyCode::Slash) => self.command = Some(String::new()),
                    PhysicalKey::Code(KeyCode::ArrowRight | KeyCode::Tab) => self.cycle(1),
                    PhysicalKey::Code(KeyCode::ArrowLeft) => self.cycle(-1),
                    PhysicalKey::Code(KeyCode::Digit1) => self.set_layout(Layout::Single),
                    PhysicalKey::Code(KeyCode::Digit2) => self.set_layout(Layout::Row(9)),
                    PhysicalKey::Code(KeyCode::Digit3) => self.set_layout(Layout::Floor(3)),
                    PhysicalKey::Code(KeyCode::Digit4) => self.set_layout(Layout::Floor(9)),
                    PhysicalKey::Code(KeyCode::Digit5) => self.set_layout(Layout::Wall(9)),
                    PhysicalKey::Code(KeyCode::Digit6) => self.set_layout(Layout::Stack(9)),
                    PhysicalKey::Code(KeyCode::Digit7) => self.set_layout(Layout::Cube(3)),
                    PhysicalKey::Code(KeyCode::Digit8) => self.set_layout(Layout::Gallery),
                    PhysicalKey::Code(KeyCode::KeyC) => self.set_layout(Layout::Compare),
                    PhysicalKey::Code(KeyCode::KeyR) => self.auto_rotate = !self.auto_rotate,
                    PhysicalKey::Code(KeyCode::KeyF) => {
                        let next = self.pack_index + 1;
                        self.set_pack(next);
                    }
                    PhysicalKey::Code(KeyCode::KeyT) => {
                        self.day_factor = match self.day_factor {
                            x if x > 0.9 => 0.45,
                            x if x > 0.2 => 0.0,
                            _ => 1.0,
                        };
                    }
                    PhysicalKey::Code(KeyCode::KeyP) => {
                        let cam = self.camera();
                        let name = format!(
                            "preview-{}-{}.ppm",
                            self.registry
                                .get(self.current)
                                .map_or("block", |d| d.key.trim_start_matches("zc:")),
                            self.layout.label().replace([' ', '/'], "-")
                        );
                        if let Some(r) = self.renderer.as_mut() {
                            match r.save_screenshot_ppm(
                                std::path::Path::new(&name),
                                &cam,
                                self.day_factor,
                            ) {
                                Ok(()) => self.status = format!("screenshot {name}"),
                                Err(e) => self.status = format!("screenshot failed: {e}"),
                            }
                        }
                    }
                    _ => {}
                }
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = now.duration_since(self.last_frame).as_secs_f32().min(0.1);
                self.last_frame = now;
                if self.auto_rotate && !self.dragging {
                    self.yaw += dt * 0.35;
                }
                let (w, h) = self.window.as_ref().map_or((1280, 800), |win| {
                    let s = win.inner_size();
                    (s.width, s.height)
                });
                let overlay = self.overlay_vertices(w, h);
                let cam = self.camera();
                if let Some(r) = self.renderer.as_mut() {
                    if let Err(e) = r.render_frame_ui(&cam, self.day_factor, None, &[], &overlay) {
                        self.fatal = Some(e.to_string());
                        event_loop.exit();
                        return;
                    }
                }
                if let Some(win) = &self.window {
                    win.request_redraw();
                }
            }
            _ => {}
        }
    }
}

fn self_test(registry: &Registry) {
    for layout in [
        Layout::Single,
        Layout::Row(9),
        Layout::Floor(3),
        Layout::Floor(9),
        Layout::Wall(9),
        Layout::Stack(9),
        Layout::Cube(3),
        Layout::Compare,
        Layout::Gallery,
    ] {
        let placed = placements(registry, builtin::GRASS_BLOCK, layout);
        println!("layout {:<28} placements {}", layout.label(), placed.len());
    }
    for line in spec_lines(registry, builtin::GRASS_BLOCK, Layout::Wall(9), 0) {
        println!("spec {line}");
    }
    assert_eq!(
        placements(registry, builtin::STONE, Layout::Wall(9)).len(),
        81
    );
    assert_eq!(
        placements(registry, builtin::STONE, Layout::Cube(3)).len(),
        27
    );
    assert_eq!(
        placements(registry, builtin::STONE, Layout::Gallery).len(),
        registry.len() - 1
    );
    let single = center_of(&placements(registry, builtin::STONE, Layout::Single));
    assert_eq!(single, Vec3::new(0.5, 0.5, 0.5), "single anchor {single}");
    let wall = center_of(&placements(registry, builtin::STONE, Layout::Wall(9)));
    assert_eq!(wall, Vec3::new(0.5, 4.5, 0.5), "wall anchor {wall}");
    let gallery = center_of(&placements(registry, builtin::STONE, Layout::Gallery));
    println!("anchors single {single} wall {wall} gallery {gallery}");
    println!("block_preview self-test OK");
}

fn main() {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    let registry = Registry::builtin();
    if args.self_test {
        self_test(&registry);
        return;
    }
    let current = resolve_block(&registry, &args.block).unwrap_or_else(|| {
        eprintln!("unknown block {}, starting on grass_block", args.block);
        builtin::GRASS_BLOCK
    });
    // Faithful only: default 32x, --pack faithful64 or an external path.
    let pack_owned = match args.pack.as_deref().map(|p| p.to_str()) {
        Some(Some("faithful64")) => {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/packs/faithful-64x")
        }
        Some(_) => args.pack.clone().unwrap_or_default(),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/packs/faithful-32x"),
    };
    let mut atlas = ProceduralAtlas::generate();
    {
        let pack = &pack_owned;
        match load_resource_pack(pack) {
            Ok((loaded, summary)) => {
                atlas = loaded;
                println!(
                    "[preview] pack {} replaced {} fallback {}",
                    summary.name, summary.replaced_count, summary.fallback_count
                );
            }
            Err(e) => eprintln!("[preview] pack failed, procedural atlas: {e}"),
        }
    }
    let mut app = PreviewApp {
        registry,
        atlas,
        current,
        layout: args.layout,
        window: None,
        renderer: None,
        yaw: 0.7,
        pitch: 0.45,
        distance: 5.0,
        auto_rotate: true,
        day_factor: 1.0,
        dragging: false,
        last_cursor: None,
        command: None,
        status: String::new(),
        mesh_quads: 0,
        pack_index: usize::from(
            args.pack.as_deref().and_then(|p| p.to_str()) == Some("faithful64"),
        ),
        scene_center: Vec3::new(0.5, 0.5, 0.5),
        last_frame: Instant::now(),
        fatal: None,
    };
    let event_loop = EventLoop::new().expect("event loop");
    event_loop.set_control_flow(ControlFlow::Poll);
    if let Err(e) = event_loop.run_app(&mut app) {
        eprintln!("event loop: {e}");
        std::process::exit(1);
    }
    if let Some(fatal) = app.fatal {
        eprintln!("fatal: {fatal}");
        std::process::exit(1);
    }
}
