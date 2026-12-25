# Library Guide: `zc-terrain`

## 1. Purpose and Non-Goals

`zc-terrain` owns deterministic, pure-function procedural voxel terrain generation for ZaCraftntion:
- Self-contained 2D and 3D gradient noise (`f64`, zero transcendentals) and SplitMix64 coordinate hashing.
- Continental/hills/ridge heightfield and 5-biome classification (`Ocean`, `Plains`, `Forest`, `Desert`, `RockyHills`) using the original 25 terrain states of the 124-state `zc-registry` builtin palette.
- Column layering (bedrock floor + roughness, stone body, underground gravel pockets, biome-appropriate surface/subsoil with coastal beaches, water fill to sea level, localized open-air deep lava pools).
- Pure world-space 3D dual-mode cave carving (spaghetti tunnels + vaulted deep caverns) evaluated on a world-aligned `4×4×4` trilinear sliding slab with bedrock, mountain, and ocean-floor guards.
- Border-seamless ore veins (`coal`, `iron`, `gold`, `diamond`) and oak trees via neighbourhood lattice evaluation.
- Deterministic spawn-column search (`TerrainGenerator::find_spawn`) and offline `ChunkColumn` generation (`TerrainGenerator::generate_column`) for worker-thread chunk streaming.

`zc-terrain` deliberately does **not** own:
- Sky or block light propagation (`zc-lighting` — callers invoke `LightEngine::relight_chunks` after generation).
- Chunk storage, heightmap storage, or snapshots (`zc-world`).
- Block definitions (`zc-registry`).
- Meshing, rendering, physics, structures/villages, rivers, or chunk streaming schedulers (`zc-meshing`, `zc-render`, `zc-physics`, `zc-game`).

## 2. Dependencies

- Internal crate dependencies:
  - `zc-registry` — `builtin::*` block state IDs, `BlockStateId`, `Registry`.
  - `zc-world` — `World`, `ChunkColumn`, `ChunkSection`, `BlockPos`, `ChunkPos`, world constants (`MIN_Y`, `MAX_Y`, `SECTION_SIZE`, `COLUMN_AREA`).
- Dev-dependencies:
  - `zc-lighting` — used solely by one integration test (`fixture_07_caves_guards_and_lighting_integration`) to verify deep cave sky light `0` and open surface sky light `15`.
- External crate dependencies: **none** (`std` only, including tests and benchmark example).
- Platform portability: no window, GPU, DOM, filesystem, thread, or OS APIs; compiles on native targets and `wasm32`.
- Safety & lints: `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]` (enforced directly in `src/lib.rs`), clean under `cargo clippy --all-targets -- -D warnings -W clippy::pedantic`.

## 3. Concepts and Invariants

- **Pure world-space functions:** Every height, biome, cave, bedrock, ore vein, and tree placement decision is a pure function of `(seed, config, world_x, world_y, world_z)`. No per-chunk sequential RNG stream, `HashMap` iteration order, wall clock, or thread scheduling affects output.
- **Single-chunk equals region:** Generating any chunk `P` alone (via `generate_column` or `generate_chunk`) produces byte-identical blocks and heightmaps to generating `P` inside any larger region in any order. Border-spanning features (ore veins and oak canopies) are evaluated from deterministic lattice cells in the neighbourhood around `P` and clipped to `P`'s bounds; 3D caves and underground gravel use a world-aligned `4×4×4` lattice whose boundary vertices are shared identically across adjacent chunks.
- **Cross-platform determinism:** Zero transcendental math functions (`sin`, `cos`, `exp`, `powf`, `sqrt`) are called anywhere in `zc-terrain`. Floating-point operations are limited to IEEE-754 binary64 `+`, `-`, `*`, `/`, `floor` (no FMA `mul_add`) and compile-time constants `std::f64::consts::{FRAC_1_SQRT_2, SQRT_2}`. Integer hashes use SplitMix64 with explicit wrapping arithmetic (`wrapping_add`, `wrapping_mul`).
- **Coordinate overflow safety:** Chunk origins are computed in `i64` (`i64::from(pos.x) * 16 + lx`), avoiding `i32` overflow at extreme `ChunkPos` values near `i32::MIN`/`i32::MAX`. Because `|wx| <= 3.44e10 < 2^53`, `wx as f64` is exact.
- **Bedrock, water, lava, cave, and gravity invariants:**
  - `y == MIN_Y` (`-64`) is always `builtin::BEDROCK` and never carved by caves.
  - `builtin::WATER` fills air strictly for `surface_y < y <= sea_level` and never appears above `sea_level`. `base_height < sea_level` is honored honestly (flooded waterworlds).
  - `builtin::LAVA` appears only inside carved deep cave basins at `y ∈ -55..=-53` (`CAVE_MIN_Y..=LAVA_MAX_Y`, max depth 3 blocks) and **only when open cave air sits directly above (`y = -52`)**, guaranteeing zero buried lava under solid stone and walkable deep caves alongside lava pools.
  - Dual-mode caves combine spaghetti tunnels (damped above `y = 48` so mountains are not hollowed out) with vaulted deep caverns (`y ∈ -54..-12`). Caves never carve `y <= -56`, never carve `BEDROCK`, and never expose ocean/lake water to cave air or lava (minimum 5-block solid cap under ocean floors and coastal halo guard).
  - Gravity blocks (`SAND`, `GRAVEL`) are stabilized against cave cavities so zero floating sand or gravel spawns above air or lava.
  - Coastal land (`h <= sea_level + 2` bordering ocean) forms sandy beaches; inland `Plains`/`Forest` never spawn stray sand, and `RockyHills` never borders `Ocean` directly.
  - Ores replace subterranean `builtin::STONE` (`y < surface_y`) after cave carving, so ores never float in caves, air, or water. `DIAMOND_ORE` appears strictly in the deep band `y ∈ -58..=-16`.
  - Oak trees spawn only on `GRASS_BLOCK`/`DIRT` above `sea_level + 1` in `Forest` and `Plains` (zero in `Desert`, `Ocean`, `RockyHills`). Leaves replace `AIR` only; logs replace `AIR` or `OAK_LEAVES`.
