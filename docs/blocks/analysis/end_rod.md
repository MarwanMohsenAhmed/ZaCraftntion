# End rod — deep analysis

## 1. Minecraft spec (Java, dump-verified 26.1 + 1.21.11)

- Block `minecraft:end_rod` (26.1 block 655 / 1.21.11 block 653):
  hardness **0**, blast **0**, emission **14**, filterLight **0**,
  transparent, stack 64, self-drop, any tool/hand instant-mines and
  drops. Identical row in both dumps.
- States: `facing` ×6 (north/east/south/west/up/down) = **6 states**,
  default `up`. No waterlogged state in Java (Bedrock-only — clone
  trap; do not allocate it).
- Placement: **clicked face decides facing** — the rod points away
  from the clicked surface (top face → up, ceiling → down, wall →
  horizontal outward). Placeable on any surface of any block,
  including other end rods (end-to-end columns). No sturdy-face gate.
- Support loss: does **not** break — floats. Pin this negative; do not
  copy torch/plant pop behaviour onto it.
- Fluids: water or lava flowing over it breaks it and drops the item
  (wash-away family, like torch).
- Shape: thin centred rod, full cell length along its facing axis,
  narrow cross-section with a wider base at the attachment end
  [verify exact extents against Mojang model — believed ~4/16
  cross-section collision, rod visual thinner; sideways height
  0.625 per wiki history]. Collision is real: players stand/climb on
  sideways rods in end-city towers; step-assist cannot mount it
  without jumping.
- Falling blocks: sand/gravel landing on a **vertical** rod do not
  break (rest on the tip); on a **horizontal** rod they break into
  items. Orientation-dependent landing rule.
- Pistons push and pull it in any orientation (normal push reaction,
  not push-only, not destroyed).
- Particles: continuous small white particles drifting from the tip —
  the block's visual identity alongside the glow.
- Light 14 melts snow/ice within 2 blocks (shared light-driven rule,
  not rod-specific).
- Recipe: 1 blaze rod + 1 popped chorus fruit (vertical, shaped) →
  **4 end rods**. Both ingredients are progression-gated (Nether
  fortress blaze; End chorus fruit smelted).
- Generation: end cities only — upright on tower exteriors, sideways
  inside towers (climbable spiral). No other natural source.
- Sound group `wood` (pitch 0.8 place/break), map colour **0 NONE**,
  note-block instrument harp (default), non-flammable, does not catch
  from lava, not a beacon base, emits no redstone power, not a
  conductor (transparent).

## 2. ZaCraftntion today

- **Absent entirely**: no states, no item, no tile in either Faithful
  pack bundle, no recipe. `/give end_rod` cannot resolve. BLOCK-LIST
  entry unmarked.
- Ingredients also absent: no `blaze_rod` item (no blaze mob, no
  Nether), no chorus fruit/popped chorus fruit (no chorus plant, no
  furnace smelting) — recipe cannot resolve even if the row lands;
  creative-only until those chains exist. Do not fake a substitute
  recipe.
- Faithful tile verified present in both sparse clones
  (`end_rod.png` in f32 and f64) — 1 tile total, all six facings
  share it via model rotation.
- Infrastructure that already fits:
  - Emission 14 + opacity 0 is the torch row; lighting engine handles
    it (torch fixtures prove falloff/removal).
  - `hit.face` is already available in `try_place`
    (`crates/zc-sim/src/interaction.rs`) and logs already use it for
    axis selection — facing-from-clicked-face is one more arm of the
    same pattern, no new placement context needed.
  - NonFull single-box extents exist in meshing
    (`non_full_extents`) and physics (`non_full_shape`), but the
    tables are duplicated and keyed per state — six facings need six
    rotated boxes kept in lockstep in both tables, or the shared
    multi-box/extents work first.
  - Instant-break hardness 0 path exists (plants/saplings).
- Missing systems it depends on: particles (none anywhere), wash-away
  loot channel (torch shares this hole), falling-block landing rule
  keyed on orientation, End dimension/end-city generation, blaze +
  chorus + furnace chains for survival obtaining.
- Texture-orientation trap: a single inset box with the tile stretched
  over every face (the current torch/lantern treatment) would put the
  glowing tip texture on all sides and look wrong in exactly the way
  Marwan flagged for small blocks 2026-12-26. The rod needs cropped
  UVs per face (tip/base/side regions of the one tile) and rotation
  per facing — i.e. the multi-box custom-model work, or at minimum a
  per-facing extents + UV-region arm.

## 3. Gap table

| Area | Minecraft | Ours | Severity |
|---|---|---|---|
| Existence | 6 states, item, tile | absent entirely | identity |
| Facing | clicked face, 6-way | no placement arm yet (hit.face exists) | identity |
| Model | thin rod, tip/base/side UV regions, rotated | would be stretched inset box | visible |
| Collision | narrow rod, standable/climbable | fallback 8/16 centred cube if naively landed | visible/physics |
| Particles | white tip particles | no particle system | identity (visual) |
| Support loss | floats | floats by default once landed (accidentally right) | — |
| Wash-away | water/lava flow breaks + drops | no wash-away channel (torch hole) | medium |
| Falling blocks | vertical rest / horizontal break | landing rule absent | low |
| Recipe/source | blaze rod + popped chorus → 4; end cities | ingredients, furnace, End all absent | survival hole |
| Static row | 0/0, emission 14, map 0, wood sound | trivial to land exactly | — |

## 4. Plan (dependency-ordered)

1. **XS row**: 6 states (default up), item, 1 Faithful tile both
   packs, props (blast 0, map 0, Wood sound, spawn_surface false,
   push Normal, non-flammable). Pin tests naming the row.
2. **Placement arm** in `try_place`: facing = `hit.face` direction
   (rod points away from clicked surface), following the log-axis
   precedent. Test matrix: six clicked faces → six states, including
   clicking an existing rod's tip to extend a column.
3. **Geometry**: per-facing extents in meshing + physics in lockstep
   (agreement test, farmland lesson), cropped UV regions so tip,
   base and side read correctly; verify extents against the Mojang
   model before pinning numbers. Prefer landing this on the shared
   multi-box model infrastructure with torch/lantern/lever rather
   than a rod-only hack.
4. **Wash-away** with the torch family when the loot-roll channel
   lands; **falling-block orientation rule** with the falling-block
   landing work.
5. **Particles** when a particle system exists (tip emitter, white,
   slow upward drift) — record constants then, do not invent now.
6. **Survival chain** last: blaze rod + chorus + smelting recipe
   (→4), end-city generation with the End dimension. Until then the
   block is creative-only and must be labelled as such.

## 5. Owner questions

- Land the creative-only row + facing + geometry now (cheap, visible
  win, proves six-way placement), or hold for the multi-box model
  wave so the rod never ships with stretched UVs?
- `--` criteria: recommended after facing + correct model/collision
  + wash-away; particles and survival chain recorded as consumers,
  not blockers — or held until particles land, since they are half
  the block's identity?
