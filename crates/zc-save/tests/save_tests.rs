//! Comprehensive integration test suite for `zc-save` (`ZCSAVE01` v1).

use zc_registry::{builtin, BlockDef, BlockShape, BlockStateId, Registry, RenderLayer, ToolTag};
use zc_save::{
    crc32_ieee, inspect_header, load_world, save_world, CommandBlockSave, EntitySave, PlayerSave,
    SaveError, SaveMetadata, FORMAT_VERSION, HOTBAR_SLOTS, MAGIC, MAX_CHUNKS, MAX_COMMAND_BLOCKS,
    MAX_COMMAND_LEN, MAX_ENTITIES, MAX_KEY_LEN, MAX_NON_EMPTY_SECTIONS, MAX_SECTIONS,
    MAX_SECTION_BYTES, SECTION_TAG_CHUNKS, SECTION_TAG_COMMAND_BLOCKS, SECTION_TAG_ENTITIES,
    SECTION_TAG_METADATA,
};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World, MAX_Y, MIN_Y};

fn sample_meta() -> SaveMetadata {
    SaveMetadata {
        seed: 0xDEAD_BEEF_CAFE_BABE,
        day_ticks: 6_000,
        game_tick: 123_456,
        player: PlayerSave {
            feet: [-12.5, 64.0, 27.25],
            velocity: [0.125, -0.5, 0.25],
            yaw: 1.25,
            pitch: -0.35,
            fly: true,
            selected_slot: 3,
            hotbar: [
                builtin::STONE,
                builtin::DIRT,
                builtin::GRASS_BLOCK,
                builtin::TORCH,
                builtin::GLOWSTONE,
                builtin::OAK_SLAB_BOTTOM,
                builtin::WATER,
                builtin::REDSTONE_WIRE_15,
                BlockStateId::AIR,
            ],
            health: 18.5,
        },
    }
}

fn sample_commands() -> Vec<CommandBlockSave> {
    vec![
        CommandBlockSave {
            pos: [-16, 4, -16],
            command: "/tp @p 0 64 0".to_owned(),
        },
        CommandBlockSave {
            pos: [0, 0, 0],
            command: String::new(), // empty command is allowed
        },
        CommandBlockSave {
            pos: [15, 191, 31],
            command: "/setblock 1 2 3 zc:stone".to_owned(),
        },
    ]
}

fn sample_entities() -> Vec<EntitySave> {
    vec![
        EntitySave {
            kind_key: "zc:pig".to_owned(),
            feet: [-5.5, 12.0, 3.5],
            yaw: 0.75,
            health: 10.0,
        },
        EntitySave {
            kind_key: "zc:zombie".to_owned(),
            feet: [18.25, 11.5, -22.75],
            yaw: -2.1,
            health: 17.0,
        },
        EntitySave {
            kind_key: "zc:villager".to_owned(),
            feet: [0.5, 64.0, 0.5],
            yaw: 2.5,
            health: 20.0,
        },
    ]
}

/// Builds a deterministic terrain-like world of `width x depth` chunks centered around `(0, 0)`.
fn build_terrain_fixture(half_extent: i32, registry: &Registry) -> World {
    let mut world = World::new();
    for cz in -half_extent..=half_extent {
        for cx in -half_extent..=half_extent {
            let mut col = ChunkColumn::new();
            for lz in 0..16usize {
                for lx in 0..16usize {
                    let wx = cx * 16 + i32::try_from(lx).unwrap();
                    let wz = cz * 16 + i32::try_from(lz).unwrap();
                    // Deterministic smooth hill height in [56, 74]
                    let wave = ((wx.wrapping_mul(3) + wz.wrapping_mul(5)) & 15) - 7;
                    let surface_y = 64 + (wave / 2);

                    // Bedrock at MIN_Y (-64)
                    col.set_block(lx, MIN_Y, lz, builtin::BEDROCK, registry)
                        .unwrap();
                    // Stone from -63 up to surface_y - 4
                    for y in (MIN_Y + 1)..=(surface_y - 4) {
                        let ore_hash =
                            (wx.wrapping_mul(73) ^ y.wrapping_mul(37) ^ wz.wrapping_mul(19)) & 63;
                        let block = if y < -32 && ore_hash == 0 {
                            builtin::DIAMOND_ORE
                        } else if y < 0 && ore_hash == 1 {
                            builtin::GOLD_ORE
                        } else if ore_hash == 2 || ore_hash == 3 {
                            builtin::IRON_ORE
                        } else if ore_hash == 4 || ore_hash == 5 {
                            builtin::COAL_ORE
                        } else {
                            builtin::STONE
                        };
                        col.set_block(lx, y, lz, block, registry).unwrap();
                    }
                    // Dirt layers
                    for y in (surface_y - 3)..surface_y {
                        col.set_block(lx, y, lz, builtin::DIRT, registry).unwrap();
                    }
                    // Surface block (water basin if low, else grass)
                    if surface_y < 62 {
                        col.set_block(lx, surface_y, lz, builtin::SAND, registry)
                            .unwrap();
                        for y in (surface_y + 1)..=62 {
                            col.set_block(lx, y, lz, builtin::WATER, registry).unwrap();
                        }
                    } else {
                        col.set_block(lx, surface_y, lz, builtin::GRASS_BLOCK, registry)
                            .unwrap();
                    }
                }
            }
            world.insert_chunk(ChunkPos::new(cx, cz), col);
        }
    }
    world
}

/// Locates section frame `(frame_start, payload_start, payload_len, crc_pos)` for a given tag.
fn find_section_offsets(bytes: &[u8], target_tag: u32) -> (usize, usize, usize, usize) {
    let mut pos = 12;
    while pos < bytes.len() {
        let frame_start = pos;
        let tag = u32::from_le_bytes(bytes[pos..pos + 4].try_into().unwrap());
        let len = usize::try_from(u64::from_le_bytes(
            bytes[pos + 4..pos + 12].try_into().unwrap(),
        ))
        .unwrap();
        let payload_start = pos + 12;
        let crc_pos = payload_start + len;
        if tag == target_tag {
            return (frame_start, payload_start, len, crc_pos);
        }
        pos = crc_pos + 4;
    }
    panic!("section tag {target_tag} not found");
}

/// Computes the normative ZCSAVE01 v1 section CRC32 over `tag (4 B LE) || length (8 B LE) || payload`.
fn section_crc32(tag: u32, payload: &[u8]) -> u32 {
    let mut buf = Vec::with_capacity(12 + payload.len());
    buf.extend_from_slice(&tag.to_le_bytes());
    buf.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    buf.extend_from_slice(payload);
    crc32_ieee(&buf)
}

/// Rewrites a section's payload and recomputes its length + CRC32.
fn replace_section_payload(bytes: &[u8], target_tag: u32, new_payload: &[u8]) -> Vec<u8> {
    let (frame_start, _payload_start, _old_len, old_crc_pos) =
        find_section_offsets(bytes, target_tag);
    let mut out = Vec::with_capacity(bytes.len() + new_payload.len());
    out.extend_from_slice(&bytes[..frame_start]);
    out.extend_from_slice(&target_tag.to_le_bytes());
    out.extend_from_slice(&(new_payload.len() as u64).to_le_bytes());
    out.extend_from_slice(new_payload);
    out.extend_from_slice(&section_crc32(target_tag, new_payload).to_le_bytes());
    out.extend_from_slice(&bytes[old_crc_pos + 4..]);
    out
}

/// Appends a raw tagged section with valid CRC32.
fn append_section(bytes: &mut Vec<u8>, tag: u32, payload: &[u8]) {
    bytes.extend_from_slice(&tag.to_le_bytes());
    bytes.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    bytes.extend_from_slice(payload);
    bytes.extend_from_slice(&section_crc32(tag, payload).to_le_bytes());
}

