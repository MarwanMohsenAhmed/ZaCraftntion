# lapis_block — deep analysis and exact-parity plan

Block: `minecraft:lapis_block` ("Block of Lapis Lazuli") →
ZaCraftntion `zc:lapis_block`, state **598**, tile **135**.
Analysed at HEAD `30b2241` (registry 599 states, tiles 136/256).
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps
(read directly), Minecraft Wiki `Block of Lapis Lazuli` infobox
(map colour, instrument, generation), Wiki breaking/sound data.
Conflict order: official > structured dump > Wiki. The dump has
no map colours, so map colour is Wiki-sourced and flagged as such.

## 0. Verdict in one paragraph

The row is one field away from exact. State 598 is a correct
opaque storage cube — hardness/blast 3.0/3.0, stone-tier pickaxe
gate, self-drop, stack 64, Faithful tile 135 in both packs, and
both dump-verified recipes (9 lapis → block at a table, block →
9 lapis anywhere) are present and reachable. **The one wrong
field is the map colour: ours stores 27 `COLOR_BLUE` with a
`[verify]` comment, Minecraft's is 32 `LAPIS`** (rgb 74,128,255)
— a dedicated map-colour entry that exists essentially for this
block, so the plausible blue clone is silently wrong on every
map. Everything else missing is a consumer system, not the row:
enchanting (the lapis *item* is consumed 1/2/3 per slot — the
block itself is only storage and must be uncrafted first, a
negative worth pinning before the enchanting wave wires the slot
to the wrong key), blue dye, woodland-mansion generation, cleric
trades, and the note-block instrument (default harp despite the
stone sound group — the second clone trap). Lapis block is also
**not a beacon base**, unlike its iron/gold/diamond/emerald
storage-block siblings; that exclusion must be data, not family
derivation, when those land. `--` is justified at family
criteria once map 32 and the pin tests land, with
enchanting/dye/mansion/trading as recorded deferrals.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified (26.1 and 1.21.11 identical): block id 104, single
state (26.1 state 565, no properties), item id 197, hardness
**3.0**, blast resistance **3.0**, filterLight **15** (fully
opaque), emitLight 0, stack 64, bounding box full block,
material `incorrect_for_wooden_tool`, drops itself (item 197).
Harvest tools in the dump are exactly copper, stone, iron,
diamond and netherite pickaxes — wooden and golden pickaxes
break it slowly and drop nothing.

Wiki infobox: renewable yes, luminous no, transparent no,
flammable no, does not catch fire from lava, **map colour
32 LAPIS**, note-block instrument **default (harp)**, sound type
stone (`block.stone.*` break/hit/fall/step). Tags include
`mineable/pickaxe` and `needs_stone_tool`.

Three identity facts a clone gets wrong:

1. **Map 32, not a generic blue.** 27 `COLOR_BLUE` is the
   wool/concrete-family blue; lapis has its own entry 32. Any
   "blue storage block → COLOR_BLUE" derivation is wrong here
   in the same way `map_wood` constants were underivable.
2. **Stone sound, harp instrument.** Sound group and note-block
   instrument are independent axes; deriving instrument from
   the stone sound (bass drum, as for stone/ores) is wrong.
3. **Not a beacon base.** Valid beacon pyramid blocks are iron,
   gold, diamond, emerald and netherite blocks. Lapis is the
   storage block that looks like it belongs in that set and
   does not. (Provenance: secondary source + long-standing
   Wiki beacon rules; re-verify against the Wiki beacon page
   in the beacon wave — see §7.)

### 1.2 Breaking and drops

Hardness 3.0, stone pickaxe or better required for the drop;
the block always drops **itself**, never loose lapis (uncraft
in a grid for the nine pieces). Fortune and Silk Touch change
nothing — there is no chance table to widen and the drop is
already the block. Wiki breaking times, with our tick formula
`ceil(hardness × factor / speed)`, factor 30 harvestable /
100 not, reproduce every row exactly:

