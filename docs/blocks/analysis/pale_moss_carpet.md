# pale_moss_carpet — deep analysis

## Headline

Absent entirely (no state, item, tile, or recipe in any crate), and it is
**not a carpet clone and not a moss_carpet clone**: it is a 162-state
wall-climbing connection block — a 1/16 floor layer (`bottom`) plus four
independent side-vine faces (`east/north/south/west` × `none|low|tall`)
that creep onto neighbouring blocks, with a possible second cell above
(`bottom=false`) carrying the tall vines. It is the only carpet with
neighbour-derived state, the only flammable moss carpet, and a customer of
three absent systems at once: connection-state recompute (fence/pane/wall
class), multi-box cutout geometry, and the use-on-block seam (bone meal).
Registering it as one `carpet_def` row would fake parity on every axis
that makes it itself. Allocation: **162 states / 1 item / 3 tiles**.

## Minecraft spec (dump-verified)

Identical shape in 26.1 (block 1161, states 29704–29865, item 264) and
1.21.11 (block 1159, states 29502–29663, item 263):

| Property | Value |
|---|---|
| States | **162** = `bottom` (2) × 4 sides × `none\|low\|tall` (3⁴=81); default `bottom=true`, all sides `none`; not waterloggable in Java |
| Hardness / blast | 0.1 / 0.1 |
| Tool | hoe fastest (`mineable/hoe`), **no harvest gate** — hand/any tool drops it |
| Drop | itself **only when `bottom=true`**; the `bottom=false` upper cell drops nothing (Wiki block-state table) |
| Stack | 64 |
| Emission / filterLight | 0 / 0 (transparent; unlike `pale_moss_block` filterLight 15) |
| Map colour | **22 COLOR_LIGHT_GRAY** (Wiki) — not pale_moss_block's 8, not wool |
| Sound | `moss_carpet` sound type (Wiki) — no such `SoundGroup` here; grass is the interim |
| Flammable / lava ignition | **Yes / Yes** (since 1.21.4) — the inverse of `moss_carpet` (No/No); ignite/burn odds [verify, wool carpet is 60/20] |
| Push reaction | **Destroy** — breaks when pushed, sticky piston cannot pull it (both moss carpets; wool carpet is Normal) |
| Shape | floor layer full footprint × 1/16, no collision; side vines are flat cutout planes against the neighbour faces, no collision [verify outline extents per side value] |
| Spawn surface | false (thin layer; spawn-proofing) |
| Vibration occlusion | **does not occlude** sculk vibrations (wool carpet does) |
| Llama equip | no (wool carpet yes) |
| Fuel | none [verify] (flammable but not furnace fuel) |
| Compost | 30% chance to raise level |
| Instrument | harp (default) |

### The side-vine identity (Wiki-verified behaviour)

- Placed next to a block, the carpet grows a vine texture onto that
  block's adjacent face: that side becomes `low` (one cell tall).
- If a second block is stacked above the neighbour, placement has a
  **50% chance** to make the vine two cells tall: the side becomes
  `tall` and a second carpet cell appears in the cell above with
  `bottom=false` carrying the upper vine segment. This is a two-cell
  placement with a random roll — neither exists in `try_place`.
- The player may **break just the upper vine** (`bottom=false` cell) to
  keep it one tall, or **bone-meal the carpet / the low vine** to grow
  the second level deterministically. Bone meal is a use action on a
  non-crop block; no use-on-block seam exists.
- Side values are neighbour-derived: removing/adding the neighbouring
  block must recompute that side (and prune/create the upper cell)
  same-tick, fence/pane-style. `bottom=false` with all sides `none` is
  a legal rendered-but-non-solid state (command-placed), so the state
  space cannot be pruned to "reachable" combos without a decision.
- Support: the `bottom=true` layer needs a solid block beneath and pops
  (with drop) when support is removed [verify sturdy-top predicate
  exactness, shared with wool/moss carpet]. What happens to side vines
  and the upper cell on support loss / neighbour loss is exactly the
  recompute matrix that must be pinned before coding [verify].

### Sources and consumers

