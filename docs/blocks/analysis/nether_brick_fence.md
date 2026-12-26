# Nether brick fence — deep analysis

Status: studied 2026-12-26. `nether_brick_fence` is absent from
ZaCraftntion: no states, item, recipe, connection solver, or fence
geometry anywhere in the tree (`grep fence crates/` returns nothing).
This document is analysis only: it allocates no IDs, changes no code or
BLOCK-LIST, and does not claim the block is done (`--`).

This is the **odd one out of the 13-fence family** (12 wooden + this
one, dump-verified in 26.1). The shared fence machinery — connection-
derived state, post+rails multi-box geometry, 1.5-block collision,
sturdy-face predicate, immediate neighbour-update seam — is analysed
once in `oak_fence.md` and is not repeated here except where this block
diverges. Read that file first; this file pins the deltas, and the
deltas are exactly where a clone-the-wooden-row implementation would
go wrong.

Landing this block needs **32 states, 1 item, 0 new tiles** (the
existing Faithful `nether_bricks` tile, already bundled in both packs,
is reused on every face exactly as vanilla reuses the bricks texture),
plus 1 new plain item (`nether_brick`, the singular brick) before its
recipe can exist at all.

Target edition: **Java Edition**.

Sources used:

- Minecraft Wiki, "Nether Brick Fence" and "Fence":
  <https://minecraft.wiki/w/Nether_Brick_Fence>,
  <https://minecraft.wiki/w/Fence>
- Local PrismarineJS `minecraft-data` dumps (1.21.11 and 26.1
  `blocks.json` / `items.json`), used as reference facts only
- Current ZaCraftntion code (`zc-registry`, `zc-meshing`, `zc-items`)
  and the sibling analysis `oak_fence.md`

## Verdict

Everything that makes a fence a fence is missing (see `oak_fence.md`:
no derived connection state, no multi-box shape, outline ≠ collision
height unrepresentable, no sturdy-face predicate, schedule-only
`neighbor_changed`). On top of that shared hole, this block carries
five identity deltas that a wooden-fence clone would silently invert:

1. **Connection class asymmetry.** Wooden fences connect to wooden
   fences of any species; nether brick fence connects only to nether
   brick fence. Wooden ↔ nether brick **never** connect — the gap
   between adjacent posts is passable by players (and narrow mobs)
   but not by most mobs, a vanilla quirk that must fall out of the
   collision boxes, not a special-case rule. Both classes connect to
   (wooden) fence gates and to sturdy solid faces. The descriptor
   therefore needs an explicit connection-class field; deriving class
   from "is it in the wooden list" at solver time is how the asymmetry
   gets lost.
2. **Pickaxe harvest gate.** Any pickaxe harvests (wooden through
   netherite, dump `harvestTools` verified); hand or any other tool
   breaks it and drops **nothing**. Every wooden fence drops itself
   by hand. Cloning the oak row (axe-fastest, no gate) inverts both
   the tool and the loot.
3. **Stone row, not wood row.** Hardness 2.0 (same as wooden), but
   blast resistance **6.0** (wooden 3.0), map colour **28 COLOR_RED**,
   stone sound group (`block.nether_bricks.*` sounds), non-flammable,
   not fuel, note-block instrument **bass drum** (wooden fences are
   bass). The parent cube already carries exactly this row:
   `zc:nether_bricks` (state 680) has blast 6.0, map 28,
   `SoundGroup::Stone`, pickaxe tool, `tool_tier = Wood`,
   `requires_correct_tool = true` (`crates/zc-registry/src/builtin.rs`,
   props arm) — the fence row should be derived from / pinned equal to
   it, not re-typed.
4. **Recipe yield 6, and its feedstock item does not exist.** 4 nether
   bricks blocks + 2 nether brick *items* (singular) → **6** fences
   (wooden: 4 planks + 2 sticks → 3). The `zc:nether_brick` item is
   absent from `zc-items`, and its own source chain is absent too
   (smelt netherrack → nether brick; 4 bricks → nether bricks block —
   no furnace/smelting exists yet). Until that chain lands the fence
   is creative-only even after the fence family itself ships; that
   must be a named deferral, not discovered by players.
5. **No gate, no red variant — negatives pinned.** There is no nether
   brick fence gate (12 gates, all wooden, dump-verified) and no red
   nether brick fence (red family is bricks/stairs/slab/wall only).
   Do not invent either for symmetry. The fence still connects to
   wooden gates, which is the only way to put a working gate in a
   nether brick fence line in vanilla.

What already works and must be reused: `nether_bricks` cube (state
680) with the correct static row, its Faithful tile (tile 215, present
in both the 32x and 64x bundled packs — no new tile, no animated
strip), the recipe engine (4 + 2 → 6 is representable today once the
brick item exists), the descriptor-family pattern, and step-assist
0.6 + jump ~1.26 in `zc-physics` (so correct 1.5 collision is
genuinely unjumpable).

## 1. Minecraft specification

### 1.1 Identity and static properties

