# trapped_chest — deep analysis and exact-parity plan

Status: studied; absent entirely (no states, item, texture, container,
or redstone output in `crates/`; only the BLOCK-LIST entry). Java
Edition is the target unless stated. Sources: PrismarineJS
minecraft-data 26.1 + 1.21.11 `blocks.json`/`items.json`/
`recipes.json` (local `~/workspace/minecraft-data-ref/`, read
directly), Minecraft Wiki "Trapped Chest" + "Redstone components"
(read 2026-12-26), `docs/blocks/analysis/chest.md` (the container
half of this block — read it first; this file does not repeat its
pairing/GUI/spill design, it adds the delta), and the current code
cited inline. No state/tile/item ids are claimed — allocation is the
parent's serialised job; counts only (**24 states, 1 item**, plus
entity-model texture sheets, §3.5).

## 0. Verdict in one paragraph

A trapped chest is the normal chest (identical 24-state layout,
27/54 slots, pairing, spill, GUI, entity model — all designed in
`chest.md`, none of it built) plus one identity: **while accessed, it
is an analog redstone source whose strength equals the number of
accessors, capped at 15**, strongly powering the block beneath it,
feeding adjacent dust at that strength, repeaters facing away at 15,
and directly activating adjacent mechanisms — immediately on open,
immediately off on close, with **no delay and no state change** (the
signal lives in the block entity's viewer count, not in block
state). Two traps define the work: (1) our redstone emission seam
`source_powers_direction` (`crates/zc-behavior/src/redstone.rs`) is
boolean 15-or-nothing and state-only, so a strength-1 output driven
by BE viewer count is inexpressible — this is the same analog seam
target/daylight-detector/sculk-sensor demand, with the extra twist
that the value is not derivable from `BlockStateId`; (2) the
comparator facing away does **not** read viewer count — it reads
container fullness exactly as for a normal chest (the common
"comparator counts raiders" claim is wrong; dust/repeater is the
viewer channel). Landing trapped chest as a kind flag in the chest
wave is nearly free once chest + analog seam exist; landing it
before either would fake parity (a red-latched inert box) and must
not earn `--`.

## 1. Minecraft spec

### 1.1 Identity and static properties (identical to chest)

One block, 24 states: `facing` ∈ {north, south, west, east} × `type`
∈ {single, left, right} × `waterlogged` ∈ {false, true} (dump 26.1:
block 470, states 11207–11230, default 11208; 1.21.11: block 468,
states 11005–11028; item stack 64, drop = itself, in both — layout
byte-identical to chest block 201/200, so one kind-parameterised
state helper serves both, per `chest.md` §3.2).

| Property | Value | Delta vs chest |
|---|---|---|
| Hardness / blast | 2.5 / 2.5 | same |
| Tool | `mineable/axe`, axe fastest, **no harvest gate** (hand 3.75 s, wooden axe 1.9 s, stone 0.95, iron 0.65, diamond 0.5, golden 0.35) | same |
| Light | transparent, `filterLight` 0, emission 0 | same |
| Shape | inset 14×14×14 (1/16..15/16 x/z, 0..14/16 y); paired half flush to shared face `[verify extents, chest.md §1.1]` | same |
| Map colour / instrument / sound | 13 WOOD / bass / wood + open-close creaks | same |
| Flammable / lava ignition | no / no (lava may ignite adjacent air as if flammable) | same |
| Fuel | 300 ticks (1.5 items) | same |
| Piston | **immovable in Java** (block entity); Bedrock moves it — not our target | same |
| Waterlogging | yes | same |
| Appearance | red-tinted latch (only visual tell; Christmas texture Dec 24–26 makes it indistinguishable from chest) | **differs** |
| Redstone | analog source while accessed (§1.3); dust **points toward** it | **differs — identity** |
| Pairing | merges only with trapped chest, same facing; never with normal/copper chest | kind-restricted |

### 1.2 Obtaining

- Crafting (dump-verified shapeless): **1 tripwire hook + 1 chest →
  1 trapped chest**. Both ingredients are absent today (chest §2 of
  `chest.md`; tripwire hook analysed in `tripwire_hook.md`, recipe
  iron + stick + planks → 2, all feedstock in tree). Our count-recipe
  model expresses this directly once both item rows exist; table
  required `[verify grid size — shapeless 2-ingredient fits 2×2 in
  JE, so inventory-craftable; pin before coding]`.
