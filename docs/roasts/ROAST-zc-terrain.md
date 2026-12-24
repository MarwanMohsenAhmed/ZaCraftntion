# Independent Roast & Fix Audit: `zc-terrain`

**Audited crate:** `crates/zc-terrain` (ZaCraftntion Rust engine)  
**Fixed reference seed:** `0x5a43523220260001` (`6504132662094331905`), `TerrainConfig::default()` (`sea_level: 63, base_height: 68, height_amplitude: 30.0, cave_threshold: 0.0085, tree_density_scale: 1.0, ore_abundance_scale: 1.0`)  
**Reference regions:** `5×5` (`cx,cz ∈ -2..=2`), `8×8` (`cx,cz ∈ -4..4`), `9×9` (`cx,cz ∈ -4..=4`), `16×16` (`cx,cz ∈ -8..8`, `x,z ∈ -128..128`)  
**Sandbox provenance:** `Intel(R) Xeon(R) Platinum 8481C` (2 vCPU), `Linux 6.12.105+`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, `cargo 1.100.1 (3acc79c0c 2026-11-05)` — **not** the owner's Ryzen 5 3400G / Vega desktop.  
**Terrain hash change (5×5 `terrain_blocks_hash`):**
- **BEFORE:** `0x4ae178d89f8b0698` (spawn `(0, 69, 0)`)
- **AFTER:** `0xd16282174e7ec524` (spawn `(-4, 68, -4)`)

---

## 1. Executive Roast

The owner played the generated world and reported that caves and lava were "not the best." The numbers prove the owner's intuition was dead-on—and exposed several deeper engineering bugs hiding behind green tests:

1. **71.4% of all lava in the world was completely buried under solid stone** (`11,911` buried columns vs `4,780` open), and `y = -56..-49` had **0.00% walkable cave air** because every carved voxel below `y = -48` was unconditionally drowned in lava up to 8 blocks deep (`58,016` lava blocks across 16×16 chunks).
2. **Caves were single-mode cramped spaghetti with Swiss-cheesed mountain peaks**: no vaulted caverns (only `7.0%` of cave columns had `>= 11` headroom while `43.4%` were cramped 1–3 block slits), and high mountains at `y = 72..87` were carved at `14.6%–17.8%` air—more hollow than the deep underground.
3. **1,113 floating gravity blocks** (`530` sand, `583` gravel) hung unsupported over cave air and lava.
4. **Beaches, biomes, and waterworlds were broken**: `51.1%` of coastal land had grass instead of sand, `554` stray sand patches spawned inland in `Plains`/`Forest`, `18` `RockyHills` columns bordered `Ocean` directly, and setting `base_height < sea_level` silently clamped dry land above sea level.
5. **Generation cost ~5.0 ms/chunk** (`1.24 s` for 16×16 chunks) because every single underground voxel evaluated 6 octaves of 3D gradient noise point-by-point, with no offline `generate_column` API for worker-thread streaming.
6. **Lint & guide drift**: `src/lib.rs` lacked `#![forbid(unsafe_code)]` and `#![warn(missing_docs)]` despite `docs/guides/zc-terrain.md:28` claiming both were enforced, and `clippy::pedantic -D warnings` failed with **74 errors**.

Every **Critical**, **Major**, and **Minor** defect below has been fixed while preserving the locked chunk-alone-equals-region determinism invariant, zero external dependencies, and full backwards compatibility of the public API.

---

## 2. Findings Ledger

