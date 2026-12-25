# Library Guide: `zc-meshing`

## 1. Purpose and Non-Goals

`zc-meshing` converts an 18×18×18 padded [`zc_world::SectionSnapshot`] plus an immutable [`zc_registry::Registry`] into deterministic, per-[`zc_registry::RenderLayer`] culled quad geometry with per-vertex ambient occlusion and smooth sky/block lighting. It owns:
- The R4 binary vertex contract (`Vertex`, 28 bytes, `#[repr(C)]`, `Copy`).
- Per-face texture tile ID assignment (`tiles::*`, `tile_for_face`) and tint-channel tagging (`TintChannel`, `tint_for_face`) for all 124 builtin block states.
- Face culling across `Opaque`, `Cutout`, `Translucent`, and `Fluid` layers plus sub-block geometry (`SlabBottom`, `SlabTop`, fluid `14/16` surface, `torch`, `lantern`).
- Per-vertex ambient occlusion (`0..=3`), smooth sky/block lighting (`0..=255`), and quad diagonal flipping.
- Reusable output buffer management (`Mesher`, `SectionMesh`, `LayerMesh`, `MeshStats`), caller-owned buffer meshing (`Mesher::mesh_section_into`), and deterministic byte hashing (`SectionMesh::mesh_hash`).

`zc-meshing` deliberately does **not** own:
- `wgpu` device, pipelines, GPU buffers, texture atlases, shaders, or sky/post-processing (`zc-render`).
- World storage, snapshots, or dirty-section queues (`zc-world`).
- Light propagation (`zc-lighting`) or terrain generation (`zc-terrain`).
- Biome tint palettes, greedy meshing, cross-plane plant models, or animated fluid UVs (deferred to later stages).

## 2. Dependencies

- Internal runtime crate dependencies:
  - `zc-registry` — `BlockStateId`, `BlockDef`, `BlockShape`, `RenderLayer`, `Registry`, `face_mask`, `builtin::*`.
  - `zc-world` — `SectionSnapshot`, `SectionPos`, `Direction`.
- Internal dev-dependencies (tests and benchmark example only):
  - `zc-lighting` — `LightEngine` (Fixture 10 smooth-light gradient, Fixture 13, regression C3, `bench_meshing`).
  - `zc-terrain` — `TerrainGenerator`, `TerrainConfig` (Fixture 13, `bench_meshing`).
- External crate dependencies: **none** (`std` only, including tests and examples).
- Platform portability: compiles on native targets and `wasm32`; no GPU, window, DOM, filesystem, thread, or OS APIs.
- Safety & lints: `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`, clean under `cargo clippy --all-targets -- -D warnings -W clippy::pedantic`.

## 3. Concepts and Invariants

### Coordinate System & Winding Convention (R4 Contract)
- Right-handed, Y-up (`+X` East, `+Y` Up, `+Z` South), 1 unit = 1 block.
- Vertex positions are **section-local** in `[0.0, 16.0]` on each axis. `zc-render` adds the section origin `(pos.x * 16, MIN_Y + pos.y * 16, pos.z * 16)` in the vertex shader or per-draw uniform.
- Indices are `u32`, 2 triangles (6 indices) per quad, **counter-clockwise (CCW) viewed from outside the face** (`dot(cross(v1 - v0, v2 - v0), face_normal) > 0`). `zc-render` may safely enable backface culling (`FrontFace::Ccw`, `CullMode::Back`).
- Tile-local UVs are `[0.0, 1.0]` with `v = 0.0` at the top edge of the face and `v = 1.0` at the bottom edge.

### Deterministic Iteration Order
`Mesher::mesh_section` and `Mesher::mesh_section_into` iterate strictly in:
1. YZX cell order: `ly in 0..16`, then `lz in 0..16`, then `lx in 0..16`.
2. Canonical face order: `zc_world::Direction::ALL` (`Up, Down, South, North, East, West`).
3. Fixed CCW corner order `c0, c1, c2, c3` (bottom-left, bottom-right, top-right, top-left).

