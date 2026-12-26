# Vine — deep analysis

Status: studied 2026-12-26. `vine` is absent from ZaCraftntion: no
states, no item, no tile in either bundled pack, no behaviour
(`grep -rn vine crates/` finds nothing; only the BLOCK-LIST entry).
This document is analysis only: it allocates no IDs, changes no code
or BLOCK-LIST, and does not claim the block is done (`--`). Landing
needs **32 states, 1 item, 1 tile** plus four systems it shares with
neighbours: multi-plane geometry (glow lichen / sculk vein / chorus
plant), the `#climbable` movement mode (ladder analysis), a
face-merging placement arm, and a random-tick spread module.

Target edition: **Java Edition**. Bedrock differences (waterloggable
vines, trader death drop, dying-tree generation) are out of scope;
Java vines are **not** waterloggable — that is a clone trap, since
glow lichen beside it in the dump *is*.

Sources used:

- Minecraft Wiki, "Vines" (spread algorithm, breaking table, recipes,
  generation, tint)
- Local PrismarineJS `minecraft-data` dumps (1.21.11 and 26.1
  `blocks.json`, dump-verified identical for this block)
- Current ZaCraftntion code (`zc-registry`, `zc-sim`
  movement/interaction, `zc-behavior`, `zc-meshing`, `zc-physics`,
  `zc-items`, `zc-terrain`)
- `docs/blocks/analysis/ladder.md` (climbable seam), `jungle_log.md`
  (vine drapery on jungle trees)

## Verdict

Vine is not a cube row; it is a **five-face bitmask plant** whose
identity is three behaviours: it **spreads** (random-tick growth in
all six directions with a density cap), it is **climbable** (the
ladder movement mode, with the vine-specific twist that no wall is
needed — jump alone climbs, sneak hangs in mid-air), and it is
**shears-only loot** (axe is faster but never collects, even with
Silk Touch). Landing 32 inert states without spread + climbing would
be fake parity. The good news: every host seam either exists
(random-tick dispatch with caller-seeded RNG, replaceable placement,
foliage tint channel) or is already designed by a sibling analysis
(climbable query, sturdy-face predicate, multi-box geometry). Vine
should land as the proving case for multi-plane geometry + spread,
ideally in the same wave family as glow lichen, which reuses the
bitmask with a sixth face (`down`) and waterlogging.

## 1. Minecraft specification

### 1.1 Identity and static properties

| Property | Java Edition vine |
|---|---|
| Block states | `east` × `north` × `south` × `up` × `west` booleans = **32** (no `down`, no `waterlogged`) |
| Dump identity | 1.21.11 block 365, states 8157–8188; 26.1 block 366, states 8358–8389; identical hardness/material |
| Item form | Own item "Vines", stacks to 64 |
| Hardness / blast resistance | 0.2 / 0.2 |
| Tool | Axe fastest for breaking; **shears only for collecting** (see §1.4) |
| Light emission / filtering | 0 / 0, transparent |
| Collision | **None** — non-solid, entities pass through |
| Outline/targeting | Union of thin planes, one per true face `[verify exact inset, believed flush planes at the cell faces]` |
| Map colour | 7 PLANT |
| Sound | `vine` sound type (own set) `[verify]` |
| Flammable | Yes, ignite 15 `[verify burn odds, believed 100]`; catches fire from lava |
| Push reaction | Destroy `[verify]` (piston pops it) |
| Waterloggable | **No (Java)** — Bedrock yes, do not clone |
| Note-block instrument | Default harp |
| Compost | 50% chance to raise level |
| Tint | Biome foliage colour; inventory `#48b518` |
| Tags | `#climbable`, `#lush_plants_replaceable` (Wiki data values) |

Face semantics: each boolean names the direction **toward the
support**. `north=true` means a vine plane on the north side of the
cell, attached to the block north of it. `up=true` is a ceiling
plane attached to the block above. There is no `down` face: vines
never attach to a floor. The all-false state exists in the 32 but is
not survivable — it disappears on neighbour update (§1.2). The dump
default state is the all-true end of the range; the item's placed
form is computed from the clicked face, never the default.

Several faces can coexist in one cell (a corner vine wraps two or
more walls). Breaking the cell breaks **all** faces at once and pays
at most one item — there is no per-face mining.

