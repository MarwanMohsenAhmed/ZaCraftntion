# dispenser — deep analysis and exact-parity plan

Status: studied; absent entirely (no states, item, tiles, or behavior in
`crates/`; only the BLOCK-LIST entry). Java Edition is the target unless
stated. Sources: PrismarineJS minecraft-data 26.1 + 1.21.11
`blocks.json`/`items.json`/`recipes.json` (local
`~/workspace/minecraft-data-ref/`, read directly), Minecraft Wiki
"Dispenser" (read 2026-12-25), and the current ZaCraftntion code cited
inline. No state/tile/item ids are claimed — allocation is the parent's
serialised job; this file states counts only (12 states, 1 item,
2 new tiles, plus a pulled-forward bow item).

## 0. Verdict in one paragraph

The dispenser is not a cube with a recipe; it is the first
**container block entity** in the programme, and three of its four
systems do not exist yet: (1) block-entity storage (9 slots that must
live in the world, survive save/load, spill on break, and feed a
future comparator), (2) an **immediate neighbor-update seam** —
`triggered` flips and the 4-tick dispense is scheduled in the
placement/neighbor update itself, while our `neighbor_changed` only
returns schedule requests, so a naive scheduled step makes the delay
5 ticks or double-fires — and (3) a dispense executor at the
composition root, because `zc-behavior` cannot see `zc-items`
(dependency rule) and therefore cannot pick a slot, mutate contents,
or spawn the ejected item; the command-block `triggers` channel is
the exact precedent. The static row is trivial (3.5/3.5, any pickaxe,
map 11, opaque conductor, piston-immovable), placement facing is
**toward the player** (opposite the look vector — do not clone the
command-block arm, and check the piston arm, §2.4), and almost every
special item behavior (arrows, buckets, bone meal, shears, spawn
eggs…) is gated on item systems that have not landed: v1 parity is
container + triggered + random-slot **default eject** + empty click,
with each special behavior arriving with its item. Dropper is the
same machine minus special behaviors plus container insertion, so the
block-entity/triggered layer should be built kind-parameterised once.

## 1. Minecraft spec

### 1.1 Identity and static properties

One block, 12 states: `facing` ∈ {north, east, south, west, up, down}
× `triggered` ∈ {false, true} (dump: block 105, states 566–577,
default 567, identical in 26.1 and 1.21.11; item 729, stack 64).

| Property | Value | Source |
|---|---|---|
| Hardness / blast resistance | 3.5 / 3.5 | dump + Wiki |
| Tool | `mineable/pickaxe`, **any** pickaxe tier harvests (wooden and golden included in `harvestTools`); hand breaks in 17.5 s and drops only the contents | dump + Wiki |
| Transparent / light | opaque, `filterLight` 15, emission 0 | dump |
| Collision / shape | full cube | dump |
| Map colour | 11 STONE | Wiki |
| Sound | stone sound type; unique click on dispense (higher pitch when empty), audible 16 blocks; smoke particle on dispense | Wiki |
| Note-block instrument | bass drum | Wiki |
| Flammable | no | Wiki |
| Piston | **immovable in Java** (has a block entity); push reaction Block | Wiki |
| Redstone | opaque **conductor**: strongly powering it relays to adjacent mechanisms, including other dispensers | Wiki |
| Comparator | container fullness signal (standard formula §1.5) | Wiki (comparator) |
| Renewable | yes, via crafting (bow is the bottleneck) | Wiki |

Breaking times reproduce from hardness 3.5 with our mining formula:
hand `ceil(3.5·100/1) = 350` ticks (17.5 s, no block drop), wooden
pickaxe `ceil(3.5·30/2) = 53` (2.65 s), stone 27 (1.35 s) — matching
the Wiki table, so no mining-code change is needed, only the row:
`ToolTag::Pickaxe`, `tool_tier` = lowest tier (wood; golden is
tier-wood in our model and correctly harvests),
`requires_correct_tool = true`.

### 1.2 Obtaining