Identical `SectionSnapshot` inputs always produce byte-identical vertex and index buffers and identical `SectionMesh::mesh_hash()` across calls and across fresh `Mesher` instances.

### Face-Culling Rule Table
Let `entry_mask = dir.opposite().face_mask()` and `n_occ = neighbor_def.occludes_face(entry_mask)`.

| Block Category | Layer | Emit face `dir` iff... |
|---|---|---|
| Full opaque cubes (incl. glowstone, lit lamp) | `Opaque` | `!n_occ` |
| Cutout (`zc:oak_leaves`) | `Cutout` | `!n_occ && neighbor_id != block_id` (leaf-to-leaf internal faces culled; leaf-to-air/glass/water faces emit) |
| Translucent (`zc:glass`) | `Translucent` | `!n_occ && neighbor_id != block_id` (glass-to-glass culled; opaque toward glass still emits) |
| Fluid (`zc:water`, `zc:lava`) | `Fluid` | `Up`: `neighbor_id != block_id`; `Down`/sides: `neighbor_id != block_id && !n_occ` |
| `SlabBottom` (`zc:oak_slab_bottom`) | `Opaque` (or custom) | `Up`: always (recessed at `y = 0.5`); `Down`: `!n_occ`; sides: `!n_occ` and not culled by a matching `Opaque` `SlabBottom` (or identical `neighbor_id` for non-opaque slabs) |
| `SlabTop` (`zc:oak_slab_top`) | `Opaque` (or custom) | `Down`: always (recessed at `y = 0.5`); `Up`: `!n_occ`; sides: `!n_occ` and not culled by a matching `Opaque` `SlabTop` (or identical `neighbor_id` for non-opaque slabs) |
| `zc:torch`, `zc:lantern`, custom `NonFull` | registry `render_layer` (`Cutout` for torch/lantern) | Face is inset (not flush with `[0, 1]^3`), OR `!n_occ` |

### Sub-Block Geometry Extents (Block-Local `[0, 1]^3`)
- **Fluid (`water`, `lava`, flowing levels):** `[0, 1] × [0, h] × [0, 1]` where `h = 1.0` if the cell above is the same fluid kind, else `fluid_surface_height(id) = 14/16 * level / 8` (source level 8 → `0.875`, level 1 → `~0.109`). Same-kind neighbours at different levels: the taller cell emits its step side face, the shorter culls. Side UVs span `v in [1.0 - h, 1.0]`.
- **`oak_slab_bottom`:** `[0, 1] × [0.0, 0.5] × [0, 1]`, side UVs cropped to `v in [0.5, 1.0]`.
- **`oak_slab_top`:** `[0, 1] × [0.5, 1.0] × [0, 1]`, side UVs cropped to `v in [0.0, 0.5]`.
- **`torch`:** `[7/16, 9/16] × [0.0, 10/16] × [7/16, 9/16]` (`2/16` wide, `10/16` tall, `Down` face flush at `y = 0`).
- **`lantern`:** `[5/16, 11/16] × [8/16, 16/16] × [5/16, 11/16]` (`6/16` wide, `8/16` tall, `Up` face flush at `y = 1`).
- **Unknown `NonFull` fallback:** `[4/16, 12/16]^3` (no flush faces).

### Ambient Occlusion, Smooth Light & Quad Diagonal Flip
- **Occluder predicate:**
  - **Flush faces** (outer plane `F = (lx, ly, lz) + dir.offset()`): a sampled cell occludes iff `cell_def.occludes_face(dir.opposite().face_mask())`. Full opaque cubes occlude on all 6 directions; `SlabBottom` occludes upward faces below it (`NEG_Y`); `SlabTop` occludes downward faces above it (`POS_Y`); leaves, glass, water, lava, air, torch, and lantern do not occlude.
  - **Recessed horizontal faces** (`SlabBottom` `Up`, `SlabTop` `Down`, and `Fluid` `Up` when the cell above is an occluder): sampled in `(lx, ly, lz)`'s own plane with the own cell always included in smooth lighting (`base_occ = false`) and in-plane neighbors tested against `dir.face_mask()` (the half being faced *into*, so coplanar `SlabBottom` floors and `SlabTop` ceilings do not self-occlude, while adjacent `FullCube` walls or opposite-half slabs still cast AO).
