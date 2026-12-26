# oak_trapdoor (trapdoor family) — deep analysis and exact-parity plan

Status: studied; absent entirely (no states, item, tiles, or behavior in
`crates/` — `grep trapdoor` over all `.rs` files returns nothing; only
the BLOCK-LIST entries). Java Edition is the target.
Sources: PrismarineJS minecraft-data 26.1 `blocks.json`/`items.json`/
`recipes.json` (local `~/workspace/minecraft-data-ref/`, read directly),
Minecraft Wiki "Trapdoor" (read 2026-12-26), Faithful sparse clones
`f32`/`f64` (tiles verified on disk), and the current ZaCraftntion code
cited inline. No state/tile/item ids are claimed — allocation is the
parent's serialised job; this file states counts only (**64 states**,
**1 item**, **1 tile** for oak; the full 26.1 family is 21 trapdoors
× 64 = 1,344 states, §1.1).

## 0. Verdict in one paragraph

An oak trapdoor is a horizontal, truncated door: a 3/16-thick panel in
one cell that flips between a horizontal slab-like pose (closed, at the
top or bottom of the cell) and a vertical pose flat against its hinge
side (open). It is much cheaper than a door — one cell, no partner
half, no support requirement — but it still needs four systems we do
not have: (1) **state-derived panel geometry shared by meshing,
collision, and raycast** (today `zc-meshing::non_full_extents` and
`zc-physics::non_full_shape` are two hand-duplicated tables with a
centred 8/16 fallback, so a naive `NonFull` trapdoor renders, collides,
and targets as a floating centred cube — the lever/candle fake class);
(2) **placement context** — `facing`/`half` derive from the clicked
face, the fractional hit height, and player yaw, none of which
`zc-sim::try_place` consumes today (it hard-codes orientation arms for
command blocks, pistons, logs, leaves only); (3) a **use-on-block
toggle** with sneak bypass (`try_place` special-cases exactly one
toggle, the lever, and is sneak-blind); and (4) an **immediate
redstone consumer** where `open` and `powered` are separate bits with
edge semantics — a hand-closed powered trapdoor stays closed until the
signal cycles — while `zc-behavior::neighbor_changed` is schedule-only
(delay ≥ 1 tick, observably wrong for pulses). Recommended landing:
family descriptor + 64 states + shared panel geometry first (this is
the same geometry seam stairs/doors/fence gates need, and trapdoor is
its simplest customer), then placement, then toggle, then the
immediate-update redstone arm shared with door/note block/sponge. Do
not land an inert closed cube/slab first: it would teach inventory,
placement, and save code the wrong shape and the wrong item.

## 1. Minecraft spec

### 1.1 Identity, family, states

26.1 has **21 trapdoors**: 12 wooden (oak, spruce, birch, jungle,
acacia, cherry, dark oak, pale oak, mangrove, bamboo, crimson,
warped), iron, and 8 copper (4 oxidation stages × waxed/unwaxed) —
dump-verified, every one with the same five properties (oak = block
316, states 7114–7177, default 7129):

| Property | Values | Meaning |
|---|---|---|
| `facing` | north/south/west/east | direction the panel swings open; the hinge is on the **opposite** side of the cell |
| `half` | bottom/top | which end of the cell the closed panel occupies; bottom-half opens upward, top-half opens downward |
| `open` | false/true | panel currently vertical (open) vs horizontal (closed); may differ from `powered` |
| `powered` | false/true | redstone signal currently received; may differ from `open` |
| `waterlogged` | false/true | water source shares the cell |

4 × 2 × 2 × 2 × 2 = **64 states per trapdoor**. Default state:
facing=north, half=bottom, open=false, powered=false,
waterlogged=false. Unlike doors, trapdoors **are waterloggable** in
Java. Poplar trapdoor exists in the Faithful clones (and 26.3
snapshots) but is not in the 26.1 dump — do not allocate it until its
data is pulled (same rule as poplar door).

