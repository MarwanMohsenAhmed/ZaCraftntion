# Grindstone — deep analysis

Block: `minecraft:grindstone`. ZaCraftntion: **absent entirely** — no
state, item, tile, recipe, screen, or behaviour arm names it
(`grep -rin grindstone crates/` is empty; `docs/blocks/BLOCK-LIST.md`
line 863 lists it unmarked). Allocation needed, counts only, no ids
claimed: **12 states / 1 item / 3 tiles**, plus a two-input container
screen (no block entity — the inputs live in the open menu, exactly
like a crafting table, and spill back on close). Faithful tiles
verified present in both local clones (`grindstone_pivot.png`,
`grindstone_round.png`, `grindstone_side.png`, f32 + f64).

Headline: the grindstone is **not a cube and not a container** — it is
a disenchant/repair workstation whose entire identity (strip
enchantments for XP, merge two damaged items, reset anvil penalty,
weaponsmith job site) sits on three systems that do not exist yet:
per-stack enchantment data, XP, and a use-on-block/menu seam. Landing
an inert cube would fake parity in exactly the class the owner flagged
for candle/lever. It is, however, the cheapest proving case for the
enchantment payload once that lands, because it *removes* data rather
than creating it.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **12 states**: `face` ∈ {floor, wall, ceiling} × `facing` ∈
  {north, south, west, east}. Dump: 26.1 block 844, states
  20772–20783, default 20776; 1.21.11 block 842, states 20570–20581.
  Identical rows in both versions. No waterlogged state (Java).
- **Static row**: hardness 2.0, blast resistance 6.0, stack 64,
  emission 0, `filterLight` 0 (non-opaque model — light passes around
  the disc/legs), drops itself. Map colour stone-grey `[verify]`,
  sound stone `[verify]`, note-block instrument bass drum `[verify]`
  (no `instrument` field exists yet — shared gap).
- **Tool**: pickaxe-fastest (`mineable/pickaxe`) **with harvest gate**
  — dump `harvestTools` lists all seven pickaxes (wooden through
  netherite, golden included), so any pickaxe drops it and hand/other
  tools drop nothing. This is the opposite of the jukebox/crafting
  table (axe, no gate) and must not be cloned from them.
- **Placement**: `face` comes from the clicked surface — top face →
  floor, side face → wall, bottom face → ceiling; `facing` is the
  horizontal direction toward/away from the placer `[verify exact
  convention per face]`. It needs **no support afterwards**: break
  the block it hangs on and it floats (no pop, unlike torch/carpet).
  Piston push/pull is normal; no block entity travels with it.
- **Model**: multi-box — a thin stone disc (the wheel) on a wooden
  frame with two legs and a pivot axle, rotated per `face`/`facing`.
  Collision/outline is the union of frame boxes, not a full cube;
  exact box extents must come from the Mojang model, not be guessed
  `[verify]`. The three Faithful tiles map to disc face (`round`),
  frame side (`side`), and axle (`pivot`) with cropped UVs.
- **Use — disenchant**: right-click opens a menu with two input slots
  (top/bottom) and one output. One enchanted item in either input →
  output is the same item with **all non-curse enchantments removed**;
  curses (Binding, Vanishing) and custom name (and armour trim)
  survive. Taking the output spawns XP orbs at the block. An
  enchanted book becomes a plain book. A curse-only item, an
  unenchanted undamaged item, or (since 24w10a) an unbreakable
  unenchanted item gives **no output** — nothing to do.
- **XP refund**: based on the removed enchantments' minimum modified
  enchanting levels: sum them, refund a random amount between
  ceil(total/2) and total XP points (Sharpness V alone: 23–45;
  Mending: 13–25). Curses contribute nothing. Exact rounding and
  orb splitting `[verify decompiled]` — secondary sources disagree
  on the per-enchantment formula, so pin from data, do not average.
- **Use — repair/merge**: two items of the **same type** (same item
  id; iron + diamond pickaxe refused, sword + axe refused) in the
  two inputs → one item with combined remaining durability +
  floor(5% of max durability), capped at max. No XP cost, no
  material cost — but all non-curse enchantments on **both** inputs
  are stripped (XP refunded as above), and the output keeps the top
  input's name/trim. Two enchanted books cannot be merged (24w10a).
  Contrast anvil: 12% bonus, keeps enchantments, costs levels.
- **Penalty reset**: grinding also clears the anvil prior-work
  penalty (repair cost) of the output — zero if no curse remains.
  This is half the block's late-game identity and is invisible data.
- **Menu behaviour**: inputs are not stored in the block; closing the
  menu returns them to the player (dropped if inventory full).
  Hoppers cannot insert/extract (not a container). Comparator reads
  nothing. Observer sees only placement/break state changes.
- **Recipe**: 2 sticks + 1 stone slab + 2 planks (any species),
  shaped, crafting table: stick / stone slab / stick over plank /
  (empty) / plank. The slab must be plain stone slab, not cobblestone
  slab. **Stone slab does not exist in ZaCraftntion yet** (only oak
  slab, states 1118–1120 area), so the recipe cannot resolve today
  even though sticks and planks do.
- **Job site**: weaponsmith villager profession block. An unemployed
  villager claims an unclaimed grindstone within range; breaking it
  unclaims. Generates in village weaponsmith houses and trail ruins.
- **Negatives pinned**: not flammable despite wooden frame `[verify]`,
  not fuel, does not remove curses ever, cannot choose which
  enchantment to strip (all-or-nothing), no redstone output, no
  waterlogging, silk touch irrelevant (self-drop with any pickaxe).

