# loom — deep analysis and exact-parity plan

Sources: PrismarineJS minecraft-data dump local `26.1` + `1.21.11`
(read directly), Minecraft Wiki "Loom" / "Banner" (constants not in
dump flagged `[verify]`), and the sibling analysis
`docs/blocks/analysis/white_banner.md` (banner family; loom mechanics
pinned there §1.3). Java Edition is the target; Bedrock divergences
flagged where known. No code/BLOCK-LIST/commit touched by this file;
state 871 landed concurrently in the parent wave and is audited here.

## Headline

**Inert cube landed, identity (banner-pattern workstation) entirely
absent, orientation missing.** The row at state 871 gets the static
numbers right — hardness/blast 2.5/2.5, axe-fastest, opaque, map 13,
wood sound, stack-64 self-drop item, Faithful top/side tiles in both
packs — but Minecraft's loom has **4 `facing` states** with a distinct
front face, and ours is 1 state that renders the side tile on all four
horizontal faces (front and bottom tiles exist in both Faithful clones
but were not copied; bottom falls back to oak planks). Worse, the
block's whole purpose does not exist: no banner block/item, no
per-stack pattern data, no loom GUI, no dyes beyond yellow/red, no
banner-pattern items, and no use-on-block seam to open anything. It is
also **uncraftable**: the recipe (2 string + 2 planks) is absent even
though string and planks both exist, so today it is creative/`/give`
only. Landing the cube is fine as a row; calling it parity would be
fake — a loom that cannot weave.

## 1. Minecraft spec

### 1.1 Static row (dump-verified, identical 26.1 + 1.21.11)

| Property | Value | Source |
|---|---|---|
| States | **4** — `facing` ∈ {north, south, west, east} | dump (26.1 block 838, states 20738–20741) |
| Hardness / blast | 2.5 / 2.5 | dump |
| Tool | `mineable/axe`, speed only — **no harvest gate** (drops itself by hand) | dump (no `harvestTools`) |
| Opacity / emission | filterLight 15, emitLight 0, opaque full cube | dump |
| Item | stack 64, self-drop | dump |
| Map colour | 13 WOOD `[verify]` | Wiki / landed row |
| Sound | wood `[verify dedicated loom type]` | Wiki |
| Flammable | wooden workstation; ignite/burn odds `[verify]` | Wiki |
| Fuel | burns as fuel `[verify ticks — wooden blocks typically 300]` | Wiki |
| Instrument | bass `[verify]` | Wiki |

Negative pins: **not** a redstone component (no output, no comparator
reading), **not** a block entity in Java (no stored inventory —
contents are returned on close, see §1.3), no waterlogged state,
piston push reaction normal (movable), does not need support (floats
like other workstations), not spawn-proof on top (full opaque cube).

### 1.2 Placement and model

- Placed facing **toward the player** horizontally (front face looks
  at the placer), like furnace/carved pumpkin — the inverse of the
  piston convention already in `try_place`. Vertical look never
  produces up/down facing; yaw quantises to 4.
- Model is a full cube with four distinct tiles: top, bottom, side
  (×3: back + two sides), and **front** (the woven-cloth face).
  Faithful ships all four (`loom_top/bottom/side/front.png`, verified
  in f32 + f64 clones). Front direction is state-derived, so the
  mesher needs the facing→front-face mapping, not a static per-state
  tile table clone.
- Collision/outline: full cube. No custom geometry needed — this is
  one of the cheap workstation rows once facing exists.

### 1.3 The weaving GUI (identity)

- Right-click opens the loom screen (use-on-block; sneak-bypass places
  a block against it instead). Slots: **banner + dye + optional
  banner-pattern item**, plus a pattern-selection list and a preview
  of the resulting banner.
- Choosing a pattern **consumes 1 dye**, never the pattern item, and
  appends one `(pattern, dye colour)` layer to the banner. The banner
  stays in the slot; repeated picks stack layers one dye at a time.
- **Survival cap: 6 layers** — the loom refuses a 7th (pattern list
  empties/disables). The data model must not hard-cap at 6: ominous
  banners carry 8 and command banners render up to 16 (white_banner
  §1.2); the cap is a loom rule, not a storage rule.
- Catalogue: **32 dye-only patterns** + **10 pattern-item patterns**
  (flower, creeper, skull, mojang/thing, field-masoned,
  bordure-indented, globe, piglin/snout, flow, guster — item ids
  dump-verified, stack **1** each). Pattern items gate their pattern:
  without the item in the third slot that pattern is not offered
  `[verify exact UI gating — hidden vs greyed]`.
- Closing the screen returns all slot contents to the player (or drops
  them if inventory is full `[verify]`); nothing persists in the
  block. Breaking the loom mid-use by another player/piston: contents
  behaviour `[verify]` — pin before implementing multiplayer-ish edge
  cases; single-player viewer can return-to-inventory on close only.
- Dye slot accepts any of the **16 dyes**; banner slot accepts any of
  the 16 banner colours (standing/wall share one item). Invalid items
  refuse the slot (no partial consumption ever: dye is consumed only
  on a successful pattern pick).

### 1.4 Recipe, generation, consumers