- **Caller contract:**
  - `generate_column` builds a `ChunkColumn` offline and calls `column.recompute_heightmaps(registry)` without requiring `&mut World` (safe to run in parallel on worker threads).
  - `generate_chunk` calls `generate_column`, inserts the column via `world.insert_chunk(pos, column)` (replacing any existing column at `pos`), and marks all 16 sections dirty via `world.mark_chunk_dirty(pos)`.
  - `zc-terrain` does **not** run lighting. Callers must call `LightEngine::relight_chunks` on newly generated chunks (and include loaded border neighbours when cross-chunk light seams matter).
  - `registry` must contain the 25 terrain `zc_registry::builtin::*` block states this generator emits (ids 0..=24) (e.g. `Registry::builtin()` or a superset).

## 4. Public API Reference

### `Biome`

```rust
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Biome {
    Ocean,
    Plains,
    Forest,
    Desert,
    RockyHills,
}

impl Biome {
    #[must_use]
    pub const fn ascii_char(self) -> char;
}
impl fmt::Display for Biome { ... }
```
- `ascii_char`: returns `'~'` (`Ocean`), `'.'` (`Plains`), `'T'` (`Forest`), `'D'` (`Desert`), `'^'` (`RockyHills`). Never panics.

### `TerrainConfig`

```rust
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct TerrainConfig {
    pub sea_level: i32,           // default: 63,     clamped: -32..=140
    pub base_height: i32,         // default: 68,     clamped: -24..=150
    pub height_amplitude: f64,    // default: 30.0,   clamped: 0.0..=64.0
    pub cave_threshold: f64,      // default: 0.0085, clamped: 0.0..=0.25
    pub tree_density_scale: f64,  // default: 1.0,    clamped: 0.0..=4.0
    pub ore_abundance_scale: f64, // default: 1.0,    clamped: 0.0..=4.0
}

impl Default for TerrainConfig { ... }

impl TerrainConfig {
    pub const MIN_SEA_LEVEL: i32 = -32;
    pub const MAX_SEA_LEVEL: i32 = 140;
    pub const MIN_BASE_HEIGHT: i32 = -24;
    pub const MAX_BASE_HEIGHT: i32 = 150;
    pub const MIN_HEIGHT_AMPLITUDE: f64 = 0.0;
    pub const MAX_HEIGHT_AMPLITUDE: f64 = 64.0;
    pub const MIN_CAVE_THRESHOLD: f64 = 0.0;
    pub const MAX_CAVE_THRESHOLD: f64 = 0.25;
    pub const MIN_TREE_DENSITY_SCALE: f64 = 0.0;
    pub const MAX_TREE_DENSITY_SCALE: f64 = 4.0;
    pub const MIN_ORE_ABUNDANCE_SCALE: f64 = 0.0;
    pub const MAX_ORE_ABUNDANCE_SCALE: f64 = 4.0;

    #[must_use]
    pub fn sanitized(self) -> Self;
}
```
- `sanitized`: clamps all fields to documented bounds; replaces non-finite floats (`NaN`, `±inf`) with their defaults. Never panics.