#[test]
fn roundtrip_all_124_builtins_negative_coords_empty_sections_and_world_hash() {
    let registry = Registry::builtin();
    assert_eq!(registry.len(), builtin::BUILTIN_COUNT);

    let mut world = build_terrain_fixture(1, &registry); // 3x3 chunks including negative coords (-1..=1)

    // Add a dedicated chunk at (-7, -13) containing ALL 124 builtin states and guaranteed empty sections.
    let neg_chunk = ChunkPos::new(-7, -13);
    world.insert_chunk(neg_chunk, ChunkColumn::new());
    for raw_id in 0..builtin::BUILTIN_COUNT {
        let id = BlockStateId::new(u16::try_from(raw_id).unwrap());
        let lx = i32::try_from(raw_id % 16).unwrap();
        let lz = i32::try_from((raw_id / 16) % 16).unwrap();
        let wy = MIN_Y + 1 + i32::try_from(raw_id / 256).unwrap();
        let pos = BlockPos::new(
            neg_chunk.min_block_x() + lx,
            wy,
            neg_chunk.min_block_z() + lz,
        );
        world.set_block(pos, id, &registry).unwrap();
    }
    // Also place a block at MAX_Y (191) to verify top section boundary while middle sections stay empty.
    world
        .set_block(
            BlockPos::new(
                neg_chunk.min_block_x() + 15,
                MAX_Y,
                neg_chunk.min_block_z() + 15,
            ),
            builtin::LANTERN,
            &registry,
        )
        .unwrap();

    // Add an all-empty chunk at (10, -10).
    world.insert_chunk(ChunkPos::new(10, -10), ChunkColumn::new());

    let meta = sample_meta();
    let commands = sample_commands();
    let entities = sample_entities();

    let saved = save_world(&world, &registry, &meta, &commands, &entities).unwrap();
    let loaded = load_world(&saved, &registry).unwrap();

    assert_eq!(
        loaded.world.loaded_chunk_count(),
        world.loaded_chunk_count()
    );
    assert_eq!(
        loaded.world.sorted_chunk_positions(),
        world.sorted_chunk_positions()
    );
    assert_eq!(loaded.world.world_hash(), world.world_hash());
    assert_eq!(loaded.meta, meta);
    assert_eq!(loaded.commands, commands);
    assert_eq!(loaded.entities, entities);

    // Explicitly verify all 124 states survived at their exact positions.
    for raw_id in 0..builtin::BUILTIN_COUNT {
        let expected = BlockStateId::new(u16::try_from(raw_id).unwrap());
        let lx = i32::try_from(raw_id % 16).unwrap();
        let lz = i32::try_from((raw_id / 16) % 16).unwrap();
        let wy = MIN_Y + 1 + i32::try_from(raw_id / 256).unwrap();
        let pos = BlockPos::new(
            neg_chunk.min_block_x() + lx,
            wy,
            neg_chunk.min_block_z() + lz,
        );
        assert_eq!(loaded.world.get_block(pos), expected);
    }
}

#[test]
fn registry_key_identity_survives_reordered_session_ids() {
    let reg_a = Registry::builtin();

    // Build a second registry with a subset of keys in reversed registration order.
    let mut b = Registry::builder();
    let id_torch_b = b
        .register(BlockDef {
            key: "zc:torch",
            opacity: 0,
            emission: 14,
            face_occlusion: 0,
            render_layer: RenderLayer::Cutout,
            shape: BlockShape::NonFull,
            has_collision: false,
            hardness: 0.0,
            tool: ToolTag::None,
            props: zc_registry::BlockProps::DEFAULT,
        })
        .unwrap();
    let id_stone_b = b
        .register(BlockDef {
            key: "zc:stone",
            opacity: 15,
            emission: 0,
            face_occlusion: 0x3F,
            render_layer: RenderLayer::Opaque,
            shape: BlockShape::FullCube,
            has_collision: true,
            hardness: 1.5,
            tool: ToolTag::Pickaxe,
            props: zc_registry::BlockProps::DEFAULT,
        })
        .unwrap();
    let reg_b = b.build();

    assert_ne!(id_torch_b, builtin::TORCH);
    assert_ne!(id_stone_b, builtin::STONE);

    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    world
        .set_block(BlockPos::new(1, 0, 1), builtin::STONE, &reg_a)
        .unwrap();
    world
        .set_block(BlockPos::new(2, 0, 2), builtin::TORCH, &reg_a)
        .unwrap();

    let mut meta = sample_meta();
    meta.player.hotbar = [
        builtin::TORCH,
        builtin::STONE,
        BlockStateId::AIR,
        BlockStateId::AIR,
        BlockStateId::AIR,
        BlockStateId::AIR,
        BlockStateId::AIR,
        BlockStateId::AIR,
        BlockStateId::AIR,
    ];

    let bytes = save_world(&world, &reg_a, &meta, &[], &[]).unwrap();
    let loaded = load_world(&bytes, &reg_b).unwrap();

    assert_eq!(loaded.world.get_block(BlockPos::new(1, 0, 1)), id_stone_b);
    assert_eq!(loaded.world.get_block(BlockPos::new(2, 0, 2)), id_torch_b);
    assert_eq!(loaded.meta.player.hotbar[0], id_torch_b);
    assert_eq!(loaded.meta.player.hotbar[1], id_stone_b);
}

#[test]
fn light_arrays_are_not_saved_and_reset_to_zero_on_load() {
    let registry = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    world
        .set_block(BlockPos::new(4, 0, 4), builtin::GLOWSTONE, &registry)
        .unwrap();
    world.set_sky_light(BlockPos::new(4, 1, 4), 15).unwrap();
    world.set_block_light(BlockPos::new(4, 0, 4), 15).unwrap();

    let bytes = save_world(&world, &registry, &sample_meta(), &[], &[]).unwrap();
    let loaded = load_world(&bytes, &registry).unwrap();

    let sec = loaded
        .world
        .get_chunk(ChunkPos::new(0, 0))
        .unwrap()
        .section(4)
        .unwrap();
    assert_eq!(sec.get_block(4, 0, 4), builtin::GLOWSTONE);
    assert_eq!(sec.get_sky_light(4, 1, 4), 0);
    assert_eq!(sec.get_block_light(4, 0, 4), 0);
    assert!(!sec.has_sky_light_storage());
    assert!(!sec.has_block_light_storage());
}

#[test]
fn byte_determinism_double_save_and_insertion_order_independence() {
    let registry = Registry::builtin();
    let meta = sample_meta();
    let commands_a = sample_commands();
    let mut commands_b = commands_a.clone();
    commands_b.reverse();
    let entities = sample_entities();

    let mut world_a = World::new();
    for &(cx, cz) in &[(-2, 3), (0, 0), (5, -4)] {
        let mut col = ChunkColumn::new();
        col.set_block(1, 10, 2, builtin::STONE, &registry).unwrap();
        col.set_block(3, 10, 4, builtin::TORCH, &registry).unwrap();
        world_a.insert_chunk(ChunkPos::new(cx, cz), col);
    }

    let mut world_b = World::new();
    for &(cx, cz) in &[(5, -4), (-2, 3), (0, 0)] {
        let mut col = ChunkColumn::new();
        col.set_block(1, 10, 2, builtin::STONE, &registry).unwrap();
        col.set_block(3, 10, 4, builtin::TORCH, &registry).unwrap();
        world_b.insert_chunk(ChunkPos::new(cx, cz), col);
    }

    let bytes_1 = save_world(&world_a, &registry, &meta, &commands_a, &entities).unwrap();
    let bytes_2 = save_world(&world_a, &registry, &meta, &commands_a, &entities).unwrap();
    let bytes_3 = save_world(&world_b, &registry, &meta, &commands_b, &entities).unwrap();

    assert_eq!(bytes_1, bytes_2);
    assert_eq!(bytes_1, bytes_3);
}

#[test]
fn inspect_header_counts_without_building_world() {
    let registry = Registry::builtin();
    let world = build_terrain_fixture(1, &registry); // 9 chunks
    let meta = sample_meta();
    let commands = sample_commands();
    let entities = sample_entities();

    let bytes = save_world(&world, &registry, &meta, &commands, &entities).unwrap();
    let info = inspect_header(&bytes).unwrap();

    assert_eq!(info.format_version, FORMAT_VERSION);
    assert_eq!(info.seed, meta.seed);
    assert_eq!(info.day_ticks, meta.day_ticks);
    assert_eq!(info.game_tick, meta.game_tick);
    assert_eq!(info.chunk_count, 9);
    assert_eq!(info.command_count, 3);
    assert_eq!(info.entity_count, 3);
    assert_eq!(info.unknown_section_count, 0);
}

