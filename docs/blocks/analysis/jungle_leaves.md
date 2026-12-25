# jungle_leaves — deep analysis and exact-parity plan

Status: studied; block row and generic leaves system already landed
(waves 14–16, commit `2db6686`). Java Edition is the target unless
stated. No ids are claimed here: the allocation below is read from the
current tree at HEAD `ed55759`.

Sources: PrismarineJS minecraft-data 26.1 `blocks.json`/`items.json`
(local `~/workspace/minecraft-data-ref/`, read directly), Minecraft
Wiki "Jungle Leaves", "Leaves", "Jungle Tree", "Vines" and the cocoa
support pages (accessed 2026-12-25), `docs/blocks/analysis/oak_leaves.md`
(shared leaves semantics), `jungle_log.md` / `jungle_sapling.md` /
`jungle_wood.md` / `stripped_jungle_wood.md` (cocoa/vine identity), and
the current ZaCraftntion code cited inline. Uncertainty is flagged
**[verify]**, never filled in.

## 0. Verdict in one paragraph

The species-defining number is correct: **jungle sapling drop is
2.5% = 1/40**, exactly half the 5% of every other leaves species, and
the descriptor encodes it as the only `sapling_denom: 40` row
(`crates/zc-registry/src/builtin.rs`, `LEAVES_SPECIES[3]`, base 370).
The 28 states (370–397), hardness/blast 0.2/0.2, hoe, opacity 1,
cutout full cube, map colour 7 PLANT, flammability data 30/60, push
Destroy, distance maintenance, decay with the same loot table,
persistent player placement, Faithful tile 123 in both packs and the
stack-64 item row are all landed and species-generic. What is missing
is everything around the row: no jungle biome or natural tree (the
only survival source is a sapling the player somehow already has,
growing an approximate small tree — no 2×2 mega, no branches), no
vines and no cocoa (the two jungle decorations; cocoa must attach to
jungle **log forms only, never to these leaves**, while vines
legitimately attach to leaf faces), no shears/Silk Touch/Fortune (so
the leaf item itself is survival-unobtainable and the Fortune table
is unimplemented), waterlogged states that exist but contain no
water, fixed plains foliage tint instead of jungle `#30BB0B`, and no
fire/composter/furnace consumers for the flammability, compost and
leaf-litter-smelting data. Zero tests name jungle_leaves.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:jungle_leaves`, block id 91, item id 185, stack 64 | dump 26.1 |
| States | 28, dump state ids 336–363, default 363 = `distance=7, persistent=false, waterlogged=false` | dump |
| Hardness / blast resistance | 0.2 / 0.2 | dump + Wiki |
| Light | emission 0, `filterLight = 1` (each layer diffuses sky light by 1) | dump + Wiki |
| Collision / shape | full cube despite cutout texture; `boundingBox: block` | dump |
| Waterloggable | yes | dump states + Wiki |
| Flammable | ignite odds 30, burn odds 60; catches fire from lava | Wiki infobox 30 + leaves fire table 30/60 |
| Map colour | **7 PLANT** (JE; BE uses foliage tint on maps) | Wiki |
| Note-block instrument | default (harp) | Wiki |
| Push reaction | DESTROY; not pulled by sticky pistons, slime or honey | Wiki |
| Compost | 30% chance to raise compost level by 1 | Wiki |
| Smelting | jungle leaves → leaf litter, 0.1 XP (current versions) | Wiki |
| Tags | `leaves`, `mineable/hoe` (material string `leaves;mineable/hoe`) | dump |
| Renewable | yes (jungle trees) | Wiki |

There is no snowy state in JE (the snowy render is Bedrock-only);
snow rests on top as a separate layer. Falling-leaf particles spawn
occasionally underneath (cosmetic).

### 1.2 Block states — 28, derived distance

`distance` 1–7 × `persistent` bool × `waterlogged` bool = 28.

- `distance` is the taxicab (face-adjacency) distance to the nearest
  block in the `prevents_nearby_leaf_decay` set — logs and wood of
  **any** species, stripped or not; bamboo block does **not** count.
  A leaf touching a log is distance 1; 7 means no log within six
  leaf-steps. Distance propagates through leaves of any species
  (a jungle leaf beside an oak leaf at distance 2 becomes 3).
- `persistent=true` is stamped by player item placement; worldgen and
  sapling-grown leaves are `persistent=false`. Persistent leaves
  never decay, but their distance still updates.
- `waterlogged=true` contains a still water source inside the cube:
  in JE it does not flow out into neighbouring air, but it hydrates
  farmland, solidifies concrete powder, is bucket-removable, counts
  as water for swimming/drowning, and is left behind as a water
  source when the leaf is broken, decays or is piston-destroyed.

Distance is continuously maintained derived state: a neighbour change
schedules a recompute 1 game tick later, and a changed distance
schedules the six neighbours, so the wave propagates one leaf-step
per tick (observer-detectable "leafstone" timing). Instant BFS would
be observably wrong.

### 1.3 Decay

Random tick + `distance=7` + `persistent=false` → decay: block removed
(water source remains if waterlogged) and the §1.4 loot table rolls
at Fortune 0. No light condition. At JE `randomTickSpeed = 3` per
section, a given leaf is ticked on average every ~68 s, so a felled
canopy dissolves over roughly a minute once distances cascade to 7.
Burned leaves drop nothing.

### 1.4 Breaking and drops — the 2.5% headline

Hoes are the efficient tool; shears and swords are also fast. No tool
is required for the chance drops. Breaking times (JE): hand 0.3 s,
wooden hoe 0.15, stone/copper hoe 0.1, iron/diamond/netherite/golden
hoe 0.05, shears 0.05, any sword 0.2. The leaf block item itself is
obtained **only** with shears or Silk Touch.

Without shears/Silk Touch, two **independent** rolls (both can
succeed on one leaf; there is no apple roll — apples are oak and
dark oak only):

| Drop | Fortune 0 | I | II | III |
|---|---|---|---|---|
| 1 jungle sapling | **2.5% (1/40)** | 2.78% (1/36) | 3.125% (1/32) | 4.17% (1/24) **[verify]** |
| 1–2 sticks | 2% (1/50) | 2.22% (1/45) | 2.5% (1/40) | 3.33% (1/30) |

The sapling rate is exactly half the 5% (1/20 → 1/16 → 1/12 → 1/10)
of azalea and all other leaves — jungle is the sole exception, which
is why a generic "leaves drop saplings at 5%" implementation is
silently wrong for precisely this block. The same table applies to
natural decay and to piston destruction (Fortune 0 column);
explosion destruction rolls it subject to explosion drop decay
(1/power in JE). The dump's `drops: []` reflects the conditional
table, not "drops nothing". The Wiki marks the Fortune III sapling
figure **[verify]**; the denominator pattern 40/36/32/24 is
consistent with the other species' 20/16/12/10 scaled by the halved
base, but it should be confirmed from Mojang loot data before the
enchantment wave hardcodes it.

Renewability arithmetic matters for farming: at 1/40, a small jungle
tree's canopy must average ≥40 leaves just to replace its sapling in
expectation, which is why jungle sapling farming is marginal from
1×1 trees and practical from mega trees. Any canopy-size deviation
in our tree placer (§2) therefore changes the survival loop balance,
not just the silhouette.

### 1.5 Rendering and tint

One cutout texture on all faces. Jungle leaves are **biome-tinted**
(greyscale texture × foliage colormap), unlike fixed-colour spruce,
birch, cherry and pale oak. Relevant foliage colours: jungle and
bamboo jungle `#30BB0B`, sparse jungle `#3EB80F`, plains `#77AB2F`,
forest `#59AE30`, swamp `#6A7039`, badlands `#9E814D`, pale garden
`#878D76`, mangrove swamp `#8DB127`; colours blend across biome
borders. Inventory icon tint is fixed `#48B518` (JE). Graphics mode:
Fancy draws the cutout holes and inner faces; Fast renders leaves
opaque and culls leaf–leaf faces. Light diffusion (filter 1) is the
same in both modes.

