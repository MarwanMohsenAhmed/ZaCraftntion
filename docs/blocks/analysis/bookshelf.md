# bookshelf — deep analysis and exact-parity plan

Block: `minecraft:bookshelf` → ZaCraftntion `zc:bookshelf`,
state **646**, side tile **184** (top/bottom reuse oak planks).
Analysed at HEAD `eb86a86` (registry 650 states, tiles 188/256;
landed wave 23, `91af032`). Sources: PrismarineJS minecraft-data
26.1 + 1.21.11 local dumps (block rows read directly), Minecraft
Wiki `Bookshelf` (map colour, flammability, fuel, enchanting
geometry, generation). Conflict order: official > structured
dump > Wiki. The dump has no map colours, flammability, fuel, or
enchanting data, so those are Wiki-sourced.

## 0. Verdict in one paragraph

The cube, loot, and recipe are right; **the props arm never
landed**, and the block's only identity system (enchanting) does
not exist. Wave 23's cube batch (states 643–649) had its
`apply_minecraft_props` arms generated before the oak-log arm,
and the same commit's flower-audit rewrite replaced the whole
region from the dandelion arm to the oak-log arm — deleting all
seven cube arms before commit. `git show 91af032` confirms no
props arm for any of 643–649 ever entered the tree. Bookshelf
therefore runs on `BlockProps::DEFAULT`: **blast resistance 0**
(Minecraft 1.5), **map colour 0** (Minecraft 13 WOOD), **sound
Stone** (Minecraft wood), **flammability 0/0** (Minecraft
encourage 30, catches fire from lava), and its item is
`block_item` with **fuel 0** (Minecraft 300 ticks, smelts 1.5
items). What survived is exact: hardness 1.5 axe, opaque,
3-book loot by any tool including hand, 6 any-planks + 3 books
recipe, oak-planks top/bottom tiles. **Sibling damage is worse
than bookshelf's:** gold/iron/bricks/mossy/diamond blocks and
deepslate diamond ore also have no arm, so they have blast 0,
map 0, stone sound, **no harvest-tier gate** (gold and diamond
blocks hand-harvest), and `drop: None` with no loot arm means
**they drop nothing at all when mined** — bookshelf only escapes
because its loot is an explicit `resolve_loot` arm. One XS
restore-the-arms fix covers all seven; it should land before
any of them is marked studied-done. Around that, enchanting is
entirely absent: no enchanting table block (BLOCK-LIST line
404), no XP/levels, no glyph particles — a bookshelf today is
decoration that refunds its books. `--` after the arm restore +
fuel fix at family criteria, with enchanting/generation/fire as
recorded system deferrals (owner Q1).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified, identical in 26.1 and 1.21.11 apart from ids:
block id 178 (26.1) / 177 (1.21.11), **single state** (26.1
state 2343, no properties — bookshelf has no facing; all four
sides show books), hardness **1.5**, resistance **1.5**,
filterLight **15** (fully opaque), emitLight 0, transparent
false, material `mineable/axe`, `harvestTools: None` (no tier
gate — hand harvests, axe is speed only), stack 64, renewable.

Wiki infobox: **flammable Yes (encourage 30)**, catches fire
from lava Yes, **map colour 13 WOOD**, sound type wood,
note-block instrument bass (wood family) [verify], fuel
**300 ticks** (smelts 1.5 items). Burn odds are not in the
infobox; the flammability table value is 20 [verify against
Mojang data before encoding — do not clone planks 5/20 or logs
5/5; bookshelf encourage 30 is its own row].

Textures: sides are the books texture on all four horizontal
faces; **top and bottom use the oak planks texture** regardless
of which planks crafted it. There is no species variant.

### 1.2 Loot

Breaking drops **3 books** — not the bookshelf — by hand or any
tool, Fortune does not change it. **Silk Touch drops the
bookshelf itself** (the only way to move one intact). Explosion
loot follows the generic decay rule (each drop survives with
probability 1/power) [verify books are three independent rolls
vs one stack roll]. Dump `drops: [1030]` is the book item id;
the count 3 and the Silk exception are loot-table data the dump
does not carry.

### 1.3 Crafting

