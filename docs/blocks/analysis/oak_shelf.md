# oak_shelf — deep analysis

## Headline

Absent entirely: no states, item, tiles, or behaviour in tree
(`grep -ri shelf crates/` finds only `bookshelf` and test comments).
It is **not a decorative cube** — it is a 3-slot display container
(block entity `shelf`) whose identity is item storage plus a
redstone-powered hotbar-swap machine: 64 states
(`facing` 4 × `powered` × `side_chain` 4 × `waterlogged`),
dump-verified identical in 26.1 (block 188, states 3112–3175,
item 314) and 1.21.11 (block 187) — hardness/blast 2.0/3.0,
axe-fastest with **no harvest gate**, `filterLight` 0, emission 0,
stack 64, self-drop. Family: 12 wood species × 64 = **768 states**
if allocated in full. Faithful tile `oak_shelf.png` verified in both
f32/f64 clones (64×64 / 128×128 — a 2×2-region sheet, not a plain
face tile), none bundled. An inert cube row would fake parity while
storing and swapping nothing; hold for the container wave.

## Minecraft spec

- **Family:** 12 species (oak, spruce, birch, jungle, acacia,
  dark_oak, mangrove, cherry, pale_oak, bamboo, crimson, warped),
  added in The Copper Age (1.21.9). Tags `mineable/axe`,
  `wooden_shelves`. Species changes appearance, recipe ingredient,
  flammability/fuel (crimson/warped: neither), and map colour only;
  storage/swap rules are identical, and powered shelves of
  **different species connect** to each other.
- **Shape/placement:** full-cube outline and collision
  `[verify Mojang model — front is visually recessed]`, transparent
  to light (`filterLight` 0 despite the solid look — clone trap:
  an opaque-cube host would darken rooms and conduct redstone).
  Waterloggable. `facing` is horizontal, set opposite the player's
  look on placement. No support requirement; floats.
- **Storage (identity 1):** block entity holds 3 stacks, each a
  full stack of any stackable item or 1 non-stackable; count is not
  displayed. Items render displayed on the front face, item-frame
  style. Unpowered use on a slot swaps the player's main-hand stack
  with that slot's contents (slot chosen by which third of the
  front face is clicked `[verify hit-region boundaries]`).
  Sneak-use must not swap (placement bypass).
- **Powered swap (identity 2):** receiving redstone power sets
  `powered=true` and changes the front texture. Adjacent powered
  shelves (same facing, side by side) connect via `side_chain`
  (`unconnected`/`right`/`center`/`left`), **maximum 3 connected**,
  with **left-priority**: a shelf prefers joining the chain on its
  left, so powering the middle of a 5-row re-chains leftward, not
  symmetric. Using any powered shelf in a chain instantly swaps:
  1 shelf ↔ 3 rightmost hotbar slots, 2 ↔ 6 rightmost,
  3 ↔ all 9. Exact slot-to-hotbar-index mapping and chain
  recompute order `[verify decompiled ShelfBlock]` — do not guess
  from prose; the left-priority rule makes naive neighbour logic
  observably wrong.
- **Comparator:** analog output from slot occupancy only:
  left slot = 1, middle = 2, right = 4, summed (0–7). Comparator
  must face the shelf's back `[verify]`. Stack size irrelevant.
- **Automation:** hoppers/droppers insert; hopper below extracts.
  Insert/extract order left-to-right, merging into partial stacks
  first. (Hopper/dropper blocks themselves are absent here.)
- **Breaking/loot:** by hand drops itself; axe fastest (hand 3.0 s,
  wooden axe 1.5 s). Contents spill as item drops on break
  `[verify explosion spill/decay]`. Pick-block gives the shelf item
  (contents not carried — no shulker-style payload).
- **Recipe:** 6 stripped oak logs (top + bottom rows of 3×3) → **6**
  oak shelves, table required. Species-exact ingredient: stripped
  log (not stripped wood — same trap as hanging sign/shelf recipe
  notes), stripped bamboo block for bamboo, stripped stem for
  crimson/warped. Stripped oak log item exists in tree.
- **Other data:** fuel 300 ticks (smelts 1.5) for overworld species,
  0 for crimson/warped; flammable, catches from lava (oak yes,
  crimson/warped no) `[verify ignite/burn numbers — do not clone
  planks 5/20 blindly]`; note-block instrument **bass**;
  **pistons cannot move shelves in Java** (push reaction Block —
  clone trap vs planks Normal); map colour `[verify — likely oak
  WOOD family]`; sound type `chiseled_bookshelf` plus unique
  activate/deactivate/place_item/single_swap/multi_swap sounds;
  spawn surface no (transparent, non-full top `[verify]`).

## Current ZaCraftntion behaviour

