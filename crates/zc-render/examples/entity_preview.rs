//! External entity/mob preview window (outside the game).
//!
//! Browse all 85 registered mobs, play every animation (`idle`, `walk`, `run`,
//! `attack`, `hurt`, `sit`, `fly`), toggle states/variants (`baby`, `tamed`,
//! `angry`, villager `profession`), and preview loaded pack / UV heat-map
//! textures applied per mob part — with orbit camera, live spec HUD, and `/`
//! command line, matching `block_preview`.
//!
//! Run:
//! ```powershell
//! cargo run --release -p zc-render --example entity_preview
//! cargo run --release -p zc-render --example entity_preview -- --mob villager --anim walk
//! cargo run --release -p zc-render --example entity_preview -- --mob wolf --baby --tamed --angry
//! cargo run --release -p zc-render --example entity_preview -- --pack <dir>
//! cargo run -p zc-render --example entity_preview -- --self-test
//! ```
//!
//! Mouse: drag = orbit, wheel = zoom.
//! Keys: Left/Right or Tab cycle mob, 1..7 animations (idle/walk/run/attack/hurt/sit/fly),
//! Space pause/play, B baby, M tamed, A angry, V cycle profession/variant,
//! H toggle heat-map/pack texture, G toggle gallery (all 85 mobs), C compare trio,
//! R auto-rotate, T day/dusk/night, P screenshot PPM, `/` command line, Esc quit.

#![forbid(unsafe_code)]
#![allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use glam::Vec3;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use zc_entities::{build_mob_model_boxes, BedrockPack, MobKind, MOB_DEFS};
use zc_lighting::LightEngine;
use zc_meshing::Mesher;
use zc_registry::{builtin, Registry};
use zc_render::{
    load_bedrock_entity_textures, load_entity_textures, load_entity_textures_from_memory,
    load_resource_pack, Camera, EntityBox, EntityTexture, EntityTexturePack, HudVertex,
    ProceduralAtlas, Renderer, RendererConfig,
};
use zc_ui::{expand_text, DrawCmd};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World, SECTION_COUNT};

const PROFESSION_NAMES: [&str; 15] = [
    "none",
    "armorer",
    "butcher",
    "cartographer",
    "cleric",
    "farmer",
    "fisherman",
    "fletcher",
    "leatherworker",
    "librarian",
    "mason",
    "nitwit",
    "shepherd",
    "toolsmith",
    "weaponsmith",
];

