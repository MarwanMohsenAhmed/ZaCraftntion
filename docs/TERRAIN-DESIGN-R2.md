# ZaCraftntion R2 Design Note: `zc-terrain`

Status: R2 design note (updated with final verified parameters). Target crate: `crates/zc-terrain` (depends only on `zc-registry` and `zc-world`; `zc-lighting` is a dev-dependency for the cave-darkness / surface-sky integration test).

## 1. Core Principle: Pure World-Space Functions

Every terrain decision is a pure function of `(seed, config, world_x, world_y, world_z)`. No per-chunk sequential RNG stream, no `HashMap` iteration order, no wall clock, and no thread scheduling may influence block placement.

- **Single-chunk equals region:** Generating chunk `P` alone produces byte-identical block arrays and heightmaps to generating `P` inside any larger region in any order.
- **Coordinate overflow safety:** Internal coordinate math lifts `ChunkPos` to `i64`: `wx = (pos.x as i64) * 16 + (lx as i64)`. Because `|wx| <= 3.44e10 < 2^53`, converting `wx as f64` is exact with zero precision loss, and lattice floor casts to `i64` never overflow even at `ChunkPos::new(i32::MAX, i32::MIN)`. All integer hash operations use explicit `wrapping_add` / `wrapping_mul` / shifts / XOR.
- **Cross-platform determinism:** `zc-terrain` uses **zero transcendental functions** (`sin`, `cos`, `exp`, `powf`, `sqrt` are absent). All floating-point math uses only IEEE-754 binary64 `+`, `-`, `*`, `/`, and `floor` without fused multiply-add (`mul_add`), plus compile-time `std::f64::consts::{FRAC_1_SQRT_2, SQRT_2}`. Integer hashing uses SplitMix64 mixing on `u64`.

## 2. Noise Design

Self-contained, zero-dependency 2D and 3D gradient noise (`noise.rs`):

- **Hash:** SplitMix64 finalizer (`mix64`) combining `seed ^ domain_salt` with `x`, `z` (and `y` for 3D) using fixed odd 64-bit multipliers.
- **Interpolation:** Quintic fade $f(t) = t^3(t(6t - 15) + 10)$ ($C^2$ continuous, zero first/second derivatives at integer lattice boundaries).
- **2D gradients:** 8 equal-length unit vectors `(±1, 0), (0, ±1), (±FRAC_1_SQRT_2, ±FRAC_1_SQRT_2)` indexed by `(hash & 7) as usize`.
- **3D gradients:** 12 classic Perlin cube-edge vectors `(±1, ±1, 0), (±1, 0, ±1), (0, ±1, ±1)` indexed by `((hash >> 32) % 12) as usize`.
- **Multi-octave fBm:** Normalized by total amplitude $\sum_{k=0}^{n-1} p^k$ (`lacunarity = 2.0`, `persistence = 0.5`).

| Field | Dim | Wavelength (blocks) | Octaves | Purpose |
|---|---:|---:|---:|---|
| Domain warp (X, Z) | 2D | 96 | 2 | Organic coastlines & biome borders (±12 blocks) |
| Continentalness | 2D | 190 | 3 | Ocean basins vs. land masses |
| Hills | 2D | 76 | 3 | Rolling medium-scale elevation |
| Ridge / Mountain | 2D | 128 | 3 | Rocky highland zones & peaks |
| Detail | 2D | 24 | 2 | Fine local relief (±2.6 blocks) |
| Temperature | 2D | 170 | 2 | Desert vs. temperate biomes |
| Moisture | 2D | 170 | 2 | Forest vs. plains vs. desert |
| Surface patch | 2D | 22 | 2 | Smooth gravel/beach patches (non-checkerboard) |
| Cave field A & B | 3D | 34 | 2 | Dual-field ribbon/tunnel carving ($A^2 + B^2 < T$) |
| Underground gravel | 3D | 18 | 1 | Subterranean gravel pockets in stone (`y = -40..=40`) |

## 3. Heightfield and Biome Model

- **Heightfield (`height_at(x, z)`):**
  - Domain-warped coordinates `(qx, qz) = (x + 12 * warp_x, z + 12 * warp_z)`.
  - `land_factor = smoothstep(-0.42, -0.06, cont)` yields ~72% land and ~28% ocean/lake basins.
  - `mountain_mask = smoothstep(0.14, 0.50, ridge) * land_factor` lifts rocky highlands up to `~90..105+` (scaled by `height_amplitude`, default `30.0`).
  - Final height is clamped to `[MIN_Y + 12, MAX_Y - 16]` (`-52..=175`).
  - **Continuity bound:** All components are $C^2$ gradient noise with bounded derivatives; adjacent-column `|Δh| > 3` occurs in `< 1%` of pairs (measured `0.0000%` over 16×16 chunks, max `|Δh| = 3`) with an absolute cap of `<= 8` blocks.
