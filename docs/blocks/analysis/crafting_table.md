# crafting_table — deep analysis

## Headline

Present and mostly correct as a **block row**, absent as the thing it
actually is: a **3×3 crafting-grid workstation**. State 163
(`builtin::CRAFTING_TABLE`), one state, opaque full cube, hardness/blast
2.5/2.5, axe-fastest with no harvest gate, map 13 WOOD, wood sound,
self-drop, item + recipe (4 any-planks, 2×2) all landed, Faithful
32/64 top/side/front tiles bundled. Dump-verified identical in 26.1
(block 206, state 5310, item 333) and 1.21.11 (block 205, state 5109,
item 332): 1 state, no properties, `filterLight` 15, emission 0,
stack 64.

But there is **no crafting grid**: right-clicking the table does
nothing (it tries to place the held block against it), and the only
crafting path is the viewer's one-key `X` → `craft_first(table_near)`,
which auto-picks the first affordable recipe by table priority. That
inverts Minecraft's contract — the player arranges a grid and chooses
the output; here the engine chooses. Three small data defects ride
along: flammability 5/20 (Java: not flammable, lava-ignition only),
fuel 0 (Minecraft: 300 ticks / 1.5 items), and the east face shows the
side tile where Minecraft shows the front tile.

## Minecraft spec

