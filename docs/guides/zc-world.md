# Library Guide: `zc-world`

## 1. Purpose and Non-Goals

`zc-world` owns the canonical in-RAM voxel world storage for ZaCraftntion:
- Coordinate types (`BlockPos`, `ChunkPos`, `SectionPos`, `Direction`) and canonical YZX indexing.
- `ChunkSection` (16×16×16) with lazy block storage (`Option<Box<[u16; 4096]>>`), automatic empty-section collapse, logical equality, and nibble-packed sky/block light storage (`Option<Box<[u8; 2048]>>` + uniform fill values).
- `ChunkColumn` (16 sections spanning `Y = -64..=191`) with incremental `motion_blocking` and `light_blocking` heightmaps.
- `World` single-owner chunk store, deterministic dirty-section tracking, owned 18×18×18 `SectionSnapshot` builder, deterministic `world_hash()`, and memory accounting.

`zc-world` deliberately does **not** own:
- Light propagation or removal algorithms (`zc-lighting` — `zc-world` only stores light values).
- Procedural terrain generation (`zc-terrain`).
- Mesh generation, face culling, or ambient occlusion (`zc-meshing`).
- GPU buffers or rendering (`zc-render`).
- Physics, simulation ticks, or persistence/compression (`zc-physics`, `zc-sim`, `zc-save`, `zc-replay`).

## 2. Dependencies

- Internal crate dependencies: `zc-registry` (for `BlockStateId`, `Registry`, `BlockDef`, `face_mask`).
- External crate dependencies: **none** (`std` only, including tests and benchmark example).
- Platform portability: no OS, filesystem, GPU, window, or thread dependencies; `wasm32`-ready (no large stack array staging).
- Safety: `#![forbid(unsafe_code)]` is enforced directly in `src/lib.rs` as well as via workspace lints.

## 3. Concepts and Invariants

- **Coordinate system:** Y-up, right-handed, 1 unit = 1 block. Valid world height is `MIN_Y = -64` through `MAX_Y = 191` inclusive (`WORLD_HEIGHT = 256`, `SECTION_COUNT = 16`).
- **Floor division for negative coordinates:** `BlockPos::chunk_pos()`, `BlockPos::section_pos()`, and `BlockPos::local_coords()` use floor division (`div_euclid(16)`) and Euclidean remainder (`& 15`), never truncating `/` or `%`, and never overflow for any `i32` input (including `i32::MIN` and `i32::MAX`).
  - `SectionPos::y` is the zero-based section index relative to `MIN_Y`: `block.y.div_euclid(16) - (MIN_Y / 16)`. In-bounds blocks map to `section.y` in `0..16` (`y = 0` covers `-64..=-49`; `y = 4` covers `0..=15`; `y = 15` covers `176..=191`).
- **Canonical YZX indexing:**
  - `section_index(x, y, z) = (y << 8) | (z << 4) | x` — horizontal XZ slices at fixed Y are contiguous (512 bytes for blocks).
  - `column_index(x, z) = (z << 4) | x`.
  - `snapshot_index(lx, ly, lz) = ((ly + 1) * 18 + (lz + 1)) * 18 + (lx + 1)` for `lx, ly, lz in -1..=16`.
- **Nibble packing:** For `idx = section_index(x, y, z)`, byte index is `idx >> 1`. Even `idx` occupies the low nibble (`byte & 0x0F`); odd `idx` occupies the high nibble (`(byte >> 4) & 0x0F`).
- **Lazy allocation, collapse, & logical equality:**
  - `ChunkSection::blocks` allocates `Box<[u16; 4096]>` on the first non-air write and drops back to `None` when `non_air_count` reaches `0`.
  - `ChunkSection::sky_light` and `block_light` default to `None` with `uniform = 0`. Writing the current uniform value does not allocate. Calling `fill_sky_light(level)` / `fill_block_light(level)` sets `uniform = level` and drops the heap array.
  - `ChunkSection` (and transitively `ChunkColumn`) implements **logical** `PartialEq` / `Eq`: a collapsed uniform light layer compares equal to an allocated nibble array holding that same uniform value, and dead `*_uniform` fields are ignored when a nibble array is allocated.