#[test]
#[allow(clippy::too_many_lines)]
fn corruption_matrix_magic_version_truncation_crc_and_trailing() {
    let registry = Registry::builtin();
    let world = build_terrain_fixture(0, &registry);
    let valid = save_world(
        &world,
        &registry,
        &sample_meta(),
        &sample_commands(),
        &sample_entities(),
    )
    .unwrap();

    // 1. Bad magic
    let mut bad_magic = valid.clone();
    bad_magic[0] = b'X';
    assert!(matches!(
        load_world(&bad_magic, &registry),
        Err(SaveError::InvalidMagic { .. })
    ));
    assert!(matches!(
        inspect_header(&bad_magic),
        Err(SaveError::InvalidMagic { .. })
    ));

    // 2. Bad version (0, 2, u32::MAX)
    for bad_ver in [0u32, 3, u32::MAX] {
        let mut bad = valid.clone();
        bad[8..12].copy_from_slice(&bad_ver.to_le_bytes());
        assert_eq!(
            load_world(&bad, &registry).unwrap_err(),
            SaveError::UnsupportedVersion {
                found: bad_ver,
                expected: FORMAT_VERSION
            }
        );
    }

    // 3. Truncated at every header byte and every section boundary (start, mid-header, mid-payload, mid-CRC)
    for cut in 0..=12 {
        assert!(load_world(&valid[..cut], &registry).is_err());
        assert!(inspect_header(&valid[..cut]).is_err());
    }
    for tag in [
        SECTION_TAG_METADATA,
        SECTION_TAG_CHUNKS,
        SECTION_TAG_COMMAND_BLOCKS,
        SECTION_TAG_ENTITIES,
    ] {
        let (frame_start, payload_start, payload_len, crc_pos) = find_section_offsets(&valid, tag);
        let cuts = [
            frame_start,
            frame_start + 3,
            frame_start + 8,
            payload_start,
            payload_start + (payload_len / 2),
            crc_pos,
            crc_pos + 2,
        ];
        for cut in cuts {
            if cut < valid.len() {
                assert!(
                    load_world(&valid[..cut], &registry).is_err(),
                    "expected error at truncation cut {cut} for tag {tag}"
                );
                assert!(
                    inspect_header(&valid[..cut]).is_err(),
                    "expected inspect_header error at cut {cut} for tag {tag}"
                );
            }
        }
    }

    // 4. CRC flip in every section (both payload flip and CRC field flip)
    for tag in [
        SECTION_TAG_METADATA,
        SECTION_TAG_CHUNKS,
        SECTION_TAG_COMMAND_BLOCKS,
        SECTION_TAG_ENTITIES,
    ] {
        let (_frame_start, payload_start, _len, crc_pos) = find_section_offsets(&valid, tag);
        let mut flipped_payload = valid.clone();
        flipped_payload[payload_start] ^= 0x01;
        assert!(matches!(
            load_world(&flipped_payload, &registry),
            Err(SaveError::CrcMismatch { tag: t, .. }) if t == tag
        ));

        let mut flipped_crc = valid.clone();
        flipped_crc[crc_pos] ^= 0x80;
        assert!(matches!(
            load_world(&flipped_crc, &registry),
            Err(SaveError::CrcMismatch { tag: t, .. }) if t == tag
        ));
    }

    // 5. Trailing garbage after all sections
    for extra in [&[0xFFu8][..], b"garbage", &[0u8; 20]] {
        let mut with_trailing = valid.clone();
        with_trailing.extend_from_slice(extra);
        assert!(load_world(&with_trailing, &registry).is_err());
        assert!(inspect_header(&with_trailing).is_err());
    }

    // 6. Trailing unconsumed bytes INSIDE a valid-CRC section payload
    let (_fs, ps, plen, _cp) = find_section_offsets(&valid, SECTION_TAG_METADATA);
    let mut extended_meta = valid[ps..ps + plen].to_vec();
    extended_meta.push(0x42);
    let bad_inner = replace_section_payload(&valid, SECTION_TAG_METADATA, &extended_meta);
    assert_eq!(
        load_world(&bad_inner, &registry).unwrap_err(),
        SaveError::TrailingSectionData {
            tag: SECTION_TAG_METADATA,
            extra_bytes: 1
        }
    );
}

#[test]
fn corruption_matrix_length_lies_and_caps_no_oom() {
    let registry = Registry::builtin();
    let world = build_terrain_fixture(0, &registry);
    let valid = save_world(&world, &registry, &sample_meta(), &[], &[]).unwrap();

    // Huge section length (u64::MAX and MAX_SECTION_BYTES + 1)
    let (fs, _ps, _len, _cp) = find_section_offsets(&valid, SECTION_TAG_CHUNKS);
    for bad_len in [u64::MAX, MAX_SECTION_BYTES + 1] {
        let mut bad = valid.clone();
        bad[fs + 4..fs + 12].copy_from_slice(&bad_len.to_le_bytes());
        assert!(matches!(
            load_world(&bad, &registry),
            Err(SaveError::SectionTooLarge { .. })
        ));
    }

    // Length exceeds remaining bytes (overflowing payload + 4 or just > remaining)
    let mut oob_len = valid.clone();
    let lie_len = (valid.len() as u64) + 100;
    oob_len[fs + 4..fs + 12].copy_from_slice(&lie_len.to_le_bytes());
    assert!(matches!(
        load_world(&oob_len, &registry),
        Err(SaveError::SectionLengthOutOfBounds { .. })
    ));

    // Untrusted chunk_count = MAX_CHUNKS in a 4-byte payload -> UnexpectedEof (no allocation!)
    let mut tiny_chunks = Vec::new();
    tiny_chunks.extend_from_slice(&u32::try_from(MAX_CHUNKS).unwrap().to_le_bytes());
    let bad_chunks = replace_section_payload(&valid, SECTION_TAG_CHUNKS, &tiny_chunks);
    assert!(matches!(
        load_world(&bad_chunks, &registry),
        Err(SaveError::UnexpectedEof { .. })
    ));

    // Exceeding MAX_CHUNKS cap
    let mut over_chunks = Vec::new();
    over_chunks.extend_from_slice(&(u32::try_from(MAX_CHUNKS).unwrap() + 1).to_le_bytes());
    let bad_over_chunks = replace_section_payload(&valid, SECTION_TAG_CHUNKS, &over_chunks);
    assert!(matches!(
        load_world(&bad_over_chunks, &registry),
        Err(SaveError::TooManyChunks { .. })
    ));

    // Exceeding MAX_COMMAND_BLOCKS cap
    let mut over_cmds = Vec::new();
    over_cmds.extend_from_slice(&(u32::try_from(MAX_COMMAND_BLOCKS).unwrap() + 1).to_le_bytes());
    let bad_over_cmds = replace_section_payload(&valid, SECTION_TAG_COMMAND_BLOCKS, &over_cmds);
    assert!(matches!(
        load_world(&bad_over_cmds, &registry),
        Err(SaveError::TooManyCommandBlocks { .. })
    ));

    // Exceeding MAX_ENTITIES cap
    let mut over_ents = Vec::new();
    over_ents.extend_from_slice(&(u32::try_from(MAX_ENTITIES).unwrap() + 1).to_le_bytes());
    let bad_over_ents = replace_section_payload(&valid, SECTION_TAG_ENTITIES, &over_ents);
    assert!(matches!(
        load_world(&bad_over_ents, &registry),
        Err(SaveError::TooManyEntities { .. })
    ));

    // Command string length > MAX_COMMAND_LEN (4096)
    let too_long_cmd = vec![CommandBlockSave {
        pos: [0, 0, 0],
        command: "a".repeat(MAX_COMMAND_LEN + 1),
    }];
    assert!(matches!(
        save_world(&world, &registry, &sample_meta(), &too_long_cmd, &[]),
        Err(SaveError::StringTooLong {
            max: MAX_COMMAND_LEN,
            ..
        })
    ));
}

#[test]
#[allow(clippy::too_many_lines)]
fn corruption_matrix_unknown_key_duplicate_cmd_non_finite_rle_palette() {
    let registry = Registry::builtin();
    let world = build_terrain_fixture(0, &registry);
    let valid = save_world(
        &world,
        &registry,
        &sample_meta(),
        &sample_commands(),
        &sample_entities(),
    )
    .unwrap();

    // 1. Unknown block key in section palette fails loudly with exact first unknown key
    let mut bad_chunk_payload = Vec::new();
    bad_chunk_payload.extend_from_slice(&1u32.to_le_bytes()); // 1 chunk
    bad_chunk_payload.extend_from_slice(&0i32.to_le_bytes());
    bad_chunk_payload.extend_from_slice(&0i32.to_le_bytes());
    bad_chunk_payload.push(0); // section 0 non-empty
    bad_chunk_payload.extend_from_slice(&2u32.to_le_bytes()); // palette_len = 2
    let k0 = b"zc:stone";
    bad_chunk_payload.extend_from_slice(&u32::try_from(k0.len()).unwrap().to_le_bytes());
    bad_chunk_payload.extend_from_slice(k0);
    let k1 = b"mod:mystery_block";
    bad_chunk_payload.extend_from_slice(&u32::try_from(k1.len()).unwrap().to_le_bytes());
    bad_chunk_payload.extend_from_slice(k1);
    let bad_unknown = replace_section_payload(&valid, SECTION_TAG_CHUNKS, &bad_chunk_payload);
    assert_eq!(
        load_world(&bad_unknown, &registry).unwrap_err(),
        SaveError::UnknownBlockKey {
            key: "mod:mystery_block".to_owned()
        }
    );

    // 2. Duplicate command pos on save AND on load
    let dup_cmds = vec![
        CommandBlockSave {
            pos: [1, 2, 3],
            command: "/a".to_owned(),
        },
        CommandBlockSave {
            pos: [4, 5, 6],
            command: "/b".to_owned(),
        },
        CommandBlockSave {
            pos: [1, 2, 3],
            command: "/c".to_owned(),
        },
    ];
    assert_eq!(
        save_world(&world, &registry, &sample_meta(), &dup_cmds, &[]).unwrap_err(),
        SaveError::DuplicateCommandPos { pos: [1, 2, 3] }
    );

    let mut dup_cmd_payload = Vec::new();
    dup_cmd_payload.extend_from_slice(&2u32.to_le_bytes());
    for _ in 0..2 {
        dup_cmd_payload.extend_from_slice(&7i32.to_le_bytes());
        dup_cmd_payload.extend_from_slice(&8i32.to_le_bytes());
        dup_cmd_payload.extend_from_slice(&9i32.to_le_bytes());
        dup_cmd_payload.extend_from_slice(&2u32.to_le_bytes());
        dup_cmd_payload.extend_from_slice(b"/x");
    }
    let bad_dup_cmd = replace_section_payload(&valid, SECTION_TAG_COMMAND_BLOCKS, &dup_cmd_payload);
    assert_eq!(
        load_world(&bad_dup_cmd, &registry).unwrap_err(),
        SaveError::DuplicateCommandPos { pos: [7, 8, 9] }
    );

    // 3. Non-finite floats rejected on save and load
    for bad_val in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut m = sample_meta();
        m.player.feet[1] = bad_val;
        assert!(matches!(
            save_world(&world, &registry, &m, &[], &[]),
            Err(SaveError::NonFiniteFloat {
                field: "player.feet"
            })
        ));
    }
    // Inject NaN directly into metadata payload on load
    let (_fs, ps, plen, _cp) = find_section_offsets(&valid, SECTION_TAG_METADATA);
    let mut nan_meta = valid[ps..ps + plen].to_vec();
    nan_meta[24..32].copy_from_slice(&f64::NAN.to_bits().to_le_bytes()); // player.feet[0]
    let bad_nan_meta = replace_section_payload(&valid, SECTION_TAG_METADATA, &nan_meta);
    assert_eq!(
        load_world(&bad_nan_meta, &registry).unwrap_err(),
        SaveError::NonFiniteFloat {
            field: "player.feet"
        }
    );

    // 4. RLE overrun (> 4096), RLE underrun (< 4096), zero run length, and palette index OOB
    let make_single_section_chunks = |runs: &[(u32, u32)]| -> Vec<u8> {
        let mut p = Vec::new();
        p.extend_from_slice(&1u32.to_le_bytes()); // 1 chunk
        p.extend_from_slice(&0i32.to_le_bytes());
        p.extend_from_slice(&0i32.to_le_bytes());
        p.push(0); // section 0 non-empty
        p.extend_from_slice(&1u32.to_le_bytes()); // palette_len = 1
        let k = b"zc:stone";
        p.extend_from_slice(&u32::try_from(k.len()).unwrap().to_le_bytes());
        p.extend_from_slice(k);
        // run_count varint
        encode_varint_test(u32::try_from(runs.len()).unwrap(), &mut p);
        for &(rlen, pidx) in runs {
            encode_varint_test(rlen, &mut p);
            encode_varint_test(pidx, &mut p);
        }
        p.extend_from_slice(&[1u8; 15]); // remaining 15 sections empty
        p
    };

    // Underrun: 4095 cells
    let underrun = replace_section_payload(
        &valid,
        SECTION_TAG_CHUNKS,
        &make_single_section_chunks(&[(4095, 0)]),
    );
    assert_eq!(
        load_world(&underrun, &registry).unwrap_err(),
        SaveError::RleLengthMismatch {
            expected: 4096,
            got: 4095
        }
    );

    // Overrun: 4097 cells
    let overrun = replace_section_payload(
        &valid,
        SECTION_TAG_CHUNKS,
        &make_single_section_chunks(&[(4096, 0), (1, 0)]),
    );
    assert_eq!(
        load_world(&overrun, &registry).unwrap_err(),
        SaveError::RleLengthMismatch {
            expected: 4096,
            got: 4097
        }
    );

    // Zero run length
    let zero_run = replace_section_payload(
        &valid,
        SECTION_TAG_CHUNKS,
        &make_single_section_chunks(&[(0, 0), (4096, 0)]),
    );
    assert_eq!(
        load_world(&zero_run, &registry).unwrap_err(),
        SaveError::ZeroRleRunLength
    );

    // Palette index OOB (index 1 for palette_len 1)
    let oob_pidx = replace_section_payload(
        &valid,
        SECTION_TAG_CHUNKS,
        &make_single_section_chunks(&[(4096, 1)]),
    );
    assert_eq!(
        load_world(&oob_pidx, &registry).unwrap_err(),
        SaveError::PaletteIndexOutOfBounds {
            index: 1,
            palette_len: 1
        }
    );
}

