# mangrove_leaves — deep analysis and exact-parity plan

Status: studied; block row landed in the leaves-families wave
(`2db6686`, registry states 510–537), with sapling-tree/tint follow-up
`00a9ed5`. Java Edition is the target unless stated. Sources:
PrismarineJS minecraft-data 26.1 + 1.21.11 `blocks.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Mangrove Leaves"
and "Mangrove Propagule" (accessed 2026-12-25),
`docs/blocks/analysis/mangrove_propagule.md` (hanging/standing
propagule mechanics), `docs/blocks/analysis/oak_leaves.md` and
`cherry_leaves.md` (shared leaves mechanics), and the current
ZaCraftntion code cited inline. HEAD at analysis time: `ba14cd0`.

## 0. Verdict in one paragraph

**The headline verification fails: mangrove leaves do not drop
mangrove propagules at 5%, or at any rate.** Minecraft's mined and
decayed loot table contains only 1–2 sticks at 2% (Fortune raises
that roll); shears/Silk Touch return the leaf item. Propagules are
renewed through the hanging system instead: bone meal on mangrove
leaves with a replaceable cell underneath creates a hanging
propagule at `age=0`, random ticks mature it deterministically to
`age=4`, and only then does breaking it yield the item. Natural
mangrove trees also generate hanging propagules under canopy leaves.
ZaCraftntion currently does the opposite of the identity rule: the
generic leaves descriptor gives mangrove `sapling_denom: 20`, so both
mining and viewer-resolved decay can produce a propagule at 5%,
while there is no bone-meal interaction, no hanging propagule state,
no maturation/support behaviour, no mangrove tree growth from the
standing propagule, and no mangrove swamp/trial-chamber source. The
ordinary leaves row is otherwise sound: 28 states, distance/decay/
persistent semantics, map colour 7, biome-tint classification,
Faithful tile, item, and creative entry. Fixing loot is XS but needs
the descriptor to represent "no sapling roll" explicitly; restoring
the actual renewal loop is the larger hanging-propagule/tree work.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:mangrove_leaves`, block + item, stack 64 | dump + Wiki |
| Hardness / blast resistance | 0.2 / 0.2 | dump + Wiki |
| Light filtering | `filterLight = 1`, diffuses sky light | dump + Wiki |
| Collision / shape | full cube despite cutout holes | dump `boundingBox: block` |
| Waterloggable | yes | dump states + Wiki |
| Flammable | ignite 30, burn 60; catches fire from lava | Wiki + shared leaves fire table |
| Map colour | **7 PLANT** in JE; Bedrock uses foliage tint on maps | Wiki infobox |
| Note-block instrument | default (harp) | Wiki |
| Push reaction | DESTROY; not dragged by sticky piston/slime/honey | Wiki |
| Compost | 30% to raise level by 1 (≈3.05 bone meal per stack) | Wiki |
| Tags | block: `leaves`, `mineable/hoe`, `lava_pool_stone_cannot_replace`, `supports_hanging_mangrove_propagule`; item: `leaves` | Wiki data values + propagule support rule |
| Renewable | yes, via mangrove trees | Wiki |

Dump row (26.1 and 1.21.11 agree): block id 96, states 476–503,
default 503 (`distance=7, persistent=false, waterlogged=false`),
material `leaves;mineable/hoe`, hardness/resistance 0.2,
`filterLight=1`. Its empty `drops` field is conditional-loot
shorthand, not the table; §1.4 is authoritative.

The support tag is species-exact: mangrove leaves are the block that
can hold a hanging mangrove propagule. Oak/other leaves above a
hanging propagule do not satisfy support. This identity must not be
derived from the generic `is_leaves` predicate.

### 1.2 Block states — 28, shared leaves mechanics

`distance` 1–7 × `persistent` × `waterlogged`, with the shared
semantics in `oak_leaves.md`: taxicab distance to the nearest
`prevents_nearby_leaf_decay` block (any log/wood form; bamboo block
excluded), recompute after a neighbour change and propagation one
leaf-step per tick, player-placed leaves are persistent and never
decay, and random-tick decay applies only at
`distance=7 && !persistent`. Distance maintenance is species-blind:
mangrove leaves count toward other species' distance and any log
species anchors them. That generic rule does **not** make other
leaves valid hanging-propagule supports; support is the separate
species-exact rule above.

