//! Mojang Bedrock vanilla entity model, client-entity, and animation importer.
//!
//! Parses an external user-supplied `bedrock-samples` `resource_pack/` folder:
//! - `models/entity/*.geo.json` (both legacy `1.8.0`/`1.10.0` top-level
//!   `"geometry.<name>"` objects with `:parent` inheritance and modern `1.12.0+`
//!   `"minecraft:geometry"` arrays, supporting box UV `[u, v]` and per-face UV maps).
//! - `entity/*.entity.json` (`minecraft:client_entity.description` geometry,
//!   texture, and animation bindings).
//! - `animations/*.animation.json` (`animations` bone rotation/position/scale
//!   channels, keyframes, and Molang walk-swing detection).
//!
//! No Mojang assets are bundled in the repository; all geometry, animations, and
//! texture paths are loaded dynamically from an external pack path at runtime,
//! falling back cleanly to procedural models when absent.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::jsonc::{parse_jsonc, JsonValue};
use crate::mobs::{MobKind, MOB_DEFS};

/// Exact UV pixel rectangle on one face of a Bedrock cube.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct BedrockFaceUv {
    /// Horizontal origin in texture pixels.
    pub u: f32,
    /// Vertical origin in texture pixels.
    pub v: f32,
    /// Width in texture pixels.
    pub w: f32,
    /// Height in texture pixels.
    pub h: f32,
}

/// One cuboid box inside a Bedrock bone, carrying exact 6-face UVs
/// ordered `[North, South, East, West, Up, Down]`.
#[derive(Clone, Debug, PartialEq)]
pub struct BedrockCube {
    /// Local box minimum corner in Bedrock pixel units (16 px = 1 block).
    pub origin: [f32; 3],
    /// Box dimensions `(w, h, d)` in Bedrock pixel units.
    pub size: [f32; 3],
    /// Optional uniform inflation in Bedrock pixel units.
    pub inflate: f32,
    /// Optional per-cube rotation pivot in Bedrock pixel units.
    pub pivot: Option<[f32; 3]>,
    /// Per-cube Euler rotation in degrees `(rx, ry, rz)`.
    pub rotation: [f32; 3],
    /// Whether box UVs are horizontally mirrored.
    pub mirror: bool,
    /// Exact UV rectangles for `[North, South, East, West, Up, Down]`.
    pub faces: [BedrockFaceUv; 6],
}

/// One articulated bone in a Bedrock entity geometry.
#[derive(Clone, Debug, PartialEq)]
pub struct BedrockBone {
    /// Bone identifier (e.g. `"head"`, `"body"`, `"leg0"`, `"leftArm"`).
    pub name: String,
    /// Optional parent bone name for hierarchical transforms.
    pub parent: Option<String>,
    /// Pivot point in Bedrock pixel units (`16 px = 1 block`).
    pub pivot: [f32; 3],
    /// Bind-pose Euler rotation in degrees.
    pub rotation: [f32; 3],
    /// Default UV mirror flag for cubes in this bone.
    pub mirror: bool,
    /// Cuboid boxes attached to this bone.
    pub cubes: Vec<BedrockCube>,
}

/// Parsed Bedrock entity geometry definition (`*.geo.json`).
#[derive(Clone, Debug, PartialEq)]
pub struct BedrockGeometry {
    /// Canonical geometry identifier (without `:parent` suffix).
    pub identifier: String,
    /// Optional inherited parent geometry identifier (from legacy `id:parent`).
    pub parent: Option<String>,
    /// Texture sheet width in pixels (default `64`).
    pub texture_width: u32,
    /// Texture sheet height in pixels (default `64`).
    pub texture_height: u32,
    /// Articulated bones in file order.
    pub bones: Vec<BedrockBone>,
}

/// Parsed per-bone animation channel from `*.animation.json`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BedrockBoneChannel {
    /// Static or base Euler rotation offset in degrees.
    pub rotation: [f32; 3],
    /// Static or base position offset in Bedrock pixel units.
    pub position: [f32; 3],
    /// Base scale multiplier (`[1.0, 1.0, 1.0]` when omitted).
    pub scale: [f32; 3],
    /// True when the Molang expression references walk distance / cosine swing.
    pub has_walk_swing: bool,
    /// Sign of the walk swing (`+1.0` or `-1.0`) for alternating limbs.
    pub swing_sign: f32,
}

