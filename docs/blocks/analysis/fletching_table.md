# Fletching table — deep analysis

Block: `minecraft:fletching_table`. ZaCraftntion: **row landed
concurrently** in the parent's uncommitted workstation wave —
state 869, tiles 402 (`fletching_table_top`) / 403
(`fletching_table_side`), stack-64 block item. This analysis
audits that row; it claims no ids and touches no code. Headline:
the static row is exact and — uniquely among workstations — the
missing GUI is *correct*, because vanilla Java has none. The
identity is the fletcher job site, which does not exist here;
plus one visual bug (the front/target tile was never copied) and
a landable-now recipe.

## 1. Minecraft spec (dump-verified 26.1 + 1.21.11, Wiki semantics)

- **1 state**, no properties. Dump: 26.1 block 843, state 20771;
  1.21.11 block 841, state 20569. Identical rows in both
  versions. There is no facing property — the model is
  fixed-orientation regardless of placer position (target faces
  east/west, knife-and-feather on top), so placement context is
  a non-issue, unlike carved pumpkin / end portal frame.
- **Static row**: hardness 2.5, blast resistance 2.5,
  `filterLight` 15 (fully opaque cube, full collision,
  suffocates, spawnable top), emission 0, stack 64, drops
  itself. Map colour 13 WOOD. Sound type wood. Note-block
  instrument bass `[verify]`.
- **Tool**: axe-fastest (`mineable/axe`), **no harvest gate** —
  the dump lists no `harvestTools`, and the Wiki confirms it
  drops itself broken by hand or any tool. Mining ticks (JE,
  hardness 2.5): hand 75, wooden axe 38, stone 19, iron 13,
  diamond 10, netherite 9, golden 13 `[verify]` exact table.
- **No player function — and that is parity.** Right-clicking a
  fletching table in Java does nothing: no GUI, no arrow
  crafting, despite Mojang announcing a function in 2019 that
  never shipped. Any implementation that opens a menu here
  would be *wrong*. The block must also not fall through to
  generic workstation handling (crafting-grid proximity checks
  must name `crafting_table` exactly, never a "table" suffix or
  workstation tag that sweeps this in).
- **Job-site identity**: an unclaimed fletching table is the
  fletcher profession's job site block. A nearby unemployed
  adult villager (not a nitwit, no existing job site) can claim
  it during work hours if it is reachable/pathfindable, gaining
  the fletcher profession (green particles, feathered cap).
  Breaking/moving the claimed table unassigns the profession
  (unless the villager has already traded, locking it). The
  fletcher then restocks at the table and trades sticks/gravel/
  flint/feathers/string in, arrows/bows/crossbows/tipped arrows
  out by level, enchanted bow at expert, enchanted crossbow at
  master. Exact claim radius, POI ticket rules, and work-hours
  schedule are villager-AI data `[verify decompiled]` — do not
  invent a radius.
