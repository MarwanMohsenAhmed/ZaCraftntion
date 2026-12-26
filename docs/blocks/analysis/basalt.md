# basalt — deep analysis and exact-parity plan

Status: studied. At analysis time the parent wave had an uncommitted
row in the tree: single state 801, tiles 326/327, item present.
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json` /
`items.json` (local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Basalt" (accessed 2026-12-26), Faithful f32/f64 sparse clones, and
current ZaCraftntion code. Concurrent parent work is noted, not counted
as committed.

## 0. Verdict in one paragraph

The landed row gets the static core right — hardness 1.25, blast 4.2,
any-pickaxe harvest gate, opaque full cube, map colour 29 COLOR_BLACK,
Faithful top/side tiles in both packs, stack-64 self-drop item — but
it is **one state where Minecraft has three**: `axis` x/y/z, chosen
from the clicked face exactly like logs, so lying basalt columns (the
block's whole building identity) cannot be placed, and the mesher has
no rotated-side-tile path for them. The sound type is the dedicated
`basalt` group, not generic `Stone`. The family is incomplete:
`polished_basalt` (also axis ×3) is absent entirely, `smooth_basalt`
landed as a cube but its only production route (smelting basalt,
0.1 XP) does not exist, and the 4 basalt → 4 polished basalt recipe
and stonecutter route are missing. The renewable generator rule —
lava above soul soil beside blue ice converts to basalt — cannot
even be expressed: soul soil and blue ice do not exist, and the fluid
contact module knows only cobblestone/obsidian/stone. Natural
generation (basalt deltas terrain/blobs/columns, soul sand valley
pillars, bastions, ruined portals) waits on the Nether. Allocation to
finish the block proper: **+2 states, 0 tiles, 0 items**; polished
sibling +3 states / +2 tiles / +1 item.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:basalt`, block + item, stack 64 | data (block 288, item 363 in 26.1) |
| Block states | 3: `axis` ∈ {x, y, z}, default y | data (states 7000–7002 in 26.1, default 7001; 6799–6801 in 1.21.11) |
| Hardness / blast | 1.25 / 4.2 | data + Wiki |
| Tool | any pickaxe harvests; hand/wrong tool drops nothing | data `harvestTools` = all 7 pickaxes + Wiki |
| Drops | itself | data |
| Luminous / light filter | 0 / 15, fully opaque | data |
| Collision / shape | full cube in every axis | data |
| Flammable | no | Wiki (not in flammable table) |
| Map colour | **29 COLOR_BLACK** | Wiki |
| Note-block instrument | **Bass drum** | Wiki |
| Sound type | dedicated `basalt` (break/place `block.basalt.*`, vol 1.0 pitch 0.8; step 0.15/1.0) | Wiki |
| Tags | `mineable/pickaxe`, `base_stone_nether` | Wiki |
| Push reaction | normal (piston-movable) | general rules |
| Friction | default 0.6 | no special value |
| Renewable | yes, via the lava/soul-soil/blue-ice generator | Wiki |

### 1.2 Placement orientation

Axis comes from the clicked face, identical rule to logs: top/bottom
face → `axis=y` (end texture up), east/west face → `axis=x`,
north/south face → `axis=z`. The end (`basalt_top`) texture caps the
two faces perpendicular to the axis; the columnar side texture wraps
the other four, rotated so the columns run along the axis. This is
the same geometry problem as lying logs, bone block, hay bale, quartz
pillar and purpur pillar: side faces of an x/z-axis block need UV
rotation in the mesher, not new tiles. One shared axis descriptor +
placement arm + UV-rotation primitive should serve the whole family;
basalt is not special.

### 1.3 Family and processing

- `polished_basalt`: axis ×3 (26.1 states 7003–7005, default y),
  same 1.25/4.2, any-pickaxe gate, map 29, bass drum, dedicated
  basalt sound, own top/side Faithful tiles (verified present in
  f32 and f64 clones).
- Crafting: 4 basalt in a 2×2 grid → 4 polished basalt
  (inventory-legal, `needs_table: false`).
- Stonecutting: 1 basalt → 1 polished basalt.
- Smelting: basalt + any fuel → smooth basalt, 0.1 XP.
- `smooth_basalt`: single state, same 1.25/4.2/gate/map 29; also
  the outer layer of amethyst geodes and part of ancient cities.
  No reverse routes exist: polished/smooth never convert back to
  basalt (negative pinned so a generic family sweep never adds one).

### 1.4 The generator rule (identity behaviour)

Basalt forms when lava — flowing or source — is **on top of soul
soil** and **adjacent to blue ice**; the lava cell itself becomes
basalt (axis y). This is a third fluid-contact outcome beside
cobblestone (flowing lava + water) and obsidian (lava source +
water), with different geometry: the trigger blocks are below and
beside the lava, not the contacting fluid. It makes basalt renewable
and is the basis of basalt farm designs. Exact check order vs the
water-contact rules when both could fire is `[verify decompiled]`;
do not guess precedence. Soul soil and blue ice are prerequisites
and neither exists in the tree.

### 1.5 Natural generation

- Basalt deltas: regular terrain, basalt columns (small 1–4 and
  large 5–10 blocks high), and Java blobs replacing netherrack,
  75 attempts/chunk, radius 3–7, y 0–127.
- Soul sand valleys: basalt pillars.
- Bastion remnants and ruined portals: structural basalt (and
  polished basalt in bastions).
