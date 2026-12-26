# oak_hanging_sign — deep analysis and exact-parity plan

Status: studied; absent entirely from ZaCraftntion (no ceiling or wall
states, item, bundled texture, recipe, text store, editor, or renderer;
only BLOCK-LIST entries). Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11
`blocks.json`/`items.json`/`recipes.json`/`blockCollisionShapes.json`
(local `~/workspace/minecraft-data-ref/`, read directly), Minecraft Wiki
"Hanging Sign" (https://minecraft.wiki/w/Birch_Hanging_Sign), the prior
`oak_sign.md` family analysis, and the current code cited inline. No
ZaCraftntion state/tile/item ids are claimed — allocation is the parent's
serialised job; this file states counts only.

## 0. Verdict in one paragraph

`oak_hanging_sign` is not a wooden cube and not merely `oak_sign` hung
upside down. It is a **two-sided text-bearing block entity** whose one
item places two different blocks: the ceiling form
`oak_hanging_sign` (64 states: `attached` × `rotation` 0–15 ×
`waterlogged`) and the side/bracket form `oak_wall_hanging_sign`
(8 states: `facing` × `waterlogged`). The static row is easy
(1.0/1.0, axe-fastest, no harvest gate, stack 16, opacity 0), but exact
parity needs five missing systems: the shared block-entity store, a
sign editor, use-on-block interactions (edit/dye/glow/wax), rotated
multi-box board/chain/bracket geometry with world-space text, and
placement/support rules whose ceiling and wall forms deliberately
differ (ceiling signs pop when support is removed; wall-bracket signs
stay floating). Registering 64 inert states now would fake parity and
must not earn `--`.

## 1. Minecraft spec

### 1.1 Identity, states, and static properties

Dump-verified identical in 26.1 (block 234, states 5907–5970) and
1.21.11 (block 233, states 5706–5769):

| Property | Value | Source |
|---|---|---|
| Ceiling states | `attached` bool × `rotation` 0–15 × `waterlogged` bool = **64** | dump |
| Wall sibling | `oak_wall_hanging_sign`: `facing` N/S/W/E × `waterlogged` = **8**; same item | dump |
| Hardness / blast | 1.0 / 1.0 | dump |
| Tool | `mineable/axe`; axe fastest, **no harvest gate**; hand breaks in 1.5 s and drops | dump + Wiki |
| Item | one `oak_hanging_sign` item shared by ceiling + wall forms; stack **16** | dump |
| Light | transparent, `filterLight` 0, emission 0 | dump |
| Collision | ceiling form: none (`boundingBox: empty`, collision shape `[]`); wall form: only the top bracket strip collides (see §1.4) | dump shapes + Wiki |
| Map colour | 13 WOOD for oak (species table in Wiki; e.g. spruce 34, birch 2, crimson 53, warped 56) | Wiki |
| Sound | dedicated `hanging_sign` sound type (break/place volume 1.0, pitch 0.8), not generic wood; cherry/bamboo/nether have variants | Wiki |
| Note-block instrument | bass | Wiki |
| Flammable | **No** — hanging signs do not burn in Java, despite being wood | Wiki |
| Catches fire from lava | Yes for oak (all Overworld woods; crimson/warped No in Java) — lava can ignite adjacent air as if flammable, but the sign itself does not burn | Wiki |
| Fuel | Overworld-wood hanging sign smelts **4 items** = **800 ticks**; crimson/warped are not fuel | Wiki |
| Piston | push reaction Destroy: breaks and drops when pushed/unsupported (Bedrock-only wording on the sign page is about its own interaction note; the piston table lists hanging signs with banners/signs as break-and-drop) `[verify Java drop path]` | Wiki |
| Waterlogging | yes, both forms | dump |
| Fluids | water/lava flow around it; not destroyed by either, so it can steer fluid flow | Wiki |
| Renewable | yes | Wiki |

Family size in the 26.1 dump: **12 species** (oak, spruce, birch,
acacia, cherry, jungle, dark_oak, pale_oak, crimson, warped, mangrove,
bamboo) × (64 ceiling + 8 wall) = **864 states**, 12 items. With
standing + wall signs the whole sign family is 112 states/species
(`oak_sign.md`). Poplar exists only in later snapshots and in the
Faithful clones; it is not in the 26.1 dump or BLOCK-LIST and must not
be invented here.

### 1.2 What `attached` and `rotation` actually mean (clone traps)

- `attached` does **not** mean "has support". It means the two chains
  meet at **one point** on the block above (the up-arrow silhouette).
  `attached=false` is the parallel-chains form under a wide-enough
  block. Every ceiling sign needs support above regardless.
- `rotation` 0 faces south, then increases in 22.5° steps
  (1 = south-southwest, 4 = west, 8 = north, 12 = east,
  15 = south-southeast). The board faces the placing player.
- Placement restricts which rotations are reachable: parallel-chain
  (`attached=false`) and wall forms are cardinal-only (rotations
  0/4/8/12 equivalents); the single-point `attached=true` form allows
  all 16. The state space still allocates all 64 combinations —
  unreachable-by-placement states remain valid via commands/setblock.

### 1.3 Obtaining

- Crafting (dump-verified recipe shape): two iron chains in the top
  corners + six **stripped oak logs** filling the middle and bottom
  rows → **6 oak hanging signs**, crafting table. Species-exact
  stripped *log* (or stripped stem / block of stripped bamboo for
  those species); stripped wood and planks do **not** substitute —
  the same stripped-log-not-wood rule as hanging-sign/shelf recipes
  recorded earlier. Our count-based `Recipe` model can express the
  counts, but the iron chain item/block does not exist here yet.
- Mining either form drops the one shared item; **text is lost**
  (Creative Ctrl+pick-block copying text is the only text-carrying
  path and needs per-stack data).
- Natural loot: oak hanging sign in trail-ruins common suspicious
  gravel, 1 at 2.2% (Wiki). Structure/archaeology scope, absent here.

### 1.4 Placement, support, and collision asymmetry

Three placement outcomes from one item:

1. **Side face of a full block** → `oak_wall_hanging_sign` with a
   solid self-supporting wooden bracket, 4 cardinal facings. If the
   supporting block is later broken, the sign **remains floating** —
   no support pop. Only the bracket collides: dump collision shapes
   are a top strip `y 14/16..1` spanning the full axis along the
   bracket (`[0, 0.875, 0.375]..[1, 1, 0.625]` or the transposed
   `[0.375, 0.875, 0]..[0.625, 1, 1]`, by facing); the board itself
   has no collision. You can stand on the bracket.
2. **Bottom face of a wide-enough block** → ceiling form,
   `attached=false`, parallel chains, cardinal rotations only.
3. **Bottom face of a narrow block** (e.g. a chain), **or sneaking**
   while placing under any block → ceiling form, `attached=true`,
   chains meeting in an up-arrow, all 16 rotations.

Ceiling signs break and drop their item when the block above is
moved, removed, or destroyed. Top-face placement is refused (that is
standing-sign territory, different item). Sneak-place against an
existing sign places a new block instead of opening the editor
(general sneak-bypass). After placing, the editor opens immediately.

Exact support predicate ("wide enough" vs narrow, which bottom faces
qualify, whether another hanging sign's bracket/board can support a
sign below/side) is the shared sturdy-face question; Wiki notes signs
can attach to fences/trapdoors/other signs in the standing-sign case,
so do not assume "full cube above" without verifying per form
`[verify support table]`.

### 1.5 Text model (the block entity)

Same payload shape as standing signs (`oak_sign.md` §1.4), Java NBT
`HangingSign` block entity:

- `front_text` and `back_text`, each 4 lines, a dye `color`
  (default black), `has_glowing_text` bool.
- `is_waxed` bool — waxed signs cannot be edited, dyed, or glowed;
  waxing is irreversible.
- Lines are **narrower than a standing sign's** (width-based limit,
  commonly cited 60 px vs 90 px `[verify exact width]`), so fewer
  characters fit; the editor refuses overflow input.