### 1.2 Placement and support

- Placed against the side of any block that fills its whole cube and
  blocks entity movement (full-cube sturdy face), or against the
  **bottom** face of such a block (giving `up=true`). Not against the
  bottom of another vine. Top faces refuse (no floor vines).
- Placing into a cell that already holds vine **merges**: the clicked
  face is added to the existing bitmask instead of replacing the
  block. Placing any other block into a vine cell replaces the vine
  outright (vine is replaceable); item frames and paintings are the
  pinned exceptions (cannot replace).
- Support survival, per face: a horizontal face survives if the
  neighbour in that direction is a sturdy full cube **or** the vine
  cell above carries the same face (hanging columns support
  themselves downward). The `up` face needs a sturdy block above.
  Faces that lose support are removed on neighbour update; a cell
  left with no horizontal faces (up-only or empty) disappears
  entirely on update — including the known quirk that vines under
  stairs are deleted by any update `[verify exact predicate against
  decompiled canSurvive]`.
- Timing is the shared immediate-neighbour-update decision: delay-1
  scheduled cleanup leaves a floating, climbable vine for a tick,
  which is observable and exploitable.
- Water: not waterloggable, so placing into water displaces it;
  flowing water washing vine away is `[verify]`. Lava ignites it
  (catches-from-lava) once fire exists.

### 1.3 Spread (the growth identity)

Random-tick driven; no light requirement; bone meal does nothing.
Java gamerule `spread_vines` (older name `doVinesSpread`) toggles it,
default on. Per random tick:

1. 25% chance to attempt spread in one randomly chosen direction
   `[verify direction pool/order against decompiled RNG]`.
2. **Down** (no density cap — this is why farms regrow): if the cell
   below is air, each true horizontal face has a 50% chance to
   extend into it; if the cell below is a block, each of its sides
   matching a true face here has a 50% chance to gain vine.
3. **Up**: only if the cell above is air **and fewer than 4 other
   vine blocks** exist in the 9×9×3 box around this cell; each true
   face then has a 50% chance to extend upward if that side of the
   cell above is backed by a supportable block.
4. **Horizontal**: only if this cell does not already cover the
   target direction and the same <4 density cap passes. If the
   target cell is air: spread onto its right/left side if backed by
   support, or around the corner if the backing here is supportable,
   or (5% `[verify]`) onto its top side if the block above the
   target can support a ceiling vine. If the target cell is an
   opaque full cube, the vine instead gains that face in **this**
   cell.

Spread onto trees is species-blind: player-placed vine spreads on
every tree type. Acceptance behaviour to pin with seeded tests: a
lone vine on a tall wall eventually covers downward without limit,
while upward/horizontal spread stalls once 4+ vines crowd the
9×9×3 neighbourhood.

### 1.4 Breaking and loot

- Any tool or hand breaks it: 0.3 s default (6 ticks). Axes are
  faster (wooden 0.15 s down to iron/diamond/netherite/golden
  0.05 s), sword 0.2 s. Shears break at default speed 0.3 s but are
  the **only** way to collect the item; Efficiency II+ shears break
  instantly. Axe + Silk Touch still drops nothing — pinned negative.
- Multi-face cell: one break removes all faces, one item maximum.
- Dispenser-fired shears cannot break vines (pinned negative for the
  dispenser wave).
- Explosion/fire/water removal pays nothing `[verify explosion drop
  chance]`.

This is a loot rule our schema cannot yet express: speed tool (axe,
plus sword partial) ≠ harvest tool (shears), and the harvest gate is
tool-identity, not tier. `ToolTag::Shears` exists in the registry
enum but no shears item exists in `zc-items`.

### 1.5 Climbing (shared identity, vine twists)

Membership in `#climbable`; the movement contract is the ladder
analysis §1.3 (downward clamp −0.15 b/t, climb ≈2.35 b/s, sneak
hold, fall-distance reset, horizontal clamp ±0.15, mobs climb).
Vine-specific points:

- No wall needed: holding jump inside the vine cell climbs even if
  the vine hangs free; with a solid block behind, forward key also
  climbs. Sneak hangs even with no adjacent surface.
- Fall damage is fully absorbed by entering the cell, even without
  a nearby surface (drop-shaft brake, same as ladder).
