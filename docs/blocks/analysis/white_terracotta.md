# white_terracotta — deep analysis and exact-parity plan

Block family: `minecraft:white_terracotta` as representative of the
16 dyed terracotta colours → ZaCraftntion `zc:white_terracotta` …
`zc:black_terracotta`, all currently **absent**. Only the undyed
`zc:terracotta` exists (wave 25). Sources: PrismarineJS
minecraft-data 26.1 local dump (read directly), Minecraft Wiki
`Terracotta` (dyeing, smelting, generation, trades). Conflict order:
official > structured dump > Wiki. The dump has no map colours,
recipes, or generation data, so those are Wiki-sourced and flagged
where unverified.

## 0. Verdict in one paragraph

This is the cheapest possible colour family: 16 single-state opaque
cubes, identical static rows, one Faithful tile each, no behaviour,
no block entity, no facing (that is glazed terracotta, a different
family with 4 facing states and push-reaction Block). The only real
work is the survival chain around it — smelting clay into plain
terracotta, dyeing 8 plain + 1 dye → 8 coloured, smelting coloured
→ glazed — and two of those three links need systems that do not
exist yet (furnace/smelting, 14 of 16 dye items). Landing the 16
rows alone is honest creative-mode parity, but survival-obtainable
parity waits on the furnace wave and the dye wave. One data error
found in the landed plain row: map colour 34 is PODZOL; undyed
terracotta is COLOR_ORANGE (15) `[verify]`, and each dyed colour
has its own dedicated map colour in the 36–51 range, **not** the
dye map colours wool uses — cloning the wool table would be wrong
for all 16.

## 1. Minecraft spec (Java)

### 1.1 Identity and static row (dump-verified, 26.1)

All 16 colours are separate blocks (ids 484–499), one state each,
no properties:

| Property | Value (all 16) |
|---|---|
| Hardness / blast resistance | 1.25 / 4.2 |
| Tool | any pickaxe harvests; hand/wrong tool drops nothing |
| Opacity / emission | filterLight 15, emitLight 0 |
| Shape / collision | full cube |
| Stack | 64 |
| Drop | itself |
| Flammable | no |
| Push reaction | Normal (piston movable both ways) |

Mining ticks at hardness 1.25 with the harvest gate: wooden
pickaxe (speed 2) `ceil(1.25*30/2) = 19`, stone 10, iron 7,
diamond 5, gold 4, hand `ceil(1.25*100/1) = 125` no drop.
Sound group is stone. Note block instrument: bass drum (stone
family) `[verify]` — same missing `instrument` field as every
other stone block.

### 1.2 Map colours — dedicated range, not dye colours

Dyed terracotta got unique map colours in 17w17a. The dedicated
ids run 36–51 in dye order: white 36, orange 37, magenta 38,
light blue 39, yellow 40, lime 41, pink 42, gray 43,
light gray 44, cyan 45, purple 46, blue 47, brown 48, green 49,
red 50, black 51 `[verify against Mojang data generator before
landing — Wiki-sourced]`. Undyed terracotta has no dedicated id;
it uses COLOR_ORANGE 15 `[verify]`. The landed `zc:terracotta`
arm says 34, which is PODZOL — that looks like a clone error from
the spruce-planks row and should be fixed in the same commit that
lands the colours, with a pin test.

### 1.3 Obtaining

- **Dyeing (only crafting route):** 8 undyed terracotta around
  1 matching dye → 8 of that colour. Requires the 3×3 grid
  (crafting table). Irreversible: dyed terracotta cannot be
  re-dyed or undyed; the recipe input is plain terracotta only.
  Bedrock additionally accepts bone meal/lapis/cocoa/ink sac
  directly — Java does not; do not implement the Bedrock variant.
- **Plain terracotta:** smelt a clay block (200 ticks, 0.35 XP).
  Clay balls smelt into brick instead — the classic mix-up; the
  smelting table must key on the block item, not the ball.
- **Glazing:** smelt any dyed colour → glazed terracotta of the
  same colour (0.1 XP). Plain terracotta cannot be glazed
  directly. Glazed is a separate family (facing ×4, hardness
  1.4/1.4, push Block) — out of scope here, recorded as consumer.
