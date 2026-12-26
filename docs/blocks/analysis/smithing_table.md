# Smithing table — deep analysis

Block: `minecraft:smithing_table`. ZaCraftntion: **row landed
concurrently** (state 870, tiles 404–406, block item) in the
parent's workstation wave; this analysis audits that row. The
static cube is nearly exact, but the block's identity — the
three-slot template GUI — is entirely absent: right-clicking it
places a block against it instead of opening anything, and none
of the items it operates on (templates, netherite ingot, armour,
swords) exist. One texture face is also missing (see below).

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **1 state, no properties.** Dump: 26.1 block 846, state 20800;
  1.21.11 block 844, state 20598. Identical rows. There is no
  facing state: the model orientation is fixed regardless of
  placer position — hammer faces point west/east, the plain side
  faces north/south, dark top up. This is unusual among
  workstations and must not be "fixed" into a facing family.
- **Static row**: hardness 2.5, blast resistance 2.5, stack 64,
  `filterLight` 15 (opaque full cube, suffocates, spawnable
  top), emission 0, drops itself. Axe-fastest
  (`mineable/axe`), **no harvest gate** — hand mining drops it.
- **Model/textures**: four Faithful tiles — `smithing_table_top`,
  `_bottom`, `_side` (north/south), `_front` (west/east, the
  hammer faces). All four verified in both local clones.
- **Map colour** 13 WOOD, note-block instrument **bass**,
  generic wood sound group plus a dedicated use sound
  (`block.smithing_table.use`) when the GUI opens.
- **Fire/fuel**: not flammable (ignite/burn 0) but **catches
  fire from lava** — the same asymmetry as the note block.
  Furnace fuel 300 ticks (1.5 items).
- **Recipe**: shaped, crafting table — 2 iron ingots on the top
  row, 4 planks of any species (`#planks`, mixed allowed) in
  the 2×2 below → 1 smithing table. Needs the 3×3 grid (the
  pattern is 2 wide × 3 tall, so it cannot fit the 2×2
  inventory grid).
- **Generation**: toolsmith houses in villages, and trail
  ruins. No terrain generation.
- **Job site**: the toolsmith villager claims it as a
  workstation; an unemployed villager in range becomes a
  toolsmith, and the block anchors restock/workstation
  pathing. Breaking it unclaims the profession (unless traded
  with).

### The GUI identity (1.20+ three-slot system)

Using the block opens a menu with **template | base | addition**
input slots and one result slot. There is **no block entity**:
the menu is transient, inputs return to the player on close,
and breaking the block mid-menu just closes it. This makes the
smithing table far cheaper than chest/furnace/jukebox — no BE
store, no save section — but it needs the use-on-block seam, a
menu screen, and per-stack item payload (below).

Two recipe families, both data-driven in vanilla:

1. **Netherite upgrade** (`smithing_transform`): netherite
   upgrade template + any diamond tool/weapon/armour piece +
   1 netherite ingot → the netherite counterpart. The template
   and ingot are consumed; the base item's **damage,
   enchantments, custom name, and prior-work penalty carry
   over**. No XP cost (unlike an anvil). Diamond gear set:
   sword, shovel, pickaxe, axe, hoe, helmet, chestplate,
   leggings, boots (9 pieces; spear in newer versions
   `[verify]` against the 26.1 recipe data).
2. **Armour trim** (`smithing_trim`): trim template + any
   armour piece (leather/chainmail/iron/gold/diamond/
   netherite) + trim material → same armour with a decorative
   pattern; template and material consumed, all other item
   data preserved, re-trimming replaces the pattern. Trim
   materials (colour): amethyst shard, copper ingot, diamond,
   emerald, gold ingot, iron ingot, lapis lazuli, nether
   quartz, netherite ingot, redstone dust, resin brick.
   **18 trim templates** + 1 upgrade template = **19 template
   items** in the 26.1 dump (sentry, dune, coast, wild, ward,
   eye, vex, tide, snout, rib, spire, wayfinder, shaper,
   silence, raiser, host, flow, bolt + netherite upgrade),
   stack 64. The trim is per-stack data (pattern + material)
   rendered as an armour overlay — it cannot be expressed as
   a separate item id per combination.

- **Template duplication** is a crafting-table recipe, not a
  smithing one: template + 7 diamonds + 1 signature block
  (netherrack for upgrade, cobblestone for sentry/vex,
  sandstone for dune, blackstone for snout, prismarine for
  tide, etc.) → 2 templates. Each template's signature block
  is pinned per template `[verify]` full table from data.
- **Template sources**: structure loot only (bastion remnants
  for upgrade/snout, ancient city ward/silence, trail ruins
  wayfinder/shaper/raiser/host, trial chambers flow/bolt,
  etc.) — no structures exist here yet.
- **Negatives pinned**: the smithing table does not repair,
  combine, or rename (anvil jobs); pre-1.20 two-slot behaviour
  (no template) must not be cloned; templates are consumed
  even in the trim case; an invalid combination shows no
  result and consumes nothing.

## 2. Current ZaCraftntion behaviour

- **Row landed**: state 870 `opaque_cube(2.5, Axe)`, props arm
  blast 2.5 / map 13 / `SoundGroup::Wood` — all correct,
  including map colour. Block item stack 64, self-drop via
  schema default, no harvest gate (props default). This part
  is exact.
- **Missing front tile**: only top/side/bottom allocated
  (404–406); `tile_for_face` maps every horizontal face to
  `SMITHING_TABLE_SIDE`, so the west/east hammer faces render
  the plain side. Faithful `smithing_table_front.png` exists
  in both clones but was not copied into the packs. XS fix:
  one tile + East/West arm in `tile_for_face`. (Fixed
  orientation means no UV-rotation dependency.)
