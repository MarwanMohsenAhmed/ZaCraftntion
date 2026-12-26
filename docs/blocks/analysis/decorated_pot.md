# decorated_pot — deep analysis

## 1. Minecraft spec (Java)

Dump-verified identical in 26.1 (block 1155, states 29593–29608,
item 320) and 1.21.11 (block 1153, states 29391–29406, item
319): **16 states** = `cracked` (bool) × `facing` (4 horizontal)
× `waterlogged` (bool). It is not a decoration cube and not a
flower-pot relative: it is a **one-slot, no-GUI container block
entity** whose four side faces are individually determined by
the four items it was crafted from, and whose break loot depends
on *how* it is broken. That triple identity (per-face payload +
hidden storage + shatter-vs-keep loot) is the block.

- **Row values:** hardness 0, blast resistance 0, instant break
  with anything (even under Mining Fatigue), no harvest gate,
  **tool takes no durability** when breaking it, stack 64,
  transparent, `filterLight 0`, emission 0, not flammable, does
  not catch fire from lava, map colour **50 TERRACOTTA_RED**,
  note-block instrument harp (default), dedicated
  `decorated_pot` sound type (plus `decorated_pot_cracked`
  shatter set), waterloggable, push reaction **Destroy**
  (piston push drops it as itself, never moves it [verify
  pull]), no redstone output of its own, comparator-readable
  (below). Dump `drops: [decorated_pot]` is only the keep-whole
  branch — see loot.
- **`cracked` is an internal state, not a damage stage.** It is
  set by the game immediately before a shattering break (it
  selects the shatter sound); a pot placed or set with
  `cracked=true` (commands) **always shatters** into its
  component bricks/sherds no matter how it is broken, Silk
  Touch included. It is never set by ordinary play on a
  surviving pot. Allocate the bit (append-only honesty) but do
  not invent a "damage the pot" mechanic around it.
- **Geometry/model:** a tapered vessel roughly 14/16 wide and
  ~1 block tall with a narrower neck/rim; the top part has **no
  collision**, so blocks (including another decorated pot, or a
  flower pot — the only way to "put a flower in it") can be
  placed on top [verify exact outline/collision extents
  against the Mojang model at landing]. It is a block-entity
  renderer model in Java (`entity/decorated_pot/` sheets: base
  + one side sheet per sherd pattern), not a tile-atlas cube:
  each side face shows the pattern of the item crafted into
  that face, brick faces show the plain pattern. **No
  decorated-pot texture exists in the Faithful f32/f64 sparse
  clones** (block textures only; verified — no `*decorated*` /
  `*sherd*` file in either pack), same sourcing wall as
  chest/banner/head entity sheets.
- **Crafting — identity is positional:** 4 bricks and/or pottery
  sherds in a diamond (top, left, right, bottom of the 3×3
  grid; centre and corners empty) → 1 pot. Each grid position
  maps to a face (top→back, left→left, right→right,
  bottom→front [verify orientation convention at landing]);
  a brick face is plain, a sherd face bears that sherd's
  pattern. The four face items, **including their data**
  (custom names/components), are stored in the block entity
  (`pot_decorations`: front/back/left/right stacks) and travel
  with the item form as a component; the tooltip lists the
  materials. There are **23 pottery sherds** in both dumps
  (angler…snort, incl. flow/guster/scrape), so 24⁴ = 331,776
  face combinations — this is per-stack payload, never states.
  A second overlapping all-bricks recipe exists for the recipe
  book ("simple" pot, brick data not preserved). Sherds are
  archaeology loot (brushing suspicious sand/gravel; flow/
  guster/scrape also from trial-chamber vaults) — non-renewable
  with sherds, renewable all-brick.
- **Storage — the piggy bank:** one slot, one item type, up to
  a full stack (unstackable item fills it instantly). **No
  GUI.** Insert by using an item on the pot (pot wobbles,
  vibration frequency 11), or via hopper/dropper/crafter from
  above; extract **only** by hopper/hopper minecart below, or
  by breaking the pot. Contents are invisible in-world.
  Comparator reads fullness of the single slot [verify exact
  formula — container standard `floor(1 + 14 × fullness)`,
  0 when empty]. Stored items always drop when the pot breaks,
  whichever loot branch fires. Sneak-use bypasses insertion
  (place against it) per the general rule [verify].
