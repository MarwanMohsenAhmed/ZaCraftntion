# ZaCraftntion R2 Report: `zc-terrain`

## 1. What Was Built

- **`crates/zc-terrain`** (R2 deliverable, zero external dependencies, `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`):
  - `src/noise.rs`: Self-contained SplitMix64 integer coordinate hashing (`mix64`, `hash2`, `hash3`, `hash_to_unit_f64`) and 2D/3D quintic-fade gradient noise + normalized fBm with zero transcendental functions.
  - `src/config.rs`: `Biome` (`Ocean`, `Plains`, `Forest`, `Desert`, `RockyHills`), `TerrainConfig` (with clamping and non-finite sanitization), and `TerrainStats` (with commutative `merge`).
  - `src/features.rs`: Pure world-space dual-field 3D cave carving (with `a^2` short-circuit, bedrock guard, ocean-floor + coastal guard, surface taper, and deep lava `<= -48`), pure neighbourhood `8×8×8` ore vein placement (`COAL_ORE`, `IRON_ORE`, `GOLD_ORE`, `DIAMOND_ORE`), and pure neighbourhood `5×5` jittered-grid oak tree placement (trunk `4..=6` + 4-layer Minecraft-style canopy).
  - `src/lib.rs`: `TerrainGenerator` (`new`, `seed`, `config`, `height_at`, `biome_at`, `find_spawn`, `generate_chunk`, `generate_region`) using offline `ChunkColumn` section filling + single `recompute_heightmaps` + `World::insert_chunk` + `World::mark_chunk_dirty`.
  - `tests/terrain_tests.rs`: 11 integration and property tests covering all 10 brief fixtures plus config/dirty/replace contract checks.
  - `examples/bench_terrain.rs`: Release benchmark (5×5, 9×9, 16×16), fixed-seed fixture hashes, 16×16 statistics, and 64×64 ASCII heightmap and biome maps.
- **Labelled minimal test doubles** (scaffolding only, discarded on integration, zero terrain logic):
  - `crates/zc-registry`, `crates/zc-world`, `crates/zc-lighting` matching the documented APIs in `docs/guides/zc-registry.md`, `docs/guides/zc-world.md`, and `docs/guides/zc-lighting.md`.
- **Documentation:**
  - `docs/TERRAIN-DESIGN-R2.md` (Step 1 design note, updated with final tuned parameters).
  - `docs/guides/zc-terrain.md` (complete 9-section library guide following `docs/guides/README.md`).

## 2. Design Decisions, Tuning Pass & Deviations

- **Tuning pass after initial map & statistic inspection (documented per brief):**
  1. *Land/ocean ratio:* Initial `smoothstep(-0.28, 0.06, cont)` produced `50.43%` ocean and `mean = 60.47` over 16×16 chunks. Shifting the continentalness ramp to `smoothstep(-0.42, -0.06, cont)` and lifting `height_amplitude` from `28.0` to `30.0` brought ocean share to `27.83%`, `mean = 63.97`, and `max = 99` (mostly land, clear oceans/bays, prominent rocky peaks).
  2. *Cave air fraction:* Initial `cave_threshold = 0.042` carved `32.05%` of underground volume because 2-octave 3D fBm has lower variance than single-octave noise. Tuning `cave_threshold` to `0.0085` brought carved cave air to `7.94%` of underground volume, and adding an exact `a * a >= effective_threshold` short-circuit cut chunk generation time from `5.95 ms/chunk` to `4.96 ms/chunk` (~17% faster with identical output).
  3. *Subterranean ore cap:* In the first run, `COAL_ORE` occasionally replaced exposed `STONE` at `y == surface_y` on `RockyHills` cliffs. Restricting ore replacement to `y < surface_y` keeps every biome's surface block strictly within its documented surface palette while keeping ores abundant underground.
  4. *Tree density & spawn canopy guard:* Switching the tree grid from `6×6` to `5×5` (jitter `0..=2`, still `>= 3` block minimum trunk spacing) increased forest density cleanly above `4×` plains. `fixture_09_spawn_helper` caught a nearby oak canopy overhanging spawn head height `(0, 70, 0)`; updating `find_spawn` to reject any column within `±2` blocks of a tree trunk (`has_tree_overhang_at`) guarantees clear open air for both feet and head.
- **No deviations from brief requirements.** All public API items, pure-function guarantees, and acceptance gates were met directly.

