//! Integration tests for save v2 extended entity persistence (`SECTION_TAG_ENTITY_EXTRAS`).

use zc_registry::{builtin, BlockStateId, Registry};
use zc_save::{
    inspect_header, load_world, load_world_v2, save_world_v2, EntityExtraSave, EntitySave,
    PlayerSave, SaveMetadata,
};
use zc_world::{ChunkColumn, ChunkPos, World};

#[test]
fn save_v2_entity_extras_round_trip_and_v1_load_compat() {
    let reg = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());

    let meta = SaveMetadata {
        seed: 99,
        day_ticks: 6000,
        game_tick: 1200,
        player: PlayerSave {
            feet: [0.5, 1.0, 0.5],
            velocity: [0.0, 0.0, 0.0],
            yaw: 0.0,
            pitch: 0.0,
            fly: false,
            selected_slot: 0,
            hotbar: [
                builtin::STONE,
                BlockStateId::AIR,
                BlockStateId::AIR,
                BlockStateId::AIR,
                BlockStateId::AIR,
                BlockStateId::AIR,
                BlockStateId::AIR,
                BlockStateId::AIR,
                BlockStateId::AIR,
            ],
            health: 20.0,
        },
    };
    let entities = vec![EntitySave {
        kind_key: "zc:wolf".to_owned(),
        feet: [2.5, 1.0, 3.5],
        yaw: 1.2,
        health: 20.0,
    }];
    let extras = vec![
        EntityExtraSave {
            kind_key: "zc:wolf".to_owned(),
            feet: [2.5, 1.0, 3.5],
            yaw: 1.2,
            health: 20.0,
            baby_ticks: -12_000,
            custom_name: Some("Rex".to_owned()),
            persistent: true,
            tamed: true,
            sitting: true,
            saddled: false,
            villager_profession: 0,
            villager_gossip: 0,
            leashed_pos: Some([0.5, 1.0, 0.5]),
        },
        EntityExtraSave {
            kind_key: "zc:villager".to_owned(),
            feet: [5.5, 1.0, 5.5],
            yaw: 0.5,
            health: 20.0,
            baby_ticks: 0,
            custom_name: None,
            persistent: true,
            tamed: false,
            sitting: false,
            saddled: false,
            villager_profession: 8,
            villager_gossip: 40,
            leashed_pos: None,
        },
    ];

    let bytes = save_world_v2(&world, &reg, &meta, &[], &entities, &extras).unwrap();
    let info = inspect_header(&bytes).unwrap();
    assert_eq!(info.unknown_section_count, 0);
    assert_eq!(info.entity_count, 1);

    // Base v1 loader remains fully compatible and ignores the optional extras section.
    let v1_loaded = load_world(&bytes, &reg).unwrap();
    assert_eq!(v1_loaded.entities, entities);

    // v2 loader restores all extended entity fields losslessly.
    let v2_loaded = load_world_v2(&bytes, &reg).unwrap();
    assert_eq!(v2_loaded.entity_extras, extras);
}
