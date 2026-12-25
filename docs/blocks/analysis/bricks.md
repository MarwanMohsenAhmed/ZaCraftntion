# bricks — deep analysis and exact-parity plan

Block: `minecraft:bricks` → ZaCraftntion `zc:bricks`, state **645**,
tile **183** (single tile, all faces).
Analysed at HEAD `eb86a86` (registry 650 states, tiles 188/256).
Sources: PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps
(read directly: block row, item rows, recipes), Minecraft Wiki
`Bricks` infobox (map colour, sound, instrument, generation),
wave-23 report `docs/blocks/reports/wave-23-metal-bookshelf.md`.
Conflict order: official > structured dump > Wiki. The dump has
no map colours or sound types, so those are Wiki-sourced.

## 0. Verdict in one paragraph

The def row, tile, item, and recipe count are right — single
state, hardness 2.0, opaque, Faithful tile in both packs,
stack-64 self-drop item, 4 brick → 1 bricks — **but the props
arm does not exist**. `zc:bricks` appears exactly once in
`builtin.rs` (the `opaque_cube` def at line 2178); there is no
arm in `apply_minecraft_props`, so the block runs on
`BlockProps::DEFAULT`: **blast resistance 0.0 instead of 6.0**
(any explosion that touches it destroys it), **map colour 0
NONE instead of 28 COLOR_RED**, and **no harvest gate** — bare
hand breaks it in 60 ticks and it drops itself, where Minecraft
takes 200 ticks by hand and drops nothing (any pickaxe
required, no tier beyond pickaxe-ness). Sound is `Stone` only
because that is the default, not because anyone set it. This is
not bricks-only: **all seven wave-23 cubes (643–649) have no
props arm** — each key occurs once in `builtin.rs` — so the
tiers and blast/map values the wave-23 report claims ("tiers
iron/stone/iron", deepslate diamond drop) are not in the tree;
the landing commit `91af032` diff adds defs/consts/items/tiles
but no props arms. The likely mechanism (inferred, not proven)
is the same-night flower-audit region replace deleting arms
that had been inserted between the flower arms and the oak-log
anchor. Second live bug: the recipe is `needs_table: true`
although the dump pattern is 2×2, inventory-legal — the
sandstone over-gate recurring. And the survival chain is open
at the source: `zc:brick` is a material item with **no producer**
(no clay block, no clay ball, no furnace/smelting), so bricks
are creative-fed despite the recipe existing. Fix order: restore
the seven props arms with pin tests (XS–S, one commit), recipe
gate (XS), then clay + furnace as the source system. `--` after
arms + gate + pins at family criteria; slab/stairs/wall,
stonecutter, and structures as recorded deferrals, clay/furnace
as the named source deferral (owner call whether that blocks
`--`).

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified (26.1, identical in 1.21.11): block id 176,
single state (state 2340, no properties), item id 305,
hardness **2.0**, blast resistance **6.0**, filterLight **15**
(fully opaque), emitLight 0, stack 64, bounding box full
block, material `mineable/pickaxe`, drops itself (item 305).
Harvest tools are all seven pickaxes (wooden through netherite
incl. copper and golden) — the gate is pickaxe-vs-not, with
**no minimum tier**: a wooden pickaxe harvests it, bare hands
and wrong tools break it slowly and drop nothing.

Wiki infobox: renewable yes, stackable 64, luminous no,
transparent no, flammable no, does not catch fire from lava,
**map colour 28 COLOR_RED** (rgb 153,51,51), sound type stone
(`block.stone.*`), note-block instrument **bass drum**.
Note the trap the wave-23 batch spec fell into: it carried
map **45**, which is the pre-1.13 numeric block id of bricks
(`brick_block`, 45), not a map colour. Map colours are a
separate small enum; 45 is not COLOR_RED and would have been
wrong even if the arm had landed. Same underivable-constant
class as `map_wood` and lapis 32 — the value must come from
the Wiki/Mojang table, never from an id or a dye colour.

Identity facts a clone gets wrong:

1. **Pickaxe-required, any tier.** Hardness 2.0 with blast 6.0
   is the stone/cobblestone class. Hand = 200 ticks, no drop.
   Golden pickaxe harvests (tier-wood in our table) — the
   anti-clone pin against lapis/gold-block stone/iron gates.
2. **One tile on all six faces**, including top and bottom —
   unlike sandstone/bookshelf there is no top/bottom split.
   Ours already does this (single `BRICKS` tile arm).
3. **No uncrafting.** Mining drops the block, never 4 brick
   items; there is no bricks → brick recipe. Do not add one
   for symmetry with the 9↔block metal recipes landed the
   same night — bricks is not a storage block.
4. **Brick item ≠ bricks block in consumers.** Flower pot
   (3 brick items, V pattern) and decorated pot (4 brick
   items/sherds, diamond) consume the *item*; slab/stairs/wall
   crafting and the stonecutter consume the *block*. Wiring
   either side to the other key is the classic clone error.
5. **Not gravity, not flammable, friction 0.6** — plain stone
   class. Correct by default in ours; pin blast/map/gate,
   which are not.

### 1.2 Breaking

Correct tool: any pickaxe. Break ticks (20 TPS, hardness 2.0,
factor 30 harvestable / 100 not):

| Tool | Speed | Ticks | Drop |
|---|---:|---:|---|
| Hand / wrong tool | 1 | 200 | none |
| Wooden pickaxe | 2 | 30 | itself |
| Stone pickaxe | 4 | 15 | itself |
| Iron pickaxe | 6 | 10 | itself |
| Diamond pickaxe | 8 | 8 | itself |
| Golden pickaxe | 12 | 5 | itself |

Silk Touch and Fortune are both no-ops (self-drop is already
the loot; no counted roll). Explosion: blast 6.0, same class
as stone/cobblestone — survives at distance, destroyed near
the centre; drop decay 1/power is the shared explosion
deferral. Piston push reaction normal; full-cube spawn
surface, sight-opaque, redstone conductor by the generic
opaque-cube rule.

### 1.3 Recipes and uses

Dump-verified crafting: **2×2 brick items → 1 bricks**
(`inShape [[1026,1026],[1026,1026]] → {305, count 1}`; brick
item id 1026, stack 64). The pattern fits the 2×2 inventory
grid — **no crafting table required** in Minecraft. The count
model expresses it exactly (`ingredients: [("zc:brick", 4)]`,
count 1); only the `needs_table` flag is wrong in ours (§2).

The brick item's producer is smelting: **1 clay ball →
1 brick item**, furnace only (blast furnace rejects it),
200 ticks, 0.3 XP [Wiki; smelting is not in the minecraft-data
recipes dump, verify XP against Mojang recipe data when the
furnace wave scopes its table]. Clay balls come from breaking
a clay block (4 balls, any tool, shovel fastest; Silk Touch
gives the block). Smelting the clay *block* gives terracotta,
not bricks — the input key distinction must survive into the
smelting table. One clay block therefore feeds exactly one
bricks block (4 balls → 4 brick → 1 bricks); that 1:1 chain
is the balance identity of the block.

Downstream consumers, all absent systems here:

- Crafting: brick slab 3 bricks → 6 (dump-verified
  `[[305,305,305]] → 6`), brick stairs 6 → 4, brick wall
  6 → 6 — all wait on connection-shape geometry
  (BLOCK-LIST: brick_stairs 389, brick_slab 635,
  brick_wall 843).
- Stonecutter: 1 bricks → 2 slabs / 1 stairs / 1 wall. The
  stairs rate is the efficient route players actually use;
  do not fake it as a crafting row.
- Flower pot: 3 brick *items* → 1 pot. Decorated pot:
  4 brick items/sherds. Both are block-entity-lite consumers.
- Mason villager (novice) sells 10 bricks per emerald (Java)
  and buys clay balls — the renewability path; trading absent.
- Archaeology: brick items brush out of suspicious sand
  (desert well) and suspicious gravel (trail ruins); brush +
  suspicious loot absent.

No fuel, no compost, no smelting output from bricks itself.

### 1.4 Generation and natural source

Bricks generate in trail ruins (the main natural source),
rarely in warm ocean ruins, and in plains-village armorer
houses [Wiki]. No structure system exists here, and the
crafting source is also open (no clay, no furnace), so today
bricks are **creative/`/give`-only** — the recipe row exists
but its ingredient has no survival producer. That makes
bricks unlike cut sandstone (chain closed) and like lapis
block (creative-fed): the row can be exact while the loop is
open, and the report must say so rather than implying the
recipe closes it.

## 2. Current ZaCraftntion behaviour

Landed wave 23 (`91af032`), state 645:

- Registry: `opaque_cube("zc:bricks", 2.0, ToolTag::Pickaxe)`
  (`builtin.rs:2178`), const `BRICKS = 645`
  (`builtin.rs:285`). Hardness, opacity 15, full-cube shape,
  collision, face occlusion all exact.
- **Props arm: missing.** `apply_minecraft_props`
  (`builtin.rs:2263`) has no `"zc:bricks"` arm — grep finds
  the key once in the file. The block therefore keeps
  `BlockProps::DEFAULT` (`zc-registry/src/lib.rs:290-306`)
  plus the two shape-derived defaults the function sets for
  every block (sight_opaque, spawn_surface) and the base-key
  drop default. Live consequences:
  - `blast_resistance = 0.0` (MC 6.0): TNT/creeper destroys
    bricks at any range the explosion reaches — it is
    currently weaker than dirt (0.5) against explosions
    while looking like a stone-class building block.
  - `map_color = 0` NONE (MC 28 COLOR_RED): invisible/wrong
    on any future map; also not the 45 the batch spec
    intended, which was itself wrong (§1.1).
  - `requires_correct_tool = false`, `tool_tier = None`:
    `can_harvest` returns true for everyone
    (`zc-items/src/lib.rs:548-551`), so hand breaks in
    ⌈2.0×30⌉ = **60 ticks and drops the block**
    (MC: 200, nothing); axe/shovel/hoe likewise harvest.
    Pickaxe timings are accidentally correct (30/15/10/8/5)
    because the harvestable factor applies.
  - `sound = Stone` — correct value, wrong provenance: it
    is the struct default. Any future default change
    silently re-sounds bricks; the restored arm must set it
    explicitly.
  - Drop defaults to base key `zc:bricks` — correct
    self-drop once the gate exists.
- **Family-wide, not bricks-only.** The other six wave-23
  cubes have the same hole: `gold_block` (643), `iron_block`
  (644), `bookshelf` (646), `mossy_cobblestone` (647),
  `diamond_block` (648), `deepslate_diamond_ore` (649) each
  occur once in `builtin.rs`. So gold/diamond blocks are
  hand-harvestable with blast 0 and map 0 (report claims
  iron tier), and deepslate diamond ore drops *itself*
  (base-key default; its item row exists) instead of a
  diamond. Bookshelf is partially saved by its loot arm in
  zc-items (3 books, `lib.rs:608`), but its blast/map are
  still defaults. The wave-23 report's tier/blast claims
  describe the intended batch spec, not the tree — same
  disclosure class as the wave-12 fuel overstatement.
  Root cause is process, not data: the cube script inserts
  arms before an anchor line, a later same-night region
  replace can delete them, and nothing asserts that a
  landed cube has a props arm. The key-resolution guard
  covers items/recipes, not props coverage.
- Meshing: `builtin::BRICKS => BRICKS` tile 183 all faces
  (`tiles.rs:727`) — exact single-tile model. Faithful
  `bricks.png` bundled in both packs, pack.toml +
  TILE_NAMES registered.
- Item: `block_item("zc:bricks", BRICKS)`
  (`zc-items/src/lib.rs:405`), stack 64, fuel 0 — exact.
  `material("zc:brick")` exists (`lib.rs:413`) with no
  producer and no other consumer.
- Recipe: 4 brick → 1 bricks, **`needs_table: true`**
  (`zc-items/src/lib.rs:1052-1057`) — over-gated vs the
  2×2 pattern, identical bug to sandstone/cut (fixed there,
  recurred here because the recipe was hand-added after).
  In `craft_first`, table recipes are skipped with no table
  in reach, so the one craft bricks has refuses away from
  a table. Flipping to `false` is safe: no competing recipe
  consumes brick items, so one-key priority does not shift.
- Source chain absent: no `zc:clay`, no `zc:clay_ball`, no
  furnace/smelting system, no clay generation in terrain
  (grep: zero hits in crates). `zc:brick` is obtainable
  only via `/give`/creative.
- Zero tests name bricks (or any wave-23 cube) — how a
  missing props arm shipped under green fmt/clippy/tests:
  defaults are valid values, so nothing fails; only a
  per-block pin (blast/map/gate) catches this class.

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | Props arm missing: blast 0 vs 6, map 0 vs 28, no harvest gate (hand 60+drop vs MC 200/none) | **Live bug, S** | zc-registry props arms |
| 2 | Same missing arm on all wave-23 cubes 643–649 (tiers/blast/map/drop claims not in tree; deepslate diamond drops itself) | **Live bug, S** | zc-registry, one restore commit |
| 3 | Recipe `needs_table: true` vs inventory-legal 2×2 | **Live bug, XS** | zc-items RECIPES |
| 4 | No survival source: clay block/ball + furnace smelting absent, `zc:brick` producerless | System absent | furnace wave + clay cube/terrain |
| 5 | No props-coverage guard: a cube can land with DEFAULT props and green tests | Process, S | registry test (allowlist of intentional-default blocks) |
| 6 | Brick slab/stairs/wall absent (connection geometry) | System absent | shape-geometry wave |
| 7 | Stonecutter absent (1→2 slab / 1 stairs / 1 wall) | System absent | block-entity-lite/UI wave |
| 8 | Flower/decorated pot absent (brick-item consumers) | System absent | block-entity-lite wave |
| 9 | Trail ruins / ocean ruins / village generation absent | Structures absent | zc-structures |
| 10 | Note instrument field absent (bass drum) | Data field | props schema + audio |
| 11 | Mason trades, archaeology brick source absent | Systems absent | trading / brush waves |
| 12 | Zero tests name the block | Test hole | pin list §4 |
| 13 | Explosion drop decay 1/power | Shared deferral | explosion parity |

## 4. Exact-parity plan

1. **Restore props arms (one commit, all seven wave-23
   cubes).** For bricks:
   `blast_resistance = 6.0; map_color = 28; sound = Stone;
   tool_tier = Wood; requires_correct_tool = true;`
   (wood tier = any pickaxe, matching the dump's seven-tool
   set; golden passes). Siblings in the same commit with
   their spec values — but re-verify each map colour against
   Wiki first: the batch spec's bricks 45 was a legacy id,
   so its other values (gold 30, iron 6, bookshelf 13,
   mossy 11, diamond 28) are untrusted until checked
   (diamond_block 28 would collide with bricks COLOR_RED —
   suspicious on its face). Deepslate diamond ore also
   needs `drop = Some("zc:diamond")` + iron tier.
2. **Recipe gate.** `needs_table: false` on bricks. Assert:
   craft 4 brick → 1 bricks with `table_in_reach = false`;
   3 brick refuses; bricks block does not substitute for
   brick items (item/block key negative).
3. **Props-coverage guard.** Registry test: every builtin
   def whose key is a plain cube must either have non-default
   blast/map or be on an explicit intentional-default
   allowlist. This is the class fix — anchor-inserted arms
   plus region replaces will recur; the guard makes a
   deleted arm a red test instead of a silent default.
   (Cube-script gate field from the cut_sandstone plan is
   complementary, not a substitute.)
4. **Pin tests** (the anti-clone set):
   - `break_ticks(bricks, None) == 200`, loot empty by hand;
     wooden pickaxe 30 + self-drop; golden pickaxe 5 + drop
     (any-tier gate — distinguishes from lapis stone gate
     and gold-block iron gate); axe 200/no-drop.
   - `blast_resistance == 6.0`, `map_color == 28` (not 0,
     not 45), hardness 2.0, sound Stone set by arm.
   - Tile: all six faces == BRICKS (183) — catches a
     sandstone-style top/bottom split clone.
   - Recipe: 4 brick → exactly 1 bricks, no table; no
     bricks → brick uncraft recipe exists.
   - Explosion: bricks at TNT range where blast 6 survives
     but blast 0 does not (regression for gap 1's worst
     symptom).
5. **Source chain (separate waves, dependency order):**
   clay cube (0.6, shovel, drops 4 clay balls, map 14
   [verify]) + clay-ball item + river/lakebed generation;
   furnace/smelting table with clay_ball → brick (200t,
   0.3 XP [verify]) and the clay-block → terracotta
   negative pinned. Until then bricks stay creative-fed
   and reports must say so.
6. Deferrals recorded, not faked: slab/stairs/wall,
   stonecutter, pots, structures, mason/archaeology,
   instrument, explosion decay. No 1→1 "crafting" stonecutter
   rows, no bricks→brick uncraft.

## 5. Owner questions

1. `--` after gaps 1+3+pin tests at family criteria
   (recommended, with clay/furnace as named source
   deferral), or hold `--` until the survival chain closes?
   Bricks is the lapis-block case (exact row, open loop),
   not the cut-sandstone case — decide once for both.
2. Props-coverage guard now (recommended — third silent-
   default incident class after missing item rows and the
   pack-manifest substring bug) vs per-wave manual grep?
3. Restore all seven wave-23 arms in one commit with
   Wiki-re-verified map colours (recommended) vs bricks
   only and siblings in their own analyses?
4. Accept Wiki map 28 / bass drum pending a Mojang
   data-generator pull, consistent with prior waves?

## 6. Uncertainty

Map colour 28 COLOR_RED, stone sound, and bass-drum
instrument are Wiki-sourced (dump has none of them); map 28
is corroborated by the infobox swatch rgb(153,51,51) and is
uncontroversial. The claim that the arms were deleted by a
same-night region replace is **inferred** from the landing
commit diff (defs present, arms absent, report claiming the
values) — the observable fact is only that the arms are not
in the tree at HEAD and were not in `91af032`. Smelting XP
0.3 and clay map colour are flagged [verify] for their own
waves. Generation locations (trail ruins main, ocean ruins
rare, village armorer) are Wiki-standard; exact structure
palettes wait for zc-structures scoping. Mason price
(10 bricks/emerald, Java novice) is Wiki-sourced and
irrelevant until trading exists.