| Tool | Speed | Harvests | MC time | Ticks (ours) |
|---|---:|---|---:|---:|
| Hand | 1 | no | 15 s | 300 |
| Wooden pickaxe | 2 | no | 7.5 s | 150 |
| Golden pickaxe | 12 | no (wood tier) | 1.25 s | 25 |
| Stone pickaxe | 4 | yes | 1.15 s | 23 |
| Copper pickaxe | 5 | yes | 0.9 s | 18 |
| Iron pickaxe | 6 | yes | 0.75 s | 15 |
| Diamond pickaxe | 8 | yes | 0.6 s | 12 |
| Netherite pickaxe | 9 | yes | 0.5 s | 10 |

Copper and netherite pickaxes do not exist as items yet
(speeds documented in `zc-items` header only); the other six
rows are live today. Explosion: blast resistance 3.0, drop
decay 1/power is the shared explosion-parity deferral.
Piston push reaction is normal; friction 0.6; mobs spawn on
it; it blocks sight and light fully.

### 1.3 Recipes (dump-verified by direct read)

Exactly two recipes name the block, in both dumps:

- **Craft**: shaped 3×3, nine `lapis_lazuli` (item 901) →
  one `lapis_block` (197). Table-only by shape.
- **Uncraft**: shapeless, one `lapis_block` → **nine**
  `lapis_lazuli`. Inventory-legal (single ingredient).

The only other lapis recipe in the dump is `lapis_lazuli` →
`blue_dye` ×1 (shapeless) — the item's dye identity, absent
here because no dye system exists. No recipe consumes the
block for anything except uncrafting; in particular there is
no enchanting, beacon or dye recipe naming it.

### 1.4 Enchanting use — the item, never the block

Lapis lazuli's headline consumer is the enchanting table, and
it consumes the **item** `minecraft:lapis_lazuli`, placed in
the table's lapis slot. The three offers cost **1, 2 and 3
lapis** matching their slot, and the same 1, 2 and 3
experience **levels**; the large number on an offer is the
level the player must *have*, not the price. Bookshelves
around the table raise the offers: 15 shelves (one-block gap,
same level or one higher) unlock the level-30 bottom offer,
and a sixteenth adds nothing. In Java Edition leftover lapis
returns to the inventory when the table closes.

For this block the consequences are all negative identity,
and they are the point of recording them now:

- The enchanting slot accepts `lapis_lazuli` only. A
  `lapis_block` in inventory is **not** nine lapis of credit;
  it must be uncrafted first. The enchanting wave must key
  the slot to the item, never to a `#lapis`-style group that
  sweeps the block in.
- The block is pure compact storage (576 lapis per stack
  slot) plus decoration. Nothing in Minecraft reads the
  placed block: no enchanting boost for lapis blocks near a
  table (that is bookshelves only), no beacon function, no
  conduit/portal role.
- One stack of lapis items covers 21 bottom-slot enchants
  (64 / 3); storage blocks are how that stock is kept.

### 1.5 Generation and renewability

Placed lapis blocks generate in exactly one structure: as the
centre of the "illager statues" in **woodland mansions**
(Wiki). The item chain is renewable through **cleric villager
trades** selling lapis lazuli for emeralds, which is what
makes the block renewable despite ore being finite. Neither
structures nor trading exist in ZaCraftntion; both are
recorded deferrals, and neither changes the row.

The survival source chain in-tree today is open one step
earlier: `lapis_ore` (596) and `deepslate_lapis_ore` (597)
landed with correct 4–9 drops, but `zc-terrain` generates no
lapis ore (no lapis reference outside registry/meshing/items/
render), so the first lapis is still creative/`/give`-fed.
Ore generation bands are the ore wave's problem (Mojang
worldgen data, do not guess); this block only needs the
record that its ingredient currently has no survival source.

## 2. ZaCraftntion today (HEAD `30b2241`)