## 3. Acceptance Gate & Test Inventory

Exact commands run (all green, zero warnings, `unsafe_code = "forbid"`, `missing_docs = "warn"`):
```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run --release -p zc-terrain --example bench_terrain
```

**Test count: 11 passed, 0 failed, 0 ignored** (`crates/zc-terrain/tests/terrain_tests.rs`):
1. `fixture_01_determinism_order_and_seed` — 5×5 chunks forward vs. reverse order -> identical `world_hash()` & `TerrainStats`; different seed -> different hash.
2. `fixture_02_chunk_alone_equals_region` — chunk `(2, -3)` and `(-4, -2)` alone vs. inside 7×7 reverse-order region across 2 seeds -> byte-identical blocks and heightmaps.
3. `fixture_03_height_continuity_and_distribution` — 16×16-chunk continuity (`max |Δh| <= 8`, `|Δh| > 3` <= 1%) and height/ocean sanity.
4. `fixture_04_layers_water_and_lava` — bedrock at `y = -64`, water bounds, lava `<= -45`, biome-matching surface blocks.
5. `fixture_05_biomes_and_tree_density` — 32×32-chunk biome shares `>= 5%` each; desert sand & 0 trees; forest trees `> 4×` plains.
6. `fixture_06_ores_depth_ordering_and_bounds` — 16×16-chunk ore counts `> 0`, `coal > iron > gold > diamond`, diamond `< y = 0`, below surface.
7. `fixture_07_caves_guards_and_lighting_integration` — cave air fraction in bounds, bedrock & ocean-floor guards, surface-mouth cap, `zc-lighting` relight (deep cave sky `0`, open surface sky `15`).
8. `fixture_08_trees_structure_and_guards` — complete trunks (`4..=6`) + leaf canopies, no trees in water/desert/rocky hills, leaves never overwrite terrain.
9. `fixture_09_spawn_helper` — deterministic dry solid-backed spawn with open air at feet & head across 5 seeds.
10. `fixture_10_extreme_coordinates_no_panic` — `±1_000_000`, `i32::MAX / 2`, `i32::MAX`, `i32::MIN` without panic.
11. `contract_config_sanitization_dirty_and_replace` — config clamping/NaN fallback, dirty marking (16 sections), chunk replacement semantics.

## 4. Benchmark, Fixture Hashes & Measured Statistics

**Machine provenance:** Sandbox VM — `Intel(R) Xeon(R) Platinum 8481C`, 2 vCPU, Linux `6.12.105+`, `rustc 1.100.1` (`--release`). **Not** the owner's Ryzen 5 3400G / Vega machine.

**Fixed seed:** `0x5a43523220260001` (`6504132662094331905`), `TerrainConfig::default()`, `find_spawn() = (0, 69, 0)`.

| Workload | Elapsed | ms/chunk | World Memory Estimate |
|---|---:|---:|---:|
| 5×5 (25 chunks) | `124.049 ms` | `4.962 ms` | `1,975,464 B` (`1.88 MiB`) |
| 9×9 (81 chunks) | `402.222 ms` | `4.966 ms` | `6,366,024 B` (`6.07 MiB`) |
| 16×16 (256 chunks) | `1,245.686 ms` | `4.866 ms` | — |

**5×5 Fixed-Seed Fixture Hashes:**
- `terrain_blocks_hash` (self-contained FNV-1a over sorted chunks × YZX `BlockStateId` u16 LE — independent of `zc-world` internal hash layout): **`0x4ae178d89f8b0698`**
- `world.world_hash()` (using the R2 `zc-world` test double): **`0x4527c2ba4106d25e`**

**16×16-Chunk (256 chunks, `x, z in -128..128`) Measured Statistics:**
- **Heights:** `min = 44`, `mean = 63.97`, `max = 99`, `below_sea = 27.83%`.
- **Continuity:** `max |Δh| = 3`, pairs with `|Δh| > 3`: `0 / 130,560` (`0.0000%`).
- **Biomes:** `Ocean = 27.8%`, `Plains = 23.1%`, `Forest = 24.5%`, `Desert = 17.3%`, `RockyHills = 7.2%`.
- **Caves:** `carved_cave_air = 656,234`, `lava_blocks = 58,016`, `underground_vol = 8,264,215`, `cave_air_frac = 7.94%`.
- **Ores:**
  - Coal: `23,378` (`91.32 / chunk`)
  - Iron: `13,407` (`52.37 / chunk`)
  - Gold: `3,555` (`13.89 / chunk`)
  - Diamond: `1,179` (`4.61 / chunk`)
