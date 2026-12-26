# oak_sign — deep analysis and exact-parity plan (sign family)

Status: studied; absent entirely (no states, item, texture, text store,
editor, or renderer in `crates/`; only BLOCK-LIST entries). Java Edition
is the target unless stated. Sources: PrismarineJS minecraft-data 26.1 +
1.21.11 `blocks.json`/`items.json` (local `~/workspace/minecraft-data-ref/`,
read directly), Minecraft Wiki "Sign" (from knowledge, constants flagged
`[verify]` where not dump-checked), and the current ZaCraftntion code
cited inline. No state/tile/item ids are claimed — allocation is the
parent's serialised job; this file states counts only. **Family size:
12 species** (oak, spruce, birch, jungle, acacia, cherry, dark_oak,
pale_oak, mangrove, bamboo, crimson, warped) × 4 forms = **48 blocks**,
2 items per species (standing/wall share one item; hanging/wall-hanging
share another), dump-verified in both versions.

## 0. Verdict in one paragraph

A sign is not a wooden decoration cube; it is a **text-bearing block
entity with a two-sided document, an editor GUI, dye/glow/wax item
interactions, and an entity-model renderer** — four systems, none of
which exist here. Per species the standing form is 32 states
(`rotation` 0–15 × `waterlogged`), the wall form 8 (`facing` ×
`waterlogged`), hanging 64 (`attached` × `rotation` × `waterlogged`),
wall-hanging 8: **112 states/species, 1,344 states family-wide**, all
sharing one block-entity payload shape (front text, back text, waxed
flag). The static row is trivial (1.0/1.0, axe-fastest, no harvest gate,
stack 16, no collision, opacity 0). What makes it hard: (1) the
block-entity store (shared with chest/dispenser/furnace analyses — sign
must be a kind in that one store, never a viewer-side `HashMap` like
today's command-block text stand-in), (2) a text editor screen with
per-line width limits and Arabic/Unicode input questions the owner must
decide (our only font is 5×7 ASCII, `zc-ui/src/font.rs`), (3) world-space
text rendering (glyph quads on a rotated board — the tile-atlas mesher
cannot express it; needs a BE render pass), and (4) placement-form
selection (clicked face chooses standing vs wall vs hanging, rotation
from player yaw in 22.5° steps) plus support-pop. Landing an inert
32-state row first would fake parity and must not earn `--`.

## 1. Minecraft spec

### 1.1 Identity and static properties (oak; species differ only in texture/recipe wood)

Dump-verified (26.1 block 210, states 5335–5366, default 5335+17=5352
i.e. rotation 0 dry `[verify default arithmetic]`; 1.21.11 block 209,
states 5134–5165 — identical layout):

| Property | Value | Source |
|---|---|---|
| States | `rotation` 0–15 × `waterlogged` bool = 32 | dump |
| Hardness / blast | 1.0 / 1.0 | dump |
| Tool | `mineable/axe`, axe fastest, **no harvest gate** (hand 30 ticks, drops) | dump + Wiki |
| Item | stack **16** (not 64), shared with `oak_wall_sign` | dump |
| Light | transparent, `filterLight` 0, emission 0 | dump |
| Collision | none (`boundingBox: empty`); outline is a board+post box `[verify exact: standing outline approx x/z 4/16..12/16, y 0..16/16]` | dump + Wiki |
| Map colour | `[verify — likely 13 WOOD for oak, species-tinted for others]` | — |
| Sound | wood sound type | Wiki |
| Instrument | bass (wood) `[verify]` | Wiki |
| Flammable | `[verify ignite/burn odds — wooden signs burn; crimson/warped do not]` | Wiki |
| Fuel | 200 ticks `[verify]` (smelts 1 item) | Wiki |
| Piston | push reaction Destroy (popped, drops item) `[verify]` | Wiki |
| Waterlogging | yes, both forms | dump |
| Renewable | yes | Wiki |

Wall form (26.1 block 224): `facing` × `waterlogged` = 8 states, same
row otherwise. Hanging (block 234): `attached` × `rotation` ×
`waterlogged` = 64; wall-hanging (246): 8. Hanging signs are a separate
item and separate BLOCK-LIST entries; this file covers them as family
context but the plan lands standing+wall first.

### 1.2 Obtaining

- Crafting: **6 planks of the species + 1 stick → 3 signs** (shaped:
  planks in top two rows, stick bottom-centre) `[verify dump recipe]`.
  Species-exact planks — contrast chest's any-planks ring; our count
  model represents it as `ingredients: [(oak_planks,6),(stick,1)]`,
  result 3, table required. Hanging sign: **6 stripped logs of the
  species + 2 chains → 6** (summary-recorded; stripped *log*, not wood;
  chain item absent).
- Mining either form drops the sign item; **text is lost** (no
  shulker-style preservation; pick-block with NBT in Creative is the
  only text-carrying path, out of scope until per-stack data exists).
- Natural generation: village/stronghold/mineshaft signs with preset
  text — structure scope, absent here.

### 1.3 Placement and support

- Clicked **top face** of a sturdy block → standing sign, `rotation`
  from player yaw quantised to 16 steps of 22.5° (rotation 0 = text
  facing south `[verify sign convention]`), board perpendicular to
  view. Clicked **side face** → wall sign, `facing` = clicked face
  direction (text faces away from wall). Clicked **bottom face** →
  refused for standing/wall (hanging sign instead: attached under
  sturdy block, or wall-hanging on a side face near the top
  `[verify wall-hanging placement rule]`).
- Support: standing needs sturdy top face below; wall needs sturdy
  side face behind. Support removed/moved → sign pops and drops its
  item (scheduled vs immediate update = the shared seam decision).
  Water/lava flow washes it away with drop `[verify lava: no drop]`.
- Sneak-place against an existing sign places a new block instead of
  opening the editor (general sneak-bypass rule; our sim has no
  sneak-bypass anywhere yet).
- After placing, the **editor opens immediately** (both sides editable
  via side tabs since 1.20).

### 1.4 Text model (the block entity)

Per sign BE, Java NBT shape (design target, not wire compat):

- `front_text` and `back_text`, each: **4 lines** of text components,
  a dye `color` (default black), `has_glowing_text` bool.
- `is_waxed` bool — waxed signs cannot be edited, dyed, or glowed.
- Line limit is **width-based**, not character count: max text width
  90 px at font scale for standing/wall signs (roughly 15 average
  chars/line), smaller for hanging signs `[verify hanging width]`.
  Editor refuses input beyond width; pasted text truncates per line.
- Text is stored as JSON text components (formatting codes via
  commands only; editor input is plain). Our store should keep plain
  `String` lines + color + glowing per side; component parsing is a
  commands-wave concern. **Unicode**: Java accepts any Unicode the
  font covers; our 5×7 ASCII font renders non-ASCII as `?`. Arabic
  sign text is a real owner use-case (Egyptian Arabic speaker) — see
  owner questions; do not silently ship ASCII-only as "parity".

### 1.5 Interactions (use-on-block)

Right-click an unwaxed sign:

- Holding **dye** → colours the clicked side, consumes dye (Creative:
  no consume). 16 dye colours; default black.
- Holding **glow ink sac** → clicked side glows (text renders bright
  with dark outline, readable in darkness; does **not** emit light).
- Holding **honeycomb** → waxes the sign (both sides locked).
- Otherwise → opens editor for the clicked side.
- Waxed sign: no edit/dye/glow; right-click does nothing (sneak still
  places against it).
- Glow ink sac can be removed with a plain ink sac `[verify]`.

None of dye/glow-ink/honeycomb items exist here (2 of 16 dyes landed in
wave 22); the interaction seam itself (use-on-block with held item,
side selection by clicked face vs sign facing) does not exist — axe
strip is still viewer-side and Survival-only, the known anti-pattern
this must not clone.

### 1.6 Rendering

- Board+post (standing), board only (wall), board+chains (hanging)
  from **entity texture sheets** `entity/signs/oak.png` etc. — the
  Faithful sparse clones here carry only `block/oak_sign.png` item-style
  textures (checked: 12 species × sign/hanging in `textures/block/`,
  no `entity/signs/`), so sheets must be pulled or board faces
  composited from block tiles as a labelled interim.
- Text: glyph quads slightly in front of each board face, centred per
  line, colour per side, glowing = full-bright + outline pass.
  Rotation 0–15 means arbitrary yaw — mesher's axis-aligned boxes
  cannot express the board, let alone text. Needs the BE render pass
  (same pass chest lid needs) with a glyph atlas; our 5×7 font can
  seed it (ASCII only, see §1.4).
- Sign text is visible through… nothing; normal depth. No particles
  except wax/glow feedback `[verify]`.

## 2. Current ZaCraftntion state (gap table)

| Need | Today | Gap |
|---|---|---|
| States/item | absent; registry 674 states, no sign rows | 40 states/species standing+wall (112 with hanging), 1 item/species, stack-16 support in items (check `ItemDef` max stack exists) |
| BE store | none in `zc-world`; command text is viewer `HashMap<BlockPos,String>` (`viewer.rs:133`), unsaved, unhashed | shared plain-data BE store (chest/dispenser design), sign kind = 2 sides × (4 lines, color, glowing) + waxed; save section; replay hash |
| Placement | `try_place` single-edit, no clicked-face form selection, no yaw quantise, no sturdy-face predicate, no sneak-bypass | form selection + rotation-from-yaw + support gate + pop (torch analysis shares sturdy-face/pop) |
| Editor GUI | `zc-ui` creative inventory only; 5×7 ASCII font | text editor screen: 4 lines, cursor, width limit, side tabs, keyboard input plumbing from viewer |
| Interactions | no use-on-block seam in sim | dye/glow/wax/edit dispatch by held item + clicked side; items for dye×16/glow ink/honeycomb |
| Rendering | tile-atlas mesher, axis-aligned NonFull boxes | BE render pass: rotated board + glyph quads both sides, glow pass |
| Physics | NonFull fallback 8/16 cube would collide | no-collision + per-rotation outline targeting |
| Recipes | count model OK | 6 species planks + stick → 3; hanging waits on chain |
| Save | `ZCSAVE01` v1, no BE section | BE section (save v2) or signs lose text on reload |

## 3. Plan (dependency-ordered)

1. **BE store first** (shared wave with chest/dispenser/furnace):
   plain-data map in `zc-world`, kind enum, sign payload as §1.4,
   save v2 section, replay hash includes it, spill/cleanup on every
   removal path centralised at edit application.
2. **Registry rows**: species-parameterised helper
   `sign_state(species, form, rotation/facing, waterlogged)`; props
   1.0/1.0 axe no-gate, opacity 0, push Destroy, spawn_surface false;
   verify map colour/flammability/fuel before arming (do not guess).
3. **Placement**: clicked-face form selection, yaw→rotation quantise,
   sturdy-face support gate, support pop with item drop, waterlog
   state on place into water (when waterlogging lands; until then
   dry-only documented deviation).
4. **Use-on-block seam in sim** (also fixes Creative axe-strip):
   held-item dispatch dye/glow/wax/edit, clicked-side resolution,
   sneak-bypass. Dye items ×16 + glow ink sac + honeycomb land here
   or the interactions are dead code.
5. **Editor GUI** in `zc-ui` (registry-only: screen state in, text
   actions out): 4-line editor, width limit from a font-metrics
   function shared with renderer, front/back tabs, opens on place
   and on edit-click.
6. **BE render pass**: board geometry per form/rotation from entity
   sheets (pull Faithful `entity/signs/` + hanging sheets, licence
   credit as existing packs), glyph atlas from 5×7 font initially,
   per-side colour, glow full-bright+outline.
7. **Hanging signs** after chain item + attached/wall-hanging rules;
   crimson/warped species after Nether wood exists (10 of 12 species
   have planks today; bamboo sign uses bamboo planks).
8. **Tests**: rotation quantise table, form selection per clicked
   face, support pop drops item, wax locks all three interactions,
   dye/glow side isolation, editor width refusal, save/load text
   round-trip, removal-path BE cleanup (mine/explosion/setblock).

## 4. Architecture blockers / shared seams

- BE store + save v2 (chest/dispenser/furnace/sign/spawner all wait).
- Immediate neighbour-update vs scheduled pop (sponge/bed/rail/torch).
- Use-on-block + sneak-bypass in sim (axe strip, hoe till, sign edit).
- Sturdy-face predicate (torch, sign, ladder, button…).
- BE render pass + glyph atlas (chest lid, sign text, banner later).
- Font/Unicode: ASCII 5×7 is a hard ceiling for Arabic text.

## 5. Owner questions

1. Arabic/Unicode sign text: ship ASCII-only first with the limitation
   stated, or pull a proper font (licence + shaping/RTL work) into
   the sign wave? Recommendation: ASCII first, font as its own wave —
   but say so in the report, never call it full parity.
2. Land sign inside the BE wave with chest/dispenser (recommended —
   one store, one save section) or alone earlier with interim store?
3. `--` criteria: hold until editor + dye/glow/wax + both sides +
   save round-trip (recommended), hanging signs excluded or included?
4. Interim board rendering from block tiles vs pulling entity sheets
   up front (atlas tiles: 0 if entity sheets, ~2/species if interim).

## 6. Uncertainties to verify before coding

Map colour per species, flammability odds (incl. crimson/warped
exemption), fuel ticks, exact outline shapes per form/rotation,
rotation-0 facing convention, hanging text width, wall-hanging
placement rule, ink-sac un-glow, lava wash drop behaviour, recipe
dump check, default-state arithmetic. None invented above; each is
flagged where it appears.