- **Heightmap semantics:** Both `motion_blocking` and `light_blocking` store the **highest world Y coordinate** (`-64..=191`) of a matching block in that `(lx, lz)` column, or `EMPTY_HEIGHTMAP_VALUE` (`-65`) if no matching block exists.
- **Dirty section contract (for `zc-meshing` and `zc-lighting`):**
  - `World::set_block`, `set_sky_light`, and `set_block_light` mark the containing section dirty whenever the stored value changes, **plus** every loaded, in-bounds neighbor section whose 18×18×18 `SectionSnapshot` contains the edited coordinate (face, edge, and corner neighbors: 1 section for interior edits, 2 for face borders, 4 for edges, up to 8 for corners).
  - `World::fill_section_sky_light` and `World::fill_section_block_light` release any heap nibble array, skip dirtying when the section was already uniform at `level`, and otherwise mark the target section plus all loaded, in-bounds sections in its 3×3×3 neighborhood dirty (up to 27 sections).
  - Unloaded neighbor chunks, out-of-bounds section Y (`< 0` or `>= 16`), and overflowing `i32` neighbor chunk coordinates are never queued.
  - `World::insert_chunk` does not automatically mark sections dirty; callers loading pre-filled chunks call `mark_chunk_dirty(pos)` if needed.
- **Light defaults for unloaded/out-of-bounds reads and `SectionSnapshot` padding:**
  - `y > MAX_Y`: sky light = `ABOVE_WORLD_SKY_LIGHT` (`15`), block light = `0`, block = `AIR`.
  - `y < MIN_Y`: sky light = `BELOW_WORLD_SKY_LIGHT` (`0`), block light = `0`, block = `AIR`.
  - Unloaded horizontal neighbor chunk: sky light = `UNLOADED_SKY_LIGHT` (`15`), block light = `UNLOADED_BLOCK_LIGHT` (`0`), block = `AIR`.
- **Ownership & determinism:** `World` has one owner (no `Rc`/`RefCell`). `sorted_chunk_positions()`, `dirty_sections()`, `consume_dirty()`, and `world_hash()` are strictly deterministic and independent of `HashMap` bucket order or chunk insertion order. `world_hash()` hashes logical state (collapsed sections hash identically to allocated all-air/uniform sections).

## 4. Public API Reference

### Constants

```rust
pub const MIN_Y: i32 = -64;
pub const MAX_Y: i32 = 191;
pub const WORLD_HEIGHT: usize = 256;
pub const SECTION_COUNT: usize = 16;
pub const SECTION_SIZE: usize = 16;
pub const SECTION_VOLUME: usize = 4096;
pub const NIBBLE_ARRAY_LEN: usize = 2048;
pub const COLUMN_AREA: usize = 256;
pub const SNAPSHOT_SIZE: usize = 18;
pub const SNAPSHOT_VOLUME: usize = 5832;
pub const MAX_LIGHT: u8 = 15;
pub const UNLOADED_SKY_LIGHT: u8 = 15;
pub const UNLOADED_BLOCK_LIGHT: u8 = 0;
pub const ABOVE_WORLD_SKY_LIGHT: u8 = 15;
pub const BELOW_WORLD_SKY_LIGHT: u8 = 0;
pub const EMPTY_HEIGHTMAP_VALUE: i16 = -65;
```

### Indexing Functions

```rust
pub const fn section_index(x: usize, y: usize, z: usize) -> usize;
pub const fn column_index(x: usize, z: usize) -> usize;
pub const fn snapshot_index(lx: i32, ly: i32, lz: i32) -> usize;
```
- **Panics:** `section_index` panics if any coord `>= 16`; `column_index` panics if `x >= 16 || z >= 16`; `snapshot_index` panics if any coord is outside `-1..=16`.

### `Direction`

```rust
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Direction { Up, Down, South, North, East, West }

impl Direction {
    pub const ALL: [Self; 6];
    pub const fn offset(self) -> (i32, i32, i32);
    pub const fn normal(self) -> [i32; 3];
    pub const fn opposite(self) -> Self;
    pub const fn face_mask(self) -> u8;
    pub const fn index(self) -> usize;
}
```

### `BlockPos`, `ChunkPos`, `SectionPos`

