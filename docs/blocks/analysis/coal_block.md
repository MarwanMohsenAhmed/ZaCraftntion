# coal_block — deep analysis and exact-parity plan

Status: studied; state 792 landed (concurrent parent work, wave 35).
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json` /
`items.json` (local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Block of Coal" and "Fire" (accessed 2026-12-26), and current
ZaCraftntion code.

## 0. Verdict in one paragraph

The landed row is nearly exact: single state, hardness/blast
5.0/6.0, any-pickaxe harvest gate, opaque full cube, map colour
29 COLOR_BLACK, stone sound, Faithful tile 317 in both packs,
stack-64 item, 9 coal → 1 block table recipe, and fuel value
16000 ticks on the item row. Three real gaps: the **reverse recipe**
(1 block → 9 coal, inventory-legal) is missing, so storage is
one-way; **flammability props are absent** — Minecraft coal block
burns like a log (ignite 5 / burn 5), ours defaults to 0/0
non-flammable; and the fuel value has **no consumer** (no furnace),
so the block's second identity — 80-item smelting fuel, 11.1% more
efficient than nine loose coal — is inert data. Note-block
instrument is **bass drum** (no instrument field exists yet).
Allocation to finish: **0 states, 0 tiles, 0 items**.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:coal_block`, block + item, stack 64 | data (block 555, item 83 in 26.1) |
| Block states | 1 (no properties) | data (state 12913 in 26.1) |
| Hardness / blast | 5.0 / 6.0 | data + Wiki |
| Tool | any pickaxe harvests; hand/wrong tool drops nothing | data `harvestTools` = all 7 pickaxes + Wiki |
| Drops | itself | data |
| Luminous / light filter | 0 / 15, fully opaque | data |
| Collision / shape | full cube | data |
| Flammable | **yes: ignite odds 5, burn odds 5** (same row as logs) | Wiki Fire table |
| Catches fire from lava | infobox says no; Fire table groups it with logs (yes) — `[verify against decompiled FireBlock]` | Wiki conflict |
| Map colour | 29 COLOR_BLACK | Wiki |
| Note-block instrument | **Bass drum** (JE); Bedrock default harp is the clone trap | Wiki |
| Sound type | stone (`block.stone.*`, pitch 0.8) | Wiki |
| Push reaction | normal (piston-movable) | general rules |
| Friction | default 0.6 | no special value |
| Renewable | yes (coal from ore/withers/wither skeletons) | Wiki |

### 1.2 Crafting (storage loop)

- 9 coal (full 3×3, table required) → 1 coal block.
- 1 coal block (shapeless, inventory 2×2 legal) → 9 coal.
- **Charcoal negative:** crafted only from regular coal, never
  charcoal — pin this before a generic `#coals` tag sweep adds it.
  Charcoal item does not exist here yet, so the negative is free
  today and must stay free.

### 1.3 Fuel identity

- Furnace fuel: **16000 ticks** (800 s), smelts 80 items — ten
  times one coal (1600), i.e. 11/9× the nine loose pieces (72
  items). The efficiency bonus is the point of the block.
- Negatives: **not** fuel for a minecart with furnace; **not** a
  beacon base block (iron/gold/diamond/emerald/netherite only) —
  storage-block family sweeps must not include it in either set.

### 1.4 Natural generation

- Trail ruins only. No structures exist here; do not fake with
  terrain scatter.
- Coal supply chain: coal ore / deepslate coal ore (landed),
  wither skeleton drops, chest loot. Ore smelting → coal needs the
  furnace wave.

### 1.5 Breaking times (JE, seconds)

Hand 25 (no drop), wooden pickaxe 3.75, stone 1.9, iron 1.25,
diamond 0.95, netherite 0.85, gold 0.65 `[verify gold/netherite
against Wiki table]`. The landed formula (harvestable
`ceil(h*30/speed)`, else `ceil(h*100/speed)`) reproduces the
wood/stone/iron/diamond values with speeds 2/4/6/8; netherite
tools do not exist here.

## 2. Current ZaCraftntion behaviour

