# dark_oak_leaves — deep analysis and exact-parity plan

Status: studied; block row landed in the leaves-families wave
(`2db6686`, registry states 454–481), apple flag landed in
`00a9ed5`. Java Edition is the target unless stated. Sources:
PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Dark Oak
Leaves", "Leaves", "Dark Forest" (accessed 2026-12-25),
`docs/blocks/analysis/oak_leaves.md` (shared leaves mechanics),
`docs/blocks/analysis/dark_oak_sapling.md` (MegaOnly grower,
2x2 tree), sibling leaves analyses (spruce/birch fixed tint,
cherry untinted), and the current ZaCraftntion code cited inline.
HEAD at analysis time: `ba14cd0`.

## 0. Verdict in one paragraph

The three dark-oak-specific verifications all pass. **Apple
0.5% (1/200) is real** — dark oak is, with oak, one of only two
apple-dropping leaves; the Wiki drop table, the generic "Leaves"
table, and the decay prose all agree, and the descriptor now
carries `apple: true` for exactly oak + dark_oak, so mined and
decayed loot roll sapling 5% / sticks 2% / apple 0.5%
independently, Fortune-0 exact. **Tint is `LeavesTint::Biome`** —
dark oak is biome-coloured like oak/jungle/acacia/mangrove, *not*
a fixed dark green: the "dark" in the name is canopy shading
plus the dark-forest grass modifier, while its foliage colour in
its home biome is forest `#59AE30`, the same as ordinary forest.
Our classification is right; the value is not yet — the shader
applies plains `#77AB2F` everywhere, so dark oak (and every
biome-tinted leaf) renders too bright yellow-green outside
plains, and the inventory colour should be `#48B518`. **Map
colour 7 PLANT** is stored in descriptor and props arm and both
agree. What is missing is the entire survival loop, sharper here
than for any sibling: no dark forest biome, no woodland mansion,
and the MegaOnly sapling correctly parks at stage 1 alone but a
complete 2x2 also grows nothing, so even four creative-fed
saplings cannot produce a tree. Shared leaves deferrals
(waterlogging mechanics, shears/Silk/Fortune, fire, compost,
leaf-litter smelting, Fast graphics) apply unchanged.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:dark_oak_leaves`, block + item, stack 64 | dump + Wiki |
| Hardness / blast resistance | 0.2 / 0.2 | dump (`resistance`) + Wiki |
| Light filtering | `filterLight = 1`, diffuses sky light per layer | dump + Wiki |
| Collision / shape | full cube despite visual holes | dump `boundingBox: block` |
| Waterloggable | yes | dump states + Wiki |
| Flammable | ignite 30, burn 60; catches fire from lava | Wiki infobox (30) + fire table via oak_leaves.md |
| Map colour | **7 PLANT** (JE; BE uses foliage tint on maps) | Wiki infobox |
| Note-block instrument | default (harp) | Wiki |
| Push reaction | DESTROY; not sticky/slime/honey dragged | Wiki |
| Compost | 30% to raise level by 1 (≈3.05 bone meal per stack) | Wiki |
| Sound type | generic leaves | Wiki (no dedicated type, unlike cherry) |
| Tags | block: `leaves`, `mineable/hoe`; item: `leaves` | Wiki data values via oak_leaves.md |
| Renewable | yes (trees), but only through the 2x2 loop (§1.5) | Wiki |

Dump row (26.1 and 1.21.11 identical): block id 94, states
420–447, default 447 (`distance=7, persistent=false,
waterlogged=false`), material `leaves;mineable/hoe`,
`drops: []` because the loot is conditional — the Wiki table in
§1.3 is authoritative, as with oak.

### 1.2 Block states — 28, shared leaves mechanics

`distance` 1–7 × `persistent` × `waterlogged`, identical
semantics to oak (oak_leaves.md §1.2–1.4): taxicab distance to
the nearest `prevents_nearby_leaf_decay` block (any log/wood
form, stripped or not; bamboo excluded), recomputed 1 tick
after a neighbour change and propagating one leaf-step per tick
(observer-detectable), player-placed = `persistent=true` and
never decays, random-tick decay only at
`distance=7 && !persistent`, waterlogged leaves hold a contained
source that does not flow out (JE) and is left behind on
break/decay/piston-destroy. Distance maintenance is
species-blind: dark oak leaves count toward oak distance and
vice versa, and any species' log anchors any species' leaves —
relevant because dark forest also generates oak and birch whose
canopies interleave with the dark oak canopy.

### 1.3 Breaking and drops — the apple verification

Hardness 0.2; hoe is the efficient tool (wooden 0.15 s, stone/
copper 0.1, iron/diamond/netherite/golden 0.05), shears 0.05,
sword 0.2, hand 0.3. The leaf item itself drops **only** with
shears or Silk Touch. Otherwise three independent rolls,
identical for decay (Fortune 0 column); burned leaves drop
nothing; explosion loot subject to 1/power drop decay:

| Drop | Fortune 0 | I | II | III |
|---|---|---|---|---|
| 1 dark oak sapling | 5% (1/20) | 6.25% (1/16) | 8.33% (1/12) | 10% (1/10) |
| 1–2 sticks | 2% (1/50) | 2.22% (1/45) | 2.5% (1/40) | 3.33% (1/30) |
| 1 apple | **0.5% (1/200)** | 0.556% (1/180) | 0.625% (1/160) | 0.833% (1/120) |

Apple provenance, since this was the flagged `[verify]` item
from the leaves wave: the "Dark Oak Leaves" page drop table,
its decay paragraph ("yielding 1 dark oak sapling 5% (1/20) of
the time, 1-2 sticks 2% of the time, and 1 apple 0.5% (1/200)
of the time"), and the generic "Leaves" table row "Apples —
Oak and Dark Oak Leaves — 0.5% (1/200)" all state the same
rate. It is not an oak-clone error in either direction: copying
oak loot to dark oak is correct *including* the apple, and
copying it to any other species would invent apples. The three
rolls are independent — one leaf can drop sapling + sticks +
apple together. Smelting dark oak leaves yields **leaf litter**
(0.1 XP) in current versions; leaves are not fuel. Note the
balance coupling: 5% sapling return against a 4-sapling
planting cost (§1.5) means a harvested canopy must yield
≥80 leaves in expectation just to replant one tree — canopy
size in the exact placer is balance-critical, not cosmetic.

### 1.4 Rendering: biome tint, and where the "dark" actually comes from

Dark oak leaves are **biome-coloured** — greyscale texture ×
foliage colormap, in the same set as oak/jungle/acacia/mangrove
(and vines). They are not fixed-colour like spruce (`#619961`)
or birch (`#80A755`), and not pre-coloured like cherry/pale.
Reference values (Wiki biome-colour table): plains `#77AB2F`,
forest / flower forest / **dark forest `#59AE30`**, jungle
`#30BB0B`, swamp `#6A7039`, badlands `#9E814D`; inventory
`#48B518` (JE). Two traps follow:

1. **Do not invent a fixed dark-green tint.** Dark forest
   foliage is `#59AE30`, identical to ordinary forest. The
   biome's darkness comes from the closed canopy blocking sky
   light (hostiles spawn under it at noon) and from the *grass*
   modifier (forest grass masked and averaged with `#28340A`
   to `#507A32`) — grass only, not foliage. A `Fixed(dark)`
   descriptor row would be wrong in every biome including home.
2. **Plains value ≠ home value.** Rendering dark oak at plains
   `#77AB2F` in a future dark forest is visibly too bright and
   yellow; the correct home multiplier is `#59AE30`. This is
   the shared per-biome-tint gap, but dark oak is the species
   whose entire identity is judged against it.

One texture all faces, cutout alpha; Fancy draws the holes and
inner faces, Fast renders opaque and culls inter-leaf faces
(shared leaves behaviour). The Wiki also documents a snowy
white-fade for leaves in cold biomes during snowfall
`[verify version scope before implementing — recent feature,
absent from the 1.21.11-era sibling analyses]`.

### 1.5 Source chain — MegaOnly, the sharpest loop break

Natural: dark oak trees in dark forests (dense 2x2-trunk
canopy, broad flat top, horizontal branch logs; oak, birch and
huge mushrooms also generate there), plus dark oak leaves as a
building material in woodland mansions. Sapling-grown: **2x2
only** — a single dark oak sapling (or incomplete/mixed square)
never grows, parks at stage 1, and silently eats bone meal;
four saplings in a square grow the mega tree (dark_oak_sapling.md
§1.4). There is no small-tree fallback, unlike spruce/jungle.
Consequences for parity sequencing: the leaves cannot be
survival-sourced until at least one of {dark forest worldgen,
woodland mansion, 2x2 mega placer + a first-sapling source}
lands, and the renewable loop needs the mega placer regardless
because each tree consumes four saplings. Wandering-trader
sapling trade `[verify]` before claiming dark forest is the
only first source.

