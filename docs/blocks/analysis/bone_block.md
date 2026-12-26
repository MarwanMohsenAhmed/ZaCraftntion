# bone_block — deep analysis and exact-parity plan

Status: studied; state 687 landed as a single upright cube.
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json` /
`items.json` (local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Bone Block" (accessed 2026-12-26), and current ZaCraftntion code.

## 0. Verdict in one paragraph

The landed row gets the static core right — hardness/blast 2.0/2.0,
any-pickaxe harvest gate, opaque full cube, Faithful top/side tiles
223/224 in both packs, stack-64 item, and the 9 bone meal → 1 block
recipe — but it is **one state where Minecraft has three**: `axis`
x/y/z, chosen from the clicked face exactly like logs. Lying bone
blocks (the fossil-spine look) cannot be placed, and the mesher has
no rotated-tile path for them. Three data errors: map colour is
**2 SAND**, not the landed 8; the sound type is the dedicated
`bone_block` group, not `Stone`; and the reverse recipe
(1 block → 9 bone meal, inventory-legal) is missing, so storage is
one-way. The note-block instrument is **xylophone** (no instrument
field exists yet). Bone meal itself has no survival source (no bone
item, no skeletons, no composter) and no use behaviour, and fossils
do not generate. Allocation to finish the block proper: **+2 states,
0 tiles, 0 items** (bone item is a separate +1 item).

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:bone_block`, block + item, stack 64 | data (item 580 in 26.1) |
| Block states | 3: `axis` ∈ {x, y, z}, default y | data (states 14848–14850 in 26.1, default 14849) |
| Hardness / blast | 2.0 / 2.0 | data + Wiki |
| Tool | any pickaxe harvests; hand/wrong tool drops nothing | data `harvestTools` = all 7 pickaxes + Wiki |
| Drops | itself | data |
| Luminous / light filter | 0 / 15, fully opaque | data |
| Collision / shape | full cube in every axis | data |
| Flammable | no | Wiki (not in flammable table) |
| Map colour | **2 SAND** | Wiki |
| Note-block instrument | **Xylophone** | Wiki |
| Sound type | dedicated `bone_block` (break `block.bone_block.break`, vol 0.9 pitch 0.8) | Wiki |
| Push reaction | normal (piston-movable) | general rules |
| Friction | default 0.6 | no special value |
| Renewable | yes via bone meal (skeletons/fish/composter) | Wiki |

### 1.2 Placement orientation

Axis comes from the clicked face, identical rule to logs: top/bottom
face → `axis=y` (end texture up), east/west face → `axis=x`
(end texture east/west), north/south face → `axis=z`. The end
(`bone_block_top`) texture always caps the two faces perpendicular
to the axis; the striated side texture wraps the other four, rotated
so the striations run along the axis. This is the same geometry
problem as lying logs: side faces of an x/z-axis block need UV
rotation, not new tiles.

### 1.3 Crafting

- 9 bone meal (full 3×3, table required) → 1 bone block.
- 1 bone block (shapeless, inventory 2×2 legal) → 9 bone meal.
- Bone → 3 bone meal (bone item does not exist here yet).
- Bone meal is also white dye in Java via the white-dye recipe
  (1 bone meal → 1 white dye); dye system absent.

### 1.4 Natural generation and loot sources

- Fossils: desert/swamp underground (skull/spine variants, coal ore
  embedded), nether fossils in soul sand valleys, trial-chamber
  skeleton/bogged indicators. No structures exist here.
- Bastion generic chest loot 3–6 at 24.4%. No loot tables exist.
- Bone meal sources: skeleton/stray drops (bone), fish 5% bone meal
  (Java), composter output. None exist; bone meal is currently
  creative-only, which makes the landed recipe survival-unreachable.

### 1.5 Breaking times (JE, seconds)

Hand 10 (no drop), wooden pickaxe 1.5, stone 0.75, iron 0.5,
diamond 0.4, netherite 0.35, gold 0.25. The landed formula
(harvestable `ceil(h*30/speed)`, else `ceil(h*100/speed)`) reproduces
these with speeds 2/4/6/8/12; netherite tools do not exist here.

## 2. Current ZaCraftntion behaviour