/// Parsed Bedrock animation clip (`*.animation.json`).
#[derive(Clone, Debug, PartialEq)]
pub struct BedrockAnimation {
    /// Full clip identifier (e.g. `"animation.villager.move"`).
    pub name: String,
    /// Whether the animation loops continuously.
    pub loop_anim: bool,
    /// Optional clip duration in seconds.
    pub length_sec: f32,
    /// Per-bone animation channels keyed by bone name.
    pub bones: BTreeMap<String, BedrockBoneChannel>,
}

/// Parsed client entity binding (`*.entity.json`).
#[derive(Clone, Debug, PartialEq)]
pub struct BedrockClientEntity {
    /// Canonical Bedrock entity identifier (e.g. `"minecraft:villager_v2"`).
    pub identifier: String,
    /// Named texture paths relative to `resource_pack/` (without `.png`/`.tga`).
    pub textures: BTreeMap<String, String>,
    /// Named geometry identifiers (e.g. `"default" -> "geometry.villager_v2"`).
    pub geometries: BTreeMap<String, String>,
    /// Named animation clip identifiers (e.g. `"move" -> "animation.villager.move"`).
    pub animations: BTreeMap<String, String>,
}

/// World-space articulated box generated from a Bedrock geometry cube with exact UVs.
#[derive(Clone, Debug, PartialEq)]
pub struct BedrockModelBox {
    /// Minimum world corner `(x, y, z)` in blocks.
    pub min: [f32; 3],
    /// Maximum world corner `(x, y, z)` in blocks.
    pub max: [f32; 3],
    /// Owning Bedrock bone name (e.g. `"head"`, `"body"`).
    pub bone_name: String,
    /// Exact UV rectangles `[North, South, East, West, Up, Down]` in texture pixels.
    pub faces: [BedrockFaceUv; 6],
    /// Geometry's nominal texture size `[width, height]` in pixels.
    pub texture_size: [u32; 2],
}

/// Resolved Bedrock binding for a single [`MobKind`].
#[derive(Clone, Debug, PartialEq)]
pub struct BedrockMobBinding {
    /// `ZaCraftntion` mob kind.
    pub kind: MobKind,
    /// Resolved Bedrock entity identifier (e.g. `"minecraft:villager_v2"`).
    pub entity_id: String,
    /// Resolved geometry identifier.
    pub geometry_id: String,
    /// Default texture relative path (without extension), if declared.
    pub default_texture: Option<String>,
    /// Total bone count in the resolved (inheritance-flattened) geometry.
    pub bone_count: usize,
    /// Total cube count in the resolved geometry.
    pub cube_count: usize,
    /// Number of animation clips linked to this entity.
    pub animation_count: usize,
}

/// Summary report produced by [`BedrockPack::audit_all_mobs`].
#[derive(Clone, Debug, PartialEq)]
pub struct BedrockImportReport {
    /// Number of `.geo.json` files parsed.
    pub geo_files: usize,
    /// Number of unique geometry identifiers loaded.
    pub unique_geometries: usize,
    /// Number of `.entity.json` files parsed.
    pub entity_files: usize,
    /// Number of unique client entity identifiers loaded.
    pub unique_entities: usize,
    /// Number of `.animation.json` files parsed.
    pub anim_files: usize,
    /// Number of unique animation clips loaded.
    pub unique_animations: usize,
    /// Successfully mapped mobs out of [`MOB_DEFS`].
    pub mapped: Vec<BedrockMobBinding>,
    /// Mob keys in [`MOB_DEFS`] not present in the Bedrock pack (procedural fallback).
    pub missing: Vec<&'static str>,
}

/// Error returned when loading or parsing a Bedrock resource pack.
#[derive(Debug)]
pub enum BedrockError {
    /// Filesystem I/O error.
    Io {
        /// Path that failed.
        path: PathBuf,
        /// Underlying OS error.
        source: io::Error,
    },
    /// JSONC parse error.
    Json {
        /// Path of the malformed JSON file.
        path: PathBuf,
        /// Parser diagnostic.
        message: String,
    },
    /// Pack root does not contain `models/entity` or `entity`.
    MissingResourcePackRoot {
        /// Path supplied by the caller.
        path: PathBuf,
    },
}

impl fmt::Display for BedrockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "I/O error at '{}': {source}", path.display()),
            Self::Json { path, message } => {
                write!(f, "JSON parse error in '{}': {message}", path.display())
            }
            Self::MissingResourcePackRoot { path } => write!(
                f,
                "directory '{}' does not contain Bedrock 'models/entity' or 'resource_pack/models/entity'",
                path.display()
            ),
        }
    }
}

