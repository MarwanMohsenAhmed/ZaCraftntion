//! Integration tests for entity texture loading from resource packs
//! (`[entities]` in `pack.toml`, `load_entity_textures`, and
//! `load_entity_textures_from_memory`) plus verification against the generated
//! villager UV sample sheet.

use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use zc_render::{
    load_entity_textures, load_entity_textures_from_memory, load_resource_pack, ResourcePackError,
    ResourcePackManifest,
};

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempPackDir {
    path: PathBuf,
}

impl TempPackDir {
    fn new(label: &str) -> Self {
        let id = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("zc_ent_tex_{label}_{}_{id}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp pack dir");
        Self { path: dir }
    }
}

impl Drop for TempPackDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn encode_solid_rgba_png(w: u32, h: u32, rgba: [u8; 4]) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().expect("png header");
        let mut data = Vec::with_capacity((w as usize) * (h as usize) * 4);
        for _ in 0..(w as usize * h as usize) {
            data.extend_from_slice(&rgba);
        }
        writer.write_image_data(&data).expect("png pixels");
    }
    out
}

#[test]
fn manifest_parses_entities_section_and_rejects_bad_entries() {
    let valid = r#"
[pack]
format_version = 1
name = "Entity Sample Pack"
license = "CC0-1.0"

[entities]
villager = "entities/villager.png"
iron_golem = "entities/iron_golem.png"
"#;
    let parsed = ResourcePackManifest::parse(valid).expect("valid [entities] parses");
    assert_eq!(parsed.entities.len(), 2);
    assert_eq!(
        parsed.entities.get("villager").map(String::as_str),
        Some("entities/villager.png")
    );
    assert_eq!(
        parsed.entities.get("iron_golem").map(String::as_str),
        Some("entities/iron_golem.png")
    );

    // Duplicate [entities] section rejected.
    let dup_sec = r#"
[pack]
name = "Dup"
license = "CC0-1.0"
[entities]
villager = "entities/villager.png"
[entities]
zombie = "entities/zombie.png"
"#;
    assert!(matches!(
        ResourcePackManifest::parse(dup_sec),
        Err(ResourcePackError::ManifestSyntax { .. })
    ));

    // Duplicate entity key rejected.
    let dup_key = r#"
[pack]
name = "DupKey"
license = "CC0-1.0"
[entities]
villager = "entities/a.png"
villager = "entities/b.png"
"#;
    assert!(matches!(
        ResourcePackManifest::parse(dup_key),
        Err(ResourcePackError::ManifestSyntax { .. })
    ));

    // Uppercase / invalid entity key rejected.
    let bad_key = r#"
[pack]
name = "BadKey"
license = "CC0-1.0"
[entities]
Villager = "entities/villager.png"
"#;
    assert!(matches!(
        ResourcePackManifest::parse(bad_key),
        Err(ResourcePackError::ManifestSyntax { .. })
    ));

    // Path traversal rejected.
    let bad_path = r#"
[pack]
name = "Escape"
license = "CC0-1.0"
[entities]
villager = "../villager.png"
"#;
    assert!(matches!(
        ResourcePackManifest::parse(bad_path),
        Err(ResourcePackError::InvalidTilePath { .. })
    ));
}

#[test]
fn load_villager_assembled_sample_from_disk_and_memory() {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf();
    let sample_png_path = repo_root
        .join("docs")
        .join("assets")
        .join("entity-textures")
        .join("villager")
        .join("villager_assembled_sample.png");
    let png_bytes = fs::read(&sample_png_path).expect("villager_assembled_sample.png exists");

    // 1. Load from memory
    let manifest = r#"
[pack]
format_version = 1
name = "Villager Texture Sample"
license = "CC0-1.0"

[entities]
villager = "entities/villager.png"
"#;
    let mem_pack = load_entity_textures_from_memory(manifest, |rel| {
        if rel == "entities/villager.png" {
            Ok(png_bytes.clone())
        } else {
            Err(io::Error::new(io::ErrorKind::NotFound, rel))
        }
    })
    .expect("load entity textures from memory");

    assert_eq!(mem_pack.len(), 1);
    assert!(!mem_pack.is_empty());
    let tex = mem_pack.get("villager").expect("villager texture present");
    assert_eq!((tex.width, tex.height), (64, 64));

    // Verify head FRONT region (x=8..16, y=8..18) is reddish (RED heat-map color).
    let front_avg = tex
        .average_region_rgba(8, 8, 8, 10)
        .expect("non-transparent head front");
    assert!(
        front_avg[0] > 0.6 && front_avg[0] > front_avg[2] * 2.0,
        "expected red-dominant FRONT face, got {front_avg:?}"
    );
    // Verify head TOP region (x=8..16, y=0..8) is yellowish (R and G high, B low).
    let top_avg = tex
        .average_region_rgba(8, 0, 8, 8)
        .expect("non-transparent head top");
    assert!(
        top_avg[0] > 0.6 && top_avg[1] > 0.5 && top_avg[2] < 0.35,
        "expected yellow-dominant TOP face, got {top_avg:?}"
    );

    // 2. Load from disk pack directory and verify ResourcePackSummary reports entity_count == 1
    let dir = TempPackDir::new("villager_disk");
    fs::create_dir_all(dir.path.join("entities")).expect("create entities dir");
    fs::write(dir.path.join("pack.toml"), manifest).expect("write pack.toml");
    fs::write(dir.path.join("entities/villager.png"), &png_bytes).expect("write villager.png");

    let (_atlas, summary) = load_resource_pack(&dir.path).expect("block atlas loads");
    assert_eq!(summary.entity_count, 1);

    let disk_pack = load_entity_textures(&dir.path).expect("disk entity textures load");
    assert_eq!(disk_pack, mem_pack);
}

