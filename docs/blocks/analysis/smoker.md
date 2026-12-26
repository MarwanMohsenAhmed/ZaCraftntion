# smoker — deep analysis and exact-parity plan

Status: studied; absent entirely (no states, item, tiles, block
entity, GUI, or cooking code in `crates/` — `grep -rin smoker
crates/` is empty; only the BLOCK-LIST entry and cross-references in
other analyses). Java Edition is the target unless stated. Sources:
PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json`/`items.json`/
`recipes.json` (local `~/workspace/minecraft-data-ref/`, read
directly; note its `recipes.json` is crafting-only, smelting recipes
are not in the dump), Minecraft Wiki "Smoker" (read 2026-12-26),
`docs/blocks/analysis/furnace.md` (the shared machine spec — this
file pins smoker deltas and references it rather than duplicating
the tick semantics), and the current ZaCraftntion code cited inline.
No state/tile/item ids are claimed — allocation is the parent's
serialised job; this file states counts only (**8 states, 1 item,
5 tiles**).

## 0. Verdict in one paragraph

The smoker is the furnace machine with three parameter changes —
cook total **100 ticks** instead of 200, fuel burn consumed at
double rate (same items per fuel unit), and the recipe class filter
restricted to **food only** — plus a second identity the furnace
does not have: it is the **butcher's job-site block**. It must not
land as its own implementation: `furnace.md` already specifies the
machine kind-parameterised (`FurnaceKind::{Furnace, Blast, Smoker}`
with cook total + recipe-class filter) precisely so the three
cannot drift, and the smoker is a `kind` row in that design, not a
second machine. Everything that blocks the furnace blocks the
smoker identically — block-entity store, per-tick active-BE
ticking, smelting recipe table with class field, container GUI,
XP ledger/payout, spill-on-removal — and the smoker adds two gaps
of its own: **no food items exist at all** (no raw/cooked meat,
fish, potato, or kelp item in `zc-items`; the only kelp-adjacent
row is `zc:dried_kelp_block`, a fuel/storage cube), so even a
landed machine would have nothing legal to cook, and **no villager
profession/POI system** (the villager entity is a placeholder with
wander/flee AI, `crates/zc-entities/src/types.rs:41`), so the
job-site identity is homeless. Landing an inert smoker cube first
would fake parity twice over; the honest landing is inside the
furnace wave as a kind parameter, with food items in the same or
an earlier wave.

## 1. Minecraft spec

### 1.1 Identity and static properties

One block, 8 states: `facing` ∈ {north, south, west, east} ×
`lit` ∈ {false, true} (dump: 26.1 block 840, states 20754–20761,
default 20755; 1.21.11 block 838, states 20552–20559, default
20553 — identical shape; item 1356/1355, stack 64). No vertical
facing — placement facing is the horizontal direction **toward the
player** (opposite the player's look yaw), same as furnace.

| Property | Value | Source |
|---|---|---|
| Hardness / blast resistance | 3.5 / 3.5 | dump + Wiki |
| Tool | `mineable/pickaxe`, **any** pickaxe tier harvests (all seven in `harvestTools`, wooden and golden included); hand breaks slowly, drops contents + banked XP but not the block | dump + Wiki |
| Transparent / light | opaque, `filterLight` 15; emission **13 while `lit`**, 0 unlit; smoke particles from the top + crackle while lit | dump + Wiki |
| Collision / shape | full cube | dump |
| Map colour | 11 STONE (not wood, despite the wooden casing — clone trap vs the workstation/barrel rows) | Wiki |
| Sound | stone sound type; smoke/crackle ambient while lit | Wiki |
| Note-block instrument | bass drum | Wiki |
| Flammable | no; does not catch fire from lava (wooden casing does not make it flammable — second clone trap) | Wiki |
| Piston | **immovable in Java** (has a block entity); push reaction Block | Wiki |
| Redstone | opaque **conductor**; comparator reads container fullness (same 3-slot formula as furnace, `furnace.md` §1.6); redstone power does not start/stop it | Wiki |
| Renewable | yes, via crafting | Wiki |

Static-row consequences, identical to furnace: `ToolTag::Pickaxe`,
`tool_tier` = lowest tier (wood; golden is tier-wood in our model
and correctly harvests), `requires_correct_tool = true`,
`push = Block`, map 11, stone sound, lit states carry
`emission = 13` as per-state data. The mesher picks
front/front-on by `lit`, rotates the front to `facing`, side tile
on the other vertical faces, top tile on top, **bottom tile on the
bottom** (unlike furnace, whose top/bottom share `furnace_top` —
the smoker has a dedicated `smoker_bottom`, hence 5 tiles, not 4).

### 1.2 Obtaining

- Crafting (shaped 3×3, dump-verified in 26.1 `recipes.json`):
  furnace in the centre, one **log/stem/wood/hyphae** block in each
  of the four edge-centre cells (N/E/S/W), corners empty → 1
  smoker. The four wood blocks are the `#logs` tag: any species,
  log or wood form, stripped or not, **mixable** (the dump expands
  it to 44 concrete recipes — every log-form item in each slot,
  including crimson/warped stems and hyphae and bamboo block).
  Our count-based `Recipe` model expresses this as furnace ×1 +
  `any_of` log group ×4; the group must be the descriptor-driven
  `#logs` set. Two pins: (a) unlike charcoal smelting, bamboo
  block **is** a legal smoker ingredient (it is in `#logs` for
  crafting even though it never charcoals — do not reuse the
  charcoal exclusion here); (b) the recipe is unreachable until
  the furnace item exists, so smoker crafting is gated behind the
  furnace wave by construction.