- **Break loot — two branches, tool-keyed:**
  - **Shatter** (drops the 4 component bricks/sherds, contents
    spill): mined with pickaxe/axe/shovel/hoe/sword/mace/
    trident **without** Silk Touch; hit by a projectile (arrow,
    tipped/spectral arrow, trident, firework rocket, snowball,
    egg, fireball, small/dragon fireball, wither skull, wind
    charge); elytra-firework collision; or `cracked=true`
    however broken.
  - **Keep whole** (drops itself with face data intact,
    contents still spill — contents do **not** travel in the
    item): mined by hand or anything not in the shatter list,
    any of those tools **with** Silk Touch, piston push, and
    **explosion always** (precious-block class with beacon/
    shulker box — blast 0 yet never shatters from TNT).
  - Clone traps: "pickaxe keeps it whole" (wrong — pickaxe is
    the *shatter* list, inverse of most container intuition);
    "explosion shatters it" (wrong); "contents stay inside the
    dropped pot item like a shulker box" (wrong — they spill).
- **Generation:** trial chambers, with loot already inside;
  composition 10/13 all-brick, else 3 bricks + flow/guster/
  scrape sherd (1/13 each). Structure + loot-table dependent;
  a generated pot's contents may be an unresolved loot table
  until first interaction [verify].
- Not to confuse with **flower_pot** (6/16, plants, no storage,
  no payload) — separate family, separate analysis.

## 2. ZaCraftntion today

- **Absent entirely:** no `decorated_pot` state, item, tile, or
  recipe in `crates/` (grep-clean; BLOCK-LIST line 1174
  unmarked). No pottery sherd items either. Registry is at 927
  states (0–926), tiles 454/1024.
- **Every identity axis is blocked on a shared substrate:**
  - **No block-entity store** — the four face stacks + the
    stored stack have nowhere to live; no save section, no
    spill-on-removal centralisation. Same wall as
    chest/dispenser/sign/shelf; the pot is a *small* BE (5
    stacks, no GUI) and a plausible proving case, but it is
    not free-standing.
  - **No per-stack item payload** — `ItemStack` is
    `{item, count, damage}` (`zc-items/src/lib.rs:809`); a
    crafted pot item carrying four face items (let alone their
    names/components) is unrepresentable, and the shaped,
    position-sensitive recipe that produces it needs the
    crafting grid (current `Recipe` is count-only; the
    diamond pattern and face mapping are inexpressible — a
    counts-only "4 bricks → pot" would silently delete the
    sherd system). `zc:brick` exists (line 414) but has no
    survival source until furnace smelting lands, so even the
    plain pot is creative-fed today.
  - **No use-on-block seam** — `try_place`
    (`zc-sim/src/interaction.rs:70`) hard-codes the lever
    toggle; insert-item (consume/merge into slot, refuse when
    full or mismatched, wobble) and sneak-bypass are
    inexpressible. No hopper/dropper/crafter exists to insert
    or extract either, and no analog comparator channel to
    read fullness (boolean 15-or-nothing emission today).
  - **Break-context loot absent** — `resolve_loot`
    (`zc-items/src/lib.rs:954`) is key-matched with no tool,
    enchantment, projectile, explosion, or BE-payload context,
    so neither branch (4 stored face items vs self-with-data)
    nor the contents spill can be expressed; Silk Touch does
    not exist anywhere yet. Projectile-shatter additionally
    waits on a projectile engine (none exists).
  - **Geometry/rendering** — single-box `NonFull` extents are
    duplicated in `zc-meshing/src/mesher.rs:70` and
    `zc-physics/src/shapes.rs:11` with a centred 8/16 fallback;
    a naive row renders/collides as a floating cube (the
    lever/candle fake class), and per-face pattern selection
    needs the BE render pass + entity-sheet sourcing (Faithful
    clones have no pot sheets — licence/source decision shared
    with chest/banner/heads).
  - **Feedstock** — 23 sherd items + archaeology (brush,
    suspicious sand/gravel — both absent) gate every patterned
    face; trial-chamber generation gates the natural source.