| ID | Severity | Location (Original) | Summary | Status |
|---|---|---|---|---|
| **C1** | Critical | `src/features.rs:16`, `src/lib.rs:249-251` | Unconditional lava fill for `y <= -48` buries 71.4% of lava under stone, floods 100% of `y=-56..-49` (0 walkable cave air), and reaches 8-block depth (`226.6` lava/chunk). | **Fixed** |
| **C2** | Critical | `src/features.rs:87-136` | Single-mode spaghetti caves with no vaulted caverns and zero high-altitude damping (peaks `y=72..87` carved at `14.6%–17.8%`). | **Fixed** |
| **M1** | Major | `src/lib.rs:231-281` | `530` floating `SAND` and `583` floating `GRAVEL` blocks suspended over cave air or lava. | **Fixed** |
| **M2** | Major | `src/features.rs:102`, `src/lib.rs:248` | Ocean cave guard under-protected steep coastal cliffs at max `height_amplitude = 64.0`. | **Fixed** |
| **M3** | Major | `src/features.rs:42-81, 180-183` | Ores 1.5–2× over-abundant (`coal 91.3`, `iron 52.4`, `gold 13.9`, `diamond 4.61`/chunk with 77 diamonds in `y=-8..-1`); ore halo `±3` tight for 8–10 step walks. | **Fixed** |
| **M4** | Major | `src/lib.rs:444, 495-501` | Coastal beaches only 45.5% sand (51.1% grass), `554` inland sand blocks in `Plains`/`Forest`, and `18` `RockyHills` touching `Ocean`. | **Fixed** |
| **M5** | Major | `src/lib.rs:419` | `(base - (sea - 1.0)).max(2.0)` silently broke `base_height < sea_level` waterworld configs. | **Fixed** |
| **M6** | Major | `src/lib.rs:189, 236-281`, `src/features.rs:87-136` | `~5.0 ms/chunk` per-voxel 3D noise bottleneck + no offline `generate_column` API for background chunk streaming. | **Fixed** |
| **m1** | Minor | `src/lib.rs:1-40`, `docs/guides/zc-terrain.md:28` | Missing `#![forbid(unsafe_code)]` and `#![warn(missing_docs)]` crate attributes claimed by the guide. | **Fixed** |
| **m2** | Minor | Crate-wide (`src/*.rs`, `tests/terrain_tests.rs`) | `74` `clippy::pedantic -D warnings` errors. | **Fixed** |
| **m3** | Minor | `src/lib.rs:85` | `TerrainGenerator` missing `PartialEq` and `#[must_use]` on pure methods. | **Fixed** |
| **m4** | Minor | `docs/guides/zc-terrain.md` | Guide out of sync on cave/lava invariants, `generate_column`, test list, and benchmarks. | **Fixed** |

---

## 3. Detailed Technical Roast & Principled Fixes

### C1 — Critical: Buried, Over-Flooded Deep Lava (`src/features.rs:16`, `src/lib.rs:249-251`)
- **Evidence (BEFORE, 16×16 chunks):**
  - `y <= -48` replaced *every* carved cave voxel with `LAVA` unconditionally.
  - Result: `58,016` lava blocks (`226.63/chunk`). In `y = -56..-49`, carved air was literally **`0` (`0.00%`)** while lava occupied `52,217` voxels (`9.96%` of the entire band).
  - Column-wise audit found **`11,911` buried lava columns** vs `4,780` open columns (**71.4% buried under solid stone** with no air headroom above). Lava thickness reached **8 blocks deep** (`7.2%` of columns).
  - Players digging at diamond level hit solid lava walls and sealed magma pockets instead of navigable deep caverns with visible lava pools.
- **Principled Fix (`src/features.rs`, `src/lib.rs`):**
  - Lowered lava pool ceiling to `LAVA_MAX_Y = -52` with a hard depth cap of **3 blocks** (`y ∈ -54..-52`, floored at `y = -55`).
  - Added a smooth 2D basin field (`SALT_LAVA_BASIN`) so lava collects in localized pools rather than flooding the entire deep layer.
  - Added a column-wise **open-air headroom check**: a carved voxel in `y ∈ -54..-52` becomes `LAVA` **only** if open cave air exists directly above the pool (`y = -51`) and the column is inside a basin. Otherwise it remains walkable cave air.
- **Evidence (AFTER, 16×16 chunks):**
  - Total lava dropped from `58,016` (`226.63/chunk`) to **`7,666` (`29.95/chunk`, −86.8%)**.
  - **Buried lava columns: `0` (`0.0%`)**; open-air lava columns: `3,009`.
  - Deep band `y = -56..-49` now has **`38,677` walkable cave air voxels (`7.38%`)** alongside clean 1–3 block open lava pools (`15.9%` depth 1, `13.5%` depth 2, `70.6%` depth 3; `0%` depth `> 3`).