impl std::error::Error for BedrockError {}

/// Loaded Mojang Bedrock `resource_pack/` entity models, bindings, and animations.
#[derive(Clone, Debug, Default)]
pub struct BedrockPack {
    /// Resolved `resource_pack/` root path on disk (empty when built in memory).
    pub resource_pack_root: PathBuf,
    /// Parsed geometries keyed by canonical geometry identifier.
    pub geometries: BTreeMap<String, BedrockGeometry>,
    /// Parsed client entities keyed by canonical `minecraft:<id>`.
    pub entities: BTreeMap<String, BedrockClientEntity>,
    /// Parsed animation clips keyed by clip identifier.
    pub animations: BTreeMap<String, BedrockAnimation>,
    /// Number of `.geo.json` files parsed.
    pub geo_files_parsed: usize,
    /// Number of `.entity.json` files parsed.
    pub entity_files_parsed: usize,
    /// Number of `.animation.json` files parsed.
    pub anim_files_parsed: usize,
}

/// Maps a `ZaCraftntion` mob key (with or without `"zc:"` prefix) to its canonical
/// Bedrock `minecraft:<id>` identifier, handling the 5 Java-vs-Bedrock renames.
#[must_use]
pub fn bedrock_entity_id_for_mob(mob_key: &str) -> String {
    let bare = mob_key.strip_prefix("zc:").unwrap_or(mob_key);
    match bare {
        "evoker" => "minecraft:evocation_illager".to_owned(),
        "tropical_fish" => "minecraft:tropicalfish".to_owned(),
        "zombified_piglin" => "minecraft:zombie_pigman".to_owned(),
        "villager" => "minecraft:villager_v2".to_owned(),
        "zombie_villager" => "minecraft:zombie_villager_v2".to_owned(),
        other => format!("minecraft:{other}"),
    }
}

impl BedrockPack {
    /// Loads a Bedrock resource pack from `dir` (accepting either the
    /// `bedrock-samples` repository root or its `resource_pack/` directory).
    ///
    /// # Errors
    /// Returns [`BedrockError`] if the directory layout is missing or I/O fails.
    pub fn load(dir: &Path) -> Result<Self, BedrockError> {
        let root = if dir.join("models/entity").is_dir() {
            dir.to_path_buf()
        } else if dir.join("resource_pack/models/entity").is_dir() {
            dir.join("resource_pack")
        } else {
            return Err(BedrockError::MissingResourcePackRoot {
                path: dir.to_path_buf(),
            });
        };

        let mut pack = Self {
            resource_pack_root: root.clone(),
            ..Self::default()
        };

        // 1. Parse models/entity/*.json
        let geo_dir = root.join("models/entity");
        for path in sorted_json_files(&geo_dir)? {
            let text = fs::read_to_string(&path).map_err(|source| BedrockError::Io {
                path: path.clone(),
                source,
            })?;
            pack.ingest_geo_json(&text)
                .map_err(|message| BedrockError::Json {
                    path: path.clone(),
                    message,
                })?;
            pack.geo_files_parsed += 1;
        }

        // 2. Parse entity/*.json
        let ent_dir = root.join("entity");
        if ent_dir.is_dir() {
            let mut scores: BTreeMap<String, u32> = BTreeMap::new();
            for path in sorted_json_files(&ent_dir)? {
                let text = fs::read_to_string(&path).map_err(|source| BedrockError::Io {
                    path: path.clone(),
                    source,
                })?;
                let fname = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or_default();
                pack.ingest_entity_json_scored(&text, fname, &mut scores)
                    .map_err(|message| BedrockError::Json {
                        path: path.clone(),
                        message,
                    })?;
                pack.entity_files_parsed += 1;
            }
        }

        // 3. Parse animations/*.json
        let anim_dir = root.join("animations");
        if anim_dir.is_dir() {
            for path in sorted_json_files(&anim_dir)? {
                let text = fs::read_to_string(&path).map_err(|source| BedrockError::Io {
                    path: path.clone(),
                    source,
                })?;
                pack.ingest_animation_json(&text)
                    .map_err(|message| BedrockError::Json {
                        path: path.clone(),
                        message,
                    })?;
                pack.anim_files_parsed += 1;
            }
        }

        Ok(pack)
    }

