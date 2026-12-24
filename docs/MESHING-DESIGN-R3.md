# `zc-meshing` Design Note (R3)

**Status:** Step 1 design locked prior to implementation.  
**Target crate:** `crates/zc-meshing` (`zc-registry` + `zc-world` runtime deps; `zc-lighting` + `zc-terrain` dev-deps only).  
**Target hardware baseline:** Ryzen 5 3400G, integrated Vega (shared system RAM), 16 GB; portable to `wasm32`, `#![forbid(unsafe_code)]`, zero external dependencies.

---

## 1. Vertex Format & Byte Layout (R4 Contract)

`Vertex` is `#[repr(C)]`, `Copy`, **28 bytes** (4-byte aligned, zero implicit padding, 12.5% under the 32-byte budget). Every byte in `0..28` is explicitly initialized so raw byte hashes are deterministic.

| Offset | Size | Field | Rust Type | `wgpu` Attribute Mapping | Semantics |
|---:|---:|---|---|---|---|
| `0` | 12 | `position` | `[f32; 3]` | `Float32x3` (`@location(0)`) | Section-local `[0.0, 16.0]` on X, Y, Z. All `1/16` sub-block extents are exact in IEEE-754 `f32`. |
| `12` | 8 | `uv` | `[f32; 2]` | `Float32x2` (`@location(1)`) | Tile-local UVs in `[0.0, 1.0]`, `v = 0` at top of face, `v = 1` at bottom. |
| `20` | 2 | `tile_id` | `u16` | packed low 16 bits of `Uint32` (`@location(2)`) | Texture tile index (`0..=27` for builtin blocks; R4 maps to atlas layer/UV rect). |
| `22` | 1 | `face_dir` | `u8` | packed bits `16..24` of `Uint32` | `0..=5` matching `zc_world::Direction::index()` (`+Y,-Y,+Z,-Z,+X,-X`). Shader indexes a 6-entry normal/shade table instead of storing 12-byte normals. |
| `23` | 1 | `flags` | `u8` | packed bits `24..32` of `Uint32` | Low 4 bits = tint channel (`0=None, 1=Grass, 2=Foliage, 3=Water`); bit 4 (`0x10`) = emissive hint (`def.emission > 0`) for optional R4 bloom; bits `5..7` = `0`. |
| `24` | 1 | `ao` | `u8` | `Uint8x4.x` (`@location(3)`) | Per-vertex ambient occlusion level `0..=3` (`3` = unoccluded, `0` = darkest). |
| `25` | 1 | `sky_light` | `u8` | `Uint8x4.y` (`@location(3)`) | Smooth sky light `0..=255` (`level * 17`, preserving quarter-level precision). |
| `26` | 1 | `block_light` | `u8` | `Uint8x4.z` (`@location(3)`) | Smooth block light `0..=255` (`level * 17`, preserving quarter-level precision). |
| `27` | 1 | `_pad` | `u8` | `Uint8x4.w` (`@location(3)`) | Explicit zero padding (`0`) for 4-byte stride alignment. |

**Rationale:**
- **Why `28` bytes instead of `32`:** Dropping a 12-byte `[f32; 3]` normal in favor of a 1-byte `face_dir` saves 11 bytes per vertex (~12.5% less vertex RAM/bandwidth on shared-RAM Vega) while remaining 4-byte aligned for WebGPU/`wgpu` vertex buffers (which have no 2-byte `Uint16` attribute format).
- **Why `0..=255` (`17 * level`) for smooth light instead of `0..=15`:** `255 / 15 = 17` is exact, so every integer light level `L in 0..=15` maps cleanly to `L * 17` (`0 -> 0`, `15 -> 255`), while 4-cell smooth averages (`0.25`, `0.50`, `0.75` steps) remain distinct instead of stair-stepping to integers. AO, sky light, and block light remain strictly separate channels so R4 can scale sky light dynamically for day/night cycles.
- **Endianness:** Native little-endian (`x86_64`, `aarch64`, `wasm32`); `Vertex::to_le_bytes(&self) -> [u8; 28]` provides safe, endian-explicit serialization for hashing and testing.

**Winding convention:** Right-handed, Y-up (`+X` East, `+Y` Up, `+Z` South). Indices are `u32`, 2 triangles per quad, **counter-clockwise (CCW) viewed from outside the face** (`dot(cross(v1 - v0, v2 - v0), face_normal) > 0`). R4 enables backface culling (`FrontFace::Ccw`, `CullMode::Back`).

---

## 2. Face-Culling Rule Table

Let `entry_mask = dir.opposite().face_mask()` and `n_occ = neighbor_def.occludes_face(entry_mask)`.

| Block Category | Layer | Face Culling Rule (emit face `dir` iff...) | Notes |
|---|---|---|---|
| Full opaque cubes (incl. glowstone, lit lamp) | `Opaque` | `!n_occ` | Culled by adjacent opaque cubes and flush slab faces (`SlabBottom` above, `SlabTop` below). Emits toward air, glass, leaves, fluid, non-full. |
| Cutout (`oak_leaves`) | `Cutout` | `!n_occ && neighbor_id != self_id` | Leaf-to-leaf internal faces culled to avoid vertex explosion; leaf-to-air/glass/water faces emit. |
| Translucent (`glass`) | `Translucent` | `!n_occ && neighbor_id != self_id` | Glass-to-glass internal faces culled; opaque face against glass still emits. |
| Fluid (`water`, `lava`) | `Fluid` | `neighbor_id != self_id` (for `Up`); `neighbor_id != self_id && !n_occ` (for `Down` & sides) | Top face is at `14/16` when above is not same fluid, so it is recessed below `y=1` and emits unless same fluid is above. No internal faces between same-fluid cells. |
| `oak_slab_bottom` | `Opaque` | `Down`: `!n_occ`; `Up`: always (recessed at `y=0.5`); Sides: `!n_occ && n_shape != SlabBottom` | Flush `Down` culled by stone or `SlabTop` below; side culled by stone or adjacent `SlabBottom`, NOT by `SlabTop`. |
| `oak_slab_top` | `Opaque` | `Up`: `!n_occ`; `Down`: always (recessed at `y=0.5`); Sides: `!n_occ && n_shape != SlabTop` | Mirror of `oak_slab_bottom`. |
| `torch` / `lantern` (`NonFull`) | `Opaque` | Face is not flush with cell boundary, OR `!n_occ` | Inset faces never touch the neighbour and always emit (e.g. torch sides beside a stone wall). Flush faces (`torch` `Down`, `lantern` `Up`) cull against opaque-occluding neighbours. |