### 1.6 Natural generation and tree forms

- Standing jungle trees in jungle / bamboo jungle / sparse jungle
  biomes: small 1×1 trees (trunk up to ~10, canopy only at the top),
  mega 2×2 trees (up to ~31 tall, 1–6 branches of 1–6 logs), and
  fallen trees. Jungle **bushes** (1–2 logs) use **oak leaves** in
  JE, not jungle leaves — a generator that stamps jungle leaves on
  bushes is wrong in a way players can see with shears.
- Jungle leaves also generate in abandoned camps in bamboo jungles.
- Sapling-grown: 1×1 jungle sapling grows a small tree; 2×2 grows
  the mega form (SingleOrMega grower; an incomplete square still
  grows single). Grown leaves are `persistent=false` with computed
  distances.

### 1.7 Cocoa — leaves are NOT a support (negative identity)

Cocoa pods attach to the **sides of jungle log forms only**: jungle
log, stripped jungle log, jungle wood and stripped jungle wood all
support cocoa (Wiki stripped-log and wood pages state this
explicitly; species + form-set predicate, axis irrelevant), and
stripping a cocoa-bearing trunk does not pop the pod **[verify
decompiled `CocoaBlock.canSurvive`]**. Jungle **leaves never support
cocoa**, in any distance/persistent/waterlogged state, and cocoa
never generates on leaves: natural pods generate on trunk sides
(any jungle log block of a small tree since 1.15), and sapling-grown
trees bear no cocoa at all (worldgen decoration + player farming
only). This block's obligation is purely negative: when the cocoa
wave lands, its support predicate must be
`log_family(id).species == jungle` (any form/axis) and must not be
widened to "jungle family" by prefix matching — `zc:jungle_leaves`
sharing the `zc:jungle_` prefix is exactly the trap, the same shape
as the sapling-arm prefix capture recorded for log keys.

