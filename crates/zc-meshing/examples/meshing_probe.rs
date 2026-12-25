//! Hands-on probe for `zc-meshing`: face culling counts on synthetic
//! shapes (single block, pair, 3x3x3 cube, full section), render-layer
//! split, fluid surface heights, then real terrain: generate + light +
//! mesh a 5x5 chunk region and report total geometry.
//!
//! Run: `cargo run -p zc-meshing --example meshing_probe --release`

#![forbid(unsafe_code)]

use std::time::Instant;

use zc_lighting::LightEngine;
use zc_meshing::{fluid_surface_height, Mesher};
use zc_registry::{builtin, BlockStateId, Registry};
use zc_terrain::{TerrainConfig, TerrainGenerator};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, World};

fn mesh_blocks(registry: &Registry, blocks: &[(BlockPos, BlockStateId)]) -> (u32, u32, [usize; 4]) {
    let mut world = World::new();
    world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());
    for (pos, id) in blocks {
        let _ = world.set_block(*pos, *id, registry);
    }
    let section = BlockPos::new(0, 64, 0).section_pos();
    let snapshot = world
        .build_section_snapshot(section)
        .expect("section snapshot");
    let mut mesher = Mesher::new();
    let mesh = mesher.mesh_section(&snapshot, registry);
    (
        mesh.stats.total_quads,
        mesh.stats.faces_culled,
        [
            mesh.opaque.quad_count(),
            mesh.cutout.quad_count(),
            mesh.translucent.quad_count(),
            mesh.fluid.quad_count(),
        ],
    )
}

#[allow(clippy::too_many_lines)] // one linear demo script
fn main() {
    let registry = Registry::builtin();
    println!("== zc-meshing probe ==");
    println!(
        "vertex: {} bytes | quad cost: {} bytes (4 verts + 6 indices) | tiles: {}",
        size_of::<zc_meshing::Vertex>(),
        4 * size_of::<zc_meshing::Vertex>() + 6 * 4,
        zc_meshing::BUILTIN_TILE_COUNT
    );
    println!();

    println!("-- face culling: naive 6 faces/block vs emitted quads --");
    let cases: Vec<(&str, Vec<(BlockPos, BlockStateId)>)> = vec![
        (
            "single stone",
            vec![(BlockPos::new(8, 72, 8), builtin::STONE)],
        ),
        (
            "two adjacent stone",
            vec![
                (BlockPos::new(8, 72, 8), builtin::STONE),
                (BlockPos::new(9, 72, 8), builtin::STONE),
            ],
        ),
        (
            "3x3x3 stone cube",
            (7..=9)
                .flat_map(|x| {
                    (71..=73).flat_map(move |y| {
                        (7..=9).map(move |z| (BlockPos::new(x, y, z), builtin::STONE))
                    })
                })
                .collect(),
        ),
        (
            "full 16^3 stone section",
            (0..16)
                .flat_map(|x| {
                    (64..80).flat_map(move |y| {
                        (0..16).map(move |z| (BlockPos::new(x, y, z), builtin::STONE))
                    })
                })
                .collect(),
        ),
    ];
    for (name, blocks) in &cases {
        let (quads, culled, _layers) = mesh_blocks(&registry, blocks);
        println!(
            "{name:<26} blocks {:>5} | naive faces {:>6} | emitted quads {quads:>6} | culled {culled}",
            blocks.len(),
            blocks.len() * 6
        );
    }
    println!();

    println!("-- render layers split --");
    let mixed = vec![
        (BlockPos::new(4, 72, 8), builtin::STONE),
        (BlockPos::new(6, 72, 8), builtin::OAK_LEAVES),
        (BlockPos::new(8, 72, 8), builtin::GLASS),
        (BlockPos::new(10, 72, 8), builtin::WATER),
        (BlockPos::new(11, 72, 8), builtin::WATER_LEVEL_3),
        (BlockPos::new(13, 72, 8), builtin::TORCH),
    ];
    let (quads, _culled, layers) = mesh_blocks(&registry, &mixed);
    println!(
        "stone+leaves+glass+water+flowing+torch: {quads} quads = \
         opaque {} / cutout {} / translucent {} / fluid {}",
        layers[0], layers[1], layers[2], layers[3]
    );
    println!(
        "fluid surface heights: source {:.3}, level 3 {:.3} (of one block)",
        fluid_surface_height(builtin::WATER),
        fluid_surface_height(builtin::WATER_LEVEL_3)
    );
    println!();

    println!("-- real terrain: generate + light + mesh 5x5 chunks --");
    let generator = TerrainGenerator::new(0x5a43_5232_2026_0001, TerrainConfig::default());
    let mut world = World::new();
    let mut chunks = Vec::new();
    for cx in -2..=2 {
        for cz in -2..=2 {
            let pos = ChunkPos::new(cx, cz);
            generator.generate_chunk(&mut world, &registry, pos);
            chunks.push(pos);
        }
    }
    let mut engine = LightEngine::new();
    engine.relight_chunks(&mut world, &registry, &chunks);

    let start = Instant::now();
    let mut mesher = Mesher::new();
    let (mut sections, mut quads, mut culled, mut bytes) = (0u32, 0u64, 0u64, 0usize);
    for chunk in &chunks {
        for sy in 0..16 {
            let section = chunk.section_pos(sy);
            if let Ok(snapshot) = world.build_section_snapshot(section) {
                let mesh = mesher.mesh_section(&snapshot, &registry);
                if mesh.stats.total_quads > 0 {
                    sections += 1;
                }
                quads += u64::from(mesh.stats.total_quads);
                culled += u64::from(mesh.stats.faces_culled);
                bytes += mesh.total_vertex_bytes() + mesh.total_index_bytes();
            }
        }
    }
    #[allow(clippy::cast_precision_loss)] // display only
    let mib = bytes as f64 / (1024.0 * 1024.0);
    println!(
        "{sections} non-empty sections | {quads} quads | {culled} faces culled | \
         geometry {:.2} MiB | meshed in {:?}",
        mib,
        start.elapsed()
    );
    println!(
        "that is what the GPU draws for the whole 5x5 region: \
         ~{} triangles",
        quads * 2
    );
}
