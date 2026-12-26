# stone_bricks — deep analysis and exact-parity plan

Block: `minecraft:stone_bricks` → ZaCraftntion `zc:stone_bricks`,
state **668**, tile **200** (single tile, all faces).
Analysed at HEAD `3f3dc66`.
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps
(block/item/recipe rows read directly), Minecraft Wiki
`Stone Bricks` (map colour, sound, instrument, generation,
stonecutting/smelting), wave-25 report.
Conflict order: official > structured dump > Wiki. The dump has
no map colours, sound types, or instruments, so those are
Wiki-sourced.

## 0. Verdict in one paragraph

The landed row is exact: single state, hardness 1.5, blast 6.0,
opaque full cube, Faithful tile in both packs, stack-64 self-drop
item, any-pickaxe harvest gate, map 11 STONE, stone sound, and
the 4 stone → 4 stone bricks recipe count. Two defects sit on
top of it. First, the recipe is `needs_table: true` although the
dump pattern is 2×2, so it is inventory-legal in Minecraft — the
same over-gate class as sandstone/bricks before their fixes.
Second, the survival chain is open at the source: our stone
drops cobblestone (correct), but there is no furnace to smelt
cobblestone back to stone and no Silk Touch to mine stone
directly, so `zc:stone` — and therefore stone bricks — is
creative-fed in Survival despite the recipe existing. Everything
else missing is family/system scope, not this row: mossy/cracked/
chiseled variant production (vine/moss crafting, furnace smelting,
slab stacking), slab/stairs/wall shapes, stonecutter, infested
variant + silverfish, structure generation, note-block instrument
field, explosion drop decay. Fix order: recipe gate (XS), pin
tests (XS), then furnace/silk as the source system. `--` after
gate + pins at family criteria; shapes/stonecutter/structures as
recorded deferrals, furnace as the named source deferral (owner
call whether that blocks `--`).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified (26.1 block 326, single state 7754, no properties;
1.21.11 block 325, state 7553 — identical values): hardness
**1.5**, blast resistance **6.0**, filterLight **15** (fully
opaque), emitLight 0, stack 64, bounding box full block,
material `mineable/pickaxe`, drops itself. Harvest tools are all
seven pickaxes (wooden through netherite incl. copper and
golden) — the gate is pickaxe-vs-not with **no minimum tier**:
a wooden pickaxe harvests, bare hands and wrong tools break
slowly and drop nothing.

Wiki infobox: renewable yes, stackable 64, luminous no,
transparent no, flammable no, does not catch fire from lava,
**map colour 11 STONE**, sound type stone (`block.stone.*`),
note-block instrument **bass drum**. Block tag `stone_bricks`
(the four variants share it; infested forms are separate blocks).

Breaking times (Java): hand 7.5 s (no drop), wooden pickaxe
1.15 s, stone 0.6 s, iron 0.4 s, diamond 0.3 s, netherite
0.25 s, golden 0.2 s. In ticks: 150 / 23 / 12 / 8 / 6 / 5 / 4.

Identity facts a clone gets wrong:

1. **Any pickaxe, no tier.** Same anti-clone pin as bricks:
   golden pickaxe harvests; do not copy the lapis/gold-block
   stone/iron gates onto this family.
2. **Recipe is 2×2.** Four stone in a square → four stone
   bricks, lossless 1:1. It fits the inventory grid; a crafting
   table is not required. Ingredient is **stone**, not
   cobblestone — the smelting step is part of the identity.
3. **Variants are separate blocks**, not states: mossy, cracked,
   chiseled each have their own block/item/drop and their own
   production route (below). Infested stone bricks are a fifth
   block (hardness/blast 0.75, drops nothing, releases a
   silverfish; Silk Touch mining yields the plain block).
4. **Slab hardness differs:** stone brick slab is 2.0/6.0 while
   stairs/wall/full block are 1.5/6.0. Do not propagate the
   full-block row into the slab when shapes land.

### 1.2 Obtaining

- **Crafting:** 4 stone (2×2) → 4 stone bricks.
- **Stonecutting:** 1 stone → 1 stone bricks (also → chiseled,
  stairs, wall, 2 slabs from stone directly).
- **Mining:** any pickaxe, drops itself; Silk Touch on infested
  stone bricks yields plain stone bricks.
- **Natural generation:** strongholds (most walls/ceilings/
  floors, mixed with cracked/mossy; some infested), igloo
  basements (lined, some infested), ocean ruins, ruined
  portals, trail ruins (plain + mossy). Chiseled also in jungle
  temples (three per temple).
- **Generated loot:** village mason chest, 1 stone bricks at
  37.7% [Wiki; verify against loot table before implementing].

### 1.3 Usage / family routes

Decoration; no functional advantage over stone/cobblestone.
As an ingredient:

- Mossy stone bricks: stone bricks + vine, or + moss block
  (shapeless, dump-verified both routes).
- Cracked stone bricks: smelt stone bricks in a furnace
  (0.1 XP).