### `TerrainStats`

```rust
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct TerrainStats {
    pub chunks_generated: u64,
    pub blocks_placed: u64,
    pub surface_blocks: u64,
    pub stone_blocks: u64,
    pub water_blocks: u64,
    pub lava_blocks: u64,
    pub carved_cave_air: u64,
    pub coal_ore_blocks: u64,
    pub iron_ore_blocks: u64,
    pub gold_ore_blocks: u64,
    pub diamond_ore_blocks: u64,
    pub trees_placed: u64,
    pub tree_blocks: u64,
}

impl TerrainStats {
    pub fn merge(&mut self, other: Self);
}
```
- `blocks_placed` equals the exact sum of all non-air block category fields (`surface_blocks + stone_blocks + water_blocks + lava_blocks + coal_ore_blocks + iron_ore_blocks + gold_ore_blocks + diamond_ore_blocks + tree_blocks`).
- `trees_placed` counts oak trees whose trunk origin `(x, z)` lies inside the generated chunk(s).

### `TerrainGenerator`

```rust
#[derive(Clone, Debug, PartialEq)]
pub struct TerrainGenerator { /* private */ }

impl TerrainGenerator {
    #[must_use]
    pub fn new(seed: u64, config: TerrainConfig) -> Self;
    #[must_use]
    pub const fn seed(&self) -> u64;
    #[must_use]
    pub const fn config(&self) -> TerrainConfig;
    #[must_use]
    pub fn height_at(&self, x: i32, z: i32) -> i32;
    #[must_use]
    pub fn biome_at(&self, x: i32, z: i32) -> Biome;
    #[must_use]
    pub fn find_spawn(&self) -> BlockPos;
    #[must_use]
    pub fn generate_column(
        &self,
        registry: &Registry,
        pos: ChunkPos,
    ) -> (ChunkColumn, TerrainStats);
    pub fn generate_chunk(
        &self,
        world: &mut World,
        registry: &Registry,
        pos: ChunkPos,
    ) -> TerrainStats;
    pub fn generate_region(
        &self,
        world: &mut World,
        registry: &Registry,
        chunks: &[ChunkPos],
    ) -> TerrainStats;
}
```
- `new`: O(1), zero heap allocations, sanitizes `config`. Never panics.
- `height_at` / `biome_at`: O(1) pure 2D noise queries (surface height before trees/cave mouths). Never panics.
- `find_spawn`: deterministic outward spiral search from `(0, 0)` returning the air `BlockPos` directly above a solid, dry, gentle-slope surface with no cave mouth and no overhanging tree canopy (falls back to `(0, sea_level + 1, 0)` in all-water worlds). Never panics.
- `generate_column`: O(column volume), builds a `ChunkColumn` offline and recomputes its heightmaps without touching any `World`. Ideal for background worker threads. Never panics on any `ChunkPos`.
- `generate_chunk`: calls `generate_column`, inserts (replacing any existing column at `pos`), and marks `pos` dirty. Never panics on any `ChunkPos`.
- `generate_region`: sorts and deduplicates `chunks` into canonical order, then calls `generate_chunk` for each unique position and merges stats. Result is strictly independent of slice order.

### Usage Example

```rust
use zc_registry::Registry;
use zc_terrain::{TerrainConfig, TerrainGenerator};
use zc_world::{ChunkPos, World};

let registry = Registry::builtin();
let gen = TerrainGenerator::new(0x5A43_5232_2026_0001, TerrainConfig::default());
let spawn = gen.find_spawn();

let mut world = World::new();
let chunks = [ChunkPos::new(0, 0), ChunkPos::new(1, 0)];
let stats = gen.generate_region(&mut world, &registry, &chunks);
assert_eq!(stats.chunks_generated, 2);

// Offline generation for background chunk streaming:
let (column, col_stats) = gen.generate_column(&registry, ChunkPos::new(2, 0));
assert_eq!(col_stats.chunks_generated, 1);
world.insert_chunk(ChunkPos::new(2, 0), column);
world.mark_chunk_dirty(ChunkPos::new(2, 0));
// Next step in engine: lighting.relight_chunks(&mut world, &registry, &chunks);
```

## 5. Data Layout and Memory