- Java stores JSON text components; command-placed signs can carry
  click events (`allow_op_features`, permission level 2) — commands
  scope, but the store design must not preclude it. Plain editor
  input is plain text. Unicode/Arabic is an owner question (§5):
  our only font is 5×7 ASCII (`crates/zc-ui/src/font.rs`), rendering
  non-ASCII as `?`.

### 1.6 Interactions (use-on-block)

Right-click an unwaxed sign: dye colours the clicked side (consumed
outside Creative), glow ink sac makes that side glow (bright text +
dark outline, emits no light; plain ink sac reverts), honeycomb
waxes both sides, otherwise the editor opens for the clicked side.
Waxed: no edit/dye/glow. Adventure-mode players cannot edit.
None of dye (beyond 2 colours), glow ink sac, ink sac, or honeycomb
items exist here, and neither does the use-on-block seam itself.

### 1.7 Rendering and texture

- Model: board + two chains (parallel or converging) for ceiling,
  board + bracket + chains for wall, rotated to `rotation`/`facing`.
  This is entity-model geometry in Java (block models only from a
  later snapshot), with text glyph quads on both board faces.
- Faithful: `oak_hanging_sign.png` exists in both sparse clones
  (`textures/block/`), but it is a **model sheet, not a cube tile**:
  64×64 in f32 and 128×128 in f64 (2× the pack tile size), with
  transparent regions (alpha bbox height 56/64). There is no
  `entity/signs/` tree in the clones and nothing sign-shaped is
  bundled in `crates/zc-render/assets/` today. Feeding this sheet to
  the cube-tile pipeline (`cubes2.py`) would stretch it over a cube —
  the lever/candle fake class. It needs the BE/custom-model render
  pass with sheet UVs, or a labelled interim composite.