- Crafting (dump-verified shaped 3×3): cobblestone ×7 frame, **bow**
  centre, redstone dust below centre → 1 dispenser. The bow may have
  any durability/enchantments; both are discarded.
- Jungle pyramid: two dispensers generate per pyramid, pre-filled
  with arrows (trap). Trial chambers: dispensers with loot-table
  contents. Both are structure scope; neither exists here.
- Mining with a pickaxe drops the dispenser **and spills all
  contents** as item entities; without a pickaxe, contents spill and
  the block itself is lost. Contents never stay inside the dropped
  item (no shulker-style nesting). Explosion destruction likewise
  spills contents `[verify explosion loot decay applies to contents]`.

### 1.3 Placement and container

- Output faces **toward the placing player**, any of 6 directions
  including straight up/down (dominant look axis, inverted);
  `triggered=false`; block entity created empty.
- 9 inventory slots, GUI labelled "Dispenser" (renameable via anvil
  custom name; `lock` NBT can gate access — both deferred, §5).
- Right-click opens the GUI instead of placing (sneak-place bypasses,
  as with other containers). Shift-click transfers stacks.
- Unlike a dropper, a dispenser **cannot insert into a facing
  container** — facing a chest, it ejects into the world in front of
  itself (item entity in the chest's cell space, subject to the
  default-eject motion), it does not fill the chest.

### 1.4 Activation, `triggered`, quasi-connectivity

Activation sources are the standard mechanism set: adjacent active
power component, adjacent strongly powered conductor, repeater/
comparator facing into it, powered dust pointing at it / on top of
it / in a cross beside it (dust pointing away does **not** activate).

State machine (the part clones get wrong):

1. On a neighbor update, if powered (directly **or by
   quasi-connectivity**, below) and `triggered=false`: set
   `triggered=true` and schedule the dispense **4 game ticks** later.
2. On a neighbor update, if not powered and `triggered=true`: set
   `triggered=false`. No dispense is scheduled by the falling edge.
3. The scheduled dispense fires **regardless of current power** —
   depowering during the 4-tick window does not cancel it. Inputs
   during the window are ignored because `triggered` is already
   true; holding power on never re-fires (rising edge only). A clock
   must produce a falling edge (neighbor update while unpowered,
   clearing `triggered`) between pulses; re-activation sooner than
   2 game ticks after the previous activation ended does not fire.
4. **Quasi-connectivity (Java only):** the dispenser also counts as
   powered if the cell **above** it would be powered as a mechanism,
   even if that cell is air/transparent — but this is only
   re-evaluated when the dispenser receives a block update (including
   redstone updates within two blocks). This is the classic BUD
   behaviour: a QC-powered dispenser with no update sits armed and
   fires on an unrelated neighboring change. The power query is
   therefore `powered(pos) || powered(pos + up)`, evaluated at
   update time, never polled.

### 1.5 Dispense: slot choice, default eject, special behaviors

- At dispense time (not activation time) one **random occupied slot**
  is chosen uniformly; items moved in/out during the 4-tick window
  affect the outcome. One item leaves that stack (stack decrements;
  damage/enchantments ride along for tools/armor).
- Empty at dispense time: fail click (higher pitch), no item, no
  state change beyond the already-set `triggered`.
- **Default behavior** (everything without a special case): eject as
  an item entity from the front face with a small facing velocity
  and slight random spread `[verify exact spawn offset/velocity
  constants against decompiled DefaultDispenseItemBehavior before
  coding — Wiki prose does not pin them]`, plus click + smoke
  particle. Facing a solid block still ejects (item spawns in/against
  that cell and physics resolves it); facing up/down ejects
  vertically.