- `Biome`: **1 byte** (`Copy`).
- `TerrainConfig`: **40 bytes** (`Copy`, 0 heap).
- `TerrainStats`: **104 bytes** (`Copy`, 0 heap).
- `TerrainGenerator`: **48 bytes** (`Clone`, `PartialEq`, 0 heap; holds only `seed: u64` + `config: TerrainConfig`).
- **Allocation behaviour:**
  - `height_at`, `biome_at`, and `find_spawn` perform **zero heap allocations**.
  - `generate_column` / `generate_chunk` uses fixed-size stack buffers (`20×20` padded height/biome halo, `5×5×2` sliding 3D noise slab) and allocates only the `zc-world` `ChunkColumn` sections that receive non-air blocks (upper air sections above `max(surface_y, sea_level)` and trees remain `None`, costing 0 heap bytes).
  - `generate_region` allocates one temporary `Vec<ChunkPos>` to sort/dedup the input slice.
- **Hot-path rule:** Prefer `generate_column` (off-thread) or `generate_chunk` / `generate_region` over calling `World::set_block` per block; offline `ChunkSection::set_block` + single `recompute_heightmaps` avoids per-block `HashMap` lookups and heightmap rescans.

## 6. Errors and Edge Cases

- All public APIs are infallible; no `Result` is returned and no input triggers a panic.
- **Invalid config values:** Out-of-range integers are clamped; `NaN` and `±inf` floats revert to `TerrainConfig::default()` values.
- **Extreme coordinates:** `ChunkPos` near `i32::MIN` / `i32::MAX` (e.g. `±1_000_000`, `i32::MAX`, `i32::MIN`) never overflow-panic in debug or release builds.
- **Replacing existing chunks:** `generate_chunk` replaces any previously loaded `ChunkColumn` at `pos` and marks all 16 sections dirty. If neighbouring chunks were already meshed or lit, callers should relight and remesh border neighbours.
- **Duplicate positions in `generate_region`:** Deduplicated before generation so each unique chunk is generated once.

## 7. Testing

Test suite in `crates/zc-terrain/tests/terrain_tests.rs` plus crate doc-test (**22 tests total: 21 integration + 1 doc-test, all passing**):
- `fixture_01_determinism_order_and_seed` — 5×5 chunks in forward vs. reverse order yield identical `world_hash()` and `TerrainStats`; different seed yields different hash.
- `fixture_02_chunk_alone_equals_region` — chunk `(2, -3)` and `(-4, -2)` generated alone vs. inside a 7×7 reverse-order region across two seeds produce byte-identical blocks and heightmaps.
- `fixture_03_height_continuity_and_distribution` — 16×16-chunk sample checks `|Δh| <= 8` cap, `|Δh| > 3` fraction `<= 1%`, min/mean/max heights, and ocean share.
- `fixture_04_layers_water_and_lava` — bedrock at `y = -64`, water strictly `surface_y < y <= sea_level`, lava strictly below `y = -45`, surface blocks match biome.
- `fixture_05_biomes_and_tree_density` — 32×32-chunk pure biome sample verifies all 5 biomes `>= 5%` share; desert chunks have sand surface and 0 trees; forest tree density exceeds plains by `> 4×`.
- `fixture_06_ores_depth_ordering_and_bounds` — 16×16-chunk sample verifies all 4 ores `> 0`, `coal > iron > gold > diamond`, diamond strictly `< y = 0`, and ores below surface.
- `fixture_07_caves_guards_and_lighting_integration` — verifies cave air fraction within bounds, no bedrock carving, small surface-opening fraction, solid ocean floor cap, and `zc-lighting` integration (deep cave sky light `0`, open surface sky light `15`).
- `fixture_08_trees_structure_and_guards` — complete oak trunks (`4..=6`) with leaf canopies, none in water/desert/rocky hills, leaves never replace terrain.
- `fixture_09_spawn_helper` — deterministic, above sea level, solid dry ground, open air at feet and head across 5 seeds.
- `fixture_10_extreme_coordinates_no_panic` — `±1_000_000`, `i32::MAX / 2`, `i32::MAX`, `i32::MIN` generate cleanly with valid bedrock and heightmaps.
- `contract_config_sanitization_dirty_and_replace` — config clamping/NaN fallback, 16 dirty sections marked, clean replacement semantics.
- `regression_c1_zero_buried_lava_and_capped_depth` — verifies zero buried lava columns, lava capped at `y <= -52` with max depth 3, and walkable cave air in `y = -55..=-52`.
- `regression_c2_dual_mode_caves_caverns_and_mountain_damping` — verifies deep cavern volume (`>= 10%`), vaulted cavern headroom (`height >= 6`), and mountain damping (`y >= 72` carved `<= 8%`).
- `regression_m1_zero_floating_sand_and_gravel` — verifies zero `SAND` or `GRAVEL` blocks directly above `AIR` or `LAVA`.
- `regression_m2_no_water_adjacent_caves_at_max_amplitude` — verifies zero `WATER` blocks 6-connected to cave air or lava in both default config and extreme `height_amplitude = 64.0, sea_level = 90`.
- `regression_m3_ore_border_seam_and_deep_diamond_band` — verifies `DIAMOND_ORE` strictly in `y ∈ -58..=-16` and exercises chunk-border ore veins.
- `regression_m4_coastal_beaches_and_elevated_rocky_hills` — verifies `>= 70%` coastal sand beaches, zero inland `SAND` in `Plains`/`Forest`, and zero `RockyHills` touching `Ocean`.
- `regression_m5_base_height_below_sea_level_honored` — verifies waterworld configs (`base_height < sea_level`) actually flood and `find_spawn()` falls back cleanly.
- `regression_m6_generate_column_offline_and_stats_exactness` — verifies `generate_column` matches `generate_chunk` byte-for-byte, `blocks_placed` equals the exact sum of categories, and zero-scale configs disable features cleanly.
- `regression_m7_stronger_chunk_alone_equals_region_matrix` — verifies `generate_column`, `generate_chunk`, and reverse-order `generate_region` produce byte-identical chunks across origin/quadrant seams, negative/positive borders, extreme coords (`100_000, -100_000`), and high-density configs.
- `regression_m8_documented_type_sizes_and_equality` — pins documented `size_of` values (`1 / 40 / 104 / 48` bytes) and `TerrainGenerator: PartialEq`.

