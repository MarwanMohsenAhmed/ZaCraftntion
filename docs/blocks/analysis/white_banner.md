# white_banner — deep analysis and exact-parity plan (banner family)

Status: studied; absent entirely (no states, item, texture, pattern
store, loom, or renderer in `crates/`; only BLOCK-LIST entries
`white_banner` … `black_banner` + `white_wall_banner` …). Java Edition
is the target unless stated. Sources: PrismarineJS minecraft-data 26.1 +
1.21.11 `blocks.json`/`items.json` (local `~/workspace/minecraft-data-ref/`,
read directly), Minecraft Wiki "Banner" (constants flagged `[verify]`
where not dump-checked), and the current ZaCraftntion code cited inline.
No state/tile/item ids are claimed — allocation is the parent's
serialised job; this file states counts only. **Family size: 16 colours
× 2 forms = 32 blocks** (standing `*_banner` + wall `*_wall_banner`),
**16 items** (standing/wall share one item per colour), dump-verified
in both versions. White is the representative; colours differ only in
base dye, map colour, and recipe wool.

## 0. Verdict in one paragraph

A banner is not a cloth cube; it is a **pattern-bearing block entity
whose entire identity is user data** — an ordered list of up to 6
survival pattern layers (pattern × dye colour) on a coloured base,
authored in a loom GUI, preserved through mining, copying, cauldron
washing, shield decoration, and map markers, and rendered as a waving
cloth model with per-layer masked textures. The static row is trivial:
standing form 16 states (`rotation` 0–15), wall form 4 (`facing`),
1.0/1.0, axe-fastest with no harvest gate, stack 16, no collision,
opacity 0 — **20 states/colour, 320 states family-wide**. What makes
it hard: (1) **per-stack item data** — a patterned banner item carries
its layers in the inventory, and `ItemStack` today is
`{item, count, damage}` (`crates/zc-items/src/lib.rs:595`), so two
different designs are literally indistinguishable and unstackable-with-
each-other semantics cannot be expressed; (2) the **block-entity
store** shared with chest/dispenser/furnace/sign analyses — banner must
be a kind in that one store, with save/replay coverage; (3) the **loom**
workstation + pattern catalogue (32 dye-only patterns + 10 pattern-item
patterns) and dye items (only yellow/red exist today); (4) **entity-
model rendering** — pole + crossbar + hanging cloth with a sway
animation and layer compositing, none of which the tile-atlas mesher
can express, and the Faithful sparse clones here carry no
`entity/banner/` sheets at all (checked: no banner textures under
`~/workspace/faithful-ref/f32|f64/assets/minecraft/textures/`).
Landing an inert 16-state row first would fake parity and must not
earn `--`.

## 1. Minecraft spec

### 1.1 Identity and static properties (white; family differs by colour)

