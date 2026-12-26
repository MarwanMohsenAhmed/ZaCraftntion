# activator_rail — deep analysis and exact-parity plan

Block: `minecraft:activator_rail` → proposed `zc:activator_rail`.
**Absent entirely** — no states, item, tiles, recipe, or rail/cart
code in `crates/` (grep finds only the BLOCK-LIST entry and sibling
analyses). Java Edition target. Sources: PrismarineJS minecraft-data
26.1 + 1.21.11 local dumps (read directly), Minecraft Wiki
"Activator Rail" (read 2026-12-26), sibling analyses
`rail.md` / `powered_rail.md` / `detector_rail.md` for the shared
family contracts, current code cited inline. No state/tile/item ids
claimed — allocation is the parent's. Ask: **24 states, 1 item,
2 tiles**.

## 0. Verdict in one paragraph

Static row identical to powered/detector siblings (0.7/0.7,
transparent, no collision, metal, map 0 NONE, drops itself by hand),
and uniquely among the powered siblings its recipe is landable
today — `zc:iron_ingot`, `zc:stick`, and `zc:redstone_torch` items
all exist. But its identity is entirely cart-side effects, and no
minecart of any kind exists: powered activator ejects passengers,
disables hopper carts, primes TNT carts, and repeatedly fires
command-block carts; **unpowered** activator re-enables hopper
carts — it is the only rail that acts while off, so even the
"inert" state is behaviour. Landing the row before the rail family
(connection solver, slope geometry, support) and minecarts would be
decoration that cannot trigger anything. Sequence: rail foundation
(shared, per `detector_rail.md` §4.1) → power chain (shared with
powered rail) → minecart kinds + passenger/container state →
activator effects at the composition root. `--` held until effects
work end-to-end; registration-first landing stays `-`.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified, 26.1 and 1.21.11 identical shape: block id 482/480,
**24 states** (26.1 states 11408–11431, default 11421; 1.21.11
11206–11229), item id 837/836, hardness **0.7**, blast **0.7**,
`filterLight` 0, emitLight 0, bounding box `empty` (no collision),
material `mineable/pickaxe`, **harvestTools absent** = no tool
required, drops itself, stack 64.

Wiki infobox: renewable, transparent, waterloggable, not flammable,
no lava ignition, **map colour 0 NONE** (do not clone a red/yellow
colour from the texture), note instrument default harp, sound type
**metal**. Breaking: pickaxe fastest, **always drops itself
regardless of tool** — hand 1.05 s, wooden pickaxe 0.55, stone 0.3,
copper 0.25, iron 0.2, diamond/netherite 0.15, golden 0.1. Encoding:
`ToolTag::Pickaxe` speed-only, `requires_correct_tool = false`,
`tool_tier = None` — the family clone trap (setting a harvest gate
like stone would be wrong).

Not a redstone conductor, not a power source: an active activator
powers no adjacent dust/lamp/device; its only redstone propagation
is the rail-to-rail chain (§1.3). Comparator reads nothing.
Fortune/Silk change nothing. Piston push reaction normal; breaks
and drops if a move leaves it unsupported. Mobs do not spawn on it;
only spiders/cave spiders/wardens path onto rails (Java).

### 1.2 Obtaining

Crafting, dump-verified shaped 3×3 (needs table) → **6**:

```text
iron_ingot  stick          iron_ingot
iron_ingot  redstone_torch iron_ingot
iron_ingot  stick          iron_ingot
```

6 iron ingots + 2 sticks + 1 redstone torch. All three ingredient
items already exist in `zc-items` (`zc:iron_ingot` material,
`zc:stick`, `zc:redstone_torch` block item), so unlike powered rail
(gold ingot) and detector rail (stone pressure plate) the recipe
row can land with the block under today's count model
(6/2/1, `needs_table = true`); exact shape recorded here for the
future grid. Survival obtainability of iron ingots themselves is
the smelting/nugget chain's problem, not this block's.

Generated loot: mineshaft minecart chest 1–4 at 27.1%, plus a
sulfur-cave mineshaft variant 1–4 at 23% on the current Wiki —
same `[verify]` as detector rail: confirm which target version
that variant belongs to before baking it into a 26.1 table.
Structures/loot absent here regardless.

### 1.3 States, placement, connection (shared family contract)

24 states = `powered` × `shape` (6 straight/ascending:
`north_south`, `east_west`, `ascending_east/west/north/south`) ×
`waterlogged`. **Never curves** — a curve shape must be
unrepresentable. Default `powered=false, shape=north_south,
waterlogged=false`. Allocate all 24 incl. waterlogged now
(append-only; dormant axis like leaves), or the family encoding
splits permanently.