```rust
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BlockPos { pub x: i32, pub y: i32, pub z: i32 }
impl BlockPos {
    pub const fn new(x: i32, y: i32, z: i32) -> Self;
    pub const fn is_in_bounds(self) -> bool;
    pub const fn offset(self, dir: Direction) -> Self;
    pub const fn checked_offset(self, dir: Direction) -> Option<Self>;
    pub const fn chunk_pos(self) -> ChunkPos;
    pub const fn section_pos(self) -> SectionPos;
    pub const fn local_coords(self) -> (usize, usize, usize);
    pub const fn from_section_local(section: SectionPos, lx: usize, ly: usize, lz: usize) -> Self;
}
impl fmt::Display for BlockPos { ... }

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChunkPos { pub x: i32, pub z: i32 }
impl ChunkPos {
    pub const fn new(x: i32, z: i32) -> Self;
    pub const fn min_block_x(self) -> i32;
    pub const fn min_block_z(self) -> i32;
    pub const fn section_pos(self, section_y: i32) -> SectionPos;
}
impl fmt::Display for ChunkPos { ... }

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SectionPos { pub x: i32, pub y: i32, pub z: i32 }
impl SectionPos {
    pub const fn new(x: i32, y: i32, z: i32) -> Self;
    pub const fn chunk_pos(self) -> ChunkPos;
    pub const fn is_in_bounds(self) -> bool;
    pub const fn min_block_pos(self) -> BlockPos;
}
impl fmt::Display for SectionPos { ... }
```
- `BlockPos::from_section_local` panics if `lx >= 16 || ly >= 16 || lz >= 16`.

### `WorldError`

```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorldError {
    OutOfHeightBounds { y: i32 },
    SectionYOutOfBounds { section_y: i32 },
    ChunkUnloaded(ChunkPos),
    UnknownBlockState(BlockStateId),
    LightLevelOutOfRange { level: u8 },
    LocalCoordOutOfBounds { x: usize, y: usize, z: usize },
}
impl fmt::Display for WorldError { ... }
impl std::error::Error for WorldError {}
```

### `ChunkSection`

```rust
#[derive(Clone, Debug)]
pub struct ChunkSection { /* private */ }
impl PartialEq for ChunkSection { /* logical equality */ }
impl Eq for ChunkSection {}

impl ChunkSection {
    pub const fn new() -> Self;
    pub const fn is_empty(&self) -> bool;
    pub const fn non_air_count(&self) -> u16;
    pub const fn has_block_storage(&self) -> bool;
    pub const fn has_sky_light_storage(&self) -> bool;
    pub const fn has_block_light_storage(&self) -> bool;
    pub const fn sky_light_uniform(&self) -> u8;
    pub const fn block_light_uniform(&self) -> u8;
    pub fn get_block(&self, x: usize, y: usize, z: usize) -> BlockStateId;
    pub fn set_block(&mut self, x: usize, y: usize, z: usize, id: BlockStateId) -> BlockStateId;
    pub fn get_sky_light(&self, x: usize, y: usize, z: usize) -> u8;
    pub fn set_sky_light(&mut self, x: usize, y: usize, z: usize, level: u8) -> Result<u8, WorldError>;
    pub fn fill_sky_light(&mut self, level: u8) -> Result<(), WorldError>;
    pub fn get_block_light(&self, x: usize, y: usize, z: usize) -> u8;
    pub fn set_block_light(&mut self, x: usize, y: usize, z: usize, level: u8) -> Result<u8, WorldError>;
    pub fn fill_block_light(&mut self, level: u8) -> Result<(), WorldError>;
    pub const fn heap_bytes(&self) -> usize;
    pub const fn memory_bytes(&self) -> usize;
}
impl Default for ChunkSection { ... }
```
- **Complexity:** All getters/setters are O(1). `get_*` and `set_block` panic on local coords `>= 16`; `set_sky_light` / `set_block_light` return `Err(LocalCoordOutOfBounds | LightLevelOutOfRange)`.

### `ChunkColumn`