## 2. ZaCraftntion today (HEAD `ba14cd0`)

| Aspect | State in code |
|---|---|
| States | 28 contiguous, 454–481 (`LEAVES_SPECIES[6]`, base 454 = d1.p0.w0; `DARK_OAK_LEAVES` const 478 = d7.p0.w0 item/default state). Keys `zc:dark_oak_leaves/d{d}.p{p}.w{w}`. Decode/encode generic via `leaves_props`/`leaves_state`. |
| Static row | `leaves_def`: hardness 0.2, opacity 1, cutout, FullCube, collision, hoe. Props arm (`_leaves` contains, azalea excluded): blast 0.2, map 7 (non-cherry branch), sound `Leaves`, ignite/burn 30/60, random_tick, push Destroy, spawn_surface false, drop None (loot table). All match §1.1. |
| Descriptor | `sapling_item: zc:dark_oak_sapling`, `sapling_denom: 20`, `tint: LeavesTint::Biome`, `apple: true`, `map_color: 7`. Apple set is exactly {oak, dark_oak} across all nine rows. |
| Loot | `zc-items` species arm: sapling 1/20, sticks 1/50 for 1–2, apple 1/200 gated on `sp.apple` — exact §1.3 Fortune-0, independent rolls, decay loot = mined loot via viewer edit resolution. Item row `zc:dark_oak_leaves` → state 478, stack 64. Creative inventory: one entry (478), variants hidden semantically. **Apple 0.5% verified end-to-end.** Stale comment in the loot arm still says "apple oak-only 0.5%" — code is right, comment predates `00a9ed5`. |
| Tint | `LeavesTint::Biome` → `TintChannel::Foliage` all faces (`zc-meshing/src/tiles.rs:547`). Tile 126, Faithful 32x+64x bundled, measured greyscale (mean opaque RGB ≈151,151,151 at 32x, ≈157,158,157 at 64x; 748/1024 and 2639/4096 opaque) — correctly expects the multiply. Shader channel 2 is a single plains value `#77AB2F` (`shader.wgsl:76`): correct in plains, wrong in forest/dark forest (`#59AE30`) and everywhere else; no per-biome tint, no border blending, inventory icon gets no `#48B518` treatment. Classification right, value single-biome. |
| Map colour | 7 in descriptor **and** props arm; they agree, but descriptor `map_color` has no consumer — props arm is the authority, descriptor is documentation. Same drift class flagged in cherry/birch analyses. |
| Behaviour | Generic: distance recompute through any leaves, anchor `is_log` (any #logs form, bamboo excluded), 1-tick propagation, random-tick decay d7 non-persistent with stale-distance guard, species preserved on update (`zc-behavior/src/leaves.rs`, header comment still says "Oak leaves"). Placed persistent d7 (`zc-sim` interaction). Decay to air even when waterlogged (recorded deviation). |
| Growth source | Dark oak sapling stage-1 (state 201) is **absent** from `tree_for_sapling` — single correctly parks forever, matching MegaOnly. But there is no 2x2 detection or mega placer either, so a complete square also grows nothing: the renewable loop is fully open, worse than Single species whose approximate trees at least close it. No bone meal item to eat, so that MegaOnly tell is untestable. |
| Worldgen | 5 biomes (Ocean/Plains/Forest/Desert/RockyHills), oak trees only (`zc-terrain`). No dark forest, no woodland mansion, no huge mushrooms. First dark oak sapling is creative/`/give`-only in survival, and four of them still cannot grow. |
| Shared absences | Waterlogging mechanics (state exists; placement forces w0, decay → air not water), shears item/Silk/Fortune (loot has no enchantment context), fire engine (30/60 inert, burned-drop suppression untestable), composter (no compost field), furnace (no leaf-litter smelt), Fast graphics mode, explosion drop decay, particle system (falling leaves), audio consumer for sound groups. Zero tests name `dark_oak_leaves`/`DARK_OAK_LEAVES`. |

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = wrong
in specific systems, L = metadata/future systems.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Apple roll | 0.5% (1/200), oak + dark oak only, decay = mined | `apple: true`, 1/200 independent roll ✓ (stale "oak-only" comment) | L (comment) |
| 2 | Sapling/sticks loot | 5% (1/20), sticks 2% 1–2 | exact Fortune-0 ✓ | — |
| 3 | Tint classification | biome foliage colormap | `LeavesTint::Biome` → Foliage channel ✓ | — |
| 4 | Tint value | per-biome; dark forest `#59AE30`, inventory `#48B518` | plains `#77AB2F` everywhere, no inventory tint | M (H once dark forest exists) |
| 5 | Map colour | 7 PLANT | 7 both encodings ✓ (descriptor copy unconsumed) | L (drift) |
| 6 | States/distance/decay/persistent | 28, 1-tick propagation, d7 decay | generic system, species-preserved ✓ | — |
| 7 | Survival source | dark forest canopy + woodland mansion | neither biome nor structure; creative-fed | **H** (loop open) |
| 8 | Renewable loop | 2x2 saplings → mega tree, ≥80-leaf canopy economics | single parks ✓ but 2x2 grows nothing | **H** (loop open) |
| 9 | Tree shape | 2x2 trunk ~6–9, broad flat canopy, branch logs | no placer at all | M (`zc-trees` scope) |
| 10 | Shears/Silk/Fortune | leaf item only via shears/Silk; Fortune table §1.3 | item unobtainable in survival; rates frozen at Fortune 0 | M (shared) |
| 11 | Waterlogged | contained source, left behind on removal | state only; placement w0, decay → air | M (shared) |
| 12 | Compost 30% / smelt → leaf litter | yes / yes | no composter, no furnace, no fields | L (shared) |
| 13 | Fire 30/60, lava ignition, burned = no drops | yes | data landed, no fire engine | M (shared) |
| 14 | Snowy white-fade, falling-leaf particles | documented `[verify version]` / yes | no weather tint, no particle system | L (shared) |
| 15 | Fast graphics | opaque option, inter-leaf culling | Fancy only | L (owner choice) |

## 4. Parity plan

Dependency order; steps 1–2 are dark-oak-specific and small,
the rest ride shared systems already scoped elsewhere.

1. **Pin the apple + tint classification in tests, fix stale
   comments** (XS): assertions in §5, plus correct the loot-arm
   comment ("apple oak + dark oak"), the `leaves.rs` header
   ("Leaves", not "Oak leaves"), and the `leaves_tint` doc
   comment (returns the enum, not "true when tinted"). Same
   pass: consume descriptor `map_color` in the props arm or
   delete the field — decide once for all nine species.
2. **Per-biome foliage tint** (shared, M; dark oak is the
   acceptance case): per-vertex RGB or biome-provider channel
   replacing the single shader value, foliage table at minimum
   plains `#77AB2F` / forest+dark-forest `#59AE30` / jungle
   `#30BB0B` / swamp `#6A7039` / badlands `#9E814D`, border
   blending, inventory `#48B518` for biome-tinted leaves.
   Explicitly **not** a dark-oak `Fixed` row (§1.4 trap 1) and
   not the grass modifier `#507A32` applied to foliage.
   Spruce/birch fixed channels and cherry/pale None must be
   untouched by the sweep.
3. **2x2 mega placer + MegaOnly grower** (`zc-trees`, H for the
   loop): grower kind in the sapling descriptor (Single /
   SingleOrMega / MegaOnly — dark + pale), 2x2 square detection
   (any complete sub-square of a larger patch, mixed species
   refuses), 2x2 trunk with branch logs and broad flat canopy
   from Mojang configured-feature data, not hand-tuned —
   canopy leaf count is the sapling-economics knob (§1.3).
   Single/incomplete stays parked at stage 1 (already correct);
   bone meal, when it lands, is eaten without growth.
4. **Dark forest biome + woodland mansion** (worldgen, H for
   first source): dense dark oak canopy with oak/birch/huge
   mushroom mix, grass modifier `#507A32` (grass only),
   foliage `#59AE30`, daytime hostile spawning under canopy as
   a light-level consequence, mansion as structure scope.
   Until then the block is creative-supplied and `--` criteria
   should say so.
5. **Shared leaves systems** as scoped in oak_leaves.md and the
   wave 14–16 report: waterlogging mechanics, shears/Silk/
   Fortune loot context (denominators §1.3), fire engine with
   burned-drop suppression, composter (`compost_chance` item
   field, 30%), furnace leaf-litter recipe, Fast graphics
   owner call, explosion drop decay, falling-leaf particles,
   snowy fade `[verify version scope first]`.

## 5. Tests to pin

- Loot: forced-RNG boundaries — sapling at denom 20, sticks
  1–2 at denom 50, **apple at denom 200**; all three together
  possible in one roll set; negative sweep: every other species
  except oak never produces apple over forced rolls (the
  anti-clone assertion); decay loot = mined loot for state 478.
- Descriptor: `apple` true exactly for {oak, dark_oak};
  `tint == LeavesTint::Biome` for dark_oak (explicitly not
  Fixed/None — the name trap); `sapling_denom == 20` (not
  jungle's 40); all 28 states props `map_color == 7`,
  blast 0.2, push Destroy, ignite/burn 30/60.
- Tint/meshing: `tint_for_face` = Foliage on all 6 faces for
  454–481; tile 126 mean colour greyscale (R≈G≈B) in both packs
  so a pre-coloured tile swap fails loudly; once per-biome tint
  lands, dark-forest sample = `#59AE30` and plains sample =
  `#77AB2F` for the same state.
- Behaviour: canopy anchored only by a horizontal dark oak
  branch log does not decay; trunk removed → distance cascade
  → decay drops dark oak sapling/sticks/apple only; placed
  dark oak leaves (persistent) beside no log never decay;
  dark oak leaves contribute distance to neighbouring oak/birch
  leaves and vice versa (dark-forest canopy interleave).
- Growth (once placer lands): single stage-1 sapling never
  grows over forced random ticks; complete 2x2 grows 2x2 trunk
  + dark oak leaves only, leaves non-persistent; 3-of-4 and
  mixed-species squares refuse; harvested canopy sapling yield
  sanity vs the 4-sapling cost.

## 6. Owner questions

1. `--` scope: recommend holding until at least the 2x2 mega
   placer or dark forest source lands — loot/tint-class/map
   parity alone makes this a correct biome-tinted cube with an
   apple roll, but the block's loop (4 saplings → canopy →
   5% return) is entirely in the deferred systems, sharper
   than Single species. Decide once for all leaves vs dark oak
   specifically.
2. Per-biome tint ordering: before dark forest worldgen (so
   the biome is judged at `#59AE30` from day one) or folded
   into the biome wave? Recommend before — otherwise the first
   dark forest screenshot is judged at plains brightness and
   the canopy-density/light work gets misread.
3. Descriptor `map_color`: consume it in props (single
   authority, preferred) or delete the field? (Inherited from
   cherry/birch analyses; dark oak adds no new evidence.)

## 7. Uncertainty

- Apple 0.5% is Wiki-verified three ways (species table, decay
  prose, generic Leaves table) and consistent across Fortune
  columns; dump has no loot tables, so a Mojang data-generator
  loot pull remains the final authority, as with all loot.
- Foliage values (`#59AE30` dark forest, `#48B518` inventory)
  are Wiki biome-colour table values; exact colormap sampling/
  blending at biome borders `[verify]` against client behaviour
  when per-biome tint is implemented.
- Snowy white-fade: documented on the current Wiki page;
  version scope `[verify]` before treating as parity debt —
  sibling analyses at 1.21.11 scope do not list it.
- Mega tree exact parameters (trunk height distribution,
  branch/canopy placement) need Mojang configured-feature data
  per dark_oak_sapling.md; do not hand-tune canopy size, it
  sets the sapling economy.
- Wandering-trader dark oak sapling trade: `[verify]` before
  claiming dark forest/mansion are the only survival sources.
