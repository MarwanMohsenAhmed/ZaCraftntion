# lectern — deep analysis and exact-parity plan

Status: studied; absent entirely (no states, item, tiles, or behaviour
in `crates/`; only BLOCK-LIST line 864 and cross-references in other
analyses). Java Edition is the target unless stated. Sources:
PrismarineJS minecraft-data 26.1 + 1.21.11 local dumps (block/item
rows read directly), Minecraft Wiki "Lectern" (read 2026-12-26), and
the current ZaCraftntion code cited inline. No state/tile/item ids
are claimed — allocation is the parent's serialised job; this file
states counts only (**16 states, 1 item, 4 Faithful tiles**).

## 0. Verdict in one paragraph

A lectern is not a workstation cube like the cartography table — it
is a **one-book reading stand with a block entity, a book GUI, and
two redstone outputs**. The blockstate carries only `facing` ×
`has_book` × `powered` (16 states); the book itself, its current
page, and the reading session live in block-entity NBT. Placing a
book-and-quill or written book on it lets any player read it through
a GUI without taking it, page turns emit a short redstone pulse
(`powered` for 2 ticks) and change the comparator output, which
encodes the current page as an analog signal. None of the four
systems exist here: (1) block-entity storage (shared with
chest/dispenser/furnace/sign), (2) per-stack item payload — a
written book's pages/author/title have nowhere to live (`ItemStack`
is `{item, count, damage}`), (3) use-on-block interaction + book GUI
(`try_place` hard-codes only the lever toggle; `zc-ui` has no book
screen and a 5×7 ASCII font, so Arabic book text is an owner
question exactly as for signs), and (4) the analog comparator seam
(`source_powers_direction` is boolean 15-or-nothing; no comparator
block exists). It is also the **librarian job-site block**, so its
identity is partly villager POI. An inert 16-state cube would fake
parity; hold for the block-entity wave or land explicitly as
registration-only per owner decision.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified, identical in 26.1 and 1.21.11 apart from ids: block
845 (26.1) / 843 (1.21.11), **16 states** (26.1 states
20784–20799, default 20787): `facing` ∈ {north, south, west, east} ×
`has_book` × `powered`. No `waterlogged` — not waterloggable.
Hardness **2.5**, resistance **2.5**, filterLight **0** (the model
does not fill the cell; light passes), emitLight 0, material
`mineable/axe`, no `harvestTools` (no tier gate — hand harvests, axe
is speed only), stack 64, dump `drops: [lectern item]` (self-drop;
the held book also drops, §1.3).

Wiki infobox: **flammable Yes, ignite 30 / burn 20** (bookshelf
class — pinned in fire.md), catches fire from lava Yes, map colour
**13 WOOD** [verify], note-block instrument **bass** (pinned in
note_block.md), sound type wood, fuel **300 ticks** (pinned in
furnace.md's wooden-block class). Push reaction Normal (pistons move
it; the book stays with the block entity — the chiseled-bookshelf
immovable rule does **not** apply here) [verify]. Placement: front
(the sloped reading face) toward the player, i.e. `facing` =
opposite of horizontal look direction, `has_book=false`,
`powered=false`.

Geometry is a multi-box model, not a cube: a base plate, a central
column, and a sloped top desk (two angled boxes) that overhangs;
when `has_book` is true an open-book model (two angled page boxes
with cover) renders on the desk. Collision/outline is the union of
the base/column/desk boxes, roughly full footprint at the base and
narrower above; it is not a full cube on any axis, and the top is
not a sturdy full face (nothing can be supported by the slope)
[verify exact box list against Mojang model JSON before coding].

Textures (Faithful, verified in both f32/f64 clones, single-frame,
not bundled): `lectern_base`, `lectern_front`, `lectern_sides`,
`lectern_top` — 4 tiles. The book-on-desk model reuses book/page
textures from the model, not a fifth lectern tile [verify].

### 1.2 The book: storage, reading, page state