- **Allocation shape:** 16 states (`cracked × facing ×
  waterlogged`; allocate all 16 — waterlogged half inert until
  the shared convention, `cracked` half command-only), 1 item,
  0 atlas tiles (entity sheets, not tiles), 23 sherd items
  when archaeology lands. Do **not** allocate per-pattern
  states or per-combination items.

## 3. Gap table

| # | Gap | Severity |
|---|---|---|
| 1 | Block-entity store + save section + spill-on-removal (4 face stacks + 1 stored stack) | Blocker — identity |
| 2 | Per-stack payload on the pot item + shaped positional recipe (diamond → faces) | Blocker — identity |
| 3 | Use-on-block insert (merge/refuse/wobble/sneak-bypass); hopper/dropper insert+extract | Blocker — storage identity |
| 4 | Break-context loot: shatter list vs keep-whole, Silk branch, explosion/piston negatives, contents spill | Blocker — loot identity |
| 5 | BE render pass + entity-sheet sourcing (base + 23 pattern sides); vessel geometry, no-collision top | High (visual identity) |
| 6 | Analog comparator fullness channel | Medium (shared seam) |
| 7 | Sherd items + archaeology (brush/suspicious blocks); brick survival source (furnace) | Medium (feedstock) |
| 8 | Projectile shatter, vibration 11, trial-chamber generation + loot-table contents | Deferred with those systems |

## 4. Implementation plan (dependency-ordered)

1. **Shared substrates first:** BE store (plain data, root
   executor, save v2 tagged section, spill centralised),
   per-stack payload, use-on-block seam with sneak-bypass,
   break-context (tool/enchant/cause) into loot. Decorated pot
   is a candidate proving case for BE+payload together (small,
   no GUI), competing with shelf/chiseled bookshelf — owner
   call, do not fork a pot-only store.
2. **Registry row:** 16 states, hardness/blast 0, opacity 0,
   map 50, push Destroy, spawn_surface false, sight_opaque
   false, dedicated sound group; item stack 64. Pin tests:
   instant break, no tool durability loss, map colour.
3. **BE payload:** `{faces: [Option<ItemStack>; 4], stored:
   Option<ItemStack>}`; placement restores faces from item
   payload, facing from placer yaw; contents never ride the
   item.
4. **Interaction:** use item → insert/merge up to stack limit,
   refuse full/mismatched without consuming, wobble +
   vibration hook; sneak bypasses. Hopper/dropper arms when
   those land (insert any side [verify], extract below).
5. **Loot branches:** shatter (tool list without Silk,
   projectile, `cracked`) → 4 face items + contents;
   keep-whole (hand/other, Silk, piston, explosion) → pot
   item with face payload + contents spilled. Pin every cell
   of the matrix, especially pickaxe-shatters and
   explosion-keeps-whole.
6. **Recipe:** shaped diamond on the crafting grid, grid
   position → face; all-bricks simple recipe for the book.
   Until the grid exists, do not land a counts-only fake that
   eats sherds.
7. **Rendering:** vessel multi-box model, per-face pattern
   from BE payload, entity sheets sourced under the Faithful
   licence decision; interim plain-pot model only if labelled.
8. **Comparator** fullness on the analog seam; sherd items +
   archaeology and trial-chamber generation with their waves.

## 5. Deferred, recorded

Projectile/elytra shatter (no projectile engine); vibration
frequency 11 (no game-event bus); wobble animation; tooltip
material list; advancement "Careful Restoration"; generated
loot-table contents; Bedrock differences (not followed).

## 6. Owner questions

1. Inert row now (16 states, plain look, no storage/payload)
   vs hold for the BE + payload wave? Recommended: hold —
   an inert pot fakes both identities at once; if landed for
   registration completeness, label it creative decoration
   only.
2. Is decorated pot the BE + per-stack-payload proving case
   (ahead of shelf/chiseled bookshelf/chest), given it needs
   both substrates plus break-context loot?
3. Entity-sheet sourcing: extend the Faithful sparse clones to
   `entity/` (pot/chest/banner/heads together) or another
   licensed source?
4. `--` criteria: recommended only after insert/extract,
   both loot branches, face-pattern rendering, and shaped
   recipe work end-to-end; archaeology/trial-chamber sources
   and projectile shatter as named deferrals.
