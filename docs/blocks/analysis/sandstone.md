# sandstone — deep analysis and exact-parity plan

Block: `minecraft:sandstone` → ZaCraftntion `zc:sandstone`,
state **599**, tiles **136** (top) / **137** (side) / **138**
(bottom). Analysed at HEAD `9186b24` (wave 20 landed in
`125281c`; registry 604 states, tiles 142/256 at that commit).
Concurrent uncommitted work in the tree after that commit is
not counted as landed here. Sources: PrismarineJS
minecraft-data 26.1 + 1.21.11 local dumps (read directly),
Minecraft Wiki `Sandstone` (infobox, breaking table, generation,
recipes, stonecutting, smelting). Conflict order: official >
structured dump > Wiki. The dump has no map colours or
generation data, so those are Wiki-sourced and flagged.

## 0. Verdict in one paragraph

The cube itself is nearly exact — single state, hardness/blast
0.8/0.8, opaque full cube, map colour 2 SAND, stone sound,
Faithful top/side/bottom tiles in both packs, stack-64 item,
self-drop, no gravity — but wave 20 shipped **two live
behaviour bugs** and left the block's main natural source
unbuilt. Bug 1: the props arm never sets
`requires_correct_tool`/`tool_tier`, so sandstone is
hand-harvestable here (24 ticks, drops itself) where Minecraft
requires any pickaxe (hand: 80 ticks, drops nothing); the same
omission hits chiseled/cut/smooth siblings 600–602. Bug 2:
both 2×2 recipes (4 sand → sandstone, 4 sandstone → 4 cut)
are marked `needs_table: true`, but a 2×2 pattern is
inventory-legal in Minecraft, so one-key crafting refuses
them away from a table. Beyond that, sandstone never
generates: desert/beach columns are sand over stone with no
sandstone band underneath, and there are no desert
wells/villages/pyramids or warm-ocean ruins, so the survival
source is crafting-only. The rest of the family surface —
slab/stairs/wall shapes, stonecutter conversions, furnace
smelting to smooth (0.1 XP), dune-trim smithing, bass-drum
note instrument — is absent systems, recorded below so those
waves wire exact numbers instead of re-deriving them. `--`
after the two XS fixes plus the generation band, with
shapes/stonecutter/furnace/structures as recorded deferrals
(owner Q1).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified (26.1 and 1.21.11 identical): block id 106,
single state (state 578, no properties), item id 198,
hardness **0.8**, blast resistance **0.8**, filterLight **15**
(fully opaque), emitLight 0, stack 64, bounding box full
block, material `mineable/pickaxe`, drops itself (item 198).
Harvest tools in the dump are exactly the seven pickaxes —
wooden, copper, stone, golden, iron, diamond, netherite —
i.e. **any pickaxe, no tier gate**; golden harvests despite
its wood tier, unlike lapis block.

Wiki infobox: renewable yes, luminous no, transparent no,
flammable no, does not catch fire from lava, **map colour
2 SAND** (rgb 247,233,163 — the same entry as sand itself),
note-block instrument **bass drum**, sound type stone
(`block.stone.*`). Unlike sand, never affected by gravity.
Friction 0.6, piston push normal, mobs spawn on it, blocks
sight and light fully. Fortune and Silk Touch change
nothing: the drop is already the block and there is no
chance table.

Identity facts a clone gets wrong:

1. **Any pickaxe, but a pickaxe is mandatory.** The tier
   floor is wooden (golden included), yet hand/wrong-tool
   mining drops nothing. "Soft stone, hand-harvestable like
   dirt" and "needs stone tier like lapis" are both wrong.
2. **Map 2 is shared with sand**, so the colour cannot
   distinguish a sand column from its sandstone band on a
   map — correct here, and not a copy error.
3. **Exact-item recipes.** 2×2 sand → sandstone and 2×2 red
   sand → red sandstone are separate recipes naming one
   exact item; a mixed 2×2 (3 sand + 1 red sand) crafts
   nothing. No `#sand` tag group may be wired here (the
   red_sand analysis pinned the same negative).
4. **Red sandstone does not generate under red sand**
   (badlands use terracotta); the natural band below is a
   regular-sandstone-only identity. Do not clone the band
   to the red family when it lands.

### 1.2 Breaking and drops

Hardness 0.8, any pickaxe required for the drop, always
drops itself. Wiki breaking times vs our tick formula
`ceil(hardness × factor / speed)`, factor 30 harvestable /
100 not:

| Tool | Speed | Harvests | MC time | Ticks (correct) | Ticks (ours today) |
|---|---:|---|---:|---:|---:|
| Hand / wrong tool | 1 | no | 4 s | 80, no drop | **24, drops** |
| Wooden pickaxe | 2 | yes | 0.6 s | 12 | 12 |
| Stone pickaxe | 4 | yes | 0.3 s | 6 | 6 |
| Copper pickaxe | 5 | yes | 0.25 s | 5 | item absent |
| Iron pickaxe | 6 | yes | 0.2 s | 4 | 4 |
| Diamond pickaxe | 8 | yes | 0.15 s | 3 | 3 |
| Netherite pickaxe | 9 | yes | 0.15 s | 3 | item absent |
| Golden pickaxe | 12 | yes | 0.1 s | 2 | 2 |

Every pickaxe row already reproduces exactly; only the
no-pickaxe row is wrong, in both time and drop (see §2.1).
Explosion: blast resistance 0.8, drop decay 1/power is the
shared explosion-parity deferral.

### 1.3 Recipes (dump-verified by direct read)

Creating sandstone — exactly one crafting recipe in both
dumps:

- **Craft**: shaped 2×2, four `sand` (item 59) → one
  `sandstone` (198). A 2×2 pattern fits the inventory grid:
  **no crafting table required**. Ingredient is exact
  `sand`, never red/suspicious sand, never a tag group.
- No stonecutting or smelting recipe *creates* plain
  sandstone; it is not reversible into sand (not a storage
  block).

Consuming sandstone (crafting, dump-verified shapes):

- 2×2 four sandstone → **4 cut_sandstone** (inventory-legal).
- 3 in a row → 6 sandstone_slab (table; chiseled sandstone
  is an alternate slab ingredient in a second recipe).
- Stair pattern of 6 → 4 sandstone_stairs (table; cut and
  chiseled are alternate ingredients in sibling recipes).
- 2 rows of 3 → 6 sandstone_wall (table).
- Chiseled is *not* crafted from plain sandstone: 2
  sandstone slabs stacked vertically → 1 chiseled
  (dump `inShape [[286],[286]]` in 26.1 item ids).
- Smithing: dune armor trim template + sandstone + 7
  diamonds → 2 templates (Wiki; smithing system absent).

Stonecutting (Wiki table; dump recipes.json carries no
stonecutter rows): 1 sandstone → 2 sandstone slabs, 1
sandstone stairs, 1 sandstone wall, 1 cut sandstone, 2 cut
sandstone slabs, or 1 chiseled sandstone. Note the
efficiency identities a stonecutter wave must preserve:
stairs/wall/cut/chiseled at 1:1 beat the crafting table,
and chiseled becomes reachable without slabs.

Smelting: 1 sandstone + any fuel → 1 smooth_sandstone,
**0.1 XP** (Wiki). Smooth is the harder sibling (2.0/6.0,
already landed as state 602) and is not stonecuttable from
plain sandstone — furnace-only conversion.

### 1.4 Natural generation

Wiki: regular sandstone generates in **deserts and beaches
compressed underneath several blocks of sand**, and at
noise-cave entrances in desert and beach biomes (the band
exposed where caves carve through it, which also keeps the
sand above from collapsing into the cave). Structure
sources: desert wells (plain), desert villages (plain +
cut + smooth), desert pyramids (plain + cut + chiseled),
warm ocean ruins (sandstone variants); all of these also
use sandstone slabs/stairs/walls.

Exact band parameters — sand depth above the band, band
thickness, whether the band continues under ocean-floor
sand or only beach/desert columns — are Mojang
surface-rule data, not stated on the Wiki page.
**[verify from a Mojang data-generator / noise-settings
pull before implementing; do not invent a depth.]** The
commonly observed shape is roughly four sand over a
sandstone band over stone, but that is observation, not a
pinned constant, and prior waves' rule applies: no guessed
worldgen numbers presented as parity.

## 2. Current ZaCraftntion behaviour

Landed wave 20 (`125281c`), state 599, `zc:sandstone`:

- Registry: `opaque_cube("zc:sandstone", 0.8, ToolTag::Pickaxe)`
  (`builtin.rs`), props arm shared with chiseled/cut setting
  blast 0.8, map 2, `SoundGroup::Stone`. Defaults supply the
  rest correctly: opacity 15, full-cube collision,
  spawn surface, sight-opaque, friction 0.6, push normal,
  flammability 0/0, gravity false, drop = own key.
