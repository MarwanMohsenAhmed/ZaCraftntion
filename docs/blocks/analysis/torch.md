# torch — deep analysis and exact-parity plan

Status: studied; standing torch exists as state 18. Java Edition is the
target unless stated. Sources: Minecraft Wiki "Torch" and "Redstone
Torch" (accessed 2026-12-26), local PrismarineJS minecraft-data dumps
for Java 26.1 and 1.21.11, and the current ZaCraftntion code cited
inline. HEAD at analysis time: `3bd2c32`; the tree also contains
concurrent uncommitted parent work (farmland/wheat/redstone-ore and
sibling analyses), which this analysis does not touch or count.

## 0. Verdict in one paragraph

**The light is exact; the attachment is not.** State 18 is a
transparent, non-colliding, instantly breakable block emitting block
light **14**, with the correct 2×10×2-pixel standing outline, wood
sound group, stack-64 item, self-drop, and a 1-coal + 1-stick → 4
recipe. The lighting fixture already proves open-air falloff
`max(0, 14 - Manhattan distance)`. But Java has **two blocks** here:
`minecraft:torch` (one standing state) and `minecraft:wall_torch`
(four `facing` states), selected by the clicked face. ZaCraftntion has
only the standing state and no placement-support rule at all:
`try_place` accepts any clicked face, so a torch can be put on a
ceiling underside, floating beside a wall as a floor torch, on leaves
or another non-support, and even **into water or lava**, because fluid
cells are schema-replaceable. Nothing removes it when its support is
broken or moved, and flowing water/lava cannot enter its cell, so the
defining wash-away behaviour is inverted: the torch currently dams
fluid instead of being knocked off by it. Piston pop exists but drops
nothing. This block must not earn `--` until wall states, sturdy-face
placement, support-loss pop with drop, and fluid wash-away/destruction
all work; correct emission alone is only half a torch.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Java value |
|---|---|
| Standing block | `minecraft:torch`, **1 state**, no properties |
| Wall block | `minecraft:wall_torch`, **4 states**, `facing=north/south/west/east` (default `north`) |
| Item | `minecraft:torch` only; wall form has no item and drops the torch item |
| Stack | 64 |
| Hardness / blast resistance | 0 / 0 |
| Breaking | instant with hand or any tool; always drops one torch; no tool-durability cost for the instant break |
| Light emission | **14** for both forms |
| Light filtering | transparent, `filterLight 0`; does not block sky or block light |
| Collision | none (`boundingBox: empty` in both dumps) |
| Outline/model | standing element 2×10×2 px, centred (`x/z 7..9`, `y 0..10` in sixteenths); wall element is the same 2×10×2 element rotated/offset to lean from its support face **[verify exact model/outline coordinates from Mojang model JSON]** |
| Sound type | wood |
| Map colour | 0 NONE |
| Flammable / catches fire from lava | No / No |
| Note-block instrument | default harp |
| Block tag | standing torch is in `wall_post_override`; wall torch has none |
| Redstone | ordinary torch emits no signal and is not a conductor |

Dump check: Java 26.1 lists `torch` as block 194, state 3370, and
`wall_torch` as block 195, states 3371–3374; 1.21.11 has the same
shape at block 193/state 3169 and block 194/states 3170–3173. Both
rows agree on hardness 0, resistance 0, stack 64, transparent,
`emitLight 14`, `filterLight 0`, empty collision, and drop = torch
item. Only the numeric ids moved; the semantics did not.

`facing` on `wall_torch` is the direction the **top of the torch
leans toward**, i.e. away from the support block. Clicking the east
face of a wall produces `facing=east` in the cell east of the wall;
the support is the neighbour in the opposite direction. Getting this
sign backwards is the classic clone trap (compare dispenser, which
faces the player).

### 1.2 Obtaining

- Crafting: coal **or charcoal** above a stick, shaped vertical pair,
  yields **4 torches**, fits the 2×2 inventory grid (no table).