- **Trees:** `276` trunks (`1.08 / chunk` across all biomes including ocean/desert/rocky), `15,869` tree blocks.

## 5. ASCII Visual Sanity Maps (Fixed Seed `0x5a43523220260001`)

### ASCII Heightmap (64×64 chars, 1 char = 4×4 cols, `x/z in -128..128`)
Legend: `~` deep ocean (<55), `-` shallow (<63), `.` low (63..66), `:` plains (67..72), `+` hills (73..78), `#` highland (79..86), `^` rocky (87..96), `M` peak (97+)

```text
::::::::::::::::::::::::::::::::::::::::::::.--~~~~~~~~~~~~~~~~-
:::::::::::::::::::::::::::::::::::::::::::.---~~~~~~~~~~~~~~~~-
::::::::::::::::::::::::::::::::::::::::..----~~~~~~~~~~~~~~~~~-
:::::::::::::::::::::::::::::::::::::::.-----~~~~~~~~~~~~~~~~~~~
::::::::::::::::::::::::::::::::::::::.----~~~~~~~~~~~~~~~~~~~~~
:::::::::::::::::::::::..:::::::::::::.--~~~~~~~~~~~~~~~~~~~~~~~
:::::::::::::::::::::.....:::::::::::.--~~~~~~~~~~~~~~~~~~~~~~~~
:::::::::::::::::::........::::..::...--~~~~~~~~~~~~~~~~~~~~~~~~
:::::::::::::::::::..................--~~~~~~~~~~~~~~~~~~~~~~~~~
::::::::::::::::..::................---~~~~~~~~~~~~~~~~~~~~~~~~~
::::::::::::::::::.:.........--....---~~~~~~~~~~~~~~~~~~~~~~~~~~
:::::::::::::::.::...........---------~~~~~~~~~~~~~~~~~~~~~~~~~~
:::::::::::::::::...........---------~~~~~~~~~~~~~~~~~~~~~~~~~~~
:::::::::::::::::...........--------~~~~~~~~~~~~~~~~~~~~~~~~~~~~
:::::::::::::::::...........-------~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
:::::::::::::.:::............----~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
:::::......::................---~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
:::::........................---~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
:::::.........................--~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
::::.:::......................---~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
::::.:::::..:.................---~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
::::::::::....................---~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
:::::::::::...................----~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
::::::::::::....................---~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
::::::::::::.....................---~~~~~~~~~~~~~~~~~~~~~~~~~~~~
:::::::::.....................:::.---~~~~~~~~~~~~~~~~~~~~~~~~~~~
:::::::::....--.......-......:::::.---~~~~~~~~~~~~~~~~~~~~~~~~~~
:::::::::...---..............::::::.---~~~~~~~~~~~~~~~~~~~~~~~~~
::::::::....---...::.........::::::..----~~~~~~~~~~~~~~~~~~~~~~~
:::::::::........:::.........:::::::..-----~~~~~~~~~~~~~~~~~~~~~
::::::::::....::::::::.......:::::::....----~~~~~~~~~~~~~~~~~~~-
.:::::::::...:::::::::.........:::::.....----~~~~~~~~~~~~~~~----
.:::::::::...:::::::::.........:::::......---~~~~~~~~~~~~~~-----
..::::::::.::::::::::..........::::::.....---~~~~~~~~~~~~~-----.
...::::::::::::+++:::::::::....::::::::...----~~~~~~~~~~------..
...:::::::::+++###++::::::::......:::::...-----~~~~~~~-------...
...:::::::::+######+++++++:::.....:::::....-----~~~~--------....
::::::::::::+##########+++++:::...:::::.....----------------....
::::::::::::+###############+++::.:::::......---------------....
::::::::::::+#######^^^^^^#####+::::::::........------------....
::::::::::::++#####^^^^^^^^^^^##+::::::::.........-----------...
::::::::::::++++###^^MMMM^^^^^^#+::::::::::........----------...
:::::::::::::::+++##^MMM^^^^MM^#++::::::::::.......----------...
:::::::::::::::::++#^MMM^^^MMM^^#+::::::::::........---------...
::::::::::::::::::++^^MM^^MMMMM^#+::::::::::.........----......:
:::::++:::::::::..:+#^MMM^MMMMM^#+::::::::::...........-......::
:::::::::::::::....:+#^M^^^MMM^^#:::::::::::.................:::
:::::::::::::::.....:+^^^^^MMM^#+:::::::::::::::.............:::
::::::::::::::::.....:#^^^^MMM^#+::::::::::::::::::..........:::
::::::::::::::::......+#^^^MMM^#+:.:::::::::::::::::....:::...::
::::::::::::::::......:+#^^MM^^+::.:::::::::::::::::::::::::..::
::::::::::::::::.......+#^^^^^#+::.::::::::::::::...::::::::::::
::::::::::::::::.......:#^^^^^+:::.:::::::::::::::..::::::::::::
:::::::::::::::::......:+^^^^#+:::::::::::::::::::::::::::::::::
.:::::::::::::::::.....:+#^^^#+:::::::::::::::::::::::::::::::::
.::::::::::::::::::....:+##^^#+::::::::+++:::::::::::::::::::::.
.::::::::::::::::::.....:+####+::::::::++:::::::::::::::::::::..
.::::::::::::::.:::.....::++++:::::::::::::::::::::::::::::::::.
:::::::::::::::.::.......:::++::::::+::::::::::::::::::::::::::.
::::::::::::::..::::.....:::::::::::::::::::::::::::::::::::::::
::::::::::::::..::::::::::::::::::::::::::::::::::::::::::::::::
:::::::::::::::::::::::::::::::::::::::::::::::::::::.::::::::::
:::......:::::::::::::::::::::::::::::::::::::::::::..::::::::::
::......:::::::::::::::::::::::::::::::........:::::..::::::::::
```