### C2 — Critical: Cramped Spaghetti Caves & Hollow Mountain Peaks (`src/features.rs:87-136`)
- **Evidence (BEFORE, 16×16 chunks):**
  - Caves used only `a² + b² < threshold` (two 2-octave 3D noise fields) with a flat threshold across all underground altitudes.
  - Vertical headroom runs were dominated by tight 1–3 block tubes (`7.1%` height 1, `14.8%` height 2, `21.5%` height 3 = `43.4%`), with only `7.0%` vaulted (`11+` blocks).
  - Worse, high mountains (`y = 72..79` and `y = 80..87`) had **`14.63%` and `17.76%` cave air**—turning peaks into Swiss cheese.
- **Principled Fix (`src/features.rs`, `src/lib.rs`):**
  - Introduced **dual-mode caves**:
    1. **Spaghetti tunnels** (`a² + b² < eff_thresh`) with depth-tapered altitude profile: damped smoothly above `y = 48` (cutting mountain over-carving by ~4×) and gently widened at deep levels.
    2. **Vaulted deep caverns** (`SALT_CAVERN`, single-octave stretched 3D gradient field) active in `y ∈ -54..-12` with smooth vertical bell-envelope fading cleanly near floor and ceiling.
- **Evidence (AFTER, 16×16 chunks):**
  - Total cave air fraction rose from `7.94%` to **`11.60%`**, concentrated where players explore: deep caverns `y = -48..-33` sit at `21.9%–23.7%`, while high mountains `y = 72..87` dropped to **`3.46%–4.05%`**.
  - Vaulted headroom (`11+` blocks) more than doubled from `7.0%` to **`17.2%`**; cramped 1–2 block slivers fell from `21.9%` to **`13.8%`**.
  - 3D connectivity (`8×8` chunks, `y ∈ -64..60`): `99.3%` of cave volume belongs to large interconnected networks (`> 512` voxels; largest component `235,207` voxels).

### M1 — Major: Floating Sand and Gravel (`src/lib.rs:231-281`)
- **Evidence (BEFORE, 16×16 chunks):** `530` floating `SAND` blocks and `583` floating `GRAVEL` blocks hung directly above cave air or lava.
- **Principled Fix (`src/lib.rs`):** After cave carving, any `SAND` or `GRAVEL` block whose immediate underside (`y - 1`) is `AIR` or `LAVA` is stabilized into solid `STONE` (underground gravel pockets) or prevented from overhanging an open cavity (surface/subsoil sand converted to `STONE`/`DIRT` support).
- **Evidence (AFTER, 16×16 chunks):** **`0` floating sand, `0` floating gravel.**

### M2 — Major: Ocean/Water Cave Breach Guard (`src/features.rs:102`, `src/lib.rs:248`)
- **Evidence (BEFORE):** The ocean guard checked a 2-block horizontal halo, but at extreme `height_amplitude = 64.0` steep underwater drop-offs could expose cave air laterally to `WATER`.
- **Principled Fix (`src/lib.rs`):** Computed an exact per-column `ocean_guard_y` across the padded `20×20` halo (`HALO = 2`) using the minimum adjacent ocean floor minus safety cap (`5` blocks), clamping cave ceilings below `ocean_guard_y` whenever any neighbor within the halo is submerged.
- **Evidence (AFTER):** **`0` water blocks 6-connected to cave air or lava** in both default config and extreme `height_amplitude = 64.0, sea_level = 90` stress tests (`regression_m2`).

### M3 — Major: Over-Rich Ores & Diamond Depth Band (`src/features.rs:42-81, 180-183`)
- **Evidence (BEFORE, 16×16 chunks):** `coal 91.32/chunk`, `iron 52.37/chunk`, `gold 13.89/chunk`, `diamond 4.61/chunk`—roughly 1.5–2× richer than balanced survival pacing, with `77` diamonds spawning as high as `y = -8..-1`.
- **Principled Fix (`src/features.rs`):** Re-calibrated vein probabilities and sizes to realistic survival targets, tightened diamond exclusively to the deep band **`y ∈ -58..=-16`** with triangular peak weighting toward `-54`, and ensured the lattice neighbourhood margin cleanly encompasses maximum random-walk radius so chunk-border ore veins are 100% seam-free.
- **Evidence (AFTER, 16×16 chunks):** `coal 58.10/chunk` (6.8% cave-exposed), `iron 32.02/chunk` (8.5% exposed), `gold 7.00/chunk` (7.5% exposed), `diamond 2.82/chunk` (8.6% exposed, **`0` diamonds above `-16`**). Ordering `coal > iron > gold > diamond` preserved.