- Dyed text on east/west-facing signs looks brighter because board
  side-lighting dims but text does not — a rendering detail to pin,
  not a state.

## 2. Current ZaCraftntion state (gap table)

Registry at inspection: 927 states (0–926); no sign or chain rows.

| Need | Today | Gap |
|---|---|---|
| States/item | absent; `ItemDef.max_stack` exists but `block_item()` hardcodes 64 | 64 ceiling + 8 wall states for oak (864 family), 1 item/species at stack 16, fuel 800 |
| Chain feedstock | no `iron_chain` block/item (only chain command blocks) | recipe dead until chain lands; stripped oak log exists |
| BE store | none in `zc-world`; command text is a viewer `HashMap` (`crates/zc-render/examples/viewer.rs:131`), unsaved/unhashed | shared plain-data BE store, sign kind = 2 sides × (4 lines, color, glowing) + waxed; save section; replay hash; cleanup on every removal path |
| Placement | `try_place` (`crates/zc-sim/src/interaction.rs:70`) is single-edit, selected-state only; clicked face used for logs, lever toggle hardcoded; no sneak input, no yaw quantise, no sturdy-face predicate | item→form selection by clicked face, wide/narrow + sneak → `attached`, yaw→rotation (cardinal restriction), support gate, editor-open outcome |
| Support pop | scheduled neighbour updates only; plant pop exists as precedent (`zc-behavior` drops channel) | ceiling pop + item drop on support loss; wall form explicitly never pops; immediate-vs-scheduled seam decision |
| Geometry/collision | `BlockShape` has only Empty/FullCube/Slab/NonFull/Cross; NonFull fallback is a centred 8/16 cube in both mesher and physics extents tables | rotated multi-box model (board/chains/bracket) shared by meshing + targeting; ceiling no-collision vs wall bracket-only collision — one `has_collision` bool per state can split forms, but extents must be per-form/facing, not the fallback cube |
| Editor GUI | `zc-ui` creative inventory only; 5×7 ASCII font | 4-line editor, width limit, front/back tabs, keyboard plumbing; Arabic/Unicode decision |
| Interactions | no use-on-block seam in sim (axe strip still viewer-side) | held-item dispatch dye/glow/ink/wax/edit by clicked side + sneak-bypass; the four item families |
| Rendering | tile-atlas mesher, axis-aligned boxes, stretched inset props | BE render pass: sheet-UV board/chains/bracket at arbitrary yaw + glyph quads both sides, per-side colour, glow pass |
| Props schema | `BlockProps` has blast/push/ignite/burn/map/sound/tool/drop/spawn/sight | no `instrument` (bass), no catches-fire-from-lava bit (ignite/burn 0/0 alone would lose lava adjacency ignition), no `hanging_sign` SoundGroup variant; push Destroy + map 13 + spawn_surface false are expressible |
| Waterlogging/fluids | waterlogged states exist only for leaves/roots; fluids wash away replaceable blocks | dry/wet allocation decision (append-only), place-into-water, flow-around (not washed away, not replaceable) |
| Save | `ZCSAVE01` v1 tagged sections, no BE section | BE section (save v2) or text dies on reload |

## 3. Plan (dependency-ordered)

1. **BE store first** (shared wave with chest/dispenser/furnace/sign):
   plain-data map owned by the world/composition root, kind enum,
   sign payload as §1.5, save v2 section, replay hash, centralised
   cleanup on mine/explosion/setblock/piston/support-pop.