- **Per-vertex AO (`0..=3`):** For each corner in the 3×3 sampling plane, let `s1`, `s2`, `c` be the two adjacent edge occluders and diagonal corner occluder:
  - `ao = if s1 && s2 { 0 } else { 3 - (s1 + s2 + c) }`.
- **Smooth sky & block light (`0..=255`):**
  - Sample `{base, s1, s2, c}` independently for sky and block light. Exclude any occluding cell, and exclude `c` whenever `s1 && s2` (blocks diagonal light leaks through solid L-corners).
  - If all 4 cells occlude (`count == 0`), fall back to `base` (`count = 1`).
  - Integer round-half-up: `((sum * 17) + (count / 2)) / count`. Because `15 * 17 == 255`, discrete light levels `0..=15` map exactly to `L * 17`, while quarter-level smooth averages remain distinct.
  - **No emitter self-leakage:** Full cubes (including glowstone, lit lamp), open-air fluids, glass, leaves, and flush slab/prop faces sample strictly from the outer plane `F`, never from `(lx, ly, lz)`. Inset `NonFull` prop faces use `(ao = 3, light_to_u8(cell_sky), light_to_u8(cell_block))`.
- **Quad diagonal flip:** Compare opposite-corner AO sums:
  - If `a0 + a2 < a1 + a3`: emit triangles `(v1, v2, v3)` and `(v1, v3, v0)` (diagonal `1–3`).
  - Otherwise (`a0 + a2 >= a1 + a3`, deterministic tie rule): emit `(v0, v1, v2)` and `(v0, v2, v3)` (diagonal `0–2`).
- **No greedy meshing:** Intentionally omitted in R3 so per-vertex AO, smooth lighting, and per-block tile variation remain exact under the 2D tile-local UV contract.

### Tile-ID Assignment Table (40 Tiles, 124 Builtin States)

