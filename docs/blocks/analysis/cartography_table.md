# cartography_table — deep analysis

## 1. Minecraft spec (Java)

Sources: local minecraft-data dump 26.1 (block 842) and 1.21.11
(block 840), identical rows; Minecraft Wiki behaviour. Uncertain
values flagged `[verify]`, never guessed.

### Static row

| Property | Minecraft |
|---|---|
| States | 1 (no properties; no facing) |
| Hardness / blast | 2.5 / 2.5 |
| Tool | axe fastest (`mineable/axe`), **no harvest gate** — drops itself by hand |
| Opacity / emission | opaque, `filterLight` 15, emission 0 |
| Collision / outline | full cube |
| Map colour | 13 WOOD `[verify]` (wooden workstation family) |
| Sound | wood |
| Flammability | ignite 5 / burn 20 `[verify]` (planks-family workstation) |
| Fuel | not fuel (workstations do not burn in a furnace) `[verify]` |
| Push reaction | normal (piston-movable) |
| Item | stack 64, self-drop always |
| Redstone | opaque conductor by the generic rule; no signal, no comparator output |
| Instrument | bass `[verify]` |

### Identity: the map workstation

The block is a GUI machine for editing **filled maps**. Right-click
opens a two-input screen (map slot + material slot) with a result
preview; taking the result consumes both inputs. Exactly three
operations exist in Java:

