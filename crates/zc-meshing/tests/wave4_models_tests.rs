//! Wave 4 multi-box model, connection geometry, cropped UV, and Faithful tile tests.

use zc_meshing::tiles::{self, tile_for_face};
use zc_meshing::{Mesher, SectionMesh};
use zc_registry::builtin::{self, HorizontalFacing};
use zc_registry::shapes::{resolve_stair_shape, wave4_model_boxes, StairShape};
use zc_registry::{BlockStateId, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, Direction, SectionPos, World};

fn mesh_single_section(world: &World, registry: &Registry) -> SectionMesh {
    let snap = world
        .build_section_snapshot(SectionPos::new(0, 4, 0))
        .expect("section snapshot");
    let mut mesher = Mesher::new();
    mesher.mesh_section(&snap, registry).clone()
}

fn total_quads(mesh: &SectionMesh) -> usize {
    mesh.opaque.quad_count()
        + mesh.cutout.quad_count()
        + mesh.translucent.quad_count()
        + mesh.fluid.quad_count()
}

#[test]
fn stairs_straight_corners_top_bottom_and_cropped_uvs() {
    let registry = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());

    let pos = BlockPos::new(4, 4, 4);
    let north_bottom =
        builtin::stairs_state(builtin::OAK_STAIRS.get(), HorizontalFacing::North, false)
            .expect("north bottom oak stairs");
    world.set_block(pos, north_bottom, &registry).unwrap();

    // Straight stair: 2 boxes -> 12 quads, with cropped UVs on the half-height step.
    let mesh = mesh_single_section(&world, &registry);
    assert_eq!(mesh.opaque.quad_count(), 12);
    let has_half_v = mesh
        .opaque
        .vertices
        .iter()
        .any(|v| (v.uv[1] - 0.5).abs() < 1e-5);
    assert!(has_half_v, "expected cropped UV v=0.5 on stair step");

    // Outer-right corner: East-facing stair to the North (front) -> 2 boxes with quarter-cube step.
    let east_bottom =
        builtin::stairs_state(builtin::OAK_STAIRS.get(), HorizontalFacing::East, false)
            .expect("east bottom oak stairs");
    let outer_neighbors = [
        BlockStateId::AIR,
        BlockStateId::AIR,
        BlockStateId::AIR,
        east_bottom,
        BlockStateId::AIR,
        BlockStateId::AIR,
    ];
    assert_eq!(
        resolve_stair_shape(HorizontalFacing::North, false, outer_neighbors),
        StairShape::OuterRight
    );
    let outer_boxes =
        wave4_model_boxes(north_bottom, outer_neighbors, &registry).expect("outer stair boxes");
    assert_eq!(outer_boxes.len(), 2);

    // Inner-left corner: West-facing stair to the South (behind) -> 3 boxes.
    let west_bottom =
        builtin::stairs_state(builtin::OAK_STAIRS.get(), HorizontalFacing::West, false)
            .expect("west bottom oak stairs");
    let inner_neighbors = [
        BlockStateId::AIR,
        BlockStateId::AIR,
        west_bottom,
        BlockStateId::AIR,
        BlockStateId::AIR,
        BlockStateId::AIR,
    ];
    assert_eq!(
        resolve_stair_shape(HorizontalFacing::North, false, inner_neighbors),
        StairShape::InnerLeft
    );
    let inner_boxes =
        wave4_model_boxes(north_bottom, inner_neighbors, &registry).expect("inner stair boxes");
    assert_eq!(inner_boxes.len(), 3);

    // Top-half stair flips vertically: slab occupies [0.5, 1.0].
    let south_top = builtin::stairs_state(builtin::OAK_STAIRS.get(), HorizontalFacing::South, true)
        .expect("south top oak stairs");
    let top_boxes =
        wave4_model_boxes(south_top, [BlockStateId::AIR; 6], &registry).expect("top stair boxes");
    assert_eq!(top_boxes.len(), 2);
    assert!((top_boxes[0].min[1] - 0.5).abs() < 1e-5);
    assert!((top_boxes[0].max[1] - 1.0).abs() < 1e-5);
}