### 1.8 Vines — leaves ARE a support, and a generation surface

Vines (`minecraft:vine`, own BLOCK-LIST row; 32 states
east/north/south/up/west bools, hardness/blast 0.2/0.2) are the
positive counterpart:

- **Placement/support:** vines can be placed on the side of any block
  that fills its whole cube and blocks entity movement — jungle
  leaves qualify (full-cube collision), so vine faces legitimately
  back onto leaf faces, and vine spread treats a leaf-backed face as
  placeable. (Contrast twisting vines, which explicitly exclude
  transparent blocks such as leaves; ordinary vines have no such
  exclusion.) The exact sturdy-face predicate should be confirmed
  in the vine wave **[verify]**, but canopy-edge generation (below)
  already proves leaf-backed vines exist in vanilla worlds.
- **Generation:** all naturally generating jungle trees are covered
  in vines on trunk **and exposed leaves** (canopy edges); mega
  trees likewise. Sapling-grown **1×1** jungle trees in JE generate
  **no** vines (and no cocoa); sapling-grown **2×2 mega** jungle
  trees **do** generate vines. Fallen-tree stumps are ~75%
  vine-covered. Vines also generate on swamp oak and mangrove
  canopies, jungle terrain sides, lush caves and jungle temples.
- **Interaction with decay:** a vine backed by a leaf whose distance
  hits 7 loses its support when the leaf decays and pops off on the
  neighbour update (dropping nothing without shears). Leaf decay and
  vine survival are therefore coupled systems in a felled jungle
  canopy; neither may special-case the other away.
- Vines are collected only with shears, spread by random tick
  (25% chance per block tick to attempt a direction, density-capped
  upward/horizontal spread, `doVinesSpread` gamerule), are climbable,
  cancel sprint, absorb fall damage, and cannot be bone-mealed.
  All of that is the vine block's own wave; jungle_leaves only owes
  it a full-cube support face and correct decay neighbour updates.

### 1.9 Other interactions

- Piston: destroyed (DESTROY), loot rolls, waterlogged leaves leave
  water; not sticky-pulled; does not count toward the 12-block push
  limit.
- Fire/lava: ignite 30 / burn 60, catches from lava, burned = no
  drops. Note the asymmetry with logs (JE logs do not catch from
  lava; leaves do).
- Redstone: not a conductor; distance state changes are
  observer-detectable (§1.2).
- Support: full-cube top supports snow layers and similar; leaves
  are not a sturdy face for most attachments (torches etc.) — exact
  rules belong to the support schema, but the vine exception (§1.8)
  shows "not sturdy" must not be implemented as a blanket
  full-cube denial.
- Bees: no bee-nest association for jungle (oak/birch near flowers);
  do not clone that decoration onto jungle growth.

## 2. ZaCraftntion today

