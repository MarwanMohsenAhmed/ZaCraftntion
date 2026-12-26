# netherite_block — deep analysis and exact-parity plan

Status: studied; state 832 landed (concurrent parent work).
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 `blocks.json`/`items.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Block of Netherite" (accessed 2026-12-26), and current
ZaCraftntion code.

## 0. Verdict in one paragraph

The landed row is exact as a static cube: single state, hardness
50.0, blast resistance 1200.0 (obsidian-class), diamond-tier
pickaxe gate, opaque, map colour 29 COLOR_BLACK, Faithful tile 359
in both packs, stack-64 self-drop item. But the block is
**survival-unobtainable and functionally inert**: there is no
`zc:netherite_ingot` item, so neither the 9-ingot → block recipe
nor the reverse block → 9 ingots exists; the whole production
chain (ancient debris → smelt → scrap, 4 scrap + 4 gold → ingot)
is absent despite ancient debris itself having landed at state
831; and its identity consumers — beacon base membership and
piston-movable obsidian-class blast resistance — have no systems
to consume them yet (no beacon; piston push reaction is default
Normal, which happens to match, but explosion-while-moving and
wither destruction are unmodelled). Sound is generic `Metal`
where Minecraft has a dedicated `netherite_block` sound type.
Allocation to finish the block itself: **0 states, 0 tiles**;
1 item (ingot) + 2 recipes for the storage loop.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:netherite_block`, block + item, stack 64 | data (block 915, item 94 in 26.1) |
| Block states | 1 (no properties) | data (state 21818 in 26.1) |
| Hardness / blast | 50.0 / 1200.0 — same pair as obsidian | data + Wiki |
| Tool | diamond or netherite pickaxe only (`needs_diamond_tool`); lesser tools drop nothing | data `harvestTools` = {diamond_pickaxe, netherite_pickaxe} + Wiki |
| Drops | itself | data |
| Luminous / light filter | 0 / 15, fully opaque | data |
| Collision / shape | full cube | data |
| Map colour | 29 COLOR_BLACK | Wiki |
| Note block instrument | harp (default) — not bass drum despite stone-like look | Wiki |
| Sound type | dedicated `netherite_block` | Wiki |
| Flammable | no | Wiki |
| Tags | `beacon_base_blocks`, `mineable/pickaxe`, `needs_diamond_tool` | Wiki |

### 1.2 Mining times

Formula `ceil(hardness × 30 / speed)` harvestable,
`ceil(hardness × 100 / speed)` not:

| Tool | Speed | Ticks | Drop |
|---|---|---|---|
| Diamond pickaxe | 8 | 188 (9.4 s) | yes |
| Netherite pickaxe | 9 | 167 (8.35 s) | yes |
| Iron pickaxe | 6 | 834 | no |
| Hand | 1 | 5000 | no |

Efficiency/Haste scale these in Minecraft; neither exists here yet.

### 1.3 Obtaining — the expensive chain

- Crafting: 9 netherite ingots (3×3, table) → 1 block;
  1 block → 9 ingots (inventory-legal, shapeless).
- One ingot = 4 netherite scrap + 4 gold ingots (shapeless);
  one scrap = smelting/blasting 1 ancient debris.
- So one block = 36 ancient debris + 36 gold ingots. A full
  4-layer beacon pyramid of netherite = 164 blocks = 5,904
  ancient debris.
- Ancient debris generates only in the Nether (y 8–22 main batch,
  y 8–119 sparse batch, buried, blast-resistant so bed/TNT mining
  works). No natural netherite blocks generate anywhere.