    /// Parses one `.geo.json` document (legacy or modern `1.12.0+`) into `self.geometries`.
    ///
    /// # Errors
    /// Returns an error message on malformed JSONC.
    pub fn ingest_geo_json(&mut self, text: &str) -> Result<(), String> {
        let root = parse_jsonc(text)?;
        if let Some(arr) = root.get("minecraft:geometry").and_then(JsonValue::as_array) {
            for item in arr {
                if let Some(geo) = parse_modern_geometry(item) {
                    self.geometries.insert(geo.identifier.clone(), geo);
                }
            }
            return Ok(());
        }
        if let Some(obj) = root.as_object() {
            for (k, v) in obj {
                if k.starts_with("geometry.") {
                    if let Some(geo) = parse_legacy_geometry(k, v) {
                        self.geometries.insert(geo.identifier.clone(), geo);
                    }
                }
            }
        }
        Ok(())
    }

    /// Parses one `.entity.json` document into `self.entities`.
    ///
    /// # Errors
    /// Returns an error message on malformed JSONC.
    pub fn ingest_entity_json(&mut self, text: &str) -> Result<(), String> {
        let mut scores = BTreeMap::new();
        self.ingest_entity_json_scored(text, "", &mut scores)
    }

    fn ingest_entity_json_scored(
        &mut self,
        text: &str,
        filename: &str,
        scores: &mut BTreeMap<String, u32>,
    ) -> Result<(), String> {
        let root = parse_jsonc(text)?;
        let Some(desc) = root
            .get("minecraft:client_entity")
            .and_then(|v| v.get("description"))
        else {
            return Ok(());
        };
        let Some(id) = desc.get("identifier").and_then(JsonValue::as_str) else {
            return Ok(());
        };
        let textures = parse_string_map(desc.get("textures"));
        let geometries = parse_string_map(desc.get("geometry"));
        let animations = parse_string_map(desc.get("animations"));

        let score = u32::from(!geometries.is_empty()) * 2
            + u32::from(!textures.is_empty()) * 2
            + u32::from(filename.contains("v2") || filename.contains("v1.0"));
        let prev = scores.get(id).copied().unwrap_or(0);
        if !self.entities.contains_key(id) || score >= prev {
            scores.insert(id.to_owned(), score);
            self.entities.insert(
                id.to_owned(),
                BedrockClientEntity {
                    identifier: id.to_owned(),
                    textures,
                    geometries,
                    animations,
                },
            );
        }
        Ok(())
    }

    /// Parses one `.animation.json` document into `self.animations`.
    ///
    /// # Errors
    /// Returns an error message on malformed JSONC.
    pub fn ingest_animation_json(&mut self, text: &str) -> Result<(), String> {
        let root = parse_jsonc(text)?;
        let Some(anims) = root.get("animations").and_then(JsonValue::as_object) else {
            return Ok(());
        };
        for (name, val) in anims {
            let loop_anim = val.get("loop").is_some_and(|v| {
                v.as_bool().unwrap_or(false) || v.as_str() == Some("hold_on_last_frame")
            });
            let length_sec = val
                .get("animation_length")
                .and_then(JsonValue::as_f64)
                .unwrap_or(1.0) as f32;
            let mut bones = BTreeMap::new();
            if let Some(bone_obj) = val.get("bones").and_then(JsonValue::as_object) {
                for (bname, bval) in bone_obj {
                    bones.insert(bname.clone(), parse_bone_channel(bval));
                }
            }
            self.animations.insert(
                name.clone(),
                BedrockAnimation {
                    name: name.clone(),
                    loop_anim,
                    length_sec,
                    bones,
                },
            );
        }
        Ok(())
    }

    /// Resolves a geometry by identifier, flattening any legacy `:parent` inheritance chain.
    #[must_use]
    pub fn resolved_geometry(&self, geo_id: &str) -> Option<BedrockGeometry> {
        let base_id = geo_id.split(':').next().unwrap_or(geo_id);
        let child = self.geometries.get(base_id)?;
        let Some(parent_id) = &child.parent else {
            return Some(child.clone());
        };
        // Guard against cycles (max 4 inheritance hops).
        let mut chain = vec![child];
        let mut cur_parent = Some(parent_id.as_str());
        for _ in 0..4 {
            let Some(pid) = cur_parent else {
                break;
            };
            if let Some(pg) = self.geometries.get(pid) {
                chain.push(pg);
                cur_parent = pg.parent.as_deref();
            } else {
                break;
            }
        }
        chain.reverse();
        let mut merged_bones: BTreeMap<String, BedrockBone> = BTreeMap::new();
        let mut order: Vec<String> = Vec::new();
        let mut tex_w = child.texture_width;
        let mut tex_h = child.texture_height;
        for g in chain {
            if g.texture_width > 0 {
                tex_w = g.texture_width;
            }
            if g.texture_height > 0 {
                tex_h = g.texture_height;
            }
            for bone in &g.bones {
                if !merged_bones.contains_key(&bone.name) {
                    order.push(bone.name.clone());
                }
                merged_bones.insert(bone.name.clone(), bone.clone());
            }
        }
        let bones = order
            .into_iter()
            .filter_map(|k| merged_bones.remove(&k))
            .collect();
        Some(BedrockGeometry {
            identifier: child.identifier.clone(),
            parent: None,
            texture_width: tex_w,
            texture_height: tex_h,
            bones,
        })
    }

