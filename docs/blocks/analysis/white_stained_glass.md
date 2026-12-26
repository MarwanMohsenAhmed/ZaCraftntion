# white_stained_glass — deep analysis (family representative, 16 colours)

## 1. Minecraft spec (Java, dump-verified 26.1)

- 16 blocks `white/orange/.../black_stained_glass` (ids 300–315),
  **1 state each** (no properties), stack 64.
- Hardness 0.3, blast 0.3, no tool effective, hand break 9 ticks
  (0.45 s); drops **nothing** without Silk Touch (loot table empty).
- `filterLight 0`: fully light-transparent like clear glass; emission 0.
- Render: **translucent blended** (unlike clear glass, which is
  alpha-tested cutout). The texture is mostly transparent with a
  coloured tint + border/streaks; faces between two stained-glass
  blocks of the **same colour are culled**, faces against a
  **different colour (or clear glass) are drawn** — the classic
  stained-glass wall look depends on this.
- Map colour: the dye colour family (white = 8 SNOW-ish row per
  dye table) [verify per-colour against map colour table at landing;
  wool table in white_wool.md is the template, glass uses same dye
  rows].
- Sound: glass. Not flammable, not fuel, push normal, spawn-proof
  (transparent), sight: mobs see through it (not sight-opaque)
  [verify: clear glass in tree currently sight_opaque=true, which
  is wrong for both].
- Recipe: **8 glass + 1 dye -> 8 stained glass** (shaped ring,
  dye centre). White needs white dye (bone meal / lily of the
  valley). No un-dyeing.
- **Beacon beam tinting**: stained glass (and panes) in a beacon
  beam recolours it; stacked colours average-mix (each layer
  averages current beam colour with its dye colour). Clear glass
  does not tint. This is the family's identity consumer.
- Stained glass **panes** are 16 separate blocks (connection shape,
  pane-top texture) — separate family wave; recipe 6 stained
  glass -> 16 panes.
- Generation: none natural except stained glass in some structures
  (e.g. igloo/woodland mansion windows use panes mostly) [verify].
- Note-block instrument: hat (glass family) [verify]. Comparator:
  none. Redstone: non-conductor (transparent), pistons push it,
  slime/honey stick normally.

## 2. ZaCraftntion today

- Absent entirely: no states, items, tiles, recipes. Clear glass
  exists (state ~13): opacity 0, Cutout layer, hardness 0.3,
  blast 0.3, Glass sound, drop None (silk-only), spawn_surface
  false — a good template row.
- Mesher culling already implements the exact stained rule:
  `Cutout|Translucent => face iff neighbour not occluding AND
  neighbour_id != block_id` — same-colour culls, different-colour
  draws, for free.
- `RenderLayer::Translucent` exists with its own mesh buffer;
  nothing uses it yet except fluid-adjacent paths [verify render
  pass sorting/blend state for translucent cubes — fluids use
  Fluid layer, so stained glass would be the first true
  translucent cube; sorting artifacts between overlapping
  translucent faces need a visual check on Vega].
- Dyes: only yellow_dye and red_dye items exist; white dye absent,
  so even the white recipe cannot resolve today. Glass item exists.
- No beacon, no Silk Touch, no dye system beyond two dye items.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| 16 colour states/items/tiles | yes | absent | M (mechanical) |
| Translucent blending | blended tint | layer exists, unused by cubes | M (visual verify) |
| Same-colour face cull | yes | already exact in mesher | — |
| Recipe 8 glass + dye -> 8 | yes | dyes 2/16, no white dye | M |
| Silk-only drop | empty loot | clear glass precedent (drop None) | — |
| Beacon beam tint/mix | identity | no beacon | H (consumer) |
| Panes (16) | connection family | absent | separate wave |
| Map colours per dye | dye rows | unset | S |
| Sight transparency | see-through | clear glass wrongly sight_opaque | S (fix both) |

## 4. Plan (dependency order)

1. Descriptor row family like wool: 16 states appended, glass-def
   clone with `RenderLayer::Translucent`, opacity 0, hardness/blast
   0.3, Glass sound, drop None, spawn_surface false,
   sight_opaque false (and fix clear glass to match).
2. Tiles: 16 Faithful `*_stained_glass.png` in both packs
   (verified present in f32 clone); atlas cost 16 tiles — check
   headroom (225/256 at wave 27; family would take it to ~241,
   leaving 15 — atlas strategy decision gets urgent).
3. Items 16 stack-64; dye items for remaining 14 colours (shared
   with wool dyeing wave); recipes 8 glass + dye -> 8 (shaped
   ring approximated by ingredient counts until grid UI).
4. Visual verification: translucent sorting with water behind
   glass, two-colour wall internal faces, Vega screenshot verdict
   from Marwan before `--`.
5. Beacon wave consumes a `beam_tint: Option<rgb>` descriptor
   field per colour (dye RGB table shared with wool/map colours);
   mixing rule pinned above.
6. Panes later with connection-shape geometry (fence/wall wave).

## 5. Architecture notes

- Atlas pressure is the real blocker: 16 tiles for glass + 16
  pane-top tiles later = 32 of the remaining ~31. Either UV
  rotation does not help here (single tile per colour); options:
  grow atlas beyond 16x16 (VRAM on Vega at 64x), or tint-channel
  trick — one greyscale stained texture + per-vertex dye tint
  (shader already has tint channels; stained glass texture is
  essentially a tinted overlay, so 1 tile + 16 tint values could
  reproduce it — but Faithful per-colour textures have colour-
  specific streaks [verify visually]; owner call).
- Translucent cube sorting: per-section buffer, no per-face sort;
  Minecraft also sorts coarsely (chunk-level), so parity is
  plausible, but overlapping glass/water ordering must be checked.

## 6. Owner questions

1. 16 real tiles vs 1 tile + tint channel (atlas economy)?
2. Land before beacon (decorative) or with beacon wave?
3. `--` after visual verdict + recipes, or hold for beacon tint?