Dump-verified (26.1 block 563, states 12927–12942, default 12935 =
rotation 8; 1.21.11 block 561, states 12725–12740, default rotation 0 —
**default rotation differs between versions**, pin 26.1's):

| Property | Value | Source |
|---|---|---|
| States (standing) | `rotation` 0–15 (22.5° steps) = 16 | dump |
| States (wall) | `facing` north/south/west/east = 4 | dump |
| Hardness / blast | 1.0 / 1.0 | dump |
| Tool | `mineable/axe`, axe fastest, **no harvest gate** (hand 30 ticks, drops) | dump + Wiki |
| Item | stack **16**, shared standing/wall; patterned banners do not stack with different designs `[verify exact stacking rule]` | dump + Wiki |
| Light | transparent, `filterLight` 0, emission 0 | dump |
| Collision | none (`boundingBox: empty`); outline is pole+cloth box `[verify exact extents]` | dump |
| Map colour | dye colour of base (white = 8 SNOW) `[verify per colour, reuse wool table]` | Wiki |
| Sound | wood sound type `[verify]` | Wiki |
| Instrument | bass (wood) `[verify]` | Wiki |
| Flammable | `[verify ignite/burn odds — banners burn]` | Wiki |
| Fuel | not fuel `[verify]` | Wiki |
| Piston | push reaction Destroy (popped, drops item **with patterns**) `[verify]` | Wiki |
| Waterlogging | **no** (neither form has the property) | dump |
| Renewable | yes (wool + stick) | Wiki |

Negative pins: banner is **not** a redstone component, **not**
conductive, does not block fluids by waterlogging (fluids wash it away
with drop `[verify]`), and the wall form is a separate block that
cannot be obtained as an item — placement form is chosen by clicked
face, exactly like signs/torches.

### 1.2 Obtaining

- Crafting: **6 wool of one colour + 1 stick → 1 banner** (wool in top
  two rows, stick bottom-centre, shaped, table). Colour-exact wool —
  our count model represents white as
  `ingredients: [(white_wool,6),(stick,1)]`, table required. All 16
  wool items already exist (`fuel_block` rows, `zc-items` line 362+),
  so the recipe resolves the day the item lands; survival wool source
  (sheep) is still absent.
- Mining either form drops the banner item **preserving patterns and
  custom name** — the shulker-style preservation sign text does *not*
  get. This is the identity rule: every removal path (mine, explosion,
  piston pop, support loss, fluid wash) must pay the patterned item,
  never a blank one.
- Copying: patterned banner + blank banner of the **same base colour**
  in a crafting grid → 2 patterned banners (pattern source not
  consumed beyond the blank) `[verify]`. Requires per-stack data +
  a recipe kind our count-only `Recipe` cannot express.
- Generation: village banners, end-city banners, pillager-outpost
  **ominous banner** (8 layers, exceeds the loom's 6 — data model must
  not hard-cap at 6; command/ominous banners render up to 16 layers
  `[verify]`). Structures absent here; recorded as consumers.
- Ominous banner also drops from patrol/raid captains; Bad Omen is now
  via ominous bottle (1.21+), banner itself is a trophy. Captains/
  raids absent; do not wire Bad Omen to the banner item.

### 1.3 Patterns and the loom

- A banner = base colour + ordered layers; each layer is
  `(pattern, dye colour)`, rendered bottom-to-top, order is semantic.
- **Loom** (2 string + 2 planks, shepherd job site): slots banner +
  dye + optional banner-pattern item; choosing a pattern consumes
  **1 dye**, never the pattern item, appends one layer. Survival cap
  **6 layers**; loom refuses a 7th.
- Catalogue: **32 dye-only patterns** (stripes, crosses, borders,
  gradients, cantons, roundel, lozenge, …) + **10 pattern-item
  patterns** (flower, creeper, skull, mojang/thing, field-masoned,
  bordure-indented, globe, piglin/snout, flow, guster — item list
  dump-verified in both versions). Pattern items are crafted
  paper + themed item (6 of them) or looted/traded (globe, snout,
  flow, guster).
- Cauldron washing removes the **top** layer per use, consuming water
  level `[verify]`; shields cannot be washed (negative pin).
- Dyes: 16 dye items needed; today only yellow + red exist. Dye
  crafting/dyeing is its own wave; banner must not invent a private
  dye table.

### 1.4 Placement, support, physics

- Clicked top face → standing form, `rotation` from player yaw
  quantised to 16 steps (same quantise as standing sign — share the
  helper, do not re-derive the sign convention twice).
- Clicked side face → wall form, `facing` away from the wall; needs
  sturdy-face support behind it; underside click refuses `[verify
  snap-to-valid-attachment search, cf. torch analysis]`.
- Standing form needs support below `[verify exact predicate — solid
  top face]`; support loss pops it **with patterns**.
- No collision; entities walk through the cloth. Outline/targeting box
  is the pole+cloth extents, rotated for standing form — physics
  raycast currently assumes axis-aligned extents per state
  (`zc-physics/src/shapes.rs` `non_full_shape`), so 16 rotations need
  either rotated-box targeting or a documented AABB approximation.
- Cloth sways with time (and wind in newer versions `[verify]`) —
  animation is render-side, must not enter sim/replay state.

### 1.5 Consumers (recorded, mostly absent here)

- **Shield decoration**: shield + banner (shapeless) → patterned
  shield, banner consumed, shield must be undecorated, cannot be
  re-done or washed. Needs per-stack data on shield too (base colour
  + layers) — same data component, second consumer.
- **Map marker** (Java only): use a filled map on a placed banner →
  coloured marker at its position; anvil-renamed banner shows its
  name. Needs maps + custom-name item data + use-on-block seam.
- **Loom** as shepherd workstation; villager job-site claiming absent.
- Banner patterns on **item rendering**: inventory icon shows the
  design (mini cloth render), tooltip lists layers `[verify]` —
  `zc-ui` has no per-stack icon path today.
- Comparator/redstone: none (negative pin). Observer detects
  placement/pattern change only via block update `[verify]`.

## 2. Current ZaCraftntion state

- Registry 776 states, tiles 317 (atlas cap 256 already exceeded by
  family allocations — see atlas-strategy blocker in summary; banner
  needs **0 atlas tiles** if rendered as BE model, which is another
  argument for the BE render pass over composite tiles).
- No banner states/item/recipe; wool family landed (604–619) with
  corrected map colours — reuse that table, do not re-derive.
- `ItemStack { item, count, damage }` — no per-stack payload; merging
  (`Inventory::add`) merges by item id only, so patterned banners
  would silently merge and lose designs. **This is the hardest wall:**
  banner, shield, shulker, written book, and enchanted gear all need
  the same per-stack data decision.
- No block-entity store in `zc-world`; command-block text lives in a
  viewer `HashMap` (the anti-pattern every BE analysis flags).
- No use-on-block seam (lever toggle hard-coded in `try_place`,
  `zc-sim/src/interaction.rs`); no sturdy-face predicate; placement
  form selection absent (wall torch/sign share the hole).
- Mesher emits per-face atlas tiles + Cross quads only; no rotated
  boxes, no cloth plane, no layer compositing, no time uniform.
  Faithful clones lack `entity/banner/` pattern sheets — texture
  sourcing is an owner/licence question, not a copy job.
- Dyes: yellow/red only. Loom, cauldron, shield, map, anvil: absent.
- Save format v1 has no BE section and no per-stack item data;
  inventory itself is not persisted yet.

## 3. Gap table

| # | Gap | Severity |
|---|---|---|
| 1 | Per-stack item data (layers + name) + merge/stack identity rules | blocker |
| 2 | Block-entity store kind + save v2 + replay hash coverage | blocker |
| 3 | Loom block + GUI + 42-pattern catalogue + pattern items + 16 dyes | identity |
| 4 | BE cloth renderer (pole/crossbar/cloth, sway, layer masks) + Faithful sheet sourcing | identity |
| 5 | Placement form selection + yaw quantise + sturdy-face support + pop-with-patterns on every removal path | high |
| 6 | Copy recipe + cauldron wash (recipe kinds beyond count model) | medium |
| 7 | Shield decoration, map marker, anvil rename consumers | medium |
| 8 | Rotated outline/targeting for 16 rotations | medium |
| 9 | Inventory icon/tooltip per design; creative-inventory hiding of 320 states | low |
| 10 | Generation (village/end city/ominous) + captain drop | deferred |

## 4. Plan (dependency-ordered)

1. **Per-stack data decision first** (owner): a `StackData` payload on
   `ItemStack` (banner layers, custom name; later shield/shulker/
   enchants) with equality-driven merging — identical designs stack
   to 16, different designs never merge. This changes `zc-items`,
   item-drop entities, save, and replay; do it once, generically.
2. **BE store kind** in the shared plain-data store (chest/dispenser/
   furnace/sign design): banner payload = base colour is in the state,
   layers + name in the BE; spill/pop centralised at edit application
   so patterns survive every removal path exactly once.
3. **Registry family**: 16 colours × (16 rotation + 4 facing) = 320
   states via descriptor (colour table shared with wool), 16 items
   stack-16, recipe per colour. Creative inventory shows 16 items,
   not 320 states.
4. **Placement wave** shared with wall torch/sign: clicked-face form
   selection, yaw→rotation quantise helper, sturdy-face predicate,
   support pop paying the patterned item.
5. **Renderer**: BE pass drawing pole/crossbar/cloth with sway;
   pattern masks composited per layer in dye colour. Texture source
   decision (Faithful entity sheets are not in the sparse clones —
   pull them under the same licence/credit rules, or procedural masks
   labelled as such). 0 atlas tiles.
6. **Loom + dyes**: loom block/GUI, pattern catalogue as data
   (32 + 10), pattern items, remaining 14 dyes. Loom logic in
   `zc-items`/root, GUI slot views in `zc-ui`.
7. **Copy/wash/shield/map** consumers in that order; each is a recipe-
   kind or use-seam extension, none may special-case banner in the
   viewer.
8. **Tests**: pattern preservation across mine/piston/explosion/
   support-loss/wash; merge identity (same design stacks, different
   doesn't); loom cap 6 + dye consumption + pattern item not consumed;
   copy same-colour rule; rotation quantise table; save/load and
   replay hash round-trip with layers.

## 5. Architecture blockers

- Per-stack data is a cross-cutting format decision (items, drops,
  save, replay, UI icons) — banner must not land before it, or
  patterned banners will merge/lose data silently.
- BE store + immediate neighbour-update seam (support pop timing)
  shared with sponge/dispenser/note/bed/sign; delay-1 pop is a
  labelled deviation, not parity.
- BE render pass + time uniform (also unblocks fire/fluid animation);
  atlas compositing per design would explode the 256-tile cap and is
  rejected.
- Recipe model: copy recipe and shield decoration need
  data-carrying results — extend `Recipe` with a result-data hook
  rather than a banner special case.

## 6. Owner questions

1. Per-stack data shape: generic component map vs typed enum payload?
   (Typed enum recommended; banner + name first, shield second.)
2. Land banner inside the BE wave (with chest/sign) or after loom/
   dyes exist? (Recommended: states+item+placement with BE wave,
   patterns when loom lands; `--` only after loom + preservation
   matrix + visual verdict on cloth sway.)
3. Pattern texture sourcing: pull Faithful `entity/banner/` sheets
   (licence credit) vs procedural masks?
4. `--` criteria: full pattern identity, or plain-banner parity first
   with patterns as a named deferral?

Uncertainties flagged `[verify]` above (outline extents, flammability,
fuel, stacking rule, wash water cost, sway/wind, tooltip format) must
be checked against Wiki/decompiled data before coding; none were
invented.