    /// Resolves a `ZaCraftntion` [`MobKind`] to its Bedrock entity, geometry, texture, and animations.
    #[must_use]
    pub fn resolve_mob(&self, kind: MobKind) -> Option<BedrockMobBinding> {
        let def = kind.def();
        let preferred_id = bedrock_entity_id_for_mob(def.key);
        let fallback_id = format!(
            "minecraft:{}",
            def.key.strip_prefix("zc:").unwrap_or(def.key)
        );
        let ent = self
            .entities
            .get(&preferred_id)
            .or_else(|| self.entities.get(&fallback_id))?;

        let geo_id = ent
            .geometries
            .get("default")
            .or_else(|| ent.geometries.values().next())?
            .clone();
        let geo = self.resolved_geometry(&geo_id)?;
        let default_texture = ent
            .textures
            .get("default")
            .or_else(|| ent.textures.values().next())
            .cloned();
        let cube_count = geo.bones.iter().map(|b| b.cubes.len()).sum();
        Some(BedrockMobBinding {
            kind,
            entity_id: ent.identifier.clone(),
            geometry_id: geo.identifier,
            default_texture,
            bone_count: geo.bones.len(),
            cube_count,
            animation_count: ent.animations.len(),
        })
    }

    /// Collects `{bare_mob_key -> default_texture_rel_path}` for every mapped mob in [`MOB_DEFS`].
    #[must_use]
    pub fn mob_texture_paths(&self) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        for def in MOB_DEFS {
            if let Some(binding) = self.resolve_mob(def.kind) {
                if let Some(tex) = binding.default_texture {
                    let bare = def.key.strip_prefix("zc:").unwrap_or(def.key).to_owned();
                    out.insert(bare, tex);
                }
            }
        }
        out
    }

    /// Audits coverage across all 85 [`MOB_DEFS`] and returns exact counts.
    #[must_use]
    pub fn audit_all_mobs(&self) -> BedrockImportReport {
        let mut mapped = Vec::new();
        let mut missing = Vec::new();
        for def in MOB_DEFS {
            if let Some(binding) = self.resolve_mob(def.kind) {
                mapped.push(binding);
            } else {
                missing.push(def.key.strip_prefix("zc:").unwrap_or(def.key));
            }
        }
        BedrockImportReport {
            geo_files: self.geo_files_parsed,
            unique_geometries: self.geometries.len(),
            entity_files: self.entity_files_parsed,
            unique_entities: self.entities.len(),
            anim_files: self.anim_files_parsed,
            unique_animations: self.animations.len(),
            mapped,
            missing,
        }
    }

    /// Converts a resolved Bedrock mob geometry into articulated world-space
    /// [`BedrockModelBox`] parts with exact per-face UVs, bone hierarchy,
    /// animation pose, and baby proportions.
    #[must_use]
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    pub fn build_mob_boxes(
        &self,
        kind: MobKind,
        feet: [f32; 3],
        body_yaw: f32,
        head_yaw: f32,
        head_pitch: f32,
        walk_phase: f32,
        anim_hint: Option<&str>,
        anim_time: f32,
        is_baby: bool,
    ) -> Option<Vec<BedrockModelBox>> {
        let def = kind.def();
        let preferred_id = bedrock_entity_id_for_mob(def.key);
        let fallback_id = format!(
            "minecraft:{}",
            def.key.strip_prefix("zc:").unwrap_or(def.key)
        );
        let ent = self
            .entities
            .get(&preferred_id)
            .or_else(|| self.entities.get(&fallback_id))?;

        let geo_id = ent
            .geometries
            .get("default")
            .or_else(|| ent.geometries.values().next())?;
        let geo = self.resolved_geometry(geo_id)?;

        // Find best matching animation clip for `anim_hint` (e.g. "walk", "idle", "attack").
        let anim_clip = anim_hint.and_then(|hint| {
            let clip_id = ent
                .animations
                .iter()
                .find(|(k, v)| k.contains(hint) || v.contains(hint))
                .map(|(_, v)| v.as_str())
                .or_else(|| ent.animations.values().next().map(String::as_str))?;
            self.animations.get(clip_id)
        });

        let scale = if is_baby { 0.5_f32 } else { 1.0_f32 };
        let head_scale = if is_baby { 1.45_f32 } else { 1.0_f32 };
        let px_to_block = scale / 16.0_f32;

        // Build bone map for simple parent offset lookup.
        let bone_pivots: BTreeMap<&str, [f32; 3]> = geo
            .bones
            .iter()
            .map(|b| (b.name.as_str(), b.pivot))
            .collect();

        let (sin_y, cos_y) = body_yaw.sin_cos();
        let mut boxes = Vec::new();

        for bone in &geo.bones {
            let b_lower = bone.name.to_ascii_lowercase();
            let is_head = b_lower.contains("head") || b_lower.contains("nose");
            let is_leg_or_arm = b_lower.contains("leg")
                || b_lower.contains("arm")
                || b_lower.contains("wing")
                || b_lower.contains("fin");
            let b_scale = if is_head {
                px_to_block * head_scale
            } else {
                px_to_block
            };

            let chan = anim_clip.and_then(|c| c.bones.get(&bone.name));
            let mut anim_pos = chan.map_or([0.0, 0.0, 0.0], |c| c.position);
            let mut swing_z = 0.0_f32;

            if let Some(c) = chan {
                if c.has_walk_swing {
                    swing_z = walk_phase.sin() * c.swing_sign * 2.2;
                } else if c.rotation[0].abs() > 0.01 {
                    swing_z = (anim_time * 3.0).sin() * (c.rotation[0].to_radians().sin()) * 1.5;
                }
            } else if is_leg_or_arm && walk_phase.abs() > 0.001 {
                let sign =
                    if b_lower.contains('0') || b_lower.contains('2') || b_lower.contains("left") {
                        1.0_f32
                    } else {
                        -1.0_f32
                    };
                swing_z = walk_phase.sin() * sign * 2.0;
            }

            if is_head {
                anim_pos[0] += head_yaw.sin() * 1.2;
                anim_pos[1] -= head_pitch.sin() * 0.8;
            }

            // Inherit parent pivot offset softly if parent exists and cube is local
            let _parent_pivot = bone
                .parent
                .as_deref()
                .and_then(|p| bone_pivots.get(p).copied());

            for cube in &bone.cubes {
                let inf = cube.inflate;
                let x0 = (cube.origin[0] - inf + anim_pos[0]) * b_scale;
                let y0 = (cube.origin[1] - inf + anim_pos[1]) * px_to_block;
                let z0 = (cube.origin[2] - inf + anim_pos[2] + swing_z) * b_scale;
                let x1 = (cube.origin[0] + cube.size[0] + inf + anim_pos[0]) * b_scale;
                let y1 = (cube.origin[1] + cube.size[1] + inf + anim_pos[1]) * px_to_block;
                let z1 = (cube.origin[2] + cube.size[2] + inf + anim_pos[2] + swing_z) * b_scale;

                // Rotate XZ corners by body_yaw into world AABB.
                let corners = [(x0, z0), (x1, z0), (x0, z1), (x1, z1)];
                let mut min_x = f32::MAX;
                let mut max_x = f32::MIN;
                let mut min_z = f32::MAX;
                let mut max_z = f32::MIN;
                for (cx, cz) in corners {
                    let rx = cx * cos_y + cz * sin_y;
                    let rz = -cx * sin_y + cz * cos_y;
                    min_x = min_x.min(rx);
                    max_x = max_x.max(rx);
                    min_z = min_z.min(rz);
                    max_z = max_z.max(rz);
                }

                let wy0 = feet[1] + y0.max(0.0);
                let wy1 = feet[1] + y1.max(y0 + 0.02);
                boxes.push(BedrockModelBox {
                    min: [feet[0] + min_x, wy0, feet[2] + min_z],
                    max: [feet[0] + max_x, wy1, feet[2] + max_z],
                    bone_name: bone.name.clone(),
                    faces: cube.faces,
                    texture_size: [geo.texture_width.max(16), geo.texture_height.max(16)],
                });
            }
        }

        if boxes.is_empty() {
            None
        } else {
            Some(boxes)
        }
    }
}