- **Crafting:** 2 pale moss blocks side by side → **3 pale moss
  carpets** (dump `recipes.json`: `[[266,266]] → 264×3`); fits the 2×2
  inventory grid, no table needed. Feedstock `zc:pale_moss_block`
  (state 863, item, tile) already in tree.
- **Bone meal on pale moss block** has a chance to grow pale moss
  carpets (the renewable loop; exact spread feature [verify] vs moss
  block's 25%). Bone-meal item exists but is inert.
- **Generation:** pale garden pale-moss patches, near pale oaks. No pale
  garden biome exists here; sapling-grown pale oaks do **not** generate
  it (1.21.4 change, pinned negative).
- **Composter** 30%, sculk non-occlusion — consumers absent project-wide.

### Textures (Faithful-verified)

Three dedicated single-frame tiles in both clones (f32 32×32, f64
64×64, checked): `pale_moss_carpet.png` (floor layer),
`pale_moss_carpet_side_small.png` (low vine),
`pale_moss_carpet_side_tall.png` (tall vine). None bundled. Unlike
`moss_carpet` (0 tiles, reuses `moss_block`), this block cannot borrow
the parent tile — the side art is the identity. Atlas is 454/1024, so
3 tiles fit trivially; the cost is geometry, not atlas space.

## Current ZaCraftntion state

- Nothing exists: grep for `pale_moss_carpet` hits only BLOCK-LIST
  (unmarked) and the `moss_carpet.md` sibling note. Registry is 927
  states (0–926); appending 162 would take it to 1089 — append-only,
  so the state layout (bottom-major vs side-major, default-state
  position for the item) is a one-way decision.
- Wool carpets (776–791, `carpet_def` at `builtin.rs:1959`) give the
  floor-layer geometry precedent: 1/16 `NonFull`, opacity 0,
  `has_collision: false` — but extents are hard-coded id ranges
  776..=791 duplicated in `zc-meshing/src/mesher.rs:77` and
  `zc-physics/src/shapes.rs:31`. An appended pale state falls to the
  centred 8/16 fallback in both tables: the lever/candle fake class,
  now 162 states wide.
- **Suffix-arm clone trap, loaded:** `_ if key.ends_with("_carpet")`
  (`builtin.rs:3825`) paints blast 0.1, wool map colour by prefix
  (unknown prefix → black wool), wool sound, ignite 60 / burn 20,
  spawn_surface false. For pale moss carpet that is wrong on map
  colour (22, not black), sound (moss_carpet, not wool), push reaction
  (Destroy — arm leaves default Normal), and tool (`carpet_def` is
  `ToolTag::None`, needs Hoe speed-only). Flammability 60/20 may
  coincidentally be right [verify odds] — do not let that excuse the
  arm. An explicit arm must precede the suffix arm, as pinned for
  `moss_carpet`, and the two moss arms must not be merged: moss is
  0/0 flammable, pale is flammable — merging them is the obvious
  "cleanup" that breaks one of them.
- No connection machinery: `neighbor_changed` in `zc-behavior` is
  schedule-only (delay-1), so side recompute would lag a tick and
  diverge from Java; no sturdy-face predicate exists for either the
  floor support or "which neighbours accept a vine" [verify: full
  cube only, or any sturdy side face — fences/slabs/stairs?].
- No multi-box geometry: mesher emits one box per block with one tile
  per face; floor layer + up to 4 cutout side planes (two heights,
  two tiles) is inexpressible. `carpet_def` is also
  `RenderLayer::Opaque`; the vine planes need Cutout.
- No two-cell placement/removal: `try_place` writes one cell verbatim;
  the 50% tall roll, upper-cell creation, break-upper-only, and
  exactly-one-drop (`bottom=true` only) all need placement context +
  state-keyed loot. `resolve_loot` has no state parameter today.
- No use-on-block seam: bone-meal grow-tall and bone-meal-on-pale-moss
  spread are both inexpressible; `zc:bone_meal` is inert.
- `zc:pale_moss_block` row exists (map 8, grass sound, hoe) — correct
  feedstock, wrong row to clone (filterLight 15 opaque cube vs
  transparent layer; map 8 vs 22).

## Gap table

| # | Gap | Severity | Notes |
|---|---|---|---|
| 1 | No connection-state recompute (immediate neighbour seam + sturdy-face predicate) | **Identity blocker** | Shared with fence/pane/wall/bars; delay-1 sides are observably wrong and replay-divergent |
| 2 | No multi-box cutout geometry (floor + 4 side planes, low/tall tiles) | **Identity blocker** | Single-box fallback = 162-state fake; extents tables duplicated meshing/physics, hard-coded 776..=791 |
| 3 | Two-cell placement: 50% tall roll, upper `bottom=false` cell, break-upper-only, one-drop rule | **Identity blocker** | Needs placement context + seeded RNG + state-keyed loot; shared seam with doors/beds/tall plants |
| 4 | Suffix `_carpet` arm + `carpet_def` clone traps (map/sound/push/tool/layer) | Blocker for naive landing | Explicit arm before suffix arm; pin tests map 22, Destroy, hoe, flammable; never merge with moss_carpet arm (fire inverse) |
| 5 | Support gate / pop-with-drop for floor layer | Shared | Same deferral as wool/moss carpet; upper-cell fate on support loss [verify] |
| 6 | Bone meal: grow-tall use action + pale-moss spread producer | Shared | Use-on-block seam absent project-wide; identity-adjacent (deterministic tall control) |
| 7 | Recipe 2 pale moss → 3 carpet absent | XS | Feedstock in tree; inventory-legal; count-only `Recipe` can express it today |
| 8 | Compost 30% / sculk non-occlusion / pale-garden generation / moss_carpet sound group | Deferred consumers | Record values in descriptor now; no composter, vibration bus, biome, or sound group exists |

## Plan (dependency-ordered)

1. **Decide state layout before allocating** (append-only): 162 states
   in one descriptor family, item/default = `bottom=true`, all sides
   `none`; side encoding `none/low/tall` per direction. Do not land a
   1-state interim row — it would strand the family behind a fake id.
2. **Connection foundation (shared wave):** immediate neighbour-update
   seam + sturdy-face predicate + side-recompute solver, landing with
   fence/pane/wall so the predicate is defined once. Pin the recompute
   matrix first: neighbour added/removed, support removed, upper cell
   orphaned, tall→low pruning, command-placed `bottom=false`+all-none.
3. **Geometry:** descriptor-driven multi-box shapes (floor 1/16 +
   side planes) shared by meshing/physics/raycast, Cutout layer, 3
   Faithful tiles bundled in both packs; retire the hard-coded
   776..=791 extents ranges in the same wave.
4. **Rows + arm + recipe:** 162 defs via descriptor (hoe, opacity 0,
   no collision), explicit props arm before `_carpet` suffix (blast
   0.1, map 22, grass interim sound, flammable [verify odds], push
   Destroy, spawn_surface false, drop only `bottom=true`), item row,
   recipe 2→3. Pin tests: suffix arm does not capture the key, moss
   vs pale flammability inverse, upper cell drops nothing.
5. **Placement/removal:** sturdy-top support gate, side derivation on
   place, 50% tall roll with upper-cell creation (seeded RNG channel),
   break-upper-only, pop-with-drop on support loss.
6. **Consumers as systems land:** bone-meal grow-tall + pale-moss
   spread, composter 30%, sculk non-occlusion flag, pale-garden
   generation, `moss_carpet` SoundGroup.

`--` recommendation: held until side recompute + two-cell tall
placement/break + geometry + support pop work end-to-end; a floor-only
landing is the fake class Marwan already flagged for lever/candle.
Whether bone-meal tall control is part of `--` identity or a named
deferral is an owner question — it is the only deterministic way to
get tall vines, which argues identity.

## Owner questions

- Land pale moss carpet inside the shared connection-geometry wave
  (fence/pane/wall/bars), or earlier as its proving case? It is the
  smallest connection family with a two-cell twist.
- Is the 50% tall-on-place roll identity for `--`, or is
  deterministic-low + bone-meal-tall an acceptable named deviation?
  (Random placement is unusual; Java does it.)
- Bone-meal grow-tall: `--` identity or deferral with the rest of
  bone meal?
- Verify list before coding: ignite/burn odds, which neighbour faces
  accept vines (full cube vs sturdy side), upper-cell fate on
  support/neighbour loss, outline extents for low/tall planes,
  pale-moss bone-meal spread odds/feature shape.
