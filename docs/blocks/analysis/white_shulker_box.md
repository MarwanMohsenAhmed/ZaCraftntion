# white_shulker_box — deep analysis and exact-parity plan

Status: studied; absent entirely (no states, item, texture, behavior, or
container GUI in `crates/`; only the BLOCK-LIST entries at lines
696–712). Java Edition is the target unless stated. Sources:
PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json`/`items.json`
(local `~/workspace/minecraft-data-ref/`, read directly), Minecraft
Wiki "Shulker Box" (searched 2026-12-26), and the current ZaCraftntion
code cited inline. No state/tile/item ids are claimed — allocation is
the parent's serialised job; this file states counts only
(**6 states, 1 item** for white; **102 states, 17 items** for the
family, plus entity-model texture sheets, §3.7).

## 0. Verdict in one paragraph

The white shulker box is not a dyed cube with a chest GUI bolted on;
it is the programme's hardest container because its inventory lives in
**two places**: a 27-slot block entity while placed, and **per-stack
item data** while carried — breaking it (by hand, piston push, or
explosion) drops the box item *with its contents inside*, never
spilling, which is the exact inverse of every other container's
removal contract (chest/dispenser/furnace spill). That one rule forces
three systems that do not exist yet: (1) the shared block-entity store
designed in the dispenser/chest analyses, (2) a **per-stack metadata**
channel — today `ItemStack` is `{item, count}` and loot returns
`Vec<(ItemId, u8)>`, so a filled box literally cannot be represented,
let alone merged, saved, dyed, renamed, or tooltip-listed — and (3) a
container GUI with cursor stack and shift-click, including the
nesting ban (a shulker box may enter any container *except* another
shulker box or a bundle, so the GUI transfer rules are kind-aware, not
generic). On top of that it is a six-direction facing block whose
opening animation expands its collision box to 1.5 blocks and pushes
entities, whose closed form is redstone-conductive and open form is
not (with no neighbour update — a BUD-state quirk), and whose model is
an entity sheet, not atlas tiles. Landing an inert 6-state row first
would fake parity and must not earn `--`; land it inside/after the
block-entity wave, as the per-stack-data proving case.

## 1. Minecraft spec

### 1.1 Identity and static properties

Family: 17 blocks (`shulker_box` undyed purple-grey + 16 dye colours),
each **6 states**: `facing` ∈ {north, east, south, west, up, down}
(dump 26.1: white is block 678, states 14870–14875, default 14874 =
up; 1.21.11: block 676, states 14668–14673; item stack **1** in
both). No `waterlogged`, no `open` state — openness is block-entity
animation state, not a blockstate. The state helper must be
kind-parameterised from day one (`shulker_state(colour, facing)`),
exactly as the chest analysis recommends for chest kinds; white is the
representative row, the other 16 differ only in colour data (map
colour, texture sheet, dye recipe).

| Property | Value | Source |
|---|---|---|
| Hardness / blast resistance | 2.0 / 2.0 | dump + Wiki |
| Tool | `mineable/pickaxe`, pickaxe fastest, **no harvest gate** — hand breaks and drops the box with contents | dump + Wiki |
| Transparent / light | transparent, `filterLight` 1, emission 0 | dump |
| Collision / outline | full cube closed; opening expands the box 0.5 into the facing direction (1.5 total), pushing entities; open box keeps the expanded shape | Wiki |
| Map colour | white dye colour `[verify exact map id against Mojang data — expected COLOR_WHITE]` | Wiki (colour family) |
| Sound | dedicated shulker-box open/close sounds; block place/break sounds are the shulker-box group `[verify group name]` | Wiki |
| Flammability | non-flammable, not fuel | Wiki |
| Piston | push **breaks** it, dropping the item with contents; sticky piston cannot pull it | Wiki |
| Redstone conduction | conductive while closed, **non-conductive while open**, and opening/closing sends **no neighbour update** (BUD quirk) | Wiki |
| Comparator | reads fullness (standard container formula) even when the box cannot be opened | Wiki |
| Observer | detects opening and closing | Wiki |

### 1.2 Placement and facing

Placed by a player, the box faces **toward the player** — i.e.
`facing` is the direction its lid opens: on a floor it opens up, on a
wall sideways, on a ceiling upside-down. This is the clicked-face
normal, not look yaw: all six facings are reachable from ordinary
placement, unlike chests (4 yaw facings). A dispenser can also place
shulker boxes (facing away from the dispenser) — dispenser behaviour
is absent here, recorded as a consumer. Placement needs no support:
a shulker box floats like a chest; breaking the block beneath it does
nothing.

### 1.3 Opening, obstruction, animation

Right-click opens the 27-slot GUI (same layout as a single chest).
Opening requires a clear half-block volume in front of the lid: the
expanded hitbox (lid travelling 0.5 into the facing cell) must not
intersect any other hitbox — solid opaque blocks, boats, and shulkers
block it; an upside-down slab or upper trapdoor in front still allows
opening. While opening/open, the collision box is the expanded
1.5-block shape and physically pushes entities standing in the lid's
path — this is a real movement interaction (used for shulker-box
elevators/pushers), not just visuals. The lid animation is
block-entity state (`open_count` / animation progress) rendered from
the entity model; closing reverses it. Multiple players can have the
same box open; the lid state follows the viewer count `[verify exact
open_count semantics against decompiled ShulkerBoxBlockEntity]`.

### 1.4 Contents: the two-homes rule

- 27 slots, stack rules per item as usual; **shulker boxes (any
  colour, filled or empty) and bundles cannot be placed inside** —
  the GUI/hopper insertion predicate must refuse them. Every other
  container (chest, ender chest, barrel, hopper, dispenser…) accepts
  a shulker box item, which is what makes ender-chest + shulker the
  canonical portable-storage stack.
- **Breaking keeps contents in the item**: mining, piston push, and
  explosion all drop one box item carrying the full 27-slot inventory
  (and custom name, if renamed). Explosion always drops it — no
  explosion loot decay for this block. Contents are never spilled as
  item entities on block removal.
- **Destroying the item spills**: if the dropped box item entity is
  destroyed (lava, fire, cactus, void despawn rules `[verify void]`),
  its contents drop as item entities. So the spill contract exists,
  but on the *item-entity* path, not the block path.
- Tooltip lists contents (top entries + count summary) when held or
  hovered in a container GUI.
- Creative pick-block (middle click) copies contents + name
  (Ctrl-pick semantics are the default for this block `[verify]`).
- Hoppers feed and extract through the usual faces, respecting the
  nesting ban on insertion.
- A renamed box keeps its name through break/place and dyeing; the
  GUI title shows the custom name.

### 1.5 Recipes and dyeing

- Undyed box: 2 shulker shells + 1 chest (shapeless column:
  shell/chest/shell). Shells drop from shulkers in end cities — mob,
  dimension, and structure all absent here, so survival acquisition
  is endgame-blocked regardless; the recipe can still be registered.
- Dyeing: any shulker box + 1 dye → that colour, **contents and name
  retained** (white = white dye). This is a data-preserving recipe:
  the crafting system must copy per-stack data from ingredient to
  result, a capability no current recipe has.
- Undyeing: use a dyed box on a water cauldron → undyed box, water
  level −1, contents retained. Cauldron absent; recorded consumer.

### 1.6 Other consumers and negatives

- Piglins become hostile when a player opens or mines any shulker box
  (guarded-by behaviour, shared with chest/barrel/gold blocks).
- Not a beacon base, not an enchanting power source, does not conduct
  while open (above), cannot be opened through the lid-blocked face,
  contents do not drop on block break (the defining negative — any
  generic "container spills on removal" centralisation must
  special-case this kind *by descriptor flag*, not by name check).
- Generation: none in the overworld; end-city loot contains shells,
  not boxes `[verify]`.

## 2. Current ZaCraftntion behaviour

Absent entirely. `grep -rn shulker crates/` returns nothing; the only
mentions are BLOCK-LIST lines 696–712, all unmarked. The registry is
at 776 states / 317 tiles at time of writing, none of them shulker.
What exists that this block would consume, and where it falls short:

- **No block-entity store.** `zc-world` stores state ids + light
  nibbles only; the dispenser analysis designed the plain-data store
  (item keys, not `ItemId`, for dependency reasons) and the chest
  analysis made chest its first/co-first consumer. Shulker must be a
  kind in that same store, with two extra BE fields chest doesn't
  need: lid animation progress and viewer count.
- **No per-stack data — the hard wall.** `ItemStack` in
  `crates/zc-items/src/lib.rs` is `{item: ItemId, count: u8}`;
  `Inventory::add` merges purely on `slot.item == stack.item`; loot
  resolution returns `Vec<(ItemId, u8)>`. A filled white shulker box
  needs 27 slots + optional name riding on the stack, must never merge
  (stack size 1 helps, but two filled boxes must also never compare
  equal for merging/sorting), must survive inventory → drop entity →
  pickup → container → save, and must be copied by the dye recipe and
  creative pick. None of these channels exist.
- **No container GUI.** `zc-ui` has creative inventory only; no cursor
  stack, shift-click, or kind-aware insertion refusal (nesting ban).
  Player inventory also isn't persisted yet, so box-in-inventory
  persistence must land with player-section save or contents duplicate
  / vanish across save-load (same warning as chest).
- **No use-on-block seam.** Right-click dispatch is hard-coded arms in
  `try_place` (lever toggle); opening a container, dyeing via
  cauldron, and sneak-bypass placement against a box all need the
  general seam the door/sign analyses specify.
- **Placement facing is yaw-only.** Command blocks/pistons orient from
  look direction; logs use clicked-face axis. Shulker needs the
  clicked-face *normal* as a 6-way facing — closest existing logic is
  the log axis arm in `zc-sim` interaction, but facing ≠ axis.
- **Mesher is per-face atlas tiles.** A shulker box is an entity model
  (base + lid, lid slides/rotates on opening) textured from
  `entity/shulker/shulker_<colour>.png` sheets. Faithful clones here
  carry `block/white_shulker_box.png` (the flat block texture) but the
  entity sheets were not in the sparse clone listing checked; either
  way the tile mesher cannot express a two-part animated model, and
  the expanded open collision shape has no physics representation
  (single static AABB per cell everywhere).
- **Removal/spill centralisation doesn't exist yet**, which is
  actually convenient: the "shulker keeps contents" flag can be
  designed into the edit-application layer from the start instead of
  retrofitted. But today mining loot, explosion loot decay, piston
  push/pull (`PushReaction` schema exists), and item-entity
  destruction (lava burns drops; contents-spill on item death absent)
  would each need the shulker branch.
- **Redstone model can't express it**: conduction is derived from
  opacity in `zc-behavior`; "conductive closed / not open / no update
  on toggle" needs the emission/conduction profile the
  detector/pressure-plate analyses already demand, plus comparator
  analog output and observer — all absent.
- **Acquisition chain absent**: no shulker mob, End dimension, end
  city, chest item exists (chest block itself absent), only 2 of 16
  dye items exist (yellow/red), no cauldron, no anvil rename, no
  piglins. Survival-unobtainable even if the row landed today.

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | No per-stack item data (contents+name on stack, merge equality, loot channel, drop entity, save) | blocker | zc-items + zc-save + zc-entities |
| 2 | No block-entity store (27 slots + lid anim + viewers), save section, replay hash | blocker | zc-world (shared design) |
| 3 | No container GUI / cursor / shift-click / nesting-ban insertion predicate | blocker | zc-ui + root |
| 4 | No use-on-block seam (open, sneak-bypass, cauldron undye) | blocker | zc-sim |
| 5 | Six-way clicked-face facing placement | medium | zc-sim |
| 6 | Entity-model rendering (base+lid, animation), Faithful entity sheets | medium | zc-render |
| 7 | Dynamic expanded collision shape + entity pushing while opening | medium | zc-physics + zc-sim |
| 8 | Removal contract: keep-contents on mine/piston/explosion; spill only on item-entity destruction | medium | edit-application layer |
| 9 | Data-preserving dye recipe (copy contents+name); 14 missing dyes; cauldron undye | medium | zc-items |
| 10 | Conduction profile (closed yes/open no/no update), comparator fullness, observer | medium | zc-behavior |
| 11 | Tooltip contents listing, custom-name GUI title, creative pick copies data | small | zc-ui |
| 12 | Hopper insert/extract with nesting ban; dispenser placement | deferred | behavior (absent systems) |
| 13 | Piglin guarded-by anger on open/mine | deferred | zc-entities |
| 14 | Shulker mob / End / end city shell source | deferred | dimensions/structures |

## 4. Dependency-ordered plan

1. **Per-stack data design first (owner decision, §5).** Add an
   optional boxed payload to `ItemStack` (container contents as
   item-key slots + optional name), define equality (payload stacks
   never merge), thread it through `Inventory`, item-drop entities,
   loot return type, and save format. This is bigger than shulker:
   renamed items, enchanted tools, written books, and banners all
   need it — design once, shulker is the proving case.
2. **Block-entity store** per dispenser/chest design, kind-parameterised;
   shulker kind carries 27 slots + lid progress + viewer count.
   Save-v2 tagged section + replay hash inclusion in the same wave.
3. **Registry row**: 6 states/colour via descriptor table (17 rows:
   colour, map colour, dye item key), hardness/blast 2.0, pickaxe
   speed no gate, `filterLight` 1 → opacity 1, push reaction
   destroy-on-push/no-pull, stack-1 item per colour. Allocate the
   family together (102 states) or white alone — owner call; family
   together is cheaper per block and the descriptor makes it one row
   each.
4. **Placement**: clicked-face normal → facing in `try_place`;
   sneak-bypass via use seam so placing against an openable box works.
5. **Open/GUI**: use-on-block opens container screen; obstruction
   check (half-block volume in facing direction vs block+entity
   hitboxes) before opening; lid animation state in BE; GUI insertion
   predicate refuses shulker/bundle kinds; tooltip + name title.
6. **Removal contract** at edit application: descriptor flag
   `keeps_contents_in_item` — mine/piston-push/explosion produce one
   payload stack; item-entity destruction spills payload contents.
   Pin the negative in tests: no spill on any block-removal path.
7. **Physics**: open/opening expanded AABB (state from BE, queried by
   physics through the world) + entity push during lid travel.
8. **Rendering**: BE render pass drawing base+lid from entity sheets
   (pull Faithful `entity/shulker/` sheets into both packs with
   licence credit, as with other tiles); interim closed-cube tile
   composite only if labelled placeholder.
9. **Recipes**: shell+chest undyed; dye recipes with payload copy
   (needs the 14 missing dye items); cauldron undye when cauldron
   lands.
10. **Redstone**: conduction profile + comparator fullness + observer
    hooks when those systems land; record the no-neighbour-update BUD
    quirk as an explicit test so a future "fix" doesn't erase it.
11. **Test matrix**: break keeps contents (hand/pickaxe/piston/
    explosion), item destruction spills, nesting refused in GUI and
    hopper, dye preserves contents+name, obstruction refuses open,
    lid pushes entity, save/load round-trip placed + carried,
    comparator fullness, closed-conducts/open-doesn't with no update.

## 5. Owner questions

1. Per-stack payload shape: generic boxed `ItemData` enum now
   (container/name/enchantments later) vs shulker-only payload that
   gets generalised later? (Recommended: generic enum, one variant.)
2. Land the whole 17-colour family (102 states) in the BE wave, or
   white alone as proof and colours after? (Recommended: family —
   descriptor row per colour, dye recipes are the only per-colour
   work.)
3. `--` criteria: recommended held until contents survive
   break→carry→place→save round-trip + GUI nesting ban + obstruction
   + lid push, i.e. identity, not the static row.
4. Interim rendering: closed-cube Faithful tile composite labelled
   placeholder, or wait for the BE entity-model pass shared with
   chest/sign? (Recommended: shared pass; shulker after chest.)

## 6. Uncertainties

Flagged `[verify]` inline: exact white map-colour id, sound-group
name, `open_count` viewer semantics, creative pick-block data-copy
default, item-entity void-destruction spill, end-city loot containing
shells not boxes. None invented; all checkable against Mojang data
generator output or decompiled `ShulkerBoxBlock` /
`ShulkerBoxBlockEntity` before coding.
