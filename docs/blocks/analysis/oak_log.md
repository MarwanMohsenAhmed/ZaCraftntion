# oak_log — deep analysis and parity plan

Wave 2 basics. Sources: minecraft-data Java 26.1 `blocks.json`/`items.json`
(structured values), Minecraft Wiki `Log` / `Stripped Log` / `Wood`
(semantics), ZaCraftntion code as of `7dbbb43`. Main agent is concurrently
building items/mining/Phase-0 schema — interactions flagged inline.

## 1. Minecraft spec (exact)

### 1.1 Identity and states

`minecraft:oak_log`, one block, **3 states**: `axis ∈ {x, y, z}`
(minecraft-data: block id 49, states 136–138, default `axis=y`).
It is a *rotated pillar* block: end-grain texture on the two faces
perpendicular to `axis`, bark on the other four. Axis is the only state;
there is no facing/rotation beyond it (a sideways log placed facing north
is identical to one placed facing south — end texture is not rotated 180°).

Family (same property row, separate blocks, each also `axis` ×3):

| Block | States | Difference |
|---|---|---|
| `oak_log` | 3 | bark sides, end-grain caps |
| `stripped_oak_log` | 3 | stripped grain sides, ring caps; obtained only by axe-stripping a placed log (or creative/loot) |
| `oak_wood` | 3 | bark on **all six** faces; crafted 4 logs (2×2) → 3 wood |
| `stripped_oak_wood` | 3 | stripped grain on all six faces; crafted 4 stripped logs → 3, or axe-strip oak_wood |

All four share: hardness **2.0**, blast resistance **2.0**, `mineable/axe`,
opacity 15 (filterLight 15), emission 0, full cube collision/selection,
stack 64, drops itself with **any** tool including bare hand (no tier
requirement, no Fortune effect), tags `logs`, `logs_that_burn`, `oak_logs`.

### 1.2 Placement (axis from clicked face)

Axis is chosen by the **face clicked**, not by player look direction:

- Click top/bottom face → `axis=y` (standing trunk).
- Click north/south face → `axis=z` (lying north–south).
- Click east/west face → `axis=x` (lying east–west).

Same rule for stripped log and both wood blocks. Item form is one item
(`oak_log` item); state is decided at placement. Breaking any axis drops
the same item.

### 1.3 Mining

Hardness 2.0, axe is the effective tool, no minimum tier, always drops
itself. Breaking times (JE, seconds): hand **3.0**, wooden axe **1.5**,
stone **0.75**, copper **0.6**, iron **0.5**, golden **0.25**, diamond
**0.4**, netherite **0.35**. (Standard formula: hardness×1.5/tool-speed
with correct tool, ×5 by hand… i.e. 30/15/7.5… ticks ×2 — values above are
Wiki table.) Silk Touch/Fortune: no effect (drop is already itself).
Explosion: blast resistance 2.0; destroyed log drops itself with
probability 1/explosion-power in JE (TNT power 4 → 25%) unless
`blockExplosionDropDecay` gamerule off.

### 1.4 Axe stripping (tool-use-on-block)

Right-click (use) a placed log **with any axe** → becomes
`stripped_oak_log`, **same axis**, irreversible, costs **1 axe durability**,
plays strip sound, no item drop. Same for oak_wood → stripped_oak_wood.
Stripped blocks cannot be re-barked; crafting stripped log → 4 planks
works exactly like unstripped. Sneaking does not prevent stripping in JE
(use-on-block wins over placement when holding an axe and targeting a
log; placing a block against a log while holding an axe strips instead —
players must switch items or click another face... precisely: axe-use on
log takes priority over block placement from that hand).

### 1.5 Fire