| Property | Java Edition nether brick fence |
|---|---|
| Block states | `north` ×2 · `east` ×2 · `south` ×2 · `west` ×2 · `waterlogged` ×2 = **32** |
| Defaults | all connections `false`, `waterlogged=false` (isolated post) |
| Dump identity | 26.1 block 382, states 9335–9366, item 428; 1.21.11 block 381, states 9134–9165, item 427 — identical properties in both |
| Item form | `nether_brick_fence`, stack 64 |
| Hardness / blast resistance | 2.0 / **6.0** |
| Tool | Pickaxe fastest; **harvest gate: any pickaxe** (wooden/copper/stone/golden/iron/diamond/netherite all in dump `harvestTools`); otherwise drops nothing |
| Light emission / filtering | 0 / 0 — transparent to light |
| Map colour | 28 COLOR_RED (same as nether bricks cube) |
| Sound | Stone group, `block.nether_bricks.*` set |
| Flammable | **No** (ignite 0 / burn 0) — safe beside lava/fire, unlike wooden fences |
| Fuel | **No** |
| Note-block instrument | Bass drum (stone family; wooden fences are bass) |
| Waterloggable | Yes — contained water source |
| Push reaction | Normal (pistons push/pull; connections recompute after the move) |
| Redstone | Not a conductor (not a full cube); components cannot sit on top of the post |
| Tags | `fences`, `mineable/pickaxe` — notably **not** `wooden_fences` (item: `fences`) |
| Renewable | Yes (netherrack smelting chain) |

### 1.2 State semantics

Identical shape to wooden fences: four derived connection booleans
recomputed on placement and on every horizontal neighbour change,
same tick; `waterlogged` contained source. Full semantics in
`oak_fence.md` §1.2. The waterlogged allocation decision (32 states
now vs 16 dry-only) is shared with the whole fence/stairs/slab/pane
group and is append-only one-way — this block must not decide it
alone.

### 1.3 Connection rules (the asymmetry is the identity)

Connects toward a horizontal neighbour when any of these holds:

1. The neighbour is **another nether brick fence** — only its own
   kind. It does **not** connect to any wooden fence, and wooden
   fences do not connect back. The resulting post-to-post gap is
   player-passable but blocks most mobs; both halves of that quirk
   must emerge from the 6–10/16 post collision boxes.
2. The neighbour is a **fence gate** (necessarily wooden — no nether
   brick gate exists) whose facing axis is perpendicular to the
   connection direction, same test as wooden fences
   `[verify exact facing test against decompiled CrossBlock]`.
3. The neighbour presents a **sturdy full side face** toward the
   fence, same exception list as wooden fences (leaves etc. do not
   connect) `[verify exception table]`.

Implementation consequence: the fence descriptor row carries a
connection-class enum (at minimum `Wooden` / `NetherBrick`), and the
solver compares classes, never species names and never "both are
fences". A solver written as "connect to any fence" passes every
wooden test and fails only this block — the test matrix must include
the wooden↔nether-brick gap explicitly.

### 1.4 Geometry

Same post+rails model as wooden fences (`oak_fence.md` §1.4): centre
post `x 6–10, z 6–10, y 0–16`, two rails per connected side,
outline height 16/16, **collision height 24/16 (1.5 blocks)**.
Texture is the `nether_bricks` tile on all faces with sub-box UV
crops; vanilla and Faithful have no dedicated fence texture for this
block (verified: Faithful f32/f64 clones contain `nether_bricks.png`
and no fence tile; the bundled packs already carry it as tile 215).
Rail heights flagged `[verify against Mojang model JSON]` in the oak
analysis apply unchanged.

### 1.5 Behaviour

- **Barrier:** 1.5 collision height; unjumpable without Jump Boost or
  a boost block; entities can stand on the post. Spiders climb over
  (no spider exists yet).
- **Lead attachment:** mobs can be leashed to it, same as wooden
  fences (lead/leash system absent; record the consumer).
- **Generation:** nether fortresses — window bars, balcony fencing,
  portcullises. No structures or Nether dimension exist yet; when
  fortress generation lands it must place connection bits via the
  same solver, not stored state guesses.
- **Crafting:** 4 nether bricks blocks + 2 nether brick items →
  **6**, table required. Feedstock chain: smelt netherrack → nether
  brick item; 4 brick items → nether bricks block. Neither the item
  nor smelting exists in the tree.
- **Breaking:** any pickaxe drops itself; anything else drops
  nothing (10.05 s hand-break in Java, per Wiki). Explosion/piston/
  fluid treatment as a normal non-full block; water does not wash it
  away; it does not burn and lava does not ignite it.
- **Support:** none needed — floats, stacks, hangs under blocks. No
  support-pop rule.

## 2. Current ZaCraftntion state

- **Absent entirely.** No fence of any kind exists: `grep fence
  crates/` is empty, BLOCK-LIST line 401 has `nether_brick_fence`
  unmarked, and there is no `zc:nether_brick` item in `zc-items`.
