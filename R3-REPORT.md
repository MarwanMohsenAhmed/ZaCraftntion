# ZaCraftntion R3 Report — `zc-meshing`

## 1. What Was Built

- **Design Note:** `docs/MESHING-DESIGN-R3.md` (Step 1 — vertex layout, culling table, AO/smooth-light math, diagonal flip rule, sub-block geometry, allocation/determinism guarantees).
- **Library (`crates/zc-meshing`):**
  - `src/vertex.rs` — 28-byte `#[repr(C)]`, `Copy` `Vertex` with compile-time size/alignment/offset assertions, `TintChannel`, `FLAG_EMISSIVE`, `light_to_u8`, `smooth_light_u8`, and safe `to_le_bytes()`.
  - `src/tiles.rs` — 28 builtin texture tile constants (`0..=27`) and per-face `tile_for_face` / `tint_for_face` mapping all 25 builtin block states.
  - `src/mesh.rs` — `LayerMesh`, `LayerStats`, `MeshStats`, `SectionMesh` with deterministic 64-bit FNV-1a `mesh_hash()`.
  - `src/mesher.rs` — plain `const` CCW face table, culling rules for all 4 render layers + slabs + fluids + `NonFull` props, per-vertex AO (`0..=3`), smooth sky/block light (`0..=255`), quad diagonal flip, and reusable `Mesher`.
- **Tests (`crates/zc-meshing/tests/meshing_tests.rs`):** 14 integration tests covering all 13 required exact-count fixtures plus a builtin-tile & vertex-byte contract test.
- **Benchmark (`crates/zc-meshing/examples/bench_meshing.rs`):** `std::time::Instant`-only benchmark over a 5×5 fixed-seed terrain region with 9×9 view-distance memory extrapolation.
- **Guide (`docs/guides/zc-meshing.md`):** Complete 9-section contract guide for `zc-render` (R4).
- **Test Doubles (discarded on integration):** Clearly labelled minimal scaffolding crates in `crates/zc-registry`, `crates/zc-world`, `crates/zc-lighting`, and `crates/zc-terrain` matching the documented guide APIs only.

## 2. Design Decisions & Deviations

- **28-byte `Vertex` (under the 32-byte target):** Replaces a 12-byte `[f32; 3]` normal with a 1-byte `face_dir` index (`0..=5`) plus a 1-byte `flags` field (`TintChannel` in bits `0..4`, `FLAG_EMISSIVE` in bit `4`) and 1 explicit `_pad = 0` byte for 4-byte WebGPU/`wgpu` alignment. Saves 12.5% vertex RAM/bandwidth on shared-RAM integrated Vega.
- **Smooth light encoded as `0..=255` (`17 * level`) instead of `0..=15`:** `15 * 17 == 255` is exact, so discrete levels remain exact while 4-cell smooth averages (`0.25`, `0.50`, `0.75`) retain quarter-step smoothness rather than stair-stepping to integers.
- **Inset `NonFull` face culling:** For `torch` (`[7/16, 9/16] × [0, 10/16] × [7/16, 9/16]`) and `lantern` (`[5/16, 11/16] × [8/16, 16/16] × [5/16, 11/16]`), only faces flush with the `[0, 1]^3` cell boundary (`torch` `Down`, `lantern` `Up`) cull against opaque neighbours; inset faces always emit so a torch next to a stone wall never loses its side faces.
- **Fixture 10 glowstone check refinement:** Initial hand expectation assumed `14 * 17 = 238` on glowstone faces; running the test produced `221` (`13.0 * 17`), which revealed the test expectation — not the mesher — had missed that `side1`, `side2`, and `corner` lie at Manhattan distances 2, 2, and 3 (`{14, 13, 13, 12}` -> average `13.0` -> `221`). The test expectation was updated with the exact 4-cell derivation.

## 3. Acceptance Gate & Test Inventory

