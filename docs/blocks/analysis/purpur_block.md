# purpur_block — deep analysis and exact-parity plan

Status: studied; state 688 landed this wave, static row exact,
survival source chain absent.
Java Edition is the target unless stated.
Sources: PrismarineJS minecraft-data 26.1 and 1.21.11 `blocks.json`
(local `~/workspace/minecraft-data-ref/`), Minecraft Wiki
"Purpur Block" / "Chorus Fruit" (accessed 2026-12-26), and the
current ZaCraftntion code cited inline.

## 0. Verdict in one paragraph

`purpur_block` is a plain opaque cube and the landed row is exact:
state 688 (`builtin::PURPUR_BLOCK`), hardness 1.5, blast 6.0,
any-pickaxe harvest gate (`ToolTier::Wood` +
`requires_correct_tool`), map colour 24 COLOR_PURPLE, stone sound,
Faithful tile 225 on all faces in both packs, stack-64 block item,
self-drop through the schema default. Dump-verified identical in
26.1 (block 658, single state 14712) and 1.21.11 (block 656,
state 14510). What is missing is everything that makes purpur
obtainable or useful in Survival: the chorus chain (chorus plant /
flower / fruit, smelting to popped chorus fruit, 4 popped -> 4
purpur blocks), the rest of the family (purpur pillar landed as
state 689 but only in its y-axis form; purpur stairs and purpur
slab absent), the End dimension and End-city generation that are
its natural source, and the shared identity fields (note-block
instrument). Allocation for this block: **0 new states, 0 tiles,
0 items**; the family around it needs pillar axis states (+2),
stairs (80) and slab (6) when their systems land.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:purpur_block`, block + item, stack 64 | data (item 327 in 26.1) |
| Block states | 1 (no properties) | data (`states: []`) |
| Hardness | 1.5 | data + Wiki |
| Blast resistance | 6 | data (`resistance`) + Wiki |
| Luminous | no (emission 0) | data |
| Light filtering | `filterLight = 15`, fully opaque | data |
| Collision / shape | full cube | data |
| Tool | pickaxe, any tier harvests (`harvestTools` = all 7 pickaxes incl. copper/netherite) | data |
| Drops | itself; hand/wrong tool breaks slower, no drop | Wiki + gate |
| Map colour | COLOR_PURPLE (24) | Wiki [verify decompiled] |
| Sound | stone group | Wiki |
| Flammable | no (ignite 0 / burn 0); lava does not ignite it | Wiki |
| Piston | normal push/pull | Wiki |
| Note block instrument | bass drum (stone-like) | Wiki |
| Beacon base | no | Wiki |
| Fuel | no | Wiki |

Mining time reference (hardness 1.5, pickaxe): wooden 1.15 s,
stone 0.6 s, iron 0.4 s, diamond 0.3 s, golden 0.2 s, hand 7.5 s
no drop — same class as stone bricks / prismarine.

### 1.2 Obtaining

- **Crafting (the survival source):** 4 popped chorus fruit in a
  2x2 square -> **4 purpur blocks**. Popped chorus fruit is
  chorus fruit smelted in a furnace (0.1 XP). Chorus fruit drops
  from chorus plants (breaking plant blocks, each drops 0-1 fruit
  [verify exact loot]), which grow from chorus flowers on end
  stone in the outer End islands.
- **Natural generation:** End cities are built almost entirely of
  purpur block, purpur pillar, purpur stairs and purpur slab
  (plus end stone bricks); mining the city is the bulk source.
- No other source: no mob drop, no chest loot of note, no
  stonecutter recipe producing purpur block itself.

### 1.3 Family and consumers

- `purpur_pillar`: axis x/y/z (3 states), same 1.5/6.0/gate/map/
  sound; crafted from 2 purpur slabs stacked vertically -> 1
  pillar. End-city columns.
- `purpur_stairs`: 80 states (facing x half x shape x
  waterlogged), 1.5/6.0; 6 purpur blocks -> 4 stairs, stonecutter
  1 -> 1.
- `purpur_slab`: 6 states (type x waterlogged), hardness **2.0**
  (not 1.5 — the family exception), blast 6; 3 purpur blocks ->
  6 slabs, stonecutter 1 -> 2.
- No redstone, comparator, or container behaviour; decorative
  building family only. Shulker / endermite have no interaction
  with the block itself.

## 2. Current ZaCraftntion behaviour

- Registry: `opaque_cube("zc:purpur_block", 1.5, ToolTag::Pickaxe)`
  at state 688 (`crates/zc-registry/src/builtin.rs:2456`), props
  arm shared with pillar (`builtin.rs:3215`): blast 6.0, map 24,
  `SoundGroup::Stone`, `ToolTier::Wood`, `requires_correct_tool`.
  All values match §1.1. Opacity/emission/shape come from
  `opaque_cube` (15/0/full cube, collision on).
- Meshing: tile 225 `purpur_block` on every face
  (`crates/zc-meshing/src/tiles.rs:1061`), Faithful 32x and 64x
  both bundled and registered in `pack.toml` /
  `resource_pack.rs`. No tint (correct: pre-coloured).
- Items: `block_item("zc:purpur_block", builtin::PURPUR_BLOCK)`
  (`crates/zc-items/src/lib.rs:443`), stack 64, self-drop via
  schema default, harvest gate enforced by `resolve_loot` /
  `can_harvest`. Creative-placeable, `/give` resolves.
- Pillar sibling: state 689, tiles 226 top / 227 side, same props
  arm — but a single y-axis form; no axis states, no clicked-face
  placement orientation (the log-family machinery exists and is
  the template).
- Absent entirely: chorus plant/flower/fruit/popped fruit items
  and blocks (grep: no `chorus` in any crate), purpur stairs,
  purpur slab, End dimension, End-city structures, furnace
  smelting. So in Survival the block is currently unobtainable;
  Creative only.
- No tests name purpur; the opaque-cube props guard (blast > 0)
  covers the arm against silent deletion.

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | No survival source: chorus chain + smelting + 4 popped -> 4 recipe all absent | high (identity) | items/behavior/terrain |
| 2 | Purpur stairs (80 states) and slab (6, hardness 2.0) absent; blocked on multi-box geometry + slab merge | medium | meshing/physics/registry |
| 3 | Pillar y-axis only; axis x/z states + placement orientation missing | medium | registry/sim |
| 4 | No End dimension / End-city generation (natural source) | medium | terrain/structures |
| 5 | No `instrument` field (bass drum) — shared with all stone-like blocks | low | registry |
| 6 | No pin tests for the row (gate, map, blast, drop) | low | registry/items |
| 7 | Explosion drop decay / Fortune / Silk negatives unpinned (self-drop already correct under all three) | low | behavior/items |

Explicit negatives to pin when those systems land: not a beacon
base, not fuel, not flammable, no stonecutter recipe *into*
purpur block, chorus fruit itself does not craft purpur (only
popped).

## 4. Plan (dependency order)

1. **XS pin tests** (registry/items): hardness/blast/map/gate/
   drop for 688; hand-break no-drop; pillar shares the arm.
2. **Chorus chain wave**: chorus plant (64 connection states) +
   flower (age 0-5 growth) + fruit item (food, teleport effect —
   food system) + popped chorus fruit + furnace smelting row
   (0.1 XP) + recipe 4 popped -> 4 purpur blocks (2x2,
   `needs_table: false`). Depends on furnace BE + food; do not
   fake the recipe with a substitute ingredient.
3. **Pillar axis**: append x/z states (689 stays y/default),
   reuse log clicked-face axis placement; recipe 2 purpur slabs
   -> pillar once slab exists.
4. **Stairs/slab family wave**: purpur rows in the stairs/slab
   descriptors when multi-box geometry lands; remember slab
   hardness 2.0 exception and stonecutter rows (1 block -> 1
   stair / 2 slabs).
5. **End dimension + End cities**: purpur family is the city
   palette; generation waits for dimensions/structures engines.
6. **Instrument field**: bass drum in the shared `instrument`
   table when note block is completed.

## 5. Architecture blockers

None for the block itself — the row is complete. Every gap is a
shared system already tracked elsewhere: furnace/block-entity
store (smelting), food/effects (chorus fruit), multi-box
connection geometry (stairs), slab merge/waterlogging (slab),
dimensions + structures (End cities), `BlockProps.instrument`
(note block). Purpur adds no new architecture; it is a consumer
of the chorus/End content chain.

## 6. Owner questions

1. `--` criteria: hold until the chorus source chain lands
   (recommended — Creative-only is not parity), or accept
   cube-complete as done for decorative families?
2. Chorus wave timing: with the End dimension, or earlier as a
   standalone plant/food wave on end stone in Creative-built
   islands?

## 7. Uncertainties

- Map colour 24 COLOR_PURPLE from Wiki; `[verify decompiled]`
  against Mojang data before `--`.
- Chorus plant fruit drop counts/conditions `[verify]` against
  loot tables when the chorus wave is specced.
- Sound group stone assumed from Wiki family listing; exact
  break/place/step sounds `[verify]` if a dedicated purpur sound
  type exists in newer versions.