- **Special behaviors** (Wiki table, grouped; each is a separate
  item-system dependency, §4 step 6): arrows/spectral/tipped fired
  as projectiles; eggs, snowballs, splash/lingering potions, bottles
  o' enchanting, wind charges thrown; fire charge → small fireball;
  firework rocket launched; TNT → primed TNT entity in front with
  small random horizontal velocity; flint and steel → fire in front
  cell / ignite TNT / relight campfire (durability cost); water/lava/
  powder-snow buckets (and mob buckets) → place contents in front,
  empty bucket stays in the dispenser; empty bucket → collect facing
  source/powder snow, filled bucket into an empty slot or dropped if
  no room, dropped empty if nothing to collect; glass bottle → fill
  from water source or full beehive/nest, else dropped; bone meal →
  fertilise facing block if applicable, **not consumed** if the
  target cannot react; shears → shear sheep/bogged/snow golem/
  mooshroom in front, harvest honeycomb, unleash (durability cost);
  armor/elytra/shield/heads/carved pumpkin/saddle/horse armor/
  harness/carpet/chest-on-llama → equip eligible entity in the facing
  cell with empty slot, else **nothing happens** (item stays);
  spawn eggs → summon in front; boats/minecarts → place as entity if
  facing water/rails respectively, else dropped; shulker box →
  placed as block; glowstone → charge respawn anchor; honeycomb →
  wax copper; water bottle → dirt/coarse/rooted dirt becomes mud;
  brush → brush armadillo. Durability items lose durability when
  used. Failure modes differ per behavior (drop vs keep vs no-op) —
  they must be implemented per behavior, never as a generic
  "use or eject" fallback.
- Comparator fullness (standard container signal): average slot
  fullness `Σ count/max_stack / 9`; signal `0` if empty, else
  `floor(fullness · 14) + 1`. No comparator exists here yet; the
  formula is recorded so the block-entity design exposes contents
  read-only to behavior/redstone when it lands.

## 2. Current ZaCraftntion state

### 2.1 Absent, with useful precedents

No dispenser/dropper/bow/arrow/bucket/bone-meal/shears/spawn-egg item
or block exists. What does exist and should be reused, not cloned:

- **Facing-state layout:** piston bases (58–81, facing 0=Up…5=West =
  `Direction::index`) and command blocks (88–123,
  `kind·12 + powered·6 + facing`) prove the append-only
  facing×flag encoding and helper style
  (`piston_state/facing/is_extended`, `command_block_state/...`).
  Dispenser is `base + triggered·6 + facing`, 12 states, keys in the
  piston style (`zc:dispenser_<facing>`, `..._triggered` suffix or
  the command-block `_powered` analogue — pick one, document it).
- **Rising-edge flag:** impulse command block
  (`crates/zc-behavior/src/command_block.rs`) is the `triggered`
  state machine minus the 4-tick delay and minus QC: powered-bit in
  state, edit + wake neighbors on edge, steady state silent.
- **Power query:** `is_lamp_powered` / `is_neighbor_powering`
  (`redstone.rs`) already answer "adjacent source, powered wire, or
  strongly powered conductor". Two known v1 over-approximations are
  inherited if reused as-is: any adjacent powered wire counts
  (Minecraft requires pointing-at / on-top / cross), and there is no
  repeater/comparator/dust-direction model yet. Shared redstone
  debt, not dispenser-specific — but QC (§1.4) must be added in the
  dispenser query, not by widening the shared one for lamps/TNT.
- **Conductor relay is free:** `is_redstone_conductor` accepts any
  opaque full cube not on its exclusion list (lamp, primed TNT,
  piston, command block). A dispenser row that is simply
  `opaque_cube` therefore relays strong power correctly — the trap
  is adding it to the exclusion list by analogy with command blocks.
  Pin with a test (§4).
- **Outcome channel to the composition root:** `BehaviorOutcome`
  already carries `triggers: Vec<BlockPos>` for command blocks; the
  viewer executes them after the tick's edits with sim RNG available
  (`sim.rng_mut().next_bounded`). `drops: Vec<(BlockPos, &'static
  str)>` exists but is count-1, key-only, no damage, no velocity —
  insufficient for dispense/spill without extension.
- **Item stack:** `ItemStack { item, count, damage }` and a 36-slot
  player `Inventory` exist in `zc-items`; a 9-slot container is the
  same shape. But `zc-behavior` depends only on registry+world and
  `zc-sim` likewise has no items dependency — behavior cannot name
  `ItemStack` today. This dependency wall decides the architecture
  (§3).