- **Registry** (`crates/zc-registry/src/builtin.rs`):
  `LAPIS_BLOCK = 598`, `opaque_cube("zc:lapis_block", 3.0,
  ToolTag::Pickaxe)` — opacity 15, emission 0, full cube,
  collision, face occlusion all. Props arm sets blast 3.0,
  **map_color 27 with a `COLOR_BLUE [verify]` comment**,
  `SoundGroup::Stone`, `tool_tier: Stone`,
  `requires_correct_tool: true`. Defaults give friction 0.6,
  push Normal, ignite/burn 0/0, spawn surface and
  sight-opaque true, and drop = base key `zc:lapis_block`
  (self-drop) via the generic variant-key default. Every
  field matches §1.1 except the map colour.
- **Items** (`crates/zc-items/src/lib.rs`): `lapis_lazuli`
  material and `lapis_block` block item appended in the
  lapis wave, both stack 64, fuel 0. `can_harvest` enforces
  pickaxe tag + tier ≥ stone, so hand/wood/gold correctly
  drop nothing; `break_ticks` reproduces the §1.2 table.
  `resolve_loot` has no lapis_block arm, correctly falling
  through to the schema self-drop.
- **Recipes**: 9 × `zc:lapis_lazuli` → `zc:lapis_block`
  (`needs_table: true`, the count-model equivalent of the
  shaped 3×3) and 1 × block → 9 lapis (`needs_table:
  false`). Both reachable via one-key `craft_first`: no
  earlier recipe consumes lapis or the block. Minor ordering
  note: holding both 9 lapis and 1 block at a table crafts
  another block first (table pass before inventory pass,
  block recipe listed before uncraft) — a chooser/grid
  question shared with the 4→3 wood priority, not a data
  error.
- **Meshing/render**: tile 135, single-tile arm (all six
  faces), Faithful PNG bundled in both packs with
  `pack.toml` entries, no tint. Creative inventory lists it
  once (registry-driven, no variant hiding needed).
- **Absent consumers**: no enchanting table, XP levels,
  bookshelf power, enchantments (one comment in `zc-items`
  only), no blue dye or dye system, no beacon, no note
  block or instrument field in `BlockProps`, no woodland
  mansion or any structure generation, no villager trading,
  no copper/netherite pickaxe items.
- **Tests**: zero tests name lapis in any crate. The
  key-resolution guard covers the recipe keys incidentally;
  nothing pins map colour, tier gate, self-drop or the
  9⇄1 counts.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | Map colour 27 `COLOR_BLUE` vs MC **32 LAPIS** — wrong on every map, `[verify]` comment still in tree | Medium (visible, one field) | XS: `27 → 32`, drop the verify comment |
| 2 | No enchanting system; lapis item's main consumer absent, block-vs-item slot identity unrecorded in code | High for the item, none for the row | L (enchanting wave); pin the negative now in tests/docs |
| 3 | No survival source: lapis ore generates nowhere, no cleric trades — block is creative-fed | Medium | M (ore worldgen from Mojang data) / L (trading) |
| 4 | Beacon-base exclusion not represented; storage-block family derivation would wrongly include lapis when iron/gold/diamond/emerald blocks land | Medium (future silent bug) | XS data when beacon lands: explicit base set |
| 5 | Note-block instrument (harp) has no field; stone-sound clone would give bass drum | Low | S with note block: instrument field, default harp |
| 6 | Blue dye recipe/system absent (only other lapis recipe in dump) | Low | M with dye wave |
| 7 | Mansion statue generation absent | Low | L with structures |
| 8 | Copper/netherite pickaxe items absent (harvest rows 18/10 ticks untestable in game) | Low | S with tool wave |
| 9 | Zero tests name the block | Medium (map bug shipped green) | XS pin list §5 |
| 10 | Shared deferrals: explosion drop decay 1/power, shaped-recipe grid (3×3 shape unmodelled, count-equivalent), craft priority chooser | Low | shared waves |

## 4. Parity plan

1. **Map fix (XS, do first)**: `p.map_color = 32` in the
   `zc:lapis_block` props arm, comment `// 32 LAPIS`. Audit
   siblings landed in the same wave while there: sponge map
   18 and lapis ore 11 / deepslate 59 were also written from
   memory with `[verify]` markers — ore pair is now
   Wiki-confirmed (11 STONE / 59 DEEPSLATE), sponge still
   needs its own check in the sponge analysis.
