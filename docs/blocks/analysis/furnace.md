# furnace — deep analysis and exact-parity plan

Status: studied; absent entirely (no states, item, tiles, block
entity, GUI, or smelting code in `crates/`; only the BLOCK-LIST
entry and the pre-seeded `ItemDef.fuel_ticks` column). Java Edition
is the target unless stated. Sources: PrismarineJS minecraft-data
26.1 + 1.21.11 `blocks.json`/`items.json` (local
`~/workspace/minecraft-data-ref/`, read directly; note its
`recipes.json` is crafting-only, smelting recipes are not in the
dump), Minecraft Wiki "Furnace" / "Smelting" / "Fuel" / "Experience"
(read 2026-12-26), and the current ZaCraftntion code cited inline.
No state/tile/item ids are claimed — allocation is the parent's
serialised job; this file states counts only (8 states, 1 item,
4 tiles, of which side/top are shared with the dispenser).

## 0. Verdict in one paragraph

The furnace is the programme's highest-leverage absent block: it
closes the survival loop that a dozen landed blocks are waiting on
(raw iron/gold, cobblestone→stone, sand→glass, logs→charcoal,
clay→brick/terracotta, wet sponge drying, ore XP), and its static
row is trivial. Everything else is systems that do not exist yet:
(1) **block-entity storage** — 3 slots + burn/cook timers +
per-recipe XP ledger that must live in the world, survive save/load
and replay hashing, and spill on every removal path (the same
store the dispenser analysis specifies; build it once, generic);
(2) a **per-tick machine** — furnaces tick every game tick while
lit, which neither the scheduled-update queue (one-shot, deduped)
nor random ticks can express, so the sim needs an active-block-
entity tick set; (3) **smelting recipe + fuel data** in `zc-items`
(the `fuel_ticks` column already exists and is mostly correct, but
there is no smelting table, no remainder concept for the lava
bucket, and stick/wooden-tool fuel rows are missing); (4) a
**container GUI** with cursor stack (no screen exists; `zc-ui` is
registry-only, so plain slot views in, actions out, transfers at
the composition root); and (5) **experience** — no XP orb entity,
no player level/progress, no HUD bar, no save field — without
which the furnace's fractional-XP ledger has nowhere to pay out.
Landing an inert furnace cube first would fake parity; the honest
minimum wave is store + machine + recipes + GUI + spill, with XP
orbs either in the same wave or recorded as the one named
deferral (banked XP still tracked and paid on break once orbs
land — never silently discarded).

## 1. Minecraft spec

### 1.1 Identity and static properties