| Tile ID | Constant (`zc_meshing::tiles::*`) | Builtin Block(s) & Faces | Tint Channel |
|---:|---|---|---|
| `0` | `MISSING` | Unknown custom IDs (air emits no quads) | `None` |
| `1` | `STONE` | `zc:stone` (all) | `None` |
| `2` | `DIRT` | `zc:dirt` (all), `zc:grass_block` (`Down`) | `None` |
| `3` | `GRASS_TOP` | `zc:grass_block` (`Up`) | `Grass` (`1`) |
| `4` | `GRASS_SIDE` | `zc:grass_block` (sides) | `None` |
| `5` | `SAND` | `zc:sand` (all) | `None` |
| `6` | `GRAVEL` | `zc:gravel` (all) | `None` |
| `7` | `BEDROCK` | `zc:bedrock` (all) | `None` |
| `8` | `COBBLESTONE` | `zc:cobblestone` (all) | `None` |
| `9` | `OAK_LOG_END` | `zc:oak_log` (`Up`, `Down`) | `None` |
| `10` | `OAK_LOG_SIDE` | `zc:oak_log` (sides) | `None` |
| `11` | `OAK_LEAVES` | `zc:oak_leaves` (all) | `Foliage` (`2`) |
| `12` | `OAK_PLANKS` | `zc:oak_planks`, `zc:oak_slab_bottom`, `zc:oak_slab_top` (all) | `None` |
| `13` | `GLASS` | `zc:glass` (all) | `None` |
| `14` | `WATER` | `zc:water` (all) | `Water` (`3`) |
| `15` | `LAVA` | `zc:lava` (all, `FLAG_EMISSIVE`) | `None` |
| `16` | `COAL_ORE` | `zc:coal_ore` (all) | `None` |
| `17` | `IRON_ORE` | `zc:iron_ore` (all) | `None` |
| `18` | `GOLD_ORE` | `zc:gold_ore` (all) | `None` |
| `19` | `DIAMOND_ORE` | `zc:diamond_ore` (all) | `None` |
| `20` | `TORCH_TOP` | `zc:torch` (`Up`, `FLAG_EMISSIVE`) | `None` |
| `21` | `TORCH_SIDE` | `zc:torch` (sides, `FLAG_EMISSIVE`) | `None` |
| `22` | `TORCH_BOTTOM` | `zc:torch` (`Down`, `FLAG_EMISSIVE`) | `None` |
| `23` | `LANTERN_CAP` | `zc:lantern` (`Up`, `Down`, `FLAG_EMISSIVE`) | `None` |
| `24` | `LANTERN_SIDE` | `zc:lantern` (sides, `FLAG_EMISSIVE`) | `None` |
| `25` | `GLOWSTONE` | `zc:glowstone` (all, `FLAG_EMISSIVE`) | `None` |
| `26` | `REDSTONE_LAMP_OFF` | `zc:redstone_lamp` (all) | `None` |
| `27` | `REDSTONE_LAMP_ON` | `zc:redstone_lamp_lit` (all, `FLAG_EMISSIVE`) | `None` |
| `28` | `OBSIDIAN` | `zc:obsidian` (all) | `None` |
| `29` | `REDSTONE_WIRE` | `zc:redstone_wire_0..15` (all, `FLAG_EMISSIVE` above power 0) | `None` |
| `30` | `REDSTONE_TORCH` | `zc:redstone_torch`, `zc:redstone_torch_off` (all) | `None` |
| `31` | `LEVER` | `zc:lever_off`, `zc:lever_on` (all) | `None` |
| `32` | `TNT_SIDE` | `zc:tnt`, `zc:tnt_primed` (sides) | `None` |
| `33` | `TNT_TOP` | `zc:tnt`, `zc:tnt_primed` (`Up`, `Down`) | `None` |
| `34` | `PISTON_SIDE` | piston bases, all faces except the facing face | `None` |
| `35` | `PISTON_TOP` | piston bases, facing face | `None` |
| `36` | `PISTON_HEAD` | `zc:piston_head_*` (all) | `None` |
| `37` | `COMMAND_BLOCK` | impulse command blocks (all) | `None` |
| `38` | `CHAIN_COMMAND_BLOCK` | chain command blocks (all) | `None` |
| `39` | `REPEAT_COMMAND_BLOCK` | repeating command blocks (all) | `None` |

## 4. Public API Reference

### Constants & Helpers
```rust
pub const BUILTIN_TILE_COUNT: usize = 40;
pub const LIGHT_SCALE: u8 = 17;
pub const MAX_LIGHT_U8: u8 = 255;
pub const TINT_MASK: u8 = 0x0F;
pub const FLAG_EMISSIVE: u8 = 1 << 4;

pub const FULL_CUBE_EXTENTS: BoxExtents;
pub const SLAB_BOTTOM_EXTENTS: BoxExtents;
pub const SLAB_TOP_EXTENTS: BoxExtents;
pub const FLUID_SURFACE_HEIGHT: f32 = 14.0 / 16.0;
pub const TORCH_EXTENTS: BoxExtents;
pub const WIRE_EXTENTS: BoxExtents;
pub const LEVER_EXTENTS: BoxExtents;
pub fn fluid_surface_height(id: BlockStateId) -> f32;
pub const LANTERN_EXTENTS: BoxExtents;
pub const FALLBACK_NON_FULL_EXTENTS: BoxExtents;

#[must_use] pub const fn pack_flags(tint: TintChannel, emissive: bool) -> u8;
#[must_use] pub const fn light_to_u8(level: u8) -> u8;
#[must_use] pub const fn smooth_light_u8(sum: u16, count: u8) -> u8;
#[must_use] pub const fn tile_for_face(id: BlockStateId, dir: Direction) -> u16;
#[must_use] pub const fn tint_for_face(id: BlockStateId, dir: Direction) -> TintChannel;
#[must_use] pub const fn non_full_extents(id: BlockStateId) -> BoxExtents;
```

