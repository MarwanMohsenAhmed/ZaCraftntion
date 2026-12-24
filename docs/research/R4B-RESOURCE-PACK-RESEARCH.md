# R4b Research Report: Open-Source / Freely-Licensed Voxel Texture Packs

**Date:** 2026-12-24  
**Scope:** Primary-source licence verification, 28-tile coverage audit against `zc-meshing/src/tiles.rs`, style & alpha evaluation, share-alike/copyleft risk analysis, and bundle-safe default selection for `zc-render`.

---

## 1. Executive Choice & Rationale

**Chosen Bundle-Safe Default:** **Kenney "Voxel Pack" (base)** by Kenney Vleugels (`CC0-1.0`), bundled unmodified under `crates/zc-render/assets/packs/kenney-voxel-cc0/` (17 mapped tiles, 11 procedural fallback tiles, 71,240 bytes total).

Why Kenney Voxel Pack (`CC0-1.0`) beats every other candidate for a **bundled default** in a public MIT/Apache-2.0 repository:
1. **Unambiguous primary CC0 1.0 licence:** Verified directly on [kenney.nl/assets/voxel-pack](https://kenney.nl/assets/voxel-pack) and verbatim in `License.txt` (`http://creativecommons.org/publicdomain/zero/1.0/`). Zero ShareAlike, zero mandatory attribution, zero commercial restriction, zero "minor exceptions" ambiguity, and 100% original artwork (zero Mojang/vanilla derivation).
2. **Real alpha channels on leaves and glass:** `leaves_transparent.png` has genuine cutout holes and `glass.png` has a transparent interior with frame. Every other CC0/CC-BY candidate had broken or opaque leaves (`OpenGameArt 16x16 Block Texture Set`: opaque `oak_leaves.png`; `Terasology CoreAssets`: opaque `GreenLeaf.png`; `SimplePixel`: `1×1` solid-pixel placeholders for nearly all leaf files).
3. **Standalone full-block tiles (zero overlay compositing):** All 17 mapped tiles — including `grass_side` and all four ores (`coal`, `iron`, `gold`, `diamond`) — are standalone RGBA8 blocks, so they can be bundled 100% unmodified.
4. **Exercises `zc-render`'s downscale policy:** Native `128×128` RGBA8 PNGs validate `zc-render`'s linear-RGB, alpha-weighted 2×2 box downsampling to `16×16` with cutout coverage preservation on `oak_leaves`, while the 11 unmapped tiles validate per-tile procedural fallback.

**Revisit / Local-Pack Trigger:** If a user wants maximum native `16×16` coverage (27/27 non-missing tiles + animated water/lava/torch/lantern) locally without bundling share-alike assets into the engine repository, **REFI Textures** (`CC-BY-SA-4.0`) can be loaded locally via `--resource-pack <dir>`.

---

## 2. Primary-Source Shortlist Table (7 Verified Candidates)

| Pack & Author | Primary Licence & URL | Attribution / Share-Alike Duties | GitHub Redist. / Commercial | Native Size | Coverage (of 28 / 27 excl. `missing`) | Animated Water / Lava / Torch | Mojang Check | Bundle-Safe Default? |
|---|---|---|---|---|---|---|---|---|
| **Kenney Voxel Pack** (Kenney Vleugels) | **CC0-1.0** — [kenney.nl/assets/voxel-pack](https://kenney.nl/assets/voxel-pack), [creativecommons.org/publicdomain/zero/1.0/](https://creativecommons.org/publicdomain/zero/1.0/) | None required (courtesy credit optional); no ShareAlike | **Yes / Yes** | 128×128 PNG (+ SVG) | **17 / 28** (17 / 27) exact standalone | No (static) | Clean original | **YES (Chosen Default)** |
| **SimplePixel** (StarNinjas + `sirrobzeroone`) | **CC0-1.0** — [LICENSE.txt](https://raw.githubusercontent.com/starninjas/SimplePixel/main/LICENSE.txt), [ContentDB](https://content.luanti.org/packages/StarNinjas/simplepixel/) | None required; no ShareAlike (note: 1-line `LICENSE.txt`, not full CC0 legalcode) | **Yes / Yes** | 16×16 PNG (16×256 strips) | **21 / 28** (21 / 27) if overlays composited; **leaves broken (1×1 px)** | **Yes** (all 3: 16f water, 8–16f lava, 16f torch) | Clean pixels (stylistically "inspired by Minecraft Promo Art/Barebones") | Partial — broken 1×1 leaves + overlay compositing required |
| **16x16 Block Texture Set** (ARoachIFoundOnMyPillow) | **CC0-1.0** — [OpenGameArt](https://opengameart.org/content/16x16-block-texture-set) (OGA returned HTTP 403 to direct fetch; corroborated via `nyuuzyou/OpenGameArt-CC0` & mirror `LICENSE.md`) | None required; no ShareAlike | **Yes / Yes** | 16×16 PNG | **12 / 28** (12 / 27) exact; missing water, lava, ores, lights; opaque leaves | No | Clean original | Low coverage (12/27) & opaque leaves |
| **Terasology CoreAssets** (MovingBlocks / Terasology) | **CC-BY-4.0** — [MovingBlocks/Terasology LICENSE_ARTWORK](https://github.com/MovingBlocks/Terasology/blob/develop/LICENSE_ARTWORK), [README.md](https://github.com/MovingBlocks/Terasology/blob/develop/README.md) | Attribution + licence link + change notice; no ShareAlike (**gap:** `CoreAssets` repo has no local `LICENSE` file; parent README cites unverified *"minor exceptions"*) | **Yes / Yes** (with attribution) | 16×16 PNG (`Lava.png` is 256×16 horizontal strip) | **19 / 28** (19 / 27) direct + `Torch.png` proxy; **opaque leaves** | Lava only (256×16 horizontal) | Clean original | Riskier — missing local LICENSE, unverified exceptions, opaque leaves |
| **Luanti / Minetest Game Default** (celeron55 + 31 contributors) | **CC-BY-SA-3.0** (most) + **CC0-1.0** (`gravel`, `glass`) — [mods/default/license.txt](https://github.com/luanti-org/minetest_game/blob/master/mods/default/license.txt), [mods/default/README.md](https://github.com/luanti-org/minetest_game/blob/master/mods/default/README.md) | Per-file attribution (10+ authors), licence link, change notice, **ShareAlike on any modified/composited PNGs** | **Yes / Yes** (under CC BY-SA 3.0) | 16×16 PNG (vertical strips) | **18 / 28** (18 / 27) direct (5 require overlay compositing) | **Yes** (all 3: 16f water, 8–16f lava, 16f torch) | Clean original | **No (ShareAlike)** — user-loadable locally only |
| **REFI Textures** (MysticTempest) | **CC-BY-SA-4.0** — [License.txt](https://github.com/MysticTempest/REFI_Textures/blob/master/License.txt), [README.md](https://github.com/MysticTempest/REFI_Textures/blob/master/README.md) | Attribution (`MysticTempest`), repo + licence link, change notice, **ShareAlike on adaptations** | **Yes / Yes** (under CC BY-SA 4.0) | 16×16 PNG | **27 / 28** (27 / 27) — full non-missing coverage | **Yes** (16f water/lava/torch + 3f lantern) | Clean original ("created from scratch") | **No (ShareAlike)** — best local user-loadable pack |
| **SimpleRP** (elhedran) | **GPL-2.0** for SVGs ([LICENSE](https://github.com/elhedran/SimpleRP/blob/master/LICENSE)); informal README grant for rendered PNGs ([README.md](https://github.com/elhedran/SimpleRP/blob/master/README.md): link back) | SVGs are full GPL-2.0 copyleft; rendered PNG grant lacks formal SPDX exception; no pre-built PNGs in repo | **Yes / Yes** (link-back for PNGs; GPL for SVGs) | SVG (128×128 units) → build to 16–128 px via `resvg`+`pngquant` | **23 / 28** (23 / 27); missing water, lava, redstone lamps | Lantern only (3f); no water/lava | Clean original | **No** — GPL/README ambiguity + missing water/lava + build pipeline needed |

---

## 3. Rejected & Flagged Packs (Do Not Bundle)

| Pack | Source | Reason for Rejection / Flag |
|---|---|---|
| **Isabella II (Minetest Port)** | `minetest-texture-packs/Isabella-II` | **REJECTED (Mojang-derived):** Despite a `CC-BY-3.0` `LICENSE` file, primary file `About Isabella.txt` explicitly states: *"Some textures are based off the work of Mojang"*. |
| **Pixel Perfection Legacy** | `modrinth.com/resourcepack/pixel-perfection-legacy` | **REJECTED (Conflicting licence metadata):** Modrinth badge claims `CC-BY-4.0`, while description quotes original author XSSheep declaring `CC-BY-SA-4.0`. |
| **Pixel Perfection (Minetest Port)** | `minetest-texture-packs/Pixel-Perfection` | **FLAGGED:** `README.md` states `CC-BY-SA-4.0` (ShareAlike), but repo has no standalone `LICENSE` file and lacks provenance documentation. |
| **PixelBOX / IceFlameTexture** | Luanti Forums / ContentDB | **FLAGGED (Licence drift):** Original PixelBOX was `WTFPL`, while derivative `IceFlameTexture` relabels it `CC-BY-4.0`; no canonical upstream repo verified. |
| **Sandbox Style - Terrain Pack** | `screamingbrainstudios.itch.io/sbst-pack` | **UNVERIFIED INVENTORY:** Verified `CC0-1.0` on itch.io page, but distributed as a `.rar` behind an interactive JS checkout; per-tile coverage could not be verified programmatically. |

---

## 4. Share-Alike & Copyleft Warnings

- **CC BY-SA 3.0 / 4.0 (Luanti Default, REFI Textures, Pixel Perfection):** Bundling unmodified PNGs in a dedicated asset folder alongside MIT/Apache-2.0 engine code does not force the Rust engine code to become CC BY-SA (they remain separate works in a collection). **However**, any *adaptation* of those textures — including alpha-compositing Minetest's transparent ore or grass-side overlays onto base stone/dirt, desaturating grass for tinting, or editing pixels — creates a derivative work that **must** be redistributed under CC BY-SA (with per-file author attribution and change notices). Keeping CC BY-SA packs as optional user-loaded local packs (`--resource-pack <dir>`) keeps the main repository licence surface clean.
- **GPL-2.0 (SimpleRP):** `SimpleRP`'s `LICENSE` file is strictly `GPL-2.0`, while the permissive rendered-PNG clause is an informal sentence in `README.md` rather than a formal GPL exception. Vendoring SVGs or modifying them triggers GPL-2.0 obligations.

---

## 5. Coverage Map & Missing Tiles — Bundled Kenney Voxel Pack (CC0-1.0)

`zc-meshing/src/tiles.rs` defines **28 builtin tile IDs (`0..=27`)**:

- **Mapped from Kenney Voxel Pack (17 / 28):**
  1. `stone` ← `tiles/stone.png`
  2. `dirt` ← `tiles/dirt.png`
  3. `grass_top` ← `tiles/grass_top.png` *(note: pre-tinted green; shader grass tint darkens it slightly)*
  4. `grass_side` ← `tiles/dirt_grass.png`
  5. `sand` ← `tiles/sand.png`
  6. `gravel` ← `tiles/gravel_stone.png`
  7. `oak_log_end` ← `tiles/trunk_top.png`
  8. `oak_log_side` ← `tiles/trunk_side.png`
  9. `oak_leaves` ← `tiles/leaves_transparent.png` *(cutout alpha preserved + RGB-dilated + coverage-preserved across mips; pre-tinted green)*
  10. `oak_planks` ← `tiles/wood.png`
  11. `glass` ← `tiles/glass.png` *(transparent interior + frame preserved)*
  12. `water` ← `tiles/water.png` *(note: opaque `alpha = 255` upstream; bundled unmodified)*
  13. `lava` ← `tiles/lava.png`
  14. `coal_ore` ← `tiles/stone_coal.png`
  15. `iron_ore` ← `tiles/stone_iron.png`
  16. `gold_ore` ← `tiles/stone_gold.png`
  17. `diamond_ore` ← `tiles/stone_diamond.png`

- **Missing from Pack → Per-Tile Procedural Fallback (11 / 28):**
  - `0: missing` (engine missing-texture checkerboard)
  - `7: bedrock`
  - `8: cobblestone`
  - `20: torch_top`, `21: torch_side`, `22: torch_bottom`
  - `23: lantern_cap`, `24: lantern_side`
  - `25: glowstone`
  - `26: redstone_lamp_off`, `27: redstone_lamp_on`

---

## 6. Resize / Downscale Policy Rationale

`zc-render`'s `resource_pack` loader enforces a strict, deterministic tile size policy:
- **`16×16` native PNGs:** Loaded verbatim (exact 1:1 pixel fidelity, zero filtering).
- **Larger square power-of-two PNGs (`32×32`, `64×64`, `128×128`, `256×256`):** Iteratively 2×2 box-downsampled in linear RGB space with alpha-weighted colour averaging (and cutout alpha-coverage preservation for `oak_leaves`). Box downsampling is preferred over nearest-neighbour decimation (which drops 63 of every 64 pixels on `128×128` tiles, destroying thin glass borders and ore speckles) and over outright rejection (which would block clean CC0 high-res packs like Kenney Voxel Pack).
- **Rejected (`ResourcePackError::UnsupportedTileSize`):** Non-square PNGs (e.g., raw animation strips), images smaller than `16×16` (e.g., `1×1` broken placeholders), non-power-of-two sizes, and images larger than `256×256` (bounding CPU load time and memory on weak hardware).