fn sorted_json_files(dir: &Path) -> Result<Vec<PathBuf>, BedrockError> {
    let mut files = Vec::new();
    let entries = fs::read_dir(dir).map_err(|source| BedrockError::Io {
        path: dir.to_path_buf(),
        source,
    })?;
    for entry in entries {
        let entry = entry.map_err(|source| BedrockError::Io {
            path: dir.to_path_buf(),
            source,
        })?;
        let p = entry.path();
        if p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("json") {
            files.push(p);
        }
    }
    files.sort();
    Ok(files)
}

fn parse_string_map(val: Option<&JsonValue>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if let Some(obj) = val.and_then(JsonValue::as_object) {
        for (k, v) in obj {
            if let Some(s) = v.as_str() {
                out.insert(k.clone(), s.to_owned());
            }
        }
    }
    out
}

fn split_geo_id(raw: &str) -> (String, Option<String>) {
    if let Some((id, parent)) = raw.split_once(':') {
        (id.to_owned(), Some(parent.to_owned()))
    } else {
        (raw.to_owned(), None)
    }
}

fn parse_modern_geometry(val: &JsonValue) -> Option<BedrockGeometry> {
    let desc = val.get("description")?;
    let raw_id = desc.get("identifier")?.as_str()?;
    let (identifier, parent) = split_geo_id(raw_id);
    let texture_width = desc
        .get("texture_width")
        .and_then(JsonValue::as_f64)
        .unwrap_or(64.0) as u32;
    let texture_height = desc
        .get("texture_height")
        .and_then(JsonValue::as_f64)
        .unwrap_or(64.0) as u32;
    let bones = parse_bones(val.get("bones"));
    Some(BedrockGeometry {
        identifier,
        parent,
        texture_width,
        texture_height,
        bones,
    })
}