- Crafting: **2 string over 2 planks** (any planks species) → 1 loom;
  inventory-legal (2×2). String from cobweb/spiders; planks exist.
- Generation: village shepherd houses; shepherd **job-site block**
  (villager claiming, profession, trades — all absent here).
- Consumers: banner patterning (identity, above); observer detects
  placement only (no pattern-change update, since no BE) `[verify]`;
  fuel/flammability rows above. No comparator, no hopper interaction
  (not a container — hoppers cannot insert/extract; negative pin vs
  chest/furnace assumptions).

## 2. Current ZaCraftntion state

- Registry: state **871** `zc:loom`, `opaque_cube(2.5, Axe)`, props arm
  blast 2.5 / map 13 / `SoundGroup::Wood`, no harvest gate — static
  row correct. Item row exists (`block_item`, stack 64).
- **Facing absent**: 1 state vs Minecraft 4. Mesher maps up→`LOOM_TOP`
  (tile 407), down→oak planks, all sides→`LOOM_SIDE` (tile 408). The
  front face — the block's visual identity — never renders;
  `loom_front.png` / `loom_bottom.png` not copied into either pack.
- **Recipe absent** though `zc:string` (material item, cobweb drop)
  and all planks exist: creative-only today. XS to land.
- **No banner at all**: no banner states/item/recipe, no per-stack
  item payload (`ItemStack { item, count, damage }`, merge by id
  only — patterned banners would silently merge), no BE store, no
  cloth renderer, Faithful clones lack `entity/banner/` sheets
  (white_banner §2 — the hardest wall is shared, not loom-private).
- **No use-on-block seam**: `try_place` hard-codes the lever toggle;
  there is no GUI-opening interaction kind, no sneak-bypass, and
  `zc-ui` has no container/workstation screen beyond inventory.
- Dyes: yellow + red only (14 missing); banner-pattern items: none
  of the 10. Villager job-site claiming absent. Flammability/fuel
  rows for the loom unrecorded (shared workstation audit).

## 3. Gap table

| # | Gap | Severity |
|---|---|---|
| 1 | Banner + per-stack pattern data + merge identity (white_banner blocker) | blocker |
| 2 | Use-on-block seam + workstation GUI screen (banner/dye/pattern slots, preview, pattern list) | identity |
| 3 | 42-pattern catalogue as data + 10 pattern items (stack 1) + 14 missing dyes | identity |
| 4 | Facing: 4 states, place-toward-player, front/bottom tiles + mesher front mapping | identity (visual) |
| 5 | Recipe 2 string + 2 planks (ingredients exist) | XS |
| 6 | Layer-cap rule (loom refuses 7th; storage uncapped to 16) + dye-consumption semantics | identity |
| 7 | Shepherd job site / village generation | deferred consumer |
| 8 | Flammability/fuel/instrument rows, pin tests (zero exist) | XS |

## 4. Dependency-ordered plan

1. **XS row pass now** (no dependencies): recipe; copy front/bottom
   tiles both packs; flammability/fuel rows `[verify]` first; pin
   tests (2.5/2.5, axe speed-only hand-drop, opaque, stack 64).
   Facing allocation is append-only — decide the 4-state layout with
   the other facing workstations (furnace family) so placement code
   is written once: facing toward placer, front tile on facing face.
2. **Per-stack item data** (shared decision, white_banner §4 step 1):
   typed payload on `ItemStack` — banner layers + custom name first;
   merge/stack identity compares payload. Loom output is meaningless
   without it; do not land a GUI that writes into a void.
3. **Banner family** (white_banner plan): states, BE kind, cloth
   renderer, pattern-sheet sourcing (owner/licence question).
4. **Use-on-block seam** (shared): interaction kind for workstation
   open, sneak-bypass, return-contents-on-close; lever toggle moves
   onto the seam. Loom is a clean proving case (no BE, no ticking).
5. **Loom GUI + catalogue**: pattern table as data (32 + 10, pattern
   item gating), dye consumption, 6-layer loom cap, preview render
   reusing the banner cloth compositor. Logic in `zc-items`/sim, not
   UI — UI sends pattern-pick intents, sim validates and consumes.
6. **Dyes + pattern items**: remaining 14 dyes (own wave), 10 pattern
   items stack-1 with their crafting/loot sources.
7. **Consumers**: shepherd job site with villager professions;
   village generation with structures.

Acceptance sketch: place loom from 4 yaw quadrants → front faces
placer each time; craft from cobweb string + any planks; weave 6
layers consuming 6 dyes, 7th refused, pattern item unconsumed;
close GUI → contents returned; break by hand → self-drop; hopper
cannot interact; sneak-click places block instead of opening.

## 5. Owner questions

1. Facing allocation now (append 3 states, front tile live) vs waiting
   for the facing-workstation batch — recommended now, it is the
   visual identity and append-only either way.
2. `--` criteria: recommended held until weaving works end-to-end
   (banner + GUI + catalogue + cap), not for the cube row; the
   creative-only interim is the same class call as purpur/quartz.
3. Pattern-sheet texture sourcing (Faithful lacks `entity/banner/`)
   is shared with white_banner — one decision covers both.