const PROFESSION_ACCENTS: [[f32; 4]; 15] = [
    [0.55, 0.40, 0.25, 1.0], // none
    [0.35, 0.38, 0.42, 1.0], // armorer
    [0.82, 0.28, 0.28, 1.0], // butcher
    [0.86, 0.80, 0.56, 1.0], // cartographer
    [0.52, 0.24, 0.68, 1.0], // cleric
    [0.78, 0.66, 0.24, 1.0], // farmer
    [0.24, 0.52, 0.72, 1.0], // fisherman
    [0.64, 0.48, 0.28, 1.0], // fletcher
    [0.46, 0.28, 0.16, 1.0], // leatherworker
    [0.74, 0.18, 0.22, 1.0], // librarian
    [0.52, 0.52, 0.54, 1.0], // mason
    [0.24, 0.58, 0.26, 1.0], // nitwit
    [0.88, 0.86, 0.82, 1.0], // shepherd
    [0.32, 0.34, 0.36, 1.0], // toolsmith
    [0.26, 0.26, 0.30, 1.0], // weaponsmith
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum AnimState {
    Idle,
    Walk,
    Run,
    Attack,
    Hurt,
    Sit,
    Fly,
}

impl AnimState {
    const ALL: [Self; 7] = [
        Self::Idle,
        Self::Walk,
        Self::Run,
        Self::Attack,
        Self::Hurt,
        Self::Sit,
        Self::Fly,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Walk => "walk",
            Self::Run => "run",
            Self::Attack => "attack",
            Self::Hurt => "hurt",
            Self::Sit => "sit",
            Self::Fly => "fly",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        match s {
            "idle" => Some(Self::Idle),
            "walk" => Some(Self::Walk),
            "run" => Some(Self::Run),
            "attack" => Some(Self::Attack),
            "hurt" => Some(Self::Hurt),
            "sit" => Some(Self::Sit),
            "fly" => Some(Self::Fly),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum PreviewMode {
    Single,
    Compare,
    Gallery,
}

impl PreviewMode {
    fn label(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::Compare => "compare",
            Self::Gallery => "gallery (all 85)",
        }
    }
}

#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Copy, Debug)]
struct MobVariantState {
    baby: bool,
    tamed: bool,
    angry: bool,
    profession: usize,
    use_texture: bool,
}

impl Default for MobVariantState {
    fn default() -> Self {
        Self {
            baby: false,
            tamed: false,
            angry: false,
            profession: 0,
            use_texture: true,
        }
    }
}

struct Args {
    mob: String,
    anim: AnimState,
    mode: PreviewMode,
    pack: Option<PathBuf>,
    bedrock_pack: Option<PathBuf>,
    variant: MobVariantState,
    self_test: bool,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args {
        mob: "villager".to_owned(),
        anim: AnimState::Walk,
        mode: PreviewMode::Single,
        pack: None,
        bedrock_pack: None,
        variant: MobVariantState::default(),
        self_test: false,
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--mob" => args.mob = it.next().ok_or("--mob needs a name")?,
            "--anim" => {
                let v = it.next().ok_or("--anim needs a state")?;
                args.anim = AnimState::parse(&v).ok_or_else(|| format!("unknown anim {v}"))?;
            }
            "--mode" => {
                let v = it.next().ok_or("--mode needs single|compare|gallery")?;
                args.mode = match v.as_str() {
                    "single" => PreviewMode::Single,
                    "compare" => PreviewMode::Compare,
                    "gallery" => PreviewMode::Gallery,
                    _ => return Err(format!("unknown mode {v}")),
                };
            }
            "--pack" => args.pack = Some(PathBuf::from(it.next().ok_or("--pack needs a dir")?)),
            "--bedrock-pack" => {
                args.bedrock_pack = Some(PathBuf::from(
                    it.next().ok_or("--bedrock-pack needs a dir")?,
                ));
            }
            "--baby" => args.variant.baby = true,
            "--tamed" => args.variant.tamed = true,
            "--angry" => args.variant.angry = true,
            "--profession" => {
                let v = it.next().ok_or("--profession needs 0..14")?;
                let p: usize = v.parse().map_err(|_| format!("invalid profession {v}"))?;
                args.variant.profession = p % PROFESSION_NAMES.len();
            }
            "--no-tex" => args.variant.use_texture = false,
            "--self-test" => args.self_test = true,
            "--help" | "-h" => {
                println!(
                    "entity_preview [--mob <name>] [--anim idle|walk|run|attack|hurt|sit|fly] \
                     [--mode single|compare|gallery] [--pack <dir>] [--baby] [--tamed] [--angry] \
                     [--profession <0..14>] [--no-tex] [--self-test]"
                );
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Ok(args)
}

fn bare_mob_key(key: &str) -> &str {
    key.strip_prefix("zc:").unwrap_or(key)
}

fn resolve_mob_index(name: &str) -> Option<usize> {
    let bare = bare_mob_key(name);
    MOB_DEFS.iter().position(|d| bare_mob_key(d.key) == bare)
}

/// Loads built-in heat-map / assembled sample textures from `docs/assets/entity-textures/`
/// for any mob not already provided by the active resource pack.
fn load_sample_heatmap_textures(pack: &mut EntityTexturePack) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .map(|p| p.join("docs/assets/entity-textures"));
    let Some(samples_dir) = root else {
        return;
    };
    if !samples_dir.is_dir() {
        return;
    }
    for def in MOB_DEFS {
        let bare = bare_mob_key(def.key);
        if pack.get(bare).is_some() {
            continue;
        }
        let sample_png = samples_dir
            .join(bare)
            .join(format!("{bare}_assembled_sample.png"));
        let Ok(bytes) = fs::read(&sample_png) else {
            continue;
        };
        let manifest = format!(
            "[pack]\nname = \"Sample\"\nlicense = \"CC0-1.0\"\n[entities]\n{bare} = \"tex.png\"\n"
        );
        if let Ok(loaded) = load_entity_textures_from_memory(&manifest, |rel| {
            if rel == "tex.png" {
                Ok(bytes.clone())
            } else {
                Err(io::Error::new(io::ErrorKind::NotFound, rel))
            }
        }) {
            if let Some(tex) = loaded.get(bare) {
                pack.insert(tex.clone());
            }
        }
    }
}

fn sample_part_color_from_texture(tex: &EntityTexture, part_idx: usize) -> Option<[f32; 4]> {
    // Map articulated box index to representative UV net regions (64x64 standard layout).
    match part_idx {
        0 => tex.average_region_rgba(22, 26, 8, 12), // torso FRONT
        1 => tex.average_region_rgba(8, 8, 8, 10),   // head FRONT
        2 | 3 => tex.average_region_rgba(4, 26, 4, 12), // legs FRONT
        _ => tex.average_region_rgba(48, 26, 4, 8),  // arms / appendages FRONT
    }
}

/// Builds all articulated `EntityBox` parts for one mob at `feet` with full animation
/// and variant state (baby, tamed, angry, profession, and optional heat-map/pack texture).
#[allow(clippy::too_many_lines)]
fn build_preview_mob_boxes(
    kind: MobKind,
    feet: [f32; 3],
    anim: AnimState,
    time_sec: f32,
    variant: MobVariantState,
    tex_pack: &EntityTexturePack,
    bedrock: Option<&BedrockPack>,
) -> Vec<EntityBox> {
    let (walk_phase, head_yaw, head_pitch, y_offset, hurt_flash) = match anim {
        AnimState::Idle => (
            0.0,
            (time_sec * 1.1).sin() * 0.25,
            (time_sec * 0.8).sin() * 0.08,
            0.0,
            false,
        ),
        AnimState::Walk => (
            time_sec * 5.0,
            (time_sec * 1.5).sin() * 0.18,
            0.0,
            0.0,
            false,
        ),
        AnimState::Run => (
            time_sec * 10.5,
            (time_sec * 2.0).sin() * 0.12,
            0.12,
            (time_sec * 10.5).sin().abs() * 0.08,
            false,
        ),
        AnimState::Attack => (
            (time_sec * 12.0).sin() * 1.8,
            0.0,
            -0.22 * (time_sec * 12.0).sin().abs(),
            0.0,
            false,
        ),
        AnimState::Hurt => (
            0.6,
            0.35,
            -0.3,
            0.06,
            ((time_sec * 6.0) as u32).is_multiple_of(2),
        ),
        AnimState::Sit => (0.0, (time_sec * 0.9).sin() * 0.2, 0.05, -0.22, false),
        AnimState::Fly => (
            time_sec * 14.0,
            (time_sec * 1.2).sin() * 0.2,
            -0.12,
            0.45 + (time_sec * 3.0).sin() * 0.12,
            false,
        ),
    };

    let angry_jitter = if variant.angry {
        (time_sec * 24.0).sin() * 0.03
    } else {
        0.0
    };
    let origin = [
        feet[0] + angry_jitter,
        (feet[1] + y_offset).max(0.0),
        feet[2],
    ];
    let def = kind.def();
    let pack_tex = if variant.use_texture {
        tex_pack.get(def.key)
    } else {
        None
    };

    let mut out = Vec::new();
    if let Some(bp) = bedrock {
        if let Some(b_boxes) = bp.build_mob_boxes(
            kind,
            origin,
            0.0,
            head_yaw,
            head_pitch,
            walk_phase,
            Some(anim.label()),
            time_sec,
            variant.baby,
        ) {
            for (idx, b) in b_boxes.into_iter().enumerate() {
                let mut color = if hurt_flash {
                    [1.0, 0.25, 0.25, 1.0]
                } else if let Some(tex) = pack_tex {
                    let face = b.faces[0];
                    let sx = (tex.width as f32) / (b.texture_size[0].max(1) as f32);
                    let sy = (tex.height as f32) / (b.texture_size[1].max(1) as f32);
                    let uv_x = (face.u * sx).max(0.0) as u32;
                    let uv_y = (face.v * sy).max(0.0) as u32;
                    let uv_w = (face.w * sx).max(1.0) as u32;
                    let uv_h = (face.h * sy).max(1.0) as u32;
                    tex.average_region_rgba(uv_x, uv_y, uv_w, uv_h)
                        .unwrap_or(def.primary_color)
                } else {
                    def.primary_color
                };
                if variant.profession > 0 && idx == 0 && !hurt_flash {
                    let accent = PROFESSION_ACCENTS[variant.profession % PROFESSION_ACCENTS.len()];
                    color = [
                        color[0] * 0.45 + accent[0] * 0.55,
                        color[1] * 0.45 + accent[1] * 0.55,
                        color[2] * 0.45 + accent[2] * 0.55,
                        1.0,
                    ];
                }
                if variant.angry && !hurt_flash {
                    color = [
                        (color[0] * 1.25 + 0.15).min(1.0),
                        color[1] * 0.78,
                        color[2] * 0.78,
                        1.0,
                    ];
                }
                let (min, max) = if anim == AnimState::Sit {
                    let sy = |y: f32| feet[1] + (y - feet[1]) * 0.76;
                    (
                        [b.min[0], sy(b.min[1]), b.min[2]],
                        [b.max[0], sy(b.max[1]), b.max[2]],
                    )
                } else {
                    (b.min, b.max)
                };
                out.push(EntityBox { min, max, color });
            }
        }
    }

    if out.is_empty() {
        let parts = build_mob_model_boxes(
            kind,
            origin,
            0.0,
            head_yaw,
            head_pitch,
            walk_phase,
            variant.baby,
            hurt_flash,
        );
        out.reserve(parts.len() + 2);
        for (idx, part) in parts.into_iter().enumerate() {
            let mut color = if hurt_flash {
                part.color
            } else if let Some(tex) = pack_tex {
                sample_part_color_from_texture(tex, idx).unwrap_or(part.color)
            } else {
                part.color
            };

            // Profession accent tint on torso when profession != 0 and no texture overrides it
            if variant.profession > 0 && idx == 0 && !hurt_flash {
                let accent = PROFESSION_ACCENTS[variant.profession % PROFESSION_ACCENTS.len()];
                color = [
                    color[0] * 0.45 + accent[0] * 0.55,
                    color[1] * 0.45 + accent[1] * 0.55,
                    color[2] * 0.45 + accent[2] * 0.55,
                    1.0,
                ];
            }
            // Angry variant shifts tint slightly crimson
            if variant.angry && !hurt_flash {
                color = [
                    (color[0] * 1.25 + 0.15).min(1.0),
                    color[1] * 0.78,
                    color[2] * 0.78,
                    1.0,
                ];
            }
            // Sit state compresses vertical height slightly around feet
            let (min, max) = if anim == AnimState::Sit {
                let sy = |y: f32| feet[1] + (y - feet[1]) * 0.76;
                (
                    [part.min[0], sy(part.min[1]), part.min[2]],
                    [part.max[0], sy(part.max[1]), part.max[2]],
                )
            } else {
                (part.min, part.max)
            };
            out.push(EntityBox { min, max, color });
        }
    }

    // Visual badge boxes for Tamed (red/gold collar band) and Angry (crimson crest)
    let scale = if variant.baby { 0.55 } else { 1.0 };
    let h = (def.height as f32) * scale;
    let w = (def.width as f32) * scale;
    if variant.tamed {
        let cy = origin[1] + h * 0.68;
        let r = (w * 0.36).max(0.12);
        out.push(EntityBox {
            min: [origin[0] - r, cy - 0.04, origin[2] - r],
            max: [origin[0] + r, cy + 0.04, origin[2] + r],
            color: [0.92, 0.20, 0.20, 1.0],
        });
    }
    if variant.angry {
        let cy = origin[1] + h + 0.14;
        out.push(EntityBox {
            min: [origin[0] - 0.08, cy - 0.08, origin[2] - 0.08],
            max: [origin[0] + 0.08, cy + 0.08, origin[2] + 0.08],
            color: [1.0, 0.15, 0.10, 1.0],
        });
    }
    out
}

fn build_scene_entities(
    mob_index: usize,
    mode: PreviewMode,
    anim: AnimState,
    time_sec: f32,
    variant: MobVariantState,
    tex_pack: &EntityTexturePack,
    bedrock: Option<&BedrockPack>,
) -> Vec<EntityBox> {
    let mut out = Vec::new();
    match mode {
        PreviewMode::Single => {
            let kind = MOB_DEFS[mob_index].kind;
            out.extend(build_preview_mob_boxes(
                kind,
                [0.5, 1.0, 0.5],
                anim,
                time_sec,
                variant,
                tex_pack,
                bedrock,
            ));
        }
        PreviewMode::Compare => {
            let n = MOB_DEFS.len();
            let prev = (mob_index + n - 1) % n;
            let next = (mob_index + 1) % n;
            for (idx, x) in [(prev, -2.0_f32), (mob_index, 0.5_f32), (next, 3.0_f32)] {
                out.extend(build_preview_mob_boxes(
                    MOB_DEFS[idx].kind,
                    [x, 1.0, 0.5],
                    anim,
                    time_sec,
                    variant,
                    tex_pack,
                    bedrock,
                ));
            }
        }
        PreviewMode::Gallery => {
            let cols = 10_usize;
            for (idx, def) in MOB_DEFS.iter().enumerate() {
                let gx = (idx % cols) as f32 * 2.5 - 11.25;
                let gz = (idx / cols) as f32 * 2.5 - 10.0;
                out.extend(build_preview_mob_boxes(
                    def.kind,
                    [gx, 1.0, gz],
                    anim,
                    time_sec + (idx as f32) * 0.15,
                    variant,
                    tex_pack,
                    bedrock,
                ));
            }
        }
    }
    out
}

fn build_turntable_world(registry: &Registry, mode: PreviewMode) -> (World, Vec<ChunkPos>) {
    let mut world = World::new();
    let radius: i32 = match mode {
        PreviewMode::Single => 2,
        PreviewMode::Compare => 4,
        PreviewMode::Gallery => 14,
    };
    let cmin = (-radius).div_euclid(16);
    let cmax = radius.div_euclid(16);
    let mut chunks = Vec::new();
    for cx in cmin..=cmax {
        for cz in cmin..=cmax {
            let cp = ChunkPos::new(cx, cz);
            world.insert_chunk(cp, ChunkColumn::new());
            chunks.push(cp);
        }
    }
    for x in -radius..=radius {
        for z in -radius..=radius {
            let block = if (x + z).rem_euclid(2) == 0 {
                builtin::STONE
            } else {
                builtin::POLISHED_ANDESITE
            };
            let _ = world.set_block(BlockPos::new(x, 0, z), block, registry);
        }
    }
    (world, chunks)
}

fn upload_world(
    world: &mut World,
    chunks: &[ChunkPos],
    registry: &Registry,
    renderer: &mut Renderer,
) {
    let mut lights = LightEngine::new();
    let _ = lights.relight_chunks(world, registry, chunks);
    renderer.clear_sections();
    let mut mesher = Mesher::with_capacity([2048, 256, 64, 256]);
    for &cp in chunks {
        for sy in 0..SECTION_COUNT as i32 {
            if let Ok(snap) = world.build_section_snapshot(cp.section_pos(sy)) {
                let mesh = mesher.mesh_section(&snap, registry);
                if !mesh.is_empty() {
                    renderer.upload_section(mesh);
                }
            }
        }
    }
}

struct EntityPreviewApp {
    registry: Registry,
    atlas: ProceduralAtlas,
    entity_textures: EntityTexturePack,
    bedrock_pack: Option<BedrockPack>,
    mob_index: usize,
    anim: AnimState,
    playing: bool,
    anim_time: f32,
    mode: PreviewMode,
    variant: MobVariantState,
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
    last_frame: Instant,
    fatal: Option<String>,
}

impl EntityPreviewApp {
    fn camera(&self) -> Camera {
        let def = MOB_DEFS[self.mob_index];
        let anchor = match self.mode {
            PreviewMode::Single | PreviewMode::Compare => {
                Vec3::new(0.5, 1.0 + (def.height as f32) * 0.45, 0.5)
            }
            PreviewMode::Gallery => Vec3::new(0.0, 1.8, 0.0),
        };
        let cp = self.pitch.cos();
        let offset = Vec3::new(
            self.distance * cp * self.yaw.sin(),
            self.distance * self.pitch.sin(),
            self.distance * cp * self.yaw.cos(),
        );
        let pos = anchor + offset;
        let to = anchor - pos;
        let cam_yaw = to.x.atan2(-to.z);
        let cam_pitch = to.y.atan2(to.x.hypot(to.z));
        Camera::new(pos, cam_yaw, cam_pitch)
    }

    fn cycle_mob(&mut self, delta: isize) {
        let n = MOB_DEFS.len() as isize;
        self.mob_index = (self.mob_index as isize + delta).rem_euclid(n) as usize;
        self.status = format!("mob: {}", MOB_DEFS[self.mob_index].key);
    }

    fn set_mode(&mut self, mode: PreviewMode) {
        self.mode = mode;
        self.distance = match mode {
            PreviewMode::Single => 4.2,
            PreviewMode::Compare => 6.8,
            PreviewMode::Gallery => 24.0,
        };
        if let Some(r) = self.renderer.as_mut() {
            let (mut world, chunks) = build_turntable_world(&self.registry, self.mode);
            upload_world(&mut world, &chunks, &self.registry, r);
        }
        self.status = format!("mode: {}", mode.label());
    }

    fn spec_lines(&self) -> Vec<String> {
        let def = MOB_DEFS[self.mob_index];
        let tex_status = match self.entity_textures.get(def.key) {
            Some(t) if self.variant.use_texture => {
                format!("ON ({}x{} UV)", t.width, t.height)
            }
            Some(t) => format!("OFF ({}x{} loaded)", t.width, t.height),
            None => "procedural".to_owned(),
        };
        vec![
            format!(
                "{}  ({}/{})  cat {:?}  arch {:?}",
                def.key,
                self.mob_index + 1,
                MOB_DEFS.len(),
                def.category,
                def.archetype
            ),
            format!(
                "HP {:.0}  atk {:.1}  hitbox {:.2}x{:.2}  xp {}-{}",
                def.max_health, def.attack_damage, def.width, def.height, def.xp_min, def.xp_max
            ),
            format!(
                "anim {} ({})  mode {}  tex {}",
                self.anim.label(),
                if self.playing { "playing" } else { "paused" },
                self.mode.label(),
                tex_status
            ),
            format!(
                "variants: baby={} tamed={} angry={} prof={}",
                self.variant.baby,
                self.variant.tamed,
                self.variant.angry,
                PROFESSION_NAMES[self.variant.profession % PROFESSION_NAMES.len()]
            ),
            match self
                .bedrock_pack
                .as_ref()
                .and_then(|bp| bp.resolve_mob(def.kind))
            {
                Some(b) => format!(
                    "bedrock: {} ({} bones, {} cubes, {} anims)",
                    b.geometry_id, b.bone_count, b.cube_count, b.animation_count
                ),
                None => "bedrock: procedural fallback".to_owned(),
            },
        ]
    }

    fn run_command(&mut self, line: &str, event_loop: &ActiveEventLoop) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let Some(&cmd) = parts.first() else {
            return;
        };
        match cmd {
            "mob" => {
                if let Some(&name) = parts.get(1) {
                    if let Some(idx) = resolve_mob_index(name) {
                        self.mob_index = idx;
                        self.status = format!("mob: {}", MOB_DEFS[idx].key);
                    } else {
                        self.status = format!("unknown mob {name}");
                    }
                }
            }
            "next" => self.cycle_mob(1),
            "prev" => self.cycle_mob(-1),
            "idle" | "walk" | "run" | "attack" | "hurt" | "sit" | "fly" => {
                if let Some(a) = AnimState::parse(cmd) {
                    self.anim = a;
                    self.status = format!("anim: {}", a.label());
                }
            }
            "baby" => self.variant.baby = !self.variant.baby,
            "tamed" => self.variant.tamed = !self.variant.tamed,
            "angry" => self.variant.angry = !self.variant.angry,
            "prof" => {
                if let Some(p) = parts.get(1).and_then(|s| s.parse::<usize>().ok()) {
                    self.variant.profession = p % PROFESSION_NAMES.len();
                } else {
                    self.variant.profession =
                        (self.variant.profession + 1) % PROFESSION_NAMES.len();
                }
            }
            "tex" => {
                self.variant.use_texture = match parts.get(1).copied() {
                    Some("on") => true,
                    Some("off") => false,
                    _ => !self.variant.use_texture,
                };
            }
            "single" => self.set_mode(PreviewMode::Single),
            "compare" => self.set_mode(PreviewMode::Compare),
            "gallery" => self.set_mode(PreviewMode::Gallery),
            "day" => self.day_factor = 1.0,
            "dusk" => self.day_factor = 0.45,
            "night" => self.day_factor = 0.0,
            "rotate" => {
                self.auto_rotate = match parts.get(1).copied() {
                    Some("on") => true,
                    Some("off") => false,
                    _ => !self.auto_rotate,
                };
            }
            "zoom" => {
                if let Some(d) = parts.get(1).and_then(|s| s.parse::<f32>().ok()) {
                    self.distance = d.clamp(1.8, 60.0);
                }
            }
            "help" => {
                "mob/next/prev | idle/walk/run/attack/hurt/sit/fly | baby/tamed/angry/prof/tex | single/compare/gallery"
                    .clone_into(&mut self.status);
            }
            "quit" | "q" => event_loop.exit(),
            other => self.status = format!("unknown command {other} (try /help)"),
        }
    }

    fn overlay_vertices(&self, width: u32, height: u32) -> Vec<HudVertex> {
        let mut cmds = Vec::new();
        let lines = self.spec_lines();
        let pad = 10.0_f32;
        let scale = 2.0_f32;
        let line_h = 18.0_f32;
        let panel_h = pad * 2.0 + lines.len() as f32 * line_h;
        cmds.push(DrawCmd::Rect {
            x: 8.0,
            y: 8.0,
            w: 620.0,
            h: panel_h,
            color: [0.05, 0.06, 0.08, 0.78],
        });
        for (i, line) in lines.iter().enumerate() {
            cmds.push(DrawCmd::Text {
                x: 8.0 + pad,
                y: 8.0 + pad + i as f32 * line_h,
                text: line.clone(),
                scale,
                color: if i == 0 {
                    [1.0, 0.94, 0.55, 1.0]
                } else {
                    [0.92, 0.92, 0.92, 1.0]
                },
            });
        }

        let bar_y = height as f32 - 36.0;
        let footer = if let Some(cmd) = &self.command {
            format!("/{cmd}_")
        } else if !self.status.is_empty() {
            format!(
                "{}  |  Arrows mob  1-7 anim  Space play  B/M/A/V variants  H tex  G gallery  / cmd",
                self.status
            )
        } else {
            "Arrows mob  1-7 anim  Space play  B baby  M tamed  A angry  V prof  H tex  G gallery  / cmd"
                .to_owned()
        };
        cmds.push(DrawCmd::Rect {
            x: 8.0,
            y: bar_y,
            w: (width as f32 - 16.0).max(200.0),
            h: 28.0,
            color: [0.05, 0.06, 0.08, 0.78],
        });
        cmds.push(DrawCmd::Text {
            x: 16.0,
            y: bar_y + 6.0,
            text: footer,
            scale: 2.0,
            color: [0.85, 0.95, 1.0, 1.0],
        });

        let expanded = expand_text(&cmds);
        let w = width.max(1) as f32;
        let h = height.max(1) as f32;
        let mut out = Vec::with_capacity(expanded.len() * 6);
        for cmd in expanded {
            if let DrawCmd::Rect {
                x,
                y,
                w: rw,
                h: rh,
                color,
            } = cmd
            {
                let x0 = x / w * 2.0 - 1.0;
                let y0 = 1.0 - y / h * 2.0;
                let x1 = (x + rw) / w * 2.0 - 1.0;
                let y1 = 1.0 - (y + rh) / h * 2.0;
                for pos in [[x0, y0], [x0, y1], [x1, y1], [x0, y0], [x1, y1], [x1, y0]] {
                    out.push(HudVertex {
                        pos,
                        uv: [0.0, 0.0],
                        color,
                    });
                }
            }
        }
        out
    }
}

impl ApplicationHandler for EntityPreviewApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("ZaCraftntion — Entity Preview (85 Mobs)")
            .with_inner_size(LogicalSize::new(1280_u32, 800_u32));
        let win = Arc::new(event_loop.create_window(attrs).expect("create window"));
        let size = win.inner_size();
        let cfg = RendererConfig::default();
        let mut renderer = match pollster::block_on(Renderer::new_with_atlas(
            win.clone(),
            size.width.max(1),
            size.height.max(1),
            cfg,
            &self.atlas,
        )) {
            Ok(r) => r,
            Err(e) => {
                self.fatal = Some(e.to_string());
                event_loop.exit();
                return;
            }
        };
        let (mut world, chunks) = build_turntable_world(&self.registry, self.mode);
        upload_world(&mut world, &chunks, &self.registry, &mut renderer);
        self.renderer = Some(renderer);
        self.window = Some(win);
        self.last_frame = Instant::now();
    }

    #[allow(clippy::too_many_lines)]
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(r) = self.renderer.as_mut() {
                    r.resize(size.width.max(1), size.height.max(1));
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
            WindowEvent::CursorMoved { position, .. } if self.dragging => {
                if let Some((lx, ly)) = self.last_cursor {
                    self.yaw -= (position.x - lx) as f32 * 0.008;
                    self.pitch = (self.pitch + (position.y - ly) as f32 * 0.008).clamp(-0.3, 1.35);
                }
                self.last_cursor = Some((position.x, position.y));
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let dy = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 * 0.05,
                };
                self.distance = (self.distance * 0.9_f32.powf(dy)).clamp(1.8, 60.0);
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                if let Some(buf) = self.command.as_mut() {
                    match event.logical_key {
                        Key::Named(winit::keyboard::NamedKey::Escape) => self.command = None,
                        Key::Named(winit::keyboard::NamedKey::Backspace) => {
                            buf.pop();
                        }
                        Key::Named(winit::keyboard::NamedKey::Enter) => {
                            let line = self.command.take().unwrap_or_default();
                            self.run_command(&line, event_loop);
                        }
                        Key::Character(s) => buf.push_str(&s),
                        Key::Named(winit::keyboard::NamedKey::Space) => buf.push(' '),
                        _ => {}
                    }
                    return;
                }
                if matches!(event.logical_key.as_ref(), Key::Character("/")) {
                    self.command = Some(String::new());
                    return;
                }
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::Escape) => event_loop.exit(),
                    PhysicalKey::Code(KeyCode::ArrowRight | KeyCode::Tab) => self.cycle_mob(1),
                    PhysicalKey::Code(KeyCode::ArrowLeft) => self.cycle_mob(-1),
                    PhysicalKey::Code(KeyCode::Digit1) => self.anim = AnimState::Idle,
                    PhysicalKey::Code(KeyCode::Digit2) => self.anim = AnimState::Walk,
                    PhysicalKey::Code(KeyCode::Digit3) => self.anim = AnimState::Run,
                    PhysicalKey::Code(KeyCode::Digit4) => self.anim = AnimState::Attack,
                    PhysicalKey::Code(KeyCode::Digit5) => self.anim = AnimState::Hurt,
                    PhysicalKey::Code(KeyCode::Digit6) => self.anim = AnimState::Sit,
                    PhysicalKey::Code(KeyCode::Digit7) => self.anim = AnimState::Fly,
                    PhysicalKey::Code(KeyCode::Space) => self.playing = !self.playing,
                    PhysicalKey::Code(KeyCode::KeyB) => self.variant.baby = !self.variant.baby,
                    PhysicalKey::Code(KeyCode::KeyM) => self.variant.tamed = !self.variant.tamed,
                    PhysicalKey::Code(KeyCode::KeyA) => self.variant.angry = !self.variant.angry,
                    PhysicalKey::Code(KeyCode::KeyV) => {
                        self.variant.profession =
                            (self.variant.profession + 1) % PROFESSION_NAMES.len();
                    }
                    PhysicalKey::Code(KeyCode::KeyH) => {
                        self.variant.use_texture = !self.variant.use_texture;
                    }
                    PhysicalKey::Code(KeyCode::KeyG) => {
                        let next = if self.mode == PreviewMode::Gallery {
                            PreviewMode::Single
                        } else {
                            PreviewMode::Gallery
                        };
                        self.set_mode(next);
                    }
                    PhysicalKey::Code(KeyCode::KeyC) => {
                        let next = if self.mode == PreviewMode::Compare {
                            PreviewMode::Single
                        } else {
                            PreviewMode::Compare
                        };
                        self.set_mode(next);
                    }
                    PhysicalKey::Code(KeyCode::KeyR) => self.auto_rotate = !self.auto_rotate,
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
                            "entity-preview-{}-{}.ppm",
                            MOB_DEFS[self.mob_index].key,
                            self.anim.label()
                        );
                        if let Some(r) = self.renderer.as_mut() {
                            match r.save_screenshot_ppm(Path::new(&name), &cam, self.day_factor) {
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
                if self.playing {
                    self.anim_time += dt;
                }
                if self.auto_rotate && !self.dragging {
                    self.yaw += dt * 0.35;
                }
                let (w, h) = self.window.as_ref().map_or((1280, 800), |win| {
                    let s = win.inner_size();
                    (s.width, s.height)
                });
                let entities = build_scene_entities(
                    self.mob_index,
                    self.mode,
                    self.anim,
                    self.anim_time,
                    self.variant,
                    &self.entity_textures,
                    self.bedrock_pack.as_ref(),
                );
                let overlay = self.overlay_vertices(w, h);
                let cam = self.camera();
                if let Some(r) = self.renderer.as_mut() {
                    if let Err(e) =
                        r.render_frame_ui(&cam, self.day_factor, None, &entities, &overlay)
                    {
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

#[allow(clippy::too_many_lines)]
fn self_test(bedrock_dir: Option<&Path>) {
    let mut tex_pack = EntityTexturePack::new();
    load_sample_heatmap_textures(&mut tex_pack);
    assert!(
        tex_pack.get("villager").is_some(),
        "expected villager heat-map sample texture to load"
    );

    // Verify all 85 mobs across all 7 animations.
    assert_eq!(MOB_DEFS.len(), 85);
    for (idx, def) in MOB_DEFS.iter().enumerate() {
        for anim in AnimState::ALL {
            let boxes = build_preview_mob_boxes(
                def.kind,
                [0.5, 1.0, 0.5],
                anim,
                1.25,
                MobVariantState::default(),
                &tex_pack,
                None,
            );
            assert!(
                boxes.len() >= 2,
                "mob {} ({idx}) anim {:?} produced < 2 boxes",
                def.key,
                anim
            );
            for b in &boxes {
                assert!(b.min.iter().all(|v| v.is_finite()));
                assert!(b.max.iter().all(|v| v.is_finite()));
            }
        }
    }

    // Verify villager variants (baby, tamed, angry, all 15 professions) + heat-map texture.
    let villager_idx = resolve_mob_index("villager").expect("villager exists");
    let plain = build_preview_mob_boxes(
        MobKind::Villager,
        [0.5, 1.0, 0.5],
        AnimState::Walk,
        1.0,
        MobVariantState {
            use_texture: false,
            ..MobVariantState::default()
        },
        &tex_pack,
        None,
    );
    let textured = build_preview_mob_boxes(
        MobKind::Villager,
        [0.5, 1.0, 0.5],
        AnimState::Walk,
        1.0,
        MobVariantState {
            use_texture: true,
            ..MobVariantState::default()
        },
        &tex_pack,
        None,
    );
    assert_ne!(
        plain[0].color, textured[0].color,
        "villager heat-map texture should override procedural box color"
    );

    let full_variant = build_preview_mob_boxes(
        MobKind::Villager,
        [0.5, 1.0, 0.5],
        AnimState::Attack,
        0.5,
        MobVariantState {
            baby: true,
            tamed: true,
            angry: true,
            profession: 9, // librarian
            use_texture: true,
        },
        &tex_pack,
        None,
    );
    assert_eq!(full_variant.len(), textured.len() + 2);

    // Verify single, compare, and gallery (all 85 mobs) modes.
    let single = build_scene_entities(
        villager_idx,
        PreviewMode::Single,
        AnimState::Idle,
        0.0,
        MobVariantState::default(),
        &tex_pack,
        None,
    );
    let compare = build_scene_entities(
        villager_idx,
        PreviewMode::Compare,
        AnimState::Idle,
        0.0,
        MobVariantState::default(),
        &tex_pack,
        None,
    );
    let gallery = build_scene_entities(
        villager_idx,
        PreviewMode::Gallery,
        AnimState::Walk,
        1.0,
        MobVariantState::default(),
        &tex_pack,
        None,
    );
    assert!(compare.len() > single.len());
    assert!(gallery.len() >= 85 * 2);
    if let Some(bdir) = bedrock_dir {
        let bp = BedrockPack::load(bdir).expect("load bedrock pack");
        let report = bp.audit_all_mobs();
        let btex = load_bedrock_entity_textures(&bp.resource_pack_root, &bp.mob_texture_paths());
        for binding in &report.mapped {
            for anim in AnimState::ALL {
                let boxes = build_preview_mob_boxes(
                    binding.kind,
                    [0.5, 1.0, 0.5],
                    anim,
                    1.0,
                    MobVariantState::default(),
                    &btex,
                    Some(&bp),
                );
                assert!(
                    !boxes.is_empty(),
                    "empty bedrock boxes for {}",
                    binding.entity_id
                );
            }
        }
        println!(
            "bedrock self-test OK: geo_files={} unique_geos={} entity_files={} anim_files={} clips={} mapped={}/{} missing={} textures={}",
            report.geo_files,
            report.unique_geometries,
            report.entity_files,
            report.anim_files,
            report.unique_animations,
            report.mapped.len(),
            MOB_DEFS.len(),
            report.missing.len(),
            btex.len()
        );
    }
    println!(
        "entity_preview self-test OK: 85 mobs x 7 anims verified | villager heatmap loaded | gallery boxes={}",
        gallery.len()
    );
}

fn load_bedrock_assets(
    dir: Option<&Path>,
    entity_textures: &mut EntityTexturePack,
) -> Option<BedrockPack> {
    let dir = dir?;
    match BedrockPack::load(dir) {
        Ok(bp) => {
            let btex =
                load_bedrock_entity_textures(&bp.resource_pack_root, &bp.mob_texture_paths());
            println!(
                "[entity_preview] bedrock pack loaded: {} geo files, {} mapped mobs, {} textures",
                bp.geo_files_parsed,
                bp.audit_all_mobs().mapped.len(),
                btex.len()
            );
            for key in btex.keys() {
                if let Some(t) = btex.get(key) {
                    entity_textures.insert(t.clone());
                }
            }
            Some(bp)
        }
        Err(e) => {
            eprintln!("[entity_preview] bedrock pack failed, using procedural fallback: {e}");
            None
        }
    }
}

fn main() {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    if args.self_test {
        self_test(args.bedrock_pack.as_deref());
        return;
    }

    let registry = Registry::builtin();
    let mob_index = resolve_mob_index(&args.mob).unwrap_or_else(|| {
        eprintln!("unknown mob {}, starting on villager", args.mob);
        resolve_mob_index("villager").unwrap_or(0)
    });

    let pack_owned = match args.pack.as_deref().and_then(Path::to_str) {
        Some("faithful64") => {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/packs/faithful-64x")
        }
        Some(_) => args.pack.clone().unwrap_or_default(),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/packs/faithful-32x"),
    };
    let mut atlas = ProceduralAtlas::generate();
    let mut entity_textures = EntityTexturePack::new();
    if let Ok((loaded, summary)) = load_resource_pack(&pack_owned) {
        atlas = loaded;
        println!(
            "[entity_preview] pack {} | tiles {} | entities {}",
            summary.name, summary.replaced_count, summary.entity_count
        );
    }
    if let Ok(ep) = load_entity_textures(&pack_owned) {
        entity_textures = ep;
    }
    let bedrock_pack = load_bedrock_assets(args.bedrock_pack.as_deref(), &mut entity_textures);
    load_sample_heatmap_textures(&mut entity_textures);

    let mut app = EntityPreviewApp {
        registry,
        atlas,
        entity_textures,
        bedrock_pack,
        mob_index,
        anim: args.anim,
        playing: true,
        anim_time: 0.0,
        mode: args.mode,
        variant: args.variant,
        window: None,
        renderer: None,
        yaw: 0.65,
        pitch: 0.35,
        distance: match args.mode {
            PreviewMode::Single => 4.2,
            PreviewMode::Compare => 6.8,
            PreviewMode::Gallery => 24.0,
        },
        auto_rotate: true,
        day_factor: 1.0,
        dragging: false,
        last_cursor: None,
        command: None,
        status: String::new(),
        last_frame: Instant::now(),
        fatal: None,
    };

    let event_loop = EventLoop::new().expect("event loop");
    event_loop.set_control_flow(ControlFlow::Poll);
    if let Err(e) = event_loop.run_app(&mut app) {
        eprintln!("event loop: {e}");
        std::process::exit(1);
    }
    if let Some(err) = app.fatal {
        eprintln!("fatal: {err}");
        std::process::exit(1);
    }
}