- Natural generation: mineshaft corridor supports, village lamp posts
  and houses, stronghold rooms, igloo basements, woodland mansions,
  pillager-outpost tops, bonus-chest surroundings, ancient cities, and
  the four exit-portal torches in the End.
- Loot: mineshaft chests 1–16 at 65.7%, trial-chamber supply/corridor
  chests 3–6 at ~20%, savanna house chests 1–2 at 11.3% (Wiki table;
  sulfur-cave variant rows are version-scoped **[verify]**).
- Ingredient in: lantern (8 iron nuggets around a torch in Java's
  shaped recipe — verify exact pattern when lantern lands) and jack
  o'lantern (carved pumpkin + torch). Coloured/underwater torches are
  Bedrock/Education only and out of scope.
- Renewable through coal/charcoal; charcoal makes the first-night
  loop tool-independent once a furnace exists.

### 1.3 Placement and support

Placement is attachment, not free placement:

- Clicking a valid **top** face places standing `torch` in the cell
  above the support.
- Clicking a valid **side** face places `wall_torch` in the adjacent
  cell, `facing` pointing away from the support.
- Clicking a **bottom** face never attaches underneath; there is no
  ceiling torch.
- General rule: the attachment face must be a sturdy face of a solid
  block. The Wiki's placement summary: top or sides of most solid
  blocks, with top-only exceptions including top-half slabs, fences,
  walls, hoppers, and 8-layer snow; glass/stained glass, soul sand,
  pistons, and spawners accept torches despite not being ordinary
  opaque cubes. The redstone-torch page states the underlying shape
  rule more precisely: top of a block at least 16 px tall with a
  2×2-px surface under the torch centre (fence post, pane, chain), or
  a full side surface (glass, stair back, open trapdoor). Treat the
  exact predicate as **sturdy-face data per block/face**, not as
  "opaque full cube": glass is the standing counterexample in both
  directions (transparent, yet valid on top and sides).
- Invalid-surface clicks can **snap** to a valid attachment adjacent
  to the same target cell: clicking the side of a fence standing on
  the ground puts a standing torch on the ground beside the fence.
  The candidate search order is observable and must be pinned from
  decompiled placement code, not guessed **[verify order]**.
- Some supports require sneaking because their use action wins the
  click (containers, interactables); that is an interaction-priority
  rule, not a support rule.
- A torch cannot be placed into water or lava and cannot be
  waterlogged. Rain does not extinguish it; a placed torch burns
  indefinitely with no fuel.
- Support is continuous, not placement-only: if the attachment block
  is moved, removed, or destroyed, the torch is removed and drops
  itself as an item. This applies to the block below a standing torch
  and the block behind a wall torch, on every removal path (mining,
  explosion, piston move, setblock, falling support converting to an
  entity).

### 1.4 Light behaviour

- Emission 14 at the torch cell; block light falls by 1 per taxicab
  step through transparent cells, so level 1 reaches 13 steps away in
  open air. Opaque blocks stop it; there is no line-of-sight or
  inverse-square term.
- Since Java 1.18, most hostile Overworld spawns require block light
  0, so any cell at level ≥1 is spawn-safe from that rule; the
  torch's practical radius is the full 13-step diamond, clipped by
  geometry. Sky light is a separate channel and does not substitute.
- Torches melt snow layers within taxicab distance 2 and ice within
  taxicab distance 3. This is a light-level consumer (snow/ice check
  local light), not a torch tick; soul torches at 10 do not melt.
- Held/dropped torch items emit no dynamic light in vanilla Java.
- Flame and smoke particles rise from the head (offset outward on a
  wall torch); purely cosmetic, client-side, no gameplay state.

### 1.5 Water, lava, pistons, falling blocks, explosions

- **Water flowing into the torch cell** removes the torch and drops
  it as an item; the water then occupies/flows through the cell. The
  torch is not waterloggable and cannot be placed underwater.