### ASCII Biome Map (64×64 chars, 1 char = 4×4 cols, `x/z in -128..128`)
Legend: `~` Ocean, `.` Plains, `T` Forest, `D` Desert, `^` RockyHills

```text
...............................DDDDDDDDDD^^^^~~~~~~~~~~~~~~~~~~~
..............................DDDDDDDDDD^^^^~~~~~~~~~~~~~~~~~~~~
............................DDDDDDDDDDDD^^~~~~~~~~~~~~~~~~~~~~~~
..........................DDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~~~
........................DDDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~~~~
.....................DDDDDDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~~~~
..................DDDDDDDDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~~~~~
...............DDDDDDDDDDDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~~~~~
.............DDDDDDDDDDDDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~~~~~~
............DDDDDDDDDDDDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~~~~~~~
...........DDDDDDDDDDDDDDDDDD~~DDDD~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
..........DDDDDDDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
.........DDDDDDDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
........DDDDDDDDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
........DDDDDDDDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
.......DDDDDDDDDDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
D.....DDDDDDDDDDDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
......DDDDDDDDDDDDDDDDDDDDDDD~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
......DDDDDDDDDDDDDDDDDDDDD...~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
.......DDDDDDDDDDDDDDDDDDD....~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
.......DDDDDDDDDDDDDDDDDD.....~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
........DDDDDDDDDDDDDDDD......~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
.........DDDDDDDDDDDDDD.......~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
..........DDDDDDDDDDD...........~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
...........DDDDDDDDD.............~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
............DDDDDDD...............~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
.............~~DDD....~............~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
TT..........~~~.....................~~~~~~~~~~~~~~~~~~~~~~~~~~~~
TTTTT.......~~~......................~~~~~~~~~~~~~~~~~~~~~~~~~~~
TTTTTT................................~~~~~~~~~~~~~~~~~~~~~~~~~~
TTTTTTT.........DDDDD...................~~~~~~~~~~~~~~~~~~~~~~~~
TTTTTTTTT.....DDDDDDDDDD.................~~~~~~~~~~~~~~~~~~~~~~~
TTTTTTTTTT...DDDDDDDDDDDDD......T.........~~~~~~~~~~~~~~~~~~~~~~
TTTTTTTTTTTTDDDDDDDDDDDDDDDD..............~~~~~~~~~~~~~~~~~~~~~T
TTTTTTTTTTTDDDDD^DDDDDDDDDDDD.............~~~~~~~~~~~~~~~~~~~~TT
TTTTTTTTTTTD^^^^^^^DDDDDDDDDDD............~~~~~~~~~~~~~~~~~~~TTT
TTTTTTTTTTTT^^^^^^^^^^^^^^^^DDD...........T~~~~~~~~~~~~~~~~~TTTT
TTTTTTTTTTTT^^^^^^^^^^^^^^^^^DD...........TT~~~~~~~~~~~~~~~~TTTT
TTTTTTTTTTTT^^^^^^^^^^^^^^^^^^^D..........TTT~~~~~~~~~~~~~~~TTTT
TTTTTTTTTTTT^^^^^^^^^^^^^^^^^^^^..........TTTTTT~~~~~~~~~~~~TTTT
TTTTTTTTTTTTT^^^^^^^^^^^^^^^^^^^^........TTTTTTTTT~~~~~~~~~~~TTD
TTTTTTTTTTTTTT^^^^^^^^^^^^^^^^^^^........TTTTTTTTTT~~~~~~~~~~TDD
TTTTTTTTTTTTTTTT^^^^^^^^^^^^^^^^^.......TTTTTTTTTTT~~~~~~~~~~DDD
TTTTTTTTTTTTTTTTT^^^^^^^^^^^^^^^^.....TTTTTTTTTTTTTT~~~~~~~~~DDD
TTTTTTTTTTTTTTTTTTT^^^^^^^^^^^^^^TTTTTTTTTTTTTTTTTTTT~~~~TTDDDDD
TTTTTTTTTTTTTTTTTTT^^^^^^^^^^^^^^TTTTTTTTTTTTTTTTTTTTTT~TTDDDDDD
TTTTTTTTTTTTTTTTTTTT^^^^^^^^^^^^^TTTTTTTTTTTTTTTTTTTTTTTTDDDDDDD
TTTTTTTTTTTTTTTTTTTTT^^^^^^^^^^^^TTTTTTTTTTTTTTTTTTTTTTDDDDDDDDD
TTTTTTTTTTTTTTTTTTTTT^^^^^^^^^^^^TTTTTTTTTTTTTTTTTTTTTDDDDDDDDDD
....TTTTTTTTTTTTTTTTTT^^^^^^^^^^^TTTTTTTTTTTTTTTTTTTTTDDDDDDDDDD
......TTTTTTTTTTTTTTTTT^^^^^^^^^TTTTTTTTTTTTTTTTTTTTTTDDDDDDDDDD
.......TTTTTTTTTTTTTTTT^^^^^^^^^TTTTTTTTTTTTTTTTTTTTTTDDDDDDDDDD
.........TTTTTTTTTTTTTT^^^^^^^^TTTTTTTTTTTTTTTTTTTTTTTDDDDDDDDDD
...........TTTTTTTTTTTTT^^^^^^^TTTTTTTTTTTTTTTTTTTTTTTDDDDDDDDDD
.............TTTTTTTTTTT^^^^^^^TTTTTTTTTTTTTTTTTTTTTTTTDDDDDDDDD
...............TTTTTTTTT^^^^^^^TTTTTTTTTTTTTTTTTTTTTTTTDDDDDDDDD
................TTTTTTTT^^^^^^TTTTTTTTTTTTTTTTTTTTTTTTTDDDDDDDDD
.................TTTTTTTT^^^^^TTTTTTTTTTTTTTTTTTTTTTTTTTDDDDDDDD
...................TTTTTTTT^^TTTTTTTTTTTTTTTTTTTTTTTTTTTDDDDDDDD
.....................TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTDDDDDDD
.......................TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTDDDDDD
........................TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT..DDDDD
.........................TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT....DDDD
..........................TTTTTTTTTTTTTTTTTTTTTTTTTTTT......DDDD
```