1. **Zoom out** — filled map + 1 paper → same map at scale+1.
   Scales 0–4 cover 128/256/512/1024/2048 blocks. Zooming creates
   a **new map id** (the copy desyncs from clones), recentres on
   the old centre snapped to the new grid, and **wipes** the drawn
   pixels — the area must be re-explored. At scale 4, or on a
   locked map, no result. (Crafting-grid alternative costs 8 paper;
   the table's discount to 1 is its economic point.)
2. **Clone** — filled map + empty map → 2 filled maps sharing the
   **same map id**: fully linked, every copy updates as any holder
   explores, including banner markers. Cloning a locked map yields
   locked copies.
3. **Lock** — filled map + glass pane (plain only, stained panes
   refuse) → locked map: pixels frozen forever, cannot be zoomed,
   further locking/cloning rules above. Locking is irreversible.

Negatives pinned (Java vs Bedrock traps): Java has **no** empty-map
creation at the table (Bedrock: paper → empty map, paper + compass
→ locator map, compass adds marker) — do not clone. Empty maps
cannot be zoomed/cloned/locked; only filled maps enter slot 1.
Explorer/treasure maps are filled maps with decoration data; their
zoom/clone/lock eligibility follows the filled-map rules
`[verify current version]`.

### The map system underneath (the real dependency)

A filled map is per-stack payload: map id referencing world-level
map data (centre, scale, dimension, 128×128 colour pixels, locked
flag, banner/frame decorations, tracking position). Rendering the
held map, updating pixels from terrain map-colours as the holder
moves, player marker rotation, offhand display, item-frame
placement with green frame marker, banner markers (use map on a
placed, optionally named banner — Java only), and save persistence
of map data are all part of the identity chain. The table itself
stores nothing: no block entity, contents are not retained when
the GUI closes (inputs return to inventory / drop).

### Recipe and source

2 paper over 4 planks (any `#planks`) → 1, shaped, crafting table
required (2×3 pattern). Also generates in village cartographer
houses. It is the **cartographer villager's job-site block**:
an unemployed villager claims it and becomes a cartographer
(trades: paper/empty maps/explorer maps). Breaking a claimed
table unclaims the profession (if no trades done).

### Model / textures

Full cube, no facing state — orientation is fixed in world space:
top texture, oak-planks bottom, and **three distinct side
textures** (`side1`, `side2`, `side3`) assigned per horizontal
direction `[verify exact direction assignment against Mojang
model]`. Faithful provides all four tiles in both packs.

## 2. ZaCraftntion today

Row landed concurrently with this analysis (audited, not claimed):
state **868**, tiles **400–401**.

- `crates/zc-registry/src/builtin.rs`: `opaque_cube("zc:cartography_table", 2.5, ToolTag::Axe)`;
  props arm blast 2.5, map 13, `SoundGroup::Wood`. No harvest gate
  — correct. **Flammability missing**: crafting table arm sets
  ignite 5 / burn 20, this arm does not.
- `crates/zc-meshing/src/tiles.rs`: top tile 400, side1 tile 401 on
  **all four** sides, oak planks bottom. Faithful `side2`/`side3`
  exist in both source packs but were not copied in — two faces
  (or three) show the wrong drawer/compass art.
- `crates/zc-items/src/lib.rs`: block item stack 64, self-drop via
  schema. Paper item exists; **no recipe** for the table (2 paper +
  4 planks unresolvable as a shaped pattern today; ingredient-count
  approximation is an owner question, as with creaking heart).
- No map items at all: no `empty_map`, `filled_map`, compass, or
  glass pane item/block; no per-stack payload in `ItemStack`
  (banner/shulker wall), no world map-data store, no save section
  for it.
- No use-on-block seam: `crates/zc-sim/src/interaction.rs`
  `try_place` still hard-codes lever toggle; right-clicking the
  table places a block against it instead of opening a GUI.
- `zc-ui` screens are None/Pause/Inventory/Settings/Death/Help —
  no container/workstation screen, no slot-drag model.
- Villager is a placeholder wander/flee body
  (`crates/zc-entities/src/types.rs`, trading deferred): no
  professions, job-site claiming, or trades.

Net: correct inert cube; identity (map editing) entirely absent,
and it sits behind the largest item-data system in the game.

## 3. Gap table

| # | Gap | Severity |
|---|---|---|
| 1 | No map system: empty/filled map items, per-stack map id, world map-data store, pixel updates, held-map render, save | identity |
| 2 | No use-on-block seam → GUI never opens | identity |
| 3 | No workstation GUI (2 inputs + preview, consume-on-take) in zc-ui | identity |
| 4 | Zoom/clone/lock operations unimplementable without 1–3 | identity |
| 5 | Recipe absent (paper + planks exist; shaped crafting doesn't) | survival source |
| 6 | side2/side3 tiles missing; side1 on all sides | visual |
| 7 | Flammability 5/20 missing from props arm | data XS |
| 8 | Cartographer job site: professions/trades absent | consumer |
| 9 | Glass pane, compass, banner, item frame absent (lock/marker chain) | consumer |
| 10 | Instrument field absent (shared) | shared |

## 4. Plan (dependency-ordered)

1. **XS data pass** (now): copy Faithful `side2`/`side3` into both
   packs, assign per-direction in `tile_for_face` after verifying
   Mojang's assignment; add ignite/burn to the props arm; pin
   tests (2.5/2.5, axe-no-gate, self-drop, tile assignment).
   Recipe via ingredient-count only if owner approves the
   approximation class; otherwise wait for shaped crafting.
2. **Per-stack payload + map data store**: `ItemStack` payload
   variant for map id; world-level map registry (centre/scale/
   dimension/pixels/locked/decorations) in save v2. This is the
   same wall as banner layers and shulker contents — design once.
3. **Map items + rendering**: empty map (8 paper + compass),
   compass item + recipe, use-to-activate, pixel update from
   block map-colours within radius, held/offhand map render,
   player marker. Acceptance: walk a 128×128 area at scale 0 and
   diff pixels against expected map-colour grid.
4. **Use-on-block seam + workstation GUI**: shared with
   loom/smithing/grindstone/fletching (fletching has no GUI in
   Java — negative pinned for its own analysis); sneak-bypass
   placement; close returns inputs.
5. **Table operations**: zoom (new id, wipe, recentre, scale cap,
   locked refusal), clone (same id, count 2), lock (glass pane
   only). Acceptance tests per operation incl. Bedrock negatives
   (paper alone / compass in slot 2 → no result in Java rules).
6. **Consumers**: glass pane block, banner markers, item-frame
   maps, cartographer profession + job-site claiming + trades,
   village generation.

## 5. Owner questions

- `--` criteria: recommended held until zoom/clone/lock work
  end-to-end on real maps; the cube row alone is not parity.
- Map system priority vs other per-stack payload consumers
  (banner, shulker, enchantments): one payload design serves all;
  which lands first is a scheduling call.
- Recipe approximation (ingredient-count) vs waiting for shaped
  crafting grid — same open question as other shaped recipes.