---

## 3. Sub-Block Geometry Extents

- **Fluid (`water`, `lava`):** `x in [0, 1]`, `z in [0, 1]`, `y in [0, h]` where `h = 1.0` if the cell above is the same fluid, else `14/16 = 0.875`. Side UVs span `v in [1.0 - h, 1.0]`.
- **`oak_slab_bottom`:** `[0, 1] × [0.0, 0.5] × [0, 1]`. Side UVs cropped to lower half `v in [0.5, 1.0]`.
- **`oak_slab_top`:** `[0, 1] × [0.5, 1.0] × [0, 1]`. Side UVs cropped to upper half `v in [0.0, 0.5]`.
- **`torch`:** `[7/16, 9/16] × [0.0, 10/16] × [7/16, 9/16]` (`2/16` wide, `10/16` tall, resting flush on floor `y = 0`).
- **`lantern`:** `[5/16, 11/16] × [8/16, 16/16] × [5/16, 11/16]` (`6/16` wide, `8/16` tall, hanging flush from ceiling `y = 1`).
- **Unknown `NonFull` fallback:** `[4/16, 12/16]^3` centred box (no flush faces).

---

## 4. Ambient Occlusion, Smooth Light & Quad Diagonal Flip

- **Occluder predicate:** A cell in the sampling plane of a face with outward direction `dir` occludes iff `cell_def.occludes_face(dir.opposite().face_mask())`.
  - Full opaque cubes occlude on all 6 faces.
  - `SlabBottom` occludes upward-facing surfaces below it (`NEG_Y`); `SlabTop` occludes downward-facing surfaces above it (`POS_Y`).
  - Leaves, glass, water, lava, air, torch, and lantern do **not** occlude (leaves counting as occluders creates harsh black artifacts under canopies).
- **Per-vertex AO (`0..=3`):** For a face-plane vertex with outer neighbour `F` and tangent neighbours `side1`, `side2`, `corner`:
  - `ao = if s1 && s2 { 0 } else { 3 - (s1 + s2 + c) }`.
- **Smooth sky & block light (`0..=255`):**
  - Sample `{F, side1, side2, corner}`, excluding any cell that satisfies `is_occluder`, and excluding `corner` whenever `s1 && s2` (prevents diagonal light leaks through solid L-corners).
  - If all 4 cells are occluding (`count == 0`), fall back to `F`'s light (`count = 1`).
  - Integer round-half-up: `((sum * 17) + (count / 2)) / count`.
  - **No self-leakage:** Full cubes, slabs (flush faces), fluids, glass, and leaves sample only outer plane `F`, never their own cell `(lx, ly, lz)`. Recessed interior faces (slab's `y = 0.5` face and inset faces of `NonFull` torch/lantern) sample from the block's own cell `(lx, ly, lz)` because the face lies inside the cell's open volume.
- **Quad diagonal flip:** For CCW corners `c0, c1, c2, c3` with AO `[a0, a1, a2, a3]`:
  - If `a0 + a2 < a1 + a3`: emit triangles `(1, 2, 3)` and `(1, 3, 0)` (diagonal `1–3`).
  - Else (`a0 + a2 >= a1 + a3`, deterministic tie rule): emit triangles `(0, 1, 2)` and `(0, 2, 3)` (diagonal `0–2`).

---

## 5. Determinism, Allocation & Brief Disagreements

- **Iteration order:** Strict YZX cell loop (`ly in 0..16`, `lz in 0..16`, `lx in 0..16`), then `Direction::ALL` (`Up, Down, South, North, East, West`), then fixed corner order `c0..c3`. Identical snapshots produce byte-identical vertex/index buffers and `SectionMesh::mesh_hash()` (64-bit FNV-1a).
- **Buffer reuse:** `Mesher` owns a reusable `SectionMesh` whose 4 `LayerMesh` buffers are cleared (`.clear()`, preserving capacity) at the start of `mesh_section`. After warm-up, repeated calls perform **zero heap allocations**.
- **No greedy meshing:** Intentionally omitted in R3 because greedy merging breaks per-vertex AO/smooth light and per-block tile variation; deferred to a measured future optimization if needed.
- **Brief notes / clarifications:**
  1. **Smooth light encoding (`0..=255` vs `0..=15`):** Storing `0..=255` (`17 * level`) preserves quarter-step smooth gradients (e.g. `13.5 -> 230` vs `14.0 -> 238`) instead of quantizing them away, while still keeping `15 -> 255` exact.
  2. **Torch/lantern side culling:** Inset box faces (`x = 7/16`, etc.) do not touch neighbouring cells, so only flush faces are culled against opaque neighbours.
  3. **Empty-section fast path:** Because `SectionSnapshot` does not expose `is_empty()`, an empty section is skipped in one tight YZX loop checking `block_id.is_air()` (zero registry/neighbour/light lookups, `stats.is_empty = true`, `stats.non_air_blocks = 0`).