- **Biomes (`Biome` enum):** `Ocean`, `Plains`, `Forest`, `Desert`, `RockyHills`.
  - `height < sea_level` -> `Biome::Ocean`.
  - Else if `ridge > 0.23 || height >= sea_level + 22` -> `Biome::RockyHills`.
  - Else if `temp > 0.10 && moist < 0.12` -> `Biome::Desert`.
  - Else if `moist >= 0.0` -> `Biome::Forest`.
  - Else -> `Biome::Plains`.
  - **Transitions:** Low-frequency warped boundaries avoid per-column checkerboarding. `Desert` columns always have `SAND` surface (3–4 deep); `Plains`/`Forest` have `GRASS_BLOCK` over 2–4 `DIRT` (with smooth coastal `SAND` beaches at `height <= sea_level + 1`); `RockyHills` expose `STONE` and smooth `GRAVEL` patches on steep/high slopes; `Ocean` floors are `SAND`/`GRAVEL` filled with `WATER` up to `sea_level`.

## 4. Column Layers, Caves, Ores, and Trees

- **Bedrock:** `y == -64` is always `BEDROCK`; `y in -63..=-60` fades (`80%, 60%, 40%, 20%`) via `hash3`.
- **Caves:** Dual-field 3D gradient noise (`a*a + b*b < threshold`, default `0.0085`) for `y in -55..=surface_y`, with exact short-circuit when `a*a >= effective_threshold`.
  - **Bedrock guard:** Never carves `y <= -56` or `BEDROCK`.
  - **Ocean guard:** Columns with `surface_y < sea_level` cap carving at `surface_y - 5`; coastal columns within 2 blocks of ocean cap carving at `min(min_nb - 5, sea_level - 6)`.
  - **Surface-opening taper:** Within 8 blocks of `surface_y`, `threshold` tapers down (`0.28..1.0`) so occasional cave mouths open without swiss-cheese terrain.
  - **Deep lava:** Carved cave cells at `y <= -48` (strictly below `-45`) are filled with `LAVA`.
- **Ores (neighbourhood veins):** `8×8×8` cells evaluated within `±1` cell of chunk bounds; deterministic compact random-walk veins (radius `<= 3`) replacing subterranean `STONE` (`y < surface_y`) only, placed after cave carving so no ore floats in caves/water/air.
  - `COAL_ORE`: `-32..=120` (peak `40`), vein 6–12.
  - `IRON_ORE`: `-56..=64` (peak `8`), vein 4–8.
  - `GOLD_ORE`: `-58..=24` (peak `-24`), vein 3–6.
  - `DIAMOND_ORE`: `-58..=-1` (strictly `< 0`, peak `-48`), vein 2–5.
- **Trees (oak only, neighbourhood jittered grid):**
  - `5×5` XZ grid cells with jitter `0..=2` (`>= 3` block minimum trunk spacing).
  - Pure eligibility check at `(tx, tz)`: `Forest` (prob `0.45`) or `Plains` (prob `0.045`), scaled by `tree_density_scale`; `surface_y > sea_level + 1`; `GRASS_BLOCK`/`DIRT` surface; not carved by a cave mouth.
  - `OAK_LOG` trunk height `4..=6`; 4-layer Minecraft-style `OAK_LEAVES` canopy (leaves replace `AIR` only; logs replace `AIR`/`OAK_LEAVES`; ground under trunk becomes `DIRT`).
- **Spawn helper (`find_spawn`):** Deterministic outward spiral from `(0, 0)` verifying dry land above `sea_level + 1`, gentle slope (`<= 2` preferred, `<= 3` fallback), no cave mouth at `surface_y` or `surface_y - 1`, and no tree trunk or canopy overhang within `±2` blocks.

## 5. Performance Approach

- **Offline column construction:** `generate_chunk` builds a `ChunkColumn::new()` offline via `section_mut(sy)` + `ChunkSection::set_block(lx, ly, lz, id)` (skipping empty air sections above `max(surface_y, sea_level)`), runs neighbourhood ore and tree placement directly on the column, calls `column.recompute_heightmaps(registry)` once, inserts via `world.insert_chunk(pos, column)` (replacing any existing column), and marks all 16 sections dirty via `world.mark_chunk_dirty(pos)`.
- **Caller lighting contract:** `zc-terrain` does not compute lighting; callers invoke `LightEngine::relight_chunks` afterwards.

## 6. Brief Notes & Clarifications

No disagreements with the brief. Because `zc-world.md` does not specify overflow behaviour of `ChunkPos::min_block_x()` near `i32::MAX`, `zc-terrain` computes chunk origins in `i64` directly. Because `zc-world.md` does not specify the exact byte layout of `World::world_hash()`, the benchmark reports both `world.world_hash()` and a self-contained canonical `terrain_blocks_hash`.