- **Lava flowing into the cell** destroys the torch with **no drop**.
- A piston pushing the torch, or pushing another block into its
  cell, pops it as a dropped item; torches are never pushed as
  blocks (push reaction: destroy). Moving the support has the same
  pop-with-drop result via the support rule.
- Gravity blocks: sand/gravel directly above a torch do not start
  falling while the torch occupies the cell beneath them; a falling
  block landing on a solid block with a torch above it breaks into
  its item; with air under the torch it falls through onto the
  surface below. The torch survives all three.
- Blast resistance 0: any explosion reaching it destroys it; loot
  follows the generic explosion drop decay (1/power), so a torch at
  the centre usually drops nothing and one at the fringe usually
  drops itself **[verify exact decay integration when explosions are
  reworked]**.
- Fire does not consume or spread from a torch; it is not flammable
  and does not catch fire from lava (lava flow destroying it is the
  fluid rule above, not ignition).

## 2. Current ZaCraftntion implementation

### 2.1 What is already exact

- **State/row:** `builtin::TORCH` = 18, key `zc:torch`
  (`crates/zc-registry/src/builtin.rs`). Def: opacity 0, emission 14,
  no face occlusion, cutout layer, `NonFull` shape, no collision,
  hardness 0, no tool tag.
- **Props arm:** wood sound, `PushReaction::Destroy`,
  `spawn_surface = false`; blast 0, map colour 0, ignite/burn odds 0
  by default — all matching Java. Self-drop comes from the
  base-key default (`p.drop = key.split('/')`), and the item row
  `block_item("zc:torch", TORCH)` gives stack 64.
- **Light:** emission feeds the generic lighting engine;
  `fixture_02_torch_falloff` in `zc-lighting` tests asserts
  `max(0, 14 - Manhattan)` over a 31³ volume, and cave/border/
  removal fixtures cover leakage and ghost-light cleanup. This part
  needs no torch-specific work.
- **Geometry/targeting:** meshing `TORCH_EXTENTS` and physics
  `non_full_shape` agree on `7/16..9/16 × 0..10/16 × 7/16..9/16`;
  raycast targets the real extents, collision is `None`, and
  placement-overlap checks ignore it. Meshing test fixture 08 pins
  quad counts and wall culling of the flush bottom face.
- **Tiles:** Faithful `torch_top/side/bottom` (tiles 20/21/22) are
  bundled in both 32x and 64x packs and mapped per face. Java uses
  one `torch.png` with model UVs; the three-tile split is a local
  atlas adaptation, visually equivalent for the standing form.
- **Recipe:** `zc:torch` ×4 from 1 coal + 1 stick,
  `needs_table: false` (`crates/zc-items/src/lib.rs`). Count and
  table-gate are right; the shaped vertical pattern is not modelled
  (shared crafting limitation), and charcoal does not exist yet.
- **Breaking:** hardness 0 → `break_ticks` returns 1; creative
  instant-break works; `resolve_loot` returns one torch for any held
  item including empty hand. One deviation: the viewer's mining
  completion calls `damage_tool` unconditionally, so breaking a
  torch with a tool costs durability that Java does not charge.
- **Piston classification:** torch is `Poppable` in
  `zc-behavior/src/piston.rs` (also via `PushReaction::Destroy`), so
  it is never pushed and does not count toward the 12-block limit.
- **Falling blocks:** `is_falling_support` correctly excludes the
  torch, and the entity landing path breaks falling blocks on a
  torch occupant. The "sand rests on torch without converting" half
  is only approximated by the support predicate — see gaps.
- **No redstone emission:** ordinary torch is absent from the source
  predicates, matching Java.

### 2.2 What is missing or wrong

1. **No `wall_torch` states at all.** No registry rows, keys, tiles
   mapping, shapes, or placement branch mention wall torches; the
   BLOCK-LIST entry is unimplemented. Side-face clicks place the
   standing state floating beside the wall. This is the largest gap:
   half the block family (4 of 5 states) does not exist.