Shaped 3×3: planks / books / planks rows — **6 planks of any
species, mixable** (`#minecraft:planks` tag, each cell
independent) + **3 books** → 1 bookshelf. Needs a crafting
table. Book itself: 3 paper + 1 leather, shapeless,
inventory-legal. Fifteen shelves (the enchanting maximum) cost
90 planks + 45 books = 135 paper + 45 leather.

Consumers of the bookshelf item: **lectern** (any wood slab +
1 bookshelf; BLOCK-LIST line 864, absent) and enchanting
placement (below). Chiseled bookshelf is a different block
(dump: 256 states, storage for 6 books) and — pinned negative —
**does not boost enchanting**; never let a future
`contains("bookshelf")` predicate sweep it into the power count.

### 1.4 Enchanting power (the identity)

A bookshelf counts toward an enchanting table iff **all** hold:

- It sits on the outer ring of the 5×5 square centred on the
  table: exactly 2 blocks away along one horizontal axis, at
  most 2 along the other (16 ring positions per layer).
- Its Y is the table's Y or one above (two layers, 32 candidate
  cells).
- The intervening cell **at the bookshelf's height** is an
  enchantment power transmitter: air and other replaceable
  blocks (snow layers, short grass) transmit in Java; most
  other blocks block it, **including transparent ones like
  torches** (Bedrock is stricter — do not import). This is the
  `#minecraft:enchantment_power_transmitter` tag, not opacity,
  not replaceable alone [verify exact tag membership].
- At most **15** bookshelves count; the 16th and beyond are
  ignored. Fifteen counted shelves make the bottom offer reach
  level 30 (the table maximum); each shelf raises both the
  offer levels and the level requirement. Offers cost 1/2/3
  lapis lazuli and 1/2/3 levels by slot, requiring the
  displayed level (30 for the max bottom offer).

Glyph particles fly from counted bookshelves toward the table
when a player is near. The count is sampled when the table GUI
opens / offers roll, not continuously ticked — no random tick,
no block entity, no stored state on the bookshelf itself. The
bookshelf side of the contract is therefore just: be state 646
in the right cell. Everything else (table block, XP levels,
lapis slot, offer generation, enchantment application,
particles) is the enchanting system, which also needs the
enchanting table recipe (1 book + 2 diamonds + 4 obsidian),
table hardness 5.0 / resistance 1200 / emitLight 7 /
pickaxe-gated self-drop (dump-verified row above), and
per-stack enchantment data on items.

### 1.5 Generation

Bookshelves generate in village libraries and some village
houses (~20.82% per house, Wiki), stronghold libraries,
woodland mansions, and ancient cities [verify ancient-city
presence]. All are structure generation; none exists here.
Survival source today is crafting only, and the book chain
behind it is itself creative-fed: paper needs sugar cane
(absent), leather needs cows (absent) — `zc:paper`/`zc:leather`
items exist but nothing produces them.

## 2. Current ZaCraftntion state

### 2.1 What is exact

- **State/row**: `BOOKSHELF = 646` (`builtin.rs:286`),
  `opaque_cube("zc:bookshelf", 1.5, ToolTag::Axe)` — hardness
  1.5, opacity 15, full cube, collision. Single state, no
  facing. Matches dump.
- **Tiles**: side tile 184 in both Faithful packs
  (`pack.toml` both, `resource_pack.rs` TILE_NAMES);
  `tiles.rs:728` maps Up/Down → `OAK_PLANKS`, sides →
  `BOOKSHELF`. Exactly Minecraft's model, including the
  oak-regardless-of-recipe-species rule.
- **Loot**: explicit arm `zc-items/src/lib.rs:608` —
  `"zc:bookshelf" => vec![(book, 3)]`, and since
  `requires_correct_tool` is false (default), `can_harvest`
  passes for hand and every tool: 3 books always, matching
  Minecraft's no-gate rule. Break ticks: hand
  `ceil(1.5×30/1) = 45`, wooden axe speed 2 → 23 [verify
  against Wiki breaking table when pinning].
- **Recipe**: `lib.rs:1066` — 3 books + `any_of: [(PLANKS, 6)]`,
  `needs_table: true`. PLANKS is the 10-species group
  (bamboo mosaic correctly excluded); count 6 summed across
  the group permits mixing species, matching the tag semantics
  as far as the one-key craft model can express shaped rows.
  Book recipe 3 paper + 1 leather, `needs_table: false` —
  also exact.