- **Generation:** badlands bands contain red, orange, yellow,
  brown, white, and light gray (plus undyed); white also in
  plains-village houses and abandoned camps `[verify camp]`.
  No badlands biome exists in `zc-terrain`.
- **Trades:** expert mason sells 1 of any colour for 1 emerald
  (12 uses). No villager trading exists.

### 1.4 Consumers and negatives

- Smithing template duplication accepts any terracotta (plain or
  dyed) with diamond + template → 2 templates. No smithing.
- Not a beacon base, not fuel, not compostable, no redstone
  behaviour, conducts redstone as a normal opaque cube.
- No slab/stairs/wall variants exist in vanilla — do not invent
  them when the shape families land.

## 2. ZaCraftntion today

- `zc:terracotta` landed wave 25: opaque cube, hardness 1.25,
  blast 4.2, stone sound, wood-tier pickaxe gate — static row
  exact except map colour 34 (see §1.2). Item row exists.
  No smelting source (creative/give only in survival terms).
- `zc:clay` + `zc:clay_ball` exist with the 4-ball loot and
  4-ball → clay recipe, so the furnace input chain is ready.
- Dyes: only `zc:yellow_dye` and `zc:red_dye` exist. White dye
  (bone meal / lily of the valley) does not; `zc:bone_meal`
  exists as an item but has no use.
- Faithful tiles: all 16 `<colour>_terracotta.png` verified
  present in the f32 clone (and glazed set beside them). Atlas
  is at 253/256 tiles at analysis time — **the 16 tiles do not
  fit**. This family is the one that forces the atlas decision
  (UV rotation does not help single-tile cubes; the atlas must
  grow or tiles must be shared/packed differently).

## 3. Gap table

| # | Gap | Severity |
|---|---|---|
| 1 | 16 colour blocks/items absent | identity |
| 2 | Atlas 253/256 — 16 new tiles overflow | blocker |
| 3 | Plain terracotta map 34 (PODZOL) vs 15 `[verify]` | data |
| 4 | No furnace → no clay→terracotta, no glazing | survival |
| 5 | 14/16 dye items + dye sources absent | survival |
| 6 | Dyeing recipe shape (8+1→8, table) untested in recipe model | minor |
| 7 | No badlands generation / village structures | generation |
| 8 | No mason trades, smithing, instrument field | deferred |

## 4. Plan (dependency order)

1. **Atlas decision first** (owner): grow atlas beyond 16×16
   (VRAM cost at 64x on Vega) vs other packing. Every colour
   family after this one (concrete, glazed, stained glass)
   hits the same wall; terracotta is just first.
2. Land 16 rows + items + tiles via the cube batch path, map
   colours 36–51 after generator verification, fix plain map
   colour in the same commit, pin tests for map table + gate +
   mining ticks. Creative parity complete at this step.
3. Dye wave: 14 missing dye items with sources (bone meal →
   white is already half-present), then 16 dyeing recipes
   `8 terracotta + 1 dye → 8`, `needs_table: true`. The recipe
   model already expresses exact-count multi-ingredient; add a
   test that dyed input does not match (plain key only).
4. Furnace wave (shared): clay block → terracotta (0.35 XP
   ledger), dyed → glazed (0.1 XP) once glazed rows land.
5. Badlands biome + band generation with terrain work;
   structures/trades/smithing deferred with their systems.

## 5. Owner questions

1. Atlas growth now, or hold colour families until the atlas
   strategy is decided with beds (UV rotation helps beds, not
   terracotta)?
2. Land rows creative-only ahead of furnace/dyes (wool precedent)
   or wait for the survival chain?
3. `--` criteria: rows + dyeing + smelting source, or also
   badlands generation?

## 6. Uncertainties

Map colour ids 36–51 and plain = 15 are Wiki/memory-sourced
`[verify]` against the Mojang data generator before landing;
everything in §1.1 is dump-verified. XP values 0.35/0.1 are
Wiki-sourced. Abandoned-camp generation flagged `[verify]`.