Family differences (dump-verified):

| Member | Hardness/blast | Tool | Hand toggle |
|---|---|---|---|
| 12 wooden (incl. oak) | 3.0 / 3.0 | axe-fastest, no harvest gate | yes |
| iron | 5.0 / 5.0 | pickaxe, harvest gate (stone tier+) | **no — redstone only** |
| 8 copper | 3.0 / 6.0 | pickaxe, gate `incorrect_for_wooden_tool` (stone tier+) | yes |

Copper members additionally oxidize/wax like the copper cube family
(deferred oxidation engine, Marwan 2026-12-26: registration first).

### 1.2 Static properties (oak)

| Property | Value | Source |
|---|---|---|
| Hardness / blast resistance | 3.0 / 3.0 | dump |
| Tool | axe-effective (`mineable/axe`); hand harvests and drops it — no harvest gate | dump + Wiki |
| Transparent / light | transparent, `filterLight` 0, emission 0 — full light passes open or closed | dump |
| Shape | panel 3/16 (0.1875) thick, full 1×1 footprint closed; vertical 3/16 panel against hinge side open; rest of cell walk-through and breathable underwater (if not waterlogged) | Wiki |
| Map colour | 13 WOOD [verify against Mojang data before coding] | family pattern |
| Sound | wood sound type break/place/step; dedicated trapdoor open/close events, audible to 16 blocks | Wiki |
| Flammable | does **not** burn by any method, but lava next to a wooden trapdoor can create fire as if it were flammable — a `catches_from_lava`-style split, not plain flammability [verify ignite/burn odds encoding] | Wiki |
| Piston | push reaction **Normal**: trapdoors can be moved by pistons (unlike doors, which are Destroy) | Wiki |
| Fuel | wooden trapdoors smelt 1.5 items = 300 ticks [verify]; crimson/warped/iron/copper are not fuel | Wiki pattern |
| Item | stack 64, one item per type (oak item 802 in dump) | dump |
| Block entity | none | — |
| Support | **none required** — attachment block can be removed after placement; floats freely | Wiki |
| Spawn surface | false; closed panel is a solid surface other blocks can be placed on/under (lanterns above a top-half, below a bottom-half); open panel is non-placeable-against | Wiki |
| Comparator / instrument | no comparator signal; note-block instrument [verify — wood material suggests bass] | — |

Mining arithmetic with our formula: hand = ceil(3.0×30/1) = 90 ticks;
wooden axe (speed 2) = 45; iron axe (6) = 15; diamond axe (8) = 12.

Geometry, exact (local cell coords, hinge side = opposite `facing`):

- Closed, half=bottom: `[0,1] × [0, 3/16] × [0,1]`.
- Closed, half=top: `[0,1] × [13/16, 1] × [0,1]`.
- Open (either half): full-height vertical panel 3/16 thick against
  the hinge side, e.g. facing=north ⇒ hinge south ⇒
  `[0,1] × [0,1] × [13/16, 1]` (z south-positive). `half` then only
  affects which way it swings back and texture orientation.

### 1.3 Obtaining

- Crafting: **6 oak planks** in a 3-wide × 2-tall shaped pattern →
  **2 oak trapdoors**, crafting table required (dump `recipes.json`:
  item 802 ← `[[36,36,36],[36,36,36]]` ×2, 36 = oak planks).
  Species-exact: mixed planks do not craft; do **not** wire the
  `PLANKS` any-of group here. Our recipe model expresses this as
  oak_planks ×6 → oak_trapdoor ×2, `needs_table: true`; shaped-pattern
  exactness is unrepresentable until the crafting grid exists (same
  recorded deviation as doors/other shaped recipes).
- Generation: villages, strongholds, shipwrecks, etc. [verify per
  structure]. No structures exist yet; record only.
- Loot: breaking drops itself (any tool/hand for oak). Explosion
  drop-decay applies as a normal block [verify].

### 1.4 Placement

