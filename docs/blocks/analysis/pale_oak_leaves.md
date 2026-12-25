# pale_oak_leaves — deep analysis and exact-parity plan

Status: studied; block row landed in the leaves-families wave
(`2db6686`, registry states 482–509), tint enum landed in
`00a9ed5`. Java Edition is the target unless stated. Sources:
PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Pale Oak
Leaves" and "Pale Oak" (accessed 2026-12-25),
`docs/blocks/analysis/oak_leaves.md` (shared leaves mechanics),
`docs/blocks/analysis/cherry_leaves.md` (the other untinted
species), `docs/blocks/analysis/stripped_pale_oak_wood.md`
(creaking-heart identity), and the current ZaCraftntion code cited
inline. HEAD at analysis time: `ba14cd0`.

## 0. Verdict in one paragraph

Two of the three pale-specific verifications pass and one fails.
**Untinted: correct.** `LEAVES_SPECIES[7].tint = LeavesTint::None`,
so `tint_for_face` returns `TintChannel::None` for all 28 states
and the pre-coloured Faithful tile (measured mean opaque RGB
117,122,115 at 32x, 119,124,116 at 64x — desaturated gray-green,
not greyscale) renders as-is in every biome, exactly like
Minecraft's always-gray canopy. **Loot: correct** — pale oak
sapling 5%, sticks 2%, no apple. **Map colour: wrong.** Minecraft
is **6 METAL** (rgb 167,167,167); ours stores **7 PLANT** in both
encodings (descriptor `map_color: 7` and the props arm's
non-cherry default), so the two copies agree with each other and
both disagree with the game — the cherry analysis's drift warning
inverted: here the duplication hid a wrong value instead of
risking divergence, and the descriptor field still has no
consumer. **Sound: generic where Minecraft is specific-ish** —
pale oak leaves use the `grass` sound type (like oak/spruce/
birch/jungle/acacia/dark oak/mangrove; only cherry leaves have a
dedicated type), ours assigns `SoundGroup::Leaves` to every
species, so the data is wrong for seven species and right for
none, though no audio consumer exists yet. Beyond the row,
everything pale-specific is absent: no pale garden biome, no
2×2 mega placer (the sapling correctly parks at stage 1 forever,
so this canopy is survival-unreachable twice over), no pale
hanging moss under natural canopies, no creaking heart/creaking/
resin, and no gray falling-leaf particles. Pale oak leaves are
**not a flower** for bees — they are the standing counterexample
that untinted ≠ flower (cherry_leaves.md §1.6); do not let a
future `is_flower` flag derive from `LeavesTint::None`.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:pale_oak_leaves`, block + item, stack 64 | dump + Wiki |
| Hardness / blast resistance | 0.2 / 0.2 | dump (`resistance`) + Wiki |
| Light filtering | `filterLight = 1`, diffuses sky light per layer | dump + Wiki |
| Collision / shape | full cube despite visual holes | dump `boundingBox: block` |
| Waterloggable | yes | dump states + Wiki |
| Flammable | ignite 30, burn 60; catches fire from lava | Wiki infobox (30) + fire table via oak_leaves.md |
| Map colour | **6 METAL** (rgb 167,167,167) | Wiki infobox; Leaves article map list (7 PLANT / 20 COLOR_PINK / **6 METAL** / 28 / 15 / 18) |
| Note-block instrument | default (harp) | Wiki |
| Push reaction | DESTROY; not sticky/slime/honey dragged | Wiki |
| Compost | 30% to raise level by 1 (≈3.05 bone meal per stack) | Wiki |
| Sound type | `grass` (break/place vol 1.0 pitch 0.8, hit 0.25/0.5, fall 0.5/0.75, step 0.15/1.0) — **not** a dedicated pale type | Wiki sound table (`block.grass.*`) |
| Tags | block: `leaves`, `mineable/hoe`, `lava_pool_stone_cannot_replace`; item: `leaves` | Wiki data values |
| Renewable | yes (trees) | Wiki |

Dump row (26.1 and 1.21.11 identical): block id 95, states
448–475, default 475 (`distance=7, persistent=false,
waterlogged=false`), material `leaves;mineable/hoe`, `drops: []`
because the loot is conditional — the Wiki table in §1.4 is
authoritative, as with oak/cherry. The dump has no map colours,
which is how 7 PLANT (the majority-species value, cloned from
the oak row) shipped unchallenged: pale is one of only three
leaves species off the 7 default (cherry 20, pale 6, mangrove
28 [verify mangrove row separately]).

### 1.2 Block states — 28, shared leaves mechanics

`distance` 1–7 × `persistent` × `waterlogged`, identical semantics
to oak (oak_leaves.md §1.2–1.4): taxicab distance to the nearest
`prevents_nearby_leaf_decay` block (any log/wood form, stripped
or not, any species; bamboo excluded), recomputed 1 tick after a
neighbour change and propagating one leaf-step per tick
(observer-detectable), player-placed = `persistent=true` and
never decays, random-tick decay only at `distance=7 &&
!persistent`, waterlogged leaves hold a contained source that
does not flow out (JE) and is left behind on break/decay/
piston-destroy. Distance maintenance is species-blind: pale
leaves count toward oak distance and vice versa, and any
species' log anchors any species' leaves — including a pale
canopy anchored only by the horizontal branch logs of its own
tree, and including the creaking heart's enclosing pale logs
(the heart itself is not a log and anchors nothing).

### 1.3 Rendering: fixed gray, never tinted, never snow-white

Pale oak leaves are **not biome-tinted** — "always colored gray
regardless of the biome they are placed in" (Wiki), one of two
pre-coloured canopies with cherry. They also **do not become
white during snowfall** (Wiki) — no snowy state, no texture
swap; snow rests on top as its own layer, and the gray is
already near the snow value, which is presumably why Mojang
exempted both untinted species. One texture all faces, cutout
alpha; Fancy draws holes and inner faces, Fast renders opaque
and culls inter-leaf faces (shared leaves behaviour; Wiki lists
separate fast renders for this block). Historical note: at the
Minecraft Live 2024 reveal the leaves *were* biome-tinted; the
shipped game is not — do not "fix" toward the reveal footage.
The Faithful tile is pre-coloured (mean above; 212/1024 and
841/4096 transparent), so `LeavesTint::None` is the only correct
mode: `Biome` would green it, `Fixed` would double-multiply a
coloured texture toward black-gray.

### 1.4 Breaking and drops

Hardness 0.2; hoe is the efficient tool (wooden 0.15 s, stone/
copper 0.1, iron/diamond/netherite/golden 0.05), shears 0.05,
sword 0.2, hand 0.3. The leaf item itself drops **only** with
shears or Silk Touch. Otherwise two independent rolls, identical
for decay (Fortune 0 column); burned leaves drop no saplings;
explosion loot subject to 1/power drop decay:

| Drop | Fortune 0 | I | II | III |
|---|---|---|---|---|
| 1 pale oak sapling | 5% (1/20) | 6.25% (1/16) | 8.33% (1/12) | 10% (1/10) |
| 1–2 sticks | 2% (1/50) | 2.22% (1/45) | 2.5% (1/40) | 3.33% (1/30) |

No apple — that roll is oak + dark oak only (dark settled by
spruce/birch_leaves.md). Smelting pale oak leaves yields **leaf
litter** (0.1 XP); leaves are not fuel. The 5% sapling rate has
a pale-specific consequence: a grown tree needs **four**
saplings (2×2, §1.6), so replacing one tree from its own canopy
needs ≈80 decayed leaves in expectation, double the single-
sapling species' ≈20 — canopy leaf count is balance-critical
for the mega placer, same warning as jungle's 1/40.

### 1.5 Falling-leaf particles, and what does not hang here

Since 1.21.4 (24w44a) pale oak leaves emit falling-leaf
particles underneath the block, always gray like the block
(Wiki). Unlike cherry's, nothing says pale's are more frequent
or differently textured beyond colour — assume the generic
falling-leaves particle tinted gray `[verify particle type/
rate against decompiled client if particle parity is scored]`.
Purely client-side ambience: places nothing, drops nothing.

The pale-specific canopy decoration is **pale hanging moss**,
which generates hanging from the underside of natural pale
canopies (and on logs) in pale gardens. Two separations to
pin: (1) sapling-grown pale oaks have **no** hanging moss, no
heart, no eyeblossom, no resin — "player grown pale oak trees
grow without any decorations" (Wiki), so the mega placer must
not decorate; (2) hanging moss is a worldgen attachment, not a
leaves state or a decay/particle output — a decaying canopy
must never spawn it. Eyeblossoms and pale moss blocks/carpet
are pale-garden ground decoration, likewise never canopy
output.

### 1.6 Source chain: MegaOnly, pale garden only

Natural: pale oak trees in pale gardens (dark-oak-like 2×2
trunk, irregular branch logs, similar canopy, hanging moss;
dense enough for daytime hostile spawns), plus abandoned camps
in pale gardens. Each natural tree has a 20% chance to contain
a creaking heart [10% conflict flagged in
stripped_pale_oak_wood.md — verify before worldgen]. Grown:
**four saplings in a 2×2 grid only** — a lone pale sapling
never grows (MegaOnly, like dark oak). Clearance: 3×3 column
≥7 above the northwestern sapling (8 incl. sapling), plus 5×5
column for the next 3 layers of final height; no base
clearance (2×2 hole 1 deep still grows). Grown trees are
decoration-free (§1.5). Wandering trader sells the sapling
`[verify trade table]` — the only non-garden survival source,
and still four purchases per tree. There is no bee-nest route:
pale is not in the oak/birch/cherry nest set and its leaves are
not a flower (§0), so no nest ever generates in this canopy.

## 2. ZaCraftntion today (HEAD `ba14cd0`)

| Aspect | State in code |
|---|---|
| States | 28 contiguous, 482–509 (`LEAVES_SPECIES[7]`, base 482 = d1.p0.w0; `PALE_OAK_LEAVES` const 506 = d7.p0.w0 item/default state). Keys `zc:pale_oak_leaves/d{d}.p{p}.w{w}`. Decode/encode generic via `leaves_props`/`leaves_state`. |
| Static row | `leaves_def`: hardness 0.2, opacity 1, cutout, FullCube, collision, hoe. Props arm (`_leaves` contains, azalea excluded): blast 0.2, **map 7 (wrong, §1.1)**, sound `Leaves`, ignite/burn 30/60, random_tick, push Destroy, spawn_surface false, drop None (loot table). |
| Tint | Descriptor `tint: LeavesTint::None` → `TintChannel::None` all faces (`zc-meshing/src/tiles.rs:547–551`). Tile 127, Faithful 32x+64x bundled, pre-coloured gray-green (means §0), cutout holes present. Pack `[tint]` has no pale entry and needs none: vertex tint is already None. **Untinted verified end-to-end.** |
| Map colour | **7 in both encodings, both wrong** (Minecraft 6 METAL). Descriptor `map_color: 7` has no consumer; props arm hardcodes cherry-20-else-7. Unlike cherry (20/20 agree), here agreement is the failure mode — the value was cloned from oak and the duplication made it look reviewed. Fix is one line in each place, or consume the descriptor (preferred, cherry plan step 1). |
| Sound | `SoundGroup::Leaves` for all species; Minecraft pale = `grass` type, cherry = dedicated `cherry_leaves`, other seven = `grass`. No audio consumer, but the enum currently cannot express the truth for any species. Cheapest correct data: map non-cherry leaves to existing `SoundGroup::Grass` in the props arm, add `CherryLeaves` when cherry's step lands; or keep `Leaves` as a documented alias of grass in the audio wave. Decide once, all species. |
| Behaviour | Generic: distance recompute through any leaves, anchor `is_log` (any #logs form, bamboo excluded), 1-tick propagation, random-tick decay d7 non-persistent with stale guard, species preserved (`zc-behavior/src/leaves.rs`). Placed persistent d7 (`zc-sim`). Decay loot resolved by viewer like mined loot. All species-correct for pale. |
| Loot | Species table: pale sapling denom 20 (5%), sticks 2% 1–2, `apple: false` — exact §1.4 Fortune-0. Item row `zc:pale_oak_leaves` → state 506, stack 64. Creative inventory: one entry (506 in the UI base-state list), variants hidden semantically. |
| Growth source | **None, correctly parked**: `tree_for_sapling` has no pale arm (state 202 stage-1 returns None), matching MegaOnly single-sapling behaviour — but the 2×2 mega placer that should answer a 2×2 square does not exist, so even four saplings grow nothing. No pale garden in `zc-terrain` (5 biomes, oak only), no camps, no trader. Canopy is creative/`/give`-only, and the 5% sapling loop cannot start. |
| Decorations | No pale hanging moss, eyeblossom, pale moss, creaking heart/creaking/resin anywhere in `crates/`. Correctly absent from growth (there is no growth); must stay absent from the future placer (§1.5). |
| Particles | No particle system at all; gray falling leaves absent with every species'. |
| Shared absences | Waterlogging mechanics (state exists; placement w0, decay → air not water), shears/Silk/Fortune, fire engine (30/60 inert), composter (no compost field), furnace (no leaf-litter smelt), Fast graphics, explosion drop decay, audio consumer. |

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = wrong
in specific systems, L = metadata/future systems.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Untinted fixed gray, never snow-white | never biome-tinted | `LeavesTint::None`, pre-coloured tile, no tint channel ✓ | — |
| 2 | Map colour | **6 METAL** | **7 PLANT in descriptor and props arm** | M (wrong on every map; one-line fix ×2) |
| 3 | Sound type | `grass` | generic `Leaves` (all species; cherry also wrong, differently) | L (no audio consumer; enum can't express truth) |
| 4 | States/distance/decay/persistent | 28, 1-tick propagation, d7 decay | generic system, species-preserved ✓ | — |
| 5 | Loot Fortune-0 | sapling 5%, sticks 2%, no apple | exact ✓ | — |
| 6 | Survival source | pale garden + camps (+ trader sapling) | no garden; creative-fed | **H** (loop open) |
| 7 | Grown tree | 2×2 MegaOnly, NW-anchored clearance, decoration-free | single correctly parks; 2×2 grows nothing (no mega placer) | **H** (with #6, canopy unreachable) |
| 8 | Hanging moss / heart / eyeblossom | natural canopy/garden decoration; never from growth | absent entirely | M (worldgen scope; growth negative must be pinned when placer lands) |
| 9 | Falling particles | gray, under canopy (since 1.21.4) | no particle system | L–M (ambience; shared) |
| 10 | Flower identity | **not a flower**; no bee nests in canopy | no flag, no bees — correct by absence | — (pin the negative: never derive flower from untinted) |
| 11 | Shears/Silk/Fortune | leaf item only via shears/Silk; Fortune §1.4 | item unobtainable in survival; Fortune-0 frozen | M (shared) |
| 12 | Waterlogged | contained source, left behind on removal | state only; placement w0, decay → air | M (shared) |
| 13 | Compost 30% / smelt → leaf litter | yes / yes | no composter, no furnace, no fields | L (shared) |
| 14 | Fire 30/60, lava ignition, burned = no sapling | yes | data landed, no fire engine | M (shared) |
| 15 | Fast graphics | opaque option, inter-leaf culling | Fancy only | L (owner choice) |

## 4. Parity plan

Dependency order; step 1 is pale-specific and XS, the rest ride
shared systems already scoped elsewhere.

1. **Map colour 6, single authority** (XS): descriptor
   `map_color: 6` and props arm consumes the descriptor row
   (lookup by species name, as loot does) instead of
   cherry-20-else-7 — this kills the whole clone class for
   mangrove 28 and any future species, not just pale. If
   consuming is deferred, at minimum special-case pale to 6
   beside cherry 20 and record the debt. Same pass, sound:
   non-cherry leaves → `SoundGroup::Grass` (data truth today),
   cherry keeps its dedicated-group step from cherry_leaves.md.
2. **2×2 mega placer** (shared with dark oak, `zc-trees` scope,
   H for the loop): MegaOnly grower — detect 2×2 stage-1
   square, NW-anchored clearance (3×3×7 + 5×5 top layers,
   logs/leaves/saplings non-hindering per dark/pale rules
   `[verify exact hindrance set]`), 2×2 trunk + branch logs +
   canopy with leaf count sized for the ≈80-leaf replacement
   expectation (§1.4), **zero decorations** (no moss/heart/
   eyeblossom/resin — explicit negative test), incomplete
   square parks stage 1 and bone meal is eaten without growth
   (sapling analyses). Exact shape from Mojang configured-
   feature data, not hand-tuned.
3. **Pale garden worldgen** (H for source): biome with dense
   pale oaks, hanging moss under canopies/on logs, pale moss
   ground, eyeblossoms, creaking hearts at the verified rate
   (20% vs 10% conflict — resolve before scoping), camps
   later. Daytime-spawn darkness is a biome light property,
   not this block. Until then first sapling is creative-fed
   (trader route `[verify]` is its own system).
4. **Particle system + falling leaves** (shared, cherry plan
   step 3): species colour/rate from descriptor; pale = gray,
   generic rate unless decompiled constants say otherwise.
   Vega budget rules from cherry analysis apply. Particles
   place/drop nothing; assert no hanging moss ever appears
   from this path.
5. **Shared leaves systems** as scoped in oak_leaves.md and
   the wave 14–16 report: waterlogging mechanics, shears/
   Silk/Fortune loot context, fire engine, composter
   (`compost_chance` 30%), furnace leaf-litter recipe, Fast
   graphics owner call, explosion drop decay. When the bee
   system lands, pale's `is_flower` stays false — the
   anti-clone assertion beside cherry's true.

## 5. Tests to pin

- Map/tint: all 28 pale states props `map_color == 6` (the
  regression this analysis found — assert the value, not
  descriptor/props agreement, since agreement was the bug);
  `leaves_tint` = None for 482–509; `tint_for_face` = None on
  all 6 faces; tile 127 mean colour desaturated (max−min
  channel spread small, G not dominant like a biome leaf) in
  both packs so a greyscale-plus-tint swap fails loudly.
- Sound: props sound = `Grass` for pale (and oak control),
  ≠ cherry's once `CherryLeaves` lands.
- Loot: forced-RNG sapling at denom-20 boundary, sticks 1–2,
  negative: 10k pale rolls never produce apple; decay loot =
  mined loot.
- Behaviour: pale canopy anchored only by horizontal pale
  branch logs does not decay; trunk removed → cascade → decay
  drops pale sapling/sticks only, zero hanging moss; placed
  pale leaves beside no log never decay; pale leaves
  contribute distance to neighbouring oak leaves and vice
  versa; creaking-heart-shaped hole in canopy anchors nothing.
- Growth (when mega placer lands): lone stage-1 sapling parks
  forever; 2×2 grows decoration-free tree (explicit negatives:
  no moss/heart/eyeblossom/resin states placed), canopy all
  pale leaves non-persistent; obstructed NW clearance stays
  stage 1; 3-of-4 square grows nothing.
- Future flags: `is_flower` false for pale while true for
  cherry (the untinted pair must diverge).

## 6. Owner questions

1. Map/sound data fix now (XS, step 1) vs folded into a
   descriptor-authority pass for all leaves — recommend now
   for map 6 at least; it is the only currently-wrong visible
   value on this row.
2. `--` scope: recommend holding until the mega placer or
   pale garden lands — colour/loot/decay parity (once map is
   6) makes a correct gray cube, but the block's identity is
   the garden canopy and its decorations, all deferred.
   Decide once for all leaves species vs pale specifically
   (cherry analysis asked the same).
3. Sound enum: reuse `Grass` for seven species now, or keep
   `Leaves` as a documented grass alias until the audio wave
   defines per-type volumes? Either is defensible; silent
   generic is not.

## 7. Uncertainty

- Map 6 METAL: Wiki infobox + Leaves-article list, two reads;
  dump has no map colours, so a Mojang data-generator pull
  remains final authority, as with all map colours. Note the
  pale oak *sapling* is also METAL-mapped (registration data
  via sapling analyses) — check our sapling props in the same
  pass; this analysis did not audit it.
- Mangrove leaves map 28 (COLOR_RED) appears in the same Wiki
  list; our descriptor says 7 — likely the identical clone bug
  on the sibling row, flagged for the mangrove analysis, not
  asserted here.
- Particle type/rate constants and whether pale's rate equals
  generic: `[verify]` decompiled client.
- Creaking-heart natural rate 20% (Pale Oak page) vs 10%
  (earlier analysis): resolve before worldgen scoping.
- Wandering-trader pale sapling trade: `[verify]` trade table
  before claiming garden is the only survival source.
- Mega clearance hindrance set (which blocks obstruct):
  NW-anchor geometry is Wiki-verified; exact obstruction
  predicate `[verify]` configured-feature data.