- **Fuel missing**: item registered via `block_item`, so
  `fuel_ticks = 0` vs Minecraft 300. Should be
  `fuel_block(..., 300)` like planks/note block. XS.
- **No recipe**: `grep 'result: "zc:smithing_table"'` is empty,
  although iron ingot and the `#planks` any-of group both
  exist. The `Recipe` shape (ingredients + any_of +
  needs_table) can express 2 iron + 4 any-planks today;
  shaped-pattern exactness waits on the crafting grid, same
  as every other shaped recipe. XS to land.
- **No GUI / use seam**: `zc-ui` screens are
  None/Pause/Inventory/Settings/Death/Help — no container or
  workstation menu exists. `try_place` in `zc-sim` hard-codes
  the lever toggle as the only use-on-block behaviour, so
  right-clicking a smithing table places the held block
  against it. No sneak-bypass rule exists either.
- **Nothing to smith**: no template items (19), no
  `zc:netherite_ingot` or scrap, no armour items at all, no
  swords (diamond tools exist: pickaxe/axe/shovel/hoe with
  durability 1561). `ItemStack` carries only
  item/count/damage — damage carry-over is representable, but
  enchantments, custom names, and trim pattern/material have
  no per-stack payload field. This is the same wall as
  banner/shulker contents.
- **No villager profession system**: `EntityKind::Villager` is
  a wander/flee placeholder; no profession, job-site claim,
  trading, or restock. No villages/trail ruins generation.
- **Shared fields absent**: `instrument` (bass unrecorded),
  catches-fire-from-lava bit (ignite/burn correctly 0 by
  default, but the lava asymmetry is unrepresentable), use
  sound (no audio engine; `SoundGroup` is data only).

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Block row | 1 state, 2.5/2.5, axe, map 13 | landed exact (870) | done |
| Front texture | hammer faces W/E | side tile on all horizontals | XS bug |
| Fuel | 300 ticks | 0 | XS bug |
| Crafting recipe | 2 iron + 4 any planks, table | absent, ingredients exist | XS |
| GUI | template/base/addition menu | no menu screen at all | **identity blocker** |
| Use-on-block | right-click opens, sneak bypass | places block instead | **identity blocker** |
| Upgrade recipes | 9 diamond→netherite transforms | no templates/ingot/sword/armour | **identity blocker** |
| Trim recipes | 18 patterns × 11 materials | no armour, no per-stack trim data | **identity blocker** |
| Data carry-over | damage/enchants/name preserved | damage only; no payload field | high |
| Template duplication | 7 diamonds + signature block | no templates, no shaped grid | medium |
| Job site | toolsmith claim/restock | villager placeholder | medium |
| Generation | village toolsmith, trail ruins | no structures | medium |
| Instrument/lava-catch/use sound | bass / yes / dedicated | unrecorded, no audio | low |

## 4. Dependency-ordered plan

1. **XS row completion** (`zc-meshing`, `zc-items`): allocate
   `smithing_table_front` tile in both packs, East/West arm
   in `tile_for_face`, `fuel_block(..., 300)`, crafting
   recipe 2 iron + 4 any-planks `needs_table: true`, pin
   tests (row values, front-face tile, fuel, recipe).
2. **Use-on-block seam** (`zc-sim`): generalise the lever
   hard-code into a use dispatch with sneak-bypass; smithing
   table opens its menu instead of placing. Shared proving
   case with door toggle / axe strip / sign edit. No BE
   needed — menu state is transient and must return inputs
   on close/break/death.
3. **Menu screen + smithing engine** (`zc-ui` + `zc-items`):
   three input slots + result preview, consume-on-take only,
   invalid combination = no result. Recipe model as data:
   `SmithingRecipe::{Transform, Trim}` tables, not hard-coded
   arms, so template duplication and future templates are
   rows. This is the first workstation menu; design it as the
   container-menu base chest/furnace will reuse.
4. **Item payload** (`zc-items`): per-stack optional payload
   (enchantments, name, trim pattern+material) with save
   round-trip — the shared wall with banner/shulker. Damage
   already carries; upgrade must preserve it exactly
   (acceptance: damaged diamond pickaxe → equally damaged
   netherite pickaxe, template+ingot consumed, no XP).
5. **Gear + material items** (`zc-items`): 19 templates,
   netherite ingot/scrap (smelting chain), swords, armour
   set(s), netherite tool/armour rows (speed 9, durability
   2031 tools). Trim rendering needs armour overlay textures
   — Faithful trim sheets `[verify]` presence in clones.
6. **Consumers**: template duplication recipes (shaped grid),
   structure loot for templates, toolsmith profession +
   job-site claim, village/trail-ruins generation, instrument
   field, lava-catch bit, use sound with the audio wave.

## 5. Owner questions

- Menu architecture: build the smithing menu as the generic
  container-menu base now (chest/furnace reuse), or a
  smithing-only screen first? Recommendation: generic base —
  it is the cheapest workstation (no BE) and proves the
  menu/inventory plumbing before containers add persistence.
- Trim scope: full 18 patterns × 11 materials with overlay
  rendering, or upgrade-only first with trims recorded as
  deferred? Recommendation: upgrade path end-to-end first
  (it is the survival identity), trims after armour rendering
  exists.
- `--` criteria: recommended held until GUI + netherite
  upgrade with damage carry-over + recipe + front tile land;
  trims/job-site/generation may trail if labelled.