```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChunkColumn { /* private */ }

impl ChunkColumn {
    pub fn new() -> Self;
    pub fn section(&self, section_y: usize) -> Option<&ChunkSection>;
    pub fn section_mut(&mut self, section_y: usize) -> Option<&mut ChunkSection>;
    pub fn sections(&self) -> &[ChunkSection; SECTION_COUNT];
    pub fn get_block(&self, lx: usize, y: i32, lz: usize) -> BlockStateId;
    pub fn set_block(&mut self, lx: usize, y: i32, lz: usize, id: BlockStateId, registry: &Registry) -> Result<BlockStateId, WorldError>;
    pub fn get_sky_light(&self, lx: usize, y: i32, lz: usize) -> u8;
    pub fn set_sky_light(&mut self, lx: usize, y: i32, lz: usize, level: u8) -> Result<u8, WorldError>;
    pub fn get_block_light(&self, lx: usize, y: i32, lz: usize) -> u8;
    pub fn set_block_light(&mut self, lx: usize, y: i32, lz: usize, level: u8) -> Result<u8, WorldError>;
    pub fn motion_blocking_height(&self, lx: usize, lz: usize) -> i16;
    pub fn light_blocking_height(&self, lx: usize, lz: usize) -> i16;
    pub const fn motion_blocking_map(&self) -> &[i16; COLUMN_AREA];
    pub const fn light_blocking_map(&self) -> &[i16; COLUMN_AREA];
    pub fn recompute_heightmaps(&mut self, registry: &Registry);
    pub fn non_empty_section_count(&self) -> usize;
    pub fn heap_bytes(&self) -> usize;
    pub fn memory_bytes(&self) -> usize;
}
impl Default for ChunkColumn { ... }
```
- `set_block` is O(1) when placing/replacing non-top blocks, and O(height) worst-case (skipping empty sections in O(1)) when removing the current top blocking block.
- `recompute_heightmaps` scans non-empty sections top-down in linear YZX memory order and exits early once all 256 columns resolve both heights.

### `SectionSnapshot`

```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectionSnapshot { /* private */ }

impl SectionSnapshot {
    pub const fn pos(&self) -> SectionPos;
    pub fn get_block(&self, lx: i32, ly: i32, lz: i32) -> BlockStateId;
    pub fn try_get_block(&self, lx: i32, ly: i32, lz: i32) -> Option<BlockStateId>;
    pub fn get_sky_light(&self, lx: i32, ly: i32, lz: i32) -> u8;
    pub fn try_get_sky_light(&self, lx: i32, ly: i32, lz: i32) -> Option<u8>;
    pub fn get_block_light(&self, lx: i32, ly: i32, lz: i32) -> u8;
    pub fn try_get_block_light(&self, lx: i32, ly: i32, lz: i32) -> Option<u8>;
    pub const fn memory_bytes(&self) -> usize;
}
```
- `get_*` panic if any coordinate is outside `-1..=16`; `try_get_*` return `None`.

### `World`

```rust
#[derive(Clone, Debug)]
pub struct World { /* private */ }

impl World {
    pub fn new() -> Self;
    pub fn insert_chunk(&mut self, pos: ChunkPos, column: ChunkColumn) -> Option<ChunkColumn>;
    pub fn remove_chunk(&mut self, pos: ChunkPos) -> Option<ChunkColumn>;
    pub fn get_chunk(&self, pos: ChunkPos) -> Option<&ChunkColumn>;
    pub fn get_chunk_mut(&mut self, pos: ChunkPos) -> Option<&mut ChunkColumn>;
    pub fn contains_chunk(&self, pos: ChunkPos) -> bool;
    pub fn loaded_chunk_count(&self) -> usize;
    pub fn sorted_chunk_positions(&self) -> Vec<ChunkPos>;
    pub fn get_block(&self, pos: BlockPos) -> BlockStateId;
    pub fn set_block(&mut self, pos: BlockPos, id: BlockStateId, registry: &Registry) -> Result<BlockStateId, WorldError>;
    pub fn get_sky_light(&self, pos: BlockPos) -> u8;
    pub fn set_sky_light(&mut self, pos: BlockPos, level: u8) -> Result<u8, WorldError>;
    pub fn get_block_light(&self, pos: BlockPos) -> u8;
    pub fn set_block_light(&mut self, pos: BlockPos, level: u8) -> Result<u8, WorldError>;
    pub fn fill_section_sky_light(&mut self, pos: SectionPos, level: u8) -> Result<(), WorldError>;
    pub fn fill_section_block_light(&mut self, pos: SectionPos, level: u8) -> Result<(), WorldError>;
    pub fn mark_section_dirty(&mut self, pos: SectionPos);
    pub fn mark_chunk_dirty(&mut self, pos: ChunkPos);
    pub fn is_section_dirty(&self, pos: SectionPos) -> bool;
    pub fn dirty_section_count(&self) -> usize;
    pub fn dirty_sections(&self) -> Vec<SectionPos>;
    pub fn consume_dirty(&mut self) -> Vec<SectionPos>;
    pub fn build_section_snapshot(&self, pos: SectionPos) -> Result<SectionSnapshot, WorldError>;
    pub fn world_hash(&self) -> u64;
    pub fn memory_bytes(&self) -> usize;
}
impl Default for World { ... }
```

