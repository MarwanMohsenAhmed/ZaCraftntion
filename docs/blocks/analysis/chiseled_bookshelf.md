# chiseled_bookshelf — deep analysis and exact-parity plan

Status: studied; absent entirely (no states, item, tiles, or behaviour
in `crates/`; only BLOCK-LIST line 198). Java Edition is the target
unless stated. Sources: PrismarineJS minecraft-data 26.1 + 1.21.11
local dumps (block/item rows read directly), Minecraft Wiki
"Chiseled Bookshelf" (read 2026-12-26), and the current ZaCraftntion
code cited inline. No state/tile/item ids are claimed — allocation is
the parent's serialised job; this file states counts only
(**256 states, 1 item, 4 Faithful tiles**).

## 0. Verdict in one paragraph

This is not "bookshelf with a different texture" — cloning the landed
bookshelf row (state 646) would be wrong on almost every axis. It is
a **6-slot container block entity with no GUI**: books are inserted
and removed by right-clicking individual slots on the front face,
the six `slot_N_occupied` booleans live in the blockstate (256
states with facing) while the actual book stacks and
`last_interacted_slot` live in block-entity NBT, and a comparator
reads an **analog 0–6 signal equal to the last slot touched** — the
combination-lock identity. None of its four systems exist here:
(1) block-entity storage (shared with chest/dispenser/furnace),
(2) use-on-block interaction keyed to the clicked point on a face
(`try_place` hard-codes only the lever toggle), (3) an analog
comparator-output seam (`source_powers_direction` is boolean
15-or-nothing; there is no comparator block at all), and
(4) front-face texture compositing — Minecraft draws each occupied
slot from the `occupied` tile over the `empty` base, and our mesher
assigns exactly one tile per face. Static-row clone traps vs
bookshelf: **not flammable** (bookshelf 30/20) yet catches fire from
lava in Java, **silk-only self-drop** with contents always spilling
(bookshelf drops 3 books), piston-immovable, and — pinned negative
from bookshelf.md — it **does not boost enchanting**, so no future
`contains("bookshelf")` predicate may sweep it into the power count.
An inert 256-state row would fake parity; hold for the block-entity
wave or land explicitly as registration-only per owner decision.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified, identical in 26.1 and 1.21.11 apart from ids: block
179 (26.1) / 178 (1.21.11), **256 states** (26.1 states 2344–2599,
default 2407): `facing` ∈ {north, south, west, east} ×
`slot_0_occupied` … `slot_5_occupied` ∈ {false, true} (4 × 2^6).
No `waterlogged` property — not waterloggable. Hardness **1.5**,
resistance **1.5**, filterLight **15** (fully opaque), emitLight 0,
material `mineable/axe`, no `harvestTools` (no tier gate — hand
harvests, axe is speed only), stack 64, renewable, dump `drops: []`
(the silk-only rule below is loot-table data).

Wiki infobox: **flammable No**, catches fire from lava **Yes (JE
only)**, map colour **13 WOOD**, note-block instrument **bass**,
dedicated sound type `chiseled_bookshelf` (break/place pitch 0.8,
plus insert/pickup sounds with enchanted variants — §1.3). Fuel
**300 ticks** (smelts 1.5 items, same as bookshelf). Cannot be
moved by pistons (JE) → `PushReaction::Block`. Full-cube collision
and outline. Placement: front face toward the player (facing =
opposite of horizontal look direction), empty slots, no stored
last-interacted slot.

Textures (Faithful, verified in both f32/f64 clones, single-frame,
not bundled): `chiseled_bookshelf_empty` (front base),
`chiseled_bookshelf_occupied` (front slot overlay),
`chiseled_bookshelf_side` (sides **and back**),
`chiseled_bookshelf_top` (top **and bottom**). The front is a
multipart model: base cube plus one overlay element per occupied
slot sampling that slot's sub-rectangle of the occupied tile. There
are not 64 front textures in Minecraft.

### 1.2 Storage and interaction (the identity)

Holds up to **six** items, one per slot, restricted to five item
types: book, book and quill (`writable_book`, stack 1), written
book (stack 16), enchanted book (stack 1), knowledge book
(stack 1) — dump item rows verified. No other item can be inserted
by any route. Slots are arranged 3×2 on the front face: slots
0,1,2 top row left-to-right as seen facing the front, 3,4,5 bottom
row [verify slot numbering orientation against Mojang model before
encoding the click mapping].

There is **no GUI**. Right-clicking (using on) a slot of the front
face: if the slot is empty and the held item is an accepted book,
one book moves from hand into that slot; if the slot is occupied,
its book is removed into the player's inventory [verify drop
behaviour when inventory is full]. Clicking any other face, or
clicking with a non-book on an empty slot, falls through to normal
placement rules; sneaking bypasses the interaction (standard
use-on-block semantics). Every successful insert/remove flips the
corresponding `slot_N_occupied` state bit — which is what observers
detect — and records `last_interacted_slot` in the block entity.
Insert/pickup sounds differ for enchanted vs plain books, pitch
varies by slot [verify pitch formula].