| Aspect | State in code |
|---|---|
| Registry | 28 states **370–397**, keys `zc:jungle_leaves/d{d}.p{p}.w{w}` in d/p/w order (`builtin.rs:1691ff`); `JUNGLE_LEAVES = 394` (d7.p0.w0, the item/default state). Descriptor row `LEAVES_SPECIES[3]`: base 370, `sapling_item: "zc:jungle_sapling"`, **`sapling_denom: 40`**, `tinted: true`, `map_color: 7`. `leaves_props`/`leaves_state` round-trip all 28; oak legacy layout untouched. |
| Static props | `leaves_def`: opacity 1, emission 0, `face_occlusion: NONE`, Cutout, FullCube, collision, hardness 0.2, `ToolTag::Hoe`. Props arm (`key.contains("_leaves")`, azalea excluded): blast 0.2, map 7 (cherry 20), Leaves sound, ignite/burn 30/60, `random_tick`, push Destroy, `spawn_surface = false`, `drop = None` (loot-table resolved). All match §1.1. |
| Distance/decay | `zc-behavior/src/leaves.rs` is species-generic: recompute from 6 neighbours (any `is_log` → 1, any leaves species → d+1, cap 7; bamboo excluded via `in_logs_tag`), 1-tick scheduled propagation preserving species/persistent/waterlogged, random-tick decay of d7 non-persistent with stale-distance recheck. Wake/schedule in `zc-behavior/src/lib.rs` keyed on `is_leaves`. Matches §1.2–1.3 except waterlogged decay (below). |
| Decay loot | Viewer random-tick loop rolls `resolve_loot(def, None, rng)` on leaves→air edits and spawns item drops — same table as mining, Fortune 0. Correct today; see the waterlogged trap in §3. |
| Mining loot | `zc-items::resolve_loot` leaves arm: species found by key prefix, sapling roll `next_bounded(sapling_denom) == 0` → **1/40 jungle sapling**, sticks 1/50 for 1–2, apple oak-only. Independent rolls, hand-minable (no correct-tool gate). Base rates exact; no Fortune/shears/Silk context exists to vary them. |
| Item | `block_item("zc:jungle_leaves", JUNGLE_LEAVES)` stack 64; creative inventory lists one entry (394), variants hidden semantically in `zc-ui`. Survival-unobtainable: shears and Silk Touch do not exist, so the item is creative/`/give`-only. |
| Placement | `zc-sim` stamps any placed leaves to `(species, 7, persistent=true, waterlogged=false)`. Persistent ✓; distance settles via maintenance; **waterlogged is forced false even when placed into a water source** ✗. |
| Meshing/tint | Tile 123 (`JUNGLE_LEAVES`) all faces via `LEAVES_TILES[species]`, `TintChannel::Foliage` because descriptor `tinted: true`; Faithful `jungle_leaves.png` bundled in 32x and 64x packs, tint not disabled. Shader foliage colour is fixed plains `#77AB2F` — jungle canopy renders plains-green, not `#30BB0B`; no per-biome tint, no border blending, no Fast-graphics mode. |
| Lighting | Opacity 1 → per-layer sky diffusion ✓ (shared leaves behaviour). |
| Piston | Push Destroy → `PistonBlockClass::Poppable`: destroyed, not pulled, not counted ✓ — but popped **without loot rolls** (piston outcome carries no drops for poppable blocks) ✗ vs §1.9. Waterlogged leaves leave air, not water ✗. |
| Sapling growth | Jungle sapling stage 1 grows an approximate small tree (`zc-behavior/src/sapling.rs`: trunk 4–6 jungle logs, blob canopy layers radius 2/2/1/1 with corner skips, leaves written d7 non-persistent then distance-maintained). No 2×2 mega detection or mega form, no branches, no vines, no cocoa (correct for 1×1 JE), canopy shape/heights approximate vs configured-feature data, clearance checks trunk column only. |
| Natural generation | None. `zc-terrain` biomes are Ocean/Plains/Forest/Desert/RockyHills with oak trees only; no jungle/bamboo/sparse jungle biome, no jungle tree/bush/fallen/abandoned-camp generation. Survival source of the first jungle sapling does not exist in-world (no wandering trader either); once obtained, the 1/40 loop is renewable but canopy-size-sensitive (§1.4). |
| Cocoa / vines | Neither block exists in `crates/`. No support predicate to get wrong yet; §1.7–1.8 are constraints on those waves. Leaf decay already emits neighbour updates, which is the hook vine support-loss needs. |
| Fire/compost/furnace | Data only: ignite/burn 30/60 in props, but no fire engine or lava ignition; no composter or `compost_chance` item field; no furnace, leaf litter block or smelting. Burned-leaves-drop-nothing is therefore untestable, not violated. |
| Tools/enchants | Hoes exist (wood/stone/iron/diamond/gold); no copper/netherite hoe, **no shears item** (`ToolTag::Shears` exists in registry only), no swords (sword-efficient 0.2 s missing), no enchantment context in `resolve_loot` (Fortune denominators and Silk Touch self-drop unimplemented; a future shears item held today would still roll chance loot instead of dropping the leaf). |
| Waterlogging | State axis exists and is preserved by distance updates, but contained-water mechanics do not: placement into water does not set w1, fluid engine ignores w1 cells, decay/break/piston-destroy of w1 leaves air instead of a water source, no bucket interaction, no swim/drown medium, no inner-water mesh. |
| Tests | **Zero tests name jungle_leaves** (grep across `crates/*/tests/`). Generic coverage only: oak leaves behaviour/lighting/meshing fixtures, UI variant-count formula, key-resolution guard (log forms + recipes — does not resolve leaves loot keys). The 1/40 denominator, species preservation, tile/tint and loot independence are unasserted. |