- **Identity:** utility block; use opens the 3×3 crafting grid (vs the
  inventory's 2×2), giving access to every crafting recipe. No block
  entity, no stored contents — the grid is per-player menu state;
  closing the menu (or walking out of range, ~8 blocks
  `[verify stillValid distance]`, or the table being broken) returns
  grid items to the inventory, dropping overflow. Two players can use
  one table simultaneously with independent grids.
- **Recipe book** beside the grid (collapsed by default in Java):
  unlocks on obtaining ingredients, one-click grid fill, search,
  craftable-only filter. Advancement "Benchmaking" on first crafting
  one; recipe-unlock advancement criteria reference it.
- **Crafting semantics the grid must honour:** shaped recipes
  (pattern, mirroring where allowed), shapeless, tag ingredients
  (`#minecraft:planks` etc.), item remainders (bucket → empty bucket),
  special recipes (tool repair: two damaged same-material items →
  sum + 5% durability, enchantments stripped except curses; banner
  duplication, map cloning, firework/star, shield decoration, book
  cloning, armour dyeing/trim-adjacent, tipped arrows…), result-slot
  shift-click mass-crafting limited by grid/inventory space, and
  2×2-vs-3×3 gating (a recipe needing a 3×3 pattern cannot be made in
  the inventory grid even with all ingredients).
- **Block data:** 1 state, full cube collision = outline, opaque
  (`filterLight` 15), emission 0, hardness/blast 2.5/2.5, axe fastest,
  **no harvest gate** (hand break 3.75 s drops itself; wooden axe
  1.9 s, stone 0.95, iron 0.65, diamond 0.5, gold 0.35), stack 64,
  self-drop by any tool/hand, explosion drop decay as normal
  `[verify]`. Push reaction Normal, friction default, spawn surface
  yes (full opaque top), redstone conductor (full opaque cube),
  note-block instrument **bass**, map 13 WOOD, wood sound group.
- **Fire:** **not flammable** in Java (no ignite/burn odds — it is on
  the workstation exclusion list with smithing/fletching/cartography/
  loom), but **catches fire from lava** (`catches_from_lava` is a
  separate bit from flammability odds). Do not clone planks 5/20.
- **Fuel:** 300 ticks in a furnace (smelts 1.5 items), same as planks.
- **Own recipe:** 4 × any `#minecraft:planks` in a 2×2 square → 1.
  The tag includes crimson and warped planks and bamboo planks;
  bamboo **mosaic is not a member**. Mixed species in one square work.
  Craftable in the inventory grid (no table needed — bootstrap item).
- **As ingredient:** crafter (5 iron + crafting table + redstone +
  dropper) `[26.1 disc press also — verify version]`.
- **Textures / orientation:** no facing property — orientation is
  fixed in world space regardless of placement: grid texture up, oak
  planks down, **front (saw) texture on south and east**, **side
  texture on north and west** (wiki: "textures with the saws are
  facing west and north" refers to saw direction within the front/side
  art; model JSON is front S+E, side N+W `[verify model file]`).
  Three Faithful tiles: `crafting_table_top/side/front`, verified in
  both f32/f64 clones and already bundled in both packs.
- **Generation:** swamp huts, igloos, trail ruins, pillager-outpost
  tents, trial chambers (hidden Intersection-2 chamber), some small
  village houses (savanna/desert/taiga; plains Bedrock-only),
  abandoned camps. **Not a villager job-site block** (unlike smithing/
  fletching/cartography/loom) — no profession claims it.
- **Sneak-use** must not open the grid (placement bypass), and use
  with a block in hand opens the grid rather than placing (unless
  sneaking). Opening requires line-of-sight reach (~4.5 survival).

## Current ZaCraftntion behaviour

- **Row:** `opaque_cube("zc:crafting_table", 2.5, ToolTag::Axe)` at
  state 163 (`crates/zc-registry/src/builtin.rs:2342`); props arm sets
  blast 2.5, map 13, `SoundGroup::Wood`, ignite 5 / burn 20
  (`builtin.rs:4359`); generic arm gives `drop = self`
  (`builtin.rs:3242`), `sight_opaque` from opacity 15
  (`builtin.rs:3238`), spawn surface default true, push Normal,
  friction 0.6, `requires_correct_tool` false. All exact **except
  flammability** (5/20 vs Java 0/0 + lava-ignition bit we don't have).
  No `instrument` field exists in `BlockProps` (bass unrecorded,
  shared note-block gap).
- **Item:** `block_item` at `crates/zc-items/src/lib.rs:122` — stack
  64, but **fuel_ticks 0**; the neighbouring planks rows use
  `fuel_block(..., 300)`. One-line fix, currently wrong.
- **Recipe:** `any_of: &[(PLANKS, 4)]`, `needs_table: false`
  (`zc-items/src/lib.rs:1603`) — correct shape, but `PLANKS`
  (`lib.rs:1090`) lists only 10 species and **excludes crimson and
  warped planks**, which exist as items (`lib.rs:703-704`) and are
  `#planks` members in Minecraft. So 4 crimson planks cannot craft a
  table (or sticks, or anything `PLANKS`-gated) — the known
  crimson/warped tag bug, visible here. Bamboo mosaic correctly
  excluded. Mixed-species works (test
  `mixed_species_planks_craft_crafting_table`).
- **Tiles:** `CRAFTING_TABLE_TOP/SIDE/FRONT` = 44/45/46
  (`crates/zc-meshing/src/tiles.rs:100-104`), bundled Faithful 32/64
  (`pack.toml:61-63` both packs). Face map (`tiles.rs:1111`): Up top,
  Down oak planks, **South front, North/East/West side** — east is
  wrong (Minecraft: front on S+E, side on N+W). One-arm fix.
- **Use interaction: absent.** `try_place`
  (`crates/zc-sim/src/interaction.rs:70`) special-cases only the lever
  toggle before placement; right-clicking a crafting table places the
  held block against it (or refuses). There is no use-on-block seam,
  no sneak-bypass, and `zc-ui` has no crafting screen
  (None/Pause/Inventory/Settings/Death/Help only).
- **Crafting engine:** `Recipe { result, result_count, ingredients,
  any_of, needs_table }` (`zc-items/src/lib.rs:1075`) — ingredient
  **counts only**: no shaped patterns, no mirroring, no remainders,
  no special recipes (repair/dye/clone), no per-recipe 2×2-fit
  derivation (`needs_table` is hand-set). 75 recipes: 19
  `needs_table: true`, 56 false. `craft_first(table_in_reach)`
  (`lib.rs:1731`) tries table recipes first, then 2×2, in declaration
  order — **recipe priority is engine-chosen**, the standing owner
  question; e.g. holding planks + sticks near a table crafts whatever
  table recipe comes first, not what the player wants.
- **Table proximity:** viewer `X` handler
  (`crates/zc-render/examples/viewer.rs:2466`) scans a
  9×5×9 box around the player's feet cell for state 163 — through
  walls, no line of sight, no click on the table, asymmetric
  vertical range. Minecraft requires actually opening the table.
  Overflow from `craft_first` drops at feet (viewer), which is the
  one behaviour that coincidentally matches menu-close overflow.
- **Generation / consumers:** no structures, so no natural tables;
  villager is a placeholder with wander/flee (no professions — and
  correctly, this block is not a job site anyway); crafter block
  absent, so the ingredient use is moot; no advancements/recipe book.

## Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| 3×3 grid GUI + use-to-open | core identity | absent; right-click places against it | **identity** |
| Recipe choice | player arranges grid | `craft_first` priority auto-pick (X key) | **identity** |
| Shaped/shapeless/remainder/special recipes | full system | counts-only `Recipe`, 75 rows | high |
| Table access rule | click table, ~8-block menu range, LOS | 9×5×9 proximity scan through walls | high |
| Recipe book / unlocks / advancement | present | absent | medium |
| Flammability | 0/0, catches from lava | 5/20, no lava bit | medium (data) |
| Fuel | 300 ticks | 0 | low (one line) |
| East face tile | front | side | low (one arm) |
| `#planks` membership | incl. crimson/warped | excluded (10 species) | medium (shared tag bug) |
| Note instrument | bass | no field | low (shared) |
| Natural generation | huts/igloos/villages/… | no structures | deferred |
| Row: hardness/blast/map/sound/drop/stack/opacity | 2.5/2.5/13/Wood/self/64/15 | exact | — |
| Own recipe ratio + 2×2 bootstrap | 4 planks → 1 | exact (modulo tag) | — |
| Faithful tiles 32/64 | top/side/front | bundled, exact | — |

## Plan (dependency order)

1. **Data fixes (XS, land any time):** ignite/burn → 0/0 (record
   lava-ignition when the fire engine adds `catches_from_lava`);
   item → `fuel_block(..., 300)`; east face → `CRAFTING_TABLE_FRONT`;
   add crimson/warped to `PLANKS` (audit every `PLANKS` consumer —
   sticks, tools, slab species-leak — before flipping, since the tag
   feeds all of them). Pin tests: props, fuel, tile-per-face,
   crimson-planks table craft.
2. **Use-on-block seam (shared, sim):** right-click dispatch by target
   block before placement, with sneak-bypass — the same seam doors,
   beds, workstations, note block and composter need. Crafting table
   returns an "open menu" outcome; sim stays UI-free (outcome enum /
   intent), viewer/UI owns the screen. This retires the lever
   hard-code in `try_place` into the general dispatch.
3. **Crafting grid model (zc-items):** 3×3 (and 2×2 inventory) grid of
   `Option<ItemStack>`, shaped-pattern matching with mirroring,
   shapeless, tag groups (real tag table replacing `any_of` lists),
   remainders, result preview + take/shift-take, menu-close return
   with overflow drop. Migrate the 75 count-recipes to patterns;
   derive `needs_table` from pattern fit instead of hand-setting.
   Keep `craft_first` only as a debug/creative shortcut if the owner
   wants it — it must not remain the survival path.
4. **Grid UI (zc-ui + viewer):** crafting screen (grid, result,
   inventory, drag/split/swap semantics), opened via step 2, closed
   on distance/table-break/esc with grid return. UI redesign is
   mockups-first per owner order — grid screen should ride that, not
   precede it with throwaway layout.
5. **Recipe book + unlocks:** per-player unlocked set, ingredient-
   obtained triggers, one-click fill, search/filter; advancement
   "Benchmaking" when advancements exist. Save-format: unlocked set
   joins the player section (save v2).
6. **Special recipes:** tool repair first (durability exists on
   tools), then dyeing/cloning/fireworks as their items land.
7. **Generation:** place in structures when `zc-structures` lands
   (swamp hut/igloo/village house first).

## Architecture blockers

- **No use-on-block seam** — the single blocker for this block's
  identity and ~10 other workstations/interactables. `try_place`
  hard-codes lever; every new interactable currently means another
  hard-code.
- **Count-only `Recipe`** cannot express shaped patterns, remainders
  or special recipes; grid UI on top of it would bake in the wrong
  model. Pattern migration is a prerequisite, not a follow-up.
- **No menu/session concept** — nothing tracks "player has X open,
  still in range"; container blocks (chest/furnace) need the same
  session + stillValid + close-return machinery. Build once, shared.
- **No tag system** — `any_of` key lists drift (crimson/warped
  already missing); `#planks` correctness depends on every list
  being hand-maintained.
- **`catches_from_lava` / `instrument` fields missing** in
  `BlockProps` (shared fire/note-block gaps).

## Owner questions

- Recipe priority: once a real grid exists, does one-key `X`
  crafting survive as a convenience, or is it removed so survival
  crafting is grid-only like Minecraft? (Standing question; grid
  work shouldn't silently decide it.)
- Grid UI timing vs the ordered UI redesign (mockups first): build
  the grid screen inside the redesign, or a functional interim
  screen now and restyle later?
- `--` criteria: row + recipe + tiles are exact after step 1, but
  identity (grid) is steps 2–4. Recommend holding `--` until
  use-to-open + shaped grid + close-return land; recipe book and
  generation as named deferrals.

## Uncertainty

- Menu stillValid range (~8 blocks) and explosion-drop decay:
  `[verify decompiled CraftingMenu / loot table]`.
- Front-face assignment S+E vs wiki prose: `[verify model JSON]`
  before flipping the east arm — wiki text and model may disagree
  on which art is "front".
- 26.1 disc-press recipe using crafting table: `[verify version]`;
  crafter recipe is 1.21+.