- Natural generation: woodland-mansion "fake end portal rooms" only,
  always containing two ender pearls, wired to two nearby TNT that
  activate on open (Wiki notes buried TNT needs the chest opened
  twice to activate `[verify mechanism — likely priming vs
  re-trigger timing; structure scope regardless]`). No structures
  exist here; recorded, not faked.
- Mining drops the trapped-chest item **and spills contents**;
  breaking one half of a large trapped chest spills only that half's
  27 slots and demotes the survivor to single (per-cell contents,
  `chest.md` §1.4). Contents never ride in the dropped item.
- No downstream crafting consumers (it is a terminal item, unlike
  chest). Rename/lock/loot-table fields behave as chest (`chest.md`
  §1.4) — reserve the same BE fields.

### 1.3 The redstone identity (exact)

- **Activation:** immediate when ≥1 player (or copper golem)
  accesses the GUI; immediate deactivation when the last accessor
  stops. No pulse, no delay, no latch — output tracks access
  continuously. Hopper/dropper item movement does **not** activate
  it; other mobs cannot access it.
- **Strength:** `min(accessors, 15)`. One viewer = strength 1 (dust
  beside it lights at 1 and dies one cell later — the classic
  repeater-facing-away trick exists because of this).
- **Channels while active:**
  1. Adjacent redstone dust (all sides **including beneath**) gets
     power = strength.
  2. Adjacent repeaters facing away from the chest output **15**
     regardless of strength (any nonzero input saturates a repeater).
  3. The full solid opaque block **beneath** is **strongly powered**
     at strength — it then powers its own neighbours (dust on/beside
     it, mechanisms), enabling hidden under-floor circuits. Note the
     strength is analog even here: a strength-1 strong power still
     activates mechanisms (any nonzero) but dust fed through that
     block receives 1, not 15 `[verify dust-through-block strength
     against decompiled TrappedChestBlock.getSignal/getDirectSignal]`.
  4. Adjacent mechanism components (pistons, lamps, TNT, droppers,
     note blocks, …) in **all six directions including above/below**
     activate directly. Corollary: a hopper directly beneath is
     locked by the chest's own signal while open and stops pulling
     items — emergent, must fall out of the general power query, not
     a special case.
- **Comparator negative (pinned):** a comparator facing away is
  **not** powered by access; it reads fullness 0–15 exactly as a
  normal chest (`chest.md` §1.6 formula), readable through one opaque
  block. Anything else the chest powers (e.g. the block beneath)
  feeds comparators normally.
- **Dust connection:** dust configures itself to point toward a
  trapped chest (it is a power source for connection purposes) but
  not toward a normal chest — observable even while closed, and the
  only non-visual tell during Christmas textures. Our wire has no
  connection geometry yet (thin box, `zc-meshing` `WIRE_EXTENTS`), so
  this lands with wire-connection meshing; the predicate "is redstone
  source for dust pointing" must include trapped chest from day one
  of that work, keyed on kind, not on current output.
- **Large trapped chest:** accessing either half activates **both**
  halves — dust/mechanisms adjacent to either half see the signal,
  and both blocks beneath are strongly powered. Viewer count is a
  property of the pair's shared screen, so the count must be
  readable from either cell (store on both BEs mirrored, or resolve
  partner at query time — §3.3; mirroring risks desync on demotion,
  partner-resolution risks recursion in the power query; decide in
  the chest wave, pin with tests).
- **Obstruction interplay:** opening is refused with a conductive
  block above (either half), as chest — so a trapped chest cannot be
  triggered while lidded by stone, but glass/slab/chest above allows
  it and the mechanism above still receives power. Cat-on-top blocks
  opening (entity scope). Piglins turn hostile on open/break/interact
  (`guarded_by_piglins`, as chest).
- **Observer/sculk:** lid open/close is a block update observers can
  detect `[verify]`; sculk hears opening. Deferred consumers.

### 1.4 Container semantics