### `TintChannel` & `Vertex`
```rust
#[repr(u8)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum TintChannel { None = 0, Grass = 1, Foliage = 2, Water = 3 }
impl TintChannel {
    #[must_use] pub const fn as_u8(self) -> u8;
    #[must_use] pub const fn from_flags(flags: u8) -> Self;
}

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Vertex {
    pub position: [f32; 3], // offset 0,  12 B
    pub uv: [f32; 2],       // offset 12,  8 B
    pub tile_id: u16,       // offset 20,  2 B
    pub face_dir: u8,       // offset 22,  1 B
    pub flags: u8,          // offset 23,  1 B
    pub ao: u8,             // offset 24,  1 B
    pub sky_light: u8,      // offset 25,  1 B
    pub block_light: u8,    // offset 26,  1 B
    pub _pad: u8,           // offset 27,  1 B
}
impl Vertex {
    pub const STRIDE: usize = 28;
    #[must_use] pub const fn tint_channel(self) -> TintChannel;
    #[must_use] pub const fn is_emissive(self) -> bool;
    #[must_use] pub fn to_le_bytes(self) -> [u8; Self::STRIDE];
}
```

### `BoxExtents`, `LayerMesh`, `LayerStats`, `MeshStats`, `SectionMesh`, `Mesher`
```rust
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BoxExtents { pub min: [f32; 3], pub max: [f32; 3] }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayerMesh { pub vertices: Vec<Vertex>, pub indices: Vec<u32> }
impl LayerMesh {
    #[must_use] pub fn with_quad_capacity(quads: usize) -> Self;
    pub fn clear(&mut self);
    pub fn shrink_to_fit(&mut self);
    #[must_use] pub fn is_empty(&self) -> bool;
    #[must_use] pub fn quad_count(&self) -> usize;
    #[must_use] pub fn vertex_bytes(&self) -> usize;
    #[must_use] pub fn index_bytes(&self) -> usize;
    #[must_use] pub fn hash_bytes(&self) -> u64;
}

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct LayerStats { pub quads: u32, pub vertices: u32, pub indices: u32 }

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MeshStats {
    pub opaque: LayerStats,
    pub cutout: LayerStats,
    pub translucent: LayerStats,
    pub fluid: LayerStats,
    pub total_quads: u32,
    pub total_vertices: u32,
    pub total_indices: u32,
    pub faces_culled: u32,
    pub non_air_blocks: u16,
    pub is_empty: bool, // Default::default().is_empty == true
}
impl Default for MeshStats { ... }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SectionMesh {
    pub pos: SectionPos,
    pub opaque: LayerMesh,
    pub cutout: LayerMesh,
    pub translucent: LayerMesh,
    pub fluid: LayerMesh,
    pub stats: MeshStats,
}
impl SectionMesh {
    #[must_use] pub fn with_capacities(quads_per_layer: [usize; 4]) -> Self;
    pub fn clear(&mut self); // clears buffers, resets pos and stats (is_empty = true)
    pub fn shrink_to_fit(&mut self);
    #[must_use] pub fn layer(&self, layer: RenderLayer) -> &LayerMesh;
    #[must_use] pub fn is_empty(&self) -> bool; // checks all 4 layers directly
    #[must_use] pub fn total_vertex_bytes(&self) -> usize;
    #[must_use] pub fn total_index_bytes(&self) -> usize;
    #[must_use] pub fn mesh_hash(&self) -> u64;
}

#[derive(Clone, Debug, Default)]
pub struct Mesher { /* private */ }
impl Mesher {
    #[must_use] pub fn new() -> Self;
    #[must_use] pub fn with_capacity(quads_per_layer: [usize; 4]) -> Self;
    pub fn mesh_section(&mut self, snapshot: &SectionSnapshot, registry: &Registry) -> &SectionMesh;
    pub fn mesh_section_into(&mut self, snapshot: &SectionSnapshot, registry: &Registry, out: &mut SectionMesh);
    #[must_use] pub fn last_mesh(&self) -> &SectionMesh;
    pub fn shrink_to_fit(&mut self);
}
```
- **Errors/Panics:** All public APIs are infallible and never panic on valid `SectionSnapshot` / `Registry` inputs.