#[test]
fn unknown_section_tags_skipped_and_section_cap_enforced() {
    let registry = Registry::builtin();
    let world = build_terrain_fixture(0, &registry);
    let meta = sample_meta();
    let commands = sample_commands();
    let entities = sample_entities();

    let valid = save_world(&world, &registry, &meta, &commands, &entities).unwrap();

    // Insert an unknown section before ENTITIES and another at EOF.
    let (ent_start, _, _, _) = find_section_offsets(&valid, SECTION_TAG_ENTITIES);
    let mut with_unknown = Vec::new();
    with_unknown.extend_from_slice(&valid[..ent_start]);
    append_section(&mut with_unknown, 0x9999_0001, b"future-v2-biomes-payload");
    with_unknown.extend_from_slice(&valid[ent_start..]);
    append_section(&mut with_unknown, 0x9999_0002, b"");

    let info = inspect_header(&with_unknown).unwrap();
    assert_eq!(info.unknown_section_count, 2);
    assert_eq!(info.chunk_count, 1);

    let loaded = load_world(&with_unknown, &registry).unwrap();
    assert_eq!(loaded.world.world_hash(), world.world_hash());
    assert_eq!(loaded.meta, meta);
    assert_eq!(loaded.commands, commands);
    assert_eq!(loaded.entities, entities);

    // Corrupted CRC inside unknown section MUST still fail.
    let mut bad_unknown_crc = with_unknown.clone();
    let last_idx = bad_unknown_crc.len() - 1;
    bad_unknown_crc[last_idx] ^= 0x01;
    assert!(matches!(
        load_world(&bad_unknown_crc, &registry),
        Err(SaveError::CrcMismatch {
            tag: 0x9999_0002,
            ..
        })
    ));

    // Too many sections (> MAX_SECTIONS) must fail cleanly.
    let mut too_many = valid.clone();
    for i in 0..MAX_SECTIONS {
        append_section(&mut too_many, 1000 + u32::try_from(i).unwrap(), b"x");
    }
    assert_eq!(
        load_world(&too_many, &registry).unwrap_err(),
        SaveError::TooManySections { max: MAX_SECTIONS }
    );
}

#[test]
fn duplicate_and_missing_sections_rejected() {
    let registry = Registry::builtin();
    let world = build_terrain_fixture(0, &registry);
    let valid = save_world(&world, &registry, &sample_meta(), &[], &[]).unwrap();

    // Missing ENTITIES section
    let (ent_start, _, _, _) = find_section_offsets(&valid, SECTION_TAG_ENTITIES);
    assert_eq!(
        load_world(&valid[..ent_start], &registry).unwrap_err(),
        SaveError::MissingSection {
            tag: SECTION_TAG_ENTITIES
        }
    );

    // Duplicate ENTITIES section
    let mut dup = valid.clone();
    dup.extend_from_slice(&valid[ent_start..]);
    assert_eq!(
        load_world(&dup, &registry).unwrap_err(),
        SaveError::DuplicateSection {
            tag: SECTION_TAG_ENTITIES
        }
    );

    // Empty file with only magic+version -> MissingSection(METADATA)
    let mut header_only = Vec::new();
    header_only.extend_from_slice(&MAGIC);
    header_only.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    assert_eq!(
        load_world(&header_only, &registry).unwrap_err(),
        SaveError::MissingSection {
            tag: SECTION_TAG_METADATA
        }
    );
}

#[test]
#[allow(clippy::too_many_lines)]
fn deterministic_fuzz_10k_mutations_never_panic() {
    let registry = Registry::builtin();
    let mut world = World::new();
    for &(cx, cz) in &[(-1, -1), (-1, 0), (0, -1), (0, 0)] {
        let mut col = ChunkColumn::new();
        for lx in 0..16 {
            for lz in 0..16 {
                col.set_block(lx, MIN_Y, lz, builtin::BEDROCK, &registry)
                    .unwrap();
                col.set_block(lx, 0, lz, builtin::STONE, &registry).unwrap();
                col.set_block(lx, 1, lz, builtin::GRASS_BLOCK, &registry)
                    .unwrap();
            }
        }
        col.set_block(4, 2, 4, builtin::TORCH, &registry).unwrap();
        world.insert_chunk(ChunkPos::new(cx, cz), col);
    }
    let valid = save_world(
        &world,
        &registry,
        &sample_meta(),
        &sample_commands(),
        &sample_entities(),
    )
    .unwrap();

    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next_u64 = || -> u64 {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    };

    let mut err_count: usize = 0;
    let mut ok_count: usize = 0;

    for iter in 0..10_000usize {
        let mut mutated = valid.clone();
        let mode = next_u64() % 6;
        match mode {
            0 => {
                // Flip 1..=8 random bits
                let flips = 1 + usize::try_from(next_u64() % 8).unwrap();
                for _ in 0..flips {
                    let idx = usize::try_from(next_u64()).unwrap() % mutated.len();
                    let bit = 1u8 << (next_u64() % 8);
                    mutated[idx] ^= bit;
                }
            }
            1 => {
                // Random truncation
                let new_len = usize::try_from(next_u64()).unwrap() % mutated.len();
                mutated.truncate(new_len);
            }
            2 => {
                // Append 1..=32 random bytes
                let extra = 1 + usize::try_from(next_u64() % 32).unwrap();
                for _ in 0..extra {
                    mutated.push((next_u64() & 0xFF) as u8);
                }
            }
            3 => {
                // Mutate inside a section payload AND recompute its CRC so inner parsers are fuzzed!
                let tag = match next_u64() % 4 {
                    0 => SECTION_TAG_METADATA,
                    1 => SECTION_TAG_CHUNKS,
                    2 => SECTION_TAG_COMMAND_BLOCKS,
                    _ => SECTION_TAG_ENTITIES,
                };
                let (_fs, ps, plen, _cp) = find_section_offsets(&mutated, tag);
                if plen > 0 {
                    let mut payload = mutated[ps..ps + plen].to_vec();
                    let edits = 1 + usize::try_from(next_u64() % 4).unwrap();
                    for _ in 0..edits {
                        let idx = usize::try_from(next_u64()).unwrap() % payload.len();
                        payload[idx] = (next_u64() & 0xFF) as u8;
                    }
                    mutated = replace_section_payload(&mutated, tag, &payload);
                }
            }
            4 => {
                // Overwrite 4 or 8 consecutive bytes with extreme values (0xFF, 0x00, etc.)
                if mutated.len() >= 8 {
                    let idx = usize::try_from(next_u64()).unwrap() % (mutated.len() - 8);
                    let fill = if (next_u64() & 1) == 0 {
                        0xFFu8
                    } else {
                        0x00u8
                    };
                    for b in &mut mutated[idx..idx + 8] {
                        *b = fill;
                    }
                }
            }
            _ => {
                // Splice out a random slice
                if mutated.len() > 2 {
                    let a = usize::try_from(next_u64()).unwrap() % mutated.len();
                    let b = usize::try_from(next_u64()).unwrap() % mutated.len();
                    let (lo, hi) = if a < b { (a, b) } else { (b, a) };
                    mutated.drain(lo..hi);
                }
            }
        }

        let _ = inspect_header(&mutated);
        match load_world(&mutated, &registry) {
            Ok(loaded) => {
                // Any mutation that still loads MUST be internally valid and re-saveable without panic.
                assert!(loaded.meta.player.selected_slot < u8::try_from(HOTBAR_SLOTS).unwrap());
                assert!(loaded.meta.player.health.is_finite());
                let _ = save_world(
                    &loaded.world,
                    &registry,
                    &loaded.meta,
                    &loaded.commands,
                    &loaded.entities,
                );
                ok_count += 1;
            }
            Err(_) => {
                err_count += 1;
            }
        }
        assert_eq!(ok_count + err_count, iter + 1);
    }

    assert!(err_count > 9_000, "expected most mutations to be rejected");
}