- Nothing: no registry row, item, tile, placement, storage, or swap.
- Hosts that exist and are reusable:
  - `zc-items` has `ItemStack` (item/count/damage) and a 36-slot
    `Inventory` with hotbar slots 0..9 — the swap target data model
    exists item-side.
  - Redstone power query exists (lever/torch/block/wire), so a
    `powered` bit has a producer shape.
  - Stripped-log items and the crafting `Recipe` table exist;
    shaped-pattern exactness is the known crafting deferral.
  - Item-drop entities exist for content spill.
- Hosts that do **not** exist (the real blockers):
  - **Block-entity store:** no BE storage in `zc-world`, no save
    section for it. The 3 stacks have nowhere to live; this is the
    shared container blocker (chest/furnace/sign/banner/shulker).
  - **Use-on-block seam:** `try_place` in
    `crates/zc-sim/src/interaction.rs` hard-codes the lever toggle;
    there is no general use dispatch, no sneak-bypass, and the
    clicked point within the face (needed to pick slot 0/1/2) is
    not threaded to interaction.
  - **Sim↔inventory disconnect:** `PlayerState.hotbar` in
    `zc-sim` is `[BlockStateId; 9]` (creative palette), not the
    `zc-items` `Inventory`. A hotbar swap cannot even be expressed
    until survival inventory is the sim's source of truth.
  - **Item display rendering:** no item-frame-style rendering of
    stored stacks on a block face; meshing is tile-per-face, and
    the Faithful sheet is a 2×2-region texture needing model UVs
    (multi-box/UV-region geometry, the lever/candle fake class).
  - **Analog output channel:** comparator itself absent; no
    strength-valued readout seam (shared with daylight detector,
    target, sculk sensor).
  - **Neighbour-derived state maintenance:** `side_chain` must
    recompute same-tick on power/place/break of neighbours with
    left-priority; neighbour updates are schedule-only today
    (delay-1 chain states would be observably wrong).
  - **Per-stack payload:** `ItemStack` has no component data
    (enchants, banner layers, shulker contents, head profile) —
    swapping such stacks would silently strip identity; same hard
    wall as banner/shulker.

## Gap table

| Aspect | Minecraft | ZaCraftntion | Gap |
|---|---|---|---|
| States | 64/species, 768 family | none | allocation decision (waterlogged ×2) |
| Storage | 3 stacks in BE, displayed | no BE store | container architecture |
| Unpowered use | slot swap with main hand | lever-only hard-code | use seam + hit point |
| Powered use | chain ≤3, hotbar 3/6/9 swap | hotbar is block palette | sim inventory unification |
| side_chain | left-priority recompute | schedule-only updates | immediate-update seam |
| Comparator | 0–7 occupancy bits | no comparator/analog | analog channel |
| Hopper/dropper | insert/extract L→R merge | both absent | automation wave |
| Piston | immovable (Java) | push Normal default | row data (easy) |
| Light | filterLight 0, non-conductor | opaque hosts conduct | row data (easy) |
| Recipe | 6 stripped logs → 6 | ingredient exists | shaped recipe (easy-ish) |
| Fuel/flammable | 300, catches lava | — | row data `[verify numbers]` |
| Rendering | recessed front + item display | tile-per-face meshing | model UVs + item renderer |

## Plan (dependency-ordered)

1. **Owner allocation call:** full 64/species (768 family states,
   waterlogged included) vs reduced interim; land species as one
   descriptor family, never oak alone with a divergent shape.
2. **Container architecture:** BE store (plain data, root-executor
   intent), save v2 tagged section, content spill centralised on
   break/explosion/piston-refusal. Shelf is a good proving case:
   fixed 3 slots, no GUI.
3. **Row + recipe + item:** 2.0/3.0, axe no gate, opacity 0,
   non-conductor, push Block, fuel 300, bass instrument,
   6 stripped oak logs → 6; pin tests for light/piston negatives.
4. **Use seam:** general use-on-block with clicked-face hit point
   and sneak-bypass; unpowered slot swap first (single shelf).
5. **Powered chain:** `powered` from redstone query, `side_chain`
   recompute with left-priority on the immediate-update seam,
   hotbar swap against the real `zc-items` inventory (requires
   sim inventory unification); pin 1/2/3-shelf mappings and the
   5-row middle-power re-chain case.
6. **Rendering:** model-UV front (powered/unpowered, chain
   variants) from the Faithful sheet + stored-item display.
7. **Consumers:** comparator 0–7, hopper/dropper insert/extract,
   sounds, vibration on power change `[verify Java]`.

`--` held until storage + both swap modes + chain recompute +
display + spill work end-to-end; a registered-but-inert shelf must
not be presented as parity.

## Owner questions

- Allocate all 768 family states now (registration-first rule), or
  hold the whole family until the container wave so no inert shelf
  ships? (Same question as campfire/sculk/heads.)
- Is shelf the right first container proving case (3 slots, no
  GUI), ahead of chest/furnace?
- Sim inventory unification (hotbar = `zc-items` stacks) is a
  prerequisite for the powered swap — schedule it with the
  container wave or earlier?