### Usage Example
```rust
use zc_meshing::{Mesher, SectionMesh};
use zc_registry::Registry;
use zc_world::{SectionPos, World};

let registry = Registry::builtin();
let world = World::new(); // populate + relight chunks
let mut mesher = Mesher::with_capacity([2048, 256, 64, 256]);
if let Ok(snap) = world.build_section_snapshot(SectionPos::new(0, 4, 0)) {
    let mesh = mesher.mesh_section(&snap, &registry);
    if !mesh.is_empty() {
        // Upload mesh.opaque, mesh.cutout, mesh.translucent, mesh.fluid to GPU.
    }

    // Or for worker-thread streaming without cloning:
    let mut owned = SectionMesh::with_capacities([2048, 256, 64, 256]);
    mesher.mesh_section_into(&snap, &registry, &mut owned);
}
```

## 5. Data Layout and Memory

- **`Vertex` binary layout (exact, compile-time asserted):**
  - Stride: **28 bytes**, alignment: **4 bytes**, zero implicit padding, host little-endian (`x86_64`, `aarch64`, `wasm32`).
  - `wgpu` attribute layout:
    - `@location(0)` `position`: `Float32x3` at offset `0`
    - `@location(1)` `uv`: `Float32x2` at offset `12`
    - `@location(2)` `packed_meta`: `Uint32` at offset `20` (`tile_id = m & 0xFFFF`, `face_dir = (m >> 16) & 0xFF`, `flags = (m >> 24) & 0xFF`)
    - `@location(3)` `lighting`: `Uint8x4` at offset `24` (`x = ao (0..=3)`, `y = sky_light (0..=255)`, `z = block_light (0..=255)`, `w = 0`)
- **Per-quad GPU cost:** `4 × 28 = 112` vertex bytes + `6 × 4 = 24` index bytes = **136 bytes/quad**.
- **Allocation & reuse:** `Mesher` owns one `SectionMesh` whose 4 `LayerMesh` buffers are cleared (`.clear()`, preserving heap capacity) at the start of every `mesh_section` call; `mesh_section_into` similarly reuses a caller-owned `SectionMesh`. After warm-up (or via `with_capacity` / `with_capacities`), repeated calls perform **zero heap allocations**. Call `shrink_to_fit()` only if reclaiming peak memory after unusually dense sections.
- **Complexity:** O(4,096) per section; empty sections skip all registry, neighbour, AO, and light work in a tight `is_air()` scanline; buried identical solid blocks fast-skip face emission via a 6-neighbour check; emitted faces cache their 3×3 AO/light plane once per quad.

## 6. Errors and Edge Cases

- **Unknown `BlockStateId`:** If `registry.get(id)` returns `None`, the cell is skipped cleanly as air (never panics). Unknown non-air custom IDs that are registered map to `tiles::MISSING` (`0`) and `TintChannel::None`.
- **Section borders:** All border culling, AO, and smooth-light lookups read the `SectionSnapshot`'s `-1..=16` padding directly; every tangent sample for `0..=15` is guaranteed in bounds of `-1..=16`.
- **Empty vs. fully occluded sections:** Both set `stats.is_empty == true` and emit 0 quads (`SectionMesh::is_empty() == true`); `stats.non_air_blocks` distinguishes all-air (`0`) from fully occluded solid sections (`4096`).

## 7. Testing