#[test]
fn walls_fences_panes_bars_and_faithful_stained_glass_pane_tiles() {
    let registry = Registry::builtin();

    // Isolated wall: single post (1 box).
    let post = wave4_model_boxes(builtin::COBBLESTONE_WALL, [BlockStateId::AIR; 6], &registry)
        .expect("wall boxes");
    assert_eq!(post.len(), 1);

    // Straight East-West wall with air above: slim 14/16 center + 2 arms (no tall 16/16 post).
    let straight_n = [
        BlockStateId::AIR,
        BlockStateId::AIR,
        BlockStateId::AIR,
        BlockStateId::AIR,
        builtin::COBBLESTONE_WALL,
        builtin::COBBLESTONE_WALL,
    ];
    let straight =
        wave4_model_boxes(builtin::COBBLESTONE_WALL, straight_n, &registry).expect("straight wall");
    assert_eq!(straight.len(), 3);
    assert!((straight[0].max[1] - 14.0 / 16.0).abs() < 1e-5);

    // Straight East-West wall with solid stone above: post returns & arms rise to y=1.0.
    let covered_n = [
        builtin::STONE,
        BlockStateId::AIR,
        BlockStateId::AIR,
        BlockStateId::AIR,
        builtin::COBBLESTONE_WALL,
        builtin::COBBLESTONE_WALL,
    ];
    let covered =
        wave4_model_boxes(builtin::COBBLESTONE_WALL, covered_n, &registry).expect("covered wall");
    assert_eq!(covered.len(), 3);
    assert!((covered[1].max[1] - 1.0).abs() < 1e-5);

    // Wooden fence connects to oak fence & stone, NOT to nether brick fence.
    let fence_n = [
        BlockStateId::AIR,
        BlockStateId::AIR,
        builtin::NETHER_BRICK_FENCE,
        builtin::OAK_FENCE,
        builtin::STONE,
        BlockStateId::AIR,
    ];
    let oak_boxes = wave4_model_boxes(builtin::OAK_FENCE, fence_n, &registry).expect("oak fence");
    // 1 center post + 2 rails (North) + 2 rails (East) = 5 boxes; South nether brick ignored.
    assert_eq!(oak_boxes.len(), 5);

    // Nether brick fence connects to nether brick fence, NOT oak fence.
    let nb_boxes =
        wave4_model_boxes(builtin::NETHER_BRICK_FENCE, fence_n, &registry).expect("nb fence");
    // 1 center post + 2 rails (South) + 2 rails (East) = 5 boxes; North oak fence ignored.
    assert_eq!(nb_boxes.len(), 5);

    // Glass pane & iron bars connect to each other and solid cubes.
    let pane_n = [
        BlockStateId::AIR,
        BlockStateId::AIR,
        builtin::IRON_BARS,
        builtin::RED_STAINED_GLASS_PANE,
        BlockStateId::AIR,
        BlockStateId::AIR,
    ];
    let pane_boxes = wave4_model_boxes(builtin::GLASS_PANE, pane_n, &registry).expect("pane");
    assert_eq!(pane_boxes.len(), 3); // post + South + North

    // All 16 stained glass panes use real Faithful *_STAINED_GLASS tiles, not wool.
    assert_eq!(
        tile_for_face(builtin::WHITE_STAINED_GLASS_PANE, Direction::North),
        tiles::WHITE_STAINED_GLASS
    );
    assert_eq!(
        tile_for_face(builtin::RED_STAINED_GLASS_PANE, Direction::East),
        tiles::RED_STAINED_GLASS
    );
    assert_eq!(
        tile_for_face(builtin::CYAN_STAINED_GLASS_PANE, Direction::Up),
        tiles::CYAN_STAINED_GLASS
    );
    assert_eq!(
        tile_for_face(builtin::BLACK_STAINED_GLASS_PANE, Direction::South),
        tiles::BLACK_STAINED_GLASS
    );
}