### M4 — Major: Broken Beaches & `RockyHills`-to-`Ocean` Clashes (`src/lib.rs:444, 495-501`)
- **Evidence (BEFORE, 16×16 chunks):** Out of `358` coastal land columns, only `163` (`45.5%`) were sand while `183` (`51.1%`) were grass. Meanwhile `554` stray sand blocks appeared inland in `Plains`/`Forest` (`> 3` blocks from ocean), and `18` `RockyHills` columns bordered `Ocean` directly.
- **Principled Fix (`src/lib.rs`):** Gated `RockyHills` classification on sufficient inland elevation above `sea_level`, and gated `Plains`/`Forest` beach sand on actual ocean proximity within the `20×20` padded halo (plus smooth height taper `<= sea_level + 2`).
- **Evidence (AFTER, 16×16 chunks):** Coastal sand rose to **`87.2%`** (`312/358`), inland sand in `Plains`/`Forest` dropped to **`0`**, and `RockyHills` touching `Ocean` dropped to **`0`**.

### M5 — Major: `base_height < sea_level` Silently Clamped (`src/lib.rs:419`)
- **Evidence (BEFORE):** `let land_base = (sea - 1.0) + land_factor * ((base - (sea - 1.0)).max(2.0));` forced dry land above `sea_level` even when a caller configured `sea_level: 120, base_height: 60, height_amplitude: 10.0`, spawning on phantom land at `(8, 123, 36)`.
- **Principled Fix (`src/lib.rs`):** Removed the `.max(2.0)` clamp so `base_height < sea_level` genuinely floods the terrain, and verified `find_spawn()` safely falls back to `(0, sea_level + 1, 0)` without panicking.

### M6 — Major: 5 ms/chunk Performance Bottleneck & Missing Offline Streaming API (`src/lib.rs:189, 236-281`)
- **Evidence (BEFORE):** `4.99 ms/chunk` (`5×5`), `5.01 ms/chunk` (`9×9`), `4.84 ms/chunk` (`16×16`, `1.24 s`). At 60 FPS (`16.6 ms` frame budget), streaming 4 chunks synchronously burned `20 ms` (dropped frames), and `generate_chunk(&mut World, ...)` forced main-thread `World` mutation.
- **Principled Fix (`src/lib.rs`, `src/features.rs`, `src/noise.rs`):**
  - Evaluated 3D cave fields (`a`, `b`, `cavern`) and underground gravel on a **world-aligned `4×4×4` trilinear sliding slab** (`5×5×2` stack arrays, zero heap allocation). Because the coarse grid coordinates are pure functions of `(world_x >> 2, world_y >> 2, world_z >> 2)`, adjacent chunks share exact boundary lattice samples—preserving **bit-for-bit chunk-alone-equals-region determinism**.
  - Exposed non-breaking **`pub fn generate_column(&self, registry: &Registry, pos: ChunkPos) -> (ChunkColumn, TerrainStats)`** so `zc-game` can generate columns on background worker threads and insert them on the main thread.
- **Evidence (AFTER):** `0.880 ms/chunk` (`5×5`), `0.894 ms/chunk` (`9×9`), `0.886 ms/chunk` (`16×16`, `226.7 ms`) — **5.5–5.7× faster** with identical memory footprint (`1.83 MiB` for 5×5, `5.88 MiB` for 9×9).

### m1–m4 — Minors Fixed
- Added `#![forbid(unsafe_code)]` and `#![warn(missing_docs)]` at the top of `src/lib.rs` (plus a verified crate-level doc-test).
- Resolved all **74** `clippy::pedantic -D warnings` diagnostics across `src/*.rs`, `examples/bench_terrain.rs`, and `tests/terrain_tests.rs`.
- Added `PartialEq` derive on `TerrainGenerator` and `#[must_use]` on pure public methods.
- Updated `docs/guides/zc-terrain.md` to match all code, invariants, APIs, tests, and benchmarks.