Waterlogged leaves contain a source that does not flow out in JE and
is left behind when the leaves are broken, decay, or are destroyed
by a piston. The state existing without those mechanics is a shared
leaves deviation, especially visible in a swamp canopy.

### 1.3 Rendering and biome colour

Mangrove leaves use a greyscale cutout texture multiplied by the
biome foliage colour. They are not fixed-colour like spruce/birch
and not pre-coloured like cherry/pale oak. Examples from the Wiki
biome table: mangrove swamp `#8DB127`, swamp `#6A7039`, plains
`#77AB2F`, jungle `#30BB0B`, forest `#59AE30`, desert/savanna
`#AEA42A`, badlands `#9E814D`. Inventory colour in JE is `#92C648`.
One texture serves all faces; Fancy draws holes/inner faces, Fast
renders opaque and culls inter-leaf faces. Falling-leaf particles
are shared client ambience; there is no mangrove-specific particle
identity comparable to cherry petals.

### 1.4 Breaking and drops — propagule rate is zero

Hardness 0.2; hoe is efficient (wooden 0.15 s, stone/copper 0.1,
iron/diamond/netherite/golden 0.05), shears 0.05, sword 0.2, hand
0.3. The leaf item itself drops only with shears or Silk Touch.
Without shears/Silk, the complete chance table is:

| Drop | Fortune 0 | I | II | III |
|---|---:|---:|---:|---:|
| 1–2 sticks | 2% (1/50) | 2.22% (1/45) | 2.5% (1/40) | 3.33% (1/30) |
| Mangrove propagule | **0%** | **0%** | **0%** | **0%** |
| Apple | **0%** | **0%** | **0%** | **0%** |

Natural decay uses the same Fortune-0 table: sticks 2%, otherwise
nothing, and explicitly no propagule. Burned leaves drop nothing;
explosion loot is subject to the usual 1/power decay. Smelting
mangrove leaves yields leaf litter (0.1 XP) in current versions;
leaves are not fuel.

This is the central clone trap in the family. Most leaves encode
"species sapling at 1/20" (jungle 1/40), but mangrove's propagule is
not a leaf-loot item. Encoding it as another denom-20 row changes
renewal economics and bypasses maturation entirely: a player could
farm propagules by stripping/decaying canopy instead of waiting for
or bone-mealing hanging propagules to age 4.

### 1.5 Hanging propagules: the actual renewal loop

Mangrove leaves are a production block through interaction and
support, not through loot:

1. **Bone-meal creation.** Applying bone meal to a mangrove leaves
   block with a space/replaceable cell directly beneath creates a
   hanging mangrove propagule there at `age=0`. It does not create
   one through a solid/occupied cell, and a player cannot manually
   place the item in hanging form.
2. **Worldgen decoration.** Natural mangrove trees generate hanging
   propagules under some canopy leaves, at random ages
   `[verify age distribution and decorator probability from Mojang
   configured-feature data]`. Sapling/propagule-grown trees likewise
   need the decorator if the loop is to close without bone meal
   `[verify grown-tree decorator parity]`.
3. **Maturation.** A hanging propagule's random tick increments
   `age` by exactly 1 until 4 — deterministic per selected random
   tick, no probability roll and no light gate. At default
   randomTickSpeed 3, four selections take roughly 4–5 minutes in
   expectation. Bone meal on the hanging propagule also adds one age
   per use; age 4 is terminal and does not spontaneously fall in JE.
4. **Harvest.** Breaking a hanging propagule at ages 0–3 drops
   nothing. At age 4 it drops itself. Standing propagules drop
   themselves. Fortune/Silk/shears do not turn an immature hanging
   propagule into an item `[verify against loot data if state-aware
   loot is implemented from tables]`.