- `COAL_BLOCK = 792`, `opaque_cube("zc:coal_block", 5.0, Pickaxe)`
  (`crates/zc-registry/src/builtin.rs:581,2697`); props arm sets
  blast 6.0, map 29, `SoundGroup::Stone`, wood-tier gate +
  `requires_correct_tool` — all correct. **No ignite/burn odds**
  (defaults 0/0, wrong: should be 5/5).
- Tile 317, all faces (`crates/zc-meshing/src/tiles.rs:661,1203`);
  Faithful 32x/64x `coal_block.png` present and mapped in both
  `pack.toml` files.
- Item row `fuel_block("zc:coal_block", COAL_BLOCK, 16000)`
  (`crates/zc-items/src/lib.rs:592`) — fuel value exact, but no
  furnace/smelting consumer reads any fuel value yet.
- Recipe 9 `zc:coal` → 1 block, `needs_table: true`
  (`crates/zc-items/src/lib.rs:1373`) — correct. **No 1 → 9
  reverse recipe** (grep: no `result: "zc:coal"` recipe), so coal
  put into a block cannot be recovered except by mining the block
  back as a block.
- `zc:coal` item exists (fuel 1600, torch recipe); no `zc:charcoal`
  item, so the charcoal negative currently holds by absence.
- No trail-ruins generation, no note-block instrument field, no
  fire engine to consume flammability even once props land.

## 3. Gap table

| # | Gap | Severity | Fix size |
|---|---|---|---|
| 1 | Reverse recipe 1 block → 9 coal missing; storage one-way | functional | XS |
| 2 | Flammability 0/0, should be ignite 5 / burn 5 (log row) | data | XS props |
| 3 | Fuel 16000 has no consumer (no furnace/smelting) | system | furnace wave |
| 4 | Bass-drum instrument: no `instrument` field on props | shared | note-block wave |
| 5 | Catches-from-lava value unresolved (Wiki self-conflict) | data | `[verify]` + `catches_from_lava` bit (fire wave) |
| 6 | Charcoal negative unpinned (no charcoal item yet) | regression risk | pin test with charcoal wave |
| 7 | Beacon-base / minecart-fuel negatives unpinned | regression risk | pin when those systems land |
| 8 | Trail-ruins generation absent | structures | deferred |
| 9 | No pin tests naming coal_block props/recipe round-trip | hygiene | XS |

## 4. Plan (dependency order)

1. **XS data pass (one commit):** reverse recipe
   `needs_table: false`, ignite/burn 5/5 in the props arm. Pin
   tests: hardness/blast/map/gate/flammability, recipe round-trip
   9 coal → block → 9 coal, fuel ticks 16000.
2. **Furnace wave (shared):** smelting table + fuel consumption
   makes the 16000 value live; coal ore → coal row joins the
   supply chain. Efficiency identity (80 vs 72 items) is the
   acceptance test, not just "burns".
3. **Fire wave (shared):** resolve catches-from-lava against
   decompiled data before encoding; coal block must burn away
   (burn odds 5), never infiniburn.
4. **Note-block wave (shared):** `instrument = BassDrum` via the
   per-block instrument field, never derived from sound group
   (stone sound would also give bass drum here by luck — lapis
   block is the counterexample that forbids derivation).
5. **Structures:** trail ruins loot/generation with the structure
   system; no interim scatter.

## 5. Architecture notes

- Coal block is the proving case that storage blocks are not one
  family: coal (fuel, flammable, not beacon base), lapis (storage
  only, harp), redstone (power source), metal/gem blocks (beacon
  base), hay/bone (axis, reversible), nether wart (one-way). Each
  consumer set (beacon base, fuel, flammable, instrument) must be
  explicit per-block data, never "all storage blocks".
- Fuel lives item-side (`fuel_block`) while flammability lives
  block-side (props) — correct split, since the same item is both
  placeable and burnable; furnace wave should read fuel from the
  item row only.

## 6. Owner questions

1. `--` criteria: XS pass (reverse recipe + flammability + pins)
   now, or hold until furnace makes fuel live (recommended: XS
   pass earns `--` for the block; fuel consumer is furnace's
   criterion, not coal block's)?
2. None specific beyond the shared instrument/fire decisions.

Uncertainties flagged, not invented: catches-fire-from-lava
(Wiki infobox vs Fire table conflict), gold/netherite breaking
times, trail-ruins coal-block frequency `[verify against Mojang
structure data before generation work]`.