All four acceptance commands passed with **zero warnings** (`unsafe_code = "forbid"`, `missing_docs` clean):
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run --release -p zc-meshing --example bench_meshing
```

**Test inventory (14 passed, 0 failed):**
1. `fixture_01_single_stone_cube_winding_and_lighting` (6 Opaque quads, 24 verts, 36 indices, outward CCW dot > 0)
2. `fixture_02_two_adjacent_stone_cubes` (10 Opaque quads, 2 culled)
3. `fixture_03_solid_air_padded_solid_stone_padded_and_empty` (0 empty, 1,536 air-padded, 0 stone-padded)
4. `fixture_04_glass_culling_and_stone_interaction` (6 glass, 10 two-glass, 6 Opaque + 5 Translucent)
5. `fixture_05_leaves_culling_2x2x2_and_against_stone` (24 Cutout for 2×2×2, 6 Opaque + 5 Cutout)
6. `fixture_06_water_pool_column_and_glass_interactions` (21 pool at `14/16`, 9 two-high column, 6+6 beside glass)
7. `fixture_07_slabs_extents_uvs_and_culling` (5+5 bottom on stone, 5+5 top under stone, 10 stacked, 5+6 beside stone)
8. `fixture_08_torch_and_lantern_extents_and_wall_culling` (6 in air, 5 flush-culled even beside stone wall)
9. `fixture_09_ao_l_corner_and_diagonal_flip` (AO `[0, 2, 3, 2]`, flipped diagonal `1–3`)
10. `fixture_10_smooth_light_gradient_and_no_emitter_leak` (5 hand-computed wall vertices `221, 204, 187, 170, 230`, sky `255`, glowstone `221`)
11. `fixture_11_border_padding_and_negative_coordinates` (`SectionPos(-1, 4, -1)` stone vs. air/light/AO padding)
12. `fixture_12_determinism_and_buffer_reuse` (identical `mesh_hash()`, zero stale-buffer leakage)
13. `fixture_13_terrain_5x5_integration_and_sanity_bounds` (400 sections validated, finite `[0, 16]` coords, valid indices)
14. `contract_builtin_tiles_and_vertex_binary_layout` (all 25 builtins mapped, 28-byte LE layout verified)

## 4. Benchmark & Terrain Totals

**Provenance:** Sandbox VM (`Intel Xeon Platinum 8481C`, 2 vCPU, Linux `6.12.105+`, `rustc 1.100.1`) — **not** the owner's Ryzen 5 3400G / integrated Vega machine. Uses test-double `zc-terrain` and `zc-lighting`, so terrain quad totals and region mesh hash will update on integration with the real R1/R2 crates.

```text
=== zc-meshing benchmark (5x5 chunks, seed 0x5a43523220260001) ===
Setup: terrain gen = 7.94 ms, relight = 56.44 ms
Sections: 400 total (225 non-empty, 175 empty)
Quads by layer: Opaque=93470, Cutout=2525, Translucent=0, Fluid=3194
Totals: quads=99189, vertices=396756, indices=595134
Vertex stride: 28 bytes | Region vertex buffer: 10.595 MiB (11109168 bytes) | Index buffer: 2.270 MiB
Timing (10x full region): 58.278 ms/region | 145.69 us/section (all) | 259.01 us/non-empty section
9x9 view-distance budget (81 chunks, extrapolated): vertex=34.326 MiB, index=7.356 MiB, total=41.682 MiB
Region mesh hash (FNV-1a 64): 0xd36d2aa8d238a080 (sink=991890)
```

## 5. Vertex Format Summary (R4 Contract)

- `Vertex` (`#[repr(C)]`, `Copy`, `28` bytes, `4`-byte aligned, little-endian):
  - `0..12` `position: [f32; 3]` (`Float32x3`, section-local `[0, 16]`)
  - `12..20` `uv: [f32; 2]` (`Float32x2`, tile-local `[0, 1]`, `v = 0` top)
  - `20..24` `tile_id: u16`, `face_dir: u8` (`0..=5`), `flags: u8` (tint `0..4`, emissive bit `4`) (`Uint32`)
  - `24..28` `ao: u8` (`0..=3`), `sky_light: u8` (`0..=255`), `block_light: u8` (`0..=255`), `_pad: u8` (`0`) (`Uint8x4`)

## 6. Guide Gaps

