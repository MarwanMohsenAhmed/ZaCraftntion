//! Benchmark for `zc-meshing` on a 5×5 fixed-seed terrain region.
//!
//! Uses `std::time::Instant` only (zero external dependencies).

#![allow(clippy::cast_precision_loss)] // benchmark statistics math only
#![allow(clippy::items_after_statements)] // linear benchmark script
use std::time::Instant;

use zc_lighting::LightEngine;
use zc_meshing::{Mesher, Vertex};
use zc_registry::Registry;
use zc_terrain::{TerrainConfig, TerrainGenerator};
use zc_world::{ChunkPos, SectionSnapshot, World};

const R2_SEED: u64 = 0x5A43_5232_2026_0001;
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

fn main() {
    let reg = Registry::builtin();
    let gen = TerrainGenerator::new(R2_SEED, TerrainConfig::default());
    let mut world = World::new();

    let mut chunks = Vec::with_capacity(25);
    for cz in -2..=2 {
        for cx in -2..=2 {
            chunks.push(ChunkPos::new(cx, cz));
        }
    }

    let t_gen = Instant::now();
    gen.generate_region(&mut world, &reg, &chunks);
    let gen_ms = t_gen.elapsed().as_secs_f64() * 1000.0;

    let t_light = Instant::now();
    let mut lighting = LightEngine::new();
    lighting.relight_chunks(&mut world, &reg, &chunks);
    let light_ms = t_light.elapsed().as_secs_f64() * 1000.0;

    // Pre-build all 400 section snapshots so we time pure meshing cleanly.
    let mut snapshots: Vec<SectionSnapshot> = Vec::with_capacity(chunks.len() * 16);
    for &cpos in &chunks {
        for sy in 0..16_i32 {
            snapshots.push(world.build_section_snapshot(cpos.section_pos(sy)).unwrap());
        }
    }

    let mut mesher = Mesher::with_capacity([2048, 256, 64, 256]);

    // Warm-up pass + collect exact counts & deterministic region mesh hash.
    let mut opaque_quads: u64 = 0;
    let mut cutout_quads: u64 = 0;
    let mut translucent_quads: u64 = 0;
    let mut fluid_quads: u64 = 0;
    let mut non_empty_sections: u64 = 0;
    let mut region_hash: u64 = FNV_OFFSET;

    for snap in &snapshots {
        let mesh = mesher.mesh_section(snap, &reg);
        opaque_quads += u64::from(mesh.stats.opaque.quads);
        cutout_quads += u64::from(mesh.stats.cutout.quads);
        translucent_quads += u64::from(mesh.stats.translucent.quads);
        fluid_quads += u64::from(mesh.stats.fluid.quads);
        if !mesh.is_empty() {
            non_empty_sections += 1;
        }
        let sh = mesh.mesh_hash();
        for b in sh.to_le_bytes() {
            region_hash ^= u64::from(b);
            region_hash = region_hash.wrapping_mul(FNV_PRIME);
        }
    }

    // Timed passes (10 full 5x5 region passes = 4,000 section meshes).
    const ITERATIONS: usize = 10;
    let t_mesh = Instant::now();
    let mut checksum: u64 = 0;
    for _ in 0..ITERATIONS {
        for snap in &snapshots {
            let mesh = mesher.mesh_section(snap, &reg);
            checksum = checksum.wrapping_add(u64::from(mesh.stats.total_quads));
        }
    }
    let elapsed = t_mesh.elapsed();
    let total_ms = elapsed.as_secs_f64() * 1000.0;
    let ms_per_region = total_ms / ITERATIONS as f64;
    let us_per_section =
        (elapsed.as_secs_f64() * 1_000_000.0) / (ITERATIONS * snapshots.len()) as f64;
    let us_per_non_empty =
        (elapsed.as_secs_f64() * 1_000_000.0) / (ITERATIONS as u64 * non_empty_sections) as f64;

    let total_quads = opaque_quads + cutout_quads + translucent_quads + fluid_quads;
    let total_vertices = total_quads * 4;
    let total_indices = total_quads * 6;
    let vertex_bytes = total_vertices * Vertex::STRIDE as u64;
    let index_bytes = total_indices * 4;
    let vertex_mib = vertex_bytes as f64 / (1024.0 * 1024.0);
    let index_mib = index_bytes as f64 / (1024.0 * 1024.0);

    // Extrapolation to 9x9 chunks (81 chunks = 3.24x of 5x5).
    let scale_9x9 = 81.0 / 25.0;
    let est_9x9_vertex_mib = vertex_mib * scale_9x9;
    let est_9x9_index_mib = index_mib * scale_9x9;

    println!("=== zc-meshing benchmark (5x5 chunks, seed 0x{R2_SEED:016x}) ===");
    println!("Setup: terrain gen = {gen_ms:.2} ms, relight = {light_ms:.2} ms");
    println!(
        "Sections: {} total ({} non-empty, {} empty)",
        snapshots.len(),
        non_empty_sections,
        snapshots.len() as u64 - non_empty_sections
    );
    println!(
        "Quads by layer: Opaque={opaque_quads}, Cutout={cutout_quads}, Translucent={translucent_quads}, Fluid={fluid_quads}"
    );
    println!("Totals: quads={total_quads}, vertices={total_vertices}, indices={total_indices}");
    println!(
        "Vertex stride: {} bytes | Region vertex buffer: {:.3} MiB ({} bytes) | Index buffer: {:.3} MiB",
        Vertex::STRIDE,
        vertex_mib,
        vertex_bytes,
        index_mib
    );
    println!(
        "Timing ({ITERATIONS}x full region): {ms_per_region:.3} ms/region | {us_per_section:.2} us/section (all) | {us_per_non_empty:.2} us/non-empty section"
    );
    println!(
        "9x9 view-distance budget (81 chunks, extrapolated): vertex={est_9x9_vertex_mib:.3} MiB, index={est_9x9_index_mib:.3} MiB, total={:.3} MiB",
        est_9x9_vertex_mib + est_9x9_index_mib
    );
    println!("Region mesh hash (FNV-1a 64): 0x{region_hash:016x} (sink={checksum})");
}
