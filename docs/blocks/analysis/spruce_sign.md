# spruce_sign — deep analysis and exact-parity plan

Status: studied; absent entirely (no states, item, bundled texture, text
store, editor, or renderer in `crates/`; BLOCK-LIST entry only, unmarked).
Java Edition is the target. This is the spruce member of the sign family
whose full system analysis lives in `oak_sign.md` (same directory) — read
that first; this file pins the spruce-specific numbers and deltas and does
not repeat the family plan. Sources: PrismarineJS minecraft-data 26.1
`blocks.json`/`items.json` (local `~/workspace/minecraft-data-ref/`, read
directly), Minecraft Wiki "Sign" from knowledge (constants flagged
`[verify]` where not dump-checked), current ZaCraftntion code cited inline.
No state/tile/item ids are claimed — allocation is the parent's serialised
job; counts only.

## 0. Verdict in one paragraph

Identical machine to oak_sign, different wood: a **text-bearing block
entity** (two-sided 4-line document, dye/glow/wax interactions, editor
GUI, entity-model + glyph renderer), not a decoration cube. Standing form
32 states (`rotation` 0–15 × `waterlogged`), wall form 8 (`facing` ×
`waterlogged`) sharing one stack-16 item; hanging forms are separate
BLOCK-LIST entries (64 + 8 states, separate item). Spruce is one of the
cheapest species to land once the family systems exist — spruce planks,
spruce logs/stripped logs, and both Faithful block tiles already exist —
but landing an inert 32-state row before the block-entity store, editor,
and BE render pass would fake parity and must not earn `--`.

## 1. Minecraft spec (spruce)

Dump-verified (26.1): `spruce_sign` block 211, states 5367–5398;
`spruce_wall_sign` block 225, states 5835–5842; `spruce_hanging_sign`
block 235, states 5971–6034; `spruce_wall_hanging_sign` block 247, states
6683–6690. Item `spruce_sign` id 990, stack **16**, shared standing+wall.
Family context: 12 species × 4 forms = 48 blocks, 112 states/species,
1,344 family-wide (oak_sign.md §0).

| Property | Value | Source |
|---|---|---|
| States (standing) | `rotation` 0–15 × `waterlogged` = 32 | dump |
| States (wall) | `facing` N/S/W/E × `waterlogged` = 8 | dump |
| Hardness / blast | 1.0 / 1.0 | dump |
| Tool | `mineable/axe`, axe fastest, **no harvest gate** (hand drops it) | dump |
| Light | transparent, `filterLight` 0, emission 0 | dump |
| Collision | none (`boundingBox: empty` standing/wall/hanging; wall-hanging `block` in dump — outline-only, still no collision `[verify]`) | dump |
| Map colour | spruce wood colour, expected **34** (matches our spruce planks/log-inner arm, `builtin.rs:4446`) `[verify against Mojang MapColor]` | code + inference |
| Sound | wood sound type | Wiki |
| Instrument | bass (wood) `[verify]` | Wiki |
| Flammable | yes — spruce is ordinary wood (crimson/warped are the exempt species); ignite/burn odds `[verify]` | Wiki |
| Fuel | 200 ticks `[verify]` | Wiki |
| Piston | push reaction Destroy (popped, drops item) `[verify]` | Wiki |
| Waterlogging | yes, all forms | dump |

### 1.1 Obtaining

- Crafting: **6 spruce planks + 1 stick → 3 spruce signs**, species-exact
  planks (not any-planks; contrast chest). Our count-recipe model
  represents it directly; spruce planks (state 172) and stick both exist.
- Hanging: 6 **stripped spruce logs** (not wood) + 2 chains → 6; chain
  item absent, so hanging waits regardless of species.
- Mining either form drops the sign item; **text is lost** (no
  shulker-style preservation).
- Natural generation: preset-text village/stronghold/mineshaft signs —
  structure scope, absent here.

### 1.2 Placement, text, interactions, rendering

All family-shared; see oak_sign.md §1.3–1.6 for the full spec. Spruce
deltas: none in behaviour. Summary of what must exist: clicked-face form
selection (top → standing with rotation from player yaw in 22.5° steps;
side → wall facing away; bottom → refused/hanging), sturdy-face support
with pop-and-drop on support loss, editor opens on place, per-side
4 lines with width-based limit (~90 px standing/wall), dye colour +
glow-ink + honeycomb-wax use-on-block dispatch by clicked side,
sneak-bypass, board+post entity model with glyph quads both sides
(glow = full-bright + outline, emits no light).

Textures: Faithful `block/spruce_sign.png` and
`block/spruce_hanging_sign.png` verified present in both f32 and f64
sparse clones; **not bundled** in either pack under
`crates/zc-render/assets/packs/` (no sign tiles). The real board texture
is the entity sheet `entity/signs/spruce.png`, absent from the clones
(they carry `textures/block/` only) — pull entity sheets for the family
wave or composite board faces from block tiles as a labelled interim
(oak_sign.md owner question 4).

