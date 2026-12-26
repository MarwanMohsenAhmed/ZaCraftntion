# terracotta — deep analysis and exact-parity plan

Block: `minecraft:terracotta` → ZaCraftntion `zc:terracotta`,
state **673**, tile **205**. Family context: 33 blocks total in
the dump — plain terracotta + 16 dyed (`white_terracotta` …
`black_terracotta`) + 16 glazed (`white_glazed_terracotta` …,
facing states, push-only piston behaviour already noted in
`zc-registry` `PushReaction` docs). Only the plain block has
landed. Sources: PrismarineJS minecraft-data 26.1 + 1.21.11
local dumps, Minecraft Wiki `Terracotta` / `Smelting` /
`Badlands`. Conflict order: official > dump > Wiki.

## 0. Verdict in one paragraph

The static row is exact — single-state opaque cube, hardness
**1.25**, blast **4.2**, any-pickaxe harvest gate, stone sound,
self-drop, stack-64 item, Faithful tile in both packs — and
that is all there is. Terracotta's survival identity is a
**smelting product**: clay block → terracotta in a furnace, and
there is no furnace, so the block is creative-only despite clay
(672) and clay balls having just landed. The 16 dyed variants
(8 plain + 1 dye → 8 dyed, the only dyeing recipe with that
ratio) and 16 glazed variants (smelt dyed terracotta, facing
states, piston push-never-pull) are absent, as is badlands
generation where terracotta bands are the terrain itself. Map
colour **34 is suspect**: 34 is PODZOL in the Java MapColor
table; dyed terracotta owns ids 36–51 (TERRACOTTA_WHITE …
TERRACOTTA_BLACK in dye order) and plain terracotta's exact id
needs verification against Mojang data before the dyed wave
bakes a table around it `[verify]`.

## 1. Minecraft spec

### 1.1 Identity and static properties

Dump-verified (26.1): plain + 16 dyed are single-state,
hardness **1.25**, resistance **4.2**, material
`mineable/pickaxe`, harvestTools = every pickaxe tier
(wood through netherite), filterLight 15, emitLight 0,
self-drop, stack 64. 1.21.11 identical apart from ids.
Glazed variants: same hardness/blast, 4 facing states each,
not flammable, piston push reaction push-only (never pulled
by sticky pistons — the one family member where push reaction
is identity, not trivia).

Mining: hand breaks in ceil(1.25×100/1) = 125 ticks with no
drop (gate); wooden pickaxe harvests in ceil(1.25×30/2) = 19
ticks. Non-flammable, not fuel, no instrument special case
(bass drum via stone-like material `[verify]`), no compost.

### 1.2 Production (the identity)

- **Smelting**: clay block → terracotta, 200 ticks, 0.35 XP
  `[verify XP value]`. This is the only renewable source
  besides badlands mining.
- **Dyeing**: 8 terracotta + 1 dye → 8 dyed terracotta
  (shaped ring). Unique ratio; every other dyeing recipe in
  the game is 1:1 or 8:8-glass style — do not clone wool's
  1 wool + 1 dye.
- **Glazing**: smelt dyed terracotta → glazed terracotta of
  the same colour. Glazed cannot be dyed or un-glazed.
- **Generation**: badlands strata bands (plain + dyed layers
  in fixed-ish sequences), terracotta in trail ruins / desert
  pyramids as decoration `[verify structures]`. No badlands
  biome exists in `zc-terrain`.

### 1.3 Map colours

Dyed terracotta map ids are the dedicated TERRACOTTA_* range
**36–51** in dye order (white 36 … black 51), distinct from
the COLOR_* dye range 15–30 that wool/concrete use — the
classic clone trap. Plain terracotta's id is `[verify]`
(current tree value 34 = PODZOL, almost certainly a
placeholder that was never checked).

## 2. Current ZaCraftntion behaviour

- State 673 `opaque_cube("zc:terracotta", 1.25, Pickaxe)`,
  props arm: blast 4.2, map 34, Stone sound, Wood tier gate
  with `requires_correct_tool` — matches §1.1 except map.
- Tile 205, Faithful 32/64 both packs, item row present.
- No recipe, no smelting table entry (no furnace at all),
  no dyed/glazed states, no generation, no tests naming
  terracotta.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Static row | 1.25/4.2, pickaxe gate | exact | — |
| Map colour | `[verify]`, dyed 36–51 | 34 (podzol) | M data |
| Source | smelt clay block | none (creative-only) | H identity |
| Dyed ×16 | 8+1 dye → 8 | absent | M family |
| Glazed ×16 | facing, push-only | absent | M family |
| Generation | badlands bands | no badlands | M terrain |
| XP | smelting XP | no XP system | shared |

## 4. Plan (dependency order)

1. **XS data**: verify + fix plain map colour; pin test for
   gate/blast/hardness so the row cannot silently drift.
2. **Furnace wave** (shared, see furnace.md): smelting table
   row clay → terracotta lands with the machine; do not fake
   a crafting recipe.
3. **Dyed wave**: 16 states + 16 tiles (atlas budget: tiles
   at 215+/256 — dyed+glazed = 32 tiles, fits only if atlas
   strategy is decided; glazed patterns are rotation-sensitive
   and want UV rotation, not 4 tiles per colour), dye items
   ×16 prerequisite, 8+1 recipe shape (needs shaped/count
   recipe support beyond current ingredient counts — current
   `Recipe` can express 8 terracotta + 1 dye → 8, verify
   consumption semantics).
4. **Glazed wave**: 64 facing states, placement facing from
   player yaw, `PushReaction::PushOnly` wiring in piston
   pull path, smelting rows per colour.
5. **Badlands**: terrain biome with strata bands; dyed layers
   make this the family's generation identity.

## 5. Architecture blockers

- Furnace/block-entity store (shared with chest/dispenser).
- Atlas capacity + UV rotation decision (glazed patterns).
- Dye item family (14 of 16 dyes missing).
- Biome system beyond current 5 biomes.

## 6. Owner questions

1. `--` for plain terracotta after map fix + furnace smelting
   row, or held until dyed/glazed family lands?
2. Dyed+glazed in one 32-block wave once dyes exist, or split?
3. Badlands biome priority vs other terrain work?