#[test]
fn terrain_fixture_5x5_size_is_compact() {
    let registry = Registry::builtin();
    let world = build_terrain_fixture(2, &registry); // 5x5 = 25 chunks
    assert_eq!(world.loaded_chunk_count(), 25);

    let bytes = save_world(
        &world,
        &registry,
        &sample_meta(),
        &sample_commands(),
        &sample_entities(),
    )
    .unwrap();
    let bytes_per_chunk = bytes.len() / 25;
    // Uncompressed raw 16 sections x 4096 x 2 B = 131,072 B/chunk; RLE + palette should be far smaller.
    assert!(
        bytes_per_chunk < 16_384,
        "expected compact terrain RLE size (< 16 KiB/chunk vs 131,072 B raw), got {bytes_per_chunk} B/chunk"
    );

    let loaded = load_world(&bytes, &registry).unwrap();
    assert_eq!(loaded.world.world_hash(), world.world_hash());
}

fn encode_varint_test(mut v: u32, out: &mut Vec<u8>) {
    loop {
        let mut b = (v & 0x7F) as u8;
        v >>= 7;
        if v != 0 {
            b |= 0x80;
        }
        out.push(b);
        if v == 0 {
            break;
        }
    }
}

#[test]
fn corruption_matrix_bool_utf8_slot_empty_palette_dup_chunk_and_hotbar_key() {
    let registry = Registry::builtin();
    let world = build_terrain_fixture(0, &registry);
    let valid = save_world(&world, &registry, &sample_meta(), &[], &[]).unwrap();

    // Invalid selected_slot on save
    let mut bad_slot_meta = sample_meta();
    bad_slot_meta.player.selected_slot = 9;
    assert_eq!(
        save_world(&world, &registry, &bad_slot_meta, &[], &[]).unwrap_err(),
        SaveError::InvalidSelectedSlot { slot: 9 }
    );

    // Invalid bool byte in player.fly (offset 24+24+24+8+8 = 88)
    let (_fs, ps, plen, _cp) = find_section_offsets(&valid, SECTION_TAG_METADATA);
    let mut bad_bool_meta = valid[ps..ps + plen].to_vec();
    bad_bool_meta[88] = 2;
    let bad_bool = replace_section_payload(&valid, SECTION_TAG_METADATA, &bad_bool_meta);
    assert_eq!(
        load_world(&bad_bool, &registry).unwrap_err(),
        SaveError::InvalidBool {
            field: "player.fly",
            value: 2
        }
    );

    // Unknown block key in hotbar
    let mut bad_hotbar_meta = valid[ps..ps + 94].to_vec();
    let bad_key = b"zc:does_not_exist";
    bad_hotbar_meta.extend_from_slice(&u32::try_from(bad_key.len()).unwrap().to_le_bytes());
    bad_hotbar_meta.extend_from_slice(bad_key);
    let bad_hotbar = replace_section_payload(&valid, SECTION_TAG_METADATA, &bad_hotbar_meta);
    assert_eq!(
        load_world(&bad_hotbar, &registry).unwrap_err(),
        SaveError::UnknownBlockKey {
            key: "zc:does_not_exist".to_owned()
        }
    );

    // Invalid UTF-8 in command block string
    let mut bad_utf8_cmd = Vec::new();
    bad_utf8_cmd.extend_from_slice(&1u32.to_le_bytes());
    bad_utf8_cmd.extend_from_slice(&0i32.to_le_bytes());
    bad_utf8_cmd.extend_from_slice(&0i32.to_le_bytes());
    bad_utf8_cmd.extend_from_slice(&0i32.to_le_bytes());
    bad_utf8_cmd.extend_from_slice(&2u32.to_le_bytes());
    bad_utf8_cmd.extend_from_slice(&[0xFF, 0xFE]);
    let bad_utf8 = replace_section_payload(&valid, SECTION_TAG_COMMAND_BLOCKS, &bad_utf8_cmd);
    assert_eq!(
        load_world(&bad_utf8, &registry).unwrap_err(),
        SaveError::InvalidUtf8 {
            field: "command_block.command"
        }
    );

    // Empty palette in non-empty section
    let mut empty_pal = Vec::new();
    empty_pal.extend_from_slice(&1u32.to_le_bytes());
    empty_pal.extend_from_slice(&0i32.to_le_bytes());
    empty_pal.extend_from_slice(&0i32.to_le_bytes());
    empty_pal.push(0); // non-empty
    empty_pal.extend_from_slice(&0u32.to_le_bytes()); // palette_len = 0
    empty_pal.extend_from_slice(&[1u8; 15]);
    let bad_pal = replace_section_payload(&valid, SECTION_TAG_CHUNKS, &empty_pal);
    assert_eq!(
        load_world(&bad_pal, &registry).unwrap_err(),
        SaveError::EmptyPalette
    );

    // Duplicate chunk position
    let mut dup_chunk = Vec::new();
    dup_chunk.extend_from_slice(&2u32.to_le_bytes());
    for _ in 0..2 {
        dup_chunk.extend_from_slice(&3i32.to_le_bytes());
        dup_chunk.extend_from_slice(&(-4i32).to_le_bytes());
        dup_chunk.extend_from_slice(&[1u8; 16]); // all empty
    }
    let bad_dup_chunk = replace_section_payload(&valid, SECTION_TAG_CHUNKS, &dup_chunk);
    assert_eq!(
        load_world(&bad_dup_chunk, &registry).unwrap_err(),
        SaveError::DuplicateChunk {
            pos: ChunkPos::new(3, -4)
        }
    );

    // Verify Display formatting on SaveError
    let err_msg = SaveError::UnknownBlockKey {
        key: "zc:test".to_owned(),
    }
    .to_string();
    assert!(err_msg.contains("zc:test"));
}

#[test]
fn r9_crc_covers_section_tag_and_length_for_known_and_unknown_sections() {
    let registry = Registry::builtin();
    let world = build_terrain_fixture(0, &registry);
    let mut valid = save_world(
        &world,
        &registry,
        &sample_meta(),
        &sample_commands(),
        &sample_entities(),
    )
    .unwrap();
    append_section(&mut valid, 0x1234_5678, b"sidecar-payload");

    // Flipping a bit in an unknown section's tag MUST fail with CrcMismatch (not be silently skipped).
    let (unk_start, _, _, _) = find_section_offsets(&valid, 0x1234_5678);
    let mut flipped_unknown_tag = valid.clone();
    flipped_unknown_tag[unk_start] ^= 0x01;
    assert!(matches!(
        load_world(&flipped_unknown_tag, &registry),
        Err(SaveError::CrcMismatch {
            tag: 0x1234_5679,
            ..
        })
    ));
    assert!(matches!(
        inspect_header(&flipped_unknown_tag),
        Err(SaveError::CrcMismatch {
            tag: 0x1234_5679,
            ..
        })
    ));

    // Flipping a bit in a required section's tag (ENTITIES 4 -> 5) MUST fail with CrcMismatch,
    // not be misdiagnosed as MissingSection.
    let (ent_start, _, _, _) = find_section_offsets(&valid, SECTION_TAG_ENTITIES);
    let mut flipped_req_tag = valid.clone();
    flipped_req_tag[ent_start] ^= 0x01;
    assert!(matches!(
        load_world(&flipped_req_tag, &registry),
        Err(SaveError::CrcMismatch { tag: 5, .. })
    ));
    assert!(matches!(
        inspect_header(&flipped_req_tag),
        Err(SaveError::CrcMismatch { tag: 5, .. })
    ));
}