The block entity holds exactly **one** book stack, restricted to
`writable_book` (book and quill, stack 1) and `written_book`
(stack 16) — dump item rows verified. Plain `book`, enchanted book
and knowledge book are refused (contrast chiseled bookshelf, which
accepts all five — do not share an "is book" predicate blindly).
NBT: the book stack (with its full page/author/title payload) and
`Page` (current page index, 0-based).

Interaction matrix (right-click / use):

- Empty lectern + holding writable/written book → book is placed
  (one consumed from hand), `has_book=true`, page 0. Sneak-use
  bypasses (places a block instead), as usual.
- Lectern with book + empty/other hand → opens the **reading GUI**:
  the book's pages, page-turn arrows; for a book-and-quill the GUI
  is read-only on the lectern (editing requires taking it back)
  [verify]. Multiple players may read simultaneously; page state is
  shared — one reader turning a page changes it for everyone and
  fires the redstone outputs.
- Lectern with book + sneak-use (or the GUI's take button) → book
  returns to the player's inventory, `has_book=false` [verify exact
  take gesture per version].
- Hoppers/droppers cannot insert or extract the book (no sided
  inventory interface) — pinned negative.

Breaking the block drops the lectern item **and** the held book as
separate item entities, with the book's payload intact. Explosions
likewise spill the book [verify]. Piston movement carries the BE.

### 1.3 Redstone outputs (two, both page-driven)

1. **Pulse:** every page turn sets `powered=true` for **2 game
   ticks**, then back to false. While powered it strongly powers
   the block beneath and weakly powers adjacent components, like a
   button/pressure-plate profile [verify exact strong/weak matrix].
   Placing or removing the book does not pulse [verify].
2. **Comparator analog:** a comparator facing away reads
   `floor(15 × (page+1) / total_pages)`-style page fraction —
   precisely: signal = `1 + floor(14 × page / max(1, pages-1))` for
   a book with pages, 0 with no book [verify formula against Wiki/
   Mojang before pinning; the endpoints 1 (first page) and 15 (last
   page) are the identity]. This makes the lectern a player-driven
   analog source, the same seam target/daylight/sculk/comparator
   analyses demand.

### 1.4 Recipe, source, consumers

Recipe: **4 wooden slabs (any species) + 1 bookshelf → 1 lectern**
(shaped: slabs across the top row and centre, bookshelf centre-top
[verify grid]). Bookshelf exists here (state 646, item + recipe);
wooden slabs exist only as the oak pair (states 21/22) with the
species-leak recipe — the slab ingredient must be an any-of group
once the slab family lands, not oak-only. Village libraries generate
lecterns (sometimes with a written book); the lectern is the
**librarian job-site block** — a villager claiming it becomes a
librarian, and breaking it unassigns. No villager professions/POI
exist here. Enchanting: a lectern does **not** boost an enchanting
table (bookshelf only) — pinned negative, same trap as chiseled
bookshelf. Fuel 300 ticks (item-side).

## 2. Current ZaCraftntion state

- **Absent entirely:** grep `lectern` in `crates/` is empty. No
  states, no `zc:lectern` item, no tiles bundled, no recipe.
- **Feedstock half-present:** `zc:bookshelf` item + recipe exist
  (`crates/zc-items/src/lib.rs`), plain `zc:book` exists, but
  `writable_book`/`written_book` items do not, and `ItemStack`
  (`zc-items`, `{item, count, damage}`) has **no per-stack payload**
  for pages/author/title — the same wall as banner layers, shulker
  contents, head profiles and potion contents.
- **No block-entity store:** book + page have nowhere to live; save
  v1 has no BE section, so a landed row would lose the book on
  reload and on piston push.
- **No use-on-block seam:** `try_place` in
  `crates/zc-sim/src/interaction.rs` hard-codes the lever toggle;
  place-book / open-GUI / take-book dispatch and sneak-bypass are
  inexpressible. Raycast already returns `hit_point`, unused.