Identical to chest (`chest.md` §1.3–1.5): sneak-sensitive pairing
(left-then-right non-sneak, clicked-only sneak), 27/54 slots as two
per-cell 27s, left half = top GUI rows, obstruction, rename/lock.
GUI label defaults to "Chest"/"Large Chest" (not "Trapped Chest") —
a parity detail a kind-flag implementation would get wrong by
default.

## 2. Current ZaCraftntion state

### 2.1 Absent, and every dependency absent

No trapped chest, chest, tripwire hook, comparator, repeater, hopper,
block-entity store, container GUI, use-on-block seam, or analog
emission exists. `grep trapped_chest|chest crates/` is empty. The
nearest precedent, `barrel` (state 872), is an inert `opaque_cube`
with merged workstation props — exactly the fake class this block
must not join: cloning it gives a full cube that conducts redstone,
blocks the chest below from opening, and stores nothing.

### 2.2 The emission seam cannot express this block

`source_powers_direction(state, dir) -> bool` in
`crates/zc-behavior/src/redstone.rs` answers "strong 15 in this
direction?" from `BlockStateId` alone (lever/redstone-block all
directions, lit torch except down — both already known-wrong
profiles). Trapped chest needs three things it cannot say:
(a) **analog strength** 0–15 (shared with target, daylight detector,
sculk sensor, weighted plates); (b) **value from block-entity state**
(viewer count), so the query needs world/BE access, not just state —
`compute_wire_power`/`is_neighbor_powering` already take `world`, so
the signature change is contained, but every caller must be audited;
(c) **channel separation**: dust-feed strength vs strong-power-below
vs mechanism activation vs comparator-fullness are four distinct
answers for one block (comparator explicitly *not* the viewer
channel). A boolean "is source" hack would emit 15 for one viewer
(wrong dust reach), power comparators (wrong), and still need BE
access. Design the analog query once:
`signal_strength(world, pos, dir, channel) -> u8` or equivalent,
with lever/torch/block migrated onto it and their known profile
defects fixed in the same pass or explicitly deferred.

### 2.3 Viewer count has no producer

Nothing tracks "who has a container open": `zc-ui` has no container
screen or cursor stack, `zc-sim` interaction has no use-on-block
outcome (lever toggle is hard-coded in `try_place`), sneak exists in
input/movement but is not threaded into placement, and the game is
single-player — accessor count >1 needs either multiplayer or copper
golems, neither of which exists. The BE field (`open_count`, shared
with lid animation, `chest.md` §1.5) should still be designed as a
count with saturating increment/decrement at GUI open/close in the
composition root, so strength = `min(count, 15)` is exact for the
one-viewer case today and correct when golems/multiplayer arrive.
Auto-close on distance/removal must decrement exactly once — a leaked
count is a permanently-powered chest, the worst failure mode here;
pin it (§4).

### 2.4 Textures

Faithful sparse clones on disk contain block textures only — no
`entity/chest/*` sheets (normal/trapped × single/left/right, plus
Christmas variants), verified by `find` returning nothing. Same
model-path decision as chest (`chest.md` §3.7): block-entity renderer
with lid animation (0 atlas tiles) vs interim inset-box composite
tiles. Trapped adds only the red-latch sheet variants; do not spend
atlas tiles on a plank-cube placeholder.

## 3. Architecture plan (dependency-ordered)

Assumes `chest.md` §3 lands as designed (shared BE store, kind-
parameterised states, pairing, GUI, spill, save). Trapped chest is
then a kind + the analog seam; sequence it inside/after that wave,
never before.

1. **Analog emission seam (`zc-behavior`).** Replace/augment
   `source_powers_direction` with a strength query taking
   `(world, registry, pos, dir)` returning `u8`, plus a separate
   comparator-reading query (fullness) so the two channels cannot be
   conflated. Migrate lever/torch/redstone-block/wire/strong-solid
   paths; `compute_wire_power` takes max of neighbour strengths
   (dust decay −1 per cell unchanged). Strong-power-below for
   trapped chest = strength into the cell below only; mechanism
   activation = strength > 0 from any neighbour. Audit every current
   boolean caller (lamp, torch inhibition, TNT prime, piston) for
   the strength>0 equivalence.
