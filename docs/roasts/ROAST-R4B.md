# R4b Mini-Roast Report: `zc-render` Resource-Pack Loader & Bundled Kenney CC0 Pack

**Reviewer:** Neon (adversarial mini-roast gate before R5)  
**Date:** 2026-12-24  
**Scope:** `crates/zc-render` (source + `assets/packs/kenney-voxel-cc0`), `docs/guides/zc-render.md`, `docs/guides/zc-meshing.md`, `docs/ARCHITECTURE.md`, `docs/research/R4B-RESOURCE-PACK-RESEARCH.md`.  
**No GPU / FPS claims:** Verified headless on CPU only; owner Ryzen 5 3400G + Vega visual run remains the visual verdict.

---

## 1. Licence & Provenance Audit

| Check | Result | Evidence / Notes |
|---|---|---|
| Bundled `LICENSE` | **Verified locally** | `crates/zc-render/assets/packs/kenney-voxel-cc0/LICENSE` (600 B, FNV-1a `0xb3f65f087875b30e`) is Kenney's verbatim `License.txt` for `Voxel pack (base)` declaring CC0 (`http://creativecommons.org/publicdomain/zero/1.0/`), personal & commercial use permitted, attribution optional. |
| Mapping table vs files | **Verified exact 1:1** | `pack.toml`, `CREDITS.md`, and `tiles/` all match 17/17 PNGs (`71,240` B total PNGs; `76,096` B pre-roast pack total), zero orphan files, zero missing files, 11/28 unmapped tiles fall back procedurally. |
| PNG chunk / metadata audit | **Clean** | All 17 PNGs are `128×128` RGBA8 with strictly `IHDR, IDAT, IEND` chunks and zero `tEXt`/`iTXt`/`zTXt` copyright, Mojang, or ShareAlike tags. Artwork is consistent flat-shaded 128×128 Kenney vector-rendered style (not 16×16 Mojang pixel art). |
| Public MIT/Apache-2.0 redistribution & commercial safety | **Safe (conditional on upstream parity)** | CC0-1.0 has zero ShareAlike, zero GPL copyleft, zero mandatory attribution, and zero commercial restriction. Bundling unmodified PNGs alongside MIT/Apache-2.0 Rust code introduces no licence contamination. |
| Upstream archive byte-hash parity | **Unverifiable offline (flagged)** | This sandbox did not download `kenney_voxel-pack.zip` from `kenney.nl`, so SHA-256 parity against the live upstream zip cannot be independently confirmed here. A deterministic FNV-1a integrity guard (`test_29`) now locks the 17 bundled PNGs (`0xefc6b456d463732f`) and `LICENSE` (`0xb3f65f087875b30e`) against silent drift in-repo. |
| `LICENSE` legalcode completeness | **Minor (informational)** | Upstream Kenney `License.txt` is a 22-line summary pointing to `creativecommons.org/publicdomain/zero/1.0/` rather than the full CC0-1.0 legalcode text; standard for Kenney packs and left verbatim. |

---

## 2. Findings by Severity

### Critical