#[test]
fn chains_lanterns_candles_cake_and_anvils() {
    let registry = Registry::builtin();

    // Chains along Y (0), X (1), Z (2).
    let chain_x = builtin::chain_state(builtin::IRON_CHAIN.get(), 0).expect("chain x");
    let chain_boxes =
        wave4_model_boxes(chain_x, [BlockStateId::AIR; 6], &registry).expect("chain x boxes");
    assert_eq!(chain_boxes.len(), 1);
    assert!((chain_boxes[0].max[0] - 1.0).abs() < 1e-5);

    // Standing lantern vs hanging soul lantern (plus emission check).
    let lantern_stand = builtin::lantern_state(builtin::LANTERN.get(), false).expect("standing");
    let l_boxes =
        wave4_model_boxes(lantern_stand, [BlockStateId::AIR; 6], &registry).expect("lantern");
    assert_eq!(l_boxes.len(), 2);
    assert!((l_boxes[0].min[1] - 0.0).abs() < 1e-5);
    assert_eq!(registry.get(builtin::SOUL_LANTERN).unwrap().emission, 10);
    assert_eq!(registry.get(lantern_stand).unwrap().emission, 15);

    // Candles 1..=4 + lit emission (3, 6, 9, 12).
    for count in 1..=4u8 {
        let lit = builtin::candle_state(builtin::CANDLE.get(), count, true).expect("lit candle");
        assert_eq!(registry.get(lit).unwrap().emission, count * 3);
        let c_boxes =
            wave4_model_boxes(lit, [BlockStateId::AIR; 6], &registry).expect("candle boxes");
        assert_eq!(c_boxes.len(), usize::from(count) * 2);
    }

    // Cake bites 0..=6 progressively shrink X.
    let full_cake =
        wave4_model_boxes(builtin::CAKE, [BlockStateId::AIR; 6], &registry).expect("cake 0");
    let bitten_cake = wave4_model_boxes(builtin::cake_state(6), [BlockStateId::AIR; 6], &registry)
        .expect("cake 6");
    assert!(bitten_cake[0].min[0] > full_cake[0].min[0]);

    // Anvil damage silhouettes (multi-box, shrinking top slab on damaged anvil).
    let anvil = wave4_model_boxes(builtin::ANVIL, [BlockStateId::AIR; 6], &registry).unwrap();
    let dmg = wave4_model_boxes(builtin::DAMAGED_ANVIL, [BlockStateId::AIR; 6], &registry).unwrap();
    assert_eq!(anvil.len(), 4);
    assert_eq!(dmg.len(), 4);
    assert!(dmg[3].max[1] < anvil[3].max[1]);
}

#[test]
fn remaining_wave4_families_mesh_cleanly() {
    let registry = Registry::builtin();
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());

    let samples = [
        builtin::AMETHYST_CLUSTER,
        builtin::POINTED_DRIPSTONE,
        builtin::LADDER,
        builtin::VINE,
        builtin::GLOW_LICHEN,
        builtin::SCULK_VEIN,
        builtin::RESIN_CLUMP,
        builtin::KELP,
        builtin::SEAGRASS,
        builtin::SEA_PICKLE,
        builtin::TUBE_CORAL_FAN,
        builtin::FLOWER_POT,
        builtin::POTTED_OAK_SAPLING,
        builtin::SKELETON_SKULL,
        builtin::DRAGON_HEAD,
        builtin::RED_BED,
        builtin::BLUE_BANNER,
        builtin::SHULKER_BOX,
        builtin::SCAFFOLDING,
        builtin::BIG_DRIPLEAF,
        builtin::SMALL_DRIPLEAF,
        builtin::CHORUS_PLANT,
        builtin::CHORUS_FLOWER,
        builtin::END_ROD,
        builtin::LIGHTNING_ROD,
        builtin::CHISELED_BOOKSHELF,
        builtin::OAK_SHELF,
        builtin::MOSS_CARPET,
        builtin::PALE_MOSS_CARPET,
        builtin::snow_layer_state(4),
        builtin::segmented_cover_state(builtin::PINK_PETALS.get(), 3).unwrap(),
    ];

    for (i, &id) in samples.iter().enumerate() {
        let pos = BlockPos::new((i % 8) as i32 * 2, 4, (i / 8) as i32 * 2);
        world.set_block(pos, id, &registry).unwrap();
        let boxes = wave4_model_boxes(id, [BlockStateId::AIR; 6], &registry)
            .unwrap_or_else(|| panic!("expected Wave 4 model boxes for {id}"));
        assert!(!boxes.is_empty(), "empty boxes for {id}");
    }

    let mesh = mesh_single_section(&world, &registry);
    assert!(
        total_quads(&mesh) >= samples.len() * 6,
        "expected every Wave 4 block to emit at least one 6-quad box, got {}",
        total_quads(&mesh)
    );

    // Chorus plant connects 6-way to chorus plant, chorus flower, and end stone.
    let chorus_n = [
        builtin::CHORUS_FLOWER,
        builtin::END_STONE,
        builtin::CHORUS_PLANT,
        BlockStateId::AIR,
        BlockStateId::AIR,
        BlockStateId::AIR,
    ];
    let chorus_boxes =
        wave4_model_boxes(builtin::CHORUS_PLANT, chorus_n, &registry).expect("chorus");
    assert_eq!(chorus_boxes.len(), 4); // core + Up + Down + South
}
