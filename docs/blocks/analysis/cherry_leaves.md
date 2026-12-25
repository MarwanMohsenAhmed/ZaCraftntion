# cherry_leaves — deep analysis and exact-parity plan

Status: studied; block row landed in the leaves-families wave
(`2db6686`, registry states 426–453). Java Edition is the target
unless stated. Sources: PrismarineJS minecraft-data 26.1 + 1.21.11
`blocks.json`/`particles.json`/`sounds.json` (local
`~/workspace/minecraft-data-ref/`), Minecraft Wiki "Cherry Leaves",
"Bee", "Bee Nest", "Cherry" (accessed 2026-12-25),
`docs/blocks/analysis/oak_leaves.md` (shared leaves mechanics),
`docs/blocks/analysis/cherry_sapling.md` (tree shape, bee/petal
traps), and the current ZaCraftntion code cited inline. HEAD at
analysis time: `ed55759`.

## 0. Verdict in one paragraph

The three cherry-specific verifications all pass. **Untinted:**
`LEAVES_SPECIES[5].tinted = false`, so `tint_for_face` returns
`TintChannel::None` for every cherry state and the pre-coloured
Faithful tile (measured mean opaque RGB 232,175,200 at 32x — pink,
not greyscale) renders as-is in every biome, exactly like
Minecraft. **Map colour 20 COLOR_PINK** is stored twice (descriptor
`map_color: 20` and the props arm's cherry special-case) and both
agree. **Loot** is the plain leaves table with the right species:
cherry sapling 5%, sticks 2%, no apple. What is missing is
everything that makes cherry leaves *cherry* beyond colour: the
falling-petal particles (more frequent and differently textured
than other leaves), the flower identity for bees (pollination,
breeding/leading, and counting as the "flower within 2 blocks"
for the 5% bee-nest roll on oak/birch/cherry saplings), the
dedicated `cherry_leaves` sound type (ours is generic `Leaves`),
and the survival source chain — no cherry grove biome, and the
sapling-grown tree is an approximate wide blob, not the branching
trunk with hanging canopy. Shared leaves deferrals (waterlogging
mechanics, shears/Silk/Fortune, fire, compost, leaf-litter
smelting, Fast graphics) apply unchanged. Pink petals the ground
block must never be produced by growth, decay, or particles.

## 1. Minecraft spec

### 1.1 Identity and static properties

| Property | Value | Source |
|---|---|---|
| Identifier | `minecraft:cherry_leaves`, block + item, stack 64 | dump + Wiki |
| Hardness / blast resistance | 0.2 / 0.2 | dump (`resistance`) + Wiki |
| Light filtering | `filterLight = 1`, diffuses sky light per layer | dump + Wiki |
| Collision / shape | full cube despite visual holes | dump `boundingBox: block` |
| Waterloggable | yes | dump states + Wiki |
| Flammable | ignite 30, burn 60; catches fire from lava | Wiki infobox (30) + fire table via oak_leaves.md |
| Map colour | **20 COLOR_PINK** (rgb 242,127,165) | Wiki infobox |
| Note-block instrument | default (harp) | Wiki |
| Push reaction | DESTROY; not sticky/slime/honey dragged | Wiki |
| Compost | 30% to raise level by 1 (≈3.05 bone meal per stack) | Wiki |
| Sound type | dedicated `cherry_leaves` (break/place vol 1.0 pitch 0.8, hit 0.2/0.5, fall 0.5/0.75, step 0.15/1.0) | Wiki + dump `sounds.json` (`block.cherry_leaves.*`) |
| Tags | block: `leaves`, `mineable/hoe`, `lava_pool_stone_cannot_replace`; item: `leaves` | Wiki data values |
| Renewable | yes (trees) | Wiki |

Dump row (26.1): block id 93, states 392–419, default 419
(`distance=7, persistent=false, waterlogged=false`), material
`leaves;mineable/hoe`. The dump `drops` field disagrees between
versions (26.1 lists `[54]`, 1.21.11 lists `[]`) because the loot
is conditional — the Wiki table in §1.4 is authoritative, as with
oak.

### 1.2 Block states — 28, shared leaves mechanics

`distance` 1–7 × `persistent` × `waterlogged`, identical semantics
to oak (oak_leaves.md §1.2–1.4): taxicab distance to the nearest
`prevents_nearby_leaf_decay` block (any log/wood form, stripped or
not; bamboo excluded), recomputed 1 tick after a neighbour change
and propagating one leaf-step per tick (observer-detectable),
player-placed = `persistent=true` and never decays, random-tick
decay only at `distance=7 && !persistent`, waterlogged leaves hold
a contained source that does not flow out (JE) and is left behind
on break/decay/piston-destroy. Distance maintenance is
species-blind: cherry leaves count toward oak distance and vice
versa, and any species' log anchors any species' leaves.

### 1.3 Rendering: fixed pink, never tinted, never snow-white

Cherry leaves are **not biome-tinted** — the texture is pre-coloured
pink and stays pink in every biome, unlike oak/jungle/acacia/dark
oak/mangrove (greyscale × foliage colormap). Spruce/birch are the
other fixed-colour leaves; pale oak is also untinted in our
descriptor. Cherry leaves also **do not turn white during
snowfall** (Wiki) — there is no snowy state and no texture swap;
snow rests on top as its own layer. One texture all faces, cutout
alpha; Fancy draws the holes and inner faces, Fast renders opaque
and culls inter-leaf faces (shared leaves behaviour). The Faithful
`cherry_leaves.png.mcmeta` is only `mipmap_strategy: dark_cutout`,
**not** an animated texture (correcting cherry_sapling.md §2's
guess) — no first-frame convention is needed for this tile.

### 1.4 Breaking and drops

Hardness 0.2; hoe is the efficient tool (wooden 0.15 s, stone/
copper 0.1, iron/diamond/netherite/golden 0.05), shears 0.05,
sword 0.2, hand 0.3. The leaf item itself drops **only** with
shears or Silk Touch. Otherwise two independent rolls, identical
for decay (Fortune 0 column); burned leaves drop nothing;
explosion loot subject to 1/power drop decay:

| Drop | Fortune 0 | I | II | III |
|---|---|---|---|---|
| 1 cherry sapling | 5% (1/20) | 6.25% (1/16) | 8.33% (1/12) | 10% (1/10) |
| 1–2 sticks | 2% (1/50) | 2.22% (1/45) | 2.5% (1/40) | 3.33% (1/30) |

No apple — that roll is oak-only (dark oak unverified, not added).
Smelting cherry leaves yields **leaf litter** (0.1 XP) in current
versions; leaves are not fuel.

### 1.5 Falling-petal particles (not pink petals the block)

Cherry leaves emit falling-leaf particles underneath the block that
drift slowly to the ground. Three cherry-specific facts (Wiki):
they are **always pink** like the block, **differently textured**
from other species' falling leaves, and **appear more often**.
The particle type is its own registry entry (`cherry_leaves` in
dump `particles.json`), distinct from the generic falling-leaves
particle. This is purely client-side ambience: particles place
nothing, drop nothing, and are not the `pink_petals` ground block.
Pink petals (facing + `flower_amount` 1–4) are cherry-grove
worldgen decoration only — never a growth output, never a decay
drop, never accumulated from particles (cherry_sapling.md §1 trap,
restated because this is the block people expect them from).
Exact spawn probability/velocity/lifetime are client constants not
in the dump `[verify against decompiled client if particle parity
is ever scored]`.

### 1.6 Bee identity: the leaves are a flower

Cherry leaves **function as flowers for bee mechanics** (Wiki,
both pages): bees pollinate them like any flower, and the cherry
leaves *item* is in the bee usable-items set (lead/breed, like
holding a flower). Two nest routes involve this block:

1. **Natural**: 5% of cherry trees in a cherry grove generate
   with a bee nest (2–3 bees, facing south) — same 5% as
   plains/sunflower-plains/cherry-grove biome rate.
2. **Sapling-grown**: oak, birch, or cherry trees grown from a
   sapling within 2 blocks (including diagonally, same Y-level)
   of a flower have a 5% chance to grow with a nest (2–3 bees),
   any biome/dimension. Cherry leaves themselves count as that
   flower (Bee page lists cherry leaves alongside flowering
   azalea leaves, pink petals, spore blossom, chorus flower…),
   so a cherry canopy next to a sapling enables the roll — and a
   cherry sapling beside its own parent tree qualifies.

No other leaves species has the flower identity (flowering azalea
leaves are the other leaf-shaped flower). This is a descriptor
flag (`is_flower`), not derivable from `tinted`/`map_color`:
pale oak is untinted but not a flower.

### 1.7 Source chain

Natural: cherry trees in cherry groves (closed-canopy density,
clearings common), plus abandoned camps in groves; sapling-grown
trees (branching trunk curving horizontal, sometimes splitting
into two branches, mostly-cubic canopy with hanging leaves;
max ~11 tall, 17×17 wide; needs 5×5×8 clearance, growth not
hindered by logs/leaves/saplings). The grove also generates pink
petals, bee nests, and its own grass/water tinting — biome scope,
not this block, but it is the only natural source of the first
sapling (wandering trader trades aside `[verify]`).

## 2. ZaCraftntion today (HEAD `ed55759`)

| Aspect | State in code |
|---|---|
| States | 28 contiguous, 426–453 (`LEAVES_SPECIES[5]`, base 426 = d1.p0.w0; `CHERRY_LEAVES` const 450 = d7.p0.w0 item/default state). Keys `zc:cherry_leaves/d{d}.p{p}.w{w}`. Decode/encode generic via `leaves_props`/`leaves_state`. |
| Static row | `leaves_def`: hardness 0.2, opacity 1, cutout, FullCube, collision, hoe. Props arm (`_leaves` prefix): blast 0.2, **map 20 cherry special-case**, sound `Leaves`, ignite/burn 30/60, random_tick, push Destroy, spawn_surface false, drop None (loot table). All match §1.1 except sound type. |
| Tint | Descriptor `tinted: false` → `leaves_tinted` false → `TintChannel::None` all faces (`zc-meshing/src/tiles.rs:547`). Tile 125, Faithful 32x+64x bundled, pre-coloured pink (mean 232,175,200 / 232,178,201), cutout holes present (127/1024 and 799/4096 transparent). Pack `[tint]` has no cherry entry and needs none: vertex tint is already None, so the untinted mask is irrelevant for this tile. **Untinted verified end-to-end.** |
| Map colour | 20 in descriptor **and** props arm; they agree, but descriptor `map_color` has no consumer — props arm is the authority, descriptor is documentation. Drift risk if either is edited alone (same class as the log props-arm duplication). |
| Behaviour | Generic: distance recompute through any leaves, anchor `is_log` (any #logs form, bamboo excluded), 1-tick propagation, random-tick decay d7 non-persistent with stale-distance guard, species preserved on update (`zc-behavior/src/leaves.rs`). Placed persistent d7 (`zc-sim` interaction). Decay loot resolved by viewer from the edit like mined loot. |
| Loot | Species table: cherry sapling denom 20 (5%), sticks 2% 1–2, apple oak-only — exact §1.4 Fortune-0. Item row `zc:cherry_leaves` → state 450, stack 64. Creative inventory: one entry (450), variants hidden semantically. |
| Growth source | Cherry sapling stage-1 grows (`tree_for_sapling` state 200): trunk 5–7 straight cherry log, WIDE layers radius 3/2/2/1, corner skips, leaves d7 non-persistent. **Approximation**: no branching/horizontal logs, no hanging foliage pass, clearance checks only the trunk column (Minecraft: 5×5×8, logs/leaves/saplings don't hinder). Canopy leaves are correct species/state and will distance-settle and decay correctly. |
| Particles | No particle system at all in `zc-render`; no falling leaves for any species, cherry's denser pink variant included. |
| Bees | No bee entity, no bee nest/hive block, no flower system. Cherry leaves have no flower flag anywhere; descriptor has no `is_flower` field. |
| Worldgen | 5 biomes (Ocean/Plains/Forest/Desert/RockyHills), oak trees only. No cherry grove, no pink petals, no abandoned camp. First cherry sapling is creative/`/give`-only in survival. |
| Shared absences | Waterlogging mechanics (state exists; placement forces w0, decay → air not water), shears item/Silk/Fortune (loot has no enchantment context), fire engine (30/60 is inert data), composter (no compost field), furnace (no leaf-litter smelt), Fast graphics mode, explosion drop decay, audio consumer for any sound group. |

## 3. Gap table

Severity: H = visible wrong behaviour in normal play, M = wrong in
specific systems, L = metadata/future systems.

| # | Property / behaviour | Minecraft | Ours | Sev |
|---|---|---|---|---|
| 1 | Untinted fixed pink | never biome-tinted, never snow-white | `tinted:false`, pre-coloured tile, no tint channel ✓ | — |
| 2 | Map colour | 20 COLOR_PINK | 20 both encodings ✓ (descriptor copy unconsumed) | L (drift) |
| 3 | States/distance/decay/persistent | 28, 1-tick propagation, d7 decay | generic system, species-preserved ✓ | — |
| 4 | Loot Fortune-0 | sapling 5%, sticks 2%, no apple | exact ✓ | — |
| 5 | Falling-petal particles | pink, own texture, more often than other leaves | no particle system | M (signature ambience; cosmetic) |
| 6 | Flower identity | bees pollinate; item leads/breeds; counts as flower for 5% nest roll | no flag, no bees/nests/flowers | M (future system; flag is cheap now) |
| 7 | Bee nests | grove trees 5%; sapling-grown near flower 5% | absent | M (worldgen + growth hook) |
| 8 | Survival source | cherry grove biome + camps | no grove; creative-fed | **H** (loop open) |
| 9 | Tree shape | branching trunk, hanging canopy, 5×5×8 clearance | straight trunk + wide blob, column clearance | M (visible; `zc-trees` scope) |
| 10 | Sound type | dedicated `cherry_leaves` | generic `Leaves` | L (no audio consumer yet) |
| 11 | Shears/Silk/Fortune | leaf item only via shears/Silk; Fortune table §1.4 | item unobtainable in survival; rates frozen at Fortune 0 | M (shared enchantment scope) |
| 12 | Waterlogged | contained source, left behind on removal | state only; placement w0, decay → air | M (shared) |
| 13 | Compost 30% / smelt → leaf litter | yes / yes | no composter, no furnace, no fields | L (shared) |
| 14 | Fire 30/60, lava ignition, burned = no drops | yes | data landed, no fire engine | M (shared) |
| 15 | Fast graphics | opaque option, inter-leaf culling | Fancy only | L (owner choice) |
| 16 | Pink petals separation | grove decoration only | absent, and correctly never produced ✓ | — (keep it that way) |

## 4. Parity plan

Dependency order; steps 1–2 are cherry-specific and small, the
rest ride shared systems already scoped elsewhere.

1. **Descriptor flower flag now** (XS, prevents a future clone
   bug): add `is_flower: bool` to `LeavesSpecies` (cherry true,
   all others false; flowering azalea leaves will set it when
   they land). Consumers when they arrive: bee pollination target
   search, bee lead/breed item set (item key derived from species
   name), and the sapling bee-nest flower scan (within 2 blocks
   incl. diagonals, same Y). Do not derive it from `tinted` —
   pale oak is the counterexample. Same commit: either consume
   descriptor `map_color` in the props arm or delete the field;
   two encodings of 20 will drift eventually.
2. **Dedicated sound group** (XS, data-only): `SoundGroup::
   CherryLeaves` alongside `CherryWood`, props arm selects it for
   `zc:cherry_leaves*`. No audio consumer exists, but the data
   stops being wrong and the audio wave inherits it free.
3. **Particle system + falling leaves** (shared, M): client-side
   ambient particles in `zc-render` — spawn under leaves blocks
   near camera, drift/fall, species texture + rate from
   descriptor (`particle: Option<ParticleKind>`; cherry =
   pink petal texture, higher rate `[verify constants]`). Budget
   on the weak Vega iGPU first: cap count, distance-cull, no
   per-particle allocation. Particles must place/drop nothing —
   assert no `pink_petals` ever appears from this path.
4. **Bee system** (shared, L): bee entity + nest/hive blocks +
   flower registry reading `is_flower`; growth hook in sapling
   tree placement (oak/birch/cherry only, flower scan incl.
   cherry leaves, 5%, nest on trunk with 2–3 bees) and grove
   worldgen 5% nest decoration. Design the hook once with the
   other two species; cherry leaves as the enabling flower is
   the test case that proves the scan reads blocks, not a
   hardcoded flower list.
5. **Cherry grove + exact tree** (worldgen/`zc-trees`, H for the
   survival loop): grove biome (closed canopy, pink petals
   decoration, 5% nests, camp variant later), branching trunk
   placer with axis-correct horizontal logs + hanging-foliage
   pass + 5×5×8 clearance (logs/leaves/saplings non-hindering),
   replacing the WIDE-blob approximation. Until then the
   approximate tree is documented debt, not parity.
6. **Shared leaves systems** as scoped in oak_leaves.md and the
   wave 14–16 report: waterlogging mechanics, shears/Silk/
   Fortune loot context, fire engine, composter (`compost_chance`
   item field, 30%), furnace leaf-litter recipe, Fast graphics
   owner call, explosion drop decay.

## 5. Tests to pin

- Map/tint: all 28 cherry states props `map_color == 20`;
  `leaves_tinted` false for 426–453 and true for an oak control;
  `tint_for_face` = None on all 6 faces; tile 125 mean colour is
  pink-dominant (R>B>G) in both packs so a greyscale-tile swap
  fails loudly.
- Loot: forced-RNG sapling at denom boundary, sticks 1–2, and a
  negative: 10k cherry rolls never produce apple; decay loot =
  mined loot.
- Behaviour: cherry canopy anchored only by a horizontal cherry
  branch log does not decay; trunk removed → distance cascade →
  decay drops cherry sapling/sticks only; placed cherry leaves
  (persistent) beside no log never decay; cherry leaves
  contribute distance to neighbouring oak leaves and vice versa.
- Growth: cherry sapling tree contains only cherry log/leaves
  states, leaves non-persistent, zero `pink_petals` placed
  (explicit negative), obstructed clearance stays stage 1.
- Future flags: `is_flower` true only for cherry among current
  species; sound group is `CherryLeaves` once landed.

## 6. Owner questions

1. `--` scope: recommend holding until at least the grove source
   or exact tree lands — colour/loot/decay parity alone makes
   this a correct pink cube, and the block's identity (petals,
   bees, grove) is entirely in the deferred systems. Decide once
   for all leaves species vs cherry specifically.
2. Particle budget: falling petals are the grove's signature but
   pure cost on Vega — full rate, reduced rate, or settings
   toggle when the particle system is scoped?
3. Descriptor `map_color`: consume it in props (single authority,
   preferred) or delete the field?

## 7. Uncertainty

- Particle spawn rate/velocity/lifetime constants: not in dump,
  Wiki says only "more often" — `[verify]` decompiled client
  before scoring particle parity.
- Wandering-trader cherry sapling trade: `[verify]` before
  claiming grove is the only survival source.
- Map 20 and untinted are Wiki-verified two ways (infobox +
  prose) and consistent with the pre-coloured Faithful tile;
  dump has no map colours/tint flags, so a Mojang data-generator
  pull remains the final authority, as with all map colours.
- Bee-nest flower scan: "within 2 blocks including diagonally,
  same Y-level" from Wiki Bee Nest page; cherry leaves counting
  as the flower from Wiki Bee page — `[verify]` decompiled
  `BeeNestDecorator`/tree feature before implementing step 4.