Clone traps recorded for neighbouring waves: the props arm matches
`key.contains("_leaves")` with an azalea exclusion, so azalea /
flowering azalea leaves added naively would silently get **no** leaf
props (blast/map/flammability/push) while the items loot arm
(`key.contains("_leaves")`, no exclusion) **would** roll sapling loot
for them via prefix search — the two substring predicates already
disagree. Descriptor `map_color` is duplicated by the props arm
(both 7 here); drift risk as with log species. `leaves_species_index`
returns 0 for non-leaves, safe only because meshing guards with
`is_leaves` first.

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = wrong in
specific systems, L = metadata/future systems.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Sapling drop | 2.5% (1/40), Fortune 1/36, 1/32, 1/24 [verify III] | 1/40 base ✓; Fortune absent | — / M |
| 2 | Sticks / apple | sticks 2% 1–2 independent; no apple | exact ✓ | — |
| 3 | Leaf item obtainment | shears or Silk Touch only | item exists, neither tool/enchant exists → survival-unobtainable | **H** |
| 4 | Natural source | jungle biomes, trees/bushes (oak leaves), camps | no jungle biome/generation at all | **H** |
| 5 | Tree forms | small to ~10, mega 2×2 to ~31 + branches | approximate small trunk 4–6 blob; no mega | **H** |
| 6 | Vines on canopy | natural trees + grown mega vine-covered; leaf faces support vines | no vine block | M (own wave) |
| 7 | Cocoa identity | jungle log forms only; **never leaves**; grown trees none | no cocoa; predicate constraint recorded §1.7 | M (own wave) |
| 8 | Waterlogged | contained source, left behind, bucket/swim/hydrate | state axis dormant; placement forces w0; removal leaves air | M |
| 9 | Tint | biome foliage, jungle `#30BB0B`, blended; icon `#48B518` | fixed plains `#77AB2F` everywhere | M |
| 10 | Piston destroy | loot rolls + water left | destroyed silently, air left | M |
| 11 | Fire | 30/60, lava-ignitable, burned = no drops | data landed, no engine | M |
| 12 | Compost / smelt | 30% compost; → leaf litter 0.1 XP | no composter/furnace/leaf litter | L |
| 13 | Mining speeds | hoe tiers + shears 0.05 + sword 0.2 | hoes only; no shears/swords/copper/netherite | M |
| 14 | Distance/decay/persistent | 1-tick propagation, d7 decay, placed persistent | landed species-generic ✓ (waterlogged decay → air, see 8) | — |
| 15 | Static row | 0.2/0.2, filter 1, full cube, map 7, Destroy | exact ✓ | — |
| 16 | Fast graphics | opaque option, culled inner faces | Fancy only | L |
| 17 | Explosion loot | table × 1/power decay | blast 0.2 ✓, drop decay absent (shared) | L |
| 18 | Tests | — | zero jungle-specific assertions | M |