- **Item**: stack 64 `block_item` (`lib.rs:406`), `/give`
  resolves, creative inventory entry present.

### 2.2 What is wrong (the missing arm)

`apply_minecraft_props` has **no `"zc:bookshelf"` arm** — nor
arms for gold_block (643), iron_block (644), bricks (645),
mossy_cobblestone (647), diamond_block (648), or
deepslate_diamond_ore (649). Root cause, for the record: the
wave-23 cube helper inserted all seven arms immediately before
the oak-log arm; the flower-audit fix in the same commit
replaced the text region from the first flower arm to the
oak-log arm with new flower/mushroom arms, silently deleting
the seven cube arms (and the tier-gate lines and bookshelf
`drop` line added into them) before commit. Tests stayed green
because zero tests name any of the seven blocks — the same
hole that shipped the sandstone gate bug in wave 20.

Consequences for bookshelf, all live today:

| Field | Ours (DEFAULT) | Minecraft |
|---|---|---|
| blast_resistance | **0.0** | 1.5 |
| map_color | **0** (none) | 13 WOOD |
| sound | **Stone** | Wood |
| ignite/burn odds | **0/0** (fireproof) | 30 / 20 [verify burn] |
| item fuel_ticks | **0** | 300 |
| props.drop | None (masked by loot arm) | book ×3 / self on Silk |

Blast 0 is the most visible: any explosion that reaches it
destroys it, where Minecraft's 1.5 survives weak blasts at
distance. Map 0 renders as no-colour on any future map.
Fireproof inverts the block's known hazard (libraries burn).

Sibling consequences (same fix, worse symptoms): gold/diamond
blocks and deepslate diamond ore have **no tier gate** —
hand-mining harvests them (Minecraft: iron pickaxe required,
hand drops nothing); all six siblings have `drop: None` and no
`resolve_loot` arm, so the fallback `_ => match def.props.drop`
returns **empty loot — mining a gold block yields nothing**;
blast 0 / map 0 / stone sound across the batch. The wave-23
report's "tiers and 9-block recipes" claim is therefore only
half true: recipes landed, tiers did not. This analysis flags
it; the fix belongs to the parent wave, not this file.

### 2.3 What is absent (systems)

- **Enchanting**: no enchanting table block, no XP orbs/levels/
  HUD/save, no offer generation, no per-stack enchantment
  data, no glyph particles, no lapis slot (lapis item/block
  exist from wave 19, consumerless). Bookshelf power geometry
  (§1.4) has nowhere to be evaluated.
- **Silk Touch**: no enchantment context in `resolve_loot`
  (signature takes `held` item only), so the self-drop
  exception is unrepresentable; today Silk-or-not is moot since
  no enchanted tool can exist.
- **Fire engine**: flammability data has no consumer yet
  anywhere; even after the arm restore, 30/20 is inert until
  fire spread + lava ignition land (shared deferral).
- **Furnace**: fuel_ticks has no consumer (no furnace/smelting);
  300 is data-only until then (shared deferral).
- **Generation/structures**: no villages/strongholds/mansions;
  terrain emits no structures. Paper/leather sources absent,
  so even the crafting chain is creative-fed at the leaves.
- **Lectern, chiseled bookshelf**: both absent; chiseled is
  BLOCK-LIST next after bookshelf and needs block-entity-lite
  storage (6 book slots, comparator output) — do not clone
  this row for it.
- **Explosion loot decay**: TNT destroys blocks without the
  1/power drop survival roll (shared deferral); with blast
  restored to 1.5 the destruction radius behaviour is at least
  data-correct.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | Props arm missing (blast/map/sound/flammability) + fuel 0 | High — live wrong data | XS, restore arm + `fuel_block(...,300)` |
| 2 | Six sibling arms missing: no tier gates, **empty loot** on gold/iron/bricks/mossy/diamond/deepslate-diamond | High — survival-breaking | XS, same restore |
| 3 | No enchanting system (table/XP/offers/particles) | Identity absent | XL system wave |
| 4 | Silk Touch self-drop unrepresentable | Medium, gated on enchantments | S with enchantment context |
| 5 | Fire/fuel data inert (no fire engine, no furnace) | Shared deferral | system waves |
| 6 | No generation; paper/leather sources absent | Survival loop creative-fed | structures + mob/crop waves |
| 7 | Zero tests name bookshelf or siblings | How #1/#2 shipped green | pin list §5 |