- Generation: butcher houses in villages. Structure scope; none
  exists here.
- Mining with a pickaxe drops the smoker **and spills all three
  slots plus banked XP**; without a pickaxe the contents and XP
  still spill, the block is lost. Contents never stay inside the
  dropped item. Explosion spill/decay as furnace
  (`furnace.md` §1.2, same `[verify]` on block-item decay).

### 1.3 The machine (deltas from furnace)

Slots, block-entity fields, per-tick order, fuel-consumption
gating, cook-decay, GUI, automation sides, and the XP ledger are
**identical to the furnace** (`furnace.md` §1.3/§1.5–§1.7). The
only differences:

1. **Cook total 100 ticks** (5 s/item). A stack of 64 cooks in
   exactly 6,400 ticks of burn.
2. **Fuel burns at double rate**: burn durations are effectively
   halved in wall-clock ticks, so items-per-fuel is unchanged —
   one coal (1600) still cooks exactly 8 items, in 800 ticks.
   Implementation detail flagged in `furnace.md` §3 step 4:
   whether `BurnTime` is stored halved at consume time or
   decremented by 2 per tick is observable via the GUI flame
   gauge and save data `[verify against Java
   AbstractFurnaceBlockEntity before coding]`. Consequence pins:
   a stick (100 furnace-ticks = 50 smoker-ticks) alone can never
   finish a 100-tick cook — progress decays at double speed after
   burn-out, exactly as in the furnace; two sticks back-to-back
   can. A lava bucket cooks 100 items and leaves the empty bucket
   in the fuel slot, same remainder rule.