One block, 8 states: `facing` ∈ {north, south, west, east} ×
`lit` ∈ {false, true} (dump: block 209, states 5327–5334, default
5328, identical in 26.1 and 1.21.11; item 335, stack 64). No
vertical facing — placement facing is the horizontal direction
**toward the player** (opposite the player's look yaw), like the
dispenser but yaw-only.

| Property | Value | Source |
|---|---|---|
| Hardness / blast resistance | 3.5 / 3.5 | dump + Wiki |
| Tool | `mineable/pickaxe`, **any** pickaxe tier harvests (all seven in `harvestTools`, wooden and golden included); hand breaks in 17.5 s, drops contents + banked XP but not the block | dump + Wiki |
| Transparent / light | opaque, `filterLight` 15; emission **13 while `lit`**, 0 unlit; flame + smoke particles at the front while lit | dump + Wiki |
| Collision / shape | full cube | dump |
| Map colour | 11 STONE | Wiki |
| Sound | stone sound type; crackle while lit (ambient, no dedicated break/place) | Wiki |
| Note-block instrument | bass drum | Wiki |
| Flammable | no; does not catch fire from lava | Wiki |
| Piston | **immovable in Java** (has a block entity); push reaction Block | Wiki |
| Redstone | opaque **conductor** (strongly powering it relays to adjacent mechanisms); comparator reads container fullness (§1.6) | Wiki |
| Renewable | yes, via crafting | Wiki |

Breaking times reproduce from hardness 3.5 with our mining formula
(hand 350 ticks no block drop, wooden pickaxe 53, stone 27, golden
9) — matching the Wiki table, so no mining-code change is needed,
only the row: `ToolTag::Pickaxe`, `tool_tier` = lowest tier (wood;
golden is tier-wood in our model and correctly harvests),
`requires_correct_tool = true`, `push = Block`, map 11, stone
sound. The lit states need `emission = 13` in their `BlockDef`
rows (emission is per-state in our schema, so this is data, not
code) and the mesher must pick front/front-on by `lit` and rotate
the front to `facing` (side/top tiles otherwise; top/bottom always
`furnace_top`).

### 1.2 Obtaining

- Crafting (shaped 3×3 ring, centre empty): 8 × any **stone-tier
  block** — cobblestone, cobbled deepslate, or blackstone,
  interchangeably and mixable — → 1 furnace. Our count-based
  `Recipe` model needs an `any_of` group of 8 over that tag;
  cobbled deepslate and blackstone do not exist yet, so the group
  starts as cobblestone-only and grows (recorded, not faked).
- Generation: village weaponsmiths (plains/desert), some snowy
  village houses, ancient cities, trail ruins, every igloo.
  Structure scope; none exists here.
- Mining with a pickaxe drops the furnace **and spills all three
  slots plus banked XP** as item/orb entities; without a pickaxe
  the contents and XP still spill, the block is lost. The
  currently-burning fuel unit is already consumed and is lost.
  Contents never stay inside the dropped item. Explosion: contents
  and XP spill; the block itself follows explosion drop decay
  `[verify decay applies to the block item]`.
- The furnace is an ingredient: blast furnace (5 iron ingots +
  furnace + 3 smooth stone), smoker (4 logs/stems/wood/hyphae +
  furnace), minecart with furnace (JE). All three consumers absent.

### 1.3 The machine (exact tick semantics)

Slots: 0 = input (top), 1 = fuel (bottom-left), 2 = output
(right). One stack each. The block entity holds `BurnTime`
(ticks of current fuel remaining), `CookTime` (progress on the
current item), `CookTimeTotal` (200 in a furnace), `lit_time_total`
(the burn duration of the current fuel unit, for the GUI flame
gauge), the three item stacks, an optional custom name, and
`RecipesUsed` (per-smelting-recipe completion counts since the
last manual output removal — the XP ledger, §1.5).

Per game tick, in order (Java `AbstractFurnaceBlockEntity.tick`,
behaviour-level):

1. If `BurnTime > 0`, decrement it. `lit` state mirrors
   `BurnTime > 0` after the tick (state flip ⇒ relight + remesh).
2. Determine the recipe for the input stack (if any) and whether
   the output can accept the result: output empty, or same item
   with `count + result_count ≤ max_stack`. (All vanilla smelting
   results are count 1, but the check is general.)
3. If not burning, input has a recipe, output can accept, and the
   fuel slot holds a fuel item: consume one fuel unit
   **immediately** (`BurnTime = lit_time_total = fuel burn ticks`;
   a remainder item such as the empty bucket from a lava bucket
   stays in / returns to the fuel slot). Fuel is **not** consumed
   when the output is blocked or the input is absent/unsmeltable —
   this is what stops a full-output furnace from eating a stack of
   coal.
4. If burning and the recipe can proceed: `CookTime += 1`. At
   `CookTime == CookTimeTotal` (200): input count −1, output
   count +1, `RecipesUsed[recipe] += 1`, `CookTime = 0`. The next
   item starts on the following tick; a stack of 64 takes exactly
   12,800 ticks of burn.
5. If burning but cannot proceed (input removed/unsmeltable/output
   blocked): fuel keeps burning down (wasted), `CookTime` holds
   while `BurnTime > 0` `[verify: progress holds vs decays while
   output-blocked but still lit — Wiki says smelting pauses, fuel
   consumption does not]`.
6. If `BurnTime` reaches 0 with `CookTime > 0` and no new fuel can
   start: `CookTime` **decays at double speed** (`CookTime -= 2`
   per tick, floored at 0) until it resets; the input item is
   unchanged. Refuelling mid-decay resumes from the decayed value.
7. Chunk unload suspends ticking entirely; state persists as-is
   and resumes on load. (Our world is fully resident today, so
   this is free — but the active-set design must not assume it
   forever.)

Consequences worth pinning because naive implementations get them
wrong: one coal (1600 ticks) smelts exactly 8 items with zero
waste only if input is continuously present; 1 item + 1 coal
wastes 1400 ticks of burn; a stick (100 ticks) alone can **never**
finish a 200-tick smelt — progress decays back to 0 — two sticks
back-to-back can; output reaching 64 mid-burn pauses cooking but
not burning, and no new fuel unit is consumed until output space
frees.

Blast furnace and smoker are the same machine with
`CookTimeTotal = 100` and fuel burn durations effectively halved
(same items smelted per fuel unit: coal still smelts 8, in 40 s).
Blast furnace accepts only ore/metal recipes, smoker only food
recipes; the furnace accepts **all** smelting recipes. Design the
machine kind-parameterised (`FurnaceKind::{Furnace, Blast, Smoker}`
with cook total + recipe-class filter) from day one — retrofitting
the filter later is how the three drift apart.

### 1.4 Smelting recipes and XP values

Every recipe: 1 ingredient → 1 result, 200 ticks (furnace), XP
per completion as below. XP is fractional by design (§1.5).
Full vanilla set, grouped; **bold** = both ingredient and result
already exist as items/blocks in tree today, so these rows are
landable the moment the machine exists:

- Ores/raw (blast-eligible): **raw iron / iron ore / deepslate
  iron ore → iron ingot, 0.7**; raw copper / copper ores → copper
  ingot, 0.7 (no copper items yet); **raw gold / gold ore /
  deepslate gold ore / nether gold ore → gold ingot, 1.0**;
  ancient debris → netherite scrap, 2.0; **redstone ore /
  deepslate redstone ore → redstone dust, 0.7** (note: mining
  pays 4–5 dust + 1–5 XP; smelting is the automation route, not
  the efficient one); **coal ore / deepslate coal ore → coal,
  0.1**; emerald ores → emerald, 1.0; **lapis ores → lapis
  lazuli, 0.2** (mining pays 4–9 + 2–5 XP); **diamond ore /
  deepslate diamond ore → diamond, 1.0** (mining pays 1 + 3–7 XP);
  nether quartz ore → nether quartz, 0.2.
- Gear recycling (blast-eligible): iron/gold/copper tools, swords,
  armor, horse armor, chainmail → 1 nugget of the metal, 0.1.
  (No nugget items except gold, no armor/swords yet; damaged gear
  smelts the same — damage is ignored.)
- Stone/building (furnace-only): **cobblestone → stone, 0.1**;
  **stone → smooth stone, 0.1** (smooth stone block absent);
  **sand / red sand → glass, 0.1**; **clay ball → brick, 0.3**;
  **clay block → terracotta, 0.35**; **stone bricks → cracked
  stone bricks, 0.1**; sandstone → smooth sandstone, 0.1; red
  sandstone → smooth red sandstone, 0.1; quartz block → smooth
  quartz, 0.1; basalt → smooth basalt, 0.1; netherrack → nether
  brick, 0.1; nether bricks → cracked nether bricks, 0.1;
  polished blackstone bricks → cracked polished blackstone
  bricks, 0.1; end stone → end stone bricks is crafting, not
  smelting (negative pin).
- Wood/plant (furnace-only): **any log / stripped log / wood /
  stripped wood → charcoal, 0.15** — explicitly **not** bamboo
  block/stripped bamboo (bamboo does not charcoal; negative pin,
  our descriptor `in_logs_tag: false` already encodes the split);
  cactus → green dye, 1.0 (JE; 0.2 BE — we are JE); chorus fruit
  → popped chorus fruit, 0.1; sea pickle → lime dye, 0.2;
  **wet sponge → sponge, 0.15**, with the bucket rule: if an empty
  bucket is in the fuel slot **at completion**, it becomes a water
  bucket (mid-cook insertion counts; the fuel-slot bucket stack
  limit is 1). This is furnace-tick logic, not recipe-remainder
  data — recorded in the wet_sponge analysis, restated here
  because this is the wave that must implement it.
- Food (smoker-eligible, all 0.35 except kelp): raw beef/pork/
  mutton/chicken/rabbit/cod/salmon → cooked forms, potato → baked
  potato, kelp → dried kelp 0.1. No food items exist yet; the
  rows land with the food system, but the recipe table's class
  field must exist from the start.

Recipe identity matters beyond input→output: `RecipesUsed` keys
on the recipe, so raw iron and iron ore (same output, same XP)
are distinct ledger entries, and the payout calculation (§1.5)
runs per recipe. Model recipes as rows with stable string keys
(`zc:smelt/iron_ingot_from_raw_iron` style), ingredient key (or
tag group for logs), result key, XP in **milli-points** (integer:
700, 1000, 350, 150, 100…) so no float ever enters the ledger,
and class (`Ore`/`Food`/`Other`) for blast/smoker filtering.

### 1.5 Experience ledger (exact payout)

- On each completion, `RecipesUsed[recipe] += 1`. Nothing is paid
  yet — not on completion, not on hopper extraction.
- When a player **manually removes** output items from the GUI,
  the furnace pays out for the removed count only: per recipe,
  `total_milli = xp_milli × removed_count_for_that_recipe`…
  precisely, Java tracks counts per recipe and, on manual take,
  awards `floor(xp × count)` points plus one extra point with
  probability equal to the fractional part, then decrements the
  ledger by the taken count. Items left in the output slot keep
  their banked XP. Hopper-extracted items keep the **entire**
  ledger banked until the next manual take or break — the classic
  XP-bank furnace.
- On break (any removal path), the full ledger pays out as orbs
  at the block position, same floor-plus-fraction-chance rule,
  then the ledger dies with the block entity.
- Worked pins: 64 raw iron manually taken at once → 44 points +
  80% chance of a 45th (0.7 × 64 = 44.8). 1 coal ore → 0 points +
  10% chance of 1. 10 coal ore taken one at a time → each take is
  an independent 10% roll (not a guaranteed 1) `[verify: ledger
  decrement per take makes single takes independent rolls; batch
  take is one roll on the total fraction]`.
- Orbs split into the standard denominations (1, 3, 7, 17, 37,
  73, 149, 307, 617, 1237, 2477) when spawned. Player XP: level
  curve `2L+7` (L<16), `5L−38` (16≤L<31), `9L−158` (L≥31) points
  to next level; death drops `min(7×level, 100)` points as orbs
  (death/XP interaction is XP-system scope, recorded here because
  the furnace is likely the first XP source to land).

### 1.6 Fuel (exact burn ticks) and automation

Burn ticks (furnace; blast/smoker burn the same fuel in half the
wall-clock ticks for the same item count):

| Fuel | Ticks | Smelts |
|---|---|---|
| Lava bucket | 20000 | 100, leaves empty bucket in fuel slot |
| Block of coal | 16000 | 80 |
| Dried kelp block | 4000 | 20 |
| Blaze rod | 2400 | 12 |
| Coal / charcoal | 1600 | 8 |
| Boat / chest boat | 1200 | 6 |
| Logs, wood, planks, bamboo block/mosaic, wooden stairs/trapdoor/fence/gate/door, crafting table, bookshelf, note block, composter, banner, beehive, bee nest, lectern, smithing/fletching/cartography tables, loom, barrel, chest, trapped chest, daylight detector, jukebox, mangrove roots, azalea/flowering azalea (bush), mushroom blocks, shelf… (the wooden-block class) | 300 | 1.5 |
| Wooden tools/sword/hoe (any damage) | 200 | 1 |
| Wooden slab, bamboo mosaic slab | 150 | 0.75 |
| Sapling, propagule, stick, azalea leaves… (small-plant class), dead bush, bush, short dry grass… | 100 | 0.5 |
| Wool carpet, bamboo (item), scaffolding | 50 | 0.25 |
| Dried kelp (item) is **not** fuel (negative pin); nether wood (crimson/warped) is **not** fuel; leaves are not fuel | — | — |

Current tree state: `ItemDef.fuel_ticks: u16` exists
(`zc-items/src/lib.rs:53`) and the landed values are correct —
coal 1600, logs/wood/planks/bamboo block/mosaic/roots/note
block/bookshelf 300, oak slab 150, saplings/propagule/dead bush
100. Gaps: **stick 100 missing** (`material("zc:stick")`, fuel 0),
**wooden tools 200 missing** (`tool(...)` hard-codes
`fuel_ticks: 0`), and there is **no remainder field** — lava
bucket (20000, the single best fuel) cannot be represented
without `remainder: Option<&str>` on `ItemDef` or equivalent.
`u16` is wide enough (max 20000). Charcoal, coal block, buckets,
blaze rod, dried kelp block items do not exist yet.

Automation (hopper/comparator, for when they land — contract
recorded now): hopper above inserts into input; hopper at any
side inserts into fuel (fuel items only, plus empty buckets for
the wet-sponge rule); hopper below extracts output **and** empty
buckets from the fuel slot. Comparator output = container
fullness over the 3 slots: `floor(1 + 14 × mean(count/max_stack))`
when non-empty, 0 when empty `[verify rounding at boundaries]`.
Redstone power does **not** start/stop a furnace (negative pin —
no redstone input at all).

### 1.7 GUI

Use-click opens (sneak-click places against it instead). Layout:
input top-left, fuel bottom-left with flame gauge
(`BurnTime / lit_time_total`), progress arrow (`CookTime / 200`),
output right; player inventory + hotbar below; recipe book button
(deferred with the recipe-book system). Shift-click routing:
fuel → fuel slot, smeltable → input, else hotbar↔main swap;
output shift-click → inventory and triggers the XP payout for the
moved count. Output slot accepts no insertion. Closing returns
the cursor stack to the inventory (or drops it if full)
`[verify vanilla cursor-on-close]`. Custom name from anvil-renamed
item shows as GUI title (anvil absent; name field still belongs
in the store). The GUI is a view: the machine ticks identically
whether or not anyone is looking, and multiple viewers are a
multiplayer concern we do not have.

## 2. Current ZaCraftntion state (gap analysis)

Registry 674 states / 206 tiles at HEAD `bb0fa05`. No furnace
anything: `grep -rn furnace crates/` hits only comments. The
dependency graph is the binding constraint, exactly as in the
dispenser analysis:

- `zc-world` depends only on `zc-registry`; `zc-items` only on
  `zc-registry`; `zc-behavior` on registry+world; `zc-sim` on
  physics+registry+world (**not** items, **not** behavior — the
  viewer example is the composition root that wires behavior,
  items, entities, save, and UI together).
- Therefore the block-entity store must hold **plain data**
  (item key `&'static str`/owned string, count, damage) in
  `zc-world`, the smelting/fuel/recipe tables live in `zc-items`,
  the pure machine step (slots + timers + ledger → new slots +
  timers + ledger + effects) lives in `zc-items` as a function
  over plain data, and the composition root (viewer today,
  `zc-game` later) owns the per-tick active set, GUI transfers,
  XP payout, spill spawning, and lit-state sync. `zc-behavior`
  cannot run the furnace (no items dep) and must not grow one for
  this; the scheduled queue is the wrong shape anyway (§1.3).
- Command-block text in a viewer-side `HashMap<BlockPos, String>`
  (`viewer.rs:131`) is the existing block-entity stand-in and the
  anti-pattern: it strands save (save has a bespoke command
  section), replay hashing, terrain generation, and spill. The
  furnace must not repeat it; if the generic store lands here,
  command text should migrate onto it in the same wave or the
  next.

| # | Gap | Severity |
|---|---|---|
| 1 | No block-entity store in `zc-world` (slots/timers/ledger/name); no save section for it; replay hash ignores it | Blocker |
| 2 | No per-tick active-BE ticking in sim/root; scheduled queue is one-shot deduped, random tick is sampled — neither can run a 200-tick cook | Blocker |
| 3 | No smelting recipe table, no recipe classes, no XP-milli data; `Recipe` (crafting) has no result-XP or class field and must not be stretched to cover smelting | Blocker |
| 4 | No container GUI / cursor stack / shift-click transfers; `zc-ui` screens are None/Pause/Inventory/Settings/Death/Help, registry-only | Blocker |
| 5 | No XP system: orb entity, player level/progress, HUD bar, save fields, `/xp` | High (ledger can bank without it, payout cannot) |
| 6 | No spill-on-removal centralisation: mining loot, explosion, creative break, setblock/fill, piston (refused) each need contents+XP spill exactly once | High |
| 7 | Fuel data holes: stick 100, wooden tools 200, no remainder (lava bucket), charcoal/coal-block/bucket items absent | Medium |
| 8 | Placement facing (yaw-opposite) + lit-state sync with relight/remesh; meshing front rotation; 4 Faithful tiles unbundled (`furnace_front`, `furnace_front_on`, `furnace_side`, `furnace_top` verified present in f32/f64 refs) | Medium |
| 9 | Survival inputs partially absent: copper/raw copper, charcoal, smooth stone, sandstone-family smooth variants, cactus, food items, buckets — recipe rows for these wait for their items (guard must catch dangling rows, wave-16 lesson) | Medium |
| 10 | Hopper/comparator/recipe-book/anvil-name/blast/smoker/campfire: absent consumers, contracts recorded in §1.6–1.7 | Deferred |
| 11 | Particles (flame/smoke front), lit crackle sound, GUI flame/arrow art: no particle/audio systems | Deferred (cosmetic) |

What already fits: mining formula and tier model reproduce the
breaking table; `fuel_ticks` column and most values; item stack
model (`ItemStack { item, count, damage }`, merge-first inventory
add) is exactly the transfer semantics the GUI needs; emission is
per-state so lit light is data; `PushReaction::Block` exists;
save format is tagged-section based (`ZCSAVE01`) so a BE section
is additive; deterministic seeded RNG at the root covers the
fractional-XP roll.

## 3. Architecture plan (dependency order)

1. **Generic block-entity store in `zc-world`.** Plain-data enum
   or struct-per-kind map keyed by `BlockPos`, sorted/deterministic
   iteration. Furnace entry: 3 slots as
   `Option<PlainStack { key: String, count: u8, damage: u16 }>`,
   `burn_time: u32`, `lit_time_total: u32`, `cook_time: u16`,
   `recipes_used: Vec<(recipe_key, u32)>` (small; linear scan),
   `custom_name: Option<String>`. Unknown item/recipe keys are
   preserved verbatim on load (placeholder philosophy), never
   silently dropped. Dispenser/chest/command-text migrate onto
   the same store; do not build a furnace-only map.
2. **Save/replay.** New tagged section in `zc-save`: per entry
   pos + kind tag + fields, bounded counts/lengths like the
   command section; load validates pos-in-world and that the
   block at pos is a matching BE kind (mismatch ⇒ drop entry with
   report, never panic, never resurrect contents into a wrong
   block). Replay checkpoint hash includes the store. Mid-cook
   save/load resumes timers exactly (Minecraft does).
3. **Smelting data in `zc-items`.** `SmeltingRecipe { key,
   ingredient: Ingredient (key or tag group), result: &str,
   xp_milli: u32, class: SmeltClass }` table + lookup by
   ingredient key; log group reuses the descriptor-driven
   `#logs`-minus-bamboo set (never a `zc:*_log` prefix sweep —
   bamboo negative pin). Fuel fixes: stick 100, wooden tools 200
   (tool rows gain fuel), `remainder: Option<&'static str>` on
   `ItemDef` (lava bucket → bucket; also serves milk/water bucket
   crafting later). Guard test: every smelting ingredient/result/
   remainder key resolves via `item_by_key` (wave-16 class).
4. **Pure machine step in `zc-items`.**
   `furnace_tick(kind, &mut FurnaceState, resolve: &dyn Fn(&str)
   -> Option<&SmeltingRecipe>, fuel_of: &dyn Fn(&str) -> u16)
   -> FurnaceEffects { lit_changed: bool, completed: bool }`
   implementing §1.3 exactly, including output-blocked fuel
   pause, double-speed cook decay, bucket-at-completion rule for
   wet sponge, and ledger increments. Pure and unit-testable
   without world/sim; blast/smoker are `kind` parameters
   (cook total 100, class filter, fuel burn halved at consume
   time `[verify: burn_time stored halved vs decremented by 2 —
   observable via GUI gauge and save data]`).
5. **Root ticking + lit sync + spill.** Composition root keeps
   an active set (entries with `burn_time > 0 || cook_time > 0`,
   plus wake-on-insert from GUI/hopper); each sim tick, step
   active furnaces in deterministic pos order, apply `lit` state
   flips through the normal edit path (relight + remesh dirty),
   and drop entries that go fully idle. Weak-machine bound: idle
   furnaces cost zero; active cost is O(active), no world scan.
   Spill centralised at the edit-application layer: any path that
   replaces/removes a furnace state (mine, explosion, creative,
   setblock/fill) spawns slot contents + ledger XP orbs exactly
   once and deletes the store entry; piston push is refused by
   `PushReaction::Block` before it can orphan an entry.
6. **XP system (same wave or named deferral).** Orb entity in
   `zc-entities` (value, pickup radius, merge/split
   denominations), player `xp_level`/`xp_progress` in sim +
   save player section, HUD bar in `zc-ui`, payout function
   (floor + fraction-chance via root seeded RNG) shared by manual
   take and break spill. If deferred: ledger still banks and
   persists; payout hook is a no-op **with the banked total
   preserved**, and the wave report says XP is banked-not-paid —
   never zeroed.
7. **Container GUI.** `zc-ui` furnace screen from plain slot
   views (3 container + 36 player + flame/arrow fractions +
   title), emitting click/shift-click/close actions; root applies
   transfers with `ItemStack` semantics, cursor stack, output
   no-insert rule, shift-click routing (§1.7), and manual-take XP
   payout on any output removal by hand (click, shift-click,
   number-key swap — all are manual takes). Right-click furnace
   opens (sneak bypasses to placement, matching lever/container
   convention); opening must not consume the held item or place
   against the furnace.
8. **Static row + meshing + recipe.** 8 states (facing × lit,
   default unlit), item, props arm (§1.1), placement yaw-opposite
   in sim interaction (horizontal only — do not clone the
   command-block/piston look-vector arm, which allows vertical),
   creative inventory shows exactly 1 entry (lit variants hidden,
   semantic hide like log axes), 4 Faithful tiles both packs,
   `tile_for_face` front rotation, crafting recipe 8× stone-tier
   `any_of` group (cobblestone today, group grows with cobbled
   deepslate/blackstone).

## 4. Exact tests to pin

- Machine: coal + 8 raw iron → 8 ingots in exactly 1600 ticks,
  burn ends at 0, ledger 8× iron recipe; coal + 1 item → ingot at
  tick 200, furnace stays lit until tick 1600, no second fuel
  consumed with empty input; stick + 1 item → never completes,
  cook decays 100→0 at 2/tick after burn-out; two sticks →
  completes; output full (64) + input + coal → coal **not**
  consumed; output wrong-item → same; output frees 1 slot
  mid-burn → cooking resumes, no extra fuel eaten.
- Fuel: lava bucket consumed → empty bucket remains in fuel slot,
  100 smelts; wet sponge + empty bucket inserted at tick 199 →
  water bucket at completion; bucket removed at 199 → sponge
  only; fuel slot bucket stack limit 1.
- XP ledger: 64 iron batch take → 44 + 80% roll (seeded RNG,
  both branches); single takes are independent 10% rolls for
  coal-ore recipe; hopper-style extraction (simulated) leaves
  ledger intact; partial manual take pays only taken share;
  break with banked ledger spawns orbs totalling floor+fraction
  roll; ledger survives save/load mid-bank.
- Spill: mine with pickaxe → furnace item + 3 slots + XP;
  mine by hand → slots + XP, no furnace; explosion → slots + XP
  `[block decay verify]`; setblock-replace → spill exactly once;
  creative break → spill, no duplication while GUI open; piston
  push line refuses.
- State/placement: look north → facing south; look south → north;
  steep look down still horizontal facing; lit flips exactly when
  burn starts/ends, emission 13 lit / 0 unlit, relight verified
  by light query in front cell; creative entries +1.
- Recipes/data guards: every smelting ingredient/result/remainder
  key resolves; bamboo block has no charcoal recipe; leaves/
  dried-kelp-item/nether-wood fuel = 0; stick fuel 100, wooden
  pickaxe fuel 200; crafting 8 cobblestone ring → furnace,
  7 cobblestone refuses.
- Save/replay: mid-cook (burn 800, cook 137, ledger non-empty)
  round-trips and finishes on schedule after load; unknown item
  key in a slot preserved; entry at non-furnace pos dropped with
  report; replay hash changes when contents/timers change.
- GUI transfers: shift-click fuel→fuel slot, smeltable→input,
  output→inventory pays XP; output insert refused; cursor stack
  survives close (inventory or drop); sneak-click places block
  against furnace instead of opening.

## 5. Deferred, recorded not faked

Blast furnace / smoker blocks (machine kind-parameterised now,
blocks later), campfire cooking, hopper insert/extract,
comparator block, recipe book, anvil renaming (name field stored
now), minecart with furnace, village/igloo/ancient-city
generation, flame/smoke particles, lit crackle audio, lock tag,
food/copper/cactus/bucket item chains (recipe rows land with
their items), XP death-drop and enchanting consumers.

## 6. Owner questions

1. XP orbs in the furnace wave, or banked-not-paid as the named
   deferral? (Recommend: same wave — the furnace is the first XP
   source and the ledger is untestable end-to-end without payout;
   but it is a real second system: orb entity + level curve +
   HUD + save.)
2. Generic BE store now (dispenser/chest/command-text migrate)
   vs furnace-only store? (Recommend generic; furnace-only
   repeats the command-text HashMap mistake.)
3. `--` criteria: recommend held until machine + GUI + spill +
   save + XP payout all work; hopper/comparator/blast/smoker as
   named deferrals. Inert-cube-first explicitly not recommended.
4. Blast furnace + smoker in the same wave (kind parameter makes
   it cheap: 16 more states, 6 more tiles, 2 recipes) or furnace
   alone first? (Recommend furnace alone; verify the machine
   against one block before tripling the surface.)
5. Wiki constants accepted now vs Mojang data-generator pull for
   the full smelting/fuel tables before encoding? (XP milli
   values and fuel ticks above are Wiki-verified; the dump has no
   smelting table to cross-check.)