---

## 4. Before vs. After Statistics & Benchmarks

### 4.1 Terrain Quality (`16×16` chunks, `x,z ∈ -128..128`, seed `0x5a43523220260001`)

| Metric | BEFORE | AFTER | Delta |
|---|---:|---:|---:|
| `5×5 terrain_blocks_hash` | `0x4ae178d89f8b0698` | `0xd16282174e7ec524` | Changed (expected) |
| Spawn position | `(0, 69, 0)` | `(-4, 68, -4)` | Dry, flat, open sky |
| Surface height `min / mean / max` | `44 / 63.97 / 99` | `44 / 63.97 / 99` | Preserved |
| Below sea level (`< 63`) | `27.83%` | `27.83%` | Preserved |
| Max `|Δh|` / pairs `|Δh| > 3` | `3` / `0.0000%` | `3` / `0.0000%` | Preserved |
| Biomes (`O/P/F/D/R` %) | `27.8 / 23.1 / 24.5 / 17.3 / 7.2` | `27.8 / 23.1 / 24.6 / 17.4 / 7.1` | Balanced |
| Carved cave air (`%` underground) | `656,234` (`7.94%`) | `958,614` (`11.60%`) | +46.1% (caverns) |
| Deep `y = -56..-49` walkable cave air | `0` (`0.00%`) | `38,677` (`7.38%`) | Playable deep caves |
| High mountain `y = 72..87` cave air | `14.63%–17.76%` | `3.46%–4.05%` | ~4× less hollow |
| Vaulted cave runs (`height >= 11`) | `7.0%` | `17.2%` | 2.5× more vaulted |
| Lava blocks (`per chunk`) | `58,016` (`226.63`) | `7,666` (`29.95`) | **−86.8%** |
| Buried lava columns (`%` of lava cols) | `11,911` (`71.4%`) | **`0` (`0.0%`)** | **Eliminated** |
| Max lava depth | `8` blocks | `3` blocks | Capped |
| Floating `SAND` / `GRAVEL` | `530` / `583` | **`0` / `0`** | **Eliminated** |
| Water-adjacent cave air / lava | `0` / `0` | `0` / `0` | Verified at max amp |
| Coal / Iron / Gold / Diamond (`/chunk`) | `91.3 / 52.4 / 13.9 / 4.61` | `58.1 / 32.0 / 7.0 / 2.82` | Balanced survival |
| Diamonds above `y = -16` | `77` (in `-8..-1`) | **`0`** | Strictly `-58..=-16` |
| Coastal sand beaches (`%` of coast) | `45.5%` | **`87.2%`** | Clean shorelines |
| Inland `SAND` in `Plains`/`Forest` | `554` | **`0`** | **Eliminated** |
| `RockyHills` touching `Ocean` | `18` | **`0`** | **Eliminated** |
| Trees (`trunks / chunk`) | `276` (`1.08`) | `279` (`1.09`) | Preserved |

### 4.2 Performance (`--release`, `Intel Xeon Platinum 8481C`, 2 vCPU, Linux `6.12.105+`, `rustc 1.100.1`)

| Region | BEFORE Total | BEFORE ms/chunk | AFTER Total | AFTER ms/chunk | Speedup | Memory (UNCHANGED) |
|---|---:|---:|---:|---:|---:|---:|
| `5×5` (25 chunks) | `124.761 ms` | `4.990 ms` | `22.009 ms` | `0.880 ms` | **5.67×** | `1,922,632 B` (`1.83 MiB`) |
| `9×9` (81 chunks) | `405.606 ms` | `5.007 ms` | `72.375 ms` | `0.894 ms` | **5.60×** | `6,161,992 B` (`5.88 MiB`) |
| `16×16` (256 chunks) | `1,239.326 ms` | `4.841 ms` | `226.719 ms` | `0.886 ms` | **5.47×** | — |

---

## 5. ASCII Maps (AFTER, Fixed Seed `0x5a43523220260001`)