- **Recipe**: 2 flint (top row) over a 2×2 of any planks
  (`#minecraft:planks`, all 12 species incl. crimson/warped in
  the dump's expansion) → 1. Three rows tall, so it needs a
  crafting table. Dump-verified shape in 26.1 `recipes.json`.
- **Fuel**: burns in a furnace for 300 ticks (1.5 items), same
  as one plank.
- **Fire**: Java flammability is *none* — fire does not spread
  to/from it (Bedrock differs; do not clone Bedrock), but it
  **catches fire from lava** contact. That split (ignite/burn
  odds 0, lava-catch true) is the same shape as crafting table
  and needs the lava-ignition bit the fire analyses already
  record as missing.
- **Generation**: inside fletcher houses in villages — common,
  and the main survival source besides crafting. No structures
  system exists here, so no village source today.
- **Model**: full cube, four textures — top (knife + feather),
  front (target, on east/west faces), side (north/south),
  bottom = oak planks. Faithful `fletching_table_top/front/side`
  verified present in both local clones (f32 + f64).
- Negatives pinned: not a container, no block entity, no
  comparator output, piston push/pull normal, not
  waterloggable, no silk/fortune interaction, renewable.

## 2. Current ZaCraftntion behaviour (audited concurrent row)

- `crates/zc-registry/src/builtin.rs`: state 869
  `opaque_cube("zc:fletching_table", 2.5, ToolTag::Axe)`;
  props arm sets blast 2.5, map colour 13, `SoundGroup::Wood`.
  No harvest gate — correct. Opacity/emission/drop all match
  §1. This row is exact.
- `crates/zc-items/src/lib.rs`: `block_item` row exists, but it
  is **not** a `fuel_block` — fuel 0 vs Minecraft 300 ticks.
  No recipe names it (`grep fletching` in zc-items returns only
  the item row), although both ingredients already exist:
  `zc:flint` (material, gravel 10% loot) and the `PLANKS`
  any-of group. Creative/`/give`-only today.
- `crates/zc-meshing/src/tiles.rs`: top → tile 402, bottom →
  oak planks, **all four sides → tile 403 (side)**. The front
  tile was never copied into either Faithful pack (md5 check:
  pack top/side are byte-identical to the f32 clone; no
  `fletching_table_front.png` in the packs at all). The target
  faces — the block's most recognisable side — render as plain
  side planks. One tile + one match arm fixes it; no UV
  rotation needed because orientation is fixed.
- Villager: `zc-entities` has a placeholder villager (wander/
  flee, "trading deferred"). No profession, no job-site/POI
  claiming, no trades, no restock schedule, no pathfinding to
  blocks. The block's entire identity consumer is absent.
- Right-click: nothing opens — accidentally correct parity, but
  unpinned; a future use-on-block seam must keep this block a
  no-op (and sneak-bypass irrelevant) rather than inheriting a
  workstation GUI.
- No village generation (no structures), so no natural source.
- Flammability props default 0/0 — matches JE spread behaviour
  by accident; lava-catch unrepresentable (shared missing bit).
- Zero pin tests name the block.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| Static row (2.5/2.5, axe, no gate, map 13, opaque) | as §1 | exact | — |
| Right-click | nothing (no GUI in JE) | nothing | parity, pin it |
| Front/target faces | front tile E/W | side tile everywhere, front tile absent from packs | visual bug, XS |
| Recipe 2 flint + 4 any-planks, needs table | yes | absent, ingredients exist | XS, landable now |
| Fuel 300 ticks | yes | 0 | XS (moot until furnace) |
| Fletcher job site / POI claim | identity | no profession system | identity absent |
| Fletcher trades/restock | arrows/bows/crossbows | no trading, no bow/arrow items | downstream |
| Village fletcher-house generation | common | no structures | source absent |
| Lava-catch, no fire spread | split rule | 0/0, no lava bit | shared fire gap |
| Instrument bass | yes | no `instrument` field | shared |

## 4. Plan (dependency-ordered)

1. **XS visual + data pass** (parent wave or next): copy
   Faithful `fletching_table_front` into both packs, allocate
   one tile, east/west faces → front, north/south → side;
   recipe `{flint ×2, PLANKS any-of ×4, needs_table: true}`;
   item row → `fuel_block(..., 300)`; pin tests for row, tile
   faces, recipe resolution, and right-click no-op once the use
   seam exists.
2. **Villager profession system** (shared, not this block's
   wave): profession field on the villager entity, POI/job-site
   registry keyed by block position with claim/release on
   edit (needs the immediate neighbour-update/edit seam so
   breaking a claimed table unassigns same-tick), work-hours
   schedule (needs day-time in behaviour, same gap as creaking
   heart), pathfinding-to-block. Fletching table is one row in
   a job-site descriptor table (composter→farmer, loom→
   shepherd, smithing→toolsmith, cartography→cartographer,
   etc.) — never per-block claiming code.
3. **Trading**: trade tables per profession/level, emerald
   economy, restock at job site, trade-locking profession.
   Fletcher's outputs (arrow, bow, crossbow, tipped arrow)
   additionally need the projectile/weapon items that target/
   observer analyses already record as absent.
4. **Village generation** with the structures system;
   fletcher house places the table as a POI.
5. **Fire split** when the fire engine lands: ignite/burn 0,
   lava-catch true, pinned against Bedrock flammability.

## 5. Owner questions

- `--` criteria: recommended after step 1 (row + faces +
  recipe + fuel) **plus** job-site claiming, since claiming is
  the identity; trades/village can trail. If `--` is granted at
  "cube + recipe" for workstations generally, this block is
  the cheapest one to earn it — but say so explicitly, because
  the same call would sweep in loom/cartography/smithing.
- Does the villager profession system jump the queue with the
  other workstation rows landing now, or do the tables sit as
  decoration until structures/trading exist?

Uncertainties flagged `[verify]` inline (mining tick table,
instrument, POI claim radius/schedule) — none invented.