3. **Recipe class filter: food only.** The complete legal input
   set (all 0.35 XP except kelp; XP values from `furnace.md`
   §1.4): raw beef → steak, raw porkchop → cooked porkchop, raw
   chicken → cooked chicken, raw mutton → cooked mutton, raw
   rabbit → cooked rabbit, raw cod → cooked cod, raw salmon →
   cooked salmon, potato → baked potato (all 0.35), kelp → dried
   kelp (0.1). Negative pins, each a real trap:
   - **Chorus fruit is refused** (popped chorus fruit is
     inedible; it is furnace-only) — the filter is a recipe-class
     field, not "anything edible-adjacent".
   - Ores, raw metals, sand, cobblestone, logs, cactus, sea
     pickle, wet sponge: all refused, and — critically — **fuel
     is not consumed** while an illegal input sits in the slot
     (the furnace's no-recipe-no-fuel-consumption rule), so a
     smoker full of cobblestone and coal idles forever without
     eating the coal. A naive "cook anything at double speed"
     implementation fails both halves of this.
   - Already-cooked food is not an input (no recipe), same idle
     behaviour.
   - Dried kelp (the item) is a smoker *output*, not an input,
     and is not fuel either (negative pin already in
     `furnace.md` §1.6); the dried kelp *block* is fuel (4000)
     and is not cookable.

### 1.4 Job-site identity

The smoker is the butcher villager's job-site block: an unclaimed
smoker within range of an unemployed adult villager lets it claim
the butcher profession; breaking/moving the smoker unassigns it
(with the usual traded-villager lock-in rules). This needs a POI
(point-of-interest) registry, villager profession state, claim/
release on block place/break, and the trade tables — none of
which exist (`zc-entities` villager is a wander/flee placeholder,
trading explicitly deferred). Recorded as a named deferral; the
block row must carry whatever job-site tag the POI design chooses
when it lands, and placement/break hooks must not be designed in a
way that excludes POI notification (the immediate neighbour-update
seam is the natural carrier).

### 1.5 Assets

Five Faithful tiles verified present in both sparse clones
(`~/workspace/faithful-ref/f32|f64/assets/minecraft/textures/block/`):
`smoker_front`, `smoker_front_on`, `smoker_side`, `smoker_top`,
`smoker_bottom`. `smoker_front_on` is an **animated strip**
(32×96 in f32, 64×192 in f64 — 3 frames, `frametime: 4`,
`interpolate: false` per its `.mcmeta`); per the standing rule it
is cropped to the first frame until animated tiles land. None of
the five is bundled in either pack yet. Allocation: 8 states /
1 item / 5 tiles.

## 2. Current ZaCraftntion state (gap analysis)

Nothing smoker-specific exists, and — unlike most absent blocks —
there is also nothing to clone honestly: the nearest landed rows,
the workstation cubes (`zc:cartography_table`, `zc:barrel`, …
`opaque_cube(2.5, ToolTag::Axe)`, `crates/zc-registry/src/builtin.rs:3047-3051`),
are wrong on hardness (2.5 vs 3.5), tool (axe vs pickaxe gate),
map colour, flammability, facing/lit states, and identity. The
binding constraints are the furnace's, inherited whole:

| # | Gap | Severity |
|---|---|---|
| 1 | No block-entity store in `zc-world` (3 slots/timers/ledger/name); no save section; replay hash ignores it — shared with furnace/dispenser/chest (`furnace.md` §2 #1) | Blocker |
| 2 | No per-tick active-BE ticking; scheduled queue is one-shot deduped, random tick is sampled — neither runs a 100-tick cook (`furnace.md` §2 #2) | Blocker |
| 3 | No smelting recipe table, no recipe classes, no XP-milli data; the `Food` class field must exist from the first table version or the smoker filter has nothing to read (`furnace.md` §2 #3, §1.4) | Blocker |
| 4 | **No food items at all**: no raw/cooked beef, porkchop, chicken, mutton, rabbit, cod, salmon, potato, baked potato, kelp, or dried kelp item in `zc-items` (only `zc:dried_kelp_block`); no hunger/eating system for the outputs to feed. A landed smoker would cook nothing | Blocker (smoker-specific) |
| 5 | No container GUI / cursor stack / shift-click transfers; `zc-ui` is registry-only (`furnace.md` §2 #4) | Blocker |
| 6 | No XP system: orb entity, player level/progress, HUD, save fields — ledger can bank, payout cannot (`furnace.md` §2 #5) | High |
| 7 | No spill-on-removal centralisation (mine/explosion/creative/setblock/piston-refused) (`furnace.md` §2 #6) | High |
| 8 | No furnace block/item — the crafting recipe's centre ingredient does not exist, so the smoker is uncraftable even as an inert cube | High |
| 9 | No villager profession/POI system — butcher job-site identity homeless (§1.4) | Deferred (named) |
| 10 | Placement facing (yaw-opposite, horizontal only) + lit-state sync with relight/remesh; meshing front rotation; 5 Faithful tiles unbundled, `front_on` strip needs first-frame crop | Medium |
| 11 | Fuel data holes inherited: stick 100, wooden tools 200, no remainder field for lava bucket (`furnace.md` §2 #7) | Medium |
| 12 | Smoke particles + crackle audio while lit: no particle/audio systems | Deferred (cosmetic) |

What already fits is also inherited: mining formula/tier model
reproduce the breaking table at hardness 3.5; `ItemDef.fuel_ticks`
exists with mostly-correct values; per-state emission makes lit
light data; `PushReaction::Block` exists; tagged-section save
format takes a BE section additively; the `#logs` descriptor set
exists for the crafting group (with the bamboo asymmetry in
§1.2 to respect).

## 3. Architecture plan (dependency order)

The smoker adds no new architecture; it rides the furnace plan
(`furnace.md` §3 steps 1–8) as a parameter. Smoker-specific
obligations on that plan:

1. **Machine kind parameter from day one.** `FurnaceKind::Smoker`
   = cook total 100 + `SmeltClass::Food` filter + double-rate
   fuel burn, in the pure machine step in `zc-items`. Do not land
   a furnace-only machine and retrofit the filter — that is how
   the three variants drift (`furnace.md` §1.3).
2. **Recipe table carries the class field and the food rows**
   (9 rows, §1.3) with XP-milli (350 ×8, kelp 100) and stable
   recipe keys, even if the food items land in a later wave —
   the guard test (every ingredient/result key resolves) then
   forces the items to exist before the rows activate, which is
   the correct ordering pressure. Chorus fruit row is class
   `Other`, never `Food` (negative pin).
3. **Food items wave** (prerequisite for a non-dead smoker):
   9 raw inputs + 9 cooked outputs as `zc-items` rows; hunger/
   saturation values recorded on the item defs for the food
   system, eating itself is that system's scope. Kelp item also
   unblocks dried-kelp-block crafting (9 dried kelp → block) and
   the kelp column block's loot.
4. **Static row + meshing + recipe.** 8 states (facing × lit,
   default unlit), item, props arm (§1.1: 3.5/3.5, pickaxe gate
   any tier, map 11, stone sound, non-flammable, push Block),
   placement yaw-opposite in sim interaction (horizontal only —
   do not clone the piston/command-block look-vector arm),
   creative inventory shows exactly 1 entry (lit variants
   hidden), 5 Faithful tiles both packs with `front_on` cropped
   to frame 1, `tile_for_face` front rotation + dedicated bottom
   tile, crafting recipe furnace ×1 + `#logs` `any_of` ×4
   (bamboo block legal, §1.2).
5. **Job-site tag deferred with POI design** (§1.4); placement/
   break paths keep a notification hook available.

## 4. Exact tests to pin

- Machine (smoker kind): coal + 8 raw beef → 8 steak in exactly
  800 ticks, burn ends at 0, ledger 8× beef recipe; coal + 1
  potato → baked potato at tick 100, stays lit until tick 800,
  no second fuel consumed with empty input; stick + 1 raw cod →
  never completes, cook decays 50→0 at 2/tick after burn-out;
  two sticks → completes; output full (64 steak) + input + coal
  → coal **not** consumed; output wrong-item → same.
- Filter: cobblestone / raw iron / sand / log / chorus fruit /
  steak (already cooked) in input + coal in fuel → nothing
  cooks, **coal not consumed**, `lit` stays false, indefinitely.
  Kelp → dried kelp cooks; dried kelp item in input → refused;
  dried kelp block in fuel → burns 2000 smoker-ticks (20 items).
- Fuel: lava bucket → 100 items, empty bucket remains in fuel
  slot; flame-gauge fraction matches the stored-burn convention
  chosen in §1.3 `[verify]`.
- XP ledger: 64 steak batch take → 22 points + 40% roll
  (0.35 × 64 = 22.4, seeded RNG both branches); 10 dried kelp
  taken one at a time → independent 10% rolls; hopper-style
  extraction leaves ledger banked; break with banked ledger
  spawns orbs floor+fraction.
- Spill/state/placement: mine with pickaxe → smoker item + 3
  slots + XP; mine by hand → slots + XP, no smoker; piston push
  line refuses; look north → facing south, steep look down still
  horizontal; lit flips exactly when burn starts/ends, emission
  13 lit / 0 unlit verified by light query in front cell;
  creative entries +1.
- Recipe/data guards: crafting furnace + 4 mixed logs (oak log,
  stripped spruce wood, crimson stem, bamboo block) → smoker;
  3 logs refuses; planks refuse (not `#logs`); every food recipe
  ingredient/result key resolves via `item_by_key`; chorus fruit
  recipe class ≠ Food.
- Save/replay: mid-cook (burn 400, cook 37, ledger non-empty)
  round-trips and finishes on schedule; replay hash changes when
  contents/timers change.

## 5. Deferred, recorded not faked

Butcher profession/POI/trades, village butcher-house generation,
campfire cooking (the other food cooker — 600 ticks, no fuel,
4 slots; separate analysis), hopper insert/extract sides,
comparator block, recipe book, anvil renaming (name field stored
now), hunger/eating consumers of the cooked outputs, smoke
particles, lit crackle audio, animated `front_on` frames,
lock tag.

## 6. Owner questions

1. Smoker (and blast furnace) inside the furnace wave as kind
   parameters, or furnace first and variants after? (Recommend:
   same wave — the kind parameter is nearly free once the machine
   exists, and landing furnace-only invites the drift
   `furnace.md` warns about. The food-items prerequisite is the
   only real added cost.)
2. Food items + hunger values in the smoker wave, or items-only
   with eating deferred? (Recommend items + recorded hunger data,
   eating with the food system; a smoker that cooks food nobody
   can eat is still honest, a smoker that cooks nothing is not.)
3. `--` criteria: recommend held until machine + filter pins +
   GUI + spill + save + XP payout work end-to-end with real food
   items; butcher job-site, hopper/comparator, particles as named
   deferrals. Inert-cube-first explicitly not recommended.