Placement is context-derived; the item has no fixed default pose:

- Click a **side face**: the trapdoor goes in the adjacent cell,
  hinge against the clicked block, `facing` = outward normal of the
  clicked face (click the north face ⇒ hinge on the south side of the
  new cell, facing=north). `half` comes from the fractional height of
  the click on that face: upper part ⇒ half=top (opens downward),
  lower part ⇒ half=bottom (opens upward). Side of a single slab is a
  legal attachment.
- Click a **top face**: half=bottom, `facing` = player's horizontal
  facing direction (hinge nearest the player).
- Click a **bottom face**: half=top, `facing` = player's horizontal
  facing direction.
- No support check afterwards: removing the attachment block leaves
  the trapdoor floating (unlike rails/torches — no pop rule).
- Placing into water source ⇒ waterlogged=true; into flowing water
  displaces it [verify]. Initial `powered`/`open` reflect redstone
  already present at the position [verify exact placement-time
  evaluation — Java evaluates neighbour signal on placement].

Our raycast already returns `hit_point` (fractional) and `face`
(`crates/zc-physics/src/raycast.rs`), so the inputs exist; `try_place`
just never reads the fraction or player yaw for orientation (logs use
`hit.face` only). The player-overlap refusal in `try_place` also needs
the real panel AABB: a closed bottom-half trapdoor at feet level is
legal to place while standing in the cell above it, etc.

### 1.5 Interaction and redstone

- Right-click (use) toggles `open` for wooden/copper; iron ignores
  hand use. Sneaking while holding a block places against it instead
  (general sneak-bypass rule). Toggling is instant, no animation
  state; the panel teleports between poses and does not push entities
  it sweeps through. Entities may be inside the cell when it flips.
- Redstone: activated by adjacent power components or powered blocks
  on **any** side including above/below, repeater/comparator facing
  it, and dust only if pointing at it (or a cross; a dot or
  away-pointing dust does not activate). On signal rising edge:
  `powered=true, open=true`; on falling edge: `powered=false,
  open=false`. Each change lands within one game tick — immediate
  neighbour-update, not scheduled.
- **Edge semantics (the trap):** `open` and `powered` are independent.
  A powered wooden trapdoor closed by hand stays closed; it does not
  reopen until the signal falls and rises again. Conversely a
  hand-opened unpowered trapdoor stays open. Any implementation that
  derives `open := powered` every tick is observably wrong.
- Closing a trapdoor one block above the ground over a standing
  player forces crawl pose until ≥1.5 blocks headroom (swimming-pose
  system; we have no crawl — record as deferred consumer).
- Mobs pathfind as if all trapdoors were closed (fall through open
  ones) — mob-trap identity; our zombie AI has no pathfinding graph
  yet, record only.

### 1.6 Water, fluids, climbing, misc consumers

- Blocks flowing water/lava when closed *and* open (panel is solid to
  flow); waterlogged trapdoor is a water source emitting to all sides
  except the top and the side blocked by the panel itself (Java).
  Our fluid engine has no waterlogged states at all yet — shared
  append-only allocation decision (64 with waterlogged vs 32 without;
  64 recommended, underwater hatches are core use).
- **Climbable** (Java): an open trapdoor directly above a ladder,
  facing the same direction as the ladder, is climbable like a ladder
  segment; two stacked trapdoors between ladders break the climb.
  Ladder itself is absent and there is no climbable movement in
  `zc-physics`/`zc-sim` — joint deferred system, but the predicate
  (open + ladder below + same facing) must be pinned now so the
  descriptor carries it.
- Switchable barrier for boats/minecarts/items (closed panel stops
  them, open lets them drop/pass) — falls out of real panel collision
  once entities use it; no boats/minecarts yet.
- Villagers etc. do not open trapdoors [verify]; only players and
  redstone (and copper-golem interactions for copper [verify]).

## 2. Current ZaCraftntion behaviour