- Meshing: top 136 / side 137 / bottom 138 via
  `tile_for_face` direction match; Faithful tiles bundled
  in both 32x and 64x packs and named in `pack.toml` +
  `TILE_NAMES` drift guard. No tint (correct: pre-coloured).
- Items: `block_item("zc:sandstone", SANDSTONE)` stack 64;
  creative inventory entry is registry-driven; `/give`
  resolves. Recipes present as data: 4 `zc:sand` → 1
  sandstone and 4 sandstone → 4 cut, exact-item ingredients
  (the mixed-sand negative holds by construction today
  because red sandstone does not exist yet to tempt a
  group).

### 2.1 Bug: no harvest gate (live)

The props arm sets neither `requires_correct_tool` nor
`tool_tier`, and `BlockProps::DEFAULT` is
`requires_correct_tool: false, tool_tier: None`.
`zc-items::can_harvest` therefore returns true for hand and
wrong tools, `break_ticks` uses factor 30, and
`resolve_loot` returns the block. Observable today: hand
mines sandstone in 24 ticks (1.2 s) and collects it;
Minecraft is 80 ticks (4 s) and no drop. An axe/shovel does
the same here. All pickaxe rows are already exact (§1.2),
so this is purely the missing gate, not a formula problem.

Scope: the identical omission is in the shared arm, so
chiseled (600) and cut (601) are hand-harvestable too, and
smooth (602, own arm, also no gate) hand-mines in
`ceil(2.0×30)=60` ticks with drop vs Minecraft 200 ticks
no drop. Root cause is the wave-20 cube helper emitting
props arms without a harvest-gate field; granite-family
cubes landed earlier set the gate explicitly, lapis block
was fixed by hand — the helper checklist is the class fix.
Note the gate is **not** universal for pickaxe-tagged
blocks (e.g. lantern drops by hand in Minecraft), so a
blanket "pickaxe ⇒ requires tool" guard would overreach;
the fix is per-family data plus pin tests.

### 2.2 Bug: 2×2 recipes marked table-only (live)

Both recipes carry `needs_table: true` in `zc-items`.
`Recipe::needs_table` is documented as "3x3 shaped" vs
"inventory 2x2/shapeless", and `craft_first(false)` skips
table recipes, so holding 4 sand away from a crafting
table crafts nothing here; Minecraft crafts sandstone in
the inventory grid. Same for 4 sandstone → 4 cut. Counts
and ingredients are exact; only the flag is wrong. (This
also interacts with the known one-key priority debt: at a
table, table-pass recipes scan first, so flipping these to
`needs_table: false` moves them to the second pass — check
no earlier 2×2 recipe can consume 4 sand / 4 sandstone
first; none does today.)

### 2.3 No natural generation

`zc-terrain` has no sandstone emission at all. Desert
columns: surface sand, subsoil sand for `soil_depth`
3–4, then stone (`lib.rs` soil-depth + subsoil match:
`SAND => SAND`). Beach columns (coastal plains/forest,
surface sand) likewise sand over stone; ocean floor sand
soil depth 3 over stone. So digging any desert/beach goes
sand → stone, the sandstone band and its cave-entrance
exposure are absent, and the floating-sand guard above
carved caves does conversion work the band would partly
prevent in Minecraft. Survival obtainability today is
crafting-only — workable (desert sand is plentiful) but
the natural-mining route and the desert cross-section look
are missing. No structures exist either (no desert
well/village/pyramid, no warm-ocean ruins, no structure
system at all).

### 2.4 Absent consumers and family shapes

- No sandstone slab/stairs/wall or cut slab blocks (BLOCK-LIST
  ~416/631/632/853), so three of the four consuming crafting
  recipes and the chiseled-from-slabs recipe cannot exist;
  connection-shape geometry is the shared blocker.
- No stonecutter block/system; the six 1:1 conversions in
  §1.3 have nowhere to live. No furnace/smelting, so smooth
  sandstone (602) is creative/`/give`-only and the 0.1 XP
  has no XP system to pay into.
- No smithing/armor-trim system for the dune template
  duplication; no note-block instrument field in
  `BlockProps` (bass drum unrepresented, same gap as lapis
  harp); no audio consumer for the (correct) stone sound.
- Red sandstone family absent (BLOCK-LIST ~614): when it
  lands it must not inherit the generation band (§1.1.4)
  and its recipe must stay exact-item (§1.1.3).
- Zero tests name sandstone: gate, break ticks, recipe
  table-flag and tile faces are all unpinned, which is how
  both live bugs shipped green.

## 3. Gap table