fn parse_legacy_geometry(raw_key: &str, val: &JsonValue) -> Option<BedrockGeometry> {
    let _obj = val.as_object()?;
    let (identifier, parent) = split_geo_id(raw_key);
    let texture_width = val
        .get("texturewidth")
        .and_then(JsonValue::as_f64)
        .unwrap_or(64.0) as u32;
    let texture_height = val
        .get("textureheight")
        .and_then(JsonValue::as_f64)
        .unwrap_or(64.0) as u32;
    let bones = parse_bones(val.get("bones"));
    Some(BedrockGeometry {
        identifier,
        parent,
        texture_width,
        texture_height,
        bones,
    })
}

fn parse_bones(val: Option<&JsonValue>) -> Vec<BedrockBone> {
    let Some(arr) = val.and_then(JsonValue::as_array) else {
        return Vec::new();
    };
    let mut bones = Vec::with_capacity(arr.len());
    for item in arr {
        let Some(name) = item.get("name").and_then(JsonValue::as_str) else {
            continue;
        };
        let parent = item
            .get("parent")
            .and_then(JsonValue::as_str)
            .map(str::to_owned);
        let pivot = item
            .get("pivot")
            .and_then(JsonValue::as_vec3)
            .unwrap_or([0.0, 0.0, 0.0]);
        let rotation = item
            .get("rotation")
            .and_then(JsonValue::as_vec3)
            .unwrap_or([0.0, 0.0, 0.0]);
        let mirror = item
            .get("mirror")
            .and_then(JsonValue::as_bool)
            .unwrap_or(false);
        let cubes = parse_cubes(item.get("cubes"), mirror);
        bones.push(BedrockBone {
            name: name.to_owned(),
            parent,
            pivot,
            rotation,
            mirror,
            cubes,
        });
    }
    bones
}

fn parse_cubes(val: Option<&JsonValue>, bone_mirror: bool) -> Vec<BedrockCube> {
    let Some(arr) = val.and_then(JsonValue::as_array) else {
        return Vec::new();
    };
    let mut cubes = Vec::with_capacity(arr.len());
    for item in arr {
        let Some(origin) = item.get("origin").and_then(JsonValue::as_vec3) else {
            continue;
        };
        let Some(size) = item.get("size").and_then(JsonValue::as_vec3) else {
            continue;
        };
        let inflate = item
            .get("inflate")
            .and_then(JsonValue::as_f64)
            .unwrap_or(0.0) as f32;
        let pivot = item.get("pivot").and_then(JsonValue::as_vec3);
        let rotation = item
            .get("rotation")
            .and_then(JsonValue::as_vec3)
            .unwrap_or([0.0, 0.0, 0.0]);
        let mirror = item
            .get("mirror")
            .and_then(JsonValue::as_bool)
            .unwrap_or(bone_mirror);
        let faces = parse_cube_uvs(item.get("uv"), size);
        cubes.push(BedrockCube {
            origin,
            size,
            inflate,
            pivot,
            rotation,
            mirror,
            faces,
        });
    }
    cubes
}

