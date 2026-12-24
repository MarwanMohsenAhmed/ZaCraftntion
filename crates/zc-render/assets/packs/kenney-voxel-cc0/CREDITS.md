# Credits & Tile Mapping — Kenney Voxel Pack (CC0)

- **Pack:** Voxel Pack (base)
- **Author:** Kenney Vleugels for Kenney (`https://kenney.nl`)
- **Primary Source:** https://kenney.nl/assets/voxel-pack
- **Licence:** Creative Commons Zero v1.0 Universal (`CC0-1.0`)
- **Licence URL:** https://creativecommons.org/publicdomain/zero/1.0/
- **Verbatim Licence File:** [`LICENSE`](./LICENSE)
- **Modifications:** None — all 17 bundled PNG files under `tiles/` are unmodified `128×128` RGBA8 PNGs from the upstream CC0 pack. Downsampling to `16×16` occurs at runtime inside `zc-render`.

## Tile Mapping Table (17 Mapped / 11 Procedural Fallback)

| Tile ID | `zc-meshing` Name | Status | Bundled File (`tiles/`) | Upstream Source Path (`PNG/Tiles/`) |
|---:|---|---|---|---|
| 0 | `missing` | Fallback (procedural) | — | — |
| 1 | `stone` | Mapped | `tiles/stone.png` | `PNG/Tiles/stone.png` |
| 2 | `dirt` | Mapped | `tiles/dirt.png` | `PNG/Tiles/dirt.png` |
| 3 | `grass_top` | Mapped | `tiles/grass_top.png` | `PNG/Tiles/grass_top.png` |
| 4 | `grass_side` | Mapped | `tiles/dirt_grass.png` | `PNG/Tiles/dirt_grass.png` |
| 5 | `sand` | Mapped | `tiles/sand.png` | `PNG/Tiles/sand.png` |
| 6 | `gravel` | Mapped | `tiles/gravel_stone.png` | `PNG/Tiles/gravel_stone.png` |
| 7 | `bedrock` | Fallback (procedural) | — | — |
| 8 | `cobblestone` | Fallback (procedural) | — | — |
| 9 | `oak_log_end` | Mapped | `tiles/trunk_top.png` | `PNG/Tiles/trunk_top.png` |
| 10 | `oak_log_side` | Mapped | `tiles/trunk_side.png` | `PNG/Tiles/trunk_side.png` |
| 11 | `oak_leaves` | Mapped | `tiles/leaves_transparent.png` | `PNG/Tiles/leaves_transparent.png` |
| 12 | `oak_planks` | Mapped | `tiles/wood.png` | `PNG/Tiles/wood.png` |
| 13 | `glass` | Mapped | `tiles/glass.png` | `PNG/Tiles/glass.png` |
| 14 | `water` | Mapped | `tiles/water.png` | `PNG/Tiles/water.png` |
| 15 | `lava` | Mapped | `tiles/lava.png` | `PNG/Tiles/lava.png` |
| 16 | `coal_ore` | Mapped | `tiles/stone_coal.png` | `PNG/Tiles/stone_coal.png` |
| 17 | `iron_ore` | Mapped | `tiles/stone_iron.png` | `PNG/Tiles/stone_iron.png` |
| 18 | `gold_ore` | Mapped | `tiles/stone_gold.png` | `PNG/Tiles/stone_gold.png` |
| 19 | `diamond_ore` | Mapped | `tiles/stone_diamond.png` | `PNG/Tiles/stone_diamond.png` |
| 20 | `torch_top` | Fallback (procedural) | — | — |
| 21 | `torch_side` | Fallback (procedural) | — | — |
| 22 | `torch_bottom` | Fallback (procedural) | — | — |
| 23 | `lantern_cap` | Fallback (procedural) | — | — |
| 24 | `lantern_side` | Fallback (procedural) | — | — |
| 25 | `glowstone` | Fallback (procedural) | — | — |
| 26 | `redstone_lamp_off` | Fallback (procedural) | — | — |
| 27 | `redstone_lamp_on` | Fallback (procedural) | — | — |

## Rendering Notes

- `grass_top.png`, `leaves_transparent.png`, and `water.png` are pre-tinted upstream; `pack.toml` sets `grass_top = false`, `oak_leaves = false`, and `water = false` under `[tint]` so `zc-render`'s shader skips vertex biome-tint multiplication for those tiles (preserving `grass_top` / `dirt_grass` colour parity and foliage brightness).
- `water.png` is opaque (`alpha = 255`) upstream; it renders as opaque water in the fluid pass without modifying the upstream CC0 PNG.