2. **No placement-support gate.** `try_place` in
   `crates/zc-sim/src/interaction.rs` special-cases levers, command
   blocks, pistons, logs, leaves, and sapling soil — but not torches.
   Any replaceable target cell accepts a torch regardless of clicked
   face or support: ceiling undersides, leaf sides, glass panes,
   air-adjacent faces, and the sides of other torches all "work".
   There is also no invalid-surface snap-to-valid-attachment search.
3. **Torch can be placed into fluids.** Water and lava cells are
   `replaceable: true`, so placing a torch while aiming through/into
   a fluid replaces the fluid cell with a lit torch underwater. Java
   refuses; this also breaks the "cannot waterlog" identity.
4. **Support loss does nothing.** Torch has no `update_delay`, no
   `update_priority`, and no `scheduled_update` dispatch arm in
   `zc-behavior`; `neighbor_changed` never schedules it. Mining,
   exploding, or piston-moving the support leaves a floating lit
   torch forever. The drops channel (`BehaviorOutcome.drops`) exists
   and is already used by saplings/plants, so this is wiring, not
   new architecture — but see the immediacy question in §4.
5. **Fluids cannot wash it away.** `try_flow_down` and
   `try_flow_into_target` in `zc-behavior/src/fluid.rs` only enter
   air or same/opposite fluid; a torch cell is treated as a solid
   dam ("Solid, torch, slab, lantern…"). Water never pops it, lava
   never destroys it. The same hole affects every wash-away block
   (plants, wire, levers, saplings), so the fix belongs in the fluid
   engine with a per-block wash policy, not in a torch arm.
6. **Piston pop drops nothing.** The piston classifier comment says
   "popped to air (no drops)"; Java drops the torch item both when
   pushed directly and when a block is pushed into its cell. The
   outcome drops channel is not populated on this path.
7. **Explosion loot absent.** TNT explosion deletes destructible
   blocks with no drops at all (shared explosion limitation); the
   torch's blast-0 row means it is always destroyed in radius, but
   the 1/power drop decay does not exist yet.
8. **Charcoal path absent.** No charcoal item, no furnace/smelting,
   so the recipe's coal-or-charcoal alternative is unrepresentable;
   the any-of group mechanism exists and can carry it once the item
   lands. Lantern/jack-o'lantern consumer recipes are likewise
   absent (lantern block/item exist without a recipe).
9. **No snow/ice melting consumers.** Snow layers and ice blocks do
   not exist, so the distance-2/3 melt rules have nothing to act on;
   record them as light-consumer contracts for those waves, keyed to
   local block-light level rather than torch identity.
10. **No particles, no generation.** No particle system exists for
    flame/smoke; terrain/structures place no torches (no mineshafts,
    villages, strongholds, or bonus chests), so survival supply is
    crafting-only. Held-torch dynamic light correctly does not
    exist and must not be added as a "feature".
11. **No sturdy-face data anywhere.** `BlockProps` has no
    support-face field and no `is_face_sturdy` query exists in any
    crate; sapling soil, wire support, falling support, and plant
    support are four separate ad-hoc predicates. Torch placement is
    the consumer that forces the general query (fences, walls,
    panes, stairs, trapdoors, hoppers all need per-face answers when
    they land), and `wall_post_override` post-shape behaviour needs
    the tag concept or an explicit predicate when fences/walls land.
12. **Zero tests name placement/support/water for torch.** Existing
    tests cover emission, falloff, extents, and targeting; nothing
    pins refusal on a ceiling, wall-state selection, support pop,
    wash-away, or piston drop — which is how gaps 2–6 shipped green.

## 3. Gap table

