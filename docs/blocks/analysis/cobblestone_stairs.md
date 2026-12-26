# Cobblestone stairs — deep analysis

Status: studied 2026-12-26. `cobblestone_stairs` is absent from
ZaCraftntion: no states, item, or recipe. Analysis only — no IDs
claimed, no code or BLOCK-LIST changed, not `--`.

This is the stone-family counterpart of `oak_stairs.md`, which pins
the shared stairs machinery in full (80-state shape, quarter-box
geometry, corner algorithm, placement, light occlusion). That
document is authoritative for everything generic; this one records
only what differs for cobblestone and why it matters. Landing needs
**80 states, 1 item, 0 new tiles** (existing Faithful `cobblestone`
tile 8 reused on every face, cropped per sub-face).

Sources: Minecraft Wiki "Cobblestone Stairs"
<https://minecraft.wiki/w/Cobblestone_Stairs>; local PrismarineJS
dumps 1.21.11 + 26.1 (reference facts); `oak_stairs.md`; current tree.

## Verdict

Same three missing systems as oak stairs — multi-box geometry,
immediate neighbour-derived `shape` recompute, placement context
(horizontal facing + clicked-face/hit-height `half`) — with a
different static row. Cobblestone is arguably the better proving
material for the family wave: its base block, tile, gate and recipe
ingredients all exist today, it is the stair players actually build
with first, and it exercises the pickaxe gate and stonecutter route
that oak (axe, no gate, stonecutter-negative) does not.

## 1. Minecraft specification (cobblestone-specific)

| Property | Java Edition cobblestone stairs |
|---|---|
| States | `facing` ×4 · `half` ×2 · `shape` ×5 · `waterlogged` ×2 = **80**, defaults north/bottom/straight/dry |
| Dump identity | 26.1 block 223, states 5747–5826; 1.21.11 block 222, states 5546–5625 |
| Item | `cobblestone_stairs`, stack 64 |
| Hardness / blast | **2.0 / 6.0** (identical to cobblestone block) |
| Tool | **Any pickaxe required** — hand/wrong tool drops nothing; wooden pickaxe 1.5 s, stone 0.75 s, iron 0.5 s, diamond 0.4 s, hand ~10 s |
| Map colour | **11 STONE** |
| Sound | Stone |
| Flammable / fuel | **No / not fuel** (contrast oak: 5/20, fuel 300) |
| Instrument | **Bass drum** (contrast oak bass — per-material field, never derived from sound) |
| Light | Emission 0; shape-based occlusion, dump `filterLight` 0 (see oak §1.5) |
| Push / redstone | Normal push; not a conductor; flat top of `half=top` supports dust etc. |
| Tags | `stairs`, `mineable/pickaxe` (not `wooden_stairs`) |

Geometry, corner algorithm (`getStairsShape`/`canTakeShape`, outer
beats inner, parallel veto, material-blind joining — a cobblestone
stair corners an oak stair and vice versa), placement rules, and
waterlogging are exactly as `oak_stairs.md` §1.2–§1.6. UVs crop the
cobblestone texture to each sub-face footprint with `uvlock`
equivalent orientation.

### Obtaining

- Crafting: 6 cobblestone in the stair pattern (either mirror) →
  **4 cobblestone stairs**, table required. Expressible today as
  count-only recipe (documented shaped-pattern deviation).
- **Stonecutter: 1 cobblestone → 1 cobblestone stairs** — the
  cheaper route, and the reason stonecutter matters for stone
  stairs. No stonecutter exists in the tree. Wiki also lists
  stone → cobblestone stairs cutting, but that arrived in a
  26.10 preview per the stonecutter history; treat as
  version-dependent `[verify against target version]` and do not
  bake it in silently.
- Drops: itself with any pickaxe; nothing otherwise. Silk/Fortune
  irrelevant.
- Generation: strongholds, woodland mansions, pillager outposts,
  plains/taiga/snowy-taiga villages. No structures exist yet.
- Mossy cobblestone stairs are a **separate block** (hardness 1.5,
  otherwise same row), not a state — descriptor row, own analysis
  when reached (BLOCK-LIST line 820).

## 2. Current ZaCraftntion behaviour

- Absent entirely; BLOCK-LIST line 242 unmarked. `/give
  cobblestone_stairs` cannot resolve.
- Everything it needs as ingredients exists: cobblestone block
  (hardness 2.0, blast 6, map 11, `ToolTier::Wood` +
  `requires_correct_tool` props arm already landed), tile 8 in both
  Faithful packs, block item, pickaxe tools with correct speeds.
- Everything generic is missing exactly as oak §2: `BlockShape`
  has no multi-box variant, mesher/physics assume one box per cell
  (with duplicated extents tables already drifting), `try_place`
  has no horizontal-facing/hit-height arm, `neighbor_changed` is
  schedule-only so corner recompute would lag a tick, lighting is
  scalar opacity + face mask, no waterlogging, no stonecutter, no
  instrument field on `BlockProps`, creative inventory would flood
  with 80 states.

## 3. Gap table

| # | Gap | Severity | Owner |
|---|---|---|---|
| 1 | Multi-box shape model shared by meshing/physics/raycast/overlap | **Blocker** | `zc-registry` + consumers |
| 2 | Immediate neighbour-derived `shape` recompute seam | **Blocker** | `zc-behavior`/root |
| 3 | 80 states + item + recipe absent; family descriptor absent | High | `zc-registry`, `zc-items` |
| 4 | Placement facing/`half` context absent | High | `zc-sim` |
| 5 | Mesher sub-box faces, cropped UVs, per-quarter culling | High | `zc-meshing` |
| 6 | Physics/raycast single-AABB assumption | High | `zc-physics` |
| 7 | Stonecutter route (1 cobble → 1 stair) — whole system absent | Medium | new station + `zc-items` |
| 8 | Shape-aware light occlusion approximation decision | Medium | `zc-lighting` |
| 9 | Waterlogged behaviour; sturdy-face rows; inventory hiding | Medium | shared |
| 10 | Instrument field (`bass_drum`) absent | Low | `zc-registry` |
| 11 | Structure generation placement | Low/deferred | `zc-terrain`/structures |

## 4. Implementation plan

Follow `oak_stairs.md` §4 steps 1–9 unchanged; cobblestone enters
as a descriptor row: base `zc:cobblestone`, tile cobblestone,
hardness 2.0, blast 6.0, pickaxe + Wood tier + gate, map 11, Stone
sound, ignite/burn 0/0, fuel 0, instrument bass drum. Recipe
6 cobblestone → 4 stairs, `needs_table`. Tests add: hand-break
drops nothing vs wooden pickaxe drops self (gate pin), corner
joining across materials (cobble↔oak), and — when the stonecutter
lands — 1→1 cutting with the stone-input variant explicitly
version-gated.

Recommendation: if the family wave lands one material first as the
proving case, cobblestone exercises more of the row (gate,
stonecutter contract, non-flammable) than oak; oak + cobblestone
together pin both branches of the descriptor.

## 5. Deferred / owner questions

Same as oak §5–§6 (infrastructure-first vs stairs-only, lighting
approximation, waterlogged allocation timing, `--` criteria), plus:
stonecutter in the stairs wave or its own wave, and whether the
26.10 stone→cobblestone-variants cutting is in target scope.

## 6. Uncertainties flagged, not invented

- Stone-input stonecutting version scope (26.10 preview per Wiki).
- Hit-height boundary, sturdy-face table, spawn-surface per half —
  inherited from oak §7, verify once for the family.