Test suite in `crates/zc-meshing/tests/meshing_tests.rs` plus crate doc-test in `src/lib.rs` (**21 tests total: 20 integration + 1 doc-test, all passing**):
- `fixture_01_single_stone_cube_winding_and_lighting` — 6 Opaque quads, 24 verts, 36 indices, AO=3, sky=255, block=0, exact unit cube bounds, outward CCW winding verified per triangle.
- `fixture_02_two_adjacent_stone_cubes` — 10 Opaque quads, 2 internal faces culled.
- `fixture_03_solid_air_padded_solid_stone_padded_and_empty` — empty = 0 quads (`non_air_blocks = 0`), solid air-padded = 1,536 quads, solid stone-padded = 0 quads (`is_empty = true`, `faces_culled = 24,576`).
- `fixture_04_glass_culling_and_stone_interaction` — single glass = 6 Translucent, two glass = 10 Translucent, stone + glass = 6 Opaque + 5 Translucent.
- `fixture_05_leaves_culling_2x2x2_and_against_stone` — 2×2×2 leaves = 24 Cutout quads (`TintChannel::Foliage`), leaves beside stone = 6 Opaque + 5 Cutout.
- `fixture_06_water_pool_column_and_glass_interactions` — 3×1×3 pool on stone = 21 Fluid quads (9 tops at `y + 14/16`, 12 sides, 0 bottoms), 2-high column = 9 Fluid quads (full-height lower sides, lowered upper), water beside glass = 6 Fluid + 6 Translucent.
- `fixture_07_slabs_extents_uvs_and_culling` — bottom slab on stone = 5+5, top slab under stone = 5+5, stacked `SlabTop + SlabBottom` = 10, bottom slab beside stone = 5+6, cropped side UVs verified.
- `fixture_08_torch_and_lantern_extents_and_wall_culling` — exact `TORCH_EXTENTS`/`LANTERN_EXTENTS`, 6 quads in air, 5 quads when flush face meets stone even beside a stone wall.
- `fixture_09_ao_l_corner_and_diagonal_flip` — L-corner AO `[0, 2, 3, 2]` and exact flipped diagonal `1–3` indices.
- `fixture_10_smooth_light_gradient_and_no_emitter_leak` — torch near stone wall via `zc-lighting`, 5 hand-computed vertices (`221, 204, 187, 170` strictly decreasing, floor-edge `230`), sky unaffected (`255`), glowstone non-leakage (`221` = `{14,13,13,12}` avg, never `255`).
- `fixture_11_border_padding_and_negative_coordinates` — negative `SectionPos(-1, 4, -1)` half-filled section with stone vs. air/custom-light/AO padding.
- `fixture_12_determinism_and_buffer_reuse` — identical `mesh_hash()` across repeated/fresh `Mesher` calls; large-to-small reuse leaks zero stale geometry.
- `fixture_13_terrain_5x5_integration_and_sanity_bounds` — 5×5 fixed-seed terrain + relight, all 400 sections validated for index bounds, finite `[0, 16]` positions, layer sums, empty upper sections, and sane quad averages.
- `contract_builtin_tiles_and_vertex_binary_layout` — all 124 builtin states mapped cleanly and `Vertex::to_le_bytes()` byte offsets verified.
- `regression_c1_flat_slab_floor_and_ceiling_ao_and_smooth_light` — 3×3 flat `SlabBottom` floor and `SlabTop` ceiling retain `ao = 3` and smooth-light averaging across neighbor slabs, while adjacent `SlabTop` overhangs still cast AO.
- `regression_c2_empty_mesh_stats_default_clear_and_is_empty` — `MeshStats::default().is_empty`, `SectionMesh::default().is_empty()`, `with_capacities`, `last_mesh`, and `clear()` (including `pos` reset).
- `regression_c3_fluid_up_face_under_occluding_ceiling_not_pitch_black` — torch-lit water under a solid stone roof retains `ao = 3` and smooth block light instead of sampling dark inside the stone roof.
- `regression_m2_custom_non_opaque_slab_does_not_cull_opaque_slab` — custom `Translucent` `SlabBottom` beside `OAK_SLAB_BOTTOM` does not cull the opaque slab's side face, while identical translucent slabs cull each other.
- `regression_m4_mesh_section_into_matches_mesh_section_and_reuses_buffers` — `mesh_section_into` matches `mesh_section` byte-for-byte, preserves capacity across large-to-small reuse, and shrinks on `shrink_to_fit()`.
- `edge_cases_unknown_id_fallback_non_full_lava_and_light_helpers` — unregistered `BlockStateId` skipped cleanly, custom `NonFull` fallback extents + `tiles::MISSING`, `LAVA` emissive + water-vs-lava culling, and `smooth_light_u8`/`light_to_u8` boundary cases.
- Crate-level doc-test in `src/lib.rs` — exercises `Mesher::mesh_section` end-to-end.