One forward trap inside gap 8/14: viewer decay loot triggers on
`is_leaves(old) && new_state.is_air()`. When waterlogged decay is
fixed to leave a water source, that condition stops firing for w1
leaves and their decay loot silently disappears unless the trigger
becomes "leaves decayed" as an explicit outcome. Fix the trigger
with the waterlogging wave, not after.

## 4. Parity plan

Dependency order; steps 1–2 are jungle-specific, the rest are shared
systems this block consumes. Nothing here needs new state ids.

### Step 1 — pin the landed behaviour with tests (XS, do first)

Exact assertions, all currently unasserted:

- Registry: 370–397 round-trip `leaves_state(3, d, p, w)` /
  `leaves_props` for all 28; `JUNGLE_LEAVES == 394 == (3,7,false,false)`;
  props on every state: hardness/blast 0.2, opacity 1, map 7,
  ignite/burn 30/60, push Destroy, random_tick, drop None.
- Loot denominators with a scripted RNG: sapling roll bound is
  **40** (not 20 — the anti-clone pin), sticks bound 50 count 1–2,
  both succeeding together yields both items, apple never rolls for
  jungle across forced bounds, decay loot == mining loot table.
- Behaviour: jungle leaf touching jungle log → d1 after 1 tick;
  distance through mixed species (jungle–oak–log chain); bamboo
  block does not anchor; persistent d7 jungle leaf never decays;
  non-persistent d7 decays and species is preserved in the edit;
  diagonal-only contact does not support.
- Meshing/UI: all 28 states → tile 123 + Foliage tint; creative
  inventory contains 394 exactly once and no other 370–397 state.
- Negative identity (pre-registration for cocoa wave): a
  `cocoa_supports(id)` predicate, when it lands, is true for all 12
  jungle log-form states and false for all 28 jungle leaves states —
  write the test with the cocoa wave, cite this section.

### Step 2 — jungle tree placer exactness (`zc-trees`, shared design)

Replace the approximate blob with composable trunk×foliage placers
driven by Mojang configured-feature data (do not guess parameters):
small jungle (height range, canopy layers, corner rules), mega
jungle 2×2 (trunk, branch placer, canopy), SingleOrMega grower
semantics (incomplete square grows single; clearance rules per
form). Leaves written with computed distances (local BFS from trunk
cells) instead of d7-then-settle, `persistent=false`. Grown 1×1:
no vines, no cocoa. Grown mega: vine decoration hook (§1.8) once
vines exist; still no cocoa. Canopy leaf count per form is a
balance parameter because of the 1/40 rate (§1.4) — assert mean
canopy size against the configured feature, not just silhouette.

### Step 3 — jungle biomes + generation (terrain wave)

Jungle / bamboo jungle / sparse jungle biomes; small + mega +
fallen jungle trees with vine drapery on trunk and exposed leaves,
cocoa pods on trunk sides (age distribution from feature data),
jungle bushes with **oak** leaves (JE), abandoned camps in bamboo
jungle. This closes the survival source (gap 4) and is the only
step that makes the 2.5% rate observable in normal play.

### Step 4 — shears, Silk Touch, Fortune (items/enchantment wave)

Shears item (speed 15 on leaves → 0.05 s, durability, wool/vine
consumers), sword efficiency on leaves, enchantment context in
`resolve_loot`: shears-or-Silk → leaf item itself (no chance rolls),
Fortune denominators sapling 40/36/32/24 **[verify III from Mojang
loot data]**, sticks 50/45/40/30. Until this lands the leaf item,
composting and leaf-litter smelting are creative-only — say so in
the wave report rather than faking a drop.

### Step 5 — waterlogging mechanics (shared system)

Placement into a water source stamps w1 (sim placement hook beside
the persistent stamp); contained-source rules (no outflow for
leaves, hydration, concrete powder, bucket removal, swim/drown
medium); break/decay/piston-destroy leaves a water source; viewer
decay-loot trigger changed from "leaves→air edit" to an explicit
decay outcome in the same change (§3 trap).

### Step 6 — per-biome tint (shared with grass/leaves)