| Area | Java | ZaCraftntion today | Severity |
|---|---|---|---|
| Standing state | `torch`, 1 state | state 18, exact row | — |
| Wall states | `wall_torch` ×4 facing | absent; side click floats standing torch | **H** |
| Emission/falloff | 14, −1/taxicab | exact, fixture-tested | — |
| Placement support | sturdy top/side face, snap fallback | none; any face/cell | **H** |
| Placement into fluid | refused, no waterlogging | replaces water/lava cell | **H** |
| Support loss | pop + drop, every path | floats forever | **H** |
| Water flow | wash away + drop | torch dams water | **H** |
| Lava flow | destroy, no drop | torch dams lava | M |
| Piston push | pop + drop | pop, no drop | M |
| Falling block | rests/breaks/falls-through rules | break-on-landing only | M |
| Recipe | coal/charcoal + stick → 4, 2×2 | coal only, pattern unmodelled | M |
| Breaking | instant, self-drop, no durability | instant, self-drop, durability charged | L |
| Explosion | destroyed, 1/power drop decay | destroyed, no drop ever | M (shared) |
| Snow/ice melt | dist 2 / dist 3 | blocks absent | defer |
| Particles | flame + smoke | no particle system | defer |
| Generation/loot | structures + chests | none | defer |
| `wall_post_override` | fence/wall post shape | no fences/walls/tags | defer |

## 4. Exact-parity plan (dependency order)

1. **Sturdy-face query (`zc-registry`).** Add per-face support data:
   a `sturdy_faces` mask on `BlockProps` (or a shape-derived query
   with explicit overrides) answering "can a torch attach to this
   face of this state". Seed it from landed blocks: full cubes all
   faces sturdy except where Java says otherwise, glass/stained
   glass sturdy, top slab top-only, leaves/saplings/plants/wire/
   torch/fluids none. Every future connection-shape block (fence,
   wall, pane, stairs, trapdoor, hopper) fills its row when it
   lands. Do not derive from opacity or collision alone — glass
   (transparent, sturdy) and leaves (colliding, not sturdy) are the
   anti-clone pins.
2. **Wall states (`zc-registry`, append-only).** Allocate four
   `zc:wall_torch/facing_*` states after the current registry end
   (parent allocates ids; this analysis claims none). Same def as
   standing except key; props arm shared with `zc:torch`, drop
   forced to `zc:torch`. Add `wall_torch_facing` /
   `is_torch_family` helpers beside the log/leaves descriptor
   helpers. Save/replay need no format change if keys round-trip;
   Anvil translation maps `minecraft:wall_torch[facing=…]` here.
3. **Placement selection (`zc-sim`).** In `try_place`, when the held
   item is the torch item: candidate attachments in Java's search
   order **[verify order from decompiled `getStateForPlacement`]** —
   clicked face first (top → standing, side → wall facing away from
   support, bottom → invalid), then snap fallbacks adjacent to the
   same cell. Refuse when no candidate support is sturdy, when the
   target cell holds fluid, or when the target is not replaceable.
   Sneak-to-place against interactables follows the general
   interaction-priority rule when that lands.
4. **Support-loss pop (`zc-behavior`).** Torch family gets a
   neighbour-update step: standing checks sturdy face below, wall
   checks sturdy face behind (`facing` opposite); on failure, edit
   to air + `outcome.drops.push((pos, "zc:torch"))`. Decide
   immediacy once with the shared immediate-update seam
   (sponge/dispenser/note/bed analyses): Java pops in the same
   neighbour update, so a delay-1 scheduled pop is an observable
   deviation (one tick of floating light, falling-block and fluid
   interactions in between). If the seam is not built yet, schedule
   delay 1 and record the deviation explicitly — do not present it
   as parity. Wake coverage must include piston moves, explosions,
   falling-support conversion, and setblock/fill paths, i.e. every
   edit-application route, not only player mining.