## 6. Guide Gaps

1. **`zc-world.md` — `World::world_hash()` byte stream layout unspecified:** The guide states `world_hash()` is a 64-bit FNV-1a canonical little-endian stream, but does not specify the exact field ordering or encoding (e.g. whether heightmaps are hashed, whether light nibbles are packed or unpacked). Consequently, the test double's `world_hash()` (`0x4527c2ba4106d25e`) will likely differ from the real `zc-world`'s `world_hash()` on integration; `bench_terrain` therefore also prints `terrain_blocks_hash` (`0x4ae178d89f8b0698`), which is independent of `zc-world`'s internal hash layout.
2. **`zc-world.md` — `ChunkPos::min_block_x()` / `min_block_z()` overflow semantics unspecified:** The guide does not document whether `min_block_x()` wraps or panics on `i32` overflow near `i32::MAX`/`i32::MIN`. `zc-terrain` avoids calling `min_block_x()`/`min_block_z()` and lifts `ChunkPos` to `i64` directly so extreme-coordinate tests never overflow-panic.
3. **`zc-world.md` — `World::memory_bytes()` exact formula unspecified:** Mentions `HashMap` table capacity + loaded columns + dirty `BTreeSet` estimate without exact constants. Only affects test-double memory estimates.
4. **`zc-registry.md` — Missing terrain palette blocks (requested by brief):** For richer biomes in future stages, the 25-state builtin palette currently lacks: `snow_block`, `snow_layer`, `ice`, `sandstone` (desert subsoil), `clay`, `tall_grass`, `flowers`, `cactus`, `dead_bush`, `birch_log`/`birch_leaves`, `spruce_log`/`spruce_leaves`, `deepslate`, `granite`/`diorite`/`andesite`, and `copper`/`redstone`/`lapis`/`emerald` ores.