2. **Pin tests (§5)** in the same commit, including the
   anti-clone assertions: map == 32 (not 27), gold pickaxe
   drops nothing, uncraft yields exactly 9.
3. **Enchanting wave contract** (record, don't build):
   lapis slot key is `zc:lapis_lazuli` exactly; slot costs
   1/2/3 lapis and 1/2/3 levels; required-level display is
   not the price; 15 bookshelves cap; leftover lapis
   returns on close (JE). The block never enters the slot,
   the bookshelf scan, or any power calculation.
4. **Beacon wave contract**: base-block set is an explicit
   list {iron, gold, diamond, emerald, netherite}; lapis
   (and any future storage block) is excluded by omission,
   with a negative test placing a lapis pyramid.
5. **Note-block wave contract**: instrument is its own
   field with harp default; lapis keeps harp despite stone
   sound. Do not derive instrument from `SoundGroup`.
6. **Source chain**: lapis ore generation with the ore
   worldgen pass (Mojang configured-feature data for bands
   and blob sizes, host replace-sets stone/deepslate);
   cleric trade table with villager trading; mansion statue
   palette entry with structures. None blocks `--` for the
   row itself.
7. **Dye wave**: `lapis_lazuli` → `blue_dye` shapeless ×1
   from the dump; the block is not a dye ingredient
   (uncraft first), same negative pattern as enchanting.

## 5. Tests to pin

- Registry: state 598 key `zc:lapis_block`, hardness 3.0,
  blast 3.0, opacity 15, emission 0, map **32**, sound
  Stone, tier Stone, requires-correct-tool, push Normal,
  flammability 0/0, drop `zc:lapis_block`.
- Mining: `break_ticks` hand 300 / wood pick 150 / gold
  pick 25 / stone 23 / iron 15 / diamond 12; loot empty for
  hand, wooden and golden pickaxes; exactly one
  `lapis_block` item for stone pickaxe (and iron/diamond).
- Recipes: 9 lapis at table → 1 block and consumes all 9;
  8 lapis refuses; 9 lapis without table refuses; 1 block
  anywhere → 9 lapis; round-trip 9 → block → 9 is lossless.
- Items: both keys resolve (guard already covers), stack
  64, fuel 0; block item places state 598.
- Meshing: tile 135 on all six faces, no tint channel.
- Future negatives, written when consumers land: enchanting
  slot rejects `zc:lapis_block`; beacon pyramid of lapis
  does not activate; note block on lapis plays harp, not
  bass drum; blue dye recipe rejects the block.

## 6. Owner questions

1. `--` after map fix + pins, with enchanting/dye/mansion/
   trading/beacon as recorded consumer deferrals
   (recommended — the row itself is then exact), or hold
   for the enchanting wave since that is lapis's purpose?
2. Enchanting priority: lapis is now stockable in survival
   form but has no sink and no source; does the enchanting
   wave (table + XP + bookshelves) jump the queue ahead of
   dispenser/sandstone/note-block in list order, or stay
   in sequence?
3. Accept Wiki map 32 now (infobox + rgb swatch, two reads
   agree) or hold the `[verify]` until a Mojang data-
   generator pull settles all map colours at once?

## 7. Uncertainty

- Map colour 32 LAPIS is Wiki-sourced (infobox and colour
  table swatch rgb 74,128,255); the structured dump carries
  no map colours. A Mojang generator pull would settle it
  and every other `[verify]` map value in one pass.
- Beacon-base exclusion provenance is a secondary source
  plus established Wiki rules; re-verify on the Wiki beacon
  page during the beacon wave before pinning the set.
- Cleric trade price/level for lapis not asserted here;
  pull from trade-table data in the trading wave.
- Wiki infobox lists a "sulfur cube archetype: Slow Bouncy"
  (newer mob system) — out of scope, no field proposed
  until that mob exists.
- Mansion statue exact palette/placement not asserted;
  structure data needed, do not hand-place from prose.