Placement/support/connection are the shared rail contract detailed
in `detector_rail.md` §1.3 and `powered_rail.md` §1.2/§1.5; the
activator-specific notes:

- Support: top of a full block (incl. transparent full blocks and
  mechanism blocks), hopper, top slab, upside-down stairs/trapdoor.
  No side/bottom attach; side-click may redirect onto the top of
  the block under the destination cell. Support loss breaks and
  drops it on the block update — immediate, not scheduled.
- Java connection: two adjacent rails on non-opposite sides, three
  or more adjacent, **or none at all** → aligns with the **player's
  facing** (this resolves detector_rail.md's `[verify]` conflict in
  favour of placer-axis seeding for the shared solver — the
  Activator page states the Java rule explicitly, including the
  no-neighbour case). Existing rail connected to ≤1 rail re-orients
  east–west when a new rail is placed perpendicular. Ascending
  preference in Java is stated as "west or south" `[needs testing]`
  on the Wiki vs Bedrock's west > east > south > north — pin from
  decompiled `RailState`/`BaseRailBlock` before coding; do not pick
  by prose. Shape is history-dependent state, not a pure neighbour
  function.
- Geometry: flat plane 1/16 above support, outline 2/16 high,
  ascending inclined plane, outline half-block `[verify exact
  AABB/model endpoints]` — same open items as detector §1.4. Two
  Faithful textures `activator_rail` / `activator_rail_on` verified
  present in local f32 and f64 trees, not bundled. UV rotation by
  shape; no per-shape textures; item shows flat unpowered texture.

### 1.4 Power input and chain (shared with powered rail)

Activation inputs: adjacent active power component (torch, redstone
block, daylight detector, …); adjacent **strongly or weakly**
powered block; powered repeater/comparator facing it; powered dust
**configured to point at it or as a plus** — dust pointing elsewhere
does not activate it. Then the chain: an activated activator also
activates **connected** activator rails **up to eight away from the
original source** — one source lights up to 17. Non-connected
adjacent activators (parallel track, perpendicular stub) do not
join; plain/powered/detector rails break the chain (each booster
run needs its own source, and mixing powered + activator in one run
does not share power).

Timing: **instant, same game tick** the source flips, whole chain
atomically — a per-rail scheduled cascade would crawl at 1
rail/tick and mistime cart effects. Model as powered_rail.md §1.3:
`powered(pos)` = direct input, or graph distance ≤ 8 along shape
connections through activator rails to a directly-powered rail,
recomputed as one bounded edit set (cap walk at distance 9 from
the change; 3D graph, slopes climb). Initial `powered` computed at
placement (placed beside a torch or extending a live chain within
8 → comes up active). Turn-off is the same recompute; no per-rail
memory.

### 1.5 Cart effects — the block's identity

Effects trigger **as soon as any part of the minecart is on the
rail** (AABB contact, not centre-in-cell — same detection-volume
`[verify]` as detector §1.5), and are evaluated continuously while
contact lasts, not as a one-shot on entry. Track movement itself is
plain-rail behaviour (slight velocity loss; side entry turns east
or south, downhill on a slope) — activator neither boosts
(powered) nor brakes (inactive powered) nor emits (detector).

**Active (powered) activator:**

| Cart | Effect |
|---|---|
| Regular minecart with passenger | Cart shakes and **ejects** mobs incl. players; destination picked as normal dismount placement |
| Minecart with command block | Executes its command **every 4 game ticks** while on the rail |
| Minecart with hopper | **Disabled**: cannot pick up items (ground or container above) until re-enabled |
| Minecart with TNT | **Primed**: explodes after **4 seconds** (80 ticks), power proportional to cart speed over the rail `[verify exact formula/cap from decompiled TNT-cart code]` |
| Chest / furnace / empty regular | No effect (Java; furnace-cart activation is Bedrock/legacy — do not implement) |

**Inactive activator:** exactly one effect — **enables** hopper
carts. The disabled flag is persistent cart state: it survives
leaving the rail, and clears only on an inactive activator or by
breaking/re-placing the cart. Same-tick ordering is pinned by the
Wiki: a hopper cart stops picking up in the same tick it touches an
active activator or the rail under it turns on (it does not collect
that tick), and takes its first item in the same tick the rail
turns off again. This makes tick order (redstone flip → cart
contact effects → item pickup) observable and testable.

Negatives to pin: ejection applies to passengers of regular carts
only (container/command/TNT carts carry no passengers in Java);
priming is not re-triggered/reset by staying on the rail `[verify
fuse behaviour if cart remains/re-enters]`; command cart period is
4 ticks, not per-tick and not redstone-tick (2); activator does not
affect players/mobs/item drops standing on it directly — only via
a cart.