Flammable: **encouragement 5, flammability 5** (Wiki "Flammable: Yes (5)";
fire-spread table: logs 5/5, vs planks 5/20, leaves 30/60). Burns away
when fire spreads onto it (subject to `doFireTick`). JE quirk: logs do
**not** catch fire directly from lava (Wiki: "Catches fire from lava:
JE No, BE Yes") — lava ignites air blocks beside it, and that fire then
spreads by the normal rules. Lightning/flint-and-steel/fire charge ignite
normally. Stripped/wood variants identical 5/5. (Nether stems are the
non-flammable exception — not oak.)

### 1.6 Fuel / smelting / crafting (item-economy facts)

- Furnace fuel: **300 ticks (15 s) = 1.5 items** per log (all four variants).
- Smelting any variant → **1 charcoal** (charcoal = 1600 ticks fuel).
- Crafting: 1 log (any variant incl. stripped/wood) → **4 oak planks**,
  shapeless, any grid. 4 oak_log 2×2 → 3 oak_wood; 4 stripped → 3
  stripped_wood. Ingredient in campfire (3 logs), smoker (4 logs), etc.
  via `#logs` tag.

### 1.7 Map color, sound, instrument, piston, redstone

- Map color is **axis-dependent** (rotated-pillar rule): oak_log
  `axis=y` → **13 WOOD**; `axis=x/z` → **34 PODZOL** (bark color).
  Stripped oak log → 13 WOOD all axes. Oak wood → 34 PODZOL all axes.
  Stripped oak wood → 13 WOOD.
- Sound group `wood` (break/place/step/hit/fall). Note-block instrument:
  **bass**. Friction default 0.6. Push reaction **NORMAL** (piston
  pushes/pulls, sticky pull works). Solid opaque conductor for redstone
  (strong/weak power semantics of any opaque cube). Suffocates entities
  whose head is inside. Mobs can spawn on top. Supports blocks needing
  solid top/full cube; **leaves**: any `#logs` block is a decay anchor —
  adjacent leaves get `distance=1`, distance propagates to 7, leaves at
  distance 7 decay on random tick (see oak_leaves report); axis/species
  irrelevant, stripped/wood also anchor.
- Generation: oak trees (trunk axis=y), villages (beams axis x/z, stripped
  in plains villages), swamp huts, mineshafts (supports), etc.

## 2. ZaCraftntion today

- **Registry**: one state, `OAK_LOG = 8`, `opaque_cube("zc:oak_log", 2.0,
  ToolTag::Axe)` (`zc-registry/src/builtin.rs:369`). Hardness/tool/opacity/
  emission/collision already at Minecraft values. No axis states, no
  stripped/wood blocks, no blast/flammability/map-color/sound fields
  (Phase-0 schema in flight).
- **Terrain**: oak trunks placed axis-y implicitly (`zc-terrain/src/
  features.rs:673-689`, vertical column + branches? trunk only column);
  visually correct because the single state renders end-grain up/down.
- **Meshing**: `tile_for_face(OAK_LOG, dir)` hardcodes Up/Down →
  `OAK_LOG_END` (tile 9), horizontals → `OAK_LOG_SIDE` (tile 10)
  (`zc-meshing/src/tiles.rs:109-111`). No per-axis logic, no UV rotation.
- **Placement**: `zc-sim/src/interaction.rs::try_place` already has the
  orientation-rewrite precedent (command blocks and pistons re-oriented by
  look direction, lines 90–110) and the use-on-block precedent (lever
  toggle before placement, lines 73–88). Logs get neither: placed log is
  always the y-state. `hit.face` is available in `try_place` — the exact
  input Minecraft's rule needs.
- **Behavior**: no fire engine at all (no `fire`/`flammab` anywhere in
  zc-behavior/zc-registry), no leaf decay (leaves are 1 state, no
  distance), TNT blast uses hardness proxy (log hardness 2 < 50 →
  destroyed in radius; profile wrong, shared Phase-0 gap).
- **Items/mining**: creative instant-break, hotbar holds block states
  directly (`player.selected_block()`); axe item, durability, drops,
  crafting, furnace — all absent, **being built concurrently** by main
  agent. Stripping and fuel/charcoal/planks recipes land on that system.
- **Textures**: Faithful 32x+64x packs already assign `oak_log_end`
  (from `oak_log_top.png`) and `oak_log_side` (from `oak_log.png`).
  Faithful source also has `stripped_oak_log.png` +
  `stripped_oak_log_top.png` in both resolutions — not yet in our packs.
  Oak wood needs no new texture (bark tile all faces); stripped wood
  reuses stripped side tile all faces.

## 3. Gap table

| Property / behavior | Minecraft | Ours | Severity |
|---|---|---|---|
| States | axis x/y/z (×4 family blocks = 12 states) | 1 state | **High** (beams impossible) |
| Placement axis from clicked face | yes | always y | High (same fix) |
| Stripped log/wood | axe-use conversion, axis kept | absent | High (needs items) |
| Oak wood / stripped wood | bark/grain all faces, crafted | absent | Medium |
| Hardness 2 / axe / opacity 15 / full cube | — | exact | ✅ |
| Mining times per axe tier, drop self any tool | table §1.3 | creative instant, no drop | High (shared mining system) |
| Blast resistance 2.0 + drop decay 1/power | yes | hardness proxy, no drops | Medium (Phase-0) |
| Flammability 5/5, fire spread, JE lava quirk | yes | no fire engine | Medium (whole engine) |
| Fuel 300t, charcoal smelt, 1→4 planks, 4→3 wood | yes | no items/crafting/furnace | High (shared, in flight) |
| Map color axis-dependent 13/34 | yes | no field | Low (Phase-0 field + per-state value) |
| Sound group wood, instrument bass | yes | no audio | Low (future) |
| Piston push NORMAL, redstone conduction, suffocation | yes | correct via opaque cube (suffocation: check entities) | ✅/Low |
| Leaf-decay anchor (`#logs`) | distance source | leaves have no distance/decay | Medium (oak_leaves report owns) |
| Faithful texture y-log | end+bark | assigned 32+64 | ✅ |
| Faithful texture stripped | side+top exist upstream | not in packs | Low (copy 4 files) |
| Horizontal-log bark grain direction | grain runs along axis (model UV rotation) | would render vertical grain on top/bottom faces of x/z log | Medium (meshing UV rotation) |

## 4. Parity plan

Append-only ids — **coordination warning**: grass_block report already
claimed state 124 (snowy) and tile 41. Allocate from a single ledger by
main agent; below is *relative* order, absolute numbers shift by whatever
lands first.

1. **Registry states** (zc-registry): keep `OAK_LOG=8` meaning
   `axis=y` forever (existing saves/terrain unchanged). Append, in order:
   `oak_log axis=x`, `oak_log axis=z`, `stripped_oak_log axis=y/x/z`,
   `oak_wood axis=y/x/z`, `stripped_oak_wood axis=y/x/z` — 11 new states,
   all `opaque_cube(…, 2.0, Axe)` rows with Phase-0 fields
   (blast 2.0, flammability (5,5), map color per §1.7, sound wood,
   push NORMAL, drops=self, requires_correct_tool=false).
   Helpers mirroring piston/command precedent: `oak_log_state(variant,
   axis)`, `log_variant(state)`, `log_axis(state)`, `stripped_form(state)`.
   Key naming: one key per variant (`zc:oak_log`) with state_props
   `axis` once Phase-0 state_props lands; until then distinct keys
   (`zc:oak_log_x`) are acceptable but create save/import debt — prefer
   waiting for / aligning with the schema work in flight.
2. **Placement** (zc-sim `try_place`, beside piston rewrite): if placed
   item/state is any log variant, axis := axis of `hit.face` normal
   (Up/Down→y, North/South→z, East/West→x). Pure function + unit tests
   for all 6 faces × variants. This is the whole placement change;
   precedent exists, no architecture issue.
3. **Meshing** (zc-meshing `tile_for_face`): end tile on faces
   perpendicular to axis, side tile elsewhere; oak_wood = bark tile all
   faces, stripped_wood = stripped-side tile all faces. **UV rotation**:
   for axis=x/z, the bark texture on the faces parallel to the axis must
   rotate so grain runs along the log (top/bottom faces of a lying log,
   and end-cap orientation). Check current quad UV generation: if UVs are
   fixed unit corners, add a per-face UV transform (rotate 90° for the
   affected faces) in the mesher — small, contained, also needed later
   for other pillar/rotated blocks (basalt, quartz pillar, hay bale).
   New tiles: stripped side + stripped end (2 tiles; atlas 40→42+,
   within 64 cap; coordinate with grass snowy tile claim).
4. **Faithful packs**: copy `stripped_oak_log.png` →
   `tiles/stripped_oak_log_side.png`, `stripped_oak_log_top.png` →
   `tiles/stripped_oak_log_end.png` into faithful-32x and faithful-64x,
   add pack.toml lines. No tint. (Credit/license already in pack.)
5. **Stripping** (zc-sim use-on-block, gated on items engine): in
   `try_place` before placement (lever precedent), if held item is an
   axe (any tier) and target is unstripped log/wood → replace with
   stripped form same axis, consume 1 durability, emit edit (behavior
   wake + relight no-op since opacity unchanged), strip sound when audio
   exists. Interaction flag for items work: needs "held item kind +
   durability damage" API from sim's hand, and use-vs-place priority
   exactly as §1.4 (axe on log strips even if other hand holds blocks —
   single-hand model: axe selected = strip).
6. **Mining/drops** (shared, in flight): row data only — hardness 2,
   axe-effective, no tier gate, drop = own item ×1, explosion drop decay
   1/power. Verify breaking-time table §1.3 falls out of the mining
   formula; add log as a formula test case.
7. **Fire** (future zc-behavior fire engine): schema fields
   flammability (5,5) now so data is ready; engine implements spread +
   JE lava-ignition quirk. Not log-specific; do not build fire for oak
   alone.
8. **Leaf anchor**: when oak_leaves distance/decay lands, anchor predicate
   = "is any log variant" via registry family/tag field — ensure Phase-0
   `family`/tags can express `#logs`; log side needs nothing else.
9. **Terrain**: trunks already y; optional fallen logs (axis x/z) in
   worldgen later — cosmetic, defer.
10. **Tests** (exact assertions):
    - Placement: 6 clicked faces → axis y/y/z/z/x/x for each variant.
    - Meshing: axis=x log: East/West faces end tile, other 4 side tile;
      axis=z: North/South end; oak_wood all bark; stripped_wood all
      stripped-side; UV rotation flag set on top face of axis=x log.
    - Strip: axe-use on axis=z log → stripped axis=z, durability −1;
      non-axe item → placement proceeds; stripped target → no strip.
    - Registry: id 8 still axis=y oak_log; new ids append-only; all 12
      rows hardness 2/blast 2/flammability (5,5).
    - Save round-trip of axis=x log preserves state (palette key).
    - Mining formula: hand 60 ticks, wooden axe 30, iron 10, diamond 8.

## 5. Architecture blockers

- **B1 — No axis/state-variant concept for ordinary blocks (small).**
  Pistons/command blocks solved orientation with ad-hoc id arithmetic;
  logs would be the third copy of that pattern. Recommendation: Phase-0
  `state_props` + generated variant helpers (family = RotatedPillar)
  rather than a third hand-rolled encoding — every wood species (10 logs
  × 4 variants × 3 axes = 120 states) and pillar block reuses it. If
  schema work slips, hand-rolled helpers (§4.1) are acceptable debt with
  a named refactor point. Not a redesign, a generalization.
- **B2 — Tool-use-on-block + items (in flight, the real gate).**
  Stripping, mining times, drops, fuel, recipes all wait on the
  items/mining engine main agent is building. Log-specific needs from
  that API: held-item kind query in sim interaction, durability damage,
  use-before-place priority hook. Flagged so the API doesn't ship
  place-only.
- **B3 — No fire engine.** Flammability data can land in schema now;
  behavior (spread odds, burn-away, JE lava quirk) is a whole engine
  shared by ~200 flammable blocks. Defer engine, don't defer data.
- **B4 — Meshing UV rotation.** Fixed unit UVs cannot render lying-log
  grain correctly. Contained mesher change (per-face UV transform);
  needed by all pillar blocks. Alternative (rotated duplicate tiles in
  atlas) wastes tiles ×species — reject.
- Non-blockers checked: state-id space (u16), atlas capacity (42/64),
  save palette (key-based), lighting (opacity unchanged across variants),
  physics (full cube all axes), behavior deps (no log logic needed there
  until fire/leaves).

## 6. Open questions for owner

1. Ship axis+stripped+wood states now with hand-rolled helpers, or wait
   for Phase-0 `state_props` generalization (B1)? Recommend: align with
   schema work already in flight — logs are its first real customer.
2. Oak wood/stripped wood in this wave or with crafting? States+textures
   are nearly free now; obtaining them needs crafting/stripping anyway.
   Recommend: register states now, obtainability arrives with systems.
3. Fire engine scheduling: data-only now (recommended) vs pull fire
   forward because trees+leaves+logs make it visible early?

## 7. Size estimate

Oak-log-specific: **S–M**. Registry rows + placement rewrite + meshing
tiles/UV rotation + pack copies + tests ≈ half day once id/tile ledger is
settled. Stripping ≈ 1–2 h after items API exists. Everything else
(mining/drops/fuel/recipes/fire/leaf-decay) is shared-system cost already
counted in those programs, not oak_log's.