The block entity stores the six stacks (with full per-stack data:
written-book text/author, enchantments, knowledge-book recipe) and
`last_interacted_slot`. Occupancy bits in the blockstate are a
rendering/redstone projection of the BE contents; the two must never
disagree.

### 1.3 Redstone

A comparator reading the block outputs **0–6: the 1-based index of
the last slot interacted with**, or **0 if no slot has ever been
interacted with**. It does not measure fullness; removing a book
leaves the signal at that slot until another slot is touched. The
value persists in BE NBT across save/load. An observer facing it
pulses on any insert/remove (state-bit change).

Hoppers and hopper minecarts insert into the first empty slot and
extract from the first non-empty slot; droppers insert likewise.
Quirk, pinned: a hopper that **fails** to extract because it has no
room still counts as interacting with that slot, so a full hopper
under a non-empty shelf sets the signal to the last non-empty slot.

### 1.4 Loot and breaking

Breaking by hand or any tool: **all contained books drop as items;
the block itself drops only with Silk Touch** (dump `drops: []`).
Fortune does nothing. Contents spill on every removal path
(explosion, setblock, fill — explosion subject to generic drop
decay [verify]). Break times: hand 2.25 s, wooden axe 1.15 s,
stone 0.6, copper 0.45, iron 0.4, diamond 0.3, netherite 0.25,
golden 0.2 (Wiki table; our tool set has no copper/netherite tier).

### 1.5 Crafting and generation

Shaped 3×3: planks / wooden slabs / planks rows — **6 planks of any
species + 3 wooden slabs of any species** (both tag ingredients,
mixable) → 1 chiseled bookshelf. Needs a crafting table. No books
in the recipe (unlike bookshelf) — it is cheap early storage.
No natural generation is documented on the Wiki page [verify
against structure loot/structure templates before claiming
crafting-only]; survival source is crafting.

## 2. Current ZaCraftntion state

### 2.1 What exists around it

- **Bookshelf** landed (state 646, props arm present at
  `builtin.rs:3554`: blast 1.5, map 13, Wood sound, ignite 30 /
  burn 20, drop book ×3 via loot arm; item fuel 300). It is the
  template this block must **not** clone (§0 traps).
- **`zc:book` item** exists (`zc-items/src/lib.rs:413`, recipe
  3 paper + 1 leather). The other four accepted types —
  writable/written/enchanted/knowledge book — do not exist as
  items, and `ItemStack { item, count, damage }` has no per-stack
  payload for book text or enchantments (the banner/shulker/head
  hard wall).
- **Oak slab** exists (states 21/22, item fuel 150) — the only
  wooden slab; the recipe's any-slab tag would today leak to
  oak-only or, if written against the planks group, accept wrong
  ingredients (same species-leak class as the oak slab recipe).
- **Raycast already returns `hit_point`** (`zc-physics/src/raycast.rs:19`)
  and the struck face, so slot-from-click-point is computable the
  day a use-on-block seam exists.
- Registry at HEAD: 927 states (0–926), tiles 453 in each Faithful
  pack; the 4 chiseled tiles are in the f32/f64 clones, unbundled.

### 2.2 What is absent (everything identity-bearing)

- **The block itself**: no states, item, tiles, props arm, recipe.
- **Block-entity store**: `zc-world` holds state ids + light only;
  no BE map, no save section for it (`zc-save` v1 palette+RLE), no
  spill-on-removal centralisation. Chest/dispenser analyses design
  the shared store; this block is a 6-slot kind for it, plus the
  extra `last_interacted_slot` field no other container has.
- **Use-on-block seam**: `try_place` (`zc-sim/src/interaction.rs:70`)
  special-cases the lever toggle before hotbar validation and
  otherwise places; there is no held-item-on-block dispatch, no
  sneak-bypass, no clicked-point slot resolution, no inventory
  give-back path.
- **Analog redstone**: `source_powers_direction`
  (`zc-behavior/src/redstone.rs:27`) is boolean; no comparator,
  observer, hopper, or dropper blocks exist, so the 0–6 output,
  observer pulse, and hopper interface all have no consumer or
  producer. Shared blocker with target/daylight detector/sculk
  sensor (analog emission seam).
- **Front compositing**: `tile_for_face` assigns one tile per face;
  per-slot overlay quads with cropped UVs need the multi-box model
  system (lever/candle/stairs class), or 64 pre-composited front
  tiles at atlas cost (453/1024 today — affordable but wasteful and
  wrong for external packs).
- **Silk Touch**: `resolve_loot` has no enchantment context, so
  silk-only self-drop is unrepresentable; honest interim is
  contents-spill + no self-drop, which makes the block
  unrecoverable in survival until enchantments land.
- **Lava-ignition bit**: flammability is ignite/burn odds only;
  "not flammable but catches fire from lava" needs the separate
  `catches_from_lava` field (shared with several wood rows).