## 2. Current ZaCraftntion state

- **Absent.** No activator (or any rail) states/item/tiles/recipe.
  Registry schema can express the static row exactly as detector
  §2.1 (`NonFull`, opacity 0, Cutout, `has_collision = false`,
  hardness 0.7, blast 0.7, map 0, `SoundGroup::Metal` exists,
  push Normal, spawn_surface false, self-drop). One creative entry
  (flat/unpowered/dry), 23 variants hidden, save keys round-trip
  all 24 from day one.
- **Recipe ingredients all present** (§1.2) — the only powered
  sibling whose recipe is not ingredient-blocked. Count-model row
  6 iron / 2 stick / 1 redstone torch → 6, `needs_table`, guarded
  by recipe-key resolution.
- **No rail foundation**: no connection solver, support predicate,
  slope/flat quad geometry, UV rotation, rail targeting boxes,
  placement context (side-click redirect, placer-axis seed,
  water-source → waterlogged, multi-edit neighbour reorientation).
  Mesher emits axis-aligned boxes + `Cross` quads; a box fake
  cannot slope or rotate UVs. All shared with the other three
  rails — build once (`detector_rail.md` §4.1), activator is a
  consumer. Immediate neighbour-update seam (support pop,
  re-solve) still missing; scheduled-only pop is a visible
  deviation, shared with sponge/dispenser/concrete powder.
- **Redstone v1** (`crates/zc-behavior/src/redstone.rs`):
  `source_powers_direction` = lever/redstone block (all dirs),
  lit torch (not down). `is_neighbor_powering` = source, powered
  wire, or strongly powered solid — **weakly powered solid input
  missing** from the shared query (`is_weakly_powered_solid`
  exists but only torch-inhibit uses it); activator/powered rails
  need it, lamp arguably too — fix once in the shared query.
  **Dust direction does not exist** (wire has power, no connection
  shape), so the dust-pointing/plus rule is unrepresentable;
  inherited wire deviation, record on the rail. No
  repeater/comparator/daylight sources yet. Updates are scheduled
  delay-1 vs Minecraft same-tick: chain must still flip atomically
  in one step (+1 tick latency, consistent with lamp/torch), or
  the immediate seam gets built — owner call shared with powered
  rail. Wake coverage: chain rails beyond neighbour radius are
  reached only if the step recomputes the bounded component
  itself; `is_redstone_reactive` needs a rail arm.
- **No minecarts at all**: `EntityKind` = Pig / Zombie / Villager /
  ItemDrop / FallingBlock. No cart entity, rail-following physics,
  passenger/riding/dismount placement, container carts, hopper-cart
  enabled flag + item pickup, TNT cart priming/fuse/speed-scaled
  power, command cart (command blocks exist as blocks; no cart
  form, no 4-tick executor). `zc-behavior` depends only on
  registry + world and cannot see entities — effects must be
  evaluated at the composition root from contact snapshots (cart
  kind, AABB, passenger, hopper flag, speed) handed as plain data,
  with defined deterministic tick order: redstone flips → entity
  movement → contact collection → activator effects → pickup, so
  the same-tick hopper ordering in §1.5 holds. Do not fake effects
  on players/mobs walking over the rail.
- **Waterlogging** dormant axis only; contained-source flow,
  break-leaves-water, piston strips waterlogging — shared
  convention, all rails at once.
- **Generation**: no mineshafts/chest carts/loot; crafting is the
  only route, which is fine since the recipe is unblocked.

## 3. Gap table

| # | Gap | Severity | Notes |
|---|-----|----------|-------|
| 1 | Block absent: 24 states / item / 2 tiles | — | Faithful `activator_rail(_on)` verified f32+f64, not bundled |
| 2 | No rail foundation (solver/support/geometry/placement) | High | Shared 4-rail wave; placer-axis seed now Wiki-confirmed for Java |
| 3 | No minecart entity/physics/passengers | High | Identity blocker; eject needs dismount placement |
| 4 | No hopper/TNT/command cart kinds or their state | High | Enabled flag persists; TNT fuse 80 + speed power; command 4-tick |
| 5 | Power chain (≤8 connected, atomic, same-tick) unbuilt | High | Shared with powered rail; scheduled-atomic = +1 tick deviation |
| 6 | Weakly-powered-solid input missing in shared query | Med | Helper exists, query doesn't use it; lamp shares bug |
| 7 | Dust-pointing rule unrepresentable (wire shapeless) | Med | Inherited deviation; dot/away dust would wrongly activate |
| 8 | Behaviour cannot see entities | High | Root-owned contact snapshot seam; tick order pinned by hopper rule |
| 9 | Recipe landable today (all ingredients exist) | — | Count model 6/2/1 → 6; shape recorded §1.2 |
| 10 | Waterlogged axis dormant | Low | Allocate 24 now, mechanics with waterlogging wave |
| 11 | Mineshaft loot absent (+ sulfur variant `[verify]`) | Low | Crafting-only source meanwhile |