- **Item-drop entity:** `spawn_item_drop(pos, item_id, count)` exists
  but hardcodes velocity `(0, 2, 0)` (the mined-drop pop) and carries
  no damage. Dispenser eject needs a velocity parameter (and damage
  if a damaged tool is ejected — currently lost, same gap as mined
  tool drops `[verify]`).
- **Save precedent:** `zc-save` v1 has tagged sections including a
  command-block section (pos + string) — the shape a block-entity
  section follows. No generic block-entity section, no container
  data, and replay checkpoint hashing does not cover any
  block-entity store (none exists).
- **Tiles:** Faithful `dispenser_front.png` +
  `dispenser_front_vertical.png` exist in the sparse clones; model
  sides/top are `furnace_side`/`furnace_top` (also unbundled — no
  furnace yet). Meshing `tile_for_face` already does facing-dependent
  choice for pistons. UV rotation for vertical facing (front tile on
  top/bottom face, side grain orientation) has no mechanism — same
  debt as lying-log UV rotation; tile *choice* can be exact now.
- **GUI:** `zc-ui` screens are None/Pause/Inventory(creative
  palette)/Settings/Death/Help; no container screen, no cursor-stack
  drag model. `zc-ui` depends on registry only, so a container screen
  must receive plain slot data (key/count/damage) and emit plain
  actions; transfer logic lives at the root.

### 2.2 The three real blockers

1. **No block-entity store.** `World` is chunks of `u16` states plus
   light; command text lives in a viewer-side
   `HashMap<BlockPos, String>` stand-in. A dispenser built that way
   would put gameplay state in the example binary: behavior, save,
   replay, terrain-placed dispensers, and breaking-spill would each
   need viewer cooperation. Suspicious sand/gravel (loot block
   entity), chest, furnace, sign, and hopper all queue behind the
   same store — this wave should build it once, generic.
2. **No immediate neighbor-update seam.** `neighbor_changed(&World)`
   only schedules; the earliest a scheduled step can flip `triggered`
   is its delay later. Scheduling the dispenser step at delay 4 and
   flipping `triggered` inside it breaks twice: a second rising edge
   inside the window sees `triggered=false` and schedules a second
   dispense (queue dedup is by exact `(due, priority, pos)`, so a
   pulse 2 ticks later is a distinct entry), and depower/repower
   sequences misread. Scheduling at delay 1 then +4 makes the
   observable delay 5. Minecraft flips `triggered` in the update
   itself; we need the same seam (sponge absorption and concrete
   powder want it too — see `sponge.md` §0).
3. **No dispense executor / projectile system.** Slot choice needs
   contents + seeded RNG; eject needs entity spawn with velocity;
   special behaviors need items that mostly do not exist (bow is
   needed even for the recipe). Behavior must emit an intent; the
   root executes. Arrow/projectile entities do not exist at all, so
   the jungle-pyramid trap use case is out of reach until a
   projectile wave — say so plainly rather than faking arrows as
   item drops.

### 2.3 Smaller gaps and traps

- **Placement facing sign:** command blocks place facing the look
  direction (`facing_from_look` in `zc-sim/src/interaction.rs`);
  dispenser (and dropper/observer) face **toward** the player, i.e.
  the opposite dominant axis, including pitch-dominant up/down.
  Cloning the command arm inverts every dispenser. Note the piston
  arm uses the same look-direction code — Minecraft pistons also
  face toward the player, so verify the piston sign in the same pass
  `[verify against in-game expectation; if piston is inverted today
  that is a live bug this wave should not copy]`.
- **Right-click precedence:** sim `try_place` toggles levers before
  hotbar validation; container-open must slot into the same
  use-on-block precedence (open GUI vs place against vs sneak-place),
  and the viewer strip/lever paths must not swallow it. There is no
  general use-on-block mechanism yet (strip lives in the viewer) —
  dispenser GUI is another consumer arguing for generalising it in
  `zc-sim`, but a viewer-side open is acceptable v1 if recorded.