#[test]
fn r9_exhaustive_truncation_every_single_byte_never_panics() {
    let registry = Registry::builtin();
    let mut world = World::new();
    let mut col = ChunkColumn::new();
    col.set_block(0, MIN_Y, 0, builtin::BEDROCK, &registry)
        .unwrap();
    col.set_block(5, 0, 7, builtin::STONE, &registry).unwrap();
    col.set_block(15, MAX_Y, 15, builtin::TORCH, &registry)
        .unwrap();
    world.insert_chunk(ChunkPos::new(-1, 2), col);

    let base = save_world(
        &world,
        &registry,
        &sample_meta(),
        &sample_commands(),
        &sample_entities(),
    )
    .unwrap();

    // Every single byte truncation of a canonical 4-section save must fail cleanly.
    for cut in 0..base.len() {
        assert!(
            load_world(&base[..cut], &registry).is_err(),
            "load_world must reject truncation at byte {cut}/{}",
            base.len()
        );
        assert!(
            inspect_header(&base[..cut]).is_err(),
            "inspect_header must reject truncation at byte {cut}/{}",
            base.len()
        );
    }
    assert!(load_world(&base, &registry).is_ok());
    assert!(inspect_header(&base).is_ok());

    // Every partial truncation inside a trailing unknown section must also fail cleanly.
    let mut with_unknown = base.clone();
    append_section(&mut with_unknown, 0x0000_0099, b"ext");
    for cut in (base.len() + 1)..with_unknown.len() {
        assert!(
            load_world(&with_unknown[..cut], &registry).is_err(),
            "load_world must reject unknown-section truncation at byte {cut}/{}",
            with_unknown.len()
        );
        assert!(
            inspect_header(&with_unknown[..cut]).is_err(),
            "inspect_header must reject unknown-section truncation at byte {cut}/{}",
            with_unknown.len()
        );
    }
    assert!(load_world(&with_unknown, &registry).is_ok());
    assert!(inspect_header(&with_unknown).is_ok());
}

#[test]
fn r9_out_of_order_required_sections_and_duplicate_unknown_tags_accepted() {
    let registry = Registry::builtin();
    let world = build_terrain_fixture(0, &registry);
    let meta = sample_meta();
    let commands = sample_commands();
    let entities = sample_entities();
    let valid = save_world(&world, &registry, &meta, &commands, &entities).unwrap();

    // Extract raw frames for tags 1, 2, 3, 4 and reassemble in reverse order with duplicate unknown tag 0x5555.
    let extract_frame = |tag: u32| -> &[u8] {
        let (fs, _ps, _plen, crc_pos) = find_section_offsets(&valid, tag);
        &valid[fs..crc_pos + 4]
    };
    let mut reordered = Vec::new();
    reordered.extend_from_slice(&MAGIC);
    reordered.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    append_section(&mut reordered, 0x5555, b"first-unknown");
    reordered.extend_from_slice(extract_frame(SECTION_TAG_ENTITIES));
    reordered.extend_from_slice(extract_frame(SECTION_TAG_COMMAND_BLOCKS));
    append_section(&mut reordered, 0x5555, b"second-unknown-same-tag");
    reordered.extend_from_slice(extract_frame(SECTION_TAG_CHUNKS));
    reordered.extend_from_slice(extract_frame(SECTION_TAG_METADATA));

    let info = inspect_header(&reordered).unwrap();
    assert_eq!(info.unknown_section_count, 2);
    assert_eq!(info.chunk_count, 1);

    let loaded = load_world(&reordered, &registry).unwrap();
    assert_eq!(loaded.world.world_hash(), world.world_hash());
    assert_eq!(loaded.meta, meta);
    assert_eq!(loaded.commands, commands);
    assert_eq!(loaded.entities, entities);
}

#[test]
#[allow(clippy::too_many_lines)]
fn r9_rle_and_palette_strict_canonicality_rejections() {
    let registry = Registry::builtin();
    let world = build_terrain_fixture(0, &registry);
    let valid = save_world(&world, &registry, &sample_meta(), &[], &[]).unwrap();

    let make_section_payload = |keys: &[&str], runs: &[(u32, u32)]| -> Vec<u8> {
        let mut p = Vec::new();
        p.extend_from_slice(&1u32.to_le_bytes()); // 1 chunk
        p.extend_from_slice(&0i32.to_le_bytes());
        p.extend_from_slice(&0i32.to_le_bytes());
        p.push(0); // section 0 non-empty
        p.extend_from_slice(&u32::try_from(keys.len()).unwrap().to_le_bytes());
        for &k in keys {
            p.extend_from_slice(&u32::try_from(k.len()).unwrap().to_le_bytes());
            p.extend_from_slice(k.as_bytes());
        }
        encode_varint_test(u32::try_from(runs.len()).unwrap(), &mut p);
        for &(rlen, pidx) in runs {
            encode_varint_test(rlen, &mut p);
            encode_varint_test(pidx, &mut p);
        }
        p.extend_from_slice(&[1u8; 15]);
        p
    };

    // 1. Non-minimal adjacent RLE runs with same palette_idx
    let non_minimal = replace_section_payload(
        &valid,
        SECTION_TAG_CHUNKS,
        &make_section_payload(&["zc:stone"], &[(2048, 0), (2048, 0)]),
    );
    assert_eq!(
        load_world(&non_minimal, &registry).unwrap_err(),
        SaveError::NonMinimalRleRun { index: 0 }
    );

    // 2. Duplicate palette entry (small palette <= 32 path)
    let dup_pal = replace_section_payload(
        &valid,
        SECTION_TAG_CHUNKS,
        &make_section_payload(&["zc:stone", "zc:stone"], &[(2048, 0), (2048, 1)]),
    );
    assert_eq!(
        load_world(&dup_pal, &registry).unwrap_err(),
        SaveError::DuplicatePaletteEntry {
            key: "zc:stone".to_owned()
        }
    );

    // 3. Duplicate palette entry (large palette > 32 HashSet path)
    let mut big_keys: Vec<&str> = registry.iter().take(40).map(|(_, def)| def.key).collect();
    big_keys.push("zc:stone");
    let dup_big_pal = replace_section_payload(
        &valid,
        SECTION_TAG_CHUNKS,
        &make_section_payload(&big_keys, &[(4096, 0)]),
    );
    assert_eq!(
        load_world(&dup_big_pal, &registry).unwrap_err(),
        SaveError::DuplicatePaletteEntry {
            key: "zc:stone".to_owned()
        }
    );

    // 4. Unused palette entry
    let unused_pal = replace_section_payload(
        &valid,
        SECTION_TAG_CHUNKS,
        &make_section_payload(&["zc:stone", "zc:dirt"], &[(4096, 0)]),
    );
    assert_eq!(
        load_world(&unused_pal, &registry).unwrap_err(),
        SaveError::UnusedPaletteEntry { index: 1 }
    );

    // 5. All-air non-empty section collapses cleanly to empty ChunkSection
    let all_air_non_empty = replace_section_payload(
        &valid,
        SECTION_TAG_CHUNKS,
        &make_section_payload(&["zc:air"], &[(4096, 0)]),
    );
    let loaded = load_world(&all_air_non_empty, &registry).unwrap();
    let sec0 = loaded
        .world
        .get_chunk(ChunkPos::new(0, 0))
        .unwrap()
        .section(0)
        .unwrap();
    assert!(sec0.is_empty());
    assert!(!sec0.has_block_storage());
}