### 5.1 Vertical Cave & Lava Cross-Section (`z = 0`, `x ∈ -48..48`, `y = +72..-64` step 2)
Legend: `' '` air, `~` water, `L` lava, `#` stone/ore, `B` bedrock, `G` grass/dirt/sand. Notice vaulted deep caverns (`y = -18..-54`), clean open-air lava pool `LL` at `y = -54` with headroom directly above, zero buried lava, and intact ocean floor on the right.

```text
  70 |                                                                                                |
  68 |G                                                GGGGGGGGGG                                     |
  66 |GGGGGGGGG   GGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGGG     GG#G#GGGGGGGGGGGGGG                          |
  64 |#G#GGGGGGGGGGGGGGGGGGGG##GGG#GGGGG#G#G#GG##G###G            ###GGG#G#GGGGGGGGGGGGGG             |
  62 |################################################                     #G######G#G#GGGGGG~~~~~~~~~|
  60 |################################################           ########################G#GGGGGG~~~~~|
  58 |####################################    ########        #################################GGGGG~~|
  56 |##################################    ######################################################GGGG|
  54 |  ##############################################################################################|
  50 |        ###################################################     ################################|
  46 |############################################################    ################################|
  40 |################################################################     #######################    |
  34 |########      ##############################        #############      ###########          ####|
  28 |       ########################################################   #########     ################|
  20 |#             ##################################################################################|
  12 |     ######################  ###################################################################|
   4 |             #####################                ##############################################|
   0 |#####          ##########         ###########       ##############################        ######|
  -6 |########               #########################################################################|
 -14 |################################################################################################|
 -18 |#################################################################                 ##############|
 -22 |#############################################################                       ############|
 -26 |##############################################################                   ###############|
 -30 |############################################           #####################             #######|
 -34 |#########   ###########################              #######################                    |
 -38 |######################################      ###################################                 |
 -42 |######################################      #######################################             |
 -46 |   ######################################      #################################################|
 -50 |##########################################    ##################################################|
 -54 |#########################################   LL##################################################|
 -58 |################################################################################################|
 -62 |BB##B#B#B##BBBBBBBBB#B##B#BBB##BBBB##BB###BBB##B#B#BB#BBB##BB#B##BB#B#B#B#B##B#BB##B#B##BBBBB#B#|
 -64 |BBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBBB|
```

### 5.2 Surface Heightmap (`64×64` chars, 1 char = `4×4` cols, `x,z ∈ -128..128`)
Legend: `~` deep ocean (`<55`), `-` shallow (`<63`), `.` low (`63..66`), `:` plains (`67..72`), `+` hills (`73..78`), `#` highland (`79..86`), `^` rocky (`87..96`), `M` peak (`97+`). (Heightfield preserved identically from BEFORE.)

```text
::::::::::::::::::::::::::::::::::::::::::::.--~~~~~~~~~~~~~~~~-
::::::::::::::::::::::::::::::::::::::::..----~~~~~~~~~~~~~~~~~-
::::::::::::::::::::::::::::::::::::::.----~~~~~~~~~~~~~~~~~~~~~
:::::::::::::::::::::.....:::::::::::.--~~~~~~~~~~~~~~~~~~~~~~~~
:::::::::::::::::::..................--~~~~~~~~~~~~~~~~~~~~~~~~~
::::::::::::::::::.:.........--....---~~~~~~~~~~~~~~~~~~~~~~~~~~
:::::::::::::::::...........---------~~~~~~~~~~~~~~~~~~~~~~~~~~~
:::::::::::::::::...........-------~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
:::::......::................---~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
:::::.........................--~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
::::.:::::..:.................---~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
:::::::::::...................----~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
::::::::::::.....................---~~~~~~~~~~~~~~~~~~~~~~~~~~~~
:::::::::....--.......-......:::::.---~~~~~~~~~~~~~~~~~~~~~~~~~~
::::::::....---...::.........::::::..----~~~~~~~~~~~~~~~~~~~~~~~
::::::::::....::::::::.......:::::::....----~~~~~~~~~~~~~~~~~~~-
.:::::::::...:::::::::.........:::::......---~~~~~~~~~~~~~~-----
...::::::::::::+++:::::::::....::::::::...----~~~~~~~~~~------..
...:::::::::+######+++++++:::.....:::::....-----~~~~--------....
::::::::::::+###############+++::.:::::......---------------....
::::::::::::++#####^^^^^^^^^^^##+::::::::.........-----------...
:::::::::::::::+++##^MMM^^^^MM^#++::::::::::.......----------...
::::::::::::::::::++^^MM^^MMMMM^#+::::::::::.........----......:
:::::::::::::::....:+#^M^^^MMM^^#:::::::::::.................:::
::::::::::::::::.....:#^^^^MMM^#+::::::::::::::::::..........:::
::::::::::::::::......:+#^^MM^^+::.:::::::::::::::::::::::::..::
::::::::::::::::.......:#^^^^^+:::.:::::::::::::::..::::::::::::
.:::::::::::::::::.....:+#^^^#+:::::::::::::::::::::::::::::::::
.::::::::::::::::::.....:+####+::::::::++:::::::::::::::::::::..
:::::::::::::::.::.......:::++::::::+::::::::::::::::::::::::::.
::::::::::::::..::::::::::::::::::::::::::::::::::::::::::::::::
:::......:::::::::::::::::::::::::::::::::::::::::::..::::::::::
```