### Benchmark (`crates/zc-terrain/examples/bench_terrain.rs`)

Measured in `--release` on sandbox VM (`Intel Xeon Platinum 8481C`, 2 vCPU, Linux `6.12.105+`, `rustc 1.100.1`; **not** the target Ryzen 5 3400G / Vega machine), fixed seed `0x5a43523220260001`:
- `5×5` (25 chunks): `22.009 ms` (`0.880 ms/chunk`), `1,922,632` bytes (`1.83 MiB`).
  - `terrain_blocks_hash`: `0xd16282174e7ec524`
  - `world_hash()` (test-double `zc-world` layout): `0x185bc9358b046724`
- `9×9` (81 chunks): `72.375 ms` (`0.894 ms/chunk`), `6,161,992` bytes (`5.88 MiB`).
- `16×16` (256 chunks): `226.719 ms` (`0.886 ms/chunk`).
  - Heights: `min=44, mean=63.97, max=99, below_sea=27.83%`, `max |Δh|=3` (`0.0000%` `|Δh|>3`).
  - Biomes: `Ocean 27.8%, Plains 23.1%, Forest 24.6%, Desert 17.4%, RockyHills 7.1%`.
  - Caves & Lava: `carved_air=958,614` (`11.60%`), `lava=7,666` (`29.95/chunk`, `0%` buried).
  - Ores: `coal 58.10/chunk`, `iron 32.02/chunk`, `gold 7.00/chunk`, `diamond 2.82/chunk`.
  - Trees: `279` trunks (`1.09/chunk`), `15,799` tree blocks.

## 8. Known Limits and Extension Points

- **Palette limits:** Restricted to the original 25 terrain states of the 124-state builtin `zc-registry` palette; no snow/ice tundras, sandstone under desert sand, terracotta/badlands, birch/spruce trees, tall grass, flowers, clay, cactus, or deepslate.
- **No structures or rivers:** Villages, dungeons, mineshafts, and carved river channels are intentionally out of scope.
- **Parallel chunk streaming:** `TerrainGenerator` is `Clone`, `Send`, `Sync`, and pure (zero interior mutability). Callers in `zc-game` can invoke `generate_column(&registry, pos)` on worker threads in parallel and insert the returned `ChunkColumn` on the main thread.
- **Contracts for downstream stages:**
  - **`zc-meshing`:** `generate_chunk` leaves heightmaps valid and all 16 sections marked dirty; consume dirty sections after `LightEngine::relight_chunks` finishes.
  - **`zc-game`:** Call `find_spawn()` to pick initial player spawn, `generate_region()` (or parallel `generate_column()`) for initial spawn chunks, then `LightEngine::relight_chunks()` before initial meshing.

## 9. Versioning

- **Breaking changes:** Changing noise math, gradient tables, salt constants, lattice cell sizes, ore/tree/cave formulas, or `TerrainConfig` default values alters generated terrain for a given seed (breaks replay/world-seed reproducibility). Changing public signatures or removing `Biome` variants is a semver-breaking API change.
- **On-disk/wire formats:** None defined by `zc-terrain`.