5. **Support.** Hanging form survives only with mangrove leaves
   directly above. If those leaves are broken, decay, or are moved/
   destroyed, the propagule pops under the same age loot rule:
   immature = nothing, age 4 = itself. It never falls and converts
   into a standing propagule, and hanging form cannot grow a tree.

The full propagule state space is `age` 0–4 × `hanging` × `stage`
0–1 × `waterlogged` = 40 states, with about 14 reachable in normal
play (hanging ages, standing age-4 stage/waterlogged combinations).
Allocation/state-compaction is owned by the propagule analysis and
parent ledger; this leaves row must expose the species-exact support
and bone-meal creation hooks either way.

### 1.6 Source chain and tree identity

Natural mangrove leaves occur on mangrove trees in mangrove swamps
and in the entrance room of some trial chambers. They also generate
as part of trees grown from standing propagules. The mangrove tree
is not a trunk-and-blob oak clone: aerial prop roots spread up to
5 blocks horizontally and seek ground up to 11 blocks down, roots
through mud become muddy mangrove roots, submerged roots are
waterlogged, branches spread from a short trunk, and decorators add
vines, hanging propagules, and moss carpet in relevant generation
paths. Exact root/trunk/foliage/decorator parameters are Mojang
configured-feature data and must not be guessed from Wiki prose.

Consequently, "leaves exist and decay correctly" does not close the
survival loop. A first propagule still needs a mangrove swamp,
trial chamber, wandering-trader trade, or creative source; after
that, standing growth needs the real tree feature, and renewal
needs hanging decoration or bone meal on the resulting leaves.

## 2. ZaCraftntion today (HEAD `ba14cd0`)

