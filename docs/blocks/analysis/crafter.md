# crafter — deep analysis

## Headline

Absent entirely (zero `crafter` hits in `crates/`; BLOCK-LIST line
unmarked), and it is the most system-dense block in the game relative
to its size: a **9-slot container block entity that runs the full
3×3 crafting-recipe matcher on a redstone rising edge and ejects the
result out of its front face**. Dump-verified identical shape in
26.1 (block 1156, states 29609–29656, item 1104) and 1.21.11
(block 1154, states 29407–29454, item 1103): **48 states** =
`crafting` × `orientation` (12 values) × `triggered`, hardness 1.5 /
blast 3.5, material `incorrect_for_wooden_tool` (stone-tier pickaxe
harvest gate), opaque (`filterLight` 15), emission 0, stack 64,
self-drop. Allocation: **48 states / 1 item / 14 Faithful tiles**
(all verified single-frame in f32+f64 clones, none bundled; atlas
454/1024 has room).

Every substrate it needs is missing at once: no block-entity store,
no container GUI, no shaped-recipe matcher (our `Recipe` is
count-only), no hopper/dropper/comparator, no analog redstone, no
immediate neighbour-update seam, and no 12-value orientation
placement. It cannot land honestly before the container wave *and*
the crafting-grid wave; an inert cube would be the barrel fake class
with extra steps. Its own recipe is also unresolvable today: the
dropper ingredient does not exist.

## Minecraft spec

- **Identity:** automated crafting. Holds a persistent 3×3 grid
  (block entity: 9 item stacks + 9 disabled-slot flags). On a
  redstone **rising edge** it waits **4 game ticks**, then attempts
  one craft: if the grid matches a recipe, one item is consumed from
  each occupied slot and the result is ejected from the **front
  face** — into a container directly in front if one accepts it,
  otherwise as a dropped item entity with dropper-like velocity.
  Holding power on does **not** repeat; the signal must fall and rise
  again. Max rate 5 crafts/second.
- **Failed craft:** no matching recipe ⇒ nothing consumed, fail
  sound, `crafting` state animation still plays `[verify]`. Safe to
  drive with a free-running clock; it idles until fed correctly.
- **Disabled slots (the identity feature):** clicking an *empty*
  slot in the GUI toggles it disabled (dark cross). A disabled slot
  refuses all insertion (hand, hopper, dropper, upstream crafter)
  and counts as **empty** for recipe matching. This is the only
  shape control automation has, since inserters cannot choose slots.
  Disabled flags persist in the BE, survive emptying, and are part
  of the comparator reading (below).
- **Insertion algorithm (hoppers/droppers/crafters feeding it):**
  incoming items go to the enabled slot holding the **fewest items**
  (empty = 0 wins), ties broken in reading order (left-to-right,
  top-to-bottom). Feed 64 ingots into an all-enabled crafter and
  they distribute round-robin until all nine slots are equal — which
  is exactly why unused slots must be disabled for shaped recipes.
  Extraction by hopper below pulls from slots in order `[verify
  exact extract order]`.
- **Comparator output:** strength = number of slots that are
  **occupied OR disabled**, 0–9. Stack size is irrelevant (1 item
  reads the same as 64). Disable the 5 slots a 4-slot recipe doesn't
  use and a reading of 9 means "fully loaded, fire now" — the
  canonical self-triggering loop. Note the trap: with stacks loaded
  the reading stays 9 after crafting, so the loop needs edge
  detection (observer/copper bulb), not level.
- **Orientation:** 12 values = front facing (6) × "top" direction
  (the remaining axis, 4 for horizontal fronts, 4 compass for
  up/down fronts: `down_east`, `up_north`, `west_up`, …). Front =
  output face; top = where the grid texture's top edge points.
  Placement derives both from player look direction like a
  dispenser/dropper but with the extra roll degree of freedom.
  `crafting=true` and `triggered=true` swap in the animated-look
  tile variants (east/west/south/top have `_crafting` and/or
  `_triggered` art; north has `_crafting` only — 14 tiles total).
- **Redstone input:** any side; **no quasi-connectivity** in Java
  (explicitly exempt, unlike dispenser/dropper/piston — pinned
  negative). `triggered` mirrors "currently powered" for the
  texture; `crafting` is true during the 4-tick craft window
  `[verify exact window]`.
- **Recipe matching:** the full crafting-table rule set — shaped
  patterns with mirroring where allowed, shapeless, tag ingredients,
  item remainders (milk bucket → empty bucket stays in grid
  `[verify remainder ejection vs retention]`), special recipes
  (tool repair, banner duplication, map cloning, firework rockets…)
  all work. One craft per pulse regardless of stack sizes.
- **Own recipe:** 5 iron ingots (top row + middle flanks) +
  crafting table (centre) + dropper (bottom centre) + **2 redstone
  dust** (bottom corners) → 1. Needs a 3×3 grid.
- **Block data:** full cube collision = outline, opaque, conductor
  (full opaque cube), push reaction Normal, map colour
  `[verify — likely stone/metal class]`, note-block instrument
  `[verify]`, not flammable, not fuel. Contents spill on break
  (container rules); disabled flags are lost (not stored in item).
- **Generation:** trial chambers (some supply/trial rooms)
  `[verify]`. Not a villager job-site block.

## Current state in ZaCraftntion

Nothing. No states, item, tiles, or behaviour; `grep -ri crafter
crates/` is empty. The ingredients partially exist: iron ingot item,
crafting table block/item, redstone dust — but **no dropper** (block
or item), so even the recipe cannot resolve. The crafting system it
would automate is the count-only `Recipe` struct
(`crates/zc-items/src/lib.rs:1075`: result, count, ingredient counts,
`any_of` groups, `needs_table`) driven by the viewer's one-key
`craft_first` — there is no grid, no shaped patterns, no remainders,
no special recipes (see `crafting_table.md`).

## Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Block row | 48 states, 1.5/3.5, stone-tier gate | absent | S |
| Orientation | 12-value facing×roll, look-derived | no placement context; piston facing known inverted | L |
| Container BE | 9 stacks + 9 disabled flags, spill, save | no BE store at all | XL (shared) |
| GUI | grid + slot toggle | no container screens; use-on-block seam absent | L (shared) |
| Recipe matcher | shaped/shapeless/tags/remainders/special | count-only `Recipe`, auto-pick `craft_first` | XL (shared) |
| Trigger | rising edge, 4-tick delay, no quasi-connectivity | schedule-only neighbour updates, delay hard-coded 1 | L (shared) |
| Ejection | front container insert or item entity | no container insert path; item drops exist | M |
| Insertion rule | fewest-items slot, reading-order ties | no hopper/dropper to insert with | L (shared) |
| Comparator | occupied+disabled count 0–9 | no comparator, no analog emission | L (shared) |
| Tiles | 14 state-dependent, orientation-rotated | one tile per face, no UV rotation | M |
| Own recipe | 5 iron + table + dropper + 2 dust | dropper absent | S (blocked) |

## Top gaps

1. **Two XL substrates stack here.** The crafter is the intersection
   of the container wave (BE store, GUI, spill, save section —
   shared with chest/dispenser/dropper/hopper/furnace) and the
   crafting-grid wave (shaped matcher, remainders, special recipes —
   shared with crafting table). Neither exists; the crafter is
   downstream of both and should be scheduled as their integration
   test, not as its own early wave. Landing it before the matcher
   means automating `craft_first`'s auto-pick, which inverts the
   block's contract (the grid shape *is* the program).
2. **No rising-edge trigger channel.** `neighbor_changed` is
   schedule-only with `REDSTONE_TICK_DELAY = 1` for all redstone;
   the crafter needs edge detection (powered bit in state:
   `triggered`), a 4-tick self-schedule that neighbour changes must
   not extend or cancel, and the pinned **no-quasi-connectivity**
   negative (a generic dispenser-clone arm would get this wrong).
   Same seam family as button pulse / repeater delay / copper-bulb
   toggle — build once, parameterised by delay and edge-vs-level.
3. **Disabled-slot + insertion semantics are the identity, and both
   are unrepresentable.** Disabled flags need BE storage + GUI
   toggle + insertion refusal; the fewest-items insertion rule needs
   an insert-into-container executor at the composition root
   (behaviour can't see `zc-items`). Without the insertion rule,
   hopper-fed crafters jam exactly as they do in Minecraft when
   slots aren't disabled — but for the wrong reason, and no player
   workaround exists.
4. **Analog comparator output 0–9** joins target/daylight/sculk/
   trapped-chest on the missing analog-emission seam, with the
   twist that the value derives from BE contents (occupied +
   disabled), so it also needs content-change wake-up of adjacent
   comparators. No comparator block exists to read it anyway.
5. **Orientation + tile rotation.** 12 orientations ×
   crafting/triggered tile variants = the mesher must select among
   14 tiles by state *and* rotate UVs per roll; today it is one tile
   per face with no rotation (glazed-terracotta/log-axis class).
   Interim single-orientation row would mislead about output
   direction — the arrow/front is functional UI, like the
   comparator's.

## Plan (dependency-ordered)

1. Container substrate: BE store + save section + spill
   centralisation + container GUI + use-on-block seam (chest wave).
2. Crafting matcher: shaped patterns, tags, remainders, special
   recipes as a pure function `match_grid([Option<Stack>; 9]) ->
   Option<(result, remainders)>` in `zc-items`, shared by table GUI
   and crafter (crafting-table wave).
3. Edge-trigger seam: per-block delay + rising-edge semantics in
   `zc-behavior` (button/repeater/bulb/crafter family), immediate
   neighbour updates.
4. Allocate 48 states / item / 14 tiles; orientation placement from
   look direction (do not copy the inverted piston arm); tile
   selection + UV rotation in mesher.
5. BE kind `Crafter { slots: [Option<Stack>; 9], disabled: [bool;
   9] }`; GUI with slot toggling; insertion executor implementing
   fewest-items/reading-order; ejection into front container or
   item entity; spill on break.
6. Comparator analog output (occupied + disabled) + content-change
   wake-up, riding the analog seam.
7. Recipe once dropper exists; pin tests: rising-edge-only,
   4-tick delay, no quasi-connectivity, disabled-slot refusal +
   empty-for-matching, insertion distribution, comparator 0–9,
   failed-craft consumes nothing, remainder handling.

`--` held until a hopper-fed, slot-disabled crafter on a comparator
loop crafts end-to-end in Survival and the result lands in a chest —
that loop is the block's identity, not the cube.

## Owner questions

- Queue position: crafter as the integration test after container +
  crafting-grid waves (recommended), or an inert row now for
  creative building? Inert row risks the barrel-fake class.
- Remainder policy `[verify]`: do crafting remainders (empty
  buckets/bottles) stay in the grid, eject, or spill — pin from
  Wiki/decompiled source before coding step 5.
- Special recipes in scope for `--` (firework rockets are the
  famous crafter use case), or shaped/shapeless/tags only with
  special recipes as a named deferral?
- Map colour / instrument / exact `crafting`-state window: verify
  against Mojang data before allocating the row.