- **Audio**: no sound engine; dedicated sound type + insert/pickup
  variants homeless. **Instrument field** missing (bass).

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | Block absent: 256 states, item, 4 tiles, recipe | Identity absent | S once BE exists; fake if inert |
| 2 | No block-entity store / save section / spill centralisation | Identity absent | L, shared container wave |
| 3 | No use-on-block seam (slot click, sneak-bypass, give-back) | Identity absent | M, shared seam |
| 4 | No analog comparator output; no comparator/observer/hopper | Identity absent | M–L, analog seam first |
| 5 | Front-face per-slot texture compositing inexpressible | Visual identity | M, multi-box model system |
| 6 | 4 of 5 accepted book items + per-stack payload absent | Medium | M–XL (payload is the wall) |
| 7 | Silk-only self-drop unrepresentable (no enchantment ctx) | Medium | S with enchantments |
| 8 | Clone traps: flammable 30/20, 3-book loot, push Normal, enchanting boost | High if cloned | pin list §5 |
| 9 | Recipe any-slab tag leaks (oak slab only) | Low | S with slab family |

## 4. Plan (dependency order)

1. **Block-entity store** (container wave, shared with
   chest/dispenser): kind-parameterised BE map in `zc-world`,
   save v2 tagged section, spill-on-every-removal at the
   edit-application layer. Chiseled kind = `[Option<ItemStack>; 6]`
   + `last_interacted_slot: Option<u8>`, occupancy bits derived
   and written back to state on every mutation.
2. **Row + item + tiles**: 256 states via a descriptor helper
   `chiseled_bookshelf_state(facing, occupied_mask)` (mask bit N =
   slot N), opaque cube 1.5/1.5 axe no gate, map 13, push Block,
   ignite/burn 0/0 + `catches_from_lava` when the field lands,
   item fuel 300, recipe 6 any-planks + 3 any-wooden-slabs
   (oak-only until slab family, recorded leak). Placement facing
   opposite player look, front toward player.
3. **Use-on-block seam**: dispatch before placement, sneak-bypass,
   front-face-only, slot from `hit_point` local coordinates
   mirrored by facing; insert one accepted book from hand / remove
   to inventory; update BE + state bit + last-interacted atomically.
4. **Analog seam + comparator**: `analog_output(pos) -> Option<u8>`
   read by comparator; chiseled returns last slot + 1 or 0.
   Observer pulse falls out of state-bit change once observer
   exists; hopper/dropper interface = first-empty insert /
   first-non-empty extract **including the failed-pull interaction
   quirk**.
5. **Front rendering**: multi-box overlay quads per occupied slot
   with cropped UVs from the occupied tile (preferred), or 64
   composited tiles as interim — owner Q2. Side/back/top/bottom
   tiles as §1.1.
6. **Book items + payload**: writable/written/enchanted/knowledge
   items; per-stack payload when the item-data wave lands; until
   then plain `zc:book` storage is exact for the one type that
   exists. Silk Touch self-drop with enchantment context; contents
   spill regardless.

## 5. Test pins

- State helper round-trips all 256 (facing × mask); default placed
  state = facing toward player, mask 0.
- Props: hardness/blast 1.5, map 13, push Block, ignite/burn 0/0,
  fuel 300; anti-clone pins ignite != 30 (bookshelf), loot !=
  3 books, enchanting count ignores it in the ring.
- Insert: book into each slot flips only that bit, decrements hand
  by 1; non-book refused; occupied slot click removes to
  inventory; back/side/top clicks place normally; sneak-click
  places against the front.
- Slot mapping: click points in each of the 6 front sub-rectangles
  resolve to the right slot for all 4 facings (mirror check).
- Comparator: fresh shelf 0; after touching slot N output N+1;
  removal leaves output unchanged; persists across save/load;
  failed hopper pull sets last non-empty slot.
- Loot: break with 3 books stored → 3 book items, no shelf item;
  Silk Touch → shelf item + contents; hand break time 45 ticks
  (2.25 s), wooden axe 23 [verify tick rounding vs Wiki seconds].
- Recipe: 6 mixed planks + 3 slabs crafts 1 at table, refuses
  off-table; bamboo mosaic excluded from planks group.
- Tiles: front empty/occupied, side on sides+back, top on
  top+bottom, both packs load.

## 6. Owner questions

1. Land an inert registration row now (256 states + tiles + recipe,
   no storage) under the registration-first rule, or hold until the
   block-entity wave so it never exists as a fake? 256 states is a
   large append-only commitment either way.
2. Front rendering: multi-box overlay quads (correct, waits for the
   model system) vs 64 pre-composited front tiles (works today,
   64 atlas slots, breaks external-pack parity)?
3. Analog-output seam priority: comparator is the consumer here,
   but target/daylight/sculk also wait on it — build the seam with
   the comparator wave, or earlier as its own step?
4. Interim loot without Silk Touch: contents spill + no self-drop
   (honest, block unrecoverable) vs self-drop always (wrong, but
   survival-friendly until enchantments)?