- `BONE_BLOCK = 687`, `opaque_cube("zc:bone_block", 2.0, Pickaxe)`
  (`crates/zc-registry/src/builtin.rs:363,2455`); props arm sets
  blast 2.0, map 8 (**wrong, should be 2**), `SoundGroup::Stone`
  (**wrong group**), wood-tier gate + `requires_correct_tool`
  (correct: any pickaxe).
- Tiles 223 top / 224 side, `tile_for_face` maps Up/Down → top,
  sides → side (`crates/zc-meshing/src/tiles.rs:1024`): correct only
  for `axis=y`, which is the only state that exists.
- Item row + `zc:bone_meal` material and the 9→1 table recipe landed
  (`crates/zc-items/src/lib.rs:441-442,1313`). No 1→9 reverse recipe,
  no `zc:bone` item, no bone-meal use behaviour anywhere.
- Placement (`crates/zc-sim/src/interaction.rs:119`) orients logs via
  `log_family`; bone block is not in that path and has no axis states
  to orient into.
- No fossil generation, no skeletons, no composter; terrain never
  emits bone blocks.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | `axis` x/z states missing; lying placement impossible | identity | +2 states, placement arm |
| 2 | Side-tile UV rotation for lying axis (shared with lying logs) | visual | mesher UV rotation |
| 3 | Map colour 8 → 2 SAND | data | XS |
| 4 | Sound `Stone` → dedicated `BoneBlock` group | data | XS (enum + arm) |
| 5 | Reverse recipe 1 → 9 bone meal missing | functional | XS |
| 6 | No bone item / skeleton / composter: bone meal survival-unreachable | source chain | separate waves |
| 7 | Bone meal use behaviour (growth, dye) absent | system | use-on-block seam |
| 8 | Xylophone instrument: no `instrument` field on props | shared | note-block wave |
| 9 | Fossil/bastion generation absent | structures | deferred |
| 10 | Creative inventory: axis variants must hide behind one entry once states land | UI | XS with #1 |

## 4. Plan (dependency order)

1. **Data fixes (XS, same commit as any registry touch):** map 2,
   `SoundGroup::BoneBlock`, reverse recipe `needs_table: false`.
   Pin tests: map colour, recipe round-trip 9→1→9.
2. **Axis states:** append 688 (axis x) and 689 (axis z), keeping 687
   as axis y so existing saves/items keep meaning. Keys
   `zc:bone_block/x|y|z` or descriptor row like logs — decide with
   the save-v2 key+props question shared with beds/doors; do not
   invent a third encoding. Props identical across axes; loot/drop
   key resolves to the single item for all three.
3. **Placement:** extend the sim clicked-face orientation arm from
   logs to a small axis-block predicate (logs + bone block + hay
   block + pillars later), one shared function, pin test per face.
4. **Meshing:** end tile on axis-perpendicular faces; side tile with
   UV rotation on the remaining faces. This is the lying-log UV
   rotation work — land once, both consumers. Until then, lying
   states would render striations across the axis (labelled
   approximation, screenshot verdict by Marwan).
5. **Source chain (separate waves):** bone item + skeleton drops,
   composter, bone-meal use-on-block (sapling/crop growth, grass
   spread), white-dye recipe. Bone block `--` should not wait for
   all of these, but survival reachability should be named.
6. **Generation:** fossils with structures; axis values in fossil
   templates exercise #2/#4.

## 5. Architecture notes

- Axis blocks are a family (logs, bone, hay, basalt, pillars,
  purpur pillar, deepslate, muddy roots): the descriptor/orientation/
  UV-rotation trio should be built once. Bone block is the cheapest
  proving case after logs because tiles and item already exist.
- UV rotation in the mesher also unblocks rails and reduces bed tile
  pressure; it is the same decision flagged in the bed analysis
  (rotation vs bigger atlas). Bone block needs no new tiles either
  way.

## 6. Owner questions

1. Land axis states now with unrotated side UVs as a labelled
   approximation, or wait for the mesher UV-rotation wave shared
   with lying logs?
2. `--` criteria: axis + placement + data fixes + reverse recipe
   (recommended), or hold for bone-meal source chain?
3. State-key encoding: generated keys now vs save-v2 key+props first
   (shared with beds/doors/note block)?

Uncertainties flagged, not invented: exact fossil variant counts and
y-ranges per biome `[verify against Mojang structure data before
generation work]`; bastion loot chance is Wiki-sourced.