## 7. Guide Defects

- None blocking integration. All documented types, method signatures, constants, and builtin property values in `zc-registry.md`, `zc-world.md`, and `zc-lighting.md` were internally consistent and sufficient to build `zc-terrain` without inventing any undocumented API.

## 8. Known Limits

- Restricted to the 25 builtin block states (no snowy/icy biomes, no desert sandstone layer, no vegetation clutter, oak trees only).
- No rivers, structures (villages/dungeons), or multi-threaded chunk-building wrapper yet (though `TerrainGenerator` is pure and `Clone`, ready for parallel worker threads later).
- Verified only against the R2 test doubles in this sandbox; final integration verification against the real R0/R1 crates and on the owner's Ryzen 5 3400G / Vega Windows machine is the next step.

## 9. Next-Stage Contract Inputs for `zc-meshing`

- `zc-terrain::TerrainGenerator::generate_chunk` leaves both `motion_blocking` and `light_blocking` heightmaps freshly computed and marks all 16 sections of the inserted chunk dirty (`world.mark_chunk_dirty(pos)`).
- Callers must run `LightEngine::relight_chunks` before `zc-meshing` consumes `world.consume_dirty()` and calls `world.build_section_snapshot(spos)`.
- Upper air sections above `max(surface_y, sea_level)` (and above tree canopies) remain collapsed (`ChunkSection::is_empty() == true`, 0 heap bytes), so `zc-meshing` can skip empty sections in O(1).

## 10. Integration verification (Muse, real R0/R1 crates)

Test doubles discarded; `crates/zc-terrain` dropped next to the real
`zc-registry`/`zc-world`/`zc-lighting`. It compiled against the real crates
with zero API changes — third consecutive guides-only stage to integrate
cleanly. Integration fixes were lint-only under the real workspace pedantic
lints (crate-level `cast_precision_loss`/`many_single_char_names` allows with
rationale for noise math, `#[must_use]`, doc backticks, two
`too_many_lines` allows on cohesive passes, test/bench statistics allows).

Verified locally (cargo/rustc 1.100.1, this VM): `cargo fmt --check` clean,
`cargo clippy --workspace --all-targets -- -D warnings` clean,
`cargo test --workspace` 44/44 (11 terrain + 16 lighting + 5 registry +
12 world). Release bench here: 5x5 chunks 180 ms (7.20 ms/chunk), 9x9
567 ms (7.00 ms/chunk), 16x16 1,749 ms (6.83 ms/chunk); Neon Xeon sandbox
measured 4.96 ms/chunk. Neither is the owner's Ryzen 5 3400G/Vega.
`terrain_blocks_hash` reproduced exactly: `0x4ae178d89f8b0698`, and all
16x16 statistics (heights, biome shares, cave fraction, ore counts, trees)
matched the sandbox numbers digit for digit. Real `world_hash()` for the
5x5 fixture is `0x483889da8c490151` (the double's differed, as the report's
Guide Gap 1 predicted; the blocks hash is the cross-machine fixture).

Tuning observations for later, not blockers: deep lava volume is generous
(58,016 blocks over 256 chunks) and diamond abundance (4.61/chunk) is
richer than Minecraft; both are config-scale knobs if the owner wants a
scarcer world.