2. **Allocate ceiling + wall together** per species (one item places
   both; allocating 64 without the 8 wall states strands the item):
   species-parameterised `hanging_sign_state(species, form,
   attached/rotation or facing, waterlogged)`; props 1.0/1.0, axe
   no-gate, opacity 0, face occlusion none, push Destroy, map colour
   per species, ignite/burn 0/0, spawn_surface false. Add
   `SoundGroup::HangingSign` (+ cherry/bamboo/nether variants when
   those species land) and decide the `instrument`/lava-ignition
   fields with the note-block/fire waves — do not fake them into
   existing fields.
3. **Item + recipe**: stack-16 item constructor, fuel 800 (0 for
   crimson/warped), recipe 2 iron chains + 6 stripped logs → 6 once
   `iron_chain` exists; until then creative-only, stated plainly.
4. **Placement in sim**: clicked-face form selection, support
   predicate (wide vs narrow underside), sneak forces
   `attached=true`, yaw→rotation quantise with cardinal restriction
   for parallel/wall forms, waterlogged state when placed in water,
   editor-open as an outcome (not viewer guesswork).
5. **Support maintenance**: ceiling pop + drop on support
   loss/move; wall form immune; piston Destroy drops the item and
   clears the BE. Timing follows the shared immediate-update seam.
6. **Use-on-block seam** (also fixes Creative axe-strip): dye/glow/
   ink/wax/edit dispatch, clicked-side resolution against board
   facing, sneak-bypass, waxed lockout. Land dye×16, glow ink sac,
   ink sac, honeycomb with it or the interactions are dead code.
7. **Editor GUI** in `zc-ui`: 4 lines, hanging-sign width limit from
   font metrics shared with the renderer, front/back tabs, opens on
   place and on edit-click, saves on close/distance.
8. **BE render pass**: board/chains/bracket from the Faithful sheet
   (pull/credit per existing pack licence), arbitrary-yaw transform,
   glyph quads both sides, per-side colour, glow full-bright +
   outline, bracket collision/targeting extents shared with physics.
9. **Tests**: form selection per clicked face; wide/narrow/sneak
   `attached` table; rotation quantise + cardinal restriction;
   ceiling pop vs wall float; bracket-only collision; wax locks all
   interactions; dye/glow side isolation; editor width refusal;
   save/load text round-trip; BE cleanup on every removal path;
   fluid flow-around; fuel 800/stack 16 pins.

## 4. Architecture blockers / shared seams

- Block-entity store + save v2 (chest/dispenser/furnace/sign/spawner).
- Immediate neighbour-update vs scheduled pop (sponge/bed/rail/torch).
- Use-on-block + sneak-bypass in sim (axe strip, hoe, sign edit).
- Sturdy-face/support predicate incl. wide-vs-narrow underside
  (torch, ladder, button, hanging sign).
- Multi-box rotated model geometry shared by meshing/physics/targeting
  (stairs, fence, door, candle, lever) + BE render pass with glyphs.
- Waterlogging convention before allocating 72 states/species
  (append-only, one-way).
- Font/Unicode: ASCII 5×7 ceiling for Arabic sign text.
- Missing schema fields: `instrument`, catches-fire-from-lava.

## 5. Owner questions

1. Land hanging signs inside the sign/BE wave (recommended — one
   store, one editor, one render pass for all 48 sign blocks) or
   register inert rows earlier for creative placement? Recommendation:
   hold; an inert board that cannot hold text is the fake class.
2. Arabic/Unicode sign text: ASCII-only first with the limitation
   stated, or a real font + shaping/RTL as its own wave?
3. Interim board rendering composited from the block sheet vs pulling
   full entity sheets up front (atlas cost 0 if sheet-rendered in the
   BE pass; the sheet must never enter the cube-tile atlas).
4. `--` criteria: hold until editor + dye/glow/wax + both sides +
   support asymmetry + save round-trip (recommended), trail-ruins
   loot and JSON click-events excluded or included?

## 6. Uncertainties to verify before coding

Exact support table (which undersides are "wide", sign-on-sign
support), hanging-sign text width (60 px cited), outline/targeting
shapes per form/rotation (collision shapes are dump-verified; outline
is not in the dump), Java piston drop path, default-state property
ordering in the dump, lava-ignition adjacency details, and whether
wall-form placement requires a full block specifically or any sturdy
side face. None invented above; each is flagged where it appears.
