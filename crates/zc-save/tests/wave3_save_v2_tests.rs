#![allow(clippy::too_many_lines, clippy::float_cmp)]

//! Wave 3 save format v2 roundtrip and v1 -> v2 migration tests.

use zc_registry::{builtin, Registry};
use zc_save::{inspect_header, load_world, save_world, PlayerSave, SaveMetadata, FORMAT_VERSION};
use zc_world::{
    BeItemStack, BlockEntity, BlockPos, ChunkColumn, ChunkPos, ContainerKind, FurnaceBeKind, World,
};

fn sample_meta(seed: u64, game_tick: u64) -> SaveMetadata {
    SaveMetadata {
        seed,
        day_ticks: 6_000,
        game_tick,
        player: PlayerSave {
            feet: [0.5, 64.0, 0.5],
            velocity: [0.0, 0.0, 0.0],
            yaw: 0.0,
            pitch: 0.0,
            fly: false,
            selected_slot: 0,
            hotbar: [builtin::STONE; 9],
            health: 20.0,
        },
    }
}

fn setup_world() -> (Registry, World) {
    let registry = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    (registry, world)
}

#[test]
fn save_v2_roundtrip_all_block_entity_variants_and_nested_shulker() {
    let (registry, mut world) = setup_world();

    // 1. Container (chest with custom name, lock, partner, enchanted tool, nested shulker item)
    let chest_pos = BlockPos::new(1, 10, 1);
    world
        .set_block(chest_pos, builtin::CHEST, &registry)
        .unwrap();
    let mut chest = BlockEntity::new_container(ContainerKind::Chest);
    let mut sword = BeItemStack::tool("zc:diamond_sword", 1561, 42);
    sword.custom_name = Some("Excalibur".to_string());
    sword.enchantments.push(("sharpness".to_string(), 5));
    sword.enchantments.push(("unbreaking".to_string(), 3));
    let mut nested_shulker = BeItemStack::new("zc:blue_shulker_box", 1);
    nested_shulker.shulker_contents = Some(vec![
        Some(BeItemStack::new("zc:diamond", 12)),
        None,
        Some(BeItemStack::new("zc:emerald", 4)),
    ]);
    chest.container_insert(sword);
    chest.container_insert(nested_shulker);
    if let BlockEntity::Container {
        custom_name,
        lock_key,
        double_partner,
        cooldown_ticks,
        disabled_slots,
        open_count,
        ..
    } = &mut chest
    {
        *custom_name = Some("Vault".to_string());
        *lock_key = Some("master_key".to_string());
        *double_partner = Some(BlockPos::new(2, 10, 1));
        *cooldown_ticks = 6;
        *disabled_slots = 0b10101;
        *open_count = 2;
    }
    world.set_block_entity(chest_pos, chest);

    // 2. Furnace
    let furn_pos = BlockPos::new(3, 10, 1);
    world
        .set_block(furn_pos, builtin::BLAST_FURNACE, &registry)
        .unwrap();
    world.set_block_entity(
        furn_pos,
        BlockEntity::Furnace {
            kind: FurnaceBeKind::BlastFurnace,
            input: Some(BeItemStack::new("zc:raw_iron", 8)),
            fuel: Some(BeItemStack::new("zc:coal", 4)),
            output: Some(BeItemStack::new("zc:iron_ingot", 3)),
            burn_time: 1200,
            burn_duration: 1600,
            cook_time: 45,
            cook_total: 100,
            stored_xp: 2.1,
        },
    );

    // 3. Brewing stand
    let brew_pos = BlockPos::new(4, 10, 1);
    world
        .set_block(brew_pos, builtin::BREWING_STAND, &registry)
        .unwrap();
    world.set_block_entity(
        brew_pos,
        BlockEntity::BrewingStand {
            bottles: [
                Some(BeItemStack::new("zc:water_bottle", 1)),
                None,
                Some(BeItemStack::new("zc:awkward_potion", 1)),
            ],
            ingredient: Some(BeItemStack::new("zc:nether_wart", 2)),
            blaze_powder: Some(BeItemStack::new("zc:blaze_powder", 5)),
            fuel: 17,
            brew_time: 250,
        },
    );

    // 4. Sign
    let sign_pos = BlockPos::new(5, 10, 1);
    world
        .set_block(sign_pos, builtin::OAK_SIGN, &registry)
        .unwrap();
    world.set_block_entity(
        sign_pos,
        BlockEntity::Sign {
            front_lines: [
                "Welcome".to_string(),
                String::new(),
                "To ZaCraft".to_string(),
                "Wave 3".to_string(),
            ],
            back_lines: [
                "Back 1".to_string(),
                String::new(),
                String::new(),
                "End".to_string(),
            ],
            glowing: true,
            waxed: true,
            color: 4,
        },
    );

    // 5. Banner
    let ban_pos = BlockPos::new(6, 10, 1);
    world
        .set_block(ban_pos, builtin::WHITE_BANNER, &registry)
        .unwrap();
    world.set_block_entity(
        ban_pos,
        BlockEntity::Banner {
            base_color: 11,
            patterns: vec![("stripe_top".to_string(), 14), ("cross".to_string(), 4)],
        },
    );

    // 6. Lectern
    let lec_pos = BlockPos::new(7, 10, 1);
    world
        .set_block(lec_pos, builtin::LECTERN, &registry)
        .unwrap();
    world.set_block_entity(
        lec_pos,
        BlockEntity::Lectern {
            book_title: Some("Redstone Guide".to_string()),
            pages: vec!["Page 1".to_string(), "Page 2".to_string()],
            current_page: 1,
        },
    );

    // 7. Jukebox
    let juke_pos = BlockPos::new(8, 10, 1);
    world
        .set_block(juke_pos, builtin::JUKEBOX, &registry)
        .unwrap();
    world.set_block_entity(
        juke_pos,
        BlockEntity::Jukebox {
            record_key: Some("zc:music_disc_cat".to_string()),
            ticks_playing: 512,
        },
    );

    // 8. Bell
    let bell_pos = BlockPos::new(9, 10, 1);
    world.set_block(bell_pos, builtin::BELL, &registry).unwrap();
    world.set_block_entity(
        bell_pos,
        BlockEntity::Bell {
            ringing_ticks: 35,
            ring_direction: 3,
        },
    );

    // 9. Beehive
    let hive_pos = BlockPos::new(10, 10, 1);
    world
        .set_block(hive_pos, builtin::BEEHIVE, &registry)
        .unwrap();
    world.set_block_entity(
        hive_pos,
        BlockEntity::Beehive {
            bee_count: 3,
            honey_level: 4,
            flower_ticks: 420,
        },
    );

    // 10. Beacon
    let beac_pos = BlockPos::new(11, 10, 1);
    world
        .set_block(beac_pos, builtin::BEACON, &registry)
        .unwrap();
    world.set_block_entity(
        beac_pos,
        BlockEntity::Beacon {
            level: 4,
            primary_effect: Some("haste".to_string()),
            secondary_effect: Some("regeneration".to_string()),
        },
    );

    // 11. Conduit
    let cond_pos = BlockPos::new(12, 10, 1);
    world
        .set_block(cond_pos, builtin::CONDUIT, &registry)
        .unwrap();
    world.set_block_entity(
        cond_pos,
        BlockEntity::Conduit {
            active: true,
            frame_blocks: 42,
            range: 96,
        },
    );

    // 12. Bed
    let bed_pos = BlockPos::new(13, 10, 1);
    world
        .set_block(bed_pos, builtin::RED_BED, &registry)
        .unwrap();
    world.set_block_entity(
        bed_pos,
        BlockEntity::Bed {
            color: 14,
            occupied: true,
        },
    );

    let orig_hash = world.world_hash();
    let meta = sample_meta(999, 1234);
    let bytes = save_world(&world, &registry, &meta, &[], &[]).unwrap();

    let hdr = inspect_header(&bytes).unwrap();
    assert_eq!(hdr.format_version, FORMAT_VERSION);
    assert_eq!(hdr.format_version, 2);

    let loaded = load_world(&bytes, &registry).unwrap();
    assert_eq!(loaded.world.block_entity_count(), 12);
    assert_eq!(loaded.world.world_hash(), orig_hash);
    assert_eq!(
        loaded.world.block_entity(chest_pos),
        world.block_entity(chest_pos)
    );
    assert_eq!(
        loaded.world.block_entity(furn_pos),
        world.block_entity(furn_pos)
    );
    assert_eq!(
        loaded.world.block_entity(sign_pos),
        world.block_entity(sign_pos)
    );
    assert_eq!(
        loaded.world.block_entity(cond_pos),
        world.block_entity(cond_pos)
    );
}

#[test]
fn save_v1_migrates_cleanly_to_v2_with_empty_block_entities() {
    let (registry, mut world) = setup_world();
    world
        .set_block(BlockPos::new(2, 5, 2), builtin::STONE, &registry)
        .unwrap();
    let orig_hash = world.world_hash();

    let meta = sample_meta(42, 777);
    let mut bytes = save_world(&world, &registry, &meta, &[], &[]).unwrap();

    // Downgrade format_version field (bytes 8..12, little-endian u32 after 8-byte magic) from 2 to 1
    // to simulate a legacy Wave 2 v1 save file (no section tag 5 when store is empty).
    bytes[8..12].copy_from_slice(&1u32.to_le_bytes());

    let hdr = inspect_header(&bytes).unwrap();
    assert_eq!(hdr.format_version, 1);

    let loaded = load_world(&bytes, &registry).unwrap();
    assert_eq!(loaded.world.block_entity_count(), 0);
    assert_eq!(
        loaded.world.get_block(BlockPos::new(2, 5, 2)),
        builtin::STONE
    );
    assert_eq!(loaded.world.world_hash(), orig_hash);
}