- **No book GUI / text rendering:** `zc-ui` is creative-inventory
  only with a 5×7 ASCII font; multi-page book text (and Arabic
  text) has no renderer — shared owner question with signs.
- **No analog seam, no comparator:** page-fraction output and the
  2-tick pulse's strong-below profile both exceed the boolean
  `source_powers_direction`; the pulse timer itself could ride the
  scheduled-update queue (button precedent).
- **Geometry fake class:** single-box `NonFull` extents duplicated
  in meshing/physics with centred 8/16 fallback — a landed row
  today is a floating stretched box, the lever/candle fake Marwan
  already rejected visually (2026-12-26).
- **No villager POI/professions:** librarian identity homeless;
  shared with every job-site block (composter, grindstone, …).

## 3. Gap table

| Axis | Minecraft | Here | Severity |
|---|---|---|---|
| States | 16 (facing×has_book×powered) | none | registration |
| Book storage | BE: 1 writable/written book + page | no BE store | identity |
| Book payload | pages/author/title per stack | ItemStack has no payload | identity |
| Reading GUI | shared multi-reader, page turns | no GUI, ASCII font only | identity |
| Pulse | page turn → powered 2 ticks | no use seam / profile | high |
| Comparator | page fraction 1–15 analog | boolean power, no comparator | high |
| Model | base+column+sloped desk (+book) | single-box fallback | high (visual) |
| Recipe | 4 any slabs + bookshelf | bookshelf only; oak slab leak | medium |
| Loot | self + held book spill | n/a | medium |
| Job site | librarian POI | no professions | deferred |
| Static row | 2.5/2.5 axe, filterLight 0, flammable 30/20, fuel 300, map 13, bass | — | clone traps if copied from cartography table (opaque, filterLight 15) |

## 4. Dependency-ordered plan

1. **Shared substrates first (not lectern-specific):** block-entity
   store + save section (chest/dispenser/furnace wave), per-stack
   item payload (decide shape once — banner/shulker/potion/head
   share it), use-on-block seam with sneak-bypass, analog
   comparator seam, multi-box model geometry with cropped UVs.
2. **Row + tiles + item:** 16 states in facing×has_book×powered
   order, explicit props arm (2.5/2.5, axe speed-only, filterLight
   0, flammable 30/20, map 13, bass instrument when the field
   exists), 4 Faithful tiles, desk/book multi-box model, placement
   facing from look direction. Pin tests: filterLight 0 (not the
   workstation-cube 15), no harvest gate, plain/enchanted book
   refused.
3. **Book items + payload:** `writable_book` (stack 1) and
   `written_book` (stack 16) with page/author/title payload;
   book-and-quill authoring GUI is its own wave — lectern reading
   only needs rendering.
4. **Interaction:** place book, open reading GUI (shared page
   state), take book, break/explosion spill with payload intact,
   piston carry. Hopper refusal pin.
5. **Redstone:** page-turn 2-tick pulse with strong-below profile;
   comparator page-fraction output once comparator + analog seam
   land; endpoint pins (first page 1, last page 15, no book 0).
6. **Recipe + fuel:** 4 any-slab + bookshelf (slab any-of group
   after slab family), fuel 300. Village generation + librarian
   POI ride the structures/villager waves.

`--` held until book storage + reading GUI + page pulse/comparator
work end-to-end in Survival; a registration-only row must be
labelled as such, never presented as parity.

## 5. Owner questions

- Inert 16-state row now (registration-first, per 2026-12-26
  decision) vs hold entirely for the BE wave?
- Book text rendering: ASCII-only interim, or does Arabic book/sign
  text pull a real font forward?
- Is the lectern the proving case for per-stack payload (simpler
  than shulker/banner), or does payload land with its hardest
  customer first?
- Comparator page-fraction formula and pulse strong/weak matrix
  need Wiki/Mojang verification before pinning (flagged [verify]
  above) — no numbers here should be coded unverified.