- **Absent**: no states in `zc-registry` builtin table, no item row in
  `zc-items`, no tiles in either Faithful pack directory, no recipe,
  no behaviour. `docs/blocks/BLOCK-LIST.md` lists all 21 unmarked.
- **Shape system**: `BlockShape` (`crates/zc-registry/src/lib.rs`) has
  Empty/FullCube/SlabBottom/SlabTop/NonFull/Cross. `NonFull` geometry
  lives in two duplicated match tables —
  `zc-meshing::non_full_extents` and `zc-physics::non_full_shape` —
  keyed by state id with a centred 8/16 fallback. Neither can express
  "extents are a function of facing/half/open" without 64-arm matches
  duplicated in two crates (carpet already hard-codes the id range
  776–791 in both). This is the exact drift hazard the door analysis
  flagged; trapdoor + door + fence gate should share one
  descriptor-driven panel-geometry function owned by `zc-registry`
  (meshing and physics both already depend on registry).
- **Meshing UVs**: NonFull boxes stretch the full tile over each face.
  A trapdoor panel needs the single Faithful tile on the broad faces
  (rotated by facing/half/open — mesher UV rotation does not exist
  yet) and cropped edge strips on the 3/16 sides. Stretched edges are
  the known inset-box defect (lever/torch/lantern); acceptable only as
  a named interim, not parity.
- **Placement**: `zc-sim::try_place` orients command blocks/pistons by
  look, logs by clicked face, leaves persistent; everything else
  places the hotbar state verbatim. No fractional-hit or yaw arm, no
  sneak bypass (sneak exists in `InputFrame`/movement only).
- **Use toggle**: only the lever, hard-coded before hotbar validation.
  No general use-on-block seam; trapdoor would be the second
  hard-coded toggle unless the seam is built (door, fence gate,
  button, note block, candle all queue behind it).
- **Redstone**: `zc-behavior` redstone v1 computes power with delay-1
  scheduling; `neighbor_changed` never applies edits directly.
  `source_powers_direction` is boolean 15-or-nothing — sufficient for
  trapdoor input (any signal > 0) but the consumer arm, the
  dust-pointing rule, and immediate application are all missing.
  Dust connection geometry itself is a thin box without connection
  states, so "dust points at trapdoor" is currently inexpressible.
- **Tiles**: `oak_trapdoor.png` verified in both Faithful clones
  (32×32 / 64×64, single frame, no `.mcmeta` — not animated), plus
  all 20 other family tiles. Not yet copied into
  `crates/zc-render/assets/packs/faithful-{32,64}x/tiles/`. One tile
  per type; waxed copper reuses the unwaxed tile (zero-new-tile
  pattern).
- **Items/recipes**: oak planks item + `PLANKS` group exist;
  species-exact recipe is expressible in the current `Recipe` model.
  Fuel table is item-side (`fuel_block`); trapdoor fuel row would be
  added there.

## 3. Gap table

| Aspect | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/item/tile/recipe | 64 / 1 / 1 / 6 planks→2 | absent | blocker |
| Panel geometry | 3/16, pose from facing/half/open, shared mesh+collision+target | duplicated NonFull tables, centred fallback | blocker (shared seam) |
| Placement context | clicked face + hit fraction + yaw | verbatim hotbar state | blocker |
| Hand toggle + sneak bypass | wooden/copper yes, iron no | lever-only hard-code, sneak-blind | blocker (shared seam) |
| Redstone consumer | immediate, edge semantics, open≠powered | schedule-only, no consumer arm | blocker (shared seam) |
| Waterlogging | source in cell, blocked-side emission | no waterlogged states anywhere | shared decision |
| Climbable over ladder | open + same-facing ladder below | no ladder, no climbing | deferred joint system |
| Crawl forcing | close over player ⇒ crawl | no crawl pose | deferred |
| Mob pathfinding | treats as closed | no path graph | deferred |
| UV rotation / edge crop | tile rotates with pose, 3/16 edges cropped | stretch full tile | visual, named interim |
| Sounds | dedicated open/close, 16-block radius | no audio engine | deferred |
| Flammability split | doesn't burn, lava ignites neighbours | single ignite/burn pair, no fire engine | deferred |