1. **`zc-registry` — Missing per-block geometry/model dimensions:** `BlockShape::NonFull` does not carry box extents or cross-plane plant flags, so `zc-meshing` dispatches `TORCH` and `LANTERN` by `BlockStateId` with a centred fallback box for unknown `NonFull` blocks.
2. **`zc-registry` — Missing texture tile and tint descriptors:** `BlockDef` has no per-face tile IDs or tint-channel metadata; `zc-meshing` owns the 28-tile builtin table until a future asset/material registry extends `BlockDef`.
3. **`zc-world` — No `SectionSnapshot::is_empty()` or slice accessor:** Empty sections require a 4,096-element `is_air()` scan because `SectionSnapshot` does not expose `is_empty()` or raw interior slice access.
4. **`zc-terrain` — Fixed R2 seed not exported as a public constant:** The guide uses `0x5A43_5232_2026_0001` in examples/benchmarks without exporting a `pub const`.

## 7. Guide Defects

1. **`zc-registry.md` — Unspecified `BlockShape` for `WATER`, `LAVA`, `GLASS`, `OAK_LEAVES`, and `AIR`:** Only `TORCH` and `LANTERN` explicitly state `shape = BlockShape::NonFull`. **Chosen interpretation:** `zc-meshing` dispatches fluids by `RenderLayer::Fluid` (independent of `shape`) and handles `FullCube` for `GLASS`/`OAK_LEAVES`, avoiding breakage regardless of the real R0 `shape` field on fluids.
2. **`zc-registry.md` — `BlockDef::is_full_cube()` semantics unspecified:** The guide declares `is_full_cube()` without stating whether it checks `shape == FullCube` alone or also `face_occlusion == ALL`. **Chosen interpretation:** `zc-meshing` tests `def.shape` and `def.occludes_face(mask)` directly and never relies on `is_full_cube()`.

## 8. Known Limits & Next-Stage Inputs for `zc-render` (R4)

- **Known limits:** No greedy meshing, no cross-plane plant models, no biome tint values in `SectionSnapshot`, no animated/flowing water heights, and benchmark numbers are from sandbox VM + test-double terrain/lighting.
- **R4 inputs:** Consume `SectionMesh.{opaque, cutout, translucent, fluid}` with 28-byte `Vertex` stride, `u32` CCW indices (`FrontFace::Ccw`, `CullMode::Back`), section-origin push/uniform offset, 6-entry normal/shade table indexed by `face_dir`, atlas lookup indexed by `tile_id` (`0..28`), optional tint/emissive decode from `flags`, and independent shader combination of `ao`, `sky_light / 255.0` (scaled by time-of-day), and `block_light / 255.0`.

## 9. Integration verification (Muse, real R0/R1/R2 crates)

Test doubles discarded; `crates/zc-meshing` integrated against the real
crates. Two real integration bugs were found and fixed, both from guide
ambiguities the report itself flagged:

1. Water/lava meshed to **zero quads**: the real registry gives fluids
   `BlockShape::Empty`, and the mesher skipped `Empty` before checking
   `RenderLayer::Fluid`. Fixed dispatch order (fluid check first).
2. Torch/lantern fixture expected the opaque layer; the real registry
   puts both in `Cutout`. Test corrected to the cutout layer (geometry
   counts unchanged).

Both are now pinned in `docs/guides/zc-registry.md` (R3 integration
clarifications: full builtin shape/layer table). Remaining integration
fixes were lint-only under real workspace pedantic lints.

Verified locally (cargo/rustc 1.100.1, this VM): `cargo fmt --check`
clean, `cargo clippy --workspace --all-targets -- -D warnings` clean,
`cargo test --workspace` 58/58 (14 meshing + 11 terrain + 16 lighting +
5 registry + 12 world). Real-crate bench (5x5 fixed seed): 229 non-empty
sections, quads Opaque=142,406 Cutout=1,486 Translucent=0 Fluid=4,412,
total 148,304 quads / 593,216 vertices / 889,824 indices, vertex buffer
15.84 MiB + index 3.39 MiB, meshing 71.6 ms/region (313 us/non-empty
section) on this throttled VM; 9x9 extrapolated geometry 62.3 MiB.
Region mesh hash `0xf850aad41ed5fdad`. Sandbox double-based totals
differed as the report predicted. Owner Ryzen 5 3400G/Vega numbers and
the first rendered frame (R4) are the visual/performance verdict.