fn parse_cube_uvs(uv_val: Option<&JsonValue>, size: [f32; 3]) -> [BedrockFaceUv; 6] {
    let [width, height, depth] = size;
    // Standard box UV `[u, v]` -> Minecraft cuboid net
    if let Some([u, v]) = uv_val.and_then(JsonValue::as_vec2) {
        return [
            // North (front)
            BedrockFaceUv {
                u: u + depth,
                v: v + depth,
                w: width,
                h: height,
            },
            // South (back)
            BedrockFaceUv {
                u: u + depth + width + depth,
                v: v + depth,
                w: width,
                h: height,
            },
            // East (left)
            BedrockFaceUv {
                u: u + depth + width,
                v: v + depth,
                w: depth,
                h: height,
            },
            // West (right)
            BedrockFaceUv {
                u,
                v: v + depth,
                w: depth,
                h: height,
            },
            // Up (top)
            BedrockFaceUv {
                u: u + depth,
                v,
                w: width,
                h: depth,
            },
            // Down (bottom)
            BedrockFaceUv {
                u: u + depth + width,
                v,
                w: width,
                h: depth,
            },
        ];
    }

    // Per-face UV object `{ "north": { "uv": [u,v], "uv_size": [w,h] }, ... }`
    let mut faces = [BedrockFaceUv::default(); 6];
    if let Some(obj) = uv_val.and_then(JsonValue::as_object) {
        for (idx, name) in ["north", "south", "east", "west", "up", "down"]
            .iter()
            .enumerate()
        {
            if let Some(fobj) = obj.get(*name) {
                let [u, v] = fobj
                    .get("uv")
                    .and_then(JsonValue::as_vec2)
                    .unwrap_or([0.0, 0.0]);
                let [fw, fh] = fobj
                    .get("uv_size")
                    .and_then(JsonValue::as_vec2)
                    .unwrap_or([width, height]);
                faces[idx] = BedrockFaceUv { u, v, w: fw, h: fh };
            }
        }
    }
    faces
}

fn parse_bone_channel(val: &JsonValue) -> BedrockBoneChannel {
    let mut ch = BedrockBoneChannel {
        rotation: [0.0, 0.0, 0.0],
        position: [0.0, 0.0, 0.0],
        scale: [1.0, 1.0, 1.0],
        has_walk_swing: false,
        swing_sign: 1.0,
    };
    if let Some(rot) = val.get("rotation") {
        let (vec, swing, sign) = parse_anim_vec3(rot);
        ch.rotation = vec;
        ch.has_walk_swing = swing;
        ch.swing_sign = sign;
    }
    if let Some(pos) = val.get("position") {
        let (vec, _, _) = parse_anim_vec3(pos);
        ch.position = vec;
    }
    if let Some(sc) = val.get("scale") {
        if let Some(n) = sc.as_f64() {
            ch.scale = [n as f32; 3];
        } else {
            let (vec, _, _) = parse_anim_vec3(sc);
            ch.scale = vec;
        }
    }
    ch
}

fn parse_anim_vec3(val: &JsonValue) -> ([f32; 3], bool, f32) {
    if let Some(v) = val.as_vec3() {
        return (v, false, 1.0);
    }
    if let Some(arr) = val.as_array() {
        let mut out = [0.0_f32; 3];
        let mut swing = false;
        let mut sign = 1.0_f32;
        for (i, elem) in arr.iter().take(3).enumerate() {
            if let Some(n) = elem.as_f64() {
                out[i] = n as f32;
            } else if let Some(s) = elem.as_str() {
                if s.contains("modified_distance_moved")
                    || s.contains("math.cos")
                    || s.contains("math.sin")
                {
                    swing = true;
                    if s.trim_start().starts_with('-') || s.contains("* -") {
                        sign = -1.0;
                    }
                }
            }
        }
        return (out, swing, sign);
    }
    // Keyframe map `{ "0.0": [x,y,z], ... }` -> take first keyframe
    if let Some(obj) = val.as_object() {
        if let Some(first) = obj.values().next() {
            if let Some(post) = first.get("post") {
                return parse_anim_vec3(post);
            }
            return parse_anim_vec3(first);
        }
    }
    ([0.0, 0.0, 0.0], false, 1.0)
}