- All of it waits on the Nether dimension, its biomes and
  structures. Do not fake with an overworld scatter band; basalt is
  creative/give-only until then, which accidentally matches
  Minecraft's gating for the wrong reason.

### 1.6 Breaking times (JE, seconds)

Hand 6.25 (no drop), wooden pickaxe 0.95, stone 0.5, iron 0.35,
diamond 0.25, netherite 0.2 `[verify]`, gold 0.2. The landed mining
formula reproduces the tick counts (125/19/10/7/5/4) once the gate
is on, which it is.

### 1.7 Consumers and negatives

- `base_stone_nether` tag membership matters when tag consumers
  land (e.g. base-stone replacement features); encode as explicit
  tag data, never derived from blast resistance or map colour.
- Not a beacon base block, not fuel, not flammable, emits no
  redstone power, normal conductor like other opaque cubes.
- Endermen do not pick it up (not in the holdable set) `[verify]`.

## 2. Current ZaCraftntion behaviour

- Registry: `BASALT` state 801 (concurrent uncommitted parent work),
  `opaque_cube("zc:basalt", 1.25, ToolTag::Pickaxe)`; props arm sets
  blast 4.2, map 29, `SoundGroup::Stone`, wooden-tier gate with
  `requires_correct_tool`. Static row is correct except sound.
- Meshing: tile arm maps Up/Down → `BASALT_TOP` (326), sides →
  `BASALT_SIDE` (327); Faithful 32x/64x tiles bundled and manifest
  entries present. Correct for axis=y only — there is no other axis.
- Items: `block_item("zc:basalt", BASALT)` present, stack 64,
  self-drop via schema. No polished item, no recipes of any kind
  naming basalt.
- `smooth_basalt` state 802 / tile 328 landed alongside, same props;
  creative-only because there is no furnace.
- Placement: `crates/zc-sim/src/interaction.rs` has the log axis arm
  (clicked face → `log_family_state`) but nothing for basalt; every
  placement is upright regardless of clicked face.
- Fluids: `crates/zc-behavior/src/fluid.rs` implements
  cobblestone/obsidian/stone contact only. No soul soil, no blue
  ice, no basalt conversion.
- Terrain: no Nether, no basalt generation anywhere.
- No `instrument` field on `BlockProps` (shared note-block blocker),
  no tag system for `base_stone_nether`, no pin tests naming basalt.

## 3. Gap table

| # | Gap | Severity | Blocked on |
|---|---|---|---|
| 1 | Axis x/z states + clicked-face placement absent; lying columns impossible | H (identity) | +2 states, shared axis arm |
| 2 | Side-tile UV rotation for lying axis absent (shared with logs/bone/hay/pillars) | H (visual) | mesher UV rotation |
| 3 | `polished_basalt` absent entirely (+3 states, +2 tiles, +1 item) | M | axis family wave |
| 4 | 4→4 polished recipe missing (resolves today, both items would exist) | M | polished row |
| 5 | Smelting basalt → smooth basalt (0.1 XP) absent; smooth is creative-only | M | furnace BE + smelting table + XP |
| 6 | Stonecutter route absent | L | stonecutter |
| 7 | Generator rule absent; soul soil + blue ice absent | M (renewable identity) | fluid contact extension + 2 blocks |
| 8 | Sound `Stone` instead of dedicated basalt group | L | new `SoundGroup` variant |
| 9 | No Nether generation (deltas/valleys/bastions/portals) | M | dimension + biomes + structures |
| 10 | No instrument field (bass drum), no `base_stone_nether` tag data | L | schema fields |
| 11 | Zero pin tests naming basalt props/tiles/gate | L | XS |

## 4. Dependency-ordered plan

1. **XS data pass (now):** add `SoundGroup::Basalt` (shared by
   polished/smooth), pin tests for hardness/blast/map 29/gate/tiles.
2. **Axis family wave (shared):** append basalt axis x/z keeping 801
   as axis=y default; same for bone/hay/quartz pillar/purpur pillar;
   one descriptor (`AxisBlock` rows: base state, end tile, side
   tile) + one placement arm reusing the log clicked-face rule +
   mesher UV rotation so side columns run along the axis. Land
   polished basalt in the same wave (+3 states, tiles
   `polished_basalt_top/side` from Faithful, item) and the
   4→4 inventory-legal recipe.
3. **Furnace wave:** smelting row basalt → smooth basalt 0.1 XP in
   the smelting table (not the crafting `Recipe` list).
4. **Fluid-contact extension:** land soul soil and blue ice rows,
   then the generator rule in `fluid.rs` beside cobble/obsidian,
   with the precedence question verified against decompiled
   behaviour first; tests for source vs flowing lava, soul soil
   below only (soul sand does not substitute — negative pinned),
   blue ice adjacency (packed/regular ice do not substitute).
5. **Schema fields:** `instrument` (bass drum) with the note-block
   wave; explicit tag data for `base_stone_nether`.
6. **Nether wave:** deltas terrain/blobs/columns, valley pillars,
   bastion/portal structures; stonecutter route with that block.

## 5. Owner questions

- Land axis states with unrotated side UVs as a labelled
  approximation, or wait for the UV-rotation primitive so lying
  columns never render wrong? (Same question as bone block.)
- `--` criteria: recommended held until axis + placement + polished
  + recipe land; generator rule and Nether generation are system
  waves that should not hold the block's `--` hostage, but that is
  Marwan's call, not decided here.
- Polished basalt in the axis wave or its own follow-up?