## 2. ZaCraftntion today

- Nothing: no states/item/tiles/recipe/screen. Registry is at 868
  states / 400 tiles at time of writing; grindstone would append
  12 states + 1 item + 3 tiles (counts only).
- **No per-stack enchantment data**: `ItemStack` is
  `{item, count, damage}` (`crates/zc-items/src/lib.rs:709`) — there
  is nowhere for enchantments, curses, custom name, trim, or
  prior-work penalty to live, on any item. This is the same hard
  wall as banner layers / shulker contents.
- **No XP system**: no orb entity, level curve, HUD, or loot-XP
  channel; every landed ore's owed XP waits on the same core.
- **No use-on-block seam**: `try_place` in
  `crates/zc-sim/src/interaction.rs:70` still hard-codes the lever
  toggle before hotbar validation; there is no generic
  "use held item / open menu on clicked block" dispatch, no
  sneak-bypass. Crafting is one-key `craft_first` with
  `Recipe{result,count,ingredients,any_of,needs_table}` — no shaped
  patterns, no menu screens for workstations (`zc-ui` has
  Pause/Inventory/Settings/Death/Help only).
- **No multi-box model geometry**: shapes are
  Empty/FullCube/SlabBottom/SlabTop/NonFull/Cross
  (`crates/zc-registry/src/lib.rs:132`); NonFull is a single inset
  box with stretched UVs, duplicated in meshing and physics extents
  tables. A grindstone rendered that way is the lever/candle
  approximation the owner already rejected visually.
- **Placement orientation** exists in pieces: logs take axis from
  clicked face, pistons/command blocks take facing from look — but
  no block yet combines clicked-face `face` + horizontal `facing`
  (shared with lever/button/end rod placement).
- **Villager** is a placeholder (`EntityKind::Villager`, wander/flee
  AI, "trading deferred" in `crates/zc-entities/src/types.rs:41`) —
  no profession, job-site claim, or trades.
- Tool durability exists (`damage` on stack, break at durability),
  so the repair-merge arithmetic has data to work on the day the
  menu exists; armour items do not exist yet.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/item/tiles | 12 / 1 / 3 | absent | XS data |
| Model/collision | multi-box disc+frame, 12 rotations | single-box shapes only | identity (visual) |
| Placement face+facing | clicked surface + placer | pieces exist, not combined | S |
| Harvest gate | any pickaxe, else no drop | n/a (absent) | XS pin |
| Disenchant | strip non-curse, keep curse/name | no enchantment data at all | **identity** |
| XP refund | ceil(total/2)..total orbs | no XP system | **identity** |
| Repair merge | same-type, +5%, strips enchants | durability data only, no menu | **identity** |
| Penalty reset | prior-work → 0 | no penalty field | hidden identity |
| Menu | 2 inputs + output, spill on close | no workstation screens | M |
| Recipe | sticks+stone slab+planks, shaped | stone slab absent, no shaped | S |
| Job site | weaponsmith claim | villager placeholder | deferred |
| Generation | weaponsmith house, trail ruins | no structures | deferred |

## 4. Plan (dependency-ordered)

1. **XS row + placement** (can land creative-only, labelled): 12
   states, item, 3 Faithful tiles, hardness 2.0/blast 6.0, pickaxe
   gate, `filterLight` 0, face-from-clicked-surface + facing-from-
   placer in `try_place` beside the log-axis arm. Interim NonFull
   inset box only if owner accepts the approximation class;
   otherwise hold render until step 2.
2. **Multi-box model wave** (shared stairs/door/ladder/lever/candle):
   per-block sub-boxes with cropped UVs + rotation, one extents
   table consumed by meshing, physics, and raycast. Grindstone
   extents pinned from Mojang model `[verify]`.
3. **Use-on-block + menu seam** (shared furnace/chest/anvil/loom):
   generic dispatch with sneak-bypass, workstation screen in
   `zc-ui`, menu-held inputs with spill-on-close, no BE needed here.
4. **Per-stack payload** (shared banner/shulker/enchanting): enchantment
   list, curse flags, custom name, prior-work penalty on `ItemStack`
   + save format. Grindstone is the removal-side proving case.
5. **XP core** (shared ores/sculk/furnace): orb entity, level curve,
   HUD, save; then grindstone refund formula pinned from data with
   seeded acceptance tests (Sharpness V → 23–45).
6. **Grindstone logic**: disenchant + merge as a pure function in
   `zc-items` (inputs → output + XP), unit-tested without UI:
   curse retention, book→plain book, same-type refusal, 5% cap,
   no-output cases, penalty reset.
7. **Recipe**: stone slab family first, then shaped crafting (or
   ingredient-count approximation as labelled deviation — owner
   call, same question as creaking heart).
8. **Weaponsmith job site + generation**: with villager professions
   and structures; not a `--` blocker for the workstation identity.

## 5. Owner questions / `--` criteria

- Land the creative-only row + placement now (inset-box look), or
  hold until multi-box geometry so it never looks like a stretched
  cube? (Recommended: hold render, land data only if a wave needs
  the slot filled.)
- Shaped-recipe approximation vs waiting for the crafting grid —
  same standing question as other shaped recipes.
- `--` recommended only after disenchant + merge + XP refund +
  curse retention work end-to-end in Survival with a craftable
  recipe; job-site/generation explicitly not required.
- Uncertainties flagged, not invented: exact model extents, map
  colour/sound/instrument, facing convention per face, XP rounding
  and orb splitting, flammability.
