# Enchanting table — deep analysis

Block: `minecraft:enchanting_table`. ZaCraftntion: **absent
entirely** — no state, item, tile, recipe, or behaviour arm names
it (`grep -rin enchanting crates/` finds only a loot comment in
`zc-items`; `docs/blocks/BLOCK-LIST.md` line 404 lists it
unmarked). Allocation needed, counts only, no ids claimed:
**1 state / 1 item / 3 tiles** for the block, plus the whole
enchanting system behind it (XP, per-stack enchantment data, GUI,
use-on-block seam). Faithful tiles verified present in both local
clones (`enchanting_table_top/side/bottom.png`, f32 + f64).

Headline: the static row is trivial and its ingredients already
exist, but the block's identity is a seeded three-offer random
machine driven by surrounding bookshelves, lapis, and player XP
levels — none of which exist here. Landing an inert emissive
slab would fake parity; the honest sequence is XP core +
per-stack enchantment payload first, table as their first
consumer.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **1 state**, no properties. Dump: 26.1 block 385, state 9451;
  1.21.11 block 384, state 9250. Identical rows both versions.
- **Static row**: hardness 5.0, blast resistance **1200**
  (obsidian-class — TNT-proof in practice), stack 64, emission
  **7**, `filterLight` **0** (does not block light despite the
  solid look), drops itself. Map colour `[verify]` (dark family;
  pin from data, do not clone obsidian blindly), note-block
  instrument `[verify]`, sound type `[verify]` (stone-family).
- **Tool**: pickaxe-fastest (`mineable/pickaxe`) **with harvest
  gate** — dump `harvestTools` lists all seven pickaxes (wood
  through netherite incl. copper/gold), so any pickaxe drops it,
  hand/other tools drop nothing. This is the any-pickaxe gate,
  not obsidian's diamond gate — the sibling-clone trap, since
  the recipe is mostly obsidian.
- **Shape**: not a full cube — full 16×16 footprint, **12/16
  tall** (0.75), collision and outline alike. Entities can step
  onto it only with a jump (0.75 > 0.6 step assist `[verify]`
  against our step height); it does not suffocate; spawn surface
  on top `[verify]`. The floating book above the slab is part of
  the block-entity renderer, not the block model: it rotates to
  face the nearest player, opens/closes by proximity, and flips
  pages — none of that is in the state.
- **Recipe**: shaped, crafting table — book top-centre; diamond,
  obsidian, diamond across the middle; three obsidian along the
  bottom. Total 1 book + 2 diamonds + 4 obsidian → 1 table.
  All four ingredients already exist in tree (book item,
  `zc:diamond`, obsidian state 35, bookshelf state 646 for the
  power ring), so the recipe resolves the day the row lands —
  but our crafting is ingredient-count based, not shaped, so the
  pattern is approximated like every shaped recipe today.
- **Use identity**: right-clicking opens the enchanting GUI
  (sneak-bypass places a block instead). One item slot
  (enchantable gear or a plain book) + one lapis lazuli slot.
  The table itself stores nothing between sessions — closing the
  GUI returns both items; there is no container inventory to
  persist, spill, or hopper-feed. Breaking the table mid-GUI
  just closes it. This makes it cheaper than chest/furnace: the
  block entity exists for the book animation and particles, not
  for data.
- **Bookshelf power**: bookshelves within the ring around the
  table each add 1 power, capped at **15**. A shelf counts if it
  sits exactly 2 blocks away horizontally (the 5×5 ring,
  corners included `[verify]` exact offsets), at the table's
  level or one block above, **and** the intervening cell between
  shelf and table is air (any block in the gap, even a torch or
  snow layer `[verify]`, blocks that shelf). Shelves beyond 15
  do nothing. Chiseled bookshelves do **not** count `[verify]`
  (only plain bookshelf) — pin before wiring, since the chiseled
  variant is the obvious wrong substitute.