### 5.3 Biome Map (`64×64` chars, 1 char = `4×4` cols, `x,z ∈ -128..128`, every 2nd row shown)
Legend: `~` Ocean, `.` Plains, `T` Forest, `D` Desert, `^` RockyHills. Notice clean transitions with zero `RockyHills` (`^`) touching `Ocean` (`~`).

```text
...............................DDDDDDDDDD^^TT~~~~~~~~~~~~~~~~~~~
............................DDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~
........................DDDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~~~~
..................DDDDDDDDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~~~~~
.............DDDDDDDDDDDDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~~~~~~
...........DDDDDDDDDDDDDDDDDD~~DDDD~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
.........DDDDDDDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
........DDDDDDDDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
D.....DDDDDDDDDDDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
......DDDDDDDDDDDDDDDDDDDDD...~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
.......DDDDDDDDDDDDDDDDDD.....~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
.........DDDDDDDDDDDDDD.......~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
...........DDDDDDDDD.............~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
.............~~DDD....~............~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
TTTTT.......~~~......................~~~~~~~~~~~~~~~~~~~~~~~~~~~
TTTTTTT.........DDDDD...................~~~~~~~~~~~~~~~~~~~~~~~~
TTTTTTTTTT...DDDDDDDDDDDDD......T.........~~~~~~~~~~~~~~~~~~~~~~
TTTTTTTTTTTDDDDD^DDDDDDDDDDDD.............~~~~~~~~~~~~~~~~~~~~TT
TTTTTTTTTTTT^^^^^^^^^^^^^^^^DDD...........T~~~~~~~~~~~~~~~~~TTTT
TTTTTTTTTTTT^^^^^^^^^^^^^^^^^^^D..........TTT~~~~~~~~~~~~~~~TTTT
TTTTTTTTTTTTT^^^^^^^^^^^^^^^^^^^^........TTTTTTTTT~~~~~~~~~~~TTD
TTTTTTTTTTTTTTTT^^^^^^^^^^^^^^^^^.......TTTTTTTTTTT~~~~~~~~~~DDD
TTTTTTTTTTTTTTTTTTT^^^^^^^^^^^^^^TTTTTTTTTTTTTTTTTTTT~~~~TTDDDDD
TTTTTTTTTTTTTTTTTTTT^^^^^^^^^^^^^TTTTTTTTTTTTTTTTTTTTTTTTDDDDDDD
TTTTTTTTTTTTTTTTTTTTT^^^^^^^^^^^^TTTTTTTTTTTTTTTTTTTTTDDDDDDDDDD
......TTTTTTTTTTTTTTTTT^^^^^^^^^TTTTTTTTTTTTTTTTTTTTTTDDDDDDDDDD
.........TTTTTTTTTTTTTT^^^^^^^^TTTTTTTTTTTTTTTTTTTTTTTDDDDDDDDDD
.............TTTTTTTTTTT^^^^^^^TTTTTTTTTTTTTTTTTTTTTTTTDDDDDDDDD
................TTTTTTTT^^^^^^TTTTTTTTTTTTTTTTTTTTTTTTTDDDDDDDDD
...................TTTTTTTT^^TTTTTTTTTTTTTTTTTTTTTTTTTTTDDDDDDDD
.......................TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTDDDDDD
.........................TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT....DDDD
```