- Chiseled stone bricks: 2 stone brick slabs stacked vertically
  (dump-verified), or stonecut stone / stone bricks (Java).
- Stone brick slab: 3 stone bricks → 6; stairs: 6 → 4; wall:
  6 → 6 (dump-verified patterns). Stonecutter: 1 → 2 slabs /
  1 stairs / 1 wall / 1 chiseled.
- Note block on top: bass drum.
- Silverfish can enter and hide in stone bricks, converting
  them to infested stone bricks.

Explicit negatives to pin when systems land: not flammable,
does not catch fire from lava, not a beacon base, not fuel,
no XP from mining, Fortune does not multiply the drop.

## 2. Current ZaCraftntion behaviour

- Registry: `STONE_BRICKS = 668` (`builtin.rs:323`), def
  `opaque_cube("zc:stone_bricks", 1.5, ToolTag::Pickaxe)` —
  opacity 15, emission 0, full-cube shape/collision, opaque
  layer. Props arm shared with mossy/cracked/chiseled
  (`builtin.rs:2938`): blast 6.0, map 11, `SoundGroup::Stone`,
  `tool_tier = Wood`, `requires_correct_tool = true`. All exact.
- Mining: `can_harvest`/`break_ticks` in `zc-items` reproduce
  Java ticks exactly (hand 150 no-drop, wood 23, stone 12,
  iron 8, diamond 6, gold 4). Loot falls through to schema
  self-drop; no special arm needed.
- Item: `block_item("zc:stone_bricks", STONE_BRICKS)` stack 64.
- Tile 200 in both Faithful packs, all faces
  (`zc-meshing/src/tiles.rs:923`).
- Recipe: 4 `zc:stone` → 4 stone bricks, but
  `needs_table: true` (`zc-items/src/lib.rs:1223`) — wrong, the
  2×2 pattern is inventory-legal.
- Source chain: `zc:stone` drops `zc:cobblestone` when mined
  (correct), and nothing produces `zc:stone` in Survival — no
  furnace/smelting, no Silk Touch. Stone bricks are therefore
  creative-fed despite the recipe.
- Variants mossy/cracked/chiseled landed as rows 669–671 with
  the same exact props, but none has a production route: no
  vine/moss-block items, no furnace, no stone brick slab.
- Absent entirely: stone brick slab/stairs/wall, stonecutter,
  infested stone bricks, silverfish, structures, instrument
  field on `BlockProps`, explosion drop decay, block tags.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Static row (1.5/6.0, opaque, map 11, stone sound) | exact | exact | — |
| Harvest gate + mining ticks | any pickaxe, 150/23/12/8/6/5/4 | exact | — |
| Recipe count/ingredient | 4 stone → 4 | exact | — |
| Recipe grid | 2×2 inventory-legal | `needs_table: true` | **bug (XS)** |
| Survival source of stone | smelt cobble / Silk Touch | neither exists | system |
| Stonecutting route | 1 stone → 1 | no stonecutter | system |
| Variant production | mossy/cracked/chiseled routes | rows only, no routes | family |
| Slab/stairs/wall | 6-state slab (2.0), 80-state stairs, 324-state wall | absent | family |
| Infested + silverfish | 0.75 block, mob conversion | absent | system |
| Generation | stronghold/igloo/ruins/portals/trail | no structures | system |
| Note instrument | bass drum | no instrument field | schema |
| Explosion drops | loot at 1/power decay | no drop decay | system |
| Pin tests | — | none naming stone_bricks props | XS |

## 4. Plan (dependency order)

1. **XS — recipe gate:** `needs_table: false` on the stone
   bricks recipe; audit sibling 2×2 recipes for the same
   over-gate in the same commit.
2. **XS — pin tests:** props (blast/map/sound/tier/gate),
   mining ticks hand/wood/gold, self-drop, recipe
   inventory-legal. Guards against the silent arm-deletion
   class that hit wave 23.
3. **Source system (shared):** furnace smelting
   cobblestone → stone (also unlocks cracked variant and the
   whole stone chain); Silk Touch later via enchantment
   context. Until then record stone bricks as creative-fed.
4. **Family wave:** slab (hardness 2.0 pin), stairs, wall via
   connection-geometry systems; then chiseled slab-stacking
   recipe and mossy vine/moss recipes once those items exist.
5. **Stonecutter** as its own block/system with the full
   stone-family cutting table.
6. **Schema:** `instrument` field on `BlockProps` populated
   per block (bass drum here), never derived from sound group.
7. **Deferred systems:** infested/silverfish, structures,
   explosion drop decay, tags, mason loot.

Allocation: 0 new states/tiles/items for this block. Family
shapes claim their own ids in their waves; none claimed here.

## 5. Owner questions

1. `--` criteria: after recipe gate + pins at family criteria,
   or hold until furnace makes it survival-obtainable?
2. Furnace priority: stone bricks are one of many blocks
   creative-fed behind smelting — does that pull the furnace
   wave forward?