- **Offer generation**: three offers, computed from shelf power
  `b` (0–15) and a per-player enchantment seed:
  `base = rand(1..8) + floor(b/2) + rand(0..b)`, then
  top slot `max(floor(base/3), 1)`, middle
  `floor(base*2/3) + 1`, bottom `max(base, b*2)`, each capped at
  30. With 15 shelves the bottom offer is always 30; with none
  it caps at 8. The displayed number is the **level requirement**
  and the enchantment's effective level; the actual cost is
  only the slot index: top costs 1 level + 1 lapis, middle 2+2,
  bottom 3+3. The player must *have* at least the displayed
  levels (30 for a max offer) but spends only 1–3.
- **Seed semantics**: offers are deterministic per player seed +
  item + slot; removing/reinserting the item does not reroll.
  The seed rerolls only after an enchantment is actually taken
  (or other seed-consuming actions `[verify]`). This is the
  anti-save-scum design and must be modelled as player state,
  not table state — two players at one table see different
  offers, and one player sees the same offers at every table.
- **Enchantment selection**: from the modified level (offer
  level adjusted by item enchantability: material + item type,
  e.g. gold high, stone low `[verify]` table), the game builds
  the pool of applicable non-treasure enchantments whose
  level-cost window contains the modified level, picks one by
  weight, then rolls for additional enchantments at halved
  modified level, removing incompatibles (Sharpness/Smite/Bane
  class, Silk/Fortune, etc.) each round. The GUI previews only
  one enchantment per offer (the first picked); the rest are
  hidden until taken. Enchanting a plain book yields an
  enchanted book (stack 1) with the same rolls, usable later at
  an anvil. Curses and treasure enchantments (Mending, Frost
  Walker, Soul Speed, Swift Sneak, Wind Burst `[verify]` list)
  never come from the table. The 26.1 dump carries 43
  enchantments with maxLevel/cost/weight/exclude/category —
  the pool data exists locally and must be pinned from it, not
  from memory.
- **XP dependency**: levels come from the XP curve (points per
  level grows: 2L+7 below 16, 5L−38 to 31, 9L−158 above
  `[verify]`); spending levels at the table does not refund the
  points those levels cost. Creative mode bypasses level and
  lapis costs `[verify]` exact behaviour.
- **Particles**: glyph particles stream from nearby bookshelves
  into the table when a player is close — the visual tell that
  shelves are counted. No particle engine exists here yet.
- **Redstone / piston**: not a power source, no comparator
  output. Piston push/pull normal `[verify]` (blast 1200 does
  not imply immovable — same trap as netherite block; pin
  explicitly, never derive from blast).
- **Generation**: none in terrain; igloo basements and
  stronghold libraries can contain one `[verify]`. Survival
  source is crafting only in practice.
- **Negatives pinned**: no fuel value, not flammable, lapis is
  consumed from the GUI slot only (no hopper insertion), the
  table never stores the item, offers do not improve with more
  than 15 shelves, and enchanting never removes existing
  enchantments (that is the grindstone).

## 2. Current ZaCraftntion behaviour

- **Absent**: no `zc:enchanting_table` anywhere. Ingredients are
  ready: obsidian (state 35), diamond item, book item
  (`zc-items/src/lib.rs:412`), lapis lazuli item (line 353) with
  a 4–9 ore loot arm, bookshelf (state 646, drops 3 books).
- **No XP system**: no points, levels, orbs, HUD bar, or save
  field anywhere in sim/ui/save. Every ore analysis already
  records owed XP waiting on this core; the table is its
  largest consumer.
- **No per-stack enchantment data**: `ItemStack` is id+count;
  identical stacks merge. An enchanted pickaxe cannot be
  represented, stored, saved, or distinguished from a plain one.
  `resolve_loot`'s doc already defers Fortune/Silk to an
  "enchantment context" that does not exist.
- **No use-on-block seam**: `try_place` in
  `crates/zc-sim/src/interaction.rs` hard-codes the lever toggle;
  there is no GUI-opening interaction, no sneak-bypass, and
  `zc-ui` has no container/enchanting screen (screens are
  pause/inventory/settings/death/help).