### Usage Example

```rust
use zc_registry::{builtin, Registry};
use zc_world::{BlockPos, ChunkColumn, ChunkPos, SectionPos, World};

let reg = Registry::builtin();
let mut world = World::new();
world.insert_chunk(ChunkPos::new(0, 0), ChunkColumn::new());

world.set_block(BlockPos::new(4, 0, 4), builtin::GLOWSTONE, &reg).unwrap();
world.set_block_light(BlockPos::new(4, 0, 4), 15).unwrap();

// y = 0 sits on the bottom border (ly = 0) of section 4, so section 3 is also dirtied.
let dirty = world.consume_dirty();
assert_eq!(dirty, vec![SectionPos::new(0, 3, 0), SectionPos::new(0, 4, 0)]);

let snap = world.build_section_snapshot(SectionPos::new(0, 4, 0)).unwrap();
assert_eq!(snap.get_block(4, 0, 4), builtin::GLOWSTONE);
assert_eq!(snap.get_block_light(4, 0, 4), 15);
```

## 5. Data Layout and Memory

Measured and test-enforced struct sizes on `x86_64` Linux (`rustc 1.100.1`):
- `Direction`: **1 byte**
- `ChunkPos`: **8 bytes**
- `BlockPos`, `SectionPos`: **12 bytes**
- `ChunkSection`: **32 bytes** inline; heap allocations:
  - Blocks (when non-empty): **8,192 bytes** (`4096 × u16`)
  - Sky light (when non-uniform): **2,048 bytes** (`2048 × u8`)
  - Block light (when non-uniform): **2,048 bytes** (`2048 × u8`)
  - Full worst-case section: **12,320 bytes** (~12.0 KiB); empty uniform section: **32 bytes** (0 heap).
- `ChunkColumn`: **1,536 bytes** inline (16 × 32 B sections + 2 × 512 B heightmaps), heap-boxed inside `World`'s chunk map so empty hash buckets occupy 17 bytes instead of 1,544 bytes.
  - Typical terrain column (9 non-empty sections, 0 allocated light arrays in R0): ~75 KiB.
  - Full column with all 16 sections populated and both light arrays allocated: ~198 KiB.
- `SectionSnapshot`: **40 bytes** inline + **23,328 bytes** heap (`11,664 B` blocks + `5,832 B` unpacked sky light + `5,832 B` unpacked block light) = **23,368 bytes** (~22.8 KiB). Buffers are allocated directly on the heap (no 23 KiB stack staging).
- `World`: **56 bytes** inline (`HashMap<ChunkPos, Box<ChunkColumn>, BuildHasherDefault<ChunkPosHasher>>` + `BTreeSet<SectionPos>`) + hash table capacity + boxed `ChunkColumn` structs + loaded section heap bytes + dirty `BTreeSet` estimate.
- Hot-path rules: `get_block`, `get_sky_light`, and `get_block_light` perform zero heap allocations. `build_section_snapshot` performs **9 `HashMap` lookups total** (center + 8 surrounding chunks), 3 direct heap allocations, and sub-box row copies.

## 6. Errors and Edge Cases

- `World::get_block` never panics; returns `BlockStateId::AIR` for unloaded chunks or `y` outside `-64..=191`.
- `World::set_block` validates in order: `OutOfHeightBounds` → `UnknownBlockState` → `ChunkUnloaded`, without mutating blocks, heightmaps, or dirty flags on error.
- `World::set_sky_light` / `set_block_light` validate in order: `OutOfHeightBounds` → `LightLevelOutOfRange` → `ChunkUnloaded`, without mutating state on error.
- `World::fill_section_sky_light` / `fill_section_block_light` validate in order: `SectionYOutOfBounds` → `LightLevelOutOfRange` → `ChunkUnloaded`, without mutating state on error.
- `World::build_section_snapshot` returns `Err(SectionYOutOfBounds)` if `pos.y` is outside `0..16`, or `Err(ChunkUnloaded)` if the center chunk is unloaded. Unloaded or overflowing neighbor chunks are padded with documented defaults.
- Removing a chunk via `World::remove_chunk` also purges any pending dirty entries belonging to that chunk.