5. **Fluid wash policy (`zc-behavior`).** Generalise flow entry:
   replaceable-by-fluid blocks declare wash behaviour — water pops
   with drop, lava destroys without drop (torch, plants, wire,
   lever, sapling family each pin their own row). Flow-down and
   horizontal entry both consult it; the fluid then occupies the
   cell under normal level rules. Placement refusal into fluid
   (step 3) plus wash-away together restore "no underwater torch".
6. **Piston/explosion drops (`zc-behavior`).** Poppable
   classification gains a drop key; piston push and push-into-cell
   emit it. Explosion drop decay is the shared explosion rework;
   torch pins blast 0 + decay participation, nothing torch-specific.
7. **Geometry (`zc-meshing` + `zc-physics`).** Wall outline/targeting
   boxes per facing and a rotated wall model element reusing tiles
   20/21/22 (no new atlas tiles). Meshing and physics extents must
   stay in lockstep per facing; screenshot-verify lean direction and
   head height on the Vega run. Exact model/outline coordinates
   from Mojang model JSON **[verify]**, not eyeballed.
8. **Recipe/consumer completion (`zc-items`).** Charcoal item +
   any-of `{coal, charcoal}` when furnace lands; lantern and jack
   o'lantern recipes with their blocks; shaped-pattern modelling is
   the shared crafting-grid work. Remove tool-durability charge for
   hardness-0 breaks in the viewer mining path.
9. **Deferred consumers, recorded not faked:** snow/ice melt radii
   (light-level keyed), flame/smoke particles, structure generation
   and chest loot, `wall_post_override` fence/wall post shapes,
   bonus-chest and exit-portal regeneration.

## 5. Test pins

- Registry: state 18 emission 14/opacity 0/no collision/hardness 0;
  wall states share the row, drop `zc:torch`, map 0, push Destroy.
- Placement: top face → standing; each side face → wall with
  `facing` away from support (sign pin); ceiling click refused or
  snapped per verified order; fence-side snap example; glass top and
  side accepted; leaves/pane/torch side refused; into water and lava
  refused; item consumed only on success.
- Support: mine support → pop + one torch drop, light removed same
  update (or recorded 1-tick deviation); wall support mined; piston
  moves support; explosion removes support; sand support converts
  to falling entity and torch pops.
- Fluids: water flows horizontally and downward into torch → drop +
  water occupies cell; lava both directions → no drop; torch beside
  still water survives; rain/no-fluid neighbour change does nothing.
- Piston: direct push pops with drop; block pushed into torch pops
  with drop; torch does not count toward 12.
- Falling: sand above torch does not convert; falling sand onto
  torch-over-solid breaks to item, torch survives; air under torch
  falls through.
- Light: existing falloff fixture stays; wall torch emission equals
  standing; removal relights with no ghost (existing fixtures).
- Loot/recipe: break with hand/wooden pickaxe/sword → one torch, no
  durability loss; recipe coal and charcoal each yield 4 without a
  table.

## 6. Owner questions and uncertainties

1. **Immediate-update seam now or recorded deviation?** Torch pop,
   sponge absorption, dispenser trigger, note-block edge, and bed
   partner cleanup all want same-update neighbour reactions. Building
   the seam once is the architecture answer; scheduling delay-1 pops
   per block is five observable deviations. Recommend: seam first,
   torch as its simplest consumer.
2. **`--` criteria:** recommend holding until wall states + support
   placement/pop + fluid wash land; particles/generation/melt as
   named deferrals. The standing-only torch is the most-used light
   source in the game — shipping it floating and waterproof teaches
   wrong mechanics everywhere.
3. **Sturdy-face data shape:** mask on `BlockProps` vs shape-derived
   query with overrides. Recommend the mask: Java's exceptions
   (glass, hopper top, pane top) are data, and every future block
   wave then answers one explicit question.
4. Uncertainties flagged, not asserted: placement snap candidate
   order, exact wall model/outline coordinates, explosion decay
   integration point, sulfur-cave loot rows, lantern recipe pattern.
   All are Mojang-data/decompiled pulls, none should be guessed.