2. **Registry rows.** 24 appended states via the shared
   `chest_state(kind, facing, type, waterlogged)` helper with
   `kind = Trapped`; props identical to chest (2.5/2.5, map 13,
   Wood, Axe tag, no gate, push Block, opacity 0, NonFull, not
   flammable, fuel 300, drop `zc:trapped_chest`). Item row +
   one creative entry. Recipe: shapeless chest + tripwire hook
   (both items must exist; wave-16 guard covers resolution).
   Kind predicate `is_trapped_chest(state)` for dust-pointing,
   pairing eligibility, and emission.
3. **Viewer count + pair activation.** BE `open_count: u8`
   (saturating) incremented on GUI open, decremented on close/
   auto-close/removal, owned by composition root. Emission query
   resolves effective count: single → own count; paired → count of
   the pair (partner resolution at query time recommended over
   mirroring — demotion/removal then cannot desync; guard recursion
   by reading BE counts only, never re-entering power query).
   Open/close must schedule redstone updates for all neighbours of
   **both** halves plus the blocks beneath them (immediate-update
   seam; a delay-1 cleanup would make traps fire a tick late —
   observable with TNT/piston timing).
4. **GUI label + obstruction + spill.** Label "Chest"/"Large Chest"
   default; rename overrides as chest. Everything else inherited.
5. **Model + textures.** Trapped sheets (single/left/right, red
   latch) on whichever path chest chose; Christmas variant deferred
   with chest's. Dust-pointing predicate wired when wire connection
   geometry lands.
6. **Consumers, gated honestly.** Comparator fullness (with
   comparator), hopper self-lock (emergent from power query, test
   when hopper lands), repeater saturation (with repeater), piglin
   anger, copper-golem access, mansion generation, observer/sculk —
   each with its system.

## 4. Exact tests to pin

- State helpers round-trip 24; kind separation: trapped never pairs
  with normal/copper chest, pairs with trapped same-facing only;
  props equal chest's (2.5/2.5, map 13, hand harvest 75 ticks, push
  Block, opacity 0, not a conductor, fuel 300); recipe crafts from
  chest + hook, refuses either alone.
- Closed trapped chest emits 0 on every channel; dust beside it
  unpowered; mechanism above/below/beside inactive.
- One viewer: adjacent dust = 1 (next cell 0), dust beneath = 1,
  block beneath strongly powered at 1 (mechanism beside that block
  activates, dust on it = 1), adjacent lamp/piston/TNT activates in
  all six directions, repeater facing away outputs 15.
- Comparator facing away reads fullness, unchanged by opening/closing
  (empty + open = 0; half-full + closed = chest formula value).
- Large: open via left half → dust beside right half powered, block
  beneath right half strongly powered; close → all zero same tick.
- Count integrity: open→close→open cycles return to 0; removal while
  open (mine/explosion/setblock) zeroes output and spills; auto-close
  by distance decrements once; double-open by same viewer does not
  double-count `[verify JE semantics]`.
- Hopper beneath (when hopper exists): locked while open, resumes on
  close; hopper/dropper transfer alone never activates.
- Save/load: contents/name/lock round-trip; `open_count` is transient
  (loads as 0, chest closed) and excluded from replay hash, or
  included consistently — decide and pin; pair typing preserved.
- Geometry/label: inset extents as chest; GUI label "Chest" default.

## 5. Deferred, recorded not faked

Copper-golem access and multiplayer viewer counts >1 (count field
ready), mansion fake-portal generation + buried-TNT double-open
mechanism, Christmas textures, piglin anger, cat obstruction,
observer/sculk detection, lid creak audio, dust-pointing geometry
(until wire connections), comparator/repeater/hopper consumers
(until those blocks), rename/lock enforcement (fields reserved).

## 6. Owner questions

1. Land trapped chest in the same wave as chest (recommended — kind
   flag + analog seam) or one wave later to isolate redstone risk?
2. Analog seam scope: build the general strength query now (also
   unblocks target/daylight/sculk) or a trapped-only special case
   (not recommended — fourth boolean-profile defect)?
3. `--` criteria: container + pairing + GUI + spill + save + exact
   one-viewer emission (recommended) vs holding for
   comparator/hopper/repeater consumers?
4. Pair viewer-count: partner-resolution at query time (recommended)
   vs mirrored counts on both BEs?