## 4. Plan (dependency order)

1. **Panel geometry seam** (`zc-registry`): descriptor-driven
   `panel_extents(facing, half, open)` (and door/fence-gate variants)
   consumed by `zc-meshing` and `zc-physics`; delete the duplicated
   fallback for panel blocks. Pin tests: all 16 facing×half×open
   poses exact to 3/16; mesh extents == collision extents == targeting
   extents for every state.
2. **Family descriptor + states** (`zc-registry` builtin): 21 types ×
   64 states (waterlogged included — owner decision §5), props per
   §1.2 (hardness/blast/tool/gate per §1.1 table, filterLight 0,
   push Normal, spawn_surface false), state encode/decode helpers
   `trapdoor_props(state) -> (type, facing, half, open, powered,
   waterlogged)` mirroring `leaves_props`/`log_family`. Tiles: copy
   17 Faithful tiles (12 wood + iron + 4 copper; waxed reuse) into
   both packs.
3. **Item + recipe + fuel** (`zc-items`): block item per type,
   species-exact 6 planks → 2 trapdoors `needs_table`, fuel 300 for
   overworld wooden [verify], guard test every trapdoor item/recipe
   key resolves (the wave-23 item-row lesson).
4. **Placement arm** (`zc-sim::try_place`): clicked-face/hit-fraction/
   yaw rules §1.4, waterlogged if replacing water source, overlap
   check against real panel AABB. Pin tests: side click upper/lower,
   top click, bottom click, four yaws.
5. **Use-on-block seam** (`zc-sim`): generalise the lever hard-code —
   targeted block gets first refusal on right-click, sneak bypasses
   to placement. Trapdoor arm toggles `open` (not iron). This seam is
   shared with door/fence gate/button/candle; build once.
6. **Immediate redstone consumer** (`zc-behavior`): neighbour-update
   application seam (shared with door/note block/sponge/lamp);
   trapdoor arm sets `powered` from any-side signal and `open` only
   on powered edges. Pin tests: hand-close while powered stays
   closed until signal cycles; dust dot does not activate, pointing
   dust does (needs dust connection states — may land as named
   deferral); above/below power works.
7. **Waterlogged fluid behaviour** (`zc-behavior` fluid): source
   emission except top + panel-blocked side; flow blocked by panel
   both poses. Lands with the general waterlogging convention, not
   trapdoor-only.
8. **Deferred consumers**, recorded not faked: climbable-over-ladder
   (with ladder + climb movement), crawl forcing, mob pathfinding
   closed-assumption, open/close sounds, lava-ignition split,
   copper oxidation/wax/scrape, structure generation.

`--` held until steps 1–6 land with pin tests (geometry poses,
placement matrix, toggle incl. iron refusal + sneak bypass, redstone
edge semantics). Waterlogging (7) and climbable (8) are named
deferrals for the owner call in §5.

## 5. Owner questions

1. **Waterlogged allocation**: allocate all 64 states now (waterlogged
   inert until the fluid convention lands) or 32 and append later?
   Append-only ids make 64-now cheaper; same question as
   slab/stairs/door families — one convention for all.
2. **Family wave vs oak-first**: land all 21 types in one descriptor
   wave (1,344 states, iron/copper gate differences included) or oak
   only as the geometry-seam proving case, family after? Descriptor
   cost is nearly identical; registry growth is the real price.
3. **`--` criteria**: is hand-toggle + redstone + geometry enough for
   `--` with waterlogging/climbable/crawl as named deferrals, or held
   until waterlogging lands (underwater hatch is a headline use)?
4. **Interim visuals**: accept stretched-tile panel edges until mesher
   UV rotation/cropping lands, or hold the family for the multi-box
   model system? (Same call as lever/lantern interim.)