#[test]
fn r9_cell_order_asymmetric_yzx_proof_against_real_zc_world() {
    let registry = Registry::builtin();
    let mut world = World::new();
    let mut col = ChunkColumn::new();

    // Place 3 distinct blocks at mutually-permuted local (x, y, z) inside section 0 (base y = -64):
    // In YZX index = (y << 8) | (z << 4) | x:
    //   (3, 1, 2) -> idx = (1<<8)|(2<<4)|3 = 291  (first!)
    //   (1, 2, 3) -> idx = (2<<8)|(3<<4)|1 = 561  (second!)
    //   (2, 3, 1) -> idx = (3<<8)|(1<<4)|2 = 786  (third!)
    col.set_block(1, MIN_Y + 2, 3, builtin::IRON_ORE, &registry)
        .unwrap();
    col.set_block(2, MIN_Y + 3, 1, builtin::GOLD_ORE, &registry)
        .unwrap();
    col.set_block(3, MIN_Y + 1, 2, builtin::COAL_ORE, &registry)
        .unwrap();
    // Also place at section 15 (MAX_Y = 191 -> ly = 15)
    col.set_block(13, MAX_Y, 7, builtin::DIAMOND_ORE, &registry)
        .unwrap();
    world.insert_chunk(ChunkPos::new(0, 0), col);

    let bytes = save_world(&world, &registry, &sample_meta(), &[], &[]).unwrap();

    // Verify wire palette order in section 0 matches YZX first-occurrence order:
    // air (idx 0), coal_ore (idx 291), iron_ore (idx 561), gold_ore (idx 786).
    let (_fs, ps, plen, _cp) = find_section_offsets(&bytes, SECTION_TAG_CHUNKS);
    let chunk_payload = &bytes[ps..ps + plen];
    // chunk_count(4) + cx(4) + cz(4) + is_empty(1) + palette_len(4)
    let pal_len = u32::from_le_bytes(chunk_payload[13..17].try_into().unwrap());
    assert_eq!(pal_len, 4);
    let mut off = 17usize;
    let mut wire_keys = Vec::new();
    for _ in 0..4 {
        let klen = usize::try_from(u32::from_le_bytes(
            chunk_payload[off..off + 4].try_into().unwrap(),
        ))
        .unwrap();
        off += 4;
        wire_keys.push(std::str::from_utf8(&chunk_payload[off..off + klen]).unwrap());
        off += klen;
    }
    assert_eq!(
        wire_keys,
        vec!["zc:air", "zc:coal_ore", "zc:iron_ore", "zc:gold_ore"]
    );

    // Verify exact coordinate roundtrip
    let loaded = load_world(&bytes, &registry).unwrap();
    assert_eq!(
        loaded.world.get_block(BlockPos::new(3, MIN_Y + 1, 2)),
        builtin::COAL_ORE
    );
    assert_eq!(
        loaded.world.get_block(BlockPos::new(1, MIN_Y + 2, 3)),
        builtin::IRON_ORE
    );
    assert_eq!(
        loaded.world.get_block(BlockPos::new(2, MIN_Y + 3, 1)),
        builtin::GOLD_ORE
    );
    assert_eq!(
        loaded.world.get_block(BlockPos::new(13, MAX_Y, 7)),
        builtin::DIAMOND_ORE
    );
    assert_eq!(loaded.world.world_hash(), world.world_hash());
}

#[test]
fn r9_small_file_huge_world_decompression_bomb_rejected() {
    let registry = Registry::builtin();
    let world = World::new();
    let base = save_world(&world, &registry, &sample_meta(), &[], &[]).unwrap();

    // Craft a ~705 KiB CHUNKS payload encoding 2,049 chunks * 16 non-empty sections = 32,784 sections
    // (> MAX_NON_EMPTY_SECTIONS = 32,768). Each non-empty section is only 21 bytes on disk
    // (is_empty=0, palette=["zc:stone"], runs=[(4096, 0)]).
    let bomb_chunks: u32 = u32::try_from(MAX_NON_EMPTY_SECTIONS / 16 + 1).unwrap();
    let mut single_section = Vec::new();
    single_section.push(0u8); // is_empty = false
    single_section.extend_from_slice(&1u32.to_le_bytes());
    let stone_key = b"zc:stone";
    single_section.extend_from_slice(&u32::try_from(stone_key.len()).unwrap().to_le_bytes());
    single_section.extend_from_slice(stone_key);
    encode_varint_test(1, &mut single_section); // run_count = 1
    encode_varint_test(4096, &mut single_section); // run_len = 4096
    encode_varint_test(0, &mut single_section); // pidx = 0

    let mut bomb_payload =
        Vec::with_capacity(4 + (bomb_chunks as usize) * (8 + 16 * single_section.len()));
    bomb_payload.extend_from_slice(&bomb_chunks.to_le_bytes());
    for cx in 0..bomb_chunks {
        bomb_payload.extend_from_slice(&cx.cast_signed().to_le_bytes());
        bomb_payload.extend_from_slice(&0i32.to_le_bytes());
        for _ in 0..16 {
            bomb_payload.extend_from_slice(&single_section);
        }
    }
    assert!(
        bomb_payload.len() < 1024 * 1024,
        "bomb payload is under 1 MiB"
    );

    let bomb_file = replace_section_payload(&base, SECTION_TAG_CHUNKS, &bomb_payload);
    assert_eq!(
        load_world(&bomb_file, &registry).unwrap_err(),
        SaveError::TooManyNonEmptySections {
            count: MAX_NON_EMPTY_SECTIONS + 1,
            max: MAX_NON_EMPTY_SECTIONS
        }
    );
}

#[test]
fn r9_float_edge_cases_neg_zero_subnormals_health_and_yaw_extremes() {
    let registry = Registry::builtin();
    let world = World::new();

    // 1. -0.0 canonicalizes to +0.0 on encode (identical wire bytes to +0.0)
    let mut meta_pos = sample_meta();
    meta_pos.player.feet = [0.0, 0.0, 0.0];
    meta_pos.player.velocity = [0.0, 0.0, 0.0];
    meta_pos.player.yaw = 0.0;
    meta_pos.player.pitch = 0.0;
    meta_pos.player.health = 0.0;
    let ent_pos = vec![EntitySave {
        kind_key: "zc:pig".to_owned(),
        feet: [0.0, 0.0, 0.0],
        yaw: 0.0,
        health: 0.0,
    }];

    let mut meta_neg = meta_pos.clone();
    meta_neg.player.feet = [-0.0, -0.0, -0.0];
    meta_neg.player.velocity = [-0.0, -0.0, -0.0];
    meta_neg.player.yaw = -0.0;
    meta_neg.player.pitch = -0.0;
    meta_neg.player.health = -0.0;
    let ent_neg = vec![EntitySave {
        kind_key: "zc:pig".to_owned(),
        feet: [-0.0, -0.0, -0.0],
        yaw: -0.0,
        health: -0.0,
    }];

    let bytes_pos = save_world(&world, &registry, &meta_pos, &[], &ent_pos).unwrap();
    let bytes_neg = save_world(&world, &registry, &meta_neg, &[], &ent_neg).unwrap();
    assert_eq!(bytes_pos, bytes_neg);

    // 2. Raw -0.0 bits in wire bytes normalize to +0.0 on decode
    let (_fs, ps, plen, _cp) = find_section_offsets(&bytes_pos, SECTION_TAG_METADATA);
    let mut raw_neg_meta = bytes_pos[ps..ps + plen].to_vec();
    raw_neg_meta[24..32].copy_from_slice(&(-0.0_f64).to_bits().to_le_bytes());
    let wire_neg = replace_section_payload(&bytes_pos, SECTION_TAG_METADATA, &raw_neg_meta);
    let loaded_neg = load_world(&wire_neg, &registry).unwrap();
    assert_eq!(loaded_neg.meta.player.feet[0].to_bits(), 0);

    // 3. Subnormal finite floats and extreme finite yaw/pitch/health roundtrip bit-for-bit
    let sub_f64 = f64::from_bits(1);
    let sub_f32 = f32::from_bits(1);
    let mut meta_ext = sample_meta();
    meta_ext.player.feet = [sub_f64, -sub_f64, 1e12];
    meta_ext.player.yaw = -1e12;
    meta_ext.player.pitch = 1e12;
    meta_ext.player.health = sub_f32;
    let ent_ext = vec![EntitySave {
        kind_key: "zc:pig".to_owned(),
        feet: [sub_f64, 0.0, -sub_f64],
        yaw: 1e12,
        health: 1e6,
    }];
    let ext_bytes = save_world(&world, &registry, &meta_ext, &[], &ent_ext).unwrap();
    let ext_loaded = load_world(&ext_bytes, &registry).unwrap();
    assert_eq!(ext_loaded.meta.player.feet[0].to_bits(), sub_f64.to_bits());
    assert_eq!(
        ext_loaded.meta.player.feet[1].to_bits(),
        (-sub_f64).to_bits()
    );
    assert_eq!(ext_loaded.meta.player.health.to_bits(), sub_f32.to_bits());
    assert_eq!(ext_loaded.meta, meta_ext);
    assert_eq!(ext_loaded.entities, ent_ext);

    // 4. Negative health rejected on save AND load for both player and entity
    let mut bad_player_meta = sample_meta();
    bad_player_meta.player.health = -0.001;
    assert_eq!(
        save_world(&world, &registry, &bad_player_meta, &[], &[]).unwrap_err(),
        SaveError::NegativeHealth {
            field: "player.health"
        }
    );

    let bad_entity_list = vec![EntitySave {
        kind_key: "zc:pig".to_owned(),
        feet: [0.0, 0.0, 0.0],
        yaw: 0.0,
        health: -1.0,
    }];
    assert_eq!(
        save_world(&world, &registry, &sample_meta(), &[], &bad_entity_list).unwrap_err(),
        SaveError::NegativeHealth {
            field: "entity.health"
        }
    );

    // Inject negative player.health on wire (offset 90..94 in METADATA payload)
    let mut wire_neg_health = bytes_pos[ps..ps + plen].to_vec();
    wire_neg_health[90..94].copy_from_slice(&(-5.0_f32).to_bits().to_le_bytes());
    let bad_wire_health =
        replace_section_payload(&bytes_pos, SECTION_TAG_METADATA, &wire_neg_health);
    assert_eq!(
        load_world(&bad_wire_health, &registry).unwrap_err(),
        SaveError::NegativeHealth {
            field: "player.health"
        }
    );
    assert_eq!(
        inspect_header(&bad_wire_health).unwrap_err(),
        SaveError::NegativeHealth {
            field: "player.health"
        }
    );
}