- **Breaking spill path:** survival mining completion is viewer-side
  (loot via `resolve_loot`, drops spawned there). Spill must happen
  on *every* removal path — mined (with/without pickaxe), explosion,
  creative instant-break, `/setblock`/`/fill` replacement, piston
  (immovable, so never), falling (never). Centralising "state
  leaving a container cell ⇒ root spills contents" at the
  edit-application layer is the only way not to leak/duplicate items;
  per-path handling will miss one.
- **Wake coverage for QC:** `neighbor_changed` schedules the changed
  cell, its 6 neighbors, and distance-2 reactive cells *through
  adjacent conductors*. A QC source beside the cell above a dispenser
  whose above-cell is air has no conductor path, so the dispenser
  may never wake to notice QC power — which, perversely, is
  BUD-like, but the wake set must still cover the Minecraft rule
  "any block update within two blocks re-evaluates". Audit the wake
  radius for dispenser positions specifically; do not widen wakes
  globally without measuring schedule volume.
- **Creative inventory:** one entry (default facing, untriggered);
  hide the other 11 variants semantically (like log axis variants),
  not by id list.
- **Comparator/hopper:** absent systems; contents must be readable
  (fullness) and insertable/extractable by future hoppers without
  redesigning the store. Hopper-into-dispenser and
  dropper-into-container are the same slot-transfer primitive.
- **Custom name / lock / loot-table contents:** deferred; store
  design should leave room (`name: Option<String>` later) without
  paying for it now. Structure-placed dispensers with loot are
  terrain scope.

## 3. Architecture plan (dependency-ordered)

Owner decisions first (§6); the plan assumes: block-entity store in
`zc-world` as plain data, dispense executed at the composition root,
dropper shares the machinery.

1. **Block-entity store (`zc-world`).** `World` gains
   `block_entities: HashMap<BlockPos, BlockEntity>` where
   `BlockEntity` is a plain-data enum, first variant
   `Container { slots: [Option<ContainerSlot>; 9] }`,
   `ContainerSlot { item_key: String, count: u8, damage: u16 }`.
   Key strings (not `ItemId`) because world/behavior/save cannot
   depend on `zc-items`, and keys survive append-only item-id growth
   exactly like save palettes. Invariants: an entry exists iff the
   cell holds a container-kind state (registry predicate
   `is_container_block`); `World::set_block` removes/returns the
   entry when the new state is not a container so no path can orphan
   it — the *spill* is the caller's job via the returned entry or an
   outcome list, decided once. Chunk insert/remove must carry or
   drop entries consistently with columns. Snapshot/hash inputs
   include the store (replay determinism).
2. **Registry row.** 12 appended states, helpers
   `dispenser_state(facing, triggered)`, `is_dispenser`,
   `dispenser_facing`, `dispenser_triggered` (kind-parameterised
   `container_state(kind, …)` if dropper lands in the same wave —
   recommended, §6). Props: blast 3.5, map 11, `SoundGroup::Stone`,
   `push: PushReaction::Block`, pickaxe/wood-tier/required, drop
   `zc:dispenser`, spawn surface true, sight-opaque, not flammable,
   no random tick. **Not** added to the redstone-conductor exclusion
   list. Item row `block_item` on the default state; creative
   variant hiding semantic.
3. **Immediate neighbor-update seam (`zc-behavior`).** New entry
   point called by the root after each edit batch for the changed
   cell and its neighbors (and QC-relevant cells above neighbors):
   `neighbor_update_immediate(&mut World, &Registry, pos) ->
   BehaviorOutcome`. Dispenser arm: compute
   `powered = is_lamp_powered(pos) || is_lamp_powered(pos+up)`
   (QC), compare with `triggered`, flip state via `commit_edit` on
   edge, on rising edge push `ScheduleRequest { delay: 4, priority:
   PRIORITY_DISPENSER }` (new priority beside piston/command,
   exact value an owner-visible choice). Falling edge flips only.
   This seam is shared infrastructure (sponge, concrete powder,
   observer later) — build it generic, dispenser first consumer.
   Scheduled step at due tick: if cell is still a dispenser, emit
   dispense intent (step 4) regardless of power/`triggered` value;
   do not clear `triggered` there (only neighbor updates clear it).
   If the block was replaced meanwhile, no-op (contents already
   spilled by removal path).