## 7. Testing

Integration test suite in `crates/zc-world/tests/world_tests.rs` (25 integration tests + 1 crate doc-test, all passing):
- `negative_coordinate_conversions_and_boundaries` — floor division and round-trips at `-65, -64, -49, -48, -17, -16, -15, -1, 0, 15, 16, 17, 191, 192`.
- `direction_invariants` — `ALL`, `index`, `opposite`, `offset`/`normal`, single-bit `face_mask`.
- `set_get_roundtrip_across_chunk_and_section_borders` — block read/write across negative and positive chunk/section seams.
- `unloaded_and_out_of_bounds_errors_leave_state_unchanged` — verifies all `WorldError` paths leave `world_hash()` and dirty count untouched.
- `section_collapses_when_last_block_is_removed` — verifies lazy allocation, `non_air_count`, and automatic collapse to `None`.
- `heightmaps_rise_fall_and_match_recompute` — verifies stone, glass, torch, water, slab, removal fall-through to `-65`, and exact match with `recompute_heightmaps`.
- `dirty_sections_interior_face_edge_corner_and_bounds` — verifies exact 1 / 2 / 4 / 8 dirty section sets, world Y clamping at `MIN_Y`/`MAX_Y`, and unloaded neighbor exclusion.
- `nibble_light_packing_does_not_corrupt_neighbors_and_uniform_collapses` — 4,096-cell pattern write/verify for sky and block nibbles plus uniform fill collapse.
- `snapshot_padding_matches_neighbors_and_defaults` — verifies interior, face neighbor, diagonal corner neighbor, unloaded horizontal neighbor (`sky = 15`), below `MIN_Y` (`sky = 0`), and above `MAX_Y` (`sky = 15`).
- `world_hash_is_insertion_order_independent_and_change_sensitive` — verifies insertion-order independence and sensitivity to block, sky-light, and block-light edits.
- `memory_accounting_matches_allocated_sections` — verifies `heap_bytes()` and `memory_bytes()` track allocations and collapses exactly.
- `property_full_section_pattern_and_index_bijection` — verifies `section_index`, `column_index`, and `snapshot_index` are bijections and tests full 4,096-cell block round-trip.
- `chunk_section_and_column_partial_eq_are_logical` — verifies logical equality across collapsed vs. allocated uniform layers and differing dead uniform fields.
- `extreme_i32_coordinates_do_not_overflow` — verifies `section_pos`, `local_coords`, `checked_offset`, `fill_section_sky_light`, and `build_section_snapshot` at `i32::MIN`/`i32::MAX`.
- `light_setter_error_precedence_and_noop_dirty` — verifies `LightLevelOutOfRange` precedence before `ChunkUnloaded`, no-op write dirty suppression, and 8-section corner light dirtying.
- `fill_section_light_dirty_propagation_and_noop` — verifies 27-section interior and 18-section bottom/top dirty propagation, no-op suppression, and error paths.
- `remove_chunk_insert_replace_and_manual_dirty` — verifies chunk removal dirty purging, replacement return value, and manual dirty guards.
- `snapshot_uniform_neighbor_light_errors_and_full_equivalence` — verifies error paths and exhaustive 5,832-cell equivalence between `SectionSnapshot` and `World` reads including uniform neighbor light.
- `world_hash_logical_equivalence_and_dirty_independence` — verifies collapsed vs. allocated light/block hash equivalence and dirty-set independence.
- `column_direct_errors_out_of_bounds_and_heightmap_edges` — verifies `ChunkColumn` error paths, `MIN_Y`/`MAX_Y` heightmap edges, slab occlusion, and `recompute_heightmaps` after `section_mut`.
- `display_defaults_error_trait_and_documented_type_sizes` — verifies `Display`/`Error`/`Default` impls, `SectionSnapshot::memory_bytes`, and pins exact `size_of` values.
- Four `#[should_panic]` guard tests (`section_index`, `column_index`, `snapshot_index`, `from_section_local`) + 1 crate-level doc-test in `src/lib.rs`.

### Benchmark (`crates/zc-world/examples/bench_world.rs`)