- Entering vine cancels sprint and slows movement (horizontal clamp
  covers this; sprint-cancel flag is `[verify]` as separate state).

### 1.6 Recipes, generation, consumers

- Recipes (all inventory-legal once the item exists): cobblestone +
  vine → mossy cobblestone; stone bricks + vine → mossy stone
  bricks (both outputs already landed, states 647 / mossy stone
  bricks row); paper + vine → Bordure Indented banner pattern
  (banner system absent, deferred).
- Compost 50% (composter absent; shared `compost_chance` field).
- Generation: jungles (trunks, canopy edges, terrain sides), swamps
  (oak trunks), mangrove swamps/trees, lush caves; fallen-tree
  stumps; jungle pyramid, abandoned camp, woodland mansion allium
  room, pillager outpost watchtower, trial-chamber `display_2`.
  Sapling-grown 2×2 jungle and propagule-grown mangrove generate
  vines post-growth. Wandering trader sells 3 for 1 emerald (6%).
- Consumers: `#climbable` movement, mossy recipes, composter,
  banner pattern, trader. Explicit negatives: not a beacon base,
  not a spawn surface, does not conduct redstone, bone meal inert,
  not fuel `[verify]`.

## 2. ZaCraftntion today

- Absent entirely: no states/item/tile/behaviour. Faithful `vine.png`
  verified present in both sparse clones (`f32`/`f64`), not yet
  copied into the bundled packs. One tile serves all five faces
  (rotated planes); it is a greyscale-ish cutout needing the foliage
  tint channel, which exists (`TintChannel::Foliage`, plains
  `#77AB2F` fixed; per-biome tint absent, same gap as leaves).
- Geometry: meshing/physics shapes are single-box (`NonFull` extents
  tables in `zc-meshing::non_full_extents` and duplicated
  `zc-physics::non_full_shape`, plus `Cross`). A vine cell is up to
  five planes; neither table can express a union, and collision must
  be **none** while targeting is the plane union — today
  `collision_shape` and `targeting_shape` share the NonFull box, so
  vine needs them split (the multi-box model wave Marwan flagged
  2026-12-26 for candle/lever; chorus plant and glow lichen are the
  same shape class).
- Placement: `zc-sim::try_place` computes one `place_id`, refuses
  occupied non-replaceable cells, and has no clicked-face form
  selection beyond log axis, no sturdy-face predicate, and no
  merge-into-existing-state arm. Vine needs all three, plus
  `replaceable=true` so other blocks overwrite it.
- Behaviour: random-tick dispatch exists (`BehaviorEngine::random_tick`,
  caller-seeded RNG, 3 samples/section/tick) with arms for
  leaves/sapling/farmland/wheat/grass — a vine arm slots in cleanly.
  But `neighbor_changed` is schedule-only, so support-face cleanup
  would lag a tick (shared immediate-update seam). No gamerule
  system exists for `spread_vines`.
- Movement: no climbable medium at all (ladder analysis §2); vine
  climbing waits on that seam, it does not need its own.
- Items/loot: no shears item, no sword; `resolve_loot` gates on
  `can_harvest` (tier-based) and has no tool-identity loot arm;
  mining speed reads a single `def.tool` tag, so axe-fast /
  shears-collect / sword-partial cannot be expressed in one row.
  Mossy cobblestone and mossy stone bricks blocks/items exist, so
  both recipes resolve the day the vine item lands. No composter,
  no `compost_chance` field on `BlockProps` (leaves descriptor has
  its own `compost`).
- Terrain: biomes are Ocean/Plains/Forest/Desert/RockyHills — no
  jungle/swamp/mangrove/lush cave, no vine decoration on trees
  (jungle log analysis records the drapery gap). Creative/`/give`
  only until generation or trader lands.

## 3. Gap table