- **C1 — Symlink & canonical path-containment escape in `load_resource_pack`** (`crates/zc-render/src/resource_pack.rs:390-412`, `574-608`)  
  `validate_relative_tile_path` checked lexical components (`..`, `/`, `\`), but `load_resource_pack` passed `dir.join(rel_path)` straight to `fs::read` (and `dir.join("pack.toml")` straight to `fs::read_to_string`). A hostile pack with a symlink file (`tiles/stone.png -> /etc/passwd`), symlink directory (`tiles -> /outside`), or symlink `pack.toml` bypassed lexical validation and read files outside the pack folder.  
  **Fix:** Canonicalize `pack_root = fs::canonicalize(dir)`, walk every component of `pack.toml` and each tile path with `fs::symlink_metadata` rejecting any symlink, verify `fs::canonicalize(&cur).starts_with(&pack_root)`, and require `meta.file_type().is_file()` (rejecting directories/FIFOs/devices). Added `test_25` (file, dir, and manifest symlink escapes on Unix).

- **C2 — Unbounded file reads & uncapped PNG decode memory (OOM / decompression bomb)** (`crates/zc-render/src/resource_pack.rs:391, 409, 444-484`)  
  `fs::read_to_string` and `fs::read` loaded arbitrarily large `pack.toml` or `.png` files completely into RAM before validation. `png::Decoder::new` used default limits (`64 MiB` per tile) despite `MAX_TILE_SIZE = 256` (`256×256×4 = 256 KiB`). Furthermore, `out.copy_from_slice(&pixels)` at line `503` could panic if a malformed frame produced mismatched `out_info` dimensions or non-8-bit output.  
  **Fix:** Added `MAX_MANIFEST_BYTES = 64 KiB`, `MAX_TILE_FILE_BYTES = 2 MiB`, and `MAX_PNG_DECODE_BYTES = 2 MiB`; bounded file reads with `File::open` + `Read::take(limit + 1)` returning `ResourcePackError::FileTooLarge`; switched to `png::Decoder::new_with_limits`; verified `buf_size <= MAX_PNG_DECODE_BYTES`, `out_info.width == width && out_info.height == height`, `out_info.bit_depth == png::BitDepth::Eight`, and `pixels.len() == 256` before copy (zero panic surface). Added `test_24` and `test_26`.

### Major

- **M1 — Severe double-tinting on pre-tinted Kenney `grass_top.png`, `leaves_transparent.png`, and `water.png`** (`crates/zc-render/src/shader.wgsl:103-105`, `crates/zc-render/assets/packs/kenney-voxel-cc0/pack.toml`)  
  Pixel audit proved `dirt_grass.png` top 16 rows have mean sRGB `(46.6, 206.8, 114.4)` (untinted in shader), matching `grass_top.png` mean sRGB `(45.6, 202.5, 112.1)`. Multiplying `grass_top.png` by `tint_color(1) = (0.195, 0.571, 0.073)` collapses it to sRGB `(17, 158, 28)` (−93% blue, −81% red, −43% green), creating a harsh colour seam on every grass block. `leaves_transparent.png` `(38.4, 172.1, 95.0)` collapses to muddy sRGB `(7, 115, 17)`, and `water.png` `(171.7, 229.4, 248.8)` shifts to `(34, 123, 218)`.  
  **Fix:** Minimal per-tile tint opt-out via optional `[tint]` section in `pack.toml` (`<tile_name> = true | false`, default `true`), stored as `untinted_tile_mask: u32` on `ProceduralAtlas` (default `0` for `ProceduralAtlas::generate()`), passed in `FrameUniforms::atlas_params.x` (`vec4<u32>`), and applied in `shader.wgsl` (`select(tint_color(...), vec3(1.0), untinted)`). Set `grass_top = false`, `oak_leaves = false`, `water = false` in `kenney-voxel-cc0/pack.toml` and updated `CREDITS.md`. Added `test_28` (plus `test_05` naga validation).

- **M2 — Cross-platform path traversal gaps (Windows drive letters, colons/ADS, control chars)** (`crates/zc-render/src/resource_pack.rs:574-608`)  
  On Unix, `Path::new("C:stone.png")` and `Path::new("C:/Windows/win.ini")` parse `C:` as `Component::Normal`, bypassing `Component::Prefix` checks. Colons (Windows ADS `file.png:stream`) and NUL/control characters were also not explicitly rejected at manifest parse time.  
  **Fix:** `validate_relative_tile_path` now rejects leading `/`, `\`, `:`, NUL/control characters, `..`, `RootDir`, and `Prefix` uniformly on all OSes. Added `test_25`.

- **M3 — `pack.toml` hand-parser bugs (duplicate `[pack]` keys, duplicate sections, unescaped inner quotes, trailing header garbage, UTF-8 BOM)** (`crates/zc-render/src/resource_pack.rs:261-336, 525-572`)  
  Duplicate `name`/`license`/`author`/`source` in `[pack]` silently overwrote earlier values (a licence-audit hazard); duplicate `[pack]`/`[tiles]` headers were accepted; `name = "foo" garbage "` silently parsed as `foo" garbage ` because `parse_manifest_value` did not reject unescaped `"` inside quoted strings; `[pack] trailing` produced a misleading `key = value` error; Windows UTF-8 BOM (`\u{feff}`) on line 1 broke `[pack]`.  
  **Fix:** Hardened `ResourcePackManifest::parse` to strip optional leading UTF-8 BOM, reject duplicate `[pack]` keys, duplicate section headers, malformed section headers, and unescaped inner quotes. Added `test_24`.

- **M4 — Missing manifest versioning (`format_version`) and `wasm32` / adapter in-memory loader seam** (`crates/zc-render/src/resource_pack.rs:231-242, 387-434`)  
  `pack.toml` had no schema version field for future animated strips/PBR extensions, and `load_resource_pack(&Path)` coupled `std::fs` directly with PNG decoding/atlas building, blocking `wasm32` browser builds and future zip or Minecraft-layout pack adapters.  
  **Fix:** Added `MANIFEST_FORMAT_VERSION = 1`, optional `format_version = 1` in `[pack]` (default `1`, rejecting `0` or `> 1` with `ResourcePackError::UnsupportedFormatVersion`), and `load_resource_pack_from_memory(manifest_toml, read_tile_bytes)` as a pure `std::fs`-free core seam. Added `test_24` and `test_28`.

- **M5 — `TILE_NAMES` ↔ `zc_meshing::tiles::*` positional drift risk** (`crates/zc-render/src/resource_pack.rs:53-82`)  
  `TILE_NAMES` relied on implicit positional index agreement with `zc_meshing::tiles::*`; reordering tile IDs without changing `BUILTIN_TILE_COUNT` would silently mis-map tiles.  
  **Fix:** Added a compile-time `const _: ()` assertion locking every single `zc_meshing::tiles::*` constant (`0..=27`) to its exact index in `TILE_NAMES` and verifying `BUILTIN_TILE_COUNT <= 32`.

### Minor

- **m1 — Stale API documentation in `docs/guides/zc-render.md` & undocumented `ViewerArgs` `Copy` drop** (`docs/guides/zc-render.md:141, 152, 239-256, 350`)  
  Guide listed nonexistent `AtlasMipLevel::{tile_size, tile_pad}`, `const fn hash_seed_text`, and outdated `SeedController` methods (`current_seed`, `current_label`, `status`, `new(seed, label)`, `submit_edit() -> Result<u64, _>`). Also, R4b dropped `Copy` from `ViewerArgs` (justified by `Option<PathBuf>`) without recording it in §9 Versioning.  
  **Fix:** Reconciled all signatures and documented R4b / R4b-roast API changes in `docs/guides/zc-render.md`.

- **m2 — `viewer.rs` initialized `EventLoop::new()` before loading `--resource-pack`** (`crates/zc-render/examples/viewer.rs:557-579`)  
  Passing a bad `--resource-pack` path initialized OS windowing first (failing with a display-server error instead of the pack error on headless systems).  
  **Fix:** Moved `load_resource_pack` ahead of `EventLoop::new()` in `examples/viewer.rs`.

- **m3 — Unnecessary procedural tile generation for replaced tiles** (`crates/zc-render/src/resource_pack.rs:398-403`)  
  `load_resource_pack` generated all 28 procedural tiles before overwriting mapped ones.  
  **Fix:** Skip `generate_tile_pixels(id)` when `manifest.tiles.contains_key(&id)`.

- **m4 — Opaque Kenney `water.png` (`alpha = 255`) in the fluid pass** (`crates/zc-render/assets/packs/kenney-voxel-cc0/tiles/water.png`)  
  Upstream Kenney `water.png` is fully opaque (`alpha = 255`), so it renders opaque in `fs_translucent` (depth-write off, back-to-front sorted). Kept unmodified to preserve 100% verbatim CC0 assets and documented in `CREDITS.md` and `docs/guides/zc-render.md`.

- **m5 — `R4B-RESOURCE-PACK-RESEARCH.md` pack size wording** (`docs/research/R4B-RESOURCE-PACK-RESEARCH.md:10`)  
  Lists `71,240 bytes total`, which is the exact sum of the 17 PNGs (including `LICENSE`, `CREDITS.md`, `pack.toml`, total directory size was `76,096` B pre-roast). Noted here; research report left untouched.

---

## 3. API & Behaviour Changes (Explicit Call-Outs)

- **Preserved:** Procedural default (`ProceduralAtlas::generate()`, `untinted_tile_mask() == 0`) and `--resource-pack <dir>` CLI behaviour are 100% preserved.
- **Zero new dependencies added.**
- **Justified API additions / enum & struct updates:**
  - `ViewerArgs`: dropped `Copy` in R4b when `resource_pack: Option<PathBuf>` was added (now documented in `docs/guides/zc-render.md` §9).
  - `ResourcePackError`: added `FileTooLarge { path, max_bytes }` and `UnsupportedFormatVersion { version, max_supported }` (security and forward-compatibility gate).
  - `ResourcePackManifest`: added `pub format_version: u32`, `pub tint_overrides: BTreeMap<u16, bool>`, and `pub fn untinted_tile_mask(&self) -> u32`.
  - `ProceduralAtlas`: added `pub const fn untinted_tile_mask(&self) -> u32` and `pub const fn is_tile_tinted(&self, tile_id: u16) -> bool`.
  - New exports: `load_resource_pack_from_memory`, `MANIFEST_FORMAT_VERSION`, `MAX_MANIFEST_BYTES`, `MAX_TILE_FILE_BYTES`, `MAX_PNG_DECODE_BYTES`.

---

## 4. Deferred Items (with Reasons)

1. **Animated tile strips (`water`, `lava`, `torch`, `lantern`)**: Deferred beyond R4b; `format_version = 1` reserves the schema upgrade path (`format_version = 2`) without complicating R4b's static 28-tile atlas.
2. **Minecraft-format (`assets/minecraft/textures/block/*.png`) zip/folder adapter**: Deferred; `load_resource_pack_from_memory` provides the clean seam so a future adapter can translate Minecraft filenames into a `ResourcePackManifest` + byte reader without modifying `zc-render`'s core loader.
3. **Moving `TILE_NAMES` to `zc-meshing`**: Deferred to avoid cross-crate churn outside `zc-render` in this mini-roast; compile-time `const` assertions in `resource_pack.rs` eliminate silent drift in the meantime.
4. **Optional per-tile alpha override in `pack.toml` for opaque third-party water**: Deferred; keeping Kenney's `water.png` unmodified preserves upstream fidelity, and owner Vega visual run will decide if translucent override is wanted.
5. **Live upstream SHA-256 verification against `kenney.nl`**: Deferred to owner/Muse with network access to `kenney.nl/assets/voxel-pack`.

---

## 5. Verification Results

**Test-double disclosure:** Because the roast package contains only `crates/zc-render/` without sibling workspace crates, verification was executed in an external temporary workspace harness using minimal labelled test doubles for `zc-registry`, `zc-world`, `zc-meshing`, `zc-lighting`, and `zc-terrain` matching the exact R3/R4 binary contract. None of those test doubles are included in the delivered zip, and `crates/zc-render/Cargo.toml` is unchanged for drop-in integration into the real workspace.

| Command | Result |
|---|---|
| `cargo fmt -p zc-render -- --check` | **PASS** (exit 0, zero diffs) |
| `cargo clippy --no-deps -p zc-render --all-targets -- -D warnings -W clippy::pedantic` | **PASS** (exit 0, 0 warnings) |
| `cargo test -p zc-render` | **PASS** (`0` unit + `29` integration + `1` doc-test = **30 passed, 0 failed**) |
| `cargo build --release -p zc-render --example viewer` | **PASS** (exit 0, optimized release binary built cleanly) |
| `./target/release/examples/viewer --help` | **PASS** (exit 0, prints full usage including `--resource-pack <dir>`) |
| `./target/release/examples/viewer --resource-pack /nonexistent/dir` | **PASS** (exit 1, prints clean pack-load error immediately before event loop init) |

**Not verified:** GPU rendering, visual output, and FPS on Ryzen 5 3400G + Vega iGPU (no GPU in sandbox; deferred to owner Vega run).
