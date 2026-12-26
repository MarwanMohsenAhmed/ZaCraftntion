# Lantern — deep analysis

## 1. Minecraft spec (Java, dump-verified 26.1 + 1.21.11)

- Block `minecraft:lantern`: hardness 3.5, blast 3.5, pickaxe-fastest,
  **no harvest gate** (hand breaks and drops), emission **15**,
  filterLight 0, stack 64, self-drop.
- States: `hanging` × `waterlogged` = **4 states**. Default standing,
  dry. Soul lantern is the sibling (emission 10, same shape/recipe with
  soul torch); copper lanterns exist in newer versions.
- Placement: clicked top face → standing on the block; clicked bottom
  face → hanging under it. No wall form, no facing. Underside support
  includes full blocks, chains, iron bars and glass panes (sturdy-face
  family); once placed it does **not** pop when support is removed
  (it floats — no support-loss update).
- Waterloggable since 1.16.2: placed in water it stays lit at 15 and
  the cell keeps water; never washed away (unlike torch).
- Shape: narrow cage, 6/16 wide centred (5/16..11/16). Standing form
  sits on the floor, hanging form flush to the ceiling, both taller
  than 8/16 [verify exact y extents against Mojang model: standing
  0..11/16, hanging 5/16..16/16 believed].
- Recipe: 8 iron nuggets ringed around 1 torch (3×3, table). Iron
  nugget = 1 iron ingot → 9 nuggets.
- Dedicated lantern sound group; map colour metal-family [verify].
- Melts snow/ice like other 15-light sources (light-driven, not a
  lantern-specific rule). Piglins are not repelled (soul lantern is).

## 2. ZaCraftntion today

- Single state 19 `zc:lantern`: emission 15, opacity 0, NonFull,
  collision on, hardness 3.5, pickaxe, blast 3.5, Metal sound,
  spawn_surface false. Static row essentially exact.
- Geometry: one box 5/16..11/16 × **8/16..16/16** in both meshing
  (`LANTERN_EXTENTS`) and physics (`non_full_shape`) — i.e. only the
  hanging form exists, and even it is shorter than vanilla. Placing a
  lantern on the ground renders/collides as a box floating in the top
  half of the cell. This is the visible "small blocks look wrong"
  class Marwan flagged 2026-12-26.
- Tiles: cap 23 / side 24, Faithful first-frame (animated strip
  cropped), cutout layer. One box = 6 quads; vanilla model has cage
  posts/chain links (multi-box).
- Item exists (`block_item`), self-drop via schema. **No recipe** —
  survival-unobtainable; iron nugget item does not exist yet either
  (gold nugget does).
- Lighting fixtures prove emission 15 falloff and removal relight.
- No hanging state, no placement-form selection (clicked face is
  ignored), no sturdy-face gate, no waterlogging (placing into water
  replaces the fluid cell like torch), placeable floating anywhere
  replaceable, including mid-air sides and ceilings with the same box.

## 3. Gap table

| Area | Minecraft | Ours | Severity |
|---|---|---|---|
| States | hanging × waterlogged (4) | 1 | identity |
| Standing form | floor box | ceiling box floating | visible bug |
| Placement | face chooses form, sturdy support | any replaceable cell | medium |
| Support loss | floats (no pop) | floats (accidentally right) | — |
| Water | waterlogged, stays lit | replaces water | medium |
| Recipe | 8 iron nuggets + torch | absent, no iron nugget | survival hole |
| Model | multi-box cage + chain | single box, cap/side tiles | visual |
| Sound/map | lantern group / [verify] | Metal / unset | data |
| Soul variant | emission 10 sibling | absent | family |

## 4. Plan (dependency order)

1. XS data: iron nugget item + ingot↔nuggets recipes + lantern recipe
   (table, 8 nuggets + torch); map colour/sound audit.
2. Append hanging state (19 stays standing default; +1 state, dry
   only until waterlogging convention decided — same one-way choice
   as ladder/rail/stairs). Per-form extents in the shared shape
   function (meshing+physics lockstep, agreement test — farmland
   drift lesson), exact y extents verified from Mojang model first.
3. Placement arm in `try_place`: top face → standing, bottom face →
   hanging, side face → refuse (or snap search [verify]); sturdy-face
   predicate shared with wall torch/ladder/pressure plate. No pop on
   support loss — pin as a negative test so the plant-pop precedent
   is not copied here.
4. Multi-box model (cage posts, cap, chain link when hanging) once
   the sub-box mesher work for stairs lands; until then per-form
   single box with correct extents is the labelled approximation.
5. Soul lantern as descriptor sibling (emission 10, soul torch
   recipe) in the same wave; waterlogged states with the family
   waterlogging decision.

## 5. Owner questions

- Land hanging+standing now with single-box approximation, or wait
  for multi-box model wave (stairs infrastructure)?
- `--` criteria: recommended after forms + placement + recipe +
  soul sibling; waterlogging may stay a named deferral.