#[test]
fn entity_textures_validate_dimensions_and_empty_packs() {
    // Pack without [entities] returns empty pack cleanly.
    let no_entities = r#"
[pack]
name = "Blocks Only"
license = "CC0-1.0"
"#;
    let empty = load_entity_textures_from_memory(no_entities, |_| unreachable!())
        .expect("pack without [entities] succeeds");
    assert!(empty.is_empty());

    // 64x32 rectangular sheet (standard quadruped/creeper UV) is accepted.
    let manifest_rect = r#"
[pack]
name = "Rect Sheet"
license = "CC0-1.0"
[entities]
pig = "entities/pig.png"
"#;
    let png_64x32 = encode_solid_rgba_png(64, 32, [240, 160, 175, 255]);
    let rect_pack = load_entity_textures_from_memory(manifest_rect, |_| Ok(png_64x32.clone()))
        .expect("64x32 entity UV sheet accepted");
    let pig = rect_pack.get("pig").expect("pig present");
    assert_eq!((pig.width, pig.height), (64, 32));
    assert_eq!(pig.sample_uv(0.5, 0.5), [240, 160, 175, 255]);

    // Non-power-of-two size (48x48) is rejected.
    let bad_png = encode_solid_rgba_png(48, 48, [255, 0, 0, 255]);
    let err = load_entity_textures_from_memory(manifest_rect, |_| Ok(bad_png.clone())).unwrap_err();
    assert!(matches!(
        err,
        ResourcePackError::UnsupportedTileSize {
            width: 48,
            height: 48,
            ..
        }
    ));
}

#[test]
fn load_bedrock_entity_textures_supports_png_and_tga_from_external_dir() {
    use std::collections::BTreeMap;
    use zc_render::load_bedrock_entity_textures;

    let dir = TempPackDir::new("bedrock_ext");
    fs::create_dir_all(dir.path.join("textures/entity")).expect("mkdir");

    // 1. Write a 32x32 PNG for zombie
    let png_bytes = encode_solid_rgba_png(32, 32, [64, 140, 72, 255]);
    fs::write(dir.path.join("textures/entity/zombie.png"), &png_bytes).expect("write png");

    // 2. Write a 16x16 uncompressed 32-bit top-origin TGA for spider (BGRA order)
    let mut tga = vec![0u8; 18 + 16 * 16 * 4];
    tga[2] = 2; // uncompressed true-color
    tga[12..14].copy_from_slice(&16u16.to_le_bytes());
    tga[14..16].copy_from_slice(&16u16.to_le_bytes());
    tga[16] = 32; // 32-bit BGRA
    tga[17] = 0x20; // top-left origin
    for i in 0..(16 * 16) {
        let o = 18 + i * 4;
        tga[o] = 30; // B
        tga[o + 1] = 20; // G
        tga[o + 2] = 180; // R
        tga[o + 3] = 255; // A
    }
    fs::write(dir.path.join("textures/entity/spider.tga"), &tga).expect("write tga");

    let mut paths = BTreeMap::new();
    paths.insert("zombie".to_owned(), "textures/entity/zombie".to_owned());
    paths.insert("spider".to_owned(), "textures/entity/spider".to_owned());
    paths.insert(
        "missing_mob".to_owned(),
        "textures/entity/missing".to_owned(),
    );

    let loaded = load_bedrock_entity_textures(&dir.path, &paths);
    assert_eq!(loaded.len(), 2);
    assert_eq!(
        loaded.get("zc:zombie").unwrap().pixel(0, 0),
        Some([64, 140, 72, 255])
    );
    assert_eq!(
        loaded.get("spider").unwrap().pixel(0, 0),
        Some([180, 20, 30, 255])
    );
    assert!(loaded.get("missing_mob").is_none());
}
