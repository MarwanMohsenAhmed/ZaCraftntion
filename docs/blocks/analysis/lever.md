# Lever — deep analysis

Block: `minecraft:lever`. ZaCraftntion states 54 (`zc:lever_off`) /
55 (`zc:lever_on`), item `zc:lever`, tile 31 (Faithful `lever`).

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11)

- **24 states**: `face` (floor/wall/ceiling) × `facing` (4) ×
  `powered` (bool). Default floor/north/unpowered.
- Hardness 0.5, blast 0.5, no tool required (hand harvests, axe
  fastest [verify]), stack 64, drops itself, no collision,
  filterLight 0, map colour NONE (0) [verify], wood sound
  [verify], click sound on toggle, instrument bass drum
  [verify].
- **Recipe**: stick above cobblestone (shaped vertical) → 1 lever.
  Both ingredients exist in tree.
- **Placement**: clicked face decides form — top face → floor
  lever (facing = player yaw axis), side face → wall lever
  (facing = outward normal), underside → ceiling lever. Needs a
  sturdy support face; support loss pops it with drop. Cannot be
  placed in/on water (not waterloggable); flowing water washes
  it away with drop, lava destroys without.
- **Power semantics (the identity)**: powered lever **strongly
  powers only the block it is attached to** (that block then
  powers adjacent components/wire at 15), and **weakly powers
  adjacent redstone components** directly (wire beside it reads
  15, a piston beside it fires, but a solid block beside it does
  NOT relay). Toggle is immediate on use; neighbour updates
  propagate the same tick in Java.
- Piston push: destroyed (push reaction destroy) **with drop**.
  Explosion drops itself (decay 1/power later).

## 2. Current ZaCraftntion behaviour

- Two states only, no orientation: floor/wall/ceiling forms do
  not exist; the mesher draws one centred 8/16 box
  (`LEVER_EXTENTS`) with the lever tile on all faces, physics
  targeting matches that box, no collision. Placing on a wall
  side or ceiling produces the same floating floor box.
- Toggle works: `try_place` intercepts right-click before hotbar
  validation and flips 54↔55 (no sneak-bypass: sneaking with a
  block in hand still toggles instead of placing against it —
  Minecraft places).
- **Power is over-broad**: `source_powers_direction` returns true
  for `LEVER_ON` in **all six directions**, and
  `is_strongly_powered_solid` treats any adjacent conductor as
  strongly powered. So a lever relays through every neighbouring
  solid block, not just its attachment block. Circuits built
  against vanilla intuition will behave differently (extra
  relay paths, quasi-connectivity-like surprises).
- **No recipe**: `zc:lever` item exists and is in the starter
  hotbar, but stick+cobblestone crafting is absent — survival
  obtainable only via starter kit / creative.
- No placement support gate (floats anywhere, including
  undersides and mid-air against leaves), no support pop, no
  wash-away; piston pop destroys without drop (shared
  torch/wire bug).
- Data: hardness/blast/push/drop correct in props arm; sound and
  map colour unset (defaults), instrument field absent
  project-wide.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States | 24 (face×facing×powered) | 2 | H |
| Strong power | attachment block only | all 6 neighbours | H |
| Placement | face-derived form + sturdy gate | any cell, one form | H |
| Recipe | stick + cobblestone | missing | M |
| Support loss | pop with drop | floats forever | M |
| Sneak-place | sneak places against lever | always toggles | M |
| Geometry | base + angled handle per form/state | centred box, one tile | M |
| Piston/water | destroy with drop / wash with drop | destroy lootless / dams | M |
| Sound/map/instrument | wood / NONE / bass [verify] | unset / unset / absent | L |

## 4. Plan (dependency order)

1. **XS data**: recipe stick+cobblestone (inventory-legal shaped
   vertical — current recipe model is shapeless counts; 1 stick +
   1 cobblestone shapeless is an acceptable labelled deviation
   until shaped patterns land), explicit sound/map in arm.
2. **State expansion**: append 22 states (keep 54/55 as
   floor/north off/on for save compat [owner call]) with
   `lever_props(id) -> (face, facing, powered)` descriptor;
   item places powered=false.
3. **Power correction**: `source_powers_direction` gains
   attachment awareness — strong only toward support block;
   weak-direct component power stays via existing reactive
   checks. Needs the redstone emission-profile work shared with
   detector/dispenser/note block; pin with circuit tests
   (relay-through-attachment vs no-relay-through-side-block).
4. **Placement**: clicked-face form selection + sturdy-face
   predicate (shared wall-torch/ladder wave), support pop with
   drop (immediate-update seam decision shared), sneak-bypass in
   use-on-block dispatch.
5. **Geometry**: base plate + handle boxes per face/facing/
   powered (handle angle flips), meshing/physics extents in
   lockstep; Faithful lever tile is the handle texture — base
   uses cobblestone-ish texture in vanilla model [verify model].

## 5. Owner questions

- Keep 54/55 as floor/north for save compat, or renumber family
  cleanly (append-only law says keep)?
- Power-semantics fix bundled with redstone emission-profile
  wave, or lever-only patch now?
- `--` after orientation + power fix + recipe + support pop
  (recommended), geometry polish may trail.