- Item form is fire/lava-immune (all netherite items float in
  lava and don't burn) — item-entity property, not block.

### 1.4 Identity behaviours

1. **Beacon base**: valid pyramid block, freely mixed with iron /
   gold / diamond / emerald blocks; layers 3×3, 5×5, 7×7, 9×9.
2. **Piston-movable blast shield**: unlike obsidian (push
   reaction Block), netherite block pushes and pulls normally
   while keeping blast 1200 — the redstone use case (movable
   wither/TNT containment). Caveat: while being moved by a piston
   it can be destroyed by explosions (Java).
3. **Wither**: destroyed by blue wither skulls and by wither
   contact — it is *not* wither-immune despite blast 1200.
   Immunity must be an explicit tag set, never derived from blast
   resistance (same lesson as obsidian/enchanting table).
4. Not dragon-immune either `[verify dragon_immune tag membership
   against decompiled]` — do not assume from blast value.
5. Negatives: not fuel, not flammable, no XP, no smelting recipe
   for the block itself, does not oxidize, not a conduit frame.

## 2. Current ZaCraftntion behaviour

- State 832, `opaque_cube("zc:netherite_block", 50.0, Pickaxe)`
  (`crates/zc-registry/src/builtin.rs:2804`); props arm sets blast
  1200.0, map 29, `SoundGroup::Metal`, `ToolTier::Diamond`,
  `requires_correct_tool = true` — all values correct except sound
  group granularity.
- Tile 359 `netherite_block`, present in both Faithful packs
  (`pack.toml` line 666 in each); single tile all faces, correct.
- Item row exists (`block_item`, stack 64, self-drop by schema).
- **No `zc:netherite_ingot` item, no `zc:netherite_scrap` item**,
  hence no recipes in either direction. `/give netherite_block`
  is the only source.
- Ancient debris landed (state 831, hardness 30, blast 1200,
  diamond gate) but drops itself with no smelting route — the
  chain is broken at every link after the ore.
- Netherite tools do not exist (header comment in `zc-items`
  documents speed 9; no item rows), so the diamond pickaxe at
  188 ticks is currently the only harvest route — which matches
  Minecraft's gate, just without the faster option.
- Push reaction defaults to Normal — accidentally correct.
  Explosion code uses blast resistance, so the 1200 shield works
  statically; explosion-while-moving does not exist as a concept.
- No beacon, no wither, no dragon, no instrument field, no
  item-entity lava immunity, no pin tests naming the block.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | No ingot/scrap items, no 9⇄1 recipes — storage loop absent, creative-only | H | XS (items + 2 recipes; ingot recipe needs scrap+gold) |
| 2 | Production chain absent: debris smelting, scrap+gold → ingot; no furnace at all | H | furnace wave |
| 3 | No Nether generation for ancient debris — even with furnace, no survival source | H | dimension wave |
| 4 | Beacon base membership unrecorded; no beacon | M | beacon wave; record explicit set |
| 5 | Sound generic Metal vs dedicated `netherite_block` type | L | XS when sound groups expand |
| 6 | Wither/dragon destruction semantics absent; blast-derived immunity trap | M | mob waves; explicit tags |
| 7 | Explosion-while-piston-moving absent | L | piston/explosion refinement |
| 8 | Item-form lava/fire immunity absent | L | item-entity wave |
| 9 | Instrument harp unrecorded (no field) | L | shared note-block blocker |
| 10 | Zero pin tests | L | XS |

## 4. Dependency-ordered plan

1. **XS now**: add `zc:netherite_ingot` + `zc:netherite_scrap`
   material items; recipes 9 ingot → block (table) and
   block → 9 ingot (inventory); pin tests for hardness/blast/
   gate/map/mining ticks (188 diamond, 834 iron no-drop).
   Scrap+gold → ingot recipe can land at the same time (gold
   ingot exists) even before smelting gives scrap a source.
2. **Furnace wave**: ancient debris → scrap smelting/blasting
   rows (2.0 XP smelt `[verify]`) — completes the chain except
   generation.
3. **Nether wave**: ancient debris generation batches (buried,
   y-banded) — first real survival source. Do not fake an
   overworld band; rarity is the identity.
4. **Beacon wave**: `beacon_base_blocks` explicit set
   {iron, gold, diamond, emerald, netherite} — never derive from
   material/blast.
5. **Mob waves**: wither blue-skull/contact destruction list and
   dragon immunity as explicit tags; piston-moving explosion
   vulnerability with the moving-block entity work.
6. **Item-entity wave**: netherite item lava immunity flag shared
   by ingot/scrap/block/tools/armour.

## 5. Owner questions

- `--` criteria: recommended held until at least the storage loop
  (step 1) + smelting chain land; full `--` arguably waits for a
  survival source (Nether), same call as purpur/quartz.
- Land ingot/scrap items + recipes now as creative-fed rows
  (wool/concrete precedent), or hold for the furnace wave?