| # | Gap | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|---|
| G1 | Harvest gate | Any pickaxe; hand 80t no drop | Hand/wrong tool 24t + drop (599–602) | **Live bug, XS** |
| G2 | Recipe table flag | 2×2 inventory-legal ×2 recipes | `needs_table: true`, refused off-table | **Live bug, XS** |
| G3 | Generation band | Sandstone under desert/beach sand, cave entrances | Sand over stone, never generates | High (source/look) |
| G4 | Structures | Well/village/pyramid/warm ruins | No structure system | Deferred system |
| G5 | Family shapes | Slab/stairs/wall/cut slab + recipes | Absent (geometry blocker) | Deferred system |
| G6 | Stonecutter | Six 1:1 conversions | Absent | Deferred system |
| G7 | Smelting | → smooth, 0.1 XP | No furnace/XP; smooth creative-only | Deferred system |
| G8 | Smithing/instrument | Dune trim dup; bass drum | Absent; no instrument field | Deferred |
| G9 | Tests | — | Zero sandstone pins | XS with G1/G2 |

## 4. Exact-parity plan (dependency order)

1. **XS fixes + pins (zc-registry, zc-items).** In the
   sandstone props arm and the smooth arm set
   `tool_tier = ToolTier::Wood; requires_correct_tool = true`
   (covers 599–602; golden pickaxe tier Wood still
   harvests, matching the dump). Flip both 2×2 recipes to
   `needs_table: false`. Pin tests: hand break 80 ticks +
   empty loot; axe same; wooden pickaxe 12 + self-drop;
   golden 2 + self-drop; smooth hand 200 + empty;
   `craft_first(false)` with 4 sand → 1 sandstone and with
   4 sandstone → 4 cut; exact-item negative (3 sand + 1
   red sand crafts nothing — writable today since red sand
   exists, result must not be sandstone). Add the harvest
   gate to the cube-helper checklist so the next pickaxe
   family cannot omit it silently.
2. **Generation band (zc-terrain).** First pull Mojang
   surface-rule parameters for the desert/beach sandstone
   band [verify: sand depth, band thickness, ocean-floor
   scope]; do not ship an invented depth as parity. Then
   emit sandstone below the sand soil column for desert
   and beach-sand columns (subsoil transition in the
   column fill, before cave carving so entrances expose
   it), and re-check the floating-sand guard interaction:
   sand resting on generated sandstone must not be
   converted, sand over a carved cave still must not
   float. Negative pins: no band under red sand/badlands
   (no badlands yet — pin when it lands), no band under
   gravel ocean floor unless the Mojang data says so.
   Determinism: band placement must stay a pure function
   of seed/column like the rest of `zc-terrain`.
3. **Family shapes wave** (shared connection geometry):
   sandstone slab/stairs/wall + cut slab with the §1.3
   crafting recipes (slab also from chiseled; stairs also
   from cut/chiseled; chiseled from 2 slabs), each with
   the same any-pickaxe gate and map 2.
4. **Stonecutter + furnace waves:** the six stonecutting
   conversions verbatim from §1.3; smelting sandstone →
   smooth at 0.1 XP once furnace/XP exist (smooth then
   gains its survival source; its slab/stairs recipes ride
   step 3's geometry).
5. **Structures/smithing/instrument:** desert well first
   (smallest sandstone structure), then village/pyramid/
   warm ruins with the structure system; dune-trim
   duplication with smithing; `instrument` field on
   `BlockProps` (bass drum here) with the note-block wave.

## 5. Owner questions

- Q1: `--` after step 1 + generation band (recommended),
  or hold for shapes/stonecutter/furnace family completion?
- Q2: Generation parameters from a Mojang data pull before
  coding (recommended), or an explicitly approximate band
  now (e.g. sand 3–4 over sandstone 2–4) recorded as
  deviation until the pull?
- Q3: Does the band extend under ocean-floor sand in our
  terrain, or desert/beach columns only, pending the
  Mojang surface-rule answer?

## 6. Uncertainty

- Map colour 2, instrument, generation prose, stonecutting
  and smelting tables are Wiki-sourced (dump has none of
  them); hardness/blast/harvest/drops/recipes are
  dump-verified in both 26.1 and 1.21.11.
- Exact generation band depths/thickness and ocean scope
  are **[verify]** against Mojang surface-rule data; the
  "roughly four sand" figure is observation only and is
  not asserted as a constant anywhere above.
- Dune-trim smithing counts (7 diamonds, 2 templates) are
  Wiki-read; re-verify against the dump's smithing recipes
  when the smithing wave scopes it (recipes.json crafting
  rows read here do not cover smithing transforms).