## 2. Current ZaCraftntion state (gap table)

| Need | Today | Gap |
|---|---|---|
| States/item | absent; no sign rows in registry, no sign item | 32 + 8 states (112 with hanging), 1 item; `ItemDef.max_stack` field exists (`zc-items/src/lib.rs:49`) so stack 16 is representable today |
| Feedstock | spruce planks, spruce log family, stick all landed | recipe row only (6 spruce planks + stick → 3); hanging blocked on chain item |
| BE store | none in `zc-world`; command-block text is a viewer `HashMap`, unsaved/unhashed | shared plain-data BE store, sign kind = 2 sides × (4 lines, color, glowing) + waxed; save v2 section; replay hash |
| Placement | `try_place` single-edit, no clicked-face form selection, no yaw quantise, no sturdy-face predicate, no sneak-bypass | form selection + rotation-from-yaw + support gate/pop |
| Editor GUI | `zc-ui` creative inventory only; 5×7 ASCII font (`zc-ui/src/font.rs`) | 4-line editor, width limit, front/back tabs, keyboard plumbing; Arabic/Unicode is an owner decision, ASCII-only must not be called parity |
| Interactions | no use-on-block seam in sim (axe strip still viewer-side, Survival-only) | dye/glow/wax/edit dispatch; dye ×16 (2 landed), glow ink sac, honeycomb items absent |
| Rendering | tile-atlas mesher, axis-aligned boxes; no sign tiles bundled | BE render pass: rotated board + glyph quads both sides, glow pass; entity sheets or labelled interim tiles |
| Physics | NonFull fallback would collide | no-collision + per-rotation outline targeting |
| Save | `ZCSAVE01` v1, no BE section | signs lose text on reload until save v2 |

## 3. Plan (dependency-ordered; family wave, spruce rides it)

1. **BE store + save v2** (shared with chest/dispenser/furnace): sign
   payload per oak_sign.md §1.4, cleanup centralised at edit application.
2. **Species-parameterised registry rows** for all 12 species at once
   (spruce: 32 + 8 states, props 1.0/1.0 axe no-gate, opacity 0, push
   Destroy, spawn_surface false, map colour verified before arming);
   one item per species, `max_stack: 16`; spruce recipe row lands here.
3. **Placement**: clicked-face form selection, yaw→rotation quantise,
   sturdy-face support, pop with drop, waterlogged state when
   waterlogging lands (dry-only documented deviation until then).
4. **Use-on-block seam** (also fixes Creative axe-strip): dye/glow/wax/
   edit by held item + clicked side, sneak-bypass; missing items land
   here or the interactions are dead code.
5. **Editor GUI** in `zc-ui`: 4 lines, shared font-metrics width limit,
   side tabs, opens on place and edit-click.
6. **BE render pass**: board per form/rotation from entity sheets
   (Faithful credit as existing packs), glyph atlas seeded from 5×7
   font, per-side colour, glow pass.
7. **Hanging forms** after chain item; spruce hanging needs stripped
   spruce log (exists) + chains (absent).
8. **Tests**: rotation quantise table, form per clicked face, support
   pop drops item, wax locks edit/dye/glow, dye/glow side isolation,
   editor width refusal, save/load text round-trip, BE cleanup on
   mine/explosion/setblock; spruce recipe species-exactness (oak planks
   must not craft spruce signs).

Registration-first note (owner decision 2026-12-26, systems later): if
rows land before the BE wave, spruce_sign is creative-inventory-only
decoration with no text — label it as such, never `--`.

## 4. Architecture blockers / shared seams

- BE store + save v2 (chest/dispenser/furnace/sign/spawner all wait).
- Immediate neighbour-update vs scheduled support pop.
- Use-on-block + sneak-bypass in sim; sturdy-face predicate.
- BE render pass + glyph atlas; font/Unicode ceiling for Arabic text.
- Waterlogged-state allocation (append-only, one-way) for the family.

## 5. Owner questions (inherited from oak_sign.md, unchanged)

1. Arabic/Unicode sign text: ASCII-first with stated limitation, or
   proper font (licence + shaping/RTL) in the sign wave?
2. Sign inside the BE wave with chest/dispenser (recommended) or alone
   earlier with an interim store?
3. `--` criteria: hold until editor + dye/glow/wax + both sides + save
   round-trip (recommended); hanging forms included or excluded?
4. Interim board from block tiles vs pulling Faithful entity sheets
   up front?

## 6. Uncertainties to verify before coding

Map colour 34, flammability odds, fuel ticks, instrument, push reaction,
exact outline shapes per form/rotation, rotation-0 facing convention,
wall-hanging dump `boundingBox: block` vs no-collision, hanging text
width, ink-sac un-glow, lava wash drop behaviour. None invented above;
each flagged where it appears.