- **Shape infrastructure**: `BlockShape::NonFull` with extents
  tables exists (carpet 1/16, farmland 15/16 in
  `crates/zc-meshing/src/mesher.rs`), so a 12/16 slab is
  expressible — but extents are duplicated between meshing and
  physics and have drifted before; both must land in lockstep.
  Top/side/bottom tiles map cleanly; the floating book does not
  (needs the multi-box/animated model wave, and even then the
  face-the-player rotation is entity-like rendering).
- **Emission 7 + filterLight 0**: emissive-cube helper exists
  (shroomlight/sea lantern), but those are opaque; a
  light-passing emissive NonFull needs the def assembled by
  hand, not cloned from either helper — verify opacity and
  conduction separately (non-conductor `[verify]`).

## 3. Gap table

| # | Gap | Severity | Owner |
|---|-----|----------|-------|
| 1 | No XP core (points/levels/orbs/HUD/save) — costs unpayable | blocker | shared XP wave |
| 2 | No per-stack enchantment payload — result unrepresentable | blocker | zc-items + save v2 |
| 3 | No use-on-block seam / GUI screen / sneak-bypass | blocker | zc-sim + zc-ui |
| 4 | Offer algorithm + per-player seed absent | identity | enchanting module |
| 5 | Bookshelf ring scan (gap-air rule, 15 cap) absent | identity | enchanting module |
| 6 | Enchantment pool data (43 rows: cost/weight/exclude) unpinned | identity | data table from dump |
| 7 | Row itself absent (1 state/1 item/3 tiles, 12/16 shape, emission 7) | XS | registry/meshing |
| 8 | Recipe absent but ingredients exist | XS | zc-items |
| 9 | Floating-book animation + glyph particles absent | polish | BE renderer/particles |
| 10 | Enchanted book item (stack 1) + anvil consumer absent | downstream | anvil wave |

## 4. Dependency-ordered plan

1. **XS row** (only if a creative-only slab is wanted before the
   system): 1 state, NonFull 12/16 extents in meshing+physics,
   emission 7, opacity 0, any-pickaxe gate, self-drop, recipe.
   Label it a deviation in the report — a table that cannot
   enchant is furniture. Recommendation: land it *with* step 4,
   not before, so nobody mistakes it for parity.
2. **XP core**: points/level state on the player, level curve,
   orb entity + pickup, HUD bar, save field, `/xp` command;
   wire the owed ore/furnace/sculk XP payouts as producers.
3. **Per-stack payload**: enchantment list on `ItemStack`
   (id+level pairs), merge rules (enchanted stacks never merge
   with plain/different), save v2 serialisation, tooltip lines,
   and the loot enchantment context (Fortune/Silk) as first
   reader.
4. **Use seam + GUI**: generic use-on-block dispatch with
   sneak-bypass (shared with door/furnace/chest), enchanting
   screen with item+lapis slots, three offer buttons showing
   requirement + preview enchantment, cost validation.
5. **Offer engine**: bookshelf ring scan with gap-air rule,
   base/slot formula, per-player seed stored in save, pool
   selection from pinned dump data (weights, cost windows,
   incompatibility removal, halving rolls), book→enchanted-book
   path, lapis/level deduction, seed reroll on take.
   Acceptance: seeded statistical tests — 15 shelves ⇒ bottom
   offer 30 always; 0 shelves ⇒ ≤8; same seed+item ⇒ same
   offers across tables; reroll only after enchanting.
6. **Consumers/polish**: anvil + grindstone, floating book,
   glyph particles, structure placement (igloo/stronghold).

## 5. Owner questions

- Land the inert creative-only row now (visible progress, recipe
  resolves) or hold until XP+payload land so the first shipped
  table actually enchants? (Recommended: hold behaviour, row
  optional.)
- `--` criteria: recommended after offer engine + costs +
  seed semantics pass acceptance tests; book animation and
  particles as polish, not blockers — confirm.
- XP jumps the queue? It is now the shared blocker for ores,
  furnace, sculk, and this table; enchanting is its biggest
  consumer and the natural proving case.
- Enchantment pool scope for v1: full 43-row dump table, or
  tool/weapon subset first (Fortune/Silk/Efficiency/Unbreaking)
  with armour/bow/trident rows when those items exist?