| Aspect | State in code |
|---|---|
| States | 28 contiguous, 510–537 (`LEAVES_SPECIES[8]`, base 510 = d1.p0.w0; `MANGROVE_LEAVES` const 534 = d7.p0.w0 item/default). Keys `zc:mangrove_leaves/d{d}.p{p}.w{w}`. Generic `leaves_props`/`leaves_state` decode/encode. |
| Static row | `leaves_def`: hardness 0.2, opacity 1, cutout, FullCube, collision, hoe. Props arm for `_leaves`: blast 0.2, map 7 (only cherry special-cased to 20), sound `Leaves`, ignite/burn 30/60, random_tick, push Destroy, spawn_surface false, drop None. This matches §1.1's landed fields. |
| Descriptor | `name: "mangrove"`, `sapling_item: "zc:mangrove_propagule"`, **`sapling_denom: 20`**, `tint: LeavesTint::Biome`, `apple: false`, `map_color: 7` (`zc-registry/src/builtin.rs:827-834`). Tint/apple/map classification is right; the propagule loot row is wrong. Descriptor `map_color` also has no consumer — props arm is the authority, so 7 is duplicated documentation. |
| Loot — live bug | `resolve_loot` treats every `_leaves` key through the species table: `next_bounded(sp.sapling_denom) == 0` emits the descriptor item, then sticks at 1/50, then apple only if flagged. For mangrove that is **5% propagule + independent 2% sticks**. The comment even records "mangrove propagule" as if it were the sapling analogue. Viewer decay resolution calls the same `resolve_loot`, so decay also yields 5% propagules. Both paths contradict §1.4. |
| Behaviour | Generic distance recompute through any leaves, anchor `is_log` (any #logs form, bamboo excluded), propagation, random-tick decay at d7 non-persistent with stale-distance guard, species preserved (`zc-behavior/src/leaves.rs`). Placed leaves become persistent d7 in `zc-sim`. No species-exact hanging-support predicate is exposed. |
| Propagule today | Only standing stage states exist: 199 stage 0 and 203 stage 1, one standing tile (75), item fuel 100. Random tick correctly has no light gate for 199/203 and advances stage 0→1, but `tree_for_sapling` has no 203 arm, so stage 1 parks forever. There are no hanging age states, hanging tile/model, age-cropped outline, maturation, support pop, conditional loot, or waterlogged standing form. |
| Bone meal / use-on-block | No bone-meal item or general use-on-block system was found in `crates/`; axe stripping is the viewer-side precedent. Bone meal therefore cannot create a hanging propagule under mangrove leaves, age one, or advance a standing propagule. |
| Rendering | Tile 128, Faithful 32x+64x bundled and mapped in both `pack.toml` files. `LeavesTint::Biome` maps to `TintChannel::Foliage`, whose shader colour is fixed plains `#77AB2F`; there is no per-biome foliage colour, border blending, mangrove-swamp `#8DB127`, or inventory `#92C648` handling. Classification is correct, colour value is only plains-correct. |
| Item / creative | Item row `zc:mangrove_leaves` → state 534, stack 64 by item defaults; creative inventory exposes 534 and hides the other 27 variants semantically. Survival leaf item remains unobtainable because shears/Silk do not exist. |
| Worldgen / growth source | Terrain biomes are Ocean/Plains/Forest/Desert/RockyHills with oak trees; no mangrove swamp, trial chamber, mud canopy generation, vines, or hanging-propagule decorator. Standing propagule cannot grow the mangrove tree. First leaves/propagule are creative/`/give`-fed in survival. |
| Shared absences | Waterlogging mechanics (state only; placement forces w0, decay/break leaves air not water), shears/Silk/Fortune loot context, fire engine (30/60 inert), composter/compost field, furnace leaf-litter smelt, Fast graphics, falling-leaf particles, explosion drop decay, audio consumer. |

## 3. Gap table

Severity: H = visible wrong behaviour / loop broken, M = wrong in
specific systems, L = metadata/future systems.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Propagule leaf loot | **never drops**, mined or decayed, any Fortune | **5%** on both paths via denom 20 | **H** |
| 2 | Stick loot | 1–2 at 2%, Fortune to 3.33% | 1–2 at 2%; Fortune absent | — / M shared |
| 3 | Bone meal on leaves | creates hanging propagule age 0 below if replaceable | no bone meal/use system | **H** |
| 4 | Hanging propagule | age 0–4 under mangrove leaves, deterministic maturation, age-4-only drop | no hanging states/behaviour at all | **H** |
| 5 | Hanging support | species-exact mangrove leaves above; loss pops by age loot | no predicate/pop path | **H** |
| 6 | Standing growth | propagule grows root-placer mangrove tree, incl. underwater | stage 1 parks; no tree, no waterlogged form | **H** |
| 7 | Survival source | mangrove swamp, some trial-chamber entrances, trader; grown trees renew | no biome/structure/trader/tree | **H** |
| 8 | States/distance/decay/persistent | 28, species-blind distance, d7 decay | generic system, species-preserved ✓ | — |
| 9 | Static row / map | 0.2/0.2, filter 1, hoe, push Destroy, map 7 | exact landed fields ✓; descriptor map copy unconsumed | — / L drift |
| 10 | Tint | biome foliage; swamp `#8DB127`, inventory `#92C648` | Biome channel but fixed plains `#77AB2F` | M |
| 11 | Shears/Silk | only route to leaf item | item creative-only; no shears/Silk context | M shared |
| 12 | Waterlogged | contained source left behind on removal | state only; decay → air | M shared |
| 13 | Compost 30% / smelt leaf litter | yes / yes, 0.1 XP | no composter/furnace/fields | L shared |
| 14 | Fire 30/60 + lava ignition | yes; burned leaves drop nothing | data landed, no fire engine | M shared |
| 15 | Fast graphics / particles | opaque option; falling leaves | Fancy only; no particles | L shared |

## 4. Parity plan

Dependency order. Step 1 is an immediate correctness fix and should
not wait for the full propagule system.

1. **Remove propagule from leaf loot (XS, do first).** Change the
   descriptor so "no sapling roll" is representable rather than
   encoding a fake probability. Preferred: `sapling_denom:
   Option<u64>` (`None` for mangrove) or a small loot enum
   (`Sapling { item, denom }` / `SticksOnly`); do not use denom 0
   unless `resolve_loot` explicitly guards it before calling
   `next_bounded`, because bounded RNGs commonly reject 0. Keep
   sticks at 1/50 and apple false. Update the stale loot comment.
   This one change fixes mining and decay together because both call
   `resolve_loot`; pin both paths anyway (§5).
2. **Species-exact support identity (XS–S).** Add a registry helper
   such as `supports_hanging_mangrove_propagule(id)` that is true
   exactly for states 510–537 (all distance/persistent/waterlogged
   combinations), false for every other leaves species. Do not
   implement it as `is_leaves`, a key substring, or "mangrove prefix"
   (logs/roots/propagule would false-positive). Future tag system
   can replace the helper with
   `#supports_hanging_mangrove_propagule` data.
3. **Hanging propagule states + behaviour (M, propagule-owned).**
   Allocate the agreed propagule state set (full 40 vs reachable 14
   is the owner/ledger decision in `mangrove_propagule.md`), hanging
   tile/model with age-cropped height/outline, state-aware loot
   (hanging age 0–3 nothing, age 4/standing itself), neighbour-update
   support pop using step 2, and random-tick deterministic age+1
   with no light gate and no RNG draw. Breaking/decaying/piston-
   destroying the supporting leaves must schedule that pop; the
   age-4 item must appear through the normal drop channel, not a
   viewer special case.
4. **Bone meal use-on-block (S–M, shared).** Add bone meal item and
   a use system that can target: mangrove leaves → create hanging
   age 0 in the replaceable cell below (waterlogged if that cell is
   a water source `[verify]`), hanging propagule → age+1 always
   until 4, standing propagule → standard 45% advance. Failed
   creation (occupied/non-replaceable below, non-mangrove leaves)
   must not consume bone meal under Minecraft's valid-target rules
   `[verify consumption edge cases]`. This is also the sapling/
   crop bone-meal seam; design it once.
5. **Mangrove tree feature + decorators (L, `zc-trees`).** Root
   placer (≤5 out, ≤11 down, mud→muddy roots, submerged roots
   waterlogged), branch trunk, canopy foliage written
   non-persistent with correct distance, vines, hanging propagules
   under canopy, and growth clearance/failure semantics from
   Mojang configured-feature data. Standing propagule stage 1 then
   attempts this feature instead of parking; underwater/waterlogged
   growth must work. Do not substitute the generic blob shapes used
   for oak/birch/jungle/acacia/cherry and call it parity.
6. **Natural sources (worldgen, H for obtainability).** Mangrove
   swamp biome (mud, shallow water, mangrove trees with hanging
   propagules) is the primary source; trial-chamber entrance leaves
   and wandering-trader propagule sale are later structure/trading
   scope. Until at least swamp or grown-tree renewal lands, record
   survival obtainability as open even if creative mechanics pass.
7. **Per-biome tint (shared, M).** Per-vertex/biome foliage colour
   with border blending; mangrove-swamp leaves `#8DB127`, inventory
   `#92C648`. Keep descriptor `LeavesTint::Biome`; spruce/birch
   fixed and cherry/pale none must stay out of the biome colormap.
   Same pass: consume descriptor `map_color` in props or delete the
   field so map 7 has one authority.
8. **Shared leaves systems** as scoped in sibling analyses:
   waterlogging mechanics, shears/Silk/Fortune loot context
   (sticks denominators 50/45/40/30; propagule remains zero at
   every Fortune level), fire engine, composter 30%, furnace
   leaf-litter recipe, Fast graphics owner call, particles,
   explosion drop decay.

## 5. Tests to pin

- **Zero-propagule loot (the anti-clone assertion):** forced-RNG
  sweep over every mangrove state 510–537 and every bounded-roll
  outcome: `resolve_loot` never returns `zc:mangrove_propagule` or
  apple; stick boundary returns 1–2 sticks exactly at the 1/50
  success outcome and nothing otherwise. Repeat through decay
  resolution, not only mining, because the viewer has its own call
  site. A statistical test is not sufficient — the bug is a
  deterministic table row.
- Descriptor/row: mangrove loot representation is explicitly
  no-sapling-roll; all 28 states props map 7, blast 0.2, push
  Destroy, random_tick, ignite/burn 30/60; tint mode Biome;
  `tint_for_face` = Foliage until per-biome colour replaces the
  channel value; creative entry is only 534.
- Support identity: helper true for 510 and 537 (range ends) and a
  waterlogged/persistent interior state; false for oak/spruce/
  cherry leaves, mangrove log/wood/roots/propagule, and air.
- Bone-meal creation: mangrove leaves + replaceable below → hanging
  age 0 directly beneath, leaves state unchanged; occupied below →
  no creation/no consumption; oak leaves → no creation; creation
  under persistent and non-persistent mangrove leaves both work;
  submerged target cell waterlogs the hanging propagule if that is
  the verified rule.
- Maturation/support: hanging age increments exactly +1 per random
  tick selection, age 4 terminal, darkness does not block it, and
  maturation consumes no RNG draw; remove supporting leaves at
  age 2 → pop with no drop, at age 4 → pop with one propagule;
  replace mangrove leaves with oak leaves → pop; decay of the
  supporting d7 leaves triggers the same path.
- Harvest: break hanging ages 0–3 → nothing, age 4 → itself;
  standing → itself; piston/explosion paths use the same
  state-aware table (explosion decay aside).
- Growth/source: standing stage-1 propagule grows a mangrove tree
  containing mangrove leaves non-persistent, roots/muddy roots as
  terrain dictates, and hanging propagules under canopy (forced
  decorator RNG); obstructed/rootless placement fails with no
  partial edits and stays stage 1; same seed → identical tree.
- Tint: once biome colour lands, mangrove-swamp sample resolves
  `#8DB127`, plains `#77AB2F`, inventory `#92C648`; spruce/birch/
  cherry/pale controls unchanged.

## 6. Owner questions

1. **Loot fix representation:** `Option<u64>` denom vs explicit
   leaves-loot enum? Recommendation: explicit enum/Option now —
   mangrove proves "every leaves species has a sapling roll" is a
   false invariant, and azalea/flowering-azalea will stress it again.
2. **`--` scope:** recommend holding until at least loot is zero,
   hanging creation/maturation/support works, and standing growth
   produces a mangrove tree with hanging renewal. A correct decaying
   cube that farms propagules from loot is the opposite of this
   block's identity. Whether mangrove-swamp worldgen must also land
   before `--`, or creative-source + full mechanics suffices, should
   be decided once for leaves species.
3. **Propagule state allocation:** full 40-state cartesian
   (command/save/Anvil parity) vs 14 reachable states, per
   `mangrove_propagule.md` §6. Leaves support/bone-meal hooks should
   not hardcode whichever encoding is chosen.
4. **Tree fidelity:** pull Mojang configured-feature data for exact
   root/trunk/foliage/decorator parameters before implementing, or
   ship a statistical mangrove approximation explicitly tracked as
   debt? Recommendation: data pull; root placement is gameplay
   (ground seeking, mud conversion), not just silhouette.

## 7. Uncertainty

- Propagule leaf-loot zero is verified directly from the Wiki
  mangrove-leaves table and decay prose, and agrees with
  `mangrove_propagule.md`'s obtaining section. Secondary sites that
  claim a small propagule chance from breaking leaves are wrong for
  JE and should not be used.
- Hanging decorator probability, generated age distribution, and
  whether propagule-grown trees receive exactly the natural-tree
  vine/propagule/moss decorators need Mojang configured-feature
  data `[verify]`.
- Bone-meal creation into a water source (waterlogged hanging
  propagule) and bone-meal consumption on invalid/terminal targets
  are flagged `[verify]` in the propagule analysis; settle before
  locking use-on-block semantics.
- Map 7, biome tint, inventory `#92C648`, and swamp `#8DB127` are
  Wiki-sourced; dump has no map colours/tint data. A Mojang
  data-generator pull remains final authority, as with all map
  colours.
- Trial-chamber entrance occurrence is Wiki-stated; exact structure
  palette/placement is structure-wave scope, not needed for the
  leaves row itself.