#[test]
fn r9_integer_edge_cases_i32_extremes_and_u64_max() {
    let registry = Registry::builtin();
    let mut world = World::new();
    for pos in [
        ChunkPos::new(i32::MIN, i32::MIN),
        ChunkPos::new(i32::MIN, i32::MAX),
        ChunkPos::new(i32::MAX, i32::MIN),
        ChunkPos::new(i32::MAX, i32::MAX),
    ] {
        let mut col = ChunkColumn::new();
        col.set_block(0, 0, 0, builtin::STONE, &registry).unwrap();
        world.insert_chunk(pos, col);
    }

    let mut meta = sample_meta();
    meta.seed = u64::MAX;
    meta.day_ticks = u64::MAX;
    meta.game_tick = u64::MAX;
    meta.player.selected_slot = 8;

    let commands = vec![
        CommandBlockSave {
            pos: [i32::MAX, i32::MAX, i32::MAX],
            command: "/max".to_owned(),
        },
        CommandBlockSave {
            pos: [i32::MIN, i32::MIN, i32::MIN],
            command: "/min".to_owned(),
        },
    ];

    let bytes = save_world(&world, &registry, &meta, &commands, &[]).unwrap();
    let loaded = load_world(&bytes, &registry).unwrap();
    assert_eq!(loaded.world.world_hash(), world.world_hash());
    assert_eq!(loaded.meta, meta);
    assert_eq!(loaded.commands[0].pos, [i32::MIN, i32::MIN, i32::MIN]);
    assert_eq!(loaded.commands[1].pos, [i32::MAX, i32::MAX, i32::MAX]);
}

#[test]
fn r9_key_identity_validation_and_api_misuse() {
    let registry = Registry::builtin();
    let world = World::new();

    // 1. Entity kind_key syntax validation (empty, oversized, malformed)
    let empty_ent = vec![EntitySave {
        kind_key: String::new(),
        feet: [0.0, 0.0, 0.0],
        yaw: 0.0,
        health: 10.0,
    }];
    assert_eq!(
        save_world(&world, &registry, &sample_meta(), &[], &empty_ent).unwrap_err(),
        SaveError::EmptyKey {
            field: "entity.kind_key"
        }
    );

    let long_ent = vec![EntitySave {
        kind_key: format!("zc:{}", "a".repeat(MAX_KEY_LEN)),
        feet: [0.0, 0.0, 0.0],
        yaw: 0.0,
        health: 10.0,
    }];
    assert!(matches!(
        save_world(&world, &registry, &sample_meta(), &[], &long_ent),
        Err(SaveError::StringTooLong {
            field: "entity.kind_key",
            max: MAX_KEY_LEN,
            ..
        })
    ));

    for bad_key in [
        "pig",
        "ZC:pig",
        "zc:bad key",
        "zc:pig\0",
        "../pig",
        ":pig",
        "zc:",
    ] {
        let ent = vec![EntitySave {
            kind_key: bad_key.to_owned(),
            feet: [0.0, 0.0, 0.0],
            yaw: 0.0,
            health: 10.0,
        }];
        assert_eq!(
            save_world(&world, &registry, &sample_meta(), &[], &ent).unwrap_err(),
            SaveError::InvalidKey {
                field: "entity.kind_key",
                key: bad_key.to_owned(),
            }
        );
    }

    // Also verify decode rejects malformed entity.kind_key on wire
    let base = save_world(&world, &registry, &sample_meta(), &[], &[]).unwrap();
    let mut bad_ent_payload = Vec::new();
    bad_ent_payload.extend_from_slice(&1u32.to_le_bytes());
    let raw_key = b"BAD KEY";
    bad_ent_payload.extend_from_slice(&u32::try_from(raw_key.len()).unwrap().to_le_bytes());
    bad_ent_payload.extend_from_slice(raw_key);
    bad_ent_payload.extend_from_slice(&[0u8; 36]); // feet(24) + yaw(8) + health(4)
    let bad_ent_file = replace_section_payload(&base, SECTION_TAG_ENTITIES, &bad_ent_payload);
    assert_eq!(
        load_world(&bad_ent_file, &registry).unwrap_err(),
        SaveError::InvalidKey {
            field: "entity.kind_key",
            key: "BAD KEY".to_owned(),
        }
    );

    // 2. API misuse: save with unregistered BlockStateId in chunk (via section_mut)
    let mut bad_world = World::new();
    let mut col = ChunkColumn::new();
    let bogus_id = BlockStateId::new(9999);
    col.section_mut(0).unwrap().set_block(0, 0, 0, bogus_id);
    bad_world.insert_chunk(ChunkPos::new(0, 0), col);
    assert_eq!(
        save_world(&bad_world, &registry, &sample_meta(), &[], &[]).unwrap_err(),
        SaveError::UnknownBlockStateId { id: bogus_id }
    );

    // 3. API misuse: save with unregistered BlockStateId in player.hotbar
    let mut bad_hotbar_meta = sample_meta();
    bad_hotbar_meta.player.hotbar[4] = bogus_id;
    assert_eq!(
        save_world(&world, &registry, &bad_hotbar_meta, &[], &[]).unwrap_err(),
        SaveError::UnknownBlockStateId { id: bogus_id }
    );

    // 4. API misuse: load into a smaller (air-only) registry
    let small_reg = Registry::builder().build();
    let mut one_block_world = World::new();
    one_block_world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    one_block_world
        .set_block(BlockPos::new(0, 0, 0), builtin::STONE, &registry)
        .unwrap();
    let mut air_hotbar_meta = sample_meta();
    air_hotbar_meta.player.hotbar = [BlockStateId::AIR; HOTBAR_SLOTS];
    let saved_stone = save_world(&one_block_world, &registry, &air_hotbar_meta, &[], &[]).unwrap();
    assert_eq!(
        load_world(&saved_stone, &small_reg).unwrap_err(),
        SaveError::UnknownBlockKey {
            key: "zc:stone".to_owned()
        }
    );
}

#[test]
fn r9_roundtrip_heightmaps_and_light_reset_honesty() {
    let registry = Registry::builtin();
    let mut world = World::new();
    let mut col = ChunkColumn::new();
    // (1, 1): STONE at y=10, GLASS at y=50 (motion-blocking, NOT light-blocking), TORCH at y=80 (neither)
    col.set_block(1, 10, 1, builtin::STONE, &registry).unwrap();
    col.set_block(1, 50, 1, builtin::GLASS, &registry).unwrap();
    col.set_block(1, 80, 1, builtin::TORCH, &registry).unwrap();
    // (2, 2): WATER at y=30 (both motion-blocking and light-blocking)
    col.set_block(2, 30, 2, builtin::WATER, &registry).unwrap();
    world.insert_chunk(ChunkPos::new(0, 0), col);

    // Add non-zero sky & block light to verify light reset honesty on world_hash
    let unlit_hash = world.world_hash();
    world.set_sky_light(BlockPos::new(1, 51, 1), 15).unwrap();
    world.set_block_light(BlockPos::new(1, 80, 1), 14).unwrap();
    let lit_hash = world.world_hash();
    assert_ne!(lit_hash, unlit_hash);

    let bytes = save_world(&world, &registry, &sample_meta(), &[], &[]).unwrap();
    let loaded = load_world(&bytes, &registry).unwrap();

    // Lit world_hash differs immediately after load (light reset to uniform 0),
    // while matching the unlit world_hash and exact heightmaps!
    assert_ne!(loaded.world.world_hash(), lit_hash);
    assert_eq!(loaded.world.world_hash(), unlit_hash);

    let loaded_col = loaded.world.get_chunk(ChunkPos::new(0, 0)).unwrap();
    assert_eq!(loaded_col.motion_blocking_height(1, 1), 50);
    assert_eq!(loaded_col.light_blocking_height(1, 1), 10);
    assert_eq!(loaded_col.motion_blocking_height(2, 2), 30);
    assert_eq!(loaded_col.light_blocking_height(2, 2), 30);
    assert_eq!(
        loaded_col.motion_blocking_height(0, 0),
        zc_world::EMPTY_HEIGHTMAP_VALUE
    );
}

#[test]
fn r9_inspect_header_rejects_truncated_metadata_and_padded_empty_sections() {
    let registry = Registry::builtin();
    let world = World::new();
    let valid = save_world(&world, &registry, &sample_meta(), &[], &[]).unwrap();

    // 1. Truncated METADATA (only 24 bytes: seed + day_ticks + game_tick) with valid CRC
    let (_fs, ps, _plen, _cp) = find_section_offsets(&valid, SECTION_TAG_METADATA);
    let trunc_meta = replace_section_payload(&valid, SECTION_TAG_METADATA, &valid[ps..ps + 24]);
    assert!(matches!(
        inspect_header(&trunc_meta),
        Err(SaveError::UnexpectedEof { .. })
    ));

    // 2. Padded empty CHUNKS / COMMAND_BLOCKS / ENTITIES (count = 0 + 1 trailing byte)
    for tag in [
        SECTION_TAG_CHUNKS,
        SECTION_TAG_COMMAND_BLOCKS,
        SECTION_TAG_ENTITIES,
    ] {
        let padded = replace_section_payload(&valid, tag, &[0, 0, 0, 0, 0xAB]);
        assert_eq!(
            inspect_header(&padded).unwrap_err(),
            SaveError::TrailingSectionData {
                tag,
                extra_bytes: 1
            }
        );
    }
}