| Area | Minecraft | ZaCraftntion | Severity |
|---|---|---|---|
| States/item/tile | 32 states, item, 1 Faithful tile, map 7 | Absent | S (row work) |
| Geometry | ≤5 cutout planes, no collision, plane-union targeting | Single-box shapes, collision=targeting box | **Blocker (shared multi-box wave)** |
| Climbing | `#climbable`, jump climbs free-hanging, sneak hang, fall cancel | No climbable medium | **Blocker (identity, shared w/ ladder)** |
| Spread | 25% attempt, down uncapped, up/horizontal <4 in 9×9×3, gamerule | Random-tick host exists, no vine arm, no gamerules | H (identity) |
| Placement/support | Face merge, sturdy support, per-face cleanup, replaceable | No merge arm, no sturdy predicate, schedule-only updates | H (shared seams) |
| Loot | Shears-only collect, axe faster, silk negative | No shears/sword, tier-only harvest gate | H |
| Recipes/compost | Mossy ×2 landable, banner pattern, compost 50% | Outputs exist; no composter/field | S–M |
| Generation | Jungle/swamp/mangrove/lush + structures + trader | No such biomes/structures | M (creative-only meanwhile) |
| Tint/sound/fire | Biome foliage, vine sound, flammable 15/lava | Plains foliage only, no Vine sound group, no fire | S (shared) |

## 4. Implementation plan (dependency-ordered)

1. **Descriptor + rows** (`zc-registry`): bitmask descriptor
   (face bits east/north/south/up/west) shared with glow lichen
   (adds `down` + waterlogged), 32 states, 0.2/0.2, opacity 0,
   emission 0, map 7, `replaceable=true`, `random_tick=true`,
   push Destroy, drop key set but loot-gated (step 6), sound group
   decision (new `Vine` vs Grass placeholder labelled as such).
   Item shows one creative entry (hide 31 variants).
2. **Multi-plane geometry** (`zc-meshing` + `zc-physics`): plane
   union per bitmask, cutout layer, foliage tint; collision `None`,
   targeting = plane union. Land in the shared multi-box wave, not
   as a vine-only hack; one test asserting meshing/physics agree.
3. **Sturdy-face predicate + placement arm** (`zc-sim`, shared with
   wall torch/ladder): clicked side/bottom face → face bit; merge
   into existing vine cell; refuse top face and non-sturdy support;
   other blocks replace vine via `replaceable`.
4. **Support cleanup** (`zc-behavior`): per-face survival predicate
   (sturdy neighbour or same-face vine above; up needs sturdy
   above; no-horizontal-face cell dies), on the immediate-update
   seam when it lands; schedule-only interim must be labelled.
5. **Spread module** (`zc-behavior`): random-tick arm implementing
   §1.3 exactly (25% attempt, direction choice, down 50%/face
   uncapped, up/horizontal density cap <4 in 9×9×3, corner and
   ceiling cases), caller-seeded RNG, seeded acceptance tests
   (downward column regrowth, density stall, corner wrap).
   Gamerule hook recorded until a gamerule system exists.
6. **Shears + loot identity** (`zc-items`): shears item (iron
   recipe when iron chain allows), tool-identity loot arm
   (shears → 1 item regardless of face count; everything else →
   nothing, silk included), axe speed tag on the row, sword speed
   recorded for the sword wave. Dispenser-shears negative pinned.
7. **Climbable seam** (`zc-registry` + `zc-sim`, ladder plan steps
   1–2): vine states answer `is_climbable`; verify free-hanging
   jump-climb and sneak-hang specifically, not just wall cases.
8. **Recipes** (`zc-items`): cobblestone+vine → mossy cobblestone,
   stone bricks+vine → mossy stone bricks; compost 50% recorded
   with the shared field; banner pattern deferred with banners.
9. **Generation** (`zc-terrain`, later): jungle/swamp/mangrove/lush
   decoration + mega-jungle/mangrove growth drapery, with the biome
   wave; trader offer with villagers/trading.

## 5. Owner questions

- Land vine together with ladder (climbable seam) and glow lichen
  (bitmask geometry), or vine alone first as the proving case?
  Recommended: one family wave — geometry and climbing are the
  work, the rows are trivial.
- `--` criteria: recommended held until spread + climbing +
  shears loot + support cleanup land; generation/trader/compost
  recorded as consumers, not blockers. Confirm or adjust.
- Schedule-only support cleanup as a labelled interim, or hold the
  row until the immediate-update seam exists? (Same question as
  sponge/dispenser/note block; one answer should cover all.)
- Uncertainties flagged `[verify]` inline (plane inset, support
  predicate exceptions, spread RNG order and 5% ceiling case,
  burn odds, explosion drops, wash-away) must be checked against
  decompiled/generator data before coding those arms, not guessed.