Measured in `--release` on sandbox VM (`Intel Xeon Platinum 8481C`, 2 vCPU, Linux `6.12.105+`, `rustc 1.100.1`; **not** the target Ryzen 5 3400G / Vega machine):
- Workload: 5×5 chunks (25 chunks, 225 non-empty sections, `1,882,132` bytes / `1.79 MiB` estimated memory).
- `bulk set_block`: `825,608 ops` | `31.514 ms` | `38.17 ns/op`
- `bulk get_block`: `928,000 ops` | `4.169 ms` | `4.49 ns/op`
- `build snapshot`: `225 ops` | `0.359 ms` | `1,596.12 ns/op` (~1.6 µs/section)
- `world_hash`: `1 op` | `2.386 ms` | `2,386,319.00 ns/op` (`0x103607ca93a8f7a4`)

## 8. Known Limits and Extension Points

- **Fixed vertical range (`-64..=191`):** Changing world height requires updating `MIN_Y`, `MAX_Y`, `WORLD_HEIGHT`, and `SECTION_COUNT`.
- **Chunk map hasher:** Uses a zero-dependency integer mixer (`ChunkPosHasher`) internally so chunk lookups avoid SipHash overhead while keeping all order-sensitive operations explicitly sorted.
- **No automatic light-layer collapse on individual `set_*_light`:** Removing individual lights does not scan 2,048 bytes to detect uniformity; `zc-lighting` should call `World::fill_section_sky_light(pos, level)` / `World::fill_section_block_light(pos, level)` when initializing open-sky or fully dark sections.
- **Contract for `zc-lighting` (next stage):**
  - Read `BlockDef` opacity/emission/face_occlusion via `Registry::get(world.get_block(pos))`.
  - Use `ChunkColumn::light_blocking_height(lx, lz)` to initialize sky light above the highest light-blocking block with `World::fill_section_sky_light(pos, 15)` (zero allocation for open-sky sections, automatic 3×3×3 dirtying).
  - Write propagated light via `World::set_sky_light` / `World::set_block_light` (which automatically mark border-adjacent sections dirty for `zc-meshing`).
  - Use `Direction::ALL`, `BlockPos::offset`, and `Direction::face_mask()` for 6-neighbor propagation and per-face occlusion checks (e.g. slabs).

## 9. Versioning

- **Breaking changes:** Changing `MIN_Y`/`MAX_Y`/`SECTION_COUNT`, changing `section_index` YZX layout or nibble bit order, changing `EMPTY_HEIGHTMAP_VALUE` (`-65`), changing `SectionPos::y` indexing (`0..16`), changing `UNLOADED_SKY_LIGHT`/`ABOVE_WORLD_SKY_LIGHT`/`BELOW_WORLD_SKY_LIGHT` defaults, or changing the `world_hash()` FNV-1a byte stream layout.
- **On-disk/wire formats:** None in `zc-world`. `world_hash()` is a deterministic session/replay verification checksum (64-bit FNV-1a, little-endian canonical stream); any change to its byte layout is a breaking replay-checksum change.

## R1 integration clarifications

Added after `zc-lighting` was built from this guide alone; these pin down
points the R1 report flagged as ambiguous:

- `BlockPos::checked_offset` returns `None` only on `i32` overflow. It does
  **not** check world height; callers must also check `is_in_bounds()`
  before using the result as a world position.
- `Direction` axis mapping and `Direction::ALL` order are:
  `Up (+Y), Down (-Y), South (+Z), North (-Z), East (+X), West (-X)`.
  `Direction::index()` follows the same order.
- `World::set_sky_light` / `set_block_light` (and the column/section
  equivalents) return `Ok(previous_level)` on success.
- **Unloaded-neighbour warning:** `get_sky_light` returns
  `UNLOADED_SKY_LIGHT = 15` for unloaded horizontal neighbours. That default
  exists for meshing snapshot padding. Lighting (or any propagation) code
  must gate neighbour reads on `contains_chunk`, or unloaded chunks will
  leak sky light into cave borders.
- **Bulk uniform section light fills:** Prefer `World::fill_section_sky_light`
  and `World::fill_section_block_light`, which collapse heap storage and
  automatically mark loaded 3×3×3 neighbour sections dirty. Mutating a
  section directly through `get_chunk_mut` + `ChunkSection::fill_*_light`
  still bypasses `World`'s dirty set if used as an escape hatch.
