# polished_basalt — deep analysis and exact-parity plan

Status: studied. At analysis time the parent wave had an uncommitted
row in the tree: single state 887, tiles 431/432, item present.
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki "Basalt"
(accessed via the sibling `basalt.md` analysis, 2026-12-26), Faithful
f32/f64 sparse clones, and current ZaCraftntion code. Concurrent
parent work is noted, not counted as committed.

## 0. Verdict in one paragraph

The concurrently-landed row is close but has **two data bugs and one
identity gap**: hardness 1.25, blast 4.2, opaque full cube, Faithful
top/side tiles in both packs and a stack-64 self-drop item are all
correct, but the props arm sets map colour **26** where Minecraft is
**29 COLOR_BLACK** (the same value the basalt/smooth_basalt arm
already carries — a clone slip), and it omits the harvest gate
entirely (no `tool_tier`/`requires_correct_tool`), so polished basalt
currently drops itself when broken by hand where Minecraft requires
any pickaxe. The identity gap is the same as basalt's: Minecraft has
**three axis states** (x/y/z from the clicked face, like logs) and we
have one upright state, so lying polished columns — the block's
building use — cannot be placed, and the mesher has no rotated-side
UV path for them. Neither production route exists: the 4 basalt →
4 polished basalt crafting recipe (inventory-legal, both items
already in tree) and the 1→1 stonecutter route are both absent, so
the block is creative-only today. Allocation to finish: **+2 states,
0 tiles, 0 items**, plus the XS data pass.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:polished_basalt`, block + item, stack 64 | data (block 289 in 26.1, 288 in 1.21.11) |
| Block states | 3: `axis` ∈ {x, y, z}, default y | data (states 7003–7005 in 26.1, default 7004; 6802–6804 in 1.21.11) |
| Hardness / blast | 1.25 / 4.2 | data + Wiki |
| Tool | any pickaxe harvests (all 7 incl. wooden/golden); hand/wrong tool drops nothing | data `harvestTools` + Wiki |
| Drops | itself | data |
| Luminous / light filter | 0 / 15, fully opaque | data |
| Collision / shape | full cube in every axis | data |
| Flammable | no | Wiki |
| Map colour | **29 COLOR_BLACK** | Wiki (via basalt.md) |
| Note-block instrument | **Bass drum** | Wiki |
| Sound type | dedicated `basalt` group (shared with basalt/smooth) | Wiki |
| Tags | `mineable/pickaxe` | data material |
| Push reaction | normal (piston-movable) | general rules |
| Friction | default 0.6 | no special value |

Values are identical in 26.1 and 1.21.11; no version drift to pin.

### 1.2 Placement orientation

Axis comes from the clicked face, identical rule to logs and basalt:
top/bottom face → `axis=y` (end texture up), east/west face →
`axis=x`, north/south face → `axis=z`. The `polished_basalt_top`
end texture caps the two faces perpendicular to the axis; the
columnar side texture wraps the other four, rotated so the columns
run along the axis. This is the shared axis-family geometry problem
(logs, bone block, hay bale, quartz/purpur pillar, basalt): side
faces of an x/z-axis block need UV rotation in the mesher, not new
tiles. One descriptor + placement arm + UV-rotation primitive serves
the whole family; polished basalt is not special.

### 1.3 Production routes and negatives

- Crafting: **4 basalt in a 2×2 grid → 4 polished basalt**
  (inventory-legal, `needs_table: false` in our Recipe terms).
- Stonecutting: 1 basalt → 1 polished basalt.
- No reverse route: polished basalt never converts back to basalt,
  and it does not smelt (smelting is basalt → smooth basalt).
  Negatives pinned so a generic family sweep never adds either.
- Natural generation: bastion remnants (structural polished basalt).
  Waits on the Nether + structures; do not fake an overworld source.

### 1.4 Breaking times (JE, seconds)

Same as basalt: hand 6.25 (no drop), wooden pickaxe 0.95, stone 0.5,
iron 0.35, diamond 0.25, gold 0.2. The landed mining formula
reproduces the tick counts once the gate is on — currently it is not
(see §2), so hand-mining wrongly pays the block in ~125 ticks.

## 2. Current ZaCraftntion behaviour

- Registry: `POLISHED_BASALT` state 887 (concurrent uncommitted
  parent work), `opaque_cube("zc:polished_basalt", 1.25,
  ToolTag::Pickaxe)`. Props arm sets blast 4.2, **map 26 (wrong,
  should be 29)**, `SoundGroup::Stone`, and **no tool tier / harvest
  gate (wrong)** — contrast the `"zc:basalt" | "zc:smooth_basalt"`
  arm directly above in the same match, which sets map 29 plus
  `ToolTier::Wood` + `requires_correct_tool`.
- Meshing: tile arm maps Up/Down → `POLISHED_BASALT_TOP` (431),
  sides → `POLISHED_BASALT_SIDE` (432); Faithful 32x/64x tiles
  bundled (32×32 / 64×64, single frame) with manifest entries.
  Correct for axis=y only — there is no other axis.
- Items: `block_item("zc:polished_basalt", POLISHED_BASALT)`
  present, stack 64, self-drop via schema. No recipe naming
  polished basalt anywhere in `zc-items`; no stonecutter exists.
- Placement: `zc-sim` has the log clicked-face axis arm but nothing
  for the basalt family; every placement is upright.
- No `SoundGroup::Basalt` variant, no `instrument` field on
  `BlockProps` (shared note-block blocker), zero pin tests naming
  polished basalt.

## 3. Gap table

| # | Gap | Severity | Blocked on |
|---|---|---|---|
| 1 | Harvest gate missing — hand-break drops the block | H (data bug) | XS: two props lines |
| 2 | Map colour 26 vs Minecraft 29 COLOR_BLACK | M (data bug) | XS: one props line |
| 3 | Axis x/z states + clicked-face placement absent; lying columns impossible | H (identity) | +2 states, shared axis arm |
| 4 | Side-tile UV rotation for lying axis absent (shared logs/bone/hay/pillars/basalt) | H (visual) | mesher UV rotation |
| 5 | 4→4 crafting recipe missing (resolves today, both items exist) | M | XS recipe row |
| 6 | Stonecutter 1→1 route absent | L | stonecutter block/engine |
| 7 | Sound `Stone` instead of dedicated basalt group | L | new `SoundGroup` variant (shared family) |
| 8 | No bastion generation | M | Nether + structures |
| 9 | No instrument field (bass drum) | L | schema field (note-block wave) |
| 10 | Zero pin tests naming polished basalt props/tiles/gate | L | XS |

## 4. Dependency-ordered plan

1. **XS data pass (now):** add `tool_tier = Wood` +
   `requires_correct_tool = true` and `map_color = 29` to the
   polished arm (or merge it into the basalt/smooth arm — identical
   bodies); add the 4 basalt → 4 polished basalt recipe
   (`needs_table: false`); pin tests for hardness/blast/map/gate/
   tiles and a hand-break-drops-nothing mining test. This makes the
   block survival-obtainable the moment basalt is.
2. **Axis family wave (shared):** append axis x/z keeping 887 as
   axis=y default, in the same descriptor wave as basalt/bone/hay/
   quartz pillar/purpur pillar; one placement arm reusing the log
   clicked-face rule + mesher UV rotation so side columns run along
   the axis.
3. **Sound:** `SoundGroup::Basalt` shared by basalt/polished/smooth.
4. **Stonecutter wave:** 1 basalt → 1 polished basalt row in the
   stonecutting table.
5. **Schema/Nether:** `instrument` (bass drum) with the note-block
   wave; bastion generation with structures. Neither should hold
   the block's completion hostage.

## 5. Owner questions

- Same as basalt: land axis states with unrotated side UVs as a
  labelled approximation, or wait for the UV-rotation primitive so
  lying columns never render wrong?
- `--` criteria: recommended held until XS pass + axis + placement
  + recipe land; stonecutter/bastion/instrument are system waves.
  Marwan's call, not decided here.