- **Shared fence blockers** (detailed in `oak_fence.md` §2):
  `BlockShape` (`crates/zc-registry/src/lib.rs:132`) has no multi-box
  form and no outline≠collision split; `NonFull` is a single box from
  duplicated meshing/physics extents tables; `neighbor_changed` is
  schedule-only so same-tick connection recompute is inexpressible;
  no sturdy-face predicate exists anywhere.
- **Reusable today:** `zc:nether_bricks` state 680 with the exact
  static row this fence needs (blast 6.0, map 28, Stone sound,
  pickaxe + wood tier + requires-correct-tool) and tile 215 in both
  Faithful packs; recipe engine can express 4+2→6; descriptor-family
  pattern from `WOOD_SPECIES` / `LEAVES_SPECIES`.
- **Missing feedstock:** `nether_brick` item, netherrack smelting,
  and the 4-bricks→block recipe. The cube itself is currently
  creative-only for the same reason; the fence inherits that.
- **No instrument field:** `BlockProps` has no note-block instrument
  (shared hole); when it lands, this row is bass drum, wooden fences
  bass — per-material data, never derived from sound group.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/item | 32 states, stack-64 item | absent | blocker |
| Connection solver | immediate recompute, class asymmetry, gate facing, sturdy faces | no derived state, no sturdy predicate | blocker (identity) |
| Geometry | post+rails multi-box, cropped UVs of bricks tile | single-box NonFull + fallback cube | blocker (identity) |
| Collision height | 1.5 blocks, outline 1.0 | one box for both, max 1.0 | blocker (identity) |
| Tool/loot | any-pickaxe gate, else nothing | row absent; wooden clone would invert it | clone trap |
| Recipe | 4 blocks + 2 brick items → 6 | brick item + smelting absent | feedstock blocker |
| Waterlogged | contained source | no waterlogging anywhere | shared deferral |
| Lead attachment | leash mobs | no lead/leash system | deferred consumer |
| Generation | nether fortress bars/balconies | no structures/dimension | deferred |
| Family | 13 fences, this one the asymmetric class | none | descriptor wave |

## 4. Implementation plan (dependency order)

1. **Shared fence foundation** exactly as `oak_fence.md` §4 steps
   1–3: multi-box shape model with separate outline/collision lists
   consumed by both meshing and physics (retiring the duplicated
   `NonFull` tables), immediate neighbour-update seam, sturdy-face
   predicate. This block adds no new foundation requirements.
2. **Fence family descriptor** (13 rows) with this row pinned:
   tile = `nether_bricks` (215), hardness 2.0, blast 6.0, tool
   Pickaxe, tier Wood, requires-correct-tool true, map 28, sound
   Stone, ignite/burn 0/0, fuel 0, instrument bass drum (when the
   field exists), connection class `NetherBrick`. Pin the row equal
   to the `zc:nether_bricks` cube row by test so the two cannot
   drift.
3. **Connection solver** comparing connection classes (wooden↔wooden
   any species, nether↔nether only, both→gates with facing test,
   both→sturdy faces), called from placement and the immediate seam;
   piston/explosion/setblock paths funnel through edit application.
4. **Meshing/physics:** post+rail boxes, sub-box UV crops of tile 215,
   collision union at height 24, outline union at height 16, same
   box list both sides (agreement test).
5. **Feedstock:** `zc:nether_brick` item + 4-bricks→nether-bricks
   recipe land with (or before) the fence recipe 4+2→6; smelting
   netherrack→brick waits on the furnace wave and is recorded as the
   survival-source deferral until then.
6. **Test matrix** (in addition to the oak matrix): nether↔nether
   line connects; **wooden↔nether-brick gap** (no rails either side,
   player passes, mob-width entity does not); nether fence + wooden
   gate in line connects; hand-break drops nothing, wooden pickaxe
   drops itself; blast/map/sound row equals cube row; recipe yields
   6; non-flammable beside fire/lava; save/load round-trip of
   connection bits; replay hash stable.

## 5. Owner questions

1. Land inside the shared fence-family wave (recommended — this block
   is one descriptor row once the foundation exists), or hold until
   the nether-brick feedstock chain (item + smelting) exists so it
   is never creative-only? Registration-first precedent says land
   the row with the family and name the deferral.
2. Waterlogged allocation (32 vs 16 states) — shared one-way
   decision with stairs/slabs/panes; see `oak_fence.md` §5.
3. `--` criteria: recommended only after solver + geometry + 1.5
   collision + asymmetry/gate tests land and Marwan's visual verdict
   on the post/rail model; lead attachment, fortress generation and
   smelting recorded as deferred consumers, not blockers — unless
   Marwan rules the recipe chain part of done.

## 6. Uncertainties flagged, not invented

- Rail box heights and post width inherited from `oak_fence.md` —
  verify against Mojang model JSON before coding.
- Gate connection facing test and sturdy-face exception list —
  verify against decompiled `CrossBlock`/`FenceBlock`.
- Whether the player-passable/mobs-blocked gap width reproduces
  exactly with our entity widths (player 0.6) — pin with a physics
  test at implementation time rather than assuming vanilla widths.