Per-vertex RGB tint + biome foliage provider into meshing; jungle
`#30BB0B`, sparse jungle `#3EB80F`, border blending; inventory icon
`#48B518`. Interim option if the biome wave is far: none honest —
a fixed jungle-green would break plains-placed jungle leaves, so
keep plains `#77AB2F` documented as placeholder until biome data
exists. Fast-graphics toggle rides the UI/settings wave.

### Step 7 — consumers: fire, composter, furnace, piston loot

Fire engine reads ignite/burn 30/60 + lava ignition, burned leaves
drop nothing; `compost_chance: 30` item field + composter;
furnace smelting jungle leaves → leaf litter (0.1 XP, needs leaf
litter block + XP channel); piston poppable destruction emits loot
outcomes (chance rolls, water left for w1) instead of silent air;
explosion loot decay 1/power shared with all loot tables.

### Step 8 — cocoa and vine waves (constraints, not leaf code)

Cocoa: support predicate species==jungle log forms only (§1.7),
age 0–2, facing, growth, drops; generation on natural trunks only.
Vines: 32-state face-bit block, support = full-cube movement-
blocking face **including leaves** [verify sturdy predicate],
spread rules + `doVinesSpread`, climbing/sprint/fall physics,
shears-only collection, generation drapery (natural jungle/mangrove/
swamp canopies, grown mega jungle), support-loss pop on leaf decay.
Jungle_leaves changes in those waves: none expected beyond tests.

## 5. Architecture notes

- **No descriptor change needed.** `sapling_denom` already expresses
  the one jungle-specific loot parameter; Fortune needs a
  denominator *table* per species (or a formula proven against
  Mojang data — 40/36/32/24 is not a clean function of 40, so store
  data, do not derive). Add `fortune_denoms: [u64; 4]` for sapling
  and sticks when enchantments land, jungle row pinned by test.
- **Substring predicates are the recurring trap** (props arm vs loot
  arm already disagree on azalea, §2). Leaves identity should be
  `leaves_props(id)` / descriptor lookup everywhere; key-prefix
  matching is what would let cocoa attach to leaves or azalea roll
  jungle loot. Migrate the two `_leaves` substring arms to
  descriptor-driven checks in the azalea wave at the latest.
- **Decay loot belongs in the behavior outcome**, not viewer edit
  sniffing (§3 trap): `BehaviorOutcome.drops` already exists for
  sapling pops; leaves decay should emit loot intent (pos + old
  state) there so waterlogged decay, piston destruction and future
  composition roots all resolve the same table.
- **Tree placer is the balance-critical piece**, not the leaf row:
  canopy size × 1/40 decides sapling renewability. Configured-
  feature data or explicitly-labelled approximation; never tune
  canopy size to make 2.5% "feel" like 5%.

## 6. Open questions for owner

1. **`--` scope:** recommend `--` once step 1 tests land, with
   biome/generation, mega placer, vines, cocoa, shears/Fortune,
   waterlogging mechanics, biome tint and fire/compost/furnace as
   recorded shared deferrals — consistent with sibling log/wood
   recommendations. The alternative (hold for jungle biome loop)
   keeps every leaves species unmarked behind one terrain wave.
2. **Fortune III 1/24 [verify]:** accept Wiki pattern now, or pull
   Mojang loot-table data in the enchantment wave before encoding?
   Recommendation: pull data; denominators are exactly the kind of
   number that drifts.
3. **Approximate small-tree canopy** until `zc-trees`: keep current
   blob (renewability roughly small-tree-like) or prioritise exact
   jungle placer ahead of other species because of the 1/40 balance
   sensitivity? Recommendation: exact placer with the mega form in
   one jungle-tree wave; do not hand-tune the blob meanwhile.
4. **Fast graphics:** Fancy-only (current) vs settings toggle later
   (shared with oak_leaves §6). Recommendation unchanged: toggle in
   UI wave, Fancy default.

## 7. Size estimate

Jungle-specific: step 1 tests XS; step 2 jungle placer M (inside
`zc-trees` L); step 3 jungle biomes/generation L (terrain wave).
Shared prerequisites: shears/enchantments M, waterlogging M–L,
per-biome tint L, fire/compost/furnace consumers M, cocoa S–M,
vines M. The block row itself is done; everything above is the
jungle ecosystem and shared systems it waits on.