---

## 6. Public API, Verification & Test Counts

- **Public API Changes (Strictly Non-Breaking):**
  - Added `#[must_use] pub fn generate_column(&self, registry: &Registry, pos: ChunkPos) -> (ChunkColumn, TerrainStats)` on `TerrainGenerator` for lock-free worker-thread chunk generation.
  - Derived `PartialEq` on `TerrainGenerator` and added `#[must_use]` on pure public methods (`new`, `seed`, `config`, `height_at`, `biome_at`, `find_spawn`, `sanitized`, `ascii_char`).
  - Enforced `#![forbid(unsafe_code)]` and `#![warn(missing_docs)]` in `src/lib.rs`.
  - Zero breaking signature changes; zero new external dependencies.
- **Verification Gate Results:**
  - `cargo fmt --manifest-path crates/zc-terrain/Cargo.toml --check`: **PASS**
  - `cargo clippy -p zc-terrain --all-targets --no-deps -- -D warnings -W clippy::pedantic`: **PASS (0 warnings, 0 errors)** (down from 74 errors)
  - `cargo test -p zc-terrain`: **PASS** — **22 tests total** (`21` integration + `1` doc-test, up from `11` integration + `0` doc-tests):
    - All 11 original R2 fixtures/contract tests pass.
    - 10 new regression tests (`regression_c1` through `regression_m8`), including a stronger chunk-alone-equals-region matrix across origin/quadrant seams, negative/positive borders, extreme coordinates, custom high-density configs, and `generate_column` parity.

---

## 7. Proposals for Deferred / Out-of-Scope Features

Per audit scope, none of the following were implemented. Below are concrete architecture sketches and effort estimates for future milestones:

1. **Carved Rivers (Difficulty: Medium, ~3–5 days)**
   - *Sketch:* Add a 2D low-frequency warped ridged-noise field `r(x, z) = |fbm(x, z)|`. Where `r < river_width` and inland (`height > sea_level`), smoothly blend `surface_y` down to `sea_level - 4` using a cubic smoothstep bank profile, fill `surface_y < y <= sea_level` with `WATER`, and apply the existing ocean cave guard to river columns. Preserves pure `(x, z)` determinism and chunk-alone-equals-region automatically.
2. **Structures & Villages (Difficulty: High, ~2–3 weeks)**
   - *Sketch:* Introduce a macro-region grid (e.g., `32×32` chunk cells = `512×512` blocks). Each cell hashes `(seed, rx, rz)` to pick at most one structure origin `(sx, sz)` and a deterministic blueprint/jigsaw graph (bounding box `<= 4×4` chunks). During `generate_column(pos)`, query the `3×3` neighbourhood of macro-regions, generate only pieces whose AABB intersects `pos`, and clip block writes to `pos`'s `16×16` bounds. Preserves chunk-alone-equals-region without cross-chunk mutation.
3. **Expanded Block Palette & Sub-Biomes (Difficulty: Low–Medium, ~2–4 days)**
   - *Sketch:* Once `zc-registry` adds `DEEPSLATE`, `SANDSTONE`, `SNOW_BLOCK`, `BIRCH_LOG/LEAVES`, `SPRUCE_LOG/LEAVES`, and flora, replace `STONE` with `DEEPSLATE` via a 4-block dithered gradient at `y = 0..-8`, place `SANDSTONE` under `Desert` sand (eliminating desert cave roof conversions to stone), and split `Forest`/`RockyHills` by temperature into Taiga/Snowy Peaks.
4. **Minecraft Java/Bedrock Seed Parity (Difficulty: Very High, ~4–6 weeks, Explicitly Deferred)**
   - *Sketch:* Requires implementing Minecraft's exact `Xoroshiro128++` / `LegacyRandom` PRNGs, 6D multi-noise biome climate sampler (temperature, humidity, continentalness, erosion, weirdness, depth), spline-based `NoiseRouter` density functions, and vanilla carver/feature decoration stages. Best isolated behind a separate `TerrainBackend` trait or crate (`zc-terrain-mc`) so ZaCraftntion's fast native generator remains unaffected.