## 4. Plan (dependency order)

1. **Restore the seven wave-23 props arms** (parent wave, XS):
   bookshelf blast 1.5, map 13, Wood sound, ignite 30 /
   burn 20 [verify burn], `drop = Some("zc:book")` as the
   schema identity under the counted loot arm (explosion loot
   must not read it as ×1 — same trap lapis_ore.md flagged);
   siblings get their blast/map/sound/tier/drop rows back
   (gold 6/30/iron-tier, iron 6/6/stone, bricks 6/45/wood,
   mossy 6/11/wood, diamond 6/28/iron, deepslate diamond
   3/59/iron + diamond drop). Bookshelf item →
   `fuel_block("zc:bookshelf", BOOKSHELF, 300)`. Add a guard
   test in the wave-16 spirit: every `BUILTIN_DEFS` cube with
   hardness > 0 must have non-default blast or an explicit
   allowlist entry — the class fix so a region-rewrite script
   can never silently eat arms again.
2. **Pin tests** (§5) in the same commit.
3. **Enchanting wave** (when scheduled): enchanting table
   block + recipe, XP core (orbs/levels/HUD/save), bookshelf
   count per §1.4 evaluated at GUI open, transmitter predicate
   as data (tag list, not opacity), lapis slot keyed to
   `zc:lapis_lazuli` item only (lapis_block negative from
   lapis_block.md), offer generation, per-stack enchantment
   storage, glyph particles. Bookshelf itself needs no change
   — the count predicate keys on state 646 exactly, never a
   name substring (chiseled negative).
4. **Silk Touch** with enchantment context in `resolve_loot`:
   bookshelf → itself; pin that Fortune still yields exactly
   3 books.
5. **Fire/furnace consumers** when those engines land: 30/20
   and fuel 300 become live with no bookshelf change.
6. **Generation** with structures: village library/house,
   stronghold library, mansion; paper (sugar cane) and
   leather (cow) sources close the crafting chain.

## 5. Test pins

- Props: blast == 1.5, map == 13, sound == Wood, ignite == 30,
  fuel_ticks == 300; anti-clone pins blast != 3.0 (planks) and
  ignite != 5 (planks/logs) — bookshelf is its own row.
- Loot: hand, wooden axe, and pickaxe each yield exactly
  `(book, 3)`; never the bookshelf item (until Silk exists,
  then Silk yields `(bookshelf, 1)` and Fortune III still
  `(book, 3)`).
- Break ticks: hand 45, wooden axe 23 [verify Wiki table].
- Recipe: 6 mixed-species planks + 3 books crafts 1 at a
  table, refuses off-table; bamboo mosaic does not satisfy
  the planks group.
- Tiles: Up/Down == OAK_PLANKS, all four sides == 184, both
  packs load (pack test already covers presence).
- Sibling regression (same commit): gold_block hand-mined
  drops nothing, iron pickaxe drops itself; diamond_block and
  deepslate_diamond_ore likewise; bricks/mossy/iron drop
  themselves with wooden pickaxe. This pin is the one that
  would have caught the arm deletion.
- Enchanting (future wave): ring positions counted, 16th
  shelf ignored, torch in the gap blocks the count, short
  grass in the gap transmits, shelf at table Y−1 or Y+2
  ignored, chiseled bookshelf in the ring does not count.

## 6. Owner questions

1. `--` for bookshelf after arm restore + fuel + pins at
   family criteria (recommended — cube/loot/recipe are exact
   and the identity system is a named deferral), or held until
   enchanting lands, since power is the block's whole purpose?
2. Burn odds 20 from Wiki flammability table now, or wait for
   a Mojang data pull covering all flammability rows at once?
3. Does the arm-restore commit also add the non-default-blast
   guard test (recommended), or is that its own hygiene wave?
4. Enchanting priority vs fire/waterlogging/XP ordering —
   lapis (wave 19) and bookshelf both dead-end into it; XP is
   the shared prerequisite either way.
