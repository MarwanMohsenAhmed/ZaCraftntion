//! Integration tests for the Bedrock vanilla entity model, client-entity, and
//! animation importer (`zc_entities::bedrock`) using synthetic JSONC fixtures
//! (no Mojang assets bundled in the repository).

use zc_entities::{bedrock_entity_id_for_mob, BedrockFaceUv, BedrockPack, MobKind, MOB_DEFS};

#[test]
#[allow(clippy::too_many_lines)]
fn bedrock_importer_parses_modern_and_legacy_geo_entity_and_animation() {
    let mut pack = BedrockPack::default();

    // 1. Legacy 1.8.0 base geometry with // comments & trailing commas
    let legacy_base = r#"{
        // Base humanoid skeleton
        "format_version": "1.8.0",
        "geometry.humanoid.base": {
            "texturewidth": 64,
            "textureheight": 64,
            "bones": [
                {
                    "name": "body",
                    "pivot": [0, 24, 0],
                    "cubes": [
                        { "origin": [-4, 12, -2], "size": [8, 12, 4], "uv": [16, 16], }
                    ],
                },
                {
                    "name": "leg0",
                    "pivot": [-2, 12, 0],
                    "cubes": [
                        { "origin": [-4, 0, -2], "size": [4, 12, 4], "uv": [0, 16] }
                    ]
                }
            ]
        }
    }"#;
    pack.ingest_geo_json(legacy_base)
        .expect("parse legacy base");

    // 2. Legacy child geometry inheriting `:geometry.humanoid.base` and adding head
    let legacy_child = r#"{
        "format_version": "1.8.0",
        "geometry.zombie.custom:geometry.humanoid.base": {
            "texturewidth": 64,
            "textureheight": 64,
            "bones": [
                {
                    "name": "head",
                    "parent": "body",
                    "pivot": [0, 24, 0],
                    "cubes": [
                        { "origin": [-4, 24, -4], "size": [8, 8, 8], "uv": [0, 0] }
                    ]
                }
            ]
        }
    }"#;
    pack.ingest_geo_json(legacy_child)
        .expect("parse legacy child");

    // 3. Modern 1.12.0 geometry with per-face UV map (villager)
    let modern_villager = r#"{
        "format_version": "1.12.0",
        "minecraft:geometry": [
            {
                "description": {
                    "identifier": "geometry.villager_v2",
                    "texture_width": 64,
                    "texture_height": 64
                },
                "bones": [
                    {
                        "name": "head",
                        "pivot": [0, 24, 0],
                        "cubes": [
                            {
                                "origin": [-4, 24, -4],
                                "size": [8, 10, 8],
                                "uv": {
                                    "north": { "uv": [8, 8], "uv_size": [8, 10] },
                                    "south": { "uv": [24, 8], "uv_size": [8, 10] },
                                    "up": { "uv": [8, 0], "uv_size": [8, 8] }
                                }
                            }
                        ]
                    },
                    {
                        "name": "body",
                        "pivot": [0, 24, 0],
                        "cubes": [
                            { "origin": [-4, 12, -3], "size": [8, 12, 6], "uv": [16, 20] }
                        ]
                    }
                ]
            }
        ]
    }"#;
    pack.ingest_geo_json(modern_villager)
        .expect("parse modern villager");

    // 4. Client entity definitions
    let ent_zombie = r#"{
        "format_version": "1.10.0",
        "minecraft:client_entity": {
            "description": {
                "identifier": "minecraft:zombie",
                "textures": { "default": "textures/entity/zombie/zombie" },
                "geometry": { "default": "geometry.zombie.custom" },
                "animations": { "walk": "animation.humanoid.walk" }
            }
        }
    }"#;
    let ent_villager = r#"{
        "format_version": "1.10.0",
        "minecraft:client_entity": {
            "description": {
                "identifier": "minecraft:villager_v2",
                "textures": { "default": "textures/entity/villager2/villager" },
                "geometry": { "default": "geometry.villager_v2" },
                "animations": { "move": "animation.humanoid.walk" }
            }
        }
    }"#;
    pack.ingest_entity_json(ent_zombie).expect("zombie entity");
    pack.ingest_entity_json(ent_villager)
        .expect("villager entity");

    // 5. Animation with Molang cosine walk swing
    let anim_json = r#"{
        "format_version": "1.8.0",
        "animations": {
            "animation.humanoid.walk": {
                "loop": true,
                "animation_length": 1.0,
                "bones": {
                    "leg0": {
                        "rotation": ["math.cos(query.modified_distance_moved * 38.17) * 80.0", 0.0, 0.0]
                    }
                }
            }
        }
    }"#;
    pack.ingest_animation_json(anim_json).expect("anim json");

    // Verify inheritance flattening for zombie (body + leg0 inherited + head added = 3 bones)
    let z_bind = pack.resolve_mob(MobKind::Zombie).expect("zombie resolves");
    assert_eq!(z_bind.bone_count, 3);
    assert_eq!(z_bind.cube_count, 3);
    assert_eq!(
        z_bind.default_texture.as_deref(),
        Some("textures/entity/zombie/zombie")
    );

    // Verify per-face UV preservation for villager head
    let v_boxes = pack
        .build_mob_boxes(
            MobKind::Villager,
            [0.0, 0.0, 0.0],
            0.0,
            0.0,
            0.0,
            1.2,
            Some("move"),
            0.5,
            false,
        )
        .expect("villager boxes");
    assert_eq!(v_boxes.len(), 2);
    assert_eq!(
        v_boxes[0].faces[0],
        BedrockFaceUv {
            u: 8.0,
            v: 8.0,
            w: 8.0,
            h: 10.0
        }
    );

    // Verify walk swing animation moves leg0 vs idle
    let z_idle = pack
        .build_mob_boxes(
            MobKind::Zombie,
            [0.0, 0.0, 0.0],
            0.0,
            0.0,
            0.0,
            0.0,
            Some("walk"),
            0.0,
            false,
        )
        .expect("zombie idle");
    let z_walk = pack
        .build_mob_boxes(
            MobKind::Zombie,
            [0.0, 0.0, 0.0],
            0.0,
            0.0,
            0.0,
            1.5,
            Some("walk"),
            0.5,
            false,
        )
        .expect("zombie walk");
    assert_ne!(z_idle, z_walk);

    // Verify Bedrock rename mapping helpers & audit report
    assert_eq!(
        bedrock_entity_id_for_mob("zc:evoker"),
        "minecraft:evocation_illager"
    );
    assert_eq!(
        bedrock_entity_id_for_mob("zombified_piglin"),
        "minecraft:zombie_pigman"
    );
    assert_eq!(
        bedrock_entity_id_for_mob("tropical_fish"),
        "minecraft:tropicalfish"
    );
    let report = pack.audit_all_mobs();
    assert_eq!(report.mapped.len(), 2);
    assert_eq!(report.missing.len(), MOB_DEFS.len() - 2);
}