Clone traps to pin: 6 shapes not 10; map 0 NONE; hand-drop, no
harvest gate, pickaxe-fastest; not conductor/source; chain crosses
only connected activators (powered/detector/plain gap breaks it,
parallel track unlit, 17 max, 18th dark); **unpowered rail still
acts** (hopper enable) — an implementation that only evaluates
effects when powered is wrong; command period 4 ticks; TNT fuse
4 s not 4 ticks; furnace/chest carts unaffected in Java.

## 4. Plan (dependency order)

1. **Rail foundation** (shared wave, `detector_rail.md` §4.1):
   `RailKind` descriptor for all four rails (activator/powered/
   detector 24 states, plain 20), encode/decode + `is_rail`/
   `rail_kind`/`rail_shape`, support-face registry data +
   `rail_can_survive`, connection solver ported from decompiled
   logic (placer-axis seed, perpendicular re-orient, ascending
   preference pinned), placement context returning multi-edits,
   immediate-update seam for support pop/re-solve, flat/sloped
   quad geometry + UV rotation + powered tile, targeting boxes.
   Activator states/item/tiles/recipe land here.
2. **Power chain** (`zc-behavior` redstone + rail module, shared
   with powered rail): weakly-powered-solid into shared neighbour
   query; rail reactive arm; step = bounded component recompute
   (direct input set, distance ≤ 8 along connections, all flips
   one edit set); initial powered at placement; record dust-dot
   deviation. Scheduled-atomic vs immediate seam per owner call.
3. **Minecart minimum + kinds** (`zc-entities` + root): plain cart
   AABB, rail following (straight/ascending, side-entry turn),
   passenger riding + dismount placement, then hopper cart
   (inventory, pickup, persistent enabled flag), TNT cart
   (priming, 80-tick fuse, speed-scaled power `[verify formula]`),
   command cart (stored command, executor). Placement sequence /
   save-replay persistence for cart state incl. hopper flag.
4. **Activator effects** (composition root): per-tick contact
   snapshots; active → eject / disable / prime / command-every-4;
   inactive → enable; tick order redstone → move → contact →
   effects → pickup, pinning same-tick hopper stop/start.
   Shaking visual with passenger system.
5. **Deferred with systems**: mineshaft loot (27.1%, sulfur
   `[verify]`), waterlogging fluid details, mob pathing avoidance,
   metal sound playback, note instrument.

Tests to pin: 24-state round-trip + save keys; hand/pickaxe break
times; recipe counts/result/table + key resolution; support
matrix + immediate pop; connection matrix (placer-axis isolated,
perpendicular flip incl. existing rail, T/cross east–west never
curved, ascending preference, mixed rail types connect); geometry
flat/slope/UV/powered tile; targeting vs no collision; direct
input via lever/torch/strong solid/**weak solid**; chain 17 lit /
18th dark, sibling-rail gap breaks, parallel unlit, slope climbs,
atomic flip in one step, turn-off recompute; adjacent dust/lamp
not powered by active activator; eject player + mob with dismount
placement, empty/chest/furnace cart unaffected; hopper disable
persists after leaving, inactive rail re-enables, break/re-place
resets, same-tick stop/start ordering; TNT prime fuse exactly 80
ticks, power scales with speed (pinned values); command cart
fires every 4 ticks only while on active rail; effects require
AABB contact (straddling cart triggers, just-clear does not);
player/mob standing on rail unaffected.

## 5. Owner questions

1. Rail family wave (all four kinds' states/geometry/connection,
   behaviour per kind) vs activator alone? Recommend family —
   connection correctness needs siblings present.
2. Allocate full 24 incl. waterlogged now (recommended) vs 12
   dry-only?
3. Scheduled-atomic chain flip (+1 tick, consistent with
   lamp/torch) vs building the immediate-update seam in the rail
   wave (shared with sponge/dispenser/concrete powder)?
4. `--` criteria: hold until cart effects work end-to-end
   (recommended — effects are the identity, and the unpowered
   hopper-enable makes even a "passive" landing behavioural), or
   family criteria (states/power/geometry/recipe exact, carts as
   recorded deferral)? Registration-first landing stays `-`
   either way until the owner calls it.
5. Minecart kind order: plain+passenger first (eject testable),
   or hopper cart first (only kind both states affect)?