4. **Dispense intent + root executor.** Extend `BehaviorOutcome`
   with `dispenses: Vec<BlockPos>` (or generalise `triggers` into an
   enum — decide once; command blocks already use the plain vec).
   Root (viewer today, `zc-game` later) per intent, in outcome
   order, using sim RNG: read container slots, collect occupied
   indices, if none → fail click; else pick uniform occupied slot,
   decrement/remove one, run behavior dispatch by item key:
   default eject via `spawn_item_drop` extended with velocity +
   damage; special behaviors only where the item system exists
   (step 6). Click/smoke are root-side effects (no audio/particle
   system yet — record, don't fake). Determinism: slot choice draws
   from `SimRng` at the dispense tick in intent order; replay must
   reproduce it, so intents are processed inside the tick loop, not
   batched after the frame.
5. **Container GUI + transfers.** `zc-ui` container screen taking
   plain slot views (9 container + 36 player) and emitting
   click/shift-click actions; root applies transfers against
   `ItemStack` semantics (merge-first, max-stack from item def,
   cursor stack). Right-click dispenser opens (sneak bypasses);
   closing returns cursor stack to player inventory or drops it
   `[verify vanilla cursor-on-close behaviour]`. Lock/name deferred.
6. **Items and behaviors, gated honestly.** Pull forward `zc:bow`
   (stack 1, durability 384, material-kind with damage) so the
   recipe (7 cobblestone + bow + redstone, shaped — count-model
   equivalent today) is craftable in creative-fed survival; string/
   skeleton/fishing source chain is separate scope, so survival
   obtainability stays blocked and the report must say so. Special
   behaviors land with their items, in this order of leverage:
   TNT (primed state exists; entity-vs-block deviation recorded),
   buckets (needs bucket item + remainder + fluid placement rules),
   bone meal (needs fertilise targets), arrows/projectiles (needs
   projectile entity system — biggest), shears/flint-and-steel
   (needs use-on-block + durability), spawn eggs/armor/boats/
   minecarts/shulker (entity/equipment systems). Each behavior
   registers in one dispatch table keyed by item key with its exact
   failure mode; unregistered = default eject, which is Minecraft
   truth, not a stub.
7. **Save / replay.** New tagged section (next free tag) in
   `zc-save`: per entry pos + 9 slots (item key, count, damage),
   bounded counts/lengths like the command section; load validates
   pos-in-world, container state at pos, count ≥ 1 (max-stack check
   at root, save layer has no items dep). Unknown item keys are
   preserved verbatim (placeholder philosophy), never silently
   dropped. Replay checkpoint hash includes the store; scheduled
   dispense intents are derived state and need no persistence beyond
   the queue's existing rules `[verify queue persistence on
   save/load — a dispenser saved mid-4-tick-window loses or keeps
   its pending dispense; Minecraft keeps it via scheduled ticks]`.
8. **Meshing.** Bundle `dispenser_front`, `dispenser_front_vertical`,
   `furnace_side`, `furnace_top` from Faithful 32/64 (2 tiles are
   dispenser-new; side/top pre-bundle the furnace). `tile_for_face`:
   facing face → front (vertical variant when facing up/down),
   opposite face → side, remaining faces → side, top/bottom →
   furnace_top unless facing is vertical. UV rotation deferred with
   the lying-log debt, recorded.

## 4. Exact tests to pin

- State helpers round-trip all 12 (facing × triggered); default
  state is untriggered; creative entries grow by exactly 1.
- Props: 3.5/3.5, map 11, push Block (piston push line refuses,
  sticky pull refuses), conductor true (strongly powered dispenser
  powers adjacent wire to 15; adjacent dispenser activates through
  it), pickaxe wood/gold harvest, hand 350 ticks no block drop.
- Placement: look north → facing south (toward player); look down
  steep → facing up; look up steep → facing down; triggered false;
  empty container entry created.
- Triggered machine: rising edge flips + schedules exactly +4;
  dispense intent at due tick even if depowered at +1; held power
  20 ticks = 1 intent; pulse train with falling edges = 1 intent
  per pulse; repower inside window without falling edge = no second
  intent; falling edge alone = no intent, `triggered` cleared.
- QC: power beside cell above (above = air) + neighbor update →
  fires; same setup with no update after powering → does not fire
  until an unrelated adjacent change; direct power still works with
  a solid block above.
- Slot choice: seeded RNG, 9 occupied slots, distribution covers
  only occupied; empty slots never chosen; item inserted at +2
  ticks can be chosen at +4; last item removed at +2 → fail click,
  no spawn, no panic.
- Default eject: facing each of 6 directions spawns item entity in
  front cell with facing-signed velocity; stack 64 → 63 remain;
  damaged tool eject preserves damage `[once drop damage exists]`;
  facing chest does not insert.
- Break spill: mined with pickaxe → block item + all contents;
  mined by hand → contents only; explosion → contents spill
  `[verify decay]`; setblock-replace → contents spill exactly once;
  creative break → contents spill, no duplication on GUI-open break.
- Save/load: contents + damage + triggered state round-trip;
  unknown item key preserved; entry at non-container pos rejected/
  dropped with report, never panic; replay hash changes when
  contents change.
- Recipe: 7 cobblestone + bow (any damage) + redstone → dispenser;
  missing bow refuses; bow not returned.
- Comparator fullness formula unit test at the store level even
  before comparator block exists (0, 1 item, half, full → 0/1/8/15
  `[verify rounding at boundaries]`).

## 5. Deferred, recorded not faked

Dropper (recommended same machinery, separate block), hopper
insert/extract, comparator block, projectile entities (arrows,
eggs, potions, fireballs, rockets), buckets/remainder, bone meal,
shears/flint-and-steel use-on-block, spawn eggs, armor equipping,
boats/minecarts, shulker placement, custom name + lock, loot-table
contents, jungle pyramid/trial chamber generation, click/smoke
audio-particles (no systems), UV rotation, dust-direction power
rules (shared redstone v1 debt), bow survival source (string/
skeleton/fishing).

## 6. Owner questions

1. Block-entity store in `zc-world` plain data (recommended) vs a
   new `zc-block-entity` crate vs viewer-side map like command text
   (fastest, but save/replay/terrain all pay later)?
2. Immediate neighbor-update seam now as shared infrastructure
   (dispenser + sponge + concrete powder) vs dispenser-only hack
   with known 5-tick/double-fire deviations? Recommended: seam.
3. Land dropper in the same wave on the shared machinery (12 more
   states, 1 tile, container-insertion behavior) or dispenser alone?
4. `--` criteria: container + triggered + QC + default eject +
   spill + save, with special behaviors as recorded deferrals
   (recommended), or hold `--` until arrows/buckets land?
5. Verify piston placement facing sign in the same pass — if pistons
   currently face away from the player, fix there too or record as
   separate bug?
6. Accept Wiki constants now and flag eject kinematics / comparator
   rounding / explosion-content-decay `[verify]` for a decompiled
   pull, or pull Mojang data before coding those three?

## 7. Uncertainty register

- Default-eject spawn offset, velocity, and spread constants:
  not pinned by Wiki prose — decompiled check required.
- Comparator fullness rounding at boundaries; explosion loot decay
  applied to container contents; cursor-stack handling on GUI
  close; pending-dispense persistence across save/load.
- Piston placement facing sign in current code vs Minecraft
  (sibling check, §2.3).
- 26.4 snapshot reportedly moved dispenser behaviors to data files
  (27 behavior files) — if the programme later targets 26.4+, the
  dispatch table in step 6 should mirror that data shape; vanilla
  behavior list itself is unchanged per reports `[verify if
  adopting]`.