### Benchmark (`crates/zc-meshing/examples/bench_meshing.rs`)
Measured in `--release` on sandbox VM (`Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, Linux `6.12.105+`, `rustc 1.100.1`; **not** the owner's Ryzen 5 3400G / Vega hardware; standalone build against labelled minimal test doubles of `zc-registry`, `zc-world`, `zc-lighting`, and `zc-terrain` — real workspace totals will reflect post-roast `zc-terrain` hash `0xd16282174e7ec524`):
- Workload: 5×5 chunks (400 sections: 225 non-empty, 175 empty), seed `0x5a43523220260001`.
- Quads: `Opaque=155,090`, `Cutout=517`, `Translucent=0`, `Fluid=5,140` → **160,747 quads**, **642,988 vertices**, **964,482 indices**.
- Memory (5×5): **17.170 MiB** vertex buffer (`28 B/vertex`) + **3.679 MiB** index buffer = **20.849 MiB**.
- Extrapolated 9×9 view distance (81 chunks): **55.630 MiB** vertex + **11.921 MiB** index = **67.550 MiB** total GPU geometry.
- Timing (10× full region): **27.676 ms/region** | **69.19 µs/section** (all) | **123.00 µs/non-empty section** (down from `37.165 ms/region` / `165.18 µs/non-empty` pre-fix, **−25.5%**).
- Region mesh hash (FNV-1a 64, test-double terrain): `0xc3bb73ad0709616b`.

## 8. Known Limits and Extension Points

- **No greedy meshing:** Naive culled quads only; measured interior-terrain exact-preserving greedy saves ~22% while breaking 2D atlas UVs/mipmapping (requiring `Texture2DArray` in `zc-render`). Vertex packing (28 B → 16 B) is a higher-ROI, lossless bandwidth optimization if radius 8+ demands it.
- **No cross-plane plant models:** `zc-registry` lacks a cross-plane/model descriptor; deferred to a registry/model extension.
- **No biome tinting:** `TintChannel` tags eligible faces (`Grass`, `Foliage`, `Water`), but per-column biome colours are deferred until biome data flows into `SectionSnapshot`.
- **No animated water UVs:** Flowing levels render at scaled heights (R6a); texture animation is still deferred.
- **What `zc-render` (R4) may rely on:**
  - Exact 28-byte `#[repr(C)]` `Vertex` layout and 4-byte alignment.
  - Strictly CCW outward winding (safe for backface culling).
  - Pre-separated `Opaque`, `Cutout`, `Translucent`, and `Fluid` buffers per section.
  - Section-local `[0.0, 16.0]` positions and tile-local `[0.0, 1.0]` UVs.
  - Separate `ao` (`0..=3`), `sky_light` (`0..=255`), and `block_light` (`0..=255`) channels so shaders can independently scale sky light for day/night cycles.

## 9. Versioning

- **Breaking changes:** Changing `Vertex` field order/types/offsets/stride, changing `Direction::index()` mapping in `face_dir`, changing `TintChannel`/`FLAG_EMISSIVE` bit positions, changing `LIGHT_SCALE` (`17`), changing CCW winding convention, renumbering `tiles::*` constants, or changing the `SectionMesh::mesh_hash()` FNV-1a byte stream.
- **On-disk/wire formats:** None defined by `zc-meshing` (`SectionMesh` is transient GPU-upload geometry rebuilt from `SectionSnapshot`s).
